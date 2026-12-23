"""The borders that stitches sew onto a mask's card, and the paper tag that is tied to everything on the bench.
Grey is thread (or ink), alpha is cloth (or paper), like all other pictures in data/art.

    python tools/models/sewn.py
"""
import math, os, random
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/art")
W, H, K = 640, 900, 3
# The outer and inner edge of each band: left, top, right, bottom.
RINGS = {"out": ((9, 9, 631, 891), 45), "in": ((57, 69, 583, 550), 40)}


def wobble(points, r, by):
    return [(x + r.uniform(-by, by), y + r.uniform(-by, by)) for x, y in points]

def edge(box, r, by=1.4, step=9):
    """A cut edge, never quite straight."""
    x0, y0, x1, y1 = box
    p = [(x, y0) for x in np.arange(x0, x1, step)] + [(x1, y) for y in np.arange(y0, y1, step)] + [(x, y1) for x in np.arange(x1, x0, -step)] + [(x0, y) for y in np.arange(y1, y0, -step)]
    return wobble(p, r, by)

def along(box, d, gap):
    """Places along the middle of a band, evenly on every side, with the way they go."""
    x0, y0, x1, y1 = (box[0] + d, box[1] + d, box[2] - d, box[3] - d)
    c = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    for i in range(4):
        a, b = np.array(c[i], float), np.array(c[(i + 1) % 4], float)
        l = np.linalg.norm(b - a); n = max(round(l / gap), 1)
        for j in range(n):
            yield a + (b - a) * (j + 0.5) / n, (b - a) / l, j

def ring(kind, box, wide, seed):
    r = random.Random(seed)
    size = (W * K, H * K)
    cloth, thread = Image.new("L", size, 0), Image.new("L", size, 0)
    dc, dt = ImageDraw.Draw(cloth), ImageDraw.Draw(thread)
    sc = lambda pts: [(x * K, y * K) for x, y in pts]
    inner = (box[0] + wide, box[1] + wide, box[2] - wide, box[3] - wide)
    # Loose threads at both edges.
    for b, way in ((box, -1), (inner, 1)):
        for p, d, _ in along(b, 0, 5.5):
            n = np.array([-d[1], d[0]]) * way
            q = p + n * r.uniform(1.5, 7) + d * r.uniform(-3, 3)
            dc.line(sc([p, q]), fill=235, width=int(1.1 * K))
    dc.polygon(sc(edge(box, r)), fill=255)
    dc.polygon(sc(edge(inner, r)), fill=0)
    for p, d, _ in along(inner, 0, 5.5):
        n = np.array([-d[1], d[0]])
        dc.line(sc([p, p + n * r.uniform(1.5, 6) + d * r.uniform(-3, 3)]), fill=235, width=int(1.1 * K))
    a = np.asarray(cloth, float) / 255
    yy, xx = np.mgrid[0:H * K, 0:W * K] / K
    weave = 0.90 + 0.10 * np.sign(np.sin(xx * 2.2) * np.sin(yy * 2.2))
    if kind == 1:      # checks
        weave *= 1 - 0.26 * (np.floor(xx / 11) % 2) - 0.26 * (np.floor(yy / 11) % 2)
    elif kind == 2:    # stripes
        weave *= 1 - 0.42 * (np.floor((xx + yy) / 12) % 2)
    else:              # small dots, like the cheapest cotton
        weave *= 1 - 0.55 * (((xx + 7 * (np.floor(yy / 14) % 2)) % 14 - 7) ** 2 + (yy % 14 - 7) ** 2 < 5.5)
    a = a * weave
    # The thread.
    def line(p, q, w=5.0):
        for (x, y) in (p, q):
            dt.ellipse([(x - w / 2) * K, (y - w / 2) * K, (x + w / 2) * K, (y + w / 2) * K], fill=255)
        dt.line(sc([p, q]), fill=255, width=int(w * K))
    m = wide / 2
    if kind == 0:
        for p, d, _ in along(box, m, 27):
            n = np.array([-d[1], d[0]]) * r.uniform(-1.8, 1.8)
            line(p - d * 9 + n, p + d * 9 - n, 6.0)
    elif kind == 1:
        for p, d, _ in along(box, m, 25):
            n = np.array([-d[1], d[0]])
            j = r.uniform(-1, 1)
            line(p - d * 7.5 - n * (8.5 + j), p + d * 7.5 + n * (8.5 - j), 4.6); line(p + d * 7.5 - n * (8.5 - j), p - d * 7.5 + n * (8.5 + j), 4.6)
    else:
        for p, d, j in along(box, m, 15):
            n = np.array([-d[1], d[0]]) * (1 if j % 2 else -1)
            line(p - d * 10 - n * 10, p + d * 10 + n * 10, 4.2)
    t = np.asarray(thread.filter(ImageFilter.GaussianBlur(0.5 * K)), float) / 255
    # Twisted, so it isn't flat.
    t *= 0.86 + 0.14 * np.sin((xx - yy) * 1.9)
    return Image.fromarray(np.stack([t * 255, a * 255], -1).clip(0, 255).astype("u1"), "LA").resize((W, H), Image.LANCZOS)


def tag():
    """520 wide and 330 high, with its hole at the top."""
    w, h, k = 520, 330, 3
    r = random.Random(4)
    p = [(118, 6), (402, 6), (512, 84), (514, 322), (6, 324), (8, 84)]
    def cut(grow):
        m = Image.new("L", (w * k, h * k), 0)
        pts = []
        for i in range(len(p)):
            a, b = np.array(p[i], float), np.array(p[(i + 1) % len(p)], float)
            n = int(np.linalg.norm(b - a) / 11)
            pts += [tuple(a + (b - a) * j / n) for j in range(n)]
        mid = np.array([w / 2, h / 2])
        pts = [tuple((np.array(q) - mid) * (1 - 2 * grow / np.array([w, h])) + mid) for q in wobble(pts, r, 0.8)]
        ImageDraw.Draw(m).polygon([(x * k, y * k) for x, y in pts], fill=255)
        return np.asarray(m, float) / 255
    paper = cut(0)
    rim, line = paper - cut(4.5), cut(13) - cut(15.5)
    ink = Image.new("L", (w * k, h * k), 0); d = ImageDraw.Draw(ink)
    hole = Image.new("L", (w * k, h * k), 0); dh = ImageDraw.Draw(hole)
    c = lambda q: [(260 - q) * k, (38 - q) * k, (260 + q) * k, (38 + q) * k]
    d.ellipse(c(23), fill=255); d.ellipse(c(19), fill=0); d.ellipse(c(13), fill=255); dh.ellipse(c(9.5), fill=255)
    rng = np.random.default_rng(5)
    n = np.asarray(Image.fromarray((rng.random((h // 5, w // 5)) * 255).astype("u1")).resize((w * k, h * k), Image.BICUBIC), float) / 255
    g = np.maximum(np.maximum(rim, line * (0.75 + 0.6 * (n - 0.5))), np.asarray(ink, float) / 255)
    # Stains along the folds.
    g = np.maximum(g, 0.16 * np.clip((n - 0.62) * 5, 0, 1) * paper)
    a = paper * (1 - np.asarray(hole, float) / 255)
    return Image.fromarray(np.stack([(g * a).clip(0, 1) * 255, a * 255], -1).astype("u1"), "LA").resize((w, h), Image.LANCZOS)


if __name__ == "__main__":
    for kind in range(3):
        for name, (box, wide) in RINGS.items():
            ring(kind, box, wide, kind * 7 + wide).save(os.path.join(OUT, f"sewn_{kind}_{name}.png"), optimize=True)
    tag().save(os.path.join(OUT, "tag.png"), optimize=True)
