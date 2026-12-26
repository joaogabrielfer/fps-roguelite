import sys,numpy as np,math
def read(f):
    out=[]
    for l in open(f):
        if not l.startswith('at '): continue
        w=l.split(); t=float(w[1]); me=np.array([float(x) for x in w[3:6]]); yaw,pitch=float(w[6]),float(w[7])
        who=[tuple(map(float,q.split(','))) for q in w[9:]]
        out.append((t,me,yaw,pitch,who))
    return out
def look(yaw): y=math.radians(yaw); return np.array([-math.sin(y),0,-math.cos(y)])
def score(R):
    s=[]
    for a,b in zip(R,R[1:]):
        k=0;near=0
        if np.linalg.norm(b[1]-a[1])<4:
            B=np.array(b[4]) if b[4] else np.zeros((0,3))
            for p in a[4]:
                d=np.array(p)-a[1]; r=np.linalg.norm(d)
                if r<14 and d@look(a[2])/max(r,.1)>0.8:
                    near+=1
                    if not len(B) or np.linalg.norm(B-np.array(p),axis=1).min()>2.6: k+=1
        turn=abs((b[2]-a[2]+180)%360-180)
        s.append((k,near,turn))
    return np.array(s,float)
if __name__=='__main__':
    R=read(sys.argv[1]); s=score(R); n=int(sys.argv[2]) if len(sys.argv)>2 else 12
    w=17
    c=lambda i:np.convolve(s[:,i],np.ones(w),'valid')
    q=c(0)*2+np.minimum(c(1)/w,8)*0.5-c(2)/60
    got=[]
    for i in np.argsort(-q):
        if all(abs(i-j)>25 for j in got): got.append(i)
        if len(got)>=n: break
    print(' '.join('%.1f(%d,%d,%d)'%(R[i][0],c(0)[i],c(1)[i]/w,c(2)[i]) for i in got))
