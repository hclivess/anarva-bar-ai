"""Duels: groups of equal metal fight it out in the real engine, with no AI on either side: what a unit is worth against another, and whether a mix does better.

Owner, 2027-01-02: "yes but you still get more sheldons per one mammoth", of a price that called the two equal. What our games show of a kind is also who was
winning and who sent it where; a duel is the units alone.

    python -P -X utf8 tools/duel.py Sheldon Mammoth Sheldon+Mammoth [--metal 8800] [--rounds 4] [--out runs/duel_x]

Every army meets every other, `--rounds` times in each style, the sides changed about: "march", both walk at each other and shoot; "kite", a unit that reaches
farther and is faster than every foe left keeps its distance. An army is as many as the metal pays, a mix half the metal each. Told: the share of its metal each
has left (a hurt unit by its health), and who won how often. The first army named is the rows'.
Blind: open flat ground, all seen, no wrecks used, no repairs, no terrain; energy is free; both start together and neither side retreats."""
import argparse
import collections
import itertools
import os
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LINE = re.compile(r"\[DUEL\] id=(\d+) style=(\w+) secs=(\d+) over=(\d) a=([\d.]+) b=([\d.]+)")


def army(kinds, metal, cost):
    """{kind: how many} the metal pays, each kind of a mix the same part of it, at least one of each"""
    return {k: max(1, round(metal / len(kinds) / cost[k])) for k in kinds}


def plan(armies, rounds):
    """[(pair of armies, style, whether the sides are changed about)], numbered by their place"""
    return [(p, s, r % 2 == 1) for p in itertools.combinations(armies, 2) for s in ("march", "kite") for r in range(rounds)]


def results(lines, duels):
    """{(pair, style): [(left of the pair's first, left of its second, won or only timed out)]}"""
    out = collections.defaultdict(list)
    for m in map(LINE.search, lines):
        if m:
            pair, style, turned = duels[int(m[1])]
            a, b = float(m[5]), float(m[6])
            out[pair, style].append((b, a, m[4] == "1") if turned else (a, b, m[4] == "1"))
    return out


def main(argv):
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import academy
    import firing_range
    import live
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("armies", nargs="+")
    ap.add_argument("--metal", type=float, default=8800)
    ap.add_argument("--rounds", type=int, default=4)
    ap.add_argument("--out", default=os.path.join("runs", "duel"))
    ap.add_argument("--map", default="Full Metal Plate 1.7")
    a = ap.parse_args(argv)
    db = sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    cost = dict(db.execute("SELECT name, cost_m FROM unitdefs WHERE armed = 1 AND speed > 0"))
    sides = {w: army([academy.find(k, cost, live.hum)[0] for k in w.split("+")], a.metal, cost) for w in a.armies}
    for w, s in sides.items():
        print(f"{w}: " + " and ".join(f"{n} {live.hum(k)}" for k, n in s.items()) + f", {sum(cost[k] * n for k, n in s.items()):,.0f} metal")
    duels = plan(list(sides), a.rounds)
    tell = lambda w: ",".join(f"{k}:{n}" for k, n in sides[w].items())  # noqa: E731
    jobs = [f"{i};{s};{tell(p[turned])};{tell(p[not turned])}" for i, (p, s, turned) in enumerate(duels)]
    out = os.path.join(ROOT, a.out) if not os.path.isabs(a.out) else a.out
    if os.path.exists(os.path.join(out, "infolog.txt")):
        raise SystemExit(f"{out} holds a duel already: give another --out")
    os.makedirs(out, exist_ok=True)
    shutil.copytree(os.path.join(ROOT, "tools", "duel"), out, dirs_exist_ok=True)
    with open(os.path.join(out, "springsettings.cfg"), "a") as f:
        f.writelines(f"Duel{i} = {j}\n" for i, j in enumerate(jobs))
    path = os.path.join(out, "script.txt")
    with open(path, "w") as f:
        f.write(firing_range.script(a.map))
    with open(os.path.join(out, "stdout.txt"), "w") as log:
        p = subprocess.Popen([firing_range.ENGINE, "--write-dir", out, path], env=dict(os.environ, SPRING_DATADIR=firing_range.BAR_DATA), stdout=log,
                             stderr=subprocess.STDOUT, cwd=out)
        try:
            p.wait(timeout=1800)
        except subprocess.TimeoutExpired:
            open(os.path.join(out, "LuaUI", "STOP"), "w").close()
            p.wait()
    lines = open(os.path.join(out, "infolog.txt"), encoding="utf-8", errors="replace").read().splitlines()
    got = results(lines, duels)
    fought = sum(map(len, got.values()))
    print(f"{fought} of {len(duels)} duels fought" + ("" if fought == len(duels) else ": NOT WHOLE, don't judge by it"))
    for ln in lines:
        if "[DUEL] short" in ln:
            print("  " + ln[ln.index("[DUEL]"):])
    for (pair, style), r in got.items():
        x, y = (statistics.mean(q[i] for q in r) for i in (0, 1))
        won = sum(q[0] > q[1] for q in r)
        print(f"{style:5} {pair[0]} against {pair[1]}: {x:.0%} left against {y:.0%}; ahead {won} of {len(r)}" + (f", {sum(not q[2] for q in r)} not fought out" if not all(q[2] for q in r) else ""))


if __name__ == "__main__":
    main(sys.argv[1:])
