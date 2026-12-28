"""Prints the pictures for the menus and the cards, like the woodcuts on cordel booklets. Run it with Blender:

    blender -b --python tools/models/art.py              # all of them
    blender -b --python tools/models/art.py -- skull     # only these

Every picture is a model lit from one side. Lines are carved along its form, thinner where it's lighter, and the
result is printed with rough edges. In the .png, grey is how much ink there is and alpha is where the thing is,
so the game can print it on any paper and put a second colour under it.
"""
import math
import os
import random
import struct
import sys
import zlib

sys.path.insert(0, os.path.dirname(__file__))
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import build
import things
from build import TAU, hand
from shapes import *

OUT = os.path.join(os.path.dirname(__file__), "../../data/art")
MODELS = os.path.join(os.path.dirname(__file__), "../../data/models")

# How light each material is on paper. Everything else is 0.8.
TONE = {"ink": 0.0, "cloth0": 0.55, "cloth1": 0.42, "cloth2": 0.36, "trim": 1.1, "skin": 1.15, "cheek": 0.6, "brow": 0.2, "nose": 0.75,
        "lip": 0.3, "teeth": 2.0, "eye": 2.0, "ember": 2.0, "wood": 0.62, "steel": 0.5, "steel2": 0.3, "brass": 0.95, "leather": 0.4,
        "leather2": 0.6, "glove": 1.3, "lace": 1.7, "sleeve": 0.45, "sleeve2": 0.3, "wax": 1.6, "wax2": 2.0, "flame": 1.6, "white": 2.0,
        "bone": 1.35, "shirt": 1.2, "trousers": 0.3, "bare": 1.3, "hair": 0.1, "lips": 0.6, "smile": 0.0, "red": 0.6, "rope": 0.9}


def read(name):
    """One of the finished models."""
    pos, tri, mat, now = [], [], [], ""
    for l in open(os.path.join(MODELS, name + ".obj")):
        w = l.split()
        if not w:
            continue
        if w[0] == "v":
            pos.append([float(q) for q in w[1:4]])
        elif w[0] == "usemtl":
            now = w[1] if len(w) > 1 else ""
        elif w[0] == "f":
            tri.append([int(q.split("/")[0]) - 1 for q in w[1:4]])
            mat.append(now)
    m = Mesh(pos, tri, mat, 50)
    return m


def png(file, grey, alpha):
    h, w = grey.shape
    raw = np.empty((h, w, 2), np.uint8)
    raw[..., 0], raw[..., 1] = np.clip(grey * 255, 0, 255), np.clip(alpha * 255, 0, 255)
    rows = b"".join(b"\0" + raw[y].tobytes() for y in range(h))
    part = lambda k, d: struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d))
    with open(file, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 4, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows, 9)) + part(b"IEND", b""))
    print("%-22s %d x %d" % (os.path.basename(file), w, h))


# ---------- pictures as fields of numbers ----------

def soft(size, cell, seed):
    """Smooth random numbers from 0 to 1."""
    h, w = size
    r = np.random.default_rng(seed)
    g = r.random((int(h / cell) + 3, int(w / cell) + 3))
    y, x = np.mgrid[0:h, 0:w] / cell
    i, j = y.astype(int), x.astype(int)
    u, t = y - i, x - j
    u, t = u * u * (3 - 2 * u), t * t * (3 - 2 * t)
    return (g[i, j] * (1 - t) + g[i, j + 1] * t) * (1 - u) + (g[i + 1, j] * (1 - t) + g[i + 1, j + 1] * t) * u


def blur(a, r):
    k = np.exp(-0.5 * (np.arange(-3 * math.ceil(r), 3 * math.ceil(r) + 1) / r) ** 2)
    k /= k.sum()
    p = len(k) // 2
    for ax in (0, 1):
        q = np.pad(a, [(p, p) if i == ax else (0, 0) for i in (0, 1)], mode="edge")
        a = np.apply_along_axis(lambda v: np.convolve(v, k, "valid"), ax, q)
    return a


def wide(mask, n):
    """Grows a mask by n dots."""
    m = mask.copy()
    for i in range(n):
        g = m.copy()
        g[1:] |= m[:-1]; g[:-1] |= m[1:]; g[:, 1:] |= m[:, :-1]; g[:, :-1] |= m[:, 1:]
        if i % 2:
            g[1:, 1:] |= m[:-1, :-1]; g[:-1, :-1] |= m[1:, 1:]; g[1:, :-1] |= m[:-1, 1:]; g[:-1, 1:] |= m[1:, :-1]
        m = g
    return m


def stroke(a, p, d, long, fat):
    """A cut of the knife: thick in the middle and pointed at the ends."""
    h, w = a.shape
    r = int(long / 2 + fat + 2)
    y0, y1, x0, x1 = max(int(p[1]) - r, 0), min(int(p[1]) + r, h), max(int(p[0]) - r, 0), min(int(p[0]) + r, w)
    if y0 >= y1 or x0 >= x1:
        return
    y, x = np.mgrid[y0:y1, x0:x1]
    u = ((x - p[0]) * d[0] + (y - p[1]) * d[1]) / (long / 2)
    q = np.abs(-(x - p[0]) * d[1] + (y - p[1]) * d[0])
    a[y0:y1, x0:x1] |= (np.abs(u) < 1) & (q < fat * (1 - u * u))


def press(ink, seed, rough=1.6, worn=0.10):
    """What the wood really leaves on the paper: wobbly edges, and small places the ink didn't reach."""
    h, w = ink.shape
    y, x = np.mgrid[0:h, 0:w]
    dx, dy = (soft((h, w), 7, seed) - 0.5) * 2 * rough, (soft((h, w), 7, seed + 1) - 0.5) * 2 * rough
    a = ink[np.clip((y + dy).round().astype(int), 0, h - 1), np.clip((x + dx).round().astype(int), 0, w - 1)].astype(float)
    a = blur(a, 1.3)
    thin = soft((h, w), 3.2, seed + 2) * 0.6 + soft((h, w), 40, seed + 3) * 0.4
    a = np.clip((a - 0.5) * 3.2 + 0.5, 0, 1)
    return a * (1 - np.clip((thin - 0.80 + worn) * 14, 0, 1) * 0.85)


def woodcut(m, yaw=0.0, pitch=8.0, light=(-0.55, 0.65, -0.55), lines=34, n=640, night=False, fill=0.86, seed=1, chips=230, zoom=None, grain=(0.25, 1.0, 0.2), rays=False):
    """The picture of a model seen from the front, turned by yaw and pitch."""
    way = turn(pitch, 0, 0) @ turn(0, yaw, 0)
    m = m.moved((0, 0, 0), way)
    lo, hi = m.pos.min(0), m.pos.max(0)
    if zoom:
        # Only this part: middle and size, after turning.
        mid, size = v(*zoom[:2]), zoom[2]
    else:
        mid, size = (lo[:2] + hi[:2]) / 2, max(hi[0] - lo[0], hi[1] - lo[1]) / fill
    far = size * 3.2
    eye = v(mid[0], mid[1], (lo[2] + hi[2]) / 2 - far)
    tree = BVHTree.FromPolygons([Vector(p) for p in m.pos], [tuple(int(i) for i in t) for t in m.tri], all_triangles=True)
    nrm = corners(m)
    tone = np.array([TONE.get(q, 0.8) for q in m.mat])
    names = {q: i for i, q in enumerate(sorted(set(m.mat)))}
    kind = np.array([names[q] for q in m.mat])
    light = v(*light) / np.linalg.norm(light)
    lv, ev = Vector(light), Vector(eye)
    hit = np.full((n, n), -1)
    deep = np.full((n, n), 1e6)
    at, nn, lit = np.zeros((n, n, 3)), np.zeros((n, n, 3)), np.zeros((n, n))
    s = size / far / n
    a, b, c = (m.pos[m.tri[:, i]] for i in range(3))
    for y in range(n):
        for x in range(n):
            # x goes left in the world, because we look from the front.
            d = Vector((-(x - n / 2) * s, -(y - n / 2) * s, 1.0)).normalized()
            p, _, t, l = tree.ray_cast(ev, d)
            if t is None:
                continue
            hit[y, x], deep[y, x], at[y, x] = t, l, p
            q = v(*p)
            e0, e1, e2 = b[t] - a[t], c[t] - a[t], q - a[t]
            d00, d01, d11, d20, d21 = e0 @ e0, e0 @ e1, e1 @ e1, e2 @ e0, e2 @ e1
            k = d00 * d11 - d01 * d01
            g, h = ((d11 * d20 - d01 * d21) / k, (d00 * d21 - d01 * d20) / k) if abs(k) > 1e-18 else (0, 0)
            w = nrm[t, 0] * (1 - g - h) + nrm[t, 1] * g + nrm[t, 2] * h
            w /= max(np.linalg.norm(w), 1e-9)
            if w @ v(*d) > 0:
                w = -w
            nn[y, x] = w
            f = w @ light
            if f > 0 and tree.ray_cast(p + Vector(w) * size * 0.004, lv)[2] is None:
                lit[y, x] = f
    on = hit >= 0
    lit = np.where(on, blur(lit, 1.6), 0)
    base = np.where(on, tone[hit], 0)
    mark = np.where(on, kind[hit], -1)
    grey = base * (0.10 + 0.95 * lit)
    # Lines around the form, in another direction for each material.
    r = random.Random(seed)
    turns = {i: r.uniform(-0.5, 0.5) for i in names.values()}
    g = np.array(grain) / np.linalg.norm(grain)
    dirs = np.array([turn(z=math.degrees(turns[i])) @ g for i in range(len(names))] + [g])
    along = (at * dirs[mark]).sum(-1) / size * lines + (nn * dirs[mark]).sum(-1) * 0.9
    wave = np.abs((along + soft((n, n), 26, seed) * 0.8) % 1 * 2 - 1)
    ink = on & (wave > np.clip(grey * 1.35 - 0.12, 0, 1.01)) & (grey < 0.86)
    ink |= on & (base <= 0.02)
    # Outlines: dark on the near side, and a cut all around so things stand apart.
    jump, crease = np.zeros((n, n), bool), np.zeros((n, n), bool)
    halo = np.zeros((n, n), bool)
    for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        o = np.roll(deep, (dy, dx), (0, 1))
        jump |= o - deep > size * 0.035
        halo |= (deep - o > size * 0.035) & on
        crease |= on & (mark != np.roll(mark, (dy, dx), (0, 1)))
        crease |= on & np.roll(on, (dy, dx), (0, 1)) & ((nn * np.roll(nn, (dy, dx), (0, 1))).sum(-1) < 0.55)
    halo = wide(halo, 4) & on & ~wide(jump, 2)
    ink = ink & ~halo
    white_line = crease & (blur(ink.astype(float), 4) > 0.55)
    ink = (ink | wide(crease & ~white_line, 1)) & ~(wide(white_line, 1) & (base > 0.02))
    ink = (ink | wide(jump & on, 3)) if not night else (ink & ~wide(jump & on, 2))
    # What the knife left standing around it.
    small = on[::8, ::8]
    ys, xs = np.nonzero(small)
    cut = np.zeros((n, n), bool)
    if len(xs):
        for _ in range(chips * 3):
            p = v(r.uniform(12, n - 12), r.uniform(12, n - 12))
            d2 = (xs * 8 - p[0]) ** 2 + (ys * 8 - p[1]) ** 2
            i = np.argmin(d2)
            d = math.sqrt(d2[i])
            if d < 20 or r.random() > math.exp(-(d - 20) / (n * 0.16)) * 0.9:
                continue
            out = v(xs[i] * 8 - p[0], ys[i] * 8 - p[1]) / max(d, 1e-6)
            if rays:
                out = v(-out[1], out[0])
            a_ = r.uniform(-0.25, 0.25)
            way2 = v(-out[1] + out[0] * a_, out[0] + out[1] * a_)
            stroke(cut, p, way2, r.uniform(16, 46), r.uniform(1.8, 3.6))
    away = ~wide(on, 9)
    if night:
        ink = ink | (~on & ~(cut & away))
        ink &= ~(wide(on, 4) & ~on)
    else:
        ink = ink | (cut & away)
    return press(ink, seed), np.clip(blur(on.astype(float), 1.0), 0, 1)


def shrink(a, k):
    h, w = a.shape[0] // k * k, a.shape[1] // k * k
    return a[:h, :w].reshape(h // k, k, w // k, k).mean((1, 3))


# ---------- things ----------

def flame(at, s):
    p = curve([v(0, 0, 0), v(0.02, 0.10, 0), v(-0.02, 0.24, 0), v(0.03, 0.40, 0)], 5)
    n_ = len(p)
    f = tube([v(*at) + q * s for q in p], [s * 0.085 * math.sin(math.pi * min(1, (i / (n_ - 1)) ** 0.62 * 0.97 + 0.03)) + 0.001 for i in range(n_)], 14, "flame")
    return f + tube([v(*at) - v(0, 0.05 * s, 0), v(*at) + v(0, 0.05 * s, 0)], 0.012 * s, 5, "ink")


def candle(at, tall, s=1.0):
    w = read("wax")
    w.pos = w.pos * v(s, tall, s)
    return w.moved(at) + flame(v(*at) + v(0, tall + 0.02 * s, 0), s * 0.8) + read("plate").moved(at, None, s)


def person(k, left=(0, 0), right=(0, 0)):
    """swing and raise of each arm, in degrees."""
    m = read(f"body_{k}") + read(f"head_{k}").moved((0, 1.45, 0))
    a = read(f"arm_{k}")
    m = m + a.moved((0.36, 1.38, 0), turn(x=right[0]) @ turn(z=right[1]))
    return m + a.mirrored().moved((-0.36, 1.38, 0), turn(x=left[0]) @ turn(z=-left[1]))


def coil(at, big, turns, fat, flat=0.5):
    p = []
    k = int(turns * 26)
    for i in range(k + 1):
        t = i / k
        a = t * turns * TAU
        r = big * (1 - 0.62 * t)
        p.append(v(*at) + v(math.cos(a) * r, math.sin(a) * r, t * big * flat))
    return tube(p, [fat * (1 - 0.5 * i / k) for i in range(k + 1)], 8, "leather2")


def pic_go():
    return woodcut(candle((0, 0, 0), 0.42, 1.0), 0, 6, night=True, lines=30, seed=2, chips=420, rays=True, fill=0.80)


def pic_whip():
    m = read("whip").moved((0, 0, 0), turn(x=58) @ turn(z=8))
    end = turn(x=58) @ turn(z=8) @ v(0, 0.034, -0.27)
    p = curve([end, end + v(0.0, 0.10, -0.08), end + v(0.0, 0.08, -0.32), end + v(0, -0.14, -0.46), end + v(0, -0.40, -0.40), end + v(0, -0.46, -0.20),
               end + v(0, -0.32, -0.08), end + v(0, -0.14, -0.16), end + v(0, -0.16, -0.31), end + v(0, -0.29, -0.31), end + v(0, -0.31, -0.22)], 8)
    m = m + tube(p, list(np.linspace(0.017, 0.006, len(p))), 8, "leather2")
    return woodcut(m, 84, 4, lines=36, seed=3, light=(-0.7, 0.6, -0.4), zoom=(-0.15, 0.06, 0.92))


def pic_shotgun():
    m = read("shotgun") + read("pump")
    return woodcut(m.moved((0, 0, 0), turn(x=14)), 72, 6, lines=42, seed=4, light=(-0.4, 0.8, -0.5), fill=0.96)


def pic_revolver():
    m = read("revolver")
    return woodcut(m.moved((0, 0, 0), turn(x=14)), 72, 6, lines=42, seed=6, light=(-0.4, 0.8, -0.5), fill=0.96)


def pic_gauntlets():
    """The right one, held up, so its mask looks at you."""
    return woodcut(read("gauntlet_right").moved((0, 0, 0), turn(z=-7) @ turn(y=200) @ turn(x=84)), 0, 4, lines=36, seed=6, light=(-0.6, 0.6, -0.5), fill=0.94)


def pic_grey():
    m = person(1, (10, 128), (-8, 118)).moved((0, 0, 0), turn(z=7))
    m = m + tube([(-0.26, 2.2, 0.1), (-0.27, 3.0, 0.1)], 0.03, 7, "rope")
    return woodcut(m, 14, 2, lines=38, seed=5, zoom=(-0.02, 1.30, 2.75))


def eye(at, s, lid="skin"):
    at = v(*at)
    m = sculpt([(ball(at, (s, s * 0.62, s * 0.34)), lid, 0), (ball(at + v(0, 0, -s * 0.30), (s * 0.80, s * 0.40, s * 0.30)), "white", 0.0, "cut"),
                (ball(at + v(0, 0, -s * 0.05), (s * 0.80, s * 0.44, s * 0.26)), "white", 0)], s * 0.035, 1600)
    m = m + sculpt([(ball(at + v(0, 0, -s * 0.24), (s * 0.27, s * 0.27, s * 0.12)), "steel", 0), (ball(at + v(0, 0, -s * 0.32), (s * 0.13, s * 0.13, s * 0.08)), "ink", 0)], s * 0.02, 700)
    return m + sculpt([(ball(at + v(s * 0.07, s * 0.09, -s * 0.38), s * 0.035), "white", 0)], s * 0.01, 60)


def open_hand(cuff=True):
    """Palm to the front, fingers up."""
    h = hand((0, 0, 0), None, "glove", 0.0, faces=1500, size=1.0).moved((0, 0, 0), turn(x=180))
    h.pos[:, 2] *= -1
    h = Mesh(h.pos, h.tri[:, ::-1], h.mat, 50)
    if cuff:
        n_ = 30
        rows = [[(math.cos(t) * r * (1 + w * math.sin(t * 9)), y, math.sin(t) * r * 0.8 * (1 + w * math.sin(t * 9))) for t in np.arange(n_) / n_ * TAU] for r, y, w in ((0.040, 0.005, 0), (0.064, 0.022, 0.08), (0.085, 0.034, 0.12))]
        h = h + sheet(lambda u, w: rows[int(round(w * 2))][int(round(u * n_)) % n_], n_, 2, "lace", wrap=True, smooth=40)
        h = h + tube([(0, 0.0, 0), (0, -0.05, 0), (0, -0.16, 0.0)], [0.046, 0.055, 0.075], 14, "sleeve")
    return h


def pic_feel():
    m = open_hand() + eye((0, 0.070, -0.030), 0.034)
    return woodcut(m, 0, 0, lines=36, seed=6, light=(-0.6, 0.5, -0.6))


def pic_picture():
    return woodcut(read("head_1"), 20, 4, lines=34, seed=7, night=True, light=(-0.6, 0.55, -0.6), chips=300)


def pic_settings():
    m = sculpt([(hoop((0, 0.62, 0), (0.19, 0.17), 0.045, turn(x=90)), "brass", 0.02), (hoop((-0.17, 0.80, 0), (0.09, 0.09), 0.035, turn(x=90)), "brass", 0.02), (hoop((0.17, 0.80, 0), (0.09, 0.09), 0.035, turn(x=90)), "brass", 0.02),
                (stick((0, 0.45, 0), (0, -0.55, 0), 0.050, 0.042), "brass", 0.03), (ball((0, 0.40, 0), (0.095, 0.05, 0.095)), "brass", 0.02), (ball((0, 0.30, 0), (0.075, 0.035, 0.075)), "brass", 0.01),
                (box((0.15, -0.42, 0), (0.13, 0.13, 0.03), 0.01), "brass", 0.01), (box((0.20, -0.42, 0), (0.035, 0.06, 0.1)), "ink", 0, "cut"), (box((0.27, -0.33, 0), (0.05, 0.018, 0.1)), "ink", 0, "cut"), (box((0.27, -0.50, 0), (0.05, 0.018, 0.1)), "ink", 0, "cut")], 0.016, 2600)
    return woodcut(m.moved((0, 0, 0), turn(z=-34)), 16, 6, lines=32, seed=8)


def pic_controls():
    # A hand that points.
    g = [(ball((0, 0, 0), (0.17, 0.13, 0.085)), "glove", 0), (stick((0.10, 0.075, -0.01), (0.33, 0.085, -0.03), 0.046, 0.042), "glove", 0.03), (stick((0.33, 0.085, -0.03), (0.52, 0.075, -0.03), 0.042, 0.032), "glove", 0.015),
         (stick((-0.02, 0.10, -0.04), (0.13, 0.19, -0.09), 0.046, 0.036), "glove", 0.03), (stick((0.13, 0.19, -0.09), (0.21, 0.17, -0.10), 0.036, 0.030), "glove", 0.01)]
    for i in range(3):
        y = 0.005 - i * 0.068
        g += [(stick((0.09, y, -0.02), (0.19 - i * 0.012, y - 0.005, -0.07), 0.042, 0.040), "glove", 0.02), (stick((0.19 - i * 0.012, y - 0.005, -0.07), (0.07, y - 0.004, -0.125), 0.038, 0.034), "glove", 0.012)]
    m = sculpt(g, 0.0085, 2600, smooth=60)
    n_ = 30
    rows = [[(x, math.cos(t) * r * (1 + w * math.sin(t * 9)), math.sin(t) * r * 0.7 * (1 + w * math.sin(t * 9))) for t in np.arange(n_) / n_ * TAU] for r, x, w in ((0.11, -0.13, 0), (0.17, -0.16, 0.08), (0.21, -0.17, 0.10))]
    m = m + sheet(lambda u, w: rows[int(round(w * 2))][int(round(u * n_)) % n_], n_, 2, "lace", wrap=True, smooth=40)
    m = m + tube([(-0.12, 0, 0), (-0.25, -0.01, 0), (-0.55, -0.05, 0.02)], [0.12, 0.15, 0.20], 16, "sleeve", flat=0.8)
    return woodcut(m.moved((0, 0, 0), turn(z=10)), 0, 4, lines=36, seed=9)


def pic_photo():
    # A lambe-lambe: the wooden box camera of the photographers on the square.
    m = block((0, 0.62, 0.02), (0.56, 0.52, 0.50), "wood", None, 0.02) + block((0, 0.62, -0.25), (0.44, 0.40, 0.05), "steel2", None, 0.01)
    for d in (-1, 1):
        m = m + block((d * 0.285, 0.62, 0.02), (0.02, 0.07, 0.52), "brass", None, 0.005) + block((d * 0.22, 0.62, -0.235), (0.05, 0.53, 0.05), "brass", None, 0.005)
    ring = lambda r0, r1, z0, z1, mat: tube([(0, 0.62, z0), (0, 0.62, z1)], [r0, r1], 26, mat)
    m = m + ring(0.17, 0.17, -0.26, -0.32, "brass") + ring(0.135, 0.145, -0.32, -0.47, "steel") + ring(0.165, 0.165, -0.45, -0.52, "brass") + ring(0.125, 0.125, -0.51, -0.525, "ink")
    m = m + sculpt([(ball((0.045, 0.67, -0.525), (0.035, 0.030, 0.012)), "white", 0)], 0.006, 200)
    # The cloth he hides under.
    n_, w_ = 26, 10
    def cloth(u, w):
        a = (u - 0.5) * math.pi * 1.25
        fall = w * 0.62
        r = 0.31 + 0.10 * w + 0.025 * math.sin(u * 40) * w
        return (math.sin(a) * r, 0.90 - (1 - math.cos(a)) * 0.10 - fall * (0.35 + 0.65 * abs(math.sin(a))), 0.10 + math.cos(a) * r * 0.9 + 0.10 * w)
    m = m + sheet(cloth, n_, w_, "cloth2", smooth=40) + block((0, 0.90, 0.10), (0.60, 0.03, 0.42), "cloth2", None, 0.01)
    for x, z in ((-0.42, -0.30), (0.42, -0.30), (0.0, 0.55)):
        m = m + tube([(x * 0.35, 0.36, z * 0.35), (x, -0.62, z)], [0.036, 0.026], 8, "wood")
    return woodcut(m, 28, 6, lines=34, seed=21, light=(-0.6, 0.6, -0.55))


def pic_report():
    m = block((0, 0, 0), (1.0, 0.66, 0.03), "bone", None, 0.01)
    for d in (-1, 1):
        m = m + hull([v(d * 0.5, 0.33, -0.017), v(d * 0.5, -0.33, -0.017), v(d * 0.06, -0.02, -0.040), v(d * 0.49, 0, -0.012)], "bone")
    m = m + hull([v(-0.5, 0.33, -0.020), v(0.5, 0.33, -0.020), v(0, -0.06, -0.060), v(0, 0.3, -0.012)], "white")
    m = m + sculpt([(ball((0, -0.05, -0.06), (0.115, 0.11, 0.03)), "red", 0), (ball((0.08, -0.10, -0.06), (0.05, 0.05, 0.025)), "red", 0.03), (hoop((0, -0.05, -0.082), (0.075, 0.075), 0.010, turn(x=90)), "white", 0.0),
                    (ball((0, -0.05, -0.09), (0.03, 0.045, 0.012)), "ink", 0)], 0.010, 900)
    q = curve([(0.28, 0.05, -0.12), (0.44, 0.34, -0.14), (0.52, 0.66, -0.10)], 8)
    m = m + tube(q, 0.010, 6, "white")
    k = len(q)
    for i in range(3, k - 1):
        for d in (-1, 1):
            t = (i - 3) / (k - 4)
            l = 0.13 * math.sin(math.pi * (0.15 + 0.8 * t))
            u = (q[i + 1] - q[i]) / np.linalg.norm(q[i + 1] - q[i])
            side = np.cross(u, v(0, 0, 1)) * d
            m = m + hull([q[i], q[i + 1], q[i + 1] + side * l + u * 0.08, q[i] + side * l * 0.9 + u * 0.05, q[i] + v(0, 0, 0.01)], "bone")
    return woodcut(m.moved((0, 0, 0), turn(z=-8)), -8, 10, lines=34, seed=10, light=(-0.5, 0.75, -0.7))


def pic_leave():
    m = sculpt([(ball((0.10, 0.62, 0.5), 0.40), "white", 0), (ball((-0.10, 0.70, 0.12), (0.30, 0.34, 0.30)), "", 0, "cut")], 0.02, 1500)
    r = random.Random(6)
    x = -0.95
    while x < 0.95:
        w, h, z = r.uniform(0.20, 0.34), r.uniform(0.30, 0.62) - 0.2 * abs(x), r.uniform(-0.05, 0.05)
        m = m + block((x + w / 2, h / 2 - 0.35, z), (w, h, 0.3), r.choice(["cloth0", "wood", "cloth2"]))
        t = h - 0.35
        m = m + hull([v(x - 0.02, t, z - 0.17), v(x + w + 0.02, t, z - 0.17), v(x - 0.02, t, z + 0.17), v(x + w + 0.02, t, z + 0.17), v(x + w / 2, t + 0.13, z - 0.15), v(x + w / 2, t + 0.13, z + 0.15)], "red")
        for i in range(2):
            for j in range(2):
                if t - 0.10 - j * 0.17 > -0.25:
                    m = m + block((x + w * (0.3 + 0.4 * i), t - 0.10 - j * 0.17, z - 0.151), (w * 0.2, 0.09, 0.01), "white" if r.random() < 0.55 else "ink")
        x += w + 0.01
    return woodcut(m, 0, 4, night=True, lines=30, seed=11, chips=360, zoom=(0, 0.28, 1.75), light=(-0.3, 0.6, -0.8))


def pic_damage():
    # A peixeira, the long knife everybody has.
    p = [(-0.60, 0.03), (0.30, 0.11), (0.52, 0.09), (0.70, -0.02), (0.30, -0.085), (-0.60, -0.075)]
    blade = hull([v(x, y, 0) for x, y in p[:4]] + [v(x, y, z) for x, y in ((-0.6, 0.02), (0.3, 0.09), (0.5, 0.07)) for z in (-0.018, 0.018)] + [v(x, y, 0) for x, y in p[4:]], "bone")
    m = blade + tube([(-0.60, -0.02, 0), (-0.72, -0.03, 0), (-0.86, -0.01, 0), (-1.0, -0.06, 0)], [0.062, 0.070, 0.058, 0.080], 12, "wood", flat=0.6)
    m = m + tube([(-0.57, -0.02, 0), (-0.63, -0.02, 0)], 0.082, 12, "brass", flat=0.6)
    for x in (-0.72, -0.86):
        m = m + sculpt([(ball((x, -0.022, -0.04), 0.018), "white", 0)], 0.006, 60)
    drops = [(ball((0.62, -0.20, 0), (0.035, 0.055, 0.035)), "red", 0), (stick((0.62, -0.16, 0), (0.62, -0.09, 0), 0.02, 0.004), "red", 0.02), (ball((0.42, -0.34, 0), (0.028, 0.045, 0.028)), "red", 0), (stick((0.42, -0.31, 0), (0.42, -0.25, 0), 0.016, 0.004), "red", 0.02)]
    return woodcut(m.moved((0, 0, 0), turn(z=38)) + sculpt(drops, 0.009, 500), 180, 0, lines=34, seed=12, light=(-0.5, 0.45, -0.75))


def pic_rate():
    # An alfaia: the big drum of maracatu.
    m = tube([(0, -0.34, 0), (0, 0.34, 0)], 0.42, 26, lambda a, b: "cloth0" if int(a * 13) % 2 else "trim")
    for y in (-0.34, 0.34):
        m = m + tube([(0, y - 0.045, 0), (0, y + 0.045, 0)], 0.455, 26, "wood")
    m = m + tube([(0, 0.385, 0), (0, 0.392, 0)], 0.40, 26, "white")
    for i in range(13):
        a, b = i / 13 * TAU, (i + 0.5) / 13 * TAU
        c = (i + 1) / 13 * TAU
        q = lambda t, y: v(math.cos(t) * 0.455, y, math.sin(t) * 0.455)
        m = m + tube([q(a, 0.30), q(b, -0.30)], 0.013, 5, "white") + tube([q(b, -0.30), q(c, 0.30)], 0.013, 5, "white")
    for d in (-1, 1):
        a, b = v(d * 0.62, 0.95, -0.25), v(-d * 0.10, 0.43, -0.12)
        m = m + tube([a, b], [0.035, 0.028], 9, "wood") + sculpt([(ball(b, 0.055), "wood", 0)], 0.012, 150)
    return woodcut(m, 0, 24, lines=30, seed=13)


def pic_handling():
    m = open_hand().moved((0, 0, 0), turn(z=-6))
    for i in range(3):
        a = 0.35 + i * 0.42
        c = v(math.cos(a) * 0.17, 0.10 + math.sin(a) * 0.14, -0.03)
        m = m + tube([c, c + v(math.sin(a) * -0.01, 0.0, 0) + v(math.cos(a), math.sin(a), 0) * 0.055], [0.019, 0.019], 12, "red") + tube([c - v(math.cos(a), math.sin(a), 0) * 0.018, c], [0.022, 0.021], 12, "brass")
    return woodcut(m, 180, 0, lines=34, seed=14, light=(-0.6, 0.5, -0.6))


def pic_crit_chance():
    m = eye((0, 0, 0), 0.42)
    for i in range(18):
        a = i / 18 * TAU
        r = 0.60 + 0.06 * abs(math.sin(a))
        c, s = math.cos(a), math.sin(a)
        l = 0.26 if i % 2 else 0.16
        t = v(-s, c, 0) * 0.035
        p = v(c * r, s * r * 0.86, 0)
        m = m + hull([p - t, p + t, p + v(0, 0, -0.03), p + v(c, s, 0) * l], "trim")
    return woodcut(m, 0, 0, lines=34, seed=15, chips=120)


def skull(jaw=0.0):
    c = [(ball((0, 0.16, 0.05), (0.36, 0.35, 0.40)), "bone", 0), (box((0, -0.10, -0.13), (0.20, 0.11, 0.17), 0.07), "bone", 0.10), (ball((-0.21, 0.0, -0.20), (0.10, 0.06, 0.10)), "bone", 0.05), (ball((0.21, 0.0, -0.20), (0.10, 0.06, 0.10)), "bone", 0.05),
         (path(curve([(-0.27, 0.17, -0.25), (-0.14, 0.215, -0.33), (0, 0.17, -0.35), (0.14, 0.215, -0.33), (0.27, 0.17, -0.25)], 4), 0.040), "bone", 0.05)]
    for d in (-1, 1):
        c.append((ball((d * 0.145, 0.075, -0.33), (0.105, 0.095, 0.13), turn(z=d * -10)), "ink", 0.015, "cut"))
        c.append((stick((d * 0.018, -0.02, -0.42), (d * 0.035, -0.075, -0.40), 0.020, 0.028), "ink", 0.01, "cut"))
    c.append((path(curve([(0.05, 0.50, -0.02), (0.09, 0.40, -0.18), (0.05, 0.34, -0.24), (0.11, 0.27, -0.29)], 3), 0.008), "ink", 0.0, "cut"))
    m = sculpt(c, 0.016, 3200, smooth=60)
    low = [(path(curve([(-0.24, -0.06 - jaw * 0.3, 0.0), (-0.21, -0.27 - jaw, -0.10), (-0.10, -0.33 - jaw, -0.27), (0.10, -0.33 - jaw, -0.27), (0.21, -0.27 - jaw, -0.10), (0.24, -0.06 - jaw * 0.3, 0.0)], 4), 0.055), "bone", 0), (ball((0, -0.34 - jaw, -0.27), (0.10, 0.06, 0.06)), "bone", 0.05)]
    m = m + sculpt(low, 0.016, 1200, smooth=60)
    for i in range(8):
        x = (i - 3.5) * 0.043
        z = -0.32 + 2.4 * x * x
        m = m + block((x, -0.205, z), (0.036, 0.075, 0.04), "teeth", turn(y=-95 * x), 0.008) + block((x, -0.265 - jaw, z + 0.01), (0.034, 0.060, 0.035), "teeth", turn(y=-95 * x), 0.008)
    return m


def pic_crit_damage():
    return woodcut(skull(), 22, 4, lines=34, seed=16)


def pic_reach():
    return woodcut(read("head_0"), 80, 0, lines=36, seed=17, light=(-0.7, 0.6, -0.3))


def pic_capacity():
    m = Mesh()
    for i, (x, z, a) in enumerate(((-0.27, 0.06, 5), (0.27, 0.08, -6), (0.0, -0.10, 0))):
        s = tube([(0, 0, 0), (0, 0.03, 0)], 0.135, 18, "brass") + tube([(0, 0.03, 0), (0, 0.24, 0)], 0.118, 18, "brass") + tube([(0, 0.24, 0), (0, 0.70, 0), (0, 0.74, 0)], [0.120, 0.120, 0.095], 18, "red")
        s = s + tube([(0, 0.74, 0), (0, 0.745, 0)], 0.06, 14, "ink")
        m = m + s.moved((x, 0, z), turn(z=a))
    return woodcut(m, 0, 10, lines=30, seed=18)


def pic_shove():
    return woodcut(read("head_2"), 14, 2, lines=36, seed=19)


def pic_speed():
    # A leather sandal with a wing.
    m = sculpt([(box((0, -0.03, 0), (0.42, 0.028, 0.13), 0.02), "leather2", 0), (ball((-0.32, 0.0, 0), (0.16, 0.04, 0.15)), "leather2", 0.05), (ball((0.30, 0.0, 0), (0.18, 0.045, 0.14)), "leather2", 0.05),
                (path(curve([(-0.28, 0.0, -0.13), (-0.24, 0.13, -0.06), (-0.24, 0.13, 0.06), (-0.28, 0.0, 0.13)], 6), 0.030), "wood", 0.01), (path(curve([(-0.08, 0.0, -0.13), (-0.10, 0.16, -0.06), (-0.10, 0.16, 0.06), (-0.08, 0.0, 0.13)], 6), 0.030), "wood", 0.01),
                (path(curve([(0.36, 0.0, -0.10), (0.42, 0.20, -0.06), (0.42, 0.20, 0.06), (0.36, 0.0, 0.10)], 6), 0.028), "wood", 0.01), (path(curve([(-0.24, 0.13, 0), (-0.10, 0.17, 0), (0.12, 0.20, 0), (0.42, 0.21, 0)], 6), 0.024), "wood", 0.01)], 0.012, 2400)
    for i in range(7):
        a = math.radians(100 - i * 17)
        l = 0.62 - i * 0.055
        o = v(0.26 + i * 0.022, 0.10 + 0.00 * i, -0.15 - i * 0.004)
        d = v(math.cos(a), math.sin(a), 0)
        s = v(-d[1], d[0], 0) * 0.052
        m = m + hull([o - s * 0.5, o + s * 0.5, o + d * l * 0.7 + s, o + d * l * 0.7 - s, o + d * l, o + d * l * 0.5 + v(0, 0, -0.02)], "white" if i % 2 else "trim")
    return woodcut(m.moved((0, 0, 0), turn(z=12)), 0, 10, lines=32, seed=20)


def pic_health():
    h = [(ball((-0.15, 0.12, 0), (0.215, 0.215, 0.18)), "red", 0), (ball((0.15, 0.12, 0), (0.215, 0.215, 0.18)), "red", 0.03), (ball((0, -0.06, 0), (0.24, 0.22, 0.17)), "red", 0.10), (stick((0, -0.10, 0), (0, -0.40, 0), 0.14, 0.02), "red", 0.12)]
    m = sculpt(h, 0.014, 2000, smooth=60)
    # Thorns around it and a flame on top, like the ones people leave in churches.
    ring = [v(math.cos(a) * 0.35, 0.03 + 0.03 * math.sin(a * 3), math.sin(a) * 0.20) for a in np.arange(41) / 40 * TAU]
    m = m + tube(ring, 0.022, 7, "wood", caps=False) + tube([p + v(0, 0.045 * math.sin(i * 1.3), 0) for i, p in enumerate(ring)], 0.016, 6, "wood", caps=False)
    for i in range(0, 40, 3):
        p = ring[i]
        o = v(p[0], 0, p[2]) / np.linalg.norm(v(p[0], 0, p[2]))
        m = m + tube([p, p + o * 0.05 + v(0, 0.075 * (-1) ** i, 0)], [0.016, 0.002], 5, "white")
    for x, s in ((0, 0.95), (-0.10, 0.62), (0.10, 0.62)):
        m = m + flame((x, 0.30, 0), s)
    return woodcut(m, 0, 4, lines=32, seed=21)


def pic_wax():
    m = candle((0, 0, -0.05), 0.62, 1.0) + candle((-0.30, 0, 0.08), 0.40, 1.0) + candle((0.30, 0, 0.08), 0.26, 1.0)
    return woodcut(m, 0, 8, lines=30, seed=22, chips=160)


def pic_luck():
    p = curve([(-0.24, -0.42, 0), (-0.36, -0.08, 0), (-0.27, 0.27, 0), (0, 0.41, 0), (0.27, 0.27, 0), (0.36, -0.08, 0), (0.24, -0.42, 0)], 6)
    m = sculpt([(path(p, 0.095), "steel", 0), (box((0, 0, 0.085), (0.6, 0.6, 0.05)), "", 0, "cut"), (box((0, 0, -0.085), (0.6, 0.6, 0.045)), "", 0, "cut"), (path(p, 0.022), "steel", 0)] + [(ball(v(*p[i]) + v(0, 0, -0.045), (0.020, 0.030, 0.03)), "ink", 0, "cut") for i in (4, 9, 14, 22, 27, 32)], 0.012, 2400)
    for i in range(5):
        a = math.pi / 2 + i / 5 * TAU
        q = lambda t, r: v(math.cos(t) * r, math.sin(t) * r - 0.04, 0)
        m = m + hull([v(0, -0.04, -0.05), q(a, 0.17), q(a + TAU / 10, 0.07), v(0, -0.04, 0.02)], "white") + hull([v(0, -0.04, -0.05), q(a, 0.17), q(a - TAU / 10, 0.07), v(0, -0.04, 0.02)], "trim")
    return woodcut(m, 0, 4, lines=32, seed=23)


def pic_difficulty():
    """More of them than you want."""
    m = Mesh()
    for k, x, y, z, yaw, s in ((3, 0.0, 0.0, 0.0, 0, 0.62), (0, -0.50, -0.02, 0.30, 16, 0.95), (1, 0.52, -0.04, 0.32, -14, 0.95), (2, -0.28, 0.46, 0.62, 8, 0.80), (4, 0.34, 0.50, 0.66, -10, 0.80)):
        m = m + read("head_%d" % k).moved((x, y, z), turn(y=yaw), s)
    return woodcut(m, 0, 2, lines=38, seed=24, chips=130)


def pic_won():
    face = [(ball((0, 0, 0), (0.40, 0.40, 0.20)), "trim", 0), (path(curve([(-0.17, -0.12, -0.17), (0, -0.19, -0.19), (0.17, -0.12, -0.17)], 5), 0.028), "red", 0.01), (stick((0, 0.06, -0.18), (0, -0.05, -0.24), 0.028, 0.045), "trim", 0.03)]
    for d in (-1, 1):
        face += [(ball((d * 0.14, 0.09, -0.19), (0.062, 0.032, 0.04)), "ink", 0.01, "cut"), (path(curve([(d * 0.05, 0.16, -0.19), (d * 0.14, 0.19, -0.17), (d * 0.24, 0.14, -0.15)], 4), 0.018), "brow", 0.01), (ball((d * 0.22, -0.05, -0.13), (0.07, 0.06, 0.05)), "cheek", 0.02)]
    m = sculpt(face, 0.013, 2600, smooth=60)
    for i in range(24):
        a = i / 24 * TAU
        c, s = math.cos(a), math.sin(a)
        l = 0.36 if i % 2 else 0.22
        t = v(-s, c, 0) * 0.050
        p = v(c, s, 0) * 0.44
        m = m + hull([p - t, p + t, p + v(0, 0, -0.05), p + v(c, s, 0) * l + (v(-s, c, 0) * 0.06 if i % 2 else 0)], "trim" if i % 2 else "red")
    return woodcut(m, 0, 0, lines=34, seed=24, chips=200, rays=True, light=(-0.35, 0.45, -0.85))


def pic_killed():
    m = skull(0.05)
    h = lathe([(t / 7 * 0.72, 0.29 * (1 - t / 7) ** 0.9 + 0.01) for t in range(8)], 16, ["trim", "cloth0", "skin", "cloth0", "skin", "cloth0", "skin"], smooth=25)
    h.pos[:, 0] += 0.22 * (h.pos[:, 1] / 0.72) ** 2
    m = m + h.moved((0.03, 0.42, 0.06), turn(-10, 0, -12)) + sculpt([(ball((0.40, 1.06, 0.18), 0.075), "white", 0)], 0.018, 160)
    m = m + candle((-0.62, -0.42, -0.05), 0.16, 1.0)
    return woodcut(m, 16, 4, lines=36, seed=25, night=True, chips=300, light=(0.75, 0.25, -0.6))


def pic_unmasked():
    m = read("neighbour")
    mask = read("head_1").moved((0.50, 1.06, -0.32), turn(z=14) @ turn(y=-14), 0.62)
    m = m + mask
    return woodcut(m, 6, 0, lines=44, seed=26, night=True, zoom=(0.17, 1.50, 0.98), chips=200, light=(-0.6, 0.35, -0.7))


# ---------- which night ----------

def crowd_of(all, seed, **k):
    m = None
    for kind, x, z, l, r, yaw in all:
        q = person(kind, l, r).moved((x, 0, z), turn(y=yaw))
        m = q if m is None else m + q
    return woodcut(m, 0, 3, lines=40, seed=seed, chips=130, **k)


def pic_tonight():
    """The King's float at night, over the roofs."""
    return woodcut(read("king_float"), 180, 6, night=True, lines=34, seed=70, chips=420, rays=True, fill=0.92, light=(-0.4, 0.5, -0.8))


def pic_long_0():
    return woodcut(candle((0, 0, 0), 0.24, 1.0), 0, 6, lines=26, seed=71, chips=60, zoom=(0, 0.36, 1.05))


def pic_long_1():
    return woodcut(candle((0, 0, 0), 0.42, 1.0), 0, 6, lines=26, seed=72, chips=60, zoom=(0, 0.36, 1.05))


def pic_long_2():
    return woodcut(candle((0, 0, 0), 0.58, 1.0), 0, 6, lines=26, seed=73, chips=60, zoom=(0, 0.36, 1.05))


def pic_fuller():
    return crowd_of([(0, -0.95, 0.7, (0, 100), (0, 20), 10), (1, 0.95, 0.7, (0, 30), (0, 120), -8), (2, 0.05, 0.9, (0, 130), (0, 130), 0), (1, -0.55, 0, (0, 20), (0, 130), 14), (0, 0.55, 0, (0, 120), (0, 10), -14)], 74, zoom=(0, 1.35, 2.75))


def pic_early():
    return crowd_of([(3, -0.42, 0, (0, 20), (0, 30), 12), (2, 0.62, 0.4, (0, 100), (0, 125), -12)], 75, rays=True, night=True, zoom=(0, 1.25, 2.7))


def pic_dressed():
    m = person(0, (0, 40), (0, 130)) + read("dress_pot").moved((0, 1.45, 0)) + read("dress_crackers")
    return woodcut(m, 14, 2, lines=36, seed=76, chips=130, zoom=(0, 1.35, 1.75))


def pic_tricks():
    m = read("head_5")
    return woodcut(m, 16, 2, lines=34, seed=77, chips=130, fill=0.84, rays=True)


def pic_again():
    """Somebody who was down gets up."""
    m = read("head_6").moved((0, 0, 0), turn(z=-34))
    return woodcut(m, 10, 6, lines=34, seed=78, chips=160, fill=0.84, night=True)


def pic_two():
    m = read("head_5").moved((-0.42, 0, 0), turn(y=-34)) + read("head_6").moved((0.42, -0.05, 0.1), turn(y=34))
    return woodcut(m, 0, 2, lines=36, seed=79, chips=130, fill=0.96)


def pic_command():
    return woodcut(read("head_6"), -10, 2, lines=34, seed=86, chips=130, fill=0.84, rays=True)


def pic_short():
    return woodcut(candle((0, 0, 0), 0.07, 1.15), 0, 12, lines=26, seed=80, chips=80, fill=0.78)


def pic_stays():
    return woodcut(read("neighbour"), -24, 0, lines=44, seed=81, night=True, zoom=(0, 1.56, 0.72), chips=160, light=(0.7, 0.3, -0.6))


def pic_no_mercy():
    """A wick with only smoke on it."""
    w = read("wax").moved((0, 0, 0))
    w.pos = w.pos * v(1, 0.30, 1)
    top = w.pos[:, 1].max()
    p = curve([(0, top, 0), (0.05, top + 0.12, 0), (-0.07, top + 0.24, 0), (0.06, top + 0.38, 0), (-0.02, top + 0.52, 0)], 7)
    m = w + read("plate") + tube([(0, top - 0.02, 0), (0.01, top + 0.05, 0)], 0.012, 6, "ink") + tube(p, list(np.linspace(0.012, 0.045, len(p))), 9, "white")
    return woodcut(m, 0, 6, lines=26, seed=82, night=True, chips=200, fill=0.84)


def pic_two_parts():
    m = read("on_brass_horn").moved((0, 0, 0))
    m.pos -= (m.pos.min(0) + m.pos.max(0)) / 2
    m.pos /= np.abs(m.pos).max()
    n = read("on_riding_crop").moved((0, 0, 0), turn(x=80))
    n.pos -= (n.pos.min(0) + n.pos.max(0)) / 2
    n.pos /= np.abs(n.pos).max()
    return woodcut(m.moved((-0.5, 0.35, 0), turn(z=20), 0.62) + n.moved((0.42, -0.05, 0), turn(z=-24)), 0, 6, lines=30, seed=83, chips=100, fill=0.90)


def pic_no_shop():
    m = read("sign_shop")
    m.pos -= (m.pos.min(0) + m.pos.max(0)) / 2
    m.pos /= np.abs(m.pos).max()
    for a in (24, -24):
        m = m + block((0, 0, 0), (2.3, 0.24, 0.10), "white").moved((0, 0, -0.75 - a * 0.002), turn(z=a))
    return woodcut(m, 0, 2, lines=30, seed=84, chips=110, fill=0.92)


def pic_red_doors():
    return woodcut(read("sign_cursed"), 0, 2, lines=30, seed=85, chips=110, fill=0.90)


# ---------- paper and wood for the menus ----------

def edge_of(h, w, seed, deep, fine=9):
    """How far each dot is from a torn edge."""
    y, x = np.mgrid[0:h, 0:w]
    d = np.minimum(np.minimum(x, w - 1 - x), np.minimum(y, h - 1 - y)).astype(float)
    return d - deep * (soft((h, w), fine, seed) * 0.5 + soft((h, w), fine * 5, seed + 1) * 0.8)


def paper(h, w, seed, deep):
    """Cheap paper that has been handled a lot. Grey is its colour, alpha where it is."""
    r = np.random.default_rng(seed)
    d = edge_of(h, w, seed, deep)
    a = np.clip(d - 1, 0, 1)
    g = 0.93 + (soft((h, w), 2.2, seed + 2) - 0.5) * 0.07 + (soft((h, w), 60, seed + 3) - 0.5) * 0.10
    # Fibres.
    f = np.zeros((h, w), bool)
    for _ in range(h * w // 1500):
        t = r.uniform(0, TAU)
        stroke(f, (r.uniform(0, w), r.uniform(0, h)), (math.cos(t), math.sin(t)), r.uniform(5, 16), r.uniform(0.5, 0.9))
    g -= f * 0.07
    # Dark and soft at the edges, and a few old stains.
    g -= 0.24 * np.exp(-np.maximum(d, 0) / 9) + 0.10 * np.exp(-np.maximum(d, 0) / 46)
    # Rings and spots where something wet stood, never quite round.
    y, x = np.mgrid[0:h, 0:w].astype(float)
    y += (soft((h, w), 60, seed + 6) - 0.5) * 60 + (soft((h, w), 17, seed + 7) - 0.5) * 14
    x += (soft((h, w), 60, seed + 8) - 0.5) * 60 + (soft((h, w), 17, seed + 9) - 0.5) * 14
    for _ in range(6):
        q = np.hypot(x - r.uniform(0, w), y - r.uniform(0, h)) - r.uniform(20, 120)
        k = r.uniform(0.3, 1.0)
        g -= k * (0.035 / (1 + np.exp(np.clip(q / 3, -50, 50))) + 0.055 * np.exp(-(q / 3.0) ** 2) + 0.03 * np.exp(-np.maximum(-q, 0) / 14) * (q < 0))
    return g, a


def sheet_paper():
    g, a = paper(900, 900, 40, 7)
    return g, a


def booklet():
    h, w = 800, 600
    g, a = paper(h, w, 50, 5)
    y, x = np.mgrid[0:h, 0:w]
    # Folded on the left, with two staples, and a crease across.
    g -= 0.30 * np.exp(-((x - 16) / 5.0) ** 2) + 0.10 * np.exp(-((x - 30) / 14.0) ** 2)
    line = h * 0.52 + 6 * (soft((h, w), 70, 9) - 0.5)
    g += 0.07 * np.exp(-((y - line) / 2.0) ** 2) - 0.12 * np.exp(-((y - line - 4) / 3.0) ** 2)
    for q in (0.22, 0.78):
        g[(np.abs(x - 16) < 2.4) & (np.abs(y - h * q) < 20)] = 0.30
    # The page under it.
    return g, a


def solid():
    """A block of ink with rough edges. Stretched from its middle."""
    h, w = 128, 256
    d = edge_of(h, w, 60, 7, 6)
    a = np.clip(d * 0.7, 0, 1)
    thin = soft((h, w), 2.6, 61) * 0.6 + soft((h, w), 34, 62) * 0.4
    a *= 1 - np.clip((thin - 0.72) * 12, 0, 1) * 0.5
    return np.ones((h, w)), a


def frame():
    """Only the edge of it."""
    h, w = 256, 256
    d = edge_of(h, w, 70, 5, 7)
    a = np.clip(d * 0.7, 0, 1) * np.clip((15 - d) * 0.7, 0, 1)
    a = np.maximum(a, np.clip((d - 20) * 0.7, 0, 1) * np.clip((25 - d) * 0.7, 0, 1))
    thin = soft((h, w), 2.6, 71) * 0.6 + soft((h, w), 34, 72) * 0.4
    return np.ones((h, w)), a * (1 - np.clip((thin - 0.70) * 12, 0, 1) * 0.6)


def pin():
    """The clothespin that holds a booklet."""
    m = Mesh()
    for d in (-1, 1):
        m = m + sculpt([(box((d * 0.055, 0, 0), (0.045, 0.40, 0.07), 0.015), "wood", 0), (stick((0, 0.02, -0.2), (0, 0.02, 0.2), 0.045), "", 0, "cut"), (stick((0, -0.20, -0.2), (0, -0.20, 0.2), 0.030), "", 0, "cut")], 0.008, 900)
    m = m + tube([(-0.12, 0.02, -0.075), (0.12, 0.02, -0.075)], 0.018, 7, "steel") + tube([(-0.12, 0.05, -0.075), (0.12, 0.05, -0.075)], 0.014, 7, "steel")
    ink, on = woodcut(m, 0, 0, lines=26, n=512, seed=30, chips=0, fill=0.94)
    return ink[:, 170:342], on[:, 170:342]


def print_mask(name):
    yaw = {"buzzard": 34, "eel": 40, "runaway": 34, "butcher": 14, "cheat": -10, "fallen": -12}.get(name, 12)
    return woodcut(things.MASKS[name](), yaw, 4, lines=34, seed=40 + len(name), chips=110, fill=0.92)


def print_part(f):
    # Long thin things look best from the side, and need fewer lines.
    yaw, pitch = {"both_barrels": (14, 10), "brass_horn": (0, 6), "spinning_top": (0, 14), "ejector_seat": (28, 14), "spur": (0, 14), "skid_plate": (22, 26), "short_goodbye": (10, 8)}.get(f.__name__, (0, 4))
    m = f()
    # Cards look at things from the other side than the models do.
    return woodcut(m, yaw, pitch, lines=32, seed=60 + len(f.__name__), chips=150, fill=0.90)


def pic_hook():
    return woodcut(things.hook(), 0, 2, lines=30, seed=50)


def pic_drink():
    return woodcut(things.drink(), 0, 14, lines=30, seed=51)


def pic_item_snuffer():
    """The small prints of items that count something, next to the masks. Few lines, because they are tiny."""
    from cuts import lathe, limb, tube, curve
    m = lathe([(-0.36, 0.36), (-0.36, 0.43), (-0.26, 0.42), (-0.22, 0.35), (0.05, 0.24), (0.26, 0.12), (0.32, 0.13), (0.38, 0.11), (0.44, 0.001)], 10, "gold")
    m = m + tube(curve([(0.30, -0.14, 0), (0.46, -0.06, 0), (0.50, 0.12, 0), (0.58, 0.28, 0)], 4), 0.055, 7, "gold") + limb([(0.57, 0.26, 0), (0.70, 0.52, 0), (0.80, 0.72, 0)], [0.085, 0.075, 0.095], "wood", 7, 1)
    return woodcut(m, 0, 4, lines=17, n=256, seed=54, chips=0, fill=0.96)


def pic_item_tightrope():
    from cuts import lathe, limb, tube, curve
    m = tube([(-0.78, -0.40, 0), (0, -0.50, 0), (0.78, -0.40, 0)], 0.055, 6, "rope") + tube(curve([(-0.72, 0.00, -0.1), (0, 0.16, -0.1), (0.72, 0.00, -0.1)], 4), 0.050, 6, "wood")
    m = m + limb([(0, -0.46, 0), (0.02, -0.18, 0), (0, 0.06, 0)], [0.07, 0.10, 0.13], "cloth0", 7, 1) + limb([(0.04, 0.02, 0), (0.30, -0.16, 0)], [0.11, 0.06], "cloth0", 7, 1) + limb([(0, 0.02, 0), (0, 0.38, 0)], [0.13, 0.19], "cloth0", 7, 0.8)
    m = m + limb([(0, 0.40, 0), (0, 0.50, 0), (0, 0.64, 0), (0, 0.72, 0)], [0.06, 0.14, 0.14, 0.06], "skin", 9, 1)
    return woodcut(m, 0, 4, lines=17, n=256, seed=56, chips=0, fill=0.96)


def pic_item_coffin_springs():
    """The small print of Coffin Springs next to the masks."""
    from cuts import coffin_springs
    m, _ = coffin_springs()
    return woodcut(m, 0, 4, lines=17, n=256, seed=57, chips=0, fill=0.96)


def pic_stitch():
    return woodcut(things.stitch(), 0, 6, lines=26, seed=52, chips=0)


def pic_tooth():
    return woodcut(things.tooth(), 14, 6, lines=11, n=256, seed=53, chips=0, fill=0.94)


def pic_door_mask():
    return woodcut(read("head_1"), 12, 2, lines=28, seed=55, chips=90, fill=0.92)


SURFACES = {"sheet": sheet_paper, "booklet": booklet, "block": solid, "frame": frame, "pin": pin}

if __name__ == "__main__":
    only = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    os.makedirs(OUT, exist_ok=True)
    for name, f in SURFACES.items():
        if not only or name in only:
            png(os.path.join(OUT, name + ".png"), *f())
    for key, f in list(globals().items()):
        if key.startswith("pic_") and (not only or key[4:] in only):
            png(os.path.join(OUT, key[4:] + ".png"), *f())
    for name in things.MASKS:
        if not only or name in only:
            png(os.path.join(OUT, name + ".png"), *print_mask(name))
    for f in things.ITEMS:
        if not only or f.__name__ in only:
            png(os.path.join(OUT, f.__name__ + ".png"), *woodcut(f(), -14, 8, lines=24, seed=60, chips=60, fill=0.90))
    for f in things.PARTS:
        if not only or f.__name__ in only:
            png(os.path.join(OUT, f.__name__ + ".png"), *print_part(f))
