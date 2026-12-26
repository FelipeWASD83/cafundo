"""One line telling what each rare answer is, and a second opinion on whether it is right.

    python tell.py [ids or packs...]      needs rank; writes .forge/work/tell.json
"""
import json
import sys

import export
from forge import QUESTIONS, read
from llm import LUNA, SONNET, WORK, ask, many, spent

PROMPT = """Jogo brasileiro de conhecimentos gerais. Pergunta: "{text}"
O que vale: {what}

Para cada resposta numerada, uma linha: número|ok ou não|o que é
- "ok" se ela existe e atende à pergunta; "não" se não existe, se é outra coisa ou se o critério não aceita.
- "o que é": até 12 palavras simples, em português, para quem nunca ouviu falar. Um fato que ajude a situar (de onde, de quando, para que serve, de que obra). Sem repetir o nome, sem "é um", sem ponto final, sem opinião. Se não tiver certeza do fato, deixe vazio.

{lines}"""


def told(q, model, names, tag):
    out = {}
    for at in range(0, len(names), 60):
        part = names[at:at + 60]
        text = ask(model, PROMPT.format(text=q.text, what=q.what, lines="\n".join(f"{n}. {a}" for n, a in enumerate(part, 1))), tag=tag)
        for line in text.splitlines():
            cells = [c.strip() for c in line.split("|")]
            if len(cells) > 2 and cells[0].rstrip(".").isdigit() and 0 < int(cells[0].rstrip(".")) <= len(part):
                out[part[int(cells[0].rstrip(".")) - 1]] = ["no" if cells[1].lower().startswith("n") else "ok", cells[2].rstrip(".")[:110]]
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    wanted = set(sys.argv[1:])
    qs = [q for q in QUESTIONS if (not wanted or q.id in wanted or q.pack in wanted) and read("rank", q.id) and q.city is None and not q.exact]
    path = WORK / "work" / "tell.json"
    # The rare ones, asked twice: whoever is refused in the first turn gives its place to another, who has to be looked at too.
    for _ in range(3):
        jobs = []
        for q in qs:
            got = export.build(q)
            if got is None:
                continue
            old = export.TELL.get(q.id, {})
            items = got[2]
            best = [i["name"] for i in items if i["points"] == 100 and len(old.get(i["name"], [])) < 3]
            rest = [i["name"] for i in items if i["points"] in (15, 60, 85) and not i["what"] and i["name"] not in old]
            # In the packs, what has a page of its own was already checked twice: the cheap one only writes the line.
            if q.pack != "gerais":
                paged = {i["name"] for i in items if i.get("page") or i["name"] in export.TITLES}
                rest += [n for n in best if n in paged and n not in old]
                best = [n for n in best if n not in paged]
            jobs += [(q, SONNET, best, "tell-best")] * bool(best) + [(q, LUNA, rest, "tell")] * bool(rest)
        if not jobs:
            break
        for (q, model, *_), lines in zip(jobs, many([lambda j=j: told(*j) for j in jobs], 40)):
            for name, line in (lines or {}).items():
                # The third cell marks what the better judge has seen.
                export.TELL.setdefault(q.id, {})[name] = line + ["seen"] * (model == SONNET)
        path.write_text(json.dumps(export.TELL, ensure_ascii=False), encoding="utf-8")
        print(len(jobs), f"jobs, US$ {spent():.2f}", flush=True)
    for q in qs:
        no = [n for n, l in export.TELL.get(q.id, {}).items() if l[0] == "no" and len(l) > 2]
        if no:
            print(f"{q.id}: {', '.join(no)}")


if __name__ == "__main__":
    main()
