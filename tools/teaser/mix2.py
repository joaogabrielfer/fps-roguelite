"""The sound of the second teaser: mix2.py [sounds] . The paper is real (web/paper, see the list in README), the band is the chase song, no voice."""
import sys; sys.path.insert(0,'.')
from sfx2 import *
import json
N=int(84*BT); LONG=N; T=json.load(open('act/street.meta'))['T']; t0=json.load(open('act/street.meta'))['t0']; P60=1/60; fr=lambda b:round(b*60*60/140); at_s=lambda b:fr(b)*P60
def rec(p):
    r=subprocess.run(['ffmpeg','-v','error','-i',p,'-f','f32le','-ac','2','-ar','48000','-'],capture_output=True).stdout; return np.frombuffer(r,'<f4').reshape(-1,2).astype(float)
def cutout(p,a,b,g=.9,fade=.02):
    x=rec(p)[sec(a):sec(b)].copy(); f=sec(fade); x[:f//4]*=np.linspace(0,1,f//4)[:,None]; x[-f:]*=np.linspace(1,0,f)[:,None]; return x*g/np.abs(x).max()
W='web/paper/'
def papers():
    """Real pages: a calendar page off its rings, notebook pages, fast rips. From long to short."""
    d=dict(cal=cutout(W+'611718.mp3',2.30,3.52),cal2=cutout(W+'611718.mp3',2.95,3.52),book=cutout(W+'708680.mp3',.76,1.44),slow=cutout(W+'652982.mp3',.62,1.56),rip=cutout(W+'342541.mp3',.07,.32),a=cutout(W+'365610.mp3',.40,.78),b=cutout(W+'365610.mp3',1.86,2.18),c=cutout(W+'365610.mp3',3.00,3.26),flick=cutout(W+'710163.mp3',.045,.14),oga=cutout(W+'oga.mp3',0,9e9)); return d
def tube(f,s=.9,dull=1.0):
    """A long pipe that is struck: deep, and it goes on ringing."""
    t=np.arange(sec(s))/SR; x=sum(g*np.sin(2*np.pi*f*r*t+i)*np.exp(-t*(3.2+i*2.4)*dull) for i,(r,g) in enumerate(((1,1),(2.76,.62),(5.40,.34),(8.93,.18)))); x*=np.clip(t*1500,0,1); return np.column_stack([x,np.roll(x,37)])*.42
def rail(s=.17,f=520):
    """Steel that slides over steel, up to the stop."""
    n=sec(s); r=np.random.default_rng(4).normal(0,1,(n,2)); u=np.linspace(0,1,n); y=np.zeros((n,2))
    for k in (1,2.3,3.9): y+=filt(r,'bandpass',[f*k*.86,f*k*1.16])*(u**1.4)[:,None]*(1.6/k)
    return y*(.6+.4*np.sign(np.sin(u*u*150)))[:,None]*.9
def part2(o,t,kind,g=1.0):
    """Every part has a sound of its own. The barrels are pipes now."""
    if kind=='long':  put(o,rail(.20,430),t-.20,.9*g); put(o,tube(148,1.0),t,1.0*g); put(o,pitch(S('slam_1'),1.15)[:sec(.3)],t,.45*g); put(o,boom(.45,110,48),t,.7*g)
    elif kind=='both': put(o,rail(.13,640),t-.13,.7*g); put(o,tube(262,.55,1.3),t,.85*g,-.35); put(o,tube(311,.6,1.2),t+.075,.95*g,.35); put(o,S('shut')[:sec(.4)],t+.075,.7*g); put(o,boom(.4,120,50),t,.7*g)
    elif kind=='short': put(o,pitch(S('cork'),.62),t,1.1*g); put(o,pitch(S('pop_2'),.5),t+.01,.7*g); put(o,boom(.5,150,42),t,1.1*g)
    else: part(o,t,kind,g)
def plain(name,a,b,g=1.0,fade=.12):
    x,r=sf.read(H+f'clips/{name}.wav',always_2d=True); x=resample_poly(x,160,147,axis=0)[max(0,sec(a)):sec(b)].copy(); f=min(sec(fade),len(x)//2); x[:200]*=np.linspace(0,1,200)[:,None]; x[-f:]*=np.linspace(1,0,f)[:,None]; return x*g
def band():
    o=np.zeros((N,2)); G=dict(pulse=.7,drums=1.05,bass=1.0,guitars=1.0,heat=1.0,flow=.55,street=.25,near=.4)
    #      beats    from bar, what plays
    M=[(0,16,0,1,None),(16,20,4,1.35,None),(20,28,5,.55,('pulse','flow','guitars')),(28,40,7,.16,('pulse',)),(40,56,48,1.25,None),(56,64,52,1.1,None),(64,76,68,1.5,None)]
    for a,b,bar,g,who in M:
        s=np.zeros((at(b)-at(a),2))
        for n,q in G.items():
            if who and n not in who: continue
            x=load('band_chase_'+n)[at(bar*4):at(bar*4)+len(s)]; s[:len(x)]+=x*q
        if a==20: s=filt(s,'lowpass',420)*1.7
        s=s*g; m=300; s[:m]*=np.linspace(0,1,m)[:,None]; s[-m:]*=np.linspace(1,0,m)[:,None]; o[at(a):at(b)]+=s
    o[:at(16)]*=np.interp(np.arange(at(16))/BT,[0,.4,12,15.7,16],[.35,.60,.70,.85,1])[:,None]
    # While the camera slows down before the shot, the band sinks.
    i,j=at(18.6),at(20); k=np.interp(np.arange(i,j)/BT,[18.6,20],[0,1])[:,None]; o[i:j]=o[i:j]*(1-k)+filt(o[i:j],'lowpass',500)*k*1.3
    for b in (44,47,50,53):
        # The page is torn off, and everything runs back.
        i,j=at_i(b)-sec(12*P60),at_i(b); o[i:j]=o[i:j][::-1]
    # Black: it stops, only the room goes on.
    r=wet(o[at(75):at(76)]*.8,2.2,2200,1.0)[at(1):]; r=r-0; r[:200]*=np.linspace(0,1,200)[:,None]; n=min(len(r),N-at(76)); o[at(76):at(76)+n]+=r[:n]*.55
    return o
at_i=lambda b:int(fr(b)*P60*SR)
def effects():
    o=np.zeros((N,2)); g=np.zeros((N,2)); R=papers()
    # ---- the wall
    TT=[3,5,7,8.5,10,11,12,12.75,13.5,14,14.5,14.8,15.05,15.25,15.4,15.5,15.58]; K=['cal','slow','book','cal2','a','book','b','a','c','b','rip','c','rip','b','rip','flick','rip']; dry=np.zeros_like(o)
    for i,(b,k) in enumerate(zip(TT,K)):
        x=R[k]; x=pitch(x,1+.012*i); lead=min(.09,len(x)/SR*.25); put(o,x,at_s(b)-lead,(1.0 if i<9 else .85)*1.75,(-.25,.25)[i%2]); put(o,filt(x[:sec(.3)],'bandpass',[200,900]),at_s(b)-lead,.9)
        put(dry,pitch(S('drum_%d'%(i%3+1)),.60+.022*i),at_s(b),.42+.022*i,(-.2,.2)[i%2])
    m=wet(dry[:at(18)],1.4,2600,.40); o[:len(m)]+=m[:N]
    for b,z,p in ((8.7,.8,-.5),(11.2,1.0,.5),(13.0,.9,-.4),(14.1,1.15,.4)): put(o,end(pitch(S('creak'),z)),at_s(b),.35,p)
    # All of them look at you.
    put(o,pitch(S('creak'),.62)[:sec(.5)],at_s(15.6),.8); put(o,boom(.5,70,38),at_s(15.6),.8); put(o,whoosh(1.6),at_s(16)-1.6,.6)
    # ---- the street
    put(o,boom(1.2,95,36),at_s(16),1.0); put(o,wind(.80,1),at_s(16)+.02,1.25); put(o,pitch(S('wind'),1.4)[:sec(.7)],at_s(16)+.05,.4)
    put(g,plain('n_pan',t0+.05,t0+.05+1.0),at_s(16),1.0); x=plain('n_pan',t0+1.05,T-.005,fade=.03); put(g,pitch(x,.26),at_s(16)+1.0,.9)
    put(o,filt(pitch(S('scrape'),.7),'lowpass',3000),at_s(16)+.62,.55); put(o,whoosh(.65),at_s(20)-.65,.7); put(o,S('inhale'),at_s(20)-.75,.5)
    put(o,wet(pitch(S('shot_1'),.62),2.8,2400,1.1),at_s(20),.75); put(o,boom(2.4,85,30),at_s(20),1.2); put(o,S('shot_2'),at_s(20),.7)
    w=wind(3.4,1,2600,9); put(o,filt(w,'lowpass',1800),at_s(20)+.1,.9)
    for b,q in ((22,.6),(23.96,.7),(26,.8)): put(o,pitch(S('heart'),.9),at_s(b),q)
    put(o,whoosh(.9),at_s(28)-.9,.9); put(o,end(wind(.5,-1,5200,4)),at_s(28)-.35,.8)
    # ---- the shotgun's turn: the band is quiet, the parts are the drums
    s0=at_s(28); C=[0,1,2,3,4,5,6,6.5,7,7.5,8,8.5]; K=[None,'long','feathers','spring','both','horn','long','short','feathers','spur','light','horn']; small=round(.2*60*60/140)*P60
    for b in range(0,12): put(o,pitch(S('drum_%d'%(b%3+1)),.62),s0+at_s(b),.42 if b%2==0 else .24)
    for i,(b,k) in enumerate(zip(C,K)):
        if not k: continue
        if i<7: knock(o,s0+at_s(b)-small,(-1,1)[i%2],i+1)
        part2(o,s0+at_s(b),k,1.05)
    put(o,wind(1.5,1,4200),s0+at_s(9),.6); put(o,pitch(S('cock_1'),.8),s0+at_s(10),3.2); put(o,pitch(S('shut'),.8),s0+at_s(10.5),2.8); put(o,whoosh(.8),at_s(40)-.8,.7)
    put(o,S('shot_1'),at_s(40),1.4); put(o,wet(pitch(S('shot_2'),.7),1.6,2600,1.0),at_s(40),.9); put(o,boom(1.4,95,32),at_s(40),1.2); put(o,S('brass_9'),at_s(40),.5)
    # ---- the same second, other guns: the game, the word, the page, and back
    TK=[(40,44,'n_kick',-.86,51,'cal2'),(44,47,'n_horn',-.42,25,'rip'),(47,50,'n_short',-.42,25,'a'),(50,53,'n_whip',-.30,16,'rip')]
    for a,b,n,s,hit,p in TK:
        q=np.zeros((at_i(b)-at_i(a),2)); L=len(q)/SR; put(q,plain(n,T+s,T+s+L-.2,fade=.2),0,1.05); slam(q,(hit+(8 if n=='n_whip' else 4))*P60,.85)
        k=sec(12*P60); q[-k:]=q[-2*k:-k][::-1]*np.linspace(.5,1.5,k)[:,None]; i=at_i(a); g[i:i+len(q)]+=q; put(o,R[p],at_s(b)-.24,1.25); put(o,whoosh(.2),at_s(b)-.2,.6)
    put(g,plain('n_rev',T-.38,T-.38+1.3),at_s(53),1.05); put(o,end(wind(.45,1,5200,6)),at_s(56)-.32,.9)
    # ---- the revolver
    s0=at_s(56); C=[0,1,2,2.5,3,3.5,4,4.5]; K=['light','long','cylinder','spring','cylinder','spur','cylinder','both']
    for i,(b,k) in enumerate(zip(C,K)): part2(o,s0+at_s(b),k,.60); put(o,pitch(S("slam_2"),1.0+.05*i),s0+at_s(b),.35); put(o,boom(.35,130+6*i,52),s0+at_s(b),.6); put(o,wind(.28,(-1,1)[i%2],5000,i),s0+at_s(b)-.17,.5)
    put(o,S('splash_1'),s0+at_s(4.5),1.0); put(o,S('cock_2'),s0+at_s(4.8),1.4)
    CUT=[('f_noon',32),('f_whip',24),('f_drop',90),('f_tails',56),('f_burn',8),('f_whip2',14)]
    for i,(n,a) in enumerate(CUT): t=s0+at_s(5+i/2); put(o,S('shot_%d'%(3+i%2)),t,.8,(-.15,.15)[i%2]); put(o,boom(.3,120,50),t,.5); put(g,plain(n,a*P60,a*P60+.17,fade=.03),t+4*P60,.95); put(o,S('burst_%d'%(i%3+1)),t+4*P60,.35)
    # ---- the King
    q=np.zeros((sec(3),2)); slam(q,.45,1.0); i=at_i(64)-sec(.45); o[i:i+len(q)]+=q; put(o,wet(S('call_reveller'),1.0,3500,.4),at_s(64.2),.4)
    for a,b,n,s in ((66,68,'f_burn',0),(68,69,'f_whip2',0),(69,70,'f_merry',38),(70,71,'f_kick2',40),(71,71.5,'f_noon2',8),(71.5,72,'f_tails',62)): put(g,plain(n,s*P60,s*P60+at_s(b)-at_s(a)+.12),at_s(a),1.0)
    put(o,S('flare_2'),at_s(67),.8); put(o,boom(1.0,95,36),at_s(66),.6); put(o,boom(2.0,75,30),at_s(72),1.0); put(o,wet(S('call_king'),2.0,3000,.6),at_s(72.3),.6)
    i=at_i(73.5)-sec(.45); o[i:i+len(q)]+=q; put(o,whoosh(1.1),at_s(76)-1.1,.9); put(o,pitch(S('cock_1'),.75),at_s(75),2.2); put(o,pitch(S('cock_2'),.8),at_s(75.5),2.2)
    # ---- out, and a match
    blow=at_s(76.8)+53*P60; put(o,wet(S('exhale'),.6,5000,.25),blow-.38,2.6); put(o,S('snuffed'),blow+.05,.7)
    st=at_s(80.65)+2*P60; r=np.random.default_rng(8); n=sec(.20); x=filt(r.normal(0,1,(n,2)),'bandpass',[1800,7000])*(np.linspace(.1,1,n)**1.5*(.5+.5*np.sign(np.sin(np.arange(n)*.09))))[:,None]; put(o,x,st-.19,.28); put(o,S('ignite'),st,1.0); put(o,pitch(S('flare_1'),.8),at_s(80.65)+30*P60,.35)
    return o,g
if __name__=='__main__':
    m=band(); e,g=effects(); print('band %.3f effects %.3f game %.3f'%tuple(np.sqrt((q**2).mean()) for q in (m,e,g)))
    k=np.sqrt(fftconvolve((e+g).mean(1)**2,np.ones(2400)/2400,'same').clip(0)); mix=m*1.75*(1/(1+1.0*k))[:,None]+e*.66+g*.62
    import sound; sound.LONG=N; x=filt(mix,'highpass',32); x=x+.40*filt(x,'highpass',4500,1); x=np.tanh(x*.92)/np.tanh(1.0); f=sec(.12); x[-f:]*=np.linspace(1,.35,f)[:,None]
    sf.write('two/raw.wav',x*.6,SR,subtype='FLOAT'); r=subprocess.run(['ffmpeg','-hide_banner','-i','two/raw.wav','-af','loudnorm=I=-14:TP=-1.2:LRA=11:print_format=json','-f','null','-'],capture_output=True,text=True).stderr; q=json.loads(r[r.rindex('{'):r.rindex('}')+1]); a=-14-float(q['input_i']); print('was',q['input_i'],'LUFS, gain %.1f'%a)
    subprocess.run(['ffmpeg','-v','error','-y','-i','two/raw.wav','-af',f'volume={a:.2f}dB,alimiter=limit=0.87:attack=3:release=60:level=false','-ar','48000','two/mix.wav'],check=True)
    x,_=sf.read('two/mix.wav',always_2d=True); print('loudness per beat',' '.join('%d'%(100*np.sqrt((x[at(b):at(b+1)]**2).mean())) for b in range(84)),len(x)/SR)
