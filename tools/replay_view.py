#!/usr/bin/env python3
"""
Look at one replay in detail (tools/replaylib.py over runs/replays_deep.db).

  python tools/replay_view.py list [--format 1v1] [--map "Comet*"]       # replays with deep data
  python tools/replay_view.py build  <id> [--team 0] [--until 300]       # building by building, both teams side by side
  python tools/replay_view.py eco    <id> [--step 10] [--until 600]      # economy per step, both teams
  python tools/replay_view.py unit   <id> <u>                            # one unit's whole life
  python tools/replay_view.py fights <id>                                # fights: when, where, damage and metal lost
  python tools/replay_view.py apm    <id>                                # orders per minute, shift share
  python tools/replay_view.py off    <id> [--like "%solar%"]             # closed / turned-off spans and energy lost
  python tools/replay_view.py seen   <id> --ally 0 --at 300              # what an ally team saw at a time (s)
  python tools/replay_view.py vision <id>                                # map share in sight / radar over time
  python tools/replay_view.py ground <id> <x> <z> [--at 0]               # terrain at a point
  python tools/replay_view.py speed  <id> <unit>                         # real speed against slope
  python tools/replay_view.py chat   <id>
  python tools/replay_view.py compare <idA>:<team> <idB>:<team> [--until 300]   # two build orders side by side, with
                                                                       # each side's metal and energy income at that time
  python tools/replay_view.py sql    "<select ...>"                      # any query on the deep db
A replay id may be given by its first characters.
"""
import argparse
import sqlite3
import sys

sys.path.insert(0, __import__('os').path.dirname(__import__('os').path.abspath(__file__)))  # runs under python -I too
import replaylib as rl

SHORT = {"commander": "comm", "constructor": "con", "factory": "lab", "static": "static", "army": "army"}


def resolve(prefix):
    db = sqlite3.connect(rl.DEEP)
    ids = [r[0] for r in db.execute("SELECT replay_id FROM d_meta WHERE replay_id LIKE ?", (prefix + "%",))]
    if len(ids) != 1:
        sys.exit(f"{len(ids)} replays match {prefix!r}: {ids[:5]}")
    return ids[0]


def header(r):
    m = r.meta
    print(f"{r.id}  {m.get('map')}  {m.get('format')}  {m.get('minutes', 0):.1f} min  {m.get('file')}")
    for t in sorted(r.teams):
        print(f"  team {t}: {r.player(t)}  start {r.start.get(t)}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd")
    ap.add_argument("args", nargs="*")
    ap.add_argument("--team", type=int)
    ap.add_argument("--ally", type=int, default=0)
    ap.add_argument("--until", type=float)
    ap.add_argument("--at", type=float, default=0)
    ap.add_argument("--step", type=int, default=10)
    ap.add_argument("--like", default="%solar%")
    ap.add_argument("--format")
    ap.add_argument("--map")
    a = ap.parse_args()

    if a.cmd == "list":
        for rid in rl.find(format=a.format, map_like=a.map):
            m = rl._index().get(rid, {})
            print(rid, m.get("format"), m.get("map"), f"{m.get('minutes', 0):.1f}", [p[0] for p in m.get("players", [])])
        return
    if a.cmd == "sql":
        db = sqlite3.connect(rl.DEEP)
        cur = db.execute(a.args[0])
        print("\t".join(d[0] for d in cur.description))
        for row in cur:
            print("\t".join(str(v) for v in row))
        return

    if a.cmd == "compare":
        sides = []
        for spec in a.args[:2]:
            rid, _, team = spec.rpartition(":")
            rp = rl.Replay(resolve(rid))
            team = int(team)
            eco = {e["f"] // rl.FPS: e for e in rp.economy(team, 1)}
            sides.append((rp, team, rp.build_order(team, a.until), eco))
            print(f"{rp.id[:12]} team {team}: {rp.player(team)}  {rp.meta.get('map', '')}")
        w = 58
        print(f"\n{'time':>5} {'m+/e+':>9} {'A: unit, by, dist':<{w - 15}}| {'m+/e+':>9} B: unit, by, dist")
        rows = sorted({b["start"] // rl.FPS for _, _, bo, _ in sides for b in bo})
        at = [{}, {}]
        for i, (_, _, bo, _) in enumerate(sides):
            for b in bo:
                at[i].setdefault(b["start"] // rl.FPS, []).append(f"{b['unit']} {SHORT.get(b['by'], b['by'])} {b['dist']}")
        for sec in rows:
            cells = []
            for i, (_, _, _, eco) in enumerate(sides):
                e = eco.get(sec) or {}
                inc = f"{e.get('m_inc', 0):4.1f}/{e.get('e_inc', 0):<4.0f}" if e else " " * 9
                cells.append((inc, ", ".join(at[i].get(sec, []))))
            print(f"{sec // 60:2d}:{sec % 60:02d} {cells[0][0]:>9} {cells[0][1][:w - 16]:<{w - 15}}| {cells[1][0]:>9} {cells[1][1]}")
        return

    r = rl.Replay(resolve(a.args[0]))
    header(r)
    teams = [a.team] if a.team is not None else sorted(r.teams) or sorted({u["team"] for u in r.units.values()})

    if a.cmd == "build":
        for t in teams:
            print(f"\n== {r.player(t)}")
            print(f"{'start':>6} {'done':>6} {'unit':16s} {'by':12s} {'builder':18s} {'dist':>5} {'metal':>6}")
            for b in r.build_order(t, a.until):
                print(f"{rl.mmss(b['start']):>6} {rl.mmss(b['done']) if b['done'] else '-':>6} {b['unit']:16s} {b['by']:12s} "
                      f"{b['builder']:18s} {b['dist']:5d} {b['metal'] or 0:6.0f}" + (f"  died {rl.mmss(b['died'])}" if b["died"] else ""))
    elif a.cmd == "eco":
        rows = {t: r.economy(t, a.step) for t in teams}
        print(f"{'time':>6} " + " | ".join(f"{'m in/use/cur/waste':>22} {'e in/use/cur/waste':>26}" for _ in teams))
        n = max(len(v) for v in rows.values())
        for i in range(n):
            line, f = [], None
            for t in teams:
                if i < len(rows[t]):
                    e = rows[t][i]
                    f = e["f"]
                    line.append(f"{e['m_inc']:5.1f}/{e['m_exp']:5.1f}/{e['m_cur']:5.0f}/{e['m_waste']:4.1f}"
                                f"{'S' if e['m_stall'] else ' '} {e['e_inc']:6.0f}/{e['e_exp']:6.0f}/{e['e_cur']:6.0f}/{e['e_waste']:5.0f}"
                                f"{'S' if e['e_stall'] else ' '}")
            if a.until and f and f > a.until * rl.FPS:
                break
            print(f"{rl.mmss(f or 0):>6} " + " | ".join(line))
    elif a.cmd == "unit":
        uid = int(a.args[1])
        if uid not in r.units:
            # a demo played back numbers units its own way: the AI's live id (in the infolog) is not the capture's
            near = sorted(r.units.values(), key=lambda x: (x["team"], x["born_f"] or 0))[:12]
            sys.exit(f"unit {uid} is not in {r.id} (playback renumbers units; the infolog's live ids differ). "
                     f"First units: " + ", ".join(f"{x['def']}#{k} t{x['team']}" for k, x in
                                                   ((k, r.units[k]) for k in r.units) if x in near))
        u = r.unit(uid)
        print(f"\n{u['def']}#{a.args[1]} team {u['team']} ({u['kind']}) born {rl.mmss(u['born_f'])} at ({u['x']},{u['z']}) "
              f"done {rl.mmss(u['done_f']) if u['done_f'] else '-'} died {rl.mmss(u['died_f']) if u['died_f'] else '-'}"
              + (f" by {r.label(u['killer_u'])} ({u['weapon']})" if u["killer_u"] is not None else ""))
        if u["builder_u"] is not None:
            print(f"built by {r.label(u['builder_u'])}")
        print("\norders:")
        for c in u["cmds"]:
            print(f"  {rl.mmss(c['f'])} {c['cmd']}({c['params']}) opts={c['opts']}{' shift' if (c['opts'] or 0) & 32 else ''} [{c['source']}]")
        print("\nqueue changes:")
        for q in u["queue"]:
            print(f"  {rl.mmss(q['f'])} {q['queue'] or '(empty)'}")
        print("\nstates:")
        for s in u["states"]:
            print(f"  {rl.mmss(s['f'])} fire={s['fire']} move={s['move']} active={s['active']} armored={s['armored']} "
                  f"stunned={s['stunned']} cloaked={s['cloaked']} target={s['target']} building={s['building_u']} "
                  f"exp={s['exp']} m+{s['mm']}/-{s['mu']} e+{s['em']}/-{s['eu']} {s['rp'] or ''}")
        print("\npath (every 10 s):")
        for p in u["path"][::10]:
            g = r.ground(p["x"], p["z"], p["f"]) or {}
            print(f"  {rl.mmss(p['f'])} ({p['x']},{p['z']}) y={p['y']} hp={p['hp_abs']} ({p['hp']:.0%}) "
                  f"v={((p['vx'] or 0) ** 2 + (p['vz'] or 0) ** 2) ** 0.5:.0f} slope={g.get('slope', 0):.2f} {g.get('type', '')}")
        print("\ndealt:", [(r.label(d["vic_u"]), d["weapon"], round(d["dmg"])) for d in u["dealt"][:10]])
        print("taken:", [(r.label(d["att_u"]) if d["att_u"] is not None else "-", d["weapon"], round(d["dmg"])) for d in u["taken"][:10]])
        print("shots:", [(s["weapon"], s["n"]) for s in u["shots"]])
        print("built:", [(b["def"], rl.mmss(b["born_f"])) for b in u["built"]])
    elif a.cmd == "fights":
        print(f"\n{'from':>6} {'to':>6} {'where':>12} {'units':>5}  damage by team   metal lost by team")
        for fi in r.fights():
            print(f"{rl.mmss(fi['start'] * rl.FPS):>6} {rl.mmss(fi['end'] * rl.FPS):>6} {str((fi['x'], fi['z'])):>12} "
                  f"{fi['units']:5d}  {fi['dmg']}  {fi['lost']}")
    elif a.cmd == "apm":
        for t, mins in r.apm().items():
            print(f"\n{r.player(t) if t in r.teams else 'team ' + str(t)}  shift share {r.shift_share(t):.0%}")
            for m, src in mins.items():
                print(f"  min {m:2d}: {src}")
    elif a.cmd == "off":
        for o in r.off_periods(a.like):
            print(f"{r.label(o['u']):20s} off {rl.mmss(o['off'])} on {rl.mmss(o['on']) if o['on'] else '-'}  energy lost ~{o['lost_e']}")
    elif a.cmd == "seen":
        for s in r.seen(a.ally, int(a.at * rl.FPS)):
            print(f"{s['unit']:16s} #{s['u']:<5d} ({s['x']},{s['z']}) hp {s['hp']:.0%} {'sight' if s['sight'] else ''} {'radar' if s['radar'] else ''}")
    elif a.cmd == "vision":
        allies = sorted({t["ally"] for t in r.teams.values()}) or [0, 1]
        for al in allies:
            print(f"\nally {al}:")
            for v in r.vision_share(al):
                print(f"  {rl.mmss(v['f'])} sight {v['sight']:.0%} radar {v['radar']:.0%}")
    elif a.cmd == "ground":
        print(r.ground(float(a.args[1]), float(a.args[2]), int(a.at * rl.FPS)))
    elif a.cmd == "speed":
        s = r.speed_vs_ground(a.args[1])
        print(f"{s['unit']}: top speed {s['top']}")
        for b in s["bins"]:
            print(f"  slope {b['slope']:.3f}: {b['speed']:.1f} elmos/s ({b['n']} samples)")
    elif a.cmd == "chat":
        for c in r.chat():
            print(f"{rl.mmss(c['f'])} [{c['player']}] {c['text']}")
    else:
        sys.exit(f"unknown command {a.cmd}")


if __name__ == "__main__":
    main()
