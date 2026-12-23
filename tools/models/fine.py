"""The masks and parts again, for when you look at one: twenty times as fine, painted, and with real light worked out by Blender.
The game only adds what shines. Writes data/models/fine_NAME.mask, which only frontends/raylib/src/fine.rs reads.

    blender -b --python tools/models/fine.py -- [NAME...] [--look DIR]
"""
import math, os, re, struct, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
look = args.pop(args.index("--look") + 1) if "--look" in args else None
only = [a for a in args if a != "--look"]
sys.argv = sys.argv[:1]
import bpy
import numpy as np
import shapes
from shapes import Mesh, v

OUT = os.path.join(HERE, "../../data/models")
_sculpt, _hull, _sheet = shapes.sculpt, shapes.hull, shapes.sheet


def grainy(p):
    """Paper and glue, layer on layer."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    big = np.sin(x * 31 + 3 * np.sin(y * 17)) * np.sin(y * 27 + 2 * np.sin(z * 21)) * np.sin(z * 29 + x * 9)
    small = np.sin(x * 97 + 5 * np.sin(y * 41)) * np.sin(y * 89 + 4 * np.sin(z * 53)) * np.sin(z * 101 + x * 37)
    return big * 0.0019 + small * 0.0009

# Parts are smaller on the screen than masks, and there are more of them.
MANY = 13

def sculpt(parts, cell, faces, paint=None, smooth=40.0, rough=None, deep=2):
    more = (lambda p: rough(p) + grainy(p)) if rough else grainy
    if faces < 150:
        return _sculpt(parts, cell * 0.45, faces * MANY // 2, paint, 60, None, 0)
    return _sculpt(parts, cell * 0.36, faces * MANY, paint, 60, more, 1)

def finer(m, levels, bevel=0.0):
    """Rounds what was made of a few flat pieces."""
    if not len(m.tri):
        return m
    mats = sorted(set(m.mat))
    me = bpy.data.meshes.new("m")
    me.from_pydata([tuple(p) for p in m.pos], [], [tuple(int(i) for i in t) for t in m.tri])
    for q in mats:
        me.materials.append(bpy.data.materials.get(q) or bpy.data.materials.new(q))
    me.polygons.foreach_set("material_index", [mats.index(q) for q in m.mat])
    ob = bpy.data.objects.new("m", me)
    bpy.context.collection.objects.link(ob)
    if bevel:
        w = ob.modifiers.new("w", "WELD"); w.merge_threshold = 1e-5
        b = ob.modifiers.new("b", "BEVEL"); b.width = bevel; b.segments = 2; b.limit_method = "ANGLE"; b.angle_limit = 0.5
    s = ob.modifiers.new("s", "SUBSURF"); s.levels = s.render_levels = levels
    if bevel:
        s.subdivision_type = "SIMPLE"
    ready = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
    done = ready.to_mesh()
    done.calc_loop_triangles()
    out = Mesh([q.co[:] for q in done.vertices], [t.vertices[:] for t in done.loop_triangles], [mats[t.material_index] for t in done.loop_triangles], 40.0 if bevel else 60.0)
    ready.to_mesh_clear()
    bpy.data.objects.remove(ob); bpy.data.meshes.remove(me)
    return out

def hull(points, mat, smooth=20.0):
    m = _hull(points, mat, smooth)
    size = float(np.min(np.ptp(m.pos, axis=0)))
    return finer(m, 1, max(size * 0.10, 0.001))
def sheet(f, nu, nv, mat, wrap=False, smooth=30.0):
    m = _sheet(f, nu, nv, mat, wrap, smooth)
    # What is already round enough stays as it is.
    return m if MANY < 13 and nu * nv > 420 else finer(m, 2 if nu * nv < 260 else 1)

shapes.sculpt, shapes.hull, shapes.sheet = sculpt, hull, sheet
import build, things
for mod in (build, things):
    mod.sculpt, mod.hull, mod.sheet = sculpt, hull, sheet

# The colours are the game's own.
RS = open(os.path.join(HERE, "../../frontends/raylib/src/models.rs")).read()
NAMES = ["skin", "cheek", "brow", "nose", "lip", "cloth0", "cloth1", "cloth2", "trim"]
PAINTS = {k: dict(zip(NAMES, re.findall(r'"(#\w+)"', c))) for k, c in re.findall(r'"(\w+)" => (\["#[^\]]+\])', RS)}
FIXED = {n: c for names, c in re.findall(r'((?:"\w+"(?: \| )?)+) => of\("(#\w+)"', RS) for n in re.findall(r'"(\w+)"', names)}
# In the world steel is as purple as the night. From close by it isn't.
FIXED |= {"steel": "#6c7578", "steel2": "#454c50", "leather": "#5a2f1d", "leather2": "#8a4526", "cord": "#7a4a2c"}
LIKE = dict(cloth0="#96262b", cloth1="#2f7f78", cloth2="#5b2244", trim="#d08e2c", skin="#c98a5c", lip="#96262b", nose="#96262b", cheek="#96262b")
# How much it shines, and how much of it is metal.
SHINE = {"trim": (0.80, 1.0), "brass": (0.85, 1.0), "steel": (0.8, 1.0), "steel2": (0.7, 1.0), "leather": (0.42, 0), "leather2": (0.45, 0), "teeth": (0.85, 0), "white": (0.75, 0), "bone": (0.6, 0), "ink": (0.35, 0), "lip": (0.92, 0), "red": (0.5, 0), "rope": (0.12, 0), "wood": (0.55, 0), "cloth0": (0.6, 0), "cloth1": (0.72, 0), "cloth2": (0.6, 0)}

def srgb(h):
    c = np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
def field(p, seed, scale):
    r = np.random.default_rng(seed)
    k, o = r.normal(size=(9, 3)) * scale, r.uniform(0, math.tau, 9)
    return np.sin(p @ k.T + o + 1.7 * np.sin(p @ k[::-1].T * 0.6)).sum(1) / 9


def normals(m, who):
    """One for each corner: soft inside a smooth part, hard over sharp edges."""
    a, b, c = (m.pos[m.tri[:, i]] for i in range(3))
    big = np.cross(b - a, c - a)
    one = big / np.maximum(np.linalg.norm(big, axis=1, keepdims=True), 1e-12)
    least = np.cos(np.radians(m.angle))
    flat = who[m.tri].ravel()
    order = np.argsort(flat, kind="stable")
    starts = np.searchsorted(flat[order], np.arange(flat.max() + 2))
    out = np.empty((len(m.tri) * 3, 3))
    for i in range(len(starts) - 1):
        mine = order[starts[i]:starts[i + 1]]
        t = mine // 3
        near = (one[t] @ one[t].T) >= least[t][:, None]
        s = near.astype(float) @ big[t]
        out[mine] = s / np.maximum(np.linalg.norm(s, axis=1, keepdims=True), 1e-12)
    return out.reshape(-1, 3, 3)


def flatten(m):
    """Splits triangles where the paint changes."""
    if not any(m.pieces):
        return m
    pos, tri, mat, ang = list(m.pos), [], [], []
    for t, q in enumerate(m.tri):
        for b, k in m.pieces[t] or [(None, m.mat[t])]:
            if b is None:
                tri.append(q)
            else:
                n = len(pos); pos.extend(b @ m.pos[q]); tri.append((n, n + 1, n + 2))
            mat.append(k); ang.append(m.angle[t])
    out = Mesh(np.array(pos), np.array(tri), mat); out.angle = np.array(ang)
    return out


def make(name):
    global MANY
    mask = name in things.MASKS
    MANY = 13 if mask else 5
    things.MARKS = mask
    m = flatten((things.MASKS if mask else things.FINE)[name]())
    good = np.linalg.norm(np.cross(m.pos[m.tri[:, 1]] - m.pos[m.tri[:, 0]], m.pos[m.tri[:, 2]] - m.pos[m.tri[:, 0]]), axis=1) > 1e-11
    m.tri, m.angle, m.mat = m.tri[good], m.angle[good], [q for q, g in zip(m.mat, good) if g]
    _, who = np.unique(np.round(m.pos, 5), axis=0, return_inverse=True)
    who = who.ravel()
    nrm = normals(m, who)
    mats = sorted(set(m.mat)); mi = np.array([mats.index(q) for q in m.mat])
    # A point for every place, direction and paint.
    key = np.column_stack([who[m.tri].ravel(), np.repeat(mi, 3), np.round(nrm.reshape(-1, 3) * 12).astype(int)])
    _, first, ids = np.unique(key, axis=0, return_index=True, return_inverse=True)
    pos, way, mat = m.pos[m.tri].reshape(-1, 3)[first], nrm.reshape(-1, 3)[first], np.repeat(mi, 3)[first]
    tri = ids.reshape(-1, 3)
    # Blender doesn't survive a triangle that uses a point twice.
    real = (tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 2] != tri[:, 0])
    tri, nrm, m.tri = tri[real], nrm[real], m.tri[real]
    print(name, len(tri), "triangles,", len(pos), "points")
    if len(pos) > 65000:
        raise SystemExit("too many points")
    # How much each place sticks out: paint comes off there, and dirt goes where it's deep.
    out = np.zeros(who.max() + 1); many = np.zeros(who.max() + 1)
    w = who[m.tri]; a = np.zeros((who.max() + 1, 3)); a[who] = m.pos
    vn = np.zeros_like(a)
    for k in range(3): np.add.at(vn, w[:, k], nrm[:, k])
    vn /= np.maximum(np.linalg.norm(vn, axis=1, keepdims=True), 1e-9)
    for i, j in ((0, 1), (1, 2), (2, 0), (1, 0), (2, 1), (0, 2)):
        d = a[w[:, j]] - a[w[:, i]]; l = np.maximum(np.linalg.norm(d, axis=1), 1e-9)
        np.add.at(out, w[:, i], -(d * vn[w[:, i]]).sum(1) / l); np.add.at(many, w[:, i], 1)
    out /= np.maximum(many, 1)
    for _ in range(2):
        s = np.zeros_like(out)
        for i, j in ((0, 1), (1, 2), (2, 0), (1, 0), (2, 1), (0, 2)): np.add.at(s, w[:, i], out[w[:, j]])
        out = 0.5 * out + 0.5 * s / np.maximum(many, 1)
    bend = out[who[m.tri].ravel()[first]]
    paint = PAINTS.get(name, LIKE)
    base = np.array([srgb(paint.get(q, FIXED.get(q, "#ff00ff"))) for q in mats])[mat]
    shine = np.array([SHINE.get(q, (0.7, 0)) for q in mats])[mat]
    n1, n2 = field(pos, 1, 9), field(pos, 2, 34)
    base = base * (1 + 0.22 * n1 + 0.12 * n2)[:, None]
    metal, dark = shine[:, 1] > 0, np.array([q == "ink" for q in mats])[mat]
    worn = np.clip((bend - 0.13 + 0.05 * n2) * 9, 0, 1) * ~dark
    # Red clay under gold, bright steel under dark steel, and leather only gets a little paler.
    kind = lambda *names: np.array([q in names for q in mats])[mat]
    worn = worn * np.where(kind("leather", "leather2", "red", "rope"), 0.10, np.where(kind("steel", "steel2"), 0.5, 1.0))
    under = np.where(metal[:, None], np.where(kind("steel", "steel2")[:, None], srgb("#aab4b6"), srgb("#8a4a1c")), srgb("#d8c49a"))
    base = base * (1 - worn * 0.75)[:, None] + under * (worn * 0.75)[:, None]
    gloss = shine[:, 0] * (1 - 0.6 * worn) * (1 + 0.18 * n1)
    metal = shine[:, 1] * (1 - worn * ~kind("steel", "steel2"))
    deep = np.clip((-bend - 0.05 + 0.03 * n1) * 7, 0, 1)
    base = np.clip(base * (1 - 0.72 * deep)[:, None] + srgb("#1c0f0c") * (0.4 * deep)[:, None], 0.002, 1)
    gloss = np.clip(gloss * (1 - 0.7 * deep), 0.05, 1)
    light = bake(name, pos, tri, way, base)
    save(name, pos, way, light, gloss, metal, tri)


def bake(name, pos, tri, way, base):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    pref = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA"):
        try:
            pref.compute_device_type = kind; pref.get_devices()
            for d in pref.devices: d.use = d.type == kind
            sc.cycles.device = "GPU"; break
        except Exception:
            pass
    sc.cycles.samples = 420
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(p) for p in pos], [], [tuple(int(i) for i in t) for t in tri])
    me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.update(calc_edges=True)
    me.normals_split_custom_set_from_vertices([tuple(n) for n in way])
    c = me.color_attributes.new("base", "FLOAT_COLOR", "POINT"); c.data.foreach_set("color", np.column_stack([base, np.ones(len(base))]).ravel().astype("f"))
    b = me.color_attributes.new("light", "FLOAT_COLOR", "POINT")
    me.color_attributes.active_color = b
    mt = bpy.data.materials.new("m"); mt.use_nodes = True; nt = mt.node_tree
    p = nt.nodes["Principled BSDF"]; at = nt.nodes.new("ShaderNodeVertexColor"); at.layer_name = "base"
    nt.links.new(at.outputs["Color"], p.inputs["Base Color"]); p.inputs["Roughness"].default_value = 0.7
    p.inputs["Subsurface Weight"].default_value = 0.22; p.inputs["Subsurface Scale"].default_value = 0.03; p.inputs["Subsurface Radius"].default_value = (1.0, 0.35, 0.18)
    me.materials.append(mt)
    ob = bpy.data.objects.new(name, me); sc.collection.objects.link(ob)
    from mathutils import Vector
    def lamp(at, size, watts, col):
        l = bpy.data.lights.new("l", "AREA"); l.size = size; l.energy = watts; l.color = col
        o = bpy.data.objects.new("l", l); o.location = at; o.rotation_euler = (Vector((0, 0.05, 0)) - Vector(at)).to_track_quat("-Z", "Y").to_euler(); sc.collection.objects.link(o)
    # The camera looks from -z, so +x is on the left of the picture. A warm key from above, a cold moon from the side, and a candle below.
    lamp((1.3, 1.7, -1.9), 1.0, 62, (1.0, 0.86, 0.68))
    lamp((-2.2, 0.5, -0.5), 1.2, 42, (0.45, 0.58, 1.0))
    lamp((-0.4, -1.6, -1.5), 0.5, 11, (1.0, 0.45, 0.18))
    lamp((1.6, 0.4, 1.6), 1.0, 50, (0.75, 0.40, 0.9))
    w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True; w.node_tree.nodes["Background"].inputs[0].default_value = (0.20, 0.16, 0.24, 1); w.node_tree.nodes["Background"].inputs[1].default_value = 0.55
    bpy.context.view_layer.objects.active = ob; ob.select_set(True)
    k = sc.render.bake; k.target = "VERTEX_COLORS"; k.use_pass_direct = k.use_pass_indirect = k.use_pass_color = True
    bpy.ops.object.bake(type="DIFFUSE", target="VERTEX_COLORS", pass_filter={"DIRECT", "INDIRECT", "COLOR"})
    if look:
        cam = bpy.data.cameras.new("c"); cam.lens = 85; co = bpy.data.objects.new("c", cam); co.location = (0.5, 0.12, -2.6); co.rotation_euler = (Vector((0, 0.06, 0)) - co.location).to_track_quat("-Z", "Y").to_euler(); sc.collection.objects.link(co); sc.camera = co
        sc.render.resolution_x = sc.render.resolution_y = 500; sc.cycles.samples = 64; sc.render.filepath = os.path.join(look, name + ".png"); sc.view_settings.view_transform = "Standard"; bpy.ops.render.render(write_still=True)
    out = np.empty(len(pos) * 4, "f"); me.color_attributes["light"].data.foreach_get("color", out)
    return out.reshape(-1, 4)[:, :3]


def save(name, pos, way, light, gloss, metal, tri):
    mid, half = (pos.max(0) + pos.min(0)) / 2, np.ptp(pos, axis=0).max() / 2
    p = np.round((pos - mid) / half * 32000).astype("<i2")
    n = np.round(way * 127).astype("i1")
    # Half as bright, so that what is brighter than white still fits.
    c = np.clip(light * 0.5, 0, 1); c = np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)
    c = np.round(np.column_stack([c, gloss]) * 255).astype("u1")
    k = np.round(np.clip(metal, 0, 1) * 255).astype("u1")
    with open(os.path.join(OUT, f"fine_{name}.mask"), "wb") as f:
        f.write(b"MASK" + struct.pack("<II4f", len(pos), len(tri), *mid, half))
        f.write(p.tobytes() + np.column_stack([n.view("u1"), k]).tobytes() + c.tobytes() + tri.astype("<u2").tobytes())
    print("%s: %d KB" % (name, os.path.getsize(os.path.join(OUT, f"fine_{name}.mask")) // 1024))

names = only or [*things.MASKS, *things.FINE]
if len(names) == 1:
    make(names[0])
else:
    # Blender falls over when it starts again with an empty scene, so each gets its own.
    for name in names:
        r = subprocess.run([bpy.app.binary_path, "-b", "--python", os.path.abspath(__file__), "--", name] + (["--look", look] if look else []), capture_output=True, text=True)
        print("".join(l + "\n" for l in r.stdout.splitlines() if l.startswith(name)) or f"{name} FAILED\n{r.stdout[-600:]}{r.stderr[-600:]}", end="", flush=True)
