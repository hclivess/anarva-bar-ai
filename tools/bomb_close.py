"""Close every bomber run's forecast against what happened (`[ANV-BOMB]`, `Brain::bomb_run`).

A run is sent with its forecast: the building it bombs, its worth, the bombers' loss in metal, those lost before the drop,
the building's health and one bomber's pass. This pairs each send with the truth of the game (truth.txt):
- killed: the target died while the run was out, and by a bomber of the run;
- lost: the run's bombers that died while it was out, against the forecast's loss over a bomber's value.

Usage: python -I tools/bomb_close.py runs/sim/kd_0 [runs/sim/kd_1 ...]
"""
import re
import sys
from pathlib import Path

SEND = re.compile(r"\[ANV-BOMB\] f=(\d+) send (\S+)#(\d+) at \(([-\d]+),([-\d]+)\) n=(\d+) members=([\d,]+) worth=(\S+) loss=(\S+) lost_out=(\S+) hp=(\S+) pass=(\S+)")
END = re.compile(r"\[ANV-BOMB\] f=(\d+) end #(\d+) gone=(\w+) left=(\d+)/(\d+)")


def runs_of(arg):
    p = Path(arg)
    return [p / "g00"] if (p / "g00").is_dir() else [p]


def close(g):
    log = (g / "infolog.txt").read_text(errors="replace")
    sends = [m for m in SEND.finditer(log)]
    ends = [m for m in END.finditer(log)]
    dead = {}
    for line in (g / "truth.txt").read_text(errors="replace").splitlines():
        w = line.split()
        if w and w[0] == "dead" and len(w) >= 10:
            dead[int(w[3])] = (int(w[1]), int(w[2]), w[4], int(w[7]) if w[7].lstrip("-").isdigit() else -1, int(w[8]) if w[8].lstrip("-").isdigit() else -1)
    rows = []
    for s in sends:
        f0, t = int(s.group(1)), int(s.group(3))
        members = [int(x) for x in s.group(7).split(",")]
        end = next((e for e in ends if int(e.group(2)) == t and int(e.group(1)) >= f0), None)
        f1 = int(end.group(1)) if end else 10**9
        td = dead.get(t)
        killed = td is not None and f0 <= td[0] <= f1 + 30 and td[4] in members
        died = [u for u in members if u in dead and f0 <= dead[u][0] <= f1]
        worth, loss, lost_out = float(s.group(8)), float(s.group(9)), float(s.group(10))
        rows.append((f0, s.group(2), t, len(members), worth, loss, lost_out, killed, len(died), (f1 - f0) / 30 if end else None))
    return rows


def main(args):
    if not args:
        print(__doc__)
        return 2
    tot = [0, 0, 0, 0.0, 0.0]
    for a in args:
        for g in runs_of(a):
            rows = close(g)
            print(f"{g}: {len(rows)} runs")
            for f0, name, t, n, worth, loss, lost_out, killed, died, secs in rows:
                m, s = divmod(f0 // 30, 60)
                print(f"  {m}:{s:02d} {name}#{t} n={n} worth={worth:.0f} loss={loss:.0f} lost_out={lost_out:.2f} -> killed={killed} died={died}/{n} s={secs if secs is None else round(secs)}")
                tot[0] += 1
                tot[1] += killed
                tot[2] += died
                tot[3] += worth if killed else 0.0
                tot[4] += worth
    if tot[0]:
        print(f"all: {tot[0]} runs, killed {tot[1]} ({tot[1] / tot[0]:.2f} of forecast kills), bombers lost {tot[2]}, worth taken {tot[3]:.0f} of {tot[4]:.0f}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
