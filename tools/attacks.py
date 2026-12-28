"""What the attack parties took of what they were sent for, by their size: `python -I -X utf8 tools/attacks.py <infolog> [...]`

From each party's closing line (`[ANV-RAIDB] party of N weighed worth= loss=: took= lost=`), so parties out at the same time are
kept apart. Worth is converted, not metal."""
import collections
import re
import sys

SIZES = [(1, "1"), (4, "2-4"), (9, "5-9"), (29, "10-29"), (10**9, "30+")]


def rows(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            m = re.search(r"\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?\d+) loss=(-?\d+) spot=(\w+): took=(-?\d+) lost=(-?\d+)", line)
            if m:
                yield int(m[1]), int(m[2]), float(m[3]), float(m[4]), m[5], float(m[6]), float(m[7])


def main(paths):
    every = []
    for path in [*paths, None]:
        got = list(rows(path)) if path else every
        if path:
            every += got
        by = collections.defaultdict(lambda: [0, 0, 0.0, 0.0, 0.0, 0.0])
        for _, n, worth, loss, _, took, lost in got:
            q = by[next(s for top, s in SIZES if n <= top)]
            for i, x in enumerate((1, took > 0, worth, took, loss, lost)):
                q[i] += x
        print("==", path or "all together")
        for _, s in SIZES:
            if s in by:
                q = by[s]
                print("  of %5s: %3d parties, %3d took anything; sent for %7d took %6d (%.2f); told to lose %6d lost %6d"
                      % (s, q[0], q[1], q[2], q[3], q[3] / max(1, q[2]), q[4], q[5]))


if __name__ == "__main__":
    main(sys.argv[1:])
