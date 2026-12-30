# first minutes of 4v4: winners a player (replays.db, by map) beside ours a player (harness stats)
import sqlite3,re,statistics as S,collections,sys
c=sqlite3.connect('runs/replays.db')
print('winning 4v4 player-games by map',c.execute("select r.map,count(distinct r.id) from replays r where r.format='4v4' group by 1").fetchall())
cols='m_inc e_inc army def eco builders bp mex facs m_cur m_exp'.split()
print('min '+' '.join(f'{k:>7}' for k in cols))
for mi in range(1,7):
    R=c.execute(f"select {','.join('s.'+k for k in cols)} from stats s join teams t on t.replay_id=s.replay_id and t.team=s.team join replays r on r.id=s.replay_id where r.format='4v4' and t.won=1 and s.minute=?",(mi,)).fetchall()
    print('win',mi,len(R),' '.join(f'{S.mean(x[i] or 0 for x in R):7.1f}' for i in range(len(cols))))
for name,runs in(('nb_b',[f'sim/nb_b_{i}' for i in(1,2,3,4)]),('v1a244',['v1a244'])):
    for mi in range(1,7):
        A=collections.defaultdict(list)
        for r in runs:
            for l in open(f'runs/{r}/g00/infolog.txt',errors='replace'):
                if f'stats f={mi*1800} ' not in l: continue
                d=dict(re.findall(r'(\w+)=([\d.]+)',l.split('HARNESS')[1]))
                if int(d.get('team',9))<4:
                    for k in('m_inc','e_inc','army_m','static_m','bp','units','m_excess','lost_m'):
                        if k in d: A[k].append(float(d[k]))
                    m=re.search(r' m=([\d.]+)/',l); A['m_cur'].append(float(m[1]) if m else 0)
        print(name,mi,' '.join(f'{k}={S.mean(v):.1f}' for k,v in A.items()))
