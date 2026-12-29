"""A ground fighter first under 75% health that turned away within 4 s: what follows it. The foes' mobile gun metal that still has it in
reach 0-20 s on (for each metal of its own), how far it gets from them, the health it loses a second, and how many live.

python -P -X utf8 tools/hands_chase.py <minutes> <run,run>"""
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, hands_track
D=hands_track.D; T0=float(sys.argv[1])*1800; S=(0,120,240,360,480,600)
R={0:[],1:[]}
for g in sys.argv[2].split(','):
    try: u,ds,last,dead=hands_track.track(g)
    except Exception as e: print(g,e); continue
    T=min(T0,last); at=collections.defaultdict(list); ow=collections.defaultdict(list)
    for i,v in u.items():
        d=D[v[2]]
        if not d.armed or d.flies: continue
        s=1 if v[0] else 0
        if d.building:
            for f in range(int(v[3][0][0])//60,int(min(T,dead.get(i,T)))//60+1): at[(s,f)].append((v[3][0][1],v[3][0][2],d.metal,d.reach,0))
        else:
            # held at its last place between two notes of the track
            q=v[3]; k=0
            for f in range(int(q[0][0])//60,int(min(T,dead.get(i,T)))//60+1):
                while k+1<len(q) and q[k+1][0]//60<=f: k+=1
                at[(s,f)].append((q[k][1],q[k][2],d.metal,d.reach,1))
    at={k:np.array(v) for k,v in at.items()}
    for i,v in u.items():
        d=D[v[2]]
        if d.building or d.flies or not d.armed or d.metal>=2700: continue
        s=1 if v[0] else 0; q=[x for x in v[3] if x[0]<=T-660 and x[3] is not None]
        def P(f):
            r=None
            for x in q:
                if x[0]>f: break
                r=x
            return r
        for a,b in zip(q,q[1:]):
            if not b[3]<75<=a[3]: continue
            f0=b[0]; E=at.get((1-s,f0//60)); y=P(f0+120)
            if E is None or dead.get(i,1e9)<=f0+120 or y is None: break
            de=np.hypot(E[:,0]-b[1],E[:,1]-b[2]); near=de<=np.maximum(E[:,3]*1.3,900)
            if not near.any(): break
            c=(np.average(E[near,0],weights=E[near,2]),np.average(E[near,1],weights=E[near,2]))
            if np.hypot(y[1]-c[0],y[2]-c[1])<=np.hypot(b[1]-c[0],b[2]-c[1])+30: break
            row=[]
            for t in S:
                x=P(f0+t); E=at.get((1-s,(f0+t)//60)); al=dead.get(i,1e9)>f0+t
                if not al or x is None or E is None: row.append((al,np.nan,np.nan,np.nan,np.nan)); continue
                e=np.hypot(E[:,0]-x[1],E[:,1]-x[2]); m=E[:,4]==1; r=e<=E[:,3]
                row.append((True,E[r&m,2].sum()/d.metal,E[r&~m,2].sum()/d.metal,e.min(),x[3]))
            R[s].append((d.metal,row)); break
for s in (1,0):
    print('OURS' if s else 'THEIRS','hurt and turned away:',len(R[s]))
    for k,t in enumerate(S):
        a=np.array([r[1][k] for r in R[s]],float); ok=~np.isnan(a[:,1])
        print('  +%2d s alive %3.0f%% | their mobile guns on it %.2f metal a metal, towers %.2f, none at all %3.0f%% | nearest foe %4.0f | health of the living %2.0f%%'%(t/30,100*np.nanmean(a[:,0]),np.mean(a[ok,1]),np.mean(a[ok,2]),100*np.mean((a[ok,1]+a[ok,2])==0),np.median(a[ok,3]),np.mean(a[ok,4])))
