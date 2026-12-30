"""their_army.py <run>...: their army estimated from sightings alone against the truth, for 1v1 games with a tape.
Good-Turing / Chao1: of their fighters we have seen alive, how many were met once and how many twice says how many were never met.
Printed per minute: true army metal, seen alive (not known dead), Chao1's, and what [ANV-ARMY] fs/fe believed against the true ratio."""
import collections, math, re, sqlite3, sys
sys.path.insert(0, 'tools')
import watch
C = {r[0]: r[1:] for r in sqlite3.connect('file:runs/replays_deep.db?mode=ro', uri=True).execute('select name,cost_m,static,armed,air from unitdefs')}
fighter = lambda k: k in C and not C[k][1] and C[k][2] and not k.endswith('com')
err = collections.defaultdict(list)
for run in sys.argv[1:]:
    U, D = watch.track(run)[:2]
    ids = lambda k: k[1] if isinstance(k, tuple) else k
    K = collections.defaultdict(list)
    for k, v in U.items():
        if not v[0]: K[ids(k)].append(v)
    true, ours, fe = {}, {}, {}
    ev = []; f = 0; n = 0
    for l in open(f'runs/{run}/g00/infolog.txt', errors='replace'):
        if '[HARNESS]' in l and 'army_m=' in l:
            f = int(re.search(r' f=0*(\d+)', l)[1]); t = re.search(r'team=(\d)', l)[1]
            (ours if t == '0' else true)[f // 1800] = float(re.search(r'\barmy_m=([\d.]+)', l)[1])
        m = re.search(r'\[ANV-ARMY\] f=(\d+).*?\bfs=(\d+) fe=(\d+)', l)
        if m: fe[int(m[1]) // 1800] = float(m[2]) / max(float(m[3]), 1)
    f = 0; seen = {}; dead = set(); out = {}
    for l in open(f'runs/{run}/g00/tape_0.txt', errors='replace'):
        if l[0] != 'E': continue
        p = l.split()
        if p[1] == '3':
            f = int(p[2])
            if f % 1800 < 15 and f // 1800 not in out:
                A = [(k, c) for k, c in seen.items() if k not in dead]
                S = sum(c[1] for _, c in A); f1 = [c for _, c in A if c[0] == 1]; f2 = [c for _, c in A if c[0] == 2]
                N = len(A) + len(f1) * (len(f1) - 1) / (2 * (len(f2) + 1))
                out[f // 1800] = (S, S * N / max(len(A), 1))
        elif p[1] == '13' or p[1] == '15' and int(p[2]) in seen:  # on radar only what was known by sight
            i = int(p[2])
            v = next((v for v in K.get(i, []) if v[3] and v[3][0][0] - 300 <= f <= v[3][-1][0] + 300), None)
            if v and fighter(v[2]):
                c = seen.setdefault(i, [0, C[v[2]][0], -9**9]); c[1] = C[v[2]][0]
                if f - c[2] > 900: c[0] += 1  # one meeting: half a minute apart
                c[2] = f
        elif p[1] == '18': dead.add(int(p[2]))
    print(run, 'min: true theirs | seen alive | Chao1 || true ours/theirs, believed, by Chao1')
    for m in sorted(out):
        if m not in true or m not in ours or m < 5 or not true[m]: continue
        s, c = out[m]
        r = ours[m] / true[m]; b = fe.get(m) or fe.get(m - 1)
        w = ' to 12:00' if m < 12 else ' later'
        for nm, x in (('seen', s), ('chao', c)): err[nm + w].append(math.log(max(x, 1) / true[m]))
        if b and r > .02: err['now' + w].append(math.log(r / max(b, .01)))
        if m % 3 == 2: print(f'  {m:3d}: {true[m]:7.0f} | {s:7.0f} | {c:7.0f} || {r:5.2f} {b or 0:5.2f} {ours[m] / max(c, 1):5.2f}')
for k, v in sorted(err.items()):
    a = sorted(map(abs, v)); s = sorted(v)
    print(f'{k:14s} n {len(v):3d} off by a factor, median {math.exp(a[len(a) // 2]):.2f}, 80th {math.exp(a[int(len(a) * .8)]):.2f}; theirs read as {math.exp(s[len(s) // 2]):.2f} of the truth')
