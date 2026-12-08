"""How a player's army moves, minute by minute, from the deep capture (runs/replays_deep.db `d_pos`, `d_unit`, `d_dmg`).

    python -I tools/army_moves.py [--format 1v1] [--map NAME] [--ids ID,...] [--ours ours-v1a10:0,...] [--until 30]
    python -I tools/army_moves.py --log runs/sim/<run>/g00/infolog.txt --line 1377,2682:6899,684   (a game in memory)

For each player-game (winners and losers apart) and each minute, the army (armed, mobile, not a builder, not air):
  metal    army metal standing (finished units)
  front    the army's metal-weighted place on the line from its start (0) to the enemy start (1)
  tip      the furthest group's place on that line (a group: units linked within their mean weapon range x2)
  groups   groups holding at least a tenth of the army's metal; big = the largest group's share of the metal
  moving   share of the army's metal that moved more than a tenth of its speed over the last 10 s
  fight    where the army's damage landed that minute: the victims' place on the line (metal-weighted mean of hits)
  dealt / taken  damage by and to the army that minute
Then the medians per minute across player-games, and the events: first time the front passes 0.5, the tip passes 0.75,
the first minute with damage dealt past 0.5, and pull-backs (front down by 0.15 or more within a minute after taking
more than dealt).
A tool setting, not a decision: the link distance and the thresholds above only describe what the replays show.
"""
import argparse, json, math, os, sqlite3, statistics, sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import replaylib as rl  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEEP = os.path.join(ROOT, "runs", "replays_deep.db")
META = os.path.join(ROOT, "runs", "replays.db")


def defs(d):
    out = {}
    for name, cost, speed, rng, builder, armed, air, static in d.execute(
        "SELECT name, cost_m, speed, range, builder, armed, air, static FROM unitdefs"
    ):
        out[name] = dict(cost=cost or 0, speed=speed or 0, range=rng or 0, builder=builder, armed=armed, air=air, static=static)
    return out


def groups(pts, link):
    """single linkage within `link`: list of index lists"""
    n = len(pts)
    seen = [False] * n
    out = []
    for i in range(n):
        if seen[i]:
            continue
        seen[i] = True
        stack, g = [i], []
        while stack:
            k = stack.pop()
            g.append(k)
            for j in range(n):
                if not seen[j] and (pts[k][0] - pts[j][0]) ** 2 + (pts[k][1] - pts[j][1]) ** 2 <= link * link:
                    seen[j] = True
                    stack.append(j)
        out.append(g)
    return out


def player_game(d, rid, team, until, D):
    rp = rl.Replay(rid)  # its start falls back to where the commander appeared (d_start reads 0,0 in playback)
    starts = rp.start
    if team not in starts or len(starts) < 2:
        return None
    me = starts[team]
    # the enemy start: the farthest other start (1v1: the only one)
    them = max((p for t, p in starts.items() if t != team), key=lambda p: (p[0] - me[0]) ** 2 + (p[1] - me[1]) ** 2)
    ax, az = them[0] - me[0], them[1] - me[1]
    L2 = ax * ax + az * az or 1.0

    def along(x, z):
        return ((x - me[0]) * ax + (z - me[1]) * az) / L2

    units = {}
    for u, df, t, done, died in d.execute(
        "SELECT u, def, team, done_f, died_f FROM d_unit WHERE replay_id=?", (rid,)
    ):
        units[u] = (df, t, done, died)
    # the ground army: replaylib's `army` (armed, mobile, no builder, no commander), air apart (it is not where the army stands)
    mine = {u for u, (df, t, done, died) in units.items() if t == team and rp.kind(u) == "army" and not D.get(df, {}).get("air")}
    theirs_team = {u for u, (df, t, _, _) in units.items() if t != team}
    pos = defaultdict(dict)  # sec -> u -> (x,z)
    q = "SELECT f, u, x, z, build FROM d_pos WHERE replay_id=? AND f<=? AND f%300=0"
    for f, u, x, z, b in d.execute(q, (rid, until * 1800)):
        if u in mine and (b is None or b >= 1):
            pos[f // 30][u] = (x, z)
        elif u in theirs_team:
            pos[f // 30].setdefault(("t", u), (x, z))
    # damage per second, with the victim's place (nearest sample)
    dmg = defaultdict(lambda: [0.0, 0.0, 0.0, 0.0])  # minute -> dealt, taken, sum(w*along), sum(w)
    for sec, a, v, amt in d.execute(
        "SELECT sec, att_u, vic_u, dmg FROM d_dmg WHERE replay_id=? AND sec<=? AND para=0", (rid, until * 60)
    ):
        m = sec // 60
        if a in mine and v in theirs_team:
            dmg[m][0] += amt
            s10 = (sec // 10) * 10
            p = pos.get(s10, {}).get(("t", v))
            if p:
                dmg[m][2] += amt * along(*p)
                dmg[m][3] += amt
        elif v in mine:
            dmg[m][1] += amt
    rows = []
    prev = {}
    for m in range(1, until + 1):
        s = m * 60
        here = {u: p for u, p in pos.get(s, {}).items() if not isinstance(u, tuple)}
        back = {u: p for u, p in pos.get(s - 10, {}).items() if not isinstance(u, tuple)}
        if not here:
            rows.append(dict(m=m, metal=0))
            continue
        ids = list(here)
        w = [D[units[u][0]]["cost"] for u in ids]
        tot = sum(w) or 1.0
        pts = [here[u] for u in ids]
        front = sum(wi * along(*p) for wi, p in zip(w, pts)) / tot
        link = 2 * (sum(D[units[u][0]]["range"] for u in ids) / len(ids) or 300)
        gs = groups(pts, link)
        gw = [sum(w[i] for i in g) for g in gs]
        big = max(gw) / tot
        n_g = sum(1 for x in gw if x >= tot / 10)
        tip = max(sum(w[i] * along(*pts[i]) for i in g) / (gw[k] or 1) for k, g in enumerate(gs) if gw[k] >= tot / 10)
        mv = 0.0
        for i, u in enumerate(ids):
            if u in back:
                dist = math.dist(here[u], back[u])
                if dist > 0.1 * D[units[u][0]]["speed"] * 10:
                    mv += w[i]
        dl, tk, sa, sw = dmg.get(m - 1, [0, 0, 0, 0])
        rows.append(dict(m=m, metal=tot, front=front, tip=tip, groups=n_g, big=big, moving=mv / tot,
                         fight=(sa / sw) if sw else None, dealt=dl, taken=tk))
    return rows


def events(rows):
    ev = {}
    for r in rows:
        if r.get("metal", 0) <= 0:
            continue
        if "front50" not in ev and r["front"] >= 0.5:
            ev["front50"] = r["m"]
        if "tip75" not in ev and r["tip"] >= 0.75:
            ev["tip75"] = r["m"]
        if "fight50" not in ev and r["fight"] is not None and r["fight"] >= 0.5:
            ev["fight50"] = r["m"]
    pulls = []
    for a, b in zip(rows, rows[1:]):
        if a.get("metal") and b.get("metal") and a["front"] - b["front"] >= 0.15 and b["taken"] > b["dealt"]:
            pulls.append(b["m"])
    ev["pullbacks"] = pulls
    return ev


def med(v):
    v = [x for x in v if x is not None]
    return statistics.median(v) if v else None


def fmt(x, p=2):
    return "-" if x is None else (f"{x:.{p}f}" if isinstance(x, float) else str(x))


def from_log(path, line, until):
    """our army as our own log says it: per minute the share of [ANV-ARMY] decisions by mode and where they sent the army
    (the target's place on the line from our start to theirs, median), for games with no deep capture (games in memory)"""
    import re
    (hx, hz), (ex, ez) = [tuple(float(v) for v in p.split(",")) for p in line.split(":")]
    ax, az = ex - hx, ez - hz
    L2 = ax * ax + az * az or 1.0
    per = defaultdict(lambda: (defaultdict(int), []))
    pat = re.compile(r"\[ANV-ARMY\] f=(\d+) (\w+)(?: \w+)? \((-?\d+),(-?\d+)\)")
    for ln in open(path, encoding="utf-8", errors="replace"):
        m = pat.search(ln)
        if not m:
            continue
        f, mode, x, z = int(m.group(1)), m.group(2), float(m.group(3)), float(m.group(4))
        mi = f // 1800
        if mi >= until:
            continue
        per[mi][0][mode] += 1
        per[mi][1].append(((x - hx) * ax + (z - hz) * az) / L2)
    print(f"{path}: per minute, decisions by mode and the target's median place (0 our start, 1 theirs)")
    for mi in sorted(per):
        modes, at = per[mi]
        n = sum(modes.values())
        share = " ".join(f"{k}={v / n:.2f}" for k, v in sorted(modes.items(), key=lambda kv: -kv[1]))
        print(f"  {mi:2d}  target {statistics.median(at):5.2f}  {share}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--format", default="1v1")
    ap.add_argument("--map")
    ap.add_argument("--ids")
    ap.add_argument("--ours", help="our captures: ours-<run>:<team>,...")
    ap.add_argument("--until", type=int, default=30)
    ap.add_argument("--each", action="store_true", help="print every player-game's minutes")
    ap.add_argument("--log", help="an infolog of ours (in memory or real): the army's decisions per minute, no capture needed")
    ap.add_argument("--line", help="with --log: our start and theirs, x,z:x,z")
    a = ap.parse_args()
    if a.log:
        return from_log(a.log, a.line, a.until)
    d = sqlite3.connect(DEEP)
    D = defs(d)
    meta = sqlite3.connect(META)
    have = {r[0] for r in d.execute("SELECT replay_id FROM d_map")}
    sel = []
    if a.ids:
        ids = a.ids.split(",")
    else:
        q = "SELECT id FROM replays WHERE format=?" + (" AND map LIKE ?" if a.map else "")
        ids = [r[0] for r in meta.execute(q, (a.format,) + ((f"%{a.map}%",) if a.map else ()))]
    for rid in ids:
        if rid not in have:
            continue
        for team, won, name in meta.execute("SELECT team, won, name FROM teams WHERE replay_id=?", (rid,)):
            sel.append((rid, team, "won" if won else "lost", name))
    for o in (a.ours or "").split(","):
        if o:
            rid, team = o.rsplit(":", 1)
            sel.append((rid, int(team), "ours", rid))
    if not sel:
        sys.exit("no player-game with a deep capture")
    by = defaultdict(list)
    allev = defaultdict(list)
    for rid, team, cls, name in sel:
        rows = player_game(d, rid, team, a.until, D)
        if not rows:
            continue
        by[cls].append(rows)
        ev = events(rows)
        allev[cls].append(ev)
        if a.each:
            print(f"\n{cls} {name} ({rid[:8]}:{team})")
            for r in rows:
                if r.get("metal"):
                    print(f"  {r['m']:2d}  metal {r['metal']:6.0f} front {r['front']:.2f} tip {r['tip']:.2f} groups {r['groups']} "
                          f"big {r['big']:.2f} moving {r['moving']:.2f} fight {fmt(r['fight'])} dealt {r['dealt']:.0f} taken {r['taken']:.0f}")
        print(f"{cls:4s} {name[:24]:24s} {rid[:8]}:{team} front>=0.5 at {ev.get('front50', '-')} tip>=0.75 at {ev.get('tip75', '-')} "
              f"first fight past half {ev.get('fight50', '-')} pull-backs {ev['pullbacks']}")
    for cls, games in by.items():
        print(f"\n== {cls}: {len(games)} player-games, medians per minute")
        print(" min  metal  front   tip  groups   big  moving  fight   dealt   taken")
        for m in range(1, a.until + 1):
            rs = [g[m - 1] for g in games if len(g) >= m and g[m - 1].get("metal")]
            if len(rs) < max(min(2, len(games)), len(games) // 3):
                continue
            print(f" {m:3d} {med([r['metal'] for r in rs]):6.0f}  {fmt(med([r['front'] for r in rs]))}  {fmt(med([r['tip'] for r in rs]))}"
                  f"  {fmt(med([float(r['groups']) for r in rs]),1):>6}  {fmt(med([r['big'] for r in rs]))}  {fmt(med([r['moving'] for r in rs])):>6}"
                  f"  {fmt(med([r['fight'] for r in rs])):>5}  {med([r['dealt'] for r in rs]):6.0f}  {med([r['taken'] for r in rs]):6.0f}   n={len(rs)}")


if __name__ == "__main__":
    main()
