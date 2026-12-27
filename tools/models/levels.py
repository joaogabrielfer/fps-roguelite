"""The faces of the level-up cards: fair prints in the way of J. Borges, cut as separate blocks.
Every card has one block of ink and three of colour. A Worn card is printed with the first colour, a Fine one with
two, a Royal one with all three, the last of them gold. The game gives them their colours (data/look.toml, [deck.levels]).

    python tools/models/levels.py CUTS [--look FILE] [NAME...]

"edges" instead of all that only makes the outlines of the three ranks.
CUTS is a folder with the carved things, made by levels_cut.py in Blender. --look writes a picture to judge them by.
"""
import math, os, random, sys, tomllib
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))) + "/"
Q = 1.4                      # dots in one unit of cards.rs
TAU = math.tau
INK, PAPER, A, B, C = range(5)
SCENE = (36, 48, 604, 597)   # as in cards.rs
FIGURE = (104, 98, 536, 530)
PANEL = (62, 74, 578, 545)


def soft(h, w, cell, seed):
    g = np.random.default_rng(seed).random((int(h // cell) + 3, int(w // cell) + 3))
    return np.asarray(Image.fromarray((g * 255).astype("uint8")).resize((w, h), Image.BICUBIC)).astype(float) / 255
def blur(a, r):
    return np.asarray(Image.fromarray(np.clip(a * 255, 0, 255).astype("uint8")).filter(ImageFilter.GaussianBlur(r))).astype(float) / 255
def grow(m, n):
    im = Image.fromarray((m * 255).astype("uint8"))
    f = ImageFilter.MaxFilter if n > 0 else ImageFilter.MinFilter
    for i in range(abs(n)):
        im = im.filter(f(3)) if i % 3 else Image.fromarray(np.asarray(im)).filter(f(3))
    return np.asarray(im) > 127


class Sheet:
    """A picture made of block numbers. -1 is a hole."""
    def __init__(s, w, h, ground=PAPER):
        s.w, s.h = w, h
        s.ix = np.full((h, w), ground)
    def mask(s, f):
        im = Image.new("L", (s.w, s.h), 0)
        f(ImageDraw.Draw(im))
        return np.asarray(im) > 127
    def put(s, m, c, line=0):
        if line:
            s.ix[grow(m, line)] = INK
        s.ix[m] = c
    def poly(s, p, c, line=0):
        s.put(s.mask(lambda d: d.polygon([tuple(q) for q in p], fill=255)), c, line)
    def disc(s, x, y, r, c, line=0):
        s.put(s.mask(lambda d: d.ellipse([x - r, y - r, x + r, y + r], fill=255)), c, line)
    def rect(s, x0, y0, x1, y1, c, line=0, r=0):
        s.put(s.mask(lambda d: d.rounded_rectangle([x0, y0, x1, y1], r, fill=255)), c, line)
    def line(s, p, wide, c, line=0):
        def f(d):
            d.line([tuple(q) for q in p], fill=255, width=int(wide), joint="curve")
            for x, y in (p[0], p[-1]):
                d.ellipse([x - wide / 2, y - wide / 2, x + wide / 2, y + wide / 2], fill=255)
        s.put(s.mask(f), c, line)


def turned(p, x, y, size, a, flip=1):
    s, c = math.sin(a), math.cos(a)
    return [(x + (flip * u * c - w * s) * size, y + (flip * u * s + w * c) * size) for u, w in p]

# ---------- what grows and flies on them ----------

def flower(c, x, y, r, a, m, n=7, t=0.0, line=3):
    for i in range(n):
        c.poly(turned([(.15, 0), (.55, .27), (.92, .22), (1, 0), (.92, -.22), (.55, -.27)], x, y, r, i / n * TAU + t), a if i % 2 or n % 2 else PAPER, line)
    c.disc(x, y, r * .30, m, line)
    c.disc(x, y, r * .10, INK)
def leaf(c, x, y, q, l, col, line=3):
    c.poly(turned([(0, 0), (.3, .2), (.65, .17), (1, 0), (.65, -.17), (.3, -.2)], x, y, l, q), col, line)
    vein = PAPER if col == INK else INK
    c.line(turned([(.12, 0), (.84, 0)], x, y, l, q), 3, vein)
    for k in (.3, .5, .7):
        for s in (-1, 1):
            c.line(turned([(k, 0), (k + .14, .11 * s)], x, y, l, q), 2, vein)
def cactus(c, x, y, h, top):
    """Black, with the light cut out of it."""
    w = h * .13
    for s, a, b in ((-1, .42, .78), (1, .55, .95)):
        p = [(x, y - h * a + h * .12), (x + s * h * .2, y - h * a + h * .06), (x + s * h * .24, y - h * a - h * .04), (x + s * h * .24, y - h * b)]
        c.line(p, w * .85, INK)
        c.disc(p[-1][0], p[-1][1] - w * .5, w * .22, top, 2)
        for i in range(int(h * .3 / 18)):
            yy = p[-1][1] + 6 + i * 18
            c.line([(p[-1][0] - 5, yy), (p[-1][0] + 3, yy + 6)], 3, PAPER)
    c.rect(x - w * .6, y - h, x + w * .6, y + 60, INK, 0, w * .6)
    c.disc(x, y - h - w * .1, w * .26, top, 2)
    for i in range(int(h / 22)):
        yy = y - h + 26 + i * 22
        for k in (-.25, .25):
            c.line([(x + k * w - 5, yy), (x + k * w + 4, yy + 7)], 3, PAPER)
def bird(c, x, y, s, col, wing, d=1):
    T = lambda p: [(x + d * a * s, y + b * s) for a, b in p]
    c.poly(T([(-1.0, -.05), (-.45, -.12), (0, -.30), (.35, -.34), (.55, -.52), (.80, -.50), (1.05, -.36), (.80, -.30), (.62, -.05), (.2, .18), (-.35, .10), (-1.05, .18)]), col, 3)
    c.poly(T([(-.05, -.18), (-.30, -.80), (.05, -.62), (.38, -.20)]), wing, 3)
    c.disc(x + d * .74 * s, y - .40 * s, s * .05, PAPER if col == INK else INK)
    for k in (-.15, 0, .15):
        c.line(T([(-.12 + k, -.30), (-.18 + k, -.60 + abs(k))]), 2, PAPER if wing == INK else INK)
def star(c, x, y, r, col, n=8, line=3):
    c.poly([(x + math.cos(i * TAU / (n * 2) - TAU / 4) * r * (1 if i % 2 == 0 else .38), y + math.sin(i * TAU / (n * 2) - TAU / 4) * r * (1 if i % 2 == 0 else .38)) for i in range(n * 2)], col, line)
def house(c, x, y, w, h, wall, door, k):
    top = [[(0, -h), (.5, -h - .26 * w), (1, -h)], [(0, -h), (0, -h - .1 * w), (.25, -h - .1 * w), (.25, -h - .24 * w), (.75, -h - .24 * w), (.75, -h - .1 * w), (1, -h - .1 * w), (1, -h)], [(0, -h), (.08, -h - .16 * w), (.5, -h - .3 * w), (.92, -h - .16 * w), (1, -h)]][k % 3]
    c.poly([(x, y + 60)] + [(x + u * w, y + v) for u, v in top] + [(x + w, y + 60)], wall, 4)
    c.line([(x + 6, y - h + 4), (x + w - 6, y - h + 4)], 4, INK)
    c.rect(x + w * .12, y - h * .62, x + w * .42, y + 60, door, 3, 8)
    c.line([(x + w * .27, y - h * .62), (x + w * .27, y + 60)], 3, INK)
    c.rect(x + w * .58, y - h * .62, x + w * .88, y - h * .22, INK, 0, 6)
    c.rect(x + w * .63, y - h * .56, x + w * .71, y - h * .28, PAPER)
    c.rect(x + w * .75, y - h * .56, x + w * .83, y - h * .28, PAPER)
def palm(c, x, y, h, lean, col):
    top = (x + lean * h * .3, y - h)
    p = [(x + lean * h * .3 * t * t, y + 50 - (h + 50) * t) for t in np.linspace(0, 1, 9)]
    c.line(p, h * .055, INK)
    for a, b in zip(p[1:-1], p[2:]):
        c.line([(a[0] - h * .02, a[1]), (a[0] + h * .02, a[1] - 3)], 3, PAPER)
    for q in (-2.9, -2.35, -1.75, -1.2, -.65, -.15, .35):
        leaf(c, *top, q + lean * .25, h * .42, col)
def cane(c, x, y, h, lean, col):
    c.line([(x, y + 50), (x + lean * h * .2, y - h)], 11, INK)
    for i in range(int(h / 34)):
        t = i * 34 / h
        c.line([(x + lean * h * .2 * t - 4, y - h * t), (x + lean * h * .2 * t + 4, y - h * t)], 4, PAPER)
    for q in (-2.6, -2.1, -1.0, -.5):
        leaf(c, x + lean * h * .2, y - h, q, h * .34, col, 2)
def wave(c, y, high, long, col, w, t=0.0):
    """Curls, like on a print of the sea."""
    p = [(x, y + high * math.sin(x / long * TAU + t)) for x in range(-4, w + 8, 6)]
    c.poly([(-4, 2000)] + p + [(w + 8, 2000)], col, 4)
    for k in range(int(w / long) + 2):
        x = (k + .75 - t / TAU) * long
        c.line([(x + math.cos(a) * r, y - high * .2 + 24 + math.sin(a) * r) for a, r in ((i * .5 + 3.6, 20 - i * 1.7) for i in range(10))], 4, INK)
        c.line([(x + long * .32, y + high + 26), (x + long * .55, y + high + 20)], 3, INK)
def boat(c, x, y, s):
    c.poly([(x - s, y - s * .1), (x + s, y - s * .1), (x + s * .7, y + s * .35), (x - s * .7, y + s * .35)], INK)
    c.poly([(x - s * .1, y - s * 1.7), (x - s * .1, y - s * .2), (x + s * .85, y - s * .2)], PAPER, 3)
    c.line([(x - s * .7, y + s * .06), (x + s * .7, y + s * .06)], 3, PAPER)
def flags(c, w, y, sag, col, n=11, size=44):
    f = lambda t: y + sag * (1 - (2 * t - 1) ** 2)
    c.line([(w * t, f(t)) for t in np.linspace(0, 1, 30)], 4, INK)
    for i in range(n):
        t = (i + .5) / n
        c.poly(turned([(-.42, 0), (.42, 0), (.42, 1), (0, .66), (-.42, 1)], w * t, f(t) + 2, size, 0), col[i % len(col)], 3)
def hill(c, y, high, long, col, w, t=0.0, cuts=True):
    f = lambda x: y - high * math.sin(x / long + t)
    c.poly([(-4, 2000)] + [(x, f(x)) for x in range(-4, w + 8, 6)] + [(w + 8, 2000)], col, 4)
    if cuts:
        r = random.Random(int(y))
        for _ in range(46):
            x, d = r.uniform(0, w), r.uniform(16, 110)
            l = r.uniform(14, 34)
            c.line([(x, f(x) + d), (x + l, f(x + l) + d)], 3, PAPER if col == INK else INK)

# ---------- the twelve scenes ----------

def scene(name):
    w, h = int((SCENE[2] - SCENE[0]) * Q), int((SCENE[3] - SCENE[1]) * Q)
    c = Sheet(w, h, A)
    cx, cy = (320 - SCENE[0]) * Q, (300 - SCENE[1]) * Q
    ground = (PANEL[3] - SCENE[1]) * Q
    r = random.Random(name)
    night = name in ("crit_chance", "wax", "luck")
    def sun(rays=24, disc=C, ring=B, long=1.0):
        for i in range(rays):
            a = TAU / rays
            f = lambda t, q: (cx + math.cos(t * a) * q, cy + math.sin(t * a) * q)
            c.poly([f(i, 262), f(i + .5, 262 + (112 if i % 2 else 70) * long), f(i + 1, 262)], ring if i % 2 else PAPER, 3)
        c.disc(cx, cy, 262, ring, 4)
        c.disc(cx, cy, 238, disc, 4)
    def moon():
        for i in range(4):
            c.disc(cx, cy, 330 - i * 22, INK if i % 2 == 0 else A)
        c.disc(cx, cy, 256, PAPER, 4)
        c.disc(cx, cy, 236, C, 0)
    if night:
        moon()
        for _ in range(60):
            x, y, s = r.uniform(20, w - 20), r.uniform(20, h - 260), r.choice([5, 7, 14, 20])
            if math.hypot(x - cx, y - cy) > 352 + s:
                star(c, x, y, s, C if s == 20 else PAPER, 4 if s < 20 else 8, 0 if s < 14 else 3)
    if name == "damage":
        sun(); hill(c, ground - 118, 26, 190, INK, w, .4)
        cactus(c, 128, ground - 60, 235, C); cactus(c, w - 118, ground - 50, 170, C)
        bird(c, 145, 125, 52, INK, PAPER); bird(c, w - 145, 150, 46, INK, PAPER, -1)
    elif name == "speed":
        sun(28, long=1.25)
        for i, y in enumerate((120, 190, 560, 630)):
            for x in (60, w - 210):
                c.line([(x + i * 12, y), (x + 120 + i * 9, y)], 7, PAPER)
        hill(c, ground - 100, 16, 260, INK, w, 1.0)
        bird(c, 150, 96, 54, PAPER, B); bird(c, w - 120, 126, 46, PAPER, B); bird(c, 100, 470, 40, PAPER, B)
    elif name == "health":
        sun(20)
        hill(c, ground - 92, 20, 170, INK, w, 2.0, False)
        for x, hh, s in ((96, 250, 50), (190, 130, 40), (w - 90, 280, 52), (w - 190, 140, 42)):
            c.line([(x, ground), (x, ground - hh)], 8, INK)
            for k in (.35, .62):
                leaf(c, x, ground - hh * k, -2.6, 58, PAPER); leaf(c, x, ground - hh * k - 14, -.55, 58, PAPER)
            flower(c, x, ground - hh, s, B, C, 8)
    elif name == "crit_chance":
        hill(c, ground - 96, 22, 150, INK, w)
        cactus(c, w - 120, ground - 40, 190, C)
    elif name == "crit_damage":
        sun(16, long=1.3)
        hill(c, ground - 104, 22, 170, INK, w, 1.2)
        for x, y, s, d in ((125, 130, 62, 1), (w - 130, 100, 56, -1), (w - 100, 470, 44, -1)):
            bird(c, x, y, s, INK, INK, d)
        for x in (110, 170, w - 160, w - 100):
            c.rect(x - 5, ground - 185 - x % 30, x + 5, ground, INK); c.rect(x - 24, ground - 158 - x % 30, x + 24, ground - 148 - x % 30, INK)
    elif name == "rate":
        sun(32, long=.8)
        flags(c, w, 34, 60, (PAPER, B)); flags(c, w, 104, 26, (PAPER, C), 9)
        hill(c, ground - 70, 10, 90, INK, w)
        for _ in range(46):
            x, y = r.uniform(20, w - 20), r.uniform(190, ground - 100)
            if math.hypot(x - cx, y - cy) > 350:
                c.poly(turned([(-.5, -.3), (.5, -.3), (.5, .3), (-.5, .3)], x, y, 20, r.uniform(0, 3)), r.choice([PAPER, PAPER, B]), 2)
    elif name == "handling":
        sun(18)
        for i, x in enumerate(range(10, w, 158)):
            house(c, x, ground, 150, [205, 160, 150, 170, 215][i % 5], [PAPER, B][i % 2], [B, PAPER][i % 2], i)
    elif name == "reach":
        sun(22)
        wave(c, ground - 190, 14, 190, PAPER, w, .5); boat(c, 105, ground - 205, 46); boat(c, w - 110, ground - 215, 34)
        wave(c, ground - 128, 14, 210, B, w, 2.0); wave(c, ground - 64, 14, 180, A, w, 4.0)
    elif name == "capacity":
        sun(20)
        for i in range(17):
            x = 14 + i * 48
            if abs(x - cx) > 120:
                cane(c, x, ground, 200 + (i * 67) % 90 + (70 if abs(x - cx) > 280 else 0), (-1, 1)[i % 2] * .7, PAPER if i % 3 else B)
        hill(c, ground - 66, 12, 120, INK, w)
    elif name == "shove":
        sun(26, long=.7)
        for y, x0, l in ((90, 40, 220), (150, w - 280, 220), (430, 24, 130), (500, w - 160, 130)):
            p = [(x0 + l * t, y + 16 * math.sin(t * 7)) for t in np.linspace(0, .8, 20)] + [(x0 + l * .84 + math.cos(a) * 20, y - 14 + math.sin(a) * 20) for a in np.linspace(1.2, -3.4, 14)]
            c.line(p, 8, PAPER, 3)
        hill(c, ground - 88, 18, 210, INK, w)
        palm(c, 92, ground - 40, 270, .9, PAPER); palm(c, w - 190, ground - 50, 200, 1.0, PAPER)
    elif name == "wax":
        for i, x in enumerate(range(-30, w, 150)):
            house(c, x, ground + 6, 146, [170, 230, 140, 190, 150, 220][i % 6], INK, C, i)
            c.line([(x + 4, ground - 90), (x + 4, ground)], 3, PAPER)
    elif name == "difficulty":
        sun(16, long=1.4)
        hill(c, ground - 120, 22, 180, INK, w, 1.6)
        # Heads all along the hill.
        for i, x in enumerate(range(18, w, 58)):
            y = ground - 96 + 16 * math.sin(i * 1.9)
            c.poly([(x - 22, ground), (x - 16, y + 18), (x + 16, y + 18), (x + 22, ground)], [PAPER, B][i % 2], 3)
            c.disc(x, y, 19, [B, PAPER][i % 2], 4)
            c.poly([(x - 15, y - 12), (x + (6 if i % 3 else -6), y - 56), (x + 15, y - 12)], C, 3)
    elif name == "luck":
        wave(c, ground - 120, 14, 200, PAPER, w, 1.0); wave(c, ground - 60, 12, 180, INK, w, 3.0)
        for x in (120, w - 120):
            flower(c, x, ground - 175, 40, PAPER, B, 4, TAU / 8)
    return c

# ---------- the frames ----------

def frame(rank):
    w, h = int(640 * Q), int(900 * Q)
    c = Sheet(w, h)
    q = lambda *v: [x * Q for x in v]
    x0, y0, x1, y1 = q(12, 12, 628, 888)
    ix0, iy0, ix1, iy1 = q(*PANEL)
    by = 834 * Q          # where the border ends below
    c.rect(x0, y0, x1, y1, INK, 0, 26); c.rect(x0 + 7, y0 + 7, x1 - 7, y1 - 7, [PAPER, A, A][rank], 0, 20)
    c.rect(ix0 - 12, iy0 - 12, ix1 + 12, by, INK, 0, 8)
    c.rect(ix0 - 5, iy0 - 5, ix1 + 5, by - 7, PAPER, 0, 4)
    mx, my = (x0 + 7 + ix0 - 12) / 2, (y0 + 7 + iy0 - 12) / 2
    mb = (by + y1 - 7) / 2
    band = ix0 - 12 - x0 - 7
    sides = [((mx, my), (w - mx, my), 0), ((w - mx, my), (w - mx, mb), 1), ((w - mx, mb), (mx, mb), 2), ((mx, mb), (mx, my), 3)]
    if rank == 0:
        # Teeth cut with one stroke each, black and coloured.
        for (ax, ay), (bx, by_), s in sides:
            l = math.hypot(bx - ax, by_ - ay); n = round((l - band) / 52); d = ((bx - ax) / l, (by_ - ay) / l); out = (d[1], -d[0])
            step = (l - band) / n
            deep = band if s % 2 else [78, 70][s == 2]
            for i in range(n):
                t = band / 2 + step * i
                f = lambda u, v: (ax + d[0] * (t + u * step) + out[0] * v * deep, ay + d[1] * (t + u * step) + out[1] * v * deep)
                c.poly([f(.06, .40), f(.94, .40), f(.5, -.30)], A if i % 2 else INK)
                c.poly([f(.36, .20), f(.64, .20), f(.5, -.02)], PAPER)
        for x in (mx, w - mx):
            for y in (my, mb):
                star(c, x, y, 27, A, 4)
    elif rank == 1:
        # Party flags all around.
        for (ax, ay), (bx, by_), s in sides:
            l = math.hypot(bx - ax, by_ - ay); n = round((l - band) / 62); d = ((bx - ax) / l, (by_ - ay) / l); out = (d[1], -d[0])
            step = (l - band * 1.1) / n
            a, b = (ax + d[0] * band * .5 + out[0] * 27, ay + d[1] * band * .5 + out[1] * 27), (bx - d[0] * band * .5 + out[0] * 27, by_ - d[1] * band * .5 + out[1] * 27)
            for i in range(n):
                t = band * .55 + step * (i + .5)
                f = lambda u, v: (ax + d[0] * (t + u * step * .84) + out[0] * (27 - v * 56), ay + d[1] * (t + u * step * .84) + out[1] * (27 - v * 56))
                c.poly([f(-.5, 0), f(.5, 0), f(.5, 1), f(0, .62), f(-.5, 1)], [PAPER, B][i % 2], 3)
            c.line([a, b], 6, INK)
        for x in (mx, w - mx):
            for y in (my, mb):
                flower(c, x, y, 36, PAPER, B, 8)
    else:
        # A vine in flower, and gold.
        for (ax, ay), (bx, by_), s in sides:
            l = math.hypot(bx - ax, by_ - ay); n = max(round((l - band) / 150), 3); d = ((bx - ax) / l, (by_ - ay) / l); out = (d[1], -d[0])
            step = (l - band) / n
            f = lambda t, v: (ax + d[0] * t + out[0] * v, ay + d[1] * t + out[1] * v)
            p = [f(band / 2 + (l - band) * t, 15 * math.sin(t * n * TAU / 2)) for t in np.linspace(0, 1, 90)]
            c.line(p, 7, INK)
            a = math.atan2(d[1], d[0])
            for i in range(n):
                t = band / 2 + step * (i + .5); k = 1 if i % 2 == 0 else -1
                for m in (-1, 1):
                    leaf(c, *f(t + m * 24, 6 * k), a + (0 if m > 0 else math.pi) + .25 * k * m, 50, PAPER)
                flower(c, *f(t, 4 * k), 31, C if i % 2 == 0 else B, PAPER if i % 2 == 0 else C, 8)
        for x in (mx, w - mx):
            for y in (my, mb):
                star(c, x, y, 44, C, 12); c.disc(x, y, 15, B, 3)
        c.rect(ix0 - 12, iy0 - 12, ix1 + 12, by, INK, 0, 8); c.rect(ix0 - 7, iy0 - 7, ix1 + 7, by - 5, C, 0, 5)
        c.rect(ix0 + 8, iy0 + 8, ix1 - 8, by - 20, INK, 0, 2); c.rect(ix0 + 13, iy0 + 13, ix1 - 13, by - 25, PAPER, 0, 0)
    # The line under the picture, and the hole for it.
    c.rect(ix0 - 5, iy1, ix1 + 5, iy1 + 8, INK)
    if rank == 2:
        c.rect(ix0 - 5, iy1 + 8, ix1 + 5, iy1 + 17, C); c.rect(ix0 - 5, iy1 + 17, ix1 + 5, iy1 + 22, INK)
    m = np.zeros((h, w), bool); e = 13 if rank == 2 else 0
    m[int(iy0 + e):int(iy1), int(ix0 + e):int(ix1 - e)] = True
    c.ix[m] = -1
    return c

def edges():
    """The outline of each rank, so you know it before you read anything: torn, a ticket with bitten corners, and
    scallops all around. The alpha is the paper that is left, and the ink is what's drawn on its rim."""
    w, h = int(640 * Q), int(900 * Q)
    y, x = np.mgrid[0:h, 0:w] / Q
    box = lambda a, b, c, d: np.maximum(np.maximum(a - x, x - c), np.maximum(b - y, y - d))
    rough = (soft(h, w, 40, 1) - .5) * 22 + (soft(h, w, 13, 2) - .5) * 12 + (soft(h, w, 5, 3) - .5) * 6
    torn = np.maximum(box(10, 10, 630, 890), 0 * x - 1e3) + rough * .8
    for cx, cy, r in ((632, 4, 74), (4, 900, 58), (644, 560, 34), (-6, 330, 26)):
        torn = np.maximum(torn, r - np.hypot(x - cx, y - cy) + rough)
    ticket = box(7, 7, 633, 893)
    for cx in (7, 633):
        for cy in (7, 893):
            ticket = np.maximum(ticket, 30 - np.hypot(x - cx, y - cy))
    scallop = box(15, 15, 625, 885); n, m = 21, 30
    beads = [(15 + 610 * i / n, v) for i in range(n + 1) for v in (15, 885)] + [(v, 15 + 870 * i / m) for i in range(m + 1) for v in (15, 625)]
    for bx, by in beads:
        scallop = np.minimum(scallop, np.hypot(x - bx, y - by) - 14.5)
    for i, d in enumerate((torn, ticket, scallop)):
        shape = np.clip(.5 - d * Q, 0, 1)
        ink = np.exp(-((d + 2.2) / 1.7) ** 2) if i else np.clip((d + 9) / 5, 0, 1) * .85
        if i == 2:
            for bx, by in beads:
                ink = np.maximum(ink, np.clip(4.2 - np.hypot(x - bx, y - by), 0, 1))
        Image.fromarray((np.dstack([ink * shape, shape]) * 255).astype("uint8"), "LA").save(f"{ROOT}data/art/edge_{i}.png", optimize=True)

# ---------- the things ----------

BLOCKS = {
    "damage": {"wood": A, "brass": C, "red": A}, "speed": {"leather2": B, "wood": A, "trim": C},
    "health": {"red": B, "flame": C, "wood": A}, "crit_chance": {"skin": B, "trim": C, "steel": A},
    "crit_damage": {"bone": PAPER, "teeth": PAPER}, "rate": {"cloth0": B, "trim": C, "wood": A},
    "handling": {"brass": C, "red": B, "sleeve": A, "lace": PAPER}, "reach": {"cloth0": A, "cloth1": B, "trim": C},
    "capacity": {"brass": C, "red": B}, "shove": {"cloth1": B, "trim": C, "brass": C},
    "wax": {"brass": C, "flame": C}, "luck": {"steel": PAPER, "trim": C},
    "difficulty": {"skin": PAPER, "trim": C, "cloth0": B, "cloth1": A, "red": A, "nose": A, "lip": A, "horn": C, "gold": C, "brow": INK},
}
def figure(name, cuts):
    z = np.load(f"{cuts}/{name}.npz")
    n = z["on"].shape[0]
    s = Sheet(n, n, -1)
    for i, k in enumerate(z["names"]):
        s.ix[z["mark"] == i] = BLOCKS[name].get(str(k), PAPER)
    ink = z["ink"]
    if name == "damage":
        ink = ink & ~((z["mark"] == list(z["names"]).index("red")) & ~z["edge"])
    s.ix[ink] = INK
    s.ix[~z["on"]] = -1
    ys, xs = np.nonzero(z["on"])
    a = s.ix[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    side = int((FIGURE[2] - FIGURE[0]) * Q)
    size = side * .93
    k = size / max(a.shape)
    im = Image.fromarray((a + 1).astype("uint8")).resize((int(a.shape[1] * k), int(a.shape[0] * k)), Image.NEAREST)
    a = np.asarray(im).astype(int) - 1
    out = Sheet(side, side, -1)
    y, x = (side - a.shape[0]) // 2, (side - a.shape[1]) // 2
    out.ix[y:y + a.shape[0], x:x + a.shape[1]] = a
    rim = grow(out.ix >= 0, 8) & (out.ix < 0)
    out.ix[rim] = INK
    return out

# ---------- printing ----------

def blocks(c, seed, worn=.06):
    """How well each block took, from 0 to 1: ink, three colours, and what isn't a hole."""
    h, w = c.ix.shape
    q = random.Random(seed)
    solid = blur((c.ix >= 0).astype(float), .7)
    n1, n2 = soft(h, w, 5, seed + 5), soft(h, w, 3, seed + 6)
    out = []
    for k in (INK, A, B, C):
        m = c.ix == k
        if k != INK:
            m = grow(m, 2) & (c.ix >= 0)
        m = np.clip((blur(m.astype(float), 1.1) - .5 + (n1 - .5) * .30) * 4 + .5, 0, 1)
        if k != INK:
            a, l = q.uniform(0, TAU), q.uniform(.8, 1.8)
            m = np.roll(m, (round(math.sin(a) * l), round(math.cos(a) * l)), (0, 1))
        grain = blur(np.repeat(soft(h, max(w // 40, 2), 3, seed + k * 7 + 9), 40, 1)[:, :w] if (w // 40) * 40 >= w else np.asarray(Image.fromarray((soft(h, w, 4, seed + k * 7 + 9) * 255).astype("uint8"))) / 255., .6)
        miss = np.clip((n2 * .6 + grain * .4 - (1 - worn * 2.4)) * 9, 0, 1)
        out.append(m * (1 - miss * .8) * solid)
    return out + [solid]
def save(name, b, art, shape=False):
    """Two files: ink with the first colour in the alpha, then the other two. And one for the paper under a cut out thing."""
    if shape:
        Image.fromarray((b[4] * 255).astype("uint8"), "L").save(f"{art}/{name}_3.png", optimize=True)
    for i, (x, y) in enumerate(((b[0], b[1]), (b[2], b[3]))):
        Image.fromarray((np.dstack([x, y]) * 255).astype("uint8"), "LA").save(f"{art}/{name}_{i + 1}.png", optimize=True)

def main():
    args = sys.argv[1:]
    edges()
    if args == ["edges"]:
        return
    cuts = args.pop(0)
    look = args.pop(args.index("--look") + 1) if "--look" in args else None
    if look:
        args.remove("--look")
    names = args or list(BLOCKS)
    art = ROOT + "data/art"
    frames = [blocks(frame(i), 50 + i) for i in range(3)]
    for i, f in enumerate(frames):
        save(f"level_frame{i}", f, art)
    cards = {}
    for i, n in enumerate(names):
        cards[n] = blocks(scene(n), 100 + i * 9), blocks(figure(n, cuts), 101 + i * 9)
        save(f"level_{n}", cards[n][0], art)
        save(f"thing_{n}", cards[n][1], art, True)
    if look:
        sheet(look, frames, cards)

def sheet(file, frames, cards):
    """What the game does with them, for judging."""
    deck = tomllib.load(open(ROOT + "data/look.toml", "rb"))["deck"]
    inks = deck["inks"]["fair"]
    rgb = lambda h: np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)], float)
    w, h = int(640 * Q), int(900 * Q)
    im = Image.new("RGB", (len(cards) * (w + 40) + 40, 3 * (h + 40) + 40), "#1b1020")
    F = lambda n, s: ImageFont.truetype(f"{ROOT}data/fonts/{n}.ttf", s)
    for x, (n, (sc, fi)) in enumerate(cards.items()):
        two = [rgb(inks[k]) for k in deck["levels"][n]] + [rgb(inks["gold"])]
        for r in range(3):
            paper = rgb(inks["papers"][r])
            def lay(b, img=None):
                hh, ww = b[0].shape
                p = np.ones((hh, ww, 3)) * paper
                for k in range(r + 1):
                    p = p * (1 - b[k + 1][..., None]) + two[k] * b[k + 1][..., None]
                p = p * (1 - b[0][..., None]) + np.array([26, 18, 18.]) * b[0][..., None]
                return p, b[4]
            img = np.zeros((h, w, 3))
            for b, a in ((sc, SCENE), (fi, FIGURE), (frames[r], (0, 0, 640, 900))):
                p, al = lay(b)
                y0, x0 = int(a[1] * Q), int(a[0] * Q)
                q = img[y0:y0 + p.shape[0], x0:x0 + p.shape[1]]
                q[:] = q * (1 - al[..., None]) + p * al[..., None]
            card = Image.fromarray(np.clip(img, 0, 255).astype("uint8"))
            d = ImageDraw.Draw(card)
            d.text((w / 2, 598 * Q), n.replace("_", " ").capitalize(), font=F("Sancreek", 92), fill="#1a1212", anchor="mm")
            d.text((w / 2, 690 * Q), "+20%", font=F("Piedra", 120), fill="#93261c", anchor="mm")
            im.paste(card, (40 + x * (w + 40), 40 + r * (h + 40)))
    im.save(file)
if __name__ == "__main__":
    main()
