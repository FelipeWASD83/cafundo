"""Reads the hand-written question lists."""
from pathlib import Path

HERE = Path(__file__).resolve().parent
PACKS = ("futebol", "anime", "jogos", "biblia", "telas", "musica", "desenhos", "historia", "comida", "natureza", "esportes", "internet", "mundo")


class Question:
    def __init__(self, pack, line):
        self.id, self.theme, self.text, self.what, flags = (p.strip() for p in line.split("|"))
        self.pack = pack
        self.flags = dict((f.partition("=")[0], f.partition("=")[2]) for f in flags.split(";") if f)
        self.rule = self.flags.get("r", "")
        self.exact = "x" in self.flags
        self.foreign = "f" in self.flags
        self.city = self.flags.get("city") if "city" in self.flags else None
        self.bible = "bib" in self.flags


def load():
    files = [("gerais", p) for p in sorted((HERE / "questions").glob("*.txt"))] + [(n, HERE / "packs" / f"{n}.txt") for n in PACKS]
    out = []
    for pack, path in files:
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                out.append(Question(pack, line))
    ids = [q.id for q in out]
    assert len(ids) == len(set(ids)), "repeated id"
    return out
