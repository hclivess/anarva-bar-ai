"""Brings a finished piece of work from the worktree where core-rs is written onto main: checked, documented, committed and pushed, in one command.

    python -I -X utf8 tools/land.py <name> -F <message file> [--docs <script.py>] [--tree <worktree>] [--dry]

Run from main. By hand until 2027-01-02, a dozen commands each time (owner: "Good approach, turn it into tooling."). In this order, and the first that fails stops it
with main as it was:
  1. the worktree holds no uncommitted change, and main's core-rs none either;
  2. main's core-rs is what the last landing left ("WIP <x> = main" in the worktree): else someone changed main since, and the patch would hide it;
  3. all unit tests pass in the worktree;
  4. the patch since then is kept (runs/kept/<name>.patch) and applied; both core-rs are now the same;
  5. the comment gate passes; the docs' script runs (it puts in what describes the change; a page that describes what isn't there yet is a fault, so it waits for this);
  6. commit with the message, push (`push_main.py`), and the mark "WIP <name> = main" in the worktree.
`--dry` stops after 3 and tells the size. It doesn't install: `next_game.py` does, before the next real game. PROGRESS.md needs its entry: it refuses without one."""
import argparse
import filecmp
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def run(*a, cwd=ROOT, ok=True):
    r = subprocess.run(a, cwd=cwd, capture_output=True, text=True, encoding="utf8", errors="replace", stdin=subprocess.DEVNULL)
    if ok and r.returncode:
        sys.exit(f"stopped at `{' '.join(a)[:120]}`:\n{(r.stdout + r.stderr)[-1500:]}")
    return r.stdout


def last_landing(log):
    """The newest commit marked as being what main has, from `git log --format=%h %s` lines, newest first; None if there is none"""
    return next((ln.split()[0] for ln in log if re.fullmatch(r"\w+ WIP \S+ = main", ln.strip())), None)


def changed(status, under=""):
    """Tracked files changed under `under`, from `git status --porcelain` lines"""
    return [ln[3:] for ln in status if ln.strip() and not ln.startswith("??") and ln[3:].startswith(under)]


def differ(a, b):
    """Files under `a` and `b` whose text isn't the same, line ends apart"""
    out = []
    for base, other in ((a, b), (b, a)):
        for d, _, names in os.walk(base):
            for n in names:
                p = os.path.join(d, n)
                q = os.path.join(other, os.path.relpath(p, base))
                if not os.path.isfile(q):
                    out.append(os.path.relpath(p, base))
                elif base == a and not filecmp.cmp(p, q, False) and open(p, "rb").read().replace(b"\r\n", b"\n") != open(q, "rb").read().replace(b"\r\n", b"\n"):
                    out.append(os.path.relpath(p, base))
    return out


def size(patch):
    """(lines added, lines removed) of a patch"""
    ls = patch.split("\n")
    return sum(x.startswith("+") and not x.startswith("+++") for x in ls), sum(x.startswith("-") and not x.startswith("---") for x in ls)


def worktree():
    """The one worktree with a landing mark of its own, by `git worktree list`"""
    at = [ln[9:] for ln in run("git", "worktree", "list", "--porcelain").split("\n") if ln.startswith("worktree ")]
    at = [p for p in at if "/.claude/worktrees/" in p.replace("\\", "/") and last_landing(run("git", "log", "--format=%h %s", "-300", cwd=p, ok=False).split("\n"))]
    if len(at) != 1:
        sys.exit(f"{len(at)} worktrees with a landing mark: name one with --tree")
    return at[0]


def main():
    p = argparse.ArgumentParser()
    p.add_argument("name")
    p.add_argument("-F", dest="message", required=True)
    p.add_argument("--docs")
    p.add_argument("--tree")
    p.add_argument("--dry", action="store_true")
    a = p.parse_args()
    tree = a.tree or worktree()
    for where, under in ((tree, ""), (ROOT, "core-rs")):
        if c := changed(run("git", "status", "--porcelain", cwd=where).split("\n"), under):
            sys.exit(f"uncommitted in {where}: {', '.join(c[:5])}")
    since = last_landing(run("git", "log", "--format=%h %s", "-300", cwd=tree).split("\n"))
    if not since:
        sys.exit("no landing mark in the worktree: nothing says what main has")
    if run("git", "diff", "--stat", since, "main", "--", "core-rs", cwd=tree).strip():
        sys.exit(f"main's core-rs is not what {since} left there: bring main's change into the worktree first")
    if "= main" in run("git", "log", "-1", "--format=%s", cwd=tree):
        sys.exit("nothing new to land")
    print("tests ...", flush=True)
    t = run("cargo", "test", "--profile", "quick", "--lib", "-j", "8", cwd=os.path.join(tree, "core-rs"))
    print(next((ln for ln in t.split("\n") if ln.startswith("test result")), "no result line"))
    patch = subprocess.run(["git", "diff", "--binary", since, "HEAD", "--", "core-rs"], cwd=tree, capture_output=True, check=True).stdout
    up, down = size(patch.decode("utf8", "replace"))
    print(f"since {since}: {up} lines added, {down} removed")
    if a.dry:
        return
    if not changed(run("git", "status", "--porcelain").split("\n"), "PROGRESS.md"):
        sys.exit("PROGRESS.md has no new entry: what it does, its figures, what was not checked")
    at = os.path.join(ROOT, "runs", "kept", a.name + ".patch")
    with open(at, "wb") as fh:
        fh.write(patch)
    run("git", "apply", "--whitespace=nowarn", at)
    if d := differ(os.path.join(tree, "core-rs", "src"), os.path.join(ROOT, "core-rs", "src")):
        sys.exit(f"applied, but these differ: {d[:5]}")
    run(sys.executable, "-I", "tools/comment_gate.py")
    if a.docs:
        run(sys.executable, "-I", "-X", "utf8", a.docs)
    run("git", "add", "core-rs", "docs", "PROGRESS.md", "README.md")
    run("git", "commit", "-q", "-F", a.message)
    print(run(sys.executable, "-I", "-X", "utf8", "tools/push_main.py").strip().split("\n")[-1][:150])
    run("git", "fetch", "-q")
    print(run("git", "status", "-sb").split("\n")[0], run("git", "log", "--oneline", "-1").strip())
    run("git", "commit", "-q", "--allow-empty", "-m", f"WIP {a.name} = main", cwd=tree)


if __name__ == "__main__":
    main()
