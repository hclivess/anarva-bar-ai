# For each fighter lost: what killed it, and the fighters' metal of both sides within 700 of it 5 s before. Usage: trades.py <run> [to minute]
import sys, sqlite3, bisect, collections
sys.path.insert(0, 'tools')
import watch, live
run = sys.argv[1]; to = float(sys.argv[2]) * 1800 if len(sys.argv) > 2 else 1e9
c = sqlite3.connect('file:runs/replays_deep.db?mode=ro', uri=True)
D = {r[0]: r for r in c.execute('select name,cost_m,armed,builder,speed,factory from unitdefs')}
U, _, last, _ = watch.track(run)
com = lambda k: 'com' in k and k[3:] == 'com'
fighter = lambda k: (d := D.get(k)) and d[2] and not d[3] and d[4] and not com(k)
pos = [(o, k, [r[0] for r in rows], rows) for o, t, k, rows in U.values() if fighter(k)]
def near(side, f, x, z, r=700):
    m = 0
    for o, k, fs, rows in pos:
        if bool(o) != side: continue
        i = bisect.bisect_right(fs, f) - 1
        if i >= 0 and f - fs[i] <= 400 and (rows[i][1] - x) ** 2 + (rows[i][2] - z) ** 2 < r * r: m += D[k][1]
    return m
half = 4
for who, name in ((True, 'OURS'), (False, 'THEIRS')):
    by, odds, n = collections.Counter(), collections.Counter(), 0
    for f, t, k, x, z, b, kt, kk in live.track_deaths(run):
        if (t < half) != who or not fighter(k) or f > to: continue
        m = D[k][1]; n += m; kd = D.get(kk)
        by['tower' if kd and not kd[4] and kd[2] else 'Commander' if kk and com(kk) else 'fighter' if kd and kd[2] else 'other/unknown'] += m
        own, foe = near(who, f - 150, x, z), near(not who, f - 150, x, z)
        q = own / max(foe, 1)
        odds['outnumbered 2:1 or more' if q < .5 else 'outnumbered' if q < 1 else 'stronger' if q < 2 else 'stronger 2:1 or more'] += m
    print(name, 'fighters lost, metal', round(n)); print('  killed by', {a: round(b) for a, b in by.most_common()}); print('  standing', {a: round(b) for a, b in odds.most_common()})
