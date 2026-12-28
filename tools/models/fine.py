"""The masks and parts again, for when you look at one: twenty times as fine, painted, and with real light worked out by Blender.
The game only adds what shines. Writes data/models/fine_NAME.mask, which only frontends/raylib/src/fine.rs reads.

    blender -b --python tools/models/fine.py -- [NAME...] [--look DIR] [cpu]

laid_whip and laid_shotgun are the weapons on the table, and on_PART is a part that sits on one of them (see mounted.py).
Those are baked together with their weapon, so make the weapon first. `cpu` leaves the graphics card alone.
"""
import math, os, re, struct, subprocess, sys, tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
look = args.pop(args.index("--look") + 1) if "--look" in args else None
cpu = "cpu" in args
only = [a for a in args if a not in ("--look", "cpu")]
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
# For what lies on the table. It's modelled finely already and only needs enough points for the light along it.
TABLE = False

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
    if TABLE:
        return finer(m, int(np.max(np.ptp(m.pos, axis=0)) > 0.06), min(max(size * 0.10, 0.0004), 0.004))
    return finer(m, 1, max(size * 0.10, 0.001))
def sheet(f, nu, nv, mat, wrap=False, smooth=30.0):
    if TABLE:
        rows = [[v(*f(i / nu, j / nv)) for i in range(nu + 1)] for j in range(nv + 1)]
        at = []
        for j in range(nv):
            far = max(np.linalg.norm(a - b) for a, b in zip(rows[j], rows[j + 1]))
            k = min(math.ceil(far / 0.016), 60)
            at += [(j, q / k) for q in range(k)]
        at.append((nv - 1, 1.0))
        between = lambda u, w: (lambda j, q, i: tuple(rows[j][i] * (1 - q) + rows[j + 1][i] * q))(*at[int(round(w * (len(at) - 1)))], int(round(u * nu)))
        paint = (lambda u, w: mat(u, (at[int(w * (len(at) - 1))][0] + 0.5) / nv)) if callable(mat) else mat
        return _sheet(between, nu, len(at) - 1, paint, wrap, smooth)
    m = _sheet(f, nu, nv, mat, wrap, smooth)
    # What is already round enough stays as it is.
    return m if MANY < 13 and nu * nv > 420 else finer(m, 2 if nu * nv < 260 else 1)

shapes.sculpt, shapes.hull, shapes.sheet = sculpt, hull, sheet
import build, things, mounted
mounted.FINE = True
for mod in (build, things, mounted):
    mod.sculpt, mod.hull, mod.sheet = sculpt, hull, sheet

# The colours are the game's own.
RS = open(os.path.join(HERE, "../../frontends/raylib/src/models.rs")).read()
NAMES = ["skin", "cheek", "brow", "nose", "lip", "cloth0", "cloth1", "cloth2", "trim"]
PAINTS = {k: dict(zip(NAMES, re.findall(r'"(#\w+)"', c))) for k, c in re.findall(r'"(\w+)" => (\["#[^\]]+\])', RS)}
FIXED = {n: c for names, c in re.findall(r'((?:"\w+"(?: \| )?)+) => of\("(#\w+)"', RS) for n in re.findall(r'"(\w+)"', names)}
# In the world steel is as purple as the night. From close by it isn't.
FIXED |= {"burlap": "#a5814f", "steel": "#6c7578", "steel2": "#454c50", "leather": "#5a2f1d", "leather2": "#8a4526", "cord": "#7a4a2c", "hair": "#1d1412", "trimmed": "#d6a03c", "veil": "#241628", "scale": "#3f7a4a", "scale2": "#c2a45a", "scale3": "#2c5a40"}
LIKE = dict(cloth0="#96262b", cloth1="#2f7f78", cloth2="#5b2244", trim="#d08e2c", skin="#c98a5c", lip="#96262b", nose="#96262b", cheek="#96262b")
# How much it shines, and how much of it is metal.
SHINE = {"trim": (0.80, 1.0), "brass": (0.85, 1.0), "steel": (0.8, 1.0), "steel2": (0.7, 1.0), "leather": (0.42, 0), "leather2": (0.45, 0), "teeth": (0.85, 0), "white": (0.75, 0), "bone": (0.6, 0), "ink": (0.35, 0), "lip": (0.92, 0), "red": (0.5, 0), "rope": (0.12, 0), "burlap": (0.10, 0), "wood": (0.55, 0), "cloth0": (0.6, 0), "cloth1": (0.72, 0), "cloth2": (0.6, 0), "tooth": (0.8, 0), "hair": (0.85, 0), "veil": (0.75, 0), "scale": (0.85, 0), "scale2": (0.6, 0), "scale3": (0.85, 0), "trimmed": (0.7, 1.0), "ribbon": (0.4, 0), "ember": (0.3, 0)}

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


def mount(name):
    """Which weapon a part is made for, and where it goes on it, from data/mounts.toml."""
    with open(os.path.join(HERE, "../../data/mounts.toml"), "rb") as f:
        t = tomllib.load(f)
    for weapon, all in t.items():
        for part, d in all.items():
            for l in d.get("laid", []) if part != "places" else []:
                if l["file"] == name:
                    with open(os.path.join(HERE, "../../data/parts", weapon + ".toml"), "rb") as f:
                        place = l.get("on") or tomllib.load(f)[part]["place"]
                    # On the end of a cord, or somewhere else that isn't its own place.
                    at = v(*all["places"][place]["laid"]) + v(*l.get("at", (0, 0, 0))) + v(*d.get("moves", {}).get(place, {}).get("laid", (0, 0, 0)))
                    return weapon, at, shapes.turn(*l.get("turn", (0, 0, 0))), l.get("size", 1.0), d.get("hides", [])
    raise SystemExit(f"{name} isn't in data/mounts.toml")


def read(name, hides):
    """The pieces of a finished weapon, to stand in the light of its parts."""
    pos, tri = [], []
    with open(os.path.join(OUT, f"fine_{name}.mask"), "rb") as f:
        b = f.read()
    n, i = struct.unpack_from("<I", b, 4)[0], 24
    mid, half = np.array(struct.unpack_from("<3f", b, 8)), struct.unpack_from("<f", b, 20)[0]
    for _ in range(n):
        piece = b[i:i + 16].rstrip(b"\0").decode()
        p, t = struct.unpack_from("<II", b, i + 16)
        i += 24
        if piece not in hides:
            tri.append(np.frombuffer(b, "<u2", t * 3, i + p * 14).reshape(-1, 3).astype(int) + sum(map(len, pos)))
            pos.append(np.frombuffer(b, "<i2", p * 3, i).reshape(-1, 3) / 32000 * half + mid)
        i += p * 14 + t * 6
    return np.vstack(pos), np.vstack(tri)


def make(name):
    global MANY, TABLE
    mask = name in things.MASKS
    MANY = 13 if mask else 5
    TABLE = name.startswith(("laid_", "on_"))
    things.MARKS = mask
    around = None
    if name.startswith("on_"):
        weapon, at, rot, size, hides = mount(name)
        if name in mounted.HAND:
            # Turned from how you hold it to how it lies.
            m = mounted.HAND[name]().moved(rot=np.array([[0, 0, 1], [0, 1, 0], [-1, 0, 0]], float))
        else:
            m = mounted.LAID[name]()
        p, t = read("laid_" + weapon, hides)
        around = ((p - at) @ rot / size, t, rot)
    else:
        m = (things.MASKS if mask else things.FINE)[name]()
    pieces = m if isinstance(m, list) else [("", m)]
    names = [n for n, _ in pieces]
    pieces = [flatten(p) for _, p in pieces]
    which = np.concatenate([np.full(len(p.tri), i) for i, p in enumerate(pieces)])
    m = sum(pieces[1:], pieces[0])
    good = np.linalg.norm(np.cross(m.pos[m.tri[:, 1]] - m.pos[m.tri[:, 0]], m.pos[m.tri[:, 2]] - m.pos[m.tri[:, 0]]), axis=1) > 1e-11
    m.tri, m.angle, m.mat, which = m.tri[good], m.angle[good], [q for q, g in zip(m.mat, good) if g], which[good]
    _, who = np.unique(np.round(m.pos, 5), axis=0, return_inverse=True)
    who = who.ravel()
    nrm = normals(m, who)
    mats = sorted(set(m.mat)); mi = np.array([mats.index(q) for q in m.mat])
    # A point for every place, direction and paint.
    key = np.column_stack([who[m.tri].ravel(), np.repeat(mi, 3), np.repeat(which, 3), np.round(nrm.reshape(-1, 3) * 12).astype(int)])
    _, first, ids = np.unique(key, axis=0, return_index=True, return_inverse=True)
    pos, way, mat = m.pos[m.tri].reshape(-1, 3)[first], nrm.reshape(-1, 3)[first], np.repeat(mi, 3)[first]
    tri, place = ids.reshape(-1, 3), who[m.tri].ravel()[first]
    # Blender doesn't survive a triangle that uses a point twice.
    real = (tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 2] != tri[:, 0])
    tri, nrm, m.tri, which = tri[real], nrm[real], m.tri[real], which[real]
    print(name, len(tri), "triangles,", len(pos), "points")
    if max(len(np.unique(tri[which == i])) for i in range(len(names))) > 65000:
        raise SystemExit("too many points in one piece")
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
    bend = out[place]
    paint = PAINTS.get(name, LIKE)
    base = np.array([srgb(paint.get(q, FIXED.get(q, "#ff00ff"))) for q in mats])[mat]
    shine = np.array([SHINE.get(q, (0.7, 0)) for q in mats])[mat]
    n1, n2 = field(pos, 1, 9), field(pos, 2, 34)
    base = base * (1 + 0.22 * n1 + 0.12 * n2)[:, None]
    metal, dark = shine[:, 1] > 0, np.array([q == "ink" for q in mats])[mat]
    worn = np.clip((bend - 0.13 + 0.05 * n2) * 9, 0, 1) * ~dark
    # Red clay under gold, bright steel under dark steel, and leather only gets a little paler.
    kind = lambda *names: np.array([q in names for q in mats])[mat]
    worn = worn * np.where(kind("leather", "leather2", "red", "rope", "hair", "veil", "ribbon"), 0.10, np.where(kind("steel", "steel2"), 0.5, 1.0))
    under = np.where(metal[:, None], np.where(kind("steel", "steel2")[:, None], srgb("#aab4b6"), srgb("#8a4a1c")), srgb("#d8c49a"))
    base = base * (1 - worn * 0.75)[:, None] + under * (worn * 0.75)[:, None]
    gloss = shine[:, 0] * (1 - 0.6 * worn) * (1 + 0.18 * n1)
    metal = shine[:, 1] * (1 - worn * ~kind("steel", "steel2"))
    deep = np.clip((-bend - 0.05 + 0.03 * n1) * 7, 0, 1)
    base = np.clip(base * (1 - 0.72 * deep)[:, None] + srgb("#1c0f0c") * (0.4 * deep)[:, None], 0.002, 1)
    gloss = np.clip(gloss * (1 - 0.7 * deep), 0.05, 1)
    light = bake(name, pos, tri, way, base, around)
    save(name, pos, way, light, gloss, metal, [(n, tri[which == i]) for i, n in enumerate(names)])


def bake(name, pos, tri, way, base, around=None):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    pref = bpy.context.preferences.addons["cycles"].preferences
    for kind in () if cpu else ("OPTIX", "CUDA"):
        try:
            pref.compute_device_type = kind; pref.get_devices()
            for d in pref.devices: d.use = d.type == kind
            sc.cycles.device = "GPU"; break
        except Exception:
            pass
    sc.cycles.samples = 200 if cpu else 420
    if cpu:
        sc.render.threads_mode, sc.render.threads = "FIXED", 4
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
    from mathutils import Matrix, Vector
    turned = np.eye(3)
    if around:
        # The weapon it sits on takes light away, and the lamps stay where they are for the weapon.
        p, t, turned = around
        we = bpy.data.meshes.new("w"); we.from_pydata([tuple(q) for q in p], [], [tuple(int(i) for i in q) for q in t]); we.materials.append(bpy.data.materials.new("w"))
        sc.collection.objects.link(bpy.data.objects.new("w", we))
        me.materials[0].node_tree.nodes["Principled BSDF"].inputs["Subsurface Weight"].default_value = 0.08
    def lamp(at, size, watts, col):
        at = tuple(np.array(at) @ turned)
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


def save(name, pos, way, light, gloss, metal, pieces):
    mid, half = (pos.max(0) + pos.min(0)) / 2, np.ptp(pos, axis=0).max() / 2
    p = np.round((pos - mid) / half * 32000).astype("<i2")
    n = np.round(way * 127).astype("i1")
    # Half as bright, so that what is brighter than white still fits.
    c = np.clip(light * 0.5, 0, 1); c = np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)
    c = np.round(np.column_stack([c, gloss]) * 255).astype("u1")
    k = np.round(np.clip(metal, 0, 1) * 255).astype("u1")
    def body(mine):
        return p[mine].tobytes() + np.column_stack([n.view("u1"), k])[mine].tobytes() + c[mine].tobytes()
    file = os.path.join(OUT, f"fine_{name}.mask")
    with open(file, "wb") as f:
        if len(pieces) == 1:
            f.write(b"MASK" + struct.pack("<II4f", len(pos), len(pieces[0][1]), *mid, half) + body(slice(None)) + pieces[0][1].astype("<u2").tobytes())
        else:
            # Several pieces in one measure, each with its own points.
            f.write(b"LAID" + struct.pack("<I4f", len(pieces), *mid, half))
            for q, tri in pieces:
                mine, ids = np.unique(tri, return_inverse=True)
                f.write(q.encode().ljust(16, b"\0") + struct.pack("<II", len(mine), len(tri)) + body(mine) + ids.astype("<u2").tobytes())
    print("%s: %d KB" % (name, os.path.getsize(file) // 1024))

names = only or [*things.MASKS, *things.FINE, *(n for n in [*mounted.HAND, *mounted.LAID] if n not in ("on_spur_wheel", "on_bell", "on_rope_bead", "on_grapnel") and not n.endswith("_left"))]
if len(names) == 1:
    make(names[0])
else:
    # Blender falls over when it starts again with an empty scene, so each gets its own.
    for name in names:
        r = subprocess.run([bpy.app.binary_path, "-b", "--python", os.path.abspath(__file__), "--", name] + (["--look", look] if look else []) + ["cpu"] * cpu, capture_output=True, text=True)
        print("".join(l + "\n" for l in r.stdout.splitlines() if l.startswith(name)) or f"{name} FAILED\n{r.stdout[-600:]}{r.stderr[-600:]}", end="", flush=True)
