"""Closes what a lab said of each kind of fighter it made against what the kind did.

`python -P -X utf8 tools/kind_close.py <run> [<run> ...] [--to minute]`: by kind, the median worth told for a metal of it when it was
picked (`[ANV-FAC] next`, `v=`), and the metal its last hits took of theirs, buildings too, for each metal of it lost. Below,
whether the kinds told as better were better (rank agreement, by the metal lost), and what the dear and the cheap ones did.
Last hits only, and a kill on a raider that saved an extractor isn't counted: compare the kinds, not one figure with 1."""
import collections
import re
import sqlite3
import statistics
import sys

sys.path.insert(0, 'tools')


def agreement(rows):
    """How often, over the pairs of kinds, the one told as better did better: 1 always, 0.5 as a coin would, each pair by
    the smaller metal of the two. `rows`: (told, did, metal lost)"""
    good = whole = 0.0
    for i, a in enumerate(rows):
        for b in rows[:i]:
            if a[0] != b[0] and a[1] != b[1]:
                w = min(a[2], b[2])
                whole += w
                good += w * ((a[0] > b[0]) == (a[1] > b[1]))
    return good / whole if whole else None


def main(argv):
    """Prints the table over all the runs named together"""
    import watch
    to = float(argv.pop(argv.index('--to') + 1)) if '--to' in argv else 999
    runs = [a for a in argv if a != '--to']
    u = {n: (m, r or 0, s, b) for n, m, r, s, b in sqlite3.connect('file:runs/replays_deep.db?mode=ro', uri=True).execute(
        'select name,cost_m,range,static,builder from unitdefs')}
    fighter = lambda n: n in u and u[n][1] > 0 and not u[n][2] and not u[n][3]
    told, lost, kill, fkill = collections.defaultdict(list), collections.Counter(), collections.Counter(), collections.Counter()
    for run in runs:
        for l in open(f'runs/{run}/g00/infolog.txt', encoding='utf8', errors='replace'):
            m = re.search(r'\[ANV-FAC\] f=(\d+) next (\w+) fighter v=([\d.]+)', l)
            if m and int(m[1]) < to * 1800:
                told[m[2]].append(float(m[3]))
        for d in watch.track(run)[1]:
            n, k = d[4], str(d[-1])
            if d[0] >= to * 1800 or n not in u:
                continue
            if d[2] and fighter(n):
                lost[n] += u[n][0]
            elif not d[2] and k in u:
                kill[k] += u[n][0]
                fkill[k] += u[n][0] * fighter(n)
    rows = [(statistics.median(told[n]), kill[n] / lost[n], lost[n], n) for n in lost if told[n]]
    for t, did, m, n in sorted(rows, key=lambda r: -r[2])[:20]:
        print(f'  {n:12} cost {u[n][0]:6.0f} picked {len(told[n]):4} told {t:5.2f} did {did:5.2f} (fighters {fkill[n] / m:4.2f}) lost {m:7.0f}')
    a = agreement([r[:3] for r in rows])
    print('told better was better:', '-' if a is None else f'{a:.2f} of the pairs (0.50 is a coin)')


if __name__ == '__main__':
    main(sys.argv[1:])
