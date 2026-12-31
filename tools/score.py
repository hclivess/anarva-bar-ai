"""One score for a version, and a verdict on a change: better, worse or can't tell.

A game's score, 0 to 100: every minute, the mean of our share of the army, of the buildings and of the metal income on the map (ours against theirs),
averaged over the minutes compared. After its end a game counts 0 if lost and 100 if won, so a win counts most, then winning sooner, then losing later.
These three shares were chosen by 224 finished real games against BARb (runs/kept/score_2026-12-30/calib.py), not by hand; the kill count tells next to nothing there.

A verdict is given only where the 95 % interval of the difference (Welch) leaves out 0; else "can't tell", with the games a version it would take.

  python -I tools/score.py main=sim/nl_b_ rank=sim/nl_rank_            versions: name=prefix of the games under runs/; the first is what the others are held against
  python -I tools/score.py old=sim/f3_243_oldb_,sim/f3_245_oldb_ new=sim/f3_243_b_,sim/f3_245_b_      several setups: each is compared with its own, then all together
"""
import glob
import math
import re
import sys

STATS = re.compile(r'stats f=(\d+) dead=\w+ team=(\d+) .*?army_m=(\S+) static_m=(\S+) m_inc=(\S+) ')
RESULT = re.compile(r'\[f=0*(\d+)\] \[HARNESS\] RESULT winners=(\d)')
# Student's t, two-sided 95 %, by degrees of freedom; beyond the table the normal's
T95 = [12.71, 4.30, 3.18, 2.78, 2.57, 2.45, 2.36, 2.31, 2.26, 2.23, 2.20, 2.18, 2.16, 2.14, 2.13, 2.12, 2.11, 2.10, 2.09, 2.09]


def t95(df):
    return T95[max(1, int(df)) - 1] if df < len(T95) + 1 else 1.96


def read(lines):
    """A game's record: ({minute: mean share}, (won, minute of the end) or None)"""
    rows, end = {}, None
    for l in lines:
        if '[HARNESS]' not in l:
            continue
        m = STATS.search(l)
        if m:
            rows.setdefault(int(m[1]) // 1800, {})[int(m[2])] = [float(x) for x in m.groups()[2:]]
            continue
        m = RESULT.search(l)
        if m:
            end = (m[2] == '0', int(m[1]) / 1800)
    teams = {t for r in rows.values() for t in r}
    half = len(teams) // 2
    out = {}
    for mi, r in rows.items():
        s = [[sum(v[i] for t, v in r.items() if (t < half) == ours) for i in range(3)] for ours in (True, False)]
        out[mi] = sum(a / (a + b) if a + b > 0 else 0.5 for a, b in zip(*s)) / 3
    return out, end


def score(game, to):
    """0-100 over the minutes 1 to `to`: the share while it is played, 0 after a loss, 100 after a win"""
    share, end = game
    tot, last = 0.0, 0.5
    for mi in range(1, to + 1):
        if end and mi > end[1]:
            tot += 1.0 if end[0] else 0.0
        else:
            last = share.get(mi, last)
            tot += last
    return 100 * tot / to


def spread(v):
    m = sum(v) / len(v)
    return m, sum((x - m) ** 2 for x in v) / (len(v) - 1) if len(v) > 1 else float('inf')


def compare(base, new):
    """Lists of scores, one list a setup, in the same order: (difference, margin at 95 %, verdict, games a version and setup it would take)"""
    d = var = low = 0.0
    k = len(base)
    for a, b in zip(base, new):
        (ma, va), (mb, vb) = spread(a), spread(b)
        d += (mb - ma) / k
        for v, n in ((va, len(a)), (vb, len(b))):
            e = v / n / k ** 2
            var += e
            low += e ** 2 / (n - 1) if n > 1 else float('inf')
    if not math.isfinite(var):
        return d, float('inf'), "can't tell", None
    margin = t95(var ** 2 / low if low else 1e9) * math.sqrt(var)
    verdict = "can't tell" if abs(d) <= margin else 'BETTER' if d > 0 else 'WORSE'
    n = max(len(x) for x in base + new)
    need = math.ceil(n * (1.96 * math.sqrt(var) / d) ** 2) if verdict == "can't tell" and d else None
    return d, margin, verdict, max(need, n + 1) if need else None


def load(prefix):
    out = []
    for p in sorted(glob.glob(f'runs/{prefix}*/g00/infolog.txt')):
        if re.fullmatch(r'\d+', p.replace('\\', '/').split('/')[-3][len(prefix.split('/')[-1]):]):
            with open(p, errors='replace') as f:
                out.append(read(f))
    return out


def whole(sets):
    """The versions' games without those cut short: no result, and over a minute behind the longest open one. How many went"""
    far = max((max(g[0]) for s in sets for x in s for g in x if not g[1] and g[0]), default=0)
    kept = [[[g for g in x if g[1] or g[0] and max(g[0]) >= far - 1] for x in s] for s in sets]
    return kept, sum(len(x) for s in sets for x in s) - sum(len(x) for s in kept for x in s)


def main(argv):
    V = [(a.split('=')[0], [load(p) for p in a.split('=')[1].split(',')]) for a in argv]
    kept, cut = whole([s for _, s in V])
    V = [(n, s) for (n, _), s in zip(V, kept)]
    if cut:
        print(f'{cut} game(s) cut short left out (a crash, or still being played): play them again, or leave the same seeds out of the others')
    if not V or any(not g for _, s in V for g in s) or len({len(s) for _, s in V}) != 1:
        sys.exit('a version without games, or not the same number of setups')
    to = min(max(g[0]) if not g[1] else 10 ** 6 for _, s in V for x in s for g in x)
    if to == 10 ** 6:
        to = max(math.ceil(g[1][1]) for _, s in V for x in s for g in x)
    print(f'to {to}:00 | score 0-100: our mean share of army, buildings and metal income; 0 after a loss, 100 after a win')
    S = [(n, [[score(g, to) for g in x] for x in s], s) for n, s in V]
    for n, sc, s in S:
        allg = [g for x in s for g in x]
        won = sum(1 for g in allg if g[1] and g[1][0])
        lost = sum(1 for g in allg if g[1] and not g[1][0])
        line = f'{n:14} {sum(sum(x) / len(x) for x in sc) / len(sc):5.1f}  games {len(allg)} (won {won}, lost {lost}, open {len(allg) - won - lost})'
        if sc is not S[0][1]:
            d, m, v, need = compare(S[0][1], sc)
            line += f' | {d:+5.1f} +-{m:.1f} {v}' + (f' (about {need} games each to tell a difference of this size)' if need else '')
        print(line)


if __name__ == '__main__':
    main(sys.argv[1:])
