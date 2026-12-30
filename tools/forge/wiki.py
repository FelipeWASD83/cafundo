"""Portuguese Wikipedia and Wiktionary, read from the public dumps into one SQLite file. No network.

    python wiki.py wiktionary | wikipedia
"""
import bz2
import html
import json
import multiprocessing as mp
import re
import sqlite3
import sys
import threading
import time
import zlib
from functools import lru_cache

from llm import WORK
from text import key

LISTS = WORK / "lists"
DB = {"p": WORK / "ptwiki.sqlite", "t": WORK / "ptwikt.sqlite"}
SMALL = re.compile(r"<ref[^>/]*/>|<ref.*?</ref>|<!--.*?-->|<gallery.*?</gallery>|<[^>]+>", re.S)
BRACES = re.compile(r"\{\{[^{}]*\}\}|\{\|[^{}]*\|\}", re.S)
FILES = re.compile(r"\[\[(?:Ficheiro|Imagem|Arquivo|File|Image):(?:[^\[\]]|\[\[[^\[\]]*\]\])*\]\]", re.I)
LINK = re.compile(r"\[\[([^\[\]|#]+)(?:#[^\[\]|]*)?(?:\|([^\[\]]*))?\]\]")
CAT = re.compile(r"\[\[\s*Categoria\s*:\s*([^\]|]+)", re.I)


def intro(text):
    text = SMALL.sub("", html.unescape(text[:40000]))
    for _ in range(9):
        new = BRACES.sub("", text)
        if new == text:
            break
        text = new
    text = FILES.sub("", text)
    text = LINK.sub(lambda m: m[2] or m[1], text)
    text = re.sub(r"'{2,}|\[https?://\S+ ?([^\]]*)\]", r"\1", text)
    for line in text.split("\n"):
        line = line.strip()
        if line.startswith("=="):
            break
        if len(line) > 35 and line[0] not in "|!*#:;{}":
            return re.sub(r"\s+", " ", line)[:240]
    return ""


def digest(batch):
    out = []
    for page in batch:
        title = html.unescape(re.search(r"<title>(.*?)</title>", page)[1])
        ns = re.search(r"<ns>(\d+)</ns>", page)[1]
        if ns not in ("0", "14", "102"):
            continue
        redirect = re.search(r'<redirect title="([^"]*)"', page)
        if redirect:
            if ns == "0":
                out.append((title, html.unescape(redirect[1]), "", 0, "", b""))
            continue
        m = re.search(r"<text[^>]*>(.*?)</text>", page, re.S)
        text = m[1] if m else ""
        cats = [html.unescape(c).strip().replace("_", " ") for c in CAT.findall(text)]
        low = text[:3000].lower()
        amb = int("{{desambig" in low or "{{disambig" in low or "|desambiguação}}" in low or title.endswith("(desambiguação)"))
        listing = ns == "102" or title.startswith(("Lista d", "Anexo:")) or len(text) > 60000
        links = b""
        if listing and ns != "14":
            names = [n[0].strip().replace("_", " ") for n in LINK.findall(html.unescape(text)) if ":" not in n[0]]
            links = zlib.compress("\n".join(dict.fromkeys(names)).encode())
        out.append((title, "", "" if ns == "14" or amb else intro(text), amb, "\n".join(cats), links))
    return out


def pages(path):
    unpack, left, batch = bz2.BZ2Decompressor(), "", []
    import codecs
    decode = codecs.getincrementaldecoder("utf-8")()
    with open(path, "rb") as f:
        while piece := f.read(1 << 20):
            data = b""
            while piece:
                data += unpack.decompress(piece)
                piece = unpack.unused_data if unpack.eof else b""
                if unpack.eof:
                    unpack = bz2.BZ2Decompressor()
            parts = (left + decode.decode(data)).split("</page>")
            left = parts.pop()
            batch += parts
            if len(batch) >= 400:
                yield [p for p in batch if "<title>" in p]
                batch = []
    yield [p for p in batch if "<title>" in p]


def idle():
    import ctypes
    ctypes.windll.kernel32.SetPriorityClass(ctypes.windll.kernel32.GetCurrentProcess(), 0x4000)


def bounded(items, gate):
    for i in items:
        gate.acquire()
        yield i


def build(kind, path):
    db = sqlite3.connect(DB[kind])
    db.executescript("""pragma journal_mode=off; pragma synchronous=off;
        drop table if exists pages; drop table if exists cats;
        create table pages (title text, k text, goes text, intro text, amb int, links blob, views int default 0);
        create table cats (cat text, title text);""")
    count, start = 0, time.time()
    gate = threading.Semaphore(40)
    with mp.Pool(5, idle) as pool:
        for rows in pool.imap_unordered(digest if kind == "p" else words, bounded(pages(path), gate)):
            gate.release()
            db.executemany("insert into pages (title, k, goes, intro, amb, links) values (?,?,?,?,?,?)", [(r[0], key(r[0]), r[1], r[2], r[3], r[5]) for r in rows])
            db.executemany("insert into cats values (?,?)", [(c, r[0]) for r in rows for c in r[4].split("\n") if c])
            count += len(rows)
    db.executescript("create index a on pages(title); create index b on pages(k); create index c on cats(cat);")
    db.commit()
    print(kind, count, "pages in", round(time.time() - start), "s")


SECTION = re.compile(r"^=\s*(?:\{\{-pt-\}\}|Português)\s*=\s*$|^\{\{-pt-\}\}|^=\s*\{\{-pt-.*$", re.M)


def words(batch):
    """Entries with a Portuguese section: meaning in `intro`, class and labels in `cats`."""
    out = []
    for page in batch:
        title = html.unescape(re.search(r"<title>(.*?)</title>", page)[1])
        if re.search(r"<ns>(\d+)</ns>", page)[1] != "0" or "<redirect" in page:
            continue
        m = re.search(r"<text[^>]*>(.*?)</text>", page, re.S)
        text = html.unescape(m[1]) if m else ""
        begin = SECTION.search(text)
        if not begin:
            continue
        end = re.search(r"^=\s*\{\{-[a-z]{2,3}-", text[begin.end():], re.M)
        part = text[begin.end():begin.end() + end.start()] if end else text[begin.end():]
        meanings = re.findall(r"^#+\s*([^:*#\n].*)$", part, re.M)
        clean = [re.sub(r"\s+", " ", BRACES.sub("", LINK.sub(lambda x: x[2] or x[1], SMALL.sub("", BRACES.sub(lambda x: "(" + x[0][2:-2].split("|")[-1] + ")", s)))).replace("'''", "").replace("''", "")).strip() for s in meanings]
        cats = CAT.findall(part) + re.findall(r"\{\{(?:escopo|escopoGramatical|link opcional|gramática)\|([^}]*)\}\}", part) + re.findall(r"^==+\s*'*([A-ZÀ-Ý][a-zà-ý]+)", part, re.M)
        out.append((title, "", " / ".join(c for c in clean if len(c) > 2)[:300], 0, "\n".join(x.strip() for c in cats for x in c.split("|")), b""))
    return out


# ---------------------------------------------------------------- questions to the base

_lock = threading.Lock()


@lru_cache
def base(kind="p"):
    return sqlite3.connect(f"file:{DB[kind]}?mode=ro", uri=True, check_same_thread=False)


def rows(sql, args=(), kind="p"):
    with _lock:
        return base(kind).execute(sql, args).fetchall()


# Under this many views in a month a title is as likely a typo somebody followed as a page.
SEEN = 5


@lru_cache
def titles():
    """Every title of the list of views, by itself and by its letters: what is left to go by when the dump is not on disk."""
    exact, loose = {}, {}
    with open(LISTS / "views.tsv", encoding="utf-8") as f:
        for line in f:
            title, _, n = line.rstrip("\n").rpartition("\t")
            if int(n) < SEEN or not title or ":" in title[:12]:
                continue
            exact[title] = int(n)
            k = key(title)
            if k and exact[title] > exact.get(loose.get(k), 0):
                loose[k] = title
    return exact, loose


def viewed(name):
    """The page with this title as far as a list of titles can tell: no text, and no redirects followed."""
    exact, loose = titles()
    asked = name[:1].upper() + name[1:]
    title = asked if asked in exact else loose.get(key(name))
    if not title:
        return None
    return {"title": title, "text": "", "amb": "(desambiguação)" in title,
            "views": exact[title], "own": exact[title], "exact": title == asked, "asked": title}


@lru_cache(maxsize=200000)
def find(name, kind="p"):
    """The page with this title (or with the same letters), after redirects: title, intro, amb, views, exact."""
    name = name.strip()
    if not name:
        return None
    if not DB[kind].exists():
        return viewed(name) if kind == "p" else None
    tries = [name[:1].upper() + name[1:]] if kind == "p" else [name, name.lower()]
    got = None
    for t in tries:
        got = rows("select title, goes, intro, amb, views from pages where title = ? limit 1", (t,), kind)
        if got:
            break
    exact = bool(got)
    if not got:
        got = rows("select title, goes, intro, amb, views from pages where k = ? order by views desc limit 1", (key(name),), kind)
    if not got:
        return None
    first = got[0]
    page = first
    for _ in range(3):
        if not page[1]:
            break
        nxt = rows("select title, goes, intro, amb, views from pages where title = ? limit 1", (page[1],), kind)
        if not nxt:
            break
        page = nxt[0]
    return {"title": page[0], "text": page[2], "amb": bool(page[3]), "views": max(page[4], first[4]), "own": first[4], "exact": exact, "asked": first[0]}


def category(name, depth=1, limit=2500):
    out, todo, seen = [], [(name[:1].upper() + name[1:], 0)], set()
    while todo and len(out) < limit:
        cat, level = todo.pop(0)
        if cat in seen:
            continue
        seen.add(cat)
        for (title,) in rows("select title from cats where cat = ?", (cat,)):
            if title.startswith("Categoria:"):
                if level < depth:
                    todo.append((title[10:], level + 1))
            elif not title.startswith(("Lista d", "Anexo:")):
                out.append(title)
    return list(dict.fromkeys(out))


def links(title):
    for t in (title, "Anexo:" + title, title.replace("Anexo:", "")):
        got = rows("select links, goes from pages where title = ? limit 1", (t[:1].upper() + t[1:],))
        if got and got[0][1]:
            got = rows("select links, goes from pages where title = ? limit 1", (got[0][1],))
        if got and got[0][0]:
            return zlib.decompress(got[0][0]).decode().split("\n")
    return []


def add_views():
    db = sqlite3.connect(DB["p"])
    db.execute("create temp table v (title text primary key, n int)")
    with open(LISTS / "views.tsv", encoding="utf-8") as f:
        db.executemany("insert or replace into v values (?,?)", (l.rstrip("\n").rsplit("\t", 1) for l in f))
    db.execute("update pages set views = coalesce((select n from v where v.title = pages.title), 0)")
    db.commit()
    print(db.execute("select count(*), sum(views) from pages where views > 0").fetchone())


if __name__ == "__main__":
    what = sys.argv[1]
    if what == "views":
        add_views()
    else:
        build(*(("t", LISTS / "ptwiktionary.xml.bz2") if what == "wiktionary" else ("p", LISTS / "ptwiki.xml.bz2")))
    _ = json
