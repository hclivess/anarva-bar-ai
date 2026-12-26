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
What it can't see: what each side saw of the other, shots that missed, damage by unit, and orders queued behind the first.
"""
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
    ours?, team, kind, x, z, built, killer's id, killer's kind)], the last frame); None for a game before live_track.txt"""
    import live
    path = os.path.join(live.game(run).cfg, "live_track.txt")
    if not os.path.exists(path):
        return None
    mine = {t for t, v in live.setup(run).items() if v.get("ally", 0) == 0}
    with open(path, encoding="utf-8", errors="replace") as fh:
        return parse_track(fh, mine)


def parse_track(lines, mine):
    units, deaths, f = {}, [], 0
    for ln in lines:
        c = ln.rstrip("\n").split("\t")
        if c[0] == "F" and len(c) == 2:
            f = int(c[1])
        elif c[0] == "U" and len(c) == 9:
            u = units.setdefault(int(c[1]), (int(c[2]) in mine, int(c[2]), c[3], []))
            u[3].append((f, int(c[4]), int(c[5]), int(c[6]), int(c[7]), c[8]))
        elif c[0] == "D" and len(c) == 11:
            deaths.append((int(c[1]), int(c[2]), int(c[3]) in mine, int(c[3]), c[4], int(c[5]), int(c[6]), int(c[7]), c[8], c[10]))
    return units, deaths, f


def fights(deaths, gap=20):
    """The deaths put together into fights: one belongs to a fight that had a death within NEAR of it in the `gap` seconds before"""
    open_, done = [], []
    for d in sorted(deaths):
        done += [o for o in open_ if d[0] - o[-1][0] > gap * FPS]
        open_ = [o for o in open_ if d[0] - o[-1][0] <= gap * FPS]
        near = [o for o in open_ if any(d[0] - e[0] <= gap * FPS and math.dist(d[5:7], e[5:7]) <= NEAR for e in o)]
        one = sorted(sum(near, []) + [d])
        open_ = [o for o in open_ if not any(o is n for n in near)] + [one]
    return sorted(done + open_)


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
            for a, b in zip(rows, rows[1:] + [(died.get(i, end),) + rows[-1][1:]]):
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
            n[d[4]] = n.get(d[4], 0) + 1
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
        out += told(*tr, cost, {u[2] for s in snaps for u in s if fighter(u)}, fld)
    else:
        out.append("\n(no live_track.txt: a game before v1a163, so no fights, killers, orders or single units)")
    print(f"{a[0]} on {name}, to {clock(frames[-1])}\n" + "\n".join(out))
    if "--no-pics" not in a:
        print("\nPICTURES (look at them)\n  " + "\n  ".join(pictures(a[0], frames, snaps, ground, fld, lost, visits)))


if __name__ == "__main__":
    main()
