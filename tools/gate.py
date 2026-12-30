"""The install gate: nothing is installed that has not passed every gate on this code.

Owner, 2026-12-09: "any other gates you would recommend? it is the only thing that keeps you grounded, instructions
generally dont help, only retroactive gates" / "add them".

    python -I tools/gate.py            # build, play 36 minutes in memory, the every gate, perf_check
    python -I tools/gate.py --set      # the same, and on a PASS the in-memory game's counts become the new bar

Steps, every failure told in one run (a step is skipped only when the build or the game it reads failed):
  0. `comment_gate.py` (every part of the decision tree commented) and `line_gate.py` and `decider_gate.py` (each decision weighed in its one decider; no trip in the Brain timed along
     the straight line: the owner, 2026-12-15, "a new hard gate against walking in straight lines")
  0b. `cargo test --release --lib` in core-rs: every failure fixed has a test that fails when it comes back (owner,
     2026-12-22: "can you add a test so this failure doesnt creep back in? you should add a rule to alway sdo that").
     Until then the 42 tests there were run by hand or not at all. Beside it `tools/tool_tests.py`: the same for the tools
  1. `cargo build --release` in core-rs (the library that is installed) and the in-memory game (`examples/play`)
  2. a 36-minute in-memory game on the tape of TAPE -> runs/sim/gate: we play team 0, and team 1 is BARb itself, hosted
     from the engine's own library (BARB) on the side the tape's start script gives it, as in every real game
  2b. that game ends in our win before MINUTES. Until 2026-12-11 the gate's game was played against our own Brain, and
     the hosted BARb's lab was held by its own builders (sim vb42e: army 480 metal at 12:00 against the real BARb's
     4,565 in v1a42), so every in-memory "win" was against an opponent that does not exist (owner, 2026-12-11: "you
     have a vast discrepancy between how you play in memory and in normal games, you are missing something big")
  3. `gates.py runs/sim/gate`: every gate on that game, each fault told once. A stop gate, or a decision gate held at 0,
     alone refuses, set against the same-map 1v1 winners' games up to the same moment (the economy, the army and both
     build orders; `compare` fails without them); the other gates are work, the furthest above their bar first
  3c. memory against the real game (owner, 2026-12-18: "memory divergence doesnt have any gates? add gates on both
     metal, energy and any other divergence"): the newest real games, all of one code, against at least 4 memory games
     of that code in today's world on their map (`mem_of.py`, made here when missing): any quantity of `diverge.py`
     (metal, energy, army, buildings, units, extractors, constructors, labs, kills, losses, stalls, the army's modes,
     every [ANV-*] tag's rate) outside every memory game refuses. A divergence is answered in the world model, which
     makes a new memory set; the Brain is judged in memory only while memory plays the real game
  4. `perf_check.py` on the gate tape and on the 8v8 tape (CLAUDE.md: no frame over 33 ms, no part 390 times a
     minute)
On a PASS it writes runs/gate_stamp.json. `tools/install.ps1` refuses to install unless that stamp says pass and is
newer than every source file of core-rs, except with `-Latest` (the owner's standing word, 2026-12-23).

TAPE, MINUTES and PERF are tool settings (which recorded game the gates run on); TAPE must be of the game version the
newest real game ran (`tape_step`).
"""
import glob

import json

import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# v1a68 since 2026-12-18: v1a35's (game test-32189) numbered the move types one lower above 18 than the real games now
# played (test-32279); on it every memory game opened with a bot lab and Hammers, every real one with a vehicle plant and
# Blitzes (`tape_step` refuses a tape of an older game than the newest real game's)
# v1a79 since 2026-12-22: the real games moved from test-32279 to test-32317; v1a79 is the first one finished on it
TAPE = os.path.join("runs", "v1a79", "g00", "tape_0.txt")
MINUTES = "36"   # the win is due by then (30, +20%: the owner, 2026-12-14, "you are allowed to losen all gates by 20%")
# v1a42 since 2026-12-10 (the owner's choice): v1a04's tape has no answer for what the opening asks now, so its replay
# left the recorded game in minute 2. It covers 21 minutes where v1a04 covered 41: the next longer real game replaces it.
PERF = ["runs/v1a42/g00:0", "--to", "21:00"]
# and a team game: the 1v1 tape alone passed while the 8v8 g8v8b crawled live (owner, 2026-12-10: "you dont mind that the
# "running" game is completely fucked? despite your stupid smartass perf gate"). 1,127 of theirs and 153 of ours by 22:00:
# what grows with the units on the map shows here and not on a 1v1
PERF_TEAM = ["runs/g8v8b/g00:0", "--to", "22:00"]
STAMP = os.path.join(ROOT, "runs", "gate_stamp.json")
# the opponent of the real games: BARb from the engine run_match.py starts (recoil_2026.09.03)
BARB = r"C:\Hry\Beyond-All-Reason\data\engine\recoil_2026.09.03\AI\Skirmish\BARb\stable"
# the opponent the owner plays and the memory games meet: BARb `hard_aggressive`. The gate tape's script holds
# `profile=hard`, so the gate's game met plain hard while it was called hard_aggressive (runs/sim/gate/g00/infolog_t1.txt
# `script\hard\init.as`, 2026-12-21; owner: "you still had only hard even though you 'fixed it'")
BARB_PROFILE = "hard_aggressive"

def barb_profile_ok():
    """BARb in the in-memory game loaded BARB_PROFILE: read from its own load line, never from the setting"""
    try:
        log = open(os.path.join(ROOT, "runs", "sim", "gate", "g00", "infolog_t1.txt"), encoding="utf-8", errors="replace").read()
    except OSError as e:
        print(f"   no BARb infolog: {e}")
        return False
    got = re.findall(r"Load script: \S*script\\(\w+)\\init\.as", log)
    print(f"   BARb loaded: {', '.join(sorted(set(got))) or 'nothing'} (wanted {BARB_PROFILE})")
    return bool(got) and all(g == BARB_PROFILE for g in got)



def won():
    """the in-memory game ended in team 0's win: its summary's `game over ... winners=0` line"""
    try:
        txt = open(os.path.join(ROOT, "runs", "sim", "gate", "g00", "play.txt"), encoding="utf-8", errors="replace").read()
    except OSError as e:
        print(f"   no summary: {e}")
        return False
    end = [ln for ln in txt.splitlines() if ln.startswith("game over")]
    # a hard gate that ended the game early is named with its unit and order: read as 'no end' it hid the churn stop at
    # 13:17 of the gate game (2026-12-11), and the cause was looked for in the 30 minutes that never ran
    try:
        log = open(os.path.join(ROOT, "runs", "sim", "gate", "g00", "infolog.txt"), encoding="utf-8", errors="replace").read()
    except OSError:
        log = ""
    stops = [ln.split("] ", 2)[-1] for ln in log.splitlines() if "[HARNESS] STOP" in ln or "[ANV-CHURN]" in ln or "[ANV-UNFINISHED]" in ln or "[ANV-OUTSIDE]" in ln or "[HARNESS] idle" in ln or "[ANV-DITHER]" in ln or "[ANV-REPEAT]" in ln]
    for ln in stops[:3]:
        print("   " + ln[:230])
    print("   " + (end[-1] if end else f"no end within {MINUTES} minutes: BARb stands"))
    return bool(end) and end[-1].rsplit("winners=", 1)[-1].split(",") == ["0"]


def step(name, cmd, cwd=ROOT, env=None, show=12):
    t = time.time()
    r = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    tail = [ln for ln in (r.stdout + r.stderr).splitlines() if ln.strip()][-show:]
    print(f"== {name}: {'ok' if r.returncode == 0 else 'FAIL'} ({time.time() - t:.0f} s)")
    for ln in tail:
        print("   " + ln[:230])
    return r.returncode == 0


def real_batch():
    """the newest real games of one code: every runs/*/code.json whose core-rs tree is the newest one's"""
    runs = []
    for c in glob.glob(os.path.join(ROOT, "runs", "*", "code.json")):
        try:
            j = json.load(open(c))
            # a test game with one leader for the side is not what the memory games play
            if not j.get("one_leader"):
                runs.append((j.get("at", ""), j["commit"], os.path.dirname(c)))
        except (OSError, ValueError, KeyError):
            continue
    if not runs:
        return []
    tree = lambda c: subprocess.run(["git", "rev-parse", f"{c}:core-rs"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    runs.sort()
    last = tree(runs[-1][1])
    return [r for _, c, r in runs if os.path.exists(os.path.join(r, "g00", "infolog.txt")) and tree(c) == last]


def diverge_step(py):
    batch = real_batch()
    if not batch:
        print("== memory against the real game: FAIL (no real game with its code.json)")
        return False
    return (step(f"memory games of the real games' code ({os.path.basename(batch[-1])})",
                 py + ["tools/mem_of.py", batch[-1]], show=6)
            and step(f"memory against the real game ({len(batch)} real game(s))",
                     py + ["tools/diverge.py", "--check", "--mem", mem_glob(batch[-1])] + batch, show=30))


def tape_step():
    """the gate's tape is of the game version the newest real game ran: a memory game on an older version's facts plays
    another game (v1a35's tape against v1a59-v1a68, `mem_of.game_of`)"""
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import mem_of
    have, want = mem_of.game_of(os.path.dirname(os.path.dirname(os.path.join(ROOT, TAPE)))), mem_of.newest_game()
    ok = have is not None and have == want
    print(f"== the gate's tape is of the real games' version: {'PASS' if ok else 'FAIL'} (tape {have}, newest real game {want})")
    return ok


def mem_glob(run):
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import mem_of
    return mem_of.sets(run)[3]


def run_all(steps):
    """every step run in order, each (name, the steps it reads from, its check), and the names that did not pass. One
    that failed hides nothing after it: stopping at the first, n40's failing calls gate left the 36-minute game, the stop
    gates and perf_check untold for 20 versions (owner, 2026-12-23: "optimize gates and rework tools and gates whenever
    needed"). Only a step whose own source failed is skipped, and counts as not passed: a stamp still needs every one"""
    fails = []
    for name, needs, check in steps:
        lost = [n for n in needs if n in fails]
        if lost:
            print(f"== {name}: NOT RUN (needs {', '.join(lost)})")
        if lost or not check():
            fails.append(name)
    return fails


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if os.path.exists(STAMP):
        os.remove(STAMP)   # no stamp stands while the gates run or after one fails
    core = os.path.join(ROOT, "core-rs")
    env = dict(os.environ, CARGO_TARGET_DIR="target/tools3")
    py = [sys.executable, "-I"]
    exe = os.path.join(core, "target", "tools3", "release", "examples", "play.exe")
    fails = run_all([
        # every part of the decision tree carries a comment (owner, 2026-12-10: "EVERY PART OF THE DECISION TREE MUST HAVE
        # A COMMENT OTHERWISE YOU WILL RUN IN CIRCLES")
        ("comment", (), lambda: step("comment gate (every part of the decision tree commented)", py + ["tools/comment_gate.py"], show=12)),
        # what the record itself leaves open (owner, 2026-12-29: "please build a more comprehensive logic system")
        ("logic", (), lambda: step("the logic of the record (remark, finding, change, test, game)", py + ["-X", "utf8", "tools/logic.py", "check"], show=24)),
        ("line", (), lambda: step("line gate (no trip timed along the straight line)", py + ["tools/line_gate.py"], show=12)),
        ("decider", (), lambda: step("decider gate (each decision weighed in its one decider)", py + ["tools/decider_gate.py"], show=12)),
        ("tape", (), tape_step),
        ("tests", (), lambda: step("tests (no fixed failure is back)", ["cargo", "test", "-q", "--release", "--lib"], core, env, 12)),
        ("tool tests", (), lambda: step("tests of the tools (no fixed failure is back)", py + ["tools/tool_tests.py"], show=12)),
        # no question or part 390 times a game minute, told before the game in memory is played and whatever it ends in
        # (owner, 2026-12-22: "a gate should catch this")
        ("calls", (), lambda: step("calls gate (nothing 390 times a game minute, on a late game)", py + ["tools/calls_gate.py"], show=45)),
        ("library", (), lambda: step("build the library", ["cargo", "build", "-q", "--release"], core, show=6)),
        ("play", (), lambda: step("build the in-memory game", ["cargo", "build", "-q", "--release", "--example", "play"], core, env, 6)),
        ("game", ("play",), lambda: step(f"{MINUTES} minutes in memory", [exe, os.path.join("..", TAPE), os.path.join("..", "runs", "sim", "gate"),
                                    "--teams", "2", "--minutes", MINUTES, "--barb", BARB, "--barb-profile", BARB_PROFILE], core, show=1)),
        ("barb profile", ("game",), lambda: barb_profile_ok() or print(f"== refused: BARb did not load {BARB_PROFILE}")),
        ("won", ("game",), lambda: print("== the in-memory game won against hosted BARb") or won()),
        # the owner's stop gates on the in-memory game, each alone refusing (CLAUDE.md: "Each alone refuses the install"),
        # every failure printed against the real players' games up to the same moment (owner, 2026-12-10: "EACH TIME YOU
        # FAIL ANY OF THE GATES AND DO NOT COMPARE THE REPLAY UP TO THAT POINT TO A REAL PLAYER, YOU ARE FIRED")
        # One report since 2026-12-23 (owner: "consolidate the gates, tests and claude.md"): two steps judged the game
        # twice and told every stop-gate fault twice; what refuses is the same
        ("gates", ("game",), lambda: step("every gate on that game (compared with the players)",
                                          py + ["tools/gates.py", "runs/sim/gate"]
                                          + (["--set"] if "--set" in sys.argv else []), show=200)),
        ("diverge", (), lambda: diverge_step(py)),
        ("perf", (), lambda: step("perf_check", py + ["tools/perf_check.py"] + PERF, show=6)),
        ("perf 8v8", (), lambda: step("perf_check (8v8)", py + ["tools/perf_check.py"] + PERF_TEAM, show=6)),
        # the installed version in the real engine at 1x, where a brain that freezes shows (owner, 2026-12-30: "you need to add a
        # normal speed game to your testing pipeline with these tests"); last, as nothing may run beside it
        ("normal speed", (), lambda: step("28 minutes at normal speed (the installed version)", py + ["tools/speed1.py"], show=16)),
    ])
    ok = not fails
    if ok:
        json.dump({"pass": True, "at": time.strftime("%Y-%m-%d %H:%M:%S")}, open(STAMP, "w"))
        print("GATE PASS: stamped, install may run")
    else:
        print(f"GATE FAIL ({len(fails)}): {', '.join(fails)}: nothing stamped, install will refuse")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
