"""How each kind of fighter trades: `python -P -X utf8 tools/trades.py <run> [<run> ...]`, both sides, all runs together.

By kind: the metal of it that died, the metal of fighters its last hits killed, and what its reach is beside its killers'
(the share of its lost metal that a longer gun took). Last hits only: a unit that softens a foe for another gets none of it,
and a death with no killer named is counted to nobody, so read kinds beside each other and not one figure as its worth."""
import collections
import sqlite3
import sys

sys.path.insert(0, "tools")
import watch


def main(runs):
    db = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    u = {n: (m, r or 0, s, b, a) for n, m, r, s, b, a in db.execute("select name,cost_m,range,static,builder,air from unitdefs")}
    fighter = lambda n: n in u and u[n][1] > 0 and not u[n][2] and not u[n][3]
    lost, kill, longer, unnamed = {True: collections.Counter(), False: collections.Counter()}, {True: collections.Counter(), False: collections.Counter()}, collections.Counter(), collections.Counter()
    by, foe = {True: collections.Counter(), False: collections.Counter()}, collections.defaultdict(collections.Counter)
    for run in runs:
        _, deaths, _, _ = watch.track(run)
        for d in deaths:
            ours, n, k = bool(d[2]), d[4], str(d[-1])
            if not fighter(n):
                continue
            m = u[n][0]
            lost[ours][n] += m
            if k not in u:
                unnamed[ours] += m
                continue
            by[ours]["air" if u[k][4] else "tower" if u[k][2] else "commander" if "com" in k[3:] else "fighter" if fighter(k) else "other"] += m
            longer[(ours, n)] += m * (u[k][1] > 1.15 * u[n][1])
            if fighter(k):
                kill[not ours][k] += m
                foe[(ours, n)][k] += m
    for ours in (True, False):
        t = sum(lost[ours].values())
        print("%s lost %d in fighters, killed %d by fighters; unnamed %d; killed by %s" % ("ours" if ours else "theirs", t, sum(kill[ours].values()), unnamed[ours], dict(by[ours].most_common())))
        for n in sorted(set(lost[ours]) | set(kill[ours]), key=lambda n: -lost[ours][n])[:16]:
            l, k = lost[ours][n], kill[ours][n]
            print("  %-12s cost %5d range %5d lost %6d killed %6d = %.2f, longer gun %3d%%, by %s"
                  % (n, u[n][0], u[n][1], l, k, k / max(1, l), 100 * longer[(ours, n)] / max(1, l), " ".join(a for a, _ in foe[(ours, n)].most_common(3))))


if __name__ == "__main__":
    main(sys.argv[1:])
