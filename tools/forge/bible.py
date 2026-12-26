"""Names from the arvore-biblica project (read only): every person of the Bible in five Brazilian translations."""
import json
import re
from functools import lru_cache

from llm import ROOT
from text import key

# question -> books it covers (0 = Genesis, 39 = Matthew) and sex, when the whole list of people answers it
SCOPE = {
    "bib-homem-at": (range(0, 39), "M"), "bib-mulher": (range(0, 66), "F"), "bib-nt": (range(39, 66), None), "bib-genesis": (range(0, 1), None),
    "bib-exodo": (range(1, 8), None), "bib-nome-a": (range(0, 66), None), "bib-nome-j": (range(0, 66), None), "bib-nome-m": (range(0, 66), None),
    "bib-nome-e": (range(0, 66), None), "bib-nome-s": (range(0, 66), None), "bib-nome-z": (range(0, 66), None), "bib-nome-iel": (range(0, 66), None),
}


@lru_cache
def people():
    return json.loads((ROOT.parent / "arvore-biblica" / "dados" / "pessoas.json").read_text(encoding="utf-8"))["pessoas"]


@lru_cache
def by_key():
    """key of any translated name -> list of people."""
    out = {}
    for p in people():
        for n in set(p["n"]):
            if n:
                out.setdefault(key(n), []).append(p)
    return out


def names(p):
    return list(dict.fromkeys(n for n in p["n"] if n and re.match(r"^[A-ZÀ-Ý]", n)))


def trusted(q):
    """name (NTLH first) -> {forms, refs, what} for the questions answered by the list of people."""
    if q.id not in SCOPE:
        return {}
    books, sex = SCOPE[q.id]
    out = {}
    for p in people():
        refs = sum(len(verses) for book, _, verses in p["r"] if book in books)
        if not refs or (sex and p["x"] != sex) or not names(p):
            continue
        item = out.setdefault(names(p)[0], {"forms": [], "refs": 0, "what": "", "best": 0})
        item["forms"] = list(dict.fromkeys(item["forms"] + names(p)))
        item["refs"] += refs
        if refs > item["best"]:
            item["best"], item["what"] = refs, p.get("rs") or p.get("d") or ""
    return out
