# The end of a room: three real doors. The top half opens, and what they have hangs in it.
from a_sill import *
start("#2a2458",.9)
def front(cx,W,wall,door,curtain,seed,open_=True,cursed=False,H=5.2):
    """A narrow house with one door, 1.15 wide. Front at z=0."""
    t=.3; w=1.16; h=2.25; q=random.Random(seed)
    side=(W-w)/2
    for s in(-1,1): block_((cx+s*(w/2+side/2),H/2,t/2),(side,H,t),wall,dirt=.6,scale=.3)
    block_((cx,h+(H-h)/2,t/2),(w,H-h,t),wall,dirt=.6,scale=.3)
    fr="#e2cf9c" if not cursed else "#5a4a62"
    for s in(-1,1): block_((cx+s*(w/2+.08),h/2,-.03),(.17,h,.12),fr,dirt=.6,bevel=.02)
    block_((cx,h+.09,-.05),(w+.42,.19,.17),fr,dirt=.6,bevel=.02); block_((cx,h+.24,-.07),(w+.56,.07,.24),fr,dirt=.6,bevel=.02)
    block_((cx,.45,-.02),(W,.9,.06),"#%02x%02x%02x"%tuple(int(int(wall[i:i+2],16)*.6) for i in(1,3,5)),dirt=.6,scale=.4)
    block_((cx,.06,-.25),(w+.5,.12,.6),"#8a7a78",dirt=.6)
    # window above with a little balcony
    y=3.55
    block_((cx,y,-.02),(1.0,1.25,.08),fr,dirt=.6); 
    for s in(-1,1): block_((cx+s*.22,y,-.075),(.41,1.08,.05),door,dirt=.65)
    for i in range(5):
        for s in(-1,1): block_((cx+s*.22,y-.42+i*.21,-.105),(.34,.03,.02),"#1a1014",dirt=0)
    block_((cx,2.86,-.22),(1.35,.07,.42),fr,dirt=.6)
    for i in range(9): put(tube([(cx-.6+i*.15,2.9,-.38),(cx-.6+i*.15,3.24,-.38)],.012,5,"steel2"))
    put(tube([(cx-.64,3.25,-.38),(cx+.64,3.25,-.38)],.018,6,"steel2"))
    # the lower half of the door is shut
    block_((cx,.60,.10),(w,1.02,.07),door,dirt=.6)
    for s in(-1,1): block_((cx+s*.27,.60,.055),(.40,.72,.03),"#%02x%02x%02x"%tuple(int(int(door[i:i+2],16)*.72) for i in(1,3,5)),dirt=.6)
    block_((cx,1.14,.04),(w+.02,.06,.24),"#7c4a28",dirt=.6)
    # the upper half is open
    o=1 if cx>=0 else -1; sh=cx+o*(w/2+.17+.44); block_((sh,1.70,-.13),(.86,1.04,.05),door,turn(y=o*9),.012,dirt=.6)
    for k in(-.36,.36): block_((sh,1.70+k,-.17),(.74,.10,.03),"#%02x%02x%02x"%tuple(int(int(door[i:i+2],16)*.7) for i in(1,3,5)),turn(y=o*9),.01,dirt=.6)
    block_((cx,1.5,1.7),(2.4,3.2,.1),"#1a0c0a" if not cursed else "#0a0610",dirt=.3)
    for s in(-1,1): block_((cx+s*1.1,1.5,1.0),(.1,3.2,1.5),"#1e0f0b" if not cursed else "#0a0610",dirt=.3)
    def g(u,k): return (cx+(u-.5)*w,h-k*(.24+.05*abs(math.sin(u*math.pi*5))),.16+.02*math.sin(u*30))
    cloth(g,60,5,curtain,uvf=lambda a,b:(a*1.3+seed*.1,b*.27))
    return cx
# mask
c=front(2.75,2.7,"#c98a34","#2f6f68","chita_red.png",1)
hang("eel",c-.02,1.66,-.14,.84,-26,2.08); candle((c-.42,1.17,.05),.14,.04,5,1); candle((c+.46,1.17,.06),.09,.04,4,2)
lamp((c,1.75,.45),"#ff7a30",75,.15); lamp((c+.1,1.75,-1.2),"#ffb070",34,.12)
# a part for the weapon, on a bit of leather
c=front(0,2.7,"#3f7f88","#9a3228","chita_blue.png",2)
put(things.kickback(),pal(trim="#ff9a30"),(c,1.62,-.10),turn(y=10),.72)
for s in(-1,1): put(tube([(c+s*.22,1.66,.04),(c+s*.18,2.10,.10)],.010,5,"leather2"))
lamp((c,1.75,.45),"#ff7a30",75,.15); lamp((c+.1,1.75,-1.2),"#ffb070",34,.12); candle((c-.44,1.17,.06),.11,.04,5,3)
# the cursed one: the cloth of a mourner, a card face down in a hand
c=front(-2.75,2.7,"#6a5484","#2a2030","chita_dark.png",5,cursed=True)
hand_on(c+.17,z=-.22,y=1.17,s=1,sleeve="ink",mt="glove",size=1.6); hand_on(c-.17,z=-.22,y=1.17,s=-1,sleeve="ink",mt="glove",size=1.6)
for i,s in enumerate((-1,0,1)):
    o=turn(z=s*13)@v(0,.30,0)+v(c,1.36,-.16+i*.018); m=mat("#ffffff",.9,0,.2,img="back.png")
    p=[turn(z=s*13)@v(x,y,0)+o for x,y in((-.20,-.29),(.20,-.29),(.20,.29),(-.20,.29))]; quad(p,m); quad([q_+v(0,0,.004) for q_ in p],mat("#7a1d2a"))
lamp((c,1.75,.45),"#8a2ad0",150,.15); lamp((c+.1,1.8,-1.2),"#c88aff",36,.12); candle((c+.47,1.17,.06),.10,.04,2.5,4)
# street
bpy.context.view_layer.update()
q=random.Random(3)
for i in range(30):
    for j in range(16):
        k=q.uniform(.75,1.15); block_((-6+i*.42+(j%2)*.2,-.05+q.uniform(-.012,.012),-6.2+j*.40),(.39,.1,.37),["#6e6472","#5c5464","#7c7076"][q.randrange(3)],bevel=.035,dirt=.6)
for s in(-1,1): block_((s*5.6,2.6,.1),(3.0,5.6,.5),"#4a4468",dirt=.6,scale=.3)
# lights over the street
for z in(-1.2,-2.6):
    p=[v(-5+i*.5,4.3-.9*math.sin((i/20)*math.pi)+ .05*z,z) for i in range(21)]; put(tube(p,.012,4,"ink"))
    for i in range(1,20,2):
        bead(tuple(p[i]-v(0,.07,0)),.045,["#ffcf6a","#ff7a4a","#8ae0c0"][i%3],dirt=0,emit=5)
        put(hull([p[i+1],p[i+1]+v(.18,0,0),p[i+1]+v(.09,-.26,.01),p[i+1]+v(.09,-.2,-.01)],"a"),over=mat(["#a8262a","#d9a03a","#2f7f78","#e2cf9c"][i%4]))
lamp((3,5.5,-6),"#6a7af0",700,.8); lamp((-4,4,-5),"#8a5ad0",300,.8); lamp((0,3.4,-2.2),"#ffb060",30,.8)
for x,k in((2.75,"#ff8a3a"),(0,"#ff8a3a"),(-2.75,"#9a4af0")): lamp((x,1.9,-.25),k,55,.1,"SPOT",(x,0,-1.9),95)
lamp((0,3.2,-4.2),"#ffb880",150,1.0)
camera((.0,1.62,-6.3),(0,1.80,0),27.5); shoot("doors",110,1.5)
