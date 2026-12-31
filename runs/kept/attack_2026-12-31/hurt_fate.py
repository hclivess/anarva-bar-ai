"""Mobile units (no Commanders) by the recorder's health: every time one first falls to half health, what became of it: dead within 60 s, later, or alive; the health regained; where it went in 30 s (away from the nearest armed foe or not), foes with it in range then; its order. Mirror given. args: to_minute runs.."""
import sys,sqlite3,collections,bisect,statistics as st
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed,range,air from unitdefs')}
to=float(sys.argv[1])*1800; R=[]
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run); dead={}
    for d in D: dead.setdefault(d[1],[]).append(d[0])
    F=[(bool(u[0]),ud[u[2]][4] or 0,u[3],[q[0] for q in u[3]]) for u in U.values() if u[3] and u[2] in ud and ud[u[2]][1] and not ud[u[2]][2] and ud[u[2]][3]]
    def foes(o,t,x,z,extra):
        n=0; near=1e9; at=None
        for s,r,P,T in F:
            if s==o: continue
            j=bisect.bisect_right(T,t)-1
            if j>=0 and T[-1]>=t-150:
                d=((P[j][1]-x)**2+(P[j][2]-z)**2)**.5; n+=d<=r+extra
                if d<near: near=d; at=P[j]
        return n,near,at
    for i,u in U.items():
        if u[2] not in ud or not ud[u[2]][3] or ud[u[2]][5] or u[2].endswith('com') or not u[3]: continue
        P=u[3]; T=[q[0] for q in P]
        k=next((a for a,q in enumerate(P) if q[3]<=50 and a and P[a-1][3]>50),None)
        if k is None or T[k]>to: continue
        t0,x,z=T[k],P[k][1],P[k][2]; de=min([d for d in dead.get(i,[]) if d>=t0-60],default=None)
        o=bool(u[0]); n,near,at=foes(o,t0,x,z,30)
        j=bisect.bisect_right(T,t0+900)-1; w=None
        if T[j]>=t0+750 and at:
            n2,near2,_=foes(o,T[j],P[j][1],P[j][2],30); w=(near2-near,n2)
        best=max([q[3] for q in P[k:] if q[0]<=t0+5400],default=0)
        R.append((o,ud[u[2]][0],None if de is None else (de-t0)/30,w,best-P[k][3],n,near,P[k][4]))
for o in(True,False):
    X=[r for r in R if r[0]==o]; c=sum(r[1] for r in X)
    f=lambda g:f'{100*sum(r[1] for r in X if g(r))/c:.0f}%'
    print(('OURS' if o else 'THEIRS'),len(X),f'units metal {c:.0f} | dead in 10 s',f(lambda r:r[2] is not None and r[2]<=10),'10-60 s',f(lambda r:r[2] is not None and 10<r[2]<=60),'later',f(lambda r:r[2] is not None and r[2]>60),'never',f(lambda r:r[2] is None))
    S=[r for r in X if r[3] and (r[2] is None or r[2]>60)]; s=sum(r[1] for r in S)
    if S: print('   lived 60 s:',len(S),f"| foes with it in range at half health: none {100*sum(r[1] for r in S if r[5]==0)/s:.0f}% | 30 s later none {100*sum(r[1] for r in S if r[3][1]==0)/s:.0f}% | nearest foe farther by, median {st.median(r[3][0] for r in S):.0f} | regained 25+ points in 3 min {100*sum(r[1] for r in S if r[4]>=25)/s:.0f}%",'orders',collections.Counter(r[7] for r in S).most_common(4))
