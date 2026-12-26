"""The workshop wall with the calendar and all the masks, by candlelight:
    blender -b --python tools/teaser/wall.py -- SHOTS.json PIECES OUTDIR CALENDAR.png
A shot: {name, frames:[...], size, samples, far, look:[x,y], turned: 0 (away) to 1 (all look at you), lit: how far the light reaches}"""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); src = open(os.path.join(HERE, "scene.py")).read()
exec(compile(src[:src.index("\nfor s in shots:")], os.path.join(HERE, "scene.py"), "exec"))
calendar = sys.argv[-1]
# name, x, y, size, how it hangs, where it looks when it doesn't look at you
HANG = [("bride", 1.32, .66, .62, 3, 35), ("butcher", -1.32, .66, .68, -4, -40), ("buzzard", 1.34, -.70, .66, -5, -35), ("cheat", -1.62, -.62, .66, 5, 30), ("beggar", 2.42, .72, .64, -3, 30), ("fallen", -2.45, .74, .68, 4, 40),
        ("eel", 2.45, -.68, .64, 6, -30), ("toothless", -2.62, -.66, .64, -6, -35), ("penitent", .42, 1.36, .50, 2, 30), ("runaway", -.52, 1.34, .52, -3, -30), ("bride", 3.5, 0, .6, 3, 30), ("buzzard", -3.6, .05, .6, 0, -30)]
WOOD = [plain(f"w{i}", c, .75) for i, c in enumerate(("#4a2c22", "#3f2620", "#553326", "#38211d"))]
def box(x, y, z, w_, h, d, mt):
    v_ = [(x + a_ * w_ / 2, y + b * h / 2, z + c * d / 2) for a_ in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
    me = bpy.data.meshes.new("b"); me.from_pydata(v_, [], [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]); me.materials.append(mt); me.update(); o = bpy.data.objects.new("b", me); sc.collection.objects.link(o); return o
for s in shots:
    for o in [o for o in bpy.data.objects if o != co]: bpy.data.objects.remove(o)
    rng = np.random.default_rng(2); x = -7.0; i = 0
    while x < 7:
        wide = rng.uniform(.34, .55); box(x + wide / 2, 0, .62 + rng.uniform(0, .03), wide - .02, 7, .1, WOOD[i % 4]); x += wide; i += 1
    box(0, -1.62, .30, 14, .10, .60, WOOD[2])
    img = bpy.data.materials.new("cal"); img.use_nodes = True; nt = img.node_tree; te = nt.nodes.new("ShaderNodeTexImage"); te.image = bpy.data.images.load(os.path.abspath(calendar)); nt.links.new(te.outputs[0], nt.nodes["Principled BSDF"].inputs["Base Color"]); nt.nodes["Principled BSDF"].inputs["Roughness"].default_value = .8
    cw, ch = .60, .76
    for k in range(4): box(.01 * k, -.18 - .012 * k, .52 + .012 * k, cw * 2, ch * 2, .008, plain("pap", "#d8c9a0", .9))
    me = bpy.data.meshes.new("cal"); me.from_pydata([(cw, -ch - .18, .505), (-cw, -ch - .18, .505), (-cw, ch - .18, .505), (cw, ch - .18, .505)], [], [(0, 1, 2, 3)]); uv = me.uv_layers.new(); [setattr(uv.data[j], "uv", q) for j, q in enumerate([(0, 0), (1, 0), (1, 1), (0, 1)])]; me.materials.append(img); me.update(); o = bpy.data.objects.new("cal", me); sc.collection.objects.link(o)
    faces = []
    for name, x, y, size, hang, away in HANG:
        o = bpy.data.objects.new(name, mesh(name, [])); sc.collection.objects.link(o); faces.append((o, x, y, size, hang, away))
    fl, fire = candle(sc, (-.92, -.86, -.30), .62, .95); L = s.get("lit", 1.0)
    lamp(sc, (0, 3.2, -2.5), (0, 0, .5), 2.5, 70 * L, hexa("#5a6cff"), None); lamp(sc, (4.5, 1.5, -1.5), (0, 0, .5), 1.0, 60 * L, hexa("#ff5a30"), None); lamp(sc, (2.6, -1.3, -2.2), (1.8, .2, .5), .8, 55 * L, hexa("#ff9a40"), None)
    w.node_tree.nodes["Background"].inputs[0].default_value = (*hexa("#1a1024"), 1); w.node_tree.nodes["Background"].inputs[1].default_value = .35
    sc.render.film_transparent = False; sc.render.resolution_x, sc.render.resolution_y = s["size"]; sc.render.resolution_percentage = 100; sc.cycles.samples = s.get("samples", 48)
    for f in s["frames"]:
        for o, x, y, size, hang, away in faces:
            to = math.degrees(math.atan2(-x, 5.0)); yaw = away * (1 - s.get("turned", 1)) + to * s.get("turned", 1)
            o.matrix_world = Matrix.Translation((x, y, .30)) @ Matrix.Rotation(math.radians(hang), 4, "Z") @ Matrix.Rotation(math.radians(-yaw), 4, "Y") @ Matrix.Scale(size, 4)
        q = f / 60; wave = .5 + .22 * math.sin(q * 11.3) + .16 * math.sin(q * 23.7 + 1); fl.scale = (.95, .85 + .35 * wave, .95); fire.energy = 135 * L * (.72 + .5 * wave)
        fl.visible_camera = True
        for k in fl.children: k.visible_camera = True
        lx, ly = s.get("look", [0, 0]); at = Vector((lx, ly + .1, -s["far"]))
        look = Matrix(((-1, 0, 0), (0, 1, 0), (0, 0, -1))).to_4x4()
        co.matrix_world = Matrix.Translation(at) @ look; cam.lens = 50; cam.shift_x = cam.shift_y = 0
        sc.render.filepath = os.path.join(out, f"{s['name']}_{f:04d}.png"); bpy.ops.render.render(write_still=True)
    print("done", s["name"], flush=True)
