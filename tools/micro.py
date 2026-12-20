"""Micro and economy faults of one recorded game, ours beside the player's we met, from the deep capture.

Owner, 2026-12-20: "mainly from those human replays learn how shitty your unit micro management is compared to yours -
you should have a specialized tool for analyzing micro failures (and eco failures too)". Both sides of one game are in
its deep capture (`runs/replays_deep.db`: `d_dmg` damage per attacker and victim per second, `d_pos` every unit's place
and health every second, `d_unit` births, deaths and killers, `d_res` and `d_teamstats` the economy), so every measure
here is the same for both and set side by side; nothing is modelled.

Micro, over fighters (armed, mobile, not builders; the commander apart):
- trade: their metal our fighters killed per metal of fighters we lost;
- turned: the share of the damage dealt that went into units that died within `TURN` seconds (focus: damage spread
  over units that live is lost);
- unanswered: the share of damage taken by a fighter in seconds it dealt none itself, split into "in reach" (a foe stood
  within its weapon's reach: it could have shot) and "outranged" (none did: it should have closed or pulled back);
- outranging: damage taken from foes of shorter reach than the victim's own (a longer reach used well takes none);
- hurt: fighters that fell under a third of their health; the share that lived `HURT` seconds on (pulled back or
  repaired) against the share that died;
- outnumbered: fighters that died where the foes' fighting metal near them outweighed ours (`NEAR`) while our whole
  army outweighed theirs (`alone`);
- late: per fight (damage close in time and place), the share of a side's fighters that joined after its first
  `JOIN` seconds (piecemeal).
Economy, per minute: metal and energy income, metal wasted (`metalExcess`), metal floated in store, seconds stalled on
metal and on energy, extractors, builders and their build power, labs, and the army's metal.

    python -I tools/micro.py <replay id | run | memory game dir> [--us TEAM] [--fights N] [--to m:ss] [--fighters]

<replay id>: a capture's id (`liduric1`, the human games of 2026-12-19 in runs/humans) or a run of ours (`v1a77`, read as
`ours-v1a77`). `--us` is our team (default: Anarva's from the run's script, else 1: the human games put the human on 0).

The windows below are measuring choices of this tool, not of the AI: TURN 15 s (a kill counted to the damage just
before it), HURT 30 s, NEAR 600 elmos (a fight's spread, as fight_close's SPREAD), JOIN 10 s, GAP 10 s and CELL 800
elmos to tie damage into one fight.
"""
import bisect
import collections
import json
import math
import os
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TURN, HURT, NEAR, JOIN, GAP, CELL = 15, 30, 600, 10, 10, 800


def arg(k, d):
    a = sys.argv
    return a[a.index(k) + 1] if k in a and a.index(k) + 1 < len(a) else d


def clock(s):
    return f"{int(s) // 60}:{int(s) % 60:02d}"


def main():
    if len(sys.argv) < 2 or sys.argv[1] in ("-h", "--help"):
        sys.exit(__doc__)
    rid = sys.argv[1]
    db = sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    D = {n: (cm or 0, r or 0, a, st, b) for n, cm, r, a, st, b in
         db.execute("select name,cost_m,range,armed,static,builder from unitdefs")}
    us = arg("--us", None)
    truth = os.path.join(rid, "truth.txt") if os.path.isdir(rid) else rid if rid.endswith("truth.txt") else None
    # a unit killed before it was finished is a frame: what was put into it is in neither record, so it is counted apart,
    # as trade.py counts it (sim jq3: 9 Bulldog frames read as 9,000 metal lost at cost); `done` holds the finish frame
    unit, pos, dmg, done = {}, collections.defaultdict(dict), [], {}
    if truth:
        # an in-memory game (`core-rs/src/play.rs` truth: `born`, `dead ... killer`, `pos` each second for the armed
        # movers, `hit` per shot and victim); our Brain plays team 0 there. It has no stores per second and no
        # positions for towers and builders, so the economy part is left out and the near and in-reach counts read
        # fighters only (`--fighters`, set alike on a real game to set the two side by side)
        us = 0 if us is None else us
        end = 0
        for l in open(truth, encoding="utf8"):
            q = l.split()
            if not q or q[0] not in ("born", "done", "dead", "pos", "hit"):
                continue
            f = int(q[1])
            end = max(end, f)
            if q[0] == "done":
                done[int(q[3])] = f
            elif q[0] == "born":
                unit[int(q[3])] = [q[4], int(q[2]), f, None, None]
            elif q[0] == "dead" and int(q[3]) in unit:
                unit[int(q[3])][3] = f
                unit[int(q[3])][4] = int(q[8]) if len(q) > 8 and q[8].lstrip("-").isdigit() else None
            elif q[0] == "pos":
                pos[f // 30][int(q[3])] = (float(q[5]), float(q[6]), float(q[7]))
            else:
                dmg.append((f // 30, int(q[3]), int(q[4]), float(q[5])))
        unit = {u: tuple(v) for u, v in unit.items()}
        to = arg("--to", None)
        if to:
            m, s_ = to.split(":")
            end = min(end, (int(m) * 60 + int(s_)) * 30)
        dmg = [d for d in dmg if d[0] <= end // 30]
    else:
        if not db.execute("select 1 from d_unit where replay_id=? limit 1", (rid,)).fetchone():
            g00 = os.path.join(ROOT, "runs", rid, "g00")
            rid = f"ours-{rid}"
            if us is None:
                from stop_gates import our_teams
                t = our_teams(g00)
                us = t[0] if t else None
        if not db.execute("select 1 from d_unit where replay_id=? limit 1", (rid,)).fetchone():
            sys.exit(f"{sys.argv[1]}: no deep capture (game_view.py capture / replay_view)")
        end = db.execute("select max(f) from d_pos where replay_id=?", (rid,)).fetchone()[0] or 0
        to = arg("--to", None)
        if to:
            m, s_ = to.split(":")
            end = min(end, (int(m) * 60 + int(s_)) * 30)
        for u, d, t, bf, df, ku, dn in db.execute("select u,def,team,born_f,died_f,killer_u,done_f from d_unit where replay_id=?", (rid,)):
            unit[u] = (d, t, bf or 0, df, ku)
            if dn is not None:
                done[u] = dn
        # places each second: f -> {u: (x, z, hp)}
        for f, u, x, z, hp in db.execute("select f,u,x,z,hp from d_pos where replay_id=? and f<=?", (rid, end)):
            pos[f // 30][u] = (x, z, hp)
        dmg = list(db.execute("select sec,att_u,vic_u,dmg from d_dmg where replay_id=? and sec<=? and att_u is not null",
                              (rid, end // 30)))
    us = int(us) if us is not None else 1
    only = truth or "--fighters" in sys.argv
    teams = sorted({v[1] for v in unit.values() if v[1] is not None and v[1] >= 0})
    them = [t for t in teams if t != us]
    side = lambda t: "us" if t == us else "them"

    def fighter(u):
        d = D.get(unit[u][0]) if u in unit else None
        return bool(d and d[2] and not d[3] and not d[4])

    def armed(u):
        d = D.get(unit[u][0]) if u in unit else None
        return bool(d and d[2] and not (d[4] and not d[3] and not unit[u][0].endswith("com")))

    dealt_at = collections.defaultdict(float)  # (u, sec) -> damage dealt
    for s, a, v, x in dmg:
        dealt_at[(a, s)] += x

    print(f"{sys.argv[1]} ({rid}), us team {us}, them {them}, to {clock(end / 30)}")
    stat = {k: collections.Counter() for k in ("us", "them")}
    # trade and outnumbered, from deaths
    army = lambda t, s: sum(D[unit[u][0]][0] for u, p in pos.get(s, {}).items() if u in unit and unit[u][1] == t and (fighter(u) if only else armed(u)))
    for u, (d, t, bf, df, ku) in unit.items():
        if df is None or df > end or not fighter(u) or t not in teams:
            continue
        S = side(t)
        if u not in done or done[u] > df:
            stat[S]["frames"] += 1
            continue
        stat[S]["lost"] += D[d][0]
        if ku in unit and unit[ku][1] != t:
            stat["us" if S == "them" else "them"]["killed"] += D[d][0]
        s = df // 30
        here = pos.get(s) or pos.get(s - 1) or {}
        if u not in here:
            continue
        x, z, _ = here[u]
        near = collections.Counter()
        for w, (wx, wz, _) in here.items():
            if w in unit and (fighter(w) if only else armed(w)) and math.hypot(wx - x, wz - z) <= NEAR:
                near["own" if unit[w][1] == t else "foe"] += D[unit[w][0]][0]
        mine = army(t, s)
        theirs = sum(army(o, s) for o in teams if o != t)
        stat[S]["died"] += 1
        if near["foe"] > near["own"]:
            stat[S]["outnum"] += 1
            if mine > theirs:
                stat[S]["alone"] += 1
    # turned damage, unanswered damage, outranging
    for s, a, v, x in dmg:
        if v not in unit or a not in unit:
            continue
        if fighter(a) and unit[a][1] in teams:
            S = side(unit[a][1])
            stat[S]["dealt"] += x
            df = unit[v][3]
            if df is not None and s * 30 <= df <= (s + TURN) * 30 and unit[v][1] != unit[a][1]:
                stat[S]["turned"] += x
        if fighter(v) and unit[v][1] in teams and unit[a][1] != unit[v][1]:
            S = side(unit[v][1])
            stat[S]["taken"] += x
            rv, ra = D[unit[v][0]][1], D.get(unit[a][0], (0, 0))[1]
            if ra < rv:
                stat[S]["shorter"] += x
            if not any(dealt_at.get((v, s + k)) for k in (-1, 0, 1)):
                here = pos.get(s, {})
                me = here.get(v)
                reach = me and any(w in unit and unit[w][1] != unit[v][1] and (fighter(w) or not only) and math.hypot(p[0] - me[0], p[1] - me[1]) <= rv
                                   for w, p in here.items())
                stat[S]["unans_in" if reach else "unans_out"] += x
    # hurt fighters: first second under a third of health
    hurt = {}
    for s in sorted(pos):
        for u, (_, _, hp) in pos[s].items():
            if u not in hurt and hp is not None and hp < 1 / 3 and u in unit and fighter(u) and unit[u][1] in teams:
                hurt[u] = s
    for u, s in hurt.items():
        if s * 30 + HURT * 30 > end:
            continue
        S = side(unit[u][1])
        stat[S]["hurt"] += 1
        df = unit[u][3]
        if df is None or df > (s + HURT) * 30:
            stat[S]["hurt_lived"] += 1
    # fights: damage tied by time and place
    ev = []
    for s, a, v, x in dmg:
        p = pos.get(s, {}).get(v) or pos.get(s, {}).get(a)
        if p and a in unit and v in unit and unit[a][1] != unit[v][1]:
            ev.append((s, p[0], p[1], a, v, x))
    ev.sort()
    fights = []
    for e in ev:
        best = None
        for F in reversed(fights[-30:]):
            if e[0] - F["last"] <= GAP and math.hypot(e[1] - F["x"], e[2] - F["z"]) <= CELL:
                best = F
                break
        if best is None:
            best = {"t0": e[0], "last": e[0], "x": e[1], "z": e[2], "who": collections.defaultdict(dict), "dmg": collections.Counter()}
            fights.append(best)
        best["last"] = e[0]
        for w in (e[3], e[4]):
            if fighter(w):
                best["who"][side(unit[w][1])].setdefault(w, e[0])
        best["dmg"][side(unit[e[3]][1])] += e[5]
    for F in fights:
        F["lost"] = collections.Counter()
        for S, ws in F["who"].items():
            n = len(ws)
            late = sum(1 for t0 in ws.values() if t0 > F["t0"] + JOIN)
            stat[S]["joined"] += n
            stat[S]["late"] += late
            for w in ws:
                df = unit[w][3]
                if df is not None and F["t0"] * 30 <= df <= (F["last"] + GAP) * 30:
                    F["lost"][S] += D[unit[w][0]][0]

    pc = lambda a, b: f"{100 * a / b:4.0f}%" if b else "    -"
    print("\nMICRO (fighters: armed, mobile, not builders)            us      them")
    rows = [
        ("trade: their metal killed / ours lost", lambda S: f"{stat[S]['killed'] / max(1, stat[S]['lost']):5.2f}"),
        ("  metal lost (finished fighters)", lambda S: f"{stat[S]['lost']:6.0f}"),
        ("  frames lost (killed unfinished, by number)", lambda S: f"{stat[S]['frames']:6d}"),
        ("turned: damage into units that died within 15 s", lambda S: pc(stat[S]["turned"], stat[S]["dealt"])),
        ("unanswered: damage taken firing none, foe in reach", lambda S: pc(stat[S]["unans_in"], stat[S]["taken"])),
        ("unanswered: damage taken firing none, outranged", lambda S: pc(stat[S]["unans_out"], stat[S]["taken"])),
        ("outranging lost: damage taken from shorter reach", lambda S: pc(stat[S]["shorter"], stat[S]["taken"])),
        ("hurt (<1/3 hp) that lived 30 s on", lambda S: f"{stat[S]['hurt_lived']:3d}/{stat[S]['hurt']:<3d}"),
        ("deaths outnumbered where they died", lambda S: f"{stat[S]['outnum']:3d}/{stat[S]['died']:<3d}"),
        ("  of them while our whole army outweighed (alone)", lambda S: f"{stat[S]['alone']:3d}"),
        ("late: fighters joining a fight after its first 10 s", lambda S: pc(stat[S]["late"], stat[S]["joined"])),
    ]
    for name, f in rows:
        print(f"  {name:52s} {f('us'):>8s} {f('them'):>8s}")
    n = int(arg("--fights", "8"))
    print(f"\nFIGHTS, largest by metal lost (of {len(fights)}): start, place, fighters us/them (late), metal lost us/them")
    for F in sorted(fights, key=lambda F: -(F["lost"]["us"] + F["lost"]["them"]))[:n]:
        w = F["who"]
        lu = sum(1 for t0 in w["us"].values() if t0 > F["t0"] + JOIN)
        lt = sum(1 for t0 in w["them"].values() if t0 > F["t0"] + JOIN)
        print(f"  {clock(F['t0'])}-{clock(F['last'])} at {F['x']:5.0f},{F['z']:5.0f}  {len(w['us']):3d}({lu}) / {len(w['them']):3d}({lt})"
              f"  lost {F['lost']['us']:6.0f} / {F['lost']['them']:6.0f}")

    if truth:
        return
    # economy per minute
    print("\nECONOMY per minute, us | them: metal in m/s, energy in, wasted metal, metal in store, metal stall s, energy "
          "stall s, extractors, builders (bp), labs, armed metal (towers and commander in)")
    res = collections.defaultdict(list)
    for f, t, mc, ms, mp, mi, ec, es, ep, ei in db.execute(
            "select f,team,m_cur,m_sto,m_pull,m_inc,e_cur,e_sto,e_pull,e_inc from d_res where replay_id=? and f<=?", (rid, end)):
        res[(t, f // 1800)].append((mc, ms, mp, mi, ec, es, ep, ei))
    ts = collections.defaultdict(dict)
    for t, f, kv in db.execute("select team,frame,kv from d_teamstats where replay_id=? and frame<=?", (rid, end)):
        ts[t][f] = json.loads(kv)
    alive_at = lambda t, f, pick: [u for u, (d, tt, bf, df, _) in unit.items()
                                   if tt == t and bf <= f and (df is None or df > f) and pick(d)]
    mex = lambda d: "mex" in d or "moho" in d
    bld = lambda d: D.get(d, (0, 0, 0, 0, 0))[4] and not D[d][3]
    labs = {n for n, f in db.execute("select name,factory from unitdefs") if f}
    lab = lambda d: d in labs
    bp = dict(db.execute("select name,buildpower from unitdefs"))

    def waste(t, m):
        fs = sorted(ts[t])
        at = lambda f: ts[t][fs[max(0, bisect.bisect_right(fs, f) - 1)]].get("metalExcess", 0) if fs else 0
        return at((m + 1) * 1800) - at(m * 1800)

    gap = None
    for m in range(0, end // 1800 + 1):
        cells = []
        for t in [us] + them:
            r = res.get((t, m), [])
            if not r:
                cells.append(" " * 60)
                continue
            mi = sum(x[3] for x in r) / len(r)
            ei = sum(x[7] for x in r) / len(r)
            store = sum(x[0] for x in r) / len(r)
            ms = sum(1 for x in r if x[0] < 1 and x[2] > x[3])
            es = sum(1 for x in r if x[4] < max(1, x[5] / 50) and x[6] > x[7])
            f = min(end, (m + 1) * 1800)
            b = alive_at(t, f, bld)
            cells.append(f"{mi:5.1f} {ei:6.0f} {waste(t, m):5.0f} {store:5.0f} {ms:2d} {es:2d} {len(alive_at(t, f, mex)):3d}"
                         f" {len(b):3d}({sum(bp.get(unit[u][0]) or 0 for u in b):4.0f}) {len(alive_at(t, f, lab)):2d}"
                         f" {army(t, f // 30):6.0f}")
            if t == us:
                ours = mi
            elif gap is None and ours < 0.8 * mi:
                gap = m
        print(f"  {m + 1:2d}  " + " | ".join(cells))
    if gap is not None:
        print(f"\nour metal income first fell a fifth or more under theirs in minute {gap + 1}")


if __name__ == "__main__":
    main()
