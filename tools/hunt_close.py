"""Each hunt sent, closed: the foes it was told of beside those that really stood at its raider when it was sent and as it got there,
the hunters' own metal, and what both lost in the minute after. python -P -X utf8 tools/hunt_close.py <run> [from s] [to s]"""
import bisect
import collections
import math
import os
import re
import sqlite3
import statistics as S
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
SENT = re.compile(r"\[ANV-HUNT\] f=(\d+) \w+ #(\d+) at \((-?\d+),(-?\d+)\) n=(\d+) saved=\S+ loss=\S+ t=([\d.]+) us=([\d.]+) them=([\d.]+)")
SPLASH = 100  # a gun reaches this much past its range by a target's own size and the shot's splash


def place(track, f):
    """A unit's (x, z, metal share) at a frame, none when it wasn't seen within 5 s."""
    i = bisect.bisect(track, (f + 1,)) - 1
    return (track[i][1], track[i][2], track[i][3] / 100) if i >= 0 and f - track[i][0] < 150 else None


def standing(units, ours, x, z, f, cost, reach):
    """The metal of one side's fighters whose guns reach a place at a frame: what the hunt's own count of its foes is. Everyone
    within 900 counted, the hunts of v1a260 read as told 1.3 times and truly 0.4; like for like they know the foes, and some more."""
    t = 0
    for v in units:
        if bool(v[0]) == ours:
            p = place(v[3], f)
            if p and math.hypot(p[0] - x, p[1] - z) <= reach[v[2]] + SPLASH:
                t += cost[v[2]] * p[2]
    return t


def main():
    import watch
    run, lo, hi = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 540, int(sys.argv[3]) if len(sys.argv) > 3 else 900
    c = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    cost = {n: m for n, m, s, b, a in c.execute("select name,cost_m,speed,builder,armed from unitdefs") if s and a and not b}
    reach = dict(c.execute("select name,range from unitdefs"))
    X, D, _, _ = watch.track(os.path.basename(run.rstrip("/")) if run.startswith("runs") and "sim" not in run else run.replace("runs/", ""))
    F = [v for v in X.values() if v[2] in cost]
    dead = [(f, i, o, x, z, cost[k]) for f, i, o, t, k, x, z, *_ in D if k in cost]
    R, sent, ends = [], [], collections.defaultdict(list)
    for l in open(f"runs/{run}/g00/infolog.txt", encoding="utf8", errors="replace"):
        who = re.search(r"@t(\d)", l[-12:])
        who = who[1] if who else "0"
        m = SENT.search(l)
        if m and lo * 30 <= int(m[1]) < hi * 30:
            sent.append((who, *[float(m[i]) for i in range(1, 9)]))
        m = re.search(r"\[ANV-HUNT\] f=(\d+) end #(\d+) on #(\d+)", l)
        if m:
            ends[who, int(m[3])].append((int(m[1]), int(m[2])))
    for i, (who, f, e, x, z, n, t, us, them) in enumerate(sent):
        nxt = min((s[1] for s in sent[i + 1:] if s[0] == who and s[2] == e), default=9e9)
        ids = {u for g, u in ends[who, int(e)] if f <= g < nxt}  # who was let go of this raider before it was hunted anew
        if not ids:
            continue
        f, end = int(f), int(f + t * 30)
        own = sum(cost.get(X[i][2], 0) for i in ids if i in X)
        r = place(X[int(e)][3], end) if int(e) in X else None
        ax, az = (r[0], r[1]) if r else (x, z)
        lost = sum(d[5] for d in dead if d[2] and f <= d[0] < end + 1800 and d[1] in ids)
        R.append((own, standing(F, False, x, z, f, cost, reach), standing(F, False, ax, az, end, cost, reach), lost, us, them, len(ids), t, any(d[1] == e and f <= d[0] < end + 1800 for d in dead)))
    print(len(sent), "hunts sent;", len(R), "whose hunters the log names as they end")
    if not R:
        return print("no hunts sent in that time")
    print(f"{run} {lo}-{hi} s: {len(R)} hunts sent, {S.mean(r[6] for r in R):.1f} hunters, {S.median(r[7] for r in R):.0f} s away (median); hunters' metal {sum(r[0] for r in R):.0f}, lost {sum(r[3] for r in R):.0f}")
    for name, i in (("when sent", 1), ("as they got there", 2)):
        b = collections.defaultdict(lambda: [0, 0, 0])
        for r in R:
            q = r[i] / max(r[0], 1)
            k = "foes < half ours" if q < .5 else "foes half to even" if q < 1 else "foes 1-2x ours" if q < 2 else "foes > 2x ours"
            b[k][0] += 1
            b[k][1] += r[0]
            b[k][2] += r[3]
        print(f"  {name}: true foes {sum(r[i] for r in R):.0f} | " + "; ".join(f"{k}: {v[0]} hunts, lost {v[2]:.0f} of {v[1]:.0f}" for k, v in sorted(b.items())))
    for lo_t, hi_t in ((0, 20), (20, 45), (45, 90), (90, 9e9)):
        q = [r for r in R if lo_t <= r[7] < hi_t]
        if q:
            print(f"  {lo_t:3.0f}+ s away: {len(q):3} hunts, told {S.median(r[4] / max(r[5], 1) for r in q):.1f}, true {S.median(r[0] / max(r[1], 1) for r in q):.1f} when sent, {S.median(r[0] / max(r[2], 1) for r in q):.1f} on arrival; lost {sum(r[3] for r in q) / max(sum(r[0] for r in q), 1):.0%} of the hunters' metal, {sum(r[8] for r in q)} raiders dead")
    print(f"  told strength ours/theirs, median {S.median(r[4] / max(r[5], 1) for r in R):.1f}; true metal ours/theirs {S.median(r[0] / max(r[1], 1) for r in R):.1f} when sent, {S.median(r[0] / max(r[2], 1) for r in R):.1f} on arrival")


if __name__ == "__main__":
    main()
