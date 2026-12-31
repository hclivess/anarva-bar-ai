"""At 20, 25, 30 and 35 minutes: which number known then ranks our kinds as they trade (killed per metal lost) in the ten minutes after. The lab's price per metal, its fight part per cost, the exchange logged against their mix (top three pairings), and the kind's record so far, pooled over our four players with one unit at the army's rate as prior. python -P what_foretells.py <runs>"""
import math,sys,re,collections,sqlite3,statistics as S; sys.path[:0]=['tools']; import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,tl,air) for n,m,s,b,a,tl,air in c.execute('select name,cost_m,speed,builder,armed,tl,air from unitdefs')}
def ranks(v):
    o=sorted(range(len(v)),key=lambda i:v[i]); return {i:r for r,i in enumerate(o)}
def rho(a,b): x,y=ranks(a),ranks(b); n=len(a); return 1-6*sum((x[i]-y[i])**2 for i in range(n))/(n*(n*n-1))
A=collections.defaultdict(list); tiers=[]
for run in sys.argv[1:]:
    P=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-FAC\] f=(\d+) next',l)
        if not m: continue
        for k,v,r in re.findall(r'(\w+)=(-?[\d.]+)\((n=[^()]*)\)',l):
            q=dict(re.findall(r'\b(cost|fight)=(-?[\d.]+)',r)); d=re.search(r'did=([\d.]+)\[([^\]]*)',r)
            if not d or 'fight' not in q: continue
            w=[(float(a),min(float(e),10) if e!='inf' else 10) for a,e in re.findall(r':([\d.]+):[\d.]+:[\d.]+/[\d.]+@([\d.]+|inf)',d[2])]
            P[k].append((int(m[1]),float(v),float(q['fight'])/float(q['cost']),sum(a*e for a,e in w)/max(sum(a for a,_ in w),1e-9),float(d[1])))
    X,D,last,_=watch.track(run)
    def trade(a,b):
        k_,l_=collections.Counter(),collections.Counter()
        for f,i,o,tm,k,x,z,bb,kid,kk in D:
            if not a<=f<b or k not in U or not U[k][1]: continue
            if o: l_[k]+=U[k][0]
            elif str(kid).lstrip('-').isdigit() and int(kid) in X and X[int(kid)][0]: k_[kk]+=U[k][0]
        return k_,l_
    for mi in(20,25,30,35):
        t=mi*1800
        if last<t+9000: continue
        k0,l0=trade(0,t); k1,l1=trade(t,t+18000); rate=sum(k0.values())/max(sum(l0.values()),1)
        near={k:[p for p in v if t-3600<=p[0]<t+3600] for k,v in P.items()}
        K=[k for k in l1 if k in U and l1[k]>=1000 and U[k][3] and not U[k][2] and not U[k][5] and near.get(k)]
        if len(K)<6: continue
        y=[k1[k]/l1[k] for k in K]; c0=lambda k:U[k][0]
        for n,g in(('price',1),('fight per cost',2),('logged exchange',3)): A[n].append(rho([S.median(p[g] for p in near[k]) for k in K],y))
        # by pairing: what each kind did against each of theirs, side-wide, over what they field at t; one unit at the army's rate known before
        PK,PL=collections.Counter(),collections.Counter()
        for f,i,o,tm,k,x,z,bb,kid,kk in D:
            if f>=t or k not in U or not U[k][1]: continue
            if o: PL[k,kk if kk in U else None]+=U[k][0]
            elif str(kid).lstrip('-').isdigit() and int(kid) in X and X[int(kid)][0]: PK[kk,k]+=U[k][0]
        mix=collections.Counter()
        for v in X.values():
            if not v[0] and v[2] in U and U[v[2]][3]:
                j=[q for q in v[3] if q[0]<=t]
                if j and t-j[-1][0]<150: mix[v[2]]+=U[v[2]][0]
        def pair(k,mode):
            s=w=0
            for e,m in mix.items():
                a_,b_=PK[k,e],PL[k,e]; x=(a_+rate*c0(k))/(b_+c0(k))/rate; wt=m*(a_+b_+c0(k)) if mode else m
                s+=wt*math.log(x); w+=wt
            return math.exp(s/w) if w else 1
        def pair2(k,mode):
            s=w=0; own=(k0[k]+rate*c0(k))/(l0[k]+c0(k))
            for e,m in mix.items():
                a_,b_=PK[k,e],PL[k,e]; x=(a_+own*c0(k))/(b_+c0(k))/rate; wt=m*(a_+b_+c0(k)) if mode else m
                s+=wt*math.log(x); w+=wt
            return math.exp(s/w) if w else 1
        for n,mo in(('price x pairs from kind, their metal',0),('price x pairs from kind, traded too',1)): A[n].append(rho([S.median(p[1] for p in near[k])*pair2(k,mo) for k in K],y))
        for n,mo in(('spread of pairs from kind',0),): q=sorted(pair2(k,mo) for k in K); A[n].append(q[-1]/q[0]); A['lowest, highest '+run].append(q[0]); A['lowest, highest '+run].append(q[-1])
        for n,mo in(('price x pairs, by their metal',0),('price x pairs, by metal traded too',1)): A[n].append(rho([S.median(p[1] for p in near[k])*pair(k,mo) for k in K],y))
        for n,mo in(('spread of pairs, by their metal',0),('spread of pairs, traded too',1)):
            q=sorted(pair(k,mo) for k in K); A[n].append(q[-1]/q[0])
        q=sorted((k0[k]+rate*c0(k))/(l0[k]+c0(k))/rate for k in K); A['spread of one record'].append(q[-1]/q[0])
        rec=lambda k:(k0[k]+rate*c0(k))/(l0[k]+c0(k))
        A['record so far, pooled'].append(rho([rec(k) for k in K],y)); A['price x record'].append(rho([S.median(p[1] for p in near[k])*rec(k) for k in K],y)); A['tier'].append(rho([(U[k][4] or 1)+U[k][0]/1e5 for k in K],y)); A['kinds'].append(len(K))
for n,v in A.items(): print(f"{n:36} n={len(v)} mean {S.mean(v):.2f}  above zero {sum(x>0 for x in v)}  {[round(x,1) for x in v]}")
