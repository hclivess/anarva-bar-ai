# how players bring down a strong tier 2 unit: from the start of its last fight (no hit for 20 s before) to its death: seconds, attackers, their metal, how many outrange it, what they lost to it in that time
import sqlite3,collections,statistics as S
d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
C={r[0]:r[1:] for r in d.execute('select name,cost_m,range,static from unitdefs')}
for name in('armmav','corcan','armfboy','corsumo','armzeus'):
    V=d.execute("select replay_id,u,died_f from d_unit where def=? and died_f>0 and killer_u is not null",(name,)).fetchall()
    R=[]
    for rid in {v[0] for v in V}:
        D={u:(k,t,x) for u,k,t,x in d.execute('select u,def,team,died_f from d_unit where replay_id=?',(rid,))}
        kill=collections.defaultdict(list)
        for u,ku,f in d.execute('select u,killer_u,died_f from d_unit where replay_id=? and died_f>0',(rid,)): kill[ku].append((f/30,u))
        want={v[1]:v[2]/30 for v in V if v[0]==rid}; hits=collections.defaultdict(list)
        for s,a,v,g in d.execute('select sec,att_u,vic_u,dmg from d_dmg where replay_id=?',(rid,)):
            if v in want and a in D and D[a][1]!=D[v][1]: hits[v].append((s,a,g))
        for u,t in want.items():
            h=sorted(x for x in hits[u] if x[0]<=t+1); 
            if not h: continue
            i=len(h)-1
            while i>0 and h[i][0]-h[i-1][0]<=20: i-=1
            A={x[1] for x in h[i:]}; c=[C.get(D[a][0],(0,0,0)) for a in A]
            R.append((t-h[i][0],len(A),sum(x[0] for x in c)/C[name][0],sum(x[1]>C[name][1] for x in c)/len(c),sum(C.get(D[v][0],(0,))[0] for s,v in kill[u] if s>=h[i][0]-20)/C[name][0]))
    if R:
        m=[round(S.median(x[i] for x in R),1) for i in range(5)]
        print(f'{name}: {len(R)} deaths | last fight {m[0]} s, {m[1]} attackers worth {m[2]}x its cost, {100*S.mean(x[3] for x in R):.0f}% of them outrange it, lost to it meanwhile {S.mean(x[4] for x in R):.2f}x its cost | by 1 attacker {100*sum(x[1]==1 for x in R)/len(R):.0f}%, 3 or more {100*sum(x[1]>=3 for x in R)/len(R):.0f}%')
