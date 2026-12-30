# the first advanced plant of each side in 4v4 replays: begun, done, its seconds; how many a side had by 15:00; the winners' against the losers'
import sqlite3,collections,statistics as S
d=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True); d.execute("attach 'file:runs/replays_deep.db?mode=ro' as x")
ids=[r[0] for r in d.execute("select id from replays where format='4v4'")]
deep=set(str(r[0]) for r in d.execute('select distinct replay_id from x.d_meta')); print('4v4 replays',len(ids),'with a deep capture',sum(str(i) in deep for i in ids))
print('built',[r[1] for r in d.execute('pragma table_info(built)')]); print(d.execute('select * from built limit 1').fetchall())
Q="""select u.replay_id,t.ally,t.won,u.def,u.born_f,u.done_f,u.team from x.d_unit u join teams t on t.replay_id=u.replay_id and t.team=u.team join replays r on r.id=u.replay_id
 where r.format='4v4' and u.def in ('armavp','armalab','armaap','coravp','coralab','coraap','legavp','legalab','legaap') and u.done_f>0"""
G=collections.defaultdict(list)
for rid,al,won,k,b,f,t in d.execute(Q): G[rid,al,won].append((f/1800,b/1800,k,t))
for w in(1,0):
    q=[sorted(v) for k,v in G.items() if k[2]==w]
    if q: print('won' if w else 'lost',len(q),'sides | first done',round(S.median(x[0][0] for x in q),1),'min, begun',round(S.median(x[0][1] for x in q),1),'| plants done by 10:00',S.mean(sum(p[0]<=10 for p in x) for x in q),'by 15:00',S.mean(sum(p[0]<=15 for p in x) for x in q))
