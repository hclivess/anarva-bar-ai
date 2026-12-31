"""What players reclaim of their own finished buildings, when, at what energy income, and what the reclaimer's side puts on that ground."""
import sqlite3, collections, statistics as S
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
D={r[0]:r[1:] for r in c.execute("select name,cost_m,cost_e,speed,factory,builder from unitdefs")}
w={}
c2=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
cols=[x[1] for x in c2.execute('pragma table_info(teams)')]; print('teams',cols[:22])
W=next((k for k in ('won','winner','win') if k in cols),None); T='team' if 'team' in cols else cols[1]
R='replay_id' if 'replay_id' in cols else cols[0]
for r in c2.execute(f'select {R},{T},{W} from teams'): w[r[0],r[1]]=r[2]
rows=c.execute("select u.replay_id,u.team,u.def,u.done_f,u.died_f,u.x,u.z,k.builder from d_unit u join unitdefs k on k.name=u.killer_def where u.died_f>0 and u.done_f>0 and u.weapon is null and u.killer_team=u.team").fetchall()
n=collections.Counter(); at=collections.defaultdict(list); g=collections.defaultdict(set); win=collections.Counter()
def cls(k):
    for a,b in(('advsol','Advanced Solar'),('solar','Solar'),('win','Wind Turbine'),('tide','Tidal'),('afus','Adv Fusion'),('fus','Fusion'),('mmkr','T2 converter'),('makr','T1 converter'),('mex','extractor'),('moho','adv extractor'),('nanotc','Construction Turret')):
        if k[3:].startswith(a) and D[k][2]==0: return b
    return 'factory' if D[k][3] else 'other building' if D[k][2]==0 else None
for r,t,k,df,f,x,z,b in rows:
    if k not in D or not b: continue
    q=cls(k)
    if not q: continue
    n[q]+=1; at[q].append(f/1800); g[q].add((r,t)); win[q]+=bool(w.get((r,t)))
print('own finished buildings reclaimed: kind, count, players, share by winners, minute quartiles')
for q,m in n.most_common(): print(f'{q:20} {m:5} {len(g[q]):4} {win[q]/m:.2f}', [round(v,1) for v in S.quantiles(at[q],n=4)] if m>3 else '')
