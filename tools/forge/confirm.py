"""Finds a page that speaks of every answer worth 100 that has no source yet: the local copies first, then the search of
Wikipedia, always with the subject of the question together. What is not found cannot be worth 100.

    python confirm.py        after export.py; writes .forge/work/confirm.json
"""
import json
import re
import sqlite3
import time
import urllib.error
import urllib.parse
import urllib.request

import export
from forge import QUESTIONS, read
from llm import WORK
from text import key, plain

PAUSE = 5       # seconds between requests: the search has a tight limit and asks to be respected
OUT = WORK / "work" / "confirm.json"
ANCHOR = {"anime": "anime", "jogos": "jogo eletrônico", "futebol": "futebol", "biblia": "Bíblia", "telas": "filme", "musica": "música", "desenhos": "desenho animado", "historia": "história", "comida": "culinária", "natureza": "natureza", "esportes": "esporte", "internet": "internet", "mundo": "geografia", "gerais": ""}


def search(lang, name, more):
    url = f"https://{lang}.wikipedia.org/w/api.php?" + urllib.parse.urlencode({"action": "query", "list": "search", "srsearch": f'"{name}" {more}'.strip(), "srlimit": 3, "format": "json"})
    for _ in range(6):
        time.sleep(PAUSE)
        try:
            found = json.load(urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "word-list-check/1.0"}), timeout=20)).get("query", {}).get("search")
            if found is not None:
                break
        except urllib.error.HTTPError as error:
            wait = error.headers.get("retry-after", "")
            time.sleep(int(wait) + 1 if wait.isdigit() else 30)
        except OSError:
            time.sleep(10)
    else:
        raise SystemExit("Wikipedia does not answer")
    want = plain(name)
    for f in found:
        text = plain(re.sub(r"<[^>]+>", "", f["snippet"]))
        if want in text or want in plain(f["title"]):
            return ("Wikipédia: " if lang == "pt" else "Wikipédia em inglês: ") + f["title"]
    return None


def subject(q):
    names = re.findall(r"(?:de|da|do) ((?:Os |O |A )?[A-Z][\w!'-]+(?: (?:[A-Z][\w!'-]+|x|do|de|no|to|of|on))*)", q.text)
    return f'"{names[0]}"' if names and q.pack != "gerais" else ANCHOR[q.pack]


def main():
    out = json.loads(OUT.read_text(encoding="utf-8")) if OUT.exists() else {}
    jobs = []
    wiki, dic = (sqlite3.connect(f"file:{(WORK / f).as_posix()}?mode=ro", uri=True) for f in ("ptwiki.sqlite", "ptwikt.sqlite"))
    for q in QUESTIONS:
        if not read("rank", q.id) or not (got := export.build(q)):
            continue
        for a in got[0]["answers"]:
            if a[1] == 100 and (not a[4] or a[4] == "?") and f"{q.id}/{a[0]}" not in out:
                word = " " not in a[0]
                page = word and dic.execute("select title from pages where k = ?", (key(a[0]),)).fetchone()
                if page:
                    out[f"{q.id}/{a[0]}"] = "Wikcionário"
                elif not word and (page := wiki.execute("select title from pages where k = ? and amb = 0", (key(a[0]),)).fetchone()):
                    out[f"{q.id}/{a[0]}"] = "Wikipédia: " + page[0]
                else:
                    jobs.append((q, a[0]))
    for q, n in jobs:
        page = search("pt", n, subject(q)) or search("en", n, subject(q))
        out[f"{q.id}/{n}"] = page or ""
        print(q.id, n, "->", page, flush=True)
        OUT.write_text(json.dumps(out, ensure_ascii=False, indent=0), encoding="utf-8")
    OUT.write_text(json.dumps(out, ensure_ascii=False, indent=0), encoding="utf-8")
    print(len(out), "looked for,", sum(1 for v in out.values() if v), "found")


if __name__ == "__main__":
    main()
