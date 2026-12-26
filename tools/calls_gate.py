"""No part and no question 390 times a game minute, on a large late game, before anything else is played.

Owner, 2026-12-22: "48.6 million walk questions in 31 minutes, peaking at 4,985,417 in one minute - a gate should catch
this, absolutely unacceptable". `lean` and `perf_check` hold the same limit (`perf_check.PART_MAX`) and neither told it:
the walks had no count, and both run after the in-memory game is won, so a build that lost it (candidate `in`, 2026-12-22)
was never asked. This one replays two recorded real games through the current code and lists every part and every question at
its one door (`ask.*`, `Brain::tally`) at the limit or over, the worst first: v1a80 (31 minutes, 291 places of ours late) and
v1a94 (42 minutes, a losing late game: its hunt for raiders asked 38,564 walks a minute at 38:00 and 5,580 at most in v1a80,
so v1a80 alone hid it, 2026-12-24). It fails too when the questions at the doors together pass `perf_check.ALL_MAX` in a
minute: the parts were judged one by one, and "265,000 questions a minute" was no line of its own.

And questions are asked in at most one frame of any 30 (`cause::ASK_FRAMES`; owner, 2026-12-24: "did you already make it
illegal to send questions every frame??? do that now,1 per 30 max gate"): `[ANV-ASKING]` counts the frames that asked too
soon after another, our own look-ups and the engine's questions alike, with who asked. One such frame fails.

    python -I tools/calls_gate.py                      # both late games, to their ends
    python -I tools/calls_gate.py --log <file>         # an `[ANV-TIME]` log already made
"""
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import perf_check  # noqa: E402

# which recorded games it is read on, a tool setting: long tapes of the game version now played, one crowded, one losing late
GAMES = [("runs/v1a80/g00:0", "31:11"), ("runs/v1a94/g00:0", "41:55")]
SHOWN = 40
BRAIN = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "core-rs", "src")


def tallied(src):
    """(every count's name in `src`, the calls of `Brain::tally` whose name can't be read there)"""
    calls = re.findall(r"(?<!fn )\btally\(\s*([^)]*)\)", re.sub(r"//[^\n]*", "", src))
    named = [re.fullmatch(r'"([^"]+)",?\s*', c) for c in calls]
    return {m.group(1) for m in named if m}, [c for c, m in zip(calls, named) if not m]


def counts():
    """`tallied` over the whole core: the total's own list, so a new count is in it the day it is written"""
    src = []
    for d, _, fs in os.walk(BRAIN):
        for f in sorted(fs):
            if f.endswith(".rs"):
                with open(os.path.join(d, f), encoding="utf-8") as h:
                    src.append(h.read())
    return tallied("\n".join(src))


COUNTED = counts()[0]


def is_question(k):
    """Whether a part of the `[ANV-TIME] jobs` line is a question, or a door's share by who asked: whatever the core counts
    with `Brain::tally`, and every `ask.*` (a log of an older core has names this one dropped). Told by the name `ask.`
    alone, a kept plan's walks read as `plan.leg` left the total: v1a80 read 232,646 in its worst minute with 12,365 more
    counted beside it (2026-12-24)"""
    return k.startswith("ask.") or k.split("@", 1)[0] in COUNTED


def read(text):
    """{minute's frame: [(ms, calls, part)]} from a log's `[ANV-TIME] jobs` lines"""
    return {int(m.group(1)): [(int(ms), int(n), k) for k, ms, n in re.findall(r"(\S+)=(\d+)/(\d+)", m.group(2))]
            for m in re.finditer(r"f=(\d+) jobs ms/calls: ([^\n]*)", text)}


def over(parts):
    """[(most calls in one minute, that minute's frame, minutes at the limit, all calls, part)] of every part at the limit"""
    seen = {}
    for f, ps in parts.items():
        for _, n, k in ps:
            peak, at, mins, total = seen.get(k, (0, 0, 0, 0))
            seen[k] = (max(peak, n), f if n > peak else at, mins + (n >= perf_check.PART_MAX), total + n)
    return sorted(((p, at, mins, tot, k) for k, (p, at, mins, tot) in seen.items() if mins), reverse=True)


def doors(parts):
    """(most questions at all the doors together in one minute, that minute's frame, minutes over `ALL_MAX`): a door's own
    count (`ask.walk`), without its shares by who asked (`ask.walk@tower`), which it holds already. Which parts are
    questions: `is_question`"""
    sums = {f: sum(n for _, n, k in ps if is_question(k) and "@" not in k) for f, ps in parts.items()}
    peak, at = max(((n, f) for f, n in sums.items()), default=(0, 0))
    return peak, at, sum(n > perf_check.ALL_MAX for n in sums.values())


def asking(text):
    """[(minute's frame, frames asked in, early ones, early questions, {asker: questions})] from `[ANV-ASKING]` lines"""
    return [(int(m.group(1)), int(m.group(2)), int(m.group(3)), int(m.group(4)),
             {k: int(n) for k, n in re.findall(r"([^,\s]+):(\d+)", m.group(5))})
            for m in re.finditer(r"\[ANV-ASKING\] f=(\d+) frames=(\d+) early=(\d+) questions=(\d+) by=(\S+)", text)]


def nameless(text):
    """{question: times} asked by nobody named (`@-`), in the counts and in the timed questions of a log"""
    out = {}
    for line in re.findall(r"\[ANV-(?:ASKING|TIME)\][^\n]*", text):
        for k, n in re.findall(r"([\w.]+)@-(?::|=\d+/)(\d+)", line):
            out[k] = out.get(k, 0) + int(n)
    return out


def judge_asking(text, name):
    """Tells the frames that asked within 30 of another and who asked in them; whether there were none. A log without the
    count fails: nothing says it kept to it"""
    rows = asking(text)
    if not rows:
        print(f"asking gate, {name}: not counted in this version (no [ANV-ASKING] line)")
        return False
    frames, early, qs = (sum(r[i] for r in rows) for i in (1, 2, 3))
    worst = max(rows, key=lambda r: r[2])
    s = worst[0] // perf_check.FPS
    print(f"asking gate, {name}: {early:,} of {frames:,} asking frames came within 30 frames of another ({qs:,} questions); "
          f"worst minute to {s // 60}:{s % 60:02}, {worst[2]:,} of {worst[1]:,}")
    by = {}
    for r in rows:
        for k, n in r[4].items():
            by[k] = by.get(k, 0) + n
    for k, n in sorted(by.items(), key=lambda x: -x[1])[:SHOWN]:
        print(f"  {k:32} {n:>12,} asked too soon")
    nobody = nameless(text)
    for k, n in sorted(nobody.items(), key=lambda x: -x[1])[:SHOWN]:
        print(f"  {k:32} {n:>12,} asked by nobody named: a tracing gap")
    return early == 0 and not nobody


def judge(parts, name):
    """Tells one game's parts and questions at a limit; whether it has none"""
    if not parts:
        print(f"calls gate, {name}: no `[ANV-TIME] jobs` line to read")
        return False
    bad, (peak, at, mins) = over(parts), doors(parts)
    s = at // perf_check.FPS
    print(f"calls gate, {name}: {len(bad)} part(s) or question(s) at {perf_check.PART_MAX} calls a game minute or more")
    print(f"  all questions together           {peak:>10,} in the minute to {s // 60}:{s % 60:02}, {mins:>2} of {len(parts)} minutes "
          f"over {perf_check.ALL_MAX:,}")
    for peak, at, mins, total, k in bad[:SHOWN]:
        s = at // perf_check.FPS
        print(f"  {k:32} {peak:>10,} in the minute to {s // 60}:{s % 60:02}, {mins:>2} of {len(parts)} minutes over, {total:,} in all")
    return not bad and doors(parts)[2] == 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--log")
    a = ap.parse_args()
    if a.log:
        text = open(a.log, encoding="utf-8", errors="replace").read()
        ok = all([judge(read(text), os.path.basename(a.log)), judge_asking(text, os.path.basename(a.log))])
    else:
        exe = perf_check.build()
        # every game is judged before the verdict: one failing never hides the other
        ok = True
        for game, to in GAMES:
            got = perf_check.run(exe, game, to)
            ok = all([ok, judge(got[1], f"{game} to {to}"), judge_asking(got[8], f"{game} to {to}")])
    print("PASS" if ok else "FAIL")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
