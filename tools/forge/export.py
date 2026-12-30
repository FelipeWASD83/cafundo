"""Turns the ranked lists into the files of the game, applying the hand review.

    python export.py [ids or packs...]            writes data/
    python export.py show ids...                  prints a compact view to review
"""
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

from bank import PACKS
from forge import QUESTIONS, cities, city_pool, read
from llm import ROOT, WORK
from text import key, passes, plain, why_not

DATA = ROOT / "data"
REVIEW = Path(__file__).resolve().parent / "review"
DAY = "2026-12-01"
SOURCES = {
    "wikipedia": ("Wikipédia em português (artigos e listas)", "https://dumps.wikimedia.org/ptwiki/20261201/", DAY, "CC BY-SA 4.0"),
    "wiktionary": ("Wikcionário em português", "https://dumps.wikimedia.org/ptwiktionary/20261201/", DAY, "CC BY-SA 4.0"),
    "ibge": ("IBGE, localidades e população estimada", "https://servicodados.ibge.gov.br/", "2026-12-25", "dados públicos, uso livre com citação"),
    "vero": ("VERO, dicionário ortográfico do LibreOffice", "https://pt-br.libreoffice.org/projetos/vero", "2026-12-25", "LGPLv3 ou MPL"),
    "tipnr": ("STEPBible TIPNR, com nomes de NTLH, NAA, ARA, ARC e NVI", "https://github.com/STEPBible/STEPBible-Data", "2026-12-25", "CC BY 4.0"),
    "enwiki": ("Títulos da Wikipédia em inglês (nomes estrangeiros)", "https://dumps.wikimedia.org/enwiki/latest/", "2026-12-26", "CC BY-SA 4.0"),
    "wikipages": ("Páginas da Wikipédia em português e em inglês, lidas uma a uma", "https://pt.wikipedia.org/", "2026-12-26", "CC BY-SA 4.0"),
    "wikititles": ("Títulos e acessos da Wikipédia em português (lista do mês)", "https://dumps.wikimedia.org/other/pageview_complete/", "2026-12-25", "CC0 1.0"),
    "models": ("Lista feita com modelos de linguagem e revisada", "", "2026-12-25", "própria"),
}
LEAD = {"rio": ["rio"], "suco": ["suco de"], "praia": ["praia de", "praia do", "praia da"], "estadio": ["estádio"], "cha": ["chá de"],
        "sorvete": ["sorvete de"], "pizza": ["pizza de"], "bolo": ["bolo de"], "livro-biblia": ["livro de", "evangelho de", "carta aos", "carta a"]}


def saved(name):
    """Small tables made by other tools: titles of the English Wikipedia and lines that tell what each thing is."""
    p = WORK / "work" / f"{name}.json"
    return json.loads(p.read_text(encoding="utf-8")) if p.exists() else {}


TITLES, TELL, CONFIRMED = saved("titles"), saved("tell"), saved("confirm")


def sourced(q, i):
    """Somebody other than a language model wrote this down."""
    return bool(i.get("page") or i.get("refs") or q.exact or q.city is not None or any(o.startswith("D:") for o in i["from"]) or "review" in i["from"] or i["name"] in TITLES)


# Closed sets with more names than anybody would rank: all of them are right.
WHOLE = {"pokemon": "pokemon", "ani-pokemon": "pokemon"}
# What people call these towns.
SHORT = {"Campos dos Goytacazes": ["Campos"], "Armação dos Búzios": ["Búzios"], "Jaboatão dos Guararapes": ["Jaboatão"], "Foz do Iguaçu": ["Foz"], "Rio de Janeiro": ["Rio"],
         "Sant'Ana do Livramento": ["Livramento", "Santana do Livramento"], "São Paulo": ["Sampa", "SP"], "Belo Horizonte": ["BH", "Belô", "Beagá"], "Balneário Camboriú": ["Balneário", "BC"],
         "São José dos Campos": ["São José", "SJC", "Sanja"], "São José do Rio Preto": ["Rio Preto"], "Cabo de Santo Agostinho": ["Cabo"], "Embu das Artes": ["Embu"], "Duque de Caxias": ["Caxias"],
         "Santa Bárbara d'Oeste": ["Santa Bárbara"], "São Bernardo do Campo": ["São Bernardo", "SBC"], "São Caetano do Sul": ["São Caetano"], "Mogi das Cruzes": ["Mogi"], "Itaquaquecetuba": ["Itaquá"],
         "Florianópolis": ["Floripa"], "Governador Valadares": ["Valadares", "GV"], "Conselheiro Lafaiete": ["Lafaiete"], "Vitória da Conquista": ["Conquista"], "Bom Jesus da Lapa": ["Lapa"], "Paraty": ["Parati"],
         "Presidente Prudente": ["Prudente"], "Porto Alegre": ["Poa"], "Aparecida de Goiânia": ["Aparecida"], "Águas de Lindóia": ["Lindoia"], "Aparecida": ["Aparecida do Norte"], "Santa Rita do Sapucaí": ["Santa Rita"],
         "Brasília": ["BSB"], "Moji Mirim": ["Mogi Mirim"], "Mogi Guaçu": ["Moji Guaçu"], "São João del Rei": ["São João del-Rey"], "Santo Antônio de Jesus": ["SAJ"], "Ribeirão Preto": ["Ribeirão"], "Juazeiro do Norte": ["Juazeiro do Padre Cícero"]}


def shown(name):
    """The first letter is always a capital on the screen, but for names that begin small on purpose, as iPhone."""
    return name if name[1:2].isupper() else name[:1].upper() + name[1:]


def once(items):
    """The same name twice is one answer, with the better place of the two."""
    out = {}
    for i in items:
        first, *more = [n.strip().strip('"\u201c\u201d') for n in i["name"].split(";") if n.strip()]
        i["name"], i["forms"] = first, i["forms"] + more
        old = out.setdefault(key(i["name"]), i)
        if old is not i:
            old["forms"] += i["forms"]
            old["score"] = max(old["score"], i["score"])
    return list(out.values())


def by_rule(q, items):
    """In questions about letters every accepted name has to obey them, the other names of the same thing too."""
    if not q.rule or q.exact:
        return items
    out = {}
    for i in items:
        names = [f for f in dict.fromkeys([i["name"], *i["forms"]]) if passes(q.rule, f)]
        if not names:
            continue
        i["name"], i["forms"] = names[0], names[1:]
        old = out.setdefault(key(i["name"]), i)
        if old is not i:
            old["forms"] += i["forms"]
    return list(out.values())


def best_ones(q, items, level_of):
    """100 is not for whatever is at the end of the list: right, with a source, and something people are proud to remember."""
    deep = [n for n, lv in enumerate(level_of) if lv == 4 and sourced(q, items[n])]
    told = TELL.get(q.id, {})
    deep = [n for n in deep if told.get(items[n]["name"], ["ok"])[0] != "no"]
    deep.sort(key=lambda n: (-items[n].get("pride", 0), -items[n]["score"]))
    most = min(36, max(6, round(0.16 * sum(i["score"] > -8.9 for i in items))))
    good = [n for n in deep if items[n].get("pride", 0) >= 2][:most]
    if len(good) < most:
        good += [n for n in deep if 1.5 <= items[n].get("pride", 0) < 2][:most - len(good)]
    return set(good or deep[:5])


def reviews():
    """`id: command; command`. Commands: top=A,B,C (order of the first ones), tie=2, trap=A or trap=-, 10=A,B 30= 60= 85= 100=, drop=A,B,
    add=A|points|other forms|what it is (+points: only if it was not there), name=Old>New, form=A>x,y, noform=A>x,y, nope=A>why, what=A>line that explains (empty: none), noreverse, lead=x,y, level=2, out."""
    out = defaultdict(list)
    for p in sorted(REVIEW.glob("*.txt")):
        for line in p.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                qid, _, rest = line.partition(":")
                if p.stem in ("cego", "formas", "fundo-futebol"):
                    rest = re.sub(r"(add=[^|;]+\|)(\d)", r"\1+\2", rest)
                out[qid.strip()] += [c.strip() for c in rest.split(";;") if c.strip()]
    return out


REVIEWS = reviews()


def steps(items):
    """Points by how much of everything people say is covered by the answers up to there."""
    share = [10 ** i["score"] for i in items]
    total = sum(share[:60]) or 1
    out, run = [], 0.0
    n = min(len(items), 400)
    # Every step keeps a decent number of answers, whatever the shape of the list.
    least = [max(3, n // 25), max(5, n // 14), max(7, n // 8), max(7, n // 7)]
    marks = [0.38, 0.66, 0.86]
    level, inside = 0, 0
    for i, s in enumerate(share):
        middle = (run + s / 2) / total
        while level < 3 and inside >= least[level] and middle > marks[level]:
            level, inside = level + 1, 0
        if level == 3 and inside >= least[3]:
            level = 4
        out.append(level)
        inside += 1
        run += s
        _ = i
    return out


POINTS = [10, 30, 60, 85, 100]
# Turns of blind.py made by different models, each one telling the most obvious answer.
FIRST = (1, 4, 7, 8, "A", "B", "C", "D", "E")
# Characters are called by the first name or by the last one; not by what is only a title or a colour.
PEOPLE = re.compile(r"personagem|garota|menina|vil[ãa]|her[óo][ií]|protagonista|ninja|pirata|chefe|lutador|mulher|menino|mestre|cavaleiro|sensei|professor", re.I)
BALL = re.compile(r"jogador|t[ée]cnico|goleiro|zagueiro|lateral|atacante|meia|volante|brasileiro que jogou|estrangeiro que|Bola de Ouro|ídolo|juiz|convocado|craque|jogadora|Copa pelo", re.I)
# In the packs written by hand, only when the question asks for nobody but people.
HUMAN = re.compile(r"personagem|pessoa|ator ou atriz|general|ditador|presidente|político|grego famoso|romano famoso|mulher famosa|líder|Prêmio Nobel|pirata|cangaceiro|guitarrista|rapper|cantora? |vilão|criança|pai, mãe|assassino", re.I)
THINGS = re.compile(r"lugar|coisa|lei\b|acontecimento|país|objeto|grupo|banda|planeta|casa\b|criatura|filme, |carro|música|instrumento|um filme|um desenho (?:para|em)|uma série")
HAND = ("telas", "musica", "desenhos", "historia", "comida", "natureza", "esportes", "internet", "mundo")
BARE = set("dom dona sao santa papa rei tia tio vovo vovó vo papai mamae seu mc dj ze joao jose maria ".split())
TITLED = set("river plate santos junior filho neto silva souza ".split()) | set("dark black white blue green gold golden king queen lord lady prince princess captain capitao doctor doutor doutora professor professora general mister miss master mestre super mega great grande little baby metal iron shadow mecha senhor senhora princesa principe rainha senator senador agent agente knight cavaleiro soldier soldado saint santo sargento sergeant commander comandante major colonel coronel giant gigante demon dragon dragao death evil dona uncle uncle ancient young slave mother father sister brother".split())


SAME_VERB = [("por", "botar", "colocar", "meter"), ("ficar", "estar", "ta", "to", "tar", "andar"), ("pegar", "agarrar"), ("falar", "dizer"), ("jogar", "atirar"), ("nao ter", "sem")]


# A club is called by its short name on screen; the whole one is still accepted.
CLUB = re.compile(r"^(?:Clube de Regatas d[oe] |Associação |Sport Club d[oe] |Sociedade Esportiva d[oe] )|(?: (?:Futebol|Esporte|Sport|Football|Foot-Ball|Sporting|Atlético))? Clu(?:be|b)(?: de (?:Futebol|Regatas))?$| de Futebol$")


def said_otherwise(name):
    """An idiom is said with the verb or without it, and with one verb in the place of another."""
    first, _, rest = name.partition(" ")
    if not rest:
        return []
    out = [f"{v} {rest}" for group in SAME_VERB if plain(first) in group for v in group if v != plain(first)]
    if len(rest.split()) > 1 and plain(first) in {"ter", "estar", "ficar", "ser", "ta", "to", "fazer", "dar", "botar", "por", "colocar", "meter", "entrar", "sair", "andar", "viver"}:
        out.append(rest)
    if re.match(r"(com|na|no|de|em|sem|ao|a)$", plain(first)):
        out += [f"{v} {name}" for v in ("estar", "ficar", "ser", "tar", "andar")]
    return out


def find(items, name):
    k = key(name)
    for i in items:
        if key(i["name"]) == k:
            return i
    for i in items:
        if any(key(f) == k for f in i["forms"]):
            return i
    return None


def build(q):
    data = read("rank", q.id)
    items = [dict(i, forms=list(dict.fromkeys(i["forms"] + i.get("said", [])))) for i in data["items"]]
    if q.city is not None:
        for i in items:
            i["forms"] += SHORT.get(i["name"], [])
    if q.pack == "futebol":
        taken = Counter(CLUB.sub("", i["name"]).strip() for i in items)
        for i in items:
            short = CLUB.sub("", i["name"]).strip()
            if short != i["name"] and short and taken[short] == 1:
                i["name"], i["forms"] = short, i["forms"] + [i["name"]]
    items = by_rule(q, once(items))
    judge = read("judge", q.id) or {"bad": {}}
    commands = REVIEWS.get(q.id, [])
    if "out" in commands:
        return None
    extra, nope, fixed, tie, reverse, lead, level, trap = [], {}, {}, 1, None, [], None, "auto"
    notes = []
    for c in commands:
        name, _, arg = c.partition("=")
        if name == "drop":
            for a in [arg] if find(items, arg) else arg.split(","):
                it = find(items, a)
                if it:
                    items.remove(it)
                else:
                    notes.append(f"drop: {a}")
        elif name == "name":
            old, new = arg.split(">")
            it = find(items, old)
            if it:
                it["forms"].append(it["name"])
                it["name"] = new
            else:
                notes.append(f"name: {old}")
        elif name in ("form", "noform"):
            who, forms = arg.split(">")
            it = find(items, who)
            if not it:
                notes.append(f"{name}: {who}")
            elif name == "form":
                it["forms"] += forms.split(",")
            else:
                gone = {key(f) for f in forms.split(",")}
                it["forms"] = [f for f in it["forms"] if key(f) not in gone]
        elif name == "add":
            cells = (arg.split("|") + ["", "", ""])[:4]
            if find(items, cells[0]):
                it = find(items, cells[0])
                if it["score"] > -8.9 and cells[1].startswith("+"):
                    cells[1] = ""
            else:
                it = {"name": cells[0], "forms": [], "what": "", "from": ["review"], "page": "", "score": -9.0, "pride": 2, "smart": 0, "crowd": 0, "judge": 0}
                items.append(it)
            it["forms"] += [f for f in cells[2].split(",") if f]
            it["what"] = cells[3] or it["what"]
            if cells[1]:
                extra.append((it["name"], int(cells[1].lstrip("+"))))
        elif name == "what":
            who, _, told = arg.partition(">")
            it = find(items, who)
            if it:
                it["what"], it["mute"] = told, not told
            else:
                notes.append(f"what: {who}")
        elif name == "nope":
            who, why = arg.split(">")
            nope[who] = why
        elif name == "noreverse":
            reverse = False
        elif name == "reverse":
            reverse = True
        elif name == "tie":
            tie = int(arg)
        elif name == "lead":
            lead = arg.split(",")
        elif name == "level":
            level = int(arg)
        elif name == "trap":
            trap = arg
        elif name == "top":
            names = [find(items, a) for a in arg.split(",")]
            notes += [f"top: {a}" for a, i in zip(arg.split(","), names) if i is None]
            names = [i for i in names if i]
            best = max(i["score"] for i in items)
            for n, i in enumerate(names):
                i["score"] = best + 0.5 - n * 0.02
        elif name in ("10", "30", "60", "85", "100"):
            for a in arg.split(","):
                extra.append((a, int(name)))
        else:
            notes.append(c)
    # Two who never saw the list begin by the same answer: that is the first one, whatever our numbers say.
    votes = Counter(id(i) for n in FIRST if (r := read("blind", f"{q.id}.{n}")) and "obvious" in r and (i := find(items, r["obvious"])))
    for i in items:
        if votes[id(i)] > 1 and i is not max(items, key=lambda o: o["score"]):
            i["score"] = max(o["score"] for o in items) + 0.08
            extra = [e for e in extra if find(items, e[0]) is not i]
    items.sort(key=lambda i: -i["score"])
    # What only the review brought has its points written there: it does not move the borders of the others.
    ranked = [i for i in items if i["score"] > -8.9]
    level_of = steps(ranked) + [3] * (len(items) - len(ranked))
    # The far end only pays 100 for what somebody would be proud of; the rest of it pays 85.
    good = best_ones(q, items, level_of)
    for i, it in enumerate(items):
        if level_of[i] == 4 and i not in good:
            level_of[i] = 3
        it["points"] = POINTS[level_of[i]]
        it["fixed"] = False
    for who, points in extra:
        it = find(items, who)
        if it is None:
            notes.append(f"{points}: {who}")
            continue
        it["points"], it["fixed"] = points, True
    # The place follows the step: what a review moved goes to the border of its new step.
    if any(i["fixed"] for i in items):
        normal = [i for i in items if not i["fixed"]]
        for it in sorted((i for i in items if i["fixed"]), key=lambda i: -i["score"]):
            at = next((n for n, o in enumerate(normal) if o["points"] > it["points"] or (o["points"] == it["points"] and o["score"] < it["score"])), len(normal))
            low = next((n for n, o in enumerate(normal) if o["points"] >= it["points"]), len(normal))
            normal.insert(max(low, at), it)
        items = normal
    # A step never goes back along the list.
    if not all(a["points"] <= b["points"] or a["points"] == 100 and b["points"] == 85 for a, b in zip(items, items[1:])):
        items.sort(key=lambda i: POINTS.index(i["points"]) if i["points"] < 100 else 3.5)
    items.sort(key=lambda i: min(POINTS.index(i["points"]), 3))
    if trap == "auto":
        near = [i for i in items if i["points"] in (30, 60, 85) and i.get("smart", 0) >= 9]
        it = max(near, key=lambda i: i["smart"], default=None)
    else:
        it = find(items, trap) if trap != "-" else None
        if trap != "-" and it is None:
            notes.append(f"trap: {trap}")
    if it:
        it["points"] = 15
    if q.id.startswith(("expressao", "giria", "regional")):
        for i in items:
            i["forms"] += said_otherwise(i["name"])
    if PEOPLE.search(q.text) and q.pack in ("anime", "jogos") or q.pack == "futebol" and BALL.search(q.text) or q.pack in HAND and HUMAN.search(q.text) and not THINGS.search(q.text):
        for i in items:
            parts = [w for w in i["name"].split() if w[:1].isupper()]
            if 2 <= len(parts) <= 3:
                i["forms"] += [w for w in (parts[0], parts[-1]) if len(w) > 3 and plain(w) not in TITLED and not (q.pack in HAND and plain(w) in BARE)]
    names = {key(i["name"]) for i in items}
    holders = defaultdict(list)
    for i in items:
        for f in {key(f): f for f in i["forms"]}:
            holders[f].append(i)
    answers = []
    for i in items:
        forms, seen = [], {key(i["name"])}
        for f in i["forms"]:
            f = f.strip().replace(";", ",")
            k = key(f)
            if not k or k in seen or k in names or len(f) > 60 or q.exact:
                continue
            seen.add(k)
            both = holders[k]
            if len(both) > 1:
                best = max(both, key=lambda b: b["score"])
                if all(best["score"] - b["score"] > 1.0 for b in both if b is not best):
                    if best is not i:
                        continue
                else:
                    f = "?" + f
            forms.append(f)
        origin = ""
        if i.get("page"):
            origin = "Wikipédia: " + i["page"]
        elif i.get("refs"):
            origin = str(i["refs"][0]) if isinstance(i["refs"], list) and i["refs"] else "Bíblia"
        elif "ibge" in i["from"]:
            origin = "IBGE"
        elif "vero" in i["from"]:
            origin = "VERO"
        elif any(o.startswith("D:") for o in i["from"]):
            origin = "Wikcionário"
        elif i["name"] in TITLES:
            origin = "Wikipédia em inglês: " + TITLES[i["name"]]
        if i["points"] == 100 and not origin:
            origin = CONFIRMED.get(f"{q.id}/{shown(i['name'])}")
            if origin == "":
                i["points"] = 85
            origin = "?" if origin is None else origin
        what = i["what"].strip().rstrip(".") or ("" if i.get("mute") else TELL.get(q.id, {}).get(i["name"], ["", ""])[1])
        if i["points"] == 10 and q.pack == "gerais":
            what = ""
        answers.append([shown(i["name"]), i["points"], "; ".join(forms), what, origin])
    used = {o for i in items for o in i["from"]}
    kinds = [k for k, on in (("wikititles", "titles" in used), ("wikipedia", any(i.get("page") and "titles" not in i["from"] for i in items) or any(o[:2] in ("W:", "C:") for o in used)), ("wiktionary", any(o.startswith("D:") for o in used)),
                             ("ibge", q.city is not None), ("vero", q.exact), ("tipnr", "tipnr" in used), ("enwiki", q.pack not in HAND and any(a[4].startswith("Wikipédia em inglês") for a in answers)), ("wikipages", q.pack in HAND and any(i.get("refs") for i in items)), ("models", q.city is None)) if on]
    for name, why in judge["bad"].items():
        if why and key(name) not in names and not any(key(name) == key(f) for i in items for f in i["forms"]) and len(name) < 50:
            nope.setdefault(name, why.strip().rstrip(".")[:90])
    tail = {"points": 85, "names": "; ".join(sorted({i["name"] for i in data["tail"]} - {i["name"] for i in items}))} if q.city is not None else {"points": 60, "names": ""}
    if q.city is not None:
        inside = set(city_pool(q))
        others = sorted((c for c in cities() if c["name"] not in inside), key=lambda c: -c["pop"])[:400]
        if q.city:
            nope.update({c["name"]: f"fica em {c['uf']}" for c in others})
    if q.id in WHOLE:
        have = {key(f.lstrip("?")) for i in items for f in [i["name"], *i["forms"]]}
        rest = [n for n in (REVIEW.parent / "whole" / f"{WHOLE[q.id]}.txt").read_text(encoding="utf-8").splitlines() if n and n[0] != "#" and key(n) not in have]
        tail = {"points": 85, "names": "; ".join(rest)}
    top = [i["score"] for i in items[:3]]
    if reverse is None:
        reverse = len(top) > 2 and top[0] - top[1] > 0.05
        # Who never saw the list has to begin by the same answer. By our second one, twice: the two are worth the same.
        said = [next((n for n, a in enumerate(answers) if key(a[0]) == key(r["obvious"])), 99) for r in (read("blind", f"{q.id}.{n}") for n in FIRST) if r and "obvious" in r]
        if any(n > 1 for n in said):
            reverse = False
        elif said and all(n == 1 for n in said):
            reverse, tie = len(top) > 2, max(tie, 2)
        # In a pack, when whoever likes the subject always begins by the same one, there is nothing to guess.
        fast = [f for f in (read("crowd", q.id) or {"fast": []})["fast"] if f]
        if q.pack != "gerais" and items:
            names = {key(n) for i in items[:tie] for n in [i["name"], *i["forms"]]}
            reverse = reverse and sum(key(f[0]) in names for f in fast) < (0.8 if q.pack in HAND else 0.95) * len(fast)
    out = {"id": q.id, "theme": q.theme, "text": q.text, "what": q.what, "level": level or easy(q), "reverse": reverse, "tied": tie}
    if q.exact:
        out["exact"] = True
        if q.id != "verbo-ir":
            out["rule"], out["why"] = q.rule, why_not(q.rule)
    if q.foreign:
        out["foreign"] = True
    if "genero" in q.flags or q.theme in ("profissao", "trabalho"):
        out["gender"] = True
    lead = lead or lead_of(q)
    if lead:
        out["lead"] = lead
    out["sources"] = [dict(zip(("name", "url", "date", "license"), SOURCES[k])) for k in kinds]
    out["nope"] = sorted(nope.items())
    # A comma inside a name would split the lists on the way here, so it travels as two spaces.
    for a in answers:
        name = re.sub(r" {2,}", ", ", a[0].strip())
        a[0] = name[:1].upper() + name[1:] if a[0] != a[0].strip() else name
    out["answers"] = answers
    out["tail"] = tail
    return out, notes, items


def lead_of(q):
    m = re.match(r"Diga (?:um|uma) (rio|praia|estádio|sabor de sorvete|tipo de suco|suco|chá|bolo|time|clube|cidade|serra|ilha|novela|filme|banda)\b", q.text)
    if not m:
        return []
    base = m[1].split()[-1]
    return [base, f"{base} de", f"{base} do", f"{base} da"]


def easy(q):
    """1 to 3: how often the simulated people had nothing, or very little, to say."""
    data = read("crowd", q.id) or {"fast": [], "blank": 0}
    n = len(data["fast"]) + data["blank"]
    mean = sum(len(r) for r in data["fast"]) / max(1, n)
    return 1 if mean > 5.2 else 2 if mean > 3.6 else 3


def dump(folder, name, questions):
    folder.mkdir(parents=True, exist_ok=True)
    rows = []
    for q in questions:
        head = {k: v for k, v in q.items() if k not in ("answers", "nope")}
        text = json.dumps(head, ensure_ascii=False)[:-1]
        text += ',\n "nope": ' + json.dumps(q["nope"], ensure_ascii=False)
        text += ',\n "answers": [\n  ' + ",\n  ".join(json.dumps(a, ensure_ascii=False) for a in q["answers"]) + "\n ]}"
        rows.append(text)
    (folder / f"{name}.json").write_text("[\n" + ",\n".join(rows) + "\n]\n", encoding="utf-8", newline="\n")


def show(q):
    got = build(q)
    if got is None:
        print(f"## {q.id}: out")
        return
    out, notes, items = got
    by = defaultdict(list)
    for a in out["answers"]:
        by[a[1]].append(a)
    print(f"## {q.id} [{q.pack}/{q.theme}] {q.text} ({q.what}) level {out['level']} {'REV' if out['reverse'] else 'norev'} n={len(items)} tail={out['tail']['names'].count(';')}")
    top = ", ".join(f"{i['name']}({i['score']:.2f} j{i['judge']:.0f} c{i['crowd']:.0f} s{i['smart']:.0f})" for i in items[:7])
    print("  TOP", top)
    print("  SMART", ", ".join(f"{i['name']} {i['smart']:.0f} ({i['points']})" for i in sorted(items, key=lambda i: -i.get("smart", 0))[:6]))
    for p in (10, 30, 15, 60, 85, 100):
        cells = [f"{a[0]}" + (f" [{a[3]}]" if p == 100 and a[3] else "") + ("" if a[4] or p < 100 else " !nosource") for a in by[p]]
        cut = {60: 40, 85: 45}.get(p, 200)
        print(f"  {p}:", ", ".join(cells[:cut]), f"(+{len(cells) - cut})" if len(cells) > cut else "")
    if notes:
        print("  NOTES", notes)
    lost = (read("rank", q.id) or {}).get("lost", [])
    print("  LOST", ", ".join(f"{n}×{c}" for n, c in lost if c > 1)[:400])


def brief(q):
    """What the hand review always looks at: the head of the list, the trap, the far end and what is missing."""
    got = build(q)
    if got is None:
        print(f"## {q.id}: out")
        return
    out, notes, items = got
    by = defaultdict(list)
    for a in out["answers"]:
        by[a[1]].append(a)
    print(f"## {q.id}: {q.text} {'REV' if out['reverse'] else 'norev'} n={len(items)}" + "".join(f" MISSING{p}" for p in POINTS if not by[p]))
    for p, most in ((10, 9), (30, 9), (15, 1), (60, 3), (100, 15)):
        print(f" {p}:", ", ".join(a[0] + ("" if a[4] or p < 100 else "!") for a in by[p][:most]) + (f" +{len(by[p]) - most}" if len(by[p]) > most else ""))
    lost = [n for n, c in (read("rank", q.id) or {}).get("lost", []) if c > 2][:5]
    if lost:
        print(" lost:", ", ".join(lost))
    if notes:
        print(" NOTES", notes)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    looking = args[:1] in (["show"], ["brief"])
    wanted = set(args[1:] if looking else args)
    qs = [q for q in QUESTIONS if (not wanted or q.id in wanted or q.pack in wanted) and read("rank", q.id)]
    if looking:
        for q in qs:
            (show if args[0] == "show" else brief)(q)
        return
    by = defaultdict(lambda: defaultdict(list))
    for q in qs:
        got = build(q)
        if got:
            by[q.pack][q.theme].append(got[0])
            if got[1]:
                print(q.id, got[1])
    for pack, themes in by.items():
        folder = DATA / ("gerais" if pack == "gerais" else f"pacotes/{pack}") / "perguntas"
        for theme, questions in themes.items():
            dump(folder, plain(theme), questions)
    print({p: sum(map(len, t.values())) for p, t in by.items()})
    _ = PACKS


if __name__ == "__main__":
    main()
