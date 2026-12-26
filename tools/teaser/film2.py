"""The second teaser: every picture of it, put together. film2.py still BEAT... | sheet B0 B1 STEP OUT | all [B0 B1]
Beats at 140 a minute, 84 of them. Everything it needs is in two/, slam/ and clips/ (see README)."""
import sys; sys.path.insert(0,'.')
from comp import *; from peeled import peel
from concurrent.futures import ProcessPoolExecutor
from functools import lru_cache
load=lambda p:np.asarray(Image.open(p),np.float32)/255
# ---------- pieces ----------
@lru_cache(90)
def raw(name,i): return next(clip(name,i,1))
class Run:
    """Pictures of a clip in any order; it reads forty at a time."""
    kept={}
    def __call__(s,name,i):
        k=(name,int(i)//40)
        if k not in s.kept:
            if len(s.kept)>4: s.kept.pop(next(iter(s.kept)))
            s.kept[k]=[(q*255+.5).astype('u1') for q in clip(name,k[1]*40,40) if q is not None]
        L=s.kept[k]; return L[min(int(i)%40,len(L)-1)].astype(np.float32)/255
shot=Run()
def near(img,s,y=.5,x=.5):
    """Closer, around a place in the picture."""
    if s<1.002: return img
    w,h=W/s,HH/s; x0=np.clip(x*W-w/2,0,W-w); y0=np.clip(y*HH-h/2,0,HH-h)
    return np.asarray(Image.fromarray((np.clip(img,0,1)*255).astype('u1')).resize((W,HH),Image.BICUBIC,box=(x0,y0,x0+w,y0+h)),np.float32)/255
def lay(img,q,dark=.45,shade=.75,dx=26,dy=30):
    a=q[...,3:]; s=np.zeros_like(a[...,0]); s[dy:,dx:]=a[:-dy,:-dx,0]; s=gaussian_filter(s[::4,::4],2.2); s=np.asarray(Image.fromarray(s).resize((W,HH),Image.BILINEAR))
    b=gaussian_filter(a[::8,::8,0],14); b=np.asarray(Image.fromarray(b).resize((W,HH),Image.BILINEAR))
    img=img*(1-dark*np.clip(b*1.3,0,1))[...,None]*(1-shade*np.clip(s,0,1))[...,None]; return img*(1-a)+np.clip(q[...,:3]*1.05,0,1)*a
def slide(img,px):
    """Smeared sideways."""
    if px<3: return img
    r=np.pad(img,((0,0),(px//2,px//2),(0,0)),'edge'); c=np.cumsum(np.vstack([np.zeros((1,HH,3)),r.transpose(1,0,2)]),0); return ((c[px:px+W]-c[:W])/px).transpose(1,0,2).astype(np.float32)
def flash(img,k,col=(1,.86,.6)): return 1-(1-np.clip(img,0,1))*(1-np.array(col,np.float32)*k) if k>0 else img
def shake(img,k,n):
    """Knocked about, without the edges coming in."""
    d=16*np.exp(-n*.2)*k
    if d<1: return img
    s=1+2.2*d/HH; return near(img,s,.5+d*np.sin(n*2.1)/HH,.5+d*np.cos(n*2.9)/W)
def named(img,folder,k,last=99,dark=.45):
    """A word that slams: picture k of it. It lands on 6."""
    if k<0: return img
    q=load(f'{folder}_{min(k,last):04d}.png')
    if k<7:
        u=Image.fromarray((q*255).astype('u1')); e=np.zeros_like(q); m=(1.55-1)/6*max(0,6-k)+.004
        for s in np.linspace(1,1+m,7): w,h=W/s,HH/s; e+=np.asarray(u.resize((W,HH),Image.BILINEAR,box=((W-w)/2,(HH-h)/2,(W+w)/2,(HH+h)/2)),np.float32)/255/7
        q=e
    g=lay(img,q,dark*min(1,k/6),.75*min(1,k/6))
    if k>=6: g=shake(near(g,1+.07*np.exp(-(k-6)*.22)),1,k-6)
    return flash(g,(.5,.2,.07)[k-6]) if 6<=k<9 else g
def star(img,x,y,size,k=1.0,seed=1,points=13):
    """The game's own flash: a star with uneven points."""
    r=np.random.default_rng(seed); X,Y=XX-x*W,YY-y*HH; a=np.arctan2(Y,X); d=np.hypot(X,Y); e=np.sort(r.uniform(-np.pi,np.pi,points)); L=r.uniform(.45,1.25,points)*size; m=np.zeros_like(d)
    for q,l in zip(e,L): t=np.abs((a-q+np.pi)%(2*np.pi)-np.pi); m=np.maximum(m,np.clip((l*(1-t*d/(l*.10+d*.10+1))-d)*.12,0,1)*(t<1.2))
    c=np.clip((size*.30-d)*.1,0,1); m=np.maximum(m,c); hot=np.clip(1.3-d/(size*.6),0,1)[...,None]; col=np.array([1,.72,.24],np.float32)*(1-hot)+np.array([1,.97,.80],np.float32)*hot
    g=np.exp(-(d/(size*1.1))**2)[...,None]*np.array([1,.55,.2],np.float32)*.7*k; img=1-(1-np.clip(img,0,1))*(1-np.clip(g,0,1)); return img*(1-m[...,None]*k)+col*m[...,None]*k
@lru_cache(16)
def label(text):
    f=ImageFont.truetype(os.path.expanduser('~/.cache/fps-nights/data/fonts/LondrinaSolid.ttf'),64); l,t,r,b=f.getbbox(text); im=Image.new('L',(r-l+20,130),0); ImageDraw.Draw(im).text((10,10),text,font=f,fill=255); return np.asarray(im,np.float32)/255
def corner(img,text,k):
    """The part's name, always in the same place."""
    if not text: return img
    a=label(text)[:96]; h,w=a.shape; x,y=W-64-w,HH-132+int(26*max(0,1-k/3)**2); s=min(1,(k+1)/2)
    for dx,dy,col,q in ((5,6,INK,.85),(0,0,BONE,1)): img[y+dy:y+dy+h,x+dx:x+dx+w]=img[y+dy:y+dy+h,x+dx:x+dx+w]*(1-a[...,None]*q*s)+col*a[...,None]*q*s
    return img
# ---------- the scenes: each gives picture i of n ----------
FAR=[2.45*(7.9/2.45)**((k/17)**.95) for k in range(18)]
def lit(img,far,hot,q):
    """The workshop by candlelight: the flame is drawn, as everywhere."""
    e=min(1,(far-2.45)/3); cx,cy=-.46*(1-e),-.38+.42*e; d=far-.30; z=50/36/d; x=.5-(-.92-cx)*z; y=.5-(-.86+.05*.62-cy)*z*16/9; u=.62*z*16/9
    wave=.5+.22*math.sin(q*11.3)+.16*math.sin(q*23.7+1)+.06*math.sin(q*41+2); px,py=int(x*W),int((y-.10*u)*HH)
    seen=py<HH and img[max(0,py-2):py+3,px-2:px+3].min()>.93
    first=img.min(-1); g=img@np.array([.3,.59,.11],np.float32); img=(g[...,None]+(img-g[...,None])*.90)*(.84+.20*e*e+.05*(wave-.5)); img=img*(1-.45*(1-.6*e)*np.clip((np.hypot((XX-W*.5)/W,(YY-HH*.5)/HH)-.30)*1.8,0,1))[...,None]
    if seen:
        # The flame of the 3D scene goes, the drawn one comes.
        m=(first>.86)&(np.abs(XX-px)<.075*u*HH)&(YY<(y-.004)*HH)&(YY>(y-.55*u)*HH); m=gaussian_filter(m.astype(np.float32),2.5)[...,None]; img=img*(1-np.clip(m*1.6,0,1))+np.array([.62,.27,.06],np.float32)*np.clip(m*1.6,0,1)
        m=(first>.80)&(np.abs(XX-px)<.17*u*HH)&(YY>=(y-.004)*HH)&(YY<(y+1.2*u)*HH); m=gaussian_filter(m.astype(np.float32),2)[...,None]; img=img*(1-m*(1-np.array([1.05,.80,.50],np.float32)))
    if seen and hot>.02: img=flame(img,[x,y,u*.80,hot,wave,.10*math.sin(q*5.1)],q,.55)
    return bloom(img.astype(np.float32),.40,.60,20)
def wall(i,n):
    k=max([j for j,t in enumerate([0]+TEAR) if t<=i]); u=i-([0]+TEAR)[k]; far=FAR[k]*(1+.020*min(u,90)/90)*(1-.035*math.exp(-u*.35)*(k>0))
    img=lit(load(f'two/wall/open_{i:04d}.png')[...,:3].copy(),far,1,i/60); return shake(near(img,1+.11*math.exp(-u*.42)),.45,u) if k else img
TEAR=[fr(b) for b in (3,5,7,8.5,10,11,12,12.75,13.5,14,14.5,14.8,15.05,15.25,15.4,15.5,15.58)]
def pan(i,n):
    img=near(grade(shot('n_pan',i),1.22),1+.10*(min(1,max(0,(i-55)/45))**2),.56,.52); img=img*min(1,(i+1)/4); return flash(img,(.0,.5,.9)[i-(n-3)] if i>=n-3 else 0,(1,.94,.8))
def swing(i,n):
    img=grade(shot('n_swing',i),1.25); img=flash(img,.8*np.exp(-i*.35),(1,.94,.8)); k=i-(n-9); return slide(near(img,1+.03*max(0,k)),int(6*max(0,k)**1.9)) if k>0 else img
PARTS=[(0,''),(1,'Long Tom'),(2,'Kickback'),(3,'Ejector Seat'),(4,'Both Barrels'),(5,'Brass Horn'),(6,'Long Tom'),(6.5,'Short Goodbye'),(7,'Kickback'),(7.5,'Spur'),(8,''),(8.5,'Brass Horn')]
def turn(i,n):
    b=i/B; at,name=[p for p in PARTS if fr(p[0])<=i][-1]; u=i-fr(at); M=muzzle('shotgun')[str(i)]
    r=np.exp(-(np.hypot((XX-W/2)/W*1.25,(YY-HH*.5)/HH*1.1)/.42)**2)[...,None]; hit=.55*np.exp(-u*.16) if at else 0
    for c in (10,10.5):
        if i>=fr(c): hit=max(hit,.45*np.exp(-(i-fr(c))*.2))
    img=(np.array([.085,.018,.030])*(1-r)+np.array([.40,.075,.060])*r*(1+hit)).astype(np.float32)*(.86+.24*PAPER[...,None])
    if b>10.5: img=img*(1-.55*min(1,(b-10.5)/1.4))
    img=over(img,f'two/turn/shotgun_{i:04d}.png',INK,1,1.1); img=corner(img,name,u)
    img=bloom(img,.25,.75,10); k=i-(n-4)
    if k>=0: img=star(img,.5,.49,(260,620,1500,3200)[k],1,k+2,15); img=flash(img,(0,.15,.5,.95)[k],(1,.93,.72))
    if i<8: img=slide(img,int(6*(8-i)**1.9))
    return img
@lru_cache(2)
def muzzle(w): return json.load(open(f'two/turn/{w}_muzzle.json'))
def take(name,hits,word,start,last,fwd,zoom=(1.10,.56,.5),speed=1.0,back_to=0,folder='two/words/c_'):
    """One gun in the same second. Then this very picture is torn off, and under it time runs back."""
    def at(i): return near(grade(shot(name,i),1.24),*zoom)
    def scene(i): 
        img=at(min(i*speed,fwd-1))
        for h in hits:
            if 0<=i-h<4: img=flash(img,(.42,.18,.08,.03)[i-h]); img=near(img,1+.05*(1-(i-h)/4)**2)
        if back_to: img=flash(img,.95*math.exp(-i*.33),(1,.93,.72))
        return named(img,folder+word,i-start,last) if word else img
    def make(i,n):
        t=i-(n-12)
        if t<0: return scene(i)
        back=at(back_to+(fwd-1-back_to)*max(0,1-(t+1)/12)**1.15); back=slide(back,14); g=back@np.array([.3,.59,.11],np.float32); back=g[...,None]*np.array([1.05,.92,.78],np.float32)*.55+back*.45
        return peel(back,scene(n-13),4+t)
    make.scene=scene; make.at=at; return make
def rev(i,n):
    img=near(grade(shot('n_rev',i),1.24),1.10,.56,.5)
    for h in (22,40,62):
        if 0<=i-h<4: img=flash(img,(.42,.18,.08,.03)[i-h])
    k=i-(n-9); return slide(img,int(6*max(0,k)**1.9)) if k>0 else img
P=[(NIGHT*1.5,BLOOD),(BLOOD,NIGHT),(BONE,GOLD),(PLUM,NIGHT*1.4),(TEAL,NIGHT),(GOLD,BLOOD),(NIGHT*1.4,PLUM),(BLOOD*.9,BLOOD*.45)]
STEP=[fr(b) for b in (0,1,2,2.5,3,3.5,4,4.5)]; SHOTS=[fr(b) for b in (5,5.5,6,6.5,7,7.5)]
CUT=[('f_noon',32),('f_whip',24),('f_drop',90),('f_tails',56),('f_burn',8),('f_whip2',14)]
@lru_cache(12)
def name_(i,k=70):
    im=Image.open(f'slam/v{i}_0070.png' if i<7 else f'two/words/c_rev7_{k:04d}.png'); x0,y0,x1,y1=(Image.open(f'slam/v{i}_0070.png')).getbbox(); im=im.crop((x0,y0,x1,y1)); tall=min(720 if i!=7 else 800,int((y1-y0)*1.45)); q=Image.new('RGBA',(W,HH)); q.paste(im.resize((1780,tall),Image.LANCZOS),((W-1780)//2,max(24,390-tall//2))); return (np.asarray(q)).copy()
def revolver(i,n):
    s=[k for k,t in enumerate(SHOTS) if t<=i]
    if s and i-SHOTS[s[-1]]>=4:
        c,a=CUT[s[-1]]; k=i-SHOTS[s[-1]]-4; img=grade(shot(c,a+k),1.18); return flash(near(img,1+.06*max(0,1-k/6)),(.35,.12)[k] if k<2 else 0)
    j=[k for k,t in enumerate(STEP) if t<=i][-1]; u=i-STEP[j]; q=name_(j,min(68,6+2*(u//2)) if j==7 else 70).astype(np.float32)/255
    z=1+.30*max(0,1-u/4)**2; 
    if z>1.004: im=Image.fromarray((q*255).astype('u1')); w,h=W/z,HH/z; q=np.asarray(im.resize((W,HH),Image.BILINEAR,box=((W-w)/2,(HH-h)/2,(W+w)/2,(HH+h)/2)),np.float32)/255
    bg=rays(P[j][0]*.62,P[j][1]*.50,j*1.3+i*.010).astype(np.float32); bg=lay(bg,q,0,.5,16,18)
    g=load(f'two/turn/revolver_{i:04d}.png'); o=np.zeros_like(g); dx,dy=40,120; o[dy:,dx:]=g[:HH-dy,:W-dx]; a=o[...,3:]; sh=np.zeros_like(a[...,0]); sh[36:,:-30]=a[:-36,30:,0]; bg=bg*(1-.62*sh)[...,None]; img=bg*(1-a)+np.clip(o[...,:3]*1.1,0,1)*a
    if s: x,y=muzzle('revolver')[str(i)][:2]; k=i-SHOTS[s[-1]]; img=star(img,x+dx/W+.01,y+dy/HH,(330,420,240,120)[k],(1,1,.8,.5)[k],i,11); img=flash(img,(.35,.2,.05,0)[k])
    img=shake(bloom(img,.22,.78,10),.8,u if not s else i-SHOTS[s[-1]]); return slide(img,int(6*(8-i)**1.9)) if i<8 else img
def dance(i,n): return named(near(grade(shot('o4',i),1.12),1+.05*max(0,1-i/9)**2),'two/words/c_dance',i+6,61,.35)
def plain(name,start,hits=(),lift=1.12):
    def make(i,n):
        img=near(grade(shot(name,start+i),lift),1+.06*max(0,1-i/8)**2)
        for h in hits:
            if 0<=i-h<3: img=flash(img,(.4,.18,.06)[i-h])
        return img
    return make
def king(i,n):
    img=grade(shot('n_king',i),1.42); return named(img,'two/words/c_king',i-fr(1.5)+6,99,.25) if i>=fr(1.5)-6 else img
def black(i,n): return np.zeros((HH,W,3),np.float32)
def candle(i,n):
    """Out: it burns, somebody blows, smoke."""
    j=130+i; k=j-j%2; q=fl('out').get(str(k),[.5,.80,.45,1,.5,0]); hot,w=q[3],q[4]; r=np.hypot(XX-q[0]*W,(YY-q[1]*HH)*1.1)/HH
    img=np.array([.020,.012,.030],np.float32)+(np.exp(-(r/.42)**1.5)*(.8+.4*w)*hot)[...,None]*np.array([.17,.060,.018],np.float32)*(.7+.6*PAPER[...,None])
    img=over(img,H+f'rend/out_{k:04d}.png'); img=flame(img,q,(fr(80)+j)/60); img=smoke(img,q,j,hot); return bloom(img,.45,.55,18)*min(1,(i+1)/7)*min(1,max(0,(n-i)/9))
def match(i,n):
    """The match comes in from below. Its flame is drawn like the candle's: the white one of the 3D scene goes."""
    f=90-n+i; s=min(1,max(0,(f-34)/16)); src=load(f'two/wall/match_{f:04d}.png')[...,:3].copy(); far=2.45; d=far-.30; z=50/36/d; px=int((.5+.46*z)*W); q=(f-90)/60
    white=src.min(-1)>.93; m=white&(YY>.76*HH)&(XX>px+(45 if f>=34 else -400)) if f<66 else np.zeros_like(white)
    if m.sum()>60:
        ys,xs=np.nonzero(m); tip=ys.min(); x=xs[ys<tip+12].mean(); k=np.clip(gaussian_filter(m.astype(np.float32),8)*8,0,1)[...,None]; src=src*(1-k)+np.roll(src,int(.08*W),1)*k
    # The candle's flame while it's still too low for lit() to find it.
    young=30<=f<48 and src[int(.945*HH)-2:int(.945*HH)+3,px-2:px+3].min()<=.93
    if young: c=white&(YY>.76*HH)&(np.abs(XX-px)<=46); k=np.clip(gaussian_filter(c.astype(np.float32),8)*8,0,1)[...,None]; src=src*(1-k)+np.roll(src,int(.05*W),1)*k
    h=s*s*(3-2*s); img=lit(src,far,h,q)
    if young: img=flame(img,[px/W,1.016,.57,h,.5,0],q,.55)
    if m.sum()>60: w=.5+.3*math.sin(q*13); img=bloom(flame(img,[x/W,(tip+300)/HH,.56,1,w,.08*math.sin(q*7)],q*1.3,.9).astype(np.float32),.25,.7,16)
    return img
G=dict(kick=take('n_kick',(51,),'kick',49,65,92,back_to=26,folder='slam/c_'),horn=take('n_horn',(25,),'horn',23,61,66),short=take('n_short',(25,),'short',23,61,66),whip=take('n_whip',(16,),'tails',18,61,78,speed=1.15))
def after(prev,make):
    """The first pictures still have the torn page of the last gun over them."""
    def f(i,n):
        img=make(i,n)
        if i<3: b,p=[(c[1]-c[0],c[2]) for c in C if c[2] is prev or getattr(c[2],'made',None) is prev][0]; m=fr(C_AT[prev][1])-fr(C_AT[prev][0]); return peel(img,prev.scene(m-13),16) if i==0 else img
        return img
    f.made=make; return f
C=[(0,16,wall),(16,20,pan),(20,28,swing),(28,40,turn),(40,44,G['kick']),(44,47,after(G['kick'],G['horn'])),(47,50,after(G['horn'],G['short'])),(50,53,after(G['short'],G['whip'])),(53,56,after(G['whip'],rev)),(56,64,revolver),
(64,66,dance),(66,68,plain('f_burn',0,(0,))),(68,69,plain('f_whip2',0,(5,))),(69,70,plain('f_merry',38,(0,))),(70,71,plain('f_kick2',40,(0,))),(71,71.5,plain('f_noon2',8,(0,))),(71.5,72,plain('f_tails',62,(0,))),(72,76,king),(76,76.8,black),(76.8,80.65,candle),(80.65,84,match)]
C_AT={getattr(m,'made',m):(a,b) for a,b,m in C}
def picture(f):
    for a,b,m in C:
        if fr(a)<=f<fr(b): return finish(np.asarray(m(f-fr(a),fr(b)-fr(a)),np.float32),f)
def piece(q):
    a,b=q; p=subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s','1920x1080','-r','60','-i','-','-c:v','libx264','-preset','veryfast','-crf','8','-pix_fmt','yuv420p','-color_primaries','bt709','-color_trc','bt709','-colorspace','bt709','-vf','scale=out_color_matrix=bt709',f'two/cuts/{a:04d}.mp4'],stdin=subprocess.PIPE)
    for f in range(a,b): p.stdin.write(picture(f).tobytes())
    p.stdin.close(); p.wait(); return a
def small(f):
    try: return f,Image.fromarray(picture(f)).resize((384,216),Image.LANCZOS)
    except FileNotFoundError: return f,Image.new('RGB',(384,216),(60,60,60))
if __name__=='__main__':
    w=sys.argv[1]; os.makedirs('two/cuts',exist_ok=True); os.makedirs('two/look',exist_ok=True)
    if w=='still': [Image.fromarray(picture(fr(float(b)))).save(f'two/look/{float(b):06.2f}.png') for b in sys.argv[2:]]
    elif w=='sheet':
        a,b,s=map(float,sys.argv[2:5]); L=[]; x=a
        while x<b: L.append(fr(x)); x+=s
        with ProcessPoolExecutor(5) as ex: Q=list(ex.map(small,L))
        o=Image.new('RGB',(1920,216*(-(-len(Q)//5)))); [o.paste(q,(k%5*384,k//5*216)) for k,(f,q) in enumerate(Q)]; o.save(sys.argv[5])
    else:
        b0,b1=(fr(float(sys.argv[2])),fr(float(sys.argv[3]))) if len(sys.argv)>3 else (0,fr(84)); L=[(a,min(a+30,fr(84))) for a in range(0,fr(84),30) if a+30>b0 and a<b1]
        with ProcessPoolExecutor(5) as ex:
            for a in ex.map(piece,L): print(a,flush=True)
        open('two/cuts.txt','w').write(''.join(f"file 'cuts/{a:04d}.mp4'\n" for a in range(0,fr(84),30))); subprocess.run(['ffmpeg','-v','error','-y','-f','concat','-safe','0','-i','two/cuts.txt','-c','copy','two/silent.mp4'],check=True)
