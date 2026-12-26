"""Public dumps, in pieces and from more than one mirror, two or three connections on each.

    python fetch.py wiktionary|wikipedia|views
"""
import bz2
import hashlib
import queue
import re
import sys
import threading
import time
import urllib.request

from llm import WORK

LISTS = WORK / "lists"
AGENT = {"User-Agent": "offline-quiz-data-builder/1.0 (personal, non-commercial)"}
MIRRORS = [("https://mirror.accum.se/mirror/wikimedia.org/dumps/", 3), ("https://wikipedia.c3sl.ufpr.br/", 2),
           ("https://dumps.wikimedia.your.org/", 3), ("https://dumps.wikimedia.org/", 2)]
DAY = "20261201"


def ranged(url, start, end, timeout=120):
    r = urllib.request.Request(url, headers={**AGENT, "Range": f"bytes={start}-{end - 1}"})
    with urllib.request.urlopen(r, timeout=timeout) as reply:
        if reply.status != 206:
            raise OSError("no ranges here")
        return reply.read()


def download(wiki):
    name = f"{wiki}/{DAY}/{wiki}-{DAY}-pages-articles.xml.bz2"
    sums = urllib.request.urlopen(urllib.request.Request(f"https://dumps.wikimedia.org/{wiki}/{DAY}/{wiki}-{DAY}-sha1sums.txt", headers=AGENT)).read().decode()
    want = re.search(r"([0-9a-f]{40})\s+\S*-pages-articles\.xml\.bz2", sums)[1]
    head = urllib.request.urlopen(urllib.request.Request("https://dumps.wikimedia.org/" + name, headers=AGENT, method="HEAD"))
    size, step = int(head.headers["content-length"]), 8 << 20
    out = LISTS / f"{wiki}.xml.bz2"
    todo, done, lock = queue.Queue(), [0], threading.Lock()
    with open(out, "wb") as f:
        f.truncate(size)
        for at in range(0, size, step):
            todo.put(at)

        def work(base):
            bad = 0
            while bad < 6:
                try:
                    at = todo.get_nowait()
                except queue.Empty:
                    return
                try:
                    data = ranged(base + name, at, min(size, at + step))
                    with lock:
                        f.seek(at)
                        f.write(data)
                        done[0] += len(data)
                except OSError:
                    bad += 1
                    todo.put(at)
                    time.sleep(3)
        threads = [threading.Thread(target=work, args=(base,)) for base, n in MIRRORS for _ in range(n)]
        [t.start() for t in threads]
        [t.join() for t in threads]
    h = hashlib.sha1()
    with open(out, "rb") as f:
        while piece := f.read(1 << 22):
            h.update(piece)
    print(wiki, done[0], size, "sha1 ok" if h.hexdigest() == want else "SHA1 WRONG")


MAGIC, END = 0x314159265359, 0x177245385090


def blocks(data):
    """Text of every whole bzip2 block inside a piece taken from the middle of a file."""
    big = int.from_bytes(data, "big")
    bits = len(data) * 8
    starts = []
    for shift in range(8):
        # Bytes fully covered by the magic number when it begins `shift` bits before a byte border.
        middle = ((MAGIC << shift) >> 8 & ((1 << 40) - 1)).to_bytes(5, "big") if shift else MAGIC.to_bytes(6, "big")
        at = data.find(middle)
        while at >= 0:
            first = at * 8 - shift
            if first >= 0 and (big >> (bits - first - 48)) & ((1 << 48) - 1) == MAGIC:
                starts.append(first)
            at = data.find(middle, at + 1)
    starts.sort()
    for a, b in zip(starts, starts[1:]):
        n = b - a
        body = (big >> (bits - b)) & ((1 << n) - 1)
        crc = (body >> (n - 80)) & 0xFFFFFFFF
        whole = (((int.from_bytes(b"BZh9", "big") << n | body) << 48 | END) << 32) | crc
        size = 32 + n + 80
        pad = -size % 8
        try:
            yield bz2.decompress((whole << pad).to_bytes((size + pad) // 8, "big"))
        except (OSError, ValueError):
            continue


VIEWS = "https://mirror.accum.se/mirror/wikimedia.org/other/pageview_complete/monthly/2026/2026-10/pageviews-202610-user.bz2"


def views():
    size = int(urllib.request.urlopen(urllib.request.Request(VIEWS, headers=AGENT, method="HEAD")).headers["content-length"])

    def first(at):
        text = next(blocks(ranged(VIEWS, at, min(size, at + 2_500_000))))
        return text.split(b"\n")[1].split(b" ")[0]
    low, high = 0, size - 3_000_000
    while high - low > 4_000_000:
        mid = (low + high) // 2
        if first(mid) < b"pt.wikipedia":
            low = mid
        else:
            high = mid
    start = max(0, low - 2_000_000)
    total, at, over = {}, start, False
    step, wide = 10_000_000, 1_500_000
    while at < size and not over:
        batch = [at + i * step for i in range(3) if at + i * step < size]
        got = {}

        def grab(a):
            for _ in range(6):
                try:
                    got[a] = ranged(VIEWS, a, min(size, a + step + wide))
                    return
                except OSError:
                    time.sleep(3)
        threads = [threading.Thread(target=grab, args=(a,)) for a in batch]
        [t.start() for t in threads]
        [t.join() for t in threads]
        for a in batch:
            for text in blocks(got[a]):
                rows = text.split(b"\n")
                if rows[1].split(b" ")[0] > b"pt.wikipedia":
                    over = True
                # Half lines at the borders of blocks are lost: about 2 in 20 thousand.
                for row in rows[1:-1]:
                    if row.startswith(b"pt.wikipedia "):
                        cell = row.split(b" ")
                        if len(cell) >= 5 and cell[-2].isdigit():
                            page = cell[1].decode("utf-8", "replace")
                            # Pieces overlap, so the same line may come twice: keep the largest of each platform.
                            total.setdefault(page, {})[cell[-3]] = int(cell[-2])
        at += step * len(batch)
        print(at - start, len(total), flush=True)
    with open(LISTS / "views.tsv", "w", encoding="utf-8", newline="\n") as f:
        for page, by in total.items():
            f.write(f"{page.replace('_', ' ')}\t{sum(by.values())}\n")


if __name__ == "__main__":
    what = sys.argv[1]
    views() if what == "views" else download({"wiktionary": "ptwiktionary", "wikipedia": "ptwiki"}[what])
