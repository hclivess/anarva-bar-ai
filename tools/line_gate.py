"""The line gate, in the source: no trip in the Brain is timed along the straight line.

Owner, 2026-12-15: "i told you to fix it and you ignored me long ago. this means we are adding a new hard gate against
walking in straight lines. a gate that terminates the game" (after "i remember you running into cliffs": the opening
timed its constructors place to place in straight lines, and the army and raid estimates timed walks the same way,
so a spot behind a cliff looked as near as one in the open).

Two halves, one rule:
  - in the game: a walk timed by the walk doors (`brain/est/walk.rs`) for a ground unit whose ground is not known is
    measured straight, counted (`Brain.line`) and logged `[ANV-LINE]`; the in-memory game stops on it
    (`[HARNESS] STOP line`) and `stop_gates.py`'s `line` gate ends a real one;
  - in the source (this tool): every division by a unit's plain speed (`speed`, `x.speed`, `raider`) in
    core-rs/src/brain outside the doors is a time over a length, and the length must be the ground's. Each one is
    refused unless an `// along:` comment on its line or in the ABOVE lines before it names where its length comes
    from (a way already walked, a weapon's flight, a bound, a ratio of speeds). Build, reclaim and rez speeds
    (`build_speed`, ...) are no walk and don't match.

Usage: python -I tools/line_gate.py [--list]
  Prints the count and the places (all with --list, else the first 40). Exit 1 on any.
"""
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BRAIN = os.path.join(ROOT, "core-rs", "src", "brain")
# the walk doors, where a length over the ground becomes seconds
DOORS = {os.path.normpath(os.path.join(BRAIN, "est", "walk.rs"))}
# a division whose divisor is a pace: `/ speed`, `/ d.speed`, `/ (x.y.speed`, `/ raider`, `/ pace`, `/ slowest`, ...
# (`build_speed` is no walk and does not match)
DIV = re.compile(r"/\s*\(?\s*(?:\w+\.)*(?:speed|raider|raid|pace|slowest|fastest|sp)\b")
# and any straight length (`a.d2(&b)`) divided on the same line by anything but a fixed fact (an ALL_CAPS constant or a
# number): a length over a pace under another name (`m.3`, `c.1`, `s`) is the same straight trip
LEN = re.compile(r"\.d2\([^;]*?\)[^;]*?/\s*(?!\s*(?:[\w:]*::)?[A-Z][A-Z_0-9]+\b)(?!\s*[\d.])(?!\s*\()?\s*[\w(]")
ALONG = "// along:"
ABOVE = 3   # lines above a division read for its note: a display setting, not a decision


def code(ln):
    """the line without its `//` comment (a division named in prose is no division)"""
    i = ln.find("//")
    return ln if i < 0 else ln[:i]


def scan():
    out = []
    for root, _, files in os.walk(BRAIN):
        for f in sorted(files):
            if not f.endswith(".rs"):
                continue
            p = os.path.normpath(os.path.join(root, f))
            if p in DOORS:
                continue
            lines = open(p, encoding="utf-8").read().splitlines()
            rel = os.path.relpath(p, ROOT).replace("\\", "/")
            for i, ln in enumerate(lines):
                if (DIV.search(code(ln)) or LEN.search(code(ln))) and not any(ALONG in c for c in lines[max(0, i - ABOVE):i + 1]):
                    out.append(f"{rel}:{i + 1}: {ln.strip()[:110]}")
    return out


def main():
    hits = scan()
    show = hits if "--list" in sys.argv else hits[:40]
    for h in show:
        print(h)
    print(f"line gate: {len(hits)} trip(s) timed along the straight line, outside the walk doors and with no `{ALONG}` note")
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
