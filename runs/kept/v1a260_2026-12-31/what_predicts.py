"""Which measure of a kind predicts what it kills for each metal lost, from 14:00, each side's kinds ranked within each game: dps and health as our own lab line has them (their kinds from the mix list). python -P what_predicts.py <runs>"""
import sys,re,collections,sqlite3,statistics as S,math; sys.path[:0]=['tools']; import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,tl,r,hp,air) for n,m,s,b,a,tl,r,hp,air in c.execute('select name,cost_m,speed,builder,armed,tl,range,hp,air from unitdefs')}
def ranks(v):
    o=sorted(range(len(v)),key=lambda i:v[i]); return {i:r for r,i in enumerate(o)}
def rho(a,b): x,y=ranks(a),ranks(b); n=len(a); return 1-6*sum((x[i]-y[i])**2 for i in range(n))/(n*(n*n-1))
M={'square law: sqrt(dps hp)/cost':lambda m,d,h,r:math.sqrt(d*h)/m,'one at a time: dps hp/cost':lambda m,d,h,r:d*h/m,'range':lambda m,d,h,r:r,'cost':lambda m,d,h,r:m,'square x range':lambda m,d,h,r:math.sqrt(d*h)/m*r,'health/cost':lambda m,d,h,r:h/m,'dps/cost':lambda m,d,h,r:d/m}
A=collections.defaultdict(list)
for run in sys.argv[1:]:
    dps=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if '[ANV-FAC]' in l:
            for k,d in re.findall(r'(\w+)x[\d.]+\(dps=([\d.]+)',l): dps[k].append(float(d))
            for k,d in re.findall(r'(\w+)=-?[\d.]+\(n=[^()]*? dps=([\d.]+)',l): dps[k].append(float(d))
    X,D,_,_=watch.track(run)
    for side in(1,0):
        kill,lost=collections.Counter(),collections.Counter()
        for f,i,o,tm,k,x,z,b,kid,kk in D:
            if f<25200 or k not in U or not U[k][1]: continue
            if bool(o)==bool(side): lost[k]+=U[k][0]
            elif str(kid).lstrip('-').isdigit() and int(kid) in X and bool(X[int(kid)][0])==bool(side): kill[kk]+=U[k][0]
        K=[k for k in lost if lost[k]>=2000 and U[k][3] and not U[k][2] and not U[k][7] and k in dps and S.median(dps[k])>0]
        if len(K)<6: continue
        t=[kill[k]/lost[k] for k in K]
        for n,g in M.items(): A[n,side].append(rho([g(U[k][0],S.median(dps[k]),U[k][6],U[k][5]) for k in K],t))
        A['kinds',side].append(len(K))
for n in ['kinds']+list(M): print(f"{n:32} ours {[round(x,2) for x in A[n,1]]} mean {S.mean(A[n,1]):.2f} | theirs {[round(x,2) for x in A[n,0]]} mean {S.mean(A[n,0]):.2f}")
