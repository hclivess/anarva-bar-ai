"""Where each side's metal went early: `python -I -X utf8 tools/early_spend.py [--to MIN] <run> ...`

By class, the metal in everything that ever stood to MIN (5:00), dead or alive, each at the share it was built to at its
furthest (the harness's record of every unit, every 5 s, `live_units_hist.txt`): mobile units are told apart by their track
through the record, by the most of a kind a team had at once plus those lost, so a unit made and lost between two looks is
missed. Commanders are left out."""
import collections
import sqlite3
import sys


def frames(run):
    """(frame, its rows (ours, name, x, z, share built)) of the harness's record; the first four teams are ours"""
    f, rows = None, []
    with open(f"runs/{run}/g00/LuaUI/Config/live_units_hist.txt", encoding="utf-8", errors="replace") as fh:
        for line in fh:
            q = line.rstrip("\n").split("\t")
            if len(q) == 1:
                if rows:
                    yield f, rows
                f, rows = int(q[0]), []
            elif len(q) >= 7:
                rows.append((int(q[0]), q[1], int(q[3]), int(q[4]), int(q[6]) / 100))
    if rows:
        yield f, rows


def kind(n, d):
    """The class a def is counted in"""
    cost, static, builder, factory, rng, air = d
    if "mex" in n or "moho" in n:
        return "extractors"
    if factory:
        return "labs"
    if static:
        return "towers" if rng else "build turrets" if builder else "energy, stores, radar"
    return "constructors" if builder else "fighters" if rng else "scouts, other"


def main(args):
    to = 5
    if args and args[0] == "--to":
        to, args = float(args[1]), args[2:]
    db = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    u = {r[0]: r[1:] for r in db.execute("select name,cost_m,static,builder,factory,range,air from unitdefs")}
    for run in args:
        spent, count = collections.Counter(), collections.Counter()
        fixed, had, made = {}, collections.Counter(), collections.Counter()
        for f, rows in frames(run):
            if f > to * 1800:
                break
            now = collections.Counter()
            for t, n, x, z, b in rows:
                if n not in u or n.endswith("com"):
                    continue
                if u[n][1]:
                    k = (t, n, x, z)
                    fixed[k] = max(fixed.get(k, 0), b)
                elif b >= 1:
                    now[(t, n)] += 1
            for k in set(now) | set(had):
                made[k] += max(0, now[k] - had[k])
            had = now
        for (t, n, _, _), b in fixed.items():
            spent[(t < 4, kind(n, u[n]))] += u[n][0] * b
            count[(t < 4, kind(n, u[n]))] += b >= 1
        for (t, n), c in made.items():
            spent[(t < 4, kind(n, u[n]))] += u[n][0] * c
            count[(t < 4, kind(n, u[n]))] += c
        print(f"{run} to {to:g}:00, metal (finished): " + "; ".join(
            f"{k} {spent[(True, k)]:.0f} ({count[(True, k)]}) v {spent[(False, k)]:.0f} ({count[(False, k)]})"
            for k in sorted({k for _, k in spent}, key=lambda k: -spent[(True, k)])))


if __name__ == "__main__":
    main(sys.argv[1:])
