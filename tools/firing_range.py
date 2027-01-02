"""Firing range: every weapon against every target, measured in the engine (tools/range/LuaUI/Widgets/zz_firing_range.lua).

    python tools/firing_range.py run  runs/range1 [--tech 1] [--secs 12] [--att a,b] [--tgt a,b] [--map "Full Metal Plate 1.7"]
    python tools/firing_range.py show runs/range1 [--att armpw] [--tgt corak] [--weapon emg]

`run` plays one headless game: a spectator with cheats and god mode commands team 0 (the attackers) and team 1, neither run by an AI (the targets, holding fire, their
health raised so they never die); NullAI 0.1 crashes this engine at the spawn (range0). Bouts of one pair per arena, at half and 0.9 of the attacker's reach, the target still
and running across. `show` reads the [RANGE] lines: per weapon the share of its def damage that landed, still against
moving and near against far, set against what `Defs::dps_reach` assumes (the def's damage, every shot landing unless
the weapon can be dodged). It is a check of the fight model, as sim_check is of the economy; the AI itself measures
live (`[ANV-LAND]`) and never reads this.
"""
import argparse
import collections
import os
import re
import shutil
import subprocess
import time

import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from run_match import BAR_DATA, ENGINE, GAME  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))


def script(map_name):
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
side=Armada;
handicap=0;
}}
[team1]
{{
allyteam=1;
teamleader=0;
side=Cortex;
handicap=0;
}}
[player0]
{{
name=Range;
spectator=1;
team=0;
}}
[modoptions]
{{
deathmode=neverend;
draft_mode=disabled;
}}
ishost=1;
hostip=127.0.0.1;
hostport=0;
numplayers=1;
numusers=1;
startpostype=0;
gametype={GAME};
mapname={map_name};
myplayername=Range;
gamestartdelay=0;
}}
"""


def run(a):
    out = os.path.abspath(a.out)
    os.makedirs(out, exist_ok=True)
    shutil.copytree(os.path.join(HERE, "range"), out, dirs_exist_ok=True)
    with open(os.path.join(out, "springsettings.cfg"), "a") as f:
        f.write(f"RangeSecs = {a.secs}\nRangeTech = {a.tech}\nRangeAtt = {a.att or ''}\nRangeTgt = {a.tgt or ''}\n")
    path = os.path.join(out, "script.txt")
    with open(path, "w") as f:
        f.write(script(a.map))
    env = dict(os.environ, SPRING_DATADIR=BAR_DATA)
    t0 = time.time()
    with open(os.path.join(out, "stdout.txt"), "w") as log:
        p = subprocess.Popen([ENGINE, "--write-dir", out, path], env=env, stdout=log, stderr=subprocess.STDOUT, cwd=out)
        try:
            p.wait(timeout=a.minutes * 60)
        except subprocess.TimeoutExpired:
            # never killed: the widget quits when it reads LuaUI/STOP, which keeps the record whole
            open(os.path.join(out, "LuaUI", "STOP"), "w").close()
            p.wait()
    print(f"exit={p.returncode} wall={time.time() - t0:.0f}s")


LINE = re.compile(r"\[RANGE\] (.*)")


def rows(out):
    log = os.path.join(out, "infolog.txt")
    for line in open(log, encoding="utf-8", errors="replace"):
        m = LINE.search(line)
        if m and "spawn=" not in line:
            yield dict(kv.split("=", 1) for kv in m.group(1).split())


def show(a):
    out = os.path.abspath(a.out)
    agg = collections.defaultdict(lambda: [0.0, 0.0, 0])
    per_tgt = collections.defaultdict(lambda: [0.0, 0.0])
    failed = sum(1 for line in open(os.path.join(out, "infolog.txt"), encoding="utf-8", errors="replace")
                 if "[RANGE]" in line and "spawn=" in line)
    noshot = []
    for r in rows(out):
        if a.att and r["att"] != a.att or a.tgt and r["tgt"] != a.tgt or a.weapon and a.weapon not in r["w"]:
            continue
        landed, d = float(r["landed"]), float(r["def"])
        if d <= 0:
            noshot.append((r["att"], r["tgt"], r["frac"], r["move"], r["w"]))
            continue
        k = (r["w"], r["type"], r["vel"])
        e = agg[(k, r["frac"], r["move"])]
        e[0] += landed
        e[1] += d
        e[2] += 1
        t = per_tgt[(r["w"], r["tgt"])]
        t[0] += landed
        t[1] += d
    weapons = sorted({k[0] for k in agg})
    print(f"{'weapon':34} {'type':16} {'vel':>5}   near/still near/move far/still far/move   (share of def damage landed)")
    for w in weapons:
        cells = []
        for fr in ("0.50", "0.90"):
            for mv in ("0", "1"):
                e = agg.get((w, fr, mv))
                cells.append(f"{e[0] / e[1]:9.2f}" if e and e[1] else "        -")
        print(f"{w[0]:34} {w[1]:16} {float(w[2]):5.0f}  " + " ".join(cells))
    if a.att or a.weapon:
        print()
        for (w, t), e in sorted(per_tgt.items()):
            print(f"  {w:34} on {t:12} {e[0] / e[1]:.2f}")
    if noshot:
        print(f"\n{len(noshot)} bouts fired no shot, e.g. {noshot[:5]}")
    print(f"{failed} bouts failed to spawn or lost a unit")


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("out")
    r.add_argument("--tech", type=int, default=1)
    r.add_argument("--secs", type=int, default=12)
    r.add_argument("--att", help="only these attackers, a,b,...")
    r.add_argument("--tgt", help="only these targets, a,b,... (of whatever faction)")
    r.add_argument("--map", default="Full Metal Plate 1.7")
    r.add_argument("--minutes", type=float, default=60)
    s = sub.add_parser("show")
    s.add_argument("out")
    s.add_argument("--att")
    s.add_argument("--tgt")
    s.add_argument("--weapon")
    a = ap.parse_args()
    (run if a.cmd == "run" else show)(a)


if __name__ == "__main__":
    main()
