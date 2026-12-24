"""Sculpting with smooth shapes, inside Blender. Everything is in the game's own directions: y is up, -z is ahead."""
import math
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

try:
    import openvdb as vdb
except ImportError:
    import pyopenvdb as vdb


def v(*a):
    return np.array(a, dtype=float)


def turn(x=0.0, y=0.0, z=0.0):
    """A rotation from degrees, z first."""
    x, y, z = map(math.radians, (x, y, z))
    rx = np.array([[1, 0, 0], [0, math.cos(x), -math.sin(x)], [0, math.sin(x), math.cos(x)]])
    ry = np.array([[math.cos(y), 0, math.sin(y)], [0, 1, 0], [-math.sin(y), 0, math.cos(y)]])
    rz = np.array([[math.cos(z), -math.sin(z), 0], [math.sin(z), math.cos(z), 0], [0, 0, 1]])
    return ry @ rx @ rz


# ---------- distances to simple shapes ----------

def ball(c, r, rot=None):
    c, r = np.array(c, float), np.array([r] * 3 if np.isscalar(r) else r, float)

    def f(p):
        q = p - c
        if rot is not None:
            q = q @ rot
        a = np.linalg.norm(q / r, axis=-1)
        b = np.linalg.norm(q / (r * r), axis=-1)
        return a * (a - 1.0) / np.maximum(b, 1e-9)
    return f


def stick(a, b, ra, rb=None):
    a, b = np.array(a, float), np.array(b, float)
    rb = ra if rb is None else rb

    def f(p):
        ab = b - a
        t = np.clip(((p - a) @ ab) / max(ab @ ab, 1e-12), 0, 1)
        return np.linalg.norm(p - (a + t[..., None] * ab), axis=-1) - (ra + (rb - ra) * t)
    return f


def path(points, radii):
    n = len(points) - 1
    radii = [radii] * (n + 1) if np.isscalar(radii) else radii
    parts = [stick(points[i], points[i + 1], radii[i], radii[i + 1]) for i in range(n)]
    return lambda p: np.minimum.reduce([q(p) for q in parts])


def box(c, half, r=0.0, rot=None):
    c, half = np.array(c, float), np.array(half, float)

    def f(p):
        q = p - c
        if rot is not None:
            q = q @ rot
        q = np.abs(q) - (half - r)
        return np.linalg.norm(np.maximum(q, 0), axis=-1) + np.minimum(q.max(axis=-1), 0) - r
    return f


def hoop(c, big, small, rot=None):
    """A ring lying flat. `big` can be (x, z)."""
    c = np.array(c, float)
    big = (big, big) if np.isscalar(big) else big

    def f(p):
        q = p - c
        if rot is not None:
            q = q @ rot
        k = np.sqrt((q[..., 0] / big[0]) ** 2 + (q[..., 2] / big[1]) ** 2)
        flat = (k - 1) * min(big)
        return np.sqrt(flat ** 2 + q[..., 1] ** 2) - small
    return f


def curve(points, n=12):
    """A smooth line through points."""
    p = [np.array(q, float) for q in points]
    p = [2 * p[0] - p[1]] + p + [2 * p[-1] - p[-2]]
    out = []
    for i in range(1, len(p) - 2):
        for k in range(n):
            t = k / n
            a, b, c, d = p[i - 1], p[i], p[i + 1], p[i + 2]
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    out.append(p[-2])
    return out


class Mesh:
    """Points, triangles, and what each triangle is made of."""

    def __init__(self, pos=None, tri=None, mat=None, smooth=35.0):
        self.pos = np.zeros((0, 3)) if pos is None else np.array(pos, float).reshape(-1, 3)
        self.tri = np.zeros((0, 3), int) if tri is None else np.array(tri, int).reshape(-1, 3)
        self.mat = [] if mat is None else ([mat] * len(self.tri) if isinstance(mat, str) else list(mat))
        self.angle = np.full(len(self.tri), smooth)
        # Triangles with more than one colour are cut into smaller ones when they are saved: for each piece its
        # three corners, as shares of the corners of the whole triangle, and its material.
        self.pieces = [None] * len(self.tri)

    def __add__(self, o):
        m = Mesh()
        m.pos = np.vstack([self.pos, o.pos])
        m.tri = np.vstack([self.tri, o.tri + len(self.pos)])
        m.mat = self.mat + o.mat
        m.angle = np.concatenate([self.angle, o.angle])
        m.pieces = self.pieces + o.pieces
        return m

    def moved(self, by=(0, 0, 0), rot=None, size=1.0):
        m = Mesh(self.pos * size, self.tri, self.mat)
        m.angle, m.pieces = self.angle, self.pieces
        if rot is not None:
            m.pos = m.pos @ rot.T
        m.pos = m.pos + np.array(by, float)
        return m

    def mirrored(self):
        m = Mesh(self.pos * v(-1, 1, 1), self.tri[:, ::-1], self.mat)
        m.angle = self.angle
        m.pieces = [q and [(b[::-1][:, ::-1], k) for b, k in q] for q in self.pieces]
        return m


def smin(a, b, k):
    if k <= 0:
        return np.minimum(a, b)
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


def sculpt(parts, cell, faces, paint=None, smooth=40.0, rough=None, deep=2):
    """Melts shapes together. A part is (distance, material, softness) or (distance, material, softness, "cut").
    Cutting parts take away, and what they leave has their material. `faces` is how many triangles to keep, and
    `deep` how finely the edges between colours are cut."""
    parts = [p if len(p) == 4 else (*p, "add") for p in parts]

    def whole(p):
        d = np.full(p.shape[:-1], 1e3)
        for f, _, k, how in parts:
            q = f(p)
            d = smin(d, q, k) if how == "add" else -smin(-d, q, k)
        if rough is not None:
            d = d + rough(p)
        return d
    # A coarse look first, to find how large it is.
    lo, hi = np.full(3, -1.6), np.full(3, 2.6)
    g = np.stack(np.meshgrid(*[np.linspace(lo[i], hi[i], 85) for i in range(3)], indexing="ij"), -1)
    near = g[whole(g) < 0.09]
    lo, hi = near.min(0) - 0.06, near.max(0) + 0.06
    # Then only where the surface can be, in blocks of eight.
    n = np.ceil((hi - lo) / cell / 8).astype(int) + 1
    axes = [lo[i] + (np.arange(n[i]) * 8 + 3.5) * cell for i in range(3)]
    d = np.concatenate([whole(np.stack(np.meshgrid([x], axes[1], axes[2], indexing="ij"), -1)) for x in axes[0]]).astype(np.float32)
    close = np.abs(d) < 14 * cell + max(k for _, _, k, _ in parts) + 0.003
    first = np.argwhere(close).min(0)
    keep = np.argwhere(close)
    inside = tuple(slice(first[i], keep[:, i].max() + 1) for i in range(3))
    lo, keep = lo + first * 8 * cell, keep - first
    d = np.repeat(np.repeat(np.repeat(d[inside], 8, 0), 8, 1), 8, 2)
    eight = np.stack(np.meshgrid(*[np.arange(8)] * 3, indexing="ij"), -1)
    for i in range(0, len(keep), 500):
        for q, f in zip(keep[i:i + 500] * 8, whole(lo + (keep[i:i + 500, None, None, None] * 8 + eight) * cell)):
            d[q[0]:q[0] + 8, q[1]:q[1] + 8, q[2]:q[2] + 8] = f
    grid = vdb.FloatGrid(1.0)
    grid.copyFromArray(d)
    pos, tri, quad = grid.convertToPolygons(0.0, 0.0)
    pos = pos * cell + lo
    tri = np.vstack([tri, quad[:, [0, 1, 2]], quad[:, [0, 2, 3]]]).astype(int)
    pos, tri = decimate(pos, tri, faces)
    # The outside is where the distance grows.
    a, b, c = pos[tri[:, 0]], pos[tri[:, 1]], pos[tri[:, 2]]
    nrm = np.cross(b - a, c - a)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-12)
    mid = (a + b + c) / 3
    if np.mean(whole(mid + nrm * cell) - whole(mid - nrm * cell)) < 0:
        tri, nrm = tri[:, ::-1], -nrm
    sums = [(f, m) for f, m, _, how in parts if how == "add"]

    def colours(p, n):
        best = np.argmin(np.stack([f(p) for f, _ in sums]), axis=0)
        mat = np.array([sums[i][1] for i in best], dtype=object)
        hollow = False
        for f, m, _, how in parts:
            if how == "cut" and m:
                mat[np.abs(f(p - n * cell * 0.1)) < cell * 1.3] = m
                hollow = True
            elif hollow and how == "add":
                # Something put into a hole after it was cut.
                mat[np.abs(f(p)) < cell * 0.5] = m
        if paint:
            paint(p, n, mat)
        return mat
    out = Mesh(pos, tri, list(colours(mid, nrm)), smooth)
    out.pieces = split(pos[tri], nrm, colours, deep)
    return out


HALVES = np.array([[[1, 0, 0], [.5, .5, 0], [.5, 0, .5]], [[.5, .5, 0], [0, 1, 0], [0, .5, .5]], [[.5, 0, .5], [0, .5, .5], [0, 0, 1]], [[.5, .5, 0], [0, .5, .5], [.5, 0, .5]]])


def split(tri, nrm, colours, deep):
    """Cuts triangles where two colours meet, so painted edges are smooth."""
    pieces = [[] for _ in tri]
    who = np.arange(len(tri))
    now = np.broadcast_to(np.eye(3), (len(tri), 3, 3))
    for level in range(deep + 1):
        kids = np.einsum("kij,njl->nkil", HALVES, now)
        look = lambda b: colours(np.einsum("nj,njl->nl", b, tri[who]), nrm[who])
        own = look(now.mean(1))
        seen = np.stack([look(kids[:, k].mean(1)) for k in range(4)] + [look(now[:, k] * 0.9 + now.mean(1) * 0.1) for k in range(3)], 1)
        same = np.array([all(q == o for q in row) for row, o in zip(seen, own)], bool).reshape(-1) | (level == deep)
        for i in np.nonzero(same)[0]:
            pieces[who[i]].append((now[i], own[i]))
        now, who = kids[~same].reshape(-1, 3, 3), np.repeat(who[~same], 4)
        if not len(who):
            break
    return [q if len(q) > 1 else None for q in pieces]


def decimate(pos, tri, faces):
    if len(tri) <= faces:
        return pos, tri
    me = bpy.data.meshes.new("m")
    me.from_pydata([tuple(p) for p in pos], [], [tuple(int(i) for i in t) for t in tri])
    ob = bpy.data.objects.new("m", me)
    bpy.context.collection.objects.link(ob)
    mod = ob.modifiers.new("d", "DECIMATE")
    mod.ratio = faces / len(tri)
    mod.use_collapse_triangulate = True
    done = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    done.calc_loop_triangles()
    p = np.array([q.co[:] for q in done.vertices])
    t = np.array([q.vertices[:] for q in done.loop_triangles])
    bpy.data.objects.remove(ob)
    return p, t


# ---------- cloth and turned things ----------

def sheet(f, nu, nv, mat, wrap=False, smooth=30.0):
    """A surface from f(u, v), both 0 to 1. `mat` can be a function of the middle of each piece."""
    cols = nu if wrap else nu + 1
    pos = [f(i / nu, j / nv) for j in range(nv + 1) for i in range(cols)]
    tri, mats = [], []
    for j in range(nv):
        for i in range(nu):
            a, b = j * cols + i, j * cols + (i + 1) % cols
            c, d = a + cols, b + cols
            m = mat((i + 0.5) / nu, (j + 0.5) / nv) if callable(mat) else mat
            if m is None:
                continue
            tri += [(a, c, d), (a, d, b)] if (i + j) % 2 else [(a, c, b), (b, c, d)]
            mats += [m, m]
    return Mesh(pos, tri, mats, smooth)


def lathe(rings, n, mat, axis="y", smooth=50.0):
    """Rings of (height, radius) around an axis. `mat` can be a list, one for each step, or a function like in `sheet`."""
    def f(u, w):
        i = w * (len(rings) - 1)
        h, r = rings[int(round(i))]
        a = u * math.tau
        x, y = math.cos(a) * r, math.sin(a) * r
        return {"y": (x, h, y), "z": (y, x, h), "x": (h, x, y)}[axis]
    pick = mat if isinstance(mat, str) or callable(mat) else (lambda u, w: mat[min(int(w * (len(rings) - 1)), len(mat) - 1)])
    return outward(sheet(f, n, len(rings) - 1, pick, wrap=True, smooth=smooth), axis)


def outward(m, axis="y"):
    """Turns triangles so they face away from the axis."""
    a, b, c = (m.pos[m.tri[:, i]] for i in range(3))
    n, mid = np.cross(b - a, c - a), (a + b + c) / 3
    mid[:, {"x": 0, "y": 1, "z": 2}[axis]] = 0
    side = (n * mid).sum(1)
    if side.sum() < 0:
        m.tri = m.tri[:, ::-1]
    return m


def tube(points, radii, n, mat, flat=1.0, caps=True, smooth=50.0):
    """A tube along points. `mat` can be a function of how far along it is, and around."""
    p = [np.array(q, float) for q in points]
    radii = [radii] * len(p) if np.isscalar(radii) else radii
    up = v(0, 1, 0.01)
    rings = []
    for i, q in enumerate(p):
        d = p[min(i + 1, len(p) - 1)] - p[max(i - 1, 0)]
        d /= max(np.linalg.norm(d), 1e-9)
        s = np.cross(d, up)
        if np.linalg.norm(s) < 0.15:
            s = np.cross(d, v(1, 0, 0.02))
        s /= np.linalg.norm(s)
        w = np.cross(s, d)
        up = w
        rings.append([q + (s * math.cos(a) + w * math.sin(a) * flat) * radii[i] for a in np.arange(n) / n * math.tau])
    m = sheet(lambda a, b: rings[int(round(b * (len(p) - 1)))][int(round(a * n)) % n], n, len(p) - 1, mat, wrap=True, smooth=smooth)
    if caps:
        for end, i in ((rings[0], 0), (rings[-1], len(p) - 1)):
            k = [(0, j, j + 1) for j in range(1, n - 1)]
            # Both ends face away from the tube.
            way = sum(np.cross(end[b] - end[0], end[c] - end[0]) for _, b, c in k)
            if way @ (p[1] - p[0] if i == 0 else p[-2] - p[-1]) > 0:
                k = [(a, c, b) for a, b, c in k]
            m = m + Mesh(end, k, mat(0.5, i / (len(p) - 1)) if callable(mat) else mat, 20.0)
    return m


def block(c, size, mat, rot=None, bevel=0.0):
    """A box with cut edges."""
    h = np.array(size, float) / 2
    b = min(bevel, *(h * 0.9))
    pts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                s = v(sx, sy, sz)
                for k in range(3):
                    q = s * h
                    for j in range(3):
                        if j != k:
                            q[j] -= s[j] * b
                    pts.append(q)
    return hull(pts, mat).moved(c, rot)


def hull(points, mat, smooth=20.0):
    import bmesh
    bm = bmesh.new()
    for p in points:
        bm.verts.new(p)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.convex_hull(bm, input=bm.verts)
    loose = [q for q in bm.verts if not q.link_faces]
    bmesh.ops.delete(bm, geom=loose, context="VERTS")
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bm.verts.index_update()
    pos = np.array([q.co[:] for q in bm.verts])
    tri = np.array([[w.index for w in f.verts] for f in bm.faces])
    bm.free()
    a, b, c = (pos[tri[:, i]] for i in range(3))
    flip = ((np.cross(b - a, c - a)) * ((a + b + c) / 3 - pos.mean(0))).sum(1) < 0
    tri[flip] = tri[flip][:, ::-1]
    return Mesh(pos, tri, mat, smooth)


# ---------- the file ----------

def corners(m):
    """A normal for every corner: soft over gentle bends, hard over sharp ones."""
    a, b, c = (m.pos[m.tri[:, i]] for i in range(3))
    big = np.cross(b - a, c - a)
    one = big / np.maximum(np.linalg.norm(big, axis=1, keepdims=True), 1e-12)
    around = {}
    key = np.round(m.pos, 5)
    ids = {}
    who = np.array([ids.setdefault(tuple(k), len(ids)) for k in key])
    for t, q in enumerate(m.tri):
        for i in q:
            around.setdefault(who[i], []).append(t)
    out = np.empty((len(m.tri), 3, 3))
    for t, q in enumerate(m.tri):
        least = math.cos(math.radians(m.angle[t]))
        for k, i in enumerate(q):
            near = np.array(around[who[i]])
            s = big[near[one[near] @ one[t] >= least]].sum(0)
            out[t, k] = s / max(np.linalg.norm(s), 1e-12)
    return out


def openness(m, reach, rays=64, others=None):
    """How much of the sky each point sees, close by."""
    solid = m if others is None else m + others
    tree = BVHTree.FromPolygons([Vector(p) for p in solid.pos], [tuple(int(i) for i in t) for t in solid.tri])
    a, b, c = (m.pos[m.tri[:, i]] for i in range(3))
    big = np.cross(b - a, c - a)
    nrm = np.zeros_like(m.pos)
    for k in range(3):
        np.add.at(nrm, m.tri[:, k], big)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-12)
    i = np.arange(rays) + 0.5
    y = 1 - i / rays * 2
    r, t = np.sqrt(1 - y * y), i * 2.399963
    way = np.stack([np.cos(t) * r, y, np.sin(t) * r], 1)
    out = np.ones(len(m.pos))
    for q in range(len(m.pos)):
        n = nrm[q]
        if n @ n < 0.5:
            continue
        w = way @ n
        shut = total = 0.0
        at = Vector(m.pos[q] + n * reach * 0.015)
        for k in np.nonzero(w > 0.05)[0]:
            hit = tree.ray_cast(at, Vector(way[k]), reach)
            total += w[k]
            if hit[0] is not None:
                shut += w[k] * (1 - hit[3] / reach) ** 0.7
        out[q] = 1 - shut / max(total, 1e-9)
    return np.clip(out, 0, 1)


def save(m, file, reach=0.25, others=None):
    """Writes an .obj that Blender and the game both read. The fourth number of a point is how open it is.
    `m` can be a list of (name, mesh): pieces that the game can leave out."""
    pieces = m if isinstance(m, list) else [("", m)]
    whole = sum((p for _, p in pieces), Mesh())
    points, ways, lines, names, out, many = {}, {}, [], [], [], 0

    def number(known, out, line):
        if line not in known:
            out.append(line)
            known[line] = len(out)
        return known[line]
    for piece, m in pieces:
        good = np.linalg.norm(np.cross(m.pos[m.tri[:, 1]] - m.pos[m.tri[:, 0]], m.pos[m.tri[:, 2]] - m.pos[m.tri[:, 0]]), axis=1) > 1e-10
        cut = [q for q, g in zip(m.pieces, good) if g]
        m.tri, m.angle = m.tri[good], m.angle[good]
        m.mat = [q for q, g in zip(m.mat, good) if g]
        n = corners(m)
        o = openness(m, reach, others=others if len(pieces) == 1 else whole)
        faces = {}
        for t, q in enumerate(m.tri):
            for b, mat in cut[t] or [(np.eye(3), m.mat[t])]:
                ids = []
                for p, k, w in zip(b @ m.pos[q], b @ o[q], b @ n[t]):
                    w = w / max(np.linalg.norm(w), 1e-9) + 0.0
                    ids.append("%d//%d" % (number(points, lines, "v %.4f %.4f %.4f %.2f %.2f %.2f" % (*p, k, k, k)), number(ways, names, "vn %.2f %.2f %.2f" % tuple(w))))
                faces.setdefault(mat, []).append("f " + " ".join(ids))
                many += 1
        if piece:
            out.append("o " + piece)
        for mat, l in faces.items():
            out += [f"usemtl {mat}", *l]
    with open(file, "w") as f:
        f.write("# Made by tools/models/build.py\n" + "\n".join(lines + names + out) + "\n")
    print("%-22s %5d triangles" % (file.split("/")[-1], many))
