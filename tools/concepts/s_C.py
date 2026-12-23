# No window at all: they hang in the street, and you take one.
from lib import *
from a_sill import hang
start("#2a2458",.8)
q=random.Random(3)
for i in range(34):
    for j in range(24):
        block_((-7+i*.42+(j%2)*.2,-.05+q.uniform(-.012,.012),-3.0+j*.42),(.39,.1,.39),["#6e6472","#5c5464","#7c7076"][q.randrange(3)],bevel=.035,dirt=.6)
def side(s):
    for i,(c,h) in enumerate((("#c98a34",6),("#3f7f88",5),("#9a4a5a",6.5),("#6a5484",5.4))):
        z=-1.0+i*2.6; block_((s*3.6,h/2,z),(1.6,h,2.56),c,dirt=.6,scale=.3)
        for y in (1.1,3.4):
            block_((s*2.78,y,z),(.1,1.5 if y>2 else 2.2,.95),"#e2cf9c",dirt=.6); block_((s*2.74,y-.02,z),(.1,1.36 if y>2 else 2.1,.8),["#8a2622","#2f6f68","#2a2030","#c98a34"][i],dirt=.6)
        block_((s*2.7,2.35,z),(.25,.12,2.5),"#e2cf9c",dirt=.6)
side(1); side(-1)
block_((0,2.5,9.0),(8,6,.3),"#3a3460",dirt=.6,scale=.3)
rp=[v(-2.8+i*.28,2.75-.35*math.sin(i/20*math.pi),.35) for i in range(21)]; put(tube(rp,.018,6,"rope"))
for n,x,a,y in(("bride",1.05,12,1.62),("eel",0,-26,1.56),("butcher",-1.05,-12,1.62)):
    put(things.MASKS[n](),pal(n),(x,y,.3),turn(x=4,y=a),.95 if n!="bride" else .85)
    top=2.75-.35*math.sin((x+2.8)/5.6*math.pi)
    for s in(-1,1): put(tube(curve([(x+s*.2,y+.16,.33),(x+s*.09,y+.45,.34),(x,top,.35)],6),.009,5,"red"))
    bead((x,top,.35),.04,"#a8262a")
    lamp((x,y+.55,-.35),"#ffb060",9,.1); put(tube([(x-.3,.02,.3),(x+.3,.02,.3)],.001,4,"ink"))
    candle((x+.12,0,.3),.12,.05,7,int(x*3)+4)
for z in(2.2,4.4):
    p=[v(-2.8+i*.28,4.0-.7*math.sin(i/20*math.pi),z) for i in range(21)]; put(tube(p,.012,4,"ink"))
    for i in range(1,20,2):
        bead(tuple(p[i]-v(0,.07,0)),.05,["#ffcf6a","#ff7a4a","#8ae0c0"][i%3],dirt=0,emit=5)
        put(hull([p[i+1],p[i+1]+v(.2,0,0),p[i+1]+v(.1,-.3,.01),p[i+1]+v(.1,-.24,-.01)],"a"),over=mat(["#a8262a","#d9a03a","#2f7f78","#e2cf9c"][i%4]))
lamp((.6,2.4,-2.4),"#ffb878",70,.25,"SPOT",(0,1.6,.3),60); lamp((2,4,5),"#6a7af0",500,.8); lamp((-2,3,4),"#c04a70",160,.8)
camera((0,1.62,-2.9),(0,1.55,.4),30); shoot("C",100,.8)
