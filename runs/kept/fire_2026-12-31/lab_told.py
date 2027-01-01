"""The factory's forecast of a fighter against what it did: for each ground kind in `[ANV-FAC]`'s candidates, the median worth told (v) over its plant's own median of that look (1 = as good as the others weighed with it), and metal killed per metal raised of that kind over the same games, likewise over the others' mean in the plant; the rank agreement, and of reach and price with both. Kinds of 3,000 metal raised and more. args: runs"""
import sys,re,collections,sqlite3,statistics as st; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed,range,air from unitdefs')}
mob=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not ud[k][4] and not k.endswith('com')
V=collections.defaultdict(list);R=collections.Counter();K=collections.Counter();pair=collections.Counter()
for run in sys.argv[1:]:
    U,D,last,h=watch.track(run)
    for u,v in U.items():
        if v[0] and mob(v[2]): R[v[2]]+=ud[v[2]][0]
    for d in D:
        if not d[2] and d[9] and mob(d[9]) and d[4] in ud and d[7]>=100: K[d[9]]+=ud[d[4]][0]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if '[ANV-FAC]' not in l: continue
        c=[(a,float(b)) for a,b in re.findall(r'\b([a-z]+)=(-?[\d.]+)\(n=',l) if mob(a)]
        if len(c)<2: continue
        m=st.median(b for a,b in c)
        if m<=0: continue
        for a,b in c: V[a].append(b/m)
def rank(x):
    o=sorted(range(len(x)),key=lambda i:x[i]); r=[0]*len(x)
    for p,i in enumerate(o): r[i]=p
    return r
def rho(a,b): a,b=rank(a),rank(b); n=len(a); return 1-6*sum((x-y)**2 for x,y in zip(a,b))/(n*(n*n-1))
Q=[k for k in V if R[k]>=3000 and len(V[k])>=20]; told=[st.median(V[k]) for k in Q]; did=[K[k]/R[k] for k in Q]; rg=[ud[k][3] for k in Q]; co=[ud[k][0] for k in Q]
print(len(Q),'kinds; rank agreement: told v did',round(rho(told,did),2),'| reach v did',round(rho(rg,did),2),'| price v did',round(rho(co,did),2),'| reach v told',round(rho(rg,told),2),'| price v told',round(rho(co,told),2))
for k in sorted(Q,key=lambda k:-R[k])[:26]: print(f'{k:12} reach {ud[k][3]:5.0f} cost {ud[k][0]:5.0f} raised {R[k]:7.0f} told {st.median(V[k]):5.2f} of the others, killed {K[k]/R[k]:.2f} a metal')
