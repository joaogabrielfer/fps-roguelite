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


# How high the handle is, from the middle of your hand. It rises a little towards its end.
ON = lambda z: 0.006 - z * 0.075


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
