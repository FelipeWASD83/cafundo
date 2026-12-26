"""Which answers have a page (or a redirect) in the English Wikipedia: a source for foreign names.

    python titles.py        reads .forge/lists/enwiki-titles.gz, writes .forge/work/titles.json
"""
import gzip
import json
import re

from llm import WORK
from text import key

OUT = WORK / "work" / "titles.json"


def main():
    want = {}
    for p in (WORK / "work" / "rank").glob("*.json"):
        for i in json.loads(p.read_text(encoding="utf-8"))["items"]:
            if not i.get("page"):
                for f in [i["name"], *i["forms"]]:
                    # One common word would match some page by accident.
                    if len(f.split()) > 1 or len(key(f)) > 7:
                        want.setdefault(key(f), set()).add(i["name"])
    out = {}
    with gzip.open(WORK / "lists" / "enwiki-titles.gz", "rt", encoding="utf-8") as f:
        next(f)
        for line in f:
            title = line.rstrip("\n").replace("_", " ")
            plain = title if title.isascii() else None
            k = re.sub(r"[^a-z0-9]", "", title.lower()) if plain else key(title)
            for name in want.get(k, ()):
                out.setdefault(name, title)
    OUT.write_text(json.dumps(out, ensure_ascii=False), encoding="utf-8")
    print(len(want), "names,", len(out), "with a page")


if __name__ == "__main__":
    main()
