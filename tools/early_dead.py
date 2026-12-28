"""What died early and to what, both sides: `python -P -X utf8 tools/early_dead.py [--to MIN] <run> [<run> ...]` (to 10:00)

By class (constructors, fighters, extractors, towers, other): the metal lost, to which kinds, and for the constructors how far
from the nearest fighter of their own side they fell."""
import collections
import sqlite3
import sys

sys.path.insert(0, "tools")
import watch


def main(args):
    to = 10 * 1800
    if args and args[0] == "--to":
        to, args = int(args[1]) * 1800, args[2:]
    db = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    u = {n: (m, r or 0, s, b) for n, m, r, s, b in db.execute("select name,cost_m,range,static,builder from unitdefs")}

    def cls(n):
        m, r, s, b = u.get(n, (0, 0, 0, 0))
        if "com" in n[3:6]:
            return "commander"
        if "mex" in n or "moho" in n:
            return "extractors"
        if b and not s:
            return "constructors"
        return ("towers" if r else "other buildings") if s else "fighters" if r else "other units"

    for run in args:
        tracks, deaths, _, _ = watch.track(run)
        at = collections.defaultdict(list)
        for v in tracks.values():
            if cls(v[2]) == "fighters":
                for p in v[3]:
                    if p[0] < to:
                        at[p[0] // 60].append((bool(v[0]), p[1], p[2]))
        for ours in (True, False):
            lost, by, n, gap = collections.Counter(), collections.defaultdict(collections.Counter), collections.Counter(), []
            for d in deaths:
                if not isinstance(d[0], int) or d[0] >= to or bool(d[2]) != ours or d[4] not in u:
                    continue
                c = cls(d[4])
                n[c] += 1
                lost[c] += u[d[4]][0]
                by[c][str(d[-1]) if str(d[-1]) in u else "?"] += u[d[4]][0]
                if c == "constructors":
                    near = [((q[1] - d[5]) ** 2 + (q[2] - d[6]) ** 2) ** 0.5 for q in at[d[0] // 60] if q[0] == ours]
                    gap.append(min(near) if near else 9999)
            gap.sort()
            print(run, "ours" if ours else "theirs", "lost %d:" % sum(lost.values()),
                  "; ".join("%s %d of %d (%s)" % (c, n[c], m, " ".join("%s %d" % x for x in by[c].most_common(3))) for c, m in lost.most_common()),
                  "| own fighter from a dead constructor, median %d" % gap[len(gap) // 2] if gap else "")


if __name__ == "__main__":
    main(sys.argv[1:])
