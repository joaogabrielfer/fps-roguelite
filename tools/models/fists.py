"""The parts of the gauntlets. Each function makes one shape for the right fist, as in gauntlet.py: it hits to -z, y is the
back of the hand, and the wrist is at +z. The left one is its mirror image and has a file of its own, on_NAME_left.
`fine` is for the table, where both gauntlets lie and both get the part. In data/mounts.toml everything sits at its place.
"""
import math

import numpy as np
from gauntlet import FINGERS, SIDE, n
from revolver import pin
from seconds import knob
from shapes import *

TAU = math.tau
FISTS, ARMS = v(0.0, 0.030, -0.095), v(0.0, 0.0, 0.140)


def turned(rings, k, mat, smooth=45):
    return lathe(rings, k, mat, "z", smooth)


def round_(r, z, thick, k, mat, sides=6):
    return tube([v(math.cos(a) * r, math.sin(a) * r, z) for a in np.arange(k + 1) / k * TAU], thick, sides, mat, caps=False, smooth=60)


def strap(points, wide, fine, mat="leather2", thick=0.0032):
    """A flat band along points that all have the same z."""
    p = curve(points, n(fine, 2, 8))
    m = Mesh()
    pos, tri = [], []
    for i, q in enumerate(p):
        d = p[min(i + 1, len(p) - 1)] - p[max(i - 1, 0)]
        out = np.cross(d, v(0, 0, 1.0))
        out = out / max(np.linalg.norm(out), 1e-9) * thick
        w = v(0, 0, wide / 2)
        pos += [q + out - w, q + out + w, q - out + w, q - out - w]
    for i in range(len(p) - 1):
        for j in range(4):
            a, b = i * 4 + j, i * 4 + (j + 1) % 4
            tri += [(a, b, b + 4), (a, b + 4, a + 4)]
    tri += [(0, 2, 1), (0, 3, 2), (len(pos) - 4, len(pos) - 3, len(pos) - 2), (len(pos) - 4, len(pos) - 2, len(pos) - 1)]
    m = Mesh(pos, tri, mat, 50)
    a, b, c = (m.pos[m.tri[:, i]] for i in range(3))
    if (np.cross(b - a, c - a) * ((a + b + c) / 3 - v(0, -0.01, a[0][2]))).sum() < 0:
        m.tri = m.tri[:, ::-1]
    return m


def held(fine, z=-0.040, wide=0.030):
    """The leather that ties something to the front of a fist: over the back of the hand and below the fingers."""
    m = strap([(-0.092, -0.030, z), (-0.088, 0.034, z), (-0.055, 0.0545, z), (0.0, 0.0575, z), (0.055, 0.0545, z), (0.088, 0.034, z), (0.092, -0.030, z)], wide, fine)
    m = m + block((0.030, 0.0610, z), (0.034, 0.006, wide * 1.35), "brass", None, 0.002) + block((0.030, 0.0635, z), (0.018, 0.005, wide * 0.70), "leather", None, 0.001)
    # From its ends ahead to what it holds.
    for d in (-1, 1):
        m = m + hull([v(d * (0.092 + e), y, q) for e in (-0.003, 0.004) for y, q in ((-0.040, z - wide / 2), (0.004, z - wide / 2), (0.004, z + wide / 2), (-0.040, z + wide / 2), (-0.030, -0.128), (0.006, -0.128))], "leather2", 30)
    return m


# ---------- the fists. From the middle of the knuckles ----------

def clap(fine):
    """A cymbal from the street band on each palm, dented, and as large as a plate."""
    k, big = n(fine, 26, 84), 0.150
    # From the hole in the middle out to the rim: (how far, how far ahead).
    rings = [(0.004, 0.046), (0.024, 0.043), (0.040, 0.029), (0.047, 0.020), (0.080, 0.0125), (0.115, 0.0060), (0.140, 0.0), (0.150, -0.005)]
    if fine:
        q = np.linspace(0, 1, 30)
        rings = list(zip(np.interp(q, np.linspace(0, 1, 8), [r for r, _ in rings]), np.interp(q, np.linspace(0, 1, 8), [h for _, h in rings])))
    dents = [(0.6, 0.135, 0.028, 0.013), (2.5, 0.125, 0.034, -0.011), (3.9, 0.142, 0.026, 0.015), (5.2, 0.105, 0.030, 0.008), (1.6, 0.080, 0.024, 0.006)]

    def f(u, w, back=0.0):
        r, h = rings[int(round(w * (len(rings) - 1)))]
        a = u * TAU
        x, y = math.cos(a) * r, math.sin(a) * r
        for da, dr, wide, deep in dents:
            h -= deep * math.exp(-((x - math.cos(da) * dr) ** 2 + (y - math.sin(da) * dr) ** 2) / wide ** 2)
        return (x, y, -h + back)
    paint = lambda u, w: "trimmed" if 0.52 < w < 0.60 or 0.76 < w < 0.84 else "brass"
    out = sheet(f, k, len(rings) - 1, paint, wrap=True, smooth=50)
    a, b, c = (out.pos[out.tri[:, i]] for i in range(3))
    if np.cross(b - a, c - a)[:, 2].sum() > 0:
        out.tri = out.tri[:, ::-1]
    back = sheet(lambda u, w: f(u, w, 0.0045), k, len(rings) - 1, "brass", wrap=True, smooth=50)
    back.tri = out.tri[:, ::-1]
    m = out + back + tube([v(*f(i / k, 1.0, 0.0022)) for i in range(k + 1)], 0.0034, n(fine, 4, 10), "brass", caps=False, smooth=60)
    # A knot of leather in the middle, in front, and a pad behind.
    m = m + knob((0, 0, -0.049), (0.0150, 0.0130, 0.0080), "leather2", fine) + turned([(0.004, 0.0), (0.004, 0.058), (0.024, 0.052), (0.040, 0.044)], n(fine, 10, 36), "leather", 40)
    m = m.moved((-0.004, -0.006, -0.146), turn(y=16, x=-9))
    return (m + held(fine)).moved(-FISTS)


def one_two(fine):
    """A small street drum on the front of each fist. The skin is what hits."""
    k, r, long = n(fine, 18, 72), 0.106, 0.068
    front, back = -0.034, 0.034
    m = turned([(front, r - 0.004), (back, r - 0.004)], k, lambda u, w: "red" if int(u * 6) % 2 else "sleeve2", 40)
    m = m + turned([(front - 0.010, 0.0), (front - 0.0085, r * 0.62), (front - 0.005, r - 0.004)], k, "lace", 60) + turned([(back + 0.001, r - 0.004), (back + 0.001, 0.0)], k, "wood", 30)
    # A worn spot, where it was hit for forty years.
    m = m + turned([(front - 0.0104, 0.0), (front - 0.0100, 0.030), (front - 0.0092, 0.036)], n(fine, 12, 40), "burlap" if fine else "seam", 60)
    # The hoops, and the cord that keeps them together.
    for z in (front, back):
        m = m + turned([(z + 0.0095, r - 0.004), (z + 0.0095, r + 0.0045), (z + 0.0070, r + 0.0070), (z - 0.0070, r + 0.0070), (z - 0.0095, r + 0.0045), (z - 0.0095, r - 0.004)], k, "stave2" if not fine else "wood", 35)
    j = n(fine, 9, 14)
    line = [v(math.cos(i / (2 * j) * TAU) * (r + 0.0078), math.sin(i / (2 * j) * TAU) * (r + 0.0078), (front + 0.010 if i % 2 else back - 0.010)) for i in range(2 * j + 1)]
    m = m + tube(line, n(fine, 0.0038, 0.0032), n(fine, 4, 9), "rope", caps=False, smooth=60)
    for i in range(0, 2 * j):
        p = line[i] * v(0.985, 0.985, 1) + v(0, 0, -0.0085 if i % 2 else 0.0085)
        m = m + knob(tuple(p), (0.0062, 0.0062, 0.0062), "brass", fine)
    m = m + turned([(back, 0.060), (back + 0.020, 0.050)], n(fine, 10, 36), "leather", 40)
    m = m.moved((-0.002, -0.006, -0.166), turn(y=7, x=-4))
    return (m + held(fine)).moved(-FISTS)


# ---------- the arms. From the middle of the forearm ----------

def closed(fine, mat, nail=None):
    """A fist without iron, a little smaller than the ones of iron."""
    c = n(fine, 0.0060, 0.0024)
    parts = [(box((0, 0.004, -0.018), (0.0640, 0.0330, 0.0560), 0.026), mat, 0), (stick((0, 0.0, 0.030), (0, 0.0, 0.080), 0.0380, 0.0340), mat, 0.022)]
    for x, r, back in FINGERS:
        k = lambda y, z: v(x * 0.96, y, z + back)
        a, b, d, e = k(0.020, -0.066), k(-0.026, -0.098), k(-0.052, -0.076), k(-0.046, -0.036)
        parts += [(stick(a, b, r * 0.98, r * 0.92), mat, 0.004), (stick(b, d, r * 0.92, r * 0.86), mat, 0.003), (stick(d, e, r * 0.84, r * 0.80), mat, 0.003), (ball(a + v(0, 0.004, -0.004), r * 1.08), mat, 0.004)]
    m = sculpt(parts, c, n(fine, 420, 4200), smooth=60)
    t = [v(-0.062, 0.0, 0.004), v(-0.078, -0.026, -0.050), v(-0.054, -0.054, -0.098), v(-0.014, -0.058, -0.112)]
    return m + sculpt([(path(t, [0.0200, 0.0205, 0.0185, 0.0150]), mat, 0)], c, n(fine, 90, 900), smooth=60)


def sleeve(fine, paint, rim, seed):
    """From the wrist back to where it was torn off."""
    r = np.random.default_rng(seed)
    k, rows = n(fine, 16, 60), n(fine, 6, 26)
    tear = r.uniform(-1, 1, k)

    def f(u, w, thin=1.0):
        a = u * TAU
        q = 0.0480 + 0.0230 * math.sin(min(1.0, w * 1.05) * math.pi * 0.62) + 0.0035 * math.sin(w * 21 + math.sin(a * 2) * 1.3)
        z = 0.062 + 0.190 * w
        if w > 0.99:
            z += 0.020 * tear[int(round(u * k)) % k]
        return (math.cos(a) * q * thin, math.sin(a) * q * 0.94 * thin, z)
    m = outward(sheet(f, k, rows, paint, wrap=True, smooth=50), "z")
    inner = outward(sheet(lambda u, w: f(u, 0.55 + 0.45 * w, 0.93), k, n(fine, 2, 9), "ink", wrap=True, smooth=50), "z")
    inner.tri = inner.tri[:, ::-1]
    m = m + inner + rim
    # What is left in it: a bone, straw and rags.
    m = m + tube([(0, 0, 0.170), (0.004, 0.002, 0.235), (0.006, 0.003, 0.262), (0.004, 0.002, 0.274)], [0.0150, 0.0135, 0.0190, 0.0110], n(fine, 6, 20), "bone", smooth=60) + turned([(0.185, 0.0), (0.192, 0.052), (0.180, 0.060)], n(fine, 9, 30), "red", 50)
    for i in range(n(fine, 7, 18)):
        a, l = i / n(fine, 7, 18) * TAU + r.uniform(-0.2, 0.2), r.uniform(0.045, 0.085)
        o = v(math.cos(a) * 0.042, math.sin(a) * 0.040, 0.195)
        d = v(math.cos(a) * 0.35, math.sin(a) * 0.35 - 0.10, 1.0)
        w = v(-math.sin(a), math.cos(a), 0) * 0.0045
        m = m + hull([o - w, o + w, o + v(math.cos(a), math.sin(a), 0) * 0.0035, o + d * l], "rope" if i % 3 else "red", 40)
    return m


def too_many_hands_0(fine):
    """A right arm: a clown's, in a white glove."""
    k = n(fine, 16, 60)
    diamonds = lambda u, w: "red" if (int(u * 8 + w * 5) + int(u * 8 - w * 5 + 20)) % 2 else "trimmed"
    # A frill around the wrist.
    j = n(fine, 20, 72)
    pos = [v(math.cos(i / j * TAU) * (0.046 + 0.034 * w), math.sin(i / j * TAU) * (0.044 + 0.034 * w), 0.060 - 0.006 * w + (0.010 if i % 2 else -0.010) * w * (1 if not fine else math.sin(i * math.pi / 3) * 1.6)) for w in (0, 1) for i in range(j)]
    tri = [t for i in range(j) for t in ((i, (i + 1) % j, j + (i + 1) % j), (i, j + (i + 1) % j, j + i))]
    frill = Mesh(pos, tri, "white", 35) + Mesh([p + v(0, 0, 0.0025) for p in pos], [t[::-1] for t in tri], "white", 35)
    return closed(fine, "white") + sleeve(fine, diamonds, frill + round_(0.0480, 0.066, 0.0055, k, "red", n(fine, 5, 10)), 3)


def too_many_hands_1(fine):
    """A left arm: an officer's of some parade, in brown leather."""
    k = n(fine, 16, 60)
    stripes = lambda u, w: "cloth1" if fine else "ribbon"
    cuff = turned([(0.056, 0.050), (0.056, 0.0600), (0.060, 0.0625), (0.100, 0.0690), (0.104, 0.0680), (0.104, 0.0560)], k, "sleeve2" if not fine else "cloth0", 35) + round_(0.0690, 0.102, 0.0042, k, "brass", n(fine, 5, 9)) + round_(0.0615, 0.058, 0.0042, k, "brass", n(fine, 5, 9))
    for i in range(3):
        cuff = cuff + knob((0.022 * (i - 1), 0.0665, 0.081), (0.0068, 0.0050, 0.0068), "brass", fine)
    for z in (0.140, 0.165):
        cuff = cuff + tube([v(math.cos(a) * 0.0725, math.sin(a) * 0.0690, z - 0.018 * abs(math.cos(a))) for a in np.linspace(0.35, math.pi - 0.35, n(fine, 7, 24))], n(fine, 0.0042, 0.0036), n(fine, 4, 9), "trimmed", smooth=60)
    # Everything is made for a right one, and this is a left one.
    return (closed(fine, "leather2") + sleeve(fine, stripes, cuff, 8)).mirrored()


# The space of the shoe: its toe points to -z, its sole lies on y = 0. Here is how that sits on a fist.
UP = v(0, 0.45, 0.893) / np.linalg.norm(v(0, 0.45, 0.893))
SHOE = np.column_stack([v(1, 0, 0), UP, np.cross(v(1, 0, 0), UP)])
STANDS = v(0, 0.004, -0.088)


def handstand(fine):
    """A gentleman's good shoe over the fist, in two colours, and somebody still polishes it. You hit with the sole."""
    c = n(fine, 0.0060, 0.0024)

    def paint(p, nrm, mat):
        # The toe cap and the heel are brown, and what is between is white.
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        on = mat == "white"
        mat[on & ((z < -0.078 + 0.10 * np.abs(x)) | (z > 0.056 + 0.12 * (y - 0.05)))] = "leather2"
        mat[on & (np.abs(x) < 0.016) & (y > 0.040) & (z < 0.03)] = "leather2"
    upper = sculpt([
        (ball((0, 0.034, -0.092), (0.0470, 0.0330, 0.0640)), "white", 0),
        (box((0, 0.036, 0.0), (0.0440, 0.0310, 0.0800), 0.030), "white", 0.020),
        (ball((0, 0.044, 0.060), (0.0420, 0.0420, 0.0400)), "white", 0.020),
        (path([(0, 0.072, -0.030), (0, 0.092, 0.012), (0, 0.104, 0.030)], [0.0300, 0.0400, 0.0470]), "white", 0.022),
        (stick((0, 0.060, 0.034), (0, 0.122, 0.034), 0.0480, 0.0560), "white", 0.016),
        (stick((0, 0.095, 0.034), (0, 0.180, 0.034), 0.0470, 0.0520), "leather", 0.002, "cut"),
        (box((0, -0.050, 0.0), (0.2, 0.052, 0.3)), "leather", 0.002, "cut"),
    ], c, n(fine, 620, 6000), paint, smooth=60)
    # The sole with its edge, the heel, and nails.
    out = [(0.0, -0.166), (0.026, -0.155), (0.045, -0.125), (0.0515, -0.085), (0.046, -0.030), (0.040, 0.020), (0.045, 0.070), (0.034, 0.098), (0.0, 0.107)]
    out = out + [(-x, z) for x, z in out[-2:0:-1]]
    slab = lambda y0, y1, grow, mat, pts=out: hull([v(x * grow, y, z * grow + 0.03 * (grow - 1)) for x, z in pts for y in (y0, y1)], mat, 25)
    m = upper + slab(-0.007, 0.004, 1.02, "leather") + slab(-0.0125, -0.006, 0.97, "stave2" if not fine else "wood")
    heel = [(x, z) for x, z in out if z > 0.03] + [(0.041, 0.034), (-0.041, 0.034)]
    m = m + slab(-0.034, -0.012, 0.98, "leather", heel) + slab(-0.039, -0.033, 0.96, "ink", heel)
    for x, z in ((0, -0.140), (-0.028, -0.110), (0.028, -0.110), (-0.032, -0.070), (0.032, -0.070)):
        m = m + knob((x, -0.0125, z), (0.0045, 0.0026, 0.0045), "brass", fine)
    # Laces, tied in a bow.
    for i in range(4):
        y, z = 0.0800 + 0.0095 * i, -0.0470 + 0.0190 * i
        y += (0.0, 0.004, 0.0065, 0.006)[i]
        m = m + tube([(-0.017, y - 0.004, z + 0.003), (0, y + 0.0035, z - 0.004), (0.017, y - 0.004, z + 0.003)], n(fine, 0.0034, 0.0028), n(fine, 4, 9), "red", smooth=60)
    o = v(0, 0.124, 0.004) + v(0, -0.004, -0.010)
    for d in (-1, 1):
        loop = curve([o, o + v(d * 0.026, 0.012, -0.012), o + v(d * 0.044, 0.004, -0.016), o + v(d * 0.026, -0.006, -0.014), o], n(fine, 2, 7))
        m = m + tube(loop, n(fine, 0.0034, 0.0028), n(fine, 4, 9), "red", smooth=70) + tube(curve([o, o + v(d * 0.012, -0.008, -0.022), o + v(d * 0.024, -0.030, -0.040)], n(fine, 2, 7)), n(fine, 0.0032, 0.0026), n(fine, 4, 9), "red", smooth=70)
    m = m + knob(tuple(o), 0.0068, "red", fine)
    return m.moved(rot=SHOE).moved(tuple(STANDS - ARMS))


BORE = v(0, 0.104, 0.0)     # how high the steam cylinder lies on the arm


def piston(fine):
    """A steam engine along the whole forearm of your right arm. The rod is a piece of its own and goes through all of it."""
    k = n(fine, 14, 52)
    z0, z1 = 0.010, 0.232
    # The cradle: iron around the arm, where the cuff was.
    c = turned([(0.046, 0.0480), (0.046, 0.0560), (0.054, 0.0560), (0.056, 0.0520), (0.120, 0.0560), (0.196, 0.0640), (0.198, 0.0690), (0.212, 0.0700), (0.212, 0.0610)], k, ["steel2", "steel2", "steel2", "leather2", "leather2", "steel2", "steel2", "steel2"], 35)
    inner = turned([(0.212, 0.0610), (0.050, 0.0500)], k, "ink", 40)
    inner.tri = inner.tri[:, ::-1]
    m = c + inner
    for z in (0.066, 0.196):
        # Two saddles carry the cylinder.
        m = m + hull([v(d * x, y, z + e) for d in (-1, 1) for x, y in ((0.046, 0.020), (0.052, 0.090), (0.030, 0.052)) for e in (-0.011, 0.011)], "iron" if not fine else "steel2", 25)
    # The cylinder: brass, with bands and lids of black iron.
    iron = "iron" if not fine else "steel2"
    r = 0.0480
    cyl = turned([(z0, 0.0), (z0, 0.0200), (z0 + 0.004, 0.0215), (z0 + 0.010, 0.0215), (z0 + 0.011, r + 0.0060), (z0 + 0.024, r + 0.0060), (z0 + 0.025, r), (z1 - 0.025, r), (z1 - 0.024, r + 0.0060), (z1 - 0.011, r + 0.0060), (z1 - 0.010, 0.0215), (z1 - 0.004, 0.0215), (z1, 0.0200), (z1, 0.0)], k, ["brass"] * 3 + [iron] * 3 + ["brass"] + [iron] * 3 + ["brass"] * 3, 35)
    for z in (0.087, 0.150):
        cyl = cyl + turned([(z - 0.006, r), (z - 0.005, r + 0.0035), (z + 0.005, r + 0.0035), (z + 0.006, r)], k, iron, 35)
    for i in range(6):
        a = (i + 0.5) / 6 * TAU
        for z in (z0 + 0.0100, z1 - 0.0100):
            cyl = cyl + knob((math.cos(a) * 0.0385, math.sin(a) * 0.0385, z), (0.0058, 0.0058, 0.0046), "brass", fine)
    m = m + cyl.moved(tuple(BORE))
    # A pipe from one end to the other, on the side you see, and a chimney the steam goes out of.
    s = -1
    p = curve([BORE + v(s * 0.040, 0.020, 0.044), BORE + v(s * 0.066, 0.026, 0.052), BORE + v(s * 0.070, 0.026, 0.080), BORE + v(s * 0.070, 0.026, 0.160), BORE + v(s * 0.066, 0.026, 0.188), BORE + v(s * 0.040, 0.020, 0.196)], n(fine, 2, 8))
    m = m + tube(p, 0.0088, n(fine, 6, 18), "brass", smooth=60)
    q = BORE + v(0, 0.040, 0.176)
    m = m + tube([q, q + v(0, 0.026, 0.004), q + v(0, 0.030, 0.0045), q + v(0, 0.036, 0.006)], [0.0110, 0.0100, 0.0150, 0.0150], n(fine, 8, 26), iron, smooth=40) + tube([q + v(0, 0.0355, 0.006), q + v(0, 0.0368, 0.006)], [0.0110, 0.0108], n(fine, 8, 24), "ink")
    return m.moved(-ARMS)


def piston_rod(fine):
    """What slides: the rod, its head over the knuckles, and the nut at the other end, behind your elbow."""
    k = n(fine, 8, 30)
    iron = "iron" if not fine else "steel2"
    m = turned([(-0.086, 0.0135), (0.330, 0.0135)], k, "steel", 60).moved(tuple(BORE))
    m = m + turned([(0.318, 0.0135), (0.319, 0.0240), (0.345, 0.0260), (0.352, 0.0210), (0.353, 0.0)], n(fine, 6, 40), "brass", 30).moved(tuple(BORE))
    # The head: a block of iron as wide as the fist, with a face of brass.
    top, low = 0.128, 0.060
    m = m + hull([v(d * x, y, z) for d in (-1, 1) for x, y, z in ((0.030, top, -0.046), (0.062, low + 0.004, -0.046), (0.046, top, -0.096), (0.084, low + 0.022, -0.096), (0.084, low, -0.096), (0.062, low, -0.046))], iron, 25)
    m = m + hull([v(d * x, y, z) for d in (-1, 1) for x, y in ((0.048, top + 0.003), (0.088, low + 0.022), (0.088, low - 0.004)) for z in (-0.094, -0.112)] + [v(d * 0.040, y, -0.119) for d in (-1, 1) for y in (low + 0.012, top - 0.012)], "brass", 25)
    m = m + turned([(-0.044, 0.0220), (-0.030, 0.0220), (-0.026, 0.0170), (-0.026, 0.0)], n(fine, 6, 30), "brass", 35).moved(tuple(BORE))
    return m.moved(-ARMS)


# ---------- on the table ----------

LAID = (((0.02, 0.118, 0), turn(x=-62) @ turn(z=-5)), ((-0.02, -0.118, 0), turn(x=-62) @ turn(z=5)))


def both(f, place, left=True):
    """The part on the two gauntlets of gauntlet.laid_gauntlets, from its place on the table."""
    def g():
        m, out = f(True).moved(place), Mesh()
        for (at, rot), half in zip(LAID, (m, m.mirrored())):
            if half is m or left:
                out = out + half.moved(rot=rot @ SIDE).moved(at)
        # fine.py turns it from how you hold it to how it lies. That is done already.
        return out.moved(tuple(-(SIDE @ place))).moved(rot=SIDE.T)
    g.__name__ = f.__name__
    return g


RIGHT_ONLY = (piston, piston_rod)
PAIR = {clap: FISTS, one_two: FISTS, handstand: ARMS}
LOOSE = (too_many_hands_0, too_many_hands_1)


def hands(fine):
    """Every file for your hands, or for the table."""
    out = {}
    for f, place in [*PAIR.items(), *((f, ARMS) for f in RIGHT_ONLY)]:
        g = both(f, place, f in PAIR)
        out[f"on_{f.__name__}"] = lambda f=f, g=g: g() if fine() else f(False)
        if f in PAIR:
            out[f"on_{f.__name__}_left"] = lambda f=f: f(False).mirrored()
    return out | {f"on_{f.__name__}": lambda f=f: f(fine()) for f in LOOSE}
