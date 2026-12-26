#!/usr/bin/env python3
"""The danger told of a builder's way, closed against the builders that died on it.

`[ANV-WAY]` closes every walk to a job: how long it was, how much of it was walked, the chance told that the builder dies on
the way from foes nobody saw (`told`, `Brain::read_walks`) and whether it did. Per team: the walks, the seconds walked, the
deaths told and the deaths that came; then the walks by the chance told, which should die as often as told.

The chance is told for the whole way; a walk is charged only the danger of the seconds it walked (`charged`). Charged whole,
every walk broken off by a new job counted deaths nobody had told, and the forecast read as telling no walk from another.

    python -I tools/way_close.py RUN [RUN...]
"""
import math
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LINE = re.compile(r"\[ANV-WAY\] f=\d+ u=\d+ from=-?\d+ secs=([\d.]+) walked=([\d.]+) told=([\d.]+) died=([01])(?:.*@t(\d+))?")
EDGES = (0.0, 0.05, 0.1, 0.25, 0.5)


def read(lines):
    """Each closed walk: its team, its seconds, the seconds walked, the chance told, whether its builder died"""
    found = (LINE.search(x) for x in lines if "[ANV-WAY]" in x)
    return [(int(m[5] or 0), float(m[1]), float(m[2]), float(m[3]), int(m[4])) for m in found if m]


def charged(walk):
    """The deaths told for the seconds a walk was walked: its told danger a second, times those seconds"""
    _, secs, walked, told, _ = walk
    # (told is logged in thousandths: 1.000 is anything from 0.9995)
    return -math.log(1 - min(told, 0.9995)) * walked / secs if secs else 0.0


def rows(walks):
    """The walks by team, then by the chance told: name, walks, seconds walked, deaths told, deaths that came"""
    def row(name, ws):
        return name, len(ws), sum(w[2] for w in ws), sum(charged(w) for w in ws), sum(w[4] for w in ws)
    out = [row(f"team {t}", [w for w in walks if w[0] == t]) for t in sorted({w[0] for w in walks})]
    for i, lo in enumerate(EDGES):
        hi = EDGES[i + 1] if i + 1 < len(EDGES) else 1.01
        ws = [w for w in walks if lo <= w[3] < hi]
        if ws:
            out.append(row(f"told {lo:.2f}-{min(hi, 1.0):.2f}", ws))
    return out


def main():
    for run in sys.argv[1:]:
        base = run if os.path.isdir(run) else os.path.join(ROOT, "runs", run)
        with open(os.path.join(base, "g00", "infolog.txt"), encoding="utf-8", errors="replace") as f:
            walks = read(f)
        print(f"{os.path.basename(os.path.normpath(base))}: {len(walks)} walks of builders closed")
        for name, n, secs, told, died in rows(walks):
            per = 1000 * died / secs if secs else 0.0
            print(f"  {name:15} {n:5} walks {secs:7.0f} s walked, deaths told {told:6.1f}, came {died:4}, {per:5.1f} per 1,000 s")


if __name__ == "__main__":
    main()
