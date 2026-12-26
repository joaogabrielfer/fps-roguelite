import sys; sys.path.insert(0,__import__('os').path.expanduser('~/.cache/fps-teaser'))
from comp import *
from concurrent.futures import ProcessPoolExecutor
L,R=-1,1
W1=[(.7,L,'The/city',5.2),(1.75,R,'made/a deal.',5.2),(5.4,L,'While/the',8.5),(6.2,R,'drums/play,',8.5),(8.5,L,'nobody',11.4),(9.3,R,'dies.',11.4),(11.4,L,'So the/drums',16),(13.3,R,'never/stopped.',16)]
C=[(0,2,dark('candle',W1))]
for i,(a,b) in enumerate([(2,4),(4,6),(6,8),(8,9),(9,10),(10,11),(11,12),(12,12.5),(12.5,13),(13,13.5),(13.5,14),(14,14.5),(14.5,15),(15,15.5),(15.5,16)]): C.append((a,b,dark('m%02d'%i,W1)))
C+=[(16,20,play('f_drop',0,lift=1.12,zoomed=.12)),
(20,24,play('o1',0,[(20.5,'It has been',130,.62,BONE,24),(21.6,'Tuesday',300,.83,GOLD,24)],flash=(0,))),
(24,26,play('f_whip',14,lift=1.1,flash=(.35,1.0))),
(26,28,play('o2',0,[(26,'Tuesday',300,.83,GOLD,28)],flash=(0,))),
(28,30,play('f_noon',2,lift=1.12,flash=(1.0,))),
(30,32,play('o3',0,[(30,'still Tuesday',300,.83,GOLD,32)],flash=(0,))),
(32,36,gun('g_bare','Take a gun',NIGHT*1.25,NIGHT*1.9,BONE,land=1)),
(36,38,gun('g_kick','Kickback',BLOOD,BLOOD*.55,GOLD,'f_kick',0)),
(38,40,play('f_kick',51,lift=1.1,flash=(0,))),
(40,42,gun('g_horn','Brass Horn',GOLD,GOLD*.62,BLOOD,'f_horn',0)),
(42,44,play('f_horn',51,lift=1.1,flash=(0,1.26))),
(44,46,gun('g_short','Short Goodbye',TEAL,TEAL*.5,BONE,'f_short',0)),
(46,48,play('f_short',51,lift=1.15,flash=(0,))),
(48,50,gun('g_merry','Merry-Go-Round',PLUM*1.15,PLUM*.55,GOLD,'f_merry',0,y=.52)),
(50,52,play('f_merry',51,lift=1.1,flash=(0,1.54))),
(52,54,gun('g_whip','Three Tails',BONE,BONE*.72,BLOOD,'f_tails',0)),
(54,56,play('f_tails',51,lift=1.1,flash=(0,.8)))]
N=['Loose Screw','Ejector Seat','Spur','Kickback','Long Tom','Both Feet','Skid Plate','Both Barrels','Stomp','Coat Hook','Hair Trigger','Short Goodbye']
P=[(BLOOD,BLOOD*.62,GOLD),(GOLD,GOLD*.72,BLOOD),(TEAL,TEAL*.62,BONE),(BONE,BONE*.80,BLOOD),(PLUM,PLUM*.62,GOLD)]
for i,n in enumerate(N): C.append((56+i/2,56.5+i/2,gun('r%02d'%i,n,*P[i%5],turn=i*1.7,pop=.05)))
C+=[(62,64,gun('r_all','Make it worse',BLOOD,BLOOD*.62,BONE,turn=3)),
(64,66,play('o4',0,[(64,'Dance',300,.83,BONE,66)],lift=1.1)),
(66,68,play('f_burn',0,[(66.8,'Burn',300,.83,GOLD,68)],lift=1.12,flash=(0,))),
(68,69,play('f_kick2',12,lift=1.15,flash=(.33,))),
(69,70,play('f_noon2',4,lift=1.1,flash=(0,))),
(70,72,play('f_whip2',4,lift=1.1,flash=(.5,))),
(72,76,play('o5',0,[(73,'The King',230,.885,GOLD,76)],lift=1.15))]
# The last bar goes around once more, faster and faster.
Q=[('f_merry',30),('m04',0),('o1',40),('r_all',0),('f_whip',30),('m02',0),('o4',30),('f_drop',94)]
for i,(n,s) in enumerate(Q):
    b=76+i/2
    if n[0]=='m': C.append((b,b+.5,dark(n,[])))
    elif n[0]=='r': C.append((b,b+.5,gun(n,'',*P[1],turn=1)))
    else: C.append((b,b+.5,play(n,s,lift=1.12,flash=(0,))))
C.append((80,91,dark('out',[(82.2,L,'Make it',99),(84,R,'Wednesday.',99)])))
C.sort(key=lambda c:c[0])
def one(i):
    b0,b1,make=C[i]; f0=fr(b0)
    p=subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s','1920x1080','-r','60','-i','-','-c:v','libx264','-preset','veryfast','-crf','8','-pix_fmt','yuv420p','-color_primaries','bt709','-color_trc','bt709','-colorspace','bt709','-vf','scale=out_color_matrix=bt709',H+f'cuts/{i:02d}.mp4'],stdin=subprocess.PIPE)
    n=0
    for img in make(b0,b1): p.stdin.write(finish(img,f0+n).tobytes()); n+=1
    p.stdin.close(); p.wait(); return i,n
def still(b,out):
    for b0,b1,make in C:
        if b0<=b<b1:
            f=fr(b)-fr(b0)
            for i,img in enumerate(make(b0,b1)):
                if i==f: Image.fromarray(finish(img,fr(b))).save(out); return
if __name__=='__main__':
    os.makedirs(H+'cuts',exist_ok=True)
    if sys.argv[1]=='still':
        for b in sys.argv[2:]:
            try: still(float(b),H+f'look/still_{float(b):06.2f}.png')
            except FileNotFoundError as e: print(b,'not there yet',e.filename)
    else:
        only=[int(x) for x in sys.argv[2:]] or range(len(C))
        with ProcessPoolExecutor(5) as ex:
            for i,n in ex.map(one,only): print(i,C[i][0],n,flush=True)
        open(H+'cuts.txt','w').write(''.join(f"file 'cuts/{i:02d}.mp4'\n" for i in range(len(C))))
        subprocess.run(['ffmpeg','-v','error','-y','-f','concat','-safe','0','-i',H+'cuts.txt','-c','copy',H+'silent.mp4'],check=True)
