"""What the attack parties took of what they were sent for, by their size: `python -I -X utf8 tools/attacks.py <run or infolog> [...]`

First each attack's own story (`course`): when it was sent, with how many, at what, our fighting strength against theirs there as it was forecast,
and how it ended: when, why, and how many were still alive. One given up while most of it lived and it was the stronger is marked `GIVEN UP AHEAD`.
Under each of five units or more, where the recorder ran, what truly became of those sent (`fate`): how many lived at its end, how near their middle one came
to the goal, and the metal lost while standing still, walking and shooting, with what killed those that stood. The log's own count is no truth: v1a270 25:36
told 59 alive of 79 at its end, joiners counted in; 5 of the 79 lived. 48 fell in the minute they stood waiting for 74 more, 37 of them to Ambassadors.
`--path` adds where they were every 20 s.

From each party's closing line (`[ANV-RAIDB] party of N weighed worth= loss=: took= lost=`), so parties out at the same time are
kept apart. Worth is converted, not metal."""
import collections
import os
import re
import statistics
import sys

SIZES = [(1, "1"), (4, "2-4"), (9, "5-9"), (29, "10-29"), (10**9, "30+")]


def rows(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            m = re.search(r"\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?\d+) loss=(-?\d+) spot=(\w+): took=(-?\d+) lost=(-?\d+)", line)
            if m:
                yield int(m[1]), int(m[2]), float(m[3]), float(m[4]), m[5], float(m[6]), float(m[7])


def course(lines):
    """Each attack as [team, sent at (s), units, target kind, spot, ours, theirs, ended at, alive, why, ids of those sent], the three before the
    last None while it is out"""
    out, open_ = [], {}
    for line in lines:
        team = (re.search(r"@t(\d)", line) or [0, "0"])[1]
        if m := re.search(r"\[ANV-RAIDP\] f=(\d+) sent n=(\d+) of \d+ to (\(-?\d+,-?\d+\)) v=\S+ (\w+) .*? us=(-?\d+) them=(-?\d+)", line):
            if (team, m[3]) not in open_:
                out.append([int(team), int(m[1]) / 30, int(m[2]), m[4], m[3], int(m[5]), int(m[6]), None, None, None,
                            {int(u) for u in re.findall(r"\d+", (re.search(r"units=\[([\d, ]+)\]", line) or [0, ""])[1])}])
                open_[team, m[3]] = out[-1]
        elif m := re.search(r"\[ANV-RAIDP\] f=(\d+) end(?: n=(\d+))?(?: at \(\S+\))?(?: spot (\(\S+\)))?: ([^\[@\n]*)", line):
            # (one that names no spot is the team's only one out)
            key = (team, m[3]) if m[3] else next((k for k in open_ if k[0] == team), None)
            if r := open_.pop(key, None):
                r[7:10] = int(m[1]) / 30, int(m[2] or 0), m[4].strip()
    return out


def given_up_ahead(r):
    """Whether attack `r` (`course`) was broken off for something else while most of it lived and it was the stronger"""
    return r[7] is not None and "called off" in r[9] and 2 * r[8] > r[2] and r[5] > r[6]


def standing(units, dead, u, f, f0):
    """The last row (frame, x, z, hp, order, target) of unit `u` at frame `f`, or None where it fell since `f0` (its id may be a new unit's by
    then: v1a270 told 12 alive where 5 were). A row is written only when something
    of the unit changed: one that stands still is where its last row says until it dies"""
    r = next((x for x in reversed(units[u][3]) if x[0] <= f), None) if u in units else None
    return r if r and not any(f0 <= x <= f for x in dead.get(u, ())) else None


def fate(units, deaths, ids, goal, f0, f1, cost):
    """What became of the units `ids` of an attack on `goal` between frames `f0` and `f1`: (alive at the end, nearest their middle one came to the
    goal, {"still"|"walking"|"shooting": metal lost so}, {killer's kind: how many it killed of those that stood still}, the path: [frame,
    alive, standing still, x, z])"""
    dead, lost, by, path = {}, collections.Counter(), collections.Counter(), []
    for d in deaths:
        dead.setdefault(d[1], []).append(d[0])
    for d in deaths:
        if d[1] in ids and f0 <= d[0] <= f1 and d[7] >= 100 and d[0] == min(x for x in dead[d[1]] if x >= f0):
            r = next((x for x in reversed(units[d[1]][3]) if x[0] < d[0]), None) if d[1] in units else None
            did = "shooting" if r and r[4] in (16, 20) else "walking" if r and r[4] else "still"
            lost[did] += cost(d[4])
            if did == "still":
                by[d[9]] += 1
    for f in [*range(f0, f1, 600), f1]:
        at = [r for r in (standing(units, dead, u, f, f0) for u in ids) if r]
        if at:
            path.append([f, len(at), sum(not r[4] for r in at), statistics.median(r[1] for r in at), statistics.median(r[2] for r in at)])
    alive = sum(standing(units, dead, u, f1, f0) is not None for u in ids)
    return alive, min((((p[3] - goal[0]) ** 2 + (p[4] - goal[1]) ** 2) ** 0.5 for p in path), default=None), dict(lost), dict(by), path


def truth(run, attacks, path):
    """The lines told under each attack of five units or more, {its place in `attacks`: [line]}; none for a game without the recorder"""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import live
    import watch
    got = watch.track(run)
    if not got:
        return {}
    (units, deaths, last, _), facts, out = got, live.deffacts(), {}
    clock = lambda f: f"{f // 1800}:{f // 30 % 60:02d}"  # noqa: E731
    for i, r in enumerate(attacks):
        if len(r[10]) < 5:
            continue
        goal = tuple(int(x) for x in re.findall(r"-?\d+", r[4]))
        f0, f1 = round(r[1] * 30), min(last, round(r[7] * 30) if r[7] else last)
        alive, near, lost, by, way = fate(units, deaths, r[10], goal, f0, f1, lambda k: (facts.get(k) or {}).get("cost", 0))
        line = f"       truly {alive} of the {len(r[10])} sent alive at the end; came within {near or 0:.0f} of the goal; metal lost " + ", ".join(
            f"{k} {lost.get(k, 0):.0f}" for k in ("still", "walking", "shooting"))
        if by:
            line += "; those that stood fell to " + ", ".join(f"{live.hum(k) if k not in ('', '-') else 'not recorded'} {n}" for k, n in sorted(by.items(), key=lambda x: -x[1])[:4])
        out[i] = [line] + [f"         {clock(f)} {n} alive, {s} standing still, middle ({x:.0f},{z:.0f})" for f, n, s, x, z in way if path]
    return out


def log_of(p):
    """The infolog of a run's name, all our players' where there is one, or the path itself. Player 0's alone told 6 of v1a273's attacks and none
    of the largest, 282 units of player 1's at 25:30"""
    if os.path.isfile(p):
        return p
    at = os.path.join("runs", p, "g00")
    return next((q for q in (os.path.join(at, "infolog_all.txt"),) if os.path.isfile(q)), os.path.join(at, "infolog.txt"))


def main(paths):
    every, path_too = [], "--path" in paths
    runs = [p for p in paths if p != "--path"]
    paths = [log_of(p) for p in runs]
    clock = lambda s: f"{int(s // 60)}:{int(s % 60):02d}"  # noqa: E731
    for run, path in zip(runs, paths):
        with open(path, encoding="utf-8", errors="replace") as fh:
            got = course(fh)
        print("==", path, len(got), "attacks (strength is worth as the forecast counts it, not metal)")
        told = {} if os.path.isfile(run) else truth(run, got, path_too)
        for i, r in enumerate(got):
            end = "still out" if r[7] is None else f"ended {clock(r[7])}, {r[8]} alive: {r[9]}"
            print(f"  T{r[0]} {clock(r[1])} {r[2]:3} units at {r[3]} {r[4]}, ours {r[5]} v {r[6]}; {end}" + ("  GIVEN UP AHEAD" if given_up_ahead(r) else ""))
            for line in told.get(i, ()):
                print(line)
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
