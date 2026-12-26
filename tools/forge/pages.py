"""Pages of Wikipedia about the very thing a question asks for (characters of a series, songs of a singer), so that the names of
the lists can be looked for inside them. A few requests for each question, slowly; the text stays in .forge/work/pages.

    python pages.py [ids or packs... | more]
"""
import json
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

from forge import QUESTIONS, path, read, save

PAUSE = 5       # the search has a tight limit and asks to be respected
ASKED = re.compile(r"(?:personagem|personagens|lugar|alienígena|planeta|criatura|povo|ator|filme, ator|casa)\b.* (?:de|da|do|dos|das) (?:turma do )?(?=[A-Z0-9])")
CAPS = r"[A-Z0-9][\w!&'.-]*"
NAME = re.compile(rf"{CAPS}(?:(?: (?:de|da|do|dos|das|of|the|the last of|em|o Seu|a|o|x|and|I|y|e the|para o|e(?= (?:Cia|Mateus|Juliano|Jerry|Morty|Ferb|Furiosos|Edu|Mandy|Josh)))| &|:)* {CAPS})*")
APART = {"Diga", "Vale", "De", "Do", "Da", "Personagem", "Bicho", "Dragão", "Natal"}
# The search does not find these by the name in the question.
OTHER = {"Dexter": "O Laboratório de Dexter", "Coragem": "Coragem, o Cão Covarde", "KND": "KND: A Turma do Bairro", "Gumball": "O Incrível Mundo de Gumball", "Up": "Up: Altas Aventuras", "Rio": "Rio (filme)",
         "Carros": "Carros (filme)", "Enrolados": "Enrolados (filme)", "Encanto": "Encanto (filme)", "Elite": "Elite (série)", "Lost": "Lost (série de televisão)", "Ben": "Ben 10", "Round": "Round 6", "Du": "Du, Dudu e Edu",
         "Vinicius": "Vinicius de Moraes", "Queen": "Queen (banda)", "Mickey": "Mickey Mouse", "Patópolis": "Universo Pato Donald", "Crepúsculo": "Crepúsculo (série)", "Divergente": "Divergente (filme)", "Avatar": "Avatar: A Lenda de Aang",
         "Bond": "James Bond", "007": "James Bond", "Robin Hood": "Robin Hood", "Moana": "Moana: Um Mar de Aventuras", "Madonna": "Madonna", "Titãs": "Jovens Titãs (série)"}


# Pages that nobody would find by searching for characters.
MORE = {"tela-magia": "Magic in Harry Potter|Magical creatures in Harry Potter|Magical objects in Harry Potter|List of Harry Potter objects|Places in Harry Potter|Hogwarts|Quidditch|Fantastic Beasts and Where to Find Them",
        "tela-starwars": "List of Star Wars spacecraft|List of Star Wars planets and moons|List of Star Wars creatures|List of Star Wars species|List of Star Wars droid characters|List of Star Wars air, aquatic, and ground vehicles",
        "tela-jovem": "List of Twilight characters|List of The Hunger Games characters|List of Divergent characters|The Hunger Games (novel)|Catching Fire",
        "tela-aventura": "List of Pirates of the Caribbean characters|List of Indiana Jones characters|List of Back to the Future characters|Pirates of the Caribbean: Dead Man's Chest|Pirates of the Caribbean: On Stranger Tides|Indiana Jones and the Last Crusade",
        "tela-bond": "List of James Bond films|List of James Bond villains|List of James Bond allies|James Bond in film|No Time to Die|Skyfall|Spectre (2015 film)|GoldenEye|The World Is Not Enough|The Man with the Golden Gun (film)",
        "era-papa": "List of popes|List of papal names", "era-nobel": "List of Nobel laureates|List of Nobel laureates by country|List of female Nobel laureates",
        "era-inglesa": "List of British monarchs|List of English monarchs|British royal family|List of Scottish monarchs|List of British royal consorts|List of wives of King Henry VIII|Succession to the British throne|Family tree of the British royal family",
        "era-lugar-mito": "Greek mythology|Greek underworld|List of mythological objects|List of Greek mythological figures|Argonauts|Trojan War|Labours of Hercules",
        "era-assassinado": "List of assassinations|List of people who were beheaded", "era-pirata": "List of pirates|List of American outlaws|List of bank robbers and robberies",
        "toon-ben": "List of Ben 10 characters|Ben 10|Ben 10: Alien Force|Ben 10: Ultimate Alien|Ben 10: Omniverse|Ben 10 (2005 TV series)|Omnitrix"}
PT = {"era-papa": "Lista de papas|Papa|Lista dos papas", "era-inglesa": "Lista de monarcas britânicos|Família real britânica|Lista de monarcas da Inglaterra|Monarcas da Inglaterra|Lista de consortes reais britânicos",
      "era-lugar-mito": "Mitologia grega|Submundo grego|Guerra de Troia|Doze trabalhos de Hércules|Argonautas", "era-nobel": "Lista de laureados com o Nobel|Prêmio Nobel|Nobel da Paz|Nobel de Literatura|Nobel de Física|Nobel de Química|Nobel de Fisiologia ou Medicina",
      "toon-ben": "Lista de alienígenas de Ben 10|Omnitrix|Lista de personagens de Ben 10", "som-igreja": "Harpa Cristã|Cantor Cristão|Hinário|Hinos da Harpa Cristã", "era-politico": "Lista de governadores do Brasil",
      "tela-magia": "Magia na série Harry Potter|Lista de lugares da série Harry Potter|Hogwarts|Quadribol|Lista de objetos da série Harry Potter|Lista de criaturas da série Harry Potter"}


def subjects(q):
    """The proper names in a question that asks for something from inside a story, or by somebody."""
    songs = q.pack == "musica" and re.match(r"Diga uma música (?:de|do|da|dos) (?=[A-Z])|Diga uma música de bossa", q.text)
    if not songs and not ASKED.search(q.text) and q.id not in ("tela-magia", "tela-terramedia", "tela-starwars", "tela-got", "tela-velozes", "tela-jurassic"):
        return []
    text = re.sub(r"^Diga ", "", q.text + " " + ("" if songs else re.sub(r"^\w+", "", q.what)))
    names = [n.strip(" :") for n in NAME.findall(text.replace("Apenas um", "Apenas-um").replace(". ", " ; ").replace("Du, Dudu e Edu, ", "Du, ").replace("iCarly", "ICarly"))]
    names = [n.strip(".").replace("Apenas-um", "Apenas um") if n != "Monstros S.A." else n for n in names]
    return [n for n in dict.fromkeys(names) if n not in APART and len(n) > 1]


def api(lang, **args):
    url = f"https://{lang}.wikipedia.org/w/api.php?" + urllib.parse.urlencode({"action": "query", "format": "json", "formatversion": 2, "redirects": 1, **args})
    for _ in range(6):
        time.sleep(PAUSE)
        try:
            return json.load(urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "word-list-check/1.0"}), timeout=30)).get("query", {})
        except urllib.error.HTTPError as error:
            wait = error.headers.get("retry-after", "")
            time.sleep(int(wait) + 1 if wait.isdigit() else 30)
        except OSError:
            time.sleep(10)
    raise SystemExit("Wikipedia does not answer")


def pages(lang, **args):
    """Whole pages, several in one request: {title: text}, and the English title of each."""
    got = api(lang, prop="revisions|langlinks" if lang == "pt" else "revisions", rvprop="content", rvslots="main", **({"lllang": "en", "lllimit": 50} if lang == "pt" else {}), **args).get("pages", [])
    got = [g for g in got if not g.get("missing") and g.get("revisions")]
    return {g["title"]: g["revisions"][0]["slots"]["main"]["content"] for g in got}, {g["title"]: g["langlinks"][0]["title"] for g in got if g.get("langlinks")}


def gather(q, names):
    songs = q.pack == "musica"
    out = {}

    def keep(lang, got, near=()):
        for title, text in got.items():
            if not near or any(n in title.lower() for n in near):
                out[("Wikipédia: " if lang == "pt" else "Wikipédia em inglês: ") + title] = text

    first = [OTHER.get(n, n) for n in names]
    got, english = pages("pt", titles="|".join(first))
    keep("pt", got)
    english = list(dict.fromkeys(english.values()))
    for n in first:
        more, _ = pages("pt", generator="search", gsrsearch=f"discografia canções {n}" if songs else f"personagens {n}", gsrlimit=4)
        keep("pt", more)
    if english:
        keep("en", pages("en", titles="|".join(english))[0])
    for n in english or first:
        short = re.sub(r" \(.*", "", n)
        near = [w for w in short.lower().split() if len(w) > 3] or [short.lower()]
        keep("en", pages("en", generator="search", gsrsearch=f"list of songs recorded by {short}" if songs else f"list of {short} characters", gsrlimit=5)[0], near)
    return out


def more(q):
    """Adds the pages of MORE to what was gathered."""
    out = read("pages", q.id) or {}
    for lang, table, where in (("en", MORE, "Wikipédia em inglês: "), ("pt", PT, "Wikipédia: ")):
        if q.id in table:
            out.update({where + t: x for t, x in pages(lang, titles=table[q.id])[0].items()})
    save("pages", q.id, out)
    print(q.id, len(out), "pages", sum(map(len, out.values())) // 1000, "k", flush=True)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    wanted = set(sys.argv[1:])
    for q in QUESTIONS:
        if (q.id in MORE or q.id in PT) and "more" in wanted:
            more(q)
        if not wanted & {q.id, q.pack} or q.id not in wanted and path("pages", q.id).exists():
            continue
        if names := subjects(q):
            got = gather(q, names)
            save("pages", q.id, got)
            print(q.id, names, len(got), "pages", sum(map(len, got.values())) // 1000, "k", flush=True)


if __name__ == "__main__":
    main()
