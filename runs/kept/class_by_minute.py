# Ground fighters by cost class and quarter of an hour, real 4v4s: metal finished by each side, its share by class, and what each class killed (fighters) for each metal lost
import sys,collections,sqlite3
sys.path.insert(0,'tools'); import watch
C={n:(m,s,a,f) for n,m,s,a,f in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,air from unitdefs')}
fit=lambda x:x in C and C[x][1] and C[x][2] and not C[x][3] and 'com' not in x
c=lambda x:0 if C[x][0]<200 else 1 if C[x][0]<500 else 2 if C[x][0]<1500 else 3
B=collections.Counter(); K=collections.Counter(); L=collections.Counter(); W=((0,10),(10,20),(20,30),(30,45),(45,200))
w=lambda f:next(i for i,(a,b) in enumerate(W) if f<b*1800)
for run in sys.argv[1:]:
    t=watch.track(run)
    if not t: continue
    U,D=t[:2]
    for u in U.values():
        if fit(u[2]) and u[3]: B[not u[0],w(u[3][0][0]),c(u[2])]+=C[u[2]][0]
    for d in D:
        if fit(d[4]) and fit(d[9]): L[not d[2],w(d[0]),c(d[4])]+=C[d[4]][0]; K[bool(d[2]),w(d[0]),c(d[9])]+=C[d[4]][0]
for i,(a,b) in enumerate(W):
    for s in (0,1):
        t=sum(B[s,i,k] for k in range(4)) or 1
        print(f'{a:3}-{b:<3} {("ours","BARb")[s]} {t/1e3:6.0f}k | '+' | '.join(f'{n}: {B[s,i,k]/t:4.0%} trade {K[s,i,k]/L[s,i,k] if L[s,i,k] else 0:4.2f}' for k,n in enumerate(('<200','200-500','-1500','>1500'))),f'| all {sum(K[s,i,k] for k in range(4))/max(sum(L[s,i,k] for k in range(4)),1):.2f}')
