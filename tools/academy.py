"""The Academy: what is special about every unit, read from the game's own unit files, and which of it our AI takes into account.

Owner, 2027-01-02: "you need to learn all of this about every unit" (after "army hunting with proper micro on gunslingers is a meta now so you should
understand why"). The Gunslinger's healing of 50 health a second stood in its file all along, and no part of the Brain that weighs a fight read it. The name
is the owner's: "academy maybe". A lesson learnt here is then practised as a scenario (`scenarios.py`); the first is Hit and Heal: shoot from the longest
reach, leave before you die, heal, come back.

    python -I -X utf8 tools/rapid_extract.py <BAR data> <sdp> runs/game_units units/ gamedata/     the files, from the installed game
    python -P -X utf8 tools/academy.py                 each trait: who has it, and whether the Brain and memory games read it
    python -P -X utf8 tools/academy.py shots [armsptk ...]   every weapon's shot: its type, speeds, seconds in the air, scatter, and what it really landed
    python -P -X utf8 tools/academy.py readme          writes those weapons into the README's tables (after new real games)
    python -P -X utf8 tools/academy.py Fatboy corak    one unit's page, by its name in the game or its code: its traits, its shots and how often they come, what it
                                                       killed and what killed it in our real games, whom it hunts for free and who hunts it
    python -P -X utf8 tools/academy.py refresh         reads the real games not read yet and writes the README's tables; `next_game.py` runs it after every game

Free to hunt: it reaches farther and is faster, by the files alone (ground fighters; no terrain, turning or sight).
Blind: what `alldefs_post.lua` changes at load is not applied (costs and such come from `runs/replays_deep.db`), nor what Lua gadgets do beyond the traits named here.
A kill goes to who fired the last shot: a swarm that wore the unit down for another to finish is not seen."""
import collections
import glob
import json
import math
import os
import re
import sqlite3
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOKEN = re.compile(r'--\[\[.*?\]\]|--[^\n]*|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|[A-Za-z_]\w*|-?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?|[{}\[\]=,;()]|\S', re.S)


def lua_table(text):
    """The table a unit file returns, as dicts (a list's items under 1, 2, ...). Only literals are read: an expression is left as its first word"""
    toks = [t for t in TOKEN.findall(text) if not t.startswith("--") or re.match(r"--?\d", t)]
    i = toks.index("return") + 1 if "return" in toks else 0

    def value(i):
        t = toks[i]
        if t == "{":
            out, n, i = {}, 1, i + 1
            while toks[i] != "}":
                if toks[i] in ",;":
                    i += 1
                    continue
                if toks[i] == "[":
                    k, i = value(i + 1)
                    i += 2                       # ] =
                elif toks[i + 1] == "=":
                    k, i = toks[i].lower(), i + 2
                else:
                    k, n = n, n + 1
                v, i = value(i)
                out[k.lower() if isinstance(k, str) else k] = v
            return out, i + 1
        if t[0] in "\"'":
            v = t[1:-1]
        elif t in ("true", "false"):
            v = t == "true"
        else:
            try:
                v = float(t)
            except ValueError:
                v = t
        i += 1
        depth = 0
        while i < len(toks) and (depth or toks[i] not in ",;}]"):   # the rest of an expression
            depth += (toks[i] in "({") - (toks[i] in ")}")
            i += 1
        return v, i

    return value(i)[0]


def weapons(u):
    """The weapon tables a unit truly carries"""
    defs = u.get("weapondefs") or {}
    used = [str(w.get("def", "")).lower() for w in (u.get("weapons") or {}).values() if isinstance(w, dict)]
    return [defs[n] for n in used if isinstance(defs.get(n), dict)]


def num(x):
    """A number, also one the file writes as text (most custom params are); 0 for anything else"""
    try:
        return 0.0 if isinstance(x, (bool, dict)) or x is None else float(x)
    except ValueError:
        return 0.0


def any_w(ws, key):
    return next((w[key] for w in ws if w.get(key)), None)


def cp(ws, key):
    return next((w["customparams"][key] for w in ws if isinstance(w.get("customparams"), dict) and w["customparams"].get(key)), None)


# each trait: what it is in words, how it is read from (unit, its weapons, its custom params), and the names our code reads it by
TRAITS = [
    ("heals itself in a fight", lambda u, w, c: f"{num(u.get('autoheal')):.0f} a second, whole again in {num(u.get('health')) / num(u.get('autoheal')):.0f} s"
        if num(u.get("autoheal")) >= 1 else None, r"\bauto_heal\b|\bdf\.heal\b"),
    ("heals itself when left alone", lambda u, w, c: f"{num(u.get('idleautoheal')):.0f} a second after {num(u.get('idletime')) / 30:.0f} s"
        if num(u.get("idleautoheal")) >= 10 else None, r"\bidle_heal\b|\bdf\.heal\b"),
    ("reach grows with experience", lambda u, w, c: f"up to {100 * num(c.get('rangexpscale')):.0f} % farther" if c.get("rangexpscale") else None, r"\brange_grows\b"),
    ("stuns", lambda u, w, c: f"{num(any_w(w, 'paralyzetime')):.0f} s" if any_w(w, "paralyzer") else None, r"\bparalyz|\.stun\b"),
    ("burns the ground it hits", lambda u, w, c: f"{num(cp(w, 'area_onhit_damage')):.0f} a second for {num(cp(w, 'area_onhit_time')):.0f} s, {num(cp(w, 'area_onhit_range')):.0f} wide"
        if cp(w, "area_onhit_damage") else None, r"area_onhit|\bburns\b"),
    ("its lightning jumps on", lambda u, w, c: f"to {num(cp(w, 'spark_maxunits')):.0f} more, {100 * num(cp(w, 'spark_forkdamage')):.0f} % each" if cp(w, "spark_forkdamage") else None, r"spark_"),
    ("carries drones", lambda u, w, c: str(cp(w, "carried_unit")) if cp(w, "carried_unit") else None, r"carried_unit|\bdrones?\b"),
    ("armoured when closed", lambda u, w, c: f"takes {100 * num(u.get('damagemodifier')):.0f} %" if 0 < num(u.get("damagemodifier")) < 1 else None, r"damage_modifier|armou?red_mult|\bshut\b"),
    ("cloaks", lambda u, w, c: f"{num(u.get('cloakcost')):.0f} energy a second still, {num(u.get('cloakcostmoving')):.0f} walking" if u.get("cancloak") else None, r"\bcloak_cost|\.cloaked\b"),
    ("not seen by radar", lambda u, w, c: "always" if u.get("stealth") is True else None, r"\bstealth\b"),
    ("shoots over hills", lambda u, w, c: "high arc" if any_w(w, "hightrajectory") == 1 else None, r"(?i)high_?traj"),
    ("homes in on its target", lambda u, w, c: "tracks" if any_w(w, "tracks") and num(any_w(w, "turnrate")) > 0 else None, r"\btracks\b"),
    ("fires stored missiles", lambda u, w, c: "stockpile" if any_w(w, "stockpile") else None, r"(?i)stockpile"),
    ("shoots missiles down", lambda u, w, c: "interceptor" if any_w(w, "interceptor") else None, r"(?i)intercept"),
    ("shield", lambda u, w, c: "yes" if any(isinstance(x.get("shield"), dict) for x in w) else None, r"\bshield"),
    ("throws what it hits", lambda u, w, c: f"impulse {num(any_w(w, 'impulsefactor')):.1f}" if num(any_w(w, "impulsefactor")) > 1 else None, r"\bimpulse"),
    ("hits many at once", lambda u, w, c: f"{max(num(x.get('areaofeffect')) for x in w):.0f} wide" if w and max(num(x.get("areaofeffect")) for x in w) >= 100 else None, r"\baoe\b"),
    ("climbs cliffs", lambda u, w, c: "all-terrain" if "TBOT" in str(u.get("movementclass", "")).upper() or "ATBOT" in str(u.get("movementclass", "")).upper() else None, r"max_slope|path_type"),
    ("walks under water", lambda u, w, c: "amphibious" if re.match(r"(?i)a(bot|tank|mph|comm)|epicbot|.*amph", str(u.get("movementclass", ""))) else None, r"in_water|max_depth"),
    ("blows up on purpose", lambda u, w, c: "kamikaze" if u.get("kamikaze") else None, r"\bkamikaze\b"),
]


def units(folder=None):
    """{code: its file's table} of the three factions' units"""
    folder, out = folder or os.path.join(ROOT, "runs", "game_units", "units"), {}
    for p in glob.glob(os.path.join(folder, "**", "*.lua"), recursive=True):
        n = os.path.basename(p)[:-4].lower()
        if re.match(r"(arm|cor|leg)", n) and not re.search(r"(?i)scav|raptor|other", os.path.relpath(p, folder)):
            with open(p, encoding="utf-8", errors="replace") as fh:
                t = lua_table(fh.read())
            u = (t.get(n) or next((v for v in t.values() if isinstance(v, dict)), None)) if isinstance(t, dict) else None
            if isinstance(u, dict):
                out[n] = u
            else:
                print(f"not read: {n} (its file builds the table in code)", file=sys.stderr)
    return out


def traits(u):
    """{trait: in numbers} of one unit's table"""
    c = u.get("customparams")
    c, w = c if isinstance(c, dict) else {}, weapons(u)
    return {name: got for name, read, _ in TRAITS if (got := read(u, w, c))}


def hunts(facts, me):
    """(whom `me` hits for free, who hits it for free) among ground fighters [(name, speed, range)]: reaching farther and faster both"""
    _, s, r = next(x for x in facts if x[0] == me)
    return [n for n, a, b in facts if r > b and s > a], [n for n, a, b in facts if b > r and a > s]


SHOTS = {"BeamLaser": "beam", "LaserCannon": "laser bolt", "EmgCannon": "bullets", "Cannon": "shell", "MissileLauncher": "rocket",
         "StarburstLauncher": "climbing rocket", "LightningCannon": "lightning", "Flame": "flame", "TorpedoLauncher": "torpedo", "AircraftBomb": "bomb",
         "DGun": "D-gun", "Melee": "melee"}
INSTANT = ("BeamLaser", "LightningCannon", "Rifle")


def shot_type(w):
    """A weapon's shot in words: how it flies, whether it homes in, and whether several go at once. Owner, 2027-01-02: "maybe add shot types like rocket
    salvo versus precise laser" """
    t = str(w.get("weapontype"))
    n = max(1, num(w.get("burst"))) * max(1, num(w.get("projectiles")))
    homes = w.get("tracks") is True and num(w.get("turnrate")) > 0
    return ("homing " if homes else "") + SHOTS.get(t, t) + (" salvo" if n > 1 and t not in (*INSTANT, "Flame") else "")


def flight(w, dist):
    """Seconds a shot is on its way to a place `dist` off, as `Weapon::flight` of core-rs/src/defs.rs: a climb first, then from its start speed up to its top"""
    t, top = str(w.get("weapontype")), num(w.get("weaponvelocity")) or num(w.get("startvelocity"))
    if t in INSTANT or not top:
        return 0.0
    gain = num(w.get("weaponacceleration")) if t in ("MissileLauncher", "StarburstLauncher", "TorpedoLauncher") else 0.0
    climb = num(w.get("weapontimer")) if t == "StarburstLauncher" else 0.0
    if gain <= 0:
        return climb + dist / top
    v = min(top, num(w.get("startvelocity")) + gain * climb)
    up = (top - v) / gain
    ran = (v + top) / 2 * up
    return climb + ((math.sqrt(v * v + 2 * gain * dist) - v) / gain if ran >= dist else up + (dist - ran) / top)


def shot(w):
    """One weapon's shot in numbers: {type, top, start (speeds), secs (in the air at full reach), every (seconds between shots or salvos), scatter (degrees), reach, dps (on paper, by the file)}"""
    d = w.get("damage") if isinstance(w.get("damage"), dict) else {}
    n = max(1, num(w.get("burst"))) * max(1, num(w.get("projectiles")))
    top = num(w.get("weaponvelocity"))
    return dict(type=shot_type(w), top=top, start=num(w.get("startvelocity")) or top, secs=flight(w, num(w.get("range"))),
                every=max(num(w.get("reloadtime")), 1 / 30), scatter=math.hypot(num(w.get("sprayangle")), num(w.get("accuracy"))) * 360 / 65536, reach=num(w.get("range")),
                dps=(num(d.get("default")) or num(d.get("vtol"))) * n / max(num(w.get("reloadtime")), 1 / 30))


LAND = re.compile(r"\[ANV-LAND\] f=\d+ (\w+) on (\w+) shots=(\d+) share=([\d.]+)")


def landed_in(log, side):
    """{weapon: [shots, shots' worth that landed]} of our side's guns in one game's log: the last count told by each player for each pair. Only ours are
    counted as they are fired; of theirs only the hits are seen"""
    last, out = {}, {}
    with open(log, encoding="utf-8", errors="replace") as fh:
        for ln in fh:
            if "ANV-LAND]" in ln and (m := LAND.search(ln)) and m[1].startswith(side):
                last[ln.rstrip()[-3:], m[1], m[2]] = int(m[3]), float(m[4])
    for (_, w, _), (n, s) in last.items():
        g = out.setdefault(w, [0, 0.0])
        g[0] += n
        g[1] += n * s
    return out


def each_game(book, read):
    """{run: what `read(run, our side)` found} over the real games of docs/wiki/real-games.md, each game read once (runs/<book>). A game `read` finds nothing for
    (None: its record is gone) is asked again the next time"""
    p = os.path.join(ROOT, "runs", book)
    got = json.load(open(p, encoding="utf-8")) if os.path.exists(p) else {}
    n = len(got)
    for ln in open(os.path.join(ROOT, "docs", "wiki", "real-games.md"), encoding="utf-8"):
        c = [x.strip() for x in ln.split("|")]
        if len(c) < 9 or not re.match(r"v1a\d+$", c[1]) or c[1] in got:
            continue
        side = {"Armada": "arm", "Cortex": "cor", "Legion": "leg"}.get(c[5])
        found = read(c[1], side) if side else None
        if found is not None:
            got[c[1]] = found
    if len(got) > n:
        with open(p, "w", encoding="utf-8") as fh:
            json.dump(got, fh)
    return got


def duels_in(deaths, side_of):
    """{"ours" or "theirs": {killer's kind: {victim's kind: how many}}} of one game's deaths (`watch.track`). `side_of(id)` is whether the killer is ours, None where
    it isn't known (a building): then it is the other side's. A unit its own side killed is left out"""
    out = {"ours": {}, "theirs": {}}
    for d in deaths:
        ours, victim, by, kind = d[2], d[4], d[8], d[9]
        if not kind or kind == "-" or side_of(by) == ours:
            continue
        to = out["theirs" if ours else "ours"].setdefault(kind, {})
        to[victim] = to.get(victim, 0) + 1
    return out


def duels():
    """`duels_in` of every real game whose record of places and deaths is kept (runs/academy_duels.json)"""
    import watch

    def read(run, _):
        try:
            game = watch.track(run)
        except (OSError, ValueError, IndexError, KeyError) as e:
            print(f"{run}: deaths not read ({e!r})", file=sys.stderr)
            return None
        if game is None:
            return None
        units, deaths = game[:2]
        side = {str(k): u[0] for k, u in units.items()}
        return duels_in(deaths, lambda i: side.get(str(i)))
    return each_game("academy_duels.json", read)


CLASSES = ((200, "under 200"), (500, "200 to 500"), (1500, "500 to 1,500"), (math.inf, "over 1,500"))


def duel_lines(code, games, cost, fights, name):
    """What `code` killed and what killed it, ours and theirs apart: in metal by the foe's cost, then the foes that cost most. `cost`: {kind: metal};
    `fights`: the kinds that move and shoot, the only ones counted as killed: with the buildings in, the winner's razing of a base read as a better trade (the Fatboy 4 times, runs of 2027-01-02)"""
    out = []
    for who, foe in (("ours", "theirs"), ("theirs", "ours")):
        kills, by, n = collections.Counter(), collections.Counter(), 0
        for g in games.values():
            a = {v: k for v, k in g[who].get(code, {}).items() if v in fights and v in cost}
            b = {k: v[code] for k, v in g[foe].items() if code in v and k in cost}
            kills.update(a)
            by.update(b)
            n += bool(a or b)
        if not n:
            continue
        took, lost = sum(cost[v] * k for v, k in kills.items()), sum(by.values()) * cost[code]
        label = "ours" if who == "ours" else "BARb's"
        out.append(f"{label}, {n} games: killed {took:,.0f} metal of fighters, {sum(by.values())} lost = {lost:,.0f} metal" + (f", {took / lost:.2f} for each metal lost" if lost else ""))
        low = 0
        for top, said in CLASSES:
            k, b = ({v: c for v, c in q.items() if low <= cost[v] < top} for q in (kills, by))
            if k or b:
                out.append(f"  against what costs {said}: killed {sum(k.values())} ({sum(cost[v] * c for v, c in k.items()):,.0f} metal), lost {sum(b.values())} ({sum(b.values()) * cost[code]:,.0f})")
            low = top
        out.append("  killed most: " + (", ".join(f"{name(v)} {c}" for v, c in sorted(kills.items(), key=lambda x: -cost[x[0]] * x[1])[:5]) or "nothing"))
        out.append("  killed by: " + (", ".join(f"{name(v)} {c}" for v, c in by.most_common(5)) or "nothing"))
    return out


def find(word, U, name):
    """The codes a word means: a unit's code, or its name in the game, whatever its capitals"""
    got = [word] if word in U else [n for n in U if name(n).lower() == word.lower()]
    if not got:
        near = sorted({name(n) for n in U if word.lower() in name(n).lower()})[:8]
        raise SystemExit(f"no unit is called {word}" + (f"; did you mean {', '.join(near)}?" if near else ""))
    return got


def landed():
    """{weapon: (shots, share of its damage that landed, games)} over our real games (runs/academy_landed.json)"""
    def read(run, side):
        log = next((p for f in ("infolog_all.txt", "infolog.txt") if os.path.exists(p := os.path.join(ROOT, "runs", run, "g00", f))), None)
        return landed_in(log, side) if log else None
    got = each_game("academy_landed.json", read)
    out = {}
    for game in got.values():
        for w, (n, s) in game.items():
            o = out.setdefault(w, [0, 0.0, 0])
            o[0], o[1], o[2] = o[0] + n, o[1] + s, o[2] + 1
    return {w: (n, s / n, k) for w, (n, s, k) in out.items() if n}


def shot_rows(code, u, real):
    """One unit's weapons as lines: the shot by its file, and what it landed in our real games"""
    defs, rows = u.get("weapondefs") or {}, []
    for name in dict.fromkeys(str(w.get("def", "")).lower() for w in (u.get("weapons") or {}).values() if isinstance(w, dict)):
        w = defs.get(name)
        if not isinstance(w, dict) or isinstance(w.get("shield"), dict):
            continue
        s, got = shot(w), real.get(f"{code}_{name}")
        speed = "dropped" if s["type"].startswith("bomb") else "at once" if not s["secs"] else f"speed {s['start']:.0f} to {s['top']:.0f}" if s["start"] < s["top"] else f"speed {s['top']:.0f}"
        air = f", {s['secs']:.1f} s in the air at reach {s['reach']:.0f}" if s["secs"] else f", reach {s['reach']:.0f}"
        rows.append((s, got, f"{s['type']}, {speed}{air}" + (f", scatter {s['scatter']:.1f} degrees" if s["scatter"] else "") + f", one every {s['every']:.1f} s; paper {s['dps']:.0f} a second, "
                     + (f"lands {got[1]:.0%} = {s['dps'] * got[1]:.0f} ({got[0]} shots, {got[2]} games)" if got else "not measured")))
    return rows


def shots(U, codes, name):
    """Every weapon's shot, the ones that land least first; then the types together, each weighed by its damage"""
    real, rows, types = landed(), [], {}
    for n in codes or U:
        rows += [(got[1] if got else 9, name(n), line, s, got) for s, got, line in shot_rows(n, U[n], real)]
    for _, n, line, s, got in sorted(rows, key=lambda r: (r[0], r[1])):
        if codes or got and got[0] >= 300:
            print(f"  {n}: {line}")
        if got:
            t = types.setdefault(s["type"], [0.0, 0.0, 0])
            t[0], t[1], t[2] = t[0] + got[0] * s["dps"], t[1] + got[0] * s["dps"] * got[1], t[2] + 1
    if not codes:
        print("by the type of shot, what lands of its paper damage")
        for t, (a, b, k) in sorted(types.items(), key=lambda x: x[1][1] / max(x[1][0], 1e-9)):
            print(f"  {t}: {b / max(a, 1e-9):.0%} ({k} weapons)")


MARK = "<!-- academy shots: written by tools/academy.py readme -->", "<!-- /academy shots -->"


def shot_tables(U, name, real, need=300):
    """The README's tables: the types of shot, then each weapon measured over `need` shots, the ones that land least first"""
    rows, types = [], {}
    for n, u in U.items():
        for s, got, _ in shot_rows(n, u, real):
            if not got or s["dps"] < 5:             # (a stunning gun, and a token one whose damage the game gives elsewhere)
                continue
            t = types.setdefault(s["type"], [0.0, 0.0, 0, 0.0])
            t[0], t[1], t[2], t[3] = t[0] + got[0] * s["dps"], t[1] + got[0] * s["dps"] * got[1], t[2] + 1, t[3] + s["secs"]
            if got[0] >= need:
                speed = "dropped" if s["type"].startswith("bomb") else "at once" if not s["secs"] else f"{s['start']:.0f} to {s['top']:.0f}" if s["start"] < s["top"] else f"{s['top']:.0f}"
                secs = f"{s['secs']:.1f} s" if s["secs"] else "-"
                rows.append((got[1], f"| {name(n)} | {s['type']} | {speed} | {secs} | {s['reach']:.0f} | {s['dps']:.0f} | {got[1]:.0%} | **{s['dps'] * got[1]:.0f}** |",
                             num(u.get("speed")) > 0))
    out = ["| Type of shot | Weapons | In the air at full reach | Lands |", "|---|---|---|---|"]
    out += [f"| {t} | {k} | {f"{a / k:.1f} s" if a else "-"} | {d / max(p, 1e-9):.0%} |" for t, (p, d, k, a) in sorted(types.items(), key=lambda x: x[1][1] / max(x[1][0], 1e-9))]
    for what, moves in (("units", True), ("towers", False)):
        mine = [r for r in sorted(rows) if r[2] == moves]
        out += ["", f"<details><summary><b>All {len(mine)} weapons of {what} measured so far</b></summary>", "",
                "| | Shot | Speed | In the air | Reach | Damage a second on paper | Lands | Really |", "|---|---|---|---|---|---|---|---|", *(r[1] for r in mine), "", "</details>"]
    return "\n".join(out)


def into_readme(text, tables):
    """`text` with what stands between the marks replaced by `tables`"""
    a, b = text.index(MARK[0]) + len(MARK[0]), text.index(MARK[1])
    return text[:a] + "\n" + tables + "\n" + text[b:]


def read_by(pattern):
    """(files of the Brain that read a trait, whether memory games play it), by its names in our source"""
    src = os.path.join(ROOT, "core-rs", "src")
    hit = lambda p: any(re.search(pattern, ln.split("//")[0]) for ln in open(p, encoding="utf-8", errors="replace"))  # noqa: E731
    brain = [os.path.basename(p) for p in glob.glob(os.path.join(src, "brain", "**", "*.rs"), recursive=True) if hit(p)]
    return brain, hit(os.path.join(src, "play.rs"))


def main(argv):
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import live
    U = units()
    if not U:
        raise SystemExit("no unit files under runs/game_units: take them from the installed game first (the command stands at the top of this file)")
    db = sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    F = [r for r in db.execute("SELECT name, speed, range FROM unitdefs WHERE armed = 1 AND air = 0 AND static = 0 AND speed > 0 AND range > 0") if r[0] in U]
    name = lambda n: live.hum(n)  # noqa: E731
    if argv and argv[0] == "shots":
        shots(U, [c for w in argv[1:] for c in find(w, U, name)], name)
        return
    if argv in (["readme"], ["refresh"]):
        if argv == ["refresh"]:
            print(f"the Academy has the deaths of {len(duels())} real games")
        p = os.path.join(ROOT, "README.md")
        with open(p, encoding="utf-8", newline="") as fh:
            old = fh.read()
        new = into_readme(old.replace("\r\n", "\n"), shot_tables(U, name, landed()))
        with open(p, "w", encoding="utf-8", newline="") as fh:
            fh.write(new.replace("\n", "\r\n") if "\r\n" in old else new)
        return
    if argv:
        real, games, cost = landed(), duels(), dict(db.execute("SELECT name, cost_m FROM unitdefs"))
        fights = {r[0] for r in db.execute("SELECT name FROM unitdefs WHERE armed = 1 AND speed > 0") if "com" not in r[0][3:6]}
        for n in (c for w in argv for c in find(w, U, name)):
            print(f"{name(n)} ({n})")
            for k, v in traits(U[n]).items():
                print(f"  {k}: {v}")
            for _, _, line in shot_rows(n, U[n], real):
                print(f"  shoots: {line}")
            for line in duel_lines(n, games, cost, fights, name):
                print(f"  {line}")
            if any(f[0] == n for f in F):
                prey, by = hunts(F, n)
                print(f"  hits for free (farther and faster), {len(prey)}: " + ", ".join(map(name, prey)))
                print(f"  is hit for free by {len(by)}: " + ", ".join(map(name, by)))
        return
    print(f"{len(U)} units")
    for k, _, pattern in TRAITS:
        have = {n: t[k] for n, u in U.items() if k in (t := traits(u))}
        brain, mem = read_by(pattern)
        print(f"\n{k}: {len(have)} units; decides with it: {', '.join(brain) or 'NOBODY'}; practice games: {'yes' if mem else 'NO'}")
        print("  " + "; ".join(f"{name(n)} {v}" for n, v in sorted(have.items(), key=lambda x: name(x[0]))))


if __name__ == "__main__":
    main(sys.argv[1:])
