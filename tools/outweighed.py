"""In what fights do fighters fall: for each dead ground fighter of either side, both sides' ground fighters within 700 of it (metal)
at the last look before, the other side's towers and Commander there, told by three-minute steps. Needs the harness's `units_hist` and the
`[HARNESS] dead`/`[ANV] lost` lines; where a death has no line, a fighter gone from the history is not counted.
    python -I -X utf8 tools/outweighed.py v1a220 v1a222 [--to 30]
4v4 only: teams 0-3 are ours."""
import re, sys, sqlite3, collections, bisect

ROWS = "select name,cost_m,static,builder,armed,air from unitdefs"
D = {n: (m, s, b, a, air) for n, m, s, b, a, air in sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True).execute(ROWS)}


def fighter(n):
    return n in D and D[n][3] and not D[n][1] and not D[n][2] and not D[n][4]


def looks(run, to):
    """(frame, [(ours, name, x, z)]) of every look at the map up to minute `to`"""
    f, rows = None, []
    for l in open(f"runs/{run}/g00/LuaUI/Config/live_units_hist.txt", encoding="utf8", errors="replace"):
        q = l.rstrip("\n").split("\t")
        if len(q) == 1 and q[0].isdigit():
            if f is not None:
                yield f, rows
            f, rows = int(q[0]), []
            if f > to * 1800:
                return
        elif len(q) > 6 and q[1] in D and q[6] == "100":
            rows.append((int(q[0]) < 4, q[1], int(q[3]), int(q[4])))


def main():
    a = sys.argv[1:]
    to = int(a[a.index("--to") + 1]) if "--to" in a else 60
    runs = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] != "--to")]
    for run in runs:
        dead = []
        for l in open(f"runs/{run}/g00/infolog.txt", encoding="utf8", errors="replace"):
            m = re.search(r"\]\[f=(\d+)\].*\[ANV\] lost (\w+) t=\d+s by=\S+ at=\((-?\d+),(-?\d+)\)", l)
            if m and fighter(m[2]):
                dead.append((int(m[1]), m[2], int(m[3]), int(m[4])))
        dead.sort()
        res = collections.defaultdict(lambda: collections.Counter())
        last, i = None, 0
        for f, rows in looks(run, to):
            while i < len(dead) and dead[i][0] <= f:
                fr, n, x, z = dead[i]
                i += 1
                if last is None:
                    continue
                us = them = tow = 0
                for o, k, x2, z2 in last:
                    if (x2 - x) ** 2 + (z2 - z) ** 2 > 490000:
                        continue
                    if fighter(k):
                        us += D[k][0] * o
                        them += D[k][0] * (not o)
                    elif not o and D[k][3]:
                        tow += D[k][0]
                r, c = res[fr // 5400], D[n][0]
                r["all"] += c
                r["alone (no other within 700)" if us <= c else "x"] += c
                foe = them + tow
                r["outweighed 2x" if foe > 2 * us else "outweighed" if foe > us else "even or better" if foe else "nobody seen near"] += c
                r["towers there"] += c * (tow > them)
            last = rows
        print(run)
        for t in sorted(res):
            r = res[t]
            r.pop("x", 0)
            print(f"  {t*3:2d}-{t*3+3:2d} lost {r['all']:6.0f}: " + ", ".join(f"{k} {100*v/r['all']:.0f}%" for k, v in sorted(r.items(), key=lambda x: -x[1]) if k != "all"))


if __name__ == "__main__":
    main()
