# Makes a render look like the game's picture: few levels with a fixed dither, and dark corners.
import sys,numpy as np
from PIL import Image
B=np.array([[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]])/16-.47
def post(a,levels=26,px=2):
    im=Image.open(a).convert("RGB"); w,h=im.size
    s=np.asarray(im.resize((w//px,h//px),Image.LANCZOS)).astype(float)/255
    H,W=s.shape[:2]; y,x=np.mgrid[0:H,0:W]; v=1-.22*np.clip((((x/W-.5)*1.15)**2+((y/H-.5)*1.1)**2)*2.4-.25,0,1)
    s=s*v[...,None]; d=np.tile(B,(H//4+1,W//4+1))[:H,:W,None]
    s=np.clip(np.round(s*levels+d*.9)/levels,0,1)
    return Image.fromarray((s*255).astype("uint8")).resize((w,h),Image.NEAREST)
if __name__=="__main__":
    for f in sys.argv[1:]: post(f).save(f.replace("_raw",""))
