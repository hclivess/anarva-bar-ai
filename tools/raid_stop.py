"""Raids stopped before they harm: does the defender meet the raider before it kills, or only after?

Owner, 2026-12-19: "your reactions to raids are mostly reactive and very very slow" / "you should prevent raids not come
after your mexes are destroyed".

For a side (ours, or a same-map winner), every armed mobile ground unit of the other side that comes onto its half
(nearer its start than the other's, by the deep capture's positions, every 30 frames) is one raider entry. For each:
  - entered: the first sample it stood on the half;
  - harm:    its first damage dealt there to the side's units (`d_dmg`, per second);
  - met:     the side's first damage to it after it entered;
  - first:   which came first. `before` is a raid met before it harmed anything; `after` met only once it had;
             `never` neither met nor harmed by the window's end; `free` harmed and never met.
  - lost:    metal of the side's units it killed before it was met.
The summary per side: share met before harm, the median seconds from entry to met, metal lost to unmet raiders.

    python -I tools/raid_stop.py ours-v1a69 [ours-v1a70 ...] [--to 12:00]
    python -I tools/raid_stop.py --map "Comet Catcher" --to 12:00     (the same-map 1v1 winners, their side)

Our runs are read as team 0 (Anarvā); a winner's replay as its winning team (`runs/replays.db` teams.won).
"""
import argparse
import os
import sqlite3
import statistics
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
FPS = 30  # engine fact


def mmss(f):
    return f"{int(f // 1800)}:{int(f % 1800 // 30):02d}"


def frames(s):
    m, sec = s.split(":")
    return (int(m) * 60 + int(sec)) * FPS


def winners(map_name):
    c = sqlite3.connect(os.path.join(ROOT, "runs", "replays.db"))
    rows = c.execute(
        "select r.id, t.team from replays r join teams t on t.replay_id=r.id where r.map like ? and t.won=1"
        " and (select count(*) from teams t2 where t2.replay_id=r.id)=2",
        (f"%{map_name}%",),
    ).fetchall()
    return rows


def unitdefs(d):
    """{name: (metal, armed, static, air, builder)} from the replays' unit facts"""
    return {
        n: (cm or 0, armed, static, air, builder)
        for n, cm, armed, static, air, builder in d.execute("select name, cost_m, armed, static, air, builder from unitdefs")
    }


def side(d, rid, team, to):
    """A real game's or a winner's raider entries for `team`, from the deep capture (`classify`)"""
    units = {
        u: (df, tm, died, k)
        for u, df, tm, died, k in d.execute("select u, def, team, died_f, killer_u from d_unit where replay_id=?", (rid,))
    }
    starts = {t: (x, z) for t, x, z in d.execute("select team, x, z from d_start where replay_id=? and (x>0 or z>0)", (rid,))}
    pos = d.execute("select f, u, x, z from d_pos where replay_id=? and f<=? order by f", (rid, to))
    hits = ((sec * FPS, a, v) for sec, a, v, _ in d.execute(
        "select sec, att_u, vic_u, dmg from d_dmg where replay_id=? and sec<=? order by sec", (rid, to / FPS)))
    return classify(unitdefs(d), units, starts, pos, hits, team, to)


def side_truth(d, g00, team, to):
    """A game in memory's raider entries for `team`, from its truth (`runs/sim/<name>/g00/truth.txt`): `born`, `dead`
    (with the killer), `pos` (each armed mobile unit each second) and `hit` (who hit whom, `play.rs`); None for a truth
    written before it named whom a shot hit"""
    units, starts, pos, hits = {}, {}, [], []
    for ln in open(os.path.join(g00, "truth.txt"), encoding="utf-8", errors="replace"):
        p = ln.split()
        if len(p) < 5:
            continue
        if p[0] == "born":
            units[int(p[3])] = [p[4], int(p[2]), None, None]
            if "com" in p[4] and int(p[1]) < 0 and len(p) > 6:
                starts.setdefault(int(p[2]), (float(p[5]), float(p[6])))
        elif p[0] == "dead" and len(p) > 9 and int(p[3]) in units:
            units[int(p[3])][2] = int(p[1])
            units[int(p[3])][3] = int(p[8]) if p[8].lstrip("-").isdigit() else None
        elif p[0] == "pos" and int(p[1]) <= to:
            pos.append((int(p[1]), int(p[3]), float(p[5]), float(p[6])))
        elif p[0] == "hit" and int(p[1]) <= to:
            hits.append((int(p[1]), int(p[3]), int(p[4])))
    if not hits:
        return None
    return classify(unitdefs(d), {u: tuple(v) for u, v in units.items()}, starts, pos, hits, team, to)


def classify(defs, units, starts, pos, hits, team, to):
    """Each armed mobile ground unit of the other side that came onto `team`'s half, by frame: (u, kind, entered, harm,
    met, how, metal lost to it before it was met). `units` {u: (kind, team, died_f, killer_u)}; `pos` (f, u, x, z) in
    frame order; `hits` (f, attacker, victim)"""
    if team not in starts or len(starts) < 2:
        return None
    other = next(t for t in starts if t != team)
    (ax, az), (bx, bz) = starts[team], starts[other]

    def ours_half(x, z):
        return (x - ax) ** 2 + (z - az) ** 2 < (x - bx) ** 2 + (z - bz) ** 2

    raiders = {
        u
        for u, (df, tm, died, k) in units.items()
        if tm == other and df in defs and defs[df][1] and not defs[df][2] and not defs[df][3] and not (defs[df][4] and "com" not in df)
    }
    entered = {}
    for f, u, x, z in pos:
        if u in raiders and u not in entered and ours_half(x, z):
            entered[u] = f
    harm, met = {}, {}
    for f, a, v in hits:
        if a in entered and f >= entered[a] - FPS and units.get(v, (None, None))[1] == team:
            harm.setdefault(a, f)
        if v in entered and f >= entered[v] - FPS and units.get(a, (None, None))[1] == team:
            met.setdefault(v, f)
    kills = {}
    for u, (df, tm, died, k) in units.items():
        if tm == team and died and died <= to and k in entered:
            kills.setdefault(k, []).append((died, defs.get(df, (0,))[0]))
    rows = []
    for u, e in sorted(entered.items(), key=lambda x: x[1]):
        h, m = harm.get(u), met.get(u)
        if m is not None and (h is None or m <= h):
            how = "before"
        elif m is not None:
            how = "after"
        elif h is not None:
            how = "free"
        else:
            how = "never"
        lost = sum(c for t, c in kills.get(u, []) if m is None or t < m)
        rows.append((u, units[u][0], e, h, m, how, lost))
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="*")
    ap.add_argument("--map")
    ap.add_argument("--to", default="12:00")
    ap.add_argument("--rows", action="store_true", help="every raider entry, not only the summary")
    a = ap.parse_args()
    to = frames(a.to)
    d = sqlite3.connect(os.path.join(ROOT, "runs", "replays_deep.db"))
    # a real game by its run (`ours-<run>`, the deep capture), a game in memory by its folder (`runs/sim/<name>`)
    todo = [(r if r.startswith("ours-") or os.path.isdir(r) else "ours-" + os.path.basename(r.rstrip("/\\")), 0) for r in a.runs]
    if a.map:
        todo += winners(a.map)
    print(f"raids met before they harm, to {a.to}: n raider entries | before/after/free/never | met in s (median) | metal lost to unmet")
    for rid, team in todo:
        g = rid if os.path.isfile(os.path.join(rid, "truth.txt")) else os.path.join(rid, "g00")
        rows = side_truth(d, g, team, to) if os.path.isfile(os.path.join(g, "truth.txt")) else side(d, rid, team, to)
        if rows is None:
            print(f"{rid[:12]:<14} no capture")
            continue
        n = len(rows)
        cnt = {k: sum(1 for r in rows if r[5] == k) for k in ("before", "after", "free", "never")}
        lag = [(r[4] - r[2]) / FPS for r in rows if r[4] is not None]
        lost = sum(r[6] for r in rows)
        first = mmss(rows[0][2]) if rows else "-"
        print(
            f"{rid[:12]:<14} t{team} n={n:<3} before={cnt['before']:<3} after={cnt['after']:<3} free={cnt['free']:<3}"
            f" never={cnt['never']:<3} met_in={statistics.median(lag) if lag else float('nan'):5.0f}s"
            f" lost_unmet={lost:6.0f}  first_in={first}"
        )
        if a.rows:
            for u, df, e, h, m, how, lost in rows:
                print(f"   {df:<10} in {mmss(e)} harm {mmss(h) if h else '-':>5} met {mmss(m) if m else '-':>5} {how:<6} lost={lost:.0f}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    main()
