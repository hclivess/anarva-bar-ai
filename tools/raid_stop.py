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


def side(d, rid, team, to):
    units = {
        u: (df, tm, born, died)
        for u, df, tm, born, died in d.execute("select u, def, team, born_f, died_f from d_unit where replay_id=?", (rid,))
    }
    defs = {
        n: (cm or 0, armed, static, air, builder)
        for n, cm, armed, static, air, builder in d.execute("select name, cost_m, armed, static, air, builder from unitdefs")
    }
    starts = {t: (x, z) for t, x, z in d.execute("select team, x, z from d_start where replay_id=? and (x>0 or z>0)", (rid,))}
    if team not in starts or len(starts) < 2:
        return None
    other = next(t for t in starts if t != team)
    (ax, az), (bx, bz) = starts[team], starts[other]

    def ours_half(x, z):
        return (x - ax) ** 2 + (z - az) ** 2 < (x - bx) ** 2 + (z - bz) ** 2

    raiders = {
        u
        for u, (df, tm, born, died) in units.items()
        if tm == other and df in defs and defs[df][1] and not defs[df][2] and not defs[df][3] and not (defs[df][4] and "com" not in df)
    }
    entered = {}
    for f, u, x, z in d.execute("select f, u, x, z from d_pos where replay_id=? and f<=? order by f", (rid, to)):
        if u in raiders and u not in entered and ours_half(x, z):
            entered[u] = f
    harm, met = {}, {}
    kills = {}
    for sec, a, v, dmg in d.execute("select sec, att_u, vic_u, dmg from d_dmg where replay_id=? and sec<=?", (rid, to / FPS)):
        f = sec * FPS
        if a in entered and f >= entered[a] - FPS and units.get(v, (0, None))[1] == team:
            harm.setdefault(a, f)
        if v in entered and f >= entered[v] - FPS and units.get(a, (0, None))[1] == team:
            met.setdefault(v, f)
    for u, (df, tm, born, died) in units.items():
        if tm == team and died and died <= to:
            k = d.execute("select killer_u from d_unit where replay_id=? and u=?", (rid, u)).fetchone()[0]
            if k in entered:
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
    todo = [(r if r.startswith("ours-") else "ours-" + os.path.basename(r.rstrip("/\\")), 0) for r in a.runs]
    if a.map:
        todo += winners(a.map)
    print(f"raids met before they harm, to {a.to}: n raider entries | before/after/free/never | met in s (median) | metal lost to unmet")
    for rid, team in todo:
        rows = side(d, rid, team, to)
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
