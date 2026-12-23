from PIL import Image,ImageDraw,ImageFont,ImageFilter
D="../../data/fonts/"
T=lambda s:ImageFont.truetype(D+"Sancreek.ttf",s); A=lambda s:ImageFont.truetype(D+"AveriaSerifLibre.ttf",s)
P="#f0e2bd"; Y="#f2b43c"; G="#b8a888"
def words(n,name,line,more,keys="A  take it"):
    im=Image.open(f"out/{n}.png").convert("RGB"); sh=Image.new("L",im.size,0); d=ImageDraw.Draw(sh)
    d.rectangle([250,588,1030,712],fill=150); sh=sh.filter(ImageFilter.GaussianBlur(38)); im=Image.composite(Image.new("RGB",im.size,"#08060a"),im,sh); d=ImageDraw.Draw(im)
    d.text((640,604),name,font=T(46),fill=P,anchor="mm"); d.text((640,648),line,font=A(25),fill=P,anchor="mm"); d.text((640,684),more,font=A(20),fill=Y,anchor="mm")
    im.save(f"out/{n}_words.png")
words("A","The Eel","20% longer slides","Grows when you kill while sliding")
words("part","Kickback","Every shot in the air throws you the other way, hard","Goes on the muzzle")
words("stitch","Slime","Every kill while sliding makes you faster","Sewn onto The Eel")
