"""Words that slam onto the picture and bleed, on nothing:
    blender -b --python tools/teaser/slam.py -- SHOTS.json WORDDIR OUTDIR
A shot: {name, word (npz of letters.py), frames:[...], size, samples, lens, fill, yaw, pitch, roll, face, side, blood, all (all blood), at (picture it lands), power}"""
import json, math, os, sys
import bpy, numpy as np
from mathutils import Matrix, Vector
a = sys.argv[sys.argv.index("--") + 1:]; shots, words, out = json.load(open(a[0])), a[1], a[2]
hexa = lambda h: tuple(np.where((c := np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255) <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4))
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene
sc.render.engine = "CYCLES"; pref = bpy.context.preferences.addons["cycles"].preferences; pref.compute_device_type = "OPTIX"; pref.get_devices()
for d in pref.devices: d.use = d.type == "OPTIX"
sc.cycles.device = "GPU"; sc.cycles.use_denoising = True; sc.cycles.denoiser = "OPTIX"; sc.render.film_transparent = True
sc.view_settings.view_transform = "AgX"; sc.view_settings.look = "AgX - Very High Contrast"; sc.render.image_settings.color_mode = "RGBA"
w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True; w.node_tree.nodes["Background"].inputs[0].default_value = (*hexa("#5a3a56"), 1); w.node_tree.nodes["Background"].inputs[1].default_value = .8
cam = bpy.data.cameras.new("c"); co = bpy.data.objects.new("c", cam); sc.collection.objects.link(co); sc.camera = co; cam.sensor_width = 36
def paint(front, side=None, rough=.6):
    m = bpy.data.materials.new("p"); m.use_nodes = True; nt = m.node_tree; p = nt.nodes["Principled BSDF"]; p.inputs["Roughness"].default_value = rough; p.inputs["Base Color"].default_value = (*hexa(front), 1)
    if side:
        # The front is painted, the sides are the old wood, and dirt sits everywhere.
        n, l = nt.nodes.new, nt.links.new; g = n("ShaderNodeTexCoord"); s = n("ShaderNodeSeparateXYZ"); l(g.outputs["Normal"], s.inputs[0]); r = n("ShaderNodeMath"); r.operation = "GREATER_THAN"; r.inputs[1].default_value = .3; l(s.outputs[2], r.inputs[0])
        k = n("ShaderNodeTexNoise"); k.inputs["Scale"].default_value = 9; k.inputs["Detail"].default_value = 8; l(g.outputs["Object"], k.inputs["Vector"]); q = n("ShaderNodeMath"); q.operation = "MULTIPLY_ADD"; q.inputs[1].default_value = 1.3; q.inputs[2].default_value = .25; q.use_clamp = True; l(k.outputs["Fac"], q.inputs[0])
        def mix(x, y, f):
            o = n("ShaderNodeMix"); o.data_type = "RGBA"; f and l(f, o.inputs[0])
            for v, i in ((x, 6), (y, 7)): l(v, o.inputs[i]) if not isinstance(v, str) else setattr(o.inputs[i], "default_value", (*hexa(v), 1))
            return o.outputs[2]
        l(mix("#3a1a16", mix(side, front, r.outputs[0]), q.outputs[0]), p.inputs["Base Color"])
    return m
def solid(name, v, t, mt):
    me = bpy.data.meshes.new(name); me.from_pydata(np.asarray(v).tolist(), [], np.asarray(t).tolist()); me.materials.append(mt); me.update(); o = bpy.data.objects.new(name, me); sc.collection.objects.link(o); return o
def drip(long, wide, n=6):
    """A run of blood: thin, and a fat drop at its end."""
    b = wide * 1.9; rows = [(0, wide * 1.5), (-long * .25, wide * 1.05), (-long * .7, wide * .8), (-long + b * .6, wide * .85), (-long - b * .5, b), (-long - b * 1.3, b * .95), (-long - b * 2.1, b * .5), (-long - b * 2.4, 0.001)]
    v = [(r * math.cos(i * math.tau / n + j * .5), y, r * math.sin(i * math.tau / n + j * .5) * .9) for j, (y, r) in enumerate(rows)for i in range(n)]
    t = [q for j in range(len(rows) - 1) for i in range(n) for q in ((j * n + i, j * n + (i + 1) % n, (j + 1) * n + i), (j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i))]
    return v, t
def lamp(at, size, watts, col, wide=None):
    l = bpy.data.lights.new("l", "AREA"); l.energy = watts; l.color = hexa(col); l.size = size
    if wide: l.shape = "RECTANGLE"; l.size_y = wide
    o = bpy.data.objects.new("l", l); o.location = at; o.rotation_euler = (-Vector(at)).to_track_quat("-Z", "Y").to_euler(); sc.collection.objects.link(o)
for s in shots:
    for o in [o for o in bpy.data.objects if o != co]: bpy.data.objects.remove(o)
    d = np.load(os.path.join(words, s["word"] + ".npz")); rng = np.random.default_rng(s.get("seed", 4)); n = int(d["n"])
    red = [paint(c, None, .22) for c in ("#b01c2c", "#8d1222", "#c22a34")]; bone = paint("#e8d5b0", None, .5); face = red[0] if s.get("all") else paint(s.get("face", "#efe0bb"), s.get("side", "#7a2a1c"), .62)
    allv = np.vstack([d[f"v{i}"] for i in range(n)]); low, high = allv.min(0), allv.max(0); mid = (low + high) / 2; W = high[0] - low[0]
    root = bpy.data.objects.new("root", None); sc.collection.objects.link(root); runs = []
    for i in range(n):
        solid("l", d[f"v{i}"], d[f"t{i}"], face).parent = root
        if s.get("wet", 1):
            solid("b", d[f"bv{i}"] + [0, 0, .016], d[f"bt{i}"], red[0 if not s.get("all") else 1]).parent = root
            for x, y, long, wide, late in d[f"d{i}"]: runs.append((x, y, long, wide, late, i))
    lamp((-1.6, 2.6, 2.4), 1.0, 190, "#ffe4bd"); lamp((2.8, .6, -.6), .5, 170, "#ff4a2a", 2.5); lamp((-3.0, .3, -.4), .5, 120, "#6c7cff", 2.2); lamp((0, -1.6, 2.2), 1.6, 34, "#ff9a5a")
    cam.lens = s.get("lens", 34); far = W * cam.lens / 36 / s.get("fill", .8); cam.shift_y = s.get("shift_y", 0); cam.shift_x = s.get("shift_x", 0)
    k = W / 3.2
    bits = []
    for i in range(s.get("bits", 90)):
        L, r = rng.uniform(.03, .15) * k * 1.3, rng.uniform(.010, .03) * k * 1.3
        v = [(0, 0, L), (r, 0, -L * .5), (-r * .6, r, -L * .4), (-r * .6, -r, -L * .4)]; o = solid("s", v, [(0, 1, 2), (0, 2, 3), (0, 3, 1), (1, 3, 2)], bone if i % 7 == 6 else red[i % 3])
        ang = rng.uniform(0, math.tau); frm = np.array([rng.uniform(low[0], high[0]) - mid[0], rng.uniform(low[1], high[1]) - mid[1], rng.uniform(-.1, .1)]); go = np.array([math.cos(ang) * 1.5 + frm[0] / W * 2, math.sin(ang) + .25, rng.uniform(-.1, .9)]) * rng.uniform(.8, 4.2) * k; bits.append((o, frm, go, rng.uniform(-1, 1, 3)))
    sc.render.resolution_x, sc.render.resolution_y = s["size"]; sc.cycles.samples = s.get("samples", 32); land = s.get("at", 5)
    drops = []
    for f in s["frames"]:
        u = f - land; t = max(0, u) / 60
        for o in drops: bpy.data.objects.remove(o)
        drops = []
        if s.get("wet", 1):
            for x, y, long, wide, late, i in runs:
                g = 1 - math.exp(-max(0, t - late * .35) * 2.6); q = max(.0, long * g * s.get("runs", 1.0))
                if t <= late * .35: continue
                v, tr = drip(max(q, wide), wide); o = solid("d", np.array(v) + [x, y, .075], tr, red[1 if s.get("all") else 0]); o.parent = root; drops.append(o)
        # It comes from behind the camera, hits, and gives a little.
        z = far * .93 * (max(0, -u) / land) ** 1.5 if u < 0 else -.16 * k * math.exp(-u * .35) * math.cos(u * 1.1)
        sh = 0 if u < 0 else .035 * k * math.exp(-u * .22)
        root.matrix_world = Matrix.Translation((sh * math.sin(u * 2.9), sh * math.cos(u * 3.7), z)) @ Matrix.Rotation(math.radians(s.get("yaw", 0)), 4, "Y") @ Matrix.Rotation(math.radians(s.get("pitch", 0)), 4, "X") @ Matrix.Rotation(math.radians(s.get("roll", 0) + (0 if u < 0 else 1.6 * math.exp(-u * .2) * math.sin(u * 1.3))), 4, "Z") @ Matrix.Translation(-Vector(mid))
        for o, frm, go, sp in bits:
            o.hide_render = u < 0; drag = (1 - math.exp(-t * 3)) / 3; p = frm + go * drag; p[1] -= 2.6 * k * t * t
            o.location = p; o.rotation_euler = (Vector(go) + Vector((0, -5.2 * k * t, 0))).to_track_quat("Z", "Y").to_euler(); o.rotation_euler.rotate_axis("Z", sp[0] * 6 + t * 9 * sp[1])
        co.location = (0, 0, far); co.rotation_euler = (0, 0, 0)
        sc.render.filepath = os.path.join(out, f"{s['name']}_{f:04d}.png"); bpy.ops.render.render(write_still=True)
    print("done", s["name"], flush=True)
