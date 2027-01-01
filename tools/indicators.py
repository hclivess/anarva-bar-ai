"""The indicators a game is judged by and the logic Anarva decides with, for the live page and its API (owner, 2027-01-01:
"can you please add all your logic and indicators you are using to the page?"). `live.py` calls `indicators()` for a run and
`logic()` for what holds for every run. Each indicator stands beside the sentence that says how it is counted; the logic is read
from the wiki's own tables (how-it-decides.md, gates.md, logs.md), so the page can't say something else than they do."""
import collections
import os
import re
import sqlite3
import statistics

WIKI = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "docs", "wiki")
CLASSES = ("fighters", "constructors", "extractors", "energy", "factories", "construction turrets", "towers", "converters", "other")
MINUTES = (3, 5, 8, 10, 15, 20, 25, 30)   # where the winners are read: REPLAYS.md's and PROGRESS.md's own minutes
STEP = 900   # a point each 30 game seconds

# key, title, how it is counted, unit, what the winners' line may be (the replays hold what was finished, not what died)
DEFS = (
    ("fight", "Metal that went into fighters", "fighters finished, as a share of the metal of everything finished (standing or lost since; reclaimed buildings are missed)", "%"),
    ("grow", "Metal that went into extractors", "extractors and their upgrades, as a share of the metal of everything finished", "%"),
    ("put", "Metal put into finished things", "what stands and what was lost, at its metal cost, the Commanders left out", ""),
    ("t2", "Fighters of tier 2 and 3", "their share of the metal that went into fighters", "%"),
    ("trade", "Killed for each metal of fighters", "metal destroyed of the other side over the metal put into fighters; the ground an army holds and what it saves are not in it", "x"),
    ("mex", "Extractors standing", "finished extractors, the upgraded ones among them", ""),
    ("moho", "Upgraded extractors standing", "Advanced Metal Extractors", ""),
    ("wind", "Wind turbines standing", "finished wind turbines", ""),
    ("nano", "Construction Turrets standing", "finished construction turrets: build power that stays at home", ""),
    ("plant2", "Advanced factories standing", "finished factories of tier 2 and 3", ""),
)


def cls(name, d):
    """The class a kind's metal is counted under, None for a Commander. `d`: its facts (live.deffacts)."""
    n = name[3:]
    if re.match(r"(arm|cor|leg)com", name):
        return None
    if d["fac"]:
        return "factories"
    if "mex" in n or "moho" in n or n == "uwmme":
        return "extractors"
    if not d["static"]:
        return "constructors" if d["builder"] else "fighters" if d["armed"] else "other"
    if "nanotc" in n:
        return "construction turrets"
    if n in ("win", "tide", "geo", "ageo", "gmm", "bhmth", "uwgeo", "uwageo") or "sol" in n or "fus" in n:
        return "energy"
    if "mkr" in n or "makr" in n or "econv" in n:
        return "converters"
    return "towers" if d["armed"] else "other"


def count(names, facts, tl):
    """Names of finished things -> [metal by class, tier 2+ fighters' metal, {count key: how many}]."""
    m, high, n = collections.Counter(), 0, collections.Counter()
    for u in names:
        d = facts.get(u)
        c = d and cls(u, d)
        if not c:
            continue
        m[c] += d["cost"]
        t = tl(u)
        if c == "fighters" and t >= 2:
            high += d["cost"]
        elif c == "extractors":
            n["mex"] += 1
            n["moho"] += t >= 2
        elif c == "construction turrets":
            n["nano"] += 1
        elif c == "factories" and t >= 2:
            n["plant2"] += 1
        elif u[3:] == "win":
            n["wind"] += 1
    return m, high, n


def values(m, high, n, killed=None):
    """One side at one moment -> {indicator: value}; one that can't be told (nothing finished yet) is left out."""
    al = sum(m.values())
    out = {"put": round(al), **{k: n[k] for k in ("mex", "moho", "wind", "nano", "plant2")}}
    if al:
        out.update(fight=round(100 * m["fighters"] / al, 1), grow=round(100 * m["extractors"] / al, 1))
    if m["fighters"]:
        out["t2"] = round(100 * high / m["fighters"], 1)
        if killed is not None:
            out["trade"] = round(killed / m["fighters"], 2)
    return out


_TL = {}


def levels(path, tech):
    """kind -> its tier: the highest the replay library saw it finished at, else the captured definitions' own (which call
    many a tier 2 kind tier 1). Read once."""
    if not _TL:
        _TL.update({n: t[0] for n, t in tech.items()})
        if os.path.exists(path):
            db = sqlite3.connect(f"file:{path.replace(os.sep, '/')}?mode=ro", uri=True, timeout=30)
            _TL.update(db.execute("SELECT unit, MAX(tl) FROM built GROUP BY unit"))
            db.close()
    return lambda n: _TL.get(n) or 1


_WON = {}


def winners(path, mapn, size, facts, tl):
    """The winning sides of players' games with `size` players a side, on this map, or on all maps where it has none, at
    MINUTES: the median of each indicator and of each class's share. What they lost since is still counted as standing there
    (the library keeps what was finished): said on the page."""
    fmt = f"{size}v{size}"
    try:
        mark = os.stat(path).st_mtime_ns
    except OSError:
        return {"which": "no replay library here", "rows": {}}
    if _WON.get((mapn, fmt), (0,))[0] == mark:
        return _WON[mapn, fmt][1]
    db = sqlite3.connect(f"file:{path.replace(os.sep, '/')}?mode=ro", uri=True, timeout=30)
    try:
        ids = db.execute("SELECT id, minutes, map FROM replays WHERE format = ? AND minutes IS NOT NULL", (fmt,)).fetchall()
        here = [r for r in ids if r[2] == mapn]
        got = collections.defaultdict(list)
        for rid, mins, _ in here or ids:
            won = {t for t, w in db.execute("SELECT team, won FROM teams WHERE replay_id = ?", (rid,)) if w}
            rows = [(f, u) for f, t, u in db.execute("SELECT frame, team, unit FROM built WHERE replay_id = ?", (rid,)) if t in won]
            for mi in MINUTES if rows else ():
                if mi <= mins:
                    got[mi].append(count([u for f, u in rows if f <= mi * 1800], facts, tl))
    finally:
        db.close()
    med = lambda v: round(statistics.median(v), 1)  # noqa: E731
    out = {}
    for mi, v in sorted(got.items()):
        each = [values(*x) for x in v]
        shares = {c: med([100 * m[c] / max(1, sum(m.values())) for m, _, _ in v]) for c in CLASSES}
        out[mi] = {"n": len(v), "share": shares, "v": {k: med([e[k] for e in each if k in e]) for k in {k for e in each for k in e}}}
    which = f"the sides that won players' {fmt} games " + (f"on {mapn}" if here else "on all maps (none on this map in our library)")
    res = {"which": which if out else f"no players' {fmt} game in our library", "rows": out}
    _WON[mapn, fmt] = (mark, res)
    return res


def told(prio, facts):
    """`[ANV-PRIO]` lines -> by 5 minutes, by class: [median worth told per metal, share of the metal asked for, share of that
    held back (on low)]. What the AI BELIEVES of each kind of work, before anything has happened."""
    v, m, low = (collections.defaultdict(lambda: collections.defaultdict(list)) for _ in range(3))
    for f, jobs in prio:
        w = int(f) // 9000
        for k, worth, ask, lo in re.findall(r"(\w+)#-?\d+=(-?[\d.]+):([\d.]+)/[\d.]+(-?)", jobs):
            c = k in facts and cls(k, facts[k])
            if c:
                v[w][c].append(float(worth))
                m[w][c].append(float(ask))
                low[w][c].append(float(ask) * (lo == "-"))
    return [[5 * w, {c: [round(statistics.median(x), 1), round(100 * sum(m[w][c]) / (sum(map(sum, m[w].values())) or 1)),
                         round(100 * sum(low[w][c]) / (sum(m[w][c]) or 1))] for c, x in v[w].items()}] for w in sorted(v)]


def indicators(hist, snap, sd, dead, facts, tl, library, mapn, prio, prices, held):
    """One run's indicators. hist: its unit history; snap(fn, frames): fn over those snapshots, each worked out once; dead:
    [t, side, code, metal] of every finished thing killed; prio, prices, held: the matches of the log lines read."""
    kinds, side = hist["kinds"], {t: k for k, v in sd.items() for t in v["teams"]}

    def look(i):
        names = {"us": [], "them": []}
        for k, _x, _z, _hp, built in hist["snaps"][i]:
            s = side.get(kinds[k][0])
            if s and built >= 100:
                names[s].append(kinds[k][1])
        return {s: count(v, facts, tl) for s, v in names.items()}
    frames, due = [], 0
    for f in hist["frames"]:
        if f >= due:
            frames.append(f)
            due = f - f % STEP + STEP
    out = {"us": {k: [] for k, *_ in DEFS}, "them": {k: [] for k, *_ in DEFS}}
    went = {"us": [], "them": []}
    dead, j = sorted(dead), 0
    lost = {s: [collections.Counter(), 0, 0] for s in went}   # by class, tier 2+ fighters, everything
    for f, got in sorted(snap(look, set(frames)).items()):
        while j < len(dead) and dead[j][0] * 30 <= f:
            _, s, u, metal = dead[j]
            c = u in facts and cls(u, facts[u])
            lost[s][2] += metal
            if c:
                lost[s][0][c] += metal
                lost[s][1] += metal * (c == "fighters" and tl(u) >= 2)
            j += 1
        for s, (m, high, n) in got.items():
            m = m + lost[s][0]
            went[s].append([f // 30, {c: round(x) for c, x in m.items()}])
            for k, x in values(m, high + lost[s][1], n, lost["them" if s == "us" else "us"][2]).items():
                out[s][k].append([f // 30, x])
    five, hold = collections.defaultdict(list), collections.Counter()
    for f, pm, use in prices:
        five[int(f) // 9000].append((float(pm), float(use)))
    for f in held:
        hold[int(f) // 1800] += 1
    size = len(sd["us"]["teams"])
    return {"defs": [list(d) for d in DEFS], "classes": list(CLASSES), **out, "went": went,
            "winners": winners(library, mapn, size, facts, tl), "told": told(prio, facts),
            "price": [[5 * w, round(100 * sum(p < 1.05 for p, _ in v) / len(v)), round(statistics.median(u for _, u in v), 1)]
                      for w, v in sorted(five.items())],
            "held": [[m, hold[m]] for m in range(max(hold, default=-1) + 1)]}


def table(path, want):
    """The rows of a wiki page's tables whose head begins with `want`: [[cell, ...], ...], `\\|` inside a cell kept as `|`;
    the section a row stands in comes last."""
    out, sec, on = [], "", False
    with open(path, encoding="utf-8") as fh:
        for ln in fh:
            ln = ln.strip()
            if ln.startswith("#"):
                sec, on = ln.lstrip("# "), False
            elif not ln.startswith("|"):
                on = False
            else:
                c = [x.strip().replace("\\|", "|") for x in re.split(r"(?<!\\)\|", ln[1:-1] if ln.endswith("|") else ln[1:])]
                if c[0] == want:
                    on = True
                elif on and not re.fullmatch(r":?-+:?", c[0]):
                    out.append(c + [sec])
    return out


def logic(wiki=WIKI):
    """Everything Anarva decides by and is judged by, as the wiki has it: each decision and how it is computed, each gate and
    what it fails on, each log line and what its fields mean."""
    at = lambda f: os.path.join(wiki, f)  # noqa: E731
    return {"decisions": [[r[0], r[1]] for r in table(at("how-it-decides.md"), "Decision")],
            "gates": [[r[0].strip("`"), r[1], r[2], r[3]] for r in table(at("gates.md"), "Gate") if len(r) >= 5],
            "logs": [[r[0].strip("`"), r[1], r[2], r[-1]] for r in table(at("logs.md"), "Tag") if len(r) >= 4]}
