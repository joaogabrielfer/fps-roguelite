"""Any picture as a page that is torn off (the maps come from peel.py)."""
import subprocess, numpy as np
from functools import lru_cache
from scipy.ndimage import gaussian_filter, map_coordinates
import os
H=os.path.expanduser('~/.cache/fps-teaser/')
@lru_cache(4)
def maps(i):
    r=subprocess.run(['ffmpeg','-v','error','-i',H+f'two/peel/peel_{i:02d}.exr','-f','rawvideo','-pix_fmt','gbrapf32le','-'],capture_output=True).stdout
    g,b,r_,a=np.frombuffer(r,'<f4').reshape(4,1080,1920); k=np.maximum(a,1e-4); return r_/k,g/k,b/k,a.clip(0,1)
def peel(under,page,i):
    """under: what's below. page: the picture that is torn off. i: 0 to 17."""
    u,v,l,a=maps(i); back=l>3.2; x=(u*1920-.5).clip(0,1919); y=((1-v)*1080-.5).clip(0,1079)
    p=np.stack([map_coordinates(page[...,c],[y,x],order=1,mode='nearest') for c in range(3)],-1)
    paper=np.array([1.,.87,.70],np.float32)*(.75+.25*np.sin(x*.9)*0+.12*np.cos((x+y)*.013))[...,None]; ink=p@np.array([.3,.59,.11],np.float32)
    lit=np.where(back,(.62+.45*(l-4)).clip(0,1.1),l.clip(.1,1))[...,None]; p=np.where(back[...,None],paper*(.80+.20*ink[...,None])*(.35+.85*lit),p*(.45+.72*lit))
    if i==0: return page
    s=np.zeros_like(a); s[34:,26:]=a[:-34,:-26]; s=gaussian_filter(s[::4,::4],5).repeat(4,0).repeat(4,1); under=under*(1-.62*s)[...,None]
    e=np.clip(gaussian_filter(a,1.5)-a,0,1)
    return under*(1-a[...,None])+p*a[...,None]
