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


def block_below(fine, cuts=()):
    """What every barrel is screwed into. It stays when another barrel comes."""
    return sculpt([(box((0, 0.032, -0.182), (0.0185, 0.036, 0.024), 0.010), "steel", 0), (box((0, -0.012, -0.190), (0.0150, 0.044, 0.030), 0.010), "steel", 0.012), *cuts], n(fine, 0.0040 if cuts else 0.0065, 0.0026), n(fine, 170 if cuts else 90, 900), smooth=45)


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


def frame(fine, cuts=()):
    """What is left without the barrel, the cylinder, the hammer and the grip. `cuts` are holes a part needs in it."""
    m = sculpt([
        # Behind the cylinder, and the strap below it.
        (box((0, 0.030, 0.002), (0.0225, 0.054, 0.026), 0.016), "steel", 0),
        (ball((0, 0.034, -0.008), (0.050, 0.050, 0.020)), "steel", 0.010),
        (box((0, -0.043, -0.085), (0.0155, 0.0125, 0.110), 0.007), "steel", 0.012),
        (box((0, 0.000, 0.038), (0.0195, 0.034, 0.026), 0.012), "steel", 0.014),
        (box((0, 0.030, -0.060), (0.0585, 0.0585, 0.035)), "steel", 0, "cut"),
        # A path for the hammer to fall.
        (box((0, 0.082, 0.020), (0.0085, 0.030, 0.050)), "steel", 0.002, "cut"),
        *cuts,
    ], n(fine, 0.0040 if cuts else 0.0055, 0.0023), n(fine, 340 if cuts else 300, 2600), smooth=45)
    if not cuts:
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


TABLE = 0.103       # how far the table of the Lazy Susan reaches
SLOT = [(box((0, 0.0280, -0.090), (0.130, 0.0155, 0.1070), 0.002), "steel2", 0.001, "cut")]


def lazy_susan(fine):
    """What the table of the Lazy Susan stands in: the frame and the block with a slot for its rim, and a foot of brass."""
    return (frame(fine, SLOT) + block_below(fine, SLOT)).moved(-v(0, AXIS, -0.090)) + lazy_susan_foot(fine)


def lazy_susan_foot(fine):
    foot = [(-0.034, 0.0130), (-0.030, 0.0300), (-0.024, 0.0300), (-0.019, 0.0160), (-0.004, 0.0110), (0.012, 0.0150), (0.0185, 0.0300)]
    return lathe(foot, n(fine, 10, 40), "brass", smooth=50).moved((0, -AXIS, 0))


def lazy_susan_top(fine):
    """A serving table with a low rim, and the shells stand on it like glasses. It lies level and turns around y."""
    k = n(fine, 20, 72)
    low, top = -0.0105, 0.0020
    m = lathe([(low + 0.002, 0.0), (low, 0.050), (low, TABLE - 0.010), (low + 0.004, TABLE - 0.002)], k, "wood", smooth=35)
    m = m + lathe([(top, TABLE - 0.0050), (top, 0.068), (top, 0.0)], k, ["stave2", "wood"], smooth=35)
    # A ring of paler wood let into it, and the rim.
    m = m + lathe([(top + 0.0004, 0.0700), (top + 0.0009, 0.0690), (top + 0.0009, 0.0610), (top + 0.0004, 0.0600)], k, "brass", smooth=60)
    m = m + lathe([(low + 0.002, TABLE - 0.004), (low + 0.002, TABLE), (0.0055, TABLE), (0.0072, TABLE - 0.0015), (0.0072, TABLE - 0.0042), (0.0055, TABLE - 0.0055), (top, TABLE - 0.0055)], k, "brass", smooth=35)
    # What you turn it with.
    m = m + lathe([(top, 0.0140), (0.007, 0.0110), (0.012, 0.0055), (0.018, 0.0055), (0.023, 0.0100), (0.030, 0.0100), (0.035, 0.0)], n(fine, 8, 30), "brass", smooth=60)
    # In your hand only the shells that are left stand on it, so there they are a piece of their own: see view/susan.rs.
    for i in range(HOLES):
        a = i / HOLES * TAU
        c = (math.sin(a) * 0.0415, top, math.cos(a) * 0.0415)
        m = m + (lazy_susan_shell(fine).moved(c) if fine else lathe([(0.0004, 0.0136), (0.0008, 0.0128), (0.0008, 0.0)], 8, ["brass", "ink"], smooth=30).moved(c))
    return m


def lazy_susan_shell(fine):
    return lathe([(0.0, 0.0128), (0.0030, 0.0128), (0.0038, 0.0112), (0.0330, 0.0112), (0.0335, 0.0095), (0.0440, 0.0075), (0.0490, 0.0)], n(fine, 8, 26), ["brass"] * 4 + ["steel2", "steel2"], smooth=45)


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

def bone(a, b, r, fine, mat="bone", k=6):
    """One bone of a hand: thick at both ends."""
    a, b = v(*a), v(*b)
    f = [(0, 0.55), (0.10, 1.02), (0.24, 0.88), (0.50, 0.62), (0.78, 0.84), (0.91, 1.0), (1, 0.55)] if fine else [(0, 0.75), (0.16, 1.05), (0.50, 0.62), (0.86, 1.0), (1, 0.70)]
    if fine:
        # Round enough that fine.py leaves it as it is.
        q = np.linspace(0, 1, 22)
        f = list(zip(q, np.interp(q, *zip(*f))))
    return tube([a + (b - a) * t for t, _ in f], [r * q for _, q in f], n(fine, k, 21), mat, smooth=65)


def pin(c, r, half, fine, way=(1, 0, 0)):
    """A brass pin through a joint, with a head on both sides."""
    c, d = v(*c), v(*way) / np.linalg.norm(v(*way))
    m = tube([c - d * half, c + d * half], r * 0.62, n(fine, 5, 16), "brass", caps=False)
    for s in (-1, 1):
        e = c + d * half * s
        m = m + tube([e - d * s * r * 0.45, e + d * s * r * 0.15, e + d * s * r * 0.55], [r, r, r * 0.55], n(fine, 6, 18), "brass", smooth=45)
    return m


# The thumb, from the point it turns around: its joints, and how thick it is there.
THUMB = [v(0, 0.004, 0.004), v(0, 0.068, 0.036), v(0, 0.112, 0.036), v(0, 0.137, 0.006)]


def cold_thumb(fine):
    """The thumb of the hand below: it is the hammer. Three bones, each a piece of its own in your hand."""
    a, b, c, d = THUMB
    root = bone(a, b, 0.0140, fine, k=7) + pin(b, 0.0088, 0.0165, fine)
    mid = bone(b + (c - b) * 0.10, c, 0.0140, fine, k=7) + pin(c, 0.0080, 0.0150, fine)
    # The last one is flat and broad at its end, and it comes down on the shell.
    e = (d - c) / np.linalg.norm(d - c)
    q = c + e * 0.004
    tip = tube([q, q + e * 0.006, q + e * 0.018, q + e * 0.029, q + e * 0.037, q + e * 0.042], [0.0095, 0.0138, 0.0092, 0.0112, 0.0125, 0.0070], n(fine, 7, 20), "bone", smooth=65)
    if fine:
        return root + mid + tip
    return [("root", root), ("middle", mid), ("tip", tip)]


def cold_thumb_hand(fine):
    """Somebody's hand, from the right over the back of the frame. It never let go."""
    m = Mesh()
    f = lambda *p: v(*p) - PIVOT
    wrist = f(0.044, 0.064, 0.030)
    # From the first finger to the little one: the knuckle on top, and then down on the left.
    fingers = (
        [(0.034, 0.088, 0.004), (-0.020, 0.0985, -0.013), (-0.053, 0.080, -0.013), (-0.063, 0.044, -0.013), (-0.053, 0.016, -0.012)],
        [(0.036, 0.086, 0.014), (-0.018, 0.1000, 0.007), (-0.051, 0.082, 0.008), (-0.061, 0.045, 0.009), (-0.048, 0.013, 0.010)],
        [(0.038, 0.082, 0.024), (-0.014, 0.0960, 0.027), (-0.044, 0.077, 0.029), (-0.050, 0.043, 0.030), (-0.034, 0.015, 0.030)],
        [(0.038, 0.074, 0.034), (-0.010, 0.0800, 0.045), (-0.034, 0.063, 0.047), (-0.039, 0.036, 0.048), (-0.027, 0.013, 0.047)],
    )
    for i, p in enumerate(fingers):
        p = [f(*q) for q in p]
        for j, (a, b) in enumerate(zip(p, p[1:])):
            r = (0.0082, 0.0086, 0.0078, 0.0068)[j] * (0.90 if i == 3 else 1.0)
            m = m + bone(a, b, r, fine, k=5)
            if fine and 0 < j:
                m = m + knob(tuple(a), r * 0.95, "bone", True)
    # The small bones of the wrist, and what it was cut off with a clean stroke: a cap of brass.
    for d in ((0.0, 0.010, -0.018), (0.002, 0.006, -0.004), (-0.002, 0.002, 0.008), (0.006, -0.008, -0.010), (0.004, -0.010, 0.006)):
        m = m + knob(tuple(wrist + v(*d)), 0.0125, "bone", fine)
    end = wrist + v(0.022, -0.030, 0.034)
    way = end - wrist
    for d in (-1, 1):
        o = v(0.006, 0.004, -0.006) * d
        m = m + tube([wrist + o + way * 0.05, wrist + o + way * 0.5, end + o], [0.0105, 0.0085, 0.0100], n(fine, 5, 16), "bone", smooth=60)
    w = way / np.linalg.norm(way)
    return m + tube([end - w * 0.014, end - w * 0.011, end + w * 0.004, end + w * 0.009], [0.0185, 0.0215, 0.0215, 0.0150], n(fine, 9, 32), "brass", smooth=40)


def dead_eye(fine):
    """A spyglass from the first row of a theatre, where the hammer and the top of the gun were. It has lids, and it looks at you."""
    k = n(fine, 12, 48)
    y = 0.094
    m = turned([(-0.160, 0.0), (-0.172, 0.0295), (-0.180, 0.0310), (-0.183, 0.0355), (-0.176, 0.0370), (-0.166, 0.0355), (-0.156, 0.0290), (-0.118, 0.0265), (-0.114, 0.0290), (-0.104, 0.0290), (-0.100, 0.0262)], k, ["ribbon", "ink"] + ["brass"] * 8, (0, y, 0), 40)
    m = m + turned([(-0.101, 0.0252), (-0.046, 0.0252)], k, "leather2", (0, y, 0), 50)
    m = m + turned([(-0.047, 0.0262), (-0.043, 0.0290), (-0.034, 0.0290), (-0.031, 0.0215), (-0.006, 0.0215), (-0.004, 0.0240), (0.004, 0.0240), (0.006, 0.0185), (0.020, 0.0185), (0.024, 0.0230), (0.030, 0.0265), (0.034, 0.0265), (0.034, 0.0215)], k, "brass", (0, y, 0), 40)
    # The glass eye in the end, and two lids that are half shut over it.
    c = v(0, y, 0.030)
    g = n(fine, 9, 26)
    m = m + turned([(0.030, 0.0218), (0.040, 0.0175), (0.0455, 0.0100)], k, "white", (0, y, 0), 80) + turned([(0.0455, 0.0100), (0.0475, 0.0052)], k, "ribbon", (0, y, 0), 80) + turned([(0.0475, 0.0052), (0.0485, 0.0)], k, "ink", (0, y, 0), 80)
    for s in (1, -1):
        def lid(u, w, r=0.0268):
            # From the hinge line at the sides, up to where the lid stops. The lower one is shut less.
            a = (u - 0.5) * math.pi
            h = math.radians((92 - w * 64) if s > 0 else (92 - w * 46))
            return tuple(c + v(math.sin(a) * r, s * math.cos(a) * math.sin(h) * r, max(math.cos(a) * math.cos(h) * r * 1.04, 0.0)))
        out = sheet(lid, g, n(fine, 3, 9), "brass", smooth=70)
        if (np.cross(out.pos[out.tri[g, 1]] - out.pos[out.tri[g, 0]], out.pos[out.tri[g, 2]] - out.pos[out.tri[g, 0]]) @ (out.pos[out.tri[g]].mean(0) - c)) < 0:
            out.tri = out.tri[:, ::-1]
        back = Mesh(c + (out.pos - c) * 0.95, out.tri[:, ::-1], "trimmed", 70)
        m = m + out + back + tube([v(*lid(q, 1.0, 0.0265)) for q in np.linspace(0.02, 0.98, n(fine, 8, 24))], 0.0021, n(fine, 4, 9), "trimmed", smooth=70)
    m = m + pin(c, 0.0062, 0.0285, fine)
    # The arm that carries it: out of the slot of the hammer, and ahead below it.
    p = curve([(0, -0.034, 0.000), (0, 0.044, 0.010), (0, 0.062, -0.004), (0, 0.0655, -0.050), (0, 0.0650, -0.112)], n(fine, 3, 9))
    m = m + tube(p, [0.0098] * len(p), n(fine, 6, 18), "steel", flat=0.72, smooth=55)
    for z in (-0.109, -0.0385):
        m = m + turned([(z + 0.0060, 0.0285), (z + 0.0050, 0.0312), (z - 0.0050, 0.0312), (z - 0.0060, 0.0285)], k, "steel2", (0, y, 0), 35) + block((0, y - 0.029, z), (0.016, 0.010, 0.012), "steel2", None, 0.002)
    return m


def echo(fine):
    """A second gun, smaller and of bone, that grew out of the first one. It is a little askew, and always a little late."""
    k = n(fine, 8, 34)
    # In its own space: the bore along -z at y = 0.016, and the cylinder around the origin.
    m = Mesh()
    r, up = 0.0265, 0.0165
    rows = n(fine, 5, 18)

    def drum_(u, w):
        a = u * TAU
        deep = 0.0050 * max(0.0, math.cos(a * 6 + math.pi)) ** 1.4 * min(max((w - 0.22) * 7, 0), 1)
        q = r - deep - max(0.0, 0.003 - min(w, 1 - w) * 0.050)
        return tuple(around(a, q, 0.022 - 0.050 * w))
    m = m + outward(sheet(drum_, 6 * n(fine, 3, 12), rows, "bone", wrap=True, smooth=45), "z")
    for z, s in ((0.022, 1), (-0.028, -1)):
        m = m + turned([(z, r - 0.003), (z + s * 0.001, 0.0)], n(fine, 18, 40), "bone")
    for i in range(6):
        c = around(i / 6 * TAU, up)
        m = m + turned([(-0.0288, 0.0), (-0.0294, 0.0062), (-0.0286, 0.0068)], n(fine, 6, 18), "ink", tuple(c)) + turned([(0.0225, 0.0068), (0.0252, 0.0062), (0.0256, 0.0)], n(fine, 6, 18), "brass", tuple(c))
    # The barrel, eight sides, with a tooth.
    pts = lambda z, q: [v(math.cos((i + 0.5) / 8 * TAU) * q, up + math.sin((i + 0.5) / 8 * TAU) * q, z) for i in range(8)]
    m = m + hull(pts(-0.030, 0.0160) + pts(-0.052, 0.0150), "bone", 25) + hull(pts(-0.050, 0.0132) + pts(-0.110, 0.0118), "bone", 25)
    m = m + turned([(-0.104, 0.0115), (-0.106, 0.0152), (-0.117, 0.0152), (-0.119, 0.0135), (-0.119, 0.0072), (-0.095, 0.0065), (-0.094, 0.0)], k, ["brass"] * 4 + ["ink"] * 2, (0, up, 0))
    m = m + hull([v(-0.003, up + 0.012, -0.102), v(0.003, up + 0.012, -0.102), v(-0.003, up + 0.012, -0.116), v(0.003, up + 0.012, -0.116), v(0, up + 0.028, -0.112)], "tooth", 40)
    # Its frame has grown, nobody filed it: knobs where the bones meet.
    m = m + sculpt([
        (path([(0, -0.030, 0.030), (0, -0.0335, 0.0), (0, -0.0310, -0.030), (0, -0.010, -0.042)], [0.0110, 0.0072, 0.0072, 0.0100]), "bone", 0),
        (stick((0, -0.010, -0.042), (0, 0.016, -0.042), 0.0115, 0.0140), "bone", 0.006),
        (ball((0, 0.002, 0.036), (0.0215, 0.0270, 0.0125)), "bone", 0.006),
        (path([(0, -0.024, 0.038), (0.002, -0.042, 0.034), (0.004, -0.060, 0.026), (0.004, -0.078, 0.022)], [0.0165, 0.0115, 0.0110, 0.0175]), "bone", 0.008),
        (ball((-0.012, -0.030, 0.040), 0.0095), "bone", 0.008), (ball((0.013, -0.036, 0.034), 0.0080), "bone", 0.008),
    ], n(fine, 0.0045, 0.0017), n(fine, 230, 2600), smooth=60)
    # And its own small hammer.
    p = curve([(0, 0.022, 0.040), (0, 0.038, 0.048), (0, 0.047, 0.042), (0, 0.044, 0.032)], n(fine, 2, 7))
    m = m + tube(p, list(np.linspace(0.0062, 0.0042, len(p))), n(fine, 5, 14), "bone", smooth=60) + tube(curve([(0, 0.044, 0.044), (0, 0.053, 0.056), (0, 0.052, 0.066)], n(fine, 2, 7)), n(fine, 0.0048, 0.0046), n(fine, 5, 12), "bone", flat=0.6, smooth=60)
    if fine:
        for q in ([(-0.0215, 0.012, 0.036), (-0.0205, 0.002, 0.041), (-0.0212, -0.006, 0.035)], [(0.0212, 0.014, 0.034), (0.0205, 0.004, 0.040), (0.0165, -0.012, 0.043)]):
            m = m + tube(curve(q, 6), 0.0006, 5, "ink", smooth=70)
    m = m.moved(ECHO, turn(x=3, y=9, z=13))
    # Its roots: out of the slot where the hammer was, and down both sides of the frame.
    f = lambda *p: v(*p) - PIVOT
    top = f(0.008, 0.094, 0.018)
    m = m + sculpt([
        (path([f(0.012, 0.106, 0.016), top, f(0, 0.062, 0.018), f(0, 0.000, 0.022)], [0.0125, 0.0165, 0.0135, 0.0110]), "bone", 0),
        *[(path([top, f(d * 0.030, 0.082, 0.012 + z), f(d * 0.049, 0.056, 0.002 + z), f(d * 0.050, 0.026, 0.000 + z), f(d * 0.040, 0.002, 0.004 + z)], [0.0130, 0.0095, 0.0080, 0.0062, 0.0035]), "bone", 0.008) for d, z in ((-1, 0.0), (1, 0.002))],
        *[(path([top, f(d * 0.018, 0.078, 0.034), f(d * 0.026, 0.050, 0.044), f(d * 0.0235, 0.024, 0.052)], [0.0120, 0.0090, 0.0072, 0.0035]), "bone", 0.008) for d in (-1, 1)],
        (path([top, f(0.004, 0.072, 0.042), f(-0.002, 0.044, 0.064), f(0.002, 0.026, 0.068)], [0.0120, 0.0090, 0.0070, 0.0035]), "bone", 0.008),
    ], n(fine, 0.0045, 0.0018), n(fine, 300, 2600), smooth=60)
    return m


ECHO = v(-0.004, 0.102, -0.020)
RAYS = 6
SUN = 0.0520


def high_noon(fine):
    """Half a sun behind the cylinder, like a crown: six long rays. In your hand every ray is a piece of its own."""
    c = v(0, 0.004, -0.004)
    k = n(fine, 12, 44)
    arc = lambda q: math.radians(-90 + 180 * q)
    at = lambda q, r, z: c + around(arc(q), r, z)
    # The half disc it comes from, thick in the middle, with a rim. It takes the back of the frame between its hands.
    m = Mesh()
    for s in (1, -1):
        d = sheet(lambda u, w: tuple(at(u, SUN - SUN * w, s * (0.0045 + 0.0140 * math.sin(w * math.pi / 2)) + 0.026)), k, n(fine, 2, 8), "trimmed", smooth=60)
        if (np.cross(d.pos[d.tri[0, 1]] - d.pos[d.tri[0, 0]], d.pos[d.tri[0, 2]] - d.pos[d.tri[0, 0]]))[2] * s < 0:
            d.tri = d.tri[:, ::-1]
        m = m + d
    m = m + tube([at(q, SUN, 0.026) for q in np.linspace(-0.02, 1.02, k + 1)], 0.0078, n(fine, 6, 14), "brass", smooth=60)
    for q in (-0.02, 1.02):
        m = m + knob(tuple(at(q, SUN, 0.026)), 0.0115, "brass", fine)
    # The teeth of a comb that isn't there any more: where your thumb pulls.
    rays = []
    for i in range(RAYS):
        a = arc((i + 0.5) / RAYS)
        o, t = around(a, 1.0), v(math.cos(a), -math.sin(a), 0)
        far = 0.134 if i in (0, RAYS - 1) else 0.148
        z = v(0, 0, 0.026)
        g = lambda r, x, h: c + z + o * r + t * x + v(0, 0, h)
        ray = Mesh()
        # A blade with a ridge on both sides, widest a third of the way out.
        ray = ray + hull([g(0.0540, -0.0070, 0), g(0.0540, 0.0070, 0), g(0.0820, -0.0135, 0), g(0.0820, 0.0135, 0), g(0.0580, 0, 0.0065), g(0.0580, 0, -0.0065), g(0.0850, 0, 0.0080), g(0.0850, 0, -0.0080), g(far, 0, 0)], "trimmed" if i % 2 else "brass", 18)
        ray = ray + knob(tuple(g(0.0570, 0, 0)), (0.0092, 0.0092, 0.0086), "brass", fine)
        rays.append((f"ray_{i}", ray))
    # The stem goes down into the slot of the hammer.
    m = m + tube([(0, 0.000, 0.002), (0, 0.030, 0.014), (0, 0.050, 0.020)], [0.0085, 0.0095, 0.0110], n(fine, 6, 18), "brass", smooth=50)
    # It is asleep on both sides until noon: two shut eyes, a nose and a mouth.
    j = n(fine, 5, 12)
    for s in (1, -1):
        f = lambda x, y, up=0.0: c + v(x, y, 0.026 + s * (0.0045 + 0.0140 * math.cos(min(1.0, math.hypot(x, y) / SUN) * math.pi / 2) + up))
        for d in (-1, 1):
            m = m + tube([f(d * 0.0185 + q * 0.0105, 0.0260 - 0.0060 * (1 - q * q), 0.0010) for q in np.linspace(-1, 1, j)], n(fine, 0.0021, 0.0015), n(fine, 4, 7), "ink", smooth=70)
            m = m + tube([f(d * 0.0185 + q * 0.0115, 0.0345 + 0.0030 * (1 - q * q), 0.0008) for q in np.linspace(-1, 1, j)], n(fine, 0.0030, 0.0026), n(fine, 4, 8), "trimmed", smooth=70)
        m = m + hull([f(0, 0.0290, 0.001), f(-0.0062, 0.0120, 0.0), f(0.0062, 0.0120, 0.0), f(0, 0.0130, 0.0085)], "trimmed", 40)
        m = m + tube([f(q * 0.0165, 0.0050 - 0.0040 * (1 - q * q), 0.0012) for q in np.linspace(-1, 1, j)], n(fine, 0.0024, 0.0017), n(fine, 4, 7), "ink", smooth=70)
    if fine:
        return m + sum((q for _, q in rays), Mesh())
    return [("sun", m), *rays]


# ---------- grip. From the middle of it ----------

HOLD = v(0, -0.080, 0.088)
# The end of it, and the way it goes there.
BUTT = v(0, -0.168, 0.130) - HOLD
DOWN = v(0, -0.83, 0.55)


# Where every grip starts: the ring of brass below the frame.
NECK = v(0, 0.004, 0.056) - HOLD


def socket(fine, r=0.0290, mat="brass"):
    """What holds a grip in the frame."""
    d = v(*GRIP[1]) - v(*GRIP[0])
    d = d / np.linalg.norm(d)
    return tube([NECK - d * 0.012, NECK - d * 0.004, NECK + d * 0.012, NECK + d * 0.016], [r * 0.9, r, r, r * 0.9], n(fine, 10, 36), mat, flat=1.16, smooth=40)


def twirl(fine):
    """One large ring of iron, wound with leather where you hold it. You spin it on a finger."""
    big = 0.0660
    c = v(0, -0.0480, 0.1250) - HOLD
    yaw = turn(y=24)
    front = c + v(0, 0, -big)
    at = lambda a, r=big: front + yaw @ (c + v(0, math.sin(a) * r, -math.cos(a) * r) - front)
    k = n(fine, 22, 76)
    m = tube([at(i / k * TAU) for i in range(k + 1)], 0.0112, n(fine, 7, 20), "steel2", caps=False, smooth=60)
    # The leather, thicker where your palm is, turn after turn.
    turns = n(fine, 9, 17)
    a0, a1 = math.radians(-88), math.radians(30)
    line = [at(q) for q in np.linspace(a0, a1, n(fine, 12, 50))]
    m = m + tube(line, [0.0165 + 0.0035 * math.sin(i / (len(line) - 1) * math.pi) for i in range(len(line))], n(fine, 8, 24), "leather2", smooth=60)
    for i in range(turns):
        t = (i + 0.5) / turns
        a = a0 + (a1 - a0) * t
        o, d = at(a), at(a + 0.02) - at(a - 0.02)
        d = d / np.linalg.norm(d)
        x = yaw @ v(1, 0, 0)
        y = np.cross(d, x)
        r = 0.0168 + 0.0035 * math.sin(t * math.pi)
        m = m + tube([o + (x * math.cos(q) + y * math.sin(q)) * r + d * 0.0026 * math.cos(q) for q in np.arange(n(fine, 8, 55)) / n(fine, 7, 54) * TAU], n(fine, 0.0030, 0.0019), n(fine, 3, 8), "leather", caps=False, smooth=70)
    for a in (a0, a1):
        d = at(a + 0.02) - at(a - 0.02)
        d = d / np.linalg.norm(d)
        m = m + tube([at(a) - d * 0.006, at(a) - d * 0.004, at(a) + d * 0.004, at(a) + d * 0.006], [0.0165, 0.0190, 0.0190, 0.0165], n(fine, 8, 26), "brass", smooth=40)
    # From the frame into the ring.
    top = at(math.radians(34), big + 0.002)
    m = m + socket(fine) + tube([NECK, NECK + (top - NECK) * 0.5, top], [0.0240, 0.0190, 0.0170], n(fine, 8, 26), "steel2", smooth=50)
    # Two short ribbons on the back of it.
    for i, (a, mat, l) in enumerate(((138, "red", 0.062), (158, "trimmed", 0.050))):
        a = math.radians(a)
        o = at(a)
        d = at(a + 0.02) - at(a - 0.02)
        d = d / np.linalg.norm(d)
        x = yaw @ v(1, 0, 0)
        y = np.cross(d, x)
        for e in (-0.0035, 0.0035):
            m = m + tube([o + (x * math.cos(q) + y * math.sin(q)) * 0.0130 + d * e for q in np.arange(n(fine, 8, 25)) / n(fine, 7, 24) * TAU], n(fine, 0.0036, 0.0030), n(fine, 3, 8), mat, caps=False, smooth=70)
        out = yaw @ v(-0.35 + 0.35 * i, 0.10, 1.0)
        w = v(0.25, 1.0, 0.1) * 0.0075
        q = [o + yaw @ v(0, 0, 0.010) + out * l * f + v(0.006 * math.sin(f * 6 + i * 2), 0.010 * math.sin(f * 5 + i) - 0.030 * f * f, 0) for f in np.linspace(0, 1, n(fine, 4, 12))]
        for j, (p0, p1) in enumerate(zip(q, q[1:])):
            m = m + hull([p + s * w * (0.6 if j == 0 and p is p0 else 1.0) + e for p in (p0, p1) for s in (-1, 1) for e in (v(0.0011, 0, 0), v(-0.0011, 0, 0))], mat, 50)
    return m


def hot_foot(fine):
    """A leg of the devil from the parade, the knee at the frame. It kicks back, with a split hoof."""
    f = lambda x, y, z: v((1 if fine else -1) * x, y, z) - HOLD
    hock, heel = f(0.0, -0.128, 0.112), f(0.0, -0.150, 0.122)
    # On the table it kicks back, in your hand out to the side, or the hoof would stand in front of the rest.
    foot, toe = (f(0.030, -0.072, 0.186), f(0.036, -0.030, 0.212)) if fine else (f(0.080, -0.056, 0.160), f(0.112, -0.020, 0.170))
    m = sculpt([
        # The knee, with its cap on top and behind.
        (ball(f(0, 0.004, 0.070), (0.0330, 0.0300, 0.0300), turn(x=25)), "red", 0),
        (ball(f(0, 0.022, 0.092), (0.0195, 0.0180, 0.0170)), "red", 0.005),
        (ball(f(0.021, 0.004, 0.090), (0.0135, 0.0170, 0.0135)), "red", 0.006), (ball(f(-0.021, 0.004, 0.090), (0.0135, 0.0170, 0.0135)), "red", 0.006),
        # The shin, with a calf that is all muscle, and thin above the heel.
        (path([f(0, -0.012, 0.078), f(0, -0.030, 0.082), f(0, -0.064, 0.088), f(0, -0.102, 0.098), hock], [0.0190, 0.0195, 0.0285, 0.0190, 0.0165]), "red", 0.010),
        (stick(hock, heel, 0.0165, 0.0095), "red", 0.008),
        (path([hock, (hock + foot) / 2 + v(0, -0.012, 0.004), foot], [0.0165, 0.0120, 0.0140]), "red", 0.008),
        (ball(foot, 0.0180), "red", 0.006),
    ], n(fine, 0.0055, 0.0022), n(fine, 420, 4200), smooth=60)
    # The hoof: two black halves with a gap, wider at the end.
    d = (toe - foot) / np.linalg.norm(toe - foot)
    side = np.cross(d, v(0, 0, 1.0) + v(0.4 if fine else -0.4, 0, 0))
    side = side / np.linalg.norm(side)
    u = np.cross(d, side)
    o = foot + d * 0.010
    for s in (-1, 1):
        g = lambda x, y, z: o + side * s * x + u * y + d * z
        m = m + hull([g(x, y, z) for z, x0, x1, y0, y1 in ((0.0, 0.0012, 0.0180, -0.0165, 0.0165), (0.044, 0.0050, 0.0270, -0.0200, 0.0240)) for x in (x0, x1) for y in (y0 + (0.006 if x == x1 else 0), y1 - (0.006 if x == x1 else 0))] + [g(0.010, 0.0275, 0.041)], "ink" if fine else "iron", 28)
    m = m + tube([o - d * 0.008, o - d * 0.005, o + d * 0.003, o + d * 0.006], [0.0185, 0.0218, 0.0222, 0.0185], n(fine, 9, 34), "brass", smooth=40)
    # Tufts at the heel, and a row of them down the back of the shin.
    r = np.random.default_rng(4)
    tufts = [(heel, v(0, -0.85, 0.35), n(fine, 5, 11), 0.034, 0.013), (foot + v(0, -0.012, -0.004), v(0, -0.9, 0.1), n(fine, 4, 9), 0.026, 0.012)]
    for c, out, many, l, wide in tufts:
        for i in range(many):
            x = (i / (many - 1) - 0.5) * 2
            e = c + v(x * wide, 0.004 * (1 - x * x), 0)
            h = out + v(x * 0.45, r.uniform(-0.1, 0.1), r.uniform(-0.25, 0.25))
            w = v(0.0062, 0, 0)
            m = m + hull([e - w, e + w, e + v(0, 0, 0.0085), e - v(0, 0, 0.0085), e + h * l * r.uniform(0.8, 1.15)], "hair", 40)
    return m + socket(fine, 0.0300)


# The doll that looks: the middle of its head, the way its face looks, and the middle of the eye.
HEAD = v(0, -0.0110, 0.1090) - HOLD
EYE = 0.0310


def looks(fine):
    """In your hand it looks back at you, on the table out to the side. The three ways of its face: right, up and out."""
    out = v(0.70, 0.42, 0.62) if fine else v(-0.20, 0.55, 0.80)
    out = out / np.linalg.norm(out)
    right = np.cross(v(0, 1, 0), out)
    right = right / np.linalg.norm(right)
    return np.column_stack([right, np.cross(out, right), out])


def glass_eye(fine):
    """The head of a doll, thrown back, on a long neck of porcelain. One eye, and it is far too large. The ball is a piece of its own."""
    to = looks(fine)
    f = lambda x, y, z: HEAD + to @ v(x, y, z)
    eye = f(0.0, 0.006, 0.0260)
    neck = [HEAD, v(0, -0.062, 0.088) - HOLD, v(0, -0.105, 0.098) - HOLD, v(0, -0.142, 0.114) - HOLD]
    end = v(0, -0.160, 0.124) - HOLD
    m = sculpt([
        (ball(HEAD, (0.0470, 0.0490, 0.0440), to), "white", 0),
        (ball(f(0, -0.0270, 0.0130), (0.0300, 0.0215, 0.0260), to), "white", 0.012),
        (ball(f(0, -0.0285, 0.0390), (0.0046, 0.0045, 0.0055), to), "white", 0.006),
        (path(neck, [0.0230, 0.0215, 0.0225, 0.0260]), "white", 0.012),
        (stick(neck[-1], end, 0.0270, 0.0340), "white", 0.010),
        (ball(eye, EYE * 1.03), "white", 0.0012, "cut"),
    ], n(fine, 0.0048, 0.0019), n(fine, 460, 6500), smooth=65)
    # The lids, cracks, and a brow that was painted on by a steady hand.
    k = n(fine, 14, 48)
    ringed = [eye + to @ v(math.cos(a) * EYE * 1.0, math.sin(a) * EYE * 0.98, 0.0060) for a in np.arange(k + 1) / k * TAU]
    m = m + tube(ringed, n(fine, 0.0042, 0.0036), n(fine, 5, 10), "white", caps=False, smooth=70)
    m = m + tube([eye + (q - eye) * 1.02 + to @ v(0, 0, 0.0044) for q in ringed], n(fine, 0.0024, 0.0018), n(fine, 4, 8), "ink", caps=False, smooth=70)
    on = lambda a, b, r=0.0004: HEAD + to @ (v(math.sin(a) * math.cos(b) * 0.0470, math.sin(b) * 0.0490, math.cos(a) * math.cos(b) * 0.0440) * (1 + r / 0.045))
    for q in ([(0.30, 0.80), (0.12, 1.02), (0.30, 1.20), (-0.10, 1.42)], [(0.30, 0.80), (0.55, 0.88), (0.80, 0.70), (1.10, 0.80)], [(-0.95, 0.10), (-1.15, -0.10), (-1.02, -0.32)]):
        m = m + tube([on(a, b) for a, b in q] if not fine else [on(*(np.array(q[i]) * (1 - t) + np.array(q[i + 1]) * t)) for i in range(len(q) - 1) for t in np.linspace(0, 1, 5)], n(fine, 0.0011, 0.0007), n(fine, 3, 5), "ink", caps=False)
    # Red cheeks and a mouth that is shut.
    j = n(fine, 9, 28)
    for d in (-1, 1):
        m = m + hull([on(d * 0.74 + math.cos(a) * 0.19 * q, -0.52 + math.sin(a) * 0.17 * q, h) for q, h in ((1.0, 0.0002), (0.8, 0.0016)) for a in np.arange(j) / j * TAU], "red", 60)
    for x in (-0.0048, 0.0048, 0.0):
        m = m + knob(tuple(f(x, -0.0365 if x else -0.0400, 0.0385 if x else 0.0370)), (0.0068, 0.0034, 0.0030), "red", fine)
    # Brass where it was broken once and put together again: below the head, and at the end.
    d = (v(*neck[1]) - v(*neck[0])) / np.linalg.norm(v(*neck[1]) - v(*neck[0]))
    o = neck[1] + v(0, 0.010, -0.002)
    m = m + tube([o - d * 0.005, o - d * 0.003, o + d * 0.003, o + d * 0.005], [0.0215, 0.0245, 0.0245, 0.0215], n(fine, 10, 36), "brass", smooth=40)
    w = (end - neck[-1]) / np.linalg.norm(end - neck[-1])
    m = m + tube([end - w * 0.004, end, end + w * 0.008, end + w * 0.011], [0.0335, 0.0365, 0.0365, 0.0290], n(fine, 11, 38), "brass", smooth=40)
    # The frame holds it by the back of its head.
    return m + tube([NECK - v(0, 0, 0.006), NECK + v(0, -0.002, 0.012), NECK + v(0, -0.004, 0.022)], [0.0290, 0.0320, 0.0290], n(fine, 10, 36), "brass", flat=1.05, smooth=45)


def glass_eye_ball(fine):
    """The eye alone, around its own middle. It looks to -z."""
    r = EYE
    k, rows = n(fine, 14, 56), n(fine, 10, 44)

    def paint(u, w):
        a = w * 180
        if a < 15: return "ink"
        if a < 36: return "bottle" if fine and int(u * 28) % 2 else "ribbon"
        if a < 41: return "ink"
        if fine and 41 < a < 84 and abs(math.sin(u * TAU * 3.5 + math.sin(a * 0.12) * 0.5)) < 0.035: return "red"
        return "white"
    m = sheet(lambda u, w: (math.sin(w * math.pi) * math.cos(u * TAU) * r, math.sin(w * math.pi) * math.sin(u * TAU) * r, -math.cos(w * math.pi) * r), k, rows, paint, wrap=True, smooth=80).turned_out((0, 0, 0))
    # A little glass stands out over the black.
    m = m + turned([(-r * 0.905, r * 0.42), (-r * 1.03, r * 0.24), (-r * 1.07, 0.0)], n(fine, 9, 32), ["ribbon", "ink"], smooth=80)
    # In your hand not much of it is seen, so its veins are few and thick.
    if not fine:
        for i in range(5):
            a = i / 5 * TAU + 0.4
            p = [v(math.sin(b) * math.cos(a + 0.10 * (-1) ** j), math.sin(b) * math.sin(a + 0.10 * (-1) ** j), -math.cos(b)) * r * 1.004 for j, b in enumerate((0.80, 1.05, 1.30))]
            m = m + tube(p, 0.0008, 3, "red", caps=False)
    return m


# Where the five cards come together, from the middle of the grip.
FAN = v(-0.006, -0.034, 0.148) - HOLD


def dead_mans_hand(fine):
    """What is left of somebody who held on. The arm is what you hold, and the hand still waits for its cards."""
    f = lambda *p: v(*p) - HOLD
    m = Mesh()
    # Two bones of the arm, bound with leather.
    low, high = f(0, -0.166, 0.128), f(0, -0.030, 0.076)
    mid = f(0, -0.098, 0.098)
    for d in (-1, 1):
        x = v(d * 0.0135, 0, 0)
        m = m + tube([low + x * 1.05, low + x * 0.95 + (mid - low) * 0.18, mid + x, high + x * 0.9 + (mid - high) * 0.18, high + x * 0.6], [0.0135, 0.0145, 0.0125, 0.0140, 0.0120], n(fine, 7, 24), "bone", smooth=60)
    turns = n(fine, 6, 13)
    for i in range(turns):
        t = 0.20 + 0.60 * i / (turns - 1)
        o = high + (low - high) * t + v(0, 0, -0.004 * math.sin(t * math.pi))
        q = [o + v(math.copysign(abs(math.cos(a)) ** 0.7, math.cos(a)) * 0.0275, 0.006 * math.sin(a), math.sin(a) * 0.0165) for a in np.arange(n(fine, 11, 49)) / n(fine, 10, 48) * TAU]
        m = m + tube(q, n(fine, 0.0072, 0.0046), n(fine, 4, 9), "leather2" if i % 2 else "leather", caps=False, smooth=70)
    d = (low - mid) / np.linalg.norm(low - mid)
    m = m + tube([low - d * 0.010, low - d * 0.006, low + d * 0.006, low + d * 0.010], [0.0285, 0.0315, 0.0315, 0.0270], n(fine, 11, 38), "brass", flat=0.80, smooth=40)
    # The wrist sits in the frame.
    m = m + socket(fine, 0.0275)
    for x, y, z in ((-0.012, -0.016, 0.078), (0.012, -0.016, 0.078), (0.0, -0.010, 0.088), (-0.017, -0.006, 0.090), (0.016, -0.006, 0.090)):
        m = m + knob(tuple(f(x, y, z)), 0.0120, "bone", fine)
    # The palm rises behind the cards on the side you see, and its fingers close in front of them, one over the other.
    x = 1 if fine else -1
    for i in range(4):
        y = 0.016 - i * 0.0165
        l = (0.90, 1.0, 0.96, 0.80)[i]
        p = [f(x * 0.012, y * 0.3 - 0.008, 0.092), f(x * 0.050, y + 0.010, 0.118), f(x * (0.074 - 0.003 * i), y + 0.004, 0.146), f(x * (0.074 - 0.034 * l), y - 0.006, 0.169), f(x * (0.074 - 0.058 * l), y - 0.014, 0.172)]
        for j, (a, b) in enumerate(zip(p, p[1:])):
            m = m + bone(a, b, (0.0082, 0.0088, 0.0078, 0.0070)[j], fine, k=5)
    # The thumb holds them from the other side.
    p = [f(-x * 0.012, -0.014, 0.094), f(-x * 0.040, -0.006, 0.112), f(-x * 0.046, -0.006, 0.150), f(-x * 0.026, -0.014, 0.170)]
    for j, (a, b) in enumerate(zip(p, p[1:])):
        m = m + bone(a, b, (0.0092, 0.0092, 0.0082)[j], fine, k=5)
    return m


def dead_mans_card(fine):
    """One card, standing on the origin, its face to +z. All five are the same one."""
    w, h, z = 0.0235, 0.0760, n(fine, 0.0009, 0.0006)
    c = [(-w, 0.004), (-w + 0.004, 0.0), (w - 0.004, 0.0), (w, 0.004), (w, h - 0.004), (w - 0.004, h), (-w + 0.004, h), (-w, h - 0.004)]
    m = hull([v(x, y, d * z) for x, y in c for d in (-1, 1)], "white", 25)
    s = 1.0
    face = lambda x, y, q=0.0004: v(x, y, z + q)
    # A spade in the middle, and one in two corners.
    for x, y, k, way in ((0, 0.036, 1.0, 1), (-0.0165, 0.066, 0.34, 1), (0.0165, 0.010, 0.34, -1)):
        g = lambda a, b: face(x + a * k * way, y + b * k * way)
        m = m + hull([g(-0.0125, -0.003), g(-0.0095, -0.0085), g(-0.003, -0.007), g(0.003, -0.007), g(0.0095, -0.0085), g(0.0125, -0.003), g(0, 0.0170), g(-0.0070, 0.0065), g(0.0070, 0.0065), g(0, 0) + v(0, 0, 0.0010)], "ink", 40)
        m = m + hull([g(-0.0050, -0.0160), g(0.0050, -0.0160), g(0, -0.004), g(0, -0.010) + v(0, 0, 0.0008)], "ink", 40)
    # A line around it, so that you can tell one from the next.
    e = 0.0022
    for x0, y0, x1, y1 in ((-w + e, 0.0028, -w + 2 * e, h - 0.0028), (w - 2 * e, 0.0028, w - e, h - 0.0028), (-w + e, h - 0.0050, w - e, h - 0.0028)):
        m = m + hull([face(x, y, q) for x in (x0, x1) for y in (y0, y1) for q in (0.0, 0.0005)], "red", 25)
    # The back is red, with a frame.
    back = lambda x, y, q=0.0004: v(x, y, -z - q)
    return m + hull([back(x, y) for x in (-w + 0.0035, w - 0.0035) for y in (0.0035, h - 0.0035)] + [back(0, h / 2, 0.0008)], "red", 40)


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
# Pieces of parts that the game can move by themselves.
PIECES = (lazy_susan_top, lazy_susan_shell, cold_thumb_hand, glass_eye_ball, dead_mans_card)
ALL = [f for l in PLACES.values() for f in l] + list(PIECES)


# On a card all pieces of a part are together.
def whole_table(_):
    return lazy_susan_foot(True) + lazy_susan_top(True)


def whole_thumb(_):
    return cold_thumb(True) + cold_thumb_hand(True)


def whole_doll(_):
    to = looks(True)
    # The ball looks to -z, and here to where the face looks.
    return glass_eye(True) + glass_eye_ball(True).moved(rot=to @ np.diag([-1.0, 1.0, -1.0])).moved(tuple(HEAD + to @ v(0, 0.006, 0.026)))


def whole_fan(_):
    m = dead_mans_hand(True)
    for i in range(-2, 3):
        m = m + dead_mans_card(True).moved((0.006 + 0.0032 * i, 0.078, 0.072 + 0.0014 * i), turn(y=62) @ turn(z=-19.0 * i))
    return m


def card(shape, mid, size, rot, name=None):
    def f():
        return shape(True).moved(-v(*mid)).moved(rot=rot, size=size)
    f.__name__ = name or shape.__name__
    return f


# On a card you look along +z, with +x to the left.
CARDS = [
    card(seventh_chamber, (0, 0, 0), 9.0, turn(x=-24, y=0) @ turn(y=138)), card(whole_table, (0, -0.006, 0), 6.6, turn(x=-22) @ turn(y=138), "lazy_susan"), card(merry_go_round, (0, 0, -0.012), 7.4, turn(x=62, z=0) @ turn(y=0)),
    card(long_nose, (0, 0.005, -0.250), 3.3, turn(z=-24) @ turn(y=78)), card(trick_shot, (0, 0.008, -0.175), 4.4, turn(z=-20) @ turn(y=84)), card(needles_eye, (0, -0.010, -0.310), 2.9, turn(z=-26) @ turn(y=80)),
    card(whole_thumb, (0, 0.062, 0.014), 7.2, turn(x=-8) @ turn(y=104), "cold_thumb"), card(dead_eye, (0, 0.066, -0.066), 5.4, turn(x=-6) @ turn(y=132)), card(echo, (0, 0.066, -0.020), 5.6, turn(y=70)), card(high_noon, (0, 0.066, 0.022), 5.4, turn(y=196)),
    card(twirl, (0, 0.034, 0.045), 5.8, turn(y=76)), card(hot_foot, (0.010, 0.012, 0.048), 5.4, turn(y=78)), card(whole_doll, (0, 0.010, 0.014), 5.4, turn(y=116), "glass_eye"), card(whole_fan, (0, 0.030, 0.040), 5.0, turn(y=84), "dead_mans_hand"),
]
