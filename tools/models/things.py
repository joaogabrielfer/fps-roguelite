"""The masks on your belt, the parts for your weapons, and everything else on a card. Only shapes: art.py prints them,
and build.py saves the masks as models too.

Masks look to -z, like the heads, and are about 0.7 tall around the middle.
"""
import math
import random

import numpy as np
import build
from build import TAU
from shapes import *


def eyehole(x, y, z, size=(0.075, 0.05, 0.12), tilt=0.0):
    return [(ball((d * x, y, z), size, turn(z=d * tilt)), "ink", 0.012, "cut") for d in (-1, 1)]


def feather(at, way, long, wide, mat, lift=0.0):
    at, way = v(*at), v(*way) / np.linalg.norm(way)
    side = v(-way[1], way[0], 0) * wide
    up = v(0, 0, -lift)
    return hull([at, at + way * long * 0.45 + side + up, at + way * long * 0.45 - side + up, at + way * long, at + way * long * 0.4 + v(0, 0, -wide * 0.5) + up], mat)


# Lines that show how something moves. A woodcut needs them, a real thing doesn't.
MARKS = True


def mark(make):
    return make() if MARKS else Mesh()


# ---------- masks ----------

def mask_buzzard():
    beak = curve([(0, 0.06, -0.16), (0, 0.05, -0.34), (0, -0.03, -0.50), (0, -0.17, -0.55), (0, -0.25, -0.51)], 5)
    g = [(ball((0, 0.10, 0), (0.25, 0.30, 0.22)), "nose", 0), (path(beak, list(np.linspace(0.105, 0.018, len(beak)))), "teeth", 0.02),
         (path([(p[0], p[1] - 0.075, p[2] * 0.80 - 0.01) for p in beak[:-6]], list(np.linspace(0.07, 0.02, len(beak) - 6))), "wood", 0.01)]
    for d in (-1, 1):
        g += [(path(curve([(d * 0.04, 0.24, -0.20), (d * 0.14, 0.27, -0.18), (d * 0.25, 0.17, -0.08)], 4), 0.045), "nose", 0.02), (ball((d * 0.045, 0.045, -0.30), (0.018, 0.012, 0.03)), "ink", 0.004, "cut")]
        for i in range(3):
            g.append((path(curve([(d * 0.08, 0.31 + i * 0.035, -0.15 + i * 0.03), (0, 0.33 + i * 0.035, -0.17 + i * 0.03)], 3), 0.007), "", 0.006, "cut"))
    g += eyehole(0.125, 0.165, -0.20, (0.058, 0.050, 0.10))
    m = sculpt(g, 0.0135, 1400, smooth=50)
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.13, 0.165, -0.165), 0.030), "white", 0)], 0.010, 80)
    r = random.Random(3)
    for row in range(3):
        for i in range(15):
            a = math.pi * (1.02 + 0.96 * (i + 0.5 * (row % 2)) / 14.5)
            c, s = math.cos(a), math.sin(a)
            m = m + feather((c * 0.22, 0.02 + s * 0.20, 0.02 + row * 0.03), (c, s, 0), 0.24 + row * 0.07 + r.uniform(-0.03, 0.03), 0.045, ["bone", "cloth0", "ink"][row], 0.03)
    return m


def mask_eel():
    g = [(ball((0, 0.10, 0.02), (0.22, 0.25, 0.20)), "cloth1", 0), (box((0, 0.045, -0.23), (0.115, 0.055, 0.20), 0.05), "cloth1", 0.08), (box((0, -0.175, -0.19), (0.105, 0.040, 0.18), 0.035), "cloth1", 0.05),
         (ball((0, -0.06, 0.03), (0.17, 0.20, 0.12)), "cloth1", 0.05), (box((0, -0.075, -0.24), (0.090, 0.072, 0.22), 0.02), "ink", 0.01, "cut")]
    for d in (-1, 1):
        g += [(ball((d * 0.055, 0.105, -0.42), (0.022, 0.03, 0.04)), "cloth1", 0.01), (ball((d * 0.135, 0.165, -0.165), (0.068, 0.068, 0.055)), "trim", 0.02), (ball((d * 0.142, 0.17, -0.215), (0.034, 0.040, 0.03)), "ink", 0.004, "cut"),
              (ball((d * 0.20, -0.09, 0.0), (0.02, 0.055, 0.06)), "ink", 0.01, "cut")]

    def paint(p, n, mat):
        body = mat == "cloth1"
        mat[body & (p[:, 1] < -0.03) & (p[:, 2] < 0)] = "bone"
        spot = np.sin(p[:, 0] * 34 + 1) * np.sin(p[:, 1] * 31) * np.sin(p[:, 2] * 27 + 2)
        mat[body & (spot > 0.30) & (p[:, 1] > 0)] = "trim"
    m = sculpt(g, 0.0125, 1500, paint, 50)
    for i in range(7):
        t = i / 6
        for d in (-1, 1):
            z = -0.10 - t * 0.27
            x = d * (0.098 - 0.02 * t)
            m = m + hull([v(x - 0.013, 0.012, z - 0.013), v(x + 0.013, 0.012, z - 0.013), v(x, 0.012, z + 0.015), v(x * 0.96, -0.075 - 0.03 * (i % 2), z - 0.01)], "white")
            m = m + hull([v(x - 0.012, -0.15, z), v(x + 0.012, -0.15, z), v(x, -0.15, z + 0.026), v(x, -0.080, z + 0.012)], "white")
    # A fin like a comb.
    for i in range(11):
        a = math.radians(38 + i * 10.4)
        c, s = math.cos(a), math.sin(a)
        q = lambda t, r: v(math.cos(t) * r, 0.08 + math.sin(t) * r, 0.06)
        w = math.radians(5.2)
        m = m + hull([q(a - w, 0.20), q(a + w, 0.20), q(a, 0.42 + 0.05 * (i % 2)), q(a, 0.24) - v(0, 0, 0.03), q(a, 0.24) + v(0, 0, 0.02)], "cheek" if i % 2 else "trim")
    return m


def mask_fallen():
    crack = curve([(0.30, 0.34, -0.08), (0.16, 0.22, -0.19), (0.19, 0.10, -0.20), (0.05, 0.03, -0.25), (0.08, -0.10, -0.23), (-0.03, -0.20, -0.20)], 3)
    g = [(ball((0, 0.03, 0), (0.28, 0.36, 0.20)), "bone", 0), (stick((0, 0.13, -0.19), (0, -0.02, -0.26), 0.028, 0.042), "bone", 0.03), (ball((0, -0.25, -0.14), (0.09, 0.07, 0.06)), "bone", 0.04),
         (path(curve([(-0.09, -0.155, -0.20), (0, -0.125, -0.23), (0.09, -0.165, -0.20)], 4), 0.024), "lip", 0.01)]
    for d in (-1, 1):
        g += [(path(curve([(d * 0.05, 0.17, -0.20), (d * 0.13, 0.21, -0.19), (d * 0.23, 0.13, -0.13)], 4), 0.020), "bone", 0.015)]
    # One eye is closed, the other one is gone.
    g += [(path(curve([(-0.19, 0.09, -0.17), (-0.12, 0.055, -0.205), (-0.055, 0.09, -0.205)], 4), 0.011), "ink", 0.0), (ball((0.125, 0.10, -0.19), (0.085, 0.068, 0.13)), "ink", 0.01, "cut"),
          (path(crack, 0.013), "ink", 0.004, "cut"), (ball((0.27, 0.36, -0.02), (0.15, 0.13, 0.25)), "ink", 0.0, "cut"), (path([(-0.08, -0.03, -0.23), (-0.15, -0.12, -0.2), (-0.13, -0.19, -0.18)], 0.008), "ink", 0.004, "cut")]
    m = sculpt(g, 0.013, 1500, smooth=50)
    # A halo with a bite out of it, held by a stick.
    p = [v(math.cos(a) * 0.36, 0.20 + math.sin(a) * 0.36, 0.12) for a in np.linspace(math.radians(62), math.radians(-28) + TAU, 44)]
    m = m + tube(p, 0.024, 7, "trim")
    for i in range(3, 44, 4):
        o = (p[i] - v(0, 0.20, 0.12)) / 0.36
        if p[i][1] > -0.05:
            m = m + hull([p[i] + v(-o[1], o[0], 0) * 0.028, p[i] - v(-o[1], o[0], 0) * 0.028, p[i] + o * 0.15, p[i] + v(0, 0, 0.02)], "trim")
    for q, s in (((0.33, 0.33, -0.05), 0.05), ((0.40, 0.22, -0.08), 0.032), ((0.36, 0.10, -0.12), 0.022)):
        m = m + hull([v(*q) + v(math.cos(a) * s, math.sin(a) * s * 0.8, 0.015 * (-1) ** i) for i, a in enumerate((0.3, 1.7, 3.0, 4.4, 5.4))], "bone")
    return m


def mask_toothless():
    g = [(ball((0, 0.07, 0), (0.285, 0.34, 0.21)), "skin", 0), (ball((0, -0.24, -0.09), (0.20, 0.13, 0.12)), "skin", 0.07), (hoop((0, -0.135, -0.205), (0.155, 0.105), 0.036, turn(x=90)), "lip", 0.02),
         (path(curve([(0, 0.20, -0.20), (0, 0.10, -0.29), (0, 0.045, -0.30)], 4), [0.035, 0.040, 0.045, 0.052, 0.06, 0.064, 0.068, 0.07, 0.07][:len(curve([(0, 0, 0), (0, 1, 0), (0, 2, 0)], 4))]), "nose", 0.03), (ball((0, -0.135, -0.24), (0.140, 0.092, 0.17)), "ink", 0.01, "cut")]
    for d in (-1, 1):
        g += [(ball((d * 0.20, 0.03, -0.14), (0.085, 0.08, 0.07)), "cheek", 0.03), (path(curve([(d * 0.05, 0.255, -0.19), (d * 0.14, 0.31, -0.17), (d * 0.24, 0.24, -0.10)], 4), 0.032), "white", 0.02), (ball((d * 0.29, 0.08, 0.02), (0.05, 0.10, 0.07)), "skin", 0.03),
              (path(curve([(d * 0.075, 0.115, -0.21), (d * 0.125, 0.095, -0.205), (d * 0.19, 0.12, -0.17)], 4), 0.008), "", 0.005, "cut")]
        for i in range(3):
            g.append((path(curve([(d * 0.20, 0.17 - i * 0.02, -0.16), (d * 0.255, 0.19 - i * 0.045, -0.11)], 3), 0.006), "", 0.004, "cut"))
    g += eyehole(0.122, 0.170, -0.20, (0.062, 0.036, 0.10), 8)
    m = sculpt(g, 0.0135, 1500, smooth=50)
    # Gums, and the only one that's left. It's gold.
    m = m + sculpt([(path(curve([(-0.11, -0.085, -0.16), (0, -0.060, -0.205), (0.11, -0.085, -0.16)], 5), 0.022), "cheek", 0), (path(curve([(-0.10, -0.20, -0.16), (0, -0.222, -0.20), (0.10, -0.20, -0.16)], 5), 0.022), "cheek", 0)], 0.012, 300)
    m = m + block((0.045, -0.118, -0.215), (0.055, 0.090, 0.04), "brass", turn(z=-5), 0.012)
    return m


def mask_cheat():
    g = [(ball((0, 0.04, 0), (0.27, 0.35, 0.19)), "skin", 0), (ball((0, -0.27, -0.10), (0.085, 0.09, 0.075)), "skin", 0.05), (path(curve([(0, 0.19, -0.19), (0, 0.05, -0.30), (0, -0.03, -0.34)], 4), list(np.linspace(0.03, 0.045, 9))), "skin", 0.02),
         (path(curve([(-0.17, -0.11, -0.165), (-0.05, -0.185, -0.20), (0.08, -0.17, -0.20), (0.21, -0.03, -0.14)], 5), 0.030), "lip", 0.01), (path(curve([(-0.15, -0.115, -0.19), (-0.05, -0.18, -0.225), (0.08, -0.165, -0.225), (0.19, -0.04, -0.165)], 5), 0.011), "ink", 0.0),
         (path(curve([(0.04, 0.215, -0.20), (0.13, 0.31, -0.175), (0.24, 0.27, -0.10)], 4), 0.022), "ink", 0.01), (path(curve([(-0.04, 0.20, -0.20), (-0.13, 0.20, -0.19), (-0.24, 0.13, -0.12)], 4), 0.022), "ink", 0.01),
         (ball((0.125, 0.145, -0.19), (0.064, 0.050, 0.10)), "ink", 0.01, "cut"), (path(curve([(-0.19, 0.095, -0.165), (-0.12, 0.13, -0.20), (-0.055, 0.095, -0.205)], 4), 0.012), "ink", 0.0)]

    def paint(p, n, mat):
        face = mat == "skin"
        a, b = np.floor(p[:, 0] * 7 + p[:, 1] * 5 + 40), np.floor(p[:, 0] * 7 - p[:, 1] * 5 + 40)
        mat[face & (p[:, 0] < 0) & ((a + b) % 2 == 0)] = "cloth0"
        mat[face & (p[:, 0] > 0) & (np.abs(p[:, 0] - 0.13) * 1.5 + np.abs(p[:, 1] + 0.0) < 0.075)] = "cloth0"
    m = sculpt(g, 0.0125, 1700, paint, 50)
    # Three corners with bells, and an ace behind one ear.
    for d, c in ((-1, "cloth0"), (0, "trim"), (1, "cloth2")):
        p = curve([(d * 0.13, 0.30, 0.02), (d * 0.24, 0.50 + 0.10 * (d == 0), 0.0), (d * 0.42, 0.50 + 0.16 * (d == 0), -0.05), (d * 0.50, 0.36 + 0.36 * (d == 0), -0.08)], 5)
        m = m + tube(p, list(np.linspace(0.125, 0.02, len(p))), 9, c) + sculpt([(ball(p[-1], 0.042), "brass", 0), (box(p[-1] - v(0, 0.02, 0.03), (0.006, 0.02, 0.03)), "ink", 0, "cut")], 0.010, 120)
    return m + block((0.34, 0.12, 0.03), (0.20, 0.29, 0.012), "white", turn(y=8, z=-20), 0.004) + hull([v(0.345, 0.12, 0.02) + turn(z=-20) @ v(x, y, 0) for x, y in ((0, 0.075), (0.045, 0), (0, -0.075), (-0.045, 0))] + [v(0.345, 0.12, 0.012)], "red")


def mask_bride():
    g = [(ball((0, 0.02, 0), (0.24, 0.33, 0.19)), "white", 0), (stick((0, 0.10, -0.18), (0, -0.015, -0.225), 0.018, 0.028), "white", 0.03), (ball((-0.022, -0.135, -0.185), (0.032, 0.018, 0.03)), "lip", 0.004), (ball((0.022, -0.135, -0.185), (0.032, 0.018, 0.03)), "lip", 0.004), (ball((0, -0.158, -0.183), (0.034, 0.018, 0.03)), "lip", 0.004)]
    for d in (-1, 1):
        g += [(ball((d * 0.115, 0.065, -0.155), (0.060, 0.045, 0.040)), "white", 0.02), (path(curve([(d * 0.055, 0.055, -0.195), (d * 0.115, 0.022, -0.198), (d * 0.18, 0.06, -0.165)], 4), 0.009), "ink", 0.0), (path(curve([(d * 0.05, 0.165, -0.185), (d * 0.115, 0.19, -0.175), (d * 0.19, 0.155, -0.135)], 4), 0.007), "ink", 0.0),
              (ball((d * 0.145, -0.055, -0.145), (0.045, 0.04, 0.03)), "cheek", 0.0)]
        for i in range(5):
            t = (i + 0.5) / 5
            o = v(d * (0.06 + 0.12 * t), 0.045 - 0.022 * math.sin(math.pi * t), -0.20 + 0.03 * t * t)
            g.append((stick(o, o + v(d * (t - 0.35) * 0.05, -0.036, -0.012), 0.005, 0.002), "ink", 0.0))
    for c in ([(0.24, 0.16, -0.08), (0.16, 0.10, -0.15), (0.17, -0.01, -0.165), (0.10, -0.08, -0.19)], [(0.17, -0.01, -0.165), (0.21, -0.10, -0.13)], [(0.16, 0.10, -0.15), (0.10, 0.12, -0.185)]):
        g.append((path(curve(c, 3), 0.007), "ink", 0.0, "cut"))
    m = sculpt(g, 0.0115, 2200, smooth=60)

    def veil(u, w):
        a = (u - 0.5) * math.pi * 1.75
        r = 0.29 + 0.17 * w + 0.022 * math.sin(u * 48) * (0.3 + w)
        y = 0.38 - w * 0.95 - (1 - math.cos(a)) * 0.05
        return (math.sin(a) * r, y, 0.05 + math.cos(a) * r * 0.7)
    m = m + sheet(veil, 52, 12, "bone", smooth=30)
    r = random.Random(5)
    for i in range(7):
        a = math.radians(28 + i * 20.7)
        c = v(math.cos(a) * 0.255, 0.075 + math.sin(a) * 0.30, -0.08 - 0.05 * math.sin(a))
        s = 0.058 + 0.018 * (i % 2)
        for k in range(6):
            b = k / 6 * TAU + r.uniform(0, 1)
            m = m + sculpt([(ball(c + v(math.cos(b), math.sin(b), 0.1) * s * 0.75, (s * 0.52, s * 0.52, s * 0.32)), "white" if i % 2 else "cheek", 0)], 0.012, 60)
        m = m + sculpt([(ball(c - v(0, 0, 0.02), s * 0.36), "brass", 0)], 0.010, 50)
    return m


def mask_butcher():
    g = [(ball((0, 0.05, 0), (0.32, 0.31, 0.21)), "skin", 0), (ball((0, -0.20, -0.06), (0.24, 0.15, 0.15)), "skin", 0.08), (stick((0, -0.03, -0.14), (0, -0.05, -0.27), 0.125, 0.125), "skin", 0.03), (box((0, -0.05, -0.45), (0.3, 0.3, 0.09)), "", 0, "cut"), (hoop((0, -0.05, -0.355), (0.112, 0.100), 0.024, turn(x=90)), "skin", 0.008),
         (path(curve([(-0.16, -0.205, -0.17), (0, -0.175, -0.245), (0.16, -0.205, -0.17)], 5), 0.020), "ink", 0.01, "cut"), (path(curve([(-0.28, 0.27, -0.06), (-0.16, 0.12, -0.20), (-0.17, -0.04, -0.20), (-0.25, -0.14, -0.10)], 5), 0.009), "ink", 0.004, "cut")]
    for d in (-1, 1):
        g += [(ball((d * 0.046, -0.05, -0.36), (0.030, 0.052, 0.06)), "ink", 0.004, "cut"), (path(curve([(d * 0.05, 0.20, -0.20), (d * 0.14, 0.255, -0.18), (d * 0.25, 0.30, -0.09)], 4), 0.030), "skin", 0.03)]
        for i in range(2):
            g.append((path(curve([(-0.07, 0.115 + i * 0.045, -0.21 + 0.01 * i), (0, 0.130 + i * 0.045, -0.215 + 0.01 * i), (0.07, 0.115 + i * 0.045, -0.21 + 0.01 * i)], 3), 0.008), "", 0.006, "cut"))
    g += eyehole(0.150, 0.155, -0.19, (0.062, 0.050, 0.10), 18)
    m = sculpt(g, 0.0125, 1900, smooth=50)
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.147, 0.152, -0.150), 0.032), "white", 0)], 0.010, 80)
    line = curve([(-0.28, 0.27, -0.06), (-0.16, 0.12, -0.20), (-0.17, -0.04, -0.20), (-0.25, -0.14, -0.10)], 5)
    for i in range(1, len(line) - 1, 2):
        m = m + tube([line[i] + v(-0.040, 0.012, -0.012), line[i] + v(0.040, -0.012, -0.022)], 0.008, 5, "white")
    for d in (-1, 1):
        # Ears that fall forward, and tusks.
        m = m + sculpt([(ball((d * 0.27, 0.33, -0.02), (0.13, 0.055, 0.10), turn(z=d * -38, y=d * 10)), "skin", 0), (ball((d * 0.36, 0.245, -0.09), (0.085, 0.075, 0.04), turn(z=d * -60)), "skin", 0.05), (ball((d * 0.30, 0.315, -0.10), (0.085, 0.030, 0.045), turn(z=d * -38)), "ink", 0.01, "cut")], 0.013, 420)
        p = curve([(d * 0.115, -0.21, -0.18), (d * 0.155, -0.16, -0.27), (d * 0.17, -0.055, -0.29)], 4)
        m = m + tube(p, list(np.linspace(0.030, 0.005, len(p))), 8, "white")
    return m


def mask_beggar():
    # A sack with a face in it, under a hat that somebody slept on.
    g = [(ball((0, 0.0, 0), (0.24, 0.37, 0.18)), "rope", 0), (ball((0, -0.10, -0.125), (0.13, 0.10, 0.07)), "rope", 0.05), (stick((0, 0.10, -0.17), (0, -0.04, -0.245), 0.024, 0.040), "rope", 0.03), (ball((0, -0.175, -0.20), (0.080, 0.045, 0.10)), "ink", 0.012, "cut")]
    for d in (-1, 1):
        g += [(path(curve([(d * 0.045, 0.175, -0.19), (d * 0.13, 0.15, -0.175), (d * 0.21, 0.07, -0.12)], 4), 0.020), "rope", 0.02), (path(curve([(d * 0.10, 0.015, -0.19), (d * 0.155, -0.06, -0.165), (d * 0.15, -0.16, -0.15)], 4), 0.010), "", 0.008, "cut")]
    g += eyehole(0.108, 0.080, -0.19, (0.056, 0.038, 0.10), -16)
    m = sculpt(g, 0.0125, 1500, smooth=40, rough=lambda p: 0.0035 * np.sin(p[..., 0] * 150) * np.sin(p[..., 1] * 150))
    patch = [v(x, y, -0.175 - 0.9 * max(0, 0.16 - abs(x)) ** 1.0 * 0.18) for x, y in ((0.10, 0.00), (0.21, 0.02), (0.20, -0.12), (0.09, -0.11))]
    m = m + hull(patch + [q + v(0, 0, 0.05) for q in patch], "cloth0")
    for i in range(4):
        a, b = patch[i], patch[(i + 1) % 4]
        for t in (0.25, 0.7):
            q = a + (b - a) * t
            o = q - sum(patch) / 4
            o = o / np.linalg.norm(o)
            m = m + tube([q - o * 0.022 - v(0, 0, 0.01), q + o * 0.026 - v(0, 0, 0.004)], 0.006, 5, "ink")
    for i in range(5):
        x = -0.056 + i * 0.028
        m = m + tube([(x, -0.128, -0.205), (x + 0.006, -0.222, -0.198)], 0.0055, 5, "white")
    n_ = 34
    def brim(u, w):
        a = u * TAU
        r = 0.19 + 0.24 * w
        return (math.cos(a) * r, 0.265 + 0.045 * math.sin(a * 3 + 1) * w - 0.05 * w + (0.05 if 0.60 < u < 0.68 else 0) * w, math.sin(a) * r * 0.85 - 0.01)
    m = m + sheet(brim, n_, 4, "trim", wrap=True, smooth=30) + sheet(lambda u, w: tuple(v(*brim(u, w)) - v(0, 0.022, 0)), n_, 4, "wood", wrap=True, smooth=30)
    c = lathe([(0, 0.20), (0.05, 0.198), (0.12, 0.19), (0.17, 0.16), (0.19, 0.08), (0.165, 0.01)], 18, ["cloth0", "trim", "trim", "trim", "trim"], smooth=35)
    c.pos[:, 0] += 0.10 * c.pos[:, 1]
    return m + c.moved((0, 0.255, -0.01), turn(4, 0, 6))


def mask_runaway():
    # A burrinha, the little horse of the carnival, with its ears back.
    g = [(ball((0, 0.17, 0.02), (0.20, 0.23, 0.19)), "wood", 0), (path(curve([(0, 0.13, -0.10), (0, -0.05, -0.27), (0, -0.22, -0.40)], 5), list(np.linspace(0.155, 0.095, 11))), "wood", 0.06), (ball((0, -0.245, -0.42), (0.105, 0.080, 0.085)), "wood", 0.04),
         (path(curve([(-0.085, -0.29, -0.42), (0, -0.285, -0.50), (0.085, -0.29, -0.42)], 5), 0.012), "ink", 0.004, "cut")]
    for d in (-1, 1):
        g += [(ball((d * 0.052, -0.215, -0.49), (0.022, 0.030, 0.04)), "ink", 0.006, "cut"), (ball((d * 0.155, 0.155, -0.10), (0.055, 0.062, 0.058)), "white", 0.015), (ball((d * 0.172, 0.150, -0.142), (0.024, 0.032, 0.03)), "ink", 0.0), (path(curve([(d * 0.09, 0.245, -0.14), (d * 0.17, 0.25, -0.10), (d * 0.215, 0.18, -0.05)], 4), 0.020), "wood", 0.015)]

    def paint(p, n, mat):
        w = mat == "wood"
        mat[w & (np.abs(p[:, 0]) < 0.045 + 0.02 * np.sin(p[:, 1] * 20)) & (p[:, 2] < -0.08) & (p[:, 1] > -0.17)] = "white"
    m = sculpt(g, 0.0125, 1700, paint, 50)
    for d in (-1, 1):
        m = m + sculpt([(stick((d * 0.10, 0.33, 0.04), (d * 0.21, 0.53, 0.16), 0.060, 0.012), "wood", 0), (stick((d * 0.115, 0.36, -0.01), (d * 0.20, 0.50, 0.10), 0.030, 0.006), "ink", 0.0, "cut")], 0.011, 200)
        # The bridle, with a coin on it.
        m = m + tube(curve([(d * 0.02, -0.03, -0.375), (d * 0.13, -0.06, -0.27), (d * 0.15, -0.12, -0.18)], 4), 0.016, 6, "red") + tube(curve([(d * 0.13, -0.06, -0.27), (d * 0.19, 0.08, -0.06), (d * 0.17, 0.30, 0.02)], 4), 0.015, 6, "red") + sculpt([(ball((d * 0.142, -0.058, -0.28), (0.030, 0.036, 0.018), turn(y=d * -50)), "brass", 0)], 0.009, 90)
    r = random.Random(8)
    for i in range(20):
        t = i / 19
        o = v(r.uniform(-0.05, 0.05), 0.40 - t * 0.02, -0.04 + 0.14 * t)
        a = math.radians(20 + 150 * r.random())
        p = curve([o, o + v(0.13, 0.12 + 0.05 * math.sin(a), 0.03), o + v(0.32, 0.10 + 0.13 * math.cos(a), 0.05), o + v(0.48 + r.uniform(-0.1, 0.05), 0.02 + 0.20 * math.cos(a), 0.05)], 4)
        m = m + tube(p, list(np.linspace(0.026, 0.003, len(p))), 5, ["cloth0", "trim", "red"][i % 3])
    return m


def mask_penitent():
    # A thin face that has been walking for days. The eyes are bound, and on the brow there are candles for whoever comes behind.
    g = [(ball((0, 0.08, 0), (0.225, 0.33, 0.19)), "skin", 0), (ball((0, -0.20, -0.06), (0.135, 0.19, 0.13)), "skin", 0.10), (stick((0, 0.09, -0.19), (0, -0.06, -0.265), 0.020, 0.036), "nose", 0.03),
         (path(curve([(-0.075, -0.205, -0.17), (0, -0.180, -0.205), (0.075, -0.205, -0.17)], 5), 0.014), "ink", 0.004, "cut")]
    for d in (-1, 1):
        g += [(ball((d * 0.150, -0.07, -0.125), (0.055, 0.12, 0.05)), "", 0.05, "cut"), (ball((d * 0.155, 0.035, -0.135), (0.075, 0.035, 0.05)), "cheek", 0.03), (path(curve([(d * 0.04, 0.235, -0.185), (d * 0.12, 0.205, -0.175), (d * 0.20, 0.13, -0.12)], 4), 0.024), "brow", 0.02)]
        # Wax that ran down like tears.
        g += [(path(curve([(d * 0.105, 0.06, -0.200), (d * 0.115, -0.04, -0.190), (d * 0.108, -0.13, -0.165)], 4), [0.012, 0.011, 0.010, 0.011, 0.012, 0.013, 0.014, 0.016, 0.018]), "white", 0.006)]
    m = sculpt(g, 0.0125, 1400, smooth=45)
    # The cloth over the eyes, with a knot and two ends that hang down.
    n = 30
    def band(u, w):
        a = u * TAU
        k = 1 + 0.035 * math.sin(a * 7 + w * 5)
        return (math.cos(a) * 0.236 * k, 0.175 - 0.105 * w + 0.012 * math.sin(a * 2), math.sin(a) * 0.212 * k)
    m = m + sheet(band, n, 4, "cloth0", wrap=True, smooth=40)
    for i, x in enumerate((0.03, -0.05)):
        m = m + tube(curve([(x, 0.12, 0.20), (x * 2.4 + 0.03, -0.02, 0.27), (x * 3, -0.26, 0.24), (x * 3.6, -0.40 - 0.06 * i, 0.27)], 4), [0.030, 0.034, 0.036, 0.036, 0.036, 0.034, 0.032, 0.032, 0.030, 0.028, 0.026, 0.024, 0.02][:len(curve([(0, 0, 0), (0, 1, 0), (0, 2, 0), (0, 3, 0)], 4))], 6, "cloth0", flat=0.4)
    # Thorns: iron, bent by hand.
    r = random.Random(12)
    for k in range(2):
        p = [(math.cos(a) * (0.245 + 0.012 * k), 0.268 + 0.030 * math.sin(a * 5 + k * 2.4), math.sin(a) * (0.215 + 0.012 * k)) for a in np.arange(25) / 24 * TAU]
        m = m + tube(p, 0.0145, 5, "trim", caps=False)
    for i in range(15):
        a = i / 15 * TAU + 0.2
        o = v(math.cos(a), 0, math.sin(a))
        c = v(o[0] * 0.25, 0.268 + 0.030 * math.sin(a * 5), o[2] * 0.22)
        m = m + tube([c, c + o * 0.075 + v(0, r.uniform(-0.05, 0.07), 0)], [0.013, 0.002], 5, "trim")
    # Candles that have burned for different times.
    for x, z, h in ((-0.125, -0.10, 0.11), (-0.045, -0.145, 0.17), (0.055, -0.140, 0.08), (0.130, -0.085, 0.14)):
        y = 0.08 + 0.33 * math.sqrt(max(0, 1 - (x / 0.225) ** 2 - (z / 0.19) ** 2)) - 0.02
        m = m + tube([(x, y - 0.03, z), (x, y + h, z)], [0.034, 0.029], 8, "white") + sculpt([(ball((x, y, z), (0.052, 0.022, 0.048)), "white", 0)], 0.012, 60) + tube([(x, y + h, z), (x + 0.004, y + h + 0.022, z)], 0.005, 4, "ink") + lathe([(0.0, 0.003), (0.030, 0.017), (0.085, 0.001)], 6, "eye").moved((x, y + h + 0.014, z))
    return m


def mask_lantern():
    # The sun from the banners of Olinda, hollow, with a fire inside that shows wherever there is a hole.
    g = [(ball((0, 0.0, 0), (0.285, 0.285, 0.19)), "skin", 0), (ball((0, -0.20, -0.09), (0.13, 0.085, 0.09)), "skin", 0.06), (stick((0, 0.13, -0.18), (0, 0.025, -0.245), 0.022, 0.040), "nose", 0.03),
         (ball((0, -0.128, -0.20), (0.150, 0.062, 0.16)), "ink", 0.014, "cut"), (path(curve([(-0.135, -0.090, -0.150), (0, -0.056, -0.205), (0.135, -0.090, -0.150)], 5), 0.020), "lip", 0.012)]
    for d in (-1, 1):
        g += [(ball((d * 0.185, -0.055, -0.135), (0.080, 0.072, 0.060)), "cheek", 0.025), (path(curve([(d * 0.035, 0.150, -0.205), (d * 0.10, 0.225, -0.175), (d * 0.205, 0.195, -0.115)], 5), [0.016, 0.022, 0.026, 0.028, 0.028, 0.026, 0.022, 0.017, 0.012, 0.009, 0.006]), "brow", 0.012),
              (ball((d * 0.112, 0.085, -0.20), (0.066, 0.066, 0.12)), "ink", 0.010, "cut")]
        # Punched like the tin of a lantern.
        for a, r in ((0.10, 0.245), (0.42, 0.240), (-0.20, 0.245)):
            g.append((ball((d * math.cos(a) * r, math.sin(a) * r + 0.02, -0.10), (0.013, 0.013, 0.09)), "ink", 0.003, "cut"))
    for x, y in ((0, 0.205), (-0.050, 0.248), (0.050, 0.248)):
        g.append((ball((x, y, -0.13), (0.014, 0.018, 0.09)), "ink", 0.003, "cut"))

    def paint(p, n, mat):
        # Smoke has blackened it around the holes.
        for d in (-1, 1):
            r = np.hypot(p[:, 0] - d * 0.112, p[:, 1] - 0.085)
            mat[(mat == "skin") & (r < 0.088 + 0.014 * np.sin(np.arctan2(p[:, 1] - 0.085, p[:, 0] - d * 0.112) * 7)) & (p[:, 2] < -0.05)] = "brow"
        mat[(mat == "skin") & (np.hypot(p[:, 0] / 0.180, (p[:, 1] + 0.128) / 0.088) < 1) & (p[:, 2] < -0.10)] = "lip"
    m = sculpt(g, 0.0120, 1900, paint, 55)
    # The fire inside.
    m = m + sculpt([(ball((0, -0.02, -0.02), (0.225, 0.215, 0.115)), "eye", 0)], 0.013, 260)
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.112, 0.082, -0.125), (0.046, 0.046, 0.040)), "eye", 0)], 0.009, 90)
    for i in range(5):
        x = -0.092 + i * 0.046
        h = 0.058 - 0.55 * abs(x) ** 1.4
        m = m + tube([(x, -0.185, -0.150), (x + 0.008 * (-1) ** i, -0.165 + h * 0.4, -0.158), (x - 0.004, -0.170 + h, -0.150)], [0.020, 0.017, 0.002], 7, "eye" if i % 2 == 0 else "trim")
    # Tongues of flame all the way round, taller at the top. The far ones are darker.
    r = random.Random(4)
    for row, (mat, n, big) in enumerate((("cloth0", 17, 1.25), ("cloth1", 16, 1.0), ("trim", 15, 0.66))):
        for i in range(n):
            a = TAU * (i + 0.5 * (row % 2)) / n + 0.08 * row
            c, s = math.cos(a), math.sin(a)
            if s < -0.90 and row < 2:
                continue
            long = big * (0.150 + 0.125 * max(0, s) ** 1.5) * r.uniform(0.86, 1.12)
            side = long * 0.24 * (-1 if i % 2 else 1)
            o, q = v(c, s, 0), v(-s, c, 0)
            z = 0.075 - 0.045 * row
            up = v(0, 0.055 * (1 - abs(s)), 0)
            # Few points: fine.py rounds them.
            p = [v(*q) for q in (o * 0.235 + v(0, 0, z), o * (0.27 + long * 0.35) + q * side * 0.9 + up * 0.3 + v(0, 0, z - 0.02), o * (0.27 + long * 0.72) - q * side * 0.8 + up * 0.8 + v(0, 0, z - 0.005), o * (0.27 + long) + q * side * 0.4 + up * 1.2 + v(0, 0, z - 0.02))]
            m = m + tube(p, [0.052, 0.050, 0.034, 0.003], 6, mat, flat=0.55)
    # A ring of tin that holds it together.
    return m + tube([(math.cos(a) * 0.262, math.sin(a) * 0.262 , -0.052) for a in np.arange(25) / 24 * TAU], 0.013, 5, "brass", caps=False)


def mask_strongman():
    # Whoever lifts the piano at the fair. Everything about him is wide, and the moustache is wider.
    g = [(ball((0, 0.10, 0.01), (0.255, 0.285, 0.21)), "skin", 0), (box((0, -0.175, -0.035), (0.225, 0.125, 0.135), 0.075), "skin", 0.10), (ball((0, -0.265, -0.150), (0.105, 0.062, 0.060)), "skin", 0.035), (ball((0, -0.262, -0.215), (0.010, 0.050, 0.03)), "", 0.014, "cut"),
         # A nose that was broken twice.
         (path([(0.004, 0.135, -0.195), (0.030, 0.075, -0.245), (0.012, 0.035, -0.268), (-0.006, 0.000, -0.290)], [0.028, 0.036, 0.040, 0.058]), "nose", 0.02), (ball((-0.060, 0.000, -0.245), (0.034, 0.030, 0.036)), "nose", 0.015), (ball((0.050, 0.000, -0.245), (0.034, 0.030, 0.036)), "nose", 0.015),
         (box((0, -0.150, -0.205), (0.118, 0.040, 0.07), 0.018), "ink", 0.010, "cut"),
         (path(curve([(0.16, 0.36, -0.10), (0.185, 0.27, -0.155), (0.165, 0.215, -0.175)], 4), 0.008), "", 0.006, "cut")]
    for d in (-1, 1):
        g += [(path(curve([(d * 0.010, 0.150, -0.215), (d * 0.10, 0.185, -0.205), (d * 0.215, 0.150, -0.120)], 5), 0.036), "skin", 0.03),
              (ball((d * 0.175, -0.010, -0.135), (0.072, 0.066, 0.058)), "cheek", 0.03), (ball((d * 0.225, -0.215, -0.02), (0.065, 0.085, 0.10)), "skin", 0.05),
              # Ears like cauliflowers.
              (ball((d * 0.268, 0.070, 0.02), (0.045, 0.080, 0.055)), "nose", 0.02), (ball((d * 0.295, 0.105, 0.005), (0.036, 0.040, 0.040)), "nose", 0.012), (ball((d * 0.290, 0.030, 0.005), (0.030, 0.032, 0.036)), "nose", 0.012), (ball((d * 0.300, 0.068, -0.030), (0.016, 0.026, 0.03)), "ink", 0.008, "cut"),
              (ball((d * 0.030, -0.006, -0.310), (0.016, 0.014, 0.03)), "ink", 0.004, "cut")]
    g += eyehole(0.118, 0.092, -0.20, (0.056, 0.036, 0.10), 10)

    def paint(p, n, mat):
        # Not shaved since the last fair.
        chin = (mat == "skin") & (p[:, 1] < -0.115 - 0.30 * np.maximum(0, 0.18 - np.abs(p[:, 0]))) & (p[:, 1] > -0.36) & (p[:, 2] < 0.05)
        mat[chin] = "cloth2"
    m = sculpt(g, 0.0125, 1900, paint, 50)
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.118, 0.088, -0.150), 0.031), "white", 0)], 0.010, 80) + sculpt([(ball((d * 0.110, 0.086, -0.178), (0.012, 0.014, 0.008)), "ink", 0)], 0.005, 40)
        # One brow, nearly.
        m = m + tube(curve([(d * 0.016, 0.158, -0.250), (d * 0.10, 0.212, -0.232), (d * 0.200, 0.205, -0.165), (d * 0.246, 0.165, -0.105)], 2), [0.018, 0.026, 0.030, 0.030, 0.026, 0.015, 0.003], 6, "hair", flat=0.75)
        # The moustache: thick under the nose, waxed, and curled up at the ends.
        for k, (z, fat) in enumerate(((-0.262, 1.0), (-0.238, 0.80))):
            p = curve([(d * 0.004, -0.050 - 0.012 * k, z - 0.012), (d * 0.095, -0.092 - 0.022 * k, z - 0.010), (d * 0.225, -0.108 - 0.018 * k, z + 0.055), (d * 0.375, -0.040 - 0.010 * k, z + 0.085), (d * 0.425, 0.060, z + 0.080), (d * 0.365, 0.105, z + 0.070), (d * 0.330, 0.062, z + 0.065)], 2)
            t = np.linspace(0, 1, len(p))
            m = m + tube(p, list(fat * (0.030 + 0.026 * np.sin(np.minimum(t * 3.6, math.pi / 2 + t)) ) * (1 - t ** 2.2) + 0.004), 7, "hair")
    # Teeth pressed together. One is gold.
    for i in range(6):
        for y, h in ((-0.132, 0.034), (-0.168, 0.032)):
            m = m + block((-0.085 + i * 0.034, y, -0.180 + 0.9 * abs(-0.085 + i * 0.034) ** 1.6), (0.031, h, 0.030), "brass" if (i, y) == (4, -0.132) else "white", turn(y=(i - 2.5) * -5), 0.007)
    # A leather band with studs, and one curl that is all he has left.
    n = 36
    def band(u, w):
        a = u * TAU
        y = 0.245 + 0.075 * w
        k = math.sqrt(max(0.02, 1 - ((y - 0.10) / 0.285) ** 2)) * 1.035
        return (math.cos(a) * 0.255 * k, y - 0.018 * math.sin(a), 0.01 + math.sin(a) * 0.21 * k)
    m = m + sheet(band, n, 3, "leather2", wrap=True, smooth=40)
    for w in (0.0, 1.0):
        m = m + tube([band(i / n, w) for i in range(0, n + 1, 2)], 0.009, 5, "leather", caps=False)
    for i in range(9):
        a = math.radians(200 + i * 17.5)
        x, y, z = band(a / TAU, 0.5)
        big = 1.5 if i == 4 else 1.0
        m = m + sculpt([(ball((x, y, z), (0.020 * big, 0.020 * big, 0.018 * big)), "brass", 0)], 0.007, 80)
    p = [v(0.0 + math.cos(a) * r_ - 0.005, 0.352 + math.sin(a) * r_, -0.155 - 0.002 * i) for i, (a, r_) in enumerate(zip(np.linspace(math.radians(95), math.radians(95 + 470), 14), np.linspace(0.056, 0.012, 14)))]
    p = [v(0.020, 0.405, -0.02), v(0.012, 0.425, -0.08)] + p
    return m + tube(p, list(np.linspace(0.020, 0.006, len(p))), 5, "hair")


MASKS = {k[5:]: f for k, f in list(globals().items()) if k.startswith("mask_")}


# ---------- parts of the whip ----------

def cord(points, fat=0.03, end=None, n=6, mat="leather2"):
    p = curve([v(*q) for q in points], n)
    return tube(p, list(np.linspace(fat, end or fat * 0.45, len(p))), 8, mat)


def plait(points, fat, n=8, mats=("leather2", "leather")):
    """A braided cord."""
    p = curve([v(*q) for q in points], n)
    m = Mesh()
    for k in range(3):
        q = []
        for i in range(len(p)):
            d = p[min(i + 1, len(p) - 1)] - p[max(i - 1, 0)]
            d = d / np.linalg.norm(d)
            a = np.cross(d, v(0.1, 0.2, 1))
            a = a / np.linalg.norm(a)
            t = i * 0.85 + k * TAU / 3
            q.append(p[i] + (a * math.cos(t) + np.cross(d, a) * math.sin(t)) * fat * 0.55)
        m = m + tube(q, fat * 0.62, 6, mats[k % len(mats)])
    return m


def handle(a, b, fat=0.06, mat="wood"):
    a, b = v(*a), v(*b)
    d = b - a
    m = tube([a, a + d * 0.2, a + d * 0.8, b], [fat * 1.25, fat * 0.92, fat * 0.95, fat * 1.05], 12, mat)
    return m + tube([a - d * 0.05, a + d * 0.03], fat * 1.4, 12, "brass") + tube([b - d * 0.03, b + d * 0.05], fat * 1.25, 12, "brass")


def riding_crop():
    m = handle((-0.55, -0.62, 0), (-0.32, -0.34, 0), 0.062, "leather") + tube([(-0.32, -0.34, 0), (0.36, 0.48, 0)], [0.034, 0.018], 9, "wood")
    q = [turn(z=-39) @ v(x, y, z) + v(0.36, 0.48, 0) for x, y in ((-0.035, -0.02), (0.035, -0.02), (0.085, 0.13), (0.085, 0.30), (0, 0.38), (-0.085, 0.30), (-0.085, 0.13)) for z in (-0.014, 0.014)]
    m = m + hull(q, "leather2") + tube(curve([(-0.52, -0.58, -0.06), (-0.62, -0.40, -0.10), (-0.48, -0.30, -0.10), (-0.40, -0.44, -0.06)], 6), 0.013, 6, "red")
    return m


def spinning_top():
    m = lathe([(-0.50, 0.004), (-0.40, 0.028), (-0.34, 0.05), (-0.18, 0.22), (0.0, 0.36), (0.12, 0.38), (0.22, 0.32), (0.27, 0.16), (0.30, 0.07), (0.42, 0.055), (0.46, 0.075), (0.49, 0.03)], 26, ["steel", "steel", "wood", "red", "trim", "red", "wood", "wood", "wood", "brass", "brass"], smooth=40).moved((0, 0, 0), turn(z=16))
    p = [turn(z=16) @ v(math.cos(a) * (0.10 + a * 0.011), -0.30 + a * 0.0075, math.sin(a) * (0.10 + a * 0.011)) for a in np.linspace(0, 5 * TAU, 120)]
    m = m + tube([q * 1.03 for q in p[::1]], 0.013, 5, "white")
    m = m + tube(curve([p[-1] * 1.03, (0.55, -0.02, -0.2), (0.72, 0.28, -0.1), (0.52, 0.50, 0)], 6), 0.013, 5, "white")
    for i in range(3):
        a0 = i * 2.1
        m = m + mark(lambda: tube([v(math.cos(a) * (0.52 + 0.05 * i), -0.44 + 0.01 * i, math.sin(a) * (0.40 + 0.05 * i)) for a in np.linspace(a0, a0 + 1.5, 10)], 0.010, 5, "ink"))
    return m


def drovers_cord():
    m = handle((-0.10, -0.86, -0.12), (0.02, -0.44, -0.12), 0.055, "wood")
    p = [v(math.cos(a) * (0.46 - 0.012 * a), 0.16 + math.sin(a) * (0.40 - 0.012 * a), -0.03 + 0.012 * a) for a in np.linspace(-1.45, 4 * TAU, 130)]
    return m + plait([(0.02, -0.44, -0.12)] + [tuple(q) for q in p[::4]], 0.036, 5) + cord([p[-1], (0.24, 0.02, -0.12), (0.58, -0.20, -0.14), (0.52, -0.52, -0.1)], 0.026, 0.006)


def skipping_rope():
    m = handle((-0.52, -0.66, 0), (-0.40, -0.26, 0), 0.062, "red") + handle((0.52, -0.66, 0), (0.40, -0.26, 0), 0.062, "red")
    p = [(-0.40, -0.26, 0), (-0.42, 0.10, 0.04), (-0.28, 0.52, 0.06), (0, 0.66, 0.06), (0.28, 0.52, 0.06), (0.42, 0.10, 0.04), (0.40, -0.26, 0)]
    m = m + plait(p, 0.034, 9, ("white", "bone", "rope"))
    # What it does.
    for x, h in ((-0.10, 0.22), (0.10, 0.22), (0.0, 0.38)):
        m = m + mark(lambda: tube([(x, -0.30, -0.05), (x, -0.30 + h, -0.05)], 0.018, 6, "trim") + hull([v(x - 0.055, -0.30 + h, -0.05), v(x + 0.055, -0.30 + h, -0.05), v(x, -0.30 + h + 0.11, -0.05), v(x, -0.29 + h, -0.075)], "trim"))
    return m


def jingle(at, s, way=(0, -1, 0)):
    at = v(*at)
    return sculpt([(ball(at, s), "brass", 0), (box(at + v(0, -s * 0.45, -s * 0.8), (s * 0.55, s * 0.07, s * 0.6)), "ink", 0, "cut"), (ball(at + v(-s * 0.55, -s * 0.45, -s * 0.72), s * 0.15), "ink", 0, "cut"), (ball(at + v(s * 0.55, -s * 0.45, -s * 0.72), s * 0.15), "ink", 0, "cut"), (hoop(at + v(0, s * 1.05, 0), (s * 0.28, s * 0.28), s * 0.10, turn(x=90)), "brass", 0)], s * 0.12, 420)


def bell_cord():
    """The cord swings down in two bows, and eight bells hang along it."""
    import mounted
    # Eight with everything on them would be too much for one picture.
    one = mounted.bell(False)
    p = [(-0.74, 0.80, 0.0), (-0.36, 0.50, 0.0), (0.24, 0.48, 0.0), (0.66, 0.62, 0.0), (0.80, 0.40, 0.0), (0.58, 0.10, 0.0), (0.10, -0.08, 0.0), (-0.44, -0.06, 0.0), (-0.74, 0.12, 0.0)]
    m = plait(p, 0.040, 9) + sculpt([(ball(p[0], 0.062), "brass", 0), (ball(p[-1], 0.062), "brass", 0)], 0.014, 160)
    for i, (at, w) in enumerate(mounted.along_line(np.array(curve(p, 8)), (0.09, 0.20, 0.305, 0.41, 0.605, 0.71, 0.815, 0.92))):
        m = m + one.moved(tuple(at + v(0, -0.035, -0.03)), turn(x=-72, z=(-9, 6, -4, 8, 7, -6, 5, -8)[i]), 3.0)
    return m


def three_tails():
    m = handle((0, -0.80, 0), (0, -0.36, 0), 0.066, "leather") + sculpt([(ball((0, -0.33, 0), (0.075, 0.06, 0.075)), "leather2", 0)], 0.014, 200)
    for d in (-1, 0, 1):
        s = d * 0.5
        m = m + plait([(d * 0.03, -0.32, 0), (s * 0.45, 0.0, -0.05), (s * 1.15, 0.24, 0), (s * 0.95 + (0.10 if d == 0 else 0), 0.52, 0.04)], 0.032, 7)
        e = v(s * 0.95 + (0.10 if d == 0 else 0), 0.52, 0.04)
        m = m + sculpt([(ball(e + v(0, 0.03, 0), 0.050), "brass", 0)], 0.012, 90)
        m = m + cord([e, e + v(d * -0.04 + 0.02, 0.12, 0), e + v(d * 0.05, 0.24, 0)], 0.016, 0.004, 5, "red")
    return m


def tailwhip():
    p = curve([(-0.62, -0.42, 0), (-0.20, -0.52, 0), (0.22, -0.40, 0), (0.42, -0.06, 0), (0.24, 0.24, 0), (-0.08, 0.26, 0), (-0.18, 0.06, 0), (0.0, -0.06, 0)], 8)
    k = len(p)
    r = [0.155 * (1 - i / (k - 1)) ** 0.8 + 0.008 for i in range(k)]
    m = tube(p, [q * (1 + 0.05 * (i % 2)) for i, q in enumerate(r)], 14, lambda a, b: "cloth1" if (int(a * 14) + int(b * 40)) % 2 else "cloth2", smooth=30)
    for i in range(1, k - 5, 2):
        d = p[i + 1] - p[i - 1]
        d = d / np.linalg.norm(d)
        o = v(d[1], -d[0], 0)
        m = m + hull([p[i] + o * r[i] * 0.85 - d * r[i] * 0.42, p[i] + o * r[i] * 0.85 + d * r[i] * 0.42, p[i] + o * (r[i] * 1.75) + d * r[i] * 0.5, p[i] + o * r[i] * 0.7 - v(0, 0, 0.03), p[i] + o * r[i] * 0.7 + v(0, 0, 0.03)], "trim")
    for i in range(3):
        m = m + mark(lambda: tube([v(math.cos(a), math.sin(a), 0) * (0.62 + i * 0.09) + v(0.02, -0.08, 0.1) for a in np.linspace(0.25 - 0.10 * i, 1.35 - 0.1 * i, 9)], [0.004, 0.012, 0.016, 0.018, 0.018, 0.016, 0.012, 0.008, 0.003], 5, "ink"))
    return m


def fishhook(at, s, z=0.0):
    p = curve([(0, 0.62, 0), (0, 0.10, 0), (0.0, -0.22, 0), (0.17, -0.42, 0), (0.36, -0.24, 0), (0.36, 0.0, 0)], 7)
    k = len(p)
    m = tube(p, [0.034] * (k - 4) + [0.032, 0.026, 0.016, 0.004], 9, "steel")
    m = m + hull([v(0.345, -0.10, -0.012), v(0.345, -0.10, 0.012), v(0.345, -0.03, 0), v(0.24, -0.14, 0), v(0.35, -0.13, 0)], "steel")
    m = m + tube([v(math.cos(a) * 0.055, 0.67 + math.sin(a) * 0.055, 0) for a in np.arange(13) / 12 * TAU], 0.017, 6, "steel", caps=False)
    return m.moved(at, turn(z=z), s)


def fish_hooks():
    m = fishhook((-0.06, -0.02, -0.10), 1.0, 0) + fishhook((-0.32, 0.02, 0.05), 0.80, 28) + fishhook((0.22, 0.12, 0.05), 0.72, -26)
    for a, b in (((-0.06, 0.66, -0.1), (-0.02, 0.95, 0)), ((-0.60, 0.50, 0.05), (-0.04, 0.95, 0)), ((0.44, 0.55, 0.05), (0.0, 0.95, 0))):
        m = m + cord([a, ((a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5 + 0.05, 0), b], 0.020, 0.018, 5, "red")
    return m


def needle():
    m = lathe([(-0.98, 0.001), (-0.70, 0.018), (-0.20, 0.036), (0.42, 0.042), (0.60, 0.060), (0.86, 0.050), (0.92, 0.01)], 16, "bone", smooth=60)
    m = m + sculpt([(box((0, 0.73, -0.05), (0.018, 0.085, 0.05), 0.01), "ink", 0)], 0.007, 120)
    m = m + tube(curve([(0.02, 0.72, -0.14), (0.26, 0.62, -0.10), (0.30, 0.22, 0.0), (-0.16, 0.10, -0.12), (-0.28, -0.20, 0.0), (0.16, -0.32, -0.10), (0.26, -0.62, 0.0), (0.06, -0.86, 0)], 8), 0.015, 6, "red")
    m = m + tube(curve([(-0.02, 0.72, -0.12), (-0.22, 0.80, -0.05), (-0.34, 0.62, 0)], 6), 0.015, 6, "red")
    return m.moved((0, 0, 0), turn(z=-36))


def faster_than_sound():
    r = random.Random(4)
    m = Mesh()
    for i in range(18):
        a = i / 18 * TAU + 0.1
        l = (0.62 if i % 2 else 0.36) + r.uniform(-0.06, 0.06)
        c, s = math.cos(a), math.sin(a)
        t = v(-s, c, 0) * 0.055
        p = v(0.22 + c * 0.17, 0.20 + s * 0.17, 0.02)
        m = m + hull([p - t, p + t, p - v(0, 0, 0.05), p + v(c, s, 0) * l], "trim" if i % 2 else "red")
    m = m + plait([(-0.88, -0.66, -0.1), (-0.52, -0.62, -0.1), (-0.42, -0.24, -0.12), (-0.10, -0.22, -0.12), (0.06, 0.02, -0.12)], 0.042, 8)
    m = m + sculpt([(ball((0.07, 0.04, -0.12), 0.062), "leather", 0)], 0.012, 120) + cord([(0.07, 0.04, -0.12), (0.12, 0.12, -0.14), (0.20, 0.13, -0.14), (0.24, 0.22, -0.14)], 0.022, 0.005, 5, "white")
    return m


# ---------- parts of the shotgun ----------

def pipe(a, b, r0, wall, mat, n=26):
    """A tube you can look into."""
    a, b = v(*a), v(*b)
    d = (b - a) / np.linalg.norm(b - a)
    m = tube([a, b], r0, n, mat) + tube([b - d * 0.001, b + d * 0.004], r0 - wall, n, "ink")
    return m


def kickback():
    m = Mesh() + tube([(-0.72, 0, 0), (-0.10, 0, 0)], 0.15, 24, "steel") + tube([(-0.12, 0, 0), (0.56, 0, 0)], 0.225, 24, "steel2") + tube([(-0.14, 0, 0), (-0.07, 0, 0)], 0.245, 24, "brass") + tube([(0.52, 0, 0), (0.60, 0, 0)], 0.245, 24, "brass") + tube([(0.60, 0, 0), (0.606, 0, 0)], 0.155, 24, "ink")
    for i in range(3):
        for a in (35, 90, 145):
            t = math.radians(a)
            m = m + block((0.06 + i * 0.17, math.sin(t) * 0.218, -math.cos(t) * 0.218 if a != 90 else 0), (0.085, 0.035, 0.12), "ink", turn(x=a - 90), 0.01)
        for d in (-1, 1):
            o = v(0.06 + i * 0.17, 0.24, 0)
            m = m + hull([o + v(-0.035, 0, 0), o + v(0.035, 0, 0), o + v(-0.10 - 0.03 * i, 0.26 + 0.05 * (i % 2), 0), o + v(0, 0.02, -0.03)], "trim")
    return m.moved((0, 0, 0), turn(y=-28, z=10))


def reverse_choke():
    """A grapnel, thrown: four hooks that bend back, a ring, and the rope behind it."""
    m = tube([(-0.02, -0.30, 0), (-0.02, 0.42, 0)], [0.085, 0.060], 18, "steel") + tube([(-0.02, 0.02, 0), (-0.02, 0.09, 0)], 0.110, 20, "brass")
    for i in range(4):
        a = math.radians(24 + 90 * i)
        out, t = v(math.cos(a), 0, math.sin(a)), v(-math.sin(a), 0, math.cos(a))
        at = lambda r, y: v(-0.02, y, 0) + out * r
        p = curve([at(0.03, -0.26), at(0.16, -0.50), at(0.40, -0.52), at(0.58, -0.30), at(0.62, -0.04)], 8)
        m = m + tube(p, list(np.linspace(0.075, 0.046, len(p))), 14, "steel", flat=1.2)
        c = at(0.62, -0.06)
        m = m + hull([c + t * 0.12, c - t * 0.12, c + out * 0.04, c - out * 0.05, c - v(0, 0.12, 0), at(0.60, 0.22)], "steel2", 25)
    ring = [v(-0.02 + math.cos(a) * 0.10, 0.52 + math.sin(a) * 0.10, 0) for a in np.linspace(0, TAU, 28)]
    m = m + tube(ring, 0.030, 10, "brass", caps=False)
    rope = curve([(-0.02, 0.44, -0.05), (0.06, 0.62, -0.06), (0.24, 0.66, 0.0), (0.40, 0.56, 0.04), (0.58, 0.62, 0), (0.70, 0.82, 0)], 9)
    return (m + tube(rope, [0.045 + 0.008 * (i % 2) for i in range(len(rope))], 9, "rope") + sculpt([(ball((0.05, 0.60, -0.05), 0.080), "rope", 0)], 0.016, 120)).moved(rot=turn(z=24))


def brass_horn():
    prof = [(0.0, 0.055), (0.35, 0.060), (0.62, 0.085), (0.82, 0.14), (0.96, 0.24), (1.04, 0.38), (1.06, 0.44), (1.045, 0.43), (0.94, 0.215), (0.78, 0.10), (0.60, 0.05)]
    m = lathe(prof, 30, ["brass"] * 6 + ["trim"] + ["brass"] * 2 + ["ink"], smooth=50)
    for y in (0.10, 0.30, 0.55):
        m = m + tube([(0, y, 0), (0, y + 0.05, 0)], 0.085, 20, "trim")
    m = m.moved((0, -0.5, 0), turn(x=0)) 
    for i in range(3):
        m = m + tube([(-0.13 + i * 0.0, -0.36 + i * 0.13, -0.05), (0.13, -0.36 + i * 0.13, -0.05)], 0.034, 9, "brass") + sculpt([(ball((-0.16, -0.36 + i * 0.13, -0.05), 0.042), "white", 0)], 0.011, 80)
    return m.moved((0, 0, 0), turn(x=-46) @ turn(z=0)).moved((0, 0, 0), turn(z=-38))


def long_tom():
    m = tube([(-1.0, 0, 0), (1.0, 0, 0)], [0.085, 0.066], 20, "steel") + tube([(1.0, 0, 0), (1.004, 0, 0)], 0.044, 18, "ink")
    for x in (-0.95, -0.55, -0.12, 0.34, 0.80):
        m = m + tube([(x, 0, 0), (x + 0.055, 0, 0)], 0.105, 20, "brass")
    m = m + tube([(-1.0, -0.15, 0), (0.55, -0.135, 0)], 0.052, 14, "steel2") + block((-0.62, -0.17, 0), (0.52, 0.12, 0.13), "wood", None, 0.03) + sculpt([(ball((0.95, 0.085, 0), 0.024), "white", 0)], 0.007, 60)
    for i, (y, l) in enumerate(((0.21, 0.52), (0.30, 0.34))):
        m = m + mark(lambda: tube([(0.30 - l, y, 0), (0.30 + l, y, 0)], 0.012, 5, "ink") + hull([v(0.30 + l, y - 0.04, 0), v(0.30 + l, y + 0.04, 0), v(0.40 + l, y, 0), v(0.31 + l, y, -0.02)], "ink"))
    return m.moved((0, 0, 0), turn(z=34) @ turn(y=-24))


def both_barrels():
    m = Mesh()
    for d in (-1, 1):
        x = d * 0.225
        m = m + tube([(x, 0, 0), (x, 0, 1.2)], 0.215, 28, "steel") + tube([(x, 0, -0.03), (x, 0, 0.05)], 0.235, 28, "brass") + tube([(x, 0, -0.034), (x, 0, -0.030)], 0.165, 28, "ink")
        m = m + sculpt([(ball((x, -0.02, -0.036), (0.10, 0.10, 0.012)), "red", 0), (ball((x, -0.02, -0.046), (0.035, 0.035, 0.010)), "brass", 0)], 0.010, 200)
    m = m + block((0, 0.20, 0.4), (0.09, 0.06, 1.0), "steel2", None, 0.01) + sculpt([(ball((0, 0.27, 0.03), 0.035), "white", 0)], 0.010, 60)
    for i in range(9):
        a = math.radians(-20 + i * 27.5)
        c, s = math.cos(a), math.sin(a)
        p = v(c * 0.56, s * 0.42, 0.1)
        t = v(-s, c, 0) * 0.030
        m = m + hull([p - t, p + t, p + v(c, s, 0) * (0.24 if i % 2 else 0.15), p - v(0, 0, 0.02)], "trim")
    return m


def short_goodbye():
    """The whole gun, because that is what changes: a pot for a barrel, a stump for a stock."""
    X = lambda rings, mat, n=34: tube([(x, 0.12, 0) for x, _ in rings], [q for _, q in rings], n, mat, smooth=40)
    m = X([(0.16, 0.27), (0.10, 0.31), (-0.20, 0.33), (-0.46, 0.38), (-0.58, 0.43)], "steel") + X([(0.10, 0.34), (0.00, 0.345)], "brass") + X([(-0.58, 0.46), (-0.60, 0.485), (-0.68, 0.49), (-0.70, 0.47)], "brass") + X([(-0.700, 0.40), (-0.704, 0.395)], "ink")
    for i in range(9):
        a = -1.2 + i / 8 * 2.4
        for x, q in ((0.05, 0.345), (-0.64, 0.49)):
            m = m + pip((x, 0.12 + math.sin(a) * q, -math.cos(a) * q), 0.026, "steel2")
    ear = [(-0.24 - 0.17 * math.cos(t), 0.14, -0.33 - 0.15 * math.sin(t)) for t in np.linspace(0, math.pi, 16)]
    m = m + tube(ear, 0.034, 10, "steel2") + pip((-0.66, 0.64, 0), (0.035, 0.055, 0.03), "tooth")
    m = m + sculpt([(box((0.30, 0.06, 0), (0.19, 0.20, 0.17), 0.05), "steel", 0), (box((0.36, -0.14, 0), (0.15, 0.06, 0.09), 0.03), "steel", 0.03)], 0.014, 900)
    m = m + block((0.30, 0.05, -0.18), (0.28, 0.22, 0.03), "brass", None, 0.012)
    m = m + tube(curve([(0.36, 0.22, -0.08), (0.44, 0.38, -0.08), (0.42, 0.50, -0.08), (0.32, 0.53, -0.08)], 6), [0.05] * 7 + [0.036] * 6 + [0.024] * 6, 9, "steel2")
    m = m + tube(curve([(0.18, -0.16, 0), (0.16, -0.36, 0), (0.32, -0.42, 0), (0.46, -0.32, 0), (0.48, -0.18, 0)], 6), 0.022, 8, "brass")
    m = m + tube(curve([(0.30, -0.16, 0), (0.27, -0.26, 0), (0.31, -0.33, 0)], 5), 0.020, 7, "steel2")
    p = curve([(0.44, 0.08, 0), (0.62, 0.00, 0), (0.80, -0.14, 0), (0.92, -0.27, 0)], 6)
    m = m + tube(p, 0.155, 24, "wood", flat=1.1)
    end, d = p[-1], (p[-1] - p[-2]) / np.linalg.norm(p[-1] - p[-2])
    m = m + tube([end - d * 0.005, end + d * 0.015], [0.158, 0.146], 24, "bone", flat=1.1)
    for i in range(12):
        a = i / 12 * TAU
        side = v(-d[1], d[0], 0) * math.cos(a) * 0.12 + v(0, 0, math.sin(a) * 0.12)
        m = m + tube([end + side, end + side * 1.05 + d * (0.05 + 0.06 * ((i * 7) % 5) / 4)], [0.030, 0.003], 5, "bone")
    for k, mat in ((6, "red"), (8, "trim"), (10, "red")):
        d2 = (p[k + 1] - p[k]) / np.linalg.norm(p[k + 1] - p[k])
        m = m + tube([p[k] + v(-d2[1], d2[0], 0) * math.cos(a) * 0.170 + v(0, 0, math.sin(a) * 0.170) for a in np.linspace(0, TAU, 25)], 0.022, 7, mat, caps=False)
    # The handkerchief.
    o = v(-0.24, 0.13, -0.49)
    m = m + sculpt([(ball(o, (0.065, 0.055, 0.05)), "white", 0)], 0.012, 160)
    for i, (dx, l) in enumerate(((-0.22, 0.52), (0.10, 0.44), (-0.04, 0.60))):
        q = [o + v(dx * t + 0.03 * math.sin(t * 6 + i), -l * t, -0.02 * i - 0.03 * math.sin(t * 4)) for t in np.linspace(0, 1, 9)]
        for k in range(8):
            f, g = 0.035 + 0.075 * k / 8, 0.035 + 0.075 * (k + 1) / 8
            w, h = v(1, 0.12, 0), v(0, 0, 0.010)
            m = m + hull([x + y for x in (q[k] - w * f, q[k] + w * f, q[k + 1] - w * g, q[k + 1] + w * g) for y in (h, -h)], "white", 60)
    return m.moved((-0.06, 0.0, 0), turn(z=-6))


def ejector_seat():
    p = [v(math.cos(a) * 0.25, -0.52 + a / TAU * 0.145, math.sin(a) * 0.25) for a in np.linspace(0, 5 * TAU, 130)]
    m = tube(p, 0.040, 8, "steel") + block((0, -0.60, 0), (0.78, 0.09, 0.62), "wood", None, 0.02)
    m = m + sculpt([(box((0, 0.27, 0), (0.36, 0.055, 0.30), 0.05), "leather", 0), (box((0, 0.56, 0.27), (0.33, 0.26, 0.05), 0.05), "leather", 0.03)], 0.02, 900)
    for x in (-0.18, 0.0, 0.18):
        for y in (0.46, 0.66):
            m = m + sculpt([(ball((x, y, 0.205), 0.026), "brass", 0)], 0.008, 50)
    for x, h in ((-0.56, 0.30), (0.56, 0.30)):
        m = m + mark(lambda: tube([(x, -0.35, 0), (x, -0.35 + h, 0)], 0.022, 6, "ink") + hull([v(x - 0.07, -0.35 + h, 0), v(x + 0.07, -0.35 + h, 0), v(x, -0.35 + h + 0.15, 0), v(x, -0.34 + h, -0.03)], "ink"))
    return m


def spur():
    u = curve([(-0.62, 0.34, 0.0), (-0.20, 0.36, -0.18), (0.10, 0.10, -0.24), (0.10, -0.16, -0.10), (-0.20, -0.22, 0.10), (-0.62, -0.10, 0.18)], 7)
    m = tube(u, 0.050, 10, "steel", flat=1.4) + tube(curve([(0.10, 0.0, -0.18), (0.30, 0.02, -0.18), (0.46, -0.06, -0.18)], 5), [0.060] * 6 + [0.045] * 5, 10, "steel")
    c = v(0.62, -0.10, -0.18)
    for i in range(10):
        a = i / 10 * TAU
        d = v(math.cos(a), math.sin(a), 0)
        t = v(-d[1], d[0], 0) * 0.052
        m = m + hull([c + d * 0.10 - t, c + d * 0.10 + t, c + d * 0.30, c + d * 0.12 + v(0, 0, 0.018), c + d * 0.12 - v(0, 0, 0.018)], "brass")
    m = m + tube([c - v(0, 0, 0.022), c + v(0, 0, 0.022)], 0.125, 20, "brass") + tube([c - v(0, 0, 0.05), c + v(0, 0, 0.05)], 0.035, 12, "ink")
    for q in ((-0.60, 0.34, 0.0), (-0.60, -0.10, 0.18)):
        m = m + sculpt([(ball(q, 0.075), "brass", 0)], 0.014, 120)
        m = m + tube(curve([q, v(*q) + v(-0.16, 0.0, 0), v(*q) + v(-0.26, -0.10, 0)], 5), 0.040, 7, "leather", flat=0.5)
    return m


# ---------- everything else ----------

def tooth(gold="brass"):
    g = [(box((0, 0.16, 0), (0.27, 0.20, 0.20), 0.12), gold, 0), (stick((-0.15, 0.02, 0), (-0.19, -0.44, 0.0), 0.125, 0.035), gold, 0.08), (stick((0.15, 0.02, 0), (0.20, -0.42, 0.0), 0.125, 0.035), gold, 0.08), (ball((0, 0.40, 0), (0.12, 0.055, 0.2)), "", 0.05, "cut")]
    return sculpt(g, 0.016, 1300, smooth=60)


def hook():
    p = curve([(0, 0.62, 0), (0.0, 0.40, 0), (-0.02, 0.18, 0), (0.22, 0.0, 0), (0.24, -0.26, 0), (0.0, -0.44, 0), (-0.26, -0.30, 0), (-0.28, -0.12, 0)], 7)
    k = len(p)
    m = tube(p, [0.060] * (k - 9) + list(np.linspace(0.060, 0.006, 9)), 12, "steel") + tube([v(math.cos(a) * 0.13, 0.73 + math.sin(a) * 0.13, 0) for a in np.arange(21) / 20 * TAU], 0.036, 8, "brass", caps=False)
    m = m + sculpt([(box((0, 0.86, 0.02), (0.55, 0.085, 0.035), 0.02), "leather", 0)], 0.016, 500) + sculpt([(hoop((0, 0.86, -0.03), (0.13, 0.12), 0.025, turn(x=90)), "brass", 0)], 0.012, 300)
    for x in (-0.42, -0.28, 0.28, 0.42):
        m = m + sculpt([(ball((x, 0.86, -0.02), 0.024), "brass", 0)], 0.008, 40)
    return m


def drink():
    m = lathe([(-0.42, 0.0), (-0.42, 0.20), (-0.38, 0.215), (0.34, 0.285), (0.342, 0.262), (0.24, 0.252)], 28, ["bone", "bone", "bone", "white", "white"], smooth=40) + tube([(0, -0.36, 0), (0, 0.235, 0)], [0.225, 0.268], 26, "trim") + tube([(0, 0.235, 0), (0, 0.24, 0)], 0.262, 26, "white")
    for y in (-0.22, 0.0, 0.20):
        m = m + tube([v(math.cos(a), 0, math.sin(a)) * (0.262 + (y + 0.22) * 0.10) + v(0, y, 0) for a in np.arange(29) / 28 * TAU], 0.008, 5, "white", caps=False)
    for x, z, a, h in ((0.12, 0.06, -20, 1.0), (0.02, 0.12, -8, 1.15)):
        c = Mesh()
        for i in range(5):
            y = -0.2 + i * h / 5
            c = c + tube([(0, y, 0), (0, y + h / 5 - 0.02, 0)], 0.052, 12, "cloth1") + tube([(0, y + h / 5 - 0.025, 0), (0, y + h / 5 + 0.005, 0)], 0.064, 12, "bone")
        m = m + c.moved((x, 0.05, z), turn(z=a))
        t = v(x, 0.05, z) + turn(z=a) @ v(0, -0.2 + h, 0)
        for k in range(4):
            b = math.radians(30 + k * 38)
            m = m + feather(t, (math.cos(b), math.sin(b), 0), 0.38, 0.035, "cloth1" if k % 2 else "trim", 0.02)
    return m + sculpt([(ball((-0.24, 0.36, -0.10), (0.14, 0.14, 0.035)), "trim", 0), (ball((-0.24, 0.36, -0.135), (0.105, 0.105, 0.02)), "white", 0)], 0.012, 400)


def sack():
    """Open, so things can go in. The mouth is held by a rope."""
    def body(u, w):
        # Up the outside, over the rim and down inside.
        a = u * TAU
        out = w <= 0.72
        k = w / 0.72 if out else 1 - (w - 0.72) / 0.28 * 0.75
        y = -0.62 + k * 0.98
        big = 0.10 + 0.50 * min(k * 5, 1) ** 0.55 * (1 - 0.30 * k ** 2)
        neck = math.exp(-((k - 0.80) / 0.09) ** 2)
        big = big * (1 - 0.24 * neck) + 0.10 * max(k - 0.86, 0) / 0.14
        fold = 0.020 * math.sin(a * 9 + 2 * math.sin(k * 4)) * (0.35 + 1.6 * neck) + 0.018 * math.sin(a * 3 + k * 7)
        sag = 0.05 * math.sin(a * 2 + 0.6) * (k > 0.86) * (k - 0.86) / 0.14
        r = big + fold - (0 if out else 0.022)
        return (r * math.cos(a), y + sag, r * math.sin(a) * 0.86)
    m = sheet(body, 54, 34, lambda u, w: "veil" if w > 0.80 else "burlap", wrap=True, smooth=60)
    at = -0.62 + 0.80 * 0.98
    ring = [v(math.cos(a) * 0.375, at + 0.012 * math.sin(a * 3), math.sin(a) * 0.325) for a in np.linspace(0, TAU, 40)]
    for d in (0.0, 0.042):
        m = m + tube([p + v(0, d, 0) for p in ring], 0.024, 7, "rope", caps=False)
    m = m + sculpt([(ball((0.06, at + 0.02, -0.35), (0.055, 0.05, 0.045)), "rope", 0)], 0.012, 220)
    m = m + tube(curve([(0.05, at, -0.36), (-0.04, at - 0.16, -0.46), (-0.02, at - 0.34, -0.50)], 8), 0.019, 6, "rope") + tube(curve([(0.08, at, -0.36), (0.18, at - 0.12, -0.45), (0.17, at - 0.24, -0.50)], 8), 0.019, 6, "rope")
    # Somebody mended it.
    patch = lambda u, w: (lambda x, y: (x, y, -0.86 * math.sqrt(max(0.565 ** 2 - x * x, 0)) - 0.022 + 0.05 * (y + 0.2)))(-0.30 + 0.22 * u + 0.02 * w, -0.36 + 0.24 * w - 0.03 * u)
    m = m + sheet(patch, 6, 6, "cloth0", smooth=60)
    for i in range(5):
        for a, b in (((i / 4, -0.07), (i / 4, 0.09)), ((i / 4, 0.91), (i / 4, 1.07))):
            m = m + tube([v(*patch(*a)) + v(0, 0, -0.006), v(*patch(*b)) + v(0, 0, -0.012)], 0.007, 5, "white")
    return m


def pan():
    """One half of the smith's scales, on three chains. What you sell goes in here."""
    m = lathe([(-0.60, 0.001), (-0.60, 0.20), (-0.55, 0.36), (-0.46, 0.50), (-0.40, 0.575), (-0.375, 0.60), (-0.36, 0.585), (-0.40, 0.55), (-0.46, 0.47), (-0.53, 0.34), (-0.565, 0.18), (-0.57, 0.001)], 48, "brass", smooth=50)
    m = m + tube([v(math.cos(a) * 0.59, -0.368, math.sin(a) * 0.59) for a in np.linspace(0, TAU, 48)], 0.020, 7, "trim", caps=False)
    top = (0, 0.88, 0)
    for a in (0.5, 0.5 + TAU / 3, 0.5 + 2 * TAU / 3):
        end = v(math.cos(a) * 0.57, -0.36, math.sin(a) * 0.57)
        for i in range(15):
            p, q = end + (v(*top) - end) * (i / 15), end + (v(*top) - end) * ((i + 1.15) / 15)
            side = v(math.sin(a), 0, -math.cos(a)) * 0.022 if i % 2 else v(math.cos(a), 0.3, math.sin(a)) * 0.022
            m = m + tube([p, (p + q) / 2 + side, q, (p + q) / 2 - side, p], 0.0085, 5, "steel", caps=False)
        m = m + sculpt([(ball(tuple(end), (0.035, 0.035, 0.035)), "trim", 0)], 0.012, 60)
    ring = [v(math.cos(a) * 0.06, 0.93 + math.sin(a) * 0.06, 0) for a in np.linspace(0, TAU, 20)]
    return m + tube(ring, 0.016, 7, "trim", caps=False)


def stitch():
    m = lathe([(-0.30, 0.20), (-0.25, 0.20), (-0.24, 0.13), (0.24, 0.13), (0.25, 0.20), (0.30, 0.20), (0.30, 0.03)], 24, "wood", smooth=30) + tube([v(math.cos(a) * (0.165 + 0.01 * math.sin(a * 0.31)), -0.22 + 0.44 * a / (13 * TAU), math.sin(a) * 0.165) for a in np.linspace(0, 13 * TAU, 330)], 0.020, 5, "red")
    n = lathe([(-0.62, 0.001), (-0.40, 0.020), (0.30, 0.032), (0.42, 0.046), (0.56, 0.04), (0.60, 0.005)], 12, "bone", smooth=60) + sculpt([(box((0, 0.46, -0.04), (0.014, 0.06, 0.03), 0.006), "ink", 0)], 0.006, 90)
    m = m.moved((-0.06, -0.10, 0.10), turn(z=12)) + n.moved((0.18, 0.05, -0.22), turn(z=-32))
    return m + tube(curve([(0.06, 0.12, -0.1), (0.30, 0.30, -0.25), (0.47, 0.46, -0.26), (0.60, 0.20, -0.2), (0.46, -0.10, -0.1), (0.62, -0.36, 0)], 7), 0.017, 5, "red")


def hammer(at, a, s=1.0):
    m = tube([(0, -0.72, 0), (0, 0.30, 0)], [0.052, 0.040], 10, "wood") + block((0, 0.36, 0), (0.42, 0.17, 0.16), "steel", None, 0.025) + block((0.24, 0.36, 0), (0.09, 0.21, 0.20), "steel2", None, 0.03) + hull([v(-0.20, 0.44, -0.08), v(-0.20, 0.44, 0.08), v(-0.20, 0.28, -0.08), v(-0.20, 0.28, 0.08), v(-0.42, 0.30, -0.08), v(-0.42, 0.30, 0.08)], "steel")
    return m.moved(at, turn(z=a), s)


# ---------- items ----------
# For the item cards and the shelf of rare things. Not in the game yet, board/looks/ shows them.

def firecracker_string():
    line = curve([(-0.50, 0.62, 0), (-0.22, 0.42, 0.02), (0.08, 0.10, 0), (0.12, -0.26, 0.02), (0.02, -0.62, 0)], 8)
    m = tube(line, 0.020, 6, "rope")
    r = random.Random(4)
    for i in range(6, len(line) - 1, 2):
        p, side = line[i], 1 if i % 4 else -1
        rot = turn(z=side * (58 + r.uniform(-9, 9)), y=r.uniform(-25, 25))
        c = lathe([(-0.44, 0.001), (-0.44, 0.070), (-0.40, 0.074), (-0.36, 0.070), (-0.10, 0.070), (-0.05, 0.075), (0.0, 0.070), (0.005, 0.045), (-0.01, 0.001)], 14, ["trim", "trim", "trim", "cloth0", "cloth0", "trim", "trim", "ink"], smooth=30)
        m = m + c.moved(tuple(p), rot) + tube([p, p + rot @ v(0, -0.03, 0)], 0.012, 5, "rope")
    tail = [line[-1], line[-1] + v(0.05, -0.10, 0), line[-1] + v(0.02, -0.18, 0)]
    m = m + tube(tail, 0.014, 5, "rope")
    for i in range(7):
        a = i / 7 * TAU
        m = m + feather(tail[-1], (math.cos(a), math.sin(a), -0.2), 0.10, 0.014, "trim")
    return m


def paper_umbrella():
    """The small one you dance frevo with."""
    n, m = 8, Mesh()
    mats = ["cloth0", "trim", "cloth1", "bone"] * 2
    for i in range(n):
        a0, a1 = i / n * TAU, (i + 1) / n * TAU
        def f(u, w, a0=a0, a1=a1):
            a = a0 + (a1 - a0) * u
            big = 0.74 * math.sin(w * 1.25) / math.sin(1.25) * (1 - 0.075 * math.sin(u * math.pi) * w)
            return (big * math.cos(a), 0.42 * math.cos(w * 1.25) / 1.0 - 0.13 + 0.02 * math.sin(u * math.pi) * w, big * math.sin(a))
        m = m + sheet(f, 8, 12, mats[i], smooth=60)
        tip = v(0.74 * math.cos(a0), -0.0, 0.74 * math.sin(a0))
        m = m + tube([v(0.05 * math.cos(a0), 0.27, 0.05 * math.sin(a0)), v(0.42 * math.cos(a0), 0.18, 0.42 * math.sin(a0)), tip], 0.010, 5, "steel") + sculpt([(ball(tuple(tip), 0.024), "trim", 0)], 0.010, 60)
        for k in range(3):
            b = a0 + (a1 - a0) * (k + 0.5) / 3
            m = m + tube([v(0.70 * math.cos(b), 0.0, 0.70 * math.sin(b)), v(0.72 * math.cos(b), -0.11, 0.72 * math.sin(b))], [0.013, 0.004], 5, mats[(i + 1) % n])
    m = m + tube([(0, 0.40, 0), (0, -0.72, 0)], 0.018, 8, "wood") + tube(curve([(0, -0.70, 0), (0, -0.86, 0), (0.08, -0.93, 0), (0.15, -0.84, 0)], 5), 0.032, 8, "cloth0") + sculpt([(ball((0, 0.33, 0), (0.05, 0.05, 0.05)), "trim", 0)], 0.012, 80)
    return m.moved((0, 0.10, 0), turn(z=-24) @ turn(x=30))


def marching_drum():
    """An alfaia: a barrel with ropes from edge to edge."""
    m = lathe([(-0.36, 0.44), (-0.18, 0.47), (0.18, 0.47), (0.36, 0.44)], 36, ["cloth0", "trim", "cloth0"], smooth=60)
    for y in (-0.38, 0.38):
        m = m + lathe([(y - 0.055, 0.46), (y - 0.055, 0.52), (y + 0.055, 0.52), (y + 0.055, 0.46)], 36, "wood", smooth=30)
        m = m + lathe([(y * 1.14, 0.47), (y * 1.16, 0.44), (y * 1.17, 0.001)], 36, "bone", smooth=30)
    k = 11
    for i in range(k):
        a, b, c = i / k * TAU, (i + 0.5) / k * TAU, (i + 1) / k * TAU
        at = lambda a, y: v(math.cos(a) * 0.535, y, math.sin(a) * 0.535)
        m = m + tube([at(a, 0.40), at(b, -0.40)], 0.015, 6, "bone") + tube([at(b, -0.40), at(c, 0.40)], 0.015, 6, "bone")
        mid = (at(a, 0.0) + at(b, 0.0)) / 2
        m = m + block(tuple(mid * 1.0), (0.05, 0.09, 0.03), "leather2", turn(y=-math.degrees((a + b) / 2) + 90), 0.01)
    m = m.moved((0, 0, 0), turn(x=-28, z=10))
    for a, x in ((38, 0.16), (-30, -0.12)):
        s = tube([(0, -0.55, 0), (0, 0.42, 0)], [0.030, 0.022], 9, "wood") + sculpt([(ball((0, 0.47, 0), (0.075, 0.09, 0.075)), "bone", 0)], 0.02, 160)
        m = m + s.moved((x, 0.26, -0.56), turn(z=a, x=-6))
    return m


def church_key():
    g = [(path([(0, -0.62, 0), (0, 0.30, 0)], 0.052), "steel", 0), (box((0.15, -0.52, 0), (0.13, 0.055, 0.030), 0.01), "steel", 0.01), (box((0.12, -0.34, 0), (0.10, 0.045, 0.030), 0.01), "steel", 0.01),
         (box((0.24, -0.47, 0), (0.035, 0.09, 0.030), 0.01), "steel", 0.0)]
    m = sculpt(g, 0.012, 900)
    for y in (0.24, 0.31):
        m = m + lathe([(y - 0.03, 0.05), (y - 0.02, 0.085), (y + 0.02, 0.085), (y + 0.03, 0.05)], 16, "trim", smooth=40)
    # The ring is a cross in a circle.
    ring = [v(math.cos(a) * 0.20, 0.55 + math.sin(a) * 0.20, 0) for a in np.linspace(0, TAU, 40)]
    m = m + tube(ring, 0.040, 9, "steel", caps=False)
    for a in range(4):
        d = v(math.cos(a * TAU / 4), math.sin(a * TAU / 4), 0)
        m = m + tube([v(0, 0.55, 0), v(0, 0.55, 0) + d * 0.20], [0.026, 0.040], 7, "trim")
    m = m + sculpt([(ball((0, 0.55, 0), (0.055, 0.055, 0.045)), "lip", 0)], 0.012, 120)
    p = curve([(0.10, 0.70, 0.02), (0.34, 0.66, 0.05), (0.42, 0.34, 0.03), (0.34, 0.06, 0.06)], 5)
    return (m + sheet(lambda u, w: p[int(round(w * (len(p) - 1)))] + v((u - 0.5) * 0.09, (u - 0.5) * 0.05, 0), 1, len(p) - 1, "red")).moved((0, 0, 0), turn(z=-18))


def rooster():
    """Painted clay, like from the market in Caruaru."""
    g = [(ball((0, -0.10, 0), (0.34, 0.27, 0.21)), "bone", 0), (path(curve([(-0.16, 0.02, 0), (-0.27, 0.26, 0), (-0.27, 0.42, 0)], 5), [0.18] * 4 + [0.13] * 4 + [0.105] * 3), "bone", 0.05),
         (ball((-0.28, 0.45, 0), (0.115, 0.11, 0.095)), "bone", 0.03), (path([(-0.37, 0.45, 0), (-0.50, 0.41, 0)], [0.045, 0.010]), "trim", 0.01)]
    for x, y, r in ((-0.35, 0.57, 0.050), (-0.27, 0.61, 0.060), (-0.19, 0.57, 0.050)):
        g.append((ball((x, y, 0), (r, r * 1.3, 0.030)), "lip", 0.02))
    g += [(ball((-0.38, 0.33, 0), (0.035, 0.075, 0.030)), "lip", 0.02), (ball((0.02, -0.40, 0), (0.24, 0.05, 0.20)), "cloth1", 0.02), (path([(0.0, -0.30, 0.07), (0.0, -0.40, 0.07)], 0.030), "trim", 0.02), (path([(0.0, -0.30, -0.07), (0.0, -0.40, -0.07)], 0.030), "trim", 0.02)]
    m = sculpt(g, 0.014, 1600, smooth=50)
    for d in (-1, 1):
        m = m + sculpt([(ball((-0.31, 0.48, d * 0.085), 0.022), "ink", 0)], 0.008, 60)
        for i in range(4):
            m = m + feather((-0.12 + i * 0.055, 0.0 - i * 0.03, d * 0.195), (0.9, -0.12 - i * 0.12, 0), 0.32 - i * 0.03, 0.065, ["cloth1", "trim", "cloth0", "ink"][i])
    for i in range(7):
        a = 0.25 + i * 0.20
        q = curve([(0.24, -0.02, (i - 3) * 0.022), (0.30 + 0.24 * math.cos(a), 0.10 + 0.36 * math.sin(a), (i - 3) * 0.03), (0.34 + 0.42 * math.cos(a - 0.7), 0.06 + 0.42 * math.sin(a - 0.5), (i - 3) * 0.035)], 7)
        m = m + tube(q, [0.030] + [0.050] * (len(q) - 2) + [0.006], 7, ["cloth0", "cloth1", "trim", "ink", "cloth0", "cloth1", "trim"][i], flat=0.5)
    return m


def crown_of_teeth():
    m = lathe([(-0.16, 0.44), (-0.16, 0.49), (0.02, 0.50), (0.02, 0.45)], 40, "trim", smooth=30)
    for y in (-0.15, 0.01):
        m = m + tube([v(math.cos(a) * 0.495, y, math.sin(a) * 0.495) for a in np.linspace(0, TAU, 44)], 0.020, 7, "trim", caps=False)
    r = random.Random(8)
    for i in range(15):
        a, h = i / 15 * TAU, r.uniform(0.17, 0.25) * (1.35 if i % 3 == 0 else 1)
        g = [(box((0, h, 0), (0.062, 0.050, 0.050), 0.03), "teeth", 0), (path([(-0.025, h, 0), (-0.03, 0.0, 0)], [0.045, 0.024]), "teeth", 0.03), (path([(0.025, h, 0), (0.03, 0.0, 0)], [0.045, 0.024]), "teeth", 0.03)]
        m = m + sculpt(g, 0.013, 240, smooth=60).moved((math.cos(a) * 0.475, 0, math.sin(a) * 0.475), turn(y=90 - math.degrees(a)) @ turn(z=r.uniform(-7, 7), x=-7))
    for i in range(5):
        a = i / 5 * TAU + 0.3
        m = m + sculpt([(ball((math.cos(a) * 0.51, -0.07, math.sin(a) * 0.51), (0.045, 0.045, 0.045)), "lip", 0)], 0.012, 90)
    return m.moved((0, -0.05, 0), turn(x=-16))


def votive_hand():
    """What people leave in a church for a wish that came true, carved in pale wood."""
    g = [(box((0, -0.05, 0), (0.20, 0.21, 0.075), 0.07), "bone", 0), (path([(0, -0.25, 0), (0, -0.62, 0)], [0.125, 0.135]), "bone", 0.06)]
    for x, h, a in ((-0.150, 0.33, 9), (-0.050, 0.43, 3), (0.055, 0.40, -3), (0.150, 0.28, -9)):
        d = turn(z=a) @ v(0, 1, 0)
        g.append((path([v(x, 0.10, 0), v(x, 0.10, 0) + d * h * 0.55, v(x, 0.10, 0) + d * h], [0.054, 0.050, 0.040]), "bone", 0.02))
    g.append((path(curve([(0.16, -0.16, 0), (0.30, -0.02, -0.03), (0.36, 0.14, -0.04)], 4), [0.070] * 4 + [0.055] * 4 + [0.045]), "bone", 0.03))
    g += [(ball((0, -0.04, -0.09), (0.075, 0.050, 0.045)), "white", 0.004), (ball((0, -0.04, -0.125), (0.030, 0.030, 0.025)), "ink", 0.002)]
    m = sculpt(g, 0.012, 2200, smooth=60)
    for y in (-0.44, -0.49):
        m = m + tube([v(math.cos(a) * 0.137, y, math.sin(a) * 0.137) for a in np.linspace(0, TAU, 26)], 0.022, 7, "red", caps=False)
    for x in (-0.05, 0.07):
        p = curve([(0.02, -0.46, -0.14), (x, -0.60, -0.17), (x * 2.2, -0.80, -0.13)], 5)
        m = m + sheet(lambda u, w, p=p: p[int(round(w * (len(p) - 1)))] + v((u - 0.5) * 0.075, 0, 0), 1, len(p) - 1, "red")
    return m


def tin_pin():
    """A badge for your costume: pressed tin with paint in it. These are what your points buy."""
    m = lathe([(0.06, 0.001), (0.06, 0.40), (0.02, 0.50), (-0.03, 0.52), (-0.05, 0.49)], 48, ["cloth1", "cloth1", "trim", "trim"], smooth=40).moved((0, 0, 0), turn(x=-90))
    heart = [(ball((d * 0.115, 0.075, -0.06), (0.145, 0.145, 0.055)), "lip", 0.02) for d in (-1, 1)] + [(path([(0, 0.02, -0.06), (0, -0.23, -0.06)], [0.17, 0.02]), "lip", 0.06)]
    m = m + sculpt(heart, 0.012, 900, smooth=60)
    for i in range(16):
        a = i / 16 * TAU
        m = m + tube([v(math.cos(a) * 0.36, math.sin(a) * 0.36, -0.065), v(math.cos(a) * 0.45, math.sin(a) * 0.45, -0.055)], [0.022, 0.010], 6, "trim")
    return m.moved((0, 0, 0), turn(y=16, x=6))


ITEMS = [firecracker_string, paper_umbrella, marching_drum, church_key, rooster, crown_of_teeth, votive_hand, tin_pin]


PARTS = [riding_crop, spinning_top, drovers_cord, skipping_rope, bell_cord, three_tails, tailwhip, fish_hooks, needle, faster_than_sound,
         kickback, reverse_choke, brass_horn, long_tom, both_barrels, short_goodbye, ejector_seat, spur]


# ---------- your weapons, lying on the bench ----------
# On their side, with the end that hurts towards -x.

def braid(line, r, mats, sides=6, step=0.5, thin=0.62):
    """Strands around a line. `r` is how thick all of it is at each point."""
    k = len(line)
    out = Mesh()
    way = np.gradient(line, axis=0)
    way = way / np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-9)
    side = np.cross(way, v(0.1, 0.2, 1.0))
    side = side / np.linalg.norm(side, axis=1, keepdims=True)
    up = np.cross(way, side)
    n = len(mats)
    for j, m in enumerate(mats):
        a = np.arange(k) * step + j * TAU / n
        off = (side * np.cos(a)[:, None] + up * np.sin(a)[:, None]) * (np.asarray(r) * thin)[:, None]
        out = out + tube([tuple(q) for q in line + off], [q * 0.66 for q in r], sides, m, smooth=70)
    return out


def pip(c, r, mat, rot=None):
    """A small round thing, cheap enough to have many."""
    r = v(*([r] * 3 if np.isscalar(r) else r))
    pos, tri, n, k = [], [], 12, 8
    for i in range(k + 1):
        for j in range(n):
            a, b = math.pi * i / k, TAU * j / n
            q = v(math.sin(a) * math.cos(b), math.sin(a) * math.sin(b), math.cos(a)) * r
            pos.append(v(*c) + (rot @ q if rot is not None else q))
    for i in range(k):
        for j in range(n):
            a, b = i * n + j, i * n + (j + 1) % n
            tri += [(a, a + n, b + n), (a, b + n, b)]
    return Mesh(pos, tri, mat, 80)


def ribbon(points, wide, mat):
    """Cloth that hangs from somewhere: a flat strip, with a swallow's tail."""
    p = curve(points, 6)
    way = np.gradient(p, axis=0)
    side = np.cross(way, v(0, 0, 1.0))
    side = side / np.maximum(np.linalg.norm(side, axis=1, keepdims=True), 1e-9)
    k = len(p)
    pos, tri = [], []
    for i in range(k):
        t = i / (k - 1)
        w = wide * (0.7 + 0.3 * t)
        for e in (-1, 0, 1):
            pos.append(p[i] + side[i] * e * w + v(0, 0, 0.004 * math.sin(t * 9) * e) + (way[i] / np.linalg.norm(way[i]) * -wide * 1.2 if i == k - 1 and e == 0 else 0))
    for i in range(k - 1):
        for e in (0, 1):
            a = i * 3 + e
            tri += [(a, a + 3, a + 4), (a, a + 4, a + 1)]
    return Mesh(pos, tri, mat, 50)


LAID_MID, LAID_END = v(-0.58, -0.022, 0.0), v(-1.21, -0.070, 0)


def laid_line(big=0.200, turns=3.27, less=0.030):
    """How the cord of the whip lies there: away from the handle, a few times around, and off to the right."""
    c = LAID_MID
    q = [(-0.26, 0.012 + 0.020 * math.sin(3.0), 0), (-0.30, 0.040, 0), (-0.36, 0.085, -0.004)]
    for a in np.linspace(math.radians(66), math.radians(66) + turns * TAU, int(turns * 19.5)):
        k = (a - 1.15) / TAU
        q.append(tuple(c + v(math.cos(a) * (big - less * k), math.sin(a) * (big * 0.79 - less * 0.8 * k), -0.030 + 0.020 * k)))
    return np.array(curve([v(*o) for o in q + [(-0.735, -0.150, -0.035), (-0.830, -0.185, -0.02), (-0.930, -0.130, 0), (-1.03, -0.040, 0), (-1.13, -0.022, 0), tuple(LAID_END)]], 5))


def laid_whip():
    """The whip for looking at, in pieces that parts can replace. The handle is on the left, and the cord goes around and ends on the right."""
    on = lambda t: v(0.24 - t * 0.50, 0.012 + 0.020 * math.sin(t * 3.0), 0)
    ts = np.linspace(0, 1, 40)
    r = 0.0235 + 0.0045 * np.cos(ts * 5.2) - 0.004 * ts
    m = tube([tuple(on(t)) for t in ts], list(r * 0.92), 24, "wood", smooth=60)
    # Three strips plaited over the grip, and a lighter one that crosses them.
    for d, n, mat, wide in ((1, 3, "leather2", 0.0068), (-1, 3, "leather", 0.0068), (1, 1, "trim", 0.0022)):
        for k in range(n):
            line = []
            for i in range(110):
                t = 0.20 + 0.66 * i / 109
                a = (k + (0.5 if mat == "trim" else 0)) / max(n, 1) * TAU + d * t * TAU * 4.5
                q = np.interp(t, ts, r) * (1.02 + (0.10 if math.sin(a * 3 + d) > 0 else 0.0)) + (0.002 if mat == "trim" else 0)
                line.append(tuple(on(t) + v(0, math.cos(a) * q, math.sin(a) * q)))
            m = m + tube(line, wide, 7, mat, flat=0.5, caps=False, smooth=70)
    for t, l, big in ((0.17, 0.016, 1.42), (0.87, 0.020, 1.45), (0.985, 0.012, 1.25), (0.03, 0.010, 1.30)):
        c, q = on(t), float(np.interp(t, ts, r)) * big
        m = m + tube([(c[0] - l, c[1], 0), (c[0] - l * 0.6, c[1], 0), (c[0], c[1], 0), (c[0] + l * 0.6, c[1], 0), (c[0] + l, c[1], 0)], [q * 0.90, q, q * 0.95, q, q * 0.90], 30, "brass", smooth=60)
    # A laughing skull at the end, that looks at you.
    c = on(0) + v(0.052, 0.004, 0)
    face = [(ball(c, (0.044, 0.046, 0.044)), "bone", 0), (box(c + v(-0.012, -0.034, -0.012), (0.026, 0.020, 0.024), 0.010), "bone", 0.014),
            (ball(c + v(-0.030, -0.006, -0.026), (0.014, 0.010, 0.014)), "bone", 0.008), (ball(c + v(0.024, -0.008, -0.028), (0.014, 0.010, 0.014)), "bone", 0.008)]
    for d in (-1, 1):
        face.append((ball(c + v(-0.004 + d * 0.0175, 0.004, -0.042), (0.0125, 0.0135, 0.016)), "ink", 0.002, "cut"))
    face += [(ball(c + v(-0.004, -0.015, -0.044), (0.0045, 0.0075, 0.010)), "ink", 0.001, "cut")]
    m = m + sculpt(face, 0.0032, 900, smooth=60)
    for i in range(6):
        m = m + pip(c + v(-0.026 + i * 0.0085, -0.034 + 0.0018 * abs(i - 2.5), -0.036), (0.0038, 0.0085, 0.0045), "white")
    # The cord: thick where it leaves the handle, around three times, and thin at the end.
    whole, m, c = [("handle", m)], Mesh(), LAID_MID
    p = laid_line()
    t = np.linspace(0, 1, len(p))
    m = m + braid(p, 0.0185 * (1 - 0.68 * t ** 0.9), ["leather2", "leather", "leather2", "leather"], 6, 0.42)
    # Tied once with red thread where the rings meet.
    for d in (-0.008, 0.0, 0.008):
        a = 2.6 + d * 9
        for f in (0.150,):
            o = c + v(math.cos(a) * f * 1.10, math.sin(a) * f * 0.92, -0.012)
            w = v(math.cos(a), math.sin(a) * 0.8, 0)
            ring = [tuple(o + w * math.cos(b) * 0.056 + v(0, 0, math.sin(b) * 0.034)) for b in np.linspace(0, TAU, 25)]
            m = m + tube(ring, 0.0052, 7, "red", caps=False, smooth=70)
    # The knot, and the tuft that cracks.
    e = p[-1]
    whole, m = whole + [("cord", m)], pip(e, 0.017, "brass")
    for a in (-0.9, -0.45, 0.0, 0.45, 0.9):
        m = m + tube([tuple(o) for o in curve([e, e + v(-0.055, -0.016 + a * 0.030, 0.004 * a), e + v(-0.120, -0.010 + a * 0.075, -0.006 * a)], 7)], list(np.linspace(0.0060, 0.0010, 15)), 6, "red", smooth=70)
    for i, (mat, x, l) in enumerate((("cloth1", 0.0, 0.110), ("trim", -0.010, 0.085), ("red", 0.012, 0.130))):
        o = on(0.90) + v(x, -0.020, -0.018 - i * 0.004)
        whole[0] = ("handle", whole[0][1] + ribbon([o, o + v(0.016 - i * 0.016, -l * 0.35, -0.010), o + v(-0.010 + i * 0.012, -l * 0.7, 0.004), o + v(0.012 - i * 0.02, -l, -0.006)], 0.0090, mat))
    return whole + [("tip", m)]


def laid_shotgun():
    """The shotgun for looking at, from its side: the stock on the left, both muzzles on the right."""
    m = Mesh()
    X = lambda rings, n, mat, y, z: tube([(x, y, z) for x, _ in rings], [q for _, q in rings], n, mat, smooth=50)
    for z in (0.034, -0.034):
        m = m + X([(0.004, 0.006), (0.001, 0.020), (-0.008, 0.031), (-0.022, 0.0370), (-0.035, 0.0380), (-0.055, 0.0375), (-0.10, 0.0352), (-0.30, 0.0338), (-0.60, 0.0318), (-0.735, 0.0312)], 40, "steel", 0.046, z)
        for a, b, q in ((-0.300, -0.326, 0.0392), (-0.333, -0.339, 0.0372), (-0.716, -0.750, 0.0372), (-0.704, -0.709, 0.0348), (-0.060, -0.072, 0.0392)):
            m = m + X([(a, q * 0.965), (a - 0.003, q), (b + 0.003, q), (b, q * 0.965)], 40, "brass", 0.046, z)
        m = m + X([(-0.7502, 0.0270), (-0.7512, 0.0265)], 30, "ink", 0.046, z)
        # A line of gold down the barrel, and a few leaves.
        for y in (0.012, -0.012):
            m = m + tube([(x, 0.046 + y, z - math.sqrt(0.0330 ** 2 - y * y) - 0.0008 + (x + 0.30) * -0.0035) for x in np.linspace(-0.36, -0.69, 14)], 0.0011, 5, "trim", smooth=70)
        for i in range(9):
            x = -0.385 - i * 0.036
            m = m + pip((x, 0.046 + 0.0042 * (-1) ** i, z - 0.0325 - (x + 0.30) * 0.0035), (0.0125, 0.0036, 0.0028), "trim", turn(z=28 * (-1) ** i))
    m = m + block((-0.385, 0.0775, 0), (0.70, 0.010, 0.020), "steel2", bevel=0.003) + pip((-0.725, 0.092, 0), (0.010, 0.013, 0.0065), "tooth")
    whole, m = [("barrels", m)], Mesh()
    # The body: steel, with a brass plate let into it.
    m = m + sculpt([(box((0.020, 0.010, 0), (0.088, 0.050, 0.052), 0.016), "steel", 0), (box((0.034, 0.050, 0), (0.056, 0.026, 0.040), 0.016), "steel", 0.012), (box((0.064, -0.034, 0), (0.054, 0.016, 0.022), 0.010), "steel", 0.012),
                    (box((0.020, 0.006, -0.056), (0.070, 0.033, 0.006), 0.004), "ink", 0.001, "cut")], 0.0036, 1500, smooth=50)
    body, m = m, Mesh()
    c = v(0.020, 0.006, -0.0520)
    m = m + block(c, (0.132, 0.058, 0.007), "brass", bevel=0.0035)
    for k in range(16):
        a, l = k / 16 * TAU, 0.0265 if k % 2 == 0 else 0.0205
        s, t = math.cos(a), math.sin(a)
        n = v(-t, s, 0)
        m = m + hull([c + v(s * 0.0135, t * 0.0135, -0.0035) + n * 0.0026, c + v(s * 0.0135, t * 0.0135, -0.0035) - n * 0.0026, c + v(s * l, t * l, -0.0035), c + v(s * 0.0145, t * 0.0145, -0.0072)], "trim")
    m = m + sculpt([(ball(c + v(0, 0, -0.0035), (0.0120, 0.0120, 0.0060)), "trim", 0), (ball(c + v(0.0042, 0.0025, -0.0105), (0.0018, 0.0026, 0.004)), "ink", 0.0004, "cut"), (ball(c + v(-0.0042, 0.0025, -0.0105), (0.0018, 0.0026, 0.004)), "ink", 0.0004, "cut"), (box(c + v(0, -0.0042, -0.0100), (0.0048, 0.0009, 0.004)), "ink", 0, "cut")], 0.0009, 500, smooth=50)
    for x in (-0.055, 0.055):
        for y in (-0.019, 0.019):
            o = c + v(x, y, -0.0035)
            m = m + tube([tuple(o), tuple(o + v(0, 0, -0.0022))], [0.0046, 0.0040], 14, "steel2") + block(o + v(0, 0, -0.0024), (0.0066, 0.0010, 0.0008), "ink", turn(z=40 * x * 50))
        m = m + tube(curve([c + v(x * 0.90, -0.020, -0.0036), c + v(x * 0.62, 0.0, -0.0042), c + v(x * 0.90, 0.020, -0.0036)], 6), 0.0011, 5, "ink")
    plates, m = m, Mesh()
    # The hammers are birds that peck.
    for z in (0.030, -0.036):
        neck = curve([(0.052, 0.048, z), (0.080, 0.085, z), (0.078, 0.122, z), (0.052, 0.136, z)], 5)
        m = m + sculpt([(path(neck, list(np.linspace(0.0150, 0.0105, len(neck)))), "steel", 0), (ball((0.050, 0.137, z), (0.0165, 0.0140, 0.0125)), "steel", 0.006), (path([(0.038, 0.135, z), (0.018, 0.126, z), (0.010, 0.112, z)], [0.0085, 0.0055, 0.0018]), "brass", 0.002),
                        (path([(0.062, 0.146, z), (0.086, 0.160, z), (0.104, 0.156, z)], [0.0070, 0.0055, 0.0028]), "steel", 0.004), (ball((0.047, 0.141, z - 0.0125), 0.0038), "ink", 0.0004, "cut")], 0.0017, 700, smooth=55)
    birds, m = m, body
    # The guard and two triggers.
    m = m + tube(curve([(-0.036, -0.034, 0), (-0.046, -0.066, 0), (-0.022, -0.096, 0), (0.022, -0.100, 0), (0.054, -0.078, 0), (0.078, -0.052, 0), (0.108, -0.056, 0)], 8), 0.0062, 10, "brass", flat=1.35, smooth=70)
    for x in (-0.010, 0.020):
        m = m + tube(curve([(x, -0.040, 0), (x - 0.007, -0.060, 0), (x + 0.004, -0.078, 0)], 6), list(np.linspace(0.0052, 0.0034, 13)), 9, "steel2", smooth=70)
    whole, m = whole + [("body", m), ("birds", birds), ("plates", plates)], Mesh()
    # The stock, one piece of dark wood with a worn cheek.
    line = curve([(0.082, 0.014, 0), (0.135, 0.000, 0), (0.200, -0.030, 0), (0.290, -0.066, 0), (0.400, -0.098, 0)], 6)
    k = len(line)
    m = m + sculpt([(path(line[: k // 2 + 2], [0.0410 - 0.0085 * math.sin(min(i / 8, 1) * math.pi) for i in range(k // 2 + 2)]), "wood", 0),
                    (path([(0.215, -0.040, 0), (0.300, -0.072, 0), (0.396, -0.092, 0)], [0.034, 0.046, 0.056]), "wood", 0.030), (path([(0.300, -0.092, 0), (0.400, -0.142, 0)], [0.034, 0.042]), "wood", 0.035), (box((0.472, -0.12, 0), (0.030, 0.12, 0.07), 0, turn(z=8)), "wood", 0.002, "cut")], 0.0052, 2200, smooth=60)
    m = m + sculpt([(box((0.446, -0.112, 0), (0.0060, 0.080, 0.050), 0.006, turn(z=8)), "brass", 0)], 0.0036, 700, smooth=50)
    for y in (-0.062, -0.166):
        m = m + sculpt([(ball((0.455 + (y + 0.114) * -0.13, y, 0), (0.0055, 0.008, 0.010)), "steel2", 0)], 0.0022, 90)
    # Wire around the old crack, a carved flower, and a notch for every parade.
    for i in range(9):
        t = 0.142 + i * 0.0072
        o = v(t, np.interp(t, line[:, 0], line[:, 1]) if hasattr(line, "shape") else -0.004 - (t - 0.142) * 0.45, 0)
        ring = [tuple(o + v(math.sin(a) * 0.012, math.cos(a) * 0.0368, math.sin(a) * 0.0350)) for a in np.linspace(0, TAU, 33)]
        m = m + tube(ring, 0.0031, 7, "brass" if i % 3 else "steel2", caps=False, smooth=70)
    o = v(0.330, -0.094, -0.0475)
    for i in range(8):
        a = i / 8 * TAU
        m = m + pip(o + v(math.cos(a) * 0.0155, math.sin(a) * 0.0155, 0.0015 * math.cos(a) - 0.0005), (0.0110, 0.0052, 0.0036), ["bone", "red"][i % 2], turn(z=math.degrees(a)))
    m = m + pip(o + v(0, 0, -0.0025), 0.0066, "trim")
    for i in range(7):
        m = m + block((0.262 + i * 0.0085, -0.034 - i * 0.0032, -0.0385 - i * 0.0008), (0.0024, 0.020, 0.0040), "ink", turn(z=12), 0.0008)
    stock, m = m, Mesh()
    # The wood that slides, cut across so it doesn't slip, between two rings.
    f = lambda x: 0.0400 + 0.0050 * math.sin((x + 0.35) * -14) + 0.0022 * (1 if math.sin(x * 520) > 0 else -1) * (abs(x + 0.455) < 0.085)
    xs = np.linspace(-0.342, -0.572, 100)
    m = m + tube([(x, -0.004, 0) for x in xs], [f(x) for x in xs], 34, "wood", smooth=30)
    for x in (-0.338, -0.576):
        m = m + tube([(x + 0.008, -0.004, 0), (x + 0.006, -0.004, 0), (x - 0.006, -0.004, 0), (x - 0.008, -0.004, 0)], [0.043, 0.0465, 0.0465, 0.043], 36, "brass", smooth=50)
    m = m + tube([(-0.576, 0.004, 0), (-0.700, 0.010, 0)], 0.0165, 20, "steel2") + tube([(-0.700, 0.010, 0), (-0.712, 0.010, 0)], 0.0200, 20, "brass")
    # Ribbons from the last carnival.
    for i, (mat, l) in enumerate((("cloth1", 0.120), ("trim", 0.095), ("red", 0.140))):
        o = v(0.150 + i * 0.012, -0.030, -0.030 - i * 0.004)
        stock = stock + ribbon([o, o + v(0.012 - i * 0.012, -l * 0.35, -0.012), o + v(-0.012 + i * 0.012, -l * 0.7, 0.0), o + v(0.010 - i * 0.014, -l, -0.008)], 0.0095, mat)
    # In pieces, because parts take the place of some of them.
    return whole + [("stock", stock), ("pump", m)]


# The parts that bring another second attack have a file of their own.
import seconds
def ball_and_chain():
    """The ball in front, and the chain up to the iron on the end of the cord."""
    m = seconds.iron_ball(True).moved((0.12, -0.36, -0.08), turn(y=-160) @ turn(x=8, z=8), 0.40)
    line = curve([(0.06, 0.06, 0.14), (-0.10, 0.22, 0.10), (-0.36, 0.20, 0.0), (-0.46, 0.42, -0.02), (-0.24, 0.60, 0.0)], 10)
    far = np.cumsum([0] + [np.linalg.norm(b - a) for a, b in zip(line, line[1:])])
    n = 10
    for i in range(n):
        at = lambda t: np.array([np.interp(t * far[-1], far, [q[k] for q in line]) for k in range(3)])
        p, w = at((i + 0.5) / n), at(min((i + 0.9) / n, 1)) - at((i + 0.1) / n)
        w = w / np.linalg.norm(w)
        side = np.cross(w, v(0, 0, 1))
        flat = v(0, 0, 1) if i % 2 else side
        flat = flat / np.linalg.norm(flat)
        r = np.stack([flat, np.cross(w, flat), w], axis=1)
        m = m + seconds.link((0, 0, 0), 0.042, 0.052, 0.021, False, None, "steel" if i % 2 else "steel2").moved(p, r)
    return m + plait([(0.86, 0.60, 0.0), (0.62, 0.84, 0.02), (0.30, 0.78, 0.0), (-0.12, 0.615, 0.0)], 0.062, 9) + tube([(-0.02, 0.64, 0), (-0.20, 0.595, 0)], 0.105, 14, "steel2")


PARTS += [ball_and_chain]
# And so has the revolver, with everything that goes on it.
import gauntlet
import revolver
PARTS += revolver.CARDS
import shotgun
PARTS += shotgun.CARDS
import whip
PARTS += whip.CARDS

# The five gauntlet parts on their cards.
import fists


def clap():
    return fists.clap(True).moved((0.0, 0.0, 0.0), turn(x=-20, y=18, z=-12), 4.8)


def one_two():
    return fists.one_two(True).moved((0.0, 0.0, 0.0), turn(x=-18, y=20, z=-10), 4.8)


def too_many_hands():
    a = fists.too_many_hands_0(True).moved((-0.13, 0.0, 0.0))
    b = fists.too_many_hands_1(True).moved((0.13, 0.0, 0.0))
    return (a + b).moved((0.0, 0.0, 0.0), turn(x=-48, y=12), 3.4)


def handstand():
    return fists.handstand(True).moved((0.0, 0.0, 0.0), turn(x=-30, y=24, z=16), 4.4)


def piston():
    m = fists.piston(True) + fists.piston_rod(True)
    return m.moved((0.0, -0.03, 0.0), turn(x=-16, y=32, z=-10), 4.2)


PARTS += [clap, one_two, too_many_hands, handstand, piston]

# What fine.py makes besides the masks.
FINE = {f.__name__: f for f in PARTS + [hook, drink, tooth, sack, pan] + ITEMS + [laid_whip, laid_shotgun, revolver.laid_revolver, gauntlet.laid_gauntlets]}
