"""A picture that is a page: it's torn off and flies at you. Gives EXR maps (which spot of the picture is where, light, back side), so any picture can be put on it.
    blender -b --python tools/teaser/peel.py -- OUTDIR"""
import bpy, math, sys, os
from mathutils import Matrix, Vector
out = sys.argv[-1]; bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene; sc.render.engine = "CYCLES"
pref = bpy.context.preferences.addons["cycles"].preferences; pref.compute_device_type = "OPTIX"; pref.get_devices(); [setattr(d, "use", d.type == "OPTIX") for d in pref.devices]
sc.cycles.device = "GPU"; sc.cycles.use_denoising = False; sc.cycles.samples = 24; sc.cycles.max_bounces = 0; sc.render.film_transparent = True; sc.view_settings.view_transform = "Raw"; sc.render.image_settings.file_format = "OPEN_EXR"; sc.render.image_settings.color_mode = "RGBA"; sc.render.image_settings.color_depth = "32"
sc.render.resolution_x, sc.render.resolution_y = 1920, 1080; cam = bpy.data.cameras.new("c"); co = bpy.data.objects.new("c", cam); sc.collection.objects.link(co); sc.camera = co; cam.lens = 36; cam.sensor_width = 36; co.location = (0, 0, 2)
m = bpy.data.materials.new("m"); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); n, l = nt.nodes.new, nt.links.new
uv = n("ShaderNodeTexCoord"); s = n("ShaderNodeSeparateXYZ"); l(uv.outputs["UV"], s.inputs[0]); g = n("ShaderNodeNewGeometry"); dot = n("ShaderNodeVectorMath"); dot.operation = "DOT_PRODUCT"; dot.inputs[1].default_value = Vector((-.35, .55, .76)).normalized(); l(g.outputs["Normal"], dot.inputs[0]); a = n("ShaderNodeMath"); a.operation = "ABSOLUTE"; l(dot.outputs["Value"], a.inputs[0]); b = n("ShaderNodeMath"); b.operation = "MULTIPLY_ADD"; b.inputs[1].default_value = 4; l(g.outputs["Backfacing"], b.inputs[0]); l(a.outputs[0], b.inputs[2])
c = n("ShaderNodeCombineColor"); l(s.outputs[0], c.inputs[0]); l(s.outputs[1], c.inputs[1]); l(b.outputs[0], c.inputs[2]); e = n("ShaderNodeEmission"); l(c.outputs[0], e.inputs[0]); o_ = n("ShaderNodeOutputMaterial"); l(e.outputs[0], o_.inputs[0])
W, H, N, M = 2.0, 1.125, 48, 30; pos = [(-W / 2 + W * i / N, -H / 2 + H * j / M) for j in range(M + 1) for i in range(N + 1)]; face = [(j * (N + 1) + i, j * (N + 1) + i + 1, (j + 1) * (N + 1) + i + 1, (j + 1) * (N + 1) + i) for j in range(M) for i in range(N)]
S = lambda u: max(0, min(1, u)) ** 2 * (3 - 2 * max(0, min(1, u)))
for f in range(18):
    u = .13 + f * .028; bend = S(u * 1.35); go = max(0, u - .12) / .88
    # It comes loose at the lower right corner, rolls up, and leaves to the upper left.
    d = Vector((-.80, .60)); v = []
    for x, y in pos:
        q = (Vector((x, y)) - Vector((W / 2, -H / 2))).dot(d); reach = 2.1 * bend; k = max(0, reach - q); r = .42 + .25 * u; t = min(k / r, 3.6); rest = max(0, k - 3.6 * r); lift = r * (1 - math.cos(t)) + rest * math.sin(3.6) * -1 * .3; back = r * math.sin(t) + rest * math.cos(3.6); sh = q + k - back if k > 0 else q; p = Vector((x, y)) + d * (sh - q); v.append((p.x, p.y, max(0, lift) * .8))
    for o in [o for o in bpy.data.objects if o != co]: bpy.data.objects.remove(o)
    me = bpy.data.meshes.new("p"); me.from_pydata(v, [], face); u_ = me.uv_layers.new()
    for q in me.loops: i = q.vertex_index; u_.data[q.index].uv = ((i % (N + 1)) / N, (i // (N + 1)) / M)
    me.materials.append(m); me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.update(); o = bpy.data.objects.new("p", me); sc.collection.objects.link(o)
    o.matrix_world = Matrix.Translation((-1.75 * go ** 2.4, 1.15 * go ** 2.4, .55 * go ** 1.6)) @ Matrix.Rotation(.55 * go, 4, "Z") @ Matrix.Rotation(-.5 * go, 4, "X")
    sc.render.filepath = os.path.join(out, f"peel_{f:02d}.exr"); bpy.ops.render.render(write_still=True)
