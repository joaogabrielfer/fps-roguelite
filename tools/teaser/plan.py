import json,sys
B=60*60/140
fr=lambda b: round(b*B)
S=[]
def add(name,b0,b1,thing,every=1,**k):
    S.append(dict(name=name,frames=fr(b1)-fr(b0),size=[1920,1080],samples=k.pop('samples',16),thing=thing,b=[b0,b1],time=fr(b0),every=every,**k))
DARK={"key":"#000000","rim":"#5a6cff","back":"#7a3cff","low":"#000000","air":"#05030a","air_power":0.3,"power":0.8,"off":[0,3,4]}
CA=dict(at=[0,-0.43,-0.9],size=0.55,watts=26)
def mask(name,b0,b1,m,y,rate=9):
    s=(b1-b0)*rate
    add(name,b0,b1,'mask:'+m,every=2,samples=20,candle=CA,lights=DARK,**{'from':dict(yaw=y-s/2,pitch=-3,far=5.7,lens=78,mid=[0,-0.17,0]),'to':dict(yaw=y+s/2)})
add('candle',0,2,'nothing',every=2,samples=20,candle=dict(CA),lights=DARK,**{'from':dict(pitch=-3,far=5.7,lens=78,mid=[0,-0.17,0])})
C=[(2,4,'bride',-10),(4,6,'fallen',10),(6,8,'butcher',-16),(8,9,'cheat',-10),(9,10,'penitent',6),(10,11,'buzzard',22),(11,12,'toothless',-8),(12,12.5,'eel',8),(12.5,13,'beggar',-8),(13,13.5,'runaway',14),(13.5,14,'cheat',12),(14,14.5,'bride',10),(14.5,15,'butcher',14),(15,15.5,'buzzard',-20),(15.5,16,'toothless',10)]
for i,(a,b,m,y) in enumerate(C): mask('m%02d'%i,a,b,m,y)
WARM={"key":"#ffe2b8","rim":"#ff5a30","back":"#7f8cff","low":"#ff9a40","air":"#5a4a60","air_power":0.9,"power":1.25}
def gun(name,b0,b1,w,parts,y0,y1,fit=0.80,pitch=10,zoom=0.94,**k):
    add(name,b0,b1,w,parts=parts,fit=fit,zoom=zoom,lights=dict(WARM,**k.pop('lights',{})),ease=k.pop('ease','line'),**{'from':dict(yaw=y0,pitch=pitch,lens=k.pop('lens',42),**k),'to':dict(yaw=y1)})
gun('g_bare',32,36,'shotgun',[],-70,22,0.98,8,0.90,ease='out')
gun('g_kick',36,38,'shotgun',['kickback'],-38,8,0.92)
gun('g_horn',40,42,'shotgun',['kickback' and 'brass_horn'],-48,-4,0.92)
gun('g_short',44,46,'shotgun',['short_goodbye'],-40,12,1.3)
gun('g_merry',48,50,'revolver',['merry_go_round','long_nose'],-38,10,0.92)
gun('g_whip',52,54,'whip',['three_tails','riding_crop'],-30,14,1.0,24)
R=[['loose_screw'],['loose_screw','ejector_seat'],['loose_screw','ejector_seat','spur'],['loose_screw','ejector_seat','spur','kickback'],
   ['long_tom','kickback','ejector_seat','spur'],['long_tom','kickback','both_feet','spur'],['long_tom','kickback','both_feet','skid_plate'],['both_barrels','kickback','both_feet','skid_plate'],
   ['both_barrels','brass_horn','both_feet','stomp'],['both_barrels','brass_horn','coat_hook','stomp'],['long_tom','brass_horn','coat_hook','hair_trigger','stomp'],['long_tom','brass_horn','short_goodbye','hair_trigger','spur']]
Y=lambda b:-60+(b-56)*45
for i,p in enumerate(R): gun('r%02d'%i,56+i/2,56.5+i/2,'shotgun',p,Y(56+i/2),Y(56.5+i/2),1.02,12,1.0)
gun('r_all',62,64,'shotgun',['long_tom','brass_horn','ejector_seat','spur','loose_screw'],Y(62)-360+360,Y(64),0.96,12,0.86)
add('out',80,91,'nothing',every=2,samples=20,candle=dict(CA,out=3.05),lights=DARK,**{'from':dict(pitch=-3,far=5.7,lens=78,mid=[0,-0.17,0]),'to':dict(far=5.0)})
json.dump(S,open('shots.json','w'))
if len(sys.argv)>1:
    T=[]
    for s in S:
        if s['name'] in('out','m13','m14'): continue
        for e in ((0,1) if s['name'][0]=='g' else (0,)):
            d=dict(s,name=s['name']+'_%d'%e,frames=1,size=[640,360],samples=16)
            if e: d['from']=dict(d['from'],**d['to']); d['to']={}
            T.append(d)
    json.dump(T,open('/tmp/test.json','w'))
print(sum((s['frames']+s['every']-1)//s['every'] for s in S),'pictures')
