"""Closes what a base's call says it saves (`[ANV-RAIDP] home|kept ... saved=`): against the metal of our buildings that really
fell within 900 of the place while the call says they would have fallen (from `now` to `after`, two minutes where `after` is
never). `saved` is worth, dearer than metal (a Construction Turret 1.3 times, a reactor more), and those called may have saved the rest: read the
size of the miss, not its last digit. Also how many were called for how many foes, and their walk.
    python -I -X utf8 tools/saved_close.py v1a224 v1a226"""
import re, sys, sqlite3, statistics as st

D = {n: (m, s) for n, m, s in sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True).execute("select name,cost_m,static from unitdefs")}


def main():
    for run in sys.argv[1:]:
        calls, fell = [], []
        for l in open(f"runs/{run}/g00/infolog.txt", encoding="utf8", errors="replace"):
            m = re.search(r"RAIDP\] f=(\d+) (home|kept) n=(\d+) at=\((-?\d+),(-?\d+)\) foes=(\d+) .*now=(\d+)s after=(\w+)s saved=(\d+)(?: kills=\d+ cost=\d+)? left=(\d+) called=(\d+)", l)
            if m:
                g = m.groups()
                calls.append((int(g[0]), int(g[3]), int(g[4]), int(g[5]), int(g[6]), None if g[7] == "inf" else int(g[7]), int(g[8]), int(g[9]), int(g[10])))
                continue
            m = re.search(r"\]\[f=(\d+)\].*\[ANV\] lost (\w+) t=\d+s by=(\S+) at=\((-?\d+),(-?\d+)\)", l)
            if m and D.get(m[2], (0, 0))[1]:
                fell.append((int(m[1]), D[m[2]][0], int(m[4]), int(m[5])))
        print(run, len(calls), "calls")
        for name, rows in (("goal waits (after told)", [c for c in calls if c[5]]), ("no goal (after=inf)", [c for c in calls if not c[5]])):
            if not rows:
                continue
            real = []
            for f, x, z, foes, now, after, saved, left, n in rows:
                a, b = f + now * 30, f + (after or now + 120) * 30
                real.append(sum(c for t, c, p, q in fell if a <= t <= b and (p - x) ** 2 + (q - z) ** 2 <= 810000))
            s = [c[6] for c in rows]
            print(f"  {name}: {len(rows)}; saved told median {st.median(s):.0f}, really fell there median {st.median(real):.0f}, mean {st.mean(s):.0f} v {st.mean(real):.0f}; "
                  f"told over ten times what fell: {100 * sum(a > 10 * max(b, 100) for a, b in zip(s, real)) / len(rows):.0f}%")
            print(f"     foes median {st.median(c[3] for c in rows):.0f}, called median {st.median(c[8] for c in rows):.0f}, most {max(c[8] for c in rows)}, walk median {st.median(c[4] for c in rows):.0f}s")


if __name__ == "__main__":
    main()
