# Mid-fight: the street stops, and three booklets flutter down on a string.
from lib import *
from a_sill import *
start("#1a1640",.6)
q=random.Random(3)
for i in range(34):
    for j in range(24): block_((-7+i*.42+(j%2)*.2,-.05+q.uniform(-.012,.012),-3.0+j*.42),(.39,.1,.39),["#6e6472","#5c5464","#7c7076"][q.randrange(3)],bevel=.035,dirt=.6)
def side(s):
    for i,(c,h) in enumerate((("#c98a34",6),("#3f7f88",5),("#9a4a5a",6.5),("#6a5484",5.4))):
        z=-1.0+i*2.6; block_((s*3.6,h/2,z),(1.6,h,2.56),c,dirt=.6,scale=.3)
        for y in(1.1,3.4): block_((s*2.78,y,z),(.1,1.5 if y>2 else 2.2,.95),"#e2cf9c",dirt=.6); block_((s*2.74,y-.02,z),(.1,1.36 if y>2 else 2.1,.8),["#8a2622","#2f6f68","#2a2030","#c98a34"][i],dirt=.6)
side(1); side(-1); block_((0,2.5,9.0),(8,6,.3),"#3a3460",dirt=.6,scale=.3)
for x,z,k,a in((1.2,3.2,0,10),(-.9,2.6,1,-14),(.25,4.6,2,0)):
    p=pal(["bride","cheat","runaway"][k]); 
    put(art.read(f"body_{k}"),p,(x,0,z),turn(y=a)); put(art.read(f"head_{k}"),p,(x,1.50,z),turn(y=a))
    for s in(-1,1):
        m=art.read(f"arm_{k}"); m=m if s>0 else m.mirrored(); put(m,p,(x+s*.24,1.36,z),turn(x=50,y=a))
rp=[v(-1.7+i*.17,2.16-.10*math.sin(i/20*math.pi),.0) for i in range(21)]; put(tube(rp,.008,5,"rope"))
def booklet(x,img,yaw,z=0,s=1.0,tilt=0,gold=False):
    w,h=.27*s,.39*s; y0=2.16-.10*math.sin((x+1.7)/3.4*math.pi); R_=turn(y=yaw,z=tilt)
    for k in range(4):
        def f(u,t,k=k):
            b=.05*math.sin(t*2.6+.4)*(t)+.012*math.sin(u*5); p=R_@v((u-.5)*2*w*(1-.004*k),-t*2*h,b*.9+k*.007); return tuple(p+v(x,y0+.02,z))
        cloth(f,14,20,img if k==0 else "paper.png",uvf=lambda a,b:(1-a,1-b),dirt=.12)
    for s2 in(-1,1): put(block((0,0,0),(.022,.09,.03),"wood",None,.004),pal(wood="#b08a5a"),tuple(R_@v(s2*w*.55,-.005,-.005)+v(x,y0+.02,z)),R_)
booklet(.78,"c1.png",7,0,.92,1.5); booklet(0,"c2.png",0,-.30,1.0,-1); booklet(-.78,"c3.png",-7,0,.92,-2)
lamp((0,1.7,-2.6),"#ffc080",85,.25,"SPOT",(0,1.72,0),50); lamp((.1,1.2,-1.5),"#ff9a50",10,.2)
lamp((2,4,5),"#5a6af0",420,.8); lamp((-2,3,4.5),"#a03a80",200,.8); lamp((1.6,2.4,.9),"#6a90ff",18,.2); lamp((-1.6,2.4,.9),"#c05aa0",18,.2)
camera((0,1.62,-2.75),(0,1.66,0),36,dof=2.6,f=1.4); shoot("level",120,1.0)
