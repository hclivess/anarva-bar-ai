"""What a team's metal went into by a minute (finished things, by class): ours and BARb's from the harness's units (buildings from the building snapshots, every one ever seen finished; movers from the tracks), the 4v4 winners' from the built table. Energy kinds apart. args: <minute> runs"""
import sys,collections,sqlite3,statistics as st; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); cols=[r[1] for r in db.execute('pragma table_info(unitdefs)')]; ud={r[0]:dict(zip(cols,r)) for r in db.execute('select * from unitdefs')}
S3=lambda k:k[3:]
WIND={'win'};SOL={'solar','advsol','solaradv','adsol'};E=WIND|SOL|{'tide','fus','afus','geo','ageo','gmm','fusion','bhmth','ckfus','uwfus'}
def cls(k):
    v=ud[k]; n=S3(k)
    if k.endswith('com'): return None
    if n in E or 'solar' in n or 'fus' in n or n.startswith('geo'): return 'wind' if n=='win' else 'solar' if 'sol' in n else 'tidal' if n=='tide' else 'other energy'
    if v['speed']: return 'constructors' if v['builder'] else 'fighters' if v['armed'] else 'other movers'
    if v['factory']: return 'plants'
    if 'nanotc' in n: return 'turrets(build)'
    if 'mex' in n or 'moho' in n: return 'extractors'
    if 'mkr' in n or n in('makr','fmkr','econv','mmkr'): return 'converters'
    return 'towers' if v['armed'] else 'other buildings'
m=float(sys.argv[1]); F=m*1800; R=collections.defaultdict(list)
def put(w,C): R[w].append(C)
for run in sys.argv[2:]:
    U,D,last,h=watch.track(run); C=[collections.Counter(),collections.Counter()]; got=set(); f=0
    for u,v in U.items():
        if v[3] and v[3][0][0]<=F and v[2] in ud and cls(v[2]): C[0 if v[0] else 1][cls(v[2])]+=ud[v[2]]['cost_m']
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6:
            if q[0].strip().isdigit(): f=int(q[0])
            if f>F: break
        elif q[1] in ud and not ud[q[1]]['speed'] and float(q[6])>=100:
            k=(q[0],q[1],q[3],q[4])
            if k not in got: got.add(k); C[0 if int(q[0])<4 else 1][cls(q[1]) or 'other buildings']+=ud[q[1]]['cost_m']
    put('ours',C[0]); put('BARb',C[1])
b=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
for g, in b.execute("select id from replays where format='4v4' and minutes>=?",(m,)).fetchall():
    won={t for t,w in b.execute('select team,won from teams where replay_id=?',(g,)) if w}; C=collections.Counter()
    for t,u in b.execute('select team,unit from built where replay_id=? and frame<=?',(g,F)):
        if t in won and u in ud and cls(u): C[cls(u)]+=ud[u]['cost_m']
    if C: put('winners',C)
ks=sorted({k for v in R.values() for c in v for k in c},key=lambda k:-st.mean(c[k] for c in R['winners']))
print(f'{m:.0f} min'.ljust(16),*(f'{w} ({len(v)})'.rjust(14) for w,v in R.items()))
for k in ks: print(k.ljust(16),*(f"{st.mean(c[k] for c in v):7.0f} {100*st.mean(c[k] for c in v)/st.mean(sum(c.values()) for c in v):4.0f}%".rjust(14) for v in R.values()))
print('all'.ljust(16),*(f"{st.mean(sum(c.values()) for c in v):9.0f}".rjust(14) for v in R.values()))
