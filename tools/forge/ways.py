"""Other ways of writing the answers, given by somebody outside, turned into a review.

    python ways.py FILE      lines "id | answer | form; form" or "id | + | new answer; form"; writes review/formas.txt
"""
import sys
from collections import defaultdict
from pathlib import Path

import export
from forge import QUESTIONS
from text import key


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    said = defaultdict(list)
    for line in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.split("|")]
        if len(cells) == 3:
            said[cells[0]].append((cells[1], [f.strip().replace(",", " ").replace(">", " ") for f in cells[2].split(";") if f.strip()]))
    out, forms, new, clash, lost = [], 0, 0, [], []
    for q in QUESTIONS:
        if q.id not in said:
            continue
        owner = {}
        answers = {key(a[0]): a[0] for a in export.build(q)[0]["answers"]}
        for a in export.build(q)[0]["answers"]:
            for f in [a[0], *a[2].split(";")]:
                owner.setdefault(key(f), a[0])
        for name, ways in said[q.id]:
            if name == "+":
                ways = [w for w in ways if key(w) not in owner]
                if ways and len(key(ways[0]).split()) < 9:
                    out.append(f"{q.id}: add={ways[0]}|60|{','.join(ways[1:])}|")
                    owner.update({key(w): ways[0] for w in ways})
                    new += 1
                continue
            if key(name) not in answers:
                lost.append(f"{q.id}: {name}")
                continue
            clash += [f"{q.id}: {w} ({name} / {owner[key(w)]})" for w in ways if owner.get(key(w), answers[key(name)]) != answers[key(name)]]
            ways = [w for w in ways if key(w) and key(w) not in owner]
            if ways:
                owner.update({key(w): answers[key(name)] for w in ways})
                out.append(f"{q.id}: form={answers[key(name)]}>{','.join(ways)}")
                forms += len(ways)
    (export.REVIEW / "formas.txt").write_text("# Outros jeitos de escrever, dados por quem não fez as listas.\n" + "\n".join(out) + "\n", encoding="utf-8", newline="\n")
    print(forms, "forms,", new, "new answers,", len(clash), "clashes,", len(lost), "unknown names")
    print("\n".join(clash[:60] + lost[:20]))


if __name__ == "__main__":
    main()
