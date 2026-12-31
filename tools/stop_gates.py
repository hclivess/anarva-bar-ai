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
             from foes (`[ANV-SAFE] ... leave`) but to cover it reaches alive; a raider is answered where it stands (a
             tower, the army), never by running. Narrowed by the owner, 2026-12-17 ("the fleeing rule is FUCKED", choosing
             "retreat to cover" after his 3v3 where every builder stood till dead): a leave marked `to_cover=1` with its
             walk `t_go` short of `t_die` - to the nearest of our fighters or towers - passes
    churn    "add a gate that will slap you over fingers when you add more than 10 commands per minute - make it end the
             game instatnly, hard gate" (the owner, 2026-12-11): any `[ANV-CHURN]` line, an 11th order to one unit of
             ours inside a game minute (`Game::order`; a lab's unit queue is not counted). The sim tells it and plays on
             (`[HARNESS] STOP churn`)
    unfinished  a builder that "gets a new order every few seconds and seems to finish none of them": "make a new hard
             gate around this recurring issue, instant game ender" (the owner, 2026-12-13): any `[ANV-UNFINISHED]` line, a
             4th build order to one unit inside a game minute with none of its buildings finished meanwhile
             (`Game::count_open`; queued builds, a plan, are none). 3 is the longest such run of any of the 17 1v1 winners in runs/replays_deep.db. The
             sim tells it and plays on (`[HARNESS] STOP unfinished`)
    outside  any `[ANV-OUTSIDE]` line, a unit of ours sent to walk, fight or patrol to a place off the map
             (`Game::inside`): it can never arrive and ends along the edge (sims vh1-12, 10 of 12; 2026-12-13). The sim
             tells it and plays on (`[HARNESS] STOP outside`)
    idle     "ADD A HARD INACTIVITY GATE THAT STOPS THE GAME WHEN ANYTHING IS IDLE" (the owner, 2026-12-13): any
             `[HARNESS] idle ... team=0` line, a finished unit of ours that builds with no order and
             nothing in the making for 2 s (two army rounds, the time our own loop takes to order it). Builders, labs,
             turrets and commander; not the army (owner, 2026-12-20: "the no-idle rule was meant for builders not the
             army"). Literal, not the winners' figure: their longest are commander 36 s,
             constructor 182 s, lab 65 s, turret 1 s, army 378 s (the 17 in runs/replays_deep.db). The harness's widget
             watches a real game, `Play::idle` the sim, which tells it and plays on (`[HARNESS] STOP idle`). A lab our
             builders are reclaiming is not idle ("dont count lab as idle", the owner, 2026-12-13); every other empty lab is
    dither   any `[ANV-DITHER]` line: a unit turned back toward the place it was sent away from while it still walked to
             the place between, the two farther apart than its guns reach (`Brain::army_go`). It replaces `redecide`, the
             gate on the 10 s every decision stood (owner, 2026-12-21: "10s guard is hardcided? we want nothing hardcoded
             but optimise against churn. it was a crutch"); the sim tells it and plays on (`[HARNESS] STOP dither`)
    repeat   any `[ANV-REPEAT]` line: one unit sent the same order a third time running, from any part, the army's too
             (`Game::order`). The 4v4 on 2026-12-20 sent one unit to one unreachable place about 1,000 times and a builder
             to a wreck worth nothing every 15-20 frames, 15,247 churn lines with a handful of units (owner: "how did you
             fucking churn when you had no units"; "fix it with prio"); the churn gate leaves the army's orders out. The
             sim tells it and plays on (`[HARNESS] STOP repeat`)
    insub    "ADD A NEW GATE: ANY 1 INSUBORDINANCE INSTANTLY ENDS A RUNNING GAME OR A SIMULATION" (the owner,
             2026-12-11): any `[ANV-INSUB]` line, an order from a part of the Brain that is not the unit's commander
             (`Brain::chain`, refused and never sent); the sim tells it and plays on (`[HARNESS] STOP insub`)
    apart    "make this a hard rule, add a hard gate that triggers game end when units decide separately" (the owner,
             2026-12-14, of "Builders and plants currently pick their own jobs and units separately, with no shared plan
             above them"): any `[ANV-APART]` line, an order the one plan of the side did not give that unit, or a plan
             that leaves a unit out (`core-rs/src/brain/command.rs`); and any job, plant's unit or army goal given with
             no plan made yet (`[ANV-COMMAND]`), so a game is judged also where the core's own check is missing. The sim
             tells it and plays on (`[HARNESS] STOP apart`)
    door     "AGAIN YOUR T2 LAB IS BLOCKED" (the owner, 2026-12-24, Angel Crossing, three Anarvas side by side): any
             `[ANV-DOOR]` line, a building of ours put up in the doorway of a lab, ours or an ally's, or a lab of ours put
             up with its own doorway built on
    line     "we are adding a new hard gate against walking in straight lines. a gate that terminates the game" (the owner,
             2026-12-15, after "i remember you running into cliffs"): any `[ANV-LINE]` line, a walk the Brain timed along
             the straight line because the ground did not know the unit's move type (`brain/est/walk.rs`). The sim ends
             itself on it (`[HARNESS] STOP line`); in the source, `tools/line_gate.py` refuses a trip timed along the line
    dear     "add a new hard gate around this efficiency, chosing the less efficient route triggers it" (the owner,
             2026-12-17, after v1a62's 163 Solars against the Fusion): any `[ANV-DEAR]` line, an energy producer ordered
             while a builder of ours could put up another delivering an energy for less over the horizon
             (`Brain::dearer_energy`, `build_order`); the sim tells it and plays on (`[HARNESS] STOP dear`)
    unbound  "implement the work done only on events. add a hard, game ending rule on any action not bound to this" (the
             owner, 2026-12-12): any `[ANV-UNBOUND]` line, a timed part, engine question or order done with no engine
             event as its cause (`core-rs/src/cause.rs`); the sim tells it and plays on (`[HARNESS] STOP unbound`)
    reader   "there is one commander, one chain of command, one entity making decisions, one entity reading the world.
             breaking this must trigger a hard game stopping gate" (the owner, 2026-12-12): any `[ANV-READER]` line, an
             engine question asked outside the one world read (`cause::Reader`); the sim ends on it
    decider  (the same words): any `[ANV-DECIDER]` line, an order given outside the one decision round
             (`cause::Decider`); the sim ends on it
    comp     "WRONG ARMY COMPOSITION FOR EACH STAGE OF THE GAME - GATE FAIL": in a stage (composition.py's windows) that
             has ended, a class of our army (tier, air) short of every same-map 1v1 winner's: under their lowest share
             of the army's metal in that stage and under their lowest metal in it (all 1v1 winners when the map has
             none). More than the winners is no fault (owner, 2026-12-16: "having MORE than the winners may not be a
             fault, we will judge on per-game basis"). The winners are the yardstick only
    diverge  "memory divergence doesnt have any gates? add gates on both metal, energy and any other divergence" (the
             owner, 2026-12-18): a real game against at least 4 memory games of its own code on its map (`mem_of.py`:
             its commit's Brain in today's world). Any quantity of `diverge.py` - metal and energy income and store,
             army, buildings, units, extractors, constructors, labs, metal killed and lost, stall seconds, the army's
             modes, every [ANV-*] tag's rate - whose real value at a minute lies outside every memory game's fails
    ruledout a look (`[ANV-RULED]`) ruled out a start of theirs within their commander's build reach of where it truly
             began (the in-memory truth, or the real game's deep capture): their base then read elsewhere, and the army
             hunted a guess (sim jq3: ruled out unseen at 1:49, the army after (5403,1483), 2,000 from their base, 5:32
             to the end, 50k lost to 12k). A yes/no gate. Judged after the game, as it needs where they truly began
    priced   a forecast closed with what happened (CLAUDE.md, *Large issues first*): a builder of ours killed within its
             job's own seconds (`t=`) after a pick that priced its death there at none (every `*risk=` of the job at 0,
             or none carried: `[ANV-RECLAIM]`, and the chosen job of `[ANV-PICK]`). The deaths are the in-memory truth's `dead` lines, the real game's decision tape
             (`E 10`). Added on the owner's word of 2026-12-18 ("add any new gates you think might be worth it"): over 8
             memory games on v1a64's tape (mem_238c567_46f77e8_0-7) 71 of 419 reclaims priced at no risk died inside the
             job, and 106 of 690 priced under a tenth; v1a63 lost 42 builders within a second of being kept at work. A
             yes/no gate: the model said nothing could kill it there
    lean     the leanness limits (CLAUDE.md, *Lean and event-based*), read from the game's own `[ANV-TIME] jobs` lines, a
             real game as a memory one: any game minute whose calls of all parts exceed `perf_check.ALL_MAX`, or one part's
             reach `perf_check.PART_MAX`. perf_check judged the two gate tapes only, and the rule's "read every real
             game's jobs against the same rates" stood ungated: v1a63 ran 71,028 calls a minute against 35,000 and was
             installed and played on
    noaa        aircraft took more from a team than two anti-air towers cost, and it had finished no anti-air at all
    shortsight  the plan's look-ahead fell to under half and was back within a minute: one payment (a wreck reclaimed)
             read as income to plan on (v1a186 7:30, no lab for 4.5 minutes with the metal store full)
    silent   no attack or base call weighed for three minutes, between two that were (v1a227: 870 s)
    asking   questions in more than one frame of any 30 (owner, 2026-12-24: "did you already make it illegal to send
             questions every frame??? do that now,1 per 30 max gate"), our own look-ups and the engine's: `[ANV-ASKING]`
    dud      Junos' shots told to fire that killed nothing all game (owner, 2026-12-24: "youve never used juno"): the
             forecast of `[ANV-PULSE] fires` closed against the game's own count
    trade    metal of theirs killed for each of ours lost (finished units), to a minute's end, under every same-map
             winner's at that minute who had lost as much by then, by more than 20%. The in-memory truth or the real
             game's deep capture; the winners' captures. Added on the owner's word of 2026-12-18 ("add as many new gates as
             needed", after "your unit composition and micro are fucking garbage"): od89 ran 0.52-0.60 at 8:00-9:00
             against the winners' 0.84-0.86, and no gate judged what the army does with its metal
    kind     a fighting kind of ours (armed, mobile, builds nothing) that killed less for its metal lost than every
             winner's fighting kind that had lost as much by the same minute, by more than 20%
    paid     a kind of theirs that killed more of ours, for its metal fielded, than any kind of theirs earned against a
             winner while none of it had died (0.7x on Comet Catcher), by more than 20%: what beats us left unanswered
    still    our army above theirs at three minute marks running, no metal of theirs killed meanwhile, while every winner
             had killed more by then (the owner: "lost like a completely inactive ai")
    slow     raids met only after they harmed: of the armed ground units of theirs come onto our half by a minute's end,
             the share our side met (hit) before it hit anything of ours, under every same-map winner's at that minute
             that had taken as many raiders by then, by more than 20% (`tools/raid_stop.py`; the in-memory truth's `hit`
             lines or the deep capture). Added on the owner's word of 2026-12-19 ("add a gate around slow reaction and
             lack of reaction", after "your reactions to raids are mostly reactive and very very slow"): v1a69-v1a72 met
             4-21% before harm to 12:00, the 3 Comet Catcher winners 35-48%
    raided   raids never answered: the share of those raiders that harmed us and were not met by the minute's end, over
             every such winner's, by more than 20% (v1a69 10 of 20, v1a72 7 of 24 at 12:00; the winners 2-7%)
    eaten    our own labs reclaimed by us: one sooner after its finish than any same-map winner's soonest, less 20%, or
             more of them by a minute than any winner lasting as long had, by more than 20% (deep capture's killer team;
             a memory truth's `reclaimed` lines). v1a71-v1a74 ate 9-13 labs, 1-5 within a minute of done (v1a73: a
             Vehicle Plant 21 s after it was done); the 17 captured 1v1 winners at most 2, the soonest 63 s
    rebought a lab of ours eaten and its kind built again, more of them by a minute than any same-map winner lasting as
             long, by more than 20% (owner, 2026-12-19: "stop eating labs you're gonna use!!!"). v1a71-v1a76 rebought
             4-13, 2-5 within two minutes; the 3 Comet Catcher winners none
    exposed  buildings that can stand anywhere (energy, converters, storages) shot down by theirs: the share of those
             finished by a minute, over every same-map winner's lasting as long, by more than 20%. Added 2026-12-22 with
             its fix (`Brain::goes_back`): 7 of 8 memory games without it (nR_0-7) fail at 4:00, 1-4 of 5-8 lost, Solars
             put up beside the forward extractor the builder stood at; the 3 Comet Catcher winners none before 14:00
    unsent   an order command refused because the branch that made it gave the unit back in the same round (`[ANV-COMMAND]
             not sent ... told by safe, now under job`): the unit decided on is left without the decision. Added
             2026-12-22 with its fix (`Game::no_order`): 5 of 12 memory games without it fail (ev_1, ev_3, st_3, sr_0,
             sr_3), the commander's walk out of fire among them 37 of 51 times
    refused  a building the game refused at a place, ordered there again and refused again, by any builder (`[ANV-ORDER]
             ... refused:`). Added 2026-12-23: as Cortex 276 of 341 refused extractor upgrades were repeats at a place
             already refused (runs/cortape); the place is barred until a building comes or goes there (`place_refused`)
    recurring  a fault of the decision gate (not a stop gate itself) found in this game and in at least half of its peers
             (a memory game's the other seeds of its batch, a real game's the 10 real games before it; 4 peers at
             least): a fault that comes back is one never fixed (the owner, 2026-12-18: "especially add gates on
             recurring issues"). v1a68: 31 such, among them a killer left alive, extractors lost with the army at home,
             attacks begun on a forecast of losing (9 of 10); od89 seed 0: 21, our own lab reclaimed in 19 of 19

The limits stand 20% looser than quoted above (the owner, 2026-12-14: "you are allowed to losen all gates by 20%"): t2
30:00, t3 54:00, noradar 3:36, duplab 32:00, churn 12 orders, idle 2.4 s, comp 20% under the winners' lowest
share and metal. The others have no number to loosen.

Ours is read from our `[ANV] built <kind> t=<s>s` lines, the facts of a kind (tier, lab, static, armed, air, metal)
from the winners' own `built` rows in runs/replays.db (as composition.py). A kind no player ever built is unknown and
counted nowhere. `Watch` reads a live log as it grows (swing.py); `check(path)` a whole one (decision_gate.py).

    python -I tools/stop_gates.py runs/<run> [--map NAME]
"""
import glob
import heapq
import math
import os
import re
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bomb_close  # noqa: E402
import composition  # noqa: E402
import fight_close  # noqa: E402
import raid_stop  # noqa: E402
import help_close  # noqa: E402
import lab_close  # noqa: E402
import share_close  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DB = os.path.join(ROOT, "runs", "replays.db")
MAP = "Comet Catcher Remake 1.8"   # the gate tape's map, for a memory game (it has no start script)


def map_of(g00):
    """the map a game was played on, from its start script, else the gate tape's: whose winners every gate compares with"""
    try:
        text = open(os.path.join(g00, "script.txt"), encoding="utf-8", errors="replace").read()
    except OSError:
        return MAP
    m = re.search(r"mapname\s*=\s*([^;]+);", text, re.I)
    return m.group(1).strip() if m else MAP
BUILT = re.compile(r"\[ANV\] built (\w+) t=(\d+)s")
OF_TEAM = re.compile(r"@t(\d+)\s*$")   # whose line it is: every line of ours ends with its team
LOST = re.compile(r"\[ANV\] lost (\w+) t=(\d+)s")   # a finished unit of ours lost (`Brain::on_destroyed`)
LOST_FRAME = re.compile(r"\[ANV\] lost frame (\w+) t=(\d+)s")   # a frame of ours lost unfinished (`Brain::on_destroyed`)
STALL = re.compile(r"\]\[f=0*(\d+)\] .*?\[ANV-STALL\] f=(\d+) energy begins (.*)")
# the harness's own watch of the same stall, both games: the AI reads the world on events only and can miss one between
HSTALL = re.compile(r"\[HARNESS\] stall f=(\d+) team=0 begins (.*)")
FRAME = re.compile(r"\]\[f=0*(\d+)\]")
MEXES = 3        # the owner's number: extractors allowed among the first buildings
FIRST = 3        # the owner's number: the first buildings of another kind
# every limit with a number stands 20% looser than the owner first set it (the owner, 2026-12-14: "you are allowed to losen
# all gates by 20%"): a deadline and a most 20% up, a least 20% down. A limit of 0 (stall, spill, flee, insub ...) and a
# whole count that 20% does not reach the next number of (MEXES, FIRST, UNFINISHED_N: 3 -> 3.6) stay as they were
T2_AT = 30 * 60  # the owner's clock for tier 2 (25:00, +20%)
T3_AT = 54 * 60  # the owner's clock for tier 3 (45:00, +20%)
# a building's order: `build <def> at (x,z)`, or the plan's head `<job>@x,z first` (the first order of a game has no
# `build` line); both name one place, so a place is one building whichever line names it first (sim gateC: `mex@1008,2432
# first` and `build armmex at (1008,2432)` counted as two, and two extractors by 0:45 read as a fourth)
ORDER = re.compile(r"\[ANV-ORDER\] f=(\d+) u=\d+ (?:build (\w+) at \((-?\d+),(-?\d+)\)|(\w+)@(-?\d+),(-?\d+) first)")
INIT = re.compile(r"\[ANV-INIT\] core-rs .*?ourCom=(\S+) theirCom=(\S+)")
UNSENT = re.compile(r"\[ANV-COMMAND\] f=(\d+) not sent: (#\d+ .* told by \w+, now under \w+)")
START = re.compile(r"\[ANV-START\] (placed .*REFUSED.*|sent \(0,0\).*)")
ASSIST = re.compile(r"\[ANV-ASSIST\] f=(\d+) u=(\d+) lab #")
FIRSTU = re.compile(r"\[ANV-(?:ORDER|GO)\] f=\d+ u=(\d+) ")
GATES = ("blindraid", "kepthome", "noaa", "overpaid", "opening", "stall", "t2", "t3", "comp", "commander", "start", "boost", "flee", "noradar", "spill", "duplab", "slowlab", "nomex", "insub", "apart", "door", "line", "dear", "churn", "unfinished", "outside", "idle", "unanswered", "dither", "repeat", "unbound", "reader", "decider", "compare", "ruledout", "diverge", "priced", "misjudged", "overrated", "bombed", "unshared", "deserted", "loner", "unclosed", "lean", "asking", "silent", "shortsight", "dud", "trade", "kind", "paid", "still", "slow", "raided", "eaten", "rebought", "against", "undone", "redecided", "refused", "alone", "stuck", "marched", "exposed", "unsent", "recurring")
ESTALL = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=0 .*? e=(\d+)/(\d+)")
# the Brain's own 5-second line (`[ANV-SIM]`, the measured store and income): the engine's stats come once a minute, and
# v1a53's store sat at 1.2 of 1,200 from 1:15 to the end at 1:46 between them, the gate never seeing it (the build
# installed then wrote no `[ANV-STALL]`). Empty is less than one frame's income in store (what is left inside a frame)
SIMSTALL = re.compile(r"\[ANV-SIM\] f=(\d+) m=[\d.]+/\d+ e=([\d.]+)/(\d+) make=[\d.]+/([\d.]+)")
EXCESS = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=0 .*? m=(\d+)/(\d+).*? m_excess=(\d+)")
RADAR = re.compile(r"^(arm|cor|leg)a?rad$")   # the radar towers
RADAR_AT = 216   # the owner's clock for the first radar (2:00 on 2026-12-10, 2:30 on 2026-12-11, 3:00 on 2026-12-12, +20%)
DUPLAB_AT = 32 * 60   # the owner's clock: a second lab of one kind is allowed from minute 40, 20% sooner
INSUB = re.compile(r"\[ANV-INSUB\] f=(\d+) (.*)")
APART = re.compile(r"\[ANV-APART\] f=(-?\d+) (.*)")
LINE = re.compile(r"\[ANV-LINE\] f=(-?\d+) (.*)")
DOOR = re.compile(r"\[ANV-DOOR\] f=(-?\d+) (.*)")
DEAR = re.compile(r"\[ANV-DEAR\] f=(-?\d+) (.*)")
COMMAND = re.compile(r"\[ANV-COMMAND\] f=-?\d+ round=")   # the side's one plan was made
GIVEN = re.compile(r"\[ANV-(GO|ORDER|FAC|ARMY|HUNT|SCOUT)\] f=(\d+) (.*)")   # a unit was given something to do
CHURN = re.compile(r"\[ANV-CHURN\] f=(\d+) (.*)")
# a look that ruled out some of their starts (`Brain::log_ruled`): the starts its sight held whole with their commander's
# build reach, where their first buildings stand
RULED = re.compile(r"\[ANV-RULED\] f=(\d+) look=\((-?\d+),(-?\d+)\) r=(\d+) reach=(\d+) starts:(.*)")
# the owner's hard rules of 2026-12-12 (`core-rs/src/cause.rs`): work for no event, a question outside the one world
# read, an order outside the one decision round
BREACH = re.compile(r"\[ANV-(UNBOUND|READER|DECIDER)\] f=(-?\d+) (.*)")
BREACH_WHAT = {"UNBOUND": "work done for no engine event", "READER": "an engine question outside the one world read",
               "DECIDER": "an order outside the one decision round"}
DITHER = re.compile(r"\[ANV-DITHER\] f=(\d+) (.*)")
REPEAT = re.compile(r"\[ANV-REPEAT\] f=(\d+) (.*)")
OUTSIDE = re.compile(r"\[ANV-OUTSIDE\] f=(\d+) (.*)")
UNFINISHED = re.compile(r"\[ANV-UNFINISHED\] f=(\d+) (.*)")
IDLE = re.compile(r"\[HARNESS\] idle f=(\d+) team=0 (.*)")
# the sim's own stop: an AI asked the world what it can't answer, and would decide on a 0 (`examples/play.rs`)
UNANSWERED = re.compile(r"\[HARNESS\] STOP unanswered f=(\d+) (.*)")
IDLE_FRAMES = 72     # two army rounds (2 s), +20%: how long a unit may have nothing to do (`play::IDLE_FRAMES`, the widget)
SHIFT = 32              # the engine's SHIFT_KEY order option: queued behind the order before
UNFINISHED_N = 3        # the 1v1 winners' longest run (2026-12-13): builds ordered in a game minute, none finished
CHURN_N = 12            # the owner's number (2026-12-11, 10, +20%): at most 12 orders to one unit in a game minute
CHURN_FRAMES = 60 * 30  # a game minute
COMP_ROOM = 0.2            # how far outside the winners' lowest and highest share an army's may lie, as a part of each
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


def metal(rows, f, a, b):
    """the army's metal by class (tier, air) built in the stage"""
    by, _ = composition.tally(rows, f, a, b)
    return {k: v for k, v in by.items() if k.startswith("army")}


def shares(rows, f, a, b):
    army = metal(rows, f, a, b)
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
        self.begun = {}         # team -> the opening's buildings, in the order begun
        self.sites = set()      # places (x, z) ordered: one building a place
        self.com = None         # our commander's unit id (the first unit ordered)
        self.boosted = None     # when the commander first assisted a lab
        self.con = None         # when our first constructor was done
        self.ordered = False    # the log has our build orders: the opening is read from them, not from what finished
        self.players = players(c, mapname)
        self.stats = {}         # second -> our stats then (the harness's truth)
        self.mexn = {}          # second -> our extractors then

    def opening(self, u, s, team=""):
        """A building begun by one of our teams: its extractor past `MEXES` before `FIRST` others fails `opening`. Each team
        opens for itself: the first extractors of four allies were counted as one player's four (v1a164 0:00, 2026-12-26)."""
        first = self.begun.setdefault(team, [])
        if sum(not extractor(b) for b in first) >= FIRST:
            return
        first.append(u)
        mex = sum(extractor(b) for b in first)
        if extractor(u) and mex > MEXES:
            self.fail("opening", s, f"extractor {mex} before {FIRST} other buildings",
                      f"{(team + ': ').lstrip(': ')}{u} at {clock(s)}; first buildings {', '.join(first)}"[:240])

    def lab(self, u, s, place, team=""):
        """a lab begun by one of our teams: its second of the same kind before 32:00 fails `duplab`. Each team has its own:
        four allies with an Aircraft Plant each were read as one team with a second at 0:57 (v1a99)"""
        d = self.f.get(u)
        if not (d and d.get("fac") and d["static"]):
            return
        seen = self.__dict__.setdefault("labsat", {})
        first = seen.setdefault((team, u), place)
        if first != place and place is not None and s < DUPLAB_AT:
            self.fail("duplab", s, f"a second {u} before 32:00", f"{u} at {place} ({clock(s)}); the first at {first}")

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
            team = OF_TEAM.search(line)
            team = team.group(1) if team else ""
            m = LOST.search(line)
            if m and (team, m.group(1)) in self.__dict__.get("labsdone", {}):
                self.labsdone[(team, m.group(1))] -= 1
                if self.labsdone[(team, m.group(1))] <= 0:
                    self.__dict__.get("labsat", {}).pop((team, m.group(1)), None)   # none standing: the next begun is a first
            # a lab frame lost unfinished with none of its kind finished standing: the next begun is a first (sim gate
            # 2026-12-11: the Advanced Bot Lab's frame died at 13:42, the one begun at 13:48 read as a second)
            m = LOST_FRAME.search(line)
            if m and self.__dict__.get("labsdone", {}).get((team, m.group(1)), 0) <= 0:
                self.__dict__.get("labsat", {}).pop((team, m.group(1)), None)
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
                    self.opening(u, s, team)
                if d and d.get("fac") and d["static"]:
                    # every finished lab counts too: a second lab begun by an order no line names was missed (v1a52's four
                    # Bot Labs, v1a40's two Vehicle Plants)
                    # standing ones only: a lab rebuilt after the first was lost (`[ANV] lost`) is not a second (sim gate:
                    # the Aircraft Plant killed by raiders at 5:36, its rebuild done at 8:23)
                    done = self.__dict__.setdefault("labsdone", {})
                    done[(team, u)] = done.get((team, u), 0) + 1
                    if done[(team, u)] > 1 and s < DUPLAB_AT:
                        self.fail("duplab", s, f"a second {u} before 32:00", f"{u} number {done[(team, u)]} standing at {clock(s)}")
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
                    self.lab(site[0], int(m.group(1)) // 30, site[1], team)
                    self.opening(site[0], int(m.group(1)) // 30, team)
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
            m = HSTALL.search(line)
            if m:
                self.fail("stall", int(m.group(1)) // 30, "energy stalled (the harness's watch)", m.group(2)[:160])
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
                self.fail("churn", int(m.group(1)) // 30, "more than 12 orders to one unit in a game minute",
                          m.group(2)[:200])
            m = UNFINISHED.search(line)
            if m:
                self.fail("unfinished", int(m.group(1)) // 30, "a builder sent from build to build, none finished",
                          m.group(2)[:200])
            m = OUTSIDE.search(line)
            if m:
                self.fail("outside", int(m.group(1)) // 30, "a unit sent off the map", m.group(2)[:200])
            m = IDLE.search(line)
            if m:
                self.fail("idle", int(m.group(1)) // 30, "a unit with nothing to do", m.group(2)[:200])
            m = UNANSWERED.search(line)
            if m:
                self.fail("unanswered", int(m.group(1)) // 30, "a question the simulated world has no answer to", m.group(2)[:200])
            m = DITHER.search(line)
            if m:
                self.fail("dither", int(m.group(1)) // 30, "a unit turned back before it got where it was sent",
                          m.group(2)[:200])
            m = REPEAT.search(line)
            if m:
                self.fail("repeat", int(m.group(1)) // 30, "one unit sent the same order a third time running",
                          m.group(2)[:200])
            m = BREACH.search(line)
            if m:
                self.fail(m.group(1).lower(), max(int(m.group(2)), 0) // 30, BREACH_WHAT[m.group(1)], m.group(3)[:200])
            m = INSUB.search(line)
            if m:
                self.fail("insub", int(m.group(1)) // 30, "insubordination: an order from outside the chain of command",
                          m.group(2)[:200])
            m = UNSENT.search(line)
            if m:
                self.fail("unsent", int(m.group(1)) // 30, "an order made and never sent: its unit was given back in the same round",
                          m.group(2)[:200])
            m = APART.search(line)
            if m:
                self.fail("apart", max(int(m.group(1)), 0) // 30, "a unit decided apart from the side's one plan", m.group(2)[:200])
            m = DOOR.search(line)
            if m:
                self.fail("door", max(int(m.group(1)), 0) // 30, "a lab's way out is built on", m.group(2)[:200])
            m = LINE.search(line)
            if m:
                self.fail("line", max(int(m.group(1)), 0) // 30, "a walk timed along the straight line, not over the ground",
                          m.group(2)[:200])
            m = DEAR.search(line)
            if m:
                self.fail("dear", max(int(m.group(1)), 0) // 30, "an energy producer chosen where a cheaper one per energy a "
                          "second was ours to build", m.group(2)[:200])
            if COMMAND.search(line):
                self.plan_made = True
            elif not self.__dict__.get("plan_made"):
                m = GIVEN.search(line)
                if m:
                    self.plan_made = True   # said once
                    self.fail("apart", int(m.group(2)) // 30, "a unit was given work with no plan of the side made",
                              f"{m.group(1)} {m.group(3)}"[:200])
            m = FLEE.search(line)
            cover = m and re.search(r"t_die=([\d.]+).*to_cover=1 t_go=([\d.]+)", line)
            if m and not (cover and float(cover.group(2)) < float(cover.group(1))):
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
            self.fail("t2", T2_AT, "no tier 2 lab by 30:00", f"labs: {self.labs()}")
        if self.now >= T3_AT and getattr(self, "t3_at", T3_AT + 1) > T3_AT:
            self.fail("t3", T3_AT, "no tier 3 lab by 54:00", f"labs: {self.labs()}")
        for a, b in composition.WINDOWS:
            if (a, b) in self.judged or self.now < b * 60:
                continue
            self.judged.add((a, b))
            held = [rows for mins, rows in self.win if mins >= b]
            if len(held) < 2:
                continue
            ours = shares(self.rows, self.f, a, b)
            theirs = [shares(rows, self.f, a, b) for rows in held]
            ours_m = metal(self.rows, self.f, a, b)
            theirs_m = [metal(rows, self.f, a, b) for rows in held]
            off = []
            # only less than every winner fails (owner, 2026-12-16: "can you remove the upward check? having MORE than the
            # winners may not be a fault, we will judge on per-game basis"): a class under the winners' lowest share and
            # under their lowest metal in it too. The shares sum to one, so more of one class reads as a smaller share of
            # another; that one is short only where its metal is (sim yo0: Tier 2 36% against the winners' 0-0% at 14:00)
            for k in sorted(set(ours).union(*theirs)):
                lo, hi = min(t.get(k, 0) for t in theirs), max(t.get(k, 0) for t in theirs)
                o = ours.get(k, 0)
                lo_m, o_m = min(t.get(k, 0) for t in theirs_m), ours_m.get(k, 0)
                if o < lo * (1 - COMP_ROOM) - 1e-9 and o_m < lo_m * (1 - COMP_ROOM) - 1e-9:
                    off.append(f"{k} {o:.0%} {o_m:.0f}m (winners {lo:.0%}-{hi:.0%}, at least {lo_m:.0f}m)")
            if off:
                self.fail("comp", b * 60, f"army composition {a}:00-{b}:00 short of every winner's", "; ".join(off))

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
                out.append((int(m.group(1)), int(m.group(3)), f"{m.group(2)}{m.group(4)[:80]}" + (" ^fight" if " ^fight" in m.group(4) else "")))
        return out, "tape"
    run = os.path.basename(os.path.dirname(os.path.abspath(g00)))
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    if not teams or not os.path.isfile(deep):
        return None, "none"
    c = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
    rows = c.execute(
        f"select f, u, cmd, params from d_cmd where replay_id=? and team in ({','.join('?' * len(teams))}) "
        "and source != 'lua' and u is not null order by f", (f"ours-{run}", *teams)).fetchall()
    # the capture does not say which part gave an order: an armed mobile unit that builds nothing is the army's, so its
    # orders are the fighting micro's (`^fight`, not counted by the churn gate)
    fight = {u for (u,) in c.execute(
        "select d.u from d_unit d join unitdefs k on k.name = d.def where d.replay_id=? and k.armed and not k.builder "
        "and not k.static and not k.factory", (f"ours-{run}",))}
    c.close()
    if not rows:
        return None, "none"
    return [(f, u, f"{cmd} {p or ''}"[:80] + (" ^fight" if u in fight else "")) for f, u, cmd, p in rows
            if not (cmd.startswith("build:") and len((p or "").split(",")) < 3)], "capture"


def churn(orders):
    """The first 11th order to one unit inside a game minute, or None (the live gate's count, `Game::order`). The fighting
    micro's orders (`^fight` on the tape) are not counted, as the live gate does not (owner, 2026-12-20: "for fighting micro
    no cap"); a real game's deep capture marks them by the unit (`orders_of`)"""
    seen = {}
    for f, u, what in orders:
        if " ^fight" in what:
            continue
        q = seen.setdefault(u, [])
        q.append(f)
        if len(q) > CHURN_N:
            first = q.pop(0)
            if f - first < CHURN_FRAMES:
                return f, u, f - first, what
    return None


def unfinished(g00):
    """The first build order over the unfinished gate in a finished real game, from its deep capture (the live gate's
    count, `Game::count_open`), or None. An in-memory game played before the gate has no record of where its buildings
    stood, so only its own `[ANV-UNFINISHED]` lines judge it"""
    teams = our_teams(g00)
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    if not teams or not os.path.isfile(deep):
        return None
    rid = "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00)))
    marks = ",".join("?" * len(teams))
    c = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
    # only an order that replaces what the builder was doing is one more build left unfinished: a build queued behind
    # another (shift) is a plan, and every one of the 17 winners queues one. All of ours replace (`Brain::build_order`),
    # also the shifted one behind its own clearing move of the same frame (`stand_clear`)
    ev, moved = [], {}
    for f, u, cmd, p, o in c.execute(
            f"select f, u, cmd, params, opts from d_cmd where replay_id=? and team in ({marks}) and source != 'lua' "
            "and u is not null order by f, rowid", (rid, *teams)):
        if not cmd.startswith("build:"):
            if not (o or 0) & SHIFT:
                moved[u] = f
        elif len((p or "").split(",")) >= 3 and (not (o or 0) & SHIFT or moved.get(u) == f):
            ev.append((f, 1, u, cmd[6:], p))
    ev += [(f, 0, None, d, f"{x},0,{z}") for f, d, x, z in c.execute(
        f"select done_f, def, x, z from d_unit where replay_id=? and team in ({marks}) and done_f is not null "
        "and x is not null", (rid, *teams))]
    c.close()
    seen = {}
    for f, order, u, d, p in sorted(ev, key=lambda e: (e[0], e[1])):
        a = p.split(",")
        x, z = float(a[0]), float(a[2])
        if not order:
            # a building stands where one was ordered (within a footprint square of it: placed on the engine's grid)
            for k in [k for k, q in seen.items() if any(o[1] == d and abs(o[2] - x) <= 16 and abs(o[3] - z) <= 16 for o in q)]:
                del seen[k]
            continue
        q = seen.setdefault(u, [])
        q.append((f, d, x, z))
        if len(q) > UNFINISHED_N:
            if f - q[0][0] < CHURN_FRAMES:
                return f, u, f - q[0][0], " > ".join(f"{o[1]}@{o[2]:.0f},{o[3]:.0f}" for o in q)
            q.pop(0)
    return None


def idle(g00, rid=None, teams=None):
    """The first unit over the idle gate in a finished real game, from its deep capture (each unit's order queue, read
    every second), or None. The capture holds no stun, so a commander counts from its first order (it warps in stunned).
    `rid` and `teams` judge any captured replay (a winner's). A lab is not idle while a builder of its team has its
    reclaim as the first order (owner, 2026-12-13: "dont count lab as idle"); the capture does not tell a builder at work
    from one still walking there, as the widget and the sim do"""
    teams = teams or our_teams(g00)
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    if not teams or not os.path.isfile(deep):
        return None
    rid = rid or "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00)))
    marks = ",".join("?" * len(teams))
    c = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
    labs = {}     # engine id -> the labs of ours that had it: (capture id, done, died)
    for u, uid, done, died in c.execute(
            f"select d.u, d.uid, d.done_f, d.died_f from d_unit d join unitdefs t on t.name = d.def where replay_id=? and "
            f"team in ({marks}) and done_f is not null and t.factory", (rid, *teams)):
        labs.setdefault(uid, []).append((u, done, died))
    eats, empty_labs = {}, set()     # builder -> the lab it reclaims; the labs whose own queue is empty
    units = {u: (d, done, died) for u, d, done, died in c.execute(
        f"select d.u, d.def, d.done_f, d.died_f from d_unit d join unitdefs t on t.name = d.def where replay_id=? and "
        f"team in ({marks}) and done_f is not null and t.buildpower > 0", (rid, *teams))}
    end = c.execute("select max(f) from d_queue where replay_id=?", (rid,)).fetchone()[0]
    since, best = {}, None

    def close(u, f):
        nonlocal best
        s = since.pop(u, None)
        if s is not None and f - s >= IDLE_FRAMES and (best is None or s + IDLE_FRAMES < best[0]):
            best = (s + IDLE_FRAMES, u, f - s, units[u][0])
    # each queue as it changes, and each unit's death (no queue): a dead builder reclaims nothing
    rows = heapq.merge(c.execute("select f, u, queue from d_queue where replay_id=? order by f", (rid,)),
                       sorted((x[2], u, None) for u, x in units.items() if x[2]), key=lambda r: r[0])
    for f, u, queue in rows:
        if u not in units:
            continue
        d, done, died = units[u]
        m = re.match(r"RECLAIM\((\d+)\|", queue or "")
        lab = next((x[0] for x in labs.get(int(m.group(1)), []) if x[1] <= f <= (x[2] or f)), None) if m else None
        was = eats.pop(u, None)
        if lab is not None:
            eats[u] = lab
            close(lab, f)
        if was is not None and was in empty_labs and was not in eats.values():
            since.setdefault(was, f)
        (empty_labs.add if queue == "" else empty_labs.discard)(u)
        if queue != "":
            close(u, min(f, died or f))
        elif u not in since and u not in eats.values() and not (d in ("armcom", "corcom", "legcom") and f <= done):
            since[u] = max(f, done)
    c.close()
    for u in list(since):
        close(u, units[u][2] or end)
    return best


def their_starts(g00):
    """Where each enemy commander truly began: the in-memory game's truth (`born` lines of the commanders, before frame
    0), else the real game's deep capture (`ours-<run>`). [] when neither holds it"""
    teams = our_teams(g00)
    out = []
    truth = os.path.join(g00, "truth.txt")
    if os.path.isfile(truth):
        for ln in open(truth, encoding="utf-8", errors="replace"):
            p = ln.split()
            if len(p) >= 7 and p[0] == "born" and int(p[1]) <= 0 and p[4].endswith("com") and int(p[2]) not in teams:
                out.append((float(p[5]), float(p[6])))
        return out
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    if not teams or not os.path.isfile(deep):
        return out
    rid = "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00)))
    c = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
    marks = ",".join("?" * len(teams))
    return [(x, z) for x, z in c.execute(
        f"select x, z from d_unit where replay_id=? and team not in ({marks}) and def like '%com' and born_f <= 0", (rid, *teams))]


def ruledout(text, g00):
    """The first look that ruled out a start of theirs within their commander's build reach of where it truly began
    (sim jq3: a look 670 from their start, sight 635, ruled it out unseen, and the army hunted a guess 2,000 from their
    base from 5:32 to the end, 50k lost to 12k), or None"""
    starts = their_starts(g00)
    if not starts:
        return None
    for m in RULED.finditer(text):
        reach = float(m.group(5))
        for x, z in re.findall(r"\((-?\d+),(-?\d+)\)", m.group(6)):
            for sx, sz in starts:
                if math.hypot(float(x) - sx, float(z) - sz) <= reach:
                    return int(m.group(1)), m.group(0)[m.group(0).index("f="):][:200], (sx, sz)
    return None


def check(path, mapname=MAP, back=False):
    """The stop gates on a game's infolog; `back` also judges, from the game's own order record, the gates a game played
    before they logged themselves (churn): a finished game with no record of its orders is `blind`, never a pass"""
    w = Watch(mapname)
    text = open(path, encoding="utf-8", errors="replace").read()
    w.feed(text)
    hit = ruledout(text, os.path.dirname(path))
    if hit:
        f, what, (sx, sz) = hit
        w.fail("ruledout", f // 30, "their real start ruled out by a look", f"{what}; their commander began at ({sx:.0f},{sz:.0f})")
    if back and "churn" not in w.fails:
        orders, source = orders_of(os.path.dirname(path))
        if orders is None:
            w.fails["blind"] = dict(gate="blind", when="-", secs=0, what="no record of the game's orders (no order tape, no deep capture)",
                                    evidence="churn not judged", compare=([], True))
        else:
            hit = churn(orders)
            if hit:
                f, u, span, what = hit
                w.fail("churn", f // 30, "more than 12 orders to one unit in a game minute",
                       f"f={f} u={u} {CHURN_N + 1} orders in {span} frames, the last {what} ({source})")
    if back and "unfinished" not in w.fails:
        hit = unfinished(os.path.dirname(path))
        if hit:
            f, u, span, what = hit
            w.fail("unfinished", f // 30, "a builder sent from build to build, none finished",
                   f"f={f} u={u} {UNFINISHED_N + 1} builds ordered in {span} frames, none finished: {what} (capture)")
    if back and "idle" not in w.fails:
        hit = idle(os.path.dirname(path))
        if hit:
            f, u, span, what = hit
            w.fail("idle", f // 30, "a unit with nothing to do", f"f={f} u={u} {what} idle {span / 30:.0f} s (capture)")
    diverged(w, os.path.dirname(path))
    priced(w, text, os.path.dirname(path))
    forecast(w, text)
    raids_closed(w, text)
    calls_end(w, text)
    bombed(w, text)
    noaa(w, text)
    overpaid(w, text)
    unshared(w, text)
    deserted(w, text)
    slowlab(w, text)
    nomex(w, text)
    loner(w, text)
    lean(w, text)
    asking(w, text)
    silent(w, text)
    shortsight(w, text)
    dud(w, text, os.path.dirname(path))
    stuck(w, text)
    glut(w, text)
    guard(w, text)
    aimless(w, text)
    marched(w, text)
    blindraid(w, text)
    army_gates(w, os.path.dirname(path), mapname)
    still(w, text, mapname)
    raids(w, os.path.dirname(path), mapname)
    eaten(w, os.path.dirname(path), mapname)
    rebuy(w, os.path.dirname(path), mapname)
    against_gate(w, text)
    undone_gate(w, text)
    passed_over_gate(w, text)
    redecided_gate(w, text)
    refused_gate(w, text)
    held_nothing_gate(w, text)
    no_number_gate(w, text)
    alone(w, os.path.dirname(path), mapname)
    exposed(w, os.path.dirname(path), mapname)
    recurring(w, path)
    return sorted(w.fails.values(), key=lambda x: x["secs"])


def diverged(w, g00):
    """`diverge`: a real game against memory games of its own code on its map (owner, 2026-12-18: "memory divergence
    doesnt have any gates? add gates on both metal, energy and any other divergence"). The memory games are its commit's
    Brain in today's world model (`tools/mem_of.py`, run by swing.py before the game); any quantity of
    `tools/diverge.py` (metal and energy income and store, army, buildings, units, extractors, constructors, labs, metal
    killed and lost, stall seconds, the army's modes, every [ANV-*] tag's rate) whose real value at a minute lies
    outside every memory game's fails, the farthest named first. v1a59-v1a68 against od37's memory: 10:00 metal in store
    1,600 against 0-932, 12:00 constructors 14 against 18-25. A real game with fewer than 4 memory games of its code
    fails too: it could not be judged. An in-memory game (no code.json) is not judged against itself."""
    run = os.path.dirname(g00)
    if not os.path.exists(os.path.join(run, "code.json")):
        return
    import diverge
    import mem_of
    try:
        _, b, wid, pat = mem_of.sets(run)
    except Exception as e:  # a commit no longer in the repository: nothing to build its memory from
        w.fail("diverge", 0, "no memory games of this game's code", str(e)[:200])
        return
    mem = [g for g in (diverge.read(p) for p in sorted(glob.glob(pat))) if g]
    if len(mem) < 4:
        w.fail("diverge", 0, f"{len(mem)} memory game(s) of this game's code (brain {b}, world {wid}), fewer than 4",
               f"python -I tools/mem_of.py {run}")
        return
    real = diverge.read(run)
    bad = [x for x in diverge.compare([real], mem) if x[5]] if real else []
    if bad:
        def far(x):
            _, _, med, lo, hi, _ = x
            return (lo - med if med < lo else med - hi) / ((hi - lo) or max(abs(hi), 1.0))
        bad.sort(key=far, reverse=True)
        first = min(x[0] for x in bad)
        w.fail("diverge", first * 60, f"{len(bad)} quantity-minutes outside every one of {len(mem)} memory games",
               "; ".join(f"{mi}:00 {k} {med:.0f} against {lo:.0f}..{hi:.0f}" for mi, k, med, lo, hi, _ in bad[:6]))


PRICED = re.compile(r"\[ANV-(RECLAIM|PICK)\] f=(\d+) u=(\d+) ([^\n]*)")


def deaths(g00):
    """Our units' deaths, {unit: frame}: the in-memory truth's `dead` lines, else the real game's decision tape
    (`E 10 <unit> <attacker>` after `F <frame>`, tape.rs). {} when neither is there"""
    teams = our_teams(g00) or [0]
    out = {}
    truth = os.path.join(g00, "truth.txt")
    if os.path.isfile(truth):
        for ln in open(truth, encoding="utf-8", errors="replace"):
            p = ln.split()
            if len(p) > 3 and p[0] == "dead" and int(p[2]) in teams:
                out.setdefault(int(p[3]), int(p[1]))
        return out
    tape = os.path.join(g00, "tape_0.txt")
    if os.path.isfile(tape):
        f = 0
        for ln in open(tape, encoding="utf-8", errors="replace"):
            if ln.startswith("F "):
                try:
                    f = int(ln[2:])
                except ValueError:
                    pass
            elif ln.startswith("E 10 "):
                p = ln.split()
                if len(p) > 2:
                    out.setdefault(int(p[2]), max(f, 0))
    return out


def priced(w, text, g00):
    """`priced`: the first builder of ours killed within its job's own seconds after a pick that priced its death there
    at none: every risk its job carries (`risk=`, `frame_risk=`, `com_risk=`, `up_risk=` ...) at 0, or none carried. A
    reclaim's line carries its job's `t=` and risks; a pick's chosen job is the first after ` | `, its own `t=` and
    risks before the next ` | `"""
    dead = deaths(g00)
    if not dead:
        return
    for m in PRICED.finditer(text):
        tag, f, u, rest = m.group(1), int(m.group(2)), int(m.group(3)), m.group(4)
        if u not in dead or not f <= dead[u]:
            continue
        if tag == "PICK":
            parts = rest.split(" | ")
            if len(parts) < 2:
                continue
            rest = parts[1]
        t = re.search(r"\bt=(\d+)", rest)
        # every risk the job carries (`risk=`, `frame_risk=`, `com_risk=`, `up_risk=` ...): all at none, or none priced
        risks = [float(x) for x in re.findall(r"\w*risk=([\d.]+)", rest)]
        if not t or any(risks):
            continue
        if dead[u] <= f + int(t.group(1)) * 30:
            w.fail("priced", dead[u] // 30, "a builder killed on a job priced at no risk",
                   f"f={f} u={u} {tag.lower()} {rest[:160]} ... dead at f={dead[u]}")
            return


def calls_end(w, text):
    """`kepthome`: a base calls fighters home (`[ANV-HOME] ordered`) until the raider is gone (`over`). Two calls or
    more with not one ever over: those called stay home for good. Alone in a 1v1 no call was ever looked at again (v1a249: 61
    calls, none over, 39 of 78 fighters called home at 23:23 with twice their army; v1a248 13; the owner's game on Forge 4)"""
    calls = re.findall(r"\[ANV-HOME\] f=(\d+) \d+ ordered to", text)
    if len(calls) >= 2 and not re.search(r"\[ANV-HOME\] f=\d+ over ", text):
        w.fail("kepthome", int(calls[1]) // 30, "fighters called home are never let go",
               f"{len(calls)} calls home from f={calls[0]}, not one over")


def raids_closed(w, text):
    """`unclosed`, the raids' half: a raid party sent (`[ANV-RAIDP] sent`) while the one before it was never set against
    what it did (`[ANV-RAIDB]`). One party is out at a time, so a second `sent` with no closing between them is a
    forecast dropped: 51 of 178 parties, those whose members all died (sims cor_n59_0-7), and the raids' record counted
    neither their loss nor their empty hands. The last party of a game may still be out. Each team's party is its own
    (`@tN`): read as one, any 4v4 failed as soon as two teams had one out.
    `apart`, the goals' half: a unit in two teams' parties at once. Three teams each sent the same 25 units to "the side's
    one goal" in one frame (v1a202 f=17287, T0, T1 and T3)."""
    out, told = {}, set()
    for m in re.finditer(r"\[ANV-RAID(?:P\] f=(\d+) (sent [^\n]*)|B\][^\n]*)", text):
        team = re.search(r"@t(\d+)\s*$", m.group(0))
        team = team and team.group(1)
        was = out.pop(team, None)
        if m.group(1) is None:
            continue
        f, line = int(m.group(1)), m.group(2)
        if was and "unclosed" not in told:
            told.add("unclosed")
            w.fail("unclosed", f // 30, "a raid party never set against what it did",
                   f"f={was[0]} {was[1][:90]}: no [ANV-RAIDB] before the next was sent at f={f}")
        ids = re.search(r"units=\[([\d, ]*)\]", line)
        ids = set(re.findall(r"\d+", ids.group(1))) if ids else set()
        for t, x in out.items():
            if ids & x[2] and "apart" not in told:
                told.add("apart")
                w.fail("apart", f // 30, "a unit was sent to two goals at once",
                       f"f={f} team {team} and f={x[0]} team {t} both send {len(ids & x[2])} units: {', '.join(sorted(ids & x[2])[:8])}")
        out[team] = (f, line, ids)


def unshared(w, text):
    """`unshared`: two of the harness's looks running, one of our teams with none of a resource beside an ally of ours whose
    store of it is full (owner, 2026-12-25: "learn to share t2 lab and share advanced constructors, cooperate"). v1a97:
    team 2 at 0-9 metal from 13:00 to 15:00, team 3 full. One look passes: a store runs empty between two rounds."""
    seen = sorted(share_close.looks(text))
    last = {}
    for f, r, poor, rich in share_close.apart(text):
        if r in last and seen.index(f) == seen.index(last[r]) + 1:
            w.fail("unshared", f // 30, "a team of ours had nothing while an ally's store was full",
                   f"{'metal' if r == 'm' else 'energy'}: team {poor} empty beside team {rich}, two looks running")
            return
        last[r] = f


def loner(w, text):
    """`loner`: a team of ours finished an advanced lab of its own begun after an ally's, and had never asked an ally for a
    constructor (owner, 2026-12-25: "learn to share t2 lab and share advanced constructors"). v1a99: team 3 began one
    by 10:00; the others began theirs after it, five in all, and no team upgraded an extractor (`lab_close.py`)"""
    for s, t, lab, ally, since in lab_close.alone(text):
        w.fail("loner", s, "a team of ours built its own advanced lab after an ally had begun one",
               f"team {t} finished {lab}; team {ally} had begun one by {since // 60}:{since % 60:02}, and no ally was ever asked")
        return


TECHM = re.compile(r"\[HARNESS\] tech f=(\d+) team=(\d+) .*?mex=(\d+)/(\d+)")


def nomex(w, text):
    """`nomex`: a team of ours has had no extractor while an ally of ours held two or more at the look (a minute) before:
    the metal spots are not shared out. v1a101: team 3 took all three spots of the corner it shared with team 2, and
    team 2 had none in 18:54 (owner, 2026-12-25: "4 teammates only built 3 of them on 20 minutes")"""
    ours = {int(t) for t in help_close.OURS.findall(text)}
    looks = {}
    for f, t, basic, up in TECHM.findall(text):
        if int(t) in ours:
            looks.setdefault(int(f), {})[int(t)] = int(basic) + int(up)
    had, before = set(), {}
    for f in sorted(looks):
        now = looks[f]
        had |= {t for t, n in now.items() if n}
        rich = max(before, key=before.get, default=None)
        for t in sorted(set(now) - had):
            if rich is not None and before[rich] >= 2:
                w.fail("nomex", f // 30, "a team of ours has no extractor beside an ally with several",
                       f"team {t} has never had one; team {rich} held {before[rich]} a minute before")
                return
        before = now


ADVGO = re.compile(r"\[ANV-GO\] f=(\d+) u=\d+ ((?:arm|cor|leg)a(?:lab|vp|ap|sy))@\S+ v=\S+ t=([\d.]+)[^\n]*?(?: @t(\d+))?\r?$", re.M)
ADVDONE = re.compile(r"\[f=(\d+)\][^\n]*\[ANV\] built (?:arm|cor|leg)a(?:lab|vp|ap|sy) t=[^\n]*?(?: @t(\d+))?\r?$", re.M)
TEAMLAST = re.compile(r"\[f=(\d+)\][^\n]*\[ANV-SIM\][^\n]*?(?: @t(\d+))?\r?$", re.M)


def slowlab(w, text):
    """`slowlab`: a team's first advanced lab was not done, nor any other of its, by twice the seconds forecast when its
    builder was first sent (within half to twice is a forecast that holds: CLAUDE.md, *Central thesis*). v1a97: 118 s
    forecast at 9:41, done after 390; v1a99's team 0: 235 s, done after 1,074; v1a98's team 1: 295 s, never done. v1a102's
    first (254 s, done after 347) passes. A team gone before the time was up isn't judged"""
    first, done, last = {}, {}, {}
    for f, name, secs, t in ADVGO.findall(text):
        first.setdefault(t, (int(f), name, float(secs)))
    for f, t in ADVDONE.findall(text):
        done.setdefault(t, int(f))
    for f, t in TEAMLAST.findall(text):
        last[t] = int(f)
    for t, (f, name, secs) in sorted(first.items(), key=lambda x: x[1][0] + 60 * x[1][2]):
        due = f + int(60 * secs)
        if last.get(t, 0) > due and done.get(t, due + 1) > due:
            took = f"done after {(done[t] - f) // 30} s" if t in done else "never done"
            w.fail("slowlab", due // 30, "a first advanced lab took over twice its forecast",
                   f"team {t or 0}'s {name}, sent for at {f // 1800}:{f // 30 % 60:02}: {secs:.0f} s forecast, {took}")
            return


def deserted(w, text):
    """`deserted`: within a minute one of our teams lost more metal in buildings than it kept, while an ally's army was worth
    more than what fell and no ally sent fighters there (`help_close.py`). v1a98: team 1 lost 1,066 of 1,381 at 17:00,
    7-20 s from three allies' 6,000 metal of army; v1a97's team 3 at 14:00 and team 1 at 17:00"""
    for f, t, lost, kept, ally, army in help_close.deserted(text):
        w.fail("deserted", f // 30, "a team of ours fell while its allies' army stayed away",
               f"team {t} lost {lost} metal of buildings and kept {kept}; team {ally} had an army of {army}, no help sent")
        return


def bombed(w, text):
    """`bombed`: a side's bomber runs, two or more, each forecast as a gain, together lost more metal in bombers than the
    buildings gone were worth: bombers fed to guns the forecast never learned of (owner, 2026-12-25: "you cannot keep
    sending 3 bombers against aa the whole game"). v1a96: 7 runs, 7 of 8 bombers lost. One run lost is how a gun is found,
    and passes. Told of the run whose close put the runs behind for the last time; a game before `value=` was logged has
    no metal to judge by."""
    sides = {}
    for r in bomb_close.runs(text):
        if r["end"] is not None and r["value"] is not None:
            sides.setdefault(r["team"], []).append(r)
    for team, rs in sides.items():
        took = paid = 0.0
        behind = None
        for r in rs:
            took += r["worth"] if r["gone"] else 0.0
            paid += r["lost"] * r["value"]
            behind = (behind or r) if paid > took else None
        if behind and len(rs) > 1:
            w.fail("bombed", behind["end"] // 30, "the bombers' runs, each forecast as a gain, lost more than they took",
                   f"{team} {len(rs)} runs: {sum(r['lost'] for r in rs)} of {sum(r['n'] for r in rs)} bombers lost, "
                   f"{paid:.0f} metal, for {took:.0f} taken; {sum(r['loss'] for r in rs):.0f} forecast lost")
            return


_ANTIAIR = {}


def antiair():
    """{kind: metal} of every unit and building with a weapon kept to aircraft (`onlytargetcategory = "VTOL"` in the game's
    own unit files, ref/game/units)"""
    if not _ANTIAIR:
        for d, _, names in os.walk(os.path.join(ROOT, "ref", "game", "units")):
            for n in names:
                if n.endswith(".lua") and n[:-4] in facts():
                    with open(os.path.join(d, n), encoding="utf-8", errors="replace") as fh:
                        if re.search(r'onlytargetcategory\s*=\s*"VTOL"', fh.read(), re.I):
                            _ANTIAIR[n[:-4]] = facts()[n[:-4]][0]
    return _ANTIAIR


LOST_OR_BUILT = re.compile(r"\[ANV\] (lost|built) (\w+) t=(\d+)s(?: by=(\w+))?(?:[^\n]*@t(\d+))?")


CREW_PICK = re.compile(r"\[ANV-FAC\] f=(\d+) next (\w+) constructor v=\S+ face=(-?[\d.]+)([^\n]*)")


def overpaid(w, text):
    """`overpaid`: a lab made a constructor told to be worth more than the best its own list of jobs gives it. Until v1a217
    each was also paid the metal left unspent, for the whole horizon: 114 of 187 picks to 10:00 of six 4v4s replayed, and
    from 7:00 on the armies of the five lost ones were the smaller. Read to a fiftieth: the line rounds its figures"""
    over, first = [], None
    for f, kind, face, rest in CREW_PICK.findall(text):
        note = re.search(rf"[ \]]{kind}=[\d.-]+\[best=(-?\d+).*?cost=(\d+)", rest)
        if note is None:
            continue
        told, jobs = float(face) * int(note[2]), int(note[1])
        if told > jobs * 1.02 + 1.0:
            over.append(f"{clock(int(f) // 30)} {kind} told {told:.0f} for jobs worth {jobs}")
            first = int(f) // 30 if first is None else first
    if over:
        w.fail("overpaid", first, "a constructor made is told to be worth more than the jobs it is listed for",
               f"{len(over)} of them: " + ", ".join(over[:3]))


def noaa(w, text):
    """`noaa`: aircraft took more metal from one of our teams than two of the cheapest anti-air towers cost, and that team
    had finished nothing that shoots at aircraft, building or unit. The first tower's price lost is how the threat is
    learned; the second is the tower not built. Owner, 2026-12-27: "you built exactly 0 antiair buildings after getting
    attacked by 5 bombers" (v1a188: teams 0 and 2 lost 1,046 and 1,800 to aircraft and never had any). Each team by
    itself: an ally's tower at its own base covers nothing here. What fell unfinished counts at its full price"""
    kinds = antiair()
    towers = [m for k, m in kinds.items() if not facts()[k][2] and m > 0]
    if not towers:
        return
    lost, has, first = {}, set(), None
    for what, kind, t, by, team in LOST_OR_BUILT.findall(text):
        if what == "built":
            if kind in kinds:
                has.add(team)
        elif aircraft(by) and team not in has:
            lost[team] = lost.get(team, 0.0) + facts().get(kind, (0.0,))[0]
            if first is None and lost[team] > 2 * min(towers):
                first = int(t)
    if first is not None:
        w.fail("noaa", first, "aircraft took more than two anti-air towers cost, and no anti-air was finished",
               "metal lost to aircraft before a team had any: " + ", ".join(
                   f"team {t or 0} {m:.0f}{'' if t in has else ' (never had any)'}" for t, m in sorted(lost.items()) if m > 2 * min(towers)))


def forecast(w, text):
    """The army's fight forecasts closed with what happened (`tools/fight_close.py`; CLAUDE.md: "Close every forecast with
    what happened"; owner, 2026-12-18, of closing them: "write gates around it"). Gate od103 11:12: a squad of 23 sent
    to defend with `ours=7942 theirs=6028`, a won fight, lost 1,333 metal to Rogues and Thugs in 30 s, and the 2:1 army
    lead of 12:00 was gone by 16:00 with nothing to say the forecast was wrong.
    - `unclosed`: a fight sent that can't be closed: the stance said its forecast (`lost=`) but not who went
      (`[ANV-SENT]`);
    - `misjudged`: the first fight sent for a gain (its forecast kills over its forecast losses) that lost more than it
      killed there and more than its forecast losses: a won fight that went the other way. Not "more than the gain it
      promised": the forecast kills ran at 0.26 times what was killed (sim fc_od104, 4 seeds, 127 fights), so that
      margin let a squad of 44 losing 911 for 463 pass (fc_od104_3 13:00);
    - `overrated`: the game's fights together, forecast as a gain, lost more than they killed."""
    xs = fight_close.close_text(text)
    if not xs:
        return
    for x in xs:
        if not x["said"]:
            w.fail("unclosed", x["f"] // 30, "a fight sent without who went, its forecast never closed",
                   f"f={x['f']} squad=#{x['squad']} {x['act']} #{x['target']}: no [ANV-SENT] line")
            break
    for x in xs:
        if x["f_killed"] > x["f_lost"] and x["lost"] > x["killed"] and x["lost"] > x["f_lost"]:
            w.fail("misjudged", x["f"] // 30, "a fight sent for a gain that lost more than it killed",
                   f"f={x['f']} squad=#{x['squad']} n={x['n']} {x['act']} #{x['target']} ours={x['ours']} "
                   f"theirs={x['theirs']}: forecast lost {x['f_lost']} killed {x['f_killed']}, happened lost "
                   f"{x['lost']:.0f} killed {x['killed']:.0f}, by {','.join(x['by']) or '-'}")
            break
    fl = sum(x["f_lost"] for x in xs)
    fk = sum(x["f_killed"] for x in xs)
    al = sum(x["lost"] for x in xs)
    ak = sum(x["killed"] for x in xs)
    if fk > fl and al > ak:
        # judged at the game's end: the second of the last fight sent
        w.fail("overrated", xs[-1]["f"] // 30, "the army's fights, forecast as a gain, lost more than they killed",
               f"{len(xs)} fights: forecast lost {fl} killed {fk}, happened lost {al:.0f} killed {ak:.0f}")


def lean(w, text):
    """`lean`: the leanness limits on the game's own `[ANV-TIME] jobs` lines (calls a game minute, by part): all parts
    over `perf_check.ALL_MAX`, or one part at `perf_check.PART_MAX` or more, the same counts perf_check makes of a tape"""
    import perf_check
    for m in re.finditer(r"\[ANV-TIME\] f=(\d+) jobs ms/calls: ([^\n]*)", text):
        ps = [(int(n), k) for k, _, n in re.findall(r"(\S+?)=(\d+)/(\d+)", m.group(2))]
        if not ps:
            continue
        f, total = int(m.group(1)), sum(n for n, _ in ps)
        top = max(ps)
        if total > perf_check.ALL_MAX or top[0] >= perf_check.PART_MAX:
            w.fail("lean", f // 30, "a game minute over the leanness limits",
                   f"f={f} all parts {total} calls (limit {perf_check.ALL_MAX}), the most {top[1]}={top[0]} (limit "
                   f"{perf_check.PART_MAX})")
            return



def asking(w, text):
    """`asking`: questions in more than one frame of any 30 (`cause::ASK_FRAMES`), our look-ups and the engine's alike, from
    the game's own `[ANV-ASKING]` lines. A log from before the count has none and is not judged here"""
    import calls_gate
    for f, frames, early, qs, by in calls_gate.asking(text):
        if early:
            top = sorted(by.items(), key=lambda x: -x[1])[:5]
            w.fail("asking", f // 30, "questions asked in more than one frame of any 30",
                   f"f={f} {early} of {frames} asking frames came within 30 of another, {qs} questions: "
                   + ", ".join(f"{k}={n}" for k, n in top))
            return


SILENT_S = 180   # the longest silence of eight games that weighed attacks throughout was 129 s (v1a216-v1a226, v1a223 at 1:36)


def silent(w, text):
    """`silent`: no attack and no base call weighed for three minutes by any player of ours (`[ANV-RAIDP]`), between two that
    were. v1a227 weighed none from 2:35 to 17:05 and nothing said so. The silence at a game's end is not judged: a side that
    lost its fighters has none to send"""
    at = [int(x) for x in re.findall(r"\[ANV-RAIDP\] f=(\d+)", text)]
    for a, b in zip(at, at[1:]):
        if b - a > SILENT_S * 30:
            w.fail("silent", a // 30, "no attack weighed for minutes", f"f={a} the next at f={b}, {(b - a) // 30} s on")
            return


SIGHT = re.compile(r"\[ANV-SIM\] f=(\d+) .*? h=(\d+)\b(?:[^\n]*@t(\d+))?")


def shortsight(w, text):
    """`shortsight`: the look-ahead of the plan (`h=`, what we own over our metal income) fell to under half of what it was and
    stood within a tenth of it again inside a minute. An extractor built or lost moves it for good; a wreck reclaimed is
    paid once. Read as income it cut v1a186's look-ahead from 501 to 79 s, six times, and a lab was worth nothing on it.
    Each team's plan by itself (the line's `@t`): read as one row, the four plans of v1a188 were 112 falls"""
    teams = {}
    for f, h, t in SIGHT.findall(text):
        teams.setdefault(t, []).append((int(f), int(h)))
    fell = sorted((f, a, h) for seen in teams.values() for (_, a), (f, h) in zip(seen, seen[1:])
                  if 2 * h < a and any(f < g <= f + 1800 and 10 * x >= 9 * a for g, x in seen))
    if fell:
        f, a, h = fell[0]
        w.fail("shortsight", f // 30, "the plan's look-ahead fell to under half and came back within a minute",
               f"f={f} from {a} to {h} s, {len(fell)} times in the game: something paid once was read as income")


def dud(w, text, g00=None):
    """`dud`: Juno shots fired on a forecast of kills (`[ANV-PULSE] ... fires`), every one that had time to land, and not
    one kill all game: the harness's `juno_n` (radars and jammers our Junos destroyed), or the in-memory truth's `pulse`
    lines. v1a62-v1a78 as Armada: 85 shots told, 0 kills, the order was one the engine refuses. A shot at mines alone is
    not in `juno_n`. A log with neither count is not judged"""
    shots = []
    for m in re.finditer(r"\[ANV-PULSE\] f=(\d+) #\d+ fires at \((-?\d+),(-?\d+)\) worth=(-?\d+)(?:[^\n]*? lands=(\d+))?", text):
        f = int(m.group(1))
        # older lines name no landing: a minute, longer than a flight over any map
        shots.append((int(m.group(5) or f + 1800), f, m.group(2), m.group(3), int(m.group(4))))
    truth = os.path.join(g00, "truth.txt") if g00 else None
    if truth and os.path.isfile(truth):
        with open(truth, encoding="utf-8", errors="replace") as fh:
            kills = [(0, sum(int(ln.split()[6]) for ln in fh if ln.startswith("pulse ") and ln.split()[2] == "0"))]
        end = max((x[0] for x in shots), default=0)
    else:
        kills = [(int(f), int(n)) for f, n in re.findall(r"\[HARNESS\] (?:stats|final) f=(\d+) dead=\w+ team=0 [^\n]*?juno_n=(\d+)", text)]
        end = max((f for f, _ in kills), default=-1)
    landed = [x for x in shots if x[0] <= end]
    if landed and kills and not max(n for _, n in kills):
        _, f, x, z, _ = landed[0]
        w.fail("dud", f // 30, "Junos fired and killed nothing all game",
               f"f={f} {len(landed)} shots landed, the first at ({x},{z}), forecast {sum(v[4] for v in landed)} metal, 0 kills")


def marched(w, text):
    """`marched`: an attack closed in its book weighed a gain: a goal's party (`[ANV-RAIDB]`, `Brain::raid_close`), the
    only attack there is since 2026-12-28, and in older games the army body's strike (`[ANV-ATTB]`). It fires on one
    (destroyed over loss) that lost more than it destroyed and more than its weighed loss: the body's own fights closed
    as the stance's are (`misjudged`), which read only squads and never the body. Sim ns_3 f=33367-36967: an attack
    weighed at 492 destroyed for 194 lost at a Heavy Light Laser Tower turned through 9 targets in 120 s along their
    tower line and lost 5,060 for 2,202, with no gate to say so (Punishers, Goliaths and Heavy Light Laser Towers did
    most of it, truth.txt `hit`)"""
    for m in re.finditer(r"\[ANV-ATTB\] f=(\d+) attack of (\d+) after (\d+)s of walk (\d+)s fight (\d+)s weighed "
                         r"destroyed=(-?\d+) loss=(-?\d+): destroyed=(-?\d+) lost=(-?\d+)", text):
        f, n, went, walk, fight, wd, wl, d, lost = (int(x) for x in m.groups())
        if wd > wl and lost > d and lost > wl:
            w.fail("marched", f // 30, "an attack of the army weighed a gain that lost more than it destroyed",
                   f"f={f} attack of {n}, {went}s out (walk {walk}s, fight {fight}s): weighed destroyed {wd} loss {wl}, "
                   f"happened destroyed {d} lost {lost}")
            return
    for m in re.finditer(r"\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?\d+) loss=(-?\d+) spot=(\w+): "
                         r"took=(-?\d+) lost=(-?\d+)", text):
        f, n, wd, wl, spot, d, lost = (x if x.isalpha() else int(x) for x in m.groups())
        if wd > wl and lost > d and lost > wl:
            w.fail("marched", f // 30, "a goal's party weighed a gain and lost more than it took",
                   f"f={f} party of {n} to a {spot} spot: weighed worth {wd} loss {wl}, took {d} lost {lost}")
            return


def blindraid(w, text):
    """`blindraid`: fighters sent at a spot where nothing of theirs was ever seen (`[ANV-RAIDB] ... spot=` held, empty or
    unseen; one at a building seen reads `known`). The army goes for what was seen, a scout looks at the rest (owner,
    2026-12-31: "empty? wdym? you dont scout anymore?" / "why do you guess"): 355 of the 688 parties of v1a256-261 went to a
    guess, and 180 of the 203 that saw their spot found nothing"""
    blind = [(int(f), int(n), s) for f, n, s in re.findall(r"\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed .*? spot=(held|empty|unseen):", text)]
    if blind:
        f, n, s = max(blind, key=lambda b: b[1])
        w.fail("blindraid", blind[0][0] // 30, "fighters sent at a spot nobody had seen",
               f"{len(blind)} parties, the largest f={f} of {n}, its spot {s}")


def stuck(w, text):
    """`stuck`: a builder left with no work (`[ANV-NOWORK]`) in the frame its own decision found metal or energy thrown
    away (`[ANV-DECIDE] ... thrown away metal M energy E`, `metal thrown M`). A player has a plan and adapts it: while
    anything goes to waste he always has something to do (owner, 2026-12-20: "getting stuck should not even be an
    available state" / "there is no reality in which a user gets stuck"). Last night's 5v5 on All That Glitters: 4,881
    `[ANV-NOWORK]`, every metal store full from 14:00; memory ef_0 f=6976: the commander idle at 3:52 with 727 energy
    thrown"""
    # a pick that ends `offered` hands the builder to the plan's search over the next frames (memory ef_0: NOWORK at f=1,
    # GO at f=3), so a builder is stuck only when its next pick ends with no work again and no order came between
    last, idle = {}, {}
    n, first = 0, None
    for m in re.finditer(r"\[ANV-(DECIDE|NOWORK|GO)\] f=(\d+) u=(\d+) ([^\n]*)", text):
        kind, f, u, rest = m.group(1), int(m.group(2)), m.group(3), m.group(4)
        if kind == "DECIDE":
            t = re.search(r"thrown away metal ([\d.]+) energy ([\d.]+)", rest)
            t2 = re.search(r"metal thrown ([\d.]+)", rest)
            last[u] = (f, (float(t.group(1)) + float(t.group(2)) if t else 0.0) + (float(t2.group(1)) if t2 else 0.0),
                       rest[:90])
        elif kind == "GO":
            idle.pop(u, None)
        else:
            waste = u in last and last[u][0] == f and last[u][1] > 0
            if waste and u in idle:
                n += 1
                first = first or (idle[u][0], u, f"{idle[u][1]}; no work to f={f}")
            if waste:
                idle.setdefault(u, (f, last[u][2]))
    if first:
        f, u, what = first
        w.fail("stuck", f // 30, "a builder left with no work while metal or energy is thrown away",
               f"f={f} u={u} `{what}`; {n} times in the game")


# the longest trip told for a goal in v1a209 (`[ANV-RAIDP] sent … t=374`): an army that guarded an empty front for longer had
# the time to take any of them and be back at it
GUARD_SECS = 374


def guards(text):
    """each stretch in which a player's army stood guard with no foe to meet (`[ANV-FORM] … defend … foes=0`) while our side's
    fighters outweighed theirs (`[HARNESS] stats army_m`, teams 0-3 against 4-7 in a 4v4):
    (first second, last second, player). Another order, a foe that comes, or a side no stronger ends it"""
    metal, sides = {}, {}
    for m in re.finditer(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=(\d+) [^\n]*? army_m=(\d+)", text):
        metal.setdefault(int(m.group(1)) // 1800, {})[int(m.group(2))] = float(m.group(3))
    for minute, by in metal.items():
        half = (max(by) + 1) / 2
        sides[minute] = sum(v if t < half else -v for t, v in by.items())
    open_, out = {}, []
    for m in re.finditer(r"\[ANV-FORM\] f=(\d+) (\w+) [^\n]*? foes=(-?\d+)[^\n]*? @t(\d+)", text):
        t, team = int(m.group(1)) // 30, int(m.group(4))
        if m.group(2) == "defend" and int(m.group(3)) <= 0 and sides.get(t // 60, 0) > 0:
            open_.setdefault(team, [t, t])[1] = t
        elif team in open_:
            out.append((*open_.pop(team), team))
    return sorted(out + [(*v, team) for team, v in open_.items()])


def guard(w, text):
    """`guard`: an army of ours stood guard over a front nobody came to for longer than an attack takes, while we were the
    stronger side. Owner, 2026-12-28: "So we don't have any complex offensive plans, just defensive and expensive.": in
    v1a209 two armies did so from 20:00 to 44:00, their attacks refused, while the lead was lost; no gate said a word"""
    hits = [h for h in guards(text) if h[1] - h[0] > GUARD_SECS]
    if hits:
        a, b, team = hits[0]
        w.fail("guard", a + GUARD_SECS, "an army stands guard where nobody comes while we are the stronger side",
               f"player {team} from {a // 60}:{a % 60:02d} to {b // 60}:{b % 60:02d}; {len(hits)} times in the game, "
               f"{sum(h[1] - h[0] for h in hits) // 60} minutes in all")


def no_targets(text):
    """each stretch in which a player had fighters free and buildings of theirs known, and not one of them on its list of
    goals (`[ANV-RAIDP] none: free=N … buildings=N … largest=none`): (first second, last second, player, most free). A look
    that names a goal, or sends a party, ends it"""
    open_, out = {}, []
    for m in re.finditer(r"\[ANV-RAIDP\] f=(\d+) (?:none: free=(\d+) towers=\d+ buildings=(\d+) ([^\n]*?)|sent [^\n]*?)@t(\d+)", text):
        t, team = int(m.group(1)) // 30, int(m.group(5))
        if m.group(2) and int(m.group(2)) and int(m.group(3)) and "largest=none" in m.group(4):
            was = open_.setdefault(team, [t, t, 0])
            was[1:] = t, max(was[2], int(m.group(2)))
        elif team in open_:
            a, b, free = open_.pop(team)
            out.append((a, b, team, free))
    return sorted(out + [(a, b, team, free) for team, (a, b, free) in open_.items()])


def aimless(w, text):
    """`aimless`: fighters free, their buildings known, and no goal among them two looks running. In v1a203,
    v1a204, v1a209 and v1a210 a player's own Juno struck every building of theirs off its list, for up to 11 minutes, unseen.
    No limit in seconds: every such stretch of v1a203-v1a210 was a Juno's, the other four games have none"""
    hits = [h for h in no_targets(text) if h[1] > h[0]]
    if hits:
        a, b, team, free = hits[0]
        w.fail("aimless", b, "fighters free and their buildings known, and none of them a goal",
               f"player {team} from {a // 60}:{a % 60:02d} to {b // 60}:{b % 60:02d}, up to {free} free; {len(hits)} times")


# what a building made only for its energy is called, its faction's three letters cut off
ENERGY_MAKERS = ("solar", "advsol", "win", "tide", "fus", "afus", "geo", "ageo")


def gluts(text):
    """each energy maker of ours that stood (`[ANV] built <kind> t= @tN`) and whose team threw energy away in the first whole
    game minute after it (`[HARNESS] stats e_excess`, counted up): (second it stood, team, kind, energy thrown that minute).
    The metal in it bought nothing then. A game that ends within that minute can't say, and is left out"""
    thrown = {(int(m.group(2)), int(m.group(1)) // 1800): float(m.group(3)) for m in re.finditer(
        r"\[HARNESS\] stats f=(\d+) dead=\w+ team=(\d+) [^\n]*? e_excess=([\d.]+)", text)}
    out = []
    for m in re.finditer(r"\[ANV\] built (\w+) t=(\d+)s @t(\d+)", text):
        kind, t, team = m.group(1), int(m.group(2)), int(m.group(3))
        a = -(-t // 60)
        if kind[3:] in ENERGY_MAKERS and (team, a) in thrown and (team, a + 1) in thrown:
            over = thrown[team, a + 1] - thrown[team, a]
            if over > 0:
                out.append((t, team, kind, over))
    return out


def glut(w, text):
    """`glut`: an energy maker built whose team threw energy away in its first whole minute (`gluts`). Owner, 2026-12-28:
    "and you start losing after minute 2": in v1a208 one player put up Solar Collectors for a shortage twelve minutes off
    and threw 34,880 energy away by 7:00, while no gate said a word (`spill` reads metal only)"""
    hits = gluts(text)
    if hits:
        t, team, kind, over = hits[0]
        w.fail("glut", t, "an energy maker built while energy is thrown away",
               f"{kind} of player {team}: {over:.0f} energy thrown in its first whole minute; {len(hits)} times in the game, "
               f"{sum(h[0] < 600 for h in hits)} by 10:00")


def against_gate(w, text):
    """`against`: an order given although its own forecast said it loses (`[ANV-DECIDE] ... carried out: X@x,z v=-N`, N at
    least one metal; `-0` is a loss under one metal, read as a tie). A decision that contradicts its own forecast is never
    right: what a builder should do then is the option its job list lacks (repair, guard, reclaim, pull back), and each
    failure names the job that went out in its place (owner, 2026-12-21: "can we add a gate against moronic decisions?",
    choosing "gate + fill job list"; his game against BARb hard_aggressive, runs/owner_1221: 385 orders carried out at a
    loss, 171 Energy Converters among them while their army was in the base)"""
    hits = [(int(m.group(1)), m.group(2), m.group(3), int(m.group(4)))
            for m in re.finditer(r"\[ANV-DECIDE\] f=(\d+) u=(\d+) carried out: (\S+) v=-(\d+)", text) if int(m.group(4)) >= 1]
    if hits:
        f, u, what, v = hits[0]
        kinds = {}
        for h in hits:
            k = h[2].split("@")[0]
            kinds[k] = kinds.get(k, 0) + 1
        top = ", ".join(f"{k} {n}" for k, n in sorted(kinds.items(), key=lambda x: -x[1])[:5])
        w.fail("against", f // 30, "an order given though its own forecast said it loses",
               f"f={f} u={u} `carried out: {what} v=-{v}`; {len(hits)} in the game ({top})")


def undone_gate(w, text):
    """`undone`: a decision undone by another within its own forecast's horizon. Read from the eat (`[ANV-EAT] f= kind
    #id ... h=H`): a kind eaten and ordered again (`[ANV-GO] ... kind@`) within the eat's own horizon H, and a kind
    ordered and then eaten within the order's pick horizon (`[ANV-PICK] f= u= H=`). The owner's game against BARb
    hard_aggressive (runs/owner_1221): the Advanced Aircraft Plant eaten at f=39333 (h=632 s) and ordered again on the
    same spot at f=41897 by the tier decision (owner, 2026-12-21: "you ate t2 air lab then you built it instantly again";
    the gate on his word, "yes, refuse"). `rebought` sets labs against the same-map winners; this one is any kind, the
    decision against itself"""
    eats = [(int(m.group(1)), m.group(2), float(m.group(3)))
            for m in re.finditer(r"\[ANV-EAT\] f=(\d+) (\S+) #\d+ [^\n]*?h=([\d.]+)", text)]
    if not eats:
        return
    gos = [(int(m.group(1)), m.group(2), m.group(3)) for m in re.finditer(r"\[ANV-GO\] f=(\d+) u=(\d+) ([a-z0-9_]+)@", text)]
    horizon = {}
    picked = []
    for m in re.finditer(r"\[ANV-(PICK|GO)\] f=(\d+) u=(\d+) (?:H=([\d.]+))?(?:([a-z0-9_]+)@)?", text):
        if m.group(1) == "PICK" and m.group(4):
            horizon[m.group(3)] = float(m.group(4))
        elif m.group(1) == "GO" and m.group(5):
            picked.append((int(m.group(2)), m.group(5), horizon.get(m.group(3))))
    hits = []
    for fe, kind, h in eats:
        again = [g for g in gos if g[2] == kind and fe < g[0] <= fe + h * 30]
        if again:
            hits.append((again[0][0], f"{kind} eaten at f={fe} (h={h:.0f} s) and ordered again at f={again[0][0]} by u={again[0][1]}"))
        built = [p for p in picked if p[1] == kind and p[2] is not None and p[0] < fe <= p[0] + p[2] * 30]
        if built:
            hits.append((fe, f"{kind} ordered at f={built[-1][0]} (H={built[-1][2]:.0f} s) and eaten at f={fe}"))
    if hits:
        hits.sort()
        f, what = hits[0]
        w.fail("undone", f // 30, "a decision undone by another within its own forecast's horizon",
               f"{what}; {len(hits)} in the game")


def passed_over(text):
    """A planned factory passed over again before the side had one: [(second, planned kind, reason)], from the second time on.
    Read from `[ANV-PLAN] f= u= replanned (why): other job X (planned <factory>@x,z)`, up to the first factory built"""
    fac = re.compile(r"(?:arm|cor|leg)(?:lab|vp|ap|hp|sy|fhp)$")
    first = next((int(m.group(2)) for m in re.finditer(r"\[ANV\] built (\w+) t=(\d+)s", text) if fac.match(m.group(1))), None)
    over = [(int(m.group(1)) // 30, m.group(3), m.group(2)) for m in re.finditer(
        r"\[ANV-PLAN\] f=(\d+) u=\d+ replanned \((.*)\): other job \S+ \(planned (\w+)@", text) if fac.match(m.group(3))]
    return [o for o in over if first is None or o[0] < first][1:]


def passed_over_gate(w, text):
    """`undone`, of the first factory: planned next and passed over for another job a second time. The owner's 4v4 of 2026-12-30
    ("i mean your brains is paralyzed"): every plan with a factory next was thrown away for the energy the factory itself needs, a
    player of ours had its first at 5:07"""
    # (a real game's log holds all our players, each line told by its `@t`)
    by = {}
    for l in text.split("\n"):
        if "[ANV-PLAN]" in l or "[ANV] built" in l:
            by.setdefault(l.rstrip().rpartition("@t")[2], []).append(l)
    over = max((passed_over("\n".join(ls)) for ls in by.values()), key=len, default=[])
    if over:
        s, kind, why = over[0]
        w.fail("undone", s, "the first factory planned next and passed over again", f"{kind} ({why}); {len(over) + 1} times before the first factory")


def redecided_gate(w, text):
    """`redecided`: one building at one place decided more than once, by any unit (`[ANV-DECIDE] ... carried out:` or
    `outvalued:` naming kind@x,z). A building is one decision of the side's one plan; builders are then given to it, they
    don't each decide it again (owner, 2026-12-21: "you are not allowed to make 50 decisions about a fucking lab"). The
    owner's game against BARb hard_aggressive (runs/owner_1221): one Advanced Solar Collector at (7280,336) decided 69
    times, 46 of 75 sites more than once, 310 extra decisions; memory blip_3: one Advanced Bot Lab decided 46 times by 11
    builders in 61 s, blip_1 one Bot Lab 98 times"""
    seen, extra, first = {}, 0, None
    for m in re.finditer(r"\[ANV-DECIDE\] f=(\d+) u=(\d+) (?:carried out|outvalued): ([a-z0-9_]+@-?[\d]+,-?[\d]+)", text):
        f, u, site = int(m.group(1)), m.group(2), m.group(3)
        if site in seen:
            extra += 1
            first = first or (f, f"{site} decided at f={seen[site][0]} by u={seen[site][1]}, again at f={f} by u={u}")
        else:
            seen[site] = (f, u)
    if first:
        f, what = first
        w.fail("redecided", f // 30, "one building at one place decided more than once",
               f"{what}; {extra} extra decisions over {len(seen)} sites")


def refused_again(text):
    """Every building the game refused at one place more than once: [(frame of the refusal after the first, kind, x, z,
    refusals there)], from `[ANV-ORDER] ... refused:` (`brain/mod.rs` `order_fate`: an order after it landed, twice)"""
    at = {}
    for m in re.finditer(r"\[ANV-ORDER\] f=(\d+) u=\d+ build (\S+) at \((-?\d+),(-?\d+)\) refused:", text):
        at.setdefault((m.group(2), m.group(3), m.group(4)), []).append(int(m.group(1)))
    return sorted((fs[1], *k, len(fs)) for k, fs in at.items() if len(fs) > 1)


def refused_gate(w, text):
    """`refused`: a building the game refused at a place, ordered there again and refused again, by any builder. The
    refusal is the game's rule about the place, so another builder is told no as well. As Cortex on Comet Catcher Remake
    (runs/cortape, 40 min) 341 of 843 build orders were written off, all of them upgrades of our own extractors, 276 a
    kind and place already written off by another builder (one Advanced Extractor 16 times); no gate named it"""
    again = refused_again(text)
    if again:
        f, kind, x, z, n = again[0]
        w.fail("refused", f // 30, "a building the game refused at a place was ordered there again",
               f"{kind} at ({x},{z}) refused {n} times; {sum(a[4] - 1 for a in again)} such orders at {len(again)} places")


def held_nothing(text):
    """The fighters a lab weighed at nothing against a raid on ground our Commander does not hold (`far=`), though they add
    force to the fight (`fight=` over 0): [(second, kind, far)], from `[ANV-FAC]`. Under 1% of what lies open is told as 0 by
    the rounding alone, so only `far` of 1,000 and more is asked. A kind with a weapon for aircraft alone (`antiair`) may rightly
    hold nothing against a raid on the ground (corcrash, v1a244 replayed at 12:01)"""
    out = []
    for l in text.split("\n"):
        m = re.search(r"\[ANV-FAC\] f=(\d+) .*? far=(-?\d+) ", l)
        if m and int(m.group(2)) >= 1000:
            out += [(int(m.group(1)) // 30, k, int(m.group(2))) for k, f, r in re.findall(
                r"(\w+)=-?[\d.]+\(n=\d+ [^()]*? fight=(-?\d+) raid=(-?\d+)", l) if int(f) > 0 and int(r) == 0 and k not in antiair()]
    return out


def held_nothing_gate(w, text):
    """`held0`: a fighter counted as holding nothing where a raid takes what lies open. v1a244 (4v4, lost 15:10): the Bot Lab's
    `corstorm fight=1133 raid=0` beside `far=6000` at 2:50, as only what outruns the raid was counted there, and Construction
    Bots made instead; 26 constructors and 9 fighters by 5:00. In v1a231 to v1a244 to 8:00 our fighters no faster than the
    raider killed 123 of theirs, the faster ones 67"""
    none = held_nothing(text)
    if none:
        s, kind, far = none[0]
        w.fail("held0", s, "a fighter counted as holding nothing where a raid takes what lies open",
               f"{kind} raid=0 of far={far}; {len(none)} fighters so weighed")


def no_numbers(text):
    """The prices told as NaN: [(second, which)]. `caught=NaN` is the log's word for a chase nobody asked about, no price"""
    out = []
    for l in text.split("\n"):
        if "NaN" in l:
            m, bad = re.search(r"\bf=(\d+)", l), re.findall(r"\b(\w+)=(?:\d+:)?-?NaN\b", l)
            if m:
                out += [(int(m.group(1)) // 30, b) for b in bad if b != "caught"]
    return out


def no_number_gate(w, text):
    """`nan`: a price that is no number. It loses every comparison without a word: v1a244 (4v4, lost 15:10) T1's Shipyard was
    priced at -27 at 1:12, its constructor `best=NaN` for one spot out of its reach (no end of walk over no end of life), the
    plan went on without a factory and 976 metal lay idle at 2:00"""
    bad = no_numbers(text)
    if bad:
        w.fail("nan", bad[0][0], "a price that is no number", f"{bad[0][1]}=NaN; {len(bad)} in the game")


# --- the army's gates: what it trades, kind by kind, what of theirs it leaves unanswered, and whether it fights at all ---
# Added on the owner's word of 2026-12-18 ("add as many new gates as needed"), after "your unit composition and micro are
# fucking garbage" and "lost like a completely inactive ai": no gate judged what the army does with its metal

DEEP = os.path.join(ROOT, "runs", "replays_deep.db")


def unit_rows(g00=None, rid=None):
    """Every finished unit of a game and every death, from the in-memory truth (`born`/`done`/`dead`), a real game's deep
    capture (`ours-<run>`) or a captured replay (`rid`): ({id: (team, def, done_f)}, [(f, team, id, def, killer_team,
    killer_def)]), or None when there is neither"""
    truth = os.path.join(g00, "truth.txt") if g00 else None
    if truth and os.path.isfile(truth):
        defs, done, dead = {}, {}, []
        for ln in open(truth, encoding="utf-8", errors="replace"):
            p = ln.split()
            if len(p) < 5:
                continue
            if p[0] == "born":
                defs[int(p[3])] = (int(p[2]), p[4])
            elif p[0] == "done":
                done.setdefault(int(p[3]), int(p[1]))
            elif p[0] == "dead" and len(p) > 9:
                dead.append((int(p[1]), int(p[2]), int(p[3]), p[4], int(p[7]) if p[7].lstrip("-").isdigit() else -1, p[9]))
        return {u: (t, d, done[u]) for u, (t, d) in defs.items() if u in done}, dead
    if not os.path.isfile(DEEP):
        return None
    rid = rid or "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00)))
    c = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
    rows = list(c.execute("select u, team, def, done_f, died_f, killer_team, killer_def from d_unit where replay_id=?", (rid,)))
    if not rows:
        return None
    units = {u: (t, d, df) for u, t, d, df, _, _, _ in rows if df is not None}
    dead = [(died, t, u, d, -1 if kt is None else kt, kd or "-") for u, t, d, df, died, kt, kd in rows if died is not None]
    return units, dead


_FACTS = {}


def facts():
    """{kind: (metal, armed, mobile, builds)} from the replays' unit facts (runs/replays_deep.db `unitdefs`)"""
    if not _FACTS and os.path.isfile(DEEP):
        c = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
        for n, m, armed, speed, static, bp in c.execute("select name, cost_m, armed, speed, static, buildpower from unitdefs"):
            _FACTS[n] = (m or 0.0, bool(armed), (speed or 0) > 0 and not static, (bp or 0) > 0)
    return _FACTS


_AIR = set()


def aircraft(kind):
    """a kind that flies (`unitdefs.air`)"""
    if not _AIR and os.path.isfile(DEEP):
        _AIR.update(n for n, in sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True).execute("select name from unitdefs where air=1"))
    return kind in _AIR


def fighter(kind):
    """an armed unit that walks, flies or sails and builds nothing: the army"""
    _, armed, mobile, builds = facts().get(kind, (0, False, False, False))
    return armed and mobile and not builds


def winner_games(mapname):
    """The same-map 1v1 winners with a deep capture (every captured 1v1 winner when the map has none): [(rid, team,
    minutes)]"""
    c = sqlite3.connect(f"file:{DB}?mode=ro", uri=True)
    have = {r for r, in sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True).execute("select replay_id from d_meta")}
    q = ("select r.id, t.team, r.minutes from replays r join teams t on t.replay_id=r.id "
         "where r.format='1v1' and t.won=1 and r.status='done'")
    games = [g for g in c.execute(q + " and r.map=?", (mapname,)) if g[0] in have]
    return games or [g for g in c.execute(q) if g[0] in have]


def ledger(units, dead, ours):
    """The metal events of a game, finished units only (as the winners' capture counts them), in frame order: (frame,
    what, kind, metal), `what` one of field (a unit of theirs finished), lost / killed (ours lost, theirs killed by ours;
    kind ours: the dead and the killer), theirs_killed / theirs_lost (by their kind: the killer, the dead)"""
    cost = {k: v[0] for k, v in facts().items()}
    ev = []
    for u, (t, d, df) in units.items():
        if t not in ours:
            ev.append((df, "field", d, cost.get(d, 0.0)))
    for f, t, u, d, kt, kd in dead:
        if u not in units:
            continue
        m = cost.get(d, 0.0)
        if t in ours:
            ev.append((f, "lost", d, m))
            if kt >= 0 and kt not in ours:
                ev.append((f, "theirs_killed", kd, m))
        elif kt in ours:
            ev.append((f, "killed", kd, m))
            ev.append((f, "theirs_lost", d, m))
    ev.sort(key=lambda e: e[0])
    return ev


def by_minute(ev):
    """`ledger`'s events summed to each minute's end: [{what: {kind: metal}}], index m holding minutes 0..m"""
    out, cur, i = [], {}, 0
    last = ev[-1][0] if ev else 0
    for m in range(last // 1800 + 1):
        while i < len(ev) and ev[i][0] < (m + 1) * 1800:
            _, what, kind, metal = ev[i]
            cur.setdefault(what, {})
            cur[what][kind] = cur[what].get(kind, 0.0) + metal
            i += 1
        out.append({k: dict(v) for k, v in cur.items()})
    return out


_WINNERS = {}


def winner_minutes(mapname):
    """Each same-map winner's `by_minute` ledger, the winner as `ours` (read once a map)"""
    if mapname not in _WINNERS:
        out = []
        for rid, team, _ in winner_games(mapname):
            got = unit_rows(rid=rid)
            if got:
                out.append((rid, by_minute(ledger(*got, {team}))))
        _WINNERS[mapname] = out
    return _WINNERS[mapname]


def tot(d, what):
    return sum(d.get(what, {}).values())


def army_gates(w, g00, mapname):
    """`trade`, `kind`, `paid`: the army's metal against what it killed and what killed it, beside the same-map winners"""
    ours = our_teams(g00) or [0]
    got = unit_rows(g00=g00)
    if not got or not facts():
        return
    mine = by_minute(ledger(*got, set(ours)))
    wins = winner_minutes(mapname)
    room = COMP_ROOM
    # trade: metal of theirs killed for each of ours lost, to a minute's end, under every winner's at that minute by more
    # than the room (the winners' lowest on Comet Catcher from 5:00: 0.6-0.8, 3 winners). Set only against winners that
    # had lost as much by then: one Rover lost for nothing at 4:00 is no trade (v1a68)
    for m, d in enumerate(mine):
        lost = tot(d, "lost")
        bars = [tot(wm[m], "killed") / tot(wm[m], "lost") for _, wm in wins
                if m < len(wm) and tot(wm[m], "lost") >= lost > 0]
        if lost <= 0 or not bars:
            continue
        r = tot(d, "killed") / lost
        if r < min(bars) * (1 - room):
            w.fail("trade", m * 60 + 60, "metal killed for metal lost under every same-map winner's",
                   f"{m + 1}:00 ours {r:.2f} ({tot(d, 'killed'):.0f} for {lost:.0f}); the winners' lowest {min(bars):.2f} "
                   f"of {len(bars)}, less {room:.0%}")
            break
    # kind: a fighting kind of ours that killed less for its own metal lost than every winner's fighting kind that had lost
    # as much by the same minute (none had: no evidence, no fault; one Rover lost scouting is none). The owner, 2026-12-18:
    # "your unit composition and micro are fucking garbage"
    for m, d in enumerate(mine):
        if "kind" in w.fails:
            break
        wk = [(l, wm[m].get("killed", {}).get(k, 0.0)) for _, wm in wins if m < len(wm)
              for k, l in wm[m].get("lost", {}).items() if fighter(k) and l > 0]
        for k, l in sorted(d.get("lost", {}).items(), key=lambda x: -x[1]):
            peers = [kk / ll for ll, kk in wk if ll >= l]
            if not fighter(k) or l <= 0 or not peers:
                continue
            got_k = d.get("killed", {}).get(k, 0.0)
            if got_k / l < min(peers) * (1 - room):
                w.fail("kind", m * 60 + 60, "a fighting kind killing less for its metal lost than every winner's",
                       f"{m + 1}:00 {k} killed {got_k:.0f} for {l:.0f} lost ({got_k / l:.2f}); every winner's kind that "
                       f"lost as much killed at least {min(peers):.2f}, less {room:.0%}")
                break
    # paid: a kind of theirs that killed more of ours, for the metal of it they fielded, than any kind of theirs earned
    # against a winner while none of it had died: what beats us answered with nothing (CLAUDE.md, *Large issues first*;
    # the owner, 2026-12-18: "dont drop anything you will fix the catapult losses")
    bar = 0.0
    for _, wm in wins:
        for d in wm:
            for k, f in d.get("field", {}).items():
                if f > 0 and d.get("theirs_lost", {}).get(k, 0.0) <= 0:
                    bar = max(bar, d.get("theirs_killed", {}).get(k, 0.0) / f)
    for m, d in enumerate(mine):
        if "paid" in w.fails or bar <= 0:
            break
        for k, f in d.get("field", {}).items():
            if f > 0 and d.get("theirs_lost", {}).get(k, 0.0) <= 0:
                e = d.get("theirs_killed", {}).get(k, 0.0) / f
                if e > bar * (1 + room):
                    w.fail("paid", m * 60 + 60, "a kind of theirs killing many times its metal, none of it killed",
                           f"{m + 1}:00 their {k} killed {d['theirs_killed'][k]:.0f} of ours for {f:.0f} fielded "
                           f"({e:.1f}x), none of it killed; the most a kind earned so against a winner {bar:.1f}x, more "
                           f"{room:.0%}")
                    break


_RAIDS = {}


def raid_cut(rows, t):
    """`raid_stop` rows read at frame `t`: (raiders come onto the half by then, met before they harmed, harmed and not
    yet met, seconds from entry to met of those met)"""
    n = before = free = 0
    lag = []
    for _, _, e, h, m, _, _ in rows:
        if e > t:
            continue
        n += 1
        h = h if h is not None and h <= t else None
        m = m if m is not None and m <= t else None
        if m is not None:
            lag.append((m - e) / 30)
            before += h is None or m <= h
        elif h is not None:
            free += 1
    return n, before, free, lag


def raids(w, g00, mapname):
    """`slow`, `raided`: raids on our half met before they harm, and raids that harm and are never met, against the
    same-map winners at the same minute (the owner, 2026-12-19: "add a gate around slow reaction and lack of reaction")"""
    if not os.path.isfile(DEEP):
        return
    d = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
    team = (our_teams(g00) or [0])[0]
    end = 10 ** 9
    if os.path.isfile(os.path.join(g00, "truth.txt")):
        mine = raid_stop.side_truth(d, g00, team, end)
    else:
        mine = raid_stop.side(d, "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00))), team, end)
    if not mine:
        return   # no capture, or a memory truth from before it named whom a shot hit: not judged
    if mapname not in _RAIDS:
        _RAIDS[mapname] = [(rid, mins, raid_stop.side(d, rid, t, end) or []) for rid, t, mins in winner_games(mapname)]
    wins = _RAIDS[mapname]
    last = max(max(x for x in (e, h, m) if x is not None) for _, _, e, h, m, _, _ in mine)
    room = COMP_ROOM
    for mm in range(1, last // 1800 + 2):
        t = mm * 1800
        n, before, free, lag = raid_cut(mine, t)
        if n <= 0:
            continue
        peers = [raid_cut(r, t) for _, mins, r in wins if (mins or 0) * 60 >= t / 30]
        peers = [p for p in peers if p[0] >= n]
        if not peers:
            continue
        med = sorted(lag)[len(lag) // 2] if lag else float("nan")
        bar = min(p[1] / p[0] for p in peers)
        if "slow" not in w.fails and before / n < bar * (1 - room):
            w.fail("slow", mm * 60, "raids met only after they harmed, under every same-map winner's",
                   f"{mm}:00 {before} of {n} raiders on our half met before they harmed ({before / n:.0%}; met in "
                   f"{med:.0f} s median); the winners' lowest {bar:.0%} of {len(peers)} with as many raiders, less {room:.0%}")
        top = max(p[2] / p[0] for p in peers)
        if "raided" not in w.fails and free / n > top * (1 + room) and free > 0:
            w.fail("raided", mm * 60, "raids that harmed us and were never met, over every same-map winner's",
                   f"{mm}:00 {free} of {n} raiders on our half harmed and not met ({free / n:.0%}); the winners' highest "
                   f"{top:.0%} of {len(peers)} with as many raiders, more {room:.0%}")
        if "slow" in w.fails and "raided" in w.fails:
            return


LAB = re.compile(r"^(arm|cor|leg)(lab|vp|ap|hp|fhp|avp|alab|aap|asy|sy|gant|shltx|amsub|plat|apt3|gantuw|shltxuw)$")
_EATEN = {}


def labs_eaten(g00=None, rid=None, team=0):
    """Our labs reclaimed by our own side: [(done frame, eaten frame, kind)], from a memory truth's `done` and
    `reclaimed` lines or the deep capture's killer team"""
    if rid is None:
        done, out = {}, []
        for ln in open(os.path.join(g00, "truth.txt"), encoding="utf-8", errors="replace"):
            p = ln.split()
            if len(p) >= 5 and p[0] == "done" and p[2] == str(team) and LAB.match(p[4]):
                done[p[3]] = int(p[1])
            elif len(p) >= 8 and p[0] == "reclaimed" and p[2] == str(team) and p[7] == str(team) and p[3] in done:
                out.append((done[p[3]], int(p[1]), p[4]))
        return out
    d = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
    # reclaimed, not shot: a kill with no weapon (v1a75's Vehicle Plant, killed by our Commander's D-gun at 7:05, is
    # not an eating)
    q = ("select done_f, died_f, def from d_unit where replay_id=? and team=? and killer_team=? and done_f is not null "
         "and died_f is not null and weapon is null")
    return [r for r in d.execute(q, (rid, team, team)) if LAB.match(r[2])]


def eaten(w, g00, mapname):
    """`eaten`: our own labs reclaimed by us, more of them by a minute than any same-map winner had, or one sooner after
    its finish than any winner's ever was (v1a74: 13 labs eaten, 5 within a minute of done, an Aircraft Plant 1 s after
    it was finished, while builders ordered the same labs again; the 17 captured 1v1 winners ate at most 2, the soonest
    63 s after done; owner, 2026-12-18: "add any new gates you think might be worth it")"""
    if not os.path.isfile(DEEP):
        return
    team = (our_teams(g00) or [0])[0]
    if os.path.isfile(os.path.join(g00, "truth.txt")):
        mine = labs_eaten(g00=g00, team=team)
    else:
        mine = labs_eaten(rid="ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00))), team=team)
    if not mine:
        return
    if mapname not in _EATEN:
        _EATEN[mapname] = [(mins, labs_eaten(rid=rid, team=t)) for rid, t, mins in winner_games(mapname)]
    wins = _EATEN[mapname]
    room = COMP_ROOM
    lives = [b - a for _, e in wins for a, b, _ in e]
    soon = min(lives) if lives else None
    for a, b, kind in sorted(mine, key=lambda x: x[1]):
        if soon is not None and b - a < soon * (1 - room):
            w.fail("eaten", b // 30, "a lab of ours reclaimed by us sooner after its finish than any same-map winner's",
                   f"{clock(b // 30)} {kind} eaten {(b - a) / 30:.0f} s after it was done; the winners' soonest "
                   f"{soon / 30:.0f} s, less {room:.0%}")
            return
        t = b
        n = sum(1 for x in mine if x[1] <= t)
        peers = [sum(1 for x in e if x[1] <= t) for mins, e in wins if (mins or 0) * 60 >= t / 30]
        if peers and n > max(peers) * (1 + room):
            w.fail("eaten", t // 30, "more of our labs reclaimed by us than any same-map winner's",
                   f"{clock(t // 30)} {n} labs eaten by our own side (the last a {kind}); the winners' most {max(peers)} "
                   f"of {len(peers)} lasting as long, more {room:.0%}")
            return


def labs_done(g00=None, rid=None, team=0):
    """Our labs finished: [(done frame, kind)], from a memory truth's `done` lines or the deep capture"""
    if rid is None:
        out = []
        for ln in open(os.path.join(g00, "truth.txt"), encoding="utf-8", errors="replace"):
            p = ln.split()
            if len(p) >= 5 and p[0] == "done" and p[2] == str(team) and LAB.match(p[4]):
                out.append((int(p[1]), p[4]))
        return out
    d = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
    q = "select done_f, def from d_unit where replay_id=? and team=? and done_f is not null"
    return [r for r in d.execute(q, (rid, team)) if LAB.match(r[1])]


def rebought(eat, done):
    """The eaten labs whose kind was finished again after: [(eaten frame, again frame, kind)]"""
    out = []
    for _, b, kind in eat:
        n = [f for f, k in done if k == kind and f > b]
        if n:
            out.append((b, min(n), kind))
    return out


_REBOUGHT = {}


def rebuy(w, g00, mapname):
    """`rebought`: a lab of ours eaten and its kind built again, more of them by a minute than any same-map winner had
    (owner, 2026-12-19: "stop eating labs you're gonna use!!!"; 48 of the 80 labs eaten in 8 memory games of 436c147 had
    their kind built again, 21 within two minutes: sims split_base_0..7 on the v1a76 tape)"""
    if not os.path.isfile(DEEP):
        return
    team = (our_teams(g00) or [0])[0]
    if os.path.isfile(os.path.join(g00, "truth.txt")):
        mine = rebought(labs_eaten(g00=g00, team=team), labs_done(g00=g00, team=team))
    else:
        rid = "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00)))
        mine = rebought(labs_eaten(rid=rid, team=team), labs_done(rid=rid, team=team))
    if not mine:
        return
    if mapname not in _REBOUGHT:
        _REBOUGHT[mapname] = [(mins, rebought(labs_eaten(rid=rid, team=t), labs_done(rid=rid, team=t)))
                              for rid, t, mins in winner_games(mapname)]
    wins = _REBOUGHT[mapname]
    room = COMP_ROOM
    for b, again, kind in sorted(mine, key=lambda x: x[1]):
        n = sum(1 for x in mine if x[1] <= again)
        peers = [sum(1 for x in e if x[1] <= again) for mins, e in wins if (mins or 0) * 60 >= again / 30]
        if peers and n > max(peers) * (1 + room):
            w.fail("rebought", again // 30, "a lab of ours eaten and its kind built again, more than any same-map winner's",
                   f"{clock(again // 30)} {kind} done again {(again - b) / 30:.0f} s after one was eaten; {n} so by then, "
                   f"the winners' most {max(peers)} of {len(peers)} lasting as long, more {room:.0%}")
            return


# the kinds whose site is a free choice: nothing on the map says where they go (an extractor's spot, a geothermal's vent, a
# radar's and a tower's reach do), so where they die is where we chose to put them
ANYWHERE = re.compile(r"^(?:arm|cor|leg)(?:solar|advsol|win|tide|fus|afus|ckfus|makr|mmkr|estor|mstor|uwadves|uwadvms)$")
_EXPOSED = {}


def free_sited(units, dead, ours):
    """Our buildings of `ANYWHERE`: ([frame finished], [(frame shot down by theirs, kind)]), finished ones only"""
    done = [df for t, d, df in units.values() if t in ours and df > 0 and ANYWHERE.match(d)]
    lost = [(f, d) for f, t, u, d, kt, _ in dead
            if t in ours and kt >= 0 and kt not in ours and u in units and units[u][2] > 0 and ANYWHERE.match(d)]
    return sorted(done), sorted(lost)


def exposed(w, g00, mapname):
    """`exposed`: the share of our free-sited buildings finished by a minute that theirs shot down by then, over every
    same-map winner's lasting as long, by more than 20%: a builder put them where it stood, not where they stand"""
    if not os.path.isfile(DEEP):
        return
    got = unit_rows(g00=g00)
    if not got:
        return
    done, lost = free_sited(*got, set(our_teams(g00) or [0]))
    if not lost:
        return
    if mapname not in _EXPOSED:
        _EXPOSED[mapname] = [(mins, free_sited(*rows, {t})) for rid, t, mins in winner_games(mapname)
                             for rows in [unit_rows(rid=rid)] if rows]

    def share(x, f):
        n = sum(1 for d in x[0] if d <= f)
        return sum(1 for d, _ in x[1] if d <= f) / n if n else 0.0
    for m in range(1, lost[-1][0] // 1800 + 2):
        f = m * 1800
        peers = [share(x, f) for mins, x in _EXPOSED[mapname] if (mins or 0) >= m]
        mine = share((done, lost), f)
        if peers and mine > max(peers) * (1 + COMP_ROOM):
            w.fail("exposed", m * 60, "buildings that can stand anywhere shot down, over every same-map winner's share",
                   f"{m}:00 {sum(1 for d, _ in lost if d <= f)} of {sum(1 for d in done if d <= f)} ({mine:.0%}; the last a "
                   f"{[k for d, k in lost if d <= f][-1]}); the winners' highest {max(peers):.0%} of {len(peers)} lasting as "
                   f"long, more {COMP_ROOM:.0%}")
            return


_REACH = {}


def reach(kind):
    """a kind's weapon reach (runs/replays_deep.db `unitdefs.range`): how far a fight of its can draw others in"""
    if not _REACH and os.path.isfile(DEEP):
        c = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
        _REACH.update({n: r or 0.0 for n, r in c.execute("select name, range from unitdefs")})
    return _REACH.get(kind, 0.0)


def lone_deaths(snaps, deaths, team):
    """The frames our army units died alone: outmatched in metal within the dying unit's own reach at its last second
    seen, while our whole army outweighed theirs. `snaps` {frame: [(team, id, kind, x, z)]} of the army each second,
    `deaths` [(frame, id)] of ours: [(frame, kind, ours metal there, theirs metal there)]"""
    cost = {k: v[0] for k, v in facts().items()}
    frames = sorted(snaps)
    out = []
    import bisect
    for f, u in sorted(deaths):
        i = bisect.bisect_right(frames, f) - 1
        if i < 0:
            continue
        snap = snaps[frames[i]]
        me = [p for p in snap if p[1] == u]
        if not me:
            continue
        _, _, kind, x, z = me[0]
        r2 = reach(kind) ** 2
        here = lambda own: sum(cost.get(k, 0.0) for t, v, k, a, b in snap
                               if (t == team) == own and (a - x) ** 2 + (b - z) ** 2 <= r2)
        whole = lambda own: sum(cost.get(k, 0.0) for t, v, k, a, b in snap if (t == team) == own)
        ours, theirs = here(True), here(False)
        if ours < theirs and whole(True) > whole(False):
            out.append((f, kind, ours, theirs))
    return out


def army_seen(g00=None, rid=None, team=0):
    """Every army unit's place each second and ours that died: a memory truth's `pos` and `dead` lines, or a deep
    capture's `d_pos` and `d_unit`"""
    snaps, deaths = {}, []
    if rid is None:
        for ln in open(os.path.join(g00, "truth.txt"), encoding="utf-8", errors="replace"):
            p = ln.split()
            if len(p) >= 7 and p[0] == "pos":
                snaps.setdefault(int(p[1]), []).append((int(p[2]), p[3], p[4], float(p[5]), float(p[6])))
            elif len(p) >= 5 and p[0] == "dead" and p[2] == str(team) and fighter(p[4]):
                deaths.append((int(p[1]), p[3]))
        return snaps, deaths
    d = sqlite3.connect(f"file:{DEEP}?mode=ro", uri=True)
    units = {u: (t, k) for u, t, k in d.execute("select u, team, def from d_unit where replay_id=?", (rid,)) if fighter(k)}
    for f, u, x, z in d.execute("select f, u, x, z from d_pos where replay_id=?", (rid,)):
        if u in units:
            snaps.setdefault(f, []).append((units[u][0], u, units[u][1], x, z))
    deaths = [(f, u) for u, f in d.execute("select u, died_f from d_unit where replay_id=? and team=? and died_f is not null",
                                           (rid, team)) if u in units]
    return snaps, deaths


_ALONE = {}


def alone(w, g00, mapname):
    """`alone`: our army units dying outmatched where they fought while our whole army outweighed theirs, more of them by
    a minute than any same-map winner's (owner, 2026-12-19: "in the engagements, every unit of yours walks on its own, no
    coherence - resulting in losses"). Counted by metal within the dying unit's own reach at its last second seen: the
    3 Comet Catcher winners lost 8% of their army deaths so (heads within 600, scratch measure), our memory games of
    4a6fdcd+scatter 0-32%, their last orders mostly a lone chase (`chase_unit`)"""
    if not os.path.isfile(DEEP):
        return
    team = (our_teams(g00) or [0])[0]
    if os.path.isfile(os.path.join(g00, "truth.txt")):
        mine = lone_deaths(*army_seen(g00=g00, team=team), team)
    else:
        rid = "ours-" + os.path.basename(os.path.dirname(os.path.abspath(g00)))
        mine = lone_deaths(*army_seen(rid=rid, team=team), team)
    if not mine:
        return
    if mapname not in _ALONE:
        _ALONE[mapname] = [(mins, lone_deaths(*army_seen(rid=rid, team=t), t)) for rid, t, mins in winner_games(mapname)]
    wins = _ALONE[mapname]
    room = COMP_ROOM
    for i, (f, kind, ours, theirs) in enumerate(mine):
        n = i + 1
        peers = [sum(1 for x in e if x[0] <= f) for mins, e in wins if (mins or 0) * 60 >= f / 30]
        if peers and n > max(peers) * (1 + room):
            w.fail("alone", f // 30, "army units dying outmatched where they fought while our army outweighed theirs, "
                   "more than any same-map winner's",
                   f"{clock(f // 30)} {kind} died with {ours:.0f} metal of ours within its reach against {theirs:.0f}; "
                   f"{n} so by then, the winners' most {max(peers)} of {len(peers)} lasting as long, more {room:.0%}")
            return


ARMIES = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=(\d+) .*?army_m=(\d+) .*?killed_m=(\d+)")


def still(w, text, mapname=MAP):
    """`still`: our army above theirs in metal at three minute marks running (two minutes, swing.py's) and not one metal of
    theirs killed meanwhile, while every same-map winner had killed more by then: an army that neither trades nor takes
    ground (the owner: "lost like a completely inactive ai", "you stayed in base as usual"; BARb lost while 50% ahead). At
    2:00-4:00 no winner had killed anything either (v1a64 would have failed then)"""
    wins = winner_minutes(mapname)
    at = {}
    for m in ARMIES.finditer(text):
        at.setdefault(int(m.group(1)), {})[int(m.group(2))] = (int(m.group(3)), int(m.group(4)))
    marks = sorted(f for f, v in at.items() if 0 in v and 1 in v)
    for a, b, c in zip(marks, marks[1:], marks[2:]):
        m = c // 1800 - 1
        ahead = [tot(wm[m], "killed") for _, wm in wins if 0 <= m < len(wm)]
        if all(at[x][0][0] > at[x][1][0] for x in (a, b, c)) and at[c][0][1] == at[a][0][1] and ahead and \
                min(ahead) > at[c][0][1]:
            w.fail("still", c // 30, "an army ahead of theirs two minutes, killing nothing",
                   f"{clock(a // 30)}-{clock(c // 30)} our army {at[a][0][0]}-{at[c][0][0]} metal against their "
                   f"{at[a][1][0]}-{at[c][1][0]}, metal killed stood at {at[c][0][1]}")
            return



# --- recurring: a fault the game shares with most of its peers ---
# The owner, 2026-12-18: "especially add gates on recurring issues". Over the 20 real games v1a52-v1a68 the decision gate
# found the same faults game after game, none of them refusing anything: a unit of theirs left alive while it went on
# killing ours, extractors lost while the army stood at home, attacks begun on a forecast of losing, making what went on
# dying (11 of 20 each), our own lab reclaimed (10 of 20)

FAULT_CACHE = os.path.join(ROOT, "runs", "fault_parts.json")
RECUR_ENV = "ANV_RECURRING"   # set while `recurring` judges a game: the decision gate runs these stop gates, not again


def fault_parts(path):
    """The decision gate's fault parts of a game (`decision_gate.faults`), each with its first evidence, kept in
    runs/fault_parts.json by the infolog's path and time (judging one takes ~7 s; one entry a game played)"""
    import json
    key = os.path.relpath(os.path.abspath(path), ROOT).replace("\\", "/")
    mt = os.path.getmtime(path)
    try:
        book = json.load(open(FAULT_CACHE, encoding="utf-8"))
    except (OSError, ValueError):
        book = {}
    got = book.get(key)
    if got and got.get("mtime") == mt:
        return got["parts"]
    import decision_gate
    os.environ[RECUR_ENV] = "1"
    try:
        parts = {}
        for x in decision_gate.faults(path):
            parts.setdefault(x["part"], f"{x['when']} {x['what'][:120]}")
    finally:
        os.environ.pop(RECUR_ENV, None)
    book[key] = {"mtime": mt, "parts": parts}
    tmp = FAULT_CACHE + ".tmp"
    json.dump(book, open(tmp, "w", encoding="utf-8"), indent=0, sort_keys=True)
    os.replace(tmp, FAULT_CACHE)
    return parts


PEERS = 10   # real games looked back over: a log setting of how far back "recurring" reaches, not a decision


def peers_of(path):
    """The games a game's faults are set against: a memory game's the other seeds of its batch (`<name>_<seed>`), a
    real game's the real games played before it (the last `PEERS`)"""
    run = os.path.dirname(os.path.dirname(os.path.abspath(path)))
    name, parent = os.path.basename(run), os.path.dirname(run)
    m = re.match(r"(.*_)(\d+)$", name)
    if m and os.path.basename(parent) == "sim":
        out = sorted(glob.glob(os.path.join(parent, m.group(1) + "*", "g00", "infolog.txt")))
        return [p for p in out if re.fullmatch(re.escape(m.group(1)) + r"\d+", os.path.basename(os.path.dirname(os.path.dirname(p))))
                and os.path.abspath(p) != os.path.abspath(path)]
    m = re.match(r"(.*?)(\d+)$", name)
    if not m:
        return []
    before = []
    for r in glob.glob(os.path.join(parent, m.group(1) + "*", "g00", "infolog.txt")):
        n = re.fullmatch(re.escape(m.group(1)) + r"(\d+)", os.path.basename(os.path.dirname(os.path.dirname(r))))
        if n and int(n.group(1)) < int(m.group(2)):
            before.append((int(n.group(1)), r))
    return [r for _, r in sorted(before)][-PEERS:]


def recurring(w, path):
    """`recurring`: a fault of the decision gate (not a stop gate itself) found in this game and in at least half of its
    peers (`peers_of`, at least 4 of them, as a version is judged on 4 games): a fault that comes back is a fault never
    fixed (the owner, 2026-12-18: "especially add gates on recurring issues"). Every such fault is named, the most
    widespread first"""
    if os.environ.get(RECUR_ENV):
        return
    peers = peers_of(path)
    if len(peers) < 4:
        return
    mine = fault_parts(path)
    seen = {}
    for p in peers:
        for part in fault_parts(p):
            seen[part] = seen.get(part, 0) + 1
    back = sorted(((seen.get(k, 0), k) for k in mine if k not in GATES and k != "recurring" and 2 * seen.get(k, 0) >= len(peers)),
                  reverse=True)
    if back:
        first = min(back, key=lambda x: mine[x[1]])
        w.fail("recurring", clock_secs(mine[first[1]]), f"{len(back)} faults also found in at least half of {len(peers)} peer games",
               "; ".join(f"{k} {n}/{len(peers)} ({mine[k][:90]})" for n, k in back))


def clock_secs(evidence):
    """seconds of the `m:ss` a fault's evidence starts with"""
    m = re.match(r"(\d+):(\d+)", evidence)
    return int(m.group(1)) * 60 + int(m.group(2)) if m else 0


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    run = sys.argv[1]
    path = run if os.path.isfile(run) else os.path.join(run, "g00", "infolog.txt")
    mapname = sys.argv[sys.argv.index("--map") + 1] if "--map" in sys.argv else map_of(os.path.dirname(path))
    fs = check(path, mapname)
    for x in fs:
        print(f"  STOP [{x['gate']:7}] {x['when']:>6}  {x['what']}: {x['evidence']}")
        for ln in x["compare"][0]:
            print("    " + ln)
    print("FAIL" if fs else "PASS")
    sys.exit(1 if fs else 0)


if __name__ == "__main__":
    main()
