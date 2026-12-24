"""The parts that bring another second attack. Each is one shape, as it sits on the weapon: the weapon points to -z, y is
up, the origin is the place it belongs to. `fine` is for the table and the cards, the other one is light for your hand.
things.py turns them for the cards, and mounted.py puts them on the weapon."""
import math
import random

import numpy as np
from shapes import *

TAU = math.tau


def knob(c, r, mat, fine):
    """A small lump: a rivet, the end of a nail."""
    r = v(*([r] * 3 if np.isscalar(r) else r))
    if fine:
        m = sheet(lambda a, b: tuple(v(*c) + v(math.sin(b * math.pi) * math.cos(a * TAU), math.cos(b * math.pi), math.sin(b * math.pi) * math.sin(a * TAU)) * r), 24, 18, mat, wrap=True, smooth=80)
        m.tri = m.tri[:, ::-1]
        return m
    return hull([v(*c) + v(*d) * r for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1), (.6, .6, .5), (-.6, .6, .5), (.6, -.6, .5), (-.6, -.6, .5), (.6, .6, -.5), (-.6, .6, -.5), (.6, -.6, -.5), (-.6, -.6, -.5))], mat, 60)


def collar(z, wide, r, mat, fine, y=0.0):
    """A band around the handle."""
    return lathe([(z + wide, r * 0.88), (z + wide * 0.6, r), (z - wide * 0.6, r), (z - wide, r * 0.88)], 34 if fine else 9, mat, "z", 45).moved((0, y, 0))


def link(c, long, wide, thick, fine, rot=None, mat="steel"):
    """One link of a chain, longer along z."""
    n = 26 if fine else 8
    p = [v(math.cos(a) * wide, 0, math.sin(a) * wide + math.copysign(long, math.sin(a)) * (abs(math.sin(a)) > 0.01)) for a in np.arange(n + 1) / n * TAU]
    return tube(p, thick, 9 if fine else 5, mat, caps=False, smooth=70).moved(c, rot)


# ---------- whip: handle. From the middle of your hand. The handle rises a little towards its end ----------

ON = lambda z: 0.006 - z * 0.075


def flail_grip(fine):
    """An iron cap with teeth, and three links where a normal whip has only leather."""
    m = Mesh()
    z = -0.235
    y = ON(z)
    n = 34 if fine else 9
    m = m + lathe([(0.062, 0.026), (0.056, 0.036), (0.020, 0.040), (-0.022, 0.044), (-0.030, 0.036), (-0.034, 0.0)], n, ["brass", "steel2", "steel2", "brass", "steel"], "z", 40).moved((0, y, z))
    for row, k, o in ((0.034, 6, 0.0), (0.000, 6, 0.5)):
        for i in range(k):
            a = (i + o) / k * TAU
            d, t = v(math.cos(a), math.sin(a), 0), v(-math.sin(a), math.cos(a), 0) * 0.012
            c = v(0, y, z + row) + d * 0.036
            m = m + hull([c - t, c + t, c + v(0, 0, 0.012), c - v(0, 0, 0.012), c + d * 0.040 - v(0, 0, 0.006)], "bone" if row else "steel", 25)
    # The eye the chain hangs in, and the links, each turned against the last.
    q = v(0, y, z - 0.034)
    for i in range(3):
        m = m + link(q + v(0, -0.0015 * i * i, -0.018 - i * 0.040), 0.012, 0.0175, 0.0072, fine, turn(z=90 * (i % 2)), ["brass", "steel", "steel"][i])
    # Red rag tied behind it.
    for i, (a, l) in enumerate(((-150, 0.080), (-110, 0.100), (-60, 0.070))):
        t = math.radians(a)
        d = v(math.cos(t), math.sin(t), 0)
        o = v(0, y, z + 0.066) + d * 0.030
        m = m + hull([o - v(0, 0, 0.012), o + v(0, 0, 0.012), o + d * l * 0.6 + v(0.004, -l * 0.3, 0.020), o + d * l * 0.6 + v(-0.004, -l * 0.3, -0.004), o + d * l * 0.7 + v(0, -l * 0.55, 0.010 + 0.01 * i)], "red", 30)
    return m + tube([v(math.cos(a) * 0.0335, y + math.sin(a) * 0.0335, z + 0.068) for a in np.arange(n + 1) / n * TAU], 0.0075, 8 if fine else 5, "red", caps=False, smooth=70)


REEL = v(0.0, 0.082, -0.165)


def fishermans_reel(fine, crank=True):
    """A brass reel with red line, on top of the handle. The line goes out through a ring."""
    c = REEL
    n = 44 if fine else 14
    m = Mesh()
    foot = ON(c[2])
    m = m + block((0, (foot + 0.024 + c[1] - 0.030) / 2, c[2]), (0.022, c[1] - 0.030 - foot - 0.010, 0.030), "steel2", None, 0.004)
    for z in (c[2] + 0.030, c[2] - 0.030):
        m = m + collar(z, 0.010, 0.0345, "brass", fine, ON(z))
    m = m + block((0, foot + 0.030, c[2]), (0.018, 0.010, 0.098), "steel2", None, 0.003)
    # Two plates with holes, and the line between them.
    for d in (-1, 1):
        x = d * 0.030
        m = m + lathe([(x - 0.004, 0.0), (x - 0.004, 0.054), (x - 0.003, 0.058), (x + 0.003, 0.058), (x + 0.004, 0.054), (x + 0.004, 0.0)], n, "brass", "x", 40).moved((0, c[1], c[2]))
        for i in range(6):
            a = i / 6 * TAU + 0.3
            m = m + lathe([(x - 0.0055, 0.0), (x - 0.005, 0.0095), (x + 0.005, 0.0095), (x + 0.0055, 0.0)], 16 if fine else 6, "ink", "x", 30).moved((0, c[1] + math.sin(a) * 0.036, c[2] + math.cos(a) * 0.036))
        m = m + knob((x * 1.18, c[1], c[2]), (0.006, 0.014, 0.014), "steel2", fine)
    rows = 9 if fine else 3
    line = [(-0.026, 0.0)]
    for i in range(rows):
        x = -0.026 + 0.052 * i / rows
        w = 0.052 / rows
        line += [(x + w * 0.05, 0.043), (x + w * 0.5, 0.0475), (x + w * 0.95, 0.043)]
    m = m + lathe(line + [(0.026, 0.0)], n, "red", "x", 25).moved((0, c[1], c[2]))
    # The line on its way out.
    e = v(0, ON(-0.262) + 0.050, -0.262)
    m = m + tube(curve([c + v(0, 0.040, -0.022), e + v(0, 0.004, 0.012), e + v(0, -0.010, -0.040)], 6 if fine else 2), 0.0034, 7 if fine else 4, "red", smooth=70)
    k = 22 if fine else 8
    m = m + tube([e + v(math.cos(a) * 0.0135, math.sin(a) * 0.0135, 0) for a in np.arange(k + 1) / k * TAU], 0.0036, 7 if fine else 4, "brass", caps=False, smooth=70) + tube([e - v(0, 0.012, 0), v(0, ON(-0.262) + 0.016, -0.262)], 0.0050, 7 if fine else 5, "brass") + collar(-0.262, 0.008, 0.029, "brass", fine, ON(-0.262))
    return m + (reel_crank(fine).moved(c + v(CRANK, 0, 0)) if crank else Mesh())


CRANK = -0.040


def reel_crank(fine):
    """Turns around x."""
    m = tube([(0.004, 0, 0), (-0.012, 0, 0)], 0.011, 18 if fine else 7, "steel")
    m = m + block((-0.010, 0, 0.0), (0.006, 0.014, 0.100), "steel", turn(x=24), 0.002)
    for d, mat in ((1, "white"), (-1, "steel2")):
        e = turn(x=24) @ v(0, 0, 0.046 * d)
        m = m + (lathe([(-0.040, 0.0), (-0.039, 0.0075), (-0.030, 0.0115), (-0.016, 0.0085), (-0.011, 0.0065)], 18 if fine else 7, mat, "x", 60).moved(e) if d > 0 else knob(e + v(-0.012, 0, 0), 0.0135, mat, fine))
    return m


def wrecking_ball(fine):
    """Far too heavy for a whip. It hangs under the end of the handle on two links."""
    z = -0.225
    y = ON(z)
    m = collar(z, 0.017, 0.040, "steel2", fine, y) + collar(z, 0.007, 0.0435, "brass", fine, y)
    m = m + link((0, y - 0.052, z), 0.006, 0.0165, 0.0070, fine, turn(x=90), "steel") + link((0, y - 0.082, z), 0.006, 0.0165, 0.0070, fine, turn(x=90, y=90), "steel")
    c = v(0, y - 0.172, z)
    r = 0.074
    if fine:
        dents = [(ball(c + v(*d) * r * 1.13, r * s), "steel", 0.004, "cut") for d, s in (((0.9, -0.3, 0.3), 0.3), ((-0.8, 0.5, 0.3), 0.25), ((0.2, 0.2, 0.95), 0.3))]
        m = m + sculpt([(ball(c, r), "steel2", 0)] + dents, 0.0042, 1600, smooth=60)
    else:
        g = random.Random(4)
        pts = []
        for i in range(46):
            h = 1 - (i + 0.5) / 46 * 2
            a = i * 2.39996
            s = math.sqrt(1 - h * h)
            pts.append(c + v(math.cos(a) * s, h, math.sin(a) * s) * r * g.uniform(0.95, 1.03))
        m = m + hull(pts, "steel2", 18)
    # A brass belt with rivets, and somebody painted a face on it that laughs.
    k = 48 if fine else 14
    m = m + sheet(lambda a, w: tuple(c + v(math.cos(a * TAU) * r * 0.83, 0.046 + (w - 0.5) * 0.018, math.sin(a * TAU) * r * 0.83)), k, 1, "brass", wrap=True, smooth=60)
    m.tri = np.vstack([m.tri, m.tri[-k * 2:, ::-1]])
    m.mat, m.angle, m.pieces = m.mat + m.mat[-k * 2:], np.concatenate([m.angle, m.angle[-k * 2:]]), m.pieces + m.pieces[-k * 2:]
    for i in range(10 if fine else 7):
        a = i / (10 if fine else 7) * TAU
        m = m + knob(c + v(math.cos(a) * r * 0.835, 0.046, math.sin(a) * r * 0.835), 0.0068, "trimmed", fine)
    for side in (-1, 0):
        # Once to the front of the card, once to your eye.
        yaw = math.radians(-90 if side == 0 else 180)
        w = lambda a, h: c + v(math.cos(yaw + a) * math.cos(h), math.sin(h), math.sin(yaw + a) * math.cos(h)) * r * 1.02
        for i in range(6):
            a = (i - 2.5) * 0.20
            h = -0.42 + 0.10 * (abs(i - 2.5) / 2.5) ** 2 * 2
            m = m + hull([w(a - 0.085, h + 0.10), w(a + 0.085, h + 0.10), w(a + 0.07, h - 0.09), w(a - 0.07, h - 0.09), w(a, h) + (w(a, h) - c) * 0.06], "white", 25)
        for d in (-1, 1):
            # Two eyes, one of them shut.
            o = lambda a, h: w(d * 0.36 + a, 0.16 + h) + (w(d * 0.36 + a, 0.16 + h) - c) * 0.012
            if d > 0:
                m = m + hull([o(math.cos(t) * 0.20, math.sin(t) * 0.17) for t in np.arange(9) / 9 * TAU] + [o(0, 0) * 1.0], "white", 30) + hull([w(d * 0.36 + math.cos(t) * 0.09, 0.14 + math.sin(t) * 0.09) + (w(d * 0.36, 0.14) - c) * 0.045 for t in np.arange(8) / 8 * TAU], "ink", 30)
            else:
                m = m + tube([o(-0.18, 0.0), o(-0.09, 0.09), o(0.0, 0.12), o(0.09, 0.09), o(0.18, 0.0)], 0.0045, 7 if fine else 4, "white", smooth=60)
    e = v(0, y - 0.100, z)
    return m + knob(e, (0.018, 0.012, 0.018), "steel2", fine)


# ---------- shotgun: stock. From where it leaves the body ----------

def coat_hook(fine):
    """Two brass hooks from somebody's hallway, on a painted board."""
    m = Mesh()
    s = 1 if fine else -1
    # On the table it's on the side of the stock, in your hand next to the barrels, where you see it.
    c, way = (v(0.052, -0.052, 0.175), turn(x=18)) if fine else (v(-0.062, 0.004, -0.150), turn())
    m = m + block(c, (0.016, 0.066, 0.200), "red", way, 0.006) + block(c + way @ v(s * 0.005, 0, 0), (0.012, 0.048, 0.176), "wood", way, 0.003)
    n = 9 if fine else 2
    for z in (-0.050, 0.050):
        o = c + way @ v(s * 0.012, 0, z)
        m = m + block(o, (0.006, 0.048, 0.024), "brass", way, 0.002)
        up = curve([o + v(0, -0.006, 0), o + v(s * 0.030, -0.036, 0), o + v(s * 0.066, -0.026, 0), o + v(s * 0.074, 0.016, 0), o + v(s * 0.066, 0.034, 0)], n)
        m = m + tube(up, list(np.linspace(0.0105, 0.0066, len(up))), 12 if fine else 6, "brass", smooth=60) + knob(up[-1], 0.0125, "white", fine)
        top = curve([o + v(0, 0.010, 0), o + v(s * 0.022, 0.030, 0), o + v(s * 0.034, 0.052, 0)], n)
        m = m + tube(top, list(np.linspace(0.0090, 0.0058, len(top))), 12 if fine else 6, "brass", smooth=60) + knob(top[-1], 0.0105, "white", fine)
    for z in (-0.086, 0.086):
        m = m + knob(c + way @ v(s * 0.012, 0, z), (0.004, 0.0075, 0.0075), "steel", fine)
    return m


def shoe(fine, mat, sole="ink"):
    """A small boot. The toe points to -z, the sole is at y = 0, and it's 0.13 long."""
    if fine:
        m = sculpt([(ball((0, 0.018, -0.052), (0.024, 0.022, 0.034)), mat, 0), (box((0, 0.018, 0.010), (0.021, 0.016, 0.040), 0.012), mat, 0.014), (stick((0, 0.030, 0.030), (0, 0.092, 0.034), 0.023, 0.026), mat, 0.012), (ball((0, 0.104, 0.034), (0.019, 0.020, 0.019)), "ink", 0, "cut")], 0.0026, 900, smooth=60)
    else:
        m = hull([v(x * 0.022, y, z) for x, y, z in ((-1, 0, 0.050), (1, 0, 0.050), (-1, 0, -0.055), (1, 0, -0.055), (-.5, 0.004, -0.086), (.5, 0.004, -0.086), (-1, 0.030, 0.050), (1, 0.030, 0.050), (-.8, 0.036, -0.030), (.8, 0.036, -0.030), (-.7, 0.026, -0.070), (.7, 0.026, -0.070))], mat, 40)
        m = m + tube([(0, 0.020, 0.030), (0, 0.060, 0.032), (0, 0.096, 0.034)], [0.024, 0.023, 0.027], 8, mat, smooth=60)
    m = m + hull([v(x * 0.025, y, z) for y in (-0.007, 0.004) for x, z in ((-1, 0.018), (1, 0.018), (-1, -0.050), (1, -0.050), (-.5, -0.088), (.5, -0.088), (-.9, 0.010), (.9, 0.010))], sole, 20) + block((0, -0.006, 0.036), (0.046, 0.022, 0.034), sole, None, 0.003)
    for i in range(3):
        y, z = 0.044 + i * 0.018, 0.006 + i * 0.002 - (0.012 if i == 0 else 0.0)
        m = m + tube([(-0.013, y, z + 0.004), (0, y + 0.003, z - 0.003), (0.013, y, z + 0.004)], 0.0030, 7 if fine else 4, "white", smooth=60)
    return m + tube([(math.cos(a) * 0.0265, 0.096, 0.034 + math.sin(a) * 0.0265) for a in np.arange((24 if fine else 8) + 1) / (24 if fine else 8) * TAU], 0.0052, 8 if fine else 4, "trimmed", caps=False, smooth=60)


def both_feet(fine):
    """Two small boots, tied together by their laces and hung over the gun."""
    m = Mesh()
    if fine:
        # Over the stock, one on each side of its neck, seen from the side.
        k, a, b = v(0.040, 0.006, 0.070), v(0.050, -0.205, 0.070), v(0.058, -0.225, 0.178)
        turns = turn(x=12, y=6), turn(x=-16, y=-4)
    else:
        k, a, b = v(-0.046, 0.090, -0.200), v(-0.106, 0.000, -0.270), v(-0.112, 0.012, -0.165)
        turns = turn(x=14, y=12), turn(x=-14, y=4)
    s = 1.0 if fine else 0.92
    for c, rot, mat in ((a, turns[0], "red"), (b, turns[1], "leather2")):
        m = m + shoe(fine, mat).moved(c, rot, s)
        top = c + rot @ v(0, 0.094, 0.032) * s
        m = m + tube(curve([top, (top + k) / 2 + v(0.012 if fine else -0.016, 0.004, 0), k], 6 if fine else 2), 0.0042, 7 if fine else 4, "white", smooth=60)
    # The strap that holds the laces.
    if fine:
        r = [v(math.cos(t) * 0.044, 0.002 + math.sin(t) * 0.043, 0.070) for t in np.arange(33) / 32 * TAU]
        m = m + tube(r, 0.0080, 9, "leather", caps=False, flat=1.6, smooth=60)
    for d in (-1, 1):
        m = m + hull([k, k + v(0.004, 0.022, d * 0.036), k + v(0.004, -0.010, d * 0.040), k + v(0.010 if fine else -0.010, 0.004, d * 0.024)], "white", 40)
    return m + knob(k, 0.0095, "white", fine)


# ---------- shotgun: underside. From the middle of the wood that slides ----------

def stomp(fine, straps=True):
    """A horseshoe as heavy as a door, held under the wood by two straps."""
    n = 60 if fine else 16
    # Open at the back, with its bow ahead.
    at = lambda t: v(math.sin(t) * 0.098 * (1.0 - 0.16 * max(0.0, abs(t) - 1.9)), -0.118, -0.045 - math.cos(t) * 0.118)
    ts = np.linspace(-2.62, 2.62, n)
    wide, high = 0.030, 0.026
    rings = []
    for t in ts:
        out = at(t + 0.01) - at(t - 0.01)
        out = v(-out[2], 0, out[0]) / np.linalg.norm(out)
        if out @ (at(t) - v(0, -0.118, -0.045)) < 0:
            out = -out
        w = wide * (1.12 - 0.28 * abs(t) / 2.62)
        rings.append([at(t) + out * (x * w) + v(0, y * high, 0) for x, y in ((-1, -.5), (-.85, .5), (.85, .5), (1, .3), (1, -.5))])
    m = sheet(lambda a, b: rings[int(round(a * (n - 1)))][int(round(b * 5)) % 5], n - 1, 5, "steel", smooth=32)
    if (np.cross(m.pos[m.tri[0, 1]] - m.pos[m.tri[0, 0]], m.pos[m.tri[0, 2]] - m.pos[m.tri[0, 0]]) @ (m.pos[m.tri[0]].mean(0) - at(ts[0]))) < 0:
        m.tri = m.tri[:, ::-1]
    for r in (rings[0], rings[-1]):
        m = m + hull([q for q in r] + [q + v(0, 0, 0.004) for q in r], "steel", 20)
        m = m + block(np.mean(r, 0) + v(0, -0.018, -0.008), (0.046, 0.022, 0.030), "steel2", None, 0.004)
    # The nails, and the cap at its toe.
    for i in range(7):
        t = (i - 3) * 0.62
        m = m + block(at(t) + v(0, 0.014, 0), (0.013, 0.010, 0.013), "brass" if i != 3 else "trimmed", turn(y=-math.degrees(t)), 0.003) + block(at(t) - v(0, 0.015, 0), (0.014, 0.008, 0.014), "brass", turn(y=-math.degrees(t)), 0.003)
    m = m + hull([at(t) + v(0, y, z) for t in (-0.36, 0.36) for y, z in ((-0.016, -0.030), (0.014, -0.030), (0.034, -0.022), (-0.016, -0.018))], "red", 25)
    # Two straps around the wood.
    k = 30 if fine else 9
    for z, x in ((-0.128, 0.064), (0.066, 0.052)) if straps else ():
        p = [v(math.cos(a) * 0.056, math.sin(a) * 0.056, z) for a in np.linspace(math.radians(-60), math.radians(240), k)]
        p = [v(x, -0.098, z)] + p + [v(-x, -0.098, z)]
        m = m + tube(p, 0.0075, 9 if fine else 5, "leather2", flat=1.0, smooth=60)
        m = m + block((-0.057, 0.0, z), (0.010, 0.030, 0.026), "brass", None, 0.002) + block((0.057, 0.0, z), (0.010, 0.030, 0.026), "brass", None, 0.002)
    return m


# ---------- on the cards: the same things, as large as the others there ----------

def two_shoes(_):
    """The boots as they hang from a nail, both from the side."""
    k = v(0, 0.075, 0)
    m = knob(k, 0.011, "white", True)
    for x, y, a, mat in ((-0.052, -0.110, 14, "red"), (0.062, -0.082, -10, "leather2")):
        # The toes to the left.
        rot = turn(z=a) @ turn(y=-78)
        c = v(x, y, 0.02 * (x > 0))
        m = m + shoe(True, mat).moved(c, rot)
        for d in (-0.012, 0.012):
            top = c + rot @ v(d, 0.092, 0.032)
            m = m + tube(curve([top, (top + k) / 2 + v(d, -0.004, 0), k], 6), 0.0040, 7, "white", smooth=60)
    for d in (-1, 1):
        m = m + hull([k, k + v(d * 0.046, 0.030, 0), k + v(d * 0.052, -0.006, 0), k + v(d * 0.030, 0.006, -0.012)], "white", 40)
        m = m + tube(curve([k, k + v(d * 0.012, -0.024, -0.02), k + v(d * 0.022, -0.052, -0.022)], 5), 0.0036, 7, "white", smooth=60)
    return m


def horseshoe(_):
    return stomp(True, False)


def card(shape, mid, size, rot, name=None):
    def f():
        m = shape(True)
        return m.moved(-v(*mid)).moved(rot=rot, size=size)
    f.__name__ = name or shape.__name__
    return f


def shackle(fine, laid=False):
    """A prisoner's iron around the end of the handle, shut with a padlock. The chain starts here."""
    z = -0.225
    y = ON(z)
    m = collar(z, 0.026, 0.046, "steel2", fine, y) + collar(z + 0.030, 0.006, 0.040, "brass", fine, y) + collar(z - 0.030, 0.006, 0.041, "brass", fine, y)
    # Its hinge on one side, the lock on the other.
    for i in range(3):
        m = m + knob((0.050, y, z - 0.016 + i * 0.016), (0.009, 0.013, 0.007), "steel", fine)
    c = v(-0.062, y - 0.030, z)
    m = m + hull([c + v(a * 0.012, b * 0.024 + 0.004 * (abs(d) < 1), d * 0.022) for a in (-1, 1) for b in (-1, 1) for d in (-1, 1)], "brass", 25)
    m = m + tube([c + v(0, 0.022 + math.sin(t) * 0.022, math.cos(t) * 0.014) for t in np.linspace(0, math.pi, 14 if fine else 6)], 0.0050, 8 if fine else 5, "steel", smooth=70)
    m = m + knob(c + v(-0.013, -0.002, 0), (0.003, 0.007, 0.005), "ink", fine)
    # The nose the first link hangs in.
    q = v(0, y, z - 0.044)
    m = m + tube([q + v(0, math.sin(t) * 0.018, 0.010 - math.cos(t) * 0.018) for t in np.linspace(0.5, math.pi * 2 - 0.5, 20 if fine else 8)], 0.0065, 8 if fine else 5, "steel", smooth=70)
    if not laid:
        return m
    # On the bench all of it lies there: the chain, and the ball at its end.
    line = [v(0, y - 0.004 - 0.075 * min(1, i / 4) ** 0.7, z - 0.062 - i * 0.036) + v(math.sin(i * 0.9) * 0.022, 0, 0) for i in range(11)]
    for i, p in enumerate(line):
        w = (line[min(i + 1, 10)] - line[max(i - 1, 0)])
        m = m + link((0, 0, 0), 0.0125, 0.0165, 0.0065, fine, turn(y=math.degrees(math.atan2(w[0], w[2]))) @ turn(z=90 * (i % 2) + 20), "steel" if i % 2 else "steel2").moved(p)
    return m + iron_ball(fine).moved(line[-1] + v(0, 0.030, -0.150), turn(x=-62, z=25), 0.115)


def iron_ball(fine):
    """The ball, 1 thick to each side. It sleeps with its face to +z, and the chain comes in 40 degrees above that."""
    if fine:
        dents = [(ball(v(*d) / np.linalg.norm(d) * 1.12, s), "steel", 0.03, "cut") for d, s in (((0.9, -0.3, 0.3), 0.26), ((-0.8, 0.5, 0.3), 0.22), ((0.3, 0.9, 0.35), 0.24), ((-0.4, -0.8, 0.4), 0.28))]
        m = sculpt([(ball((0, 0, 0), 1.0), "steel2", 0)] + dents, 0.09, 800, smooth=60)
    else:
        g = random.Random(8)
        pts = []
        for i in range(74):
            h = 1 - (i + 0.5) / 74 * 2
            a, s = i * 2.39996, math.sqrt(1 - h * h)
            pts.append(v(math.cos(a) * s, h, math.sin(a) * s) * g.uniform(0.96, 1.02))
        m = hull(pts, "steel2", 22)
    # Riveted together around the middle.
    m = m + lathe([(0.10, 0.99), (0.09, 1.045), (-0.09, 1.045), (-0.10, 0.99)], 48 if fine else 20, "steel", "z", 60)
    for i in range(12):
        a = i / 12 * TAU
        m = m + knob((math.cos(a) * 1.05, math.sin(a) * 1.05, 0), 0.055, "brass", fine)
    m = m + tube([v(0, math.sin(t) * 0.17, 1.06 - math.cos(t) * 0.17) for t in np.linspace(0, TAU, 24 if fine else 9)], 0.058, 8 if fine else 5, "steel", caps=False, smooth=70)
    m = m.moved(rot=turn(x=-40))
    # Two shut eyes and a mouth, painted by somebody with a lot of time.
    for yaw in (0, 180):
        o = lambda a, h: turn(y=yaw) @ (v(math.sin(a) * math.cos(h), math.sin(h), -math.cos(a) * math.cos(h)) * 1.02)
        for d in (-1, 1):
            m = m + tube([o(d * 0.36 + t * 0.19, 0.10 - 0.10 * (1 - t * t)) for t in np.linspace(-1, 1, 12 if fine else 6)], 0.030, 6 if fine else 4, "white")
            for t in (-0.6, 0, 0.6):
                m = m + tube([o(d * 0.36 + t * 0.19, 0.10 - 0.10 * (1 - t * t)), o(d * 0.36 + t * 0.26, -0.06 - 0.05 * (1 - t * t))], 0.020, 4, "white")
        m = m + tube([o(t * 0.24, -0.40 + 0.05 * math.sin(t * 5)) for t in np.linspace(-1, 1, 12 if fine else 6)], 0.034, 6 if fine else 4, "red")
    return m


# On a card you look along +z, with +x to the left.
CARDS = {
    "whip": [card(flail_grip, (0, ON(-0.26), -0.262), 6.2, turn(y=62, z=-24)), card(fishermans_reel, (0, 0.055, -0.180), 6.6, turn(y=118, z=8)), card(wrecking_ball, (0, -0.075, -0.225), 5.0, turn(y=0))],
    "shotgun": [card(coat_hook, (0.082, -0.050, 0.175), 6.6, turn(y=58) @ turn(x=-18)), card(two_shoes, (0.005, -0.045, 0), 5.6, turn(), "both_feet"), card(horseshoe, (0, -0.118, -0.035), 5.6, turn(z=180) @ turn(x=-66), "stomp")],
}
