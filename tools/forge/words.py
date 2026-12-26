"""Writes data/palavras.txt: every form of the dictionary, each line with how much it repeats of the one before.

    python words.py
"""
from llm import ROOT, WORK

DIGITS = "0123456789abcdefghijklmnopqrstuvwxyz"


def main():
    out, before = [], ""
    for w in (WORK / "lexicon.txt").read_text(encoding="utf-8").split("\n"):
        if not w:
            continue
        n = 0
        while n < min(len(w), len(before), 35) and w[n] == before[n]:
            n += 1
        out.append(DIGITS[n] + w[n:])
        before = w
    p = ROOT / "data" / "palavras.txt"
    p.write_text("\n".join(out), encoding="utf-8", newline="\n")
    print(len(out), "forms,", p.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()
