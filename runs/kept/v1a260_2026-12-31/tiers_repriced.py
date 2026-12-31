"""The best land fighter of each tier as our labs priced it, and as the side's record by pairing would price it ((v+1) x record / old did - 1), at 25-45 minutes; beside what the tier then did for each metal lost in the ten minutes after. python -P tiers_repriced.py <runs>"""
import sys,re,math,collections,sqlite3,statistics as S; sys.path[:0]=['tools']; import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,int(tl or 1),air) for n,m,s,b,a,tl,air in c.execute('select name,cost_m,speed,builder,armed,tl,air from unitdefs')}
AA={'armjeth','armsam','armaak','armyork','corcrash','corsent','coraak','corah','armah','cormist'}
for run in sys.argv[1:]:
    P=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-FAC\] f=(\d+) next',l)
        if not m or int(m[1])<40000: continue
        for k,v,d in re.findall(r'(\w+)=(-?[\d.]+)\(n=[^()]*? did=([\d.]+)\[',l): P[k].append((int(m[1]),float(v),float(d)))
    X,D,last,_=watch.track(run)
    for mi in(25,30,35,40,45):
        t=mi*1800
        if last<t+3600: continue
        PK,PL,k0,l0=(collections.Counter() for _ in range(4)); tk,tl_=collections.Counter(),collections.Counter()
        for f,i,o,tm,k,x,z,bb,kid,kk in D:
            if k not in U or not U[k][1]: continue
            mine=str(kid).lstrip('-').isdigit() and int(kid) in X and X[int(kid)][0]
            if f<t:
                if o: PL[k,kk if kk in U else None]+=U[k][0]; l0[k]+=U[k][0]
                elif mine: PK[kk,k]+=U[k][0]; k0[kk]+=U[k][0]
            elif f<t+18000:
                if o and U[k][3] and not U[k][2]: tl_[U[k][4]]+=U[k][0]
                elif not o and mine and kk in U: tk[U[kk][4]]+=U[k][0]
        rate=sum(k0.values())/max(sum(l0.values()),1); mix=collections.Counter()
        for v in X.values():
            if not v[0] and v[2] in U and U[v[2]][3]:
                j=[q for q in v[3] if q[0]<=t]
                if j and t-j[-1][0]<150: mix[v[2]]+=U[v[2]][0]
        def rec(k):
            c0=U[k][0]; own=(k0[k]+rate*c0)/(l0[k]+c0); s=sum(m*math.log(max((PK[k,e]+own*c0)/(PL[k,e]+c0)/rate,1e-6)) for e,m in mix.items()); return math.exp(s/max(sum(mix.values()),1))
        out=[]
        for tier in(1,2,3):
            q=[]
            for k,v in P.items():
                if k not in U or U[k][4]!=tier or not U[k][1] or U[k][5] or k in AA or U[k][2]: continue
                n=[(a,d) for f,a,d in v if abs(f-t)<4500]
                if n: a=S.median(x[0] for x in n); d=max(S.median(x[1] for x in n),.05); q.append((a,(a+1)*rec(k)/d-1,k,rec(k)))
            if q: b=max(q); n=max(q,key=lambda x:x[1]); out.append(f"T{tier} {b[0]:.1f} {b[2]} -> {n[1]:.1f} {n[2]} (rec {n[3]:.1f}); did {tk[tier]/max(tl_[tier],1):.2f}")
        print(run,mi,' | '.join(out))
