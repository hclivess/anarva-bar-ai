"""No part and no question 390 times a game minute, on a large late game, before anything else is played.

Owner, 2026-12-22: "48.6 million walk questions in 31 minutes, peaking at 4,985,417 in one minute - a gate should catch
this, absolutely unacceptable". `lean` and `perf_check` hold the same limit (`perf_check.PART_MAX`) and neither told it:
the walks had no count, and both run after the in-memory game is won, so a build that lost it (candidate `in`, 2026-12-22)
was never asked. This one replays a recorded real game (v1a80, 31 minutes, 291 places of ours late) through the current code
and lists every part and every question at its one door (`ask.*`, `Brain::tally`) at the limit or over, the worst first.

    python -I tools/calls_gate.py                      # the late game, to 31:11
    python -I tools/calls_gate.py --log <file>         # an `[ANV-TIME]` log already made
"""
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import perf_check  # noqa: E402

# which recorded game it is read on, a tool setting: the longest 1v1 tape of the game version now played
GAME, TO = "runs/v1a80/g00:0", "31:11"
SHOWN = 40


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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--log")
    a = ap.parse_args()
    if a.log:
        parts = read(open(a.log, encoding="utf-8", errors="replace").read())
    else:
        parts = perf_check.run(perf_check.build(), GAME, TO)[1]
    if not parts:
        print("calls gate: no `[ANV-TIME] jobs` line to read\nFAIL")
        sys.exit(1)
    bad = over(parts)
    print(f"calls gate: {len(bad)} part(s) or question(s) at {perf_check.PART_MAX} calls a game minute or more")
    for peak, at, mins, total, k in bad[:SHOWN]:
        s = at // perf_check.FPS
        print(f"  {k:32} {peak:>10,} in the minute to {s // 60}:{s % 60:02}, {mins:>2} of {len(parts)} minutes over, {total:,} in all")
    print("FAIL" if bad else "PASS")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
