"""Words as low-poly pieces for slam.py: letters.py OUT.npz FONT WORD [seed] [wet=.3 most=2 tight=0]. Run with a python that has shapely and fontTools.
A / starts a new line. Every letter gives its own chiselled mesh, the blood on top of it, and where blood runs down from."""
import sys, os, numpy as np, shapely
from shapely.geometry import Polygon, Point, LineString, box
from shapely.ops import unary_union
from scipy.spatial import Delaunay
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
FONTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/fonts/")

def outline(gs, name, up, n=3):
    pen = DecomposingRecordingPen(gs); gs[name].draw(pen); rings, cur = [], []
    for op, a in pen.value:
        if op == "moveTo": cur = [a[0]]
        elif op == "lineTo": cur.append(a[0])
        elif op in ("qCurveTo", "curveTo"):
            p0 = np.array(cur[-1], float)
            if op == "curveTo": segs = [("c", *map(np.array, a))]
            else:
                pts = [np.array(q, float) for q in a]; segs = []
                for i, c in enumerate(pts[:-1]): segs.append(("q", c, (c + pts[i + 1]) / 2 if i < len(pts) - 2 else pts[-1]))
            for s in segs:
                for t in np.linspace(0, 1, n + 1)[1:]:
                    cur.append(tuple((1-t)**2*p0 + 2*t*(1-t)*s[1] + t*t*s[2]) if s[0] == "q" else tuple((1-t)**3*p0 + 3*t*(1-t)**2*s[1] + 3*t*t*(1-t)*s[2] + t**3*s[3]))
                p0 = np.array(cur[-1], float)
        else: rings.append(cur)
    g = Polygon()
    for r in sorted((Polygon(np.array(r) / up).buffer(0) for r in rings if len(r) > 2), key=lambda p: -p.area): g = g.symmetric_difference(r)
    return g.simplify(0.004)

def chisel(g, rng, step, high, rough, deep):
    """Faceted front, straight sides. Gives points and triangles, y up, the front looks to +z."""
    P, T = [], []
    for poly in (g.geoms if hasattr(g, "geoms") else [g]):
        if poly.area < 1e-4: continue
        poly = shapely.segmentize(poly, step * .8); rings = [np.array(r.coords)[:-1] for r in [poly.exterior, *poly.interiors]]
        edge = np.vstack(rings); x0, y0, x1, y1 = poly.bounds
        q = np.stack(np.meshgrid(np.arange(x0, x1, step), np.arange(y0, y1, step)), -1).reshape(-1, 2); q = q + rng.uniform(-.38, .38, q.shape) * step
        q = np.array([p for p in q if poly.contains(Point(p)) and poly.boundary.distance(Point(p)) > step * .38]).reshape(-1, 2)
        a = np.vstack([edge, q]); tri = Delaunay(a).simplices; tri = tri[[poly.buffer(1e-4).contains(Point(a[t].mean(0))) and Polygon(a[t]).area > 1e-7 for t in tri]]
        d = np.array([poly.boundary.distance(Point(p)) for p in q]) if len(q) else np.zeros(0)
        z = np.concatenate([np.zeros(len(edge)), high * np.clip(d / (step * 1.3), 0, 1) + rng.uniform(-rough, rough, len(d))])
        k = sum(map(len, P)); tri = np.array(tri); v = np.column_stack([a, z])
        e, g2 = a[tri[:, 1]] - a[tri[:, 0]], a[tri[:, 2]] - a[tri[:, 0]]; s = e[:, 0] * g2[:, 1] - e[:, 1] * g2[:, 0]; tri[s < 0] = tri[s < 0][:, ::-1]
        P.append(v); T.append(tri + k); k += len(v)
        for r in rings:
            n = len(r); f = np.column_stack([r, np.zeros(n)]); b = np.column_stack([r, np.full(n, -deep)]); i = np.arange(n); j = (i + 1) % n
            P.append(np.vstack([f, b])); T.append(np.vstack([np.column_stack([i, i + n, j]), np.column_stack([j, i + n, j + n])]) + k); k += 2 * n
    return (np.vstack(P), np.vstack(T)) if P else (np.zeros((0, 3)), np.zeros((0, 3), int))

def word(font, text, seed=1, tight=0.0, wet=.30, most=2, gap=.86):
    rng = np.random.default_rng(seed); f = TTFont(os.path.join(FONTS, font + ".ttf")); gs, cm, up = f.getGlyphSet(), f.getBestCmap(), f["head"].unitsPerEm
    out, n, wides = {}, 0, [sum(gs[cm[ord(c)]].width / up + tight for c in l) for l in text.split("/")]
    x, line_, down = (max(wides) - wides[0]) / 2, 0, 0.0
    for ch in text:
        if ch == "/":
            line_ += 1; down -= gap; x = (max(wides) - wides[line_]) / 2; continue
        name = cm[ord(ch)]; wide = gs[name].width / up
        if ch != " ":
            g = outline(gs, name, up); cx, cy = g.centroid.x, g.centroid.y
            g = shapely.affinity.translate(shapely.affinity.rotate(g, rng.uniform(-2.5, 2.5), (cx, cy)), x, down + rng.uniform(-.012, .012))
            x0, y0, x1, y1 = g.bounds; h = y1 - y0
            # The blood: everything above a wavy line, a little wider than the letter.
            w = np.linspace(x0 - .05, x1 + .05, 9); line = y1 - h * (wet + rng.uniform(-.13, .13, 9))
            coat = g.buffer(.012, join_style=2).intersection(Polygon([*zip(w, line), (x1 + .05, y1 + .1), (x0 - .05, y1 + .1)])).buffer(0)
            drips = []
            for px in rng.permutation(np.linspace(x0 + .03, x1 - .03, 7)):
                y = np.interp(px, w, line); hit = coat.intersection(LineString([(px, y0 - 1), (px, y1 + 1)]))
                if hit.is_empty or any(abs(px - d[0]) < .11 for d in drips) or len(drips) >= most: continue
                low = hit.bounds[1]; long = rng.uniform(.25, 1.0) ** 1.4
                drips.append((px, low + .03, (low - y0) * .5 + long * .62 * h * .9, rng.choice([.015, .022, .032]), rng.uniform(0, 1)))
            v, t = chisel(g, rng, .075, .030, .010, .20); out[f"v{n}"], out[f"t{n}"] = v, t
            v, t = chisel(coat, rng, .055, .030, .010, .235); out[f"bv{n}"], out[f"bt{n}"] = v, t; out[f"d{n}"] = np.array(drips).reshape(-1, 5); n += 1
        x += wide + tight
    out["n"] = n; out["wide"] = max(wides); return out
if __name__ == "__main__":
    np.savez(sys.argv[1], **word(sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 1, **{k: float(v) for k, v in (q.split('=') for q in sys.argv[5:])}))
