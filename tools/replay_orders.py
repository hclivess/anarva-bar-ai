"""What two or more versions order in the same recorded game of ours: each version decides on the game's tape, its orders are counted by kind.

Orders aren't carried out in a replay, so this shows choices, never what a change is worth: that takes practice games (practice.py) and
a real one. Run by hand with a script of its own each time until 2026-12-31 (owner: "rework all remaining manual tasks to tools").

    python -I -X utf8 tools/replay_orders.py runs/<run> <version> <version> [--teams 0,2] [--to 16:00]
        (runs/sim/bin/decide_<version>.exe, made by practice.py <version> --build)
"""
import argparse
import collections
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def orders(lines):
    """The orders by kind, without the faction."""
    c = collections.Counter()
    for l in lines:
        m = re.search(r"\[ANV-GO\] f=\d+ u=\d+ \w{3}(\w+)@", l) or re.search(r"\[ANV-FAC\] f=\d+ (?:next|execute) \w{3}(\w+) ", l)
        if m:
            c[m[1]] += 1
    return c


def beside(counts):
    """One line a kind, the largest difference between the versions first; kinds all order alike are left out."""
    kinds = {k for c in counts.values() for k in c}
    span = lambda k: max(c[k] for c in counts.values()) - min(c[k] for c in counts.values())
    return [f"  {k:12}" + "".join(f"{c[k]:7}" for c in counts.values()) for k in sorted(kinds, key=lambda k: (-span(k), k)) if span(k)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("versions", nargs="+")
    ap.add_argument("--teams", default="0")
    ap.add_argument("--to", default="16:00")
    a = ap.parse_args()
    for t in a.teams.split(","):
        with tempfile.TemporaryDirectory() as d:
            jobs = []
            for v in a.versions:
                f = open(os.path.join(d, v), "w+", encoding="utf8", errors="replace")
                jobs.append((v, f, subprocess.Popen([os.path.join(ROOT, "runs", "sim", "bin", f"decide_{v}.exe"), os.path.join(ROOT, a.run, "g00").replace("\\", "/"),
                                                     "--team", t, "--to", a.to, "--grep", "ANV-GO,ANV-FAC"], stdout=f, stderr=f, creationflags=0x40)))
            counts = {}
            for v, f, p in jobs:
                if p.wait():
                    sys.exit(f"{v} ended with {p.returncode}")
                f.seek(0)
                counts[v] = orders(f)
                f.close()
        print(f"player {t} to {a.to}, orders" + "".join(f"{v:>7}" for v in counts))
        print("\n".join(beside(counts)) or "  the same")


if __name__ == "__main__":
    main()
