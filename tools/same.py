"""Same decisions: a change of structure must leave every decision as it was.

Replays recorded games' decision tapes (`decide`) with the code as it stands and keeps what the AI decided: every order
it gave, with its content (`decide --orders`), and its log without the lines that hold time (they differ run to run on
the same code; nothing decided reads them). `record` keeps that as the baseline; `check` replays again and fails at the
first order or line that differs, with the frame it happened at.

A replay is deterministic: two replays of rs275 to 6:00 on the same code differed only in `[ANV-TIME]` and the
`[ANV-START]` load timings (2026-12-03). So any difference `check` finds was made by the change.

    python -I tools/same.py record [--to 25:00] [--set NAME]
    python -I tools/same.py check  [--to 25:00] [--set NAME]

The tapes: rs275/g00 team 0 (1v1 against BARb, the gate tape) and rs278/g00 team 8 (an 8v8 of Anarvas). Baselines go to
runs/same/<set>/. Builds `decide` in core-rs/target/tools3.
"""
import argparse, os, re, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORE = os.path.join(ROOT, "core-rs")
TAPES = [("rs275", "g00", 0), ("rs278", "g00", 8)]
# the log lines that hold the machine's time, not a decision
TIMED = re.compile(r"\[ANV-TIME\]|\[ANV-FRAME\]|\[ANV-PANIC\]|\[ANV-START\] (ms|ground|fields) ")


def build():
    env = dict(os.environ, CARGO_TARGET_DIR="target/tools3")
    r = subprocess.run(["cargo", "build", "--release", "--example", "decide"], cwd=CORE, env=env, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(r.stderr[-3000:])
    return os.path.join(CORE, "target", "tools3", "release", "examples", "decide.exe" if os.name == "nt" else "decide")


def replay(exe, run, g, team, to, out):
    os.makedirs(out, exist_ok=True)
    base = os.path.join(out, f"{run}_{g}_{team}")
    t = time.time()
    with open(base + ".log", "w", encoding="utf8", newline="\n") as f:
        p = subprocess.Popen([exe, os.path.join(ROOT, "runs", run, g), "--team", str(team), "--to", to, "--orders", base + ".orders"],
                             cwd=CORE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf8", errors="replace")
        for l in p.stdout:
            if not TIMED.search(l):
                f.write(l)
        p.wait()
    if p.returncode != 0:
        sys.exit(f"{run}/{g} team {team}: decide failed ({p.returncode})")
    return base, time.time() - t


def first_diff(a, b):
    with open(a, encoding="utf8") as fa, open(b, encoding="utf8") as fb:
        n = 0
        for la, lb in zip(fa, fb):
            n += 1
            if la != lb:
                return n, la.rstrip("\n"), lb.rstrip("\n")
        ra, rb = fa.readline(), fb.readline()
        if ra or rb:
            return n + 1, ra.rstrip("\n") or "(ended)", rb.rstrip("\n") or "(ended)"
    return None


def count(p):
    with open(p, encoding="utf8") as f:
        return sum(1 for _ in f)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["record", "check"])
    ap.add_argument("--to", default="25:00")
    ap.add_argument("--set", default=None, help="baseline name (default: the --to time)")
    a = ap.parse_args()
    name = a.set or a.to.replace(":", "")
    exe = build()
    keep = os.path.join(ROOT, "runs", "same", name)
    now = os.path.join(ROOT, "runs", "same", name + "_now")
    bad = 0
    for run, g, team in TAPES:
        if not os.path.exists(os.path.join(ROOT, "runs", run, g, f"tape_{team}.txt")):
            print(f"{run}/{g} team {team}: no tape, skipped")
            continue
        base, secs = replay(exe, run, g, team, a.to, keep if a.what == "record" else now)
        tag = f"{run}/{g} team {team} to {a.to}"
        if a.what == "record":
            print(f"{tag}: baseline {count(base + '.orders')} orders, {count(base + '.log')} log lines ({secs:.0f} s)")
            continue
        was = os.path.join(keep, os.path.basename(base))
        if not os.path.exists(was + ".orders"):
            sys.exit(f"{tag}: no baseline, run `same.py record --to {a.to}` on the code before the change")
        for kind in ("orders", "log"):
            d = first_diff(was + "." + kind, base + "." + kind)
            if d:
                bad += 1
                print(f"{tag}: {kind} DIFFER at line {d[0]}\n  was: {d[1][:400]}\n  now: {d[2][:400]}")
                break
        else:
            print(f"{tag}: same, {count(base + '.orders')} orders and {count(base + '.log')} log lines ({secs:.0f} s)")
    if a.what == "check":
        print("FAIL" if bad else "PASS")
        sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
