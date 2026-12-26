"""Second look at the accepted answers of a question, all together: the same thing under two names becomes one answer,
and what people said but nobody placed gets a place.

    python merge.py [ids or packs...]       rewrites .forge/work/judge (keeps the first version in "raw")
"""
import re
import sys

from forge import QUESTIONS, candidates, read, save
from llm import SONNET, ask, many, spent
from text import key

PROMPT = """Lista de respostas certas de um jogo brasileiro. Pergunta: "{text}" ({what})

Ache as linhas que são EXATAMENTE a mesma coisa com outro nome (nome curto e nome completo da mesma pessoa ou obra, grafia diferente, tradução, sinônimo, singular e plural, com e sem "The"). NÃO junte uma variedade com o tipo geral, nem duas coisas diferentes que se parecem.
Formatos, um por linha, só o que houver:
5=2          a linha 5 é a mesma coisa que a 2 (o nome mais usado no Brasil fica à direita)
7?2,9        a linha 7 é um nome incompleto que serve para a 2 e também para a 9 (duas coisas diferentes da lista)
As linhas marcadas com * foram ditas por jogadores e ainda não têm lugar. Para CADA uma delas responda uma linha: 12=2, 12?2,9, ou 12+ (é resposta certa e diferente de todas as outras), ou 12- motivo curto (não vale).
Nada além dessas linhas.

{lines}"""


def merge(q, model=SONNET, effort="low"):
    data = read("judge", q.id)
    if data is None or data.get("version") == 2:
        return
    raw = data.get("raw") or data["good"]
    good = [dict(g, forms=list(g["forms"]), **{"from": list(g["from"])}) for g in raw]
    # one entry for each name
    once = {}
    for g in good:
        old = once.setdefault(key(g["name"]), g)
        if old is not g:
            old["forms"] += g["forms"]
            old["views"] = max(old["views"], g["views"])
    good = list(once.values())
    pool, _ = candidates(q)
    known = {key(f) for g in good for f in [g["name"], *g["forms"], *g.get("said", [])]} | {key(b) for b in data["bad"] if pool.get(key(b), {"weight": 0})["weight"] < 3.5}
    lost = [i for k, i in pool.items() if i["weight"] >= 2 and k not in known and re.sub("s$", "", k) not in known]
    lost.sort(key=lambda i: -i["weight"])
    lost = lost[:60]
    if q.rule:
        from text import passes
        lost = [i for i in lost if passes(q.rule, i["name"])]
    good.sort(key=lambda g: key(g["name"]))
    lines = [f"{n}. {g['name']}" + (f" ({g['what'][:50]})" if g["what"] else "") for n, g in enumerate(good, 1)]
    lines += [f"{n}* {i['name']}" for n, i in enumerate(lost, len(good) + 1)]
    text = ask(model, PROMPT.format(text=q.text, what=q.what, lines="\n".join(lines)), effort=effort, max_tokens=12000, tag="merge")
    total = len(good)
    for i in lost:
        good.append({"name": i["name"], "forms": list(i["forms"]), "said": [], "what": "", "from": i["from"], "page": "", "views": 0, "new": True})
    same, shared, fine = {}, {}, set()
    for line in (text or "").splitlines():
        m = re.match(r"\s*(\d+)\*?\s*([=?+-])\s*(.*)", line)
        if not m or not 1 <= int(m[1]) <= len(good):
            continue
        n = int(m[1]) - 1
        if m[2] == "=" and (t := re.match(r"\d+", m[3])) and 1 <= int(t[0]) <= len(good) and int(t[0]) - 1 != n:
            same[n] = int(t[0]) - 1
        elif m[2] == "?":
            shared[n] = [int(t) - 1 for t in re.findall(r"\d+", m[3]) if 1 <= int(t) <= len(good) and int(t) - 1 != n]
        elif m[2] == "+":
            fine.add(n)
        elif m[2] == "-" and n >= total:
            data["bad"][good[n]["name"]] = m[3].strip()
    drop = set(range(total, len(good))) - fine
    for n, m in same.items():
        seen = {n}
        while m in same and m not in seen:
            seen.add(m)
            m = same[m]
        if m in seen:
            continue
        a, b = good[n], good[m]
        b["forms"] = list(dict.fromkeys(b["forms"] + [a["name"]] + a["forms"]))
        b["said"] = list(dict.fromkeys(b.get("said", []) + a.get("said", [])))
        b["from"] = list(dict.fromkeys(b["from"] + a["from"]))
        b["views"], b["page"], b["what"] = max(a["views"], b["views"]), b["page"] or a["page"], b["what"] or a["what"]
        if a.get("refs") and not b.get("refs"):
            b["refs"] = a["refs"]
        drop.add(n)
        drop.discard(m)
    for n, all_of in shared.items():
        all_of = [m for m in dict.fromkeys(all_of) if m not in drop]
        if len(all_of) > 1:
            for m in all_of:
                good[m]["forms"].append(good[n]["name"])
            drop.add(n)
    out = [g for n, g in enumerate(good) if n not in drop]
    for g in good:
        data["bad"].pop(g["name"], None) if g in out else None
    save("judge", q.id, {"version": 2, "raw": raw, "good": out, "bad": data["bad"], "merged": [f"{good[a]['name']} = {good[b]['name']}" for a, b in same.items()] + [f"{good[a]['name']} ? " + ", ".join(good[b]["name"] for b in bs) for a, bs in shared.items()] or ["-"]})


def main():
    wanted = set(sys.argv[1:])
    qs = [q for q in QUESTIONS if (not wanted or q.id in wanted or q.pack in wanted) and read("judge", q.id)]
    before = spent()
    many([lambda q=q: merge(q) for q in qs], 24)
    print(f"merge: {len(qs)} questions, US$ {spent() - before:.2f} (total {spent():.2f})")


if __name__ == "__main__":
    main()
