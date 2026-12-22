"""join_close.py: micro's joins closed against what happened (owner, 2026-12-21: "improve it make it match").

    python -I tools/join_close.py <runs/sim/<game> | runs/<run>> ... [--worst N]

A join (`[ANV-STEP] ... joins #<foe> with <n> loss= worth= all= t= fire= hp=`) sends free army units at a foe that micro's
closers fight, priced by `come_as_they_walk`. For each join, from the game's truth (`truth.txt`, memory games), over the
forecast's own seconds `t` (to the end of the game's minute when it forecast no fall):
  - fell: whether the foe died by then (forecast: it does whenever t is finite);
  - lost: the metal-worth of the join's units dead by then, killed by anything (forecast: `loss`);
  - dealt: the damage the join's units put on any foe by then (forecast: `hp`, the health of the clump their guns reach
    from their firing places, the target's and its screen's: jl's joined units put 301,134 on others and 139,497 on
    their targets, so a join is priced against the clump).
With `[ANV-JOIN]` lines (one a join: its clump and every unit of ours in the fight, closers and joined, each as `id:fire:first shot:forecast death`) it closes the
whole fight first: the clump's health against what the fight's units dealt it, and against all of ours; the loss of all
the fight's units. It prints the totals, how many forecasts of a fall came true, the lost against the forecast loss (sum, and the share of
joins within half and twice of it), and the worst joins by lost over forecast. Sim v3_0's joins at Goliath #5397 forecast
1,757 and lost 8,987 (2026-12-21): what the gate on this tool would have caught.

Then every unit a fight forecast to fire that hit nothing in the fight's seconds, in one cause each (the first that
holds, `CAUSES`), weighed by the damage the forecast gave it: which assumption of the forecast broke, largest first
(sims blip_0-3: a unit gone idle carried 9.3% of all forecast damage, the largest).
"""
import collections
import math
import os
import re
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stop_gates as sg  # noqa: E402

STEP = re.compile(r"\[ANV-STEP\] f=(\d+) u=(\d+) joins #(\d+) with (\d+) loss=(\d+) worth=(\d+) all=(\d+) t=(\S+) fire=\d+ hp=(\d+)")
FPS = 30


def close(g00, cost):
    """[(frame, foe, foe kind, units, forecast loss, worth, forecast secs, fell, lost, clump hp, dealt)] of one game's
    joins"""
    dead, kind = {}, {}
    hits = collections.defaultdict(list)
    for ln in open(os.path.join(g00, "truth.txt"), encoding="utf-8", errors="replace"):
        p = ln.split()
        if len(p) >= 5 and p[0] == "dead":
            dead[p[3]] = int(p[1])
        if len(p) >= 5 and p[0] in ("born", "dead"):
            kind[p[3]] = p[4]
        if len(p) >= 6 and p[0] == "hit" and p[2] == "0":
            hits[p[3]].append((int(p[1]), float(p[5])))
    groups = collections.defaultdict(list)
    for ln in open(os.path.join(g00, "infolog.txt"), encoding="utf-8", errors="replace"):
        m = STEP.search(ln)
        if m:
            groups[(int(m.group(1)), m.group(3))].append((m.group(2), int(m.group(5)), int(m.group(6)), m.group(8), int(m.group(9))))
    out = []
    for (f0, foe), us in sorted(groups.items()):
        _, loss, worth, ts, hp = us[0]
        t = float(ts) if ts.replace(".", "", 1).isdigit() else math.inf
        end = f0 + FPS * (t if math.isfinite(t) else 60)
        fell = foe in dead and dead[foe] <= end
        lost = sum(cost.get(kind.get(u), 0.0) for u, *_ in us if u in dead and f0 <= dead[u] <= end)
        dealt = sum(d for u, *_ in us for f, d in hits[u] if f0 <= f <= end)
        out.append((f0, foe, kind.get(foe, "?"), len(us), loss, worth, t, fell, lost, hp, dealt))
    return out


JOIN = re.compile(r"\[ANV-JOIN\] f=(\d+) #(\d+) (\w+) t=(\S+) hp=(\d+) worth=(\d+) loss=(\d+) all=(\d+) clump=(\S*) ours=(\S*)")


def close_fights(g00, cost):
    """[(frame, foe, why, forecast secs, clump hp, dealt on it by the fight's units, by all of ours, forecast loss, lost,
    clump size, its dead by then)] of one game's joins from `[ANV-JOIN]`: the whole fight as priced, its clump and every
    unit of ours in it (closers and joined)"""
    dead, kind, hits, taken = {}, {}, [], collections.defaultdict(list)
    for ln in open(os.path.join(g00, "truth.txt"), encoding="utf-8", errors="replace"):
        p = ln.split()
        if len(p) >= 5 and p[0] == "dead":
            dead[p[3]] = int(p[1])
        if len(p) >= 5 and p[0] in ("born", "dead"):
            kind[p[3]] = p[4]
        if len(p) >= 6 and p[0] == "hit" and p[2] == "0":
            hits.append((int(p[1]), p[3], p[4], float(p[5])))
        if len(p) >= 6 and p[0] == "hit" and p[2] == "1":
            taken[p[4]].append((int(p[1]), float(p[5])))
    by_target = collections.defaultdict(list)
    for f, by, tg, d in hits:
        by_target[tg].append((f, by, d))
    # (a kind's health, as the truth shows it: the median of what its killed units took; the forecast counts one hurt
    # and alive in part, its damage over its health, so what happened is counted the same)
    took = collections.defaultdict(list)
    for u, f in dead.items():
        if taken.get(u):
            took[kind.get(u)].append(sum(d for g, d in taken[u] if g <= f))
    health = {k: sorted(v)[len(v) // 2] for k, v in took.items() if v}
    out = []
    for ln in open(os.path.join(g00, "infolog.txt"), encoding="utf-8", errors="replace"):
        m = JOIN.search(ln)
        if not m:
            continue
        f0, foe, why = int(m.group(1)), m.group(2), m.group(3)
        t = float(m.group(4)) if m.group(4).replace(".", "", 1).isdigit() else math.inf
        end = f0 + FPS * (t if math.isfinite(t) else 60)
        clump, ours = set(filter(None, m.group(9).split(","))), {x.split(":")[0] for x in m.group(10).split(",") if x}
        mine = sum(d for c in clump for f, by, d in by_target[c] if f0 <= f <= end and by in ours)
        anyo = sum(d for c in clump for f, by, d in by_target[c] if f0 <= f <= end)
        lost = sum(
            cost.get(kind.get(u), 0.0)
            * (1.0 if u in dead and f0 <= dead[u] <= end
               else min(1.0, sum(d for g, d in taken.get(u, ()) if f0 <= g <= end) / health.get(kind.get(u), math.inf)))
            for u in ours
        )
        fell = sum(1 for c in clump if c in dead and dead[c] <= end)
        out.append((f0, foe, why, t, int(m.group(5)), mine, anyo, int(m.group(7)), lost, len(clump), fell))
    return out


IDLE = re.compile(r"\[ANV-REST\] f=(\d+) #(\d+) (?:idle|its fight's order is over)")
SENT = re.compile(r"\[ANV-STEP\] f=(\d+) u=(\d+) (?:joins #(\d+)|\w+ at \(\d+,\d+\) #(\d+))")
CAUSES = ("died before its forecast shot", "died after it, unfired", "the clump dead by its shot (no fault)",
          "its order ended: idle, or the army's again", "sent at another foe", "out of reach at the end",
          "in reach at the end, no hit", "no place known at the end")


def silent(g00, reach):
    """(units forecast to fire, their forecast damage, {cause: [units, damage]}) of one game's fights: each unit that hit
    nothing from the fight's start to its priced end, once, under the first cause that holds"""
    dead, kind, hits, at = {}, {}, collections.defaultdict(list), collections.defaultdict(dict)
    for ln in open(os.path.join(g00, "truth.txt"), encoding="utf-8", errors="replace"):
        p = ln.split()
        if len(p) >= 5 and p[0] == "dead":
            dead[p[3]] = int(p[1])
        elif len(p) >= 6 and p[0] == "hit" and p[2] == "0":
            hits[p[3]].append(int(p[1]))
        elif len(p) >= 7 and p[0] == "pos":
            at[int(p[1]) // FPS][p[3]] = (float(p[5]), float(p[6]))
            kind[p[3]] = p[4]
    idle, sent, joins = collections.defaultdict(list), collections.defaultdict(list), []
    for ln in open(os.path.join(g00, "infolog.txt"), encoding="utf-8", errors="replace"):
        if m := SENT.search(ln):
            sent[m.group(2)].append((int(m.group(1)), m.group(3) or m.group(4)))
        elif m := IDLE.search(ln):
            idle[m.group(2)].append(int(m.group(1)))
        elif (m := JOIN.search(ln)) and m.group(4).replace(".", "", 1).isdigit():
            joins.append(m)
    n, dmg, why = 0, 0.0, collections.defaultdict(lambda: [0, 0.0])
    for m in joins:
        f0, foe, clump = int(m.group(1)), m.group(2), [c for c in m.group(9).split(",") if c]
        end = int(f0 + FPS * float(m.group(4)))
        for x in filter(None, m.group(10).split(",")):
            a = x.split(":")
            u, shot, said = a[0], f0 + FPS * float(a[2]), float(a[4])
            if said <= 0:
                continue
            n, dmg = n + 1, dmg + said
            if any(f0 <= h <= end for h in hits[u]):
                continue
            place = at.get(end // FPS, {})
            gone = [dead[c] for c in clump if dead.get(c, -1) >= f0]
            if u in dead and f0 <= dead[u] <= shot:
                k = 0
            elif u in dead and f0 <= dead[u] <= end:
                k = 1
            elif clump and len(gone) == len(clump) and max(gone) <= shot:
                k = 2
            elif any(f0 < f <= end for f in idle[u]):
                k = 3
            elif any(f0 < f <= end and e != foe for f, e in sent[u]):
                k = 4
            else:
                far = min((math.dist(place[u], place[c]) for c in clump if c in place), default=None) if u in place else None
                k = 7 if far is None else 5 if far > reach.get(kind.get(u), 0.0) else 6
            why[CAUSES[k]][0] += 1
            why[CAUSES[k]][1] += said
    return n, dmg, why


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return
    worst = int(args[args.index("--worst") + 1]) if "--worst" in args else 10
    runs = [a for a in args if os.path.isdir(a)]
    cost = {k: v[0] for k, v in sg.facts().items()}
    rows = []
    for r in runs:
        g00 = os.path.join(r, "g00")
        if not os.path.isfile(os.path.join(g00, "truth.txt")):
            print(f"{r}: no truth.txt (memory games only)")
            continue
        rows += [(os.path.basename(r.rstrip("/\\")), *x) for x in close(g00, cost)]
    fights = []
    for r in runs:
        g00 = os.path.join(r, "g00")
        if os.path.isfile(os.path.join(g00, "truth.txt")):
            fights += close_fights(g00, cost)
    if fights:
        said = [x for x in fights if math.isfinite(x[3])]
        hp = sum(x[4] for x in said)
        print(f"{len(fights)} fights (`[ANV-JOIN]`), {len(said)} forecast to fall: the clump's health {hp:.0f}, dealt by "
              f"the fight's units {sum(x[5] for x in said):.0f} ({sum(x[5] for x in said) / max(hp, 1):.2f}x), by all of "
              f"ours {sum(x[6] for x in said):.0f} ({sum(x[6] for x in said) / max(hp, 1):.2f}x); clumps dead whole "
              f"{sum(1 for x in said if x[10] == x[9])}, their units dead {sum(x[10] for x in said)} of "
              f"{sum(x[9] for x in said)}; loss forecast {sum(x[7] for x in fights):.0f}, lost "
              f"{sum(x[8] for x in fights):.0f} ({sum(x[8] for x in fights) / max(sum(x[7] for x in fights), 1):.2f}x)")
    db = sqlite3.connect(f"file:{sg.DEEP}?mode=ro", uri=True)
    reach = dict(db.execute("select name, range from unitdefs"))
    n, dmg, why = 0, 0.0, collections.defaultdict(lambda: [0, 0.0])
    for r in runs:
        g00 = os.path.join(r, "g00")
        if os.path.isfile(os.path.join(g00, "truth.txt")):
            a, b, w = silent(g00, reach)
            n, dmg = n + a, dmg + b
            for k, (i, d) in w.items():
                why[k][0] += i
                why[k][1] += d
    if n:
        print(f"units forecast to fire {n} for {dmg:.0f} damage; never hit {sum(v[0] for v in why.values())}, "
              f"{sum(v[1] for v in why.values()) / max(dmg, 1):.1%} of it:")
        for k, (i, d) in sorted(why.items(), key=lambda x: -x[1][1]):
            print(f"  {d / max(dmg, 1):6.1%} {i:5d} units  {k}")
    if not rows:
        print("no joins")
        return
    said = [x for x in rows if math.isfinite(x[7])]
    fc, lost = sum(x[5] for x in rows), sum(x[9] for x in rows)
    near = sum(1 for x in rows if x[9] <= max(2 * x[5], 1) and x[9] >= x[5] / 2)
    print(f"{len(rows)} joins: forecast to fall {len(said)}, fell {sum(1 for x in said if x[8])}; "
          f"forecast loss {fc:.0f}, lost {lost:.0f} ({lost / max(fc, 1):.2f}x); within half..twice {near} "
          f"({near / len(rows):.0%})")
    hp, dealt = sum(x[10] for x in said), sum(x[11] for x in said)
    print(f"of those forecast to fall: the clump's health {hp:.0f}, dealt {dealt:.0f} ({dealt / max(hp, 1):.2f}x); "
          f"dealt its health {sum(1 for x in said if x[11] >= x[10])}")
    print("worst (lost over forecast): game frame foe kind units forecast-loss worth t fell lost")
    for x in sorted(rows, key=lambda x: x[9] - x[5], reverse=True)[:worst]:
        print(f"  {x[0]} f={x[1]} #{x[2]} {x[3]} n={x[4]} loss={x[5]} worth={x[6]} t={x[7]:.0f} fell={x[8]} lost={x[9]:.0f}")


if __name__ == "__main__":
    main()
