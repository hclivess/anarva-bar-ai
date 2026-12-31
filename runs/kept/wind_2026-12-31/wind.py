"""Winners of recorded team games at 15 min, a player: wind, tidal and solar generators standing, by the map's mean wind."""
import sqlite3,collections,statistics as S
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
print([x[1] for x in c.execute('pragma table_info(d_res)')],[x[1] for x in c.execute('pragma table_info(d_meta)')][:14])
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
mp=dict(c.execute('select replay_id,map from d_meta').fetchall()) if 'map' in [x[1] for x in c.execute('pragma table_info(d_meta)')] else {}
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r)
    if not q: continue
    m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    N=sum(1 for v in q.values() if v[1])
    if not N: continue
    wd=[x[0] for x in c.execute('select wind from d_res where replay_id=? and f<27000 and wind is not null',(r,))]
    k=collections.Counter()
    for t,d,b in c.execute('select team,def,coalesce(died_f,9e9) from d_unit where replay_id=? and done_f>0 and done_f<=27000',(r,)):
        if t in q and q[t][1] and b>27000: k[d[3:]]+=1/N
    print(str(mp.get(r,r))[:28].ljust(28),'wind',round(S.mean(wd),1) if wd else None,'| wind',round(k['win'],1),'tidal',round(k['tide'],1),'solar',round(k['solar'],1),'adv',round(k['advsol'],1))
