"""Every Portuguese word with its bent forms, for the questions about spelling and for "that is another word".

VERO (spelling dictionary of LibreOffice) with its suffixes, plus Wiktionary. No clitics ("fazê-lo") and no proper names.

    python lexicon.py        writes .forge/lexicon.txt
"""
import re
import sys
from collections import defaultdict
from functools import lru_cache

from llm import WORK
from text import plain

LISTS = WORK / "lists"
OUT = WORK / "lexicon.txt"


def build():
    import wiki
    said = {}
    for line in (LISTS / "pt_br_full.txt").read_text(encoding="utf-8").splitlines():
        w, _, n = line.rpartition(" ")
        said[w] = int(n)
    rules, cross = defaultdict(list), {}
    for line in (LISTS / "pt_BR.aff").read_text(encoding="utf-8-sig").splitlines():
        p = line.split()
        if line.startswith(("SFX", "PFX")):
            if len(p) == 4:
                cross[p[1]] = p[0]
            elif len(p) > 4:
                strip, add, cond = p[2], p[3].split("/")[0], p[4]
                if "-" in add and p[0] == "SFX":
                    continue
                strip = "" if strip == "0" else strip
                add = "" if add == "0" else add
                rules[p[1]].append((strip, add, re.compile(("^" + cond) if p[0] == "PFX" else (cond + "$"))))
    out = set()
    for line in (LISTS / "pt_BR.dic").read_text(encoding="utf-8-sig").splitlines()[1:]:
        word, _, flags = line.strip().partition("/")
        if not word or word != word.lower() or re.search(r"[\d.]", word):
            continue
        forms = {word}
        for f in flags:
            if cross.get(f) == "SFX":
                for strip, add, cond in rules[f]:
                    if word.endswith(strip) and cond.search(word):
                        forms.add(word[:len(word) - len(strip)] + add)
        for f in flags:
            if cross.get(f) == "PFX":
                for strip, add, cond in rules[f]:
                    forms |= {add + w[len(strip):] for w in list(forms) if cond.search(w) and said.get(add + w[len(strip):], 0) > 0}
        out |= forms
    before = len(out)
    skip = re.compile("Antrop|Top[oô]n|Sigla|Munic|Abrevia|Símbolo|Sobrenome|Prefixo|Sufixo|País|Capital|Estado")
    bad = {t for (t,) in wiki.rows("select title from pages", kind="t")}
    marks = defaultdict(list)
    for cat, title in wiki.rows("select cat, title from cats", kind="t"):
        marks[title].append(cat)
    for title in bad:
        if re.fullmatch(r"[a-zà-ÿ]+(-[a-zà-ÿ]+)*", title) and not any(skip.search(c) for c in marks[title]):
            out.add(title)
    rows = sorted((plain(w).replace("-", ""), w) for w in out if len(w) > 1 or w in "aeoéàó")
    OUT.write_text("\n".join(w + ("+" if said.get(w, 0) > 1 else "") for _, w in rows), encoding="utf-8", newline="\n")
    print(before, "from VERO,", len(rows), "in all,", OUT.stat().st_size // 1024, "KB")


@lru_cache
def common():
    """Words of the lexicon that somebody said in a film, with how often: enough to rank, small enough to test rules on."""
    said = {}
    for line in (LISTS / "pt_br_full.txt").read_text(encoding="utf-8").splitlines():
        w, _, n = line.rpartition(" ")
        said[w] = int(n)
    out = {}
    with open(OUT, encoding="utf-8") as f:
        for w in f:
            w = w.rstrip("\n+")
            n = said.get(w, 0)
            if n > 1:
                out[w] = n
    return out


@lru_cache
def _keys():
    """Sorted keys with the forms, only for the first letters in use."""
    out = defaultdict(list)
    with open(OUT, encoding="utf-8") as f:
        for w in f:
            w = w.rstrip("\n+")
            out[plain(w).replace("-", "")].append(w)
    return out


def by_first(word):
    """Forms of the lexicon written with these letters, whatever the accents; the most said one first."""
    got = _keys().get(plain(word).replace("-", "").strip(), [])
    return sorted(got, key=lambda w: (w != word.lower(), -common().get(w, 0)))[:1]


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    build()
