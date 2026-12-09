"""The decision gate: does the Brain carry out what it decides, and do its decisions agree with each other?

Owner, 2026-12-09: "HOW DO YOU MAKE A DECISION AND THEN DROP IT" / "i need you to add more gates - dropping orders
repeatedly, conflicting decisions, etc - with instant priority".

    python -I tools/decision_gate.py runs/sim/<name>      # an in-memory game, before every install
    python -I tools/decision_gate.py runs/<run>           # a real game (also in overview.py and /api/flags)

It reads the game's own `[ANV-*]` lines (real or in-memory: the same record) and FAILs on any of:

  dropped    a decision made and then dropped: `[ANV-DECIDE] below nothing: <kind>` followed by `no job for it`, the
             same kind REPEAT times or more (v1a36: the Advanced Vehicle Plant 270 times, 7:46 to 23:02)
  none-left  `no decision left`: every decision made at a pick was dropped, REPEAT times or more
  re-order   the same building ordered at the same site REPEAT times or more (an order that never becomes a building)
  site       a lab site chosen and then dropped (`[ANV-LABSITE] ... dropped`), and plans gone stale because their order
             was dropped, REPEAT times or more for one builder
  conflict   two decisions that undo each other: a building of ours reclaimed by us (`[ANV-EAT]`) while the same kind
             is ordered or searched a site within WINDOW seconds either side; any lab of ours reclaimed
  scout      a scout sent again to where the last went with nothing more seen (`seen=` unchanged), REPEAT in a row
  attack     an attack begun on a forecast of losing more than it kills (`[ANV-ATT] attack of N: ... killed<loss`),
             REPEAT times or more
  flip       the army's stance going A -> B -> A over three looks, FLIPS times or more in one game minute

REPEAT, WINDOW and FLIPS are tool settings (what counts as "again"), not decisions of the Brain. `faults(path)` returns
the list for `tools/live.py` (`/api/flags`, the page's "What is wrong" card): each {part, what, evidence, when}.
"""
import collections
import os
import re
import sys

REPEAT = 3     # a thing done three times with nothing changed is a loop, not a retry
WINDOW = 60    # seconds either side of a reclaim in which ordering the same kind contradicts it
FLIPS = 10     # stance reversals in one game minute
FPS = 30


def mm(f):
    s = int(f) // FPS
    return f"{s // 60}:{s % 60:02d}"


def log_of(run):
    """A run folder, its g00, or the infolog itself."""
    for p in (run, os.path.join(run, "infolog.txt"), os.path.join(run, "g00", "infolog.txt")):
        if os.path.isfile(p):
            return p
    raise SystemExit(f"no infolog under {run}")


def faults(path):
    out = []

    def add(part, what, evidence, f):
        out.append({"part": part, "what": what, "evidence": evidence, "when": mm(f)})

    dec = re.compile(r"\[ANV-DECIDE\] f=(\d+) u=(\d+) (.*)")
    order = re.compile(r"\[ANV-ORDER\] f=(\d+) u=(\d+) build (\w+) at \((-?\d+),(-?\d+)\)")
    site = re.compile(r"\[ANV-LABSITE\] f=(\d+) (\w+) site \((-?\d+),(-?\d+)\) (.*dropped.*)")
    search = re.compile(r"\[ANV-LABSITE\] f=(\d+) search (\w+)")
    stale = re.compile(r"\[ANV-PLAN\] f=(\d+) u=(\d+) stale: its order was dropped")
    eat = re.compile(r"\[ANV-EAT\] f=(\d+) (\w+) #(\d+)")
    scout = re.compile(r"\[ANV-SCOUT\] f=(\d+) send (\w+)#\d+ to \((-?\d+),(-?\d+)\).* seen=(-?[\d.]+)")
    att = re.compile(r"\[ANV-ATT\] f=(\d+) attack of (\d+): (\S+).*? killed=(-?[\d.]+) loss=(-?[\d.]+)")
    army = re.compile(r"\[ANV-ARMY\] f=(\d+) (\w+) \(")
    kind = re.compile(r"(\w+)@-?\d+,-?\d+ v=")

    below = {}                                  # builder -> kinds its last decision found below nothing
    dropped = collections.defaultdict(list)     # kind -> frames
    none_left, orders, sites = [], collections.defaultdict(list), []
    stales = collections.defaultdict(list)
    eats, wanted = [], collections.defaultdict(list)   # kind -> frames it was ordered or searched a site
    scouts, attacks, stances = [], [], []
    labs = set()
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if "[ANV-" not in line:
                continue
            m = dec.search(line)
            if m:
                f, u, rest = int(m[1]), m[2], m[3]
                if rest.startswith("below nothing:"):
                    below[u] = sorted(set(kind.findall(rest)))
                elif rest.startswith("carried out:"):
                    below.pop(u, None)
                elif rest.startswith("no job for it"):
                    for k in below.pop(u, ["(no site)"]):
                        dropped[k].append(f)
                elif rest.startswith("no decision left"):
                    none_left.append(f)
                continue
            m = order.search(line)
            if m:
                orders[(m[3], m[4], m[5])].append(int(m[1]))
                wanted[m[3]].append(int(m[1]))
                continue
            m = site.search(line)
            if m:
                sites.append((int(m[1]), m[2], m[3], m[4], m[5].strip()))
                labs.add(m[2])
                continue
            m = search.search(line)
            if m:
                wanted[m[2]].append(int(m[1]))
                labs.add(m[2])
                continue
            m = stale.search(line)
            if m:
                stales[m[2]].append(int(m[1]))
                continue
            m = eat.search(line)
            if m:
                eats.append((int(m[1]), m[2], m[3]))
                continue
            m = scout.search(line)
            if m:
                scouts.append((int(m[1]), m[2], (m[3], m[4]), m[5]))
                continue
            m = att.search(line)
            if m:
                attacks.append((int(m[1]), int(m[2]), m[3], float(m[4]), float(m[5])))
                continue
            m = army.search(line)
            if m:
                stances.append((int(m[1]), m[2]))

    for k, fs in sorted(dropped.items(), key=lambda e: -len(e[1])):
        if len(fs) >= REPEAT:
            add("decide", f"decided and dropped: {k}", f"{len(fs)} times, {mm(fs[0])} to {mm(fs[-1])}", fs[0])
    if len(none_left) >= REPEAT:
        add("decide", "every decision of a pick dropped (no decision left)",
            f"{len(none_left)} times, {mm(none_left[0])} to {mm(none_left[-1])}", none_left[0])
    for (k, x, z), fs in sorted(orders.items(), key=lambda e: -len(e[1])):
        if len(fs) >= REPEAT:
            add("orders", f"ordered again and again: {k} at ({x},{z})",
                f"{len(fs)} orders, {mm(fs[0])} to {mm(fs[-1])}", fs[0])
    for f, k, x, z, why in sites:
        add("orders", f"a lab site chosen and dropped: {k} at ({x},{z})", why, f)
    for u, fs in sorted(stales.items(), key=lambda e: -len(e[1])):
        if len(fs) >= REPEAT:
            add("orders", f"builder #{u}'s order dropped under its plan",
                f"{len(fs)} times, {mm(fs[0])} to {mm(fs[-1])}", fs[0])
    for f, k, uid in eats:
        near = [w for w in wanted.get(k, []) if abs(w - f) <= WINDOW * FPS]
        if near:
            add("conflict", f"reclaimed our own {k} while ordering one",
                f"#{uid} reclaimed at {mm(f)}; {k} ordered or sited at {mm(near[0])}", f)
        elif k in labs:
            add("conflict", f"reclaimed our own lab: {k}", f"#{uid}", f)
    run = []
    for s in scouts + [(0, "", None, "")]:
        if run and (s[2], s[3]) == (run[-1][2], run[-1][3]):
            run.append(s)
            continue
        if len(run) >= REPEAT:
            add("scout", f"scout sent again where nothing more was seen: ({run[0][2][0]},{run[0][2][1]})",
                f"{len(run)} sent in a row with seen={run[0][3]}, {mm(run[0][0])} to {mm(run[-1][0])}", run[0][0])
        run = [s]
    bad = [a for a in attacks if a[4] > a[3]]
    if len(bad) >= REPEAT:
        w = max(bad, key=lambda a: a[4] - a[3])
        add("army", "attacks begun on a forecast of losing more than they kill",
            f"{len(bad)} of {len(attacks)}; the worst at {mm(w[0])}: {w[1]} at {w[2]} killed={w[3]:.0f} loss={w[4]:.0f}",
            bad[0][0])
    per = collections.Counter()
    for i in range(2, len(stances)):
        a, b, c = stances[i - 2][1], stances[i - 1][1], stances[i][1]
        if a == c != b:
            per[stances[i][0] // (60 * FPS)] += 1
    over = {m_: n for m_, n in per.items() if n >= FLIPS}
    if over:
        worst = max(over, key=over.get)
        add("army", "the stance reversed back and forth",
            f"{over[worst]} reversals in minute {worst}; {len(over)} such minutes", min(over) * 60 * FPS)
    return out


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    fail = False
    for run in sys.argv[1:]:
        fs = faults(log_of(run))
        print(f"{run}: decision gate, {len(fs)} faults")
        for f in fs:
            print(f"  [{f['part']:8}] {f['when']:>6}  {f['what']}: {f['evidence']}")
        fail |= bool(fs)
    print("FAIL" if fail else "PASS")
    sys.exit(1 if fail else 0)


if __name__ == "__main__":
    main()
