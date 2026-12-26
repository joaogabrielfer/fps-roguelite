"""The camera flies up along the King's float. king.py ring | sheet | film"""
import sys,math,os,subprocess; sys.path.insert(0,os.path.expanduser('~/.cache/fps-teaser')); os.chdir(os.path.expanduser('~/.cache/fps-teaser'))
from shoot import film,H
from scipy.interpolate import PchipInterpolator as P
T=1316.0; c=(0,6.2,.53)
if sys.argv[1]=='ring':
    L=[]
    for R,h in ((9,-3),(4.5,.6)):
        for k in range(12): a=k*math.tau/12; L.append('%.5f %.3f %.3f %.3f %.3f %.3f 0 60 1.8 6 1'%(T,c[0]+R*math.sin(a),c[1]+h,c[2]+R*math.cos(a),math.degrees(a),-math.degrees(math.atan2(h,R))))
    film('L','384x216',1,L,'kring'); subprocess.run(['ffmpeg','-v','error','-y','-i','clips/kring.mp4','-vf','tile=6x4','-frames:v','1','/tmp/kring.jpg'])
else:
    n=103; k=[0,.25,.6,.85,1]; f0=float(sys.argv[2]); an=P(k,[f0-58,f0-40,f0-12,f0+4,f0+8]); R=P(k,[9.5,8.2,6.2,4.3,3.7]); y=P(k,[.7,1.3,3.4,5.2,5.6]); aim=P(k,[4.4,4.8,6.0,6.7,6.8]); fov=P(k,[84,78,68,58,54]); sub=6 if sys.argv[1]=='film' else 1; L=[]
    for i in range(n):
        for j in range(sub):
            u=(i+j/sub*.5)/(n-1); a=math.radians(float(an(u))); r=float(R(u)); h=float(y(u)); L.append('%.6f %.4f %.4f %.4f %.4f %.4f %.3f %.3f 1.9 6 1'%(T+u*.45,c[0]+r*math.sin(a),h,c[2]+r*math.cos(a),math.degrees(a),-math.degrees(math.atan2(h-float(aim(u)),r)),6*(1-u),float(fov(u))))
    if sub==1: L=L[::9]
    film('L','1920x1080' if sub>1 else '640x360',sub,L,'n_king'); subprocess.run(['ffmpeg','-v','error','-y','-i','clips/n_king.mp4','-vf',("select='not(mod(n,9))'," if sub>1 else '')+'scale=480:-1,tile=4x3','-frames:v','1','/tmp/king.jpg'])
