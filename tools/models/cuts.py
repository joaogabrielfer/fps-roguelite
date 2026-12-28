"""Every item as a real thing, for its card: cut with a knife in flat planes and painted by hand.

    blender -b --python tools/models/cuts.py            all of them
    blender -b --python tools/models/cuts.py -- drum    only these

Items are painted wood, relics carved wood and old iron, and what is one of a kind is black iron, gold and things that
were alive. Gear is iron and rope. -z is the front. Each hangs from the last point its function gives. Writes data/models/cut_NAME.cut:
"CUT1", the number of triangles, how large one step is, where it hangs, its lowest point, and then for every triangle
its corners, which edges are sharp, what it's painted with, and how much sky each corner sees. The colours are in
frontends/raylib/src/shaders/cut.fs, in the same order as here.
"""
import math
import os
import random
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np
from shapes import *

TAU = math.tau
NAMES = ["red", "dred", "teal", "blue", "ochre", "cream", "ink", "wood", "bare", "dark", "bone", "stain", "rope", "cloth", "gum", "iron", "black", "gold", "rust", "wax", "cane", "weed", "lead"]


def slab(poly, z, thick, mat, cut=0.02):
    """A board: a flat shape with its edges cut off. The shape has to bulge everywhere."""
    p = np.array(poly, float)
    mid = p.mean(0)
    small = mid + (p - mid) * (1 - cut / np.maximum(np.linalg.norm(p - mid, axis=1, keepdims=True), 1e-6) * 1.4)
    h = thick / 2
    pts = [v(*q, z + s * (h - cut)) for q in p for s in (-1, 1)] + [v(*q, z + s * h) for q in small for s in (-1, 1)]
    return hull(pts, mat)


def loop(at, r=0.055, mat="iron", rot=None):
    """A screw eye, where the chain goes."""
    ring = [v(math.cos(a) * r, math.sin(a) * r + r + 0.03, 0) for a in np.linspace(0, TAU, 11)]
    m = tube(ring, 0.017, 5, mat, caps=False) + tube([(0, -0.05, 0), (0, 0.045, 0)], 0.022, 6, mat)
    return m.moved(at, rot)


def limb(points, sizes, mat, n=5, squash=0.8, twist=0.3):
    """Cut out of one stick: every piece between two points is its own set of planes."""
    m = Mesh()
    for i in range(len(points) - 1):
        a, b = v(*points[i]), v(*points[i + 1])
        d = (b - a) / np.linalg.norm(b - a)
        s = np.cross(d, v(0, 0, 1)); s /= np.linalg.norm(s)
        w = np.cross(s, d)
        pts = []
        for q, r in ((a, sizes[i]), (b, sizes[i + 1])):
            for k in range(n):
                t = k / n * TAU + twist
                pts.append(q + s * math.cos(t) * r + w * math.sin(t) * r * squash)
        m = m + hull(pts, mat)
    return m


def wires(ends, to, mat="iron", fat=0.014):
    """Two wires that meet in a ring."""
    m = loop(to, mat="gold" if mat == "gold" else "iron")
    for e in ends:
        m = m + tube([v(*e), v(*to) + v(0, 0.01, 0)], fat, 5, mat)
    return m


def nail(at, mat="iron", rot=None, r=0.035):
    return (lathe([(0.0, r), (0.018, r), (0.03, r * 0.45), (0.03, 0.001)], 6, mat).moved((0, 0, 0), turn(x=-90))).moved(at, rot)


def ribbon(points, wide, mat, side=(1, 0, 0), thick=0.012):
    p = [v(*q) for q in points]
    s = v(*side) * wide / 2
    m = Mesh()
    for i in range(len(p) - 1):
        k = 1.0 if i < len(p) - 2 else 0.8
        m = m + hull([q + d * s * w + v(0, 0, z) for q, w in ((p[i], 1.0), (p[i + 1], k)) for d in (-1, 1) for z in (-thick, thick)], mat)
    return m


# ---------- items: painted wood ----------

def drum():
    """An alfaia, the drum of the maracatu, with a zigzag painted around it."""
    n = 14
    m = lathe([(-0.34, 0.38), (-0.20, 0.42), (0.0, 0.435), (0.20, 0.42), (0.34, 0.38)], n, "red")
    k = 0
    for i, t in enumerate(m.tri):
        y = m.pos[t].mean(0)[1]
        if abs(y) < 0.2:
            m.mat[i] = "cream" if i % 2 == (y > 0) else "teal"
    for y in (-0.36, 0.36):
        s = 1 if y > 0 else -1
        m = m + lathe([(y - 0.055, 0.40), (y - 0.055, 0.475), (y + 0.055, 0.475), (y + 0.055, 0.40)], n, "wood")
        m = m + lathe([(y + s * 0.045, 0.415), (y + s * 0.075, 0.40), (y + s * 0.078, 0.001)], n, "cloth")
        for a in range(7):
            t = (a + 0.5) / 7 * TAU
            m = m + block((math.cos(t) * 0.478, y, math.sin(t) * 0.478), (0.03, 0.075, 0.05), "dark", turn(y=-math.degrees(t)), 0.01)
    at = lambda a, y: v(math.cos(a) * 0.485, y, math.sin(a) * 0.485)
    for i in range(7):
        a, b, c = i / 7 * TAU, (i + 0.5) / 7 * TAU, (i + 1) / 7 * TAU
        m = m + tube([at(a, 0.31), at(b, -0.31)], 0.017, 5, "rope") + tube([at(b, -0.31), at(c, 0.31)], 0.017, 5, "rope")
        q = (at(a, -0.02) + at(b, -0.02)) / 2
        m = m + block(q * 1.02, (0.05, 0.10, 0.05), "dark", turn(y=-math.degrees((a + b) / 2)), 0.012)
    m = m.moved((0, 0, 0), turn(x=-16, z=-10))
    for x, z in ((-0.13, 30), (0.12, -27)):
        s = limb([(0, -0.62, 0), (0, 0.18, 0), (0, 0.40, 0)], [0.030, 0.034, 0.030], "bare", 6, 1) + hull([v(math.cos(a) * r, y, math.sin(a) * r) for y, r in ((0.38, 0.03), (0.42, 0.075), (0.50, 0.080), (0.56, 0.035)) for a in np.arange(7) / 7 * TAU], "red")
        m = m + s.moved((x, 0.04, -0.50), turn(z=z, x=-6))
    return m + wires(((-0.36, 0.42, 0.12), (0.42, 0.26, 0.12)), (0.04, 0.80, 0.06), "rope", 0.018), (0.04, 0.91, 0.06)


def rooster():
    """A toy from the market, on wheels."""
    side = lambda pts, z, w, mat, cut=0.025: slab(pts, z, w, mat, cut)
    m = side([(-0.30, 0.02), (-0.24, -0.17), (-0.02, -0.27), (0.20, -0.22), (0.34, -0.02), (0.30, 0.10), (0.02, 0.08), (-0.18, 0.15)], 0, 0.30, "cream", 0.07)
    m = m + side([(-0.33, 0.06), (-0.10, 0.10), (-0.20, 0.36), (-0.24, 0.46), (-0.38, 0.46), (-0.39, 0.30)], 0, 0.20, "cream", 0.045)
    m = m + side([(-0.44, 0.44), (-0.40, 0.58), (-0.26, 0.60), (-0.18, 0.50), (-0.23, 0.38), (-0.39, 0.37)], 0, 0.18, "cream", 0.04)
    m = m + hull([v(-0.41, 0.52, 0.05), v(-0.41, 0.52, -0.05), v(-0.41, 0.42, 0.05), v(-0.41, 0.42, -0.05), v(-0.60, 0.44, 0)], "ochre")
    for x, h, a in ((-0.38, 0.13, 14), (-0.30, 0.17, 0), (-0.22, 0.13, -16)):
        m = m + side([(-0.05, -0.03), (0.055, -0.03), (0.045, h * 0.6), (0, h), (-0.05, h * 0.6)], 0, 0.06, "red", 0.012).moved((x, 0.59, 0), turn(z=a))
    m = m + side([(-0.46, 0.38), (-0.38, 0.40), (-0.37, 0.26), (-0.42, 0.21), (-0.47, 0.27)], 0, 0.06, "red", 0.012)
    for z in (-1, 1):
        m = m + hull([v(-0.33 + math.cos(a) * r, 0.505 + math.sin(a) * r, z * d) for r, d in ((0.042, 0.085), (0.034, 0.10)) for a in np.arange(6) / 6 * TAU], "ochre")
        m = m + hull([v(-0.335 + math.cos(a) * r, 0.505 + math.sin(a) * r, z * d) for r, d in ((0.022, 0.095), (0.016, 0.112)) for a in np.arange(5) / 5 * TAU], "ink")
        # The collar, and three feathers of a wing, one over the other.
        for i in range(4):
            m = m + side([(-0.045, 0.02), (0.045, 0.02), (0.04, -0.09), (0, -0.15), (-0.04, -0.09)], 0, 0.03, ["red", "teal", "red", "teal"][i], 0.008).moved((-0.33 + i * 0.075, 0.17 - i * 0.012, z * 0.135), turn(z=8 - i * 6))
        for i, c in enumerate(("teal", "ochre", "red")):
            m = m + side([(-0.17, 0.05), (0.06, 0.05), (0.24, -0.02), (0.05, -0.05), (-0.15, -0.04)], 0, 0.035, c, 0.01).moved((0.02, 0.0 - i * 0.075, z * (0.165 - i * 0.004)), turn(z=-6 - i * 7))
    # The tail: boards cut like sickles.
    for i in range(6):
        q = [(0.24, 0.02), (0.36 + 0.02 * i, 0.20 + 0.055 * i), (0.50 - 0.01 * i, 0.27 + 0.075 * i), (0.66 - 0.05 * i, 0.20 + 0.09 * i), (0.72 - 0.07 * i, 0.06 + 0.10 * i)]
        w = [0.035, 0.050, 0.052, 0.040, 0.010]
        for k in range(4):
            a, b = v(*q[k], 0), v(*q[k + 1], 0)
            up = lambda d: v(-d[1], d[0], 0) / max(np.linalg.norm(d), 1e-6)
            na = up((v(*q[k + 1], 0) - v(*q[max(k - 1, 0)], 0))[:2]); nb = up((v(*q[min(k + 2, 4)], 0) - v(*q[k], 0))[:2])
            z = (i - 2.5) * 0.036
            m = m + hull([p + n * s * r + v(0, 0, z + t) for p, n, r in ((a, na, w[k]), (b, nb, w[k + 1])) for s in (-1, 1) for t in (-0.017, 0.017)], ["red", "ochre", "teal", "ink", "red", "ochre"][i])
    m = m + limb([(-0.03, -0.20, 0.06), (-0.03, -0.42, 0.06)], [0.032, 0.026], "ochre", 5) + limb([(0.06, -0.20, -0.06), (0.06, -0.42, -0.06)], [0.032, 0.026], "ochre", 5)
    m = m + block((0.02, -0.45, 0), (0.66, 0.075, 0.26), "teal", bevel=0.018)
    for x in (-0.22, 0.26):
        m = m + tube([(x, -0.50, -0.20), (x, -0.50, 0.20)], 0.018, 6, "iron")
        for z in (-1, 1):
            m = m + lathe([(-0.03, 0.001), (-0.03, 0.095), (0.03, 0.095), (0.03, 0.001)], 9, "ochre", axis="z").moved((x, -0.50, z * 0.165)) + lathe([(-0.036, 0.001), (-0.036, 0.035), (0.036, 0.035), (0.036, 0.001)], 6, "red", axis="z").moved((x, -0.50, z * 0.165))
    return m + wires(((-0.16, 0.12, 0), (0.20, 0.08, 0)), (0.02, 0.86, 0)), (0.02, 0.97, 0)


def key():
    """The handle of it is the front of a church."""
    m = limb([(0, 0.02, 0), (0, -0.62, 0)], [0.052, 0.046], "iron", 6, 1)
    for y, r in ((0.0, 0.085), (-0.09, 0.07), (-0.60, 0.065)):
        m = m + lathe([(y - 0.025, 0.04), (y - 0.018, r), (y + 0.018, r), (y + 0.025, 0.04)], 8, "gold")
    m = m + slab([(0.02, -0.34), (0.24, -0.34), (0.24, -0.42), (0.02, -0.42)], 0, 0.06, "iron", 0.012) + slab([(0.02, -0.46), (0.17, -0.46), (0.17, -0.55), (0.02, -0.55)], 0, 0.06, "iron", 0.012)
    m = m + slab([(0.17, -0.34), (0.24, -0.34), (0.24, -0.50), (0.17, -0.50)], 0, 0.06, "iron", 0.012)
    m = m + slab([(-0.30, 0.04), (0.30, 0.04), (0.30, 0.10), (-0.30, 0.10)], 0, 0.15, "iron", 0.015)
    m = m + slab([(-0.15, 0.09), (0.15, 0.09), (0.15, 0.40), (0, 0.56), (-0.15, 0.40)], 0, 0.10, "cream", 0.015)
    for x in (-0.215, 0.215):
        m = m + slab([(x - 0.075, 0.09), (x + 0.075, 0.09), (x + 0.070, 0.47), (x - 0.070, 0.47)], 0, 0.13, "cream", 0.015)
        m = m + slab([(x - 0.09, 0.45), (x + 0.09, 0.45), (x + 0.09, 0.485), (x - 0.09, 0.485)], 0, 0.15, "teal", 0.008)
        m = m + hull([v(x + a * 0.075, 0.485, b * 0.06) for a in (-1, 1) for b in (-1, 1)] + [v(x, 0.66, 0)], "teal")
        for z in (-1, 1):
            m = m + slab([(x - 0.028, 0.30), (x + 0.028, 0.30), (x + 0.028, 0.38), (x, 0.41), (x - 0.028, 0.38)], z * 0.066, 0.012, "ink", 0.003)
    for z in (-1, 1):
        m = m + slab([(-0.055, 0.10), (0.055, 0.10), (0.055, 0.21), (0, 0.265), (-0.055, 0.21)], z * 0.052, 0.016, "red", 0.004)
        m = m + hull([v(math.cos(a) * 0.05, 0.36 + math.sin(a) * 0.05, z * d) for d in (0.045, 0.062) for a in np.arange(8) / 8 * TAU], "ochre")
    m = m + block((0, 0.60, 0), (0.03, 0.14, 0.03), "gold", bevel=0.006) + block((0, 0.615, 0), (0.10, 0.03, 0.03), "gold", bevel=0.006)
    return m.moved((0, 0, 0), turn(z=-7)) + loop((0.08, 0.655, 0), rot=turn(z=-7)), (0.095, 0.77, 0)


def crackers():
    """One of them has already gone off."""
    m = tube(curve([(0.02, 0.62, 0), (-0.02, 0.35, 0), (0.03, 0.0, 0), (-0.01, -0.35, 0), (0.03, -0.62, 0)], 5), 0.022, 5, "rope")
    for i in range(8):
        d = -1 if i % 2 else 1
        y = 0.44 - i * 0.125
        c = lathe([(0.0, 0.001), (0.0, 0.066), (0.05, 0.074), (0.30, 0.074), (0.35, 0.066), (0.35, 0.001)], 7, ["ink", "red", "red", "red", "ink"] if i != 5 else ["ink", "ink", "dred", "ink", "ink"])
        c = c + lathe([(0.12, 0.074), (0.12, 0.082), (0.23, 0.082), (0.23, 0.074)], 7, "ochre" if i % 3 else "cream") if i != 5 else c
        if i == 5:
            for k in range(6):
                a = k / 6 * TAU
                w, o = v(-math.sin(a), 0, math.cos(a)) * 0.035, v(math.cos(a), 0, math.sin(a))
                c = c + hull([o * 0.065 + v(0, 0.33, 0) + w, o * 0.065 + v(0, 0.33, 0) - w, o * 0.075 + v(0, 0.33, 0), o * (0.13 + 0.03 * (k % 2)) + v(0, 0.43 + 0.05 * (k % 2), 0)], "ink" if k % 2 else "dred")
        c = c + tube([(0, 0, 0), (0, -0.07, 0)], 0.013, 5, "rope")
        m = m + c.moved((d * 0.05, y, (i % 3 - 1) * 0.035), turn(y=(i * 37) % 40 - 20) @ turn(z=-d * (58 + (i * 23) % 14)))
    for i in range(7):
        a = i / 7 * TAU
        o, w = v(math.cos(a), math.sin(a), 0), v(-math.sin(a), math.cos(a), 0) * 0.022
        m = m + hull([v(0, -0.67, 0) + w, v(0, -0.67, 0) - w, v(0, -0.67, 0.025), v(0, -0.67, -0.025), v(0, -0.67, 0) + o * (0.13 if i % 2 else 0.09)], "ochre" if i % 2 else "red")
    return m + loop((0.02, 0.62, 0)), (0.02, 0.73, 0)


def umbrella():
    """For dancing, not for rain. Half closed."""
    n, m = 8, Mesh()
    cols = ["red", "ochre", "teal", "cream"]
    ring = lambda a, r, y: v(math.cos(a) * r, y, math.sin(a) * r)
    for i in range(n):
        a, b = i / n * TAU, (i + 1) / n * TAU
        c = (a + b) / 2
        prof = [(0.0, 0.50), (0.22, 0.42), (0.40, 0.24), (0.50, 0.02)]
        for k in range(3):
            (r0, y0), (r1, y1) = prof[k], prof[k + 1]
            low = 0.0 if k < 2 else 0.05
            pts = [ring(a, r0, y0), ring(b, r0, y0), ring(c, r0 * 0.93, y0 - 0.005), ring(a, r1, y1), ring(b, r1, y1), ring(c, r1 * 0.90, y1 + low)]
            tri = [(0, 2, 3), (2, 5, 3), (2, 1, 5), (1, 4, 5)]
            f = Mesh(pts, tri, cols[i % 4]); m = m + f + Mesh([p - v(0, 0.014, 0) for p in pts], [t[::-1] for t in tri], "dark")
        m = m + tube([ring(a, r, y + 0.006) for r, y in prof], 0.012, 4, "ink") + lathe([(-0.03, 0.001), (0, 0.024), (0.03, 0.001)], 5, "gold").moved(ring(a, 0.505, 0.0))
        for k in range(3):
            t = a + (k + 0.5) / 3 * (b - a)
            m = m + ribbon([ring(t, 0.485, 0.04), ring(t, 0.50, -0.05), ring(t, 0.49, -0.12 - 0.03 * (k == 1))], 0.055, cols[(i + k + 1) % 4], (-math.sin(t), 0, math.cos(t)), 0.004)
    m = m + limb([(0, 0.62, 0), (0, 0.46, 0)], [0.012, 0.030], "gold", 6, 1) + limb([(0, 0.48, 0), (0, -0.52, 0)], [0.022, 0.026], "bare", 6, 1)
    m = m + limb([(0, -0.46, 0), (0, -0.60, 0), (0.05, -0.70, 0), (0.15, -0.70, 0), (0.19, -0.62, 0)], [0.036, 0.038, 0.036, 0.034, 0.028], "red", 6, 1, 0.0)
    return m.moved((0, 0, 0), turn(x=-14, z=9)) + loop((-0.095, 0.585, -0.145)), (-0.095, 0.695, -0.145)


# ---------- relics: carved wood and old iron, never painted ----------

def hand():
    m = hull([v(x, y, z) for x, y, z in ((-0.20, 0.10, 0.05), (0.19, 0.08, 0.05), (-0.20, 0.10, -0.05), (0.19, 0.08, -0.05), (-0.22, -0.02, 0.075), (0.21, -0.06, 0.08), (-0.21, -0.04, -0.07), (0.20, -0.08, -0.085), (-0.12, -0.27, 0.07), (0.12, -0.27, 0.07), (-0.12, -0.27, -0.07), (0.12, -0.27, -0.07))], "bare")
    for x, ls, a, r, bend in ((-0.150, (0.17, 0.12, 0.08), 7, 0.050, 0.02), (-0.050, (0.20, 0.15, 0.09), 2, 0.054, 0.01), (0.052, (0.19, 0.14, 0.09), -2, 0.053, 0.03), (0.148, (0.14, 0.10, 0.07), -9, 0.046, 0.05)):
        p, d = [v(x, 0.07, 0)], turn(z=a)
        for i, l in enumerate(ls):
            p.append(p[-1] + d @ v(0, l, 0) + v(0, 0, -bend * i))
        m = m + limb(p, [r, r * 1.02, r * 0.94, r * 0.62], "bare", 6, 0.92, 0.5)
    m = m + limb([(0.13, -0.18, -0.01), (0.27, -0.03, -0.05), (0.33, 0.10, -0.07), (0.35, 0.18, -0.07)], [0.085, 0.068, 0.056, 0.030], "bare", 6, 0.9, 0.2)
    m = m + limb([(0, -0.24, 0), (0, -0.40, 0), (0, -0.62, 0)], [0.125, 0.105, 0.130], "bare", 8, 0.72, 0.39) + block((0, -0.68, 0), (0.34, 0.11, 0.24), "dark", bevel=0.02)
    # A nail through it, and the ribbon of the wish.
    m = m + nail((0.0, -0.07, -0.085), "iron", turn(z=20, x=9), 0.048)
    for y, r in ((-0.40, 0.115), (-0.44, 0.119)):
        m = m + tube([v(math.cos(a) * r, y + 0.012 * math.sin(a * 2), math.sin(a) * r * 0.82) for a in np.linspace(0, TAU, 13)], 0.021, 5, "red", caps=False)
    m = m + ribbon([(0.03, -0.43, -0.10), (0.09, -0.50, -0.15), (0.10, -0.64, -0.15), (0.15, -0.80, -0.14)], 0.075, "red") + ribbon([(0.0, -0.43, -0.10), (-0.05, -0.51, -0.15), (-0.03, -0.62, -0.16), (-0.07, -0.72, -0.15)], 0.075, "dred")
    for i in range(4):
        m = m + block((-0.105 + i * 0.07, -0.685, -0.121), (0.014, 0.055, 0.008), "ink", turn(z=(i * 31) % 50 - 20))
    return m + loop((-0.02, 0.55, 0)), (-0.02, 0.66, 0)


def bell():
    """It never rang: somebody stuffed its mouth and tied it shut."""
    m = lathe([(-0.32, 0.36), (-0.36, 0.42), (-0.27, 0.41), (-0.16, 0.33), (0.05, 0.27), (0.22, 0.235), (0.32, 0.15), (0.35, 0.001)], 11, ["black", "iron", "iron", "iron", "iron", "iron", "black"])
    m = m + lathe([(0.10, 0.262), (0.10, 0.285), (0.14, 0.28), (0.14, 0.25)], 11, "rust") + lathe([(-0.20, 0.35), (-0.20, 0.385), (-0.16, 0.365), (-0.16, 0.33)], 11, "rust")
    m = m + block((0, 0.39, 0), (0.26, 0.09, 0.12), "dark", bevel=0.02) + block((0, 0.47, 0), (0.12, 0.09, 0.10), "dark", bevel=0.02)
    r = random.Random(4)
    for i in range(10):
        a, q = i / 10 * TAU, 0.20 if i % 2 else 0.10
        c, k = v(math.cos(a) * q, -0.40 - 0.03 * (i % 3), math.sin(a) * q), r.uniform(0.11, 0.15)
        m = m + hull([c + turn(y=r.uniform(0, 90), x=r.uniform(-20, 20)) @ v(x * k, y * k * 0.75, z * k) for x, y, z in ((-1, 0, -.5), (-.5, 0, -1), (.5, 0, -1), (1, 0, -.5), (1, 0, .5), (.5, 0, 1), (-.5, 0, 1), (-1, 0, .5), (-.5, -.9, 0), (.4, -1, .3), (.2, -.8, -.5), (0, .8, 0))], ["cloth", "stain", "cloth"][i % 3])
    prof = [(-0.56, 0.0), (-0.55, 0.20), (-0.47, 0.36), (-0.36, 0.445), (-0.27, 0.43), (-0.16, 0.35), (0.05, 0.29), (0.22, 0.255), (0.32, 0.17), (0.36, 0.05)]
    for a in (25, 85, 145):
        p = [v(x * d, y, 0) for d in (1, -1) for y, x in (prof if d == 1 else prof[::-1])]
        m = m + tube([turn(y=a) @ q for q in p[:10]], 0.024, 5, "rope", caps=False) + tube([turn(y=a) @ q for q in p[10:]], 0.024, 5, "rope", caps=False)
    m = m + tube([v(math.cos(t) * 0.325, -0.04 + 0.012 * math.sin(3 * t), math.sin(t) * 0.325) for t in np.linspace(0, TAU, 16)], 0.026, 5, "rope", caps=False)
    m = m + block((0.0, -0.04, -0.345), (0.10, 0.075, 0.06), "rope", turn(z=12), 0.02) + ribbon([(0.02, -0.06, -0.36), (0.07, -0.16, -0.40), (0.05, -0.27, -0.44)], 0.035, "rope", thick=0.014)
    crack = [(0.05, -0.33), (0.02, -0.22), (0.07, -0.14), (0.03, -0.02), (0.06, 0.06)]
    for i in range(4):
        (x0, y0), (x1, y1) = crack[i], crack[i + 1]
        z = lambda y: -(0.42 + (y + 0.33) * -0.40) * 0.985
        w = 0.022 - i * 0.004
        m = m + hull([v(x0 - w, y0, z(y0) - 0.006), v(x0 + w, y0, z(y0) - 0.006), v(x1 - w * 0.8, y1, z(y1) - 0.006), v(x1 + w * 0.8, y1, z(y1) - 0.006), v(x0, y0, z(y0) + 0.02), v(x1, y1, z(y1) + 0.02)], "ink")
    return m + loop((0, 0.51, 0), 0.06), (0, 0.63, 0)


def saint():
    """Nobody knows which one. The face is gone."""
    m = Mesh()
    ring = lambda y, x, z, n=7, o=0.45: [v(math.cos(a + o) * x, y, math.sin(a + o) * z) for a in np.arange(n) / n * TAU]
    for (y0, x0, z0), (y1, x1, z1) in (((-0.46, 0.25, 0.20), (-0.18, 0.20, 0.155)), ((-0.18, 0.20, 0.155), (0.12, 0.215, 0.15)), ((0.12, 0.215, 0.15), (0.24, 0.11, 0.10))):
        m = m + hull(ring(y0, x0, z0) + ring(y1, x1, z1), "bare")
    m = m + hull(ring(0.20, 0.12, 0.12, 8) + ring(0.36, 0.155, 0.145, 8) + ring(0.50, 0.12, 0.12, 8) + [v(0, 0.60, 0.05)], "wood") + slab([(-0.075, 0.24), (0.075, 0.24), (0.085, 0.38), (0, 0.49), (-0.085, 0.38)], -0.135, 0.03, "ink", 0.008)
    for d in (-1, 1):
        m = m + limb([(d * 0.20, 0.13, 0), (d * 0.23, -0.06, -0.07), (d * 0.04, 0.03, -0.19)], [0.075, 0.075, 0.045], "wood", 6, 0.9)
        m = m + hull([v(d * 0.005, 0.0, -0.20), v(d * 0.05, 0.0, -0.18), v(d * 0.005, 0.0, -0.165), v(d * 0.01, 0.15, -0.215), v(d * 0.03, 0.14, -0.20), v(d * 0.008, 0.14, -0.19)], "bare")
        m = m + hull([v(d * 0.07, 0.0, -0.165), v(d * 0.12, -0.02, -0.14), v(d * 0.10, -0.45, -0.21), v(d * 0.17, -0.45, -0.18), v(d * 0.13, -0.45, -0.24)], "wood")
    m = m + block((0, -0.52, 0), (0.60, 0.13, 0.48), "dark", bevel=0.03)
    for i in range(9):
        if i in (6, 7):
            continue
        a = math.radians(-10 + i * 25)
        o, s = v(math.cos(a), math.sin(a), 0), v(-math.sin(a), math.cos(a), 0)
        m = m + hull([v(0, 0.38, 0.12) + o * 0.17 + s * 0.028, v(0, 0.38, 0.12) + o * 0.17 - s * 0.028, v(0, 0.38, 0.15) + o * 0.17, v(0, 0.38, 0.13) + o * (0.33 + 0.05 * (i % 2))], "gold")
    # What's left of a candle at its feet.
    m = m + lathe([(-0.46, 0.05), (-0.36, 0.045), (-0.35, 0.001)], 7, "wax").moved((0.20, 0, -0.17)) + block((0.20, -0.33, -0.17), (0.012, 0.05, 0.012), "ink")
    return m + loop((0, 0.58, 0.05)), (0, 0.69, 0.05)


# ---------- one of a kind: black iron, gold, and things that were alive ----------

def tooth(h, r, gold=False):
    c = "gold" if gold else "bone"
    m = hull([v(x * r * w, y, z * r * 0.9 * w) for x, z in ((-1, -.55), (-.55, -1), (.55, -1), (1, -.55), (1, .55), (.55, 1), (-.55, 1), (-1, .55)) for y, w in ((-0.02, 0.86), (0.05, 1.0), (0.15, 0.80))], c)
    for x in (-1, 1):
        for z in (-1, 1):
            m = m + hull([v((x * 0.45 + a) * r, y, (z * 0.42 + b) * r) for a in (-.36, .36) for b in (-.36, .36) for y in (0.0, -0.045)], c)
    for d in (-1, 1):
        m = m + limb([(d * r * 0.42, 0.13, 0), (d * r * 0.62, 0.13 + h * 0.55, 0.0), (d * r * 0.50, 0.13 + h, 0)], [r * 0.52, r * 0.36, r * 0.10], "gold" if gold else "stain", 6, 0.95)
    return m


def crown():
    """The roots point up."""
    n = 10
    m = lathe([(-0.17, 0.40), (-0.17, 0.455), (0.03, 0.475), (0.03, 0.42)], n, "black") + lathe([(-0.19, 0.42), (-0.19, 0.48), (-0.15, 0.48), (-0.15, 0.42)], n, "gold")
    r = random.Random(11)
    for i in range(n):
        a = (i + 0.5) / n * TAU
        if i != 2:
            h = (0.25 if i % 3 == 0 else 0.15) + r.uniform(-0.02, 0.03)
            m = m + tooth(h, 0.105 + r.uniform(-0.008, 0.012), i == 7).moved((math.cos(a) * 0.445, 0.0, math.sin(a) * 0.445), turn(y=90 - math.degrees(a)) @ turn(z=r.uniform(-11, 11), x=r.uniform(-12, -3)))
            # Tied on with wire.
            for y in (0.14,):
                w = [v(math.cos(a) * 0.445, y, math.sin(a) * 0.445) + (turn(y=90 - math.degrees(a)) @ v(math.cos(t) * 0.104, 0.012 * math.sin(t), math.sin(t) * 0.094)) for t in np.linspace(0, TAU, 9)]
                m = m + tube(w, 0.009, 4, "gold", caps=False)
        m = m + hull([v(math.cos(a) * q + -math.sin(a) * s * 0.026, -0.065 + u * 0.026, math.sin(a) * q + math.cos(a) * s * 0.026) for q in (0.455, 0.485) for s in (-1, 1) for u in (-1, 1)] , "gold")
    for i in range(5):
        a = -1.9 + i * 0.19
        m = m + hull([v(math.cos(a) * 0.47, -0.17, math.sin(a) * 0.47) + v(math.cos(a + 1.57) * d, y, math.sin(a + 1.57) * d) for d, y in ((-0.02, 0), (0.02, 0), (0.012, -0.05 - 0.05 * (i * 2 % 3)), (-0.012, -0.05 - 0.05 * (i * 2 % 3)))] + [v(math.cos(a) * 0.50, -0.19, math.sin(a) * 0.50)], "dred")
    top = Mesh()
    for i in range(3):
        a = i / 3 * TAU + 0.5
        top = top + tube([v(math.cos(a) * 0.44, 0.0, math.sin(a) * 0.44), v(math.cos(a) * 0.05, 0.66, math.sin(a) * 0.05)], 0.011, 4, "gold")
    return (m + top).moved((0, -0.1, 0), turn(x=-11)) + loop((0, 0.54, -0.13), 0.06, "gold"), (0, 0.66, -0.13)


def strings():
    """The cross a puppet hangs from. Somebody cut themselves loose."""
    m = block((0, 0.42, 0), (0.96, 0.085, 0.10), "black", bevel=0.02) + block((0, 0.50, 0), (0.10, 0.085, 0.62), "black", turn(y=14), 0.02) + block((0, 0.46, 0), (0.17, 0.20, 0.17), "dred", turn(y=8), 0.03)
    for x in (-0.47, 0.47):
        m = m + block((x, 0.42, 0), (0.07, 0.11, 0.125), "gold", bevel=0.015)
    for z in (-0.30, 0.30):
        q = turn(y=14) @ v(0, 0, z)
        m = m + block((q[0], 0.50, q[2]), (0.125, 0.11, 0.06), "gold", turn(y=14), 0.015)
    r = random.Random(6)
    for x, z, l in ((-0.42, 0, 0.55), (-0.20, 0, 0.98), (0.20, 0, 0.34), (0.42, 0, 0.78), (-0.07, -0.27, 0.66), (0.07, 0.27, 0.90)):
        y = 0.38 if z == 0 else 0.46
        p = curve([(x, y, z), (x + r.uniform(-.03, .03), y - l * 0.35, z), (x + r.uniform(-.05, .05), y - l * 0.7, z + 0.02), (x + r.uniform(-.07, .07), y - l, z)], 4)
        m = m + tube(p, 0.018, 5, "rope") + block((x, y + 0.0, z), (0.05, 0.05, 0.135 if z == 0 else 0.05), "rope", bevel=0.01)
        e = p[-1]
        if l > 0.95:
            # One hand is still on it.
            m = m + (hull([v(sx * 0.055, sy, sz * 0.03) for sx in (-1, 1) for sy in (0, -0.12) for sz in (-1, 1)], "bare") + sum((limb([(-0.04 + i * 0.027, -0.11, 0), (-0.045 + i * 0.03, -0.19 - 0.01 * (i in (1, 2)), -0.01), (-0.045 + i * 0.03, -0.23, -0.035)], [0.017, 0.015, 0.009], "bare", 4) for i in range(4)), Mesh()) + limb([(0.05, -0.04, 0), (0.10, -0.10, -0.02)], [0.022, 0.012], "bare", 4) + lathe([(0.0, 0.03), (0.05, 0.035), (0.05, 0.001)], 6, "dred")).moved((e[0], e[1] - 0.04, e[2]), turn(z=6), 1.35)
        else:
            for k in range(4):
                m = m + tube([e, e + v(r.uniform(-.045, .045), -0.07, r.uniform(-.03, .03))], [0.010, 0.003], 3, "rope")
    return m + loop((0, 0.56, 0), 0.06, "gold"), (0, 0.68, 0)


# ---------- more items ----------

def circle(r, n=12, z=0.0, at=(0, 0)):
    return [v(at[0] + math.cos(a) * r, at[1] + math.sin(a) * r, z) for a in np.linspace(0, TAU, n + 1)]


def disc(r, z, thick, mat, n=12, cut=0.02, at=(0, 0)):
    return hull([v(at[0] + math.cos(a) * q, at[1] + math.sin(a) * q, z + s * h) for a in np.arange(n) / n * TAU for q, h in ((r, thick / 2 - cut), (r - cut, thick / 2)) for s in (-1, 1)], mat)


def tooth_out():
    """A back tooth on a thread, with a filling of gold."""
    m = hull([v(x * r, y, z * r * 0.86) for x, z in ((-1, -.5), (-.5, -1), (.5, -1), (1, -.5), (1, .5), (.5, 1), (-.5, 1), (-1, .5)) for y, r in ((-0.02, 0.27), (0.14, 0.335), (0.30, 0.29))], "bone")
    for x, z in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
        m = m + hull([v(x * 0.15 + a, y, z * 0.12 + b) for a, b in ((-.10, -.09), (.10, -.09), (.10, .09), (-.10, .09)) for y in (0.26, )] + [v(x * 0.15 + a * 0.55, 0.37, z * 0.12 + b * 0.55) for a, b in ((-.10, -.09), (.10, -.09), (.10, .09), (-.10, .09))], "bone")
    for x, z, l in ((-0.15, -0.06, 0.52), (0.16, -0.04, 0.44), (0.0, 0.12, 0.40)):
        m = m + limb([(x * 0.95, 0.04, z), (x * 1.15, -0.18, z), (x * 1.05, -l * 0.85, z), (x * 0.7, -l - 0.1, z + 0.02)], [0.135, 0.115, 0.075, 0.018], ["bone", "stain", "gum"][0], 6, 0.9)
        m = m + limb([(x * 1.06, -l * 0.80, z), (x * 0.68, -l - 0.11, z + 0.02)], [0.080, 0.016], "gum", 6, 0.9)
    m = m + slab([(-0.11, 0.17), (0.02, 0.11), (0.12, 0.17), (0.08, 0.27), (-0.07, 0.28)], -0.288, 0.05, "gold", 0.012)
    for y in (-0.01, 0.025):
        m = m + tube([v(math.cos(a) * 0.300, y + 0.012 * math.sin(2 * a), math.sin(a) * 0.262) for a in np.linspace(0, TAU, 13)], 0.017, 5, "red", caps=False)
    m = m + tube(curve([(-0.29, 0.02, -0.05), (-0.36, 0.25, -0.03), (-0.20, 0.50, 0), (0, 0.66, 0)], 4), 0.016, 5, "red") + tube(curve([(0.29, 0.02, -0.05), (0.36, 0.25, -0.03), (0.20, 0.50, 0), (0, 0.66, 0)], 4), 0.016, 5, "red")
    return m + loop((0, 0.63, 0)), (0, 0.75, 0)


def candle_stub():
    """What's left of a candle, on a tin saucer that hangs from three wires."""
    m = lathe([(-0.44, 0.001), (-0.44, 0.22), (-0.40, 0.36), (-0.33, 0.44), (-0.32, 0.41), (-0.38, 0.30), (-0.39, 0.001)], 11, ["black", "iron", "teal", "iron", "iron", "iron"])
    m = m + lathe([(-0.40, 0.21), (-0.34, 0.185), (-0.05, 0.175), (0.05, 0.19), (0.02, 0.12), (-0.02, 0.001)], 9, "wax")
    for i, (a, l) in enumerate(((0.2, 0.26), (1.5, 0.18), (2.7, 0.30), (3.9, 0.15), (4.6, 0.33), (5.4, 0.22))):
        o = v(math.cos(a), 0, math.sin(a))
        m = m + limb([o * 0.165 + v(0, 0.045, 0), o * 0.20 + v(0, 0.02 - l * 0.6, 0), o * 0.205 + v(0, 0.01 - l, 0)], [0.036, 0.034, 0.046], "wax", 5)
    for a in (0.8, 3.3, 5.0):
        m = m + hull([v(math.cos(a + d) * r, -0.385 + h, math.sin(a + d) * r) for d, r, h in ((-.3, .2, .02), (.3, .2, .02), (-.35, .29, 0), (.35, .29, 0), (0, .31, 0), (0, .24, .05))], "wax")
    m = m + limb([(0, -0.02, 0), (0.01, 0.10, 0)], [0.018, 0.014], "ink", 5, 1)
    m = m + hull([v(math.cos(a) * r, y, math.sin(a) * r) for y, r in ((0.07, 0.03), (0.15, 0.075), (0.24, 0.060)) for a in np.arange(6) / 6 * TAU] + [v(0.02, 0.42, 0)], "ochre")
    m = m + hull([v(math.cos(a) * r, y, math.sin(a) * r - 0.035) for y, r in ((0.09, 0.02), (0.15, 0.052), (0.20, 0.04)) for a in np.arange(5) / 5 * TAU] + [v(0.01, 0.30, -0.04)], "wax")
    top = v(0, 0.78, 0)
    for a in (-1.2, 0.9, 2.95):
        m = m + tube([v(math.cos(a) * 0.42, -0.33, math.sin(a) * 0.42), v(math.cos(a) * 0.30, 0.26, math.sin(a) * 0.30), top], 0.013, 5, "iron")
    return m + loop((0, 0.77, 0)), (0, 0.88, 0)


def rum_cake():
    """A slice as thick as a brick, tied up to take home."""
    base = [(-0.02, -0.42), (0.44, 0.24), (-0.46, 0.24)]
    m, cols = Mesh(), ["wood", "gum", "wood", "gum", "wood"]
    y = -0.44
    for i, c in enumerate(cols):
        h = 0.125 if c == "wood" else 0.045
        k = 1.0 if c == "wood" else 0.97
        m = m + hull([v(x * k * q, yy, z * k * q) for x, z in base for yy, q in ((y, 0.985), (y + h * 0.5, 1.0), (y + h, 0.985))], c)
        y += h
    m = m + hull([v(x * q, yy, z * q) for x, z in base for yy, q in ((y - 0.01, 1.03), (y + 0.05, 1.02), (y + 0.075, 0.90))], "cream")
    for x, z, l in ((0.0, -0.40, 0.18), (0.13, -0.20, 0.26), (0.27, 0.00, 0.13), (-0.14, -0.19, 0.12), (-0.28, 0.02, 0.24)):
        m = m + limb([(x * 1.02, y + 0.03, z * 1.02), (x * 1.06, y - l * 0.6, z * 1.06), (x * 1.06, y - l, z * 1.06)], [0.055, 0.045, 0.050], "cream", 5)
    m = m + hull([v(-0.02 + math.cos(a) * r, y + h, 0.02 + math.sin(a) * r) for h, r in ((0.05, 0.05), (0.12, 0.105), (0.20, 0.085), (0.23, 0.03)) for a in np.arange(8) / 8 * TAU], "red")
    m = m + block((0, -0.485, -0.02), (1.02, 0.045, 0.82), "teal", bevel=0.015)
    # String around it, both ways, and up to a bow.
    top = v(0, y + 0.42, 0.02)
    for pts in ([(0.30, -0.51, 0.05), (0.40, 0.02, 0.10), (0.22, y + 0.10, 0.05)], [(-0.30, -0.51, 0.05), (-0.41, 0.02, 0.10), (-0.22, y + 0.10, 0.05)], [(-0.01, -0.51, -0.42), (-0.01, 0.0, -0.45), (-0.01, y + 0.09, -0.34)]):
        m = m + tube([v(*p) for p in pts] + [top], 0.018, 5, "rope")
    for d in (-1, 1):
        m = m + tube(curve([top, top + v(d * 0.12, 0.10, -0.03), top + v(d * 0.21, 0.02, -0.03), top + v(d * 0.10, -0.03, -0.02), top], 3), 0.017, 5, "rope")
    return m.moved((0, 0, 0), turn(x=-12, y=16)) + loop(turn(x=-12, y=16) @ top), turn(x=-12, y=16) @ top + v(0, 0.12, 0)


def rope_belt():
    """Rolled up, with a hook at the end that isn't there to hold trousers."""
    m = Mesh()
    for i, (r, z) in enumerate(((0.36, 0.05), (0.35, -0.045), (0.27, 0.01), (0.26, -0.085))):
        m = m + tube([v(math.cos(a) * r, math.sin(a) * r * 0.95, z + 0.012 * math.sin(a * 3 + i)) for a in np.linspace(0, TAU, 15)], 0.055, 6, "rope", caps=False)
    for a in (0.5, 2.6, 4.71):
        c = v(math.cos(a) * 0.31, math.sin(a) * 0.30, -0.02)
        o, s = v(math.cos(a), math.sin(a), 0), v(-math.sin(a), math.cos(a), 0)
        m = m + hull([c + o * p * 0.125 + s * q * 0.055 + v(0, 0, z) for p in (-1, 1) for q in (-1, 1) for z in (-0.145, 0.115)], "red" if a != 4.71 else "teal")
    m = m + tube(curve([(0.10, -0.30, -0.13), (0.16, -0.50, -0.15), (0.10, -0.68, -0.12)], 4), 0.052, 6, "rope") + tube(curve([(-0.08, -0.30, -0.13), (-0.13, -0.44, -0.16), (-0.10, -0.55, -0.15)], 4), 0.052, 6, "rope")
    m = m + limb([(0.10, -0.64, -0.12), (0.10, -0.74, -0.12)], [0.075, 0.068], "iron", 6, 1)
    m = m + tube(curve([(0.10, -0.72, -0.12), (0.10, -0.84, -0.12), (0.02, -0.92, -0.12), (-0.07, -0.86, -0.12), (-0.07, -0.79, -0.12)], 4), [0.030] * 14 + [0.024, 0.016, 0.006], 6, "iron")
    for i in range(7):
        a = i / 7 * TAU
        m = m + limb([(-0.10 + math.cos(a) * 0.02, -0.56, -0.15 + math.sin(a) * 0.02), (-0.10 + math.cos(a) * 0.07, -0.72 - 0.02 * (i % 2), -0.15 + math.sin(a) * 0.07)], [0.028, 0.010], "rope", 4)
    m = m + tube([v(-0.10 + math.cos(a) * 0.045, -0.575, -0.15 + math.sin(a) * 0.045) for a in np.linspace(0, TAU, 9)], 0.022, 5, "red", caps=False)
    return m + loop((0, 0.39, 0)), (0, 0.51, 0)


def left_glove():
    """Cream leather with a red cuff. The right one is on somebody else."""
    m = hull([v(x, y, z) for x, y, z in ((-0.21, 0.12, 0.06), (0.20, 0.10, 0.06), (-0.21, 0.12, -0.06), (0.20, 0.10, -0.06), (-0.23, -0.02, 0.085), (0.22, -0.05, 0.085), (-0.22, -0.04, -0.09), (0.21, -0.07, -0.10), (-0.15, -0.28, 0.08), (0.15, -0.28, 0.08), (-0.15, -0.28, -0.08), (0.15, -0.28, -0.08))], "cream")
    for x, ls, a, r, bend in ((0.155, (0.16, 0.12, 0.07), -10, 0.056, -0.02), (0.052, (0.19, 0.14, 0.09), -3, 0.060, -0.01), (-0.054, (0.18, 0.13, 0.09), 3, 0.060, 0.05), (-0.155, (0.13, 0.10, 0.07), 11, 0.053, 0.09)):
        p, d = [v(x, 0.08, 0)], turn(z=a)
        for i, l in enumerate(ls):
            p.append(p[-1] + d @ v(0, l, 0) + v(0, 0, -bend * i))
        m = m + limb(p, [r, r * 1.04, r * 0.98, r * 0.66], "cream", 6, 0.95, 0.5)
    m = m + limb([(-0.14, -0.18, -0.01), (-0.29, -0.04, -0.05), (-0.36, 0.08, -0.07), (-0.38, 0.17, -0.07)], [0.090, 0.074, 0.062, 0.034], "cream", 6, 0.9, 0.2)
    # Three seams on the back of it.
    for x, t in ((-0.09, 3), (0.0, 0), (0.09, -3)):
        m = m + block((x, 0.0, -0.093), (0.018, 0.20, 0.02), "stain", turn(z=t), 0.004)
    m = m + limb([(0, -0.26, 0), (0, -0.33, 0), (0, -0.60, 0)], [0.165, 0.175, 0.255], "red", 9, 0.70, 0.35)
    m = m + limb([(0, -0.56, 0), (0, -0.62, 0)], [0.262, 0.270], "ochre", 9, 0.70, 0.35) + limb([(0, -0.28, 0), (0, -0.33, 0)], [0.180, 0.185], "ochre", 9, 0.70, 0.35)
    m = m + disc(0.052, 0, 0.05, "gold", 8, 0.014).moved((0.05, -0.44, -0.165), turn(x=-10))
    for i in range(5):
        a = math.pi * (1.15 + i * 0.175)
        m = m + hull([v(math.cos(a) * 0.25 + d * 0.035, -0.62, math.sin(a) * 0.178) for d in (-1, 1)] + [v(math.cos(a) * 0.23, -0.62, math.sin(a) * 0.15), v(math.cos(a) * 0.255, -0.70, math.sin(a) * 0.18)], "teal" if i % 2 else "ochre")
    return m.moved((0, 0, 0), turn(z=6)) + loop((-0.07, 0.565, -0.02)), (-0.07, 0.68, -0.02)


def loose_button():
    """It came off with a piece of the coat, and the needle is still on the thread."""
    m = disc(0.42, 0, 0.13, "teal", 13, 0.045)
    ring = [v(math.cos(a) * 0.335, math.sin(a) * 0.335, -0.075) for a in np.linspace(0, TAU, 14)]
    m = m + tube(ring, 0.032, 5, "ochre", caps=False) + disc(0.27, -0.05, 0.05, "blue", 11, 0.02)
    holes = [(-0.095, 0.095), (0.095, 0.095), (0.095, -0.095), (-0.095, -0.095)]
    for x, y in holes:
        m = m + disc(0.052, -0.077, 0.014, "ink", 7, 0.004, (x, y))
    for (a, b), (c, d) in ((holes[0], holes[2]), (holes[1], holes[3])):
        m = m + tube([(a, b, -0.075), (a * 0.5, b * 0.5, -0.115), (c * 0.5, d * 0.5, -0.115), (c, d, -0.075)], 0.022, 5, "red")
    m = m + tube(curve([(0.095, -0.095, -0.08), (0.20, -0.30, -0.15), (0.10, -0.50, -0.12), (-0.12, -0.52, -0.10), (-0.16, -0.68, -0.08), (0.02, -0.76, -0.08), (0.12, -0.72, -0.08)], 4), 0.016, 5, "red")
    n = limb([(0, 0.0, 0), (0, 0.05, 0), (0, 0.44, 0)], [0.018, 0.022, 0.003], "iron", 5, 1)
    m = m + n.moved((0.13, -0.70, -0.08), turn(z=-150)) + tube(circle(0.026, 8), 0.010, 4, "iron", caps=False).moved((0.12, -0.69, -0.08))
    for i in range(6):
        a = 0.4 + i * 0.27
        m = m + limb([(math.cos(a) * 0.40, math.sin(a) * 0.40, 0.04), (math.cos(a) * (0.50 + 0.04 * (i % 2)), math.sin(a) * (0.50 + 0.04 * (i % 2)), 0.06)], [0.05, 0.018], "cloth", 4)
    return m.moved((0, 0, 0), turn(y=-10)) + loop((0, 0.42, 0)), (0, 0.54, 0)


def spare_spring():
    """Out of a clock, or a bed. It wants to go off."""
    pts = [v(math.cos(t) * 0.25, 0.42 - t / (TAU * 5.5) * 0.86, math.sin(t) * 0.25) for t in np.linspace(0, TAU * 5.5, 62)]
    m = tube(pts, 0.047, 6, "iron")
    m = m + lathe([(0.42, 0.10), (0.42, 0.31), (0.50, 0.31), (0.52, 0.27), (0.52, 0.001)], 10, "red") + lathe([(-0.54, 0.001), (-0.54, 0.27), (-0.52, 0.31), (-0.44, 0.31), (-0.44, 0.10)], 10, "red")
    m = m + lathe([(0.445, 0.316), (0.445, 0.325), (0.475, 0.325), (0.475, 0.316)], 10, "ochre") + lathe([(-0.495, 0.316), (-0.495, 0.325), (-0.465, 0.325), (-0.465, 0.316)], 10, "ochre")
    m = m + limb([(0, 0.50, 0), (0, 0.60, 0)], [0.075, 0.055], "gold", 6, 1) + limb([(0, -0.50, 0), (0, -0.62, 0), (0, -0.66, 0)], [0.055, 0.075, 0.045], "gold", 6, 1)
    # A label on a thread.
    m = m + tube([(0.24, -0.44, -0.12), (0.34, -0.52, -0.22), (0.38, -0.56, -0.24)], 0.011, 4, "rope") + slab([(-0.09, 0.09), (0.0, 0.15), (0.09, 0.09), (0.09, -0.16), (-0.09, -0.16)], 0, 0.022, "cream", 0.006).moved((0.40, -0.68, -0.25), turn(z=12, y=-14))
    for i in range(3):
        m = m + block((0.40 + 0.012 * i, -0.67 - i * 0.045, -0.266), (0.11 - 0.03 * (i == 2), 0.014, 0.012), "ink", turn(z=12, y=-14))
    return m.moved((0, 0, 0), turn(x=-14, z=7)) + loop((-0.075, 0.57, -0.145)), (-0.075, 0.69, -0.145)


def dancing_shoe():
    """One red shoe. It keeps the beat on its own."""
    side = lambda pts, z, w, mat, cut=0.02: slab(pts, z, w, mat, cut)
    # From the toe on the left to the heel on the right.
    m = side([(-0.50, -0.30), (-0.16, -0.30), (0.16, -0.12), (0.40, 0.04), (0.42, 0.09), (0.12, -0.05), (-0.18, -0.235), (-0.52, -0.245)], 0, 0.27, "dark", 0.012)
    m = m + hull([v(x, y, z * w) for z in (-1, 1) for x, y, w in ((-0.57, -0.24, 0.045), (-0.46, -0.24, 0.125), (-0.14, -0.215, 0.135), (-0.52, -0.17, 0.05), (-0.36, -0.06, 0.085), (-0.13, 0.07, 0.085), (-0.10, -0.02, 0.125))], "red")
    m = m + hull([v(x, y, z * w) for z in (-1, 1) for x, y, w in ((0.12, -0.05, 0.115), (0.40, 0.08, 0.11), (0.47, 0.36, 0.070), (0.34, 0.36, 0.090), (0.17, 0.12, 0.118))], "red")
    for z in (-1, 1):
        m = m + hull([v(x, y, z * 0.122 + d) for x, y in ((-0.16, -0.22), (0.16, -0.04), (0.20, 0.12), (0.0, -0.02), (-0.14, 0.02)) for d in (-0.014, 0.014)], "red")
    m = m + slab([(-0.12, -0.19), (0.14, -0.04), (0.38, 0.10), (0.36, 0.13), (0.12, 0.0), (-0.12, -0.15)], 0, 0.21, "cream", 0.006)
    m = m + limb([(0.38, 0.07, 0), (0.40, -0.18, 0), (0.42, -0.42, 0)], [0.105, 0.062, 0.045], "ochre", 6, 1) + block((0.42, -0.44, 0), (0.11, 0.045, 0.11), "ink", bevel=0.01)
    # The strap, and a flower where it closes.
    m = m + tube(curve([(0.24, 0.10, 0.12), (0.12, 0.23, 0.09), (0.09, 0.27, 0.0), (0.12, 0.23, -0.09), (0.24, 0.10, -0.12)], 4), 0.026, 5, "dred")
    f = Mesh()
    for i in range(6):
        a = i / 6 * TAU
        f = f + hull([v(math.cos(a) * 0.03, math.sin(a) * 0.03, 0), v(math.cos(a - .42) * 0.10, math.sin(a - .42) * 0.10, -0.02), v(math.cos(a + .42) * 0.10, math.sin(a + .42) * 0.10, -0.02), v(math.cos(a) * 0.125, math.sin(a) * 0.125, 0), v(math.cos(a) * 0.07, math.sin(a) * 0.07, -0.05)], "cream" if i % 2 else "teal")
    f = f + disc(0.042, -0.045, 0.05, "ochre", 7, 0.012)
    m = m + f.moved((-0.27, -0.03, -0.12), turn(y=8, x=22)) + f.moved((0.20, 0.13, -0.15), None, 0.62)
    m = m + ribbon([(0.43, 0.32, 0.0), (0.50, 0.46, 0.0), (0.38, 0.58, 0), (0.20, 0.66, 0)], 0.06, "teal", (0, 0, 1)) + ribbon([(0.36, 0.32, 0.0), (0.30, 0.45, 0.0), (0.22, 0.56, 0), (0.18, 0.66, 0)], 0.06, "teal", (0, 0, 1))
    return m.moved((-0.10, 0, 0), turn(z=-6)) + loop((0.145, 0.625, 0)), (0.145, 0.74, 0)


def censer():
    """Smoke for the saints. Swung hard enough it also works on people."""
    n = 10
    m = lathe([(-0.60, 0.001), (-0.60, 0.17), (-0.55, 0.19), (-0.50, 0.10), (-0.43, 0.24), (-0.28, 0.36), (-0.14, 0.38), (-0.11, 0.40), (-0.07, 0.40), (-0.05, 0.36)], n, ["gold", "gold", "ochre", "gold", "red", "red", "gold", "gold", "gold"])
    m = m + lathe([(-0.05, 0.355), (0.06, 0.33), (0.17, 0.23), (0.22, 0.15), (0.24, 0.16), (0.28, 0.16), (0.30, 0.10), (0.40, 0.055), (0.46, 0.001)], n, ["gold", "teal", "teal", "gold", "gold", "gold", "ochre", "gold"])
    for i in range(5):
        a = (i + 0.5) / 5 * TAU - math.pi / 2 - TAU / 10
        o, s = v(math.cos(a), 0, math.sin(a)), v(-math.sin(a), 0, math.cos(a))
        m = m + hull([o * r + s * x + v(0, y, 0) for r, k in ((0.31, 1.0), (0.345, 1.0)) for x, y in ((-0.055, -0.02), (0.055, -0.02), (0.045, 0.07), (0, 0.125), (-0.045, 0.07))], "ink")
        m = m + hull([o * 0.355 + s * x + v(0, y, 0) for x, y in ((-0.05, -0.27), (0.05, -0.27), (0, -0.20), (0, -0.34))] + [o * 0.385 + v(0, -0.27, 0)], "ochre")
    for a in (-1.57, 0.52, 2.62):
        o = v(math.cos(a), 0, math.sin(a))
        p = [o * 0.40 + v(0, -0.09, 0), o * 0.34 + v(0, 0.24, 0), o * 0.17 + v(0, 0.56, 0), v(0, 0.74, 0)]
        for k in range(3):
            d = p[k + 1] - p[k]
            c = max(2, int(np.linalg.norm(d) / 0.085))
            for i in range(c):
                q, w = p[k] + d * (i + 0.5) / c, 0.034 if i % 2 else 0.014
                m = m + limb([q - d / c * 0.52, q, q + d / c * 0.52], [0.012, w, 0.012], "iron", 4, 0.5 if i % 2 else 1.6)
    m = m + tube([(0, 0.45, 0), (0, 0.72, 0)], 0.012, 5, "iron") + disc(0.10, 0, 0.035, "gold", 8, 0.01).moved((0, 0.745, 0), turn(x=90))
    return m + loop((0, 0.75, 0), mat="gold"), (0, 0.87, 0)


def yo_yo():
    m = Mesh()
    for s in (-1, 1):
        m = m + lathe([(s * 0.03, 0.05), (s * 0.05, 0.34), (s * 0.10, 0.40), (s * 0.17, 0.39), (s * 0.21, 0.30), (s * 0.22, 0.001)], 13, ["dark", "red", "red", "ochre", "teal"], axis="z")
        for i in range(5):
            a, w = i / 5 * TAU + math.pi / 2, TAU / 10
            m = m + hull([v(math.cos(a) * 0.24, math.sin(a) * 0.24, s * 0.216), v(math.cos(a - w) * 0.10, math.sin(a - w) * 0.10, s * 0.22), v(math.cos(a + w) * 0.10, math.sin(a + w) * 0.10, s * 0.22), v(0, 0, s * 0.20), v(0, 0, s * 0.255)], "cream")
        m = m + disc(0.05, s * 0.255, 0.04, "red", 7, 0.012)
    m = m + tube([(0, 0, -0.03), (0, 0, 0.03)], 0.09, 8, "rope")
    m = m.moved((0, -0.22, 0))
    m = m + tube(curve([(0.085, -0.22, 0), (0.09, 0.05, 0), (0.05, 0.35, 0), (0, 0.62, 0)], 5), 0.018, 5, "rope")
    m = m + tube(curve([(0.0, 0.62, 0), (-0.13, 0.55, 0), (-0.19, 0.42, 0), (-0.10, 0.34, 0), (0.0, 0.42, 0), (0.0, 0.60, 0)], 4), 0.015, 5, "rope")
    return m + loop((0, 0.60, 0)), (0, 0.72, 0)


def drink():
    """A tall glass, cold, with a piece of the cane in it."""
    n = 9
    m = lathe([(-0.55, 0.001), (-0.55, 0.23), (-0.51, 0.25), (-0.47, 0.235)], n, "teal")
    m = m + lathe([(-0.47, 0.225), (-0.10, 0.262), (0.26, 0.290)], n, ["cane", "cane"]) + lathe([(0.26, 0.286), (0.285, 0.23), (0.29, 0.001)], n, "wax")
    m = m + lathe([(0.26, 0.296), (0.42, 0.310), (0.43, 0.285), (0.29, 0.272)], n, ["teal", "teal", "teal"])
    for i in range(n):
        a = (i + 0.5) / n * TAU
        if i % 2:
            m = m + limb([(math.cos(a) * 0.24, -0.42, math.sin(a) * 0.24), (math.cos(a) * 0.282, 0.16, math.sin(a) * 0.282)], [0.016, 0.018], "wax", 4)
    for x, z, y in ((-0.12, -0.10, 0.32), (0.10, 0.05, 0.34), (-0.02, 0.13, 0.30)):
        m = m + block((x, y, z), (0.16, 0.14, 0.15), "cream", turn(x=x * 170, y=z * 260, z=20), 0.03)
    # The cane, with its knots.
    c = limb([(0, -0.10, 0), (0, 0.28, 0)], [0.062, 0.060], "cane", 6, 1) + limb([(0, 0.27, 0), (0, 0.32, 0)], [0.076, 0.076], "ochre", 6, 1) + limb([(0, 0.31, 0), (0, 0.62, 0)], [0.060, 0.058], "cane", 6, 1) + limb([(0, 0.615, 0), (0, 0.635, 0)], [0.050, 0.040], "cream", 6, 1)
    c = c + hull([v(0.05, 0.30, 0), v(0.09, 0.32, 0.02), v(0.09, 0.32, -0.02), v(0.30, 0.52, 0), v(0.18, 0.46, 0.0)], "weed")
    m = m + c.moved((0.08, 0.10, -0.02), turn(z=-15, x=6))
    m = m + tube([v(math.cos(a) * 0.30, 0.335, math.sin(a) * 0.30) for a in np.linspace(0, TAU, 12)], 0.018, 5, "rope", caps=False)
    m = m + tube(curve([(-0.29, 0.335, 0), (-0.24, 0.62, 0), (-0.02, 0.86, 0)], 4), 0.015, 5, "rope") + tube(curve([(0.29, 0.335, 0.05), (0.33, 0.62, 0.05), (-0.02, 0.86, 0)], 4), 0.015, 5, "rope")
    return m + loop((-0.02, 0.84, 0)), (-0.02, 0.96, 0)


def hook():
    """For one more face on your belt."""
    m = slab([(-0.26, 0.30), (0.26, 0.30), (0.26, 0.46), (-0.26, 0.46)], 0, 0.10, "dark", 0.025) + slab([(-0.21, 0.08), (0.21, 0.08), (0.24, 0.31), (-0.24, 0.31)], 0, 0.075, "red", 0.02)
    for x in (-0.18, 0.18):
        m = m + nail((x, 0.38, -0.05), "gold", None, 0.042)
    for x in (-0.13, 0.0, 0.13):
        m = m + hull([v(x - 0.045, 0.20, -0.036), v(x + 0.045, 0.20, -0.036), v(x, 0.265, -0.036), v(x, 0.135, -0.036), v(x, 0.20, -0.055)], "ochre")
    m = m + limb([(0, 0.10, 0), (0, -0.05, 0)], [0.085, 0.065], "iron", 6, 0.8)
    pts = curve([(0, 0.0, 0), (0, -0.22, 0), (0.17, -0.40, 0), (0.20, -0.62, 0), (0.0, -0.80, 0), (-0.22, -0.68, 0), (-0.26, -0.50, 0), (-0.22, -0.36, 0)], 4)
    k = len(pts)
    m = m + tube(pts, [0.058 - 0.004 * math.sin(i) if i < k - 5 else 0.058 * (k - 1 - i) / 5 + 0.004 for i in range(k)], 7, "iron")
    m = m + hull([v(-0.24, -0.42, 0.03), v(-0.24, -0.42, -0.03), v(-0.10, -0.47, 0), v(-0.225, -0.49, 0.02), v(-0.225, -0.49, -0.02)], "iron")
    m = m + tube([v(math.cos(a) * 0.075, -0.13 + 0.008 * i, math.sin(a) * 0.075) for i, a in enumerate(np.linspace(0, TAU * 2, 17))], 0.018, 5, "red", caps=False)
    return m + loop((0, 0.44, 0)), (0, 0.56, 0)


# ---------- more relics ----------

def lead_sash():
    """Every plate is as heavy as a child. It is worn around the hips."""
    m, k = Mesh(), 11
    for i in range(k):
        a = math.pi * (1.5 + 2 * (i + 0.5) / k)
        r = (0.43, 0.40)
        c, t = v(math.cos(a) * r[0], math.sin(a) * r[1] - 0.05, 0.02 * (i % 2)), math.degrees(a) - 90
        q = slab([(-0.105, -0.135), (0.105, -0.135), (0.12, 0.0), (0.105, 0.135), (-0.105, 0.135), (-0.12, 0.0)], 0, 0.105, "lead", 0.028) + nail((0, 0.085, -0.052), "iron", None, 0.026) + nail((0, -0.085, -0.052), "iron", None, 0.026)
        q = q + [block((0, 0, -0.054), (0.024, 0.09, 0.018), "ink", turn(z=20), 0.003), block((0, 0, -0.054), (0.09, 0.022, 0.018), "ink", turn(z=-14), 0.003), Mesh()][i % 3]
        m = m + q.moved(c, turn(z=t))
        b = math.pi * (1.5 + 2 * i / k)
        m = m + tube(circle(0.05, 8), 0.018, 5, "iron", caps=False).moved((math.cos(b) * r[0], math.sin(b) * r[1] - 0.05, 0.03), turn(z=math.degrees(b), y=60))
    m = m + ribbon([(0.02, -0.44, -0.07), (0.10, -0.58, -0.10), (0.05, -0.72, -0.10), (0.11, -0.84, -0.09)], 0.11, "dred") + ribbon([(-0.03, -0.44, -0.07), (-0.10, -0.56, -0.09), (-0.07, -0.68, -0.10), (-0.13, -0.77, -0.09)], 0.10, "red")
    m = m + hull([v(math.cos(a) * r, -0.46 + math.sin(a) * r * 0.85, z) for a in np.arange(7) / 7 * TAU for r, z in ((0.09, -0.06), (0.05, -0.13))], "dred")
    return m + loop((0, 0.42, 0)), (0, 0.54, 0)


def wedding_rings():
    """Two rings that grew into each other."""
    def ring(r, w, mat, st):
        n = 13
        return lathe([(-w, r), (-w, r + 0.055), (-w * 0.4, r + 0.085), (w * 0.4, r + 0.085), (w, r + 0.055), (w, r), (0, r - 0.012), (-w, r)], n, mat, axis="z")
    a = ring(0.27, 0.075, "gold", 0).moved((-0.17, -0.06, 0), turn(y=26, z=8))
    b = ring(0.23, 0.070, "gold", 0).moved((0.19, -0.13, 0.0), turn(y=-42, x=16))
    m = a + b
    for i in range(5):
        t = 0.6 + i * 0.28
        m = m + block(turn(y=26, z=8) @ v(math.cos(t + 2) * 0.362, math.sin(t + 2) * 0.362, 0) + v(-0.17, -0.06, 0), (0.02, 0.05, 0.10), "ink", turn(y=26, z=8) @ turn(z=math.degrees(t + 2) - 90), 0.004)
    # Thorns where they touch, and a thread that ties them.
    r = random.Random(3)
    for i in range(7):
        c = v(0.03 + r.uniform(-.07, .07), -0.10 + r.uniform(-.13, .12), r.uniform(-.09, .05))
        d = v(r.uniform(-1, 1), r.uniform(-1, 1), r.uniform(-1.2, 0.2)); d /= np.linalg.norm(d)
        m = m + limb([c, c + d * 0.13], [0.040, 0.004], "rust", 4)
    for i in range(3):
        m = m + tube([v(0.03 + math.cos(t) * 0.12, -0.10 + math.sin(t) * (0.10 + 0.02 * i) + 0.02 * i, math.sin(t + i) * 0.10) for t in np.linspace(0, TAU, 11)], 0.020, 5, "red", caps=False)
    m = m + ribbon([(0.03, -0.20, -0.10), (0.00, -0.38, -0.14), (0.06, -0.54, -0.13), (0.02, -0.68, -0.12)], 0.07, "red") + ribbon([(0.05, -0.20, -0.10), (0.13, -0.36, -0.14), (0.12, -0.50, -0.14), (0.18, -0.60, -0.12)], 0.06, "dred")
    m = m + tube([(-0.16, 0.24, 0), (-0.05, 0.42, 0), (0, 0.52, 0)], 0.018, 5, "red") + tube([(0.17, 0.12, 0), (0.08, 0.36, 0), (0, 0.52, 0)], 0.018, 5, "red")
    return m + loop((0, 0.49, 0)), (0, 0.61, 0)


def letter_to_yourself():
    """In your own writing. You don't remember it."""
    m = slab([(-0.46, -0.31), (0.46, -0.31), (0.46, 0.31), (-0.46, 0.31)], 0, 0.075, "cloth", 0.018)
    # The flap, the seams, and the seal.
    m = m + hull([v(-0.445, 0.30, -0.036), v(0.445, 0.30, -0.036), v(-0.445, 0.30, -0.052), v(0.445, 0.30, -0.052), v(0, -0.055, -0.040), v(0, -0.045, -0.072)], "stain")
    for x in (-1, 1):
        m = m + hull([v(x * 0.445, -0.295, -0.037), v(x * 0.445, -0.285, -0.046), v(x * 0.05, 0.0, -0.038), v(x * 0.03, -0.03, -0.045)], "stain")
    s = random.Random(2)
    m = m + hull([v(math.cos(a) * q * (1 + s.uniform(-.10, .14)), -0.04 + math.sin(a) * q * (1 + s.uniform(-.10, .14)), z) for a in np.arange(9) / 9 * TAU for q, z in ((0.125, -0.066), (0.105, -0.105))], "dred")
    m = m + block((0, -0.04, -0.108), (0.03, 0.13, 0.022), "gum", None, 0.006) + block((0, -0.015, -0.108), (0.10, 0.03, 0.022), "gum", None, 0.006)
    # One corner has been in a fire.
    for x, y, w, h in ((0.45, -0.17, 0.05, 0.10), (0.43, -0.25, 0.09, 0.09), (0.36, -0.29, 0.12, 0.06), (0.27, -0.305, 0.10, 0.035)):
        m = m + hull([v(x + a * w, y + b * h, z) for a, b in ((-1, -.3), (-.5, .8), (.6, 1), (.75, -.6), (-.4, -1)) for z in (-0.046, 0.046)], "ink")
    m = m + nail((-0.36, 0.20, -0.038), "iron", turn(z=30, x=12), 0.055)
    m = m + tube([(-0.36, 0.20, -0.09), (-0.20, 0.44, -0.05), (0, 0.62, 0)], 0.015, 5, "red") + tube([(0.38, 0.30, 0), (0.22, 0.48, 0), (0, 0.62, 0)], 0.015, 5, "red")
    m = m + tube([v(0.38 + math.cos(a) * 0.0, 0.30 + math.sin(a) * 0.05, math.cos(a) * 0.06) for a in np.linspace(0, TAU, 9)], 0.014, 5, "red", caps=False)
    return m + loop((0, 0.59, 0)), (0, 0.71, 0)


def drowned_rosary():
    """The sea gave it back."""
    r = random.Random(8)
    m, k = Mesh(), 19
    for i in range(k):
        a = math.pi * (-0.5 + 2 * (i + 0.5) / k)
        c = v(math.cos(a) * 0.36, math.sin(a) * 0.40 + 0.06, 0.02 * math.sin(i * 2.1))
        big = i % 5 == 2
        s = 0.074 if big else 0.052
        m = m + hull([c + v(math.cos(t) * q, y, math.sin(t) * q) for t in np.arange(6) / 6 * TAU + r.uniform(0, 1) for y, q in ((-s, s * 0.45), (0, s), (s, s * 0.45))], "bare" if big else ("dark" if i % 2 else "wood"))
    m = m + tube([v(math.cos(a) * 0.36, math.sin(a) * 0.40 + 0.06, 0) for a in np.linspace(0, TAU, 20)], 0.013, 4, "rope", caps=False)
    for i, y in enumerate((-0.40, -0.48)):
        m = m + hull([v(math.cos(t) * q, y + h, math.sin(t) * q) for t in np.arange(6) / 6 * TAU for h, q in ((-0.05, 0.022), (0, 0.052), (0.05, 0.022))], "bare")
    m = m + block((0, -0.70, 0), (0.085, 0.38, 0.075), "wood", turn(z=3), 0.02) + block((0, -0.64, 0), (0.29, 0.08, 0.075), "wood", turn(z=-4), 0.02) + nail((0, -0.64, -0.038), "rust", None, 0.030)
    # Shells that grew on it, and weed.
    for x, y, s in ((0.10, -0.62, 0.055), (0.05, -0.81, 0.06), (-0.05, -0.75, 0.045), (-0.33, -0.02, 0.05), (0.33, 0.20, 0.055), (0.29, -0.18, 0.042)):
        m = m + hull([v(x + math.cos(t) * q, y + math.sin(t) * q, -0.035 - z) for t in np.arange(7) / 7 * TAU for q, z in ((s, 0), (s * 0.45, s * 1.0))], "bone") + hull([v(x + math.cos(t) * s * 0.28, y + math.sin(t) * s * 0.28, -0.035 - s * z) for t in np.arange(5) / 5 * TAU for z in (0.95, 1.06)], "ink")
    for p, w in (([(-0.33, -0.10, -0.04), (-0.38, -0.27, -0.08), (-0.30, -0.44, -0.06), (-0.36, -0.60, -0.05)], 0.07), ([(-0.28, -0.14, -0.05), (-0.24, -0.32, -0.08), (-0.27, -0.44, -0.07)], 0.05), ([(0.12, -0.64, -0.05), (0.19, -0.78, -0.06), (0.14, -0.92, -0.05)], 0.055)):
        m = m + ribbon(p, w, "weed")
    return m + loop((0, 0.46, 0)), (0, 0.58, 0)


# ---------- more that are one of a kind ----------

def third_arm():
    """From a shop window. The fingers move when nobody looks."""
    m = lathe([(0.44, 0.001), (0.44, 0.15), (0.38, 0.19), (0.32, 0.17), (0.30, 0.13)], 9, ["gold", "gold", "black", "black"])
    m = m + limb([(0, 0.34, 0), (0.02, 0.18, 0), (0.05, -0.04, 0.0)], [0.135, 0.125, 0.088], "bone", 8, 0.95)
    m = m + lathe([(-0.075, 0.001), (-0.075, 0.10), (0.075, 0.10), (0.075, 0.001)], 9, "black", axis="z").moved((0.055, -0.08, 0)) + lathe([(-0.092, 0.001), (-0.092, 0.05), (0.092, 0.05), (0.092, 0.001)], 7, "gold", axis="z").moved((0.055, -0.08, 0))
    d = turn(z=34)
    low = limb([(0, -0.04, 0), (0, -0.20, 0), (0, -0.42, 0)], [0.090, 0.098, 0.062], "bone", 8, 0.92) + limb([(0, -0.41, 0), (0, -0.455, 0)], [0.075, 0.075], "gold", 8, 0.95)
    hand_ = hull([v(x, y, z) for x, y, z in ((-0.06, -0.45, 0.035), (0.06, -0.45, 0.035), (-0.06, -0.45, -0.035), (0.06, -0.45, -0.035), (-0.10, -0.55, 0.03), (0.095, -0.55, 0.03), (-0.10, -0.55, -0.035), (0.095, -0.55, -0.035), (-0.085, -0.65, 0.02), (0.085, -0.65, 0.02), (-0.085, -0.65, -0.03), (0.085, -0.65, -0.03))], "bone")
    for i, (x, l, b) in enumerate(((-0.072, 0.17, -0.05), (-0.024, 0.21, -0.02), (0.026, 0.20, -0.06), (0.074, 0.15, -0.09))):
        p = [(x, -0.64, 0), (x * 1.15, -0.64 - l * 0.42, b * 0.4), (x * 1.2, -0.64 - l * 0.75, b), (x * 1.15, -0.64 - l, b * 1.9)]
        hand_ = hand_ + limb(p, [0.029, 0.028, 0.024, 0.012], "bone", 5) + limb([p[1], (p[1][0], p[1][1] - 0.012, p[1][2])], [0.033, 0.033], "black", 5)
    hand_ = hand_ + limb([(0.08, -0.50, -0.01), (0.15, -0.56, -0.05), (0.17, -0.65, -0.08)], [0.040, 0.032, 0.014], "bone", 5)
    m = m + (low + hand_).moved((0.055, -0.08, 0), d)
    crack = [(-0.02, 0.29), (0.03, 0.22), (0.0, 0.14), (0.05, 0.06)]
    for i in range(3):
        (x0, y0), (x1, y1) = crack[i], crack[i + 1]
        m = m + hull([v(x0 - 0.012, y0, -0.115), v(x0 + 0.012, y0, -0.115), v(x1 - 0.008, y1, -0.10), v(x1 + 0.008, y1, -0.10), v(x0, y0, -0.14 + i * 0.008), v(x1, y1, -0.128 + i * 0.010)], "gold")
    for i in range(4):
        a = -2.2 + i * 0.42
        m = m + ribbon([(math.cos(a) * 0.17, 0.32, math.sin(a) * 0.17), (math.cos(a) * 0.20, 0.20 - 0.03 * (i % 2), math.sin(a) * 0.19), (math.cos(a) * 0.19, 0.10 - 0.07 * (i % 2), math.sin(a) * 0.19)], 0.06, "dred" if i % 2 else "red", (-math.sin(a), 0, math.cos(a)), 0.007)
    return m + loop((0, 0.43, 0), 0.06, "gold"), (0, 0.55, 0)


def understudy():
    """Knows every line you say. Has no face yet."""
    m = hull([v(math.cos(a) * r, y, math.sin(a) * r * 0.92) for y, r in ((0.20, 0.06), (0.27, 0.125), (0.38, 0.150), (0.48, 0.120), (0.53, 0.05)) for a in np.arange(8) / 8 * TAU + 0.39], "bone")
    m = m + hull([v(x, y, z) for x, y, z in ((-0.13, 0.12, 0.08), (0.13, 0.12, 0.08), (-0.13, 0.12, -0.08), (0.13, 0.12, -0.08), (-0.10, -0.14, 0.07), (0.10, -0.14, 0.07), (-0.10, -0.14, -0.07), (0.10, -0.14, -0.07))], "black") + limb([(0, 0.10, 0), (0, 0.23, 0)], [0.05, 0.045], "gold", 6, 1)
    for i in range(3):
        m = m + disc(0.022, -0.085, 0.022, "gold", 6, 0.006, (0, 0.06 - i * 0.07))
    # A collar like a flower.
    for i in range(9):
        a = i / 9 * TAU
        m = m + hull([v(math.cos(a + d) * q, 0.165 + h, math.sin(a + d) * q) for d, q, h in ((-.33, .20, -.02), (.33, .20, -.02), (0, .235, -.035), (0, .06, .03), (-.3, .07, .01), (.3, .07, .01))], "dred" if i % 2 else "red")
    for s, el, ha in ((-1, (-0.27, -0.02, -0.03), (-0.20, 0.22, -0.12)), (1, (0.25, -0.05, 0.0), (0.31, -0.27, -0.05))):
        m = m + limb([(s * 0.14, 0.10, 0), el], [0.052, 0.042], "black", 5) + limb([el, ha], [0.040, 0.034], "black", 5) + hull([v(*el) + v(a, b, c) * 0.05 for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)], "gold")
        m = m + hull([v(*ha) + v(a * 0.036, b, c * 0.026) for a in (-1, 1) for b in (0.05, -0.05) for c in (-1, 1)] + [v(*ha) + v(0, 0.10 if s < 0 else -0.10, 0)], "bone")
        kn, ft = (s * 0.10, -0.38, -0.05 * (s > 0)), (s * 0.12, -0.62, 0.0)
        m = m + limb([(s * 0.065, -0.13, 0), kn], [0.060, 0.045], "black", 5) + limb([kn, ft], [0.042, 0.034], "black", 5) + hull([v(*kn) + v(a, b, c) * 0.048 for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)], "gold")
        m = m + hull([v(*ft) + v(a * 0.04, b, c) for a in (-1, 1) for b, c in ((0.02, 0.04), (-0.05, 0.05), (-0.05, -0.14), (-0.01, -0.12))], "dred")
    # It holds up a mask of gold, but only half of one.
    q = Mesh()
    q = q + hull([v(x, y, z) for x, y, z in ((-0.11, 0.09, 0), (0.0, 0.14, -0.03), (0.0, -0.13, -0.03), (-0.07, -0.10, 0), (-0.12, 0.0, 0), (0, 0.0, -0.065), (0, 0.13, 0.01), (0, -0.12, 0.01), (-0.10, 0.0, 0.02))], "gold") + hull([v(-0.052 + math.cos(a) * 0.030, 0.035 + math.sin(a) * 0.017, z) for a in np.arange(6) / 6 * TAU for z in (-0.056, -0.02)], "ink")
    m = m + q.moved((-0.21, 0.38, -0.15), turn(z=6), 1.25)
    for x in (-0.20, 0.06, 0.31):
        y0 = {-0.20: 0.30, 0.06: 0.51, 0.31: -0.24}[x]
        m = m + tube([(x, y0, -0.05 if x != 0.06 else 0), (x * 0.45, 0.66, 0), (0, 0.80, 0)], 0.009, 4, "rope")
    return m + loop((0, 0.79, 0), 0.055, "gold"), (0, 0.905, 0)


def stage_fright():
    """A stage as large as a birdcage. Somebody is watching from behind the curtain."""
    m = block((0, -0.42, 0), (0.98, 0.13, 0.52), "black", bevel=0.025) + block((0, -0.35, -0.02), (0.90, 0.035, 0.50), "gold", bevel=0.01)
    for x in (-0.42, 0.42):
        m = m + block((x, 0.03, 0), (0.105, 0.76, 0.30), "black", bevel=0.02) + block((x, -0.29, 0), (0.14, 0.07, 0.34), "gold", bevel=0.015) + block((x, 0.36, 0), (0.14, 0.06, 0.34), "gold", bevel=0.015)
    m = m + slab([(-0.52, 0.40), (0.52, 0.40), (0.40, 0.52), (0.0, 0.66), (-0.40, 0.52)], 0, 0.32, "black", 0.025) + slab([(-0.30, 0.445), (0.30, 0.445), (0.0, 0.575)], -0.165, 0.02, "gold", 0.006)
    m = m + block((0, 0.02, 0.10), (0.76, 0.74, 0.05), "ink", bevel=0.0)
    for s in (-1, 1):
        for i in range(5):
            x0 = s * (0.36 - i * 0.068)
            x1 = s * (0.37 - i * 0.050) if i < 4 else s * 0.155
            m = m + limb([(x0, 0.35, -0.02 - 0.03 * (i % 2)), (x0 * 0.98 + x1 * 0.02, 0.05, -0.03 - 0.03 * (i % 2)), (x1, -0.12, -0.02 - 0.03 * (i % 2)), (x0 * 0.5 + x1 * 0.5, -0.33, -0.03 - 0.03 * (i % 2))], [0.043, 0.045, 0.040, 0.050], "red" if i % 2 else "dred", 5)
        m = m + block((s * 0.27, -0.12, -0.08), (0.20, 0.035, 0.05), "gold", turn(z=s * 14), 0.008)
    for i in range(6):
        x = -0.31 + i * 0.124
        m = m + hull([v(x + a, y, z) for z in (-0.12, -0.085) for a, y in ((-0.062, 0.36), (0.062, 0.36), (0.045, 0.27), (0, 0.22), (-0.045, 0.27))], "red" if i % 2 else "dred")
    # Eyes. One pair too many.
    for x, y, r in ((-0.055, 0.09, 0.040), (0.045, 0.085, 0.040), (-0.03, -0.12, 0.030), (0.045, -0.13, 0.030), (0.005, -0.02, 0.026)):
        m = m + hull([v(x + math.cos(a) * r, y + math.sin(a) * r * 0.75, z) for a in np.arange(7) / 7 * TAU for z in (0.03, 0.075)], "bone") + hull([v(x + 0.006 + math.cos(a) * r * 0.42, y + math.sin(a) * r * 0.42, z) for a in np.arange(5) / 5 * TAU for z in (0.022, 0.04)], "ink")
    for x in (-0.30, -0.10, 0.10, 0.30):
        m = m + lathe([(-0.355, 0.001), (-0.355, 0.045), (-0.29, 0.030), (-0.275, 0.001)], 6, "ochre").moved((x, 0.02, -0.22))
    return m + wires(((-0.40, 0.50, 0), (0.40, 0.50, 0)), (0, 0.86, 0), "gold"), (0, 0.97, 0)


def rewound():
    """It strikes thirteen, and then it's twelve again."""
    n = 14
    m = lathe([(-0.16, 0.001), (-0.16, 0.36), (-0.13, 0.42), (0.10, 0.42), (0.15, 0.36), (0.16, 0.001)], n, ["cream", "gold", "black", "black", "black"], axis="z")
    m = m + tube([v(math.cos(a) * 0.385, math.sin(a) * 0.385, -0.155) for a in np.linspace(0, TAU, 15)], 0.034, 5, "gold", caps=False)
    for i in range(12):
        a = i / 12 * TAU
        m = m + block((math.cos(a) * 0.30, math.sin(a) * 0.30, -0.163), (0.07 if i % 3 == 0 else 0.045, 0.026 if i % 3 == 0 else 0.016, 0.012), "ink", turn(z=math.degrees(a)), 0.002)
    for l, a, c, w in ((0.27, 118, "ink", 0.030), (0.19, 200, "ink", 0.038), (0.24, 62, "red", 0.018)):
        q = hull([v(-0.05, -w * 0.5, -0.008), v(-0.05, w * 0.5, -0.008), v(l * 0.7, -w, -0.008), v(l * 0.7, w, -0.008), v(l, 0, -0.008), v(-0.05, 0, 0.008), v(l * 0.7, 0, 0.010)], c)
        m = m + q.moved((0, 0, -0.180 - 0.012 * (c == "red")), turn(z=a))
    m = m + disc(0.038, -0.195, 0.035, "gold", 7, 0.01)
    # An arrow all the way around, against the sun.
    p = [v(math.cos(a) * 0.225, math.sin(a) * 0.225, -0.170) for a in np.linspace(-0.6, 3.6, 11)]
    m = m + tube(p, 0.014, 4, "red")
    e, t = p[-1], p[-1] - p[-2]
    t, s = t / np.linalg.norm(t), v(-t[1], t[0], 0) / np.linalg.norm(t)
    m = m + hull([e + s * 0.055, e - s * 0.055, e + t * 0.10, e + v(0, 0, -0.02), e + v(0, 0, 0.01)], "red")
    for s in (-1, 1):
        b = lathe([(0.0, 0.17), (0.05, 0.165), (0.11, 0.12), (0.14, 0.05), (0.145, 0.001)], 10, "gold") + lathe([(0.0, 0.165), (0.012, 0.001)], 10, "black") + limb([(0, 0.14, 0), (0, 0.18, 0)], [0.03, 0.02], "black", 5, 1)
        m = m + b.moved((s * 0.24, 0.40, 0), turn(z=-s * 30)) + limb([(s * 0.18, 0.34, 0), (s * 0.24, 0.42, 0)], [0.03, 0.03], "black", 5) + limb([(s * 0.24, -0.33, 0), (s * 0.35, -0.53, -0.02)], [0.055, 0.030], "gold", 6, 1)
    m = m + limb([(0, 0.40, 0), (0, 0.56, 0)], [0.020, 0.020], "black", 5, 1) + block((0, 0.58, 0), (0.12, 0.07, 0.07), "gold", None, 0.015)
    m = m + tube(curve([(-0.17, 0.60, 0), (-0.12, 0.72, 0), (0, 0.78, 0), (0.12, 0.72, 0), (0.17, 0.60, 0)], 3), 0.022, 5, "black")
    # The key at the back turns by itself.
    m = m + limb([(0.42, -0.02, 0.0), (0.54, -0.02, 0.0)], [0.028, 0.024], "gold", 5, 1) + sum((tube(circle(0.065, 8), 0.022, 5, "gold", caps=False).moved((0.60, -0.02 + s * 0.075, 0.0)) for s in (-1, 1)), Mesh())
    return m + loop((0, 0.77, 0), 0.055, "gold"), (0, 0.885, 0)


# ---------- for the candle ----------

def fire(at, h, r=0.075, rot=None):
    """A flame in two pieces: ochre around, wax inside. It stands on `at`."""
    m = hull([v(math.cos(a) * q, y * h, math.sin(a) * q) for y, q in ((0, r * 0.4), (0.22, r), (0.48, r * 0.8)) for a in np.arange(6) / 6 * TAU] + [v(r * 0.3, h, 0)], "ochre")
    m = m + hull([v(math.cos(a) * q, y * h, math.sin(a) * q - r * 0.45) for y, q in ((0.05, r * 0.25), (0.22, r * 0.68), (0.36, r * 0.5)) for a in np.arange(5) / 5 * TAU] + [v(r * 0.15, h * 0.64, -r * 0.5)], "wax")
    return m.moved(at, rot)


def bellows():
    """For the kitchen. Painted boards, and red leather between them."""
    out = [(0.0, 0.46), (0.20, 0.40), (0.31, 0.22), (0.31, 0.04), (0.20, -0.18), (0.075, -0.34), (-0.075, -0.34), (-0.20, -0.18), (-0.31, 0.04), (-0.31, 0.22), (-0.20, 0.40)]
    m = Mesh()
    for s in (-1, 1):
        b = slab(out, 0, 0.055, "teal" if s < 0 else "blue", 0.018) + slab([(-0.055, 0.42), (0.055, 0.42), (0.065, 0.66), (-0.065, 0.66)], 0, 0.055, "ochre", 0.016)
        m = m + b.moved((0, 0, s * 0.155), turn(x=s * 11))
    # The leather, in three folds that get smaller to the nozzle.
    ring = lambda k, z: [v(x * k, 0.04 + (y - 0.04) * k, z * (0.30 + 0.70 * (y + 0.34) / 0.80)) for x, y in out]
    for a, b, c in ((-0.150, -0.055, "red"), (-0.055, 0.055, "dred"), (0.055, 0.150, "red")):
        m = m + hull(ring(0.86, a) + ring(1.0, (a + b) / 2) + ring(0.86, b), c)
    # A flower on the front, and nails along its edge.
    f = Mesh()
    for i in range(8):
        a = i / 8 * TAU
        f = f + hull([v(math.cos(a) * 0.045, math.sin(a) * 0.045, 0), v(math.cos(a - .30) * 0.12, math.sin(a - .30) * 0.12, -0.006), v(math.cos(a + .30) * 0.12, math.sin(a + .30) * 0.12, -0.006), v(math.cos(a) * 0.175, math.sin(a) * 0.175, 0), v(math.cos(a) * 0.10, math.sin(a) * 0.10, -0.035)], "cream" if i % 2 else "red")
    f = f + disc(0.055, -0.02, 0.05, "ochre", 8, 0.014)
    for x, y in ((0.0, 0.40), (0.17, 0.345), (0.26, 0.19), (0.26, 0.05), (0.165, -0.14), (-0.17, 0.345), (-0.26, 0.19), (-0.26, 0.05), (-0.165, -0.14)):
        f = f + nail((x, y, 0.0), "gold", None, 0.026)
    m = m + f.moved((0, 0.12, -0.190), turn(x=-11))
    m = m + limb([(0, -0.30, 0), (0, -0.40, 0)], [0.105, 0.085], "wood", 8, 0.9) + limb([(0, -0.39, 0), (0, -0.72, 0)], [0.052, 0.030], "iron", 7, 1) + limb([(0, -0.70, 0), (0, -0.745, 0)], [0.044, 0.044], "gold", 7, 1)
    # What it's for.
    m = m + fire((0.0, -0.80, 0.0), 0.17, 0.045, turn(z=180))
    return m.moved((0, 0, 0), turn(y=24, z=7)) + wires(((-0.05, 0.62, -0.14), (-0.10, 0.62, 0.14)), (-0.08, 0.80, 0), "rope", 0.018), (-0.08, 0.91, 0)


def candles():
    """A pound of them, from the candle maker, tied up to take home."""
    m = Mesh()
    r = random.Random(12)
    for i, (x, z, h) in enumerate(((0.0, -0.16, 0.44), (-0.17, -0.08, 0.30), (0.17, -0.08, 0.36), (-0.12, 0.11, 0.50), (0.12, 0.11, 0.42), (0.0, 0.0, 0.56))):
        c = limb([(0, -0.50, 0), (0, 0.0, 0), (0, h, 0)], [0.100, 0.096, 0.082], ["cream", "wax"][i % 2], 7, 1, i * 0.4) + limb([(0, h - 0.01, 0), (0, h + 0.03, 0)], [0.080, 0.030], "wax", 7, 1, i * 0.4)
        c = c + limb([(0, h, 0), (0.01, h + 0.07, 0), (0.035, h + 0.11, 0)], [0.013, 0.012, 0.009], "ink", 4, 1)
        for k in range(2):
            a, l = r.uniform(-2.8, -0.3), r.uniform(0.08, 0.24)
            c = c + limb([(math.cos(a) * 0.078, h - 0.01, math.sin(a) * 0.078), (math.cos(a) * 0.095, h - l * 0.6, math.sin(a) * 0.095), (math.cos(a) * 0.098, h - l, math.sin(a) * 0.098)], [0.024, 0.021, 0.030], "wax", 5)
        m = m + c.moved((x, 0, z), turn(z=-x * 16, x=z * 16))
    # Red paper around them, and string over that.
    ring = lambda q, y: [v(math.cos(a) * 0.285 * q, y, math.sin(a) * 0.265 * q) for a in np.arange(9) / 9 * TAU + 0.35]
    m = m + hull(ring(0.98, -0.34) + ring(1.0, -0.05), "red") + hull(ring(1.02, -0.30) + ring(1.03, -0.26), "ochre") + hull(ring(1.03, -0.13) + ring(1.04, -0.09), "ochre")
    m = m + tube([v(math.cos(a) * 0.300, -0.195 + 0.010 * math.sin(a * 3), math.sin(a) * 0.280) for a in np.linspace(0, TAU, 15)], 0.022, 5, "rope", caps=False)
    for s in (-1, 1):
        m = m + tube(curve([(0, -0.195, -0.29), (s * 0.09, -0.13, -0.33), (s * 0.14, -0.19, -0.33), (s * 0.06, -0.23, -0.31), (0, -0.195, -0.29)], 3), 0.017, 5, "rope") + tube([(0, -0.195, -0.29), (s * 0.05, -0.32, -0.32), (s * 0.06, -0.42, -0.31)], 0.016, 5, "rope")
    return m + wires(((-0.29, -0.15, 0), (0.29, -0.15, 0)), (0, 0.80, 0), "rope", 0.018), (0, 0.91, 0)


def second_wick():
    """Lit at both ends. It doesn't last, and it's worth it."""
    n = 9
    m = Mesh()
    cols = ["cream", "red", "cream", "teal", "cream", "red", "cream"]
    for i, c in enumerate(cols):
        x0, x1 = -0.42 + i * 0.12, -0.30 + i * 0.12
        r = 0.105 if c == "cream" else 0.112
        m = m + limb([(x0, 0, 0), (x1, 0, 0)], [r, r], c, n, 1, 0.2)
    for s in (-1, 1):
        m = m + limb([(s * 0.40, 0, 0), (s * 0.46, 0.0, 0)], [0.105, 0.075], "wax", n, 1, 0.2)
        m = m + limb([(s * 0.44, 0, 0), (s * 0.52, 0.02, 0), (s * 0.55, 0.06, 0)], [0.020, 0.018, 0.014], "ink", 5, 1)
        m = m + fire((s * 0.555, 0.03, 0), 0.36, 0.085, turn(z=-s * 16))
        # The ends drip.
        for x, l, z in ((0.43, 0.20, -0.05), (0.36, 0.33, -0.07), (0.28, 0.15, -0.08), (0.39, 0.13, 0.07)):
            m = m + limb([(s * x, -0.05, z), (s * x, -0.07 - l * 0.6, z * 1.1), (s * x, -0.08 - l, z * 1.1)], [0.036, 0.030, 0.042], "wax", 5)
    for x in (-0.15, 0.15):
        for d in (-0.02, 0.02):
            m = m + tube([v(x + d, math.cos(a) * 0.125, math.sin(a) * 0.125) for a in np.linspace(0, TAU, 11)], 0.018, 5, "rope", caps=False)
    m = m.moved((0, -0.12, 0), turn(z=-8, y=-12))
    return m + wires(((-0.15, 0.03, 0), (0.15, -0.01, 0)), (0, 0.46, 0), "rope", 0.018), (0, 0.57, 0)


def snuffer():
    """A little hat for a flame, on a long handle."""
    n = 9
    m = lathe([(-0.18, 0.225), (-0.18, 0.265), (-0.12, 0.262), (-0.10, 0.225), (0.05, 0.165), (0.17, 0.090), (0.22, 0.060), (0.24, 0.080), (0.29, 0.080), (0.34, 0.040), (0.37, 0.001)], n, ["gold", "gold", "gold", "ochre", "ochre", "ochre", "gold", "red", "red", "gold"]) + lathe([(-0.18, 0.226), (0.0, 0.15), (0.14, 0.001)], n, "ink")
    m = m.moved((-0.20, -0.33, 0))
    # The arm from the hat up to the wood.
    m = m + tube(curve([(-0.045, -0.20, 0), (0.06, -0.17, 0), (0.11, -0.08, 0), (0.10, 0.04, 0)], 4), 0.026, 6, "gold")
    h = Mesh()
    for i, (y0, y1, r0, r1, c) in enumerate(((0.0, 0.05, 0.060, 0.060, "gold"), (0.05, 0.20, 0.044, 0.056, "red"), (0.20, 0.24, 0.062, 0.062, "cream"), (0.24, 0.42, 0.056, 0.048, "teal"), (0.42, 0.46, 0.058, 0.058, "cream"), (0.46, 0.60, 0.046, 0.054, "red"), (0.60, 0.67, 0.066, 0.040, "ochre"))):
        h = h + limb([(0, y0, 0), (0, y1, 0)], [r0, r1], c, 7, 1)
    m = m + h.moved((0.10, 0.02, 0), turn(z=5))
    # Smoke, and the candle it was too late for.
    for i in range(3):
        a = 0.9 + i * 2.1
        q = curve([(-0.20 + math.cos(a) * 0.15, -0.51, math.sin(a) * 0.15), (-0.20 + math.cos(a) * 0.29, -0.43, math.sin(a) * 0.27), (-0.20 + math.cos(a) * 0.25, -0.25 + 0.05 * i, math.sin(a) * 0.24), (-0.20 + math.cos(a) * 0.32, -0.10 + 0.09 * i, math.sin(a) * 0.26)], 4)
        m = m + tube(q, [0.036 * (1 - j / len(q)) + 0.005 for j in range(len(q))], 5, "stain")
    m = m + lathe([(-0.86, 0.001), (-0.86, 0.095), (-0.60, 0.090), (-0.585, 0.05), (-0.60, 0.001)], 8, "wax").moved((-0.20, 0, 0)) + limb([(-0.20, -0.61, 0), (-0.19, -0.52, 0)], [0.016, 0.012], "ink", 5, 1)
    for a, l in ((-1.9, 0.12), (-1.0, 0.19), (-2.7, 0.08)):
        m = m + limb([(-0.20 + math.cos(a) * 0.085, -0.60, math.sin(a) * 0.085), (-0.20 + math.cos(a) * 0.10, -0.62 - l, math.sin(a) * 0.10)], [0.030, 0.034], "wax", 5)
    return m + loop((0.042, 0.67, 0)), (0.042, 0.78, 0)


def black_wick():
    """An iron stand with a wick on it as long as a street. It was never made to go out."""
    m = Mesh()
    # Wound up, six times around a piece of wood.
    m = m + lathe([(-0.40, 0.001), (-0.40, 0.30), (-0.35, 0.33), (-0.32, 0.30), (-0.32, 0.07)], 10, ["black", "iron", "iron", "iron"]) + limb([(0, -0.34, 0), (0, 0.10, 0)], [0.080, 0.070], "dark", 7, 1)
    pts = [v(math.cos(t) * (0.21 - 0.010 * t / TAU), -0.275 + t / TAU * 0.070, math.sin(t) * (0.21 - 0.010 * t / TAU)) for t in np.linspace(0, TAU * 4.6, 52)]
    m = m + tube(pts, 0.046, 6, "ink")
    e = pts[-1]
    up = curve([e, e + v(-0.02, 0.10, -0.05), v(-0.03, 0.28, -0.07), v(0.0, 0.42, -0.01), v(0.02, 0.50, 0.0)], 4)
    m = m + tube(up, [0.046] * (len(up) - 4) + [0.042, 0.036, 0.030, 0.020], 6, "ink")
    # A claw of iron holds its end up, and it still glows.
    for a in (0.6, 2.7, 4.8):
        m = m + limb([(math.cos(a) * 0.29, -0.34, math.sin(a) * 0.29), (math.cos(a) * 0.31, 0.05, math.sin(a) * 0.31), (math.cos(a) * 0.16, 0.31, math.sin(a) * 0.16), (math.cos(a) * 0.055, 0.40, math.sin(a) * 0.055)], [0.028, 0.026, 0.024, 0.016], "iron", 5, 1)
        m = m + limb([(math.cos(a) * 0.27, -0.36, math.sin(a) * 0.27), (math.cos(a) * 0.35, -0.46, math.sin(a) * 0.35), (math.cos(a) * 0.38, -0.56, math.sin(a) * 0.38)], [0.050, 0.038, 0.018], "rust", 5, 1)
    m = m + hull([v(0.02 + math.cos(a) * r, 0.50 + y, math.sin(a) * r) for y, r in ((-0.03, 0.020), (0.015, 0.038), (0.045, 0.022)) for a in np.arange(6) / 6 * TAU], "red") + hull([v(0.02 + math.cos(a) * r, 0.52 + y, math.sin(a) * r - 0.012) for y, r in ((-0.01, 0.018), (0.03, 0.022)) for a in np.arange(5) / 5 * TAU], "ochre")
    m = m + tube([v(math.cos(a) * 0.305, 0.02, math.sin(a) * 0.305) for a in np.linspace(0, TAU, 14)], 0.020, 5, "rust", caps=False)
    m = m + ribbon([(0.10, 0.0, -0.31), (0.13, -0.14, -0.36), (0.08, -0.29, -0.38), (0.13, -0.44, -0.37)], 0.065, "red") + ribbon([(0.07, 0.0, -0.31), (0.03, -0.12, -0.36), (0.05, -0.25, -0.37)], 0.055, "dred")
    top = v(0.0, 0.80, 0)
    for a in (0.6, 2.7, 4.8):
        m = m + tube([v(math.cos(a) * 0.305, 0.03, math.sin(a) * 0.305), v(math.cos(a) * 0.20, 0.48, math.sin(a) * 0.20), top], 0.012, 5, "iron")
    return m + loop((0, 0.79, 0)), (0, 0.90, 0)


# ---------- gear: iron and rope ----------

def greased_soles():
    """Two iron soles, and more tallow than anybody needs."""
    out = [(-0.045, 0.40), (0.05, 0.42), (0.135, 0.34), (0.165, 0.20), (0.135, 0.02), (0.095, -0.12), (0.115, -0.30), (0.085, -0.42), (-0.005, -0.46), (-0.085, -0.42), (-0.105, -0.30), (-0.075, -0.12), (-0.115, 0.04), (-0.135, 0.20), (-0.115, 0.33)]
    def sole(flip, drips):
        p = [(x * flip, y) for x, y in out]
        toe, heel = [q for q in p if q[1] > -0.13], [q for q in p if q[1] < -0.11]
        s = slab(toe, 0, 0.075, "iron", 0.018) + slab(heel, -0.012, 0.115, "iron", 0.018)
        for x, y in ((0.02, 0.34), (0.105, 0.20), (-0.085, 0.20), (0.07, 0.03), (-0.06, 0.03)):
            s = s + nail((x * flip, y, -0.037), "rust", None, 0.022)
        for x, y in ((0.06, -0.34), (-0.055, -0.34), (0.0, -0.23)):
            s = s + nail((x * flip, y, -0.068), "rust", None, 0.022)
        # Tallow: a thick layer, and what runs down from it.
        s = s + hull([v((0.02 + math.cos(a) * r * 0.110) * flip, 0.17 + math.sin(a) * r * 0.13, z) for a in np.arange(8) / 8 * TAU + 0.2 for r, z in ((1.0, -0.036), (0.62, -0.072))], "wax")
        for x, y, l, w in drips:
            s = s + limb([(x * flip, y, -0.050), (x * flip, y - l * 0.6, -0.055), (x * flip, y - l, -0.062)], [w, w * 0.75, w * 1.15], "wax", 5)
        # Rope to tie them on.
        for y, w in ((0.27, 0.160), (-0.20, 0.125)):
            s = s + tube([v(math.cos(a) * w + 0.015 * flip, y + 0.02 * math.sin(a * 2), 0.055 + math.sin(a) * 0.105) for a in np.linspace(0, TAU, 12)], 0.022, 5, "rope", caps=False)
        return s
    a = sole(1, ((0.00, 0.10, 0.26, 0.034), (0.075, 0.12, 0.40, 0.030), (-0.055, 0.10, 0.17, 0.028), (0.03, -0.36, 0.26, 0.030)))
    b = sole(-1, ((0.02, 0.10, 0.34, 0.034), (-0.06, 0.12, 0.24, 0.028), (0.08, 0.12, 0.15, 0.028), (-0.02, -0.38, 0.17, 0.030)))
    m = a.moved((-0.19, -0.13, -0.03), turn(z=10, y=-14)) + b.moved((0.20, -0.18, 0.04), turn(z=-9, y=12))
    return m + wires(((-0.25, 0.25, 0.10), (0.26, 0.20, 0.14)), (0, 0.60, 0.04), "rope", 0.024), (0, 0.71, 0.04)


def false_step():
    """The iron foot a shoemaker works on. The other one is only wax, and stays where you were."""
    def foot(mat, sole):
        f = hull([v(x, y, z * w) for z in (-1, 1) for x, y, w in ((-0.42, -0.15, 0.055), (-0.36, -0.15, 0.10), (-0.12, -0.15, 0.115), (-0.40, -0.08, 0.055), (-0.24, 0.00, 0.075), (0.02, 0.12, 0.070), (0.03, -0.13, 0.075))], mat)
        f = f + hull([v(x, y, z * w) for z in (-1, 1) for x, y, w in ((-0.02, 0.12, 0.070), (-0.02, -0.13, 0.075), (0.18, -0.15, 0.085), (0.26, -0.13, 0.060), (0.27, 0.02, 0.055), (0.20, 0.17, 0.070), (0.05, 0.19, 0.070))], mat)
        f = f + limb([(0.115, 0.13, 0), (0.115, 0.30, 0), (0.12, 0.36, 0)], [0.110, 0.100, 0.115], mat, 8, 0.72, 0.39)
        return f + slab([(-0.43, -0.19), (0.27, -0.19), (0.27, -0.15), (-0.43, -0.15)], 0, 0.15, sole, 0.012)
    m = foot("iron", "rust")
    for y in (0.24, 0.30):
        m = m + tube([v(0.115 + math.cos(a) * 0.112, y + 0.012 * math.sin(a * 2), math.sin(a) * 0.085) for a in np.linspace(0, TAU, 12)], 0.022, 5, "rope", caps=False)
    w = foot("wax", "wax")
    for x, l, z in ((-0.30, 0.10, -0.08), (-0.10, 0.17, -0.10), (0.10, 0.09, -0.08), (0.22, 0.15, -0.05)):
        w = w + limb([(x, -0.14, z), (x, -0.20 - l, z)], [0.030, 0.034], "wax", 5)
    for x, y, h in ((-0.24, 0.0, 0.17), (0.0, 0.13, 0.14), (0.12, 0.35, 0.26)):
        w = w + fire((x, y, 0), h, h * 0.24)
    m = m.moved((-0.12, 0.02, -0.10), turn(z=-10, y=10)) + w.moved((0.16, -0.46, 0.13), turn(z=-4, y=10), 0.92)
    a, b = turn(z=-10, y=10) @ v(0.115, 0.36, 0) + v(-0.12, 0.02, -0.10), turn(z=-4, y=10) @ v(0.02, 0.12, 0) + v(0.16, -0.46, 0.13)
    m = m + tube(curve([v(0.10, 0.12, -0.16), v(0.32, 0.10, -0.06), v(0.42, -0.10, 0.06), b + v(0.24, -0.02, -0.02)], 4), 0.020, 5, "rope")
    return m + tube([a + v(0, -0.03, 0), v(a[0], 0.62, a[2])], 0.022, 5, "rope") + loop((a[0], 0.60, a[2])), (a[0], 0.72, a[2])


def coffin_springs():
    """Two lids and what's between them doesn't want to stay down."""
    lid = [(-0.13, 0.46), (0.13, 0.46), (0.25, 0.20), (0.13, -0.46), (-0.13, -0.46), (-0.25, 0.20)]
    flat_ = lambda y, t, mat, k=1.0, cut=0.02: slab([(x * k, z * k) for x, z in lid], 0, t, mat, cut).moved((0, y, 0), turn(y=90) @ turn(x=90))
    m = flat_(0.34, 0.075, "dark") + flat_(0.385, 0.035, "iron", 0.80, 0.010) + flat_(-0.40, 0.085, "iron")
    # A cross on the lid, and nails around the edge.
    for x, z in ((0.40, 0.0), (0.18, 0.21), (-0.10, 0.17), (-0.40, 0.09), (0.40, -0.09), (0.18, -0.21), (-0.10, -0.17), (-0.40, -0.09)):
        m = m + nail((x, 0.375, z), "rust", turn(x=90), 0.024)
    for x, r in ((0.23, 0.120), (-0.23, 0.100)):
        pts = [v(x + math.cos(t) * r, -0.355 + t / (TAU * 5) * 0.66, math.sin(t) * r) for t in np.linspace(0, TAU * 5, 51)]
        m = m + tube(pts, 0.030, 6, "iron")
    # Rope for your foot, and a knot at each side.
    m = m + tube(curve([(-0.02, 0.36, -0.24), (-0.03, 0.52, -0.17), (-0.03, 0.57, 0.0), (-0.03, 0.52, 0.17), (-0.02, 0.36, 0.24)], 4), 0.034, 6, "rope") + tube(curve([(0.10, 0.36, -0.24), (0.09, 0.52, -0.17), (0.09, 0.57, 0.0), (0.09, 0.52, 0.17), (0.10, 0.36, 0.24)], 4), 0.034, 6, "rope")
    for z in (-0.25, 0.25):
        m = m + block((0.04, 0.345, z), (0.20, 0.09, 0.07), "rope", bevel=0.022)
    for i in range(3):
        m = m + limb([(0.0 + i * 0.045, 0.32, -0.27), (-0.03 + i * 0.07, 0.18 - 0.04 * (i % 2), -0.30)], [0.020, 0.010], "rope", 4)
    m = m.moved((0, -0.06, 0), turn(x=-20, y=22, z=5))
    at = turn(x=-20, y=22, z=5) @ v(0.03, 0.57, 0) + v(0, -0.06, 0)
    return m + tube([at, at + v(0, 0.14, 0)], 0.020, 5, "rope") + loop(at + v(0, 0.12, 0)), tuple(at + v(0, 0.24, 0))


def comet_tail():
    """A star of iron, and what it drags behind it."""
    s = Mesh()
    for i in range(8):
        a, l = i / 8 * TAU + 0.2, 0.30 if i % 2 == 0 else 0.20
        o, w = v(math.cos(a), math.sin(a), 0), v(-math.sin(a), math.cos(a), 0)
        s = s + hull([o * 0.06 + w * 0.062, o * 0.06 - w * 0.062, o * 0.05 + v(0, 0, 0.07), o * 0.05 - v(0, 0, 0.09), o * l], "iron" if i % 2 == 0 else "rust")
    s = s + disc(0.080, -0.075, 0.07, "gold", 8, 0.022) + disc(0.045, -0.115, 0.03, "red", 7, 0.010)
    m = s.moved((-0.16, 0.24, -0.06), None, 1.45)
    # Three ropes that burn at their ends, and rags between them.
    for i, (ex, ey, bow, c) in enumerate(((0.44, -0.40, 0.16, "rope"), (0.26, -0.60, 0.05, "rope"), (0.02, -0.68, -0.10, "rope"))):
        p = curve([(-0.13 + 0.02 * i, 0.20, 0.0), (0.02 + ex * 0.25 + bow * 0.5, 0.02 + ey * 0.12, 0.03 * (i - 1)), (ex * 0.72 + bow * 0.5, ey * 0.55, 0.03), (ex, ey, 0.0)], 5)
        k = len(p)
        m = m + tube(p, [0.052 - 0.020 * j / k for j in range(k)], 6, c)
        for j in (3, 8):
            m = m + tube([p[j], p[j] + (p[j + 1] - p[j]) * 0.6], 0.060, 6, "iron")
        d = p[-1] - p[-2]
        m = m + limb([p[-1] - d * 0.4, p[-1] + d * 0.25], [0.040, 0.026], "ink", 5, 1) + fire(p[-1], 0.24, 0.062, turn(z=math.degrees(math.atan2(d[1], d[0])) - 90))
    for i, (ex, ey) in enumerate(((0.36, -0.26), (0.18, -0.42), (-0.12, -0.42))):
        m = m + ribbon(curve([(-0.13, 0.18, -0.06), (0.04 + ex * 0.3, 0.0, -0.09), (ex * 0.8, ey * 0.7, -0.05), (ex, ey, -0.08)], 2), 0.085, ["red", "ochre", "dred"][i], (0.6, 0.6, 0))
    return m + loop((-0.15, 0.62, -0.06)) + tube([(-0.15, 0.42, -0.06), (-0.15, 0.64, -0.06)], 0.020, 5, "iron"), (-0.15, 0.74, -0.06)


def flayed_kite():
    """A kite of skin on four bones, hanging from the top joint."""
    m = slab([(0.0, 0.58), (0.34, 0.20), (0.0, -0.48), (-0.34, 0.20)], 0, 0.045, "dred", 0.02)
    m = m + slab([(0.0, 0.44), (0.19, 0.17), (0.0, -0.28), (-0.19, 0.17)], -0.026, 0.018, "red", 0.012)
    m = m + limb([(0.0, 0.64, -0.025), (0.0, 0.10, -0.045), (0.0, -0.5, -0.025)], [0.034, 0.026, 0.018], "bone", 6, 0.85, 0.2)
    m = m + limb([(-0.38, 0.20, -0.035), (-0.12, 0.17, -0.055), (0.13, 0.16, -0.055), (0.38, 0.19, -0.035)], [0.022, 0.027, 0.027, 0.020], "bone", 6, 0.85, 0.2)
    m = m + tube(curve([(0.0, -0.48, -0.01), (0.10, -0.62, 0.02), (-0.04, -0.78, 0.04), (-0.19, -0.9, 0.02)], 4), 0.016, 5, "rope")
    for x, y in ((0.08, -0.58), (-0.02, -0.74), (-0.16, -0.86)):
        m = m + ribbon([(x - 0.065, y + 0.035, 0.0), (x + 0.065, y - 0.035, 0.0)], 0.055, "cream", side=(0.4, 0.2, 1.0), thick=0.008)
    return m + loop((0.0, 0.62, -0.02)), (0.0, 0.74, -0.02)


def bone_stilts():
    """Two long leg bones tied together with a red strap and rope."""
    def bone(x, tilt):
        pts = [(x, 0.52, 0.0), (x * 0.86, 0.12, 0.0), (x * 0.68, -0.26, 0.0), (x * 0.58, -0.64, 0.0)]
        b = limb(pts, [0.115, 0.065, 0.052, 0.10], "bone", 8, 0.9, 0.25)
        for y, r in ((0.2, 0.075), (-0.2, 0.07)):
            b = b + tube([v(x + math.cos(a) * r, y + 0.02 * math.sin(a * 2), math.sin(a) * r * 0.8) for a in np.linspace(0, TAU, 12)], 0.022, 5, "rope", caps=False)
        return b.moved((0, 0, 0), turn(z=tilt))
    m = bone(-0.17, 7) + bone(0.17, -8)
    m = m + ribbon([(-0.30, 0.44, 0.0), (-0.13, 0.60, -0.02), (0.13, 0.60, -0.02), (0.30, 0.44, 0.0)], 0.09, "dred", thick=0.022)
    return m + loop((0.0, 0.64, -0.02)), (0.0, 0.76, -0.02)


def pallbearers():
    """Two grey hands reaching up out of a rope, for the card."""
    m = Mesh()
    for x, y, tilt in ((-0.19, -0.12, 10), (0.19, -0.20, -8)):
        hand = limb([(0.0, -0.54, 0.0), (0.0, -0.24, 0.0), (0.0, 0.02, 0.0)], [0.10, 0.075, 0.085], "dark", 7, 0.8, 0.2)
        hand = hand + hull([v(dx, dy + 0.15, z) for dx, dy, z in ((-0.10, -0.06, 0.055), (0.10, -0.06, 0.055), (0.12, 0.10, 0.048), (-0.12, 0.10, 0.048), (-0.09, -0.06, -0.055), (0.09, -0.06, -0.055), (0.11, 0.10, -0.048), (-0.11, 0.10, -0.048))], "lead")
        for j in range(4):
            fx = -0.09 + j * 0.06
            fl = 0.20 + (0.03 if j in (1, 2) else 0.0)
            hand = hand + limb([(fx, 0.24, 0.0), (fx + (j - 1.5) * 0.025, 0.24 + fl * 0.55, 0.008), (fx + (j - 1.5) * 0.04, 0.24 + fl, 0.0)], [0.028, 0.024, 0.018], "lead", 5, 0.85, 0.2)
        hand = hand + limb([(-0.11, 0.12, 0.0), (-0.18, 0.21, 0.01), (-0.16, 0.31, 0.02)], [0.032, 0.026, 0.018], "lead", 5, 0.85, 0.2)
        hand = hand + tube([v(math.cos(a) * 0.085, -0.08 + math.sin(a) * 0.02, math.sin(a) * 0.07) for a in np.linspace(0, TAU, 12)], 0.022, 5, "rope", caps=False)
        m = m + hand.moved((x, y, 0), turn(z=tilt))
    m = m + tube(curve([(-0.19, -0.58, 0.0), (-0.09, -0.74, 0.02), (0.0, -0.78, 0.03), (0.09, -0.73, 0.02), (0.19, -0.62, 0.0)], 3), 0.020, 5, "rope")
    m = m + tube([(0.0, -0.70, 0.02), (0.0, 0.48, -0.03)], 0.014, 5, "rope")
    return m + loop((0.0, 0.47, -0.03)), (0.0, 0.59, -0.03)



# ---------- what they hang from ----------

def steel():
    """A ring through the card and a chain of little balls."""
    m = tube(circle(0.125, 14), 0.026, 6, "iron", caps=False)
    for i in range(6):
        y = -0.155 - i * 0.072
        m = m + hull([v(math.cos(a) * r, y + h, math.sin(a) * r) for a in np.arange(6) / 6 * TAU for h, r in ((-0.034, 0.014), (0, 0.036), (0.034, 0.014))], "iron")
    return m, (0, 0, 0)


def ribbon_loop():
    m = Mesh()
    for s, c in ((-1, "red"), (1, "red")):
        m = m + ribbon([(0, 0.10, 0.02 * s), (s * 0.13, 0.02, 0.04 * s), (s * 0.15, -0.14, 0.02 * s), (s * 0.07, -0.30, 0), (0, -0.38, -0.01)], 0.115, c, (0, 0.25, 1), 0.016)
        m = m + ribbon([(0, -0.38, -0.03), (s * 0.13, -0.42, -0.06), (s * 0.18, -0.55, -0.05)], 0.105, "dred", (0, 0.4, 1), 0.016)
    m = m + hull([v(x, -0.38 + y, z) for x, y, z in ((-.075, .045, -.06), (.075, .045, -.06), (-.07, -.055, -.06), (.07, -.055, -.06), (-.07, .0, .05), (.07, .0, .05), (0, 0, -.10))], "red")
    m = m + tube([(0, -0.38, 0), (0, -0.52, 0)], 0.022, 5, "rope")
    return m, (0, 0, 0)


def gold():
    m = tube(circle(0.13, 14), 0.030, 6, "gold", caps=False)
    for i in range(6):
        l = tube([v(math.cos(a) * 0.045, math.sin(a) * 0.075, 0) for a in np.linspace(0, TAU, 11)], 0.017, 5, "gold", caps=False)
        m = m + l.moved((0, -0.175 - i * 0.100, 0), turn(y=20 + 90 * (i % 2)))
    return m, (0, 0, 0)


# ---------- items for the revolver ----------

def held_breath():
    """A pair of lungs with a cork in it."""
    m = Mesh()
    for d in (-1, 1):
        side = lambda pts: [(d * x, y) for x, y in pts][::d]
        # Three pieces each, the lower ones larger.
        m = m + slab(side([(0.07, 0.30), (0.20, 0.36), (0.31, 0.24), (0.36, 0.06), (0.08, 0.02)]), 0, 0.26, "red", 0.05)
        m = m + slab(side([(0.08, 0.05), (0.37, 0.09), (0.44, -0.14), (0.41, -0.26), (0.11, -0.16)]), 0.01, 0.30, "red", 0.055)
        m = m + slab(side([(0.11, -0.13), (0.42, -0.22), (0.45, -0.40), (0.34, -0.50), (0.17, -0.38)]), 0.0, 0.25, "dred", 0.05)
        # The pipe goes into it, with two branches.
        m = m + limb([(0, 0.30, -0.10), (d * 0.13, 0.16, -0.16), (d * 0.21, -0.02, -0.17)], [0.045, 0.036, 0.022], "bone", 5) + limb([(d * 0.13, 0.16, -0.16), (d * 0.27, 0.15, -0.15)], [0.028, 0.015], "bone", 5) + limb([(d * 0.20, 0.0, -0.17), (d * 0.31, -0.10, -0.165)], [0.024, 0.012], "bone", 5) + limb([(d * 0.205, -0.02, -0.17), (d * 0.22, -0.18, -0.165)], [0.020, 0.010], "bone", 5)
    for i in range(4):
        m = m + lathe([(0.29 + i * 0.075, 0.060), (0.305 + i * 0.075, 0.076), (0.345 + i * 0.075, 0.076), (0.36 + i * 0.075, 0.060)], 8, "bone").moved((0, 0, -0.06))
    # The cork, tied down like on a bottle.
    m = m + lathe([(0.57, 0.056), (0.60, 0.062), (0.72, 0.082), (0.76, 0.078), (0.765, 0.001)], 8, "bare").moved((0, 0, -0.06))
    m = m + tube([v(math.cos(a) * 0.088, 0.585, math.sin(a) * 0.088 - 0.06) for a in np.linspace(0, TAU, 11)], 0.016, 5, "rope", caps=False)
    for a in (0.6, 2.54, 3.74, 5.68):
        m = m + tube([v(math.cos(a) * 0.088, 0.585, math.sin(a) * 0.088 - 0.06), v(math.cos(a) * 0.088, 0.74, math.sin(a) * 0.088 - 0.06), v(0, 0.79, -0.06)], 0.012, 5, "rope")
    return m + loop((0, 0.75, -0.06), 0.045), (0, 0.87, -0.06)


def sure_shot():
    """A shot with wings and an eye. It knows the way."""
    m = lathe([(-0.44, 0.001), (-0.44, 0.17), (-0.40, 0.18), (-0.37, 0.18), (-0.355, 0.145), (-0.33, 0.145), (-0.31, 0.17), (0.12, 0.165), (0.13, 0.145), (0.30, 0.125), (0.42, 0.075), (0.47, 0.001)], 9, ["ochre"] * 7 + ["lead"] * 4)
    m = m + tube([v(math.cos(a) * 0.17, 0.05, math.sin(a) * 0.17) for a in np.linspace(0, TAU, 10)], 0.017, 5, "red", caps=False)
    # Three feathers on each side, one over the other.
    for d in (-1, 1):
        for i, (c, l, a) in enumerate((("cream", 0.50, 36), ("teal", 0.44, 12), ("red", 0.34, -14))):
            pts = [(0.0, 0.055), (l * 0.6, 0.075), (l, 0.02), (l * 0.86, -0.045), (l * 0.3, -0.06), (0.0, -0.045)]
            f = slab(pts, 0, 0.045, c, 0.012)
            f = f.moved(rot=turn(z=a)).moved((0.12, -0.06 - i * 0.075, 0.03 + 0.028 * i))
            m = m + (f if d > 0 else f.mirrored())
        # The tail.
    for x in (-1, 0, 1):
        m = m + slab([(-0.045, 0.0), (0.045, 0.0), (0.06, -0.20), (0.0, -0.27), (-0.06, -0.20)], 0, 0.04, ["teal", "red", "teal"][x + 1], 0.012).moved(rot=turn(z=x * 24)).moved((x * 0.06, -0.43, 0.02 * abs(x)))
    # One eye, and it looks at you.
    disc = lambda r, z, d, mat, k=9: hull([v(math.cos(a) * q, 0.21 + math.sin(a) * q * 0.86, z - h) for q, h in ((r, 0.0), (r * 0.82, d)) for a in np.arange(k) / k * TAU], mat)
    m = m + disc(0.092, -0.125, 0.035, "cream") + disc(0.055, -0.155, 0.022, "red", 7) + disc(0.028, -0.174, 0.016, "ink", 6)
    m = m + slab([(-0.10, 0.02), (0.0, 0.055), (0.10, 0.02), (0.09, -0.005), (0.0, 0.028), (-0.09, -0.005)][:4], -0.15, 0.06, "ochre", 0.01).moved((0, 0.275, 0))
    m = m.moved(rot=turn(z=-9))
    return m + wires(((-0.10, 0.36, 0.0), (0.20, 0.33, 0.0)), (0.07, 0.72, 0)), (0.07, 0.83, 0)


# ---------- what bosses leave behind, and what else came with the long nights ----------

def disc(r, z, d, mat, k=16, squash=1.0, at=(0, 0)):
    """A flat round piece whose front is at z - d."""
    return hull([v(at[0] + math.cos(a) * q, at[1] + math.sin(a) * q * squash, z - h) for q, h in ((r, 0.0), (r, d * 0.6), (r * 0.94, d)) for a in np.arange(k) / k * TAU], mat)


def paddle(what):
    """What a judge holds up: something, and a line through it."""
    m = limb([(0, -0.92, 0), (0, -0.60, 0), (0, -0.36, 0)], [0.052, 0.045, 0.060], "wood", 7, 0.8) + limb([(0, -0.98, 0), (0, -0.90, 0)], [0.040, 0.066], "gold", 7, 1)
    m = m + disc(0.47, 0.055, 0.10, "gold", 18) + disc(0.425, -0.030, 0.035, "cream", 18)
    m = m + what
    # The line and the ring, in red, on top of it.
    m = m + tube([v(math.cos(a) * 0.385, math.sin(a) * 0.385, -0.085) for a in np.linspace(0, TAU, 25)], 0.036, 5, "red", caps=False)
    m = m + block((0, 0, -0.150), (0.078, 0.76, 0.045), "red", turn(z=45), 0.012)
    m = m + ribbon([(0.02, -0.50, -0.05), (0.13, -0.62, -0.08), (0.09, -0.76, -0.07), (0.15, -0.88, -0.06)], 0.09, "teal") + ribbon([(-0.02, -0.50, -0.05), (-0.12, -0.60, -0.07), (-0.09, -0.72, -0.08)], 0.08, "ochre")
    return m.moved(rot=turn(z=-7)) + loop((0.055, 0.45, 0)), (0.055, 0.57, 0)


def sign_claw():
    # A hand with nails that are too long.
    m = hull([v(x, y, z) for x, y in ((-0.13, -0.20), (0.12, -0.21), (0.15, 0.0), (-0.14, 0.02)) for z in (-0.06, -0.115)], "ink")
    for i, (x, a, l) in enumerate(((-0.115, 20, 0.20), (-0.040, 7, 0.24), (0.040, -6, 0.24), (0.115, -20, 0.19))):
        f = limb([(0, 0, 0), (0, l * 0.62, 0)], [0.036, 0.030], "ink", 5, 0.8) + limb([(0, l * 0.60, 0), (0.0, l, 0), (0.03, l + 0.12, 0)], [0.027, 0.022, 0.004], "dred", 5, 0.8)
        m = m + f.moved((x, -0.01, -0.09), turn(z=a))
    m = m + limb([(0.13, -0.12, -0.09), (0.21, -0.02, -0.09), (0.235, 0.06, -0.09)], [0.035, 0.028, 0.006], "ink", 5, 0.8)
    return paddle(m)


def sign_rush():
    # Two boots that run.
    m = Mesh()
    for x, y, a, c in ((-0.12, 0.05, -28, "ink"), (0.12, -0.06, 14, "ink")):
        b = limb([(0, 0.20, 0), (0, 0.0, 0), (0.0, -0.09, 0)], [0.062, 0.056, 0.060], c, 6, 0.6)
        b = b + hull([v(*q, z) for q in ((-0.06, -0.07), (0.05, -0.06), (0.17, -0.12), (0.18, -0.165), (-0.06, -0.165)) for z in (-0.045, 0.045)], c) + block((0.05, -0.180, 0), (0.24, 0.030, 0.10), "dred", None, 0.006) + block((0, 0.19, 0), (0.15, 0.045, 0.10), "dred", None, 0.01)
        m = m + b.moved((x, y, -0.10), turn(z=a))
    for y in (0.17, 0.09, -0.24):
        m = m + block((-0.25 + abs(y) * 0.2, y, -0.075), (0.11, 0.022, 0.02), "ink", None, 0.004)
    return paddle(m)


def sign_spit():
    # A flame with a face.
    m = Mesh()
    for i, (k, c, z) in enumerate(((1.0, "ink", -0.065), (0.62, "dred", -0.10))):
        p = [(-0.17, -0.12), (-0.09, -0.22), (0.09, -0.22), (0.17, -0.12), (0.15, 0.02)]
        m = m + hull([v(x * k, y * k - 0.05 * (1 - k), z - d) for x, y in p + [(-0.14, 0.02)] for d in (0, 0.035)], c)
        for x, y, w, h in ((-0.09, 0.0, 0.07, 0.17), (0.02, 0.0, 0.085, 0.29), (0.11, 0.0, 0.055, 0.12)):
            m = m + hull([v(x * k + d * w * k, y * k - 0.05 * (1 - k), z - q) for d in (-1, 1) for q in (0, 0.03)] + [v((x + 0.03) * k, (y + h) * k - 0.05 * (1 - k), z - q) for q in (0.008, 0.02)], c)
    return paddle(m)


def cork():
    """It is as big as a fist and never dried. A ribbon says which barrel it was."""
    m = lathe([(-0.46, 0.001), (-0.46, 0.21), (-0.42, 0.235), (-0.10, 0.27), (0.22, 0.31), (0.27, 0.29), (0.27, 0.001)], 11, ["stain", "stain", "stain", "bare", "bare", "bare"])
    r = random.Random(3)
    # Holes, and what it kept in.
    for i in range(11):
        a, y = r.uniform(0, TAU), r.uniform(-0.08, 0.2)
        q = 0.27 + (y + 0.10) * 0.125
        m = m + block((math.cos(a) * q, y, math.sin(a) * q), (0.035, r.uniform(0.03, 0.07), 0.05), "dark", turn(y=-math.degrees(a) + 90), 0.008)
    for i in range(6):
        a = i / 6 * TAU + 0.3
        q = 0.245
        m = m + limb([(math.cos(a) * q * 1.04, -0.08, math.sin(a) * q * 1.04), (math.cos(a) * q, -0.28, math.sin(a) * q), (math.cos(a) * q * 0.9, -0.52 - 0.08 * (i % 3), math.sin(a) * q * 0.9)], [0.035, 0.045, 0.012], "red", 5, 0.8)
    m = m + limb([(-0.09, -0.66, -0.20), (-0.09, -0.74, -0.20), (-0.09, -0.80, -0.20)], [0.012, 0.038, 0.02], "red", 6, 1)
    # Wax over the top, with a seal.
    m = m + lathe([(0.24, 0.30), (0.26, 0.335), (0.35, 0.32), (0.39, 0.24), (0.40, 0.001)], 11, "dred")
    for i in range(7):
        a = i / 7 * TAU + 0.1
        m = m + limb([(math.cos(a) * 0.30, 0.30, math.sin(a) * 0.30), (math.cos(a) * 0.325, 0.16 - 0.05 * (i % 3), math.sin(a) * 0.325)], [0.055, 0.030], "dred", 5, 0.8)
    m = m + tube([v(math.cos(a) * 0.305, 0.05, math.sin(a) * 0.305) for a in np.linspace(0, TAU, 13)], 0.022, 5, "rope", caps=False) + ribbon([(0.05, 0.04, -0.31), (0.14, -0.10, -0.36), (0.10, -0.24, -0.35), (0.18, -0.37, -0.33)], 0.12, "teal")
    m = m.moved(rot=turn(z=9, x=-7))
    return m + loop((-0.06, 0.38, 0)), (-0.06, 0.50, 0)


def thirteenth_chair():
    """There are twelve guests. This is for the other one."""
    m = block((0, -0.12, 0), (0.62, 0.085, 0.52), "dark", None, 0.02) + block((0, -0.065, -0.01), (0.52, 0.05, 0.42), "dred", None, 0.02)
    for x in (-1, 1):
        m = m + limb([(x * 0.27, -0.14, -0.21), (x * 0.29, -0.52, -0.23), (x * 0.26, -0.86, -0.25)], [0.052, 0.038, 0.046], "dark", 6, 1)
        m = m + limb([(x * 0.27, -0.14, 0.21), (x * 0.28, -0.52, 0.24), (x * 0.29, -0.82, 0.30)], [0.048, 0.036, 0.042], "dark", 6, 1)
        m = m + limb([(x * 0.27, -0.12, 0.23), (x * 0.285, 0.30, 0.27), (x * 0.25, 0.66, 0.33)], [0.050, 0.042, 0.050], "dark", 6, 1)
        # Horns where others have knobs.
        m = m + limb([(x * 0.25, 0.64, 0.33), (x * 0.34, 0.78, 0.33), (x * 0.33, 0.92, 0.31)], [0.055, 0.042, 0.006], "bone", 6, 1)
        m = m + limb([(x * 0.27, -0.56, -0.22), (x * 0.28, -0.56, 0.24)], [0.026, 0.026], "wood", 5, 1)
    m = m + limb([(-0.27, -0.48, -0.22), (0.27, -0.48, -0.22)], [0.026, 0.026], "wood", 5, 1)
    m = m + hull([v(x, y, 0.27 + 0.045 * (y > 0.4) + z) for x, y in ((-0.25, 0.16), (0.25, 0.16), (0.27, 0.50), (0.12, 0.66), (-0.12, 0.66), (-0.27, 0.50)) for z in (0, 0.06)], "wood")
    # XIII, in gold.
    z = 0.255
    g = lambda x, y, h, a: block((x, y, z), (0.030, h, 0.03), "gold", turn(z=a), 0.006)
    m = m + g(-0.13, 0.40, 0.25, 28) + g(-0.13, 0.40, 0.25, -28) + g(0.0, 0.40, 0.22, 0) + g(0.07, 0.40, 0.22, 0) + g(0.14, 0.40, 0.22, 0)
    # Somebody sat on it with claws.
    for i in range(3):
        m = m + block((0.10 + i * 0.05, -0.036, -0.10), (0.014, 0.014, 0.18), "ink", turn(y=12), 0.002)
    m = m.moved(rot=turn(y=24, x=-7))
    return m + wires(((-0.20, 0.62, 0.36), (0.26, 0.60, 0.20)), (0.03, 0.94, 0.25)), (0.03, 1.05, 0.25)


def black_powder():
    """A horn full of it, with a skull on the lid. Two measures, one in each hand."""
    way = [(-0.42, 0.34, 0), (-0.26, 0.06, 0), (0.0, -0.16, 0), (0.30, -0.20, 0), (0.52, -0.05, 0)]
    m = limb(way, [0.215, 0.205, 0.165, 0.110, 0.060], "bone", 8, 1)
    for i, (r, c) in enumerate(((0.225, "gold"), (0.180, "iron"), (0.125, "gold"))):
        a = v(*way[i]) + (v(*way[i + 1]) - v(*way[i])) * 0.12
        d = v(*way[i + 1]) - v(*way[i])
        t = math.degrees(math.atan2(d[1], d[0]))
        m = m + lathe([(-0.03, r * 0.9), (-0.03, r + 0.018), (0.03, r + 0.012), (0.03, r * 0.85)], 10, c, axis="x").moved(a, turn(z=t))
    m = m + limb([(-0.42, 0.34, 0), (-0.47, 0.42, 0)], [0.225, 0.20], "dark", 9, 1) + limb([(0.52, -0.05, 0), (0.58, 0.02, 0), (0.62, 0.09, 0)], [0.050, 0.060, 0.030], "iron", 7, 1)
    # A small skull, painted on by somebody who was in a hurry.
    c = v(-0.13, -0.03, -0.175)
    m = m + hull([c + v(x, y, z) for x, y, z in ((-0.085, 0.05, 0.02), (0.085, 0.05, 0.02), (-0.06, 0.12, 0.02), (0.06, 0.12, 0.02), (-0.06, -0.04, 0.02), (0.06, -0.04, 0.02), (-0.04, 0.05, -0.035), (0.04, 0.05, -0.035))], "ink") + block(c + v(0, -0.07, 0.0), (0.085, 0.055, 0.05), "ink", None, 0.01)
    for x in (-0.035, 0.035):
        m = m + block(c + v(x, 0.045, -0.035), (0.036, 0.036, 0.02), "red", turn(z=45), 0.004)
    # What falls out, and two measures of brass on a string.
    r = random.Random(5)
    for i in range(12):
        m = m + block((0.60 + r.uniform(-0.09, 0.12), -0.10 - r.uniform(0, 0.42), r.uniform(-0.07, 0.07)), (0.03, 0.03, 0.03), "ink", turn(r.uniform(0, 90), r.uniform(0, 90), 0), 0.004)
    for x, h in ((-0.10, -0.62), (0.13, -0.70)):
        m = m + tube([(x * 0.4 + 0.02, -0.25, -0.02), (x, h + 0.20, -0.02)], 0.012, 4, "rope") + lathe([(-0.13, 0.001), (-0.13, 0.075), (0.09, 0.085), (0.12, 0.10), (0.13, 0.085), (0.09, 0.05), (0.09, 0.001)], 9, ["gold"] * 5 + ["ink"]).moved((x, h + 0.08, -0.02), turn(z=x * 40))
    return m + wires(((-0.36, 0.42, 0), (0.42, 0.0, 0)), (0.02, 0.62, 0)), (0.02, 0.73, 0)


def ballast():
    """Two weights from a market scale, on one strap. They say how much."""
    m = Mesh()
    for x, y, a in ((-0.24, -0.26, 9), (0.23, -0.34, -7)):
        w = lathe([(-0.32, 0.001), (-0.32, 0.215), (-0.27, 0.235), (0.02, 0.215), (0.10, 0.165), (0.12, 0.08), (0.17, 0.075), (0.18, 0.001)], 10, "lead")
        w = w + tube([v(math.cos(t) * 0.085, 0.235 + math.sin(t) * 0.075, 0) for t in np.linspace(0, TAU, 11)], 0.026, 6, "iron", caps=False)
        w = w + lathe([(-0.255, 0.236), (-0.255, 0.246), (-0.215, 0.243), (-0.215, 0.230)], 10, "red")
        # Half a hundredweight.
        for i, q in enumerate((-0.055, 0.0, 0.055)):
            w = w + block((q, -0.09, -0.222), (0.026, 0.13, 0.03), "ink", None, 0.004)
        m = m + w.moved((x, y, 0), turn(z=a))
    m = m + ribbon([(-0.26, 0.05, 0), (-0.22, 0.24, -0.02), (-0.09, 0.40, 0), (0.08, 0.41, 0), (0.21, 0.23, -0.02), (0.25, 0.0, 0)], 0.10, "dred", thick=0.022)
    m = m + block((-0.005, 0.41, -0.03), (0.15, 0.14, 0.03), "iron", None, 0.01) + block((-0.005, 0.41, -0.045), (0.09, 0.08, 0.03), "dred", None, 0.01) + block((-0.005, 0.41, -0.06), (0.018, 0.15, 0.02), "gold", None, 0.004)
    return m + loop((-0.005, 0.46, 0)), (-0.005, 0.58, 0)


def coffin_nail():
    """As long as an arm, forged by hand, and still in a piece of the lid it was made for."""
    # The lid: a little coffin of three boards, hanging crooked.
    lid = Mesh()
    out = [(-0.17, 0.46), (0.17, 0.46), (0.30, 0.18), (0.16, -0.50), (-0.16, -0.50), (-0.30, 0.18)]
    lid = lid + slab(out, 0.03, 0.10, "dark", 0.025) + slab([(x * 0.80, y * 0.86) for x, y in out], -0.030, 0.06, "red", 0.018)
    lid = lid + block((0, 0.03, -0.070), (0.055, 0.60, 0.03), "cream", None, 0.008) + block((0, 0.17, -0.070), (0.25, 0.055, 0.03), "cream", None, 0.008)
    for x, y in ((-0.13, 0.41), (0.13, 0.41), (-0.255, 0.18), (0.255, 0.18), (-0.125, -0.45), (0.125, -0.45)):
        lid = lid + nail((x, y, -0.022), "gold", None, 0.024)
    m = lid.moved((-0.05, -0.20, 0.05), turn(z=15))
    # The nail goes in at the top and comes out below. Four sides, a little bent, with a head beaten flat.
    p = [(0.10, 0.46, -0.16), (0.085, 0.22, -0.155), (0.050, -0.10, -0.150), (0.015, -0.42, -0.135), (-0.055, -0.72, -0.135), (-0.120, -0.90, -0.140)]
    m = m + limb(p, [0.074, 0.070, 0.064, 0.055, 0.040, 0.006], "iron", 4, 1, 0.75)
    m = m + limb([(0.104, 0.44, -0.16), (0.106, 0.50, -0.16), (0.110, 0.555, -0.16)], [0.120, 0.165, 0.115], "iron", 7, 0.95, 0.4)
    for y, r in ((0.33, 0.082), (0.27, 0.083)):
        m = m + limb([(0.092, y, -0.158), (0.088, y - 0.035, -0.157)], [r, r], "rust", 4, 1, 0.75)
    # A strip of red cloth around it, so nobody is hurt by accident.
    for i in range(3):
        y = 0.10 - i * 0.050
        m = m + limb([(0.072 - i * 0.006, y, -0.152), (0.068 - i * 0.006, y - 0.052, -0.152)], [0.088, 0.092], "ochre", 6, 1, 0.3 + i * 0.5)
    m = m + ribbon([(0.12, 0.02, -0.20), (0.21, -0.04, -0.22), (0.24, -0.16, -0.20), (0.31, -0.25, -0.22)], 0.075, "ochre", (0.3, 1, 0)) + ribbon([(0.11, 0.00, -0.21), (0.16, -0.12, -0.24), (0.15, -0.24, -0.22), (0.20, -0.33, -0.24)], 0.070, "ochre", (1, 0.3, 0))
    # And the dent it left in the board.
    return m + loop((0.110, 0.54, -0.16)), (0.110, 0.66, -0.16)


def lamp_oil():
    """A can with a long neck. Whoever filled it last wasn't careful."""
    n = 10
    m = lathe([(-0.62, 0.001), (-0.62, 0.34), (-0.57, 0.36), (-0.52, 0.335), (-0.12, 0.315), (-0.07, 0.335), (-0.02, 0.315), (0.14, 0.13), (0.19, 0.095), (0.25, 0.105), (0.29, 0.070), (0.30, 0.001)], n, ["gold", "gold", "gold", "red", "gold", "gold", "red", "teal", "gold", "gold", "gold"])
    # The label: a flame on cream paper, glued on by hand.
    m = m + slab([(-0.165, -0.47), (0.165, -0.47), (0.180, -0.32), (0.160, -0.17), (-0.160, -0.17), (-0.180, -0.32)], -0.318, 0.03, "cream", 0.008)
    m = m + hull([v(x, y, z) for x, y in ((0, -0.445), (-0.085, -0.39), (-0.075, -0.31), (0, -0.19), (0.080, -0.32), (0.080, -0.39)) for z in (-0.350, -0.325)], "red") + hull([v(x, y, z) for x, y in ((0, -0.435), (-0.045, -0.395), (0, -0.300), (0.045, -0.395)) for z in (-0.366, -0.340)], "ochre")
    # The neck comes out of the side and goes up and over.
    q = curve([(-0.22, -0.02, 0), (-0.36, 0.10, 0), (-0.42, 0.30, 0), (-0.50, 0.44, 0), (-0.62, 0.45, 0)], 4)
    m = m + tube(q, list(np.linspace(0.070, 0.026, len(q))), 7, "gold") + limb([(-0.60, 0.452, 0), (-0.66, 0.445, 0)], [0.042, 0.046], "red", 7, 1)
    # A drop that already burns, and one that's about to.
    m = m + hull([v(-0.665 + math.cos(a) * r, y, math.sin(a) * r) for y, r in ((0.40, 0.004), (0.32, 0.036), (0.27, 0.045), (0.225, 0.026)) for a in np.arange(6) / 6 * TAU], "ochre")
    m = m + fire((-0.665, 0.03, 0), 0.20, 0.070)
    # The handle, and oil that ran down.
    h = curve([(0.26, -0.02, 0), (0.45, 0.10, 0), (0.50, -0.14, 0), (0.45, -0.38, 0), (0.33, -0.44, 0)], 4)
    m = m + tube(h, 0.036, 6, "teal")
    for x, l in ((0.215, 0.30), (0.268, 0.19), (-0.225, 0.24)):
        z = -math.sqrt(max(0.0, 0.330 ** 2 - x * x))
        m = m + limb([(x, -0.05, z), (x, -0.06 - l * 0.6, z), (x, -0.06 - l, z)], [0.022, 0.018, 0.030], "ochre", 5)
    return m + loop((0, 0.28, 0)), (0, 0.40, 0)


def tightrope():
    """A toy: whoever stands on it never falls, as long as nobody touches it."""
    m = Mesh()
    # Two crosses of painted poles, and the rope between them.
    for d, c, e in ((-1, "red", "teal"), (1, "teal", "red")):
        for k, col in ((-1, c), (1, e)):
            m = m + limb([(d * 0.52 - k * 0.13, -0.80, k * 0.11), (d * 0.52 + k * 0.045, -0.14, -k * 0.02)], [0.046, 0.038], col, 6, 1) + limb([(d * 0.52 - k * 0.135, -0.84, k * 0.11), (d * 0.52 - k * 0.125, -0.78, k * 0.11)], [0.060, 0.054], "gold", 6, 1)
        m = m + tube([v(d * 0.52 + math.cos(a) * 0.052, -0.245 + math.sin(a) * 0.030, math.sin(a) * 0.052) for a in np.linspace(0, TAU, 9)], 0.022, 5, "rope", caps=False)
    m = m + tube([(-0.52, -0.215, 0), (-0.25, -0.265, 0), (0, -0.290, 0), (0.25, -0.265, 0), (0.52, -0.215, 0)], 0.028, 6, "rope")
    for d in (-1, 1):
        m = m + tube([(d * 0.52, -0.22, 0), (d * 0.60, -0.40, 0.03), (d * 0.57, -0.56, 0.02)], [0.024, 0.022, 0.012], 5, "rope")
    # The one who walks: one foot on the rope, the other one in the air.
    m = m + limb([(0.0, -0.255, -0.02), (0.012, -0.08, 0), (0.0, 0.08, 0)], [0.034, 0.046, 0.066], "cream", 6, 1) + limb([(0.0, -0.265, 0.05), (0.0, -0.245, -0.10)], [0.036, 0.022], "ink", 5, 0.8)
    m = m + limb([(0.03, 0.07, 0), (0.17, -0.02, -0.06), (0.25, -0.13, -0.02)], [0.062, 0.046, 0.032], "red", 6, 1) + limb([(0.24, -0.12, -0.02), (0.33, -0.17, -0.05)], [0.036, 0.018], "ink", 5, 0.8)
    m = m + hull([v(x, y, z) for y, w, t in ((0.05, 0.075, 0.062), (0.17, 0.062, 0.052), (0.32, 0.105, 0.066), (0.36, 0.060, 0.050)) for x in (-w, w) for z in (-t, t)], "red")
    m = m + limb([(0, 0.055, 0), (0, 0.10, 0)], [0.150, 0.080], "ochre", 9, 0.8)
    for i in range(3):
        m = m + nail((0, 0.17 + i * 0.06, -0.058 - i * 0.003), "gold", None, 0.016)
    m = m + limb([(0, 0.35, 0), (0, 0.40, 0), (0, 0.50, 0), (0, 0.565, 0)], [0.034, 0.072, 0.080, 0.046], "cream", 8, 1) + limb([(-0.005, 0.53, 0.01), (0.03, 0.66, 0.02)], [0.074, 0.010], "teal", 7, 1) + limb([(0, 0.518, 0), (0, 0.545, 0)], [0.088, 0.084], "gold", 8, 1)
    m = m + limb([(0.0, 0.455, -0.075), (0.0, 0.445, -0.110)], [0.020, 0.014], "red", 5, 1)
    for d in (-1, 1):
        m = m + block((d * 0.030, 0.475, -0.074), (0.016, 0.026, 0.02), "ink", None, 0.003)
        m = m + limb([(d * 0.095, 0.32, 0), (d * 0.18, 0.24, -0.06), (d * 0.24, 0.255, -0.13)], [0.040, 0.034, 0.028], "red", 6, 1)
    # A pole as long as the whole thing, that bends at both ends.
    pole = [(-0.58, 0.13, -0.13), (-0.34, 0.225, -0.14), (0, 0.255, -0.14), (0.34, 0.225, -0.14), (0.58, 0.13, -0.13)]
    m = m + tube(curve(pole, 3), 0.021, 6, "wood")
    for d in (-1, 1):
        m = m + limb([(d * 0.56, 0.14, -0.13), (d * 0.64, 0.10, -0.13)], [0.036, 0.030], "gold", 6, 1)
    return m + loop((0.03, 0.64, 0.02)), (0.03, 0.76, 0.02)


# ---------- the file ----------

def pack(name, m, top):
    """Edges: 1 sharp outwards, 2 sharp inwards, 0 neither. Edge i goes from corner i to the next one."""
    p = m.pos[m.tri]
    big = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    size = np.linalg.norm(big, axis=1)
    good = size > 1e-8
    m = Mesh(m.pos, m.tri[good], [q for q, g in zip(m.mat, good) if g])
    p, nrm = p[good], big[good] / size[good][:, None]
    sees = openness(m, 0.35, 48)[m.tri]
    near, edge = {}, np.zeros((len(p), 3), np.uint8)
    k = np.round(p, 4)
    for t in range(len(p)):
        for i in range(3):
            near.setdefault(frozenset((tuple(k[t, i]), tuple(k[t, (i + 1) % 3]))), []).append((t, i))
    for l in near.values():
        if len(l) != 2:
            continue
        (a, i), (b, j) = l
        if nrm[a] @ nrm[b] < 0.93:
            edge[a, i] = edge[b, j] = 1 if (p[b, (j + 2) % 3] - p[a, i]) @ nrm[a] < 0 else 2
    lo, hi = p.reshape(-1, 3).min(0), p.reshape(-1, 3).max(0)
    s = 32000 / np.abs(p).max()
    raw = np.round(p * s).astype("<i2").tobytes() + edge.tobytes() + np.array([NAMES.index(q) for q in m.mat], np.uint8).tobytes() + np.round(sees * 255).astype(np.uint8).tobytes()
    with open(os.path.join(HERE, "../../data/models/cut_%s.cut" % name), "wb") as f:
        f.write(b"CUT1" + struct.pack("<I5f", len(p), 1 / s, *map(float, top), float(lo[1])) + raw)
    print("%-20s %5d triangles, %.2f to %.2f, %.2f wide" % (name, len(p), lo[1], hi[1], max(-lo[0], hi[0]) * 2))


ALL = {
    "firecracker_string": crackers, "church_key": key, "paper_umbrella": umbrella, "loose_tooth": tooth_out, "candle_stub": candle_stub, "marching_drum": drum, "rooster": rooster,
    "rum_cake": rum_cake, "rope_belt": rope_belt, "left_glove": left_glove, "loose_button": loose_button, "spare_spring": spare_spring, "dancing_shoe": dancing_shoe,
    "censer": censer, "yo_yo": yo_yo, "drink": drink, "hook": hook,
    "lead_sash": lead_sash, "good_hand": hand, "wedding_rings": wedding_rings, "letter_to_yourself": letter_to_yourself, "drowned_rosary": drowned_rosary,
    "third_arm": third_arm, "understudy": understudy, "cut_strings": strings, "stage_fright": stage_fright, "rewound": rewound,
    "candles": candles, "bellows": bellows, "second_wick": second_wick, "snuffer": snuffer, "black_wick": black_wick,
    "greased_soles": greased_soles, "false_step": false_step, "coffin_springs": coffin_springs, "comet_tail": comet_tail,
    "flayed_kite": flayed_kite, "bone_stilts": bone_stilts, "pallbearers": pallbearers,
    "held_breath": held_breath, "sure_shot": sure_shot,
    "steel": steel, "ribbon": ribbon_loop, "gold": gold,
    "crown_of_teeth": crown,
    "sign_claw": sign_claw, "sign_rush": sign_rush, "sign_spit": sign_spit, "cork": cork, "thirteenth_chair": thirteenth_chair, "black_powder": black_powder, "ballast": ballast,
    "coffin_nail": coffin_nail, "lamp_oil": lamp_oil, "tightrope": tightrope,
}
if __name__ == "__main__":
    only = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    for name, f in ALL.items():
        if not only or name in only or f.__name__ in only:
            pack(name, *f())
