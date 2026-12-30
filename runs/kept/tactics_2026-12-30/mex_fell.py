"""Each extractor of ours that fell: what of ours and theirs stood within 900 of it at its death and 30 s before, by the recorded places.
python -P -X utf8 mex_fell.py <run> [to minute]"""
import sys, math, bisect, sqlite3, collections
sys.path.insert(0, 'tools')
import watch
run, to = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 20
U, D = watch.track(run)[:2]
C = {n: (m, a, b) for n, m, a, b in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder from unitdefs')}
def at(P, f):
    i = bisect.bisect([p[0] for p in P], f) - 1
    return None if i < 0 or P[-1][0] < f - 60 else P[i]
L = [(k, u) for k, u in U.items() if C.get(u[2]) and C[u[2]][1] and not C[u[2]][2]]
def near(f, c, ours, r=900):
    d = [(C[u[2]][0], u[2]) for k, u in L if bool(u[0]) == ours and (p := at(u[3], f)) and math.dist(p[1:3], c) <= r]
    return sum(x[0] for x in d), collections.Counter(x[1] for x in d)
B = collections.Counter(); K = collections.Counter(); W = collections.Counter(); G = collections.Counter(); ex = []
for r in D:
    f, i, ours, team, kind, x, z = r[:7]
    if not ours or f > to * 1800 or not kind.endswith(('mex', 'moho')) : continue
    built = r[7]
    a0, b0 = near(f - 900, (x, z), True), near(f - 900, (x, z), False)
    a, b = near(f, (x, z), True), near(f, (x, z), False)
    k = 'none of ours' if a[0] == 0 else 'ours weaker' if a[0] < b[0] else 'ours stronger'
    B[k] += 1; K[r[9]] += 1; W[('unbuilt ' if not built else '') + k] += 1
    if k == 'ours stronger':
        ex.append((round(f / 1800, 1), team, (round(x), round(z)), 'ours', a[0], dict(a[1].most_common(4)), 'theirs', b[0], dict(b[1].most_common(4)), '30 s before', a0[0], b0[0]))
print(run, 'to', to, dict(W)); print('killers', K.most_common(8))
for e in ex[:14]: print(*e)
