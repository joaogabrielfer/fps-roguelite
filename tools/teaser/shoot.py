"""shoot.py RUN SIZE BLUR name:t0:seconds ... -> clips/name.mp4 + clips/name.wav, straight from the eyes"""
import sys,subprocess,os,numpy as np,soundfile as sf
RUNS={'1':'1/shotgun-perfect-901','2':'2/shotgun-perfect-904','3':'3/shotgun-perfect-907','4':'4/revolver-perfect-905','5':'5/whip-perfect-905','6':'6/whip-perfect-906','7':'7/revolver-perfect-907','L':'5/whip-perfect-906'}
H=os.path.expanduser('~/.cache/fps-teaser/')
def film(run,size,blur,lines,out,extra=()):
    open(f'/tmp/{out}.lst','w').write('\n'.join(lines))
    subprocess.run([os.path.expanduser('~/.cache/fps-nights/tools/teaser/film.sh'),f'/tmp/{out}.lst',H+'clips/'+out,size,str(blur),'--replay',H+'runs/'+RUNS[run]+'.run',*extra],check=True)
if __name__=='__main__':
    run,size,blur=sys.argv[1],sys.argv[2],int(sys.argv[3]); C=sorted([(c.split(':')[0],float(c.split(':')[1]),float(c.split(':')[2])) for c in sys.argv[4:]],key=lambda c:c[1])
    L=[]
    for n,t,d in C: L+=['%.5f'%(t+(i+j/blur*0.5)/60) for i in range(round(d*60)) for j in range(blur)]
    out='eye'+run; film(run,size,blur,L,out)
    a=np.fromfile(H+f'clips/{out}.f32','<f4').reshape(-1,2); at=0
    for n,t,d in C:
        k=round(d*60)
        subprocess.run(['ffmpeg','-v','error','-y','-ss',str(at/60),'-i',H+f'clips/{out}.mp4','-frames:v',str(k),'-c:v','libx264','-crf','13','-preset','veryfast',H+f'clips/{n}.mp4'],check=True); at+=k
        w=a[int(t*44100):int((t+d+1.0)*44100)]; sf.write(H+f'clips/{n}.wav',w,44100)
        # Where something loud begins.
        m=np.abs(w).max(1); e=np.array([np.sqrt((m[i:i+441]**2).mean()) for i in range(0,len(m)-441,441)]); on=[i for i in range(3,len(e)) if e[i]>0.22 and e[i]>1.9*e[i-3:i].max()]
        o=[]
        for i in on:
            if not o or i-o[-1]>6: o.append(i)
        print(n,'loud at',[round(i/100,2) for i in o])
    os.remove(H+f'clips/{out}.mp4'); os.remove(H+f'clips/{out}.f32')
