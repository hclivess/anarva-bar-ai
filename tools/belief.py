"""What we believed about the enemy against what was true, minute by minute (owner, 2026-12-10: "You still assume fucking
enemy values ... Always fucking wrong" / "you are not even using some math tools ... for comparisons").

The truth is the game's deep capture (`game_view.py capture <run>`: every unit, its life, its place and what each ally team
saw of it each second). The belief is what Anarva logged: `[ANV-FOES]` (the enemies it remembers, where and when last seen)
and `[ANV-ARMY]` (`unknown_m`: their army it holds unseen; `inc=`: their income).

Per minute:
  army    their mobile armed metal: true, believed (remembered + unknown_m), error
  sight   the part of their true army metal in our sight or radar that second, and the part ever seen by then
  place   remembered enemies: how far the remembered place is from the true one (median), and how many we hold that are dead
  inc     their metal income: true (d_res) against believed (`inc=`)
The summary is the mean absolute error of each, the number every change to scouting or to the enemy model is judged by.

  python -I tools/belief.py <run> [--team 0]
  python -I tools/belief.py --replay <deep replay id> --team <winner's team>   (a player's game: the sight columns only,
      the yardstick for ours: what part of their opponent's army the same-map winners held in sight or radar)
"""
import argparse
import bisect
import os
import re
import statistics
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import replaylib as rl  # noqa: E402

LINE = re.compile(r"\[f=(\d+)\].*?\[(ANV-FOES|ANV-ARMY)\] (.*)")
FOE = re.compile(r"(\w+)#(\d+)@(-?\d+),(-?\d+):(\d+)([RL]?)")


def logs(run, team):
    """(frame, tag, text) of our AI's FOES and ARMY lines (team 0's AI is the first Anarva in a 1v1 infolog)"""
    path = os.path.join("runs", run, "g00", "infolog.txt")
    out = []
    with open(path, encoding="utf-8", errors="replace") as fh:
        for ln in fh:
            if "[ANV-FOES]" not in ln and "[ANV-ARMY]" not in ln:
                continue
            m = LINE.search(ln)
            if m:
                out.append((int(m.group(1)), m.group(2), m.group(3)))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run", nargs="?")
    ap.add_argument("--team", type=int, default=0)
    ap.add_argument("--replay", help="a deep-captured player game: sight only, no belief")
    a = ap.parse_args()
    r = rl.Replay(a.replay if a.replay else "ours-" + a.run)
    db = r.db
    defs = {n: (c or 0.0, bool(x), bool(st), bool(b)) for n, c, x, st, b in
            db.execute("SELECT name, cost_m, armed, static, builder FROM unitdefs")}
    ally = r.teams.get(a.team, {}).get("ally", a.team)
    units = list(db.execute("SELECT u, uid, def, team, done_f, died_f FROM d_unit WHERE replay_id=?", (r.id,)))
    enemy_team = {t for t, d in r.teams.items() if d.get("ally", t) != ally}
    theirs = [(u, uid, d, done, died) for u, uid, d, t, done, died in units if t in enemy_team and done is not None]
    by_uid = {uid: (u, d, done, died) for u, uid, d, done, died in theirs if uid is not None}

    def army(d):
        c, armed, static, builder = defs.get(d, (0.0, False, True, False))
        return armed and not static and not builder

    # first frame each enemy unit was in our sight or radar
    bits = 3 << (2 * ally)
    first_seen = dict(db.execute(f"SELECT u, MIN(f) FROM d_pos WHERE replay_id=? AND (los & {bits}) != 0 GROUP BY u", (r.id,)))
    res = {}
    for f, team, inc in db.execute("SELECT f, team, m_inc FROM d_res WHERE replay_id=?", (r.id,)):
        if team in enemy_team:
            res.setdefault(f, 0.0)
            res[f] += inc or 0.0
    res_f = sorted(res)

    lines = logs(a.run, a.team) if not a.replay else []
    foes = [(f, t) for f, tag, t in lines if tag == "ANV-FOES"]
    if a.replay:
        end = max((died or done for _, _, _, done, died in theirs), default=0)
        foes = [(m * 60 * rl.FPS, "") for m in range(1, int(end / (60 * rl.FPS)) + 1)]
    arm = [(f, t) for f, tag, t in lines if tag == "ANV-ARMY"]
    arm_f = [f for f, _ in arm]
    last = max((died or done for _, _, _, done, died in theirs), default=0)
    print(f"{r.id}: what we believed of the enemy against the truth (team {a.team}, ally {ally}, enemy teams {sorted(enemy_team)})")
    print(f"{'min':>4} {'army true':>9} {'believed':>8} {'err':>6} | {'in sight':>8} {'ever':>5} | "
          f"{'held':>4} {'dead':>4} {'off m':>6} {'age s':>6} | {'inc true':>8} {'believed':>8} {'err':>6}")
    errs = {"army": [], "inc": [], "sight": [], "off": [], "dead": []}
    for ff, txt in foes:
        alive = [(u, d) for u, uid, d, done, died in theirs if done <= ff and (died is None or died > ff)]
        true_army = sum(defs[d][0] for u, d in alive if army(d))
        # what of it is in sight or radar now
        now = dict(db.execute(f"SELECT u, los FROM d_pos WHERE replay_id=? AND f BETWEEN ? AND ?", (r.id, ff - 30, ff)))
        in_sight = sum(defs[d][0] for u, d in alive if army(d) and (now.get(u, 0) & bits))
        ever = sum(defs[d][0] for u, d in alive if army(d) and first_seen.get(u, 1 << 40) <= ff)
        held = FOE.findall(txt)
        rem_army = 0.0
        dead = 0
        offs, ages = [], []
        for name, uid, x, z, fl, how in held:
            uid = int(uid)
            ages.append((ff - int(fl)) / rl.FPS)
            if army(name):
                rem_army += defs.get(name, (0.0,))[0]
            t = by_uid.get(uid)
            if t is None:
                continue
            u, d, done, died = t
            if died is not None and died <= ff:
                dead += 1
                continue
            p = db.execute("SELECT x, z FROM d_pos WHERE replay_id=? AND u=? AND f BETWEEN ? AND ? ORDER BY f DESC LIMIT 1",
                           (r.id, u, ff - 60, ff)).fetchone()
            if p:
                offs.append(((p[0] - int(x)) ** 2 + (p[1] - int(z)) ** 2) ** 0.5)
        i = bisect.bisect_right(arm_f, ff) - 1
        unknown = inc_b = None
        if i >= 0:
            t = arm[i][1]
            m = re.search(r"unknown_m=(-?[\d.]+)", t)
            unknown = float(m.group(1)) if m else None
            m = re.search(r"\binc=(-?[\d.]+)", t)
            inc_b = float(m.group(1)) if m else None
        believed = rem_army + (unknown or 0.0)
        j = bisect.bisect_right(res_f, ff) - 1
        inc_t = res[res_f[j]] if j >= 0 else None
        e_army = (believed - true_army) / max(true_army, 1.0)
        e_inc = (inc_b - inc_t) / max(inc_t, 1.0) if inc_b is not None and inc_t else None
        errs["army"].append(abs(e_army))
        errs["sight"].append(in_sight / max(true_army, 1.0))
        if e_inc is not None:
            errs["inc"].append(abs(e_inc))
        if offs:
            errs["off"].append(statistics.median(offs))
        errs["dead"].append(dead / max(len(held), 1))
        print(f"{rl.mmss(ff):>5} {true_army:9.0f} {believed:8.0f} {e_army:+6.0%} | {in_sight / max(true_army, 1):8.0%} "
              f"{ever / max(true_army, 1):5.0%} | {len(held):4d} {dead:4d} "
              f"{(statistics.median(offs) if offs else 0):6.0f} {(statistics.median(ages) if ages else 0):6.0f} | "
              f"{(inc_t or 0):8.1f} {(inc_b if inc_b is not None else float('nan')):8.1f} "
              f"{(e_inc if e_inc is not None else float('nan')):+6.0%}")
    mean = lambda xs: sum(xs) / len(xs) if xs else float("nan")
    print(f"summary: army |err| {mean(errs['army']):.0%}, income |err| {mean(errs['inc']):.0%}, their army in sight/radar "
          f"{mean(errs['sight']):.0%}, remembered place off {mean(errs['off']):.0f} elmos, remembered already dead "
          f"{mean(errs['dead']):.0%}")


if __name__ == "__main__":
    main()
