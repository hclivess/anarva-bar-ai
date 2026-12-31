"""Fights of 500 and more metal fallen (fight_sizes_real.py): armed mobile metal of both sides within 1,200 of the fight's middle at its first death, and the most of each until its last; share of our dead felled by buildings. args: to_minute runs.."""
import sys,sqlite3,collections,bisect
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
to=float(sys.argv[1])*1800; R=[]
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run)
    L=sorted((d[0],d[5],d[6],bool(d[2]),ud[d[4]][0],d[9]) for d in D if d[4] in ud and ud[d[4]][3] and not d[4].endswith('com') and d[7]>=100 and d[0]<to)
    F=[(bool(u[0]),ud[u[2]][0],u[3],[q[0] for q in u[3]]) for u in U.values() if u[3] and u[2] in ud and ud[u[2]][1] and not ud[u[2]][2] and not u[2].endswith('com')]
    p=list(range(len(L)))
    def f(a):
        while p[a]!=a: p[a]=p[p[a]]; a=p[a]
        return a
    for a in range(len(L)):
        for b in range(a+1,len(L)):
            if L[b][0]-L[a][0]>450: break
            if (L[a][1]-L[b][1])**2+(L[a][2]-L[b][2])**2<810000: p[f(b)]=f(a)
    G=collections.defaultdict(list)
    for a,x in enumerate(L): G[f(a)].append(x)
    for g in G.values():
        if sum(x[4] for x in g)<500: continue
        x0=sum(x[1] for x in g)/len(g); z0=sum(x[2] for x in g)/len(g)
        def near(t):
            r=[0,0]
            for o,c,P,T in F:
                j=bisect.bisect_right(T,t)-1
                if j>=0 and T[-1]>=t and (P[j][1]-x0)**2+(P[j][2]-z0)**2<1440000: r[0 if o else 1]+=c
            return r
        a=near(g[0][0]-150); S=[near(t) for t in range(g[0][0]-150,g[-1][0]+1,150)]
        o=sum(x[4] for x in g if x[3]); t=sum(x[4] for x in g if not x[3])
        st=sum(x[4] for x in g if x[3] and x[5] in ud and not ud[x[5]][3])
        R.append((run,g[0][0]/1800,a[0],a[1],max(s[0] for s in S),max(s[1] for s in S),o,t,st))
def show(n,X):
    if X: o=sum(r[6] for r in X); t=sum(r[7] for r in X); print(f'{n:>34}: {len(X)} fights, lost {o:.0f} killed {t:.0f} = {t/max(1,o):.2f} | by buildings {100*sum(r[8] for r in X)/max(1,o):.0f}% | net {t-o:.0f}')
for w,i,j in(('at the first death',2,3),('most until the end',4,5)):
    print(w)
    for n,lo,hi in(('we under half of theirs',0,.5),('half to 0.8',.5,.8),('about even 0.8-1.25',.8,1.25),('1.25 to 2',1.25,2),('over twice',2,1e9)): show(n,[r for r in R if lo<=r[i]/max(1,r[j])<hi])
