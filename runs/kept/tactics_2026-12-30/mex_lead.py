"""Between a raider's first sight and the fall of the extractor it takes: how long it was visible to any of us before the first hunt weighed
it, how far off it stood then, and what the hunts said. python -P -X utf8 mex_lead.py <run> [..]"""
import sys, math, collections, re, statistics as S, bisect
sys.path.insert(0, 'tools')
import watch
q = lambda v: [round(z, 1) for z in S.quantiles(v, n=4)] if len(v) > 1 else v
for run in sys.argv[1:]:
    U, D = watch.track(run)[:2]
    T = open(f'runs/{run}/g00/infolog.txt', encoding='utf8', errors='replace').read()
    H = collections.defaultdict(list)
    for m in re.finditer(r'\[ANV-HUNT\] f=(\d+) (left )?(\w+) #(\d+) at \([^)]*\) ([^\n]*)', T):
        go = None if m[2] else re.match(r'n=\d+', m[5])
        if m[2] or go: H[m[4]].append((int(m[1]), bool(go), m[5]))
    ev = collections.defaultdict(list)
    for t in range(4):
        f = 0
        for l in open(f'runs/{run}/g00/tape_{t}.txt', errors='replace'):
            if l[:4] == 'E 3 ': f = int(l.split()[2])
            elif l[:5] in ('E 13 ', 'E 14 ', 'E 15 ', 'E 16 '): ev[l.split()[2]].append((f, t, l[2:4]))
            if f > 36100: break
    why, vis, dist, ahead = collections.Counter(), [], [], []
    for r in D:
        f, i, ours, team, kind, x, z = r[:7]
        if not ours or f > 36000 or not kind.endswith(('mex', 'moho')) or r[7] < 100 or not r[8].isdigit(): continue
        k = U.get(int(r[8]))
        if not k or k[0] or r[9].startswith(('corhurc', 'corshad', 'corape')): continue
        w = [h for h in H[r[8]] if f - 1800 <= h[0] <= f]
        if not w: why['never weighed in its last 60 s'] += 1; continue
        a, on, last, st = f - 3600, 0, f - 3600, set()
        for e in sorted(ev[r[8]]) + [(w[0][0], None, '')]:
            if e[0] > w[0][0]: e = (w[0][0], None, '')
            if st: on += max(0, e[0] - max(last, a))
            last = max(last, e[0])
            if e[1] is None: break
            (st.add if e[2] in ('13', '15') else st.discard)((e[1], 's' if e[2] in ('13', '14') else 'r'))
        vis.append(on / 30)
        P = k[3]; j = bisect.bisect([p[0] for p in P], w[0][0]) - 1
        if j >= 0: dist.append(math.dist(P[j][1:3], (x, z)))
        go = next((h for h in w if h[1]), None)
        said = [h for h in w if not h[1] and (not go or h[0] < go[0])]
        c = collections.Counter((re.match(r'(no win|no free|not met|not worth|none that)', h[2]) or [h[2][:12]])[0] for h in said)
        why[('hunted: ' if go else 'never hunted: ') + (c.most_common(1)[0][0] if c else 'at once')] += 1
    print(run, 'visible in the 2 min before the fall and not weighed yet, s', q(vis), '| distance from the extractor when first weighed', q(dist))
    print('  what it mostly said before, by raider:', dict(why.most_common(9)))
