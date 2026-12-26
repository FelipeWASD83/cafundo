"""Somebody from another family of models, who never saw the lists, answers every question with all it remembers.

    python blind.py ROUND [ids or packs...]      ROUND 1 or 2: each one asks again from nothing

What is right and was refused goes to review/cego.txt. Prints the share of right answers that were refused, by pack, and
the questions where the most obvious answer is not ours.
"""
import json
import subprocess
import sys
from collections import defaultdict

import export
from forge import QUESTIONS, read, save
from llm import ROOT, SOL, SONNET, WORK, ask, many, spent
from text import key

ASK = {
    "1": """Jogo brasileiro de conhecimentos gerais. Pergunta: "{text}"
O que vale: {what}

Escreva todas as respostas certas de que você lembrar, da mais óbvia à mais rara, do jeito que um brasileiro digitaria. Entre {few} e {many}, sem repetir a mesma coisa com outro nome. Só respostas de que você tem certeza. A PRIMEIRA linha é a resposta que mais brasileiros{fans} dariam. Uma por linha, sem número e sem comentário.""",
    "2": """Você está jogando sozinho e quer fazer o máximo de pontos: quanto mais rara a resposta certa, melhor, mas errar não vale nada.

"{text}"
Critério: {what}

Primeiro escreva a resposta mais comum de todas entre brasileiros{fans}. Depois todas as outras que conhecer, misturando o que qualquer um diria com o que quase ninguém lembraria. Pode usar o apelido, a sigla ou o nome popular quando for como as pessoas falam. De {few} a {many} respostas certas, cada coisa uma vez só, uma por linha, sem número nem explicação.""",
}
JUDGE = """Num jogo brasileiro, a pergunta é "{text}". O que vale: {what}

O jogo recusou as respostas numeradas abaixo. Diga, para cada uma, se ela está CERTA segundo o critério.
Respostas que o jogo já conhece: {names}

Para cada número, uma linha, com uma destas formas:
número|errada|motivo em até 8 palavras
número|mesma|o nome, copiado da lista, da resposta que é EXATAMENTE a mesma coisa com outro nome, grafia, sigla ou apelido
número|nova|10, 30, 60 ou 85: o quanto é lembrada nesta pergunta, comparando com os exemplos|o que é, em até 10 palavras
Exemplos do que o jogo tem em cada faixa:
{steps}
Na dúvida entre duas faixas, use a mais alta. Seja rigoroso: genérico no lugar de específico, coisa de outra categoria ou que não existe é errada. Não use "mesma" para coisa só parecida.

{lines}"""


def answers(q, turn):
    few, most = (15, 40) if q.exact else (25, 60)
    fans = "" if q.pack == "gerais" else " que gostam do tema"
    text = ask(SOL, ASK[turn].format(text=q.text, what=q.what, few=few, many=most, fans=fans), effort="low", tag=f"blind{turn}")
    out = {}
    for line in text.splitlines():
        line = line.strip().strip("-•*").strip()
        if line and not line.startswith("#CUT") and len(line) < 60:
            out.setdefault(key(line), line)
    return list(out.values())


def judged(q, refused, listed):
    names = [a[0] for a in listed]
    if not refused:
        return []
    lines = "\n".join(f"{n}. {a}" for n, (a, _) in enumerate(refused, 1))
    text = ask(SONNET, JUDGE.format(text=q.text, what=q.what, names="; ".join(names[:420]), lines=lines, steps="\n".join(f"{p}: " + ", ".join([a[0] for a in listed if a[1] == p][:14]) for p in (10, 30, 60, 85))), tag="blind-judge")
    known = {key(n): n for n in names}
    out = []
    for line in text.splitlines():
        cells = [c.strip() for c in line.split("|")]
        if len(cells) < 3 or not cells[0].rstrip(".").isdigit() or not 0 < int(cells[0].rstrip(".")) <= len(refused):
            continue
        answer, how = refused[int(cells[0].rstrip(".")) - 1][0], cells[1].lower()
        if how == "mesma" and key(cells[2]) in known:
            out.append([answer, "same", known[key(cells[2])], ""])
        elif how == "nova" and cells[2] in ("10", "30", "60", "85"):
            out.append([answer, "new", cells[2], cells[3] if len(cells) > 3 else ""])
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    turn, wanted = sys.argv[1], set(sys.argv[2:])
    qs = [q for q in QUESTIONS if (not wanted or q.id in wanted or q.pack in wanted) and read("rank", q.id) and "out" not in export.REVIEWS.get(q.id, [])]
    given = dict(zip((q.id for q in qs), many([lambda q=q: answers(q, turn) for q in qs], 16)))
    given = {k: v for k, v in given.items() if v}
    table = WORK / f"blind{turn}.json"
    table.write_text(json.dumps(given, ensure_ascii=False), encoding="utf-8")
    got = subprocess.run([ROOT / "target/release/cafundo-check.exe", "blind", table], capture_output=True, encoding="utf-8", check=True).stdout
    got = json.loads(got)
    qs = [q for q in qs if q.id in got]
    names = {q.id: export.build(q)[0]["answers"] for q in qs}
    right = many([lambda q=q: judged(q, [r for r in got[q.id]["refused"] if "Rule" not in r[1]], names[q.id]) for q in qs], 12)
    table, obvious, lines = defaultdict(lambda: [0, 0, 0]), [], []
    for q, r in zip(qs, right):
        g = got[q.id]
        save("blind", f"{q.id}.{turn}", {"given": given[q.id], "taken": g["taken"], "refused": g["refused"], "right": r})
        cell = table[q.pack]
        cell[0] += g["taken"]
        cell[1] += len(r or [])
        cell[2] += len(g["refused"]) - len(r or [])
        first = given[q.id][0]
        place = next((p[2] for p in g["places"] if p[0] == first), None)
        if place != 0:
            obvious.append(f"{q.id}: {first} ({'recusada' if place is None else place + 1}), nossa: {names[q.id][0][0]}")
        for a, how, what, more in r or []:
            a = a.replace("|", " ").replace(";;", " ").replace(",", " ").replace(">", " ")
            lines.append(f"{q.id}: form={what}>{a}" if how == "same" else f"{q.id}: add={a}|{what}||{more.replace('|', ' ')}")
    old = export.REVIEW / "cego.txt"
    kept = old.read_text(encoding="utf-8").splitlines() if old.exists() else ["# Right answers that somebody who never saw the lists gave, and the game refused. Made by blind.py."]
    old.write_text("\n".join(kept + [n for n in dict.fromkeys(lines) if n not in kept]) + "\n", encoding="utf-8", newline="\n")
    for pack, (taken, lost, wrong) in table.items():
        print(f"{pack}: {taken + lost} right answers, {lost} refused ({100 * lost / max(1, taken + lost):.2f}%), {wrong} really wrong")
    worst = sorted(((len(r or []), q.id) for q, r in zip(qs, right)), reverse=True)[:12]
    print("worst:", worst)
    print("obvious:", *obvious, sep="\n  ")
    print(f"US$ {spent():.2f}")


if __name__ == "__main__":
    main()
