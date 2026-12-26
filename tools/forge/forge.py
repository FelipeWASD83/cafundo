"""Builds the ranked answer list of every question, stage by stage, each one cached in .forge/work.

    python forge.py crowd|gather|judge|rank [ids...]      (no ids = every question)
"""
import json
import re
import sys
from collections import Counter, defaultdict
from functools import lru_cache

import wiki
from bank import load
from llm import HAIKU, LUNA, SONNET, WORK, ask, many, spent
from people import crowd
from text import clean_title, key, letters, passes, plain, why_not

sys.stdout.reconfigure(encoding="utf-8")
OUT = WORK / "work"
OUT.mkdir(exist_ok=True)
QUESTIONS = load()


def path(stage, qid):
    folder = OUT / stage
    folder.mkdir(exist_ok=True)
    return folder / f"{qid}.json"


def save(stage, qid, data):
    path(stage, qid).write_text(json.dumps(data, ensure_ascii=False, indent=0), encoding="utf-8")


def read(stage, qid):
    p = path(stage, qid)
    return json.loads(p.read_text(encoding="utf-8")) if p.exists() else None


# ---------------------------------------------------------------- word lists

@lru_cache
def frequency():
    out = Counter()
    for line in (WORK / "lists" / "pt_br_full.txt").read_text(encoding="utf-8").splitlines():
        word, _, n = line.rpartition(" ")
        out[word] += int(n)
    return out


@lru_cache
def plain_frequency():
    out = Counter()
    for word, n in frequency().items():
        out[key(word)] += n
    return out


def freq_of(name):
    """How often it is said; a name with several words is as common as its rarest word, and a bit less."""
    whole = plain_frequency().get(key(name), 0)
    parts = [w for w in plain(name).replace("-", " ").split() if len(w) > 2]
    if len(parts) > 1:
        return max(whole, min(plain_frequency().get(p, 0) for p in parts) // 20)
    return whole


@lru_cache
def cities():
    raw = json.loads((WORK / "lists" / "ibge.json").read_text(encoding="utf-8"))
    pop = {}
    for row in json.loads((WORK / "lists" / "pop.json").read_text(encoding="utf-8"))[0]["resultados"][0]["series"]:
        pop[int(row["localidade"]["id"])] = int(next(iter(row["serie"].values())))
    out = []
    for c in raw:
        micro = c.get("microrregiao")
        uf = (micro["mesorregiao"]["UF"] if micro else c["regiao-imediata"]["regiao-intermediaria"]["UF"])["sigla"]
        out.append({"name": c["nome"], "uf": uf, "pop": pop.get(c["id"], 0)})
    return out


CAPITALS = {"Rio Branco/AC", "Maceió/AL", "Macapá/AP", "Manaus/AM", "Salvador/BA", "Fortaleza/CE", "Brasília/DF", "Vitória/ES", "Goiânia/GO",
            "São Luís/MA", "Cuiabá/MT", "Campo Grande/MS", "Belo Horizonte/MG", "Belém/PA", "João Pessoa/PB", "Curitiba/PR", "Recife/PE",
            "Teresina/PI", "Rio de Janeiro/RJ", "Natal/RN", "Porto Alegre/RS", "Porto Velho/RO", "Boa Vista/RR", "Florianópolis/SC",
            "São Paulo/SP", "Aracaju/SE", "Palmas/TO"}


def city_pool(q):
    states = set(q.city.split(",")) if q.city else None
    no_capital = "não é capital" in q.text
    out = {}
    for c in cities():
        capital = f"{c['name']}/{c['uf']}" in CAPITALS
        if (states and c["uf"] not in states) or (no_capital and capital):
            continue
        old = out.setdefault(c["name"], {"name": c["name"], "pop": 0, "ufs": []})
        old["pop"] = max(old["pop"], c["pop"])
        old["ufs"].append(c["uf"])
    return out


# ---------------------------------------------------------------- 1. simulated players

CROWD_SYSTEM = """Você simula brasileiros comuns num jogo de perguntas. Responda como a pessoa descrita responderia de verdade, com o que ELA sabe e lembra, sob pressão de tempo. Não seja mais culto que a pessoa. Ela pode deixar em branco ou errar."""


def stage_crowd(qs):
    by_pack = defaultdict(list)
    for q in qs:
        by_pack[q.pack].append(q)
    jobs, meta = [], []
    for pack, group in by_pack.items():
        people = crowd(pack)
        rounds = [(HAIKU, ""), (LUNA, "")] if pack == "gerais" else [(HAIKU, ""), (LUNA, ""), (HAIKU, "b"), (LUNA, "b")]
        for who, person in enumerate(people):
            for r, (model, salt) in enumerate(rounds):
                # Each person sees the questions in a different company.
                order = sorted(group, key=lambda q: hash_int(f"{q.id}{who}{r}"))
                for at in range(0, len(order), 8):
                    part = order[at:at + 8]
                    lines = "\n".join(f"{i + 1}. {q.text} ({q.what})" for i, q in enumerate(part))
                    prompt = f"""Pessoa: {person}

Para cada pergunta a pessoa tem 25 segundos. Escreva:
- primeiro, até 7 respostas na ordem em que vêm à cabeça dela, separadas por ponto e vírgula;
- depois de ||, UMA resposta: aquela que ela daria se ganhasse mais ponto quem desse a resposta certa mais rara.

Formato exato, uma linha por pergunta, sem comentário:
1: resposta; resposta; resposta || resposta rara dela

Perguntas:
{lines}"""
                    jobs.append(lambda m=model, p=prompt, s=salt: ask(m, p, CROWD_SYSTEM, max_tokens=1500, tag="crowd", salt=s))
                    meta.append(part)
    answers = many(jobs, 24)
    got = defaultdict(lambda: {"fast": [], "smart": [], "blank": 0})
    for part, text in zip(meta, answers):
        found = {}
        for line in (text or "").splitlines():
            m = re.match(r"\s*\**(\d+)\**\s*[:.)]\s*(.+)", line)
            if m:
                found[int(m[1])] = m[2]
        for i, q in enumerate(part):
            line = found.get(i + 1, "")
            fast, _, smart = line.partition("||")
            fast = [tidy(a) for a in fast.split(";")]
            fast = [a for a in fast if a and len(a) < 80]
            if fast:
                got[q.id]["fast"].append(fast[:7])
            else:
                got[q.id]["blank"] += 1
            if tidy(smart):
                got[q.id]["smart"].append(tidy(smart))
    for qid, data in got.items():
        save("crowd", qid, data)


def hash_int(s):
    import hashlib
    return int(hashlib.md5(s.encode()).hexdigest(), 16)


def tidy(s):
    s = re.sub(r"[*_`\"“”]", "", s).strip(" .-–—:;|\t")
    if plain(s) in ("", "branco", "em branco", "nao sei", "nada", "nenhuma", "sem resposta", "(em branco)", "(branco)"):
        return ""
    return s


# ---------------------------------------------------------------- 2. candidates from models and from public sources

LIST_PROMPT = """Pergunta de um jogo brasileiro: "{text}"
O que vale: {what}{rule}

Liste o maior número possível de respostas CERTAS, da mais óbvia à mais rara, com o nome usado no Brasil. {focus}
Uma por linha, no formato:
Nome principal | outras formas de dizer ou escrever exatamente a mesma coisa, separadas por ;
Se não há outra forma, escreva só o nome. Não junte coisas diferentes, não escreva explicação nem numeração. Só o que você tem certeza que existe e atende ao critério. Até {limit} linhas."""

FOCUS = ["Cubra tudo o que uma pessoa comum lembraria e também o que só um conhecedor lembraria.",
         "Capriche nas menos lembradas: regionais, antigas, de nicho, mas verdadeiras e que dão orgulho de lembrar."]

SOURCE_PROMPT = """Para cada pergunta, sugira páginas que LISTAM respostas dela.
W: até 5 páginas da Wikipédia em português (título exato de lista, anexo ou artigo que cite muitas respostas) e C: até 4 categorias da Wikipédia em português (sem o prefixo) cujos membros sejam respostas. D: até 2 categorias do Wikcionário em português, que têm a forma "Fruta (Português)".
Formato exato, uma linha por pergunta, separando por ponto e vírgula:
1 | W: título; título | C: categoria; categoria | D: categoria

Perguntas:
{lines}"""


def stage_sources(qs):
    todo = [q for q in qs if q.city is None and not q.exact and read("sources", q.id) is None]
    parts = [todo[i:i + 8] for i in range(0, len(todo), 8)]

    def run(part):
        lines = "\n".join(f"{i + 1}. {q.text} ({q.what})" for i, q in enumerate(part))
        text = ask(HAIKU, SOURCE_PROMPT.format(lines=lines), effort="low", max_tokens=6000, tag="sources")
        found = {}
        for line in text.splitlines():
            m = re.match(r"\s*(\d+)\s*\|(.*)", line)
            if m:
                found[int(m[1])] = m[2]
        for i, q in enumerate(part):
            data = {"pages": [], "cats": [], "wikt": [], "names": {}}
            row = {p.strip()[:1]: [x.strip() for x in p.strip()[2:].split(";") if x.strip()] for p in found.get(i + 1, "").split("|") if ":" in p}
            for title in row.get("W", []):
                names = wiki.links(title)
                if len(names) >= 8:
                    data["pages"].append([title, len(names)])
                    for n in names:
                        data["names"].setdefault(n, []).append("W:" + title)
            for cat in row.get("C", []):
                names = wiki.category(re.sub(r"^Categoria:", "", cat))
                if names:
                    data["cats"].append([cat, len(names)])
                    for n in names:
                        data["names"].setdefault(n, []).append("C:" + cat)
            for cat in row.get("D", []):
                names = [t for (t,) in wiki.rows("select distinct title from cats where cat = ? limit 1500", (cat,), "t")]
                if names:
                    data["wikt"].append([cat, len(names)])
                    for n in names:
                        data["names"].setdefault(n, []).append("D:" + cat)
            save("sources", q.id, data)
    many([lambda p=p: run(p) for p in parts], 16)


def parse_list(text):
    out = []
    for line in (text or "").splitlines():
        line = re.sub(r"^\s*(\d+[.)]|[-*•])\s*", "", line).strip()
        if not line or line.startswith("#") or len(line) > 260:
            continue
        name, _, other = line.partition("|")
        name = tidy(name)
        if name and len(name) < 90:
            out.append((name, [tidy(o) for o in re.split(r"[;|]", other) if tidy(o)]))
    return out


def rule_text(q):
    if not q.rule:
        return ""
    return f"\nATENÇÃO à regra de escrita: só serve o que NÃO falha nisto ({why_not(q.rule)} = errado)."


def stage_gather(qs):
    stage_sources(qs)
    jobs = []
    for q in qs:
        if q.city is not None:
            continue
        for i, (model, effort) in enumerate(((HAIKU, "low"), (LUNA, "low"))):
            prompt = LIST_PROMPT.format(text=q.text, what=q.what, rule=rule_text(q), focus=FOCUS[i], limit=150)
            jobs.append((q.id, model, lambda p=prompt, m=model, e=effort: ask(m, p, effort=e, max_tokens=14000, tag="list")))
    lists = defaultdict(dict)
    for (qid, model, _), text in zip(jobs, many([j[2] for j in jobs], 40)):
        lists[qid][model] = parse_list(text)
    for q in qs:
        save("lists", q.id, lists[q.id])


# ---------------------------------------------------------------- 3. is it right, is it the same thing, what is it

JUDGE = """Você confere respostas de um jogo brasileiro de conhecimentos gerais. Seja justo: resposta certa recusada é o pior defeito do jogo, e resposta errada aceita é o segundo.

Pergunta: "{text}"
O que vale: {what}

Cada linha traz: número | resposta | outras formas sugeridas | começo do artigo da Wikipédia com esse título, se existe (pode ser de outro assunto).
Devolva UMA linha por número, na mesma ordem, num destes formatos:
N|V|outras formas|o que é
N|=M
N|X|motivo

V = atende à pergunta. "outras formas" separadas por ; só o que é EXATAMENTE a mesma coisa e que um brasileiro digitaria (sinônimo regional, nome popular, sigla, nome científico, nome em inglês ou japonês quando for o caso, grafia antiga). NUNCA ponha ali algo mais genérico nem mais específico. "o que é": até 12 palavras explicando, só se um brasileiro comum não souber o que é; senão, vazio. Escreva em português do Brasil. Se o nome está mal escrito ou em português de Portugal, use N|V:Nome certo|outras formas|o que é.
=M = é a mesma coisa que a resposta M (sinônimo, grafia, plural), não uma variedade dela.
X = errada, inventada, vaga demais ou não atende ao critério. O motivo tem até 10 palavras, escrito para o jogador, dizendo o que a coisa é ou por que não vale ("é verdura, não fruta").
Nada além das linhas.

{lines}"""


def candidates(q):
    """Every distinct spelling with where it came from, most promising first."""
    pool = {}

    def add(name, origin, forms=(), weight=0.0):
        name = clean_title(name) if origin[1:2] == ":" else name
        k = key(name)
        if len(k) < 2 or len(name) > 80:
            return
        item = pool.setdefault(k, {"name": name, "forms": [], "from": [], "weight": 0.0})
        item["weight"] += weight
        if origin not in item["from"]:
            item["from"].append(origin)
        for f in forms:
            if key(f) and key(f) != k and f not in item["forms"]:
                item["forms"].append(f)

    crowd_data = read("crowd", q.id) or {"fast": [], "smart": []}
    for row in crowd_data["fast"]:
        for i, name in enumerate(row):
            add(name, "crowd", weight=3 - i * 0.2)
    for name in crowd_data["smart"]:
        add(name, "crowd", weight=2)
    for model, rows in (read("lists", q.id) or {}).items():
        for i, (name, forms) in enumerate(rows):
            add(name, model, forms, weight=4)
    source = read("sources", q.id)
    if source:
        for name, where in source["names"].items():
            for w in where:
                add(name, w, weight=1.2 if w[0] in "CD" else 0.5)
    return pool, crowd_data


def stage_judge(qs):
    many([lambda q=q: judge_one(q) for q in qs if read("judge", q.id) is None], 30)


LIMIT = 260

# What Wikipedia puts between brackets when the plain title means something else.
HINT = {"comida": ["fruta", "culinária", "alimento", "comida", "doce", "bebida"], "bicho": ["animal", "peixe", "ave", "inseto"], "musica": ["cantor", "cantora", "banda", "canção", "música", "músico"],
        "tv": ["telenovela", "programa de televisão", "série de televisão", "telessérie", "ator", "atriz", "personagem"], "cinema": ["filme", "personagem", "ator", "DC Comics", "Marvel Comics"],
        "livro": ["livro", "romance", "personagem", "escritor", "revista"], "mundo": ["cidade", "país", "rio"], "brasil": ["rio", "município", "empresa", "bairro"], "jogos": ["jogo eletrônico", "série", "personagem"],
        "jogador": ["futebolista"], "idolo": ["futebolista"], "clube": ["clube", "futebol"], "obra": ["anime", "mangá", "filme"], "personagem": ["personagem", "Naruto", "Dragon Ball"], "jogo": ["jogo eletrônico", "série", "jogo"],
        "genero": ["jogo eletrônico", "série"], "pessoa": ["Bíblia", "personagem bíblico", "profeta", "apóstolo"], "lugar": ["Bíblia"], "natureza": ["árvore", "planta", "mineral"], "ciencia": ["elemento químico", "astronomia"],
        "historia": ["mitologia", "deus", "imperador"], "esporte": ["esporte", "desporto", "piloto"], "casa": ["utensílio", "objeto"], "roupa": ["vestuário", "roupa", "marca"], "transporte": ["automóvel", "veículo"], "corpo": ["anatomia"]}


def page_of(name, q):
    """The article about this answer: the hinted title first when the plain one is only a list of meanings."""
    page = wiki.find(name)
    if page and not page["amb"]:
        return page
    for hint in HINT.get(q.theme, []):
        other = wiki.find(f"{name} ({hint})")
        if other and other["exact"] and not other["amb"]:
            return other
    return page


def judge_one(q):
    if q.city is not None or q.exact:
        return
    pool, _ = candidates(q)
    items = [i for i in pool.values() if not q.rule or any(passes(q.rule, f) for f in [i["name"], *i["forms"]]) or i["weight"] >= 4]
    broken = []
    if q.rule:
        broken = [i["name"] for i in items if not any(passes(q.rule, f) for f in [i["name"], *i["forms"]])]
        items = [i for i in items if i["name"] not in broken]
    items.sort(key=lambda i: -i["weight"])
    # The long tail of the public lists goes in by how much people read about it.
    head = [i for i in items if i["weight"] >= 2]
    rest = [i for i in items if i["weight"] < 2]
    pages = {i["name"]: page_of(i["name"], q) for i in head + rest[:1500]}
    pages = {k: v for k, v in pages.items() if v}
    rest = [i for i in rest if i["name"] in pages and not pages[i["name"]]["amb"]]
    rest.sort(key=lambda i: -pages[i["name"]]["views"])
    items = head[:LIMIT + 60] + rest[:max(40, LIMIT - len(head))]
    items.sort(key=lambda i: key(pages[i["name"]]["title"]) if i["name"] in pages else key(i["name"]))
    out, bad = {}, {}
    chunks = [items[i:i + 70] for i in range(0, len(items), 70)]
    for chunk in chunks:
        lines = []
        for n, i in enumerate(chunk, 1):
            page = pages.get(i["name"])
            about = ""
            if page:
                about = ("" if key(page["title"]) == key(i["name"]) else f"[{page['title']}] ") + page["text"][:110]
            lines.append(f"{n} | {i['name']} | {'; '.join(i['forms'][:6])} | {about}")
        text = ask(HAIKU, JUDGE.format(text=q.text, what=q.what, lines="\n".join(lines)), effort="low", max_tokens=16000, tag="judge")
        rows = {}
        for line in text.splitlines():
            m = re.match(r"\s*(\d+)\s*\|\s*(.*)", line)
            if m and 1 <= int(m[1]) <= len(chunk):
                rows[int(m[1])] = m[2]
        same = {}
        for n, i in enumerate(chunk, 1):
            row = rows.get(n, "")
            if row.startswith("="):
                m = re.match(r"=\s*(\d+)", row)
                if m and int(m[1]) != n:
                    same[n] = int(m[1])
            elif row[:1] == "V":
                cells = [c.strip() for c in row.split("|")] + ["", ""]
                name = cells[0][2:].strip() if cells[0][1:2] == ":" else i["name"]
                page = pages.get(i["name"])
                out[i["name"]] = {"name": name or i["name"], "forms": list(dict.fromkeys([f for f in [i["name"], *re.split(r"[;/]", cells[1])] if f.strip()])),
                                  "said": i["forms"], "what": cells[2], "from": i["from"], "page": page and not page["amb"] and page["title"] or "",
                                  "views": page["views"] if page and not page["amb"] else 0}
            elif row[:1] == "X":
                bad[i["name"]] = row.partition("|")[2].strip()
        for n, m in same.items():
            seen = set()
            while m in same and m not in seen:
                seen.add(m)
                m = same[m]
            target = out.get(chunk[m - 1]["name"]) if 1 <= m <= len(chunk) else None
            if target:
                target["forms"].append(chunk[n - 1]["name"])
                target["from"] = list(dict.fromkeys(target["from"] + chunk[n - 1]["from"]))
                page = pages.get(chunk[n - 1]["name"])
                if page and not page["amb"]:
                    target["views"] = max(target["views"], page["views"])
                    target["page"] = target["page"] or page["title"]
    for name in broken:
        bad.setdefault(name, why_not(q.rule))
    good = list(out.values())
    if q.bible:
        merge_bible(q, good)
    save("judge", q.id, {"good": good, "bad": bad})


def merge_bible(q, good):
    """People from the five translations: NTLH name on screen, the other spellings accepted."""
    import bible
    seen = {key(f): g for g in good for f in [g["name"], *g["forms"]]}
    for g in good:
        for f in [g["name"], *g["forms"]]:
            who = bible.by_key().get(key(f), [])
            if len({bible.names(p)[0] for p in who if bible.names(p)}) == 1 and bible.names(who[0]) and key(f) == key(g["name"]):
                g["forms"] = list(dict.fromkeys(g["forms"] + [g["name"]] + bible.names(who[0])))
                g["name"] = bible.names(who[0])[0]
                g["from"].append("tipnr")
    for name, item in bible.trusted(q).items():
        old = next((seen[key(f)] for f in [name, *item["forms"]] if key(f) in seen), None)
        if old:
            old["forms"] = list(dict.fromkeys(old["forms"] + item["forms"]))
            old["refs"] = item["refs"]
            old["what"] = old["what"] or item["what"]
            old["from"].append("tipnr")
        elif not q.rule or any(passes(q.rule, f) for f in item["forms"]):
            good.append({"name": name, "forms": item["forms"], "said": [], "what": item["what"], "from": ["tipnr"], "page": "", "views": 0, "refs": item["refs"]})


if __name__ == "__main__":
    stage, ids = sys.argv[1], set(sys.argv[2:])
    chosen = [q for q in QUESTIONS if not ids or q.id in ids or q.pack in ids]
    before = spent()
    {"crowd": stage_crowd, "gather": stage_gather, "judge": stage_judge}[stage](chosen)
    print(f"{stage}: {len(chosen)} questions, US$ {spent() - before:.2f} (total {spent():.2f})")
