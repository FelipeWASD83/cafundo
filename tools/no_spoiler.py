"""A copy of the data with every question and answer hidden, for photos that can be shown to somebody who wants to play.

    python tools/no_spoiler.py FOLDER      then run photos with CAFUNDO_DATA=FOLDER
"""
import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TIERS = {10: "bem lembrada", 30: "lembrada", 60: "pouco lembrada", 85: "quase esquecida", 100: "de dar orgulho", 15: "que engana"}
KEEP = {"id", "theme", "level", "reverse", "tied"}


def hidden(q):
    out = {k: v for k, v in q.items() if k in KEEP}
    out |= {"text": "Aqui aparece a pergunta", "what": "E aqui, o que vale como resposta."}
    out["answers"] = [[f"Resposta {TIERS[a[1]]} {n}", a[1], "", "uma linha dizendo o que é", "exemplo"] for n, a in enumerate(q["answers"], 1)]
    return out


def main():
    to = Path(sys.argv[1])
    shutil.rmtree(to, ignore_errors=True)
    shutil.copytree(ROOT / "data", to)
    for f in to.glob("**/perguntas/*.json"):
        f.write_text(json.dumps([hidden(q) for q in json.loads(f.read_text(encoding="utf-8"))], ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    main()
