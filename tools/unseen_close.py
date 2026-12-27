"""Closes the reckoning of their army (`[ANV-ARMY] … budget=`, `enemy_ctx` in brain/army.rs) against what truly stood.

    python -P -X utf8 tools/unseen_close.py runs/v1a173 [runs/v1a174 …] [--log <a decide replay of it>]

The truth is the recorder's (`tools/watch.py`): the metal of their armed, moving units that are no builders and no
Commander, by how far each is built. The budget looks one crossing of the map ahead and the truth is that moment's, so a
right one reads a little high. 1v1s only: in a team game the log's figure is one team's share of several armies."""
import bisect
import os
import re
import statistics
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import watch  # noqa: E402

FEW = 300  # metal: under it one unit more or less doubles the army, so the share within twice is told apart above it


def told(lines):
    """{frame: (what the army did, budget)} of the log's army decisions."""
    out = {}
    for l in lines:
        m = re.search(r"\[ANV-ARMY\] f=(\d+) (\w+).* budget=([\d.]+)", l)
        if m:
            out[int(m[1])] = (m[2], float(m[3]))
    return out


def army(units, cost):
    """The metal of their fighters in one snapshot of the recorder."""
    return sum(cost(u[2]) * (u[7] if u[7] <= 1 else u[7] / 100) for u in units
               if not u[0] and u[3] & 1 and u[3] & 2 and not u[3] & 8)


def close(said, frames, true):
    """[(frame, budget, truth at the next snapshot)] for every decision the recording covers."""
    out = []
    for f, (_, b) in sorted(said.items()):
        i = bisect.bisect_left(frames, f)
        if i < len(frames):
            out.append((f, b, true[i]))
    return out


def summary(pairs):
    """(decisions with an army over FEW, within half to twice, under half, over twice, the middle one's ratio)"""
    r = [b / t for _, b, t in pairs if t > FEW]
    return len(r), sum(.5 <= x <= 2 for x in r), sum(x < .5 for x in r), sum(x > 2 for x in r), \
        statistics.median(r) if r else 0.0


def main():
    args = sys.argv[1:]
    log = None
    if "--log" in args:
        i = args.index("--log")
        log = args[i + 1]
        del args[i:i + 2]
    price = watch.costs()

    def cost(kind):
        v = price.get(kind) or 0
        return (v[0] if isinstance(v, (tuple, list)) else v) or 0
    for a in args:
        run = os.path.basename(a.rstrip("/\\"))
        path = log or os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "runs", run, "g00", "infolog.txt")
        with open(path, encoding="utf8", errors="replace") as h:
            said = told(h)
        frames, snaps, *_ = watch.read(run)
        pairs = close(said, frames, [army(s, cost) for s in snaps])
        n, near, low, high, mid = summary(pairs)
        print(f"{run}: {len(pairs)} reckonings, {n} with their army over {FEW} metal: {near} within half to twice, "
              f"{low} under half, {high} over twice, the middle one {mid:.2f} of the truth")
        for f, b, t in sorted(pairs, key=lambda p: -abs(p[1] - p[2]))[:5]:
            print(f"  {watch.clock(f)} {said[f][0]}: reckoned {b:.0f}, stood {t:.0f}")


if __name__ == "__main__":
    main()
