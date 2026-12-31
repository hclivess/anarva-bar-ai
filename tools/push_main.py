"""Pushes the commit checked out here to main, once that commit itself is known to compile.

2026-12-24: main went out at 70cba3a..66cf951 and did not compile. The missing line stood in the tested tree, uncommitted,
so the tests had passed on code that was never committed. Two things refuse a push: a tracked file that differs from the
commit, and a failed compile of the core and its examples.

    python -I tools/push_main.py          (from any checkout of this repository)
    python -I tools/push_main.py --aside core-rs -F <message file> [new files...]

The second form commits and pushes everything but an unfinished change under core-rs: that is set aside in a patch
(runs/kept/aside.patch), and put back whatever happens. By hand until 2026-12-31 (owner: "rework all remaining manual tasks to
tools"). It commits what git tracks and the new files named, never another untracked one.
"""
import argparse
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


def aside(root, path, act):
    """Does `act` with the uncommitted change under `path` out of the tree, then puts that change back byte for byte."""
    names = [n for n in subprocess.run(["git", "diff", "HEAD", "--name-only", "--", path], cwd=root, capture_output=True, text=True, check=True).stdout.splitlines()]
    patch = subprocess.run(["git", "diff", "HEAD", "--binary", "--", path], cwd=root, capture_output=True, check=True).stdout
    kept = {n: open(os.path.join(root, n), "rb").read() if os.path.exists(os.path.join(root, n)) else None for n in names}
    keep = os.path.join(root, "runs", "kept", "aside.patch")
    os.makedirs(os.path.dirname(keep), exist_ok=True)
    with open(keep, "wb") as f:
        f.write(patch)
    try:
        if names:
            subprocess.run(["git", "checkout", "-q", "HEAD", "--", *names], cwd=root, check=True)
        act()
    finally:
        for n, b in kept.items():
            if b is None:
                os.remove(os.path.join(root, n))
            else:
                with open(os.path.join(root, n), "wb") as f:
                    f.write(b)


def compiles():
    """Whether the core and its examples compile."""
    return subprocess.run(["cargo", "check", "-q", "--profile", "quick", "--lib", "--examples", "-j", "12"],
                          cwd=os.path.join(ROOT, "core-rs")).returncode == 0


def push():
    no = why_not(git("status", "--porcelain").splitlines(), compiles)
    if no:
        sys.exit("NOT PUSHED, " + no)
    subprocess.run(["git", "push", "-q", "origin", "HEAD:main"], cwd=ROOT, check=True)
    print("pushed", git("log", "--oneline", "-1"), flush=True)
    # what the record leaves open now, told with every push; it stops none
    subprocess.run([sys.executable, "-I", "-X", "utf8", "tools/logic.py", "check"], cwd=ROOT)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--aside")
    ap.add_argument("-F", "--message")
    ap.add_argument("new", nargs="*")
    a = ap.parse_args()
    if not a.aside:
        return push()
    if not a.message:
        sys.exit("--aside needs -F <message file>")

    def act():
        git("add", "-u")
        if a.new:
            git("add", "-f", "--", *a.new)
        git("commit", "-q", "-F", os.path.abspath(a.message))
        push()

    aside(ROOT, a.aside, act)


if __name__ == "__main__":
    main()
