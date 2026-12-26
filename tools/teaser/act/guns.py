"""The same second with other guns: takes street0 and plays its hands again, up to the shot, then every gun goes on in its own way."""
from stage import *
M=json.load(open(H+'act/street.meta')); T=M['T']; common=cut(inputs(H+'act/street0.json'),M['n'])
I=lambda yaw,pitch,x=0,z=0,b=0:{"buttons":b,"pitch":math.radians(pitch),"x":x,"yaw":math.radians(yaw),"z":z}
last=common['runs'][-1]['input']; y0,p0=math.degrees(last['yaw']),math.degrees(last['pitch'])
S=lambda u,a,b: min(1,max(0,(u-a)/(b-a)))**2*(3-2*min(1,max(0,(u-a)/(b-a))))
at=lambda u,*t: 4 if any(q<=u<q+.05 for q in t) else 0
G={'g_bare':('shotgun',[],lambda u:(4*S(u,.1,.9),4*S(u,.1,.6),0,0,at(u,0))),
'g_kick':('shotgun',['kickback'],lambda u:(10*S(u,.1,1.1),-22*S(u,.02,.35)+16*S(u,.7,1.3),0,0,at(u,0))),
'g_horn':('shotgun',['brass_horn'],lambda u:(-8*S(u,.15,.9),2*S(u,.1,.6),-.5,0,at(u,0))),
'g_short':('shotgun',['short_goodbye'],lambda u:(4*S(u,.1,.9),-4*S(u,.05,.5),0,0,at(u,0))),
'g_whip':('whip',['three_tails'],lambda u:(-6*S(u,.1,.5),3*S(u,0,.5),.5,0,at(u,0,.6))),
'g_rev':('revolver',['merry_go_round'],lambda u:(16*S(u,.1,.9),4*S(u,0,.5),-.6,0,4 if u<1.4 else 0))}
if __name__=='__main__':
    for n in sys.argv[1:] or G:
        w,p,path=G[n]; rep=swap(common,w,p)
        for i in range(int(1.8*120)): y,q,x,z,b=path(i/120); rep['runs'].append({"ticks":1,"input":I(y0+y,p0+q,x,z,b)})
        save(rep,n); view(n,[T-.6,T-.3,T-.03,T+.03,T+.06,T+.1,T+.15,T+.22,T+.3,T+.45,T+.65,T+.9],cols=6)
