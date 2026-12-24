"""Clips for João to hear before anything is in the game: three songs, one song in five places, the same sounds in
five places, a night in a minute, and how the two new songs grow (7 and 8), what goes on after a fight (9), the two whole songs (10 fast, 12 heavy), and
one that grows towards the boss (11). Reads the layers saved with STEMS=dir (see music.py) and writes mp3 files to
~/.cache/fps-songs/examples. ONLY="4 5" makes just those.
"""
import sys, os, subprocess
sys.argv = ["x", os.path.expanduser("~/.cache/fps-sound-work/src")]
sys.path.insert(0, os.path.expanduser("~/.cache/fps-nights/tools/sounds"))
os.environ.pop("SONG", None)
import numpy as np
src = open(os.path.expanduser("~/.cache/fps-nights/tools/sounds/music.py")).read()
# only the helpers of the band, not the band itself
from base import *
import math
def cut(name):
    i = src.index("def %s(" % name); j = src.find("\n\n\n", i); exec(src[i:j], globals())
STEP=4725; BAR=STEP*16; WHOLE=48*BAR
for n in "shape around follow press level ceiling".split(): cut(n)
H=os.path.expanduser("~/.cache/"); DATA=H+"fps-nights/data/sounds/"
OUTD=H+"fps-songs/examples/"
def stem(song,l):
    p=H+"fps-songs/stems/band_%s_%s.npy"%(song,l)
    if not song or not os.path.exists(p): p=H+"fps-sound-work/stems/band_%s.npy"%l
    return np.load(p).astype(float)
def snd(n,db=0):
    o=subprocess.run(["ffmpeg","-v","error","-i",DATA+n+".ogg","-ac","2","-ar",str(R),"-f","f32le","-"],capture_output=True,check=True).stdout
    return np.frombuffer(o,np.float32).reshape(-1,2).T.astype(float)*10**(db/20)
def bed(n,long,want):
    a=snd(n); a=np.tile(a,(1,int(long*R/a.shape[1])+2))[:,:int(long*R)]
    return level(a,want)
def add(o,a,at,db=0):
    i=int(at*R); a=np.atleast_2d(a); a=a if len(a)==2 else np.stack([a[0],a[0]])
    k=min(a.shape[1],o.shape[1]-i); o[:,i:i+k]+=a[:,:k]*10**(db/20)
def curve(n,*pts):
    return np.interp(np.arange(n)/BAR,[p[0] for p in pts],[p[1] for p in pts])
def fade(a,i=.05,o=1.2):
    a=a.copy(); n,m=int(i*R),int(o*R); a[:,:n]*=np.linspace(0,1,n); a[:,-m:]*=np.linspace(1,0,m)**1.5; return a
def out(name,a,want=-16):
    a=ceiling(level(a,want),0.9); 
    subprocess.run(["ffmpeg","-y","-v","error","-f","f32le","-ar",str(R),"-ac","2","-i","-","-c:a","libmp3lame","-b:a","192k",OUTD+name+".mp3"],input=a.T.astype(np.float32).tobytes(),check=True)
    e=[lufs(a[:,i:i+3*R]) for i in range(0,a.shape[1]-3*R+1,3*R)]
    print(name,"%.1fs"%(a.shape[1]/R),"lufs %.1f top %.2f"%(lufs(a),np.abs(a).max())," ".join("%.0f"%x for x in e),flush=True)
FIGHT=dict(pulse=.7,street=.3,drums=1,bass=1,guitars=1,heat=1,flow=.5,near=.4)
def fight(song,g=FIGHT): return sum(stem(song,l)*v for l,v in g.items())
WANT=sys.argv and os.environ.get("ONLY","1 2 3 4 5 6 7 8 9 10 11 12").split()
def of(x,a,b): return x[:,int(a*BAR):int(b*BAR)]

def grow(song,name):
    a,b=12,34  # both have a beginning first
    n=(b-a)*BAR; o=np.zeros((2,n))
    # calm, then people come, then hot, then everything
    G=dict(pulse=[(0,1),(2,.7),(22,.7)],street=[(0,1),(1.8,1),(2,.3),(22,.3)],
      bass=[(0,0),(1.9,0),(2,1),(22,1)],drums=[(0,0),(1,0),(1.05,.45),(1.95,.45),(2,1),(22,1)],
      guitars=[(0,0),(1.95,0),(2,1),(22,1)],heat=[(0,0),(3.95,0),(4,1),(22,1)],flow=[(0,0),(12,0),(13,.6),(22,.6)])
    for l,p in G.items(): o+=of(stem(song,l),a,b)*curve(n,*p)
    print({s:round(x*BAR/R,1) for s,x in dict(calm=0,fight=2,hot=4,wide=12,stop=11.4).items()})
    out(name,fade(o,.3,2.5),-15)
def fights():
    """Two fights and what stays after them, with the numbers of [[band.rest]] and a new song for the second one."""
    f=dict(pulse=.7,street=.3,drums=1,bass=1,guitars=.8,heat=1,flow=.3)
    parts=[("stomp",f,16,4),("stomp",dict(pulse=.8,street=.5,bass=.9),20,3),("chase",f,8,4),("chase",dict(pulse=.8,street=.3,heat=.55),12,4),("chase",f,16,4),("chase",dict(pulse=.8,street=.3,flow=.8),20,3)]
    o=np.concatenate([of(fight(s,g),a,a+n) for s,g,a,n in parts],1); x=0; at=[]
    for k,(s,g,a,n) in enumerate(parts):
        at.append(round(x*BAR/R,1)); add(o,snd("cleared") if k%2 else snd("door") if k==2 else o[:,:1]*0,x*BAR/R,-6); x+=n
    print("fight, rest, fight, ...",at); out("9_two_fights",fade(o,.05,2.5),-16)
if "9" in WANT: fights()
def whole():
    """The fast song from the first note to the last, as a band would play it."""
    n=stem("chase","pulse").shape[1]; o=np.zeros((2,n))
    G=dict(pulse=[(0,1),(8,.8),(40,.8),(41,1),(47,1),(48,.6),(81,.6)],street=[(0,1),(4,.7),(8,.2),(40,.2),(41,.9),(47,.9),(48,.1),(81,.2)],
      drums=[(0,.7),(7,.85),(8,.9),(23.9,.9),(24,1),(39.9,1),(40.1,.65),(44,.65),(47.9,.95),(48,1),(55.9,1),(56,.7),(59.9,1),(60,1.1),(81,1.1)],bass=[(0,.7),(4,.8),(8,.85),(24,.95),(40,.7),(47,.7),(48,1),(56,.8),(60,1.05),(81,1.05)],guitars=[(0,.9),(8,.95),(16,.8),(23.9,.8),(24,1),(40,.7),(47,.7),(48,.85),(56,.7),(59.9,.95),(60,1.1),(81,1.1)],heat=[(0,.8),(8,.7),(16,.9),(24,1),(40,.7),(47,.7),(48,1.1),(56,.7),(59.9,1),(60,1.15),(81,1.15)],
      flow=[(0,0),(24,0),(25,.35),(39,.35),(40,0),(59,0),(60,.65),(76,.65),(77,.3),(81,.3)],near=[(0,0),(39,0),(41,.5),(47,.5),(48,0),(56,0),(59.5,.9),(60,0),(81,0)])
    for l,p in G.items(): o+=stem("chase",l)*curve(n,*p)
    print({s:round(x*BAR/R,1) for s,x in dict(begin=0,kick=2,all=4,riff=8,tune=16,chorus=24,street=40,solo=48,climb=56,chorus2=60,end=76,last=79).items()})
    out("10_whole_song",o,-15)
def bigger():
    """One song on its way to the boss: the same fight in the first rooms, in the middle, just before, and the boss itself."""
    base=dict(pulse=.7,street=.3,drums=1,bass=1,guitars=1,heat=1,flow=.3)
    parts=[(dict(base,heat=.35,guitars=.85),4,12),(dict(base,heat=.75),16,22),(base,24,30),(dict(base,flow=.6),56,68),(base,78,81)]
    print([round(sum(b-a for _,a,b in parts[:i])*BAR/R,1) for i in range(len(parts))])
    out("11_towards_the_boss",np.concatenate([of(fight("chase",g),a,b) for g,a,b in parts],1),-15)
def heavy():
    """The heavy song from the first note to the last."""
    n=stem("stomp","pulse").shape[1]; o=np.zeros((2,n))
    G=dict(pulse=[(0,.7),(8,.7),(48,.8),(56,.6),(83,.6)],street=[(0,1),(7,.9),(8,.25),(47,.25),(48.2,1),(55,1),(56,.2),(83,.2)],
      drums=[(0,.9),(7.9,.9),(8,1),(16,.9),(23.9,.9),(24,1),(40,.95),(47.9,1),(48.1,.6),(54,.7),(55.9,1),(56,.95),(64,.9),(71.9,1.05),(72,1.1),(83,1.1)],
      bass=[(0,.8),(8,1),(16,.85),(24,.95),(40,.95),(48,.7),(55,.8),(56,.9),(71.9,1),(72,1.05),(83,1.05)],
      guitars=[(0,.8),(8,1),(15.9,.95),(16,.7),(23.9,.75),(24,.9),(39.9,.95),(40,.75),(47.9,.8),(48,.7),(55.9,.8),(56,.8),(64,.75),(71.9,.95),(72,1),(83,1.05)],
      heat=[(0,1),(8,1),(72,1.1),(83,1.1)],
      flow=[(0,0),(31,0),(32,.35),(39.5,.35),(40,0),(71.5,0),(72,.6),(80,.6),(80.5,.3),(83,.3)],near=[(0,0),(48,0),(50,.4),(55.5,.6),(56,0),(68,0),(71.6,.8),(72,0),(83,0)])
    for l,p in G.items(): o+=stem("stomp",l)*curve(n,*p)
    print({s:round(x*BAR/R,1) for s,x in dict(haze=0,riff=8,tune=16,wide=24,seven=40,street=48,tune2=56,duel=64,top=72,end=80).items()})
    out("12_heavy_whole",o,-15)
if "10" in WANT: whole()
if "12" in WANT: heavy()
if "11" in WANT: bigger()
if "7" in WANT: grow("stomp","7_stomp")
if "8" in WANT: grow("chase","8_chase")

for i,(s,n) in enumerate([("","song_now"),("stomp","song_stomp"),("chase","song_chase")]):
    if str(i+1) in WANT: out("%d_%s"%(i+1,n), fade(of(fight(s),16,33)),-15)

if "4" in WANT:
    song=of(fight("stomp"),16,40); N=song.shape[1]; L=N/R
    def wet(a,name,long,dark,w,**k): return around(a,name,long,dark,w,**k)
    street=song+wet(song,"street",.7,3200,-13)
    shed=shape(song,(60,3),(200,3),(700,1),(3000,-3),(9000,-9))*.75+wet(song,"shed",.32,2200,-4,first=.004,low=120)
    roof=shape(song,(40,-22),(150,-14),(400,-5),(1200,0),(4000,-4),(12000,-14))*.55+wet(song,"roof",1.7,2600,-13,first=.09)
    under=shape(song,(40,5),(150,4),(350,-6),(800,-22),(3000,-44))*1.1
    # the ash: a worn tape, slower and lower, with fewer players
    few=of(sum(stem("stomp",l)*v for l,v in dict(pulse=.8,street=.5,bass=.6,heat=.35).items()),32,40)
    t=np.arange(int(few.shape[1]/.84)); pos=t*.84+ (math.sin(1)*0+np.sin(t/R*TAU*.55)*90+np.sin(t/R*TAU*3.1)*7)
    ash=np.stack([np.interp(np.clip(pos,0,few.shape[1]-1),np.arange(few.shape[1]),c) for c in few])
    ash=shape(ash,(60,-6),(250,0),(1800,0),(3500,-10),(9000,-30))
    ash=(ash+wet(ash,"ash",2.6,1500,-10))[:,:int(6*BAR)]
    ash=level(ash,-19.5); sec=[(level(street,-17),0,5),(level(shed,-16.5),5,10),(level(roof,-19.5),10,14),(level(under,-18.5),14,18)]
    o=np.zeros((2,18*BAR+ash.shape[1])); T=o.shape[1]; x=.25   # quarter bar to cross over
    def gate(a,b): return curve(T,(a-x,0),(a,1),(b-x,1),(b,0)) if a else curve(T,(0,1),(b-x,1),(b,0))
    for a,b0,b1 in sec:
        a=a[:,:18*BAR]; o[:,:a.shape[1]]+=a*gate(b0,b1)[:a.shape[1]]
    o[:,int(18*BAR):]+=fade(ash,.3,.5)
    TL=T/R
    o+=bed("night",TL,-37)*gate(0,5)+bed("rain",TL,-31)*gate(5,10)*1.0+bed("wind",TL,-26)*gate(10,14)+bed("wind",TL,-27)*gate(18,18+ash.shape[1]/BAR+1)
    w=rec("loop_water_01.ogg",trim=False); w=np.tile(w,int(TL*R/len(w))+1)[:T]; o+=level(np.stack([w,w]),-34)*gate(14,18)
    add(o,snd("splash_1"),14*BAR/R-.2,-3)
    print("places at",[round(b*BAR/R,1) for b in (0,5,10,14,18)])
    out("4_places",fade(o,.05,2),-16)

if "5" in WANT:
    one=snd
    def steps(kind,o,at):
        for i in range(4):
            n={"stone":["Fantozzi-StoneL1.flac","Fantozzi-StoneR1.flac","Fantozzi-StoneL2.flac","Fantozzi-StoneR2.flac"],
               "sand":["Fantozzi-SandL1.flac","Fantozzi-SandR1.flac","Fantozzi-SandL2.flac","Fantozzi-SandR2.flac"],
               "wood":["wooden_02.ogg","bfh1_wood_hit_01.ogg","wooden_02.ogg","bfh1_wood_hit_02.ogg"],
               "water":["splash_03.ogg","splash_05.ogg","splash_06.ogg","splash_08.ogg"]}[kind][i]
            a=rec(n,0,.4); a=fall(a,9)
            if kind=="wood": a=band(fall(a,14),70,1800)
            a=np.stack([a,a])
            add(o,a*10**((-27-loud(a))/20),at+i*.24)
    LEN=6.2
    def scene(kind):
        o=np.zeros((2,int(LEN*R))); steps(kind,o,.15)
        add(o,one("jump_1"),1.15,-2); add(o,one("land_1"),1.75,2)
        if kind!="stone": steps(kind,s:=np.zeros((2,int(LEN*R))),1.75); o[:,int(1.7*R):int(1.98*R)]+=s[:,int(1.7*R):int(1.98*R)]*1.8
        add(o,one("whip_1"),2.15); add(o,one("snap_1"),2.27); add(o,one("kill_1"),2.32,-1)
        add(o,one("shot_1"),3.25); add(o,one("clang"),4.1); return o
    def r(a,name,long,dark,wet,**k): return around(a,name,long,dark,wet,**k)
    P=[]
    a=scene("stone"); P.append((a+r(a,"sq",.8,3800,-9)+bed("night",LEN,-42),"street"))
    a=scene("wood"); P.append((shape(a,(60,2),(300,2),(3000,-2),(9000,-8))*.8+r(a,"shed",.35,2400,-2,first=.004,low=110),"shed"))
    a=scene("stone"); P.append((shape(a,(60,-5),(300,-1),(5000,0),(12000,-3))*.8+r(a,"far",2.0,2400,-14,first=.16)+bed("wind",LEN,-31),"roof"))
    a=scene("water"); P.append((shape(a,(60,3),(300,1),(1000,-5),(4000,-16),(9000,-28))+r(a,"wet",1.3,1300,-5,first=.01)+bed("rain",LEN,-38),"water"))
    a=scene("sand"); P.append((shape(a,(60,-2),(400,0),(2500,-4),(8000,-16))*.8+bed("wind",LEN,-33),"ash"))
    o=np.concatenate([fade(p,.02,.35) for p,_ in P],1)
    print("scenes at",[round(i*LEN,1) for i in range(5)])
    out("5_same_sounds",o,-17)

if "6" in WANT:
    B=36; n=B*BAR; o=np.zeros((2,n))
    G=dict(
      street=[(0,.9),(6,.9),(7,.3),(23,.3),(24,0),(28,0),(29,.4),(36,.4)],
      pulse=[(0,.4),(4,.6),(23,.7),(23.5,1),(24,0),(28,0),(28.05,.8),(36,.8)],
      drums=[(0,0),(4,0),(5,.7),(8,1),(18,1),(19,.55),(23,.55),(24,0),(28,0),(28.02,1),(36,1)],
      bass=[(0,0),(6,0),(7,1),(23,1),(24,0),(28,0),(28.02,1),(36,1)],
      guitars=[(0,0),(8,0),(9,1),(18,1),(19,.15),(23,.15),(24,0),(28,0),(28.02,1),(36,1)],
      heat=[(0,0),(11.8,0),(12.2,1),(18,1),(18.5,0),(28,0),(28.02,1),(36,1)],
      flow=[(0,0),(13,0),(14,.7),(18,.7),(18.5,0),(29,0),(30,.7),(36,.7)],
      near=[(0,0),(9,0),(11,.6),(18,.6),(19,.2),(23,.2),(24,0),(36,0)])
    for l,p in G.items():
        s=stem("stomp",l); s=np.concatenate([s[:,8*BAR:],s],1)[:,:n]; o+=s*curve(n,*p)
    dull=shape(o,(40,-14),(200,-6),(300,0),(1800,0),(2600,-8),(7000,-30))
    k=curve(n,(0,0),(18,0),(18.5,1),(24,1),(24.1,0),(36,0)); o=o*(1-k)+dull*k
    o=level(o,-16); L=n/R
    o+=bed("night",L,-34)*curve(n,(0,1),(7,.7),(9,.2),(23,.2),(24,1),(28,1),(28.5,.2),(36,.2))
    o+=bed("wind",L,-30)*curve(n,(0,.2),(23,.2),(24,1),(27.8,1),(28,0),(36,0))
    b=lambda x:x*BAR/R
    for i in range(10): add(o,snd("heart"),b(18.5+i*.5),-6)
    for x,nm,db in [(5,"door",-4),(9,"whip_1",-5),(9.05,"kill_1",-5),(10.5,"shot_1",-7),(10.55,"kill_3",-6),(12,"slam_1",-4),(14,"whip_2",-5),(14.05,"kill_5",-5),(16,"crit_1",-5),(18,"hurt_1",-3),(24,"silence",-3),(28,"drum_all",-3)]: add(o,snd(nm),b(x),db)
    print("night at",{s:round(b(x),1) for s,x in dict(calm=0,people=5,hot=12,candle=18,silence=24,back=28).items()})
    out("6_a_night",fade(o,.3,2.5),-16)
