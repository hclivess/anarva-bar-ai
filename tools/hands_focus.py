# at a ground fighter's first fall under 75% health: whose guns are in reach round it, by the odds: hands_focus.py <minutes> <run,run>
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, hands_track
D=hands_track.D; T0=float(sys.argv[1])*1800; C={s:collections.defaultdict(list) for s in (0,1)}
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
            if q[0]<=T: at[(s,q[0]//60)].append((q[1],q[2],d.metal,d.reach,d.building))
    at={k:np.array(v,float) for k,v in at.items()}
    for i,v in u.items():
        d=D[v[2]]
        if d.building or d.flies or not d.armed or d.metal>=2700: continue
        s=1 if v[0] else 0; qs=[q for q in v[3] if q[0]<=T-600 and q[3] is not None]
        for p,q in zip(qs,qs[1:]):
            if not q[3]<75<=p[3]: continue
            E=at.get((1-s,q[0]//60)); O=at.get((s,q[0]//60))
            if E is None or O is None: break
            de=np.hypot(E[:,0]-q[1],E[:,1]-q[2]); E=E[de<=np.maximum(E[:,3]*1.3,900)]; O=O[np.hypot(O[:,0]-q[1],O[:,1]-q[2])<=700]
            if not len(E) or not len(O): break
            M=np.hypot(O[:,0][:,None]-E[:,0][None],O[:,1][:,None]-E[:,1][None])
            onit=np.hypot(E[:,0]-q[1],E[:,1]-q[2])<=E[:,3]+40
            fires=(M<=O[:,3][:,None]+40).any(1); r=O[:,2].sum()/E[:,2].sum()
            near=lambda A: np.median(np.hypot(A[:,0]-np.average(A[:,0],weights=A[:,2]),A[:,1]-np.average(A[:,1],weights=A[:,2])))
            row=(d.metal,E[onit,2].sum(),E[onit&(E[:,4]>0),2].sum(),E[:,2].sum(),O[fires,2].sum(),O[:,2].sum(),dead.get(i,1e9)<=q[0]+120,len(O),np.hypot(q[1]-p[1],q[2]-p[2])>30)
            for b in (next(k for k,(a,z) in enumerate(BK) if a<=r<z),'all'): C[s][b].append(row)
            break
for b in [0,1,2,3,4,'all']:
    for s in (1,0):
        a=np.array(C[s][b],float)
        if len(a): print('%-14s %-6s n=%4d dead in 4 s %3.0f%% | foes round it %5.0f, with it in reach %3.0f%% (towers %2.0f%%) | friends round it %5.0f (%4.1f), with a foe in reach %3.0f%% | median its cost %3.0f, foe guns on it per own cost %4.1f'%('all odds' if b=='all' else 'odds %.4g-%.4g'%BK[b],'ours' if s else 'theirs',len(a),100*a[:,6].mean(),a[:,3].mean(),100*a[:,1].sum()/a[:,3].sum(),100*a[:,2].sum()/max(1,a[:,1].sum()),a[:,5].mean(),a[:,7].mean(),100*a[:,4].sum()/a[:,5].sum(),np.median(a[:,0]),np.median(a[:,1]/a[:,0])))
