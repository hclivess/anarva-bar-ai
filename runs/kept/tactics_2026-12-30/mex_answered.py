"""Version against version on one recorded game: of the extractors ground units took, how many had a hunt on the killer (or one of its pack, within
900 of it) in time by its own word, and what the hunts did over all. The logs are <prefix>_<team>.log of all four players' replays; a replay
carries no orders out. python -P -X utf8 mex_answered.py <run> <to min> <prefix> [<prefix> ..]"""
import sys, math, re, bisect, collections
sys.path.insert(0, 'tools')
import watch
run, to = sys.argv[1], float(sys.argv[2])
U, D = watch.track(run)[:2]
def at(P, f):
    i = bisect.bisect([p[0] for p in P], f) - 1
    return None if i < 0 or P[-1][0] < f - 60 else P[i]
for pre in sys.argv[3:]:
    H, n, hunters, off, left, force = [], 0, 0, 0, collections.Counter(), 0
    for t in range(4):
        T = open(f'{pre}_{t}.log', encoding='utf8', errors='replace').read()
        off += len(set(re.findall(r'\[ANV-HUNT\] f=(\d+ end #\d+ on #\d+ called off)', T)))
        for m in re.finditer(r'\[ANV-HUNT\] f=(\d+) \w+ #(\d+) at \([^)]*\) n=(\d+) [^\n]*? t=(\d+)', T):
            H.append((int(m[1]), int(m[2]), int(m[4]))); n += 1; hunters += int(m[3])
        for m in re.finditer(r'\[ANV-HUNT\] f=\d+ left \w+ #\d+ at \([^)]*\) (no win|no free|not met|not worth|none that)', T): left[m[1]] += 1
        force += sum(int(x) for x in re.findall(r'hunt\.force=[\d.]+/(\d+)', T))
    H.sort(); al = hit = intime = 0
    for r in D:
        f, i, ours, team, kind, x, z = r[:7]
        if not ours or f > to * 1800 or not kind.endswith(('mex', 'moho')) or r[7] < 100 or not r[8].isdigit(): continue
        k = U.get(int(r[8]))
        if not k or k[0] or r[9].startswith(('corhurc', 'corshad', 'corape')): continue
        al += 1; ok = any_ = False
        for h in H:
            if h[0] < f - 2700 or h[0] > f: continue
            a, b = at(k[3], h[0]), U.get(h[1]) and at(U[h[1]][3], h[0])
            if h[1] == int(r[8]) or a and b and math.dist(a[1:3], b[1:3]) <= 900:
                any_ = True; ok |= h[0] + h[2] * 30 <= f
        hit += any_; intime += ok
    print(pre[-9:], f'extractors {al}: killer or its pack hunted {hit}, in time {intime} | hunts {n} hunters {hunters} ended for another {off} | fights weighed {force} | left', dict(left))
