"""Armed units of either side with a mobile ground foe within the range of their ground weapon, 5 s steps: how many hit anything in that step, by kind and by how long the foe has been in range. The range is the unit table's, checked by where its hits really were made (95th percentile of the distance at a hit). args: to_minute runs.."""
import sys,sqlite3,collections,bisect
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed,range,air from unitdefs')}
to=float(sys.argv[1])*1800; G=[]; far=collections.defaultdict(list)
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run); hit=collections.defaultdict(set)
    TT={i:[q[0] for q in u[3]] for i,u in U.items()}
    def pos(i,f):
        j=bisect.bisect_right(TT[i],f)-1; return U[i][3][j] if j>=0 and TT[i][-1]>=f-150 else None
    for t in range(4):
        f=0
        for l in open(f'runs/{run}/g00/tape_{t}.txt',encoding='utf8',errors='replace'):
            if l[:4]=='E 3 ':
                f=int(l.split()[2])
                if f>to: break
            elif l[:4]=='E 9 ' or l[:5]=='E 17 ':
                q=l.split(); v,a=int(q[2]),int(q[3])
                if a not in U or v not in U or (q[1]=='17' and U[a][1]!=t): continue
                hit[a,f//150].add(v)
                if ud.get(U[v][2],(0,)*6)[5]==0:
                    p,q2=pos(a,f),pos(v,f)
                    if p and q2: far[U[a][2]].append(((p[1]-q2[1])**2+(p[2]-q2[2])**2)**.5)
    G.append((U,TT,hit))
R={k:sorted(v)[int(.95*len(v))] for k,v in far.items() if len(v)>=15}
S=[collections.defaultdict(lambda:[0,0]) for _ in(0,1)]; T=[collections.defaultdict(lambda:[0,0]) for _ in(0,1)]
for U,TT,hit in G:
    M=collections.defaultdict(lambda:[[],[]])
    for i,u in U.items():
        k=u[2]
        if k not in ud or k.endswith('com') or not ud[k][3]: continue
        for q in u[3]:
            if q[0]<=to: M[q[0]//150][0 if u[0] else 1].append((i,k,q))
    since={}
    for b in sorted(M):
        for s in(0,1):
            foes=[q for _,k,q in M[b][1-s] if not ud[k][5]]
            for i,k,q in {x[0]:x for x in M[b][s]}.values():
                if k not in R or ud[k][5] or not ud[k][1] or ud[k][2]: continue
                r=min(R[k],ud[k][4] or R[k])
                if any((q[1]-e[1])**2+(q[2]-e[2])**2<=r*r for e in foes):
                    n=since[i]=since.get(i,0)+1; h=bool(hit.get((i,b)) or hit.get((i,b+1)))
                    S[s][k][0]+=1; S[s][k][1]+=h; T[s][min(n,4)][0]+=1; T[s][min(n,4)][1]+=h
                else: since.pop(i,None)
for s in(0,1):
    n=sum(x[0] for x in S[s].values()); h=sum(x[1] for x in S[s].values())
    print(('OURS','THEIRS')[s],n,f'steps with a foe in real range, hit something {100*h/max(1,n):.0f}%','| by 5 s step in range',{('1st','2nd','3rd','later')[k-1]:f'{x[0]}: {100*x[1]/x[0]:.0f}%' for k,x in sorted(T[s].items())})
    print('   ',[(k,x[0],f'{100*x[1]/x[0]:.0f}%') for k,x in sorted(S[s].items(),key=lambda y:-y[1][0])[:14]])
