"""The Academy: what is special about every unit, read from the game's own unit files, and which of it our AI takes into account.

Owner, 2027-01-02: "you need to learn all of this about every unit" (after "army hunting with proper micro on gunslingers is a meta now so you should
understand why"). The Gunslinger's healing of 50 health a second stood in its file all along, and no part of the Brain that weighs a fight read it. The name
is the owner's: "academy maybe". A lesson learnt here is then practised as a scenario (`scenarios.py`); the first is Hit and Heal: shoot from the longest
reach, leave before you die, heal, come back.

    python -I -X utf8 tools/rapid_extract.py <BAR data> <sdp> runs/game_units units/ gamedata/     the files, from the installed game
    python -P -X utf8 tools/academy.py                 each trait: who has it, and whether the Brain and memory games read it
    python -P -X utf8 tools/academy.py armmav corak    one unit's page: its traits, whom it hunts for free and who hunts it

Free to hunt: it reaches farther and is faster, by the files alone (ground fighters; no terrain, turning or sight).
Blind: what `alldefs_post.lua` changes at load is not applied (costs and such come from `runs/replays_deep.db`), nor what Lua gadgets do beyond the traits named here."""
import glob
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
    if argv:
        for n in argv:
            print(f"{name(n)} ({n})")
            for k, v in traits(U[n]).items():
                print(f"  {k}: {v}")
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
