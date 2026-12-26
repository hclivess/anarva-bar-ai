"""The run-up to an energy stall, from one game's infolog: every forecast state (`[ANV-SIM]`) in the seconds before it,
with the store, the make, the draws running now and those due within 30 s, and every order and energy decision given
between them (`[ANV-GO]`, `[ANV-ASSIST]`, the labs' `[ANV-FAC] next`, `[ANV-EWAIT]` lab holds). Shows which draw the
forecast already held, and which decision let it in.

    python -I tools/estall.py runs/sim/<name>/g00 [--at m:ss] [--before 40]

Without --at, the first stall the stop gates name (`tools/stop_gates.py`) is read.
"""

import re
import subprocess
import sys
from pathlib import Path

FPS = 30


def frame_of(line):
    m = re.search(r"\bf=(\d+)\b", line)
    return int(m.group(1)) if m else None


def first_stall(run):
    out = subprocess.run([sys.executable, "-I", str(Path(__file__).with_name("stop_gates.py")), str(run)],
                         capture_output=True, text=True, errors="replace").stdout
    for l in out.splitlines():
        m = re.search(r"STOP \[stall\s*\]\s+(\d+):(\d+)", l)
        if m:
            return (int(m.group(1)) * 60 + int(m.group(2))) * FPS
    return None


def flows(line):
    m = re.search(r" level=\S+ flows=(\S+)", line)
    if not m or m.group(1) == "-":
        return []
    out = []
    for x in m.group(1).split(";"):
        p = x.split(":")
        if len(p) < 11:
            continue
        try:
            start, e, left = float(p[0]), float(p[2]), float(p[3])
        except ValueError:
            continue
        planned = any(q.startswith(">") for q in p[11:])
        out.append((start, e, left, p[10].rstrip("-"), planned))  # "-": on low build priority
    return out


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return
    g00 = Path(args[0])
    at = None
    before = 40
    if "--at" in args:
        mm, ss = args[args.index("--at") + 1].split(":")
        at = (int(mm) * 60 + int(ss)) * FPS
    if "--before" in args:
        before = int(args[args.index("--before") + 1])
    if at is None:
        at = first_stall(g00.parent if g00.name == "g00" else g00)
    if at is None:
        print("no stall named")
        return
    lo = at - before * FPS
    print(f"stall at {at // FPS // 60}:{at // FPS % 60:02d} (f={at}), from f={lo}")
    for line in (g00 / "infolog.txt").open(encoding="utf-8", errors="replace"):
        f = frame_of(line)
        if f is None or f < lo or f > at + 2 * FPS:
            continue
        body = line.split("Anarva>: ", 1)[-1].strip()
        if "[ANV-SIM] f=" in line:
            m = re.search(r" e=([\d.]+)/(\d+) make=[\d.]+/([\d.]+) upkeep=([\d.]+)", line)
            if not m:
                continue
            fl = flows(line)
            now = sum(e for s, e, l, r, p in fl if s <= 0.0)
            soon = sum(e for s, e, l, r, p in fl if 0.0 < s <= 30.0)
            parts = " ".join(f"{e:.0f}@{s:.0f}+{l}{'p' if p else ''}r{r}" for s, e, l, r, p in
                             [(s, e, ('inf' if l == float('inf') else f'{l:.0f}'), r, p) for s, e, l, r, p in fl]
                             if s <= 30.0 and e > 0)
            print(f"  f={f} SIM e={float(m.group(1)):.0f}/{m.group(2)} net={float(m.group(3)) - float(m.group(4)):.0f} "
                  f"now={now:.0f} due30={soon:.0f} | {parts}")
        elif any(k in body for k in ("[ANV-GO]", "[ANV-ASSIST]", "[ANV-RESUME]")) or \
                ("[ANV-FAC]" in body and " next " in body) or ("[ANV-EWAIT]" in body and " lab #" in body):
            print(f"  f={f} {body[:200]}")


if __name__ == "__main__":
    main()
