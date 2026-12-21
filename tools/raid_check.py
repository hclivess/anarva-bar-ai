"""The raid forecast against the truth: what Anarva expected could stand on our half, and what did.

Every 30 game seconds the AI logs `[ANV-RAID] f=.. ready=.. mid=x,z their_home=x,z n/metal +0:n/m +30:n/m +60:n/m +120:n/m`: the enemy
ground fighters (count and metal) it expects can be at the middle of the map (the edge of our half) now and 30, 60 and
120 s later (econ.rs `raid_by`). This sets each forecast against the deep capture of the same game (`game_view.py
capture <run>` first): the enemy's armed ground units that stood on our half (nearer our start than theirs) at that time,
and those that stood anywhere (what they had). The commander is shown apart: it is in the forecast only when seen.

    python -I tools/raid_check.py rs167 [--team 0] [--log file]

`--log` reads the forecast from another log, e.g. the decision replay of an older game with today's code:
    (cd core-rs && cargo run --release --example decide -- ../runs/rs167/g00 --grep ANV-RAID) > raid.txt

Owner, 2026-12-01: "nothing is to be left unmodelled, always have feedback".
"""
import argparse
import os
import re
import sqlite3
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
FPS = 30  # engine fact
sys.path.insert(0, HERE)
import replaylib as rl  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--team", type=int, default=0)
    ap.add_argument("--log")
    a = ap.parse_args()
    # the run's name under runs/, a memory game's `sim/<name>` included (taking the last part alone read runs/ha_0 for
    # sim/ha_0, 2026-12-21)
    run = a.run.replace("\\", "/").rstrip("/")
    run = run[len("runs/"):] if run.startswith("runs/") else run
    log = a.log or os.path.join(ROOT, "runs", run, "g00", "infolog.txt")
    fc = []
    for line in open(log, encoding="utf-8", errors="replace"):
        m = re.search(r"\[ANV-RAID\] f=(\d+) ready=(\S+) mid=\S+(?: their_home=\S+)? n/metal (.*)$", line)
        if m:
            parts = dict((int(k), (float(n), float(mt))) for k, n, mt in re.findall(r"\+(\d+):([\d.]+)/([\d.]+)c?", m.group(3)))
            coms = dict((int(k), c == "c") for k, c in re.findall(r"\+(\d+):[\d.]+/[\d.]+(c?)", m.group(3)))
            parts = {k: v + (coms.get(k, False),) for k, v in parts.items()}
            fc.append((int(m.group(1)), m.group(2), parts))
    if not fc:
        print("no [ANV-RAID] lines in", log, "(the build that played it did not log the forecast)")
        return
    db = sqlite3.connect(os.path.join(ROOT, "runs", "replays_deep.db"))
    rid = f"ours-{run}"
    try:
        rp = rl.Replay(rid)
    except Exception as e:  # noqa: BLE001 - not captured: say how to
        print(f"no deep capture of {run} ({e}) - run: python -I tools/game_view.py capture {run}")
        return
    if a.team not in rp.start:  # a run never captured opens as an empty replay (memory games are not captured)
        print(f"no deep capture of {run} - run: python -I tools/game_view.py capture {run}")
        return
    # replaylib's starts: the engine's, or where each commander appeared when the engine gave (0,0) (chosen in game)
    us = rp.start[a.team]
    them = [p for t, p in rp.start.items() if t != a.team][0]
    last_f = db.execute("select max(f) from d_pos where replay_id=?", (rid,)).fetchone()[0] or 0
    defs = {r[0]: r[1:] for r in db.execute("select name,cost_m,armed,air,static,builder,factory from unitdefs")}
    units = {}
    for u, d, team, done, died in db.execute(
            "select u,def,team,done_f,died_f from d_unit where replay_id=? and team!=?", (rid, a.team)):
        x = defs.get(d)
        if not x or not x[1] or x[2] or x[3]:
            continue  # unarmed, air, static
        units[u] = (d, x[0], done, died)
    frames = sorted(set(f for f, _, _ in fc) | set(f + s * FPS for f, _, p in fc for s in p))

    def truth(f):
        if f > last_f:
            return None  # past the end of the capture: unknown, not none
        # the nearest sampled position of each unit at frame f (the capture samples every second)
        half = all_ = comm = 0
        hm = am = 0.0
        rows = db.execute(
            "select u,x,z from d_pos where replay_id=? and f between ? and ? order by abs(f-?)",
            (rid, f - FPS, f + FPS, f)).fetchall()
        seen = set()
        for u, x, z in rows:
            if u in seen or u not in units:
                continue
            seen.add(u)
            d, m, done, died = units[u]
            if (done is not None and done > f) or (died is not None and died <= f):
                continue
            mine = (x - us[0]) ** 2 + (z - us[1]) ** 2 < (x - them[0]) ** 2 + (z - them[1]) ** 2
            if "com" in d:
                comm += mine
                continue
            all_ += 1
            am += m
            if mine:
                half += 1
                hm += m
        return half, hm, all_, am, comm

    cache = {f: truth(f) for f in frames}
    print(f"{run}: the raid forecast at the map's middle against the enemy's armed ground units (count/metal); "
          f"'had' is all they had, 'com' their commander on our half")
    print(f"{'time':>6} {'ready':>5} | " + " | ".join(f"+{s:<3} fc {'':>4} true    had" for s in (0, 30, 60, 120)))
    err = {s: [] for s in (0, 30, 60, 120)}
    com_err = {s: [] for s in (0, 30, 60, 120)}
    for f, ready, p in fc:
        cells = []
        for s in (0, 30, 60, 120):
            n, m, fcom = p.get(s, (0.0, 0.0, False))
            tr = cache.get(f + s * FPS)
            if tr is None:
                cells.append(f"{n:4.1f}/{m:<4.0f}{'c' if fcom else ' '} {'-':>7}  {'-':>7}")
                continue
            h, hm, al, am, com = tr
            err[s].append((m, hm, am))
            com_err[s].append((fcom, bool(com)))
            cells.append(f"{n:4.1f}/{m:<4.0f}{'c' if fcom else ' '} {h:2d}/{hm:<4.0f}{'c' if com else ' '} {al:2d}/{am:<4.0f}")
        print(f"{f // FPS // 60:3d}:{f // FPS % 60:02d} {ready:>5} | " + " | ".join(cells))
    print("forecast metal (commander apart, `c`) against the true metal on our half, and against all they had (mean of forecast - truth):")
    for s, e in err.items():
        if e:
            print(f"  +{s:<3}s  vs our half {sum(x - y for x, y, _ in e) / len(e):+7.0f}   vs all they had "
                  f"{sum(x - z for x, _, z in e) / len(e):+7.0f}   ({len(e)} forecasts)   their commander: "
                  f"forecast and there {sum(a and b for a, b in com_err[s])}, there unforecast "
                  f"{sum(b and not a for a, b in com_err[s])}, forecast not there {sum(a and not b for a, b in com_err[s])}")


main()
