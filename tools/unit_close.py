"""The labs' forecast of each kind of fighter, closed with what the kind then did:
`python -P -X utf8 tools/unit_close.py <run> [<run> ...] [--from MIN] [--to MIN]`

For every fighter a lab of ours picked (`[ANV-FAC] ... fighter`), its worth over its cost as told (`v`, by metal) and which part
of the worth it came from (the fight with their army, raiders on our side, raids of our own, the siege), beside the metal
fighters of the kind killed with their last hits for each metal of it lost (`tools/trades.py`, the same limits). Both are
read over the same minutes. The parts are converted worth, not metal."""
import collections
import re
import sqlite3
import sys

sys.path.insert(0, "tools")
import watch

PICK = re.compile(r"\[ANV-FAC\] f=(\d+) (?:next|execute) (\w+) fighter v=(\S+) ")


def told(path, lo, hi, cost):
    """By kind: metal picked, worth over cost by metal, and the four parts summed"""
    out = collections.defaultdict(lambda: [0.0] * 6)
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            m = PICK.search(line)
            if not m or not lo <= int(m[1]) < hi or m[2] not in cost:
                continue
            p = re.search(r"[ |]%s=\S+?\(n=(\d+) .*?fight=(-?\d+) raid=(-?\d+) prey=(-?\d+)(?: siege=(-?\d+))?" % m[2], line)
            q, c = out[m[2]], cost[m[2]]
            q[0] += c
            q[1] += c * float(m[3])
            if p:
                for i in range(4):
                    q[2 + i] += float(p[2 + i] or 0) / max(1, int(p[1]))
    return out


def main(args):
    lo, hi, runs = 0, 45 * 1800, []
    it = iter(args)
    for a in it:
        if a == "--from":
            lo = int(next(it)) * 1800
        elif a == "--to":
            hi = int(next(it)) * 1800
        else:
            runs.append(a)
    db = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    u = {n: (m, r or 0, s, b, t or 1) for n, m, r, s, b, t in db.execute("select name,cost_m,range,static,builder,tl from unitdefs")}
    cost = {n: x[0] for n, x in u.items()}
    fighter = lambda n: n in u and u[n][1] > 0 and not u[n][2] and not u[n][3]
    tot, lost, kill = collections.defaultdict(lambda: [0.0] * 6), collections.Counter(), collections.Counter()
    for run in runs:
        for n, q in told(f"runs/{run}/g00/infolog.txt", lo, hi, cost).items():
            tot[n] = [a + b for a, b in zip(tot[n], q)]
        for d in watch.track(run)[1]:
            if not isinstance(d[0], int) or not lo <= d[0] < hi or not fighter(d[4]):
                continue
            if d[2]:
                lost[d[4]] += cost[d[4]]
            elif fighter(str(d[-1])):
                kill[str(d[-1])] += cost[d[4]]
    parts = collections.defaultdict(lambda: [0.0] * 5)
    print("kind          level  picked  worth over cost  fight/raid/prey/siege     killed per metal lost")
    for n, q in sorted(tot.items(), key=lambda x: -x[1][0])[:26]:
        s = sum(max(0, x) for x in q[2:]) or 1
        print("%-14s %3d %8d %12.2f      %s %14.2f (lost %d)" % (
            n, u[n][4], q[0], q[1] / q[0], "/".join("%3d%%" % (100 * max(0, x) / s) for x in q[2:]), kill[n] / max(1, lost[n]), lost[n]))
    for n, q in tot.items():
        parts[u[n][4]] = [a + b for a, b in zip(parts[u[n][4]], [q[0]] + q[2:])]
    for t in (1, 2, 3):
        ks = [n for n in tot if u[n][4] == t]
        m = sum(tot[n][0] for n in ks)
        if m:
            print("level %d: picked %d, worth over cost %.2f, killed per metal lost %.2f; a metal of it: fight %.2f raid %.2f prey %.2f siege %.2f" % (
                t, m, sum(tot[n][1] for n in ks) / m, sum(kill[n] for n in ks) / max(1, sum(lost[n] for n in ks)), *[x / m for x in parts[t][1:]]))


if __name__ == "__main__":
    main(sys.argv[1:])
