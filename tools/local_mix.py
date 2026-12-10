#!/usr/bin/env python3
"""Army composition in its local context, from the deep capture (runs/replays_deep.db `d_pos`, `d_unit`): which kinds
stood together, which kinds of theirs they met there, and who lost what (owner, 2026-12-10: "do you have a way to
analyze unit grouping?" / "i mean army composition but in local context").

Every 10 s each side's armed units (fighters, armed buildings, the commander) are linked into groups when they stand
within the longer of their two weapon ranges (unit facts). A group of ours and a group of theirs *meet* when any unit of
one is within its range of a unit of the other. Each meeting is one row: where, each side's kinds by count and metal,
its reach (the longest and the metal-weighted mean range), and the metal each side lost there in the 10 s that follow
(each death counted once, at the meeting its unit stood in). Then the sums by pairing: our leading kind against their
leading kind, by the metal we lost.

    python -I tools/local_mix.py ours-v1a48 [--team 0] [--from 0] [--until 40] [--rows 40]
    python -I tools/local_mix.py <replay id> --team <winner's team>      (a same-map winner, read the same way)

A tool setting, not a decision: the 10 s step and the link rule only describe what the capture shows.
"""
import argparse, math, os, sqlite3, sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import replaylib as rl  # noqa: E402

STEP = 300


def link(pts, rng):
    n = len(pts)
    parent = list(range(n))

    def find(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i
    for i in range(n):
        for j in range(i + 1, n):
            if math.hypot(pts[i][0] - pts[j][0], pts[i][1] - pts[j][1]) <= max(rng[i], rng[j]):
                parent[find(i)] = find(j)
    out = defaultdict(list)
    for i in range(n):
        out[find(i)].append(i)
    return list(out.values())


def mmss(f):
    s = f // rl.FPS
    return f"{s // 60}:{s % 60:02d}"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("rid")
    ap.add_argument("--team", type=int, default=0)
    ap.add_argument("--from", dest="lo", type=int, default=0, help="minutes")
    ap.add_argument("--until", type=int, default=60, help="minutes")
    ap.add_argument("--rows", type=int, default=40)
    a = ap.parse_args()
    r = rl.Replay(a.rid)
    db = sqlite3.connect(rl.DEEP)
    rng_of = defaultdict(float)
    for unit, x in db.execute("SELECT unit, MAX(range) FROM weapondefs GROUP BY unit"):
        rng_of[unit] = x or 0.0
    ally = lambda t: r.teams.get(t, {}).get("ally", t)
    mine = ally(a.team)
    armed = {u for u, d in r.units.items() if r.kind(u) in ("army", "commander", "static")
             and rng_of[d["def"]] > 0 and (r.defs.get(d["def"]) or {}).get("armed")}
    cost = lambda u: (r.defs.get(r.units[u]["def"]) or {}).get("cost_m") or 0.0
    by_f = defaultdict(list)
    for f, u, x, z in db.execute("SELECT f, u, x, z FROM d_pos WHERE replay_id=? AND f % ? = 0 AND f >= ? AND f <= ? ORDER BY f",
                                 (a.rid, STEP, a.lo * 60 * rl.FPS, a.until * 60 * rl.FPS)):
        d = r.units.get(u)
        if u in armed and (d["done_f"] or 0) and d["done_f"] <= f and not (d["died_f"] and d["died_f"] <= f):
            by_f[f].append((u, x, z))

    def mix(us):
        n, m = defaultdict(int), defaultdict(float)
        for u in us:
            k = r.units[u]["def"]
            n[k] += 1
            m[k] += cost(u)
        ks = sorted(m, key=lambda k: -m[k])
        tot = sum(m.values())
        reach = max(rng_of[r.units[u]["def"]] for u in us)
        mean = sum(rng_of[r.units[u]["def"]] * cost(u) for u in us) / max(tot, 1e-9)
        return ks, " ".join(f"{k}x{n[k]}" for k in ks[:5]) + (f" +{len(ks) - 5}" if len(ks) > 5 else ""), tot, reach, mean

    rows = []
    for f, lst in sorted(by_f.items()):
        side = {True: [p for p in lst if ally(r.units[p[0]]["team"]) == mine],
                False: [p for p in lst if ally(r.units[p[0]]["team"]) != mine]}
        gs = {s: link([(x, z) for _, x, z in ps], [rng_of[r.units[u]["def"]] for u, _, _ in ps]) for s, ps in side.items()}
        for g in gs[True]:
            for h in gs[False]:
                met = any(math.hypot(side[True][i][1] - side[False][j][1], side[True][i][2] - side[False][j][2])
                          <= max(rng_of[r.units[side[True][i][0]]["def"]], rng_of[r.units[side[False][j][0]]["def"]])
                          for i in g for j in h)
                if not met:
                    continue
                ours, theirs = [side[True][i][0] for i in g], [side[False][j][0] for j in h]
                died = lambda us: sum(cost(u) for u in us if r.units[u]["died_f"] and f < r.units[u]["died_f"] <= f + STEP)
                cx = sum(side[True][i][1] for i in g) / len(g)
                cz = sum(side[True][i][2] for i in g) / len(g)
                rows.append((f, cx, cz, mix(ours), mix(theirs), died(ours), died(theirs)))
    print(f"{a.rid} team {a.team}: {len(rows)} meetings of a group of ours with a group of theirs, every {STEP // rl.FPS} s")
    print("\nthe meetings we lost the most metal in (reach: longest / metal-weighted mean range)")
    print(f"{'at':>6} {'place':>11} {'ours':<52} {'metal':>6} {'reach':>9} | {'theirs':<52} {'metal':>6} {'reach':>9} | {'we lost':>7} {'they':>6}")
    for f, cx, cz, o, t, lo, lt in sorted(rows, key=lambda x: -x[5])[:a.rows]:
        print(f"{mmss(f):>6} {cx:5.0f},{cz:5.0f} {o[1][:52]:<52} {o[2]:6.0f} {o[3]:4.0f}/{o[4]:4.0f} | {t[1][:52]:<52} {t[2]:6.0f} {t[3]:4.0f}/{t[4]:4.0f} | {lo:7.0f} {lt:6.0f}")
    pair = defaultdict(lambda: [0, 0.0, 0.0, 0.0, 0.0, 0])
    for f, cx, cz, o, t, lo, lt in rows:
        p = pair[(o[0][0], t[0][0])]
        p[0] += 1; p[1] += lo; p[2] += lt; p[3] += o[2]; p[4] += t[2]; p[5] += o[4] < t[4]
    print("\nby pairing: our group's leading kind against theirs' (by metal), ranked by the metal we lost")
    print(f"{'ours':<12} {'theirs':<12} {'meetings':>8} {'we lost':>8} {'they lost':>9} {'our metal':>9} {'theirs':>8} {'out-ranged':>10}")
    for (o, t), p in sorted(pair.items(), key=lambda kv: -kv[1][1])[:a.rows]:
        print(f"{o:<12} {t:<12} {p[0]:8d} {p[1]:8.0f} {p[2]:9.0f} {p[3] / p[0]:9.0f} {p[4] / p[0]:8.0f} {p[5] / p[0]:10.0%}")
    their = defaultdict(lambda: [0, 0.0, 0.0])
    for f, cx, cz, o, t, lo, lt in rows:
        k = " ".join(t[0][:3])
        their[k][0] += 1; their[k][1] += lo; their[k][2] += lt
    print("\ntheir groups by their three leading kinds: what a group of that make cost us, and what it lost")
    print(f"{'their group':<40} {'meetings':>8} {'we lost':>8} {'they lost':>9}")
    for k, p in sorted(their.items(), key=lambda kv: -kv[1][1])[:a.rows // 2]:
        print(f"{k:<40} {p[0]:8d} {p[1]:8.0f} {p[2]:9.0f}")


if __name__ == "__main__":
    main()
