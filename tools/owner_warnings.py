"""Every gameplay remark of the owner (GitHub issue 156), checked over one game's record and ranked by the metal it cost.

    python -P -X utf8 tools/owner_warnings.py <run>              the warnings, dearest first
    python -P -X utf8 tools/owner_warnings.py <run> --json       the same as rows (check, when, text, metal, points), for the page
    python -P -X utf8 tools/owner_warnings.py --coverage [file]  the open points: checked, missing a record, not about play, and
                                                                 those the table doesn't know (`gh issue view 156`, or a file)

Owner, 2026-12-29: "everything i told you in 156 can be worked into warnings". `POINTS` below gives each open point one place:
the check that answers it, the record that would be needed to check it, or that it isn't about one game's play. A point is known
by its first words, so what is added behind them later changes nothing, and a new point is told as unknown.

A check says nothing when all is well. It never judges by a number made up here: ours is set against the other side of the same
game, or against the players who won games of the same format (`runs/replays_deep.db`: a 4v4 against 4v4s, never a 1v1), or
against a fact of the game. Metal is the units' own price (`unitdefs.cost_m`) or the harness's count, never converted energy.
One loss may stand in several warnings (an extractor nobody guarded was also lost in a corner), so the figures are not to be
added up. Warnings whose cost can't be counted come last, in the order of `CHECKS`.

The runs are read from ANV_RUNS, else this tree's `runs/`, else the main tree's when this is a worktree.
"""
import bisect
import collections
import functools
import json
import math
import os
import re
import sqlite3
import statistics
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)


def runs_dir():
    """Where the games are: a worktree has no runs/ of its own"""
    own = os.path.join(ROOT, "runs")
    main = os.path.join(re.split(r"[\\/]\.claude[\\/]worktrees[\\/]", ROOT)[0], "runs")
    return os.environ.get("ANV_RUNS") or (own if os.path.exists(os.path.join(own, "replays_deep.db")) else main)


RUNS = os.environ["ANV_RUNS"] = runs_dir()   # live.py reads the variable when it is imported
sys.path.insert(0, HERE)
import fight_close  # noqa: E402
import perf_check  # noqa: E402
import watch  # noqa: E402

FPS, MIN = 30, 1800
NEAR = watch.NEAR   # near enough to help: a fighter's walk of 10-15 s
clock = watch.clock

Kind = collections.namedtuple("Kind", "m hp speed reach builder power lab armed air tier sweeps radar jams shield antinuke aa",
                              defaults=(0,) * 11)
Death = collections.namedtuple("Death", "f id ours team kind x z built by by_kind by_team")   # by_team: None where nobody is named
Warn = collections.namedtuple("Warn", "f text metal", defaults=(None,))   # metal: None where the record can't count it


class Game:
    """One game's record. Each part is read when a check first asks for it; a test puts its own in their place"""

    def __init__(self, run):
        self.run = run.replace("\\", "/").rstrip("/").split("/runs/")[-1].removeprefix("runs/")
        self.dir = os.path.join(RUNS, *self.run.split("/"), "g00")

    @functools.cached_property
    def teams(self):
        """{team: ours?}"""
        import live
        return {t: v.get("ally", 0) == 0 for t, v in live.setup(self.run).items()}

    @functools.cached_property
    def ours(self):
        return sorted(t for t, o in self.teams.items() if o)

    @functools.cached_property
    def theirs(self):
        return sorted(t for t, o in self.teams.items() if not o)

    @functools.cached_property
    def track(self):
        got = watch.track(self.run)
        if got is None:
            raise FileNotFoundError(2, "a game before v1a163", "live_track.txt")
        return got

    units = property(lambda g: g.track[0])

    @functools.cached_property
    def rows(self):
        """The recorder's D, G and R rows as they stand (`watch.track` leaves out the killer's team and who gave to whom)"""
        with open(os.path.join(self.dir, "LuaUI", "Config", "live_track.txt"), encoding="utf-8", errors="replace") as fh:
            return [ln.rstrip("\n").split("\t") for ln in fh if ln[0] in "DGR"]

    @functools.cached_property
    def fell(self):
        """{team: the frame its last Commander died}: what it owned goes with it, and that is no loss of its own"""
        last = {int(c[3]): int(c[1]) for c in self.rows if c[0] == "D" and watch.COM.match(c[4])}
        alive = {u[1] for u in self.snaps[-1] if watch.COM.match(u[2])} if self.snaps else set()
        return {t: f for t, f in last.items() if t not in alive}

    @functools.cached_property
    def deaths(self):
        """Every death, but not what blew up by itself when its player was out"""
        out = []
        for c in self.rows:
            if c[0] == "D" and len(c) == 11:
                d = Death(int(c[1]), int(c[2]), self.teams.get(int(c[3]), False), int(c[3]), c[4], int(c[5]), int(c[6]), int(c[7]),
                          c[8], c[10].lstrip("~"), int(c[9]) if c[9].isdigit() else None)
                if d.by_team is not None or watch.COM.match(d.kind) or d.f < self.fell.get(d.team, math.inf):
                    out.append(d)
        return out

    @functools.cached_property
    def kills(self):
        """The deaths the other side caused"""
        return [d for d in self.deaths if d.by_team is not None and self.teams.get(d.by_team, d.ours) != d.ours]

    @functools.cached_property
    def look(self):
        return watch.read(self.run)

    frames = property(lambda g: g.look[0])
    snaps = property(lambda g: g.look[1])
    map = property(lambda g: g.look[3])

    @functools.cached_property
    def end(self):
        return self.frames[-1] if self.frames else 0

    @functools.cached_property
    def field(self):
        first = next(s for s in self.snaps if any(u[0] for u in s) and any(not u[0] for u in s))
        coms = [[(u[4], u[5]) for u in first if u[0] == side and u[3] & watch.MOVES] for side in (True, False)]
        return watch.Field(self.look[2][0], self.look[2][1], *coms)

    @functools.cached_property
    def starts(self):
        """{team: where its Commander first stood}"""
        out = {}
        for s in self.snaps[:3]:
            for u in s:
                if watch.COM.match(u[2]):
                    out.setdefault(u[1], (u[4], u[5]))
        return out

    @functools.cached_property
    def series(self):
        """{team: [(frame, {counter: value})]}: the harness's own counters every 5 s; a store `m=994/1000` is m and m_store"""
        out = {t: [] for t in self.teams}
        with open(os.path.join(self.dir, "LuaUI", "Config", "live_series.txt"), encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                f, _, rest = ln.partition(" ")
                v = {}
                for p in rest.split():
                    k, _, x = p.partition("=")
                    a, _, b = x.partition("/")
                    try:
                        v[k] = float(a)
                        if b:
                            v[k + "_store"] = float(b)
                    except ValueError:
                        pass
                if f.isdigit() and int(v.get("team", -1)) in out:
                    out[int(v["team"])].append((int(f), v))
        return out

    TAGS = ("[HARNESS] stats", "[HARNESS] stall", "[HARNESS] idle", "[HARNESS] spent", "[HARNESS] RESULT", "[ANV-ASKING]", "[ANV-TIME] f",
            "[ANV-SEAT]", "[ANV-COVER]", "[ANV-CHAIN]", "[ANV-TAKE]", "[ANV-UNFINISHED]", "[ANV-REPEAT]", "[ANV-RAIDB]", "[ANV-CHAT]",
            "[ANV-FRAMES]", "[ANV-SCOUT]", "[ANV-STANCE]", "[ANV-SENT]", "[ANV-DEF]", "[ANV] lost")

    @functools.cached_property
    def log(self):
        """{tag: its lines} of the infolog, for the tags a check reads"""
        out, tag = {t: [] for t in self.TAGS}, re.compile("|".join(map(re.escape, self.TAGS)))
        with open(os.path.join(self.dir, "infolog.txt"), encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                m = tag.search(ln, 0, 120)
                if m:
                    out[m[0]].append(ln)
        return out

    def told(self, tag):
        """The lines of a tag every game of ours writes: none means that this game's version didn't yet, not that all was well"""
        if not self.log[tag]:
            raise ValueError(f"no {tag} line in this game's log")
        return self.log[tag]

    @functools.cached_property
    def names(self):
        """{kind: (its name in the game, sonar.. as live_names.txt has them)}"""
        out = {}
        with open(os.path.join(self.dir, "LuaUI", "Config", "live_names.txt"), encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                c = ln.rstrip("\n").split("\t")
                if len(c) > 1:
                    out[c[0]] = (c[1], [float(x) for x in c[2:]] + [0.0] * (12 - len(c)))
        return out

    @functools.cached_property
    def db(self):
        db = sqlite3.connect("file:" + os.path.join(RUNS, "replays_deep.db").replace("\\", "/") + "?mode=ro", uri=True)
        db.execute("attach ? as r", ("file:" + os.path.join(RUNS, "replays.db").replace("\\", "/") + "?mode=ro",))
        return db

    @functools.cached_property
    def kinds(self):
        out = {}
        for n, *v in self.db.execute("select name,cost_m,hp,speed,range,builder,buildpower,factory,armed,air,tl from unitdefs"):
            e = self.names.get(n, ("", [0.0] * 10))[1]   # radar sonar jammer sonar-jammer seismic sight air-sight shield anti-nuke anti-air
            out[n] = Kind(*(x or 0 for x in v), e[4], e[0], e[2], e[7], e[8], e[9])
        return out

    @functools.cached_property
    def winners(self):
        """The players who won games of this format, on this map where there are any: [(minutes, game, start, [(kind, done, gone,
        x, z)], {minute: metal income}, their Commander's mean way from its start to 10:00)]"""
        fmt = f"{len(self.ours)}v{len(self.theirs)}"
        q = ("select t.replay_id,t.team,r.minutes,r.map from r.teams t join r.replays r on r.id=t.replay_id "
             "join d_meta m on m.replay_id=t.replay_id where r.format=? and t.won=1")
        who = list(self.db.execute(q, (fmt,)))
        if not who:
            raise ValueError(f"no player winner of a {fmt} in replays_deep.db")
        who = [w for w in who if w[3] == self.map] or who
        out = []
        for rid, t, mins, _ in who:
            got = [(k, b, a or math.inf, x, z) for k, b, a, x, z in self.db.execute(
                "select def,done_f,died_f,x,z from d_unit where replay_id=? and team=? and done_f is not null", (rid, t))]
            at = self.db.execute("select x,z from d_unit where replay_id=? and team=? order by born_f limit 1", (rid, t)).fetchone()   # its Commander (d_start says 0,0 in every 4v4)
            inc = dict(self.db.execute("select minute,m_inc from r.stats where replay_id=? and team=?", (rid, t)))
            way = self.db.execute("select avg(from_start) from r.comm where replay_id=? and team=? and frame<=18000", (rid, t)).fetchone()[0]
            out.append((mins, rid, at, got, inc, way))
        return out

    # what the checks ask over and over

    def kind(self, k):
        return self.kinds.get(k, Kind(0, 0, 0, 0, 0, 0))

    def name(self, k):
        n = self.names.get(k, (k,))[0]
        return n.removeprefix("Legion ") if n.endswith(("Lab", "Plant")) else n

    def m(self, k):
        return self.kind(k).m

    def fighter(self, k, air=False):
        """An armed unit that walks (or flies, with `air`), no builder and no Commander"""
        u = self.kind(k)
        return bool(u.armed and u.speed and not u.builder and (air or not u.air))

    def constructor(self, k):
        u = self.kind(k)
        return bool(u.builder and u.speed and not watch.COM.match(k))

    def building(self, k):
        return k in self.kinds and not self.kind(k).speed

    def cost(self, ds):
        """The metal in these deaths: a frame counts as far as it was built"""
        return sum(self.m(d.kind) * d.built / 100 for d in ds)

    @functools.cached_property
    def builds(self):
        """{(team, kind, x, z) of every building: [first seen, first seen finished (inf: never), how far built at most]}"""
        out = {}
        for f, s in zip(self.frames, self.snaps):
            for u in s:
                if self.building(u[2]):
                    b = out.setdefault((u[1], u[2], u[4], u[5]), [f, math.inf, 0])
                    b[2] = max(b[2], u[7])
                    if u[7] == 100 and b[1] == math.inf:
                        b[1] = f
        return out

    @functools.cached_property
    def movers(self):
        """{(team, kind) of what moves: when its first stood finished}"""
        out = {}
        for f, s in zip(self.frames, self.snaps):
            for u in s:
                if u[7] == 100 and not self.building(u[2]):
                    out.setdefault((u[1], u[2]), f)
        return out

    def snap(self, f):
        return watch.look(self.frames, self.snaps, f)

    def standing(self, f, of, side=None):
        """{team: how many finished units of the kinds `of(kind)` it has at frame f}"""
        out = {t: 0 for t, o in self.teams.items() if side in (None, o)}
        for u in self.snap(f):
            if u[1] in out and u[7] == 100 and of(u[2]):
                out[u[1]] += 1
        return out

    def army(self, s, side):
        """The finished ground fighters of one side in the snapshot `s`, picked out once"""
        k = (id(s), side)
        if k not in self.armies:
            self.armies[k] = [u for u in s if u[0] == side and u[7] == 100 and self.fighter(u[2])]
        return self.armies[k]

    armies = functools.cached_property(lambda g: {})

    def weigh(self, us):
        return sum(self.m(u[2]) for u in us)

    def by(self, us, x, z, r=NEAR):
        return self.weigh(watch.near(us, x, z, r))

    def at(self, t, f, key):
        """A counter of team t at frame f (its last value before), 0 before the first"""
        s = self.series.get(t, ())
        i = bisect.bisect_right(s, f, key=lambda r: r[0]) - 1
        return s[i][1].get(key, 0.0) if i >= 0 else 0.0

    def side(self, ours, f, key):
        return sum(self.at(t, f, key) for t in (self.ours if ours else self.theirs))

    def won(self, f, of):
        """For each winner whose game lasted to frame f: how many finished units of `of(kind)` stood then"""
        return [sum(b <= f < a and of(k) for k, b, a, _, _ in got) for mins, _, _, got, _, _ in self.winners if mins * MIN >= f]

    def won_sides(self, f, of):
        """The same for a whole winning side"""
        out = collections.Counter()
        for mins, rid, _, got, _, _ in self.winners:
            if mins * MIN >= f:
                out[rid] += sum(b <= f < a and of(k) for k, b, a, _, _ in got)
        return list(out.values())

    def won_first(self, of, n=1):
        """When each winner had finished its n-th of `of(kind)` (inf: never)"""
        out = []
        for _, _, _, got, _, _ in self.winners:
            t = sorted(b for k, b, _, _, _ in got if of(k))
            out.append(t[n - 1] if len(t) >= n else math.inf)
        return out

    def first(self, of, n=1):
        """{team of ours: the frame its n-th of `of(kind)` stood finished}, inf when it never did"""
        out = {}
        for t in self.ours:
            f = sorted([v[1] for k, v in self.builds.items() if k[0] == t and of(k[1])] + [f for k, f in self.movers.items() if k[0] == t and of(k[1])])
            out[t] = f[n - 1] if len(f) >= n else math.inf
        return out


def low(v):
    """The lowest quarter of the winners begins above this"""
    v = sorted(v)
    return v[len(v) // 4] if v else None


def high(v):
    v = sorted(v)
    return v[3 * len(v) // 4] if v else None


def middle(v):
    return statistics.median(v) if v else None


def extractor(k):
    return "mex" in k or "moho" in k


def turret(k):
    return "nano" in k


def most(ds, key, n=1):
    """'3 Pawn, 2 Tick': the commonest of `key(d)`"""
    return ", ".join(f"{c} {k}" for k, c in collections.Counter(map(key, ds)).most_common(n))


def many(n, word):
    """'1 Juno', '2 Junos', '3 Blitzes'; Janus stays as it is"""
    return f"{n} {word if n == 1 or word.endswith('us') else word + 'es' if word.endswith(('s', 'z', 'x', 'ch')) else word + 's'}"


def num(x):
    return f"{x:,.0f}"


def place(g, x, z):
    """'the upper left corner', 'the middle': where on the screen (north up)"""
    w, h = g.look[2][0], g.look[2][1]
    a, b = ("left", "", "right")[min(2, int(3 * x / w))], ("upper", "", "lower")[min(2, int(3 * z / h))]
    return f"the {b} {a} corner" if a and b else f"the {a or b} side" if a or b else "the middle"


CHECKS = {}   # name: the check, in the order told when the metal can't be counted


def check(fn):
    CHECKS[fn.__name__] = fn
    return fn


# ---------------------------------------------------------------- losses and fights

@check
def result(g):
    """Lost, and when each of ours fell"""
    won = next((m[1].split(",") for ln in g.told("[HARNESS] RESULT") if (m := re.search(r"winners=([\d,]+)", ln))), None)
    if won and "0" not in won:
        out = ", ".join(f"player {t} {clock(g.fell[t])}" for t in g.ours if t in g.fell)
        return [Warn(g.end, f"Lost at {clock(g.end)} on {g.map}" + (f"; out: {out}" if out else ""))]


@check
def early_trade(g):
    """The first ten minutes: what they killed of ours against what we killed"""
    a, b = ([d for d in g.kills if d.f <= 10 * MIN and d.ours == side] for side in (True, False))
    if g.cost(a) > g.cost(b):
        top = collections.Counter()
        for d in a:
            top[d.by_kind] += g.cost([d])
        k, m = top.most_common(1)[0]
        return [Warn(10 * MIN, f"By 10:00 they killed {num(g.cost(a))} metal of ours and we {num(g.cost(b))} of theirs; {many(2, g.name(k))[2:]} took most "
                     f"({num(m)})", g.cost(a) - g.cost(b))]


@check
def trade(g):
    """The whole game's kills"""
    a, b = (g.cost(d for d in g.kills if d.ours == side) for side in (True, False))
    if a > b:
        return [Warn(g.end, f"Over the game they killed {num(a)} metal of ours and we {num(b)} of theirs", a - b)]


@check
def collapse(g):
    """The two minutes that cost us most beyond what they cost them, when ours were worse than theirs"""
    def worst(side):
        best, q, bal = (0.0, 0), collections.deque(), 0.0
        for d in sorted(g.kills):
            v = g.cost([d]) * (1 if d.ours == side else -1)
            q.append((d.f, v))
            bal += v
            while q[0][0] < d.f - 2 * MIN:
                bal -= q.popleft()[1]
            best = max(best, (bal, d.f))
        return best
    a, b = worst(True), worst(False)
    if a[0] > b[0]:
        return [Warn(a[1], f"Two minutes to {clock(a[1])} cost us {num(a[0])} metal more than them; their own worst two minutes "
                     f"cost them {num(b[0])}", a[0])]


def pairing(g, group):
    """{group(kind of theirs): (metal it killed of ours, metal of it we killed)}"""
    out = collections.defaultdict(lambda: [0.0, 0.0])
    for d in g.kills:
        k = group(d.by_kind if d.ours else d.kind)
        if k:
            out[k][not d.ours] += g.cost([d])
    return out


@check
def top_killer(g):
    """The kind of theirs that won most against us"""
    p = pairing(g, lambda k: k if k in g.kinds and not watch.COM.match(k) else None)
    k, (a, b) = max(p.items(), key=lambda v: v[1][0] - v[1][1], default=(None, (0, 0)))
    if a > b:
        return [Warn(g.end, f"Their {many(2, g.name(k))[2:]} killed {num(a)} metal of ours; we killed {num(b)} metal of them", a - b)]


@check
def one_unit(g):
    """One unit of theirs that killed more than any one of ours did"""
    best = {True: (0.0, None, []), False: (0.0, None, [])}
    for side in best:
        per = collections.defaultdict(list)
        for d in g.kills:
            if d.ours == side and g.fighter(d.by_kind, air=True) and d.by not in ("-", ""):
                per[d.by, d.by_kind].append(d)
        for (i, k), ds in per.items():
            best[side] = max(best[side], (g.cost(ds), k, ds), key=lambda v: v[0])
    a, k, ds = best[True]
    if a > best[False][0] and a > g.m(k):
        return [Warn(ds[0].f, f"One {g.name(k)} ({num(g.m(k))} metal) killed {len(ds)} things of ours worth {num(a)} from {clock(ds[0].f)} to "
                     f"{clock(ds[-1].f)}; the best unit of ours killed {num(best[False][0])}", a)]


@check
def bad_kind(g):
    """The kinds of ours, towers too, that die without killing: what each lost beyond what it killed"""
    lost, did, n = collections.Counter(), collections.Counter(), collections.Counter()
    for d in g.kills:
        if d.ours and g.kind(d.kind).armed and not watch.COM.match(d.kind):
            lost[d.kind] += g.cost([d])
            n[d.kind] += 1
        elif not d.ours:
            did[d.by_kind] += g.cost([d])
    return [Warn(g.end, f"{many(n[k], g.name(k))} died ({num(lost[k])} metal) and killed {num(did[k])}", lost[k] - did[k])
            for k in sorted(lost, key=lambda k: did[k] - lost[k])[:3] if lost[k] > did[k]]


@check
def t3(g):
    """Tier 3 units that beat us"""
    a, b = pairing(g, lambda k: g.kind(k).tier >= 3 or None).get(True, (0, 0))
    if a > b:
        f = next(d.f for d in g.kills if d.ours and g.kind(d.by_kind).tier >= 3)
        return [Warn(f, f"Tier 3 units killed {num(a)} metal of ours from {clock(f)} on; we killed {num(b)} metal of them", a - b)]


def company(g, ds):
    """Each death with the ground fighters' metal within NEAR of it just before: (death, its own side's, the other's, all its side's)"""
    for d in ds:
        s = g.snap(d.f - 1)
        own, foe = g.army(s, d.ours), g.army(s, not d.ours)
        yield d, g.by(own, d.x, d.z), g.by(foe, d.x, d.z), g.weigh(own)


def at_home(g, side):
    """What a side lost to the other's ground fighters on its own half"""
    return [d for d in g.kills if d.ours == side and g.fighter(d.by_kind) and (g.field.depth(d.x, d.z) < 0.5) == side]


@check
def undefended(g):
    """Buildings that fell to ground fighters with no fighter of their own side near"""
    a, b = ([d for d, own, _, _ in company(g, (d for d in at_home(g, side) if g.building(d.kind))) if not own] for side in (True, False))
    if g.cost(a) > g.cost(b):
        return [Warn(a[0].f, f"{many(len(a), 'building')} of ours, {sum(extractor(d.kind) for d in a)} of them extractors, fell with no fighter of ours within "
                     f"{NEAR} ({len(b)} of theirs did); most to {most(a, lambda d: g.name(d.by_kind))}", g.cost(a))]


@check
def outnumbered_home(g):
    """What fell on our half where fewer of ours met more of theirs, though our fighters on that half weighed more together. Held
    against the whole army, wherever it stood, until v1a237, which reads the same either way: 101,595, its fighters were at home"""
    home = lambda d, side: g.weigh([u for u in g.army(g.snap(d.f - 1), side) if (g.field.depth(u[4], u[5]) < 0.5) == side])
    a, b = ([d for d, own, foe, all_ in company(g, at_home(g, side)) if 0 < own < foe <= all_ and foe <= home(d, side)] for side in (True, False))
    if g.cost(a) > g.cost(b):
        return [Warn(a[0].f, f"{len(a)} things of ours fell on our half where our fighters near were too few, though ours on that half together outweighed those "
                     f"attackers", g.cost(a))]


@check
def stood_by(g):
    """What fell on our half with our fighters near and at least as strong"""
    a, b = ([d for d, own, foe, _ in company(g, at_home(g, side)) if g.building(d.kind) and own >= foe > 0] for side in (True, False))
    if g.cost(a) > g.cost(b):
        return [Warn(a[0].f, f"{many(len(a), 'building')} of ours fell beside our own fighters that were at least as strong as the attackers", g.cost(a))]


@check
def edge(g):
    """Their ground fighters that came down an edge of the map onto our half, past anything of ours: what those units killed there.
    An edge is the outer eighth of the front, 1,024 on Angel Crossing, the strip the leaks of v1a189 were measured in"""
    out = []
    per = collections.defaultdict(list)
    for d in g.kills:
        if d.ours and g.field.depth(d.x, d.z) < 0.5:
            per[d.by].append(d)
    for lo in (True, False):
        inside = lambda x, z: g.field.depth(x, z) < 0.5 and (g.field.across(x, z) < 1 / 8 if lo else g.field.across(x, z) > 7 / 8)
        came, near, foes, at = {}, [], [], []
        for i, (ours, _, k, rows) in g.units.items():
            if ours or not g.fighter(k):
                continue
            last = -math.inf
            for r in rows:
                if inside(r[1], r[2]):
                    came.setdefault(i if not isinstance(i, tuple) else i[0], r[0])
                    at.append(r[1:3])
                    if r[0] - last >= 30 * FPS:   # one look each half minute at who of ours is near it
                        last, s = r[0], g.snap(r[0])
                        near.append(g.by(g.army(s, True), r[1], r[2]))
                        foes.append(g.by(g.army(s, False), r[1], r[2]))
        did = [d for i, f in came.items() for d in per.get(str(i), ()) if d.f >= f]
        if did and statistics.mean(near) < statistics.mean(foes):
            x, z = (statistics.median(p[i] for p in at) for i in (0, 1))
            out.append(Warn(min(came.values()), f"{len(came)} of their fighters came through {place(g, x, z)}, first at {clock(min(came.values()))}, met there by "
                            f"{num(statistics.mean(near))} metal of ours on average against {num(statistics.mean(foes))}; they killed {len(did)} things on our half, "
                            f"{num(g.cost([d for d in did if inside(d.x, d.z)]))} metal of it in that strip", g.cost(did)))
    return out


@check
def lone_raider(g):
    """To 10:00: single raiders that destroyed more than they are worth on our half before we killed them"""
    per = collections.defaultdict(list)
    for d in g.kills:
        if d.ours and d.f <= 10 * MIN and g.fighter(d.by_kind) and g.field.depth(d.x, d.z) < 0.5:
            foe = [u for u in watch.near(g.army(g.snap(d.f - 1), False), d.x, d.z)]
            if len(foe) <= 1:
                per[d.by, d.by_kind].append(d)
    bad = {k: ds for k, ds in per.items() if g.cost(ds) > g.m(k[1])}
    if bad:
        (_, k), ds = max(bad.items(), key=lambda v: g.cost(v[1]))
        return [Warn(ds[0].f, f"{len(bad)} raiders that came alone before 10:00 each destroyed more than their price; the worst was one {g.name(k)}, "
                     f"{len(ds)} things from {clock(ds[0].f)} to {clock(ds[-1].f)}", sum(map(g.cost, bad.values())))]


@check
def alone(g):
    """Fighters that died with no other fighter of their side within NEAR and foes there"""
    v = {}
    for side in (True, False):
        ds = [d for d in g.kills if d.ours == side and g.fighter(d.kind)]
        solo = [d for d, own, foe, _ in company(g, ds) if own <= g.m(d.kind) and foe > g.m(d.kind)]
        v[side] = (g.cost(solo), len(solo), g.cost(ds) or 1)
    if v[True][0] / v[True][2] > v[False][0] / v[False][2]:
        return [Warn(g.end, f"{v[True][1]} fighters of ours died alone against more ({v[True][0] / v[True][2]:.0%} of the fighters' metal we lost; "
                     f"{v[False][0] / v[False][2]:.0%} of theirs)", v[True][0])]


@check
def into_towers(g):
    """Fighters shot down by towers"""
    a, b = (g.cost(d for d in g.kills if d.ours == side and g.fighter(d.kind) and g.building(d.by_kind)) for side in (True, False))
    if a > b:
        ds = [d for d in g.kills if d.ours and g.fighter(d.kind) and g.building(d.by_kind)]
        return [Warn(ds[0].f, f"{len(ds)} fighters of ours died to towers ({most(ds, lambda d: g.name(d.by_kind))}); theirs lost {num(b)} metal that way", a)]


@check
def low_ground(g):
    """Fighters killed by a fighter that stood higher"""
    pos, ground = {str(i): r[3] for i, r in g.units.items() if not isinstance(i, tuple)}, g.look[2]
    v = {}
    for side in (True, False):
        below = all_ = 0.0
        for d in g.kills:
            r = pos.get(d.by)
            if d.ours == side and g.fighter(d.kind) and r and g.fighter(d.by_kind):
                q = r[max(0, bisect.bisect_right(r, d.f, key=lambda p: p[0]) - 1)]
                all_ += g.cost([d])
                below += g.cost([d]) * (watch.height(ground, q[1], q[2]) > watch.height(ground, d.x, d.z))
        v[side] = (all_, below / (all_ or 1))
    if v[True][1] > v[False][1]:
        return [Warn(g.end, f"{v[True][1]:.0%} of the fighters we lost to fighters were shot from higher ground, {v[False][1]:.0%} of theirs",
                     v[True][0] * (v[True][1] - v[False][1]))]


@check
def repair(g):
    """Fighters that fell under half their health, had the time to walk to a repairer, and died without having been repaired"""
    died = {d.id: d for d in g.deaths}
    v = {}
    for side in (True, False):
        lost, n, hurt, back = 0.0, 0, 0, 0
        for i, (ours, _, k, rows) in g.units.items():
            if ours != side or not g.fighter(k) or isinstance(i, tuple):
                continue
            low_ = next((r for r in rows if r[3] < 50), None)
            if not low_:
                continue
            hurt += 1
            if any(r[0] > low_[0] and r[3] > 80 for r in rows):
                back += 1
                continue
            d = died.get(i)
            fix = [math.dist(low_[1:3], u[4:6]) for u in g.snap(low_[0]) if u[0] == side and u[7] == 100 and (turret(u[2]) or g.constructor(u[2]))]
            if d and fix and (d.f - low_[0]) / FPS > min(fix) / g.kind(k).speed:
                lost, n = lost + g.m(k), n + 1
        v[side] = (lost, n, hurt, back)
    lost, n, hurt, back = v[True]
    if n:
        return [Warn(g.end, f"{hurt} fighters of ours fell under half health and {back} came back over 80% (theirs {v[False][2]} and {v[False][3]}); {n} died "
                     f"unrepaired though a repairer was within the walk they had time for", lost)]


@check
def commanders(g):
    """Commanders that died in one blast, and those that died with fewer of ours than of theirs near while others of ours played on"""
    ds, out, done = [d for d in g.deaths if d.ours and watch.COM.match(d.kind)], [], set()
    for d in ds:
        both = [e for e in ds if abs(e.f - d.f) <= 2 * FPS and math.dist(d[5:7], e[5:7]) <= NEAR]
        if len(both) > 1 and d.id not in done:
            done |= {e.id for e in both}
            out.append(Warn(d.f, f"{len(both)} Commanders of ours died together in one blast", g.cost(both)))
    left = [d for d in ds[:-1] if d.id not in done]
    for d, own, foe, _ in company(g, left):
        if own < foe:
            out.append(Warn(d.f, f"Player {d.team}'s Commander died with {num(own)} metal of our fighters near against {num(foe)}", g.cost([d])))
    return out


@check
def antiair(g):
    """What aircraft destroyed of a player after their first kill there and before it had anything that shoots at aircraft"""
    aa, lost, bare = g.first(lambda k: g.kind(k).aa > 0), 0.0, []
    first = {}
    for d in g.kills:
        if d.ours and g.kind(d.by_kind).air:
            f = first.setdefault(d.team, d.f)
            if d.f > f and d.f < aa[d.team]:
                lost += g.cost([d])
                bare += [d.team] if d.team not in bare else []
    if bare:
        t = "; ".join(f"player {t} hit from {clock(first[t])}, anti-air {'at ' + clock(aa[t]) if aa[t] < math.inf else 'never'}" for t in bare)
        return [Warn(first[bare[0]], f"Aircraft went on destroying what had no anti-air: {t}", lost)]


@check
def nuked(g):
    """A nuclear silo of theirs, from its first frame on, and no anti-nuke of ours finished before it was: the first missile can follow"""
    silo = min(((v[1], v[0], k) for k, v in g.builds.items() if not g.teams[k[0]] and k[1] in SILO), default=None)
    if silo:
        done, begun, (t, k, x, z) = silo
        guard = min(g.first(lambda k: g.kind(k).antinuke and g.building(k)).values())
        if guard > min(done, g.end):
            return [Warn(begun, f"Their {g.name(k)} stood from {clock(begun)}{', finished ' + clock(done) if done < math.inf else ', never finished'}; our first anti-nuke came "
                         f"{'at ' + clock(guard) if guard < math.inf else 'never'}", g.cost(d for d in g.kills if d.ours and d.by_kind in SILO))]


@check
def bombers(g):
    """Our armed aircraft: what they cost against what they killed"""
    fly = lambda k: g.kind(k).air and g.kind(k).armed
    a, b = g.cost(d for d in g.kills if d.ours and fly(d.kind)), g.cost(d for d in g.kills if not d.ours and fly(d.by_kind))
    if a > b:
        return [Warn(g.end, f"Our armed aircraft lost {num(a)} metal and killed {num(b)}", a - b)]


@check
def own_fire(g):
    """Ours killed by ours, the D-gun and blasts among them"""
    ds = [d for d in g.deaths if d.ours and d.by_team is not None and g.teams.get(d.by_team)]
    if ds:
        return [Warn(ds[0].f, f"Our own fire and blasts killed {len(ds)} things of ours (by {most(ds, lambda d: g.name(d.by_kind), 2)})", g.cost(ds))]


@check
def revived(g):
    """Our dead they raised, and units of ours they took alive"""
    make = {side: {u[2][:3] for u in (g.snaps[0] if g.snaps else ()) if u[0] == side and watch.COM.match(u[2])} for side in (True, False)}
    up = {side: [c for c in g.rows if c[0] == "R" and g.teams.get(int(c[3])) == side] for side in (True, False)}
    took = [c for c in g.rows if c[0] == "G" and not g.teams.get(int(c[3])) and g.teams.get(int(c[7]))]
    out = []
    of_ours = [c for c in up[False] if c[4][:3] in make[True] - make[False]]
    if sum(g.m(c[4]) for c in up[False]) > sum(g.m(c[4]) for c in up[True]):
        out.append(Warn(int(up[False][0][1]), f"They raised {len(up[False])} units from wrecks, {len(of_ours)} of them our own dead; we raised {len(up[True])}",
                        sum(g.m(c[4]) for c in up[False])))
    if took:
        out.append(Warn(int(took[0][1]), f"They captured {len(took)} units of ours ({most(took, lambda c: g.name(c[4]), 3)})", sum(g.m(c[4]) for c in took)))
    return out


@check
def reclaimed(g):
    """Metal taken from wrecks and trees"""
    a, b = g.side(True, g.end, "rec_m"), g.side(False, g.end, "rec_m")
    if b > a:
        return [Warn(g.end, f"They collected {num(b)} metal from the field and we {num(a)}", b - a)]


# ---------------------------------------------------------------- the army's use

def standing_home(g, side):
    """{minute: metal of one side's ground fighters that stood still on their own half, on average}, and that share of all their time"""
    per, still, all_ = collections.Counter(), 0.0, 0.0
    died = {d.id: d.f for d in g.deaths}
    for i, (ours, _, k, rows) in g.units.items():
        if ours != side or not g.fighter(k):
            continue
        last = i[1] if isinstance(i, tuple) else died.get(i, g.end)
        for a, b in zip(rows, rows[1:] + [(last,) + rows[-1][1:]]):
            dt = max(0, b[0] - a[0])
            all_ += g.m(k) * dt
            if dt and math.dist(a[1:3], b[1:3]) < 16 and (g.field.depth(a[1], a[2]) < 0.5) == side:
                still += g.m(k) * dt
                for q in range(a[0] // MIN, b[0] // MIN + 1):
                    per[q] += g.m(k) * (min(b[0], (q + 1) * MIN) - max(a[0], q * MIN)) / MIN
    return per, still / (all_ or 1)


@check
def idle_home(g):
    """Fighters standing still on our own half, against theirs on theirs"""
    (a, x), (b, y) = standing_home(g, True), standing_home(g, False)
    if x > y and a:
        k = max(a, key=a.get)
        return [Warn(k * MIN, f"{x:.0%} of our fighters' time went by standing still on our half, {y:.0%} of theirs on theirs; at most {num(a[k])} metal at {k}:00")]


def minutes(g):
    return range(MIN, int(g.end) + 1, MIN)


@check
def lead_unused(g):
    """While our ground army weighs more: how much of it is on their half, against how much of their smaller one is on ours"""
    led, a, b, top = 0, [], [], (0, 0, 0)
    for f in minutes(g):
        s = g.snap(f)
        us, them = g.army(s, True), g.army(s, False)
        x, y = g.weigh(us), g.weigh(them)
        if x > y > 0:
            led += 1
            a.append(g.weigh(u for u in us if g.field.depth(u[4], u[5]) > 0.5) / x)
            b.append(g.weigh(u for u in them if g.field.depth(u[4], u[5]) < 0.5) / y)
            top = max(top, (x - y, f, x, y), key=lambda v: v[0])
    if led and statistics.mean(a) < statistics.mean(b):
        _, f, x, y = top
        return [Warn(f, f"Our army was the heavier for {led} minutes (most at {clock(f)}: {num(x)} against {num(y)}), yet {statistics.mean(a):.0%} of it was on "
                     f"their half and {statistics.mean(b):.0%} of theirs on ours")]


@check
def income_lead(g):
    """More metal coming in than they have, and still the smaller army"""
    bad = [(g.side(False, f, "army_m") - g.side(True, f, "army_m"), f) for f in minutes(g)
           if g.side(True, f, "m_inc") > g.side(False, f, "m_inc") and g.side(True, f, "army_m") < g.side(False, f, "army_m")]
    if bad:
        d, f = max(bad)
        return [Warn(f, f"For {len(bad)} minutes we earned more metal than they did and had the smaller army; at {clock(f)} {num(g.side(True, f, 'army_m'))} against "
                     f"{num(g.side(False, f, 'army_m'))} on an income of {g.side(True, f, 'm_inc'):.0f} against {g.side(False, f, 'm_inc'):.0f}")]


# How far ahead is far: the leads the owner called won were 2.3 to 1 in army (v1a219 at 30:00, 74,800 v 32,700, "you almost had it!"),
# 4.2 (v1a228 at 45:00) and at least 1.9 in income (v1a210, 850-1,240 v 170-440). Twice is the nearest whole number to the least of them
FAR = 2
SILO = {"armsilo", "corsilo", "legsilo"}
CANNON = {"armbrtha", "corint", "leglrpc"}
SUPER = {"armvulc", "corbuzz", "legstarfall"}


@check
def finisher(g):
    """Far ahead in army and income, and nothing built that ends a game from afar"""
    far = [f for f in minutes(g) if all(g.side(True, f, k) >= FAR * g.side(False, f, k) > 0 for k in ("army_m", "m_inc"))]
    if far:
        lack = [n for n, ks in (("nuclear silo", SILO), ("long-range cannon", CANNON | SUPER), ("tier 3 factory", {k for k, u in g.kinds.items() if u.lab and u.tier >= 3}))
                if min(g.first(lambda k: k in ks).values()) == math.inf]
        if lack:
            return [Warn(far[0], f"Twice their army and twice their income for {len(far)} minutes from {clock(far[0])}, and no {', no '.join(lack)} was ever finished")]


@check
def together(g):
    """How many players are on the other side's half at the same time, when any is"""
    v = {}
    for side in (True, False):
        n = []
        for f in range(MIN, int(g.end) + 1, 30 * FPS):
            who = {u[1] for u in g.army(g.snap(f), side) if (g.field.depth(u[4], u[5]) > 0.5) == side}
            if who:
                n.append(len(who))
        v[side] = statistics.mean(n) if n else 0
    if len(g.ours) > 1 and v[True] < v[False]:
        return [Warn(g.end, f"When we had fighters on their half they came from {v[True]:.1f} of our {len(g.ours)} players on average; theirs on ours from {v[False]:.1f}")]


@check
def crowd(g):
    """The share of the fighters that stand in one crowd (watch.py's CROWD)"""
    v = {True: [], False: []}
    for f in range(2 * MIN, int(g.end) + 1, 2 * MIN):
        for side in v:
            us = [(u[4], u[5]) for u in g.army(g.snap(f), side)]
            if us:
                v[side].append(watch.biggest_crowd(us)[0] / len(us))
    a, b = (statistics.mean(x) if x else 0 for x in v.values())
    if a > b:
        return [Warn(g.end, f"{a:.0%} of our fighters stood in one crowd on average, {b:.0%} of theirs")]


@check
def arm(g):
    """A body of theirs on our half that our whole army outweighed and never met with as much"""
    n, top = 0, (0, 0, 0)
    for f in minutes(g):
        s = g.snap(f)
        us, them = g.army(s, True), [u for u in g.army(s, False) if g.field.depth(u[4], u[5]) < 0.5]
        for p in watch.parties(them):
            x, z = (statistics.mean(u[i] for u in p) for i in (4, 5))
            if len(p) >= 3 and g.weigh(us) > g.weigh(p) > g.by(us, x, z):   # "if 3 units go past your frontline" (owner, 2026-12-26)
                n += 1
                top = max(top, (g.weigh(p), f, g.by(us, x, z), x, z, g.weigh(us)))
    if n:
        m, f, near, x, z, all_ = top
        return [Warn(f, f"{n} times, looked at once a minute, three or more of their fighters stood on our half and were not met with as much; the largest at "
                     f"{clock(f)} on {place(g, x, z)}, {num(m)} metal against {num(near)} near it, of {num(all_)} we had")]


@check
def left_alone(g):
    """Buildings of theirs with two or more of our fighters near and none of theirs for a minute"""
    since, stood = {}, {}
    for f in range(0, int(g.end) + 1, 20 * FPS):
        s = g.snap(f)
        us, them = g.army(s, True), g.army(s, False)
        now = set()
        for u in s:
            if not u[0] and g.building(u[2]) and u[7] == 100:
                if len(watch.near(us, u[4], u[5])) > 1 and not watch.near(them, u[4], u[5]):
                    k = (u[2], u[4], u[5])
                    now.add(k)
                    stood[k] = max(stood.get(k, 0), f - since.setdefault(k, f))
        since = {k: v for k, v in since.items() if k in now}
    long = {k: v for k, v in stood.items() if v >= MIN}
    if long:
        k = max(long, key=lambda k: g.m(k[0]) * long[k])
        return [Warn(g.end, f"{len(long)} unguarded buildings of theirs stood a minute or longer beside our fighters, worst one {g.name(k[0])} on {place(g, k[1], k[2])} for {clock(long[k])}")]


@check
def orders(g):
    """New orders a fighter gets, ours against theirs: turning back and forth"""
    v = watch.lives(g.units, g.end, g.deaths, {k for k in g.kinds if g.fighter(k)})
    if len(v) == 2 and v[True][3] > v[False][3]:
        return [Warn(g.end, f"Each fighter of ours got {v[True][3]:.1f} new orders a minute, theirs {v[False][3]:.1f}")]


def forecast(told, took):
    """Half to twice is a forecast that held (`join_close.py`'s measure, CLAUDE.md)"""
    return told / 2 <= took <= told * 2


@check
def fight_forecast(g):
    """The army's fights that ran to the end foreseen: metal foreseen lost, and what those who went lost (`fight_close.py`). One called off
    is left out, and so is what they killed: its count goes by place, and fights beside each other all count the same kill"""
    lines = [ln for t in ("[ANV-DEF]", "[ANV-STANCE]", "[ANV-SENT]", "[ANV] lost") for ln in g.log[t]]
    x = [q for q in fight_close.close_text("\n".join(lines)) if q["said"] and (q["next"] is None or q["next"] >= q["f"] + (q["walk"] + q["secs"]) * FPS)]
    a, b = (sum(q[k] for q in x) for k in ("f_lost", "lost"))
    if x and not forecast(a, b):
        return [Warn(g.end, f"{len(x)} fights carried through were foreseen to lose {num(a)} metal and lost {num(b)}")]


@check
def raid_forecast(g):
    """The raiding parties: what they were sent for and what they took"""
    last = {}
    for ln in g.log["[ANV-RAIDB]"]:
        m = re.search(r"all so far worth=(-?[\d.]+) took=(-?[\d.]+) loss=(-?[\d.]+) lost=(-?[\d.]+).*@t(\d+)", ln)
        if m:
            last[m[5]] = [float(v) for v in m.groups()[:4]]
    worth, took, loss, lost = (sum(v[i] for v in last.values()) for i in range(4))
    if last and not forecast(worth, took):
        return [Warn(g.end, f"Our raids were sent for {num(worth)} worth of damage and did {num(took)}; they lost {num(lost)}, foreseen {num(loss)}")]


@check
def dear_scouts(g):
    """Scouts that died and cost more than the cheapest fast unit we made"""
    who = {m[2]: m[1] for ln in g.log["[ANV-SCOUT]"] if (m := re.search(r"send (\w+)#(\d+)", ln))}
    dead = {m[1] for ln in g.log["[ANV-SCOUT]"] if (m := re.search(r"end #(\d+) dead", ln))}
    cheap = min((g.m(k) for k in who.values()), default=0)
    ks = [who[i] for i in dead if i in who and g.m(who[i]) > cheap]
    if ks:
        return [Warn(g.end, f"{len(ks)} scouts that died were dearer than need be: {most(ks, g.name, 3)}", sum(g.m(k) - cheap for k in ks))]


@check
def late_fighters(g):
    """A raider on our half before a player had its first fighter"""
    first = g.first(lambda k: g.fighter(k, air=True))
    came = next((f for f, s in zip(g.frames, g.snaps) if any(g.field.depth(u[4], u[5]) < 0.5 for u in g.army(s, False))), math.inf)
    late = {t: f for t, f in first.items() if f > came}
    if late:
        return [Warn(came, f"Their first fighter was on our half at {clock(came)}, before some of ours had one: "
                     + ", ".join(f"player {t}'s first {'at ' + clock(f) if f < math.inf else 'never came'}" for t, f in late.items()))]


# ---------------------------------------------------------------- the economy

@check
def opening(g):
    """The first and third extractor and the first constructor of each of ours, against the slowest quarter of the winners"""
    out = []
    for what, of, n in (("first extractor", extractor, 1), ("third extractor", extractor, 3), ("first constructor", g.constructor, 1)):
        bar = high(g.won_first(of, n))
        if bar and bar < math.inf:
            late = {t: f for t, f in g.first(of, n).items() if f > bar + 5 * FPS}   # the record looks every 5 s
            if late:
                out.append(f"{what} " + ", ".join(f"{clock(f) if f < math.inf else 'never'} (player {t})" for t, f in late.items()) + f", winners by {clock(bar)}")
    if out:
        return [Warn(0, "Slower than three in four winners of this format: " + "; ".join(out))]


@check
def few_extractors(g):
    """A player of ours under the winners' lowest quarter in extractors at 3, 5 and 10 minutes"""
    out = []
    for m in (3, 5, 10):
        w = g.won(m * MIN, extractor)
        if w and g.end >= m * MIN:
            n = g.standing(m * MIN, extractor, True)
            if min(n.values()) < low(w):
                out.append((m, f"at {m}:00 {'/'.join(str(v) for v in n.values())} (winners: middle {middle(w):g}, lowest quarter under {low(w)})"))
    if out:
        return [Warn(out[0][0] * MIN, "Extractors of our players far behind: " + "; ".join(t for _, t in out))]


@check
def side_extractors(g):
    """Our side's extractors against theirs, and the winners' while their games last"""
    bad = [(f, sum(g.standing(f, extractor, True).values()), sum(g.standing(f, extractor, False).values())) for f in range(5 * MIN, int(g.end) + 1, 5 * MIN)]
    bad = [b for b in bad if b[1] < b[2]]
    if bad:
        w = [middle(v) for f, _, _ in bad[:1] if (v := g.won_sides(f, extractor))]
        return [Warn(bad[0][0], "Fewer extractors than they had: " + ", ".join(f"{a} against {b} at {clock(f)}" for f, a, b in bad[:5])
                     + (f"; winning sides had {w[0]:g} at {clock(bad[0][0])}" if w else ""))]


@check
def lost_extractors(g):
    """Extractors that fell to them, and those not built again"""
    a, b = ([d for d in g.kills if d.ours == side and extractor(d.kind)] for side in (True, False))
    if len(a) > len(b):
        stood = [{(u[4] // 32, u[5] // 32) for u in s if u[0] and extractor(u[2])} for s in g.snaps[::12]]
        again = sum(any((d.x // 32, d.z // 32) in s for s in stood[bisect.bisect_right(g.frames[::12], d.f):]) for d in a)
        return [Warn(a[0].f, f"{len(a)} extractors of ours fell to them and {len(b)} of theirs to us; {again} of ours were built again", g.cost(a))]


def upgraded(g):
    return lambda k: extractor(k) and g.kind(k).tier >= 2


@check
def upgrades(g):
    """Advanced extractors, against theirs and the winning sides"""
    bad = [(f, sum(g.standing(f, upgraded(g), True).values()), sum(g.standing(f, upgraded(g), False).values())) for f in range(15 * MIN, int(g.end) + 1, 5 * MIN)]
    bad = [b for b in bad if b[1] < b[2]]
    if bad:
        f = min(g.first(upgraded(g)).values())
        w = g.won_sides(20 * MIN, upgraded(g))
        return [Warn(bad[0][0], "Fewer advanced extractors than they had: " + ", ".join(f"{a} against {b} at {clock(f)}" for f, a, b in bad[:5]) + "; our first at "
                     + (clock(f) if f < math.inf else "no time") + (f"; winning sides had {middle(w):g} at 20:00" if w else ""))]


@check
def upgrade_first(g):
    """Tier 2 fighters finished by a player before its first advanced extractor"""
    first, m, n = g.first(upgraded(g)), 0.0, 0
    seen = {i: rows[0][0] for i, (ours, t, k, rows) in g.units.items() if ours and rows and g.fighter(k, air=True) and g.kind(k).tier >= 2 and rows[0][0] < first[t]}
    for i in seen:
        m, n = m + g.m(g.units[i][2]), n + 1
    if n:
        return [Warn(min(seen.values()), f"{many(n, 'tier 2 fighter')} built before the player had one advanced extractor", m)]


def labs(g, tier, air=None):
    return lambda k: g.kind(k).lab and not g.kind(k).speed and g.kind(k).tier == tier and (air is None or air == ("Aircraft" in g.name(k)))


@check
def many_plants(g):
    """Advanced plants begun beyond the side's first before it had one advanced extractor, and aircraft plants of several players
    ("for transport across the team you only need one airlab")"""
    if len(g.ours) < 2:
        return None
    out = []
    done = min(g.first(upgraded(g)).values())
    for what, of, till in (("advanced plants were begun before our first advanced extractor", labs(g, 2, False), done),
                           ("players each built an aircraft plant", labs(g, 1, True), math.inf)):
        teams = {}
        for (t, k, _, _), (f, _, b) in sorted(g.builds.items(), key=lambda v: v[1][0]):
            if g.teams[t] and of(k) and f <= till:
                teams.setdefault(t, (f, g.m(k) * b / 100))
        if len(teams) > 1:
            f = sorted(v[0] for v in teams.values())[1]
            w = g.won_sides(f, of)
            out.append(Warn(f, f"{len(teams)} {what}, by players {', '.join(map(str, sorted(teams)))}" + (f" (winning sides had {middle(w):g} at {clock(f)})" if w else ""),
                            sum(sorted((v[1] for v in teams.values()))[:-1])))
    return out


@check
def advanced_late(g):
    """The side's first advanced plant"""
    a = min(g.first(lambda k: labs(g, 2)(k)).values())
    b = next((f for f, s in zip(g.frames, g.snaps) if any(not u[0] and u[7] == 100 and labs(g, 2)(u[2]) for u in s)), math.inf)
    if a > b:
        by = {}
        for (_, rid, *_), f in zip(g.winners, g.won_first(labs(g, 2))):
            by[rid] = min(f, by.get(rid, math.inf))
        return [Warn(b, f"Our first advanced plant stood {'at ' + clock(a) if a < math.inf else 'never'}, theirs at {clock(b)}"
                     + (f"; winning sides' at {clock(m)}" if by and (m := middle(by.values())) < math.inf else ""))]


@check
def second_plant(g):
    """A player's second tier 1 plant earlier than three in four winners built theirs, and before a Construction Turret"""
    bar, t2, nano = low(g.won_first(labs(g, 1, False), 2)), g.first(labs(g, 1, False), 2), g.first(turret)
    bad = {t: f for t, f in t2.items() if bar and f < bar and f < nano[t]}
    if bad:
        return [Warn(min(bad.values()), "A second ordinary plant before any Construction Turret: " + ", ".join(f"player {t} at {clock(f)}" for t, f in bad.items())
                     + (f"; three in four winners had none before {clock(bar)}" if bar < math.inf else "; most winners never had one"),
                     len(bad) * middle([g.m(k) for k in g.kinds if labs(g, 1, False)(k)]))]


@check
def plant_metal(g):
    """Metal standing in plants at 8:00, where the owner's question was measured ("what they do differently", nine 4v4s), against winning sides"""
    f = 8 * MIN
    a = sum(g.m(u[2]) for u in g.snap(f) if u[0] and g.kind(u[2]).lab)
    w = collections.Counter()
    for _, rid, _, got, _, _ in g.winners:
        w[rid] += sum(g.m(k) for k, b, gone, _, _ in got if b <= f < gone and g.kind(k).lab)
    if g.end >= f and w and a > high(w.values()):
        return [Warn(f, f"{num(a)} metal stood in plants at 8:00; three in four winning sides had under {num(high(w.values()))}", a - middle(w.values()))]


@check
def twins(g):
    """Two of a dear kind of building going up at once for one player: plants of one tier, reactors, Solars"""
    groups = {"advanced plants": labs(g, 2), "Fusion Reactors": lambda k: "fus" in k and g.building(k), "Solar Collectors": lambda k: g.name(k) == "Solar Collector"}
    out = []
    for what, of in groups.items():
        seen = {}
        for f, s in zip(g.frames, g.snaps):
            open_ = collections.defaultdict(list)
            for u in s:
                if u[0] and u[7] < 100 and of(u[2]):
                    open_[u[1]].append(u[2])
            for t, ks in open_.items():
                if len(ks) > 1:
                    seen.setdefault(t, (f, min(map(g.m, ks))))
        if seen:
            out.append(Warn(min(v[0] for v in seen.values()), f"Two {what} went up at once: " + ", ".join(f"player {t} at {clock(f)}" for t, (f, _) in seen.items())))
    return out


@check
def open_jobs(g):
    """Unfinished buildings a player has at once, against theirs"""
    v = {}
    for side in (True, False):
        n = [sum(u[0] == side and u[7] < 100 and g.building(u[2]) for u in g.snap(f)) for f in minutes(g)]
        c = [sum(u[0] == side and u[7] == 100 and (g.constructor(u[2]) or turret(u[2]) or bool(watch.COM.match(u[2]))) for u in g.snap(f)) for f in minutes(g)]
        v[side] = sum(n) / (sum(c) or 1)
    if v[True] > v[False]:
        return [Warn(g.end, f"We had {v[True]:.2f} unfinished buildings open for each builder, they {v[False]:.2f}")]


@check
def lost_frames(g):
    """Unfinished buildings that were destroyed"""
    a, b = ([d for d in g.kills if d.ours == side and d.built < 100 and g.building(d.kind)] for side in (True, False))
    if g.cost(a) > g.cost(b):
        return [Warn(a[0].f, f"{many(len(a), 'unfinished building')} of ours destroyed, {len(b)} of theirs", g.cost(a))]


@check
def slow_frames(g):
    """A dear building with one builder or none at two looks a minute apart ("do you build everything with one builder?")"""
    was, bad = {}, {}
    for ln in g.log["[ANV-FRAMES]"]:
        m = re.search(r"f=(\d+) n=\d+ (.*?) ?@t(\d+)", ln)
        if m:
            now = {}
            for k, at, b, _, n in re.findall(r"(\w+)@(-?\d+,-?\d+):([\d.]+):(-?[\d.]+):(\d+)", m[2]):
                if int(n) <= 1 and g.kind(k).lab + ("fus" in k) + (k in SILO | CANNON | SUPER):
                    now[k, at] = float(b)
                    if (k, at) in was.get(m[3], {}):
                        bad.setdefault((k, at), [int(m[1]), 0.0])[1] = g.m(k) * float(b)
            was[m[3]] = now
    if bad:
        k = max(bad, key=lambda k: g.m(k[0]))
        return [Warn(min(v[0] for v in bad.values()), f"{len(bad)} plants, reactors or cannons had one builder or none at two looks a minute apart, the dearest: {g.name(k[0])}")]


@check
def undone(g):
    """Builders ordered four buildings in a minute and finishing none, and orders sent again unchanged"""
    n = g.log["[ANV-UNFINISHED]"]
    again = sum(int(m[1]) for ln in g.log["[ANV-REPEAT]"] if (m := re.search(r"same (\d+) times", ln)))
    if n:
        who = collections.Counter(m[1] if (m := re.search(r"@t(\d+)", ln)) else "0" for ln in n)
        return [Warn(int(re.search(r"f=(\d+)", n[0])[1]), f"{len(n)} times a builder was ordered four buildings within a minute and finished none (most by player "
                     f"{who.most_common(1)[0][0]}); {num(again)} orders were sent again unchanged")]


@check
def wasted_metal(g):
    """Metal the stores could not take"""
    a, b = g.side(True, g.end, "m_excess"), g.side(False, g.end, "m_excess")
    if a / (g.side(True, g.end, "m_prod") or 1) > b / (g.side(False, g.end, "m_prod") or 1):
        t = max(g.ours, key=lambda t: g.at(t, g.end, "m_excess"))
        return [Warn(g.end, f"{num(a)} metal was thrown away with full stores, {num(g.at(t, g.end, 'm_excess'))} of it by player {t}; theirs threw away {num(b)}", a)]


@check
def bank(g):
    """Metal that lay unspent: the most a player held for five minutes on end, against the most of any of theirs"""
    def held(t):
        s, best = [(f, v.get("m", 0)) for f, v in g.series.get(t, ()) if f < g.fell.get(t, math.inf)], (0.0, 0)
        q = collections.deque()   # the lowest of the last five minutes, kept rising
        for f, m in s:
            while q and q[-1][1] >= m:
                q.pop()
            q.append((f, m))
            while q[0][0] < f - 5 * MIN:
                q.popleft()
            if f - s[0][0] >= 5 * MIN:
                best = max(best, (q[0][1], f))
        return best
    (a, f), t = max((held(t), t) for t in g.ours)
    b = max((held(t)[0] for t in g.theirs), default=0)
    if a > b:
        return [Warn(f, f"Player {t} left {num(a)} metal lying for the five minutes to {clock(f)}; the most any of theirs did was {num(b)}", a)]


@check
def wasted_energy(g):
    """Energy the stores could not take, as a share of what was made"""
    a, b = (g.side(s, g.end, "e_excess") / (g.side(s, g.end, "e_prod") or 1) for s in (True, False))
    if a > b:
        return [Warn(g.end, f"{a:.0%} of our energy was thrown away ({num(g.side(True, g.end, 'e_excess'))}), {b:.0%} of theirs")]


@check
def stall(g):
    """Seconds with less energy than was wanted, for each player and minute"""
    v = collections.Counter()
    for ln in g.log["[HARNESS] stall"]:
        m = re.search(r"team=(\d+) ends secs=([\d.]+)", ln)
        if m:
            v[g.teams.get(int(m[1]))] += float(m[2])
    a, b = v[True] / max(1, len(g.ours)), v[False] / max(1, len(g.theirs))
    if a > b:
        return [Warn(g.end, f"Each player of ours was short of energy for {a:.0f} s, each of theirs {b:.0f} s")]


@check
def share(g):
    """Metal thrown away by one of ours while another's store was empty (under a second of its income)"""
    lost, f0 = 0.0, None
    for t in g.ours:
        for (_, a), (f, b) in zip(g.series.get(t, ()), g.series.get(t, ())[1:]):
            d = b.get("m_excess", 0) - a.get("m_excess", 0)
            if d > 0 and any(q != t and f < g.fell.get(q, math.inf) and g.at(q, f, "m") < g.at(q, f, "m_inc") for q in g.ours):
                lost += d
                f0 = f0 or f
    if lost >= 1:
        return [Warn(f0, "Metal was thrown away while an ally of ours had none", lost)]


@check
def income(g):
    """Metal income of each of ours, against the lowest quarter of the winners"""
    out = []
    for m in (10, 15, 20):
        w = [v[4][m] for v in g.winners if v[4].get(m) is not None]
        a = middle([g.at(t, m * MIN, "m_inc") for t in g.ours])
        if w and g.end >= m * MIN and a < low(w):
            out.append((m, f"{a:.0f} a second at {m}:00 (winners' middle {middle(w):.0f})"))
    if out:
        return [Warn(out[0][0] * MIN, "Our middle player's metal income was under the winners' lowest quarter: " + ", ".join(t for _, t in out))]


@check
def build_power(g):
    """How much of the build power that stood was used, and Construction Turrets against the winners"""
    out = []
    a, b = (g.side(s, g.end, "bp_used_s") / (g.side(s, g.end, "bp_s") or 1) for s in (True, False))
    if a < b:
        out.append(Warn(g.end, f"{a:.0%} of our build power was used, {b:.0%} of theirs"))
    few = []
    for m in (10, 15, 20):
        w = g.won(m * MIN, turret)
        if w and g.end >= m * MIN:
            n = g.standing(m * MIN, turret, True)
            if middle(n.values()) < low(w):
                few.append((m, f"{'/'.join(map(str, n.values()))} at {m}:00 (winners' middle {middle(w):g})"))
    if few:
        out.append(Warn(few[0][0] * MIN, "Few Construction Turrets for our players: " + ", ".join(t for _, t in few)))
    return out


@check
def idle_builders(g):
    """Times a builder, plant or turret stood without an order for over two seconds, for each one and minute"""
    v, n = collections.Counter(), {}
    for ln in g.log["[HARNESS] idle"]:
        m = re.search(r"team=(\d+)", ln)
        v[g.teams.get(int(m[1]))] += 1
    for side in (True, False):
        n[side] = sum(u[0] == side and u[7] == 100 and g.kind(u[2]).power > 0 for f in minutes(g) for u in g.snap(f)) or 1
    a, b = v[True] / n[True], v[False] / n[False]
    if a > b:
        return [Warn(g.end, f"Our builders, plants and turrets fell idle {v[True]} times, {a:.2f} a minute each; theirs {b:.2f}")]


@check
def lost_constructors(g):
    """Constructors on the ground that were killed, and how many with no fighter of ours near"""
    ground = lambda d: g.constructor(d.kind) and not g.kind(d.kind).air
    a, b = ([d for d in g.kills if d.ours == side and ground(d)] for side in (True, False))
    if len(a) > len(b):
        bare = sum(not own for _, own, _, _ in company(g, a))
        return [Warn(a[0].f, f"{len(a)} constructors of ours were killed ({sum(d.f <= 10 * MIN for d in a)} by 10:00), {len(b)} of theirs "
                     f"({sum(d.f <= 10 * MIN for d in b)}); {bare} of ours had no fighter within {NEAR}", g.cost(a))]


@check
def lost_air_constructors(g):
    """Construction aircraft shot down"""
    a, b = ([d for d in g.kills if d.ours == side and g.constructor(d.kind) and g.kind(d.kind).air] for side in (True, False))
    if len(a) > len(b):
        made = len({i for i, u in g.units.items() if u[0] and g.constructor(u[2]) and g.kind(u[2]).air})
        return [Warn(a[0].f, f"{len(a)} of our {max(made, len(a))} construction aircraft were shot down, {len(b)} of theirs", g.cost(a))]


@check
def own_plants_eaten(g):
    """Finished plants and Construction Turrets of ours that went without a killer: reclaimed. The metal comes back, the build time doesn't"""
    ds = [d for d in g.deaths if d.ours and d.by_team is None and d.by_kind in ("", "-") and d.built == 100 and (g.kind(d.kind).lab or turret(d.kind))]
    if ds:
        return [Warn(ds[0].f, f"Plants and Construction Turrets of our own we took down again: {most(ds, lambda d: g.name(d.kind), 3)}, {num(g.cost(ds))} metal of building done for nothing")]


@check
def stuck(g):
    """Fighters that lived two minutes and never got farther from where they were made than out of a plant's yard (128: a plant is 96 deep)"""
    died, v = {d.id: d.f for d in g.deaths}, {}
    for side in (True, False):
        us = [k for i, (o, _, k, rows) in g.units.items() if o == side and g.fighter(k) and not isinstance(i, tuple)
              and died.get(i, g.end) - rows[0][0] >= 2 * MIN and max(math.dist(rows[0][1:3], r[1:3]) for r in rows) <= 128]
        v[side] = (sum(map(g.m, us)), len(us))
    if v[True][0] > v[False][0]:
        return [Warn(g.end, f"{v[True][1]} fighters of ours never got away from the plant that made them, {v[False][1]} of theirs", v[True][0])]


# ---------------------------------------------------------------- what is built and where

def groups(g):
    """{what the owner asked to be used: its kinds}, by the facts in live_names.txt where it has them, else by name"""
    ks = {k for k in g.names if k in g.kinds and k[:3] in ("arm", "cor", "leg")}
    of = lambda f: {k for k in ks if f(k, g.kind(k))}
    called = lambda *n: {k for k in ks if g.names[k][0] in n}
    return {
        "nuclear silo": SILO & ks, "long-range cannon": (CANNON | SUPER) & ks, "tier 3 factory": of(lambda k, u: u.lab and u.tier >= 3),
        "anti-nuke": of(lambda k, u: u.antinuke and not u.speed), "Juno": called("Juno"), "EMP launcher": called("Paralyzer"),
        "tactical missile launcher": called("Catalyst"), "plasma shield": of(lambda k, u: u.shield and not u.speed),
        "jammer": of(lambda k, u: u.jams and not u.armed and not u.speed), "radar pinpointer": {k for k in ks if "targ" in k[3:7]},
        "camera": {k for k in ks if k[3:] == "eyes"}, "walls": {k for k in ks if k[3:] in ("drag", "fort", "forti")},
        "spy bot": {k for k in ks if k[3:] in ("spy", "aspy")}, "cloaked unit detector": of(lambda k, u: u.sweeps and not u.speed),
        "resurrection bot": called("Lazarus", "Graverobber", "Zagreus"), "air transport": called("Stork", "Hercules", "Aeolus", "Osprey", "Hephaestus", "Hippotes"),
        "geothermal plant": {k for k in ks if "geo" in k}, "metal storage": {k for k in ks if "mstor" in k or "uwms" in k},
        "Advanced Fusion Reactor": called("Advanced Fusion Reactor"), "mines": {k for k in ks if "mine" in k}, "Cerberus": called("Cerberus"),
        "Shuriken": called("Shuriken"), "Gremlin": called("Gremlin"),
    }


@check
def never_built(g):
    """What the owner asked to be used and no player of ours finished, though a winning side of this format had one by then, or they had.
    A kind our factions can't build is left out"""
    made = {s: {u[2] for snap in g.snaps[::6] for u in snap if u[0] == s and u[7] == 100} | {u[2] for u in g.units.values() if u[0] == s} for s in (True, False)}
    can = {k[:3] for k in made[True] if watch.COM.match(k)}
    sides = collections.defaultdict(set)
    for _, rid, _, got, _, _ in g.winners:
        sides[rid] |= {k for k, b, _, _, _ in got if b <= g.end}
    out = []
    for what, ks in groups(g).items():
        if ks and any(k[:3] in can for k in ks) and not ks & made[True]:
            n, foe = sum(bool(ks & v) for v in sides.values()), bool(ks & made[False])
            if n or foe:
                out.append((n, f"{what} ({n} of {len(sides)} winning sides{', and they did' if foe else ''})"))
    if out:
        return [Warn(g.end, "Never built: " + ", ".join(t for _, t in sorted(out, key=lambda v: -v[0])))]


@check
def juno(g):
    """Junos that stood and killed no radar or jammer"""
    f = min(g.first(lambda k: "juno" in k).values())
    if f < math.inf and not g.side(True, g.end, "juno_n"):
        n = sum(g.teams[k[0]] and "juno" in k[1] and v[1] < math.inf for k, v in g.builds.items())
        return [Warn(f, f"{many(n, 'Juno')} built, which killed no radar and no jammer", n * middle([g.m(k) for k in g.kinds if "juno" in k]))]


def gun(g):
    """A tower that shoots at the ground"""
    return lambda k: g.building(k) and g.kind(k).armed and not g.kind(k).aa and k not in SILO | CANNON | SUPER


@check
def towers(g):
    """Metal in ground towers a player finished by 15:00 against the winners', and how many stood within NEAR of the start"""
    f, of = 15 * MIN, gun(g)
    if g.end < f:
        return None
    mine = {t: {} for t in g.ours}
    for (t, k, x, z), (_, stood, _) in g.builds.items():
        if stood <= f and t in mine and of(k):
            mine[t][k, x, z] = math.dist((x, z), g.starts.get(t, (math.inf, 0))) <= NEAR
    w = [([(g.m(k), math.dist((x, z), at) <= NEAR) for k, b, _, x, z in got if b <= f and of(k)]) for mins, _, at, got, _, _ in g.winners if mins >= 15 and at]
    out, a = [], {t: sum(g.m(k[0]) for k in v) for t, v in mine.items()}
    if w and middle(a.values()) < low([sum(m for m, _ in x) for x in w]):
        out.append(Warn(f, f"Ground towers built by 15:00: {'/'.join(num(v) for v in a.values())} metal for our players, the winners' middle {num(middle([sum(m for m, _ in x) for x in w]))}"))
    all_, home = [h for v in mine.values() for h in v.values()], [h for x in w for _, h in x]
    if all_ and home and statistics.mean(all_) > statistics.mean(home):
        out.append(Warn(f, f"{statistics.mean(all_):.0%} of our {len(all_)} ground towers to 15:00 stood within {NEAR} of a start, {statistics.mean(home):.0%} of the winners'"))
    return out


@check
def radar(g):
    """Each player's first radar against the winners', and our buildings outside every radar"""
    of = lambda k: g.kind(k).radar and g.building(k)
    bar, mine = high(g.won_first(of)), g.first(of)
    late = {t: f for t, f in mine.items() if bar and f > bar}
    out = []
    if late:
        out.append("first radar " + ", ".join(f"{clock(f) if f < math.inf else 'never'} (player {t})" for t, f in late.items()) + f", three in four winners by {clock(bar)}")
    dark = [int(m[1]) for ln in g.told("[ANV-COVER]") if (m := re.search(r"dark=(\d+)", ln))]
    if out:
        return [Warn(min(late.values()) if min(late.values()) < math.inf else g.end, "Late radar: " + out[0] + (f"; at worst {max(dark)} buildings of a player lay outside every radar" if dark and max(dark) else ""))]


@check
def start_places(g):
    """How far apart our nearest two start, against theirs"""
    if len(g.ours) < 2:
        return None
    near = {side: min((math.dist(g.starts[a], g.starts[b]) for a in ts for b in ts if a < b and a in g.starts and b in g.starts), default=0)
            for side, ts in ((True, g.ours), (False, g.theirs))}
    if near[True] < near[False]:
        return [Warn(0, f"Our nearest two starts stood {near[True]:.0f} apart, theirs {near[False]:.0f}")]


@check
def commander_way(g):
    """How far each Commander went from its start in ten minutes, against the middle half of the winners"""
    w = [v[5] for v in g.winners if v[5] is not None]
    if not w or g.end < 10 * MIN:
        return None
    way = {}
    for t in g.ours:
        d = [math.dist((u[4], u[5]), g.starts[t]) for s in g.snaps[:bisect.bisect_right(g.frames, 10 * MIN)] for u in s if u[1] == t and watch.COM.match(u[2]) and t in g.starts]
        if d:
            way[t] = statistics.mean(d)
    odd = {t: d for t, d in way.items() if not low(w) <= d <= high(w)}
    if odd:
        return [Warn(10 * MIN, "Commanders' mean way from their start to 10:00: " + ", ".join(f"{d:.0f} (player {t})" for t, d in odd.items()) + f"; half of the winners {low(w):.0f}-{high(w):.0f}")]


# ---------------------------------------------------------------- raids

@check
def raids(g):
    """Extractors killed by 10:00"""
    a, b = ([d for d in g.kills if d.f <= 10 * MIN and d.ours == side and extractor(d.kind)] for side in (True, False))
    if len(b) < len(a):
        return [Warn(10 * MIN, f"By 10:00 we had killed {len(b)} extractors of theirs and they {len(a)} of ours", g.cost(a) - g.cost(b))]


@check
def their_build_power(g):
    """Plants, Construction Turrets and constructors killed"""
    of = lambda k: g.kind(k).power > 0 and not watch.COM.match(k)
    a, b = (g.cost(d for d in g.kills if d.ours == side and of(d.kind)) for side in (True, False))
    if a > b:
        return [Warn(g.end, f"They destroyed {num(a)} metal of what builds for us (plants, turrets, constructors), we {num(b)} of theirs", a - b)]


# ---------------------------------------------------------------- computing, orders, talk

@check
def speed(g):
    """Game minutes that took longer than a minute to play"""
    at = {}
    for ln in g.told("[HARNESS] stats"):
        m = re.match(r"\[t=(\d+):(\d+):([\d.]+)\]\[f=0*(\d+)\]", ln)
        if m and int(m[4]) % MIN == 0:
            at.setdefault(int(m[4]), int(m[1]) * 3600 + int(m[2]) * 60 + float(m[3]))
    slow = [((at[f] - at[f - MIN]) / 60, f) for f in at if f - MIN in at and at[f] - at[f - MIN] > 60]
    if slow:
        s, f = max(slow)
        return [Warn(f, f"The game ran under 1x for {len(slow)} of its {len(at)} minutes, at worst {1 / s:.2f}x at {clock(f)}")]


@check
def questions(g):
    """Questions a game minute, all of ours together and one alone, against the limit (`perf_check.ALL_MAX`, for one player)"""
    per, by = collections.Counter(), {}
    for ln in g.told("[ANV-ASKING]"):
        m = re.search(r"f=(\d+) .*questions=(\d+)", ln)
        if m:
            f = round(int(m[1]) / MIN) * MIN   # each player tells its minute at a frame of its own
            per[f] += int(m[2])
            by[f] = max(by.get(f, 0), int(m[2]))
    over = [f for f in by if by[f] > perf_check.ALL_MAX]
    if over:
        f = max(over, key=by.get)
        return [Warn(f, f"One player asked {num(by[f])} questions in the minute to {clock(f)}, all of ours {num(per[f])}; the limit is {num(perf_check.ALL_MAX)} a player, passed in {len(over)} of {len(by)} minutes")]


@check
def freeze(g):
    """The game standing still for one of ours longer than a frame lasts"""
    v = [(int(m[2]), int(m[1])) for ln in g.told("[ANV-SEAT]") if (m := re.search(r"f=(\d+) waited=\d+ most=(\d+)", ln)) and int(m[1]) >= MIN // 2]   # before that is loading
    over = [x for x in v if x[0] > 1000 / FPS]
    if over:
        ms, f = max(over)
        return [Warn(f, f"The game stood {num(ms)} ms for one of ours in the minute to {clock(f)}; a frame lasts 33 ms, passed in {len(over)} of {len(v)} player-minutes")]


@check
def leaner(g):
    """Computing: our thinking a minute (`[ANV-TIME] total=`) against BARb's"""
    a = [int(m[1]) for ln in g.told("[ANV-TIME] f") if (m := re.search(r"\btotal=(\d+)", ln))]
    b = [float(m[1]) for ln in g.told("[HARNESS] spent") if (m := re.search(r"ms=([\d.]+) ai=(?!Anarv)", ln))]
    if a and b and statistics.mean(a) > statistics.mean(b):
        return [Warn(g.end, f"Each of ours computed {num(statistics.mean(a))} ms a game minute, each of theirs {num(statistics.mean(b))}")]


@check
def chain(g):
    """Orders given by a part that doesn't command the unit, and units taken from one part's work by another's bid"""
    refused = sum(1 for ln in g.told("[ANV-CHAIN]") if "refused=" in ln and "refused=-" not in ln)
    took = collections.Counter(m[1] for ln in g.log["[ANV-TAKE]"] if (m := re.search(r"u=\d+ ([\w ]+?) v=", ln)))
    if refused or took:
        return [Warn(g.end, f"{sum(took.values())} times a unit was taken from its work by a higher bid ({', '.join(f'{k} {n}' for k, n in took.most_common(3))}); "
                     f"{refused} minutes with orders refused")]


@check
def chat(g):
    """Remarks with figures in them, and none ever sent to the allies"""
    said = [(m[1], m[2]) for ln in g.log["[ANV-CHAT]"] if (m := re.search(r"\[ANV-CHAT\] f=\d+ to=(\w+) (.*?)(?: @t\d+)?$", ln.strip()))]
    out = []
    n = sum(bool(re.search(r"\d{2,}", t)) for _, t in said)
    if n:
        out.append(f"{n} of {len(said)} chat remarks held figures")
    if said and all(to == "nobody" for to, _ in said):
        out.append(f"none of {len(said)} chat remarks was sent to anybody")
    if out:
        return [Warn(g.end, "; ".join(out).capitalize())]


# ---------------------------------------------------------------- the owner's points

# Every open point of issue 156 by its first words -> the checks that answer it (a point may need several). Where a check answers only
# a part of its point, the point still counts as checked: what is missing is then the owner's further wish, not the fault
POINTS = {
    "result": [
        "\"one of the worst games you played",
        "Win real games against BARb `hard_aggressive`",
        "Win a 4v4: the 1v1 on Angel Crossing",
    ],
    "trade": [
        "Trade better against Tzars, Mammoths",
        "\"looks like you lost far more",
    ],
    "early_trade": [
        "The upper left corner of Angel",
    ],
    "collapse": [
        "Keep the army together when the",
        "\"something broke horribly at 40",
    ],
    "top_killer": [
        "Trade better against Tzars, Mammoths",
        "Answer enemy long-range cannons with",
    ],
    "one_unit": [
        "Don't let a few Mammoths eat",
    ],
    "bad_kind": [
        "Value a tower by its range and",
        "Choose the kind of tower by the",
        "Have a strategy: \"you seem to",
    ],
    "t3": [
        "Have an answer to T3 when it",
    ],
    "undefended": [
        "Meet raids on us before they",
        "Stop the raids on the side of",
        "Don't put converters or other",
        "Raided from the side again (4v4",
    ],
    "outnumbered_home": [
        "Keep one main army holding a",
        "Hold one continuous front line:",
        "\"if 3 units go past your frontline",
    ],
    "stood_by": [
        "Fighters attack a weak enemy",
    ],
    "edge": [
        "Don't get raided from around",
        "The upper left corner of Angel",
        "\"you are still getting leaked",
    ],
    "lone_raider": [
        "Commander kills a weak raider",
        "React to early raids: on Comet",
    ],
    "alone": [
        "Stop sending units to their death",
        "Move a group together at its",
        "\"wow such overwhelming advantage lost\"",
    ],
    "into_towers": [
        "Avoid guard towers and defenses",
        "Understand how a unit's fragility",
    ],
    "low_ground": [
        "Use high ground on purpose: choose",
        "Use hills as cover: stand where",
        "Higher ground: ground above the",
    ],
    "repair": [
        "Pull damaged units back for repair",
        "Fights weigh damage dealt and",
        "Hurt fighters are repaired and",
    ],
    "commanders": [
        "Cooperate with allies allies share",
    ],
    "antiair": [
        "Build anti-air when enemy aircraft",
        "Don't lose to a few Dragons:",
        "Cooperate with allies allies share",
    ],
    "bombers": [
        "Fly by who holds the air: replace",
        "Learn from each bombing run:",
    ],
    "nuked": [
        "Build anti-nukes, mostly before the",
        "\"HE IS NUKING YOU AGAIN\"",
    ],
    "own_fire": [
        "Never let the Commander's D-gun",
    ],
    "revived": [
        "Don't leave our dead for the",
        "Never let the enemy take our",
        "Revive wrecks worth more alive",
        "v1a164: they stole our constructors;",
    ],
    "reclaimed": [
        "Collect the metal of an army",
        "Don't leave our dead for the",
    ],
    "idle_home": [
        "\"idk why there are units all",
        "\"yeah you tend to stand passively",
    ],
    "lead_unused": [
        "Turn a lead into a win: when",
        "Use an army lead: attack with",
        "Push while we are ahead. Owner,",
        "An army four times theirs stands",
        "\"yeah you tend to stand passively",
        "\"also work on offensive planning\"",
    ],
    "income_lead": [
        "\"you have 10x larger economy",
        "\"1200 metal per second and you",
    ],
    "finisher": [
        "\"they saved up for a behemoth",
        "\"or you should build a hundread",
        "\"one other game ending tactic",
        "\"youve never built any long range",
        "\"only basilicas? or the heavier",
        "\"i bet you didnt even add starfall",
        "Build our own long-range cannons",
    ],
    "together": [
        "\"So we don't have any complex",
        "\"how many offensive plans do",
        "\"yeah the 4 barbs are visibly",
        "v1a164 was the closest 4v4 so",
        "Against several enemies, beat them",
    ],
    "crowd": [
        "Spread the army out instead of",
    ],
    "arm": [
        "\"if 3 units go past your frontline",
        "\"barb is executing cauldron tactics",
    ],
    "left_alone": [
        "\"you are surrounding a geothermal",
        "v1a164: \"you are surrounding a",
    ],
    "orders": [
        "Stop units turning back and re-forming",
        "Keep each decision until something",
    ],
    "fight_forecast": [
        "Size army attacks, hunts and",
        "Make fight forecasts match what",
        "An attack must pay by itself:",
    ],
    "raid_forecast": [
        "Raid properly before expecting to",
        "Target every raid (2026-12-23): send",
    ],
    "dear_scouts": [
        "Scout with the cheapest fast",
    ],
    "late_fighters": [
        "Have fighters out before the",
    ],
    "opening": [
        "Commander builds at once after",
        "Plan the opening as one: first",
        "Hooked decides the project (2026-12-27):",
        "Choose the starting position like",
    ],
    "few_extractors": [
        "\"fix the early extractors\": no",
        "Build far more extractors in",
    ],
    "side_extractors": [
        "Keep taking extractors all game,",
        "Build far more extractors in",
    ],
    "lost_extractors": [
        "Rebuild lost extractors: in the",
    ],
    "upgrades": [
        "Upgrade the extractors inside the",
        "Get the extractor upgrades built:",
        "Upgrading metal extractors is not",
        "Have free constructors help extractor",
    ],
    "upgrade_first": [
        "Upgrade metal extractors before spending",
    ],
    "many_plants": [
        "In a team, share one T2 lab:",
        "Share units in general in a team:",
    ],
    "advanced_late": [
        "Work out the ideal build order",
        "Get the advanced lab as early",
    ],
    "second_plant": [
        "Add Construction Turrets before a",
        "Hooked is on the regular map",
    ],
    "plant_metal": [
        "What BARb does with the same",
    ],
    "twins": [
        "Stop building 2 solars at once:",
        "Stop building 2 advanced labs",
        "Stop building 2 Fusion Reactors",
    ],
    "open_jobs": [
        "Stop building 10 things at once:",
        "Open a new job only when metal",
        "Decide each building once, not",
        "Count that nothing pays before",
    ],
    "lost_frames": [
        "Stop building or upgrading something",
    ],
    "slow_frames": [
        "\"do you build everything with",
    ],
    "undone": [
        "Never send the same builder to",
        "Decide each building once, not",
    ],
    "wasted_metal": [
        "\"you have 10x larger economy",
    ],
    "bank": [
        "\"1200 metal per second and you",
    ],
    "wasted_energy": [
        "Turn surplus energy into metal,",
    ],
    "stall": [
        "Scale ahead of the moment it",
        "Build energy ahead of what labs",
    ],
    "share": [
        "Cooperate with allies allies share",
    ],
    "build_power": [
        "\"you should see the reach of",
        "Size constructors, turrets and converters",
    ],
    "idle_builders": [
        "Send a builder with no good job",
        "Size constructors, turrets and converters",
        "Reclaim or move Construction Turrets",
    ],
    "lost_constructors": [
        "Send fighters ahead of the constructors:",
        "Never drive a constructor into",
        "Stand on the side the enemy comes",
    ],
    "own_plants_eaten": [
        "Stop reclaiming labs we still",
        "Reclaim or move Construction Turrets",
    ],
    "lost_air_constructors": [
        "Build anti-air when enemy aircraft",
    ],
    "stuck": [
        "Keep lab exits and lanes free,",
        "React to obstacles and lack of",
        "Handle terrain obstacles in general:",
    ],
    "never_built": [
        "Weigh air transports for building",
        "Use shuttles (air transports): carry",
        "BARb is defeated through jammers,",
        "Put cameras and cloaked scouts",
        "Build pinpointers for exact radar",
        "Advanced Fusion Reactors, mines, Cerberus,",
        "Build anti-nukes, mostly before the",
        "Use nuclear weapons: build the",
        "Use tactical nuke launchers: build",
        "Use EMP launchers: stun their",
        "Build walls (dragon's teeth and",
        "Use walls and towers against",
        "Build jammers, buildings and units,",
        "Build geothermal plants where the",
        "Build metal storage when a big",
        "Build resurrection bots as a",
        "Build shield generators where they",
        "Build our own long-range cannons",
        "Move towers and Construction Turrets",
        "Use spybots to get information:",
        "Use Shurikens: stun towers, extractors",
        "Use invisible units: build the",
        "Use Gremlin tanks: slip them",
        "Build the invisible unit detector",
        "\"youve never built any long range",
        "\"you should use ghost bots and",
    ],
    "juno": [
        "Use the Juno: build it when their",
    ],
    "towers": [
        "Build defenses, and cover them",
    ],
    "radar": [
        "Put radars forward on the enemy's",
        "See before guessing: real sight",
        "v1a164: \"maybe you didnt have",
    ],
    "start_places": [
        "Spread our teams' starts over",
    ],
    "commander_way": [
        "Share out the work: Commander",
        "Send the Commander forward early",
    ],
    "raids": [
        "Raid unprotected extractors, found by",
        "Raid properly before expecting to",
        "Raid early ourselves: against BARb",
    ],
    "their_build_power": [
        "Destroy their build power: Construction",
    ],
    "speed": [
        "\"churn is unacceptable tho, 0.2x",
        "\"it is not acceptable for a game",
    ],
    "questions": [
        "Ask few questions, and understand",
        "\"over 2 million questions to",
    ],
    "freeze": [
        "No lag: no frame over 33 ms far",
    ],
    "leaner": [
        "\"number 1 priority is still winning",
    ],
    "chain": [
        "One plan gives every order; no",
        "Chain of command (rule): command",
        "Only command moves a unit between",
        "A gate that catches a unit taken",
    ],
    "chat": [
        "Send chat remarks to everyone",
        "Send chat remarks to allies:",
    ],
    "income": [
        "What BARb does with the same",
    ],
}

# What no record of a game holds yet -> the points that wait for it
MISSING = {
    "plan: the side's held goal, with who does it and what ends it (each player logs only its own next step)": [
        "\"you completely miss the concept",
        "Know whether we are pushing,",
        "Mind games. Owner, 2026-12-26: \"also",
        "Test a defence with small attacks,",
        "Gather enough for a strike out",
        "In team games, play the role",
        "Communism in a team: \"one player",
        "\"titan is not an answer to behemoths",
    ],
    "reasons: the price of what was chosen beside the price of what was passed over (`[ANV-ORDER]` and `[ANV-FAC]` hold the choice's own terms only)": [
        "No static build order: Anarvā",
        "Strike the enemy Commander when",
        "Choose the advanced lab and its",
        "First attack what holds a defence",
        "Value enemy buildings by what",
        "Give up exposed extractors rather",
        "Count that one big unit keeps",
        "Judge raids also by what they",
        "Take over what fits from Vritrasura's",
        "Every calculation weighs four things",
        "Choose energy by its cost, output",
        "Reclaim old solars and fusions",
        "Use assist drones for wind fields",
        "Build a lab near the front when",
    ],
    "shots: each shot fired with its target, what it hit, its splash and the stun it did (the track has the killing blow only)": [
        "Keep artillery away from raiders;",
        "Value cheap units for the enemy",
        "Count who runs and who comes",
        "Fight in lines and arcs across",
        "Spread units against splash and",
        "Attack from several sides for",
        "Dodge slow shells and stay out",
        "Fight from among the enemy's",
        "Keep our units out of the blast",
        "Fire slow heavy rockets together,",
        "Drop a bomber's whole load on",
        "Count turning and acceleration of",
        "Hills between shooter and target:",
        "Space the base against chain",
        "Know which unit can attack which,",
        "Long-range cannons shoot their economy",
    ],
    "sight: what each side saw of the other, unit by unit and second by second": [
        "Give long-range units a spotter",
        "Remember an unseen shooter by",
        "Replace a lost scout at once,",
        "Look first where our border is",
        "Deny the enemy's scouting with",
        "Scout by air when it is cheapest,",
        "Don't expect resurrection bots on",
        "Keep enough army to survive the",
        "Notice invisible attackers without a",
    ],
    "ways: for each kind of mover its ways over the map, their width, slope and water, and which way a unit took": [
        "Value every target by the way",
        "Count a slow unit only for fights",
        "Guard chokepoints with a line",
        "Make chokepoints kill zones: leave",
        "Count how many ways lead to a",
        "Never send ships to land, or",
        "Know what each kind of terrain",
        "Slopes: each kind of unit climbs",
        "Cliffs: ground too steep to walk",
        "Narrow passages and ramps: few",
        "Water: which units can walk,",
        "Ground types: some maps have",
        "Choose labs and units by the",
        "Never build an army that can't",
        "On water maps don't go straight",
        "Maps with passages: \"so the real",
        "\"do you have understanding of",
        "Land units can cross shallow",
    ],
    "footprints: the ground each building takes and the lanes it leaves (tools/walled.py has them only from a tape or a deep capture)": [
        "Build compactly: \"learn to build",
        "Compare how we place buildings,",
        "Plan the base in blocks: labs,",
        "Build from within reach, never",
    ],
    "states: cloaked, stunned, switched off, on hold fire (the recorder writes order, health and place)": [
        "Time the Commander's D-gun from",
        "Shoot Solars to switch them off:",
        "Use the spybot's electric shock",
        "Disable the anti-nuke with cloaked",
        "Park a spybot early, standing",
        "Alternate EMP sources to hold",
        "Cloak units and buildings that",
        "Value what hiding saves and wins,",
    ],
    "self-destructs: the order, and what the blast then hit": [
        "Self-destruct Fiends among the enemy",
        "Self-destruct any doomed unit in",
    ],
    "plants' queues: what a plant is making, how far, and what was cancelled": [
        "Cancel the vehicle or bot a lab",
    ],
    "wrecks: each wreck and tree with its metal, when it came and went": [
        "Wrecks, trees and rocks: which",
    ],
    "Commander's shelter: where a Commander would be safe when the ground is lost (nothing logs the look for it)": [
        "When the ground is lost, save",
    ],
    "several games: results by faction over many games, not one": [
        "Cortex loses more than the other",
    ],
    "a human ally: his orders and place beside ours (every test game has only AIs)": [
        "A companion for human players.",
    ],
}

# Not about one game's play: how we work, the page, the docs, the practice games, which games are played
NOT_PLAY = [
    "Far less code: \"you wrote a bit",
    "Learn from real players' whole",
    "Beat Liduric's replayed game, then",
    "Win BAR's built-in scenarios against",
    "Study team replays, not only",
    "Scouting design by Vritrasura: four",
    "Learn from replays by position,",
    "Send a start position in every",
    "Play BARb hard aggressive on",
    "No hardcoded numbers",
    "To be tested: one leader for",
    "Make the README short and simple,",
    "Make practice games end like",
    "Every unit moves, builds and",
    "A gate that compares them unit",
    "Reproduce a real loss in memory",
    "Learn from single games of the",
    "Build a small battle simulator",
    "\"take what helped you dominate",
    "\"play 10 4v4 on various maps,",
    "\"if someone just spams pawns",
    "The owner sent a description",
    "\"and in memory i assume you always",
    "\"add display of antinuke coverage",
    "A spectator's report has to draw",
    "The live page: \"fix the page",
    "The live page: \"also show this",
    "The live page: \"also add map",
    "The live page: the map's *Losses*,",
    "The live page: \"the map is a",
    "The live page: most questions",
    "\"the map on the gif is nice but",
    "Map roster: 1v1, 4v4 and FFA",
    "\"everything i told you in 156",
    "The warnings are read before",
]


def points(body):
    """The open points of the issue's text: every unticked box, and the plain remarks noted among them"""
    out = []
    for ln in body.replace("\r", "").split("\n"):
        m = re.match(r"\s*- \[ \] (.*)", ln) or (re.match(r"- (?!\[)(.*)", ln) if out else None)
        if m:
            t = re.sub(r"\*\*(Priority|Now|To be tested)[.:]*\*\*", "", m[1])
            out.append(re.sub(r"\s+", " ", t.replace("**", "")).strip())
    return out


def coverage(body):
    """(checked, waiting for a record {record: points}, not about play, unknown to the table, in the table but no longer open)"""
    open_ = points(body)
    checked, wait, no, new, met = [], collections.defaultdict(list), [], [], set()
    for p in open_:
        hit = lambda ws: [w for w in ws if p.startswith(w)]
        a = [w for ws in POINTS.values() for w in hit(ws)]
        b = [(r, w) for r, ws in MISSING.items() for w in hit(ws)]
        c = hit(NOT_PLAY)
        met |= {*a, *c, *(w for _, w in b)}
        if a:
            checked.append(p)
        elif b:
            wait[b[0][0]].append(p)
        elif c:
            no.append(p)
        else:
            new.append(p)
    known = {w for ws in (*POINTS.values(), *MISSING.values(), NOT_PLAY) for w in ws}
    return checked, dict(wait), no, new, sorted(known - met)


def warnings(run):
    """(every warning of a game, dearest first, as dicts; {what the record lacks: the checks that could not be made for it})"""
    g, out, blind = Game(run) if isinstance(run, str) else run, [], collections.defaultdict(list)
    for i, (name, fn) in enumerate(CHECKS.items()):
        try:
            got = fn(g) or []
        except (OSError, KeyError, IndexError, StopIteration, ValueError) as e:
            why = f"no {os.path.basename(e.filename)}" if isinstance(e, OSError) and e.filename else str(e) if isinstance(e, (OSError, ValueError)) else f"{type(e).__name__} {e}"
            blind[why].append(name)
            continue
        out += [(-(w.metal or 0), i, dict(check=name, when=clock(w.f), text=w.text, metal=None if w.metal is None else round(w.metal), points=POINTS.get(name, []))) for w in got]
    return [w for *_, w in sorted(out, key=lambda v: v[:2])], dict(blind)


def main():
    a = sys.argv[1:]
    if not a or a[0] in ("-h", "--help"):
        raise SystemExit(__doc__)
    if a[0] == "--coverage":
        if len(a) > 1:
            with open(a[1], encoding="utf-8") as fh:
                body = fh.read()
        else:
            body = subprocess.run(["gh", "issue", "view", "156", "--json", "body", "-q", ".body"], capture_output=True, encoding="utf-8", check=True, cwd=ROOT).stdout
        checked, wait, no, new, gone = coverage(body)
        print(f"{len(points(body))} open points: {len(checked)} checked by {len(CHECKS)} checks, {sum(map(len, wait.values()))} missing a record, {len(no)} not about play, {len(new)} unknown")
        for r, ps in wait.items():
            print(f"  missing {r}\n" + "\n".join(f"      {p[:90]}" for p in ps))
        for title, ps in (("UNKNOWN to the table, give each a place", new), ("in the table, no longer open in the issue", gone)):
            if ps:
                print(f"  {title}:\n" + "\n".join(f"      {p[:120]}" for p in ps))
        sys.exit(bool(new))
    ws, blind = warnings(a[0])
    if "--json" in a:
        print(json.dumps(dict(run=a[0], warnings=ws, blind=blind), ensure_ascii=False))
        return
    print(f"{a[0]}: {len(ws)} warnings from {len(CHECKS)} checks, by the metal each cost (one loss may stand in several, don't add them up)")
    for w in ws:
        print(f"  {num(w['metal']) if w['metal'] is not None else '-':>8}  {w['when']:>6}  {w['text']}  [{w['check']}]")
    for why, names in blind.items():
        print(f"  NOT CHECKED ({why}): {', '.join(names)}")


if __name__ == "__main__":
    main()
