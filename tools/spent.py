"""Where each side's metal went, by minute: what stands plus what died, at its price times how far it was built.

    python -I tools/spent.py runs/<run> [minute ...]

Written on 2026-12-27 for v1a165, where both sides made the same metal to 30:00 and theirs then outgrew ours: the page told
the metal made and the army, not what the rest was spent on. Raised and captured units count for the side that holds them, and
a reclaimed one leaves the sums: the total is near the metal made, not equal to it. Commanders are left out."""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import watch

ROWS = ("fighters", "towers", "extractors", "energy", "labs", "constructors", "construction turrets", "resurrection bots",
        "other buildings", "other units")
RAISERS = {"armrectr", "cornecro", "legrezbot"}
ENERGY = re.compile(r"(win|solar|advsol|sol|tide|fus|geo|afust?|ckfus)$")
EXTRACTOR = re.compile(r"(mex|moho|mext|mexun)\w*$")


def group(kind, flags):
    """What a unit of this kind was bought for; None for a Commander"""
    moves, armed, lab, builder = (flags & bit for bit in (watch.MOVES, watch.ARMED, 4, watch.BUILDER))
    if re.match(r"(arm|cor|leg)com", kind):
        return None
    if kind in RAISERS:
        return "resurrection bots"
    if lab:
        return "labs"
    if moves:
        return "constructors" if builder else "fighters" if armed else "other units"
    if EXTRACTOR.search(kind):
        return "extractors"
    if ENERGY.search(kind):
        return "energy"
    return "construction turrets" if builder else "towers" if armed else "other buildings"


def spent(snap, deaths, frame, price, flags):
    """{group: [[put in by us, by them], [of it lost by us, by them]]} from the look at `frame` and the deaths up to it"""
    out = {}
    held = [(u[0], u[2], u[7], 0) for u in snap] + [(d[2], d[4], d[7], 1) for d in deaths if d[0] <= frame]
    for ours, kind, built, dead in held:
        g = group(kind, flags.get(kind, 0))
        if g:
            row, worth = out.setdefault(g, [[0, 0], [0, 0]]), price.get(kind, 0) * built / 100
            row[0][not ours] += worth
            row[1][not ours] += worth * dead
    return out


def main(run, minutes):
    frames, snaps, _, name = watch.read(run)
    told = watch.track(run)
    if told is None:
        return print("no live_track.txt: a game before the deaths were recorded")
    price, flags = watch.costs(), {u[2]: u[3] for s in snaps for u in s}
    print(f"{run} on {name}: metal put in, ours / theirs (of it lost)")
    for m in minutes or range(8, int(frames[-1] / 1800) + 1, 8):
        i = next((i for i, f in enumerate(frames) if f >= m * 1800), None)
        if i is None:
            continue
        rows = spent(snaps[i], told[1], frames[i], price, flags)
        whole = [sum(r[0][s] for r in rows.values()) for s in (0, 1)]
        print(f"\n{m:g}:00  {whole[0]:,.0f} / {whole[1]:,.0f}")
        for g in ROWS:
            if g in rows:
                (a, b), (x, y) = rows[g]
                share = [100 * v / (w or 1) for v, w in zip((a, b), whole)]
                print(f"  {g:21}{a:>9,.0f} / {b:<9,.0f}{share[0]:3.0f}% / {share[1]:.0f}%".ljust(56) + f"({x:,.0f} / {y:,.0f})")


if __name__ == "__main__":
    main(os.path.basename(sys.argv[1].rstrip("/\\")), [float(v) for v in sys.argv[2:]])
