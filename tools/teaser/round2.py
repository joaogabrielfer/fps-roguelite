import sys; sys.path.insert(0,'.')
from comp import *
OUT=os.path.expanduser('~/.cache/fps-nights/board/looks/teaser/')
def save(img,name,w=960,f=0):
    if img.dtype!='u1': img=finish(img,f)
    Image.fromarray(img).resize((w,w*9//16),Image.LANCZOS).save(OUT+name+'.webp',quality=84)
def frames(name,a,n): return list(clip(name,a,n))
def load(p): return np.asarray(Image.open(p),np.float32)/255
def lay(img,q,dark=.45,shade=.75,dx=26,dy=30):
    """A word on the picture: what's behind gets darker, and it throws a shadow."""
    a=q[...,3:]; s=np.zeros_like(a[...,0]); s[dy:,dx:]=a[:-dy,:-dx,0]; s=gaussian_filter(s[::4,::4],2.2); s=np.asarray(Image.fromarray(s).resize((W,HH),Image.BILINEAR))
    near=gaussian_filter(a[::8,::8,0],14); near=np.asarray(Image.fromarray(near).resize((W,HH),Image.BILINEAR))
    img=img*(1-dark*np.clip(near*1.3,0,1))[...,None]*(1-shade*np.clip(s,0,1))[...,None]
    return img*(1-a)+np.clip(q[...,:3]*1.05,0,1)*a
def shift(q,dx,dy):
    o=np.zeros_like(q); h,w=q.shape[:2]; o[max(dy,0):h+min(dy,0),max(dx,0):w+min(dx,0)]=q[max(-dy,0):h-max(dy,0),max(-dx,0):w-max(dx,0)]; return o
if __name__=='__main__':
    g=grade(frames('f_kick',51,12)[8],1.12); save(bloom(lay(g,load('slam/w_kick_0009.png')),.25,.72,10),'text-slam')
    g=grade(frames('f_kick',80,1)[0],1.12); save(bloom(lay(g,load('slam/w_kick2_0075.png')),.25,.72,10),'text-run')
    g=grade(frames('f_short',56,1)[0],1.12); save(bloom(lay(g,load('slam/w_short_0080.png'),.30),.25,.72,10),'text-blood')
    # In the street: behind the one who comes at you.
    r=frames('f_short',30,1)[0]; g=grade(r,1.2); q=np.asarray(Image.open('slam/w_dance_0080.png').crop((240,135,1680,945)).resize((W,HH),Image.LANCZOS),np.float32)/255; q=shift(q,185,-70)
    red=r[...,0]-np.maximum(r[...,1],r[...,2]*.9); m=np.clip((red-.10)*9,0,1); box_=np.zeros((HH,W),np.float32); box_[330:720,880:1130]=1; m=gaussian_filter(np.clip(gaussian_filter(m*box_,5)*3,0,1),1.2)[...,None]
    h=lay(g,q,.15,.45,10,46); save(bloom(h*(1-m)+g*m,.25,.72,10),'text-street')
    for i in range(3): save(bloom(load(f'slam/wall{i}_0020.png')[...,:3].copy(),.5,.55,20),f'wall-{i}')
    for i,(n,k) in enumerate((('f_whip',60),('f_drop',20),('f_horn',40))):
        g=grade(frames(n,k,1)[0],1.25); g=np.stack([gaussian_filter(g[::2,::2,c],7) for c in range(3)],-1); g=np.asarray(Image.fromarray((np.clip(g,0,1)*255).astype('u1')).resize((W,HH),Image.BICUBIC),np.float32)/255*.8
        b=load('slam/m_bits_0013.png'); a=load('slam/mm%d_0000.png'%i); save(bloom(g*(1-a[...,3:])+a[...,:3]*a[...,3:],.3,.7,12),f'mask-street-{i}',640)
    # The revolver's turn, its name behind it.
    P=[(NIGHT*1.5,BLOOD),(BLOOD,NIGHT),(BONE,GOLD),(PLUM,NIGHT*1.4),(TEAL,NIGHT),(GOLD,BLOOD),(NIGHT*1.4,PLUM),(BLOOD*.9,BLOOD*.45)]
    for i in range(8):
        im=Image.open(f'slam/v{i}_0070.png'); x0,y0,x1,y1=im.getbbox(); im=im.crop((x0,y0,x1,y1)); tall=min(720 if i!=7 else 800,int((y1-y0)*1.45)); wide=1780
        q=Image.new('RGBA',(W,HH)); q.paste(im.resize((wide,tall),Image.LANCZOS),((W-wide)//2,max(24,390-tall//2))); q=np.asarray(q,np.float32)/255
        bg=rays(P[i][0]*.62,P[i][1]*.50,i*1.3).astype(np.float32); bg=lay(bg,q,.0,.5,16,18); Image.fromarray((np.clip(shift(load(f'slam/q{i}_0000.png'),40,165),0,1)*255).astype('u1')).save('/tmp/_q.png')
        save(bloom(over(bg,'/tmp/_q.png',INK,1.0,1.1),.22,.78,10),f'rev-{i}',800)

    if 'clip' in sys.argv:
        src=[grade(x,1.12) for x in frames('f_kick',0,114)]; N=166
        p=subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s','1920x1080','-r','60','-i','-','-i','slam/clip.wav','-c:v','libx264','-preset','slow','-crf','20','-pix_fmt','yuv420p','-vf','scale=1280:720:flags=lanczos','-c:a','aac','-b:a','192k','-movflags','+faststart',OUT+'text-slam.mp4'],stdin=subprocess.PIPE)
        for i in range(N):
            z=i if i<57 else 57+(i-57)/3; j=min(int(z),112); f=min(1,z-j); g=src[j]*(1-f)+src[j+1]*f; k=i-45
            if k>=0:
                q=load(f'slam/c_kick_{min(k,121):04d}.png')
                if k<7:
                    # Smeared while it comes.
                    u=Image.fromarray((q*255).astype('u1')); e=np.zeros_like(q); m=(1.55-1)/6*max(0,6-k)+.004
                    for s in np.linspace(1,1+m,9): w,h=int(W/s),int(HH/s); e+=np.asarray(u.crop(((W-w)//2,(HH-h)//2,(W+w)//2,(HH+h)//2)).resize((W,HH),Image.BILINEAR),np.float32)/255/9
                    q=e
                g=lay(g,q,.45*min(1,k/6),.75*min(1,k/6))
                if k>=6: g=punch(g,1+.07*np.exp(-(k-6)*.22)); d=16*np.exp(-(k-6)*.2); g=np.roll(np.roll(g,int(d*np.sin(k*2.1)),0),int(d*np.cos(k*2.9)),1)
                if 6<=k<9: g=1-(1-np.clip(g,0,1))*(1-np.array([1,.86,.6],np.float32)*(.5,.2,.07)[k-6])
            p.stdin.write(finish(bloom(g,.25,.72,10),i).tobytes())
        p.stdin.close(); p.wait()
