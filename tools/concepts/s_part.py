from a_sill import *
start("#2a2050",.7); house(wall="#a8642c",curtain="chita_blue.png")
put(things.reverse_choke(),pal(red="#a8262a"),(.80,1.66,.24),turn(y=14,z=80),.44); straps(.80,1.98,2.15,.26,.10)
put(things.kickback(),pal(trim="#ff9a30"),(0,1.66,.02),turn(y=22),.60); straps(0,1.76,2.15,.10,.16)
put(things.brass_horn(),pal(),(-.82,1.66,.24),turn(y=-10),.52); straps(-.82,1.80,2.15,.26,.09)
# your own gun on the counter, on a bit of leather
def f(u,w): return ((u-.5)*1.75+.03*math.sin(w*7),1.058+.006*math.sin(u*20),-.36+w*.46+.02*math.sin(u*9))
cloth(f,60,10,"chita_dark.png",uvf=lambda a,b:(a*1.6,b*.42))
gun((-.06,1.17,-.17),turn(y=-90)@turn(z=74),.94)
candle((1.12,1.05,-.16),.20,.045,9,1); candle((-1.12,1.05,-.20),.13,.05,9,2)
for i,(x,z) in enumerate(((.98,-.30),(.92,-.27),(.95,-.22))): put(tube([(x,1.055,z),(x,1.075,z)],.022,10,"brass")+tube([(x,1.075,z),(x,1.14,z)],.021,10,"red"))
light(rims=("#c8a05a","#5a8ad0")); view("part")
