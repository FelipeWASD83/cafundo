"""What somebody who never saw the lists wrote and the game refused, for a person to judge.

    python refused.py FILE... [--turn B]    lines "id: answer; answer"; prints the share and, for each refusal, what is near it.
                                            With --turn, the first answer of each is kept as what they find most obvious.
"""
import json
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import export
from forge import QUESTIONS, save
from llm import ROOT, WORK
from text import key


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    turn = args[args.index("--turn") + 1] if "--turn" in args else None
    given = {}
    for f in (args[:args.index("--turn")] if turn else args):
        for line in Path(f).read_text(encoding="utf-8").splitlines():
            q, colon, rest = line.partition(":")
            if colon:
                given[q.strip()] = list({key(a): a.strip() for a in rest.split(";") if key(a)}.values())
    table = WORK / "refused.json"
    table.write_text(json.dumps(given, ensure_ascii=False), encoding="utf-8")
    got = json.loads(subprocess.run([ROOT / "target/release/cafundo-check.exe", "blind", table], capture_output=True, encoding="utf-8", check=True).stdout)
    count = defaultdict(lambda: [0, 0])
    for q in QUESTIONS:
        if q.id not in got:
            continue
        count[q.pack][0] += got[q.id]["taken"]
        count[q.pack][1] += len(got[q.id]["refused"])
        first = next((p for p in got[q.id]["places"] if p[0] == given[q.id][0]), None)
        ours = export.build(q)
        if turn:
            save("blind", f"{q.id}.{turn}", {"obvious": ours[0]["answers"][first[2]][0] if first else given[q.id][0], "right": []})
        if not got[q.id]["refused"] and first and first[2] == 0:
            continue
        print(f"\n{q.id} | {q.text} | {q.what}" + ("" if first and first[2] == 0 else f"\n   primeira dele: {given[q.id][0]} ({first[2] + 1 if first else 'recusada'}); nossa: {ours[0]['answers'][0][0]}"))
        for name, why in got[q.id]["refused"]:
            k = key(name)
            near = [a[0] for a in ours[0]["answers"] if k in key(a[0] + a[2]) or len(a[0]) > 4 and key(a[0]) in k][:4]
            print(f"   {name}  [{why[:70]}]  {near or ''}")
    for pack, (taken, lost) in count.items():
        print(f"{pack}: {taken} taken, {lost} refused, {100 * lost / (taken + lost):.2f}%")


if __name__ == "__main__":
    main()
