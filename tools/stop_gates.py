"""The owner's stop gates: each one alone fails the game and stops it at once (owner, 2026-12-10: "NOT FAILING
TOGETHER, EACH ONE OF THEM STOPS THE GAME").

    opening  "BUILD MORE THAN 3 MEXES THE FIRST THREE BUILDINGS = GATE FAIL, INSTANT GAME STOP": a 4th extractor of
             ours finished before three buildings of another kind stand (the commander's own opening of 10 extractors
             and no lab while the metal ran over, the owner's game of 2026-12-10)
    stall    "STALL ENERGY AT ANY POINT DURING THE GAME - GATE FAIL, INSTANT GAME STOP": an `[ANV-STALL] ... energy
             begins` line (the engine paid less energy than was pulled: `Brain::on_frame_in`; owner, 2026-12-10: "IT IS NOT ALLOWED TO BE
             STALLING ON ENERGY AT ALL"), or the engine's stats reading our energy store at 0
    t2       "NOT BUILDING T2 BEFORE 25 MINUTES - GATE FAIL, STOPS THE GAME": the game reaches 25:00 with no lab of tier
             2 or more of ours finished
    t3       "NOT BUILDING T3 BEFORE 45 MINUTES - GATE FAIL, STOPS THE GAME": the game reaches 45:00 with no lab of tier 3
    commander  our commander not recognised at the start (`[ANV-INIT] ... ourCom=-`), the opening built blind
               (the owner, 2026-12-10: "NO YOU DIDNT FIX THE BUUILD ERROR IT RESURFACED 4 TIMES THIS WEEK")
    start    our start position refused or sent as (0,0) (`[ANV-START] ... REFUSED`; issue #97)
    boost    "not boosting the first constructor with the commander - GATE FAILURE": our first constructor finished
             with no `[ANV-ASSIST]` of the commander to a lab before it
    noradar  "RADAR NOT BUILT AFTER 2 MINUTES: FAILURE AND INSTANT END TO THE GAME" (the owner, 2026-12-10;
             moved to 2:30 by the owner, 2026-12-11: "change radar gate to no radar by 2:30"; to 3:00, 2026-12-12: "move
             the radar deadline to 3:00"): the game reaches 3:00 with no radar tower of ours finished
    spill    "ADD A STRICT GATE ON WASTING METAL: INSTANT GAME OVER, STOPPING GAME" (the owner, 2026-12-10): any metal of ours
             thrown away, the engine's `m_excess` (our team's `[HARNESS] stats`) rising at all
    duplab   "DUPLICATE LAB: INSTANT GAME ENDING GATE TRIGGER UNLESS IT IS MINUTE 40 OR MORE" (the owner, 2026-12-10): a
             second lab of a kind we already have standing, begun (its first build order) or finished before 40:00 (a rebuild after
             the first was lost, `[ANV] lost`, is none)
    compare  "EACH TIME YOU FAIL ANY OF THE GATES AND DO NOT COMPARE THE REPLAY UP TO THAT POINT TO A REAL PLAYER, YOU ARE
             FIRED" (the owner, 2026-12-10): every failure carries our game up to its second against each same-map 1v1
             winner's (stats minute by minute, both build orders); a failure without it fails here
    flee     "LOGIC GATE FAIL WHEN BUILDERS START RUNNING FROM TWO GRUNTS" (the owner, 2026-12-10, their Comet Catcher game:
             every builder and the commander ran while two Grunts took the base): any builder of ours ordered away
             from foes (`[ANV-SAFE] ... leave`); a raider is answered where it stands (a tower, the army), never by running
    churn    "add a gate that will slap you over fingers when you add more than 10 commands per minute - make it end the
             game instatnly, hard gate" (the owner, 2026-12-11): any `[ANV-CHURN]` line, an 11th order to one unit of
             ours inside a game minute (`Game::order`; a lab's unit queue is not counted). The sim ends itself on it
             (`[HARNESS] STOP churn`)
    redecide "add a hard gate on redeciding every second - you are allowed to redecide every 10 seconds max" (the owner,
             2026-12-11): any `[ANV-REDECIDE]` line, the army's mode or place changed within 10 game seconds of the last
             change (`REDECIDE_FRAMES`); the sim ends itself on it (`[HARNESS] STOP redecide`)
    insub    "ADD A NEW GATE: ANY 1 INSUBORDINANCE INSTANTLY ENDS A RUNNING GAME OR A SIMULATION" (the owner,
             2026-12-11): any `[ANV-INSUB]` line, an order from a part of the Brain that is not the unit's commander
             (`Brain::chain`, refused and never sent); the sim ends itself on it (`[HARNESS] STOP insub`)
    unbound  "implement the work done only on events. add a hard, game ending rule on any action not bound to this" (the
             owner, 2026-12-12): any `[ANV-UNBOUND]` line, a timed part, engine question or order done with no engine
             event as its cause (`core-rs/src/cause.rs`); the sim ends itself on it (`[HARNESS] STOP unbound`)
    reader   "there is one commander, one chain of command, one entity making decisions, one entity reading the world.
             breaking this must trigger a hard game stopping gate" (the owner, 2026-12-12): any `[ANV-READER]` line, an
             engine question asked outside the one world read (`cause::Reader`); the sim ends on it
    decider  (the same words): any `[ANV-DECIDER]` line, an order given outside the one decision round
             (`cause::Decider`); the sim ends on it
    comp     "WRONG ARMY COMPOSITION FOR EACH STAGE OF THE GAME - GATE FAIL": in a stage (composition.py's windows) that
             has ended, our army's metal by tier and air outside every same-map 1v1 winner's share in that stage (the
             winners' lowest to highest; all 1v1 winners when the map has none). The winners are the yardstick only

Ours is read from our `[ANV] built <kind> t=<s>s` lines, the facts of a kind (tier, lab, static, armed, air, metal)
from the winners' own `built` rows in runs/replays.db (as composition.py). A kind no player ever built is unknown and
counted nowhere. `Watch` reads a live log as it grows (swing.py); `check(path)` a whole one (decision_gate.py).

    python -I tools/stop_gates.py runs/<run> [--map NAME]
"""
import os
import re
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import composition  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DB = os.path.join(ROOT, "runs", "replays.db")
MAP = "Comet Catcher Remake 1.8"
BUILT = re.compile(r"\[ANV\] built (\w+) t=(\d+)s")
LOST = re.compile(r"\[ANV\] lost (\w+) t=(\d+)s")   # a finished unit of ours lost (`Brain::on_destroyed`)
LOST_FRAME = re.compile(r"\[ANV\] lost frame (\w+) t=(\d+)s")   # a frame of ours lost unfinished (`Brain::on_destroyed`)
STALL = re.compile(r"\]\[f=0*(\d+)\] .*?\[ANV-STALL\] f=(\d+) energy begins (.*)")
FRAME = re.compile(r"\]\[f=0*(\d+)\]")
MEXES = 3        # the owner's number: extractors allowed among the first buildings
FIRST = 3        # the owner's number: the first buildings of another kind
T2_AT = 25 * 60  # the owner's clock for tier 2
T3_AT = 45 * 60  # the owner's clock for tier 3
# a building's order: `build <def> at (x,z)`, or the plan's head `<job>@x,z first` (the first order of a game has no
# `build` line); both name one place, so a place is one building whichever line names it first (sim gateC: `mex@1008,2432
# first` and `build armmex at (1008,2432)` counted as two, and two extractors by 0:45 read as a fourth)
ORDER = re.compile(r"\[ANV-ORDER\] f=(\d+) u=\d+ (?:build (\w+) at \((-?\d+),(-?\d+)\)|(\w+)@(-?\d+),(-?\d+) first)")
INIT = re.compile(r"\[ANV-INIT\] core-rs .*?ourCom=(\S+) theirCom=(\S+)")
START = re.compile(r"\[ANV-START\] (placed .*REFUSED.*|sent \(0,0\).*)")
ASSIST = re.compile(r"\[ANV-ASSIST\] f=(\d+) u=(\d+) lab #")
FIRSTU = re.compile(r"\[ANV-(?:ORDER|GO)\] f=\d+ u=(\d+) ")
GATES = ("opening", "stall", "t2", "t3", "comp", "commander", "start", "boost", "flee", "noradar", "spill", "duplab", "insub", "churn", "redecide", "unbound", "reader", "decider", "compare")
ESTALL = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=0 .*? e=(\d+)/(\d+)")
# the Brain's own 5-second line (`[ANV-SIM]`, the measured store and income): the engine's stats come once a minute, and
# v1a53's store sat at 1.2 of 1,200 from 1:15 to the end at 1:46 between them, the gate never seeing it (the build
# installed then wrote no `[ANV-STALL]`). Empty is less than one frame's income in store (what is left inside a frame)
SIMSTALL = re.compile(r"\[ANV-SIM\] f=(\d+) m=[\d.]+/\d+ e=([\d.]+)/(\d+) make=[\d.]+/([\d.]+)")
EXCESS = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=0 .*? m=(\d+)/(\d+).*? m_excess=(\d+)")
RADAR = re.compile(r"^(arm|cor|leg)a?rad$")   # the radar towers
RADAR_AT = 3 * 60   # the owner's clock for the first radar (2:00 on 2026-12-10, 2:30 on 2026-12-11, 3:00 on 2026-12-12)
DUPLAB_AT = 40 * 60   # the owner's clock: a second lab of one kind is allowed from minute 40
INSUB = re.compile(r"\[ANV-INSUB\] f=(\d+) (.*)")
CHURN = re.compile(r"\[ANV-CHURN\] f=(\d+) (.*)")
# the owner's hard rules of 2026-12-12 (`core-rs/src/cause.rs`): work for no event, a question outside the one world
# read, an order outside the one decision round
BREACH = re.compile(r"\[ANV-(UNBOUND|READER|DECIDER)\] f=(-?\d+) (.*)")
BREACH_WHAT = {"UNBOUND": "work done for no engine event", "READER": "an engine question outside the one world read",
               "DECIDER": "an order outside the one decision round"}
REDECIDE = re.compile(r"\[ANV-REDECIDE\] f=(\d+) (.*)")
# the army's own decision line (`[ANV-ARMY] f= <mode>[ kept] (x,z)`): one without `kept` is a new decision, so the
# redecide gate is judged from it on any game, also one played before the core held its decisions and logged
# `[ANV-REDECIDE]`
ARMY = re.compile(r"\[ANV-ARMY\] f=(\d+) (\w+)( kept)? \((-?\d+),(-?\d+)\)")
CHURN_N = 10            # the owner's number (2026-12-11): at most 10 orders to one unit in a game minute
CHURN_FRAMES = 60 * 30  # a game minute
REDECIDE_FRAMES = 10 * 30  # the owner's number (2026-12-11): the army re-decides at most every 10 game seconds
FLEE = re.compile(r"\[ANV-SAFE\] f=(\d+) (\S+) #(\d+) leave at (.*)")


def clock(s):
    return f"{int(s) // 60}:{int(s) % 60:02d}"


def extractor(u):
    return "mex" in u or "moho" in u


def winners(c, mapname):
    q = ("select r.id, t.team, r.minutes from replays r join teams t on t.replay_id=r.id "
         "where r.format='1v1' and t.won=1 and r.status='done'")
    games = list(c.execute(q + " and r.map=?", (mapname,))) or list(c.execute(q))
    return [(mins, [(fr // 30, u) for fr, u in c.execute("select frame, unit from built where replay_id=? and team=?", (rid, team))])
            for rid, team, mins in games]


STATS = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=0 .*?army_m=(\d+) .*?m_inc=([0-9.]+) e_inc=([0-9.]+) "
                   r"m=(\d+)/\d+ e=(\d+)/\d+")
TECHL = re.compile(r"\[HARNESS\] tech f=(\d+) team=0 .*?mex=(\d+)/(\d+)")
SHOW = 40   # build-order entries shown a side: a log setting, not a decision


def players(c, mapname):
    """The real players held against us: the 1v1 winners on this map (every 1v1 winner when the map has none), with
    their per-minute stats and their build order (CLAUDE.md: ALWAYS COMPARE YOURSELF TO PLAYERS, NOT BARB)"""
    q = ("select r.id, t.team, r.minutes, r.file from replays r join teams t on t.replay_id=r.id "
         "where r.format='1v1' and t.won=1 and r.status='done'")
    games = list(c.execute(q + " and r.map=?", (mapname,))) or list(c.execute(q))
    out = []
    for rid, team, mins, file in games:
        st = {m: dict(m_inc=mi, e_inc=ei, army=ar, m=mc, e=ec, mex=mx) for m, mi, ei, ar, mc, ec, mx in c.execute(
            "select minute, m_inc, e_inc, army, m_cur, e_cur, mex from stats where replay_id=? and team=?", (rid, team))}
        b = [(fr // 30, u) for fr, u in c.execute(
            "select frame, unit from built where replay_id=? and team=? order by frame", (rid, team))]
        out.append(dict(name=os.path.basename(file)[:23], mins=mins, stats=st, built=b))
    return out


def shares(rows, f, a, b):
    by, _ = composition.tally(rows, f, a, b)
    army = {k: v for k, v in by.items() if k.startswith("army")}
    total = sum(army.values())
    return {k: v / total for k, v in army.items()} if total else {}


class Watch:
    """Each gate fails once, at the first moment it is seen; `fails` holds them in the order they fell."""

    def __init__(self, mapname=MAP):
        c = sqlite3.connect(DB)
        self.f = composition.facts(c)
        self.win = winners(c, mapname)
        self.rows = []          # (seconds, kind) built of ours
        self.now = 0            # the latest game second read
        self.fails = {}         # gate -> {gate, when, what, evidence}
        self.judged = set()     # composition windows judged
        self.other = 0          # buildings of another kind than an extractor so far
        self.mex = 0
        self.first = []         # the opening's buildings, in the order begun
        self.sites = set()      # places (x, z) ordered: one building a place
        self.com = None         # our commander's unit id (the first unit ordered)
        self.boosted = None     # when the commander first assisted a lab
        self.con = None         # when our first constructor was done
        self.ordered = False    # the log has our build orders: the opening is read from them, not from what finished
        self.players = players(c, mapname)
        self.stats = {}         # second -> our stats then (the harness's truth)
        self.mexn = {}          # second -> our extractors then

    def opening(self, u, s):
        if extractor(u):
            self.mex += 1
            self.first.append(u)
            if self.mex > MEXES and self.other < FIRST:
                self.fail("opening", s, f"extractor {self.mex} before {FIRST} other buildings",
                          f"{u} at {clock(s)}; first buildings {', '.join(self.first)}"[:240])
        elif self.other < FIRST:
            self.other += 1
            self.first.append(u)

    def lab(self, u, s, place):
        """a lab of ours begun or finished: a second of the same kind before 40:00 fails `duplab`"""
        d = self.f.get(u)
        if not (d and d.get("fac") and d["static"]):
            return
        seen = self.__dict__.setdefault("labsat", {})
        first = seen.setdefault(u, place)
        if first != place and place is not None and s < DUPLAB_AT:
            self.fail("duplab", s, f"a second {u} before 40:00", f"{u} at {place} ({clock(s)}); the first at {first}")

    def fail(self, gate, secs, what, evidence):
        if gate not in self.fails:
            self.fails[gate] = dict(gate=gate, when=clock(secs), secs=secs, what=what, evidence=evidence,
                                    compare=self.against(secs))
            # the ultimate gate (owner, 2026-12-10: "EACH TIME YOU FAIL ANY OF THE GATES AND DO NOT COMPARE THE REPLAY UP
            # TO THAT POINT TO A REAL PLAYER, YOU ARE FIRED"): a failure that can't be set against a real player's game
            # up to the same moment fails on its own
            if gate != "compare" and not self.fails[gate]["compare"][1]:
                self.fail("compare", secs, f"the {gate} failure has no real player's game to compare with",
                          self.fails[gate]["compare"][0][0] if self.fails[gate]["compare"][0] else "no lines")

    def against(self, secs):
        """Our game up to `secs` against each same-map winner's up to the same second: the economy and army minute by
        minute, then both build orders. Returns (lines, compared): compared is false when either side is missing."""
        lines, ok = [], bool(self.players) and bool(self.stats)
        if not self.players:
            lines.append("no real player's replay on this map or any 1v1 in runs/replays.db")
        if not self.stats:
            lines.append("none of our [HARNESS] stats up to this moment")
        if not ok:
            return lines, False
        keys = ("m_inc", "e_inc", "army", "m", "e", "mex")
        lines.append(f"up to {clock(secs)}, ours against the {len(self.players)} real player(s) who won 1v1 here "
                     "(" + ", ".join(p["name"] for p in self.players) + ")")
        lines.append("  min   " + " ".join(f"{k:>18}" for k in keys) + "   (ours | players min-median-max; * players at the minute before)")
        # each whole minute, then the failing second itself against the players at its minute's start (labelled)
        marks = [(m * 60, m) for m in range(1, secs // 60 + 1)] + ([(secs, secs // 60)] if secs % 60 else [])
        for at, m in marks:
            have = [s for s in self.stats if s <= at]
            if not have:
                continue
            o = dict(self.stats[max(have)])
            mx = [s for s in self.mexn if s <= at]
            o["mex"] = self.mexn[max(mx)] if mx else None
            row = []
            for k in keys:
                w = sorted(p["stats"][m][k] for p in self.players if m in p["stats"] and p["stats"][m].get(k) is not None)
                ws = f"{w[0]:.0f}-{w[len(w) // 2]:.0f}-{w[-1]:.0f}" if w else "-"
                ov = "-" if o.get(k) is None else f"{o[k]:.0f}"
                row.append(f"{ov:>6} | {ws:>9}")
            lines.append(f"  {clock(at):>5}" + ("*" if at % 60 else " ") + " ".join(f"{r:>18}" for r in row))
        cut = lambda b: ", ".join(f"{u} {clock(t)}" for t, u in b if t <= secs and not u.endswith("com"))
        ours = [(t, u) for t, u in sorted(self.rows) if t <= secs]
        lines.append(f"  ours built ({len(ours)}): " + (cut(ours[:SHOW]) or "nothing"))
        for p in self.players:
            b = [(t, u) for t, u in p["built"] if t <= secs and not u.endswith("com")]
            lines.append(f"  {p['name']} built ({len(b)}): " + (cut(b[:SHOW]) or "nothing"))
        return lines, True

    def feed(self, text):
        for line in text.splitlines():
            fm = FRAME.search(line)
            if fm:
                self.now = max(self.now, int(fm.group(1)) // 30)
            m = LOST.search(line)
            if m and m.group(1) in self.__dict__.get("labsdone", {}):
                self.labsdone[m.group(1)] -= 1
                if self.labsdone[m.group(1)] <= 0:
                    self.__dict__.get("labsat", {}).pop(m.group(1), None)   # none standing: the next begun is a first
            # a lab frame lost unfinished with none of its kind finished standing: the next begun is a first (sim gate
            # 2026-12-11: the Advanced Bot Lab's frame died at 13:42, the one begun at 13:48 read as a second)
            m = LOST_FRAME.search(line)
            if m and self.__dict__.get("labsdone", {}).get(m.group(1), 0) <= 0:
                self.__dict__.get("labsat", {}).pop(m.group(1), None)
            m = BUILT.search(line)
            if m:
                u, s = m.group(1), int(m.group(2))
                self.rows.append((s, u))
                if RADAR.match(u) and getattr(self, "radar_at", None) is None:
                    self.radar_at = s
                d = self.f.get(u)
                if d and d["builder"] and not d["static"] and not u.endswith("com") and self.con is None:
                    self.con = s
                    if self.boosted is None or self.boosted > s:
                        self.fail("boost", s, "the commander did not boost our first constructor",
                                  f"{u} done at {clock(s)}; the commander's first assist to a lab "
                                  + (clock(self.boosted) if self.boosted is not None else "none before it"))
                if d and d["static"] and not u.endswith("com") and not self.ordered:
                    self.opening(u, s)
                if d and d.get("fac") and d["static"]:
                    # every finished lab counts too: a second lab begun by an order no line names was missed (v1a52's four
                    # Bot Labs, v1a40's two Vehicle Plants)
                    # standing ones only: a lab rebuilt after the first was lost (`[ANV] lost`) is not a second (sim gate:
                    # the Aircraft Plant killed by raiders at 5:36, its rebuild done at 8:23)
                    done = self.__dict__.setdefault("labsdone", {})
                    done[u] = done.get(u, 0) + 1
                    if done[u] > 1 and s < DUPLAB_AT:
                        self.fail("duplab", s, f"a second {u} before 40:00", f"{u} number {done[u]} standing at {clock(s)}")
                if d and d.get("fac") and d["static"] and d["tl"] >= 2:
                    self.t2_at = min(getattr(self, "t2_at", s), s)
                if d and d.get("fac") and d["static"] and d["tl"] >= 3:
                    self.t3_at = min(getattr(self, "t3_at", s), s)
            m = ORDER.search(line)
            if m:
                # a building's first order is when it began, whether or not it is ever finished (the owner's game:
                # extractors ordered one after another, three finished in the first minute)
                site = (m.group(2) or m.group(5), m.group(3) or m.group(6))
                place = (site[1], m.group(4) or m.group(7))
                if place not in self.sites:
                    self.sites.add(place)
                    self.ordered = True
                    self.lab(site[0], int(m.group(1)) // 30, site[1])
                    self.opening(site[0], int(m.group(1)) // 30)
            if self.com is None:
                m = FIRSTU.search(line)
                if m:
                    self.com = m.group(1)   # our first order goes to the commander: it is our only unit
            m = ASSIST.search(line)
            if m and m.group(2) == self.com and self.boosted is None:
                self.boosted = int(m.group(1)) // 30
            m = INIT.search(line)
            if m and m.group(1) == "-":
                # our commander not known at the start: every plan built on it is blind (the owner's game of
                # 2026-12-10, "IT RESURFACED 4 TIMES THIS WEEK": 10 extractors, no lab, the metal running over)
                self.fail("commander", 0, "our commander not recognised at the start", m.group(0)[:200])
            m = STATS.search(line)
            if m:
                self.stats[int(m.group(1)) // 30] = dict(army=float(m.group(2)), m_inc=float(m.group(3)),
                                                         e_inc=float(m.group(4)), m=float(m.group(5)), e=float(m.group(6)))
            m = TECHL.search(line)
            if m:
                self.mexn[int(m.group(1)) // 30] = int(m.group(2)) + int(m.group(3))
            m = ESTALL.search(line)
            if m and int(m.group(2)) == 0 and int(m.group(1)) > 0:
                self.fail("stall", int(m.group(1)) // 30, "energy store empty (the engine's stats)", f"e=0/{m.group(3)}")
            m = SIMSTALL.search(line)
            if m and int(m.group(1)) > 0 and float(m.group(2)) < float(m.group(4)) / 30.0:
                self.fail("stall", int(m.group(1)) // 30, "energy store empty (the Brain's measured store)",
                          f"e={m.group(2)}/{m.group(3)} income={m.group(4)}")
            m = EXCESS.search(line)
            if m:
                x = int(m.group(4))
                if x > getattr(self, "excess", 0):
                    self.fail("spill", int(m.group(1)) // 30, f"{x - getattr(self, 'excess', 0)} metal thrown away",
                              f"m={m.group(2)}/{m.group(3)} m_excess={x}")
                self.excess = x
            m = CHURN.search(line)
            if m:
                self.fail("churn", int(m.group(1)) // 30, "more than 10 orders to one unit in a game minute",
                          m.group(2)[:200])
            m = ARMY.search(line)
            if m and not m.group(3):
                f, last = int(m.group(1)), self.__dict__.get("army_last")
                if last and f - last[0] < REDECIDE_FRAMES:
                    self.fail("redecide", f // 30, "the army re-decided within 10 s of its last decision",
                              f"f={f} {m.group(2)} ({m.group(4)},{m.group(5)}) after {last[1]} decided f={last[0]}")
                self.army_last = (f, f"{m.group(2)} ({m.group(4)},{m.group(5)})")
            m = REDECIDE.search(line)
            if m:
                self.fail("redecide", int(m.group(1)) // 30, "the army re-decided within 10 s of its last decision",
                          m.group(2)[:200])
            m = BREACH.search(line)
            if m:
                self.fail(m.group(1).lower(), max(int(m.group(2)), 0) // 30, BREACH_WHAT[m.group(1)], m.group(3)[:200])
            m = INSUB.search(line)
            if m:
                self.fail("insub", int(m.group(1)) // 30, "insubordination: an order from outside the chain of command",
                          m.group(2)[:200])
            m = FLEE.search(line)
            if m:
                self.fail("flee", int(m.group(1)) // 30, f"{m.group(2)} #{m.group(3)} ran from foes",
                          m.group(0)[:200])
            m = START.search(line)
            if m:
                self.fail("start", self.now, "our start not taken", m.group(1)[:200])
            m = STALL.search(line)
            if m:
                s = int(m.group(2)) // 30
                self.fail("stall", s, "energy stalled", m.group(3)[:160])
        self.judge()

    def judge(self):
        if self.now >= RADAR_AT and getattr(self, "radar_at", RADAR_AT + 1) > RADAR_AT:
            self.fail("noradar", RADAR_AT, f"no radar by {RADAR_AT // 60}:{RADAR_AT % 60:02d}", f"first radar: {getattr(self, 'radar_at', None)}")
        if self.now >= T2_AT and getattr(self, "t2_at", T2_AT + 1) > T2_AT:
            self.fail("t2", T2_AT, "no tier 2 lab by 25:00", f"labs: {self.labs()}")
        if self.now >= T3_AT and getattr(self, "t3_at", T3_AT + 1) > T3_AT:
            self.fail("t3", T3_AT, "no tier 3 lab by 45:00", f"labs: {self.labs()}")
        for a, b in composition.WINDOWS:
            if (a, b) in self.judged or self.now < b * 60:
                continue
            self.judged.add((a, b))
            held = [rows for mins, rows in self.win if mins >= b]
            if len(held) < 2:
                continue
            ours = shares(self.rows, self.f, a, b)
            theirs = [shares(rows, self.f, a, b) for rows in held]
            off = []
            for k in sorted(set(ours).union(*theirs)):
                lo, hi = min(t.get(k, 0) for t in theirs), max(t.get(k, 0) for t in theirs)
                o = ours.get(k, 0)
                if o < lo - 1e-9 or o > hi + 1e-9:
                    off.append(f"{k} {o:.0%} (winners {lo:.0%}-{hi:.0%})")
            if off:
                self.fail("comp", b * 60, f"army composition {a}:00-{b}:00 outside every winner's", "; ".join(off))

    def labs(self):
        return ", ".join(f"{u} {clock(s)}" for s, u in self.rows if self.f.get(u, {}).get("fac") and self.f[u]["static"]) or "none"


def our_teams(g00):
    """Our teams in a game: every `[aiN]` of the start script named Anarva."""
    try:
        text = open(os.path.join(g00, "script.txt"), encoding="utf-8", errors="replace").read()
    except OSError:
        return []
    return [int(t) for t in re.findall(r"\[ai\d+\]\s*\{(?:[^{}]|\{[^{}]*\})*?shortname=Anarva;(?:[^{}]|\{[^{}]*\})*?team=(\d+);", text)]


def orders_of(g00):
    """Every order to a unit of ours in a finished game, as (frame, unit, what), with where it was read; None when the
    game left no record of its orders. An in-memory game writes its tape (`orders_t<team>.txt`, `tape::note_order`); a
    real game's tape holds no orders, so they come from its deep capture (`runs/replays_deep.db` `d_cmd`, `ours-<run>`,
    from `game_view.py capture`). A lab's queue (a tape `35 <lab> <def> <opt>`, a capture `build:` with no place) is
    production, not an order a unit follows, and is left out, as the live gate leaves out `produce`"""
    teams = our_teams(g00)
    tapes = [os.path.join(g00, f"orders_t{t}.txt") for t in teams]
    if tapes and all(os.path.isfile(t) for t in tapes):
        out = []
        for t in tapes:
            for line in open(t, encoding="utf-8", errors="replace"):
                m = re.match(r"\[f=0*(-?\d+)\] (\d+) (-?\d+)(.*)", line)
                if not m or m.group(2) == "4" or "[ANV-" in line:
                    continue
                if m.group(2) == "35" and "Vec3" not in m.group(4):
                    continue
                out.append((int(m.group(1)), int(m.group(3)), f"{m.group(2)}{m.group(4)[:80]}"))
        return out, "tape"
    run = os.path.basename(os.path.dirname(os.path.abspath(g00)))
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    if not teams or not os.path.isfile(deep):
        return None, "none"
    c = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
    rows = c.execute(
        f"select f, u, cmd, params from d_cmd where replay_id=? and team in ({','.join('?' * len(teams))}) "
        "and source != 'lua' and u is not null order by f", (f"ours-{run}", *teams)).fetchall()
    c.close()
    if not rows:
        return None, "none"
    return [(f, u, f"{cmd} {p or ''}"[:80]) for f, u, cmd, p in rows
            if not (cmd.startswith("build:") and len((p or "").split(",")) < 3)], "capture"


def churn(orders):
    """The first 11th order to one unit inside a game minute, or None (the live gate's count, `Game::order`)."""
    seen = {}
    for f, u, what in orders:
        q = seen.setdefault(u, [])
        q.append(f)
        if len(q) > CHURN_N:
            first = q.pop(0)
            if f - first < CHURN_FRAMES:
                return f, u, f - first, what
    return None


def check(path, mapname=MAP, back=False):
    """The stop gates on a game's infolog; `back` also judges, from the game's own order record, the gates a game played
    before they logged themselves (churn): a finished game with no record of its orders is `blind`, never a pass"""
    w = Watch(mapname)
    w.feed(open(path, encoding="utf-8", errors="replace").read())
    if back and "churn" not in w.fails:
        orders, source = orders_of(os.path.dirname(path))
        if orders is None:
            w.fails["blind"] = dict(gate="blind", when="-", secs=0, what="no record of the game's orders (no order tape, no deep capture)",
                                    evidence="churn not judged", compare=([], True))
        else:
            hit = churn(orders)
            if hit:
                f, u, span, what = hit
                w.fail("churn", f // 30, "more than 10 orders to one unit in a game minute",
                       f"f={f} u={u} {CHURN_N + 1} orders in {span} frames, the last {what} ({source})")
    return sorted(w.fails.values(), key=lambda x: x["secs"])


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    mapname = sys.argv[sys.argv.index("--map") + 1] if "--map" in sys.argv else MAP
    run = sys.argv[1]
    path = run if os.path.isfile(run) else os.path.join(run, "g00", "infolog.txt")
    fs = check(path, mapname)
    for x in fs:
        print(f"  STOP [{x['gate']:7}] {x['when']:>6}  {x['what']}: {x['evidence']}")
        for ln in x["compare"][0]:
            print("    " + ln)
    print("FAIL" if fs else "PASS")
    sys.exit(1 if fs else 0)


if __name__ == "__main__":
    main()
