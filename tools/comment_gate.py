"""The comment gate: every part of the Brain's decision tree carries a comment.

Owner, 2026-12-10: "EVERY PART OF THE DECISION TREE MUST HAVE A COMMENT OTHERWISE YOU WILL RUN IN CIRCLES".

Fails on
  - any function in core-rs/src/brain/** with no comment (`//` or `///`) directly above it (attributes skipped), and
  - any decision branch of a job (`return Then::...`) with no comment on it or in the 4 lines above it.

Usage: python -I tools/comment_gate.py [--list]
  Prints the count of each and the places (all of them with --list, else the first 40). Exit 1 on any.
"""
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BRAIN = os.path.join(ROOT, "core-rs", "src", "brain")
FN = re.compile(r"\s*(pub(\([^)]*\))?\s+)?(const\s+)?(unsafe\s+)?fn\s+\w+")
THEN = re.compile(r"\breturn Then::")
ABOVE = 4   # lines above a branch read for its comment: a display setting, not a decision


def scan():
    fns, branches = [], []
    for root, _, files in os.walk(BRAIN):
        for f in sorted(files):
            if not f.endswith(".rs"):
                continue
            p = os.path.join(root, f)
            lines = open(p, encoding="utf-8").read().splitlines()
            rel = os.path.relpath(p, ROOT).replace("\\", "/")
            for i, ln in enumerate(lines):
                if FN.match(ln):
                    j = i - 1
                    while j >= 0 and re.match(r"\s*#\[", lines[j]):
                        j -= 1
                    if j < 0 or not re.match(r"\s*//", lines[j]):
                        fns.append(f"{rel}:{i + 1}: {ln.strip()[:90]}")
                if THEN.search(ln) and not any("//" in c for c in lines[max(0, i - ABOVE):i + 1]):
                    branches.append(f"{rel}:{i + 1}: {ln.strip()[:90]}")
    return fns, branches


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    fns, branches = scan()
    show = None if "--list" in sys.argv else 40
    print(f"functions without a comment: {len(fns)}")
    for x in fns[:show]:
        print("  " + x)
    print(f"job branches without a comment: {len(branches)}")
    for x in branches[:show]:
        print("  " + x)
    ok = not fns and not branches
    print("PASS" if ok else "FAIL")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
