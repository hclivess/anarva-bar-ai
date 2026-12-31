"""Closes the record the labs weigh each kind of fighter by (`did=` of `[ANV-FAC]`) with who really killed whom.

`python -P -X utf8 tools/did_close.py <run> [<run> ...]`: of our side's one record (`team::trades`), the last the labs logged: what all
our fighters destroyed and lost, and each kind's largest pairings, beside what the recorder saw to that second (last hits with a named
killer; the record shares a kill by the damage landed, so a kind that finishes others' work reads higher in the truth)."""
import collections
import os
import re
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


def records(line):
    """Each kind a lab line weighs: {our kind: ({their kind: (destroyed, lost)}, (all destroyed, all lost))}."""
    out = {}
    for m in re.finditer(r"(\w+)=-?[\d.]+\(n=\d+ r=-?[\d.]+ did=[\d.]+\[([^\]]*)of (\d+)/(\d+)\]", line):
        out[m[1]] = ({k: (int(a), int(b)) for k, a, b in re.findall(r"(\w+|\?):(\d+)/(\d+)", m[2])}, (int(m[3]), int(m[4])))
    return out


def main(runs):
    import watch
    db = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    cost = {n: m + e / 70 for n, m, e in db.execute("select name,cost_m,cost_e from unitdefs")}
    for run in runs:
        last, seen, every = 0, {}, (0, 0)
        for l in open(f"runs/{run}/g00/infolog.txt", encoding="utf8", errors="replace"):
            f = re.search(r"\[ANV-FAC\] f=(\d+)", l)
            if f:
                for k, (pairs, all_) in records(l).items():
                    last, every = int(f[1]), all_
                    seen[k] = (last, pairs)
        if not seen:
            print(run, "no record in its log (a version before 2026-12-31 logs each player's own pairings)")
            continue
        D = watch.track(run)[1]
        true = collections.Counter()
        for f, _, ours, _, kind, *_, by in D:
            if by in cost and kind in cost:
                true[(kind, by, True) if ours else (by, kind, False), f <= last] += cost[kind]
        print(run, f"all our fighters, booked: destroyed {every[0]}, lost {every[1]}")
        for k, (_, pairs) in sorted(seen.items(), key=lambda x: -sum(b for _, b in x[1][1].values()))[:8]:
            print(f"  {k:10}", "  ".join(f"{t}: booked {a}/{b}, true {true[(k, t, False), True]:.0f}/{true[(k, t, True), True]:.0f}" for t, (a, b) in pairs.items()))


if __name__ == "__main__":
    main(sys.argv[1:])
