"""Does the labs' price of a fighter come true? What the labs were told each kind is worth in a fight for its cost, against what the kind really did.

Owner, CLAUDE.md: "every forecast is validated or invalidated"; 2027-01-02: "note it down everywhere and turn it into a tool". First read that day: the told
fight ranked our units no better than chance, rather backwards (-0.40).

    python -P -X utf8 tools/price_close.py v1a272 [v1a273 ...]      real games, or the logs of a replay (`decide ... --grep "[ANV-FAC]"`)

Told: `[ANV-FAC]`, each pick's `fight=` over the batch's cost, the median over the picks. True: ground fighters killed for each metal lost over all the real games
the Academy has read (runs/academy_duels.json), the geometric mean of the kind in our hands and in BARb's, so that who was winning cancels; 8 units lost or
killed in each hand at least. Kinds that hardly hurt ground fighters (under 0.1: anti-air) are left out of the ranking.
Agreement: Spearman's rank correlation, 1 the same order, 0 none, -1 backwards; what chance reaches stands beside it.
Blind: a kill goes to the last shot; a fast kind is sent raiding and a dear one comes late, so the truth is of the kind as it is used."""
import collections
import json
import math
import os
import re
import sqlite3
import statistics
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOLD = re.compile(r"(\w+)=(-?[\d.]+)\(n=(\d+) r=[\d.]+ did=([\d.]+).*?\] dps=\d+ hp=\d+ c=(\d+) cost=\d+ fight=(-?\d+)")


def told(lines):
    """{kind: [(fight for its cost, its record of the game, the whole value)]} of the lab picks in a log"""
    out = collections.defaultdict(list)
    for ln in lines:
        if "[ANV-FAC]" in ln:
            for k, v, n, did, c, fight in TOLD.findall(ln):
                out[k].append((float(fight) / max(float(c) * max(float(n), 1), 1), float(did), float(v)))
    return out


def true(games, cost):
    """{kind: killed for each metal lost, the geometric mean of both hands}. `cost`: {ground fighter: metal}"""
    t = collections.defaultdict(lambda: [0.0, 0.0, 0.0, 0.0])
    for g in games.values():
        for i, (mine, other) in enumerate((("ours", "theirs"), ("theirs", "ours"))):
            for k, v in g[mine].items():
                t[k][2 * i] += sum(cost[x] * n for x, n in v.items() if x in cost)
            for v in g[other].values():
                for x, n in v.items():
                    t[x][2 * i + 1] += cost.get(x, 0) * n
    out = {}
    for k, (a, b, c, d) in t.items():
        m = cost.get(k)
        if m and all(max(x, y) >= 8 * m for x, y in ((a, b), (c, d))):
            out[k] = math.sqrt((a + m) / (b + m) * (c + m) / (d + m))
    return out


def agree(a, b):
    """Spearman's rank correlation; equals share their place"""
    def places(x):
        s = sorted(x)
        return [s.index(q) + (s.count(q) - 1) / 2 for q in x]
    a, b = places(a), places(b)
    ma, mb = statistics.mean(a), statistics.mean(b)
    over = math.sqrt(sum((x - ma) ** 2 for x in a) * sum((y - mb) ** 2 for y in b))
    return sum((x - ma) * (y - mb) for x, y in zip(a, b)) / over if over else 0.0


def main(argv):
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import live
    if not argv:
        raise SystemExit(__doc__)
    db = sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    cost = {n: m for n, m in db.execute("SELECT name, cost_m FROM unitdefs WHERE armed = 1 AND speed > 0 AND air = 0") if "com" not in n[3:6]}
    T = true(json.load(open(os.path.join(ROOT, "runs", "academy_duels.json"), encoding="utf-8")), cost)
    S = collections.defaultdict(list)
    for a in argv:
        logs = [a] if os.path.isfile(a) else [p for f in ("infolog_all.txt", "infolog.txt") if os.path.exists(p := os.path.join(ROOT, "runs", a, "g00", f))][:1]
        for p in logs:
            with open(p, encoding="utf-8", errors="replace") as fh:
                for k, v in told(fh).items():
                    S[k] += v
    R = sorted((cost[k], k, *(statistics.median(q[i] for q in v) for i in range(3)), T[k]) for k, v in S.items() if len(v) >= 8 and k in T and T[k] > 0.1)
    if len(R) < 5:
        raise SystemExit("too few kinds priced in these logs to rank")
    print("metal  unit           told fight  record  value | true")
    for m, k, fight, did, v, t in R:
        print(f"{m:5.0f}  {live.hum(k):14} {fight:9.2f} {did:7.2f} {v:6.2f} | {t:.2f}" + ("   overrated" if fight > 2 * t else "   underrated" if fight < t / 2 else ""))
    t = [r[5] for r in R]
    print(f"{len(R)} kinds, agreement with the truth: told fight {agree([r[2] for r in R], t):+.2f}, with its record {agree([r[2] * r[3] for r in R], t):+.2f}, "
          f"the value picked by {agree([r[4] for r in R], t):+.2f}, metal cost alone {agree([r[0] for r in R], t):+.2f} (chance: within {1.96 / math.sqrt(len(R) - 1):.2f})")


if __name__ == "__main__":
    main(sys.argv[1:])
