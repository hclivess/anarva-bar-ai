"""The AI's time at scale, offline: replays recorded large games through the current code (`decide`) and fails when
a frame holds the AI past the engine's frame time.

Owner, 2026-12-02: "after you resolve it we need a performance test so it never crawls back" - rs266 (59 minutes, ~450
units) froze the owner's game: the AI took 680 s of a game minute at 58:00; replayed offline at 37:00 it still took
54 s a game minute, the builders' lab pick walking every extractor spot ~24k times a minute.

The limit is an engine fact, not a pick: the engine runs 30 frames a second, so a frame has 1000/30 ms in all, and an
AI frame longer than that stalls the game by itself (the engine's own work comes on top). Each `[ANV-TIME]` line gives
the minute's slowest frame (`worst`) and the frames over that time (`over`); the check fails on any frame over.

A fast frame that decides nothing passes that test too: a pick cut every frame at the same place left the commander idle
2 minutes and the frames light (vfy274, 2026-12-02). So the check also fails on a minute the live game picked in
(`[ANV-PICK]` in its infolog) where the replay neither picked nor took a planned job (`[ANV-PLAN] next as planned`).

    python tools/perf_check.py                      # the default set: rs266, both teams, to the end
    python tools/perf_check.py runs/rs266/g00:1 --to 40:00
    python tools/perf_check.py runs/rs273/g00:0 runs/rs266/g00:1 --to 30:00 --cost   # what one look costs

`--cost` replays with `ANV_FRAMES` set (each frame's ms and its counted looks, `[ANV-FRAME]`) and measures what one
look of each kind costs: the frame's ms past its fixed part (the intercept of a least-squares fit of ms on the counts)
over the count, on the frames where that kind is more than half the work, at the 99th percentile of looks. A frame's ceiling
counts looks at `LOOK_MS`/`ARMY_MS` (core-rs/src/brain/budget.rs); it fails when a replay measures more than those.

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
FRAME_MS = 1.2 * 1000.0 / FPS   # no frame longer (33.3 ms, +20%: the owner, 2026-12-14, "you are allowed to losen all
# gates by 20%"; the limits below are 20% up by the same word)
# the owner's bound on any part's calls a game minute (2026-12-08); a tool setting, not a decision
CALLS_MAX = 15600
# no part more than once a frame on the minute (owner, 2026-12-10: "NOTHING EVER UNDER 1 PER FRAME"), and all parts
# together at most 35,000 calls a game minute (owner, 2026-12-10: "NOT MORE THAN 250 WHATEVER PER SECOND", +20% on
# 2026-12-14 to 18,000, then owner, 2026-12-15: "move it form 18000 to 35000"); nested parts
# (`mex.walk`, `walk_len@mex.walk`) count under each name they carry. Tool settings, not decisions
PART_MAX = 72 * FPS
ALL_MAX = 35000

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
    args = [exe, os.path.join(ROOT, path), "--team", team or "0", "--grep", "ANV-TIME,ANV-PICK,ANV-PLAN,ANV-SEARCH"]
    if to:
        args += ["--to", to]
    t0 = time.time()
    done = subprocess.run(args, cwd=CORE, capture_output=True, text=True, errors="replace")
    out = done.stdout
    # the engine's time, as the game measured it (tape `T` lines): a tape without it replays every engine answer free,
    # and its frames read short of the game's (vfy276 f=72: 25 ms replayed, 57 live)
    # which clock the frames were timed by: the replaying thread's own cycles (`core-rs/src/clock.rs`), so the owner's
    # game running beside it isn't counted as ours, or the wall clock where there is no thread counter
    clock = re.search(r"timed by .*", done.stderr)
    print(f"{game}: frames {clock.group(0) if clock else 'timed by the wall clock'}")
    eng = re.search(r"engine time charged as the game measured it: (\d+) ms", done.stderr)
    engine_ms = int(eng.group(1)) if eng else None
    rows = [tuple(int(x) for x in m.groups()) for m in map(LINE.search, out.splitlines()) if m]
    # each minute's parts (`jobs ms/calls: name=ms/calls ...`), to name what a slow minute spent its time on
    parts = {}
    worst_jobs = {int(m.group(1)): m.group(2) for m in map(WORST_JOBS.search, out.splitlines()) if m}
    for l in out.splitlines():
        m = re.search(r"f=(\d+) jobs ms/calls: (.*)", l)
        if m:
            parts[int(m.group(1))] = sorted(((int(ms), int(n), k) for k, ms, n in re.findall(r"(\S+)=(\d+)/(\d+)", m.group(2))), reverse=True)
    picks = {}
    # a decision is a fresh search or the planned next job taken (`[ANV-PLAN] next as planned`): a builder walking its
    # plan is deciding, not frozen (rs275 minute 4 after the upkeep fix: three builders, all on their plans)
    for m in re.finditer(r"\[ANV-PICK\] f=(\d+)|\[ANV-PLAN\] f=(\d+) u=\d+ next as planned", out):
        m = re.match(r".*?(\d+)", m.group(1) or m.group(2))
        picks[int(m.group(1)) // (FPS * 60)] = picks.get(int(m.group(1)) // (FPS * 60), 0) + 1
    # and a weighing that ended without a job (helping, reclaim): the minute's ended searches (`[ANV-SEARCH] m= total=`,
    # the passes over a waiting builder whose inputs had not changed not among them). Counted by picks alone, a commander
    # that weighed twice in minute 26 and kept helping read as frozen (gate14 replayed after the waiting builder's key)
    for m in re.finditer(r"\[ANV-SEARCH\] m=(\d+) total=(\d+)", out):
        picks[int(m.group(1))] = picks.get(int(m.group(1)), 0) + int(m.group(2))
    # the engine questions each game minute (`[ANV-ASK]`) and every one asked again for the answer it had
    asked = {int(m.group(1)): int(m.group(2)) for m in re.finditer(r"\[ANV-ASK\] m=(\d+) asked=(\d+)", done.stderr)}
    # the questions asked again for the answer they had, and the units in use, each minute (`units=`: ours and the enemy's
    # known, the minute's mean)
    repeats = {int(m.group(1)): int(m.group(2)) for m in re.finditer(r"\[ANV-ASK\] m=(\d+) asked=\d+ again=(\d+)", done.stderr)}
    units = {int(m.group(1)): float(m.group(2)) for m in re.finditer(r"\[ANV-ASK\] m=(\d+) .*?units=(\d+)", done.stderr)}
    asked = (asked, repeats, units)
    again = {}
    for m in re.finditer(r"\[ANV-ASK-AGAIN\] m=(\d+) ?(.*)", done.stderr):
        for name, a, k in re.findall(r"(\S+?)@\S*=(\d+)/(\d+)", m.group(2)):
            x = again.setdefault(name, [0, 0])
            x[0] += int(a)
            x[1] += int(k)
    return rows, parts, worst_jobs, time.time() - t0, picks, engine_ms, asked, again


# Facts of the game that never change once read: asked twice is a question for an answer already had (owner, 2026-12-02:
# "idk why you have to requery ANYTHING more than once"). The ground's questions (a walk, a site) change when a building
# comes or goes near them and are let go there; their repeats are shown, not failed.
FIXED = ("UnitDef_", "WeaponDef_", "FeatureDef_", "Map_getElevationAt", "Map_getCornersHeightMap", "Map_getSlopeMap",
         "Map_getWidth", "Map_getHeight", "Map_getResourceMapSpots", "Map_getExtractorRadius", "Map_getMinWind",
         "Map_getMaxWind", "Map_getTidalStrength", "Map_getGravity")
GROUND = ("path length", "Map_isPossibleToBuildAt", "Map_findClosestBuildSite")


def ask_gate(game, asked, again):
    """Fails on a fixed fact asked again, and on questions that grow faster than the game's units: a later minute asking
    more a unit in use than the first half's busiest minutes did (the third of its minutes with the most units; the
    first, which reads the map, aside). A line fitted on the first half (overhead + a share a unit) was dropped: fitted
    on 4 to 167 units and carried to 270, it failed rs275 at 14:00-24:00 with 118-146 questions a unit against 124-160
    at 9:00-12:00 (no growth a unit, the line's slope too low for the minute-to-minute spread). Both the questions and those asked again for the
    answer they had. A unit's moving state read once an update scales with the units, which the unit limit bounds; a
    pairwise pass, a watch that never empties or a fact asked again with no reason grows past the line.
    The raw minutes are printed too: judged on them alone, an army that tripled after 12:00 failed with every unit asked
    of at most once an update (rs275 replayed: 189 questions a unit at 12:00 with 167 units in use, 148-195 after with
    232-272)."""
    asked, repeats, units = asked
    failed = False
    fixed = {n: v for n, v in again.items() if n.startswith(FIXED)}
    if fixed:
        print(f"{game}: FIXED FACTS ASKED AGAIN: " + " ".join(f"{n}={a}/{k}" for n, (a, k) in sorted(fixed.items())))
        failed = True
    ground = {n: v for n, v in again.items() if n.startswith(GROUND)}
    if ground:
        print(f"{game}: ground questions asked again (let go when a building came near): "
              + " ".join(f"{n}={a}/{k}" for n, (a, k) in sorted(ground.items())))
    mins = sorted(m for m in asked if m > 0)
    if len(mins) >= 2:
        half = mins[: len(mins) // 2] or mins[:1]
        early = max(asked[m] for m in half)
        grew = [m for m in mins[len(half):] if asked[m] > early]
        print(f"{game}: questions a minute: first {asked.get(0, 0)}, then busiest of the first half {early}; "
              + (f"more in minutes {grew} (" + ", ".join(str(asked[m]) for m in grew[:8]) + ")" if grew else "no later minute more"))
        if all(units.get(m, 0) > 0 for m in mins):
            # the first half's busiest minutes (the third with the most units): the rate a unit costs once the army is
            # there, its own minute-to-minute spread included (rs275: 124 to 160 a unit at 9:00-12:00)
            ref = sorted(half, key=lambda m: units[m])[-max(1, len(half) // 3):]
            for name, q in (("questions", asked), ("asked again", repeats)):
                bound = 1.2 * max(q.get(m, 0) / units[m] for m in ref)   # +20%: the owner, 2026-12-14
                rate = {m: q.get(m, 0) / units[m] for m in mins[len(half):]}
                over = [m for m in rate if rate[m] > bound]
                worst = max((r, m) for m, r in rate.items())
                print(f"{game}: {name} a unit in use against the first half's busiest minutes "
                      f"({', '.join(str(m) for m in ref)}: at most {bound:.1f}): "
                      + (f"OVER in minutes " + ", ".join(f"{m} ({rate[m]:.1f}, {units[m]:.0f} units)" for m in over[:8])
                         if over else f"no later minute over (the most {worst[0]:.1f} at {worst[1]}:00)"))
                failed |= bool(over)
        else:
            print(f"{game}: NO UNITS IN USE on the tape's replay (decide without `units=`): judged on the raw minutes")
            failed |= bool(grew)
    return failed


def live_picks(path, to):
    """the minutes the live game picked in, from its infolog (either team's: a frozen replay picks in none)"""
    out = {}
    end = None
    if to:
        mm, _, ss = to.partition(":")
        end = (int(mm) * 60 + int(ss or 0)) * FPS
    with open(os.path.join(ROOT, path, "infolog.txt"), encoding="utf-8", errors="replace") as f:
        for l in f:
            m = re.search(r"\[f=(\d+)\].*\[ANV-PICK\]", l)
            if m and (end is None or int(m.group(1)) < end):
                out[int(m.group(1)) // (FPS * 60)] = out.get(int(m.group(1)) // (FPS * 60), 0) + 1
    return out


FRAME = re.compile(r"f=(\d+) ms=([\d.]+) parts=([\d./-]+) look=(\d+) plan=(\d+) spot=(\d+) site=(\d+) walk=(\d+) build=(\d+) field=(\d+) army=(\d+)")
KINDS = ["look", "plan", "spot", "site", "walk", "build", "field"]


def solve(a, b):
    """least squares by the normal equations (Gauss-Jordan): numpy is not assumed"""
    n = len(a[0])
    m = [[sum(r[i] * r[j] for r in a) for j in range(n)] + [sum(r[i] * y for r, y in zip(a, b))] for i in range(n)]
    for i in range(n):
        p = max(range(i, n), key=lambda r: abs(m[r][i]))
        m[i], m[p] = m[p], m[i]
        if abs(m[i][i]) < 1e-12:
            continue
        m[i] = [x / m[i][i] for x in m[i]]
        for r in range(n):
            if r != i:
                m[r] = [x - m[r][i] * y for x, y in zip(m[r], m[i])]
    return [m[i][n] for i in range(n)]


def p99(v):
    """the 99th percentile over looks, not frames: each frame's ms per look counted once for each look it took. Over
    frames, one that took a single look beside a pick's uncounted work read as one look costing 1.5 ms"""
    v = sorted(v)
    total = sum(n for _, n in v)
    seen = 0
    for x, n in v:
        seen += n
        if seen >= 0.99 * total:
            return x
    return 0.0


def cost(exe, games, to):
    src = open(os.path.join(CORE, "src", "brain", "budget.rs"), encoding="utf-8").read()
    have = [float(x) for x in re.search(r"LOOK_MS: \[f64; KINDS\] = \[([^\]]*)\]", src).group(1).split(",")]
    have_army = float(re.search(r"ARMY_MS: f64 = ([\d.]+)", src).group(1))
    failed = False
    for game in games:
        path, _, team = game.partition(":")
        args = [exe, os.path.join(ROOT, path), "--team", team or "0", "--grep", "-"]
        if to:
            args += ["--to", to]
        err = subprocess.run(args, cwd=CORE, capture_output=True, text=True, errors="replace",
                             env=dict(os.environ, ANV_FRAMES="1")).stderr
        picks, army = [], []
        for m in map(FRAME.search, err.splitlines()):
            # the slow pass's frame takes no pick, and the first second is the AI's start
            if not m or int(m.group(1)) % 15 == 0 or int(m.group(1)) < FPS:
                continue
            parts = [float(x) for x in m.group(3).split("/")]
            n = [int(m.group(i)) for i in range(4, 4 + len(KINDS))]
            if sum(n):
                picks.append((parts[2], n))
            if int(m.group(4 + len(KINDS))):
                army.append((parts[4], int(m.group(4 + len(KINDS)))))
        c = solve([[1.0] + [float(x) for x in n] for _, n in picks], [ms for ms, _ in picks])
        out = []
        for k, name in enumerate(KINDS):
            per = [((ms - c[0]) / n[k], n[k]) for ms, n in picks
                   if n[k] and c[1 + k] * n[k] > 0.5 * sum(max(c[1 + j], 0.0) * n[j] for j in range(len(KINDS)))]
            got = p99(per)
            bad = got > have[k]
            failed |= bad
            out.append(f"{name}={got:.3f}{'>' if bad else '<='}{have[k]}")
        ca = solve([[1.0, float(n)] for _, n in army], [ms for ms, _ in army]) if army else [0.0, 0.0]
        got = p99([((ms - ca[0]) / n, n) for ms, n in army])
        failed |= got > have_army
        out.append(f"army={got:.3f}{'>' if got > have_army else '<='}{have_army}")
        print(f"{game}: ms per look at the 99th percentile (fixed part {c[0]:.2f} ms picks, {ca[0]:.2f} army): " + " ".join(out))
    print("FAIL" if failed else "PASS")
    sys.exit(1 if failed else 0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("games", nargs="*", default=DEFAULT, help="run dir[:team]")
    ap.add_argument("--to", help="stop at a game time (m:ss)")
    ap.add_argument("--cost", action="store_true", help="measure what one look costs against LOOK_MS/ARMY_MS")
    a = ap.parse_args()
    exe = build()
    if a.cost:
        cost(exe, a.games, a.to)
    failed = False
    unmeasured = []
    for game in a.games:
        rows, parts, worst_jobs, secs, picks, engine_ms, asked, again = run(exe, game, a.to)
        failed |= ask_gate(game, asked, again)
        if engine_ms is None:
            unmeasured.append(game)
            print(f"{game}: ENGINE TIME NOT ON TAPE (recorded before the tape timed the engine): its frames read without "
                  f"the engine's part, so a pass here says nothing of the live game")
        else:
            print(f"{game}: engine time charged as the game measured it: {engine_ms} ms")
        live = live_picks(game.partition(":")[0], a.to)
        froze = sorted(m for m in live if not picks.get(m))
        print(f"{game}: picks replayed {sum(picks.values())} (live game, both teams: {sum(live.values())})"
              + (f"; FROZE: no pick in minutes {froze} the live game picked in" if froze else ""))
        failed |= bool(froze)
        if not rows:
            print(f"{game}: no [ANV-TIME] lines (no tape?)")
            failed = True
            continue
        bad = [r for r in rows if r[4] > FRAME_MS]
        worst = max(rows, key=lambda r: r[4])
        heavy = max(rows, key=lambda r: r[1])
        print(f"{game}: {len(rows)} minutes replayed in {secs:.0f} s; slowest frame {worst[4]} ms at "
              f"{worst[0] / FPS / 60:.0f}:00; heaviest minute {heavy[1] / 1000:.1f} s of AI at {heavy[0] / FPS / 60:.0f}:00 "
              f"({heavy[2]} ours, {heavy[3]} theirs)")
        for f, total, own, en, w, over in bad:
            print(f"  {f / FPS / 60:5.0f}:00  total={total / 1000:6.1f} s  worst={w:4d} ms  over={over:4d} frames "
                  f"(> 33.3 ms; the limit is {FRAME_MS:.0f})  own={own} enemies={en}")
            jobs = worst_jobs.get(f, "").split(",")[:20]
            if jobs and jobs[0]:
                print(f"         worst frame: {' '.join(jobs)}")
        top = parts.get(heavy[0], [])[:12]
        if top:
            print(f"  heaviest minute's parts (ms/calls): " + " ".join(f"{k}={ms}/{n}" for ms, n, k in top))
        failed |= bool(bad)
        # no part runs 13,000 times a game minute (owner, 2026-12-08: "nothing is allowed to run 13k a minute", after
        # `rd.guard` read 13,260 calls in one minute of v1a01 replayed): a part called that often is a decision redone
        # for each of what exists, not for what changed, however cheap each call
        many = sorted(((n, k, f) for f, ps in parts.items() for ms, n, k in ps if n >= CALLS_MAX), reverse=True)
        if many:
            seen = {}
            for n, k, f in many:
                seen.setdefault(k, (n, f, sum(1 for _, k2, _ in many if k2 == k)))
            print(f"{game}: parts at {CALLS_MAX} calls a minute or more: " + " ".join(
                f"{k}={n}@{f / FPS / 60:.0f}:00({c} min)" for k, (n, f, c) in seen.items()))
        else:
            print(f"{game}: no part at {CALLS_MAX} calls a minute (the most: " + ", ".join(
                f"{k}={n}" for n, k in sorted(((max(n for f2, ps2 in parts.items() for _, n, k2 in ps2 if k2 == k), k)
                                                for k in {k for ps in parts.values() for _, _, k in ps}), reverse=True)[:3]) + ")")
        failed |= bool(many)
        # more than once a frame (`PART_MAX`) and more than 35,000 a minute in all (`ALL_MAX`), by minute
        often = {}
        for f, ps in parts.items():
            for ms, n, k in ps:
                if n > PART_MAX and n > often.get(k, (0, 0, 0))[0]:
                    often[k] = (n, f, sum(1 for f2, ps2 in parts.items() for _, n2, k2 in ps2 if k2 == k and n2 > PART_MAX))
        if often:
            print(f"{game}: parts over 1.2 a frame ({PART_MAX} a minute), {len(often)}: " + " ".join(
                f"{k}={n}@{f / FPS / 60:.0f}:00({c} min)" for k, (n, f, c) in sorted(often.items(), key=lambda x: -x[1][0])))
        else:
            print(f"{game}: no part over 1.2 a frame ({PART_MAX} a minute)")
        alls = sorted(((sum(n for _, n, _ in ps), f) for f, ps in parts.items()), reverse=True)
        over_all = [(n, f) for n, f in alls if n > ALL_MAX]
        print(f"{game}: calls of all parts a minute, most {alls[0][0] if alls else 0} (bound {ALL_MAX})"
              + (f"; OVER in {len(over_all)} minutes: " + " ".join(f"{f / FPS / 60:.0f}:00={n}" for n, f in sorted(over_all, key=lambda x: x[1]))
                 if over_all else ""))
        failed |= bool(often) or bool(over_all)
    # a pass on a tape without the engine's time is not a pass: the game is recorded again
    print("FAIL" if failed else ("UNMEASURED (no engine time on " + ", ".join(unmeasured) + ")") if unmeasured else "PASS")
    sys.exit(1 if failed or unmeasured else 0)


if __name__ == "__main__":
    main()
