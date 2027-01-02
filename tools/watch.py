"""Watch a finished game the way a person does: the map, minute by minute, and what stands out on it.

  python -P -X utf8 tools/watch.py <run>            the findings, and pictures in runs/<run>/watch/
  python -P -X utf8 tools/watch.py <run> --no-pics  the findings only
  python -P -X utf8 tools/watch.py --check <page>   does a spectator page open with its conclusions? (exit 1 if not)

Owner, 2026-12-26: "im taken aback how bad the spectator reporting is, i always have to draw my own conclusions and come
back at you". The spectators read our logs, which hold what our AI believed; the owner looked at the map and saw the
corner raids, the crowded army and the huddled starts first. This reads only the true places of both sides
(live_units_hist.txt, every 5 s) and tells each figure for both sides, so what is usual is not taken for a fault.

Places are named as seen on the screen (north up). "Fighters" are armed units that move, without builders and Commanders.
From v1a163 on it also reads live_track.txt (every 2 s: each moving unit by its id with its order, and every death with its
killer): every fight, who killed what, and what the fighters of both sides did with their time.
  python -P -X utf8 tools/watch.py <run> --unit <id>   one unit's whole life
It works on a game still being played: run it again as the game goes on.
What it can't see: what each side saw of the other, shots that missed, and orders queued behind the first.
"""
import bisect
import math
import os
import re
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FPS = 30
CROWD = 500    # one crowd: about what a screen shows as one clump
NEAR = 900     # near enough to help a building: a fighter's walk of 10-15 s
MOVES, ARMED, BUILDER = 1, 2, 8


class Field:
    """The map as the two sides lie on it: how far a place is from our starts to theirs, and which side of the map"""

    def __init__(self, w, h, ours, theirs):
        mid = lambda ps: (sum(p[0] for p in ps) / len(ps), sum(p[1] for p in ps) / len(ps))
        self.a, b = mid(ours), mid(theirs)
        dx, dz = b[0] - self.a[0], b[1] - self.a[1]
        self.len = math.hypot(dx, dz) or 1.0
        self.u = (dx / self.len, dz / self.len)
        # across the front, turned so that it grows to the right of the screen, or down it
        self.v = (-self.u[1], self.u[0])
        self.wide = abs(self.v[0]) >= abs(self.v[1])
        if (self.v[0] if self.wide else self.v[1]) < 0:
            self.v = (-self.v[0], -self.v[1])
        c = [self.v[0] * x + self.v[1] * z for x in (0, w) for z in (0, h)]
        self.lo, self.hi = min(c), max(c)

    def depth(self, x, z):
        """0 at our starts, 1 at theirs"""
        return ((x - self.a[0]) * self.u[0] + (z - self.a[1]) * self.u[1]) / self.len

    def across(self, x, z):
        """0 to 1 over the map's width, left to right (or top to bottom)"""
        return (self.v[0] * x + self.v[1] * z - self.lo) / (self.hi - self.lo)

    def third(self, x, z):
        return min(2, max(0, int(self.across(x, z) * 3)))

    def sides(self):
        return ("left", "middle", "right") if self.wide else ("top", "middle", "bottom")


def biggest_crowd(ps):
    """The most of `ps` (x, z) that stand within CROWD of one of them, and that one's place"""
    cells = {}
    for p in ps:
        cells.setdefault((int(p[0] // CROWD), int(p[1] // CROWD)), []).append(p)
    best = (0, None)
    for p in ps:
        cx, cz = int(p[0] // CROWD), int(p[1] // CROWD)
        n = sum(math.dist(p, q) <= CROWD for i in (-1, 0, 1) for j in (-1, 0, 1) for q in cells.get((cx + i, cz + j), ()))
        if n > best[0]:
            best = (n, p)
    return best


def fallen(before, after):
    """The finished buildings of `before` that are gone in `after`: each a (team, kind, x, z)"""
    return [b for b in before if b not in after]


def read(run):
    """The game: (frames, snapshots of (ours?, team, kind, flags, x, z, hp, built), the ground, the map's name)"""
    import live
    h, teams = live.history(run), live.setup(run)
    mine = {t for t, v in teams.items() if v.get("ally", 0) == 0}
    ks = h["kinds"]
    snaps = [[(ks[k][0] in mine, ks[k][0], ks[k][1], ks[k][3], x, z, hp, b) for k, x, z, hp, b in s] for s in h["snaps"]]
    with open(live.mapfile(run), encoding="utf-8", errors="replace") as fh:
        head = fh.readline().split(" ", 3)
        rows = [[int(v) for v in ln.split()] for ln in fh if len(ln.split()) > 10]
    return h["frames"], snaps, (int(head[0]), int(head[1]), int(head[2]), rows), head[3].strip()


def track(run):
    """The moving units and the deaths of the game: ({id: (ours?, team, kind, [(frame, x, z, hp, order, target)])}, [(frame, id,
    ours?, team, kind, x, z, built, killer's id, killer's kind)], the last frame, `hands`); None for a game before live_track.txt"""
    import live
    path = os.path.join(live.game(run).cfg, "live_track.txt")
    if not os.path.exists(path):
        return None
    mine = {t for t, v in live.setup(run).items() if v.get("ally", 0) == 0}
    with open(path, encoding="utf-8", errors="replace") as fh:
        lines = fh.readlines()
    return (*parse_track(lines, mine), hands(lines, mine))


def parse_track(lines, mine):
    units, deaths, f = {}, [], 0
    for ln in lines:
        c = ln.rstrip("\n").split("\t")
        if c[0] == "F" and len(c) == 2:
            f = int(c[1])
        elif c[0] == "U" and len(c) == 9:
            i, t = int(c[1]), int(c[2])
            if t != units.get(i, (0, t))[1]:
                # another team holds it now: given, captured, or a new unit under a dead one's id. The new holder's rows are its own
                units[(i, f)] = units.pop(i)
            u = units.setdefault(i, (t in mine, t, c[3], []))
            u[3].append((f, int(c[4]), int(c[5]), int(c[6]), int(c[7]), c[8]))
        elif c[0] == "D" and len(c) == 11:
            deaths.append((int(c[1]), int(c[2]), int(c[3]) in mine, int(c[3]), c[4], int(c[5]), int(c[6]), int(c[7]), c[8], c[10].lstrip("~")))
    # the recorder writes a dying unit's place once more, up to a second after its death: it stood there as alive for the rest of the game to whoever asked for its last
    # row (v1a273 27:00: 6,334 metal of their fighters and 4,633 of ours). Such a row goes, unless more rows follow: then it is a new unit under the dead one's id
    fell = {}
    for d in deaths:
        fell[d[1]] = max(d[0], fell.get(d[1], 0))
    for u, t in fell.items():
        rows = units[u][3] if u in units else []
        if rows and t < rows[-1][0] <= t + 60:
            while rows and rows[-1][0] > t:
                rows.pop()
    return units, deaths, f


def hands(run_or_lines, mine):
    """What changed hands, from the recorder's own rows (from v1a166 on): [(frame, "G" given or captured / "R" raised, kind, x, z,
    its new holder ours?, the holder before ours?)]"""
    out = []
    for ln in run_or_lines:
        c = ln.rstrip("\n").split("\t")
        if c[0] in ("G", "R") and len(c) >= 7:
            out.append((int(c[1]), c[0], c[4], int(c[5]), int(c[6]), int(c[3]) in mine, int(c[7]) in mine if c[0] == "G" else None))
    return out


def fights(deaths, gap=20):
    """The deaths put together into fights: one joins the nearest fight whose middle, over its deaths of the `gap` seconds before,
    is within NEAR. Never two fights into one: joined by any death near any other, v1a165 read as one fight from 28:11 to 48:02
    over a third of the map"""
    open_, done = [], []
    for d in sorted(deaths):
        done += [o for o in open_ if d[0] - o[-1][0] > gap * FPS]
        open_ = [o for o in open_ if d[0] - o[-1][0] <= gap * FPS]
        best = (NEAR, None)
        for o in open_:
            late = [e for e in o if d[0] - e[0] <= gap * FPS]
            mid = [sum(e[i] for e in late) / len(late) for i in (5, 6)]
            best = min(best, (math.dist(d[5:7], mid), o), key=lambda b: b[0])
        if best[1] is None:
            open_.append([d])
        else:
            best[1].append(d)
    return sorted(done + open_)


COM = re.compile(r"(arm|cor|leg)com(lvl\d+)?$")


def look(frames, snaps, f):
    """The last snapshot not after frame `f`"""
    return snaps[max(0, bisect.bisect_right(frames, f) - 1)]


def near(us, x, z, r=NEAR):
    return [u for u in us if math.dist((x, z), (u[4], u[5])) <= r]


def commanders(frames, snaps, deaths, cost):
    """Every Commander's death: when, whose, by what, and who stood near it. No report named them until 2026-12-26"""
    m = lambda us: sum(cost.get(u[2], 0) for u in us)
    out = []
    for d in deaths:
        if COM.match(d[4]):
            by = near(look(frames, snaps, d[0]), d[5], d[6])
            a, b = ([u for u in by if u[0] == side and fighter(u) and u[7] == 100] for side in (d[2], not d[2]))
            too = [e for e in deaths if e is not d and COM.match(e[4]) and abs(e[0] - d[0]) <= 2 * FPS and math.dist(d[5:7], e[5:7]) <= NEAR]
            out.append(f"  {clock(d[0]):>5} {'ours  ' if d[2] else 'theirs'} team {d[3]} at ({d[5]},{d[6]}) by {d[9]}; fighters within {NEAR}: "
                       f"its own side's {len(a)} ({m(a):.0f} metal), the other's {len(b)} ({m(b):.0f})"
                       + ("; ANOTHER COMMANDER DIED BESIDE IT" if too else ""))
    return ["\nCOMMANDERS THAT DIED: " + str(len(out))] + out


def parties(us):
    """`us` split into groups that stand together: each within CROWD of another of its group"""
    left, out = list(us), []
    while left:
        g, i = [left.pop()], 0
        while i < len(g):
            by = [u for u in left if math.dist(g[i][4:6], u[4:6]) <= CROWD]
            left = [u for u in left if u not in by]
            g += by
            i += 1
        out.append(g)
    return out


def unanswered(frames, snaps, cost, fld, step=4):
    """What a watcher calls out and no table told: foes behind our army with nobody going at them, both our sides turned at once,
    a building of theirs we stand around and leave alone, and a heavier army that stays at home. (lines, what stands out)"""
    m = lambda us: sum(cost.get(u[2], 0) for u in us)
    names, looks = fld.sides(), []
    kinds = {"nobody near": 0.0, "ours weaker": 0.0, "ours as strong": 0.0}
    left, heavy, away = {}, 0, 0.0
    for i in range(0, len(frames), step):
        s = [u for u in snaps[i] if u[7] == 100]
        ours, foes = ([u for u in s if u[0] == side and fighter(u)] for side in (True, False))
        if not ours or not foes:
            continue
        dt = ((frames[i + step] if i + step < len(frames) else frames[-1]) - frames[i]) / FPS / 60
        mid = sorted(fld.depth(u[4], u[5]) for u in ours)[len(ours) // 2]
        third = [[0.0, 0.0] for _ in range(3)]
        for p in parties(u for u in foes if fld.depth(u[4], u[5]) < mid):
            by = {id(u): u for q in p for u in near(ours, q[4], q[5])}.values()
            a, b = m(by), m(p)
            kinds["nobody near" if not by else "ours weaker" if a < b else "ours as strong"] += b * dt
            t = third[fld.third(p[0][4], p[0][5])]
            t[0] += b
            t[1] += min(a, b)
        # a side is turned where what stands behind our middle is more than what meets it there
        looks.append((frames[i], dt, [b for b, _ in third], [b > 0 and a < b for b, a in third]))
        if m(ours) >= 1.2 * m(foes):
            heavy += dt
            away += dt * m(u for u in ours if fld.depth(u[4], u[5]) > 0.5) / m(ours)
        for u in s:
            if not u[0] and not u[3] & MOVES:
                a = near(ours, u[4], u[5])
                k = (u[2], u[4], u[5])
                if len(a) > 1 and not near(foes, u[4], u[5]):
                    r = left.setdefault(k, [frames[i], 0.0, 0.0])
                    r[1] += dt
                    r[2] = max(r[2], m(a))
    out, say = [], []
    tot = sum(kinds.values())
    out.append(f"\nTHEIR FIGHTERS BEHIND OUR ARMY'S MIDDLE (metal x minutes; ours counted within {NEAR}): "
               + ", ".join(f"{k} {v:.0f}" for k, v in kinds.items()))
    if tot:
        say.append(f"Of their fighters behind our army's middle, {kinds['nobody near'] / tot:.0%} (metal x time) had nobody of ours near "
                   f"and {kinds['ours as strong'] / tot:.0%} walked beside ours that were at least as strong.")
    rows = {}
    for f, dt, b, open_ in looks:
        r = rows.setdefault(f // FPS // 180, [0, 0, [0, 0, 0]])
        r[0] += 1
        r[1] += open_[0] and open_[2]
        r[2] = [x + y for x, y in zip(r[2], b)]
    out.append(f"  each 3 minutes, their metal there on the {'/'.join(names)}, and at how many looks both outer sides were open at once:")
    cells = [f"{k * 3}: {'/'.join(f'{x / n:.0f}' for x in b)} ({c / n:.0%})" for k, (n, c, b) in sorted(rows.items())]
    out += ["    " + "   ".join(cells[i:i + 5]) for i in range(0, len(cells), 5)]
    ring = sum(dt for _, dt, _, o in looks if o[0] and o[2])
    if ring:
        first = next(f for f, _, _, o in looks if o[0] and o[2])
        say.append(f"They were round both our sides at once, {names[0]} and {names[2]}, for {ring:.0f} minutes, first at {clock(first)}.")
    stood = sorted(((r[1], r[2], k, r[0]) for k, r in left.items() if r[1] >= 1), key=lambda v: -cost.get(v[2][0], 0) * v[0])
    out.append(f"\nTHEIR BUILDINGS WE STOOD AT AND LEFT ALONE (two or more fighters within {NEAR}, none of theirs, a minute or longer): {len(stood)}")
    out += [f"  {k[0]} at ({k[1]:.0f},{k[2]:.0f}) from {clock(f)}: {t:.0f} minutes, up to {a:.0f} metal of ours beside it" for t, a, k, f in stood[:6]]
    if stood:
        t, a, k, f = stood[0]
        say.append(f"{len(stood)} buildings of theirs stood unguarded beside our fighters for a minute or longer; first a {k[0]} at "
                   f"({k[1]:.0f},{k[2]:.0f}), {t:.0f} minutes from {clock(f)}.")
    if heavy:
        say.append(f"Our army was at least a fifth heavier than theirs for {heavy:.0f} minutes; {away / heavy:.0%} of it was on their half then.")
    return out, say


def changed_hands(units, deaths, moved=()):
    """Units that went to the other side alive (captured; `moved` is `hands`), those each side raised, and units in a side's hands of a make only the other side's players have
    (raised from wrecks, or built by a captured constructor)"""
    out, first = [(f, now, k) for f, how, k, _, _, now, was in moved if how == "G" and now != was], {}
    for i, u in units.items():
        if isinstance(i, tuple) and not moved:
            v = units.get(i[0])
            gone = any(d[1] == i[0] and d[3] == u[1] and d[0] <= i[1] for d in deaths)
            if v and v[0] != u[0] and not gone:
                out.append((v[3][0][0], v[0], v[2]))
        first.setdefault(u[0], set())
        if COM.match(u[2]):
            first[u[0]].add(u[2][:3])
    taken = [f"  {clock(f)} {k} went over to {'us' if o else 'them'} alive" for f, o, k in sorted(out)]
    lines = [f"\nCHANGED HANDS: {len(taken)} went over alive"] + taken[:12]
    for side in (True, False):
        up = [k for _, how, k, _, _, now, _ in moved if how == "R" and now == side]
        if up:
            lines.append(f"  {'we' if side else 'they'} raised {len(up)} from wrecks: "
                         + ", ".join(f"{up.count(k)} {k}" for k in sorted(set(up), key=lambda k: -up.count(k))[:6]))
        makes, other = first.get(side, set()), first.get(not side, set())
        n = {}
        for u in units.values():
            if u[0] == side and u[2][:3] in other - makes:
                n[u[2]] = n.get(u[2], 0) + 1
        if n:
            lines.append(f"  {'we' if side else 'they'} held {sum(n.values())} units of a make only the other side plays: "
                         + ", ".join(f"{c} {k}" for k, c in sorted(n.items(), key=lambda x: -x[1])[:6]))
    return lines


def lives(units, end, deaths, armed):
    """What each side's fighters did with their time, {ours?: (unit-minutes, share without an order, share standing still, new
    orders a unit-minute)}. A unit's row holds until its next one: only changes are written"""
    died = {d[1]: d[0] for d in deaths}
    out = {}
    for side in (True, False):
        t = idle = still = new = 0
        for i, (ours, _, kind, rows) in units.items():
            if ours != side or kind not in armed:
                continue
            last = i[1] if isinstance(i, tuple) else died.get(i, end)   # a tuple: until another team held it
            for a, b in zip(rows, rows[1:] + [(last,) + rows[-1][1:]]):
                dt = max(0, b[0] - a[0])
                t += dt
                idle += dt * (a[4] == 0)
                still += dt * (math.dist(a[1:3], b[1:3]) < 16)
                new += b[4:6] != a[4:6] and b[4] != 0
        if t:
            out[side] = (t / FPS / 60, idle / t, still / t, new / (t / FPS / 60))
    return out


def told(units, deaths, end, cost, armed, fld):
    """The lines on every fight and on the fighters' time"""
    out, names = [], fld.sides()
    val = lambda ds: sum(cost.get(d[4], 0) * d[7] / 100 for d in ds)

    def kinds(ds):
        n = {}
        for d in ds:
            k = d[4] + ("" if d[7] >= 100 else " unfinished")
            n[k] = n.get(k, 0) + 1
        return ", ".join(f"{c} {k}" for k, c in sorted(n.items(), key=lambda x: -x[1])[:4]) or "nothing"

    all_ = []
    for o in fights(deaths):
        a, b = [d for d in o if d[2]], [d for d in o if not d[2]]
        x, z = (sum(d[i] for d in o) / len(o) for i in (5, 6))
        all_.append((val(a) - val(b), o, a, b, x, z))
    out.append(f"\nEVERY FIGHT: {len(all_)}; the ten that cost us most beyond what they cost them, then our three best (metal)")
    for bal, o, a, b, x, z in sorted(all_, key=lambda v: -v[0])[:10] + sorted(all_, key=lambda v: v[0])[:3]:
        by = {}
        for d in a:
            by[d[9]] = by.get(d[9], 0) + 1
        by = ", ".join(f"{k} {n}" for k, n in sorted(by.items(), key=lambda v: -v[1])[:3])
        out.append(f"  {clock(o[0][0]):>5}-{clock(o[-1][0]):<5} ({x:.0f},{z:.0f}) {names[fld.third(x, z)]}, {'our' if fld.depth(x, z) < 0.5 else 'their'} half: "
                   f"lost {val(a):.0f} ({kinds(a)}; by {by or '-'}) for {val(b):.0f} ({kinds(b)})")
    out.append("\nEACH MINUTE: metal lost ours/theirs")
    mins = {}
    for d in deaths:
        mins.setdefault(d[0] // FPS // 60, ([], []))[not d[2]].append(d)
    row = [f"{k}: {val(v[0]):.0f}/{val(v[1]):.0f}" for k, v in sorted(mins.items())]
    out += ["  " + "   ".join(row[i:i + 8]) for i in range(0, len(row), 8)]
    out.append("\nWHAT THE FIGHTERS DID WITH THEIR TIME")
    for side, (t, idle, still, new) in lives(units, end, deaths, armed).items():
        out.append(f"  {'ours  ' if side else 'theirs'} {t:6.0f} unit-minutes: {idle:.0%} without an order, {still:.0%} standing still, {new:.1f} new orders a unit-minute")
    return out


def life(units, deaths, uid):
    """One unit's life, a line for each new order and one for its death"""
    ours, team, kind, rows = units[uid]
    out = [f"#{uid} {kind}, {'ours' if ours else 'theirs'}, team {team}"]
    for p, r in zip([None] + rows, rows):
        if p is None or p[4:6] != r[4:6]:
            out.append(f"  {clock(r[0]):>5} at ({r[1]},{r[2]}) {r[3]}%  order {r[4]} to {r[5]}")
    return out + [f"  {clock(d[0]):>5} died at ({d[5]},{d[6]}), by {d[9]} #{d[8]}" for d in deaths if d[1] == uid]


def costs():
    db = sqlite3.connect("file:" + os.path.join(ROOT, "runs", "replays_deep.db").replace("\\", "/") + "?mode=ro", uri=True)
    return {n: c or 0 for n, c in db.execute("SELECT name, cost_m FROM unitdefs")}


def height(ground, x, z):
    _, _, step, rows = ground
    r = rows[min(len(rows) - 1, max(0, int(z // step)))]
    return r[min(len(r) - 1, max(0, int(x // step)))]


def fighter(u):
    return u[3] & MOVES and u[3] & ARMED and not u[3] & BUILDER


def clock(f):
    return f"{int(f // FPS // 60)}:{int(f // FPS % 60):02}"


def findings(frames, snaps, ground, cost, every=120):
    """(the lines to print, the field, the buildings lost [(frame, x, z, metal, helped)], where theirs stood on our half)"""
    out, w, h = [], ground[0], ground[1]
    first = next(s for s in snaps if any(u[0] for u in s) and any(not u[0] for u in s))
    coms = [[(u[4], u[5]) for u in first if u[0] == side and u[3] & MOVES] for side in (True, False)]
    fld = Field(w, h, *coms)
    names = fld.sides()
    unknown = {u[2] for s in snaps[-1:] for u in s if u[2] not in cost}
    m = lambda us: sum(cost.get(u[2], 0) for u in us)

    out.append("STARTS (share of the map's width between a side's outermost Commanders | nearest two teammates)")
    for who, ps in zip(("ours  ", "theirs"), coms):
        if len(ps) > 1:
            ac = [fld.across(*p) for p in ps]
            near = min(math.dist(p, q) for i, p in enumerate(ps) for q in ps[:i])
            out.append(f"  {who} {max(ac) - min(ac):4.0%} | {near:.0f}")
        else:
            out.append(f"  {who} one player")

    out.append(f"\nWHERE THE FIGHTERS STAND (ours/theirs; crowd = most within {CROWD} of one spot; metal by {'/'.join(names)} third of OUR half)")
    out.append("  time   fighters    in one crowd   " + "   ".join(f"{n:>13}" for n in names) + "    army metal")
    crowded, alone, empty = [], [0.0] * 3, [0] * 3
    for i in range(0, len(frames), max(1, every // 5)):
        f, s = frames[i], snaps[i]
        fs = [[u for u in s if fighter(u) and u[7] == 100 and u[0] == side] for side in (True, False)]
        if not fs[0] or not fs[1]:
            continue
        cr = [biggest_crowd([(u[4], u[5]) for u in x]) for x in fs]
        home = [[m(u for u in x if fld.depth(u[4], u[5]) < 0.5 and fld.third(u[4], u[5]) == k) for k in range(3)] for x in fs]
        for k in range(3):
            alone[k] += max(0, home[1][k] - home[0][k])
            empty[k] += home[0][k] == 0 < home[1][k]
        crowded.append((cr[0][0] / len(fs[0]), cr[1][0] / len(fs[1])))
        out.append(f"  {clock(f):>5} {len(fs[0]):4}/{len(fs[1]):<4} {cr[0][0]:4} ({cr[0][0] / len(fs[0]):4.0%})/{cr[1][0]:<3}({cr[1][0] / len(fs[1]):4.0%}) "
                   + "   ".join(f"{home[0][k]:6.0f}/{home[1][k]:<6.0f}" for k in range(3)) + f"  {m(fs[0]):6.0f}/{m(fs[1]):<6.0f}")

    # every building of ours that went while a foe's fighter stood by, and who of ours was there
    lost, visits = [], []
    built = [{(u[1], u[2], u[4], u[5]) for u in s if u[0] and not u[3] & MOVES and u[7] == 100} for s in snaps]
    for i, s in enumerate(snaps):
        foes = [u for u in s if not u[0] and fighter(u)]
        visits += [(u[4], u[5], cost.get(u[2], 0), height(ground, u[4], u[5]) < 0) for u in foes if fld.depth(u[4], u[5]) < 0.5]
        if i + 1 == len(snaps):
            break
        gone = fallen(built[i], built[i + 1])
        ours = [u for u in s if u[0] and fighter(u)] if gone else []
        for t, d, x, z in gone:
            by = [u for u in foes if math.dist((x, z), (u[4], u[5])) <= NEAR]
            if by:
                help_ = [u for u in ours if math.dist((x, z), (u[4], u[5])) <= NEAR]
                lost.append((frames[i], x, z, cost.get(d, 0), m(help_), m(by), len(ours), m(ours)))
    out.append(f"\nOUR BUILDINGS THAT FELL WITH THEIR FIGHTERS WITHIN {NEAR}: {len(lost)}, {sum(l[3] for l in lost):.0f} metal")
    kinds = (("no fighter of ours near", lambda l: l[4] == 0), ("ours near, but weaker", lambda l: 0 < l[4] < l[5]),
             ("ours near and at least as strong", lambda l: l[4] >= l[5] and l[4] > 0))
    for name, is_ in kinds:
        x = [l for l in lost if is_(l)]
        if x:
            could = sum(l[7] >= l[5] for l in x)
            out.append(f"  {name:33} {len(x):4}  {sum(l[3] for l in x):6.0f} metal   in {could} of them our whole army outweighed those attackers")
    out.append("  by place: " + ", ".join(f"{names[k]} {sum(1 for l in lost if fld.third(l[1], l[2]) == k)}" for k in range(3)))
    if visits:
        tot = sum(v[2] for v in visits) or 1
        wet = sum(v[2] for v in visits if v[3]) / tot
        out.append(f"  their fighters on our half (metal x time): " + ", ".join(
            f"{names[k]} {sum(v[2] for v in visits if fld.third(v[0], v[1]) == k) / tot:.0%}" for k in range(3)) + f"; {wet:.0%} of it in water")

    # what stands out, said in words
    say = []
    if crowded:
        a, b = (sum(c[k] for c in crowded) / len(crowded) for k in (0, 1))
        say.append(f"On average {a:.0%} of our fighters stood in one crowd, {b:.0%} of theirs.")
    k = max(range(3), key=lambda k: alone[k])
    if alone[k] > 0:
        say.append(f"The most open part of our half was the {names[k]} third: they outweighed us there most often and by most.")
    say += [f"The {names[k]} third of our half had fighters of theirs and none of ours at {empty[k]} of {len(crowded)} looks."
            for k in range(3) if empty[k]]
    if lost:
        x = [l for l in lost if l[4] == 0]
        say.append(f"{len(x)} of the {len(lost)} buildings we lost to them had no fighter of ours within {NEAR}; at "
                   f"{sum(l[4] >= l[5] for l in lost)} ours near were at least as strong as the attackers.")
    more, too = unanswered(frames, snaps, cost, fld)
    out += more
    say += too
    out.append("\nWHAT STANDS OUT\n  " + "\n  ".join(say))
    if unknown:
        out.append(f"  (no cost known for: {', '.join(sorted(unknown))})")
    return out, fld, lost, visits


def pictures(run, frames, snaps, ground, fld, lost, visits, panels=6, every=120):
    """The map every two minutes of the game (`every`, in seconds), six to a sheet, then where theirs stood on our half and what fell there"""
    from PIL import Image, ImageDraw, ImageFont
    w, h, step, rows = ground
    k = 620 / max(w, h)
    W, H = int(w * k), int(h * k)
    font = ImageFont.load_default(15)
    low, high = min(map(min, rows)), max(map(max, rows))
    base = Image.new("RGB", (len(rows[0]), len(rows)))
    for z, r in enumerate(rows):
        for x, v in enumerate(r):
            g = int(60 + 110 * (v / max(high, 1)) ** 0.5) if v >= 0 else 0
            # shallow water light, deep water dark: ground units wade the light part
            base.putpixel((x, z), (g, g, int(g * 0.9)) if v >= 0 else (40, 95, 115) if v > -25 else (14, 34, 60))
    base = base.resize((W, H))
    OURS, THEIRS = (90, 180, 255), (255, 140, 50)
    to = os.path.join(ROOT, "runs", *run.split("/"), "watch")
    os.makedirs(to, exist_ok=True)

    def panel(i):
        im = base.copy()
        d = ImageDraw.Draw(im)
        for u in snaps[i]:
            c, x, z = OURS if u[0] else THEIRS, u[4] * k, u[5] * k
            if "com" in u[2][3:6]:
                d.ellipse((x - 7, z - 7, x + 7, z + 7), outline=(255, 255, 255), fill=c, width=2)
            elif fighter(u):
                d.ellipse((x - 3, z - 3, x + 3, z + 3), fill=c, outline=(0, 0, 0))
            elif not u[3] & MOVES:
                d.rectangle((x - 2, z - 2, x + 2, z + 2), outline=c)
            else:
                d.line((x - 3, z, x + 3, z), fill=c)
                d.line((x, z - 3, x, z + 3), fill=c)
        prev = frames[i] - every * FPS
        for l in lost:
            if prev < l[0] <= frames[i]:
                x, z = l[1] * k, l[2] * k
                d.line((x - 5, z - 5, x + 5, z + 5), fill=(255, 60, 90), width=2)
                d.line((x - 5, z + 5, x + 5, z - 5), fill=(255, 60, 90), width=2)
        d.rectangle((0, 0, 60, 20), fill=(0, 0, 0))
        d.text((5, 2), clock(frames[i]), font=font, fill=(255, 255, 255))
        return im

    # twelve looks at a whole game left 2-3 minutes unseen between two (owner, 2026-12-26: "continuous high quality observation")
    made, n = [], max(1, math.ceil(frames[-1] / FPS / every))
    picks = [min(range(len(frames)), key=lambda i: abs(frames[i] - (j + 1) * every * FPS)) for j in range(n)]
    key = "blue ours, orange theirs | big circle Commander, dot fighter, square building, cross builder | red X: a building of ours that fell since the last picture"
    for s in range(0, n, panels):
        cols = 3
        sheet = Image.new("RGB", (W * cols + 4 * (cols - 1), (H + 4) * math.ceil(panels / cols) + 22), (20, 20, 20))
        for j, i in enumerate(picks[s:s + panels]):
            sheet.paste(panel(i), ((W + 4) * (j % cols), (H + 4) * (j // cols)))
        ImageDraw.Draw(sheet).text((6, sheet.height - 20), key, font=font, fill=(230, 230, 230))
        made.append(os.path.join(to, f"map{s // panels + 1}.png"))
        sheet.save(made[-1])
    heat = {}
    for x, z, m, _ in visits:
        c = (int(x * k // 8), int(z * k // 8))
        heat[c] = heat.get(c, 0) + m
    im = base.copy()
    top = max(heat.values(), default=1)
    d = ImageDraw.Draw(im, "RGBA")
    for (x, z), m in heat.items():
        d.rectangle((x * 8, z * 8, x * 8 + 7, z * 8 + 7), fill=(*THEIRS, int(40 + 215 * (m / top) ** 0.4)))
    for l in lost:
        x, z = l[1] * k, l[2] * k
        c = (255, 60, 90) if l[4] == 0 else (255, 255, 255)
        d.line((x - 4, z - 4, x + 4, z + 4), fill=c, width=2)
        d.line((x - 4, z + 4, x + 4, z - 4), fill=c, width=2)
    d.text((5, 2), "their fighters on our half, all game", font=font, fill=(255, 255, 255))
    d.text((5, 20), "X building lost: red nobody near, white ours near", font=font, fill=(255, 255, 255))
    made.append(os.path.join(to, "raids.png"))
    im.save(made[-1])
    return made


def check(text):
    """What is wrong with a spectator page's opening: it must start with `## Conclusions`, three to six numbered ones, each
    with a `Why:` and a `Seen:`, and have `## What the map shows` right after. Empty when nothing is"""
    heads = re.findall(r"^## (.+)$", text, re.M)
    bad = []
    if heads[:2] != ["Conclusions", "What the map shows"]:
        bad.append(f"the first two sections are {heads[:2]}, not Conclusions and What the map shows")
    part = re.search(r"^## Conclusions\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    points = re.split(r"^\d+\. ", part.group(1), flags=re.M)[1:] if part else []
    if not 3 <= len(points) <= 6:
        bad.append(f"{len(points)} numbered conclusions, not three to six")
    for i, p in enumerate(points, 1):
        bad += [f"conclusion {i} has no `{w}`" for w in ("Why:", "Seen:") if w not in p]
    return bad


def main():
    a = sys.argv[1:]
    if a and a[0] == "--check":
        with open(a[1], encoding="utf-8") as fh:
            bad = check(fh.read())
        print("\n".join(bad) or "PASS: the page opens with its conclusions")
        sys.exit(bool(bad))
    tr = track(a[0])
    if "--unit" in a:
        print("\n".join(life(tr[0], tr[1], int(a[a.index("--unit") + 1]))) if tr else "no live_track.txt in this game")
        return
    frames, snaps, ground, name = read(a[0])
    cost = costs()
    out, fld, lost, visits = findings(frames, snaps, ground, cost)
    if tr:
        out += commanders(frames, snaps, tr[1], cost) + changed_hands(tr[0], tr[1], tr[3])
        out += told(*tr[:3], cost, {u[2] for s in snaps for u in s if fighter(u)}, fld)
    else:
        out.append("\n(no live_track.txt: a game before v1a163, so no fights, killers, orders or single units)")
    print(f"{a[0]} on {name}, to {clock(frames[-1])}\n" + "\n".join(out))
    if "--no-pics" not in a:
        print("\nPICTURES (look at them)\n  " + "\n  ".join(pictures(a[0], frames, snaps, ground, fld, lost, visits)))


if __name__ == "__main__":
    main()
