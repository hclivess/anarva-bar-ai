"""Puppet game: a recorded player's every order given again, in the real engine, against our AI.

Owner, 2026-12-20: "do you have a pupeteer? way to extract all his actions from a replay and reuse them in a headless
game" / "write the pupeteer too". The orders are tools/recorded_foe.py's (`runs/<x>/foe/orders.txt`); the widget
(tools/puppet/LuaUI/Widgets/zz_puppet.lua) gives each at its frame to this game's unit of the same kind and birth number.
The recorded player sits on team 0 as the one playing player, so the game spawns his commander at his start and ends
on his commander's death as any game does (a spectator-led team gets no commander and is dead at frame 0); our AI plays
team 1. Both start where they started in the recorded game (startpostype 3).

What it answers: whether a memory game's outcome against the record (`play.exe --recorded`) is the engine's too, so the
world model is checked by the engine and not guessed. What it can't: the player's answers to what never happened in his
game (tools/micro.py: in memory our Stumpies killed 47 Gator frames at Liduric's plant; he never came home).

    python -I tools/puppet.py <out> --orders runs/liduric/foe/orders.txt --replay liduric1 [--them 0] [--minutes 30]
        [--map "Comet Catcher Remake 1.8"] [--ai Anarva:anarva]

<replay>: the capture id the orders came from, for both start places (`d_start`) and the sides; --them: its team that
the orders are of. The game leaves its infolog (`[PUPPET]` given and lost each minute), its demo and, for our AI, its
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
from run_match import BAR_DATA, ENGINE, GAME, ai_block, seed_widgets  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)


def script(map_name, them_side, them_xz, ai, us_side, us_xz):
    return f"""[game]
{{
[allyteam0]
{{
numallies=0;
}}
[allyteam1]
{{
numallies=0;
}}
[team0]
{{
allyteam=0;
teamleader=0;
side={them_side};
handicap=0;
startposx={them_xz[0]:.0f};
startposz={them_xz[1]:.0f};
}}
{ai_block(1, ai, 1, side=us_side).replace("handicap=0;", f"handicap=0;\nstartposx={us_xz[0]:.0f};\nstartposz={us_xz[1]:.0f};")}
[player0]
{{
name=Puppet;
spectator=0;
team=0;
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
numusers=2;
startpostype=3;
gametype={GAME};
mapname={map_name};
myplayername=Puppet;
gamestartdelay=0;
nohelperais=0;
}}
"""


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("out")
    ap.add_argument("--orders", required=True)
    ap.add_argument("--replay", required=True)
    ap.add_argument("--them", type=int, default=0)
    ap.add_argument("--minutes", type=float, default=30.0, help="game minutes (the harness quits there)")
    ap.add_argument("--wall", type=float, default=0, help="wall-clock minutes before STOP (0: none)")
    ap.add_argument("--map", default="Comet Catcher Remake 1.8")
    ap.add_argument("--ai", default="Anarva:anarva")
    a = ap.parse_args()
    out = os.path.abspath(a.out)
    db = sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    start = {t: (x, z) for t, x, z in db.execute("select team,x,z from d_start where replay_id=? and (x>0 or z>0)", (a.replay,))}
    com = dict(db.execute("select team,def from d_unit where replay_id=? and def like '%com' order by born_f", (a.replay,)).fetchall()[::-1])
    us = next(t for t in start if t != a.them)
    side = lambda d: "Cortex" if d.startswith("cor") else "Legion" if d.startswith("leg") else "Armada"
    os.makedirs(out, exist_ok=True)
    shutil.copytree(os.path.join(HERE, "harness"), out, dirs_exist_ok=True)
    shutil.copytree(os.path.join(HERE, "puppet"), out, dirs_exist_ok=True)
    shutil.copy(a.orders, os.path.join(out, "LuaUI", "puppet_orders.txt"))
    with open(os.path.join(out, "springsettings.cfg"), "a") as f:
        f.write(f"HarnessMaxFrames = {int(a.minutes * 60 * 30)}\nUserWidgetMemoryLimits = 0\nPuppetTeam = 0\nPuppetFoe = 1\n")
    seed_widgets(out)
    cfg = os.path.join(out, "LuaUI", "Config", "BYAR.lua")
    text = open(cfg, encoding="utf-8").read()
    if '["Puppet"] = 1' not in text:
        text = text.replace('["Puppet"] = 0,', "").replace('["AI Test Harness"] = 1,', '["AI Test Harness"] = 1,\n\t\t["Puppet"] = 1,')
        open(cfg, "w", encoding="utf-8").write(text)
    path = os.path.join(out, "script.txt")
    with open(path, "w") as f:
        f.write(script(a.map, side(com[a.them]), start[a.them], a.ai, side(com[us]), start[us]))
    env = dict(os.environ, SPRING_DATADIR=BAR_DATA, ANV_TAPE=str(a.minutes), ANV_TAPE_TEAMS="1")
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
