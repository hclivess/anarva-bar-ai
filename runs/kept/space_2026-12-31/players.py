"""Recorded team games (3 to 5 a side): towers standing a side of four at 10, 15, 20, 25 min, their metal, and metal of mobile fighters standing."""
import sqlite3,collections,statistics as S
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
U={n:(m,a,r,s,b) for n,m,a,r,s,b in c.execute('select name,cost_m,armed,range,speed,builder from unitdefs')}
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
end=dict(c.execute('select replay_id,max(f) from d_res group by 1')); R=collections.defaultdict(list); games=set()
for r in end:
    q=T.get(r)
    if not q: continue
    n=collections.Counter(a for a,_ in q.values())
    if len(n)!=2 or min(n.values())<3 or max(n.values())>5: continue
    rows=[x for x in c.execute('select team,def,done_f,died_f from d_unit where replay_id=? and done_f>0',(r,)) if x[0] in q and x[1] in U]
    for M in(10,15,20,25):
        f=M*1800
        if end[r]<f+1800: continue
        for a in n:
            won=next(v[1] for v in q.values() if v[0]==a); k=4/n[a]
            here=[x[1] for x in rows if q[x[0]][0]==a and x[2]<=f and not(x[3] and x[3]<=f)]
            tw=[u for u in here if U[u][1] and not U[u][3] and U[u][2]<3000]; mob=[u for u in here if U[u][1] and U[u][3] and 'com' not in u[3:6]]
            R[M,won].append((len(tw)*k,sum(U[u][0] for u in tw)*k,sum(U[u][0] for u in mob)*k)); games.add(r)
print('games',len(games))
for k in sorted(R,key=str): print(k[0],'min','won' if k[1] else 'lost/unknown',len(R[k]),'towers %.0f, tower metal %.0f, fighters metal %.0f'%tuple(S.median(x[i] for x in R[k]) for i in range(3)), 'tower metal quartiles',[round(x) for x in S.quantiles([x[1] for x in R[k]],n=4)] if len(R[k])>1 else '')
