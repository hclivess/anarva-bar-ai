#!/usr/bin/env python3
"""
One of our games: the truth (its deep capture, `replay_deep.py capture`, id ours-<run>) joined with what Anarva logged it
knew and decided (runs/<run>/g00/infolog.txt). The replay shows what happened, the log what the bot believed: our bugs
live between the two (smk369: a Grunt out of sight killed two extractors and was no target for 22 s).

  python tools/game_view.py blind    <run> [--team 0]              # each of our losses: was its killer seen, heard, targeted?
  python tools/game_view.py timeline <run> --from 180 --to 240      # truth events and our decisions, frame by frame
  python tools/game_view.py capture  <run>                          # capture the run's demo into the deep db first
  python tools/game_view.py fights   <run>                          # each attack: the fight model's forecast against the truth

The deep capture's frames and the log's frames are the same game frames (one demo, one engine).
"""
import argparse
import glob
import os
import re
import subprocess
import sys
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import replaylib as rl  # noqa: E402

LINE = re.compile(r"\[f=(-?\d+)\] Skirmish AI <[^>]*>: \[(ANV-[A-Z]+)\] ?(.*)")


def log_lines(run):
    out = []
    for path in sorted(glob.glob(os.path.join(rl.ROOT, "runs", run, "g*", "infolog.txt")))[:1]:
        for ln in open(path, encoding="utf-8", errors="replace"):
            m = LINE.search(ln)
            if m:
                out.append((int(m.group(1)), m.group(2), m.group(3).rstrip()))
    return out


def ally_of(r, team):
    return r.teams.get(team, {}).get("ally", team)


def seen_bits(r, uid_u, ally, f0, f1):
    """Per position sample of unit u in [f0, f1]: (f, sight, radar) as the ally team had it."""
    rows = r.db.execute("SELECT f, los FROM d_pos WHERE replay_id=? AND u=? AND f BETWEEN ? AND ? ORDER BY f",
                        (r.id, uid_u, f0, f1)).fetchall()
    return [(f, bool((los >> (2 * ally)) & 1), bool((los >> (2 * ally)) & 2)) for f, los in rows]


def cmd_blind(a):
    r = rl.Replay("ours-" + a.run)
    logs = log_lines(a.run)
    ally = ally_of(r, a.team)
    by_uid = {d["uid"]: u for u, d in r.units.items() if d.get("uid") is not None}
    print(f"{r.id}: our losses to the enemy, team {a.team}")
    print(f"{'died':>6} {'unit':12s} {'killer':14s} {'hit from':>8} {'in sight':>8} {'radar':>6} {'heard':>6} {'op on it':>9}  log about the killer")
    for u, d in sorted(r.units.items(), key=lambda kv: kv[1]["died_f"] or 0):
        if d["team"] != a.team or not d["died_f"] or d.get("killer_team") in (None, a.team) or d.get("killer_u") is None:
            continue
        k = d["killer_u"]
        kd = r.units.get(k, {})
        kuid = kd.get("uid")
        first = r.db.execute("SELECT MIN(sec) FROM d_dmg WHERE replay_id=? AND vic_u=? AND att_u=?", (r.id, u, k)).fetchone()[0]
        f_hit = (first * rl.FPS) if first is not None else d["died_f"]
        bits = seen_bits(r, k, ally, f_hit - rl.FPS, d["died_f"])
        sight = sum(1 for b in bits if b[1]) / max(1, len(bits))
        radar = sum(1 for b in bits if b[2]) / max(1, len(bits))
        heard = next((f for f, tag, txt in logs if tag == "ANV-HEARD" and " new " + str(kd.get("def")) in txt
                      and f_hit - rl.FPS <= f <= d["died_f"]), None)
        op = next((f for f, tag, txt in logs if tag == "ANV-CMD" and f >= f_hit - rl.FPS
                   and (f"op enemy {kuid} " in txt or f"op enemy {kuid}:" in txt)), None)
        about = [f"{rl.mmss(f)} {txt[:90]}" for f, tag, txt in logs
                 if tag == "ANV-CMD" and kuid is not None and re.search(rf"enemy {kuid}\b", txt) and f_hit - rl.FPS <= f <= d["died_f"]]
        print(f"{rl.mmss(d['died_f']):>6} {d['def']:12s} {str(kd.get('def')) + '#' + str(kuid):14s} {rl.mmss(f_hit):>8} "
              f"{sight:8.0%} {radar:6.0%} {rl.mmss(heard) if heard else '-':>6} {rl.mmss(op) if op else '-':>9}  "
              + (" | ".join(about[:2]) if about else ""))


def cmd_timeline(a):
    r = rl.Replay("ours-" + a.run)
    f0, f1 = int(a.frm * rl.FPS), int(a.to * rl.FPS)
    ev = []
    for u, d in r.units.items():
        if d["born_f"] and f0 <= d["born_f"] <= f1 and r.kind(u) != "static" or (d["born_f"] and f0 <= d["born_f"] <= f1 and d["team"] == a.team):
            ev.append((d["born_f"], "truth", f"team {d['team']} {d['def']}#{d.get('uid')} started at ({d['x']},{d['z']})"))
        if d["died_f"] and f0 <= d["died_f"] <= f1:
            kd = r.units.get(d.get("killer_u"), {})
            ev.append((d["died_f"], "truth", f"team {d['team']} {d['def']}#{d.get('uid')} died"
                       + (f" to {kd.get('def')}#{kd.get('uid')}" if kd else "")))
    for sec, att, vic, w, dmg in r.db.execute("SELECT sec, att_u, vic_u, weapon, SUM(dmg) FROM d_dmg WHERE replay_id=? AND sec BETWEEN ? AND ? "
                                              "GROUP BY sec, att_u, vic_u", (r.id, f0 // rl.FPS, f1 // rl.FPS)):
        vd, ad = r.units.get(vic, {}), r.units.get(att, {})
        # both ways: what we took and what we dealt (rs218 8:13-8:22: three Sentries died to Leveler #27037 and the
        # timeline could not say whether they ever hit it)
        if vd.get("team") == a.team:
            ev.append((sec * rl.FPS, "truth", f"hit: {vd.get('def')}#{vd.get('uid')} took {dmg:.0f} from {ad.get('def')}#{ad.get('uid')}"))
        elif ad.get("team") == a.team:
            ev.append((sec * rl.FPS, "truth", f"dealt: {ad.get('def')}#{ad.get('uid')} hit {vd.get('def')}#{vd.get('uid')} for {dmg:.0f}"))
    keep = set(a.tags.split(","))
    for f, tag, txt in log_lines(a.run):
        if f0 <= f <= f1 and tag in keep:
            ev.append((f, tag, txt[:180]))
    for f, src, txt in sorted(ev, key=lambda e: (e[0], e[1] != "truth")):
        print(f"{rl.mmss(f):>6} f={f:<6d} {src:10s} {txt}")


ARMY = re.compile(r"f=(\d+) (attack|defend|retreat|intercept|raid|hunt)( kept)? \((-?\d+),(-?\d+)\) n=(\d+).*?\[(?:\w+#-?\d+ )?com=(\d)(?: search=-?\d+)?(?: case=\w+)? taken=(-?\d+) "
                  r"killed=(-?\d+) loss=(-?\d+) home_lost=(-?\d+)(?: [a-z_]+=[-\d./]+)*? army_m=(\d+) keep=([\d.]+)")


def cmd_fights(a):
    """Each attack (a run of `[ANV-ARMY] ... attack` ticks) with what the army decision forecast at its start - the loss to
    our army, their army killed, the buildings taken - against the truth over the same frames (until the next non-attack
    tick): our fighters' metal lost, their fighters' and buildings' metal killed by us. The fight model's check, as
    sim_check is the economy's: a forecast that keeps missing one way is the model's error, not the game's luck."""
    r = rl.Replay("ours-" + a.run)
    cost = {n: c for n, c in r.db.execute("SELECT name, cost_m FROM unitdefs")}
    armed = {n for n, x, st in r.db.execute("SELECT name, armed, static FROM unitdefs") if x and not st}
    ticks = []
    for f, tag, txt in log_lines(a.run):
        if tag != "ANV-ARMY":
            continue
        m = re.match(r"f=(\d+) (\w+)", txt)
        if not m:
            continue
        w = re.search(r" t=(\d+) ", txt)
        ticks.append((f, m.group(2), ARMY.search(txt), int(w.group(1)) if w else 0))
    eps, cur = [], None
    for f, mode, m, walk in ticks:
        if mode == "attack" and m:
            if cur is None:
                cur = {"f0": f, "m": m, "targets": set(), "walk": walk}
            cur["targets"].add((int(m.group(4)), int(m.group(5))))
            cur["f1"] = f
        elif cur is not None:
            cur["f1"] = f
            eps.append(cur)
            cur = None
    if cur is not None:
        eps.append(cur)
    print(f"{r.id}: attacks, forecast at the start against the truth to the next non-attack tick (metal)")
    print(f"{'from':>6} {'to':>6} {'tgts':>4} {'army':>5} {'keep':>5} {'left':>4} | {'loss':>5} {'killed':>6} {'taken':>6} | "
          f"{'lost':>5} {'k_army':>6} {'k_bldg':>6} {'after':>5}  exchange")
    tot = [0.0] * 7
    for k, e in enumerate(eps):
        # the way out: the army walks back as long as it walked in (the decision's own `t=`), until the next attack begins;
        # our fighters lost then die to the same fight (rs236 9:40-10:01: five Centurions to a Twin Guard after the attack
        # tick turned to defend, uncounted in `lost`)
        out_to = e["f1"] + e["walk"] * 30
        if k + 1 < len(eps):
            out_to = min(out_to, eps[k + 1]["f0"])
        after = sum(cost.get(d["def"], 0.0) or 0.0 for d in r.units.values()
                    if d["died_f"] and e["f1"] < d["died_f"] <= out_to and d["team"] == a.team and d["def"] in armed
                    and d.get("killer_team") not in (None, a.team))
        m = e["m"]
        lost = k_army = k_bldg = 0.0
        for u, d in r.units.items():
            if not d["died_f"] or not e["f0"] <= d["died_f"] <= e["f1"]:
                continue
            c = cost.get(d["def"], 0.0) or 0.0
            if d["team"] == a.team and d["def"] in armed and d.get("killer_team") not in (None, a.team):
                lost += c
            elif d["team"] != a.team and d.get("killer_team") == a.team:
                if d["def"] in armed:
                    k_army += c
                else:
                    k_bldg += c
        fc = [float(m.group(10)), float(m.group(9)), float(m.group(8))]
        for i, v in enumerate(fc + [lost, k_army, k_bldg, after]):
            tot[i] += v
        print(f"{rl.mmss(e['f0']):>6} {rl.mmss(e['f1']):>6} {len(e['targets']):>4} {m.group(12):>5} {m.group(13):>5} {int(m.group(6)) * float(m.group(13)) ** 0.5:4.1f} | "
              f"{fc[0]:5.0f} {fc[1]:6.0f} {fc[2]:6.0f} | {lost:5.0f} {k_army:6.0f} {k_bldg:6.0f} {after:5.0f}  "
              f"{(k_army + k_bldg) / max(lost + after, 1.0):.2f}")
    print(f"{'all':>6} {'':>6} {len(eps):>4} {'':>5} {'':>5} {'':>4} | {tot[0]:5.0f} {tot[1]:6.0f} {tot[2]:6.0f} | "
          f"{tot[3]:5.0f} {tot[4]:6.0f} {tot[5]:6.0f} {tot[6]:5.0f}  {(tot[4] + tot[5]) / max(tot[3] + tot[6], 1.0):.2f}")
    print("(the forecast counts the commander's buildings as taken when the target is the commander; metal only;")
    print(" left = units the square law leaves, n x sqrt(keep): under 1 the fight is not taken since rs218;")
    print(" after = our fighters lost on the way out, as long as the way in (`t=`); exchange counts them)")


def cmd_capture(a):
    demos = sorted(glob.glob(os.path.join(rl.ROOT, "runs", a.run, "g*", "demos", "*.sdfz")))
    if not demos or os.path.getsize(demos[0]) == 0:
        sys.exit(f"no demo with data in runs/{a.run} (games stopped by taskkill wrote 0-byte demos)")
    subprocess.run([sys.executable, os.path.join(HERE, "replay_deep.py"), "capture", demos[0]], check=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["blind", "timeline", "capture", "fights"])
    ap.add_argument("run")
    ap.add_argument("--team", type=int, default=0)
    ap.add_argument("--from", dest="frm", type=float, default=0)
    ap.add_argument("--to", type=float, default=600)
    ap.add_argument("--tags", default="ANV-CMD,ANV-HEARD,ANV-FIGHT,ANV-DEAD,ANV-PICKET")
    a = ap.parse_args()
    # a path reads as its run's name; a run never captured is an error, not an empty answer (`timeline runs/rs245`
    # printed nothing at all and read as "no events")
    a.run = os.path.basename(os.path.normpath(a.run))
    if a.cmd != "capture":
        import sqlite3
        n = sqlite3.connect(rl.DEEP).execute("SELECT COUNT(*) FROM d_unit WHERE replay_id=?", ("ours-" + a.run,)).fetchone()[0]
        if not n:
            sys.exit(f"ours-{a.run} is not in the deep capture: python tools/game_view.py capture {a.run}")
    {"blind": cmd_blind, "timeline": cmd_timeline, "capture": cmd_capture, "fights": cmd_fights}[a.cmd](a)


if __name__ == "__main__":
    main()
