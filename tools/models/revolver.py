"""The revolver and all of its parts. Each function makes one shape: `fine` is for the table and the cards, the other one is
light for your hand. The weapon points to -z and y is up. Parts have their origin in the place they belong to, which is
in data/mounts.toml under [revolver.places]. build.py, fine.py, things.py and art.py take what they need from here.

It is open at the top, like the first ones were, so there is room for whatever goes where the cylinder was.
"""
import math

import numpy as np
from seconds import knob
from shapes import *

TAU = math.tau
CHAMBERS = 0.036    # from the middle of the cylinder to the middle of a chamber
HOLES = 8           # chambers, and how far out they sit so eight fit. The barrel stays where it is
WIDE = 0.0400
AXIS = 0.030        # how high the cylinder is, and how high the barrel
BORE = AXIS + CHAMBERS


def n(fine, light, many):
    return many if fine else light


def turned(rings, k, mat, at=(0, 0, 0), smooth=45):
    return lathe(rings, k, mat, "z", smooth).moved(at)


def ring(c, r, thick, k, mat, sides=6):
    return tube([v(*c) + v(math.cos(a) * r, math.sin(a) * r, 0) for a in np.arange(k + 1) / k * TAU], thick, sides, mat, caps=False, smooth=60)


def around(a, r, z=0.0):
    return v(math.sin(a) * r, math.cos(a) * r, z)


# ---------- the weapon ----------

def barrel(fine):
    """Eight sides, a rib on top and the rod below."""
    z0, z1 = -0.156, -0.470
    m = Mesh()
    pts = lambda z, r: [v(math.cos((i + 0.5) / 8 * TAU) * r, BORE + math.sin((i + 0.5) / 8 * TAU) * r, z) for i in range(8)]
    m = m + hull(pts(z0 + 0.004, 0.0300) + pts(z0 - 0.050, 0.0300) + pts(z0 - 0.060, 0.0265), "steel", 25)
    m = m + hull(pts(z0 - 0.055, 0.0265) + pts(z1 + 0.022, 0.0245), "steel", 25)
    m = m + turned([(z1 + 0.030, 0.0240), (z1 + 0.026, 0.0295), (z1 + 0.004, 0.0295), (z1, 0.0265), (z1, 0.0150), (z1 + 0.05, 0.0140), (z1 + 0.051, 0.0)], n(fine, 12, 44), ["brass"] * 4 + ["ink"] * 2, (0, BORE, 0))
    m = m + turned([(z0 - 0.060, 0.0265), (z0 - 0.063, 0.0305), (z0 - 0.074, 0.0305), (z0 - 0.077, 0.0262)], n(fine, 10, 44), "brass", (0, BORE, 0))
    m = m + tube([(0, 0.030, -0.200), (0, 0.032, -0.400)], n(fine, 0.0095, 0.0095), n(fine, 6, 22), "steel2") + turned([(-0.396, 0.009), (-0.399, 0.0135), (-0.418, 0.0135), (-0.424, 0.009), (-0.424, 0.0)], n(fine, 7, 24), "brass", (0, 0.032, 0))
    m = m + block((0, 0.043, -0.385), (0.010, 0.020, 0.018), "brass", None, 0.002)
    # A tooth to aim with.
    m = m + hull([v(-0.0055, BORE + 0.026, -0.434), v(0.0055, BORE + 0.026, -0.434), v(-0.0055, BORE + 0.026, -0.460), v(0.0055, BORE + 0.026, -0.460), v(0, BORE + 0.054, -0.454), v(0, BORE + 0.050, -0.446)], "tooth", 40)
    if fine:
        # A vine cut into both sides of the barrel, laid out in gold.
        for d in (-1, 1):
            q = [v(d * (0.0245 - (-z - 0.23) * 0.006), BORE + math.sin(z * 90) * 0.0050, z) for z in np.linspace(-0.245, -0.425, 40)]
            m = m + tube(q, 0.0010, 5, "trim", smooth=70)
            for i in range(9):
                z = -0.255 - i * 0.0195
                m = m + knob((d * (0.0243 - (-z - 0.23) * 0.006), BORE + 0.0050 * (-1) ** i, z), (0.0016, 0.0026, 0.0058), "trim", True)
    return m


def block_below(fine):
    """What every barrel is screwed into. It stays when another barrel comes."""
    return sculpt([(box((0, 0.032, -0.182), (0.0185, 0.036, 0.024), 0.010), "steel", 0), (box((0, -0.012, -0.190), (0.0150, 0.044, 0.030), 0.010), "steel", 0.012)], n(fine, 0.0065, 0.0026), n(fine, 90, 900), smooth=45)


def cylinder(fine, chambers=HOLES, mat="steel", r=0.0570, z0=-0.032, z1=-0.148):
    """It has a long flat cut between every two chambers, and it can turn."""
    m = Mesh()
    k = chambers * n(fine, 4, 16)
    long = z0 - z1
    rows = n(fine, 7, 26)

    def f(u, w):
        a = u * TAU
        z = z0 - long * w
        # Cut in from the front, not all the way to the back.
        deep = 0.0075 * max(0.0, math.cos(a * chambers + math.pi)) ** 1.4 * min(max((w - 0.26) * 7, 0), 1)
        end = min(w, 1 - w) * long
        q = r - deep - max(0.0, 0.004 - end)
        return tuple(around(a, q, z) + v(0, AXIS, 0))
    m = m + outward(sheet(f, k, rows, mat, wrap=True, smooth=45).moved((0, -AXIS, 0)), "z").moved((0, AXIS, 0))
    for z, s in ((z0, 1), (z1, -1)):
        m = m + turned([(z, r - 0.004), (z + s * 0.0005, r - 0.012), (z + s * 0.001, 0.0)], n(fine, 18, 60), mat, (0, AXIS, 0))
    for i in range(chambers):
        c = around(i / chambers * TAU, WIDE) + v(0, AXIS, 0)
        # The back of a shell, and a dark hole in front.
        m = m + turned([(z0 + 0.0005, 0.0136), (z0 + 0.0045, 0.0136), (z0 + 0.0050, 0.0118), (z0 + 0.0050, 0.0055), (z0 + 0.0030, 0.0050), (z0 + 0.0030, 0.0)], n(fine, 8, 28), ["brass"] * 3 + ["steel2"] * 2, tuple(c))
        m = m + turned([(z1 - 0.0008, 0.0), (z1 - 0.0016, 0.0118), (z1 - 0.0004, 0.0128)], n(fine, 7, 26), "ink", tuple(c))
    m = m + turned([(z0 - 0.010, r - 0.0012), (z0 - 0.012, r + 0.0016), (z0 - 0.019, r + 0.0016), (z0 - 0.021, r - 0.0012)], n(fine, 18, 72), "brass", (0, AXIS, 0))
    if fine:
        # A person dancing on every side, seen as a few cuts.
        for i in range(chambers):
            a = i / chambers * TAU
            t, o = v(math.cos(a), -math.sin(a), 0), around(a, r + 0.0002) + v(0, AXIS, 0)
            for (x0, z2), (x1, z3) in (((0, 0.004), (0, -0.018)), ((0, -0.002), (0.0085, 0.006)), ((0, -0.002), (-0.0090, -0.009)), ((0, -0.018), (0.0070, -0.032)), ((0, -0.018), (-0.0060, -0.033))):
                m = m + tube([o + t * x0 + v(0, 0, -0.082 - z2), o + t * x1 + v(0, 0, -0.082 - z3)], 0.0009, 5, "trim")
            m = m + knob(tuple(o + v(0, 0, -0.082 - 0.009)), 0.0030, "trim", True)
    return m


def frame(fine):
    """What is left without the barrel, the cylinder, the hammer and the grip."""
    m = sculpt([
        # Behind the cylinder, and the strap below it.
        (box((0, 0.030, 0.002), (0.0225, 0.054, 0.026), 0.016), "steel", 0),
        (ball((0, 0.034, -0.008), (0.050, 0.050, 0.020)), "steel", 0.010),
        (box((0, -0.043, -0.085), (0.0155, 0.0125, 0.110), 0.007), "steel", 0.012),
        (box((0, 0.000, 0.038), (0.0195, 0.034, 0.026), 0.012), "steel", 0.014),
        (box((0, 0.030, -0.060), (0.0585, 0.0585, 0.035)), "steel", 0, "cut"),
        # A path for the hammer to fall.
        (box((0, 0.082, 0.020), (0.0085, 0.030, 0.050)), "steel", 0.002, "cut"),
    ], n(fine, 0.0055, 0.0023), n(fine, 300, 2600), smooth=45)
    m = m + tube([(0, AXIS, -0.012), (0, AXIS, -0.175)], 0.0085, n(fine, 6, 20), "steel2")
    # A sun on both sides, and screws.
    for d in (-1, 1):
        c = v(d * 0.0215, -0.004, 0.026)
        m = m + turned([(0.0, 0.0195), (0.0035, 0.0190), (0.0045, 0.0165), (0.0045, 0.0)], n(fine, 10, 40), "brass").moved(tuple(c), turn(y=90 * d))
        for i in range(n(fine, 8, 14)):
            a = i / n(fine, 8, 14) * TAU
            s, t = math.cos(a), math.sin(a)
            o = c + v(d * 0.0040, 0, 0)
            m = m + hull([o + v(0, s * 0.006 - t * 0.0024, t * 0.006 + s * 0.0024), o + v(0, s * 0.006 + t * 0.0024, t * 0.006 - s * 0.0024), o + v(d * 0.0026, s * 0.006, t * 0.006), o + v(0, s * 0.0150, t * 0.0150)], "trim" if fine else "steel2")
        m = m + knob(tuple(c + v(d * 0.0045, 0, 0)), (0.0030, 0.0058, 0.0058), "trim" if fine else "steel2", fine)
        for y, z in ((-0.043, -0.150), (-0.042, -0.030)):
            m = m + knob((d * 0.0150, y, z), (0.0040, 0.0060, 0.0060), "steel2", fine)
        if fine:
            q = [v(d * 0.0156, -0.043 + math.sin(z * 120) * 0.0045, z) for z in np.linspace(-0.045, -0.138, 26)]
            m = m + tube(q, 0.0010, 5, "trim", smooth=70)
    # The guard and the trigger.
    p = curve([(0, -0.048, -0.070), (0, -0.080, -0.082), (0, -0.112, -0.058), (0, -0.114, -0.016), (0, -0.094, 0.016), (0, -0.040, 0.032)], n(fine, 3, 9))
    m = m + tube(p, 0.0058, n(fine, 6, 12), "brass", flat=1.2, caps=False, smooth=70)
    return m + tube(curve([(0, -0.044, -0.022), (0, -0.068, -0.024), (0, -0.092, -0.014)], n(fine, 3, 7)), list(np.linspace(0.0050, 0.0034, n(fine, 7, 15))), n(fine, 5, 10), "steel2", smooth=70)


# The hammer turns around this point.
PIVOT = v(0, 0.030, 0.030)


def hammer(fine):
    """A bird that pecks, like on the shotgun. From the point it turns around."""
    p = curve([(0, -0.002, 0.000), (0, 0.030, 0.008), (0, 0.058, 0.002), (0, 0.066, -0.012)], n(fine, 3, 8))
    m = tube(p, list(np.linspace(0.0085, 0.0078, len(p))), n(fine, 6, 18), "steel", flat=1.25, smooth=60)
    m = m + knob((0, 0.064, -0.010), (0.0095, 0.0115, 0.0125), "steel", fine)
    m = m + tube([(0, 0.064, -0.018), (0, 0.060, -0.028), (0, 0.053, -0.035)], [0.0060, 0.0040, 0.0012], n(fine, 5, 14), "brass", smooth=60)
    # The comb is where your thumb goes.
    m = m + tube(curve([(0, 0.060, 0.000), (0, 0.072, 0.018), (0, 0.068, 0.036)], n(fine, 2, 7)), list(np.linspace(0.0068, 0.0088, n(fine, 5, 15))), n(fine, 5, 14), "steel2", flat=0.6, smooth=60)
    for d in (-1, 1):
        m = m + knob((d * 0.0088, 0.067, -0.013), 0.0024, "ink", fine)
    return m


GRIP = [(0, 0.004, 0.056), (0, -0.040, 0.075), (0, -0.090, 0.092), (0, -0.135, 0.108), (0, -0.168, 0.130)]


def grip(fine):
    """Two pieces of bone with a strap of brass around them, and what is left of a ribbon."""
    line = curve(GRIP, n(fine, 3, 9))
    k = len(line)
    w = lambda t: 0.0265 + 0.0040 * math.sin(t * math.pi) + 0.0085 * max(0, t - 0.72) / 0.28 - 0.0040 * max(0, 0.2 - t) / 0.2
    m = tube(line, [w(i / (k - 1)) for i in range(k)], n(fine, 10, 30), "bone", flat=1.16, smooth=60)
    end, way = v(*line[-1]), (v(*line[-1]) - v(*line[-2])) / np.linalg.norm(v(*line[-1]) - v(*line[-2]))
    cap = lambda r, l: tube([end - way * 0.004, end + way * l * 0.5, end + way * l], [r, r, r * 0.72], n(fine, 10, 34), "brass", flat=1.16, smooth=50)
    m = m + cap(0.0365, 0.013)
    ring_at = end + way * 0.026
    m = m + tube([ring_at + v(0, math.cos(a) * 0.0120, math.sin(a) * 0.0120) for a in np.arange(n(fine, 9, 25)) / n(fine, 8, 24) * TAU], 0.0034, n(fine, 5, 9), "steel2", caps=False)
    m = m + tube([v(*line[0]) - v(0, -0.002, 0.004), v(*line[0]) + v(0, -0.010, 0.004)], [0.0285, 0.0275], n(fine, 10, 34), "brass", flat=1.16, smooth=40)
    if fine:
        # A face carved into both sides, laughing.
        for d in (-1, 1):
            c = v(d * 0.0300, -0.082, 0.089)
            rot = turn(x=20)
            at = lambda y, z, out=0.0: c + rot @ v(d * out, y, z)
            for z in (-0.0105, 0.0105):
                m = m + knob(tuple(at(0.012, z)), (0.0032, 0.0052, 0.0060), "ink", True)
                m = m + tube(curve([at(0.021, z - 0.007), at(0.025, z), at(0.021, z + 0.007)], 5), 0.0014, 6, "ink", smooth=70)
            m = m + tube(curve([at(-0.006, -0.016), at(-0.018, -0.008, 0.001), at(-0.021, 0.0, 0.001), at(-0.018, 0.008, 0.001), at(-0.006, 0.016)], 5), 0.0018, 6, "ink", smooth=70)
            m = m + hull([at(0.006, 0, 0.001), at(-0.006, -0.005, 0.001), at(-0.006, 0.005, 0.001), at(-0.004, 0, 0.0045)], "red", 40)
        for i, (mat, l) in enumerate((("cloth1", 0.060), ("trim", 0.045), ("red", 0.074))):
            m = m + strip(ring_at + v(0.004 * (i - 1), -0.012, 0.0), l, 0.0075, mat, i)
    else:
        for i, (mat, l) in enumerate((("ribbon", 0.050), ("red", 0.066))):
            m = m + strip(ring_at + v(0.006 * (i - 0.5), -0.010, 0.0), l, 0.009, mat, i)
    return m


def strip(o, l, wide, mat, i=0):
    """A bit of ribbon that hangs."""
    m, o = Mesh(), v(*o)
    q = [o, o + v(0.004 * (i - 1), -l * 0.35, 0.010), o + v(-0.004 * (i - 1), -l * 0.70, 0.004 + 0.004 * i), o + v(0.006 * (i - 1), -l, 0.014)]
    t = v(0, 0.15, 1.0) * wide * 0.5
    for a, b in zip(q, q[1:]):
        m = m + hull([p + s * t + e for p in (a, b) for s in (-1, 1) for e in (v(0.0012, 0, 0), v(-0.0012, 0, 0))], mat, 40)
    return m


def revolver(fine=False):
    return [("barrel", barrel(fine)), ("block", block_below(fine)), ("cylinder", cylinder(fine)), ("body", frame(fine)), ("hammer", hammer(fine).moved(PIVOT)), ("grip", grip(fine))]


SIDE = np.array([[0, 0, 1], [0, 1, 0], [-1, 0, 0]], float)


def laid_revolver():
    """Lying on its side, the end that hurts at -x."""
    return [(k, m.moved(rot=SIDE)) for k, m in revolver(True)]


# ---------- cylinder. From its middle, z along it ----------

def drum(rings, k, mat, smooth=45):
    return turned(rings, k, mat, smooth=smooth)


def loaded(fine, count, r, mats, z=0.060, many=26):
    """The backs of the shells."""
    m = Mesh()
    for i in range(count):
        c = around(i / count * TAU, r)
        m = m + turned([(z - 0.004, 0.0125), (z + 0.003, 0.0125), (z + 0.0035, 0.0045), (z + 0.001, 0.0)], n(fine, 7, many), [mats[i % len(mats)], mats[i % len(mats)], "steel2"], tuple(c))
    return m


def seventh_chamber(fine):
    """Nine shells in an open cage. One of them is gold."""
    k = n(fine, 14, 56)
    m = Mesh()
    for z in (0.050, -0.050):
        m = m + drum([(z + 0.008, 0.0), (z + 0.008, 0.050), (z + 0.004, 0.0585), (z - 0.004, 0.0585), (z - 0.008, 0.050), (z - 0.008, 0.0)], k, "brass")
    m = m + drum([(0.048, 0.022), (-0.048, 0.022)], n(fine, 8, 30), "steel2")
    for i in range(9):
        a = i / 9 * TAU
        c = around(a, 0.0455)
        gold = i == 8
        m = m + turned([(0.044, 0.0138), (-0.018, 0.0138), (-0.036, 0.0090), (-0.044, 0.0)], n(fine, 8, 28), "trimmed" if gold else "red", tuple(c), 60) + turned([(0.046, 0.0148), (0.030, 0.0148), (0.028, 0.0138)], n(fine, 8, 28), "steel" if gold else "brass", tuple(c))
        m = m + tube([around(a + TAU / 18, 0.0535, 0.050), around(a + TAU / 18, 0.0535, -0.050)], 0.0034, n(fine, 5, 14), "steel2")
    return m + loaded(fine, 9, WIDE, ["brass"], 0.058)


def lazy_susan(fine):
    """The turning tray from the middle of a table, with something to take from every side."""
    k = n(fine, 16, 64)
    m = drum([(0.052, 0.0), (0.052, 0.046), (-0.052, 0.046), (-0.052, 0.0)], k, "wood")
    for z, r in ((0.046, 0.0610), (-0.046, 0.0610)):
        m = m + drum([(z + 0.009, 0.044), (z + 0.009, r - 0.003), (z + 0.006, r), (z - 0.006, r), (z - 0.009, r - 0.003), (z - 0.009, 0.044)], k, "wood") + drum([(z + 0.0035, r - 0.001), (z + 0.003, r + 0.0022), (z - 0.003, r + 0.0022), (z - 0.0035, r - 0.001)], k, "brass")
    for i in range(HOLES):
        a = (i + 0.5) / HOLES * TAU
        c = around(a, 0.0500)
        # Small cups between the two plates, a shell in each.
        mat = ["white", "ribbon"][i % 2]
        m = m + turned([(0.034, 0.0135), (0.032, 0.0155), (-0.004, 0.0130), (-0.008, 0.0100)], n(fine, 8, 20), mat, tuple(c), 60) + turned([(-0.006, 0.0095), (-0.026, 0.0095), (-0.034, 0.0050), (-0.036, 0.0)], n(fine, 7, 18), "brass", tuple(c), 60)
        m = m + knob(tuple(around(a + TAU / 2 / HOLES, 0.0625, 0.046)), 0.0062, "white", fine)
    return m + loaded(fine, HOLES, WIDE, ["brass"], 0.058, 16)


def merry_go_round(fine):
    """The whole thing, with a roof, twelve poles and horses that go up and down."""
    k = 48 if fine else 24
    m = drum([(0.060, 0.0), (0.060, 0.066), (0.056, 0.0720), (0.046, 0.0720), (0.044, 0.066), (0.044, 0.0)], k, ["brass", "brass", "red", "trimmed", "brass"])
    m = m + drum([(0.050, 0.0260), (-0.040, 0.0260)], n(fine, 12, 40), lambda u, w: "white" if int(u * 12) % 2 else "red")
    # A striped roof at the front.
    stripes = lambda u, w: "red" if int(u * 12) % 2 else "white"
    roof = [(-0.034, 0.0720), (-0.042, 0.0745), (-0.052, 0.0700), (-0.074, 0.0380), (-0.080, 0.0200)]
    m = m + lathe(roof, k, stripes, "z", 40) + drum([(-0.036, 0.0), (-0.034, 0.0722)], k, "trimmed")
    m = m + drum([(-0.078, 0.021), (-0.081, 0.024), (-0.084, 0.020), (-0.086, 0.0)], n(fine, 10, 36), "trimmed")
    for i in range(12):
        a = i / 12 * TAU
        m = m + knob(tuple(around(a, 0.0740, -0.040)), 0.0052, "trimmed", fine)
        if not fine and i % 2:
            continue
        pole = [around(a + 0.05 * math.sin(j * 1.2), 0.0580, 0.046 - 0.082 * j / n(fine, 1, 8)) for j in range(n(fine, 2, 9))]
        m = m + tube(pole, 0.0026, n(fine, 4, 7), "trimmed", smooth=70)
    for i in range(6):
        a = i / 6 * TAU
        m = m + horse(fine, ["white", "red", "ribbon"][i % 3]).moved(tuple(around(a, 0.0560, 0.008 + 0.010 * (-1) ** i)), turn(z=-math.degrees(a)))
    return m + loaded(fine, 12, 0.050, ["brass"], 0.064, 14)


def horse(fine, mat):
    """Runs around: its back is away from the middle, its nose to the side, and up is the way to the roof."""
    up = lambda x, y, z=0.0: v(x, z, -y)
    m = sculpt([
        (ball(up(0, 0), (0.0145, 0.0062, 0.0075)), mat, 0),
        (stick(up(0.010, 0.002), up(0.0165, 0.013), 0.0050, 0.0036), mat, 0.003),
        (stick(up(0.0155, 0.0135), up(0.0240, 0.0095), 0.0040, 0.0026), mat, 0.002),
        *[(stick(up(x, -0.003, z), up(x + d, -0.017, z), 0.0024, 0.0015), mat, 0.002) for x, d, z in ((0.009, 0.008, 0.003), (0.008, 0.003, -0.003), (-0.009, -0.006, 0.003), (-0.009, -0.010, -0.003))],
        (stick(up(-0.013, 0.003), up(-0.022, -0.004), 0.0026, 0.0012), "trimmed", 0.001),
    ], n(fine, 0.0036, 0.0015), n(fine, 46, 110), smooth=50)
    return m + tube([up(0, 0.030), up(0, -0.024)], 0.0016, n(fine, 4, 8), "trimmed") + (knob(tuple(up(-0.001, 0.0045, 0.003)), (0.0060, 0.0050, 0.0030), "trimmed", True) if fine else Mesh())


# ---------- barrel. From where it leaves the block, at the height of the bore ----------

def long_nose(fine):
    """Half a mask, with a nose nobody believes."""
    k = n(fine, 11, 40)
    m = turned([(0.012, 0.0), (0.012, 0.030), (-0.004, 0.034), (-0.030, 0.0335), (-0.060, 0.0300), (-0.220, 0.0235), (-0.400, 0.0190), (-0.455, 0.0205), (-0.485, 0.0235), (-0.505, 0.0205), (-0.512, 0.0130), (-0.470, 0.0120), (-0.469, 0.0)], k, ["leather2"] * 9 + ["ink"] * 3, smooth=65)
    # The face it belongs to, on both sides.
    for d in (-1, 1):
        m = m + sculpt([(ball((d * 0.0270, 0.012, -0.018), (0.0160, 0.026, 0.034)), "leather2", 0), (path([(d * 0.034, 0.034, 0.010), (d * 0.038, 0.040, -0.016), (d * 0.028, 0.032, -0.044)], 0.0060), "leather", 0.004), (ball((d * 0.0450, 0.014, -0.020), (0.0080, 0.0085, 0.0120)), "ink", 0.001, "cut"),
                        (ball((d * 0.0265, -0.014, -0.030), (0.0135, 0.014, 0.020)), "leather2", 0.008)], n(fine, 0.0055, 0.0020), n(fine, 100, 1100), smooth=55)
        m = m + knob((d * 0.0385, 0.014, -0.020), (0.0050, 0.0062, 0.0062), "white", fine) + knob((d * 0.0432, 0.014, -0.0215), (0.0016, 0.0026, 0.0026), "ink", fine)
        # Two nostrils at the end.
        m = m + knob((d * 0.0130, -0.0170, -0.488), (0.0095, 0.0085, 0.0125), "leather2", fine) + knob((d * 0.0135, -0.0205, -0.4955), (0.0045, 0.0040, 0.0060), "ink", fine)
    # Rings of red thread where it was made longer, and then longer again.
    for z, r in ((-0.150, 0.0268), (-0.270, 0.0226), (-0.360, 0.0204)):
        for i in range(n(fine, 1, 4)):
            m = m + turned([(z + 0.006, r), (z + 0.003, r + 0.0032), (z - 0.003, r + 0.0032), (z - 0.006, r)], k, "red").moved((0, 0, -i * 0.0085), size=1.0) if not fine else m + ring((0, 0, z - i * 0.0062), r + 0.0008, 0.0033, 36, "red", 8)
    # The tooth to aim with is a wart.
    return m + knob((0, 0.0255, -0.470), (0.0070, 0.0090, 0.0080), "tooth", fine)


def trick_shot(fine):
    """A barrel that has been around a few corners."""
    k = n(fine, 9, 34)
    way = [v(0, 0, 0.012), v(0, 0, -0.060), v(0.0, 0.050, -0.135), v(0.0, -0.030, -0.232), v(0, 0, -0.290), v(0, 0, -0.348)]
    m = Mesh()
    for i, (a, b) in enumerate(zip(way, way[1:])):
        d = (b - a) / np.linalg.norm(b - a)
        m = m + tube([a + d * 0.004 * (i > 0), b - d * 0.004 * (i < 4)], 0.0235 - 0.0010 * i, k, "steel", smooth=30 if not fine else 50)
        mid = (a + b) / 2
        if 0 < i < 4:
            m = m + tube([mid - d * 0.008, mid + d * 0.008], 0.0262 - 0.0010 * i, k, "brass", smooth=40)
    for i, q in enumerate(way[1:-1]):
        # A ball from the billiard table in every corner.
        mat = ["red", "trimmed", "ribbon", "white"][i]
        m = m + (sheet(lambda a, b: tuple(q + v(math.sin(b * math.pi) * math.cos(a * TAU), math.cos(b * math.pi), math.sin(b * math.pi) * math.sin(a * TAU)) * 0.0320), k, n(fine, 7, 26), mat, wrap=True, smooth=80).turned_out(q))
        for d in (-1, 1):
            m = m + knob(tuple(q + v(d * 0.0295, 0, 0)), (0.0042, 0.0125, 0.0125), "white", fine) + (knob(tuple(q + v(d * 0.0335, 0, 0)), (0.0012, 0.0050 if i % 2 else 0.0068, 0.0028 if i % 2 else 0.0050), "ink", True) if fine else Mesh())
    m = m + turned([(-0.335, 0.0200), (-0.338, 0.0280), (-0.362, 0.0280), (-0.366, 0.0250), (-0.366, 0.0140), (-0.330, 0.0130), (-0.329, 0.0)], k, ["brass"] * 4 + ["ink"] * 2)
    return m + knob((0, 0.034, -0.350), (0.0050, 0.0100, 0.0070), "tooth", fine)


def needles_eye(fine):
    """A needle for something very large, and red thread. You shoot through the eye."""
    k = n(fine, 9, 34)
    m = turned([(0.012, 0.0), (0.012, 0.029), (-0.030, 0.029), (-0.040, 0.0225), (-0.170, 0.0165), (-0.255, 0.0150)], k, ["steel", "trimmed", "trimmed", "steel", "steel"], smooth=55)
    for d in (-1, 1):
        p = curve([(0, d * 0.004, -0.235), (0, d * 0.017, -0.285), (0, d * 0.0290, -0.350), (0, d * 0.0300, -0.430), (0, d * 0.0190, -0.495), (0, d * 0.0035, -0.528)], n(fine, 2, 9))
        m = m + tube(p, [0.0100 - 0.0010 * math.sin(i / (len(p) - 1) * math.pi) for i in range(len(p))], n(fine, 6, 18), "trimmed", flat=0.9, smooth=70)
    m = m + tube([(0, 0, -0.520), (0, 0, -0.560), (0, 0, -0.640)], [0.0120, 0.0085, 0.0010], n(fine, 7, 24), "trimmed", smooth=60)
    # The thread, through the eye and back around the barrel.
    turns = 5
    q = [v(0.030, -0.085, -0.375), v(0.034, -0.050, -0.392), v(0.027, -0.015, -0.402), v(0.004, 0.004, -0.396), v(-0.030, 0.010, -0.376), v(-0.034, -0.006, -0.320), v(-0.026, 0.006, -0.250)]
    m = m + tube(curve(q, n(fine, 2, 9)), 0.0050, n(fine, 5, 10), "red", smooth=70)
    j = n(fine, 30, 170)
    m = m + tube([v(-math.cos(t * turns * TAU) * r, math.sin(t * turns * TAU) * r + 0.0, -0.250 + t * 0.110) for t in np.linspace(0, 1, j) for r in [0.0215 + 0.0030 * t]], 0.0052, n(fine, 4, 9), "red", smooth=70)
    return m + tube(curve([v(-0.0245, 0, -0.140), v(-0.030, -0.030, -0.120), v(-0.026, -0.070, -0.126), v(-0.030, -0.098, -0.110)], n(fine, 2, 8)), n(fine, 0.0042, 0.0040), n(fine, 4, 9), "red", smooth=70)


# ---------- hammer. From the point it turns around ----------

def neck(fine, mat="steel"):
    p = curve([(0, -0.002, 0.000), (0, 0.030, 0.008), (0, 0.056, 0.004)], n(fine, 2, 8))
    m = tube(p, 0.0085, n(fine, 6, 18), mat, flat=1.25, smooth=60)
    # What hits the shell.
    return m + tube([(0, 0.052, 0.002), (0, 0.052, -0.024), (0, 0.049, -0.034)], [0.0080, 0.0062, 0.0015], n(fine, 6, 16), "steel2", smooth=50)


def cold_thumb(fine):
    """Somebody's. It is still cold, and it still pulls."""
    m = neck(fine)
    m = m + sculpt([
        (stick((0, 0.054, 0.010), (0, 0.082, 0.026), 0.0165, 0.0175), "white", 0),
        (stick((0, 0.084, 0.028), (0, 0.118, 0.024), 0.0165, 0.0135), "white", 0.004),
        (ball((0, 0.120, 0.022), (0.0150, 0.0160, 0.0125)), "white", 0.006),
        (ball((0, 0.128, 0.040), (0.0120, 0.0190, 0.0070)), "white", 0.001, "cut"),
    ], n(fine, 0.0050, 0.0017), n(fine, 170, 1900), smooth=60)
    m = m + sculpt([(ball((0, 0.122, 0.0310), (0.0112, 0.0165, 0.0042)), "ribbon", 0)], n(fine, 0.0040, 0.0013), n(fine, 34, 400), smooth=70)
    for i in range(n(fine, 1, 3)):
        m = m + tube([(-0.0110, 0.0790 + i * 0.0035, 0.0410 - i * 0.001), (0, 0.0800 + i * 0.0035, 0.0445 - i * 0.001), (0.0110, 0.0790 + i * 0.0035, 0.0410 - i * 0.001)], 0.0012, n(fine, 4, 7), "ink")
    # A cuff of brass, where it stops being somebody's.
    return m + tube([(0, 0.044, 0.005), (0, 0.050, 0.008), (0, 0.060, 0.014), (0, 0.064, 0.016)], [0.0175, 0.0205, 0.0205, 0.0185], n(fine, 9, 32), "brass", smooth=45)


def dead_eye(fine):
    """An eye from the doll maker, a ring to look through and a cross in it."""
    m = neck(fine)
    c = v(0, 0.098, 0.006)
    k = n(fine, 16, 56)
    m = m + turned([(0.007, 0.0310), (0.007, 0.0385), (0.003, 0.0410), (-0.003, 0.0410), (-0.007, 0.0385), (-0.007, 0.0310), (0.007, 0.0310)], k, "brass", tuple(c), 40)
    for a in range(4):
        t = a / 4 * TAU
        s, q = v(math.cos(t), math.sin(t), 0), v(-math.sin(t), math.cos(t), 0)
        m = m + hull([c + s * 0.033 + q * 0.0042, c + s * 0.033 - q * 0.0042, c + s * 0.033 + v(0, 0, 0.003), c + s * 0.033 - v(0, 0, 0.003), c + s * 0.0105], "steel2", 30)
        o = around(t + TAU / 8, 1.0)
        m = m + hull([c + o * 0.040 + v(-o[1], o[0], 0) * 0.0065, c + o * 0.040 - v(-o[1], o[0], 0) * 0.0065, c + o * 0.040 + v(0, 0, 0.005), c + o * 0.040 - v(0, 0, 0.005), c + o * 0.0560], "red" if a % 2 else "trimmed", 30)
    # The eye sits on the ring's foot and looks where you look.
    e = v(0, 0.0720, 0.014)
    m = m + knob(tuple(e), 0.0150, "white", fine) + knob(tuple(e + v(0, 0.002, 0.0110)), (0.0078, 0.0078, 0.0050), "red", fine) + knob(tuple(e + v(0, 0.002, 0.0148)), (0.0038, 0.0038, 0.0022), "ink", fine)
    return m + tube(curve([e + v(-0.0165, 0.001, 0.002), e + v(-0.008, 0.0125, 0.010), e + v(0.008, 0.0125, 0.010), e + v(0.0165, 0.001, 0.002)], n(fine, 2, 7)), 0.0032, n(fine, 4, 10), "leather", smooth=70)


def echo(fine):
    """A shell from the beach. Hold it to your ear."""
    m = neck(fine)
    # A cone wound around itself, wide at the open end.
    turns = 3.1
    j, k = n(fine, 24, 120), n(fine, 6, 22)
    pts, rad = [], []
    for i in range(j):
        t = i / (j - 1)
        a = t * turns * TAU
        r = 0.0025 + 0.0190 * t ** 1.35
        pts.append(v(math.cos(a) * r, 0.0, math.sin(a) * r) + v(0, 0.050 * (1 - t) ** 1.0, 0))
        rad.append(0.0030 + 0.0165 * t ** 1.25)
    shell = tube(pts, rad, k, lambda u, w: "tooth" if int(w * 26) % 3 else "leather2", smooth=70)
    for i in range(4, j, n(fine, 3, 9)):
        a = i / (j - 1) * turns * TAU
        out = v(math.cos(a), 0.35, math.sin(a))
        o = pts[i] + out * rad[i] * 0.80
        shell = shell + hull([o + v(0, 0, rad[i] * 0.28), o - v(0, 0, rad[i] * 0.28), o + v(0, rad[i] * 0.3, 0), o + v(rad[i] * 0.28, 0, 0), o + out * rad[i] * 0.55], "tooth", 40)
    # The lip, pink inside.
    d = pts[-1] - pts[-2]
    d = d / np.linalg.norm(d)
    shell = shell + tube([pts[-1] - d * 0.002, pts[-1] + d * 0.012, pts[-1] + d * 0.020], [rad[-1], rad[-1] * 1.25, rad[-1] * 1.45], n(fine, 8, 28), "tooth", smooth=70, caps=False) + tube([pts[-1] + d * 0.0205, pts[-1] + d * 0.006], [rad[-1] * 1.40, rad[-1] * 0.9], n(fine, 8, 28), "red", smooth=70)
    m = m + shell.moved((0, 0.082, 0.012), turn(y=-125) @ turn(x=-62), 1.15)
    return m + tube([(0, 0.046, 0.005), (0, 0.050, 0.006), (0, 0.058, 0.008), (0, 0.062, 0.009)], [0.0145, 0.0170, 0.0170, 0.0145], n(fine, 9, 30), "brass", smooth=45)


def high_noon(fine):
    """The sun at twelve. It looks at whoever holds this."""
    m = neck(fine, "trimmed")
    c = v(0, 0.104, 0.012)
    k = n(fine, 18, 64)
    face = turned([(-0.006, 0.0), (-0.006, 0.0270), (0.000, 0.0300), (0.005, 0.0270), (0.008, 0.0180), (0.0095, 0.0)], k, "trimmed", tuple(c), 60)
    m = m + face
    for i in range(16):
        a = i / 16 * TAU
        l = 0.0600 if i % 4 == 0 else 0.0500 if i % 2 == 0 else 0.0430
        s, q = around(a, 1.0), v(math.cos(a), -math.sin(a), 0)
        w = 0.0062 if i % 2 == 0 else 0.0046
        m = m + hull([c + s * 0.0280 + q * w, c + s * 0.0280 - q * w, c + s * 0.0280 + v(0, 0, 0.0042), c + s * 0.0280 - v(0, 0, 0.0042), c + s * l], "red" if i % 2 else "trimmed", 30)
    # Its face, on both sides, because it is carved through.
    for side in (1, -1):
        f = lambda x, y, z=0.0: c + v(x, y, side * (0.0085 + z) if side > 0 else -0.0062 - z)
        for x in (-0.0095, 0.0095):
            m = m + knob(tuple(f(x, 0.0065)), (0.0050, 0.0032, 0.0020), "ink", fine) + tube(curve([f(x - 0.0065, 0.0118), f(x, 0.0148, 0.0006), f(x + 0.0065, 0.0118)], n(fine, 1, 5)), 0.0013, n(fine, 4, 7), "ink", smooth=70)
        m = m + tube(curve([f(-0.0110, -0.0080, -0.001), f(0, -0.0132), f(0.0110, -0.0080, -0.001)], n(fine, 2, 7)), 0.0018, n(fine, 4, 8), "ink", smooth=70) + hull([f(0, 0.004), f(-0.0032, -0.005), f(0.0032, -0.005), f(0, -0.004, 0.0040)], "trimmed", 40)
    return m


# ---------- grip. From the middle of it ----------

HOLD = v(0, -0.080, 0.088)
# The end of it, and the way it goes there.
BUTT = v(0, -0.168, 0.130) - HOLD
DOWN = v(0, -0.83, 0.55)


def twirl(fine):
    """The ring from a door, on a pin through the guard, with two ribbons that fly."""
    c = v(0, -0.082, -0.022) - HOLD + v(0, -0.050, -0.034)
    k = n(fine, 16, 60)
    m = Mesh()
    m = m + tube([c + v(0, math.cos(a), math.sin(a)) * 0.0385 for a in np.arange(k + 1) / k * TAU], 0.0068, n(fine, 6, 16), "brass", caps=False, smooth=70)
    if fine:
        m = m + tube([c + v(0, math.cos(a), math.sin(a)) * 0.0385 + v(math.cos(a * 14) * 0.0068, math.sin(a * 14) * 0.0045 * math.cos(a), math.sin(a * 14) * 0.0045 * math.sin(a)) for a in np.linspace(0, TAU, 330)], 0.0014, 5, "trim", caps=False, smooth=70)
    # What holds it to the guard.
    top = c + v(0, 0.0385, 0.008)
    m = m + knob(tuple(top + v(0, 0.004, 0)), (0.0115, 0.0135, 0.0135), "steel2", fine)
    for d in (-1, 1):
        m = m + knob(tuple(top + v(d * 0.0110, 0.004, 0)), (0.0045, 0.0070, 0.0070), "red", fine)
    for i, (a, mat, l) in enumerate(((200, "red", 0.092), (240, "ribbon", 0.074), (165, "trimmed", 0.066))):
        t = math.radians(a)
        o = c + v(0, math.cos(t), math.sin(t)) * 0.0385
        out = v(0, math.cos(t), math.sin(t)) * 0.6 + v(0, -0.25, -0.55)
        out = out / np.linalg.norm(out)
        w = np.cross(out, v(1, 0, 0)) * 0.0065
        q = [o + out * l * f + v(0.007 * math.sin(f * 7 + i), 0, 0) + v(0, -0.012 * f * f, 0) for f in np.linspace(0, 1, n(fine, 4, 14))]
        for p0, p1 in zip(q, q[1:]):
            m = m + hull([p + s * w + e for p in (p0, p1) for s in (-1, 1) for e in (v(0.0012, 0, 0), v(-0.0012, 0, 0))], mat, 50)
    return m


def hot_foot(fine):
    """A shoe under it, for kicking the ground, and what comes out of the sole."""
    c = BUTT + DOWN * 0.014
    m = Mesh()
    parts = [
        (stick((0, 0.022, 0.012), (0, -0.010, 0.012), 0.0290, 0.0265), "red", 0),
        (ball((0, -0.014, -0.010), (0.0255, 0.0200, 0.0430)), "red", 0.014),
        (ball((0, -0.012, -0.046), (0.0190, 0.0165, 0.0260)), "red", 0.012),
        (box((0, -0.052, -0.02), (0.06, 0.018, 0.12)), "red", 0.002, "cut"),
    ]
    m = m + sculpt(parts, n(fine, 0.0065, 0.0024), n(fine, 170, 2000), smooth=55)
    m = m + sculpt([(box((0, -0.0370, -0.018), (0.0250, 0.0050, 0.0520), 0.004), "leather", 0), (box((0, -0.0460, 0.020), (0.0220, 0.0080, 0.0150), 0.003), "leather", 0.002)], n(fine, 0.0060, 0.0024), n(fine, 60, 700), smooth=40)
    m = m + tube([v(math.cos(a) * 0.0300, 0.0245, 0.012 + math.sin(a) * 0.0315) for a in np.arange(n(fine, 11, 45)) / n(fine, 10, 44) * TAU], 0.0052, n(fine, 5, 12), "trimmed", caps=False, smooth=70)
    for i in range(n(fine, 2, 4)):
        y = 0.004 - i * n(fine, 0.012, 0.0065)
        for d in (-1, 1):
            m = m + tube([(d * -0.012, y, -0.0190 - i * 0.006), (d * 0.012, y - 0.005, -0.0240 - i * 0.006)], 0.0022, n(fine, 4, 8), "white")
    # Fire, on both sides and behind.
    for x, z, a, l, mat in ((-0.026, -0.036, 24, 0.040, "ember"), (0.026, -0.030, -24, 0.044, "ember"), (-0.027, -0.004, 30, 0.052, "trimmed"), (0.027, 0.002, -30, 0.048, "trimmed"), (0.0, 0.040, 0, 0.050, "ember"), (-0.018, 0.034, 18, 0.036, "trimmed"), (0.018, 0.034, -18, 0.036, "trimmed")):
        o = v(x * 0.92, -0.036, z)
        d = turn(z=-a) @ v(0, -1, 0) + v(0, 0, 0.45)
        w = np.cross(d, v(1, 0, 0)); w = w / np.linalg.norm(w) * 0.0100
        m = m + hull([o + w, o - w, o + v(0.0050, 0, 0), o - v(0.0050, 0, 0), o + d * l * 0.45 + w * 0.8, o + d * l * 0.45 - w * 0.7, o + d * l + v(0, 0.004, 0.008)], mat, 45)
    return m.moved(rot=turn(x=22)).moved(tuple(c + v(0, 0.004, 0)))


def glass_eye(fine):
    """Held by four claws where the butt was. It never blinks."""
    c = BUTT + DOWN * 0.034
    r = 0.0355
    turn_to = np.column_stack([v(1, 0, 0), np.cross(DOWN / np.linalg.norm(DOWN), v(1, 0, 0)), DOWN / np.linalg.norm(DOWN)])
    k = n(fine, 14, 56)
    # A ball that looks along +z, painted.
    rows = n(fine, 10, 44)
    def paint(u, w):
        a = w * 180
        if a < 13: return "ink"
        if a < 34: return "trimmed" if fine and int(u * 28) % 2 else "ribbon"
        if a < 38: return "ink"
        if fine and 38 < a < 82 and abs(math.sin(u * TAU * 3.5 + math.sin(a * 0.12) * 0.5)) < 0.035: return "red"
        return "white"
    eye = sheet(lambda u, w: (math.sin(w * math.pi) * math.cos(u * TAU) * r, math.sin(w * math.pi) * math.sin(u * TAU) * r, math.cos(w * math.pi) * r), k, rows, paint, wrap=True, smooth=80).turned_out((0, 0, 0))
    m = eye + knob((0, 0, r * 0.90), (0.0125, 0.0125, 0.0060), "ink", fine)
    # Look to the side a little, so that you see it from the table and from your hand.
    m = m.moved(rot=turn(y=34, x=-18))
    for i in range(4):
        a = (i + 0.5) / 4 * TAU
        o = v(math.cos(a), math.sin(a), 0)
        q = curve([o * 0.026 + v(0, 0, -0.036), o * 0.0405 + v(0, 0, -0.016), o * 0.0400 + v(0, 0, 0.006), o * 0.0290 + v(0, 0, 0.0250)], n(fine, 2, 8))
        m = m + tube(q, list(np.linspace(0.0072, 0.0016, len(q))), n(fine, 5, 14), "brass", smooth=70)
    m = m + turned([(-0.028, 0.0), (-0.026, 0.0300), (-0.032, 0.0370), (-0.042, 0.0370), (-0.046, 0.0300)], n(fine, 12, 44), "brass")
    return m.moved(rot=turn_to).moved(tuple(c + DOWN * 0.012))


def dead_mans_hand(fine):
    """Two pairs, black, and whoever was dealt them is still holding on."""
    m = Mesh()
    base = BUTT + DOWN * 0.012
    # The cards are a fan behind the end of the grip, open to both sides.
    for i in range(5):
        a = (i - 2) * 21
        rot = turn(x=-8) @ turn(z=-a)
        lift = v(0, 0, (i - 2) * 0.0042)
        def at(x, y, z=0.0):
            return base + v(0, -0.010, 0.012) + lift + rot @ v(x, -0.030 - y, z)
        corners = [(-0.0225, 0.004), (-0.0190, 0.0), (0.0190, 0.0), (0.0225, 0.004), (0.0225, 0.066), (0.0190, 0.070), (-0.0190, 0.070), (-0.0225, 0.066)]
        m = m + hull([at(x, y, z) for x, y in corners for z in (-0.0014, 0.0014)], "white", 25)
        mat = "ink" if i != 4 else "red"
        for z in (-0.0019, 0.0019):
            # An ace or an eight, as far as anybody can tell.
            for x, y, s in ((0.0, 0.036, 1.7), (-0.0150, 0.060, 0.75), (0.0150, 0.060, 0.75)):
                m = m + hull([at(x - 0.0052 * s, y, z), at(x + 0.0052 * s, y, z), at(x, y - 0.0066 * s, z), at(x, y + 0.0066 * s, z), at(x, y, z * 1.4)], mat, 40)
    # Fingers of bone around them.
    for j, x in enumerate((-0.021, -0.007, 0.007, 0.021)):
        q = [base + v(x, 0.016, 0.026), base + v(x * 1.15, -0.010, 0.040), base + v(x * 1.25, -0.036, 0.036), base + v(x * 1.3, -0.052, 0.024)]
        r = [0.0078, 0.0066, 0.0056]
        for i, (a, b) in enumerate(zip(q, q[1:])):
            m = m + tube([a, a + (b - a) * 0.18, a + (b - a) * 0.5, a + (b - a) * 0.82, b], [r[i] * 0.85, r[i] * 1.05, r[i] * 0.62, r[i] * 1.0, r[i] * 0.8], n(fine, 5, 16), "bone", smooth=60)
    q = [base + v(0.010, 0.020, -0.014), base + v(0.004, -0.012, -0.018), base + v(-0.010, -0.036, -0.008)]
    for a, b in zip(q, q[1:]):
        m = m + tube([a, a + (b - a) * 0.18, a + (b - a) * 0.5, a + (b - a) * 0.82, b], [0.0075, 0.0088, 0.0052, 0.0084, 0.0060], n(fine, 5, 16), "bone", smooth=60)
    # The wrist, in what is left of a good shirt.
    end = BUTT
    return m + tube([end - DOWN * 0.030, end - DOWN * 0.024, end + DOWN * 0.008, end + DOWN * 0.016], [0.0360, 0.0400, 0.0410, 0.0370], n(fine, 10, 36), "ink", flat=1.1, smooth=45) + tube([end - DOWN * 0.028, end - DOWN * 0.036], [0.0400, 0.0385], n(fine, 10, 36), "trimmed", flat=1.1, smooth=45)


def _turned_out(m, c):
    """Triangles of something round, facing away from its middle."""
    a, b, d = (m.pos[m.tri[:, i]] for i in range(3))
    if (np.cross(b - a, d - a) * ((a + b + d) / 3 - v(*c))).sum() < 0:
        m.tri = m.tri[:, ::-1]
    return m


Mesh.turned_out = _turned_out

PLACES = {
    "Cylinder": (seventh_chamber, lazy_susan, merry_go_round),
    "Barrel": (long_nose, trick_shot, needles_eye),
    "Hammer": (cold_thumb, dead_eye, echo, high_noon),
    "Grip": (twirl, hot_foot, glass_eye, dead_mans_hand),
}
ALL = [f for l in PLACES.values() for f in l]


def card(shape, mid, size, rot):
    def f():
        return shape(True).moved(-v(*mid)).moved(rot=rot, size=size)
    f.__name__ = shape.__name__
    return f


# On a card you look along +z, with +x to the left.
CARDS = [
    card(seventh_chamber, (0, 0, 0), 9.0, turn(x=-24, y=0) @ turn(y=138)), card(lazy_susan, (0, 0, 0), 9.0, turn(x=-24) @ turn(y=138)), card(merry_go_round, (0, 0, -0.012), 7.4, turn(x=62, z=0) @ turn(y=0)),
    card(long_nose, (0, 0.005, -0.250), 3.3, turn(z=-24) @ turn(y=78)), card(trick_shot, (0, 0.008, -0.175), 4.4, turn(z=-20) @ turn(y=84)), card(needles_eye, (0, -0.010, -0.310), 2.9, turn(z=-26) @ turn(y=80)),
    card(cold_thumb, (0, 0.066, 0.008), 9.6, turn(y=152)), card(dead_eye, (0, 0.070, 0.004), 8.4, turn(y=200)), card(echo, (0, 0.070, 0.006), 9.6, turn(y=195)), card(high_noon, (0, 0.082, 0.008), 7.6, turn(y=192)),
    card(twirl, tuple(v(0, -0.082, -0.022) - HOLD + v(0, -0.058, -0.045)), 9.0, turn(y=68)), card(hot_foot, tuple(BUTT + DOWN * 0.030), 8.4, turn(y=62)), card(glass_eye, tuple(BUTT + DOWN * 0.040), 9.8, turn(y=212) @ turn(x=-30)), card(dead_mans_hand, tuple(BUTT + v(0, -0.040, 0.014)), 6.6, turn(y=180)),
]
