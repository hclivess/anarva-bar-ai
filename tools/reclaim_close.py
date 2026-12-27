#!/usr/bin/env python3
"""The death told of a builder sent to a wreck or a repair, closed against the builders that died at it.

`[ANV-RECLAIM]` tells the chance that the builder dies before the reclaim is over (`dies=`), and its parts: at the wreck, on
the way, under their towers, to foes nobody saw. The truth is the harness's own record of deaths (live_track.txt). A job is
over by the builder's next pick (`[ANV-RECLAIM]`, `[ANV-PICK]`), its death or its time, and is charged only the danger of the
seconds it lasted. The jobs by the chance told should die as often as told; the last column is their wrecks' metal, or the
worth of the health a repair gives back. Repairs (`[ANV-REPAIR]`) are closed the same way, a guarded one until the next pick,
and one sent with no danger told is counted: 394 were in v1a164 and v1a165, and 52 of their builders died.

    python -I tools/reclaim_close.py RUN [RUN...]
"""
import math
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PICK = re.compile(r"\[ANV-(?:RECLAIM|REPAIR|PICK)\].*?\bf=(\d+) u=(\d+)\b")
TOLD = re.compile(r"\[ANV-RECLAIM\] f=(\d+) u=(\d+) feature .*? t=(\d+) .*?kept=(\d+)/.*? dies=([\d.]+)")
MEND = re.compile(r"\[ANV-REPAIR\] f=(\d+) u=(\d+) \S+ (repairs|guards) #\d+ \S+ worth=(-?\d+) in (\d+) s \+ walk (\d+) s"
                  r"(?: dies=([\d.]+))?")
EDGES = (0.0, 0.1, 0.25, 0.5, 0.75)


def deaths(track):
    """When each unit died, from the harness's `D frame id ...` rows"""
    rows = (x.split() for x in track if x.startswith("D "))
    return {int(r[2]): int(r[1]) for r in rows}


def jobs(lines, dead, mends=False):
    """Each reclaim (or repair) picked: the chance told, its seconds, those it lasted, whether its builder died, its metal"""
    picks, told = {}, []
    for x in lines:
        m = PICK.search(x)
        if not m:
            continue
        picks.setdefault(int(m[2]), []).append(int(m[1]))
        m = (MEND if mends else TOLD).search(x)
        if m and mends and m[7]:
            told.append((int(m[1]), int(m[2]), max(int(m[5]) + int(m[6]), 1), int(m[4]), float(m[7]), m[3] == "guards"))
        elif m and not mends:
            told.append((int(m[1]), int(m[2]), int(m[3]), int(m[4]), float(m[5]), False))
    out = []
    for f, u, secs, metal, p, stays in told:
        end = max(dead.get(u, 0), f + secs * 30) if stays else f + secs * 30
        over = min([end] + [x for x in picks[u] if x > f])
        died = f <= dead.get(u, -1) <= over
        out.append((p, secs, ((dead[u] if died else over) - f) / 30, int(died), metal))
    return out


def untold(lines):
    """The repairs sent with no danger told"""
    return sum(1 for x in lines if (m := MEND.search(x)) and not m[7])


def charged(job):
    """The deaths told for the seconds a job lasted: its told danger a second, times those seconds"""
    p, secs, lasted, _, _ = job
    # (told in hundredths: 1.00 is anything from 0.995)
    return -math.log(1 - min(p, 0.995)) * lasted / secs if secs else 0.0


def rows(js):
    """The jobs by the chance told: name, jobs, seconds lasted, deaths told, deaths that came, metal"""
    out = []
    for lo, hi in zip(EDGES, EDGES[1:] + (1.01,)):
        w = [j for j in js if lo <= j[0] < hi]
        if w:
            out.append((f"told {lo:.2f}-{min(hi, 1.0):.2f}", len(w), sum(j[2] for j in w), sum(map(charged, w)),
                        sum(j[3] for j in w), sum(j[4] for j in w)))
    return out


def main():
    for run in sys.argv[1:]:
        base = os.path.join(run if os.path.isdir(run) else os.path.join(ROOT, "runs", run), "g00")
        track = os.path.join(base, "LuaUI", "Config", "live_track.txt")
        name = os.path.basename(os.path.dirname(base))
        if not os.path.exists(track):
            print(f"{name}: no record of deaths (live_track.txt), nothing to close against")
            continue
        with open(track, encoding="utf-8", errors="replace") as f:
            dead = deaths(f)
        with open(os.path.join(base, "infolog.txt"), encoding="utf-8", errors="replace") as f:
            log = [x for x in f if PICK.search(x)]
        js = jobs(log, dead)
        print(f"{name}: {len(js)} reclaims with a told chance of death" + ("" if js else " (logged from v1a166 on)"))
        for n, k, secs, told, died, metal in rows(js):
            print(f"  {n:15} {k:5} jobs {secs:7.0f} s, deaths told {told:6.1f}, came {died:4}, wrecks of {metal:7} metal")
        ms = jobs(log, dead, mends=True)
        print(f"{name}: {len(ms)} repairs with a told chance of death, {untold(log)} sent with none told")
        for n, k, secs, told, died, worth in rows(ms):
            print(f"  {n:15} {k:5} jobs {secs:7.0f} s, deaths told {told:6.1f}, came {died:4}, health worth {worth:7}")


if __name__ == "__main__":
    main()
