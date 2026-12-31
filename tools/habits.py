"""How our side builds beside the winners of recorded team games: habits a count of buildings (bases.py) doesn't show.

- wind generators in a row: how many one builder raises one after another to 10:00, against the winners whose wind was nearest;
- advanced constructors a team of four made by 15:00 and 20:00, the upgraded extractors finished by then, and upgrades each.
Medians. Found by scripts run by hand on 2026-12-31 (rows.py, adv_con.py in runs/kept); owner: "you keep watching real player games but
you never take any notes really" / "rework all remaining manual tasks to tools".

    python -P -X utf8 tools/habits.py runs/<run>          (a 4v4 of ours, or a practice 4v4: runs/sim/es_<version>_<seed>)
"""
import collections
import glob
import os
import re
import sqlite3
import statistics as S
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ADVANCED = ("ack", "acv", "aca")
NEAREST = 7  # recorded games set beside ours: as many as had our wind within 2.5 when this was measured


def in_rows(orders):
    """The lengths of the rows of wind generators in each builder's orders: {builder: [(time, kind without its faction)]}."""
    out = []
    for q in orders.values():
        out += [len(x) for x in re.findall("w+", "".join("w" if k == "win" else "o" for _, k in sorted(q)))]
    return out


def told(rows):
    """(mean row, share of the wind generators that stand in a row of three or more)."""
    return (S.mean(rows), sum(x for x in rows if x > 2) / sum(rows)) if rows else (0.0, 0.0)


def recorded(c, w):
    """Each recorded team game's winners: (mean wind, row told, {minute: (advanced constructors, upgraded) a team of four})."""
    teams = collections.defaultdict(dict)
    for r, t, a, won in w.execute("select replay_id,team,ally,won from teams"):
        teams[r][t] = (a, won)
    still = {n for n, s in c.execute("select name,speed from unitdefs") if s == 0}
    out = []
    for (r,) in c.execute("select distinct replay_id from d_meta").fetchall():
        q = teams.get(r, {})
        m = collections.Counter(a for a, _ in q.values())
        won = [t for t, v in q.items() if v[1]]
        if len(m) != 2 or min(m.values()) < 3 or max(m.values()) > 5 or not won:
            continue
        wind, end = c.execute("select avg(wind), max(f) from d_res where replay_id=?", (r,)).fetchone()
        jobs, done = collections.defaultdict(list), collections.Counter()
        for t, d, b, born, f in c.execute("select team,def,builder_u,born_f,done_f from d_unit where replay_id=? and born_f<36000", (r,)):
            if t not in won:
                continue
            if d in still and b is not None and born < 18000:
                jobs[b].append((born, d[3:]))
            for mi in (15, 20):
                if f and f <= mi * 1800 and (d[3:] in ADVANCED or d[3:] == "moho"):
                    done[mi, d[3:] != "moho"] += 4 / len(won)
        out.append((wind or 0, told(in_rows(jobs)), {mi: (done[mi, True], done[mi, False]) for mi in (15, 20) if (end or 0) >= mi * 1800}))
    return out


def ours(logs):
    """The same of our side, from its players' logs (lines)."""
    jobs, done, wind, last = collections.defaultdict(list), collections.Counter(), [], 0
    for l in logs:
        m = re.search(r"\[ANV-GO\] f=(\d+) u=(\d+) \w{3}(\w+)@", l)
        if m and int(m[1]) < 18000:
            jobs[m[2]].append((int(m[1]), m[3]))
        m = re.search(r"\[ANV\] built \w{3}(\w+) t=(\d+)", l)
        if m:
            last = max(last, int(m[2]))
            for mi in (15, 20):
                if int(m[2]) <= mi * 60 and (m[1] in ADVANCED or m[1] == "moho"):
                    done[mi, m[1] != "moho"] += 1
        m = re.search(r"\| wind now=([\d.]+)", l)
        if m:
            wind.append(float(m[1]))
    return S.mean(wind or [0]), told(in_rows(jobs)), {mi: (done[mi, True], done[mi, False]) for mi in (15, 20) if last >= mi * 60 - 60}


def main():
    d = os.path.join(ROOT, sys.argv[1], "g00")
    script = open(os.path.join(d, "script.txt"), errors="replace").read() if os.path.exists(os.path.join(d, "script.txt")) else ""
    if script and len(re.findall(r"\[team\d+\]", script, re.I)) < 6:
        return print("not a team game: the recorded habits are of games of 3-5 a side")
    logs = (l for p in glob.glob(d + "/infolog.txt") + glob.glob(d + "/infolog_t[123].txt") for l in open(p, encoding="utf8", errors="replace"))
    wind, (row, share), made = ours(logs)
    db = lambda n: sqlite3.connect(f"file:{ROOT}/runs/{n}?mode=ro", uri=True)
    R = recorded(db("replays_deep.db"), db("replays.db"))
    near = [x for x in sorted(R, key=lambda x: abs(x[0] - wind)) if x[1][0]][:NEAREST]
    print(f"wind {wind:.1f}: wind generators one builder raises in a row to 10:00: ours {row:.1f}, {share:.0%} in rows of 3 or more | winners"
          f" (wind {min(x[0] for x in near):.1f}-{max(x[0] for x in near):.1f}, {len(near)} games) {S.median(x[1][0] for x in near):.1f}, {S.median(x[1][1] for x in near):.0%}")
    for mi, (a, u) in made.items():
        W = [x[2][mi] for x in R if mi in x[2]]
        print(f"{mi}:00, a team of four: advanced constructors made {a} | winners {S.median(x[0] for x in W):.0f}; upgraded extractors {u} | {S.median(x[1] for x in W):.0f};"
              f" upgrades each {u / max(a, 1):.1f} | {S.median(x[1] / x[0] for x in W if x[0]) if any(x[0] for x in W) else 0:.1f} ({len(W)} games)")


if __name__ == "__main__":
    main()
