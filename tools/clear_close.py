"""Every clearing of old generators for a larger one (`[ANV-CLEAR]`) closed with what came of it: the larger one ordered on that ground
by the same builder, how long after, and how many never were. A generator reclaimed for nothing is worse than one left standing
(sim el_old_1, 2026-12-31: 11 of 12).

    python -I -X utf8 tools/clear_close.py runs/<run> [n]
"""
import glob
import os
import re
import sys

CLEAR = re.compile(r'ANV-CLEAR\] f=(\d+) u=(\d+) (\d+) old generators for (\w+) at \((-?\d+),(-?\d+)\)')
GONE = re.compile(r'ANV-CLEAR\] f=(\d+) u=(\d+) ground clear at \((-?\d+),(-?\d+)\)')
GO = re.compile(r'ANV-GO\] f=(\d+) u=(\d+) (\w+)@(-?\d+),(-?\d+) ')


def close(lines):
    """The clearings of one log in order: [frame, builder, how many, kind, frame of the order there or None, whether the ground was clear]"""
    out = []
    for l in lines:
        m = CLEAR.search(l)
        if m:
            f, u, n, kind, x, z = m.groups()
            out.append([int(f), u, int(n), kind, None, False, (x, z)])
            continue
        m = GONE.search(l)
        if m:
            for c in out:
                c[5] |= c[1] == m[2] and c[6] == (m[3], m[4])
            continue
        m = GO.search(l)
        if m:
            for c in out:
                if c[4] is None and c[1] == m[2] and c[3] == m[3] and c[6] == (m[4], m[5]):
                    c[4] = int(m[1])
    return [c[:6] for c in out]


def main(run, show=12):
    at = lambda f: f'{f // 1800}:{f // 30 % 60:02d}'
    rows, kinds = [], {}
    for p in sorted(glob.glob(os.path.join(run, 'g00', 'infolog*.txt'))):
        with open(p, encoding='utf8', errors='replace') as h:
            rows += close(h)
    for c in rows:
        k = kinds.setdefault(c[3], [0, 0])
        k[0] += 1
        k[1] += c[4] is not None
    print(f'{len(rows)} clearings, {sum(k[1] for k in kinds.values())} built on:', ', '.join(f'{n} {b}/{a}' for n, (a, b) in sorted(kinds.items())))
    lost = [c for c in rows if c[4] is None]
    print(f'reclaimed for nothing: {sum(c[5] for c in lost)} (the rest of those not built on were called away or died first)')
    for c in sorted(lost, key=lambda c: not c[5])[:show]:
        print(f"  not built on: {at(c[0])} u={c[1]} {c[2]} for {c[3]}{', ground clear' if c[5] else ''}")
    return int(any(c[5] for c in lost))


if __name__ == '__main__':
    sys.exit(main(sys.argv[1], *map(int, sys.argv[2:3])))
