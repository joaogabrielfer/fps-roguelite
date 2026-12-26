import sys,math,subprocess,os
sys.path.insert(0,'.'); from shoot import film,H
B=60*60/140
E={'line':lambda t:t,'both':lambda t:t*t*(3-2*t),'out':lambda t:1-(1-t)**2.2}
def go(name,run,T,c,yaw,a0,a1,R0,R1,h0,h1,beats,slow,light,fov0=70,fov1=62,ease='line',aim=0.0,tilt=0):
    n=round(beats*B)+2; L=[]
    for i in range(n):
        for j in range(6):
            u=(i+j/6*0.5)/(n-1); e=E[ease](u); a=math.radians(yaw+a0+(a1-a0)*e); R=R0+(R1-R0)*e; h=h0+(h1-h0)*e
            L.append('%.6f %.4f %.4f %.4f %.4f %.4f %.3f %.3f %.2f 1.9 1'%(T+(i+j/12)*slow/60,c[0]+R*math.sin(a),c[1]+h,c[2]+R*math.cos(a),math.degrees(a),-math.degrees(math.atan2(h-aim,R)),tilt*(1-e),fov0+(fov1-fov0)*e,light))
    film(run,'1920x1080',6,L,name); os.path.exists(H+f'clips/{name}.f32') and os.remove(H+f'clips/{name}.f32')
J={'o1':('3',232.225,(5.41,.94,11.88),78,0,150,3.9,5.6,.62,.75,4,.05,1.9,95,60,'both'),
'o2':('5',96.95,(-5.63,.9,-10.82),-86,205,325,5,4.6,.8,.5,2,.06,1.9,66,60),
'o3':('7',281.2,(11.49,2.0,-.39),355,25,130,5,4.8,.5,.5,2,.06,1.9,66,60),
'o4':('3',274.2,(10.53,1.1,.44),-68,30,138,5,4.7,1.3,.9,2,.12,2.2,64,60),
'o5':('L',1316.0,(0,6.2,.53),-309,285,385,10.5,8.5,-3.0,-3.4,4,.5,6.5,66,56,'line',-.3)}
for k in sys.argv[1:] or J: go(k,*J[k])
