"""Films of weapons and masks on nothing, turning around the middle. Reads a JSON list of shots:
    blender -b --python tools/teaser/scene.py -- SHOTS.json PIECES OUTDIR [every N] [cpu]
A shot: {name, frames, size:[w,h], thing:"shotgun"|"revolver"|"mask:NAME", parts:[...], from:{yaw,pitch,far,...}, to:{...}, lights:{...}}"""
import json, math, os, sys, tomllib
import bpy, numpy as np
from mathutils import Matrix, Vector
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../models"))
import shapes
from shapes import v
a = sys.argv[sys.argv.index("--") + 1:]
shots, pieces, out = json.load(open(a[0])), a[1], a[2]
every = int(a[a.index("every") + 1]) if "every" in a else 1
cpu = "cpu" in a
MOUNTS = tomllib.load(open(os.path.join(HERE, "../../data/mounts.toml"), "rb"))
PLACE = {w: {k: p["place"] for k, p in tomllib.load(open(os.path.join(HERE, "../../data/parts", w + ".toml"), "rb")).items() if isinstance(p, dict) and "place" in p} for w in ("shotgun", "revolver", "whip")}


def build(weapon, parts):
    """What the game does in mounted.rs, for how it lies on the table: a list of (file, piece, turn, at, size)."""
    M = MOUNTS[weapon]
    hides = [h for p in parts for h in M[p].get("hides", [])]
    got = [(f"laid_{weapon}", hides, np.eye(3), v(0, 0, 0), 1.0)]
    for p in parts:
        place = PLACE[weapon][p]
        if place in hides:
            continue
        at, size = v(*M["places"][place]["laid"]), 1.0
        for q in parts:
            m = M[q].get("moves", {}).get(place, {})
            at, size = at + v(*m.get("laid", (0, 0, 0))), size * m.get("size", 1.0)
            at = at + v(*M[q].get("moves", {}).get(p, {}).get("laid", (0, 0, 0)))
        for l in M[p].get("laid", []):
            got.append((l["file"], [], shapes.turn(*l.get("turn", (0, 0, 0))), at + v(*l.get("at", (0, 0, 0))) * size, l.get("size", 1.0) * size))
    return got


kept = {}
def mesh(file, hides):
    key = (file, tuple(sorted(hides)))
    if key in kept:
        return kept[key]
    d = np.load(os.path.join(pieces, file + ".npz"))
    tri = np.vstack([d[f"tri{i}"] for i, n in enumerate(d["names"]) if n not in hides])
    me = bpy.data.meshes.new(file)
    me.from_pydata(d["pos"].tolist(), [], tri.tolist())
    me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.update(calc_edges=True)
    me.normals_split_custom_set_from_vertices(d["way"].tolist())
    n = len(d["pos"])
    c = me.color_attributes.new("base", "FLOAT_COLOR", "POINT"); c.data.foreach_set("color", np.column_stack([d["base"], np.ones(n)]).ravel().astype("f"))
    c = me.color_attributes.new("kind", "FLOAT_COLOR", "POINT"); c.data.foreach_set("color", np.column_stack([d["gloss"], d["metal"], np.zeros(n), np.ones(n)]).ravel().astype("f"))
    me.materials.append(PAINT)
    kept[key] = me
    return me


def paint():
    mt = bpy.data.materials.new("paint"); mt.use_nodes = True; nt = mt.node_tree
    p, new, link = nt.nodes["Principled BSDF"], nt.nodes.new, nt.links.new
    b = new("ShaderNodeVertexColor"); b.layer_name = "base"
    k = new("ShaderNodeVertexColor"); k.layer_name = "kind"
    s = new("ShaderNodeSeparateColor"); link(k.outputs["Color"], s.inputs[0])
    # Rough where it's dull, and smears of dirt on everything that shines.
    co = new("ShaderNodeTexCoord")
    n = new("ShaderNodeTexNoise"); n.inputs["Scale"].default_value = 26; n.inputs["Detail"].default_value = 8; link(co.outputs["Object"], n.inputs["Vector"])
    f = new("ShaderNodeTexNoise"); f.inputs["Scale"].default_value = 240; f.inputs["Detail"].default_value = 4; link(co.outputs["Object"], f.inputs["Vector"])
    r = new("ShaderNodeMath"); r.operation = "MULTIPLY_ADD"; link(s.outputs[0], r.inputs[0]); r.inputs[1].default_value = -0.72; r.inputs[2].default_value = 0.86
    q = new("ShaderNodeMath"); q.operation = "MULTIPLY_ADD"; link(n.outputs["Fac"], q.inputs[0]); q.inputs[1].default_value = 0.42; q.inputs[2].default_value = -0.20
    t = new("ShaderNodeMath"); t.operation = "ADD"; t.use_clamp = True; link(r.outputs[0], t.inputs[0]); link(q.outputs[0], t.inputs[1])
    link(t.outputs[0], p.inputs["Roughness"]); link(s.outputs[1], p.inputs["Metallic"]); link(b.outputs["Color"], p.inputs["Base Color"])
    u = new("ShaderNodeBump"); u.inputs["Strength"].default_value = 0.16; u.inputs["Distance"].default_value = 0.0006; link(f.outputs["Fac"], u.inputs["Height"]); link(u.outputs[0], p.inputs["Normal"])
    return mt


def lamp(sc, at, aim, size, watts, col, wide=None):
    l = bpy.data.lights.new("l", "AREA"); l.energy = watts; l.color = col; l.size = size
    if wide:
        l.shape = "RECTANGLE"; l.size_y = wide
    o = bpy.data.objects.new("l", l); o.location = at
    o.rotation_euler = (Vector(aim) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    sc.collection.objects.link(o)
    return o


def hexa(h):
    c = np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255
    return tuple(np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4))


def plain(name, col, rough=0.5, glow=0.0, wax=0.0):
    mt = bpy.data.materials.new(name); mt.use_nodes = True; p = mt.node_tree.nodes["Principled BSDF"]
    p.inputs["Base Color"].default_value = (*hexa(col), 1); p.inputs["Roughness"].default_value = rough
    if glow:
        p.inputs["Emission Color"].default_value = (*hexa(col), 1); p.inputs["Emission Strength"].default_value = glow
    if wax:
        p.inputs["Subsurface Weight"].default_value = wax; p.inputs["Subsurface Radius"].default_value = (1.0, 0.45, 0.2); p.inputs["Subsurface Scale"].default_value = 0.05
    return mt


def turned_shape(name, rows, n, mt, wobble=None):
    """Rings on top of each other: (height, radius)."""
    pos, face = [], []
    for j, (y, r) in enumerate(rows):
        for i in range(n):
            a = math.tau * i / n; q = r * (1 + (wobble(a, y) if wobble else 0))
            pos.append((q * math.cos(a), y, q * math.sin(a)))
    for j in range(len(rows) - 1):
        for i in range(n):
            k = (i + 1) % n
            face.append((j * n + i, j * n + k, (j + 1) * n + k, (j + 1) * n + i))
    me = bpy.data.meshes.new(name); me.from_pydata(pos, [], face); me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.materials.append(mt); me.update()
    return me


def candle(sc, at, size, tall=0.9):
    """A candle that has burnt for a while. Gives its flame and its light, to move them."""
    rng = np.random.default_rng(3)
    root = bpy.data.objects.new("candle", None); root.location = at; root.scale = (size,) * 3; sc.collection.objects.link(root)
    def add(me, at=(0, 0, 0), scale=(1, 1, 1)):
        o = bpy.data.objects.new("c", me); o.parent = root; o.location = at; o.scale = scale; sc.collection.objects.link(o); return o
    wax = plain("wax", "#efd9a6", 0.38, 0, 0.9)
    drips = [(rng.uniform(0, math.tau), rng.uniform(0.25, 0.95), rng.uniform(0.10, 0.22)) for _ in range(11)]
    def wob(a, y):
        w = 0.02 * math.sin(3 * a + y * 9) + 0.014 * math.sin(7 * a - y * 15)
        for b, long, wide in drips:
            d = abs((a - b + math.pi) % math.tau - math.pi)
            if y > -long * tall:
                w += 0.17 * math.exp(-(d / wide) ** 2) * min(1, (y + long * tall) * 12)
            w += 0.20 * math.exp(-(d / wide / 1.2) ** 2 - ((y + long * tall) / 0.045) ** 2)
        return w
    rows = [(-tall * 1.6 + i * tall * 1.6 / 90, 0.15) for i in range(91)] + [(0.012, 0.146), (0.014, 0.13), (-0.01, 0.10), (-0.03, 0.05), (-0.035, 0.001)]
    add(turned_shape("wax", rows, 96, wax, wob))
    add(turned_shape("wick", [(-0.04, 0.009), (0.05, 0.008), (0.075, 0.010), (0.08, 0.001)], 10, plain("wick", "#1a0d08", 0.9)))
    f = [(0.0, 0.004), (0.02, 0.026), (0.05, 0.043), (0.09, 0.047), (0.14, 0.038), (0.20, 0.022), (0.27, 0.008), (0.31, 0.001)]
    out_ = plain("flame", "#ffa030", 0.5, 26); core = plain("core", "#fff0b0", 0.5, 60)
    fl = add(turned_shape("flame", f, 24, out_), (0, 0.045, 0)); add(turned_shape("core", [(y * 0.62, r * 0.55) for y, r in f], 20, core), (0, 0.06, -0.03)).parent = fl
    fl.visible_shadow = False
    fl.visible_camera = False
    for k in fl.children:
        k.visible_camera = k.visible_shadow = False
    l = bpy.data.lights.new("fire", "POINT"); l.color = (1.0, 0.50, 0.17); l.shadow_soft_size = 0.05 * size
    lo = bpy.data.objects.new("fire", l); lo.parent = root; lo.location = (0, 0.25, -0.02); sc.collection.objects.link(lo)
    return fl, l


bpy.ops.wm.read_factory_settings(use_empty=True)
PAINT = paint()
sc = bpy.context.scene
sc.render.engine = "CYCLES"
if not cpu:
    pref = bpy.context.preferences.addons["cycles"].preferences
    pref.compute_device_type = "OPTIX"; pref.get_devices()
    for d in pref.devices: d.use = d.type == "OPTIX"
    sc.cycles.device = "GPU"
sc.cycles.use_denoising = True
sc.cycles.denoiser = "OPENIMAGEDENOISE" if cpu else "OPTIX"
sc.cycles.max_bounces = 5
sc.render.film_transparent = True
sc.render.use_persistent_data = True
sc.view_settings.view_transform = "AgX"; sc.view_settings.look = "AgX - Very High Contrast"
sc.render.image_settings.file_format = "PNG"; sc.render.image_settings.color_mode = "RGBA"; sc.render.image_settings.compression = 15
w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True
cam = bpy.data.cameras.new("c"); co = bpy.data.objects.new("c", cam); sc.collection.objects.link(co); sc.camera = co
cam.sensor_width = 36

mix = lambda a, b, t: {k: (a[k] + (b.get(k, a[k]) - a[k]) * t if not isinstance(a[k], list) else [x + (y - x) * t for x, y in zip(a[k], b.get(k, a[k]))]) for k in a}
ease = {"line": lambda t: t, "out": lambda t: 1 - (1 - t) ** 3, "in": lambda t: t ** 3, "both": lambda t: t * t * (3 - 2 * t)}
BASE = dict(yaw=0.0, pitch=8.0, roll=0.0, far=3.0, lens=70.0, mid=[0.0, 0.0, 0.0], spin=0.0, shift=0.0, shift_y=0.0, fire=1.0, blow=0.0)

for s in shots:
    for o in [o for o in bpy.data.objects if o != co]:
        bpy.data.objects.remove(o)
    kind, _, name = s["thing"].partition(":")
    whole = [] if kind == "nothing" else [(name, [], np.eye(3), v(0, 0, 0), 1.0)] if kind == "mask" else build(kind, s.get("parts", []))
    fire = candle(sc, s["candle"]["at"], s["candle"]["size"], s["candle"].get("tall", 0.9)) if "candle" in s else None
    low, high = np.full(3, 9.0), np.full(3, -9.0)
    root = bpy.data.objects.new("root", None); sc.collection.objects.link(root)
    for file, hides, rot, at, size in whole:
        me = mesh(file, hides)
        o = bpy.data.objects.new(file, me); sc.collection.objects.link(o); o.parent = root
        m = np.eye(4); m[:3, :3] = rot * size; m[:3, 3] = at
        o.matrix_local = Matrix(m.tolist())
        q = np.empty(len(me.vertices) * 3, "f"); me.vertices.foreach_get("co", q); q = q.reshape(-1, 3) @ (rot * size).T + at
        low, high = np.minimum(low, q.min(0)), np.maximum(high, q.max(0))
    if "fit" in s:
        # Far enough that it fits into this much of the picture, from the side.
        s["from"] = {"mid": ((low + high) / 2 * [1, 1, 0]).tolist(), **s["from"]}
        s["from"]["far"] = max((high - low)[0], (high - low)[1] * 1.9) * s["from"].get("lens", BASE["lens"]) / 36 / s["fit"] + 0.1
        if "zoom" in s:
            s.setdefault("to", {})["far"] = s["from"]["far"] * s["zoom"]
    L = s.get("lights", {})
    key, rim, low_, back = (hexa(L.get(k, d)) for k, d in (("key", "#ffd9a8"), ("rim", "#ff3a2a"), ("low", "#ff8a30"), ("back", "#6a7cff")))
    p = L.get("power", 1.0)
    # The camera looks along +z, so things on the left are at +x.
    lamps = [((0.9, 1.7, -1.6), 0.9, 75, key, 0.5), ((-2.0, 0.35, 0.9), 0.35, 95, rim, 2.2), ((2.0, 0.2, 1.1), 0.35, 60, back, 2.0), ((-0.3, -1.5, -0.9), 1.2, 16, low_, None), ((0.0, 2.1, 0.7), 2.2, 45, rim, 0.25)]
    stay = [lamp(sc, at, (0, 0, 0), size, watts * p, col, wide) for at, size, watts, col, wide in lamps]
    for i, o in enumerate(stay):
        if L.get("off") and i in L["off"]:
            o.hide_render = True
    w.node_tree.nodes["Background"].inputs[0].default_value = (*hexa(L.get("air", "#241a30")), 1); w.node_tree.nodes["Background"].inputs[1].default_value = L.get("air_power", 0.5)
    sc.render.resolution_x, sc.render.resolution_y = s["size"]; sc.render.resolution_percentage = 100
    sc.cycles.samples = s.get("samples", 24)
    A = {**BASE, **s["from"]}; Z = {**A, **s.get("to", {})}
    n = s["frames"]
    flames = {}
    for f in range(0, n, s.get("every", every)):
        c = mix(A, Z, ease[s.get("ease", "line")](f / max(n - 1, 1) if not s.get("open") else f / n))
        # The thing turns, the light stays with the camera, so metal keeps flashing.
        root.matrix_world = Matrix.Rotation(math.radians(c["yaw"]), 4, "Y") @ Matrix.Rotation(math.radians(c["spin"]), 4, "X") @ Matrix.Translation(-Vector(c["mid"]))
        if fire:
            # It burns the same way however the film is cut.
            q = (s.get("time", 0) + f) / 60
            blow = c["blow"]
            wave = 0.5 + 0.22 * math.sin(q * 11.3) + 0.16 * math.sin(q * 23.7 + 1) + 0.12 * math.sin(q * 41 + 2)
            hot = c["fire"]
            if "out" in s["candle"]:
                # Somebody blows, it leans away, and then it's gone.
                u = f / 60 - s["candle"]["out"]
                hot, blow = hot * min(1, max(0, 1 - u * 9)) * (1 - 0.35 * min(1, max(0, (u + 0.30) / 0.3))), -1.1 * min(1, max(0, (u + 0.30) / 0.22))
            fire[0].scale = (hot ** 0.5 * (0.95 + 0.1 * wave), 1e-3 + hot * (0.85 + 0.35 * wave) * (1 - 0.35 * abs(blow)), hot ** 0.5 * 0.95)
            fire[0].rotation_euler = (0, 0, 0.10 * math.sin(q * 5.1) + 0.06 * math.sin(q * 13) + blow)
            fire[1].energy = s["candle"].get("watts", 60) * hot * (0.72 + 0.5 * wave)
        t = math.radians(c["pitch"])
        at = Vector((0, math.sin(t), -math.cos(t))) * c["far"]
        co.location = at
        look = (-at).to_track_quat("-Z", "Y").to_matrix().to_4x4()
        # to_track_quat keeps Z up. Here y is.
        z = at.normalized(); x = Vector((0, 1, 0)).cross(z).normalized(); y = z.cross(x)
        look = Matrix((x, y, z)).transposed() @ Matrix.Rotation(math.radians(c["roll"]), 3, "Z")
        co.matrix_world = Matrix.Translation(at) @ look.to_4x4()
        cam.lens = c["lens"]; cam.shift_x = c["shift"]; cam.shift_y = c["shift_y"]
        if fire:
            # Where the flame is in the picture, because it's drawn later: its foot, how tall one metre is there, how hot, and how it leans.
            from bpy_extras.object_utils import world_to_camera_view as see
            bpy.context.view_layer.update()
            size = s["candle"]["size"]; foot = Vector(s["candle"]["at"]) + Vector((0, 0.05 * size, 0))
            q0, q1 = see(sc, co, foot), see(sc, co, foot + Vector((0, size, 0)))
            flames[f] = [q0.x, 1 - q0.y, q1.y - q0.y, hot, wave, fire[0].rotation_euler.z]
        sc.render.filepath = os.path.join(out, f"{s['name']}_{f:04d}.png")
        bpy.ops.render.render(write_still=True)
    if flames:
        json.dump(flames, open(os.path.join(out, s["name"] + "_flame.json"), "w"))
    print("done", s["name"], flush=True)
