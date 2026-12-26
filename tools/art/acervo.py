"""Pictures of the game for Acervo, put together from its own art, with no menu and no text: python tools/art/acervo.py

Writes docs/acervo (cover.png, hero.png, logo.png, icon.png) through _organizacao/make-game-art.py.
"""
import json
import subprocess
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / "assets/art"
INK, DUG = (30, 12, 24), (38, 14, 36)
sky, world, sheet = (Image.open(ART / f"{n}.png").convert("RGBA") for n in ("sky", "world", "sprites"))
places = json.loads((ART / "sprites.json").read_text(encoding="utf-8"))


def sprite(name):
    x, y, w, h = places[name][:4]
    return sheet.crop((x, y, x + w, y + h))


def rough(n):
    return ((((n & 0xFFFFFFFF) * 0x9E3779B1) & 0xFFFFFFFF) >> 13) % 5 - 2


def scene(size, ground, left, hole, depth, things):
    """A window of the world: rows of sky, the way down at column hole and the armadillo at its end."""
    w, h = size
    out = Image.new("RGBA", size)
    wide = world.width
    for n in range(-1, w // wide + 2):
        out.paste(sky, (n * wide - left, ground - sky.height))
        out.paste(world.crop((0, 0, wide, h - ground)), (n * wide - left, ground))
    for name, x, up in things:
        out.alpha_composite(sprite(name), (x, ground - up))
    px = out.load()
    for y in range(ground + 1, ground + depth):
        edge = rough((y - ground) // 4)
        for x in range(hole - 50 + edge, hole + 50 + edge):
            side = abs(x - hole - edge)
            k = 0.82 if side > 43 else 0.68
            px[x, y] = (*INK, 255) if side > 47 else (*(int(a + (b - a) * k) for a, b in zip(px[x, y], DUG)), 255)
    who = sprite("bolota_joy_big")
    out.alpha_composite(who, (hole - who.width // 2, ground + depth - who.height // 2 - 6))
    return out


def main():
    work = ROOT / ".forge/acervo"
    work.mkdir(parents=True, exist_ok=True)
    hero = scene((960, 310), 126, 40, 480, 96, [("sun", 820, 118), ("cloud", 250, 104), ("cloud_small", 610, 84), ("ipe", 150, 112), ("hen", 330, 21), ("clothes", 580, 47), ("house", 700, 90), ("watertank", 822, 70)])
    cover = scene((300, 450), 212, 170, 150, 156, [("sun", 226, 112), ("ipe", -0, 112), ("house", 202, 90)])
    hero.resize((3840, 1240), Image.NEAREST).save(work / "hero.png")
    cover.resize((600, 900), Image.NEAREST).save(work / "cover.png")
    tool = ROOT.parent / "_organizacao/make-game-art.py"
    subprocess.run([sys.executable, str(tool), "--title", "Cafundó", "--shot", str(work / "hero.png"), "--cover-shot", str(work / "cover.png"),
                    "--out", str(ROOT / "docs/acervo"), "--font", str(ROOT / "assets/fonts/Jersey15-Regular.ttf"), "--ink", "#fff3dc", "--edge", "#26102c",
                    "--pixel", "--icon-image", str(ROOT / "assets/icone.png")], check=True)


if __name__ == "__main__":
    main()
