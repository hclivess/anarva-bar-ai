"""The night's custom games as a suite: every human player's recorded orders given again in the real engine, against our
AI on the teams it held (owner, 2026-12-20: Anarvā is to win every custom game played the night of 2026-12-19).

    python -I tools/night_suite.py build [--set night1219]          # captures, orders, recorded results -> games.json
    python -I tools/night_suite.py play  [--set night1219] [--only 4,7] [--minutes M] [--wall W] [--tag t]
    python -I tools/night_suite.py report [--set night1219] [--only 4]  # the last play of each game, read again

`build`, for each demo of the set: deep-captures it once (`replay_deep.py capture`, id n1219_g<N> unless an earlier
capture of the same demo exists), writes every recorded opponent team's orders with recorded_foe.py into
runs/<set>/g<N>/foe_t<team>/orders.txt, and the recorded game's teams, players and result into runs/<set>/games.json.
The result is the demo's own (its winning allyteam and game time) when the game ended in a game over; a demo closed
without one (the host left) is read from the capture: the allyteam that lost every commander lost, else the game is
`open` with each allyteam's metal income and army value at the end, so no result is guessed.

`play`, one game at a time (CLAUDE.md: one game at a time): tools/puppet.py with every recorded opponent team's orders
(`--them T:orders`) and our installed AI on the teams it held (`--us`), each on its recorded allyteam and start. The
recorded game's length plus a margin is the cap (`--minutes` overrides). An opponent that was an AI in the record and
whose orders the capture doesn't hold plays live instead (game 1: BARb). Each game is written to
runs/<set>/g<N>/play[_<tag>]/ and its line printed as it ends:
  won/lost/open and when, the recorded result beside it;
  our metal income against theirs, summed per side, mean and at the end (ours: our AI's `[ANV-SIM] make=`, since the
  harness runs as the recorded player and reads no enemy team's resources; theirs: the harness' `m_inc`);
  where our AI got stuck: `[ANV-NOWORK]` and `no decision left` lines per team of ours;
  the puppet's given and lost orders (a lost order: its unit was never made here, the game went another way).
"""
import argparse
import gzip
import json
import os
import re
import sqlite3
import struct
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
DEMOS = r"C:\Hry\Beyond-All-Reason\data\demos"
DEEP = os.path.join(ROOT, "runs", "replays_deep.db")

# The set: the night's demos in play order, with an earlier capture of the same demo where one was made
SETS = {
    "night1219": [
        (1, "2026-12-19_20-36-47-601_Bismuth Valley v2.4.1_2026.09.03.sdfz", None),
        (2, "2026-12-19_21-22-30-231_Comet Catcher Remake 1.8_2026.09.03.sdfz", None),
        (3, "2026-12-19_21-54-16-674_Comet Catcher Remake 1.8_2026.09.03.sdfz", "vritra1"),
        (4, "2026-12-19_22-17-03-541_Comet Catcher Remake 1.8_2026.09.03.sdfz", None),
        (5, "2026-12-19_22-37-48-609_Comet Catcher Remake 1.8_2026.09.03.sdfz", None),
        (6, "2026-12-19_23-04-35-987_All That Glitters Extended v1.0.2_2026.09.03.sdfz", None),
        (7, "2026-12-19_23-43-37-670_Comet Catcher Remake 1.8_2026.09.03.sdfz", None),
        (8, "2026-12-20_00-06-33-780_Comet Catcher Remake 1.8_2026.09.03.sdfz", "yomi1"),
        (9, "2026-12-20_00-18-55-923_Comet Catcher Remake 1.8_2026.09.03.sdfz", "liduric1"),
        (10, "2026-12-20_00-44-12-366_Comet Catcher Remake 1.8_2026.09.03.sdfz", "justdvl1"),
    ],
}


def demo_header(path):
    """The demo's script and its own record of the end: (script text, winning allyteams, game seconds). Recoil's
    DemoFileHeader: the winners follow the demo stream, and gameTime is 0 when the game never reached a game over"""
    b = gzip.open(path).read()
    hs, = struct.unpack_from("<i", b, 20)
    f = struct.unpack_from("<12i", b, 16 + 8 + 256 + 16 + 8)
    ss, ds, gt, wats = f[0], f[1], f[2], f[11]
    return b[hs:hs + ss].decode("latin1"), list(b[hs + ss + ds:hs + ss + ds + wats]), gt


def sections(text, kind):
    """`[team3] { a=b; }` -> {3: {a: b}}; an [ai] section's nested [options] is read apart"""
    out = {}
    for m in re.finditer(r"\[%s(\d+)\]\s*\{((?:[^{}]|\{[^{}]*\})*)\}" % kind, text):
        body = re.sub(r"\[options\]\s*\{([^{}]*)\}", lambda o: o.group(1), m.group(2))
        out[int(m.group(1))] = dict(re.findall(r"(\w+)=([^;{}]*);", body))
    return out


def teams_of(text):
    """Every team of the recorded game: its allyteam, who held it (a playing player, or an AI and its profile)"""
    teams, players, ais = sections(text, "team"), sections(text, "player"), sections(text, "ai")
    out = {}
    for t, d in sorted(teams.items()):
        who = [p["name"] for p in players.values() if p.get("spectator") == "0" and p.get("team") == str(t)]
        ai = [x for x in ais.values() if x.get("team") == str(t)]
        e = {"team": t, "ally": int(d["allyteam"])}
        if who:
            e.update(kind="human", player=who[0])
        elif ai:
            e.update(kind="ai", player=ai[0].get("shortname"), profile=ai[0].get("profile"))
        else:
            e.update(kind="none")
        out[t] = e
    return out


def recorded_result(db, rid, teams, winners, game_s):
    """The recorded game's end. The demo's winners when it has them; else the capture: an allyteam all of whose
    commanders died lost, at the last of those deaths"""
    end = db.execute("select max(f) from d_res where replay_id=?", (rid,)).fetchone()[0] or 0
    inc = {}
    for t, m in db.execute("select team, avg(m_inc) from d_res where replay_id=? group by team", (rid,)):
        if t in teams:
            a = teams[t]["ally"]
            inc[a] = inc.get(a, 0) + (m or 0)
    res = {"end_minute": round(end / 1800, 1), "mean_m_inc_by_ally": {str(a): round(v, 1) for a, v in sorted(inc.items())}}
    if winners:
        return dict(res, winner_ally=winners[0], minute=round(game_s / 60, 1), source="demo game over")
    coms = db.execute("select team, died_f from d_unit where replay_id=? and def like '%com'", (rid,)).fetchall()
    dead = {}
    for a in {e["ally"] for e in teams.values() if e["kind"] != "none"}:
        mine = [d for t, d in coms if t in teams and teams[t]["ally"] == a]
        dead[a] = max(mine) if mine and all(d is not None for d in mine) else None
    lost = [a for a, d in dead.items() if d is not None]
    if len(lost) == len(dead) - 1:
        win = next(a for a, d in dead.items() if d is None)
        return dict(res, winner_ally=win, minute=round(max(dead[a] for a in lost) / 1800, 1),
                    source="capture: every commander of the other side died; the demo has no game over")
    # no game over in the record: each side's standing at the end, for the reader, never a guessed winner
    army = {}
    for t, v in db.execute("select u.team, sum(d.cost_m) from d_unit u join unitdefs d on d.name=u.def where u.replay_id=? "
                           "and (u.died_f is null) and d.static=0 and d.armed=1 group by u.team", (rid,)):
        if t in teams:
            a = teams[t]["ally"]
            army[a] = army.get(a, 0) + (v or 0)
    alive = {str(a): sum(1 for t, d in coms if t in teams and teams[t]["ally"] == a and d is None) for a in dead}
    return dict(res, winner_ally=None, minute=None, source="open: the demo ends without a game over",
                army_m_at_end_by_ally={str(a): round(v) for a, v in sorted(army.items())}, commanders_alive_by_ally=alive)


def build(a):
    out_root = os.path.join(ROOT, "runs", a.set)
    db = sqlite3.connect(DEEP)
    games = []
    for n, demo, rid in SETS[a.set]:
        if a.only and n not in a.only:
            continue
        path = os.path.join(DEMOS, demo)
        rid = rid or f"n1219_g{n}"
        row = db.execute("select status from d_meta where replay_id=?", (rid,)).fetchone()
        if not row or row[0] != "done":
            print(f"g{n}: capturing {demo} as {rid}", flush=True)
            subprocess.run([sys.executable, "-I", os.path.join(HERE, "replay_deep.py"), "capture", path, "--id", rid,
                            "--minutes", "60"], check=True)
        text, winners, game_s = demo_header(path)
        teams = teams_of(text)
        ours = [t for t, e in teams.items() if e["kind"] == "ai" and e["player"] == "Anarva"]
        ours_ally = {teams[t]["ally"] for t in ours}
        coms = dict(db.execute("select team, def from d_unit where replay_id=? and def like '%com' order by born_f desc", (rid,)).fetchall())
        for t, e in teams.items():
            e["commander"] = coms.get(t)
        g = {"n": n, "demo": demo, "capture": rid, "map": re.search(r"mapname=([^;]*);", text).group(1),
             "format": "v".join(str(sum(1 for e in teams.values() if e["ally"] == x and e["kind"] != "none"))
                                for x in sorted({e["ally"] for e in teams.values()})),
             "ours": ours, "teams": list(teams.values())}
        for t, e in teams.items():
            if t in ours or e["kind"] == "none":
                continue
            d = os.path.join(out_root, f"g{n}", f"foe_t{t}")
            r = subprocess.run([sys.executable, "-I", os.path.join(HERE, "recorded_foe.py"), rid, str(t), d],
                               capture_output=True, text=True)
            print(f"g{n} t{t}: {(r.stdout or r.stderr).strip().splitlines()[-1] if (r.stdout or r.stderr) else r.returncode}", flush=True)
            orders = os.path.join(d, "orders.txt")
            nlines = sum(1 for _ in open(orders)) - 1 if os.path.exists(orders) else 0
            e["orders"] = os.path.relpath(orders, ROOT).replace("\\", "/") if nlines > 0 else None
            e["order_lines"] = nlines
        res = recorded_result(db, rid, teams, winners, game_s)
        if res.get("winner_ally") is not None:
            res["anarva"] = "won" if res["winner_ally"] in ours_ally else "lost"
        g["result"] = res
        games.append(g)
        print(f"g{n} {g['map']} {g['format']}: {res}", flush=True)
    path = os.path.join(out_root, "games.json")
    old = json.load(open(path)) if os.path.exists(path) else {"games": []}
    keep = {g["n"]: g for g in old["games"]}
    keep.update({g["n"]: g for g in games})
    os.makedirs(out_root, exist_ok=True)
    json.dump({"set": a.set, "games": [keep[k] for k in sorted(keep)]}, open(path, "w"), indent=1)
    print(f"-> {path}")


LOG = re.compile(r"\[f=(-?\d+)\] (.*)")


def read_game(out, g):
    """One played game's line: result, incomes, where our AI got stuck, the puppet's counts"""
    path = os.path.join(out, "infolog.txt")
    if not os.path.exists(path):
        return {"error": "no infolog"}
    ally = {e["team"]: e["ally"] for e in g["teams"]}
    ours = set(g["ours"])
    ours_ally = {ally[t] for t in ours}
    inc, last, nowork, nodec = {}, {}, {t: 0 for t in ours}, {t: 0 for t in ours}
    result, frame, puppet, dead = None, 0, "", {}
    for ln in open(path, encoding="utf-8", errors="replace"):
        m = LOG.search(ln)
        if not m:
            continue
        f, msg = int(m.group(1)), m.group(2)
        frame = max(frame, f)
        if "[ANV-SIM] f=" in msg:
            # our income as our AI measured it (`make=` metal/s): the harness runs as the recorded player, and a
            # playing player reads no enemy team's resources (its `m_inc` for our teams is 0)
            t, mk = re.search(r"@t(\d+)", msg), re.search(r" make=(-?[\d.]+)/", msg)
            t = int(t.group(1)) if t else (next(iter(ours)) if len(ours) == 1 else None)
            if t in ours and mk:
                inc.setdefault(t, []).append(float(mk.group(1)))
                last[t] = float(mk.group(1))
        elif "[ANV-NOWORK]" in msg or "no decision left" in msg:
            t = re.search(r"@t(\d+)", msg)
            # a lone AI's lines carry no `@t`
            t = int(t.group(1)) if t else (next(iter(ours)) if len(ours) == 1 else None)
            if t in nowork:
                (nowork if "[ANV-NOWORK]" in msg else nodec)[t] += 1
        elif "[HARNESS] stats" in msg:
            tm, mi = re.search(r" team=(\d+)", msg), re.search(r" m_inc=([\d.]+)", msg)
            t = int(tm.group(1)) if tm else None
            if mi and t in ally and t not in ours:
                inc.setdefault(t, []).append(float(mi.group(1)))
                last[t] = float(mi.group(1))
            if t is not None and " dead=true" in msg and t not in dead:
                dead[t] = f
        elif "[HARNESS] RESULT" in msg:
            result = msg.split("RESULT", 1)[1].strip()
        elif msg.startswith("[PUPPET] f="):
            puppet = msg[len("[PUPPET] "):]
    by = lambda d, side: sum(v for t, v in d.items() if (ally[t] in ours_ally) == side)
    mean = {t: sum(v) / len(v) for t, v in inc.items() if v}
    if result and result.startswith("winners="):
        w = {int(x) for x in result[8:].split(",") if x.strip().isdigit()}
        verdict = "won" if w & ours_ally else "lost" if w else "draw"
    else:
        verdict = "open (" + (result or "no RESULT: still running or killed") + ")"
    return {"verdict": verdict, "minute": round(frame / 1800, 1), "result_line": result,
            "our_m_inc_mean": round(by(mean, True), 1), "their_m_inc_mean": round(by(mean, False), 1),
            "our_m_inc_end": round(by(last, True), 1), "their_m_inc_end": round(by(last, False), 1),
            "nowork": nowork, "no_decision_left": nodec, "dead_teams": dead, "puppet": puppet}


def line(g, r):
    rec = g["result"]
    was = f"record: {rec.get('anarva', 'open')}" + (f" {rec['minute']}m" if rec.get("minute") else "")
    if "error" in r:
        return f"g{g['n']} {g['map']} {g['format']}: {r['error']} ({was})"
    stuck = " ".join(f"t{t}:nowork={r['nowork'][t]},nodec={r['no_decision_left'][t]}" for t in sorted(r["nowork"]))
    return (f"g{g['n']} {g['map']} {g['format']}: {r['verdict']} at {r['minute']}m ({was}) | metal income ours/theirs "
            f"mean {r['our_m_inc_mean']}/{r['their_m_inc_mean']} end {r['our_m_inc_end']}/{r['their_m_inc_end']} | "
            f"stuck {stuck} | puppet {r['puppet']}")


def games_of(a):
    path = os.path.join(ROOT, "runs", a.set, "games.json")
    if not os.path.exists(path):
        sys.exit(f"no {path}: run `night_suite.py build` first")
    return [g for g in json.load(open(path))["games"] if not a.only or g["n"] in a.only]


def play(a):
    for g in games_of(a):
        out = os.path.join(ROOT, "runs", a.set, f"g{g['n']}", "play" + (f"_{a.tag}" if a.tag else ""))
        them = [e for e in g["teams"] if e["team"] not in g["ours"] and e.get("orders")]
        live = [e for e in g["teams"] if e["team"] not in g["ours"] and e["kind"] == "ai" and not e.get("orders")]
        if not them:
            print(f"g{g['n']}: no recorded orders of any opponent team: not puppeted" +
                  (f" (its opponent was {live[0]['player']} {live[0].get('profile')}: play it with run_match.py)" if live else ""),
                  flush=True)
            continue
        minutes = a.minutes or (g["result"].get("minute") or g["result"]["end_minute"]) + 10
        cmd = [sys.executable, "-I", os.path.join(HERE, "puppet.py"), out, "--replay", g["capture"],
               "--demo", os.path.join(DEMOS, g["demo"]), "--minutes", str(minutes),
               "--us", ",".join(str(t) for t in g["ours"]), "--ai", a.ai]
        for e in them:
            cmd += ["--them", f"{e['team']}:{os.path.join(ROOT, e['orders'])}"]
        if a.wall:
            cmd += ["--wall", str(a.wall)]
        t0 = time.time()
        print(f"g{g['n']}: playing to {minutes:.0f} game minutes -> {out}", flush=True)
        subprocess.run(cmd)
        r = read_game(out, g)
        json.dump(r, open(os.path.join(out, "suite.json"), "w"), indent=1)
        print(line(g, r) + f" | wall {time.time() - t0:.0f}s", flush=True)


def report(a):
    for g in games_of(a):
        out = os.path.join(ROOT, "runs", a.set, f"g{g['n']}", "play" + (f"_{a.tag}" if a.tag else ""))
        print(line(g, read_game(out, g)))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("cmd", choices=["build", "play", "report"])
    ap.add_argument("--set", default="night1219")
    ap.add_argument("--only", type=lambda s: [int(x) for x in s.split(",")], default=None)
    ap.add_argument("--minutes", type=float, default=0, help="game minutes (default: the recorded length + 10)")
    ap.add_argument("--wall", type=float, default=0, help="wall-clock minutes per game before STOP (0: none)")
    ap.add_argument("--ai", default="Anarva:anarva", help="our installed AI")
    ap.add_argument("--tag", default="", help="play into play_<tag>/ (a version's own plays beside another's)")
    a = ap.parse_args()
    {"build": build, "play": play, "report": report}[a.cmd](a)


if __name__ == "__main__":
    main()
