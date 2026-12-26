"""Rare answers written to a sheet for somebody else to describe and check, and what they wrote read back.

    python sheet.py write FILE packs...     what is worth 100 (or is a trap) and has no line yet
    python sheet.py read FILE...            lines "number|ok or no|what it is"
"""
import json
import sys
from pathlib import Path

import export
from forge import QUESTIONS, read
from llm import WORK


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    index = WORK / "agent" / "sheet.json"
    known = json.loads(index.read_text(encoding="utf-8")) if index.exists() else {}
    if sys.argv[1] == "write":
        out, n = [], len(known)
        for q in QUESTIONS:
            if q.pack not in sys.argv[3:] or not read("rank", q.id) or not (got := export.build(q)):
                continue
            old = export.TELL.get(q.id, {})
            names = [i["name"] for i in got[2] if i["points"] in (15, 100) and len(old.get(i["name"], [])) < 3 and (i["points"] == 100 or not i["what"]) and (i["name"] not in old or not i.get("page"))]
            if names:
                out.append(f"\n## {q.text} ({q.what})")
            for name in names:
                n += 1
                known[str(n)] = [q.id, name]
                out.append(f"{n}|{name}")
        Path(sys.argv[2]).write_text("\n".join(out) + "\n", encoding="utf-8")
        index.write_text(json.dumps(known, ensure_ascii=False), encoding="utf-8")
        print(sum("|" in l for l in out), "to describe")
        return
    count = no = 0
    for f in sys.argv[2:]:
        for line in Path(f).read_text(encoding="utf-8").splitlines():
            cells = [c.strip() for c in line.split("|")]
            if len(cells) > 2 and cells[0] in known:
                q, name = known[cells[0]]
                bad = cells[1].lower().startswith("n")
                export.TELL.setdefault(q, {})[name] = ["no" if bad else "ok", cells[2].rstrip(".")[:110], "seen"]
                count, no = count + 1, no + bad
    (WORK / "work" / "tell.json").write_text(json.dumps(export.TELL, ensure_ascii=False), encoding="utf-8")
    print(count, "read,", no, "refused")


if __name__ == "__main__":
    main()
