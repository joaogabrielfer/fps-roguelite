"""Handles for the whip that take the place of the whole handle. The whip points to -z, y is up, the origin is the middle of
your hand. `fine` is for the table, where the cord always begins at z = -0.26; the other one is light, for your hand."""
import math

import numpy as np
from revolver import card, n, turned
from seconds import knob, link
from shapes import *
from shotgun import beam, spread

TAU = math.tau


def on(z, fine):
    """The middle of the handle, there."""
    return v(0, 0.012 + 0.020 * math.sin((0.24 - z) / 0.50 * 3.0) if fine else 0.004 - (z - 0.16) * 0.07, z)


def stem(rings, k, mat, fine, smooth=50):
    """Turned like `lathe`, but along the handle."""
    return tube([on(z, fine) for z, _ in rings], [r for _, r in rings], k, mat, smooth=smooth)


def band(z, r, long, mat, fine, k=(10, 32)):
    return stem([(z + long, r * 0.92), (z + long * 0.6, r), (z - long * 0.6, r), (z - long, r * 0.92)], n(fine, *k), mat, fine, 45)


# ---------- the claw of a grabbing machine ----------

CLAW = -0.236      # where its three fingers turn
REACH = 0.0400     # how far out from the middle


def wrecking_ball(fine):
    """The stick of a grabbing machine from the fair, with a red ball at its end, and the brass housing of the claw."""
    k = n(fine, 10, 34)
    zs = np.linspace(0.190, -0.170, n(fine, 9, 40))
    m = stem([(z, 0.0205 + 0.0035 * math.cos((z - 0.02) * 16)) for z in zs], k, "wood", fine)
    m = m + knob(on(0.226, fine), 0.0430, "red", fine) + band(0.180, 0.0290, 0.012, "brass", fine)
    for z in (0.112, -0.076):
        m = m + band(z, 0.0262, 0.008, "steel2", fine)
    # The housing: a bell, a red stripe, and a crown the fingers hang on.
    m = m + stem([(-0.092, 0.0230), (-0.100, 0.0300), (-0.122, 0.0310), (-0.140, 0.0390), (-0.166, 0.0470), (-0.170, 0.0510), (-0.182, 0.0510), (-0.186, 0.0475), (-0.206, 0.0475), (-0.210, 0.0510), (-0.222, 0.0510), (-0.228, 0.0450), (-0.250, 0.0330), (-0.254, 0.0200)], n(fine, 14, 44),
                 lambda u, w: "red" if 0.55 < w < 0.60 else ("steel2" if w > 0.86 else "brass"), fine, 40)
    c = on(-0.196, fine)
    for i in range(n(fine, 6, 10)):
        a = (i + 0.5) / n(fine, 6, 10) * TAU
        m = m + knob(c + v(math.cos(a) * 0.0480, math.sin(a) * 0.0480, 0), n(fine, 0.0075, 0.0060), "white", fine)
    c = on(CLAW, fine)
    for i in range(3):
        rot = turn(z=i * 120.0)
        for s in (-1, 1):
            m = m + hull([c + rot @ v(s * (0.0125 + x), y, z) for x in (0, 0.0055) for y, z in ((0.022, 0.024), (0.048, 0.024), (REACH + 0.0095, 0.002), (REACH + 0.0050, -0.0090), (0.026, -0.0100))], "brass", 25)
    return m


def claw_finger(fine):
    """One of three. It turns around x at the origin: up is away from the middle, and the thing it grabs is at -z."""
    line = curve([(0, 0.002, 0.004), (0, 0.030, -0.016), (0, 0.064, -0.050), (0, 0.074, -0.098), (0, 0.054, -0.146), (0, 0.022, -0.174), (0, -0.006, -0.182)], n(fine, 2, 8))
    k = len(line)
    m = beam(line, spread([0.0095, 0.0110, 0.0130, 0.0135, 0.0125, 0.0125, 0.0060], k), spread([0.0075, 0.0070, 0.0068, 0.0064, 0.0058, 0.0050, 0.0022], k), n(fine, 6, 18), lambda u, w: "silver" if w > 0.80 else "steel", 0.7, n(fine, 40, 50))
    # A rib along its back, the joint in the middle and the pin at its end.
    rib = [q for q in line if -0.120 < q[2] < -0.010]
    m = m + beam([q + v(0, 0.0065, 0.002) for q in rib], 0.0035, 0.0060, n(fine, 4, 12), "steel2", 0.5)
    for c, r, x in (((0, 0, 0), 0.0090, 0.0225), ((0, 0.069, -0.064), 0.0100, 0.0185)):
        c = v(*c)
        m = m + tube([c - v(x, 0, 0), c - v(x * 0.85, 0, 0), c + v(x * 0.85, 0, 0), c + v(x, 0, 0)], [r * 0.75, r, r, r * 0.75], n(fine, 7, 24), "brass", smooth=40)
    # Larger in your hand, where the housing hides a part of it.
    return m.moved(size=n(fine, 1.36, 1.12))


# ---------- a flail ----------

def flail_grip(fine):
    """Long enough for two hands, and heavy: ash bound with iron, and a chain as thick as your thumb."""
    k = n(fine, 8, 30)
    a, b = n(fine, 0.250, 0.345), n(fine, -0.340, -0.092)
    zs = np.linspace(a, b, n(fine, 8, 30))
    m = stem([(z, 0.0245 + 0.0050 * (i / (len(zs) - 1))) for i, z in enumerate(zs)], k, "wood", fine, 25)
    # Bands of iron with nails, close together where it takes the blow, and straps along its end.
    for i, (z, l) in enumerate(((a - 0.012, 0.014), (a - 0.080, 0.008), (n(fine, -0.092, 0.075), 0.010), (n(fine, -0.170, 0.000), 0.010), (b + 0.066, 0.010), (b + 0.012, 0.018))):
        r = 0.0305 + 0.0045 * np.interp(z, [b, a], [1, 0])
        m = m + band(z, r, l, "steel" if i % 2 else "steel2", fine, (8, 32))
        c = on(z, fine)
        for j in range(n(fine, 4, 6)):
            t = (j + 0.5) / n(fine, 4, 6) * TAU
            m = m + knob(c + v(math.cos(t) * r, math.sin(t) * r, 0), 0.0058, "brass", fine)
    for j in range(4):
        t = (j + 0.5) / 4 * TAU
        d = v(math.cos(t), math.sin(t), 0) * 0.0305
        m = m + tube([on(b + 0.150, fine) + d * 0.92, on(b + 0.140, fine) + d, on(b + 0.020, fine) + d * 1.03], n(fine, 0.0060, 0.0052), n(fine, 4, 10), "steel2")
    # The end you hold with your other hand.
    m = m + stem([(a, 0.026), (a + 0.012, 0.036), (a + 0.026, 0.036), (a + 0.042, 0.020), (a + 0.046, 0.0)], n(fine, 8, 34), "steel2", fine, 40)
    # An iron head with a loop, and the chain.
    m = m + stem([(b + 0.004, 0.0385), (b - 0.014, 0.0400), (b - 0.030, 0.0280), (b - 0.034, 0.0)], n(fine, 8, 34), "steel2", fine, 40)
    big, step, many = n(fine, 0.0300, 0.0275), n(fine, 0.0510, 0.0425), n(fine, 4, 3)
    o = on(b - 0.026, fine)
    end = on(-0.262, True) if fine else o + v(-0.105, -0.030, -0.165)
    for i in range(many + 1):
        t = i / many
        c = o + (end - o) * (i + 0.15) / (many + 0.6) + v(0, -0.010 * math.sin(t * math.pi), 0)
        m = m + link(c, step * 0.32, big * 0.74, n(fine, 0.0108, 0.0095), fine, turn(y=n(fine, 32, 0)) @ turn(z=90 * (i % 2) + 14), "steel" if i % 2 else "steel2")
    # What the cord is tied to.
    return m + tube([end + v(0, 0, 0.012), end + v(0, 0, 0.006), end - v(0, 0, 0.012), end - v(0, 0, 0.018)], [0.0160, 0.0235, 0.0235, 0.0170], n(fine, 9, 30), "brass", smooth=45)


# ---------- a fishing rod ----------

WHEEL = -0.150     # where the reel turns
CRANK = 0.0480     # how far out the crank is


def fishermans_reel(fine):
    """A rod with a grip of cork. The handle opens into a fork, and the reel turns in it."""
    k = n(fine, 10, 34)
    cork = n(fine, "rope", "burlap")
    zs = np.linspace(0.200, -0.072, n(fine, 10, 60))
    m = stem([(z, 0.0225 + 0.0030 * math.cos((z - 0.03) * 21) + n(fine, 0, 0.0007) * math.sin(z * 420)) for z in zs], k, cork, fine)
    m = m + stem([(0.196, 0.026), (0.204, 0.033), (0.222, 0.036), (0.238, 0.028), (0.244, 0.0)], k, "red", fine, 60) + band(0.198, 0.0290, 0.008, "brass", fine) + band(-0.076, 0.0290, 0.010, "brass", fine)
    c = on(WHEEL, fine)
    q = n(fine, 14, 52)
    r = 0.0740
    # The fork: two flat arms around the wheel, back together ahead of it.
    for s in (-1, 1):
        arm = curve([on(-0.080, fine) + v(s * 0.010, 0, 0), on(-0.092, fine) + v(s * 0.030, 0, 0), c + v(s * 0.0400, 0, 0.034), c + v(s * 0.0400, 0, -0.040), on(-0.214, fine) + v(s * 0.028, 0, 0), on(-0.230, fine) + v(s * 0.008, 0, 0)], n(fine, 1, 8))
        m = m + beam(arm, 0.0045, 0.0125, n(fine, 6, 18), "steel2", 0.6)
        # Its plate, with holes.
        x = s * 0.0310
        m = m + lathe([(x - 0.0035, 0.0), (x - 0.0035, r - 0.004), (x - 0.0025, r), (x + 0.0025, r), (x + 0.0035, r - 0.004), (x + 0.0035, 0.0)], q, "brass", "x", 40).moved(c)
        for i in range(6):
            a = i / 6 * TAU + 0.5
            m = m + lathe([(x - 0.0044, 0.0), (x - 0.0040, 0.0105), (x + 0.0040, 0.0105), (x + 0.0044, 0.0)], n(fine, 6, 12), "ink", "x", 30).moved(c + v(0, math.sin(a) * 0.049, math.cos(a) * 0.049))
        m = m + tube([c + v(s * 0.036, 0, 0), c + v(s * 0.0455, 0, 0), c + v(s * 0.0480, 0, 0)], [0.0170, 0.0170, 0.0120], n(fine, 8, 26), "brass", smooth=40)
    # The line on it, red and wound badly.
    rows = n(fine, 3, 9)
    line = [(-0.0275, 0.0)]
    for i in range(rows):
        x, w = -0.0275 + 0.055 * i / rows, 0.055 / rows
        line += [(x + w * 0.05, 0.0590), (x + w * 0.5, 0.0635 + 0.0015 * (i % 2)), (x + w * 0.95, 0.0590)]
    m = m + lathe(line + [(0.0275, 0.0)], q, "red", "x", 25).moved(c)
    # The rod goes on, wound with thread, and carries two rings for the line.
    end = n(fine, -0.300, -0.262)
    m = m + stem([(-0.216, 0.0190), (-0.226, 0.0230), (-0.236, 0.0200), (-0.244, 0.0140), (end, 0.0115)], k, lambda u, w: "brass" if w < 0.6 else "wood", fine, 45)
    m = m + band(end + 0.012, 0.0165, 0.010, "red", fine)
    rings = [on(-0.232, fine) + v(0, 0.046, 0), on(end + 0.012, fine) + v(0, 0.034, 0)]
    for o, big in zip(rings, (0.0150, 0.0115)):
        t = n(fine, 8, 48)
        m = m + tube([o + v(math.cos(a) * big, math.sin(a) * big, 0) for a in np.arange(t + 1) / t * TAU], 0.0036, n(fine, 4, 9), "brass", caps=False, smooth=70)
        foot = on(o[2], fine)
        m = m + tube([o - v(0, big, 0), foot + v(0, 0.012, 0)], 0.0045, n(fine, 5, 10), "brass")
    m = m + tube(curve([c + v(0, 0.0620, -0.012), rings[0], rings[1], on(end - 0.010, fine) + v(0, 0.004, 0)], n(fine, 2, 18)), 0.0034, n(fine, 4, 9), "red", smooth=70)
    return m + (reel_crank(True).moved(c + v(CRANK, 0, 0), np.diag([-1.0, 1.0, -1.0])) if fine else Mesh())


def reel_crank(fine):
    """Turns around x. The game puts it on the left side of the reel."""
    m = tube([(0.004, 0, 0), (-0.013, 0, 0)], 0.0115, n(fine, 7, 18), "steel") + block((-0.010, 0, 0), (0.0065, 0.0160, 0.1140), "steel", turn(x=24), 0.002)
    e, o = turn(x=24) @ v(0, 0, 0.052), turn(x=24) @ v(0, 0, -0.052)
    m = m + lathe([(-0.047, 0.0), (-0.046, 0.0085), (-0.034, 0.0135), (-0.018, 0.0095), (-0.011, 0.0070)], n(fine, 7, 18), "white", "x", 60).moved(e)
    return m + knob(o + v(-0.012, 0, 0), 0.0145, "steel2", fine)


ALL = [wrecking_ball, claw_finger, flail_grip, fishermans_reel, reel_crank]


# ---------- on the cards ----------

def whole_claw(_):
    m = wrecking_ball(True)
    c = on(CLAW, True)
    for i in range(3):
        rot = turn(z=i * 120.0)
        m = m + claw_finger(True).moved(c + rot @ v(0, REACH, 0), rot @ turn(x=4))
    return m


CARDS = [card(whole_claw, (0, 0.020, -0.215), 5.0, turn(z=-24) @ turn(y=66), "wrecking_ball"), card(flail_grip, (0, 0.022, 0.030), 2.9, turn(z=-26) @ turn(y=80)), card(fishermans_reel, (0, 0.024, -0.090), 4.0, turn(z=-20) @ turn(y=68))]
