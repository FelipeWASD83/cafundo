"""Pictures of the finished screens before any game code: `python tools/art/mock.py 1|2` writes docs/ui/imagem-*.png."""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / "assets" / "art"
FONTS = ROOT / ".forge" / "fonts"
W, H = 860, 360
WORLD, GLOW = (np.asarray(Image.open(ART / f"{n}.png").convert(m)) for n, m in (("world", "RGB"), ("glow", "L")))
SKY = np.asarray(Image.open(ART / "sky.png").convert("RGB"))
SHEET, SPOT = Image.open(ART / "sprites.png"), json.loads((ART / "sprites.json").read_text())
INK, PAPER, LINE = (36, 16, 51), (255, 244, 220), (255, 207, 63)


def sprite(name, k=1, flip=False):
    x, y, w, h = SPOT[name]
    s = SHEET.crop((x, y, x + w, y + h))
    s = s.transpose(Image.FLIP_LEFT_RIGHT) if flip else s
    return s.resize((round(w * k), round(h * k)), Image.NEAREST)


def scene(top):
    """The world with the camera at `top` (0 = grass line at the top of the picture)."""
    out = np.zeros((H, W, 3), np.uint8)
    for y in range(H):
        d = y + top
        out[y] = WORLD[d, 82:82 + W] if d >= 0 else SKY[max(0, 360 + d), 82:82 + W]
    return Image.fromarray(out).convert("RGBA")


def dark(im, x, y, r, top, amount=.72):
    a = np.asarray(im.convert("RGB")).astype(float)
    ys, xs = np.mgrid[0:H, 0:W]
    d = np.hypot(xs - x, ys - y) / r
    k = np.floor(np.clip((d - .7) / .7, 0, 1) * 4) / 4 * amount
    glow = np.array([GLOW[min(len(GLOW) - 1, max(0, q + top)), 82:82 + W] for q in range(H)]) / 255
    k = k * (1 - glow)
    k = k[..., None]
    return Image.fromarray((a * (1 - k) + np.array([14, 6, 30]) * k).astype(np.uint8)).convert("RGBA")


def font(name, size):
    return ImageFont.truetype(str(FONTS / name), size)


BIG, MID, SMALL = lambda n: font("PixelifySans.ttf", n), None, None


def text(d, x, y, s, f, color=PAPER, anchor="mm", shade=INK):
    if shade:
        for dx, dy in ((0, 1), (1, 1), (-1, 1), (0, 2), (1, 0), (-1, 0), (0, -1)):
            d.text((x + dx, y + dy), s, font=f, fill=shade, anchor=anchor)
    d.text((x, y), s, font=f, fill=color, anchor=anchor)


def plate(d, x, y, w, h, fill, line=INK, lit=None, cut=3):
    """A slab with stepped corners, lit on top and heavy at the bottom."""
    def box(x, y, w, h, c, q):
        for k in range(q):
            d.rectangle([x + q - k, y + k, x + w - 1 - q + k, y + h - 1 - k], fill=c)
        d.rectangle([x, y + q, x + w - 1, y + h - 1 - q], fill=c)
    box(x - 2, y - 2, w + 4, h + 6, line, cut + 1)
    box(x, y, w, h, fill, cut)
    if lit:
        d.rectangle([x + cut, y, x + w - 1 - cut, y + 1], fill=lit)


def cavity(im, x, y, w, h, tone, seed=1):
    """A chamber dug in the ground, as in an ant farm."""
    rnd = np.random.default_rng(seed)
    d = ImageDraw.Draw(im)
    pts = []
    n = 44
    for k in range(n):
        a = k / n * 2 * np.pi
        c, s = np.cos(a), np.sin(a)
        r = rnd.uniform(.96, 1.04)
        p = 3.2
        q = (abs(c) ** p + abs(s) ** p) ** (-1 / p) * r
        pts.append((x + w / 2 + w / 2 * c * q, y + h / 2 + h / 2 * s * q))
    d.polygon([(a, b + 3) for a, b in pts], fill=tone[1])
    d.polygon(pts, fill=tone[2])
    cx, cy = x + w / 2, y + h / 2 + 3
    d.polygon([(cx + (a - cx) * (1 - 5 / w), cy + (b - cy) * (1 - 5 / h)) for a, b in pts], fill=tone[0])


SOILTONE = ((52, 24, 32), (208, 138, 88), (30, 12, 24))


def shaft(im, x, y0, y1, wide=46):
    a = np.asarray(im.convert("RGB")).copy()
    rnd = np.random.default_rng(3)
    j = 0
    for y in range(max(0, y0), min(H, y1)):
        if y % 4 == 0:
            j = rnd.integers(-2, 3)
        l, r = x - wide // 2 + j, x + wide // 2 + j
        a[y, l:r] = a[y, l:r] * .34 + np.array([20, 6, 22]) * .5
        a[y, l:l + 2] = (30, 12, 24)
        a[y, r - 2:r] = (30, 12, 24)
    return Image.fromarray(a).convert("RGBA")


def hud(v):
    top = 214
    im = scene(top)
    im = shaft(im, 200, 0, 196)
    im = dark(im, 330, 170, 250, top)
    im.alpha_composite(sprite("bolota_calm", 1), (172, 150))
    d = ImageDraw.Draw(im)
    for n in range(7):
        x = W // 2 - 84 + n * 28
        plate(d, x - 9, 12, 18, 12, [(169, 154, 146), (226, 166, 84), (111, 240, 208)][n] if n < 3 else (255, 244, 220) if n == 3 else (74, 40, 60), cut=2)
    if v == 1:
        plate(d, 240, 60, 400, 80, (58, 26, 60))
        text(d, 440, 88, "Diga um objeto que", BIG(26))
        text(d, 440, 114, "existe em toda cozinha", BIG(26))
        plate(d, 270, 176, 340, 44, PAPER)
        text(d, 440, 198, "escorredor_", BIG(28), INK, shade=None)
        d.rectangle([270, 232, 500, 235], fill=(255, 122, 44))
        text(d, 440, 260, "garfo já é outra coisa", BIG(14))
        text(d, 60, 24, "150", BIG(30))
    else:
        plate(d, 246, 46, 420, 92, (52, 22, 58), lit=(116, 62, 112))
        text(d, 456, 74, "Diga um objeto que", BIG(32), shade=None)
        text(d, 456, 106, "existe em toda cozinha", BIG(32), shade=None)
        text(d, 456, 152, "Vale utensílio, móvel ou aparelho", font("Jersey15-Regular.ttf", 15))
        plate(d, 246, 172, 420, 50, PAPER, lit=(255, 255, 255))
        text(d, 456, 196, "escorredor", BIG(36), INK, shade=None)
        d.rectangle([552, 180, 555, 212], fill=(232, 80, 58))
        # fuse
        d.rectangle([250, 236, 662, 239], fill=(36, 16, 51))
        d.rectangle([250, 234, 540, 238], fill=(214, 168, 110))
        for x in range(250, 540, 6):
            d.rectangle([x, 234, x + 1, 238], fill=(150, 98, 60))
        im.alpha_composite(sprite("ember", 1), (536, 229))
        plate(d, 330, 254, 252, 22, INK, line=INK, cut=2)
        text(d, 456, 265, "“garfo” já é outra coisa", font("Jersey15-Regular.ttf", 15), LINE, shade=None)
        # depth ruler
        for y in range(6, H, 12):
            q = (y + top) % 60 < 12
            d.rectangle([762 - (10 if q else 4), y, 762, y + 1], fill=PAPER)
        plate(d, 770, 168, 74, 34, (232, 80, 58), lit=(255, 150, 120))
        text(d, 807, 184, "150", BIG(30), shade=None)
        d.polygon([(764, 185), (770, 179), (770, 191)], fill=(232, 80, 58))
        text(d, 456, 344, "Enter responde    Esc pausa", font("Jersey15-Regular.ttf", 15))
    return im


def menu(v):
    top = -150 if v == 1 else -128
    g = -top
    im = scene(top)
    for n, x, y in (("sun", 700, 8), ("cloud", 90, 16), ("cloud_small", 560, 40), ("cloud", 610, 66), ("ipe", 20, g - 112), ("house", 684, g - 90), ("watertank", 800, g - 70), ("clothes", 560, g - 47), ("hen", 520, g - 21)):
        im.alpha_composite(sprite(n), (x, y))
    d = ImageDraw.Draw(im)
    f = lambda n: font("Jersey15-Regular.ttf", n)
    if v == 1:
        text(d, 300, 60, "Cafundó", BIG(72))
        cavity(im, 320, 176, 220, 90, SOILTONE, 1)
        im.alpha_composite(sprite("m_daily"), (340, 190))
        text(d, 460, 220, "Buraco de hoje", BIG(20))
        for n, (s, t) in enumerate((("m_free", "Livre"), ("m_reverse", "Ao contrário"), ("m_archive", "Dias perdidos"), ("m_finds", "Achados"))):
            x = (30, 170, 560, 700)[n]
            cavity(im, x, 180, 120, 76, SOILTONE, n + 3)
            im.alpha_composite(sprite(s), (x + 36, 186))
            text(d, x + 60, 246, t, f(15))
        for n, (s, t) in enumerate((("pack_futebol", "Futebol"), ("pack_anime", "Anime"), ("pack_jogos", "Jogos"), ("pack_biblia", "Bíblia"))):
            x = 170 + n * 135
            cavity(im, x, 282, 115, 70, SOILTONE, n + 9)
            im.alpha_composite(sprite(s), (x + 34, 284))
            text(d, x + 58, 342, t, f(15))
    else:
        text(d, 336, 58, "Cafundó", BIG(84), PAPER)
        text(d, 336, 104, "Quanto mais rara a resposta, mais fundo você cava", f(15))
        ways = [((430, 128), (430, 180)), ((330, 196), (236, 178)), ((540, 196), (640, 178)), ((330, 238), (236, 250)), ((540, 238), (640, 250)), ((400, 260), (150, 320)), ((410, 260), (330, 320)), ((450, 260), (520, 320)), ((470, 260), (710, 320))]
        for (x1, y1), (x2, y2) in ways:
            d.line([(x1, y1 + 3), (x2, y2 + 3)], fill=SOILTONE[1], width=15)
            d.line([(x1, y1), (x2, y2)], fill=SOILTONE[2], width=15)
        cavity(im, 290, 142, 280, 126, SOILTONE, 1)
        d = ImageDraw.Draw(im)
        im.alpha_composite(sprite("bolota_joy"), (308, 206))
        text(d, 430, 164, "Buraco de hoje", BIG(18), LINE)
        text(d, 430, 188, "26 de dezembro", BIG(24))
        plate(d, 374, 208, 144, 42, (232, 80, 58), lit=(255, 150, 120))
        text(d, 446, 228, "Cavar", BIG(32), shade=None)
        spots = ((70, 140, "m_free", "Livre"), (640, 140, "m_archive", "Dias perdidos"), (70, 218, "m_reverse", "Ao contrário"), (640, 218, "m_finds", "Achados"))
        for n, (x, y, s, t) in enumerate(spots):
            cavity(im, x, y, 166, 66, SOILTONE, n + 3)
            d = ImageDraw.Draw(im)
            im.alpha_composite(sprite(s), (x + 12, y + 8))
            text(d, x + 66, y + 33, t, BIG(16), anchor="lm")
        for n, (s, t, k) in enumerate((("pack_futebol", "Futebol", "21 de 50"), ("pack_anime", "Anime", "7 de 50"), ("pack_jogos", "Jogos", "novo"), ("pack_biblia", "Bíblia", "35 de 50"))):
            x = 74 + n * 184
            cavity(im, x, 296, 158, 58, SOILTONE, n + 9)
            d = ImageDraw.Draw(im)
            im.alpha_composite(sprite(s), (x + 8, 300))
            text(d, x + 62, 316, t, BIG(16), anchor="lm")
            text(d, x + 62, 334, k, f(15), LINE, anchor="lm")
        for x, s in ((8, "m_options"), (816, "m_exit")):
            im.alpha_composite(sprite(s, .75), (x, 316))
    return im


ROWS = [("tier_85", "Um objeto de cozinha", "Escorredor", 85), ("tier_10", "Uma cor", "Azul", 10), ("tier_30", "Uma ferramenta", "Alicate", 30), ("tier_60", "Um tecido", "Chita", 60),
        (None, "Um tipo de nó", "sem resposta", 0), ("tier_100", "Uma dança", "Fandango", 100), ("tier_15", "Uma flor", "Orquídea", 15)]
BEST = [(100, "Fandango", "dança de roda do litoral"), (100, "Cateretê", "de origem indígena, com palmas"), (85, "Lundu", "avó do samba"), (85, "Maxixe", "dança de salão do Rio antigo"), (60, "Quadrilha", ""), (60, "Tango", ""), (30, "Valsa", ""), (10, "Samba", ""), (10, "Forró", "")]


def full(v):
    top = 300 + 720
    im = dark(scene(top), 430, 180, 420, top, .6)
    d = ImageDraw.Draw(im)
    f = lambda n: font("Jersey15-Regular.ttf", n)
    dim = (190, 160, 200)
    if v == 1:
        text(d, 90, 60, "300", BIG(56))
        plate(d, 190, 16, 300, 290, (52, 22, 58))
        plate(d, 510, 16, 320, 290, (52, 22, 58))
        for n, (s, q, a, p) in enumerate(ROWS):
            y = 26 + n * 40
            text(d, 206, y + 8, q, f(15), dim, "lm", None)
            text(d, 206, y + 24, a, BIG(18), PAPER, "lm", None)
            text(d, 470, y + 16, str(p), BIG(22), PAPER, "rm", None)
        for n, (p, a, w) in enumerate(BEST):
            text(d, 526, 40 + n * 28, f"{p}  {a}", BIG(16), PAPER, "lm", None)
        for n, s in enumerate(("Outra partida", "Copiar", "Contestar", "Início")):
            plate(d, 190 + n * 160, 322, 150, 26, (52, 22, 58))
            text(d, 265 + n * 160, 334, s, f(15), shade=None)
    else:
        text(d, 24, 26, "Livre", BIG(18), LINE, "lm")
        text(d, 22, 66, "300", BIG(64), PAPER, "lm")
        text(d, 24, 104, "pontos, de 700", f(15), PAPER, "lm")
        text(d, 24, 124, "Seu recorde é 415", f(15), LINE, "lm")
        im.alpha_composite(sprite("bolota_joy", 2), (30, 176))
        plate(d, 196, 12, 272, 292, (52, 22, 58), lit=(116, 62, 112))
        for n, (s, q, a, p) in enumerate(ROWS):
            y = 16 + n * 41
            if n == 5:
                plate(d, 198, y + 1, 268, 38, (96, 44, 98), line=(47, 211, 181), cut=2)
            if s:
                k = .75
                w, h = SPOT[s][2:]
                im.alpha_composite(sprite(s, k), (round(222 - w * k / 2), round(y + 20 - h * k / 2)))
            text(d, 246, y + 11, q, f(15), dim if n != 5 else PAPER, "lm", None)
            text(d, 246, y + 27, a, BIG(20), PAPER if p else (150, 120, 150), "lm", None)
            text(d, 456, y + 21, str(p), BIG(24), PAPER, "rm", None)
        plate(d, 486, 12, 358, 292, PAPER, lit=(255, 255, 255))
        text(d, 500, 30, "Uma dança", BIG(24), INK, "lm", None)
        text(d, 500, 50, "A sua é a 38ª mais lembrada, de 74", f(15), (176, 52, 60), "lm", None)
        y = 64
        for p, group in ((100, BEST[:2]), (85, BEST[2:4]), (60, BEST[4:6]), (30, BEST[6:7]), (10, BEST[7:])):
            s = f"tier_{p}"
            w, h = SPOT[s][2:]
            im.alpha_composite(sprite(s, .75), (round(518 - w * .375), round(y + 15 - h * .375)))
            text(d, 562, y + 15, str(p), BIG(18), (176, 52, 60), "rm", None)
            if p >= 85:
                for a, (_, name, w) in enumerate(group):
                    text(d, 574, y + 7 + a * 21, name, BIG(18), INK, "lm", None)
                    text(d, 664, y + 8 + a * 21, w, f(15), (110, 70, 110), "lm", None)
            else:
                text(d, 574, y + 15, ", ".join(g[1] for g in group), BIG(18), INK, "lm", None)
            y += 50 if p >= 85 else 45
        for (x, w, s) in ((196, 190, "Outra partida"), (402, 150, "Copiar resultado"), (568, 130, "Contestar"), (714, 130, "Início")):
            plate(d, x, 318, w, 30, (232, 80, 58) if x == 196 else (52, 22, 58), lit=(255, 150, 120) if x == 196 else (116, 62, 112))
            text(d, x + w // 2, 332, s, BIG(22) if x == 196 else BIG(16), shade=None)
    return im


v = int(sys.argv[1])
(ROOT / "docs" / "ui").mkdir(parents=True, exist_ok=True)
for name, make in (("hud", hud), ("menu", menu), ("carregada", full)):
    ImageDraw.ImageDraw.fontmode = "1"
    make(v).convert("RGB").resize((3440, 1440), Image.NEAREST).save(ROOT / "docs" / "ui" / f"imagem-{name}-{v}.png")
