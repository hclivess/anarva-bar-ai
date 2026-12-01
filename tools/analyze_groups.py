#!/usr/bin/env python3
"""
How fighters move together, from the deep capture (runs/replays_deep.db): every 10 s, each team's armed mobile units
(commanders apart) are linked when they stand within the longer of their two weapon ranges of each other (unit facts);
a group is a connected set. For each group: its size, its metal, and whether it stands on the enemy's half (nearer the
enemy start than ours). Prints per minute the share of fighter metal by group size, home and away, for winners and losers.

  python tools/analyze_groups.py [--format 1v1] [--until 10] [--ids <id> ...]
"""
import argparse
import math
import os
import sqlite3
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import replaylib as rl  # noqa: E402


def groups(pts, rng):
    """Connected sets: i and j linked when apart by no more than the longer of their ranges."""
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


def bucket(n):
    return "1" if n == 1 else "2-3" if n <= 3 else "4-7" if n <= 7 else "8+"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--format", default="1v1")
    ap.add_argument("--until", type=int, default=10, help="minutes")
    ap.add_argument("--ids", nargs="*")
    a = ap.parse_args()
    ids = a.ids or rl.find(format=a.format)
    db = sqlite3.connect(rl.DEEP)
    rng_of = defaultdict(float)
    for unit, r in db.execute("SELECT unit, MAX(range) FROM weapondefs GROUP BY unit"):
        rng_of[unit] = r or 0.0
    # share[(won, minute, away)][bucket] = metal
    share = defaultdict(lambda: defaultdict(float))
    used = 0
    for rid in ids:
        r = rl.Replay(rid)
        if len(r.start) < 2 or not r.teams:
            continue
        used += 1
        enemy_start = {}
        for t in r.start:
            others = [s for u, s in r.start.items() if u != t and r.teams.get(u, {}).get("ally") != r.teams.get(t, {}).get("ally")]
            if others:
                enemy_start[t] = others[0]
        fighters = {u for u, d in r.units.items() if r.kind(u) == "army"}
        rows = db.execute("SELECT f, u, x, z FROM d_pos WHERE replay_id=? AND f % 300 = 0 AND f <= ? ORDER BY f",
                          (rid, a.until * 60 * rl.FPS)).fetchall()
        by_f = defaultdict(list)
        for f, u, x, z in rows:
            if u in fighters:
                by_f[f].append((u, x, z))
        for f, lst in by_f.items():
            per_team = defaultdict(list)
            for u, x, z in lst:
                per_team[r.units[u]["team"]].append((u, x, z))
            for t, pts in per_team.items():
                if t not in enemy_start or t not in r.teams:
                    continue
                own, en = r.start[t], enemy_start[t]
                rng = [rng_of[r.units[u]["def"]] for u, _, _ in pts]
                for g in groups([(x, z) for _, x, z in pts], rng):
                    cx = sum(pts[i][1] for i in g) / len(g)
                    cz = sum(pts[i][2] for i in g) / len(g)
                    away = math.hypot(cx - en[0], cz - en[1]) < math.hypot(cx - own[0], cz - own[1])
                    m = sum(r.defs.get(r.units[pts[i][0]]["def"], {}).get("cost_m") or 0 for i in g)
                    share[(bool(r.teams[t]["won"]), f // (60 * rl.FPS), away)][bucket(len(g))] += m
    print(f"{used} replays ({a.format}); share of fighter metal by group size (linked within weapon range)")
    for won in (True, False):
        for away in (False, True):
            print(f"\n{'winners' if won else 'losers'} {'away (enemy half)' if away else 'home half'}")
            print(f"{'min':>4} {'1':>6} {'2-3':>6} {'4-7':>6} {'8+':>6} {'metal':>8}")
            for m in range(a.until + 1):
                d = share.get((won, m, away))
                if not d:
                    continue
                tot = sum(d.values())
                print(f"{m:4d} " + " ".join(f"{d.get(b, 0) / tot:6.0%}" for b in ("1", "2-3", "4-7", "8+")) + f" {tot:8.0f}")


if __name__ == "__main__":
    main()
