"""Why does a version play worse? Two versions' games from the same starts: when they part, where the metal goes, to what, and which forecasts were wrong.

    python -P -X utf8 tools/why_worse.py <until min> <runA,runA2,...> <runB,runB2,...>      (the same starts in the same order; B is the one asked about)

Owner, 2027-01-02: "you need to always ask yourself why it plays worse not jsut reverse it" / "tool everyhting". Per pair of games:
  - our fighters' metal made, lost and killed each 4 minutes, A beside B, and the first stretch where B trades clearly worse;
  - B's losses by where: at home (within 2,500 of where one of our players began) or out, beside A's;
  - B's largest losses (one place, one minute): which player, how much, what was killed there, to what;
  - what the attacks were told to lose against what they lost (`[ANV-RAIDB]`, converted worth, not metal).
It shows where to look, not the cause: that is read from the logs at the minute it names. A kill goes to the last shot; a unit lost while being built counts
for the part built, and in games in memory before version `rh` every death reads as whole, so those never seen alive in the track are left out."""
import collections
import os
import re
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

STEP = 7200
HOME = 2500.0
RAIDB = re.compile(r"\[ANV-RAIDB\] f=(\d+) .*?loss=(-?[\d.]+).*?lost=(-?[\d.]+)")


def costs():
    db = sqlite3.connect("runs/replays_deep.db")
    return {n: m for n, m in db.execute("select name,cost_m from unitdefs where armed and not static") if "com" not in n[3:6]}


def losses(units, deaths, cost, until):
    """our fighters' deaths up to `until`: [(frame, x, z, team, metal, killer's kind)], without those never seen alive"""
    return [(d[0], d[5], d[6], d[3], cost[d[4]] * d[7] / 100, d[9]) for d in deaths if d[2] and d[4] in cost and d[1] in units and d[0] <= until]


def kills(units, deaths, cost, until):
    return [(d[0], d[5], d[6], d[3], cost[d[4]] * d[7] / 100, d[9]) for d in deaths if not d[2] and d[4] in cost and d[1] in units and d[0] <= until]


def parts(lost, killed, steps):
    """[(lost, killed)] for each stretch of STEP frames"""
    out = [[0.0, 0.0] for _ in range(steps)]
    for i, rows in enumerate((lost, killed)):
        for r in rows:
            out[min(r[0] // STEP, steps - 1)][i] += r[4]
    return out


def parted(a, b):
    """The first stretch where B's losses less its kills are the worse by more than a tenth of all A lost and killed by then; None if never"""
    sa = sb = total = 0.0
    for i, (x, y) in enumerate(zip(a, b)):
        sa += x[0] - x[1]
        sb += y[0] - y[1]
        total += x[0] + x[1]
        if sb - sa > 0.1 * total and sb > sa + 1000:
            return i
    return None


def spots(lost, n=5, within=1500.0, secs=60):
    """The largest losses in one place within a minute, each death counted once: [(metal, frame, x, z, rows)]"""
    left, out = list(lost), []
    while left and len(out) < n:
        best = max(({"rows": [r for r in left if 0 <= r[0] - c[0] <= secs * 30 and (r[1] - c[1]) ** 2 + (r[2] - c[2]) ** 2 <= within ** 2]} for c in left),
                   key=lambda g: sum(r[4] for r in g["rows"]))["rows"]
        m = sum(r[4] for r in best)
        out.append((m, best[0][0], sum(r[1] for r in best) / len(best), sum(r[2] for r in best) / len(best), best))
        gone = set(map(id, best))
        left = [r for r in left if id(r) not in gone]
    return out


def clock(f):
    return f"{f // 1800}:{f % 1800 // 30:02}"


def told(run):
    """(forecast loss, true loss, how many) of the attacks that ended"""
    import glob
    t = [0.0, 0.0, 0]
    for p in glob.glob(f"runs/{run}/g00/infolog*.txt"):
        if p.endswith("_all.txt"):
            continue
        for ln in open(p, encoding="utf8", errors="replace"):
            m = RAIDB.search(ln) if "[ANV-RAIDB]" in ln else None
            if m:
                t = [t[0] + float(m[2]), t[1] + float(m[3]), t[2] + 1]
    return t


def main():
    import live
    import watch
    until = int(float(sys.argv[1]) * 1800)
    cost, steps = costs(), -(-until // STEP)
    for ra, rb in zip(sys.argv[2].split(","), sys.argv[3].split(",")):
        g = []
        for r in (ra, rb):
            units, deaths = watch.track(r)[:2]
            homes = list({u[1]: u[3][0][1:3] for u in units.values() if u[0] and u[3] and u[3][0][0] < 900}.values())
            lost, killed = losses(units, deaths, cost, until), kills(units, deaths, cost, until)
            made = collections.Counter(min(u[3][0][0] // STEP, steps) for u in units.values() if u[0] and u[2] in cost and u[3])
            g.append((lost, killed, [made[i] and sum(cost[u[2]] for u in units.values() if u[0] and u[2] in cost and u[3] and u[3][0][0] // STEP == i) for i in range(steps)],
                      parts(lost, killed, steps), homes))
        print(f"== {ra} (A) beside {rb} (B), our fighters' metal")
        for i in range(steps):
            print(f"  {i * 4:2}-{i * 4 + 4:2} min | made {g[0][2][i]:6.0f} v {g[1][2][i]:6.0f} | lost {g[0][3][i][0]:6.0f} v {g[1][3][i][0]:6.0f} | killed {g[0][3][i][1]:6.0f} v {g[1][3][i][1]:6.0f}")
        i = parted(g[0][3], g[1][3])
        print("  B trades clearly worse from " + (f"{i * 4}-{i * 4 + 4} min on" if i is not None else "no minute: look at what is made, not at the fights"))
        for name, (lost, _, _, _, homes) in zip("AB", g):
            at = sum(r[4] for r in lost if any((r[1] - h[0]) ** 2 + (r[2] - h[1]) ** 2 <= HOME ** 2 for h in homes))
            print(f"  {name}: lost at home {at:6.0f}, out {sum(r[4] for r in lost) - at:6.0f}; attacks told to lose / lost (worth) {'%.0f / %.0f in %d' % tuple(told((ra, rb)['AB'.index(name)]))}")
        for m, f, x, z, rows in spots(g[1][0]):
            k = sum(r[4] for r in g[1][1] if f <= r[0] <= f + 1800 and (r[1] - x) ** 2 + (r[2] - z) ** 2 <= 1500 ** 2)
            who, by = collections.Counter(), collections.Counter()
            for r in rows:
                who[f"T{r[3]}"] += r[4]
                by[live.hum(r[5]) if r[5] != "-" else "?"] += r[4]
            print(f"  B {clock(f)} ({x:.0f},{z:.0f}) lost {m:.0f}, killed {k:.0f} there; " + ", ".join(f"{t} {v:.0f}" for t, v in who.most_common(3)) + " | to " + ", ".join(f"{t} {v:.0f}" for t, v in by.most_common(4)))


if __name__ == "__main__":
    main()
