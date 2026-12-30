"""Writes FONTES.md: where the lists came from, without telling which questions there are."""
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAMES = {"gerais": "Gerais", "futebol": "Futebol", "anime": "Anime", "jogos": "Jogos", "biblia": "Bíblia", "telas": "Filmes e séries", "musica": "Música", "desenhos": "Desenhos", "historia": "História e mitos", "comida": "Comida e bebida", "natureza": "Bichos e natureza", "esportes": "Esportes", "internet": "Mundo digital", "mundo": "Volta ao mundo"}


def main():
    used, about, size, answers = {}, {}, Counter(), Counter()
    for pack in NAMES:
        folder = ROOT / "data" / ("gerais" if pack == "gerais" else f"pacotes/{pack}") / "perguntas"
        for f in folder.glob("*.json"):
            for q in json.loads(f.read_text(encoding="utf-8")):
                size[pack] += 1
                answers[pack] += len(q["answers"])
                for s in q["sources"]:
                    about[s["name"]] = s
                    used.setdefault(s["name"], Counter())[pack] += 1
    out = ["# Fontes", "", "Cada pergunta guarda, no próprio arquivo de dados, as fontes da lista dela, com data e licença. Aqui está o resumo, sem dizer quais são as perguntas.", "",
           "| Grupo | Perguntas | Respostas |", "|---|---|---|"]
    out += [f"| {NAMES[p]} | {size[p]} | {answers[p]:,} |".replace(",", ".") for p in NAMES]
    out += ["", "| Fonte | Perguntas que usam | Colhida em | Licença |", "|---|---|---|---|"]
    for name, count in sorted(used.items(), key=lambda kv: -sum(kv[1].values())):
        s = about[name]
        out.append(f"| {'[' + name + '](' + s['url'] + ')' if s['url'] else name} | {sum(count.values())} | {'/'.join(reversed(s['date'].split('-')))} | {s['license']} |")
    out += ["", "Os nomes da Bíblia também foram conferidos com os de um projeto pessoal de árvore bíblica, só lendo. Os nomes das espécies de Pokémon vêm da [PokéAPI](https://pokeapi.co) (26/12/2026, licença BSD de 3 cláusulas). A frequência das palavras vem do [FrequencyWords](https://github.com/hermitdave/FrequencyWords) (25/12/2026, CC BY-SA 4.0).", "",
            "**Como a raridade foi estimada.** Nos cinco primeiros grupos, uma simulação de brasileiros de idades, regiões e gostos diferentes respondendo com pressa, visitas da Wikipédia em português, frequência da palavra em português do Brasil, população no caso de cidade, e uma revisão pergunta por pergunta. É estimativa, não pesquisa com gente. Nos outros pacotes e nas perguntas gerais mais novas, duas listas escritas sem uma ver a outra, a mesma simulação de gente e as mesmas medidas de frequência e de visitas.", "",
            "**O resto.** As letras são Jersey 10, 15 e 25, do Soft Type Project (github.com/scfried/soft-type-jersey), licença SIL OFL 1.1 (o texto está na pasta `fontes`). Desenhos, sons e música foram feitos para o jogo.", ""]
    (ROOT / "FONTES.md").write_text("\n".join(out), encoding="utf-8", newline="\n")
    print(dict(size), sum(answers.values()))


if __name__ == "__main__":
    main()
