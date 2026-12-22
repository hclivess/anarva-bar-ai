"""Live view of the game being played: http://localhost:8790 (owner, 2026-11-30: "can you do output while the games
are running? some progress report here in the window OR run a web service"; "add some charts make it nice! standard
high quality website"; "including the game (map and units etc)").

Read-only: the game and its record are never touched. Sources, per run:
  runs/<run>/g00/infolog.txt                  the harness truth lines (both teams), our checks, the army's decisions
  runs/<run>/g00/LuaUI/Config/live_map.txt     the ground, written once by the harness widget
  runs/<run>/g00/LuaUI/Config/live_units.txt   every unit where it stands, rewritten every 5 game seconds
  runs/<run>/g00/LuaUI/Config/live_units_hist.txt  every unit snapshot of the game, for the replay (older games: their
                                               deep capture in runs/replays_deep.db, `tools/game_view.py capture`)
  runs/<run>/g00/LuaUI/Config/live_series.txt  each team's economy every 5 game seconds; from 2026-12-08 also its
                                               build power (standing, in use), converters (capacity, energy converted,
                                               metal made), reclaimed metal/energy, revived units, distance walked, repair (health and metal, from
                                               2026-12-08) and
                                               the engine's produced/used/wasted (`-` where the game publishes none)
  older games: build power from the unit history x runs/replays_deep.db unitdefs, converter capacity from each Anarva
  team's `[ANV-SIM] conv=`; the rest shows "-" (data.json `statsrc` names each stat's source, `totals` each team's)
Serves /api (everything on the page: /api/flags, /api/view/<key>, /api/text/<tool>, /api/log/<TAG>), /, /data.json, /map.json, /overview.json, /history.json and /log.json?tag= (?run=rs106; default the newest run).
The page's Replay plays the whole game back over game time: charts, tiles, units, decisions and checks up to the cursor.
  python tools/live.py [port]     (default 8790)
"""
import glob
import http.server
import json
import math
import os
import re
import time
import urllib.parse
import sys
# this folder on the import path: run with -I (the script's folder left off) `import decision_gate` in flags() worked only
# after an /api request had added it, and the first /api/flags of a fresh server came back without the gate's faults
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
PORT = 8790
TEAM = (r"team=(\d+) units=\d+ army_m=(\d+) static_m=(\d+) m_inc=([\d.]+) e_inc=(\d+) m=(\d+)/(\d+) e=(\d+)/(\d+) "
        r"killed_m=(\d+) lost_m=(\d+)")
STAT = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ " + TEAM + r"([^\n]*)")
SER = re.compile(r"(\d+) " + TEAM + r"([^\n]*)")
# the further stats at the end of a team line (the harness's `moreLine`, games from 2026-12-08 on): each a number, or `-`
# where the game publishes none; a line without them (older games, the memory runs' play.rs) has none of them
MORE = ("bp", "bp_used", "bp_s", "bp_used_s", "conv_cap", "conv_use", "conv_e", "conv_m", "rec_m", "rec_e", "rev", "rev_m",
        "walk", "m_prod", "m_used", "m_excess", "e_prod", "e_used", "e_excess", "killed_n", "lost_n", "rep_hp", "rep_m",
        "juno_n", "nuke_out", "nuke_in") + tuple("dd_" + k for k in (
    "laser", "plasma", "missile", "torpedo", "bomb", "lightning", "flame", "dgun", "emg", "nuke", "explosion", "other")) + tuple("dt_" + k for k in (
    "building", "commander", "bot", "vehicle", "hover", "air", "ship", "sub", "t1", "t2", "t3", "light", "heavy"))
STEP = 30 * 10  # a chart point per 10 game seconds


def runs():
    logs = glob.glob(os.path.join(ROOT, "runs", "*", "g00", "infolog.txt"))
    logs.sort(key=os.path.getmtime, reverse=True)
    return [os.path.basename(os.path.dirname(os.path.dirname(p))) for p in logs[:25]]


_OUTCOME = {}


def outcome(run):
    """A run's result for the run list: "win", "loss", "draw", or None while it plays or has none (owner, 2026-12-10: "in
    the match selection drop down menu add a little dot - green for win, red for loss"). From the harness's RESULT line
    in the infolog's tail, team 0's ally team as ours (as `data()`); kept per infolog size, so a finished game is read
    once. On the page: the dot before each run in the game list; in the API: `outcomes` in every `/api` answer."""
    log = os.path.join(ROOT, "runs", run, "g00", "infolog.txt")
    try:
        size = os.path.getsize(log)
    except OSError:
        return None
    hit = _OUTCOME.get(run)
    if hit and hit[0] == size:
        return hit[1]
    res = None
    try:
        with open(log, "rb") as fh:
            fh.seek(max(0, size - 262144))
            tail = fh.read().decode("utf-8", "replace")
        m = re.search(r"\[HARNESS\] RESULT winners=([\d,]*)", tail)
        if m:
            won = [x for x in m.group(1).split(",") if x]
            mine = str(setup(run).get(0, {}).get("ally", 0))
            res = "win" if mine in won else ("draw" if not won else "loss")
    except OSError:
        pass
    _OUTCOME[run] = (size, res)
    return res


def mapname(run):
    """The map a run played, from the engine's own line near the top of its log ('using map "Hooked 1.1.1"')."""
    try:
        with open(os.path.join(ROOT, "runs", run, "g00", "infolog.txt"), encoding="utf-8", errors="replace") as fh:
            m = re.search(r'using map "([^"]+)"', fh.read(200000))
        if m:
            return m.group(1)
    except OSError:
        pass
    # a game played in memory has no engine to log it: its start script, copied from its tape's game, names the map
    # (owner, 2026-12-09: "in memory replay doesnt show any units at all": no map, so nothing was drawn)
    try:
        with open(os.path.join(ROOT, "runs", run, "g00", "script.txt"), encoding="utf-8", errors="replace") as fh:
            m = re.search(r"(?im)^\s*mapname\s*=\s*([^;\r\n]+);", fh.read())
        return m.group(1).strip() if m else ""
    except OSError:
        return ""


def mapfile(run):
    """The ground of the run's map: its own record, else the newest record of another game on the same map (the ground
    is a fact of the map; games before rs107 never wrote one)."""
    own = os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config", "live_map.txt")
    if os.path.exists(own):
        return own
    name = mapname(run)
    if not name:
        return None
    files = glob.glob(os.path.join(ROOT, "runs", "*", "g00", "LuaUI", "Config", "live_map.txt"))
    for p in sorted(files, key=os.path.getmtime, reverse=True):
        with open(p, encoding="utf-8", errors="replace") as fh:
            if fh.readline().split(" ", 3)[-1].strip() == name:
                return p
    return None


def setup(run):
    """Who plays whom, from the game's start script (`_script.txt`, the harness's copy; else `script.txt`): each team's
    ally team, faction and the AI that plays it (its short name; a team with no AI is a player's). The page is not
    always Anarva against BARb (owner, 2026-12-03, rs278: an 8v8 of Anarva against Anarva): the sides come from here."""
    teams = {}
    for fn in ("_script.txt", "script.txt"):
        path = os.path.join(ROOT, "runs", run or "-", "g00", fn)
        if not os.path.exists(path):
            continue
        with open(path, encoding="utf-8", errors="replace") as fh:
            text = fh.read()
        stack, secs, head = [], {}, None
        for ln in text.splitlines():
            ln = ln.strip()
            m = re.fullmatch(r"\[(\w+)\]", ln)
            if m:
                head = m.group(1).lower()
            elif ln == "{":
                stack.append(head)
                if len(stack) == 2:
                    secs.setdefault(head, {})
            elif ln == "}":
                if stack:
                    stack.pop()
            elif "=" in ln and len(stack) == 2:
                k, v = ln.rstrip(";").split("=", 1)
                secs[stack[1]][k.strip().lower()] = v.strip()
        for name, kv_ in secs.items():
            m = re.fullmatch(r"team(\d+)", name)
            if m:
                t = teams.setdefault(int(m.group(1)), {"ai": None})
                t["ally"] = int(kv_.get("allyteam", 0))
                t["side"] = kv_.get("side", "")
        for name, kv_ in secs.items():
            if re.fullmatch(r"ai\d+", name) and kv_.get("team", "").isdigit():
                teams.setdefault(int(kv_["team"]), {"ally": 0, "side": ""})["ai"] = kv_.get("shortname") or kv_.get("name")
        break
    return teams


def sides(teams):
    """The two sides of the page: `us`, the ally team of team 0 (the harness's first AI), and `them`, everyone else;
    each named by who plays it ("Anarva ×8 · Armada", "BARb · Cortex")."""
    if not teams:
        return {"us": {"name": "Anarva", "short": "Anarva", "teams": [0]},
                "them": {"name": "enemy", "short": "enemy", "teams": [1]}}
    a0 = teams.get(0, {}).get("ally", 0)
    out = {}
    for key, members in (("us", [t for t, v in teams.items() if v.get("ally") == a0]),
                         ("them", [t for t, v in teams.items() if v.get("ally") != a0])):
        who = {}
        for t in members:
            n = teams[t].get("ai") or "player"
            who[n] = who.get(n, 0) + 1
        fac = sorted({teams[t].get("side") for t in members if teams[t].get("side")})
        name = " + ".join(f"{n} ×{c}" if c > 1 else n for n, c in sorted(who.items())) or ("Anarva" if key == "us" else "enemy")
        out[key] = {"name": name + (" · " + "/".join(fac) if fac else ""), "short": name, "teams": sorted(members)}
    return out


def side(m):
    g = m.groups()
    v = {"army": int(g[2]), "static": int(g[3]), "minc": float(g[4]), "einc": int(g[5]),
         "m": int(g[6]), "msto": int(g[7]), "e": int(g[8]), "esto": int(g[9]),
         "killed": int(g[10]), "lost": int(g[11])}
    for k, x in re.findall(r"\b(\w+)=(-?[\d.]+)(?=\s|$)", g[12] or ""):
        if k in MORE:
            v[k] = float(x)
    return int(g[0]), int(g[1]), v


def notes(run):
    """The notes kept on a game: the spectator's (docs/spectator/<run>.md) and ours (its `### <run>` section in PROGRESS.md)."""
    out = {"spectator": "", "ours": ""}
    if not run:
        return out
    sp = os.path.join(ROOT, "docs", "spectator", run + ".md")
    if os.path.exists(sp):
        with open(sp, encoding="utf-8", errors="replace") as fh:
            out["spectator"] = fh.read()
    pg = os.path.join(ROOT, "PROGRESS.md")
    if os.path.exists(pg):
        with open(pg, encoding="utf-8", errors="replace") as fh:
            text = fh.read()
        # every section headed by this run (a heading may name several, e.g. "### rs209-211"), to the next heading
        parts = []
        for m in re.finditer(r"^(#{2,4}) ([^\n]*)\n", text, re.M):
            head = m.group(2)
            nums = [int(n) for n in re.findall(r"rs(\d+)", head)]
            rng = re.search(r"rs(\d+)\s*[-–]\s*(?:rs)?(\d+)", head)
            want = int(run[2:]) if run[2:].isdigit() else None
            hit = want is not None and (want in nums or (rng and int(rng.group(1)) <= want <= int(rng.group(2))))
            if hit:
                nxt = re.compile(r"^#{2,%d} " % len(m.group(1)), re.M).search(text, m.end())
                parts.append(text[m.start():nxt.start() if nxt else len(text)].strip())
        out["ours"] = "\n\n".join(parts)
    return out


_DEFS = {}   # unit name -> build power of a builder or lab, from the deep capture's unit defs (read once)
_FB = {}     # (run, what) -> (stamp, values): a finished game's fallback series is worked out once
_SIMC = {}   # infolog path -> (mtime, {frame: converter capacity})


def buildpower():
    if not _DEFS:
        deep = os.path.join(ROOT, "runs", "replays_deep.db")
        if os.path.exists(deep):
            import sqlite3
            db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
            for n, bp, b, fa in db.execute("SELECT name, buildpower, builder, factory FROM unitdefs"):
                if (b or fa) and (bp or 0) > 0:
                    _DEFS[n] = float(bp)
            db.close()
        _DEFS.setdefault("", 0.0)  # read once even when there is no capture
    return _DEFS


def fallback(run, per, teams, n_anv):
    """Stats an older game's team lines lack (the harness logs them from 2026-12-08 on), worked out from what it did
    record, into `per` where a team's line has none. Each is a fact recorded, never a guess:
      bp       the build power standing: every finished unit of the unit history (live_units_hist.txt, or the deep
               capture) whose def builds, at its def's build power (runs/replays_deep.db unitdefs)
      conv_cap the converters' capacity in energy/s, as each Anarva team logged it in its `[ANV-SIM] conv=` (its own
               infolog: infolog.txt for team 0, infolog_t<N>.txt for team N; the one log of several Anarvas is not
               told apart, so team 0 only when it is the only Anarva or the per-team logs exist)
    Returns where each such stat came from (the page names it)."""
    src = {}
    have = lambda k: any(k in v for tv in per.values() for v in tv.values())
    for k in MORE:
        if have(k):
            src[k] = "harness"
    if not have("bp") and per:
        hp = os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config", "live_units_hist.txt")
        stamp = os.path.getmtime(hp) if os.path.exists(hp) else None
        # a game still writing its history (an older harness, live) reuses the series it had: the 11 MB file is not read
        # again on every refresh, only once it has gone quiet
        was = _FB.get((run, "bp"))
        if was and (was[0] == stamp or (stamp and time.time() - stamp < 60)):
            got = was[1]
        else:
            H = history(run)
            defs = buildpower()
            bpk = [defs.get(k[1], 0.0) for k in H["kinds"]]
            want = set(per)
            got = {}
            for f, snap in zip(H["frames"], H["snaps"]):
                if f not in want:
                    continue
                tb = got.setdefault(f, {})
                for k, _x, _z, _hp, built in snap:
                    if bpk[k] and built >= 100:
                        t = H["kinds"][k][0]
                        tb[t] = tb.get(t, 0.0) + bpk[k]
            if H["src"] and len(defs) > 1:
                _FB[(run, "bp")] = (stamp, got)
            else:
                got = {}
        n = 0
        for f, tb in got.items():
            for t, v in per.get(f, {}).items():
                if "bp" not in v:
                    v["bp"] = tb.get(t, 0.0)
                    n += 1
        if n:
            src["bp"] = "unit history x unit defs"
    if not have("conv_cap"):
        base = os.path.join(ROOT, "runs", run, "g00")
        n = 0
        for t, tv in teams.items():
            if not (tv.get("ai") or "").lower().startswith("anarv"):
                continue
            path = os.path.join(base, f"infolog_t{t}.txt")
            if t == 0:
                path = os.path.join(base, "infolog.txt")
                if n_anv > 1 and not os.path.exists(os.path.join(base, "infolog_t1.txt")):
                    continue
            if not os.path.exists(path):
                continue
            mt = os.path.getmtime(path)
            if path not in _SIMC or _SIMC[path][0] != mt:
                with open(path, encoding="utf-8", errors="replace") as fh:
                    cap = {int(f): max(0.0, float(c)) for f, c in
                           re.findall(r"\[ANV-SIM\] f=(\d+) [^\n]*? conv=(-?[\d.]+)/", fh.read())}
                _SIMC[path] = (mt, cap)
            for f, c in _SIMC[path][1].items():
                v = per.get(f, {}).get(t)
                if v is not None and "conv_cap" not in v:
                    v["conv_cap"] = c
                    n += 1
        if n:
            src["conv_cap"] = "[ANV-SIM] conv= (Anarva's own reading)"
    return src


_RANGE = {}  # unit name -> its longest weapon's range, from the deep capture's weapon defs (read once)


def ranges():
    if not _RANGE:
        deep = os.path.join(ROOT, "runs", "replays_deep.db")
        if os.path.exists(deep):
            import sqlite3
            db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
            for n, r in db.execute("SELECT unit, MAX(range) FROM weapondefs WHERE damage > 0 GROUP BY unit"):
                if (r or 0) > 0:
                    _RANGE[n] = float(r)
            db.close()
        _RANGE.setdefault("", 0.0)
    return _RANGE


def union_area(discs, size, step):
    """The ground inside any of the discs (x, z, r), each counted once however many cover it, clipped to the map
    (size: x, z): every `step` rows across z, the discs' spans along x merged, their length summed."""
    rows = {}
    for x, z, r in discs:
        lo, hi = max(0, int((z - r) // step)), min(int(size[1] // step), int((z + r) // step))
        for i in range(lo, hi + 1):
            dz = (i + 0.5) * step - z
            if abs(dz) < r:
                w = (r * r - dz * dz) ** 0.5
                rows.setdefault(i, []).append((max(0.0, x - w), min(float(size[0]), x + w)))
    area = 0.0
    for spans in rows.values():
        spans.sort()
        a, b = spans[0]
        for c, d in spans[1:]:
            if c > b:
                area += b - a
                a, b = c, d
            elif d > b:
                b = d
        area += b - a
    return area * step


# every reach the page covers, in the order the harness writes them as columns 3-12 of live_names.txt; `water` ones
# count a share of the map's water (sonar hears, and sonar jammers hide, only there), the rest a share of the map
REACH = ("radar", "sonar", "jam", "sjam", "seis", "sight", "asight", "shield", "anuke", "aa")
WATER = ("sonar", "sjam")
_SENS = {}  # run -> ({unit name: {reach: elmos, or None where unknown}}, where they came from)


def sensors(run):
    """Each unit def's reach (elmos), static facts: from the run's live_names.txt (the harness writes them from
    2026-12-08), else the newest game's list that has them (the defs are the game's, the same in every run of one
    version), else what the replay capture holds (runs/replays_deep.db unitdefs: radar and sight; the rest unknown)."""
    if run in _SENS:
        return _SENS[run]
    own = os.path.join(ROOT, "runs", *run.split("/"), "g00", "LuaUI", "Config", "live_names.txt")
    cands = [own] + sorted(glob.glob(os.path.join(ROOT, "runs", "*", "g00", "LuaUI", "Config", "live_names.txt")),
                           key=os.path.getmtime, reverse=True)
    best = ({}, 0)
    for p in cands:
        if not os.path.exists(p):
            continue
        got, width = {}, 0
        with open(p, encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                c = ln.rstrip("\n").split("\t")
                if len(c) >= 4:
                    got[c[0]] = {k: float(c[2 + i] or 0) if 2 + i < len(c) else None for i, k in enumerate(REACH)}
                    width = max(width, len(c))
        if width > best[1]:
            best = (got, width)
        if width >= 2 + len(REACH):
            break
    if best[0]:
        _SENS[run] = (best[0], "unit history x the game's unit defs (live_names.txt)")
        return _SENS[run]
    got = {}
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    if os.path.exists(deep):
        import sqlite3
        db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
        got = {n: dict({k: None for k in REACH}, radar=float(r or 0), sight=float(s or 0))
               for n, r, s in db.execute("SELECT name, radar, sight FROM unitdefs")}
        db.close()
    _SENS[run] = (got, "unit history x the replay capture's unit defs (radar and sight only)")
    return _SENS[run]


def has_water(run):
    try:
        return any(h < 0 for row in ground(run)["h"] for h in row)
    except OSError:
        return False


def water_cover(discs, g, water):
    """The water cells of the map's ground grid (`water`: their (i, j)) whose centre lies inside any disc, each once."""
    step, got = g["step"], set()
    for x, z, r in discs:
        r2 = r * r
        for j in range(max(0, int((z - r) // step)), int((z + r) // step) + 1):
            dz = (j + 0.5) * step - z
            for i in range(max(0, int((x - r) // step)), int((x + r) // step) + 1):
                dx = (i + 0.5) * step - x
                if dx * dx + dz * dz <= r2 and (i, j) in water:
                    got.add((i, j))
    return len(got)


def coverage(run, pts, sd):
    """Each side's reach, ground counted once (owner, 2026-12-08: "non overlapping area coverage chart for units and
    towers" / "add Area covered: Radars/Sonars" / "add jammer coverage too (from both units and jammer buildings) and
    plasma shield coverage, antinuke coverage and any other coverages"), from the unit history every 5 s
    (live_units_hist.txt or the deep capture), finished units only:
      cov, cov_u, cov_t  the longest weapon range of an armed unit or tower, of a mobile one, of a tower
                         (weapondefs in runs/replays_deep.db)
      cov_<reach>        each reach of REACH (sensors()): radar, jammers (units and buildings alike), seismic, sight,
                         air sight, plasma shields, anti-nuke, anti-air, as a share of the map; sonar and sonar jammers
                         as a share of its water
    A reach whose ranges this game can't know, or a water reach on a map without water, is left out (the page says
    why). A game with no unit history or no map file has none."""
    try:
        g = ground(run)
    except OSError:
        return False
    size = (g["x"], g["z"])
    hp = os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config", "live_units_hist.txt")
    stamp = os.path.getmtime(hp) if os.path.exists(hp) else None
    was = _FB.get((run, "cov"))
    if was and (was[0] == stamp or (stamp and time.time() - stamp < 60)):
        got = was[1]
    else:
        H = history(run)
        rng = ranges()
        side = {t: k for k, v in sd.items() for t in v["teams"]}
        kr = [(side.get(k[0]), rng.get(k[1], 0.0), not (k[3] & 1)) for k in H["kinds"]]
        sens = sensors(run)[0]
        known = {r for r in REACH if any(v.get(r) is not None for v in sens.values())}
        ks = [[(r, (sens.get(k[1]) or {}).get(r) or 0.0) for r in REACH if r in known] for k in H["kinds"]]
        # the water of the ground grid (below 0 height), once a call
        water = {(i, j) for j, row in enumerate(g["h"]) for i, h in enumerate(row) if h < 0}
        full = size[0] * size[1]
        # a snapshot's coverage, once worked out, never changes: only the snapshots the history gained since are worked
        # out (v1a77 at 40:00: every snapshot again on every change of the log, 5104 unions, 45 s of the page's 142 s)
        got = dict(was[1]) if was else {}
        for f, snap in zip(H["frames"], H["snaps"]):
            if f not in pts or f in got:
                continue
            d = {}
            for k, x, z, _hp, built in snap:
                sk, r, tower = kr[k]
                if not sk or built < 100:
                    continue
                if r > 0:
                    d.setdefault((sk, tower), []).append((x, z, r))
                for name, rr in ks[k]:
                    if rr > 0:
                        d.setdefault((sk, name), []).append((x, z, rr))
            got[f] = {}
            for sk in sd:
                v = {"cov_u": 100 * union_area(d.get((sk, False), []), size, 16) / full,
                     "cov_t": 100 * union_area(d.get((sk, True), []), size, 16) / full,
                     "cov": 100 * union_area(d.get((sk, False), []) + d.get((sk, True), []), size, 16) / full}
                for name in known:
                    if name in WATER:
                        if water:
                            v["cov_" + name] = 100 * water_cover(d.get((sk, name), []), g, water) / len(water)
                    else:
                        v["cov_" + name] = 100 * union_area(d.get((sk, name), []), size, 16) / full
                got[f][sk] = v
        if H["src"] and len(rng) > 1:
            _FB[(run, "cov")] = (stamp, got)
        else:
            got = {}
    for f, sv in got.items():
        for sk, v in sv.items():
            if sk in pts.get(f, {}):
                pts[f][sk].update(v)
    return bool(got)


def derive(rows):
    """Each side's stats read from others, per chart point: energy per metal of income, the build power in use (the
    average between two points from the summed seconds, else the reading at the point) and its share of what stands."""
    prev = {}
    for p in rows:
        for k in ("us", "them"):
            o = p.get(k)
            if not o:
                continue
            if o.get("minc", 0) > 0:
                o["eratio"] = o["einc"] / o["minc"]
            q = prev.get(k)
            if q and "bp_used_s" in o and "bp_used_s" in q and p["t"] > q[0]:
                o["bpu"] = (o["bp_used_s"] - q[1]["bp_used_s"]) / (p["t"] - q[0])
            elif "bp_used" in o:
                o["bpu"] = o["bp_used"]
            if "bpu" in o and o.get("bp", 0) > 0:
                o["bpshare"] = min(100.0, 100 * o["bpu"] / o["bp"])
            prev[k] = (p["t"], o)


def sims():
    """The games played in memory (`examples/play.rs` into runs/sim/<name>), newest first, as `sim/<name>` (owner,
    2026-12-08: "the simulations should be represented on the web interface, separate tab?")."""
    logs = glob.glob(os.path.join(ROOT, "runs", "sim", "*", "g00", "infolog.txt"))
    logs.sort(key=os.path.getmtime, reverse=True)
    return ["sim/" + os.path.basename(os.path.dirname(os.path.dirname(p))) for p in logs[:40]]


GAMES_PER_VERSION = 4   # owner, 2026-12-17: "yes you should play one version at least 4 times, set it in stone" (CLAUDE.md)
_CODE = {}              # real run -> (code.json mtime, commit)


def _commit(run):
    """The commit a real run played (`runs/<run>/code.json`, written by swing.py), read once per file change."""
    q = os.path.join(ROOT, "runs", run, "code.json")
    try:
        mt = os.path.getmtime(q)
    except OSError:
        return None
    hit = _CODE.get(run)
    if hit and hit[0] == mt:
        return hit[1]
    try:
        with open(q, encoding="utf-8") as fh:
            c = (json.load(fh).get("commit") or "")[:7] or None
    except (OSError, ValueError):
        c = None
    _CODE[run] = (mt, c)
    return c


def _sim_version(name):
    """An in-memory game's version and seed from its folder's name: `seed_<version>_<seed>` or `<version>_<seed>`
    (play.rs runs named by the seed loop, e.g. seed_od63_7, cal4_0); a name without a seed is a version of one game."""
    m = re.match(r"^(?:seed_)?(.+?)_(\d+)$", name)
    return (m.group(1), int(m.group(2))) if m else (name, None)


def version(run):
    """This run's version and every game it has played, so no version is judged on fewer than 4 games (owner,
    2026-12-17: "yes you should play one version at least 4 times, set it in stone"; "make the new rule somehow
    reflect on http://localhost:8790/"). A version in memory is its build (the folders' common name, seeds after the
    last `_`); a real one is its commit (`code.json`). `compared`: every other version in memory that played the same
    seeds, with the seeds both played: a comparison holds only over 4 or more shared seeds (od62 against od63 over
    seeds 0-9: a 0.73 trade against 0.78, but one loss against four). On the page the *Version* card; in the API
    `/api/view/version`; a version short of 4 games is a flag."""
    if not run:
        return None
    if run.startswith("sim/"):
        ver, _seed = _sim_version(run[4:])
        by = {}
        try:
            names = [e.name for e in os.scandir(os.path.join(ROOT, "runs", "sim")) if e.is_dir()]
        except OSError:
            names = []
        for nm in names:
            v, sd_ = _sim_version(nm)
            if os.path.exists(os.path.join(ROOT, "runs", "sim", nm, "g00", "infolog.txt")):
                by.setdefault(v, []).append((sd_, "sim/" + nm))
        mine = sorted(by.get(ver, []), key=lambda x: (x[0] is None, x[0] or 0))
        seeds = {x[0] for x in mine if x[0] is not None}
        compared = []
        for v, gs in by.items():
            common = sorted(seeds & {x[0] for x in gs if x[0] is not None})
            if v != ver and common:
                compared.append({"version": v, "seeds": common, "n": len(common),
                                 "ok": len(common) >= GAMES_PER_VERSION})
        compared.sort(key=lambda c: -c["n"])
        games = [{"run": r, "seed": sd_, "result": outcome(r)} for sd_, r in mine]
        kind = "memory"
    else:
        ver = _commit(run)
        if not ver:
            return {"version": None, "kind": "real", "games": [], "n": 0, "need": GAMES_PER_VERSION, "ok": False,
                    "compared": [], "why": "no code.json: the commit it played is unknown"}
        try:
            names = [e.name for e in os.scandir(os.path.join(ROOT, "runs")) if e.is_dir() and e.name != "sim"]
        except OSError:
            names = []
        games = [{"run": r, "seed": None, "result": outcome(r)} for r in sorted(names) if _commit(r) == ver]
        compared = []
        kind = "real"
    done = [g for g in games if g["result"]]
    return {"version": ver, "kind": kind, "games": games, "n": len(done), "playing": len(games) - len(done),
            "need": GAMES_PER_VERSION, "ok": len(done) >= GAMES_PER_VERSION,
            "wins": sum(g["result"] == "win" for g in done), "losses": sum(g["result"] == "loss" for g in done),
            "compared": compared}


_MEMO = {}            # run -> (stamp, data, flags): what every route of the page and the API answers from
_LOCKS = {}           # run -> its lock: requests arriving together wait for one working-out, never start their own
_LOCK = __import__("threading").Lock()


def stamp(run):
    """What a run's views are worked out from, as (path, mtime, size): its files, its notes, the replay databases and the
    run lists. A view is worked out again only when one of these changed (a live game's log grows: once per change,
    however many requests come; a finished game's: never again). Before this every request worked the whole run out
    afresh, 20 s each (v1a52), and the page asks a dozen at once: 1-3 minutes a route (owner, 2026-12-10: "the web
    interface takes ten thousand hours to load")."""
    out = []
    paths = [os.path.join(ROOT, "PROGRESS.md"), os.path.join(ROOT, "docs", "spectator", (run or "-") + ".md"),
             os.path.join(ROOT, "runs", "replays.db"), os.path.join(ROOT, "runs", "replays_deep.db"),
             os.path.join(ROOT, "runs", "gates_back_sum.json")]
    # the gate tools and this file: a gate or a view changed works the run out again (the Gates card)
    paths += [os.path.join(ROOT, "tools", t) for t in ("stop_gates.py", "decision_gate.py", "issue_gates.py", "gates_back.py", "live.py")]
    # the run lists by their folders' names, not the folders' times: the decision gate rewrites runs/concept_book.json
    # on every flags call, which moved the folder's time and worked every run out again on the next request
    for top in (os.path.join(ROOT, "runs"), os.path.join(ROOT, "runs", "sim")):
        try:
            out.append((top, tuple(sorted(e.name for e in os.scandir(top) if e.is_dir()))))
        except OSError:
            pass
    for top, _dirs, files in os.walk(os.path.join(ROOT, "runs", run or "-")):
        paths += [os.path.join(top, f) for f in files if f != "live_data.pkl"]
    for q in paths:
        try:
            st = os.stat(q)
            out.append((q, st.st_mtime_ns, st.st_size))
        except OSError:
            pass
    return tuple(out)


_BUSY = {}   # runs being worked out in the background -> when it began (time.time())


def memo(run):
    """(data, flags) of a run, worked out once per change of its inputs (stamp()); kept in memory and, for the next
    start of the server, in runs/<run>/overview/live_data.pkl beside the run's other overview output.
    A run already worked out whose files changed (a live game: every second) answers at once with what it had, and is
    worked out again in the background, one at a time: g8v8b at 6:00 (a 63 MB log) took 70 s, every poll began it
    again, and the page waited forever and never played (owner, 2026-12-10: "live replay loads 10 hours and doesnt even
    play").
    A run never worked out (no copy in memory or on disk) is begun in the background too, and answers at once with
    `building` and the seconds since it began: v1a77 at 40:00 (a 31 MB log) took 142 s, and the page stood blank that
    long (owner, 2026-12-19: "the website response is complete garbage" / "10 hours wait")."""
    run = run or ((runs() + sims()) or [None])[0]
    got = _MEMO.get(run)
    if not got:  # a server just started: the copy kept on disk answers first, however old, and is refreshed below
        import pickle
        try:
            with open(os.path.join(ROOT, "runs", run or "-", "overview", "live_data.pkl"), "rb") as fh:
                got = _MEMO[run] = pickle.load(fh)
        except (OSError, EOFError, pickle.UnpicklingError, AttributeError, ValueError):
            got = None
    if got and got[0] == stamp(run):
        return got[1], got[2]
    with _LOCK:
        start = run not in _BUSY
        if start:
            _BUSY[run] = time.time()
        began = _BUSY[run]
    if start:
        def again():
            try:
                _memo(run)
            finally:
                with _LOCK:
                    _BUSY.pop(run, None)
        __import__("threading").Thread(target=again, daemon=True).start()
    if got:
        return got[1], got[2]
    return {"run": run, "building": "working out %s for the first time: %.0f s so far (the page asks again)"
            % (run, time.time() - began)}, []


def _memo(run):
    import pickle
    with _LOCK:
        lk = _LOCKS.setdefault(run, __import__("threading").Lock())
    with lk:
        st = stamp(run)
        got = _MEMO.get(run)
        if got and got[0] == st:
            return got[1], got[2]
        kept = os.path.join(ROOT, "runs", run or "-", "overview", "live_data.pkl")
        try:
            with open(kept, "rb") as fh:
                got = pickle.load(fh)
        except (OSError, EOFError, pickle.UnpicklingError, AttributeError, ValueError):
            got = None
        if not (got and got[0] == st):
            d = _data(run)
            # the views first, with the gates as last judged, and only then the gates: judging them is two thirds of a
            # build (v1a77 at 50:00: ~100 s of ~150 s), and the charts waited on it (owner, 2026-12-19: "10 hours wait")
            was = _MEMO.get(run) or got
            d["gates"] = dict((was[1].get("gates") or {}) if was else {}, judging=True)
            _MEMO[run] = (st, d, flags(d))
            d = dict(d, gates=gate_view(run))
            got = (st, d, flags(d))
            if run and os.path.isdir(os.path.join(ROOT, "runs", run)):
                try:
                    os.makedirs(os.path.dirname(kept), exist_ok=True)
                    with open(kept + ".tmp", "wb") as fh:
                        pickle.dump(got, fh, protocol=pickle.HIGHEST_PROTOCOL)
                    os.replace(kept + ".tmp", kept)
                except OSError:
                    pass
        _MEMO[run] = got
        return got[1], got[2]


def data(run, wait=False):
    """A run's data. The page asks without waiting (`building` while a first build runs in the background); a tool on the
    command line waits for it (`wait`): stances.py and issues.py on a run never worked out read only {building, run}
    and fell over (sim/ha_0, 2026-12-21: KeyError 'stances')."""
    return _memo(run)[0] if wait else memo(run)[0]


def _data(run):
    names = runs() + sims()
    run = run or (names[0] if names else None)
    if run and run not in names:  # an older run asked for by name stays in the list
        names.append(run)
    log = os.path.join(ROOT, "runs", run or "-", "g00", "infolog.txt")
    if not run or not os.path.exists(log):
        return {"run": run, "runs": names, "maps": {r: mapname(r) for r in names}, "outcomes": {r: outcome(r) for r in names}, "status": "no log", "pts": [], "units": []}
    with open(log, encoding="utf-8", errors="replace") as fh:
        text = fh.read()
    cfg = os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config")
    teams = setup(run)
    sd = sides(teams)
    of = {t: k for k, v in sd.items() for t in v["teams"]}
    per = {}  # frame -> team -> its stats (the infolog and live_series hold the same line: kept once)

    def put(f, team, v):
        if f % STEP == 0:
            per.setdefault(f, {})[team] = v

    for m in STAT.finditer(text):
        put(*side(m))
    ser = os.path.join(cfg, "live_series.txt")
    if os.path.exists(ser):
        with open(ser, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                m = SER.match(line)
                if m:
                    put(*side(m))
    n_anv = sum(1 for v in teams.values() if (v.get("ai") or "").lower().startswith("anarv"))
    statsrc = fallback(run, per, teams, n_anv)
    # each side's stats summed over its teams, at the frames every team of the side reported; a stat summed only where
    # every team of the side has it (a team without it leaves the side's value unknown, shown "-", never 0)
    pts = {}
    for f, tv in per.items():
        p = {"t": f / 30}
        for k, v in sd.items():
            got = [tv[t] for t in v["teams"] if t in tv]
            if got and len(got) == len(v["teams"]):
                keys = set(got[0]).intersection(*got[1:])
                p[k] = {x: sum(g[x] for g in got) for x in keys}
        pts[f] = p
    if coverage(run, pts, sd):
        statsrc.update({k: "unit history x weapon defs" for k in ("cov", "cov_u", "cov_t")})
        for r in REACH:
            k = "cov_" + r
            if any(k in v for p in pts.values() for v in p.values() if isinstance(v, dict)):
                statsrc[k] = sensors(run)[1]
            elif r in WATER and not has_water(run):
                statsrc[k] = "none: no water on this map"
            else:
                statsrc[k] = "none: its ranges are logged by games from 2026-12-08 on; none has run yet"
    # the army's guess of the enemy's army metal, from its estimate note: only when one Anarva plays (the lines of
    # several AIs in one log don't say whose they are)
    for b in ([] if n_anv > 1 else re.finditer(r"f=(\d+)[^\n]*?\[inc=[^\]\n]*?budget=(\d+)", text)):
        f = int(b.group(1)) // STEP * STEP
        if f in pts:
            pts[f]["guess"] = int(b.group(2))
    rows = [p for _, p in sorted(pts.items()) if "us" in p and "them" in p]
    # the game ends when a team's last commander dies; the blast that follows destroys all that team had and is no
    # fight (owner, 2026-12-01: "endgame stats are broken because everything explodes when you kill commander"). The
    # harness logs `decided` at that moment (rs227 on); before that, a side wiped to nothing marks the blast
    dec = re.search(r"\[HARNESS\] decided f=(\d+)", text)
    if dec:
        rows = [p for p in rows if p["t"] * 30 <= int(dec.group(1))]
    else:
        while len(rows) > 1 and any(rows[-1][k]["army"] + rows[-1][k]["static"] == 0 for k in ("us", "them")):
            rows.pop()
    derive(rows)
    totals = []  # each team's last line up to the end of the rows: its totals for the page's table
    end = rows[-1]["t"] * 30 if rows else None
    for t in sorted(of):
        fs = [f for f in per if t in per[f] and (end is None or f <= end)]
        if fs:
            totals.append({"team": t, "side": of[t], "ai": teams.get(t, {}).get("ai") or "player",
                           "faction": teams.get(t, {}).get("side", ""), "t": max(fs) / 30, **per[max(fs)][t]})
    units, uframe = [], 0
    un = os.path.join(cfg, "live_units.txt")
    if os.path.exists(un):
        with open(un, encoding="utf-8", errors="replace") as fh:
            lines = fh.read().splitlines()
        if lines and lines[0].strip().isdigit():
            uframe = int(lines[0])
            for ln in lines[1:]:
                c = ln.split("\t")
                if len(c) == 8:
                    units.append([int(c[0]), c[1], hum(c[1], c[2]), int(c[3]), int(c[4]), int(c[5]), int(c[6]), int(c[7])])
    starts = {int(t): (int(x), int(z)) for t, x, z in re.findall(r"\[HARNESS\] start team=(\d+) x=(\d+) z=(\d+)", text)}
    if of:  # Gaia and any team outside the two sides
        starts = {t: v for t, v in starts.items() if t in of}
    checks = re.findall(r"\[ANV-CHECK\] (t=\d+m[^\n]*)", text)[-5:]
    army = [re.sub(r"^.*?\[ANV-ARMY\] ", "", x)[:240] for x in re.findall(r"\[ANV-ARMY\][^\n]*", text)[-8:]]
    head = ""
    sw = os.path.join(ROOT, "runs", run + ".swing.txt")
    if os.path.exists(sw):
        with open(sw, encoding="utf-8", errors="replace") as fh:
            sl = fh.read().splitlines()
        # the result first, then where we first fell behind on both; older files said "SWING (played on)" and "no swing
        # stop", which read as a stop that never happened (owner, 2026-12-01: "why does the web interface say swinged?")
        res = [l.strip() for l in sl if l.startswith(("RESULT:", "no swing stop", "CRASH"))]
        fell = [l.strip() for l in sl if l.startswith(("Below the players", "Stopped, below", "Behind on both", "Stopped, behind", "SWING"))]
        fell = [re.sub(r"^SWING at", "Stopped, behind on both at", re.sub(r"^SWING \(played on\) at", "Behind on both from", l)) for l in fell]
        res = [re.sub(r"^no swing stop: (\S+)(.*?)\(winners=([^)]*)\).*", r"RESULT: \1\2(winners=\3)", l) for l in res]
        head = " | ".join(res[:1] + fell[:1])
    dec = decisions(text, cfg)
    age = time.time() - os.path.getmtime(log)
    status = "finished" if ("RESULT" in text or head) else ("live" if age < 60 else "silent")
    # the result the moment the game ends, from the harness's own line in the infolog (swing.txt holds it only once
    # swing.py's post-game tools are done): win or loss, with the time the last commander died (owner, 2026-12-01: "win/
    # loss should be visible on the web interface if either occur"). Team 0 is ours, as everywhere on this page
    result = None
    rm = re.search(r"\[HARNESS\] RESULT (winners=([\d,]*)|stopped|timeout)", text)
    if rm:
        fin = re.findall(r"\[HARNESS\] (?:decided|final) f=(\d+)", text)
        when = f" {int(fin[0]) // 1800}:{int(fin[0]) // 30 % 60:02d}" if fin else ""
        if rm.group(2) is not None:
            won = [x for x in rm.group(2).split(",") if x]
            mine = str(teams.get(0, {}).get("ally", 0))
            result = ("WIN" if mine in won else ("DRAW" if not won else "LOSS")) + when
        else:
            result = rm.group(1).upper() + when
        status = result
    return {"run": run, "runs": names, "status": status, "result": result, "notes": notes(run), "swing": head, "pts": rows, "totals": totals, "statsrc": statsrc, "checks": checks, "army": army,
            "units": units, "uframe": uframe, "starts": starts, "sides": sd, "of": of, "anarvas": n_anv, "hasmap": mapfile(run) is not None, "tiers": tiers(run, sd), "dmg": damage(run), "wtiers": winner_tiers(mapname(run)), "topics": topics(run), "stances": stances(run, text, dec["names"]), "tape": tape(run), "issues": issue_view(run, text, rows, result, sd),
            "map": mapname(run), "maps": {r: mapname(r) for r in names}, "outcomes": {r: outcome(r) for r in names},
            "version": version(run), **dec}


_TL = {}


def techdefs():
    """Each unit def's tech level and whether it is a lab, from runs/replays_deep.db unitdefs (BAR's techlevel)."""
    if not _TL:
        deep = os.path.join(ROOT, "runs", "replays_deep.db")
        if os.path.exists(deep):
            import sqlite3
            db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
            for n, tl, fac, st in db.execute("SELECT name, tl, factory, static FROM unitdefs"):
                _TL[n] = (int(tl or 1), bool(fac), bool(st))
            db.close()
        _TL.setdefault("", (1, False, False))
    return _TL


def tiers(run, sd):
    """Each side's tier advancement (owner, 2026-12-08: "make a chart on tier advancement (t2, t3) and first unit popped of
    that type (same chart)"): the game second its first lab of tech 2 and of tech 3 stood finished, and its first finished
    mobile unit of that tech, from the unit history (every 5 s, so to within 5 s) x the defs' tech level. Returns
    {side: [[tier, "lab" or "unit", seconds, unit name], ...]} in time order; a step not reached is absent."""
    hp = os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config", "live_units_hist.txt")
    stamp = os.path.getmtime(hp) if os.path.exists(hp) else None
    was = _FB.get((run, "tiers"))
    if was and (was[0] == stamp or (stamp and time.time() - stamp < 60)):
        return was[1]
    H, T = history(run), techdefs()
    side = {t: k for k, v in sd.items() for t in v["teams"]}
    kt = [(side.get(k[0]), *T.get(k[1], (1, False, False)), k[1]) for k in H["kinds"]]
    first = {}
    for f, snap in zip(H["frames"], H["snaps"]):
        for k, _x, _z, _hp, built in snap:
            sk, tl, fac, static, name = kt[k]
            if not sk or tl < 2 or built < 100:
                continue
            step = "lab" if fac else ("unit" if not static else None)
            if step and (sk, tl, step) not in first:
                first[(sk, tl, step)] = (f // 30, name)
    got = {sk: sorted([[tl, step, t, name] for (s, tl, step), (t, name) in first.items() if s == sk], key=lambda r: r[2])
           for sk in sd}
    if H["src"]:
        _FB[(run, "tiers")] = (stamp, got)
    return got


_GN = {}


def hum(code, human):
    """A unit's in-game name. A game played in memory writes the def's code where the harness writes the in-game name
    (the tapes answer `UnitDef_getHumanName` empty), so its rows are named from the newest real game's live_names.txt:
    the names are the game's, the same in every run (owner, 2026-12-09: "memory run units dont have proper naming")."""
    if human and human != code:
        return human
    # looked for again only when a run folder came or went (the runs folder's time), never per row: per row it globbed
    # every run for each of a memory run's ~10^5 history rows and the server stopped answering
    stamp = os.path.getmtime(os.path.join(ROOT, "runs"))
    if _GN.get("stamp") != stamp:
        got = sorted(glob.glob(os.path.join(ROOT, "runs", "*", "g00", "LuaUI", "Config", "live_names.txt")), key=os.path.getmtime)
        names = {}
        if got:
            with open(got[-1], encoding="utf-8", errors="replace") as fh:
                for ln in fh:
                    c = ln.rstrip(chr(10)).split(chr(9))
                    if len(c) >= 2:
                        names[c[0]] = c[1]
        _GN.update(stamp=stamp, names=names)
    return _GN["names"].get(code, human or code)


def damage(run):
    """Damage dealt by each unit type (owner, 2026-12-09: "add a new chart: total damage per unit type" / "barchart"),
    from `live_dmg_hist.txt` (the harness widget's `UnitDamaged`, or the memory world's hits: every 5 s, each team's
    running totals per shooter def). Returns the rows that changed from one block to the next, [t, team, name, human
    name, hp, metal], so the totals at any moment are each (team, name)'s last row up to it (`/api/view/dmg?at=m:ss`).
    hp is the health taken off (no overkill); metal is that hp in the hit unit's metal (hp x its metal / its health), as
    the page's damage stats count it. A shooter the engine did not name is "-"."""
    hp = os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config", "live_dmg_hist.txt")
    if not os.path.exists(hp):
        return []
    stamp = os.path.getmtime(hp)
    was = _FB.get((run, "dmg"))
    if was and was[0] == stamp:
        return was[1]
    out, last, f = [], {}, None
    with open(hp, encoding="utf-8", errors="replace") as fh:
        for ln in fh:
            c = ln.rstrip(chr(10)).split(chr(9))
            if len(c) == 1 and c[0].strip().isdigit():
                f = int(c[0])
            elif len(c) == 5 and f is not None:
                try:
                    k, v = (int(c[0]), c[1]), (float(c[3]), float(c[4]))
                except ValueError:
                    continue
                if last.get(k) != v:
                    last[k] = v
                    out.append([f / 30, k[0], c[1], hum(c[1], c[2]), round(v[0]), round(v[1], 1)])
    _FB[(run, "dmg")] = (stamp, out)
    return out


_WT = {}


def winner_tiers(mapn):
    """The same steps for the players who won 1v1 on this map (runs/replays.db built: each unit at its finish, with its
    tech level), all 1v1 winners when the map has none: [[replay id, player, game seconds, [[tier, step, seconds,
    unit], ...]], ...]
    and which set it is. The yardstick for ours, never BARb's (CLAUDE.md)."""
    if mapn in _WT:
        return _WT[mapn]
    db_p = os.path.join(ROOT, "runs", "replays.db")
    out, which = [], ""
    if os.path.exists(db_p):
        import sqlite3
        db = sqlite3.connect(f"file:{db_p}?mode=ro", uri=True)
        q = ("SELECT r.id, t.team, t.name, r.minutes FROM replays r JOIN teams t ON t.replay_id = r.id "
             "WHERE r.file LIKE '1v1/%' AND t.won = 1")
        rows = db.execute(q + " AND r.map = ?", (mapn,)).fetchall() if mapn else []
        which = f"the {len(rows)} 1v1 winners on {mapn}"
        if not rows:
            rows = db.execute(q).fetchall()
            which = f"all {len(rows)} 1v1 winners (none on {mapn or 'this map'})"
        for rid, team, name, mins in rows:
            first = {}
            for f, unit, tl, fac, static in db.execute(
                    "SELECT frame, unit, tl, fac, static FROM built WHERE replay_id = ? AND team = ? AND tl >= 2 "
                    "ORDER BY frame", (rid, team)):
                step = "lab" if fac else ("unit" if not static else None)
                if step and (tl, step) not in first:
                    first[(tl, step)] = (f // 30, unit)
            out.append([rid, name, round((mins or 0) * 60), sorted([[tl, s, t, u] for (tl, s), (t, u) in first.items()], key=lambda r: r[2])])
        db.close()
    _WT[mapn] = (out, which)
    return _WT[mapn]


_WB = {}


def winner_built(mapn):
    """Every unit the same-map 1v1 winners finished (all 1v1 winners when the map has none), as
    [(player, game seconds, [(seconds, unit), ...]), ...] and which set it is; read once per map."""
    if mapn not in _WB:
        rows, which = [], ""
        db_p = os.path.join(ROOT, "runs", "replays.db")
        if os.path.exists(db_p):
            import sqlite3
            db = sqlite3.connect(f"file:{db_p}?mode=ro", uri=True)
            q = ("SELECT r.id, t.team, t.name, r.minutes FROM replays r JOIN teams t ON t.replay_id = r.id "
                 "WHERE r.file LIKE '1v1/%' AND t.won = 1")
            ws = db.execute(q + " AND r.map = ?", (mapn,)).fetchall() if mapn else []
            which = f"the {len(ws)} 1v1 winners on {mapn}"
            if not ws:
                ws = db.execute(q).fetchall()
                which = f"all {len(ws)} 1v1 winners"
            for rid, team, name, mins in ws:
                b = [(f // 30, u) for f, u in db.execute(
                    "SELECT frame, unit FROM built WHERE replay_id = ? AND team = ? ORDER BY frame", (rid, team))]
                rows.append((name, round((mins or 0) * 60), b))
            db.close()
        _WB[mapn] = (rows, which)
    return _WB[mapn]


_MV = {}
_IM = {}


def movetypes():
    """Each unit def's move type (hover3, tank3, bot2...), from runs/replays_deep.db movedefs; read once."""
    if not _MV:
        deep = os.path.join(ROOT, "runs", "replays_deep.db")
        if os.path.exists(deep):
            import sqlite3
            db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
            _MV.update(db.execute("SELECT unit, movedef FROM movedefs").fetchall())
            db.close()
        _MV.setdefault("", "")
    return _MV


def issue_measures(run, text, rows, result, sd):
    """What the run shown says on each ask of the issues opened by hand (docs/issues_manual.json; owner, 2026-12-08:
    "transfer a visualisation of them to the web interface? you are ignoring everything otherwise or regressing"): per
    measure key, {"v": what this game did, "ok": True/False/None (None: no verdict from one game)}. Our side only (team 0's
    `[ANV] built`); the same-map winners where the database has the same fact. Kept per infolog size."""
    key = (run, len(text))
    if key in _IM:
        return _IM[key]
    T, MV = techdefs(), movetypes()
    names = {}
    for p in [os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config", "live_names.txt")] + sorted(
            glob.glob(os.path.join(ROOT, "runs", "*", "g00", "LuaUI", "Config", "live_names.txt")), key=os.path.getmtime)[-1:]:
        if os.path.exists(p):
            for ln in open(p, encoding="utf-8", errors="replace"):
                c = ln.rstrip("\n").split("\t")
                if len(c) >= 2:
                    names.setdefault(c[0], c[1])
    built = [(int(t), u) for u, t in re.findall(r"\[ANV\] built (\S+) t=(\d+)s", text)]
    mm = lambda s: f"{s // 60}:{s % 60:02d}"  # noqa: E731
    first = lambda f: next(((t, u) for t, u in built if f(u)), None)  # noqa: E731
    count = lambda f: sum(1 for _, u in built if f(u))  # noqa: E731
    is_lab = lambda u: T.get(u, (1, False, False))[1]  # noqa: E731
    is_mex = lambda u: "mex" in u or "moho" in u  # noqa: E731
    # the defs' own facts where the deep capture has them: radar reach, a scout (fast, cheap, unarmed or near so)...
    import sqlite3
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    ud = {}
    if os.path.exists(deep):
        db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
        for n, radar, air, static, armed, speed, cost, fac, builder, rng, sight in db.execute(
                "SELECT name, radar, air, static, armed, speed, cost_m, factory, builder, range, sight FROM unitdefs"):
            ud[n] = dict(radar=radar or 0, air=air, static=static, armed=armed, speed=speed or 0, cost=cost or 0,
                         fac=fac, builder=builder, range=rng or 0, sight=sight or 0)
        db.close()
    d = lambda u: ud.get(u, {})  # noqa: E731
    out = {}
    # extractor upgrades: tech 2 extractors built
    t2m = [(t, u) for t, u in built if is_mex(u) and T.get(u, (1,))[0] >= 2]
    out["t2_mex"] = {"v": f"{len(t2m)} built" + (f", first at {mm(t2m[0][0])}" if t2m else " (none all game)"),
                     "ok": bool(t2m)}
    tl = [x for x in tiers(run, sd).get("us", []) if x[1] == "lab"]
    out["t2_lab"] = {"v": (f"T2 lab at {mm(tl[0][2])}" if tl else "no T2 lab") +
                     (f"; T3 lab at {mm(tl[1][2])}" if len(tl) > 1 else ""), "ok": None if tl else False}
    # hovercraft where the map has no water: the platform (its in-game name) or a unit moving as a hover
    # a hover move type is `hover`/`hhover`; the Platypus's `ahover2` is the amphibious bots' and was counted as one (v1a18)
    hov = [u for _, u in built if re.match(r"h*hover", MV.get(u) or "") or "Hovercraft" in names.get(u, "")]
    dry = not has_water(run)
    out["hover_dry"] = {"v": (f"{len(hov)} hovercraft builds" if hov else "none") + (" on a map without water" if dry else " (the map has water)"),
                        "ok": (not hov) if dry else None}
    labs = [u for _, u in built if is_lab(u)]
    same = sorted({u for u in labs if labs.count(u) > 1})
    out["dup_labs"] = {"v": f"{len(labs)} labs" + (f", the same twice: {', '.join(same)}" if same else ", none twice"),
                       "ok": not same}
    out["labs"] = {"v": ", ".join(f"{u} at {mm(t)}" for t, u in built if is_lab(u)) or "no lab", "ok": None}
    out["result"] = {"v": result or "not over", "ok": (result or "").startswith("WIN") if result else None}
    lab0 = first(is_lab)
    pre = [u for t, u in built if lab0 and t <= lab0[0] and not is_lab(u)]
    en = [u for u in pre if any(k in u for k in ("solar", "wind", "win", "tide")) and not is_mex(u)]
    out["energy_before_lab"] = {"v": f"{len(en)} energy, {sum(map(is_mex, pre))} extractors before the lab" +
                                (f" ({mm(lab0[0])})" if lab0 else " (no lab)"), "ok": None}
    m1 = sum(1 for t, u in built if is_mex(u) and t <= 60)
    out["mex_first_min"] = {"v": f"{m1} extractors in the first minute", "ok": None}
    mexn = {k: sum(1 for t, u in built if is_mex(u) and t <= k * 60) for k in (4, 8)}
    out["mex_count"] = {"v": f"{mexn[4]} extractors by 4:00, {mexn[8]} by 8:00 (built, losses not taken off)", "ok": None}
    # constructor turrets against one per +5 metal income (#125's practical ratio, shown as his yardstick)
    peak = max((r["us"].get("minc") or 0 for r in rows if isinstance(r.get("us"), dict)), default=0)
    nano = count(lambda u: d(u).get("static") and d(u).get("builder") and not d(u).get("fac"))
    out["nano_per_inc"] = {"v": f"{nano} constructor turrets; peak metal income {peak:.1f} (one per +5: {peak / 5:.0f})",
                           "ok": nano >= int(peak / 5) if peak else None}
    tw = [u for _, u in built if d(u).get("static") and d(u).get("armed") and not d(u).get("air")]
    out["towers"] = {"v": f"{len(tw)} towers" + (f", first at {mm(first(lambda u: u in tw)[0])}" if tw else ""), "ok": None}
    rad = first(lambda u: d(u).get("static") and d(u).get("radar", 0) > 0 and not d(u).get("fac"))
    out["radar_first"] = {"v": f"first radar at {mm(rad[0])}" if rad else "no radar", "ok": None}
    # a scout: mobile, sees at least three times as far as it shoots and at least as far as a Flea (600): Fleas, Rovers,
    # Blinks, radar vehicles, AWACS; not a Pawn (sight 429, range 180), a transport or a jammer
    sc = [(t, u) for t, u in built if d(u) and not d(u).get("static") and not d(u).get("builder")
          and d(u)["sight"] >= max(3 * d(u)["range"], 600)]
    air = [(t, u) for t, u in sc if d(u).get("air")]
    out["scouts"] = {"v": (f"{len(sc)} scouts, first {sc[0][1]} at {mm(sc[0][0])}" if sc else "no scout") +
                     f"; {len(air)} by air", "ok": bool(sc)}
    juno = count(lambda u: "juno" in u)
    seis = count(lambda u: "seismic" in names.get(u, "").lower())
    aa = count(lambda u: bool(d(u).get("static") and d(u).get("armed")) and ("AA" in names.get(u, "") or "Anti-Air" in names.get(u, "")))
    out["counter_intel"] = {"v": f"Junos {juno}, seismic detectors {seis}, AA buildings {aa}", "ok": None}
    last = rows[-1]["us"] if rows and isinstance(rows[-1].get("us"), dict) else {}
    cs = [r["us"].get("cov_sight") for r in rows if isinstance(r.get("us"), dict) and r["us"].get("cov_sight") is not None]
    out["cov_sight"] = {"v": (f"sight covers {sum(cs) / len(cs):.1f}% of the map on average, {last.get('cov_sight', 0):.1f}% at the end"
                              if cs else "sight coverage not recorded"), "ok": None}
    # against the same-map winners where they built the same thing: each winner's first one (or "none in their m:ss
    # game"), and the verdict: ours no later than the latest winner who did, none at all when every winner built one
    ws, which = winner_built(mapname(run))
    is_t2mex = lambda u: is_mex(u) and T.get(u, (1,))[0] >= 2  # noqa: E731
    is_radar = lambda u: bool(d(u).get("static") and d(u).get("radar", 0) > 0 and not d(u).get("fac"))  # noqa: E731
    is_scout = lambda u: bool(d(u) and not d(u).get("static") and not d(u).get("builder")  # noqa: E731
                              and d(u)["sight"] >= max(3 * d(u)["range"], 600))
    is_t2lab = lambda u: is_lab(u) and T.get(u, (1,))[0] >= 2  # noqa: E731
    for k, f in (("t2_mex", is_t2mex), ("radar_first", is_radar), ("scouts", is_scout), ("t2_lab", is_t2lab)):
        if not ws or k not in out:
            continue
        theirs = [next((t for t, u in b if f(u)), None) for _, _, b in ws]
        txt = ", ".join(mm(t) if t is not None else f"none in {mm(g)}" for t, (_, g, _) in zip(theirs, ws))
        out[k]["v"] += f"; {which}: {txt}"
        did = [t for t in theirs if t is not None]
        ours = next((t for t, u in built if f(u)), None)
        if did:
            out[k]["ok"] = ours is not None and ours <= max(did)
    _IM.clear()
    _IM[key] = out
    return out


def issue_view(run, text, rows, result, sd):
    """The issues opened by hand (docs/issues_manual.json), each ask with its measure on this run filled in: the
    status is the measure's verdict where one game gives one, else the ask's own status."""
    p = os.path.join(ROOT, "docs", "issues_manual.json")
    if not os.path.exists(p):
        return []
    with open(p, encoding="utf-8") as fh:
        doc = json.load(fh)
    try:
        M = issue_measures(run, text, rows, result, sd)
    except Exception as e:  # a measure that fails says so on the page, the rest still shows
        M = {"_error": {"v": f"measures failed: {e}", "ok": None}}
    out = []
    for i in doc.get("issues", []):
        asks = []
        for a in i.get("asks", []):
            m = M.get(a.get("measure") or "")
            st = a.get("status")
            if m and m["ok"] is not None:
                st = "met" if m["ok"] else "missed"
            asks.append({"ask": a["ask"], "status": st or "measured", "note": a.get("note", ""), "measure": a.get("measure"),
                         "v": m["v"] if m else None})
        out.append({k: i[k] for k in ("n", "by", "on", "title")} | {"asks": asks})
    return out


_DF = {}


def deffacts():
    """Each unit def's facts the topic charts read, from runs/replays_deep.db (unitdefs, movedefs); read once."""
    if not _DF:
        deep = os.path.join(ROOT, "runs", "replays_deep.db")
        if os.path.exists(deep):
            import sqlite3
            db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
            mv = dict(db.execute("SELECT unit, movedef FROM movedefs").fetchall())
            for n, tl, fac, st, b, a, air, radar, sight, rng, cost in db.execute(
                    "SELECT name, tl, factory, static, builder, armed, air, radar, sight, range, cost_m FROM unitdefs"):
                _DF[n] = dict(tl=int(tl or 1), fac=bool(fac), static=bool(st), builder=bool(b), armed=bool(a), air=bool(air),
                              radar=radar or 0, sight=sight or 0, range=rng or 0, cost=cost or 0, move=mv.get(n) or "")
            db.close()
        _DF.setdefault("", dict(tl=1, fac=False, static=False, builder=False, armed=False, air=False, radar=0, sight=0,
                                range=0, cost=0, move=""))
    return _DF


def _is_mex(n):
    return "mex" in n or "moho" in n


# What the issues opened by hand talk about, as a measure of the units a side has standing at a moment (finished, alive):
# (key, issues, title, what it shows, unit, f(defs standing, facts, map spots) -> value or None). Owner, 2026-12-08:
# "visualise what the manually opened tickets TALK ABOUT" / "UPGRADED MEX % FOR EXAMPLE". Shown for us, the opponent
# and each same-map 1v1 winner (CLAUDE.md: the yardstick is the players, BARb only the opponent).
def _share(num, den):
    return round(100 * num / den, 1) if den else None


TOPICS = (
    ("mex_up", "#145", "Extractors upgraded", "share of standing metal extractors that are tech 2 (a moho makes about 4x)", "%",
     lambda u, F, s: _share(sum(1 for n in u if _is_mex(n) and F.get(n, F[""])["tl"] >= 2), sum(1 for n in u if _is_mex(n)))),
    ("mex_held", "#125 #145", "Metal spots held", "standing extractors as a share of the map's metal spots", "%",
     lambda u, F, s: _share(sum(1 for n in u if _is_mex(n)), s) if s else sum(1 for n in u if _is_mex(n))),
    ("army_t2", "#145", "Army at tech 2+", "share of the standing army's metal (armed, mobile, not builders) in tech 2 or 3 units", "%",
     lambda u, F, s: _share(sum(F[n]["cost"] for n in u if n in F and F[n]["armed"] and not F[n]["static"] and not F[n]["builder"] and F[n]["tl"] >= 2),
                            sum(F[n]["cost"] for n in u if n in F and F[n]["armed"] and not F[n]["static"] and not F[n]["builder"]))),
    ("nano", "#125", "Constructor turrets", "standing constructor turrets (his production area: about one per +5 metal income)", "",
     lambda u, F, s: sum(1 for n in u if n in F and F[n]["static"] and F[n]["builder"] and not F[n]["fac"])),
    ("towers", "#125", "Defences", "standing armed buildings (light laser turrets against leaks, anti-air...)", "",
     lambda u, F, s: sum(1 for n in u if n in F and F[n]["static"] and F[n]["armed"])),
    ("scouts", "#48", "Scouts", "standing units that see at least three times as far as they shoot and 600 or more (Flea, Rover, Blink, radar vehicles, AWACS)", "",
     lambda u, F, s: sum(1 for n in u if n in F and not F[n]["static"] and not F[n]["builder"] and F[n]["sight"] >= max(3 * F[n]["range"], 600))),
    ("radars", "#48", "Radars", "standing radar buildings: the early warning", "",
     lambda u, F, s: sum(1 for n in u if n in F and F[n]["static"] and F[n]["radar"] > 0 and not F[n]["fac"])),
    ("cintel", "#48", "Counter-intelligence", "standing Junos and seismic detectors", "",
     lambda u, F, s: sum(1 for n in u if "juno" in n or n in ("armsd", "corsd", "legsd"))),
    ("hover", "#145", "Hovercraft", "standing hovercraft and hovercraft platforms (Comet Catcher has no water)", "",
     lambda u, F, s: sum(1 for n in u if n in F and (re.match(r"h*hover", F[n]["move"] or "") or n in ("armhp", "corhp", "leghp", "armfhp", "corfhp")))),
)
_TP = {}
_TPW = {}


def winner_topics(mapn):
    """The topic series of each same-map 1v1 winner whose game is in the deep capture (d_unit: each unit's finish and
    death), every 10 game seconds, with the map's metal spots (d_spot) and the share of the map in its sight (d_vision);
    read once per map."""
    if mapn in _TPW:
        return _TPW[mapn]
    F = deffacts()
    out, spots = [], 0
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    ws, which = winner_built(mapn)
    db_p = os.path.join(ROOT, "runs", "replays.db")
    if os.path.exists(deep) and os.path.exists(db_p):
        import sqlite3
        r = sqlite3.connect(f"file:{db_p}?mode=ro", uri=True)
        q = ("SELECT r.id, t.team, t.name, r.minutes FROM replays r JOIN teams t ON t.replay_id = r.id "
             "WHERE r.file LIKE '1v1/%' AND t.won = 1 AND r.map = ?")
        rows = r.execute(q, (mapn,)).fetchall() if mapn else []
        r.close()
        db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
        for rid, team, name, mins in rows:
            us = db.execute("SELECT def, done_f, died_f FROM d_unit WHERE replay_id = ? AND team = ? AND done_f IS NOT NULL",
                            (rid, team)).fetchall()
            if not us:
                continue
            sp = db.execute("SELECT COUNT(*) FROM d_spot WHERE replay_id = ?", (rid,)).fetchone()[0]
            spots = spots or sp
            # to the game's end, not past it: at the close every unit is marked dead
            end = int((mins or 0) * 1800) or max(f for _, f, _ in us)
            # and before the loser's units are all removed when they give up (one sample, 10 s, earlier)
            lost = db.execute("SELECT MAX(died_f) FROM d_unit WHERE replay_id = ? AND team != ?", (rid, team)).fetchone()[0]
            if lost:
                end = min(end, lost - 300)
            ser = {k: [] for k, *_ in TOPICS}
            for f in range(0, end, 300):
                alive = [n for n, a, d in us if a <= f and (d is None or d > f)]
                for k, _, _, _, _, fn in TOPICS:
                    v = fn(alive, F, sp)
                    if v is not None:
                        ser[k].append([f // 30, v])
            # the share of the map its team saw: d_vision's grid, one character per cell, non-zero where in sight
            ally = None
            vis = []
            for f, al, grid in db.execute("SELECT f, ally, grid FROM d_vision WHERE replay_id = ? ORDER BY f", (rid,)):
                vis.append((f, al, grid))
            if vis:
                allies = sorted({al for _, al, _ in vis})
                ally = allies[team] if team < len(allies) else allies[0]
                ser["sight"] = [[f // 30, _share(sum(1 for c in g if c not in "0 "), len(g.strip()))] for f, al, g in vis if al == ally and f < end]
            out.append([name, end // 30, ser])
        db.close()
    _TPW[mapn] = (out, spots, which)
    return _TPW[mapn]


def topics(run):
    """The topic series for us (team 0) and the opponent (every other team) from the run's unit history (every 5 game
    seconds; finished units only), next to the winners'. Kept per history stamp: a finished game's is worked out once."""
    H = history(run)
    key = (run, len(H["frames"]), H["frames"][-1] if H["frames"] else 0)
    if key in _TP:
        return _TP[key]
    F = deffacts()
    W, spots, which = winner_topics(mapname(run))
    kinds = H["kinds"]
    ser = {"us": {k: [] for k, *_ in TOPICS}, "them": {k: [] for k, *_ in TOPICS}}
    for f, snap in zip(H["frames"], H["snaps"]):
        side = {"us": [], "them": []}
        for k, _x, _z, _hp, b in snap:
            if b >= 100:
                side["us" if kinds[k][0] == 0 else "them"].append(kinds[k][1])
        for s, alive in side.items():
            for k, _, _, _, _, fn in TOPICS:
                v = fn(alive, F, spots)
                if v is not None:
                    ser[s][k].append([f // 30, v])
    out = {"defs": [[k, iss, t, sub, unit] for k, iss, t, sub, unit, _ in TOPICS] +
           [["sight", "#48", "Map in sight", "share of the map inside our sight (the harness's coverage; the winners' from their team's vision grid)", "%"]],
           "us": ser["us"], "them": ser["them"], "winners": W, "which": which, "spots": spots, "src": H["src"]}
    _TP.clear()
    _TP[key] = out
    return out


_TP = {}
# the engine's AI event topics (Recoil's AISEvents.h, core-rs/src/ffi/events.rs)
EV_NAMES = {1: "init", 2: "release", 3: "update", 4: "message", 5: "created", 6: "finished", 7: "idle", 8: "move failed",
            9: "damaged", 10: "destroyed", 11: "given", 12: "captured", 13: "enemy in sight", 14: "enemy out of sight",
            15: "enemy on radar", 16: "enemy off radar", 17: "enemy damaged", 18: "enemy destroyed", 19: "weapon fired",
            20: "player command", 21: "seismic ping", 22: "order done", 23: "load", 24: "save", 25: "enemy created",
            26: "enemy finished", 27: "lua message"}


def cmd_names():
    """The engine's command topics by number, read once from the bindings (core-rs/src/ffi): `T cmd <topic> ...` lines."""
    if "cmd" not in _TP:
        names = {}
        try:
            with open(os.path.join(ROOT, 'core-rs/src/ffi/commands.rs'), encoding="utf-8") as fh:
                for m in re.finditer(r"pub const COMMAND_(\w+): c_int = (\d+);", fh.read()):
                    names.setdefault(int(m.group(2)), m.group(1).replace("UNIT_", "").replace("_", " ").lower())
        except OSError:
            pass
        _TP["cmd"] = names
    return _TP["cmd"]


def tape(run, bin_s=10):
    """The decision tape (runs/<run>/g00/tape_0.txt, core-rs/src/tape.rs) per `bin_s` game seconds: the engine's calls by
    callback group and the time it spent answering them (`T`), the answers that changed (`K`), the questions asked for
    the first time (`D`), and the events by kind (`E`). Parsed once per file, cached by its size and time.

    {bin, groups, events, rows: [[t, calls, ms, changed, new, {group: calls}, {event: n}]], top: [[callback, calls, ms]],
     updates, size}"""
    path = os.path.join(ROOT, "runs", run, "g00", "tape_0.txt")
    try:
        st = os.stat(path)
    except OSError:
        return None
    key = (st.st_size, st.st_mtime)
    if _TP.get(run, (None,))[0] == key:
        return _TP[run][1]
    rows, top, f, updates, died = {}, {}, -1, 0, []
    step = 30 * bin_s

    def row(fr):
        b = max(0, fr) // step
        r = rows.get(b)
        if r is None:
            r = rows[b] = [b * bin_s, 0, 0.0, 0, 0, {}, {}]
        return r
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            c = line[:1]
            if c == "K":
                row(f)[3] += 1
            elif c == "T":
                parts = line.split()
                if len(parts) < 4:
                    continue
                if parts[1] == "cmd":  # a command's name is two words: `T cmd <topic> <calls> <ns>` (tape.rs)
                    if len(parts) < 5:
                        continue
                    topic = cmd_names().get(int(parts[2]), parts[2])
                    grp = "paths" if topic.startswith("path") else "orders"  # a path is a question asked as a command
                    name = topic if grp == "paths" else "order " + topic
                    calls, ns = int(parts[3]), int(parts[4])
                else:
                    name, calls, ns = parts[1], int(parts[2]), int(parts[3])
                    grp = name.split("_")[0]
                r = row(f)
                r[1] += calls
                r[2] += ns / 1e6
                r[5][grp] = r[5].get(grp, 0) + calls
                t = top.setdefault(name, [0, 0.0])
                t[0] += calls
                t[1] += ns / 1e6
            elif c == "D":
                row(f)[4] += 1
            elif c == "E":
                parts = line.split()
                if len(parts) > 1:
                    ev = EV_NAMES.get(int(parts[1]), parts[1])
                    if ev == "destroyed" and len(parts) > 2:  # `E 10 <unit> <attacker>` (tape.rs): one of ours lost
                        died.append([max(0, f) / 30, int(parts[2])])
                    if ev != "update":
                        r = row(f)[6]
                        r[ev] = r.get(ev, 0) + 1
            elif c == "F":
                try:
                    f = int(line[2:])
                except ValueError:
                    continue
                updates += 1
    R = [rows[b] for b in sorted(rows)]
    for r in R:
        r[2] = round(r[2], 2)
    gsum, esum = {}, {}
    for r in R:
        for k, v in r[5].items():
            gsum[k] = gsum.get(k, 0) + v
        for k, v in r[6].items():
            esum[k] = esum.get(k, 0) + v
    out = {"bin": bin_s, "groups": sorted(gsum, key=lambda k: -gsum[k]), "events": sorted(esum, key=lambda k: -esum[k]),
           "rows": R, "top": sorted(([k, v[0], round(v[1], 1)] for k, v in top.items()), key=lambda r: -r[2])[:25],
           "updates": updates, "size": st.st_size, "died": died}
    _TP[run] = (key, out)
    return out


_ST = {}


def stances(run, text, unames=None):
    """What each part of the AI was set to do, over the game (owner, 2026-12-08: "ALSO VISUALISE THE DEFENSE/OFFENSE
    STANCE YOU DO FOR THE ARMY AND EVERYTHING ELSE"), from its own log lines; kept per infolog size:
    army [t, stance, n, our strength, their strength as reckoned, of it unseen, x, z, their army metal as reckoned
    (`budget=`), of it out of sight (`unknown_m=`), 1 when the decision changed stance or target, 0 when kept] (`[ANV-ARMY]`; strength is sqrt(dps x hp), not metal); raids [t sent, t over, n, of, x, z, target,
    how it ended] (`[ANV-RAIDP]`); hunts [t, def, n] (`[ANV-HUNT]`); com [t, what, detail] (`[ANV-SAFE]` armcom,
    `[ANV-RESCUE]` to, `[ANV-CLOAK]`); flee [t, def] (builders' `[ANV-SAFE]` leave); posts [t, on] (`[ANV-POST]`);
    econ [t, what is short] (`[ANV-DECIDE]`); squads [t, lead, n, x, z, act, to x, to z, target or None, why]
    (`[ANV-STANCE]`, each attack the army sets out on, `brain/army.rs`)."""
    # every unit by its in-game name (owner, 2026-12-08: "use fucking real unit names not \"corak\""): Grunt, not corak
    hn = lambda d: (unames or {}).get(d, d)  # noqa: E731
    key = (run, len(text))
    if key in _ST:
        return _ST[key]
    num = lambda s, k: float(m.group(1)) if (m := re.search(rf"\b{k}=(-?[\d.]+)", s)) else None  # noqa: E731
    army = []
    for m in re.finditer(r"\[ANV-ARMY\] f=(\d+) (\w+)( kept)? \((-?\d+),(-?\d+)\) n=(\d+)([^\n]*)", text):
        r = m.group(7)
        army.append([int(m.group(1)) // 30, m.group(2), int(m.group(6)), num(r, "ours"), num(r, "enemy"), num(r, "unseen"),
                     int(m.group(4)), int(m.group(5)), num(r, "budget"), num(r, "unknown_m"), 0 if m.group(3) else 1])
    raids, open_ = [], None
    for m in re.finditer(r"\[ANV-RAIDP\] f=(\d+) (sent|end|killed)([^\n]*)", text):
        t, what, r = int(m.group(1)) // 30, m.group(2), m.group(3)
        if what == "sent":
            s = re.search(r"n=(\d+) of (\d+) to \((-?\d+),(-?\d+)\) v=\S+ (\S+)", r)
            if s:
                if open_:
                    raids.append(open_ + [t, "sent again"])
                open_ = [t, int(s.group(1)), int(s.group(2)), int(s.group(3)), int(s.group(4)), hn(s.group(5))]
        elif open_:
            why = r.split(": ", 1)[1].strip() if ": " in r else what
            raids.append(open_ + [t, why])
            open_ = None
    if open_:
        raids.append(open_ + [None, "still out"])
    raids = [[r[0], r[6], r[1], r[2], r[3], r[4], r[5], r[7]] for r in raids]
    hunts = [[int(f) // 30, hn(d), int(n)] for f, d, n in re.findall(r"\[ANV-HUNT\] f=(\d+) (\S+) #\d+ at \([^)]*\) n=(\d+)", text)]
    com = []
    for m in re.finditer(r"\[ANV-SAFE\] f=(\d+) armcom #\d+ (leave|hold|fight)( over)?([^\n]*)", text):
        if not m.group(3):
            com.append([int(m.group(1)) // 30, m.group(2), f"hp {num(m.group(4), 'hp') or 0:.0f}, taking {num(m.group(4), 'dps_in') or 0:.0f}/s"])
    for f, x, z, what in re.findall(r"\[ANV-RESCUE\] f=(\d+) armcom #\d+ at \([^)]*\) to \((-?\d+),(-?\d+)\)[^\[]*\[save=(\S+)", text):
        com.append([int(f) // 30, "rescue", f"to save {hn(what.split('@')[0])}"])
    # the `off` line carries no name: the commander's id is read from its `on` lines
    com_ids = set(re.findall(r"\[ANV-CLOAK\] f=\d+ armcom #(\d+) on", text))
    for f, u, onoff, why in re.findall(r"\[ANV-CLOAK\] f=(\d+) (?:\S+ )?#(\d+) (on|off)([^\n]*)", text):
        if u in com_ids:
            com.append([int(f) // 30, "cloak " + onoff, (re.search(r"near=\S+", why) or [""])[0] if onoff == "off" else ""])
    com.sort(key=lambda c: c[0])
    flee = [[int(f) // 30, hn(d)] for f, d in re.findall(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ leave", text) if d != "armcom" and "com" not in d]
    # builders kept at their job under fire: the walk out would not get them clear (`t_go` past `t_die`) or would cost more
    # work than they are worth (owner, 2026-12-08: "a walking builder is a dead investment")
    stay = [[int(f) // 30, hn(d), int(u)] for f, d, u in re.findall(r"\[ANV-SAFE\] f=(\d+) (\S+) #(\d+) stay at", text)]
    posts = [[int(f) // 30, on] for f, on in re.findall(r"\[ANV-POST\] f=(\d+) #\d+ (?:at|kept)[^\n]*? on=(\w+)", text)]
    econ = []
    for f, what in re.findall(r"\[ANV-DECIDE\] f=(\d+) u=\d+ ([a-z ]*?) short", text):
        t = int(f) // 30
        if not econ or econ[-1][1] != what:  # a change of what is short, not every builder asking
            econ.append([t, what])
    # the decision tree as taken: every decision line as [t, part, branch, leaf] (indices into `names`), so the page draws
    # the circuit part -> branch -> outcome with each link as wide as the times it was taken up to the cursor
    names, ix, tree = [], {}, []

    def edge(f, part, branch, leaf):
        ids = []
        for n in (part, branch, leaf):
            if n not in ix:
                ix[n] = len(names)
                names.append(n)
            ids.append(ix[n])
        tree.append([int(f) // 30] + ids)

    for f, u, role in re.findall(r"\[ANV-FAC\] f=(\d+) execute (\S+) (\w+)", text):
        edge(f, "Lab", role, hn(u))
    for m in re.finditer(r"\[ANV-ARMY\] f=(\d+) (\w+)( kept)?", text):
        edge(m.group(1), "Army", "kept" if m.group(3) else "chose again", m.group(2))
    for f, what, r in re.findall(r"\[ANV-RAIDP\] f=(\d+) (\w+)([^\n]*)", text):
        why = r.split(": ", 1)[1].strip() if what in ("end", "killed") and ": " in r else ""
        if what == "sent":
            why = "at " + (hn(m.group(1)) if (m := re.search(r" v=\S+ (\S+)", r)) else "?")
        edge(f, "Raid planner", {"none": "no party", "sent": "party sent"}.get(what, "party over"),
             (why or what) if what != "none" else "nothing worth the loss")
    for f, kind in re.findall(r"\[ANV-PICK\] f=(\d+)[^|\n]*\| (\w+):", text):
        edge(f, "Builders", "picked", kind)
    for f, how, r in re.findall(r"\[ANV-PLAN\] f=(\d+) u=\d+ (\w+)([^\n]*)", text):
        why = re.match(r":\s*([a-z' ]+?)(?:\s+(?:since|where|\(|at|weighed|of|is)|[,:(]|$)", r)
        edge(f, "Builders' plan", {"next": "went on", "back": "went on", "weighed": "weighed again",
                                    "replanned": "weighed again", "skips": "weighed again"}.get(how, how),
             (why.group(1).strip() if how == "stale" and why else how))
    for f, what in re.findall(r"\[ANV-DECIDE\] f=(\d+) u=\d+ ([a-z ]*?) short", text):
        edge(f, "Economy", "short of", what)
    for t, what, _ in com:
        edge(t * 30, "Commander", "rescue" if what == "rescue" else "cloak" if what.startswith("cloak") else "safety", what)
    for f, d in re.findall(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ leave", text):
        if "com" not in d:
            edge(f, "Builders", "safety", "retreat")
    for f, what in re.findall(r"\[ANV-POST\] f=(\d+) #\d+ (\w+)", text):
        edge(f, "Guard posts", "held" if what in ("at", "kept") else "changed", what)
    for f in re.findall(r"\[ANV-SKIP\] f=(\d+)", text):
        edge(f, "Guard posts", "not taken", "skipped")
    for f, d in re.findall(r"\[ANV-HUNT\] f=(\d+) (\S+)", text):
        edge(f, "Army", "hunt", "hunt " + hn(d))
    tree.sort(key=lambda e: e[0])
    # the units the guard posts hold against the body, each look: the posts' members (`[ANV-POST] ... kept ... n=` and the
    # new posts' `at ... n= of`) summed per frame, the body the `[ANV-ARMY]` line's `n=` that frame (v1a18 24:30, f=37327:
    # posts took 17 of 49 units in one look, the body 9, the Cortex tier-2 push took the base)
    body = {int(f): int(n) for f, n in re.findall(r"\[ANV-ARMY\] f=(\d+) \S+ \([^)]*\) n=(\d+)", text)}
    held = {}
    for f, n in re.findall(r"\[ANV-POST\] f=(\d+) #\d+ (?:kept|at) \([^)]*\) n=(\d+)", text):
        held[int(f)] = held.get(int(f), 0) + int(n)
    post_hold = [[f // 30, n, body[f]] for f, n in sorted(held.items()) if f in body]
    squads = [[int(m.group(1)) // 30, int(m.group(2)), int(m.group(3)), int(m.group(4)), int(m.group(5)), m.group(6),
               int(m.group(7)), int(m.group(8)), int(m.group(9)) if m.group(9) else None, m.group(10).strip()[:160]]
              for m in re.finditer(r"\[ANV-STANCE\] f=(\d+) squad=#(\d+) n=(\d+) at=\((-?\d+),(-?\d+)\) (\w+) "
                                   r"to=\((-?\d+),(-?\d+)\)(?: #(\d+))?([^\n]*)", text)]
    out = {"army": army, "raids": raids, "hunts": hunts, "com": com, "flee": flee, "stay": stay, "posts": posts, "econ": econ,
           "names": names, "tree": tree, "post_hold": post_hold, "squads": squads}
    _ST.clear()
    _ST[key] = out
    return out


HIST = {}  # run -> (stamp, history): a long game's history is read once, not on every replay request


def history(run):
    """Every unit snapshot of the game, for the page's replay (owner, 2026-12-02: "add a replay option ... to replay all
    values in time"). From the harness's live_units_hist.txt (every 5 game seconds, games after 2026-12-02); an older
    game falls back to its deep capture (`tools/game_view.py capture`, every 5 s of its d_pos); neither: no units.
    Compact: each kind once (`kinds`: team, name, human name, flags as the widget writes them), each snapshot's rows
    as [kind, x, z, hp%, built%]."""
    cfg = os.path.join(ROOT, "runs", run or "-", "g00", "LuaUI", "Config")
    hp = os.path.join(cfg, "live_units_hist.txt")
    stamp = os.path.getmtime(hp) if os.path.exists(hp) else None
    if run in HIST and HIST[run][0] == stamp and (stamp is not None or HIST[run][1]["src"]):
        return HIST[run][1]
    kinds, kid, frames, snaps = [], {}, [], []

    def kind(team, name, human, fl):
        k = (team, name)
        if k not in kid:
            kid[k] = len(kinds)
            kinds.append([team, name, hum(name, human), fl])
        return kid[k]

    src = None
    if stamp is not None:
        src = "harness"
        with open(hp, encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                c = ln.rstrip("\n").split("\t")
                if len(c) == 1 and c[0].strip().isdigit():
                    frames.append(int(c[0]))
                    snaps.append([])
                elif len(c) == 8 and snaps:
                    snaps[-1].append([kind(int(c[0]), c[1], c[2], int(c[7])), int(c[3]), int(c[4]), int(c[5]), int(c[6])])
    else:
        deep = os.path.join(ROOT, "runs", "replays_deep.db")
        if os.path.exists(deep):
            import sqlite3
            db = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
            rid = "ours-" + (run or "")
            units = {u: (d, t) for u, d, t in db.execute("SELECT u, def, team FROM d_unit WHERE replay_id=?", (rid,))}
            if units:
                src = "deep capture"
                names = decisions("", cfg)["names"]
                # the widget's flags from the defs: moves, armed, lab, builder
                fl = {n: (0 if st else 1) + (2 if a else 0) + (4 if fa else 0) + (8 if b else 0)
                      for n, st, a, fa, b in db.execute("SELECT name, static, armed, factory, builder FROM unitdefs")}
                last = None
                # the harness's own spacing (150 frames, 5 game seconds), so both sources replay alike
                for f, u, x, z, h, b in db.execute("SELECT f, u, x, z, hp, build FROM d_pos WHERE replay_id=? AND f % 150 = 0 "
                                                   "ORDER BY f", (rid,)):
                    if f != last:
                        frames.append(f)
                        snaps.append([])
                        last = f
                    d, t = units.get(u, ("?", 0))
                    snaps[-1].append([kind(t, d, names.get(d, d), fl.get(d, 0)), int(x), int(z), int(100 * (h or 0)),
                                      int(100 * (b if b is not None else 1))])
            db.close()
    out = {"src": src, "kinds": kinds, "frames": frames, "snaps": snaps}
    HIST[run] = (stamp, out)
    return out


def kv(s):
    """key=value pairs of a log line; numbers as numbers, a/b as [a, b]."""
    out = {}
    for k, v in re.findall(r"(\w+)=([^\s\[\]]+)", s):
        if k in out:
            continue
        if "/" in v and all(re.fullmatch(r"-?[\d.]+", p) for p in v.split("/")):
            out[k] = [float(p) for p in v.split("/")]
        elif re.fullmatch(r"-?[\d.]+|inf", v):
            out[k] = float(v)
        else:
            out[k] = v
    return out


# `[ANV-EUSE]`'s origins, in its order: the energy use line, then who draws it
EUSE = ("use", "com", "con", "nano", "lab", "raise", "upkeep", "conv", "rest")


def decisions(text, cfg):
    """Every decision Anarva logged, as series for the page: what it built, what each lab made, what the builders
    weighed and chose, what the army did and why, where scouts went, where units fled, how long each part thought,
    and the minute-by-minute check."""
    names = {}
    p = os.path.join(cfg, "live_names.txt")
    if not os.path.exists(p):
        # a game played in memory writes no names: the unit names are the game's, the same in every run's list
        got = sorted(glob.glob(os.path.join(ROOT, "runs", "*", "g00", "LuaUI", "Config", "live_names.txt")), key=os.path.getmtime)
        p = got[-1] if got else p
    if os.path.exists(p):
        with open(p, encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                c = ln.rstrip("\n").split("\t")
                if len(c) >= 2:
                    names[c[0]] = c[1]
    built = [[int(t), u] for u, t in re.findall(r"\[ANV\] built (\S+) t=(\d+)s", text)]
    fac = [[int(f) / 30, u, r] for f, u, r in re.findall(r"\[ANV-FAC\] f=(\d+) execute (\S+) (\w+)", text)]
    army = []
    for m in re.finditer(r"\[ANV-ARMY\] f=(\d+) (\w+)( kept)? \((-?\d+),(-?\d+)\) n=(\d+)([^\n]*)", text):
        k = kv(m.group(7))
        army.append([int(m.group(1)) / 30, m.group(2), int(m.group(4)), int(m.group(5)), int(m.group(6)),
                     k.get("ours", 0), k.get("enemy", 0), k.get("budget", 0), k.get("unseen", 0)])
    # the builders' choice: each pick line lists the options with their value; the best one is what was chosen
    picks = []
    for m in re.finditer(r"\[ANV-PICK\] f=(\d+)([^\n]*)", text):
        opts = re.findall(r"\| (\w+):(\S+?)@(-?\d+),(-?\d+) v=(-?[\d.]+)", m.group(2))
        if opts:
            best = max(opts, key=lambda o: float(o[4]))
            picks.append([int(m.group(1)) / 30, best[0], best[1], float(best[4]), len(opts)])
    scouts = [[int(f) / 30, int(x), int(z)] for f, x, z in re.findall(r"\[ANV-SCOUT\] f=(\d+) send \S+ to \((-?\d+),(-?\d+)\)", text)]
    flee = [[int(f) / 30, u, int(x), int(z)] for f, u, x, z in
            re.findall(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ leave at \((-?\d+),(-?\d+)\)", text)]
    # the builders' fights back (the commander at base, rs218 on), drawn beside the leaves
    stand = [[int(f) / 30, u, int(x), int(z), int(float(hp))] for f, u, x, z, hp in
             re.findall(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ fight at \((-?\d+),(-?\d+)\).*?hp=([\d.]+)", text)]
    think = []
    for m in re.finditer(r"\[ANV-TIME\] f=(\d+) ms per minute: ([^\n]*)", text):
        k = kv(m.group(2))
        think.append([int(m.group(1)) / 30] + [k.get(x, 0) for x in ("world", "safety", "builders", "factories", "army")])
    # the busiest part of the builders' and the army's work each game minute (`[ANV-TIME] jobs`, calls a minute): leanness
    # is a requirement (owner, 2026-12-08: "nothing is allowed to run 13k a minute"; v1a16 21:00 `tower.raid` 19,729)
    busy = []
    for m in re.finditer(r"\[ANV-TIME\] f=(\d+) jobs ms/calls: ([^\n]*)", text):
        # every part, the engine's questions (`q:`) too, as perf_check counts them; with all parts' calls summed (a nested
        # part under each name it carries: perf_check's `ALL_MAX`)
        ps = [(int(c), k, int(ms)) for k, ms, c in re.findall(r"(\S+?)=(\d+)/(\d+)", m.group(2))]
        if ps:
            c, k, ms = max(ps)
            busy.append([int(m.group(1)) / 30, k, c, ms, sum(x[0] for x in ps)])
    # queries and events a game minute (owner, 2026-12-08: "the most important chart should be queries per minute" /
    # "another chart: events per minute"): `[ANV-RATE]`; before it was logged, the offline `[ANV-ASK]` count of a sim
    rate = []
    # and the decisions (orders given) against those events: the decision gate's `rate` (owner, 2026-12-10: "1 DECISION
    # FOR EVERY 50 OBSERVATIONS"), the fifth field (None before `orders=` was logged)
    for m in re.finditer(r"\[ANV-RATE\] f=(\d+) q=(\d+) q_ms=(\d+) ev=(\d+)(?: orders=(\d+))? by=(\S*)", text):
        # each event kind as `kind:count` or, since the core times them, `kind:count/ms/ms` (v1a54): the count is read
        by = {k: int(v.split("/")[0]) for k, v in (x.split(":") for x in m.group(6).split(",") if ":" in x)}
        rate.append([int(m.group(1)) / 30, int(m.group(2)), int(m.group(3)), by,
                     int(m.group(5)) if m.group(5) else None, int(m.group(4))])
    if not rate:
        rate = [[(int(mm) + 1) * 60, int(n), 0, {}] for mm, n in re.findall(r"\[ANV-ASK\] m=(\d+) asked=(\d+)", text)]
    # the energy in use by origin, every 5 s (owner: "an energy draw chart on the web interface split by origin")
    euse = []
    for m in re.finditer(r"\[ANV-EUSE\] f=(\d+) ([^\n]*)", text):
        k = kv(m.group(2))
        euse.append([int(m.group(1)) / 30] + [k.get(x, 0) for x in EUSE])
    # the wind as the engine reports it, and whether a turbine can be built here (owner: "the wind blow chart")
    wind = [[int(f) / 30, float(w)] for f, w in re.findall(r"\[ANV-SIM\] f=(\d+) [^\n]*?\| wind now=(-?[\d.]+)", text)]
    tb = re.search(r"\| wind now=[^\n]*? turbines=(\w+)", text)
    checks = []
    for m in re.finditer(r"\[ANV-CHECK\] t=(\d+)m ([^\n]*)", text):
        k = kv(m.group(2))
        k["t"] = int(m.group(1))
        checks.append(k)
    st = re.search(r"\[ANV-START\] box=\((-?\d+),(-?\d+)\)-\((-?\d+),(-?\d+)\) cands=(\d+) \S+ best=\((-?\d+),(-?\d+)\)", text)
    th = re.search(r"\[ANV-THEIRSTART\] box centre \((-?\d+),(-?\d+)\) assumed start \((-?\d+),(-?\d+)\)", text)
    plan = {}
    if st:
        plan["box"] = [int(st.group(i)) for i in range(1, 5)]
        plan["cands"] = int(st.group(5))
        plan["best"] = [int(st.group(6)), int(st.group(7))]
    if th:
        plan["theirs"] = [int(th.group(3)), int(th.group(4))]
    # the start search's own clock, ms a part (`[ANV-START] ms start_all=209/416 ...`: ms / calls): it runs before frame 0
    sm = re.search(r"\[ANV-START\] ms ([^\n]*)", text)
    if sm:
        plan["ms"] = {k: int(v.split("/")[0]) for k, v in re.findall(r"(start_\w+)=(\d+/\d+)", sm.group(1))}
    return {"names": names, "built": built, "fac": fac, "armyd": army, "picks": picks, "scouts": scouts,
            "flee": flee, "stand": stand, "think": think, "busy": busy, "checkrows": checks, "plan": plan,
            "rate": rate, "euse": euse, "wind": wind, "turbines": tb.group(1) if tb else None}


def ground(run):
    """The map's heights from the harness (once a game): size, cell, name and the grid."""
    p = mapfile(run)
    if p is None:  # a game with no map file (one played in memory): no ground, as for a missing file
        raise FileNotFoundError(run)
    with open(p, encoding="utf-8", errors="replace") as fh:
        first = fh.readline().split(" ", 3)
        grid = [[int(float(v)) for v in ln.split()] for ln in fh if ln.strip()]
    return {"x": int(first[0]), "z": int(first[1]), "step": int(first[2]), "name": first[3].strip(), "h": grid}


_SRC = {}


def sources():
    """Each log tag -> the source files that write it (core-rs/src), so every subsystem's lines name their subsystem."""
    if _SRC:
        return _SRC
    for p in glob.glob(os.path.join(ROOT, "core-rs", "src", "**", "*.rs"), recursive=True):
        with open(p, encoding="utf-8", errors="replace") as fh:
            for tag in set(re.findall(r"\[(ANV-[A-Z0-9-]+)\]", fh.read())):
                _SRC.setdefault(tag, []).append(os.path.relpath(p, os.path.join(ROOT, "core-rs", "src")).replace("\\", "/"))
    return _SRC


def overview(run):
    """Everything done on a run: every subsystem's log (each [ANV-*] tag: who writes it, how many lines, per minute), the
    harness's own lines, and every tool's output kept by tools/overview.py and swing.py (owner, 2026-12-01: "all work done
    on a replay should be in that page as an overview, every subsystem logged, every tool used")."""
    base = os.path.join(ROOT, "runs", run or "-")
    log = os.path.join(base, "g00", "infolog.txt")
    tags = {}
    if os.path.exists(log):
        with open(log, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                m = re.search(r"\[(ANV-[A-Z0-9-]+)\]", line) or re.search(r"\[(HARNESS[A-Z0-9-]*)\]", line)
                if not m:
                    continue
                f = re.search(r"\bf=(\d+)", line)
                e = tags.setdefault(m.group(1), {"n": 0, "per_min": {}})
                e["n"] += 1
                if f:
                    mi = int(f.group(1)) // (30 * 60)
                    e["per_min"][mi] = e["per_min"].get(mi, 0) + 1
    src = sources()
    for t in src:  # a subsystem that wrote nothing this game is shown too: silence is a finding
        tags.setdefault(t, {"n": 0, "per_min": {}})
    subs = [{"tag": t, "n": e["n"], "src": sorted(src.get(t, []), key=lambda f: (not f.startswith("brain/"), f)),
             "per_min": e["per_min"]} for t, e in tags.items()]
    subs.sort(key=lambda x: (x["src"][:1] or ["~"], -x["n"]))
    tools = []
    idx = os.path.join(base, "overview", "index.json")
    if os.path.exists(idx):
        with open(idx, encoding="utf-8") as fh:
            for e in json.load(fh):
                p = os.path.join(base, "overview", e["name"] + ".txt")
                if os.path.exists(p):
                    with open(p, encoding="utf-8", errors="replace") as tf:
                        e["text"] = tf.read()
                tools.append(e)
    # outputs the game's own run leaves (swing.py's post-game), when overview.py hasn't rerun that tool
    have = {e["name"] for e in tools}
    extra = [("swing", "the swing stop: every stat sampled and our decisions before the stop", os.path.join(ROOT, "runs", run + ".swing.txt")),
             ("results", "the game's result as the harness recorded it", os.path.join(base, "results.json")),
             ("check_game", "the checklist (written by swing.py after the game)", os.path.join(base, "check_game.txt")),
             ("blind", "the blind view of our losses (written by swing.py after the game)", os.path.join(base, "blind.txt")),
             ("capture", "the deep capture's run log", os.path.join(ROOT, "runs", run + ".capture.txt"))] if run else []
    for name, what, p in extra:
        if name not in have and os.path.exists(p):
            with open(p, encoding="utf-8", errors="replace") as fh:
                tools.append({"name": name, "what": what, "cmd": os.path.relpath(p, ROOT).replace("\\", "/"), "rc": 0,
                              "at": time.strftime("%Y-%m-%d %H:%M", time.localtime(os.path.getmtime(p))), "text": fh.read()})
    return {"run": run, "subsystems": subs, "tools": tools}


def loglines(run, tag):
    """Every line of one subsystem's log."""
    log = os.path.join(ROOT, "runs", run or "-", "g00", "infolog.txt")
    if not os.path.exists(log) or not re.fullmatch(r"[A-Z0-9-]+", tag or ""):
        return {"lines": []}
    key = "[" + tag + "]"
    with open(log, encoding="utf-8", errors="replace") as fh:
        return {"lines": [ln.rstrip("\n") for ln in fh if key in ln]}


# perf_check's limits on calls a game minute (tools/perf_check.py): any one part under 390 (`PART_MAX`; owner, 2026-12-22), all
# parts together 35,000 a game minute (`ALL_MAX`; owner, 2026-12-10, 250 a second)
# +20% (the owner, 2026-12-14), then to 35,000 (owner, 2026-12-15: "move it form 18000 to 35000"). Read from there, so
# the page and the gate can't differ
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from perf_check import ALL_MAX, PART_MAX  # noqa: E402

def gate_view(run):
    """Every gate on this game and across every finished game (owner, 2026-12-11: "the gates are not represented well
    on" the page). This game is judged by `gates_back.judge`, the same as the backward run over every game: the stop
    gates (each one ends a game and refuses an install), the decision gates and the issue gates. Across games, from
    `runs/gates_back_sum.json` (written by `python -I tools/gates_back.py`): how many real and in-memory games fail each
    gate and the latest. A row per gate, failing ones first; `blind` is a record that can't judge, never a pass.
    Shown by the page's Gates card and `/api/view/gates`; its faults feed `flags()`."""
    import decision_gate
    import gates_back
    log = os.path.join(ROOT, "runs", run or "-", "g00", "infolog.txt")
    faults = gates_back.judge(log) if run and os.path.isfile(log) else []
    try:
        with open(gates_back.SUM) as fh:
            sm = __import__("json").load(fh)
    except (OSError, ValueError):
        sm = {"gates": [], "n_real": 0, "n_sim": 0, "at": 0}
    across = {(g["tool"], g["gate"]): g for g in sm["gates"]}
    keys = list(across) + [k for k in dict.fromkeys((f[0], f[1]) for f in faults) if k not in across]

    def kind(tool, gate):
        if tool == "stop":
            return "ends the game"
        if tool == "decision" and gate in decision_gate.ZERO:
            return "held at 0"
        return "ratchet" if tool == "decision" else "issue"
    # the decision gate runs the stop gates again under the same names (spill, boost, flee, duplab, comp, stall): one row
    # per gate, the stop gate's, which ends the game
    import stop_gates
    keys = [k for k in keys if not (k[0] == "decision" and k[1] in stop_gates.GATES and k[1] != "blind")]
    rows = []
    for tool, gate in keys:
        mine = [f for f in faults if (f[0], f[1]) == (tool, gate)]
        a = across.get((tool, gate), {})
        rows.append({"tool": tool, "gate": gate, "kind": kind(tool, gate),
                     "result": ("blind" if gate == "blind" else "fail") if mine else "pass",
                     "when": mine[0][2] if mine else "", "what": mine[0][3] if mine else "",
                     "evidence": mine[0][4] if mine else "", "times": len(mine),
                     "real": a.get("real", 0), "sim": a.get("sim", 0), "latest": a.get("latest", "")})
    order = {"fail": 0, "blind": 1, "pass": 2}
    def secs(w):   # "m:ss" to seconds; a fault with no time last
        m, _, ss = (w or "").partition(":")
        return int(m) * 60 + int(ss) if m.isdigit() and ss.isdigit() else 1 << 30
    # failing first, the game-ending ones first, each in the order the game met them; the rest by how often they fail
    rows.sort(key=lambda r: (order[r["result"]], r["kind"] != "ends the game", secs(r["when"]), -(r["real"] + r["sim"])))
    return {"rows": rows, "faults": faults, "n_real": sm.get("n_real", 0), "n_sim": sm.get("n_sim", 0),
            "across_at": sm.get("at", 0)}


def flags(D):
    """What is wrong in this game, read off the page's own views (owner, 2026-12-08: "everything that is displayed on the web
    interface should be available through some api so you can read it because obviously you need guidance"). Each flag:
    {part, what, evidence, when}; measured against the harness truth (what we thought the enemy had) or the same-map 1v1
    winners (topics), never BARb. Read by `/api/flags`, the page's "What is wrong" card and `tools/stances.py`."""
    out = []
    S, P = D.get("stances") or {}, D.get("pts") or []

    def mm(t):
        return f"{int(t) // 60}:{int(t) % 60:02d}"

    truth = [(p["t"], p["them"]["army"], (p.get("us") or {}).get("army")) for p in P
             if p.get("them") and p["them"].get("army") is not None]

    def at(t):
        best = (None, None)
        for tt, v, u in truth:
            if tt <= t:
                best = (v, u)
        return best

    # nothing repaired while build power stood unused: the Comet Catcher 1v1 winners repair their towers, Solars and
    # constructors (ea25036b's commander, 18a2046b's Construction Vehicles in the fight at 11-12:00; runs/replays_deep.db
    # `d_cmd` REPAIR); v1a22 repaired 0 hp with 63% of its build power unused (`repair_pick`, econ.rs)
    for tt in D.get("totals") or []:
        if tt.get("side") == "us" and tt.get("bp_s") and tt.get("rep_hp") is not None:
            used = (tt.get("bp_used_s") or 0) / tt["bp_s"]
            if tt["rep_hp"] <= 0 and used < 1 and (tt.get("lost_n") or 0) > 0:
                out.append({"part": "builders", "what": "repaired nothing while build power stood unused",
                            "evidence": f"rep_hp=0, build power used {used:.0%}, {tt.get('lost_n', 0):.0f} units lost",
                            "when": mm(tt.get("t") or 0)})
    # the start search's wall clock before frame 0: a tool setting, one second (v1a23 0.9 s; v1a24 25.3 s, `start_route`
    # 25,343 ms, both model commanders routed over the whole map; 30cee78 bounded the route, 187 ms in memory)
    ms = ((D.get("plan") or {}).get("ms") or {})
    # (`start_all` holds the others)
    if ms.get("start_all", 0) > 1000:
        parts = {k: v for k, v in ms.items() if k != "start_all"}
        top = max(parts, key=parts.get) if parts else "start_all"
        out.append({"part": "start", "what": "the start search ran over a second before frame 0",
                    "evidence": f"{ms['start_all'] / 1000:.1f} s in all, {top} {ms.get(top, 0)} ms", "when": "0:00"})
    A = S.get("army") or []
    # the army held back while it was the larger army (metal, from the harness), and what it reckoned they had
    held, lead, first, ratios = 0, [], None, []
    for i, a in enumerate(A):
        dt = (A[i + 1][0] if i + 1 < len(A) else a[0] + 5) - a[0]
        tr, us = at(a[0])
        if tr and len(a) > 8 and a[8] is not None:
            ratios.append((a[0], a[8] / tr, a[8], tr))
        if tr is not None and us and us > tr and a[1] in ("defend", "retreat"):
            held += dt
            first = first if first is not None else a[0]
            lead.append(us / max(1, tr))
    if held >= 60:
        out.append({"part": "army", "what": f"held home ({mm(held)}) while the larger army",
                    "evidence": f"our army metal over theirs by up to {max(lead):.1f}x while on defend/retreat", "when": mm(first)})
    if ratios:
        hi = [r for r in ratios if r[1] >= 1.5]
        lo = [r for r in ratios if r[1] <= 1 / 1.5]
        for part, what, rs in (("army", "reckoned their army larger than it was", hi),
                               ("army", "reckoned their army smaller than it was", lo)):
            if rs:
                worst = max(rs, key=lambda r: abs(math.log(max(r[1], 1e-6))))
                out.append({"part": part, "what": what,
                            "evidence": f"reckoned metal (budget=) off the truth by 1.5x or more on {len(rs)} of {len(ratios)} "
                                        f"looks; worst {worst[2]:.0f} against {worst[3]:.0f} at {mm(worst[0])}",
                            "when": mm(rs[0][0])})
    # stance thrash: the army decided anew (stance or target, a line not `kept`) on a third of its looks or more in a
    # minute, each stance held under three looks: less than its order takes to form up and walk. v1a17 12:00-20:00, 23-32
    # changes a minute between defend, intercept and retreat while the base fell; v1a16 (won), at most 13 a minute
    per = {}
    for a in A[1:]:
        m = int(a[0]) // 60
        looks, ch = per.get(m, (0, 0))
        per[m] = (looks + 1, ch + (a[10] if len(a) > 10 else 0))
    thrash = sorted(m for m, (looks, ch) in per.items() if looks >= 3 and 3 * ch >= looks)
    if thrash:
        w = max(thrash, key=lambda m: per[m][1])
        out.append({"part": "army", "what": f"stance or target changed on a third of its looks or more in {len(thrash)} minute(s)",
                    "evidence": f"worst {mm(w * 60)}: {per[w][1]} changes in {per[w][0]} looks; minutes "
                                + ", ".join(mm(m * 60) for m in thrash[:8]),
                    "when": mm(thrash[0] * 60)})
    # the most lost in one minute (harness lost_m: every unit of ours destroyed, the army's net metal hides it while the
    # lab replaces it: v1a14 11:00-12:00 lost 2697 metal and 34 units while the army's metal fell 720)
    L = [(p["t"], p["us"].get("lost"), p["us"].get("lost_n"), p["us"].get("army")) for p in P
         if p.get("us") and p["us"].get("lost") is not None]
    worst = None
    for i, (t0, l0, n0, a0) in enumerate(L):
        for t1, l1, n1, a1 in L[i + 1:]:
            if t1 - t0 > 60:
                break
            if worst is None or l1 - l0 > worst[0]:
                worst = (l1 - l0, t0, t1, (n1 or 0) - (n0 or 0), a0)
    if worst and worst[4] and worst[0] >= 0.5 * worst[4]:
        st = [a for a in A if a[0] <= worst[1]]
        where = f" while {st[-1][1]} at ({st[-1][6]},{st[-1][7]})" if st else ""
        out.append({"part": "army", "what": f"lost {worst[0]:.0f} metal of units and buildings ({worst[3]:.0f}) in {worst[2] - worst[1]:.0f} s",
                    "evidence": f"{worst[0] / worst[4]:.1f}x the army's {worst[4]:.0f} metal at the start{where}",
                    "when": mm(worst[1])})
    # the raid planner
    R = S.get("raids") or []
    if R:
        beaten = [r for r in R if "beaten" in (r[7] or "")]
        share = sum(r[2] / max(1, r[3]) for r in R) / len(R)
        out.append({"part": "raids", "what": f"{len(beaten)} of {len(R)} parties beaten where they stood",
                    "evidence": f"a party is on average {100 * share:.0f}% of the army", "when": mm(R[0][0])})
    # flapping: the same unit told to leave over and over
    F = S.get("flee") or []
    if F:
        mins = max(1, (F[-1][0] - F[0][0]) / 60)
        st = S.get("stay") or []
        out.append({"part": "builders", "what": f"{len(F)} retreat orders ({len(F) / mins:.0f} a minute), {len(st)} kept at work",
                    "evidence": "builders leave and come back instead of working; see Builders fled "
                                "([ANV-SAFE] leave against stay)", "when": mm(F[0][0])})
    # kept at work to die: a builder lost within a second of its last stay (v1a20: 30 of 38 builders lost; 399 of 711 stays
    # had no job, kept where they built nothing)
    st = S.get("stay") or []
    if st:
        last = {}
        for r in st:
            last[r[2]] = r
        gone = [(t, last[u]) for t, u in (D.get("tape") or {}).get("died") or [] if u in last and 0 <= t - last[u][0] <= 1]
        if gone:
            out.append({"part": "builders", "what": f"{len(gone)} builders lost within a second of being kept at work",
                        "evidence": "kept at their job under fire till dead: " + ", ".join(f"{r[1]} #{r[2]} {mm(t)}" for t, r in gone[:6])
                                    + " ([ANV-SAFE] stay, the tape's destroyed events)", "when": mm(gone[0][0])})
    # the economy
    E = S.get("econ") or []
    if E:
        end = max([p["t"] for p in P] + [E[-1][0]])
        short = sum(((E[i + 1][0] if i + 1 < len(E) else end) - e[0]) for i, e in enumerate(E) if e[1] != "nothing")
        out.append({"part": "economy", "what": f"short of something {100 * short / max(1, end - E[0][0]):.0f}% of the game",
                    "evidence": "builders' DECIDE lines", "when": mm(E[0][0])})
    # what the issues talk about, against the same-map winners at 5, 10 and 15 minutes
    T = D.get("topics") or {}
    # guard posts holding more of the army than the body (`stances.post_hold` [t, at posts, in the body]): a member is held
    # at a post only while it is worth more there than in the body, so posts that outnumber the body on a look mean that
    # rule read the body's worth low (v1a18 14:00-24:30: posts 13-39 units, the body 4-15, before the base fell)
    ph = [h for h in S.get("post_hold") or [] if h[1] > h[2]]
    if ph:
        w = max(ph, key=lambda h: h[1] - h[2])
        out.append({"part": "army", "what": f"guard posts held more units than the body on {len(ph)} look(s): "
                                            f"{w[1]} at posts against {w[2]} in the body at {mm(w[0])}",
                    "evidence": "[ANV-POST] kept/at n= summed per look against [ANV-ARMY] n=; "
                                + ", ".join(f"{mm(h[0])} {h[1]}:{h[2]}" for h in ph[:6]),
                    "when": mm(ph[0][0])})
    # a part of our work run 390 times a minute or more, or all parts over 250 a second (tools/perf_check.py's limits): a
    # breach found in a game is fixed before the next game (CLAUDE.md, "Lean and event-based")
    over = [b for b in D.get("busy") or [] if b[2] >= PART_MAX]
    if over:
        w = max(over, key=lambda b: b[2])
        out.append({"part": "leanness", "what": f"{w[1]} ran {w[2]:,} times a game minute (limit: under {PART_MAX:,})",
                    "evidence": f"{len(over)} minute(s) over: "
                                + ", ".join(f"{mm(b[0] - 60)} {b[1]} {b[2]:,}" for b in over[:6]),
                    "when": mm(w[0] - 60)})
    over = [b for b in D.get("busy") or [] if len(b) > 4 and b[4] > ALL_MAX]
    if over:
        w = max(over, key=lambda b: b[4])
        out.append({"part": "leanness", "what": f"all parts ran {w[4]:,} times a game minute (limit {ALL_MAX:,})",
                    "evidence": f"{len(over)} minute(s) over: " + ", ".join(f"{mm(b[0] - 60)} {b[4]:,}" for b in over[:6]),
                    "when": mm(w[0] - 60)})
    for key, iss, title, *_ in T.get("defs") or []:
        us = (T.get("us") or {}).get(key)
        for m in (5, 10, 15):
            t = m * 60
            ws = [w for w in T.get("winners") or [] if w[1] >= t]
            wv = []
            for w in ws:
                s = [v for tt, v in (w[2].get(key) or []) if tt <= t]
                if s:
                    wv.append(s[-1])
            ov = [v for tt, v in (us or []) if tt <= t]
            if wv and ov and ov[-1] < min(wv):
                out.append({"part": "issues " + iss, "what": f"{title} below every same-map winner",
                            "evidence": f"ours {ov[-1]:g} against {min(wv):g}-{max(wv):g}", "when": f"{m}:00"})
                break
    # a version judged on fewer than 4 games, or set against another over fewer than 4 shared seeds (owner, 2026-12-17:
    # "yes you should play one version at least 4 times, set it in stone"; od63's first seeds 0-9 read better in trade
    # and worse in results against od62)
    V = D.get("version") or {}
    if V and not V.get("ok"):
        out.append({"part": "version", "what": f"version {V.get('version')} played {V.get('n', 0)} of {V.get('need')} games: no verdict yet",
                    "evidence": V.get("why") or f"{V.get('wins', 0)} won, {V.get('losses', 0)} lost, {V.get('playing', 0)} with no result yet (playing, or ended undecided)",
                    "when": ""})
    for c in V.get("compared") or []:
        if not c["ok"]:
            out.append({"part": "version", "what": f"compared with {c['version']} over {c['n']} shared seeds, under {V.get('need')}",
                        "evidence": "seeds " + ",".join(map(str, c["seeds"])), "when": ""})
    # every gate (stop, decision, issue) on this game, judged once in gate_view: a stop gate's failure ends a game
    for tool, gate, when, what, ev in (D.get("gates") or {}).get("faults") or []:
        out.append({"part": f"{tool} gate", "gate": gate, "what": what, "evidence": ev, "when": when})
    return out


def api(path, q):
    """Everything on the page as an API, for whoever reads it without the page (the AI's developer first): `/api` lists
    it; `/api/flags` what is wrong; `/api/view/<key>` one view of `data.json` (`?at=m:ss` cuts its time rows there);
    `/api/text/<tool>` a tool's text (its kept overview output; `?fresh=1` runs a Python tool again); `/api/log/<TAG>`
    the lines of one subsystem. Every query takes `?run=`."""
    run = (q.get("run") or [""])[0] or None
    parts = [p for p in path.split("/") if p][1:]
    if not parts:
        D = data(run)
        if D.get("building"):  # a run never worked out: begun in the background (memo), asked again
            return {"run": D.get("run"), "building": D["building"]}
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import overview as ov
        r = D.get("run")
        return {"run": r, "runs": D.get("runs"), "flags": "/api/flags?run=" + str(r),
                "views": {k: ("list of %d" % len(v) if isinstance(v, list) else type(v).__name__) for k, v in D.items()},
                "view": "/api/view/<key>?run=%s[&at=m:ss]" % r,
                "text": {s[0]: s[1] for s in ov.steps(r)}, "text_url": "/api/text/<tool>?run=%s[&fresh=1]" % r,
                "log": "/api/log/<TAG>?run=%s (TAG e.g. ARMY, RAIDP)" % r,
                "tags": sorted(e["tag"] for e in overview(r)["subsystems"])}
    if parts[0] == "flags":
        D, F = memo(run)
        if D.get("building"):
            return {"run": D.get("run"), "building": D["building"]}
        return {"run": D.get("run"), "result": D.get("result"), "flags": F}
    if parts[0] == "view" and len(parts) > 1:
        D = data(run)
        if D.get("building"):
            return {"run": D.get("run"), "building": D["building"]}
        v = D  # a dotted key reaches inside a view: stances.raids, topics.us.mex_up
        for k in parts[1].split("."):
            v = v.get(k) if isinstance(v, dict) else None
        at = (q.get("at") or [""])[0]
        if at and isinstance(v, list):
            mi, _, se = at.partition(":")
            t = int(mi) * 60 + int(se or 0)
            v = [r for r in v if not (isinstance(r, (list, tuple)) and r and isinstance(r[0], (int, float)) and r[0] > t)
                 and not (isinstance(r, dict) and isinstance(r.get("t"), (int, float)) and r["t"] > t)]
        return {"run": D.get("run"), "key": parts[1], "value": v}
    if parts[0] == "text" and len(parts) > 1:
        r = run or (runs() or [None])[0]
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import overview as ov
        step = next((s for s in ov.steps(r) if s[0] == parts[1]), None)
        if not step:
            return {"error": "no such tool", "tools": [s[0] for s in ov.steps(r)]}
        kept = os.path.join(ROOT, "runs", r, "overview", parts[1] + ".txt")
        if (q.get("fresh") or [""])[0] or not os.path.exists(kept):
            if step[2][0] != sys.executable and "python" not in os.path.basename(str(step[2][0])).lower():
                return {"error": "not kept and not a Python tool; run tools/overview.py " + r}
            import subprocess
            p = subprocess.run(step[2], cwd=step[3], capture_output=True, text=True, encoding="utf-8", errors="replace",
                               timeout=600)
            return {"run": r, "tool": parts[1], "text": p.stdout + p.stderr, "fresh": True}
        with open(kept, encoding="utf-8", errors="replace") as fh:
            return {"run": r, "tool": parts[1], "text": fh.read(), "fresh": False}
    if parts[0] == "log" and len(parts) > 1:
        return loglines(run, parts[1])
    return {"error": "unknown", "see": "/api"}


def PAGE():
    """The page, read fresh each request (a file object kept open returned it once and then empty pages)."""
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as fh:
        return fh.read()


class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        run = (urllib.parse.parse_qs(u.query).get("run") or [""])[0] or None
        try:
            if u.path == "/api" or u.path.startswith("/api/"):
                out, kind = json.dumps(api(u.path, urllib.parse.parse_qs(u.query))).encode(), "application/json"
            elif u.path.endswith("map.json"):
                out, kind = json.dumps(ground(run)).encode(), "application/json"
            elif u.path.endswith("overview.json"):
                out, kind = json.dumps(overview(run)).encode(), "application/json"
            elif u.path.endswith("log.json"):
                tag = (urllib.parse.parse_qs(u.query).get("tag") or [""])[0]
                out, kind = json.dumps(loglines(run, tag)).encode(), "application/json"
            elif u.path.endswith("history.json"):
                out, kind = json.dumps(history(run or (runs() or [None])[0]), separators=(",", ":")).encode(), "application/json"
            elif u.path.endswith("data.json"):
                d, F = memo(run)
                # a run never worked out says so, and the page shows it and asks again
                out, kind = json.dumps({"error": d["building"]} if d.get("building") else dict(d, flags=F)).encode(), "application/json"
            else:
                out, kind = PAGE().encode("utf-8"), "text/html; charset=utf-8"
        except Exception as e:  # a file mid-write: the page keeps its last view and asks again
            out, kind = json.dumps({"error": repr(e)}).encode(), "application/json"
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(out)

    def log_message(self, *a):
        pass


if __name__ == "__main__":
    import sys
    # an optional port (`python -I tools/live.py 8791`): a second page beside the running one, to try a change
    port = int(sys.argv[1]) if len(sys.argv) > 1 else PORT
    http.server.ThreadingHTTPServer(("127.0.0.1", port), H).serve_forever()
