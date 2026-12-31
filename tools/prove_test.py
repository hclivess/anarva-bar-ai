"""Proves that a test catches its fault: takes the fix out, sees the test fail, puts the fix back, sees it pass.

CLAUDE.md: "a test never seen failing proves nothing". Done by hand until 2026-12-31 (owner: "rework all remaining manual tasks to
tools"), where a copy forgotten would have left the fault in the code. The file is put back whatever happens.

    python -I -X utf8 tools/prove_test.py <file> <test filter> --old "<code of the fix>" --new "<code without it>"
"""
import argparse
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def without(text, old, new):
    """The text without the fix; the fix must stand in it exactly once."""
    n = text.count(old)
    if n != 1:
        raise ValueError(f"the fix's code stands {n} times in the file, not once")
    return text.replace(old, new)


def verdict(out):
    """What cargo said of the tests: 'failed', 'passed', 'none' (the filter names no test) or 'no build'."""
    m = re.search(r"test result: \w+\. (\d+) passed; (\d+) failed", out)
    return "no build" if not m else "failed" if int(m[2]) else "passed" if int(m[1]) else "none"


def prove(path, old, new, run):
    """('failed', 'passed') when the test is proven: its verdict without the fix and with it. `run` runs the test."""
    raw = open(path, "rb").read()
    text = raw.decode("utf8")
    for a in (old, new):
        assert "\r" not in a
    crlf = text.count("\r\n") > text.count("\n") / 2
    fit = (lambda s: s.replace("\n", "\r\n")) if crlf else (lambda s: s)
    bad = without(text, fit(old), fit(new)).encode("utf8")
    try:
        open(path, "wb").write(bad)
        first = run()
    finally:
        open(path, "wb").write(raw)
    return first, run()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("file")
    ap.add_argument("test")
    ap.add_argument("--old", required=True)
    ap.add_argument("--new", default="")
    a = ap.parse_args()

    def run():
        p = subprocess.run(["cargo", "test", "--profile", "quick", "--lib", "-j", "4", "--", a.test], cwd=os.path.join(ROOT, "core-rs"),
                           capture_output=True, text=True, encoding="utf8", errors="replace")
        v = verdict(p.stdout + p.stderr)
        print({"failed": "fails", "passed": "passes"}.get(v, v), flush=True)
        return v

    ok = prove(os.path.join(ROOT, a.file), a.old, a.new, run) == ("failed", "passed")
    print("PROVEN" if ok else "NOT PROVEN: it must fail without the fix and pass with it")
    sys.exit(not ok)


if __name__ == "__main__":
    main()
