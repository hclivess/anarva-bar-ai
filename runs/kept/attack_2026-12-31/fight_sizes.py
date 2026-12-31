"""Practice 4v4s: every death of a mobile unit, both sides, joined into fights (within 900 and 15 s of another), by the metal that fell in it, and whether it stood nearer their or our extractors' middle is NOT told. args: seeds versions.."""
import re,sys,sqlite3,collections
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
for v in sys.argv[2:]:
    B=collections.defaultdict(lambda:[0,0,0]); one=collections.Counter(); tot=[0,0]; X=[]
    for s in sys.argv[1].split(','):
        D={}
        for i in range(4):
            fn='infolog.txt' if i==0 else f'infolog_t{i}.txt'
            for l in open(f'runs/sim/es_{v}_{s}/g00/{fn}',encoding='utf8',errors='replace'):
                m=re.search(r'\[ANV\] (lost|killed) (\w+) t=\d+s .*?at=\((-?\d+),(-?\d+)\) f=(\d+) u=(\d+)',l)
                if m and m[2] in ud and ud[m[2]][3] and not m[2].endswith('com'): D[(m[1],m[6],m[5])]=(int(m[5]),int(m[3]),int(m[4]),m[1]=='lost',ud[m[2]][0])
        L=sorted(D.values()); p=list(range(len(L)))
        def f(a):
            while p[a]!=a: p[a]=p[p[a]]; a=p[a]
            return a
        for a in range(len(L)):
            for b in range(a+1,len(L)):
                if L[b][0]-L[a][0]>450: break
                if (L[a][1]-L[b][1])**2+(L[a][2]-L[b][2])**2<810000: p[f(b)]=f(a)
        G=collections.defaultdict(lambda:[0,0])
        for a,x in enumerate(L): G[f(a)][0 if x[3] else 1]+=x[4]
        X+=G.values()
    for o,t in X:
        k=next(q for q,lim in(('a <150',150),('b 150-500',500),('c 500-1500',1500),('d 1500-4000',4000),('e 4000+',1e9)) if o+t<lim); B[k][0]+=1; B[k][1]+=o; B[k][2]+=t
    print(v,'mobile lost',sum(x[0] for x in X),'killed',sum(x[1] for x in X))
    for k in sorted(B): n,o,t=B[k]; print(f'  {k[2:]:>10} metal fallen: {n} fights, lost {o:.0f} killed {t:.0f} = {t/max(1,o):.2f}')
    X.sort(key=lambda x:x[0]-x[1],reverse=True); print('  the ten worst lose',round(sum(a-b for a,b in X[:10])),'net:',[(round(a),round(b)) for a,b in X[:10]])
