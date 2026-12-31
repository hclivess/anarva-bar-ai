"""Build power a player at 10/15/20 min: constructors, turrets, plants, against metal and energy income. Winners of recorded team games, and our 4v4s with BARb's side. python -P power.py <runs>"""
import sqlite3,collections,sys,re,statistics as S
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
U={n:(m,s,f,bp) for n,m,s,f,bp in c.execute('select name,cost_m,speed,factory,buildpower from unitdefs')}
def g(k):
    if k not in U or not U[k][3] or 'com' in k[3:6]: return None
    return 'plants' if U[k][2] else 'turrets' if not U[k][1] else 'rezbots' if k in('cornecro','armrectr','legrezbot') else 'constructors'
G=['constructors','rezbots','turrets','plants']
def show(n,R):
    for m in(10,15,20):
        q=R[m]
        if q:
            a=lambda i:S.mean(x[i] for x in q); p={k:S.mean(x[0].get(k,0) for x in q) for k in G}; cn={k:S.mean(x[1].get(k,0) for x in q) for k in G}
            print(f'{n:9} {m:2} min n={len(q):2} '+' '.join(f'{k} {cn[k]:.1f}' for k in G)+f' | power without plants {p["constructors"]+p["turrets"]:.0f} | metal/s {a(2):.1f} energy/s {a(3):.0f} | power per metal/s {(p["constructors"]+p["turrets"])/max(a(2),.1):.0f}')
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
R=collections.defaultdict(list)
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r)
    if not q: continue
    m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    N=sum(1 for v in q.values() if v[1]); L=[(t,k,a,b or 9e9) for t,k,a,b in c.execute('select team,def,done_f,died_f from d_unit where replay_id=? and done_f>0',(r,)) if t in q and q[t][1] and g(k)]
    end=c.execute('select max(f) from d_res where replay_id=?',(r,)).fetchone()[0] or 0
    for mi in(10,15,20):
        f=mi*1800
        if end<f or not N: continue
        p=collections.Counter(); n=collections.Counter()
        for t,k,a,b in L:
            if a<=f<b: p[g(k)]+=U[k][3]/N; n[g(k)]+=1/N
        inc=c.execute('select team,avg(m_inc),avg(e_inc) from d_res where replay_id=? and f between ? and ? group by team',(r,f-900,f+900)).fetchall()
        inc=[x for x in inc if x[0] in q and q[x[0]][1]]
        R[mi].append((p,n,sum(x[1] for x in inc)/N,sum(x[2] for x in inc)/N))
show('winners',R)
sys.path.insert(0,'tools'); import watch
for run in sys.argv[1:]:
    X,D,last,H=watch.track(run); hist={}; on=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6:
            f=int(q[0]) if q[0].isdigit() else 0; mi=round(f/1800); on=hist.setdefault(mi,{}) if mi in(10,15,20) and abs(f-mi*1800)<450 else None
            if on is not None: on.clear()
            continue
        if on is None or float(q[6])<100: continue
        k=q[1] if q[1] in U else q[2]
        if g(k) and (U[k][2] or not U[k][1]): s=int(q[0])//4; on.setdefault(s,[]).append(k)
    inc=collections.defaultdict(lambda:[0,0])
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[HARNESS\] stats f=(\d+).*?team=(\d).*?m_inc=([\d.]+) e_inc=([\d.]+)',l)
        if m and int(m[1])%1800==0: x=inc[int(m[1])//1800,int(m[2])//4]; x[0]+=float(m[3])/4; x[1]+=float(m[4])/4
    for s,name in((0,run),(1,'BARb')):
        R=collections.defaultdict(list)
        for mi in(10,15,20):
            f=mi*1800; ks=list(hist.get(mi,{}).get(s,[]))
            for v in X.values():
                if bool(v[0])==(s==0) and g(v[2]) and v[3][0][0]<=f<=v[3][-1][0]+120: ks.append(v[2])
            p=collections.Counter(); n=collections.Counter()
            for k in ks: p[g(k)]+=U[k][3]/4; n[g(k)]+=.25
            R[mi]=[(p,n,*inc[mi,s])]
        show(name,R)
