"""The in-memory world (`core-rs/src/play.rs`) against the engine: one game's build timeline set against another's.

    python -I tools/play_check.py runs/sim/solo01/g00 runs/e2e003/g00

Each unit and building our AI finished (`[ANV] built <name> t=<s>s`) is paired with the same one, in the same order of
its kind, in the other game. For each pair it prints the two times and their difference. The summary gives the median
and the largest difference over the first minutes, and the kinds that only one of the games built. The opening is
where the world is checked: once the two games choose differently, the timelines part because of the choices, not
because of the model. A sim run names its tape in `play.txt`; with no second game given, the game that tape came from
is used.
"""
import os
import re
import statistics
import sys

BUILT = re.compile(r'\[ANV\] built (\S+) t=(\d+)s')


def timeline(g):
    out = []
    with open(os.path.join(g, 'infolog.txt'), encoding='utf-8', errors='replace') as f:
        for l in f:
            m = BUILT.search(l)
            if m:
                out.append((m.group(1), int(m.group(2))))
    return out


def source_of(g):
    p = os.path.join(g, 'play.txt')
    if not os.path.exists(p):
        return None
    for l in open(p, encoding='utf-8'):
        if l.startswith('tape: '):
            # play.exe names the tape from core-rs (`../runs/v1a68/g00/tape_0.txt`); read from here, that is one up
            t = os.path.dirname(l[6:].strip())
            for d in (t, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'core-rs', t)):
                if os.path.exists(os.path.join(d, 'infolog.txt')):
                    return d
            return t
    return None


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(2)
    a = sys.argv[1]
    b = sys.argv[2] if len(sys.argv) > 2 else source_of(a)
    if not b:
        sys.exit(f'{a}: no second game and no tape named in play.txt')
    ta, tb = timeline(a), timeline(b)
    seen_a, seen_b = {}, {}
    idx_b = {}
    for n, t in tb:
        idx_b.setdefault(n, []).append(t)
    rows, diffs = [], []
    for n, t in ta:
        k = seen_a.get(n, 0)
        seen_a[n] = k + 1
        other = idx_b.get(n, [])
        if k < len(other):
            d = t - other[k]
            rows.append(f'{n:12s} #{k + 1:<2d} {t:5d}s {other[k]:5d}s {d:+5d}s')
            diffs.append((t, abs(d)))
        else:
            rows.append(f'{n:12s} #{k + 1:<2d} {t:5d}s     -  only in {os.path.basename(os.path.dirname(a.rstrip("/")))}')
    for n, ts in idx_b.items():
        seen_b[n] = len(ts)
    print(f'{a} against {b}: {len(ta)} and {len(tb)} built')
    print('kind          n    this  other   diff')
    print('\n'.join(rows[:60]))
    for upto in (120, 240, 360):
        ds = [d for t, d in diffs if t <= upto]
        if ds:
            print(f'to {upto // 60}:00: {len(ds)} pairs, median |diff| {statistics.median(ds):.0f}s, largest {max(ds)}s')
    only_b = {n: c - seen_a.get(n, 0) for n, c in seen_b.items() if c > seen_a.get(n, 0)}
    if only_b:
        print('more in the other game:', ', '.join(f'{n} +{c}' for n, c in sorted(only_b.items())))


if __name__ == '__main__':
    main()
