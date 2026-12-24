"""The two metals: hammered tin for a relic's card, and a black iron tag with gold for what is one of a kind.
The game presses the picture into the tin itself (press.fs). Writes data/art/real/plate_tin.png and plate_iron.png.

    python3 tools/models/plates.py
"""
import os
import numpy as np
from PIL import Image, ImageFilter
R = np.random.default_rng(5)
W, H = 1040, 620
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../data/art/real/plate_%s.png")
def soft(cell,seed):
    w,h=W,H
    r=np.random.default_rng(seed); g=r.random((int(h/cell)+3,int(w/cell)+3)); return np.asarray(Image.fromarray((g*255).astype(np.uint8)).resize((int(g.shape[1]*cell),int(g.shape[0]*cell)),3),float)[:h,:w]/255
def blur(a,r): 
    m=a.max() or 1; return np.asarray(Image.fromarray(np.clip(a/m*65535/256,0,255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r)),float)/255*m
def rbox(x,y,x0,y0,x1,y1,r):
    qx=np.abs(x-(x0+x1)/2)-(x1-x0)/2+r; qy=np.abs(y-(y0+y1)/2)-(y1-y0)/2+r
    return np.hypot(np.maximum(qx,0),np.maximum(qy,0))+np.minimum(np.maximum(qx,qy),0)-r
def make(kind, w, h):
    global W, H
    W, H = w, h
    y,x=np.mgrid[0:H,0:W].astype(float)
    wob=(soft(90,3)-.5)*9+(soft(28,4)-.5)*4
    if kind=='tin': d=rbox(x,y,14,14,W-14,H-14,26)+wob
    else:           # cut corners, straight and heavy
        d=np.maximum(rbox(x,y,14,14,W-14,H-14,2),(np.abs(x-W/2)+np.abs(y-H/2)-(W/2+H/2-14-62))/1.414)+wob*.3
    h=np.zeros((H,W)); hue=np.zeros((H,W))
    if kind=='tin':
        # hammered: many round dents
        for _ in range(900):
            cx,cy,r=R.uniform(0,W),R.uniform(0,H),R.uniform(16,34); x0,x1,y0,y1=[int(max(0,q)) for q in (cx-r,cx+r,cy-r,cy+r)]
            q=1-((x[y0:y1,x0:x1]-cx)**2+(y[y0:y1,x0:x1]-cy)**2)/r**2; h[y0:y1,x0:x1]=np.minimum(h[y0:y1,x0:x1],-np.maximum(q,0)*R.uniform(.8,2.0))
        h=h*.9
        # beads along the edge, from behind
        for off,r,s in ((34,8,5.5),):
            P=[]; 
            for t in np.arange(off+8,W-off-8,24): P+=[(t,off),(t,H-off)]
            for t in np.arange(off+24,H-off-12,24): P+=[(off,t),(W-off,t)]
            for cx,cy in P:
                x0,x1,y0,y1=int(cx-r),int(cx+r),int(cy-r),int(cy+r); q=1-((x[y0:y1,x0:x1]-cx)**2+(y[y0:y1,x0:x1]-cy)**2)/r**2; h[y0:y1,x0:x1]=np.maximum(h[y0:y1,x0:x1],np.maximum(q,0)**.6*s)
        ln=np.abs(d+52); h+=np.clip(1-ln/3.5,0,1)*3
    else:
        h+=(soft(7,8)-.5)*1.6+(soft(30,9)-.5)*3
        for k in (34,46): h-=np.clip(1-np.abs(d+k)/3.0,0,1)*4
    h+=np.clip(-d/10,0,1)*9
    gy,gx=np.gradient(blur(h-h.min(),.8)); n=np.stack([-gx,-gy,np.full_like(gx,.75)],-1); n/=np.linalg.norm(n,axis=-1,keepdims=True)
    L=np.array([-.5,-.65,.57]); k=np.clip(n@L,0,1); f=np.clip(n@np.array([.7,.4,.3]),0,1)
    sweep=.5+.5*np.sin((x*.9+y*.5)/210+n[...,0]*3.2+n[...,1]*2+.6)
    if kind=='tin': base=np.array([.74,.72,.66]); hi=np.array([.97,.94,.84]); r=base*(.22+.86*k[...,None])+hi*(np.clip(k-.72,0,1)**1.2*1.5)[...,None]+np.array([.18,.12,.24])*f[...,None]*.5; r*=(.80+.34*sweep)[...,None]
    else: base=np.array([.25,.21,.25]); hi=np.array([.80,.74,.78]); r=base*(.35+.9*k[...,None])+hi*(np.clip(k-.80,0,1)**1.3*1.3)[...,None]+np.array([.25,.12,.28])*f[...,None]*.22; r*=(.75+.45*sweep)[...,None]
    g1=soft(60,21)*.6+soft(17,22)*.4
    if kind=='tin':
        low=np.clip((blur(h-h.min(),5)-(h-h.min()))/4,0,1); dirt=np.clip(low*1.2+np.clip(1+d/46,0,1)*.45,0,1)*(.35+.65*g1); r=r*(1-dirt[...,None]*.85)+np.array([.13,.09,.10])*dirt[...,None]*.85
        ver=np.clip((g1-.60)*6,0,1)*np.clip(1+d/150,0,1); r=r*(1-ver[...,None]*.6)+np.array([.21,.42,.36])*ver[...,None]*.6*(.5+.6*k[...,None])
    else:
        gold=np.array([.90,.62,.22]); gm=np.clip(1.3-np.abs(d+40)/5.4,0,1); wear=np.clip((soft(11,31)*.6+soft(40,32)*.4-.30)*7,0,1)
        lum=(.38+.75*k+.35*sweep)[...,None]
        r=r*(1-(gm*wear)[...,None])+gold*lum*(gm*wear)[...,None]
        rust=np.clip((g1-.66)*7,0,1); r=r*(1-rust[...,None]*.5)+np.array([.36,.17,.10])*rust[...,None]*.5*(.4+k[...,None])
    # Where the ribbon goes through, at the bottom right.
    hx,hy=(W-120,H-62) if kind=='tin' else (-99,-99); q=np.hypot(x-hx,y-hy); rim=(q<27)&(q>15); 
    ang=np.clip(((x-hx)*-.5+(y-hy)*-.65)/np.maximum(q,1),-1,1); c=np.array([.80,.76,.66]) if kind=='tin' else np.array([.88,.62,.24]); r[rim]=(c*(.55+.5*ang[...,None]))[rim]
    r+= (R.random((H,W,1))-.5)*.035
    al=np.clip(.5-d,0,1); al[q<=15]=0
    o=(np.concatenate([np.clip(r,0,1),al[...,None]],-1)*255).astype(np.uint8)
    Image.fromarray(o).resize((W*7//8,H*7//8),1).quantize(256, method=2, dither=1).save(OUT%kind,optimize=True)


make("tin", 1040, 620)
make("iron", 1040, 230)
