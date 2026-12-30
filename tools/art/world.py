"""Paints the ground that the game goes through, from the yard to the other side of the world, and saves every picture.

    python tools/art/world.py        writes assets/art/{world,glow,sky}.png, assets/art/sprites.png + sprites.json, .forge/sheet.png
"""
import json
import math
from pathlib import Path

import numpy as np
from PIL import Image

from px import Canvas, Sprite, dither, mix, noise, rgb, seeded
from sprites import ALL, crystal

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets" / "art"
W, LAYER, END = 1024, 360, 360
H = LAYER * 7 + END

# From the lightest to the darkest, for each hundred points.
SOIL = [
    ["#c07a48", "#a5623c", "#8a4e34", "#6f3c2e", "#542b28"],
    ["#cf6247", "#b14b3c", "#923a36", "#742c31", "#561f2a"],
    ["#dcae6a", "#c29052", "#a37343", "#825739", "#5f3d30"],
    ["#7d86a8", "#666c93", "#51547c", "#3e3f64", "#2c2b4b"],
    ["#7a4fa0", "#613c86", "#4a2c6c", "#362053", "#25153c"],
    ["#6d3a4a", "#53293c", "#3e1c30", "#2c1326", "#1d0c1c"],
    ["#4f8a8c", "#3b6e78", "#2c5464", "#213e52", "#172a3e"],
]


def soil(c, y0, y1, tones, seed):
    """Packed earth: soft patches of tone with clods, each one lit from above."""
    h = y1 - y0
    field = noise(W, h, 64, seed) * .5 + noise(W, h, 22, seed + 1) * .32 + noise(W, h, 8, seed + 2) * .18
    tone = dither(np.clip((field - .2) * 1.25, 0, 1), 3) + 1
    c.c[y0:y1] = np.array([rgb(t) for t in tones])[tone]
    r = seeded(seed)
    for _ in range(int(W * h / 420)):
        x, y, k = r.randrange(W), r.randrange(y0, y1), r.choice((1.6, 2.2, 2.2, 3, 3, 4, 5.5, 7))
        s = Sprite(20, 16)
        base = r.choice(tones[1:4])
        s.ell(10, 8, k, k * .72, tones[4])
        s.ell(10, 7.3, k * .92, k * .62, base)
        s.ell(9.4, 6.6, k * .55, k * .3, tones[max(0, tones.index(base) - 1)])
        s.a[max(0, y1 - y + 8):] = False
        c.stamp(s, x - 10, y - 8)


def edge(c, y, above, below, seed):
    """Where one ground turns into the next: a broken border of stones."""
    r = seeded(seed)
    wave = noise(W, 1, 40, seed)[0]
    for x in range(W):
        n = int(wave[x] * 22) - 4
        c.c[y:y + n, x] = c.c[y - n:y, x][::-1] if n > 0 else c.c[y:y + max(0, n), x]
        c.c[y + max(0, n):y + max(0, n) + 2, x] = rgb(below[4])
    for _ in range(46):
        x, k = r.randrange(W), r.uniform(5, 12)
        s = Sprite(34, 26)
        s.ell(17, 13, k, k * .66, r.choice((above[2], below[1], below[2])), .3)
        s.outline(below[4])
        c.stamp(s, x, y + r.randint(-10, 14))


def hollow(c, mask, y0, x0, tones, glow=0):
    """Opens a cave: dark back wall, shadow under the ceiling, light on the floor."""
    h, w = mask.shape
    back = np.array([rgb(mix(tones[4], "#0c0618", k)) for k in (.62, .5, .38)])
    f = dither(noise(w, h, 14, h + w) * .7 + np.linspace(0, .3, h)[:, None], 3)
    pad = np.pad(mask, 3)
    up = lambda n: pad[3 - n:3 - n + h, 3:-3]
    down = lambda n: pad[3 + n:3 + n + h, 3:-3]
    near = (pad[3:-3, 2:-4] | pad[3:-3, 4:-2] | pad[2:-4, 3:-3] | pad[4:-2, 3:-3]) & ~mask
    ys, xs = np.nonzero(mask)
    c.c[ys + y0, (xs + x0) % W] = back[f[ys, xs]]
    for sel, tone in ((mask & ~up(2), mix(tones[4], "#0c0618", .8)), (mask & ~down(1), mix(tones[4], "#0c0618", .2)), (near, tones[4])):
        ys, xs = np.nonzero(sel)
        c.c[ys + y0, (xs + x0) % W] = rgb(tone) if isinstance(tone, str) else tone
    floor = np.zeros_like(mask)
    floor[1:] = mask[:-1] & ~mask[1:]
    ys, xs = np.nonzero(floor)
    for k, t in enumerate((0, 1, 2)):
        ok = ys + k + y0 < H
        c.c[ys[ok] + k + y0, (xs[ok] + x0) % W] = rgb(tones[t])
    _ = glow


def blob(w, h, seed, rough=.3):
    ys, xs = np.mgrid[0:h, 0:w] + .5
    d = ((xs - w / 2) / (w / 2)) ** 2 + ((ys - h / 2) / (h / 2)) ** 2
    return d + (noise(w, h, 18, seed) - .5) * rough * 2 + (noise(w, h, 7, seed + 3) - .5) * rough < .82


def root(c, x, y, long, seed, color="#7a4a34", lit="#a06a48"):
    r = seeded(seed)
    wide = 5.0
    for k in range(long):
        wide = max(1, 5 * (1 - k / long))
        x += r.uniform(-1.1, 1.1) + math.sin(k / 13 + seed) * .5
        n = int(round(wide))
        for d in range(n):
            c.c[y + k, int(x + d) % W] = rgb(lit if d == 0 else color)
        if k % 23 == 11 and k < long - 20:
            side, sx, sy = r.choice((-1, 1)), x, y + k
            for j in range(r.randint(10, 26)):
                sx += side * r.uniform(.4, 1.3)
                sy += r.uniform(.1, .9)
                c.c[int(sy), int(sx) % W] = rgb(color)
                c.c[int(sy) + 1, int(sx) % W] = rgb(color)


def yard(c):
    t = SOIL[0]
    r = seeded(3)
    for x, long, s in ((92, 210, 1), (128, 150, 2), (430, 120, 4), (640, 170, 5), (870, 130, 6), (905, 200, 7)):
        root(c, x, 8, long, s)
    # manioc, still in the ground
    for x, y in ((250, 18), (276, 14), (742, 20), (768, 16)):
        s = Sprite(26, 66)
        s.poly([(8, 2), (17, 2), (20, 24), (15, 62), (9, 40)], "#8a5a3c", .35)
        for k in (12, 24, 36, 47):
            s.line([(8, k), (13, k + 1)], "#6b4230", 1)
        s.outline(t[4])
        c.stamp(s, x, y)
    for x, y in ((200, 150), (560, 90), (830, 230), (380, 250)):
        s = Sprite(30, 14)
        s.line([(2, 9), (8, 5), (14, 9), (20, 5), (27, 8)], "#f08a8a", 3)
        s.line([(3, 8), (8, 4.4), (14, 8), (20, 4.4)], "#ffb8a8", 1)
        s.outline(t[4])
        c.stamp(s, x, y)
    # a leaking pipe
    s = Sprite(180, 90)
    s.line([(0, 20), (120, 20), (120, 90)], "#8fa0a8", 11)
    s.line([(0, 17), (118, 17)], "#d2e0e4", 2)
    s.rect(110, 10, 20, 20, "#74868f", .4).rect(50, 11, 10, 18, "#74868f", .4)
    s.outline(t[4])
    c.stamp(s, 470, 190)
    put(c, "flipflop", 330, 170)
    put(c, "bone", 690, 262)
    put(c, "yoyo", 60, 280)
    for _ in range(40):
        x, y = r.randrange(W), r.randrange(30, 340)
        s = Sprite(22, 18)
        s.ell(11, 9, r.uniform(3, 7), r.uniform(3, 5), r.choice(("#b8a89c", "#9a8a8a", "#d0bfa8")), .4).outline(t[4])
        c.stamp(s, x, y)


def put(c, name, x, y, flip=False, down=False):
    s = ALL[name]
    c.stamp(s.flip(flip, down) if flip or down else s, x, y)


def nest(c, y0):
    t = SOIL[1]
    rooms = [(70, 40, 120, 58), (250, 110, 140, 66), (90, 200, 150, 70), (330, 250, 120, 60), (520, 60, 130, 60), (640, 190, 160, 76), (850, 90, 130, 64), (830, 260, 140, 60)]
    ways = [(0, 1), (1, 2), (1, 3), (1, 4), (4, 5), (5, 6), (6, 7), (0, 2)]
    mask = np.zeros((LAYER, W), bool)
    for a, b in ways:
        (x1, y1, w1, h1), (x2, y2, w2, h2) = rooms[a], rooms[b]
        ax, ay, bx, by = x1 + w1 / 2, y1 + h1 / 2, x2 + w2 / 2, y2 + h2 / 2
        for k in range(90):
            f = k / 89
            x, y = ax + (bx - ax) * f, ay + (by - ay) * f + math.sin(f * 9 + a) * 9
            yy, xx = np.ogrid[0:LAYER, 0:W]
            mask |= (xx - x) ** 2 + (yy - y) ** 2 < 52 + 14 * math.sin(k * .7)
    for n, (x, y, w, h) in enumerate(rooms):
        mask[y:y + h, x:x + w] |= blob(w, h, 40 + n, .16)
    hollow(c, mask, y0, 0, t)
    r = seeded(9)
    for n, (x, y, w, h) in enumerate(rooms):
        for k in range(5):
            put(c, "ant", x + 16 + k * (w - 40) // 5 + r.randint(0, 6), y0 + y + h - 17 - (k % 2) * 0, k % 2 == 0)
    names = ["key", "sock", "lid", "remote", "key", "lid", "sock", "remote"]
    for (x, y, w, h), name in zip(rooms, names):
        s = ALL[name]
        c.stamp(s, x + w / 2 - s.w / 2 + 4, y0 + y + h - s.h - 7)


def fossils(c, y0):
    t = SOIL[2]
    wave = noise(W, 1, 90, 77)[0] * 26
    for n, y in enumerate((38, 60, 132, 150, 232, 250, 320)):
        for x in range(W):
            yy = int(y + wave[x])
            c.c[y0 + yy:y0 + yy + (4 if n % 2 else 2), x] = rgb(t[0] if n % 2 else t[4])
    put(c, "dino", 80, y0 + 150)
    put(c, "dino", 610, y0 + 60, True)
    for name, x, y in (("urn", 420, 240), ("skull", 380, 90), ("ammonite", 40, 100), ("ammonite", 500, 60), ("ammonite", 880, 220), ("fishbone", 520, 180), ("fishbone", 950, 120), ("bone", 760, 270), ("urn", 930, 260), ("ammonite", 330, 300)):
        put(c, name, x, y0 + y)


def cave(c, y0):
    t = SOIL[3]
    ys, xs = np.mgrid[0:LAYER, 0:W]
    top = 34 + noise(W, 1, 60, 5)[0] * 56
    bottom = 300 - noise(W, 1, 80, 6)[0] * 40
    r = seeded(11)
    top0, bottom0 = top.copy(), bottom.copy()
    for _ in range(46):
        x, long, wide = r.randrange(W), r.uniform(20, 86), r.uniform(5, 13)
        d = np.abs((np.arange(W) - x + W / 2) % W - W / 2)
        top = np.maximum(top, top0[x] + long * np.clip(1 - d / wide, 0, 1))
    for _ in range(22):
        x, long, wide = r.randrange(W), r.uniform(16, 60), r.uniform(6, 14)
        d = np.abs((np.arange(W) - x + W / 2) % W - W / 2)
        bottom = np.minimum(bottom, bottom0[x] - long * np.clip(1 - d / wide, 0, 1))
    mask = (ys > top) & (ys < bottom)
    hollow(c, mask, y0, 0, t)
    # the lake in the low parts
    level = 268
    lake = mask & (ys > level)
    yy, xx = np.nonzero(lake)
    tone = dither(np.clip((ys - level) / 40, 0, 1), 4)
    c.c[yy + y0, xx] = np.array([rgb(k) for k in ("#3fb0b8", "#2f8ca4", "#256c8c", "#1d5074")])[tone[yy, xx]]
    c.g[yy + y0, xx] = 60
    line = lake & (ys <= level + 1)
    yy, xx = np.nonzero(line)
    c.c[yy + y0, xx] = rgb("#a8f0e8")
    c.g[yy + y0, xx] = 130
    # hands and beasts painted on the wall
    red = "#c4604c"
    for x, y in ((210, 170), (236, 162), (700, 178)):
        s = Sprite(18, 18)
        s.ell(9, 11, 4, 4.4, red)
        for k in range(4):
            s.line([(6 + k * 2.2, 9), (5 + k * 2.6, 3)], red, 1.2)
        s.line([(5, 12), (1, 9)], red, 1.2)
        c.stamp(s, x, y0 + y)
    s = Sprite(56, 34)
    s.line([(10, 14), (38, 12)], red, 6)
    for x in (12, 18, 32, 38):
        s.line([(x, 16), (x - 2, 29)], red, 1.6)
    s.line([(38, 12), (46, 6)], red, 3)
    s.line([(46, 6), (44, 0)], red, 1)
    s.line([(46, 6), (51, 1)], red, 1)
    c.stamp(s, 740, y0 + 172)
    for x in (60, 330, 560, 850, 930):
        put(c, "bat", x, y0 + 118 + x % 40)


def crystals(c, y0):
    t = SOIL[4]
    r = seeded(21)
    for n, (x, y, w, h) in enumerate(((40, 30, 230, 120), (330, 190, 260, 140), (640, 40, 220, 130), (800, 220, 220, 120), (90, 220, 190, 110))):
        m = blob(w, h, 60 + n, .22)
        hollow(c, m, y0 + y, x, t)
        floor = y0 + y + h - 12
        for k in range(4):
            name = r.choice(("geode", "geode_blue"))
            put(c, name, x + 14 + k * (w - 80) / 3.4, floor - 58 + abs(k - 1.5) * -9 + 4, k % 2 == 0)
        put(c, r.choice(("geode", "geode_blue")), x + w * .42, y0 + y + 2, False, True)
        put(c, "shroom", x + w * .28, floor - 28)
        put(c, "shroom", x + w * .68, floor - 26)
    for _ in range(70):
        x, y = r.randrange(W), r.randrange(y0 + 12, y0 + LAYER - 20)
        s = Sprite(20, 22)
        crystal(s, 10, 19, r.uniform(4, 7), r.uniform(8, 16), r.choice(("#c77bf5", "#56c8f0", "#e07bd8", "#4ad8d0")), r.uniform(-4, 4), 170)
        s.outline(t[4])
        c.stamp(s, x, y)


def fire(c, y0):
    t = SOIL[5]
    ys, xs = np.mgrid[0:LAYER, 0:W]
    a = np.abs(noise(W, LAYER, 52, 90) - .5) + (noise(W, LAYER, 12, 91) - .5) * .05
    hot = np.array([rgb(k) for k in ("#fff2a0", "#ffc83c", "#ff8a2c", "#e0482c", "#8a1f2c")])
    for k, lim in reversed(list(enumerate((.006, .014, .024, .034, .046)))):
        yy, xx = np.nonzero(a < lim)
        c.c[yy + y0, xx] = hot[k]
        c.g[yy + y0, xx] = (255, 255, 235, 190, 70)[k]
    mask = np.zeros((LAYER, W), bool)
    for n, (x, y, w, h) in enumerate(((30, 60, 300, 120), (420, 190, 330, 130), (760, 40, 240, 120))):
        m = blob(w, h, 80 + n, .18)
        hollow(c, m, y0 + y, x, t)
        level = int(h * .58)
        yy, xx = np.nonzero(m & (np.mgrid[0:h, 0:w][0] > level + 2 * np.sin(np.mgrid[0:h, 0:w][1] / 9)))
        tone = 3 - dither(np.clip(1 - (yy - level)[None] / (h * .42), 0, 1), 4)[0]
        c.c[yy + y0 + y, xx + x] = hot[tone]
        c.g[yy + y0 + y, xx + x] = 255
    _ = mask


def far(c, y0):
    t = SOIL[6]
    r = seeded(33)
    for x, long, s in ((120, 220, 21), (150, 160, 22), (520, 190, 23), (820, 210, 24), (850, 150, 25)):
        # roots of a tree that grows the other way
        part = Canvas(W, LAYER)
        part.c[:] = 1
        root(part, x, 0, long, s, "#6d4658", "#94687a")
        flip = part.c[::-1]
        m = (flip != 1).any(axis=2)
        yy, xx = np.nonzero(m)
        c.c[yy + y0, xx] = flip[yy, xx]
    for name, x, y in (("daruma", 250, 210), ("luckycat", 610, 180), ("paperlamp", 380, 120), ("paperlamp", 720, 90), ("paperlamp", 60, 150), ("daruma", 930, 240), ("luckycat", 330, 290), ("paperlamp", 980, 60), ("urn", 480, 70)):
        put(c, name, x, y0 + y, False, True)
    for _ in range(40):
        s = Sprite(22, 18)
        s.ell(11, 9, r.uniform(3, 8), r.uniform(3, 6), r.choice(("#8fb8b4", "#6a94a0", "#b8d0c0")), .4).outline(t[4])
        c.stamp(s, r.randrange(W), r.randrange(y0 + 10, y0 + LAYER - 24))


def japan(c, y0):
    """The sky of the other side, upside down: its ground is our ceiling."""
    v = np.linspace(0, 1, END)[:, None] * np.ones((1, W))
    tones = np.array([rgb(k) for k in ("#ffd9c0", "#ffc4c4", "#f7a8c4", "#d890c8", "#a87cc8", "#7c6cc0")])
    c.c[y0:] = tones[dither(v, 6)]
    c.g[y0:] = 255
    r = seeded(4)
    for x, y in ((60, 190), (330, 250), (610, 210), (880, 270)):
        s = ALL["cloud"].flip(False, True)
        s.g[s.a] = 255
        c.stamp(s, x, y0 + y, "#ffd0e0", .35)
    for name, x in (("fuji", 420), ("sakura", 90), ("torii", 250), ("pagoda", 610), ("sakura", 760), ("sakura", 930)):
        s = ALL[name].flip(False, True)
        s.g[s.a] = 255
        c.stamp(s, x, y0 + 6)
    grass(c, y0, True, ("#b8e07a", "#7cc05a", "#4a9a4c", "#2f7044"), 12)
    for _ in range(90):
        x, y = r.randrange(W), r.randrange(y0 + 40, H)
        c.c[y, x:x + 2] = rgb("#ffe6f0")


def grass(c, y, down, tones, seed):
    r = seeded(seed)
    for x in range(W):
        n = 5 + int(3 * math.sin(x * .11) + 2 * math.sin(x * .37)) + r.randint(0, 3)
        for k in range(n + 6):
            yy = y + (k - 6) if down else y + k
            if 0 <= yy < H:
                c.c[yy, x] = rgb(tones[0] if (k == n + 5 if down else k == 0) else tones[1] if k < 5 else tones[2] if k < n + 2 else tones[3])
                if down:
                    c.g[yy, x] = 255


def sky():
    """What stands behind the yard: 1024 x 360, the ground line at the bottom."""
    c = Canvas(W, 360)
    v = np.linspace(0, 1, 360)[:, None] * np.ones((1, W))
    tones = np.array([rgb(k) for k in ("#2f8fd0", "#3f9fd8", "#4facdf", "#63b9e6", "#7cc9ea", "#9bd9ee", "#c4eaf0")])
    c.c[:] = tones[dither(v ** 1.2, 7)]
    for base, high, color, seed, size in ((338, 44, "#8ccbd2", 1, 170), (350, 34, "#6db7a0", 2, 110), (358, 22, "#4f9f70", 3, 80)):
        ridge = base - noise(W, 1, size, seed)[0] * high - noise(W, 1, 26, seed + 5)[0] * 12
        for x in range(W):
            c.c[int(ridge[x]):, x] = rgb(color)
            c.c[int(ridge[x]):int(ridge[x]) + 2, x] = mix(color, "#fff8d8", .35)
    return c


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    c = Canvas(W, H)
    for n, tones in enumerate(SOIL):
        soil(c, n * LAYER, (n + 1) * LAYER, tones, 100 + n * 7)
    for n in range(1, 7):
        edge(c, n * LAYER, SOIL[n - 1], SOIL[n], 200 + n)
    yard(c)
    nest(c, LAYER)
    fossils(c, 2 * LAYER)
    cave(c, 3 * LAYER)
    crystals(c, 4 * LAYER)
    fire(c, 5 * LAYER)
    far(c, 6 * LAYER)
    japan(c, 7 * LAYER)
    grass(c, 0, False, ("#c4e860", "#7cc84a", "#4a9a40", "#6d4a2c"), 5)
    Image.fromarray(c.c).quantize(255, dither=Image.Dither.NONE).save(OUT / "world.png", optimize=True)
    Image.fromarray(c.g).save(OUT / "glow.png", optimize=True)
    Image.fromarray(sky().c).quantize(128, dither=Image.Dither.NONE).save(OUT / "sky.png", optimize=True)
    for name in list(ALL):
        if name.startswith(("bolota_", "ball_", "tier_", "rev_")):
            ALL[name + "_big"] = ALL[name].double()
    # what belongs to a pack goes to the folder of the pack: the game does not know its name
    for pack in ("futebol", "anime", "jogos", "biblia", "telas", "musica", "desenhos", "historia", "comida", "natureza", "esportes", "internet", "mundo"):
        folder = ROOT / "data" / "pacotes" / pack / "arte"
        folder.mkdir(parents=True, exist_ok=True)
        ALL.pop(f"pack_{pack}").image().save(folder / "icone.png", optimize=True)
        for name in [n for n in ALL if n.startswith(pack + "_")]:
            ALL.pop(name).image().save(folder / f"{name.split('_', 1)[1]}.png", optimize=True)
    # one sheet with every sprite, plus where each one is
    x = y = high = 0
    spots = {}
    for name, s in sorted(ALL.items(), key=lambda i: -i[1].h):
        if x + s.w > 1024:
            x, y, high = 0, y + high + 1, 0
        spots[name] = [x, y, s.w, s.h]
        x, high = x + s.w + 1, max(high, s.h)
    sheet, light = Image.new("RGBA", (1024, y + high)), Image.new("L", (1024, y + high))
    for name, (px, py, _, _) in spots.items():
        sheet.paste(ALL[name].image(), (px, py))
        light.paste(Image.fromarray(ALL[name].g * ALL[name].a), (px, py))
    sheet.save(OUT / "sprites.png", optimize=True)
    light.save(OUT / "sprites-glow.png", optimize=True)
    (OUT / "sprites.json").write_text(json.dumps(spots), encoding="utf-8", newline="\n")
    back = Image.new("RGBA", sheet.size, "#6a5a7a")
    back.alpha_composite(sheet)
    back.convert("RGB").resize((sheet.width * 2, sheet.height * 2), Image.NEAREST).save(ROOT / ".forge" / "sheet.png")
    print(len(ALL), "sprites", sheet.size, {p.name: p.stat().st_size // 1024 for p in OUT.glob("*")})


if __name__ == "__main__":
    main()
