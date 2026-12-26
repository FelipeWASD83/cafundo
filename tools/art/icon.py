"""Icon of the program: Bolota's lamp coming out of the hole.  python tools/art/icon.py"""
import json
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / "assets" / "art"
INK, SKY, GRASS, EARTH, DARK, DEEP = "#241033", "#7fd4e8", "#6fb83a", "#b4693c", "#7a3f3a", "#34163a"


def cut(name):
    place = json.loads((ART / "sprites.json").read_text(encoding="utf-8"))[name]
    x, y, w, h = (place[k] for k in ("x", "y", "w", "h")) if isinstance(place, dict) else place[:4]
    return Image.open(ART / "sprites.png").convert("RGBA").crop((x, y, x + w, y + h))


def draw(n=64):
    out = Image.new("RGBA", (n, n))
    d = ImageDraw.Draw(out)
    d.rounded_rectangle((0, 0, n - 1, n - 1), 9, INK)
    d.rounded_rectangle((2, 2, n - 3, n - 3), 7, SKY)
    d.rectangle((2, 15, n - 3, n - 10), EARTH)
    d.rounded_rectangle((2, 24, n - 3, n - 3), 7, EARTH)
    d.rectangle((2, 15, n - 3, 18), GRASS)
    for x in range(3, n - 4, 6):
        d.rectangle((x, 19, x + 2, 20), GRASS)
    for x, y in ((6, 28), (55, 34), (8, 47), (54, 52), (57, 24)):
        d.rectangle((x, y, x + 3, y + 2), DARK)
    d.polygon([(14, 15), (49, 15), (51, 36), (47, n - 4), (16, n - 4), (12, 36)], INK)
    d.polygon([(16, 15), (47, 15), (49, 36), (45, n - 5), (18, n - 5), (14, 36)], DEEP)
    b = cut("bolota_joy_big")
    b = b.crop(b.getbbox())
    k = min(46 / b.width, 50 / b.height)
    if k < 1:
        b = b.resize((round(b.width * k), round(b.height * k)), Image.NEAREST)
    out.alpha_composite(b, ((n - b.width) // 2, n - 4 - b.height))
    return out


if __name__ == "__main__":
    small = draw()
    big = small.resize((512, 512), Image.NEAREST)
    big.save(ROOT / "assets" / "icone.png")
    big.resize((256, 256), Image.LANCZOS).save(ROOT / "assets" / "icone.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
