"""Close the forecast of how long an extractor a raid kills stays gone (`t_c=` of `[ANV-RAIDP]`, `est::claims::dead_for`).

A raid's worth is the extractor's own price plus its metal a second for as long as it is gone, so a forecast too short
prices every raid too low. Each party sent is paired with the extractor of theirs that died at its target (within
`--reach`, before the next party was sent there), and its forecast with the seconds until that side began one there again.
One never begun again counts to the game's end, and both sides of the pair are cut at that same second.

The truth is `truth.txt` in a memory game and the deep recording (`ours-<run>` in runs/replays_deep.db) in a real one.

    python -I tools/gone_close.py runs/sim/n58_0 [runs/v1a90 ...] [--reach 100] [--ours 0] [--list]
"""
import argparse
import os
import re
import sqlite3

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SENT = re.compile(r"\[ANV-RAIDP\] f=(\d+) sent n=(\d+) of \d+ to \((-?\d+),(-?\d+)\).*? (\S*mex\S*|\S*moho\S*) worth=.*?t_c=(\d+)")


def mexes(run, ours):
    """Their extractors' lives, (x, z, born_s, dead_s or None, team), and the game's last second."""
    truth = os.path.join(run, "g00", "truth.txt")
    life, end = {}, 0.0
    if os.path.exists(truth):
        for line in open(truth, errors="ignore"):
            w = line.split()
            if len(w) < 7 or w[0] not in ("born", "dead"):
                continue
            end = max(end, int(w[1]) / 30)
            if w[2] == ours or not re.search("mex|moho", w[4]):
                continue
            if w[0] == "born":
                life[w[3]] = [float(w[5]), float(w[6]), int(w[1]) / 30, None, w[2]]
            elif w[3] in life:
                life[w[3]][3] = int(w[1]) / 30
        return list(life.values()), end
    db = os.path.join(ROOT, "runs", "replays_deep.db").replace("\\", "/")
    con = sqlite3.connect(f"file:{db}?mode=ro", uri=True, timeout=900)
    rid = "ours-" + os.path.basename(os.path.normpath(run))
    end = (con.execute("select max(f) from d_res where replay_id=?", (rid,)).fetchone()[0] or 0) / 30
    rows = con.execute("select x,z,born_f,died_f,team from d_unit where replay_id=? and team<>? "
                       "and (def like '%mex%' or def like '%moho%')", (rid, int(ours)))
    return [[x, z, b / 30, d / 30 if d and d > 0 else None, t] for x, z, b, d, t in rows], end


def pairs(sent, life, end, reach):
    """(second sent, forecast, truth) of every party whose target's extractor died, each death paired once."""
    out, used = [], set()
    near = lambda m, x, z: (m[0] - x) ** 2 + (m[1] - z) ** 2 <= reach * reach
    for i, (s, x, z, told) in enumerate(sent):
        until = next((t for t, x2, z2, _ in sent[i + 1:] if (x2 - x) ** 2 + (z2 - z) ** 2 <= reach * reach), end)
        died = [(m[3], k) for k, m in enumerate(life) if m[3] is not None and s <= m[3] <= until and k not in used and near(m, x, z)]
        if not died:
            continue
        d, k = min(died)
        used.add(k)
        back = min((m[2] for m in life if m[4] == life[k][4] and m[2] > d and near(m, x, z)), default=end)
        out.append((s, min(told, end - d), back - d))
    return out


def stood(sent, life, reach):
    """How many parties went to a spot where an extractor of theirs stood as they were sent."""
    return sum(any((m[0] - x) ** 2 + (m[1] - z) ** 2 <= reach * reach and m[2] <= s and (m[3] is None or m[3] > s) for m in life)
               for s, x, z, *_ in sent)


def main():
    """Print each run's forecasts against the truth, and the share of them within half to twice of it."""
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="+")
    ap.add_argument("--reach", type=float, default=100.0)  # as claim_close.py: an extractor's reach and its footprint
    ap.add_argument("--ours", default="0")
    ap.add_argument("--list", action="store_true")
    a = ap.parse_args()
    every = []
    for run in a.runs:
        life, end = mexes(run, a.ours)
        sent = [(int(m[1]) / 30, float(m[3]), float(m[4]), float(m[6]))
                for m in map(SENT.search, open(os.path.join(run, "g00", "infolog.txt"), encoding="utf8", errors="ignore")) if m]
        got = pairs(sent, life, end, a.reach)
        every += got
        if a.list:
            for s, told, true in got:
                print(f"  {int(s) // 60}:{int(s) % 60:02d} told {told:.0f} s, was {true:.0f} s")
        name = os.path.basename(os.path.normpath(run))
        # the odds each target was given (1 before they were logged: a guess was read as certain)
        text = open(os.path.join(run, "g00", "infolog.txt"), encoding="utf8", errors="ignore").read()
        odds = sum(float(o[1]) if (o := re.search(r" odds=([\d.]+)", m[0])) else 1.0
                   for m in re.finditer(r"\[ANV-RAIDP\] f=\d+ sent [^\n]*mex\w* worth=[^\n]*", text))
        if sent:
            print(f"{name}: {stood(sent, life, a.reach)} of {len(sent)} parties went where one stood, told {odds:.1f}")
        report(name, len(sent), got)
    if len(a.runs) > 1:
        report("all", None, every)


def report(name, sent, got):
    """One line: the parties, the kills at their targets, told over true and the share near."""
    head = f"{name}: " + (f"{sent} parties at extractors, " if sent is not None else "")
    if not got:
        print(head + "no target killed: nothing to close")
        return
    told, true = sum(g[1] for g in got), sum(g[2] for g in got)
    near = sum(1 for g in got if g[2] / 2 <= g[1] <= g[2] * 2)
    print(head + f"{len(got)} targets killed; gone told {told / len(got):.0f} s, was {true / len(got):.0f} s "
          f"({told / max(true, 1):.2f}x), {near} of {len(got)} within half to twice")


if __name__ == "__main__":
    main()
