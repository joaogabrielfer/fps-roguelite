"""Those who only come late in the night, whoever waits at the end of an act, and what stands around them.

    blender -b --python tools/models/bosses.py              # all of them
    blender -b --python tools/models/bosses.py -- head_3    # only these

People are made like the others, see build.py: body_K, head_K and arm_K for one kind K, and hold_K for what they have
in their right hand. The rest are things in one piece, as big as in the game.
"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(__file__))
import numpy as np
from build import TAU, arm, bells, eyes, hand, head_0, head_1, head_2, hood, legs, noise, panels, robe, rope, tatters
from shapes import *

OUT = os.path.join(os.path.dirname(__file__), "../../data/models")
only = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []


def ring(y, rx, rz, r, mat, n=26, seed=0, wave=0.0):
    p = [(math.cos(a) * rx, y + wave * math.sin(a * 5 + seed), math.sin(a) * rz) for a in np.arange(n + 1) / n * TAU]
    return tube(p, r, 6, mat, caps=False)


def flower(c, s, mat, mid, rot=None):
    m = Mesh()
    for k in range(6):
        m = m + Mesh([v(0, 0, -0.01), v(0.42, 0.5, -0.25) * s, v(0, 1.1, -0.1) * s, v(-0.42, 0.5, -0.25) * s], [(0, 1, 2), (0, 2, 3), (2, 1, 0), (3, 2, 0)], mat, 10).moved((0, 0, 0), turn(z=k * 60))
    m = m + hull([v(math.cos(a) * 0.3, math.sin(a) * 0.3, -0.10) * s for a in np.arange(6) / 6 * TAU] + [v(0, 0, -0.32) * s], mid)
    return m.moved(c, rot)


# ---------- Big Head ----------

def body_3():
    """A small person in a wide striped gown. All that counts is the head."""
    def stripes(u, w):
        return "trim" if w < 0.10 else ("cloth0" if int(u * 12) % 2 else "cloth1")
    m = robe([(0.06, 0.50, 0.44), (0.4, 0.47, 0.41), (0.75, 0.42, 0.36), (1.05, 0.38, 0.32), (1.3, 0.34, 0.28), (1.5, 0.20, 0.18)], 5, 12, 0.06, stripes, 0.08)
    m = m + tatters(1.46, 0.24, 0.22, 16, 0.34, 0.075, ["trim", "cloth2", "brow"], 9, 0.24)
    # A bow as big as the shoulders.
    for d in (-1, 1):
        m = m + hull([v(d * 0.03, 1.22, -0.36), v(d * 0.40, 1.36, -0.40), v(d * 0.42, 1.06, -0.40), v(d * 0.36, 1.21, -0.47), v(d * 0.30, 1.21, -0.32)], "nose")
    return m + sculpt([(ball((0, 1.21, -0.41), (0.07, 0.065, 0.05)), "trim", 0)], 0.014, 60) + bells(0.80, 0.42, 0.36, 4, 6) + legs(0.15)


def head_3():
    """Papier-mache, bigger than a door is wide, and very pleased with itself. Somebody looks out of its mouth."""
    c = v(0, 0.40, 0)
    zs = lambda x, y: -0.52 * math.sqrt(max(0.05, 1 - (x / 0.60) ** 2 - ((y - 0.40) / 0.58) ** 2))
    line = [(x, 0.12 + 0.62 * x * x, zs(x, 0.13)) for x in np.linspace(-0.36, 0.36, 15)]
    fat = [0.02 + 0.085 * (1 - (q[0] / 0.38) ** 2) for q in line]
    parts = [
        (ball(c, (0.61, 0.57, 0.53)), "skin", 0),
        (ball((0, 0.02, -0.12), (0.40, 0.20, 0.36)), "skin", 0.12),
        (path(line, [f + 0.045 for f in fat]), "lip", 0.03),
        (ball((0, 0.40, -0.56), (0.125, 0.115, 0.13)), "nose", 0.03),
    ]
    for d in (-1, 1):
        parts += [
            (ball((d * 0.36, 0.29, -0.36), (0.17, 0.14, 0.14)), "cheek", 0.05),
            (ball((d * 0.60, 0.42, 0.02), (0.07, 0.15, 0.11), turn(z=d * -12)), "skin", 0.04),
            (ball((d * 0.215, 0.60, -0.40), (0.125, 0.150, 0.10)), "white", 0.018),
            (path(curve([(d * 0.07, 0.80, -0.40), (d * 0.22, 0.90, -0.34), (d * 0.40, 0.80, -0.27)], 5), [0.030] * 3 + [0.045] * 5 + [0.022] * 4), "ink", 0.01),
        ]
    parts += [(path([(q[0], q[1], q[2] - 0.05) for q in line], fat), "ink", 0.012, "cut")]
    for d in (-1, 1):
        parts += [(ball((d * 0.10, 0.125, -0.43), 0.026), "eye", 0.0)]

    def paint(p, n, mat):
        x, y = np.abs(p[:, 0]), p[:, 1]
        for d, s in ((-1, 0.02), (1, -0.015)):
            # Eyes that don't look the same way.
            iris = np.hypot(p[:, 0] - d * 0.215 - s, y - 0.585)
            mat[(mat == "white") & (iris < 0.072)] = "cloth0"
            mat[((mat == "cloth0") | (mat == "white")) & (iris < 0.036)] = "ink"
        mat[(mat == "cheek") & (np.hypot(x - 0.37, y - 0.29) > 0.13)] = "skin"
        face = (mat == "skin")
        mat[face & (y > 0.70) & (p[:, 2] > -0.30 + (y - 0.7) * 0.9)] = "ink"
        mat[face & (y > 0.86)] = "ink"
        # Where the paper has torn, the newspaper under it.
        torn = np.sin(p[:, 0] * 9 + 2) * np.sin(p[:, 1] * 11 + 1) * np.sin(p[:, 2] * 8)
        mat[(mat == "skin") & (torn > 0.72)] = "teeth"
    m = sculpt(parts, 0.022, 1500, paint, 50, rough=lambda p: 0.006 * np.sin(p[..., 0] * 31) * np.sin(p[..., 1] * 27) * np.sin(p[..., 2] * 29))
    for i in range(9):
        x = -0.26 + i * 0.065
        f = 0.085 * (1 - (x / 0.38) ** 2)
        m = m + block((x, 0.12 + 0.62 * x * x + f * 0.78, zs(x, 0.13) - 0.012), (0.056, f * 0.75 + 0.012, 0.045), "teeth", turn(y=-70 * x, z=38 * x), 0.008)
    # A hat for a much smaller head.
    hat = lathe([(0, 0.21), (0.03, 0.21), (0.035, 0.125), (0.10, 0.125), (0.27, 0.14), (0.285, 0.10)], 12, ["trim", "trim", "cloth2", "cloth0", "cloth0"], smooth=25)
    return m + hat.moved((0.16, 0.92, -0.04), turn(z=-14, x=6)) + flower((0.24, 1.03, -0.20), 0.09, "nose", "trim", turn(z=-14))


# ---------- the Huddle ----------

def body_4():
    """Three of them under one blanket."""
    def f(u, w):
        r = random.Random(int(u * 11) * 7 + int(w * 5) * 31)
        return "trim" if w < 0.07 else r.choice(["cloth0", "cloth1", "cloth2", "cloth0", "brow"])
    m = robe([(0.05, 0.80, 0.60), (0.4, 0.75, 0.55), (0.8, 0.70, 0.49), (1.1, 0.67, 0.44), (1.3, 0.60, 0.38), (1.46, 0.38, 0.26), (1.55, 0.18, 0.15)], 7, 11, 0.09, f, 0.12, 44)
    for x, z in ((-0.46, -0.05), (0.46, -0.03)):
        m = m + sculpt([(ball((x, 1.18, z), (0.24, 0.20, 0.25)), "cloth1", 0)], 0.03, 120)
    # Stitches, where three coats became one.
    r = random.Random(3)
    for x in (-0.24, 0.25):
        for i in range(9):
            y = 0.30 + i * 0.10
            z = -math.sqrt(max(0, 1 - (x / 0.72) ** 2)) * (0.62 - 0.17 * y) - 0.012
            m = m + tube([(x - 0.05, y + r.uniform(-0.01, 0.01), z), (x + 0.05, y + 0.03, z)], 0.010, 4, "rope")
    m = m + rope(0.92, 0.72, 0.50, 11) + tatters(1.32, 0.60, 0.40, 26, 0.26, 0.06, ["trim", "cloth2", "nose", "skin"], 8, 0.10)
    for x in (-0.42, 0.0, 0.42):
        m = m + legs(0.09).moved((x, 0, 0.02 if x else -0.06))
    return m


def head_4():
    return head_1().moved((0, 0.02, 0.02), turn(z=3), 0.80) + head_0().moved((-0.44, -0.20, -0.10), turn(y=16, z=8), 0.70) + head_2().moved((0.45, -0.18, -0.08), turn(y=-15, z=-7), 0.70)


# ---------- a Judge ----------

def body_5():
    """Black robes, lace, and a chain that says how important this is."""
    m = robe([(0.02, 0.62, 0.52), (0.35, 0.58, 0.46), (0.75, 0.48, 0.36), (1.05, 0.44, 0.31), (1.28, 0.47, 0.29), (1.42, 0.36, 0.24), (1.54, 0.16, 0.14)], 2, 8, 0.08, lambda u, w: "gold" if w < 0.07 else "robe", 0.03)
    # Lace down the front, in steps.
    for i in range(5):
        y = 1.42 - i * 0.13
        w = 0.10 + i * 0.016
        z = -0.24 - 0.10 * math.sin(min(1, i / 4) * 1.5)
        m = m + hull([v(-w, y, z), v(w, y, z), v(-w * 1.5, y - 0.15, z - 0.05), v(-w * 0.5, y - 0.18, z - 0.07), v(w * 0.5, y - 0.18, z - 0.07), v(w * 1.5, y - 0.15, z - 0.05), v(0, y - 0.02, z - 0.06)], "lace")
    chain = [(math.cos(a) * 0.30, 1.36 - 0.40 * (math.sin(a)) ** 0.8, -0.24 - 0.16 * math.sin(a)) for a in np.linspace(0.02, math.pi - 0.02, 17)]
    m = m + tube(chain, [0.022 if i % 2 else 0.030 for i in range(17)], 6, "gold")
    m = m + sculpt([(ball((0, 0.93, -0.43), (0.085, 0.095, 0.03)), "gold", 0), (ball((0, 0.93, -0.46), (0.045, 0.05, 0.02)), "red", 0)], 0.014, 90)
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.36, 1.36, 0), (0.17, 0.11, 0.19)), "robe", 0)], 0.024, 90)
        m = m + tatters(1.40, 0.10, 0.12, 9, 0.12, 0.03, ["gold", "gold"], 20 + d, 0.08).moved((d * 0.40, 0, 0))
    return m


def head_5():
    """Powder, a wig in rolls, and a face that has already made up its mind."""
    parts = [
        (ball((0, 0.40, -0.02), (0.235, 0.36, 0.20)), "white", 0),
        (ball((0, 0.06, -0.13), (0.115, 0.115, 0.10)), "white", 0.07),
        (path(curve([(0, 0.48, -0.20), (0, 0.40, -0.30), (0, 0.27, -0.36), (0, 0.24, -0.27)], 4), [0.035] * 4 + [0.055] * 5 + [0.04] * 4), "white", 0.03),
    ]
    for d in (-1, 1):
        parts += [
            (path(curve([(d * 0.02, 0.515, -0.235), (d * 0.12, 0.60, -0.205), (d * 0.215, 0.625, -0.12)], 4), [0.036] * 5 + [0.022] * 4), "ink", 0.012),
            (ball((d * 0.145, 0.29, -0.165), (0.060, 0.050, 0.05)), "cheek", 0.03),
            (path(curve([(d * 0.075, 0.27, -0.24), (d * 0.12, 0.17, -0.215), (d * 0.125, 0.09, -0.18)], 4), 0.014), "white", 0.012),
        ]
    eyes(parts, 0.100, 0.468, -0.205, (0.060, 0.034, 0.09), 18)
    parts += [(path(curve([(-0.10, 0.115, -0.195), (0, 0.165, -0.232), (0.10, 0.115, -0.195)], 5), 0.021), "lip", 0.008), (path(curve([(-0.085, 0.120, -0.215), (0, 0.166, -0.250), (0.085, 0.120, -0.215)], 5), 0.0085), "ink", 0.004, "cut")]

    def paint(p, n, mat):
        # A beauty spot, where a judge would have one.
        mat[(mat == "white") & (np.hypot(p[:, 0] - 0.13, p[:, 1] - 0.20) < 0.018) & (p[:, 2] < -0.05)] = "ink"
    m = sculpt(parts, 0.013, 900, paint, 50)
    # The wig.
    wig = [(ball((0, 0.62, 0.05), (0.285, 0.26, 0.27)), "lace", 0), (ball((0, 0.40, 0.13), (0.29, 0.40, 0.17)), "lace", 0.05), (ball((0, 0.40, -0.25), (0.20, 0.30, 0.24)), "lace", 0.02, "cut")]
    m = m + sculpt(wig, 0.022, 420, smooth=40, rough=lambda p: 0.010 * np.sin(p[..., 1] * 70 + 3 * np.sin(p[..., 0] * 9)))
    for d in (-1, 1):
        for i in range(5):
            y = 0.56 - i * 0.135
            x = 0.285 + 0.020 * i
            m = m + tube([(d * x, y, -0.12), (d * (x + 0.012), y - 0.01, 0.10)], [0.066, 0.066], 9, lambda a, b: "lace", smooth=60)
            m = m + sculpt([(hoop((d * x, y, -0.122), 0.036, 0.012, turn(x=90)), "seam", 0)], 0.009, 60)
    # A small hat on top.
    hat = lathe([(0, 0.20), (0.025, 0.20), (0.03, 0.125), (0.07, 0.125), (0.07, 0.13), (0.27, 0.15), (0.28, 0.13)], 14, ["robe", "robe", "red", "red", "robe", "robe"], smooth=25)
    return m + hat.moved((0.03, 0.85, 0.0), turn(z=-7, x=-5))


def named(m, names):
    """The same, with some materials changed for others."""
    m.mat = [names.get(q, q) for q in m.mat]
    m.pieces = [q and [(b, names.get(k, k)) for b, k in q] for q in m.pieces]
    return m


def arm_5():
    return named(arm(2), {"cloth0": "robe", "cloth1": "robe", "cloth2": "robe", "trim": "lace", "skin": "glove"})


def hold_5():
    """What they hold up. A nought."""
    at = v(0.15, -0.78, -0.27)
    m = tube([at + v(0, 0.16, 0.10), at + v(0, -0.16, -0.10), at + v(0, -0.42, -0.26)], [0.020, 0.020, 0.016], 7, "wood")
    way = turn(x=122)
    disc = lathe([(-0.018, 0.0), (-0.018, 0.235), (0.018, 0.235), (0.018, 0.0)], 18, ["lace", "gold", "lace"], smooth=25)
    c = at + v(0, -0.62, -0.385)
    m = m + disc.moved(c, way)
    for s in (-1, 1):
        o = [(math.cos(a) * 0.075, s * 0.022, math.sin(a) * 0.125) for a in np.arange(19) / 18 * TAU]
        m = m + tube(o, 0.024, 5, "ink", caps=False).moved(c, way)
    return m


def sign(what):
    """What a judge brings down to the street: a painted board on a pole, and on both sides what isn't allowed.
    It hangs from the hand like the nought does, and out from the hand is up."""
    at = v(0.15, -0.78, -0.27)
    way = turn(x=122)
    out = way @ v(0, 0, 1)
    m = tube([at - out * 0.42, at + out * 0.10, at + out * 0.72], [0.026, 0.024, 0.022], 7, "wood") + ring(0, 0.03, 0.03, 0.012, "gold", 10).moved(at + out * 0.52, way @ turn(x=90))
    frame = {"still": "ribbon", "ground": "satin", "second": "velvet"}[what]
    d = lathe([(-0.030, 0.0), (-0.030, 0.36), (-0.045, 0.375), (-0.045, 0.43), (0.0, 0.455), (0.045, 0.43), (0.045, 0.375), (0.030, 0.36), (0.030, 0.0)], 28, ["lace", frame, frame, frame, frame, frame, frame, "lace"], smooth=30)
    for i in range(14):
        a = i / 14 * TAU
        d = d + sculpt([(ball((math.cos(a) * 0.445, 0, math.sin(a) * 0.445), (0.050, 0.046, 0.050)), "gold", 0)], 0.017, 46)
    if what == "still":
        strokes = [([(0, 0.10), (0, -0.05)], 0.046), ([(-0.030, -0.04), (-0.034, -0.24)], 0.026), ([(0.030, -0.04), (0.034, -0.24)], 0.026), ([(-0.045, 0.10), (-0.090, 0.0), (-0.092, -0.09)], 0.021), ([(0.045, 0.10), (0.090, 0.0), (0.092, -0.09)], 0.021), ([(0, 0.185), (0, 0.186)], 0.058)]
    elif what == "ground":
        strokes = [([(-0.25, -0.13), (0.25, -0.13)], 0.024), ([(-0.055, 0.22), (-0.050, 0.02), (-0.045, -0.055)], 0.046), ([(-0.045, -0.060), (0.095, -0.072)], 0.040)] + [([(x, -0.15), (x - 0.05, -0.215)], 0.013) for x in (-0.15, -0.03, 0.09, 0.21)]
    else:
        strokes = [(curve([(-0.115, 0.105, 0), (-0.045, 0.205, 0), (0.075, 0.185, 0), (0.095, 0.070, 0), (-0.010, -0.075, 0), (-0.120, -0.195, 0)], 4), 0.033), ([(-0.120, -0.200), (0.130, -0.200)], 0.033)]
    for s in (-1, 1):
        place = lambda q, h: v(-s * q[0], s * h, q[1])
        for line, fat in strokes:
            d = d + tube([place(q, 0.031) for q in line], fat, 6, "ink", flat=0.35 if len(line) == 2 and abs(line[0][0] - line[1][0]) < 0.001 and abs(line[0][1] - line[1][1]) < 0.01 else 1.0)
        d = d + tube([place((math.cos(a) * 0.305, math.sin(a) * 0.305), 0.036) for a in np.arange(29) / 28 * TAU], 0.030, 5, "red", caps=False)
        d = d + tube([place((-0.215, 0.215), 0.050), place((0.215, -0.215), 0.050)], 0.028, 5, "red")
    return m + d.moved(at + out * 1.10, way)


def bad_mark():
    """A sheet somebody was very angry with."""
    r = random.Random(3)
    bump = [[r.uniform(-0.045, 0.045) for _ in range(6)] for _ in range(8)]

    def f(u, w, side=1):
        i, j = min(int(w * 7), 6), min(int(u * 5), 4)
        x, y = (u - 0.5) * 0.52, (w - 0.5) * 0.68
        return (x, y, bump[int(round(w * 7))][int(round(u * 5))] + 0.55 * x * x - 0.10 * y + 0.004 * side)
    m = sheet(f, 5, 7, "lace", smooth=12) + sheet(lambda u, w: f(1 - u, w, -1), 5, 7, "lace", smooth=12)
    for s in (-1, 1):
        o = [(math.cos(a) * 0.105, 0.03 + math.sin(a) * 0.165, s * 0.040 + 0.55 * (math.cos(a) * 0.105) ** 2) for a in np.arange(19) / 18 * TAU]
        m = m + tube(o, 0.024, 5, "red", caps=False) + tube([(-0.15, -0.22, s * 0.045), (0.02, -0.235, s * 0.040), (0.16, -0.205, s * 0.045)], 0.012, 4, "red")
    return m


# ---------- the King ----------

def ermine(p, seed=0):
    return "ink" if math.sin(p[0] * 17 + seed) * math.sin(p[1] * 19 + 1) * math.sin(p[2] * 15 + 2) > 0.55 else "lace"


def body_6():
    """Momo, who eats for everybody."""
    m = robe([(0.02, 0.78, 0.66), (0.3, 0.76, 0.66), (0.65, 0.74, 0.68), (0.95, 0.68, 0.64), (1.2, 0.60, 0.50), (1.4, 0.46, 0.34), (1.54, 0.22, 0.20)], 4, 10, 0.05, lambda u, w: "gold" if w < 0.08 else ("velvet" if 0.62 < u < 0.88 or int(u * 20) % 2 else "robe2"), 0.02)
    # A belly with buttons.
    m = m + sculpt([(ball((0, 0.78, -0.26), (0.50, 0.44, 0.46)), "velvet", 0)], 0.04, 420, smooth=60)
    for i in range(4):
        y = 1.05 - i * 0.17
        z = -0.26 - 0.46 * math.sqrt(max(0, 1 - ((y - 0.78) / 0.44) ** 2)) - 0.005
        m = m + sculpt([(ball((0, y, z), (0.045, 0.045, 0.025)), "gold", 0)], 0.012, 50)
    m = m + ring(0.55, 0.60, 0.64, 0.045, "gold", 30)
    # The ermine: a collar, and two bands down to the floor.
    fur = sculpt([(hoop((0, 1.36, 0.0), (0.40, 0.30), 0.12), "lace", 0)], 0.030, 700, rough=lambda p: 0.012 * np.sin(p[..., 0] * 60) * np.sin(p[..., 1] * 50) * np.sin(p[..., 2] * 55), smooth=50,
                 paint=lambda p, n, mat: mat.__setitem__((np.sin(p[:, 0] * 17) * np.sin(p[:, 1] * 19 + 1) * np.sin(p[:, 2] * 15 + 2) > 0.42), "ink"))
    m = m + fur
    for d in (-1, 1):
        band = curve([(d * 0.33, 1.32, -0.26), (d * 0.50, 1.05, -0.42), (d * 0.60, 0.70, -0.44), (d * 0.62, 0.30, -0.44), (d * 0.63, 0.03, -0.44)], 4)
        m = m + tube(band, 0.085, 7, lambda a, b, d=d: "ink" if (int(b * 22) * 3 + int(a * 7)) % 9 == 0 else "lace", flat=0.8)
    # His chain.
    chain = [(math.cos(a) * 0.36, 1.30 - 0.34 * math.sin(a), -0.32 - 0.36 * math.sin(a)) for a in np.linspace(0.05, math.pi - 0.05, 19)]
    m = m + tube(chain, [0.026 if i % 2 else 0.038 for i in range(19)], 6, "gold")
    return m + flower((0, 0.95, -0.72), 0.10, "gold", "red")


def head_6():
    """A mask that has been laughing since the first night. The mouth goes on inside."""
    zs = lambda x: -0.235 + 0.6 * x * x
    line = [(x, 0.10 + 2.6 * x * x, zs(x)) for x in np.linspace(-0.24, 0.24, 15)]
    fat = [0.012 + 0.075 * (1 - (q[0] / 0.25) ** 2) for q in line]
    parts = [
        (ball((0, 0.36, 0.0), (0.36, 0.36, 0.24)), "skin", 0),
        (ball((0, 0.02, -0.08), (0.27, 0.17, 0.17)), "skin", 0.10),
        (path(line, [f + 0.030 for f in fat]), "red", 0.02),
        (ball((0, 0.34, -0.28), (0.085, 0.080, 0.095)), "nose", 0.02),
    ]
    for d in (-1, 1):
        parts += [
            (ball((d * 0.23, 0.31, -0.16), (0.115, 0.095, 0.10)), "cheek", 0.03),
            (path(curve([(d * 0.04, 0.52, -0.245), (d * 0.14, 0.61, -0.215), (d * 0.29, 0.52, -0.12)], 4), [0.042] * 5 + [0.030] * 4), "gold", 0.014),
            # A moustache with ends that point up.
            (path(curve([(d * 0.02, 0.235, -0.285), (d * 0.15, 0.20, -0.27), (d * 0.29, 0.26, -0.20), (d * 0.36, 0.38, -0.17)], 5), [0.040] * 6 + [0.030] * 6 + [0.012] * 4), "ink", 0.01),
        ]
    eyes(parts, 0.128, 0.445, -0.225, (0.075, 0.048, 0.10), 10)
    parts += [(path([(q[0], q[1], q[2] - 0.035) for q in line], fat), "ink", 0.01, "cut"), (ball((0, 0.10, -0.12), (0.10, 0.06, 0.06)), "ember", 0)]
    m = sculpt(parts, 0.0145, 1100, None, 50)
    for i in range(10):
        for up in (True, False):
            x = -0.165 + i * 0.0366
            f = 0.075 * (1 - (x / 0.25) ** 2)
            m = m + block((x, 0.10 + 2.6 * x * x + (f * 0.72 if up else -f * 0.72), zs(x) - 0.005), (0.031, f * 0.62 + 0.012, 0.030), "gold" if (i * 3 + up) % 7 == 0 else "teeth", turn(y=-60 * x, z=52 * x), 0.006)
    # The beard, in curls.
    r = random.Random(8)
    for i in range(15):
        a = math.pi * (1.0 + (i + 0.5) / 15)
        top = v(math.cos(a) * 0.27, 0.02 + 0.13 * abs(math.cos(a)), -0.10 + math.sin(a) * 0.10)
        tip = top + v(math.cos(a) * 0.06 + r.uniform(-0.02, 0.02), -0.24 - r.uniform(0, 0.12) * abs(math.sin(a)), -0.05)
        m = m + tube([top, (top + tip) / 2 + v(r.uniform(-0.04, 0.04), 0, -0.06), tip, tip + v(0.03, 0.03, -0.03)], [0.060, 0.055, 0.030, 0.008], 6, "ink" if i % 2 else "robe", caps=False)
    m = m + hood(0.29, 0.36, 0.42)
    # The crown.
    base = 0.64
    m = m + lathe([(0, 0.275), (0.09, 0.285), (0.10, 0.275), (0.10, 0.24)], 20, ["gold", "gold", "gold"], smooth=25).moved((0, base, 0.01), turn(x=-6))
    for i in range(9):
        a = i / 9 * TAU - math.pi / 2
        c, s = math.cos(a), math.sin(a)
        at = v(c * 0.278, base + 0.08 - s * 0.03, 0.01 + s * 0.278)
        side = v(-s, 0, c) * 0.095
        tall = 0.30 if i == 0 else (0.22 if i % 2 else 0.17)
        m = m + hull([at - side, at + side, at - side * 0.5 + v(c * 0.02, 0.10, s * 0.02), at + side * 0.5 + v(c * 0.02, 0.10, s * 0.02), at + v(c * 0.05, tall, s * 0.05), at + v(c * 0.035, 0.04, s * 0.035)], "gold")
        m = m + sculpt([(ball(at + v(c * 0.055, tall + 0.02, s * 0.055), 0.028), "red" if i % 2 == 0 else "ribbon", 0)], 0.011, 40)
        m = m + sculpt([(ball(at + v(c * 0.012, -0.02, s * 0.012), (0.026, 0.030, 0.026)), "ribbon" if i % 2 == 0 else "red", 0)], 0.011, 40)
    return m


def arm_6():
    m = arm(1)
    return m + sculpt([(hoop((0.185, -0.61, -0.175), 0.075, 0.055, turn(x=32, z=12)), "lace", 0)], 0.022, 160)


def hold_6():
    """His staff. It is a spit, with what is left of supper on it."""
    at = v(0.165, -0.76, -0.26)
    way = turn(x=-78)
    m = tube([(0, -0.70, 0), (0, 1.05, 0)], [0.028, 0.028], 8, "gold")
    m = m + lathe([(1.0, 0.03), (1.05, 0.085), (1.12, 0.10), (1.20, 0.07), (1.24, 0.02)], 10, "gold", smooth=30)
    m = m + head_2().moved((0, 1.18, 0), None, 0.42)
    return m.moved(at, way)


# ---------- the Gentleman ----------

def body_7():
    """A coat with a small person under it, who carries all of this through the streets. The coat is far too long."""
    def cloth(u, w):
        # Open in front, over a striped waistcoat.
        front = 0.68 < u < 0.82
        return "gold" if w < 0.05 else (("lace" if int(u * 60) % 2 else "satin") if front and w > 0.42 else ("robe2" if front else "velvet"))
    m = robe([(0.04, 0.40, 0.36), (0.30, 0.37, 0.33), (0.62, 0.32, 0.27), (0.86, 0.27, 0.21), (1.06, 0.31, 0.22), (1.30, 0.36, 0.22), (1.44, 0.30, 0.19), (1.52, 0.14, 0.13)], 4, 9, 0.035, cloth, 0.03)
    # Lapels, and buttons as big as plates.
    for d in (-1, 1):
        m = m + hull([v(d * 0.045, 1.42, -0.215), v(d * 0.24, 1.44, -0.17), v(d * 0.27, 1.20, -0.225), v(d * 0.10, 0.88, -0.235), v(d * 0.06, 0.90, -0.265), v(d * 0.20, 1.22, -0.275)], "ink")
        for y in (0.80, 0.62):
            m = m + sculpt([(ball((d * 0.15, y, -0.225 - (0.80 - y) * 0.22), (0.042, 0.042, 0.022)), "gold", 0)], 0.012, 50)
        # Shoulders with fringes.
        m = m + sculpt([(ball((d * 0.35, 1.43, 0), (0.15, 0.055, 0.15)), "gold", 0)], 0.018, 140)
        for i in range(9):
            a = i / 9 * TAU
            p = v(d * 0.35 + math.cos(a) * 0.14, 1.42, math.sin(a) * 0.14)
            m = m + tube([p, p + v(0, -0.10, 0)], 0.017, 5, "trimmed")
    # A cravat, and what he has in his buttonhole.
    m = m + sculpt([(ball((0, 1.44, -0.18), (0.10, 0.07, 0.07)), "lace", 0), (ball((-0.03, 1.32, -0.235), (0.075, 0.11, 0.04)), "lace", 0.03), (ball((0.05, 1.27, -0.235), (0.06, 0.12, 0.035)), "lace", 0.03)], 0.016, 260, smooth=60)
    return m + flower((-0.235, 1.30, -0.27), 0.085, "red", "gold") + legs(0.13)


def head_7():
    """Papier-mache, long and pale, and half asleep. A hat that is too small, and a moustache that isn't."""
    zs = lambda x: -0.215 + 0.9 * x * x
    parts = [
        (ball((0, 0.36, 0.0), (0.235, 0.36, 0.225)), "white", 0),
        (ball((0, 0.06, -0.05), (0.16, 0.19, 0.17)), "white", 0.09),
        (path(curve([(0, 0.46, -0.21), (0, 0.32, -0.31), (0, 0.23, -0.35), (0, 0.20, -0.27)], 4), [0.038] * 4 + [0.052] * 5 + [0.045] * 4), "cheek", 0.03),
        (path([(x, 0.055 - 0.4 * x * x, zs(x) + 0.012) for x in np.linspace(-0.085, 0.085, 9)], 0.024), "red", 0.01),
    ]
    for d in (-1, 1):
        parts += [
            (ball((d * 0.145, 0.24, -0.145), (0.070, 0.060, 0.055)), "red", 0.03),
            # Heavy lids over what looks out from under them.
            (ball((d * 0.105, 0.405, -0.195), (0.072, 0.052, 0.050)), "white", 0.01),
            (path(curve([(d * 0.03, 0.50, -0.215), (d * 0.11, 0.575, -0.195), (d * 0.20, 0.53, -0.125)], 4), [0.020] * 5 + [0.013] * 4), "ink", 0.008),
            (path(curve([(d * 0.015, 0.155, -0.275), (d * 0.12, 0.115, -0.275), (d * 0.26, 0.135, -0.20), (d * 0.335, 0.23, -0.17), (d * 0.29, 0.30, -0.17), (d * 0.245, 0.25, -0.18)], 5), [0.036] * 7 + [0.030] * 8 + [0.018] * 6 + [0.010] * 5), "ink", 0.01),
            (ball((d * 0.238, 0.33, 0.01), (0.035, 0.075, 0.045)), "white", 0.02),
        ]
    m = sculpt(parts, 0.0135, 1100, None, 50)
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.105, 0.378, -0.238), (0.044, 0.014, 0.014)), "ink", 0)], 0.008, 40) + sculpt([(ball((d * 0.095, 0.377, -0.250), (0.013, 0.009, 0.008)), "eye", 0)], 0.006, 24)
    # A crack where he once met a door.
    m = m + tube([(0.07, 0.68, -0.135), (0.10, 0.62, -0.165), (0.075, 0.57, -0.195), (0.12, 0.51, -0.198)], 0.0065, 4, "seam")
    hat = lathe([(0.0, 0.0), (0.0, 0.325), (0.022, 0.340), (0.040, 0.315), (0.030, 0.205), (0.10, 0.205), (0.20, 0.185), (0.265, 0.125), (0.285, 0.0)], 20, ["robe", "robe", "robe", "red", "red", "robe", "robe", "robe"], smooth=40)
    m = m + hat.moved((0.03, 0.645, 0.01), turn(z=-9, x=-3))
    # A feather, for the evening.
    q = curve([(0.23, 0.68, 0.02), (0.31, 0.86, 0.05), (0.27, 1.04, 0.12), (0.12, 1.12, 0.18)], 5)
    n = len(q)
    m = m + tube(q, [0.012 + 0.050 * math.sin(math.pi * (i / (n - 1)) ** 0.7) for i in range(n)], 6, "trimmed", flat=0.35)
    return m + tube([(0, -0.10, 0.0), (0, 0.02, -0.01)], [0.12, 0.13], 10, "lace")


def arm_7():
    """They reach nearly to the ground, and swing with every step."""
    m = named(arm(2), {"cloth0": "velvet", "cloth1": "velvet", "cloth2": "robe2", "trim": "gold", "skin": "lace", "glove": "lace"})
    m.pos[:, 1] *= 1.42
    return m


# ---------- the Stilt Walker ----------

def body_8():
    """A short jacket of diamonds, and a ruff as wide as the shoulders. The legs are pieces of their own."""
    def cloth(u, w):
        if w < 0.10:
            return "trim"
        a, b = u * 14, w * 5.2
        return "lace" if (int(math.floor(a + b)) + int(math.floor(a - b))) % 2 else ("velvet" if int(u * 7) % 2 else "robe2")
    m = robe([(0.66, 0.27, 0.22), (0.78, 0.245, 0.20), (0.95, 0.19, 0.155), (1.10, 0.20, 0.155), (1.25, 0.26, 0.17), (1.40, 0.27, 0.17), (1.50, 0.13, 0.12)], 5, 5, 0.03, cloth, 0.02, 42)
    # The top of the trousers, tied with a rope.
    m = m + sculpt([(ball((0, 0.76, 0), (0.215, 0.13, 0.165)), "robe2", 0)], 0.026, 160) + rope(0.90, 0.215, 0.180, 4)
    # Two tails down the back.
    for d in (-1, 1):
        m = m + tube(curve([(d * 0.09, 0.92, 0.17), (d * 0.13, 0.66, 0.26), (d * 0.17, 0.28, 0.27), (d * 0.19, -0.02, 0.22)], 4), [0.085] * 5 + [0.095] * 5 + [0.060, 0.045, 0.012], 6, "velvet", flat=0.35)
        m = m + sculpt([(ball((d * 0.30, 1.38, 0), (0.125, 0.115, 0.125)), "robe2", 0)], 0.022, 130)
    for i in range(3):
        m = m + sculpt([(ball((0, 1.30 - i * 0.13, -0.180 + 0.010 * i), (0.030, 0.030, 0.018)), "gold", 0)], 0.010, 40)

    # The ruff, in deep folds.
    def ruff(u, w):
        a = u * TAU
        r = 0.115 + w * 0.255
        return (math.cos(a) * r, 1.475 + 0.045 * w + 0.052 * math.sin(u * TAU * 15) * min(1.0, w * 1.6), math.sin(a) * r * 0.92)
    return m + sheet(ruff, 90, 3, lambda u, w: "trim" if w > 0.8 else "lace", wrap=True, smooth=25) + sheet(lambda u, w: v(*ruff(-u, w)) - v(0, 0.014, 0), 90, 3, "lace", wrap=True, smooth=25)


def leg_8():
    """From the hip down to the street: far too much trouser, and at the end of it a piece of wood."""
    r = random.Random(11)
    line = [(0, 0.04, 0), (0.005, -0.30, -0.012), (0.012, -0.72, -0.020), (0.010, -1.10, 0.0), (0.012, -1.50, 0.004), (0.016, -1.88, 0.0), (0.018, -2.16, 0.0)]
    m = tube(curve(line, 3), [0.118, 0.117, 0.114, 0.110, 0.107, 0.104, 0.101, 0.099, 0.098, 0.097, 0.098, 0.100, 0.104, 0.110, 0.118, 0.128, 0.140, 0.152, 0.160][:len(curve(line, 3))], 12,
             lambda a, b: "trim" if b > 0.955 else ("lace" if int(a * 12) % 2 else "robe2"), caps=False, smooth=30)
    m.pos[-12:] += np.array([[r.uniform(-0.02, 0.02), r.uniform(-0.07, 0.03), r.uniform(-0.02, 0.02)] for _ in range(12)])
    # Where the real foot is tied to the wood.
    m = m + ring(-1.36, 0.105, 0.105, 0.020, "rope", 14) + ring(-1.31, 0.104, 0.104, 0.017, "rope", 14)
    for i in range(3):
        a = -math.pi / 2 + (i - 1) * 0.75
        c = v(math.cos(a) * 0.125 + 0.01, -1.42, math.sin(a) * 0.125)
        m = m + sculpt([(ball(c, 0.034), "brass", 0), (box(c + v(0, -0.028, 0), (0.035, 0.014, 0.005)), "ink", 0, "cut")], 0.008, 60)
    # A patch, sewn on in a hurry.
    m = m + block((0.012, -0.66, -0.122), (0.115, 0.135, 0.012), "cloth0", turn(z=9), 0.005)
    m = m + tube([(0.018, -2.02, 0), (0.018, -2.30, 0), (0.018, -2.56, 0)], [0.046, 0.041, 0.037], 8, "wood")
    m = m + ring(-2.47, 0.043, 0.043, 0.012, "iron", 12)
    return m + block((0.018, -2.572, -0.012), (0.110, 0.050, 0.165), "wood", bevel=0.014)


def head_8():
    """The moon, bent over by its own nose, and very pleased to look down on somebody. Candles burn on top."""
    back = curve([(0, -0.02, -0.33), (0, 0.045, -0.17), (0, 0.22, -0.035), (0, 0.44, -0.005), (0, 0.66, -0.055), (0, 0.84, -0.20), (0, 0.90, -0.40)], 4)
    n = len(back)
    fat = [0.028 + 0.195 * math.sin(math.pi * i / (n - 1)) ** 0.85 for i in range(n)]
    grin_z = lambda x: -0.222 + 0.95 * x * x
    line = [(x, 0.185 + 2.3 * x * x, grin_z(x)) for x in np.linspace(-0.135, 0.135, 11)]
    wide = [0.010 + 0.027 * (1 - (q[0] / 0.14) ** 2) for q in line]
    parts = [
        (path(back, fat), "skin", 0),
        (ball((0, 0.41, -0.045), (0.315, 0.285, 0.185)), "skin", 0.07),
        (path(line, [w + 0.017 for w in wide]), "lip", 0.012),
        (path(curve([(0, 0.52, -0.19), (0, 0.41, -0.29), (0, 0.30, -0.385), (0, 0.245, -0.375)], 4), [0.030] * 3 + [0.040] * 4 + [0.046] * 3 + [0.034] * 3), "nose", 0.03),
    ]
    for d in (-1, 1):
        parts += [
            (ball((d * 0.195, 0.315, -0.165), (0.075, 0.068, 0.050)), "cheek", 0.025),
            (path(curve([(d * 0.035, 0.535, -0.235), (d * 0.125, 0.610, -0.200), (d * 0.235, 0.545, -0.125)], 4), [0.021] * 5 + [0.013] * 4), "brow", 0.01),
        ]
    eyes(parts, 0.115, 0.450, -0.205, (0.060, 0.043, 0.07), 14)
    parts += [(path([(q[0], q[1], q[2] - 0.022) for q in line], wide), "ink", 0.006, "cut")]
    m = sculpt(parts, 0.0125, 1500, None, 50)
    for i in range(7):
        x = -0.096 + i * 0.032
        k = 0.027 * (1 - (x / 0.14) ** 2)
        m = m + block((x, 0.185 + 2.3 * x * x + k * 0.55, grin_z(x) - 0.004), (0.025, k * 0.95 + 0.006, 0.020), "gold" if i == 4 else "teeth", turn(y=-60 * x, z=50 * x), 0.004)
    # Craters, and a crack.
    for x, y, z, k in ((0.10, 0.70, -0.215, 0.026), (-0.075, 0.76, -0.275, 0.020), (-0.13, 0.64, -0.16, 0.017)):
        m = m + sculpt([(hoop((x, y, z), k, 0.007, turn(x=62, z=-x * 200)), "seam", 0)], 0.007, 60)
    # A cap over the back of it, down to the collar.
    m = m + sculpt([(ball((0, 0.42, 0.115), (0.265, 0.33, 0.150)), "velvet", 0), (ball((0, 0.08, 0.06), (0.135, 0.16, 0.115)), "velvet", 0.06), (stick((0, 0.02, 0.03), (0, -0.10, 0.0), 0.095, 0.10), "velvet", 0.04)], 0.022, 420, smooth=50)
    # A bell on the tip of the horn.
    m = m + tube([(0, 0.895, -0.41), (0, 0.85, -0.445), (0, 0.80, -0.445)], 0.007, 5, "rope") + sculpt([(ball((0, 0.765, -0.445), 0.040), "brass", 0), (box((0, 0.735, -0.445), (0.045, 0.014, 0.006)), "ink", 0, "cut")], 0.009, 90)
    # Three candles in their own wax.
    m = m + sculpt([(ball((0, 0.80, 0.02), (0.150, 0.045, 0.085), turn(x=22)), "wax", 0)] + [(stick((x, 0.80, z), (x * 1.15, 0.80 - l, z + 0.03 * s), 0.022, 0.013), "wax", 0.02) for x, z, l, s in ((-0.12, 0.01, 0.17, 1), (0.125, 0.03, 0.12, 1), (0.05, 0.09, 0.20, 1), (-0.05, 0.10, 0.13, 1))], 0.015, 260)
    for x, tall in ((-0.085, 0.15), (0.0, 0.22), (0.085, 0.11)):
        top = v(x, 0.82 + tall, 0.02)
        m = m + tube([(x, 0.79, 0.02), top], [0.033, 0.029], 8, "wax") + tube([top, top + v(0, 0.018, 0)], 0.005, 4, "ink")
        m = m + tube([top + v(0, 0.012, 0), top + v(0, 0.040, 0), top + v(0.004, 0.070, 0), top + v(0.0, 0.110, 0.004)], [0.008, 0.021, 0.015, 0.001], 6, "glow", caps=False)
    return m


def arm_8():
    m = named(arm(2), {"cloth0": "velvet", "cloth1": "velvet", "cloth2": "robe2", "trim": "trimmed", "skin": "lace", "glove": "lace"})
    m.pos[:, 1] *= 1.38
    m.pos[:, [0, 2]] *= 0.90
    return m


def hold_8():
    """An umbrella for dancing frevo, closed. Somebody gave it a point of iron."""
    colours = ["red", "trimmed", "leaf", "cloth2"]
    m = tube([(0, 0.34, 0), (0, -1.24, 0)], [0.013, 0.013], 7, "wood")
    m = m + tube(curve([(0, 0.32, 0), (0, 0.42, 0.0), (0, 0.45, 0.05), (0, 0.41, 0.095), (0, 0.36, 0.10)], 4), 0.017, 6, "wood")

    def fold(u, w):
        a = u * TAU
        h = -0.12 - 0.84 * w
        r = (0.105 - 0.075 * w) * (1 + 0.28 * math.sin(u * TAU * 8 + w * 2.5)) * (0.55 + 0.45 * min(1.0, w * 7))
        return (math.cos(a) * r, h + (0.025 * math.sin(u * TAU * 8) if w == 0 else 0), math.sin(a) * r)
    m = m + outward(sheet(fold, 48, 8, lambda u, w: "lace" if w < 0.09 else colours[int(u * 8) % 4], wrap=True, smooth=28))
    m = m + ring(-0.42, 0.088, 0.088, 0.011, "rope", 14)
    m = m + lathe([(-1.42, 0.0), (-1.18, 0.017), (-0.98, 0.030), (-0.93, 0.034), (-0.92, 0.0)], 8, "steel", smooth=30)
    return m.moved((0.137, -1.075, -0.245), turn(x=-16))


# ---------- things ----------

def drum(r, high, shell, rim="gold", skin="lace", n=20):
    m = lathe([(0, r), (high, r)], n, lambda a, b: shell[int(a * n) // 2 % 2], smooth=40)
    m = m + lathe([(high - 0.005, 0.0), (high + 0.012, r * 0.55), (high + 0.012, r * 0.97)], n, skin, smooth=40)
    m = m + lathe([(0.005, r * 0.97), (-0.012, 0.0)], n, skin, smooth=40)
    for y in (0.03, high - 0.03):
        m = m + ring(y, r + 0.012, r + 0.012, 0.030, rim, n)
    # The cord, up and down.
    p = []
    for i in range(n + 1):
        a = i / n * TAU
        p.append((math.cos(a) * (r + 0.02), 0.05 if i % 2 else high - 0.05, math.sin(a) * (r + 0.02)))
    return m + tube(p, 0.012, 4, "rope", caps=False)


def wheel(r, n=10):
    m = sculpt([(hoop((0, 0, 0), r - 0.05, 0.05, turn(z=90)), "wood", 0)], 0.030, 420, smooth=40) + tube([(-0.09, 0, 0), (0.09, 0, 0)], 0.085, 9, "iron")
    for i in range(n):
        a = i / n * TAU
        m = m + tube([(0, 0, 0), (0, math.cos(a) * (r - 0.06), math.sin(a) * (r - 0.06))], 0.026, 5, "cloth1" if i % 2 else "trim")
    return m


def drum_cart():
    """It drives by itself. The sticks do too."""
    m = block((0, 0.62, 0.05), (1.45, 0.14, 1.9), "wood", bevel=0.02)
    for i in range(7):
        m = m + block((0, 0.70, -0.80 + i * 0.28), (1.50, 0.035, 0.24), "wood", turn(y=(i % 3 - 1) * 0.8), 0.008)
    for d in (-1, 1):
        m = m + wheel(0.60).moved((d * 0.86, 0.60, 0.10), turn(x=11 * d))
        m = m + block((d * 0.74, 0.86, 0.05), (0.07, 0.30, 1.9), "cloth0", bevel=0.015)
        for i in range(5):
            m = m + hull([v(d * 0.79, 0.98, -0.74 + i * 0.36), v(d * 0.79, 0.98, -0.50 + i * 0.36), v(d * 0.80, 0.74, -0.62 + i * 0.36), v(d * 0.775, 0.90, -0.62 + i * 0.36)], ["trim", "cloth2", "nose"][i % 3])
    m = m + tube([(-0.95, 0.60, 0.10), (0.95, 0.60, 0.10)], 0.045, 7, "iron")
    # The big one looks forward, and it has a face.
    big = drum(0.66, 0.62, ["cloth0", "cloth1"], "gold", "lace", 24).moved((0, 1.45, -0.18), turn(x=-90))
    m = m + big
    f = sculpt([(ball((d * 0.22, 1.62, -0.815), (0.13, 0.10, 0.03), turn(z=d * 18)), "ink", 0) for d in (-1, 1)] + [(path(curve([(-0.40, 1.30, -0.815), (-0.2, 1.12, -0.82), (0, 1.07, -0.82), (0.2, 1.12, -0.82), (0.40, 1.30, -0.815)], 4), [0.012] + [0.05] * 15 + [0.012]), "ink", 0)], 0.018, 500)
    m = m + f
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.20, 1.61, -0.845), 0.034), "eye", 0)], 0.012, 40)
    for i in range(8):
        x = -0.30 + i * 0.086
        m = m + block((x, 1.105 + 1.0 * x * x, -0.852), (0.055, 0.062, 0.02), "teeth", turn(z=50 * x), 0.005)
    for d in (-1, 1):
        m = m + drum(0.27, 0.34, ["cloth2", "trim"], "gold").moved((d * 0.36, 1.36, 0.62), turn(x=14, z=d * -8))
        m = m + tube([(d * 0.36, 0.72, 0.66), (d * 0.36, 1.38, 0.64)], 0.030, 6, "iron")
        # Sticks in the air.
        m = m + tube([(d * 0.60, 2.16, -0.30), (d * 0.30, 1.98, -0.74)], [0.024, 0.030], 6, "wood") + sculpt([(ball((d * 0.28, 1.97, -0.77), 0.065), "lace", 0)], 0.02, 70)
    m = m + tube([(0, 0.72, 0.86), (0, 1.98, 0.86)], 0.024, 6, "iron")
    m = m + lathe([(0, 0.02), (0.015, 0.10), (0.03, 0.12), (-0.02, 0.33), (-0.035, 0.33), (0.0, 0.04)], 16, "brass", smooth=35).moved((0, 1.98, 0.86), turn(x=12, z=8))
    return m + tatters(0.62, 0.72, 0.90, 26, 0.20, 0.06, ["trim", "cloth1", "nose"], 4, 0.03)


def barrel():
    """The Entrudo: staves, water, wax, and a grudge."""
    n = 22
    out = [(0.0, 0.92), (0.45, 1.08), (1.35, 1.17), (2.2, 1.07), (2.62, 0.95)]
    r = random.Random(6)
    tone = [r.choice(["wood", "stave", "wood", "stave2"]) for _ in range(n)]
    m = lathe(out + [(2.62, 0.86), (2.40, 0.86)], n, lambda a, b: tone[int(a * n) % n], smooth=20)
    m = m + lathe([(2.42, 0.87), (2.44, 0.4), (2.43, 0.0)], n, "water", smooth=40)
    wide = lambda y: np.interp(y, [q[0] for q in out], [q[1] for q in out])
    for y in (0.18, 0.62, 2.02, 2.45):
        m = m + lathe([(y - 0.055, wide(y - 0.055) + 0.018), (y + 0.055, wide(y + 0.055) + 0.018)], n, "iron", smooth=40)
        for i in range(6):
            a = i / 6 * TAU + y
            m = m + sculpt([(ball((math.cos(a) * (wide(y) + 0.025), y, math.sin(a) * (wide(y) + 0.025)), 0.028), "iron", 0)], 0.012, 30)
    # A face, carved and painted, that takes up half of it.
    z = lambda x, y: -math.sqrt(max(0.01, wide(y) ** 2 - x * x))
    mouth = curve([(-0.52, 1.12, z(-0.52, 1.12)), (-0.28, 0.92, z(-0.28, 0.92)), (0, 0.86, z(0, 0.86)), (0.28, 0.92, z(0.28, 0.92)), (0.52, 1.12, z(0.52, 1.12))], 4)
    k = len(mouth)
    fat = [0.03 + 0.12 * math.sin(math.pi * i / (k - 1)) for i in range(k)]
    parts = [(path(mouth, [f + 0.055 for f in fat]), "lip", 0), (ball((0, 1.36, z(0, 1.36) - 0.10), (0.16, 0.22, 0.17)), "nose", 0.05)]
    for d in (-1, 1):
        parts += [
            (ball((d * 0.36, 1.62, z(0.36, 1.62)), (0.24, 0.17, 0.12), turn(y=d * 18)), "white", 0.02),
            (path(curve([(d * 0.08, 1.70, z(0.08, 1.7) - 0.09), (d * 0.34, 1.86, z(0.34, 1.86) - 0.07), (d * 0.64, 1.94, z(0.64, 1.94) - 0.02)], 4), [0.095] * 5 + [0.06] * 4), "brow", 0.02),
            (ball((d * 0.60, 1.30, z(0.60, 1.30)), (0.17, 0.14, 0.10), turn(y=d * 32)), "cheek", 0.04),
        ]
    parts += [(path([(q[0], q[1], q[2] - 0.08) for q in mouth], fat), "ink", 0.01, "cut")]

    def paint(p, nn, mat):
        for d in (-1, 1):
            q = np.hypot(p[:, 0] - d * 0.32, p[:, 1] - 1.585)
            mat[(mat == "white") & (q < 0.085)] = "ink"
    m = m + sculpt(parts, 0.030, 1300, paint, 50)
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.32, 1.585, z(0.32, 1.585) - 0.115), 0.035), "eye", 0)], 0.014, 40)
    for i in range(11):
        x = -0.40 + i * 0.08
        y = 0.86 + 0.95 * x * x
        f = 0.12 * math.cos(x / 0.52 * math.pi / 2)
        m = m + block((x, y + f * 0.80, z(x, y) - 0.05), (0.062, f * 0.75 + 0.02, 0.06), "teeth", turn(z=55 * x, y=-45 * x), 0.01)
    # Fists on ropes.
    for d in (-1, 1):
        a = curve([(d * 1.10, 1.62, -0.10), (d * 1.42, 1.42, -0.30), (d * 1.36, 1.02, -0.70), (d * 1.12, 1.10, -0.98)], 5)
        m = m + tube(a, 0.085, 8, lambda q, b: "rope" if int(b * 14) % 2 else "seam", smooth=30)
        m = m + sculpt([(ball((d * 1.06, 1.12, -1.10), (0.19, 0.17, 0.18)), "glove", 0)] + [(ball((d * 1.06 + (i - 1.5) * 0.085, 1.16, -1.255), (0.052, 0.075, 0.06)), "glove", 0.02) for i in range(4)] + [(ball((d * 0.90, 1.06, -1.16), (0.055, 0.075, 0.06)), "glove", 0.02)], 0.026, 420)
    # Balls of wax on top, and what already ran down.
    for i, (x, zz, q) in enumerate([(-0.38, -0.30, 0.30), (0.34, -0.36, 0.26), (0.02, 0.22, 0.33), (-0.45, 0.35, 0.22), (0.48, 0.26, 0.24), (0.0, -0.20, 0.25)]):
        m = m + sculpt([(ball((x, 2.55 + (0.24 if i in (2, 5) else 0.06), zz), q), ["wax", "red", "ribbon", "wax", "ribbon", "nose"][i], 0)], 0.05, 130)
    for i in range(13):
        a = i / 13 * TAU + 0.2
        c, s = math.cos(a), math.sin(a)
        l = r.uniform(0.15, 0.6)
        m = m + tube([(c * 0.93, 2.66, s * 0.93), (c * 1.03, 2.50, s * 1.03), (c * (wide(2.5 - l) + 0.03), 2.5 - l, s * (wide(2.5 - l) + 0.03))], [0.06, 0.06, 0.045], 6, "wax", flat=0.7)
    return m + tatters(2.32, 1.02, 1.02, 34, 0.30, 0.07, ["trim", "red", "ribbon", "nose"], 12, 0.06)


def splinters(y, r0, n, long, seed):
    """Raw wood where something broke, all around, up and down."""
    r = random.Random(seed)
    m = Mesh()
    for i in range(n):
        a = (i + r.uniform(-0.3, 0.3)) / n * TAU
        side, up = v(math.cos(a), 0, math.sin(a)), 1 if i % 2 else -1
        p = v(0, y, 0.10) + side * r0 * r.uniform(0.75, 1.0)
        l = long * r.uniform(0.6, 1.3)
        tip = p + side * l * r.uniform(0.25, 0.75) + v(0, up * l, 0)
        across = v(-side[2], 0, side[0]) * r.uniform(0.035, 0.065)
        m = m + hull([p - across, p + across, p - side * 0.06, p + v(0, up * 0.05, 0) + side * 0.03, tip], "bone" if i % 3 else "horn")
    return m


def broken_leg(k):
    """The same leg after a few hard hits: its faces no longer stand on top of each other."""
    m = Mesh()
    for y, h, w in ((0.14, 0.28, 0.98), (0.36, 0.16, 0.80), (5.30, 0.14, 0.80), (5.46, 0.28, 0.98)):
        m = m + block((0, y, 0.08), (w, h, w), ["cloth0", "gold", "gold", "cloth0"][[0.14, 0.36, 5.30, 5.46].index(y)], bevel=0.03)
    # How far each face went to the side, and how crooked it is.
    off = [[(0.02, 3), (0.13, -8), (0.0, 2)], [(-0.09, 9), (0.22, -17), (-0.10, 13)]][k - 1]
    for i, (head, s) in enumerate(((head_2, 1.15), (head_0, 1.20), (head_1, 1.22))):
        low, high = (0.0, 1.98, 3.62)[i], (1.90, 3.54, 5.6)[i]
        q = head().moved((0, 0.62 + i * 1.58, -0.06), None, s) + ring(0.53 + i * 1.58, 0.34, 0.34, 0.055, "gold", 16).moved((0, 0, 0.10))
        gap = 0.05 * k
        q = q + block((0, (low + high) / 2, 0.14), (0.44, high - low - gap, 0.44), "wood", bevel=0.05)
        mid = v(0, (low + high) / 2, 0.1)
        q.pos -= mid
        m = m + q.moved(mid + v(off[i][0], 0, 0), turn(z=off[i][1], x=off[i][1] * 0.4))
    m = m + splinters(1.94, 0.25, 11 + 5 * k, 0.24 + 0.14 * k, 5)
    if k > 1:
        m = m + splinters(3.58, 0.25, 16, 0.50, 6) + splinters(5.12, 0.24, 11, 0.32, 7)
        # A long one that came off almost completely.
        m = m + hull([v(0.24, 0.70, -0.10), v(0.32, 0.72, 0.04), v(0.25, 0.62, 0.05), v(0.62, 1.95, -0.02), v(0.56, 1.98, 0.05)], "bone")
    else:
        m = m + splinters(3.58, 0.23, 9, 0.22, 6)
    return m


def stand_leg():
    """One leg of the judges' stand: three faces on top of each other, and all three have to carry."""
    m = block((0, 2.8, 0.14), (0.44, 5.6, 0.44), "wood", bevel=0.05)
    for y, h, w in ((0.14, 0.28, 0.98), (0.36, 0.16, 0.80), (5.30, 0.14, 0.80), (5.46, 0.28, 0.98)):
        m = m + block((0, y, 0.08), (w, h, w), ["cloth0", "gold", "gold", "cloth0"][[0.14, 0.36, 5.30, 5.46].index(y)], bevel=0.03)
    for i, (head, s) in enumerate(((head_2, 1.15), (head_0, 1.20), (head_1, 1.22))):
        y = 0.62 + i * 1.58
        q = head()
        q = q.moved((0, y, -0.06), None, s)
        m = m + q + ring(y - 0.09, 0.34, 0.34, 0.055, "gold", 16).moved((0, 0, 0.10))
    for y in (1.95, 3.55):
        m = m + ring(y + 0.12, 0.36, 0.36, 0.035, "rope", 16).moved((0, 0, 0.12)) + ring(y + 0.19, 0.36, 0.36, 0.035, "rope", 16, 1).moved((0, 0, 0.12))
    return m


def judges_stand():
    """What hangs on the stand of the Judges: a skirt with folds, knobs, and lights along the edge. The floor is part of the map."""
    m = Mesh()
    w, front, top = 7.2, 2.2, 0.0       # from the middle of its floor
    # The skirt: it goes out and in, and hangs lower between the knobs.
    low = lambda x: 1.30 + 0.45 * abs(math.sin(x / w * math.pi * 1.5))
    fold = lambda x: 0.10 + 0.07 * math.sin(x * 9.0)
    for back in (0, 1):
        def f(u, t, back=back):
            x = (-w + 2 * w * u) * (-1 if back else 1)
            return (x, -0.02 - low(x) * t, front + fold(x) * (0.6 + 0.6 * t) - 0.03 * back)
        m = m + sheet(f, 72, 5, lambda u, t: "gold" if t > 0.85 else ["cloth0", "velvet"][int(u * 16) % 2], smooth=60)
    m = m + tube([(-w - 0.1, 0.02, front + 0.08), (w + 0.1, 0.02, front + 0.08)], 0.12, 8, "gold")
    for x in (-4.6, 0.0, 4.6):
        m = m + flower(v(x, -0.35, front + 0.26), 0.62, "lace", "red", turn(y=180)) + flower(v(x, -0.35, front + 0.34), 0.36, "gold", "red", turn(y=180))
    for x in (-w, -2.3, 2.3, w):
        m = m + sculpt([(ball((0, 0, 0), 0.24), "gold", 0)], 0.05, 200).moved((x, 0.04, front + 0.10))
    # Lights at their feet.
    for i in range(9):
        x = -6.0 + i * 1.5
        m = m + lathe([(0.0, 0.16), (0.10, 0.19), (0.13, 0.0)], 10, "gold").moved((x, 0.0, front - 0.22)) + lathe([(0.10, 0.045), (0.24, 0.055), (0.30, 0.0)], 8, "lace").moved((x, 0.0, front - 0.22)) + lathe([(0.30, 0.0), (0.36, 0.045), (0.50, 0.0)], 6, "glow").moved((x, 0.0, front - 0.22))
    return m


def iron_ball():
    """On the end of the whip, for a slow build. 1 thick to each side."""
    import seconds
    return seconds.iron_ball(False)


def open_umbrella():
    """The small one for dancing frevo, open over your head. Your hand is at 0."""
    n, m = 8, Mesh()
    cols = ["red", "satin", "ribbon", "lace"]
    at = lambda a, r, y: v(math.cos(a) * r, y, math.sin(a) * r)
    prof = [(0.0, 1.40), (0.32, 1.33), (0.58, 1.16), (0.74, 0.92)]
    for i in range(n):
        a, b = i / n * TAU, (i + 1) / n * TAU
        c = (a + b) / 2
        for k in range(3):
            (r0, y0), (r1, y1) = prof[k], prof[k + 1]
            low = 0.05 if k == 2 else 0.0
            pts = [at(a, r0, y0), at(b, r0, y0), at(c, r0 * 0.92, y0 - 0.01), at(a, r1, y1), at(b, r1, y1), at(c, r1 * 0.89, y1 + low - 0.01)]
            tri = [(0, 2, 3), (2, 5, 3), (2, 1, 5), (1, 4, 5)]
            # Paper, so it has an inside too.
            m = m + Mesh(pts, tri, cols[i % 4], 10) + Mesh([p - v(0, 0.012, 0) for p in pts], [t[::-1] for t in tri], cols[i % 4], 10)
        m = m + tube([at(a, r, y - 0.012) for r, y in prof], 0.009, 4, "wood") + tube([at(a, 0.42, 1.25), (0, 0.98, 0)], 0.007, 4, "wood")
        m = m + sculpt([(ball(tuple(at(a, 0.75, 0.91)), 0.022), "gold", 0)], 0.014, 60)
        # Ribbons on the rim.
        for k in range(3):
            q = a + (k + 0.5) / 3 * (b - a)
            m = m + hull([at(q - 0.040, 0.70, 0.965), at(q + 0.040, 0.70, 0.965), at(q, 0.74, 0.78 - 0.06 * (k == 1)), at(q, 0.715, 0.965)], cols[(i + k + 1) % 4])
    m = m + tube([(0, 1.50, 0), (0, -0.16, 0)], 0.014, 6, "wood") + sculpt([(ball((0, 1.50, 0), 0.034), "gold", 0)], 0.014, 60)
    return m + tube([(0, -0.14, 0), (0, -0.24, 0), (0.05, -0.30, 0), (0.11, -0.27, 0), (0.12, -0.21, 0)], 0.022, 6, "red")


def king_float():
    """What hangs on the King's float. The steps themselves are part of the map: 14 long, and it drives both ways."""
    m = Mesh()
    r = random.Random(14)
    tiers = [((0, 0, 0), 4.0, 7.0, 1.4), ((0, 1.4, -0.4), 3.1, 4.8, 1.4), ((0, 2.8, -0.8), 2.3, 2.7, 1.4)]
    for (x, y, z), a, b, h in tiers:
        top = y + h
        # Garlands along the edges, hanging from one knob to the next.
        for p, q, n in (((-a, -b), (a, -b), 4 if a > 3 else 2), ((a, -b), (a, b), 6 if b > 6 else 4 if b > 4 else 2), ((a, b), (-a, b), 4 if a > 3 else 2), ((-a, b), (-a, -b), 6 if b > 6 else 4 if b > 4 else 2)):
            out = v(p[1] - q[1], 0, q[0] - p[0])
            out = -out / np.linalg.norm(out)
            for i in range(n):
                s, e = [v(x + p[0] + (q[0] - p[0]) * t, top - 0.10, z + p[1] + (q[1] - p[1]) * t) + out * 0.07 for t in (i / n, (i + 1) / n)]
                mid = (s + e) / 2 - v(0, 0.42, 0) + out * 0.03
                line = curve([s, (s + mid) / 2 - v(0, 0.10, 0), mid, (e + mid) / 2 - v(0, 0.10, 0), e], 3)
                m = m + tube(line, 0.065, 5, lambda k, w: ["ribbon", "leaf", "leaf2"][int(w * 12) % 3])
                turned = turn(y=math.degrees(math.atan2(-out[0], -out[2])))
                m = m + flower(mid + out * 0.08, 0.17, ["red", "gold", "lace"][i % 3], "gold", turned) + flower(s + out * 0.09, 0.22, ["gold", "red"][i % 2], "red", turned)
    # Lamps at the corners of the lowest step.
    for sx in (-1, 1):
        for sz in (-1, 1):
            c = v(sx * 3.72, 1.4, sz * 6.72)
            m = m + tube([c, c + v(0, 1.0, 0)], [0.05, 0.035], 6, "gold") + sculpt([(ball((0, 0, 0), 0.17), "glow", 0)], 0.04, 110).moved(c + v(0, 1.16, 0)) + ring(1.4 + 1.02, 0.10, 0.10, 0.03, "gold", 10).moved((c[0], 0, c[2]))
    # A mask at each end, as wide as a street door.
    m = m + head_1().moved((0, 0.30, -7.05), None, 1.45) + head_2().moved((0, 0.20, 7.05), turn(y=180), 1.45)
    # The back of the chair: a sun.
    c = v(0, 6.35, -2.50)
    for i in range(18):
        a = i / 18 * TAU
        l = 1.75 if i % 2 else 1.25
        u, w = v(math.cos(a), math.sin(a), 0), v(-math.sin(a), math.cos(a), 0)
        for s in (-1, 1):
            m = m + hull([c + u * 0.75 - w * 0.13, c + u * 0.75 + w * 0.13, c + u * l, c + u * 0.9 + v(0, 0, 0.10), c + u * 0.9 - v(0, 0, 0.10)], "gold" if i % 2 else "red") if s > 0 else m
    m = m + lathe([(-0.10, 0.0), (-0.10, 0.82), (0.10, 0.82), (0.10, 0.0)], 24, ["gold", "gold", "velvet"], smooth=30).moved(c, turn(x=90))
    for d in (-1, 1):
        m = m + block((d * 1.25, 4.75, -2.0), (0.30, 0.50, 1.5), "gold", bevel=0.05) + sculpt([(ball((0, 0, 0), 0.22), "gold", 0)], 0.05, 120).moved((d * 1.25, 5.06, -1.35))
    return m


def shed_float(k):
    """Half done: the skirt is on, and the figure has no arms yet."""
    m = Mesh()
    for a, b, y in ((2.2, 3.5, 1.4),):
        for p, q, n in (((-a, -b), (a, -b), 3), ((a, -b), (a, b), 4), ((a, b), (-a, b), 3), ((-a, b), (-a, -b), 4)):
            out = v(p[1] - q[1], 0, q[0] - p[0])
            out = -out / np.linalg.norm(out)
            for i in range(n):
                if (i + k) % 4 == 3:
                    continue
                s, e = [v(p[0] + (q[0] - p[0]) * t, y - 0.08, p[1] + (q[1] - p[1]) * t) + out * 0.06 for t in (i / n, (i + 1) / n)]
                mid = (s + e) / 2 - v(0, 0.36, 0)
                m = m + tube(curve([s, mid, e], 5), 0.055, 5, lambda u, w: ["ribbon", "leaf"][int(w * 9) % 2])
                m = m + flower(s + out * 0.08, 0.18, ["red", "gold", "lace"][i % 3], "gold", turn(y=math.degrees(math.atan2(-out[0], -out[2]))))
    z = -1.2 if k else 1.2
    # Wheels that show under it.
    for sx in (-1, 1):
        for sz in (-2.4, 2.4):
            m = m + wheel(0.42, 8).moved((sx * 2.24, 0.44, sz))
    # Somebody big, from the waist up: a frame of laths, and only the head has paper on it.
    for i in range(9):
        a = i / 9 * TAU
        c, s = math.cos(a), math.sin(a)
        m = m + tube([(c * 1.05, 2.8, z + s * 0.95), (c * 1.0, 3.5, z + s * 0.9), (c * 0.62, 4.2, z + s * 0.55), (c * 0.30, 4.5, z + s * 0.28)], 0.035, 5, "wood")
    for y, w in ((3.05, 1.04), (3.55, 0.98), (4.05, 0.72)):
        m = m + ring(y, w, w * 0.9, 0.030, "wood", 16).moved((0, 0, z))
    return m + (head_0 if k else head_1)().moved((0, 4.35, z), turn(y=0 if k else 180), 2.0)


# ---------- what they wear ----------

def dress_pot():
    m = lathe([(0.0, 0.30), (0.05, 0.315), (0.40, 0.33), (0.42, 0.355), (0.45, 0.33), (0.45, 0.0)], 14, ["steel", "steel", "steel2", "steel2", "steel"], smooth=25)
    for d in (-1, 1):
        m = m + tube([(d * 0.32, 0.30, -0.08), (d * 0.42, 0.31, -0.07), (d * 0.42, 0.31, 0.07), (d * 0.32, 0.30, 0.08)], 0.020, 5, "iron")
    return m.moved((0, 0.44, 0.01), turn(x=-7, z=6))


def dress_nails():
    """For the right hand."""
    m = Mesh()
    w = v(0.185, -0.78, -0.27)
    for i in range(5):
        a = w + v((i - 2) * 0.036, 0, 0)
        m = m + tube([a, a + v((i - 2) * 0.02, -0.20, -0.10), a + v((i - 2) * 0.045, -0.46, -0.34)], [0.020, 0.017, 0.002], 6, lambda u, b: "red" if b < 0.45 else "teeth", caps=False)
    return m


def dress_crackers():
    """Around the neck. It is said to be for luck."""
    m = ring(1.36, 0.36, 0.27, 0.014, "rope", 24)
    r = random.Random(5)
    for i in range(20):
        a = i / 20 * TAU
        c = v(math.cos(a) * 0.37, 1.36, math.sin(a) * 0.28)
        t = v(math.cos(a) * 0.07, -0.21, math.sin(a) * 0.07) + v(r.uniform(-0.03, 0.03), 0, r.uniform(-0.03, 0.03))
        m = m + tube([c, c + t], 0.030, 6, "red" if i % 3 else "gold") + tube([c + t, c + t * 1.25], 0.007, 4, "ink")
    return m


def torch():
    m = tube([(0, -0.32, 0), (0, 0.34, 0)], [0.026, 0.040], 7, "wood") + sculpt([(ball((0, 0.40, 0), (0.075, 0.11, 0.075)), "seam", 0)], 0.022, 90, rough=lambda p: 0.012 * np.sin(p[..., 1] * 90))
    for i in range(6):
        a = i / 6 * TAU
        m = m + hull([v(math.cos(a) * 0.075, 0.42, math.sin(a) * 0.075), v(math.cos(a + 0.8) * 0.075, 0.42, math.sin(a + 0.8) * 0.075), v(math.cos(a + 0.4) * 0.09, 0.50, math.sin(a + 0.4) * 0.09), v(math.cos(a) * 0.02, 0.66 + 0.09 * (i % 2), math.sin(a) * 0.02)], "ember" if i % 2 else "glow")
    return m


def dress_torches(n):
    """Behind the shoulders, one for each ball more."""
    m = Mesh()
    for i in range(n):
        x = (i - (n - 1) / 2) * 0.42
        m = m + torch().moved((x if n > 1 else 0.24, 1.86, 0.26), turn(z=-x * 34 if n > 1 else -12, x=10), 1.25)
    return m


MODELS = {
    "body_3": (body_3, 0.35), "head_3": (head_3, 0.30), "arm_3": (lambda: arm(1), 0.20),
    "body_4": (body_4, 0.40), "head_4": (head_4, 0.24), "arm_4": (lambda: arm(1), 0.20),
    "body_5": (body_5, 0.35), "head_5": (head_5, 0.22), "arm_5": (arm_5, 0.20), "hold_5": (hold_5, 0.15),
    "body_6": (body_6, 0.45), "head_6": (head_6, 0.24), "arm_6": (arm_6, 0.20), "hold_6": (hold_6, 0.15),
    "body_7": (body_7, 0.40), "head_7": (head_7, 0.24), "arm_7": (arm_7, 0.20),
    "body_8": (body_8, 0.35), "head_8": (head_8, 0.22), "arm_8": (arm_8, 0.20), "hold_8": (hold_8, 0.15), "leg_8": (leg_8, 0.25),
    "drum_cart": (drum_cart, 0.5), "barrel": (barrel, 0.6), "stand_leg": (stand_leg, 0.5), "stand_leg_1": (lambda: broken_leg(1), 0.5), "stand_leg_2": (lambda: broken_leg(2), 0.5),
    "sign_still": (lambda: sign("still"), 0.15), "sign_ground": (lambda: sign("ground"), 0.15), "sign_second": (lambda: sign("second"), 0.15), "bad_mark": (bad_mark, 0.15), "judges_stand": (judges_stand, 0.6),
    "iron_ball": (iron_ball, 0.3), "open_umbrella": (open_umbrella, 0.25), "king_float": (king_float, 0.8), "shed_float_a": (lambda: shed_float(0), 0.8), "shed_float_b": (lambda: shed_float(1), 0.8),
    "dress_pot": (dress_pot, 0.15), "dress_nails": (dress_nails, 0.10), "dress_crackers": (dress_crackers, 0.12),
    "dress_torch": (lambda: dress_torches(1), 0.12), "dress_torches": (lambda: dress_torches(2), 0.12),
}

if __name__ == "__main__":
    for name, (make, reach) in MODELS.items():
        if not only or name in only:
            save(make(), os.path.join(OUT, name + ".obj"), reach)
