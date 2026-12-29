"""Pushes the commit checked out here to main, once that commit itself is known to compile.

2026-12-24: main went out at 70cba3a..66cf951 and did not compile. The missing line stood in the tested tree, uncommitted,
so the tests had passed on code that was never committed. Two things refuse a push: a tracked file that differs from the
commit, and a failed compile of the core and its examples.

    python -I tools/push_main.py          (from any checkout of this repository)
"""
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def why_not(status, compiled):
    """Why the commit may not go out, or None. `status` is `git status --porcelain`'s lines; `compiled` is called only on
    a tree that is the commit, as a compile of anything else says nothing about it. Files git doesn't track don't count."""
    changed = [l[3:] for l in status if l.strip() and not l.startswith("??")]
    if changed:
        return "not committed: " + ", ".join(changed)
    return None if compiled() else "the commit does not compile"


def git(*a):
    """What git answers here, without its last line end."""
    return subprocess.run(["git", *a], cwd=ROOT, capture_output=True, text=True, check=True).stdout.rstrip("\n")


def compiles():
    """Whether the core and its examples compile."""
    return subprocess.run(["cargo", "check", "-q", "--profile", "quick", "--lib", "--examples", "-j", "12"],
                          cwd=os.path.join(ROOT, "core-rs")).returncode == 0


if __name__ == "__main__":
    no = why_not(git("status", "--porcelain").splitlines(), compiles)
    if no:
        sys.exit("NOT PUSHED, " + no)
    subprocess.run(["git", "push", "-q", "origin", "HEAD:main"], cwd=ROOT, check=True)
    print("pushed", git("log", "--oneline", "-1"), flush=True)
    # what the record leaves open now, told with every push; it stops none
    subprocess.run([sys.executable, "-I", "-X", "utf8", "tools/logic.py", "check"], cwd=ROOT)
