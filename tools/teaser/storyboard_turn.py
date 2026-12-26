import json
WARM={"key":"#ffe2b8","rim":"#ff5a30","back":"#7f8cff","low":"#ff9a40","air":"#5a4a60","air_power":0.9,"power":1.35}
L,K,E,B,H,G,S='long_tom kickback ejector_seat both_barrels brass_horn short_goodbye spur'.split()
P=[[],[L],[L,K],[L,K,E],[B,K,E],[B,H,E],[L,H,E],[L,H,G],[L,K,G],[S,K,G],[S,G],[S,H,G]]
Q=[]
for i,p in enumerate(P):
    Q.append(dict(name='t%02d'%i,frames=1,size=[960,540],samples=48,thing='shotgun',parts=p,lights=WARM,**{'from':dict(yaw=160+i*10,pitch=9,lens=42,far=[3.0,3.0,3.0,3.0,2.75,2.75,2.9,2.4,2.2,1.95,1.75,1.8][i],mid=[[-.35,-.5,-.58,-.55,-.36,-.4,-.62,-.36,-.4,-.2,-.2,-.2][i],0.02,0]),'to':{}}))
json.dump(Q,open('sk.json','w'))
