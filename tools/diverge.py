"""Memory against the real game: where the in-memory world plays a different game from the real one (owner, 2026-12-18:
"memory divergence doesnt have any gates? add gates on both metal, energy and any other divergence").

The rules say "make it perfect in memory, then make the real game match it": that only holds while memory plays the game
the real one plays. v1a59-v1a68 (od37's code, Comet Catcher) against od37's own memory games on the Comet Catcher tape: at
10:00 memory stood at 109 units, 17 extractors, 41.6 metal a second and 3,535 metal of army; the real v1a64 at 42, 7,
19.2 and 886. Nothing measured it, so a month of fixes was judged in a world twice as rich as the real one.

What is set side by side, per game minute, for both teams' sides of our own play:
  - the harness's own measures (`[HARNESS] stats` and `tech` lines, the same in both): metal and energy income, metal and
    energy in store, army and building metal, units, metal killed and lost, extractors, constructors, labs;
  - seconds stalled on energy (`[HARNESS] stall ... ends secs=`), in the window up to the minute;
  - the army's share of time in each mode (`[ANV-ARMY]`), in the window;
  - each kind of ours finished in the window (`[ANV] built`), as a tag: the lab, the first units, the energy;
  - every `[ANV-*]` tag's count in the window: any decision the Brain takes at a different rate in memory (any other
    divergence; a tag that only one side logs is told too).

A quantity diverges at a minute when the real games' median lies outside the whole range the memory games span there.
No tolerance is added: the memory games' own spread over their seeds is the scale (at least 4 of them, owner
2026-12-17), so a real game memory could have played is never told.

  python -I tools/diverge.py --mem "runs/sim/seed_od37_*" runs/v1a59 runs/v1a60 ...
  python -I tools/diverge.py --of runs/v1a64     the run against its own code's memory games (made when missing)
  python -I tools/diverge.py --check ...      exit 1 on any divergence (the `diverge` gate)
"""
import argparse
import glob
import os
import re
import statistics as st
import sys
from collections import Counter, defaultdict

MINUTES = (3, 5, 8, 10, 12, 15, 18, 20, 24, 28, 32, 36)
STATS = ('m_inc', 'e_inc', 'army_m', 'static_m', 'units', 'killed_m', 'lost_m')
STORE = re.compile(r' m=([0-9.]+)/[0-9.]+ e=([0-9.]+)/')
STAT = re.compile(r'\[HARNESS\] stats f=(\d+) [^\n]*?team=0 ([^\n]*)')
TECH = re.compile(r'\[HARNESS\] tech f=(\d+) team=0 ([^\n]*)')
STALL = re.compile(r'\[HARNESS\] stall f=(\d+) team=0 ends secs=([0-9.]+)')
ARMY = re.compile(r'\[ANV-ARMY\] f=(\d+) (\w+)')
TAG = re.compile(r'\[ANV-([A-Z]+)\] f=(\d+)')
# each kind we finished, by its game second: the same `[ANV] built` line in both (v1a59-v1a68 opened with a vehicle lab
# and Blitzes every game, od37's memory games with a bot lab and Hammers every game: no quantity above told it)
BUILT = re.compile(r'\[ANV\] built ([a-z0-9_]+) t=(\d+)s')
# Our own tags only: a real infolog carries the engine's and the widgets' lines too, memory's only ours and the harness's.


def read(path):
    """One game: {minute: {quantity: value}}, for the minutes the game reached."""
    f = os.path.join(path, 'g00', 'infolog.txt') if os.path.isdir(path) else path
    if not os.path.exists(f):
        return None
    out = defaultdict(dict)
    stall = []
    modes = []
    tags = []
    built = []
    end = 0
    for line in open(f, encoding='utf-8', errors='replace'):
        m = STAT.search(line)
        if m:
            fr = int(m.group(1))
            end = max(end, fr)
            if fr % 1800 == 0 and fr // 1800 in MINUTES:
                d = out[fr // 1800]
                rest = m.group(2)
                for k in STATS:
                    q = re.search(r'(?:^| )' + k + r'=(-?[0-9.]+)', rest)
                    if q:
                        d[k] = float(q.group(1))
                q = STORE.search(' ' + rest)
                if q:
                    d['m_store'] = float(q.group(1))
                    d['e_store'] = float(q.group(2))
            continue
        m = TECH.search(line)
        if m:
            fr = int(m.group(1))
            if fr % 1800 == 0 and fr // 1800 in MINUTES:
                d = out[fr // 1800]
                q = re.search(r'mex=(\d+)/(\d+)', m.group(2))
                if q:
                    d['mex'] = float(q.group(1)) + float(q.group(2))
                q = re.search(r'con=(\d+)', m.group(2))
                if q:
                    d['con'] = float(q.group(1))
                q = re.search(r'lab=(\d+)/(\d+)/(\d+)', m.group(2))
                if q:
                    d['labs'] = float(sum(int(x) for x in q.groups()))
            continue
        m = STALL.search(line)
        if m:
            stall.append((int(m.group(1)), float(m.group(2))))
            continue
        m = ARMY.search(line)
        if m:
            modes.append((int(m.group(1)), m.group(2)))
        m = TAG.search(line)
        if m:
            tags.append((int(m.group(2)), m.group(1)))
        m = BUILT.search(line)
        if m:
            built.append((int(m.group(2)) * 30, m.group(1)))
    # windows: from the previous listed minute to this one
    prev = 0
    for mi in MINUTES:
        if mi * 1800 > end:
            break
        lo, hi = prev * 1800, mi * 1800
        d = out[mi]
        d['stall_s'] = sum(s for fr, s in stall if lo < fr <= hi)
        span = Counter()
        for (fa, ma), (fb, _) in zip(modes, modes[1:] + [(hi, None)]):
            a, b = max(fa, lo), min(fb, hi)
            if b > a:
                span[ma] += b - a
        tot = sum(span.values())
        for k in ('attack', 'defend', 'intercept', 'raid', 'retreat'):
            d['army_' + k] = span[k] / tot if tot else 0.0
        c = Counter(t for fr, t in tags if lo < fr <= hi)
        for t, n in c.items():
            d['tag_' + t] = float(n)
        d['_tags'] = set(c)
        for k, n in Counter(u for fr, u in built if lo < fr <= hi).items():
            d['tag_built_' + k] = float(n)
        prev = mi
    return {mi: d for mi, d in out.items() if mi * 1800 <= end}


def compare(real, mem):
    """Rows (minute, quantity, real median, memory min, memory max, diverges)."""
    rows = []
    for mi in MINUTES:
        r = [g[mi] for g in real if mi in g]
        s = [g[mi] for g in mem if mi in g]
        # a minute is judged where half the real games or more still play it and at least 4 memory games do
        if len(r) * 2 < len(real) or len(s) < 4 or not r:
            continue
        keys = set()
        for d in r + s:
            keys |= {k for k in d if not k.startswith('_')}
        for k in sorted(keys):
            if k.startswith('tag_'):
                rv = [d.get(k, 0.0) for d in r]
                sv = [d.get(k, 0.0) for d in s]
            else:
                rv = [d[k] for d in r if k in d]
                sv = [d[k] for d in s if k in d]
                if not rv or len(sv) < 4:
                    continue
            med = st.median(rv)
            lo, hi = min(sv), max(sv)
            rows.append((mi, k, med, lo, hi, med < lo or med > hi))
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--mem', help='glob of the memory games (same code, same map)')
    ap.add_argument('--of', help="a real run: its memory games from mem_of.py (made when missing), the run judged alone")
    ap.add_argument('--check', action='store_true', help='exit 1 on any divergence')
    ap.add_argument('--all', action='store_true', help='print the rows that agree too')
    ap.add_argument('runs', nargs='*')
    ap.set_defaults(runs=[])
    a, rest = ap.parse_known_args()
    a.runs = a.runs or rest
    if a.of:
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # run with -I: its own folder is off the path
        import mem_of
        a.mem = mem_of.make(a.of) or mem_of.sets(a.of)[3]
        a.runs = a.runs or [a.of]
    if not a.mem or not a.runs:
        ap.error('--mem with runs, or --of RUN')
    real = [g for g in (read(p) for p in a.runs) if g]
    mem = [g for g in (read(p) for p in sorted(glob.glob(a.mem))) if g]
    print(f'diverge: {len(real)} real game(s) against {len(mem)} memory game(s) ({a.mem})')
    if len(mem) < 4:
        print('diverge: fewer than 4 memory games: nothing judged (owner, 2026-12-17: at least 4 games a version)')
        return 1 if a.check else 0
    rows = compare(real, mem)
    bad = [x for x in rows if x[5]]
    # largest first: how far outside the memory range, over that range's width (or the value where memory has no spread)
    def far(x):
        mi, k, med, lo, hi, _ = x
        w = (hi - lo) or max(abs(hi), 1.0)
        return (lo - med if med < lo else med - hi) / w
    print(f'diverge: {len(bad)} of {len(rows)} quantity-minutes outside every memory game')
    for mi, k, med, lo, hi, b in sorted(bad, key=far, reverse=True) + ([x for x in rows if not x[5]] if a.all else []):
        print(f'  {mi:>2}:00 {k:<18} real {med:>9.1f}  memory {lo:>9.1f} .. {hi:<9.1f} {"DIVERGES" if b else "ok"}')
    return 1 if (a.check and bad) else 0


if __name__ == '__main__':
    sys.exit(main())
