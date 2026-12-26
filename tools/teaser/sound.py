import sys,os,numpy as np,soundfile as sf,subprocess
sys.path.insert(0,__import__('os').path.expanduser('~/.cache/fps-teaser'))
from mus import load
from scipy.signal import resample_poly,butter,sosfilt,fftconvolve
SR=48000; BT=SR*60/140; H=os.path.expanduser('~/.cache/fps-teaser/')
LONG=int(91*BT)+SR//4
at=lambda b:int(b*BT)
rng=np.random.default_rng(2)
def filt(x,kind,hz,o=2): return sosfilt(butter(o,hz,kind,fs=SR,output='sos'),x,axis=0)
def pitch(x,k): 
    n=int(len(x)/k); i=np.arange(n)*k; j=np.minimum(i.astype(int),len(x)-2); f=(i-j)[:,None]; return x[j]*(1-f)+x[j+1]*f
def add(o,x,b,g=1.0,pan=0.0):
    if x.ndim==1: x=np.column_stack([x,x])
    i=at(b) if b>=0 else 0; x=x[:max(0,len(o)-i)]; o[i:i+len(x)]+=x*g*np.array([1-max(pan,0),1+min(pan,0)])
def hall(sec,hz,seed=1):
    n=int(sec*SR); r=np.random.default_rng(seed).normal(0,1,(n,2))*np.exp(-np.arange(n)/SR*6.9/sec)[:,None]; r[:int(.012*SR)]*=.2; r=filt(r,'lowpass',hz); return r/np.sqrt((r**2).sum(0))
def wet(x,sec,hz,mix):
    r=hall(sec,hz); y=np.column_stack([fftconvolve(x[:,i],r[:,i]) for i in(0,1)]); y[:len(x)]*=mix; y[len(x):]*=mix; y[:len(x)]+=x; return y
def boom(sec=1.5,hi=70,lo=34):
    t=np.arange(int(sec*SR))/SR; f=lo+(hi-lo)*np.exp(-t*9); x=np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-t*3.2); x[:200]*=np.linspace(0,1,200); return np.tanh(x*1.8)*.52
def whoosh(sec,up=True):
    n=int(sec*SR); x=rng.normal(0,1,(n,2)); t=np.linspace(0,1,n); y=np.zeros((n,2))
    for lo,hi,p in((250,700,.35),(700,1900,.62),(1900,5000,.88)): y+=filt(x,'bandpass',[lo,hi])*np.exp(-((t-p)/.20)**2)[:,None]
    e=t**2.2 if up else (1-t)**2; return y*e[:,None]*.55
S=lambda n:load(n)
# ---------- the band ----------
G=dict(pulse=.7,drums=1.0,bass=1.0,guitars=1.0,heat=1.0,flow=.55,street=.25,near=.4)
MAP=[(0,16,0),(16,20,68),(20,22,79)]
def band():
    o=np.zeros((LONG,2))
    for n,g in G.items():
        a=load('band_chase_'+n)*g
        for x,y,s in MAP:
            i,j=at(x*4),min(at(y*4),LONG); k=at(s*4); seg=a[k:k+j-i].copy()
            if n in('drums','bass') and x==0:
                # Nobody drums while everything stands still.
                p,q=at(20)+int(.03*SR),at(24); f=np.ones(len(seg)); f[p:q]=0; f[p-900:p]=np.linspace(1,0,900); f[q-300:q]=np.linspace(0,1,300); seg*=f[:,None]
            m=240
            if x: seg[:m]*=np.linspace(0,1,m)[:,None]
            o[i:i+len(seg)]+=seg
            if x+0<20:  # a short tail over the seam
                t=a[k+j-i:k+j-i+m]; o[j:j+len(t)]+=t*np.linspace(1,0,len(t))[:,None]
    # Quieter at first, so that the drop is one.
    g=np.interp(np.arange(LONG)/BT,[0,12,15.9,16,20,20.1,23.9,24,91],[.62,.70,.80,1,1,.62,.62,1,1]); return o*g[:,None]
# ---------- what is heard of the game ----------
def game(o):
    from edit import C
    P=[(16,20,'f_drop',0,.9),(24,26,'f_whip',14,.9),(28,30,'f_noon',2,.8),(38,40,'f_kick',51,.9),(42,44,'f_horn',51,.9),(46,48,'f_short',51,.95),(50,52,'f_merry',51,.9),(54,56,'f_tails',51,.95),(66,68,'f_burn',0,.9),(68,69,'f_kick2',12,.85),(69,70,'f_noon2',4,.8),(70,72,'f_whip2',4,.9),(76,76.5,'f_merry',30,.6),(78,78.5,'f_whip',30,.7),(79.5,80,'f_drop',94,.9)]
    for a,b,n,s,g in P:
        x,r=sf.read(H+f'clips/{n}.wav',always_2d=True); x=resample_poly(x,160,147,axis=0); x=x[int(s/60*SR):][:at(b-a)+int(.35*SR)].copy()
        x[:200]*=np.linspace(0,1,200)[:,None]; k=int(.35*SR); t=len(x)-k
        if t>0: x[t:]*=np.linspace(1,0,len(x)-t)[:,None]**2
        add(o,x,a,g)
def effects(o):
    dry=np.zeros_like(o)
    add(o,S('ignite'),0,.75); 
    # Every face comes with a drum, more and more of them.
    for i,b in enumerate([2,4,6,8,9,10,11,12,12.5,13,13.5,14,14.5,15,15.5]):
        add(dry,pitch(S('drum_%d'%(i%3+1)),.62+.012*i),b,.42+.03*i,(-.25,.25)[i%2])
    add(o,wet(dry[:at(18)],1.6,2600,.45),0)
    add(o,whoosh(at(2.2)/SR),13.8,.9); add(o,boom(1.4,90,38),16,.8)
    # Frozen: the shot goes on in a large room.
    hit=S('shot_1'); add(o,wet(pitch(hit,.62),2.6,2200,1.1),20,.55); add(o,boom(2.2,80,30),20,1.0)
    for b in(26,30): add(o,wet(pitch(S('crit_1'),.6),1.5,2500,.9),b,.5); add(o,boom(1.0,85,36),b,.75)
    add(o,whoosh(at(1)/SR),23,.8); add(o,whoosh(at(.8)/SR),25.2,.5); add(o,whoosh(at(.8)/SR),29.2,.5); add(o,whoosh(at(1.4)/SR),30.6,.7)
    # The workshop: metal on metal, and every part has something of its own.
    def click(b,*w,g=1.0,k=1.0):
        for n,q,z in w: add(o,pitch(S(n),z*k),b,q*g)
    click(32,('clang',.35,.7),('scrape',.12,1.0)); add(o,boom(1.0,80,36),32,.5); click(33,('cock_1',1.1,.9),('shut',.7,.9))
    click(34,('chamber_1',.8,1)); click(35,('shell',.8,1)); click(35.5,('shell',.8,1.12))
    T={36:[('shut',1.1,.85),('clang',.55,1.15),('flare_1',.35,1.3)],40:[('chamber_2',1.1,.9),('clang',.6,.8),('brass_3',.30,1)],44:[('gate',.9,.8),('slam_1',.6,.9),('shut',1.0,.7)],48:[('cock_2',1.1,.9),('twirl',1.0,.9),('ring',.22,1.0)],52:[('creak',.5,1.3),('swing_1',.9,.9),('snap_1',.5,1)]}
    for b,w in T.items(): click(b,*w); add(o,boom(.7,95,42),b,.62); click(b+1,('cock_1',.7,1.05)); add(o,whoosh(at(.55)/SR),b+1.45,.55)
    R=[('cock_1',1.2,.8),('creak',.6,1.7),('ring',.32,1.5),('clang',.5,1.1),('scrape',.30,1.6),('kick_1',.7,1),('chamber_2',1.2,.9),('shut',1.2,.8),('slam_2',.6,1.1),('chamber_1',1.2,1),('tick',1.0,.8),('gate',.9,.8)]
    for i,w in enumerate(R):
        b=56+i/2; x=pitch(S(w[0]),w[2])[:at(.75)].copy(); x[-2000:]*=np.linspace(1,0,min(2000,len(x)))[:,None] if len(x)>2000 else 1; add(o,x,b,w[1],(-.2,.2)[i%2])
        add(o,pitch(S('cock_%d'%(i%2+1)),.85+.04*i),b,.75); add(o,boom(.30,100+i*4,48),b,.40)
    add(o,whoosh(at(2)/SR),60,.6); click(62,('clang',.75,.65),('shut',1.2,.6),('slam_1',.7,.8)); add(o,boom(1.2,95,34),62,.9); click(63,('reload',.8,1.1)); add(o,whoosh(at(.9)/SR),63.1,.8)
    add(o,boom(.9,90,36),64,.7); add(o,wet(S('call_reveller'),1.0,3500,.4),64,.45)
    add(o,boom(2.0,75,30),72,.9); add(o,wet(S('call_king'),2.2,3000,.6),72.5,.55); add(o,whoosh(at(2.0)/SR),74,.7)
    for i in range(8): add(o,boom(.3,105+6*i,50),76+i/2,.45); add(o,pitch(S('drum_%d'%(i%3+1)),.7+.04*i),76+i/2,.5)
    add(o,whoosh(at(2.4)/SR),77.6,.9); add(o,boom(2.6,95,30),80,1.1); add(o,wet(S('drum_all'),2.4,2600,.8),80,.6)
    # Somebody blows it out.
    blow=80+3.05*140/60; add(o,wet(S('exhale'),.6,5000,.25),blow-.35,1.5); add(o,S('snuffed'),blow+.1,.55)
VO=[('The city made a deal.',.7,.98),('While the drums play, nobody dies.',5.4,.98),('So the drums never stopped.',11.5,1.02),('It has been Tuesday, ever since.',20.5,1.05),('Take a gun.',32.9,1.0),('Make it worse.',61.9,1.0),('Make it...',82.2,.9),('Wednesday.',84.0,.82)]
def voice(name='am_onyx'):
    from kokoro_onnx import Kokoro
    k=Kokoro(H+'kokoro/kokoro-v1.0.onnx',H+'kokoro/voices-v1.0.bin'); o=np.zeros((LONG,2)); duck=np.zeros(LONG)
    for t,b,s in VO:
        x,sr=k.create(t,voice=name,speed=s,lang='en-gb' if name[0]=='b' else 'en-us'); x=resample_poly(x,2,1) if sr==24000 else x
        e=np.abs(x)>.02*np.abs(x).max(); i,j=e.argmax(),len(e)-e[::-1].argmax(); x=x[max(0,i-300):j+1200].astype(float); x[-1000:]*=np.linspace(1,0,1000)
        x=filt(x,'highpass',65); x=x+.55*filt(x,'bandpass',[80,190])+.35*filt(x,'highpass',3200)
        env=np.sqrt(fftconvolve(x**2,np.ones(1200)/1200,'same').clip(1e-9)); x=x/(env+.35*env.max())**.55; x=np.tanh(x/np.abs(x).max()*1.7); x*=.17/np.sqrt((x**2).mean())
        print('%-36s %.2f s, beats %.1f to %.1f'%(t,len(x)/SR,b,b+len(x)/BT)); add(o,wet(np.column_stack([x,x]),1.3,3800,.30),b); duck[at(b)-2400:at(b)+len(x)]=1
    duck=fftconvolve(duck,np.ones(6000)/6000,'same').clip(0,1); return o,duck
def master(x,out):
    # Slow gain for the loudness, a soft ceiling, and never over.
    x=filt(x,'highpass',32); x=x+.40*filt(x,'highpass',4500,1); x=np.tanh(x*.92)/np.tanh(1.0)
    sf.write(H+'raw.wav',x*.6,SR,subtype='FLOAT')
    r=subprocess.run(['ffmpeg','-hide_banner','-i',H+'raw.wav','-af','loudnorm=I=-14:TP=-1.2:LRA=11:print_format=json','-f','null','-'],capture_output=True,text=True).stderr; import json
    q=json.loads(r[r.rindex('{'):r.rindex('}')+1]); g=-14-float(q['input_i']); print(out,'was',q['input_i'],'LUFS, gain %.1f dB'%g)
    subprocess.run(['ffmpeg','-v','error','-y','-i',H+'raw.wav','-af',f'volume={g:.2f}dB,alimiter=limit=0.87:attack=3:release=60:level=false,afade=t=out:st={LONG/SR-.5:.2f}:d=0.5','-ar','48000',H+out],check=True)
if __name__=='__main__':
    m=band(); e=np.zeros((LONG,2)); effects(e); g=np.zeros((LONG,2)); game(g)
    print('band %.2f effects %.2f game %.2f'%tuple(np.sqrt((q**2).mean()) for q in(m,e,g)))
    # The band goes a little out of the way of what hits.
    k=np.sqrt(fftconvolve((e+g).mean(1)**2,np.ones(2400)/2400,'same').clip(0)); p=1/(1+1.1*k)
    base=m*1.5*p[:,None]
    # Without a voice the last words land on two drums.
    w=np.zeros((LONG,2)); [add(w,wet(pitch(S(n),z),2.0,2400,.7),b,q) for n,z,b,q in(('drum_1',.55,82.2,.8),('drum_2',.50,84,1.0))]
    master(base+(e+w)*.62+g*.62,'plain.wav')
    for n in sys.argv[1:] or ['am_onyx']:
        v,d=voice(n); master(base*(1-.50*d)[:,None]+(e*.62+g*.62)*(1-.25*d)[:,None]+v*1.35,f'voice_{n}.wav')
