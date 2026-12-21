"""tactics.py: how a player's army fights, unit by unit, from a deep-captured replay (owner, 2026-12-21: "watch the best
players play and learn micro and tactics. analyze each unit movement, group composition, reasoning").

    python -I tools/tactics.py <replay id prefix | runs/sim/<memory game>> [--fights N] [--min-metal M]

The replay's fights are found from the damage between armed units (seconds apart <= GAP, places within JOIN of the fight's
middle). For each fight and each side it prints:
  - the group: fighters by kind, their metal, and how many of those it had in the field at that second (committed share);
  - how it came: spread around its middle at the first shot, the share that fired first only 10 s after the fight began
    (late), and whether it came as one (the seconds between its first and last unit coming within reach);
  - how it fought: shots taken from out of its own reach (outranged), the damage share into its three most-hit targets
    (focus), units hurt below a third that walked out and lived (pulled back), units that fired from beyond the enemy's
    reach of them (kited);
  - what it was told: the player's orders to its fighters in the window by kind (MOVE, FIGHT, ATTACK...), per unit-minute;
  - the trade: metal killed and lost.
Then, for the whole game, the side's army in groups each minute: how many groups (units within GROUP of one another),
the largest group's share, and where the largest stood against the two starts (0 = our start, 1 = theirs).

The numbers are the replay's: unit facts from the `unitdefs` table of runs/replays_deep.db, nothing tuned.
"""
import collections
import math
import os
import sqlite3
import sys

GAP = 10        # s: damage this far apart in time is a new fight (the round of a fight in the replays: shots every 1-3 s)
JOIN = 1200     # elmos: a fight's damage within this of its middle (about two T1 ranges plus a walk of 10 s)
GROUP = 400     # elmos: two fighters this close stand in one group (a T1 range)


CMD = {"0": "STOP", "2": "REMOVE", "10": "MOVE", "15": "PATROL", "16": "FIGHT", "20": "ATTACK", "25": "GUARD", "90": "RECLAIM"}


def from_truth(deep, path):
    """A memory game (`runs/sim/<name>`) as the deep capture's tables, from its `truth.txt`: units from `born`/`done`/
    `dead`, places each second from `pos` with health from the `hit`s before it, damage from `hit`, every order of both
    sides (each side's AI is its player) from `order`, starts from the commanders' births. Unit facts from the deep
    capture's `unitdefs`, so ours and the winners' are measured by the same code"""
    db = sqlite3.connect(":memory:")
    db.execute("create table unitdefs as select * from (select 1) where 0")
    cols = [r[1] for r in deep.execute("pragma table_info(unitdefs)")]
    db.execute(f"drop table unitdefs")
    db.execute(f"create table unitdefs ({','.join(cols)})")
    db.executemany(f"insert into unitdefs values ({','.join('?' * len(cols))})", deep.execute("select * from unitdefs"))
    for t in ("d_meta(replay_id)", "d_unit(replay_id,u,def,team,done_f,died_f,killer_u)", "d_start(replay_id,team,x,z)",
              "d_pos(replay_id,f,u,x,z,hp)", "d_dmg(replay_id,sec,att_u,vic_u,dmg)", "d_cmd(replay_id,f,u,cmd,source)"):
        db.execute(f"create table {t}")
    db.execute("insert into d_meta values ('sim')")
    hp0 = {n: h for n, h in deep.execute("select name,hp from unitdefs")}
    unit, hp, pos, dmg, cmd, starts = {}, {}, [], [], [], {}
    for ln in open(path, encoding="utf-8", errors="replace"):
        p = ln.split()
        if len(p) < 4:
            continue
        k = p[0]
        if k == "born" and len(p) >= 7:
            unit[p[3]] = [p[4], int(p[2]), None, None, None]
            hp[p[3]] = hp0.get(p[4]) or 0.0
            if int(p[1]) < 0:
                starts[int(p[2])] = (float(p[5]), float(p[6]))
        elif k == "done" and p[3] in unit:
            unit[p[3]][2] = int(p[1])
        elif k == "dead" and len(p) >= 9 and p[3] in unit:
            unit[p[3]][3], unit[p[3]][4] = int(p[1]), p[8]
        elif k == "hit" and len(p) >= 6:
            hp[p[4]] = hp.get(p[4], 0.0) - float(p[5])
            dmg.append((int(p[1]) // 30, p[3], p[4], float(p[5])))
        elif k == "pos" and len(p) >= 7:
            pos.append((int(p[1]), p[3], float(p[5]), float(p[6]), hp.get(p[3], 0.0)))
        elif k == "order" and len(p) >= 6:
            cmd.append((int(p[1]), p[3], CMD.get(p[5], "BUILD" if not p[5].lstrip("-").isdigit() else p[5]), "player"))
    db.executemany("insert into d_unit values ('sim',?,?,?,?,?,?)", [(u, *v) for u, v in unit.items()])
    db.executemany("insert into d_start values ('sim',?,?,?)", [(t, *xz) for t, xz in starts.items()])
    db.executemany("insert into d_pos values ('sim',?,?,?,?,?)", pos)
    db.executemany("insert into d_dmg values ('sim',?,?,?,?)", dmg)
    db.executemany("insert into d_cmd values ('sim',?,?,?,?)", cmd)
    return db


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return
    nf = int(args[args.index("--fights") + 1]) if "--fights" in args else 12
    minm = float(args[args.index("--min-metal") + 1]) if "--min-metal" in args else 300
    db = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    if os.path.isfile(os.path.join(args[0], "g00", "truth.txt")):
        db, args[0] = from_truth(db, os.path.join(args[0], "g00", "truth.txt")), "sim"
    rid = db.execute("select replay_id from d_meta where replay_id like ?", (args[0] + "%",)).fetchone()[0]
    D = {r[0]: r for r in db.execute("select name,cost_m,hp,speed,range,armed,builder,static,air from unitdefs")}
    names = {}
    try:
        rdb = sqlite3.connect("file:runs/replays.db?mode=ro", uri=True)
        for t, n, s, side, w in rdb.execute("select team,name,skill,side,won from teams where replay_id=?", (rid,)):
            names[t] = f"{n} ({s}, {side}{', won' if w else ''})"
        mp = rdb.execute("select map,minutes from replays where id=?", (rid,)).fetchone()
    except sqlite3.Error:
        mp = None
    # (our own games, `ours-<run>`, are in the deep capture but not in replays.db: their map and length unknown here)
    mp = mp or ("?", 0)
    unit = {}
    for u, d, t, done, died, ku in db.execute(
            "select u,def,team,done_f,died_f,killer_u from d_unit where replay_id=?", (rid,)):
        unit[u] = (d, t, done, died, ku)
    fighter = lambda u: u in unit and unit[u][0] in D and D[unit[u][0]][5] and not D[unit[u][0]][6] and not D[unit[u][0]][7]
    rng = lambda u: D[unit[u][0]][4] if u in unit and unit[u][0] in D else 0
    cost = lambda u: D[unit[u][0]][1] if u in unit and unit[u][0] in D else 0
    starts = {t: (x, z) for t, x, z in db.execute("select team,x,z from d_start where replay_id=?", (rid,))}
    teams = sorted({v[1] for v in unit.values() if v[1] is not None and v[1] >= 0})
    pos = collections.defaultdict(dict)   # sec -> u -> (x, z, hp)
    for f, u, x, z, hp in db.execute("select f,u,x,z,hp from d_pos where replay_id=?", (rid,)):
        pos[f // 30][u] = (x, z, hp)
    dmg = list(db.execute("select sec,att_u,vic_u,dmg from d_dmg where replay_id=? order by sec", (rid,)))
    cmds = collections.defaultdict(list)  # u -> [(sec, cmd)]
    for f, u, cmd, src in db.execute("select f,u,cmd,source from d_cmd where replay_id=? and u is not null", (rid,)):
        if src == "player":
            cmds[u].append((f // 30, cmd.split(":")[0]))
    print(f"{rid[:20]} {mp[0]} {mp[1]:.0f} min")
    for t in teams:
        print(f"  team {t}: {names.get(t, '?')}")

    # fights: damage between fighters (either side a mobile armed non-builder), cut by GAP and JOIN
    fights = []
    for s, a, v, x in dmg:
        if not (fighter(a) or fighter(v)) or a not in unit or v not in unit or unit[a][1] == unit[v][1]:
            continue
        p = pos.get(s, {}).get(v) or pos.get(s - 1, {}).get(v)
        if not p:
            continue
        for fg in fights:
            if s - fg["end"] <= GAP and math.hypot(p[0] - fg["x"], p[1] - fg["z"]) <= JOIN:
                break
        else:
            fg = {"start": s, "end": s, "x": p[0], "z": p[1], "n": 0, "dmg": []}
            fights.append(fg)
        fg["end"] = s
        fg["n"] += 1
        fg["x"] += (p[0] - fg["x"]) / fg["n"]
        fg["z"] += (p[1] - fg["z"]) / fg["n"]
        fg["dmg"].append((s, a, v, x))
    for fg in fights:
        lost = collections.Counter()
        for u in {d[2] for d in fg["dmg"]}:
            if unit[u][3] is not None and fg["start"] * 30 <= unit[u][3] <= (fg["end"] + 2) * 30:
                lost[unit[u][1]] += cost(u)
        fg["lost"] = lost
    fights.sort(key=lambda fg: -sum(fg["lost"].values()))
    big = [fg for fg in fights if sum(fg["lost"].values()) >= minm][:nf]
    print(f"\n{len(fights)} fights, {len(big)} shown (metal lost >= {minm:.0f}), largest first\n")
    total = collections.defaultdict(collections.Counter)
    for fg in sorted(big, key=lambda fg: fg["start"]):
        s0, s1 = fg["start"], fg["end"]
        print(f"== {s0 // 60}:{s0 % 60:02d}-{s1 // 60}:{s1 % 60:02d} at ({fg['x']:.0f},{fg['z']:.0f})")
        for t in teams:
            mine = {d[1] for d in fg["dmg"] if unit[d[1]][1] == t and fighter(d[1])} | \
                   {d[2] for d in fg["dmg"] if unit[d[2]][1] == t and fighter(d[2])}
            if not mine:
                continue
            here0 = pos.get(s0, {})
            field = [u for u, p in here0.items() if fighter(u) and unit[u][1] == t]
            kinds = collections.Counter(unit[u][0] for u in mine)
            metal = sum(cost(u) for u in mine)
            fm = sum(cost(u) for u in field)
            first = {}
            for s, a, v, x in fg["dmg"]:
                if a in mine and a not in first:
                    first[a] = s
            late = sum(1 for u in mine if first.get(u, s1 + 1) - s0 > 10)
            pts = [here0[u] for u in mine if u in here0]
            if pts:
                mx, mz = sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts)
                spread = sorted(math.hypot(p[0] - mx, p[1] - mz) for p in pts)[len(pts) // 2]
            else:
                spread = 0
            arrive = sorted(first.values())
            came = (arrive[-1] - arrive[0]) if arrive else 0
            # outranged: damage into ours while no unit of ours in that fight had the hitter within its own reach
            took = gave = outr = 0.0
            into = collections.Counter()
            kited = fired = 0
            for s, a, v, x in fg["dmg"]:
                here = pos.get(s, {})
                if unit[v][1] == t and v in mine:
                    took += x
                    pa = here.get(a)
                    if pa and not any(u in here and math.hypot(here[u][0] - pa[0], here[u][1] - pa[1]) <= rng(u)
                                      for u in mine if unit[u][3] is None or unit[u][3] >= s * 30):
                        outr += x
                if a in mine:
                    gave += x
                    into[v] += x
                    pa, pv = here.get(a), here.get(v)
                    if pa and pv and fighter(v):
                        fired += 1
                        if math.hypot(pa[0] - pv[0], pa[1] - pv[1]) > rng(v):
                            kited += 1
            focus = sum(x for _, x in into.most_common(3)) / gave if gave else 0
            # pulled back: hurt below a third in the fight, walked 150+ away from the middle, alive at its end
            pulled = 0
            for u in mine:
                lowest = None
                for s in range(s0, s1 + 1):
                    p = pos.get(s, {}).get(u)
                    if p and p[2] is not None and u in unit and unit[u][0] in D and p[2] < D[unit[u][0]][2] / 3:
                        lowest = s
                        break
                if lowest is None or (unit[u][3] is not None and unit[u][3] <= (s1 + 2) * 30):
                    continue
                p0, p1 = pos.get(lowest, {}).get(u), pos.get(min(s1, lowest + 15), {}).get(u)
                if p0 and p1 and math.hypot(p1[0] - fg["x"], p1[1] - fg["z"]) - math.hypot(p0[0] - fg["x"], p0[1] - fg["z"]) > 150:
                    pulled += 1
            hurt = sum(1 for u in mine if any((pos.get(s, {}).get(u) or (0, 0, None))[2] is not None
                                              and (pos.get(s, {}).get(u) or (0, 0, 1e9))[2] < D[unit[u][0]][2] / 3
                                              for s in range(s0, s1 + 1)))
            orders = collections.Counter()
            for u in mine:
                for s, c in cmds.get(u, ()):
                    if s0 - 5 <= s <= s1:
                        orders[c] += 1
            umin = max(len(mine) * (s1 - s0 + 6) / 60, 1e-9)
            other = sum(fg["lost"][o] for o in teams if o != t)
            print(f"  team {t}: {len(mine)} fighters {metal:.0f} metal of {fm:.0f} in the field "
                  f"({metal / fm if fm else 0:.0%}), {', '.join(f'{k}x{n}' for k, n in kinds.most_common(6))}")
            print(f"     came: spread {spread:.0f}, late {late}/{len(mine)}, first-to-last shot {came}s | "
                  f"fought: outranged {outr / took if took else 0:.0%} of {took:.0f} taken, focus {focus:.0%}, "
                  f"kited {kited}/{fired} shots, pulled back {pulled}/{hurt} hurt")
            print(f"     told: {', '.join(f'{c} {n / umin:.1f}' for c, n in orders.most_common(5)) or 'nothing'} "
                  f"per unit-minute | traded: killed {other:.0f}, lost {fg['lost'][t]:.0f}")
            for k, v in (("fights", 1), ("fighters", len(mine)), ("late", late), ("taken", took), ("outr", outr),
                         ("gave", gave), ("focus3", focus * gave), ("kited", kited), ("fired", fired),
                         ("pulled", pulled), ("hurt", hurt), ("killed", other), ("lost", fg["lost"][t]),
                         ("umin", umin), ("move", orders["MOVE"]), ("fight", orders["FIGHT"]), ("attack", orders["ATTACK"])):
                total[t][k] += v
    print("\nALL SHOWN FIGHTS")
    for t in teams:
        T = total[t]
        if not T["fights"]:
            continue
        print(f"  team {t}: late {T['late'] / max(T['fighters'], 1):.0%}, outranged {T['outr'] / max(T['taken'], 1):.0%}, "
              f"focus {T['focus3'] / max(T['gave'], 1):.0%}, kited {T['kited'] / max(T['fired'], 1):.0%}, "
              f"pulled back {T['pulled']}/{T['hurt']}, MOVE {T['move'] / max(T['umin'], 1e-9):.1f} FIGHT "
              f"{T['fight'] / max(T['umin'], 1e-9):.1f} ATTACK {T['attack'] / max(T['umin'], 1e-9):.1f} per unit-minute, "
              f"trade {T['killed'] / max(T['lost'], 1):.2f}")
    # the army in groups, each minute
    print("\nGROUPS each minute: fighters, groups (within GROUP of one another), the largest's share, where it stood "
          "(0 own start .. 1 theirs)")
    end = max(pos) if pos else 0
    for t in teams:
        o = [x for x in teams if x != t]
        a, b = starts.get(t), starts.get(o[0]) if o else None
        line = []
        for m in range(1, end // 60 + 1):
            here = pos.get(m * 60, {})
            fs = [(u, p) for u, p in here.items() if fighter(u) and unit[u][1] == t and not D[unit[u][0]][8]]
            if not fs:
                continue
            parent = list(range(len(fs)))

            def root(i):
                while parent[i] != i:
                    parent[i] = parent[parent[i]]
                    i = parent[i]
                return i
            for i in range(len(fs)):
                for j in range(i + 1, len(fs)):
                    if math.hypot(fs[i][1][0] - fs[j][1][0], fs[i][1][1] - fs[j][1][1]) <= GROUP:
                        parent[root(i)] = root(j)
            g = collections.Counter(root(i) for i in range(len(fs)))
            top, n = g.most_common(1)[0]
            gx = sum(fs[i][1][0] for i in range(len(fs)) if root(i) == top) / n
            gz = sum(fs[i][1][1] for i in range(len(fs)) if root(i) == top) / n
            if a and b:
                ab = (b[0] - a[0], b[1] - a[1])
                along = ((gx - a[0]) * ab[0] + (gz - a[1]) * ab[1]) / max(ab[0] ** 2 + ab[1] ** 2, 1)
            else:
                along = float("nan")
            line.append(f"{m}:{len(fs)}/{len(g)}/{n / len(fs):.0%}@{along:.2f}")
        print(f"  team {t}: " + "  ".join(line))


if __name__ == "__main__":
    main()
