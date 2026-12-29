# a ground fighter's first fall under 75% health, by the odds round it: who turns from the foe within 4 s, who is dead in 20 s
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, hands_track
D=hands_track.D; T0=float(sys.argv[1])*1800; C={s:collections.defaultdict(lambda:np.zeros(7)) for s in (0,1)}
BK=((0,.5),(.5,.8),(.8,1.25),(1.25,2),(2,1e9))
for g in sys.argv[2].split(','):
    try: u,ds,last,dead=hands_track.track(g)
    except Exception: continue
    T=min(T0,last); at=collections.defaultdict(list)
    for i,v in u.items():
        d=D[v[2]]
        if not d.armed or d.flies: continue
        s=1 if v[0] else 0
        qs=[(f*60,v[3][0][1],v[3][0][2]) for f in range(int(v[3][0][0])//60,int(min(T,dead.get(i,T)))//60+1)] if d.building else v[3]
        for q in qs:
            if q[0]<=T: at[(s,q[0]//60)].append((q[1],q[2],d.metal,d.reach))
    at={k:np.array(v) for k,v in at.items()}
    for i,v in u.items():
        d=D[v[2]]
        if d.building or d.flies or not d.armed or d.metal>=2700: continue
        s=1 if v[0] else 0; qs=[q for q in v[3] if q[0]<=T-600 and q[3] is not None]
        for p,q in zip(qs,qs[1:]):
            if not q[3]<75<=p[3]: continue
            E=at.get((1-s,q[0]//60)); O=at.get((s,q[0]//60))
            if E is None or O is None: break
            de=np.hypot(E[:,0]-q[1],E[:,1]-q[2]); near=de<=np.maximum(E[:,3]*1.3,900)
            if not near.any(): break
            r=O[np.hypot(O[:,0]-q[1],O[:,1]-q[2])<=700,2].sum()/E[near,2].sum()
            ex,ez=np.average(E[near,0],weights=E[near,2]),np.average(E[near,1],weights=E[near,2])
            y=next((z for z in qs if z[0]>=q[0]+120),None); dies=dead.get(i,1e9)
            away=y is not None and np.hypot(y[1]-ex,y[2]-ez)>np.hypot(q[1]-ex,q[2]-ez)+30
            b=next(k for k,(a,z) in enumerate(BK) if a<=r<z)
            for c in (C[s][b],C[s]['all']):
                c[0]+=1; c[1]+=dies<=q[0]+600
                if y is not None: c[2]+=1; c[3]+=away; c[4 if away else 5]+=dies<=q[0]+600
            break
for b in [0,1,2,3,4,'all']:
    n='all odds' if b=='all' else 'odds %.4g-%.4g'%BK[b]
    for s in (1,0):
        c=C[s][b]
        if c[0]: print('%-14s %-6s n=%4d dead in 20 s %3.0f%% | alive after 4 s %4d: turned away %3.0f%%, of those dead in 20 s %3.0f%%; of the rest %3.0f%%'%(n,'ours' if s else 'theirs',c[0],100*c[1]/c[0],c[2],100*c[3]/max(1,c[2]),100*c[4]/max(1,c[3]),100*c[5]/max(1,c[2]-c[3])))
