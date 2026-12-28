"""How long extractors live with and without an armed building of their side near: `python -P -X utf8 tools/mex_life.py [--to MIN] <run> ...`

By side, to MIN (15:00): extractor-minutes stood with one within `NEAR` and without, how many died in each state, deaths per
100 extractor-minutes; and the same split by whether one of the other side's fighters came within `NEAR` that minute, so a safe
spot at home isn't read as the tower's doing."""
import collections
import sqlite3
import sys

sys.path.insert(0, "tools")
import watch

NEAR = 450.0  # about a light tower's reach: a measuring choice of this tool


def frames(run):
    """(frame, its rows (ours, name, x, z, finished)) of the harness's record, every 5 s; the first four teams are ours"""
    f, rows = None, []
    with open(f"runs/{run}/g00/LuaUI/Config/live_units_hist.txt", encoding="utf-8", errors="replace") as fh:
        for line in fh:
            q = line.rstrip("\n").split("\t")
            if len(q) == 1:
                if rows:
                    yield f, rows
                f, rows = int(q[0]), []
            elif len(q) >= 7:
                rows.append((int(q[0]) < 4, q[1], int(q[3]), int(q[4]), int(q[6]) >= 100))
    if rows:
        yield f, rows


def main(args):
    to = 15
    if args and args[0] == "--to":
        to, args = int(args[1]), args[2:]
    db = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    u = {n: (r or 0, s, b) for n, r, s, b in db.execute("select name,range,static,builder from unitdefs")}
    is_mex = lambda n: "mex" in n or "moho" in n
    stood, died = collections.Counter(), collections.Counter()
    met, fell = collections.Counter(), collections.Counter()
    near = lambda q, x, z: any((a - x) ** 2 + (b - z) ** 2 <= NEAR * NEAR for a, b in q)
    for run in args:
        before = {}
        for f, rows in frames(run):
            if f >= to * 1800:
                break
            tower, foe, mex = collections.defaultdict(list), collections.defaultdict(list), {}
            for side, n, x, z, done in rows:
                if not done or n not in u:
                    continue
                if is_mex(n):
                    mex[(side, x, z)] = 1
                elif u[n][0] > 0 and "com" not in n[3:6]:
                    if u[n][1]:
                        tower[side].append((x, z))
                    elif not u[n][2]:
                        foe[not side].append((x, z))
            # an extractor gone with nothing of theirs near is an upgrade begun, not a loss
            for k, (t, raid) in before.items():
                if k not in mex and raid:
                    died[(k[0], t)] += 1
                    fell[(k[0], t)] += 1
            before = {}
            for side, x, z in mex:
                t, raid = near(tower[side], x, z), near(foe[side], x, z)
                before[(side, x, z)] = (t, raid)
                stood[(side, t)] += 1 / 12
                met[(side, t)] += raid / 12
    for side in (True, False):
        for t in (False, True):
            k = (side, t)
            print("%-6s %-16s stood %5d extractor-minutes, raiders near in %4d (%2d%%), %3d died: %5.1f per 100 minutes stood, %5.1f per 100 with raiders near" % (
                "ours" if side else "theirs", "tower near" if t else "no tower near", stood[k], met[k],
                100 * met[k] / max(1, stood[k]), died[k], 100 * died[k] / max(1, stood[k]), 100 * fell[k] / max(1, met[k])))


if __name__ == "__main__":
    main(sys.argv[1:])
