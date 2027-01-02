"""When does our army stand about though it is the stronger one? Minute by minute, from the true places and orders, with the reason our own log gave.

    python -P -X utf8 tools/standing.py <run> [<run> ...] [--all]

A fighter stands about when it has no order, hasn't moved since the look before (10 s) and sees no fighter of theirs, nor has one in its reach. Each line: the minute, both sides' fighters in metal, how much of ours
stood about in the mean and theirs beside it, the place where most of it stood, and what the log said then: an attack waiting at its stop, or why no attack was sent (`held=inf`: one already out bars it).
Only minutes in which we had the larger army are told (`--all`: every one). Works on a running game too. By hand until 2027-01-02: in v1a273 it took an evening to see that 282 units stood at 27:30 with three
times their army (owner: "Good approach, turn it into tooling.")."""
import collections
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

LOOK = 300      # frames between two looks: 10 s
CELL = 800      # the map's squares a heap is told by


def last_row(rows, f):
    """The last row (frame, x, z, hp, order, target) at frame `f`, or None before the first"""
    return next((r for r in reversed(rows) if r[0] <= f), None)


def about(us, them, facts):
    """Of the fighters `us` at one look, [(unit, kind, x, z, order, moved?)], those that stand about, given the foes `them` [(kind, x, z)]"""
    out = []
    for u, k, x, z, order, moved in us:
        if order or moved:
            continue
        far = max(facts[k]["sight"], facts[k]["range"])
        if not any((x - a) ** 2 + (z - b) ** 2 <= far ** 2 for _, a, b in them):
            out.append((u, k, x, z))
    return out


def minutes(units, deaths, last, facts):
    """{minute: {"army": [ours, theirs], "about": [ours, theirs], "heap": Counter of squares}}: metal, each the mean of the minute's looks"""
    dead = collections.defaultdict(list)
    for d in deaths:
        dead[d[1]].append(d[0])
    fighters = {u: v for u, v in units.items() if (f := facts.get(v[2])) and f["armed"] and not f["builder"] and not f["air"] and f["speed"]}
    at, was, out = {u: 0 for u in fighters}, {}, {}
    for f in range(LOOK, last + 1, LOOK):
        now, sides = {}, ([], [])
        for u, (ours, _, k, rows) in fighters.items():
            i = at[u]
            while i < len(rows) and rows[i][0] <= f:
                i += 1
            at[u] = i
            # (one that changed hands has its old holder's rows under (id, frame): gone from that frame)
            if i and not (isinstance(u, tuple) and u[1] <= f) and not any(rows[i - 1][0] <= x <= f for x in dead.get(u, ())):
                r = rows[i - 1]
                now[u] = (r[1], r[2])
                sides[0 if ours else 1].append((u, k, r[1], r[2], int(r[4]), was.get(u) != (r[1], r[2])))
        m = out.setdefault(f // 1800, {"army": [0, 0], "about": [0, 0], "heap": collections.Counter(), "n": 0})
        m["n"] += 1
        for i in (0, 1):
            m["army"][i] += sum(facts[s[1]]["cost"] for s in sides[i])
            for _, k, x, z in about(sides[i], [(s[1], s[2], s[3]) for s in sides[1 - i]], facts):
                m["about"][i] += facts[k]["cost"]
                if i == 0:
                    m["heap"][(int(x // CELL), int(z // CELL))] += facts[k]["cost"]
        was = now
    for m in out.values():
        for k in ("army", "about"):
            m[k] = [v / m["n"] for v in m[k]]
    return out


def reasons(lines):
    """{minute: Counter of what our log said of attacks then}"""
    out = collections.defaultdict(collections.Counter)
    for ln in lines:
        if "[ANV-RAIDP]" not in ln or not (m := re.search(r"\bf=(\d+)", ln)):
            continue
        t = int(m[1]) // 1800
        if " none:" in ln:
            out[t]["barred by the attack out" if "held=inf" in ln else "none worth it" if "v=-" in ln else "no search" if "no search kept" in ln else "none found"] += 1
        elif "called off" in ln:
            out[t]["an attack called off"] += 1
    return out


def tell(ms, why, every=False):
    """The lines told"""
    out = []
    for t, m in sorted(ms.items()):
        (a, b), (i, j) = m["army"], m["about"]
        if not every and a <= b:
            continue
        heap = m["heap"].most_common(1)
        where = f"most near ({(heap[0][0][0] + .5) * CELL:.0f},{(heap[0][0][1] + .5) * CELL:.0f})" if heap else ""
        out.append(f"  {t:3d}:00 army {a:7.0f} v {b:7.0f} | stands about {i:6.0f} ({100 * i / max(a, 1):3.0f} %) v {j:6.0f} ({100 * j / max(b, 1):3.0f} %) | {where} | "
                   + ", ".join(f"{k} {n}" for k, n in why.get(t, {}).items()))
    return out


def main(args):
    import attacks
    import live
    import watch
    for run in (a for a in args if not a.startswith("--")):
        got = watch.track(run)
        if not got:
            print(f"{run}: no record of places")
            continue
        units, deaths, last, _ = got
        with open(attacks.log_of(run), encoding="utf8", errors="replace") as fh:
            why = reasons(fh)
        print(f"{run}: metal of fighters, ours v theirs")
        print("\n".join(tell(minutes(units, deaths, last, live.deffacts()), why, "--all" in args)) or "  we never had the larger army")


if __name__ == "__main__":
    main(sys.argv[1:])
