"""The first scene of the second teaser: pages torn off the calendar, the camera jumps back, and one mask after the other looks at you.
    blender -b --python tools/teaser/wallfilm.py -- open|match PIECES OUTDIR FROM TO STEP PERCENT CALENDAR.png
`match` is the end: a match in the dark lights the candle, and its last picture is the first one of `open`."""
import os, sys, math
HERE = os.path.dirname(os.path.abspath(__file__)); src = open(os.path.join(HERE, "wall.py")).read()
arg = sys.argv[sys.argv.index("--") + 1:]; what, pieces_, out_, f0, f1, step, pct, cal_ = arg[0], arg[1], arg[2], *map(int, arg[3:7]), arg[7]
nothing = "/tmp/no-shots.json"; open(nothing, "w").write("[]"); sys.argv = sys.argv[:sys.argv.index("--") + 1] + [nothing, pieces_, out_, cal_]
exec(compile(src[:src.index("\nfor s in shots:")], os.path.join(HERE, "wall.py"), "exec"))
B = 60 * 60 / 140; N = 411
P = [0, 3, 5, 7, 8.5, 10, 11, 12, 12.75, 13.5, 14, 14.5, 14.8, 15.05, 15.25, 15.4, 15.5, 15.58]; T = [round(b * B) for b in P]
FAR = [2.45 * (7.9 / 2.45) ** ((k / 17) ** .95) for k in range(18)]
rng = np.random.default_rng(2); x = -9.0; i = 0
while x < 9:
    wide = rng.uniform(.34, .55); box(x + wide / 2, 0, .62 + rng.uniform(0, .03), wide - .02, 9, .1, WOOD[i % 4]); x += wide; i += 1
box(0, -1.62, .30, 18, .10, .60, WOOD[2])
img = bpy.data.materials.new("cal"); img.use_nodes = True; nt = img.node_tree; te = nt.nodes.new("ShaderNodeTexImage"); te.image = bpy.data.images.load(os.path.abspath(cal_)); nt.links.new(te.outputs[0], nt.nodes["Principled BSDF"].inputs["Base Color"]); nt.nodes["Principled BSDF"].inputs["Roughness"].default_value = .8
cw, ch, cy = .60, .76, -.18
for k in range(4): box(.01 * k, cy - .012 * k, .52 + .012 * k, cw * 2, ch * 2, .008, plain("pap", "#d8c9a0", .9))
def page(z, top=1.0):
    """The calendar's picture on a sheet that can bend. The red strip with the nails stays on the wall."""
    n, m = 14, 18; pos = [(cw - 2 * cw * i / n, -ch + 2 * ch * top * j / m, 0) for j in range(m + 1) for i in range(n + 1)]; uv = [(i / n, top * j / m) for j in range(m + 1) for i in range(n + 1)]
    t = [(j * (n + 1) + i, (j + 1) * (n + 1) + i, (j + 1) * (n + 1) + i + 1, j * (n + 1) + i + 1) for j in range(m) for i in range(n)]
    me = bpy.data.meshes.new("page"); me.from_pydata(pos, [], t); u = me.uv_layers.new()
    for l in me.loops: u.data[l.index].uv = uv[l.vertex_index]
    me.materials.append(img); me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.update(); o = bpy.data.objects.new("page", me); o.location = (0, cy, z); sc.collection.objects.link(o); return o, pos
page(.505)
S = lambda u: max(0, min(1, u)) ** 2 * (3 - 2 * max(0, min(1, u)))
def key(o, f, **k):
    for p, q in k.items(): setattr(o, p, q); o.keyframe_insert(p, frame=f)
if what == "open":
    for k, t in enumerate(T[1:], 1):
        o, pos = page(.495, .875); o.shape_key_add(name="flat"); c = o.shape_key_add(name="bent"); side = (-1, 1)[k % 2]; r = np.random.default_rng(k)
        for i, (x, y, z) in enumerate(pos):
            v_ = (y + ch) / (2 * ch * .875); a_ = (1 - v_) * 1.9 + .25 * side * x / cw; c.data[i].co = (x * (1 - .10 * (1 - v_)), y + .30 * (1 - v_) ** 2 * (1 + .3 * side * x), -.62 * math.sin(min(a_, 1.6)) * (1 - v_) - .05 * math.sin(x * 7 + k))
        far = FAR[k]; long = max(9, min(26, 26 - k * .8)); last = False
        if last: long = 411 - t - 4; far = FAR[17]
        o.hide_render = True; o.keyframe_insert("hide_render", frame=0); o.hide_render = False; o.keyframe_insert("hide_render", frame=t - 5); o.hide_render = True; o.keyframe_insert("hide_render", frame=t + round(long) + (2 if not last else 60))
        for f in range(t - 5, t + round(long) + 3):
            u = (f - t) / long; c.value = S((f - t + 5) / 9) * (1 - .35 * max(0, u)); c.keyframe_insert("value", frame=f)
            g = max(0, u); z = .495 - .04 * S((f - t + 5) / 5) - (far + .7 if not last else far - .28) * min(g, 1 if last else 9) ** 1.7
            if last: g = min(g, 1); loc = (.5 * math.sin(g * 3.14), cy + .26 * g + .35 * math.sin(g * 3.14), z); rot = (.9 * math.sin(g * 3.1), .8 * math.sin(g * 3.1), .5 * math.sin(g * 3.1))
            else: loc = (-side * (1.0 + r.uniform(0, .5)) * g ** 1.2, cy + (.55 + r.uniform(-.1, .5) * 0) * g, z); rot = (1.1 * g, side * 2.3 * g, side * 1.5 * g)
            key(o, f, location=loc, rotation_euler=rot)
faces = []
turn_at = {i: T[k] for i, k in enumerate((9, 7, 12, 8, 10, 13, 11, 14, 15, 13, 17, 17))}
for i, (name, x, y, size, hang, away) in enumerate(HANG):
    o = bpy.data.objects.new(name, mesh(name, [])); sc.collection.objects.link(o); o.rotation_mode = "QUATERNION"; to = math.degrees(math.atan2(-x, 5.5))
    for f in range(0, N + 1):
        w_ = 0 if what != "open" else S((f - turn_at[i] - 1) / 5); yaw = away * (1 - w_) + to * w_
        if f in (0, N) or 0 < w_ < 1 or f in (turn_at[i], turn_at[i] + 7):
            m = Matrix.Rotation(math.radians(hang), 4, "Z") @ Matrix.Rotation(math.radians(-yaw), 4, "Y"); key(o, f, location=(x, y, .30), rotation_quaternion=m.to_quaternion())
    o.scale = (size,) * 3
fl, fire = candle(sc, (-.92, -.86, -.30), .62, .95)
key_ = [lamp(sc, (0, 3.2, -2.5), (0, 0, .5), 2.5, 34, hexa("#5a6cff"), None), lamp(sc, (4.5, 1.5, -1.5), (0, 0, .5), 1.0, 60, hexa("#ff5a30"), None), lamp(sc, (2.6, -1.3, -2.2), (1.8, .2, .5), .8, 55, hexa("#ff9a40"), None)]; watts = [34, 60, 55]
bgn = w.node_tree.nodes["Background"]; bgn.inputs[0].default_value = (*hexa("#1a1024"), 1); bgn.inputs[1].default_value = .35
fl.visible_camera = True
for k in fl.children: k.visible_camera = True
match = bpy.data.lights.new("match", "POINT"); match.color = (1, .62, .30); match.shadow_soft_size = .04; mo = bpy.data.objects.new("match", match); sc.collection.objects.link(mo)
head = bpy.data.objects.new("head", turned_shape("head", [(-.02, .002), (0, .022), (.03, .030), (.07, .022), (.13, .006), (.16, .001)], 14, plain("mf", "#ffd070", .5, 40))); sc.collection.objects.link(head); stick = bpy.data.objects.new("stick", turned_shape("stick", [(-.9, .012), (0, .012), (.01, .001)], 8, plain("st", "#c8a060", .8))); sc.collection.objects.link(stick)
sc.render.film_transparent = False; sc.render.resolution_x, sc.render.resolution_y = 1920, 1080; sc.render.resolution_percentage = pct; sc.cycles.samples = 28; sc.render.threads_mode = 'FIXED'; sc.render.threads = 5; sc.render.use_motion_blur = True; sc.render.motion_blur_shutter = .5; sc.render.motion_blur_position = "START"
co.rotation_mode = "QUATERNION"; cam.lens = 50; base = Matrix(((-1, 0, 0), (0, 1, 0), (0, 0, -1))).to_quaternion()
for f in range(0, N + 1):
    k = max(i for i, t in enumerate(T) if t <= f) if what == "open" else 0; u = f - T[k]
    far = FAR[k] * (1 + (.020 * min(u, 90) / 90)) * (1 - .035 * math.exp(-u * .35) * (k > 0)); q = min(1, (far - 2.45) / 3)
    co.location = (-.46 * (1 - q), -.38 + .42 * q, -far); co.rotation_quaternion = base; co.keyframe_insert("location", frame=f); co.keyframe_insert("rotation_quaternion", frame=f)
for act in bpy.data.actions:
    try: fcs = act.fcurves
    except AttributeError: fcs = [c for l in act.layers for s_ in l.strips for b in s_.channelbags for c in b.fcurves]
    for c in fcs:
        for p in c.keyframe_points: p.interpolation = "LINEAR"
        if co.animation_data and act == co.animation_data.action:
            # A jump is a cut: nothing in between.
            for p in c.keyframe_points:
                if round(p.co[0]) + 1 in T[1:] and what == "open": p.interpolation = "CONSTANT"
LIT = 34  # the picture of `match` where the candle takes the fire
for f in range(f0, f1, step):
    sc.render.use_motion_blur = what == 'open' and any(-6 < f - q < 30 for q in T[1:]); sc.frame_set(f if what == "open" else 0)
    q = (f if what == "open" else f - f1) / 60; wave = .5 + .22 * math.sin(q * 11.3) + .16 * math.sin(q * 23.7 + 1) + .12 * math.sin(q * 41 + 2) * .5; hot = 1.0; lights = 1.0; match.energy = 0; head.hide_render = stick.hide_render = True
    if what == "match":
        hot = S((f - LIT) / 16); lights = S((f - LIT) / 26); flare = 0 if f < 6 else (1 + 2.2 * math.exp(-(f - 6) * .22)) * (1 - S((f - LIT - 6) / 14)); match.energy = 26 * flare; go = S((f - 8) / (LIT - 8)); away = S((f - LIT - 2) / 22)
        at = Vector((-1.55, -1.05, -.42)).lerp(Vector((-.96, -.80, -.36)), go).lerp(Vector((-2.4, -1.3, -.5)), away); mo.location = at + Vector((0, .05, -.03)); head.location = at; stick.location = at; stick.rotation_euler = (0, 0, .9); head.scale = (.8 + .35 * flare,) * 3; head.hide_render = flare < .05; stick.hide_render = flare < .05
        bgn.inputs[1].default_value = .35 * lights
    fl.scale = (.95 * max(hot, 1e-3) ** .5, max(hot, 1e-3) * (.85 + .35 * wave), .95 * max(hot, 1e-3) ** .5); fire.energy = 135 * hot * (.72 + .5 * wave); fl.hide_render = hot < .02
    for k in fl.children: k.hide_render = hot < .02
    more = 1 + (1.3 * S(f / N) + 1.3 * S((f - 380) / 22) if what == 'open' else 0)
    for o, e, q_ in zip(key_, watts, (1.6, more, more)): o.data.energy = e * lights * (q_ if e != 34 else 1 + .6 * (more - 1))
    sc.render.filepath = os.path.join(out_, f"{what}_{f:04d}.png"); bpy.ops.render.render(write_still=True)
