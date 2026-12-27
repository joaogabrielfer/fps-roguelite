"""The gauntlets. Two iron fists, each with a mask on its cuff that looks up at you: the right one laughs, the left one
weeps, and the candle stands on the back of the left hand. Each function makes one shape: `fine` is for the table and the
cards, the other one is light for your hands. A fist hits to -z, y is the back of the hand, and the wrist is at +z.
Everything is made for the right hand. The left one is its mirror image.
"""
import math

import numpy as np
from seconds import knob
from shapes import *

TAU = math.tau
# Where the four fingers are across the hand, from the little one to the first, and how thick they are.
FINGERS = ((0.0575, 0.0185, 0.012), (0.0205, 0.0205, 0.002), (-0.0185, 0.0210, 0.000), (-0.0570, 0.0200, 0.005))


def n(fine, light, many):
    return many if fine else light


def hand(fine):
    """A closed fist in plates that lie over each other like the scales of a fish."""
    c = n(fine, 0.0050, 0.0030)
    # Leather below the iron.
    m = sculpt([
        (box((0, -0.010, -0.010), (0.0700, 0.0360, 0.0640), 0.022), "leather", 0),
        (stick((0, -0.004, 0.030), (0, -0.004, 0.100), 0.0430, 0.0400), "leather", 0.02),
    ], c, n(fine, 150, 900), smooth=60)
    # Three plates on the back of the hand. Each one lies over the next, towards the fingers.
    for i, (z0, z1, y) in enumerate(((0.052, 0.006, 0.0400), (0.016, -0.034, 0.0445), (-0.024, -0.074, 0.0480))):
        w = 0.0600 + 0.0055 * i
        m = m + sculpt([
            (box((0, y - 0.012, (z0 + z1) / 2), (w + 0.0150, 0.0130, (z0 - z1) / 2), 0.0095, turn(x=5)), "steel", 0),
            (box((0, y - 0.050, (z0 + z1) / 2), (w + 0.0040, 0.0360, 0.060)), "steel", 0.006, "cut"),
        ], c, n(fine, 90, 900), smooth=45)
        m = m + tube([(x, y + 0.0015 - 0.0060 * (abs(x) / w) ** 3, z1 + 0.0035) for x in np.linspace(-w - 0.006, w + 0.006, n(fine, 7, 25))], n(fine, 0.0034, 0.0030), n(fine, 4, 10), "steel2", smooth=70)
    # Fingers: down in front of the knuckles, and back into the palm. Two plates for the first bone, one for the next.
    for x, r, back in FINGERS:
        k = lambda y, z: v(x, y, z + back)
        a, b, d, e = k(0.026, -0.078), k(-0.030, -0.110), k(-0.058, -0.086), k(-0.052, -0.040)
        m = m + sculpt([(stick(a, b, r * 0.93, r * 0.86), "leather", 0), (stick(b, d, r * 0.86, r * 0.80), "leather", 0.004), (stick(d, e, r * 0.80, r * 0.74), "leather", 0.004)], c, n(fine, 70, 500), smooth=60)
        for f0, f1, s in ((0.00, 0.50, 1.09), (0.44, 0.98, 1.03)):
            p, q = a + (b - a) * f0, a + (b - a) * f1
            m = m + sculpt([(stick(p, q, r * (s + 0.03), r * s), "steel", 0)], c, n(fine, 44, 500), smooth=45)
        p, q = b + (d - b) * 0.05, d
        m = m + sculpt([(stick(p, q, r * 1.02, r * 0.95), "steel", 0)], c, n(fine, 40, 400), smooth=45)
    # The thumb lies across the first two fingers.
    t = [v(-0.074, -0.004, -0.010), v(-0.086, -0.036, -0.066), v(-0.052, -0.062, -0.116), v(-0.012, -0.066, -0.124)]
    m = m + sculpt([(path(t, [0.0220, 0.0215, 0.0195, 0.0165]), "leather", 0)], c, n(fine, 90, 700), smooth=60)
    for i in range(3):
        a, b = t[i] + (t[i + 1] - t[i]) * 0.10, t[i] + (t[i + 1] - t[i]) * 0.92
        r = (0.0235, 0.0225, 0.0195)[i]
        m = m + sculpt([(stick(a, b, r * 1.10, r * 1.03), "steel", 0)], c, n(fine, 44, 500), smooth=45)
    return m


def knuckles(fine):
    """What they feel first: four brass suns on a bar, blunt from use."""
    m = tube([(x, 0.0385 - 0.0035 * abs(x / 0.06) ** 2, -0.0870 + 0.010 * (x / 0.06) ** 2 * (1 if x > 0 else 0.5)) for x in np.linspace(0.076, -0.076, n(fine, 7, 25))], 0.0125, n(fine, 6, 20), "brass", flat=1.15, smooth=60)
    for x, r, back in FINGERS:
        c = v(x, 0.031, -0.098 + back)
        rot = turn(x=-22)
        cone = lathe([(0.004, 0.0205), (-0.006, 0.0200), (-0.020, 0.0125), (-0.027, 0.0072), (-0.0285, 0.0)], n(fine, 8, 32), ["brass", "brass", "gold", "gold"], "z", 38)
        m = m + cone.moved(tuple(c), rot)
        if fine:
            for i in range(10):
                a = i / 10 * TAU
                m = m + knob(tuple(c + rot @ v(math.cos(a) * 0.0205, math.sin(a) * 0.0205, -0.003)), 0.0028, "gold", True)
    return m


def around(a, z):
    """A point on the cuff. 0 is the top. It opens towards your elbow, and it's wider than it's high."""
    t = min(max((z - 0.052) / 0.170, 0.0), 1.0)
    r = 0.0500 + 0.0060 * math.sin(t * math.pi) + 0.0370 * t ** 1.7
    return v(math.sin(a) * r * 1.12, math.cos(a) * r * 0.98 - 0.004, z)


def cuff(fine, weeps, hung=True):
    """A cuff that opens like a bell, with a mask on top and what is left of its ribbons."""
    k = n(fine, 18, 72)
    rows = n(fine, 6, 22)
    z = lambda w: 0.050 + 0.172 * w
    m = outward(sheet(lambda u, w: tuple(around(u * TAU, z(w))), k, rows, "steel", wrap=True, smooth=50), "z")
    # Its inside, that you look into.
    inner = sheet(lambda u, w: tuple(around(u * TAU, z(w)) * v(0.93, 0.93, 1)), k, rows, "ink", wrap=True, smooth=50)
    a = outward(Mesh(inner.pos, inner.tri, inner.mat), "z")
    m = m + Mesh(a.pos, a.tri[:, ::-1], a.mat, 50)
    ring = lambda at, out, r, mat: tube([around(q, at) * v(out, out, 1) for q in np.arange(k + 1) / k * TAU], r, n(fine, 5, 12), mat, caps=False, smooth=70)
    m = m + ring(0.222, 1.0, 0.0072, "brass") + ring(0.054, 1.03, 0.0066, "brass") + ring(0.074, 1.02, 0.0036, "steel2")
    for i in range(n(fine, 9, 18)):
        q = math.radians(62) + i / (n(fine, 9, 18) - 1) * math.radians(236)
        m = m + knob(tuple(around(q, 0.204) * v(1.01, 1.01, 1)), n(fine, 0.0062, 0.0052), "brass", fine)
    # The buckle side: two straps below.
    for at in (0.100, 0.150):
        m = m + tube([around(q, at) * v(1.03, 1.03, 1) for q in np.linspace(math.radians(70), math.radians(290), n(fine, 9, 40))], 0.0075, n(fine, 4, 10), "leather2", flat=0.45, caps=False, smooth=60)
    return m + face(fine, weeps) + (ribbons(fine, weeps) if hung else Mesh())


def face(fine, weeps):
    """A small mask that lies on the cuff and looks up at you, its chin towards your elbow."""
    skin, mark = ("bone", "cloth1") if weeps else ("bone", "red")
    c = v(0, 0.0770, 0.138)
    # In the mask: x to the side, y up to its forehead, which is towards the knuckles, and z out of the cuff.
    to = np.array([[1, 0, 0], [0, 0.14, -0.990], [0, 0.990, 0.14]], float) * 1.10  # and a little larger than drawn
    back = np.linalg.inv(to)
    q = lambda x, y, z: c + v(x, y, z) @ to
    parts = [
        (ball((0, 0.004, -0.018), (0.0610, 0.0700, 0.0360)), skin, 0),
        (ball((0, 0.012, -0.040), (0.0500, 0.0520, 0.0400)), skin, 0.02),
        (ball((0, -0.050, -0.010), (0.0330, 0.0260, 0.0250)), skin, 0.018),
        (stick((0, 0.022, 0.014), (0, -0.012, 0.029), 0.0085, 0.0120), skin, 0.010),
    ]
    for d in (-1, 1):
        brow = [(d * 0.012, 0.030, 0.014), (d * 0.030, 0.037, 0.011), (d * 0.050, 0.026, 0.002)] if not weeps else [(d * 0.010, 0.043, 0.014), (d * 0.030, 0.034, 0.012), (d * 0.050, 0.018, 0.003)]
        parts += [(path(curve(brow, 5), 0.0066), skin, 0.008), (ball((d * 0.034, -0.014, 0.004), (0.0170, 0.0150, 0.0130)), skin, 0.012)]
    for d in (-1, 1):
        if weeps:
            eye = curve([(d * 0.014, 0.020, 0.018), (d * 0.028, 0.012, 0.016), (d * 0.043, 0.006, 0.008)], 5)
        else:
            eye = curve([(d * 0.013, 0.010, 0.018), (d * 0.028, 0.021, 0.016), (d * 0.043, 0.010, 0.008)], 5)
        parts.append((path(eye, [0.0048] + [0.0076] * (len(eye) - 2) + [0.0040]), "ink", 0.002, "cut"))
    if weeps:
        mouth = curve([(-0.024, -0.050, 0.012), (-0.013, -0.036, 0.020), (0, -0.032, 0.022), (0.013, -0.036, 0.020), (0.024, -0.050, 0.012)], 5)
        thick = 0.0066
    else:
        mouth = curve([(-0.036, -0.022, 0.008), (-0.022, -0.041, 0.016), (0, -0.049, 0.018), (0.022, -0.041, 0.016), (0.036, -0.022, 0.008)], 5)
        thick = 0.0090
    parts.append((path(mouth, [thick * 0.5] + [thick] * (len(mouth) - 2) + [thick * 0.5]), "ink", 0.002, "cut"))

    def paint(p, nrm, mat):
        s = (p - c) @ back
        on = mat == skin
        for d in (-1, 1):
            if weeps:
                # Tears down to the chin.
                run = on & (np.abs(s[:, 0] - d * (0.030 + 0.004 * np.sin(s[:, 1] * 120))) < 0.0046) & (s[:, 1] < 0.006) & (s[:, 1] > -0.040)
                mat[run] = mark
            else:
                mat[on & (np.hypot(s[:, 0] - d * 0.038, s[:, 1] + 0.012) < 0.0125)] = mark
        mat[on & (s[:, 1] > 0.052)] = mark
        mat[on & (np.abs(s[:, 0]) < 0.0052) & (s[:, 1] > 0.030)] = mark
    placed = []
    for part in parts:
        f = part[0]
        placed.append((lambda p, f=f: f((p - c) @ back) * 1.10, *part[1:]))
    m = sculpt(placed, n(fine, 0.0030, 0.0022), n(fine, 1300, 5000), paint, smooth=55)
    if not weeps:
        for x in np.linspace(-0.020, 0.020, 5):
            m = m + knob(tuple(q(x, -0.036 - 0.006 * (1 - (x / 0.02) ** 2), 0.017 - 0.004 * (x / 0.02) ** 2)), (0.0040, 0.0040, 0.0050), "teeth", fine)
    # Held by two brass claws.
    for d in (-1, 1):
        m = m + tube(curve([tuple(q(d * 0.066, 0.006, -0.026)), tuple(q(d * 0.066, 0.004, -0.004)), tuple(q(d * 0.054, 0.002, 0.004))], n(fine, 2, 6)), n(fine, 0.0052, 0.0048), n(fine, 5, 14), "brass", smooth=70)
    return m


def ribbons(fine, weeps):
    """They hang from both sides of the cuff, torn at the end."""
    m = Mesh()
    r = np.random.default_rng(5 if weeps else 2)
    for i, (a, mat) in enumerate(((78, "red"), (98, "satin"), (118, "ribbon"), (242, "ribbon"), (262, "red"), (282, "satin"))):
        o = around(math.radians(a), 0.218) * v(1.02, 1.02, 1)
        d = 1 if a < 180 else -1
        l = 0.085 + 0.050 * r.random()
        p = curve([o, o + v(d * 0.012, -0.022, 0.010), o + v(d * (0.012 + 0.02 * r.random()), -l * 0.62, 0.020 * r.random()), o + v(d * 0.018 * r.random(), -l, 0.012 * i % 0.03)], n(fine, 2, 6))
        side = v(0, 0.15, 1.0) * 0.0095
        for j, (x, y) in enumerate(zip(p, p[1:])):
            last = j == len(p) - 2
            pts = [x - side, x + side, y + side * (0.2 if last else 1.0), y - side]
            m = m + Mesh(pts + [q + v(d * 0.0016, 0, 0) for q in pts], [(0, 1, 2), (0, 2, 3), (4, 6, 5), (4, 7, 6), (0, 4, 5), (0, 5, 1), (3, 2, 6), (3, 6, 7), (1, 5, 6), (1, 6, 2), (0, 3, 7), (0, 7, 4)], mat, 35)
    return m


def gauntlet(left=False, fine=False):
    pieces = [("hand", hand(fine)), ("knuckles", knuckles(fine)), ("cuff", cuff(fine, left))]
    return [(k, m.mirrored()) if left else (k, m) for k, m in pieces]


SIDE = np.array([[0, 0, 1], [0, 1, 0], [-1, 0, 0]], float)


def laid_gauntlets():
    """Both on a table, one above the other, the backs of the hands towards you and the fists at -x."""
    out, both = [], [("hand", hand(True)), ("knuckles", knuckles(True))]
    for name, left, at, rot in (("right", False, (0.02, 0.118, 0), turn(x=-62) @ turn(z=-5)), ("left", True, (-0.02, -0.118, 0), turn(x=-62) @ turn(z=5))):
        for k, m in both + [("cuff", cuff(True, left, False))]:
            out.append((f"{name}_{k}", (m.mirrored() if left else m).moved(rot=rot @ SIDE).moved(at)))
    return out
