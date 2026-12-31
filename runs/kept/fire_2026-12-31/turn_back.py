"""Fights by unit: from the first 5 s step a mobile ground unit is hurt (health falls) until it is dead or 45 s without a further fall. Its lowest health when it lives, whether it left (300 and more farther from the nearest armed foe within 20 s) and at what health the leaving began; dead or alive by the health it began leaving at. args: to_minute runs.."""
import sys,sqlite3,collections,bisect
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed,air from unitdefs')}
to=float(sys.argv[1])*1800; R=[]
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run); dead={}
    for d in D: dead[d[1]]=d[0]
    M=collections.defaultdict(lambda:[[],[]])
    for i,u in U.items():
        if u[2] in ud and ud[u[2]][1] and not ud[u[2]][2]:
            for q in u[3]:
                if q[0]<=to+3000: M[q[0]//150][0 if u[0] else 1].append((q[1],q[2]))
    for i,u in U.items():
        k=u[2]
        if k not in ud or not ud[k][3] or ud[k][4] or not ud[k][1] or ud[k][2] or k.endswith('com'): continue
        s=0 if u[0] else 1; P=[]; b0=-1
        for q in u[3]:
            if q[0]//150!=b0: P.append(q); b0=q[0]//150
        def near(q): return min((((q[1]-x)**2+(q[2]-z)**2)**.5 for x,z in M[q[0]//150][1-s]),default=5000)
        a=1
        while a<len(P) and P[a][0]<to:
            if P[a][3]>=P[a-1][3]: a+=1; continue
            e=a; j=a+1
            while j<len(P) and P[j][0]-P[e][0]<=1350:
                if P[j][3]<P[j-1][3]: e=j
                j+=1
            die=i in dead and dead[i]-P[min(j,len(P))-1][0]<=300 and j>=len(P)
            left=None
            for g in range(a-1,min(e+1,len(P)-1)):
                d0=near(P[g]); h=min(g+4,len(P)-1)
                if d0<1500 and near(P[h])-d0>=300: left=P[g][3]; break
            R.append((s,ud[k][0],P[a-1][3],die,left,min(q[3] for q in P[a:min(j,len(P))]))); a=j
for s in(0,1):
    X=[r for r in R if r[0]==s]; c=sum(r[1] for r in X); q=lambda Y:sum(r[1] for r in Y)
    print(('OURS','THEIRS')[s],len(X),f'times in a fight, metal {c:.0f}, died {100*q([r for r in X if r[3]])/c:.0f}% | left {100*q([r for r in X if r[4] is not None])/c:.0f}%')
    for lo,hi in((85,101),(60,85),(40,60),(0,40)):
        Y=[r for r in X if r[4] is not None and lo<=r[4]<hi]
        if Y: print(f'   began leaving at {lo}-{min(hi,100)}%: {100*q(Y)/c:.0f}% of the metal, died {100*q([r for r in Y if r[3]])/q(Y):.0f}%')
    Y=[r for r in X if r[4] is None]; print(f'   never left: {100*q(Y)/c:.0f}%, died {100*q([r for r in Y if r[3]])/q(Y):.0f}%')
