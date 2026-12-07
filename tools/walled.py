"""Did our buildings wall our own units in?

For each minute, stamps the team's standing buildings (frames too: a frame blocks the ground) on the engine's 8-elmo
square grid from the game's truth (truth.txt), then asks which free ground a walker as wide as the widest walking
builder (the commander) can stand on and whether it connects to open ground. Ground it can stand on that is cut off
from the open is a pocket: a unit there is walled in (vs96: the commander stood at speed 0 from 11:08 to 15:12).
An in-memory game's buildings come from its truth.txt; a real game's from its deep capture (`runs/replays_deep.db`,
id ours-<run>, put there by `game_view.py capture <run>`).

Footprints come from a tape's def answers (UnitDef_getXSize/ZSize; the move footprint where the tape has it). Terrain
(slopes, water) is not stamped: a pocket here is one our buildings made alone.

    python -I tools/walled.py runs/<run>/g00 [--team 0] [--tape runs/gate23/g00/tape_0.txt] [--step 60]

--step: seconds between looks (60: each minute); a look that finds a pocket the last didn't names the buildings put up since
"""
import argparse
import os
import sys
from collections import deque


def defs_from_tape(path):
    """name -> (xsize, zsize, move_xsize) in engine squares, read from a tape's recorded def answers."""
    key = {}
    ans = {}
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            if line.startswith("D "):
                p = line.split()
                if len(p) >= 4 and p[2] in ("UnitDef_getName", "UnitDef_getXSize", "UnitDef_getZSize",
                                            "UnitDef_MoveData_getXSize"):
                    key[p[1]] = (p[2], p[3])
            elif line.startswith("K "):
                p = line.split(" ", 3)
                if len(p) == 4 and p[1] in key:
                    what, d = key.pop(p[1])
                    v = p[3].strip()
                    ans.setdefault(d, {})[what] = v[1:]
            elif line.startswith("F ") and not key and ans and line.split()[1] not in ("-1", "0"):
                break
    out = {}
    for d in ans.values():
        name = d.get("UnitDef_getName")
        if not name:
            continue
        num = lambda k: int(float(d.get(k, "0") or 0))
        out[name] = (num("UnitDef_getXSize"), num("UnitDef_getZSize"), num("UnitDef_MoveData_getXSize"))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("game")
    ap.add_argument("--team", type=int, default=0)
    ap.add_argument("--tape", default=None)
    ap.add_argument("--step", type=int, default=60)
    a = ap.parse_args()
    tape = a.tape or os.path.join(a.game, "tape_0.txt")
    if not os.path.exists(tape):
        tape = os.path.join("runs", "gate23", "g00", "tape_0.txt")
    defs = defs_from_tape(tape)
    truth = os.path.join(a.game, "truth.txt")
    events = []  # (frame, kind, id, def, x, z)
    if os.path.exists(truth):
        with open(truth, encoding="utf-8", errors="replace") as f:
            for line in f:
                p = line.split()
                if len(p) >= 7 and p[0] in ("born", "dead", "reclaimed"):
                    try:
                        fr, team, uid, d, x, z = int(p[1]), int(p[2]), p[3], p[4], float(p[5]), float(p[6])
                    except ValueError:
                        continue
                    if team == a.team:
                        events.append((fr, p[0], uid, d, x, z))
    else:
        # a real game: its deep capture, each unit's birth (a frame blocks the ground from then) and death
        import sqlite3
        run = os.path.basename(os.path.dirname(os.path.abspath(a.game)))
        truth = os.path.join("runs", "replays_deep.db") + f" (ours-{run})"
        try:
            db = sqlite3.connect(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "runs",
                                              "replays_deep.db"))
            rows = db.execute("SELECT u, def, x, z, born_f, died_f FROM d_unit WHERE replay_id=? AND team=?",
                              ("ours-" + run, a.team)).fetchall()
        except sqlite3.Error:
            rows = []
        if not rows:
            sys.exit(f"{a.game}: no truth.txt and no deep capture ours-{run} (python -I tools/game_view.py capture {run})")
        for u, d, x, z, born, died in rows:
            events.append((born or 0, "born", str(u), d, float(x), float(z)))
            if died is not None and died >= 0:
                events.append((died, "dead", str(u), d, float(x), float(z)))
    events.sort()
    # the walkers: the units of ours born in this game that have a move footprint (the commander among them), the
    # widest of them by the footprint it walks with - the width `spacing` keeps between our buildings
    born = {e[3] for e in events if e[1] == "born"}
    mobile = {d for d in born | {k for k in defs if k.endswith("com")} if d in defs and defs[d][2] > 0}
    # the widest walker of ours born by each look: a pocket too narrow for the walkers that exist yet traps none (vs98: a
    # Fatboy, 7 squares, came after the Advanced Bot Lab; read at 7 from the start, the base had pockets from 9:00, at the
    # widest born by then from 19:00)
    width = max([max(defs[d]) for d in mobile if d in born] or [0])
    if width <= 0:
        sys.exit("no walker footprint in the tape")
    first_born = {}
    for e in events:
        if e[1] == "born" and e[3] in mobile:
            first_born.setdefault(e[3], e[0])
    walkers = sorted((f, max(defs[d])) for d, f in first_born.items())
    is_building = lambda d: d in defs and defs[d][2] == 0 and d not in mobile
    standing = {}
    last = events[-1][0] if events else 0
    print(f"widest walker {width} squares ({width * 8} elmos), each look at the widest born by then; buildings from {truth}, footprints from {tape}")
    i = 0
    step = max(1, a.step) * 30
    since = []
    had = 0
    for look in range(1, last // step + 2):
        f_end = look * step
        while i < len(events) and events[i][0] <= f_end:
            fr, kind, uid, d, x, z = events[i]
            if kind == "born" and is_building(d):
                standing[uid] = (d, x, z)
                since.append(f"{d}@{x:.0f},{z:.0f}")
            elif kind in ("dead", "reclaimed"):
                standing.pop(uid, None)
            i += 1
        if not standing:
            continue
        width = max([w for f, w in walkers if f <= f_end] or [max(w for f, w in walkers)])
        cells = set()
        for d, x, z in standing.values():
            xs, zs, _ = defs[d]
            x0, z0 = int((x - xs * 4) // 8), int((z - zs * 4) // 8)
            for cx in range(x0, x0 + xs):
                for cz in range(z0, z0 + zs):
                    cells.add((cx, cz))
        xs_ = [c[0] for c in cells]
        zs_ = [c[1] for c in cells]
        m = width + 2
        bx0, bx1, bz0, bz1 = min(xs_) - m, max(xs_) + m, min(zs_) - m, max(zs_) + m
        # a walker's centre square c stands if no blocked square lies within its footprint about c
        h = width // 2
        def stands(cx, cz):
            for dx in range(-h, width - h):
                for dz in range(-h, width - h):
                    if (cx + dx, cz + dz) in cells:
                        return False
            return True
        ok = {}
        for cx in range(bx0, bx1 + 1):
            for cz in range(bz0, bz1 + 1):
                ok[(cx, cz)] = stands(cx, cz)
        seen = set()
        pockets = []
        for c, good in ok.items():
            if not good or c in seen:
                continue
            comp = []
            edge = False
            q = deque([c])
            seen.add(c)
            while q:
                p = q.popleft()
                comp.append(p)
                if p[0] in (bx0, bx1) or p[1] in (bz0, bz1):
                    edge = True
                for n in ((p[0] + 1, p[1]), (p[0] - 1, p[1]), (p[0], p[1] + 1), (p[0], p[1] - 1)):
                    if ok.get(n) and n not in seen:
                        seen.add(n)
                        q.append(n)
            if not edge:
                pockets.append(comp)
        where = " ".join(
            f"({sum(p[0] for p in c) * 8 // len(c) + 4},{sum(p[1] for p in c) * 8 // len(c) + 4}):{len(c)}"
            for c in sorted(pockets, key=len, reverse=True)[:6])
        secs = f_end // 30
        print(f"{secs // 60:3d}:{secs % 60:02d} w={width} buildings={len(standing):3d} pockets={len(pockets)} squares={sum(map(len, pockets))}"
              + (f"  {where}" if where else "") + (f"  after {' '.join(since)}" if len(pockets) > had else ""))
        had = len(pockets)
        since = []


if __name__ == "__main__":
    main()
