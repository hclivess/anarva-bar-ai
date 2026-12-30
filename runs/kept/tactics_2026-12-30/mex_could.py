"""For each extractor that fell to ground units: when its killer was first weighed, the metal of theirs within 900 of the killer against ours
(all four players) that could be at the extractor before the fall, by straight distance over speed. python -P -X utf8 mex_could.py <run> [..]"""
import sys, math, collections, re, sqlite3, bisect
sys.path.insert(0, 'tools')
import watch
C = {n: (m, a, b, s, r) for n, m, a, b, s, r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,speed,range from unitdefs')}
def at(P, f):
    i = bisect.bisect([p[0] for p in P], f) - 1
    return None if i < 0 or P[-1][0] < f - 60 else P[i]
for run in sys.argv[1:]:
    U, D = watch.track(run)[:2]
    T = open(f'runs/{run}/g00/infolog.txt', encoding='utf8', errors='replace').read()
    H = collections.defaultdict(list)
    for m in re.finditer(r'\[ANV-HUNT\] f=(\d+) (?:left )?\w+ #(\d+) at ', T): H[m[2]].append(int(m[1]))
    F = [(u[1], C[u[2]], u[3], u[0]) for u in U.values() if C.get(u[2]) and C[u[2]][1] and not C[u[2]][2]]
    n = collections.Counter(); tot = collections.Counter(); rows = []
    for r in D:
        f, i, ours, team, kind, x, z = r[:7]
        if not ours or f > 36000 or not kind.endswith(('mex', 'moho')) or r[7] < 100 or not r[8].isdigit(): continue
        k = U.get(int(r[8])); w = [h for h in H[r[8]] if f - 1800 <= h <= f]
        if not k or k[0] or not w or r[9].startswith(('corhurc', 'corshad', 'corape')): continue
        f0 = w[0]; kp = at(k[3], f0)
        if not kp: continue
        th = sum(c[0] for t, c, P, o in F if not o and (p := at(P, f0)) and math.dist(p[1:3], kp[1:3]) <= 900)
        us = collections.Counter()
        for t, c, P, o in F:
            if o and (p := at(P, f0)) and math.dist(p[1:3], (x, z)) - c[4] <= c[3] * (f - f0) / 30: us[t] += c[0]
        best = max(us.values(), default=0); al = sum(us.values()); own = us[team]
        n['all'] += 1; n['own player alone outweighs'] += own > th; n['best single player'] += best > th; n['four together'] += al > th; n['four together, twice over'] += al > 2 * th
        rows.append((f / 1800, th, own, best, al))
    rows.sort(key=lambda r: r[1]); m = lambda j: round(sorted(r[j] for r in rows)[len(rows) // 2])
    print(run, dict(n), 'median metal: theirs', m(1), 'own', m(2), 'best player', m(3), 'all four', m(4))
