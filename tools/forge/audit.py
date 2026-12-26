"""What blind.py brought from the deep lists, checked again: is "the same thing" really the same, and are the new ones right.

    python audit.py same            every pair where one name holds the other; the wrong ones become answers of their own
    python audit.py settle          what only the deep lists knew is never an easy answer, and a list that ran away is cut
    python audit.py new [SHARE]     a sample of the new answers, to know how much of them is wrong
"""
import json
import random
import re
import sys

import export
from forge import QUESTIONS
from llm import ROOT, SONNET, ask, many, spent
from text import plain

LONGEST = 220
FOLDER = ROOT / ".forge/work/blind"
SMALL = {"de", "da", "do", "das", "dos", "e", "a", "o", "com", "em", "na", "no", "the", "of"}


def words(text):
    return {w for w in re.split(r"[^a-z0-9]+", plain(text)) if w and w not in SMALL}


def found(turns="369"):
    for q in QUESTIONS:
        for t in turns:
            f = FOLDER / f"{q.id}.{t}.json"
            if f.exists():
                for form, kind, name, _ in json.loads(f.read_text(encoding="utf-8"))["right"] or []:
                    yield q, form, kind, name


SAME = """Num jogo, o jogador escreve A e o jogo entende B. Isso só pode acontecer quando os dois são exatamente a mesma coisa (nome completo e nome curto, nome oficial e popular, palavra de enfeite como "bolo de", "loja", "de vidro").
Não pode quando A é um tipo, uma espécie, uma versão ou uma parte de B, ou B de A (coruja-do-nabal não é "coruja"; dragão de duas cabeças não é "dragão").
Escreva SÓ os números das linhas em que NÃO são a mesma coisa, separados por vírgula. Se não houver, escreva 0.

{lines}"""

NEW = """Confira respostas de um jogo de conhecimentos gerais, com rigor e sem má vontade. Cada linha tem a pergunta, o critério e a resposta.
Para cada número, escreva uma linha: número|certa, número|errada|motivo curto, ou número|não sei.

{lines}"""


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    if sys.argv[1] == "same":
        pairs = [(q, a, b) for q, a, kind, b in found() if kind == "same" and (words(a) < words(b) or words(a) > words(b))]
        parts = [pairs[i:i + 90] for i in range(0, len(pairs), 90)]
        texts = many([lambda p=p: ask(SONNET, SAME.format(lines="\n".join(f"{n}. ({q.text}) A: {a} | B: {b}" for n, (q, a, b) in enumerate(p, 1))), tag="audit") for p in parts], 8)
        path = export.REVIEW / "cego.txt"
        text, bad = path.read_text(encoding="utf-8"), []
        for part, answer in zip(parts, texts):
            for n in re.findall(r"\d+", answer or ""):
                if 0 < int(n) <= len(part):
                    q, a, b = part[int(n) - 1]
                    old = f"\n{q.id}: form={b}>{a}\n"
                    if old in text:
                        bad.append(f"{a} / {b}")
                        text = text.replace(old, f"\n{q.id}: add={a}|85||\n" if words(a) > words(b) else "\n")
        path.write_text(text, encoding="utf-8", newline="\n")
        print(len(pairs), "pairs,", len(bad), "were not the same:", "; ".join(bad))
    elif sys.argv[1] == "settle":
        path = export.REVIEW / "cego.txt"
        lines, kept, cut, raised = path.read_text(encoding="utf-8").splitlines(), [], 0, 0
        late, deep, rare = set(), set(), set()
        for q in QUESTIONS:
            told = set()
            for t in "12478":
                f = FOLDER / f"{q.id}.{t}.json"
                if f.exists():
                    told |= {plain(a) for a in json.loads(f.read_text(encoding="utf-8"))["given"]}
            for t in "369":
                f = FOLDER / f"{q.id}.{t}.json"
                if f.exists():
                    data = json.loads(f.read_text(encoding="utf-8"))
                    order = {a: n for n, a in enumerate(data["given"])}
                    for form, kind, points, _ in data["right"] or []:
                        if kind == "new":
                            deep.add((q.id, form))
                            # Nobody else ever thought of it, and the judge did not find it easy either.
                            if points == "60" and plain(form) not in told:
                                rare.add((q.id, form))
                            if q.pack == "gerais" and order.get(form, 0) >= LONGEST:
                                late.add((q.id, form))
        for line in lines:
            m = re.match(r"(\S+): add=([^|]+)\|(\d+)\|\|(.*)$", line)
            if m and (m[1], m[2]) in late:
                cut += 1
                continue
            if m and (m[1], m[2]) in deep and m[3] in ("10", "30"):
                raised += 1
                line = f"{m[1]}: add={m[2]}|60||{m[4]}"
            elif m and (m[1], m[2]) in rare and m[3] == "60":
                line = f"{m[1]}: add={m[2]}|85||{m[4]}"
            kept.append(line)
        path.write_text("\n".join(kept) + "\n", encoding="utf-8", newline="\n")
        print(cut, "cut,", raised, "to 60")
        return
    else:
        random.seed(7)
        new = [(q, a, b) for q, a, kind, b in found() if kind == "new"]
        new = random.sample(new, int(sys.argv[2]) if len(sys.argv) > 2 else 400)
        parts = [new[i:i + 40] for i in range(0, len(new), 40)]
        texts = many([lambda p=p: ask(SONNET, NEW.format(lines="\n".join(f"{n}. {q.text} ({q.what}) -> {a}" for n, (q, a, b) in enumerate(p, 1))), tag="audit") for p in parts], 10)
        wrong = unknown = 0
        for part, answer in zip(parts, texts):
            for line in (answer or "").splitlines():
                c = [x.strip() for x in line.split("|")]
                if len(c) > 1 and c[0].isdigit() and 0 < int(c[0]) <= len(part):
                    q, a, b = part[int(c[0]) - 1]
                    unknown += c[1].startswith("n")
                    if c[1].startswith("err"):
                        wrong += 1
                        print(f"  {q.id}: {a} [{b}] {c[2] if len(c) > 2 else ''}")
        print(f"{len(new)} looked at: {wrong} wrong, {unknown} unknown")
    print(f"US$ {spent():.2f}")


if __name__ == "__main__":
    main()
