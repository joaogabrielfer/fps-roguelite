# Three embroidery hoops around the mask you already have.
from a_sill import *
start("#2a2050",.7); house()
def bastidor(x,y,z,r,ground,emblem,yaw=0,lit=False):
    rot=turn(y=yaw,x=4); at=(x,y,z); T=math.tau
    put(tube([v(math.cos(a)*r,math.sin(a)*r,0) for a in np.linspace(0,T,40)],.020,7,"wood",caps=False),pal(wood="#9a6a3a"),at,rot)
    put(tube([v(math.cos(a)*r*.93,math.sin(a)*r*.93,-.012) for a in np.linspace(0,T,40)],.012,6,"wood",caps=False),pal(wood="#c8965a"),at,rot)
    put(tube([(0,r-.01,-.02),(0,r+.07,-.02)],.016,7,"brass"),pal(),at,rot)
    d=Mesh([v(0,0,.004)]+[v(math.cos(i/40*T)*r*.95,math.sin(i/40*T)*r*.95,.004) for i in range(40)],[(0,(i+1)%40+1,i+1) for i in range(40)]+[(0,i+1,(i+1)%40+1) for i in range(40)],"a")
    put(d,at=at,rot=rot,over=mat(ground,.95,0,.35,scale=3))
    # threads, lying side by side so they catch the light
    for pts,fat,c in emblem: put(tube([v(p[0]*r,p[1]*r,-.006-fat*.4) for p in pts],[fat*r]*len(pts),6,"a",flat=.8),at=at,rot=rot,over=mat(c,.55,0,.15,spec=.6,emit=.35 if lit else 0))
    for i in range(16):
        a=i/16*T; b=a+.16; put(tube([v(math.cos(a)*r*.82,math.sin(a)*r*.82,-.008),v(math.cos(b)*r*.82,math.sin(b)*r*.82,-.008)],.007,5,"a"),at=at,rot=rot,over=mat(emblem[0][2],.55,0,.1,emit=.35 if lit else 0))
    for s in(-1,1): put(tube([(x+s*.02,y+r+.05,z),(x,2.15,.34)],.007,5,"red"))
    bead((x,2.15,.33),.028,"#a8262a")
def fill(f,n,fat,c): return [([f(i/(n-1),0),f(i/(n-1),1)],fat,c) for i in range(n)]
# Shed Skin: a ring of skin with a gap. Slime: a drop. Long Belly: a wave of fish.
arc=lambda a,b,r:[(math.cos(t)*r,math.sin(t)*r) for t in np.linspace(a,b,16)]
skin=[(arc(.5,5.2,.62),.05,"#8ec0a8"),(arc(.7,5.0,.50),.05,"#e8d8a8"),(arc(.5,5.2,.38),.05,"#8ec0a8")]+[([(math.cos(t)*.34,math.sin(t)*.34),(math.cos(t+.2)*.66,math.sin(t+.2)*.66)],.022,"#d9a03a") for t in np.linspace(.6,5.0,14)]
def drop(s): 
    o=[]
    for i in range(13):
        y=-.55+i*.095; w=.40*math.sqrt(max(0,1-((y+.17)/.40)**2)) if y<.02 else .37*max(0,1-(y-.02)/.62)**1.25
        o.append(([(-w,y),(w,y+.03)],.052,"#e0b040" if i%4==0 else "#9ad86a"))
    return o+[([(-.17,-.32),(-.20,-.12),(-.12,.04)],.05,"#f4f0d0")]
wave=[]
for k,c in enumerate(("#d86a4a","#e8d8a8","#5aa0a8","#e8d8a8","#d86a4a")): wave.append(([(x,-.36+k*.17+.13*math.sin(x*6)) for x in np.linspace(-.62,.62,22)],.056,c))
bastidor(.10,1.64,.02,.235,"#4a2a62",drop(1),6,True)
bastidor(-.42,1.64,.18,.225,"#e2d2ac",skin,-4); bastidor(-.92,1.64,.06,.215,"#d8b8a0",wave,-12)
# your mask on a wooden head
put(lathe([(0,.17),(.03,.17),(.05,.05),(.16,.045),(.24,.10)],14,"wood"),at=(.76,1.05,-.06)); put(things.MASKS["eel"](),pal("eel"),(.76,1.55,-.08),turn(y=-20,x=2),.90)
put(tube(curve([(.12,1.45,-.02),(.22,1.36,-.26),(.36,1.34,-.38),(.50,1.46,-.36),(.55,1.60,-.24)],8),.0055,5,"a"),over=mat("#9ad86a",.5,0,0,emit=1.2))
put(lathe([(-.16,.0005),(-.1,.006),(.08,.009),(.14,.012),(.16,.001)],8,"steel"),at=(.44,1.41,-.37),rot=turn(z=-50))
candle((1.12,1.05,-.16),.20,.045,9,1); candle((-1.14,1.05,-.22),.13,.05,9,2)
hand_on(-.62,s=-1); put(things.stitch(),pal(),(-.08,1.17,-.16),turn(y=20),.20); light(focus=(0,1.62,0)); view("stitch",1.05)
