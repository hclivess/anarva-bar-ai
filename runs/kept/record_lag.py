# Is a kind's trading record so far (killed / lost, one unit of it taken as at the army's rate) a fair forecast of its next ten minutes, for dear kinds as for cheap ones?
# By the last shot, over real 4v4s. `log2`: the record over what came after; above 0 it flattered. Usage: record_lag.py <run>...
import sys,math,collections,sqlite3
sys.path.insert(0,'tools'); import live,watch
C={n:(m+e/70,s,a) for n,m,e,s,a in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,cost_e,speed,armed from unitdefs')}
rows=[]
for run in sys.argv[1:]:
    try: U,D,last=watch.track(run)[:3]
    except Exception as e: print(run,e); continue
    for T in range(20,70,5):
        a,b=T*1800,(T+10)*1800
        if b>last: break
        R=collections.defaultdict(lambda:[0,0,0,0,0])
        for d in D:
            f=d[0]; i=0 if f<a else 2 if f<b else None
            if i is None: continue
            if not d[2] and d[9] in C and C[d[9]][1]: R[d[9]][i]+=C.get(d[4],(0,))[0]
            if d[2] and d[4] in C and C[d[4]][1] and C[d[4]][2]: R[d[4]][i+1]+=C[d[4]][0]
        al=[sum(r[i] for r in R.values()) for i in range(4)]
        if min(al)<=0: continue
        for k,r in R.items():
            o=C[k][0]
            if not C[k][2] or r[3]+r[1]<1*o or r[2]+r[3]<3*o: continue
            A0,A1=al[0]/al[1],al[2]/al[3]
            rec=(r[0]+A0*o)/(r[1]+o)/A0; aft=(r[2]+A1*o)/(r[3]+o)/A1
            rows.append((o,rec,aft,k,run,T))
def show(n,x):
    if x:
        l=sorted(math.log2(q[1]/q[2]) for q in x); print(f'{n:26} {len(x):4} cases  record {2**(sum(math.log2(q[1]) for q in x)/len(x)):.2f}  after {2**(sum(math.log2(q[2]) for q in x)/len(x)):.2f}  log2 median {l[len(l)//2]:+.2f}')
for lo,hi in ((0,200),(200,500),(500,1000),(1000,2500),(2500,1e9)): show(f'worth {lo}-{hi:.0f}',[q for q in rows if lo<=q[0]<hi])
show('record over 1.5',[q for q in rows if q[1]>1.5]); show('  and worth over 1000',[q for q in rows if q[1]>1.5 and q[0]>1000]); show('record under 0.67',[q for q in rows if q[1]<.67])
show('Fatboy',[q for q in rows if q[3]=='armfboy'])
