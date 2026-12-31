"""Share of tier 1 in the fighters made, by 5 minutes: ours, theirs, winners of recorded team games. python -P tier_made.py <runs>"""
import sys,collections,sqlite3,statistics as S; sys.path[:0]=['tools']; import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True); U={n:(m,s,b,a,tl) for n,m,s,b,a,tl in c.execute('select name,cost_m,speed,builder,armed,tl from unitdefs')}
fight=lambda k:k in U and U[k][1] and U[k][3] and not U[k][2]
def line(q): return ' '.join(f"{m}-{m+5}: {q[m][1]/sum(q[m].values()):.0%} of {sum(q[m].values()):.0f}" for m in range(10,45,5) if sum(q[m].values())>0)
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
W=collections.defaultdict(list)
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r,{}); m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    G=collections.defaultdict(collections.Counter)
    for t,k,f in c.execute('select team,def,done_f from d_unit where replay_id=? and done_f>0',(r,)):
        if t in q and q[t][1] and fight(k): G[f//9000*5][int(U[k][4] or 1)]+=U[k][0]
    for mi,x in G.items():
        if sum(x.values())>1000: W[mi].append(x[1]/sum(x.values()))
print('winners, median share of tier 1:',{mi:(f'{S.median(v):.0%}',len(v)) for mi,v in sorted(W.items()) if 10<=mi<=35})
for run in sys.argv[1:]:
    X,D,_,_=watch.track(run)
    for side,n in((1,'ours'),(0,'theirs')):
        G=collections.defaultdict(collections.Counter)
        for v in X.values():
            if bool(v[0])==bool(side) and fight(v[2]): G[v[3][0][0]//9000*5][int(U[v[2]][4] or 1)]+=U[v[2]][0]
        print(run,n,line(G))
