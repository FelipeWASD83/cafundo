"""A tiny pixel art kit: hard edged shapes, automatic light from the upper left and a dark outline."""
import math
import random

import numpy as np
from PIL import Image


def rgb(h):
    if not isinstance(h, str):
        return h
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def mix(a, b, t):
    a, b = (rgb(c) if isinstance(c, str) else c for c in (a, b))
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


class Sprite:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.c = np.zeros((h, w, 3), np.uint8)
        self.a = np.zeros((h, w), bool)
        self.g = np.zeros((h, w), np.uint8)
        self.y, self.x = np.mgrid[0:h, 0:w] + 0.5

    def put(self, mask, color, lit=0.0, glow=0):
        """Paints a mask; `lit` is the strength of its own light and shadow borders."""
        color = rgb(color) if isinstance(color, str) else color
        self.c[mask] = color
        self.a |= mask
        self.g[mask] = glow
        if lit:
            up = np.zeros_like(mask)
            up[1:, 1:] = mask[:-1, :-1]
            down = np.zeros_like(mask)
            down[:-1, :-1] = mask[1:, 1:]
            self.c[mask & ~up] = mix(color, "#fff4d8", lit)
            self.c[mask & ~down & up] = mix(color, "#1a0a24", lit * 1.1)
        return self

    def double(self):
        """Twice the size with the same pixel: corners are rounded where two sides agree (Scale2x)."""
        whole = np.dstack([self.c, self.a.astype(np.uint8), self.g]) * self.a[..., None]
        p = np.pad(whole, ((1, 1), (1, 1), (0, 0)))
        mid, up, left, right, down = p[1:-1, 1:-1], p[:-2, 1:-1], p[1:-1, :-2], p[1:-1, 2:], p[2:, 1:-1]
        same = lambda a, b: (a == b).all(-1)
        free = ~same(up, down) & ~same(left, right)
        out = Sprite(self.w * 2, self.h * 2)
        for y, x, a, b in ((0, 0, left, up), (0, 1, right, up), (1, 0, left, down), (1, 1, right, down)):
            cell = np.where((free & same(a, b))[..., None], a, mid)
            out.c[y::2, x::2], out.a[y::2, x::2], out.g[y::2, x::2] = cell[..., :3], cell[..., 3] > 0, cell[..., 4]
        return out

    def ell(self, cx, cy, rx, ry, color, lit=0.0, turn=0.0, glow=0, cut=None):
        a = math.radians(turn)
        dx, dy = self.x - cx, self.y - cy
        u, v = dx * math.cos(a) + dy * math.sin(a), -dx * math.sin(a) + dy * math.cos(a)
        m = (u / rx) ** 2 + (v / ry) ** 2 <= 1
        if cut is not None:
            m &= cut
        return self.put(m, color, lit, glow)

    def mask_ell(self, cx, cy, rx, ry):
        return ((self.x - cx) / rx) ** 2 + ((self.y - cy) / ry) ** 2 <= 1

    def poly(self, pts, color, lit=0.0, glow=0):
        inside = np.zeros((self.h, self.w), bool)
        n = len(pts)
        for i in range(n):
            (x1, y1), (x2, y2) = pts[i], pts[(i + 1) % n]
            if y1 == y2:
                continue
            hit = (self.y > min(y1, y2)) & (self.y <= max(y1, y2)) & (self.x < (x2 - x1) * (self.y - y1) / (y2 - y1) + x1)
            inside ^= hit
        return self.put(inside, color, lit, glow)

    def rect(self, x, y, w, h, color, lit=0.0, glow=0):
        return self.put((self.x > x) & (self.x < x + w) & (self.y > y) & (self.y < y + h), color, lit, glow)

    def line(self, pts, color, wide=1.0, glow=0):
        m = np.zeros((self.h, self.w), bool)
        for (x1, y1), (x2, y2) in zip(pts, pts[1:]):
            dx, dy = x2 - x1, y2 - y1
            t = np.clip(((self.x - x1) * dx + (self.y - y1) * dy) / max(1e-6, dx * dx + dy * dy), 0, 1)
            m |= (self.x - x1 - t * dx) ** 2 + (self.y - y1 - t * dy) ** 2 <= (wide / 2 + 0.12) ** 2
        return self.put(m, color, 0, glow)

    def px(self, x, y, color, w=1, h=1, glow=0):
        self.c[y:y + h, x:x + w] = rgb(color) if isinstance(color, str) else color
        self.a[y:y + h, x:x + w] = True
        self.g[y:y + h, x:x + w] = glow
        return self

    def outline(self, color="#241033"):
        a = np.pad(self.a, 1)
        near = (a[:-2, 1:-1] | a[2:, 1:-1] | a[1:-1, :-2] | a[1:-1, 2:]) & ~self.a
        self.c[near] = rgb(color)
        self.a |= near
        return self

    def image(self):
        return Image.fromarray(np.dstack([self.c, self.a.astype(np.uint8) * 255]), "RGBA")

    def flip(self, across=False, down=False):
        s = Sprite(self.w, self.h)
        cut = (slice(None, None, -1) if down else slice(None), slice(None, None, -1) if across else slice(None))
        s.c, s.a, s.g = self.c[cut].copy(), self.a[cut].copy(), self.g[cut].copy()
        return s


def noise(w, h, size, seed):
    """Smooth value noise that repeats sideways, 0 to 1."""
    rnd = np.random.default_rng(seed)
    gw, gh = max(1, w // size), h // size + 3
    grid = rnd.random((gh, gw))
    ys, xs = np.mgrid[0:h, 0:w]
    fx, fy = xs * gw / w, ys / size
    x0, y0 = np.floor(fx).astype(int), np.floor(fy).astype(int)
    tx, ty = fx - x0, fy - y0
    tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
    g = lambda y, x: grid[y, x % gw]
    return (g(y0, x0) * (1 - tx) + g(y0, x0 + 1) * tx) * (1 - ty) + (g(y0 + 1, x0) * (1 - tx) + g(y0 + 1, x0 + 1) * tx) * ty


BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 + 1 / 32


def dither(value, steps):
    """Turns a smooth field into whole steps, mixing neighbours with an ordered pattern."""
    h, w = value.shape
    b = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w]
    return np.clip(np.floor(value * (steps - 1) + b), 0, steps - 1).astype(int)


class Canvas:
    """A big picture that repeats sideways."""

    def __init__(self, w, h):
        self.w, self.h = w, h
        self.c = np.zeros((h, w, 3), np.uint8)
        self.g = np.zeros((h, w), np.uint8)

    def stamp(self, s, x, y, tint=None, amount=0.0):
        x, y = round(x), round(y)
        ys, xs = np.nonzero(s.a)
        yy, xx = ys + y, (xs + x) % self.w
        ok = (yy >= 0) & (yy < self.h)
        color = s.c[ys[ok], xs[ok]].astype(float)
        if tint:
            color += (np.array(rgb(tint)) - color) * amount
        self.c[yy[ok], xx[ok]] = color.astype(np.uint8)
        self.g[yy[ok], xx[ok]] = s.g[ys[ok], xs[ok]]


def seeded(n):
    return random.Random(n)
