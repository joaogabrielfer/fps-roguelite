"""A weapon turns once while its parts change: the old part is knocked off, later it's a clean cut.
    blender -b --python tools/teaser/turnfilm.py -- shotgun|revolver PIECES OUTDIR FROM TO STEP PERCENT
Gives pictures on nothing and WEAPON_muzzle.json: where the end that hurts is in each picture."""
import os, sys, math, json
HERE = os.path.dirname(os.path.abspath(__file__)); src = open(os.path.join(HERE, "scene.py")).read()
arg = sys.argv[sys.argv.index("--") + 1:]; what, pieces_, out_, f0, f1, step, pct = arg[0], arg[1], arg[2], *map(int, arg[3:7])
nothing = "/tmp/no-shots.json"; open(nothing, "w").write("[]"); sys.argv = sys.argv[:sys.argv.index("--") + 1] + [nothing, pieces_, out_]
exec(compile(src[:src.index("\nfor s in shots:")], os.path.join(HERE, "scene.py"), "exec"))
B = 60 * 60 / 140
Lt, K, E, Bb, H, G, Sp = "long_tom kickback ejector_seat both_barrels brass_horn short_goodbye spur".split()
PLAN = dict(
    shotgun=dict(n=309, at=[0, 1, 2, 3, 4, 5, 6, 6.5, 7, 7.5, 8, 8.5], knock=range(1, 7), parts=[[], [Lt], [Lt, K], [Lt, K, E], [Bb, K, E], [Bb, H, E], [Lt, H, E], [Lt, H, G], [Lt, K, G], [Sp, K, G], [Sp, G], [Sp, H, G]], pitch=9,
        yaw=[(0, 158), (8.5, 268), (10, 270), (12, 270)], far=[(0, 2.55), (1, 2.75), (3, 2.85), (5, 2.7), (6, 2.75), (6.5, 2.4), (7.5, 2.1), (8.5, 1.85), (10, 1.62), (12, 1.42)], mid=[(0, -.22), (1, -.5), (3, -.55), (4, -.36), (5, -.4), (6, -.6), (6.5, -.38), (7.5, -.2), (12, -.2)], tilt=[(0, 9), (8.5, 7), (10, 2), (12, 1)], cocks=[10, 10.5], shots=[]),
    revolver=dict(n=206, at=[0, 1, 2, 2.5, 3, 3.5, 4, 4.5], knock=[], parts=[[], ["long_nose"], ["long_nose", "merry_go_round"], ["trick_shot", "merry_go_round"], ["trick_shot", "seventh_chamber"], ["needles_eye", "seventh_chamber"], ["needles_eye", "merry_go_round"], ["long_nose", "merry_go_round"]],
        yaw=[(0, -38), (4.5, 30), (5, 36), (8, 44)], far=[(0, 1.12), (1, 1.22), (2.5, 1.18), (4.5, 1.22), (8, 1.16)], mid=[(0, -.17), (1, -.24), (2.5, -.18), (4.5, -.25), (8, -.25)], tilt=[(0, 12), (8, 12)], cocks=[4.8], shots=[5, 5.5, 6, 6.5, 7, 7.5]))[what]
def smooth(rows):
    """A soft line through the points, without going past them."""
    x, y = map(np.array, zip(*rows)); y = y.astype(float); h = np.diff(x); d = np.diff(y) / h; m = np.zeros(len(x)); m[0], m[-1] = d[0], d[-1]
    for i in range(1, len(x) - 1): m[i] = 0 if d[i - 1] * d[i] <= 0 else 2 * d[i - 1] * d[i] / (d[i - 1] + d[i])
    def at(t):
        i = min(max(int(np.searchsorted(x, t)) - 1, 0), len(h) - 1); u = min(max((t - x[i]) / h[i], 0), 1)
        return (2 * u ** 3 - 3 * u * u + 1) * y[i] + (u ** 3 - 2 * u * u + u) * h[i] * m[i] + (3 * u * u - 2 * u ** 3) * y[i + 1] + (u ** 3 - u * u) * h[i] * m[i + 1]
    return at
yaw, far, mid, tilt = (smooth(PLAN[k]) for k in ("yaw", "far", "mid", "tilt")); at_ = PLAN["at"]; F = [round(b * B) for b in at_]; steps = [build(what, p) for p in PLAN["parts"]]
root = bpy.data.objects.new("root", None); sc.collection.objects.link(root); root.rotation_mode = "QUATERNION"
def show(o, a, b):
    for f, h in ((-1, True), (a, False), (b, True)): o.hide_render = h; o.keyframe_insert("hide_render", frame=f)
    if a <= 0: o.hide_render = False; o.keyframe_insert("hide_render", frame=-1)
def mat(rot, at, size): m = np.eye(4); m[:3, :3] = rot * size; m[:3, 3] = at; return Matrix(m.tolist())
def pose(f):
    """How the weapon stands in picture f: it turns, and every blow shakes it."""
    b = f / B; roll = pit = 0.0; push = Vector((0, 0, 0))
    for i, t in enumerate(F[1:], 1):
        u = f - t
        if 0 <= u < 26: k = math.exp(-u * .20); s = (-1, 1)[i % 2]; roll += s * 5.0 * k * math.cos(u * .75); pit += 3.0 * k * math.cos(u * .6); push += Vector((s * .035, -.025, .05)) * k * math.cos(u * .8)
        if i in PLAN["knock"] and -round(.2 * B) <= u < 12: k = math.exp(-(u + 5) * .25); roll -= (-1, 1)[i % 2] * 6 * k * math.sin((u + 5) * .8 + .8)
    for t in PLAN["cocks"]:
        u = f - round(t * B)
        if 0 <= u < 22: k = math.exp(-u * .24); push += Vector((0, -.03, .10)) * k * math.cos(u * .5); pit += 4 * k * math.cos(u * .6)
    for t in PLAN["shots"]:
        u = f - round(t * B)
        if 0 <= u < 13: k = math.exp(-u * .22); roll += -15 * k; push += Vector((.06, .03, 0)) * k
    m = Matrix.Translation(push) @ Matrix.Rotation(math.radians(pit), 4, "X") @ Matrix.Rotation(math.radians(roll), 4, "Z") @ Matrix.Rotation(math.radians(yaw(b)), 4, "Y") @ Matrix.Translation(-Vector((mid(b), .02 if what == "shotgun" else -.01, 0)))
    return m
for f in range(-2, PLAN["n"] + 3):
    m = pose(f); l, q, _ = m.decompose(); root.location = l; root.rotation_quaternion = q; root.keyframe_insert("location", frame=f); root.keyframe_insert("rotation_quaternion", frame=f)
name = lambda g: g[0]; small = max(3, round(.2 * B)); names = np.load(os.path.join(pieces_, f"laid_{what}.npz"))["names"].tolist()
def put(g, a, b):
    o = bpy.data.objects.new(g[0], mesh(g[0], g[1])); sc.collection.objects.link(o); o.parent = root; o.matrix_local = mat(*g[2:]); show(o, a, b); return o
def fly(g, t, side, rng):
    """Knocked off: it tumbles past the camera."""
    me = mesh(g[0], g[1]); q = np.empty(len(me.vertices) * 3, "f"); me.vertices.foreach_get("co", q); c = q.reshape(-1, 3); c = Vector(((c.min(0) + c.max(0)) / 2).tolist()); o = bpy.data.objects.new("fly", me); sc.collection.objects.link(o); o.rotation_mode = "QUATERNION"
    w0 = pose(t) @ mat(*g[2:]); go = Vector((side * rng.uniform(1.5, 2.1), rng.uniform(1.3, 1.9), rng.uniform(-3.0, -2.2))); ax = Vector((rng.uniform(-.5, .5), rng.uniform(-1, 1), side)).normalized(); show(o, t, t + 34)
    for u in range(0, 35):
        s = u / 60; m = Matrix.Translation(w0 @ c + go * s + Vector((0, -4.5 * s * s, 0))) @ Matrix.Rotation(s * 11, 4, ax) @ (w0.to_quaternion().to_matrix().to_4x4()) @ Matrix.Translation(-c * g[4]); l, q, _ = m.decompose(); o.location = l; o.rotation_quaternion = q; o.scale = (g[4],) * 3
        o.keyframe_insert("location", frame=t + u); o.keyframe_insert("rotation_quaternion", frame=t + u)
glow = [plain("s0", "#ffd98a", .5, 30), plain("s1", "#ff9a30", .5, 22)]
def sparks(at, t, n, rng):
    p0 = pose(t) @ Vector(at)
    for i in range(n):
        L, r = rng.uniform(.012, .05), rng.uniform(.0016, .0034); me = bpy.data.meshes.new("sp"); me.from_pydata([(0, 0, L), (r, 0, -L), (-r * .6, r, -L), (-r * .6, -r, -L)], [], [(0, 1, 2), (0, 2, 3), (0, 3, 1), (1, 3, 2)]); me.materials.append(glow[i % 2]); o = bpy.data.objects.new("sp", me); sc.collection.objects.link(o); o.rotation_mode = "QUATERNION"
        a_ = rng.uniform(0, math.tau); go = Vector((math.cos(a_), math.sin(a_) + .35, rng.uniform(-1.0, .3))) * rng.uniform(.8, 3.4); long = int(rng.integers(6, 17)); show(o, t, t + long)
        for u in range(0, long + 1):
            s = u / 60; d = (1 - math.exp(-s * 4)) / 4; o.location = p0 + go * d + Vector((0, -3.2 * s * s, 0)); o.rotation_quaternion = (go * math.exp(-s * 4) + Vector((0, -6.4 * s, 0))).to_track_quat("Z", "Y"); o.keyframe_insert("location", frame=t + u); o.keyframe_insert("rotation_quaternion", frame=t + u)
for i, now in enumerate(steps):
    a, b = F[i], F[i + 1] if i + 1 < len(steps) else PLAN["n"] + 9; knock = i + 1 in PLAN["knock"]; rng = np.random.default_rng(i + 3); side = (-1, 1)[i % 2]
    nxt = steps[i + 1] if i + 1 < len(steps) else now; stay = {name(g) for g in nxt}
    if knock:
        # From the knock to the blow of the new part the place is empty.
        k = b - small; gone = [n for n in nxt[0][1] if n not in now[0][1]]; put(now[0], a, k); put((now[0][0], sorted(set(now[0][1]) | set(nxt[0][1])), *now[0][2:]), k, b)
        if gone: fly((now[0][0], [n for n in names if n not in gone], *now[0][2:]), k, side, rng)
        for g in now[1:]: put(g, a, b if name(g) in stay else k); name(g) not in stay and fly(g, k, side, rng)
        if gone or any(name(g) not in stay for g in now[1:]): sparks([g for g in now if name(g) not in stay][0][3] if not gone else (-.05, .046, 0), k, 16, rng)
        for g in nxt[1:]:
            if name(g) in {name(q) for q in now}: continue
            o = put(g, b - 5, b); base = Vector(g[3])
            for u in range(-5, 1): e = (-u / 5) ** 1.5; o.location = base + Vector((-.9, .35 * side, 0)) * e; o.keyframe_insert("location", frame=b + u)
    else:
        for g in now: put(g, a, b)
    if i: new = [g for g in now if name(g) not in {name(q) for q in steps[i - 1]}] or [now[0]]; sparks(new[0][3], a, 26 if what == "shotgun" else 12, rng)
P_ = dict(key="#ffe2b8", rim="#ff5a30", back="#7f8cff", low="#ff9a40"); key, rim, low_, back = (hexa(P_[k]) for k in ("key", "rim", "low", "back"))
for at, size, watts, col, wide in [((0.9, 1.7, -1.6), 0.9, 75, key, 0.5), ((-2.0, 0.35, 0.9), 0.35, 95, rim, 2.2), ((2.0, 0.2, 1.1), 0.35, 60, back, 2.0), ((-0.3, -1.5, -0.9), 1.2, 16, low_, None), ((0.0, 2.1, 0.7), 2.2, 45, rim, 0.25)]: lamp(sc, at, (0, 0, 0), size, watts * 1.35, col, wide)
w.node_tree.nodes["Background"].inputs[0].default_value = (*hexa("#5a4a60"), 1); w.node_tree.nodes["Background"].inputs[1].default_value = .9
sc.render.resolution_x, sc.render.resolution_y = 1920, 1080; sc.render.resolution_percentage = pct; sc.cycles.samples = 24; sc.render.use_motion_blur = True; sc.render.motion_blur_shutter = .5; sc.render.motion_blur_position = "START"; sc.render.threads_mode = "FIXED"; sc.render.threads = 5
co.rotation_mode = "QUATERNION"; cam.lens = 42; muzzle = {}
for f in range(-2, PLAN["n"] + 3):
    t = math.radians(tilt(f / B)); at = Vector((0, math.sin(t), -math.cos(t))) * far(f / B) * (.90 if what == "shotgun" else .96); z = at.normalized(); x = Vector((0, 1, 0)).cross(z).normalized(); co.location = at; co.rotation_quaternion = Matrix((x, z.cross(x), z)).transposed().to_quaternion(); co.keyframe_insert("location", frame=f); co.keyframe_insert("rotation_quaternion", frame=f)
for act in bpy.data.actions:
    for c in (c for l in act.layers for s_ in l.strips for b_ in s_.channelbags for c in b_.fcurves):
        for p in c.keyframe_points: p.interpolation = "CONSTANT" if c.data_path == "hide_render" else "LINEAR"
from bpy_extras.object_utils import world_to_camera_view as see
ends = []
for st in steps:
    best = None
    for g in st:
        me = mesh(g[0], g[1]); q = np.empty(len(me.vertices) * 3, "f"); me.vertices.foreach_get("co", q); q = q.reshape(-1, 3) @ (g[2] * g[4]).T + g[3]; x_ = q[:, 0].min(); p = q[q[:, 0] < x_ + .02].mean(0)
        if best is None or p[0] < best[0]: best = p
    ends.append(Vector(best.tolist()))
for f in range(0, PLAN["n"]):
    sc.frame_set(f); i = max(k for k, t in enumerate(F) if t <= f); p = root.matrix_world @ ends[i]; q = see(sc, co, p); q2 = see(sc, co, root.matrix_world @ (ends[i] + Vector((-.3, 0, 0)))); muzzle[f] = [q.x, 1 - q.y, q2.x - q.x, q.y - q2.y, q.z]
json.dump(muzzle, open(os.path.join(out_, what + "_muzzle.json"), "w"))
for f in range(f0, min(f1, PLAN["n"]), step):
    sc.frame_set(f); sc.render.filepath = os.path.join(out_, f"{what}_{f:04d}.png"); bpy.ops.render.render(write_still=True)
