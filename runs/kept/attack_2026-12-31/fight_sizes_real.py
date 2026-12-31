"""fight_sizes.py for real games, from the recorder's own deaths. args: to_minute runs.."""
import sys,sqlite3,collections
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
to=float(sys.argv[1])*1800; ALL=collections.defaultdict(lambda:[0,0,0])
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run)
    L=sorted((d[0],d[5],d[6],bool(d[2]),ud[d[4]][0]) for d in D if d[4] in ud and ud[d[4]][3] and not d[4].endswith('com') and d[7]>=100 and d[0]<to)
    p=list(range(len(L))); st=0
    def f(a):
        while p[a]!=a: p[a]=p[p[a]]; a=p[a]
        return a
    for a in range(len(L)):
        for b in range(a+1,len(L)):
            if L[b][0]-L[a][0]>450: break
            if (L[a][1]-L[b][1])**2+(L[a][2]-L[b][2])**2<810000: p[f(b)]=f(a)
    G=collections.defaultdict(lambda:[0,0])
    for a,x in enumerate(L): G[f(a)][0 if x[3] else 1]+=x[4]
    B=collections.defaultdict(lambda:[0,0,0])
    for o,t in G.values():
        k=next(q for q,lim in(('a <150',150),('b 150-500',500),('c 500-1500',1500),('d 1500-4000',4000),('e 4000+',1e12)) if o+t<lim)
        for S in(B,ALL): S[k][0]+=1; S[k][1]+=o; S[k][2]+=t
    print(run,'lost',round(sum(b[1] for b in B.values())),'killed',round(sum(b[2] for b in B.values())),'|',' | '.join(f'{k[2:]}: {B[k][0]}, {B[k][1]:.0f}/{B[k][2]:.0f}={B[k][2]/max(1,B[k][1]):.2f}' for k in sorted(B)))
print('ALL',' | '.join(f'{k[2:]}: {ALL[k][0]}, {ALL[k][1]:.0f}/{ALL[k][2]:.0f}={ALL[k][2]/max(1,ALL[k][1]):.2f}' for k in sorted(ALL)))
