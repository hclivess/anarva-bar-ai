"""Run a headless AI-vs-AI BAR match and keep its infolog.

usage: python run_match.py <out_dir> [--ai0 Anarva:anarva] [--ai1 BARb:hard_aggressive]
                           [--map "Avalanche 3.4"] [--minutes 20]  [--speed 60]
Each AI is "<shortName>:<profile>". Team 0 starts top-left, team 1 bottom-right.
"""
import argparse
import glob
import json
import os
import re
import shutil
import subprocess
import time

BAR_DATA = r"C:\Hry\Beyond-All-Reason\data"
ENGINE = os.path.join(BAR_DATA, "engine", "recoil_2026.09.03", "spring-headless.exe")
GAME = "byar:test"


def legion_option(*sides):
    """The game option Legion needs, when a side plays it: without it the game loads none of the faction's units"""
    return "experimentallegionfaction=1;\n" if any(s.lower() == "legion" for s in sides) else ""


def ai_block(idx, spec, ally=None, side="Random", start=None, bonus=0):
    short, profile = spec.split(":")
    opts = f"profile={profile};"
    if short == "BARb":
        opts += "game_config=1;"
    return f"""
[ai{idx}]
{{
[options]
{{
{opts}
}}
shortname={short};
version=stable;
team={idx};
host=0;
name={short}{idx};
}}
[team{idx}]
{{
allyteam={idx if ally is None else ally};
teamleader=0;
side={side};
handicap={bonus};
{"" if start is None else f"startposx={start[0]};startposz={start[1]};" + chr(10)}}}
"""


def bonus_of(ai, given=None):
    """The lobby's bonus in percent for a player `ai`: what was asked for, else for BARb hard_aggressive the step we stand at (`tools/bonus.txt`)
    and none for anybody else. Owner, 2026-12-30: "make it +0 and after you reliably beat barb +0 in all scenarios then you start adding
    by +1" (for the +100 of the night before)"""
    if given is not None or not ai.lower().startswith("barb:hard_aggressive"):
        return given or 0
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "bonus.txt")) as f:
        return int(f.read())


def replay_boxes(map_name, n0=1, n1=1):
    """The start boxes players had on this map with these team sizes (the most frequent pair in the replay library, every
    format: ref/lib/*), as startrect fractions; None when no player game of the map and sizes exists. A comparison with
    players holds only under their conditions (owner, 2026-11-25). Before, only the 1v1s in replays.db were read: the 8v8
    rs278 on Supreme Isthmus ran in hand-made 0.42 boxes while players had (0-0.56, 0.36-1) against (0.43-1, 0-0.64) in
    59 of its 73 sixteen-player games (owner, 2026-12-03: "youre not aware of the starting box configurations?").
    Read once per library and kept in runs/boxes.json (map, sizes -> pair counts)."""
    import gzip, collections
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    lib = os.path.join(root, "ref", "lib")
    cache = os.path.join(root, "runs", "boxes.json")
    files = sorted(glob.glob(os.path.join(lib, "*", "*")))
    got = {}
    if os.path.exists(cache):
        with open(cache, encoding="utf-8") as fh:
            got = json.load(fh)
    if got.get("files") != len(files):
        table = collections.defaultdict(collections.Counter)
        for path in files:
            try:
                raw = gzip.open(path).read(600000)
            except (OSError, EOFError):
                continue
            i = raw.find(b"[game]")
            st = raw[i:i + 400000].decode("latin-1")
            m = re.search(r"mapname=([^;]+);", st)
            if not m:
                continue
            ally = {t: a for t, a in re.findall(r"\[team(\d+)\]\s*\{[^}]*?allyteam=(\d+);", st)}
            size = collections.Counter(ally.values())
            boxes = []
            for a, body in sorted(re.findall(r"\[allyteam(\d+)\]\s*\{([^}]*)\}", st), key=lambda x: int(x[0])):
                g = dict(re.findall(r"startrect(left|right|top|bottom)=([\d.]+)", body))
                if len(g) == 4:
                    boxes.append((size[a], [g[k] for k in ("left", "right", "top", "bottom")]))
            if len(boxes) == 2:
                key = "%s|%d|%d" % (m.group(1), boxes[0][0], boxes[1][0])
                table[key][json.dumps([boxes[0][1], boxes[1][1]])] += 1
        got = {"files": len(files), "boxes": {k: dict(v) for k, v in table.items()}}
        with open(cache, "w", encoding="utf-8") as fh:
            json.dump(got, fh)
    seen = collections.Counter()
    for a, b in ((n0, n1), (n1, n0)):
        seen.update(got["boxes"].get("%s|%d|%d" % (map_name, a, b), {}))
    if not seen:
        return None
    return tuple(tuple(x) for x in json.loads(seen.most_common(1)[0][0]))


def own_core(cpus):
    """The engine setting that keeps a test game's main thread off the core the owner's own game runs on. The engine gives its
    workers every physical core but one and the main thread the one left over, the last, the same for every game on this PC
    (Recoil `ThreadPool.cpp`, SetDefaultThreadCount): beside the owner's game and below it in priority a test game played 0.3
    frames a second (v1a91), and v1a250 stood still from 9:52. Every core allowed, as until 2026-12-30, still left it the last;
    one core named is kept. The middle one, for the first is the system's"""
    return "SetCoreAffinity = %d\n" % (1 << (min(cpus, 32) // 4 * 2))


def map_starts(map_name, maps=None):
    """The start places the map's maker set, in their order ((x, z) each), from its own mapinfo.lua: where the players of an
    FFA stand. Read with Windows' tar, which opens both kinds of map archive; empty when the map isn't installed"""
    maps = maps or os.path.join(BAR_DATA, "maps")
    stem = os.path.join(maps, map_name.lower().replace(" ", "_"))
    for path in (stem + ".sd7", stem + ".sdz"):
        if os.path.exists(path):
            tar = os.path.join(os.environ.get("SystemRoot", r"C:\Windows"), "System32", "tar.exe")
            out = subprocess.run([tar, "-xOf", path, "mapinfo.lua"], capture_output=True).stdout.decode("utf-8", "replace")
            out = re.sub(r"--[^\n]*", "", out)
            return [(float(x), float(z)) for x, z in
                    re.findall(r"startPos\s*=\s*\{\s*x\s*=\s*([\d.]+)\s*,\s*z\s*=\s*([\d.]+)", out)]
    return []


def ffa_sides(args, starts):
    """(the script's ally teams, its players) of a free-for-all: every player is a side of its own at one of the map's own
    start places, so all of them know where the others stand, as players do there. `--side1 Cortex,Legion` gives the
    opponents their factions in turn (owner, 2026-12-27: "you will play 1v1 4v4 and FFA")"""
    if args.n0 != 1 or args.n1 < 2:
        raise SystemExit("an FFA is one of ours (--n0 1) against two or more (--n1 2)")
    if len(starts) < 1 + args.n1:
        raise SystemExit(f"{args.map} has {len(starts)} start places, {1 + args.n1} players need one each")
    theirs = args.side1.split(",")
    players = [ai_block(0, args.ai0, 0, args.side0, starts[0], bonus=bonus_of(args.ai0))]
    players += [ai_block(1 + k, args.ai1, 1 + k, theirs[k % len(theirs)], starts[1 + k], bonus=bonus_of(args.ai1, args.bonus1)) for k in range(args.n1)]
    return "".join(f"[allyteam{k}]\n{{\nnumallies=0;\n}}\n" for k in range(1 + args.n1)), "".join(players)


# a side's nuke silo (`--nukes`)
SILO = {"Armada": "armsilo", "Cortex": "corsilo", "Legion": "legsilo"}
# a side's fighter and bomber of the second tier (`--air`)
AIR = {"Armada": ("armhawk", "armpnix"), "Cortex": ("corvamp", "corhurc"), "Legion": ("legvenator", "legphoenix")}

# the guns that hold their place, on hilltops (`--hills`) or behind a ridge we can't walk over (`--ridge`), in the order their numbers are given
GUNS = {"hills": ("armfboy", "armvang"), "ridge": ("corhrk", "armmerl", "corvroc", "corcat", "cortron", "armemp")}


def scenario(args):
    """Whether the game is one of the scenarios played by the seat without an AI"""
    return bool(args.air or args.nukes or args.snipers or args.hills or args.ridge)


def air_seat(args):
    """A seat of its own on their side that no AI plays: the air raid's widget gives it planes and flies them (`--air`, tools/air_raid)"""
    if not scenario(args):
        return ""
    k = args.n0 + args.n1
    return f"[team{k}]\n{{\nallyteam=1;\nteamleader=0;\nside={args.side1.split(',')[0]};\nhandicap=0;\n}}\n"


def air_settings(args):
    """The widget's settings, lines for springsettings.cfg: `--air fighters,bombers,from,full,every` (minutes, minutes, seconds), or
    `--nukes silos,from,full,every`"""
    side = args.side1.split(",")[0]
    if args.snipers:
        n = args.snipers.split(",")
        if len(n) != 3:
            raise SystemExit("--snipers how many,from minute,seconds between parties")
        return "".join(f"{k} = {v}\n" for k, v in zip(["AirSnipers", "AirFrom", "AirEvery", "AirSeat"], n + [args.n0 + args.n1]))
    for where, guns in GUNS.items():
        if spec := getattr(args, where):
            n = spec.split(",")
            if len(n) != len(guns) + 2:
                raise SystemExit(f"--{where} how many of each of {', '.join(guns)},from minute,seconds until the lost come back")
            held = ",".join(f"{k}:{c}" for k, c in zip(guns, n))
            return "".join(f"{k} = {v}\n" for k, v in zip(["AirHeld", "AirGuns", "AirFrom", "AirEvery", "AirSeat"], [where, held] + n[-2:] + [args.n0 + args.n1]))
    if args.nukes:
        n = args.nukes.split(",")
        if len(n) != 4 or side not in SILO:
            raise SystemExit("--nukes silos,from minute,full at minute,seconds between salvos; and --side1 a named faction")
        keys = ["AirSilos", "AirFrom", "AirFull", "AirEvery", "AirSeat", "AirSilo"]
        return "".join(f"{k} = {v}\n" for k, v in zip(keys, n + [args.n0 + args.n1, SILO[side]]))
    n = args.air.split(",")
    if len(n) != 5 or side not in AIR:
        raise SystemExit("--air fighters,bombers,from minute,full at minute,seconds between runs; and --side1 a named faction")
    keys = ["AirFighters", "AirBombers", "AirFrom", "AirFull", "AirEvery", "AirSeat", "AirFighter", "AirBomber"]
    return "".join(f"{k} = {v}\n" for k, v in zip(keys, n + [args.n0 + args.n1, *AIR[side]]))


def two_sides(args):
    """(the script's ally teams, its players) of a game of two sides, each in its start box"""
    # given (`--boxes l,r,t,b;l,r,t,b`), else the players' own on this map, else two corners
    given = [tuple(b.split(",")) for b in args.boxes.split(";")] if args.boxes else None
    boxes = given or replay_boxes(args.map, args.n0, args.n1) or (("0", "0.25", "0", "0.25"), ("0.75", "1", "0.75", "1"))
    b0, b1 = boxes
    return f"""[allyteam0]
{{
startrectleft={b0[0]}; startrectright={b0[1]}; startrecttop={b0[2]}; startrectbottom={b0[3]}; numallies=0;
}}
[allyteam1]
{{
startrectleft={b1[0]}; startrectright={b1[1]}; startrecttop={b1[2]}; startrectbottom={b1[3]}; numallies=0;
}}
""", "".join(ai_block(k, args.ai0, 0, side=args.side0, bonus=bonus_of(args.ai0)) for k in range(args.n0)) + "".join(ai_block(args.n0 + k, args.ai1, 1, side=args.side1, bonus=bonus_of(args.ai1, args.bonus1)) for k in range(args.n1)) + air_seat(args)


def make_script(args):
    """The start script of the game the arguments ask for"""
    sides, players = ffa_sides(args, map_starts(args.map)) if args.ffa else two_sides(args)
    return f"""[game]
{{
{sides}{players}[player0]
{{
name=Observer;
spectator=1;
team=0;
}}
[modoptions]
{{
deathmode=com;
draft_mode=disabled;
{legion_option(args.side0, *args.side1.split(","))}}}
ishost=1;
hostip=127.0.0.1;
hostport=0;
numplayers=1;
numusers={1 + args.n0 + args.n1};
startpostype={3 if args.ffa else args.startpostype};
gametype={GAME};
mapname={args.map};
myplayername=Observer;
gamestartdelay=0;
nohelperais=0;
}}
"""


def seed_widgets(out):
    """Only the harness runs in LuaUI. A headless game draws nothing, yet BAR's ~240 interface widgets loaded and grew
    with the units: LuaUI reached its 1.5 GB limit at 15:17 of the 16-AI rs278 and died (OOM), ~120 MB a game minute
    after the harness was off. The harness asks the engine itself and uses none of them. BAR reads LuaUI/Config/BYAR.lua
    (`order`, 0 = off) and turns on any widget it doesn't list, so the list comes from the BYAR.lua of the games played
    before, beside this one and in this checkout (BAR writes every widget it knows there at exit): a widget new to the
    game runs one game, then is off. Only this checkout's games were read, and played from a second checkout there were
    none: all 247 widgets loaded in v1a95 to v1a99, and v1a99's LuaUI was full at 27:16, with no result told. All games
    are read, not the newest: one that was killed can leave a short list. Hidden widgets and the widget selector always
    load (barwidgets.lua)."""
    cfg = os.path.join(out, "LuaUI", "Config", "BYAR.lua")
    if os.path.exists(cfg):
        return
    here = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "runs")
    beside = os.path.dirname(os.path.dirname(os.path.abspath(out)))
    names = set()
    for path in {p for runs in (here, beside) for p in glob.glob(os.path.join(runs, "*", "g*", "LuaUI", "Config", "BYAR.lua"))}:
        with open(path, encoding="utf-8", errors="replace") as fh:
            m = re.search(r"\border = \{(.*?)\n\t\}", fh.read(), re.S)
        if m:
            names |= set(re.findall(r'\["(.+?)"\] = -?\d+', m.group(1)))
    if not names:
        print("no game before this one lists BAR's widgets: all of them load, and LuaUI fills up in a long game")
    # ours, which must load: the list is from the games before, and the air raid's second game had its planes turned off by the first's
    names -= {"AI Test Harness", "Air Raid"}
    os.makedirs(os.path.dirname(cfg), exist_ok=True)
    with open(cfg, "w", encoding="utf-8") as f:
        f.write('return {\n\tallowUserWidgets = true,\n\tdata = {},\n\torder = {\n\t\t["AI Test Harness"] = 1,\n\t\t["Air Raid"] = 2,\n')
        for n in sorted(names):
            f.write("\t\t[%s] = 0,\n" % json.dumps(n, ensure_ascii=False))
        f.write("\t},\n}\n")


def hung_in(out):
    """Why a game's tape stopped, from its log. The note blamed the AI each time; in v1a99 LuaUI ran out of memory at 27:16
    and took the harness with it, the game played on to 29:43, and nothing was left to tell its end or quit."""
    with open(os.path.join(out, "infolog.txt"), encoding="utf-8", errors="replace") as f:
        for line in f:
            m = re.search(r"\[f=(-?\d+)\].*\[handle=LuaUI\]\[OOM\]", line)
            if m:
                s = int(m.group(1)) // 30
                return (f"LuaUI out of memory since {s // 60}:{s % 60:02d} and the harness dead with it (not the AI's fault: "
                        f"the game may have ended with nobody to tell it)")
    return "the game stuck in the AI's update (the tape holds every question up to it: replay it with decide)"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--ai0", default="Anarva:anarva")
    ap.add_argument("--ai1", default="BARb:hard_aggressive")
    ap.add_argument("--map", default="Avalanche 3.4")
    ap.add_argument("--n0", type=int, default=1, help="number of ai0 copies (all allied, teams 0..n0-1)")
    ap.add_argument("--n1", type=int, default=1, help="number of ai1 copies (all allied, teams n0..)")
    ap.add_argument("--boxes", default="", help="start boxes as fractions 'left,right,top,bottom;...' for ally teams 0 and 1 (only for a map and team sizes no player game in ref/lib has)")
    ap.add_argument("--ffa", action="store_true", help="free-for-all: each of the --n1 opponents is a side of its own, at the map's own start places")
    ap.add_argument("--tape-teams", default="", help="teams that record a decision tape, e.g. 0,8 (empty: every Anarva)")
    ap.add_argument("--minutes", type=float, default=20.0, help="wall-clock limit (0: none)")
    ap.add_argument("--game-minutes", type=float, default=30.0, help="game-time cap (harness widget; 0: none, the game ends when a side is dead)")
    ap.add_argument("--side0", default="Random", help="faction of ai0: Armada, Cortex, Legion or Random (fix the matchup to compare)")
    ap.add_argument("--side1", default="Random", help="faction of ai1")
    ap.add_argument("--speed", type=float, default=60.0, help="times real time at most; 1: as a person plays it, where late orders show (seat.rs `STAY`)")
    ap.add_argument("--bonus1", type=int, default=None, help="the lobby's bonus for ai1 in percent, 0-100; left out: `bonus_of`")
    ap.add_argument("--startpostype", type=int, default=2, help="0 fixed, 2 choose in game (every 1v1 replay)")
    ap.add_argument("--air", default="", help="the air raid scenario: fighters,bombers,from minute,full at minute,seconds between runs")
    ap.add_argument("--nukes", default="", help="the nuke scenario: silos,from minute,full at minute,seconds between salvos")
    ap.add_argument("--snipers", default="", help="the snipers: how many,from minute,seconds until the party is whole again")
    ap.add_argument("--hills", default="", help="Fatboys and Vanguards on hilltops: how many of each,from minute,seconds until the lost come back")
    ap.add_argument("--ridge", default="", help="long-range guns behind an impassable ridge: how many of each of GUNS,from minute,seconds until the lost come back")
    args = ap.parse_args()
    args.out = os.path.abspath(args.out)  # the engine runs inside out/, so a relative script path breaks

    os.makedirs(args.out, exist_ok=True)
    harness = os.path.join(os.path.dirname(os.path.abspath(__file__)), "harness")
    shutil.copytree(harness, args.out, dirs_exist_ok=True)
    if scenario(args):
        shutil.copytree(os.path.join(os.path.dirname(harness), "air_raid"), args.out, dirs_exist_ok=True)
    with open(os.path.join(args.out, "springsettings.cfg"), "a") as f:
        f.write(air_settings(args) if scenario(args) else "")
        f.write("HarnessMaxFrames = %d\n" % int(args.game_minutes * 60 * 30))
        f.write("HarnessSpeed = %g\n" % args.speed)
        # BAR turns off "the user widget most likely to blame" at 80% of LuaUI's memory, and only user widgets can be
        # blamed: the harness went (rs278, f=22944), and with it the STOP, the quit at game over and the results
        f.write("UserWidgetMemoryLimits = 0\n")
        f.write(own_core(os.cpu_count() or 1))
    seed_widgets(args.out)
    script =os.path.join(args.out, "script.txt")
    with open(script, "w") as f:
        f.write(make_script(args))
    # ANV_TAPE: Anarva records its decision tape (core-rs/src/tape.rs) for the whole game, tape_<team>.txt here, so
    # every decision can be replayed offline (core-rs/examples/decide.rs)
    # (a tape of a long game is ~1 GB: in a game of many Anarvas only the teams named in ANV_TAPE_TEAMS record)
    env = dict(os.environ, SPRING_DATADIR=BAR_DATA, ANV_TAPE=str(args.game_minutes), ANV_TAPE_TEAMS=args.tape_teams)
    log = open(os.path.join(args.out, "stdout.txt"), "w")
    t0 = time.time()
    # below normal: a test game gives the CPU up to the owner's own BAR (owner, 2026-12-16: "last time i played a real
    # game performance was total shit"); headless, it only runs slower, the frames it plays are the same
    flags = getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0)
    p = subprocess.Popen([ENGINE, "--write-dir", os.path.abspath(args.out), script],
                         env=env, stdout=log, stderr=subprocess.STDOUT, cwd=args.out, creationflags=flags)
    # a hang: the AI writes its tape out at every update (core-rs/src/tape.rs `frame`), so a tape that stops growing while
    # the game runs is a game stopped inside the AI's update; the engine waits on the AI, the harness widget can't read
    # STOP, and only a kill ends it. Told apart from a slow frame by HANG_S, a tool setting (the slowest update of a
    # whole game: 248 ms, gate11 replayed f=30587); gate20 hung at f=32702 (18:10) and waited on a wall-clock STOP it
    # could never read
    HANG_S = 120
    tape = os.path.join(args.out, "tape_0.txt")
    stop_at = t0 + args.minutes * 60 if args.minutes > 0 else None
    size, since, stopped = -1, time.time(), False
    while p.poll() is None:
        time.sleep(5)
        now = time.time()
        if stop_at is not None and now >= stop_at and not stopped:
            # through the harness, never a kill: the widget quits on LuaUI/STOP and the engine writes the demo, the
            # infolog and the tape whole (a kill left 0-byte demos that could never be replayed: smk368/369, swe432/435)
            open(os.path.join(args.out, "LuaUI", "STOP"), "w").close()
            print("wall-clock limit: STOP written, waiting for the game to quit", flush=True)
            stopped = True
        n = os.path.getsize(tape) if os.path.exists(tape) else -1
        if n != size:
            size, since = n, now
        elif n > 0 and now - since >= HANG_S:
            last = "?"
            with open(tape, "rb") as f:
                f.seek(max(0, n - 4096))
                for line in f.read().decode("utf-8", "replace").splitlines():
                    if line.startswith("F "):
                        last = line[2:]
            msg = f"HUNG: the tape stopped at update {last} for {HANG_S} s, {hung_in(args.out)}; killed (the demo is lost)"
            print(msg, flush=True)
            # kept beside the game for swing.py and overview.py, which don't see this output
            with open(os.path.join(args.out, "HUNG"), "w") as f:
                f.write(msg + "\n")
            p.kill()
            p.wait()
            break
    print(f"exit={p.returncode} wall={time.time() - t0:.0f}s")


if __name__ == "__main__":
    main()
