"""The human team that beat us in a captured game beside us in it and beside a later game of ours on that map: a team's finished extractors, constructors, energy and metal makers, by minute, and the metal put in by class. args: <replay id in the deep database> <their first team> <run of ours>"""
import sys,sqlite3,collections; sys.path.insert(0,'tools'); import watch
d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); cols=[r[1] for r in d.execute('pragma table_info(unitdefs)')]; ud={r[0]:dict(zip(cols,r)) for r in d.execute('select * from unitdefs')}
R,T0,run=sys.argv[1],int(sys.argv[2]),sys.argv[3]
def cls(k):
    v=ud[k]; n=k[3:]
    if k.endswith('com'): return None
    if n=='win': return 'wind'
    if 'solar' in n or n=='advsol': return 'solar'
    if 'fus' in n or n.startswith('geo') or n=='tide': return 'other energy'
    if v['speed']: return 'constructors' if v['builder'] else 'fighters' if v['armed'] else 'other movers'
    if v['factory']: return 'plants'
    if 'nanotc' in n: return 'build turrets'
    if 'mex' in n or 'moho' in n: return 'extractors'
    return 'towers' if v['armed'] else 'other'
M=(3,5,8,10,12,15); Q={}
for who,ts in(('humans',range(T0,T0+4)),('we, that game',[t for t in range(8) if not T0<=t<T0+4])):
    Q[who]=[(f/1800,x/1800 if x else 1e9,k) for k,t,f,x in d.execute('select def,team,done_f,died_f from d_unit where replay_id=? and done_f>=0',(R,)) if t in ts and k in ud and cls(k)]
L=[];f=0;open_={}
for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
    q=l.rstrip('\n').split('\t')
    if len(q)<6:
        if q[0].strip().isdigit():
            for k in [k for k,v in open_.items() if v[1]<f]: L.append((open_[k][0]/1800,f/1800,k[1])); del open_[k]
            f=int(q[0])
    elif q[1] in ud and int(q[0])<4 and not ud[q[1]]['speed'] and float(q[6])>=100: k=(q[0],q[1],q[3],q[4]); open_[k]=(open_[k][0] if k in open_ else f,f)
L+=[(v[0]/1800,1e9,k[1]) for k,v in open_.items()]; U,D,last,h=watch.track(run); dead={int(x[1]):x[0]/1800 for x in D}
L+=[(v[3][0][0]/1800,dead.get(u,1e9),v[2]) for u,v in U.items() if v[0] and v[3] and v[2] in ud and cls(v[2])]; Q['we, '+run]=L
for w,v in Q.items():
    print(w)
    for m in M:
        C=collections.Counter(); N=collections.Counter()
        for a,x,k in v:
            if a<=m: C[cls(k)]+=ud[k]['cost_m']; N[cls(k)]+=x>m
        print(f'  {m:2} min standing: extractors {N["extractors"]}, constructors {N["constructors"]}, build turrets {N["build turrets"]}, wind {N["wind"]}, solar {N["solar"]} | metal in:',' '.join(f'{k} {z:.0f}' for k,z in C.most_common(8)),'| all',round(sum(C.values())))
