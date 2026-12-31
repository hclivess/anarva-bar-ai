"""How each player of ours scales its energy, closed against the 201 recorded players who built a Fusion Reactor (`PLAYERS`).

    python -I -X utf8 tools/scale_close.py runs/<run>

For each player of ours: when its first Advanced Solar and first Fusion Reactor stood, and how many Solar Collectors and Wind Turbines it had
finished by then; small generators it ordered in the five minutes round one of its small generators being reclaimed (`[ANV-OLD]`): churn, the
same energy built and given up at once; and the minutes in which more metal than a Fusion Reactor costs lay in store while under half its build
power worked. Exit code 1 when any of the three is worse than the players' upper quarter, or there is churn.
Owner, 2026-12-31: "why do you not know how to scale????"
"""
import collections, os, re, sys

SMALL, FUSION = ('solar', 'win'), ('fus', 'ckfus', 'afus')
# runs/kept/scale_2026-12-31/steps.py: upper quarter of the 201 players at their first Fusion Reactor (minutes; Solars; Wind Turbines)
PLAYERS = (24.2, 14.0, 15.5)
FUSION_METAL = 3350


def lines(run):
    """The game's infolog, whole."""
    p = os.path.join(run, 'g00', 'infolog.txt')
    with open(p, encoding='utf8', errors='replace') as f:
        yield from f


def read(log):
    """Of each player: what it built (second, kind), its small generators ordered and given up (seconds), its minutes (metal, share of power used)."""
    built, went, gave, mins = (collections.defaultdict(list) for _ in range(4))
    for l in log:
        t = re.search(r'@t(\d)\s*$', l)
        t = t[1] if t else '0'
        if m := re.search(r'\[ANV\] built (?:arm|cor|leg)(\w+) t=(\d+)s', l):
            built[t].append((int(m[2]), m[1]))
        elif m := re.search(r'\[ANV-GO\] f=(\d+) u=\d+ (?:arm|cor|leg)(\w+)@', l):
            if m[2] in SMALL:
                went[t].append(int(m[1]) / 30)
        elif m := re.search(r'\[ANV-OLD\] f=(\d+) u=\d+ reclaims (?:arm|cor|leg)(\w+) #(\d+)', l):
            if m[2] in SMALL and m[3] not in {x[1] for x in gave[t]}:
                gave[t].append((int(m[1]) / 30, m[3]))
        elif m := re.search(r'\[HARNESS\] stats f=(\d+).*?team=([0-3]) ', l):
            g = lambda k: float((re.search(rf'\b{k}=(-?\d[\d.]*)', l) or [0, 0])[1])
            mins[m[2]].append((int(m[1]) // 1800, g('m'), g('bp_used') / max(g('bp'), 1)))
    return built, went, gave, mins


def close(run, log=None):
    """Prints a line a player; returns the faults found."""
    built, went, gave, mins = read(log or lines(run))
    faults = 0
    for t in sorted(mins):
        first = min((s for s, k in built[t] if k in FUSION), default=None)
        adv = min((s for s, k in built[t] if k == 'advsol'), default=None)
        end = first if first is not None else max((s for s, _ in built[t]), default=0)
        small = [sum(k == q and s <= end for s, k in built[t]) for q in SMALL]
        churn = sum(any(abs(s - w) <= 150 for w in went[t]) for s, _ in gave[t])
        bank = [m for m, metal, used in mins[t] if metal > FUSION_METAL and used < 0.5]
        bad = [w for w, x in (('late Fusion', end > PLAYERS[0] * 60), ('small generators', small[0] > PLAYERS[1] or small[1] > PLAYERS[2]),
                              ('churn', churn > 0), ('metal lying', len(bank) > 1)) if x]
        faults += len(bad)
        at = lambda s: 'never' if s is None else f'{s // 60}:{s % 60:02d}'
        print(f'  player {t}: first Advanced Solar {at(adv)}, first Fusion {at(first)} after {small[0]} Solars and {small[1]} Wind Turbines; '
              f'{churn} of {len(gave[t])} reclaimed while others went up; {len(bank)} minutes with a Fusion\'s metal lying'
              + (' (' + ', '.join(map(str, bank[:8])) + ')' if bank else '') + (f'  <- {", ".join(bad)}' if bad else ''))
    print(f'  players: first Fusion by {PLAYERS[0]:.0f} min in three of four, with up to {PLAYERS[1]:.0f} Solars and {PLAYERS[2]:.0f} Wind Turbines; {faults} faults')
    return faults


if __name__ == '__main__':
    sys.exit(1 if close(sys.argv[1]) else 0)
