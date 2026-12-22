"""Puppet game: a recorded player's every order given again, in the real engine, against our AI.

Owner, 2026-12-20: "do you have a pupeteer? way to extract all his actions from a replay and reuse them in a headless
game" / "write the pupeteer too". The orders are tools/recorded_foe.py's (`runs/<x>/foe/orders.txt`); the widget
(tools/puppet/LuaUI/Widgets/zz_puppet.lua) gives each at its frame to this game's unit of the same team, kind and birth
number. Every team keeps its recorded number, allyteam and start (startpostype 3). The first recorded team is the one
playing player, so the game spawns its commander and ends on a commander's death as any game does (a spectator-led team
gets no commander and is dead at frame 0); any other recorded team (a 3v3's or 5v5's other players) is held by NullAI,
so its commander spawns too and only the widget commands it. Our AI plays every other team, on its recorded allyteam.

What it answers: whether a memory game's outcome against the record (`play.exe --recorded`) is the engine's too, so the
world model is checked by the engine and not guessed. What it can't: the player's answers to what never happened in his
game (tools/micro.py: in memory our Stumpies killed 47 Gator frames at Liduric's plant; he never came home).

    python -I tools/puppet.py <out> --orders runs/liduric/foe/orders.txt --replay liduric1 [--them 0] [--minutes 30]
        [--map "Comet Catcher Remake 1.8"] [--ai Anarva:anarva]
    python -I tools/puppet.py <out> --replay n1219_g4 --demo <the .sdfz> --them 0:runs/night1219/g4/foe_t0/orders.txt
        --them 1:runs/night1219/g4/foe_t1/orders.txt --them 2:runs/night1219/g4/foe_t2/orders.txt [--us 3,4,5]

<replay>: the capture id the orders came from, for the start places (`d_start`) and the sides; --them: a recorded team
and its orders (recorded_foe.py's, its own team written 1), once per team; --us: our AI's teams (default every other
team that started). The game leaves its infolog (`[PUPPET]` given and lost each minute), its demo and, for our AI, its
tape, like any game of run_match.py; capture it (game_view.py capture) to read it with micro.py and eco.py.
"""
import argparse
import os
import shutil
import sqlite3
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from run_match import BAR_DATA, ENGINE, GAME, seed_widgets  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)


def rect(box):
    """A start box's lines in the script, or none"""
    return "".join(f"startrect{k}={v};\n" for k, v in (box or {}).items())


def setup_of(demo):
    """The recorded game's teams and start boxes, from its demo's script: ({team: allyteam}, {allyteam: box}). A player
    sees every box, so the puppet plays with them as the recorded game did (owner, 2026-11-25, PRIORITY 1: the same start
    rules and boxes). Without them our AI guessed their start at the map's centre and scouted there (runs/puppet/lid_g1)"""
    import gzip
    import re
    text = gzip.open(demo).read(400000).decode("latin1")
    text = text[text.find("[game]"):]
    ally = {int(m.group(1)): {k: v for k, v in re.findall(r"startrect(\w+)=([\d.]+);", m.group(2))}
            for m in re.finditer(r"\[allyteam(\d+)\]\s*\{([^}]*)\}", text)}
    team = {int(m.group(1)): int(re.search(r"allyteam=(\d+);", m.group(2)).group(1))
            for m in re.finditer(r"\[team(\d+)\]\s*\{([^}]*)\}", text) if "allyteam=" in m.group(2)}
    return team, ally


def boxes_of(demo):
    """Each team's start box in the recorded game: {team: {left, top, right, bottom}}"""
    team, ally = setup_of(demo)
    return {t: ally.get(a) for t, a in team.items()}


def team_block(t, ally, side, xz, leader):
    return f"""[team{t}]
{{
allyteam={ally};
teamleader={leader};
side={side};
handicap=0;
startposx={xz[0]:.0f};
startposz={xz[1]:.0f};
}}
"""


def ai_section(k, t, short, version, profile=None):
    opts = f"profile={profile};" if profile else ""
    return f"""[ai{k}]
{{
[options]
{{
{opts}
}}
shortname={short};
version={version};
team={t};
host=0;
name={short}{t};
}}
"""


def script(map_name, teams, boxes):
    """The game's script: every recorded team on its own team number, allyteam and start (startpostype 3), so the record's
    team numbers name the same teams here. teams: [(team, ally, side, (x, z), who)], who `player` (the one playing player:
    the first recorded team, so a 1v1 is the game it always was), `null` (another recorded team: NullAI holds it, so its
    commander spawns, and the widget gives it its orders through godmode; a spectator-led team gets no commander and is
    dead at frame 0) or our AI's `<shortName>:<profile>`."""
    body, ais = [], 0
    for t, ally, side, xz, who in sorted(teams):
        body.append(team_block(t, ally, side, xz, 0))
        if who == "null":
            body.append(ai_section(ais, t, "NullAI", "0.1"))
            ais += 1
        elif who != "player":
            short, profile = who.split(":")
            body.append(ai_section(ais, t, short, "stable", profile + (";game_config=1" if short == "BARb" else "")))
            ais += 1
    # no `player`: the one player only watches, seeing and commanding both sides through the cheats (tools/attack.py: a player
    # on one side is never told of the other's units, and that side took no orders, runs/attacks/57d1_5)
    me = next((t for t, _, _, _, who in teams if who == "player"), None)
    allies = "".join(f"[allyteam{a}]\n{{\nnumallies=0;\n{rect(boxes.get(a))}}}\n" for a in sorted({x[1] for x in teams}))
    return f"""[game]
{{
{allies}{"".join(body)}[player0]
{{
name=Puppet;
{"spectator=1;" if me is None else f"spectator=0;{chr(10)}team={me};"}
}}
[modoptions]
{{
deathmode=com;
draft_mode=disabled;
}}
ishost=1;
hostip=127.0.0.1;
hostport=0;
numplayers=1;
numusers={1 + ais};
startpostype=3;
gametype={GAME};
mapname={map_name};
myplayername=Puppet;
gamestartdelay=0;
nohelperais=0;
}}
"""


def merge(them, ai_teams):
    """Every recorded team's orders (recorded_foe.py's: `1` its own team, `0` the side it played against) as one list
    in frame order, each line's team the game team. A `0` is a unit of ours only in a 1v1 (`--both` orders); in a team
    game it names no one team and is left out"""
    out, dropped = [], 0
    for t, path in them:
        for line in open(path, encoding="utf-8"):
            q = line.split()
            if len(q) < 2 or not q[0].isdigit():
                continue
            if q[1] == "1":
                q[1] = str(t)
            elif len(ai_teams) == 1:
                q[1] = str(ai_teams[0])
            else:
                dropped += 1
                continue
            out.append((int(q[0]), " ".join(q)))
    out.sort(key=lambda x: x[0])
    return [l for _, l in out], dropped


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("out")
    ap.add_argument("--orders", help="the orders of the one recorded team (`--them T`); or give each team's as --them T:path")
    ap.add_argument("--replay", required=True)
    ap.add_argument("--them", action="append", default=[],
                    help="a recorded team: T (with --orders) or T:orders.txt, once per team (default 0)")
    ap.add_argument("--us", default="", help="the teams our AI plays, comma list (default: every other team with a start)")
    ap.add_argument("--minutes", type=float, default=30.0, help="game minutes (the harness quits there)")
    ap.add_argument("--wall", type=float, default=0, help="wall-clock minutes before STOP (0: none)")
    ap.add_argument("--map", help="default: the capture's map")
    ap.add_argument("--ai", default="Anarva:anarva")
    ap.add_argument("--demo", help="the recorded game's demo, for its teams and start boxes (default: the .sdfz beside the orders' folder)")
    a = ap.parse_args()
    out = os.path.abspath(a.out)
    them = []
    for x in a.them or ["0"]:
        t, _, path = x.partition(":")
        them.append((int(t), path or a.orders))
    if any(p is None for _, p in them):
        ap.error("a --them without :orders.txt needs --orders")
    db = sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    start = {t: (x, z) for t, x, z in db.execute("select team,x,z from d_start where replay_id=? and (x>0 or z>0)", (a.replay,))}
    com = dict(db.execute("select team,def from d_unit where replay_id=? and def like '%com' order by born_f", (a.replay,)).fetchall()[::-1])
    mine = {t for t, _ in them}
    us = [int(t) for t in a.us.split(",") if t] or sorted(t for t in start if t not in mine)
    side = lambda d: "Cortex" if d.startswith("cor") else "Legion" if d.startswith("leg") else "Armada"
    map_name = a.map or (db.execute("select name from d_map where replay_id=?", (a.replay,)).fetchone() or ["Comet Catcher Remake 1.8"])[0]
    demo = a.demo or next((os.path.join(d, n) for d in [os.path.dirname(os.path.dirname(os.path.abspath(them[0][1])))]
                           for n in sorted(os.listdir(d)) if n.endswith(".sdfz")), None)
    allyof, boxes = setup_of(demo) if demo else ({}, {})
    print(f"start boxes from {demo}: {boxes}")
    # a 1v1 record without a demo: the two sides on two allyteams, as before
    ally = lambda t: allyof.get(t, 0 if t in mine else 1)
    teams = [(t, ally(t), side(com[t]), start[t], "player" if t == them[0][0] else "null") for t, _ in them]
    teams += [(t, ally(t), side(com[t]), start[t], a.ai) for t in us]
    os.makedirs(out, exist_ok=True)
    shutil.copytree(os.path.join(HERE, "harness"), out, dirs_exist_ok=True)
    shutil.copytree(os.path.join(HERE, "puppet"), out, dirs_exist_ok=True)
    lines, dropped = merge(them, us)
    with open(os.path.join(out, "LuaUI", "puppet_orders.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{len(lines)} orders of teams {sorted(mine)} against our teams {us}" + (f"; {dropped} at no one team left out" if dropped else ""))
    with open(os.path.join(out, "springsettings.cfg"), "a") as f:
        f.write(f"HarnessMaxFrames = {int(a.minutes * 60 * 30)}\nUserWidgetMemoryLimits = 0\n"
                f"PuppetTeams = {','.join(str(t) for t, _ in them)}\n")
    seed_widgets(out)
    cfg = os.path.join(out, "LuaUI", "Config", "BYAR.lua")
    text = open(cfg, encoding="utf-8").read()
    if '["Puppet"] = 1' not in text:
        text = text.replace('["Puppet"] = 0,', "").replace('["AI Test Harness"] = 1,', '["AI Test Harness"] = 1,\n\t\t["Puppet"] = 1,')
        open(cfg, "w", encoding="utf-8").write(text)
    path = os.path.join(out, "script.txt")
    with open(path, "w") as f:
        f.write(script(map_name, teams, boxes))
    # one tape: a 5v5's five Anarvas would write ~1 GB each; the first of ours is the one decide.exe replays
    env = dict(os.environ, SPRING_DATADIR=BAR_DATA, ANV_TAPE=str(a.minutes), ANV_TAPE_TEAMS=str(us[0]))
    flags = getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0)
    t0 = time.time()
    with open(os.path.join(out, "stdout.txt"), "w") as log:
        p = subprocess.Popen([ENGINE, "--write-dir", out, path], env=env, stdout=log, stderr=subprocess.STDOUT, cwd=out,
                             creationflags=flags)
        stopped = False
        while p.poll() is None:
            time.sleep(5)
            if a.wall and not stopped and time.time() - t0 > a.wall * 60:
                # never a kill: the harness quits on LuaUI/STOP and the demo and infolog are written whole
                open(os.path.join(out, "LuaUI", "STOP"), "w").close()
                stopped = True
    print(f"exit={p.returncode} wall={time.time() - t0:.0f}s -> {out}")


if __name__ == "__main__":
    main()
