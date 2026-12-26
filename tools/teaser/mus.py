import numpy as np, subprocess, sys
S=__import__('os').path.expanduser('~/.cache/fps-nights/data/sounds/')
def load(n):
    r=subprocess.run(['ffmpeg','-v','error','-i',S+n+'.ogg','-f','f32le','-ac','2','-ar','48000','-'],capture_output=True).stdout
    return np.frombuffer(r,'<f4').reshape(-1,2)
if __name__=='__main__':
    bar=int(48000*60/140*4)
    for n in 'pulse drums bass guitars heat flow street near'.split():
        a=load('band_chase_'+n); print(n.ljust(8),len(a)/48000,' '.join('%2d'%(100*np.sqrt((a[int(i*48000*240/140):int((i+1)*48000*240/140)]**2).mean())) for i in range(81)))
