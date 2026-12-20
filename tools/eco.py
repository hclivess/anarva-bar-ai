"""Economy faults of one recorded game: ours beside the player's we met, minute by minute, from the deep capture.

Owner, 2026-12-20: "you should have a specialized tool for analyzing micro failures (and eco failures too)" / "eco and
micro are two completely different concepts". How the units fought is `micro.py`'s; this is what each side earned, how
it spent it and what it built to earn more. Both sides of one game are in its deep capture (`runs/replays_deep.db`:
`d_res` the stores each second, `d_teamstats` the engine's counters every 15 s, `d_unit` births and deaths), so every
column is the same for both and nothing is modelled.

Per minute and side:
- metal and energy in (the engine's income, averaged over the minute's samples);
- metal used and wasted (`metalUsed`, `metalExcess`: the counters' growth over the minute);
- metal held (the store's mean: metal earned and not yet turned into anything);
- seconds stalled on metal (store empty and more pulled than came in) and on energy (store under a fiftieth);
- extractors, builders (mobile, with their build power), labs, standing at the minute's end.
Then the first minute our metal income fell a fifth or more under theirs.

    python -I tools/eco.py <replay id | run> [--us TEAM] [--to m:ss]

<replay id>: a capture's id (`liduric1`, the human games of 2026-12-19 in runs/humans) or a run of ours (`v1a76`, read as
`ours-v1a76`). `--us` is our team (default: Anarva's from the run's script, else 1: the human games put the human on 0).
On those four human losses (Comet) our extractors stood behind at 5:00 in every one (10/18, 9/10, 3/10, 6/11) while our
metal stood empty 30-50 s of every minute and theirs banked.
"""
import bisect
import collections
import json
import os
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def arg(k, d):
    a = sys.argv
    return a[a.index(k) + 1] if k in a and a.index(k) + 1 < len(a) else d


def main():
    if len(sys.argv) < 2 or sys.argv[1] in ("-h", "--help"):
        sys.exit(__doc__)
    rid = sys.argv[1]
    db = sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    us = arg("--us", None)
    if not db.execute("select 1 from d_unit where replay_id=? limit 1", (rid,)).fetchone():
        g00 = os.path.join(ROOT, "runs", rid, "g00")
        rid = f"ours-{rid}"
        if us is None:
            from stop_gates import our_teams
            t = our_teams(g00)
            us = t[0] if t else None
    if not db.execute("select 1 from d_unit where replay_id=? limit 1", (rid,)).fetchone():
        sys.exit(f"{sys.argv[1]}: no deep capture (game_view.py capture / replay_view)")
    us = int(us) if us is not None else 1
    end = db.execute("select max(f) from d_res where replay_id=?", (rid,)).fetchone()[0] or 0
    to = arg("--to", None)
    if to:
        m, s = to.split(":")
        end = min(end, (int(m) * 60 + int(s)) * 30)
    D = {n: (st, b, fa, bp or 0) for n, st, b, fa, bp in db.execute("select name,static,builder,factory,buildpower from unitdefs")}
    unit = {u: (d, t, bf or 0, df) for u, d, t, bf, df in
            db.execute("select u,def,team,born_f,died_f from d_unit where replay_id=?", (rid,))}
    teams = sorted({v[1] for v in unit.values() if v[1] is not None and v[1] >= 0})
    them = [t for t in teams if t != us]
    res = collections.defaultdict(list)
    for f, t, mc, mp, mi, ec, es, ep, ei in db.execute(
            "select f,team,m_cur,m_pull,m_inc,e_cur,e_sto,e_pull,e_inc from d_res where replay_id=? and f<=?", (rid, end)):
        res[(t, f // 1800)].append((mc, mp, mi, ec, es, ep, ei))
    ts = collections.defaultdict(dict)
    for t, f, kv in db.execute("select team,frame,kv from d_teamstats where replay_id=? and frame<=?", (rid, end)):
        ts[t][f] = json.loads(kv)

    def grew(t, k, m):
        fs = sorted(ts[t])
        at = lambda f: ts[t][fs[max(0, bisect.bisect_right(fs, f) - 1)]].get(k, 0) if fs else 0
        return at((m + 1) * 1800) - at(m * 1800)

    alive = lambda t, f, pick: [d for d, tt, bf, df in unit.values() if tt == t and bf <= f and (df is None or df > f) and pick(d)]
    mex = lambda d: "mex" in d or "moho" in d
    bld = lambda d: d in D and D[d][1] and not D[d][0]
    lab = lambda d: d in D and D[d][2]
    print(f"{sys.argv[1]} ({rid}), us team {us}, them {them}")
    print("min | metal in, energy in, metal used, wasted, held, stalled s metal/energy, extractors, builders (bp), labs"
          "\n      us | them")
    gap = None
    for m in range(0, -(-end // 1800)):
        cells, ours = [], None
        for t in [us] + them:
            r = res.get((t, m), [])
            if not r:
                cells.append(" " * 58)
                continue
            mi = sum(x[2] for x in r) / len(r)
            f = min(end, (m + 1) * 1800)
            b = alive(t, f, bld)
            cells.append(f"{mi:5.1f} {sum(x[6] for x in r) / len(r):6.0f} {grew(t, 'metalUsed', m) / 60:5.1f}/s"
                         f" {grew(t, 'metalExcess', m):5.0f} {sum(x[0] for x in r) / len(r):5.0f}"
                         f" {sum(1 for x in r if x[0] < 1 and x[1] > x[2]):2d}/{sum(1 for x in r if x[3] < max(1, x[4] / 50) and x[5] > x[6]):<2d}"
                         f" {len(alive(t, f, mex)):3d} {len(b):3d}({sum(D[d][3] for d in b):4.0f}) {len(alive(t, f, lab)):2d}")
            if t == us:
                ours = mi
            elif gap is None and ours is not None and ours < 0.8 * mi:
                gap = m
        print(f"  {m + 1:2d}  " + " | ".join(cells))
    if gap is not None:
        print(f"\nour metal income first fell a fifth or more under theirs in minute {gap + 1}")


if __name__ == "__main__":
    main()
