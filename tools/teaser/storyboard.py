import sys; sys.path.insert(0,'.')
from comp import *
OUT=os.path.expanduser('~/.cache/fps-nights/board/looks/teaser/'); os.makedirs(OUT,exist_ok=True)
def save(img,name,w=960,f=0):
    if img.dtype!='u1': img=finish(img,f)
    Image.fromarray(img).resize((w,w*9//16),Image.LANCZOS).save(OUT+name+'.webp',quality=84)
def nth(g,k):
    for i,x in enumerate(g):
        if i==k: return x
# the turn: dark red room, light behind the gun, no words
r=np.exp(-(np.hypot((XX-W/2)/W*1.25,(YY-HH*.5)/HH*1.1)/.42)**2)[...,None]
wall=(np.array([.085,.018,.030])*(1-r)+np.array([.40,.075,.060])*r).astype(np.float32)*(.86+.24*PAPER[...,None])
for i in range(12):
    im=Image.open(f'sketch/t{i:02d}_0000.png').resize((W,HH),Image.LANCZOS); im.save('/tmp/_t.png')
    save(bloom(over(wall.copy(),'/tmp/_t.png',INK,1,1.1),.25,.75,10),f'turn-{(i+2)*10:03d}',640)
# the calendar behind the candle
def sheet():
    f=lambda s:ImageFont.truetype(os.path.expanduser('~/.cache/fps-nights/data/fonts/LondrinaSolid.ttf'),s)
    w,h=600,760; im=Image.new('RGB',(w,h),(238,226,196)); d=ImageDraw.Draw(im); red=(168,32,26); ink=(38,24,24)
    d.rectangle((0,0,w,64),fill=(120,26,22)); [d.ellipse((x-9,23,x+9,41),fill=(30,14,14)) for x in(150,300,450)]
    d.text((w/2,120),'February',font=f(70),fill=ink,anchor='mm'); d.text((w/2,360),'17',font=f(400),fill=red,anchor='mm'); d.text((w/2,640),'Tuesday',font=f(150),fill=ink,anchor='mm')
    return im
c=Image.new('RGBA',(W,HH)); s=sheet().convert('RGBA'); x,y=(W-600)//2-60,120
for k,(dx,dy) in enumerate([(7,10),(4,5)]): c.paste(Image.new('RGBA',(600,760),(190-20*k,176-20*k,150-20*k,255)),(x+dx,y+dy))
c.paste(s,(x,y)); a=np.asarray(c,np.float32)/255
q=list(fl('candle')['20']); q[0]+=500/W; cd=Image.new('RGBA',(W,HH)); cd.paste(Image.open(H+'rend/candle_0020.png'),(500,0)); cd.save('/tmp/_k.png'); r=np.hypot(XX-q[0]*W,(YY-q[1]*HH+90)*1.0)/HH
lit=np.clip(1.25*np.exp(-(r/.85)**2)+.10,0,1.1)[...,None]*np.array([1,.80,.52],np.float32)
a=a.copy(); a[...,:3]*=lit*(.88+.2*PAPER[...,None]); Image.fromarray((np.clip(a,0,1)*255).astype('u1')).save('/tmp/_c.png')
img=np.array([.020,.012,.030],np.float32)+(np.exp(-(r/.42)**1.5))[...,None]*np.array([.17,.060,.018],np.float32)
img=over(img.astype(np.float32),'/tmp/_c.png'); img=over(img,'/tmp/_k.png'); img=flame(img,q,.33,.8); save(bloom(img,.35,.6,18),'calendar')
save(nth(play('o1',0)(0,8),58),'freeze')
save(nth(play('o5',0,lift=1.15)(0,4),66),'king')
save(nth(dark('out',[])(80,91),232),'out')
# the same enemy, three weapons: from three other clips
z=[nth(play(n,0,lift=1.15)(0,2),k) for n,k in(('f_short',28),('f_horn',1),('f_whip',2))]
for n,i in zip(('same-1','same-2','same-3'),z): save(i,n,640)
