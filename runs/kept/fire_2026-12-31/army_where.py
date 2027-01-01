"""Where a side's fighters stand, by two minutes: the share of the way from the grower's base (0) to the enemy's (1), how far off the line between,
how much of it is in its largest body (chained 700), beside the same of the enemy's: python -P -X utf8 army_where.py <run>|ours-bar"""
import os,sys,sqlite3,bisect; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import watch
run=sys.argv[1]; q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,air from unitdefs")}
ok=lambda d:d in U and U[d][2] and not U[d][1] and not U[d][3] and not U[d][4]
if run=='ours-bar':
    N={u:(d,t) for u,d,t in q.execute("select u,def,team from d_unit where replay_id=?",(run,)) if ok(d)}; A,B=(1829,1010),(5034,2805); mine={0,1,2}
    def look(f):
        fs=q.execute("select max(f) from d_pos where replay_id=? and f<=?",(run,f)).fetchone()[0]
        P={}
        for u,x,z in q.execute("select u,x,z from d_pos where replay_id=? and f>? and f<=? order by f",(run,fs-300,fs)): 
            if u in N: P[u]=(x,z)
        return [(N[u][1] in mine,x,z,U[N[u][0]][0],N[u][1]) for u,(x,z) in P.items()]
else:
    T=watch.track(run)[0]; A=(1460,1513); ev=[v for v in T.values() if not v[0] and v[2] in U and U[v[2]][3]]; B=[sum(v[3][0][i] for v in ev)/len(ev) for i in(1,2)]
    W={i:v for i,v in T.items() if ok(v[2])}; F={i:[p[0] for p in v[3]] for i,v in W.items()}
    def look(f):
        o=[]
        for i,v in W.items():
            k=bisect.bisect_right(F[i],f)-1
            if k>=0 and f-F[i][k]<=450: o.append((bool(v[0]),v[3][k][1],v[3][k][2],U[v[2]][0],v[1]))
        return o
L2=(B[0]-A[0])**2+(B[1]-A[1])**2; L=L2**.5; print(run,'bases',A,[round(b) for b in B],'apart',round(L))
def med(S):
    S=sorted(S); t=sum(w for _,w in S)/2; c=0
    for v,w in S:
        c+=w
        if c>=t: return v
    return 0
for m in range(6,27,2):
    o=[]
    for side in(True,False):
        P=[p for p in look(m*1800) if p[0]==side]
        if not P: o.append('none'); continue
        M_=sum(p[3] for p in P); d=[((p[1]-A[0])*(B[0]-A[0])+(p[2]-A[1])*(B[1]-A[1]))/L2 for p in P]; off=[abs((p[1]-A[0])*(B[1]-A[1])-(p[2]-A[1])*(B[0]-A[0]))/L for p in P]
        C=list(range(len(P))); best=0
        while C:
            g=[C.pop()]; j=0
            while j<len(g):
                n=[c for c in C if (P[c][1]-P[g[j]][1])**2+(P[c][2]-P[g[j]][2])**2<490000]; g+=n; C=[c for c in C if c not in n]; j+=1
            best=max(best,sum(P[c][3] for c in g))
        o.append(f'{M_:6.0f} metal at {med(list(zip(d,(p[3] for p in P)))):.2f}, off {med(list(zip(off,(p[3] for p in P)))):5.0f}, one body {best/M_:.0%}')
    print(f'{m:2} min | ours {o[0]} | theirs {o[1]}')
