"""Our Commander's leaves and holds ([ANV-SAFE]) closed against the record: how often the fight it left was one its own forecast had it win by far, what risk it was priced at,
and how its health went in the next 30 s. python -P -X utf8 com_leaves.py <run> [..]"""
import sys, re, statistics as S
sys.path.insert(0, 'tools'); import watch
R = re.compile(r'\[ANV-SAFE\] f=(\d+) (\w+com) #(\d+) (leave|hold) at \((\d+),(\d+)\).*? hp=(\d+) dps_in=(\S+) t_die=(\S+) fire_at=\S+ t_kill=(\S+) taken=(\S+)(.*)')
tot = {}
for run in sys.argv[1:]:
    import glob, os
    fs = sorted(glob.glob(f'runs/{run}/g00/infolog*.txt'))[:4]
    U, D = watch.track(run)[:2]; dead = {}
    for r in D: dead.setdefault(int(r[1]), r[0])
    last = {}
    for l in open(fs[0], encoding='utf8', errors='replace'):
        m = R.search(l)
        if not m: continue
        f, u = int(m[1]), int(m[3]); what = m[4]
        n = re.search(r'foes=(\d+)', m[12]); w = re.search(r'walk=(\S+?)/(\S+)', m[12])
        try: td, tk = float(m[9]), float(m[10])
        except ValueError: continue
        easy = tk * 2 < td
        if f - last.get((u, what), -9999) < 900: continue          # one look a 30 s and unit
        last[(u, what)] = f
        x = U.get(u); hp = None
        if x:
            q = [p for p in x[3] if f <= p[0] <= f + 900]
            hp = min((p[3] for p in q), default=None)
        died = f <= dead.get(u, 1 << 40) <= f + 900
        k = (what, 'wins by far' if easy else 'not'); t = tot.setdefault(k, [])
        t.append((run, f // 30, int(n[1]) if n else 0, float(w[1]) if w and w[1] != 'inf' else None, float(w[2]) if w else None, float(m[7]), hp, died))
for k, t in sorted(tot.items()):
    r = [x[3] for x in t if x[3] is not None]; g = [x[4] for x in t if x[4] is not None]
    turned = sum(1 for x in t if x[3] is not None and x[3] > x[4])
    print(k, len(t), 'died within 30 s', sum(x[7] for x in t), '| foes median', S.median(x[2] for x in t), '| risk/gain median', round(S.median(r)) if r else None, round(S.median(g)) if g else None, 'turned down by the walk', turned, 'of', len(r))
    for n in (1, 2, 3):
        q = [x for x in t if (x[2] == n if n < 3 else x[2] >= 3)]
        if q: print('    foes', n, 'cases', len(q), 'died', sum(x[7] for x in q))
