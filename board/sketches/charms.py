"""Drafts of new models for the items, for the page round3.html. Not in the game.

    blender -b --python board/sketches/charms.py

They are cut with a knife out of wood and iron, in flat planes, and painted by hand. Nothing is melted together, so
nothing looks like wet plastic. Writes charms.js: for every triangle its corners, which edges are sharp, what it's
painted with, and how much sky each corner sees.
"""
import base64
import json
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../../tools/models"))
import numpy as np
from shapes import *

TAU = math.tau
# paint: colour, what is under it when it chips, metal or not
PAINT = {"red": ("#a92f2a", "#c79a63", 0), "dred": ("#6f1a20", "#b98a58", 0), "teal": ("#1f6f68", "#c79a63", 0), "blue": ("#2f4f86", "#c79a63", 0), "ochre": ("#dd9f35", "#8a5a30", 0),
         "cream": ("#e8d9b2", "#b98a58", 0), "ink": ("#21141c", "#6d4b33", 0), "wood": ("#84553a", "#c08a56", 0), "bare": ("#c39560", "#e2bd86", 0), "dark": ("#5a3626", "#9a6a42", 0),
         "bone": ("#e3d3a6", "#f7edcf", 0), "stain": ("#a98a55", "#d8c08a", 0), "rope": ("#b59a68", "#dcc794", 0), "cloth": ("#c9b896", "#e6dabb", 0), "gum": ("#8f3b3c", "#c26a60", 0),
         "iron": ("#4a4450", "#a7a0a8", 1), "black": ("#29232c", "#8d8078", 1), "gold": ("#d39a35", "#ffe39a", 1), "rust": ("#7a4630", "#b7805a", 1), "wax": ("#efe2bd", "#ffffff", 0)}
NAMES = list(PAINT)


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


# ---------- the file ----------

def pack(name, m, top):
    """Corners from -1 to 1, edges: 1 sharp outwards, 2 sharp inwards, 0 neither."""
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
            o = 1 if (p[b, (j + 2) % 3] - p[a, i]) @ nrm[a] < 0 else 2
            edge[a, i] = edge[b, j] = o
    lo, hi = p.reshape(-1, 3).min(0), p.reshape(-1, 3).max(0)
    s = 32000 / np.abs(p).max()
    raw = np.round(p * s).astype("<i2").tobytes() + edge.tobytes() + np.array([NAMES.index(q) for q in m.mat], np.uint8).tobytes() + np.round(sees * 255).astype(np.uint8).tobytes()
    print("%-10s %5d triangles, %.2f to %.2f" % (name, len(p), lo[1], hi[1]))
    return {"n": len(p), "s": 1 / s, "top": [round(float(q), 3) for q in top], "low": round(float(lo[1]), 3), "d": base64.b64encode(raw).decode()}


out = {f.__name__: pack(f.__name__, *f()) for f in (drum, rooster, key, crackers, umbrella, hand, bell, saint, crown, strings)}
with open(os.path.join(HERE, "charms.js"), "w") as f:
    f.write("// Made by charms.py\nconst PAINT=" + json.dumps([PAINT[n] for n in NAMES]) + ";\nconst CHARMS=" + json.dumps(out) + ";\n")
