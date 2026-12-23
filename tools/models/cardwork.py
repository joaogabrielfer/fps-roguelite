"""What masks and stitches are shown on, carved and sewn in Blender instead of printed:

    real/niche.png   the carved frame of a mask's card, in white, so the game can paint it. 640 x 900 like every card
    real/gilt.png    what is gold, paper or cloth on it, in its own colours
    real/patch.png   the piece of cloth a stitch comes on, in white
    real/hoop.png    the hoop and the label on it, in their own colours
    real/tag_0.png   what is written about a part, Worn, Fine (1) and Royal (2), and a slate for all else (3)

    blender -b --python tools/models/cardwork.py [-- --small] [niche|patch|tag]
"""
import math, os, random, sys
import bpy
import numpy as np
from mathutils import Vector

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/art/real")
small = "--small" in sys.argv
W, H = 640, 900
os.makedirs(OUT, exist_ok=True)
rng = np.random.default_rng(5)


def noise(x, y, scale, seed):
    """Soft bumps between -1 and 1."""
    g = np.random.default_rng(seed).uniform(-1, 1, (64, 64))
    u, v = x / scale + 7.3, y / scale + 3.1
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    f, k = u - i, v - j
    f, k = f * f * (3 - 2 * f), k * k * (3 - 2 * k)
    q = lambda a, b: g[(i + a) % 64, (j + b) % 64]
    return (q(0, 0) * (1 - f) + q(1, 0) * f) * (1 - k) + (q(0, 1) * (1 - f) + q(1, 1) * f) * k
def box(x, y, x0, y0, x1, y1, r=0):
    """How far a point is outside of a box with round corners. Negative inside."""
    cx, cy, hx, hy = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2 - r, (y1 - y0) / 2 - r
    a, b = np.abs(x - cx) - hx, np.abs(y - cy) - hy
    return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - r
def ramp(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def bead(d, at, r):
    """A round moulding along an edge."""
    return np.sqrt(np.clip(r * r - (d - at) ** 2, 0, None))

def scene(samples):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene; sc.render.engine = "CYCLES"
    try:
        p = bpy.context.preferences.addons["cycles"].preferences; p.compute_device_type = "OPTIX"; p.get_devices()
        for d in p.devices: d.use = d.type == "OPTIX"
        sc.cycles.device = "CPU" if "cpu" in sys.argv else "GPU"
    except Exception: pass
    sc.cycles.samples = 40 if small else samples; sc.cycles.use_denoising = True
    sc.render.film_transparent = True; sc.view_settings.view_transform = "Standard"
    w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True
    w.node_tree.nodes["Background"].inputs[0].default_value = (0.75, 0.72, 0.85, 1); w.node_tree.nodes["Background"].inputs[1].default_value = 0.42
    def lamp(at, size, watts, col):
        l = bpy.data.lights.new("l", "AREA"); l.size = size; l.energy = watts; l.color = col
        o = bpy.data.objects.new("l", l); o.location = at; o.rotation_euler = (-Vector(at)).to_track_quat("-Z", "Y").to_euler(); sc.collection.objects.link(o)
    # Like the light on the masks: warm from the upper left, a little cold from the right.
    lamp((-5.5, 7.5, 6.0), 2.2, 1500, (1.0, 0.90, 0.76)); lamp((8, -1.0, 5), 3.0, 330, (0.62, 0.72, 1.0))
    c = bpy.data.cameras.new("c"); c.type = "ORTHO"; c.ortho_scale = 9.0
    o = bpy.data.objects.new("c", c); o.location = (0, 0, 20); sc.collection.objects.link(o); sc.camera = o
    sc.render.resolution_x, sc.render.resolution_y = (W // 2, H // 2) if small else (W, H)
    return sc

def mat(name, color, rough=0.55, metal=0.0, bump=0.0, scale=60.0, by=None, sub=0.0):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; p = nt.nodes["Principled BSDF"]
    lin = lambda h: tuple((v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) for v in (int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))) + (1,)
    p.inputs["Base Color"].default_value = lin(color); p.inputs["Roughness"].default_value = rough; p.inputs["Metallic"].default_value = metal
    if by:
        a = nt.nodes.new("ShaderNodeVertexColor"); a.layer_name = by; nt.links.new(a.outputs[0], p.inputs["Base Color"])
    if bump:
        t = nt.nodes.new("ShaderNodeTexNoise"); t.inputs["Scale"].default_value = scale; t.inputs["Detail"].default_value = 5
        c = nt.nodes.new("ShaderNodeTexCoord"); nt.links.new(c.outputs["Object"], t.inputs["Vector"])
        b = nt.nodes.new("ShaderNodeBump"); b.inputs["Strength"].default_value = bump; b.inputs["Distance"].default_value = 0.02
        nt.links.new(t.outputs[0], b.inputs["Height"]); nt.links.new(b.outputs[0], p.inputs["Normal"])
    p.inputs["Subsurface Weight"].default_value = sub
    return m

def relief(high, keep, x, y, kinds, mats, paint=None):
    """A picture of heights made into something solid. Everything is in hundreds of card units, y up."""
    ny, nx = high.shape
    ids = -np.ones(high.shape, int); ids[keep] = np.arange(keep.sum())
    v = np.stack([(x[keep] - W / 2) / 100, (H / 2 - y[keep]) / 100, high[keep] / 100], 1)
    a, b, c, d = ids[:-1, :-1], ids[1:, :-1], ids[1:, 1:], ids[:-1, 1:]
    ok = (a >= 0) & (b >= 0) & (c >= 0) & (d >= 0)
    me = bpy.data.meshes.new("r"); me.from_pydata(v.tolist(), [], np.stack([a[ok], b[ok], c[ok], d[ok]], 1).tolist())
    for m in mats: me.materials.append(m)
    me.polygons.foreach_set("material_index", kinds[:-1, :-1][ok].astype("i4")); me.polygons.foreach_set("use_smooth", np.ones(int(ok.sum()), bool))
    if paint is not None:
        l = me.color_attributes.new("paint", "FLOAT_COLOR", "POINT"); l.data.foreach_set("color", np.concatenate([paint[keep], np.ones((int(keep.sum()), 1))], 1).ravel().astype("f"))
    o = bpy.data.objects.new("r", me); bpy.context.collection.objects.link(o); s = o.modifiers.new("s", "SOLIDIFY"); s.thickness = 0.12; s.offset = -1
    return o

def grid():
    n = 1.6 if small else 0.8
    x, y = np.meshgrid(np.arange(0, W + n, n), np.arange(0, H + n, n)); return x, y

def tube(points, r, m):
    c = bpy.data.curves.new("t", "CURVE"); c.dimensions = "3D"; c.bevel_depth = r; c.bevel_resolution = 5
    s = c.splines.new("POLY"); s.points.add(len(points) - 1)
    for q, p in zip(s.points, points): q.co = (*p, 1)
    s.use_smooth = True
    o = bpy.data.objects.new("t", c); c.materials.append(m); bpy.context.collection.objects.link(o); return o

def place(x, y, z): return ((x - W / 2) / 100, (H / 2 - y) / 100, z / 100)

def flower(x, y, z, r, m, core, turn=0.0, seed=0):
    """Crepe paper around a bead."""
    q = random.Random(seed)
    for ring, n in ((0, 7), (1, 6), (2, 4)):
        for i in range(n):
            a = turn + (i + ring * 0.5) / n * math.tau + q.uniform(-.1, .1); rr = r * (1 - ring * 0.27)
            v, f = [], []; k = 8
            for u in range(k + 1):
                t = u / k; wide = math.sin(min(t * 1.25, 1) * math.pi * 0.62) * rr * 0.46
                for s in range(5):
                    e = s / 4 * 2 - 1
                    out = rr * t * (1 - 0.12 * e * e); side = e * wide
                    up = r * (0.10 + ring * 0.12) + rr * 0.30 * math.sin(t * 2.2) + abs(e) * rr * 0.10 + (rr * 0.06 * math.sin(e * 9 + i) if t > 0.6 else 0) - (rr * 0.22 * max(0, t - .75) * 4 if ring == 0 else 0)
                    v.append(place(x + math.cos(a) * out - math.sin(a) * side, y + math.sin(a) * out + math.cos(a) * side, z + up))
            for u in range(k):
                for s in range(4): b = u * 5 + s; f.append((b, b + 5, b + 6, b + 1))
            me = bpy.data.meshes.new("p"); me.from_pydata(v, [], f); me.materials.append(m); me.polygons.foreach_set("use_smooth", [True] * len(f))
            o = bpy.data.objects.new("p", me); bpy.context.collection.objects.link(o); s = o.modifiers.new("s", "SUBSURF"); s.levels = s.render_levels = 1; made.append(o)
    bpy.ops.mesh.primitive_uv_sphere_add(radius=r * 0.17 / 100, location=place(x, y, z + r * 0.42)); o = bpy.context.object; o.data.materials.append(core); bpy.ops.object.shade_smooth(); made.append(o)

def fita(x, y, z, long, wide, m, seed, lean=0.0):
    """A satin ribbon that hangs down, with a swallow's tail."""
    q = random.Random(seed); a, b, c = q.uniform(0, 6), q.uniform(5, 8), q.uniform(3, 6)
    v, f = [], []; n = 44
    for i in range(n + 1):
        t = i / n
        cx = x + lean * t * long + 5 * math.sin(t * b + a) * t
        cz = z + 7 * math.sin(t * c * 2 + a) * (0.3 + t); tw = 0.75 * math.sin(t * b * 0.9 + a * 2)
        for s in range(5):
            e = s / 4 * 2 - 1
            down = long * t + (abs(e) * 16 - 16 if i == n else 0) + (-16 * (1 - abs(e)) if False else 0)
            v.append(place(cx + e * wide / 2 * math.cos(tw), y + down, cz + e * wide / 2 * math.sin(tw)))
    for i in range(n):
        for s in range(4): k = i * 5 + s; f.append((k, k + 5, k + 6, k + 1))
    me = bpy.data.meshes.new("f"); me.from_pydata(v, [], f); me.materials.append(m); me.polygons.foreach_set("use_smooth", [True] * len(f))
    o = bpy.data.objects.new("f", me); bpy.context.collection.objects.link(o); s = o.modifiers.new("s", "SUBSURF"); s.levels = s.render_levels = 2; made.append(o)

def shot(sc, name):
    sc.render.filepath = os.path.join(OUT, name + ".png"); sc.render.image_settings.color_mode = "RGBA"; bpy.ops.render.render(write_still=True)

made = []


def niche():
    """A little altar: an arch cut out of a carved board, gold around the opening, a sun on top, and paper flowers."""
    sc = scene(260)
    x, y = grid()
    top = 34 - 26 * np.exp(-((x - 320) / 120) ** 2) + 9 * np.abs(np.sin((x - 320) / 640 * math.pi * 4)) * (np.abs(x - 320) > 100)
    outer = np.maximum(box(x, y, 12, -60, 628, 888, 16), top - y) + noise(x, y, 60, 1) * 1.2
    # The opening is an arch.
    cx, r = 320, 246
    arch = np.where(y < 330, np.hypot((x - cx), (y - 330) * (246 / 238)) - r, box(x, y, cx - r, 0, cx + r, 556))
    arch = np.maximum(arch, y - 548)
    keep = (outer < 0) & (arch > 0)
    e, d = -outer, arch
    h = 26 * ramp(0, 9, e)
    # From the outside in: a rope along the rim, a groove, a flat with carved leaves, then two gold rods.
    h += 9 * bead(e, 11, 7) / 7 - 9 * np.exp(-((e - 22) / 2.6) ** 2)
    rope = np.sin((np.arctan2(y - 450, x - 320) * 60 + (x + y) * 0.10) + e * 0.25)
    flat = (e > 27) & (d > 30) & (y < 556)
    leaf = np.sin(x * 0.155 + 2.2 * np.sin(y * 0.043)) * np.sin(y * 0.135 + 2.0 * np.sin(x * 0.052))
    h += flat * (-7 + 9 * ramp(-0.15, 0.45, leaf) - 3.5 * np.exp(-(leaf / 0.10) ** 2))
    gold = (d < 24)
    h = np.where(gold, 26 + 1.25 * bead(d, 13, 11), h); h += np.where(gold, 1.5 * np.sin(np.arctan2(y - 330, x - 320) * 74) * (d > 4) * (d < 22) * (y < 330) + 1.5 * np.sin(y * 0.55) * (d > 4) * (d < 22) * (y >= 330), 0)
    h -= 7 * np.exp(-((d - 26) / 2.2) ** 2)
    # The board for the name, and the sheet of paper under it.
    name = box(x, y, 20, 562, 620, 634, 6) + noise(x, y, 24, 4) * 0.8
    h = np.where(name < 6, 34 - 8 * ramp(-1, 6, name), h); h = np.where(name < -7, 30, h)
    plaque = name < -7
    rim = (name >= -7) & (name < 3)
    paper = box(x, y, 50, 648, 590, 816, 3) + noise(x, y, 18, 9) * 2.0 + noise(x, y, 6, 10) * 0.7
    under = box(x, y, 40, 638, 600, 838, 8)
    h = np.where(under < 0, 18 + 5 * ramp(-6, 0, under), h)
    sheet = paper < 0
    h = np.where(sheet, 24 + noise(x, y, 90, 12) * 2.5 + 3 * ramp(-16, 0, paper) * (noise(x, y, 40, 13) > 0.1), h)
    rank = box(x, y, 214, 820, 426, 890, 10)
    h = np.where(rank < 0, 36 - 9 * ramp(-9, 0, rank), h); small_plate = rank < -9
    rim |= (rank < 0) & (rank >= -9)
    # Carved with a knife, not poured.
    wood = ~(gold | plaque | sheet | rim | small_plate)
    h += wood * (noise(x, y, 7, 20) * 0.8 + noise(x * 0.25, y, 5, 21) * 0.9)
    h += (gold | rim) * noise(x, y, 6, 22) * 0.5
    keep &= y > -1
    kinds = np.where(gold | rim, 1, np.where(plaque | small_plate, 2, np.where(sheet, 3, 0)))
    # The paint has come off where hands have been.
    worn = ramp(0.30, 0.62, noise(x, y, 34, 30) * 0.6 + noise(x, y, 8, 31) * 0.5 + 0.35 * ramp(6, 0, e)) * wood
    stain = 1 - 0.30 * ramp(0.0, 0.8, noise(x, y, 70, 32)) - 0.30 * ramp(3, -5, h - 22) * flat
    white = np.repeat((0.86 * stain)[..., None], 3, 2) * (1 - worn[..., None]) + np.array([0.17, 0.115, 0.085]) * worn[..., None]
    old = np.array([0.72, 0.555, 0.335]) * (1 - 0.30 * ramp(-30, 0, paper) - 0.18 * ramp(0.1, 0.8, noise(x, y, 60, 40)))[..., None]
    paint = np.where((kinds == 3)[..., None], old, white)
    mats = [mat("wood", "#ffffff", 0.5, by="paint"), mat("gold", "#d8942e", 0.30, 1.0, 0.25, 9), mat("black", "#150b12", 0.45, 0, 0.2, 14), mat("paper", "#ffffff", 0.9, by="paint", bump=0.15, scale=20)]
    relief(h, keep, x, y, kinds, mats, paint)
    gold_m, red, cream, wine, teal = mats[1], mat("red", "#a3261f", 0.75, sub=0.2), mat("cream", "#e3d2a6", 0.8, sub=0.25), mat("wine", "#5d1730", 0.42), mat("teal", "#1f5e5a", 0.42)
    ochre = mat("ochre", "#b9761f", 0.42)
    # A sun with a gold face looks down from the top.
    for i in range(18):
        a = i / 18 * math.tau; l = 50 if i % 2 else 38
        p = [place(320 + math.cos(a + s * .13) * 24, 32 + math.sin(a + s * .13) * 24, 34) for s in (-1, 1)] + [place(320 + math.cos(a) * l, 32 + math.sin(a) * l, 31), place(320 + math.cos(a) * 28, 32 + math.sin(a) * 28, 44)]
        me = bpy.data.meshes.new("s"); me.from_pydata(p, [], [(0, 2, 3), (3, 2, 1)]); me.materials.append(gold_m); o = bpy.data.objects.new("s", me); bpy.context.collection.objects.link(o); made.append(o)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=0.27, location=place(320, 32, 33)); o = bpy.context.object; o.scale.z = 0.62; o.data.materials.append(gold_m); bpy.ops.object.shade_smooth(); made.append(o)
    # Ribbons, then the flowers that hold them.
    for i, (rx, m, l, w, le) in enumerate(((34, wine, 330, 21, .015), (58, ochre, 420, 17, -.03), (20, teal, 250, 16, .0), (606, wine, 390, 21, -.01), (582, teal, 300, 18, .03), (622, ochre, 230, 15, .0))):
        fita(rx, 78, 42 + i % 3 * 4, l, w, m, i * 3 + 2, le)
    for i, (fx, fy, r, m) in enumerate(((52, 62, 50, red), (112, 40, 32, cream), (30, 118, 28, cream), (588, 62, 50, red), (528, 40, 32, cream), (612, 118, 28, cream), (76, 104, 19, ochre), (564, 104, 19, ochre))):
        flower(fx, fy, 40, r, m, gold_m, i * .7, i)
    # Four nails hold the paper.
    for nx, ny in ((66, 664), (574, 664), (66, 800), (574, 800)):
        bpy.ops.mesh.primitive_uv_sphere_add(radius=0.065, location=place(nx, ny, 26)); o = bpy.context.object; o.scale.z = .6; o.data.materials.append(gold_m); bpy.ops.object.shade_smooth(); made.append(o)
    both(sc, "niche", "gilt", lambda m: m.name.startswith("wood"))


def both(sc, tinted, own, is_white):
    """One picture, split in two by what it's made of."""
    shot(sc, "whole")
    keep = {}
    for m in bpy.data.materials:
        nt = m.node_tree; nt.nodes.clear() if False else None
        out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"); e = nt.nodes.new("ShaderNodeEmission")
        e.inputs[0].default_value = (1, 1, 1, 1) if is_white(m) else (0, 0, 0, 1); nt.links.new(e.outputs[0], out.inputs[0])
    sc.cycles.samples = 48; sc.cycles.use_denoising = False; sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0
    shot(sc, "which")
    def load(n):
        i = bpy.data.images.load(os.path.join(OUT, n + ".png")); a = np.empty(i.size[0] * i.size[1] * 4, "f"); i.pixels.foreach_get(a); a = a.reshape(i.size[1], i.size[0], 4); bpy.data.images.remove(i); return a
    a, w = load("whole"), load("which")
    # How much of a dot is white: it comes back as if it was a colour on the screen.
    k = w[..., 0]; k = np.where(k <= 0.04045, k / 12.92, ((k + 0.055) / 1.055) ** 2.4)
    for n, part in ((tinted, k), (own, 1 - k)):
        o = a.copy(); o[..., 3] *= part
        i = bpy.data.images.new(n, a.shape[1], a.shape[0], alpha=True); i.pixels.foreach_set(o.ravel()); i.filepath_raw = os.path.join(OUT, n + ".png"); i.file_format = "PNG"; i.save()
    for n in ("whole", "which"): os.remove(os.path.join(OUT, n + ".png"))


def patch():
    """A piece of cloth cut with pinking shears, in a hoop, with a label sewn under it."""
    sc = scene(260)
    x, y = grid()
    zig = lambda t: np.abs(((t / 17) % 1) * 2 - 1) * 9
    outer = np.maximum(np.maximum(14 + zig(y) - x, x - (626 - zig(y + 5))), np.maximum(12 + zig(x + 3) - y, y - (888 - zig(x)))) + noise(x, y, 80, 2) * 3
    keep = outer < 0
    cx, cy, R = 320, 272, 226
    far = np.hypot(x - cx, y - cy); a = np.arctan2(y - cy, x - cx)
    h = 14 + noise(x, y, 130, 3) * 9 + noise(x, y, 46, 4) * 3.0
    # Pulled tight in the hoop, it folds around it.
    pull = np.exp(-np.maximum(far - R - 14, 0) / 46) * (far > R)
    h += pull * (5.5 * np.sin(a * 23 + 2.4 * np.sin(a * 5)) + 3 * np.sin(a * 41))
    inside = far < R
    h = np.where(inside, 17 + 1.2 * noise(x, y, 60, 5), h)
    h *= ramp(0, 5, -outer) * .75 + .25
    weave = np.sin(x * 2.05) * np.sin(y * 2.05)
    h += 0.45 * weave
    own = 0.80 * (1 - 0.10 * ramp(0, .8, noise(x, y, 90, 6))) * (0.95 + 0.05 * weave)
    # Linen inside the hoop, cloth outside of it.
    cloth = np.repeat(own[..., None], 3, 2)
    linen = np.array([0.66, 0.53, 0.345]) * (0.93 + 0.07 * weave + 0.05 * noise(x * 3, y * .2, 3, 7))[..., None]
    kinds = np.where(inside, 1, 0)
    mats = [mat("wood cloth", "#ffffff", 0.92, by="paint"), mat("linen", "#ffffff", 0.95, by="paint")]
    relief(h, keep, x, y, kinds, mats, np.where(inside[..., None], linen, cloth))
    # Two rings of wood with a brass screw.
    wood, inner, brass, thread = mat("ash", "#a8743c", 0.42, 0, 0.35, 5), mat("ash2", "#7c4f28", 0.5, 0, 0.3, 5), mat("brass", "#c8923a", 0.3, 1.0, 0.2, 12), mat("thread", "#7c1f24", 0.8)
    for r, z, wide, tall, m in ((R + 7, 31, 13, 20, wood), (R - 7, 25, 6, 14, inner)):
        n = 200; pro = [(-wide, -tall), (-wide, tall * .6), (-wide * .6, tall), (wide * .6, tall), (wide, tall * .6), (wide, -tall)]
        v, f = [], []
        for i in range(n):
            t = i / n * math.tau
            for u, w in pro: v.append(place(cx + math.cos(t) * (r + u), cy + math.sin(t) * (r + u), z + w))
        for i in range(n):
            for j in range(5): f.append((i * 6 + j, i * 6 + j + 1, (i + 1) % n * 6 + j + 1, (i + 1) % n * 6 + j))
        me = bpy.data.meshes.new("h"); me.from_pydata(v, [], f); me.materials.append(m); me.polygons.foreach_set("use_smooth", [False] * len(f)); o = bpy.data.objects.new("h", me); bpy.context.collection.objects.link(o); b = o.modifiers.new("b", "BEVEL"); b.width = .02; b.segments = 3
    for s in (-1, 1):
        bpy.ops.mesh.primitive_cube_add(size=1, location=place(cx + s * 17, cy - R - 20, 34)); o = bpy.context.object; o.scale = (.10, .34, .40); o.data.materials.append(brass); b = o.modifiers.new("b", "BEVEL"); b.width = .025; b.segments = 3
    tube([place(cx - 50, cy - R - 26, 36), place(cx + 40, cy - R - 26, 36)], .055, brass)
    bpy.ops.mesh.primitive_cylinder_add(radius=.17, depth=.12, location=place(cx + 48, cy - R - 26, 36), rotation=(0, math.pi / 2, 0)); bpy.context.object.data.materials.append(brass)
    # The label: cotton tape, held by a cross at every corner.
    lab = box(x, y, 46, 578, 594, 752, 4) + noise(x, y, 30, 11) * 1.4
    hl = 25 + noise(x, y, 100, 12) * 4 + 2 * ramp(-14, -6, lab) * ramp(0, -6, lab) + .4 * np.sin(x * 2.6) + .4 * np.sin(y * 2.6)
    tape = np.array([0.76, 0.62, 0.41]) * (1 - 0.14 * ramp(0, .8, noise(x, y, 70, 14)) - .12 * ramp(-9, 0, lab))[..., None]
    relief(hl, lab < 0, x, y, np.zeros(x.shape, int), [mat("tape", "#ffffff", 0.9, by="paint")], tape)
    for lx, ly in ((62, 594), (578, 594), (62, 736), (578, 736)):
        for s in (-1, 1): tube([place(lx - 9, ly - 9 * s, 31), place(lx, ly, 34), place(lx + 9, ly + 9 * s, 31)], .026, thread)
    # Whose stitch it is: a round piece of linen for the mask, and a tape with its name.
    name = box(x, y, 120, 784, 596, 852, 4) + noise(x, y, 28, 15) * 1.4
    disc = np.hypot(x - 114, y - 816) - 70 + noise(x, y, 26, 16) * 1.6
    for d, high, own in ((name, 24, "tape2"), (disc, 34, "disc")):
        hl = high + noise(x, y, 90, 17) * 3 + 2 * ramp(-14, -6, d) * ramp(0, -6, d) + .4 * np.sin(x * 2.6) + .4 * np.sin(y * 2.6)
        c = np.array([0.80, 0.68, 0.48]) * (1 - 0.12 * ramp(0, .8, noise(x, y, 60, 18)) - .12 * ramp(-9, 0, d))[..., None]
        relief(hl, d < 0, x, y, np.zeros(x.shape, int), [mat(own, "#ffffff", 0.9, by="paint")], c)
    for i in range(30):
        a = i / 30 * math.tau; b = a + .13
        tube([place(114 + math.cos(t) * 61, 816 + math.sin(t) * 61, 41) for t in (a, (a + b) / 2, b)], .024, thread)
    for ly in (800, 836):
        for s in (-1, 1): tube([place(582 - 8, ly - 8 * s, 30), place(582, ly, 33), place(582 + 8, ly + 8 * s, 30)], .024, thread)
    both(sc, "patch", "hoop", lambda m: m.name.startswith("wood"))


def tag(kind):
    """What is written about something that isn't on a card. For a part: brown paper torn off a sack (Worn), a green
    board with a pale rim (Fine), wine red board with a gold rim (Royal). For all else a little slate."""
    sc = scene(260)
    x, y = grid()
    cut = np.maximum(np.abs(x - 320) * 0.72 + (572 - y) * 0.72 - 176, 0) - 40
    hole = np.hypot(x - 320, y - 536)
    crease = np.abs(y - 640 - (x - 320) * 0.10)
    L = lambda h: np.array([(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) for v in (int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))])
    gold, brass = mat("gold", "#e0a035", 0.28, 1.0, 0.2, 9), mat("brass", "#c8923a", 0.3, 1.0, .2, 12)
    mats = [mat("paper", "#ffffff", 0.9, by="paint", bump=.15, scale=22), gold, mat("wood", "#8a5a30", 0.5, 0, .4, 7), mat("slate", "#ffffff", 0.7, by="paint", bump=.3, scale=9)]
    kinds = np.zeros(x.shape, int)
    rule = np.exp(-((y - 748 + noise(x, y, 40, 8)) / 1.5) ** 2) * (np.sin(x * .5) > -.3)
    if kind == 0:
        # Two corners are gone, and so is a bite out of one side.
        torn = noise(x, y, 26, 2) * 5 + noise(x, y, 9, 3) * 3.2 + noise(x, y, 4, 5) * 1.6
        d = np.maximum(box(x, y, 40, 506, 600, 860, 3), cut) + torn
        d = np.maximum(d, 34 - np.hypot(x - 612, (y - 800) * .8) + torn)
        d = np.maximum(d, 60 - np.hypot((x - 22) * .9, y - 872) + torn * 1.4)
        h = 16 + noise(x, y, 120, 4) * 8 + noise(x, y, 40, 14) * 2.5 + 3.4 * np.exp(-crease / 5) + 2.6 * np.exp(-np.abs(x - 470 + (y - 700) * .14) / 5)
        dirt = ramp(.0, .8, noise(x, y, 60, 5)) * .25 + ramp(.3, .8, noise(x, y, 16, 6)) * .16 + .30 * np.exp(-crease / 2.5) + .22 * np.exp(-np.abs(x - 470 + (y - 700) * .14) / 2.5) + .25 * ramp(44, 18, hole)
        c = L("#a07c50") * (1 - dirt)[..., None] * (0.95 + .05 * np.sin(y * 1.1 + noise(x, y, 60, 7) * 4))[..., None]
        rim = ramp(-9, -3, d); c = c * (1 - rim)[..., None] + L("#d0b48a") * rim[..., None]
        c = c * (1 - .55 * rule * (d < -26))[..., None]
    elif kind == 1:
        # Bitten corners below, like a ticket.
        d = np.maximum(box(x, y, 34, 500, 606, 864, 3), cut)
        for cx in (34, 606): d = np.maximum(d, 24 - np.hypot(x - cx, y - 864))
        h = 16 + noise(x, y, 130, 4) * 4 + 1.6 * ramp(-14, 0, d)
        dirt = ramp(.2, .8, noise(x, y, 75, 5)) * .10 + .15 * ramp(40, 20, hole)
        # A green board. Light only on its rim, so it can't be taken for Worn's brown paper.
        weave = .5 + .5 * np.sin(x * .9) * np.sin(y * .9)
        c = L("#0f4a47") * ((1 - dirt) * (.86 + .2 * weave))[..., None]
        light = np.clip(ramp(-20, -19, d) + np.exp(-((d + 26) / 1.6) ** 2), 0, 1)
        # Small teeth all the way around.
        teeth = (np.abs(((np.where(np.abs(y - 682) < 160, y, x) / 15) % 1) * 2 - 1) * 9 < (d + 19)) * (d > -19) * (d < -8)
        c = c * (1 - light)[..., None] + L("#dfe6cf") * light[..., None]
        c = np.where((teeth > 0)[..., None], L("#0f4a47"), c)
        k = (.6 * rule * (d < -34))[..., None]; c = c * (1 - k) + L("#dfe6cf") * k
    elif kind == 2:
        d = np.maximum(box(x, y, 44, 508, 596, 852, 10), cut + 8)
        # Scallops all around, each with a gold bead.
        out = np.full(x.shape, 1e3); beads = []
        def row(x0, y0, x1, y1):
            n = max(1, round(math.hypot(x1 - x0, y1 - y0) / 29))
            for i in range(n + 1): beads.append((x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n))
        row(90, 508, 550, 508); row(44, 562, 44, 852); row(596, 562, 596, 852); row(44, 852, 596, 852); row(90, 508, 44, 562); row(550, 508, 596, 562)
        for bx, by in beads: out = np.minimum(out, np.hypot(x - bx, y - by) - 15.5)
        d2 = np.minimum(d, out)
        rim = d > -15
        h = np.where(rim, 24 + 5 * bead(np.maximum(d, -15), -8, 6) / 6 + 4 * np.exp(-((d - 5) / 3) ** 2), 17 + 1.5 * noise(x, y, 70, 4))
        line = (d < -22) & (d > -26); h = np.where(line, 20, h)
        weave = ramp(-.1, .5, np.sin(x * .115) * np.sin(y * .115 + .4) + .45 * np.sin((x + y) * .115))
        c = L("#5c0f1c") * (0.72 + .35 * weave)[..., None] * (1 - .25 * ramp(40, 20, hole))[..., None]
        kinds = np.where(rim | line | ((rule > .4) & (d < -34)), 1, 0)
        d = d2; mats[0] = mat("velvet", "#ffffff", 0.75, by="paint", bump=.2, scale=30)
        for bx, by in beads:
            bpy.ops.mesh.primitive_uv_sphere_add(segments=16, ring_count=8, radius=.052, location=place(bx, by, 26)); bpy.context.object.data.materials.append(gold); bpy.ops.object.shade_smooth()
    else:
        d = box(x, y, 40, 506, 600, 858, 10) + noise(x, y, 50, 3) * 2
        rim = d > -24
        h = np.where(rim, 30 + 4 * np.sqrt(np.clip(1 - ((d + 12) / 12) ** 2, 0, 1)) + noise(x, y * .3, 9, 6) * .8, 14 + noise(x, y, 60, 4))
        dust = ramp(-.2, .9, noise(x * .5, y, 40, 5)) * .5 + ramp(.0, .8, noise(x + y, y * .3, 14, 8)) * .3
        c = L("#1d2324") * (1 - dust)[..., None] + L("#414a49") * dust[..., None]
        c = c + .20 * (rule * (d < -34) * ramp(-.5, .3, noise(x, y, 4, 9)))[..., None]
        kinds = np.where(rim, 2, 3)
    keep = (d < 0) & (hole > 11)
    relief(h, keep, x, y, kinds, mats, c)
    hemp = mat("cord", ["#8d6b3c", "#1f6b66", "#c8922c", "#8d6b3c"][kind], [.9, .7, .4, .9][kind], [0, 0, .6, 0][kind])
    bpy.ops.mesh.primitive_torus_add(major_radius=.15, minor_radius=.042, location=place(320, 536, 32 if kind > 1 else 19), major_segments=48); bpy.context.object.data.materials.append(brass); bpy.ops.object.shade_smooth()
    up = 12 if kind > 1 else 0
    # Two strands twisted around each other, through the hole and up.
    def twine(p, r):
        p = np.array(p, float); p[:, 2] += up; long = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        t = np.arange(0, long[-1], 2.0); q = np.stack([np.interp(t, long, p[:, i]) for i in range(3)], 1)
        k = np.ones(9) / 9; q = np.stack([np.convolve(np.pad(q[:, i], 4, "edge"), k, "valid") for i in range(3)], 1)
        way = np.gradient(q, axis=0); way /= np.linalg.norm(way, axis=1, keepdims=True); side = np.cross(way, [0, 0, 1.0]); side /= np.maximum(np.linalg.norm(side, axis=1, keepdims=True), 1e-6); over = np.cross(side, way)
        for o in (0, math.pi):
            a = t / 7.5 + o; tube([place(*c) for c in q + side * np.cos(a)[:, None] * r * .62 + over * np.sin(a)[:, None] * r * .62], r * .0088, hemp)
    twine([(313, 414, 10), (312, 440, 16), (310, 482, 30), (314, 522, 32), (320, 540, 12), (322, 548, -4)], 4.2)
    twine([(326, 414, 8), (327, 440, 12), (331, 482, 26), (327, 520, 30), (320, 538, 10), (318, 548, -4)], 4.2)
    # A knot, with two loose ends.
    for a in (0, 1.0, 2.1): bpy.ops.mesh.primitive_torus_add(major_radius=.075, minor_radius=.034, location=place(320, 474, 28 + up), rotation=(1.2, a, a * 2)); bpy.context.object.data.materials.append(hemp); bpy.ops.object.shade_smooth()
    twine([(320, 474, 30), (296, 482, 32), (280, 507, 30), (270, 522, 27)], 3.4); twine([(320, 474, 30), (346, 486, 32), (356, 512, 30), (372, 524, 27)], 3.4)
    shot(sc, f"tag_{kind}")


todo = [a for a in sys.argv if a in ("niche", "patch", "tag")] or ["niche", "patch", "tag"]
if "niche" in todo: niche()
if "patch" in todo: patch()
if "tag" in todo:
    for kind in [int(a) for a in sys.argv if a in ("0", "1", "2", "3")] or range(4): tag(kind)
