"""Metal both sides put into finished units and buildings, by class, up to a minute, from the recorder (units that stood and those that fell). python -P -X utf8 where_metal.py <run> [minute ..]"""
import sys, sqlite3, collections
sys.path.insert(0, 'tools'); import watch
I = {r[0]: r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air,tl from unitdefs')}
def cls(k):
    m, armed, b, fac, st, air, tl = I[k]
    if k.endswith('com'): return None
    if fac: return 'plants'
    if st and b: return 'construction turrets'
    if b: return 'constructors'
    if st and armed: return 'armed buildings'
    if st: return 'extractors' if 'mex' in k or 'moho' in k else 'energy' if any(x in k for x in ('solar', 'win', 'tide', 'fus', 'geo', 'advsol')) else 'other buildings'
    if not armed: return 'scouts, unarmed'
    return 'aircraft' if air else 'fighters'
run = sys.argv[1]; U, D = watch.track(run)[:2]
end = {}
for r in D: end.setdefault(int(r[1]), r)
for mi in [float(x) for x in sys.argv[2:]] or [10]:
    F = mi * 1800; C = collections.defaultdict(lambda: [0, 0, 0, 0]); K = [collections.Counter(), collections.Counter()]
    for k, u in U.items():
        if u[3] and u[3][0][0] <= F and u[2] in I and cls(u[2]):
            s = 0 if u[0] else 1; c = C[cls(u[2])]; c[s] += I[u[2]][0]; c[2 + s] += 1; K[s][u[2]] += 1
    snap, cur = {}, None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt', encoding='utf8'):
        p = l.rstrip('\n').split('\t')
        if len(p) == 1 and p[0].isdigit():
            if int(p[0]) > F: break
            cur = int(p[0]); snap = {}
        elif len(p) >= 7: snap.setdefault(p[1], []).append(p)
    P = [collections.Counter(), collections.Counter()]
    nt = {t for u in U.values() if u[0] for t in [str(u[1])]}
    for k, v in snap.items():
        if k in I and (I[k][4] or I[k][3]) and cls(k):
            for p in v:
                s = 0 if p[0] in nt else 1; P[s].update([k + ' p' + p[0]] if I[k][3] else []); c = C[cls(k)]; c[s] += I[k][0] * min(100, int(p[6])) / 100; c[2 + s] += 1
    for r in D:
        if r[0] <= F and r[4] in I and (I[r[4]][4] or I[r[4]][3]) and cls(r[4]): s = 0 if r[2] else 1; c = C[cls(r[4])]; c[s] += I[r[4]][0] * min(100, r[7]) / 100; c[2 + s] += 1
    print(f'{run} to {mi:g}:00  class: ours metal (n) | theirs')
    for k, c in sorted(C.items(), key=lambda x: -x[1][0]): print(f'  {k:22} {c[0]:6.0f} ({c[2]}) | {c[1]:6.0f} ({c[3]})')
    print('  total', round(sum(c[0] for c in C.values())), round(sum(c[1] for c in C.values()))); print('  plants ours', sorted(P[0].elements()), '| theirs', sorted(P[1].elements())); print('  ours', K[0].most_common(12)); print('  theirs', K[1].most_common(9))
