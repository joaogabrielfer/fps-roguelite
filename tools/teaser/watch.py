import subprocess,sys
B=60*60/140
def sheet(a,b,step,out,cols=10,w=256):
    n=[round((a+i*step)*B+2) for i in range(int((b-a)/step))]
    subprocess.run(['ffmpeg','-v','error','-y','-i','teaser-voice.mp4','-vf',"select='"+'+'.join(f'eq(n,{k})' for k in n)+f"',scale={w}:-1,tile={cols}x{-(-len(n)//cols)}",'-frames:v','1','-fps_mode','passthrough',out])
sheet(0,16,.5,'look/w0.jpg',8); sheet(16,56,.5,'look/w1.jpg',8); sheet(56,92,.5,'look/w2.jpg',8)
