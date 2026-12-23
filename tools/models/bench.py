"""The leather your tools are rolled up in. Parts lie on it when you can choose one. Blender makes the pictures once,
light and all, and the game only unrolls them.

    blender -b --python tools/models/bench.py [-- [--small] [cpu] [roll|counter|slate]]

Writes data/art/real/roll.png (what lies open), data/art/real/rolled.png (what is still rolled up) and
data/art/real/counter.png (the table of the stall) and data/art/real/slate.png (where everything else is chalked on).
"""
import math, os, random, sys
import bpy
import numpy as np
from mathutils import Vector, noise

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/art/real")
small = "--small" in sys.argv
WIDE, HIGH = 3.6, 1.60      # what the picture shows
R = random.Random(7)
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene


def material(name, make):
    m = bpy.data.materials.new(name); m.use_nodes = True
    make(m.node_tree, m.node_tree.nodes["Principled BSDF"])
    return m

def node(nt, kind, inputs={}, **props):
    n = nt.nodes.new(kind)
    for k, v in props.items(): setattr(n, k, v)
    for k, v in inputs.items():
        if isinstance(v, bpy.types.NodeSocket): nt.links.new(v, n.inputs[k])
        else: n.inputs[k].default_value = v
    return n

def rgb(h):
    c = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    return (*[x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c], 1)

def leather(dark, mid, light, deep=1.0):
    def make(nt, p):
        at = node(nt, "ShaderNodeTexCoord").outputs["Object"]
        big = node(nt, "ShaderNodeTexNoise", {"Vector": at, "Scale": 2.3, "Detail": 7.0, "Roughness": 0.62})
        fine = node(nt, "ShaderNodeTexNoise", {"Vector": at, "Scale": 26.0, "Detail": 5.0, "Roughness": 0.7})
        grain = node(nt, "ShaderNodeTexVoronoi", {"Vector": at, "Scale": 85.0}, feature="DISTANCE_TO_EDGE")
        scratch = node(nt, "ShaderNodeTexNoise", {"Vector": node(nt, "ShaderNodeMapping", {"Vector": at, "Scale": (1.2, 24.0, 1.0), "Rotation": (0, 0, 0.5)}).outputs[0], "Scale": 5.0, "Detail": 3.0})
        both = node(nt, "ShaderNodeMath", {0: big.outputs[0], 1: node(nt, "ShaderNodeMath", {0: fine.outputs[0], 1: 0.32}, operation="MULTIPLY").outputs[0]}, operation="ADD")
        ramp = node(nt, "ShaderNodeValToRGB", {0: both.outputs[0]})
        e = ramp.color_ramp.elements
        e[0].position, e[0].color = 0.44, rgb(dark); e[1].position, e[1].color = 0.88, rgb(light)
        q = e.new(0.64); q.color = rgb(mid)
        cut = node(nt, "ShaderNodeMapRange", {0: scratch.outputs[0], 1: 0.66, 2: 0.72, 3: 0.0, 4: 0.35})
        mix = node(nt, "ShaderNodeMix", {0: cut.outputs[0], 6: ramp.outputs[0], 7: rgb(light)}, data_type="RGBA")
        nt.links.new(mix.outputs[2], p.inputs["Base Color"])
        rough = node(nt, "ShaderNodeMapRange", {0: big.outputs[0], 1: 0.3, 2: 0.7, 3: 0.38, 4: 0.66})
        nt.links.new(rough.outputs[0], p.inputs["Roughness"])
        b1 = node(nt, "ShaderNodeBump", {"Height": grain.outputs[0], "Strength": 0.35 * deep, "Distance": 0.006})
        b2 = node(nt, "ShaderNodeBump", {"Height": fine.outputs[0], "Strength": 0.5 * deep, "Distance": 0.012, "Normal": b1.outputs[0]})
        nt.links.new(b2.outputs[0], p.inputs["Normal"])
    return make

def plain(c, rough=0.6, metal=0.0):
    def make(nt, p):
        p.inputs["Base Color"].default_value = rgb(c); p.inputs["Roughness"].default_value = rough; p.inputs["Metallic"].default_value = metal
        at = node(nt, "ShaderNodeTexCoord").outputs["Object"]
        n = node(nt, "ShaderNodeTexNoise", {"Vector": at, "Scale": 60.0, "Detail": 4.0})
        nt.links.new(node(nt, "ShaderNodeBump", {"Height": n.outputs[0], "Strength": 0.4, "Distance": 0.004}).outputs[0], p.inputs["Normal"])
    return make

HIDE = material("hide", leather("#1a0b0b", "#3d1a16", "#6e3422"))
STRAP = material("strap", leather("#150a09", "#2a1310", "#5a2c1c", 0.8))
THREAD = material("thread", plain("#c9a86a", 0.8))
BRASS = material("brass", plain("#b98534", 0.32, 1.0))
made = []

def add(name, verts, faces, mat, smooth=True):
    me = bpy.data.meshes.new(name); me.from_pydata(verts, [], faces); me.materials.append(mat)
    me.polygons.foreach_set("use_smooth", [smooth] * len(me.polygons))
    o = bpy.data.objects.new(name, me); sc.collection.objects.link(o); made.append(o)
    return o

def lumps(x, y):
    """How high the hide lies."""
    h = noise.noise(Vector((x * 1.1, y * 1.6, 3.1))) * 0.030 + noise.noise(Vector((x * 3.1, y * 3.7, 8.0))) * 0.010
    # It was rolled up, so it still wants to.
    return h + 0.010 * math.sin(x * 9.0 + 0.8 * math.sin(y * 3))

def edge(x, side):
    """Where it ends at the top and at the bottom."""
    return side * (0.700 + 0.022 * noise.noise(Vector((x * 1.7, side * 4, 0))) + 0.007 * noise.noise(Vector((x * 7.0, side * 9, 5))))

def sheet(x0, x1, nx, ny, high, mat, lift=0.0, thick=0.02, hang=0.0):
    v, f = [], []
    for i in range(nx + 1):
        x = x0 + (x1 - x0) * i / nx
        lo, hi = high(x)
        for j in range(ny + 1):
            t = j / ny; y = lo + (hi - lo) * t
            rim = min(t, 1 - t) * (hi - lo)
            v.append((x, y, lumps(x, y) + lift - 0.018 * max(0, 1 - rim / 0.02) ** 2 + hang * math.sin(t * math.pi)))
    for i in range(nx):
        for j in range(ny):
            a = i * (ny + 1) + j; f.append((a, a + ny + 1, a + ny + 2, a + 1))
    o = add("sheet", v, f, mat); s = o.modifiers.new("s", "SOLIDIFY"); s.thickness = thick; s.offset = -1
    return o

def capsule(a, b, r, mat):
    a, b = Vector(a), Vector(b); d = (b - a).normalized(); u = d.orthogonal().normalized(); w = d.cross(u)
    v, f = [], []; n = 8
    for c, k in ((a - d * r * 0.7, 0.45), (a, 1), (b, 1), (b + d * r * 0.7, 0.45)):
        for i in range(n):
            t = i / n * math.tau; v.append(c + (u * math.cos(t) + w * math.sin(t)) * r * k)
    for j in range(3):
        for i in range(n):
            f.append((j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i))
    f += [tuple(range(n))[::-1], tuple(range(3 * n, 4 * n))]
    add("t", v, f, mat)

def seam(points, lift, step=0.034, r=0.0050):
    p = [Vector(q) for q in points]
    for i in range(0, len(p) - 1):
        d = p[i + 1] - p[i]
        n = max(1, round(d.length / step))
        for k in range(n):
            a, b = p[i] + d * ((k + 0.16) / n), p[i] + d * ((k + 0.80) / n)
            a.y += R.uniform(-0.0015, 0.0015); b.y += R.uniform(-0.0015, 0.0015)
            capsule((a.x, a.y, lumps(a.x, a.y) + lift), (b.x, b.y, lumps(b.x, b.y) + lift), r, THREAD)

def stud(x, y, z, r=0.019):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=20, ring_count=10, radius=r, location=(x, y, lumps(x, y) + z)); o = bpy.context.object; o.scale.z = 0.45; o.data.materials.append(BRASS); bpy.ops.object.shade_smooth(); made.append(o)

def render(file, w, h, wide):
    cam = bpy.data.cameras.new("c"); cam.type = "ORTHO"; cam.ortho_scale = wide
    c = bpy.data.objects.new("c", cam); c.location = (0, 0, 5); sc.collection.objects.link(c); sc.camera = c
    sc.render.resolution_x, sc.render.resolution_y = (w // 3, h // 3) if small else (w, h)
    sc.render.filepath = file; bpy.ops.render.render(write_still=True)

def lamp(at, size, watts, col, to=(0, 0, 0)):
    l = bpy.data.lights.new("l", "AREA"); l.size = size; l.energy = watts; l.color = col
    o = bpy.data.objects.new("l", l); o.location = at; o.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler(); sc.collection.objects.link(o)

sc.render.engine = "CYCLES"
try:
    pref = bpy.context.preferences.addons["cycles"].preferences; pref.compute_device_type = "OPTIX"; pref.get_devices()
    for d in pref.devices: d.use = d.type == "OPTIX"
    sc.cycles.device = "CPU" if "cpu" in sys.argv else "GPU"
except Exception: pass
sc.cycles.samples = 48 if small else 320
sc.cycles.use_denoising = True
sc.render.film_transparent = True
sc.view_settings.view_transform = "Standard"
w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.16, 0.12, 0.22, 1); w.node_tree.nodes["Background"].inputs[1].default_value = 0.35
# A candle above to the left, low enough for every fold to have a shadow. The moon comes from the other side.
lamp((-1.5, 1.7, 1.25), 0.5, 58, (1.0, 0.70, 0.40), (0.2, -0.1, 0))
lamp((2.6, -0.6, 1.4), 1.2, 16, (0.42, 0.50, 1.0))
lamp((0.4, 0.3, 2.6), 1.6, 26, (1.0, 0.82, 0.62))

def counter():
    """Old boards that were blue once, and a cloth with flowers along the front."""
    def boards(nt, p):
        at = node(nt, "ShaderNodeTexCoord").outputs["Object"]
        own = node(nt, "ShaderNodeObjectInfo").outputs["Random"]
        off = node(nt, "ShaderNodeCombineXYZ", {"X": node(nt, "ShaderNodeMath", {0: own, 1: 37.0}, operation="MULTIPLY").outputs[0], "Y": own})
        q = node(nt, "ShaderNodeVectorMath", {0: at, 1: off.outputs[0]}, operation="ADD").outputs[0]
        long = node(nt, "ShaderNodeMapping", {"Vector": q, "Scale": (0.8, 15.0, 1.0)}).outputs[0]
        grain = node(nt, "ShaderNodeTexNoise", {"Vector": long, "Scale": 4.0, "Detail": 9.0, "Roughness": 0.68, "Distortion": 0.5})
        wear = node(nt, "ShaderNodeTexNoise", {"Vector": node(nt, "ShaderNodeMapping", {"Vector": q, "Scale": (1.0, 3.2, 1.0)}).outputs[0], "Scale": 2.6, "Detail": 8.0, "Roughness": 0.72})
        wood = node(nt, "ShaderNodeValToRGB", {0: grain.outputs[0]}); e = wood.color_ramp.elements
        e[0].position, e[0].color = 0.30, rgb("#1b0f0c"); e[1].position, e[1].color = 0.78, rgb("#6a4327")
        paint = node(nt, "ShaderNodeValToRGB", {0: grain.outputs[0]}); e = paint.color_ramp.elements
        e[0].position, e[0].color = 0.28, rgb("#12262b"); e[1].position, e[1].color = 0.75, rgb("#2c5156")
        on = node(nt, "ShaderNodeMapRange", {0: wear.outputs[0], 1: 0.50, 2: 0.56, 3: 1.0, 4: 0.0})
        mix = node(nt, "ShaderNodeMix", {0: on.outputs[0], 6: wood.outputs[0], 7: paint.outputs[0]}, data_type="RGBA")
        nt.links.new(mix.outputs[2], p.inputs["Base Color"]); p.inputs["Roughness"].default_value = 0.58
        b1 = node(nt, "ShaderNodeBump", {"Height": grain.outputs[0], "Strength": 0.75, "Distance": 0.012})
        b2 = node(nt, "ShaderNodeBump", {"Height": on.outputs[0], "Strength": 0.7, "Distance": 0.006, "Normal": b1.outputs[0]})
        nt.links.new(b2.outputs[0], p.inputs["Normal"])
    wood, iron = material("boards", boards), material("iron", plain("#2a2422", 0.5, 0.8))
    y, i = 0.70, 0
    while y > -0.50:
        high = R.uniform(0.17, 0.24)
        x = -2.4 + R.uniform(0, 0.8)
        for x0, x1 in ((-2.4, x), (x, x + 2.5), (x + 2.5, 2.8)):
            if x1 - x0 < 0.02: continue
            bpy.ops.mesh.primitive_cube_add(size=1, location=((x0 + x1) / 2, y - high / 2, -0.03 + R.uniform(-.005, .005)), rotation=(R.uniform(-.012, .012), 0, R.uniform(-.0016, .0016)))
            o = bpy.context.object; o.scale = (x1 - x0 - 0.007, high - 0.010, 0.05); bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
            o.data.materials.append(wood); b = o.modifiers.new("b", "BEVEL"); b.width = 0.008; b.segments = 3; made.append(o)
            for nx in (x0 + 0.05, x1 - 0.05):
                for ny in (0.045, high - 0.045):
                    bpy.ops.mesh.primitive_uv_sphere_add(radius=0.011, location=(nx, y - ny, -0.003)); o = bpy.context.object; o.scale.z = .5; o.data.materials.append(iron); made.append(o)
        y -= high; i += 1
    # Chita: big flowers on red cotton, over the edge that faces you.
    def cotton(nt, p):
        a = nt.nodes.new("ShaderNodeVertexColor"); a.layer_name = "paint"; nt.links.new(a.outputs[0], p.inputs["Base Color"]); p.inputs["Roughness"].default_value = 0.85
        at = node(nt, "ShaderNodeTexCoord").outputs["Object"]
        w = node(nt, "ShaderNodeTexNoise", {"Vector": at, "Scale": 240.0})
        nt.links.new(node(nt, "ShaderNodeBump", {"Height": w.outputs[0], "Strength": 0.3, "Distance": 0.003}).outputs[0], p.inputs["Normal"])
    nx, ny = (500, 60) if small else (2200, 260)
    X, Y = np.meshgrid(np.linspace(-2.0, 2.0, nx), np.linspace(-0.725, -0.485, ny), indexing="ij")
    lace = 0.012 * np.abs(np.sin(X * 40)); top = -0.500 - lace
    lin = lambda h: np.array(rgb(h)[:3])
    c = np.tile(lin("#7d1518"), (nx, ny, 1)) * (0.92 + 0.08 * np.sin(X * 700) * np.sin(Y * 700))[..., None]
    def put(mask, col):
        c[mask] = lin(col)
    q = random.Random(4); x = -2.0; k = 0
    while x < 2.05:
        cy, r = (-0.575 if k % 2 else -0.655) + q.uniform(-.012, .012), q.uniform(0.052, 0.066)
        for s in range(5):
            a = q.uniform(0, 6.28); lx, ly = x + math.cos(a) * r * 1.35, cy + math.sin(a) * r * 1.2
            u, v = (X - lx) * math.cos(a) + (Y - ly) * math.sin(a), -(X - lx) * math.sin(a) + (Y - ly) * math.cos(a)
            leaf = (u / (r * .62)) ** 2 + (v / (r * .24)) ** 2
            put(leaf < 1, "#1d4a34"); put((leaf < .8) & (np.abs(v) < r * .03), "#6f9a50")
        far, ang = np.hypot(X - x, Y - cy), np.arctan2(Y - cy, X - x) + k
        rim = r * (0.82 + 0.18 * np.abs(np.sin(ang * 2.5)))
        main, light, core = (("#d9962e", "#f0c86a", "#5c1420"), ("#d9b7a0", "#f0dcc4", "#c8862a"), ("#c2486a", "#e88aa0", "#f0c04a"))[k % 3]
        put(far < rim * 1.07, "#1c0a10"); put(far < rim, main); put(far < rim * (0.62 + .1 * np.sin(ang * 15)), light); put((far < rim * .98) & (np.abs(np.sin(ang * 2.5)) < .06) & (far > r * .3), "#1c0a10"); put(far < r * .27, core); put(far < r * .12, "#1c0a10")
        x += q.uniform(0.125, 0.150); k += 1
    put(Y > top - 0.013, "#d8c69c"); c[(Y > top - 0.0165) & (Y < top - 0.013)] = lin("#3a0c10")
    # It hangs in soft folds and gets darker where it goes down.
    z = 0.020 + 0.010 * np.sin(X * 11 + 1.5 * np.sin(X * 3.1)) * np.clip((-0.51 - Y) / 0.15, 0, 1) + 0.004 * np.sin(X * 31)
    z -= np.clip((-0.66 - Y) / 0.06, 0, 1) ** 2 * 0.05
    keep = (Y < top) & (Y > -0.700 + 0.010 * np.sin(X * 11 + 1.5 * np.sin(X * 3.1)))
    ids = -np.ones(X.shape, int); ids[keep] = np.arange(keep.sum())
    a, b, d, e = ids[:-1, :-1], ids[1:, :-1], ids[1:, 1:], ids[:-1, 1:]
    ok = (a >= 0) & (b >= 0) & (d >= 0) & (e >= 0)
    o = add("cloth", np.stack([X[keep], Y[keep], z[keep]], 1).tolist(), np.stack([a[ok], b[ok], d[ok], e[ok]], 1).tolist(), material("cotton", cotton))
    l = o.data.color_attributes.new("paint", "FLOAT_COLOR", "POINT"); l.data.foreach_set("color", np.concatenate([c[keep], np.ones((int(keep.sum()), 1))], 1).ravel().astype("f"))
    render(os.path.join(OUT, "counter.png"), 1680, round(1680 * HIGH / WIDE), WIDE)
    for o in made: bpy.data.objects.remove(o)
    made.clear()

def slate():
    """A long slate in a wooden frame, wiped with a dry hand more than once."""
    def stone(nt, p):
        at = node(nt, "ShaderNodeTexCoord").outputs["Object"]
        wipe = node(nt, "ShaderNodeTexNoise", {"Vector": node(nt, "ShaderNodeMapping", {"Vector": at, "Scale": (1.0, 5.0, 1.0), "Rotation": (0, 0, 0.22)}).outputs[0], "Scale": 3.2, "Detail": 9.0, "Roughness": 0.66, "Distortion": 0.8})
        dust = node(nt, "ShaderNodeValToRGB", {0: wipe.outputs[0]}); e = dust.color_ramp.elements
        e[0].position, e[0].color = 0.42, rgb("#171c1f"); e[1].position, e[1].color = 0.80, rgb("#414c4e")
        nt.links.new(dust.outputs[0], p.inputs["Base Color"]); p.inputs["Roughness"].default_value = 0.75
        g = node(nt, "ShaderNodeTexNoise", {"Vector": at, "Scale": 40.0, "Detail": 6.0})
        nt.links.new(node(nt, "ShaderNodeBump", {"Height": g.outputs[0], "Strength": 0.25, "Distance": 0.006}).outputs[0], p.inputs["Normal"])
    def wood(turn):
        def make(nt, p):
            at = node(nt, "ShaderNodeTexCoord").outputs["Object"]
            q = node(nt, "ShaderNodeMapping", {"Vector": at, "Scale": (16.0, 1.2, 9.0) if turn else (1.2, 16.0, 9.0)}).outputs[0]
            grain = node(nt, "ShaderNodeTexNoise", {"Vector": q, "Scale": 3.4, "Detail": 9.0, "Roughness": 0.66, "Distortion": 0.4})
            c = node(nt, "ShaderNodeValToRGB", {0: grain.outputs[0]}); e = c.color_ramp.elements
            e[0].position, e[0].color = 0.30, rgb("#2a140c"); e[1].position, e[1].color = 0.76, rgb("#8d5a30")
            nt.links.new(c.outputs[0], p.inputs["Base Color"]); p.inputs["Roughness"].default_value = 0.5
            nt.links.new(node(nt, "ShaderNodeBump", {"Height": grain.outputs[0], "Strength": 0.7, "Distance": 0.012}).outputs[0], p.inputs["Normal"])
        return make
    w, h, b = 3.44, 0.44, 0.050
    def bar(at, size, mat, turn=0.0, round_=0.014):
        bpy.ops.mesh.primitive_cube_add(size=1, location=at, rotation=(0, 0, turn)); o = bpy.context.object; o.scale = size; bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        o.data.materials.append(mat); m = o.modifiers.new("b", "BEVEL"); m.width = round_; m.segments = 4; bpy.ops.object.shade_smooth(); made.append(o)
    bar((0, 0, -0.03), (w - .03, h - .03, 0.03), material("stone", stone), 0, 0.002)
    a, c = material("along", wood(False)), material("across", wood(True))
    # The long ones stick out a little, like on something made at home.
    bar((0.01, h / 2 - b / 2, 0.0), (w + .05, b, 0.06), a, 0.0008); bar((-0.01, -h / 2 + b / 2, 0.0), (w + .03, b, 0.06), a, -0.0010)
    for s in (-1, 1): bar((s * (w / 2 - b / 2 - .012), 0, 0.012), (b * 1.1, h + .035, 0.05), c, 0.006 * s)
    for x in (-1, 1):
        for y in (-1, 1): bpy.ops.mesh.primitive_uv_sphere_add(segments=20, ring_count=10, radius=0.012, location=(x * (w / 2 - b / 2 - .012), y * (h / 2 - b / 2), 0.038)); o = bpy.context.object; o.data.materials.append(BRASS); bpy.ops.object.shade_smooth(); made.append(o)
    lamp((-0.8, 0.9, 1.5), 1.0, 14, (1.0, 0.86, 0.66))
    render(os.path.join(OUT, "slate.png"), 1800, 260, WIDE)
    for o in made: bpy.data.objects.remove(o)
    made.clear()

todo = [a for a in sys.argv if a in ("roll", "counter", "slate")] or ["slate", "roll", "counter"]
if "slate" in todo: slate()
if "counter" in todo: counter()
if "roll" not in todo: sys.exit()

# --- What lies open ---
n = 90 if small else 340
sheet(-2.1, 2.1, n, n // 3, lambda x: (edge(x, -1), edge(x, 1)), HIDE)
# A darker hem along both edges, sewn down.
for s in (-1, 1):
    sheet(-2.1, 2.1, n, 10, lambda x: tuple(sorted((edge(x, s) - s * 0.004, edge(x, s) - s * 0.078))), STRAP, 0.013, 0.012)
    xs = np.arange(-2.0, 2.0, 0.10)
    for d in (0.016, 0.064):
        seam([(x, edge(x, s) - s * d, 0) for x in xs], 0.015)
# The lower part is for the weapon: a long pocket whose upper edge is sewn, and three loops that would hold it.
sheet(-2.1, 2.1, n, 24, lambda x: (-0.630, -0.270 + 0.008 * math.sin(x * 5)), HIDE, 0.012, 0.012)
seam([(x, -0.288 + 0.008 * math.sin(x * 5), 0) for x in np.arange(-2.0, 2.0, 0.10)], 0.016)
for x in (-1.62, 1.62):
    for y in (-0.60, -0.31): stud(x, y, 0.016)
for x in (-1.70, 1.70):
    seam([(x, y, 0) for y in np.linspace(-0.24, 0.60, 9)], 0.004, 0.03, 0.0042)
# Marks of many years: a burnt ring from a pot, and drops of wax.
for x, y, r in ((-1.42, 0.40, 0.017), (-1.36, 0.36, 0.010), (1.30, 0.47, 0.014), (1.35, 0.42, 0.021), (1.28, 0.38, 0.008), (0.05, 0.515, 0.010)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=10, radius=r, location=(x, y, lumps(x, y) + 0.001)); o = bpy.context.object; o.scale.z = 0.4
    WAX = bpy.data.materials.get("wax") or material("wax", plain("#d9c49a", 0.35)); o.data.materials.append(WAX); bpy.ops.object.shade_smooth(); made.append(o)
render(os.path.join(OUT, "roll.png"), 1680, round(1680 * HIGH / WIDE), WIDE)

# --- What is still rolled up ---
for o in made: bpy.data.objects.remove(o)
made.clear()
v, f = [], []
nx, na = 60, 220
for i in range(nx + 1):
    y = -0.71 + 1.42 * i / nx
    for j in range(na + 1):
        a = -j / na * math.tau * 2.4 - 1.1
        r = 0.150 - 0.020 * j / na * 2.4 + 0.006 * noise.noise(Vector((y * 3, math.cos(a), math.sin(a))))
        v.append((math.cos(a) * r, y + 0.010 * noise.noise(Vector((a, i // nx, 0))), 0.15 + math.sin(a) * r))
for i in range(nx):
    for j in range(na):
        a = i * (na + 1) + j; f.append((a, a + 1, a + na + 2, a + na + 1))
o = add("roll", v, f, HIDE); s = o.modifiers.new("s", "SOLIDIFY"); s.thickness = 0.014
for y in (-0.36, 0.36):
    v, f = [], []
    for i in range(65):
        a = i / 64 * math.tau
        for d in (-0.035, 0.035):
            v.append((math.cos(a) * 0.163, y + d, 0.15 + math.sin(a) * 0.163))
    f = [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(64)]
    o = add("strap", v, f, STRAP); s = o.modifiers.new("s", "SOLIDIFY"); s.thickness = 0.014; s.offset = 1
    for d in (-0.027, 0.027):
        for i in range(10):
            a, b = 0.35 + i * 0.26, 0.35 + i * 0.26 + 0.16
            capsule((math.cos(a) * 0.179, y + d, 0.15 + math.sin(a) * 0.179), (math.cos(b) * 0.179, y + d, 0.15 + math.sin(b) * 0.179), 0.0042, THREAD)
    for p, q in (((-0.05, -0.05), (0.05, -0.05)), ((0.05, -0.05), (0.05, 0.05)), ((0.05, 0.05), (-0.05, 0.05)), ((-0.05, 0.05), (-0.05, -0.05)), ((0, -0.05), (0, 0.05))):
        capsule((p[0], y + p[1], 0.345), (q[0], y + q[1], 0.345), 0.010, BRASS)
render(os.path.join(OUT, "rolled.png"), 190, round(1680 * HIGH / WIDE), HIGH)
