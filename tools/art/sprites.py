"""Every small drawing of Cafundó. `ALL` maps a name to its Sprite."""
import math

import numpy as np

from px import Sprite, mix, seeded

ALL = {}
INK = "#241033"


def sprite(w, h, line=INK):
    def add(f):
        s = Sprite(w, h)
        f(s)
        if line:
            s.outline(line)
        ALL[f.__name__] = s
        return s
    return add


# ------------------------------------------------------------------ Bolota, the armadillo

SHELL, SHELL2, SHELL3 = "#a99bc4", "#6f5f92", "#d6cbe8"
SKIN, SKIN2, PINK, HAT = "#f2c7a4", "#d79a80", "#f08a94", "#ffcf3f"


def bolota(face, arms="down"):
    s = Sprite(56, 52)
    # the armour: a dome of plates wider than the body
    s.ell(28, 31, 23, 18, SHELL, .35)
    for r in (20.5, 17.2, 13.8):
        s.put(s.mask_ell(28, 31, r, r * .79) & ~s.mask_ell(28, 31, r - 1.1, (r - 1.1) * .79), SHELL2)
    for k in range(13):
        a = math.radians(180 + k * 15)
        for r in (21.7, 18.8, 15.5):
            s.px(int(28 + r * math.cos(a)), int(31 + r * .79 * math.sin(a)), SHELL3, 1, 1)
    s.ell(28, 36, 11.5, 11, SKIN, .2)
    for y, w in ((41, 10), (44, 8)):
        s.rect(28 - w / 2, y, w, 1, SKIN2)
    for x in (19, 37):
        s.ell(x, 47, 5.4, 3, SKIN2, .3)
        for k in (-3, 0, 3):
            s.rect(x + k - .5, 48, 1, 2, "#fff8e8")
    if arms == "down":
        for x, d in ((14, -1), (42, 1)):
            s.ell(x, 36, 3.4, 5.6, SKIN2, .3, turn=-22 * d)
            for k in (-2, 0, 2):
                s.rect(x + d + k - .5, 41, 1, 3, "#fff8e8")
    else:
        for x, d in ((9, -1), (47, 1)):
            s.ell(x, 22, 3.4, 7, SKIN2, .3, turn=26 * d)
            for k in (-2, 0, 2):
                s.rect(x + d * 3 + k - .5, 12, 1, 3, "#fff8e8")
    # long upright ears
    for x, t in ((19, 14), (37, -14)):
        s.ell(x, 9, 3.8, 9, SKIN2, .3, turn=-t)
        s.ell(x, 9.5, 1.7, 6.4, PINK, turn=-t)
    # narrow head that ends in a long snout
    s.poly([(17, 15), (22, 9), (34, 9), (39, 15), (38, 22), (32.5, 28), (31.5, 34), (28, 36), (24.5, 34), (23.5, 28), (18, 22)], SKIN, .3)
    s.poly([(20, 10), (36, 10), (38, 15), (33, 13), (28, 18), (23, 13), (18, 15)], SHELL, .25)
    s.ell(28, 33.6, 3, 2.4, "#5a2a3c")
    s.px(26, 32, "#d79aa8")
    s.put(s.mask_ell(28, 12, 11.5, 8.4) & (s.y < 11), HAT, .4)
    s.rect(15, 10, 26, 2, "#d9932a")
    s.ell(28, 6.6, 4, 4, "#7a6a80", .3)
    s.ell(28, 6.6, 2.7, 2.7, "#fff8d0", glow=255)
    white, dark = "#ffffff", INK
    eyes = (22, 34)
    if face in ("calm", "wow", "side"):
        r = 3.4 if face != "wow" else 4.2
        for x in eyes:
            s.ell(x, 19, r, r, white)
            dx = 1 if face == "side" else 0
            k = 2 if face != "wow" else 1.4
            s.ell(x + dx, 19.4, k, k + .3, dark)
            if face != "wow":
                s.px(int(x + dx), 18, white)
    elif face == "joy":
        for x in eyes:
            s.line([(x - 3, 20.5), (x, 17), (x + 3, 20.5)], dark, 1.6)
    elif face == "blink":
        for x in eyes:
            s.line([(x - 3, 19.5), (x + 3, 19.5)], dark, 1.5)
    elif face == "meh":
        for x in eyes:
            s.ell(x, 19.5, 3.4, 3, white)
            s.rect(x - 4, 16, 8, 3, SHELL)
            s.line([(x - 3, 19), (x + 3, 19)], dark, 1)
            s.ell(x + 1, 20.6, 1.4, 1.4, dark)
    elif face == "dizzy":
        for x in eyes:
            s.line([(x - 2.5, 16.5), (x + 2.5, 21.5)], dark, 1.4)
            s.line([(x + 2.5, 16.5), (x - 2.5, 21.5)], dark, 1.4)
    for x in (18.5, 37.5):
        s.ell(x, 24, 1.6, 1.2, PINK)
    if face in ("joy", "wow"):
        s.ell(28, 38, 2.6 if face == "joy" else 1.8, 2, "#7c1f3a")
    s.outline()
    return s


for f, a in (("calm", "down"), ("wow", "up"), ("joy", "up"), ("blink", "down"), ("meh", "down"), ("dizzy", "down"), ("side", "down")):
    ALL[f"bolota_{f}"] = bolota(f, a)


def ball(k):
    """Rolled up: plates across, and the two wedges of head and tail closing the ball."""
    s = Sprite(40, 40)
    s.ell(20, 20, 17, 17, SHELL, .4)
    t = math.radians(k * 45)
    c, n = math.cos(t), math.sin(t)
    u, v = (s.x - 20) * c + (s.y - 20) * n, -(s.x - 20) * n + (s.y - 20) * c
    disc = s.mask_ell(20, 20, 15.6, 15.6)
    for off in (-10, -5, 0, 5, 10):
        s.put(disc & (abs(u - off - v * v * .012 * (1 if off >= 0 else -1)) < .75), SHELL2)
        s.put(disc & (abs(u - off - 1.6 - v * v * .012 * (1 if off >= 0 else -1)) < .5) & (np.floor(v) % 4 == 0), SHELL3)
    s.put(disc & (v > 9 + abs(u) * .5), SKIN, .2)
    s.put(disc & (v > 13) & (abs(u) < 2), "#5a2a3c")
    s.outline()
    return s


for k in range(8):
    ALL[f"ball_{k}"] = ball(k)


# ------------------------------------------------------------------ what each step of rarity digs up

@sprite(40, 40)
def tier_10(s):
    s.ell(15, 25, 11, 9, "#a99a92", .4)
    s.ell(28, 28, 8, 7, "#8a7d80", .4)
    s.ell(23, 17, 7, 6, "#c4b6a6", .4)
    for x, y in ((11, 24), (18, 28), (27, 26), (22, 15), (30, 30)):
        s.px(x, y, "#6d6068", 2, 1)


@sprite(40, 40)
def tier_30(s):
    s.ell(20, 20, 15, 15, "#d08a3c", .45)
    s.ell(20, 20, 11.6, 11.6, "#b06a2c")
    s.ell(20, 20, 10.4, 10.4, "#e2a654", .25)
    s.poly([(20, 12), (22.4, 17.4), (28, 18), (23.8, 21.8), (25, 27.4), (20, 24.4), (15, 27.4), (16.2, 21.8), (12, 18), (17.6, 17.4)], "#9a5722")
    for k in range(12):
        s.px(int(20 + 13.3 * math.cos(k * .5236)), int(20 + 13.3 * math.sin(k * .5236)), "#8a4a1c")


@sprite(40, 40)
def tier_60(s):
    s.ell(20, 20, 16, 16, "#d8c39a", .4)
    pts = [(20 + (14.5 - t * .75) * math.cos(t * .42), 20 + (14.5 - t * .75) * math.sin(t * .42)) for t in range(0, 20)]
    s.line(pts, "#7d5f48", 1.8)
    for t in range(0, 16):
        r1, r2 = 15.4 - t * .75, 11.6 - t * .75
        a = t * .42 + .2
        if r2 > 2:
            s.line([(20 + r1 * math.cos(a), 20 + r1 * math.sin(a)), (20 + r2 * math.cos(a), 20 + r2 * math.sin(a))], "#a68661", 1)


def crystal(s, x, y, w, h, color, tilt=0, glow=150):
    d, l = mix(color, "#1a0a34", .45), mix(color, "#ffffff", .5)
    top, a = (x + tilt, y - h), h * .24
    s.poly([(x - w / 2, y), (x - w / 2 + tilt * .7, y - h + a), top, (x + w / 2 + tilt * .7, y - h + a), (x + w / 2, y)], color, 0, glow)
    s.poly([(x + w * .1, y), (x + w * .1 + tilt * .7, y - h + a), top, (x + w / 2 + tilt * .7, y - h + a), (x + w / 2, y)], d, 0, glow)
    s.poly([(x - w / 2, y), (x - w / 2 + tilt * .7, y - h + a), top, (x - w * .22 + tilt * .7, y - h + a), (x - w * .22, y)], l, 0, glow)


@sprite(40, 40)
def tier_85(s):
    crystal(s, 11, 36, 9, 20, "#46d6c4", -5)
    crystal(s, 30, 36, 10, 24, "#38b8d8", 5)
    crystal(s, 20, 37, 13, 34, "#6ff0d0", 0)


@sprite(48, 48)
def tier_100(s):
    g, d, l = "#2fbf6a", "#157a4c", "#9cf5b0"
    for x in (11, 37):
        s.ell(x, 34, 7, 9, g, .45, glow=170)
        s.ell(x, 35, 3.4, 5, d, glow=170)
    s.ell(24, 26, 12, 15, g, .45, glow=170)
    s.ell(24, 30, 7, 8.5, l, .3, glow=170)
    for x in (16, 32):
        s.ell(x, 11, 5, 5, g, .45, glow=170)
        s.ell(x, 11, 2.8, 2.8, "#ffe066", glow=255)
        s.ell(x, 11, 1.2, 1.8, INK)
    s.line([(16, 19), (20, 22), (28, 22), (32, 19)], d, 1.4, 170)
    s.ell(24, 30, 2.6, 2.6, "#ffe066", .4, glow=255)
    for x in (13, 35):
        s.ell(x, 44, 5.4, 2.4, g, .3, glow=170)


@sprite(40, 40)
def tier_15(s):
    s.poly([(6, 26), (9, 15), (17, 8), (27, 7), (34, 14), (35, 25), (29, 33), (15, 34)], "#e8b830", .4)
    s.poly([(9, 15), (17, 8), (20, 16), (13, 21)], "#fff0a0")
    s.poly([(20, 16), (27, 7), (34, 14), (27, 21)], "#ffd94f")
    s.poly([(13, 21), (20, 16), (27, 21), (22, 30)], "#c98a1c")
    s.poly([(27, 21), (35, 25), (29, 33), (22, 30)], "#96601a")
    s.line([(16, 23), (18, 25)], INK, 1)
    s.line([(18, 23), (16, 25)], INK, 1)
    s.line([(24, 23), (26, 25)], INK, 1)
    s.line([(26, 23), (24, 25)], INK, 1)
    s.line([(19, 29), (21, 28), (23, 29)], INK, 1)


# ------------------------------------------------------------------ on the way back home: things of the house, from lost to found

@sprite(40, 40)
def rev_0(s):
    s.poly([(9, 5), (22, 5), (22, 21), (33, 27), (33, 35), (17, 37), (9, 31)], "#fdf2dc", .3)
    s.rect(9, 7, 13, 3, "#e8503a")
    s.rect(9, 13, 13, 2, "#3f7fd0")
    s.ell(29, 31, 3, 3, INK)
    s.ell(14, 25, 2.4, 2.4, INK)


@sprite(40, 40)
def rev_1(s):
    s.rect(11, 3, 18, 34, "#5a5478", .4)
    s.ell(20, 8.5, 2.6, 2.6, "#ff5a5a")
    for k in range(3):
        for j in range(4):
            s.rect(14 + k * 5, 14 + j * 5, 3, 3, "#e2def0")
    s.rect(14, 34, 12, 1, "#3c3658")


@sprite(40, 40)
def rev_2(s):
    for x, c, d in ((12, "#3aa6c9", "#e8503a"), (28, "#3aa6c9", "#e8503a")):
        s.ell(x, 20, 8, 16, c, .4)
        s.ell(x, 19, 5.6, 13, "#dff3ee")
        s.line([(x, 11), (x - 5, 19), (x - 6, 24)], d, 2)
        s.line([(x, 11), (x + 5, 19), (x + 6, 24)], d, 2)


@sprite(40, 40)
def rev_3(s):
    s.ell(20, 22, 17, 11, "#d98a3c", .5)
    s.ell(20, 19, 13, 7, "#eeb060", .3)
    s.poly([(7, 19), (18, 13), (33, 15), (24, 21)], "#fbe3a8")
    s.line([(8, 20), (18, 14), (32, 15)], "#a85e24", 1.2)
    s.line([(12, 30), (28, 30)], "#b06a2c", 1)


@sprite(48, 48)
def rev_4(s):
    s.ell(23, 41, 19, 5, "#ffffff", .3)
    s.ell(37, 28, 7, 7, "#e8503a", .3)
    s.ell(37, 28, 3.4, 3.4, "#fff4dc")
    s.poly([(9, 19), (37, 19), (34, 38), (29, 41), (17, 41), (12, 38)], "#e8503a", .45)
    s.ell(23, 19, 14, 4.6, "#ff8a6a")
    s.ell(23, 19.6, 11.6, 3.2, "#4a2218")
    s.ell(20, 19, 4, 1.2, "#8a4a2c")
    s.poly([(23, 27), (27, 31), (23, 36), (19, 31)], "#ffcf3f")
    for x in (17, 25):
        s.line([(x, 13), (x + 2, 9), (x - 1, 6), (x + 1, 2)], "#fff4dc", 1.8)


# ------------------------------------------------------------------ buried things

@sprite(34, 22)
def flipflop(s):
    s.ell(17, 12, 15, 7, "#3aa6c9", .4)
    s.ell(17, 11, 12.5, 5, "#dff3ee")
    s.line([(28, 11), (19, 6), (13, 7)], "#e8503a", 1.8)
    s.line([(28, 11), (19, 16), (13, 15)], "#e8503a", 1.8)


@sprite(26, 26)
def key(s):
    s.ell(8, 8, 6, 6, "#f0b93c", .45)
    s.ell(8, 8, 2.4, 2.4, INK)
    s.line([(12, 12), (22, 22)], "#f0b93c", 3)
    s.line([(18, 18), (21, 15)], "#d08f22", 2)
    s.line([(22, 22), (24, 19)], "#d08f22", 2)


@sprite(40, 18)
def remote(s):
    s.rect(3, 4, 34, 11, "#4a4560", .4)
    s.ell(8, 9.5, 2.4, 2.4, "#ff5a5a")
    for k in range(6):
        for j in range(2):
            s.rect(14 + k * 3.6, 6 + j * 4, 2, 2, "#c9c4dd")


@sprite(30, 34)
def sock(s):
    s.poly([(6, 3), (17, 3), (17, 18), (26, 23), (26, 30), (12, 31), (6, 26)], "#fdf2dc", .3)
    s.rect(6, 5, 11, 3, "#e8503a")
    s.rect(6, 10, 11, 2, "#3f7fd0")
    s.poly([(20, 21), (26, 23), (26, 30), (19, 31)], "#e8503a", .2)


@sprite(40, 30)
def lid(s):
    s.rect(3, 6, 34, 18, "#7fd0e8", .45)
    s.rect(7, 10, 26, 10, "#a8e4f2")
    s.rect(9, 12, 10, 2, "#ffffff")


@sprite(30, 30)
def yoyo(s):
    s.ell(14, 16, 11, 11, "#e8503a", .45)
    s.ell(14, 16, 5, 5, "#ffd23f", .3)
    s.line([(24, 14), (27, 4)], "#fdf2dc", 1)


@sprite(56, 30)
def bone(s):
    c = "#efe2c0"
    s.line([(11, 18), (45, 12)], c, 6)
    for x, y in ((8, 14), (10, 22), (46, 8), (48, 16)):
        s.ell(x, y, 5, 5, c, .3)
    s.line([(14, 18), (42, 13)], "#fff8e2", 2)


@sprite(44, 50)
def urn(s):
    s.ell(22, 30, 17, 16, "#d08a56", .4)
    s.rect(14, 6, 16, 10, "#d08a56", .4)
    s.rect(11, 4, 22, 4, "#b56c40", .4)
    for k in range(6):
        x = 7 + k * 5.6
        s.line([(x, 30), (x + 2.8, 25), (x + 5.6, 30)], "#5c2430", 1.3)
    s.rect(6, 33, 32, 2, "#5c2430")
    s.rect(9, 37, 26, 1, "#fdf2dc")
    s.rect(15, 11, 14, 1, "#5c2430")


@sprite(40, 34)
def skull(s):
    c = "#efe2c0"
    s.ell(20, 14, 16, 12, c, .35)
    s.rect(11, 20, 18, 9, c, .3)
    s.ell(13, 15, 4, 4.4, INK)
    s.ell(27, 15, 4, 4.4, INK)
    s.poly([(20, 18), (18, 22), (22, 22)], INK)
    for x in (15, 19, 23):
        s.rect(x, 25, 1, 4, INK)


@sprite(230, 104)
def dino(s):
    c, d = "#f2e4bf", "#a98a62"
    spine = [(18, 58), (34, 50), (54, 42), (78, 38), (102, 38), (124, 44), (142, 42), (156, 30), (170, 22)]
    s.line([(4, 66), (18, 58)], c, 2)
    s.line(spine, c, 4)
    for i in range(1, 26):
        t = i / 26 * (len(spine) - 1)
        k = int(t)
        (x1, y1), (x2, y2) = spine[k], spine[min(k + 1, len(spine) - 1)]
        x, y = x1 + (x2 - x1) * (t - k), y1 + (y2 - y1) * (t - k)
        s.line([(x, y - 2), (x - 1, y - 6)], c, 1.6)
        s.px(int(x), int(y), d)
    for k in range(8):
        x = 82 + k * 7
        s.line([(x, 41), (x + 6, 52), (x + 3, 66 - abs(k - 3) * 2)], c, 2)
    for x, back in ((72, -1), (130, 1)):
        s.ell(x, 50, 8, 6, c, .3)
        s.line([(x, 52), (x + 8 * back, 70), (x - 2, 88)], c, 4)
        s.ell(x + 8 * back, 70, 3.6, 3.6, c, .3)
        s.line([(x - 6, 90), (x + 9, 90)], c, 3)
    s.poly([(164, 12), (186, 8), (206, 16), (220, 24), (216, 30), (188, 32), (168, 28)], c, .3)
    s.poly([(176, 34), (212, 33), (208, 39), (180, 41)], c, .3)
    s.ell(182, 17, 4, 4, INK)
    s.ell(209, 21, 1.6, 1.2, INK)
    for x in range(188, 214, 4):
        s.poly([(x, 31), (x + 3, 31), (x + 1.5, 35)], "#ffffff")


@sprite(26, 26)
def ammonite(s):
    s.ell(13, 13, 10, 10, "#c9a878", .4)
    s.line([(13 + (9 - t * .6) * math.cos(t * .5), 13 + (9 - t * .6) * math.sin(t * .5)) for t in range(15)], "#6d4a3a", 1.3)


@sprite(34, 20)
def fishbone(s):
    c = "#efe2c0"
    s.line([(8, 10), (26, 10)], c, 1.6)
    s.ell(27, 10, 5, 5, c, .3)
    s.px(28, 8, INK, 2, 2)
    s.poly([(8, 10), (2, 4), (2, 16)], c, .2)
    for x in (11, 15, 19):
        s.line([(x, 5), (x + 1, 15)], c, 1)


@sprite(28, 20, "#120a20")
def bat(s):
    c = "#5b4a86"
    s.poly([(14, 8), (8, 3), (1, 6), (3, 13), (7, 11), (10, 15), (14, 13)], c, .3)
    s.poly([(14, 8), (20, 3), (27, 6), (25, 13), (21, 11), (18, 15), (14, 13)], c, .3)
    s.ell(14, 11, 3.2, 4, "#7a66ac", .2)
    s.px(12, 9, "#ffe066", 1, 1, 255)
    s.px(15, 9, "#ffe066", 1, 1, 255)


@sprite(28, 20, "#120a20")
def bat_up(s):
    c = "#5b4a86"
    s.poly([(14, 10), (9, 9), (2, 1), (3, 10), (8, 13), (14, 14)], c, .3)
    s.poly([(14, 10), (19, 9), (26, 1), (25, 10), (20, 13), (14, 14)], c, .3)
    s.ell(14, 12, 3.2, 4, "#7a66ac", .2)
    s.px(12, 10, "#ffe066", 1, 1, 255)
    s.px(15, 10, "#ffe066", 1, 1, 255)


@sprite(12, 8)
def ant(s):
    for x, r in ((2.6, 2), (6, 1.4), (9, 1.8)):
        s.ell(x, 4, r, r, "#8a2f2a", .3)


@sprite(30, 30, "#160a2c")
def shroom(s):
    s.rect(12, 14, 6, 13, "#bfe8e0", .3, 90)
    s.put(s.mask_ell(15, 14, 13, 10) & (s.y < 15), "#38d0c0", .4, 210)
    for x, y in ((9, 9), (16, 6), (21, 11)):
        s.ell(x, y, 1.8, 1.4, "#e8fff4", glow=255)


@sprite(70, 60, "#160a2c")
def geode(s):
    crystal(s, 15, 54, 14, 30, "#a45be0", -8)
    crystal(s, 55, 54, 15, 34, "#8a4be0", 9)
    crystal(s, 26, 56, 14, 44, "#c77bf5", -3)
    crystal(s, 44, 56, 13, 40, "#e07bd8", 4)
    crystal(s, 35, 57, 12, 28, "#f0a8ff", 0)


@sprite(70, 60, "#160a2c")
def geode_blue(s):
    crystal(s, 15, 54, 14, 30, "#3a8be0", -8)
    crystal(s, 55, 54, 15, 34, "#2f9fd8", 9)
    crystal(s, 26, 56, 14, 44, "#56c8f0", -3)
    crystal(s, 44, 56, 13, 40, "#4ad8d0", 4)
    crystal(s, 35, 57, 12, 28, "#b0f4ff", 0)


@sprite(40, 46)
def daruma(s):
    s.ell(20, 24, 17, 19, "#d8303a", .45)
    s.ell(20, 19, 11.5, 9, "#ffe6c4", .15)
    s.ell(14, 19, 4, 4, "#ffffff")
    s.ell(26, 19, 4, 4, "#ffffff")
    s.ell(14, 19, 1.8, 1.8, INK)
    s.line([(9, 13), (13, 11), (17, 14)], INK, 1.8)
    s.line([(31, 13), (27, 11), (23, 14)], INK, 1.8)
    s.line([(16, 25), (20, 24), (24, 25)], INK, 1.4)
    s.line([(12, 34), (20, 38), (28, 34)], "#ffd23f", 1.8)


@sprite(44, 50)
def luckycat(s):
    s.ell(22, 35, 14, 13, "#fdf6ea", .3)
    s.poly([(10, 14), (11, 3), (19, 9)], "#fdf6ea", .3)
    s.poly([(34, 14), (33, 3), (25, 9)], "#fdf6ea", .3)
    s.ell(22, 17, 13.5, 11, "#fdf6ea", .3)
    s.ell(36, 16, 4, 7, "#fdf6ea", .3)
    s.line([(14, 16), (17, 14), (20, 16)], INK, 1.3)
    s.line([(24, 16), (27, 14), (30, 16)], INK, 1.3)
    s.px(21, 19, "#e8707a", 2, 2)
    s.rect(11, 26, 22, 3, "#d8303a")
    s.ell(22, 29, 3, 3, "#ffd23f", .3)
    s.ell(22, 39, 6, 7, "#ffd23f", .4)
    s.rect(21, 34, 2, 9, "#a8701c")


@sprite(26, 36, "#2a0c1c")
def paperlamp(s):
    s.rect(9, 2, 8, 3, INK)
    s.ell(13, 17, 11, 12, "#ff7a4a", .3, glow=230)
    for y in (11, 16, 21):
        s.rect(3, y, 20, 1, "#c84430", glow=200)
    s.rect(9, 28, 8, 3, INK)
    s.line([(13, 31), (13, 35)], "#ffd23f", 1.2)


# ------------------------------------------------------------------ the surface

@sprite(74, 26, None)
def cloud(s):
    for x, y, rx, ry in ((18, 17, 16, 8), (36, 12, 16, 11), (54, 17, 17, 8)):
        s.ell(x, y, rx, ry, "#ffffff")
    s.put(s.a & (s.y > 18), "#d8eef4")


@sprite(46, 16, None)
def cloud_small(s):
    s.ell(14, 10, 12, 5, "#ffffff").ell(27, 7, 11, 6, "#ffffff").ell(35, 11, 9, 4, "#ffffff")
    s.put(s.a & (s.y > 11), "#d8eef4")


@sprite(66, 66, None)
def sun(s):
    s.ell(33, 33, 31, 31, "#ffe9a6", glow=255)
    s.ell(33, 33, 26, 26, "#ffdc6a", glow=255)
    s.ell(33, 33, 21, 21, "#ffc83c", glow=255)


@sprite(132, 96)
def house(s):
    s.rect(14, 44, 100, 50, "#f6d9a8", .25)
    s.rect(14, 82, 100, 12, "#3f8fb8", .2)
    s.poly([(4, 46), (26, 20), (102, 20), (124, 46)], "#d2603c", .35)
    for y in (27, 34, 41):
        off = (46 - y) * .78
        for x in range(int(8 + 22 - off * 1.0), int(100 + off * .3), 8):
            s.px(max(6, x), y, "#a8432c", 5, 1)
    s.rect(26, 56, 18, 38, "#3f7f5a", .4)
    s.px(40, 74, "#ffd23f", 2, 2)
    for x in (54, 86):
        s.rect(x, 54, 20, 20, "#3f7f5a", .3)
        s.rect(x + 2, 56, 16, 16, "#bfe8f2")
        s.rect(x + 9, 56, 2, 16, "#3f7f5a")
        s.rect(x + 2, 63, 16, 1, "#3f7f5a")
    s.line([(112, 20), (112, 6)], "#8a8aa0", 1.4)
    s.line([(104, 8), (120, 8)], "#8a8aa0", 1.4)
    s.line([(107, 12), (117, 12)], "#8a8aa0", 1.2)


@sprite(120, 118)
def ipe(s):
    s.line([(58, 116), (60, 86), (54, 62)], "#7a4a34", 9)
    s.line([(60, 88), (78, 62)], "#7a4a34", 6)
    s.line([(57, 80), (38, 58)], "#7a4a34", 5)
    s.line([(56, 116), (57, 88)], "#a06a48", 2)
    r = seeded(5)
    blobs = [(36, 46, 22), (62, 30, 26), (86, 46, 22), (58, 54, 22), (24, 58, 14), (100, 60, 14)]
    for x, y, k in blobs:
        s.ell(x, y + 3, k, k * .8, "#d8901c")
    for x, y, k in blobs:
        s.ell(x, y, k - 1, k * .76, "#f7c22c")
    for x, y, k in blobs:
        s.ell(x - 3, y - 4, k * .6, k * .42, "#ffe066")
    for _ in range(110):
        x, y, k = r.choice(blobs)
        a, d = r.random() * 6.28, r.random() * k * .85
        s.px(int(x + d * math.cos(a)), int(y + d * .76 * math.sin(a)), r.choice(("#fff2a8", "#d8901c", "#f7c22c")), 2, 2)


@sprite(96, 52)
def clothes(s):
    s.rect(3, 6, 3, 45, "#8a5a3c", .3)
    s.rect(90, 6, 3, 45, "#8a5a3c", .3)
    s.line([(5, 9), (30, 13), (60, 13), (91, 9)], "#fdf2dc", 1)
    s.poly([(14, 13), (30, 13), (34, 19), (29, 21), (29, 34), (15, 34), (15, 21), (10, 19)], "#e8503a", .3)
    s.rect(40, 13, 18, 26, "#fdf6ea", .2)
    s.rect(40, 34, 18, 2, "#3f8fb8")
    s.poly([(66, 12), (82, 12), (83, 32), (76, 32), (74, 20), (72, 32), (65, 32)], "#3f6fb8", .3)


@sprite(52, 74)
def watertank(s):
    for x in (9, 40):
        s.rect(x, 34, 3, 39, "#8a5a3c", .3)
    s.line([(10, 70), (42, 42)], "#6d4430", 1.4)
    s.line([(42, 70), (10, 42)], "#6d4430", 1.4)
    s.rect(4, 32, 44, 4, "#a06a48", .3)
    s.poly([(8, 32), (6, 12), (46, 12), (44, 32)], "#2f7fd0", .4)
    s.ell(26, 11, 21, 5, "#4a9be8", .3)


@sprite(24, 24)
def hen(s):
    s.ell(11, 14, 9, 7, "#fdf6ea", .3)
    s.ell(18, 8, 4, 5, "#fdf6ea", .2)
    s.poly([(3, 12), (1, 4), (8, 9)], "#e8dcc8", .2)
    s.rect(16, 2, 4, 2, "#e8503a")
    s.poly([(21, 8), (24, 9), (21, 10)], "#f7b22c")
    s.px(19, 7, INK)
    s.rect(10, 20, 1, 3, "#f7b22c")
    s.rect(14, 20, 1, 3, "#f7b22c")


# ------------------------------------------------------------------ the other side of the world (drawn upright, turned later)

@sprite(150, 92, None)
def fuji(s):
    s.poly([(0, 92), (58, 12), (70, 8), (82, 12), (150, 92)], "#7d84c4")
    s.poly([(40, 37), (58, 12), (70, 8), (82, 12), (103, 37), (94, 32), (86, 42), (76, 32), (68, 44), (58, 33), (50, 41)], "#fdf6ff")


@sprite(94, 80)
def torii(s):
    c = "#e03c34"
    s.rect(18, 20, 7, 59, c, .4)
    s.rect(69, 20, 7, 59, c, .4)
    s.poly([(4, 6), (90, 6), (86, 14), (8, 14)], c, .4)
    s.rect(4, 4, 86, 3, INK)
    s.rect(12, 24, 70, 5, c, .4)
    s.rect(43, 14, 8, 10, "#ffd23f", .3)
    s.rect(16, 74, 11, 5, INK)
    s.rect(67, 74, 11, 5, INK)


@sprite(120, 110)
def sakura(s):
    s.line([(62, 108), (58, 80), (66, 58)], "#5c3a48", 9)
    s.line([(60, 82), (38, 58)], "#5c3a48", 5)
    s.line([(64, 66), (88, 52)], "#5c3a48", 5)
    blobs = [(36, 44, 22), (62, 28, 25), (88, 42, 22), (62, 52, 20), (22, 56, 13), (102, 56, 13)]
    r = seeded(8)
    for x, y, k in blobs:
        s.ell(x, y + 3, k, k * .8, "#d86a9c")
    for x, y, k in blobs:
        s.ell(x, y, k - 1, k * .76, "#f7a0c0")
    for x, y, k in blobs:
        s.ell(x - 3, y - 4, k * .6, k * .42, "#ffc8dc")
    for _ in range(110):
        x, y, k = r.choice(blobs)
        a, d = r.random() * 6.28, r.random() * k * .85
        s.px(int(x + d * math.cos(a)), int(y + d * .76 * math.sin(a)), r.choice(("#ffe6f0", "#d86a9c", "#f7a0c0")), 2, 2)


@sprite(116, 86)
def pagoda(s):
    s.rect(28, 54, 60, 30, "#fdf2dc", .25)
    s.rect(50, 60, 16, 24, "#8a4a3c", .3)
    s.poly([(8, 56), (30, 38), (86, 38), (108, 56), (100, 58), (16, 58)], "#3f5a8a", .4)
    s.rect(38, 24, 40, 15, "#fdf2dc", .25)
    s.rect(53, 28, 10, 8, "#ffd97a", glow=160)
    s.poly([(22, 26), (42, 8), (74, 8), (94, 26), (88, 28), (28, 28)], "#3f5a8a", .4)
    s.rect(54, 3, 8, 6, "#ffd23f", .4)


# ------------------------------------------------------------------ signs and icons of the menu chambers

@sprite(64, 58)
def m_daily(s):
    s.rect(8, 10, 48, 44, "#fdf6ea", .25)
    s.rect(8, 10, 48, 13, "#e8503a", .3)
    for x in (18, 32, 46):
        s.rect(x - 1, 5, 3, 9, "#8a8aa0", .3)


@sprite(48, 48)
def m_free(s):
    s.line([(8, 44), (33, 14)], "#a8683c", 5)
    s.line([(9, 42), (32, 14)], "#d2945c", 1.6)
    s.poly([(14, 10), (30, 5), (45, 20), (42, 34), (34, 20), (24, 13)], "#b8bccc", .45)


@sprite(48, 48)
def m_reverse(s):
    s.poly([(15, 42), (15, 20), (7, 20), (19, 6), (31, 20), (23, 20), (23, 42)], "#ffd23f", .4)
    s.poly([(29, 6), (37, 6), (37, 28), (44, 28), (33, 42), (22, 28), (29, 28)], "#3fb8d8", .4)


@sprite(48, 48)
def m_archive(s):
    for x, y, c in ((6, 22, "#d2945c"), (10, 14, "#e8b070"), (14, 6, "#fdf6ea")):
        s.rect(x, y, 28, 22, c, .3)
    s.rect(14, 6, 28, 6, "#3f8fb8", .2)
    for k in range(8):
        s.rect(17 + (k % 4) * 6, 15 + (k // 4) * 6, 3, 3, "#e8503a" if k in (2, 5) else "#c9b8a8")


@sprite(48, 48)
def m_finds(s):
    s.rect(5, 22, 38, 20, "#a8683c", .4)
    s.poly([(5, 22), (9, 12), (39, 12), (43, 22)], "#7a4a34", .3)
    for x, y, c in ((14, 17, "#ffd23f"), (22, 14, "#46d6c4"), (30, 17, "#e8503a"), (36, 18, "#c77bf5")):
        s.ell(x, y, 5, 5, c, .45)
    s.rect(5, 22, 38, 4, "#d2945c", .3)
    s.rect(20, 27, 8, 8, "#ffd23f", .4)


@sprite(48, 48)
def m_options(s):
    for k in range(8):
        a = k * math.pi / 4
        s.ell(24 + 15 * math.cos(a), 24 + 15 * math.sin(a), 5, 5, "#b8bccc", .4)
    s.ell(24, 24, 15, 15, "#b8bccc", .4)
    s.ell(24, 24, 6.5, 6.5, "#4a4560")


@sprite(48, 48)
def m_exit(s):
    s.rect(8, 6, 24, 38, "#7a4a34", .4)
    s.rect(12, 10, 16, 34, "#fff0a0", glow=200)
    s.poly([(12, 10), (23, 15), (23, 44), (12, 44)], "#d2945c", .3)
    s.px(20, 29, "#ffd23f", 2, 2)
    s.poly([(30, 22), (37, 22), (37, 17), (46, 25), (37, 33), (37, 28), (30, 28)], "#46d6c4", .4)


@sprite(48, 48)
def pack_futebol(s):
    s.ell(24, 24, 18, 18, "#fdf6ea", .35)
    s.poly([(24, 16), (31, 21), (28.5, 29), (19.5, 29), (17, 21)], "#33284a")
    for a in range(5):
        t = math.radians(-90 + a * 72)
        x, y = 24 + 17 * math.cos(t), 24 + 17 * math.sin(t)
        s.ell(x, y, 5.4, 5.4, "#33284a", cut=s.mask_ell(24, 24, 17.4, 17.4))
        s.line([(24 + 8 * math.cos(t), 24 + 8 * math.sin(t)), (x, y)], "#33284a", 1.2)


@sprite(48, 48)
def pack_anime(s):
    s.ell(24, 26, 17, 16, "#ffe0c4", .2)
    for pts in ([(5, 26), (8, 10), (14, 16)], [(12, 18), (17, 2), (24, 13)], [(20, 14), (30, 1), (33, 14)], [(30, 14), (43, 8), (42, 27)]):
        s.poly(pts, "#ff7a3c", .3)
    s.put(s.mask_ell(24, 24, 18, 15) & (s.y < 20), "#ff7a3c", .3)
    s.poly([(10, 19), (16, 19), (13, 26)], "#ff7a3c")
    s.poly([(20, 19), (28, 19), (24, 27)], "#ff7a3c")
    for x in (16, 32):
        s.ell(x, 29, 3.6, 4.6, "#ffffff")
        s.ell(x, 30, 2.6, 3.6, "#2f7fd0")
        s.ell(x, 30, 1.2, 2, INK)
        s.px(x - 2, 27, "#ffffff", 2, 2)
    s.line([(21, 38), (24, 39), (27, 38)], "#a83a4a", 1.3)


@sprite(48, 48)
def pack_jogos(s):
    s.rect(11, 5, 26, 40, "#5b66d6", .4)
    s.rect(14, 9, 20, 14, "#1c1838")
    for x, y in ((17, 13), (22, 13), (27, 13), (19, 17), (24, 17)):
        s.rect(x, y, 3, 2, "#7cf0a0", glow=180)
    s.rect(9, 26, 30, 7, "#e8503a", .4)
    s.line([(17, 28), (17, 24)], "#fdf6ea", 1.6)
    s.ell(17, 23, 2.4, 2.4, "#ffd23f", .3)
    s.ell(28, 29, 1.8, 1.8, "#ffd23f")
    s.ell(34, 29, 1.8, 1.8, "#7cf0a0")
    s.rect(18, 37, 12, 4, "#33284a")


@sprite(48, 48)
def pack_biblia(s):
    s.poly([(24, 14), (6, 9), (6, 37), (24, 42), (42, 37), (42, 9)], "#7a3c2c", .3)
    s.poly([(24, 12), (8, 7), (8, 34), (24, 39)], "#fdf6ea", .2)
    s.poly([(24, 12), (40, 7), (40, 34), (24, 39)], "#f2e6cc", .2)
    for k in range(4):
        s.line([(11, 14 + k * 5), (21, 17 + k * 5)], "#b8a080", 1)
        s.line([(27, 17 + k * 5), (37, 14 + k * 5)], "#b8a080", 1)
    s.rect(29, 9, 3, 18, "#d8303a")


@sprite(48, 48)
def m_endless(s):
    # a well seen from the edge, ring after ring, with a light very far down
    for k, c in enumerate(("#d2945c", "#a8683c", "#7a4a34", "#5a2f3c", "#3e1c30", "#25102c")):
        s.ell(24, 24 + k * 1.2, 21 - k * 3.2, 18 - k * 2.9, c, .3)
    s.ell(24, 30, 2.4, 2, "#fff0a0", glow=255)


@sprite(40, 30, "#160a2c")
def fuse(s):
    s.line([(3, 24), (10, 19), (17, 23), (24, 17)], "#8a5a3e", 5)
    s.line([(3, 23), (10, 18), (17, 22), (24, 16)], "#deb270", 2.4)
    s.poly([(29, 1), (31.5, 9), (39, 9), (33, 14), (36, 22), (29, 17.5), (22, 22), (25, 14), (19, 9), (26.5, 9)], "#ff8a3c", glow=255)
    s.ell(29, 12.5, 4, 4, "#ffd23f", glow=255)
    s.ell(29, 12.5, 2, 2, "#fff6c0", glow=255)


@sprite(26, 36, "#160a2c")
def lamp_on(s):
    s.line([(8, 9), (8, 4), (18, 4), (18, 9)], "#b8bccc", 1.6)
    s.rect(7, 8, 12, 4, "#8f94ad", .4)
    s.rect(6, 12, 14, 15, "#ffcf3f", .2, glow=255)
    s.ell(13, 20, 4, 5.4, "#ff9a2c", glow=255)
    s.ell(13, 21.4, 2.2, 3.4, "#fff6c0", glow=255)
    s.rect(5, 27, 16, 5, "#8f94ad", .4)
    s.rect(12, 12, 1, 15, "#8f94ad")


@sprite(26, 36, "#160a2c")
def lamp_off(s):
    s.line([(8, 9), (8, 4), (18, 4), (18, 9)], "#6a6480", 1.6)
    s.rect(7, 8, 12, 4, "#5a5470", .4)
    s.rect(6, 12, 14, 15, "#2c2340", .2)
    s.line([(9, 15), (12, 19), (10, 23)], "#5a5470", 1)
    s.rect(5, 27, 16, 5, "#5a5470", .4)
    s.rect(12, 12, 1, 15, "#5a5470")


@sprite(48, 48)
def pack_telas(s):
    # a clapperboard
    s.rect(5, 19, 38, 24, "#3a3458", .3)
    s.poly([(4, 12), (41, 4), (43, 11), (6, 19)], "#fdf6ea", .2)
    for k in range(4):
        x = 8 + k * 9.4
        s.poly([(x, 11.2 - k * 2), (x + 5, 10.1 - k * 2), (x + 7, 16.6 - k * 2), (x + 2, 17.7 - k * 2)], "#33284a")
    s.poly([(20, 25), (31, 31), (20, 37)], "#ffd23f", .4)


@sprite(48, 48)
def pack_musica(s):
    # an accordion with a note over it
    s.rect(5, 18, 9, 25, "#d8303a", .4)
    s.rect(34, 18, 9, 25, "#d8303a", .4)
    for k in range(5):
        s.rect(14 + k * 4, 20 + (k % 2), 4, 21, "#fdf6ea" if k % 2 else "#c9b8a8", .3)
    for k in range(4):
        s.rect(7, 22 + k * 5, 3, 3, "#fdf6ea")
        s.rect(38, 22 + k * 5, 3, 3, "#ffd23f")
    s.line([(21, 13), (21, 4), (31, 2), (31, 11)], "#46d6c4", 2.2)
    s.ell(19, 13, 3, 2.4, "#46d6c4")
    s.ell(29, 11, 3, 2.4, "#46d6c4")


@sprite(48, 48)
def pack_desenhos(s):
    # an old set with rabbit ears and a face on the screen
    s.line([(24, 13), (14, 2)], "#b8bccc", 1.8)
    s.line([(24, 13), (35, 3)], "#b8bccc", 1.8)
    s.rect(4, 12, 40, 28, "#c4603c", .4)
    s.rect(8, 16, 25, 20, "#8fe0f0", .2, glow=120)
    for x in (16, 25):
        s.ell(x, 23, 2.6, 3.6, "#ffffff")
        s.ell(x, 24, 1.2, 2, INK)
    s.line([(14, 30), (18, 33), (23, 33), (27, 30)], INK, 1.6)
    s.ell(38.5, 20, 2.4, 2.4, "#ffd23f", .3)
    s.ell(38.5, 28, 2.4, 2.4, "#fdf6ea", .3)
    s.rect(10, 40, 5, 4, "#7a4a34")
    s.rect(33, 40, 5, 4, "#7a4a34")


@sprite(48, 48)
def pack_historia(s):
    # a temple with columns
    s.poly([(4, 17), (24, 4), (44, 17)], "#f2e0b8", .35)
    s.rect(6, 17, 36, 4, "#d8b888", .3)
    for x in (9, 18, 27, 35):
        s.rect(x, 21, 5, 18, "#fdf0d4", .3)
        s.rect(x + 3, 21, 1, 18, "#c9a878")
    s.rect(4, 39, 40, 5, "#d8b888", .4)
    s.ell(24, 13, 3, 2.6, "#c98a1c")


@sprite(48, 48)
def pack_outro(s):
    s.rect(7, 16, 34, 26, "#a8683c", .4)
    s.rect(5, 10, 38, 8, "#c4824e", .4)
    s.rect(21, 10, 6, 32, "#ffd23f", .3)


# ------------------------------------------------------------------ what each pack buries along the way

@sprite(40, 48)
def futebol_trophy(s):
    g = "#f0b93c"
    s.ell(8, 14, 6, 7, g, .3).ell(8, 14, 3.4, 4.4, "#7a4a34")
    s.ell(32, 14, 6, 7, g, .3).ell(32, 14, 3.4, 4.4, "#7a4a34")
    s.poly([(8, 4), (32, 4), (29, 22), (23, 28), (17, 28), (11, 22)], g, .45)
    s.rect(17, 28, 6, 8, "#c98a1c", .3)
    s.rect(10, 36, 20, 8, "#5c3a48", .4)


@sprite(44, 26)
def futebol_boot(s):
    s.poly([(4, 4), (16, 3), (22, 10), (36, 13), (41, 19), (4, 20)], "#33284a", .4)
    s.rect(4, 19, 37, 2, "#fdf6ea")
    for x in (7, 14, 26, 34):
        s.rect(x, 21, 3, 3, "#e8503a")
    s.line([(16, 5), (22, 4)], "#fdf6ea", 1)
    s.line([(19, 8), (25, 7)], "#fdf6ea", 1)


@sprite(26, 26)
def futebol_whistle(s):
    s.ell(10, 15, 8, 8, "#ffd23f", .45)
    s.rect(10, 7, 14, 6, "#ffd23f", .4)
    s.ell(10, 15, 3, 3, "#7a4a34")


@sprite(24, 50)
def anime_sword(s):
    s.poly([(10, 2), (15, 6), (15, 34), (10, 34)], "#dfe6f4", .4)
    s.rect(5, 34, 15, 3, "#ffd23f", .3)
    s.rect(9, 37, 6, 11, "#a83a4a", .3)
    for y in (39, 42, 45):
        s.line([(9, y), (15, y + 1)], "#fdf6ea", 1)


@sprite(32, 32)
def anime_star(s):
    s.poly([(16, 1), (19, 12), (31, 16), (19, 20), (16, 31), (13, 20), (1, 16), (13, 12)], "#aab4cc", .45)
    s.ell(16, 16, 3, 3, INK)


@sprite(36, 26)
def anime_mask(s):
    s.poly([(4, 4), (11, 8), (25, 8), (32, 4), (31, 16), (18, 24), (5, 16)], "#fdf6ea", .3)
    s.line([(9, 13), (14, 15)], "#d8303a", 1.8)
    s.line([(27, 13), (22, 15)], "#d8303a", 1.8)
    s.px(17, 19, INK, 2, 2)


@sprite(40, 30)
def jogos_cart(s):
    s.rect(3, 4, 34, 23, "#8a8aa0", .4)
    s.rect(8, 7, 24, 13, "#e8503a", .2)
    s.rect(11, 10, 12, 3, "#ffd23f")
    s.rect(11, 15, 17, 2, "#fdf6ea")
    for x in range(8, 32, 4):
        s.rect(x, 23, 2, 4, "#ffd23f")


@sprite(46, 30)
def jogos_pad(s):
    s.ell(12, 16, 10, 11, "#4a4560", .4)
    s.ell(34, 16, 10, 11, "#4a4560", .4)
    s.rect(11, 6, 24, 14, "#4a4560", .3)
    s.rect(7, 13, 9, 3, "#fdf6ea")
    s.rect(10, 10, 3, 9, "#fdf6ea")
    for x, y, c in ((34, 10, "#7cf0a0"), (30, 14, "#ffd23f"), (38, 14, "#e8503a"), (34, 18, "#3fb8d8")):
        s.ell(x, y, 1.9, 1.9, c)


@sprite(26, 26)
def jogos_token(s):
    s.ell(13, 13, 11, 11, "#ffd23f", .45)
    s.rect(11, 7, 4, 12, "#c98a1c")


@sprite(40, 50)
def biblia_jar(s):
    s.ell(20, 28, 13, 16, "#d8a070", .4)
    s.rect(15, 5, 10, 10, "#d8a070", .4)
    s.rect(12, 3, 16, 4, "#b87a4c", .4)
    s.line([(12, 7), (6, 16), (9, 24)], "#b87a4c", 2.4)
    s.line([(28, 7), (34, 16), (31, 24)], "#b87a4c", 2.4)
    s.rect(8, 26, 24, 2, "#8a4a34")


@sprite(44, 30)
def biblia_scroll(s):
    s.rect(6, 6, 32, 18, "#f2e0b8", .25)
    s.rect(3, 3, 5, 24, "#a8683c", .4)
    s.rect(36, 3, 5, 24, "#a8683c", .4)
    for y in (10, 14, 18):
        s.rect(12, y, 20, 1, "#8a6a4c")


@sprite(44, 28)
def biblia_lamp(s):
    s.ell(18, 18, 14, 7, "#c98a5a", .4)
    s.poly([(28, 14), (39, 12), (38, 17), (29, 20)], "#c98a5a", .3)
    s.ell(5, 16, 4, 5, "#c98a5a", .3).ell(5, 16, 2, 3, INK)
    s.ell(39, 7, 2.8, 5, "#ff9a2c", glow=255)
    s.ell(39, 8.5, 1.4, 2.8, "#fff6c0", glow=255)


@sprite(44, 36)
def telas_camera(s):
    s.ell(14, 8, 6.4, 6.4, "#5a5470", .4).ell(28, 8, 6.4, 6.4, "#5a5470", .4)
    s.ell(14, 8, 2, 2, "#fdf6ea").ell(28, 8, 2, 2, "#fdf6ea")
    s.rect(6, 14, 27, 17, "#74708f", .4)
    s.poly([(33, 19), (41, 14), (41, 31), (33, 26)], "#3a3458", .3)
    s.ell(12, 20, 2, 2, "#e8503a")


@sprite(30, 40)
def telas_popcorn(s):
    for x, y in ((8, 10), (15, 7), (22, 10), (11, 13), (19, 13)):
        s.ell(x, y, 4.6, 4.2, "#fff0c0", .35)
    s.poly([(4, 15), (26, 15), (23, 37), (7, 37)], "#fdf6ea", .2)
    for x in (6, 13, 20):
        s.poly([(x, 15), (x + 4, 15), (x + 3.4, 37), (x + 1, 37)], "#d8303a")


@sprite(44, 24)
def telas_ticket(s):
    s.rect(3, 4, 38, 16, "#e8b04a", .3)
    s.ell(3, 12, 3, 3, INK).ell(41, 12, 3, 3, INK)
    s.rect(30, 5, 1, 14, "#a8701c")
    s.poly([(16, 6), (18, 10), (22, 10.4), (19, 13), (20, 17), (16, 15), (12, 17), (13, 13), (10, 10.4), (14, 10)], "#a8503a")


@sprite(40, 40)
def musica_record(s):
    s.ell(20, 20, 17, 17, "#2c2340", .3)
    for r in (14, 11, 8.4):
        s.put(s.mask_ell(20, 20, r, r) & ~s.mask_ell(20, 20, r - .9, r - .9), "#5a4a70")
    s.ell(20, 20, 6, 6, "#e8503a", .3)
    s.ell(20, 20, 1.4, 1.4, "#fdf6ea")


@sprite(26, 48)
def musica_guitar(s):
    s.rect(11, 3, 4, 24, "#a8683c", .3)
    s.rect(9, 1, 8, 6, "#7a4a34", .3)
    s.ell(13, 27, 7, 6, "#e8a04a", .4)
    s.ell(13, 37, 10, 8.6, "#e8a04a", .4)
    s.ell(13, 32, 3, 3, INK)
    s.rect(9, 39, 8, 2, "#7a4a34")


@sprite(24, 44)
def musica_mic(s):
    s.ell(12, 9, 7, 7.4, "#b8bccc", .45)
    for y in (6, 9, 12):
        s.rect(5, y, 14, 1, "#74708f")
    s.poly([(7, 16), (17, 16), (14.6, 41), (9.4, 41)], "#3a3458", .4)
    s.rect(6, 15, 12, 3, "#ffd23f", .3)


@sprite(40, 30)
def desenhos_vhs(s):
    s.rect(3, 4, 34, 22, "#3a3458", .4)
    s.rect(7, 7, 26, 8, "#fdf6ea", .2)
    s.rect(9, 9, 16, 1, "#e8503a").rect(9, 12, 20, 1, "#3f8fb8")
    s.ell(13, 20, 3, 3, "#fdf6ea").ell(27, 20, 3, 3, "#fdf6ea")


@sprite(34, 44)
def desenhos_bear(s):
    for x in (8, 26):
        s.ell(x, 7, 5, 5, "#b87a4c", .3).ell(x, 7, 2.4, 2.4, "#f0c090")
    s.ell(17, 30, 11, 12, "#b87a4c", .4)
    s.ell(17, 14, 11, 10, "#b87a4c", .4)
    s.ell(17, 31, 6, 7, "#f0c090", .2)
    s.ell(17, 17, 5, 4, "#f0c090", .2)
    s.ell(17, 15.4, 1.8, 1.4, INK)
    s.ell(12, 12, 1.4, 1.8, INK).ell(22, 12, 1.4, 1.8, INK)
    for x in (6, 28):
        s.ell(x, 28, 3.6, 5, "#b87a4c", .3)
    for x in (10, 24):
        s.ell(x, 40, 4.6, 3.4, "#b87a4c", .3)


@sprite(30, 40)
def desenhos_robot(s):
    s.line([(15, 6), (15, 2)], "#b8bccc", 1.4)
    s.ell(15, 2.4, 2, 2, "#e8503a")
    s.rect(7, 6, 16, 11, "#8fc8d8", .4)
    s.rect(10, 9, 3, 4, "#ffd23f", glow=200).rect(17, 9, 3, 4, "#ffd23f", glow=200)
    s.rect(5, 18, 20, 14, "#5b8fb8", .4)
    s.rect(9, 21, 12, 6, "#fdf6ea")
    for x, c in ((11, "#e8503a"), (15, "#ffd23f"), (19, "#7cf0a0")):
        s.ell(x, 24, 1.3, 1.3, c)
    s.rect(1, 19, 4, 10, "#8fc8d8", .3).rect(25, 19, 4, 10, "#8fc8d8", .3)
    s.rect(8, 32, 5, 6, "#8fc8d8", .3).rect(17, 32, 5, 6, "#8fc8d8", .3)


@sprite(34, 40)
def historia_helmet(s):
    s.poly([(8, 8), (17, 1), (30, 5), (33, 20), (28, 14), (17, 9)], "#d8303a", .3)
    s.poly([(6, 16), (12, 8), (23, 8), (28, 16), (28, 36), (20, 38), (20, 24), (14, 24), (14, 38), (7, 36)], "#e0a83c", .45)
    s.rect(9, 18, 6, 3, INK).rect(19, 18, 7, 3, INK)


@sprite(40, 32)
def historia_crown(s):
    s.poly([(4, 8), (12, 17), (20, 3), (28, 17), (36, 8), (33, 27), (7, 27)], "#ffd23f", .4)
    s.rect(6, 24, 28, 5, "#e0a02c", .3)
    for x, c in ((12, "#e8503a"), (20, "#3fb8d8"), (28, "#7cf0a0")):
        s.ell(x, 26.4, 1.8, 1.8, c)
    for x, y in ((4, 7), (20, 3), (36, 7)):
        s.ell(x, y, 2.2, 2.2, "#fdf6ea", .3)


@sprite(30, 44)
def historia_column(s):
    s.rect(4, 3, 22, 5, "#f2e0b8", .3)
    s.poly([(8, 8), (22, 8), (22, 24), (17, 28), (13, 25), (8, 29)], "#fdf0d4", .3)
    s.poly([(8, 32), (13, 28), (17, 31), (22, 27), (22, 38), (8, 38)], "#e4cfa4", .3)
    for x in (12, 17):
        s.rect(x, 8, 1, 16, "#c9a878").rect(x, 32, 1, 6, "#c9a878")
    s.rect(4, 38, 22, 5, "#f2e0b8", .3)


# ------------------------------------------------------------------ small effects

@sprite(12, 12, None)
def sparkle(s):
    s.rect(5, 0, 2, 12, "#fff6c0", glow=255).rect(0, 5, 12, 2, "#fff6c0", glow=255).rect(4, 4, 4, 4, "#ffffff", glow=255)


@sprite(14, 14, None)
def ember(s):
    s.ell(7, 7, 6, 6, "#ff7a2c", glow=255).ell(7, 7, 4, 4, "#ffd23f", glow=255).ell(7, 7, 2, 2, "#ffffff", glow=255)


@sprite(20, 24, None)
def fly(s):
    s.ell(10, 13, 3, 4, "#3a3050").ell(5, 9, 4, 2.4, "#c9d8e8", turn=30).ell(15, 9, 4, 2.4, "#c9d8e8", turn=-30)


@sprite(48, 48)
def pack_comida(s):
    # a pot on the stove, steaming
    s.line([(16, 12), (13, 8), (17, 3)], "#fdf6ea", 2.2)
    s.line([(28, 13), (25, 8), (30, 2)], "#fdf6ea", 2.2)
    s.rect(2, 22, 7, 5, "#3a3458", .3)
    s.rect(39, 22, 7, 5, "#3a3458", .3)
    s.rect(8, 19, 32, 22, "#e8603a", .4)
    s.rect(6, 15, 36, 6, "#ffb23f", .35)
    s.ell(24, 14, 4, 2.6, "#3a3458", .3)
    s.rect(12, 26, 24, 3, "#fdf6ea")
    for x in (12, 21, 30):
        s.rect(x, 42, 6, 3, "#ffd23f", glow=200)


@sprite(48, 48)
def pack_natureza(s):
    # a tree with a bird on it
    s.rect(20, 29, 8, 16, "#8a5a3a", .35)
    s.line([(24, 34), (33, 28)], "#8a5a3a", 2.4)
    for x, y, r, c in ((13, 24, 9, "#2f9a6a"), (33, 22, 10, "#3fbf86"), (22, 14, 11, "#5fd07a"), (26, 26, 9, "#3fbf86")):
        s.ell(x, y, r, r * .88, c, .35)
    s.ell(38, 30, 4.4, 3.8, "#ff5a5a", .3)
    s.poly([(41.6, 29), (46, 30.4), (41.6, 32)], "#ffd23f")
    s.ell(39.4, 29, 1, 1, INK)
    s.rect(10, 44, 28, 3, "#2f9a6a", .3)


@sprite(48, 48)
def pack_esportes(s):
    # a cup with two handles
    for x in (10, 38):
        s.ell(x, 15, 8, 8, "#e0a02c", .35).ell(x, 15, 4, 4, INK)
    s.poly([(10, 6), (38, 6), (34, 24), (27, 30), (21, 30), (14, 24)], "#ffd23f", .45)
    s.rect(21, 29, 6, 9, "#e0a02c", .3)
    s.rect(14, 37, 20, 8, "#8a5a3a", .35)
    s.rect(19, 39, 10, 3, "#fdf6ea")
    s.poly([(24, 10), (26, 15), (31, 15.4), (27, 18.6), (28.4, 24), (24, 21), (19.6, 24), (21, 18.6), (17, 15.4), (22, 15)], "#fdf6ea", glow=190)


@sprite(48, 48)
def pack_internet(s):
    # a screen with a signal over the desk
    s.rect(4, 8, 40, 28, "#5a5470", .4)
    s.rect(8, 12, 32, 20, "#163a6a", .2, glow=60)
    s.line([(14, 20), (19, 16.6), (24, 15.6), (29, 16.6), (34, 20)], "#4aa8ff", 2.2, glow=230)
    s.line([(18, 24), (21, 22), (24, 21.4), (27, 22), (30, 24)], "#8fd0ff", 2.2, glow=230)
    s.ell(24, 27.6, 2.2, 2.2, "#fdf6ea", glow=255)
    s.rect(21, 36, 6, 5, "#74708f", .3)
    s.rect(12, 40, 24, 4, "#b8bccc", .35)


@sprite(48, 48)
def pack_mundo(s):
    # a globe on its stand
    s.line([(37, 7), (44, 20), (39, 33), (27, 38)], "#e0a02c", 2.6)
    s.ell(22, 21, 17, 17, "#3f9ad8", .4)
    s.poly([(10, 11), (19, 6), (24, 10), (20, 15), (23, 19), (17, 22), (11, 18)], "#5fd07a", .3)
    s.poly([(24, 23), (32, 21), (36, 25), (31, 30), (28, 35), (25, 30)], "#5fd07a", .3)
    s.ell(33, 11, 3, 2.4, "#5fd07a", .3)
    s.rect(22, 38, 6, 5, "#e0a02c", .3)
    s.rect(12, 42, 26, 4, "#8a5a3a", .35)


@sprite(30, 40)
def comida_coxinha(s):
    s.poly([(15, 2), (20, 12), (26, 22), (27, 30), (22, 36), (8, 36), (3, 30), (4, 22), (10, 12)], "#d8902c", .45)
    s.ell(15, 29, 11.5, 8, "#d8902c", .3)
    for x, y in ((12, 14), (18, 19), (9, 24), (21, 27), (14, 32), (7, 30)):
        s.rect(x, y, 2, 2, "#f2c060")


@sprite(40, 34)
def comida_bolo(s):
    s.poly([(4, 13), (30, 5), (36, 13)], "#ff8fb0", .3)
    s.rect(4, 13, 32, 17, "#f2d088", .3)
    s.rect(4, 19, 32, 3, "#ff8fb0").rect(4, 25, 32, 2, "#a8603a")
    s.ell(22, 6, 3.4, 3.4, "#e8303a", .35)
    s.line([(22, 3), (25, 1)], "#3f9a5a", 1.2)


@sprite(28, 44)
def comida_copo(s):
    s.line([(19, 16), (24, 2)], "#e8503a", 2.4)
    s.poly([(4, 14), (24, 14), (21, 41), (7, 41)], "#cfeef8", .35)
    s.poly([(5.4, 20), (22.6, 20), (20.4, 39), (7.6, 39)], "#ff9a2c", .3)
    s.ell(8, 14, 5, 5, "#ffd23f", .3).ell(8, 14, 2, 2, "#fff0a0")
    for x, y in ((11, 24), (16, 29), (13, 34)):
        s.rect(x, y, 2, 2, "#ffd880")


@sprite(36, 40)
def natureza_folha(s):
    s.poly([(30, 3), (33, 18), (26, 30), (13, 34), (7, 28), (8, 17), (17, 7)], "#5fd07a", .4)
    s.line([(5, 37), (12, 29), (20, 20), (28, 8)], "#2f8a5a", 1.8)
    for a, b in (((13, 28), (21, 29)), ((17, 23), (10, 19)), ((21, 18), (29, 19)), ((24, 14), (19, 10))):
        s.line([a, b], "#2f8a5a", 1.1)


@sprite(40, 30)
def natureza_pegada(s):
    s.ell(20, 21, 10, 7.6, "#c98a5a", .35)
    for x, y in ((6, 13), (14, 6), (26, 6), (34, 13)):
        s.ell(x, y, 4, 4.8, "#c98a5a", .35)


@sprite(36, 38)
def natureza_cogumelo(s):
    s.rect(13, 19, 11, 16, "#fdf0d4", .35)
    s.poly([(2, 21), (5, 11), (12, 4), (24, 4), (31, 11), (34, 21)], "#e8403a", .45)
    for x, y, r in ((11, 11, 3), (21, 8, 2.6), (27, 16, 2.8), (16, 17, 2)):
        s.ell(x, y, r, r, "#fdf6ea")
    s.ell(16, 26, 1.2, 1.6, INK).ell(21, 26, 1.2, 1.6, INK)


@sprite(34, 34)
def esportes_bola(s):
    s.ell(17, 17, 15, 15, "#fdf6ea", .4)
    s.line([(3, 13), (12, 15), (20, 11), (24, 3)], "#3f7ad8", 2.4)
    s.line([(6, 27), (13, 22), (23, 21), (31, 24)], "#ffb23f", 2.4)
    s.line([(16, 32), (21, 27), (28, 13)], "#3f7ad8", 2.4)


@sprite(30, 46)
def esportes_raquete(s):
    s.ell(15, 15, 13, 14, "#e8503a", .4)
    s.ell(15, 15, 9.4, 10.4, "#3a3050")
    for x in (9, 13, 17, 21):
        s.rect(x, 7, 1, 17, "#b8bccc")
    for y in (10, 14, 18, 22):
        s.rect(7, y, 17, 1, "#b8bccc")
    s.rect(13, 28, 4, 11, "#e8503a", .3)
    s.rect(12, 37, 6, 8, "#5a5470", .35)


@sprite(30, 42)
def esportes_medalha(s):
    s.poly([(3, 2), (11, 2), (18, 19), (11, 21)], "#d8303a", .3)
    s.poly([(27, 2), (19, 2), (12, 19), (19, 21)], "#3f7ad8", .3)
    s.ell(15, 29, 11, 11, "#ffd23f", .45)
    s.ell(15, 29, 6.4, 6.4, "#e0a02c", .3)
    s.rect(14, 25, 3, 9, "#fdf6ea").rect(12, 27, 2, 2, "#fdf6ea")


@sprite(26, 44)
def internet_celular(s):
    s.rect(3, 2, 20, 40, "#3a3458", .45)
    s.rect(5, 7, 16, 28, "#8fd0ff", .2, glow=110)
    for y, c in ((10, "#e8503a"), (17, "#5fd07a"), (24, "#ffd23f")):
        s.rect(7, y, 5, 5, c, .3).rect(14, y, 5, 5, "#fdf6ea", .3)
    s.rect(10, 4, 6, 1, "#b8bccc")
    s.ell(13, 38.6, 2.2, 2.2, "#b8bccc")


@sprite(28, 38)
def internet_mouse(s):
    s.line([(14, 8), (14, 4), (20, 2), (24, 4)], "#b8bccc", 1.6)
    s.ell(14, 22, 11, 14.6, "#fdf6ea", .45)
    s.rect(13.4, 8, 1.4, 12, "#74708f")
    s.rect(3, 20, 22, 1.4, "#74708f")
    s.rect(12, 11, 4, 6, "#4aa8ff", .3, glow=160)


@sprite(36, 36)
def internet_disquete(s):
    s.poly([(3, 3), (28, 3), (33, 8), (33, 33), (3, 33)], "#4a6ad8", .4)
    s.rect(9, 3, 17, 11, "#b8bccc", .3)
    s.rect(19, 5, 4, 7, "#3a3458")
    s.rect(7, 19, 22, 14, "#fdf6ea", .2)
    s.rect(10, 22, 16, 1.4, "#e8503a").rect(10, 26, 12, 1.4, "#74708f")


@sprite(36, 36)
def mundo_bussola(s):
    s.ell(18, 3.6, 4, 3.4, "#e0a02c", .3).ell(18, 3.6, 1.6, 1.4, INK)
    s.ell(18, 20, 15, 15, "#e0a02c", .4)
    s.ell(18, 20, 11.6, 11.6, "#fdf6ea", .2)
    s.poly([(18, 9.6), (21.6, 20), (14.4, 20)], "#e8403a", .3)
    s.poly([(18, 30.4), (21.6, 20), (14.4, 20)], "#5a5470", .3)
    s.ell(18, 20, 2, 2, INK)


@sprite(44, 36)
def mundo_aviao(s):
    s.poly([(18, 15), (27, 2), (32, 3), (27, 16)], "#b8bccc", .35)
    s.poly([(17, 20), (28, 34), (33, 32), (27, 19)], "#b8bccc", .35)
    s.poly([(3, 9), (8, 8), (13, 16), (6, 17)], "#e8503a", .3)
    s.ell(23, 18, 19, 5, "#fdf6ea", .45)
    for x in (19, 24, 29):
        s.rect(x, 16, 3, 3, "#4aa8ff")
    s.rect(36, 16, 4, 2.4, "#3a3458")


@sprite(36, 36)
def mundo_mala(s):
    s.rect(12, 3, 12, 8, "#5a3a2a", .35).rect(15, 6, 6, 5, INK)
    s.rect(3, 10, 30, 23, "#c4603c", .45)
    for x in (9, 25):
        s.rect(x, 10, 3, 23, "#8a3a2a")
    s.rect(13, 16, 9, 6, "#8fe0f0", .3)
    s.ell(19, 27, 4, 3.4, "#ffd23f", .3)
    s.rect(6, 33, 5, 2, "#3a3458").rect(25, 33, 5, 2, "#3a3458")
