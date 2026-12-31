"""What a player's metal went into between 8:00 and 15:00, finished things by group, a player: winners of recorded team games (median game) against ours and BARb's in our 4v4s, with the metal lost meanwhile. python -P built.py <runs>"""
import sqlite3,collections,sys,statistics as S
sys.path.insert(0,'tools'); sys.path.insert(0,'runs/kept/space_2026-12-31')
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
U={n:(m,b,s,f,a,tl) for n,m,b,s,f,a,tl in c.execute('select name,cost_m,builder,speed,factory,armed,tl from unitdefs')}
E=('solar','advsol','win','tide','fus','ckfus','afus','geo','ageo','uwfus')
def g(k):
    if k not in U or 'com' in k[3:6]: return None
    m,b,s,f,a,tl=U[k]; e=k[3:]
    if e in('mex','mext15'): return 'mex'
    if e=='moho': return 'advmex'
    if e in E: return 'energy'
    if 'makr' in e or 'conv' in e: return 'converters'
    if e.startswith('nanotc'): return 'turrets'
    if f: return 'adv plants' if m>1500 else 'plants'
    if b and s: return 'builders'
    if s: return 'fighters' if a else 'other units'
    return 'towers' if a else 'other'
G=['mex','advmex','energy','converters','turrets','plants','adv plants','builders','fighters','towers','other','other units']
def show(n,L):
    t=[sum(x.values()) for x in L]
    print(f'{n:9} n={len(L)} all {S.median(t):.0f} | '+' '.join(f"{k} {100*S.mean(x[k]/max(sum(x.values()),1) for x in L):.0f}%" for k in G))
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
L=[]
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r)
    if not q: continue
    m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    W=[t for t,v in q.items() if v[1]]
    if not W or (c.execute('select max(f) from d_res where replay_id=?',(r,)).fetchone()[0] or 0)<27000: continue
    x=collections.Counter()
    for t,k in c.execute('select team,def from d_unit where replay_id=? and done_f between 14400 and 27000',(r,)):
        if t in W and g(k): x[g(k)]+=U[k][0]/len(W)
    L.append(x)
show('winners',L)
import watch
for run in sys.argv[1:]:
    X,D,last,H=watch.track(run)
    for s,name in((0,run),(1,'BARb')):
        x=collections.Counter()
        for v in X.values():
            if bool(v[0])==(s==0) and 14400<v[3][0][0]<=27000 and g(v[2]): x[g(v[2])]+=U[v[2]][0]/4
        seen=set(); f=0
        for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
            q=l.rstrip('\n').split('\t')
            if len(q)<6: f=int(q[0]) if q[0].isdigit() else f; continue
            if f>27000: break
            if (int(q[0])//4==1)!=(s==1) or float(q[6])<100: continue
            k=q[1] if q[1] in U else q[2]; key=(k,q[3],q[4])
            if g(k) and (U[k][3] or not U[k][2]) and key not in seen:
                seen.add(key)
                if f>14400: x[g(k)]+=U[k][0]/4
        show(name,[x])
