"""Whether two versions decide the same on a recorded game: the proof that functions were made one without a change in play (CLAUDE.md, *One function, one version*).

    python -I -X utf8 tools/same_play.py <old> <new> [--run v1a275] [--teams 0,3] [--to 16:00] [--out <dir>]

<old> and <new> name the builds runs/sim/bin/decide_<name>.exe. Both replay each player side by side and every line of their logs is compared, but for clocks, counts of calls and the source's line numbers.
Told a player: the lines compared, how many differ and the first that does. Ends with 1 where one differs."""
import argparse
import os
import re
import subprocess
import sys

NOISE = re.compile(r"ANV-(TIME|ASK|ASKING|CALLS|CAUSE|RATE|MS)|\bms\b|calls|GHz|replayed in|updates, read in")


def lines(text):
    """What a replay's log says of its decisions, line by line"""
    return [re.sub(r"\.rs:\d+", ".rs", ln).rstrip() for ln in text.splitlines() if not NOISE.search(ln)]


def differ(a, b):
    """[(old, new)] lines that are not the same, place by place; a log that ends sooner lacks the rest"""
    n = max(len(a), len(b))
    return [(x, y) for x, y in zip(a + [None] * (n - len(a)), b + [None] * (n - len(b))) if x != y]


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("old")
    p.add_argument("new")
    p.add_argument("--run", default="v1a275")
    p.add_argument("--teams", default="0,3")
    p.add_argument("--to", default="16:00")
    p.add_argument("--out", default="runs/kept/same")
    a = p.parse_args()
    os.makedirs(a.out, exist_ok=True)
    jobs = {}
    for t in a.teams.split(","):
        for v in (a.old, a.new):
            path = os.path.join(a.out, f"{v}_{a.run}_{t}_{a.to.replace(':', '')}.txt")
            with open(path, "wb") as fh:
                jobs[t, v] = path, subprocess.Popen([os.path.abspath(f"runs/sim/bin/decide_{v}.exe"), os.path.abspath(f"runs/{a.run}/g00"), "--team", t, "--to", a.to, "--grep", "[ANV"], stdout=fh, stderr=subprocess.STDOUT)
    bad = 0
    for t in a.teams.split(","):
        logs = []
        for v in (a.old, a.new):
            path, job = jobs[t, v]
            if job.wait():
                print(f"player {int(t) + 1}: {v} ended with {job.returncode}, see {path}")
                bad = 1
            with open(path, encoding="utf8", errors="replace") as fh:
                logs.append(lines(fh.read()))
        d = differ(*logs)
        bad |= bool(d) or len(logs[0]) < 100
        print(f"player {int(t) + 1}: {len(logs[0])} lines, " + (f"{len(d)} differ, first:\n  {str(d[0][0])[:300]}\n  {str(d[0][1])[:300]}" if d else "all the same"))
    return bad


if __name__ == "__main__":
    sys.exit(main())
