#!/usr/bin/env python3
"""The energy forecast a refusal rests on, closed against the store the game had.

A builder's option is refused for energy (`[ANV-EWAIT] ... path=... waits: kind@Ts:short`) when the store is forecast to
fall below what its draw needs at second T. The path says the store every 10 s ahead without that option, and the game went
on without it too: the store the game then had (`[ANV-SIM] e=`) is the truth of the path.

- by seconds ahead: what the path said, what the store was, how many refusals read lower than the truth by more than the
  shortage itself (`would have fitted`: at T the store held more than the path said by at least `short`);
- the kinds refused, with their metal, the metal in store at the time, and how many of them would have fitted.

What it can't say: the store afterwards also holds what was decided after the refusal (a Solar put up, a lab left idle), so a
refusal that made its builder build energy reads as one that would have fitted. `--quiet` counts only the refusals after which
no energy producer of ours was finished before T.

    python -I tools/ewait_close.py RUN [RUN...] [--from m:ss] [--to m:ss] [--quiet]
"""
import bisect
import collections
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def frames(s):
    m, x = s.split(":")
    return (int(m) * 60 + int(x)) * 30


def read(run):
    """The run's refusals, its store by frame, its metal by frame, and the frames an energy producer was finished"""
    base = run if os.path.isdir(run) else os.path.join(ROOT, "runs", run)
    log = os.path.join(base, "g00", "infolog.txt")
    wait, store, ups = [], [], []
    for l in open(log, encoding="utf-8", errors="replace"):
        if "[ANV-SIM] f=" in l:
            m = re.search(r"f=(\d+) m=([\d.]+)/\S+ e=([\d.]+)/", l)
            if m:
                store.append((int(m[1]), float(m[3]), float(m[2])))
        elif "[ANV-EWAIT] f=" in l and " path=" in l:
            m = re.search(r"f=(\d+) u=(\d+) e=([\d.]+) path=(\S+) waits: (.*)", l)
            if m:
                ks = re.findall(r"(\w+)@(\d+)s:(\d+)(?!\S*:walk)", m[5])
                wait.append((int(m[1]), [float(x) for x in m[4].split(",")], [(k, int(t), float(s)) for k, t, s in ks]))
    truth = os.path.join(base, "g00", "truth.txt")
    if os.path.exists(truth):
        power = re.compile(r"arm(solar|advsol|win|fus|afus|geo|ageo|tide|makr)$|cor(solar|advsol|win|fus|afus|geo|ageo|tide)$")
        for l in open(truth):
            p = l.split()
            if p[0] == "done" and p[2] == "0" and power.match(p[4]):
                ups.append(int(p[1]))
    return wait, sorted(store), ups


def at(store, f, i=1):
    """The store at frame `f`, between the two log lines round it; None past the game's end"""
    k = bisect.bisect_left(store, (f,))
    if k >= len(store) or k == 0:
        return store[0][i] if k == 0 and store else None
    a, b = store[k - 1], store[k]
    return a[i] + (b[i] - a[i]) * (f - a[0]) / max(1, b[0] - a[0])


def main():
    a = sys.argv[1:]
    lo, hi, quiet = 0, 10**9, "--quiet" in a
    a = [x for x in a if x != "--quiet"]
    for k in ("--from", "--to"):
        if k in a:
            i = a.index(k)
            v = frames(a[i + 1])
            lo, hi = (v, hi) if k == "--from" else (lo, v)
            del a[i:i + 2]
    ahead = collections.defaultdict(list)
    kinds = collections.defaultdict(lambda: [0, 0, 0.0])
    for run in a:
        wait, store, ups = read(run)
        n = fit = 0
        for f, path, ks in wait:
            if not lo <= f < hi:
                continue
            for i, said in enumerate(path):
                t = at(store, f + 300 * i)
                if t is not None:
                    ahead[i * 10].append((said, t))
            for k, t, short in ks:
                if t >= 10 * (len(path) - 1):
                    continue
                if quiet and any(f < u <= f + 30 * t for u in ups):
                    continue
                i, w = t // 10, (t % 10) / 10
                said, had = path[i] * (1 - w) + path[i + 1] * w, at(store, f + 30 * t)
                if had is None:
                    continue
                ok = had - said >= short
                n, fit = n + 1, fit + ok
                e = kinds[k]
                e[0], e[1], e[2] = e[0] + 1, e[1] + ok, e[2] + at(store, f, 2)
        print(f"{run}: {n} options refused for energy, {fit} would have fitted ({100 * fit / max(1, n):.0f}%)")
    print("\nseconds ahead: store said, store had (means), said lower by over 200, said higher by over 200")
    for s in sorted(ahead):
        v = ahead[s]
        c = len(v)
        print(f"  {s:3d}  {sum(x[0] for x in v) / c:6.0f} {sum(x[1] for x in v) / c:6.0f}   "
              f"{sum(x[1] - x[0] > 200 for x in v) / c:4.0%} {sum(x[0] - x[1] > 200 for x in v) / c:4.0%}   of {c}")
    print("\nkind refused, times, would have fitted, metal in store then (mean)")
    for k, (c, ok, m) in sorted(kinds.items(), key=lambda x: -x[1][0])[:16]:
        print(f"  {k:12s} {c:5d} {ok / c:5.0%} {m / c:6.0f}")


if __name__ == "__main__":
    main()
