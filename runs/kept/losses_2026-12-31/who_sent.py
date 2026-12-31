"""Our fighters that fell, by the last order the replay gave them (file:line ^scope) and the odds within 900, in metal. The order files: decide --orders. python -P -X utf8 who_sent.py <from> <to> <dir with ord_<run>_<t>.txt> <run> .."""
import sys,sqlite3,collections,math,bisect,re
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800; A=collections.defaultdict(lambda:[0,0,0]); L=collections.defaultdict(collections.Counter)
fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4,5))
for run in sys.argv[4:]:
    U,D=watch.track(run)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}; F=[k for k,u in U.items() if fi(u[2])]
    S=collections.defaultdict(list)
    for t in range(4):
        for l in open(f'{sys.argv[3]}/ord_{run}_{t}.txt',encoding='utf8',errors='replace'):
            m=re.match(r'\[f=0*(-?\d+)\] (\d+) (\d+) .*?~(\S+?):(\d+)(?: \^(\S+))? @(\S*)',l)
            if m: S[int(m[3])].append((int(m[1]),m[4].split('/')[-1],int(m[5]),m[6] or '-',m[7]))
    def where(k,f):
        a,P=at[k]; i=bisect.bisect_right(a,f)-1
        return P[i] if i>=0 and f-a[i]<=90 else None
    for r in D:
        if not r[2] or not lo<=r[0]<hi or not fi(r[4]) or r[7]<100: continue
        f,x,z=r[0],r[5],r[6]; g=[0,0]
        for k in F:
            p=where(k,f-15)
            if p and math.hypot(p[1]-x,p[2]-z)<=900: g[0 if U[k][0] else 1]+=I[U[k][2]][0]
        s=S.get(int(r[1]),[]); j=bisect.bisect_left([q[0] for q in s],f)-1
        while j>=0 and s[j][1]=='game.rs': j-=1
        key=f'{s[j][1]}:{s[j][2]}' if j>=0 else 'none found'; v=A[key]; m=I[r[4]][0]; v[0]+=m; v[1]+=1; v[2]+=m if g[0]<.5*g[1] else 0
        if j>=0: L[key][f'{s[j][1]}:{s[j][2]}']+=m
T=sum(v[0] for v in A.values()); U_=sum(v[2] for v in A.values()); print('lost',T,'of it at under half',U_)
for k,v in sorted(A.items(),key=lambda x:-x[1][2])[:14]: print(f'{k:26} lost {v[0]:5} ({v[1]}) under half {v[2]:5} = {100*v[2]/max(v[0],1):.0f}% of its own, {100*v[2]/U_:.0f}% of all',dict(L[k].most_common(3)))
