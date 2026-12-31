# around a place and time: ours and theirs near, how many have a foe in range, where they are bound; buildings falling
import sys,sqlite3,math,bisect,collections; sys.path.insert(0,'tools'); import watch
r,x0,z0,f0,f1=sys.argv[1],*map(float,sys.argv[2:6])
I={n:t for n,*t in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,range,factory,static from unitdefs')}
U,D=watch.track(r)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items() if u[2] in I and I[u[2]][1] and not I[u[2]][2]}
f=f0
while f<=f1:
    P={}
    for k,(a,q) in at.items():
        i=bisect.bisect_right(a,f)-1
        if i>=0 and f-a[i]<=90: P[k]=q[i]
    d=lambda p:math.hypot(p[1]-x0,p[2]-z0); E={k:p for k,p in P.items() if not U[k][0] and d(p)<=900}
    out=[]
    for R in(900,2500):
        A={k:p for k,p in P.items() if U[k][0] and d(p)<=R}; inr=[k for k,p in A.items() if any(math.hypot(p[1]-q[1],p[2]-q[2])<=(I[U[k][2]][3] or 0) for q in E.values())]
        out.append(f"{len(A)}/{sum(I[U[k][2]][0] for k in A):.0f} hit {sum(I[U[k][2]][0] for k in inr):.0f} teams {dict(collections.Counter(U[k][1] for k in A))}")
    b=[x for x in D if x[2] and f-150<x[0]<=f and math.hypot(x[5]-x0,x[6]-z0)<=1200 and int(x[1]) not in U]
    print(f"{int(f)//1800}:{int(f)%1800//30:02d} theirs {len(E)}/{sum(I[U[k][2]][0] for k in E):.0f} | ours 900: {out[0]} | 2500: {out[1]} | fell {len(b)} {sum(I.get(x[4],[0])[0] for x in b):.0f}"); f+=150
