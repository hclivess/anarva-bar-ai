"""Tier advancement of one game, as text: when each side finished its first lab of tech 2 and 3 and its first unit of that
tech, next to the players who won 1v1 on the same map (a line saying so when there are none; never BARb as the yardstick,
CLAUDE.md). The same numbers as the live page's Tier advancement chart: both come from tools/live.py (tiers,
winner_tiers), so they can't disagree.

    python -I tools/tiers.py <run>
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import live  # noqa: E402


NAMES = {}


def nm(u):
    """the unit's in-game name (the run's live_names.txt, else the newest run's: the defs are the game's), code if none"""
    return NAMES.get(u, u)


def load_names(run):
    import glob
    own = os.path.join(live.ROOT, "runs", run, "g00", "LuaUI", "Config", "live_names.txt")
    got = sorted(glob.glob(os.path.join(live.ROOT, "runs", "*", "g00", "LuaUI", "Config", "live_names.txt")),
                 key=os.path.getmtime)
    p = own if os.path.exists(own) else (got[-1] if got else None)
    if p:
        for ln in open(p, encoding="utf-8", errors="replace"):
            c = ln.rstrip("\n").split("\t")
            if len(c) >= 2:
                NAMES[c[0]] = c[1]


def mm(s):
    return "%d:%02d" % (s // 60, s % 60)


def line(steps):
    return "  ".join(f"T{tl} {'lab ' if st == 'lab' else 'unit'} {mm(t)} {nm(u)}" for tl, st, t, u in steps) or "T1 only"


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    run = sys.argv[1]
    load_names(run)
    sd = live.sides(live.setup(run))
    ours = live.tiers(run, sd)
    for k in ("us", "them"):
        names = ", ".join(sd.get(k, {}).get("names", [])) if isinstance(sd.get(k), dict) else ""
        print(f"{'ours' if k == 'us' else 'opponent'}{' (' + names + ')' if names else ''}: {line(ours.get(k, []))}")
    w, which = live.winner_tiers(live.mapname(run))
    print(f"\n{which}" + (":" if w else ""))
    for rid, name, end, steps in w:
        print(f"  {name} ({rid[:8]}, won at {mm(end)}): {line(steps)}")


if __name__ == "__main__":
    main()
