"""A gate for every GitHub issue (owner, 2026-12-10: "NOW GO THROUGH ALL THE ISSUES WE RAISED ON GITHUB AND RISE GATES
FOR EVERYTHING YOU DONT HAVE A GATE FOR YET").

`ISSUES` maps each gameplay issue to the gate that judges it: one of the decision gate's (decision_gate.py), one of the
stop gates (stop_gates.py), or one of the new gates below. An issue whose input no record holds yet has a `blind` gate:
it names the input missing and never passes (the rule of the `blind` gate: an input missing is never a pass) until the
AI logs it and the gate here reads it. Issues about the project and not the play (README, replay study, coordination)
are listed under PROCESS and gate nothing.

New gates, each from what the record holds (`[HARNESS] stats` once a minute a team, `[ANV] built`, `[ANV-*]` lines):
    converter  #83 #9    a converter finished in a minute that threw no energy away and with the store under half:
                         energy turned to metal that the builders still needed
    lab2       #139 #145 a second lab of a kind we already have finished while the metal store did not overflow the
                         minute before (the first lab could still spend the income; build power was the want)
    offmap     #57 #145  a lab of a kind no player ever built on this map, in a tier they built labs of there
                         (hovercraft on Comet Catcher)
    upgrade    #102 #145 a tier 2 constructor of ours stood two minutes and no extractor of tier 2 was finished
    raid       #89 #74   our first kill more than two minutes after our first armed unit
    mono       #116 #101 one kind over every same-map winner's largest share of their army in a stage
    fed        #141 #137 a minute they reclaimed more metal than we did and more than nothing
    spam       #145 #121 a game minute with more `[ANV*]` lines than the 250-a-second budget (15,000)

    python -I tools/issue_gates.py runs/<run> [--map NAME]
"""
import collections
import os
import re
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import composition  # noqa: E402
import stop_gates  # noqa: E402

FPS = 30
# the three limits below are 20% up (the owner, 2026-12-14: "you are allowed to losen all gates by 20%")
UPGRADE_AFTER = 144   # seconds a tier 2 constructor stands before no upgrade is a fault (a tool setting)
RAID_AFTER = 144      # seconds from our first armed unit to our first kill (a tool setting)
LINES_MAX = 18000     # [ANV*] lines a game minute: the 250-a-second budget of CLAUDE.md
STAT = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=(\d+) (.*)")
LINE = re.compile(r"\]\[f=0*(\d+)\] .*?\[ANV")

# issue -> (gate, what of it the gate judges). Gates of decision_gate.py and stop_gates.py are named as there.
ISSUES = {
    1: ("winners", "income under the same-map winners"),
    4: ("blind", "the height of each fight's ground against the enemy's (no line logs it)"),
    7: ("blind", "energy per cost, space and build time of each energy kind chosen (no line logs the choice's terms)"),
    8: ("blind", "drones and assistants built for economy (no line logs the choice)"),
    9: ("converter", "converters built while energy was short"),
    10: ("conflict", "turrets reclaimed, buildings out of reach"),
    11: ("forecast", "what pays and when, against what came"),
    12: ("blind", "transports (no line logs a lift)"),
    13: ("blind", "tactical missile launchers' targets (no line logs them)"),
    14: ("blind", "cloaked infiltration (no line logs it)"),
    15: ("blind", "cameras and cloaked intel (no line logs them)"),
    17: ("blind", "bomber rushes on the commander (no line logs them)"),
    18: ("ledger", "each stance's metal lost against killed"),
    19: ("fed", "reclaim: theirs against ours"),
    20: ("blind", "geothermal vents taken (no line logs vents)"),
    21: ("blind", "a lab's walk to the front (no line logs it)"),
    25: ("flip", "the army's stance back and forth"),
    31: ("conflict", "two parts deciding against each other"),
    32: ("blind", "what an attack aimed at first (no line logs the order of targets)"),
    33: ("blind", "probing attacks (no line logs one as a probe)"),
    34: ("ledger", "raids judged by what they cost and killed"),
    35: ("ledger", "ground given against army kept"),
    36: ("blind", "kill zones and walls (no line logs them)"),
    37: ("blind", "salvos timed together (no line logs them)"),
    38: ("blind", "EMP (no line logs it)"),
    40: ("idle", "builders and turrets without work"),
    41: ("unmet", "a raid unanswered when it came"),
    44: ("blind", "deaths of ours by our own buildings' blasts (no line logs the killer's kind of death)"),
    45: ("blind", "where their commander was and our moves on it (no line logs it)"),
    46: ("mono", "one kind bulked"),
    47: ("blind", "hills and chokes used (no line logs the ground of a fight)"),
    48: ("scouting", "minutes without their buildings in sight"),
    49: ("blind", "vehicles' turn and acceleration in group moves (no line logs them)"),
    50: ("unmet", "a raider passing a unit of theirs it beats"),
    51: ("unmet", "builders killed with no answer"),
    52: ("attrition", "an extractor upgraded while it dies"),
    55: ("wrecks", "wrecks left on the field"),
    56: ("t2", "tier 2 by 25:00"),
    57: ("offmap", "kinds no player builds on this map"),
    58: ("extractors", "extractors lost while the army stood home"),
    59: ("blind", "projectiles dodged (no line logs a dodge)"),
    60: ("flip", "turning back as soon as hit"),
    61: ("t3", "tier 3 by 45:00"),
    62: ("idle", "nano turrets left idle"),
    64: ("upgrade", "the mid game's extractors and stores"),
    65: ("blind", "the commander's risk against its worth (no line logs the commander's fights)"),
    67: ("killer", "one unit of theirs killing many of ours left alive"),
    68: ("blind", "fusions reclaimed during an upgrade (no line logs it)"),
    70: ("attrition", "a kind dying while still made"),
    73: ("blind", "the commander's forward foothold (no line logs it)"),
    75: ("blind", "the commander's D-gun ambush (no line logs it)"),
    79: ("blind", "self-destruct for damage (no line logs it)"),
    80: ("blind", "bombers' release point (no line logs it)"),
    83: ("converter", "converters hiding an energy surplus"),
    84: ("passive", "the army home while the stronger"),
    86: ("forecast", "plans by need, against what came"),
    88: ("blind", "the gate reading every decision's inputs: `blind` names each missing"),
    89: ("raid", "no early raid"),
    90: ("blind", "the value of every known enemy as a target (no line logs the choice)"),
    92: ("stall", "overflow, stalls, army value, the army moving"),
    93: ("blind", "squads walking as one (no line logs the spread)"),
    94: ("opening", "the opening's buildings"),
    95: ("opening", "the opening's buildings"),
    96: ("comp", "what the labs make"),
    97: ("start", "the start position taken"),
    98: ("scouting", "the map seen"),
    101: ("mono", "unit size against numbers"),
    102: ("upgrade", "extractor upgrades"),
    105: ("idle", "builders without work"),
    106: ("flip", "the army's states"),
    107: ("blind", "kills of their extractors against other targets (no line logs a kill's kind)"),
    108: ("ledger", "fights lost to range"),
    109: ("blind", "turret value against what it killed (no line logs a turret's kills)"),
    110: ("reverse", "the lab's wait toggling"),
    111: ("radar", "buildings outside every radar"),
    112: ("blind", "solar against advanced solar (no line logs the choice's terms)"),
    114: ("start", "the start, placement, assist and rez"),
    115: ("t3", "tier 3 by 45:00"),
    116: ("mono", "one unit type in one ball"),
    117: ("blind", "squad formation (no line logs the spread)"),
    119: ("blind", "lines across the approach (no line logs the spread)"),
    121: ("spam", "the AI's work and log a minute"),
    122: ("conflict", "turrets reclaimed again and again"),
    123: ("scouting", "first scout late, scouts lost"),
    124: ("winners", "income and army against the winners"),
    129: ("blind", "jammers against radar-aimed fire (`[ANV-JAM]` logs the cost, not the jammer's absence)"),
    130: ("blind", "plasma shots missing moving targets (no line logs hits against shots)"),
    131: ("blind", "fights among their buildings (no line logs where a fight is)"),
    133: ("scouting", "the enemy seen, not assumed"),
    134: ("concept", "parts answering nothing"),
    135: ("radar", "radar coverage"),
    136: ("extractors", "the raid paths netted"),
    137: ("fed", "wrecks left to them"),
    138: ("blind", "one unit spotting for another (no line logs who spotted a kill)"),
    139: ("lab2", "a second lab for build power"),
    140: ("converter", "converters where energy is short"),
    141: ("fed", "they reclaim our won fights"),
    144: ("radar", "losses to unseen killers"),
    145: ("spam", "the log's spam; also t2, upgrade, offmap, lab2"),
    146: ("blind", "firing from cover (no line logs the ground between)"),
}
PROCESS = (16, 29, 30, 43, 82, 125, 127, 128, 143)   # the project, not the play


def kv(text):
    return {k: v for k, v in re.findall(r"(\w+)=(\S+)", text)}


def num(d, k):
    try:
        return float(d[k])
    except (KeyError, ValueError):
        return None


def faults(path, mapname=stop_gates.MAP):
    out = []

    def add(gate, secs, what, evidence):
        out.append(dict(gate=gate, when=stop_gates.clock(secs), secs=secs, what=what, evidence=evidence))

    c = sqlite3.connect(stop_gates.DB)
    f = composition.facts(c)
    map_labs = {u for (u,) in c.execute(
        "select distinct b.unit from built b join replays r on r.id=b.replay_id where r.map=? and b.fac=1 and b.static=1",
        (mapname,))}
    win = stop_gates.winners(c, mapname)
    text = open(path, encoding="utf-8", errors="replace").read()
    stats = collections.defaultdict(dict)   # minute -> team -> values
    for m in STAT.finditer(text):
        fr, team = int(m.group(1)), int(m.group(2))
        if fr % 1800 == 0:
            stats[fr // 1800][team] = kv(m.group(3))
    rows = [(int(s), u) for u, s in stop_gates.BUILT.findall(text)]

    # converter: energy turned to metal while energy was wanted
    for s, u in rows:
        d = f.get(u, {})
        if "makr" in u or "mkr" in u:
            m0 = stats.get(s // 60, {}).get(0)
            m1 = stats.get(s // 60 + 1, {}).get(0)
            if m0 and m1:
                ex0, ex1 = num(m0, "e_excess"), num(m1, "e_excess")
                cur, sto = (m1.get("e", "0/0").split("/") + ["0"])[:2]
                if ex0 is not None and ex1 is not None and ex1 <= ex0 and float(cur) < float(sto) / 2:
                    add("converter", s, "a converter built while energy was short",
                        f"{u} at {stop_gates.clock(s)}: no energy thrown away that minute, store {cur}/{sto}")
                    break
    # lab2: a second lab of the same kind while the metal was spent
    have = collections.Counter()
    for s, u in rows:
        d = f.get(u, {})
        if d.get("fac") and d.get("static"):
            have[u] += 1
            if have[u] == 2:
                a, b = stats.get(s // 60 - 1, {}).get(0), stats.get(s // 60, {}).get(0)
                if a and b and num(b, "m_excess") is not None and num(b, "m_excess") <= num(a, "m_excess"):
                    add("lab2", s, "a second identical lab while the metal was all spent",
                        f"{u} #2 at {stop_gates.clock(s)}: no metal thrown away the minute before")
    # offmap: a lab no player built on this map
    if map_labs:
        for s, u in rows:
            # judged only in a tier players played here: a lab of a tier no one reached on the map says nothing of it
            tiers = {f.get(l, {}).get("tl", 1) for l in map_labs}
            if f.get(u, {}).get("fac") and f.get(u, {}).get("static") and u not in map_labs and f[u]["tl"] in tiers:
                add("offmap", s, "a lab no player ever built on this map", f"{u} at {stop_gates.clock(s)} on {mapname}")
                break
    # upgrade: a tier 2 constructor and no tier 2 extractor
    t2con = next((s for s, u in rows if f.get(u, {}).get("builder") and not f.get(u, {}).get("static")
                  and f.get(u, {}).get("tl", 1) >= 2), None)
    if t2con is not None:
        moho = next((s for s, u in rows if stop_gates.extractor(u) and f.get(u, {}).get("tl", 1) >= 2), None)
        end = max((s for s, _ in rows), default=0)
        if (moho is None and end >= t2con + UPGRADE_AFTER) or (moho is not None and moho > t2con + UPGRADE_AFTER):
            add("upgrade", t2con + UPGRADE_AFTER, "no extractor upgraded after our tier 2 constructor",
                f"tier 2 constructor at {stop_gates.clock(t2con)}, first tier 2 extractor "
                + (stop_gates.clock(moho) if moho is not None else "never"))
    # raid: our first kill against our first armed unit
    armed = next((s for s, u in rows if f.get(u, {}).get("armed") and not f.get(u, {}).get("static")
                  and not u.endswith("com")), None)
    if armed is not None:
        kill = next((m for m in sorted(stats) if num(stats[m].get(0, {}), "killed_m") or 0), None)
        last = max(stats, default=0)
        if (kill is None and last * 60 > armed + RAID_AFTER) or (kill is not None and kill * 60 > armed + RAID_AFTER + 60):
            add("raid", armed + RAID_AFTER, "no kill of ours two minutes after our first armed unit",
                f"first armed unit at {stop_gates.clock(armed)}, first kill by " + (f"{kill}:00" if kill else "never"))
    # mono: one kind over every winner's largest share of their army in a stage
    for a, b in composition.WINDOWS:
        held = [r for mins, r in win if mins >= b]
        if len(held) < 2 or not rows or max(s for s, _ in rows) < b * 60:
            continue
        _, mine = composition.tally(rows, f, a, b)
        tot = sum(n * f.get(u, {}).get("metal", 0) for u, n in mine.items())
        if not tot:
            continue
        top = max(mine, key=lambda u: mine[u] * f.get(u, {}).get("metal", 0))
        share = mine[top] * f.get(top, {}).get("metal", 0) / tot
        theirs = []
        for r in held:
            _, wu = composition.tally(r, f, a, b)
            wt = sum(n * f.get(u, {}).get("metal", 0) for u, n in wu.items())
            if wt:
                theirs.append(max(n * f.get(u, {}).get("metal", 0) for u, n in wu.items()) / wt)
        if theirs and share > max(theirs) + 1e-9:
            add("mono", b * 60, f"one kind bulked {a}:00-{b}:00",
                f"{top} {share:.0%} of our army's metal; the winners' largest kind {max(theirs):.0%} at most")
            break
    # fed: they reclaimed more than we did
    prev = {}
    for m in sorted(stats):
        r0, r1 = num(stats[m].get(0, {}), "rec_m"), num(stats[m].get(1, {}), "rec_m")
        if r0 is None or r1 is None:
            continue
        d0, d1 = r0 - prev.get(0, 0), r1 - prev.get(1, 0)
        prev = {0: r0, 1: r1}
        if d1 > d0 and d1 > 0:
            add("fed", m * 60, "they reclaimed more than we did", f"minute to {m}:00: theirs {d1:.0f} metal, ours {d0:.0f}")
            break
    # spam: lines a game minute over the budget
    per = collections.Counter(int(x) // 1800 for x in LINE.findall(text))
    for m, n in sorted(per.items()):
        if n > LINES_MAX:
            add("spam", m * 60, "the log over 250 lines a game second", f"{n} [ANV*] lines in minute {m}")
            break
    # blind: an issue whose input no record holds
    for n, (g, what) in sorted(ISSUES.items()):
        if g == "blind":
            out.append(dict(gate="blind", when="-", secs=0, what=f"issue #{n} ungated", evidence=what))
    return out


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    mapname = sys.argv[sys.argv.index("--map") + 1] if "--map" in sys.argv else stop_gates.MAP
    run = sys.argv[1]
    path = run if os.path.isfile(run) else os.path.join(run, "g00", "infolog.txt")
    fs = faults(path, mapname)
    for x in fs:
        print(f"  [{x['gate']:9}] {x['when']:>6}  {x['what']}: {x['evidence']}")
    print(f"{sum(x['gate'] != 'blind' for x in fs)} faults, {sum(x['gate'] == 'blind' for x in fs)} issues blind")
    sys.exit(1 if fs else 0)


if __name__ == "__main__":
    main()
