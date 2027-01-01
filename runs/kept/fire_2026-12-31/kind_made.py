"""Which book tells best which kind of fighter of ours does well in the next 5 minutes. At each 5 minutes of a game, for each pair of our ground fighter kinds with metal made before and after: told better by (a) killed/lost as the lab reads it now (one unit's metal at the army's rate added to both), (b) killed per metal made (same one unit's prior), (c) killed less lost per metal made; against what came: killed per metal standing or made in the next 5 minutes, and that less the metal lost. Kills by the last hit, plain metal. args: runs"""
import sys,collections,itertools; sys.path.insert(0,'tools'); import watch,live,indicators as I
F=live.deffacts(); R=collections.defaultdict(lambda:[0,0]); W=1800*5
for run in sys.argv[1:]:
    U,D,last,h=watch.track(run); dead={r[1]:r[0] for r in D}
    ok=lambda k:k in F and I.cls(k,F[k])=='fighters' and not F[k]['air']
    mk=[(v[3][0][0],v[2],u) for u,v in U.items() if v[0] and v[3] and ok(v[2])]
    ev=[]
    for f,t,d,x,z,bt,kt,kd in live.track_deaths(run):
        if bt<100 or d not in F: continue
        if t<4 and ok(d): ev.append((f,d,0,F[d]['cost']))
        if t>=4 and kd in F and ok(kd): ev.append((f,kd,1,F[d]['cost']))
    for T in range(W*2,last-W//2,W):
        made=collections.Counter();K=collections.Counter();L=collections.Counter();k2=collections.Counter();l2=collections.Counter();base=collections.Counter()
        for f,k,u in mk:
            c=F[k]['cost']
            if f<T: made[k]+=c
            if f<T+W and dead.get(u,1e9)>T: base[k]+=c
        for f,k,w,c in ev:
            if f<T: (K if w else L)[k]+=c
            elif f<T+W: (k2 if w else l2)[k]+=c
        sK,sL,sM=sum(K.values()),sum(L.values()),sum(made.values())
        if not sM or not sK or not sL: continue
        A={};B={};C={};X={};Y={}
        for k in made:
            c=F[k]['cost']
            if base[k]<500 or made[k]<300: continue
            A[k]=(K[k]+c*(sK/sL)**.5)/(L[k]+c*(sL/sK)**.5)/(sK/sL); B[k]=(K[k]+c*sK/sM)/(made[k]+c); C[k]=(K[k]-L[k]+c*(sK-sL)/sM)/(made[k]+c)
            X[k]=k2[k]/base[k]; Y[k]=(k2[k]-l2[k])/base[k]
        for a,b in itertools.combinations(A,2):
            w=min(base[a],base[b])
            for n,S in(('a killed/lost',A),('b killed/made',B),('c net/made',C)):
                for m,Q in(('kills',X),('net',Y)):
                    if S[a]!=S[b] and Q[a]!=Q[b]:
                        g=(S[a]>S[b])==(Q[a]>Q[b]); R[n,m][0]+=g; R[n,m][1]+=1; R[n,m+' weighed'][0]+=w*g; R[n,m+' weighed'][1]+=w
for k,(g,n) in sorted(R.items()): print(k,f"{100*g/n:.0f}% right of {n:.0f}")
