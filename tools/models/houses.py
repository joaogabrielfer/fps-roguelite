"""What hangs over the doors you leave through, and what stands in the rooms behind them. One pair for each kind of
door: `sign_mask.obj` and `inside_mask.obj` belong to [doors.mask] in data/look.toml.

    blender -b --python tools/models/houses.py -- [names]

The street is at +z. A sign is in metres around its middle, about 3 wide and 2.5 high. What stands inside is in metres
too: the doorstep is at the origin, the floor at y 0 and the back wall at z -3.3.
"""
import math
import os
import random
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from build import OUT, TAU
from shapes import *
from things import hammer, tooth

only = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []


def around(r, n, mat, thick, at=(0, 0, 0), k=6, flat=1.0):
    return tube([v(*at) + v(math.cos(a) * r, math.sin(a) * r * flat, 0) for a in np.arange(n + 1) / n * TAU], thick, k, mat, caps=False)


def chain(x, low, high, z=0.0):
    """Few and thick links. They have to be seen from below."""
    m, y, i = Mesh(), low, 0
    while y < high:
        m = m + around(0.075, 6, "iron", 0.026, k=4, flat=1.5).moved((x, y, z), turn(y=90 * (i % 2)))
        y, i = y + 0.17, i + 1
    return m


# ---------- the signs ----------

def big_mask(faces=1500, face="bone", cheek="red", crown="gold"):
    """A carnival mask with everything a size too large: from the far end of a street it is still two eyes and a grin."""
    g = [(ball((0, 0.02, 0), (0.52, 0.62, 0.30)), face, 0), (ball((0, -0.36, 0.05), (0.34, 0.26, 0.24)), face, 0.10),
         (box((0, 0, -0.42), (1.0, 1.0, 0.36)), "ink", 0.0, "cut")]
    # Brows in one heavy line, and a long nose that throws a shadow.
    g += [(path(curve([(d * 0.03, 0.22, 0.29), (d * 0.22, 0.34, 0.27), (d * 0.45, 0.20, 0.14)], 4), 0.052), "ribbon", 0.03) for d in (-1, 1)]
    g += [(path(curve([(0, 0.20, 0.26), (0, 0.04, 0.42), (0, -0.10, 0.50)], 4), [0.05] * 4 + [0.075] * 4 + [0.10]), face, 0.03)]
    g += [(ball((d * 0.35, -0.10, 0.21), (0.13, 0.12, 0.09)), cheek, 0.03) for d in (-1, 1)]
    g += [(ball((d * 0.215, 0.115, 0.30), (0.135, 0.105, 0.20), turn(z=d * 12)), "ink", 0.012, "cut") for d in (-1, 1)]
    # The grin, open, with teeth in it.
    smile = curve([(-0.33, -0.22, 0.20), (-0.18, -0.36, 0.32), (0, -0.41, 0.35), (0.18, -0.36, 0.32), (0.33, -0.22, 0.20)], 5)
    g += [(path(smile, 0.105), "lip", 0.03), (path([p + v(0, 0.015, 0.075) for p in smile[2:-2]], 0.078), "ink", 0.006, "cut")]
    m = sculpt(g, 0.02, faces, smooth=38, deep=1)
    for i in range(6):
        x = (i - 2.5) * 0.088
        y = -0.375 + 0.9 * x * x
        m = m + block((x, y + 0.050, 0.385 - abs(x) * 0.42), (0.070, 0.085, 0.06), "teeth", None, 0.012)
    # A crown of rays, like the sun on a carnival float.
    n = 11
    for i in range(n):
        a = math.pi * (0.04 + 0.92 * i / (n - 1))
        c, s = math.cos(a), math.sin(a)
        l = 0.40 if i % 2 == 0 else 0.27
        at = v(c * 0.48, 0.08 + s * 0.55, 0.02)
        w = v(-s, c, 0) * (0.105 if i % 2 == 0 else 0.075)
        way = v(c, s, 0)
        m = m + hull([at - w, at + w, at + v(0, 0, 0.09), at + way * l, at - v(0, 0, 0.05)], [crown, "red"][i % 2])
    return m + around(0.5, 22, crown, 0.045, (0, 0.05, 0.03), 5, 1.16)


def sign_mask():
    m = big_mask()
    for d in (-1, 1):
        # Ribbons at the ears.
        for k, c in ((0, "ribbon"), (1, "red")):
            p = curve([(d * 0.50, 0.02, 0.0), (d * (0.62 + k * 0.10), -0.22, 0.06), (d * (0.56 + k * 0.16), -0.46, 0.0), (d * (0.68 + k * 0.16), -0.74 + k * 0.12, 0.05)], 3)
            m = m + sheet(lambda u, w: p[int(round(w * (len(p) - 1)))] + v((u - 0.5) * 0.13, 0, 0.0), 1, len(p) - 1, c)
    return m.moved((0, -0.10, 0), None, 1.62)


def gun(faces=1):
    """A blunderbuss, muzzle to the left. Everything on it is thicker than on a real one."""
    q = turn(y=-90)
    m = lathe([(0.0, 0.115), (0.95, 0.10), (1.0, 0.13), (1.06, 0.13), (1.12, 0.11), (1.34, 0.16), (1.52, 0.27), (1.56, 0.29), (1.56, 0.22), (1.30, 0.09)], 12, ["silver", "silver", "brass", "brass", "brass", "brass", "brass", "brass", "ink"], "z", 35).moved((0, 0.10, 0), q)
    if faces:
        m = m + sculpt([(path(curve([(-0.92, 0.0, 0), (-0.40, -0.02, 0), (0.05, 0.0, 0), (0.30, -0.02, 0), (0.62, -0.16, 0), (0.98, -0.30, 0)], 4), [0.085] * 9 + list(np.linspace(0.10, 0.20, 12))), "wood", 0),
                         (box((1.02, -0.30, 0), (0.13, 0.235, 0.085), 0.05, turn(z=-14)), "wood", 0.10), (box((0, 0, 0.62), (2, 1, 0.5)), "wood", 0.02, "cut"), (box((0, 0, -0.62), (2, 1, 0.5)), "wood", 0.02, "cut")], 0.02, 420, smooth=40)
    m = m + block((1.155, -0.335, 0), (0.05, 0.46, 0.19), "brass", turn(z=-14), 0.02)
    # The lock, the hammer that is drawn back, and the trigger in its guard.
    m = m + block((0.18, 0.04, 0.10), (0.40, 0.17, 0.07), "brass", None, 0.02) + block((0.18, 0.04, -0.10), (0.40, 0.17, 0.07), "brass", None, 0.02)
    m = m + tube(curve([(0.24, 0.08, 0.13), (0.34, 0.24, 0.13), (0.28, 0.38, 0.13), (0.16, 0.36, 0.13)], 3), [0.05] * 4 + [0.045] * 3 + [0.055] * 3, 6, "steel2")
    m = m + tube(curve([(0.02, -0.06, 0), (0.06, -0.24, 0), (0.24, -0.27, 0), (0.38, -0.12, 0)], 4), 0.026, 5, "brass") + tube([(0.19, -0.06, 0), (0.16, -0.20, 0)], 0.026, 5, "steel2")
    for x in (-0.30, -0.80):
        m = m + block((x, 0.045, 0), (0.10, 0.29, 0.25), "brass", None, 0.03)
    m.pos = m.pos * v(1, 1.42, 1.25)
    return m


def sign_part():
    m = gun().moved((0.17, 0.02, 0), turn(z=9), 1.26)
    return m + chain(-0.85, 0.20, 1.55) + chain(0.85, 0.36, 1.55)


def sign_vault():
    """A molar, as over a dentist's door, but gold."""
    g = [(box((0, 0.20, 0), (0.44, 0.27, 0.33), 0.17), "gold", 0)]
    for x in (-1, 1):
        for z in (-1, 1):
            g += [(ball((x * 0.24, 0.42, z * 0.17), (0.20, 0.15, 0.16)), "gold", 0.07)]
        g += [(path(curve([(x * 0.22, 0.05, 0), (x * 0.31, -0.32, 0), (x * 0.21, -0.72, 0.02)], 4), list(np.linspace(0.205, 0.055, 9))), "gold", 0.07)]
    g += [(ball((0, 0.56, 0), (0.13, 0.09, 0.30)), "gold", 0.05, "cut")]
    m = sculpt(g, 0.022, 900, smooth=42)
    # The collar it hangs by.
    m = m + tube([(0, 0.45, 0), (0, 0.74, 0)], 0.045, 6, "iron")
    return m.moved((0, -0.06, 0), None, 1.72) + chain(0, 1.25, 1.55)


def sign_wax():
    """Three tall candles on one iron arm, as over a chandler's door. The one in the middle is still growing."""
    m = Mesh()
    for x, h, r in ((-0.86, 1.05, 0.20), (0, 1.75, 0.27), (0.86, 0.85, 0.20)):
        # Wax, uneven at the top, with runs down its side.
        g = [(stick((0, -0.72, 0), (0, -0.72 + h, 0), r * 1.06, r * 0.92), "wax", 0)]
        for i in range(6):
            a = i / 6 * TAU + h
            low = -0.72 + h * (0.35 + 0.45 * ((i * 5) % 6) / 6)
            c, d = math.cos(a) * r * 0.98, math.sin(a) * r * 0.98
            g += [(path(curve([(c * 0.8, -0.72 + h + 0.02, d * 0.8), (c, -0.76 + h, d), (c * 1.04, low, d * 1.04)], 3), [0.055] * 5 + [0.085] * 2), "wax2", 0.03)]
        m = m + sculpt(g, 0.026, 420, smooth=42).moved((x, 0, 0))
        top = -0.72 + h
        m = m + tube([(x, top - 0.02, 0), (x, top + 0.13, 0)], 0.028, 5, "ink")
        m = m + lathe([(top + 0.07, 0.03), (top + 0.22, 0.135), (top + 0.36, 0.10), (top + 0.62, 0.0)], 7, "eye", "y", 20).moved((x, 0, 0))
        # The plate it stands on.
        m = m + lathe([(-0.80, 0.0), (-0.80, r * 1.25), (-0.72, r * 1.75), (-0.68, r * 1.75), (-0.72, 0.0)], 10, "brass", "y", 25).moved((x, 0, 0))
    m = m + tube([(-1.15, -0.86, 0), (1.15, -0.86, 0)], 0.062, 6, "iron")
    for d in (-1, 1):
        m = m + tube(curve([(d * 1.15, -0.86, 0), (d * 1.36, -0.70, 0), (d * 1.34, 0.2, 0), (d * 1.20, 1.0, 0)], 4), 0.050, 6, "iron")
        m = m + chain(d * 1.20, 0.98, 1.55)
    return m


def inside_wax():
    # A rack where candles hang to dry, and the largest one on the floor.
    m = tube([(-1.45, 2.35, -2.95), (1.45, 2.35, -2.95)], 0.045, 6, "wood") + table(1.3, 0.80, 0.80, -2.6).moved((-0.95, 0, 0))
    for i in range(9):
        x, h = -1.28 + i * 0.32, 0.62 + 0.14 * ((i * 7) % 4)
        m = m + lathe([(2.28 - h, 0.0), (2.28 - h, 0.075), (2.22, 0.052), (2.26, 0.0)], 7, "wax", "y", 40).moved((x, 0, -2.95)) + tube([(x, 2.22, -2.95), (x, 2.36, -2.95)], 0.010, 4, "ink")
    big = [(stick((0, 0.0, 0), (0, 1.45, 0), 0.36, 0.31), "wax", 0)] + [(path(curve([(math.cos(a) * 0.27, 1.44, math.sin(a) * 0.27), (math.cos(a) * 0.34, 1.35, math.sin(a) * 0.34), (math.cos(a) * 0.38, 0.35 + 0.17 * (i % 4), math.sin(a) * 0.38)], 3), [0.05] * 5 + [0.085] * 2), "wax2", 0.03) for i, a in enumerate(np.arange(7) / 7 * TAU)]
    m = m + sculpt(big, 0.03, 500, smooth=42).moved((0.72, 0, -2.35))
    m = m + tube([(0.72, 1.42, -2.35), (0.72, 1.58, -2.35)], 0.025, 5, "ink") + lathe([(1.52, 0.02), (1.66, 0.105), (1.78, 0.08), (2.02, 0.0)], 7, "eye", "y", 20).moved((0.72, 0, -2.35))
    return m + light(-1.30, 0.80, -2.55, 0.34) + light(-0.95, 0.80, -2.72, 0.50) + light(-0.62, 0.80, -2.5, 0.20) + light(1.38, 0.0, -2.0, 0.40)


def anvil():
    g = [(box((0.06, 0.16, 0), (0.42, 0.115, 0.17), 0.02), "silver", 0), (box((0, -0.06, 0), (0.17, 0.16, 0.12), 0.02), "silver2", 0.09), (box((0, -0.27, 0), (0.34, 0.075, 0.20), 0.02), "silver2", 0.05),
         (stick((-0.36, 0.17, 0), (-0.86, 0.225, 0), 0.115, 0.02), "silver", 0.03), (box((0, 0.36, 0), (1.2, 0.09, 1)), "steel", 0.0, "cut")]
    return sculpt(g, 0.018, 620, smooth=30)


def skull(faces=1100):
    """A goat, dry and long in the face."""
    g = [(ball((0, 0.24, 0.0), (0.25, 0.22, 0.21)), "bone", 0), (stick((0, 0.12, 0.10), (0, -0.44, 0.22), 0.185, 0.095), "bone", 0.08), (ball((0, -0.47, 0.22), (0.125, 0.085, 0.09)), "bone", 0.04)]
    for d in (-1, 1):
        g += [(path(curve([(d * 0.05, 0.22, 0.20), (d * 0.19, 0.24, 0.16), (d * 0.27, 0.13, 0.08)], 3), 0.045), "bone", 0.04)]
    for d in (-1, 1):
        g += [(ball((d * 0.165, 0.075, 0.20), (0.088, 0.105, 0.13), turn(z=d * -14)), "ink", 0.012, "cut"), (ball((d * 0.045, -0.40, 0.32), (0.026, 0.085, 0.07), turn(z=d * 10)), "ink", 0.008, "cut")]
    m = sculpt(g, 0.016, faces, smooth=36, deep=1)
    for d in (-1, 1):
        p = curve([(d * 0.15, 0.36, 0.0), (d * 0.46, 0.60, 0.02), (d * 0.86, 0.52, 0.05), (d * 0.98, 0.16, 0.12), (d * 0.80, 0.00, 0.20)], 5)
        n = len(p)
        m = m + tube(p, [0.112 * (1 - i / (n - 1)) ** 0.75 + 0.012 + (0.010 if i % 2 else 0) for i in range(n)], 7, lambda u, w: "horn" if w < 0.8 else "bone", smooth=30)
    return m


def question(mat, thick, at=(0, 0, 0), s=1.0):
    p = curve([(-0.34, 0.36, 0), (-0.24, 0.66, 0), (0.06, 0.76, 0), (0.33, 0.56, 0), (0.26, 0.26, 0), (0.04, 0.08, 0), (0.0, -0.16, 0)], 6)
    m = tube(p, [thick * (0.75 + 0.45 * math.sin(i / (len(p) - 1) * math.pi)) for i in range(len(p))], 9, mat, smooth=60) + sculpt([(ball((0, -0.48, 0), thick * 1.35), mat, 0)], 0.03, 200)
    return m.moved(at, None, s)


def sign_question():
    """For what you don't know yet: only a question mark, as large as the other signs."""
    return question("red", 0.125, (0, -0.10, 0), 1.50) + chain(0.0, 1.0, 1.55)


def sign_unknown():
    """Somebody with a sack over the head. The eyes are cut out, and a question mark is sewn on."""
    g = [(ball((0, 0.06, 0), (0.50, 0.60, 0.42)), "bone", 0), (box((0, -0.62, 0), (0.42, 0.20, 0.30), 0.10), "bone", 0.12), (ball((0, -0.47, 0), (0.36, 0.09, 0.30)), "bone", 0.06)]
    for d in (-1, 1):
        # The corners of the sack stick out like ears.
        g += [(path(curve([(d * 0.30, 0.50, 0), (d * 0.46, 0.68, 0), (d * 0.60, 0.72, 0)], 3), [0.13, 0.11, 0.09, 0.07, 0.05, 0.04, 0.03]), "bone", 0.06)]
        g += [(ball((d * 0.20, 0.0, 0.40), (0.085, 0.070, 0.16)), "ink", 0.01, "cut")]
    for i in range(7):
        a = (i / 6 - 0.5) * 2.4
        g += [(path([(math.sin(a) * 0.37, -0.40, math.cos(a) * 0.32), (math.sin(a) * 0.43, -0.80, math.cos(a) * 0.36)], 0.028), "bone", 0.05)]
    m = sculpt(g, 0.022, 1500, smooth=50, deep=1)
    ring = [v(math.cos(a) * 0.375, -0.47 + 0.02 * math.sin(a * 3), math.sin(a) * 0.32) for a in np.linspace(0, TAU, 26)]
    m = m + tube(ring, 0.050, 7, "red", caps=False)
    for x in (-0.07, 0.10):
        m = m + tube(curve([(0.02, -0.47, 0.33), (x, -0.66, 0.42), (x * 1.6, -0.88, 0.40)], 4), 0.034, 6, "red")
    return (m + question("red", 0.085, (0, 0.33, 0.43), 0.42)).moved((0, 0.0, 0), None, 1.55)


def sign_cursed():
    m = skull()
    # Nails right through, and a red rag.
    for a, b in (((-0.10, 0.34, 0.36), (-0.03, 0.30, 0.05)), ((0.12, 0.30, 0.36), (0.06, 0.26, 0.05)), ((0.0, -0.24, 0.50), (0.0, -0.22, 0.1))):
        m = m + tube([a, b], [0.030, 0.022], 5, "iron") + tube([a, v(*a) + (v(*a) - v(*b)) * 0.10], 0.062, 6, "iron")
    for i, x in enumerate((-0.20, 0.02, 0.22)):
        p = curve([(x * 0.7, -0.42, 0.13), (x, -0.62, 0.14), (x * 1.2, -0.84 - 0.10 * (i % 2), 0.10)], 3)
        m = m + sheet(lambda u, w: p[int(round(w * (len(p) - 1)))] + v((u - 0.5) * 0.20 * (1 - 0.35 * w), 0, 0.03 * math.sin(w * 5 + i)), 2, len(p) - 1, "red")
    return m.moved((0, 0.05, -0.05), None, 1.55)


def calavera(big, faces=1500):
    """Somebody's head, long after. The big one has candles in its eyes, gold in its mouth and a paper crown."""
    g = [(ball((0, 0.20, -0.06), (0.44, 0.42, 0.46)), "bone", 0), (ball((0, 0.12, 0.16), (0.36, 0.28, 0.25)), "bone", 0.10), (box((0, -0.24, 0.17), (0.215, 0.13, 0.16), 0.07), "bone", 0.09)]
    for d in (-1, 1):
        g += [(path(curve([(d * 0.10, 0.27, 0.37), (d * 0.24, 0.27, 0.34), (d * 0.36, 0.15, 0.22)], 3), 0.060), "bone", 0.04),
              (path(curve([(d * 0.14, -0.07, 0.34), (d * 0.29, -0.05, 0.27), (d * 0.38, 0.02, 0.06)], 3), 0.062), "bone", 0.04)]
    for d in (-1, 1):
        g += [(ball((d * 0.175, 0.10, 0.36), (0.112, 0.105, 0.17), turn(z=d * -10)), "ink", 0.014, "cut"), (ball((d * 0.032, -0.08, 0.42), (0.034, 0.075, 0.09), turn(z=d * 16)), "ink", 0.008, "cut")]
    m = sculpt(g, 0.018, faces, smooth=40, deep=1)
    # The jaw hangs open, and a tooth is missing.
    j = [(path(curve([(-0.33, -0.16, 0.0), (-0.30, -0.46, 0.10), (-0.15, -0.60, 0.29), (0.15, -0.60, 0.29), (0.30, -0.46, 0.10), (0.33, -0.16, 0.0)], 4), 0.066), "bone", 0), (ball((0, -0.60, 0.29), (0.17, 0.085, 0.08)), "bone", 0.05)]
    m = m + sculpt(j, 0.018, 420, smooth=40, deep=1)
    for i in range(7):
        a = (i - 3) * 0.30
        at = v(math.sin(a) * 0.205, 0, 0.155 + math.cos(a) * 0.175)
        if i != 4:
            m = m + block(at + v(0, -0.375, 0), (0.054, 0.12, 0.05), "gold" if big and i in (1, 2, 5) else "teeth", turn(y=math.degrees(a)), 0.012)
        if i != 1:
            m = m + block(at + v(0, -0.525, 0.005), (0.050, 0.09, 0.05), "gold" if big and i in (3, 4) else "teeth", turn(y=math.degrees(a)), 0.012)
    if big:
        for d in (-1, 1):
            m = m + sculpt([(ball((d * 0.175, 0.09, 0.27), 0.055), "eye", 0)], 0.014, 90)
        n = 11
        for i in range(n):
            a = (i / (n - 1) - 0.5) * 2.7
            at, way = v(math.sin(a) * 0.40, 0.42, -0.05 + math.cos(a) * 0.36), v(math.sin(a) * 0.35, 1.0, math.cos(a) * 0.35)
            w = v(math.cos(a), 0, -math.sin(a)) * 0.075
            l = 0.46 if i % 2 == 0 else 0.28
            m = m + hull([at - w, at + w, at + v(0, 0.05, 0.05), at + way * l, at - v(0, 0.02, 0.06)], ["red", "gold"][i % 2])
    return m


def mark_small():
    """Over a door where a small boss waits."""
    return calavera(False).moved((0, 0.02, 0), turn(z=-5), 0.62)


def mark_big():
    """Over every door when the next room is a boss."""
    return calavera(True, 2200).moved((0, 0.02, 0), turn(x=8), 1.42)


def sign_small():
    """The small skull on two crossed bones."""
    m = calavera(False).moved((0, 0.20, 0.14), turn(z=-4), 1.55)
    for d in (-1, 1):
        a, b = v(d * -1.02, 0.42, -0.12), v(d * 1.02, -0.86, -0.12)
        w = (b - a) / np.linalg.norm(b - a)
        s = v(-w[1], w[0], 0)
        g = [(stick(a, b, 0.095, 0.095), "bone", 0)] + [(ball(e + s * k * 0.10 + w * o * 0.05, 0.145), "bone", 0.05) for e, o in ((a, -1), (b, 1)) for k in (-1, 1)]
        m = m + sculpt(g, 0.024, 420, smooth=45)
    return m + chain(-0.92, 0.46, 1.55, -0.12) + chain(0.92, 0.46, 1.55, -0.12)


def inside_small():
    # Gnawed bones, and something with a very large chair.
    r = random.Random(5)
    m = block((0, 0.62, -2.45), (1.75, 0.16, 1.1), "wood", None, 0.03) + block((0, 1.75, -2.98), (1.75, 2.3, 0.14), "wood", turn(x=5), 0.03)
    for x in (-0.78, 0.78):
        m = m + block((x, 0.30, -2.05), (0.17, 0.62, 0.17), "wood", None, 0.02) + block((x, 0.30, -2.85), (0.17, 0.62, 0.17), "wood", None, 0.02) + block((x, 1.10, -2.45), (0.16, 0.13, 1.1), "wood", None, 0.02)
    m = m + calavera(False, 700).moved((0.10, 0.96, -2.30), turn(y=-14), 0.62)
    for i in range(9):
        x, z = r.uniform(-1.35, 1.35), r.uniform(-1.9, -0.7)
        a = r.uniform(0, TAU)
        d = v(math.cos(a), 0, math.sin(a)) * r.uniform(0.16, 0.30)
        c = v(x, 0.075, z)
        m = m + tube([c - d, c + d], 0.036, 5, "bone") + sculpt([(ball(c - d, 0.062), "bone", 0), (ball(c + d, 0.062), "bone", 0)], 0.02, 60)
    return m + light(-1.35, 0.0, -2.2, 0.55) + light(1.40, 0.0, -2.5, 0.42) + light(1.18, 0.0, -2.2, 0.22)


def sign_double():
    """The mask over the gun, like the bones under a skull."""
    return big_mask(1100).moved((0, 0.46, 0.10), None, 1.20) + gun().moved((0.16, -0.76, 0.05), turn(z=6), 1.16) + chain(-1.15, -0.50, 1.55, -0.05) + chain(1.15, -0.50, 1.55, -0.05)


def sign_onward():
    """A hand that shows the way in."""
    g = [(box((0, 0.22, 0), (0.25, 0.26, 0.11), 0.09), "bone", 0), (path([(-0.17, 0.0, 0.01), (-0.17, -0.30, 0.03), (-0.17, -0.70, 0.03)], [0.098, 0.092, 0.075]), "bone", 0.03)]
    for i in range(3):
        x = 0.01 + i * 0.115
        g += [(path(curve([(x, 0.06, 0.05), (x + 0.01, -0.12, 0.12), (x + 0.01, -0.10, 0.20), (x, 0.06, 0.20)], 3), 0.068), "bone", 0.012)]
    g += [(path(curve([(-0.24, 0.30, 0.04), (-0.37, 0.12, 0.10), (-0.30, -0.04, 0.17), (-0.14, -0.05, 0.20)], 3), 0.070), "bone", 0.02)]
    m = sculpt(g, 0.017, 900, smooth=45)
    m = m + lathe([(0.42, 0.24), (0.44, 0.31), (0.60, 0.33), (0.62, 0.27), (0.84, 0.30), (0.86, 0.02)], 12, ["red", "red", "gold", "red", "red"], smooth=30).moved((0, 0, 0))
    return m.moved((0.05, -0.06, 0), None, 1.5) + chain(0.05, 1.20, 1.55)


def bottle(at, s=1.0, mat="bottle"):
    return lathe([(0.0, 0.001), (0.0, 0.13), (0.30, 0.13), (0.42, 0.055), (0.60, 0.05), (0.60, 0.07), (0.66, 0.07), (0.66, 0.001)], 9, mat, smooth=35).moved(at, None, s)


# These two hang in the shop itself.
def sign_stall():
    """Scales: teeth on one side, something to drink on the other."""
    m = tube([(0, -1.0, 0), (0, 1.0, 0)], [0.085, 0.065], 8, "brass") + lathe([(-1.14, 0.001), (-1.14, 0.44), (-1.04, 0.42), (-0.94, 0.12), (-0.94, 0.001)], 12, "brass", smooth=30)
    m = m + tube(curve([(-1.16, 0.62, 0), (-0.55, 0.80, 0), (0, 0.74, 0), (0.55, 0.92, 0), (1.16, 0.84, 0)], 4), 0.068, 6, "gold") + sculpt([(ball((0, 0.98, 0), 0.16), "gold", 0)], 0.03, 90)
    for x, y in ((-1.16, 0.62), (1.16, 0.84)):
        low = y - 1.10
        for a in (0.5, 2.6, 4.7):
            m = m + tube([(x, y, 0), (x + math.cos(a) * 0.42, low, math.sin(a) * 0.42)], 0.020, 4, "gold", caps=False)
        m = m + lathe([(low - 0.20, 0.001), (low - 0.18, 0.24), (low, 0.47), (low + 0.03, 0.47), (low - 0.02, 0.40), (low - 0.10, 0.001)], 12, "gold", smooth=30).moved((x, 0, 0))
    for x, z, r in ((-1.30, 0.05, 30), (-1.02, -0.08, 160), (-1.14, 0.18, 80)):
        m = m + small_tooth().moved((x, -0.36, z), turn(20, r, r * 0.4), 0.27)
    m = m + bottle((1.10, -0.26, 0.02), 1.15) + bottle((1.36, -0.24, 0.10), 0.75, "red")
    return m + chain(0, 1.12, 1.55)


def sign_smith():
    m = anvil().moved((0.10, -0.24, 0), None, 1.62)
    # Standing on it, about to come down.
    h = hammer((0.52, 0.62, 0.08), 36, 1.42)
    h.mat = [{"steel": "silver", "steel2": "silver", "wood": "trimmed"}.get(q, q) for q in h.mat]
    m = m + h
    return m + chain(-1.05, 0.12, 1.55) + chain(1.02, 0.02, 1.55, -0.12)


def sign_shop():
    """Scales: teeth on one side, the smith's anvil and hammer on the other."""
    m = tube([(0, -1.0, 0), (0, 1.0, 0)], [0.085, 0.065], 8, "brass") + lathe([(-1.14, 0.001), (-1.14, 0.44), (-1.04, 0.42), (-0.94, 0.12), (-0.94, 0.001)], 12, "brass", smooth=30)
    m = m + tube(curve([(-1.16, 0.62, 0), (-0.55, 0.80, 0), (0, 0.74, 0), (0.55, 0.92, 0), (1.16, 0.84, 0)], 4), 0.068, 6, "gold") + sculpt([(ball((0, 0.98, 0), 0.16), "gold", 0)], 0.03, 90)
    for x, y in ((-1.16, 0.62), (1.16, 0.84)):
        low = y - 1.10
        for a in (0.5, 2.6, 4.7):
            m = m + tube([(x, y, 0), (x + math.cos(a) * 0.42, low, math.sin(a) * 0.42)], 0.020, 4, "gold", caps=False)
        m = m + lathe([(low - 0.20, 0.001), (low - 0.18, 0.24), (low, 0.47), (low + 0.03, 0.47), (low - 0.02, 0.40), (low - 0.10, 0.001)], 12, "gold", smooth=30).moved((x, 0, 0))
    for x, z, r in ((-1.30, 0.05, 30), (-1.02, -0.08, 160), (-1.14, 0.18, 80)):
        m = m + small_tooth().moved((x, -0.36, z), turn(20, r, r * 0.4), 0.27)
    m = m + anvil().moved((1.16, -0.02, 0.04), None, 0.92)
    h = hammer((1.44, 0.46, 0.16), 32, 0.86)
    h.mat = [{"steel": "silver", "steel2": "silver", "wood": "trimmed"}.get(q, q) for q in h.mat]
    return m + h + chain(0, 1.12, 1.55)


# ---------- behind the door ----------

def light(x, y, z, tall=0.24, flame="eye"):
    """A candle that has stood there for a while."""
    return tube([(x, y, z), (x, y + 0.03, z)], [0.085, 0.07], 7, "wax") + tube([(x, y + 0.02, z), (x, y + tall, z)], [0.045, 0.038], 7, "wax") + lathe([(0.0, 0.006), (0.05, 0.026), (0.14, 0.001)], 5, flame).moved((x, y + tall + 0.01, z))


def table(wide, deep, high, z, mat="wood"):
    m = block((0, high - 0.05, z), (wide, 0.10, deep), mat, None, 0.02) + block((0, high - 0.17, z), (wide - 0.16, 0.14, deep - 0.14), "leather", None, 0.01)
    for x in (-1, 1):
        for d in (-1, 1):
            m = m + block((x * (wide / 2 - 0.12), (high - 0.1) / 2, z + d * (deep / 2 - 0.11)), (0.11, high - 0.1, 0.11), mat, None, 0.01)
    return m


def vice(at, s=1.0):
    m = block((0, 0.06, 0), (0.30, 0.12, 0.26), "steel2", None, 0.02) + block((0, 0.26, -0.03), (0.36, 0.30, 0.13), "steel", None, 0.03) + block((0, 0.27, 0.17), (0.36, 0.28, 0.10), "steel", None, 0.03)
    m = m + tube([(0, 0.20, 0.0), (0, 0.20, 0.42)], 0.045, 7, "steel2") + tube([(-0.20, 0.20, 0.40), (0.20, 0.20, 0.40)], 0.024, 6, "brass")
    return m.moved(at, None, s)


def inside_part():
    # Guns on the wall, one above the other, and one taken apart on the table.
    m = Mesh()
    for i, y in enumerate((1.62, 2.14, 2.66)):
        m = m + gun(i == 0 or 1).moved((0.05, y, -3.12), turn(z=3 - 3 * i), 0.86)
    for x in (-0.72, 0.62):
        m = m + block((x, 2.10, -3.24), (0.12, 1.55, 0.10), "wood", None, 0.01)
    m = m + table(2.5, 0.85, 0.95, -2.45)
    m = m + tube([(-0.95, 1.03, -2.45), (0.15, 1.03, -2.30)], [0.07, 0.06], 9, "steel") + block((0.55, 1.02, -2.40), (0.42, 0.10, 0.16), "brass", turn(y=24), 0.02)
    return m + light(1.0, 0.95, -2.55, 0.30) + light(-1.08, 0.95, -2.68, 0.18)


def inside_mask():
    m = big_mask(700, "bone", "red", "gold").moved((0, 2.05, -3.02), None, 0.95)
    m = m + big_mask(500, "ribbon", "trim", "red").moved((-1.18, 1.72, -3.08), turn(z=8), 0.62) + big_mask(500, "trimmed", "red", "ribbon").moved((1.18, 1.72, -3.08), turn(z=-8), 0.62)
    m = m + block((0, 0.92, -3.0), (3.3, 0.10, 0.55), "wood", None, 0.02)
    for x in (-1.3, 0, 1.3):
        m = m + block((x, 0.45, -3.02), (0.14, 0.88, 0.40), "wood", None, 0.01)
    for x, t in ((-0.72, 0.30), (-0.52, 0.18), (0.62, 0.24), (1.42, 0.16), (-1.45, 0.22)):
        m = m + light(x, 0.97, -2.90, t)
    return m


def inside_vault():
    m = block((0, 0.36, 0), (2.0, 0.72, 1.05), "wood", None, 0.03)
    for x in (-0.72, 0, 0.72):
        m = m + block((x, 0.36, 0.53), (0.15, 0.76, 0.05), "brass", None, 0.01)
    m = m + block((0, 0.70, 0.54), (2.06, 0.09, 0.07), "brass", None, 0.01) + block((0, 0.50, 0.58), (0.28, 0.30, 0.08), "steel2", None, 0.03)
    lid = lathe([(-1.0, 0.0), (-1.0, 0.52), (1.0, 0.52), (1.0, 0.0)], 14, "wood", "x", 30)
    lid.pos[:, 1] = np.maximum(lid.pos[:, 1], 0) * 0.8
    m = m + lid.moved((0, 0.78, -0.56), turn(x=-100))
    # A heap: one gold hill, with whole teeth on it.
    m = m + sculpt([(ball((0, 0.66, 0), (0.92, 0.30, 0.44)), "gold", 0)], 0.05, 120, smooth=10)
    r = random.Random(9)
    t = tooth()
    for i in range(22):
        a, k = r.uniform(0, TAU), math.sqrt(r.uniform(0, 1))
        x, z = math.cos(a) * k * 0.82, math.sin(a) * k * 0.38
        y = 0.66 + 0.30 * math.sqrt(max(0, 1 - k * k)) + 0.03
        m = m + small_tooth().moved((x, y, z), turn(r.uniform(-60, 60), r.uniform(0, 180), r.uniform(-60, 60)), 0.17)
    for x, z in ((-1.25, 0.6), (0.9, 0.95), (1.3, 0.3)):
        m = m + small_tooth().moved((x, 0.07, z), turn(80, x * 90, 0), 0.17)
    return m.moved((0, 0, -2.45)) + light(-1.55, 0.0, -2.2, 0.55) + light(1.50, 0.0, -2.75, 0.75) + light(1.32, 0.0, -2.45, 0.35)


def small_tooth():
    """Five sides and two roots. There are many of them."""
    m = hull([v(x * k, y, z * k) for y, k in ((0.0, 0.75), (0.45, 1.0), (0.75, 0.8)) for x, z in ((-0.5, -0.4), (0.5, -0.4), (0.5, 0.4), (-0.5, 0.4))], "gold")
    for x in (-0.22, 0.22):
        m = m + hull([v(x - 0.16, 0.05, -0.2), v(x + 0.16, 0.05, -0.2), v(x + 0.16, 0.05, 0.2), v(x - 0.16, 0.05, 0.2), v(x * 1.3, -0.75, 0)], "gold")
    return m


def inside_double():
    # What the other two have, side by side.
    m = big_mask(700).moved((-0.92, 2.02, -3.04), None, 0.80) + table(3.3, 0.85, 0.95, -2.6)
    for y in (1.75, 2.35):
        m = m + gun().moved((0.95, y, -3.12), None, 0.68)
    m = m + tube([(0.30, 1.03, -2.6), (1.35, 1.03, -2.45)], [0.07, 0.06], 9, "steel")
    return m + light(-1.35, 0.95, -2.5, 0.22) + light(-0.45, 0.95, -2.7, 0.30) + light(1.5, 0.95, -2.75, 0.18)


def inside_cursed():
    # An altar for one card.
    m = block((0, 0.50, -2.75), (1.7, 1.0, 0.75), "steel2", None, 0.03) + block((0, 1.03, -2.75), (1.95, 0.10, 0.95), "leather", None, 0.02)
    n = 14
    m = m + sheet(lambda u, w: v((u - 0.5) * 0.95, 1.10 - w * 0.88, -2.255 + 0.035 * math.sin(u * 19) * w), n, 3, "red") + sheet(lambda u, w: v((u - 0.5) * 0.95, 1.10, -2.255 - w * 0.9), 2, 1, "red")
    m = m + block((0, 1.55, -2.80), (0.62, 0.88, 0.05), "gold", turn(x=-8), 0.02) + block((0, 1.55, -2.765), (0.50, 0.76, 0.03), "red", turn(x=-8), 0.01) + hull([v(0, 1.80, -2.75), v(-0.15, 1.55, -2.74), v(0.15, 1.55, -2.74), v(0, 1.30, -2.71), v(0, 1.55, -2.66)], "gold")
    for x, t in ((-0.78, 0.42), (-0.55, 0.24), (0.58, 0.30), (0.80, 0.52)):
        m = m + light(x, 1.08, -2.70, t, "ember")
    for x, t in ((-1.40, 0.62), (-1.18, 0.35), (1.25, 0.46), (1.48, 0.25)):
        m = m + light(x, 0.0, -2.35, t, "ember")
    return m


def inside_question():
    # A curtain, nearly closed. Whatever is behind it keeps still.
    n = 40
    def fold(x, y):
        return -2.55 + 0.10 * math.sin(x * 11) + 0.05 * math.sin(x * 23 + 1) * (1.2 - y * 0.2)
    m = sheet(lambda u, w: v(-1.75 + u * 1.62, 3.3 - 3.25 * w, fold(-1.75 + u * 1.62, 3.3 - 3.25 * w)), n, 6, "red") + sheet(lambda u, w: v(0.10 + 0.10 * w + u * (1.65 - 0.10 * w), 3.3 - 3.25 * w, fold(0.10 + u * 1.65, 3.3 - 3.25 * w)), n, 6, "red")
    m = m + tube([(-1.8, 3.28, -2.5), (1.8, 3.28, -2.5)], 0.05, 7, "gold") + block((0, 1.6, -3.1), (3.6, 3.4, 0.05), "ink")
    for x, t in ((-1.38, 0.30), (-1.15, 0.16), (1.30, 0.42)):
        m = m + light(x, 0.0, -2.15, t, "ember")
    return m


def inside_shop():
    # A counter with a cloth, and shelves full of what fell off somebody's belt.
    m = block((0, 0.98, -2.05), (3.1, 0.09, 0.75), "wood", None, 0.02)
    for i in range(8):
        x = -1.5 + (i + 0.5) * 3.0 / 8
        m = m + block((x, 0.52, -1.72), (0.375, 0.90, 0.03), "red" if i % 2 else "lace")
    for y in (1.55, 2.25):
        m = m + block((0, y, -3.18), (3.3, 0.07, 0.34), "wood", None, 0.01)
    r = random.Random(4)
    for i in range(9):
        y, x = (1.585, 2.285)[i % 2], -1.45 + i * 0.36
        m = m + bottle((x, y, -3.14), r.uniform(0.55, 0.85), ("bottle", "red", "trimmed", "ribbon")[r.randrange(4)])
    m = m + big_mask(450, "trimmed", "red", "ribbon").moved((0.98, 1.98, -3.0), turn(z=-6), 0.42)
    for x, z, a in ((-0.5, -1.95, 30), (-0.28, -2.05, 120), (-0.42, -2.2, 70)):
        m = m + small_tooth().moved((x, 1.10, z), turn(80, a, 0), 0.13)
    # And the smith's things on the other half.
    m = m + anvil().moved((0.62, 1.28, -2.05), None, 0.62)
    return m + light(-1.15, 1.02, -2.1, 0.34) + light(1.32, 1.02, -2.0, 0.22)


def inside_onward():
    # Somebody was just here.
    m = table(1.05, 0.75, 0.82, -2.6).moved((-0.75, 0, 0)) + light(-0.85, 0.82, -2.6, 0.34) + light(-0.50, 0.82, -2.72, 0.16)
    c = block((0, 0.48, 0), (0.52, 0.07, 0.50), "wood", None, 0.02) + block((0, 1.02, -0.22), (0.50, 0.16, 0.05), "wood", None, 0.02) + block((0, 0.78, -0.22), (0.50, 0.10, 0.05), "wood", None, 0.02)
    for x in (-0.21, 0.21):
        c = c + block((x, 0.56, -0.22), (0.06, 1.12, 0.06), "wood", None, 0.01) + block((x, 0.24, 0.20), (0.06, 0.48, 0.06), "wood", None, 0.01)
    return m + c.moved((0.72, 0, -2.45), turn(y=-34))


def sign_home():
    """The bell you ring when you have had enough. It hangs in a yoke with a rope on it."""
    m = lathe([(-0.98, 0.0), (-0.98, 0.66), (-0.90, 0.98), (-0.78, 0.94), (-0.60, 0.78), (-0.20, 0.66), (0.22, 0.58), (0.46, 0.44), (0.58, 0.22), (0.60, 0.0)], 18, ["ink", "gold", "brass", "gold", "gold", "gold", "gold", "gold", "gold"], smooth=35)
    for y, r in ((-0.66, 0.84), (0.10, 0.625)):
        m = m + tube([(math.cos(a) * r, y, math.sin(a) * r) for a in np.arange(25) / 24 * TAU], 0.045, 6, "brass", caps=False)
    m = m + sculpt([(ball((0, -1.10, 0), 0.20), "iron", 0), (stick((0, -1.0, 0), (0, -0.6, 0), 0.06, 0.05), "iron", 0.02)], 0.03, 150)
    m = m + block((0, 0.80, 0), (1.55, 0.30, 0.34), "wood", None, 0.05) + block((0, 0.66, 0), (0.44, 0.14, 0.40), "iron", None, 0.02)
    for x in (-0.16, 0.16):
        m = m + block((x, 0.80, 0), (0.09, 0.36, 0.40), "iron", None, 0.015)
    # The rope, for whoever wants to go.
    m = m + tube(curve([(0.70, 0.80, 0.10), (0.98, 0.62, 0.14), (1.06, 0.10, 0.16), (1.02, -0.60, 0.16), (1.08, -1.05, 0.16)], 5), 0.040, 6, "rope") + sculpt([(ball((1.08, -1.12, 0.16), (0.09, 0.12, 0.09)), "red", 0)], 0.025, 70)
    return m.moved((0, 0.05, 0), turn(z=5)) + chain(-0.62, 0.98, 1.55) + chain(0.62, 1.08, 1.55)


def inside_home():
    # A bed that somebody made, a chair with nothing on it yet, and a lamp that was left on.
    m = block((-0.62, 0.34, -2.35), (1.25, 0.20, 1.75), "wood", None, 0.02) + block((-0.62, 0.52, -2.32), (1.18, 0.20, 1.66), "lace", None, 0.06) + block((-0.62, 0.60, -2.05), (1.24, 0.14, 1.14), "red", None, 0.05) + block((-0.62, 0.68, -2.92), (0.80, 0.16, 0.36), "lace", None, 0.06)
    for z, h in ((-3.18, 1.35), (-1.46, 0.78)):
        m = m + block((-0.62, h / 2 + 0.05, z), (1.34, h - 0.35, 0.07), "wood", None, 0.02)
        for x in (-1.28, 0.04):
            m = m + block((x, h / 2, z), (0.10, h, 0.10), "wood", None, 0.015) + sculpt([(ball((0, 0, 0), 0.09), "gold", 0)], 0.025, 70).moved((x, h + 0.05, z))
    for i in range(3):
        m = m + block((-0.62, 0.675, -2.42 + i * 0.36), (1.25, 0.012, 0.13), "trimmed", None, 0.004)
    m = m + table(0.72, 0.62, 0.74, -2.75).moved((0.86, 0, 0)) + light(0.74, 0.74, -2.80, 0.32) + bottle((1.04, 0.74, -2.72), 0.5)
    # A cross-stitch on the wall and a small window to the morning.
    return m + block((0.86, 2.05, -3.24), (0.80, 1.0, 0.05), "wood", None, 0.02) + block((0.86, 2.05, -3.21), (0.66, 0.86, 0.04), "glow", None, 0.01) + block((0.86, 2.05, -3.18), (0.05, 0.90, 0.04), "wood") + block((0.86, 2.05, -3.18), (0.70, 0.05, 0.04), "wood")


def sign_ash():
    """What is left of a small umbrella for dancing: ribs, a few burnt rags, and some of it still glows."""
    r = random.Random(12)
    m = tube([(0, -1.18, 0), (0, 0.98, 0)], [0.050, 0.038], 7, "ink") + sculpt([(path(curve([(0, -1.15, 0), (0.02, -1.36, 0), (0.17, -1.38, 0), (0.22, -1.22, 0)], 4), 0.052), "ink", 0)], 0.022, 90)
    top = v(0, 0.86, 0)
    n = 9
    ends = [v(math.cos(a) * 1.30, 0.10 + 0.07 * (i % 3), math.sin(a) * 0.62) for i, a in enumerate(np.arange(n) / n * TAU + 0.2)]
    for i, e in enumerate(ends):
        way = curve([top, top * 0.45 + e * 0.55 + v(0, 0.30, 0), e], 5)
        m = m + tube(way, [0.030] * (len(way) - 1) + [0.018], 5, "ink")
        m = m + block(e, (0.09, 0.09, 0.09), "eye", turn(35, 45, 0), 0.02)
        q = ends[(i + 1) % n]
        if i in (2, 5):
            continue
        # A rag between two ribs, burnt away from below.
        low = r.uniform(0.35, 0.80)
        def f(a, t, e=e, q=q, low=low, i=i):
            k = 0.10 + (low + 0.16 * math.sin(a * 11 + i * 2) * t - 0.10) * t
            p = lambda z: top * (1 - k) ** 1 + z * k + v(0, 0.52 * k * (1 - k) * 2, 0)
            return p(e) * (1 - a) + p(q) * a
        for back in (0, 1):
            m = m + sheet((lambda a, t: f(1 - a if back else a, t)), 6, 5, lambda a, t: "eye" if t > 0.86 else "red" if t > 0.70 else ["steel", "silver"][i % 2], smooth=40)
    for i in range(16):
        # Ash that hangs in the air.
        c = v(r.uniform(-1.2, 1.2), r.uniform(-0.95, 0.0), r.uniform(-0.3, 0.4))
        m = m + block(c, (0.055, 0.055, 0.02), "eye" if i % 4 == 0 else "steel", turn(r.uniform(0, 90), r.uniform(0, 90), 20), 0.004)
    return m.moved((0, 0.02, 0), turn(z=-9)) + chain(0.14, 0.98, 1.55)


def inside_ash():
    # Nothing. It has come in through the roof, and lies as deep as your knees.
    r = random.Random(8)
    m = Mesh()
    def f(a, t):
        x, z = -1.7 + 3.4 * a, 0.15 - 3.5 * t
        return (x, 0.06 + 0.62 * t ** 1.4 + 0.12 * math.sin(x * 2.1 + z) * t + 0.05 * math.sin(x * 5 + z * 4) * t, z)
    m = m + sheet(f, 14, 12, "steel2", smooth=60)
    for i in range(9):
        x, z = r.uniform(-1.3, 1.3), r.uniform(-3.0, -1.2)
        m = m + block((x, 0.35 + 0.08 * (-z - 1), z), (r.uniform(0.06, 0.12), r.uniform(0.7, 1.7), r.uniform(0.06, 0.12)), "ink", turn(r.uniform(-32, 32), r.uniform(0, 90), r.uniform(-32, 32)), 0.01)
    for i in range(14):
        m = m + block((r.uniform(-1.4, 1.4), r.uniform(0.3, 2.6), r.uniform(-3.0, -0.8)), (0.03, 0.03, 0.03), "eye", turn(r.uniform(0, 90), r.uniform(0, 90), 0), 0.002)
    return m


MODELS = {k: f for k, f in list(globals().items()) if k.startswith(("sign_", "inside_", "mark_"))}

if __name__ == "__main__":
    for name, make in MODELS.items():
        if not only or name in only:
            save(make(), os.path.join(OUT, name + ".obj"), 0.5)
