"""Generate core-rs/src/brain/opening_gen.rs: the opening the order search starts from, the best player's own.

Owner, 2026-12-07: "cant you just start by replaying an exact build order of the best player using your fucking priority
thing and then finetune it?" The order search scored its own openings and threw the players' away (vs109-vs113: one
extractor until 4:00, the lab at 1:32 behind six Solars, while all 218 players of the 110 1v1 replays open with 2-3
extractors, 2-3 energy, then the lab at ~63 s). So the search now starts from a player's exact order and departs from it
only a step at a time, where its value says the step gains (econ.rs, `[ANV-OPENING]`).

For each map and faction in runs/replays.db: the 1v1 winner with the highest skill; a map without one falls back to the
best winner of that faction on any map (CLAUDE.md: all 1v1 winners only when the map has none). Each is every building
the player put up in the game, by any builder, in order: the def, its distance from their start, the second it stood.
The order search takes those not yet ours that the player stood before now + its horizon (seeded first, the opening
alone left three labs on a stalled store at 5:00 where the player kept one to 8:00 and took 19 extractors: sim seed12b
against 18a2046b team 1).

    python -I tools/gen_opening.py
"""
import math
import os
import sqlite3

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DB = os.path.join(ROOT, 'runs', 'replays.db')
OUT = os.path.join(ROOT, 'core-rs', 'src', 'brain', 'opening_gen.rs')


def opening(c, rid, team):
    b = c.execute("select frame, unit, x, z, static from built where replay_id=? and team=? order by frame", (rid, team)).fetchall()
    com = next((x for x in b if x[1].endswith('com')), None)
    if not com:
        return None
    # the faction from the commander they built with (the replay's side field disagreed with it: an `armada` winner
    # whose buildings were all Cortex's, 869fd76a), and only that faction's buildings (a map feature's def came through)
    pre = com[1][:3]
    # the place of each building on the line from their start to the enemy's: forward along it and to its side (the
    # side to the left of forward, the same turn on both starts of a map rotated about its centre). The distance alone
    # put the player's third extractor, 436 from the start beside their Solar, on the far side of our base: the walk
    # there and back made the lab 22 s late (sim lab3: done at 99 s against their 77 s)
    foe = c.execute("select x, z from built where replay_id=? and team!=? and unit like '%com' order by frame limit 1",
                    (rid, team)).fetchone()
    fx, fz = (foe[0] - com[2], foe[1] - com[3]) if foe else (1.0, 0.0)
    n = math.hypot(fx, fz) or 1.0
    fx, fz = fx / n, fz / n
    place = lambda x, z: ((x - com[2]) * fx + (z - com[3]) * fz, (x - com[2]) * -fz + (z - com[3]) * fx)
    # who built each: the commander (`cbuild`: its builds, the frame it began) or another builder. A building is the
    # commander's when it is the first of that def standing at or after the commander began one not yet matched. Every
    # builder took the next building whoever had built it, so our commander walked to the extractors 1,650 out that the
    # player's constructors took, while the player's commander built at home (sim stall3, 18a2046b: the commander built
    # 16 of their first 24 buildings, none over 1,180 from the start; the constructors the extractors 1,500-2,900 out)
    began = c.execute("select frame, unit from cbuild where replay_id=? and team=? order by frame", (rid, team)).fetchall()
    taken = set()
    for cf, cu in began:
        k = next((i for i, x in enumerate(b) if i not in taken and x[1] == cu and x[0] >= cf), None)
        if k is not None:
            taken.add(k)
    out = [(u, math.hypot(x - com[2], z - com[3]), f / 30.0) + place(x, z) + (i in taken,)
           for i, (f, u, x, z, s) in enumerate(b) if s == 1 and not u.endswith('com') and u.startswith(pre) and '_' not in u]
    # the units their labs made, in order (the lab's queue is the same decision one level down: vs114 in memory, the
    # buildings copied with their places, our lab made five Constructor Vehicles before a fighter at 210 s where the
    # player made two Rovers, a Constructor Vehicle, six Rovers...)
    units = [(u, f / 30.0) for f, u, x, z, s in b if s == 0 and not u.endswith('com') and u.startswith(pre) and '_' not in u]
    return (pre, out, units, (com[2], com[3])) if out else None


def main():
    c = sqlite3.connect(DB)
    rows = c.execute("select r.id, r.map, t.team, lower(t.side), t.name, t.skill from replays r join teams t on t.replay_id=r.id "
                     "where r.file like '1v1/%' and t.won=1 and t.skill is not null order by t.skill desc").fetchall()
    best = {}
    for rid, mp, team, side, name, skill in rows:
        got = opening(c, rid, team)
        if not got:
            continue
        side = {'arm': 'armada', 'cor': 'cortex'}.get(got[0])
        if side is None:
            continue
        for key in ((mp, side), ('', side)):
            if key not in best:
                best[key] = (rid, name, skill, got[1], got[2], got[3])
    lines = ['// generated by tools/gen_opening.py from runs/replays.db: do not edit',
             '// (map, faction, replay, skill, [(def, distance from the start, second, forward, side, the commander built it)]):',
             '// the best 1v1 winner\'s buildings (forward: toward the enemy start, side: to its left); the map "" is the',
             '// faction\'s best on any map',
             'pub const OPENINGS: &[(&str, &str, &str, f32, &[(&str, f32, f32, f32, f32, bool)])] = &[']
    for (mp, side), (rid, name, skill, op, _, _) in sorted(best.items()):
        items = ', '.join('("%s", %.0f.0, %.0f.0, %.0f.0, %.0f.0, %s)' % (it[:5] + ('true' if it[5] else 'false',)) for it in op)
        lines.append('    ("%s", "%s", "%s", %.2f, &[%s]),' % (mp, side, rid[:8], skill, items))
    lines.append('];')
    lines.append('// (map, faction, replay, [(def, second)]): the same players units, in the order their labs made them')
    lines.append('pub const LAB_OPENINGS: &[(&str, &str, &str, &[(&str, f32)])] = &[')
    for (mp, side), (rid, name, skill, _, units, _) in sorted(best.items()):
        items = ', '.join('("%s", %.0f.0)' % (u, s) for u, s in units)
        lines.append('    ("%s", "%s", "%s", &[%s]),' % (mp, side, rid[:8], items))
    lines.append('];')
    # where the same player started: their opening's places fit their start's spots and no other (sim lab5: from our
    # own start, 1200 away, the player's second extractor had no spot within 450 of its place)
    lines.append('// (map, faction, replay, x, z): where the same player started')
    lines.append('pub const STARTS: &[(&str, &str, &str, f32, f32)] = &[')
    for (mp, side), (rid, name, skill, _, _, st) in sorted(best.items()):
        lines.append('    ("%s", "%s", "%s", %.0f.0, %.0f.0),' % (mp, side, rid[:8], st[0], st[1]))
    lines.append('];')
    with open(OUT, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write('\n'.join(lines) + '\n')
    print('%d openings (%d maps) -> %s' % (len(best), len({k[0] for k in best}) - 1, OUT))


if __name__ == '__main__':
    main()
