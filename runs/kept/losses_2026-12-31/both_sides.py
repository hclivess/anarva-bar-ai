"""Both sides alike: fighters' metal lost between two minutes, by the odds within 900 (armed ground units and finished towers, the fallen one counted) and by killer; and the metal of fighters each side had
out on average. python -P -X utf8 both_sides.py <from> <to> <run> .."""
import sys,sqlite3,collections,math,bisect
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800
Z={True:[collections.Counter(),collections.Counter(),0,0],False:[collections.Counter(),collections.Counter(),0,0]}
for run in sys.argv[3:]:
    U,D=watch.track(run)[:2]; nt={str(u[1]) for u in U.values() if u[0]}
    at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}
    fi=lambda k:k in I and I[k][1] and not I[k][5] and not I[k][4] and not I[k][2] and not I[k][3]
    F=[k for k,u in U.items() if fi(u[2])]
    snaps=[]; cur=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1 and p[0].isdigit(): cur=[]; snaps.append((int(p[0]),cur))
        elif len(p)>=7 and p[1] in I and I[p[1]][4] and I[p[1]][1] and int(p[6])>=100: cur.append((p[0] in nt,I[p[1]][0],float(p[3]),float(p[4])))
    fr=[s[0] for s in snaps]
    def where(k,f):
        a,P=at[k]; i=bisect.bisect_right(a,f)-1
        return P[i] if i>=0 and f-a[i]<=90 else None
    n=0; av={True:0,False:0}
    for f in range(int(lo),int(hi),900):
        n+=1
        for k in F:
            if where(k,f): av[bool(U[k][0])]+=I[U[k][2]][0]
    for r in D:
        if not lo<=r[0]<hi or not fi(r[4]) or r[7]<100: continue
        s=bool(r[2]); m=I[r[4]][0]; f,x,z=r[0],r[5],r[6]; g={True:0,False:0}
        for k in F:
            p=where(k,f-15)
            if p and math.hypot(p[1]-x,p[2]-z)<=900: g[bool(U[k][0])]+=I[U[k][2]][0]
        for q in snaps[max(0,bisect.bisect_right(fr,f)-1)][1]:
            if math.hypot(q[2]-x,q[3]-z)<=900: g[q[0]]+=q[1]
        od=g[s]/max(g[not s],1); Z[s][0]['under half' if od<.5 else 'half to even' if od<1 else 'even to twice' if od<2 else 'over twice']+=m
        kn=r[9]; kid=int(r[8]) if r[8].isdigit() else None
        c='own side' if kid in U and bool(U[kid][0])==s else 'unknown' if kn not in I else 'plane' if I[kn][5] else 'Commander' if kn.endswith('com') else 'tower' if I[kn][4] else 'ground unit'
        Z[s][1][c]+=m; Z[s][2]+=m
    for s in av: Z[s][3]+=av[s]/n
for s in(True,False):
    z=Z[s]; pc=lambda c:' '.join(f'{k} {v:.0f} ({100*v/z[2]:.0f}%)' for k,v in sorted(c.items(),key=lambda x:-x[1]))
    print('ours' if s else 'BARb',f'lost {z[2]:.0f}, fighters out on average (sum over games) {z[3]:.0f}, lost per metal out {z[2]/z[3]:.2f}\n   odds:',pc(z[0]),'\n   killer:',pc(z[1]))
