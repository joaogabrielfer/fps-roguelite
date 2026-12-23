from lib import *
def house(wall="#2f8a80",curtain="chita_red.png",W=2.5,H0=1.05,H1=2.35,dark="#0a0609"):
    """A wide window with a counter. The opening is between H0 and H1. Camera at -z."""
    t=.22
    for s in (-1,1): block_((s*(W/2+1.6),1.6,t/2),(3.2,4,t),wall,dirt=.55,scale=.35)
    block_((0,H0/2-.05,t/2),(W,H0-.1,t),wall,dirt=.55,scale=.35); block_((0,H1+.9,t/2),(W,1.8,t),wall,dirt=.55,scale=.35)
    fr="#e2cf9c"
    for s in (-1,1): block_((s*(W/2+.06),(H0+H1)/2+.02,-.03),(.15,H1-H0+.3,.12),fr,dirt=.6,scale=.8,bevel=.02)
    block_((0,H1+.1,-.04),(W+.42,.17,.16),fr,dirt=.6,scale=.8,bevel=.02)
    # the counter
    for i in range(3): block_((0,H0-.035,-.30+i*.215),(W+.36,.07,.205),["#6d4022","#7c4a28","#63391f"][i],dirt=.6,scale=.8,bevel=.012)
    for s in (-1,0,1): put(hull([v(s*1.05+d,H0-.07,z) for d in(-.04,.04) for z in(-.36,0)]+[v(s*1.05+d,H0-.38,-.0) for d in(-.04,.04)],"wood"))
    # shutters, folded open
    for s in (-1,1):
        for i in range(2):
            a=turn(y=s*(18 if i==0 else -8)); block_((s*(W/2+.42+i*.0),(H0+H1)/2,-.10-i*.05),(.60,H1-H0,.045),"#a8322c",a,.012,dirt=.6)
        for k in (-.42,0,.42): block_((s*(W/2+.42),(H0+H1)/2+k,-.185),(.52,.09,.03),"#8a2622",turn(y=-s*8),.01,dirt=.6)
    # the room behind
    block_((0,1.7,1.9),(W+2,3,.1),dark,dirt=.3); 
    # curtain to both sides
    for s in (-1,1):
        def f(u,w,s=s):
            y=H1+.02-(H1-H0-.02)*w; pinch=1-.62*math.exp(-((w-.62)/.20)**2)
            x=W/2+.02-u*.52*pinch*(1-.12*w); return (s*x,y,.16+.05*math.sin(u*26)*(.5+.5*pinch)+.02*math.sin(w*9))
        cloth(f,60,30,curtain,uvf=lambda a,b,s=s:(a*.9+.1*s,b*1.0))
        put(tube([v(s*(W/2+.03),H0+.52,.12),v(s*(W/2-.12),H0+.49,.06),v(s*(W/2-.24),H0+.55,.14)],.02,6,"trim"))
    # a valance of the same cloth
    def g(u,w): return ((u-.5)*W*1.0,H1+.02-w*(.20+.045*abs(math.sin(u*math.pi*8))),.05+.02*math.sin(u*44))
    cloth(g,120,6,curtain,uvf=lambda a,b:(a*2.6,b*.24))
    # a rail with hooks
    put(tube([(-W/2,H1-.20,.34),(W/2,H1-.20,.34)],.018,8,"wood"))
def hang(name,x,y=1.62,z=.28,size=.86,yaw=0,rail=2.15,glow=0):
    put(things.MASKS[name](),pal(name),(x,y,z),turn(y=yaw,x=4),size)
    for s in(-1,1): put(tube(curve([(x+s*.20*size,y+.16*size,z+.03),(x+s*.10,y+.42*size,z+.04),(x,rail,.34)],6),.008,5,"red"))
    bead((x,rail-.01,.33),.03,"#a8262a")
def hand_on(x,z=-.36,y=1.055,s=1,sleeve="cloth0",mt="skin",claws=.0,p=None,size=1.75):
    """A forearm out of the dark, with its hand on the counter and the fingers over the edge."""
    f=turn(x=-90,y=0)  # fingers to -z... palm down
    m=build.hand((0,0,0),np.eye(3),mt,claws,520)
    if s<0: m=m.mirrored()
    q=pal() if p is None else p
    put(m,q,(x,y+.045,z+.30),turn(x=68,y=s*7),size)
    arm=[v(x,y+.06,z+.28),v(x+s*.03,y+.10,z+.55),v(x+s*.12,y+.12,z+1.0)]
    put(tube(curve(arm,5),[.062+.05*i/10 for i in range(11)],12,lambda a,b:"trim" if b<.12 else sleeve),q)
def light(key="#ffb878",rims=("#5aa0c8","#8a5ad0"),focus=(0,1.6,.1)):
    lamp((.5,2.1,-2.0),key,130,.25,"SPOT",focus,46); lamp((0,1.25,-1.3),"#ff9a50",16,.2)
    for s,c in((-1,rims[0]),(1,rims[1])): lamp((s*1.0,2.2,1.0),c,42,.25,"SPOT",(s*-.1,1.6,.1),100)
    lamp((0,1.4,1.75),"#a03a20",16,.4); lamp((2.6,3.6,-3.2),"#6a7ae0",260,.6); lamp((-3,2.8,-3),"#7a4ac0",120,.6)
def view(name,exposure=1.0): camera((0,1.56,-3.12),(0,1.46,0),32); shoot(name,96,exposure)
def gun(at,rot,size=1.0):
    keep={"steel","steel2","brass","ink","wood","tooth"}
    for n in("shotgun","pump"):
        m=art.read(n); k=[i for i,q in enumerate(m.mat) if q in keep]; m=Mesh(m.pos,m.tri[k],[m.mat[i] for i in k],40)
        put(m,pal(tooth="#e6d9b4"),at,rot,size)
def straps(x,y0,y1,z,w=.12,c="leather2"):
    for s in(-1,1): put(tube([(x+s*w,y0,z),(x+s*w*.6,(y0+y1)/2,z+.02),(x+s*.03,y1,.34)],.011,5,c))
    bead((x,y1,.33),.03,"#c98d2c",rough=.4,metal=.8)
