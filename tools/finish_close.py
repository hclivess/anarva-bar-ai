"""Close every builder job's forecast seconds against when it was really done (issue #156, owner 2026-12-21: "youre
still building 10 things at once").

Each job given leaves `[ANV-GO] f u def@x,z v= t=` (t: the walk and build seconds the pick forecast). The world's truth
(`truth.txt`, memory games: `done f team id def x z`) says when the building at that site was finished. Pairs them and
prints real/forecast, split by how many frames of ours stood open at the same moment, so it shows whether spreading the
builders over many frames is what makes jobs finish late. A job never finished in the game is counted apart (lost or
left).

    python -I tools/finish_close.py runs/sim/<run>[/g00] [--team 0]
"""
import os, re, sys
from collections import defaultdict

GO = re.compile(r"\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@(-?\d+),(-?\d+) v=(-?[\d.]+) t=([\d.inf]+)(?! held)")
FPS = 30.0


def load(run, team):
    g = run if os.path.exists(os.path.join(run, "truth.txt")) else os.path.join(run, "g00")
    log = os.path.join(g, "infolog.txt" if team == 0 else f"infolog_t{team}.txt")
    gos = []
    for line in open(log, errors="ignore"):
        if "[ANV-GO]" in line and " held" not in line:
            m = GO.search(line)
            if m:
                f, u, d, x, z, v, t = m.groups()
                gos.append((int(f), int(u), d, float(x), float(z), float(v), float(t)))
    born, done, dead = [], [], {}
    for line in open(os.path.join(g, "truth.txt"), errors="ignore"):
        p = line.split()
        if p and p[0] in ("born", "done") and len(p) >= 7 and p[2] == str(team):
            (born if p[0] == "born" else done).append((int(p[1]), int(p[3]), p[4], float(p[5]), float(p[6])))
        elif p and p[0] in ("dead", "reclaimed") and len(p) >= 4 and p[2] == str(team):
            dead[int(p[3])] = (int(p[1]), p[0] if p[0] == "reclaimed" else (p[8] if len(p) > 8 else "?"))
    return gos, born, done, dead


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    team = int(sys.argv[sys.argv.index("--team") + 1]) if "--team" in sys.argv else 0
    run = args[0]
    gos, born, done, dead = load(run, team)
    done_of = {i: f for f, i, *_ in done}
    # a frame stands open from its birth to its finish or its end (killed, reclaimed)
    shut = {b[1]: min(done_of.get(b[1], 10 ** 9), dead.get(b[1], (10 ** 9,))[0]) for b in born}
    why = defaultdict(int)
    # a job is the frame of its def at its site begun after it was given: the first one born within a footprint of it
    rows, never = [], 0
    used = set()
    for f, u, d, x, z, v, t in gos:
        hit = next((b for b in born if b[0] >= f and b[2] == d and b[1] not in used
                    and (b[3] - x) ** 2 + (b[4] - z) ** 2 <= 48 ** 2), None)
        if hit is None:
            never += 1
            why["never begun"] += 1
            continue
        used.add(hit[1])
        end = done_of.get(hit[1])
        if end is None:
            never += 1
            k = dead.get(hit[1])
            why["killed unfinished" if k and k[1] != "reclaimed" else "reclaimed unfinished" if k else "left unfinished"] += 1
            continue
        # frames of ours standing open when this one was given: born, not done, not this one
        open_n = sum(1 for b in born if b[0] <= f and b[1] != hit[1] and shut[b[1]] > f
                     and b[2] not in ("armcom", "corcom"))
        rows.append((f, u, d, t, (end - f) / FPS, open_n))
    print(f"{run}: {len(gos)} jobs given, {len(rows)} closed, {never} never finished ({', '.join(f'{k} {n}' for k, n in sorted(why.items()))})")
    if not rows:
        return
    buckets = defaultdict(list)
    for r in rows:
        if r[3] > 0:
            buckets[min(r[5], 12) // 3].append(r[4] / r[3])
    print("open frames  jobs  real/forecast median  p25  p75")
    for k in sorted(buckets):
        a = sorted(buckets[k])
        n = len(a)
        print(f"  {k*3:2d}-{k*3+2:<2d}{'+' if k == 4 else ' '}     {n:4d}  {a[n//2]:6.2f}  {a[n//4]:6.2f}  {a[3*n//4]:6.2f}")
    a = sorted(r[4] / r[3] for r in rows if r[3] > 0)
    n = len(a)
    within = sum(1 for x in a if 0.5 <= x <= 2.0)
    print(f"all: median {a[n//2]:.2f}, within half to twice {within}/{n}, over twice {sum(1 for x in a if x > 2)}, "
          f"under half {sum(1 for x in a if x < 0.5)}")
    if "-v" in sys.argv:
        for r in rows:
            print("  f=%d u=%d %s forecast=%.0fs real=%.0fs open=%d" % r)


if __name__ == "__main__":
    main()
