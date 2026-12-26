from stage import *
import concurrent.futures as cf
def f(a):
    m,k,n=a; s=Scene(m,give=['part/kickback'],seed=k); s.cmd(add={"kind":"reveller","count":n}); s.hold(.12)
    L=[(round(dist(s.me,e),1),round(e['turn'])) for e in s.near() if e['kind']=='reveller']; s.g.p.kill(); return a,s.me,L
if __name__=='__main__':
    out=[]
    with cf.ProcessPoolExecutor(6) as ex:
        for a,me,L in ex.map(f,[(m,k,14) for m in ('kings_avenue','long_stairs','the_stands') for k in range(1,41)]):
            best=max(range(-60,61,10),key=lambda c:sum(11.5<d<17 and abs(t-c)<16 for d,t in L)); g=sum(11.5<d<17 and abs(t-best)<16 for d,t in L); near=sum(d<11 and abs(t-best)<60 for d,t in L)
            out.append((g-near*1.0,a,best,g,near,[q for q in L if abs(q[1]-best)<40][:8]))
    for o in sorted(out,key=lambda o:-o[0])[:14]: print(o)
