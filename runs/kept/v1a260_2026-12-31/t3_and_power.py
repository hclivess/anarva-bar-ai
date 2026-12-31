"""Tier 3 fighters made (number, metal) and build power (there, share in use), metal lying in store, both sides, by 10 minutes. python -P t3_and_power.py <runs>"""
import sys,re,collections,sqlite3; sys.path[:0]=['tools']; import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,tl) for n,m,s,b,a,tl in c.execute('select name,cost_m,speed,builder,armed,tl from unitdefs')}
for run in sys.argv[1:]:
    L=collections.defaultdict(dict)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[HARNESS\] stats f=(\d+).*?team=(\d)(.*)',l)
        if m:
            q={k:float(v) for k,v in re.findall(r'\b(\w+)=(-?\d[\d.]*)',m[3])}; s=re.search(r'\bm=(-?[\d.]+)/([\d.]+)',m[3]); q['st'],q['sz']=(float(s[1]),float(s[2])) if s else (0,0); L[int(m[2])][int(m[1])//1800]=q
    X,D,last,_=watch.track(run)
    for side,n,T in((1,'ours',range(4)),(0,'theirs',range(4,8))):
        G=collections.defaultdict(lambda:[0,0]); first=None; kinds=collections.Counter(); al=collections.Counter()
        for v in X.values():
            k=v[2]
            if bool(v[0])!=bool(side) or k not in U or not U[k][1] or not U[k][3] or U[k][2]: continue
            f=v[3][0][0]; al[f//18000*10]+=U[k][0]
            if int(U[k][4] or 1)==3: g=G[f//18000*10]; g[0]+=1; g[1]+=U[k][0]; first=min(first or f,f); kinds[k]+=1
        print(run,n,'first T3',f'{first//1800}:{first//30%60:02}' if first else 'none',{b:f'{g[0]} ({g[1]:.0f}, {g[1]/al[b]:.0%})' for b,g in sorted(G.items())},dict(kinds.most_common(5)))
        o=[]
        for mi in(10,20,30,40,50):
            r=[L[t][mi] for t in T if mi in L[t]]
            if r and sum(x.get('bp',0) for x in r): o.append(f"{mi}: {sum(x.get('bp',0) for x in r):.0f}, {sum(x.get('bp_used',0) for x in r)/sum(x.get('bp',0) for x in r):.0%} used, metal {sum(x['st'] for x in r):.0f}/{sum(x['sz'] for x in r):.0f}")
        print('   build power',' | '.join(o))
