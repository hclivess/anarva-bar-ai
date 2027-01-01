"""The worth a metal each running job was told (`[ANV-PRIO]`: kind#builder=worth:metal/energy a second, `-` = on low), by class and 5 minutes: median worth, share of the wished metal, share of it on low. args: runs"""
import sys,re,collections,sqlite3,statistics as st
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); cols=[r[1] for r in db.execute('pragma table_info(unitdefs)')]; ud={r[0]:dict(zip(cols,r)) for r in db.execute('select * from unitdefs')}
def cls(k):
    v=ud[k]; n=k[3:]
    if n=='win' or 'sol' in n or 'fus' in n or n.startswith('geo') or n=='tide': return 'energy'
    if v['speed']: return 'constructors' if v['builder'] else 'fighters' if v['armed'] else 'movers'
    if v['factory']: return 'plants'
    if 'nanotc' in n: return 'build turrets'
    if 'moho' in n or n=='uwmme': return 'upgrades'
    if 'mex' in n: return 'extractors'
    return 'towers' if v['armed'] else 'other'
V=collections.defaultdict(lambda:collections.defaultdict(list)); M=collections.defaultdict(collections.Counter); L=collections.defaultdict(collections.Counter)
for run in sys.argv[1:]:
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-PRIO\] f=(\d+).*? \| (.*)',l)
        if not m: continue
        w=min(int(m[1])//9000,6)
        for k,v,q,low in re.findall(r'(\w+)#-?\d+=(-?[\d.]+):([\d.]+)/[\d.]+(-?)',m[2]):
            if k in ud and ud[k]['cost_m']: c=cls(k); V[w][c].append(float(v)); M[w][c]+=float(q); L[w][c]+=float(q)*(low=='-')
for w in sorted(V): print(f'{5*w}+ min',' | '.join(f'{c} {st.median(V[w][c]):.1f} (wish {100*x/sum(M[w].values()):.0f}%, low {100*L[w][c]/max(x,.01):.0f}%)' for c,x in M[w].most_common(9)))
