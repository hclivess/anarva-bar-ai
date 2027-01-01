"""guard_rings.py <run> [...]: our units told to follow each other in a ring, so that none of them goes anywhere.

Read from the recorder's track (orders and places as they were): a unit guards another, which guards a third, and one of them
guards the first. Counted at a look every 10 s, with those that follow the ring. v1a266 27:00-30:20: two Fatboys led the side's
attack in such a ring and up to 21 stood with them while two bases fell.
Prints each ring's span, its units and its followers; exits 1 when one lasted longer than the 10 s an order needs to be put right.
"""
import collections
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
GUARD, LOOK = 25, 300   # Recoil's CMD_GUARD; frames between two looks


def rings(guards):
    """{unit: the one it guards} -> [(the ring's units, those led by it)], rings by their smallest unit"""
    got = collections.defaultdict(set)
    for u in guards:
        seen, x = [], u
        while x in guards and x not in seen:
            seen.append(x)
            x = guards[x]
        if x in seen:
            ring = tuple(sorted(seen[seen.index(x):]))
            got[ring].update(set(seen) - set(ring))
    return sorted((r, sorted(f)) for r, f in got.items())


def spans(units, dead, last):
    """[(ring, first look, last look, the most followers)], units: key -> [ours, team, kind, looks], dead: key -> frame"""
    at = collections.defaultdict(dict)
    for u, v in units.items():
        if not v[0]:
            continue
        for a, b in zip(v[3], v[3][1:] + [None]):
            if a[4] == GUARD and str(a[5]).startswith("#"):
                end = b[0] if b else dead.get(u, last)
                for f in range(-(-a[0] // LOOK) * LOOK, end, LOOK):
                    at[f][u] = int(a[5][1:])
    open_, out = {}, []
    for f in sorted(at):
        for ring, led in rings(at[f]):
            was = open_.get(ring)
            if was and f - was[2] <= LOOK:
                was[2], was[3] = f, max(was[3], len(led))
            else:
                open_[ring] = was = [ring, f, f, len(led)]
                out.append(was)
    return out


def main(runs):
    import watch
    bad = False
    for run in runs:
        units, dead, last, _ = watch.track(run)
        got = spans(units, {r[1]: r[0] for r in dead if r[2]}, last)
        m = lambda f: f"{f // 1800}:{f // 30 % 60:02d}"  # noqa: E731
        print(f"{run}: {len(got)} rings of ours, {sum(1 for g in got if g[2] > g[1])} longer than 10 s")
        for ring, a, b, led in sorted(got, key=lambda g: g[1] - g[2])[:12]:
            print(f"  {m(a)}-{m(b)} " + ", ".join(f"{units[u][2]} #{u}" for u in ring) + f"; {led} more follow them")
            bad |= b > a
    return int(bad)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
