"""For each fighter of ours that fell at under half the odds: of the foes' fighters within 900 of its place of death, the share of their metal our side had in sight, on radar only, seen at some time before, or
never seen, 20, 10 and 3 s before. python -P -X utf8 known_foes.py <from> <to> <run> .."""
import sys,sqlite3,collections,math,bisect,statistics as st
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800; fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4,5))
for run in sys.argv[3:]:
    U,D=watch.track(run)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}; F=[k for k,u in U.items() if fi(u[2])]
    ev=collections.defaultdict(list); f=0
    for l in open(f'runs/{run}/g00/tape_0.txt',encoding='utf8',errors='replace'):
        if l.startswith('E '):
            p=l.split()
            if p[1]=='3': f=int(p[2])
            elif p[1] in('13','14','15','16'): ev[int(p[2])].append((f,p[1]))
            if f>hi: break
    def state(k,f):
        los=rad=False; ever=False
        for g,e in ev.get(k,[]):
            if g>f: break
            if e=='13': los=ever=True
            elif e=='14': los=False
            elif e=='15': rad=True
            else: rad=False
        return 'in sight' if los else 'on radar' if rad else 'seen before' if ever else 'never seen'
    def where(k,f):
        a,P=at[k]; i=bisect.bisect_right(a,f)-1
        return P[i] if i>=0 and f-a[i]<=90 else None
    R={b:collections.Counter() for b in(20,10,3)}; n=0; blind=0; lost=0
    for r in D:
        if not r[2] or not lo<=r[0]<hi or not fi(r[4]) or r[7]<100: continue
        g=[0,0]; foes=[]
        for k in F:
            p=where(k,r[0]-15)
            if p and math.hypot(p[1]-r[5],p[2]-r[6])<=900: g[0 if U[k][0] else 1]+=I[U[k][2]][0]; foes+=[] if U[k][0] else [k]
        if g[0]>=.5*g[1]: continue
        n+=1; lost+=I[r[4]][0]
        for b in R:
            c=collections.Counter()
            for k in foes: c[state(k,r[0]-b*30)]+=I[U[k][2]][0]
            for a,v in c.items(): R[b][a]+=v/g[1]
        c10=sum(I[U[k][2]][0] for k in foes if state(k,r[0]-300) in('in sight','on radar')); blind+=c10<g[0]
    print(run,'deaths',n,'metal',round(lost),*(f'| {b} s before: '+' '.join(f'{k} {100*v/max(n,1):.0f}%' for k,v in c.most_common()) for b,c in R.items()),f'| 10 s before, foes known now came to less than ours there: {blind} of {n}')
