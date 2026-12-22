"""The spot's survival as the AI priced it, against what happened to the building put there.

Every builder pick prices each site with the share of a raid on it we win (`[ANV-PICK]`: an extractor's `held=`, every other
site's `[frame_risk=.. won=..]`; econ.rs `spot_held`, `lab_held`). That share stands for the chance the building is still
ours when the raid has come: every extractor, Construction Bot and Pawn the lab weighs rests on it. This sets each price
against the truth of the same game (the deep capture, `game_view.py capture <run>` first): the building of that kind put
up at that spot after the pick, and whether the enemy killed it within the pick's horizon (`H=`, seconds).

    python -I tools/hold_check.py rs263 [rs262 ...] [--log file]
    python -I tools/hold_check.py runs/sim/self71 [--team 1]   (an in-memory game: its g00/truth.txt is the truth)

`--log` reads the picks from another log, the decision replay of the same game with today's code:
    (cd core-rs && cargo run --release --example decide -- ../runs/rs263/g00 --grep ANV-PICK) > picks.txt
The truth is the game that was played, so only buildings that game put up are judged: a new price for a spot the old code
never built on has nothing to be set against.

It prints, per bucket of the price, how many buildings of that price lived through the horizon, and the Brier score (mean
squared gap between price and outcome; lower is closer). Owner, 2026-12-01: "nothing is to be left unmodelled, always
have feedback".
"""
import argparse
import os
import re
import sqlite3
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
FPS = 30  # engine fact
PICK = re.compile(r"\[ANV-PICK\] f=(\d+) u=(\d+) H=(\d+)")
SITE = re.compile(r"(\w+):(\w+)@(-?\d+),(-?\d+) v=(-?\d+) t=\d+\[([^|]*)")


def picks(log):
    """(frame, horizon s, def, x, z, price) for every priced site of every pick line"""
    out = []
    for line in open(log, encoding="utf-8", errors="replace"):
        m = PICK.search(line)
        if not m:
            continue
        f, h = int(m.group(1)), int(m.group(3))
        for kind, d, x, z, _v, note in SITE.findall(line[m.end():]):
            # an extractor's price is its `held`; any other site has two: `won` while it is a frame, `up` once it stands
            p = re.search(r"\bheld=([\d.]+)", note) if kind == "mex" else re.search(r"\bwon=([\d.]+)", note)
            q = (re.search(r"\bup=([\d.]+)", note) if kind != "mex" else None) or p
            if p:
                out.append((f, h, d, int(x), int(z), (float(p.group(1)), float(q.group(1)))))
    return out


def from_truth(path, team, defs):
    """an in-memory game's truth (`play`'s `g00/truth.txt`, src/play.rs `Play::truth`) as the deep capture's rows: our units
    (u, def, x, z, born_f, died_f, killer_team, done_f), the last frame, and where their armed units stood each second"""
    units, their, end = {}, {}, 0
    for line in open(path, encoding="utf-8"):
        w = line.split()
        # only the lines of a unit's place or life: `shot`, `hit` and `rate` hold other fields, read as one they ended the tool
        if w[:1] and w[0] not in ("pos", "born", "done", "dead") or len(w) < 7:
            continue
        kind, f, t, u, d, x, z = w[0], int(w[1]), int(w[2]), int(w[3]), w[4], float(w[5]), float(w[6])
        end = max(end, f)
        if kind == "pos":
            k = defs.get(d)
            if t != team and k and k[1] and not k[2] and not k[3]:
                their.setdefault(f, []).append((x, z, k[0]))
        elif t == team:
            if kind == "born":
                units[u] = [u, d, x, z, f, None, None, None]
            elif kind == "done" and u in units:
                units[u][7] = f
            elif kind == "dead" and u in units:
                units[u][5], units[u][6] = f, int(w[7]) if len(w) > 7 else None
    return [tuple(v) for v in units.values()], end, their


def judge(run, log, team, truth=None):
    rid = f"ours-{run}"
    db = sqlite3.connect(os.path.join(ROOT, "runs", "replays_deep.db"))
    defs = {r[0]: r[1:] for r in db.execute("select name,range,armed,air,static from unitdefs")}
    if truth and os.path.exists(truth):
        units, end, their = from_truth(truth, team, defs)
    else:
        units = db.execute(
            "select u,def,x,z,born_f,died_f,killer_team,done_f from d_unit where replay_id=? and team=?", (rid, team)).fetchall()
        if not units:
            print(f"{run}: no deep capture - run: python -I tools/game_view.py capture {run}")
            return []
        end = db.execute("select max(f) from d_pos where replay_id=?", (rid,)).fetchone()[0] or 0
        # where their armed ground units stood, each sampled second (the capture's step), with their reach
        their = {}
        for f, x, z, d in db.execute(
                "select p.f,p.x,p.z,u.def from d_pos p join d_unit u on u.replay_id=p.replay_id and u.u=p.u "
                "where p.replay_id=? and u.team!=?", (rid, team)):
            k = defs.get(d)
            if k and k[1] and not k[2] and not k[3]:
                their.setdefault(f, []).append((x, z, k[0]))
    frames = sorted(their)
    ps = picks(log)
    rows = []
    for u, d, x, z, born, died, kteam, done in units:
        if born is None:
            continue
        # the pick that put it there: the last one before it was begun that priced this kind at this site (a build site is
        # snapped to the engine's grid, so a footprint's half-width of slack: 16 elmos is two squares, an engine fact)
        best = None
        for f, h, pd, px, pz, price in ps:
            if pd == d and f <= born and abs(px - x) <= 16 and abs(pz - z) <= 16 and (best is None or f > best[0]):
                best = (f, h, price)
        if best is None:
            continue
        f, h, price = best
        # the raid the price is for: the first visit of their armed units within reach of it, from its start until none
        # is within reach any more. Judged over the pick's whole horizon (~30 min), the last collapse of a lost game
        # counted against every price alike: 0.23 kept at a price under 0.25 and 0.36 over 0.75 (rs259-rs263)
        def near(fr):
            return any((ex - x) ** 2 + (ez - z) ** 2 <= r * r for ex, ez, r in their.get(fr, ()))
        last = died if died is not None else end
        start = next((fr for fr in frames if born <= fr <= last and near(fr)), None)
        if start is None:
            # no raid came within its horizon: it stood, so the price is judged as kept. Skipped, a site priced 0.03 that
            # nothing ever reached was invisible here (sim self75 4:26: the Construction Turret beside our lab at
            # `won=0.03`, Grunts 1,100 out, never in reach; 5 of the game's buildings judged)
            if died is not None and died < f + h * FPS:
                continue  # gone within the horizon to something not a raid in reach: no verdict either way
            price = price[0] if done is None else price[1]
            rows.append((run, d, x, z, f, h, price, True, False))
            continue
        stop = next((fr for fr in frames if fr > start and not near(fr)), end)
        # killed in the visit (a sample's slack: the capture samples each second)
        # the price for what it was when the raid came: a frame (`won`) or standing (`up`); judged at the frame's price,
        # every Tidal read 1.00 and was lost (rs261-rs263), raided once it stood
        price = price[0] if done is None or start < done else price[1]
        lost = died is not None and died <= stop + FPS and kteam is not None and kteam != team
        rows.append((run, d, x, z, f, h, price, not lost, True))
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="+")
    ap.add_argument("--team", type=int, default=0)
    ap.add_argument("--log", help="picks from this log instead (one run only)")
    ap.add_argument("--list", action="store_true", help="every judged building")
    a = ap.parse_args()
    rows = []
    for r in a.runs:
        run = r.rstrip("/").split("/")[-1]
        # a run name (runs/<run>) or a path (an in-memory game, runs/sim/<name>, judged on its own truth.txt)
        g = os.path.join(r, "g00") if os.path.isdir(os.path.join(r, "g00")) else os.path.join(ROOT, "runs", run, "g00")
        log = a.log or os.path.join(g, "infolog.txt" if a.team == 0 else f"infolog_t{a.team}.txt")
        rows += judge(run, log, a.team, os.path.join(g, "truth.txt"))
    if not rows:
        print("nothing judged")
        return
    if a.list:
        for run, d, x, z, f, h, price, kept, raided in sorted(rows, key=lambda r: (r[0], r[4])):
            print(f"{run} {f // FPS // 60}:{f // FPS % 60:02d} {d:10s} ({x},{z}) H={h:4d} price={price:.2f} "
                  f"{'kept' if kept else 'LOST'}{'' if raided else ' (no raid came)'}")
    calm = [r for r in rows if not r[-1]]
    if calm:
        print(f"no raid came in reach of {len(calm)} buildings, priced on average {sum(r[6] for r in calm) / len(calm):.2f} "
              f"({sum(r[6] < 0.25 for r in calm)} under 0.25): judged as kept below")
    rows = [r[:-1] for r in rows]
    # buckets of the price by quarter: a share runs 0..1, so quarters split it evenly (not a tuned cut)
    print(f"{' '.join(a.runs)}: the spot's price against what happened to the building, {len(rows)} buildings")
    print(f"{'price':>10} {'n':>4} {'kept':>5} {'share kept':>10}")
    for lo in (0.0, 0.25, 0.5, 0.75):
        b = [k for *_, p, k in rows if lo <= p < lo + 0.25 or (lo == 0.75 and p == 1.0)]
        if b:
            print(f"{lo:4.2f}-{lo + 0.25:4.2f} {len(b):4d} {sum(b):5d} {sum(b) / len(b):10.2f}")
    brier = sum((p - k) ** 2 for *_, p, k in rows) / len(rows)
    lost = [r for r in rows if not r[-1]]
    print(f"Brier {brier:.3f}; lost {len(lost)}, priced on average {sum(r[6] for r in lost) / max(len(lost), 1):.2f}; "
          f"kept {len(rows) - len(lost)}, priced {sum(r[6] for r in rows if r[-1]) / max(len(rows) - len(lost), 1):.2f}")
    by = {}
    for run, d, *_, price, kept in rows:
        k = by.setdefault(d, [0, 0, 0.0])
        k[0] += 1
        k[1] += kept
        k[2] += price
    print("by kind: " + "  ".join(f"{d} {k[1]}/{k[0]} kept, priced {k[2] / k[0]:.2f}" for d, k in sorted(by.items())))


if __name__ == "__main__":
    main()
