"""ring.py RUN T ahead radius height : 12 pictures around what is ahead of you at T"""
import sys,math,subprocess
sys.path.insert(0,'.'); from shoot import film,H
run=sys.argv[1]; name='ring'+run; jobs=[tuple(map(float,a.split(':'))) for a in sys.argv[2:]]; jobs.sort()
film(run,'320x180',1,['%.5f'%j[0] for j in jobs],name)
me=[l.split() for l in open(H+'clips/'+name+'.txt') if l.startswith('at ')]
L=[];C=[]
for (T,ahead,R,Hh),w in zip(jobs,me):
    x,y,z,yaw=map(float,w[3:7]); a=math.radians(yaw); c=(x-math.sin(a)*ahead,y+0.9,z-math.cos(a)*ahead) if ahead<90 else tuple(p+q for p,q in zip(map(float,w[9].split(',')),(0,ahead-100,0))); C.append((T,c,yaw))
    for k in range(12):
        b=a+math.tau*k/12; q=math.degrees(b); L.append('%.5f %.3f %.3f %.3f %.3f %.3f 0 62 1.7 1.8 1'%(T,c[0]+R*math.sin(b),c[1]+Hh,c[2]+R*math.cos(b),q,-math.degrees(math.atan2(Hh,R))))
film(run,'384x216',1,L,name)
for T,c,yaw in C: print(T,'middle %.2f %.2f %.2f'%c,'yaw %.0f'%yaw)
subprocess.run(['ffmpeg','-v','error','-y','-i',H+f'clips/{name}.mp4','-vf','tile=6x%d'%(2*len(jobs)),'-frames:v','1',H+f'look/{name}.jpg'])
