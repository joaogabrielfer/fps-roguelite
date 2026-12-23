# Everything on one table. You look down on it.
from lib import *
start("#141026",.5)
plank_floor(-2.6,2.6,-1.6,1.8,0,"#54321e",9,2)
def f(u,w):
    x=(u-.5)*3.0; z=(w-.5)*1.75+.12; y=.012+.012*math.sin(x*9+z*4)*math.sin(z*7)+.05*math.exp(-((x-1.1-.3*z)/.06)**2)+.04*math.exp(-((x+1.0+.5*z)/.05)**2)
    return (x+.03*math.sin(z*9),y,z)
cloth(f,130,80,"chita_red.png",uvf=lambda a,b:(a*1.9,b*1.1),dirt=.55)
for n,x,a in(("bride",.88,10),("eel",0,-8),("butcher",-.88,-9)):
    put(things.MASKS[n](),pal(n),(x,.30,.10),turn(x=62,y=a),.92 if n!="bride" else .8)
candle((1.42,.02,.72),.26,.06,16,1); candle((-1.40,.02,.80),.16,.07,16,2); candle((-1.24,.02,.95),.32,.045,10,3)
import a_sill
from a_sill import hand_on
hand_on(.42,z=.95,y=.02,s=1); hand_on(-.42,z=.95,y=.02,s=-1)
r=random.Random(4)
for i in range(9):
    put(things.tooth(),pal(),(-1.35+r.uniform(-.2,.25),.05,-.45+r.uniform(-.16,.16)),turn(90,r.uniform(0,360),r.uniform(-30,30)),.12)
lamp((.4,2.6,-1.2),"#ffb878",170,.3,"SPOT",(0,0,.1),62); lamp((2.6,1.6,1.8),"#4a9ac0",110,.5); lamp((-2.6,1.6,1.6),"#8a4ac0",110,.5)
camera((0,2.35,-1.75),(0,.16,.14),33); shoot("B",96,.7)
