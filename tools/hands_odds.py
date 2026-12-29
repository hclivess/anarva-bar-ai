"""At what odds each side's ground fighters fell, and what they destroyed there: own and the other side's gun metal (towers in it) within
900 of each death 6 s before it, counted from the side of the one that fell.

python -P -X utf8 tools/hands_odds.py <minutes> <run,run>"""
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, hands_track
D=hands_track.D; T0=float(sys.argv[1])*1800; BK=((0,.5),(.5,.8),(.8,1.25),(1.25,2),(2,1e9))
L={s:np.zeros((5,2)) for s in(0,1)}; TW={s:np.zeros(5) for s in (0,1)}; E={s:np.zeros(5) for s in(0,1)}
for g in sys.argv[2].split(','):
    try: u,ds,last,dead=hands_track.track(g)
    except Exception as e: print(g,e); continue
    T=min(T0,last); at=collections.defaultdict(list)
    for i,v in u.items():
        d=D[v[2]]
        if not d.armed or d.flies: continue
        s=1 if v[0] else 0; q=v[3]; k=0; e=int(min(T,dead.get(i,T)))
        for f in range(int(q[0][0])//60,e//60+1):
            while k+1<len(q) and q[k+1][0]//60<=f: k+=1
            at[(s,f)].append((q[k][1],q[k][2],d.metal,d.building))
    at={k:np.array(v,float) for k,v in at.items()}
    # the time each fighter's metal spends at each odds, with a foe within 900: every 10 s
    for (s,f),A in at.items():
        if f%5: continue
        B=at.get((1-s,f))
        if B is None: continue
        for a in A[A[:,3]==0]:
            e=B[np.hypot(B[:,0]-a[0],B[:,1]-a[1])<=900,2].sum()
            if e<=0: continue
            r=A[np.hypot(A[:,0]-a[0],A[:,1]-a[1])<=900,2].sum()/e
            E[s][next(k for k,(x,y) in enumerate(BK) if x<=r<y)]+=a[2]*10
    for i,f in dead.items():
        if f>T or i not in u: continue
        v=u[i]; d=D[v[2]]
        if d.building or d.flies or not d.armed: continue
        s=1 if v[0] else 0; A=at.get((s,(f-180)//60)); B=at.get((1-s,(f-180)//60)); p=[q for q in v[3] if q[0]<=f-180]
        if A is None or B is None or not p: continue
        x,z=p[-1][1:3]; b=B[np.hypot(B[:,0]-x,B[:,1]-z)<=900]
        if not len(b): continue
        r=A[np.hypot(A[:,0]-x,A[:,1]-z)<=900,2].sum()/b[:,2].sum(); k=next(k for k,(a,c) in enumerate(BK) if a<=r<c)
        L[s][k,0]+=d.metal; L[s][k,1]+=1; TW[s][k]+=d.metal*b[b[:,3]==1,2].sum()/b[:,2].sum()
for s in (1,0):
    print('OURS' if s else 'THEIRS','fell: %d metal'%L[s][:,0].sum())
    for k,(a,b) in enumerate(BK):
        print('  odds %-8s time near foes %3.0f%% | %3.0f%% of what fell (%4d units) | %.2f%% of the metal there fell a second | towers %2.0f%% of what stood against them'%('%g-%g'%(a,b) if b<1e9 else 'over 2',100*E[s][k]/E[s].sum(),100*L[s][k,0]/L[s][:,0].sum(),L[s][k,1],100*L[s][k,0]/max(1,E[s][k]),100*TW[s][k]/max(1,L[s][k,0])))
