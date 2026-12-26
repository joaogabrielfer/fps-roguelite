import json,math,os,subprocess,sys
import numpy as np
from functools import lru_cache
from PIL import Image,ImageDraw,ImageFont
from scipy.ndimage import gaussian_filter,zoom
H=os.path.expanduser('~/.cache/fps-teaser/'); W,HH=1920,1080
FONT=os.path.expanduser('~/.cache/fps-nights/data/fonts/Sancreek.ttf')
B=60*60/140
fr=lambda b: round(b*B)
def hexa(h): return np.array([int(h[i:i+2],16) for i in(1,3,5)],np.float32)/255
INK,NIGHT,BLOOD,GOLD,BONE,TEAL,PLUM=map(hexa,('#140b10','#1b1030','#b01f1a','#eda21f','#f1e2bd','#1c7f77','#5a2060'))
YY,XX=np.mgrid[0:HH,0:W].astype(np.float32)
_r=np.random.default_rng(5)
def soft(h,w,cell,seed):
    r=np.random.default_rng(seed).random((h//cell+3,w//cell+3),np.float32); return zoom(r,cell,order=1)[:h,:w]
PAPER=(soft(HH,W,3,1)*.5+soft(HH,W,40,2)*.5+_r.random((HH,W),np.float32)*.35)/1.35   # 0..1, blotchy
ROUGH=soft(HH,W,5,3)
VIG=1-0.42*np.clip(((XX/W-.5)**2*1.5+(YY/HH-.5)**2*1.7)*1.9,0,1)
THETA=np.arctan2(YY-HH*.52,XX-W/2); RAD=np.hypot(YY-HH*.52,XX-W/2)
BAYER=np.array([[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]],np.float32)/16-.47
DOT=np.tile(np.kron(BAYER,np.ones((2,2),np.float32)),(HH//8+1,W//8+1))[:HH,:W]
GRAIN=[np.random.default_rng(i).normal(0,1,(HH,W)).astype(np.float32) for i in range(3)]

@lru_cache(64)
def word(text,wide,tall,seed=1):
    """Printed with wood type: (alpha, box). Rough edges and places the ink didn't reach."""
    f=ImageFont.truetype(FONT,400); l,t,r,b=f.getbbox(text)
    im=Image.new('L',(r-l+40,b-t+40),0); ImageDraw.Draw(im).text((20-l,20-t),text,font=f,fill=255)
    if not wide: wide=int((r-l)*tall/(b-t))
    im=im.resize((wide+40*wide//(r-l),tall+40*tall//(b-t)),Image.LANCZOS)
    a=np.asarray(im,np.float32)/255; h,w=a.shape
    n=soft(h+8,w+8,4,seed)[:h,:w]*.6+soft(h+8,w+8,9,seed+1)[:h,:w]*.4
    a=np.clip((gaussian_filter(a,1.6)-.5+(n-.5)*.34)*4.5+.5,0,1)
    worn=np.clip((soft(h+8,w+8,3,seed+2)[:h,:w]*.55+soft(h+60,w+60,50,seed+3)[:h,:w]*.45-.66)*12,0,1)
    return a*(1-.72*worn)

def put(img,a,cx,cy,col,k=1.0,scale=1.0):
    """Lays a word on the picture, around its middle."""
    if k<=0: return
    if abs(scale-1)>.004: a=np.asarray(Image.fromarray((a*255).astype('u1')).resize((max(1,int(a.shape[1]*scale)),max(1,int(a.shape[0]*scale))),Image.BILINEAR),np.float32)/255
    h,w=a.shape; x,y=int(cx-w/2),int(cy-h/2)
    x0,y0,x1,y1=max(x,0),max(y,0),min(x+w,W),min(y+h,HH)
    if x0>=x1 or y0>=y1: return
    m=(a[y0-y:y1-y,x0-x:x1-x]*k)[...,None]; img[y0:y1,x0:x1]=img[y0:y1,x0:x1]*(1-m)+col*m

def slam(n):  # how large, n pictures after it landed
    return 1+.30*max(0,1-n/4)**2

def bloom(img,much=.35,at=.62,r=14):
    s=img[::4,::4]; b=np.clip(s-at,0,None); b=gaussian_filter(b,(r,r,0),mode='nearest')+.6*gaussian_filter(b,(r/3,r/3,0),mode='nearest')
    b=np.asarray(np.stack([np.asarray(Image.fromarray(b[...,i]).resize((W,HH),Image.BILINEAR)) for i in range(3)],-1))
    return 1-(1-np.clip(img,0,1))*(1-np.clip(b*much*2,0,1))

def grade(img,lift=1.0):
    """The game, a bit brighter and with more bite, because a film is seen small."""
    x=np.clip(img,0,1)**(.80/lift); g=x@np.array([.3,.59,.11],np.float32); x=g[...,None]+(x-g[...,None])*1.14
    x=np.clip(x,0,1); x=x*.35+(x*x*(3-2*x))*.65
    return bloom(x*1.06,.30,.70)

def punch(img,s):
    """Closer by s."""
    if s<1.002: return img
    h,w=int(HH/s),int(W/s); y,x=(HH-h)//2,(W-w)//2
    return np.asarray(Image.fromarray((np.clip(img[y:y+h,x:x+w],0,1)*255).astype('u1')).resize((W,HH),Image.BICUBIC),np.float32)/255

def rays(a,b,turn,n=11):
    q=np.sin(THETA*n+turn)+(ROUGH-.5)*np.clip(260/(RAD+40),.05,.9)
    m=np.clip(q*np.clip(RAD/26,2,26)+.5,0,1)[...,None]
    return (a*(1-m)+b*m)*(.90+.16*PAPER[...,None])

def over(img,file,shadow=None,scale=1.0,light=1.0):
    im=Image.open(file)
    if scale>1.002:
        w,h=int(W/scale),int(HH/scale); im=im.crop(((W-w)//2,(HH-h)//2,(W+w)//2,(HH+h)//2)).resize((W,HH),Image.BICUBIC)
    q=np.asarray(im,np.float32)/255; a=q[...,3:]
    if shadow is not None:
        dx,dy=30,36; s=np.zeros_like(a); s[dy:,:-dx]=a[:-dy,dx:]
        s=np.clip((s[...,0]*.95+DOT*.0),0,1)[...,None]; img=img*(1-s*.62)+shadow*s*.62
    return img*(1-a)+np.clip(q[...,:3]*light,0,1)*a

def flame(img,q,t,glow=1.0):
    """A candle's flame, drawn: q = foot x, foot y, size, how hot, wave, how it leans."""
    x0,y0,u,hot,wave,lean=q[0]*W,q[1]*HH,q[2]*HH,*q[3:]
    if hot<.02: return img
    tall=.50*u*(.35+.65*hot)*(.9+.22*wave); wide=.066*u*(hot**.5)
    x1,x2,y1,y2=int(max(x0-tall,0)),int(min(x0+tall,W)),int(max(y0-tall*1.25,0)),int(min(y0+tall*.2,HH))
    X,Y=XX[y1:y2,x1:x2]-x0,y0-YY[y1:y2,x1:x2]
    v=Y/tall; sway=(-lean*v+.05*np.sin(v*5-t*9)*v+.03*np.sin(v*11-t*17)*v)*tall*.8
    p=np.where((v>0)&(v<1),np.clip(v,0,1)**.42*np.clip(1-v,0,1)**.85*1.75,0)
    d=np.abs(X-sway)/(wide*p+1e-3)
    out=np.clip((1-d)*2.6,0,1)*(v>0)*(v<1); core=np.clip((1-d*1.45)*2.0,0,1)*np.clip((v-.10)*7,0,1)*np.clip((.80-v)*4,0,1)
    base=np.clip((1-d)*1.6,0,1)*np.clip((.20-v)*6,0,1)
    c=out[...,None]*np.array([1.0,.45,.09],np.float32)*np.clip(1.15-.35*v,0,1)[...,None]+core[...,None]*np.array([.25,.50,.50],np.float32)-base[...,None]*np.array([.62,.22,-.25],np.float32)*.8
    img=img.copy(); s=img[y1:y2,x1:x2]; m=np.clip(out*1.1,0,1)[...,None]; img[y1:y2,x1:x2]=s*(1-m)+np.clip(c,0,1.2)*m
    r=np.hypot(XX-x0,(YY-(y0-tall*.4))*1.05)
    g=(np.exp(-(r/(tall*.55))**2)*.42+np.exp(-r/(tall*1.5))*.20)*hot*(.8+.35*wave)*glow
    return 1-(1-np.clip(img,0,1))*(1-np.clip(g[...,None]*np.array([1.0,.50,.16],np.float32),0,1))

def finish(img,f,dirt=1.0):
    x=np.clip(img,0,1)*VIG[...,None]
    n=GRAIN[(f//2)%3]; n=np.roll(n,(f//2*97)%HH,0)
    x=x+(n[...,None]*.020+DOT[...,None]*.030)*dirt*(.35+x)
    return (np.clip(x,0,1)*255+.5).astype('u1')

def clip(name,start,n):
    """Pictures of a clip, one after the other."""
    p=subprocess.Popen(['ffmpeg','-v','error','-i',H+f'clips/{name}.mp4','-vf',f'trim=start_frame={start}:end_frame={start+n}','-fps_mode','passthrough','-f','rawvideo','-pix_fmt','rgb24','-'],stdout=subprocess.PIPE)
    last=None
    for i in range(n):
        b=p.stdout.read(W*HH*3)
        if len(b)==W*HH*3: last=np.frombuffer(b,'u1').reshape(HH,W,3).astype(np.float32)/255
        yield last
    p.stdout.close(); p.wait()

S={s['name']:s for s in json.load(open(H+'shots.json'))}
def fl(name): 
    p=H+f'rend/{name}_flame.json'
    if os.path.exists(p): return json.load(open(p))
    return {}

# ---------- the kinds of cut. Each gives its pictures ----------
def dark(name,words):
    """By candlelight. Words: (beat, side, text, beat it goes)."""
    def make(b0,b1):
        s,e=S[name],S[name].get('every',1); F=fl(name); f0=fr(b0)
        for i in range(fr(b1)-f0):
            f=f0+i; b=f/B; k=i-i%e
            q=F.get(str(k),[.5,.80,.45,1,.5,0])
            hot=q[3]; w=q[4]
            r=np.hypot(XX-q[0]*W,(YY-q[1]*HH)*1.1)/HH
            img=np.array([.020,.012,.030],np.float32)+(np.exp(-(r/.42)**1.5)*(.8+.4*w)*hot)[...,None]*np.array([.17,.060,.018],np.float32)*(.7+.6*PAPER[...,None])
            for wb,side,text,off in words:
                if wb-1e-6<=b<off:
                    n=f-fr(wb); lines=text.split('/')
                    col=BONE*np.array([1,.93,.80],np.float32)*(.10+.90*min(1,hot*(.86+.22*w)))
                    for j,l in enumerate(lines):
                        a=word(l,0,128 if l[0].isupper() or any(c in l for c in 'bdfhkltpgy') else 92,len(l)); most=640 if name=='out' else 560; a=a if a.shape[1]<=most+40 else word(l,most-40,128,len(l))
                        put(img,a,W/2+side*(570 if name=='out' else 640),HH*.44+(j-(len(lines)-1)/2)*168,col,1,slam(n))
            img=over(img,H+f'rend/{name}_{k:04d}.png')
            img=flame(img,q,f/60)
            if name=='out': img=smoke(img,q,i,hot)
            yield bloom(img,.45,.55,18)
    return make

def smoke(img,q,i,hot):
    if hot>.5: return img
    t=(i-OUT_BLOW)/60
    if t<0: return img
    x0,y0=q[0]*W,q[1]*HH-14; up=np.clip((y0-YY)/HH,0,1)
    x=x0+np.sin(up*9-t*2.2)*up*150+np.sin(up*21-t*3.1)*up*46+up*60
    wide=5+up*95; lead=np.clip((t*.42-up)*9,0,1)*(YY<y0)
    a=np.exp(-((XX-x)/wide)**2)*lead*np.clip(1-up*1.5,0,1)*.24*np.clip(1.2-t*.40,0,1)
    return img+a[...,None]*np.array([.62,.60,.72],np.float32)
OUT_BLOW=round(60*3.05)

def play(name,start,words=(),lift=1.0,flash=(),zoomed=.05,tuned=None):
    """The game itself."""
    def make(b0,b1):
        f0=fr(b0); n=fr(b1)-f0
        for i,img in enumerate(clip(name,start,n)):
            img=grade(img,lift); s=1+zoomed*max(0,1-i/9)**2
            for z in flash:
                k=i-round(z*B)
                if 0<=k<8: s+=.05*(1-k/8)**2
            img=punch(img,s)
            for z in flash:
                k=i-round(z*B)
                if 0<=k<3: img=1-(1-np.clip(img,0,1))*(1-np.array([1,.86,.55],np.float32)*(.42,.18,.06)[k])
            texts(img,words,f0+i)
            yield img
    return make

def texts(img,words,f):
    """(beat, text, height, y, colour, beat it goes): across the whole picture, with its shadow."""
    for wb,text,tall,y,col,off in words:
        if fr(wb)<=f<fr(off):
            n=f-fr(wb); a=word(text,0,tall,len(text)*3+1); a=a if a.shape[1]<W-120 else word(text,W-160,tall,len(text)*3+1)
            put(img,a,W/2+9,HH*y+10,INK,.85,slam(n)); put(img,a,W/2,HH*y,col,1,slam(n))

def duo(img,dark_,light):
    """The game printed in two colours."""
    g=np.clip(img@np.array([.34,.52,.14],np.float32),0,1)**.62
    m=np.clip((g-.40+DOT*.42+(ROUGH-.5)*.10)*5+.5,0,1)[...,None]
    return (dark_*(1-m)+light*m)*(.92+.14*PAPER[...,None])

def gun(name,text,paper,ink,type_,back=None,start=0,turn=0.0,tall=740,pop=.07,wide=1780,land=0,y=.5):
    """A weapon in the middle, and its new part's name behind it as large as it gets."""
    def make(b0,b1):
        f0=fr(b0); n=fr(b1)-f0; C=clip(back,start,n) if back else None
        a=word(text,wide,tall,len(text)) if text else None
        for i in range(n):
            if C: 
                img=duo(next(C),ink,paper)
            else: img=rays(paper,ink,turn+(f0+i)*.012)
            if a is not None and i>=round(land*B):
                k=i-round(land*B); put(img,a,W/2+12,HH*y+13,INK,.55,slam(k)); put(img,a,W/2,HH*y,type_,1,slam(k))
            s=1+pop*max(0,1-i/6)**2
            img=over(img,H+f'rend/{name}_{i:04d}.png',INK,s,1.06)
            if i<2: img=1-(1-np.clip(img,0,1))*(1-(.40,.14)[i]*np.ones(3,np.float32))
            yield bloom(img,.22,.78,10)
    return make

def low(c,k=.72): return c*k
