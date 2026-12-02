"""The AI's time at scale, offline: replays recorded large games through the current code (`decide`) and fails when
a frame holds the AI past the engine's frame time.

Owner, 2026-12-02: "after you resolve it we need a performance test so it never crawls back" - rs266 (59 minutes, ~450
units) froze the owner's game: the AI took 680 s of a game minute at 58:00; replayed offline at 37:00 it still took
54 s a game minute, the builders' lab pick walking every extractor spot ~24k times a minute.

The limit is an engine fact, not a pick: the engine runs 30 frames a second, so a frame has 1000/30 ms in all, and an
AI frame longer than that stalls the game by itself (the engine's own work comes on top). Each `[ANV-TIME]` line gives
the minute's slowest frame (`worst`) and the frames over that time (`over`); the check fails on any frame over.

    python tools/perf_check.py                      # the default set: rs266, both teams, to the end
    python tools/perf_check.py runs/rs266/g00:1 --to 40:00

Run before every install that touches the brain (CLAUDE.md §3). Builds `decide` in target/tools2 (never the
release target a game may hold).
"""
import argparse
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORE = os.path.join(ROOT, "core-rs")
FPS = 30  # engine fact: frames per game second
FRAME_MS = 1000.0 / FPS

# the largest recorded games, by units at their end: rs266 is the game that froze (both teams are Anarvā)
DEFAULT = ["runs/rs266/g00:1", "runs/rs266/g00:0"]

LINE = re.compile(r"f=(\d+) ms per minute: .*?total=(\d+) own=(\d+) enemies=(\d+) worst=(\d+) over=(\d+)")
# the minute's worst frame by its own jobs (ms/calls in that frame alone), most first
WORST_JOBS = re.compile(r"f=(\d+) ms per minute: .*worst_jobs=(\S*)")


def build():
    env = dict(os.environ, CARGO_TARGET_DIR="target/tools2")
    subprocess.run(["cargo", "build", "-q", "--release", "--example", "decide"], cwd=CORE, env=env, check=True)
    exe = os.path.join(CORE, "target", "tools2", "release", "examples", "decide")
    return exe + (".exe" if os.name == "nt" else "")


def run(exe, game, to):
    path, _, team = game.partition(":")
    args = [exe, os.path.join(ROOT, path), "--team", team or "0", "--grep", "ANV-TIME"]
    if to:
        args += ["--to", to]
    t0 = time.time()
    out = subprocess.run(args, cwd=CORE, capture_output=True, text=True, errors="replace").stdout
    rows = [tuple(int(x) for x in m.groups()) for m in map(LINE.search, out.splitlines()) if m]
    # each minute's parts (`jobs ms/calls: name=ms/calls ...`), to name what a slow minute spent its time on
    parts = {}
    worst_jobs = {int(m.group(1)): m.group(2) for m in map(WORST_JOBS.search, out.splitlines()) if m}
    for l in out.splitlines():
        m = re.search(r"f=(\d+) jobs ms/calls: (.*)", l)
        if m:
            parts[int(m.group(1))] = sorted(((int(ms), int(n), k) for k, ms, n in re.findall(r"(\S+)=(\d+)/(\d+)", m.group(2))), reverse=True)
    return rows, parts, worst_jobs, time.time() - t0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("games", nargs="*", default=DEFAULT, help="run dir[:team]")
    ap.add_argument("--to", help="stop at a game time (m:ss)")
    a = ap.parse_args()
    exe = build()
    failed = False
    for game in a.games:
        rows, parts, worst_jobs, secs = run(exe, game, a.to)
        if not rows:
            print(f"{game}: no [ANV-TIME] lines (no tape?)")
            failed = True
            continue
        bad = [r for r in rows if r[5] > 0]
        worst = max(rows, key=lambda r: r[4])
        heavy = max(rows, key=lambda r: r[1])
        print(f"{game}: {len(rows)} minutes replayed in {secs:.0f} s; slowest frame {worst[4]} ms at "
              f"{worst[0] / FPS / 60:.0f}:00; heaviest minute {heavy[1] / 1000:.1f} s of AI at {heavy[0] / FPS / 60:.0f}:00 "
              f"({heavy[2]} ours, {heavy[3]} theirs)")
        for f, total, own, en, w, over in bad:
            print(f"  {f / FPS / 60:5.0f}:00  total={total / 1000:6.1f} s  worst={w:4d} ms  over={over:4d} frames "
                  f"(> {FRAME_MS:.1f} ms)  own={own} enemies={en}")
            jobs = worst_jobs.get(f, "").split(",")[:5]
            if jobs and jobs[0]:
                print(f"         worst frame: {' '.join(jobs)}")
        top = parts.get(heavy[0], [])[:12]
        if top:
            print(f"  heaviest minute's parts (ms/calls): " + " ".join(f"{k}={ms}/{n}" for ms, n, k in top))
        failed |= bool(bad)
    print("FAIL" if failed else "PASS")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
