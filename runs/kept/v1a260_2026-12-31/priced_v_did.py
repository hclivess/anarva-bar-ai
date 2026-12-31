"""Each fighter kind of ours made from 15:00: the value its lab priced it at (median v) beside what it did: metal killed for each metal of it lost, and killed for each metal of it made. python -P priced_v_did.py <runs>"""
import sys,re,collections,sqlite3,statistics as S; sys.path[:0]=['tools']; import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,tl,r,bt,air) for n,m,s,b,a,tl,r,bt,air in c.execute('select name,cost_m,speed,builder,armed,tl,range,buildtime,air from unitdefs')}
fight=lambda k:k in U and U[k][1] and U[k][3] and not U[k][2]
def ranks(v): return {i:r for r,i in enumerate(sorted(range(len(v)),key=lambda i:v[i]))}
def rho(a,b):
    x,y=ranks(a),ranks(b); n=len(a); return 1-6*sum((x[i]-y[i])**2 for i in range(n))/(n*(n*n-1))
P=[]
for run in sys.argv[1:]:
    V=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-FAC\] f=(\d+) next (\w+) fighter v=([\d.-]+)',l)
        if m and int(m[1])>=27000: V[m[2]].append(float(m[3]))
    X,D,_,_=watch.track(run); kill=collections.Counter(); lost=collections.Counter(); made=collections.Counter()
    for v in X.values():
        if v[0] and fight(v[2]) and v[3][0][0]>=27000: made[v[2]]+=U[v[2]][0]
    for f,i,o,tm,k,x,z,b,kid,kk in D:
        if f<27000 or k not in U: continue
        if o: lost[k]+=U[k][0] if fight(k) else 0
        elif str(kid).lstrip('-').isdigit() and int(kid) in X and X[int(kid)][0]: kill[kk]+=U[k][0]*float(b or 100)/100
    R=[(S.median(V[k]),kill[k]/lost[k],made[k],k,kill[k]/made[k]) for k in V if made[k]>=1500 and lost[k]>=1000 and len(V[k])>=3 and not U[k][7]]
    if len(R)>3: print(run,len(R),'kinds; rank agreement of price with killed per lost',round(rho([r[0] for r in R],[r[1] for r in R]),2))
    P+=[(run,)+r for r in R]
K=collections.defaultdict(list)
for r in P: K[r[4]].append(r)
for k,v in sorted(K.items(),key=lambda x:-sum(r[3] for r in x[1]))[:22]:
    m=sum(r[3] for r in v); print(f"{k:10} T{U[k][4]} range {U[k][5]:.0f} cost {U[k][0]:.0f}: made {m:.0f} in {len(v)}, priced {S.mean(r[1] for r in v):.1f}, killed per lost {sum(r[2]*r[3] for r in v)/m:.2f}, per made {sum(r[5]*r[3] for r in v)/m:.2f}")
