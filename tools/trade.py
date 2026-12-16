"""The game's trade, by metal: what each kind of ours lost and to what, and what each kind of ours killed.

CLAUDE.md (Large issues first): after every game, rank the faults by metal lost, from metal in against metal killed
per kind, who killed what of ours. An in-memory game reads its truth (truth.txt: `born`, `done`, `dead f team id def x z
killer_team killer_id killer_def`); a real game its deep capture (`runs/replays_deep.db`, id ours-<run>).

A unit killed before it was finished is a frame: its metal is what was put in so far, which neither record holds, so
frames are counted apart, by number, never at the finished unit's cost (sim jq3: 9 Bulldogs killed 0-2 frames after
their builds began in an overrun plant read as 9,000 metal lost, the largest loss of the game).

    python -I tools/trade.py runs/<run>/g00 [--rows 10]
"""
import argparse
import collections
import os
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stop_gates import our_teams  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEEP = os.path.join(ROOT, "runs", "replays_deep.db")


def deaths(g00, ours):
    """(def, team, finished, killer_team, killer_def) for every unit that died, or None when the game has no record"""
    truth = os.path.join(g00, "truth.txt")
    if os.path.isfile(truth):
        done, out = set(), []
        for ln in open(truth, encoding="utf-8", errors="replace"):
            p = ln.split()
            if p[0] == "done" and len(p) >= 4:
                done.add(p[3])
            elif p[0] == "dead" and len(p) >= 10:
                out.append((p[4], int(p[2]), p[3] in done, int(p[7]), p[9]))
        return out
    if not os.path.isfile(DEEP):
        return None
    rid = "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00)))
    c = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
    rows = c.execute("select def, team, done_f is not null, killer_team, killer_def from d_unit "
                     "where replay_id=? and died_f is not null", (rid,)).fetchall()
    return [(d, t, bool(f), kt if kt is not None else -1, kd or "-") for d, t, f, kt, kd in rows] or None


def main():
    a = argparse.ArgumentParser()
    a.add_argument("g00")
    a.add_argument("--rows", type=int, default=10)
    o = a.parse_args()
    ours = set(our_teams(o.g00)) or {0}
    rows = deaths(o.g00, ours)
    if rows is None:
        raise SystemExit("no record of deaths (no truth.txt, no deep capture)")
    cost = dict(sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True).execute("select name, cost_m from unitdefs").fetchall())
    lost, frames, killed, pair = (collections.Counter() for _ in range(4))
    for d, t, fin, kt, kd in rows:
        if t in ours:
            if fin:
                lost[d] += cost.get(d, 0)
                pair[(d, kd)] += cost.get(d, 0)
            else:
                frames[d] += 1
        elif kt in ours and fin:
            killed[kd] += cost.get(d, 0)
    tl, tk = sum(lost.values()), sum(killed.values())
    print(f"finished units: lost {tl:.0f} metal, killed {tk:.0f} metal ({tk / max(tl, 1):.2f} killed per metal lost); "
          f"frames lost {sum(frames.values())} (not counted in metal)")
    fmt = lambda c: ", ".join(f"{k if isinstance(k, str) else k[0] + '<' + k[1]} {v:.0f}" for k, v in c.most_common(o.rows))  # noqa: E731
    print("  lost by our kind:      " + fmt(lost))
    print("  lost by (ours<killer): " + fmt(pair))
    print("  killed by our kind:    " + fmt(killed))
    if frames:
        print("  frames lost:           " + ", ".join(f"{k} {v}" for k, v in frames.most_common(o.rows)))


if __name__ == "__main__":
    main()
