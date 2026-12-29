"""Closes the calls home: do our fighters come to a base they are called to, or are said to be "at hand" for?

At each `[ANV-RAIDP] home` and each `stay ... those at hand win` with 3 or more foes: the metal of ground fighters (theirs within
700 of the place, ours within 700 and 700-2,500 off, straight lines) at the call, 30 s and 60 s on, and what we lost there.
    python -I -X utf8 tools/home_close.py v1a219 v1a220
Straight distances: some of ours may have no short way there."""
import re,sys,sqlite3,collections
D={n:(m,s,b,a,air) for n,m,s,b,a,air in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,static,builder,armed,air from unitdefs')}
ok=lambda n:n in D and D[n][3] and not D[n][1] and not D[n][2] and not D[n][4]
for r in sys.argv[1:]:
    E=[];L=[]
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'ANV-RAIDP\] f=(\d+) (home|stay).*?at=\((-?\d+),(-?\d+)\) foes=(\d+)',l)
        if m:
            k='home' if m[2]=='home' else 'at hand' if 'those at hand win' in l else None
            if k and int(m[5])>=3: E.append((int(m[1]),k,int(m[3]),int(m[4])))
        m=re.search(r'\]\[f=(\d+)\].*\[ANV\] lost (\w+) t=\d+s by=\S+ at=\((-?\d+),(-?\d+)\)',l)
        if m and m[2] in D: L.append((int(m[1]),D[m[2]][0],int(m[3]),int(m[4])))
    want=collections.defaultdict(list)
    for i,e in enumerate(E):
        for j,dt in enumerate((0,900,1800)): want[(e[0]+dt)//150].append((i,j))
    S=[[None]*3 for _ in E];f=0;P=[]
    def put():
        for i,j in want.get(f//150,()): S[i][j]=list(P)
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)==1 and q[0].isdigit(): put(); f=int(q[0]);P=[]
        elif len(q)>7 and int(q[0])<4 and ok(q[1]): P.append((int(q[3]),int(q[4]),D[q[1]][0],1))
        elif len(q)>7 and ok(q[1]): P.append((int(q[3]),int(q[4]),D[q[1]][0],0))
    print(r)
    for k in ('home','at hand'):
        T=collections.Counter()
        for (f0,kk,x,z),(a,b,c) in zip(E,S):
            if kk!=k or not(a and b and c): continue
            d=lambda p:((p[0]-x)**2+(p[1]-z)**2)**.5
            T['places']+=1
            g=lambda P,o,lo,hi: sum(p[2] for p in P if p[3]==o and lo<=d(p)<hi)
            T['ours within 700 at the call']+=g(a,1,0,700);T['30 s on']+=g(b,1,0,700);T['60 s on']+=g(c,1,0,700)
            T['ours 700-2500 at the call']+=g(a,1,700,2500);T['theirs within 700']+=g(a,0,0,700)
            T['we had more within 2500']+=g(a,1,0,2500)>g(a,0,0,700); T['more at it 60 s on']+=g(c,1,0,700)>g(c,0,0,700)
            T['ours lost there']+=sum(m for ff,m,xx,zz in L if f0<=ff<f0+1800 and (xx-x)**2+(zz-z)**2<810000)
        n=max(T['places'],1); print('  ',k,T['places'],{a:(v if a.startswith(('we had','more at')) else round(v/n)) for a,v in T.items() if a!='places'})
