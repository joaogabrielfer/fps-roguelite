import json,subprocess,os
R=os.path.expanduser('~/.cache/fps-nights')
class Game:
    def __init__(s,**k):
        s.p=subprocess.Popen([R+'/target/playtest/headless','--root',R] if 0 else [R+'/target/playtest/headless'],cwd=R,stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True); s.p.stdout.readline(); s.new=s.ask(op='new',**k)
    def ask(s,**k):
        s.p.stdin.write(json.dumps(k)+'\n'); s.p.stdin.flush(); return json.loads(s.p.stdout.readline())
    def act(s,*steps): return s.ask(op='act',steps=list(steps))
    def see(s): return s.ask(op='observe')
