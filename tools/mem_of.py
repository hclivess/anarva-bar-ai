"""The memory games of a real game's code: its Brain, played in today's world model, on the same map, at least 4 seeds.

The `diverge` gate (tools/diverge.py) sets a real game against memory games of the same code. A real game is played
with the Brain of its commit (`runs/<run>/code.json`); the world model goes on changing after it, and a divergence is
answered by fixing the world (CLAUDE.md: "Check the world against the truth ... Extend the model where it is wrong").
So the memory games are that commit's Brain (core-rs/src/brain and the rest of core-rs) with the world files of the
working tree laid over it (WORLD), and they are named by both trees: runs/sim/mem_<brain>_<world>_<seed>. A changed world
makes a new set; an unchanged one is read again, never replayed.

    python -I tools/mem_of.py runs/v1a64                 # the memory games for v1a64's code on v1a64's map
    python -I tools/mem_of.py runs/v1a64 --seeds 4       # how many (never fewer than 4: owner, 2026-12-17)

The checkout is a git worktree in the scratch directory given by --work (outside the repo, holding no links into runs:
`git worktree remove --force` deletes through a link, which lost rs275), built with its own CARGO_TARGET_DIR under
core-rs/target/mem so a second build of the same code is incremental. The worktree is removed after the build.
"""
import argparse
import glob
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# the world model: what plays the engine, the units and BARb in memory; everything else in core-rs is the Brain
WORLD = ["core-rs/src/world.rs", "core-rs/src/play.rs", "core-rs/src/host.rs", "core-rs/src/tape.rs",
         "core-rs/src/engine.rs", "core-rs/examples/play.rs"]
BARB = r"C:\Hry\Beyond-All-Reason\data\engine\recoil_2026.09.03\AI\Skirmish\BARb\stable"
MINUTES = "36"   # as the install gate's game (tools/gate.py)


def git(*a, cwd=ROOT):
    return subprocess.run(["git", *a], cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def world_id():
    """the working tree's world files, hashed: a new id whenever the world model changes"""
    h = hashlib.sha1()
    for f in WORLD:
        p = os.path.join(ROOT, f)
        h.update(f.encode())
        if os.path.exists(p):
            h.update(open(p, "rb").read().replace(b"\r\n", b"\n"))
    return h.hexdigest()[:7]


def brain_id(commit):
    return git("rev-parse", f"{commit}:core-rs")[:7]


def map_of(run):
    """the map's name from the real game's infolog"""
    f = os.path.join(run, "g00", "infolog.txt")
    for line in open(f, encoding="utf-8", errors="replace"):
        m = re.search(r"map: (.+?)\s*$", line)
        if m:
            return m.group(1).strip().lower()
    return None


def game_of(run):
    """the game's version the real game ran (`infologVersionTags:...,game=Beyond All Reason test-32279-1d0dc3b,...`): the
    tape carries the unit facts and move types as that version had them. v1a35's tape (test-32189) numbered the move
    types one lower above 18 than v1a59-v1a68's (test-32279), and the plan on it saw a far extractor the real game did not:
    a bot lab and Hammers in every memory game, a vehicle plant and Blitzes in every real one"""
    f = os.path.join(run, "g00", "infolog.txt")
    for line in open(f, encoding="utf-8", errors="replace"):
        m = re.search(r"infologVersionTags:.*?game=([^,]+)", line)
        if m:
            return m.group(1).strip()
    return None


def newest_game():
    """the game's version of the newest real game with a code.json: what the next real game plays"""
    best = None
    for c in glob.glob(os.path.join(ROOT, "runs", "*", "code.json")):
        r = os.path.dirname(c)
        if os.path.exists(os.path.join(r, "g00", "infolog.txt")) and (best is None or os.path.getmtime(c) > os.path.getmtime(best)):
            best = c
    return game_of(os.path.dirname(best)) if best else None


def tape_for(run):
    """a tape of the same map and game version: the run's own when it recorded one, else the newest real run on that map
    and version that did (`game_of`)"""
    own = os.path.join(run, "g00", "tape_0.txt")
    if os.path.exists(own):
        return own
    mp = map_of(run)
    best = None
    for t in glob.glob(os.path.join(ROOT, "runs", "*", "g00", "tape_0.txt")):
        r = os.path.dirname(os.path.dirname(t))
        try:
            if map_of(r) == mp and game_of(r) == game_of(run) and (best is None or os.path.getmtime(t) > os.path.getmtime(best)):
                best = t
        except OSError:
            continue
    return best


def sets(run):
    """(brain, world, glob of its memory games)"""
    commit = json.load(open(os.path.join(run, "code.json")))["commit"]
    b, w = brain_id(commit), world_id()
    return commit, b, w, os.path.join(ROOT, "runs", "sim", f"mem_{b}_{w}_*")


def make(run, seeds=4, work=None):
    commit, b, w, pat = sets(run)
    have = [p for p in glob.glob(pat) if os.path.isdir(p) and os.path.exists(os.path.join(p, "g00", "infolog.txt"))]
    if len(have) >= seeds:
        print(f"mem_of: {len(have)} memory games of brain {b} in world {w} already there")
        return pat
    tape = tape_for(run)
    if not tape:
        print(f"mem_of: no tape of {map_of(run)}: no memory games")
        return None
    work = work or tempfile.mkdtemp(prefix="memof_")
    wt = os.path.join(work, f"wt_{b}")
    if os.path.exists(wt):
        subprocess.run(["git", "worktree", "remove", wt], cwd=ROOT)
    git("worktree", "add", "--detach", wt, commit)
    try:
        for f in WORLD:
            src = os.path.join(ROOT, f)
            if os.path.exists(src):
                shutil.copyfile(src, os.path.join(wt, f))
        env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(ROOT, "core-rs", "target", "mem"))
        build = lambda: subprocess.run(["cargo", "build", "-q", "--release", "--example", "play"],
                                       cwd=os.path.join(wt, "core-rs"), env=env, capture_output=True, text=True)
        r = build()
        if r.returncode:
            # the driver (examples/play.rs) also reads the Brain's own gate counters, which an older Brain may lack
            # (v1a64's 238c567 has no `dear`): today's world under the commit's own driver. The world, the units and
            # BARb's hosting are src/; the driver only steps them and tells the gates
            git("checkout", commit, "--", "core-rs/examples/play.rs", cwd=wt)
            print("mem_of: today's driver does not build with this Brain; the commit's own driver over today's world")
            r = build()
        if r.returncode:
            print(f"mem_of: brain {b} does not build in world {w}:\n" + (r.stderr or r.stdout)[-1500:])
            return None
        exe = os.path.join(ROOT, "runs", "sim", f"play_mem_{b}_{w}.exe")
        shutil.copyfile(os.path.join(env["CARGO_TARGET_DIR"], "release", "examples", "play.exe"), exe)
    finally:
        subprocess.run(["git", "worktree", "remove", "--force", wt], cwd=ROOT, capture_output=True)
    # the world reads the game's unit files from `<core-rs>/../ref/game/units`, the path fixed at the build
    # (`build::UNIT_FILES`): the worktree is gone, so a plain copy of ref/game (6 MB, no link: a link would be deleted
    # through, see above) stands where the exe looks. Without it every memory game of 238c567 stopped at frame 0
    # (`no unit files in .../wt_238c567/core-rs/../ref/game/units`)
    ref = os.path.join(wt, "ref", "game")
    if not os.path.isfile(os.path.join(ref, "units", "armcom.lua")):
        shutil.copytree(os.path.join(ROOT, "ref", "game"), ref, dirs_exist_ok=True)
    procs = []
    for s in range(seeds):
        out = os.path.join(ROOT, "runs", "sim", f"mem_{b}_{w}_{s}")
        if os.path.exists(os.path.join(out, "g00", "infolog.txt")):
            continue
        log = open(out + ".log", "w")
        procs.append(subprocess.Popen([exe, tape, out, "--teams", "2", "--minutes", MINUTES, "--barb", BARB,
                                       "--seed", str(s), "--barb-seed", str(s)], cwd=ROOT, stdout=log, stderr=log))
    for p in procs:
        p.wait()
    done = [p for p in glob.glob(pat) if os.path.exists(os.path.join(p, "g00", "infolog.txt"))]
    print(f"mem_of: {len(done)} of {seeds} memory games of brain {b} in world {w} on {os.path.relpath(tape, ROOT)}")
    if len(done) < seeds:
        print(f"mem_of: the rest stopped; their reason is in runs/sim/mem_{b}_{w}_<seed>.log")
    return pat


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--seeds", type=int, default=4)
    ap.add_argument("--work", help="scratch directory for the worktree")
    a = ap.parse_args()
    return 0 if make(a.run, max(4, a.seeds), a.work) else 1


if __name__ == "__main__":
    sys.exit(main())
