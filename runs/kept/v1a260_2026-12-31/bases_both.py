"""Standing buildings of both sides by kind group at given minutes, and extractors built and lost. args: run minutes.."""
import sys,sqlite3,collections,re
sys.path.insert(0,'tools'); import watch
run=sys.argv[1]; mins=[int(x) for x in sys.argv[2:]]
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
def group(k):
    if k.endswith('moho'): return 'adv extractor'
    if k.endswith('mex') or 'mex' in k: return 'extractor'
    if k.endswith('advsol'): return 'adv solar'
    if k.endswith('solar'): return 'solar'
    if k.endswith('afus'): return 'adv fusion'
    if k.endswith('fus'): return 'fusion'
    if k.endswith('geo'): return 'geo'
    if k.endswith('nanotc'): return 'constr turret'
    if k.endswith(('mmkr','adveconv')): return 'adv converter'
    if k.endswith(('makr','econv')): return 'converter'
    if k.endswith(('lab','vp','ap','hp','sy','gant','gantuw')): return 'plant'
    if k.endswith('win') or k.endswith('tide'): return 'wind/tide'
    return None
S={}; f=None; best={m:None for m in mins}
for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
    c=l.rstrip('\n').split('\t')
    if len(c)<4:
        m=re.search(r'\d+',l); f=int(m[0]) if m else f; continue
    m=f/1800
    for w in mins:
        if abs(m-w)<=0.09:
            if best[w] is None: best[w]=f
            if best[w]==f and float(c[6] or 100)>=100:
                g=group(c[1])
                if g: S.setdefault(w,collections.Counter())[(g,int(c[0])<4)]+=1
for w in mins:
    c=S.get(w,{}); print(w,'min ours/theirs:',', '.join(f'{g} {c.get((g,True),0)}/{c.get((g,False),0)}' for g in('extractor','adv extractor','solar','adv solar','fusion','adv fusion','geo','constr turret','converter','adv converter','plant')))
D=watch.track(run)[1]
for a,b in((0,10),(10,15),(15,20),(20,25),(25,35)):
    q=[d for d in D if a*1800<=d[0]<b*1800 and group(d[4]) in('extractor','adv extractor') and d[7]>=100]
    k=collections.Counter(d[9] for d in q if d[2]); print(f'{a}-{b}: extractors lost ours {sum(d[2] for d in q)} theirs {sum(not d[2] for d in q)}; ours killed by',k.most_common(4))
