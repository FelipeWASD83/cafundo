"""Lists written by hand, or by session agents, turned into the files the other tools read. Costs nothing and asks no API.

    python hand.py check packs...     counts what each hand wrote and shows lines out of shape
    python hand.py packs...           joins the hands, finds the pages and writes work/{judge,crowd,rank}
    python hand.py doubt FILE packs... what only one hand wrote and has no page, and all that is worth 100, for somebody else to check
    python hand.py settle FILE...     lines "number|ok or no|what it is": the "no" leave the lists at the next run

Reads .forge/agent/new: a-PACK-NN.txt (name|forms|how many|pride|what), b-PACK-NN.txt (the same without the last cell) and
c-PACK*.txt (one person each line: "fast; fast; fast | rare one"), every question opened by a line "#id".
"""
import json
import re
import statistics
import sys
from pathlib import Path
from collections import Counter, defaultdict
from functools import lru_cache

import export
import rank
import wiki
from forge import QUESTIONS, freq_of, read, save
from llm import WORK
from pages import subjects
from text import key, passes, plain

FOLDER = WORK / "agent" / "new"
DOUBT = FOLDER / "doubt.json"
# How the pages of each subject are told apart from others with the same title, and what their first line speaks of.
KIND = {
    "gerais": ([], ""),
    "telas": (["filme", "série", "série de televisão", "personagem", "telessérie", "franquia"],
              r"filme|série|cinema|cineasta|diretor|ator|atriz|personagem|sitcom|seriado|franquia|telenovela|minissérie|roteirist|produtor|pel[ií]cula|estúdio|oscar|televis"),
    "musica": (["canção", "álbum", "banda", "cantor", "cantora", "músico", "instrumento musical", "dupla", "música"],
               r"canç|álbum|disco|banda|cantor|músic|compositor|dupla|grupo|gênero|instrumento|single|sambista|rapper|DJ|orquestra|festival|dança|ritmo|escola de samba"),
    "desenhos": (["desenho animado", "série animada", "filme", "série", "personagem", "série de televisão", "desenho", "Disney"],
                 r"anima|desenho|personagem|série|filme|quadrinhos|infantil|disney|programa|brinquedo|televis|apresentador|dublador"),
    "historia": (["mitologia", "imperador", "rei", "político", "história", "presidente", "deus", "deusa", "faraó"],
                 r"mitolog|deus|rei |rainha|imperador|imperatriz|guerra|batalha|presidente|político|históri|século|império|revol|general|militar|faraó|her[óo]i|civiliza|povo|criatura|filósofo|civilização|antig|governo|partido|constitui|tratado|monumento|movimento|titã|ninfa|lend|folclor|ditad|nav[ei]"),
    "comida": (["culinária", "comida", "prato", "doce", "bebida", "fruta", "planta", "queijo", "pão"],
               r"aliment|comida|prato|culinár|doce|bebida|fruta|legume|verdura|tempero|especiaria|queijo|p[aã]o|bolo|molho|carne|peixe|massa|sobremesa|planta|cozinha|gastron|sopa|salgado|gr[aã]o|cereal|utens[ií]lio"),
    "natureza": (["animal", "planta", "ave", "peixe", "árvore", "mineral", "inseto", "dinossauro", "flor"],
                 r"animal|esp[eé]cie|g[eê]nero|fam[ií]lia|planta|[aá]rvore|ave|peixe|mam[ií]fero|r[eé]ptil|anf[ií]bio|inseto|flor|fruto|mineral|rocha|pedra|dinossauro|fen[oô]meno|clima|vento|estrela|planeta|constela|bioma|floresta|fungo|crust|molusco|arac"),
    "esportes": (["esporte", "desporto", "futebolista", "basquetebolista", "tenista", "lutador", "atleta", "piloto", "voleibolista"],
                 r"esport|desport|atlet|jogador|piloto|lutador|boxe|t[eê]nis|basquet|v[oô]lei|futs|nata[cç]|olimp|campeon|campe[aã]|equipe|clube|torneio|corrida|autom[oó]|modalidade|gin[aá]st|surf|skat|judo|judoca|treinador|est[aá]dio|circuito"),
    "internet": (["software", "aplicativo", "site", "youtuber", "empresa", "linguagem de programação", "rede social", "meme", "internet"],
                 r"software|aplicativo|programa|site|s[ií]tio|plataforma|rede social|youtube|influenc|criador|empresa|computa|inform[aá]tica|tecnolog|internet|meme|linguagem|sistema operacional|celular|telefone|console|dispositivo|navegador|jogo|humorista|apresentador"),
    "mundo": (["país", "cidade", "ilha", "rio", "montanha", "monumento", "povo", "língua", "moeda", "capital"],
              r"pa[ií]s|cidade|capital|ilha|rio|montanha|serra|lago|mar|deserto|vulc[aã]o|monumento|museu|parque|povo|etnia|l[ií]ngua|idioma|moeda|bairro|estado|prov[ií]ncia|regi[aã]o|munic[ií]pio|praia|ponte|torre|castelo|templo|igreja|pra[cç]a|munic|territ[oó]rio|continente|festa"),
}


# Things of every day: whatever has a page with its name exists, and it is the question that says if it fits.
PLAIN = re.compile(r"era-(antigo|roupa|oficio|castelo|arma|egito|roma|america|colonia|titulo|guerreiro|desastre|seculo2.|documento|periodo|cidade|ruina|imperio|dinastia|escravidao|vargas|ditadura|moeda|primeira)$|toon-(lanche|colecao|boneca)$|"
                   r"som-(corda|sopro|marca|show|ouvir|oficio|estilo|festival|classica)$|tela-(cinema|profissao|genero|estudio)$")
# Anybody or anything from any story: looked for in the pages of all of them.
POOL = {**{f"toon-{i}": "toon-" for i in "princesa ajudante vilao pai crianca rato monstro lugar objeto".split()}, **{f"tela-{i}": "tela-" for i in "assassino objeto veiculo lugar".split()}}


@lru_cache(4)
def pool(start):
    out = {}
    for q in QUESTIONS:
        if q.id.startswith(start) and q.id not in POOL:
            out.update({title: loose(text) for title, text in (read("pages", q.id) or {}).items()})
    return out


def about(texts, what):
    """Of all those pages, the ones about what the line that explains speaks of."""
    said = {w for w in words_of(what) if len(w) > 3}
    return {t: x for t, x in texts.items() if said & {w for w in words_of(t.split(": ", 1)[1]) if len(w) > 3 and w not in COMMON}}


COMMON = set("lista personagens list characters character film series filme serie television animated animada personagem temporada season episodes".split())


def hands(letter, pack):
    """{question: [lines]} of one hand."""
    out, at, bad = defaultdict(list), None, []
    for f in sorted(FOLDER.glob(f"{letter}-{pack}*.txt")):
        for line in f.read_text(encoding="utf-8-sig").splitlines():
            line = line.strip()
            if line.startswith("#") and "|" not in line:
                at = line.lstrip("# ").strip()
            elif line and at:
                out[at].append(line)
            elif line:
                bad.append(f"{f.name}: {line[:60]}")
    return out, bad


def number(s):
    return max(0.0, min(100.0, float(s.strip().replace(",", ".") or 0)))


def items_of(lines, cells):
    out, seen, bad = [], {}, []
    for line in lines:
        c = [x.strip() for x in line.split("|")]
        try:
            name, forms, many, pride = c[0], [f.strip() for f in c[1].split(";") if f.strip()], number(c[2]), min(3.0, number(c[3]))
        except (IndexError, ValueError):
            bad.append(line[:80])
            continue
        if not key(name) or len(name) > 70:
            bad.append(line[:80])
            continue
        if old := seen.get(key(name)):
            old["forms"] += forms
            continue
        seen[key(name)] = it = {"name": name.replace(";", ","), "forms": forms, "many": many, "pride": pride, "what": c[4] if cells == 5 and len(c) > 4 else ""}
        out.append(it)
    return out, bad


def join(a, b):
    """The same thing written by two hands is one answer; a form shared by several decides nothing."""
    names, forms = {key(i["name"]): i for i in a}, defaultdict(list)
    for i in a:
        for f in {key(f) for f in i["forms"]}:
            forms[f].append(i)
    out = [{**i, "votes": [i["many"]], "prides": [i["pride"]], "hands": "a"} for i in a]
    mine = {id(i): o for i, o in zip(a, out)}
    others = {key(i["name"]) for i in b}
    for i in b:
        k = key(i["name"])
        hit = names.get(k) or (forms[k][0] if len(forms.get(k, [])) == 1 else None)
        if not hit:
            near = {id(names[key(f)]): names[key(f)] for f in i["forms"] if key(f) in names and key(f) not in others}
            hit = next(iter(near.values())) if len(near) == 1 else None
        if hit:
            o = mine[id(hit)]
            o["forms"] += [i["name"], *i["forms"]]
            if o["hands"] == "a":
                o["votes"].append(i["many"])
                o["prides"].append(i["pride"])
                o["hands"] = "ab"
        else:
            out.append({**i, "votes": [i["many"]], "prides": [i["pride"]], "hands": "b"})
    return out


def loose(text):
    return f" {' '.join(words_of(text))} "


def words_of(text):
    return re.findall(r"[^\W_]+", re.sub(r"['’`´.]", "", plain(text)))


def inside(texts, i):
    """The page about the subject that has this name written in it."""
    for f in [i["name"], *i["forms"]]:
        look = f" {' '.join(words_of(f))} "
        if len(look) > 4:
            for title, text in texts.items():
                if look in text:
                    return title
    return None


def page_of(pack, i, anything=False, who=False):
    """A page about this very thing: the title with its kind first, then the plain title when its first line speaks of the subject."""
    kinds, speaks = (["personagem", "Disney"], "personagem|fict[ií]ci") if who else KIND[pack]
    for f in [i["name"], *i["forms"][:6]]:
        # A short form alone may be the name of something else altogether.
        if len(key(f)) < 3 or f != i["name"] and len(f.split()) < 2:
            continue
        for k in kinds:
            p = wiki.find(f"{f} ({k})")
            if p and p["exact"] and not p["amb"]:
                return p
        p = wiki.find(f)
        if p and not p["amb"] and p["title"] and (anything or re.search(speaks, p["text"], re.I)):
            if f == i["name"] or key(i["name"]) in key(p["title"]) or key(p["title"]) in key(i["name"]):
                return p
    return None


def rare_of(pack):
    """The one rare answer of each of twelve people who like the subject: the same kind of people the older packs were measured with."""
    out = {}
    for f in sorted(FOLDER.glob(f"rare-{pack}*.txt")):
        for line in f.read_text(encoding="utf-8-sig").splitlines():
            qid, _, said = line.partition(":")
            out[qid.strip()] = [x.strip(" .") for x in said.split(";") if x.strip(" .")]
    return out


def crowd_of(lines, fans=()):
    fast, smart = [], []
    for line in lines:
        said, _, rare = line.partition("|")
        row = [x.strip(" .") for x in re.split(r"[;]", re.sub(r"^\s*(?:\d+[.)]|[\w .]{2,20}:)\s*", "", said)) if x.strip(" .-")]
        if row:
            fast.append(row[:9])
        if rare.strip(" .-"):
            smart.append(rare.strip(" ."))
    return {"fast": fast, "smart": list(fans) or smart, "blank": sum(1 for line in lines if not line.partition("|")[0].strip(" -"))}


def make(q, a, b, c, gone):
    items = [i for i in join(a, b) if key(i["name"]) not in gone]
    texts = {title: loose(text) for title, text in (read("pages", q.id) or {}).items()}
    for i in items:
        i["name"] = i["name"][:1].upper() + i["name"][1:]
        i["forms"] = list(dict.fromkeys(f for f in i["forms"] if key(f) != key(i["name"])))
        # Someone from inside a story, or a song by somebody, is looked for in the pages about it: a title alone may be another thing.
        # With no dump on disk there is only the list of titles: no first line to read, and two hands plus a judge do that part.
        blind = not wiki.DB["p"].exists()
        p = None if q.pack != "historia" and subjects(q) or q.exact else page_of(q.pack, i, blind or bool(PLAIN.match(q.id)), q.id in POOL)
        i["page"], i["views"], i["from"], i["refs"] = p["title"] if p else "", p["views"] if p else 0, ["models", "titles"] if p and blind else ["models"], []
        near = texts or q.id in POOL and about(pool(POOL[q.id]), i["what"])
        title = near and inside(near, i) or q.id in POOL and len(i["name"].split()) > 1 and inside(pool(POOL[q.id]), i)
        if not p and title:
            i["refs"], i["views"] = [title], (wiki.find(i["name"]) or {"views": 0})["views"]
    # "The Lion King (2019)" is also called without what is in brackets, when nobody else has that name.
    taken = Counter(key(n) for i in items for n in {i["name"], *i["forms"]})
    for i in items:
        bare = re.sub(r"\s*\([^)]*\)$|: (?:a )?(?:série|filme)(?: de \d{4})?$| de (?:19|20)\d\d$", "", i["name"])
        if bare != i["name"] and not taken[key(bare)]:
            i["forms"].append(bare)
    if q.rule:
        items = [i for i in items if any(passes(q.rule, f) for f in [i["name"], *i["forms"]])]
    save("crowd", q.id, c)
    save("judge", q.id, {"version": 2, "raw": len(items), "good": [{k: i[k] for k in ("name", "forms", "what", "from", "page", "refs", "views")} for i in items], "bad": {}, "merged": 0})
    fast, first, smart, lost = rank.crowd_counts(q, items)

    def by_order(values):
        at = {n: r for r, n in enumerate(sorted(range(len(items)), key=lambda n: -values[n]))}
        return [1 - at[n] / max(1, len(items) - 1) for n in range(len(items))]

    freq, seen = by_order([freq_of(i["name"]) for i in items]), by_order([i["views"] for i in items])
    out = []
    for n, i in enumerate(items):
        # Who did not write it at all also gave an opinion: almost nobody would say it.
        votes = i["votes"] + [0.1] * (2 - len(i["votes"]) if a and b else 0)
        judge = statistics.mean(rank.lg(v + 0.05) for v in votes)
        people = rank.lg(100 * (0.6 * first[n] + 0.4 * fast[n]) + 0.4)
        signal = -1.2 + 2.0 * (0.5 * freq[n] + 0.5 * seen[n])
        out.append({"name": i["name"], "forms": i["forms"], "what": i["what"], "from": i["from"], "page": i["page"], "refs": i["refs"], "views": i["views"],
                    "score": round(0.65 * judge + 0.25 * people + 0.10 * signal, 3), "judge": round(10 ** judge, 2), "crowd": round(100 * fast[n], 1), "smart": round(100 * smart[n], 1),
                    "freq": freq_of(i["name"]), "pride": round(statistics.mean(i["prides"]), 2), "hands": i["hands"]})
    out.sort(key=lambda o: -o["score"])
    save("rank", q.id, {"version": 2, "items": out, "tail": [], "lost": lost.most_common(30)})
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    doubt = json.loads(DOUBT.read_text(encoding="utf-8")) if DOUBT.exists() else {"sheet": {}, "no": {}, "ok": {}}
    if args[0] == "settle":
        count = {"no": 0, "ok": 0}
        for f in args[1:]:
            for line in open(f, encoding="utf-8-sig"):
                cells = [c.strip() for c in line.split("|")]
                if len(cells) > 1 and cells[0] in doubt["sheet"]:
                    q, name = doubt["sheet"][cells[0]]
                    kind = "no" if cells[1].lower().startswith("n") else "ok"
                    doubt[kind].setdefault(q, []).append(key(name))
                    count[kind] += 1
                    if kind == "ok" and len(cells) > 2 and cells[2]:
                        export.TELL.setdefault(q, {})[name] = ["ok", cells[2].rstrip(".")[:110], "seen"]
            # Whoever read the sheet only wrote about what was wrong: the rest was read and is right as it is.
            read_too = Path(str(f).replace("ok-", "doubt-"))
            for line in open(read_too, encoding="utf-8") if read_too.exists() and read_too != Path(f) else []:
                cells = [c.strip() for c in line.split("|")]
                if len(cells) > 1 and cells[0] in doubt["sheet"]:
                    q, name = doubt["sheet"][cells[0]]
                    if key(name) not in doubt["no"].get(q, []):
                        if key(name) not in doubt["ok"].setdefault(q, []):
                            doubt["ok"][q].append(key(name))
                        if len(cells) > 2 and cells[2]:
                            export.TELL.setdefault(q, {}).setdefault(name, ["ok", cells[2].rstrip(".")[:110], "seen"])
        DOUBT.write_text(json.dumps(doubt, ensure_ascii=False), encoding="utf-8")
        (WORK / "work" / "tell.json").write_text(json.dumps(export.TELL, ensure_ascii=False), encoding="utf-8")
        print(count)
        return
    sheet, total = [], defaultdict(int)
    packs = [p for p in args if p in KIND]
    for pack in packs:
        (a, bad_a), (b, bad_b), (c, _) = hands("a", pack), hands("b", pack), hands("c", pack)
        ids, rare = {q.id for q in QUESTIONS if q.pack == pack}, rare_of(pack)
        print(pack, "a", len(a), "b", len(b), "c", len(c), "of", len(ids), "| unknown:", sorted((set(a) | set(b) | set(c)) - ids), bad_a[:3], bad_b[:3])
        for q in QUESTIONS:
            if q.pack != pack or q.id not in a:
                continue
            (ia, x), (ib, y) = items_of(a[q.id], 5), items_of(b.get(q.id, []), 4)
            if args[0] == "check":
                print(f"  {q.id}: a {len(ia)} b {len(ib)} people {len(c.get(q.id, []))}", x[:2] or "", y[:2] or "")
                continue
            got = make(q, ia, ib, crowd_of(c.get(q.id, []), rare.get(q.id, ())), set(doubt["no"].get(q.id, [])))
            total["answers"] += len(got)
            total["both"] += sum(i["hands"] == "ab" for i in got)
            total["page"] += bool(got) and sum(bool(i["page"] or i["refs"]) for i in got)
            known = set(doubt["ok"].get(q.id, []))
            top = {key(i["name"]) for i in export.build(q)[2] if i["points"] in (15, 100)} if args[0] == "doubt" else set()
            alone = [i for i in got if (key(i["name"]) in top or i["hands"] != "ab" and not i["page"] and not i["refs"] and not i["crowd"]) and key(i["name"]) not in known]
            total["alone"] += len(alone)
            if args[0] == "doubt" and alone:
                sheet.append(f"\n## {q.text} ({q.what})")
                for i in alone:
                    n = str(len(doubt["sheet"]) + 1)
                    doubt["sheet"][n] = [q.id, i["name"]]
                    sheet.append(f"{n}|{i['name']}" + (f"|{i['what']}" if i["what"] else ""))
    if args[0] == "doubt":
        open(args[1], "w", encoding="utf-8").write("\n".join(sheet) + "\n")
        DOUBT.write_text(json.dumps(doubt, ensure_ascii=False), encoding="utf-8")
    print(dict(total))
    _ = plain


if __name__ == "__main__":
    main()
