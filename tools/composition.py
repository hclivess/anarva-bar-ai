"""Unit composition: ours against the players who won 1v1 on the same map (runs/replays.db), window by window.

What each side put its metal into: army by tier (mobile armed units), constructors, defences (static armed), economy
and labs, and the army's leading units. The winners' line is their median per window; past a winner's last minute it
is left out (n= says how many winners the window holds). Never against BARb: it is the opponent, not the measure.

    python -I tools/composition.py runs/v1a23 [--map "Comet Catcher Remake 1.8"]

Our side is read from the live page's `built` view (the same data the page draws), the unit facts (metal, tier, armed,
builder, static) from the winners' own `built` rows in runs/replays.db.
"""
import argparse
import json
import re
import sqlite3
import statistics
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DB = ROOT / "runs" / "replays.db"
WINDOWS = [(0, 3), (3, 6), (6, 10), (10, 14), (14, 18), (18, 24), (24, 30), (30, 40), (40, 60)]


def facts(c):
    f = {}
    for u, m, tl, air, st, b, a, fac in c.execute(
        "select unit, max(metal), max(tl), max(air), max(static), max(builder), max(armed), max(fac) from built group by unit"
    ):
        f[u] = dict(metal=m or 0, tl=tl or 1, air=air, static=st, builder=b, armed=a, fac=fac)
    return f


def kind(u, f):
    d = f.get(u)
    if d is None:
        return "unknown"
    if d["builder"] and not d["static"]:
        return "constructors"
    if d["static"] and d["armed"]:
        return "defences"
    if d["static"]:
        return "economy+labs"
    if d["armed"]:
        return "army T%d%s" % (d["tl"], " air" if d["air"] else "")
    return "other"


def tally(rows, f, a, b):
    """rows: (seconds, unit). Metal by kind and the army's units, built in [a, b) minutes."""
    by, units = {}, {}
    for s, u in rows:
        if not (a * 60 <= s < b * 60) or u.endswith("com"):
            continue
        k = kind(u, f)
        m = f.get(u, {}).get("metal", 0)
        by[k] = by.get(k, 0) + m
        if k.startswith("army"):
            units[u] = units.get(u, 0) + 1
    return by, units


def ours(run):
    name = Path(run).name
    try:
        with urllib.request.urlopen(f"http://localhost:8790/api/view/built?run={name}", timeout=60) as r:
            return [(int(s), u) for s, u in json.load(r)["value"]]
    except (OSError, KeyError, ValueError, TypeError):
        # an in-memory game (runs/sim/<name>): the world's `done` lines, team 0 (ours)
        truth = Path(run) / "g00" / "truth.txt"
        if truth.exists():
            rows = []
            for line in open(truth, encoding="utf-8", errors="replace"):
                p = line.split()
                if len(p) >= 5 and p[0] == "done" and p[2] == "0":
                    rows.append((int(p[1]) // 30, p[4]))
            return rows
        # without the server: the harness's built lines in the infolog
        rows = []
        for line in open(Path(run) / "g00" / "infolog.txt", encoding="utf-8", errors="replace"):
            m = re.search(r"\[ANV-BUILT\] f=(\d+) .*?def=(\w+)", line)
            if m:
                rows.append((int(m.group(1)) // 30, m.group(2)))
        return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--map", default="Comet Catcher Remake 1.8")
    o = ap.parse_args()
    c = sqlite3.connect(DB)
    f = facts(c)
    games = list(
        c.execute(
            "select r.id, t.team, t.name, r.minutes from replays r join teams t on t.replay_id=r.id "
            "where r.map=? and r.format='1v1' and t.won=1 and r.status='done'",
            (o.map,),
        )
    )
    if not games:
        games = list(
            c.execute(
                "select r.id, t.team, t.name, r.minutes from replays r join teams t on t.replay_id=r.id "
                "where r.format='1v1' and t.won=1 and r.status='done'"
            )
        )
        print(f"(no 1v1 winners on {o.map}: all {len(games)} 1v1 winners)")
    win = []
    for rid, team, name, mins in games:
        rows = [(fr // 30, u) for fr, u in c.execute("select frame, unit from built where replay_id=? and team=?", (rid, team))]
        win.append((name, mins, rows))
    us = ours(o.run)
    last = max((s for s, _ in us), default=0) / 60
    print(f"Unit composition, {Path(o.run).name} against the {len(win)} 1v1 winners on {o.map} (metal built per window)")
    print(f"winners: " + ", ".join(f"{n} {m:.0f} min" for n, m, _ in win))
    kinds = ["army T1", "army T2", "army T3", "army T1 air", "army T2 air", "defences", "constructors", "economy+labs"]
    for a, b in WINDOWS:
        if a >= last:
            break
        held = [w for w in win if w[1] >= b]
        mine, mu = tally(us, f, a, b)
        print(f"\n{a}:00-{b}:00  (winners n={len(held)})")
        for k in kinds + sorted(set(mine) - set(kinds)):
            theirs = [tally(w[2], f, a, b)[0].get(k, 0) for w in held]
            med = f"{statistics.median(theirs):7.0f}" if theirs else "      -"
            if mine.get(k, 0) or any(theirs):
                print(f"  {k:14s} ours {mine.get(k, 0):7.0f}   winners {med}" + (f"  ({'/'.join(f'{t:.0f}' for t in theirs)})" if theirs else ""))
        top = sorted(mu.items(), key=lambda x: -x[1] * f.get(x[0], {}).get("metal", 0))[:6]
        print("  our army:      " + ", ".join(f"{u} x{n}" for u, n in top))
        for name, _, rows in held:
            wu = tally(rows, f, a, b)[1]
            top = sorted(wu.items(), key=lambda x: -x[1] * f.get(x[0], {}).get("metal", 0))[:6]
            print(f"  {name[:14]:14s} " + ", ".join(f"{u} x{n}" for u, n in top))
    return 0


if __name__ == "__main__":
    sys.exit(main())
