"""The decision gate: does the Brain carry out what it decides, and do its decisions agree with each other?

Owner, 2026-12-09: "HOW DO YOU MAKE A DECISION AND THEN DROP IT" / "i need you to add more gates - dropping orders
repeatedly, conflicting decisions, etc - with instant priority".

    python -I tools/decision_gate.py runs/sim/<name>      # an in-memory game, before every install
    python -I tools/decision_gate.py runs/<run>           # a real game (also in overview.py and /api/flags)

It reads the game's own `[ANV-*]` lines (real or in-memory: the same record) and FAILs on any of:

  dropped    a decision made and then dropped: `[ANV-BELOW] below nothing: <kind>` followed by `no job for it`, the
             same kind REPEAT times or more (v1a36: the Advanced Vehicle Plant 270 times, 7:46 to 23:02)
  outbid     a decision carried out (`carried out: <kind>@site`) and the same builder sent elsewhere before the job
             was given (`[ANV-GO]`): to a lab to help, a wreck, a frame (`[ANV-ASSIST]`, `[ANV-RECLAIM]`), or to
             nothing (decided again with no job given since; told only where the record has `[ANV-GO]`). Counted under
             `decide`: it is the same fault by another door (v1a37: 172 of 281, the second lab 11 times, never begun)
  none-left  `no decision left`: every decision made at a pick was dropped, REPEAT times or more
  re-order   the same building ordered at the same site REPEAT times or more (an order that never becomes a building)
  site       a lab site chosen and then dropped (`[ANV-LABSITE] ... dropped`), and plans gone stale because their order
             was dropped, REPEAT times or more for one builder
  conflict   two decisions that undo each other: a building of ours reclaimed by us (`[ANV-EAT]`) while the same kind
             is ordered or searched a site within WINDOW seconds either side; any lab of ours reclaimed
  scout      a scout sent again to where the last went with nothing more seen (`seen=` unchanged), REPEAT in a row
  attack     an attack begun on a forecast of losing more than it kills (`[ANV-ATT] attack of N: ... killed<loss`),
             REPEAT times or more
  flip       the army's stance going A -> B -> A over three looks, FLIPS times or more in one game minute

The generic gates (owner, 2026-12-09: "gates should be generic enough to be useful in unforseen situations" / "why
limit it to labs"). They name no kind, no tag and no subsystem, so a fault nobody foresaw still trips one:

  loop       ANY `[ANV-*]` line written again word for word (its frame aside) LOOP times or more: the same decision
             on the same inputs, whoever made it
  reverse    ANY subject (a `u=`/`#` id, else the subsystem) of ANY tag going A -> B -> A, FLIPS times in a minute (not `to P` / `at P` / `to Q`: it reached P and went on)
  swing      ANY weighed number (`key=value`) of ANY subject of ANY tag crossing zero and back, FLIPS times in a game
             minute: a value that says yes, no, yes on the next looks is weighing its noise, and what it decides goes
             back and forth with it (owner, 2026-12-10: "we need an anti-swing gate"; the in-memory gate game 8:00,
             the whole army's `att=` -11, +53, -55, -22, +50 on one body, the stance `intercept` / `attack` 10 times)
  site       ANY line that says an order, a site or a job was dropped, for any kind of building or unit (`[ANV-DROP]`,
             `... dropped`), grouped by subsystem and kind
  unbuilt    a kind ordered REPEAT times or more and never built in the whole game
  ledger     each stance's ledger closed by what happened: the metal we lost against the metal we killed in the
             minutes the army held that stance; a stance that lost more than it killed
  forecast   forecasts closed against what came (`came/all` by lead): a lead of which less than half came
  waste      metal thrown away (`m_excess`, or the store full at the minute's sample where the record has none) in
             WASTE minutes or more
  tier       minutes in which they field an army of a tier we field none of (`[HARNESS] tech armyM`)
  knowing    minutes past KNOW_FROM in which more than half of what they made is unplaced (`unplaced=`/`made=`)
  winners    each of income, army and extractors: the first minute it stood under the median of the players who won
             1v1 on this map two minutes running (never BARb; `swing.players`)
  attrition  ANY kind of ours, unit or building, of which most that were made died while it went on being made: made n,
             died d, and what killed it (the capture's `blind.txt`; v1a37: 51 Januses made, 50 dead, 13 to Tzars)
  scouting   the core essential of knowing what they have (owner, 2026-12-09: "a lack of scouting gate ... core
             essentials that will not change"): minutes past LOOK_FROM in which no building of theirs was in sight for
             LOOK_AGE seconds or more (`[ANV-COVER] look=`), and scouts that died before they arrived more often than
             they arrived (`[ANV-SCOUT] dead` against `end`)
  radar      the core essential of seeing what comes: minutes past LOOK_FROM in which less than all the metal of our
             buildings stood inside a radar of ours (`[ANV-COVER] radar=lit/all dark=n`), and, where the capture has
             them, our losses to a killer neither in sight nor on radar when it hit (`blind.txt`)
  notrigger  a rule that does not trigger and should (owner, 2026-12-10: "add a no-trigger gate (rules that dont
             trigger but should)"). A rule that never fires writes no line, so it is read from the source: every
             `"[ANV-TAG] ..."` line the code under `core-rs/src` can write is one rule (`rules`), and each line of the
             game is given to the most exact rule it fits. Named by no rule: one that fired in each of the last REPEAT
             games of this kind and not in this one (stopped); one that fires in every real game and never in memory,
             or the other way round (the world model and the engine disagree on whether its case arises); one no game
             in the book has ever fired (dead, or its condition cannot hold)
  unmet      anything of theirs that hit ours and was then refused an answer, by no kind: after its hit
             (`[ANV-HITB] ... #id hit`), a refusal naming it (`[ANV-SKIP] ... #id`) with no answer sent (`[ANV-POST]
             ... #id`) in between. v1a47: Grunt #7706 hit an extractor at 2:43 and was refused six times on
             `save=1525 loss=30 held=2142` while it killed it; 53 of 55 refusals in minutes 3 and 4 were so
  rate       more decisions than observations: a minute with more orders given to units than engine events seen
             (`[ANV-RATE] orders= ev=`); refuses (owner, 2026-12-10: "NEVER MORE THAN 1 DECISION PER ONE OBSERVATION")
  rate-warn  fewer than OBS_PER_ORDER (50; `--obs N`) events an order in a minute: decisions taken again where nothing
             was seen to change (owner, 2026-12-10: "1 DECISION FOR EVERY 50 OBSERVATIONS (WARNING), ADJUSTABLE")
  blind      a gate whose input this record does not hold. Never a pass: a real game that lacks it has lost a log
             line, an in-memory game that lacks it is a gap of the world model

    python -I tools/decision_gate.py runs/sim/gate --ratchet        # no gate worse than at the last install
    python -I tools/decision_gate.py runs/sim/gate --ratchet --set  # after a PASS: the new counts are the bar
    python -I tools/decision_gate.py runs/<real> --model runs/sim/gate   # what the real game shows and memory does not

  extractors, passive, repair, idle, wrecks, stall
             what we own and leave untended (`tending`): extractors lost while the army stood at home; the army at
             home while the stronger; things left hurt with nobody repairing; builders with no job; metal dead on the
             field and nobody reclaiming or raising it (`[ANV-CARE]`, once a minute); the energy store standing empty.
  concept    a part that acts and does not do what it is for, by no name: any part most of whose lines say it did
             nothing (none, nothing, dropped, refused...), and any number in any line that cannot be (not a number,
             or ABSURD times its own key's usual size), and any number a part writes of itself (a line with no unit
             in it) that is usually something, fell to nothing for WINDOW seconds and LOOP lines or more and came back, the most lines first (v1a46: the
             army's `ours=0` with 3 to 16 units in it, 2:43 to 5:23: no raid and no attack in those minutes).
             It feeds itself (`learned`): every game's shape is written to `runs/concept_book.json` (each part's lines
             and how many said nothing, each number's usual size, each fault without its numbers) and the next game
             is read against it: a part that wrote in each of the last REPEAT games and is silent now, a number whose
             usual size left the range the games before kept, and how many games in a row each fault has stood.

The ratchet (`tools/gate_baseline.json`): `decide` and `conflict` are 0, every other gate may not count more faults
than the bar, and the bar only goes down. `tools/gate.py` runs the in-memory game, this gate and `perf_check` and
stamps the pass; `tools/install.ps1` refuses without a stamp newer than the code.

REPEAT, WINDOW, FLIPS, LOOP, WASTE and KNOW_FROM are tool settings (what counts as "again"), not decisions of the
Brain. `faults(path)` returns the list for `tools/live.py` (`/api/flags`, the page's "What is wrong" card): each
{gate, part, what, evidence, when}.
"""
import collections
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

REPEAT = 3     # a thing done three times with nothing changed is a loop, not a retry
WINDOW = 60    # seconds either side of a reclaim in which ordering the same kind contradicts it
CONFLICT = 48  # WINDOW for the `conflict` gate, 20% looser (the owner, 2026-12-14)
DECIDE = 3.6   # REPEAT for the `decide` gate, 20% looser (the owner, 2026-12-14)
RATE = 1.2     # orders an event the `rate` gate refuses over (1, +20%: the owner, 2026-12-14)
KIND = re.compile(r"((?:arm|cor|leg)[a-z0-9_]+)")
FLIPS = 12     # (10, +20%: the owner, 2026-12-14, "you are allowed to losen all gates by 20%") stance reversals in one game minute
LOOP = 10      # one line written word for word this often
WASTE = 3      # minutes throwing metal away
LOOK_FROM = 5   # the minute from which no radar or no look is a fault (same-map winners: first radar 2:45-3:34, 2-3 by 5:00)
LOOK_AGE = 120  # seconds without a building of theirs in sight that count as not scouting (a scout crosses this map in ~60)
KNOW_FROM = 10  # the minute from which most of theirs unplaced is a fault (a winner's first scout is home by then)
STALL = 3      # minutes the energy store stood empty at the sample
ABSURD = 1000  # a number this many times its own key's usual size cannot be a weighed value
NULL = re.compile(r"\b(none|nothing|dropped|refused|gave up|no path|unreachable|skipped)\b(?!=)")
NUM = re.compile(r"\b([a-z_]+)=(-?(?:\d+\.?\d*|inf|nan|NaN))(?![\d/,:])")
ZERO = ("decide", "conflict", "flip", "reverse", "swing", "rate", "opening", "stall", "t2", "t3", "comp", "commander", "start", "boost", "flee", "noradar", "spill", "duplab")   # gates the ratchet holds at 0 (flip, reverse: the owner, 2026-12-10, "fix it": the army going back and forth refuses an install)
# the decision rate (owner, 2026-12-10: "1 DECISION FOR EVERY 50 OBSERVATIONS (WARNING), ADJUSTABLE BUT NEVER MORE THAN
# 1 DECISION PER ONE OBSERVATION (ERROR)"): orders given to units a minute against the engine's events that minute
# (`[ANV-RATE] orders= ev=`); fewer than OBS_PER_ORDER events an order is the warning (`rate-warn`, work), fewer than one
# is the error (`rate`, refuses). A tool setting: `--obs N`
OBS_PER_ORDER = 50
SHOWN = 6      # faults printed per generic gate (the count is whole)
FPS = 30
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BASE = os.path.join(ROOT, "tools", "gate_baseline.json")
BOOK = os.path.join(ROOT, "runs", "concept_book.json")   # what every part did in every game: the gate feeds itself
SRC = os.path.join(ROOT, "core-rs", "src")
LIT = re.compile(r'"(\[ANV(?:-[A-Z]+)?\]) ((?:[^"\\]|\\.)*)"', re.S)   # a line the code can write: its tag, its text
HOLE = re.compile(r"\{[^{}]*\}")                                         # a value written into it
RULES = None   # tag -> [(pattern, the rule as written)], the most exact first (`rules`)
SHAPE = {}     # log path -> the shape of the game last read from it (`faults` fills it, `main` writes it to the book)
GATE = {"decide": "decide", "orders": "orders", "conflict": "conflict", "scout": "scout", "army": "army"}
TAG = re.compile(r"\[(ANV(?:-[A-Z]+)?)\] (.*)")
FRAME = re.compile(r"\bf=\d+ ?")
SUBJ = re.compile(r"(?:u=|#)(\d+)")
WORD = re.compile(r"[a-z][a-z-]+")
PLACE = re.compile(r"\s*@?\(?(-?\d+),\s*(-?\d+)\)?")   # the place written straight after a subject's state word
STAT = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=(\d) .*?army_m=(\d+) static_m=(\d+) m_inc=([\d.]+) "
                  r"e_inc=\d+ m=(\d+)/(\d+) e=\d+/\d+ killed_m=(\d+) lost_m=(\d+)(?:.*? m_excess=(\d+))?")
TECH = re.compile(r"\[HARNESS\] tech f=(\d+) team=(\d) .*?mex=(\d+)/(\d+).*?armyM=(\d+)/(\d+)/(\d+)")
CAME = re.compile(r"<(\d+):(\d+)/(\d+)")
CARE = re.compile(r"\[ANV-CARE\] f=(\d+) mex=(\d+) hurt=(\d+) hurt_n=(\d+) builders=(\d+) repairing=(\d+) "
                  r"reclaiming=(\d+) idle=(\d+) rez=(\d+) (?:turned=\S+ )?stance=(\w+)")
ESTORE = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=0 .*? e=(\d+)/(\d+)")
# both stores and what was thrown away of each so far, team 0
BOTH = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=0 .*? m=(\d+)/(\d+) e=(\d+)/(\d+).*? m_excess=(\d+).*? e_excess=(\d+)")
FORCE = re.compile(r"\[ANV-ARMY\] f=(\d+) (\w+) .*? ours=(\d+) enemy=(\d+)")
HOME = ("defend", "intercept", "retreat")   # the stances in which the army stands at home
KNOW = re.compile(r"\[ANV-ARMY\] f=(\d+) .*? made=(\d+) .*?unplaced=(\d+)")
BUILT = re.compile(r"\[ANV\] built (\w+)")
DROPPED = re.compile(r"\[(ANV-[A-Z]+)\] f=(\d+) (.*)")


def mm(f):
    s = int(f) // FPS
    return f"{s // 60}:{s % 60:02d}"


def log_of(run):
    """A run folder, its g00, or the infolog itself."""
    for p in (run, os.path.join(run, "infolog.txt"), os.path.join(run, "g00", "infolog.txt")):
        if os.path.isfile(p):
            return p
    raise SystemExit(f"no infolog under {run}")


def winners(path):
    """the same-map 1v1 winners' medians by minute (`swing.players`), or None when the library can't be read"""
    import contextlib
    import io
    mapname = "Comet Catcher Remake 1.8"
    script = os.path.join(os.path.dirname(path), "script.txt")
    if os.path.isfile(script):
        m = re.search(r"(?im)^\s*mapname\s*=\s*([^;\r\n]+)", open(script, encoding="utf-8", errors="replace").read())
        if m:
            mapname = m[1].strip()
    here = os.getcwd()
    try:
        os.chdir(ROOT)
        sys.path.insert(0, os.path.join(ROOT, "tools"))
        import swing
        with contextlib.redirect_stdout(io.StringIO()):
            return swing.players(mapname)
    except Exception:
        return None
    finally:
        os.chdir(here)


def rate(add, path):
    """The decision rate: each minute's orders against its observations (the engine's events, the update excluded)."""
    rows = []
    for line in open(path, encoding="utf-8", errors="replace"):
        m = re.search(r"\[ANV-RATE\] f=(\d+) q=\d+ q_ms=\d+ ev=(\d+) orders=(\d+)(?: by=\S*)?(?: orders_by=(\S+))?", line)
        if m:
            rows.append((int(m.group(1)), int(m.group(2)), int(m.group(3)), (m.group(4) or "-").split(",")[:4]))
    if not rows:
        add("blind", "rate: no `[ANV-RATE] orders=` lines (a record from before them)", "", 0)
        return
    for f, ev, n, who in rows:
        if n > RATE * ev:
            add("rate", "more decisions than observations",
                f"the minute to {mm(f)}: {n} orders against {ev} events ({n / max(ev, 1):.1f} an event; at most {RATE:g}); "
                f"by {' '.join(who)}", f)
        elif n * OBS_PER_ORDER > ev:
            add("rate-warn", f"more than one decision per {OBS_PER_ORDER} observations",
                f"the minute to {mm(f)}: {n} orders against {ev} events ({ev / max(n, 1):.1f} events an order; "
                f"at least {OBS_PER_ORDER}); by {' '.join(who)}", f)


_FAULTS = {}   # a log's path -> ((mtime, size), its faults): one per game asked about in this process


def faults(path):
    """Every fault of one game's log (`_faults`), worked out once per state of the log: the live page's Gates card asked
    for them twice a refresh, once itself and once through the stop gate `recurring` (`stop_gates.fault_parts`), 2 x
    ~25 s of v1a77's 142 s (owner, 2026-12-19: "10 hours wait"). The log's time and size are the key: a finished game's
    never change, so it is judged once; how a fault is counted is not touched"""
    try:
        st = os.stat(path)
        # the stop gate `recurring` asks with ANV_RECURRING set, and the faults then leave it out: asked so, a key apart
        key = (st.st_mtime, st.st_size, bool(os.environ.get("ANV_RECURRING")))
    except OSError:
        return _faults(path)
    was = _FAULTS.get(os.path.abspath(path))
    if not (was and was[0] == key):
        was = _FAULTS[os.path.abspath(path)] = (key, _faults(path))
    return [dict(x) for x in was[1]]


def _faults(path):
    out = []

    def add(part, what, evidence, f, gate=None):
        out.append({"gate": gate or part, "part": part, "what": what, "evidence": evidence, "when": mm(f)})

    same = collections.defaultdict(list)        # (tag, the line without its frame) -> frames
    states = collections.defaultdict(list)      # (tag, subject) -> [(frame, state)]
    drops = collections.defaultdict(list)       # (tag, kind) -> [(frame, line)]
    built, stats, tech, came, know = collections.Counter(), {}, {}, None, {}
    frame_of = re.compile(r"\bf=(\d+)")

    dec = re.compile(r"\[ANV-(?:DECIDE|BELOW)\] f=(\d+) u=(\d+) (.*)")
    order = re.compile(r"\[ANV-ORDER\] f=(\d+) u=(\d+) build (\w+) at \((-?\d+),(-?\d+)\)")
    site = re.compile(r"\[ANV-LABSITE\] f=(\d+) (\w+) site \((-?\d+),(-?\d+)\) (.*dropped.*)")
    search = re.compile(r"\[ANV-LABSITE\] f=(\d+) search (\w+)")
    stale = re.compile(r"\[ANV-PLAN\] f=(\d+) u=(\d+) stale: its order was dropped")
    eat = re.compile(r"\[ANV-EAT\] f=(\d+) (\w+) #(\d+)")
    scout = re.compile(r"\[ANV-SCOUT\] f=(\d+) send (\w+)#\d+ to \((-?\d+),(-?\d+)\).* seen=(-?[\d.]+)")
    att = re.compile(r"\[ANV-ATT\] f=(\d+) attack of (\d+): (\S+).*? killed=(-?[\d.]+) loss=(-?[\d.]+)")
    army = re.compile(r"\[ANV-ARMY\] f=(\d+) (\w+) \(")
    jam = re.compile(r"\[ANV-JAM\] f=(\d+) (\w+)#(-?\d+)@\S+ hid \w+ killed by unseen #-?\d+: hid=(-?[\d.]+)")
    kind = re.compile(r"(\w+)@-?\d+,-?\d+ v=")

    below = {}                                  # builder -> kinds its last decision found below nothing
    dropped = collections.defaultdict(list)     # kind -> frames
    none_left, orders, sites = [], collections.defaultdict(list), []
    stales = collections.defaultdict(list)
    eats, wanted = [], collections.defaultdict(list)   # kind -> frames it was ordered or searched a site
    scouts, attacks, stances = [], [], []
    hides = collections.defaultdict(list)       # (kind, id) of a jammer of theirs -> [(frame, metal it had hidden)]
    labs = set()
    carried, outbid = {}, collections.defaultdict(list)   # builder -> (frame, kind); (kind, by) -> frames
    cover, sc_end = {}, collections.Counter()             # minute -> (lit, all, radars, dark, look, theirs)
    # (a help taken, `over the lead`: the line `under the lead ... (carried)` logs one refused, and read as sent, the
    # builder that went to its carried-out Solar counted as sent to the lab, 11 times at 9:42-10:04 in sim es17)
    elsewhere = re.compile(r"\[(ANV-ASSIST|ANV-RECLAIM)\] f=(\d+) u=(\d+) (\w+)(?!.* under the lead )")
    go, went = re.compile(r"\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@"), False   # every job given (records from 2026-12-09 on)
    cov = re.compile(r"\[ANV-COVER\] f=(\d+) radar=(\d+)/(\d+) radars=(\d+) dark=(\d+) look=(-?\d+) theirs=(\d+)")
    sc_how = re.compile(r"\[ANV-SCOUT\] f=\d+ (end|dead)\b")
    null, total = collections.Counter(), collections.Counter()      # tag -> lines that say "nothing"; all its lines
    whole = collections.defaultdict(list)                           # (tag, key) -> [(frame, value)] of the lines with no unit in them
    swings = collections.defaultdict(list)                          # (tag, subject, key) -> [(frame, sign)], kept only when the sign changes
    known, fired = rules(), collections.Counter()                   # the lines the code can write; those this game wrote
    nums, first_null = collections.defaultdict(list), {}            # (tag, key) -> [(|value|, frame, value)]
    stores = {}                                           # minute -> (m, its cap, e, its cap, m thrown, e thrown)
    care, estore, force = {}, {}, {}                      # minute -> the care line; the energy store; (stance, ours, enemy)
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if "[ANV-CARE]" in line:
                m = CARE.search(line)
                if m:
                    care[int(m[1]) // (60 * FPS)] = tuple(int(m[i]) for i in range(2, 10)) + (m[10],)
            elif "[ANV-ARMY]" in line:
                m = FORCE.search(line)
                if m:
                    force.setdefault(int(m[1]) // (60 * FPS), []).append((m[2], int(m[3]), int(m[4])))
            if "[HARNESS]" in line:
                m = ESTORE.search(line)
                if m:
                    estore[int(m[1]) // (60 * FPS)] = (int(m[2]), int(m[3]))
                m = BOTH.search(line)
                if m and not int(m[1]) % (60 * FPS):
                    stores[int(m[1]) // (60 * FPS)] = tuple(int(m[i]) for i in range(2, 8))
                m = STAT.search(line)
                if m:
                    stats.setdefault(int(m[1]), {})[int(m[2])] = (
                        int(m[3]), float(m[5]), int(m[6]), int(m[7]), int(m[8]), int(m[9]), m[10] and int(m[10]))
                m = TECH.search(line)
                if m:
                    tech.setdefault(int(m[1]), {})[int(m[2])] = (int(m[3]) + int(m[4]), int(m[5]), int(m[6]), int(m[7]))
                continue
            if "[ANV" not in line:
                continue
            m = TAG.search(line)
            if m:
                tag, text = m[1], m[2].rstrip()
                fm = frame_of.search(text)
                fr = int(fm[1]) if fm else 0
                same[(tag, FRAME.sub("", text))].append(fr)
                total[tag] += 1
                for rx, rule in known.get(tag, ()):
                    if rx.match(text):
                        fired[rule] += 1
                        break
                if NULL.search(text):
                    null[tag] += 1
                    first_null.setdefault(tag, (fr, text[:150]))
                own = not SUBJ.search(text)
                s_m = SUBJ.search(text)
                keyed = set()       # a key written twice in one line is two things (the job's  value, then its facing)
                for k, v in NUM.findall(text):
                    if k not in ("f", "u", "t"):
                        x = float(v)
                        first, _ = k not in keyed, keyed.add(k)
                        if first and x == x and abs(x) != float("inf") and x != 0.0:
                            sw = swings[(tag, s_m[1] if s_m else "", k)]
                            sg = x > 0.0
                            if not sw or sw[-1][1] != sg:
                                sw.append((fr, sg))
                        if own and fr:
                            whole[(tag, k)].append((fr, x))
                        if abs(x) != float("inf"):      # inf is written for "never": a word, not a weighed value
                            nums[(tag, k)].append((abs(x) if x == x else float("inf"), fr, v))
                sm = SUBJ.search(text)
                rest = FRAME.sub("", text)
                rest = rest[sm.end() - (len(text) - len(rest)):] if sm and sm.end() > (len(text) - len(rest)) else rest
                # a line with no `#id` that begins with a unit kind is about that kind, not the subsystem's state: the
                # shots of one kind on another (`[ANV-LAND] armcroc_armcl_missile on corraid`, then `corraid_... on armkam`)
                # read as one subject turning back 14 times a minute while two units fought (sim gate 18:00)
                lead = None if sm else re.match(r"\s*((?:arm|cor|leg)[a-z0-9]+)[a-z0-9_]*\s", rest)
                if lead:
                    rest = rest[lead.end():]
                # where the subject stands (`#1000 at (1022,2274) to (1384,2336) move`) is a reading, not its decision: the
                # word after it is. Read as the state, the commander's rescue went `at` / `done` 10 times in minute 20 of
                # the gate game in memory (f=36975-37185) where its refusals (`at (..) none: ...`) and its moves were both
                # `at`, the place its own position
                if sm:
                    here = re.match(r"\s*at \(-?[0-9.]+,-?[0-9.]+\)", rest)
                    if here:
                        rest = rest[here.end():]
                w = WORD.search(rest)
                if w and fm:
                    # one subject's lines in one frame are one decision, its reading and then its result: the state is
                    # the last of them, its word and the kind it names before any weighed value. Each line a state, a
                    # builder's `nothing short` / `carried out` read as a turn back at every pick (the gate game in
                    # memory, 23:00: #2582 6 picks, 12 "reversals"; its jobs radar, radar, solar, radar: owner,
                    # 2026-12-10, approved: "count a decision by the job it carried out")
                    st = states[(tag, sm[1] if sm else (lead[1] if lead else ""))]
                    head = rest[w.end():].split("=", 1)[0]
                    kd = KIND.search(head)
                    word = f"{w[0]} {kd[1]}" if kd else w[0]
                    pl = PLACE.match(rest, w.end())
                    now = (fr, word, (pl[1], pl[2]) if pl else None)
                    if st and st[-1][0] == fr:
                        st.pop()
                    if not st or st[-1][1] != word:
                        st.append(now)
                if tag == "ANV-DROP" or "dropped" in text:
                    k = re.search(r"\b((?:arm|cor|leg)\w+)", text)
                    drops[(tag, k[1] if k else "-")].append((fr, text))
                if tag == "ANV":
                    b = BUILT.search(line)
                    if b:
                        built[b[1]] += 1
                elif tag == "ANV-SAFE" and "came/all" in text:
                    came = (fr, [(int(a), int(b), int(c)) for a, b, c in CAME.findall(text)])
                elif tag == "ANV-ARMY":
                    k = KNOW.search(line)
                    if k:
                        know[int(k[1]) // (60 * FPS)] = (int(k[2]), int(k[3]))
            m = dec.search(line)
            if m:
                f, u, rest = int(m[1]), m[2], m[3]
                if rest.startswith("below nothing:"):
                    below[u] = sorted(set(kind.findall(rest)))
                elif rest.startswith("carried out:"):
                    below.pop(u, None)
                    if u in carried and went:   # decided again with no job given since: carried out to nothing
                        outbid[(carried[u][1], "nothing")].append(carried[u][0])
                    k = re.search(r"carried out: (\w+)@", rest)
                    carried[u] = (f, k[1] if k else "?")
                elif rest.startswith("no job for it"):
                    for k in below.pop(u, ["(no site)"]):
                        dropped[k].append(f)
                elif rest.startswith("no decision left"):
                    none_left.append(f)
                continue
            m = elsewhere.search(line)
            if m:
                if m[3] in carried:
                    f0, k = carried.pop(m[3])
                    outbid[(k, ("help at a " if m[1] == "ANV-ASSIST" else "reclaim of a ") + m[4])].append(f0)
                continue
            m = go.search(line)
            if m:
                went = True
                if carried.get(m[2], (0, ""))[1] == m[3]:
                    carried.pop(m[2])
                continue
            m = cov.search(line)
            if m:
                cover[int(m[1]) // (60 * FPS)] = tuple(int(x) for x in m.groups()[1:])
                continue
            m = sc_how.search(line)
            if m:
                sc_end[m[1]] += 1
            m = order.search(line)
            if m:
                carried.pop(m[2], None)
                orders[(m[3], m[4], m[5])].append(int(m[1]))
                wanted[m[3]].append(int(m[1]))
                continue
            m = site.search(line)
            if m:
                sites.append((int(m[1]), m[2], m[3], m[4], m[5].strip()))
                labs.add(m[2])
                continue
            m = search.search(line)
            if m:
                wanted[m[2]].append(int(m[1]))
                labs.add(m[2])
                continue
            m = stale.search(line)
            if m:
                stales[m[2]].append(int(m[1]))
                continue
            m = eat.search(line)
            if m:
                eats.append((int(m[1]), m[2], m[3]))
                continue
            m = scout.search(line)
            if m:
                scouts.append((int(m[1]), m[2], (m[3], m[4]), m[5]))
                continue
            m = att.search(line)
            if m:
                attacks.append((int(m[1]), int(m[2]), m[3], float(m[4]), float(m[5])))
                continue
            m = jam.search(line)
            if m:
                hides[(m[2], m[3])].append((int(m[1]), float(m[4])))
                continue
            m = army.search(line)
            if m:
                stances.append((int(m[1]), m[2]))

    for k, fs in sorted(dropped.items(), key=lambda e: -len(e[1])):
        if len(fs) >= DECIDE:
            add("decide", f"decided and dropped: {k}", f"{len(fs)} times, {mm(fs[0])} to {mm(fs[-1])}", fs[0])
    if len(none_left) >= DECIDE:
        add("decide", "every decision of a pick dropped (no decision left)",
            f"{len(none_left)} times, {mm(none_left[0])} to {mm(none_left[-1])}", none_left[0])
    for (k, x, z), fs in sorted(orders.items(), key=lambda e: -len(e[1])):
        if len(fs) >= REPEAT:
            add("orders", f"ordered again and again: {k} at ({x},{z})",
                f"{len(fs)} orders, {mm(fs[0])} to {mm(fs[-1])}", fs[0])
    for (tag, k), ds in sorted(drops.items(), key=lambda e: -len(e[1])):
        add("orders", f"dropped ({tag}): {k}", f"{len(ds)} times, {mm(ds[0][0])} to {mm(ds[-1][0])}; first: {ds[0][1][:150]}",
            ds[0][0], "site")
    ordered = collections.Counter()
    for (k, x, z), fs in orders.items():
        ordered[k] += len(fs)
    for k, n in ordered.most_common():
        if n >= REPEAT and not built[k] and built:
            add("orders", f"ordered and never built: {k}", f"{n} orders, 0 built", min(f for (k2, _, _), fs in orders.items() if k2 == k for f in fs), "unbuilt")
    for u, fs in sorted(stales.items(), key=lambda e: -len(e[1])):
        if len(fs) >= REPEAT:
            add("orders", f"builder #{u}'s order dropped under its plan",
                f"{len(fs)} times, {mm(fs[0])} to {mm(fs[-1])}", fs[0])
    for f, k, uid in eats:
        near = [w for w in wanted.get(k, []) if abs(w - f) <= CONFLICT * FPS]
        if near:
            add("conflict", f"reclaimed our own {k} while ordering one",
                f"#{uid} reclaimed at {mm(f)}; {k} ordered or sited at {mm(near[0])}", f)
        elif k in labs:
            add("conflict", f"reclaimed our own lab: {k}", f"#{uid}", f)
    run = []
    for s in scouts + [(0, "", None, "")]:
        if run and (s[2], s[3]) == (run[-1][2], run[-1][3]):
            run.append(s)
            continue
        if len(run) >= REPEAT:
            add("scout", f"scout sent again where nothing more was seen: ({run[0][2][0]},{run[0][2][1]})",
                f"{len(run)} sent in a row with seen={run[0][3]}, {mm(run[0][0])} to {mm(run[-1][0])}", run[0][0])
        run = [s]
    bad = [a for a in attacks if a[4] > a[3]]
    if len(bad) >= REPEAT:
        w = max(bad, key=lambda a: a[4] - a[3])
        add("army", "attacks begun on a forecast of losing more than they kill",
            f"{len(bad)} of {len(attacks)}; the worst at {mm(w[0])}: {w[1]} at {w[2]} killed={w[3]:.0f} loss={w[4]:.0f}",
            bad[0][0])
    per = collections.Counter()
    for i in range(2, len(stances)):
        a, b, c = stances[i - 2][1], stances[i - 1][1], stances[i][1]
        if a == c != b:
            per[stances[i][0] // (60 * FPS)] += 1
    over = {m_: n for m_, n in per.items() if n >= FLIPS}
    if over:
        worst = max(over, key=over.get)
        add("army", "the stance reversed back and forth",
            f"{over[worst]} reversals in minute {worst}; {len(over)} such minutes", min(over) * 60 * FPS)
    for o in out:
        if o["gate"] in ("orders", "army"):
            o["gate"] = ("re-order" if "again and again" in o["what"] else "plan" if "under its plan" in o["what"]
                         else "attack" if "forecast of losing" in o["what"] else "flip")
    by_kind = collections.defaultdict(list)
    for (k, by), fs in outbid.items():
        by_kind[k].append((len(fs), by, fs))
    for k, rows in sorted(by_kind.items(), key=lambda x: -sum(r[0] for r in x[1])):
        fs = sorted(f for r in rows for f in r[2])
        add("decide", f"carried out and then sent elsewhere: {k}",
            f"{len(fs)} times, {mm(fs[0])} to {mm(fs[-1])}: " + ", ".join(f"{n} to {by}" for n, by, _ in sorted(rows, reverse=True)),
            fs[0])
    generic(add, same, states, stats, tech, came, know, stances, path)
    tending(add, care, estore, force, stats, tech, stances)
    starved(add, stores)
    banked(add, stores)
    concept(add, null, total, first_null, nums, whole)
    swing(add, swings)
    # the owner's stop gates (tools/stop_gates.py): each alone refuses, as it stops a live game alone
    import stop_gates
    for x in stop_gates.check(path):
        add(x["gate"], x["what"], x["evidence"], x["secs"] * FPS)
    # a gate for every GitHub issue (tools/issue_gates.py): work, and `blind` for an issue whose input no line holds
    import issue_gates
    for x in issue_gates.faults(path):
        add(x["gate"], x["what"], x["evidence"], x["secs"] * FPS)
    rate(add, path)
    end = max([f for f in stats] + [0])
    shape = {"end": end, "tags": {t: [n, null[t]] for t, n in total.items()}, "keys": {}}
    for (tag, k), vs in nums.items():
        size = sorted(v[0] for v in vs if v[0] and v[0] != float("inf"))
        if len(vs) >= LOOP and size:
            shape["keys"][f"{tag} {k}"] = size[len(size) // 2]
    shape["rules"] = dict(fired)
    notrigger(add, known, shape, path)
    learned(add, shape, path, out)
    shape["faults"] = sorted({sign(f) for f in out})
    SHAPE[path] = shape
    attrition(add, built, path)
    # hider: a jammer of theirs we knew went on hiding the killers of ours, minute after minute, and was left standing
    # (`[ANV-JAM]`, each of our losses to a killer we neither saw nor heard within its circle and the killer's reach;
    # v1a52: one Castro hid 81 losses worth 14,310 metal over ten minutes)
    long_ = sorted(((fs[-1][1], k, i, fs) for (k, i), fs in hides.items()
                    if len(fs) >= 2 * REPEAT and len({f // (60 * FPS) for f, _ in fs}) >= REPEAT), reverse=True)
    for m_, k, i, fs in long_[:SHOWN]:
        add("hider", f"a jammer of theirs we knew hid the killers of ours and was left standing: {k}#{i}",
            f"{len(fs)} of ours, {m_:.0f} metal, from {mm(fs[0][0])} to {mm(fs[-1][0])}", fs[0][0], gate="hider")
    if len(long_) > SHOWN:
        add("hider", f"{len(long_) - SHOWN} more jammers of theirs that each hid the killers of {2 * REPEAT} or more of ours",
            f"{sum(e[0] for e in long_[SHOWN:]):.0f} metal", long_[SHOWN][3][0][0], gate="hider")
    essentials(add, cover, sc_end, path)
    unmet(add, path)
    twin(add, path)
    return out


def unmet(add, path):
    """what hit ours and was refused an answer after it (`[ANV-HITB]`, then `[ANV-SKIP]` before any `[ANV-POST]`)"""
    hit, sent, rows = {}, set(), collections.defaultdict(list)
    line = re.compile(r"\[ANV-(HITB|SKIP|POST)\] f=(\d+) (?:(\w+) )?#(\d+) (.*)")
    with open(log_of(path), encoding="utf-8", errors="replace") as fh:
        for l in fh:
            m = line.search(l)
            if not m:
                continue
            tag, f, kind, who, rest = m.group(1), int(m.group(2)), m.group(3), m.group(4), m.group(5)
            if tag == "HITB":
                hit.setdefault(who, (f, kind or "?", rest.split(":")[0]))
            elif tag == "POST" and who in hit:
                sent.add(who)
            elif tag == "SKIP" and who in hit and who not in sent:
                rows[who].append((f, rest.strip()[:150]))
    if not hit and not rows:
        return
    for who, rs in sorted(rows.items(), key=lambda kv: kv[1][0][0]):
        f, kind, what = hit[who]
        add("unmet", f"{kind} #{who} {what} at {mm(f)} and was refused an answer {len(rs)} times after it",
            f"{mm(rs[0][0])} to {mm(rs[-1][0])}, first: {rs[0][1]}", rs[0][0])


def essentials(add, cover, sc_end, path):
    """scouting and radar coverage: what a player keeps at all times (`[ANV-COVER]`, once a minute)"""
    if not cover:
        add("blind", "scouting, radar: no `[ANV-COVER]` lines (a record from before them)", "", 0)
    else:
        late = sorted(m for m in cover if m >= LOOK_FROM)
        unlooked = [m for m in late if cover[m][4] < 0 or cover[m][4] >= LOOK_AGE]
        if unlooked:
            worst = max(unlooked, key=lambda m: cover[m][4] if cover[m][4] >= 0 else 10 ** 9)
            add("scouting", "no building of theirs in sight for two minutes or more",
                f"{len(unlooked)} of {len(late)} minutes from {LOOK_FROM}:00, first {unlooked[0]}:00; at {worst}:00 the last look was "
                + ("never" if cover[worst][4] < 0 else f"{cover[worst][4]} s old") + f", {cover[worst][5]} of their buildings known",
                unlooked[0] * 60 * FPS)
        none = [m for m in late if cover[m][2] == 0]
        if none:
            add("radar", "no radar of ours standing", f"{len(none)} of {len(late)} minutes from {LOOK_FROM}:00, first {none[0]}:00",
                none[0] * 60 * FPS)
        dark = [m for m in late if cover[m][1] > 0 and cover[m][0] < cover[m][1]]
        if dark:
            w = max(dark, key=lambda m: cover[m][1] - cover[m][0])
            add("radar", "buildings of ours outside every radar",
                f"{len(dark)} of {len(late)} minutes from {LOOK_FROM}:00, first {dark[0]}:00; at {w}:00 {cover[w][1] - cover[w][0]} of "
                f"{cover[w][1]} metal in {cover[w][3]} buildings stood in the dark, {cover[w][2]} radars", dark[0] * 60 * FPS)
    if sc_end["dead"] > sc_end["end"]:
        add("scouting", "scouts died before they arrived more often than they arrived",
            f"{sc_end['dead']} dead, {sc_end['end']} arrived", 0)
    blind = os.path.join(os.path.dirname(os.path.dirname(path)), "blind.txt")
    if os.path.isfile(blind):
        n, unseen, first = 0, 0, None
        for ln in open(blind, encoding="utf-8", errors="replace"):
            m = re.match(r"\s*(\d+):(\d+) \w+\s+\w+#\d+\s+\S+\s+(\d+)%\s+(\d+)%", ln)
            if m:
                n += 1
                if m[3] == "0" and m[4] == "0":
                    unseen += 1
                    first = first if first is not None else (int(m[1]) * 60 + int(m[2])) * FPS
        if unseen >= REPEAT:
            add("radar", "losses to a killer neither in sight nor on radar when it hit", f"{unseen} of {n} losses", first)


def attrition(add, built, path):
    """kinds that went on being made while most of them died (the losses and their killers: the capture's blind.txt)"""
    blind = os.path.join(os.path.dirname(os.path.dirname(path)), "blind.txt")
    if not os.path.isfile(blind):
        add("blind", "attrition: no capture of our losses (blind.txt)", "", 0)
        return
    died, by = collections.Counter(), collections.defaultdict(collections.Counter)
    first = {}
    one = collections.defaultdict(list)   # one unit of theirs -> the frames at which it killed one of ours
    for ln in open(blind, encoding="utf-8", errors="replace"):
        m = re.match(r"\s*(\d+):(\d+) (\w+)\s+(\w+)#(\d+)", ln)
        if m:
            died[m[3]] += 1
            by[m[3]][m[4]] += 1
            first.setdefault(m[3], (int(m[1]) * 60 + int(m[2])) * FPS)
            one[(m[4], m[5])].append((int(m[1]) * 60 + int(m[2])) * FPS)
    # killer: one unit of theirs went on killing ours, minute after minute, and nothing of ours ended it
    long_ = sorted(((len(fs), k, i, fs) for (k, i), fs in one.items()
                    if len(fs) >= 2 * REPEAT and len({f // (60 * FPS) for f in fs}) >= REPEAT), reverse=True)
    for n, k, i, fs in long_[:SHOWN]:
        add("killer", f"one unit of theirs went on killing ours and was left alive: {k}#{i}",
            f"{n} of ours from {mm(fs[0])} to {mm(fs[-1])}", fs[0], gate="killer")
    if len(long_) > SHOWN:
        add("killer", f"{len(long_) - SHOWN} more units of theirs that each killed {2 * REPEAT} or more of ours in {REPEAT} minutes or more",
            f"{sum(e[0] for e in long_[SHOWN:])} of ours", long_[SHOWN][3][0], gate="killer")
    # turned: what killed ours was of a kind we make (our dead raised or taken by them, or our own fire)
    own = collections.Counter()
    for k, c in by.items():
        for x, n in c.items():
            if x in built:
                own[x] += n
    if sum(own.values()) >= 2 * REPEAT:
        add("turned", "our own kinds killed ours (our dead raised or taken against us, or our own fire)",
            f"{sum(own.values())} of {sum(died.values())} deaths: " + ", ".join(f"{n} by {x}" for x, n in own.most_common(4)),
            min(first.values()), gate="turned")
    bad = [(d, k) for k, d in died.items() if d >= 2 * REPEAT and 2 * d > built.get(k, 0)]
    for d, k in sorted(bad, reverse=True)[:SHOWN]:
        add("attrition", f"went on making what went on dying: {k}",
            f"made {built.get(k, 0)}, died {d}: " + ", ".join(f"{n} to {x}" for x, n in by[k].most_common(4)), first[k])
    if len(bad) > SHOWN:
        add("attrition", f"{len(bad) - SHOWN} more kinds of which most died", ", ".join(k for _, k in sorted(bad, reverse=True)[SHOWN:]), 0)


def generic(add, same, states, stats, tech, came, know, stances, path):
    """the gates that name no kind and no subsystem (the module's doc), and `blind` for any whose input is missing"""
    minute = 60 * FPS
    # loop: one line again and again, word for word
    loops = sorted(((len(fs), tag, text, fs) for (tag, text), fs in same.items() if len(fs) >= LOOP), reverse=True)
    for n, tag, text, fs in loops[:SHOWN]:
        add("loop", f"[{tag}] the same line {n} times", f"{mm(fs[0])} to {mm(fs[-1])}: {text[:140]}", fs[0])
    if len(loops) > SHOWN:
        add("loop", f"{len(loops) - SHOWN} more lines written {LOOP} times or more", "", loops[SHOWN][3][0])
    # reverse: any subject going A -> B -> A. Not a subject that reached the place it was sent to and was sent on to
    # another (the state words written with their places: `to P` / `at P` / `to Q` is a walk onward, not a turn back;
    # v1a44 8:00, a scout going cell to cell read as 12 reversals; owner, 2026-12-10: "yes, fix the reverse gate").
    # A place that differs alone excuses nothing: `attack P` / `defend Q` / `attack R` still counts
    def onward(st, i):
        a, b, c = st[i - 2][2], st[i - 1][2], st[i][2]
        return a is not None and c is not None and a == b and c != a
    worst = {}
    for (tag, subj), st in states.items():
        per = collections.Counter()
        for i in range(2, len(st)):
            if st[i][1] == st[i - 2][1] and not onward(st, i):
                per[st[i][0] // minute] += 1
        for m_, n in per.items():
            if n >= FLIPS and n > worst.get(tag, (0,))[0]:
                i = next(i for i in range(2, len(st))
                         if st[i][0] // minute == m_ and st[i][1] == st[i - 2][1] and not onward(st, i))
                worst[tag] = (n, m_, subj, st[i - 1][1], st[i][1])
    for tag, (n, m_, subj, a, b) in sorted(worst.items(), key=lambda e: -e[1][0])[:SHOWN]:
        add("reverse", f"[{tag}]{' #' + subj if subj else ''} went back and forth: {b} / {a}",
            f"{n} reversals in minute {m_}", m_ * minute)
    # ledger: what each stance lost and killed while it was held
    ours = sorted((f, v[0]) for f, v in stats.items() if 0 in v)
    if len(ours) < 2:
        add("blind", "ledger, waste: no `[HARNESS] stats` lines for team 0", "", 0)
    else:
        by = collections.defaultdict(collections.Counter)
        for f, s_ in stances:
            by[f // minute][s_] += 1
        led = collections.defaultdict(lambda: [0, 0, 0])
        for (f0, a), (f1, b) in zip(ours, ours[1:]):
            held = by.get(f0 // minute)
            if not held:
                continue
            s_ = held.most_common(1)[0][0]
            led[s_][0] += b[4] - a[4]
            led[s_][1] += b[5] - a[5]
            led[s_][2] += 1
        for s_, (k, l, n) in sorted(led.items(), key=lambda e: e[1][0] - e[1][1]):
            if l > k:
                add("ledger", f"the stance `{s_}` lost more than it killed", f"lost {l}, killed {k} metal over {n} minutes held", 0)
        # waste
        wasted = []
        for (f0, a), (f1, b) in zip(ours, ours[1:]):
            if b[6] is not None and a[6] is not None:
                if b[6] - a[6] > b[1]:          # more than one second's income thrown away in the minute
                    wasted.append((f1, b[6] - a[6]))
            elif b[3] and b[2] >= b[3]:
                wasted.append((f1, 0))
        if len(wasted) >= WASTE:
            tot = sum(w for _, w in wasted)
            add("waste", "metal thrown away", (f"{tot} metal in " if tot else "the store full at the sample in ")
                + f"{len(wasted)} minutes, {mm(wasted[0][0])} to {mm(wasted[-1][0])}", wasted[0][0])
    # forecast
    if came is None:
        add("blind", "forecast: no `came/all` line", "", 0)
    else:
        for lead, c, a in came[1]:
            if a >= REPEAT and 2 * c < a:
                add("forecast", f"forecasts made under {lead} s ahead mostly did not come", f"{c} of {a} came", came[0])
    # tier
    both = sorted((f, v) for f, v in tech.items() if 0 in v and 1 in v)
    if not both:
        add("blind", "tier, extractors: no `[HARNESS] tech` lines for both teams", "", 0)
    else:
        for t in (1, 2):
            bad = [(f, v[1][t + 1]) for f, v in both if v[1][t + 1] > 0 and v[0][t + 1] == 0 and not f % minute]
            if len(bad) >= REPEAT:
                add("tier", f"they field tier {t + 1} and we field none",
                    f"{len(bad)} minutes, {mm(bad[0][0])} to {mm(bad[-1][0])}; theirs up to {max(b for _, b in bad)} metal", bad[0][0])
    # knowing
    if not know:
        add("blind", "knowing: no `made=`/`unplaced=` on `[ANV-ARMY]`", "", 0)
    else:
        dark = [(m_, u, md) for m_, (md, u) in sorted(know.items()) if m_ >= KNOW_FROM and md and 2 * u > md]
        if len(dark) >= REPEAT:
            m_, u, md = max(dark, key=lambda d: d[1] / d[2])
            add("knowing", "most of what they made is unplaced",
                f"{len(dark)} minutes from {dark[0][0]}:00; the worst at {m_}:00: {u} of {md} metal unplaced", dark[0][0] * minute)
    # winners
    win = winners(path) if len(ours) >= 2 else None
    if win is None:
        add("blind", "winners: no stats or no replay library (runs/replays.db)", "", 0)
    else:
        mex = {f: v[0][0] for f, v in both}
        for name, get in (("metal income", lambda f, v: v[1]), ("army", lambda f, v: v[0]),
                          ("extractors", lambda f, v: mex.get(f))):
            run_ = 0
            for f, v in ours:
                m_ = f // minute
                o = get(f, v)
                if f % minute or m_ not in win or o is None or win[m_].get(name) is None:
                    continue
                run_ = run_ + 1 if o < win[m_][name] else 0
                if run_ >= 2:
                    add("winners", f"{name} under the same-map winners' median two minutes running",
                        f"at {m_}:00 ours {o:.0f}, theirs {win[m_][name]:.0f} (n={win[m_]['n']}+{win[m_]['held']} as won)", f)
                    break


def swing(add, swings):
    """ANY weighed number crossing zero and back FLIPS times in one game minute (the module's doc): only the changes of
    sign are kept, so every one past the second is a turn back. The worst minute of each tag and key is named"""
    minute = 60 * FPS
    worst = {}
    for (tag, subj, k), sw in swings.items():
        per = collections.Counter(sw[i][0] // minute for i in range(2, len(sw)))
        for m_, n in per.items():
            if n >= FLIPS and n > worst.get((tag, k), (0,))[0]:
                worst[(tag, k)] = (n, m_, subj)
    for (tag, k), (n, m_, subj) in sorted(worst.items(), key=lambda e: -e[1][0])[:SHOWN]:
        add("swing", f"[{tag}]{' #' + subj if subj else ''} `{k}=` crossed zero and back",
            f"{n} turns in minute {m_}", m_ * minute)
    if len(worst) > SHOWN:
        add("swing", f"{len(worst) - SHOWN} more numbers crossing zero and back", "", 0)


def runs_of(minutes):
    """the stretches of consecutive minutes in a sorted list"""
    out = []
    for m in minutes:
        if out and m == out[-1][-1] + 1:
            out[-1].append(m)
        else:
            out.append([m])
    return out


def tending(add, care, estore, force, stats, tech, stances):
    """what we own and leave untended (owner, 2026-12-09: "a gate for extractors lost while the army defends, ... for
    not repairing, not resurrecting, etc"): each names no kind. From `[ANV-CARE]` (once a minute), `[ANV-ARMY]` and the
    harness; `blind` where a record has none of them."""
    minute = 60 * FPS
    # extractors: the count falling in minutes the army stood at home
    mex = {m: c[0] for m, c in care.items()} or {f // minute: v[0][0] for f, v in tech.items() if 0 in v and not f % minute}
    by = collections.defaultdict(collections.Counter)
    for f, s_ in stances:
        by[f // minute][s_] += 1
    if len(mex) < 2 or not by:
        add("blind", "extractors: no `[ANV-CARE]` or `[HARNESS] tech` lines, or no stance", "", 0)
    else:
        ms = sorted(mex)
        lost = [(b, mex[a] - mex[b]) for a, b in zip(ms, ms[1:])
                if mex[b] < mex[a] and by.get(a) and by[a].most_common(1)[0][0] in HOME]
        if lost:
            add("extractors", "extractors lost while the army stood at home",
                f"{sum(n for _, n in lost)} lost in {len(lost)} minutes, {lost[0][0]}:00 to {lost[-1][0]}:00; "
                f"the most we had {max(mex.values())}, at the end {mex[ms[-1]]}", lost[0][0] * minute)
        top = max(mex.values())
        peak = min(m for m in ms if mex[m] == top)
        if ms[-1] - peak >= REPEAT and mex[ms[-1]] < top:
            add("extractors", "the extractors never passed an early count again",
                f"{top} at {peak}:00, {mex[ms[-1]]} at {ms[-1]}:00", peak * minute)
    # passive: at home while the army was the bigger one. By the truth (the harness's metal of both armies): the body's
    # own `ours=` is what is left of it after the posts (v1a38 14:00-21:00: 5,991 against 4,119 metal at 16:00, the
    # body n=1-3 reading `ours=970 enemy=18217`, on `defend` throughout)
    both = {f // minute: (v[0][0], v[1][0]) for f, v in stats.items() if 0 in v and 1 in v and not f % minute}
    if not both or not by:
        add("blind", "passive: no `[HARNESS] stats` lines for both teams, or no stance", "", 0)
    home = sorted(m for m, (o, e) in both.items()
                  if o > e > 0 and by.get(m) and by[m].most_common(1)[0][0] in HOME)
    for r in [r for r in runs_of(home) if len(r) >= REPEAT][:SHOWN]:
        top = max(r, key=lambda m: both[m][0] - both[m][1])
        add("passive", "the army stood at home while it was the bigger one",
            f"{len(r)} minutes, {r[0]}:00 to {r[-1]}:00; at {top}:00 our army {both[top][0]} metal, theirs {both[top][1]}",
            r[0] * minute)
    if not care:
        add("blind", "repair, idle, wrecks: no `[ANV-CARE]` lines (a record from before them)", "", 0)
    else:
        # repair: things left hurt a minute and more with nobody repairing
        bad = sorted(m for m, c in care.items() if c[2] and not c[4])
        for r in [r for r in runs_of(bad) if len(r) >= REPEAT][:SHOWN]:
            c = care[r[-1]]
            add("repair", "things of ours left hurt and nobody repairing",
                f"{len(r)} minutes, {r[0]}:00 to {r[-1]}:00; at the end {c[2]} things short {c[1]} metal of hit points, "
                f"{c[3]} builders, {c[6]} of them idle", r[0] * minute)
        # idle: builders standing with no job at the sample
        bad = sorted(m for m, c in care.items() if c[6])
        for r in [r for r in runs_of(bad) if len(r) >= REPEAT][:SHOWN]:
            add("idle", "builders standing with no job", f"{len(r)} minutes, {r[0]}:00 to {r[-1]}:00; "
                f"up to {max(care[m][6] for m in r)} of {max(care[m][3] for m in r)}", r[0] * minute)
        # wrecks: metal died on the field and nobody reclaimed or raised it
        ours = {f // minute: v[0] for f, v in stats.items() if 0 in v and not f % minute}
        if len(ours) < 2:
            add("blind", "wrecks: no `[HARNESS] stats` lines for team 0", "", 0)
        else:
            died = {b: ours[b][4] + ours[b][5] - ours[a][4] - ours[a][5] for a, b in zip(sorted(ours), sorted(ours)[1:])}
            bad = sorted(m for m, d in died.items() if d > 0 and m in care and not care[m][5])
            for r in [r for r in runs_of(bad) if len(r) >= REPEAT][:SHOWN]:
                add("wrecks", "metal died on the field and nobody reclaimed or raised it",
                    f"{len(r)} minutes, {r[0]}:00 to {r[-1]}:00; {sum(died[m] for m in r)} metal of both sides' dead, "
                    f"resurrectors of ours at the end: {care[r[-1]][7]}", r[0] * minute)
    # stall: the energy store empty at the sample
    if not estore:
        add("blind", "stall: no `[HARNESS] stats` lines for team 0", "", 0)
    else:
        bad = sorted(m for m, (e, cap) in estore.items() if cap and e * 20 < cap)
        for r in [r for r in runs_of(bad) if len(r) >= STALL][:SHOWN]:
            add("stall", "the energy store stood empty", f"{len(r)} samples, {r[0]}:00 to {r[-1]}:00", r[0] * minute)


def starved(add, stores):
    """one resource thrown away while the store of the other stood empty: what we made too much of was made in place
    of what everything waited on. Names no resource and no kind (v1a40 6:00-11:00: the metal store at 0 and 75,427
    energy thrown away over the game, the builders putting up 10 Solars and 2 extractors)."""
    minute = 60 * FPS
    if len(stores) < 2:
        add("blind", "starved: no `[HARNESS] stats` lines with both stores and what was thrown away", "", 0)
        return
    ms = sorted(stores)
    bad, of = [], {}
    for a, b in zip(ms, ms[1:]):
        m, mc, e, ec, mx, ex = stores[b]
        dm, de = mx - stores[a][4], ex - stores[a][5]
        if mc and m * 20 < mc and de > 0:
            bad.append(b)
            of[b] = ("metal", "energy", de)
        elif ec and e * 20 < ec and dm > 0:
            bad.append(b)
            of[b] = ("energy", "metal", dm)
    # a spell is of one store: the same store empty minute after minute (v1a41 16:00-18:00 read as one spell of the
    # energy store, though it was the metal store at 17:00 and 18:00)
    spells = []
    for r in runs_of(bad):
        for m in r:
            if spells and spells[-1][-1] == m - 1 and of[spells[-1][-1]][0] == of[m][0]:
                spells[-1].append(m)
            else:
                spells.append([m])
    for r in [r for r in spells if len(r) >= STALL][:SHOWN]:
        thrown = collections.Counter()
        for m in r:
            thrown[of[m][1]] += of[m][2]
        add("starved", "one resource thrown away while the store of the other stood empty",
            f"{len(r)} minutes, {r[0]}:00 to {r[-1]}:00; the {of[r[0]][0]} store empty, thrown away "
            + ", ".join(f"{v} {k}" for k, v in thrown.items()), r[0] * minute)


def banked(add, stores):
    """a store that filled minute after minute and stood over half full: what was made was not spent, whatever held
    the spending. Names no resource, no kind and no cause (v1a41 6:00-14:00: the metal store 144 -> 1,770 of 1,825
    while a Construction Vehicle working from the Vehicle Plant's pad held the plant's next unit for five minutes and
    the army fell from 1,320 to 617 metal; no gate named it, `waste` saw only the 890 thrown away at the end)."""
    minute = 60 * FPS
    ms = sorted(stores)
    for name, at in (("metal", 0), ("energy", 2)):
        up = [b for a, b in zip(ms, ms[1:]) if b == a + 1 and stores[b][at] > stores[a][at]]
        for r in [r for r in runs_of(up) if len(r) >= STALL][:SHOWN]:
            cur, cap = stores[r[-1]][at], stores[r[-1]][at + 1]
            if cap and cur * 2 > cap:
                add("banked", "a store filled minute after minute and stood over half full: made and not spent",
                    f"{len(r)} minutes, {r[0] - 1}:00 to {r[-1]}:00; the {name} store {stores[r[0] - 1][at]} -> {cur} of {cap}",
                    (r[0] - 1) * minute)


GO = re.compile(r"\[ANV-GO\] f=(\d+) u=(\d+) (\S+)")
TWIN_MIN = 3    # game minutes of the in-memory twin: the opening, before two games drift apart by themselves


def firsts(log):
    """the first builder's decisions in a game's first minutes, as (frame, what@where)"""
    out, who = [], None
    for line in open(log, encoding="utf-8", errors="replace"):
        m = GO.search(line)
        if not m:
            continue
        if int(m.group(1)) > TWIN_MIN * 60 * FPS:
            break
        who = who or m.group(2)
        if m.group(2) == who:
            out.append((int(m.group(1)), m.group(3), who))
    return out


FIELD = re.compile(r"([A-Za-z_]+)=(-?\d[\d.]*|inf|-inf|NaN)")


def inputs(log, frame, who):
    """every number a builder's lines carried at one frame, as {subsystem: {field: value}} (the first of each)"""
    out, mark = {}, f" f={frame} u={who} "
    for line in open(log, encoding="utf-8", errors="replace"):
        if mark not in line:
            continue
        tag = re.search(r"\[(ANV-[A-Z-]+)\]", line)
        if not tag:
            continue
        head = line.split(" | from ")[0].split(":got=")[0]      # what the decision was made from, not what it chose
        state = line.split(" | from ")[1] if " | from " in line else ""
        for part, text in ((tag.group(1), head), (tag.group(1) + " from", state)):
            d = out.setdefault(part, {})
            for k, v in FIELD.findall(text):
                if k not in ("f", "u"):
                    d.setdefault(k, float(v))
    return out


def diverge(add, real, sim, path, log, at):
    """where a real game and its in-memory twin part, the inputs of that decision are set side by side: an input that
    differs is the part of the world model that is not the engine's (or a figure read at another moment than the game
    reads it), and it is named, with both values, so the fault is worked there and not in the decision (v1a43: both
    planned the same at frame 1 and parted at the second decision, the plan's horizon 1,086 s in the game and 1,670 in
    memory from the same stores and the same producers). Names no kind and no part."""
    a, b = inputs(path, real[at][0], real[at][2]), inputs(log, sim[at][0], sim[at][2])
    off = []
    for part in a:
        for k, x in a[part].items():
            y = b.get(part, {}).get(k)
            if y is None or x == y or (x != x and y != y):
                continue
            size = abs(x - y) / max(abs(x), abs(y)) if max(abs(x), abs(y)) not in (0.0, float("inf")) else 1.0
            off.append((size, f"{part} {k}= {x:g} in the game, {y:g} in memory"))
    off.sort(reverse=True)
    lone = sorted(set(a) ^ set(b))
    if not off and not lone:
        add("diverge", "a real game and its in-memory twin parted on a decision whose logged inputs are the same: an input is not logged",
            f"decision {at + 1}: the game at {mm(real[at][0])}, in memory at {mm(sim[at][0])}", real[at][0])
        return
    add("diverge", "a real game and its in-memory twin made a decision from different inputs",
        f"decision {at + 1} ({mm(real[at][0])} in the game, {mm(sim[at][0])} in memory), the farthest apart first: "
        + "; ".join(t for _, t in off[:8])
        + (f"; written by one only: {', '.join(lone)}" if lone else ""), real[at][0])


def twin(add, path):
    """a real game and the in-memory game played from its own tape by the same code decide the same at the start: the
    first decision the same thing at the same place, the next ones the same things in the same order. Where they
    differ the in-memory world is not the engine's, and every change judged in memory was judged in a world the real
    game never met (v1a41, v1a42: in memory `armsolar@1240,2472` then an extractor at 0:12, metal income 38 at 8:00;
    in the engine `armvp@1360,2448` at 0:01, one extractor until 2:02, 22.7 at 8:00; the opening was reworked twice in
    memory and neither change acted in a real game). Names no kind and no part."""
    import subprocess
    name, kind = run_of(path)
    tape = os.path.join(os.path.dirname(path), "tape_0.txt")
    if kind != "real" or not os.path.isfile(tape):
        return
    exes = [e for e in (os.path.join(ROOT, "core-rs", "target", t, "release", "examples", "play.exe")
                        for t in ("tools3", ".")) if os.path.isfile(e)]
    if not exes:
        return
    exe = max(exes, key=os.path.getmtime)
    out = os.path.join(ROOT, "runs", "sim", "twin_" + name.replace("/", "_"))
    log = os.path.join(out, "g00", "infolog.txt")
    if not os.path.isfile(log) or os.path.getmtime(log) < max(os.path.getmtime(exe), os.path.getmtime(path)):
        subprocess.run([exe, tape, out, "--teams", "2", "--minutes", str(TWIN_MIN)], capture_output=True)
    if not os.path.isfile(log):
        return
    real, sim = firsts(path), firsts(log)
    if not real or not sim:
        return
    kinds = lambda xs: [x[1].split("@")[0] for x in xs]
    n = min(len(real), len(sim))
    at = 0 if real[0][1] != sim[0][1] else next((i for i in range(n) if kinds(real)[i] != kinds(sim)[i]), None)
    if at is None:
        return
    add("twin", "the in-memory game from this game's own tape decided otherwise at the start: the world model is not the engine",
        f"decision {at + 1}: the game {real[at][1]} at {mm(real[at][0])}, in memory {sim[at][1]} at {mm(sim[at][0])}; "
        f"the game: {', '.join(kinds(real)[:6])}; in memory: {', '.join(kinds(sim)[:6])}", real[at][0])
    diverge(add, real, sim, path, log, at)


class Parts:
    """A line as the code writes it: its fixed parts in order, anything between. `match` finds each part at its first
    place after the last, the first part at the start: the same answer as the pattern of the parts joined by `.*?`, in
    one pass. That pattern backtracked over every way to split the holes on a line it did not fit: 61 s of the 67 s the
    live page spent on a game's flags (v1a52, 75,090 lines)."""
    __slots__ = ("parts",)

    def __init__(self, parts):
        self.parts = [x for x in parts]

    def match(self, text):
        if not text.startswith(self.parts[0]):
            return False
        at = len(self.parts[0])
        for x in self.parts[1:]:
            i = text.find(x, at)
            if i < 0:
                return False
            at = i + len(x)
        return True


def rules():
    """every line the code can write, read from the source: tag -> [(pattern, rule)], the most exact first. A rule is
    the line as written, its values left as `{}`; its pattern is the fixed text with anything between."""
    global RULES
    if RULES is not None:
        return RULES
    found = {}
    for d, _, names in os.walk(SRC):
        for n in names:
            if not n.endswith(".rs"):
                continue
            try:
                text = open(os.path.join(d, n), encoding="utf-8").read()
            except OSError:
                continue
            for tag, body in LIT.findall(text):
                body = re.sub(r"\\\r?\n\s*", "", body).replace('\\"', '"').replace("{{", "\x00").replace("}}", "\x01")
                parts = [x.replace("\x00", "{").replace("\x01", "}") for x in HOLE.split(body)]
                fixed = sum(len(x.strip()) for x in parts)
                rule = f"{tag} " + re.sub(r"\s+", " ", "{}".join(parts))[:70].rstrip()
                rx = Parts(parts)
                if rule not in found or fixed > found[rule][0]:
                    found[rule] = (fixed, tag[1:-1], rx)
    RULES = collections.defaultdict(list)
    for rule, (fixed, tag, rx) in sorted(found.items(), key=lambda kv: -kv[1][0]):
        RULES[tag].append((rx, rule))
    return RULES


def notrigger(add, known, shape, path):
    """rules that do not trigger and should (owner, 2026-12-10). Nothing here names a rule: what should have fired is
    what the games in the book fired (`rules` in each game's shape), of this kind and of the other."""
    import json
    run, kind = run_of(path)
    try:
        book = json.load(open(BOOK))
    except (OSError, ValueError):
        book = {}
    games = sorted((g["at"], g) for r, g in book.items() if r != run and "rules" in g)
    same = [g for _, g in games if g["kind"] == kind]
    other = [g for _, g in games if g["kind"] != kind]
    now = shape["rules"]
    every = [rule for rs in known.values() for _, rule in rs]
    whole = lambda gs: shape["end"] >= max(g["end"] for g in gs) // 2     # a game cut short fires less by itself

    def tell(rows, what, why):
        for n, rule in rows[:SHOWN]:
            add("notrigger", f"{rule}: {what}", why(n), 0)
        if len(rows) > SHOWN:
            add("notrigger", f"{len(rows) - SHOWN} more rules: {what}", "; ".join(r for _, r in rows[SHOWN:])[:400], 0)

    if len(same) >= REPEAT and whole(same[-REPEAT:]):
        last = same[-REPEAT:]
        tell(sorted(((min(g["rules"][r] for g in last), r) for r in every
                     if r not in now and all(r in g["rules"] for g in last)), reverse=True),
             "stopped triggering", lambda n: f"it fired in each of the {REPEAT} games before, {n} times or more")
    if len(other) >= REPEAT and whole(other[-REPEAT:]):
        last = other[-REPEAT:]
        here, there = ("in memory", "real game") if kind == "sim" else ("in the engine", "in-memory game")
        tell(sorted(((min(g["rules"][r] for g in last), r) for r in every
                     if r not in now and all(r in g["rules"] for g in last)
                     and not any(r in g["rules"] for g in same[-REPEAT:])), reverse=True),
             f"never {here}", lambda n: f"it fires in each of the last {REPEAT} {there}s, {n} times or more")
    if len(games) >= REPEAT:
        tell(sorted((0, r) for r in every if r not in now and not any(r in g["rules"] for _, g in games)),
             "never triggered", lambda n: f"no game of the {len(games)} in the book fired it, nor this one")


def sign(f):
    """a fault without its numbers: the same fault in another game reads the same"""
    return f["gate"] + ": " + re.sub(r"[-#]?\d[\d.,:]*", "N", f["what"])


def run_of(path):
    """the run a log belongs to, and whether it was played in the engine or in memory"""
    rel = os.path.relpath(os.path.abspath(path), os.path.join(ROOT, "runs")).replace(os.sep, "/")
    parts = [x for x in rel.split("/") if x not in ("g00", "infolog.txt")]
    return "/".join(parts), ("sim" if parts[:1] == ["sim"] else "real")


def book_of(path):
    """the games of the same kind in the book, oldest first, without this one"""
    import json
    run, kind = run_of(path)
    try:
        book = json.load(open(BOOK))
    except (OSError, ValueError):
        return []
    return [g for _, g in sorted((g["at"], g) for r, g in book.items() if r != run and g["kind"] == kind)]


def learned(add, shape, path, out):
    """the gate feeds itself (owner, 2026-12-09: "we need a self feeding broken concept gate"): every game's shape goes
    into the book (`runs/concept_book.json`: each part's lines and how many said nothing, each number's usual size,
    each fault), and this game is read against it. Nothing here names a part, a key or a fault: a part that wrote in
    every game before and is silent now, a number whose usual size left the range the games before it kept, and a
    fault standing game after game are found from the book alone."""
    past = book_of(path)
    if len(past) < REPEAT:
        return
    last = past[-REPEAT:]
    for tag in sorted(set.intersection(*(set(t for t, v in g["tags"].items() if v[0] >= LOOP) for g in last))):
        if tag not in shape["tags"] and shape["end"] >= max(g["end"] for g in last) // 2:
            add("concept", f"[{tag}] fell silent",
                f"it wrote in each of the {REPEAT} games before ({', '.join(str(g['tags'][tag][0]) for g in last)} lines)", 0)
    for key, usual in sorted(shape["keys"].items()):
        was = sorted(g["keys"][key] for g in past if key in g["keys"])
        if len(was) >= REPEAT and (usual > ABSURD * was[-1] or usual * ABSURD < was[0]):
            add("concept", f"[{key.split()[0]}] {key.split()[1]}= changed its size",
                f"usually {usual:g} in this game; {was[0]:g} to {was[-1]:g} in the {len(was)} games before", 0)
    for f in out:
        n = 0
        for g in reversed(past):
            if sign(f) not in g.get("faults", ()):
                break
            n += 1
        f["standing"] = n
        if n >= REPEAT:
            f["evidence"] += f"; standing {n} games in a row before this one"


def feed(path):
    """write the game last read from `path` into the book"""
    import json
    if path not in SHAPE or not SHAPE[path]["end"]:
        return
    run, kind = run_of(path)
    try:
        book = json.load(open(BOOK))
    except (OSError, ValueError):
        book = {}
    book[run] = dict(SHAPE[path], kind=kind, at=os.path.getmtime(path))
    json.dump(book, open(BOOK, "w"), sort_keys=True)


def concept(add, null, total, first_null, nums, whole=None):
    """a broken concept (owner, 2026-12-09: "is there a 'broken concept' gate?"): a part that acts and does not do what
    it is for. Named by no subsystem: any part most of whose lines say it did nothing, and any number in any line
    that cannot be (not a number, or ABSURD times its own key's usual size)."""
    for tag, n in sorted(null.items(), key=lambda kv: -kv[1]):
        if total[tag] >= LOOP and 2 * n > total[tag]:
            f, text = first_null[tag]
            add("concept", f"[{tag}] mostly answers nothing", f"{n} of {total[tag]} lines; the first: {text}", f)
    out = []
    for (tag, k), vs in nums.items():
        if len(vs) < LOOP:
            continue
        size = sorted(v[0] for v in vs if v[0])
        if not size:
            continue
        usual = size[len(size) // 2]
        bad = [v for v in vs if v[0] == float("inf") or v[0] >= ABSURD * usual]
        if bad:
            worst = max(bad)
            out.append((len(bad), tag, k, usual, worst))
    for n, tag, k, usual, worst in sorted(out, reverse=True)[:SHOWN * 2]:
        add("concept", f"[{tag}] {k}= cannot be", f"{n} values not a number or {ABSURD} times the usual {usual:g}; "
            f"the worst {k}={worst[2]}", worst[1])
    gone = []
    for (tag, k), vs in (whole or {}).items():
        some = [abs(x) for _, x in vs if x]
        if len(vs) < LOOP or 2 * len(some) <= len(vs):      # mostly nothing is this number's usual state, not a fall
            continue
        usual = sorted(some)[len(some) // 2]
        i = 1
        while i < len(vs):
            if vs[i][1] or not vs[i - 1][1]:
                i += 1
                continue
            j = i
            while j < len(vs) and not vs[j][1]:
                j += 1
            if j < len(vs) and vs[j][0] - vs[i][0] >= WINDOW * FPS and j - i >= LOOP:
                gone.append((j - i, tag, k, vs[i][0], vs[j][0], j - i, vs[i - 1][1], vs[j][1], usual))
            i = j + 1
    for d, tag, k, a, b, n, was, then, usual in sorted(gone, reverse=True)[:SHOWN]:
        add("concept", f"[{tag}] {k}= fell to nothing and came back",
            f"{k}=0 in {n} lines, {mm(a)} to {mm(b)}; {was:g} before, {then:g} after, usually {usual:g}", a)
    if len(gone) > SHOWN:
        add("concept", f"{len(gone) - SHOWN} more numbers that fell to nothing and came back",
            ", ".join(sorted({f"[{g[1]}] {g[2]}=" for g in sorted(gone, reverse=True)[SHOWN:]}))[:400], 0)


def counts(fs):
    c = collections.Counter(f["gate"] for f in fs)
    return dict(sorted(c.items()))


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    import json
    global OBS_PER_ORDER
    if "--obs" in sys.argv:
        OBS_PER_ORDER = int(sys.argv[sys.argv.index("--obs") + 1])
        sys.argv[sys.argv.index("--obs"):sys.argv.index("--obs") + 2] = []
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    ratchet, setit, model = "--ratchet" in sys.argv, "--set" in sys.argv, "--model" in sys.argv
    fail = False
    got = {}
    for run in args:
        fs = faults(log_of(run))
        got[run] = counts(fs)
        print(f"{run}: decision gate, {len(fs)} faults  {got[run]}")
        for f in fs:
            print(f"  [{f['gate']:8}] {f['when']:>6}  {f['what']}: {f['evidence']}")
        old = sorted(((f.get("standing", 0), sign(f)) for f in fs if f.get("standing", 0) >= REPEAT), reverse=True)
        if old:
            print("  standing longest (games in a row before this one): "
                  + "; ".join(f"{n}: {w}" for w, n in
                              sorted({w: n for n, w in old}.items(), key=lambda kv: -kv[1])[:SHOWN]))
        feed(log_of(run))
        fail |= bool(fs)
    if model and len(args) == 2:
        real, sim = got[args[0]], got[args[1]]
        gap = [g for g in real if g != "blind" and not sim.get(g)]
        print(f"model: gates failing in {args[0]} and not in {args[1]}: {', '.join(gap) or 'none'}"
              + (f"; blind in memory: {sim['blind']} gates" if sim.get("blind") else ""))
        sys.exit(1 if gap else 0)
    if ratchet:
        c = got[args[0]]
        bar = json.load(open(BASE)) if os.path.isfile(BASE) else None
        # only the gates that are 0 by construction refuse (owner, 2026-12-09: "follow your recommendations"): one
        # in-memory game moves the other counts by itself (the same code: site 14 and 17, reverse 3 and 6, re-order 4
        # and 1), so above their bar they are printed as work, the largest excess first, and do not refuse
        worse = [f"{g}: {n} (0 allowed)" for g, n in c.items() if g in ZERO and n]
        for w in worse:
            print("  refused: " + w)
        over = sorted(((n - (bar or {}).get(g, 0), g, n) for g, n in c.items()
                       if g not in ZERO and n > (bar or {}).get(g, 0)), reverse=True)
        for d, g, n in over:
            print(f"  work, above the bar: {g}: {n} (the bar is {(bar or {}).get(g, 0)})")
        if not worse and (setit or bar is None):
            new = {g: min(n, bar.get(g, n)) if bar else n for g, n in c.items() if g not in ZERO}
            json.dump(new, open(BASE, "w"), indent=1, sort_keys=True)
            print(f"the bar is now {new}")
        print("RATCHET FAIL" if worse else "RATCHET PASS")
        sys.exit(1 if worse else 0)
    print("FAIL" if fail else "PASS")
    sys.exit(1 if fail else 0)


if __name__ == "__main__":
    main()
