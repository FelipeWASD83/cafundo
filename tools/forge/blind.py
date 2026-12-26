"""Somebody from another family of models, who never saw the lists, answers every question with all it remembers.

    python blind.py ROUND [ids or packs...]      ROUND 1 and 2: asks from nothing; 3 and 6: looks for more; 4 and 5: another model asks
    python blind.py 7                            what another agent wrote in .forge/agent/respostas*.txt: "id: answer; answer; ..."; 8 and 9: the same, from respostas8* and
                                                 respostas9*; 9 is a deep list to fill what is missing, not a test

What is right and was refused goes to review/cego.txt. Prints the share of right answers that were refused, by pack, and
the questions where the most obvious answer is not ours.
"""
import json
import subprocess
import sys
from collections import defaultdict

import export
from forge import QUESTIONS, read, save
from llm import HAIKU, LUNA, ROOT, SOL, SONNET, WORK, ask, many, spent
from text import key, plain

ASK = {
    "1": """Jogo brasileiro de conhecimentos gerais. Pergunta: "{text}"
O que vale: {what}

Escreva todas as respostas certas de que você lembrar, da mais óbvia à mais rara, do jeito que um brasileiro digitaria. Entre {few} e {many}, sem repetir a mesma coisa com outro nome. Só respostas de que você tem certeza. A PRIMEIRA linha é a resposta que mais brasileiros{fans} dariam. Uma por linha, sem número e sem comentário.""",
    "2": """Você está jogando sozinho e quer fazer o máximo de pontos: quanto mais rara a resposta certa, melhor, mas errar não vale nada.

"{text}"
Critério: {what}

Primeiro escreva a resposta mais comum de todas entre brasileiros{fans}. Depois todas as outras que conhecer, misturando o que qualquer um diria com o que quase ninguém lembraria. Pode usar o apelido, a sigla ou o nome popular quando for como as pessoas falam. De {few} a {many} respostas certas, cada coisa uma vez só, uma por linha, sem número nem explicação.""",
    # Not a test: it looks for what the lists still miss.
    "3": """Faça a lista mais completa que conseguir de respostas CERTAS para a pergunta de um jogo brasileiro: "{text}"
O que vale: {what}

Antes, sem escrever, divida o assunto em subgrupos (tipos, regiões, épocas, tamanhos, letras do alfabeto) e percorra todos eles. Comece pelas que quase ninguém lembraria e vá até as conhecidas. Use o nome que se usa no Brasil. Entre 100 e 180 respostas, ou todas se forem menos. Só o que você tem certeza de que é certo, cada coisa uma vez só, uma por linha, sem número nem explicação.""",
}
ASK["4"], ASK["5"], ASK["6"] = ASK["1"], ASK["2"], ASK["3"]
MODEL = {"4": SONNET, "5": SONNET}      # the last word is of somebody who had no part in the lists
JUDGE = """Num jogo brasileiro, a pergunta é "{text}". O que vale: {what}

O jogo recusou as respostas numeradas abaixo. Diga, para cada uma, se ela está CERTA segundo o critério.
Respostas que o jogo já conhece: {names}

Para cada número, uma linha, com uma destas formas:
número|errada
número|mesma|o nome, copiado da lista, da resposta que é EXATAMENTE a mesma coisa com outro nome, grafia, sigla ou apelido
número|nova|10, 30, 60 ou 85: o quanto é lembrada nesta pergunta, comparando com os exemplos
Exemplos do que o jogo tem em cada faixa:
{steps}
Na dúvida entre duas faixas, use a mais alta. Seja rigoroso: genérico no lugar de específico, coisa de outra categoria ou que não existe é errada. Não use "mesma" para coisa só parecida.

{lines}"""


def answers(q, turn):
    few, most = (15, 40) if q.exact else (25, 60)
    fans = "" if q.pack == "gerais" else " que gostam do tema"
    text = ask(MODEL.get(turn, SOL), ASK[turn].format(text=q.text, what=q.what, few=few, many=most, fans=fans), effort="none" if turn in MODEL else "low", tag=f"blind{turn}", salt="again" if turn == "6" else "")
    out = {}
    for line in text.splitlines():
        line = line.strip().strip("-•*").strip()
        if line and not line.startswith("#CUT") and len(line) < 60:
            out.setdefault(key(line), line)
    return list(out.values())


def near(names, refused):
    """The best known ones, and all that share a piece of a word with something refused: the only ones it could be the same as."""
    pieces = {w[:4] for a in refused for w in plain(a).replace("-", " ").split() if len(w) > 3}
    return [n for i, n in enumerate(names) if i < 60 or any(w[:4] in pieces for w in plain(n).replace("-", " ").split())][:260]


def judged(q, refused, listed, second_judge=SONNET):
    """A cheap judge looks at all of them. It is too strict, so what it calls wrong goes to a better one."""
    if not refused:
        return []
    if len(refused) > 60:       # a judge that gets too many lines loses the thread
        return [r for at in range(0, len(refused), 60) for r in judged(q, refused[at:at + 60], listed, second_judge)]
    first, wrong = opinion(LUNA, q, [a for a, _ in refused], listed)
    second, _ = opinion(second_judge, q, wrong, listed) if wrong else ([], [])
    return first + second


def opinion(model, q, refused, listed):
    names = [a[0] for a in listed]
    text = "\n".join(f"{n}. {a}" for n, a in enumerate(refused, 1))
    text = ask(model, JUDGE.format(text=q.text, what=q.what, names="; ".join(near(names, refused)), lines=text, steps="\n".join(f"{p}: " + ", ".join([a[0] for a in listed if a[1] == p][:12]) for p in (10, 30, 60, 85))),
               effort="low" if model == LUNA else "none", tag="blind-judge")
    known = {key(n): n for n in names}
    out, wrong = [], list(refused)
    for line in text.splitlines():
        cells = [c.strip() for c in line.split("|")] + [""]
        if len(cells) < 3 or not cells[0].rstrip(".").isdigit() or not 0 < int(cells[0].rstrip(".")) <= len(refused):
            continue
        answer, how = refused[int(cells[0].rstrip(".")) - 1], cells[1].lower()
        if how == "mesma" and key(cells[2]) in known:
            out.append([answer, "same", known[key(cells[2])], ""])
        elif how == "nova" and cells[2] in ("10", "30", "60", "85"):
            out.append([answer, "new", cells[2], ""])
        else:
            continue
        if answer in wrong:
            wrong.remove(answer)
    return out, wrong


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    turn, wanted = sys.argv[1], set(sys.argv[2:])
    qs = [q for q in QUESTIONS if (not wanted or q.id in wanted or q.pack in wanted) and read("rank", q.id) and "out" not in export.REVIEWS.get(q.id, [])]
    if turn >= "7":
        lines = [l for p in sorted((WORK / "agent").glob(f"respostas{'' if turn == '7' else turn}*.txt")) for l in p.read_text(encoding="utf-8").splitlines() if ":" in l]
        written = {l.partition(":")[0].strip(): list({key(a): a.strip() for a in l.partition(":")[2].split(";") if key(a)}.values()) for l in lines}
        qs = [q for q in qs if q.id in written]
    given = written if turn >= "7" else dict(zip((q.id for q in qs), many([lambda q=q: answers(q, turn) for q in qs], 48)))
    given = {k: v for k, v in given.items() if v}
    table = WORK / f"blind{turn}.json"
    table.write_text(json.dumps(given, ensure_ascii=False), encoding="utf-8")
    got = subprocess.run([ROOT / "target/release/cafundo-check.exe", "blind", table], capture_output=True, encoding="utf-8", check=True).stdout
    got = json.loads(got)
    qs = [q for q in qs if q.id in got]
    names = {q.id: export.build(q)[0]["answers"] for q in qs}
    right = many([lambda q=q: judged(q, [r for r in got[q.id]["refused"] if "Rule" not in r[1]], names[q.id], HAIKU if turn == "9" else SONNET) for q in qs], 32)
    table, obvious, lines = defaultdict(lambda: [0, 0, 0]), [], []
    for q, r in zip(qs, right):
        g = got[q.id]
        first = given[q.id][0]
        place = next((p for p in g["places"] if p[0] == first), None)
        save("blind", f"{q.id}.{turn}", {"obvious": place[1] if place else first, "given": given[q.id], "taken": g["taken"], "refused": g["refused"], "right": r})
        cell = table[q.pack]
        cell[0] += g["taken"]
        cell[1] += len(r or [])
        cell[2] += len(g["refused"]) - len(r or [])
        place = place and place[2]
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
