"""The level-up cards: their frame, their back, and the scenes behind the pictures. Printed like everything in art.py:

    blender -b --python tools/models/cards.py

Grey is black ink. Alpha is a second colour: metal in the frame, and a lighter shape in the scenes.
Card and scene sizes have to match the numbers in frontends/raylib/src/cards.rs.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import numpy as np
import art
from art import blur, press, soft, stroke

TAU = math.tau
W, H = 640, 900          # a card
SW, SH = 600, 580        # a scene


def grid(w, h):
    y, x = np.mgrid[0:h, 0:w].astype(float)
    return x, y


def box(x, y, x0, y0, x1, y1, r=0.0):
    """Distance to a box with round corners, less than 0 inside."""
    dx, dy = np.abs(x - (x0 + x1) / 2) - (x1 - x0) / 2 + r, np.abs(y - (y0 + y1) / 2) - (y1 - y0) / 2 + r
    return np.hypot(np.maximum(dx, 0), np.maximum(dy, 0)) + np.minimum(np.maximum(dx, dy), 0) - r


def star(x, y, cx, cy, r, n=8, deep=0.45, turn=0.0):
    """True inside a star with n points."""
    a = (np.arctan2(y - cy, x - cx) + turn) / TAU * n % 1.0
    k = np.abs(a - 0.5) * 2
    return np.hypot(x - cx, y - cy) < r * (deep + (1 - deep) * k ** 1.4)


def shape(x, y, points):
    """True inside a polygon."""
    on = np.zeros(x.shape, bool)
    for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
        cross = (ay > y) != (by > y)
        on ^= cross & (x < (bx - ax) * (y - ay) / ((by - ay) or 1e-9) + ax)
    return on


def ring(d, wide):
    return np.abs(d) < wide / 2


# ---------- the frame ----------

PANEL = (62, 74, 578, 562)      # the picture shows through here
FOOT = (62, 562, 578, 838)
BAND = 24


def ribbon(x, y):
    """The name goes here. Its ends fold back behind it."""
    bend = lambda q: 7 * np.cos((q - W / 2) / W * math.pi)
    y = y + bend(x) - 4
    main = shape(x, y, [(40, 528), (600, 528), (600, 610), (40, 610)])
    ends = shape(x, y, [(6, 550), (92, 550), (92, 634), (6, 634), (34, 592)]) | shape(x, y, [(634, 550), (548, 550), (548, 634), (634, 634), (606, 592)])
    fold = shape(x, y, [(40, 610), (92, 610), (92, 634)]) | shape(x, y, [(600, 610), (548, 610), (548, 634)])
    return main, ends & ~main, fold, y


def frame():
    x, y = grid(W, H)
    out = box(x, y, 16, 16, W - 16, H - 16, 26)
    ink = ring(out + 3, 6)
    inner = box(x, y, 60, 60, W - 60, H - 60, 6)
    ink |= ring(inner, 5)
    metal = (out < -9) & (inner > 5)
    # The strip between the two lines: little flags, all the way around.
    strip = metal.copy()
    along_x, along_y = (x - 60) / 40, (y - 60) / 40
    side = np.abs(x - W / 2) - (W / 2) > np.abs(y - H / 2) - (H / 2)
    deep = np.where(side, np.minimum(x, W - 1 - x), np.minimum(y, H - 1 - y)) - 26
    t = np.where(side, along_y, along_x) % 1.0
    ink |= strip & (deep > 2) & (np.abs(t - 0.5) * 2 < 1 - deep / 25) & (deep < 26)
    # Suns in the corners.
    for cx, cy in ((44, 44), (W - 44, 44), (44, H - 44), (W - 44, H - 44)):
        d = np.hypot(x - cx, y - cy)
        plate = d < 38
        ink = np.where(plate, ring(d - 35, 5), ink)
        metal = np.where(plate, d < 33, metal)
        ink |= star(x, y, cx, cy, 30, 12, 0.5) & plate
        ink &= ~(plate & (d < 13))
        ink |= d < 6
    # Leaves in the upper corners of the picture, so it sits in an arch.
    for s in (-1, 1):
        q = (x - W / 2) * s
        arch = ((q / 262) ** 4 + np.maximum(0, (330 - y) / 262) ** 4) > 1
        corner = arch & (inner < -2) & (y < 330)
        edge = arch & (inner < 2) & (y < 330)
        rim = edge & ~((((q + 7) / 262) ** 4 + np.maximum(0, (330 - (y - 7)) / 262) ** 4) > 1)
        ink |= rim
        metal = np.where(corner & ~rim, True, metal)
        cx, cy = 246, 78
        a = np.arctan2(y - cy, q - cx)
        ink |= corner & (np.hypot(q - cx, y - cy) > 16) & (np.sin(a * 22) > 0.35)
        ink |= corner & (np.hypot(q - cx, y - cy) < 11)
    # The ribbon, over all of it.
    main, ends, fold, ry = ribbon(x, y)
    ink &= ~(main | ends | fold)
    metal &= ~(main | ends | fold)
    ink |= main | fold
    k = np.zeros((H, W), bool)
    for i in range(9):
        k |= ends & (np.abs(ry - 556 - i * 9 - (np.abs(x - W / 2) - 270) * 0.12) < 2.4)
    ink |= k | (ends & ~blurred(ends, 3))
    metal |= ends & ~ink
    # A line for the ribbon's edge, cut out of its ink.
    ink &= ~(main & (ring(ry - 535, 3) | ring(ry - 603, 3)) & (np.abs(x - W / 2) < 268))
    grey = press(ink, 90, 1.5, 0.07)
    # The ribbon keeps its ink, or its words are hard to read.
    whole = blur((main & ink).astype(float), 1.3)
    return np.maximum(grey, np.clip((whole - 0.5) * 3.2 + 0.5, 0, 1)), blur(metal.astype(float), 0.8)


def blurred(m, n):
    """Shrinks a mask by n dots."""
    return ~art.wide(~m, n)


def back():
    """What you see before a card turns around: a sun over a harlequin's coat."""
    x, y = grid(W, H)
    out = box(x, y, 16, 16, W - 16, H - 16, 26)
    inner = box(x, y, 48, 48, W - 48, H - 48, 10)
    ink = ring(out + 3, 6) | ring(inner, 5) | ring(inner + 10, 2.5)
    metal = (out < -9) & (inner > 4)
    u, v = (x - W / 2) / 66, (y - H / 2) / 92
    a, b = np.floor(u + v), np.floor(u - v)
    inside = inner < -13
    dark = ((a + b) % 2 == 0) & inside
    ink |= dark
    fu, fv = np.abs((u + v) % 1 - 0.5), np.abs((u - v) % 1 - 0.5)
    metal |= inside & ~dark & (np.maximum(fu, fv) < 0.30)
    ink |= inside & ~dark & (np.maximum(fu, fv) < 0.12)
    ink &= ~(dark & (np.maximum(fu, fv) < 0.09))
    d = np.hypot(x - W / 2, y - H / 2)
    plate = d < 196
    ink = np.where(plate, False, ink)
    metal = np.where(plate, False, metal)
    rays = star(x, y, W / 2, H / 2, 188, 20, 0.60)
    metal = np.where(plate, rays & (d > 100), metal)
    ink |= plate & (ring(d - 193, 6) | (~rays & (d < 188)))
    # A mask with a grin instead of the sun's face.
    face = d < 100
    ink = np.where(face, ring(d - 97, 7), ink)
    fx, fy = np.abs(x - W / 2), y - H / 2
    eye = np.hypot((fx - 38) / 24, (fy + 22 + (fx - 38) * 0.35) / 15) < 1
    ink |= eye & ~(np.hypot(fx - 36, fy + 21) < 6)
    ink |= ring(fy + 52 - (fx - 40) * 0.25, 9) & (fx > 14) & (fx < 66)
    ink |= shape(fx, fy, [(0, -14), (9, 14), (0, 18), (-9, 14)])
    curve = fy - 46 + (fx / 62) ** 2 * 30
    grin = (np.abs(curve) < 17 * (1 - (fx / 68) ** 4)) & (fx < 68)
    ink |= grin & ~((np.abs(curve) < 12) & (fx % 15 > 3) & (fx < 58))
    for i in (1, -1):
        ink |= ring(np.hypot(fx - 72, fy - 16) - 11, 4) & face
    metal |= face & (np.hypot(fx - 72, fy - 16) < 9)
    return press(ink, 95, 1.5, 0.08), blur(metal.astype(float), 0.8)


# ---------- scenes ----------

def hatch(x, y, angle, gap, fat):
    """Carved lines, a little uneven."""
    q = x * math.cos(angle) + y * math.sin(angle)
    wave = (soft(x.shape, 46, 3) - 0.5) * gap * 1.6
    return ((q + wave) % gap) < gap * fat


def edges(on, n=2):
    return on & ~blurred(on, n)


def scene(name):
    x, y = grid(SW, SH)
    cx, cy = SW / 2, SH / 2
    r = np.random.default_rng(sum(map(ord, name)))
    d, a = np.hypot(x - cx, y - cy), np.arctan2(y - cy, x - cx)
    low = np.clip((y - SH * 0.55) / (SH * 0.45), 0, 1)
    if name == "rays":
        cut = (a / TAU * 18 + 0.004 * np.sin(d / 9)) % 1.0
        on = cut < 0.5
        ink = (np.abs(cut - 0.5) < 2.2 / np.maximum(d, 20) * 1.6) | ((cut > 0.96) & (d > 60)) | (on & (((d + soft(x.shape, 30, 4) * 14) % 26) < 3.0) & (d > 190))
    elif name == "rings":
        q = d + (soft(x.shape, 50, 5) - 0.5) * 12
        on = (q % 74) < 37
        ink = ((q % 37) < 4) | (on & (np.sin(a * 60) > 0.72) & (q % 74 > 6) & (q % 74 < 30))
    elif name == "stars":
        on, ink = np.zeros(x.shape, bool), hatch(x, y, 1.5708, 11, 0.30) & (soft(x.shape, 70, 6) > 0.42)
        for _ in range(26):
            px, py, s = r.uniform(20, SW - 20), r.uniform(20, SH - 20), r.uniform(10, 34)
            m = star(x, y, px, py, s, r.choice([4, 5, 8]), 0.32, r.uniform(0, 6))
            ink = (ink & ~art.wide(m, 6)) | (art.wide(m, 2) & ~m)
            on |= m
    elif name == "flames":
        on, ink = np.zeros(x.shape, bool), hatch(x, y, 1.45, 15, 0.16) & (y < SH * 0.42)
        # From the back to the front, every row lower and wider.
        for row in range(4):
            t = x / SW * (4.5 + row * 0.9) + row * 0.43 + 0.13 * np.sin(y / 38 + row * 2)
            k = np.abs(t % 1.0 - 0.5) * 2
            tall = (430 - row * 95) * (0.78 + 0.22 * np.sin(np.floor(t) * 2.4 + row * 1.7))
            m = (SH - y) < tall * (1 - k ** 1.5)
            core = (SH - y) < tall * 0.62 * (1 - (k * 1.7) ** 1.5)
            ink = np.where(m, m & ~blurred(m, 3), ink)
            on = np.where(m, core if row % 2 else ~core, on)
    elif name == "spiral":
        q = (np.log(np.maximum(d, 4)) * 2.1 - a / TAU * 2) % 1.0
        on = q < 0.5
        ink = (np.abs(q - 0.5) < 0.035) | (q < 0.03) | (q > 0.97) | (on & (np.sin(a * 46 + d * 0.05) > 0.80))
    elif name == "diamonds":
        u, v = x / 86 + y / 118, x / 86 - y / 118
        on = (np.floor(u) + np.floor(v)) % 2 == 0
        fu, fv = np.abs(u % 1 - 0.5), np.abs(v % 1 - 0.5)
        ink = (np.maximum(fu, fv) > 0.47) | (np.maximum(fu, fv) < 0.07) | (on & (np.maximum(fu, fv) > 0.30) & (np.maximum(fu, fv) < 0.335))
    elif name == "streaks":
        on, ink = np.zeros(x.shape, bool), np.zeros(x.shape, bool)
        u, v = x * 0.94 - y * 0.34, x * 0.34 + y * 0.94
        for i in range(46):
            pv, pu, l, f = r.uniform(-40, 800), r.uniform(-250, 560), r.uniform(120, 380), r.uniform(3, 16)
            k = (u - pu) / l
            m = (np.abs(v - pv) < f * k) & (k > 0) & (k < 1)
            on |= m
            ink |= (np.abs(v - pv - f * 0.9) < 2.0) & (k > 0) & (k < 1)
    elif name == "leaves":
        on, ink = np.zeros(x.shape, bool), np.zeros(x.shape, bool)
        for _ in range(34):
            px, py, t, l = r.uniform(0, SW), r.uniform(0, SH), r.uniform(0, TAU), r.uniform(50, 105)
            u, v = (x - px) * math.cos(t) + (y - py) * math.sin(t), -(x - px) * math.sin(t) + (y - py) * math.cos(t)
            k = np.clip(u / l, 0, 1)
            half = l * 0.24 * np.sin(k * math.pi) ** 0.8
            m = (np.abs(v) < half) & (u > 0) & (u < l)
            ink = np.where(art.wide(m, 2), False, ink)
            ink |= (art.wide(m, 2) & ~m) | (m & ((np.abs(v) < 1.7) | (((u - np.abs(v) * 1.1) % 13 < 2.2) & (np.abs(v) < half * 0.85))))
            on = np.where(art.wide(m, 2), m, on)
    elif name == "wind":
        on, ink = np.zeros(x.shape, bool), np.zeros(x.shape, bool)
        for i in range(9):
            mid = 34 + i * 66 + 20 * np.sin(x / 62 + i * 1.3) + 9 * np.sin(x / 23 + i)
            fat = 17 + 10 * np.sin(x / 90 + i * 2.1)
            m = np.abs(y - mid) < fat
            on |= m
            ink |= ring(np.abs(y - mid) - fat, 4.5) | (m & (np.abs(y - mid - 4) < 1.6) & (np.sin(x / 31 + i) > -0.2))
    else:  # party
        on, ink = np.zeros(x.shape, bool), hatch(x, y, 0.6, 17, 0.13)
        for i in range(120):
            px, py, t, l, f = r.uniform(0, SW), r.uniform(0, SH), r.uniform(0, TAU), r.uniform(9, 26), r.uniform(5, 11)
            u, v = (x - px) * math.cos(t) + (y - py) * math.sin(t), -(x - px) * math.sin(t) + (y - py) * math.cos(t)
            m = (np.abs(u) < l) & (np.abs(v + 5 * np.sin(u / 7)) < f) if i % 3 else np.hypot(u, v) < f * 1.3
            ink = np.where(art.wide(m, 3), False, ink) | (art.wide(m, 2) & ~m)
            on = np.where(art.wide(m, 2), m, on)
    # Darker towards the corners, in carved lines, so whatever stands in the middle has the light.
    dark = np.clip((np.hypot((x - cx) / (SW * 0.62), (y - cy) / (SH * 0.62)) - 0.62) / 0.5, 0, 1)
    gap = 9.0
    q = (x * 0.55 + y * 0.83 + (soft(x.shape, 40, 8) - 0.5) * 9) % gap
    ink |= q < gap * dark * 0.86
    return press(ink, 60 + len(name), 1.4, 0.06), blur(on.astype(float), 0.8)


SCENES = ["rays", "rings", "stars", "flames", "spiral", "diamonds", "streaks", "leaves", "wind", "party"]


def medal():
    """The number stands on this."""
    n = 256
    x, y = grid(n, n)
    d = np.hypot(x - n / 2, y - n / 2)
    m = star(x, y, n / 2, n / 2, 124, 24, 0.86)
    ink = (m & ~star(x, y, n / 2, n / 2, 117, 24, 0.86)) | ring(d - 91, 4) | (m & (d > 95) & (np.sin(np.arctan2(y - n / 2, x - n / 2) * 24) > 0.55))
    return press(ink, 97, 1.2, 0.05), blur(m.astype(float), 0.8)


if __name__ == "__main__":
    out = art.OUT
    art.png(os.path.join(out, "card_frame.png"), *frame())
    art.png(os.path.join(out, "card_back.png"), *back())
    art.png(os.path.join(out, "card_medal.png"), *medal())
    for s in SCENES:
        art.png(os.path.join(out, "scene_%s.png" % s), *scene(s))
