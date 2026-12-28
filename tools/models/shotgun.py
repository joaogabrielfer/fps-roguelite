"""Parts of the shotgun that take the place of a whole piece of it: a stock, the lock, or the wood that slides. The gun
points to -z, y is up. Everything is written where it is on the gun and moved to its place at the end. `fine` is for the
table, where you see its right side; the other one is for your hand, where you see it from behind, above and the left.
"""
import math
import random

import numpy as np
from revolver import card, n, pin, turned
from seconds import knob
from shapes import *

TAU = math.tau
STOCK, LOCK, UNDER = v(0, 0, 0.090), v(0, 0, 0.020), v(0, 0.002, -0.455)


def spread(values, count):
    """As many values as there are points, evenly between these."""
    return list(np.interp(np.linspace(0, 1, count), np.linspace(0, 1, len(values)), values))


def beam(line, wide, high, k, mat, square=0.0, smooth=50):
    """Something swept along a line that runs mostly along the gun: `wide` to both sides, `high` across the line. With
    `square` its corners are filled."""
    line = [v(*q) for q in line]
    c = len(line)
    wide, high = (spread(q if isinstance(q, (list, tuple)) else [q, q], c) for q in (wide, high))
    rings, s = [], v(1, 0, 0)
    for i, q in enumerate(line):
        d = line[min(i + 1, c - 1)] - line[max(i - 1, 0)]
        d = d / np.linalg.norm(d)
        s = s - d * (s @ d)
        s = s / np.linalg.norm(s)
        u = np.cross(s, d)
        ring = []
        for a in (np.arange(k) + 0.5) / k * TAU:
            x, y = math.cos(a), math.sin(a)
            f = 1 + square * (1 / max(abs(x), abs(y)) - 1)
            ring.append(q + s * x * f * wide[i] + u * y * f * high[i])
        rings.append(ring)
    m = sheet(lambda a, b: rings[int(round(b * (c - 1)))][int(round(a * k)) % k], k, c - 1, mat, wrap=True, smooth=smooth)
    for ring, way in ((rings[0], line[0] - line[1]), (rings[-1], line[-1] - line[-2])):
        t = [(0, j, j + 1) for j in range(1, k - 1)]
        if np.cross(ring[1] - ring[0], ring[2] - ring[0]) @ way < 0:
            t = [(a, d, b) for a, b, d in t]
        m = m + Mesh(ring, t, mat(0.5, 0.5) if callable(mat) else mat, 20)
    # The sides face out.
    a, b, d = (m.pos[m.tri[:, i]] for i in range(3))
    f = slice(0, 2 * k * (c - 1))
    mid = np.repeat(np.array([(line[i] + line[i + 1]) / 2 for i in range(c - 1)]), 2 * k, axis=0)
    if (np.cross(b - a, d - a)[f] * ((a + b + d)[f] / 3 - mid)).sum() < 0:
        m.tri[f] = m.tri[f][:, ::-1]
    return m


def neck(fine, z=0.088, y=0.017):
    """The brass that every stock is screwed into the body with."""
    return turned([(z - 0.008, 0.036), (z - 0.004, 0.0455), (z + 0.010, 0.0455), (z + 0.016, 0.040)], n(fine, 10, 36), "brass", (0, y, 0), 40)


# ---------- stocks. From where they leave the body ----------

def coat_hook(fine):
    """One iron hook, as large as a stock. Behind your hand it goes down, around and up again, its point ahead."""
    r = random.Random(2)
    # On the table it stands. In your hand it comes up next to the gun with its bow to you, or you'd never see it.
    way = [(0, 0.018, 0.084), (0, 0.004, 0.130), (0, -0.020, 0.190), (0, -0.058, 0.260), (0, -0.108, 0.335), (0, -0.132, 0.415), (0, -0.104, 0.500), (0, -0.022, 0.545), (0, 0.066, 0.524), (0, 0.112, 0.450), (0, 0.096, 0.366), (0, 0.050, 0.322)] if fine else [
        (0, 0.018, 0.084), (0, 0.004, 0.130), (0, -0.016, 0.180), (-0.012, -0.040, 0.235), (-0.046, -0.044, 0.285), (-0.066, 0.004, 0.305), (-0.080, 0.054, 0.308), (-0.114, 0.090, 0.306), (-0.162, 0.092, 0.302), (-0.194, 0.062, 0.296), (-0.188, 0.026, 0.290), (-0.158, 0.026, 0.286)]
    line = curve(way, n(fine, 2, 9))
    wide = [0.0150, 0.0150, 0.0150, 0.0160, 0.0210, 0.0250, 0.0250, 0.0235, 0.0210, 0.0175, 0.0120, 0.0022]
    high = [0.0400, 0.0370, 0.0370, 0.0380, 0.0360, 0.0350, 0.0335, 0.0300, 0.0260, 0.0210, 0.0140, 0.0024]
    if not fine:
        wide, high = [q * f for q, f in zip(wide, [1.0] * 4 + [0.85] * 7 + [1.0])], [q * f for q, f in zip(high, [1.0] * 4 + [0.72] * 7 + [1.0])]
    # Hammered by hand, so it's never the same twice.
    c = len(line)
    rough = lambda q: [x * (1 + r.uniform(-0.045, 0.045) * (i > 3)) for i, x in enumerate(spread(q, n(fine, c, 34)))]
    m = beam(line, rough(wide), rough(high), n(fine, 8, 28), lambda u, w: "silver" if w > 0.90 else ("steel2" if fine else "steel"), 0.45, n(fine, 40, 55))
    # Wood let into both sides, where you hold it, with pins through it.
    wood = [q for q in line[:len(line) // 2] if q[2] < n(fine, 0.262, 0.305)][1:]
    w = len(wood)
    edge = [0.0150 * min(1, 0.35 + 3.0 * min(i, w - 1 - i) / w) for i in range(w)]
    for s in (-1, 1):
        m = m + beam([q + v(s * 0.0150, 0, 0) for q in wood], [e * 1.35 for e in edge], [0.0310 * min(1, 0.55 + 2.4 * min(i, w - 1 - i) / w) for i in range(w)], n(fine, 8, 26), "wood", 0.25, 55)
    for z in n(fine, (0.112, 0.180, 0.240), (0.112, 0.200, 0.275)):
        i = min(range(c), key=lambda k: abs(line[k][2] - z) + (k > c // 2))
        m = m + pin(line[i], 0.0085, 0.0345, fine)
    # A band where the wood ends, and rings of brass before it bends up.
    i = min(range(c // 2), key=lambda k: abs(line[k][2] - n(fine, 0.275, 0.312)))
    for j, k in ((i, 1.15), (i + n(fine, 2, 7), 1.12)):
        d = line[j + 1] - line[j]
        d = d / np.linalg.norm(d)
        t = j / (c - 1)
        x, y = (float(np.interp(t, np.linspace(0, 1, 12), q)) * k for q in (wide, high))
        m = m + beam([line[j] - d * 0.009, line[j] - d * 0.006, line[j] + d * 0.006, line[j] + d * 0.009], [x * 0.96, x * 1.08, x * 1.08, x * 0.96], [y * 0.96, y * 1.06, y * 1.06, y * 0.96], n(fine, 8, 28), "brass", 0.45)
    return (m + neck(fine)).moved(-STOCK)


# A boot stands on y = 0 with its toe to -z. On the gun its toe is up and its sole at the back.
BACK = np.array([[-1, 0, 0], [0, 0, -1], [0, -1, 0]], float)


def boot(fine, mat, worn):
    """A boot from the street, 0.17 long, with a sole that comes off at the toe."""
    m = sculpt([
        (ball((0, 0.026, -0.070), (0.0330, 0.0300, 0.0420)), mat, 0),
        (box((0, 0.026, 0.004), (0.0270, 0.0240, 0.0600), 0.018), mat, 0.018),
        (path([(0, 0.040, 0.040), (0, 0.090, 0.042), (0, 0.118, 0.040)], [0.0320, 0.0270, 0.0310]), mat, 0.018),
        (ball((0, 0.139, 0.040), (0.0240, 0.0240, 0.0240)), "ink", 0, "cut"),
    ], n(fine, 0.0075, 0.0026), n(fine, 300, 1900), smooth=60)
    # The sole and its heel.
    out = [(-0.027, 0.020), (0.027, 0.020), (-0.0345, -0.050), (0.0345, -0.050), (-0.030, -0.092), (0.030, -0.092), (-0.014, -0.115), (0.014, -0.115)]
    m = m + hull([v(x, y, z) for x, z in out for y in (-0.008, 0.004)], "leather", 25)
    m = m + hull([v(x * f, y, z) for x in (-0.029, 0.029) for z in (0.014, 0.070) for y, f in ((-0.020, 0.94), (0.004, 1.0))], "ink", 25)
    if worn:
        # Walked through, and mended once.
        m = m + tube([(0.004, -0.0078, -0.062), (0.004, -0.0088, -0.062)], n(fine, 0.0150, 0.0160), n(fine, 7, 26), "bone")
    else:
        m = m + block((0.0, -0.0085, -0.058), (0.036, 0.003, 0.034), "stave2" if not fine else "wood", turn(y=18), 0.001)
    k = n(fine, 5, 12)
    for i in range(k):
        z = -0.085 + 0.070 * i / (k - 1)
        for x in (-0.026, 0.026):
            m = m + knob((x * (1.0 - 0.4 * max(0, i == 0)), -0.0090, z), (0.0030, 0.0022, 0.0030), "steel", False)
    # Laces, and the rim it's worn at.
    for i in range(4):
        y, z = 0.050 + i * 0.019, 0.0035 + (0.012 if i else -0.004)
        m = m + tube([(-0.016, y, z + 0.004), (0, y + 0.004 * (-1) ** i, z - 0.004), (0.016, y, z + 0.004)], 0.0032, n(fine, 4, 9), "white", smooth=60)
    q = n(fine, 9, 32)
    return m + tube([(math.cos(a) * 0.0290, 0.120, 0.040 + math.sin(a) * 0.0290) for a in np.arange(q + 1) / q * TAU], 0.0052, n(fine, 4, 9), "leather", caps=False, smooth=60)


def limb(a, b, r, fine, mat):
    """Turned wood between two joints."""
    f = [(0, 0.60), (0.05, 0.92), (0.10, 0.74), (0.15, 1.0), (0.50, 1.12), (0.82, 0.74), (0.88, 0.94), (0.95, 0.70), (1.0, 0.60)]
    if fine:
        q = np.linspace(0, 1, 40)
        f = list(zip(q, np.interp(q, *zip(*f))))
    a, b = v(*a), v(*b)
    # Painted rings, like on every puppet.
    return tube([a + (b - a) * t for t, _ in f], [r * x for _, x in f], n(fine, 7, 24), lambda u, w: "red" if 0.10 < w < 0.17 or 0.82 < w < 0.90 else mat, smooth=50)


def both_feet(fine):
    """The two legs of a puppet, crossed, their boots with the soles to the back."""
    m = neck(fine)
    # Its hips are what you hold.
    m = m + turned([(0.092, 0.036), (0.104, 0.0405), (0.120, 0.0370), (0.150, 0.0350), (0.176, 0.0385), (0.186, 0.0400), (0.196, 0.0340), (0.200, 0.0)] if not fine else
                   [(z, np.interp(z, [0.092, 0.104, 0.120, 0.150, 0.176, 0.186, 0.196, 0.202], [0.036, 0.0405, 0.0370, 0.0350, 0.0385, 0.0400, 0.0340, 0.002])) for z in np.linspace(0.092, 0.202, 30)], n(fine, 10, 34), "wood", (0, 0, 0), 55).moved((0, 0.022, 0.0), None).moved(v(0, 0.022, 0.090) - turn(x=9) @ v(0, 0.022, 0.090), turn(x=9))
    m = m + pin((0, 0.004, 0.186), 0.0100, 0.0480, fine)
    # In your hand the high one comes further to the left.
    size = n(fine, 0.80, 1.0)
    legs = [((-0.032, 0.004, 0.186), (-0.036, 0.052, 0.276), (0.030, -0.086, 0.350), "leather2", True, 0.030),
            ((0.032, 0.000, 0.186), (0.038, -0.072, 0.262), (-0.038, 0.036, 0.362), "red", False, -0.022)] if fine else [
            ((-0.032, 0.004, 0.186), (-0.060, 0.044, 0.214), (-0.046, 0.004, 0.268), "leather2", True, -0.030),
            ((0.032, 0.000, 0.186), (-0.040, -0.050, 0.226), (-0.142, 0.012, 0.276), "red", False, 0.045)]
    for hip, knee, foot, mat, worn, lean in legs:
        hip, knee, foot = v(*hip), v(*knee), v(*foot)
        m = m + limb(hip, knee, 0.0215, fine, "wood") + limb(knee, foot, 0.0195, fine, "wood")
        for q, r in ((hip, 0.0215), (knee, 0.0220)):
            m = m + knob(q, r, "stave2" if not fine else "wood", fine)
        m = m + pin(knee, 0.0075, 0.0250, fine)
        # The foot of the leg ends in the opening of the boot.
        rot = turn(z=math.degrees(lean) * 6, x=(-8 if worn else 6)) @ BACK
        m = m + boot(fine, mat, worn).moved(foot - rot @ v(0, 0.112, 0.040) * size, rot, size)
    return m.moved(-STOCK)


# ---------- the lock. From the middle of the body ----------

def hair_trigger(fine):
    """The head of a doll in the place of the birds. It looks ahead, and its hair stands up and blows back."""
    c = v(0, 0.122, 0.036)
    face = "bone"
    m = sculpt([
        (ball(c, (0.0430, 0.0490, 0.0460)), face, 0), (ball(c + v(0, -0.026, -0.010), (0.0320, 0.0270, 0.0350)), face, 0.012),
        (ball(c + v(0, -0.006, -0.048), (0.0070, 0.0085, 0.0110)), face, 0.006),
        (stick((0, 0.066, 0.044), (0, 0.090, 0.040), 0.0230, 0.0190), face, 0.006),
        (ball(c + v(0.042, -0.006, 0.002), (0.0070, 0.0120, 0.0090)), face, 0.003), (ball(c + v(-0.042, -0.006, 0.002), (0.0070, 0.0120, 0.0090)), face, 0.003),
    ], n(fine, 0.0060, 0.0022), n(fine, 260, 3000), smooth=60)
    m = m + turned([(-0.004, 0.030), (0.000, 0.034), (0.008, 0.034), (0.012, 0.026)], n(fine, 10, 34), "brass", smooth=40).moved((0, 0.070, 0.044), turn(x=-90))
    m = m + block((0, 0.0760, 0.036), (0.066, 0.0100, 0.112), "steel2", None, 0.004)
    for s in (-1, 1):
        # Eyes that are open far too wide, a cheek, and half a mouth.
        m = m + knob(c + v(s * 0.0190, 0.006, -0.0375), (0.0098, 0.0098, 0.0070), "white", fine) + knob(c + v(s * 0.0195, 0.006, -0.0425), (0.0050, 0.0055, 0.0036), "ink", fine)
        m = m + knob(c + v(s * 0.0290, -0.0165, -0.0325), (0.0085, 0.0080, 0.0045), "red", fine)
        m = m + tube(curve([c + v(s * 0.0080, 0.0220, -0.0415), c + v(s * 0.0200, 0.0260, -0.0375), c + v(s * 0.0310, 0.0200, -0.0310)], n(fine, 1, 6)), 0.0022, n(fine, 4, 8), "ink", smooth=60)
    m = m + knob(c + v(0, -0.0290, -0.0400), (0.0095, 0.0040, 0.0050), "red", fine)
    # The hair on its head: a cap of thick tufts, all combed up and back.
    rnd = random.Random(8)
    top = c + v(0, 0.046, 0.012)
    k = n(fine, 13, 34)
    for ring, low, many in ((0, -0.034, k), (1, -0.004, k - n(fine, 3, 10))):
        for i in range(many):
            a = (i / (many - 1) - 0.5) * math.radians(300 if ring == 0 else 330)
            d = v(math.sin(a), 0, math.cos(a))
            h = low + (0.040 if abs(a) > 1.9 else 0.0) + rnd.uniform(-0.004, 0.004)
            q = 1.0 - ring * 0.10
            o = c + d * v(0.0445, 0, 0.0480) * q * math.sqrt(max(0.05, 1 - (h / 0.054) ** 2)) + v(0, h, 0)
            b = c + d * v(0.0430, 0, 0.0450) * 0.86 + v(0, 0.030, 0.004)
            e = top + d * 0.010 + v(0, 0.006, 0)
            line = curve([o, (o + b) / 2 + d * 0.0040, b, e], n(fine, 1, 12))
            m = m + tube(line, spread([n(fine, 0.0060, 0.0036), n(fine, 0.0110, 0.0063), n(fine, 0.0105, 0.0060), n(fine, 0.0080, 0.0048)], len(line)), n(fine, 4, 12), "steel2" if i % 5 == 2 else "hair", smooth=65)
    m = m + knob(c + v(0, 0.0125, 0.0100), (0.0440, 0.0420, 0.0420), "hair", False)
    # Three thick strands. In your hand they fan out further.
    f = n(fine, 1.0, 1.5)
    ways = [
        ([(0, 0, 0), (0.004, 0.050, 0.010), (0.010 * f, 0.082, 0.062), (0.006 * f, 0.070, 0.135), (0.016 * f, 0.096, 0.205)], 0.0215),
        ([(0.006, -0.002, 0.002), (0.026 * f, 0.036, 0.016), (0.050 * f, 0.044, 0.074), (0.054 * f, 0.018, 0.142), (0.070 * f, 0.030, 0.200)], 0.0185),
        ([(-0.006, -0.004, -0.004), (-0.022 * f, 0.060, -0.006), (-0.040 * f, 0.110, 0.030), (-0.044 * f, 0.124, 0.098), (-0.060 * f, 0.158, 0.150)], 0.0190),
    ]
    for j, (way, thick) in enumerate(ways):
        line = curve([top + v(*q) * n(fine, 0.84, 1.0) for q in way], n(fine, 2, 12))
        k = len(line)
        t = np.linspace(0, 1, k)
        body = thick * (0.72 + 0.50 * np.sin(np.minimum(t * 1.35, 1) * math.pi * 0.62)) * (1 - 0.90 * np.maximum(0, (t - 0.45) / 0.55) ** 1.4)
        ply = n(fine, 3, 7)
        for i in range(ply):
            a0 = i / ply * TAU + j
            pts = []
            for q in range(k):
                d = line[min(q + 1, k - 1)] - line[max(q - 1, 0)]
                d = d / np.linalg.norm(d)
                x = np.cross(d, v(1, 0, 0.02))
                x = x / np.linalg.norm(x)
                y = np.cross(d, x)
                a = a0 + t[q] * 2.6
                pts.append(line[q] + (x * math.cos(a) + y * math.sin(a)) * body[q] * 0.56)
            m = m + tube(pts, [max(b * n(fine, 0.66, 0.44), 0.0009) for b in body], n(fine, 5, 12), "steel2" if i == 1 else "hair", smooth=65)
    # What was meant to hold it together.
    d = v(0, 1, 0.10) / np.linalg.norm(v(0, 1, 0.10))
    q = n(fine, 10, 34)
    m = m + tube([top + v(math.cos(a) * 0.0235, 0.007 + 0.003 * math.sin(a * 2), math.sin(a) * 0.0235) for a in np.arange(q + 1) / q * TAU], 0.0068, n(fine, 5, 10), "red", caps=False, smooth=60)
    o = top + v(0, 0.006, 0.026)
    for s in (-1, 1):
        m = m + hull([o, o + v(s * 0.034, 0.018, 0.004), o + v(s * 0.040, -0.012, 0.006), o + v(s * 0.024, 0.003, 0.012)], "red", 40)
        m = m + hull([o, o + v(s * 0.010, -0.052, 0.016), o + v(s * 0.024, -0.046, 0.014), o + v(s * 0.010, -0.018, 0.010)], "red", 40)
    return (m + knob(o + v(0, 0, 0.004), 0.0085, "red", fine)).moved(-LOCK)


def gear(c, r, teeth, thick, fine, mat, hub="steel2", spokes=5, s=1):
    """A wheel out of a clock, facing x."""
    c = v(*c)
    at = lambda a, q, x: c + v(x, math.sin(a) * q, math.cos(a) * q)
    prof = []
    for i in range(teeth):
        for f, q in ((0.0, 0.86), (0.22, 0.86), (0.34, 1.0), (0.62, 1.0), (0.76, 0.86)) if fine else ((0.0, 0.84), (0.30, 1.0), (0.62, 1.0), (0.90, 0.84)):
            prof.append(((i + f) / teeth * TAU, q * r))
    k = len(prof)
    inner = 0.66 * r
    # Outside, the front, the inside and the back.
    ring = lambda u, w: (lambda p, j: at(p[0], [p[1], p[1], inner, inner, p[1]][j], [-thick, thick, thick, -thick, -thick][j]))(prof[int(round(u * k)) % k], int(round(w * 4)))
    m = sheet(ring, k, 4, mat, wrap=True, smooth=25)
    a, b, d = (m.pos[m.tri[:, i]] for i in range(3))
    if (np.cross(b - a, d - a)[:2 * k] * ((a + b + d)[:2 * k] / 3 - c) * v(0, 1, 1)).sum() < 0:
        m.tri = m.tri[:, ::-1]
    for i in range(spokes):
        a = i / spokes * TAU + 0.3
        m = m + block(at(a, r * 0.42, 0), (thick * 1.3, r * 0.10, r * 0.62), mat, turn(x=-math.degrees(a)), 0.001)
    return m + tube([c - v(thick * 1.5, 0, 0), c + v(thick * 1.5, 0, 0)], r * 0.22, n(fine, 8, 26), mat) + tube([c - v(thick * 3, 0, 0), c + v(thick * 3, 0, 0)], r * 0.10, n(fine, 6, 16), hub)


def coil(a, b, r, thick, turns, fine, mat, per=8):
    """A spring from a to b."""
    a, b = v(*a), v(*b)
    d = (b - a) / np.linalg.norm(b - a)
    x = np.cross(d, v(1, 0.05, 0))
    x = x / np.linalg.norm(x)
    y = np.cross(d, x)
    k = n(fine, per, 26) * turns
    return tube([a + (b - a) * i / k + (x * math.cos(t) + y * math.sin(t)) * r for i, t in enumerate(np.arange(k + 1) / k * turns * TAU)], thick, n(fine, 4, 11), mat, smooth=60)


# Where the giant screw goes in, and which way it stands: in your hand to the left, on the table to the back.
def screw_seat(fine):
    return v(0, 0.076, -0.004) if fine else v(-0.012, 0.072, -0.004)


def loose_screw(fine, sides=(-1, 1)):
    """The plates and the birds are gone, and everything inside is in the open. The screw is a piece of its own."""
    m = Mesh()
    for s in sides:
        # Dark behind the wheels, in a frame where the plate was.
        m = m + block((s * 0.0505, 0.006, 0.020), (0.0060, 0.066, 0.124), "ink", None, 0.002)
        for y in (-0.030, 0.042):
            m = m + block((s * 0.0540, y, 0.020), (0.0085, 0.0070, 0.134), "steel", None, 0.002)
        for z in (-0.044, 0.084):
            m = m + block((s * 0.0540, 0.006, z), (0.0085, 0.072, 0.0070), "steel", None, 0.002)
        # Empty holes in its corners.
        for y in (-0.030, 0.042):
            for z in (-0.044, 0.084):
                m = m + tube([(s * 0.0535, y, z), (s * 0.0610, y, z)], 0.0072, n(fine, 7, 22), "steel2") + tube([(s * 0.0606, y, z), (s * 0.0613, y, z)], 0.0036, n(fine, 6, 16), "ink")
        # A large wheel that stands out above the body, one that drives it, and the smallest one.
        m = m + gear((s * 0.0640, 0.046, 0.050), 0.0480, n(fine, 11, 16), 0.0036, fine, "brass", s=s)
        m = m + gear((s * 0.0620, 0.002, 0.004), 0.0270, n(fine, 8, 12), 0.0034, fine, "steel", "brass", 4, s)
        m = m + gear((s * 0.0640, -0.014, -0.034), 0.0190, n(fine, 7, 10), 0.0030, fine, "brass", spokes=3, s=s)
        # The large spring, bent double, that has come off its hook below.
        m = m + beam(curve([(s * 0.0600, 0.026, -0.030), (s * 0.0610, 0.012, -0.052), (s * 0.0620, -0.012, -0.050), (s * 0.0630, -0.030, 0.000), (s * 0.0640, -0.050, 0.060), (s * 0.0640, -0.046, 0.096)], n(fine, 1, 8)), 0.0060, n(fine, 0.0034, 0.0030), n(fine, 4, 12), "steel2", 0.6)
    # A spring that jumped out at the back, and the pin it was on.
    m = m + coil((0, 0.060, 0.082), (0.006, 0.150, 0.140), 0.0165, n(fine, 0.0042, 0.0036), n(fine, 4, 6), fine, "steel")
    e = v(0.006, 0.150, 0.140)
    m = m + tube(curve([e + v(0, 0.004, 0.016), e + v(0.002, 0.030, 0.014), e + v(0.012, 0.044, -0.006)], n(fine, 2, 8)), n(fine, 0.0040, 0.0034), n(fine, 4, 10), "steel")
    m = m + tube([(0, 0.050, 0.076), (0, 0.082, 0.096)], [0.0120, 0.0090], n(fine, 7, 22), "brass")
    # The hole the giant screw comes out of, torn up at its rim.
    o = screw_seat(fine)
    way = seat_turn(fine)
    m = m + lathe([(-0.034, 0.030), (-0.030, 0.039), (-0.004, 0.039), (0.004, 0.034), (0.004, 0.024)], n(fine, 11, 38), "steel2", smooth=35).moved(o, way)
    for i in range(n(fine, 6, 9)):
        a = i / n(fine, 6, 9) * TAU + 0.3
        d, t = v(math.cos(a), 0, math.sin(a)), v(-math.sin(a), 0, math.cos(a)) * 0.009
        q = d * 0.031
        m = m + hull([q - t, q + t, q - t * 0.8 + d * 0.006, q + t * 0.8 + d * 0.006, q + d * 0.012 + v(0, 0.014 + 0.004 * (i % 2), 0)], "steel", 25).moved(o, way)
    return m.moved(-LOCK)


def seat_turn(fine):
    return turn(x=-16) if fine else turn(x=-6, z=14)


def giant_screw(fine):
    """From where it goes into the body, along its own y. Turned around y it comes out."""
    top, r = 0.150, 0.0205
    # Short below, because in the game it sinks in up to its head, and must not come out under the lock.
    m = lathe([(-0.014, 0.0), (-0.008, 0.010), (0.008, r), (top, r)], n(fine, 8, 30), "trimmed" if not fine else "brass", smooth=50)
    # Its thread. One turn takes it 29 mm: view/screw.rs turns it by that.
    low, high = 0.004, top - 0.010
    turns = (high - low) / n(fine, 0.0290, 0.0193)
    k = int(n(fine, 9, 34) * turns)
    line = [v(math.cos(a) * (r + 0.0035), low + (high - low) * i / k, math.sin(a) * (r + 0.0035)) for i, a in enumerate(np.arange(k + 1) / k * turns * TAU)]
    m = m + tube(line, [0.0074 * min(1, (i + 1) / 5, (k + 1 - i) / 4) for i in range(k + 1)], n(fine, 4, 9), "brass", smooth=50)
    # A head as large as a coin for giants, and a slot somebody has slipped out of many times.
    slot = [(box((0, top - 0.024, 0), (0.090, 0.0200, 0.090)), "brass", 0.004, "cut"), (box((0, top + 0.046, 0), (0.090, 0.0150, 0.0085)), "ink", 0.0004, "cut")]
    m = m + sculpt([(ball((0, top + 0.014, 0), (0.0620, 0.0320, 0.0620)), "brass", 0)] + slot +
                   [(box(v(math.cos(a) * 0.055, top + 0.042, math.sin(a) * 0.055), (0.010, 0.010, 0.006), 0.002, turn(y=-math.degrees(a) + 20, z=30)), "brass", 0.003, "cut") for a in (0.5, 2.3, 3.5)], n(fine, 0.0070, 0.0028), n(fine, 420, 2300), smooth=n(fine, 40, 60))
    return m


# ---------- underside. From the middle of the wood that slides ----------

def stomp(fine):
    """The foot of a bathtub: a lion's, of cast iron, with its claws ahead."""
    iron = "steel" if not fine else "steel2"
    m = Mesh()
    # What you hold and slide, cast in one piece with the leg.
    zs = np.linspace(-0.336, -0.574, n(fine, 12, 60))
    m = m + tube([(0, 0.002, z) for z in zs], [0.0430 + 0.0050 * math.sin((z + 0.35) * 14) + 0.0024 * math.sin(z * 300) for z in zs], n(fine, 12, 40), iron, flat=0.94, smooth=50)
    for z in (-0.340, -0.571):
        m = m + turned([(z - 0.008, 0.044), (z - 0.005, 0.0485), (z + 0.005, 0.0485), (z + 0.008, 0.044)], n(fine, 12, 40), "brass", (0, 0.002, 0), 40)
    leg = Mesh()
    toes = [(-0.072, 0.018, -7), (-0.027, 0.0, -2), (0.027, 0.0, 2), (0.072, 0.018, 7)]
    parts = [
        # Shoulder, knee and ankle.
        (ball((0, -0.040, -0.500), (0.0560, 0.0420, 0.0640)), iron, 0),
        (path([(0, -0.050, -0.490), (0, -0.088, -0.488), (0, -0.128, -0.520), (0, -0.150, -0.556)], [0.0520, 0.0460, 0.0360, 0.0420]), iron, 0.022),
        (ball((0, -0.168, -0.590), (0.0880, 0.0370, 0.0560)), iron, 0.020), (ball((0, -0.160, -0.545), (0.0520, 0.0350, 0.0450)), iron, 0.016),
    ]
    for x, back, a in toes:
        to = turn(y=-a)
        o = v(x, -0.168, -0.606 + back)
        parts += [(ball(o + to @ v(0, 0.004, -0.018), (0.0245, 0.0290, 0.0400), to), iron, 0.007), (ball(o + to @ v(0, -0.006, -0.050), (0.0205, 0.0225, 0.0225), to), iron, 0.007)]
    leg = leg + sculpt(parts, n(fine, 0.0105, 0.0042), n(fine, 620, 5200), smooth=n(fine, 45, 60))
    for x, back, a in toes:
        to = turn(y=-a)
        o = v(x, -0.168, -0.606 + back)
        g = lambda *q: o + to @ v(*q)
        # A claw of brass, worn to a shine, out of its fold.
        line = curve([g(0, 0.010, -0.052), g(0, 0.008, -0.080), g(0, -0.010, -0.102), g(0, -0.034, -0.108)] if fine else [g(0, 0.010, -0.050), g(0, 0.016, -0.080), g(0, 0.012, -0.110), g(0, -0.006, -0.134)], n(fine, 2, 9))
        leg = leg + tube(line, spread([0.0125, 0.0135, 0.0095, 0.0010], len(line)), n(fine, 6, 20), "brass", smooth=60)
        leg = leg + turned([(0.008, 0.0125), (0.004, 0.0178), (-0.006, 0.0170), (-0.009, 0.0125)], n(fine, 8, 24), iron, smooth=50).moved(g(0, 0.010, -0.054), to)
    # Curls of fur down the front and the sides of the leg, and a leaf at its root.
    for s in (-1, 1):
        for i, (y, z, x, l) in enumerate(((-0.066, -0.500, 0.050, 0.050), (-0.098, -0.505, 0.043, 0.046), (-0.128, -0.530, 0.036, 0.040))):
            line = curve([(s * x * 0.70, y + 0.030, z + 0.004), (s * (x + 0.002), y + 0.006, z + 0.012), (s * (x + 0.006), y - l * 0.45, z + 0.020), (s * (x + 0.016), y - l * 0.70, z + 0.040)], n(fine, 1, 8))
            leg = leg + tube(line, spread([0.006, 0.0170, 0.0130, 0.0010], len(line)), n(fine, 5, 16), iron, smooth=60)
        line = curve([(s * 0.036, 0.018, -0.470), (s * 0.055, -0.020, -0.478), (s * 0.058, -0.050, -0.488), (s * 0.070, -0.064, -0.476)], n(fine, 2, 8))
        leg = leg + tube(line, spread([0.003, 0.0130, 0.0100, 0.0030], len(line)), n(fine, 5, 14), "brass", smooth=60)
    for i in range(3):
        y, z = -0.064 - i * 0.030, -0.548 - i * 0.012 + 0.006 * (i == 2)
        leg = leg + tube(curve([(0, y + 0.024, z + 0.008), (0, y, z - 0.004), (0, y - 0.020, z - 0.012)], n(fine, 1, 6)), n(fine, [0.004, 0.0115, 0.003], spread([0.004, 0.0115, 0.003], 13)), n(fine, 5, 14), iron, smooth=60)
    # In your hand it stands out to the left, or the barrels would hide it.
    if not fine:
        o = v(0, -0.030, -0.480)
        leg = leg.moved(-o).moved(o, turn(y=8), 1.15)
        low = np.clip((-0.040 - leg.pos[:, 1]) / 0.110, 0, 1)
        leg.pos[:, 0] -= 0.150 * low * low * (3 - 2 * low)
        # And it lifts its toes, so that you see the claws over them.
        leg.pos[:, 1] += 0.020 * low + 0.85 * low * np.maximum(0, -0.585 - leg.pos[:, 2])
    return (m + leg).moved(-UNDER)


def skid_plate(fine):
    """A sledge under the barrels: two runners of bent wood, curled up high in front, with iron below."""
    m = Mesh()
    # The beam in the middle is what you hold.
    zs = np.linspace(-0.336, -0.574, n(fine, 12, 60))
    m = m + tube([(0, 0.002, z) for z in zs], [0.0420 + 0.0050 * math.sin((z + 0.35) * 14) for z in zs], n(fine, 12, 34), "wood", flat=0.94)
    for z in (-0.340, -0.571):
        m = m + turned([(z - 0.008, 0.043), (z - 0.005, 0.0475), (z + 0.005, 0.0475), (z + 0.008, 0.043)], n(fine, 12, 40), "brass", (0, 0.002, 0), 40)
    low = -0.128
    way = [(low + 0.012, -0.235), (low, -0.275), (low, -0.360), (low, -0.460), (low, -0.560), (low + 0.008, -0.605), (low + 0.040, -0.660), (low + 0.092, -0.686), (low + 0.142, -0.668), (low + 0.162, -0.624), (low + 0.140, -0.590), (low + 0.112, -0.602), (low + 0.112, -0.626)]
    for s in (-1, 1):
        x = lambda y, z: s * (0.116 + 0.010 * max(0.0, (-0.56 - z) / 0.13))
        line = curve([(x(y, z), y, z) for y, z in way], n(fine, 2, 9))
        k = len(line)
        t = np.linspace(0, 1, k)
        # Red where it curls, worn off the wood.
        paint = lambda u, w: "red" if w > 0.47 else "wood"
        m = m + beam(line, [0.0125] * 9 + [0.0115, 0.0105, 0.0100, 0.0095], [0.0150, 0.0165, 0.0165, 0.0165, 0.0165, 0.0165, 0.0160, 0.0150, 0.0130, 0.0115, 0.0100, 0.0090, 0.0080], n(fine, 8, 20), paint, 0.75, n(fine, 40, 45))
        # The iron it slides on, up to the bend, with a nail at each end.
        shoe = [q for q in line if q[1] < low + 0.050 and q[2] > -0.674]
        out = []
        for i, q in enumerate(shoe):
            d = shoe[min(i + 1, len(shoe) - 1)] - shoe[max(i - 1, 0)]
            u = np.cross(d / np.linalg.norm(d), v(1, 0, 0))
            out.append(q + (u if u[1] < 0 else -u) * 0.0175)
        m = m + beam(out, 0.0140, 0.0036, n(fine, 4, 12), "steel", 0.8)
        # The middle of the curl.
        m = m + knob(line[-1] + v(0, 0.002, 0.004), (0.0185, 0.0165, 0.0165), "brass", fine)
    # Two bows of bent wood carry the gun, tied down with rope.
    for z in (-0.352, -0.556):
        bow = curve([(-0.116, low + 0.004, z), (-0.108, low + 0.054, z), (-0.066, -0.046, z), (0, -0.040, z), (0.066, -0.046, z), (0.108, low + 0.054, z), (0.116, low + 0.004, z)], n(fine, 2, 9))
        m = m + tube(bow, n(fine, 0.0125, 0.0120), n(fine, 6, 18), "wood", flat=1.0, smooth=60)
        for s in (-1, 1):
            m = m + tube([(s * 0.1165, low + 0.012, z), (s * 0.1165, low + 0.032, z)], 0.0185, n(fine, 7, 24), "brass", smooth=40)
    # Boards from runner to runner, one of them broken off.
    for i, (z, a, b) in enumerate(((-0.262, -0.116, 0.116), (-0.306, -0.116, 0.116), (-0.514, -0.116, 0.116), (-0.606, -0.116, 0.120))):
        y = low + 0.021 + (0.016 if i == 3 else 0.0)
        m = m + block(((a + b) / 2, y, z), (b - a + 0.022, 0.0095, 0.032), "wood" if i % 2 else ("stave2" if not fine else "wood"), turn(y=(-1) ** i * 2.0), 0.0025)
        for s in (-1, 1):
            m = m + knob((s * 0.114, y + 0.0050, z), (0.0050, 0.0030, 0.0050), "steel", fine)
    # A rope to pull it with, from nose to nose.
    e = v(0.122, low + 0.152, -0.646)
    line = curve([e * v(-1, 1, 1), v(-0.105, -0.040, -0.700), v(-0.050, -0.112, -0.708), v(0.050, -0.112, -0.708), v(0.105, -0.040, -0.700), e], n(fine, 2, 9))
    m = m + tube(line, 0.0052, n(fine, 4, 10), "rope", smooth=60)
    for s in (-1, 1):
        o = e * v(s, 1, 1)
        q = n(fine, 7, 22)
        m = m + tube([o + v(math.cos(a) * 0.0150, math.sin(a) * 0.0165, -0.003) for a in np.arange(q + 1) / q * TAU], 0.0050, n(fine, 4, 9), "rope", caps=False, smooth=60)
    return m.moved(-UNDER)


ALL = [coat_hook, both_feet, hair_trigger, loose_screw, giant_screw, stomp, skid_plate]


# ---------- on the cards ----------

def whole_lock(_):
    """The open lock with its screw in it."""
    return loose_screw(True, (1,)) + giant_screw(True).moved(screw_seat(True) - LOCK, seat_turn(True))


CARDS = [
    card(coat_hook, (0, 0.002, 0.225), 3.7, turn(y=76)), card(both_feet, (0, -0.012, 0.215), 4.0, turn(y=70)), card(hair_trigger, (0, 0.150, 0.075), 5.6, turn(y=116)),
    card(whole_lock, (0, 0.085, 0.020), 5.2, turn(y=74), "loose_screw"), card(stomp, (0, -0.085, -0.090), 5.2, turn(y=62)), card(skid_plate, (0, -0.050, 0.010), 3.5, turn(x=-14) @ turn(y=62)),
]
