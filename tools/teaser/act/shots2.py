"""Films the street scenes of the second teaser: shots2.py [sheet] NAME... -> clips/n_NAME.mp4 + .wav (the sound of the whole recording, in game time)"""
from stage import *
import numpy as np, soundfile as sf
from scipy.interpolate import PchipInterpolator as P
M=json.load(open(H+'act/street.meta')); T,t0=M['T'],M['t0']; B=60*60/140; fr=lambda b:round(b*B); x0,y0,z0=M['me']; ya=math.radians(M['yaw'])
f=np.array([-math.sin(ya),-math.cos(ya)]); r=np.array([math.cos(ya),-math.sin(ya)])   # forward and right on the ground
def curve(k,v): return P(k,v)
def swing(n,sub):
    """Everything stands still, the camera goes around once and longer, and ends at the gun."""
    k=[0,.12,.45,.76,1]; an=curve([0,.08,.5,.9,1],[8,-14,-240,-476,-512]); R=curve(k,[1.9,3.3,4.7,3.0,1.12]); h=curve(k,[.55,.7,.55,.30,.12]); fov=curve(k,[96,80,64,60,46]); up=curve(k,[1.5,1.35,1.35,1.80,2.03]); ah=curve(k,[.9,1.25,1.3,1.1,1.60]); si=curve(k,[0,0,0,.12,.33]); tilt=curve(k,[-9,-6,4,2,0])
    L=[]
    for i in range(n):
        for j in range(sub):
            u=(i+j/sub*.5)/(n-1); a=ya+math.radians(float(an(u))); c=np.array([x0,z0])+f*float(ah(u))+r*float(si(u)); q=float(R(u)); y=y0+float(up(u))
            L.append('%.6f %.4f %.4f %.4f %.4f %.4f %.3f %.3f 1.95 1.9 1'%(T+.045+u*.06,c[0]+q*math.sin(a),y+float(h(u)),c[1]+q*math.cos(a),math.degrees(a),-math.degrees(math.atan2(float(h(u)),q)),float(tilt(u)),float(fov(u))))
    return L
def eyes(keys):
    """From the eyes: keys are (picture, seconds from the shot), straight lines between them."""
    k,v=zip(*keys); n=k[-1]
    return lambda n_,sub:['%.6f'%(T+float(np.interp(i+j/sub*.55,k,v))) for i in range(n) for j in range(sub)],n
TAKES={'pan':('g_bare',*eyes([(0,t0-T+.05),(fr(2.35),t0-T+.05+fr(2.35)/60),(fr(4)-2,-.012),(fr(4),.012),(fr(4)+3,.05)])),
'swing':('g_bare',swing,fr(28)-fr(20)),
'kick':('g_kick',*eyes([(0,-.86),(51,0),(66,.25),(92,.60)])),
'horn':('g_horn',*eyes([(0,-.42),(25,0),(33,.133),(66,.32)])),
'short':('g_short',*eyes([(0,-.42),(25,0),(33,.133),(66,.34)])),
'whip':('g_whip',*eyes([(0,-.30),(18,0),(78,.93)])),
'rev':('g_rev',*eyes([(0,-.38),(22,0),(78,.95)]))}
if __name__=='__main__':
    a=sys.argv[1:]; sheet=a and a[0]=='sheet'; a=a[1:] if sheet else a
    for name in a or TAKES:
        rep,make,n=TAKES[name]; sub=1 if sheet else 8 if name=='pan' else 6; L=make(n,sub)
        if sheet: L=L[::max(1,n//24)]
        open(f'/tmp/n_{name}.lst','w').write('\n'.join(L)); out=H+f'clips/n_{name}'
        subprocess.run([R+'tools/teaser/film.sh',f'/tmp/n_{name}.lst',out if not sheet else f'/tmp/n_{name}','1920x1080' if not sheet else '640x360',str(sub),'--replay',H+f'act/{rep}.json'],check=True)
        if sheet: subprocess.run(['ffmpeg','-v','error','-y','-i',f'/tmp/n_{name}.mp4','-vf','scale=384:-1,tile=5x%d'%(-(-len(L)//5)),'-frames:v','1',f'/tmp/n_{name}.jpg'],check=True)
        else:
            w=np.fromfile(out+'.f32','<f4').reshape(-1,2); sf.write(H+f'clips/n_{name}.wav',w,44100); os.remove(out+'.f32'); print(name,n,'pictures',round(len(w)/44100,2),'s of sound')
