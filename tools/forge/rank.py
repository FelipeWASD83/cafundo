"""How likely a Brazilian is to remember each answer: place in the list, step of rarity, trap.

    python rank.py [ids or packs...]        needs crowd, gather and judge; writes .forge/work/rank
"""
import json
import math
import re
import statistics
import sys
from collections import Counter

from forge import QUESTIONS, candidates, city_pool, freq_of, path, read, rule_text, save
from lexicon import by_first, common
from llm import HAIKU, LUNA, ask, many, spent
from text import key, passes, plain

PROMPT = """Você estima quanto uma resposta é lembrada num jogo brasileiro.

Pergunta: "{text}"
O que vale: {what}

Imagine 100 {who} com 25 segundos cada um para dizer respostas. Para cada item abaixo, dê dois números:
1) QUANTOS desses 100 diriam essa resposta NESTA pergunta (0 a 100, use decimais abaixo de 3, como 0.4). Não é quanto a palavra é conhecida ou pesquisada: é quanto ela vem à cabeça para esta pergunta. Banana vem muito mais que jabuticaba, mesmo que jabuticaba tenha mais visitas na Wikipédia. Diferencie bem: poucos itens passam de 30, muitos ficam abaixo de 2.
2) ORGULHO de 0 a 3 de ter lembrado: 0 = sem graça (variação, detalhe técnico, nome que ninguém reconhece nem depois de ler), 1 = normal, 2 = "boa!", 3 = "caramba, é verdade, como não lembrei?": coisa que o brasileiro reconhece na hora em que lê, mas quase ninguém diria.

Uma linha por item, na mesma ordem, sem comentário: número|quantos|orgulho

{lines}"""

WHO = {"gerais": "brasileiros comuns, de todas as idades e regiões", "futebol": "brasileiros que gostam de futebol, sem serem especialistas",
       "anime": "brasileiros que gostam de anime, sem serem especialistas", "jogos": "brasileiros que gostam de videogame, sem serem especialistas",
       "biblia": "brasileiros que leem a Bíblia ou vão à igreja, sem serem estudiosos",
       "telas": "brasileiros que gostam de filme e série, sem serem especialistas", "musica": "brasileiros que gostam de música, sem serem especialistas",
       "desenhos": "brasileiros que cresceram vendo desenho, sem serem especialistas", "historia": "brasileiros que gostam de história e mitologia, sem serem especialistas"}


def valid(q):
    """Right answers with their signals: [{name, forms, what, from, page, views, pop}]"""
    if q.city is not None:
        import wiki
        out = []
        for c in city_pool(q).values():
            if q.rule and not passes(q.rule, c["name"]):
                continue
            uf = "/".join(sorted(set(c["ufs"])))
            out.append({"name": c["name"], "forms": [], "what": f"fica em {uf}", "from": ["ibge"], "page": "", "pop": c["pop"], "uf": uf})
        out.sort(key=lambda c: -c["pop"])
        _ = wiki
        return out
    if q.exact:
        pool, _ = candidates(q)
        said = common()
        out, seen = [], set()
        for i in pool.values():
            for form in by_first(i["name"]):
                if form not in seen and passes(q.rule, form):
                    seen.add(form)
                    out.append({"name": form, "forms": [], "what": "", "from": ["vero", *i["from"]], "page": ""})
        if q.id == "verbo-ir":
            out = [o for o in out if is_verb(o["name"])]
        top = sorted((w for w in said if w not in seen and passes(q.rule, w) and (q.id != "verbo-ir" or is_verb(w))), key=lambda w: -said[w])
        out += [{"name": w, "forms": [], "what": "", "from": ["vero"], "page": ""} for w in top[:max(30, 110 - len(out))]]
        return out
    data = read("judge", q.id)
    out = [dict(g) for g in data["good"]]
    merged, seen = [], {}
    for g in out:
        old = seen.get(key(g["name"]))
        if old:
            old["forms"] += g["forms"]
            old["from"] += g["from"]
            old["views"] = max(old["views"], g["views"])
            continue
        seen[key(g["name"])] = g
        merged.append(g)
    return merged


def is_verb(w):
    p = plain(w)
    if p.endswith("ir"):
        return w[:-2] + "indo" in common() or p in ("ir", "vir")
    return p.endswith("por") and w[:-2] + "ondo" in common() or w in ("pôr", "por")


def crowd_counts(q, items):
    """Share of the simulated people that said each one fast, how early, and the share that chose it to be rare."""
    data = read("crowd", q.id) or {"fast": [], "smart": []}
    at = {}
    for n, i in enumerate(items):
        for f in [i["name"], *i["forms"], *i.get("said", [])]:
            at.setdefault(key(f), n)
            at.setdefault(re.sub(r"s$", "", key(f)), n)
    fast, first, smart, lost = Counter(), Counter(), Counter(), Counter()
    for row in data["fast"]:
        got = set()
        for place, name in enumerate(row):
            n = at.get(key(name), at.get(re.sub(r"s$", "", key(name))))
            if n is None:
                lost[name] += 1
            elif n not in got:
                got.add(n)
                fast[n] += 1
                first[n] += max(0.0, 1 - place * 0.14)
    for name in data["smart"]:
        n = at.get(key(name), at.get(re.sub(r"s$", "", key(name))))
        if n is not None:
            smart[n] += 1
    people = max(1, len(data["fast"]))
    return ([fast[n] / people for n in range(len(items))], [first[n] / people for n in range(len(items))],
            [smart[n] / max(1, len(data["smart"])) for n in range(len(items))], lost)


def judges(q, items, order, models):
    """Asks for the estimates in groups; each group starts with the same anchors so that the numbers mean the same."""
    votes = [[] for _ in items]
    size = 90
    anchors = order[:12]
    groups = [order[:size]] + [anchors + order[i:i + size] for i in range(size, len(order), size)]
    jobs, meta = [], []
    for model, effort in models:
        for g in groups:
            lines = "\n".join(f"{k}. {items[n]['name']}" + (f" ({items[n]['what']})" if items[n]["what"] and q.city is None else "") for k, n in enumerate(shuffled(g, q.id), 1))
            prompt = PROMPT.format(text=q.text, what=q.what, who=WHO[q.pack], lines=lines)
            jobs.append(lambda salt, m=model, e=effort, p=prompt: ask(m, p, effort=e, max_tokens=12000, tag="rank", salt=salt))
            meta.append(shuffled(g, q.id))
    for g, job in zip(meta, jobs):
        for again in ("", "2", "3"):
            try:
                got = numbers(job(again), len(g))
            except RuntimeError as error:  # a filter that blocks a harmless question must not lose the other votes
                print("  ! ", q.id, str(error)[:60])
                got = {}
            if len(got) >= len(g) * .85:
                break
        for k, (many_say, pride) in got.items():
            votes[g[k]].append((many_say, pride))
    return votes


def numbers(text, n):
    """The estimates by position; some answers forget to number the lines, and then only a complete list is trusted."""
    full, bare = {}, []
    for line in (text or "").splitlines():
        m = re.match(r"\s*(\d+)[.)]?\s*\|\s*([\d.,]+)\s*%?\s*\|\s*(\d)\s*$", line)
        if m and 1 <= int(m[1]) <= n:
            full[int(m[1]) - 1] = (min(100.0, float(m[2].replace(",", "."))), int(m[3]))
        elif m := re.match(r"\s*([\d.,]+)\s*%?\s*\|\s*(\d)\s*$", line):
            bare.append((min(100.0, float(m[1].replace(",", "."))), int(m[2])))
    if bare and len(full) + len(bare) == n and len(bare) > len(full):
        rows = list(full.values()) + bare
        return dict(enumerate(rows))
    return full


def shuffled(g, salt):
    from forge import hash_int
    return sorted(g, key=lambda n: hash_int(f"{salt}{n}"))


def lg(x):
    return math.log10(x)


def rank_one(q, models=((HAIKU, "low"), (LUNA, "low"))):
    items = valid(q)
    fast, first, smart, lost = crowd_counts(q, items)
    # Signals that need nobody's opinion, brought to one scale by their own order.
    def by_order(values):
        rank = {n: r for r, n in enumerate(sorted(range(len(items)), key=lambda n: -values[n]))}
        return [1 - rank[n] / max(1, len(items) - 1) for n in range(len(items))]
    freq = by_order([freq_of(i["name"]) for i in items])
    seen = by_order([i.get("pop") or i.get("views", 0) for i in items])
    if q.exact:
        seen = freq
    if q.city is not None:
        freq = seen
    order = sorted(range(len(items)), key=lambda n: -(3 * first[n] + smart[n] + 0.2 * freq[n] + 0.3 * seen[n]))
    order = order[:170 if q.city is not None or q.exact else 260]
    votes = judges(q, items, order, models)
    out = []
    for n in order:
        if not votes[n]:
            votes[n].append((0.1, 1))
        judge = statistics.mean(lg(v[0] + 0.05) for v in votes[n])
        people = lg(100 * (0.6 * first[n] + 0.4 * fast[n]) + 0.4)
        signal = -1.2 + 2.0 * (0.5 * freq[n] + 0.5 * seen[n])
        score = 0.5 * judge + 0.35 * people + 0.15 * signal
        out.append({**items[n], "score": round(score, 3), "judge": round(10 ** judge, 2), "crowd": round(100 * fast[n], 1), "smart": round(100 * smart[n], 1),
                    "freq": freq_of(items[n]["name"]), "pride": round(statistics.mean(v[1] for v in votes[n]), 2)})
    out.sort(key=lambda o: -o["score"])
    if q.city is None and not q.exact:
        # Too far down to be asked about, but still right: it goes to the end of the line.
        for n in set(range(len(items))) - set(order):
            out.append({**items[n], "score": round(-1.4 + 0.15 * seen[n], 3), "judge": 0.1, "crowd": 0, "smart": 0, "freq": 0, "pride": 1})
        out.sort(key=lambda o: -o["score"])
    listed = {key(o["name"]) for o in out}
    tail = [i for i in items if key(i["name"]) not in listed]
    save("rank", q.id, {"version": 2, "items": out, "tail": tail, "lost": lost.most_common(30)})
    return out


def main():
    wanted = set(sys.argv[1:])
    qs = [q for q in QUESTIONS if not wanted or q.id in wanted or q.pack in wanted]
    before = spent()
    many([lambda q=q: rank_one(q) for q in qs if not path("rank", q.id).exists() or wanted], 12)
    print(f"rank: {len(qs)} questions, US$ {spent() - before:.2f} (total {spent():.2f})")


if __name__ == "__main__":
    main()
    _ = json, rule_text
