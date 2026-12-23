"""Builds every model in data/models. Run it with Blender:

    blender -b --python tools/models/build.py              # all of them
    blender -b --python tools/models/build.py -- head_1    # only these

Materials are names the game knows: see `material` in frontends/raylib/src/models.rs. People are painted in the
game with one of its palettes, so skin, cheek, brow, nose, lip, cloth0, cloth1, cloth2 and trim have no colour here.
"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(__file__))
import numpy as np
from shapes import *

OUT = os.path.join(os.path.dirname(__file__), "../../data/models")
only = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
TAU = math.tau


def noise(seed, n=64):
    r = np.random.default_rng(seed)
    k = r.normal(size=(6, 3)) * 7
    o = r.uniform(0, TAU, 6)
    return lambda p: np.sin(np.asarray(p) @ k.T + o).sum(-1) / 6


# ---------- people ----------
# About 2.2 tall and looking to -z. Heads turn around (0, 1.45, 0), arms hang from (0.36, 1.38, 0).

def robe(rings, seed, pleats, deep, mat, hem=0.10, nu=36):
    """A robe from rings of (height, wide, deep). Folds get deeper towards the hem, which is torn."""
    r = random.Random(seed)
    torn = [r.uniform(0, hem) if r.random() < 0.7 else r.uniform(0, hem * 2.2) for _ in range(nu)]
    lean = [r.uniform(-0.25, 0.25) for _ in range(nu)]
    top = rings[-1][0]

    def f(u, w):
        i = int(round(w * (len(rings) - 1)))
        k = int(round(u * nu)) % nu
        h, rx, rz = rings[i]
        low = max(0.0, 1 - h / 0.95)
        fold = 1 + deep * (0.18 + 0.82 * low) * math.sin(u * TAU * pleats + 1.3 * math.sin(u * TAU * 2 + seed) + h * 1.1)
        a = u * TAU + lean[k] * 0.04 * low
        if i == 0:
            h += torn[k]
        return (math.cos(a) * rx * fold, h, math.sin(a) * rz * fold)
    return outward(sheet(f, nu, len(rings) - 1, mat, wrap=True, smooth=28))


def tatters(y, rx, rz, n, long, wide, mats, seed, out=0.10):
    """A row of torn ribbons hanging around the body."""
    r = random.Random(seed)
    m = Mesh()
    for i in range(n):
        a = (i + r.uniform(-0.3, 0.3)) / n * TAU
        l = long * r.uniform(0.7, 1.25)
        c, s = math.cos(a), math.sin(a)
        side = v(-s, 0, c) * wide * r.uniform(0.75, 1.2)
        at = v(c * rx, y, s * rz)
        way = v(c, 0, s)
        k = r.uniform(-0.12, 0.12)
        p = [at - side, at + side,
             at + way * out - v(0, l * 0.5, 0) + side * 1.05 + side * k, at + way * out - v(0, l * 0.5, 0) - side * 1.05 + side * k,
             at + way * out * r.uniform(0.3, 1.0) - v(0, l, 0) + side * (0.5 + k * 3), at + way * out * 0.8 - v(0, l * 0.88, 0) - side * (0.7 - k * 3)]
        m = m + Mesh(p, [(0, 1, 2), (0, 2, 3), (3, 2, 4), (3, 4, 5)], mats[r.randrange(len(mats))], 10)
    return m


def legs(wide=0.13):
    m = Mesh()
    for d in (-1, 1):
        m = m + tube([(d * wide, 0.62, 0.0), (d * wide * 1.1, 0.3, 0.02), (d * wide * 1.15, 0.07, 0.0)], [0.10, 0.075, 0.06], 7, "cloth2")
        shoe = sculpt([(ball((d * wide * 1.15, 0.07, 0.0), (0.075, 0.075, 0.10)), "leather", 0.03),
                       (ball((d * wide * 1.3, 0.055, -0.15), (0.075, 0.06, 0.13)), "leather", 0.05),
                       (box((d * wide * 1.24, 0.012, -0.08), (0.07, 0.014, 0.19), 0.012), "ink", 0.0)], 0.012, 150)
        m = m + shoe
    return m


def rope(y, rx, rz, seed):
    r = random.Random(seed)
    n = 26
    ring = [(math.cos(i / n * TAU) * rx, y + 0.012 * math.sin(i * 2.1), math.sin(i / n * TAU) * rz) for i in range(n + 1)]
    m = tube(ring, [0.026 if i % 2 else 0.033 for i in range(n + 1)], 5, "rope", caps=False)
    x = 0.07
    for k in range(2):
        l = r.uniform(0.30, 0.46)
        a = v(x - 0.10 * k, y, -rz - 0.02)
        p = [a, a + v(0.02, -l * 0.5, -0.05), a + v(-0.01, -l, -0.035)]
        m = m + tube(curve(p, 4), 0.022, 5, "rope") + sculpt([(ball(a + v(-0.01, -l, -0.035), 0.042), "rope", 0)], 0.012, 50)
    return m + sculpt([(ball((0.03, y, -rz - 0.02), (0.06, 0.045, 0.045)), "rope", 0)], 0.012, 60)


def bells(y, rx, rz, n, seed):
    r = random.Random(seed)
    m = Mesh()
    for i in range(n):
        a = -math.pi / 2 + (i - (n - 1) / 2) * 0.42 + r.uniform(-0.05, 0.05)
        c = v(math.cos(a) * (rx + 0.03), y - r.uniform(0.0, 0.05), math.sin(a) * (rz + 0.03))
        m = m + sculpt([(ball(c, 0.048), "brass", 0), (hoop(c, 0.047, 0.008), "brass", 0.004),
                        (box(c + v(0, -0.04, 0), (0.05, 0.02, 0.006)), "ink", 0, "cut")], 0.009, 90)
    return m


def panels(seed, trim=0.12):
    """Cloth sewn from pieces of different colours."""
    r = random.Random(seed)
    grid = [[r.choice(["cloth0", "cloth0", "cloth1", "cloth2"]) for _ in range(9)] for _ in range(4)]

    def f(u, w):
        if w < trim:
            return "trim"
        return grid[int(w * 3.99)][int(u * 9) % 9]
    return f


def body_0():
    """The Latecomer: thin, and all ribbons."""
    m = robe([(0.10, 0.36, 0.33), (0.45, 0.32, 0.28), (0.8, 0.27, 0.22), (1.02, 0.24, 0.19), (1.25, 0.33, 0.21), (1.40, 0.30, 0.19), (1.52, 0.13, 0.12)],
             3, 7, 0.10, panels(3, 0.0), 0.12)
    mats = ["cloth0", "cloth1", "cloth2", "trim", "brow", "skin"]
    for i, y in enumerate((0.52, 0.76, 1.0, 1.24, 1.44)):
        k = {0.52: (0.33, 0.29), 0.76: (0.28, 0.24), 1.0: (0.25, 0.20), 1.24: (0.34, 0.22), 1.44: (0.24, 0.17)}[y]
        m = m + tatters(y, *k, 17 if i < 4 else 14, 0.36, 0.036, mats, 20 + i, 0.09)
    return m + legs(0.11) + rope(1.0, 0.27, 0.22, 4)


def body_1():
    """The Reveller: a patched robe with a torn collar."""
    m = robe([(0.02, 0.50, 0.44), (0.16, 0.475, 0.415), (0.5, 0.41, 0.35), (0.82, 0.335, 0.28), (1.0, 0.30, 0.245), (1.2, 0.37, 0.27), (1.38, 0.36, 0.24), (1.54, 0.16, 0.14)],
             1, 9, 0.10, panels(8), 0.13)
    m = m + tatters(1.53, 0.17, 0.15, 13, 0.40, 0.085, ["trim", "brow", "trim", "nose"], 5, 0.26)
    m = m + tatters(1.55, 0.15, 0.13, 11, 0.24, 0.07, ["skin", "brow"], 6, 0.21)
    return m + rope(1.0, 0.33, 0.275, 2) + bells(0.93, 0.33, 0.28, 5, 3) + legs()


def body_2():
    """The Fire-Eater: a belly, an open waistcoat and bottles on the belt."""
    n = noise(9)

    def paint(p, nrm, mat):
        belly = (mat == "skin")
        # A sun painted around the navel.
        x, y = p[:, 0], p[:, 1] - 0.93
        d, a = np.hypot(x, y), np.arctan2(y, x)
        front = belly & (p[:, 2] < 0)
        mat[front & (d < 0.125)] = "brow"
        mat[front & (d > 0.15) & (d < 0.15 + 0.13 * np.abs(((a / TAU * 12) % 1) * 2 - 1))] = "cheek"
        mat[(mat == "cloth0") & (np.abs(p[:, 0]) < 0.24) & (p[:, 2] < -0.05) & (p[:, 1] > 0.75)] = "trim"
    m = sculpt([
        (ball((0, 0.95, -0.10), (0.36, 0.34, 0.34)), "skin", 0.0),
        (ball((0, 1.28, 0.0), (0.33, 0.24, 0.22)), "skin", 0.10),
        (ball((-0.25, 1.12, 0.05), (0.17, 0.40, 0.29)), "cloth0", 0.02),
        (ball((0.25, 1.12, 0.05), (0.17, 0.40, 0.29)), "cloth0", 0.02),
        (ball((0, 1.12, 0.20), (0.36, 0.42, 0.16)), "cloth0", 0.03),
        (ball((-0.30, 1.38, 0.0), (0.14, 0.09, 0.15)), "cloth0", 0.04),
        (ball((0.30, 1.38, 0.0), (0.14, 0.09, 0.15)), "cloth0", 0.04),
        (stick((0, 1.4, 0), (0, 1.56, 0), 0.13), "skin", 0.05),
        (ball((0, 0.93, -0.455), 0.036), "ink", 0.01, "cut"),
    ], 0.022, 900, paint, rough=lambda p: 0.006 * n(p * 4))
    m = m + robe([(0.05, 0.50, 0.46), (0.2, 0.47, 0.43), (0.45, 0.42, 0.40), (0.62, 0.38, 0.38), (0.74, 0.33, 0.34)], 5, 6, 0.13, panels(5, 0.2), 0.10)
    m = m + rope(0.70, 0.36, 0.40, 7)
    for i, a in enumerate((-2.35, -1.95, -1.15, -0.75)):
        c = v(math.cos(a) * 0.40, 0.60, math.sin(a) * 0.43)
        b = lathe([(0.0, 0.0), (0.0, 0.045), (0.11, 0.045), (0.15, 0.018), (0.20, 0.018), (0.20, 0.0)], 7, ["bottle", "bottle", "bottle", "bottle", "rope"])
        m = m + b.moved(c - v(0, 0.12, 0), turn(8 * (-1) ** i, 0, 10))
    # Bones and teeth on a string.
    for i in range(11):
        a = -math.pi / 2 + (i - 5) * 0.24
        p = v(math.cos(a) * 0.26, 1.47 - 0.13 * math.cos((i - 5) * 0.28), math.sin(a) * 0.27 - 0.02)
        m = m + hull([p + v(-0.018, 0, 0), p + v(0.018, 0, 0), p + v(0, 0, -0.03), p + v(0, -0.085 if i % 2 else -0.06, -0.02)], "teeth")
    return m + legs(0.17)


def hood(deep=0.26, wide=0.32, tall=0.44):
    """Cloth over the back of the head and down to the shoulders, open where the mask is."""
    def f(u, w):
        a = u * TAU
        # From the top of the head, down, and out over the shoulders.
        if w < 0.62:
            t = w / 0.62
            e = math.pi / 2 - t * math.pi * 0.62
            r, y = math.cos(e), 0.40 + math.sin(e) * tall
            x, z = math.cos(a) * r * wide, 0.09 + math.sin(a) * r * deep
        else:
            t = (w - 0.62) / 0.38
            k = 1 + 0.55 * t * t + 0.10 * t * math.sin(a * 7)
            x, z = math.cos(a) * wide * 0.93 * k, 0.07 + math.sin(a) * deep * 0.95 * k
            y = 0.24 - 0.34 * t - 0.05 * t * math.sin(a * 5 + 1)
        return (x, y, z)
    return outward(sheet(f, 20, 10, lambda u, w: "trim" if w > 0.9 else "cloth1", wrap=True, smooth=40))


def eyes(m_parts, x, y, z, size=(0.078, 0.056, 0.09), tilt=0.0, look=0.0):
    """Deep holes with something looking out."""
    for d in (-1, 1):
        m_parts.append((ball((d * x, y, z), size, turn(z=d * tilt)), "ink", 0.012, "cut"))
    for d in (-1, 1):
        m_parts.append((ball((d * x + look, y - 0.004, z + 0.040), 0.026), "eye", 0.0))


def head_0():
    """A long hooked nose, tired eyes and a paper cone hat."""
    nose = curve([(0, 0.46, -0.20), (0, 0.45, -0.38), (0, 0.36, -0.56), (0, 0.20, -0.64), (0, 0.11, -0.60)], 5)
    parts = [
        (ball((0, 0.37, -0.02), (0.245, 0.42, 0.20)), "skin", 0),
        (ball((0, 0.02, -0.12), (0.10, 0.11, 0.09)), "skin", 0.08),
        (path(nose, list(np.linspace(0.082, 0.040, len(nose)))), "nose", 0.05),
        (ball((0.035, 0.40, -0.52), 0.024), "lip", 0.01),
    ]
    for d in (-1, 1):
        parts += [
            (ball((d * 0.15, 0.27, -0.15), (0.075, 0.085, 0.07)), "cheek", 0.03),
            (path(curve([(d * 0.04, 0.60, -0.20), (d * 0.13, 0.63, -0.18), (d * 0.23, 0.54, -0.10)], 4), 0.034), "brow", 0.02),
            (path(curve([(d * 0.02, 0.215, -0.215), (d * 0.11, 0.20, -0.21), (d * 0.20, 0.25, -0.17), (d * 0.25, 0.32, -0.15)], 4), [0.026] * 6 + [0.021] * 4 + [0.012] * 3), "brow", 0.01),
            (ball((d * 0.26, 0.40, -0.01), (0.045, 0.10, 0.075), turn(z=d * -14)), "skin", 0.03),
            (ball((d * 0.275, 0.40, -0.035), (0.025, 0.055, 0.045), turn(z=d * -14)), "cheek", 0.01, "cut"),
        ]
    eyes(parts, 0.112, 0.475, -0.20, (0.062, 0.046, 0.09), 16)
    parts += [(ball((0, 0.10, -0.205), (0.055, 0.034, 0.06)), "ink", 0.012, "cut")]

    def paint(p, n, mat):
        face = (mat == "skin") & (p[:, 2] < -0.05)
        mat[face & (p[:, 1] > 0.67) & (np.floor(p[:, 0] * 18 + 40) % 2 == 0)] = "cheek"
        ring = np.hypot(np.abs(p[:, 0]) - 0.112, (p[:, 1] - 0.475) * 1.2)
        mat[face & (ring < 0.095)] = "brow"
        mat[face & (np.hypot(p[:, 0], (p[:, 1] - 0.10) * 1.5) < 0.085)] = "lip"
        n_ = (mat == "nose") & (np.floor(p[:, 2] * 11 + 40) % 2 == 0)
        mat[n_] = "cheek"
    m = sculpt(parts, 0.0135, 900, paint, 50) + hood(0.24, 0.27, 0.42)
    # The hat leans back and has been sat on.
    hat = []
    for i in range(8):
        t = i / 7
        hat.append((t * 0.62, 0.235 * (1 - t) ** 0.9 + 0.012 + (0.012 if i % 2 else 0)))
    h = lathe(hat, 11, ["trim", "cloth0", "skin", "cloth0", "skin", "cloth0", "skin"], smooth=25)
    h.pos[:, 0] += 0.10 * (h.pos[:, 1] / 0.62) ** 2
    h.pos[:, 2] += 0.16 * (h.pos[:, 1] / 0.62) ** 2
    m = m + h.moved((0, 0.71, 0.02), turn(8, 0, -6))
    return m + sculpt([(ball((0.17, 1.33, 0.26), 0.065), "nose", 0)], 0.016, 70, rough=lambda p: 0.018 * np.sin(p[..., 0] * 90) * np.sin(p[..., 1] * 90) * np.sin(p[..., 2] * 90)) + tatters(0.74, 0.22, 0.21, 11, 0.13, 0.05, ["trim", "brow"], 31, 0.05)


def grin(x, low, bend):
    return low + bend * x * x


def head_1():
    """Far too happy: a grin from ear to ear with all of its teeth."""
    zs = lambda x: -0.205 + 0.75 * x * x
    line = [(x, grin(x, 0.115, 4.0), zs(x)) for x in np.linspace(-0.235, 0.235, 15)]
    fat = [0.012 + 0.046 * (1 - (q[0] / 0.245) ** 2) for q in line]
    parts = [
        (ball((0, 0.38, 0.0), (0.315, 0.40, 0.205)), "skin", 0),
        (ball((0, 0.03, -0.10), (0.15, 0.10, 0.10)), "skin", 0.07),
        (path([(q[0], q[1], q[2]) for q in line], [f + 0.026 for f in fat]), "lip", 0.018),
        (ball((0, 0.35, -0.235), (0.070, 0.078, 0.085)), "nose", 0.02),
        (ball((-0.052, 0.325, -0.225), (0.036, 0.034, 0.045)), "nose", 0.015),
        (ball((0.052, 0.325, -0.225), (0.036, 0.034, 0.045)), "nose", 0.015),
    ]
    for d in (-1, 1):
        parts += [
            (ball((d * 0.205, 0.345, -0.135), (0.088, 0.078, 0.075)), "cheek", 0.025),
            (path(curve([(d * 0.045, 0.55, -0.215), (d * 0.13, 0.655, -0.185), (d * 0.245, 0.60, -0.115), (d * 0.28, 0.52, -0.07)], 4), [0.034] * 5 + [0.040] * 4 + [0.024] * 4), "brow", 0.018),
        ]
    eyes(parts, 0.128, 0.485, -0.205, (0.074, 0.068, 0.095), -10)
    parts += [(path([(q[0], q[1], q[2] - 0.028) for q in line], fat), "ink", 0.008, "cut")]
    for y in (0.735, 0.70):
        parts += [(path(curve([(-0.13, y - 0.02, -0.12), (0, y, -0.155), (0.13, y - 0.02, -0.12)], 4), 0.007), "", 0.006, "cut")]

    def paint(p, n, mat):
        face = (mat == "skin") & (p[:, 2] < 0.0)
        x, y = np.abs(p[:, 0]), p[:, 1]
        # A sun around each eye, and a diamond on the forehead.
        a = np.arctan2(y - 0.485, x - 0.128)
        d = np.hypot(x - 0.128, y - 0.485)
        mat[face & (d < 0.150) & (np.floor(a / TAU * 14 + 20) % 2 == 0)] = "brow"
        mat[face & (x * 1.5 + np.abs(y - 0.68) < 0.085)] = "cheek"
        mat[face & (y < 0.07) & (np.floor(p[:, 0] * 22 + 40) % 2 == 0)] = "brow"
    m = sculpt(parts, 0.0135, 1000, paint, 50)
    r = random.Random(4)
    for i in range(12):
        for up in (True, False):
            x = -0.178 + i * 0.0324 + r.uniform(-0.003, 0.003)
            if (i, up) in ((3, True), (8, False), (9, False)):
                continue
            f = 0.046 * (1 - (x / 0.245) ** 2)
            y = grin(x, 0.115, 4.0) + (f * 0.62 if up else -f * 0.62)
            m = m + block((x, y, zs(x) - 0.002), (0.026, f * 1.15 + 0.008, 0.028), "teeth", turn(y=-60 * x, z=r.uniform(-7, 7) + 45 * x), 0.006)
    m = m + hood()
    # Paper flowers over one ear.
    for c, s, a in (((0.27, 0.66, -0.06), 0.085, 10), ((0.33, 0.56, 0.0), 0.065, 50), ((0.20, 0.76, -0.04), 0.06, 80)):
        for k in range(6):
            q = turn(z=a + k * 60)
            m = m + Mesh([v(0, 0, -0.01), v(0.4, 0.5, -0.25) * s, v(0, 1.1, -0.1) * s, v(-0.4, 0.5, -0.25) * s], [(0, 1, 2), (0, 2, 3)], "nose" if s != 0.065 else "trim", 10).moved(c, turn(y=-30) @ q)
        m = m + sculpt([(ball(np.array(c) + v(0, 0, -0.012), 0.022), "trim", 0)], 0.008, 30)
    return m


def head_2():
    """Horns, a heavy jaw and a mouth full of embers."""
    parts = [
        (ball((0, 0.44, 0.0), (0.29, 0.34, 0.21)), "skin", 0),
        (box((0, 0.13, -0.06), (0.20, 0.13, 0.13), 0.09), "skin", 0.10),
        (hoop((0, 0.155, -0.205), (0.112, 0.100), 0.034, turn(x=90)), "lip", 0.02),
        (ball((0, 0.40, -0.235), (0.058, 0.090, 0.075)), "nose", 0.03),
        (ball((-0.068, 0.362, -0.205), (0.046, 0.038, 0.05)), "nose", 0.02),
        (ball((0.068, 0.362, -0.205), (0.046, 0.038, 0.05)), "nose", 0.02),
    ]
    for d in (-1, 1):
        parts += [
            # Brows pulled down to the nose.
            (path(curve([(d * 0.03, 0.515, -0.235), (d * 0.12, 0.585, -0.205), (d * 0.25, 0.665, -0.12)], 4), [0.040] * 5 + [0.030] * 4), "brow", 0.02),
            (ball((d * 0.20, 0.33, -0.13), (0.075, 0.06, 0.07)), "cheek", 0.03),
            (ball((d * 0.295, 0.45, 0.0), (0.05, 0.10, 0.07), turn(z=d * -25)), "skin", 0.03),
        ]
    eyes(parts, 0.125, 0.480, -0.205, (0.070, 0.042, 0.09), 22)
    parts += [(ball((0, 0.155, -0.22), (0.098, 0.088, 0.13)), "ink", 0.01, "cut")]
    for y, x in ((0.70, 0.05), (0.75, 0.04)):
        parts += [(path([(-x, y, -0.17), (0, y - 0.03, -0.185), (x, y, -0.17)], 0.008), "", 0.006, "cut")]

    def paint(p, n, mat):
        face = (mat == "skin") & (p[:, 2] < 0.02)
        x, y = np.abs(p[:, 0]), p[:, 1]
        mat[face & (np.abs(x - 0.21 - 0.05 * np.sin(y * 30)) < 0.022) & (y > 0.05) & (y < 0.62)] = "brow"
        mat[face & (x < 0.035) & (y > 0.55)] = "cheek"
        mat[face & (y < 0.045)] = "cheek"
    m = sculpt(parts, 0.0135, 950, paint, 50) + hood(0.27, 0.31, 0.44)
    m = m + sculpt([(ball((0, 0.145, -0.135), (0.075, 0.062, 0.05)), "ember", 0)], 0.014, 70, rough=lambda p: 0.008 * np.sin(p[..., 0] * 80) * np.sin(p[..., 1] * 70))
    for i in range(12):
        a = i / 12 * TAU
        c, s = math.cos(a), math.sin(a)
        r = v(c * 0.090, 0.155 + s * 0.080, -0.222)
        t = v(-s, c, 0) * 0.017
        m = m + hull([r - t, r + t, r + v(0, 0, 0.03), r - v(c, s, 0) * (0.046 if i % 2 else 0.030) + v(0, 0, -0.012)], "teeth")
    for d in (-1, 1):
        p = curve([(d * 0.16, 0.70, -0.06), (d * 0.31, 0.87, -0.10), (d * 0.40, 1.08, -0.10), (d * 0.30, 1.28, -0.20)], 5)
        k = len(p)
        m = m + tube(p, [0.078 * (1 - i / (k - 1)) ** 0.7 + 0.006 + (0.007 if i % 3 == 0 else 0) for i in range(k)], 8, lambda a, b: "teeth" if b > 0.72 else ("brow" if int(b * 15) % 3 else "trim"), smooth=25)
        # A ring through each ear.
        m = m + tube([v(d * 0.335, 0.33, -0.01) + v(0, math.sin(a), math.cos(a)) * 0.05 for a in np.arange(9) / 8 * TAU], 0.010, 4, "brass", caps=False)
    # A beard like flames.
    r = random.Random(2)
    for i in range(9):
        x = (i - 4) * 0.045
        top = v(x, 0.035 - abs(x) * 0.1, -0.15 + abs(x) * 0.3)
        tip = top + v(x * 0.5 + r.uniform(-0.02, 0.02), -0.20 - r.uniform(0, 0.12) + abs(x) * 0.5, -0.04)
        m = m + tube([top, (top + tip) / 2 + v(r.uniform(-0.03, 0.03), 0, -0.03), tip], [0.036, 0.030, 0.003], 5, "brow" if i % 2 else "cheek", caps=False)
    return m


def hand(m_at, frame, mat, claws=0.0, faces=330, size=1.0):
    """An open hand hanging down, a little curled. Its wrist is at the origin."""
    parts = [(ball((0, -0.065, 0), (0.052, 0.062, 0.026)), mat, 0), (stick((0, 0.02, 0), (0, -0.03, 0), 0.036, 0.040), mat, 0.03)]
    nails = Mesh()
    for i in range(4):
        x = -0.036 + i * 0.024
        l = (0.052, 0.060, 0.057, 0.046)[i]
        s = (i - 1.5) * 0.012
        a, b = v(x, -0.112, -0.004), v(x + s, -0.112 - l, -0.018)
        c = b + v(s * 0.6, -l * 0.62, -0.036)
        parts += [(stick(a, b, 0.0155, 0.0145), mat, 0.012), (stick(b, c, 0.0145, 0.0115), mat, 0.008)]
        if claws:
            nails = nails + tube([c + v(0, 0.010, 0.004), c + v(s * 0.5, -claws * 0.6, -0.012), c + v(s, -claws, -0.040)], [0.0125, 0.0085, 0.001], 5, "teeth", caps=False)
    a, b = v(0.040, -0.045, -0.010), v(0.076, -0.085, -0.032)
    c = b + v(0.010, -0.042, -0.020)
    parts += [(stick(a, b, 0.021, 0.017), mat, 0.02), (stick(b, c, 0.017, 0.013), mat, 0.01)]
    if claws:
        nails = nails + tube([c + v(0, 0.01, 0), c + v(0.006, -claws * 0.6, -0.012), c + v(0.008, -claws * 0.9, -0.030)], [0.013, 0.009, 0.001], 5, "teeth", caps=False)
    return (sculpt([(f, q, k) for f, q, k in parts], 0.0062, faces) + nails).moved(m_at, frame, size)


def arm(kind):
    """The right arm. The left one is the same in a mirror."""
    s, e, w = v(0, 0, 0), v(0.25, -0.35, -0.04), v(0.17, -0.66, -0.20)
    line = curve([s, (s + e) / 2 + v(0.02, 0.02, 0), e, (e + w) / 2 + v(0.0, -0.01, 0), w], 3)
    n = len(line)
    r = random.Random(kind + 5)
    fat = [0.125 + 0.018 * math.sin(i * 1.9) + (0.045 if kind == 1 else 0.0) * (i / (n - 1)) ** 2 - (0.035 if kind == 0 else 0) for i in range(n)]
    mats = [["cloth0", "skin"], ["cloth0", "cloth1"], ["cloth0", "cloth0"]][kind]

    def mat(a, b):
        if b > 0.88:
            return "trim"
        return mats[int(b * 6) % 2] if kind != 1 else ("cloth2" if 0.45 < b < 0.7 and a < 0.4 else "cloth0")
    m = tube(line, fat, 10, mat, caps=False, smooth=30)
    # A torn cuff.
    m.pos[-10:] += np.array([[r.uniform(-0.015, 0.015), r.uniform(-0.05, 0.03), r.uniform(-0.015, 0.015)] for _ in range(10)])
    m = m + sculpt([(ball((0.0, 0.0, 0.0), (0.155, 0.135, 0.15)), "cloth0", 0)], 0.02, 110)
    if kind == 0:
        for i, t in enumerate((0.15, 0.4, 0.65)):
            p = line[int(t * (n - 1))]
            q = tatters(0, 0.10, 0.10, 8, 0.20, 0.030, ["cloth1", "cloth2", "trim", "brow"], 60 + i, 0.05)
            m = m + q.moved(p)
    down = (w - e) / np.linalg.norm(w - e)
    side = np.cross(v(0, 0, -1), -down)
    side /= np.linalg.norm(side)
    frame = np.stack([side, -down, np.cross(side, -down)], 1)
    glove = {0: "glove", 1: "glove", 2: "skin"}[kind]
    return m + tube([w - down * 0.03, w + down * 0.045], [0.055, 0.046], 8, glove, caps=False) + hand(w + down * 0.03, frame, glove, 0.085 if kind == 1 else 0.0, size=1.12 if kind != 2 else 1.25)


# ---------- your hands and what they hold ----------
# The grip is at the origin and the weapon points to -z.

def grip(at, left=False, wide=0.024):
    """A gloved hand closed around a rod along z with its lace cuff, and the sleeve behind it as a second piece."""
    g = lambda x, y, z: v(x, y, z)
    parts = [
        (ball(g(0.030, -0.050, 0.004), (0.036, 0.046, 0.066)), "glove", 0),
        (ball(g(0.050, -0.018, -0.004), (0.022, 0.036, 0.066)), "glove", 0.02),
        (stick(g(0.026, -0.060, 0.045), g(0.046, -0.098, 0.150), 0.040, 0.034), "glove", 0.025),
        (ball(g(0.000, -0.052, 0.045), (0.034, 0.030, 0.036)), "glove", 0.02),
    ]
    for i in range(4):
        z = -0.056 + i * 0.0365
        r = (0.0172, 0.0186, 0.0184, 0.0162)[i]
        k = (0.0, 0.004, 0.003, -0.004)[i]
        a, b, c, d = g(0.058, 0.004, z), g(0.040 + k, 0.044 + k, z - 0.002), g(-0.012, 0.050 + k, z - 0.005), g(-0.043, 0.018, z - 0.006)
        parts += [(stick(a, b, r * 1.12, r * 1.06), "glove", 0.012), (stick(b, c, r * 1.04, r), "glove", 0.007), (stick(c, d, r, r * 0.86), "glove", 0.007),
                  (ball(b, r * 1.18), "glove", 0.006)]
    parts += [(stick(g(-0.018, -0.046, 0.040), g(-0.047, -0.012, 0.004), 0.021, 0.0185), "glove", 0.014),
              (stick(g(-0.047, -0.012, 0.004), g(-0.044, 0.012, -0.034), 0.0185, 0.0150), "glove", 0.007)]
    # Seams on the back of the hand.
    for i in range(3):
        z = -0.037 + i * 0.0365
        parts += [(stick(g(0.074, -0.030, z + 0.004), g(0.067, 0.012, z), 0.0022), "seam", 0.002, "cut")]
    m = sculpt(parts, 0.0034, 1500, smooth=60)
    r = random.Random(8)
    way = v(0.075, -0.17, 0.42)
    way /= np.linalg.norm(way)
    a = g(0.045, -0.096, 0.140)
    # Two rows of lace, then the sleeve with its folds.
    side = np.cross(way, v(0, 1, 0))
    side /= np.linalg.norm(side)
    up = np.cross(side, way)

    def ring(c, rad, n, wave, k, seed=0):
        return [c + (side * math.cos(t) + up * math.sin(t)) * rad * (1 + wave * math.sin(t * k + seed)) for t in np.arange(n) / n * TAU]
    for j, (s, l, big) in enumerate(((0.000, -0.050, 0.088), (0.022, -0.030, 0.096))):
        n = 34
        rows = [ring(a + way * s, 0.044, n, 0, 1), ring(a + way * (s + l * 0.55), big * 0.80, n, 0.05, 11, j), ring(a + way * (s + l), big, n, 0.09, 17, j)]
        m = m + sheet(lambda u, w: rows[int(round(w * 2))][int(round(u * n)) % n], n, 2, "lace", wrap=True, smooth=25)
    m = m + tube([a + way * q for q in (0.012, 0.026, 0.044, 0.056)], [0.054, 0.066, 0.066, 0.056], 14, "trimmed", caps=False)
    rings, rad = [], []
    for i in range(11):
        t = i / 10
        rings.append(a + way * (0.05 + t * 0.52) + v(0.10, -0.06, 0) * t * t)
        rad.append(0.056 + 0.075 * t ** 0.8 + 0.009 * math.sin(i * 2.4))
    s = tube(rings, rad, 16, lambda u, w: "sleeve2" if int(u * 8) % 4 == 0 else "sleeve", caps=False, smooth=45)
    s.pos += np.array([[r.uniform(-0.004, 0.004) for _ in range(3)] for _ in s.pos])
    # Buttons along the cuff.
    for i in range(3):
        c = rings[1 + i] + (up * 0.75 - side * 0.66) * rad[1 + i] * 1.02
        s = s + sculpt([(ball(c, 0.0095), "brass", 0)], 0.003, 40)
    return [(k.mirrored() if left else k).moved(at) for k in (m, s)]


def whip(held=True):
    on = lambda z: v(0.0, 0.004 - (z - 0.16) * 0.07, z)
    (mine, sleeve), m = grip((0, 0, 0)) if held else (Mesh(), Mesh()), Mesh()
    zs = np.linspace(0.19, -0.27, 24)
    m = m + tube([on(z) for z in zs], [0.0215 - 0.004 * (i / 23) + 0.0022 * math.sin(i / 23 * math.pi) for i in range(24)], 12, "wood")
    # Leather strips plaited over the front half.
    for k in range(4):
        for d in (-1, 1):
            p = []
            for i in range(25):
                t = i / 24
                a = k / 4 * TAU + d * t * TAU * 1.5
                z = -0.085 - t * 0.165
                r = 0.0205 - 0.003 * t + (0.0016 if (i // 2 + k + (d > 0)) % 2 else -0.0004)
                p.append(on(z) + v(math.cos(a) * r, math.sin(a) * r, 0))
            m = m + tube(p, 0.0042, 4, "leather2" if d > 0 else "leather", flat=0.6, caps=False)
    for z, r, l in ((-0.082, 0.0255, 0.014), (-0.262, 0.0225, 0.018), (0.150, 0.0275, 0.012)):
        m = m + tube([on(z + l / 2), on(z + l / 4), on(z - l / 4), on(z - l / 2)], [r * 0.93, r, r, r * 0.93], 12, "brass")
    # The end of the handle is a small laughing skull.
    c = on(0.225)
    face = [
        (ball(c, (0.034, 0.034, 0.036)), "bone", 0),
        (box(c + v(0, -0.020, 0.018), (0.018, 0.015, 0.018), 0.008), "bone", 0.012),
        (stick(on(0.18), on(0.21), 0.022), "brass", 0.004),
    ]
    for d in (-1, 1):
        face.append((ball(c + v(d * 0.0135, 0.004, 0.034), (0.0095, 0.010, 0.012)), "ink", 0.002, "cut"))
    face += [(ball(c + v(0, -0.010, 0.037), (0.004, 0.006, 0.008)), "ink", 0.001, "cut"), (box(c + v(0, -0.022, 0.038), (0.014, 0.0016, 0.008)), "ink", 0, "cut")]
    m = m + sculpt(face, 0.0026, 420, smooth=50)
    # Ribbons tied under the front ring.
    r = random.Random(3)
    for i in range(4):
        a = -2.4 + i * 0.55
        p = on(-0.245) + v(math.cos(a) * 0.02, math.sin(a) * 0.02, 0)
        l = r.uniform(0.07, 0.12)
        q = [p, p + v(math.cos(a) * 0.02, -l * 0.5, 0.008), p + v(math.cos(a) * 0.016, -l, -0.006)]
        t = v(0.0, 0, 0.0085)
        m = m + Mesh([q[0] - t, q[0] + t, q[1] + t * 1.2, q[1] - t * 1.2, q[2] + t * 0.4, q[2] - t], [(0, 1, 2), (0, 2, 3), (3, 2, 4), (3, 4, 5)], ["trimmed", "sleeve", "lace", "ribbon"][i], 10)
    return [("hand", mine), ("sleeve", sleeve), ("handle", m)]


def shotgun(held=True):
    (mine, sleeve), m = grip((0, -0.052, 0.030)) if held else (Mesh(), Mesh()), Mesh()
    barrels = Mesh()
    for d in (-1, 1):
        x = d * 0.0335
        rings = [(-0.02, 0.0365), (-0.05, 0.0365), (-0.09, 0.0345), (-0.30, 0.0330), (-0.301, 0.0365), (-0.325, 0.0365), (-0.326, 0.0325),
                 (-0.60, 0.0310), (-0.722, 0.0305), (-0.724, 0.0350), (-0.748, 0.0350), (-0.748, 0.0262), (-0.62, 0.0250)]
        mats = ["steel"] * 4 + ["brass", "brass"] + ["steel"] * 3 + ["brass", "brass", "ink"]
        barrels = barrels + lathe(rings, 14, mats, "z").moved((x, 0.045, 0))
        # A hammer like a bird's head.
        p = curve([(x * 0.9, 0.050, 0.055), (x * 0.95, 0.088, 0.074), (x * 0.95, 0.118, 0.072), (x * 0.95, 0.128, 0.050)], 4)
        m = m + tube(p, list(np.linspace(0.013, 0.0055, len(p))), 6, "steel2", flat=0.75)
        m = m + tube([(x * 0.95, 0.120, 0.068), (x * 0.95, 0.140, 0.092)], [0.008, 0.005], 6, "steel2")
        # Engraved plates with a sun on them, and screws.
        c = v(d * 0.0545, 0.004, 0.018)
        m = m + block(c, (0.006, 0.058, 0.115), "brass", bevel=0.004)
        for k in range(10):
            a = k / 10 * TAU
            s, t = math.cos(a), math.sin(a)
            m = m + hull([c + v(d * 0.0045, s * 0.009, t * 0.009), c + v(d * 0.0045, math.cos(a + 0.45) * 0.009, math.sin(a + 0.45) * 0.009), c + v(d * 0.0060, s * 0.012, t * 0.012), c + v(d * 0.0032, math.cos(a + 0.22) * 0.022, math.sin(a + 0.22) * 0.022)], "steel2")
        for z in (-0.028, 0.064):
            m = m + tube([c + v(0, 0.016, z), c + v(d * 0.006, 0.016, z)], 0.0055, 6, "steel2")
    # The rib between the barrels, and a tooth to aim with.
    barrels = barrels + block((0, 0.0745, -0.385), (0.017, 0.010, 0.70), "steel2", bevel=0.003)
    barrels = barrels + sculpt([(ball((0, 0.090, -0.722), (0.0055, 0.011, 0.008)), "tooth", 0)], 0.002, 50)
    # Body.
    m = m + sculpt([
        (box((0, 0.010, 0.020), (0.051, 0.050, 0.085), 0.012), "steel", 0),
        (box((0, 0.050, 0.030), (0.040, 0.026, 0.050), 0.014), "steel", 0.010),
        (box((0, -0.040, 0.060), (0.020, 0.012, 0.050), 0.008), "steel2", 0.008),
    ], 0.0045, 380, smooth=35)
    # The guard and two triggers.
    p = curve([(0, -0.036, -0.030), (0, -0.075, -0.036), (0, -0.092, 0.002), (0, -0.080, 0.040), (0, -0.050, 0.060)], 5)
    m = m + tube(p, 0.0050, 6, "brass", caps=False)
    for z in (-0.008, 0.018):
        m = m + tube(curve([(0, -0.038, z), (0, -0.056, z - 0.006), (0, -0.070, z + 0.004)], 3), 0.0040, 5, "steel2")
    body, m = m, Mesh()
    # The stock: carved wood, cracked once and tied with wire.
    p = curve([(0, 0.018, 0.085), (0, -0.006, 0.150), (0, -0.040, 0.230), (0, -0.075, 0.330), (0, -0.100, 0.440)], 5)
    k = len(p)
    m = m + tube(p, [0.041 - 0.010 * math.sin(min(i / 7, 1) * math.pi) + 0.034 * (i / (k - 1)) ** 1.3 for i in range(k)], 12, "wood", flat=1.12)
    for i in range(5):
        j = 5 + i
        c = p[j]
        ring = [c + v(math.cos(a) * 0.0385, math.sin(a) * 0.0425, math.sin(a) * 0.012) for a in np.arange(13) / 12 * TAU]
        m = m + tube(ring, 0.0032, 4, "brass" if i % 2 else "steel2", caps=False)
    # Marks, one for each parade.
    for i in range(6):
        m = m + block((-0.0365, 0.004 - i * 0.0045, 0.118 + i * 0.013), (0.004, 0.020, 0.0035), "ink", turn(x=-20), 0.001)
    return [("hand", mine), ("sleeve", sleeve), ("barrels", barrels), ("body", body), ("stock", m)]


def pump(held=True):
    """The left hand, and the wood it slides."""
    def f(z):
        return 0.043 + 0.006 * math.sin((z + 0.35) * 14)
    zs = np.linspace(-0.34, -0.57, 16)
    m = tube([(0, 0.002, z) for z in zs], [f(z) + (0.0032 if i % 2 else 0) for i, z in enumerate(zs)], 14, "wood", flat=0.94)
    m = m + tube([(0, 0.002, -0.335), (0, 0.002, -0.348)], 0.047, 14, "brass") + tube([(0, 0.002, -0.562), (0, 0.002, -0.576)], 0.044, 14, "brass")
    if not held:
        return [("wood", m)]
    # The same hand from below: turned, and closed around something thicker.
    out = [("wood", m)]
    for name, h in zip(("hand", "sleeve"), grip((0, 0, 0), True)):
        h.pos = h.pos * v(1.28, 1.28, 1.12)
        out.append((name, h.moved((0.0, -0.008, -0.445), turn(z=-62) @ turn(y=14))))
    return out


def candle_hand():
    """Your left hand with a candlestick. The plate goes on top of it, at the origin."""
    # The rod in the hand points ahead. Here it points up, and the arm comes from below.
    hand, sleeve = (h.moved((0, -0.118, 0), turn(y=-16) @ turn(x=74)) for h in grip((0, 0, 0), True))
    m = lathe([(-0.205, 0.0), (-0.204, 0.040), (-0.190, 0.044), (-0.180, 0.024), (-0.160, 0.022), (-0.070, 0.022), (-0.052, 0.034), (-0.040, 0.022), (-0.010, 0.030), (0.0, 0.0)], 10, "brass", smooth=50)
    return [("hand", hand), ("sleeve", sleeve), ("stick", m)]


def sleeve(top):
    """Half an arm for when you're seen from outside: one long, from the shoulder or the elbow at the origin to -z."""
    r = random.Random(4 + top)
    rad = [0.105, 0.112, 0.108, 0.100, 0.104, 0.096, 0.100, 0.092, 0.086] if top else [0.086, 0.096, 0.092, 0.098, 0.090, 0.092, 0.080, 0.070, 0.058]
    m = tube([(0, 0, -i / 8) for i in range(9)], rad, 10, lambda u, w: ["sleeve", "sleeve", "lace", "trimmed", "sleeve", "sleeve", "ribbon", "sleeve"][min(int(w * 8), 7)], smooth=30)
    # Strips of cloth, like on the rest of you.
    for row in range(2 if top else 1):
        z = -(0.34 + 0.34 * row)
        for i in range(9):
            a = i / 9 * TAU + row * 0.3
            c, s = math.cos(a), math.sin(a)
            o, t = v(c * 0.10, s * 0.10, z), v(-s, c, 0) * 0.030
            l = r.uniform(0.20, 0.30)
            q = [o - t, o + t, o + v(c * 0.045, s * 0.045, -l * 0.6) + t, o + v(c * 0.045, s * 0.045, -l * 0.6) - t, o + v(c * 0.030, s * 0.030, -l)]
            k = ["trimmed", "ribbon", "lace", "sleeve"][(i + row) % 4]
            m = m + Mesh(q, [(0, 1, 2), (0, 2, 3), (3, 2, 4)], k, 10)
    if top:
        m = m + sculpt([(ball((0, 0, 0), (0.135, 0.130, 0.20)), "sleeve", 0), (ball((0, 0.03, 0.05), (0.11, 0.10, 0.12)), "sleeve", 0.02)], 0.02, 160, rough=lambda p: 0.006 * np.sin(p[..., 0] * 60) * np.sin(p[..., 1] * 50 + p[..., 2] * 30))
    return m

def boot():
    """Your leg, stretched out along -z with the sole ahead and the toes up. The knee is at the origin."""
    p = curve([(0, -0.02, 0.16), (0, 0.0, 0.0), (0, 0.004, -0.16), (0, 0.0, -0.30)], 5)
    k = len(p)
    m = tube(p, [0.098 - 0.030 * (i / (k - 1)) + 0.006 * math.sin(i * 2.4) for i in range(k)], 10, "sleeve", flat=0.92)
    # Bells below the knee, as on the street.
    for i in range(7):
        a = i / 7 * TAU
        m = m + sculpt([(ball((math.cos(a) * 0.082, math.sin(a) * 0.076 + 0.002, -0.145), (0.017, 0.017, 0.017)), "brass", 0)], 0.006, 40)
    m = m + tube([(0, 0.004, -0.120), (0, 0.004, -0.170)], [0.080, 0.078], 10, "leather2")
    m = m + sculpt([
        (stick((0, 0.0, -0.20), (0, -0.004, -0.42), 0.070, 0.062), "leather", 0),
        (box((0, 0.045, -0.462), (0.047, 0.112, 0.036), 0.024), "leather", 0.030),
        (ball((0, 0.150, -0.462), (0.053, 0.052, 0.045)), "leather2", 0.012),
        (ball((0, -0.046, -0.450), (0.052, 0.046, 0.050)), "leather2", 0.010),
    ], 0.0055, 520, smooth=35)
    # The sole and its heel, with nails in it.
    m = m + block((0, 0.062, -0.507), (0.098, 0.262, 0.020), "ink", bevel=0.012)
    m = m + block((0, -0.040, -0.524), (0.092, 0.074, 0.026), "leather2", bevel=0.008)
    for x in (-0.026, 0.026):
        for y in (-0.056, -0.024, 0.052, 0.092, 0.132, 0.168):
            z = -0.540 if y < 0 else -0.520
            m = m + tube([(x, y, z + 0.004), (x, y, z - 0.004)], 0.006, 6, "steel")
    # A cuff, folded over, and laces.
    m = m + tube([(0, 0.002, -0.205), (0, 0.002, -0.236)], [0.079, 0.073], 12, "trimmed")
    for i in range(5):
        z = -0.265 - i * 0.034
        m = m + tube([(-0.036, 0.057 + i * 0.004, z), (0.036, 0.059 + i * 0.004, z - 0.016)], 0.0052, 5, "rope")
    return m


# ---------- the candle ----------

def wax():
    """One unit tall. The game shortens it as it burns."""
    r = random.Random(6)
    parts = [(stick((0, 0.02, 0), (0, 0.965, 0), 0.0610, 0.0560), "wax", 0), (ball((0, 0.965, 0), (0.063, 0.028, 0.063)), "wax", 0.02)]
    for i in range(9):
        a = i / 9 * TAU + r.uniform(-0.2, 0.2)
        l = r.uniform(0.18, 0.75)
        w = lambda y, k=0.058: (math.cos(a) * k, y, math.sin(a) * k)
        parts += [(stick(w(0.955), w(0.955 - l), 0.013, 0.010), "wax", 0.012), (ball(w(0.955 - l, 0.061), (0.015, 0.045, 0.015)), "wax", 0.008)]
    parts += [(ball((0, 1.0, 0), (0.040, 0.030, 0.040)), "wax2", 0.01, "cut"), (ball((0, 0.02, 0), (0.095, 0.022, 0.095)), "wax", 0.03)]
    return sculpt(parts, 0.0085, 700, smooth=55)


def plate():
    m = lathe([(-0.02, 0.0), (-0.02, 0.075), (0.0, 0.125), (0.022, 0.135), (0.022, 0.122), (0.004, 0.108), (0.004, 0.0)], 14, "brass")
    return m + tube([v(0.130, 0.008, 0) + v(math.cos(a), math.sin(a), 0) * 0.034 for a in np.arange(11) / 10 * TAU], 0.009, 5, "brass", caps=False)


# ---------- the Neighbour ----------

def neighbour():
    """An ordinary person in ordinary clothes, 1.9 tall. The only bare face in the game."""
    n = noise(4)
    m = sculpt([
        (ball((0, 1.06, 0.0), (0.215, 0.20, 0.145)), "shirt", 0),
        (ball((0, 1.02, -0.055), (0.175, 0.15, 0.135)), "shirt", 0.08),
        (ball((0, 1.36, 0.01), (0.225, 0.19, 0.135)), "shirt", 0.12),
        (stick((-0.20, 1.47, 0.01), (0.20, 1.47, 0.01), 0.070), "shirt", 0.06),
        (stick((-0.225, 1.46, 0.01), (-0.285, 1.20, 0.03), 0.078, 0.080), "shirt", 0.03),
        (stick((0.225, 1.46, 0.01), (0.285, 1.20, 0.03), 0.078, 0.080), "shirt", 0.03),
        (ball((0, 0.91, 0.0), (0.200, 0.12, 0.140)), "trousers", 0.015),
        (stick((-0.105, 0.86, 0), (-0.115, 0.06, 0.01), 0.108, 0.070), "trousers", 0.04),
        (stick((0.105, 0.86, 0), (0.115, 0.06, 0.01), 0.108, 0.070), "trousers", 0.04),
        (box((0, 1.57, -0.02), (0.075, 0.018, 0.075), 0.012, turn(x=12)), "shirt", 0.02),
    ], 0.014, 1300, rough=lambda p: 0.005 * n(p * 5) + 0.003 * np.sin(p[..., 1] * 60 + 9 * p[..., 0]), smooth=45)
    m = m + tube([(math.cos(a) * 0.203, 0.935, math.sin(a) * 0.150 - 0.004) for a in np.arange(19) / 18 * TAU], 0.017, 5, "leather", caps=False) + block((0, 0.935, -0.160), (0.045, 0.036, 0.010), "brass", bevel=0.003)
    for i in range(6):
        y = 1.50 - i * 0.085
        z = -0.142 - 0.045 * math.sin(max(0, min(1, (1.45 - y) / 0.4)) * math.pi * 0.62)
        m = m + sculpt([(ball((0.0, y, z), (0.008, 0.008, 0.006)), "teeth", 0)], 0.003, 20)
    for d in (-1, 1):
        m = m + tube([(d * 0.285, 1.22, 0.03), (d * 0.295, 1.06, 0.02), (d * 0.285, 0.86, -0.03)], [0.048, 0.044, 0.031], 9, "bare", caps=False)
        h = hand((0, 0, 0), None, "bare", faces=300)
        m = m + (h if d > 0 else h.mirrored()).moved((d * 0.285, 0.865, -0.03), turn(x=8, y=d * 70))
        m = m + sculpt([(ball((d * 0.115, 0.045, -0.05), (0.052, 0.045, 0.125)), "leather", 0), (box((d * 0.115, 0.010, -0.05), (0.050, 0.010, 0.125), 0.008), "ink", 0)], 0.010, 130)
    # The face. Plain and friendly, and that's the frightening part.
    c = v(0, 1.735, -0.005)
    parts = [
        (ball(c + v(0, 0.030, 0.012), (0.094, 0.112, 0.112)), "bare", 0),
        (ball(c + v(0, -0.055, -0.020), (0.072, 0.072, 0.080)), "bare", 0.04),
        (ball(c + v(0, -0.105, -0.055), (0.034, 0.024, 0.030)), "bare", 0.025),
        (stick(c + v(0, -0.09, 0.025), c + v(0, -0.21, 0.03), 0.054, 0.062), "bare", 0.03),
        (stick(c + v(0, 0.012, -0.100), c + v(0, -0.030, -0.120), 0.013, 0.018), "bare", 0.014),
        (ball(c + v(-0.016, -0.034, -0.106), 0.011), "bare", 0.008),
        (ball(c + v(0.016, -0.034, -0.106), 0.011), "bare", 0.008),
        (path(curve([c + v(-0.034, -0.064, -0.084), c + v(0, -0.0735, -0.100), c + v(0.034, -0.064, -0.084)], 4), 0.0070), "lips", 0.006),
        (path(curve([c + v(-0.060, 0.034, -0.082), c + v(0, 0.036, -0.102), c + v(0.060, 0.034, -0.082)], 4), 0.013), "bare", 0.02),
    ]
    for d in (-1, 1):
        parts += [
            (ball(c + v(d * 0.052, -0.026, -0.070), (0.026, 0.024, 0.022)), "bare", 0.02),
            (ball(c + v(d * 0.097, -0.002, 0.012), (0.014, 0.032, 0.022), turn(y=d * 25)), "bare", 0.008),
            (ball(c + v(d * 0.034, 0.010, -0.100), (0.020, 0.0125, 0.016)), "bare", 0.006, "cut"),
        ]

    def mouth(p, n, mat):
        # One thin line, a little higher at the ends.
        q = p - c
        line = -0.0735 + 7.5 * q[:, 0] ** 2
        front = (q[:, 2] < -0.05) & (np.abs(q[:, 0]) < 0.040)
        mat[front & (np.abs(q[:, 1] - line) < 0.0022)] = "smile"
    m = m + sculpt(parts, 0.0052, 1300, mouth, smooth=65, deep=3)
    for d in (-1, 1):
        e = c + v(d * 0.034, 0.010, -0.0815)
        m = m + sculpt([(ball(e, 0.0165), "teeth", 0)], 0.004, 80) + sculpt([(ball(e + v(0, 0, -0.0145), (0.0066, 0.0070, 0.0040)), "ink", 0)], 0.0016, 40)
        m = m + tube(curve([c + v(d * 0.014, 0.036, -0.112), c + v(d * 0.036, 0.043, -0.107), c + v(d * 0.060, 0.034, -0.090)], 3), [0.0045, 0.0055, 0.0058, 0.0058, 0.0050, 0.0035, 0.002], 5, "hair", flat=0.7)
    # Hair combed over to one side.
    m = m + sculpt([
        (ball(c + v(0, 0.052, 0.030), (0.099, 0.100, 0.106)), "hair", 0),
        (ball(c + v(-0.020, 0.122, -0.028), (0.078, 0.030, 0.070), turn(z=9)), "hair", 0.02),
        (ball(c + v(0, 0.020, -0.120), (0.120, 0.082, 0.090)), "hair", 0.01, "cut"),
        (box(c + v(0, -0.075, 0.03), (0.2, 0.055, 0.2)), "hair", 0.01, "cut"),
    ], 0.0062, 500, rough=lambda p: 0.0022 * np.sin(p[..., 0] * 210 + p[..., 2] * 60), smooth=35)
    return m


MODELS = {
    "body_0": (body_0, 0.35), "body_1": (body_1, 0.35), "body_2": (body_2, 0.35),
    "head_0": (head_0, 0.22), "head_1": (head_1, 0.22), "head_2": (head_2, 0.22),
    "arm_0": (lambda: arm(0), 0.20), "arm_1": (lambda: arm(1), 0.20), "arm_2": (lambda: arm(2), 0.20),
    "whip": (whip, 0.07), "shotgun": (shotgun, 0.07), "pump": (pump, 0.07), "boot": (boot, 0.08), "candle_hand": (candle_hand, 0.07), "arm_top": (lambda: sleeve(True), 0.12), "arm_low": (lambda: sleeve(False), 0.12),
    "wax": (wax, 0.10), "plate": (plate, 0.10), "neighbour": (neighbour, 0.16),
}

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    # The masks on your belt are the same ones that are printed on the cards.
    from things import MASKS
    MODELS.update({f"mask_{k}": (f, 0.20) for k, f in MASKS.items()})
    # Parts for the weapon in your hand.
    from mounted import HAND
    MODELS.update({k: (f, 0.07) for k, f in HAND.items()})
    for name, (make, reach) in MODELS.items():
        if not only or name in only:
            save(make(), os.path.join(OUT, name + ".obj"), reach)
