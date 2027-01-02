"""How each side scales its army: the build power it has, where it stands, what went into fighters, and of what size; the same question as scaling energy.

Owner, 2027-01-02: "yeah but mammoth build time is a little different from sheldons - same problem as with scaling energy is scaling the army" / "note it down
everywhere and turn it into a tool"; and the equation: "resource_per_s = cost * buildpower / buildtime". A lab short of build power picks small units with
reason: a Mammoth holds it nine times as long as a Sheldon.

    python -P -X utf8 tools/army_scale.py v1a272 [v1a273 ...]                    real games, five minutes a row (several games: their mean)
    python -P -X utf8 tools/army_scale.py units Mammoth Sheldon [--power 600]    what each takes: seconds in the lab, metal a second it turns into army

Columns: Construction Turrets standing; advanced labs (with tier-3 factories) and the build power at one (its own and the turrets that reach it, median); build power that truly went
into the ground fighters finished since the row before (their build time over the seconds), and their metal; the share of it in units over 1,500 metal; what
fighters killed of fighters for each metal they lost.
Blind: a turret counts for every lab it reaches, also while it builds something else; a fighter's build time counts in the row it is finished in; a kill goes to
the last shot; `unitdefs` of runs/replays_deep.db has the costs."""
import bisect
import math
import os
import sqlite3
import statistics
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADVANCED = {"armalab", "armavp", "coralab", "coravp", "legalab", "legavp", "armshltx", "corgant", "leggant"}
TURRETS = {"armnanotc", "cornanotc", "legnanotc"}
REACH, BIG, STEP = 400, 1500, 5 * 1800      # a turret's reach; a heavy unit's metal; frames a row


def defs():
    """{code: (metal, build time, build power, speed, armed, flies)}"""
    db = sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    return {r[0]: r[1:] for r in db.execute("SELECT name, cost_m, buildtime, buildpower, speed, armed, air FROM unitdefs")}


def takes(metal, time, power):
    """(seconds in the lab, metal a second) of a unit at `power`: resource a second = cost x build power / build time"""
    return time / power, metal * power / time


def at_labs(labs, turrets, own):
    """The build power at each lab [(x, z, its code)]: its own and that of the turrets [(x, z)] that reach it. `own`: {code: build power}"""
    return [own[c] + sum(own["turret"] for a, b in turrets if math.hypot(a - x, b - z) <= REACH) for x, z, c in labs]


def rows(finished, deaths, stands, last, C):
    """One game's rows [{side: {...}}] from the fighters finished [(frame, ours?, code)], fighters killed by fighters [(frame, ours?, code)] and
    `stands(frame)` -> {side: (turrets, [build power at each advanced lab])}"""
    out = []
    for end in range(STEP, last + 1, STEP):
        now, row = stands(end), {}
        for ours in (True, False):
            made = [C[c] for f, o, c in finished if o == ours and end - STEP <= f < end]
            metal = sum(d[0] for d in made)
            lost, killed = (sum(C[c][0] for f, o, c in deaths if o == s and end - STEP <= f < end) for s in (ours, not ours))
            row[ours] = dict(turrets=now[ours][0], labs=now[ours][1], used=sum(d[1] for d in made) / (STEP / 30), metal=metal,
                             big=sum(d[0] for d in made if d[0] >= BIG), lost=lost, killed=killed)
        out.append(row)
    return out


def game(run, C):
    """`rows` of one real game, None where its places and deaths were not recorded"""
    import live
    import watch
    t = watch.track(run)
    if t is None:
        return None
    units, deaths, last = t[:3]
    fights = lambda c: c in C and C[c][3] and C[c][4] and not C[c][5] and "com" not in c[3:6]  # noqa: E731
    h = live.history(run)
    kinds, frames = h["kinds"], h["frames"]
    mine = {t for t, v in live.setup(run).items() if v.get("ally", 0) == 0}
    own = {c: C[c][2] for c in ADVANCED if c in C} | {"turret": next(C[c][2] for c in TURRETS if c in C)}

    def stands(f):
        i = min(bisect.bisect_left(frames, f), len(frames) - 1)
        got = {True: ([], []), False: ([], [])}
        for k, x, z, _, built, *_ in h["snaps"][i]:
            code, ours = kinds[k][1], kinds[k][0] in mine
            if built >= 100 and code in TURRETS:
                got[ours][0].append((x, z))
            elif built >= 100 and code in own:
                got[ours][1].append((x, z, code))
        return {o: (len(a), at_labs(b, a, own)) for o, (a, b) in got.items()}
    return rows([(u[3][0][0], bool(u[0]), u[2]) for u in units.values() if u[3] and fights(u[2])],
                [(d[0], bool(d[2]), d[4]) for d in deaths if fights(d[4]) and fights(d[9])], stands, last, C)


def table(games):
    """The lines told: the mean of the games that lasted to each row"""
    out = ["until  games | Construction Turrets | advanced labs, build power at one | build power into fighters | fighters' metal | over 1,500 metal | killed a metal lost     (ours / BARb's)"]
    for i in range(max(map(len, games), default=0)):
        on = [g[i] for g in games if len(g) > i]
        two = lambda f: " / ".join(f([g[o] for g in on]) for o in (True, False))  # noqa: E731
        mean = lambda k: lambda q: f"{statistics.mean(x[k] for x in q):,.0f}"  # noqa: E731
        share = lambda a, b, s: lambda q: s.format(sum(x[a] for x in q) / b_) if (b_ := sum(x[b] for x in q)) else "-"  # noqa: E731

        def lab(q):
            p = [v for x in q for v in x["labs"]]
            return f"{len(p) / len(q):.1f} at {statistics.median(p):,.0f}" if p else "none"
        out.append(f"{(i + 1) * 5:3}:00  {len(on):4}  | {two(mean('turrets')):>20} | {two(lab):>33} | {two(mean('used')):>25} | {two(mean('metal')):>15} | "
                   f"{two(share('big', 'metal', '{:.0%}')):>16} | {two(share('killed', 'lost', '{:.2f}'))}")
    return out


def main(argv):
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import academy
    import live
    C, power = defs(), 600.0
    if "--power" in argv:
        i = argv.index("--power")
        power = float(argv[i + 1])
        argv = argv[:i] + argv[i + 2:]
    if argv and argv[0] == "units":
        for w in argv[1:]:
            for c in academy.find(w, {k: 0 for k, v in C.items() if v[0] and v[1]}, live.hum):
                s, m = takes(C[c][0], C[c][1], power)
                print(f"{live.hum(c)} ({c}): {C[c][0]:,.0f} metal, build time {C[c][1]:,.0f}; with {power:,.0f} build power {s:.0f} s in the lab, {m:.0f} metal a second")
        return
    if not argv:
        raise SystemExit(__doc__)
    games = {r: game(r, C) for r in argv}
    for r in [r for r, g in games.items() if g is None]:
        print(f"{r}: places and deaths not recorded")
    print("\n".join(table([g for g in games.values() if g])))


if __name__ == "__main__":
    main(sys.argv[1:])
