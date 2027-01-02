"""What the attack parties took of what they were sent for, by their size: `python -I -X utf8 tools/attacks.py <run or infolog> [...]`

First each attack's own story (`course`): when it was sent, with how many, at what, our fighting strength against theirs there as it was forecast,
and how it ended: when, why, and how many were still alive. One given up while most of it lived and it was the stronger is marked `GIVEN UP AHEAD`
(v1a270 25:36: 79 sent at a Wind Turbine, 59 alive when it was called off at 29:29 for 23 sent at Dragon's Teeth).

From each party's closing line (`[ANV-RAIDB] party of N weighed worth= loss=: took= lost=`), so parties out at the same time are
kept apart. Worth is converted, not metal."""
import collections
import os
import re
import sys

SIZES = [(1, "1"), (4, "2-4"), (9, "5-9"), (29, "10-29"), (10**9, "30+")]


def rows(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            m = re.search(r"\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?\d+) loss=(-?\d+) spot=(\w+): took=(-?\d+) lost=(-?\d+)", line)
            if m:
                yield int(m[1]), int(m[2]), float(m[3]), float(m[4]), m[5], float(m[6]), float(m[7])


def course(lines):
    """Each attack as [team, sent at (s), units, target kind, spot, ours, theirs, ended at, alive, why], the last three None while it is out"""
    out, open_ = [], {}
    for line in lines:
        team = (re.search(r"@t(\d)", line) or [0, "0"])[1]
        if m := re.search(r"\[ANV-RAIDP\] f=(\d+) sent n=(\d+) of \d+ to (\(-?\d+,-?\d+\)) v=\S+ (\w+) .*? us=(-?\d+) them=(-?\d+)", line):
            if (team, m[3]) not in open_:
                out.append([int(team), int(m[1]) / 30, int(m[2]), m[4], m[3], int(m[5]), int(m[6]), None, None, None])
                open_[team, m[3]] = out[-1]
        elif m := re.search(r"\[ANV-RAIDP\] f=(\d+) end(?: n=(\d+))?(?: at \(\S+\))?(?: spot (\(\S+\)))?: ([^\[@\n]*)", line):
            # (one that names no spot is the team's only one out)
            key = (team, m[3]) if m[3] else next((k for k in open_ if k[0] == team), None)
            if r := open_.pop(key, None):
                r[7:] = int(m[1]) / 30, int(m[2] or 0), m[4].strip()
    return out


def given_up_ahead(r):
    """Whether attack `r` (`course`) was broken off for something else while most of it lived and it was the stronger"""
    return r[7] is not None and "called off" in r[9] and 2 * r[8] > r[2] and r[5] > r[6]


def log_of(p):
    """The infolog of a run's name, or the path itself"""
    return p if os.path.isfile(p) else os.path.join("runs", p, "g00", "infolog.txt")


def main(paths):
    every = []
    paths = [log_of(p) for p in paths]
    clock = lambda s: f"{int(s // 60)}:{int(s % 60):02d}"  # noqa: E731
    for path in paths:
        with open(path, encoding="utf-8", errors="replace") as fh:
            got = course(fh)
        print("==", path, len(got), "attacks (strength is worth as the forecast counts it, not metal)")
        for r in got:
            end = "still out" if r[7] is None else f"ended {clock(r[7])}, {r[8]} alive: {r[9]}"
            print(f"  T{r[0]} {clock(r[1])} {r[2]:3} units at {r[3]} {r[4]}, ours {r[5]} v {r[6]}; {end}" + ("  GIVEN UP AHEAD" if given_up_ahead(r) else ""))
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
