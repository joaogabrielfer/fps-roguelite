"""Weapon parts as they sit on the weapon. Each function makes one part twice: light for your hand (build.py) and fine
for the weapon that lies in front of you (fine.py). data/mounts.toml says where it goes.

The weapon points to -z and y is up, as in your hand. The origin is the place the part belongs to: the end of the
barrels, the middle of the fore-end, the end of the cord and so on.
"""
import math
import random

import numpy as np
import seconds
from build import TAU
from shapes import *
from things import LAID_END, LAID_MID, braid, laid_line, pip

# True while fine.py is at work.
FINE = False


def many(light, fine):
    return fine if FINE else light


def side():
    """Which side something sticks out to: in your hand the left is what you see, on the table the right."""
    return 1 if FINE else -1


def ahead(rings, n, mat, at=(0, 0, 0), smooth=45):
    """Something turned, along the barrel. Rings of (z, radius)."""
    return lathe(rings, n, mat, "z", smooth).moved(at)


def ring(c, r, thick, n, mat, k=6, flat=1.0, wave=0.0):
    return tube([v(*c) + v(math.cos(a) * r, math.sin(a) * r * flat, 0) for a in np.arange(n + 1) / n * TAU], thick, k, mat, caps=False, smooth=60)


def knob(c, r, mat):
    if FINE:
        return pip(c, r, mat)
    r = v(*([r] * 3 if np.isscalar(r) else r))
    return hull([v(*c) + v(*d) * r for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1), (.6, .6, .5), (-.6, .6, .5), (.6, -.6, .5), (-.6, -.6, .5), (.6, .6, -.5), (-.6, .6, -.5), (.6, -.6, -.5), (-.6, -.6, -.5))], mat, 60)


def flame(base, out, back, wide, mat):
    """A flame cut out of tin. `out` is away from the barrel, `back` where its tip points."""
    base, out, back = v(*base), v(*out), v(*back)
    w = np.cross(out, v(0, 0, 1.0)) * 0.006
    m = Mesh()
    for s, l in ((0.0, 1.0), (0.55, 0.62)):
        o = base + v(0, 0, 1) * wide * s
        m = m + hull([o - v(0, 0, wide * 0.5) - w, o - v(0, 0, wide * 0.5) + w, o + v(0, 0, wide * 0.5) - w, o + v(0, 0, wide * 0.5) + w, o + out * 0.045 * l - v(0, 0, wide * 0.45) + w, o + out * 0.045 * l - v(0, 0, wide * 0.45) - w, o + (out * 0.105 + back) * l], mat, 25)
    return m


# ---------- shotgun: muzzle ----------

def kickback():
    n = many(12, 40)
    m = ahead([(0.055, 0.062), (0.050, 0.082), (0.020, 0.086), (0.015, 0.078), (-0.150, 0.078), (-0.152, 0.092), (-0.180, 0.094), (-0.190, 0.084), (-0.188, 0.062), (-0.09, 0.058), (-0.088, 0.0)], n, ["brass"] * 3 + ["steel2"] + ["brass"] * 4 + ["ink", "ink"], smooth=35)
    for i in range(3):
        z = -0.020 - i * 0.045
        for a in (0, 90, 180):
            t = math.radians(a)
            m = m + block(v(math.cos(t), math.sin(t), 0) * 0.0775 + v(0, 0, z), (0.010, 0.062, 0.020), "ember", turn(z=a), 0.003)
            if FINE:
                m = m + block(v(math.cos(t), math.sin(t), 0) * 0.0770 + v(0, 0, z), (0.010, 0.074, 0.030), "steel", turn(z=a), 0.003)
    for i, a in enumerate((-18, 28, 62, 118, 152, 198)):
        t = math.radians(a)
        o = v(math.cos(t), math.sin(t), 0)
        m = m + flame(o * 0.080 + v(0, 0, -0.150), o, (0, 0, 0.13 + 0.04 * (i % 2)), 0.060, "trimmed" if i % 2 else "red")
    return m


def reverse_choke():
    """A grapnel from a fishing boat: four hooks that open around the muzzle and bend back, and the rope it hung from."""
    n = many(12, 48)
    m = ahead([(0.062, 0.070), (0.058, 0.082), (0.044, 0.084), (0.040, 0.078), (-0.020, 0.078), (-0.024, 0.088), (-0.044, 0.088), (-0.050, 0.080), (-0.050, 0.070)], n, ["brass"] * 3 + ["steel"] * 2 + ["steel2"] * 4, smooth=35)
    for i in range(4):
        a = math.radians(45 + 90 * i)
        out, t = v(math.cos(a), math.sin(a), 0), v(-math.sin(a), math.cos(a), 0)
        at = lambda r, z: out * r + v(0, 0, z)
        line = curve([at(0.076, 0.010), at(0.082, -0.060), at(0.104, -0.124), at(0.150, -0.146), at(0.188, -0.112), at(0.196, -0.056)], many(2, 8))
        m = m + tube(line, list(np.linspace(0.0165, 0.0100, len(line))), many(6, 18), "steel", flat=1.25, smooth=60)
        # The flat end that bites, and its point.
        c = at(0.196, -0.062)
        m = m + hull([c + t * 0.030 + v(0, 0, 0.006), c - t * 0.030 + v(0, 0, 0.006), c + out * 0.008, c - out * 0.008, c + v(0, 0, -0.030), at(0.186, 0.022)], "steel2", 25)
        m = m + knob(at(0.090, -0.034), 0.0105, "brass")
    # The rope, wound around the barrels and tied off below.
    turns = 4
    k = many(9, 36)
    rope = [v(math.sin(q) * 0.080, math.cos(q) * 0.064, 0.078 + q / TAU * 0.0215) for q in np.arange(turns * k + 1) / k * TAU]
    m = m + tube(rope, 0.0125, many(5, 12), "rope", smooth=60)
    s = side()
    end = v(s * 0.040, -0.062, 0.150)
    m = m + tube(curve([end, end + v(s * 0.024, -0.030, 0.010), end + v(s * 0.014, -0.078, 0.018), end + v(s * 0.030, -0.118, 0.010)], many(2, 7)), 0.0105, many(5, 12), "rope", smooth=60) + knob(end + v(s * 0.018, -0.060, 0.016), 0.0190, "rope")
    return m


def brass_horn():
    n = many(16, 56)
    m = ahead([(0.060, 0.066), (0.056, 0.080), (0.036, 0.082), (0.030, 0.076), (0.000, 0.074), (-0.040, 0.058), (-0.100, 0.056), (-0.150, 0.068), (-0.190, 0.092), (-0.222, 0.128), (-0.240, 0.168), (-0.246, 0.180), (-0.244, 0.187), (-0.250, 0.184),
               (-0.242, 0.170), (-0.231, 0.130), (-0.202, 0.090), (-0.160, 0.060), (-0.100, 0.040), (-0.099, 0.0)], n, ["trimmed"] * 3 + ["brass"] * 7 + ["trimmed"] * 4 + ["brass", "brass", "leather2", "ink", "ink"], smooth=60)
    for z in (-0.052, -0.092):
        m = m + ahead([(z + 0.007, 0.056), (z + 0.004, 0.064), (z - 0.004, 0.064), (z - 0.007, 0.056)], n, "trimmed", smooth=40)
    # Three valves on top, and the bow under them.
    for i in range(3):
        z = 0.022 - i * 0.036
        m = m + tube([(0, 0.050, z), (0, 0.112, z)], 0.0145, many(6, 20), "brass") + tube([(0, 0.112, z), (0, 0.128 + 0.006 * (i == 1), z)], 0.006, many(4, 12), "steel") + tube([(0, 0.126 + 0.006 * (i == 1), z), (0, 0.136 + 0.006 * (i == 1), z)], 0.0145, many(6, 20), "white")
    s = side()
    m = m + tube(curve([(s * 0.060, 0.020, -0.100), (s * 0.094, 0.014, -0.060), (s * 0.102, 0.004, 0.020), (s * 0.100, -0.030, 0.060), (s * 0.092, -0.058, 0.020), (s * 0.070, -0.040, -0.060), (s * 0.048, -0.030, -0.095)], many(2, 7)), 0.0110, many(5, 14), "brass", smooth=70)
    return m


# ---------- shotgun: barrel. From the middle of the barrels ----------

def long_tom():
    n = many(8, 40)
    m = ahead([(-0.250, 0.060), (-0.255, 0.082), (-0.300, 0.082), (-0.350, 0.062)], many(10, 40), "brass", smooth=35)
    m = m + ahead([(-0.34, 0.056), (-0.86, 0.046)], n, "steel", smooth=many(20, 50))
    for z in (-0.40, -0.55, -0.70):
        r = 0.056 + (z + 0.34) * 0.019
        m = m + ahead([(z + 0.014, r), (z + 0.011, r + 0.010), (z - 0.011, r + 0.010), (z - 0.014, r)], n, "brass", smooth=30)
    m = m + ahead([(-0.835, 0.045), (-0.838, 0.066), (-0.868, 0.068), (-0.872, 0.060), (-0.870, 0.034), (-0.80, 0.032), (-0.798, 0.0)], many(10, 40), ["brass"] * 4 + ["ink"] * 2, smooth=35)
    # A rod under it, held by two feet, and a big tooth to aim with.
    m = m + tube([(0, -0.072, -0.28), (0, -0.066, -0.79)], 0.013, many(5, 16), "wood") + tube([(0, -0.066, -0.79), (0, -0.066, -0.82)], 0.018, many(5, 16), "bone")
    for z in (-0.40, -0.70):
        m = m + block((0, -0.058, z), (0.018, 0.030, 0.026), "brass", bevel=0.003)
    m = m + hull([v(-0.010, 0.060, -0.835), v(0.010, 0.060, -0.835), v(-0.010, 0.060, -0.870), v(0.010, 0.060, -0.870), v(0, 0.104, -0.862)], "tooth", 40)
    if FINE:
        for a in (30, 90, 150, 210, 330):
            t = math.radians(a)
            m = m + tube([v(math.cos(t), math.sin(t), 0) * (0.0555 + (z + 0.34) * 0.019) + v(0, 0, z) for z in np.linspace(-0.42, -0.68, 14)], 0.0013, 5, "trim", smooth=70)
        for i in range(5):
            m = m + ring((0, 0, -0.60 - i * 0.008), 0.0518, 0.0040, 32, "red", 7)
    else:
        m = m + ahead([(-0.60, 0.050), (-0.602, 0.056), (-0.638, 0.056), (-0.64, 0.050)], 8, "red", smooth=30)
    return m


def both_barrels():
    n = many(10, 40)
    m = Mesh()
    for d in (-1, 1):
        m = m + ahead([(0.375, 0.0), (0.374, 0.026), (0.368, 0.0405), (0.340, 0.0405), (0.336, 0.0350), (-0.10, 0.0330), (-0.322, 0.0315), (-0.324, 0.0370), (-0.350, 0.0370), (-0.351, 0.0265), (-0.30, 0.0250), (-0.299, 0.0)], n, ["red", "brass", "brass", "brass", "steel", "steel", "brass", "brass", "brass", "ink", "ink"], (d * 0.0345, 0.070, 0), smooth=35)
        # The back of a shell in each.
        m = m + ahead([(0.384, 0.0), (0.383, 0.011), (0.372, 0.012)], many(6, 20), "brass", (d * 0.0345, 0.070, 0))
    m = m + block((0, 0.100, 0.0), (0.016, 0.012, 0.68), "steel2", bevel=0.003) + knob((0, 0.116, -0.325), (0.006, 0.014, 0.010), "tooth")
    # Three belts around all four.
    for z, w in ((0.250, 0.036), (0.010, 0.030), (-0.265, 0.036)):
        q = [(-0.078, -0.020), (-0.060, -0.041), (0.060, -0.041), (0.078, -0.020), (0.078, 0.090), (0.060, 0.111), (-0.060, 0.111), (-0.078, 0.090)]
        for i in range(8):
            a, b = v(*q[i], 0), v(*q[(i + 1) % 8], 0)
            o = v((b - a)[1], -(b - a)[0], 0)
            o = o / np.linalg.norm(o) * 0.005
            m = m + hull([p + e + v(0, 0, z + f) for p in (a, b) for e in (o, -o) for f in (-w / 2, w / 2)], "leather2", 25)
        s = side()
        m = m + block((s * 0.084, 0.035, z), (0.010, 0.046, w * 0.8), "brass", bevel=0.003) + block((s * 0.087, 0.035, z), (0.010, 0.026, w * 0.35), "ink", bevel=0.001)
    return m


# ---------- shotgun: trigger. From the middle of the body ----------

def loose_screw():
    p = curve([(0, -0.030, 0), (0.0, 0.040, 0), (0.010, 0.085, 0), (0.016, 0.135, 0)], many(2, 8))
    m = tube(p, 0.0170, many(7, 22), "steel", smooth=50)
    n_ = many(40, 180)
    q = []
    for j in range(n_):
        f = j / (n_ - 1) * (len(p) - 1.001)
        i = int(f)
        a = j / (n_ - 1) * 6 * TAU
        q.append(p[i] + (p[i + 1] - p[i]) * (f - i) + v(math.cos(a), 0, math.sin(a)) * 0.0215)
    m = m + tube(q, 0.0065, many(3, 8), "bone", smooth=60)
    h = lathe([(0.130, 0.020), (0.136, 0.046), (0.150, 0.056), (0.166, 0.050), (0.174, 0.030), (0.175, 0.0)], many(10, 40), "steel", smooth=40)
    h = h + block((0, 0.171, 0), (0.104, 0.012, 0.016), "ink", turn(y=32), 0.001) + tube([v(math.cos(a) * 0.0555, 0.151, math.sin(a) * 0.0555) for a in np.arange(many(11, 41)) / many(10, 40) * TAU], 0.0045, many(3, 8), "red", caps=False)
    return m + h.moved((0.004, 0, 0), turn(z=-7))


def hair_trigger():
    m = Mesh()
    r = random.Random(5)
    # Wound around the body, then down the side as a plait with a bow.
    for i in range(many(4, 9)):
        z = -0.045 + i * many(0.016, 0.0070)
        k = many(12, 40)
        w = many(0.0095, 0.0050)
        loop = []
        for a in np.arange(k + 1) / k * TAU:
            c, s = math.cos(a), math.sin(a)
            e = (abs(c) ** 5 + abs(s) ** 5) ** (-1 / 5)
            loop.append(v(c * e * (0.056 + 0.002 * r.random()), 0.012 + s * e * (0.066 + 0.002 * r.random()), z + s * 0.010))
        m = m + tube(loop, w, many(4, 7), "hair", caps=False, smooth=70)
    s = side()
    line = np.array(curve([(s * 0.055, 0.074, -0.020), (s * 0.086, 0.060, -0.030), (s * 0.098, 0.000, -0.040), (s * 0.094, -0.080, -0.048), (s * 0.104, -0.150, -0.060)], many(4, 12)))
    k = len(line)
    m = m + braid(line, [0.0205 - 0.0085 * i / (k - 1) for i in range(k)], ["hair", "hair", "hair"], many(4, 8), many(1.0, 0.42))
    for i in range(many(4, 9)):
        e = line[-1]
        m = m + tube([tuple(q) for q in curve([e, e + v(r.uniform(-0.012, 0.012), -0.030, r.uniform(-0.010, 0.010)), e + v(r.uniform(-0.026, 0.026), -0.066, r.uniform(-0.022, 0.022))], many(1, 5))], [0.0052, 0.0044, 0.0008] if not FINE else list(np.linspace(0.0040, 0.0006, 11)), many(3, 6), "hair", smooth=70)
    for at, big in ((v(s * 0.066, 0.082, -0.022), 1.0), (line[-1] + v(s * 0.010, 0.006, 0), 0.62)):
        for d in (-1, 1):
            m = m + hull([at, at + v(s * 0.004, 0.030 * big, d * 0.052 * big), at + v(s * 0.004, -0.016 * big, d * 0.056 * big), at + v(s * 0.018 * big, 0.006 * big, d * 0.036 * big)], "red", 40)
            m = m + hull([at, at + v(s * 0.004, -0.060 * big, d * 0.026 * big), at + v(s * 0.004, -0.050 * big, d * 0.044 * big), at + v(s * 0.008, -0.02 * big, d * 0.012 * big)], "red", 40)
        m = m + knob(at + v(s * 0.006, 0, 0), 0.0115 * big, "red")
    return m


# ---------- shotgun: stock. From where it leaves the body ----------

def rose(at, r, out, mat="red"):
    out = v(*out)
    a = np.cross(out, v(0.2, 1, 0.1))
    a = a / np.linalg.norm(a)
    b = np.cross(out, a)
    m = knob(v(*at) + out * r * 0.35, r * 0.55, mat)
    for i in range(5):
        t = i / 5 * TAU
        d = a * math.cos(t) + b * math.sin(t)
        c = v(*at) + d * r * 0.62
        m = m + hull([c - d * r * 0.4, c + d * r * 0.5 + out * r * 0.2, c + np.cross(out, d) * r * 0.5 + out * r * 0.35, c - np.cross(out, d) * r * 0.5 + out * r * 0.35, c - out * r * 0.2], mat, 40)
    return m


def short_goodbye():
    """What is left of the stock: sawn off right behind your hand, badly, and tied up with rags."""
    p = curve([(0, 0.018, -0.006), (0, 0.004, 0.040), (0, -0.018, 0.090), (0, -0.036, 0.124)], 5)
    n = len(p)
    m = tube(p, [0.043 - 0.006 * math.sin(i / (n - 1) * math.pi) + 0.003 * i / (n - 1) for i in range(n)], many(10, 36), "wood", flat=1.12)
    end, d = p[-1], (p[-1] - p[-2]) / np.linalg.norm(p[-1] - p[-2])
    # The cut, pale and rough, with splinters.
    m = m + tube([end - d * 0.002, end + d * 0.004], [0.0425, 0.040], many(10, 36), "bone", flat=1.12)
    r = random.Random(5)
    for i in range(many(6, 14)):
        a = i / many(6, 14) * TAU + r.uniform(-0.2, 0.2)
        o = end + v(math.cos(a) * 0.034, math.sin(a) * 0.037, 0)
        w = v(-math.sin(a), math.cos(a), 0) * 0.007
        m = m + hull([o - w, o + w, o - w - d * 0.006, o + w - d * 0.006, o + d * r.uniform(0.012, 0.030) + v(math.cos(a), math.sin(a), 0) * 0.003], "bone" if i % 2 else "wood", 25)
    for i, z in enumerate((0.18, 0.30, 0.40)):
        c = p[int(z * (n - 1) * 1.6)]
        m = m + tube([c + v(math.cos(a) * 0.0435, math.sin(a) * 0.0485, math.sin(a) * 0.010 * (-1) ** i) for a in np.arange(many(13, 41)) / many(12, 40) * TAU], 0.0052, many(5, 10), ["red", "trim", "red"][i], caps=False)
    return m


def short_pot():
    """One barrel, as short and wide as a pot, with the ears a pot has. Swings open with the barrels."""
    n, c = many(16, 64), v(0, 0.036, 0)
    m = ahead([(-0.150, 0.046), (-0.150, 0.060), (-0.156, 0.068), (-0.190, 0.071), (-0.191, 0.079), (-0.216, 0.079), (-0.217, 0.072), (-0.290, 0.074), (-0.360, 0.083), (-0.395, 0.092), (-0.396, 0.101), (-0.424, 0.106), (-0.432, 0.103), (-0.432, 0.084), (-0.380, 0.074), (-0.200, 0.066), (-0.199, 0.0)],
              n, ["brass", "steel", "steel", "steel", "brass", "brass", "brass", "steel", "steel", "steel", "brass", "brass", "brass", "brass", "ink", "ink"], c, 40)
    # The hole at the back.
    m = m + ahead([(-0.1520, 0.0), (-0.1515, 0.0465)], many(12, 40), "ink", c, 40)
    for i in range(many(8, 12)):
        a = (i + 0.5) / many(8, 12) * TAU
        for z, q in ((-0.2035, 0.080), (-0.410, 0.104)):
            m = m + knob(c + v(math.cos(a) * q, math.sin(a) * q, z), 0.0062, "steel2")
    for s in (-1, 1):
        # The ears.
        e = [c + v(s * (0.074 + 0.040 * math.sin(t)), 0.006, -0.305 - 0.040 * math.cos(t)) for t in np.linspace(0.0, math.pi, many(7, 22))]
        m = m + tube(e, 0.0085, many(6, 14), "steel2")
        for z in (-0.265, -0.345):
            m = m + block(c + v(s * 0.077, 0.006, z), (0.014, 0.030, 0.022), "brass", bevel=0.003)
    # A tooth to aim with.
    m = m + knob(c + v(0, 0.114, -0.412), (0.007, 0.015, 0.011), "tooth")
    # Somebody waves goodbye: a handkerchief on the ear you see.
    s = side()
    o = c + v(s * 0.114, 0.004, -0.305)
    m = m + knob(o + v(0, -0.004, 0), (0.017, 0.015, 0.018), "white")
    for i, (dx, dz, l) in enumerate(((0.030, 0.034, 0.125), (0.018, -0.026, 0.100), (0.050, 0.004, 0.080))):
        q = [o + v(s * dx * t + s * 0.010 * math.sin(t * 5 + i), -l * t, dz * t) for t in np.linspace(0, 1, many(4, 9))]
        w = v(0.004, 0.0, 1.0)
        for k in range(len(q) - 1):
            f, g = 0.010 + 0.026 * k / (len(q) - 1), 0.010 + 0.026 * (k + 1) / (len(q) - 1)
            h = v(0.0022, 0, 0)
            m = m + hull([x + y for x in (q[k] - w * f, q[k] + w * f, q[k + 1] - w * g, q[k + 1] + w * g) for y in (h, -h)], "white", 60)
    return m


def short_shell():
    """As large as a can. You see its end when the gun is open."""
    return ahead([(-0.1480, 0.0), (-0.1480, 0.012), (-0.1500, 0.013), (-0.1500, 0.036), (-0.1470, 0.037), (-0.1470, 0.045), (-0.156, 0.0455)], many(12, 40), ["steel2", "brass", "brass", "red", "brass", "brass"], v(0, 0.036, 0), 40)


def spring(a, b, r, thick, turns, mat="steel"):
    a, b = v(*a), v(*b)
    d = b - a
    e = d / np.linalg.norm(d)
    x = np.cross(e, v(0.99, 0.1, 0.0))
    x = x / np.linalg.norm(x)
    y = np.cross(e, x)
    n = many(9, 26) * turns
    return tube([a + d * i / n + (x * math.cos(t) + y * math.sin(t)) * r for i, t in enumerate(np.arange(n + 1) / n * turns * TAU)], thick, many(4, 12), mat, smooth=60)


def ejector_seat():
    """No wood at all: a spring from a truck, as thick as your arm, with something to sit on at the end."""
    e = v(0, -0.100, 0.330)
    way = turn(x=17)
    m = tube([(0, 0.010, -0.010), e], 0.017, many(6, 20), "steel2") + spring((0, 0.000, 0.030), e, 0.066, 0.0150, 5)
    m = m + tube([(0, 0.008, -0.006), (0, -0.004, 0.030)], 0.066, many(9, 32), "brass")
    m = m + tube([e - way @ v(0, 0, 0.012), e + way @ v(0, 0, 0.006)], 0.076, many(10, 36), "brass")
    m = m + block(e + v(0, -0.002, 0.014), (0.094, 0.210, 0.020), "wood", way, 0.005)
    m = m + (sculpt([(box(e + v(0, -0.004, 0.044), (0.047, 0.102, 0.028), 0.024, way), "red", 0)], 0.004, 700) if FINE else block(e + v(0, -0.004, 0.044), (0.094, 0.204, 0.052), "red", way, 0.020))
    for y in (-0.062, 0.0, 0.062):
        m = m + knob(e + way @ v(0.0475, y, 0.034), 0.0080, "brass") + knob(e + way @ v(-0.0475, y, 0.034), 0.0080, "brass")
    return m


# ---------- shotgun: underside. From the middle of the wood that slides ----------

def rowel(r, points, thick):
    """The star of a spur, facing x."""
    m = tube([(-thick, 0, 0), (thick, 0, 0)], r * 0.46, many(9, 32), "brass") + tube([(-thick * 2.2, 0, 0), (thick * 2.2, 0, 0)], r * 0.13, many(5, 14), "steel2")
    for i in range(points):
        a = i / points * TAU
        d, t = v(0, math.sin(a), math.cos(a)), v(0, math.cos(a), -math.sin(a)) * r * 0.17
        m = m + hull([d * r * 0.38 - t, d * r * 0.38 + t, d * r, d * r * 0.42 + v(thick, 0, 0), d * r * 0.42 - v(thick, 0, 0)], "trimmed" if i % 2 else "brass", 20)
    return m


def spur():
    m = Mesh()
    # The heel that holds it, around the wood from below.
    u = curve([(-0.058, 0.040, 0.030), (-0.062, 0.0, -0.020), (-0.046, -0.050, -0.060), (0, -0.074, -0.074), (0.046, -0.050, -0.060), (0.062, 0.0, -0.020), (0.058, 0.040, 0.030)], many(2, 8))
    m = m + tube(u, 0.0125, many(5, 16), "steel", flat=1.7, smooth=60)
    for d in (-1, 1):
        m = m + knob((d * 0.060, 0.044, 0.034), 0.0165, "brass")
    if FINE:
        c = v(0.0, -0.150, -0.150)
        m = m + tube(curve([(0, -0.074, -0.070), (0, -0.104, -0.092), c + v(0, 0.020, 0.020)], 6), [0.016] * 8 + [0.013] * 5, 16, "steel", smooth=60)
        for d in (-1, 1):
            m = m + tube(curve([c + v(0, 0.030, 0.030), c + v(d * 0.016, 0.018, 0.018), c + v(d * 0.017, -0.004, -0.004)], 5), 0.0070, 10, "steel", smooth=60)
        return m + rowel(0.088, 12, 0.007).moved(c)
    return m + tube(curve([(-0.040, -0.060, -0.064), (-0.082, -0.070, -0.110), (-0.120, -0.058, -0.160)], 2), [0.016, 0.016, 0.014, 0.012, 0.011], 6, "steel")


def spur_wheel():
    """In your hand the wheel is a piece of its own, so that it can turn."""
    return rowel(0.100, 9, 0.009)


def skid_plate():
    n_, k = many(9, 40), many(4, 16)
    def f(u, w, low=0.0):
        z = 0.190 - u * 0.530
        toe = max(0.0, u - 0.62) / 0.38
        x = (w - 0.5) * 2
        wide = 0.108 * (1 - 0.30 * max(0.0, toe - 0.5) ** 1.5) * (0.80 + 0.20 * min(1, u * 5))
        return (x * wide, -0.088 + 0.120 * toe ** 1.9 + 0.020 * abs(x) ** 2.2 - low, z + 0.030 * toe ** 3)
    paint = lambda u, w: "red" if (w < 0.13 or w > 0.87) else "steel"
    # The lower side faces the other way.
    low = sheet(lambda u, w: f(u, w, 0.012), n_, k, "steel2", smooth=40)
    low.tri = low.tri[:, ::-1]
    m = sheet(f, n_, k, paint, smooth=40) + low
    for w in (0.0, 1.0):
        m = m + tube([v(*f(u, w, 0.006)) for u in np.linspace(0, 1, n_ + 1)], 0.0100, many(4, 12), "steel", smooth=60)
    m = m + tube([v(*f(1.0, w, 0.006)) for w in np.linspace(0, 1, k + 1)], 0.0110, many(4, 12), "brass", smooth=60)
    for u in (0.10, 0.34, 0.58):
        for w in (0.20, 0.80):
            m = m + knob(v(*f(u, w)) + v(0, 0.004, 0), (0.0125, 0.0075, 0.0125), "brass")
    for z in (0.110, -0.090):
        for d in (-1, 1):
            m = m + tube([(d * 0.078, -0.072, z), (d * 0.050, 0.020, z)], 0.0100, many(4, 12), "steel2") + knob((d * 0.050, 0.022, z), 0.0135, "brass")
    if FINE:
        # Scratches, all one way.
        r = random.Random(3)
        for i in range(16):
            u, w = r.uniform(0.05, 0.7), r.uniform(0.2, 0.8)
            m = m + tube([v(*f(u + q * 0.10, w)) + v(0, -0.0125, 0) for q in (0, 0.5, 1)], 0.0010, 4, "bone")
    return m


# ---------- whip: handle. From the middle of your hand ----------

def riding_crop():
    end = many(-0.375, -0.235)
    on = lambda z: v(0.0, 0.004 - (z - 0.16) * 0.07, z)
    zs = np.linspace(0.20, end, many(8, 60))
    n = many(7, 24)
    m = tube([on(z) for z in zs], [0.0150 - 0.005 * i / (len(zs) - 1) for i in range(len(zs))], n, "ink" if not FINE else "leather", smooth=60)
    # Red thread wound over the grip, and a loop for the wrist.
    for i in range(many(4, 12)):
        z = many(-0.100 - i * 0.050, 0.090 - i * 0.0125)
        m = m + ring(on(z), 0.0165, many(0.0065, 0.0062), many(7, 26), "red", many(4, 8))
    m = m + tube([on(0.190), on(0.200), on(0.216), on(0.226)], [0.016, 0.024, 0.024, 0.014], many(8, 28), "brass", smooth=50)
    a = on(0.205)
    m = m + tube(curve([a, a + v(-0.030, -0.060, 0.020), a + v(-0.010, -0.120, 0.0), a + v(0.026, -0.070, -0.016), a], many(2, 8)), 0.0058, many(4, 9), "red", smooth=70)
    for z in (many(0.090, 0.140), end + 0.020):
        m = m + tube([on(z + 0.010), on(z + 0.006), on(z - 0.006), on(z - 0.010)], [0.016, 0.0205, 0.0205, 0.016], many(8, 28), "brass", smooth=50)
    # The flap that hits. Two pieces of leather, sewn together.
    e = on(end)
    out = [(0.012, 0.006), (0.040, -0.030), (0.047, -0.090), (0.040, -0.140), (0.018, -0.160), (-0.018, -0.160), (-0.040, -0.140), (-0.047, -0.090), (-0.040, -0.030), (-0.012, 0.006)]
    for grow, w, mat in ((1.0, 0.0065, "leather2"), (0.74, 0.0095, "red")):
        m = m + hull([e + v(d * w, y * grow, -0.077 + (z + 0.077) * grow) for y, z in out for d in (-1, 1)], mat, 25)
    if FINE:
        for i, (y, z) in enumerate(out):
            y1, z1 = out[(i + 1) % len(out)]
            for t in np.linspace(0, 1, 5)[:-1]:
                m = m + pip(e + v(0.0062, (y + (y1 - y) * t) * 0.88, -0.077 + (z + (z1 - z) * t + 0.077) * 0.88), (0.0020, 0.0022, 0.0034), "bone")
    return m


def spinning_top():
    """Threaded on the handle in front of your hand. The game turns it."""
    n = many(14, 56)
    rings = [(0.056, 0.020), (0.052, 0.036), (0.040, 0.038), (0.036, 0.030), (0.026, 0.058), (0.012, 0.086), (-0.004, 0.092), (-0.020, 0.086), (-0.042, 0.064), (-0.064, 0.044), (-0.086, 0.028), (-0.090, 0.034), (-0.104, 0.030), (-0.112, 0.020)]
    if FINE:
        m = ahead(rings, n, ["brass", "brass", "brass", "red", "white", "red", "ribbon", "white", "red", "trimmed", "brass", "steel", "steel"], smooth=45)
        for z, r in ((0.019, 0.0735), (-0.031, 0.0765), (-0.053, 0.0555)):
            m = m + ring((0, 0, z), r, 0.0036, 56, "trim", 7)
    else:
        # Painted in wedges, so that you see it turn.
        cols = ["red", "red", "white", "white", "ribbon", "ribbon", "trimmed"]
        m = outward(sheet(lambda u, w: (lambda q, a: (math.sin(a) * q[1], math.cos(a) * q[1], q[0]))(rings[int(round(w * 13))], u * TAU), n, 13, lambda u, w: "brass" if w * 13 < 3 or w * 13 > 10 else cols[int(u * n) % 7], wrap=True, smooth=45), "z")
    for i in range(many(6, 14)):
        a = i / many(6, 14) * TAU
        m = m + knob((math.cos(a) * 0.092, math.sin(a) * 0.092, -0.004), many(0.0095, 0.0070), "brass")
    return m


# ---------- whip: what is on the cord ----------

def bell():
    """Hangs along the cord from the origin, and down is -y."""
    if FINE:
        m = sculpt([(ball((0, -0.040, 0), 0.0260), "brass", 0), (box((0, -0.052, 0.020), (0.0150, 0.0026, 0.022)), "ink", 0, "cut"), (ball((-0.015, -0.052, 0.022), 0.0046), "ink", 0, "cut"), (ball((0.015, -0.052, 0.022), 0.0046), "ink", 0, "cut")], 0.0030, 420, smooth=60)
        m = m + tube([v(0, -0.040, 0) + v(math.cos(a), 0, math.sin(a)) * 0.0262 for a in np.arange(33) / 32 * TAU], 0.0022, 7, "trim", caps=False)
    else:
        m = lathe([(-0.010, 0.0), (-0.012, 0.012), (-0.026, 0.026), (-0.040, 0.030), (-0.054, 0.025), (-0.064, 0.012), (-0.066, 0.0)], 8, "brass", smooth=60) + block((0, -0.056, 0), (0.054, 0.007, 0.010), "ink")
    m = m + ring((0, -0.006, 0), 0.0100, 0.0032, many(6, 20), "brass", many(3, 7))
    for d in (-1, 1):
        m = m + hull([v(0, 0.004, 0), v(d * 0.032, 0.018, 0.004), v(d * 0.034, -0.008, 0.004), v(d * 0.018, 0.004, 0.012)], "red", 40)
    return m


def rope_handle():
    """The other end of a skipping rope. The cord comes in at the origin."""
    n = many(8, 30)
    return ahead([(0.006, 0.0), (0.005, 0.014), (-0.004, 0.021), (-0.012, 0.021), (-0.013, 0.017), (-0.030, 0.023), (-0.060, 0.019), (-0.085, 0.024), (-0.086, 0.028), (-0.100, 0.028), (-0.104, 0.018), (-0.105, 0.0)], n, ["brass"] * 4 + ["red"] * 3 + ["trimmed"] * 4, smooth=45)


# ---------- whip: tip. From the end of the cord, which goes on to -z ----------

def fish_hooks():
    m = knob((0, 0, 0), (0.016, 0.016, 0.022), "red")
    for i in range(3):
        a = math.radians(many(90, 105) + i * 120)
        p = curve([(0, 0, 0.010), (0.006, 0, -0.050), (0.020, 0, -0.105), (0.052, 0, -0.135), (0.086, 0, -0.112), (0.088, 0, -0.076)], many(2, 7))
        k = len(p)
        r = [0.0076] * (k - 3) + [0.0066, 0.0046, 0.0010]
        h = tube(p, r, many(5, 14), "steel", smooth=60) + hull([v(0.087, -0.003, -0.096), v(0.087, 0.003, -0.096), v(0.088, 0, -0.080), v(0.066, 0, -0.106), v(0.086, 0, -0.106)], "steel")
        m = m + h.moved((0, 0, 0), turn(z=math.degrees(a)))
        c = v(math.cos(a), math.sin(a), 0)
        m = m + tube([tuple(c * 0.012 + v(0, 0, -0.030)), tuple(c * 0.034 + v(0, 0, 0.004)), tuple(c * 0.052 + v(0, 0, 0.012))], [0.006, 0.005, 0.001], many(3, 6), "red")
    if FINE:
        for z in (-0.014, -0.022, -0.030):
            m = m + ring((0, 0, z), 0.0135, 0.0034, 24, "red", 7)
    return m


def needle():
    n = many(7, 28)
    m = ahead([(0.020, 0.0), (0.018, 0.010), (0.006, 0.0165), (-0.050, 0.0165), (-0.062, 0.0140), (-0.170, 0.0115), (-0.260, 0.0062), (-0.315, 0.0006)], n, "bone", smooth=60)
    m = m + block((0, 0, -0.022), (0.036, 0.0090, 0.040), "ink", None, 0.003)
    # Red thread through the eye, and around.
    m = m + tube(curve([(0, 0, 0.020), (0.024, 0.010, 0.0), (0.020, 0.0, -0.022), (-0.020, 0.0, -0.022), (-0.030, -0.016, -0.050), (-0.020, -0.044, -0.080), (-0.028, -0.074, -0.070)], many(2, 8)), 0.0046, many(4, 8), "red", smooth=70)
    for i in range(many(3, 8)):
        z = -0.072 - i * many(0.016, 0.0070)
        m = m + ring((0, 0, z), 0.0145, many(0.0060, 0.0036), many(6, 24), "red", many(3, 7))
    return m


def faster_than_sound():
    """A star of tin around a cracker. It faces the way it flies."""
    m = tube([(0, 0, 0.012), (0, 0, -0.012), (0, 0, -0.075), (0, 0, -0.080)], [0.014, 0.021, 0.021, 0.013], many(7, 28), "red", smooth=40)
    m = m + tube([(0, 0, -0.080), (0.006, 0.006, -0.105), (0.018, 0.004, -0.120)], [0.004, 0.0035, 0.003], many(3, 8), "white") + knob((0.020, 0.004, -0.124), 0.0085, "ember")
    for z in (-0.016, -0.068):
        m = m + ring((0, 0, z), 0.0215, 0.0042, many(7, 28), "trimmed", many(3, 7))
    k = many(10, 16)
    for i in range(k):
        a = i / k * TAU
        c, s = math.cos(a), math.sin(a)
        l = 0.112 if i % 2 else 0.070
        t = v(-s, c, 0) * (0.0150 if i % 2 else 0.0125)
        p = v(c, s, 0) * 0.020 + v(0, 0, -0.040)
        m = m + hull([p - t, p + t, p + v(0, 0, 0.008), p - v(0, 0, 0.008), v(c, s, 0) * l + v(0, 0, -0.030 + 0.018 * (i % 2))], "trimmed" if i % 2 else "red", 20)
    return m


# ---------- parts that bring another second attack, from seconds.py ----------

def flail_grip():
    return seconds.flail_grip(FINE)


def fishermans_reel():
    # In your hand the crank is a piece of its own, so that it can turn.
    return seconds.fishermans_reel(FINE, FINE)


def reel_crank():
    return seconds.reel_crank(FINE)


def wrecking_ball():
    return seconds.wrecking_ball(FINE)


def ball_and_chain():
    return seconds.shackle(FINE, FINE)


def coat_hook():
    return seconds.coat_hook(FINE)


def both_feet():
    return seconds.both_feet(FINE)


def stomp():
    return seconds.stomp(FINE)


# ---------- the candle in your other hand ----------

def candlestick():
    """What you hold a candle with. Up is +y and the plate is at 0.10."""
    n = many(9, 30)
    m = lathe([(-0.110, 0.0), (-0.108, 0.030), (-0.094, 0.034), (-0.084, 0.018), (-0.060, 0.021), (0.040, 0.019), (0.060, 0.030), (0.072, 0.020), (0.100, 0.024)], n, "brass", smooth=50)
    return m


# ---------- cords of the whip on the table ----------
# These lie exactly like the cord of things.laid_whip, and end where it ends.

def strung(p, r, mats, sides=6, step=0.42, thin=0.62):
    return braid(p, r, mats, sides, step, thin)


def drovers_cord():
    p = laid_line(0.232, 4.27, 0.034)
    t = np.linspace(0, 1, len(p))
    m = strung(p, 0.0235 * (1 - 0.70 * t ** 1.1), ["rope", "leather2", "rope", "rope"])
    # Tied with two belts, so the herd doesn't get it.
    for a in (0.35, 3.5):
        o = LAID_MID + v(math.cos(a) * 0.182, math.sin(a) * 0.148, 0.0)
        w = v(math.cos(a), math.sin(a) * 0.8, 0)
        for d in (-0.012, 0.0, 0.012):
            e = v(-w[1], w[0], 0) * d
            m = m + tube([tuple(o + e + w * math.cos(b) * 0.078 + v(0, 0, math.sin(b) * 0.056)) for b in np.linspace(0, TAU, 33)], 0.0078, 8, "leather", caps=False, smooth=70)
        m = m + block(o + v(0, 0, -0.062), (0.030, 0.036, 0.008), "brass", turn(z=math.degrees(a)), 0.003)
    return m


def skipping_rope():
    p = laid_line(turns=2.27)
    return strung(p, np.full(len(p), 0.0205), ["white", "white", "red"], 9, 0.36) + pip(p[-1], (0.020, 0.022, 0.022), "brass")


def bell_cord():
    p = laid_line(turns=2.27)
    t = np.linspace(0, 1, len(p))
    m = strung(p, 0.0185 * (1 - 0.55 * t), ["red", "leather2", "red", "leather"])
    for f, s in ((0.115, 0.9), (0.375, 1.25), (0.465, 1.35), (0.555, 1.15), (0.665, 1.3), (0.86, 1.2), (0.955, 0.95)):
        o = p[int(f * (len(p) - 1))]
        m = m + bell().moved(tuple(o + v(0, -0.004, -0.014)), turn(y=180, z=10 * math.sin(f * 40)), s * 1.35)
    return m


def three_tails():
    p = laid_line(turns=1.27)
    k = int(len(p) * 0.74)
    m = strung(p[:k], np.full(k, 0.0200), ["leather2", "leather", "leather2", "leather"])
    o, e = p[k - 1], LAID_END
    m = m + pip(o, (0.032, 0.036, 0.034), "brass") + tube([tuple(o + v(0.030, 0.010, 0)), tuple(o + v(0.055, 0.02, 0))], 0.026, 20, "red")
    for i, (d, mat) in enumerate(((0, "leather2"), (1, "red"), (-1, "leather"))):
        end = e + v(abs(d) * 0.050, d * 0.105, 0)
        q = np.array(curve([o, o + v(-0.10, d * 0.075 + 0.01, -0.012), (o + end) * 0.5 + v(-0.03, d * 0.055 + 0.022, 0), end + v(0.09, d * 0.010 + 0.018, 0), end], 16))
        m = m + strung(q, 0.0165 * (1 - 0.45 * np.linspace(0, 1, len(q))), [mat, "leather2" if mat != "leather2" else "leather", mat]) + pip(end, 0.0145, "brass")
    return m


def tailwhip():
    p = laid_line(0.190, 1.27)
    p = np.array(curve([v(*q) for q in p[::4]] + [LAID_END], 4))
    t = np.linspace(0, 1, len(p))
    r = 0.022 + 0.026 * np.minimum(t * 9, 1) - 0.040 * np.maximum(0, t - 0.10) ** 0.9 * 1.1
    r = np.maximum(r, 0.007)
    n = 22
    m = tube([tuple(q) for q in p], [q * (1 + 0.05 * (i % 2)) for i, q in enumerate(r)], n, lambda a, b: "scale2" if 0.30 < a < 0.62 else ("scale" if (int(a * n) + int(b * (len(p) - 1))) % 2 else "scale3"), smooth=30)
    way = np.gradient(p, axis=0)
    way = way / np.linalg.norm(way, axis=1, keepdims=True)
    for i in range(5, len(p) - 6, 4):
        d, o = way[i], v(way[i][1], -way[i][0], 0)
        q, l = p[i], r[i]
        m = m + hull([q + o * l * 0.8 - d * l * 0.8, q + o * l * 0.8 + d * l * 0.7, q + o * (l * 2.0) + d * l * 0.9, q + o * l * 0.7 - v(0, 0, l * 0.32), q + o * l * 0.7 + v(0, 0, l * 0.32)], "trimmed", 30)
    for k in (2, 5):
        m = m + tube([tuple(p[k] + v(0, math.cos(b), math.sin(b)) * 0.029) for b in np.linspace(0, TAU, 33)], 0.006, 8, "red", caps=False, smooth=70)
    return m


LAID = {f"on_{f.__name__}": f for f in (drovers_cord, skipping_rope, bell_cord, three_tails, tailwhip)}


# What build.py makes for your hand, and what fine.py makes for the table.
HAND = {f"on_{f.__name__}": f for f in (kickback, reverse_choke, brass_horn, long_tom, both_barrels, loose_screw, hair_trigger, short_goodbye, short_pot, short_shell, ejector_seat, spur, spur_wheel, skid_plate,
                                       riding_crop, spinning_top, bell, rope_handle, fish_hooks, needle, faster_than_sound, flail_grip, fishermans_reel, reel_crank, wrecking_ball, ball_and_chain, coat_hook, both_feet, stomp)}

# The parts of the revolver have a file of their own, together with it.
import revolver
HAND |= {f"on_{f.__name__}": (lambda f=f: f(FINE)) for f in revolver.ALL}

# And so have the ones of the gauntlets.
import fists
HAND |= fists.hands(lambda: FINE)
