"""Is pressure kept up? Each fight's ground won, and what came of it: held or left, its wrecks worked or not, and whether the front went on.

    python -P -X utf8 tools/press.py <run>...

Owner, 2027-01-02: "you aolso need to learn to turn pressure into continous pressure advantage with the reclaims" (and 2026-12-31: "when youre moving the frontline
forward and winning, all the metal can be safely reclaimed using rezbots. if you are retreating, it is not so easy"). A fight is the fighters fallen in one place (1,500)
within a minute, 2,000 metal and more on both sides together. Its ground goes to the side with more fighters' metal within 1,500 a minute after. For each side's won fights, over the
three minutes after: the metal fallen there (what the wrecks hold is less: a wreck gives a part of its unit, and one blown to bits nothing); the share held all that
time; the share where a unit of that side that reclaims stood within 500, and how long after the fight the first was there; the share where its fighters there then
stood 1,000 nearer to the other side's beginning. Blind: what was really taken from each wreck is not recorded; a reclaimer near may be doing something else."""
import bisect
import collections
import os
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

AFTER = 5400


def fights(fell, least=2000.0, within=1500.0, span=1800):
    """Deaths (frame, x, z, ours?, metal) grouped to fights, the earliest first, each death in one: [(last frame, x, z, metal of ours, of theirs)]"""
    left, out = sorted(fell), []
    while left:
        a = left[0]
        g = [r for r in left if r[0] - a[0] <= span and (r[1] - a[1]) ** 2 + (r[2] - a[2]) ** 2 <= within ** 2]
        ids = set(map(id, g))
        left = [r for r in left if id(r) not in ids]
        m = sum(r[4] for r in g)
        if m >= least:
            out.append((g[-1][0], sum(r[1] * r[4] for r in g) / m, sum(r[2] * r[4] for r in g) / m, sum(r[4] for r in g if r[3]), sum(r[4] for r in g if not r[3])))
    return out


def main():
    import watch
    db = sqlite3.connect("runs/replays_deep.db")
    facts = {n: (m, bool(a), b or 0, bool(f)) for n, m, a, b, f in db.execute("select name,cost_m,armed,buildpower,air from unitdefs where not static")}
    fighter = {n for n, v in facts.items() if v[1] and not v[2] and "com" not in n[3:6]}
    worker = {n for n, v in facts.items() if v[2] and "com" not in n[3:6]}
    allof = {True: collections.Counter(), False: collections.Counter()}
    waits = {True: [], False: []}
    for run in sys.argv[1:]:
        t = watch.track(run)
        if not t:
            print(run, "not recorded")
            continue
        units, deaths = t[:2]
        at = {i: [p[0] for p in u[3]] for i, u in units.items()}
        first = {True: [], False: []}
        for u in units.values():
            if u[3] and u[3][0][0] < 900:
                first[bool(u[0])].append(u[3][0][1:3])
        base = {s: tuple(sum(c) / len(v) for c in zip(*v)) for s, v in first.items() if v}

        def near(f, x, z, r, kinds, s):
            out = []
            for i, u in units.items():
                if u[2] in kinds and bool(u[0]) == s:
                    j = bisect.bisect_right(at[i], f) - 1
                    if j >= 0 and f - at[i][j] <= 150 and (u[3][j][1] - x) ** 2 + (u[3][j][2] - z) ** 2 <= r * r:
                        out.append((i, facts[u[2]][0], u[3][j][1], u[3][j][2]))
            return out
        for f, x, z, mo, mt in fights([(d[0], d[5], d[6], bool(d[2]), facts[d[4]][0] * d[7] / 100) for d in deaths if d[4] in fighter and d[1] in units]):
            here = {s: near(f + 1800, x, z, 1500, fighter, s) for s in (True, False)}
            m = {s: sum(h[1] for h in here[s]) for s in here}
            if not m[True] and not m[False]:
                continue
            s = m[True] > m[False]
            c = allof[s]
            c["won"] += 1
            c["metal"] += mo + mt
            held = all(sum(h[1] for h in near(f + k, x, z, 1500, fighter, s)) > sum(h[1] for h in near(f + k, x, z, 1500, fighter, not s)) for k in (3600, AFTER))
            c["held"] += held
            c["held m"] += held * (mo + mt)
            w = next((k for k in range(0, AFTER + 1, 300) if near(f + k, x, z, 500, worker, s)), None)
            c["worked m"] += (w is not None) * (mo + mt)
            if w is not None:
                c["worked"] += 1
                waits[s].append(w / 30)
            bx, bz = base[not s]
            now = {h[0]: ((h[2] - bx) ** 2 + (h[3] - bz) ** 2) ** 0.5 for h in here[s]}
            then = 0
            for i, d in now.items():
                j = bisect.bisect_right(at[i], f + AFTER) - 1
                p = units[i][3][j]
                then += facts[units[i][2]][0] * (f + AFTER - p[0] <= 150 and ((p[1] - bx) ** 2 + (p[2] - bz) ** 2) ** 0.5 < d - 1000)
            c["went on"] += then > m[s] / 2
    for s, name in ((True, "ours"), (False, "BARb's")):
        c = allof[s]
        n = max(c["won"], 1)
        w = sorted(waits[s])
        print(f"{name:7} {c['won']} fights whose ground was won, {c['metal']:,.0f} metal fallen there | held three minutes {c['held'] / n:.0%} | a reclaimer there {c['worked'] / n:.0%} "
              f"({c['worked m'] / max(c['metal'], 1):.0%} of the metal), the first after {w[len(w) // 2] if w else 0:.0f} s (median) | most of its fighters 1,000 further on {c['went on'] / n:.0%}")


if __name__ == "__main__":
    main()
