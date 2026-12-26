"""Normalising and spelling rules shared by the data tools. The game has its own copy in Rust (crates/core/src/text.rs)."""
from functools import lru_cache
import re
import unicodedata

ARTICLES = {"o", "a", "os", "as", "um", "uma"}


@lru_cache(None)
def plain(s):
    s = unicodedata.normalize("NFD", s.lower().replace("ß", "ss").replace("æ", "ae").replace("ø", "o").replace("\u00b5", "\u03bc"))
    return "".join(c for c in s if not unicodedata.combining(c))


@lru_cache(None)
def words(s):
    s = plain(s).replace("&", " e ")
    s = re.sub(r"['’`´.]", "", s)
    out = re.findall(r"[^\W_]+", s)
    while len(out) > 1 and out[0] in ARTICLES:
        out = out[1:]
    return out


@lru_cache(None)
def key(s):
    return "".join(words(s))


def letters(s):
    return re.sub(r"[^a-z]", "", plain(s))


def clean_title(t):
    return re.sub(r"\s*\([^)]*\)$", "", t).strip()


def proparoxytone(w):
    """Every word stressed on the third syllable from the end carries an accent there."""
    w = w.lower()
    marks = [i for i, c in enumerate(w) if c in "áéíóúâêô"]
    if not marks:
        return False
    rest = plain(w[marks[-1] + 1:])
    rest = re.sub(r"([gq])u(?=[ei])", r"\1", rest)
    first = plain(w[marks[-1]])
    if rest[:1] in "iu" and rest[:1] and first in "aeo" and rest[1:2] not in "aeiou":
        rest = rest[1:]                     # falling diphthong: the glide stays in the stressed syllable
    groups = re.findall(r"[aeiou]+", rest)
    if len(groups) == 1:
        return False                        # history, water: rising diphthong, not accepted as proparoxytone
    count = 0
    for g in groups:
        count += 1 if len(g) == 1 or g in ("ia", "ie", "io", "ua", "ue", "uo", "oa", "ea", "eo", "ai", "ei", "oi", "au", "eu", "ou", "ao") else 2
    return count == 2


def one_rule(rule, s):
    name, _, arg = rule.partition(":")
    p, ws, raw = letters(s), words(s), s.lower()
    options = arg.split("/")
    if name == "starts":
        return any(p.startswith(o) for o in options)
    if name == "ends":
        return any(p.endswith(o) for o in options)
    if name == "notends":
        return not any(p.endswith(o) for o in options)
    if name == "maxlen":
        return len(p) <= int(arg)
    if name == "minlen":
        return len(p) >= int(arg)
    if name == "len":
        return len(p) == int(arg)
    if name == "count":
        letter, n = arg.split("=")
        return p.count(letter) == int(n)
    if name == "has":
        return arg in p
    if name == "inner":
        return arg in p[1:-1] if len(arg) == 1 else arg in p[1:]
    if name == "without":
        return not any(c in p for c in arg)
    if name == "vowels":
        return len({c for c in p if c in "aeiou"}) >= int(arg)
    if name == "sameends":
        return len(p) >= 3 and p[0] == p[-1]
    if name == "accent":
        return any(c in raw for c in "âêô")
    if name == "raw":
        return arg in raw
    if name == "rawends":
        return any(raw.endswith(o) for o in options)
    if name == "proparox":
        return proparoxytone(s)
    if name == "hyphen":
        return "-" in s
    if name == "saint":
        return plain(s).split()[0] in ("sao", "santo", "santa", "sant'ana", "santana") and len(ws) > 1
    if name == "notsaint":
        return plain(s).split()[0] not in ("sao", "santo", "santa", "santana")
    if name == "words":
        return len(plain(s).replace("-", " ").split()) >= int(arg)
    if name == "words1":
        return len(ws) == 1
    raise ValueError(rule)


def passes(rule, s):
    return not rule or all(one_rule(r, s) for r in rule.split("+"))


def why_not(rule):
    """Reason shown when the answer exists but breaks the spelling rule."""
    out = []
    for r in rule.split("+"):
        name, _, arg = r.partition(":")
        opts = " nem ".join(o.upper() if len(o) < 3 else f'"{o}"' for o in arg.split("/"))
        out.append({
            "starts": f"não começa com {opts}", "ends": f"não termina em {opts}", "notends": f"termina em {opts.replace(' nem ', ' ou ')}",
            "maxlen": f"tem mais de {arg} letras", "minlen": f"tem menos de {arg} letras", "len": f"não tem {arg} letras",
            "hyphen": "não leva hífen", "saint": "não tem nome de santo", "notsaint": "tem nome de santo", "words": "tem palavras de menos",
            "words1": "tem mais de uma palavra", "without": f"tem {' ou '.join(arg.upper())}", "has": f"não tem {arg.upper()}", "raw": f"não tem {arg.upper()}",
            "count": f"não tem {arg[2:]} letras {arg[:1].upper()}", "inner": f"não tem {arg.upper()} no meio", "rawends": f"não termina em {opts}",
            "vowels": f"não tem {arg} vogais diferentes", "sameends": "não começa e termina com a mesma letra", "accent": "não leva circunflexo",
            "proparox": "não é proparoxítona",
        }.get(name, "não segue a regra da pergunta"))
    return " ou ".join(dict.fromkeys(out))
