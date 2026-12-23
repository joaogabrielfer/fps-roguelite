import sys,os
R=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))+"/"
sys.path.insert(0,R+"tools/models")
import art
from art import *
def cut_all(m, yaw=0.0, pitch=8.0, light=(-0.55, 0.65, -0.55), lines=34, n=800, night=False, fill=0.86, seed=1, chips=230, zoom=None, grain=(0.25, 1.0, 0.2), rays=False):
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
    global LAST
    LAST=dict(on=on,ink=ink&on,chips=ink&~on,mark=mark,lit=lit,base=base,names=np.array(sorted(names)),edge=wide(jump&on,3))
    return ink, on



art.woodcut=cut_all
import things
for n in sys.argv[sys.argv.index("--")+1:]:
    getattr(art,"pic_"+n)(); d=LAST; np.savez_compressed(os.path.join(os.path.dirname(os.path.abspath(__file__)),n+".npz"),**d); print("CUT",n,d["names"])
