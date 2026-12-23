import sys,os,math,random
R=os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)),"../.."))+"/"
sys.path.insert(0,R+"tools/models"); sys.path.insert(0,os.path.dirname(__file__))
import bpy, numpy as np
from mathutils import Vector
import build,things,art
from shapes import *
H=os.path.dirname(os.path.abspath(__file__))
MASK={"buzzard":["#c9b08a","#8a2a2a","#2a2026","#8f3a34","#6a1f22","#3a3140","#2c2530","#5a4a55","#c98d2c"],"eel":["#4f7f6a","#c98d2c","#24453c","#4f7f6a","#7a1d27","#3c6a5c","#3f7463","#24453c","#d9b44a"],"fallen":["#d8ccb0","#b0563c","#8a7a62","#d8ccb0","#8a2f30","#5a6f8a","#5a6f8a","#5a6f8a","#dba63a"],"toothless":["#d99a6a","#b8483a","#8a5a3a","#c96a4a","#a2332e","#6a3a2a","#6a3a2a","#6a3a2a","#c98d2c"],"cheat":["#ead9b0","#c23a2c","#2b2050","#ead9b0","#a32a2d","#96262b","#2b2050","#2f6f68","#d9a03a"],"bride":["#efe8dc","#d98a8a","#a89a90","#efe8dc","#a32a35","#cfc4b8","#cfc4b8","#cfc4b8","#d9c08a"],"butcher":["#cf8a80","#a83a34","#8a4a44","#cf8a80","#7a1d22","#a32a2d","#a32a2d","#a32a2d","#c98d2c"],"beggar":["#a5854f","#8a5a3a","#6a5030","#a5854f","#4a2b1d","#7a4a3a","#5a5a4a","#6a4a35","#8f7a3f"],"runaway":["#b07a45","#c23a2c","#5a3018","#b07a45","#7a1d27","#2f7f78","#c23a2c","#4e2560","#e0b040"]}
BASE={"ink":"#0d090c","teeth":"#e6d9b4","wood":"#6d4327","steel":"#8a8a90","steel2":"#4a4a54","brass":"#c98d2c","leather":"#4a2b1d","leather2":"#6e4028","glove":"#d8c8a8","lace":"#e8dcc0","sleeve":"#7c2230","sleeve2":"#4e1520","wax":"#e8dcb8","wax2":"#f4ecd0","white":"#e9dfc8","bone":"#d8c9a0","red":"#a8262a","rope":"#a08050","skin":"#c08a62","trim":"#d9a03a","cloth0":"#96262b","cloth1":"#3f8f5a","cloth2":"#2f6f68","eye":"#f0e6c8","brow":"#2a2026","":"#999999"}
def lin(h):
    c=[int(h[i:i+2],16)/255 for i in (1,3,5)]
    return tuple(((x+.055)/1.055)**2.4 if x>.04 else x/12.92 for x in c)+(1,)
def pal(name=None,**k):
    p=dict(BASE)
    if name:
        q=MASK[name]; p.update(dict(zip(["skin","cheek","brow","nose","lip","cloth0","cloth1","cloth2","trim"],q)))
    p.update(k); return p
MATS={}
def mat(col,rough=.85,metal=0,dirt=.5,emit=0,img=None,scale=1,spec=.25):
    key=(col,rough,metal,dirt,emit,img,scale)
    if key in MATS: return MATS[key]
    m=bpy.data.materials.new("m"); m.use_nodes=True; n=m.node_tree.nodes; l=m.node_tree.links
    b=n["Principled BSDF"]; b.inputs["Roughness"].default_value=rough; b.inputs["Metallic"].default_value=metal
    if "Specular IOR Level" in b.inputs: b.inputs["Specular IOR Level"].default_value=spec
    if emit:
        b.inputs["Emission Color"].default_value=lin(col); b.inputs["Emission Strength"].default_value=emit
    g=n.new("ShaderNodeNewGeometry") ; tc=n.new("ShaderNodeTexCoord")
    if img:
        t=n.new("ShaderNodeTexImage"); t.image=bpy.data.images.load(os.path.join(H,img) if not img.startswith("/") else img,check_existing=True); t.interpolation="Closest" if False else "Linear"
        c=t.outputs["Color"]
    else:
        t=n.new("ShaderNodeRGB"); t.outputs[0].default_value=lin(col); c=t.outputs[0]
    if dirt:
        a=n.new("ShaderNodeTexNoise"); a.inputs["Scale"].default_value=7*scale; a.inputs["Detail"].default_value=8; a.inputs["Roughness"].default_value=.72
        l.new(g.outputs["Position"],a.inputs["Vector"])
        r=n.new("ShaderNodeValToRGB"); r.color_ramp.elements[0].position=.36; r.color_ramp.elements[1].position=.62
        v0=1-dirt; r.color_ramp.elements[0].color=(v0*.9,v0*.8,v0*.75,1); r.color_ramp.elements[1].color=(1.05,1.02,1,1)
        l.new(a.outputs["Fac"],r.inputs[0])
        mx=n.new("ShaderNodeMixRGB"); mx.blend_type="MULTIPLY"; mx.inputs[0].default_value=1
        l.new(c,mx.inputs[1]); l.new(r.outputs[0],mx.inputs[2]); c=mx.outputs[0]
        # soot in the corners
        ao=n.new("ShaderNodeAmbientOcclusion"); ao.inputs["Distance"].default_value=.16; ao.samples=6
        pw=n.new("ShaderNodeMath"); pw.operation="POWER"; pw.inputs[1].default_value=1.6; l.new(ao.outputs["AO"],pw.inputs[0])
        m2=n.new("ShaderNodeMixRGB"); m2.blend_type="MULTIPLY"; m2.inputs[0].default_value=.9; l.new(c,m2.inputs[1]); l.new(pw.outputs[0],m2.inputs[2]); c=m2.outputs[0]
    l.new(c,b.inputs["Base Color"])
    MATS[key]=m; return m
def B(p): return (p[0],-p[2],p[1])
METAL={"steel":(.38,.8),"steel2":(.45,.7),"brass":(.35,.8)}
def put(m,p=None,at=(0,0,0),rot=None,size=1.0,uv=None,over=None):
    """A Mesh into the scene. `over`: one material for all of it."""
    p=p or pal(); m=m.moved(at,rot,size)
    me=bpy.data.meshes.new("x"); me.from_pydata([B(q) for q in m.pos],[],[tuple(int(i) for i in t) for t in m.tri])
    o=bpy.data.objects.new("x",me); bpy.context.collection.objects.link(o)
    names=sorted(set(m.mat)); 
    for k in names:
        if over: me.materials.append(over)
        else:
            r,mt=METAL.get(k,(.85,0)); me.materials.append(mat(p.get(k,"#999999"),r,mt,.45 if not mt else .35,spec=.35))
    ix={k:i for i,k in enumerate(names)}
    for f,k in zip(me.polygons,m.mat): f.material_index=ix[k]
    if uv is not None:
        u=me.uv_layers.new()
        for li,lo in enumerate(me.loops): u.data[li].uv=uv(m.pos[lo.vertex_index])
    return o
def block_(c,s,col,rot=None,bevel=.012,**k): return put(block(c,s,"a",rot,bevel),over=mat(col,**k))
def quad(p,m,uvs=((0,0),(1,0),(1,1),(0,1))):
    me=bpy.data.meshes.new("q"); me.from_pydata([B(q) for q in p],[],[(0,1,2,3)]); u=me.uv_layers.new()
    for i in range(4): u.data[i].uv=uvs[i]
    o=bpy.data.objects.new("q",me); bpy.context.collection.objects.link(o); me.materials.append(m); return o
def cloth(f,nu,nv,img,k=1.0,uvf=None,dirt=.35):
    """A patterned sheet from f(u,v)."""
    pts=[f(i/nu,j/nv) for j in range(nv+1) for i in range(nu+1)]
    me=bpy.data.meshes.new("c"); W=nu+1
    fs=[(j*W+i,j*W+i+1,(j+1)*W+i+1,(j+1)*W+i) for j in range(nv) for i in range(nu)]
    me.from_pydata([B(q) for q in pts],[],fs); u=me.uv_layers.new()
    uvf=uvf or (lambda a,b:(a*k,b*k))
    for li,lo in enumerate(me.loops):
        i,j=lo.vertex_index%W,lo.vertex_index//W; u.data[li].uv=uvf(i/nu,j/nv)
    me.materials.append(mat("#ffffff",.95,0,dirt,img=img)); o=bpy.data.objects.new("c",me); bpy.context.collection.objects.link(o); return o
def lamp(at,col,power,size=.08,kind="POINT",to=None,spot=60):
    l=bpy.data.lights.new("l",kind); l.color=lin(col)[:3]; l.energy=power
    if kind=="AREA": l.size=size
    else: l.shadow_soft_size=size
    if kind=="SPOT": l.spot_size=math.radians(spot); l.spot_blend=.6
    o=bpy.data.objects.new("l",l); o.location=B(at); bpy.context.collection.objects.link(o)
    if to is not None: o.rotation_euler=(Vector(B(to))-Vector(B(at))).to_track_quat("-Z","Y").to_euler()
    return o
def candle(at,h=.22,r=.045,power=9,seed=0,flame=1.0):
    q=random.Random(seed); x,y,z=at
    m=lathe([(0,r*1.5),(.012,r*1.35),(.03,r*1.05),(h*.5,r),(h*.93,r*.97),(h,r*.8),(h-.012,0.001)],14,"wax",smooth=60)
    for i in range(6):
        a=q.random()*6.28; l=q.uniform(.25,.75)*h
        m=m+tube([(math.cos(a)*r,h*.97,math.sin(a)*r),(math.cos(a)*r*1.03,h-l,math.sin(a)*r*1.03)],[r*.16,r*.26],6,"wax2")
    put(m,at=at); put(tube([(0,h-.01,0),(.003,h+.025,0)],.004,5,"ink"),at=at)
    f=lathe([(0,.002),(.012,.013),(.03,.017),(.055,.010),(.092,.001)],10,"flame",smooth=70)
    put(f,at=(x,y+h+.012,z),size=1.25*flame,over=mat("#ffb648",dirt=0,emit=14))
    lamp((x,y+h+.07,z-.03),"#ff9a42",power,.03)
def camera(at,to,lens=35,dof=None,f=2.8):
    c=bpy.data.cameras.new("c"); c.lens=lens; o=bpy.data.objects.new("c",c); o.location=B(at)
    o.rotation_euler=(Vector(B(to))-Vector(B(at))).to_track_quat("-Z","Y").to_euler()
    bpy.context.collection.objects.link(o); s=bpy.context.scene; s.camera=o
    if dof: c.dof.use_dof=True; c.dof.focus_distance=dof; c.dof.aperture_fstop=f
def start(sky="#0c0a18",strength=.35):
    for o in list(bpy.data.objects): bpy.data.objects.remove(o)
    MATS.clear(); w=bpy.data.worlds.new("w"); bpy.context.scene.world=w; w.use_nodes=True
    b=w.node_tree.nodes["Background"]; b.inputs[0].default_value=lin(sky); b.inputs[1].default_value=strength
def shoot(name,samples=90,exposure=0.0,size=(1280,720)):
    s=bpy.context.scene; s.render.engine="CYCLES"; s.cycles.samples=samples; s.cycles.use_denoising=True
    pr=bpy.context.preferences.addons["cycles"].preferences
    for t in ("OPTIX","CUDA"):
        try:
            pr.compute_device_type=t; pr.get_devices(); 
            for d in pr.devices: d.use=d.type==t
            if any(d.use for d in pr.devices): s.cycles.device="GPU"; break
        except Exception: pass
    s.cycles.max_bounces=5; s.render.resolution_x,s.render.resolution_y=size; s.view_settings.view_transform="AgX"
    s.view_settings.look="AgX - High Contrast"; s.view_settings.exposure=exposure; s.render.filepath=os.path.join(H,"out",name+"_raw.png"); bpy.ops.render.render(write_still=True)
def plank_floor(x0,x1,z0,z1,y,col="#5a3620",n=9,seed=1,across=True):
    q=random.Random(seed); d=(z1-z0)/n
    for i in range(n):
        k=q.uniform(.8,1.15); c="#%02x%02x%02x"%tuple(min(255,int(int(col[j:j+2],16)*k)) for j in (1,3,5))
        block_(((x0+x1)/2,y-.03+q.uniform(0,.004),z0+d*(i+.5)),(x1-x0,.06,d*.975),c,scale=.7,dirt=.6)
def bead(at,r,m,**k):
    return put(lathe([(-r,0.001),(-r*.7,r*.7),(0,r),(r*.7,r*.7),(r,0.001)],9,"a",smooth=70),at=at,over=mat(m,**k) if isinstance(m,str) else m)
