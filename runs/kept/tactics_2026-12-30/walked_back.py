"""Which line of ours walks fighters back toward home: python -P -X utf8 walked_back.py <run> <orders file of decide --orders> [to minute]
Per order line: orders, those that lead at least a gun's reach (400) nearer home, metal times 1,000 of ground given up, the health of
those sent. The places are the recorded game's, the orders the replayed version's."""
import sys,re,bisect,math,sqlite3,collections
sys.path.insert(0,'tools'); import watch
run,path=sys.argv[1:3]; to=float(sys.argv[3]) if len(sys.argv)>3 else 30
U,D=watch.track(run)[:2]
cost={n:(m,b,a) for n,m,b,a in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,builder,armed from unitdefs')}
home=None; R=collections.defaultdict(lambda:[0,0,0.0,set()])
for l in open(path,errors='replace'):
    m=re.match(r'\[f=(-?\d+)\] (\d+) (\d+) .*?Vec3 \{ x: ([-\d.]+), y: [-\d.]+, z: ([-\d.]+) \}.*?~(\S+)(?: \^(\w+))? @(\S+)',l)
    if not m:
        h=re.match(r'\[f=-\d+\] 4 Vec3 \{ x: ([-\d.]+), y: [-\d.]+, z: ([-\d.]+)',l)
        if h and not home: home=(float(h[1]),float(h[2]))
        continue
    f,c,u=int(m[1]),int(m[2]),int(m[3])
    if c!=42 or f>to*1800 or u not in U: continue
    ours,_,kind,P=U[u]
    if not ours or cost.get(kind,(0,1,0))[1] or not cost[kind][2] or kind.endswith('com'): continue
    i=bisect.bisect([p[0] for p in P],f)-1
    if i<0: continue
    at=P[i][1:3]; b=(float(m[4]),float(m[5])); d=math.dist(at,home)-math.dist(b,home)
    r=R[m[6]+' '+(m[7] or '')]; r[0]+=1
    if d>=400: r[1]+=1; r[2]+=cost[kind][0]*d/1000; r[3].add(u)
tot=sum(r[2] for r in R.values()) or 1
for k,r in sorted(R.items(),key=lambda x:-x[1][2]): print(f'{k:28} orders {r[0]:5} back {r[1]:5} units {len(r[3]):4} metal*1000 back {r[2]:9.0f} {100*r[2]/tot:4.0f}%')
