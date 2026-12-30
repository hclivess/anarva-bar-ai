"""The game as fast as a person plays it: a 4v4 against BARb hard_aggressive (bonus: tools/bonus.txt) in the real engine at 1x, judged on what a player
of ours feels as a frozen brain. At 4-8x the engine waits for a deciding brain and none of it shows (owner, 2026-12-30: "you need to
add a normal speed game to your testing pipeline with these tests").

    python -I tools/speed1.py                      # plays 28 minutes (as long to the clock) with the INSTALLED DLL, then judges
    python -I tools/speed1.py --judge <infolog>    # judges a game already played, a person's too

A second is what it refuses at, everywhere: a player who answers later than that is felt as asleep.
  busy    in any 5 minutes, the brain's longest stretch without a pause of each minute (`[ANV-SEAT] behind=`) a second or more on average
  late    a line of the brain's comes out a second or more after the frame it was decided for
  thought one thought takes a second or more (`[ANV-SLOW] ms=`)
  passed  a first factory planned next and passed over twice (`stop_gates.passed_over`)
  short   the game ended before the minutes asked for: the rest is not known
  speed   the game ran slower than real time, or so fast that it proves nothing"""
import argparse
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
ROOT = os.path.dirname(HERE)
SECOND = 30     # frames
BLOCK = 9000    # frames in 5 minutes
LINE = re.compile(r"\[t=(\d+):(\d+):([\d.]+)\]\[f=0*(\d+)\].*?\[ANV-(\w+)\] f=(\d+)(.*)")


def judge(text, asked=0):
    """(the faults, the figures told either way) of one game's infolog; `asked`: the game minutes it was to be played for"""
    import stop_gates
    busy, late, slow, clock, by = {}, [], [], [], {}
    for l in text.split("\n"):
        if "[ANV-PLAN]" in l or "[ANV] built" in l:
            by.setdefault(l.rstrip().rpartition("@t")[2], []).append(l)
        m = LINE.match(l)
        if not m:
            continue
        at, tag, f, rest = int(m.group(4)), m.group(5), int(m.group(6)), m.group(7)
        clock.append((int(m.group(1)) * 3600 + int(m.group(2)) * 60 + float(m.group(3)), at))
        late.append((at - f, f))
        if tag == "SEAT":
            b = re.search(r"behind=(\d+)", rest)
            if b and f:
                busy.setdefault((f - 1) // BLOCK, []).append(int(b.group(1)))
        elif tag == "SLOW":
            b = re.search(r"ms=(\d+)", rest)
            if b:
                slow.append((int(b.group(1)), f))
    if not clock:
        return ["no line of ours in the log"], []
    clk = lambda f: f"{f // 1800}:{f // 30 % 60:02d}"
    faults = []
    means = {k: sum(v) / len(v) for k, v in busy.items()}
    for k, v in sorted(means.items()):
        if v >= SECOND:
            faults.append(f"busy: {k * 5}:00-{k * 5 + 5}:00, {v:.0f} frames without a pause in each minute's longest stretch")
    late.sort()
    worst, thought = late[-1], max(slow, default=(0, 0))
    if worst[0] >= SECOND:
        faults.append(f"late: a line {worst[0]} frames after its decision at {clk(worst[1])}; {sum(x[0] >= SECOND for x in late)} of {len(late)} a second or more")
    if thought[0] >= 1000:
        faults.append(f"thought: {thought[0]} ms at {clk(thought[1])}")
    for t, ls in sorted(by.items()):
        over = stop_gates.passed_over("\n".join(ls))
        if over:
            faults.append(f"passed: player {t}'s first factory planned next and passed over {len(over) + 1} times, again at {clk(over[0][0] * 30)}")
    # what was not played is not passed (speed1_once, 2026-12-30: lost at 20:16 and told as a PASS of 28 minutes)
    if clock[-1][1] < (asked - 1) * 1800:
        faults.append(f"short: over at {clk(clock[-1][1])} of {asked}:00, nothing is known of the brain after that")
    # from the first minute on: before it the game loads
    run = [c for c in clock if c[1] >= 1800]
    pace = (run[-1][1] - run[0][1]) / SECOND / max(run[-1][0] - run[0][0], 1e-6) if len(run) > 1 else 0.0
    if not 0.98 <= pace <= 1.1:
        faults.append(f"speed: {pace:.2f}x real time")
    told = [f"{clk(clock[-1][1])} played at {pace:.2f}x, {len(late)} lines",
            "busy, frames by 5 minutes: " + " ".join(f"{k * 5}:{v:.0f}" for k, v in sorted(means.items())),
            f"late, frames: median {late[len(late) // 2][0]}, one in twenty {late[int(len(late) * .95)][0]}, one in a hundred {late[int(len(late) * .99)][0]}, worst {worst[0]}",
            f"thoughts over 100 ms: {sum(s[0] > 100 for s in slow)}, the longest {thought[0]} ms at {clk(thought[1])}"]
    return faults, told


def bar_open():
    """Whether BAR or another engine runs: its DLL is held and its time shared, so nothing is played beside it"""
    out = subprocess.run(["tasklist", "/NH", "/FO", "CSV"], capture_output=True, text=True, errors="replace").stdout.lower()
    return any(n in out for n in ('"spring.exe"', '"spring-headless.exe"', '"beyond-all-reason.exe"'))


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--judge", default="", help="an infolog already written; nothing is played")
    ap.add_argument("--out", default=os.path.join(ROOT, "runs", "speed1", "g00"),
                    help="the game's folder, <run>/g00 so the live page shows it")
    ap.add_argument("--minutes", type=int, default=28, help="game minutes: the owner's freeze was worst from 25:00")
    a = ap.parse_args()
    log = a.judge
    if not log:
        if bar_open():
            print("REFUSED: BAR or a game is running: not played, so not passed")
            sys.exit(1)
        log = os.path.join(a.out, "infolog.txt")
        if os.path.exists(log):
            os.remove(log)    # a game that fails to start must not be judged by the one before
        subprocess.run([sys.executable, "-I", os.path.join(HERE, "run_match.py"), a.out, "--ai0", "Anarva:anarva", "--ai1", "BARb:hard_aggressive",
                        "--map", "Angel Crossing 1.5.1", "--boxes", "0,1,0,0.34;0,1,0.8,1", "--n0", "4", "--n1", "4", "--side0", "Armada",
                        "--side1", "Cortex", "--game-minutes", str(a.minutes), "--minutes", str(a.minutes + 6), "--speed", "1"],
                       stdout=subprocess.DEVNULL, check=False)
        if not os.path.exists(log):
            print("FAIL: the game did not start")
            sys.exit(1)
    faults, told = judge(open(log, encoding="utf-8", errors="replace").read(), 0 if a.judge else a.minutes)
    print("\n".join(told))
    print("\n".join("FAIL " + f for f in faults) or "PASS: no player of ours froze at normal speed in the time played")
    sys.exit(1 if faults else 0)


if __name__ == "__main__":
    main()
