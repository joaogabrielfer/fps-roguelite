# Chita: the printed cotton with big flowers. Three colourings.
import math,random,sys
from PIL import Image,ImageDraw,ImageFilter
def flower(d,x,y,r,cols,rnd,n=1024):
    a0=rnd.random()*6.28
    def petals(k,rr,w,c):
        for i in range(k):
            a=a0+i/k*math.tau; cx,cy=x+math.cos(a)*rr*.55,y+math.sin(a)*rr*.55
            pts=[]
            for t in range(18):
                b=t/18*math.tau; px,py=math.cos(b)*rr*.52,math.sin(b)*rr*w
                pts.append((cx+px*math.cos(a)-py*math.sin(a),cy+px*math.sin(a)+py*math.cos(a)))
            for ox in(-n,0,n):
                for oy in(-n,0,n): d.polygon([(p+ox,q+oy) for p,q in pts],fill=c)
    petals(7,r*1.08,.36,cols[3]); petals(7,r,.30,cols[0]); petals(7,r*.62,.26,cols[1]); 
    for ox in(-n,0,n):
        for oy in(-n,0,n):
            q=r*.2; d.ellipse([x-q+ox,y-q+oy,x+q+ox,y+q+oy],fill=cols[2])
def leaf(d,x,y,a,l,c,n=1024):
    p=[(0,0),(l*.35,l*.2),(l*.75,l*.14),(l,0),(l*.75,-l*.14),(l*.35,-l*.2)]
    for ox in(-n,0,n):
        for oy in(-n,0,n): d.polygon([(x+u*math.cos(a)-w*math.sin(a)+ox,y+u*math.sin(a)+w*math.cos(a)+oy) for u,w in p],fill=c)
def make(name,ground,sets,leaves,seed):
    r=random.Random(seed); im=Image.new("RGB",(1024,1024),ground); d=ImageDraw.Draw(im)
    spots=[(170,190,165),(620,150,120),(880,420,170),(400,520,175),(110,680,125),(700,790,165),(330,900,120),(960,900,90),(640,470,70)]
    for x,y,s in spots:
        for i in range(5): 
            a=r.random()*6.28; leaf(d,x+math.cos(a)*s*.7,y+math.sin(a)*s*.7,a+r.uniform(-.4,.4),s*r.uniform(.8,1.15),leaves[i%len(leaves)])
    for i,(x,y,s) in enumerate(spots): flower(d,x,y,s,sets[i%len(sets)],r)
    for i in range(60):
        x,y,q=r.randrange(1024),r.randrange(1024),r.uniform(4,9); d.ellipse([x-q,y-q,x+q,y+q],fill=leaves[0])
    im.save(name)
make("chita_red.png","#8e1d22",[("#e8b23a","#c8401f","#3a1a1a","#4a0f14"),("#e9dcc0","#d96a5a","#e8b23a","#4a0f14"),("#2f7f78","#8ec0a8","#e8b23a","#123a38")],["#1f5a48","#3f8a5a"],3)
make("chita_blue.png","#1c4a58",[("#d8452c","#e8b23a","#3a1a1a","#0c2430"),("#e9dcc0","#e08a7a","#e8b23a","#0c2430"),("#e8b23a","#d8702c","#5a1a1a","#0c2430")],["#5a9a5a","#2f7a5a"],8)
make("chita_dark.png","#241630",[("#7a1d3a","#b03a4a","#d8a040","#0c0614"),("#4a3a78","#8a70b0","#d8a040","#0c0614")],["#1f3a38","#2f5048"],5)
