"""What the winning sides of the fully recorded 4v4s had finished by a minute: plants, how many of them aircraft plants, their metal, the fighters', the constructors'. python -I -X utf8 winners_plants.py"""
import sqlite3,statistics as st,collections
D=sqlite3.connect('runs/replays_deep.db'); R=sqlite3.connect('runs/replays.db')
U={r[0]:r[1:] for r in D.execute('select name,cost_m,factory,static,armed,builder,air,tl from unitdefs')}
have={r[0] for r in D.execute('select distinct replay_id from d_unit')}
rows=[]; mp=[]
AIR={'armap','corap','legap'}
for rid,m in R.execute("select id,map from replays where format='4v4'").fetchall():
    if rid not in have: continue
    win={t for t,w in R.execute('select team,won from teams where replay_id=?',(rid,)) if w}
    if len(win)!=4: continue
    L=[(d,t,dn) for d,t,dn in D.execute('select def,team,done_f from d_unit where replay_id=?',(rid,)) if t in win and d in U and dn and not d.endswith('com')]
    o={}
    for mi in(3,5,8,10):
        S=[(d,t) for d,t,dn in L if 0<dn<=mi*1800]; P=[x for x in S if U[x[0]][1]]; met=lambda f: sum(U[d][0] for d,_ in S if f(d))
        o[mi]=(len(P),met(lambda d:U[d][1]),sum(d in AIR for d,_ in P),met(lambda d:U[d][3] and not U[d][2] and not U[d][1]),max(collections.Counter(t for _,t in P).values(),default=0),met(lambda d:U[d][4] and not U[d][1]))
    rows.append(o); mp.append(m)
print(len(rows),'winning 4v4 sides',collections.Counter(mp).most_common(6))
for mi in(3,5,8,10):
    q=lambda i:[round(x) for x in st.quantiles([r[mi][i] for r in rows],n=4)]
    print(f'{mi}:00 plants',q(0),'their metal',q(1),'| fighters metal',q(3),'| constructors',q(5),'| most plants of one',q(4),'| aircraft plants',sorted(collections.Counter(r[mi][2] for r in rows).items()))
