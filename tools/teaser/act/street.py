"""The street: you turn your head to the right, slide, jump, shoot. The same recording is used again with other guns.
street.py MAP SEED COUNT"""
from stage import *
m,seed,n=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
s=Scene(m,give=['part/kickback'],seed=seed)
s.cmd(add={"kind":"reveller","count":n}); 
s.hold(float(sys.argv[4]) if len(sys.argv)>4 else .01,z=-1,yaw=-25); s.hold(.12); t0=s.t
F=[e for e in s.near() if abs(e['turn'])<50 and dist(s.me,e)<24]; print([(e['kind'][:4],round(dist(s.me,e),1),round(e['turn'])) for e in s.near()[:14]])
aim=F[0]['id']; end=F[0]['turn']; far=float(sys.argv[5]) if len(sys.argv)>5 else 100; s.yaw=end+far; jumped=None
DD=float(sys.argv[7]) if len(sys.argv)>7 else 3.0
JJ=float(sys.argv[6]) if len(sys.argv)>6 else 4.9
S=lambda u,a,b: min(1,max(0,(u-a)/(b-a)))**2*(3-2*min(1,max(0,(u-a)/(b-a))))
while True:
    e=next((e for e in s.o['enemies'] if e['id']==aim),None); d=dist(s.me,e); u=s.t-t0
    if d<DD or u>4: break
    if u<.62:
        p=s.me; want=math.degrees(math.atan2(-(e['at'][0]-p[0]),-(e['at'][2]-p[2]))); s.yaw=want+far*(1-S(u,.12,.60)); s.pitch=-2*S(u,.1,.6)
        s.tick(z=.5,x=.3)
    else:
        s.aim(e,.05 if d>4.4 else .22,up=1.15); b=['slide'] if d>JJ else []
        if d<=JJ and jumped is None: jumped=s.t; print('jump at',round(u,2))
        if jumped and s.t-jumped<.25: b=['jump']
        s.tick(z=1,b=b)
T=s.t; print('shot',round(T,3),'ran',round(T-t0,2),[round(q,2) for q in s.me],'yaw',round(s.yaw),'pitch',round(s.pitch),[(round(dist(s.me,e),1),round(e['turn'])) for e in s.near()[:8]])
s.keep('street0'); r=inputs(H+'act/street0.json'); json.dump(dict(T=T,t0=t0,yaw=s.yaw,pitch=s.pitch,me=s.me,at=e['at'],n=sum(q['ticks'] for q in r['runs'])),open(H+'act/street.meta','w'))
view('street0',[t0+i*(T-t0)/17 for i in range(18)],cols=6)
