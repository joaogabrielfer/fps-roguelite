"""The sounds of the second screenplay, one by one: what a word, a part, a page and a turn of the head sound like."""
import sys; sys.path.insert(0,'.')
from sound import *
OUT=os.path.expanduser('~/.cache/fps-nights/board/looks/teaser/')
sec=lambda s:int(s*SR)
def new(s): return np.zeros((sec(s),2))
def put(o,x,t,g=1.0,pan=0.0): add(o,x,max(0,t)*SR/BT,g,pan)
def end(x,n=1200): x=x.copy(); x[-n:]*=np.linspace(1,0,n)[:,None]; return x
def wind(s,side=1,hi=5200,seed=3):
    """Air past your ears: it opens up in the middle and goes from one side to the other."""
    n=sec(s); r=np.random.default_rng(seed).normal(0,1,(n,2)); t=np.linspace(0,1,n); y=np.zeros((n,2)); b=np.exp(-((t-.48)/.17)**2)
    for i,(lo,up) in enumerate(((120,350),(350,900),(900,2200),(2200,hi))): y+=filt(r,'bandpass',[lo,up])*(b**(1+i*1.1))[:,None]*(1.5,1.2,.9,.6)[i]
    p=(t*2-1)*side; return y*np.column_stack([np.clip(1-p*.75,0,1.6),np.clip(1+p*.75,0,1.6)])*.5
def tear(s=.24,seed=1,k=1.0):
    """Paper: many small cracks, faster and faster, and the last bit lets go."""
    n=sec(s); r=np.random.default_rng(seed); x=r.normal(0,1,(n,2)); t=np.linspace(0,1,n); e=np.zeros(n)
    for c in np.sort(r.beta(1.6,1.1,int(150*s/.24))): i=int(c*(n-400)); e[i:i+400]+=r.uniform(.3,1)*np.exp(-np.arange(400)/70)
    y=filt(x,'bandpass',[1100*k,7500])*(e*(.35+.8*t))[:,None]+filt(x,'bandpass',[300,900])*(np.exp(-((t-.93)/.05)**2)*.8)[:,None]; y=y*.42
    return end(np.vstack([y,np.zeros((400,2))]),400)
def drop(seed,k=1.0):
    n=sec(.16); t=np.arange(n)/SR; r=np.random.default_rng(seed); f=(620+r.uniform(-160,260))*k*(1+1.5*t/.16); x=np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-t*34)*np.clip(t*900,0,1); return np.column_stack([x,x])*.4
def slam(o,t,g=1.0):
    put(o,whoosh(.42),t-.40,.95*g); put(o,boom(1.3,105,36),t,1.0*g); put(o,pitch(S('slam_1'),.72),t,.85*g); put(o,pitch(S('crash_1'),.8),t,.45*g); put(o,S('splash_1'),t+.015,.9*g); put(o,pitch(S('burst_1'),.85),t,.55*g)
    r=np.random.default_rng(7)
    for i in range(9): put(o,drop(i,.8+.05*i),t+.45+i*.17+r.uniform(-.05,.05),.55*g*(1-.05*i),r.uniform(-.5,.5))
def knock(o,t,side,seed):
    """The old part goes: a blow, and it tumbles past you."""
    put(o,pitch(S('hit_%d'%(1+seed%5)),.8),t,.55); w=wind(.38,side,6500,seed)*np.linspace(1.4,.2,sec(.38))[:,None]; put(o,w,t,.75)
def part(o,t,kind,g=1.0,k=1.0):
    W={'barrel':[('slam_2',.75,.75),('chamber_2',1.1,.75),('clang',.55,.62)],'feathers':[('shut',1.0,.95),('flare_1',.35,1.25),('clang',.35,1.1)],'horn':[('chamber_1',.9,.85),('brass_4',.75,.95),('clang',.4,.8)],
       'spring':[('kick_1',.65,.9),('creak',.8,1.6),('shut',.8,1.0)],'pot':[('gate',.9,.75),('slam_1',.65,.7)],'spur':[('cock_2',1.0,1.1),('ring',.4,1.35),('scrape',.25,1.7)],
       'cylinder':[('twirl',.9,1.0),('shut',1.0,1.0)],'light':[('cock_1',1.1,1.0),('chamber_1',.8,1.1)]}[kind]
    for n,q,z in W: x=pitch(S(n),z*k)[:sec(.75)]; put(o,end(x,min(9000,len(x))),t,q*g)
    put(o,boom(.42,125 if kind=='light' else 100,46),t,.75*g)
def save(o,name,g=.80):
    o=filt(o,'highpass',30); o=np.tanh(o*1.1); o*=g/np.abs(o).max(); o[-2400:]*=np.linspace(1,0,2400)[:,None]
    sf.write('/tmp/_s.wav',o,SR); subprocess.run(['ffmpeg','-v','error','-y','-i','/tmp/_s.wav','-b:a','160k',OUT+name+'.mp3'],check=True); print(name,round(len(o)/SR,2),'s rms',round(float(np.sqrt((o**2).mean())),3))
Bt=60/140
def drums(o,b0,b1,g=.30,gains=(('drums',.55),('bass',.5),('pulse',.5))):
    for n,q in gains:
        a=load('band_chase_'+n); i=sec(b0*Bt); seg=a[at(68*4+0):at(68*4)+sec((b1-b0)*Bt)]; o[i:i+len(seg)]+=seg[:len(o)-i]*q*g
def low(o,b,n=0,g=.5): put(o,pitch(S('drum_%d'%(n%3+1)),.62),b*Bt,g)
if __name__=='__main__':
    o=new(1.0); put(o,wind(.75,1),.05,1); put(o,pitch(S('wind'),1.4)[:sec(.7)],.08,.35); save(o,'s-pan')
    o=new(3.0); slam(o,.45); save(o,'s-slam')
    o=new(1.6); knock(o,.05,1,2); part(o,.30,'barrel'); save(o,'s-barrel'); o=new(1.6); knock(o,.05,-1,3); part(o,.30,'horn'); save(o,'s-horn'); o=new(1.6); knock(o,.05,1,4); part(o,.30,'spring'); save(o,'s-spring')
    # Scene 1: pages, slow and then faster and faster, 16 beats.
    P=[0,3,5,7,8.5,10,11,12,12.75,13.5,14,14.5,14.85,15.15,15.4,15.6,15.75,15.87]; o=new(17.5*Bt+1.0); put(o,end(S('ignite')),0,.7)
    for i,b in enumerate(P[1:]): put(o,tear(max(.07,.26-.012*i),i,1+.03*i),b*Bt-.05,.95,(-.2,.2)[i%2]); put(o,pitch(S('drum_%d'%(i%3+1)),.60+.022*i),b*Bt,.45+.02*i)
    put(o,end(pitch(S('creak'),.8)),6*Bt,.35,-.4); put(o,end(pitch(S('creak'),1.0)),9.2*Bt,.35,.4); put(o,whoosh(1.7),16*Bt-1.7,.9); put(o,boom(1.3,95,36),16*Bt,1.0); put(o,wind(.8,1),16*Bt,.8); save(o,'s-calendar'); print('pages',[round(b*Bt,3) for b in P])
    # The shotgun's turn, 12 pictures. The band is quiet, the parts are the drums.
    K=['light','barrel','feathers','spring','barrel','horn','barrel','pot','feathers','spur','light','horn']; C=[0,1,2,3,4,5,6,6.5,7,7.5,8,8.5]; o=new(14*Bt+.6)
    for b in range(0,12): low(o,b,b,.34 if b%2==0 else .20)
    for i,(b,k) in enumerate(zip(C,K)):
        if 0<i<7: knock(o,b*Bt-.20,(-1,1)[i%2],i+1)
        part(o,b*Bt,k,.95,1 if i<7 else 1+.03*(i-6))
    put(o,wind(1.5,1,4200),9*Bt,.6); put(o,pitch(S('cock_1'),.8),10*Bt,1.5); put(o,pitch(S('shut'),.8),10.5*Bt,1.2); put(o,whoosh(.7),12*Bt-.72,.6); put(o,S('shot_1'),12*Bt,1.3); put(o,wet(pitch(S('shot_2'),.7),1.6,2600,1.0),12*Bt,.8); put(o,boom(1.4,95,32),12*Bt,1.1); put(o,S('brass_9'),12*Bt,.5); save(o,'s-turn'); print('turn',[round(b*Bt,3) for b in C+[12]])
    # The revolver's turn: twice as fast, its name lands with every part.
    C=[0,1,2,3,4,4.5,5,5.5]; K=['light','barrel','cylinder','barrel','cylinder','barrel','cylinder','barrel']; o=new(8*Bt+.9); drums(o,0,8,.8)
    for i,(b,k) in enumerate(zip(C,K)): part(o,b*Bt,k,.85,1.25+.03*i); put(o,pitch(S('slam_2'),1.0+.05*i),b*Bt,.35); put(o,wind(.30,(-1,1)[i%2],5000,i),b*Bt-.18,.45)
    put(o,S('splash_1'),5.5*Bt,.7); put(o,S('cock_2'),6.3*Bt,1.3)
    for i in range(6): put(o,S('shot_3'),(7+i*.16)*Bt,.75,(-.15,.15)[i%2])
    save(o,'s-revolver'); print('revolver',[round(b*Bt,3) for b in C+[7]])
    # The clip: the game, the band low, and the word.
    N=166/60; o=new(N); x,r=sf.read(H+'clips/f_kick.wav',always_2d=True); x=resample_poly(x,160,147,axis=0)[:len(o)]; o[:len(x)]+=x*.9; drums(o,0,N/Bt,.9); slam(o,51/60,.95)
    o=np.tanh(o*1.05); o*=.85/np.abs(o).max(); o[-6000:]*=np.linspace(1,0,6000)[:,None]; sf.write('slam/clip.wav',o,SR)
