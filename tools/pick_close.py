"""Close every job forecast against what happened (CLAUDE.md, central thesis).

A job the round gives out (`[ANV-COMMAND] ... split ... #u=n/m:def@x,z`, the lead) was picked on that builder's
`[ANV-PICK]` line with `t=` seconds to its finish (walk and build, at the build power the pick counted: `bp=` where
logged). Its truth is the frame the building of that kind at that place was done (memory: `truth.txt` born/done;
real: `[ANV-FRAMES]` is too coarse, so a real game needs its deep capture: `--deep <replay_id>`).

Prints, per kind, how many leads finished within half to twice their forecast, how many late (and how late), how
many never finished by the game's end, and the open frames each had beside it. Owner, 2026-12-21: "still you stall
like a retard and build 5 buildings at once" (own1911: Experimental Gantry forecast 71 s at bp=1970, 16% done 7 min on).

  python -I tools/pick_close.py runs/sim/kn_0/g00 [--team 0] [-v]
"""
import re
import sys
import os
from collections import defaultdict

FPS = 30


def foot(name):
    # the matching radius: a pick's place and the building's own can differ by the engine's snap (8) and facing
    return 48.0


def main():
    a = sys.argv[1:]
    if not a:
        print(__doc__)
        return
    d = a[0]
    team = int(a[a.index("--team") + 1]) if "--team" in a else 0
    verbose = "-v" in a
    log = os.path.join(d, "infolog.txt")
    truth = os.path.join(d, "truth.txt")
    picks = {}  # u -> (frame, {(def,x,z): t, bp})
    leads = []  # (frame, u, def, x, z, t, bp)
    seen = set()
    pk = re.compile(r"\[ANV-PICK\] f=(\d+) u=(\d+) ")
    job = re.compile(r"(\w+):(\w+)@(-?\d+),(-?\d+) v=(-?[\d.e+]+) t=(\d+)\[([^\]]*)")
    sp = re.compile(r"\[ANV-COMMAND\] f=(\d+) round=\d+ split .*")
    lead = re.compile(r"#(\d+)=\d+/\d+:(\w+)@(-?\d+),(-?\d+)")
    for line in open(log, encoding="utf8", errors="replace"):
        m = pk.search(line)
        if m:
            f, u = int(m.group(1)), int(m.group(2))
            js = {}
            for jm in job.finditer(line):
                bp = re.search(r"\bbp=([\d.]+)", jm.group(7))
                js[(jm.group(2), int(jm.group(3)), int(jm.group(4)))] = (int(jm.group(6)), float(bp.group(1)) if bp else None)
            picks[u] = (f, js)
            continue
        m = sp.search(line)
        if m:
            f = int(m.group(1))
            for lm in lead.finditer(line):
                u, df, x, z = int(lm.group(1)), lm.group(2), int(lm.group(3)), int(lm.group(4))
                p = picks.get(u)
                if not p or f - p[0] > 10 * FPS:
                    continue
                t = p[1].get((df, x, z))
                if t is None:
                    continue
                # a job given again in a later round is the same job: counted from its first lead
                if (df, x, z) in seen:
                    continue
                seen.add((df, x, z))
                leads.append((f, u, df, x, z, t[0], t[1]))
    born = []  # (f, id, def, x, z)
    done = {}
    last = 0
    for line in open(truth, encoding="utf8", errors="replace"):
        p = line.split()
        if len(p) < 7 or p[0] not in ("born", "done"):
            continue
        f, t = int(p[1]), int(p[2])
        last = max(last, f)
        if t != team:
            continue
        if p[0] == "born":
            born.append((f, int(p[3]), p[4], float(p[5]), float(p[6])))
        else:
            done[int(p[3])] = f
    used = set()
    rows = defaultdict(lambda: [0, 0, 0, 0, 0, []])  # kind: near, late, early, never, unbegun, ratios
    for f, u, df, x, z, t, bp in leads:
        # the frame begun for it: that kind there, born at or after the lead, the first not paired yet
        c = [b for b in born if b[2] == df and b[0] >= f - FPS and (b[3] - x) ** 2 + (b[4] - z) ** 2 <= foot(df) ** 2 and b[1] not in used]
        r = rows[df]
        if not c:
            r[4] += 1
            continue
        b = min(c)
        used.add(b[1])
        fin = done.get(b[1])
        want = max(t, 1) * FPS
        if fin is None:
            r[3] += 1
            real = last - f
            r[5].append(real / want)
            if verbose:
                print(f"  never  f={f} u={u} {df}@{x},{z} t={t}s bp={bp} open {real/FPS:.0f}s by the end")
            continue
        real = fin - f
        q = real / want
        r[5].append(q)
        if q > 2:
            r[1] += 1
        elif q < 0.5:
            r[2] += 1
        else:
            r[0] += 1
        if verbose and (q > 2 or q < 0.5):
            print(f"  {'late ' if q > 2 else 'early'}  f={f} u={u} {df}@{x},{z} t={t}s real={real/FPS:.0f}s x{q:.1f} bp={bp}")
    print(f"{d} team {team}: {len(leads)} leads, game to f={last}")
    print("kind              near  late early never unbegun  median real/forecast")
    tot = [0, 0, 0, 0, 0]
    for k, r in sorted(rows.items(), key=lambda kv: -(kv[1][1] + kv[1][3])):
        q = sorted(r[5])
        med = q[len(q) // 2] if q else float("nan")
        print(f"{k:16s} {r[0]:5d} {r[1]:5d} {r[2]:5d} {r[3]:5d} {r[4]:7d}  {med:6.2f}")
        for i in range(5):
            tot[i] += r[i]
    print(f"{'all':16s} {tot[0]:5d} {tot[1]:5d} {tot[2]:5d} {tot[3]:5d} {tot[4]:7d}")


if __name__ == "__main__":
    main()
