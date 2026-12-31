"""Did the killers of our extractors pass a stretch of our line first, with whom of ours there? args: from to radius runs.."""
import sys,re,bisect,sqlite3,statistics as st,collections
sys.path.insert(0,'tools'); import watch
a,b,R=float(sys.argv[1]),float(sys.argv[2]),float(sys.argv[3])
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
ud={n:(m,ar,bu,co) for n,m,ar,bu,co in db.execute('select name,cost_m,armed,builder,static from unitdefs')}
CONTROL='control' in sys.argv
for run in [x for x in sys.argv[4:] if x!='control']:
    U,D,last,H=watch.track(run)
    LN=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-LINE\] f=(\d+) t=\S+ cover=(\d+) .*?\| (.*)',l)
        if m: LN.append((int(m[1]),[(float(x),float(z)) for x,z in re.findall(r'([\d.]+),([\d.]+):w=',m[3])]))
    if CONTROL:
        import random; random.seed(1)
        E=[p for u in U.values() if not u[0] and u[3] for p in u[3][::5]]
        LN=[(f,[tuple(random.choice([q for q in random.sample(E,200) if abs(q[0]-f)<9000] or E)[1:3]) for _ in s]) for f,s in LN]
    F=[(u[2],u[3],[p[0] for p in u[3]]) for u in U.values() if u[0] and u[3] and ud.get(u[2],(0,0,0,0))[1] and not u[2].endswith('com')]
    ds=[d for d in D if d[2] and a*1800<=d[0]<b*1800 and ('mex' in d[4] or 'moho' in d[4]) and d[7]>=100 and str(d[8]).isdigit() and int(d[8]) in U and not U[int(d[8])][0]]
    n=len(ds); passed=0; lead=[]; stood=[]; seen=set(); nstr=[]
    for d in ds:
        P=U[int(d[8])][3]; hit=None
        for p in P:
            if d[0]-1800*3<=p[0]<=d[0]:
                i=bisect.bisect_right([x[0] for x in LN],p[0])-1
                if i<0: continue
                for s in LN[i][1]:
                    if (p[1]-s[0])**2+(p[2]-s[1])**2<=R*R: hit=(p[0],s); break
                if hit: break
        i=bisect.bisect_right([x[0] for x in LN],d[0])-1
        if i>=0: nstr.append(len(LN[i][1]))
        if hit:
            passed+=1; lead.append((d[0]-hit[0])/30)
            m=0
            for k,Q,T in F:
                j=bisect.bisect_right(T,hit[0])-1
                if j>=0 and T[-1]>=hit[0] and (Q[j][1]-hit[1][0])**2+(Q[j][2]-hit[1][1])**2<=R*R: m+=ud[k][0]
            stood.append(m)
    al=[f for f in U.values() if f[0]]
    print('RANDOM PLACES where theirs walk' if CONTROL else 'our line',run,'fell',n,'| killer passed a stretch within',int(R),':',passed,'| s before the extractor fell (median)',round(st.median(lead)) if lead else '-','| fighters of ours there then: none',sum(x==0 for x in stood),'median metal',st.median(stood) if stood else '-','| stretches in the line (median)',st.median(nstr) if nstr else '-')
