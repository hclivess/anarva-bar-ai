"""The ledger: every game we played, in order, each scored against the players who won 1v1 on the same map.

Owner, 2026-12-07: "you dont have any fucking systematic approach, you keep going forward and regressing". One game
judged alone hides what the next change undid (vs112 had no constructor until 6:56, vs113 fixed that and kept vs112's
opening). The ledger puts every game of the series side by side on the same measures, so a regression shows the
game it came in.

    python -I tools/ledger.py [--map "Comet Catcher Remake 1.8"] [--from 95] [--minutes 1,2,4,8,12] [runs/sim/op120 ...]

Rows: runs/vsNN (the real games, in number order, from --from), then any run folder given (an in-memory game,
`runs/sim/<name>`, with g00/infolog.txt). Columns, per minute: metal income, extractors, army metal (the harness's
truth for team 0; a sim run has no harness line and reads our own `[ANV-CHECK]`), the opener (extractors and energy
before the lab, the lab's second, the first constructor's second) and the result.

Each cell is marked against the winners on the same map (`runs/replays.db`, the yardstick, never an AI input):
`+` at or above their median, `~` inside their quartile spread below it, `-` below their first quartile. A `v` marks a
cell worse than the best any earlier game reached: a regression from something we once did. The last line counts the
`+` cells of each game: the score that must not go down from one change to the next.
"""
import argparse, glob, os, re, sqlite3, statistics as st, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DB = os.path.join(ROOT, 'runs', 'replays.db')
LABS = ('armlab', 'armvp', 'armhp', 'armap', 'armsy', 'corlab', 'corvp', 'corhp', 'corap', 'corsy')
CONS = ('armck', 'armcv', 'armch', 'armca', 'corck', 'corcv', 'corch', 'corca')


def q(a):
    a = sorted(x for x in a if x is not None)
    if not a:
        return None
    return a[len(a) // 4], st.median(a), a[(3 * len(a)) // 4]


def winners(mapname, minutes):
    c = sqlite3.connect(DB)
    rows = c.execute("select r.id, t.team from replays r join teams t on t.replay_id=r.id "
                     "where r.file like '1v1/%' and t.won=1 and r.map like ?", ('%' + mapname + '%',)).fetchall()
    if not rows:  # CLAUDE.md: all 1v1 winners only when the map has none
        rows = c.execute("select r.id, t.team from replays r join teams t on t.replay_id=r.id "
                         "where r.file like '1v1/%' and t.won=1").fetchall()
    per = {m: {'m_inc': [], 'mex': [], 'army': []} for m in minutes}
    op = {'mex<lab': [], 'e<lab': [], 'lab_s': [], 'con_s': []}
    for rid, team in rows:
        for m, mi, army, mex in c.execute("select minute, m_inc, army, mex from stats where replay_id=? and team=?", (rid, team)):
            if m in per:
                per[m]['m_inc'].append(mi); per[m]['mex'].append(mex); per[m]['army'].append(army)
        b = c.execute("select frame, unit, fac, static from built where replay_id=? and team=? order by frame", (rid, team)).fetchall()
        lab = next((x for x in b if x[2] == 1), None)
        if lab:
            pre = [x for x in b if x[0] < lab[0] and x[3] == 1]
            op['mex<lab'].append(sum(1 for x in pre if 'mex' in x[1]))
            op['e<lab'].append(sum(1 for x in pre if any(k in x[1] for k in ('solar', 'win', 'tide'))))
            op['lab_s'].append(lab[0] / 30.0)
        con = next((x for x in b if any(x[1].startswith(k) for k in CONS)), None)
        if con:
            op['con_s'].append(con[0] / 30.0)
    return len(rows), {m: {k: q(v) for k, v in d.items()} for m, d in per.items()}, {k: q(v) for k, v in op.items()}


def ours(run, minutes):
    f = os.path.join(run, 'g00', 'infolog.txt')
    if not os.path.exists(f):
        return None
    txt = open(f, encoding='utf-8', errors='replace').read()
    row = {}
    for m in minutes:
        fr = m * 1800
        s = re.search(r'\[HARNESS\] stats f=%d [^\n]*team=0[^\n]*' % fr, txt)
        t = re.search(r'\[HARNESS\] tech f=%d team=0[^\n]*' % fr, txt)
        if s:
            g = lambda k: (lambda x: float(x.group(1)) if x else None)(re.search(k + r'([0-9.]+)', s.group(0)))
            mx = re.search(r'mex=(\d+)/(\d+)', t.group(0)) if t else None
            mex = float(mx.group(1)) + float(mx.group(2)) if mx else None
            if mex is None:  # an in-memory game writes the stats line but no tech line: our own count of extractors
                c = re.search(r'\[ANV-CHECK\] t=%dm [^\n]*\bmex=(\d+)' % m, txt)
                mex = float(c.group(1)) if c else None
            row[m] = {'m_inc': g('m_inc='), 'army': g('army_m='), 'mex': mex}
            continue
        # an in-memory game: our own minute line (sims log `<Anarva>`, real games `<Anarvā-stable>`; the tag is not matched)
        c = re.search(r'\[ANV-CHECK\] t=%dm [^\n]*' % m, txt)
        if c:
            g = lambda k: (lambda x: float(x.group(1)) if x else None)(re.search(r'\b' + k + r'=-?([0-9.]+)', c.group(0)))
            row[m] = {'m_inc': g('mInc'), 'army': g('army'), 'mex': g('mex')}
    built = [(u, int(t)) for u, t in re.findall(r'\[ANV\] built ([a-z0-9_]+) t=([0-9]+)s', txt)]
    lab = next(((u, t) for u, t in built if u in LABS), None)
    op = {}
    if lab:
        pre = [u for u, t in built if t < lab[1]]
        op = {'mex<lab': sum('mex' in u for u in pre), 'e<lab': sum(any(k in u for k in ('solar', 'win', 'tide')) for u in pre),
              'lab_s': lab[1]}
    con = next((t for u, t in built if u in CONS), None)
    if con is not None:
        op['con_s'] = con
    row['op'] = op
    res = os.path.join(run, 'results.json')
    end = re.findall(r'\[HARNESS\] (?:decided|stats) f=(\d+)', txt)
    row['end'] = '%d:%02d' % divmod(int(end[-1]) // 30, 60) if end else '-'
    row['result'] = '-'
    if os.path.exists(res):
        import json
        try:
            row['result'] = json.load(open(res))[0].get('result', '-')
        except Exception:
            pass
    return row


# lower is better for the opener's times; higher for everything else
LOWER = {'lab_s', 'con_s'}


def mark(v, wq, key):
    if v is None or wq is None:
        return ' '
    lo, med, hi = wq
    if key in LOWER:
        return '+' if v <= med else ('~' if v <= hi else '-')
    return '+' if v >= med else ('~' if v >= lo else '-')


def better(a, b, key):
    return a < b if key in LOWER else a > b


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--map', default='Comet Catcher Remake 1.8')
    ap.add_argument('--from', dest='first', type=int, default=95)
    ap.add_argument('--minutes', default='1,2,4,8,12')
    ap.add_argument('runs', nargs='*')
    a = ap.parse_args()
    minutes = [int(x) for x in a.minutes.split(',')]
    n, wm, wo = winners(a.map, minutes)
    runs = []
    for d in glob.glob(os.path.join(ROOT, 'runs', 'vs[0-9]*')):
        k = re.search(r'vs(\d+)$', d)
        if k and os.path.isdir(d) and int(k.group(1)) >= a.first:
            sp = os.path.join(d, 'g00', 'script.txt')
            if os.path.exists(sp) and a.map.lower() not in open(sp, encoding='utf-8', errors='replace').read().lower():
                continue
            runs.append((int(k.group(1)), d))
    runs = [d for _, d in sorted(runs)] + [os.path.abspath(r) for r in a.runs]
    cols = [(m, k) for m in minutes for k in ('m_inc', 'mex', 'army')] + [('op', k) for k in ('mex<lab', 'e<lab', 'lab_s', 'con_s')]
    head = ['%s%s' % (k if m == 'op' else {'m_inc': 'inc', 'mex': 'mex', 'army': 'army'}[k], '' if m == 'op' else '@%d' % m) for m, k in cols]
    print('winners: %d player-games on %s (cell: value, then + at/above their median, ~ inside their spread, - below it; '
          'v worse than an earlier game of ours reached)' % (n, a.map))
    w = 9
    print('%-8s' % 'game' + ''.join('%*s' % (w, h) for h in head) + '  result   +cells')
    print('%-8s' % 'winners' + ''.join('%*s' % (w, '-' if (wo.get(k) if m == 'op' else wm[m][k]) is None else
                                         '%g' % round((wo[k] if m == 'op' else wm[m][k])[1], 1)) for m, k in cols))
    best = {}
    for r in runs:
        row = ours(r, minutes)
        if row is None:
            continue
        cells, plus = [], 0
        for m, k in cols:
            v = row.get('op', {}).get(k) if m == 'op' else row.get(m, {}).get(k)
            wq = wo.get(k) if m == 'op' else wm[m][k]
            if v is None:
                cells.append('%*s' % (w, '-'))
                continue
            mk = mark(v, wq, k)
            plus += mk == '+'
            b = best.get((m, k))
            reg = 'v' if b is not None and better(b, v, k) else ''
            if b is None or better(v, b, k):
                best[(m, k)] = v
            cells.append('%*s' % (w, '%g%s%s' % (round(v, 1), mk, reg)))
        name = os.path.basename(r) if os.path.basename(r) != 'g00' else os.path.basename(os.path.dirname(r))
        print('%-8s' % name[:8] + ''.join(cells) + '  %-4s %5s %3d' % (row['result'][:4], row['end'], plus))


if __name__ == '__main__':
    main()
