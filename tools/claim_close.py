"""Close the forecast of their extractors (`[ANV-CLAIM]`, `Brain::their_claims`) against where theirs stood.

The income chain forecasts which metal spots the other side has taken and from when. The raid and the scout act on
that forecast before any extractor is seen (CLAUDE.md, central thesis: every forecast is closed against what happened).
This tool pairs each forecast with the truth, minute by minute:

- `hit`: claimed spots that had an extractor of theirs standing then (within `--reach` of the spot);
- `claimed`: all spots claimed as standing by then;
- `standing`: their extractors standing then.

Precision = hit/claimed (a claim that is empty sends a raid to nothing), recall = hit/standing (what the forecast
misses goes unraided until seen). Memory games only: the truth comes from `truth.txt`.

    python -I tools/claim_close.py runs/sim/ka_0 [runs/sim/ka_1 ...] [--reach 100] [--team 1]
"""
import argparse
import os
import re


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="+")
    # how far an extractor may stand from its spot's centre and still mine it (elmos); BAR's extractor radius is 50-ish
    # on most maps, the footprint 48: 100 covers both, the same reach the raid reads (`reach_m`)
    ap.add_argument("--reach", type=float, default=100.0)
    ap.add_argument("--team", default="1", help="their team in truth.txt")
    a = ap.parse_args()
    tot = [0, 0, 0]
    for run in a.runs:
        g = os.path.join(run, "g00")
        # their extractors' lives: (x, z, born_s, dead_s)
        life = {}
        for line in open(os.path.join(g, "truth.txt")):
            w = line.split()
            if len(w) < 7 or w[2] != a.team or "mex" not in w[4]:
                continue
            if w[0] == "born":
                life[w[3]] = [float(w[5]), float(w[6]), int(w[1]) / 30, 1e9]
            elif w[0] == "dead" and w[3] in life:
                life[w[3]][3] = int(w[1]) / 30
        # the forecast as last told before each minute
        claims = []
        for line in open(os.path.join(g, "infolog.txt"), errors="ignore"):
            m = re.search(r"\[ANV-CLAIM\] f=(\d+) n=\d+ at=(\S*)", line)
            if m:
                at = [tuple(map(float, c.split(","))) for c in m.group(2).split(";") if c]
                claims.append((int(m.group(1)) / 30, at))
        print(f"{run}: minute  claimed  standing  hit  precision  recall")
        for minute in range(2, 37):
            t = minute * 60
            told = [c for c in claims if c[0] <= t]
            if not told:
                continue
            up = [c for c in told[-1][1] if c[2] <= t]
            stand = [v for v in life.values() if v[2] <= t < v[3]]
            hit = sum(1 for c in up if any((v[0] - c[0]) ** 2 + (v[1] - c[1]) ** 2 <= a.reach ** 2 for v in stand))
            tot[0] += hit
            tot[1] += len(up)
            tot[2] += len(stand)
            if minute % 2 == 0 or minute <= 12:
                pr = hit / len(up) if up else 0
                rc = hit / len(stand) if stand else 0
                print(f"  {minute:>5}  {len(up):>7}  {len(stand):>8}  {hit:>3}  {pr:>9.2f}  {rc:>6.2f}")
    if tot[1] and tot[2]:
        print(f"all: precision {tot[0] / tot[1]:.2f} recall {tot[0] / tot[2]:.2f} (minute-claims {tot[1]}, minute-extractors {tot[2]})")


if __name__ == "__main__":
    main()
