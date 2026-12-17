"""The game's trade, by metal: what each kind of ours lost and to what, and what each kind of ours killed.

CLAUDE.md (Large issues first): after every game, rank the faults by metal lost, from metal in against metal killed
per kind, who killed what of ours. An in-memory game reads its truth (truth.txt: `born`, `done`, `dead f team id def x z
killer_team killer_id killer_def`); a real game its deep capture (`runs/replays_deep.db`, id ours-<run>).

A unit killed before it was finished is a frame: its metal is what was put in so far, which neither record holds, so
frames are counted apart, by number, never at the finished unit's cost (sim jq3: 9 Bulldogs killed 0-2 frames after
their builds began in an overrun plant read as 9,000 metal lost, the largest loss of the game).

    python -I tools/trade.py runs/<run>/g00 [--rows 10] [--from m:ss] [--to m:ss]

A window (`--from`, `--to`) counts only the deaths in it: an army ahead in metal that loses twice what it kills between
12:00 and 18:00 is the fault, not the whole game's sum (sims od62 seeds 0 and 7: 8,175 against 4,670 at 18:00, 16,867
lost against 8,701 killed).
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
    """(def, team, finished, killer_team, killer_def) for every unit that died, or None when the game has no record.
    A unit our own builders reclaimed is not one that died: its metal came back (BAR reclaim `unitEfficiency = 1`; v1a60:
    the store rose 60 -> 536 in 10 s as the Bot Lab #28028 was eaten at f=33152). The in-memory record writes it as
    `reclaimed`, kept out here; the deep capture as a death by our own team with no weapon, kept out too (counted as
    lost, the six labs eaten in v1a60 read as 7,900 metal lost). Nor is one gone with the game's end: what had no killer
    from the frame our last commander died is the loss itself, not a fault to rank (v1a60: 284 units, Solars and towers
    for the most part, in its last minute, read as 12,865 metal of Solars lost to `-`)"""
    truth = os.path.join(g00, "truth.txt")
    if os.path.isfile(truth):
        done, out = set(), []
        for ln in open(truth, encoding="utf-8", errors="replace"):
            p = ln.split()
            if p[0] == "done" and len(p) >= 4:
                done.add(p[3])
            elif p[0] == "dead" and len(p) >= 10:
                out.append((p[4], int(p[2]), p[3] in done, int(p[7]), p[9], int(p[1])))
        return out
    if not os.path.isfile(DEEP):
        return None
    rid = "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00)))
    c = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
    rows = c.execute("select def, team, done_f is not null, killer_team, killer_def, weapon, died_f from d_unit "
                     "where replay_id=? and died_f is not null", (rid,)).fetchall()
    coms = [f for d, t, _, _, _, _, f in rows if t in ours and d in ("armcom", "corcom", "legcom")]
    alive = c.execute("select count(*) from d_unit where replay_id=? and team in (%s) and def in ('armcom','corcom','legcom') "
                      "and died_f is null" % ",".join(str(t) for t in ours), (rid,)).fetchone()[0]
    end = max(coms) if coms and not alive else float("inf")
    return [(d, t, bool(f), kt if kt is not None else -1, kd or "-", df) for d, t, f, kt, kd, w, df in rows
            if not (t in ours and kt in ours and w is None) and not (t in ours and kd is None and df >= end)] or None


def main():
    a = argparse.ArgumentParser()
    a.add_argument("g00")
    a.add_argument("--rows", type=int, default=10)
    a.add_argument("--from", dest="t0", default=None, help="count deaths from m:ss")
    a.add_argument("--to", dest="t1", default=None, help="count deaths up to m:ss")
    o = a.parse_args()
    ours = set(our_teams(o.g00)) or {0}
    rows = deaths(o.g00, ours)
    if rows is None:
        raise SystemExit("no record of deaths (no truth.txt, no deep capture)")
    cost = dict(sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True).execute("select name, cost_m from unitdefs").fetchall())
    lost, frames, killed, pair = (collections.Counter() for _ in range(4))
    def frame(ms):
        m, _, sec = ms.partition(":")
        return (int(m) * 60 + int(sec or 0)) * 30
    lo = frame(o.t0) if o.t0 else float("-inf")
    hi = frame(o.t1) if o.t1 else float("inf")
    rows = [r for r in rows if lo <= r[5] < hi]
    for d, t, fin, kt, kd, _ in rows:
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
