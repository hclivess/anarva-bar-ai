# Which record of a kind foretells it: destroyed for each metal LOST (did_rel as installed) or for each metal BUILT (lost and still standing)? Our side, real 4v4s, every 5 min from 10:00.
# Truth A: what the units of the kind finished in the next 5 min killed over their whole life (fighters, metal) for their cost. Truth B: killed / lost by the kind in the next 10 min. All relative to all our
# ground fighters in the same window. Records take one unit at the army's rate, as the code. The last shot takes the kill. Usage: record_base.py <run>...
import sys,math,collections,sqlite3
sys.path.insert(0,'tools'); import watch,live
from price_close import agree
C={n:(m+e/70) for n,m,e,s,a,f in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,cost_e,speed,armed,air from unitdefs') if s and a and not f and 'com' not in n[3:6]}
P=[]; big=[]
for run in sys.argv[1:]:
    t=watch.track(run)
    if not t: continue
    U,D,last=t[:3]; born={i:(u[3][0][0],u[2]) for i,u in U.items() if u[0] and u[3] and u[2] in C}
    life=collections.Counter(); K=[]; L=[]
    for d in D:
        if not d[2] and d[4] in C and d[9] in C:
            K.append((d[0],d[9],C[d[4]]))
            try: life[int(d[8])]+=C[d[4]]
            except ValueError: pass
        if d[2] and d[4] in C: L.append((d[0],d[4],C[d[4]]))
    for T in range(10,120,5):
        a,b,c=T*1800,(T+5)*1800,(T+10)*1800
        if c+9000>last: break
        S=lambda X,lo,hi:sum((collections.Counter({k:m}) for f,k,m in X if lo<=f<hi),collections.Counter())
        k0,l0,k1,l1=S(K,0,a),S(L,0,a),S(K,a,c),S(L,a,c)
        made=collections.Counter(); nw=collections.Counter(); nk=collections.Counter()
        for i,(f,k) in born.items():
            if f<a: made[k]+=C[k]
            elif f<b: nw[k]+=C[k]; nk[k]+=life[i]
        K0,L0,M0=sum(k0.values()),sum(l0.values()),sum(made.values())
        if min(K0,L0,M0,sum(nw.values()),sum(nk.values()),sum(k1.values()),sum(l1.values()))<=0: continue
        for k in made:
            o=C[k]; ra=K0/L0; rb=K0/M0
            r1=(k0[k]+ra*o)/(l0[k]+o)/ra; r2=(k0[k]+rb*o)/(made[k]+o)/rb; up=max(made[k]-l0[k],0); r3=(k0[k]+ra*(o+up))/(l0[k]+o+up)/ra
            A=(nk[k]+o*(q:=sum(nk.values())/sum(nw.values())))/(nw[k]+o)/q if nw[k]>=3*o else None
            B=(k1[k]+o*(q:=sum(k1.values())/sum(l1.values())))/(l1[k]+o)/q if max(l1[k],k1[k])>=3*o else None
            P.append((r1,r2,A,B,k,run,T,nw[k],r3,min(r1,1)))
def line(n,R,i):
    R=[r for r in R if r[i]]
    if len(R)<10: return
    lg=lambda j:[math.log2(r[j]) for r in R]
    err=lambda j:sorted(abs(x-y) for x,y in zip(lg(j),lg(i)))[len(R)//2]
    print(f'{n}: {len(R)} cases | by lost: agreement {agree(lg(0),lg(i)):+.2f}, median miss x{2**err(0):.2f} | by built: {agree(lg(1),lg(i)):+.2f}, x{2**err(1):.2f} | standing as the army: {agree(lg(8),lg(i)):+.2f}, x{2**err(8):.2f} | (lost, never over 1: {agree(lg(9),lg(i)):+.2f}, x{2**err(9):.2f}) | no record at all (1.0): x{2**sorted(abs(y) for y in lg(i))[len(R)//2]:.2f}')
for i,n in ((2,'A life kills of the next built'),(3,'B killed/lost in the next 10 min')):
    line(n,P,i); line('   where the record by lost is over 2',[p for p in P if p[0]>2],i); line('   kinds over 1,000 metal',[p for p in P if C[p[4]]>1000],i)
q=[p for p in P if p[0]>2 and p[2]]; g=lambda j:2**(sum(math.log2(p[j]) for p in q)/len(q)); print(f'of {len(q)} records over 2 by lost: told {g(0):.2f}, by built {g(1):.2f}, standing as the army {g(8):.2f}, truth A {g(2):.2f}')
for lo,hi in ((0,.25),(.25,.5),(.5,1),(1,2),(2,99)):
    for j,n in ((0,'by lost'),(8,'standing')):
        q=[p for p in P if lo<=p[j]<hi and p[2]]
        if q: print(f'  {n:9} told {lo}-{hi}: {len(q):3} cases, told {2**(sum(math.log2(p[j]) for p in q)/len(q)):.2f}, truth A {2**(sum(math.log2(p[2]) for p in q)/len(q)):.2f}')
# by halves of the games, so that a choice made on one is seen on the other
for h in (0,1):
    runs=sorted({p[5] for p in P})[h::2]; line(f'games {" ".join(runs)}',[p for p in P if p[5] in runs],2)
