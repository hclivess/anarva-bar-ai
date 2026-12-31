"""What a base is made of, a player: buildings standing at 10/15/20 min by group, count and metal. Winners of recorded team games (3-5 a side) against ours by version. python -P bases.py <runs>"""
import sqlite3,collections,sys,statistics as S,os
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
U={n:(m,b,s,f,a) for n,m,b,s,f,a in c.execute('select name,cost_m,builder,speed,factory,armed from unitdefs')}
def grp(k):
    if k not in U or (U[k][2] and not U[k][3]): return None
    e=k[3:]
    if e in('mex','mext15'): return 'extractors'
    if e in('moho',): return 'adv extractors'
    if e=='solar': return 'Solars'
    if e=='advsol': return 'Adv Solars'
    if e in('win','tide'): return 'wind/tidal'
    if e in('fus','ckfus','afus','geo','ageo','uwfus'): return 'fusion/geo'
    if e in('makr','econv','mmkr','adveconv','fmkr'): return 'converters'
    if e.startswith('nanotc'): return 'constr. turrets'
    if e[-4:]=='stor' or 'store' in e: return 'storages'
    if U[k][3]: return 'plants'
    if U[k][4]: return 'towers'
    if 'rad' in e or 'jam' in e: return 'radar/jammer'
G=['extractors','adv extractors','Solars','Adv Solars','wind/tidal','fusion/geo','converters','constr. turrets','storages','plants','towers','radar/jammer']
def show(n,R):
    for m in(10,15,20):
        q=R[m]
        if q: print(f'{n:9} {m:2} min n={len(q):2}  '+'  '.join(f"{g} {S.mean(x[0].get(g,0) for x in q):.1f}" for g in G)+f"  | all {S.mean(sum(x[1].values()) for x in q):.0f} metal")
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
R=collections.defaultdict(list)
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r)
    if not q: continue
    m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    end=c.execute('select max(f) from d_res where replay_id=?',(r,)).fetchone()[0] or 0
    N=sum(1 for v in q.values() if v[1]); units=[(t,k,a,b or 9e9) for t,k,a,b in c.execute('select team,def,done_f,died_f from d_unit where replay_id=? and done_f>0',(r,)) if t in q and q[t][1] and grp(k)]
    for mi in(10,15,20):
        f=mi*1800
        if end<f or not N: continue
        n=collections.Counter(); v=collections.Counter()
        for t,k,a,b in units:
            if a<=f<b: n[grp(k)]+=1/N; v[grp(k)]+=U[k][0]/N
        R[mi].append((n,v))
show('winners',R)
for run in sys.argv[1:]:
    p=f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt'
    if not os.path.exists(p): print(run,'no record'); continue
    R=collections.defaultdict(list); f=0; cur={}
    for l in open(p,encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6: 
            f=int(q[0]) if q[0].isdigit() else f; mi=round(f/1800)
            if mi in(10,15,20) and abs(f-mi*1800)<450: cur[mi]=(collections.Counter(),collections.Counter()); on=cur[mi]
            else: on=None
            continue
        if on is None or int(q[0])>3 or float(q[6])<100: continue
        k=q[1] if q[1] in U else q[2]; g=grp(k)
        if g: on[0][g]+=.25; on[1][g]+=U[k][0]/4
    for mi in cur: R[mi]=[cur[mi]]
    show(run,R)
