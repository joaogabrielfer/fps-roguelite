"""Scenes acted for the film. Everything is the real game: only what the hands do is written here."""
from drive import Game; import json,math,os,subprocess,copy,sys
H=os.path.expanduser('~/.cache/fps-teaser/'); R=os.path.expanduser('~/.cache/fps-nights/')
dist=lambda p,e: math.hypot(p[0]-e['at'][0],p[2]-e['at'][2])
class Scene:
    def __init__(s,m,weapon='shotgun',give=(),seed=5):
        s.g=Game(map='bandstand',seed=seed,weapon=weapon,run=True,give=list(give)); s.cmd(visit=m); s.yaw=s.pitch=0.0; s.hold(1.15); s.o=s.g.see()
    def cmd(s,**k): s.g.act({"do":"command","command":k}); s.o=s.g.see()
    def hold(s,t,x=0,z=0,b=(),yaw=None,pitch=None):
        if yaw is not None: s.yaw=yaw
        if pitch is not None: s.pitch=pitch
        r=s.g.act({"seconds":t,"x":x,"z":z,"hold":list(b),"yaw":s.yaw,"pitch":s.pitch}); s.ev=r.get('events',[]); s.o=s.g.see(); return s.o
    def tick(s,**k): return s.hold(1/120,**k)
    @property
    def t(s): return s.o['time']
    @property
    def me(s): return s.o['player']['at']
    def near(s,kind=None): return sorted((e for e in s.o['enemies'] if kind in(None,e['kind'])),key=lambda e:dist(s.me,e))
    def aim(s,e,k=.12,up=1.1,eye=1.6):
        """Turns a part of the way to somebody."""
        p=s.me; want=math.degrees(math.atan2(-(e['at'][0]-p[0]),-(e['at'][2]-p[2]))); tilt=math.degrees(math.atan2(e['at'][1]+up-p[1]-eye,dist(p,e)))
        s.yaw+=((want-s.yaw+180)%360-180)*k; s.pitch+=(tilt-s.pitch)*k
    def go(s,x,z,near=.8,yaw=None,b=(),most=8):
        """Walks there. With yaw it keeps looking that way."""
        t0=s.t
        while math.hypot(s.me[0]-x,s.me[2]-z)>near and s.t-t0<most:
            a=math.degrees(math.atan2(-(x-s.me[0]),-(z-s.me[2]))); look=a if yaw is None else yaw; d=math.radians(a-look)
            s.hold(1/60,x=-math.sin(d),z=math.cos(d),yaw=look,pitch=0,b=b)
    def keep(s,name): p=H+f'act/{name}.json'; s.g.ask(op='record',path=p); return p
def inputs(path): return json.load(open(path))['replay']
def cut(rep,ticks):
    """The same recording, but only so many steps of it."""
    out=copy.deepcopy(rep); out['runs']=[]; n=0
    for r in rep['runs']:
        if n>=ticks: break
        r=copy.deepcopy(r); r['ticks']=min(r['ticks'],ticks-n); n+=r['ticks']; out['runs'].append(r)
    return out
def swap(rep,weapon,parts):
    rep=copy.deepcopy(rep)
    for r in rep['runs']:
        c=r.get('commands') or []
        if any('run' in q for q in c if isinstance(q,dict)): r['commands']=[q for q in c if isinstance(q,dict) and 'night' in q]+[{"run":weapon}]+[{"try":{"rank":0,"what":{"part":p}}} for p in parts]
        elif any('weapon' in q for q in c if isinstance(q,dict)): r['commands']=[{"weapon":weapon}]
    return rep
def save(rep,name): json.dump({"replay":rep},open(H+f'act/{name}.json','w')); return H+f'act/{name}.json'
def view(name,ts,size='640x360',cols=6,extra=()):
    """A sheet of pictures from the eyes."""
    open(f'/tmp/{name}.lst','w').write('\n'.join('%.5f'%t for t in ts))
    subprocess.run([R+'tools/teaser/film.sh',f'/tmp/{name}.lst',f'/tmp/{name}',size,'1','--replay',H+f'act/{name}.json',*extra],check=True)
    subprocess.run(['ffmpeg','-v','error','-y','-i',f'/tmp/{name}.mp4','-vf','scale=320:-1,tile=%dx%d'%(cols,-(-len(ts)//cols)),'-frames:v','1',f'/tmp/{name}.jpg'],check=True)
