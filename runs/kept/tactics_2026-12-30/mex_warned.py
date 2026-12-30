"""How long before each extractor's fall its killer was near, seen, weighed by a hunt and hunted. Recorded places, the tapes' sight events
and the log's hunts. python -P -X utf8 mex_warned.py <run> [..]"""
import sys, math, collections, re, statistics as S
sys.path.insert(0, 'tools')
import watch
q = lambda v: [round(z, 1) for z in S.quantiles(v, n=4)] if len(v) > 1 else v
for run in sys.argv[1:]:
    U, D = watch.track(run)[:2]
    T = open(f'runs/{run}/g00/infolog.txt', encoding='utf8', errors='replace').read()
    H = collections.defaultdict(list)
    for m in re.finditer(r'\[ANV-HUNT\] f=(\d+) (left )?(\w+) #(\d+) at \([^)]*\) ([^\n]*)', T):
        go = None if m[2] else re.search(r'^n=(\d+).*? t=(\d+)', m[5])
        if m[2] or go: H[m[4]].append((int(m[1]), go and (int(go[1]), int(go[2]))))
    seen = {}
    for t in range(4):
        f = 0
        for l in open(f'runs/{run}/g00/tape_{t}.txt', errors='replace'):
            if l[:4] == 'E 3 ': f = int(l.split()[2])
            elif l[:5] in ('E 13 ', 'E 15 '):
                e = l.split()[2]; seen[e] = min(seen.get(e, 10**9), f)
            if f > 36100: break
    near, lead, weighed, sent, need, n, intime = [], [], [], [], [], 0, 0
    for r in D:
        f, i, ours, team, kind, x, z = r[:7]
        if not ours or f > 36000 or not kind.endswith(('mex', 'moho')) or r[7] < 100 or not r[8].isdigit(): continue
        k = U.get(int(r[8]))
        if not k or k[0] or r[9].startswith(('corhurc', 'corshad', 'corape')): continue
        n += 1; c = f
        for p in reversed([p for p in k[3] if p[0] <= f]):
            if math.dist(p[1:3], (x, z)) > 1500: break
            c = p[0]
        w = [h for h in H[r[8]] if c - 900 <= h[0] <= f]; go = [h for h in w if h[1]]
        near.append((f - c) / 30)
        if seen.get(r[8], 10**9) <= f: lead.append((f - seen[r[8]]) / 30)
        if w: weighed.append((f - w[0][0]) / 30)
        if go: sent.append((f - go[0][0]) / 30); need.append(go[0][1][1]); intime += sent[-1] >= need[-1]
    print(run, 'extractors fallen to ground units to 20:00:', n, '(quartiles, seconds before the fall)')
    print('  within 1500', q(near), '| first seen', len(lead), q(lead), '| first weighed', len(weighed), q(weighed))
    print('  hunt sent', len(sent), q(sent), '| told to need', q(need), '| in time by its own word', intime)
