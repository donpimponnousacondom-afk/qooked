#!/usr/bin/env python3
"""Prints a script of random keys, turns, weapons and cheats: random_play.py SEED FRAMES. See beside.sh."""
import random, sys
seed=int(sys.argv[1]); n=int(sys.argv[2]); r=random.Random(seed); f=8; out=[]
keys=['forward','back','moveleft','moveright','jump','attack','speed','moveup','movedown','use','left','right','lookup','klook','strafe']
down=set(); out.append((f,'god' if r.random()<.7 else 'echo')); out.append((f,'impulse 9'))
yaw=r.uniform(0,360)
while f<n:
    f+=r.randint(1,25)
    c=r.random()
    if c<.45:
        k=r.choices(keys,[8,1,2,2,3,6,2,1,1,1,1,1,.3,.2,.2])[0]
        if k in down: down.discard(k); out.append((f,'-'+k))
        else: down.add(k); out.append((f,'+'+k))
    elif c<.8:
        yaw=(yaw+r.gauss(0,50))%360; out.append((f,'viewangles %.3f %.3f 0'%(r.gauss(0,15),yaw)))
    elif c<.93: out.append((f,'impulse %d'%r.choice([1,2,3,4,5,6,7,8,8,7,6,10,12])))
    elif c<.95: out.append((f,'impulse 9'))
    elif c<.955: out.append((f,'kill'))
    elif c<.96: out.append((f,'noclip'))
    elif c<.965: out.append((f,'fly'))
    elif c<.97: out.append((f,'notarget'))
    elif c<.975: out.append((f,'impulse 255'))
    elif c<.98: out.append((f,'pause')); out.append((f+3,'pause')); f+=3
    elif c<.985: out.append((f,'give %s %d'%(r.choice('hsnrca'),r.randint(1,200))))
for a,b in out: print(a,b)
