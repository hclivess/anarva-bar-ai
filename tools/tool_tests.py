"""Tests of the analysis tools (run by gate.py beside `cargo test`): a tool's fixed failure stays fixed.

    python -I tools/tool_tests.py
"""
import contextlib
import io
import math
import os
import re
import sqlite3
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import score  # noqa: E402
import army_close  # noqa: E402
import com_close  # noqa: E402
import unseen_close  # noqa: E402
import expand_close  # noqa: E402
import attack  # noqa: E402
import decision_gate  # noqa: E402
import fight_close  # noqa: E402
import gates  # noqa: E402
import hold_check  # noqa: E402
import bomb_close  # noqa: E402
import help_close  # noqa: E402
import lab_close  # noqa: E402
import share_close  # noqa: E402
import stop_gates  # noqa: E402
import owner_warnings as ow  # noqa: E402


class Guard(unittest.TestCase):
    """the stop gate `guard`: an army standing guard where nobody comes while we are stronger (v1a209 T1, T3)"""

    @staticmethod
    def log(foes=0, theirs=30, order="defend"):
        """player 1's army ordered once a minute from 20:00 to 30:00, `foes` met at 25:00, our 40 fighters' metal to `theirs`"""
        rows = []
        for i in range(11):
            f = (20 + i) * 1800
            rows += [f"[HARNESS] stats f={f} dead=false team={t} units=5 army_m={m} static_m=0" for t, m in ((0, 40), (1, theirs))]
            rows.append(f"[ANV-FORM] f={f} {order if i == 5 else 'defend'} n=65 waiting=0 foes={foes if i == 5 else '-0'} rows=5 @t1")
        return "\n".join(rows) + "\n"

    def test_an_army_that_guards_nothing_is_told(self):
        self.assertEqual(stop_gates.guards(self.log()), [(1200, 1800, 1)])

    def test_one_that_meets_a_foe_attacks_or_is_weaker_is_not(self):
        for log in (self.log(foes=3), self.log(order="front")):
            self.assertEqual(stop_gates.guards(log), [(1200, 1440, 1), (1560, 1800, 1)])
        self.assertEqual(stop_gates.guards(self.log(theirs=50)), [])


class Aimless(unittest.TestCase):
    """the stop gate `aimless`: an empty list of goals beside known buildings (v1a210 T2's Juno)"""

    @staticmethod
    def look(second, buildings=160, largest="none", free=270):
        return (f"[ANV-RAIDP] f={second * 30} none: free={free} towers=4 buildings={buildings} extractors=9 on spots=0 lost at=0 "
                f"worth under loss=0 why: new=true; largest={largest} @t2\n")

    def test_an_empty_list_is_told(self):
        self.assertEqual(stop_gates.no_targets(self.look(1960) + self.look(2400, free=90)), [(1960, 2400, 2, 270)])

    def test_nothing_known_a_goal_named_or_sent_is_not(self):
        self.assertEqual(stop_gates.no_targets(self.look(60, buildings=0) + self.look(90, free=0)), [])
        for other in (self.look(2000, largest="12153 in 12 at (7608,7768)"), "[ANV-RAIDP] f=60000 sent n=9 of 9 to (1,2) @t2\n"):
            self.assertEqual(stop_gates.no_targets(self.look(1960) + other + self.look(2400)),
                             [(1960, 1960, 2, 270), (2400, 2400, 2, 270)])


class Glut(unittest.TestCase):
    """the stop gate `glut`: energy makers built while energy is thrown away (v1a208 T3)"""

    @staticmethod
    def log(*thrown):
        """a Solar Collector of player 3 stood at 3:10, and what the players had thrown away by each minute from 3:00"""
        rows = ["[ANV] built corsolar t=190s @t3", "[ANV] built corllt t=190s @t3"]
        for i, x in enumerate(thrown):
            rows += [f"[HARNESS] stats f={(3 + i) * 1800} dead=false team={t} units=5 e_excess={e} killed_n=0"
                     for t, e in ((3, x), (2, 5000 * i))]
        return "\n".join(rows) + "\n"

    def test_a_maker_beside_a_full_store_is_told(self):
        self.assertEqual(stop_gates.gluts(self.log(4752, 10553, 23457)), [(190, 3, "corsolar", 12904.0)])

    def test_a_maker_whose_energy_is_used_is_not(self):
        # thrown away before it stood, or by another player: not its fault. A game over within its minute can't say
        self.assertEqual(stop_gates.gluts(self.log(4752, 10553, 10553)), [])
        self.assertEqual(stop_gates.gluts(self.log(4752, 10553)), [])


class Attack(unittest.TestCase):
    """`attack.py`: the recorded board as the puppet sets it (`placement`'s rows: team def nth x z health facing)"""

    PLANT = (7, "armvp", 1, 300, 900, None, 1344, 2672)

    def test_a_lab_is_turned_as_recorded(self):
        # 18a2_7_d5: set facing south, the attacker's plant opened onto his own Solars and made no Blitz again
        turned = attack.facings([(4, 1344, 2672, 1)], [self.PLANT])
        self.assertEqual(attack.placement([self.PLANT], {}, 1200, turned), ["1 armvp 0 1344 2672 1.000 1", "births 1 armvp 1"])

    def test_only_its_own_order_turns_a_building(self):
        # one elsewhere, and one given on the same place after it was begun, are another building's
        self.assertEqual(attack.facings([(4, 1344, 2800, 1), (5000, 1344, 2672, 3)], [self.PLANT]), {})
        self.assertEqual(attack.facings([(4, 1344, 2672, 1), (5000, 1344, 2672, 3)], [self.PLANT]), {7: 1})

    def test_the_starting_commander_is_on_the_board(self):
        # done at frame 0, which read as "never finished": the attacker's Commander got no orders (18a2_7_d2)
        com = (1, "armcom", 1, 0, 0, None, 100, 200)
        self.assertIn("1 armcom 0 100 200 1.000 0", attack.placement([com], {}, 1200))

    def test_a_dead_or_unfinished_unit_is_not_set_as_standing(self):
        dead, rising = (2, "armpw", 1, 10, 60, 500, 5, 5), (3, "armmex", 1, 1000, None, None, 8, 8)
        self.assertEqual(attack.placement([dead, rising], {}, 1200), ["up 1 armmex 0 8 8", "births 1 armpw 1", "births 1 armmex 1"])


class Freeze(unittest.TestCase):
    """`attack.freezes`: a game our computing hung is said to be hung (tacnuke_a, 2026-12-22, ended with no result)"""

    def test_a_hang_is_told_with_its_frame(self):
        l = "[t=00:03:06.364139][f=0044771] Warning: [Watchdog] Hang detection triggered for Spring 2026.09.03 (Headless)."
        self.assertEqual(attack.freezes([l, l.replace("0044771", "0045586"), l]), {44771: 2, 45586: 1})

    def test_the_watchdog_being_set_is_no_hang(self):
        self.assertEqual(attack.freezes(["[t=00:00:00.047117] [WatchDog::Install] installed (hang-timeout: 30s)"]), {})


class Truth(unittest.TestCase):
    """`hold_check.from_truth` on a memory game's truth file"""

    # as sims mr_0-6 wrote them: `shot` and `hit` ended the tool at `float('armmex')`, `rate` at `int('6.40')`
    LINES = [
        "born 30 0 1009 armmex 1976 1272 1000", "done 90 0 1009 armmex 1976 1272",
        "shot 95 1 1200 corak 1009 armmex 10.0 1 2 3", "hit 96 0 1009 armmex 12.0",
        "rate 120 0 6.40 3.10 3.00 30.0 25.0 25.0",
        "dead 150 0 1009 armmex 1976 1272 1 1200 corak",
    ]

    def read(self, lines):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "truth.txt")
            with open(p, "w", encoding="utf-8") as f:
                f.write("\n".join(lines) + "\n")
            return hold_check.from_truth(p, 0, {})

    def test_other_lines_do_not_end_it(self):
        units, end, _ = self.read(self.LINES)
        self.assertEqual(units, [(1009, "armmex", 1976.0, 1272.0, 30, 150, 1, 90)])
        self.assertEqual(end, 150)

    def test_a_life_is_still_read(self):
        """the opposite case: skipping lines must not lose a unit's own"""
        units, _, _ = self.read(self.LINES[:2])
        self.assertEqual(units, [(1009, "armmex", 1976.0, 1272.0, 30, None, None, 90)])


class WorldStandsAlone(unittest.TestCase):
    """The world files `mem_of.py` lays over a real game's own Brain read nothing of the Brain's `crate::defs` but
    `Def` and its table `Defs`, which every version has: v1a88's memory games did not build (`defs::Closed` not found) and the diverge gate compared nothing"""

    @staticmethod
    def leans(text):
        return re.findall(r"^(?!\s*//).*crate::defs::(?!Defs?\b).*", text, re.M)

    def test_no_world_file_reads_the_brains_defs(self):
        import mem_of
        for f in mem_of.WORLD:
            with open(os.path.join(mem_of.ROOT, f), encoding="utf-8") as h:
                self.assertEqual(self.leans(h.read()), [], f)

    def test_a_reader_is_told_and_a_comment_is_not(self):
        self.assertEqual(len(self.leans("    shut: Option<crate::defs::Shut>,\n")), 1)
        self.assertEqual(self.leans("fn f(d: &crate::defs::Def) {}\n"), [])
        self.assertEqual(self.leans("    /// as `crate::defs::Shut`\n    shut: Option<Shut>,\n"), [])


class AirRaid(unittest.TestCase):
    """The air raid scenario (owner, 2027-01-02: "a third scenario: 250 fighters + 60 bomber runs"): its seat is on their side with no AI of its own, and
    its report tells each run's planes, what shot them down and our metal lost. The opposite: a game without `--air` has no such seat"""
    def test_the_seat_and_the_report(self):
        import argparse
        import scenarios
        import run_match
        a = argparse.Namespace(air="250,60,20,30,120", nukes="", snipers="", hills="", ridge="", n0=4, n1=4, side1="Cortex")
        self.assertIn("[team8]\n{\nallyteam=1;", run_match.air_seat(a))
        self.assertIn("AirBombers = 60\n", run_match.air_settings(a))
        self.assertIn("AirBomber = corhurc\n", run_match.air_settings(a))
        self.assertEqual(run_match.air_seat(argparse.Namespace(air="", nukes="", snipers="", hills="", ridge="", n0=4, n1=4, side1="Cortex")), "")
        n = argparse.Namespace(air="", nukes="8,20,30,30", snipers="", hills="", ridge="", n0=4, n1=4, side1="Legion")
        self.assertIn("[team8]", run_match.air_seat(n))
        self.assertIn("AirSilos = 8\n", run_match.air_settings(n))
        self.assertIn("AirSilo = legsilo\n", run_match.air_settings(n))
        n = argparse.Namespace(air="", nukes="", snipers="20,15,180", hills="", ridge="", n0=4, n1=4, side1="Cortex")
        self.assertEqual(run_match.air_settings(n), "AirSnipers = 20\nAirFrom = 15\nAirEvery = 180\nAirSeat = 8\n")
        with tempfile.TemporaryDirectory() as d:
            log = os.path.join(d, "infolog.txt")
            with open(log, "w") as f:
                f.write("[x] [AIR] run=1 f=54090 fighters=250 bombers=60 first=armafus at=1,2\n[x] [AIR] lost f=54300 kind=corhurc by=armmercury run=1\n"
                        "[x] [AIR] hit f=54310 kind=armafus m=9700 by=corhurc run=1\n[x] [AIR] over f=57600 fighters=200 bombers=0\n")
            got = scenarios.air_report(log)
        self.assertIn("run 1 at 30:03: 250 fighters, 60 bombers at armafus | shot down corhurc 1 (by armmercury 1) | we lost 9700 metal: armafus 1", got)
        self.assertIn("no bomber left at 32:00", got)
        # its widget loads in every game, also where one before it listed it (runs/air1 played to 23:00 with no plane)
        with tempfile.TemporaryDirectory() as d:
            run_match.seed_widgets(d)
            with open(os.path.join(d, "LuaUI", "Config", "BYAR.lua"), encoding="utf-8") as f:
                self.assertEqual([l.strip() for l in f if "Air Raid" in l], ['["Air Raid"] = 2,'])
        with tempfile.TemporaryDirectory() as d:
            log = os.path.join(d, "infolog.txt")
            with open(log, "w") as f:
                f.write("[x] [AIR] salvo=1 f=54120 silos=8 loaded=80 guards=3 stock=15 aims=armafus@1,2:9000\n[x] [AIR] hit f=54500 kind=armafus m=9700 by=corsilo run=1\n"
                        "[x] [AIR] over f=63120 silos=8 loaded=0 guards=1 stock=0\n")
            got = scenarios.air_report(log)
        self.assertIn("salvo 1 at 30:04: 8 silos, 80 missiles v our 3 anti-nukes, 15 missiles | silos destroyed 0 | we lost 9700 metal: armafus 1", got)
        self.assertIn("their last missile fired by 35:04, 8 silos stand", got)
        with tempfile.TemporaryDirectory() as d:
            log = os.path.join(d, "infolog.txt")
            with open(log, "w") as f:
                f.write("[x] [AIR] party=1 f=27000 snipers=20 new=20\n[x] [AIR] hit f=27900 kind=corthud m=140 by=armsnipe run=1\n[x] [AIR] lost f=28000 kind=armsnipe by=corak run=1\n")
            got = scenarios.air_report(log)
        self.assertIn("party 1 at 15:00: 20 Sharpshooters | we killed 1 (by corak 1) | we lost 140 metal: corthud 1", got)

    def test_hills(self):
        import argparse
        import run_match
        import scenarios
        a = argparse.Namespace(air="", nukes="", snipers="", hills="6,3,20,180", ridge="", n0=4, n1=4, side1="Cortex")
        self.assertIn("[team8]", run_match.air_seat(a))
        self.assertEqual(run_match.air_settings(a), "AirHeld = hills\nAirGuns = armfboy:6,armvang:3\nAirFrom = 20\nAirEvery = 180\nAirSeat = 8\n")
        a.hills, a.ridge = "", "4,4,3,2,2,1,20,180"
        self.assertIn("AirHeld = ridge\nAirGuns = corhrk:4,armmerl:4,corvroc:3,corcat:2,cortron:2,armemp:1\n", run_match.air_settings(a))
        with tempfile.TemporaryDirectory() as d:
            log = os.path.join(d, "infolog.txt")
            with open(log, "w") as f:
                f.write("[x] [AIR] hills=1 f=36000 up=armfboy:0,armvang:0 new=9 at=armvang@1,2+90\n[x] [AIR] hit f=36900 kind=armfus m=3350 by=armvang run=1\n"
                        "[x] [AIR] lost f=37000 kind=armfboy by=corhurc run=1\n")
            got = scenarios.air_report(log)
        self.assertIn("hills 1 at 20:00: 9 guns new, still up armfboy 0, armvang 0 | we killed armfboy 1 (by corhurc 1) | we lost 3350 metal: armfus 1", got)


class TapeWrappers(unittest.TestCase):
    """Every engine question the core asks is wired in the replay's table (`tools/gen_tape.py` run after the change).
    `WeaponDef_getHighTrajectory` was asked and not wired: every replay and all 8 memory games of a version ended at their
    first weapon (2026-12-22, `play_nx`, `decide_f0`)"""

    @staticmethod
    def missing(sources, table):
        asked = set()
        for s in sources:
            asked |= set(re.findall(r"cb!\(\s*[\w.]+\s*,\s*([A-Za-z]\w+)", s))
        return sorted(asked - set(re.findall(r"c\.(\w+) = Some", table)))

    def test_every_question_is_wired(self):
        src = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "core-rs", "src")
        files = [os.path.join(d, f) for d, _, fs in os.walk(src) for f in fs if f.endswith(".rs") and f != "tape_gen.rs"]
        texts = [open(f, encoding="utf-8").read() for f in files]
        # `install` alone: the core's own table, `install_all` is a hosted AI's
        gen = open(os.path.join(src, "tape_gen.rs"), encoding="utf-8").read()
        table = gen[gen.index("pub fn install("):]
        end = table.find("\n}", 1)
        # the orders, the log and a file's text are wrapped by hand (`tape.rs` `table_with`, `gen_tape.py`); `Name` is the
        # macro's own example. The file's text came with the units' names in chat (8e3d50e) and failed here though wired
        by_hand = re.findall(r"c\.(\w+) = Some\(w_(?:command|log|file_content)\)", open(os.path.join(src, "tape.rs"), encoding="utf-8").read())
        self.assertEqual(sorted(by_hand), ["Engine_handleCommand", "File_getContent", "Log_log"])
        self.assertEqual([n for n in self.missing(texts, table[:end]) if n not in by_hand + ["Name"]], [])

    def test_a_missing_one_is_told(self):
        self.assertEqual(self.missing(["cb!(g, Unit_getPos, u) + cb!(g, Unit_getDef, u)"], "c.Unit_getPos = Some(w)"), ["Unit_getDef"])
        # one that begins small too: no Legion game could be replayed (v1a274, every team), and this passed it
        self.assertEqual(self.missing(["cb!(g, getWeaponDefByName, c.as_ptr())"], ""), ["getWeaponDefByName"])


class Lean(unittest.TestCase):
    """`lean` tells a part called 390 times a game minute (owner, 2026-12-22: "you are not allowed to call anything 390
    times a minute, your gates should tell you that"): at 2,160 it passed the front asked 440 times"""

    @staticmethod
    def told(jobs):
        class Fails(list):
            def fail(self, *a):
                self.append(a)
        w = Fails()
        stop_gates.lean(w, "[ANV-TIME] f=54000 jobs ms/calls: " + jobs + "\n")
        return [x[0] for x in w]

    def test_390_is_told(self):
        self.assertEqual(self.told("raid.front=3109/390 plans=40/122"), ["lean"])

    def test_fewer_is_not(self):
        """the opposite case: many parts, each under the limit"""
        self.assertEqual(self.told("raid.front=3109/389 plans=40/122"), [])


class NoAntiAir(unittest.TestCase):
    """`noaa` names a team bombed past two towers' price with no anti-air (v1a188), and no team that had any"""

    @staticmethod
    def told(rows):
        class Fails(list):
            def fail(self, *a):
                self.append((a[0], a[1]))
        w = Fails()
        stop_gates.noaa(w, "".join(f"[ANV] {what} {kind} t={t}s {by} f={t * 30} @t{team}\n" for what, kind, t, by, team in rows))
        return list(w)

    BOMBED = [("lost", "armmex", 200 + 10 * i, "by=corshad at=(1,1)", 0) for i in range(4)]

    def test_a_team_bombed_without_any_is_named(self):
        # an extractor is 50 metal, the cheapest tower 80: the fourth passes 160
        self.assertEqual(self.told(self.BOMBED), [("noaa", 230)])
        # an ally's tower covers nothing here
        self.assertEqual(self.told([("built", "armrl", 100, "", 1)] + self.BOMBED), [("noaa", 230)])

    def test_a_team_that_has_some_or_lost_little_is_not(self):
        for own in ("armrl", "armfig", "armyork"):
            self.assertEqual(self.told([("built", own, 205, "", 0)] + self.BOMBED), [])
        self.assertEqual(self.told(self.BOMBED[:3]), [])
        # tanks are no aircraft, and a Sentry is no anti-air
        self.assertEqual(self.told([("lost", "armmex", 200 + i, "by=corgator", 0) for i in range(9)]), [])
        self.assertEqual(self.told([("built", "armllt", 100, "", 0)] + self.BOMBED), [("noaa", 230)])

    def test_it_is_on_the_list(self):
        self.assertIn("noaa", stop_gates.GATES)


class Overpaid(unittest.TestCase):
    """`overpaid` names a constructor told to be worth more than its jobs (v1a216 f=7275), and none that is worth them"""

    @staticmethod
    def told(face, best):
        class Fails(list):
            def fail(self, *a):
                self.append((a[0], a[1]))
        w = Fails()
        stop_gates.overpaid(w, f"[ANV-FAC] f=7275 next armcv constructor v=9.0 face={face} pM=1.00 [inc=30.1] "
                               f"armcv=38.030[best={best} jobs=58 frees=191/775 life=inf cost=173 spot=-] armflash=5.1(n=1 cost=119) @t0\n")
        return list(w)

    def test_one_paid_beyond_its_jobs_is_named(self):
        self.assertEqual(self.told(38.030, 2880), [("overpaid", 242)])

    def test_one_worth_its_jobs_is_not(self):
        self.assertEqual(self.told(16.647, 2880), [])
        self.assertIn("overpaid", stop_gates.GATES)


class ShortSight(unittest.TestCase):
    """`shortsight` names a look-ahead cut by a wreck's metal (v1a186 f=13500-14250), and not one an extractor moved"""

    @staticmethod
    def told(rows):
        class Fails(list):
            def fail(self, *a):
                self.append(a[0])
        w = Fails()
        stop_gates.shortsight(w, "".join(f"[ANV-SIM] f={f} m=1.0/1050 flows=0.0:1 h={h} x=1\n" for f, h in rows))
        return list(w)

    def test_a_reclaim_read_as_income_is_named(self):
        self.assertEqual(self.told([(13680, 501), (13980, 79), (14115, 114), (14250, 501)]), ["shortsight"])

    def test_an_extractor_that_stands_is_not(self):
        self.assertEqual(self.told([(420, 1625), (495, 801), (765, 858), (2295, 1053)]), [])

    def test_each_teams_plan_is_read_by_itself(self):
        # v1a188: four plans with looks of their own, none of which falls; and one team's fall among them is still told
        def told(rows):
            class Fails(list):
                def fail(self, *a):
                    self.append(a[0])
            w = Fails()
            stop_gates.shortsight(w, "".join(f"[ANV-SIM] f={f} m=1.0/1050 h={h} turbines=yes | far m60=0 @t{t}\n" for f, h, t in rows))
            return list(w)
        steady = [(f, h, t) for f in range(300, 3000, 300) for t, h in ((0, 635), (2, 1001), (3, 1994))]
        self.assertEqual(told(steady), [])
        self.assertEqual(told(sorted(steady + [(300, 501, 1), (600, 79, 1), (900, 501, 1)])), ["shortsight"])

    def test_it_is_among_the_gates(self):
        self.assertIn("shortsight", stop_gates.GATES)


class Silent(unittest.TestCase):
    """`silent`: attacks not weighed for three minutes are told (v1a227: none from 2:35 to 17:05), a gap of two is not"""

    def told(self, *frames):
        """the gates failed by a log with an attack weighed at each frame"""
        class Fails(list):
            def fail(self, *a):
                self.append(a[0])
        w = Fails()
        stop_gates.silent(w, "".join(f"[ANV-RAIDP] f={f} none\n" for f in frames))
        return list(w)

    def test_a_long_silence_is_told(self):
        self.assertEqual(self.told(4650, 30750), ["silent"])

    def test_a_short_one_and_the_end_are_not(self):
        self.assertEqual(self.told(2880, 6750, 9000), [])
        self.assertIn("silent", stop_gates.GATES)


class Asking(unittest.TestCase):
    """`asking` and `calls_gate` refuse questions in more than one frame of any 30 (owner, 2026-12-24: "did you already make
    it illegal to send questions every frame??? do that now,1 per 30 max gate")"""

    BAD = "[ANV-ASKING] f=1800 frames=120 early=60 questions=900 by=sum.line@tower:600,engine@w.own:300\n"
    GOOD = "[ANV-ASKING] f=1800 frames=60 early=0 questions=0 by=-\n"

    @staticmethod
    def told(text):
        import calls_gate
        class Fails(list):
            def fail(self, *a):
                self.append(a[0])
        w = Fails()
        stop_gates.asking(w, text)
        with contextlib.redirect_stdout(io.StringIO()):
            return list(w), calls_gate.judge_asking(text, "x")

    def test_early_frames_are_refused(self):
        self.assertEqual(self.told(self.GOOD + self.BAD), (["asking"], False))

    def test_one_frame_in_thirty_passes(self):
        self.assertEqual(self.told(self.GOOD), ([], True))

    def test_a_replay_without_the_count_fails(self):
        self.assertEqual(self.told("[ANV-TIME] f=1800 jobs ms/calls: plans=1/1\n"), ([], False))

    def test_the_gate_is_listed(self):
        self.assertIn("asking", stop_gates.GATES)


class Dud(unittest.TestCase):
    """`dud` refuses a game whose Junos fired and never killed (owner, 2026-12-24: "youve never used juno")"""

    SHOT = "[ANV-PULSE] f=67567 #523 fires at (7024,4512) worth=10733 shot=207 r=700 known=10\n"

    @staticmethod
    def told(text):
        class Fails(list):
            def fail(self, *a):
                self.append(a[0])
        w = Fails()
        stop_gates.dud(w, text)
        return list(w)

    def stats(self, f, n):
        return f"[HARNESS] stats f={f} dead=false team=0 units=9 juno_n={n} nuke_out=0\n"

    def test_shots_that_never_kill_are_refused(self):
        self.assertEqual(self.told(self.SHOT + self.stats(72000, 0)), ["dud"])

    def test_a_kill_a_shot_in_flight_and_no_count_pass(self):
        self.assertEqual(self.told(self.SHOT + self.stats(72000, 2)), [])
        self.assertEqual(self.told(self.SHOT + self.stats(67800, 0)), [])
        self.assertEqual(self.told(self.SHOT), [])

    def test_the_gate_is_listed(self):
        self.assertIn("dud", stop_gates.GATES)


class Marched(unittest.TestCase):
    """`marched` judges the goals' parties: the army body's strike, all it read before, is gone since 2026-12-28, and the
    gate would have passed every game with nothing to read"""

    @staticmethod
    def told(worth, loss, took, lost):
        """The gates that fire on one goal closed with these figures"""
        class Fails(list):
            def fail(self, *a):
                self.append(a[0])
        w = Fails()
        stop_gates.marched(w, f"[ANV-RAIDB] f=9697 party of 5 weighed worth={worth} loss={loss} spot=known: "
                              f"took={took} lost={lost}; all so far worth=1 took=2 loss=3 lost=4 @t0\n")
        return list(w)

    def test_a_goal_told_to_pay_that_lost_more_is_refused(self):
        self.assertEqual(self.told(900, 100, 50, 800), ["marched"])

    def test_a_goal_that_paid_or_lost_what_it_said_passes(self):
        self.assertEqual(self.told(900, 100, 850, 800), [])
        self.assertEqual(self.told(900, 100, 0, 90), [])


class Doors(unittest.TestCase):
    """The questions many parts ask are counted at their one door, so the gates see them: `raid_home` had no count, and
    892,130 of them in 11 minutes stood behind a part told as 390 calls a minute (v1a80 replayed; owner, 2026-12-22:
    "completely unacceptable and your gates should tell you taht")"""

    DOORS = {"raid_len": "ask.home", "foe_reach": "ask.reach", "their_builder_reach": "ask.reach", "ours_in": "ask.ours",
             "our_guard_reach": "ask.ours", "walk_len_by": "ask.walk", "nearest_to": "ask.flood", "nearest_secs": "ask.near"}

    @staticmethod
    def uncounted(src, doors):
        """the doors whose first statement does not count them"""
        return [n for n, c in doors.items()
                if not re.search(r"fn " + n + r"\([^{]*\{\s*self\.tally\(\"" + re.escape(c) + r"\"\);", src)]

    def test_every_door_counts(self):
        b = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "core-rs", "src", "brain")
        src = "".join(open(os.path.join(b, *f), encoding="utf-8").read() for f in (("est", "walk.rs"), ("est", "arrive.rs"), ("econ.rs",)))
        self.assertEqual(self.uncounted(src, self.DOORS), [])

    def test_an_uncounted_one_is_told(self):
        self.assertEqual(self.uncounted("fn raid_home(&self) -> f32 {\n    0.0\n}", {"raid_home": "ask.home"}), ["raid_home"])

    def test_the_gate_tells_the_count(self):
        """its count on the log line fails `lean` like any part's"""
        self.assertEqual(Lean.told("ask.home=0/81103 raid.front=3109/10"), ["lean"])


class PushMain(unittest.TestCase):
    """`push_main` sends out only a commit that is what was tested: 70cba3a..66cf951 went to main without a line that
    stood uncommitted in the tested tree, and did not compile (2026-12-24)"""

    def test_a_tree_that_is_not_the_commit_is_refused_uncompiled(self):
        import push_main
        self.assertEqual(push_main.why_not([" M core-rs/src/brain/econ.rs", "?? ab_crate/"], lambda: self.fail("compiled")),
                         "not committed: core-rs/src/brain/econ.rs")

    def test_a_commit_that_does_not_compile_is_refused(self):
        import push_main
        self.assertEqual(push_main.why_not([], lambda: False), "the commit does not compile")

    def test_a_clean_commit_goes_out_whatever_lies_untracked(self):
        import push_main
        self.assertIsNone(push_main.why_not(["?? ab_crate/"], lambda: True))


class Askers(unittest.TestCase):
    """Every question names who asked it (owner, 2026-12-26, of v1a164's page: "nobody named????? most requests and we dont
    know who??????")"""

    def test_a_question_nobody_asked_fails(self):
        import calls_gate
        quiet = "[ANV-ASKING] f=1800 frames=60 early=0 questions=9 by=ask.walk@%s:9\n"
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertFalse(calls_gate.judge_asking(quiet % "-", "x"))
            self.assertFalse(calls_gate.judge_asking(quiet % "tower" + "[ANV-TIME] f=9 jobs ms/calls: walk_field@-=14/2\n", "x"))
            self.assertTrue(calls_gate.judge_asking(quiet % "brain/army.rs#4109", "x"))

    def test_a_line_is_told_with_its_function(self):
        import live
        code = "pub fn hunt(&self) {\n    let a = 1;\n}\n\n    fn raid<'a>(x: i32) {\n        ask();\n    }\n"
        self.assertEqual([live.fn_at(code, n) for n in (2, 6)], ["hunt", "raid"])
        # a timed part keeps its name
        self.assertEqual(live.code_line("no_such_run", "tower.loop"), "tower.loop")


class Calls(unittest.TestCase):
    """`calls_gate` names the worst question and runs before the game in memory: 4,985,417 walks in a minute were told by no
    gate (owner, 2026-12-22: "a gate should catch this, absolutely unacceptable")"""

    LOG = ("[ANV-TIME] f=1800 jobs ms/calls: plans=40/391 ask.walk=0/389\n"
           "[ANV-TIME] f=3600 jobs ms/calls: plans=40/10 ask.walk=0/4985417\n")

    def test_the_worst_is_told_first(self):
        import calls_gate
        got = calls_gate.over(calls_gate.read(self.LOG))
        self.assertEqual([(x[4], x[0], x[2]) for x in got], [("ask.walk", 4985417, 1), ("plans", 391, 1)])

    def test_under_the_limit_passes(self):
        import calls_gate
        self.assertEqual(calls_gate.over(calls_gate.read("f=1800 jobs ms/calls: plans=40/389 ask.walk=0/389\n")), [])

    def test_all_questions_together_have_their_limit(self):
        """v1a94 and v1a80, 2026-12-24: the doors together, a door's shares by who asked not counted twice"""
        import calls_gate
        of = lambda walk, near: calls_gate.doors(calls_gate.read(
            f"f=1800 jobs ms/calls: ask.walk=0/{walk} ask.walk@tower=0/{walk} ask.near=0/{near} plans=9/99999\n"))
        self.assertEqual(of(30000, 5001), (35001, 1800, 1))
        self.assertEqual(of(30000, 5000), (35000, 1800, 0))

    def test_every_count_of_the_core_is_in_the_total(self):
        """A kept plan's walks read as `plan.leg` were in no total: v1a80 read 232,646 with 12,365 more beside it
        (2026-12-24). Whatever `Brain::tally` counts is in it, by any name"""
        import calls_gate
        names, unread = calls_gate.counts()
        self.assertIn("ask.walk", names)
        self.assertEqual(unread, [], "a count whose name the gate can't read is in no total")
        for k in names:
            self.assertEqual(calls_gate.doors(calls_gate.read(f"f=1800 jobs ms/calls: {k}=0/35001 {k}@tower=0/35001\n")),
                             (35001, 1800, 1), k)

    def test_a_new_count_is_found_and_timed_work_is_not_one(self):
        import calls_gate
        src = 'fn tally(&self, name: &str) {} self.tally("plan.leg"); self.time_part("plans", t); // self.tally("old")\n self.tally(by);'
        self.assertEqual(calls_gate.tallied(src), ({"plan.leg"}, ["by"]))
        self.assertEqual(calls_gate.doors(calls_gate.read("f=1800 jobs ms/calls: plans=9/99999\n")), (0, 1800, 0))

    def test_a_losing_late_game_is_judged_too(self):
        """v1a80 alone hid the hunt's 38,564 walks a minute at v1a94's 38:00"""
        import calls_gate
        self.assertIn(("runs/v1a94/g00:0", "41:55"), calls_gate.GAMES)
        self.assertIn(("runs/v1a80/g00:0", "31:11"), calls_gate.GAMES)

    def test_it_runs_before_the_game(self):
        g = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "gate.py"), encoding="utf-8").read()
        g = g[g.index("def main"):]
        self.assertIn("tools/calls_gate.py", g)
        self.assertLess(g.index("tools/calls_gate.py"), g.index("minutes in memory"))


class Face(unittest.TestCase):
    """A job tells its record its worth at plain metal (`Pick::face`), never at the plan's price: told at the price, a
    Construction Turret picked at 12.25 made the next price 345 (sim n16_0 f=5417)."""

    @staticmethod
    def feeds(text):
        priced = re.search(r"\* eco\.p_m|fed_output|lab_output_value", text)
        return bool(priced and re.search(r"\bface: v\b", text))

    def test_no_job_feeds_its_own_price(self):
        jobs = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "core-rs", "src", "brain", "jobs")
        with open(os.path.join(jobs, "mod.rs"), encoding="utf8") as f:
            kinds = re.findall(r"^(?:pub\(crate\) )?mod (\w+);", f.read(), re.M)
        self.assertIn("nano", kinds)
        fed = []
        for k in kinds:
            with open(os.path.join(jobs, k + ".rs"), encoding="utf8") as f:
                if self.feeds(f.read()):
                    fed.append(k)
        self.assertEqual(fed, [])

    def test_the_fault_is_seen_and_a_face_at_plain_metal_is_not(self):
        self.assertTrue(self.feeds("let v = lost * eco.p_m - eco.cost(d); Pick { value: v, face: v }"))
        self.assertFalse(self.feeds("let (v, face) = eco.valued(|e| lost * e.p_m); Pick { value: v, face }"))


class Refused(unittest.TestCase):
    """A building the game refused at a place and refused there again is told (`stop_gates.refused_again`): runs/cortape
    had 276 such orders and no gate named them. One refusal is no fault, nor the same kind refused elsewhere."""

    LINE = "[ANV-ORDER] f=%d u=%d build cormoho at (%d,4096) refused: 60 frames, resent 30 ago, an order after it landed"

    def test_a_second_refusal_at_one_place_is_told(self):
        import stop_gates
        text = "\n".join(self.LINE % x for x in ((9000, 7, 672), (9900, 8, 672), (9950, 8, 900)))
        self.assertEqual(stop_gates.refused_again(text), [(9900, "cormoho", "672", "4096", 2)])

    def test_one_refusal_a_place_is_no_fault(self):
        import stop_gates
        self.assertEqual(stop_gates.refused_again("\n".join(self.LINE % x for x in ((9000, 7, 672), (9950, 8, 900)))), [])


class ArmyClose(unittest.TestCase):
    """`army_close.py`: a forecast is set against the same seconds it speaks of. Its whole count since it was made was set
    against the next minute's fighters at first, and a forecast four times too low read as right (sims pa_0-3, 4:00 on)"""

    def test_only_the_seconds_ahead_are_told(self):
        # 4 metal/s since 100 s: 240 in the next 60 s, whatever was made before
        self.assertEqual(army_close.said((float("inf"), 0.0, 4.0, 100.0), 400, 60), 240.0)

    def test_a_constructor_in_those_seconds_is_no_fighter(self):
        plan = (float("inf"), 0.0, 4.0, 100.0)
        self.assertEqual(army_close.said(plan, 400, 60, [(410.0, 20.0, 1.0)]), 160.0)
        self.assertEqual(army_close.said(plan, 400, 60, [(310.0, 20.0, 1.0)]), 240.0)

    def test_the_games_lines_are_read(self):
        lines = ["[ANV-PLANARMY] f=3000 from=inf pace=0.000 stand=4.000 labs=1",
                 "[ANV-PLANCON] f=3300 lab #7 armcv begun=112 secs=20.0 share=1.00", "[ANV] built armpw t=130s"]
        plans, made, cons = army_close.read(lines, {"armpw": (54, "fighter")})
        self.assertEqual((plans, made), ([(100.0, (float("inf"), 0.0, 4.0, 100.0))], [(130.0, 54, "fighter")]))
        self.assertEqual(cons, [(110.0, (112.0, 20.0, 1.0))])


class ExpandClose(unittest.TestCase):
    """`expand_close.py`: the chosen order's extractor times are set against the extractors that stood after it, and one that
    never stood is told, not left out"""
    LINES = ["[t=1][f=0000300] x: [ANV] built cormex t=10s",
             "[t=1][f=0000600] x: [ANV-BELOW] f=600 u=7 lab@1,2:got=9[lab0 to=1 xt=1@99/2@120 99,120] mex@3,4:got=8[lab1 xt=1@20/2@60 20,60]",
             "[t=1][f=0000600] x: [ANV-ORDER] f=600 u=7 n=2 best=9 ratio_first=9 order mex@3,4(v=1 b=2 w=3) > lab@1,2(v=1 b=2 w=3)",
             "[t=1][f=0001800] x: [ANV] built cormex t=60s"]

    def test_the_first_jobs_plan_is_the_promise(self):
        said, stood = expand_close.read(self.LINES)
        self.assertEqual((said, stood), ([(20.0, {1: 20.0, 2: 60.0})], [10.0, 60.0]))

    def test_one_that_never_stood_is_told(self):
        said, stood = expand_close.read(self.LINES)
        self.assertEqual(expand_close.close(said, stood, 100.0), [(20.0, 1, 20.0, 40.0), (20.0, 2, 60.0, None)])

    def test_one_not_due_yet_is_no_miss(self):
        said, stood = expand_close.read(self.LINES)
        self.assertEqual(expand_close.close(said, stood, 50.0), [(20.0, 1, 20.0, 40.0)])


class ComCloseReadsRealGames(unittest.TestCase):
    """The commander's risk is closed on real games too: they leave no truth.txt and the tool crashed on every one (v1a89)"""

    def test_a_real_game_is_read_from_its_recording(self):
        with tempfile.TemporaryDirectory() as t:
            deep = os.path.join(t, "deep.db")
            db = sqlite3.connect(deep)
            db.execute("create table d_unit(replay_id,u,def,team,born_f)")
            db.execute("create table d_pos(replay_id,f,u,x,z,los)")
            db.executemany("insert into d_unit values('ours-r1',?,?,?,0)", [(2, "legcom", 0), (0, "armcom", 1), (5, "armpw", 1), (6, "armmex", 1), (7, "legkark", 0)])
            db.executemany("insert into d_pos values('ours-r1',30,?,?,?,?)", [(2, 10, 20, 3), (5, 300, 400, 2), (6, 1, 1, 1), (7, 9, 9, 3)])
            db.commit()
            db.close()
            defs = {"legcom": (3700, 187, 37), "armpw": (300, 50, 80), "armmex": (200, 0, 0), "legkark": (500, 60, 60)}
            log = ["[ANV-PICK] f=2 u=7762 H=1", "[ANV-PICK] f=9 u=31 H=1"]
            com, home, at, foes = com_close.truth_of(os.path.join(t, "r1", "g00"), 900, defs, log, deep)
        self.assertEqual((com, home, at), (("7762", "legcom"), (10, 20), {30: (10, 20)}))
        # their armed walker, with how we knew it; not their extractor, nor a unit of ours
        self.assertEqual(dict(foes), {30: [("5", "armpw", 300, 400, 2)]})


class FightCloseNames(unittest.TestCase):
    """`fight_close.py` tells a foe not known when the fight was sent apart from a killer the log couldn't name (v1a81:
    both read as unknown, and 40k metal was blamed on scouting)"""

    TEXT = """[ANV-DEF] armpw hp=1 m=50
[ANV-STANCE] f=1000 squad=#1 n=3 at=(0,0) strike to=(100,0) #9 rate=1 gain=1 walk=10s fight=10s ours=150 theirs=10 lost=0 killed=10
[ANV-SENT] f=1000 squad=#1 members=1,2,3
[ANV] lost armpw t=40s by=- at=(1,1) f=1200 u=1 kid=-1 since=-1
[ANV] lost armpw t=40s by=corllt at=(1,1) f=1210 u=2 kid=7 since=1100
[ANV] lost armpw t=40s by=corllt at=(1,1) f=1220 u=3 kid=8 since=900
"""

    def test_each_loss_in_its_own_group(self):
        """One loss of each sort: known, first seen after the order, and never named"""
        x = fight_close.close_text(self.TEXT)[0]
        self.assertEqual((x["lost_known"], x["lost_unknown"], x["lost_unnamed"], x["lost"]), (50.0, 50.0, 50.0, 150.0))


class HeldNothing(unittest.TestCase):
    """A slow fighter weighed at nothing against a raid on open ground is told (`stop_gates.held_nothing`, v1a244 2:50); one
    that holds something, one that can't hurt them, and one with nothing lying open are not"""

    LINE = "[ANV-FAC] f=5115 next corck constructor v=13.878 raid=0 far=%s takes=3000/6347 | corck=13.878[best=2234] corstorm=2.266(n=4 r=0.99 did=1.00[armsh:0.19] dps=14 hp=740 c=130 cost=130 fight=%s raid=%s prey=0 siege=0)"

    def test_a_slow_fighter_held_at_nothing_is_told(self):
        self.assertEqual(stop_gates.held_nothing(self.LINE % (6000, 1133, 0)), [(170, "corstorm", 6000)])

    def test_one_that_holds_or_can_not_fight_is_not(self):
        for x in ((6000, 1133, 40), (6000, -9, 0), (0, 1133, 0)):
            self.assertEqual(stop_gates.held_nothing(self.LINE % x), [])
        self.assertEqual(stop_gates.held_nothing((self.LINE % (6000, 436, 0)).replace("corstorm", "corcrash")), [], "anti-air")


class NoNumber(unittest.TestCase):
    """A price told as NaN is told (`stop_gates.no_numbers`, v1a244 1:12); a chase nobody asked about is not"""

    def test_a_price_that_is_none(self):
        self.assertEqual(stop_gates.no_numbers("[ANV-BELOW] f=2161 u=1 below nothing: corsy v=-27 jobs=23:NaN con=corcs[best=NaN jobs=75"), [(72, "jobs"), (72, "best")])

    def test_a_chase_not_asked_about(self):
        self.assertEqual(stop_gates.no_numbers("[ANV-PICK] f=2162 u=1 | mex v=1146 [reach=inf caught=NaN]"), [])


class GateRunsAll(unittest.TestCase):
    """gate.py tells every failure in one run: stopping at the first hid what came after it (n20-n41, the calls gate)"""

    def test_a_failure_hides_nothing_after_it(self):
        import gate
        ran = []
        check = lambda n, ok: (lambda: ran.append(n) or ok)
        fails = gate.run_all([("a", (), check("a", False)), ("b", (), check("b", True)), ("c", (), check("c", False))])
        self.assertEqual((ran, fails), (["a", "b", "c"], ["a", "c"]))

    def test_what_needs_a_failed_step_is_not_passed(self):
        import gate
        ran = []
        check = lambda n, ok: (lambda: ran.append(n) or ok)
        fails = gate.run_all([("game", (), check("game", False)), ("won", ("game",), check("won", True)), ("d", ("won",), check("d", True))])
        self.assertEqual((ran, fails), (["game"], ["game", "won", "d"]))
        self.assertEqual(gate.run_all([("x", (), check("x", True))]), [])


class LegionIsPlayed(unittest.TestCase):
    """The game loads Legion's units only with its option on: without it a game as Legion has no Legion"""

    def script(self, side0, side1):
        import inspect
        import run_match
        # the start script's own text, not the helper alone: the option must stand in its [modoptions]
        src = inspect.getsource(run_match)
        self.assertIn('{legion_option(args.side0, *args.side1.split(","))}', src[src.index("[modoptions]"):src.index("ishost=1")])
        return run_match.legion_option(side0, side1)

    def test_the_option_is_set_for_legion_alone(self):
        self.assertIn("experimentallegionfaction=1;", self.script("Legion", "Cortex"))
        self.assertIn("experimentallegionfaction=1;", self.script("Armada", "Legion"))
        self.assertEqual(self.script("Cortex", "Armada"), "")


class FreeForAll(unittest.TestCase):
    """`run_match.make_script`: an FFA gives every player a side and a start of its own; a team game keeps its two sides"""

    def test_the_bonus_goes_to_the_opponents_only(self):
        """Owner, 2026-12-30: "you should defeat a +100 barbarian": every test game wrote handicap=0 for both sides"""
        import re
        got = lambda ffa, bonus: re.findall(r"handicap=(\d+);", self.script(ffa, 1 if ffa else 2, 2, bonus1=bonus)[0])
        self.assertEqual(got(False, 100), ["0", "0", "100", "100"])
        self.assertEqual(got(True, 50), ["0", "50", "50"])
        self.assertEqual(got(False, 0), ["0"] * 4)
        # the step we stand at without asking ("make it +0 and after you reliably beat barb +0 in all scenarios then you start adding by
        # +1"), and nobody else's
        import run_match
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "bonus.txt")) as f:
            step = f.read().strip()
        self.assertEqual(got(False, None), ["0", "0", step, step])
        self.assertEqual([run_match.bonus_of(a) for a in ("BARb:hard_aggressive", "BARb:hard", "Anarva:anarva")], [int(step), 0, 0])

    def script(self, ffa, n0, n1, starts=((100, 200), (300, 400), (500, 600)), side1="Cortex,Legion", bonus1=0):
        import argparse
        import re
        import run_match
        args = argparse.Namespace(ffa=ffa, n0=n0, n1=n1, ai0="Anarva:anarva", ai1="BARb:hard_aggressive", side0="Armada",
                                  side1=side1, bonus1=bonus1, map="none", boxes="0,0.2,0,1;0.8,1,0,1", startpostype=2)
        real, run_match.map_starts = run_match.map_starts, lambda _: list(starts)
        try:
            text = run_match.make_script(args)
        finally:
            run_match.map_starts = real
        self.assertEqual(text.count("{"), text.count("}"))
        teams = re.findall(r"\[team(\d+)\]\n\{\nallyteam=(\d+);\nteamleader=0;\nside=(\w+);\nhandicap=0;\n(?:startposx=(\d+);startposz=(\d+);\n)?\}", text)
        return text, teams

    def test_each_player_is_a_side_at_its_own_start(self):
        text, teams = self.script(True, 1, 2)
        self.assertEqual(teams, [("0", "0", "Armada", "100", "200"), ("1", "1", "Cortex", "300", "400"), ("2", "2", "Legion", "500", "600")])
        self.assertEqual(text.count("[allyteam"), 3)
        self.assertIn("startpostype=3;", text)
        self.assertIn("experimentallegionfaction=1;", text)

    def test_more_players_than_starts_is_refused(self):
        with self.assertRaises(SystemExit):
            self.script(True, 1, 3)

    def test_a_team_game_keeps_two_sides(self):
        text, teams = self.script(False, 2, 2, side1="Cortex")
        self.assertEqual([t[1] for t in teams], ["0", "0", "1", "1"])
        self.assertEqual({t[3] for t in teams}, {""})
        self.assertEqual(text.count("startrectleft"), 2)
        self.assertIn("startpostype=2;", text)


class GameEnd(unittest.TestCase):
    """`game_files.game_end`: when a game ended, from the harness's lines"""

    def end(self, log):
        import re
        import game_files
        return game_files.game_end(*(re.findall(p, log) for p in game_files.END_LINES))

    def log(self, tag, frame, teams):
        return "".join(f"[HARNESS] {tag} f={frame} dead=false team={t} units=1\n" for t in range(teams))

    def test_a_team_game_goes_on_after_the_first_commander(self):
        """v1a113: T3's Commander died at 16:23 and the page said "Lost at 16:23" of a game lost at 42:26"""
        self.assertEqual(self.end(self.log("decided", 29490, 8) + self.log("final", 76406, 8)), (None, 76406))

    def test_the_last_commander_ends_it_before_the_blast(self):
        """v1a95, a 1v1, and a team game whose harness tells the side's fall"""
        self.assertEqual(self.end(self.log("decided", 47429, 2) + self.log("final", 47687, 2)), (47429, 47429))
        fell = self.log("decided", 76300, 8) + "[HARNESS] side_fell f=76300 team=1\n" + self.log("final", 76406, 8)
        self.assertEqual(self.end(fell), (76300, 76300))


class SyncCheck(unittest.TestCase):
    """`sync_check`: computers of one game that disagree are a desync, and only those"""

    @staticmethod
    def demo(rows):
        """A demo's bytes with the checksums `rows` of (player, frame, checksum)"""
        import struct
        script = b'[game]{[ai0]{shortname=Anarva;}}'
        head = bytearray(352)
        struct.pack_into('<i', head, 20, len(head))
        struct.pack_into('<i', head, 304, len(script))
        body = b''.join(struct.pack('<fI', 0.0, 10) + struct.pack('<BBiI', 33, *r) for r in rows)
        return bytes(head) + script + body

    def test_one_computer_out_of_step_is_named(self):
        """Supreme Isthmus, 2026-11-05: one of 20 computers alone from frame 40740 on"""
        import sync_check
        frames, ais = sync_check.checksums(self.demo([(0, 60, 7), (1, 60, 7), (2, 60, 7), (0, 120, 8), (1, 120, 9), (2, 120, 8)]))
        shared, bad, odd = sync_check.judge(frames)
        self.assertEqual((shared, bad, dict(odd), ais['Anarva']), ([60, 120], [120], {1: 1}, 1))

    def test_one_computer_alone_proves_nothing(self):
        """A game on one computer has nothing to compare; two that agree are in step"""
        import sync_check
        self.assertEqual(sync_check.judge(sync_check.checksums(self.demo([(0, 60, 7), (0, 120, 8)]))[0])[0], [])
        self.assertEqual(sync_check.judge(sync_check.checksums(self.demo([(0, 60, 7), (1, 60, 7)]))[0])[1], [])


class RadarOnTheMap(unittest.TestCase):
    """The page draws radar and jammer cover (owner, 2026-12-27: "on the site radar coverage and jammer coverage are not
    displayed"): the map gets each kind's reach, and has a layer for both"""

    SENS = {"armrad": {"radar": 2100.0, "sonar": 0.0, "jam": 0.0, "sjam": 0.0}, "armjamt": {"radar": 0.0, "jam": 500.0},
            "armamd": {"radar": 0.0, "anuke": 2000.0}, "armpw": {"radar": 0.0, "sonar": 0.0, "jam": 0.0, "sjam": 0.0}, "corrad": {"radar": None, "sight": 800.0}}

    def test_reach(self):
        import live
        self.addCleanup(setattr, live, "sensors", live.sensors)
        live.sensors = lambda run: (self.SENS, "")
        # a radar and a jammer are told; a kind with neither, or not known, is left out
        self.assertEqual(live.reach_of("x", self.SENS), {"armrad": [2100, 0, 0, 0, 0], "armjamt": [0, 0, 500, 0, 0],
                                                           "armamd": [0, 0, 0, 0, 2000]})

    def test_layers(self):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as fh:
            page = fh.read()
        lay = page[page.index("const LAY="):].split("\n", 1)[0]
        for k in ("['radar','Radar',1", "['jam','Jammers',1", "['anuke','Anti-nuke',1"):
            self.assertIn(k, lay)

    def test_each_cover_has_its_own_look(self):
        """radar, jammer and anti-nuke cover were the same disc in the side's colour, only fainter or stronger (owner,
        2026-12-28: "why is radar coverage same indicator as radar on the page?")"""
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as fh:
            page = fh.read()
        told = page[page.index("const WEAVE={") + 13:].split("}", 1)[0]
        looks = dict(x.split(":") for x in told.split(","))
        self.assertEqual(set(looks), {"radar", "jam", "anuke"})
        self.assertEqual(len(set(looks.values())), 3)
        for k in looks:
            self.assertIn(".sw-%s{" % k, page)


class DecoyCommander(unittest.TestCase):
    """A Decoy Commander is named as one and not counted among the Commanders (v1a212: "Commanders, 5" of four players)"""

    def test_named(self):
        import live
        self.assertEqual(live.hum("cordecom", "Commander"), "Cortex Decoy Commander")
        self.assertEqual(live.decoy("corcom"), "")
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "n.txt")
            with open(p, "w", encoding="utf-8") as fh:
                fh.write("armdecom\tCommander\t700\narmcom\tArmada Commander\t2700\n")
            self.assertEqual(live.namelist(p), {"armdecom": "Armada Decoy Commander", "armcom": "Armada Commander"})
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as fh:
            self.assertIn("!/Decoy/.test(name)?'com'", fh.read())


class NormalSpeed(unittest.TestCase):
    """`speed1.judge`: a brain a second late, busy or in one thought is told; the same a little under a second is not"""

    def log(self, behind, late, ms, pace=1.0):
        line = "[t=00:%02d:%09.6f][f=%07d] Skirmish AI <Anarva>: [ANV-%s] f=%d %s @t0"
        out = []
        for f in range(1800, 10801, 1800):
            s = f / 30 / pace
            out.append(line % (s // 60, s % 60, f, "SEAT", f, "waited=1 behind=%d asks=1" % behind))
        s = 10800 / 30 / pace
        out.append(line % (s // 60, s % 60, 10800, "GO", 10800 - late, "u=1"))
        out.append(line % (s // 60, s % 60, 10800, "SLOW", 10800, "topic=3 ms=%d unit=1" % ms))
        return "\n".join(out)

    def test_a_frozen_brain_is_told(self):
        import speed1
        kinds = lambda *a, **k: [f.split(":")[0] for f in speed1.judge(self.log(*a, **k))[0]]
        self.assertEqual(kinds(29, 29, 999), [])
        self.assertEqual(kinds(50, 0, 0), ["busy", "busy"])
        self.assertEqual(kinds(0, 34, 0), ["late"])
        self.assertEqual(kinds(0, 0, 1200), ["thought"])
        self.assertEqual(kinds(0, 0, 0, pace=0.8), ["speed"])
        self.assertEqual(kinds(0, 0, 0, pace=6.0), ["speed"])
        self.assertEqual(kinds(0, 0, 0), [])
        # a game over before its time is not passed for the whole of it
        self.assertEqual([f.split(":")[0] for f in speed1.judge(self.log(0, 0, 0), 28)[0]], ["short"])
        self.assertEqual(speed1.judge(self.log(0, 0, 0), 6)[0], [])
        self.assertTrue(speed1.judge("")[0])


class PassedOver(unittest.TestCase):
    """`stop_gates.passed_over`: the first factory planned next and passed over again; one time, or after a factory stands, is none"""

    def test_a_factory_passed_over_twice(self):
        import stop_gates
        line = "[ANV-PLAN] f=%d u=9 replanned (energy binds since it was priced): other job armmex@1,2 (planned %s@3,4)\n"
        once = line % (931, "armvp") + line % (1000, "armsolar")
        self.assertEqual(stop_gates.passed_over(once), [])
        self.assertEqual(stop_gates.passed_over(once + line % (1231, "armvp")), [(41, "armvp", "energy binds since it was priced")])
        self.assertEqual(stop_gates.passed_over(once + "[ANV] built armvp t=40s\n" + line % (1231, "armvp")), [])


class GameSpeed(unittest.TestCase):
    """`live.pace`: how fast the game ran each game minute, and our own work's part in it"""

    def test_pace(self):
        import live
        line = "[t=00:%s][f=%07d] Skirmish AI <Anarva>: [ANV-TIME] f=%d ms per minute: world=1 total=%d own=5 worst=3 @t%d"
        text = "\n".join([line % ("01:00.000000", 1800, 1800, 500, 0), line % ("01:00.100000", 1808, 1808, 500, 1),
                          line % ("01:30.000000", 3600, 3600, 5000, 0), line % ("01:30.500000", 3600, 3600, 10000, 1),
                          line % ("03:30.000000", 5400, 5400, 60000, 0), line % ("03:31.000000", 5400, 5400, 60000, 1)])
        # a minute in 30 s is twice real time, 15 s of it ours; one in 120 s is half, all of it ours
        self.assertEqual(live.pace(live.as_log(text)), [[120.0, 2.0, 4.0, 30.0, 15.0], [180.0, 0.5, 0.5, 120.0, 120.0]])
        self.assertEqual(live.pace(live.as_log("")), [])


class LossGroups(unittest.TestCase):
    """*Largest problems* counts a lost plant as a building, not as a constructor (v1a187: 10,715 metal told for 7,545)"""

    def test_groups(self):
        import live
        self.addCleanup(setattr, live, "deffacts", live.deffacts)
        fact = lambda **k: dict(dict(static=False, fac=False, builder=False, armed=False), **k)
        got = {"": fact(), "corvp": fact(fac=True, builder=True), "corcv": fact(builder=True), "corllt": fact(static=True, armed=True),
               "armnanotc": fact(static=True, builder=True), "corraid": fact(armed=True), "corcom": fact(builder=True, armed=True)}
        live.deffacts = lambda: got
        self.assertEqual([live.loss_group(n) for n in ("corvp", "corcv", "corllt", "armnanotc", "corraid", "corcom", "cormex")],
                         ["building", "constructor", "building", "building", "fighter", "commander", "extractor"])


class LiveStamp(unittest.TestCase):
    """`live.stamp`: a stored page belongs to the code that made it"""

    def test_an_edit_under_a_running_server_is_not_its_code(self):
        """v1a113, 2026-12-25: the old server stored its old answer under the edited file's mark. The file on disk is made to
        look edited: the running code's stamp stays; it changes with the code itself"""
        from unittest import mock
        import live
        real, before = live._mark, live.stamp("none")
        with mock.patch.object(live, "_mark", lambda p: ("edited", p) if p.endswith("live.py") else real(p)):
            self.assertEqual(before, live.stamp("none"))
        with mock.patch.object(live, "CODE", ("other code",), create=True):
            self.assertNotEqual(before, live.stamp("none"))


class LivePage(unittest.TestCase):
    """`live.py`: the page and the API over one small game, written into a folder of its own (100 game seconds, Legion
    against Cortex, on a map the library has no 1v1 of)"""

    MAP, OTHER = "Quiet Flats", "Loud Peaks"
    TEAM = ("team=%d units=3 army_m=%d static_m=155 m_inc=2.0 e_inc=30 m=900/1000 e=800/1000 killed_m=0 lost_m=0 dmg_out=0 "
            "dmg_in=0 build_m=0 dmgm_out=0 dmgm_in=0 bp=300 bp_used=200.0 bp_s=1500 bp_used_s=600 killed_n=0 lost_n=%d")

    def setUp(self):
        import sqlite3
        import live
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.live, self.runs = live, os.path.join(tmp.name, "runs")
        for name, value in (("ROOT", tmp.name), ("RUNS", self.runs), ("CACHE", None)):
            self.swap(name, value)
        # judging runs every gate over a whole game in a process of its own: not what is tested here
        for name in ("gates_kept", "gate_view"):
            self.swap(name, lambda run: {"rows": [], "judging": True})
        os.makedirs(self.runs)
        db = sqlite3.connect(os.path.join(self.runs, "replays.db"))
        db.execute("CREATE TABLE replays (id, file, format, map, minutes)")
        db.execute("CREATE TABLE teams (replay_id, team, ally, side, name, skill, won)")
        db.execute("CREATE TABLE built (replay_id, frame, team, unit, metal, tl, air, sea, static, builder, armed, range, fac, x, z)")
        for rid, mapn in (("a1", self.OTHER), ("a2", self.OTHER)):
            db.execute("INSERT INTO replays VALUES (?, '1v1/x.sdfz', '1v1', ?, 20)", (rid, mapn))
            db.execute("INSERT INTO teams VALUES (?, 0, 0, 'Armada', ?, 40, 1)", (rid, "Winner_" + rid))
            db.execute("INSERT INTO built VALUES (?, 9000, 0, 'armalab', 2600, 2, 0, 0, 1, 0, 0, 0, 1, 5, 5)", (rid,))
        db.commit()
        db.close()
        self.forget()

    def swap(self, name, value):
        if hasattr(self.live, name):
            self.addCleanup(setattr, self.live, name, getattr(self.live, name))
            setattr(self.live, name, value)

    def forget(self):
        """The server started anew: nothing kept in memory."""
        for v in vars(self.live).values():
            if isinstance(v, dict) and type(v) is not dict:   # its bounded caches
                v.clear()
        for name in ("_MEMO", "_OUTCOME", "_MAPN", "_WT", "_WB", "_TPW", "_FB", "_TP", "_DF"):
            if isinstance(getattr(self.live, name, None), dict):
                getattr(self.live, name).clear()
        gn = getattr(self.live, "_GN", None)
        if gn is not None:
            gn.clear()
            gn.update({"names": {}, "read": set()} if hasattr(self.live, "namelist") else {})

    def lines(self, upto=3000, since=0):
        """(infolog, unit snapshots) of the game's frames in (since, upto]"""
        log, hist = [], []
        for f in range(since + 150, upto + 1, 150):
            for team in (0, 1):
                log.append("[f=%07d] [HARNESS] stats f=%d dead=false %s" % (f, f, self.TEAM % (team, f // 3, 1 if f > 2000 else 0)))
            log.append("[f=%07d] Skirmish AI <Anarva-stable>: [ANV-ARMY] f=%d raid (400,500) n=2 ours=12 enemy=17" % (f, f))
            if f == 1500:
                log.append("[ANV-RESCUE] f=1500 legcom #7 at (10,20) to (300,400) move [save=leglab@300,400 worth=9")
            hist.append(str(f))
            hist.append("0\tlegcom\tLegion Commander\t%d\t500\t100\t100\t11" % (600 + f // 30))
            hist.append("0\tlegmex\tMetal Extractor\t736\t1200\t100\t100\t0")
            hist.append("1\tcorcom\tCortex Commander\t3300\t3400\t100\t100\t11")
            if f <= 2000:
                hist.append("1\tcorak\tGrunt\t2000\t2000\t100\t100\t3")
        return "\n".join(log) + "\n", "\n".join(hist) + "\n"

    def path(self, run, *rest):
        return os.path.join(self.runs, run, "g00", *rest)

    def put(self, p, text, how="w"):
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, how, encoding="utf-8", newline="\n") as fh:
            fh.write(text)

    def play(self, run, upto=3000, mapn=None, over=True):
        log, hist = self.lines(upto)
        self.put(self.path(run, "infolog.txt"), 'using map "%s"\n' % (mapn or self.MAP) + log +
                 ("[HARNESS] RESULT winners=0\n" if over else ""))
        self.put(self.path(run, "LuaUI", "Config", "live_units_hist.txt"), hist)
        self.put(self.path(run, "LuaUI", "Config", "live_map.txt"), "4096 4096 2048 %s\n10 10 10\n10 20 10\n10 10 10\n" % (mapn or self.MAP))
        self.put(self.path(run, "script.txt"), "[game]\n{\n" + "".join(
            "[ai%d]\n{\nshortname=%s;\nteam=%d;\n}\n[team%d]\n{\nallyteam=%d;\nside=%s;\n}\n" % (t, ai, t, t, t, s)
            for t, ai, s in ((0, "Anarva", "Legion"), (1, "BARb", "Cortex"))) + "mapname=%s;\n}\n" % (mapn or self.MAP))
        return run

    def seen(self, run):
        return self.live._data(run)

    def test_an_allys_extractors_are_ours(self):
        """owner, 2026-12-26: "13 vs 76 extractors": the page gave our allies' extractors to the enemy (v1a164, 4v4: 37
        against 49 on the map). A third team on our side counts with us; the same team on theirs counts with them."""
        for ally, us, them in ((0, 3, 1), (1, 1, 3)):
            run = self.play("allies%d" % ally)
            with open(self.path(run, "script.txt"), encoding="utf-8") as fh:
                text = fh.read()
            self.put(self.path(run, "script.txt"), text.replace("mapname=", "[ai2]\n{\nshortname=Anarva;\nteam=2;\n}\n"
                     "[team2]\n{\nallyteam=%d;\nside=Legion;\n}\nmapname=" % ally))
            mex = "\tlegmex\tMetal Extractor\t900\t1200\t100\t100\t0\n"
            self.put(self.path(run, "LuaUI", "Config", "live_units_hist.txt"),
                     "".join("%d\n0%s2%s2%s1%s" % (f, mex, mex, mex, mex) for f in (150, 300, 450)))
            sd = self.live.sides(self.live.setup(run))
            t = self.live.topics(run, sd)
            self.assertEqual([t[s]["mex_held"][-1][1] for s in ("us", "them")], [us, them])

    def facts(self):
        """The facts of the few unit defs these tests lose, in place of the deep capture's"""
        got = {n: dict(tl=1, fac=False, static=st, builder=b, armed=a, air=False, radar=0, sight=0, range=0, cost=c, speed=0, move="")
               for n, st, b, a, c in (("", False, False, False, 0), ("legmex", True, False, False, 50),
                                      ("legcom", False, True, True, 2700), ("corak", False, False, True, 60))}
        self.swap("deffacts", lambda: got)

    def test_losses_are_the_recorded_ones(self):
        """owner, 2026-12-26: "FIX THE PAGE SHOWING WRONG EXTRACTORS VALUES ETC": the losses were guessed from two looks at
        the units, though the recorder writes each death. Only finished units a foe killed count: not one of ours taken
        down by ourselves, not a frame, not one nobody hit; one named by its last hit alone (`~`) does. The enemy's stand
        beside ours ("ALSO SHOW THIS COMPARED TO ENEMY TEAM")."""
        self.facts()
        run = self.play("losses")
        track = self.path(run, "LuaUI", "Config", "live_track.txt")
        self.put(track, "F\t30\n"
                 "D\t600\t1\t0\tlegmex\t900\t1200\t100\t9\t1\tcorak\n"
                 "D\t660\t2\t0\tlegmex\t900\t1200\t100\t-\t-\t~corak\n"
                 "D\t690\t3\t0\tlegmex\t900\t1200\t40\t9\t1\tcorak\n"
                 "D\t720\t4\t0\tlegmex\t900\t1200\t100\t8\t0\tlegcom\n"
                 "D\t750\t5\t0\tlegmex\t900\t1200\t100\t-\t-\t-\n"
                 "D\t780\t9\t1\tcorak\t900\t1200\t100\t8\t0\tlegcom\n"
                 "D\t810\t10\t1\tlegmex\t900\t1200\t100\t8\t0\tlegcom\nD\t840\t1")
        D = self.seen(run)
        self.assertEqual([[d[0], d[1], d[2], d[6]] for d in D["deaths"]],
                         [[20, "us", "legmex", 50], [22, "us", "legmex", 50], [26, "them", "corak", 60], [27, "them", "legmex", 50]])
        self.assertEqual(len({d[7] for d in D["deaths"][:2]}), 1)   # what killed it, also where only the last hit named it
        row = [p for p in D["story"]["problems"] if "extractor" in p["what"]]
        self.assertEqual([(p["what"], p["metal"], p["them"]) for p in row], [("2 extractors lost", 100, 50)])
        with open(track, "a", encoding="utf-8") as fh:   # a running game: the half-written line is read once it is whole
            fh.write("1\t0\tlegmex\t900\t1200\t100\t9\t1\tcorak\n")
        self.assertEqual(len(self.live.track_deaths(run)), 8)

    def test_the_map_shows_where_units_really_go(self):
        """owner, 2026-12-26: "this is lackluster as fuck: Losses / Our orders / Starts": the layer drew one army goal for
        four teams and nothing of the units. A walk is a unit that changed its place since the look before; one with an
        order that stays where it is stands (held units must not look busy); a building as target has no place."""
        self.facts()
        run = self.play("walks")
        self.put(self.path(run, "LuaUI", "Config", "live_track.txt"),
                 "F\t300\nU\t1\t0\tcorak\t100\t100\t100\t10\t2000,2000\nU\t2\t0\tcorak\t120\t100\t100\t10\t2010,2000\n"
                 "U\t3\t0\tcorak\t900\t900\t100\t10\t2000,2000\nU\t4\t1\tcorak\t3000\t3000\t100\t20\t#1\n"
                 "F\t360\nU\t1\t0\tcorak\t200\t200\t100\t10\t2000,2000\nU\t2\t0\tcorak\t220\t200\t100\t10\t2010,2000\n"
                 "D\t361\t9\t0\tlegmex\t9\t9\t100\t4\t1\tcorak\n"
                 "U\t4\t1\tcorak\t2900\t2900\t100\t20\t#1\n"
                 "U\t5\t1\tcorak\t3000\t3000\t100\t20\t#77\n")
        w = self.live.walks(run, 13)
        self.assertEqual((w["t"], w["us"]["moving"], w["us"]["standing"], w["them"]["moving"]), (12, 2, 1, 1))
        self.assertEqual([a[:7] for a in w["us"]["arrows"]], [["fight", 210, 200, 2005, 2000, 2, 120]])
        self.assertEqual([a[:7] for a in w["them"]["arrows"]], [["fight", 2900, 2900, 200, 200, 1, 60]])
        # the recorder writes nothing of a unit that stands: unit 3 has no row at 0:12 and is there; dead, it is not
        self.put(self.path(run, "LuaUI", "Config", "live_track.txt"),
                 "D\t365\t3\t0\tcorak\t900\t900\t100\t4\t1\tcorak\nF\t420\nF\t480\n", "a")
        w = self.live.walks(run, 17)
        self.assertEqual((w["us"]["moving"], w["us"]["standing"], w["them"]["standing"], w["us"]["arrows"]), (0, 2, 2, []))
        self.swap("MARK", 2)   # the same from a kept look as from the start
        self.assertEqual([self.live.walks(run, t)["us"]["standing"] for t in (17, 13, 17)], [2, 1, 2])
        self.assertIsNone(self.live.walks(run, 600)["t"])   # nothing recorded near it: said, not the last look shown
        self.assertIsNone(self.live.walks(self.play("nowalks"), 10)["t"])
        self.assertEqual(self.live.api("/api/walks", {"run": [run], "at": ["0:13"]})["us"]["moving"], 2)

    def test_each_team_has_its_goal_and_each_side_its_box(self):
        """The same remark: of four teams' army goals one was drawn, and only our own start box."""
        self.facts()
        run = self.play("goals")
        with open(self.path(run, "infolog.txt"), "a", encoding="utf-8") as fh:
            fh.write("[ANV-ARMY] f=300 attack (900,800) n=3 ours=5 enemy=4 @t2\n[ANV-ARMY] f=330 defend (100,200) n=1 ours=5\n")
        with open(self.path(run, "script.txt"), "a", encoding="utf-8") as fh:
            fh.write("[allyteam0]\n{\nstartrectleft=0; startrectright=0.2; startrecttop=0; startrectbottom=1;\n}\n"
                     "[allyteam1]\n{\nstartrectleft=0.8; startrectright=1; startrecttop=0; startrectbottom=1;\n}\n")
        D = self.seen(run)
        self.assertEqual([(a[1], a[9]) for a in D["armyd"][-2:]], [("attack", 2), ("defend", 0)])
        self.assertEqual(D["boxes"], {"us": [0, 0, .2, 1], "them": [.8, 0, 1, 1]})

    def test_the_same_fault_is_told_once_with_its_count(self):
        """v1a165, 2026-12-26: 717 flags on one game. One fault of two units at two places is one row that keeps both; the
        same fault told by two tools counts once; two different faults stay two; a word like a unit's code is no unit."""
        def f(part, what, when="1:00"):
            return {"part": part, "what": what, "evidence": "e", "when": when}
        got = self.live.folded([f("decision gate", "armpw #12 hit corca at (10, 20)"), f("decision gate", "armham #7 hit corcv at (3, 4)", "2:00"),
                                f("decision gate", "no Commander"), f("issue gate", "no Commander"), f("army", "the army stood")],
                               {"armpw": "Pawn", "armham": "Mace", "corca": "x", "corcv": "y"})
        self.assertEqual([(r["part"], r["what"], r["n"]) for r in got],
                         [("decision gate", "a unit hit a unit at (\u2026)", 2), ("decision gate, issue gate", "no Commander", 1),
                          ("army", "the army stood", 1)])
        self.assertEqual([e[0] for e in got[0]["each"]], ["1:00", "2:00"])

    def test_a_heavier_army_at_home_is_told(self):
        """owner, 2026-12-26: "you tend to stand passively the whole game" (v1a165: heavier from 23:00 to 34:00 with none of
        it on their half, and no flag said so). Heavier and over there, or lighter and at home, is not that fault."""
        def told(us, them, ours, theirs):
            pts = [{"t": t, "us": {"army": us, "fwd": ours}, "them": {"army": them, "fwd": theirs}} for t in (600, 610, 620)]
            return [f["when"] for f in self.live.flags({"pts": pts}) if f["what"] == "the heavier army stayed at home"]
        self.assertEqual(told(1300, 1000, 0.0, 55.0), ["10:00"])
        self.assertEqual(told(1300, 1000, 60.0, 5.0), [])
        self.assertEqual(told(1000, 1300, 0.0, 55.0), [])

    def test_a_player_without_a_lab_is_told(self):
        """v1a232: player 1's first lab stood at 9:15, the others' by 1:13, and no flag said so. Four that come within a minute or two
        of each other (v1a228) are not that fault, nor is a game too young to tell."""
        def told(labs, now=3000):
            pts = [{"t": now, "us": {}, "them": {}}]
            return [f["evidence"] for f in self.live.flags({"pts": pts, "first_labs": labs}) if "no lab" in f["what"]]
        self.assertEqual(told({"0": 56, "1": 555, "2": 73, "3": 70}), ["its first at 9:15, the others' by 1:13"])
        self.assertEqual(told({"0": 56, "1": None, "2": 73, "3": 70}, 400), ["none by 6:40, the others' by 1:13"])
        self.assertEqual(told({"0": 44, "1": 63, "2": 78, "3": 125}), [])
        self.assertEqual(told({"0": 56, "1": None, "2": 73, "3": 70}, 100), [])

    def test_an_economy_that_stands_still_is_told(self):
        """v1a165 from 40:40: our metal a minute fell while theirs rose, and no flag said so. Both growing, both standing, or
        ours alone growing is not that fault; nor is one wreck reclaimed, which lifts the total once."""
        def told(ours, theirs, wreck=0):
            pts, u, t = [], 0.0, 0.0
            for s in range(0, 1500, 10):
                late = max(0, s - 600)
                u, t = u + 10 + ours * late / 100, t + 10 + theirs * late / 100
                pts.append({"t": s, "us": {"m_prod": u + (wreck if s >= 900 else 0)}, "them": {"m_prod": t}})
            return [f["when"] for f in self.live.flags({"pts": pts}) if f["what"] == "our economy stood still while theirs grew"]
        self.assertEqual(told(0, 5), ["10:10"])
        self.assertEqual(told(5, 5), [])
        self.assertEqual(told(0, 0), [])
        self.assertEqual(told(5, 0), [])
        self.assertEqual(told(5, 5, wreck=50), [])

    def test_the_share_of_an_army_past_the_middle(self):
        """Counted by metal, over finished fighters only: a tower, a constructor or a frame past the middle is no army there"""
        self.facts()
        kinds = [(0, "corak", "", 3), (1, "corak", "", 3), (0, "legcom", "", 11), (0, "legmex", "", 0)]
        snap = [(0, 100, 0, 100, 100), (0, 900, 0, 100, 100), (0, 950, 0, 100, 40), (2, 900, 0, 100, 100),
                (3, 900, 0, 100, 100), (1, 800, 0, 100, 100)]
        self.swap("history", lambda run: {"src": "x", "kinds": kinds, "snaps": [snap], "frames": [300]})
        pts = {300: {"us": {}, "them": {}}}
        sd = {"us": {"teams": [0]}, "them": {"teams": [1]}}
        self.assertTrue(self.live.forward(self.play("forward"), pts, sd, {0: (0, 0), 1: (1000, 0)}))
        self.assertEqual((pts[300]["us"]["fwd"], pts[300]["them"]["fwd"]), (50.0, 0.0))

    def test_a_stockpiled_missile_covers_no_ground(self):
        """v1a164, 2026-12-26: an anti-nuke's missile, 72,000 far, made its side hold the whole map. The weapon fired from a
        stock is left out; the same unit's gun, and a unit without a stock, keep their range."""
        import sqlite3
        db = sqlite3.connect(os.path.join(self.runs, "replays_deep.db"))
        db.execute("CREATE TABLE weapondefs (unit, weapon, range, damage)")
        db.executemany("INSERT INTO weapondefs VALUES (?, ?, ?, ?)", (
            ("armx", "armx_rocket", 72000, 500), ("armx", "armx_gun", 300, 20), ("army", "army_rocket", 900, 50)))
        db.commit()
        db.close()
        for unit, stock in (("armx", "\t\t\t\tstockpile = true,\n"), ("army", "")):
            self.put(os.path.join(self.live.ROOT, "ref", "game", "units", "a", unit + ".lua"),
                     "return {\n\t%s = {\n\t\tweapondefs = {\n\t\t\tgun = {\n\t\t\t\tdamage = { default = 20 },\n\t\t\t},\n"
                     "\t\t\trocket = {\n\t\t\t\tcustomparams = {\n\t\t\t\t\tx = 1,\n\t\t\t\t},\n%s\t\t\t},\n\t\t},\n\t},\n}\n" % (unit, stock))
        self.swap("_RANGE", {})
        self.assertEqual(self.live.ranges(), {"armx": 300, "army": 900, "": 0})

    def test_each_team_has_its_own_opening(self):
        """v1a165, 2026-12-26: two allies with one Bot Lab each were told as one player with the same lab twice. A team that
        does build its second one is still told."""
        self.swap("techdefs", lambda: {"leglab": (1, True, True)})
        run = self.play("openings")
        sd = self.live.sides(self.live.setup(run))
        text = lambda last: "".join(f"[t=00:00:01.0][f=0000745] Skirmish AI <Anarva>: [ANV] built {u} t={t}s @t{w}\n"  # noqa: E731
                                    for u, t, w in (("legmex", 30, 0), ("leglab", 60, 0), ("leglab", 70, 2), last))
        m = self.live.issue_measures(run, text(("legmex", 90, 2)), [], None, sd)
        self.assertTrue(m["dup_labs"]["ok"])
        self.assertIn("team 0: 1 extractors by 4:00", m["mex_count"]["v"])
        self.assertIn("team 2: 1 extractors by 4:00", m["mex_count"]["v"])
        self.assertFalse(self.live.issue_measures(run, text(("leglab", 90, 2)), [], None, sd)["dup_labs"]["ok"])

    def test_what_each_team_decided_is_told_apart(self):
        """v1a165, 2026-12-26: the lines of our four teams were read as one player's: a raid's sending was closed by the next
        end of any team's raid. A team that changes its mind is still told, by name, and one player alone reads as before."""
        def game(run, mates, changes):
            self.play(run)
            if mates:
                with open(self.path(run, "script.txt"), encoding="utf-8") as fh:
                    text = fh.read()
                self.put(self.path(run, "script.txt"), text.replace(
                    "mapname=", "[ai2]\n{\nshortname=Anarva;\nteam=2;\n}\n[team2]\n{\nallyteam=0;\nside=Legion;\n}\nmapname="))
            out = []
            for i in range(24):
                for w in (0, 2) if mates else (0,):
                    what = "attack" if (w == 2) != (changes and i % 2 == 1) else "defend"
                    out.append(f"[t=00:00:01.0][f=0000745] Skirmish AI <Anarva>: [ANV-ARMY] f={300 + 150 * i} {what}{' kept' if i and not changes else ''} (100,100) n=3 "
                               f"ours=9 enemy=5 budget=5" + (f" @t{w}\n" if mates else "\n"))
            for f, w, r in ((600, 0, "sent n=1 of 2 to (50,60) v=9 armmex"), (660, 2, "sent n=1 of 2 to (70,80) v=9 armmex"),
                            (900, 0, "end n=1 at (50,60) spot (50,60): the spot is empty"),
                            (960, 2, "end n=1 at (70,80) spot (70,80): beaten")) if mates else ():
                out.append(f"[t=00:00:01.0][f=0000745] Skirmish AI <Anarva>: [ANV-RAIDP] f={f} {r} @t{w}\n")
            self.put(self.path(run, "infolog.txt"), "".join(out), "a")
            self.forget()
            D = self.seen(run)
            return D, [f["what"] for f in self.live.flags(D) if "changed on a third" in f["what"]]
        D, told = game("apart", True, False)
        self.assertEqual({k: {a[1] for a in o["stances"]["army"]} for k, o in D["own"].items()},
                         {"0": {"defend"}, "2": {"attack"}})
        self.assertEqual([len(o["armyd"]) for o in D["own"].values()], [24, 24])
        self.assertEqual({k: [(r[0], r[1], r[7].split(" @")[0]) for r in o["stances"]["raids"]] for k, o in D["own"].items()},
                         {"0": [(20, 30, "the spot is empty")], "2": [(22, 32, "beaten")]})
        self.assertEqual(told, [])
        told = game("torn", True, True)[1]
        self.assertEqual([w[:7] for w in told], ["team 0:", "team 2:"])
        D, told = game("alone", False, True)
        self.assertEqual(D["own"], {})
        self.assertEqual(len(told), 1)
        self.assertTrue(told[0].startswith("stance or target"))

    def test_four_teams_are_not_set_beside_one_winner(self):
        """2026-12-26: a 4v4's four incomes added up were judged against the players who won 1v1 there. Alone, we still are."""
        import sqlite3
        db = sqlite3.connect(os.path.join(self.runs, "replays.db"))
        db.execute("CREATE TABLE stats (replay_id, team, minute, m_inc, e_inc, army, def, mex)")
        db.commit()
        db.close()
        run = self.play("mates", mapn=self.OTHER)
        self.assertEqual(len(self.live.winners(run)["players"]), 2)
        with open(self.path(run, "script.txt"), encoding="utf-8") as fh:
            text = fh.read()
        self.put(self.path(run, "script.txt"), text.replace(
            "mapname=", "[ai2]\n{\nshortname=Anarva;\nteam=2;\n}\n[team2]\n{\nallyteam=0;\nside=Legion;\n}\nmapname="))
        self.forget()
        self.assertEqual(self.live.winners(run)["players"], [])
        self.assertIn("2 teams", self.live.winners(run)["which"])

    def test_the_page_says_which_barb_it_is(self):
        """owner, 2026-12-25: "why doesnt it say on the page what barb it is"; and one whose script names no level is said
        to be unknown, never passed off as one"""
        run = self.play("level")
        them = lambda: self.live.sides(self.live.setup(run))["them"]  # noqa: E731
        self.assertEqual(them()["name"], "BARb (level not recorded) · Cortex")
        with open(self.path(run, "script.txt"), encoding="utf-8") as fh:
            text = fh.read()
        self.put(self.path(run, "script.txt"), text.replace(
            "shortname=BARb;", "[options]\n{\ngame_config=1;\nprofile=hard_aggressive;\n}\nshortname=BARb;"))
        self.assertEqual((them()["name"], them()["short"]), ("BARb hard aggressive · Cortex", "BARb"))
        # and its bonus (owner, 2026-12-30: "make sure to display the bonus % on the page too"), none told as +0%
        import re
        with open(self.path(run, "script.txt"), encoding="utf-8") as fh:
            text = fh.read()
        for given in ("100", "0"):
            self.put(self.path(run, "script.txt"), re.sub(r"(?i)(side=Cortex;)", r"\1\nhandicap=%s;" % given, text))
            self.assertEqual((them()["name"], them()["short"]), ("BARb hard aggressive +%s%% · Cortex" % given, "BARb"))

    def get(self, url):
        import json
        import threading
        import urllib.error
        import urllib.request
        if not hasattr(self, "srv"):
            self.srv = self.live.http.server.ThreadingHTTPServer(("127.0.0.1", 0), self.live.H)
            threading.Thread(target=self.srv.serve_forever, daemon=True).start()
            self.addCleanup(self.srv.server_close)
            self.addCleanup(self.srv.shutdown)
        try:
            with urllib.request.urlopen("http://127.0.0.1:%d%s" % (self.srv.server_address[1], url), timeout=30) as r:
                return json.loads(r.read())
        except urllib.error.HTTPError as e:
            return e.code

    # what tools and agents read: these paths and fields stay

    FIELDS = ("anarvas army armyd asks built busy checkrows checks churn dmg euse fac flags flee gates hasmap issues live map maps measured names notes of "
              "outcomes picks plan pts rate result run runs scouts sides stances stand starts statsrc status story swing tape think "
              "tiers topics totals turbines uframe units version wind winners wtiers deaths").split()

    def test_questions_a_minute_are_counted_once(self):
        """The owner's chart (2026-12-23): `ask.walk@X` is `ask.walk` split by asker, so adding it would count each walk
        twice; our other work (`army`) is no question."""
        self.play("v3")
        self.put(self.path("v3", "infolog.txt"), "[ANV-TIME] f=3600 jobs ms/calls: army=9/50 ask.walk=4/300 "
                 "ask.walk@econ.rs:1=3/200 ask.walk@army.rs:2=1/100 ask.def=0/40\n", "a")
        self.assertEqual(self.seen("v3")["asks"], [[60.0, 340, 300, [["econ.rs:1", 200], ["army.rs:2", 100]]]])

    def test_our_players_questions_are_added_up(self):
        """Each of our AIs logs its own line, some frames apart: the chart drew them as minutes of their own (v1a212: worst
        minute 771,555, a zigzag). The opposite case: another minute stays apart."""
        self.play("v3b")
        self.put(self.path("v3b", "infolog.txt"), "[ANV-TIME] f=3600 jobs ms/calls: ask.walk=4/300\n"
                 "[ANV-TIME] f=3608 jobs ms/calls: ask.walk=4/100 ask.def=0/40\n"
                 "[ANV-TIME] f=5400 jobs ms/calls: ask.walk=4/7\n", "a")
        self.assertEqual([a[:3] for a in self.seen("v3b")["asks"]], [[60.0, 440, 400], [120.0, 7, 7]])

    def test_churn_is_charted_by_the_minute_it_happened_in(self):
        """The owner's charts (2026-12-23). A minute's `[ANV-TIME]` line is written at its end (f=3600 is minute 1), a round
        is written in several lines, and the opposite cases: a second place, a first decision and a part under 390 count
        for nothing."""
        self.play("v4")
        self.put(self.path("v4", "infolog.txt"), "\n".join((
            "[ANV-DITHER] f=1900 u=5 from=army back to (1,2)", "[ANV-DITHER] f=3700 u=5 from=raid back to (1,2)",
            "[ANV-PLAN] f=1900 u=5 stale: a lab done it did not foresee (9), 2 jobs left", "[ANV-PLAN] f=1901 u=5 next as planned: mex",
            "[ANV-DECIDE] f=1900 u=5 carried out: armmex@10,20 v=3", "[ANV-DECIDE] f=1950 u=6 carried out: armmex@10,20 v=3",
            "[ANV-DECIDE] f=1960 u=6 carried out: armmex@30,20 v=3",
            "[ANV-ORDER] f=1970 u=6 build armmex at (30,20) idle after 4 frames, builder at (1,1)",
            "[ANV-COMMAND] f=2000 round=7 split jobs=1 freed=0", "[ANV-COMMAND] f=2001 round=7 units=3",
            "[ANV-TIME] f=3600 ms per minute: world=1 total=9 worst=44 over=2 worst_at=9",
            "[ANV-TIME] f=3600 jobs ms/calls: army=9/389 hunt=1/390 ask.walk=4/400 ask.walk@econ=3/400")) + "\n", "a")
        self.put(self.path("v4", "orders_t0.txt"), "\n".join(
            ["[f=%07d] 10 7 Vec3 { x: 1.0, y: 1.0, z: 1.0 }" % f for f in (1900, 2000, 2100, 3950)]
            + ["[f=0002000] 10 8 Vec3 { x: 1.0, y: 1.0, z: 1.0 } ^fight"] * 9) + "\n", "w")
        got = self.seen("v4")["churn"]
        self.assertEqual(got["one"], [[1, {"orders": 3}], [2, {"orders": 1}]])
        self.assertEqual(got["back"], [[1, {"army": 1}], [2, {"raid": 1}]])
        self.assertEqual(got["plans"], [[1, {"a lab finished": 1}]])
        self.assertEqual(got["decided"], [[1, {"a job given": 3}]])
        self.assertEqual(got["wasted"], [[1, {"same building decided again": 1, "never begun": 1}]])
        self.assertEqual(got["rounds"], [[1, {"rounds": 1}]])
        self.assertEqual((got["kinds"], got["askers"]), ([[1, {"walk": 400}]], [[1, {"walk @ econ": 400}]]))
        self.assertEqual(got["over"], [[1, {"questions": 2, "other work": 1}]])
        self.assertEqual(got["slow"], [[1, 44, 2]])

    def test_every_counted_question_is_shown_and_distance_checks_never_read_as_none(self):
        """The owner, 2026-12-24: "reflect all the hidden questions on the site" / "leave nothing out". A kind this
        checkout's core has no name for (`new.kind`, told by its asker beside it) is a question with its asker, a part of
        our work without one (`army`) is not, and the distance checks are shown as counted; a log without them says nothing
        of them rather than 0."""
        self.play("v5")
        self.put(self.path("v5", "infolog.txt"), "[ANV-TIME] f=3600 jobs ms/calls: army=9/50 new.kind=0/900 "
                 "new.kind@tower=0/600 new.kind@-=0/300 distance=0/39895840\n", "a")
        got = self.seen("v5")
        self.assertEqual(got["churn"]["asked"], [["new.kind", "", 900, 900, 1, 1], ["new.kind", "tower", 600, 600, 1, 1],
                                                 ["new.kind", "-", 300, 300, 1, 0]])
        self.assertEqual(got["churn"]["dist"], [[1, 39895840]])
        self.assertEqual(got["asks"], [[60.0, 900, 0, []]])
        self.assertEqual([k for _, by in got["churn"]["parts"] for k in by], ["army"])
        self.play("v6")
        self.put(self.path("v6", "infolog.txt"), "[ANV-TIME] f=3600 jobs ms/calls: army=9/50\n", "a")
        self.assertEqual(self.seen("v6")["churn"]["dist"], [])

    def test_a_replayed_count_keeps_every_number_and_only_the_last_askers(self):
        """tools/question_counts.py, which the page's measured part is drawn from: what is not listed one by one is summed,
        a version told again replaces itself, and a trace cut short is refused, not kept as a low count"""
        import question_counts as q
        text = "[ANV-TIME] f=1800 jobs ms/calls: x=0/5 new.kind=0/7 new.kind@-=0/7 distance=0/%d\n[TRACE] all n=7 again=2 " \
               "askers=1\n[TRACE] n=7 again=2 worst=7@0 new.kind a.rs:1 in=- for=-\n[DISTANCE] all n=%d lines=2\n"
        lines = "".join("[DISTANCE] n=%d worst=1@0 a.rs:%d in=-\n" % (n, n) for n in range(1, q.SHOWN + 3))
        got = q.read(text % (903, 903) + lines + "[PART] n=9 runs=3 in=jobs>lab\n")
        self.assertEqual((got["min"], got["distances"], got["questions"]), ([[903, 7]], 903, 7))
        self.assertEqual((got["lines"]["more"], got["lines"]["rest"], got["lines"]["top"][0]), (2, 3, ["a.rs:42", 42]))
        self.assertEqual((got["kinds"]["top"], got["parts"]["top"]), ([["new.kind a.rs:1", 7, 2]], [["jobs>lab", 9, 3]]))
        kept = q.add(q.add(q.add([], "a", "1", {"g": dict(got)}), "b", "2", {"g": dict(got)}), "b", "3", {"g": dict(got)})
        self.assertEqual([(v["version"], v["commit"], "lines" in v["games"]["g"]) for v in kept], [("a", "1", False), ("b", "3", True)])
        with self.assertRaises(SystemExit):
            q.read("[ANV-TIME] f=1800 jobs ms/calls: x=0/5\n")

    def test_the_api_keeps_its_paths_and_fields(self):
        run = self.play("g1")
        self.live.data(run, wait=True)
        got = self.get("/data.json?run=g1")
        self.assertEqual([k for k in self.FIELDS if k not in got], [])
        self.assertEqual((got["result"], got["map"], got["pts"][-1]["us"]["army"]), ("WIN", self.MAP, 1000))
        for url, keys in (("/history.json", "src kinds frames snaps"), ("/map.json", "name x z step h"),
                          ("/overview.json", "run subsystems tools"), ("/log.json?tag=ANV-ARMY", "lines"),
                          ("/api", "run runs flags views view text text_url log tags"), ("/api/flags", "run result flags"),
                          ("/api/view/pts", "run key value"), ("/api/view/stances.army", "run key value"),
                          ("/api/log/ANV-ARMY", "lines"), ("/api/text/nothing", "error tools")):
            with self.subTest(url):
                got = self.get(url + ("&" if "?" in url else "?") + "run=g1")
                self.assertEqual([k for k in keys.split() if k not in got], [])
        self.assertTrue(all(p["t"] <= 60 for p in self.get("/api/view/pts?run=g1&at=1:00")["value"]))
        self.assertEqual(len(self.get("/history.json?run=g1&since=2700")["frames"]), 3)

    def test_the_page_draws_the_maps_own_picture(self):
        # owner, 2026-12-26: "the map on the gif is nice but on the live map i see the old blocky one"
        from unittest import mock
        self.play("g1")
        made = []

        def draw(cmd, **_):
            made.append(cmd[-2])
            os.makedirs(os.path.dirname(cmd[-1]), exist_ok=True)
            with open(cmd[-1], "wb") as fh:
                fh.write(b"PNG")
        with mock.patch.object(self.live.subprocess, "run", draw):
            self.assertEqual([self.live.map_png("g1"), self.live.map_png("g1")], [b"PNG", b"PNG"])
        self.assertEqual(made, [self.MAP])   # made once, then kept
        with mock.patch.object(self.live.subprocess, "run", lambda *a, **k: None):   # a map that isn't installed
            self.assertEqual(self.live.map_png("g1", os.path.join(self.runs, "none")), b"")
        with open(os.path.join(os.path.dirname(os.path.abspath(self.live.__file__)), "live.html"), encoding="utf-8") as fh:
            page = fh.read()
        self.assertIn("'map.png?run='", page)
        self.assertIn("drawImage(g||GROUND.cv", page)   # the heights stay for a map without a picture

    def test_a_tag_answers_with_and_without_its_prefix(self):
        # /api itself named ARMY as the example, and it answered no line
        self.play("g1")
        self.assertEqual(len(self.live.api("/api/log/ARMY", {"run": ["g1"]})["lines"]), 20)
        self.assertEqual(len(self.live.api("/api/log/ANV-ARMY", {"run": ["g1"]})["lines"]), 20)
        self.assertEqual(self.live.api("/api/log/ARM", {"run": ["g1"]})["lines"], [])

    def test_a_run_is_never_a_path_out_of_the_runs(self):
        self.play("g1")
        self.put(os.path.join(self.runs, "..", "out", "g00", "infolog.txt"), "[ANV-ARMY] f=1 secret\n")
        got = self.get("/log.json?tag=ANV-ARMY&run=../out")
        self.assertNotIn("secret", str(got))
        self.assertEqual(len(self.get("/log.json?tag=ANV-ARMY&run=g1")["lines"]), 20)

    # a live game is read on from where it was read to

    def test_a_game_read_as_it_grows_is_the_game_read_whole(self):
        run = self.play("g1", 900, over=False)
        log, hist = self.lines(3000, 900)
        self.seen(run)
        files = (self.path(run, "infolog.txt"), log), (self.path(run, "LuaUI", "Config", "live_units_hist.txt"), hist)
        for a, b in ((0.0, 0.31), (0.31, 0.32), (0.32, 0.8), (0.8, 1.0)):   # cut in the middle of lines
            for p, text in files:
                self.put(p, text[int(a * len(text)):int(b * len(text))], "a")
            self.seen(run)
        grown, moves = self.seen(run), self.live.history(run)
        self.forget()
        self.assertEqual(grown, self.seen(run))
        self.assertEqual(moves, self.live.history(run))
        self.assertEqual((len(moves["frames"]), len(moves["snaps"][-1])), (20, 3))

    def test_a_game_played_again_under_its_name_is_read_anew(self):
        run = self.play("g1")
        self.seen(run)
        self.play(run, 600, over=False)
        got = self.seen(run)
        self.assertEqual((got["pts"][-1]["t"], got["result"]), (20, None))
        self.assertEqual(self.live.history(run)["frames"][-1], 600)

    def test_a_new_run_leaves_a_finished_one_as_it_is(self):
        # every new folder under runs/ had every finished game worked out again, its gates too
        run = self.play("g1")
        was = self.live.stamp(run)
        self.play("g2")
        self.assertEqual(self.live.stamp(run), was)
        self.put(self.path(run, "infolog.txt"), "[ANV-ARMY] f=3150 more\n", "a")   # and its own log still counts
        self.assertNotEqual(self.live.stamp(run), was)

    def test_what_is_kept_is_bounded(self):
        k = self.live.Kept(3)
        for i in range(10):
            k[i] = i
        self.assertEqual(list(k), [7, 8, 9])

    # players only of the same map

    def test_a_map_without_a_1v1_has_no_players(self):
        # v1a84 on AcidicQuarry stood beside "all 110 1v1 winners", every one on another map
        for look in (self.live.winner_tiers, self.live.winner_built, self.live.winner_topics):
            with self.subTest(look.__name__):
                self.assertEqual(look(self.MAP)[0], [])
                self.assertNotIn("all 2", look(self.MAP)[-1])
        self.play("g1")
        self.assertNotIn("Winner_", str(self.seen("g1")))

    def test_the_winners_of_the_map_are_there(self):
        self.assertEqual([w[1] for w in self.live.winner_tiers(self.OTHER)[0]], ["Winner_a1", "Winner_a2"])
        self.assertEqual([w[0] for w in self.live.winner_built(self.OTHER)[0]], ["Winner_a1", "Winner_a2"])

    def test_winners_not_drawn_are_not_claimed(self):
        # Mariposa Island drew one of its three winners as "the 3 1v1 winners"; here neither is in the deep capture
        rows, _spots, which = self.live.winner_topics(self.OTHER)
        self.assertEqual(rows, [])
        self.assertIn("none of them in the deep capture", which)

    # what the page says of the game

    def test_every_faction_has_its_commander(self):
        # only Armada's was known: a game as Cortex or Legion showed no rescue
        self.play("g1")
        self.assertEqual([c[:2] for c in self.seen("g1")["stances"]["com"]], [[50, "rescue"]])

    def test_a_unit_the_newest_game_lacks_is_still_named(self):
        # v1a85's first tech 2 lab read "legaap": the newest game was played without Legion
        for run, names, at in (("g1", "legaap\tAdvanced Aircraft Plant\narmpw\tPawn\n", 1000), ("g2", "armpw\tPawn\n", 2000)):
            self.play(run)
            p = self.path(run, "LuaUI", "Config", "live_names.txt")
            self.put(p, names)
            for q in (p, self.path(run, "infolog.txt")):
                os.utime(q, (at, at))
        self.assertEqual(self.live.hum("armpw", ""), "Pawn")
        self.assertEqual(self.live.hum("legaap", ""), "Advanced Aircraft Plant")
        self.assertEqual(self.live.hum("nosuch", ""), "nosuch")

    def test_no_more_dead_than_the_game_counted(self):
        # v1a85: 1,840 named where 18 were killed. Here the Grunt is the only loss, and our moving Commander none
        self.play("g1")
        self.assertEqual([(d[1], d[3]) for d in self.seen("g1")["deaths"]], [("them", "Grunt")])

    def test_the_keys_icons_show_their_shape_in_both_themes(self):
        """the icons carry black details: tinted with the light theme's ink every one was a black blot (owner, 2026-12-24:
        "light theme has some issues with the unit icons"). A tint of the key is a fixed light one, never the theme's ink"""
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as f:
            page = f.read()
        self.assertIn("swatch(e.c,'#fff')", page)
        self.assertNotRegex(page, r"swatch\([^()]*,I\.fg\)")

    def test_units_are_drawn_with_the_games_own_icons(self):
        """Owner, 2026-12-24, of the shapes drawn before: "i have no idea what is what". Off a package made here: a kind
        whose picture is missing is left out, a file the table does not name is not served, no game installed is no error."""
        import gzip
        import struct
        import urllib.request
        data = os.path.join(self.runs, "bar")
        table = 'armpw = {\n\tbitmap = "icons/raid_0.7.png",\n\tsize = 0.73,\n},\narmno = {\n\tbitmap = "icons/gone.png",\n\tsize = 1,\n},\n'
        os.makedirs(data + "/packages")
        with gzip.open(data + "/packages/a.sdp", "wb") as sdp:
            for i, (name, body) in enumerate((("gamedata/icontypes.lua", table.encode()), ("icons/raid_0.7.png", b"PNG"), ("secret.txt", b"no"))):
                md5 = bytes([i]) * 16
                sdp.write(bytes([len(name)]) + name.encode() + md5 + struct.pack(">II", 0, len(body)))
                os.makedirs(data + "/pool/" + md5.hex()[:2])
                with gzip.open(data + "/pool/%s/%s.gz" % (md5.hex()[:2], md5.hex()[2:]), "wb") as fh:
                    fh.write(body)
        was = self.live.game_files.DATA
        self.addCleanup(setattr, self.live.game_files, "DATA", was)
        self.addCleanup(self.live._ICONS.clear)
        self.live.game_files.DATA = data
        self.live._ICONS.clear()
        self.assertEqual(self.get("/icons.json"), {"armpw": ["raid_0.7.png", 0.73]})
        read = lambda f: urllib.request.urlopen("http://127.0.0.1:%d/icon/%s" % (self.srv.server_address[1], f), timeout=30).read()  # noqa: E731
        self.assertEqual((read("raid_0.7.png"), read("secret.txt"), read("..%2Fsecret.txt")), (b"PNG", b"", b""))
        self.live._ICONS.clear()
        self.live.game_files.DATA = os.path.join(self.runs, "nothing")
        self.assertEqual(self.get("/icons.json"), {})

    def test_the_page_needs_nothing_from_outside(self):
        page = self.live.PAGE() if callable(self.live.PAGE) else self.live.PAGE
        self.assertEqual(re.findall(r"""(?:src|href)=["']?(?:https?:)?//[^"' >]+|url\(["']?https?:[^)]+|@import[^;]+""", page), [])


class OwnersWordsAreKept(unittest.TestCase):
    """CLAUDE.md is shortened by moving, never by dropping (2026-12-23, when its gate list went to the rules history)."""
    ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

    @staticmethod
    def lost(old, now):
        """The quotes of `old` that `now` no longer has, whatever their line breaks and marks."""
        flat = lambda s: re.sub(r"[\s*`]+", " ", s).lower()
        have = flat(now)
        return [q for q in re.findall(r'"([^"]{8,})"', old) if flat(q).strip() not in have]

    def test_no_word_of_the_owner_is_lost(self):
        """Every quote in CLAUDE.md as it was before the move (019477a) and as last committed still stands in it, in the
        README, in the rules history or in the gates page (the README's full gate list moved there on 2026-12-25)."""
        now = "".join(open(os.path.join(self.ROOT, *p.split("/")), encoding="utf-8").read()
                      for p in ("CLAUDE.md", "README.md", "docs/wiki/rules-history.md", "docs/wiki/gates.md"))
        for rev in ("019477a", "HEAD"):
            got = subprocess.run(["git", "show", rev + ":CLAUDE.md"], cwd=self.ROOT, capture_output=True, encoding="utf-8")
            if got.returncode == 0:   # a shallow checkout lacks the older one
                self.assertEqual(self.lost(got.stdout, now), [], rev)
        self.assertEqual(self.lost('"never drop\n  this word"', "x"), ["never drop\n  this word"])


class DamageKeepsItsVictim(unittest.TestCase):
    """The recorder writes a second's damage after the deaths in it (2026-12-23: 18% of the rows had no victim)."""

    def rows(self, only_damage):
        """d_dmg of a small capture: unit 7 is killed at 10 s, its id is given to a new unit in 11 s, hit again at 12 s"""
        import replay_deep
        lines = ["U 0 5 armllt 0 - 0 0 0", "U 30 7 armflea 1 - 0 0 0", "D 310 7 5 armllt 0 laser 0 0",
                 "U 335 7 corak 1 - 0 0 0", "H 10 5 7 laser 75 1 0", "H 12 5 7 laser 40 1 0"]
        with tempfile.TemporaryDirectory() as d:
            raw = os.path.join(d, "x.tsv")
            with open(raw, "w", encoding="utf8") as fh:
                fh.write("\n".join(x.replace(" ", "\t") for x in lines) + "\n")
            db = replay_deep.connect(os.path.join(d, "x.db"))
            try:
                for only in ((False, True) if only_damage else (False,)):
                    replay_deep.ingest(db, "r", raw, *([True] if only else []))
                return db.execute("select sec, att_u, vic_u, dmg from d_dmg order by sec").fetchall()
            finally:
                db.close()

    def test_the_killing_shot_is_the_dead_units(self):
        self.assertEqual(self.rows(False)[0], (10, 0, 1, 75.0))

    def test_a_reused_id_is_the_new_units(self):
        self.assertEqual(self.rows(False)[1], (12, 0, 2, 40.0))

    def test_redone_alone_it_is_the_same(self):
        self.assertEqual(self.rows(True), self.rows(False))


class GoneClose(unittest.TestCase):
    """The forecast of how long a raided extractor stays gone is closed against its own target's death."""

    def test_a_party_is_paired_with_its_own_targets_death(self):
        """One rebuilt after 200 s, one never (cut at the game's end), one party whose target lived."""
        import gone_close
        life = [[100, 100, 0, 60, "1"], [100, 100, 260, None, "1"], [900, 900, 0, 80, "1"], [500, 500, 0, None, "1"]]
        sent = [(50, 110, 100, 30), (70, 900, 900, 30), (90, 500, 500, 30)]
        self.assertEqual(gone_close.pairs(sent, life, 1080, 100), [(50, 30, 200), (70, 30, 1000)])

    def test_a_party_to_empty_ground_is_counted(self):
        """v1a90: four parties in a row at spots that never held one; a spot rebuilt later is empty too."""
        import gone_close
        life = [[100, 100, 0, None, "1"], [500, 500, 90, None, "1"], [900, 900, 0, 20, "1"]]
        sent = [(50, 100, 110, 30), (50, 500, 500, 30), (50, 900, 900, 30), (50, 2000, 0, 30)]
        self.assertEqual(gone_close.stood(sent, life, 100), 1)

    def test_two_parties_share_no_death(self):
        """The death goes to the party sent last before it, and to no second one."""
        import gone_close
        got = gone_close.pairs([(10, 0, 0, 30), (40, 0, 0, 90)], [[0, 0, 0, 60, "1"]], 1060, 100)
        self.assertEqual(got, [(40, 90, 1000)])


class OwnCore(unittest.TestCase):
    """A test game is never held on the one core the owner's game runs on (v1a91: 0.3 frames a second beside it)."""

    def test_the_main_thread_is_named_a_core_that_is_not_the_last(self):
        import run_match
        self.assertEqual(run_match.own_core(16), "SetCoreAffinity = 256\n")
        self.assertEqual(run_match.own_core(1), "SetCoreAffinity = 1\n")
        # the engine reads 32 bits: more cores may not overflow it to 0, which means its own pin again
        self.assertEqual(run_match.own_core(64), "SetCoreAffinity = 65536\n")

    def test_a_game_is_started_with_it(self):
        import inspect
        import run_match
        self.assertIn("f.write(own_core(", inspect.getsource(run_match))


class ArmyCommanded(unittest.TestCase):
    """The install check's army: a party sent counts, one that ended or a look that sent nobody doesn't"""

    def test_parties_sent(self):
        import e2e
        sent = '[ANV-RAIDP] f=10567 sent n=2 of 2 to (5920,8816) v=0.0'
        self.assertEqual(e2e.parties_sent([sent, '[ANV-RAIDP] f=10567 end n=1 at (2516,3242)']), 1)
        self.assertEqual(e2e.parties_sent(['[ANV-RAIDP] f=60 none: free=4', '[ANV-RAIDP] f=9 blind']), 0)


class OneHeadlessGame(unittest.TestCase):
    """The short game after an install waits for a headless game of ours, never for the owner's own (2026-12-23: be33501
    could not be checked while the owner played)."""

    def test_a_replay_is_never_built_from_edited_code(self):
        """f9ea145's check said 9 of 10: its replay was built from a core-rs edited after the install"""
        import subprocess
        import tempfile
        import e2e
        with tempfile.TemporaryDirectory() as d:
            git = lambda *a: subprocess.run(['git', '-c', 'user.name=t', '-c', 'user.email=t@t', *a], cwd=d, check=True,
                                            capture_output=True)
            git('init')
            with open(os.path.join(d, 'a.rs'), 'w') as f:
                f.write('1')
            git('add', '.')
            git('commit', '-m', 'a')
            self.assertFalse(e2e.edited(d))
            with open(os.path.join(d, 'a.rs'), 'w') as f:
                f.write('2')
            self.assertTrue(e2e.edited(d))

    def test_the_owners_game_is_no_reason_to_wait(self):
        import e2e
        self.assertFalse(e2e.engine_of_ours("\nBeyond-All-Reason.exe  17944 Console\nspring.exe  10512 Console\n"))

    def test_a_headless_game_is(self):
        import e2e
        self.assertTrue(e2e.engine_of_ours("\nspring.exe  10512 Console\nspring-headless.exe  4312 Console\n"))


class ABlockedDoorIsTold(unittest.TestCase):
    """A lab's way out built on refuses the version (the owner's Angel Crossing game, 2026-12-24: "AGAIN YOUR T2 LAB IS
    BLOCKED"); a wall gone up elsewhere is not this fault."""

    def fails(self, line):
        """The gates that fail on this one log line, with their seconds."""
        w = stop_gates.Watch()
        w.against = lambda secs: ("-", True)
        w.feed("[t=00:00:01.0][f=0018840] Skirmish AI <Anarva>: " + line + "\n")
        return {k: v["secs"] for k, v in w.fails.items() if k == "door"}

    def test_a_guard_in_a_labs_door_is_told(self):
        self.assertEqual(self.fails("[ANV-DOOR] f=18840 u=9 corllt at (6016,6544) stands in a lab's door: builder=4"), {"door": 628})

    def test_a_wall_elsewhere_is_not(self):
        self.assertEqual(self.fails("[ANV-WALL] f=18840 u=9 corllt at (6016,6544) walls ground in"), {})


class OnlyTheHarnessLoads(unittest.TestCase):
    """BAR's interface widgets are off in our games, also when the game is played from another checkout than the one its
    record goes to (v1a99: all 247 loaded, LuaUI full at 27:16, no result told); the harness stays on."""

    def test_the_games_beside_this_one_tell_the_widgets(self):
        import run_match
        with tempfile.TemporaryDirectory() as d:
            before = os.path.join(d, "runs", "a", "g00", "LuaUI", "Config")
            os.makedirs(before)
            with open(os.path.join(before, "BYAR.lua"), "w", encoding="utf8") as f:
                f.write('return {\n\torder = {\n\t\t["A Widget Of Nobody"] = 7,\n\t\t["AI Test Harness"] = 3,\n\t},\n}\n')
            out = os.path.join(d, "runs", "b", "g00")
            run_match.seed_widgets(out)
            with open(os.path.join(out, "LuaUI", "Config", "BYAR.lua"), encoding="utf8") as f:
                text = f.read()
        self.assertIn('["A Widget Of Nobody"] = 0', text)
        self.assertIn('["AI Test Harness"] = 1', text)
        self.assertNotIn('["AI Test Harness"] = 0', text)


class AStoppedGameNamesItsCause(unittest.TestCase):
    """The HUNG note blamed the AI for v1a99, whose interface was out of memory. A log without that still names the AI."""

    def cause(self, line):
        """What the note says of a game whose log ends with this line"""
        import run_match
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "infolog.txt"), "w", encoding="utf8") as f:
                f.write(line + "\n")
            return run_match.hung_in(d)

    def test_a_full_interface_is_named(self):
        self.assertIn("LuaUI", self.cause(
            "[t=00:20:37.1][f=0049088] Fatal: [spring_lua_alloc_log_error][handle=LuaUI][OOM] synced=0"))

    def test_else_it_is_the_ai(self):
        self.assertIn("AI's update", self.cause("[ANV-GO] f=9 u=1 armmex@1,2 v=3 t=4"))


class EachTeamHasItsLabs(unittest.TestCase):
    """The gate `duplab` counts each allied team's labs alone: four allies with an Aircraft Plant each read as one team with
    a second at 0:57 (v1a99, 4v4 on Salt Reef). A second lab of one team is still told."""

    def fails(self, *teams):
        """Whether `duplab` fails when each of these teams finishes an Aircraft Plant, one after the other"""
        w = stop_gates.Watch()
        w.against = lambda secs: ("-", True)
        w.f = {"legap": dict(fac=True, static=True, builder=True, tl=1)}
        w.feed("".join(f"[t=00:00:01.0][f=0000745] Skirmish AI <Anarva>: [ANV] built legap t={24 + i}s @t{t}\n"
                       for i, t in enumerate(teams)))
        return "duplab" in w.fails

    def test_one_for_each_team_is_no_second(self):
        self.assertFalse(self.fails(3, 1, 0, 2))

    def test_a_teams_second_is_told(self):
        self.assertTrue(self.fails(3, 1, 3))


class SentBlind(unittest.TestCase):
    """v1a256 29:27: 69 fighters sent at a spot forecast to hold an extractor, and it was empty. One sent at what was seen passes"""

    def test_a_guess_is_told_and_a_building_seen_is_not(self):
        told = []
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        line = "[ANV-RAIDB] f=9000 party of 69 weighed worth=900 loss=2 spot=%s: took=0 lost=0; all so far"
        stop_gates.blindraid(w, line % "known")
        self.assertEqual(told, [])
        for spot in ("empty", "unseen", "held"):
            stop_gates.blindraid(w, line % spot)
        self.assertEqual(told, [("blindraid", 300)] * 3)


class RaidsAreClosed(unittest.TestCase):
    """Every raid party's forecast is closed: the ones that died to the last unit never were (cor_n59_0-7, 51 of 178)."""

    def fails(self, *lines):
        """What `raids_closed` tells of these log lines."""
        told = []
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        stop_gates.raids_closed(w, "\n".join(lines))
        return told

    def calls(self, *lines):
        """What `calls_end` tells of these log lines."""
        told = []
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        stop_gates.calls_end(w, "\n".join(lines))
        return told

    def test_calls_home_that_never_end_are_told(self):
        """v1a249: 61 calls home and none over. One call still on, or calls of which one ended (v1a247: 57 of 68), pass"""
        call = "[ANV-HOME] f=%d 4 ordered to (8544,2816) units=[1, 2, 3, 4]"
        self.assertEqual(self.calls(call % 300, call % 900), [("kepthome", 30)])
        self.assertEqual(self.calls(call % 300), [])
        self.assertEqual(self.calls(call % 300, call % 900, "[ANV-HOME] f=960 over at (1,2), 4 still on it: dead"), [])

    def test_a_party_that_died_unclosed_is_told(self):
        self.assertEqual(self.fails("[ANV-RAIDP] f=300 sent n=2 of 9 to (1,2)", "[ANV-RAIDP] f=900 sent n=1 of 9 to (3,4)"),
                         [("unclosed", 30)])

    def test_closed_parties_and_the_last_one_out_pass(self):
        self.assertEqual(self.fails("[ANV-RAIDP] f=300 sent n=2 of 9 to (1,2)", "[ANV-RAIDP] f=600 end: the party is dead",
                                    "[ANV-RAIDB] f=600 party of 2 weighed", "[ANV-RAIDP] f=700 none: free=1",
                                    "[ANV-RAIDP] f=900 sent n=1 of 9 to (3,4)"), [])

    def test_a_unit_sent_to_two_teams_goals_is_told(self):
        """v1a202 f=17287: three teams sent the same units to the side's one goal in one frame."""
        a, b = "[ANV-RAIDP] f=300 sent n=2 of 9 to (1,2) units=[7, 8] @t0", "[ANV-RAIDP] f=300 sent n=2 of 9 to (3,4) units=[8, 9] @t1"
        self.assertEqual(self.fails(a, b), [("apart", 10)])

    def test_two_teams_parties_of_their_own_pass(self):
        """The opposite cases: other units, and a unit sent on once the first goal is over."""
        a = "[ANV-RAIDP] f=300 sent n=2 of 9 to (1,2) units=[7, 8] @t0"
        self.assertEqual(self.fails(a, "[ANV-RAIDP] f=300 sent n=1 of 9 to (3,4) units=[9] @t1"), [])
        self.assertEqual(self.fails(a, "[ANV-RAIDB] f=600 party of 2 weighed @t0",
                                    "[ANV-RAIDP] f=700 sent n=1 of 9 to (3,4) units=[8] @t1"), [])


class BombersLearn(unittest.TestCase):
    """The gate `bombed` on v1a96's runs: bombers sent one after another into guns the forecast never learned of."""

    def fails(self, *ends):
        """What `bombed` tells of runs of one bomber of 226 metal at an extractor worth 61: each `end` is (gone, left)."""
        told, lines = [], []
        for i, (gone, left) in enumerate(ends):
            lines.append(f"[ANV-BOMB] f={i * 900 + 300} send armmex#{i} at (1,2) n=1 members=9{i} worth=61 loss=2 lost_out=0.00 hp=169 pass=560 rate=2.1 @t0")
            lines.append(f"[ANV-BOMB] f={i * 900 + 900} end #{i} gone={gone} left={left}/1 s=20 worth=61 loss=2 value=226 known=0 unseen=0 rate=0.0 @t0")
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        stop_gates.bombed(w, "\n".join(lines))
        return told

    def test_bombers_fed_one_by_one_are_told(self):
        self.assertEqual(self.fails(("true", 0), ("false", 0)), [("bombed", 30)])

    def test_one_run_lost_or_runs_that_pay_pass(self):
        self.assertEqual(self.fails(("false", 0)), [])
        self.assertEqual(self.fails(*[("true", 1)] * 4, ("true", 0)), [])

    def test_a_real_game_without_truth_closes(self):
        r, = bomb_close.runs("[ANV-BOMB] f=300 send corllt#5 at (1,2) n=2 members=7,8 worth=102 loss=80 lost_out=0.17 hp=650 pass=560 rate=1.6 @t1\n"
                             "[ANV-BOMB] f=900 end #5 gone=false left=0/2 s=20 worth=102 loss=80 lost_out=0.17 hp=650 pass=560 @t1")
        self.assertEqual((r["lost"], r["gone"], r["value"]), (2, False, None))


class AlliesShare(unittest.TestCase):
    """The gate `unshared` on v1a97's stores: one team with nothing beside an ally whose store was full."""

    def log(self, *stores):
        """A game of two of our teams and one of BARb's, a look a minute: each store is (ours, the ally's) of 650 metal"""
        out = ["[ANV-SIM] f=150 @t2", "[ANV-SIM] f=150 @t3"]
        for i, (a, b) in enumerate(stores, 1):
            for team, m in ((2, a), (3, b), (5, 0)):
                out.append(f"[HARNESS] stats f={i * 1800} dead=false team={team} units=9 army_m=0 static_m=0 m_inc=8.0 e_inc=90 "
                           f"m={m}/650 e=300/900 killed_m=0")
        return "\n".join(out)

    def fails(self, *stores):
        """What `unshared` tells of those looks"""
        told = []
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        stop_gates.unshared(w, self.log(*stores))
        return told

    def test_a_team_left_empty_beside_a_full_ally_is_told(self):
        self.assertEqual(self.fails((0, 649), (3, 650)), [("unshared", 120)])
        self.assertEqual(self.fails((0, 600), (5, 590)), [("unshared", 120)], "full before its next round")

    def test_one_look_or_an_ally_with_room_passes(self):
        self.assertEqual(self.fails((0, 649), (200, 650), (0, 650)), [])
        self.assertEqual(self.fails((0, 300), (0, 300)), [])
        self.assertEqual(self.fails((300, 650), (300, 650)), [], "BARb's empty store is not ours to fill")

    def test_a_gift_the_giver_needed_after_all_is_told(self):
        gift = "[ANV-TEAM] f=1900 send m=400 to=3 price=5.00 ours=1.00 lack=500 spare=400 ~team.rs:1 @t2"
        self.assertEqual([s["x"] for s in share_close.regrets(self.log((400, 0), (0, 300)) + "\n" + gift)], [400])
        self.assertEqual(share_close.regrets(self.log((400, 0), (90, 300)) + "\n" + gift), [])


class SpotsShared(unittest.TestCase):
    """The gate `nomex` on v1a101's opening: team 2 without an extractor beside team 3."""

    def fails(self, *looks):
        """What `nomex` tells of our teams 2 and 3 and BARb's 5 holding `looks` extractors, a minute apart"""
        out = ["[ANV-SIM] f=150 @t2", "[ANV-SIM] f=150 @t3"]
        for i, held in enumerate(looks):
            out += [f"[HARNESS] tech f={1800 * i} team={t} lab=0/0/0 mex={n}/0 conv=0/0 fus=0" for t, n in zip((2, 3, 5), held)]
        told = []
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        stop_gates.nomex(w, "\n".join(out))
        return told

    def test_a_team_without_one_beside_an_ally_with_several_is_told(self):
        self.assertEqual(self.fails((0, 0, 0), (0, 2, 3), (0, 3, 3)), [("nomex", 120)])

    def test_a_late_first_one_a_lost_one_and_the_enemys_pass(self):
        self.assertEqual(self.fails((0, 0, 0), (0, 2, 3), (1, 3, 3)), [])
        self.assertEqual(self.fails((0, 0, 0), (1, 2, 3), (0, 3, 3)), [])
        self.assertEqual(self.fails((0, 0, 0), (0, 1, 3), (0, 1, 3)), [])


class Opening(unittest.TestCase):
    """The gate `opening` on v1a164's: each of four teams' own first extractors, counted as one player's four."""

    def fails(self, *begun):
        """How often `opening` fails on (team, building) begun in this order"""
        w = stop_gates.Watch.__new__(stop_gates.Watch)
        w.begun, told = {}, []
        w.fail = lambda gate, secs, what, evidence: told.append(evidence)
        for i, (team, u) in enumerate(begun):
            w.opening(u, 10 * i, team)
        return told

    def test_allies_first_extractors_are_not_one_players(self):
        self.assertEqual(self.fails(*[(t, "legmex") for t in ("@t0", "@t1", "@t2", "@t3") for _ in range(3)]), [])

    def test_one_teams_fourth_before_three_others_is_told(self):
        got = self.fails(("@t0", "legsolar"), *[("@t1", "legmex")] * 4)
        self.assertEqual(len(got), 1)
        self.assertTrue(got[0].startswith("@t1: legmex"), got)
        self.assertEqual(len(self.fails(*[("", "legmex")] * 4)), 1)
        self.assertEqual(self.fails(*[("", "legsolar")] * 3, *[("", "legmex")] * 4), [])


class SlowLab(unittest.TestCase):
    """The gate `slowlab` on v1a97's first advanced lab: 118 s forecast, done after 390."""

    def fails(self, done, last=30000, secs=118.3):
        """What `slowlab` tells of a lab sent for at frame 17434 and done at frame `done`, our last line at `last`"""
        out = [f"[f=0017434] [ANV-GO] f=17434 u=11368 legaap@1368,1608 v=891 t={secs} @t2",
               f"[f={last:07}] [ANV-SIM] f={last} @t2"]
        if done:
            out.insert(1, f"[f={done:07}] [ANV] built legaap t={done // 30}s @t2")
        told = []
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        stop_gates.slowlab(w, "\n".join(out))
        return told

    def test_a_lab_over_twice_its_forecast_is_told(self):
        self.assertEqual(self.fails(29144), [("slowlab", 817)])
        self.assertEqual(self.fails(None), [("slowlab", 817)])

    def test_one_in_time_and_a_team_gone_before_pass(self):
        self.assertEqual(self.fails(24000), [])
        self.assertEqual(self.fails(None, last=20000), [])


class AlliesHelp(unittest.TestCase):
    """The gate `deserted` on v1a98's 16:00-17:00: team 1's base fell beside three allies' armies."""

    def log(self, *extra, army=2545, kept=315):
        """Two of our teams and one of BARb's at two looks; team 1 goes from 1,381 metal of buildings to `kept`"""
        out = ["[ANV-SIM] f=150 @t1", "[ANV-SIM] f=150 @t2",
               "[ANV-GO] f=900 u=5 armmex@3300,900 v=1 t=5 @t1", "[ANV-GO] f=900 u=6 armmex@500,4700 v=1 t=5 @t2"]
        for f, one in ((28800, 1381), (30600, kept)):
            for team, a, s in ((1, 0, one), (2, army, 3454), (5, 9000, 9000)):
                out.append(f"[HARNESS] stats f={f} dead=false team={team} units=9 army_m={a} static_m={s} m_inc=8.0 e_inc=90")
        return "\n".join(out + list(extra))

    def fails(self, text):
        """What `deserted` tells of it"""
        told = []
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        stop_gates.deserted(w, text)
        return told

    def test_a_base_that_falls_beside_an_allys_army_is_told(self):
        self.assertEqual(self.fails(self.log()), [("deserted", 1020)])
        far = "[ANV-TEAM] f=29000 help #9 corak at (510,4690) n=2 ~army.rs:1 @t1"
        self.assertEqual(self.fails(self.log(far)), [("deserted", 1020)], "help for another team is not help for this one")

    def test_help_sent_a_small_army_or_a_small_loss_passes(self):
        came = "[ANV-TEAM] f=29000 help #9 corak at (3310,950) n=2 ~army.rs:1 @t2"
        self.assertEqual(self.fails(self.log(came)), [])
        self.assertEqual(self.fails(self.log(army=300)), [])
        self.assertEqual(self.fails(self.log(kept=900)), [])

    def test_a_raider_helped_against_is_closed_by_its_death(self):
        came = "[ANV-TEAM] f=29000 help #9 corak at (3310,950) n=2 ~army.rs:1 @t2"
        dead = "[ANV] killed corak t=970s at=(3300,900) f=29120 u=9 ~mod.rs:1 @t2"
        h, = help_close.helps(self.log(came, dead))
        self.assertEqual((h["by"], h["to"], h["died"]), (2, 1, 29120))
        self.assertIsNone(help_close.helps(self.log(came))[0]["died"])

    def test_help_sent_after_the_fall_is_no_help(self):
        """v1a99: team 1's base fell from 20:14, the one unit went at 20:46"""
        lost = [f"[ANV] lost armsolar t={s}s by=corthud at=(3300,900) ~mod.rs:1 @t1" for s in (970, 980, 990)]
        late = "[ANV-TEAM] f=30300 help #9 corak at (3310,950) n=1 ~army.rs:1 @t2"
        self.assertEqual(self.fails(self.log(*lost, late)), [("deserted", 1020)])
        self.assertEqual(self.fails(self.log(*lost, late.replace("30300", "29200"))), [])


class TeamLogs(unittest.TestCase):
    """A practice game keeps each allied team's lines in a log of its own: all of them are read (sim lab1_ac told none of
    the seven constructors team 3 asked for)"""

    def test_every_teams_log_is_read(self):
        import tempfile
        import team_logs
        with tempfile.TemporaryDirectory() as d:
            g = os.path.join(d, "g00")
            os.mkdir(g)
            for name, line in (("infolog.txt", "a@t0"), ("infolog_t3.txt", "b@t3")):
                with open(os.path.join(g, name), "w", encoding="utf8") as f:
                    f.write(line)
            self.assertEqual(team_logs.read(d).split(), ["a@t0", "b@t3"])
            self.assertEqual(team_logs.read(g).split(), ["a@t0", "b@t3"])


class SharedLab(unittest.TestCase):
    """The gate `loner` on v1a99's advanced labs: team 3 had begun one by 10:00, team 0 began its own at 13:00."""

    BUILT = ["[ANV-FRAMES] f=18000 n=1 legaap@2072,7608:0.08:2668:3 @t3", "[ANV] built legavp t=967s @t0",
             "[ANV-FRAMES] f=23400 n=1 legavp@1048,4792:0.10:2242:6 @t0", "[ANV] built legaap t=1081s @t3"]
    BUY = "[ANV-TEAM] f=27000 buy legacv from=2 lab=#40 net=900 worth=1.20 wait=20 ~team.rs:1 @t0"

    def fails(self, *lines):
        """What `loner` tells of them"""
        told = []
        w = type("W", (), {"fail": lambda _, gate, secs, what, evidence: told.append((gate, secs))})()
        stop_gates.loner(w, "\n".join(lines))
        return told

    def test_an_advanced_lab_beside_an_allys_never_asked_is_told(self):
        self.assertEqual(self.fails(*self.BUILT), [("loner", 967)])

    def test_one_lab_or_an_ally_asked_first_passes(self):
        self.assertEqual(self.fails(*self.BUILT[:2]), [])
        # both begun within one minute's list: neither could have waited for the other
        self.assertEqual(self.fails(*self.BUILT[:2], self.BUILT[2].replace("23400", "18000"), self.BUILT[3]), [])
        self.assertEqual(self.fails(*self.BUILT, self.BUY), [])

    def test_an_order_is_closed_by_the_constructor_it_brought(self):
        got = "[ANV-TEAM] f=28500 got legacv #77 after=50 ~team.rs:1 @t0"
        self.assertEqual(lab_close.orders(self.BUY + "\n" + got)[0]["took"], 50)
        self.assertIsNone(lab_close.orders(self.BUY)[0]["took"])


class GatesToldOnce(unittest.TestCase):
    """One report of every gate (owner, 2026-12-23: "consolidate the gates, tests and claude.md"): two tools told every
    stop-gate fault twice, and the decision gate judged every map's games by Comet Catcher's winners."""

    def test_what_refuses_and_what_is_work(self):
        f = lambda gate, secs, **k: dict(gate=gate, secs=secs, when=stop_gates.clock(secs), what=gate, evidence="e", **k)  # noqa: E731
        early, late = (["to 0:05", "a"], True), (["to 9:00", "b"], True)
        faults = [f("spill", 5, tool="stop", compare=early), f("idle", 540, tool="stop", compare=late), f("idle", 60),
                  f("site", 60), f("site", 70), f("flip", 80), f("blind", 0), f("blind", 0)]
        lines, no = gates.report(faults, {"site": 2})
        self.assertTrue(no)
        gate = lambda word: [ln.split("]")[0].split("[")[1] for ln in lines if ln.startswith(word)]  # noqa: E731
        self.assertEqual(sorted(gate("REFUSES")), ["flip", "idle", "spill"])   # the decision gate's own `idle` is work
        self.assertEqual(gate("work"), ["idle", "site"])                       # the furthest above its bar first
        self.assertEqual([ln for ln in lines if ln.startswith("to ")], ["to 9:00"])   # one table, the last failure's
        self.assertIn("not judged, no input in the record: 2", lines)
        # and the opposite: work alone refuses nothing, a stop gate that could not judge is no pass
        self.assertFalse(gates.report([f("site", 60), f("blind", 0)], {})[1])
        self.assertTrue(gates.report([f("blind", 0, tool="stop")], {})[1])

    def test_a_game_is_judged_by_its_own_maps_winners(self):
        asked = []
        with tempfile.TemporaryDirectory() as d:
            log = os.path.join(d, "infolog.txt")
            open(log, "w").close()
            with open(os.path.join(d, "script.txt"), "w") as fh:
                fh.write("[GAME]\n{\nMapName=Mariposa Island v2.4.1;\n}\n")
            was = stop_gates.check
            stop_gates.check = lambda path, mapname=stop_gates.MAP, back=False: asked.append(mapname) or []
            try:
                decision_gate.faults(log)
            finally:
                stop_gates.check = was
            self.assertEqual(asked, ["Mariposa Island v2.4.1"])
            os.remove(os.path.join(d, "script.txt"))
            self.assertEqual(stop_gates.map_of(d), stop_gates.MAP)   # a memory game has no start script

    def test_every_gate_is_in_the_readme(self):
        """owner: "LIST ALL THE GATES IN THE FUCKING README"; one list, in *Every gate*: short in the README,
        with its numbers and reasons in docs/wiki/gates.md; every gate stands in both"""
        root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
        read = lambda *p: open(os.path.join(root, *p), encoding="utf-8").read()  # noqa: E731
        listed = lambda t: {g for ln in t.splitlines() if ln.startswith("|")  # noqa: E731
                            for g in re.findall(r"`([a-z0-9-]+)`", ln.split("|")[1])}
        short = listed(re.split(r"\n##+ ", read("README.md").split("### Every gate")[1])[0])
        full = listed(read("docs", "wiki", "gates.md").split("\n## Every gate")[1].split("\n## ")[0])
        code = set(stop_gates.GATES) | set(decision_gate.ZERO)
        for t in ("decision_gate.py", "issue_gates.py"):
            code |= set(re.findall(r"""\badd\(\s*["']([a-z0-9-]+)["']""", read("tools", t)))
        code -= {"orders", "army"}   # families inside the tool, each fault renamed to its gate (`re-order`, `flip`, ...)
        self.assertEqual(sorted(code - short), [], "README.md")
        self.assertEqual(sorted(code - full), [], "docs/wiki/gates.md")


class OldPracticeGamesArePruned(unittest.TestCase):
    """practice games filled the owner's disk (2026-12-24, 8 GB left): the oldest go, and nothing that is no game"""

    def test_the_oldest_go_and_the_rest_stays(self):
        import prune_sims
        with tempfile.TemporaryDirectory() as root:
            for i, (name, sub) in enumerate([("old", "g00"), ("mid", "g00"), ("new", "g00"), ("gate", "g00"), ("tape", "x")]):
                os.makedirs(os.path.join(root, name, sub))
                with open(os.path.join(root, name, sub, "infolog.txt"), "wb") as f:
                    f.write(b"x" * 1000)
                os.utime(os.path.join(root, name), (1000 + i, 1000 + i))
            names = lambda limit: [os.path.basename(p) for p in prune_sims.over(root, limit)]
            self.assertEqual(names(2000), ["old"])
            self.assertEqual(names(0), ["old", "mid", "new"])
            self.assertEqual(names(3000), [])


class Spent(unittest.TestCase):
    """`spent`: where each side's metal went"""

    def test_the_dead_and_the_unfinished_are_counted_at_what_was_put_in(self):
        """A tower half built, a fighter that fell and one that stands; a death after the look and a Commander stay out"""
        import spent
        flags = {"corllt": 2, "armpw": 3, "armcom": 11, "armmex": 0, "armlab": 12, "armck": 9, "armnanotc": 8}
        price = {"corllt": 100, "armpw": 50, "armcom": 2700, "armmex": 50, "armlab": 500, "armck": 120, "armnanotc": 230}
        snap = [(False, 4, "corllt", 2, 0, 0, 100, 50), (True, 0, "armpw", 3, 0, 0, 10, 100), (True, 0, "armcom", 11, 0, 0, 100, 100)]
        deaths = [(200, 7, True, 0, "armpw", 0, 0, 100, 9, "corllt"), (400, 8, True, 0, "armpw", 0, 0, 100, 9, "corllt")]
        self.assertEqual(spent.spent(snap, deaths, 300, price, flags), {"towers": [[0, 50], [0, 0]], "fighters": [[100, 0], [50, 0]]})
        self.assertEqual([spent.group(k, flags[k]) for k in ("armmex", "armlab", "armck", "armnanotc")],
                         ["extractors", "labs", "constructors", "construction turrets"])


class WayClose(unittest.TestCase):
    """`way_close`: the danger told of a builder's way against the builders that died on it"""

    def test_told_and_died_are_set_side_by_side(self):
        """A walk told as deadly whose builder died, one told as safe that arrived, and a line that is no closed walk"""
        import way_close
        log = ["x [ANV-WAY] f=13650 u=9 from=9962 secs=121 walked=90 told=0.700 died=1 @t2",
               "x [ANV-WAY] f=300 u=4 from=0 secs=10 walked=10 told=0.000 died=0 @t0", "x [ANV-WALK] f=300 u=4 died=1"]
        walks = way_close.read(log)
        self.assertEqual(walks, [(2, 121.0, 90.0, 0.7, 1), (0, 10.0, 10.0, 0.0, 0)])
        name, n, secs, told, died = way_close.rows(walks)[-1]
        self.assertEqual((name, n, secs, died), ("told 0.50-1.00", 1, 90.0, 1))
        self.assertAlmostEqual(told, 0.8955, places=3)

    def test_a_walk_broken_off_is_charged_what_it_walked(self):
        """v1a145 to v1a153: walks broken off were charged their whole way. A tenth walked is a tenth of the danger; the
        opposite, one walked to its end, is charged all of it"""
        import way_close
        whole = way_close.charged((0, 100.0, 100.0, 0.5, 0))
        self.assertAlmostEqual(way_close.charged((0, 100.0, 10.0, 0.5, 0)), whole / 10)
        self.assertAlmostEqual(whole, 0.6931, places=3)


class ReclaimClose(unittest.TestCase):
    """`reclaim_close`: the death told of a builder at a wreck against the builders that died there"""

    @staticmethod
    def line(f, u, dies):
        return (f"x [ANV-RECLAIM] f={f} u={u} feature 7 at (1,2) v=9 t=10 rate=1 over energy rate=1 [walk=2 reclaim=8 foe=5 "
                f"ours=1 kept=132/140 deny=0 risk=5 dies={dies} at=0.1 way=0.0 fire=0.0 unseen=0.0 army_d=0 raise=-] @t0")

    def test_told_and_died_are_set_side_by_side(self):
        """One that died at its wreck, one that lived; a death after the job's time is not this job's"""
        import reclaim_close as rc
        dead = rc.deaths(["F 1", "D 120 5 0 corck 1 2 100 - - -", "D 900 6 0 corck 1 2 100 - - -"])
        js = rc.jobs([self.line(0, 5, "0.80"), self.line(0, 6, "0.05")], dead)
        self.assertEqual(js, [(0.8, 10, 4.0, 1, 132), (0.05, 10, 10.0, 0, 132)])
        self.assertEqual([(r[0], r[4]) for r in rc.rows(js)], [("told 0.00-0.10", 0), ("told 0.75-1.00", 1)])

    def test_a_job_changed_is_charged_what_it_lasted(self):
        """A builder given other work after 5 of 10 s, killed at that work: half the danger told, and no death here"""
        import reclaim_close as rc
        js = rc.jobs([self.line(0, 5, "0.50"), "x [ANV-PICK] f=150 u=5 armck -> tower @t0"], {5: 240})
        self.assertEqual(js[0][2:4], (5.0, 0))
        self.assertAlmostEqual(rc.charged(js[0]), 0.3466, places=3)

    def test_a_repair_sent_with_no_danger_told_is_counted(self):
        """v1a165 #16570 walked 54 s to an extractor with no danger told, as 394 repairs in two games. The opposite: one
        with its danger told is closed, and a guarded one lasts until its builder's death"""
        import reclaim_close as rc
        old = "x [ANV-REPAIR] f=13637 u=1 corcv repairs #28463 cormex worth=45 in 15 s + walk 54 s rate=0.65 hurt=2 @t2"
        new = "x [ANV-REPAIR] f=0 u=2 corck guards #9 cormex worth=45 in 5 s + walk 5 s dies=0.20 rate=0.65 hurt=2 @t2"
        self.assertEqual(rc.untold([old, new]), 1)
        self.assertEqual(rc.jobs([old, new], {2: 900}, mends=True), [(0.2, 10, 30.0, 1, 45)])


class PublishedPictures(unittest.TestCase):
    """A picture other pages link to keeps its name: ca52d8c removed four on 2026-12-25 and broke the owner's profile page"""

    LINKED = ("heatmap_comet_catcher_final.png", "heatmap_comet_catcher.gif", "heatmap_feast_of_final.png",
              "replay_research_final.png")

    def test_none_is_gone(self):
        import re
        root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
        with open(os.path.join(root, "README.md"), encoding="utf-8") as fh:
            shown = re.findall(r"\]\(docs/([\w.-]+\.(?:gif|png))\)", fh.read())
        self.assertTrue(shown)
        for name in (*self.LINKED, *shown):
            self.assertTrue(os.path.exists(os.path.join(root, "docs", name)), name)

    def test_the_film_keeps_the_legend(self):
        """docs/our_game.gif had marks nobody explained (owner, 2026-12-27): the page's ?film view hides sections, never the map's key"""
        import re
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as fh:
            hidden = re.search(r"\.film :is\(([^)]*)\)\{display:none\}", fh.read())
        self.assertTrue(hidden)
        for shown in ("#mapkey", "#field", "#mapsec", "#now", "#player"):
            self.assertNotIn(shown, hidden.group(1).split(","))


class Watch(unittest.TestCase):
    """`watch`: what a person looking at the map would notice, and a report that opens with it"""

    FLAT = (9000, 9000, 4500, [[50, 50], [50, 50]])

    def game(self, guard):
        """Three looks at a game on flat ground, us in the north. An extractor at the left edge falls between the last two
        with a raider beside it; ten Blitzes stand at (guard)"""
        coms = [(True, 0, "armcom", 11, 4000, 1000, 100, 100), (True, 1, "armcom", 11, 5000, 1000, 100, 100),
                (False, 4, "corcom", 11, 1000, 8000, 100, 100), (False, 5, "corcom", 11, 8000, 8000, 100, 100)]
        army = [(True, 0, "armflash", 3, guard[0] + i, guard[1], 100, 100) for i in range(10)]
        raid = [(False, 4, "corak", 3, 500, 2100, 100, 100)]
        mex = [(True, 1, "armmex", 0, 500, 2000, 100, 100)]
        return [0, 150, 300], [coms + army + raid + mex, coms + army + raid + mex, coms + army + raid], self.FLAT

    COST = {"armcom": 2700, "corcom": 2700, "armflash": 110, "corak": 50, "armmex": 50}

    def test_an_empty_side_and_a_crowd_are_named(self):
        """v1a160: 54 of 91 fighters in one crowd and the left edge empty, which the owner saw and no report said"""
        import watch
        text = "\n".join(watch.findings(*self.game((4500, 1500)), self.COST, every=5)[0])
        self.assertIn("On average 100% of our fighters stood in one crowd", text)
        self.assertIn("The left third of our half had fighters of theirs and none of ours", text)
        self.assertIn("1 of the 1 buildings we lost to them had no fighter of ours", text)

    def test_a_guarded_side_is_not_called_empty(self):
        """The opposite: the same extractor falls beside our ten Blitzes, so nobody may say that no one stood there"""
        import watch
        text = "\n".join(watch.findings(*self.game((700, 1900)), self.COST, every=5)[0])
        self.assertNotIn("none of ours", text)
        self.assertIn("0 of the 1 buildings we lost to them had no fighter of ours", text)
        self.assertIn("at 1 ours near were at least as strong", text)

    TRACK = ("F\t60\nU\t1\t0\tarmflash\t100\t100\t100\t10\t500,100\nU\t2\t4\tcorak\t900\t100\t100\t0\t-\n"
             "F\t120\nU\t1\t0\tarmflash\t300\t100\t100\t20\t#2\n"
             "D\t150\t1\t0\tarmflash\t300\t100\t100\t2\t4\tcorak\nD\t300\t2\t4\tcorak\t900\t100\t100\t-\t-\t-\n"
             "D\t330\t3\t1\tarmmex\t8000\t100\t100\t2\t4\tcorak\nD\t3000\t5\t0\tarmflash\t300\t100\t100\t-\t-\t-\nF\t3000\n")

    def test_deaths_near_in_time_and_place_are_one_fight(self):
        """The Blitz and the Grunt fell in one fight; the extractor far off and the Blitz a minute and a half later did not"""
        import watch
        units, deaths, end = watch.parse_track(self.TRACK.splitlines(True), {0, 1})
        self.assertEqual([[d[1] for d in o] for o in watch.fights(deaths)], [[1, 2], [3], [5]])
        self.assertEqual((deaths[0][8], deaths[0][9], end), ("2", "corak", 3000))

    def test_a_unit_can_be_followed_and_an_idle_one_is_told(self):
        """Ours walks and gets a second order; theirs stands without one from first to last"""
        import watch
        units, deaths, end = watch.parse_track(self.TRACK.splitlines(True), {0, 1})
        did = watch.lives(units, end, deaths, {"armflash", "corak"})
        self.assertEqual((did[True][1], did[False][1]), (0, 1))
        self.assertGreater(did[True][3], 0)
        text = "\n".join(watch.life(units, deaths, 1))
        self.assertIn("order 20 to #2", text)
        self.assertIn("by corak #2", text)

    def test_two_fronts_are_not_one_fight(self):
        """v1a165 read as one fight from 28:11 to 48:02: deaths strung out between two places joined them. Two fights 1,600 apart
        with one death between them stay two; the test above holds the opposite, one fight kept whole"""
        import watch
        row = lambda f, x: (f, f, True, 0, "armflash", x, 0, 100, "-", "-")
        deaths = [row(0, 0), row(1, 1600), row(2, 0), row(3, 1600), row(4, 800), row(5, 0), row(6, 1600)]
        self.assertEqual(sorted(len(o) for o in watch.fights(deaths)), [3, 4])

    def test_a_commanders_death_is_told_with_who_stood_there(self):
        """v1a163 lost two Commanders to one blast and no line said so"""
        import watch
        frames, snaps, _ = self.game((4200, 1200))
        d = [(200, 1, True, 0, "armcom", 4000, 1000, 100, "9", "corak"), (201, 2, True, 1, "armcom", 4100, 1000, 100, "1", "armcom"),
             (210, 3, True, 0, "armflash", 4000, 1000, 100, "9", "corak")]
        text = watch.commanders(frames, snaps, d, self.COST)
        self.assertIn("COMMANDERS THAT DIED: 2", text[0])
        self.assertIn("its own side's 10 (1100 metal), the other's 0", text[1])
        self.assertIn("ANOTHER COMMANDER DIED BESIDE IT", text[1])
        self.assertNotIn("ANOTHER", watch.commanders(frames, snaps, d[:1], self.COST)[1])

    def passed(self, army, foes, minutes=3):
        """What `unanswered` says of `minutes` with our Blitzes at `army` and their units `foes` (kind, flags, x, z), us in the north"""
        import watch
        ours = [(True, 0, "armflash", 3, x, z, 100, 100) for x, z in army]
        them = [(False, 4, k, fl, x, z, 100, 100) for k, fl, x, z in foes]
        n = minutes * 12 + 1
        fld = watch.Field(9000, 9000, [(4500, 1000)], [(4500, 8000)])
        out, say = watch.unanswered([i * 150 for i in range(n)], [ours + them] * n, dict(self.COST, corllt=80), fld)
        return "\n".join(out + say)

    def test_foes_round_both_our_sides_are_told(self):
        """Owner, of v1a165: "barb is executing cauldron tactics against you and you let him"; no tool said it. With ours at both
        sides, as strong as what came, nobody may say so"""
        mid = [(4500 + i, 4000) for i in range(10)]
        round_ = [("corak", 3, 500, 2000), ("corak", 3, 8500, 2000)]
        text = self.passed(mid, round_)
        self.assertIn("round both our sides at once", text)
        self.assertIn("100% (metal x time) had nobody of ours near", text)
        text = self.passed(mid + [(600, 2000), (8400, 2000)], round_)
        self.assertNotIn("round both our sides", text)
        self.assertIn("100% walked beside ours that were at least as strong", text)

    def test_a_building_we_stand_at_and_leave_is_told(self):
        """Owner, of v1a164: "you are surrounding a geothermal plant in the corner and make no moves against it". Guarded by a
        fighter of theirs, or with ours elsewhere, it isn't told"""
        at = [(4500 + i, 6500) for i in range(5)]
        tower, guard = ("corllt", 2, 4500, 6800), ("corak", 3, 4500, 6900)
        far = ("corak", 3, 500, 8000)
        self.assertIn("LEFT ALONE (two or more fighters within 900, none of theirs, a minute or longer): 1\n  corllt", self.passed(at, [tower, far]))
        self.assertIn("a minute or longer): 0", self.passed(at, [tower, guard]))
        self.assertIn("a minute or longer): 0", self.passed([(500, 1000)] * 3, [tower, far]))

    def test_a_heavier_army_at_home_is_told(self):
        """v1a165: at least a fifth heavier for 18 minutes with 1% of it on their half, and no line said so"""
        foe = [("corak", 3, 4500, 8000)]
        self.assertIn("heavier than theirs for 3 minutes; 0% of it", self.passed([(4500, 1000)] * 5, foe))
        self.assertIn("heavier than theirs for 3 minutes; 100% of it", self.passed([(4500, 7000)] * 5, foe))

    def test_what_changed_hands_is_told(self):
        """v1a164: "they stole your cons", which no tool could see. A gift between allies is no theft; an id used again after a
        death is a new unit, not a captured one"""
        import watch
        rows = ("U\t1\t0\tarmck\t100\t100\t100\t0\t-\nU\t2\t4\tcorcom\t100\t100\t100\t0\t-\nU\t3\t0\tarmcom\t1\t1\t100\t0\t-\n"
                "F\t60\nG\t60\t1\t4\tarmck\t100\t100\t0\nG\t61\t7\t1\tarmack\t100\t100\t0\nR\t62\t8\t4\tarmham\t5\t5\n"
                "U\t1\t4\tarmck\t100\t100\t100\t0\t-\n").splitlines(True)
        units, deaths, _ = watch.parse_track(rows, {0, 1})
        text = "\n".join(watch.changed_hands(units, deaths, watch.hands(rows, {0, 1})))
        self.assertIn("CHANGED HANDS: 1 went over alive", text)
        self.assertIn("armck went over to them alive", text)
        self.assertIn("they raised 1 from wrecks: 1 armham", text)
        self.assertIn("they held 1 units of a make only the other side plays: 1 armck", text)
        old = [r for r in rows if r[0] not in "GR"]
        self.assertIn("1 went over alive", watch.changed_hands(*watch.parse_track(old, {0, 1})[:2])[0])
        died = old[:3] + ["D\t30\t1\t0\tarmck\t100\t100\t100\t2\t4\t~corak\n"] + old[3:]
        units, deaths, _ = watch.parse_track(died, {0, 1})
        self.assertIn("0 went over alive", watch.changed_hands(units, deaths)[0])
        self.assertEqual(deaths[0][9], "corak")

    def test_the_recorder_writes_what_watch_reads(self):
        """No game may be played to see it (the owner is playing), so the widget's own text is held to: the rows, the last seconds,
        and a killer known from the blow of that same frame, or from the blow that took the last health: a shot-down aircraft
        crashes for up to 15 s and dies long after it (v1a200-202: 208 of 270 enemy aircraft lost had no killer
        named, so "anti-air killed nothing" could not be told from "nobody looked")"""
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "harness", "LuaUI", "Widgets", "zz_ai_test_harness.lua"), encoding="utf-8") as fh:
            t = fh.read()
        over = t[t.index("function widget:GameOver("):]
        self.assertLess(over.index("writeTrack("), over.index("quitforce"))
        self.assertIn('came("G", unitID', t)
        self.assertIn('came("R", unitID', t)
        self.assertIn("hit[4] == Spring.GetGameFrame() or hit[5]", t)
        self.assertIn("Spring.GetGameFrame(), hp <= 0 }", t)
        self.assertEqual(t.count("function widget:UnitGiven("), 1)

    def test_what_lies_on_the_field_is_told(self):
        """v1a261: 3,336 metal reclaimed of 29,037 fallen, and nothing said how much was left lying. Wrecks and heaps with their
        metal and place; the map's own rocks apart, and trees, which hold none, left out"""
        import lupa.luajit21 as lupa
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "harness", "LuaUI", "Widgets", "zz_ai_test_harness.lua"), encoding="utf-8") as fh:
            t = fh.read()
        self.assertIn("if n > 0 then logLying(n) end", t)
        part = t[t.index("local natural = {}"):t.index("function logAll(tag)")].replace("local function logLying", "function logLying")
        lua, out = lupa.LuaRuntime(), []
        lua.globals().echo = out.append
        lua.execute("Spring={GetAllFeatures=function() return F end,GetFeatureResources=function(f) return M[f] end,"
                    "GetFeaturePosition=function(f) return f*100,0,50 end,Echo=echo} M={[1]=0,[2]=30,[11]=84.5,[12]=0,[13]=10}")
        lua.execute(part + " F={1,2}; logLying(5); F={1,2,11,12,13}; logLying(1800)")
        self.assertEqual(out, ["[HARNESS] lying f=1800 wrecks=2 metal=94 rocks=30 at=1536,512:94"])

    def test_a_report_opens_with_its_conclusions(self):
        """A page that opens with tables is refused (every page to v1a161 did); one in the new form passes"""
        import watch
        good = "# x\n\n## Conclusions\n" + "".join(f"{i}. **a** Why: b Seen: c\n" for i in (1, 2, 3)) + "\n## What the map shows\nd\n"
        self.assertEqual(watch.check(good), [])
        self.assertTrue(watch.check("# x\n\n## Result\n| a | b |\n" + good))
        self.assertTrue(watch.check(good.replace("Why:", "", 1)))


class CommanderTripTruth(unittest.TestCase):
    """v1a167-170 had no deep capture, so the commander's risk could not be closed on them at all"""

    DEFS = {"corcom": (3700, 300, 37, 2700), "armpw": (370, 60, 80, 54), "armck": (700, 0, 36, 110)}

    def test_the_recorder_is_the_truth_of_a_real_game(self):
        rows = ["F\t60\n", "U\t7\t0\tcorcom\t100\t200\t3700\t0\t0\n", "U\t9\t1\tarmpw\t150\t200\t370\t0\t0\n",
                "U\t8\t0\tarmpw\t120\t200\t370\t0\t0\n"]
        com, home, at, foes = com_close.tracked(rows, "7", 900, self.DEFS)
        self.assertEqual((com, home), (("7", "corcom"), (100.0, 200.0)))
        self.assertEqual(at[90], (100.0, 200.0))
        self.assertEqual([u[0] for u in foes[60]], ["9"])  # theirs, and not our own Pawn beside it

    def test_it_dies_on_many_and_not_on_one(self):
        self.assertFalse(com_close.dies("corcom", ["armpw"], self.DEFS))
        self.assertTrue(com_close.dies("corcom", ["armpw"] * 9, self.DEFS))


class UnseenArmyTruth(unittest.TestCase):
    """v1a173: the budget read 1,958 against 312 for minutes and no tool said so. A first script for it read the wrong
    `shown=` of the line and its figures were void: the budget is read from the line itself"""

    def test_the_budget_is_closed_against_their_fighters_alone(self):
        said = unseen_close.told(["x [ANV-ARMY] f=900 defend kept (1,2) n=3 [inc=9.2(shown=5.5) shown=528 budget=1958 bound=1]",
                                  "[ANV-ARMY] f=950 held: goes on"])
        self.assertEqual(said, {900: ("defend", 1958.0)})
        units = [(False, 0, "armpw", 3, 0, 0, 100, 100), (False, 0, "armpw", 3, 0, 0, 100, 50),  # one half built
                 (True, 0, "armpw", 3, 0, 0, 100, 100), (False, 0, "armck", 9, 0, 0, 100, 100),  # ours, a builder
                 (False, 0, "armllt", 2, 0, 0, 100, 100)]  # a tower
        self.assertEqual(unseen_close.army(units, lambda k: 60), 90)
        self.assertEqual(unseen_close.close(said, [600, 930], [0, 400]), [(900, 1958.0, 400)])

    def test_too_low_is_told_apart_from_too_high(self):
        pairs = [(0, 1958, 312), (1, 100, 400), (2, 500, 400), (3, 900, 10)]  # the last: no army to speak of
        self.assertEqual(unseen_close.summary(pairs)[:4], (3, 1, 1, 1))


class OwnerWarnings(unittest.TestCase):
    """the owner's remarks as warnings (issue 156; owner, 2026-12-29: "everything i told you in 156 can be worked into warnings"):
    each main check fires on the fault, and is silent on the opposite case"""

    KINDS = {"armcom": dict(m=2700, builder=1, power=300, armed=1, speed=37), "armpw": dict(m=50, armed=1, speed=80, reach=180),
             "armmex": dict(m=50), "armmoho": dict(m=600, tier=2), "armck": dict(m=100, builder=1, power=80, speed=36),
             "armnanotc": dict(m=200, builder=1, power=200), "armalab": dict(m=2500, builder=1, power=300, lab=1, tier=2),
             "armlab": dict(m=600, builder=1, power=150, lab=1), "armthund": dict(m=140, armed=1, air=1, speed=250), "armrl": dict(m=80, armed=1, aa=700),
             "armllt": dict(m=90, armed=1, reach=430), "armsilo": dict(m=8000, tier=2), "armbrtha": dict(m=4500, armed=1, tier=2),
             "armamd": dict(m=1500, tier=2, antinuke=2000),
             "armshltx": dict(m=8000, lab=1, power=600, builder=1, tier=3)}
    START = {0: (500, 1000), 1: (3500, 1000), 4: (500, 7000), 5: (3500, 7000)}

    def game(self, looks=(), units=None, rows=(), end=20, series=None, log=None, won=()):
        """Two of ours above, two of theirs below on a map of 4,000 x 8,000. `looks`: {frame: [(team, kind, x, z[, built])]} beside the
        Commanders; `rows`: the recorder's; `won`: each winner's [(kind, minute finished)]"""
        g = ow.Game("none")
        kinds = {k: ow.Kind(**{**dict(hp=300, speed=0, reach=0, builder=0, power=0), **v}) for k, v in self.KINDS.items()}
        flags = lambda k: (kinds[k].speed > 0) + 2 * bool(kinds[k].armed) + 8 * bool(kinds[k].builder)
        com = [(t, "armcom", *p) for t, p in self.START.items()]
        frames = sorted({0, end * 1800, *dict(looks)})
        snaps = [[(u[0] < 4, u[0], u[1], flags(u[1]), u[2], u[3], 100, u[4] if len(u) > 4 else 100) for u in [*com, *dict(looks).get(f, ())]] for f in frames]
        g.__dict__.update(teams={t: t < 4 for t in self.START}, kinds=kinds, names={k: (k, [0.0] * 10) for k in kinds}, end=end * 1800,
                          track=(units or {}, [], end * 1800, []), rows=[r.split() for r in rows], look=(frames, snaps, (4000, 8000, 64, [[0]]), "none"),
                          series={t: (series or {}).get(t, []) for t in self.START}, log={**{t: [] for t in ow.Game.TAGS}, **(log or {})},
                          winners=[(60, "game", (0, 0), [(k, m * 1800, float("inf"), 5000, 5000) for k, m in w], {}, None) for w in won])
        return g

    @staticmethod
    def death(minute, team, kind, x, z, by_team, by_kind="armpw", by=900, built=100):
        return f"D {int(minute * 1800)} {int(minute * 1000)} {team} {kind} {x} {z} {built} {by} {by_team} {by_kind}"

    def fires(self, check, g, metal=None, says=""):
        got = check(g)
        self.assertTrue(got, check.__name__)
        self.assertIn(says, got[0].text)
        if metal is not None:
            self.assertAlmostEqual(got[0].metal, metal)

    def silent(self, check, g):
        self.assertFalse(check(g), check.__name__)

    def test_the_first_ten_minutes_trade(self):
        ours, theirs = self.death(5, 0, "armck", 500, 900, 4), self.death(6, 4, "armpw", 500, 6900, 0)
        self.fires(ow.early_trade, self.game(rows=[ours, theirs]), 50)
        self.silent(ow.early_trade, self.game(rows=[self.death(5, 0, "armpw", 500, 900, 4), self.death(6, 4, "armck", 500, 6900, 0)]))
        self.silent(ow.early_trade, self.game(rows=[self.death(11, 0, "armck", 500, 900, 4)]))   # later than ten minutes
        self.silent(ow.early_trade, self.game(rows=[self.death(5, 0, "armck", 500, 900, "-", "-")]))   # reclaimed by us: no loss to them

    def test_a_player_out_takes_its_units_along_and_that_is_no_loss(self):
        g = self.game(rows=["D 9000 1 0 armcom 500 1000 100 900 4 armpw", "D 9001 2 0 armlab 500 900 100 - - -", "D 8000 3 1 armlab 500 900 100 - - -"])
        g.look[1][-1][:] = [u for u in g.look[1][-1] if u[1] != 0]   # its Commander is gone
        self.assertEqual([d.id for d in g.deaths], [1, 3])

    def test_a_building_lost_with_nobody_near(self):
        row = self.death(5, 0, "armmex", 500, 2000, 4)
        self.fires(ow.undefended, self.game({8000: [(0, "armpw", 3500, 2000)]}, rows=[row]), 50, "1 building of ours, 1 of them extractors")
        self.silent(ow.undefended, self.game({8000: [(0, "armpw", 600, 2000)]}, rows=[row]))

    def test_too_few_near_though_more_stand_on_our_half(self):
        row = self.death(5, 0, "armmex", 500, 2000, 4)
        foes = [(4, "armpw", 520, 2000)] * 2
        few = foes + [(0, "armpw", 510, 2000)]
        self.fires(ow.outnumbered_home, self.game({8000: few + [(0, "armpw", 3500, 500)] * 3}, rows=[row]), 50)
        self.silent(ow.outnumbered_home, self.game({8000: few + [(0, "armpw", 500, 6000)] * 3}, rows=[row]))   # the rest on their half
        self.silent(ow.outnumbered_home, self.game({8000: few}, rows=[row]))   # nobody else

    def test_a_leak_down_the_edge(self):
        raid = {900: (False, 4, "armpw", [(5400, 100, 6000, 100, 42, "-"), (6000, 100, 2000, 100, 42, "-")])}
        row = self.death(4, 0, "armmex", 100, 1500, 4)
        g = self.game({5900: [(4, "armpw", 100, 2000)]}, raid, [row])
        self.fires(ow.edge, g, 50, "the upper left corner")
        self.silent(ow.edge, self.game({5900: [(4, "armpw", 100, 2000)] + [(0, "armpw", 200, 2000)] * 2}, raid, [row]))   # met by more
        middle = {900: (False, 4, "armpw", [(6000, 2000, 2000, 100, 42, "-")])}
        self.silent(ow.edge, self.game({5900: [(4, "armpw", 2000, 2000)]}, middle, [row]))   # not by the edge

    def test_fighters_idle_at_home(self):
        still = lambda ours, t, z: (ours, t, "armpw", [(0, 500, z, 100, 0, "-")])
        walks = lambda ours, t: (ours, t, "armpw", [(f, 500, 1000 + f, 100, 42, "-") for f in range(0, 6000, 60)] + [(6000, 500, 3900, 100, 42, "-")])
        self.fires(ow.idle_home, self.game(units={1: still(True, 0, 1000), 2: walks(False, 4)}))
        self.silent(ow.idle_home, self.game(units={1: walks(True, 0), 2: still(False, 4, 7000)}))
        self.silent(ow.idle_home, self.game(units={1: still(True, 0, 5000), 2: walks(False, 4)}))   # it holds ground on their half

    def test_a_lead_that_is_not_used(self):
        us, them = [(0, "armpw", 500, 1000)] * 3, [(4, "armpw", 500, 2000)]
        self.fires(ow.lead_unused, self.game({18000: us + them}, end=10))
        self.silent(ow.lead_unused, self.game({18000: [(0, "armpw", 500, 6000)] * 3 + [(4, "armpw", 500, 7000)]}, end=10))
        self.silent(ow.lead_unused, self.game({18000: us[:1] + them * 2}, end=10))   # no lead to use

    def test_more_income_and_the_smaller_army(self):
        at = lambda inc, army: [(1800, dict(m_inc=inc, army_m=army))]
        self.fires(ow.income_lead, self.game(series={0: at(30, 100), 4: at(20, 500)}))
        self.silent(ow.income_lead, self.game(series={0: at(30, 600), 4: at(20, 500)}))
        self.silent(ow.income_lead, self.game(series={0: at(10, 100), 4: at(20, 500)}))

    def test_a_hurt_fighter_never_repaired(self):
        hurt = lambda *more: {7: (True, 0, "armpw", [(0, 500, 1500, 100, 42, "-"), (1800, 500, 1500, 40, 42, "-"), *more])}
        turret = {1800: [(0, "armnanotc", 500, 1100)]}   # 400 away: 5 s of a Pawn's walk
        late, soon = "D 3600 7 0 armpw 500 1500 100 900 4 armpw", "D 1860 7 0 armpw 500 1500 100 900 4 armpw"
        self.fires(ow.repair, self.game(turret, hurt(), [late]), 50)
        self.silent(ow.repair, self.game(turret, hurt(), [soon]))   # it had not the time
        self.silent(ow.repair, self.game(turret, hurt((2400, 500, 1100, 95, 0, "-")), [late]))   # it was repaired

    def test_one_player_far_behind_in_extractors(self):
        won = [[("armmex", 1)] * 7] * 4
        mex = lambda t, n: [(t, "armmex", 100 * i, 500 + 100 * t) for i in range(n)]
        self.fires(ow.few_extractors, self.game({9000: mex(0, 10) + mex(1, 2)}, end=6, won=won), says="at 5:00 10/2")
        g = self.game({5400: mex(0, 7) + mex(1, 7), 9000: mex(0, 7) + mex(1, 7)}, end=6, won=won)
        self.silent(ow.few_extractors, g)

    def test_each_player_its_own_advanced_plant(self):
        labs = [(0, "armalab", 500, 900, 100), (1, "armalab", 3500, 900, 50)]
        self.fires(ow.many_plants, self.game({9000: labs}), 1250)
        self.silent(ow.many_plants, self.game({9000: labs[:1]}))
        self.silent(ow.many_plants, self.game({9000: [(0, "armmoho", 500, 800)], 12000: labs}))   # the shared one had served

    def test_metal_and_energy_thrown_away(self):
        at = lambda k, over: [(36000, {k + "_excess": over, k + "_prod": 1000})]
        for check, k, metal in ((ow.wasted_metal, "m", 300), (ow.wasted_energy, "e", None)):
            self.fires(check, self.game(series={0: at(k, 300), 4: at(k, 10)}), metal)
            self.silent(check, self.game(series={0: at(k, 10), 4: at(k, 300)}))

    def test_metal_left_lying(self):
        at = lambda *ms: [(1800 * i, dict(m=m)) for i, m in enumerate(ms)]
        self.fires(ow.bank, self.game(series={0: at(*[4000] * 8), 4: at(*[500] * 8)}), 4000)
        self.silent(ow.bank, self.game(series={0: at(4000, 0, 4000, 0, 4000, 0, 4000, 0), 4: at(*[500] * 8)}))   # it is spent each time

    def test_build_power_unused_and_few_turrets(self):
        at = lambda used: [(36000, dict(bp_s=100, bp_used_s=used))]
        self.fires(ow.build_power, self.game(series={0: at(30), 4: at(60)}, won=[[]] * 4), says="30% of our build power")
        self.silent(ow.build_power, self.game(series={0: at(60), 4: at(30)}, won=[[]] * 4))
        won = [[("armnanotc", 5)] * 2] * 4
        self.fires(ow.build_power, self.game(won=won), says="Few Construction Turrets")
        have = [(t, "armnanotc", 100 * i, 500) for t in (0, 1) for i in range(2)]
        self.silent(ow.build_power, self.game({m * 1800: have for m in (10, 15, 20)}, won=won))

    def test_no_antiair_after_a_raid(self):
        rows = [self.death(m, 0, "armmex", 500, 900, 4, "armthund") for m in (4, 8)]
        self.fires(ow.antiair, self.game(rows=rows), 50, "player 0 hit from 4:00, anti-air never")
        self.silent(ow.antiair, self.game({9000: [(0, "armrl", 500, 900)]}, rows=rows))
        self.silent(ow.antiair, self.game(rows=rows[:1]))   # the first blow can't be known before it falls

    def test_a_silo_of_theirs_and_no_antinuke(self):
        """v1a236: "HE IS NUKING YOU AGAIN": an Armageddon stood under construction from 37:45 and none of ours had an anti-nuke"""
        silo, guard = [(4, "armsilo", 500, 6900, 40)], [(0, "armamd", 500, 900)]
        self.fires(ow.nuked, self.game({9000: silo}), 0, "stood from 5:00, never finished; our first anti-nuke came never")
        self.silent(ow.nuked, self.game({9000: silo, 12000: silo + guard}))
        self.silent(ow.nuked, self.game({9000: [(0, *silo[0][1:])]}))   # our own

    def test_far_ahead_without_a_weapon_that_ends_it(self):
        at = lambda army, inc: [(1800, dict(army_m=army, m_inc=inc))]
        far = {0: at(9000, 90), 4: at(2000, 20)}
        self.fires(ow.finisher, self.game(series=far), says="no nuclear silo")
        self.silent(ow.finisher, self.game(series={0: at(3000, 90), 4: at(2000, 20)}))
        done = [(0, "armsilo", 500, 900), (0, "armbrtha", 700, 900), (1, "armshltx", 3500, 900)]
        self.silent(ow.finisher, self.game({9000: done}, series=far))

    def test_commanders_lost_in_one_blast(self):
        com = lambda f, t, x: f"D {f} {t} {t} armcom {x} 1000 100 900 4 armpw"
        self.fires(ow.commanders, self.game(rows=[com(9000, 0, 500), com(9030, 1, 700)]), 5400, "2 Commanders of ours died together")
        self.silent(ow.commanders, self.game(rows=[com(9000, 0, 500), com(9030, 1, 3500)]))   # far apart, and nobody outnumbered them

    def test_a_job_ordered_and_taken_back(self):
        ln = "[ANV-UNFINISHED] f=6000 u=7 4 builds ordered in 1258 frames, none finished: 388@1,2:f1 @t1"
        self.fires(ow.undone, self.game(log={"[ANV-UNFINISHED]": [ln]}), says="1 times a builder")
        self.silent(ow.undone, self.game(log={"[ANV-REPEAT]": ["[ANV-REPEAT] f=1 u=7 sent the same 5 times running @t1"]}))

    def test_the_game_under_real_time(self):
        line = lambda secs, f: f"[t=00:{secs // 60:02}:{secs % 60:02}.0][f={f:07}] [HARNESS] stats f={f} team=0"
        run = lambda secs: self.game(log={"[HARNESS] stats": [line(100, 1800), line(100 + secs, 3600)]})
        self.fires(ow.speed, run(120), says="0.50x at 2:00")
        self.silent(ow.speed, run(20))

    def test_too_many_questions(self):
        ln = lambda f, n, t: f"[ANV-ASKING] f={f} frames=9 early=0 questions={n} by=ask.walk@jobs:5 @t{t}"
        most = ow.perf_check.ALL_MAX
        self.fires(ow.questions, self.game(log={"[ANV-ASKING]": [ln(3600, most + 1, 0), ln(3630, 9, 1)]}), says=f"all of ours {most + 10:,}")
        self.silent(ow.questions, self.game(log={"[ANV-ASKING]": [ln(3600, most, 0), ln(3630, most, 1)]}))

    def test_what_the_record_lacks_is_told_and_never_a_pass(self):
        warned, blind = ow.warnings(self.game())
        self.assertIn("questions", blind["no [ANV-ASKING] line in this game's log"])

    def test_the_table_knows_every_point_once_and_a_new_one_is_told(self):
        self.assertEqual(set(ow.POINTS), set(ow.CHECKS))
        asked = {w for ws in ow.POINTS.values() for w in ws}
        rest = [w for ws in ow.MISSING.values() for w in ws] + ow.NOT_PLAY
        self.assertEqual(len(rest), len(set(rest)))
        self.assertFalse(asked & set(rest))
        body = "- a status line above\n- [ ] **Priority.** " + ow.POINTS["juno"][0] + " **Now:** never\n- [x] done\n  - [ ] \"fly to the moon\"\n- a remark without a box\n"
        checked, wait, no, new, gone = ow.coverage(body)
        self.assertEqual((len(checked), wait, no, new), (1, {}, [], ['"fly to the moon"', "a remark without a box"]))
        self.assertNotIn(ow.POINTS["juno"][0], gone)


class Logic(unittest.TestCase):
    """tools/logic.py: what the record concludes by itself (owner, 2026-12-29: "dont do anything by hand if possible")"""

    def change(self, id, tests=(), gone=(), ids=(), code=True, text=""):
        """A commit as `logic.commits` reads it"""
        return {"id": id, "day": "2026-12-29", "title": id, "text": text, "tests": set(tests), "gone": set(gone), "ids": set(ids), "code": code}

    def test_a_quote_links_and_another_does_not(self):
        import logic
        said = logic.quotes('"yeah because you have no idea about a line of defense (front line) which you were supposed to master"')
        self.assertTrue(logic.same_words(said, logic.quotes('Owner: "you have no idea about a line of defense".')))
        self.assertFalse(logic.same_words(said, logic.quotes('Owner: "you can build energy storage... it is useful".')))
        self.assertFalse(logic.same_words(said, set()))

    def test_a_game_plays_its_own_commit_and_the_older_ones(self):
        import logic
        cs = [self.change(x) for x in ("ccccccc", "bbbbbbb", "aaaaaaa")]
        gs = [{"run": "v1", "commit": "aaaaaaa99", "at": "1", "end": "lost"}, {"run": "v2", "commit": "bbbbbbb99", "at": "2", "end": "won"}]
        first = logic.first_played(cs, gs)
        self.assertEqual((first["aaaaaaa"]["run"], first["bbbbbbb"]["run"], first["ccccccc"]), ("v1", "v2", None))

    def test_a_test_is_lost_only_where_none_took_its_place(self):
        import logic
        old = self.change("aaaaaaa", tests={"holds"})
        self.assertEqual(logic.lost_tests([self.change("bbbbbbb", tests={"holds_better"}, gone={"holds"}), old], {"holds_better"}), [])
        self.assertEqual(len(logic.lost_tests([self.change("bbbbbbb", gone={"holds"}), old], set())), 1)
        self.assertEqual(logic.lost_tests([old], {"holds"}), [])

    def test_a_fallen_forecast_stands_open_until_its_code_changes(self):
        import logic
        s = {"head": "x", "day": "2026-12-29", "by": "aaaaaaa", "text": "## x\n- **INVALIDATED: the front** (`front_lost`): told 400,696\n- next `other_fn`"}
        old, calls = self.change("aaaaaaa"), {"front_lost": 2, "other_fn": 1}
        self.assertEqual([f[2] for f in logic.fallen([s], [old], calls)], [["front_lost"]])
        self.assertEqual(logic.fallen([s], [self.change("bbbbbbb", ids={"front_lost"}), old], calls), [])
        self.assertEqual(logic.fallen([s], [old], {}), [])

    def test_a_comment_is_no_change_and_a_new_test_is_seen(self):
        import logic
        self.assertFalse(logic.diff_facts("+// a word\n-/// another")[1])
        tests, code, _, gone = logic.diff_facts("-    fn was() {\n+    #[test]\n+    fn holds() {\n+    fn helper() {")
        self.assertEqual((tests, code, gone), ({"holds"}, True, {"was"}))



class Score(unittest.TestCase):
    """tools/score.py: a verdict only where luck can't explain the difference (2026-12-30: three trials judged by eye on four games each)"""

    def test_a_crashed_game_doesnt_shorten_the_others(self):
        """BARb crashed at 7:22 of a practice game of 20 minutes, and nine whole ones were scored to 7:00. A game lost early stays"""
        import score
        game = lambda to, end=None: ({m: 0 for m in range(1, to + 1)}, end)
        kept, cut = score.whole([[[game(20), game(7)]], [[game(20), game(6, (False, 6.5)), game(19)]]])
        self.assertEqual((cut, [len(x) for s in kept for x in s]), (1, [1, 3]))

    def test_luck_is_not_told_as_a_gain(self):
        """v1 and v2 as far apart as two versions of the same play: no verdict, and how many games it would take"""
        d, _, v, need = score.compare([[30.0, 34.0, 32.0, 36.0]], [[31.0, 37.0, 33.0, 34.0]])
        self.assertEqual(v, "can't tell")
        self.assertGreater(need, 4)

    def test_a_clear_difference_is_told(self):
        """The opposite: far apart, both ways round"""
        a, b = [[30.0, 31.0, 32.0, 31.0]], [[40.0, 42.0, 41.0, 40.0]]
        self.assertEqual((score.compare(a, b)[2], score.compare(b, a)[2]), ("BETTER", "WORSE"))

    def test_a_win_beats_a_lead_and_a_late_loss_an_early_one(self):
        """The same shares: won at 5 > still open > lost at 9 > lost at 5"""
        s = {m: 0.6 for m in range(1, 11)}
        v = [score.score((s, e), 10) for e in ((True, 5.0), None, (False, 9.0), (False, 5.0))]
        self.assertEqual(v, sorted(v, reverse=True))
        self.assertEqual(len(set(v)), 4)

    def test_the_sides_are_read_right(self):
        """Team 0 is ours, team 1 theirs; winners=0 is our win"""
        row = "[f=0001800] [HARNESS] stats f=1800 dead=false team=%d units=1 army_m=%d static_m=%d m_inc=%d e_inc=0 "
        share, end = score.read([row % (0, 30, 30, 30), row % (1, 10, 10, 10), "[f=0003600] [HARNESS] RESULT winners=0"])
        self.assertAlmostEqual(share[1], 0.75)
        self.assertEqual(end, (True, 2.0))



class ClearClose(unittest.TestCase):
    """A clearing counts as built on only by its own builder, kind and place (sim el_old_1: 11 of 12 never were)"""

    def test_built_on_or_not(self):
        import clear_close
        go = "[ANV-GO] f=%d u=%d %s@%s v=9 t=1.0"
        clear = "[ANV-CLEAR] f=100 u=7 1 old generators for armadvsol at (384,-80) v=595"
        self.assertEqual(clear_close.close([clear, go % (900, 7, "armadvsol", "384,-80")])[0][4], 900)
        gone = "[ANV-CLEAR] f=800 u=7 ground clear at (384,-80)"
        self.assertEqual([c[5] for c in clear_close.close([clear, gone])], [True])
        self.assertEqual([c[5] for c in clear_close.close([clear, gone.replace('u=7', 'u=8')])], [False])
        for other in (go % (900, 8, "armadvsol", "384,-80"), go % (900, 7, "armrl", "384,-80"), go % (900, 7, "armadvsol", "400,-80")):
            self.assertIsNone(clear_close.close([clear, other])[0][4])



class NextGame(unittest.TestCase):
    """The next real game is chosen from the table, and starts only on a new, pushed fix"""
    G = [dict(run="v1a%d" % n, code="c", map=m, format=f, we=w, barb=b, bonus="+0 %", result="lost", at="1:00") for n, m, f, w, b in (
        (257, "Hooked 1.1.1", "1v1", "Cortex", "Armada"), (258, "Salt Reef 1.1", "4v4", "Armada", "Cortex"), (259, "Hooked 1.1.1", "1v1", "Legion", "Cortex"))]

    def test_formats_and_factions_take_turns(self):
        import next_game as n
        g = n.choose(self.G)
        self.assertEqual((g["run"], g["format"], g["we"]), ("v1a260", "4v4", "Cortex"))
        self.assertNotEqual(plain := n.plain(g["map"]), "salt reef 1.1", plain)
        self.assertEqual(n.choose(self.G + [dict(self.G[1], run="v1a260", we="Cortex")])["format"], "1v1")
        self.assertNotEqual(g["we"], g["they"])
        self.assertEqual(n.longest_ago(["A_b", "C"], ["a b", "C", "A b"]), "C")

    def test_nothing_starts_on_an_old_or_unpushed_version(self):
        import next_game as n
        self.assertEqual(n.in_the_way([], True, "core-rs/src/a.rs", "c", False, False, True), [])
        self.assertEqual(len(n.in_the_way(["x"], False, "", "c", True, True, False)), 6)

    def test_a_result_is_entered_once(self):
        import next_game as n
        team = lambda t, a, s: "[team%d]\n{\nallyteam=%d;\nside=%s;\n}\n" % (t, a, s)
        script = "[game]\n{\nmapname=Pinewood_Derby_V1;\n" + team(0, 0, "Legion") + team(1, 1, "Cortex") + "}"
        log = "[t=00:00:45.9][f=%07d] [HARNESS] RESULT winners=%d"
        line = n.row("v1a300", script, "abcdef0123", log % (30169, 1))
        self.assertEqual(line, "| v1a300 | abcdef0 | Pinewood Derby V1 | 1v1 | Legion | Cortex | +0 % | lost | 16:45 |")
        self.assertIn("| won |", n.row("v1a300", script, "abcdef0123", log % (30169, 0)))
        self.assertIsNone(n.row("v1a300", script, "abcdef0123", "no result"))
        once = n.entered("# Games, v1a199 to v1a259\n| v1a259 | x |\n", line)
        self.assertEqual(n.entered(once, line), once)
        self.assertTrue(once.startswith("# Games, v1a199 to v1a300\n| v1a259 | x |\n| v1a300 |"))


class Practice(unittest.TestCase):
    """A version's series is the same games for every version, and a finished one isn't played again"""

    def test_the_series(self):
        import practice as p
        a, b = p.games("x"), p.games("y")
        self.assertEqual((len(a), len(p.games("x", "1v1")), len(p.games("x", "4v4"))), (29, 24, 5))
        self.assertEqual([x[1:] for x in a], [x[1:] for x in b])
        self.assertEqual(len({x[0] for x in a + b}), 58)
        # the long ones only when asked for, and nothing else with them
        late = p.games("x", "late")
        self.assertEqual([x[0] for x in late], [f"el_x_{s}" for s in range(1, 5)])
        self.assertTrue(all("38" in x[2] for x in late))

    def test_finished_or_cut_short(self):
        import practice as p
        self.assertTrue(p.finished("[HARNESS] stats f=34200 dead", 20))
        self.assertTrue(p.finished("[HARNESS] stats f=9000 dead\n[HARNESS] RESULT winners=1", 20))
        self.assertFalse(p.finished("[HARNESS] stats f=9000 dead", 20))
        self.assertFalse(p.finished("", 20))


class ProveTest(unittest.TestCase):
    """The fix is taken out, the test seen failing, and the file is back as it was, also when the run breaks off"""

    def test_the_file_is_put_back(self):
        import prove_test as p
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.rs")
            for raw in (b"let a = 1;\r\nfix(a);\r\n", b"let a = 1;\nfix(a);\n"):
                open(f, "wb").write(raw)
                run = lambda: "passed" if b"fix(a)" in open(f, "rb").read() else "failed"
                self.assertEqual(p.prove(f, "= 1;\nfix(a);", "= 1;", run), ("failed", "passed"))
                self.assertEqual(open(f, "rb").read(), raw)
                with self.assertRaises(KeyError):
                    p.prove(f, "fix(a);", "", lambda: {}["cut"])
                self.assertEqual(open(f, "rb").read(), raw)
                with self.assertRaises(ValueError):
                    p.prove(f, "gone", "", run)

    def test_what_cargo_said(self):
        import prove_test as p
        r = "test result: ok. %d passed; %d failed; 0 ignored"
        self.assertEqual([p.verdict(x) for x in (r % (1, 0), r % (3, 1), r % (0, 0), "error[E0308]")], ["passed", "failed", "none", "no build"])


class Remark(unittest.TestCase):
    """The owner's words go in word for word, once, and nothing else in the body changes"""

    def test_in_once_and_nothing_lost(self):
        import remark as r
        body = "Head\r\n- [x] done\r\n- [ ] \"old\"\r\nend"
        new = r.added(body, "do it", "on a", "so", "2026-12-31")
        self.assertEqual(new.replace('- [ ] (2026-12-31, on a) "do it": so\r\n', ""), body)
        self.assertLess(new.index("do it"), new.index("old"))
        self.assertIsNone(r.added(new, "do it"))
        with self.assertRaises(ValueError):
            r.added("no list", "do it")


class PushAside(unittest.TestCase):
    """An unfinished change is out of the tree while the rest is committed, and back byte for byte, also when the push fails"""

    def test_out_and_back(self):
        import push_main as p
        with tempfile.TemporaryDirectory() as d:
            git = lambda *a: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], cwd=d, check=True, capture_output=True)
            os.mkdir(os.path.join(d, "core"))
            f = os.path.join(d, "core", "a.rs")
            open(f, "wb").write(b"one\r\n")
            git("init", "-q"), git("add", "."), git("commit", "-q", "-m", "x")
            open(f, "wb").write(b"two\r\n")
            seen = []
            p.aside(d, "core", lambda: seen.append(open(f, "rb").read().strip()))
            self.assertEqual((seen, open(f, "rb").read()), ([b"one"], b"two\r\n"))
            with self.assertRaises(KeyError):
                p.aside(d, "core", lambda: {}["fails"])
            self.assertEqual(open(f, "rb").read(), b"two\r\n")


class DidClose(unittest.TestCase):
    """The side's one record is read from a lab's line, an unseen killer and a negative price with it"""

    def test_a_lab_line(self):
        import did_close
        line = "[ANV-FAC] f=9 next x | corthud=-0.5(n=3 r=-0.50 did=0.81[armham:514/1279 ?:0/90 of 4000/9000] dps=4) corak=1.0(n=1 r=1.00 did=1.00[of 4000/9000] dps=1)"
        self.assertEqual(did_close.records(line), {"corthud": ({"armham": (514, 1279), "?": (0, 90)}, (4000, 9000)), "corak": ({}, (4000, 9000))})


class HuntClose(unittest.TestCase):
    """A foe counts at a hunt's raider only when its gun reaches there (v1a260: all within 900 counted made a true forecast look false)"""

    def test_only_guns_that_reach(self):
        import hunt_close as h
        at = lambda x: [0, 4, "armpw", [(100, x, 0, 50, 0, "")]]
        near, far, seen_long_ago = at(200), at(600), [0, 4, "armpw", [(0, 0, 0, 100, 0, "")]]
        self.assertEqual(h.standing([near, far], False, 0, 0, 160, {"armpw": 54}, {"armpw": 180}), 27)
        self.assertEqual(h.standing([near, far], False, 0, 0, 160, {"armpw": 54}, {"armpw": 700}), 54)
        self.assertEqual(h.standing([seen_long_ago], False, 0, 0, 160, {"armpw": 54}, {"armpw": 700}), 0)


class Habits(unittest.TestCase):
    """Wind raised in a row by one builder is told from wind by turns with other jobs (v1a258: 1.2 in a row, the winners 8)"""

    def test_a_row_and_turns(self):
        import habits as h
        self.assertEqual(h.in_rows({1: [(1, "win"), (2, "win"), (3, "win"), (4, "mex")], 2: [(5, "win"), (6, "solar"), (7, "win")]}), [3, 1, 1])
        self.assertEqual(h.told([3, 1]), (2, 0.75))
        self.assertEqual(h.told([]), (0.0, 0.0))

    def test_ours_from_the_log(self):
        import habits as h
        go = "[ANV-GO] f=%d u=7 armwin@1,2 v=1"
        w, row, made = h.ours([go % 100, go % 900, go % 20000, "x | wind now=10.0 ahead", "[ANV] built armacv t=800s", "[ANV] built armmoho t=850s", "[ANV] built armmex t=1200s"])
        self.assertEqual((w, row, made), (10.0, (2, 0), {15: (1, 1), 20: (1, 1)}))


class ReplayOrders(unittest.TestCase):
    """Orders of two versions beside each other, the largest difference first, what both order alike left out"""

    def test_beside(self):
        import collections
        import replay_orders as r
        a = r.orders(["[ANV-GO] f=1 u=2 armwin@1,2 v=3", "[ANV-GO] f=1 u=2 armmex@1,2 v=3", "[ANV-FAC] f=9 next armacv constructor v=1", "[ANV-PICK] f=1 u=2 armwin@1"])
        self.assertEqual(a, collections.Counter(win=1, mex=1, acv=1))
        self.assertEqual([l.split() for l in r.beside({"a": a, "b": collections.Counter(win=5, mex=1)})], [["win", "1", "5"], ["acv", "1", "0"]])


class Bases(unittest.TestCase):
    """Our base beside the winners' (v1a258): the furthest group is told first, short or over; the same base has no gap"""

    def test_furthest_first_and_none_when_alike(self):
        import bases
        won = {"converters": 100, "plants": 900, "Solars": 900}
        self.assertEqual(bases.gaps({"converters": 90, "plants": 2000, "Solars": 500}, won),
                         [("plants", 1100), ("Solars", -400), ("converters", -10)])
        self.assertEqual(bases.gaps(dict(won), won), [])

    def test_the_minutes_snapshot_is_read(self):
        import bases
        bases.U["armsolar"] = (155, 0, 0, 0, 0)
        row = "%d\tarmsolar\tarmsolar\t1\t1\t100\t100\n"
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "h.txt")
            with open(p, "w") as f:
                f.write("18000\n" + "".join(row % t for t in range(8)) + "18460\n" + row % 0)
            us, teams = bases.ours(p)
        self.assertEqual((us[10][0]["Solars"], teams), (1.0, 8))


class Indicators(unittest.TestCase):
    """The page's indicators and logic (owner, 2027-01-01: "can you please add all your logic and indicators you are using
    to the page?")"""
    D = dict(fac=False, static=False, builder=False, armed=False, cost=100)
    FACTS = {"armpw": dict(D, armed=True), "armbull": dict(D, armed=True, cost=900), "armmex": dict(D, static=True, cost=50),
             "armcom": dict(D, armed=True, builder=True, cost=2700), "armwin": dict(D, static=True, cost=40),
             "armlab": dict(D, fac=True, cost=500)}

    def run_(self, dead=()):
        import indicators as I
        hist = {"kinds": [(0, "armpw"), (0, "armmex"), (1, "armbull"), (0, "armcom"), (0, "armlab")], "frames": [0, 900],
                "snaps": [[(3, 0, 0, 100, 100)], [(0, 0, 0, 100, 100), (1, 0, 0, 100, 100), (1, 9, 0, 100, 60),
                                                  (2, 0, 0, 100, 100), (4, 0, 0, 100, 100), (3, 0, 0, 100, 100)]]}
        snap = lambda fn, want: {f: fn(i) for i, f in enumerate(hist["frames"]) if f in want}  # noqa: E731
        sd = {"us": {"teams": [0]}, "them": {"teams": [1]}}
        return I.indicators(hist, snap, sd, list(dead), self.FACTS, lambda n: 2 if n == "armbull" else 1, "no such file", "m",
                            [("900", "armpw#3=6.0:4.0/10 armmex#4=2.0:1.0/5-")], [("100", "1.00", "4.0"), ("200", "3.00", "6.0")], ["1900"])

    def test_counts(self):
        """finished things only, the Commander left out; the lost stay in what was put in, the killed count for the other side"""
        g = self.run_()
        self.assertEqual(g["went"]["us"][-1][1], {"fighters": 100, "extractors": 50, "factories": 500})
        self.assertEqual(g["us"]["mex"][-1], [30, 1])
        self.assertEqual(g["them"]["t2"][-1], [30, 100.0])
        h = self.run_([(20, "us", "armpw", 100), (40, "us", "armpw", 100)])   # the second died after the last look
        self.assertEqual(h["went"]["us"][-1][1]["fighters"], 200)
        self.assertEqual(h["them"]["trade"][-1], [30, 0.11])
        self.assertEqual(h["us"]["trade"][-1], [30, 0.0])
        self.assertEqual(g["told"], [[0, {"fighters": [6.0, 80, 0], "extractors": [2.0, 20, 100]}]])
        self.assertEqual((g["price"], g["held"]), ([[0, 50, 5.0]], [[0, 0], [1, 1]]))

    def test_logic_is_the_wikis(self):
        """every table row of the three pages is read, whatever its section, and a pipe inside a cell does not split it"""
        import indicators as I
        L = I.logic()
        for name, page in (("decisions", "how-it-decides.md"), ("gates", "gates.md"), ("logs", "logs.md")):
            with open(os.path.join(I.WIKI, page), encoding="utf-8") as fh:
                rows = [x for x in fh if x.startswith("|") and not re.match(r"\| *:?-", x)]
            self.assertGreater(len(L[name]), 0.9 * (len(rows) - 6), name)
        self.assertIn("stop", " ".join(r[1] for r in L["gates"]))

    def test_on_the_page(self):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as fh:
            page = fh.read()
        self.assertIn("['ind','Indicators'", page)
        self.assertIn("['logic','How Anarva decides'", page)


class GuardRings(unittest.TestCase):
    """v1a266 27:00: two Fatboys guarded each other and the side's attack stood behind them for 210 s"""

    def test_ring_and_followers(self):
        import guard_rings as G
        self.assertEqual(G.rings({1: 2, 2: 1, 3: 1, 4: 3, 8: 9}), [((1, 2), [3, 4])])
        self.assertEqual(G.rings({1: 2, 2: 7, 3: 1}), [])   # a row behind one that walks is no ring

    def test_span_ends_with_the_order(self):
        import guard_rings as G
        look = lambda f, o, t: (f, 0, 0, 100, o, t)  # noqa: E731
        units = {1: [1, 0, "a", [look(0, 25, "#2"), look(1500, 10, "5,5")]], 2: [1, 0, "a", [look(290, 25, "#1")]],
                 3: [0, 4, "b", [look(0, 25, "#4")]], 4: [0, 4, "b", [look(0, 25, "#3")]]}   # theirs is not ours to mend
        self.assertEqual(G.spans(units, {}, 3000), [[(1, 2), 300, 1200, 0]])


class Ballistics(unittest.TestCase):
    """The shells' arcs against the closed form, and the front-over-rear ratio of each gun against itself (v1a258-265)."""

    def test_arcs(self):
        import ballistics as b
        low, high = b.arcs(300.0, 130.0, 400.0)
        self.assertLess(low[0], high[0])
        for t, deg in (low, high):
            # level ground: it comes down as steeply as it went up, v cos(a) t = x and 2 v sin(a) = g t
            self.assertAlmostEqual(300.0 * math.cos(math.radians(deg)) * t, 400.0, 3)
            self.assertAlmostEqual(2 * 300.0 * math.sin(math.radians(deg)), 130.0 * t, 3)
        self.assertIsNone(b.arcs(100.0, 130.0, 400.0))
        self.assertGreater(b.behind(low[1], 20.0), b.behind(high[1], 20.0))

    def test_ratio_is_within_a_kind(self):
        import ballistics as b
        # two guns that land alike front and rear; the better one is mostly set on the front: no gain may be read from that
        rows = [("good", "front", 1.0)] * 9 + [("good", "rear", 1.0)] + [("bad", "front", 0.2)] + [("bad", "rear", 0.2)] * 9
        self.assertAlmostEqual(b.ratio(rows, "front", "rear"), 1.0)
        self.assertAlmostEqual(b.ratio([("g", "front", 0.6), ("g", "rear", 0.4)], "front", "rear"), 1.5)


class ScaleClose(unittest.TestCase):
    """A Solar Collector given up while others go up, a late Fusion Reactor and metal left lying are told (v1a258); a player who scales is not"""

    def test_churn_late_fusion_and_metal_lying(self):
        import scale_close
        stat = "[HARNESS] stats f=%d dead=false team=0 units=9 m=%d/9000 e=9/9 bp=1000 bp_used=%d"
        fus = "[ANV] built armfus t=%ds @t0"
        old, go = "[ANV-OLD] f=45000 u=3 reclaims armsolar #5 at (1,1) v=9", "[ANV-GO] f=%d u=4 armsolar@9,9 v=1"
        with contextlib.redirect_stdout(io.StringIO()):
            good = [fus % 1200, old, go % 30000, stat % (36000, 500, 300), stat % (37800, 5000, 900)]
            self.assertEqual(scale_close.close("", good), 0)
            self.assertEqual(scale_close.close("", [fus % 2028] + good[1:]), 1)
            self.assertEqual(scale_close.close("", good + [go % 44000]), 1)
            self.assertEqual(scale_close.close("", good + [stat % (39600, 4666, 440), stat % (41400, 4666, 440)]), 1)


class Chosen(unittest.TestCase):
    """The page's *Decisions* layer: each decision at its place, an attack till its own end (owner, 2027-01-01)"""

    def test_an_attack_ends_with_its_own_end(self):
        import live
        sent = "[ANV-RAIDP] f=%d sent n=4 of 18 to (%s) v=2.8 armmex worth=1/1 fell=1045 rate=2.3 t_c=13 loss=137/137 held=5 t=147 us=5 them=4 from=(1161,1218) here=[] @t1\n"
        text = (sent % (3000, "6240,4336") + sent % (3300, "100,200") +
                "[ANV-RAIDP] f=3600 end n=5 spot (6240,4336): called off for a larger one @t1\n" +
                "[ANV-RAIDP] f=3700 end n=5 at (1,2) spot (100,200): beaten here=[corak:0.04] odds=0.0 party=9 sent=20.0s @t2\n" +
                "[ANV-PICK] f=3100 u=7671 H=5 pM=1.00 nosite= | lab:corlab@1264,1712 v=811 t=22[x=1] | mex:cormex@5,6 v=90 t=3[gm=2.0] @t3\n" +
                "[ANV-GO] f=3121 u=7671 corlab@1264,1712 v=811 t=22.8 @t3\n")
        rows = live.chosen(live.as_log(text))
        self.assertEqual([(r[2], r[1], r[12], r[13]) for r in rows],
                         [("attack", 1, 120.0, "called off for a larger one"), ("build", 3, None, ""), ("attack", 1, None, "")])
        self.assertEqual(rows[1][14], ["most worth for its time; chosen over Metal Extractor (90 in 3 s)"])


class WhoseFault(unittest.TestCase):
    """es_gy_2 broke off at 13:15 with nothing but an exit code: the module at fault is told. The opposite: a game that ended well tells none"""
    def test_the_module_is_named(self):
        import practice
        err = "skirmish\nFAULT 0xc0000005 at hosted AI +0x313a15, access [0, 6]\nFAULT stack +0x1\n"
        self.assertIn("hosted AI", practice.whose_fault(3221225477, err))
        self.assertEqual(practice.whose_fault(0, err), "")


class LiveGif(unittest.TestCase):
    def test_an_empty_band_is_cut_from_every_frame(self):
        """Rows empty in all frames go, all but a few; a row drawn in one frame stays"""
        import numpy as np
        from PIL import Image
        import make_live_gif
        a, b = np.zeros((100, 8, 3), np.uint8), np.zeros((100, 8, 3), np.uint8)
        a[5, 3], b[95, 4], b[50, 2] = 255, 255, 255
        got = [np.asarray(f) for f in make_live_gif.squeeze([Image.fromarray(a), Image.fromarray(b)], keep=4)]
        self.assertEqual(got[0].shape, got[1].shape)
        self.assertEqual(got[0].shape[0], 4 + 1 + 4 + 1 + 4 + 1 + 4)
        self.assertEqual((int((got[0] > 0).any(axis=(1, 2)).sum()), int((got[1] > 0).any(axis=(1, 2)).sum())), (1, 2))


class ArmyScale(unittest.TestCase):
    """Scaling the army is build power (owner, 2027-01-02: "same problem as with scaling energy is scaling the army" / "turn it into a tool")"""

    def test_a_mammoth_holds_the_lab_nine_times_as_long(self):
        import army_scale
        (ms, mm), (ss, sm) = army_scale.takes(2200, 65000, 600), army_scale.takes(400, 7000, 600)
        self.assertEqual((round(ms), round(mm), round(ss), round(sm)), (108, 20, 12, 34))

    def test_only_turrets_that_reach_the_lab_count(self):
        import army_scale
        self.assertEqual(army_scale.at_labs([(0, 0, "coralab")], [(300, 0), (0, 400), (401, 0)], {"coralab": 300, "turret": 200}), [700])

    def test_a_row_tells_each_side_its_own(self):
        import army_scale
        C = {"big": (2000, 60000, 0, 1, 1, 0), "small": (100, 3000, 0, 1, 1, 0)}
        r = army_scale.rows([(10, True, "big"), (9000, True, "small"), (20, False, "small")], [(30, True, "big"), (40, False, "small")],
                            lambda f: {True: (3, [500]), False: (9, [])}, 9000, C)
        self.assertEqual(len(r), 1)      # a fighter of the next row is not in this one
        self.assertEqual({k: r[0][True][k] for k in ("turrets", "used", "metal", "big", "lost", "killed")}, dict(turrets=3, used=200.0, metal=2000, big=2000, lost=2000, killed=100))
        self.assertEqual((r[0][False]["turrets"], r[0][False]["big"], r[0][False]["killed"]), (9, 0, 2000))
        self.assertEqual(len(army_scale.table([r])), 2)


class EngineToolsClearTheField(unittest.TestCase):
    """The chat command "remove" takes no unit off: the firing range filled its map to 2,000 units and 6,331 bouts failed (runs/range_t2), and a
    duel's last round shot on in the next (runs/duel_sm3). The game's own message "removeunits" does"""

    def test_no_widget_of_ours_trusts_the_chat_command(self):
        import glob
        bad = [p for p in glob.glob("tools/*/LuaUI/Widgets/*.lua") if 'SendCommands("remove ' in open(p, encoding="utf8", errors="replace").read()]
        self.assertEqual(bad, [])


class AttacksOfAll(unittest.TestCase):
    """The attacks of a real game are all four players', not player 0's alone (v1a273's largest, 282 units, was left out)"""

    def test_the_log_of_all_players_is_read_where_there_is_one(self):
        import tempfile
        import attacks
        was = os.getcwd()
        with tempfile.TemporaryDirectory() as d:
            os.chdir(d)
            try:
                for r, names in (("a", ("infolog.txt", "infolog_all.txt")), ("b", ("infolog.txt",))):
                    os.makedirs(f"runs/{r}/g00")
                    for n in names:
                        open(f"runs/{r}/g00/{n}", "w").close()
                self.assertEqual(os.path.basename(attacks.log_of("a")), "infolog_all.txt")
                self.assertEqual(os.path.basename(attacks.log_of("b")), "infolog.txt")
            finally:
                os.chdir(was)


class Ghosts(unittest.TestCase):
    """A unit's place written once more after its death doesn't keep it alive (v1a273 27:00: 6,334 metal of theirs stood there dead)"""

    def rows(self, *lines):
        import watch
        return watch.parse_track(["\t".join(map(str, ln)) for ln in lines], {0})[0]

    def test_a_row_after_the_death_goes(self):
        u = self.rows(("F", 300), ("U", 7, 4, "armpw", 10, 10, 100, 0, "-"), ("D", 310, 7, 4, "armpw", 10, 10, 100, "-", 0, ""), ("F", 330), ("U", 7, 4, "armpw", 12, 10, 0, 10, "-"))
        self.assertEqual([r[0] for r in u[7][3]], [300])

    def test_a_new_unit_under_the_id_stays(self):
        u = self.rows(("F", 300), ("U", 7, 4, "armpw", 10, 10, 100, 0, "-"), ("D", 310, 7, 4, "armpw", 10, 10, 100, "-", 0, ""), ("F", 330), ("U", 7, 4, "armpw", 90, 10, 100, 0, "-"),
                      ("F", 900), ("U", 7, 4, "armpw", 95, 10, 100, 10, "-"))
        self.assertEqual([r[0] for r in u[7][3]], [300, 330, 900])


class Standing(unittest.TestCase):
    """Who stands about, and the reason our log gives (v1a273 27:30: 282 units stood with three times their army)"""
    FACTS = {"a": dict(armed=True, builder=False, air=False, speed=50, sight=400, range=300, cost=100)}

    def test_one_with_an_order_a_walk_or_a_foe_in_sight_does_not(self):
        import standing
        us = [(1, "a", 0, 0, 0, False), (2, "a", 0, 0, 10, False), (3, "a", 0, 0, 0, True), (4, "a", 2000, 0, 0, False)]
        self.assertEqual([x[0] for x in standing.about(us, [("a", 2300, 0)], self.FACTS)], [1])

    def test_the_dead_and_the_given_away_are_not_counted(self):
        import standing
        row = [(300, 0, 0, 100, "0", "-")]
        units = {1: (True, 0, "a", row), 2: (True, 0, "a", row), (3, 400): (True, 0, "a", row)}
        got = standing.minutes(units, [(900, 2)], 1800, self.FACTS)
        self.assertEqual(got[1]["army"], [100, 0])
        self.assertEqual(got[1]["about"], [100, 0])

    def test_the_reason_is_the_logs(self):
        import standing
        w = standing.reasons(["[ANV-RAIDP] f=1800 none: v=-3 held=inf", "[ANV-RAIDP] f=1900 none: v=-3 held=2", "[ANV-GATHER] f=1900 n=3"])
        self.assertEqual(dict(w[1]), {"barred by the attack out": 1, "none worth it": 1})


class Land(unittest.TestCase):
    """Work from the worktree goes to main in one command, and never over a change main has of its own"""

    def test_the_newest_landing_mark_is_found(self):
        import land
        self.assertEqual(land.last_landing(["a1 WIP rh: a death says", "b2 WIP rg = main", "c3 WIP qs = main"]), "b2")
        self.assertIsNone(land.last_landing(["a1 WIP rh: x = main thing"]))

    def test_what_is_changed_and_what_git_does_not_track(self):
        import land
        self.assertEqual(land.changed([" M core-rs/src/a.rs", "?? core-rs/b", " M docs/c"], "core-rs"), ["core-rs/src/a.rs"])

    def test_line_ends_are_no_difference(self):
        import tempfile
        import land
        with tempfile.TemporaryDirectory() as d:
            for side, x in (("a", b"1\r\n2\r\n"), ("b", b"1\n2\n")):
                os.makedirs(f"{d}/{side}")
                with open(f"{d}/{side}/f.rs", "wb") as fh:
                    fh.write(x)
            self.assertEqual(land.differ(f"{d}/a", f"{d}/b"), [])
            with open(f"{d}/b/f.rs", "ab") as fh:
                fh.write(b"3\n")
            self.assertEqual(land.differ(f"{d}/a", f"{d}/b"), ["f.rs"])

    def test_a_patchs_size(self):
        import land
        self.assertEqual(land.size("--- a\n+++ b\n+x\n+y\n-z\n"), (2, 1))


class Brief(unittest.TestCase):
    """The spectator is always asked what the new version claims, before what every game is watched for"""

    def test_the_versions_question_comes_first(self):
        import brief
        t = brief.brief("v1a300", "M", "Legion", "Cortex", "0", ["do attacks go on?"], "v1a299")
        self.assertLess(t.index("(THIS VERSION) do attacks go on?"), t.index("Pressure:"))
        self.assertEqual(brief.model("v1a300", ["v1a299", "v1a298", "v1a301", "notes"]), "v1a299")


class RolesOfAFinishedGame(unittest.TestCase):
    """The page reads all our players' log also once the game is over and its log split (owner: "i do not see any roles on v1a275")"""

    def test_the_roles_are_there_before_and_after_the_split(self):
        import tempfile
        import live
        line = "[t=00:00:45.49][f=0000330] Skirmish AI <Anarva-stable>: [ANV-ROLE] f=330 grows secs=73 guards_h=0 margin=0 theirs=-0 army=0 can=0 power=0"
        was = live.RUNS
        with tempfile.TemporaryDirectory() as d:
            live.RUNS = d
            try:
                g = os.path.join(d, "zz_roles", "g00")
                os.makedirs(g)

                def roles():
                    log = live.game("zz_roles").log
                    log.feed()
                    return [(r[1], r[2]) for r in live.chosen(log) if r[2] == "grow"]
                with open(f"{g}/infolog.txt", "w") as fh:
                    fh.write(line + " @t2\n")
                self.assertEqual(roles(), [(2, "grow")])
                os.replace(f"{g}/infolog.txt", f"{g}/infolog_all.txt")
                with open(f"{g}/infolog.txt", "w") as fh:
                    fh.write(line + "\n")
                self.assertEqual(roles(), [(2, "grow")])
            finally:
                live.GAMES.pop("zz_roles", None)
                live.RUNS = was


class CopiesOnlyGetFewer(unittest.TestCase):
    """No calculation of the AI's is written a second time (owner: "can you unify other functions too so there is no repetition and no room for error?")"""
    A = "fn a(&self) {\n    let foot = self.def(id).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32); // here\n}\n"

    def test_one_sum_under_other_names_is_found(self):
        import same_sum
        b = self.A.replace("fn a", "fn b").replace("foot", "side").replace("|d| (d.", "|x| (x.").replace("max(d.", "max(x.").replace("(id)", "(kind)")
        got = same_sum.copies({"x.rs": self.A + b}, 20)
        self.assertEqual([[p[1] for p in v] for _, _, v in got], [["a", "b"]])

    def test_another_sum_a_test_and_one_place_are_not(self):
        import same_sum
        other = self.A.replace("fn a", "fn b").replace("* 8", "* 4")
        tests = "#[cfg(test)]\nmod t {\n" + self.A.replace("fn a", "fn c") + "}\n"
        self.assertEqual(same_sum.copies({"x.rs": self.A + other + tests}, 20), [])

    def test_there_are_no_more_than_there_were(self):
        import same_sum
        with open("tools/same_sum.txt", encoding="utf8") as fh:
            most = [int(x) for x in fh.read().split()[:2]]
        self.assertIsNone(same_sum.over(same_sum.copies(same_sum.read("core-rs/src"), 30), most))


class SamePlay(unittest.TestCase):
    """Two versions are told the same only where every decision is: clocks and line numbers aside"""

    def test_same_and_not(self):
        import same_play
        a = same_play.lines("[ANV-GO] f=1 u=2 v=3 ~econ.rs:10\nreplayed in 39.8 s\n[ANV-GO] f=2 u=2 v=4\n")
        self.assertEqual(same_play.differ(a, same_play.lines("[ANV-GO] f=1 u=2 v=3 ~econ.rs:99\nreplayed in 40.4 s\n[ANV-GO] f=2 u=2 v=4\n")), [])
        self.assertEqual(len(same_play.differ(a, same_play.lines("[ANV-GO] f=1 u=2 v=3.1 ~econ.rs:10\n"))), 2)


class Press(unittest.TestCase):
    """Ground won and what came of it (owner, 2027-01-02: "turn pressure into continous pressure advantage with the reclaims")"""

    def test_a_fight_is_told_once_and_a_skirmish_not_at_all(self):
        import press
        fell = [(0, 0, 0, True, 1500), (900, 100, 0, False, 1500), (950, 9000, 0, True, 500), (9000, 0, 0, True, 2500)]
        self.assertEqual([(f[0], f[3], f[4]) for f in press.fights(fell)], [(900, 1500, 1500), (9000, 2500, 0)])


class WhyWorse(unittest.TestCase):
    """Two versions beside each other, and where the worse one loses (owner, 2027-01-02: "you need to always ask yourself why it plays worse")"""

    def test_the_first_stretch_it_trades_worse_is_named(self):
        import why_worse as w
        same = [[1000.0, 1000.0]] * 3
        self.assertIsNone(w.parted(same, same))
        self.assertEqual(w.parted(same, [[1000.0, 1000.0], [6000.0, 1000.0], [1000.0, 1000.0]]), 1)
        self.assertIsNone(w.parted(same, [[0.0, 1000.0]] * 3))  # the better one is not told worse

    def test_a_death_is_told_in_one_place_only(self):
        import why_worse as w
        lost = [(0, 0, 0, 0, 100, "a"), (30, 10, 10, 0, 100, "a"), (30, 9000, 0, 1, 150, "a"), (9000, 0, 0, 0, 50, "a")]
        self.assertEqual([s[0] for s in w.spots(lost)], [200, 150, 50])

    def test_a_unit_shot_as_it_was_begun_is_no_loss(self):
        import why_worse as w
        deaths = [(10, 1, True, 0, "armham", 0, 0, 100, "9", "corak"), (11, 2, True, 0, "armham", 0, 0, 100, "9", "corak")]
        self.assertEqual(len(w.losses({1: None}, deaths, {"armham": 130}, 100)), 1)


class Duel(unittest.TestCase):
    """Equal metal fights it out with no AI (owner, 2027-01-02: "yes but you still get more sheldons per one mammoth")"""

    def test_armies_are_of_equal_metal(self):
        import duel
        cost = {"cormort": 400, "corsumo": 2200}
        self.assertEqual(duel.army(["cormort"], 8800, cost), {"cormort": 22})
        self.assertEqual(duel.army(["cormort", "corsumo"], 8800, cost), {"cormort": 11, "corsumo": 2})

    def test_a_duel_with_the_sides_changed_is_read_back(self):
        """The second round has the pair's second army on the left: its share is still its own"""
        import duel
        plan = duel.plan(["S", "M"], 2)
        self.assertEqual(len(plan), 4)
        got = duel.results(["[DUEL] id=0 style=march secs=35 over=1 a=0.000 b=0.640", "[DUEL] id=1 style=march secs=35 over=0 a=0.600 b=0.000"], plan)
        self.assertEqual(got, {(("S", "M"), "march"): [(0.0, 0.64, True), (0.0, 0.6, False)]})


class PriceClose(unittest.TestCase):
    """The labs' price of a fighter is closed against what the kind did (CLAUDE.md, *every forecast is validated or invalidated*)"""

    def test_told_and_true_are_read(self):
        import price_close
        got = price_close.told(["[ANV-FAC] f=1 next a fighter corsumo=1.84(n=2 r=0.9 did=1.50[x:1/2 of 3/4] dps=254 hp=15600 c=2000 cost=2803 fight=4000 raid=1 prey=0 siege=0)"])
        self.assertEqual(got["corsumo"], [(1.0, 1.5, 1.84)])
        # the kind kills twice its loss in one hand and half of it in the other: as good as any
        g = {"g": {"ours": {"a": {"b": 20}, "b": {"a": 10}}, "theirs": {"a": {"b": 10}, "b": {"a": 20}}}}
        self.assertAlmostEqual(price_close.true(g, {"a": 100, "b": 100})["a"], 1.0)

    def test_agreement_runs_from_backwards_to_the_same(self):
        import price_close
        self.assertAlmostEqual(price_close.agree([1, 2, 3, 4], [10, 20, 30, 40]), 1.0)
        self.assertAlmostEqual(price_close.agree([1, 2, 3, 4], [40, 30, 20, 10]), -1.0)


class Academy(unittest.TestCase):
    """What is special about every unit, from its own file (owner, 2027-01-02: "you need to learn all of this about every unit" / "academy maybe")."""

    def test_a_unit_file_is_read(self):
        import academy
        t = academy.lua_table("""-- a note
            return { armmav = { autoheal = 50, health = 1800, speed = 50, customparams = { rangexpscale = "0.6", },
              weapondefs = { gun = { range = 365, damage = { default = 300 }, paralyzer = true, paralyzetime = 5 }, spare = { interceptor = 1 } },
              weapons = { [1] = { def = "GUN", onlytargetcategory = "NOTSUB" } } } }""")
        got = academy.traits(t["armmav"])
        self.assertEqual(got["heals itself in a fight"], "50 a second, whole again in 36 s")
        self.assertEqual((got["reach grows with experience"], got["stuns"]), ("up to 60 % farther", "5 s"))
        self.assertNotIn("shoots missiles down", got)      # a weapon in the file it doesn't carry

    def test_a_unit_page_tells_who_killed_whom(self):
        """Owner, 2027-01-02: "turn academy into a tool". Each side's kills apart; a unit its own side killed is no duel"""
        import academy
        dead = lambda ours, kind, by, killer: (900, 7, ours, 0, kind, 0, 0, 100, by, killer)  # noqa: E731
        game = academy.duels_in([dead(False, "corak", "1", "armfboy"), dead(False, "corak", "1", "armfboy"), dead(False, "corafus", "1", "armfboy"), dead(True, "armfboy", "2", "corkorg"),
                                 dead(True, "armpw", "1", "armfboy"), dead(True, "armpw", "9", "-")], {"1": True, "2": False}.get)
        self.assertEqual(game, {"ours": {"armfboy": {"corak": 2, "corafus": 1}}, "theirs": {"corkorg": {"armfboy": 1}}})
        said = academy.duel_lines("armfboy", {"v1a1": game}, {"armfboy": 1400, "corak": 50, "corkorg": 29000, "corafus": 9700}, {"armfboy", "corak", "corkorg"}, str)
        self.assertEqual(said[0], "ours, 1 games: killed 100 metal of fighters, 1 lost = 1,400 metal, 0.07 for each metal lost")
        self.assertIn("  against what costs under 200: killed 2 (100 metal), lost 0 (0)", said)
        self.assertEqual(said[-1], "  killed by: corkorg 1")
        U = {"armfboy": {}, "corak": {}}
        self.assertEqual(academy.find("fatboy", U, {"armfboy": "Fatboy", "corak": "Grunt"}.get), ["armfboy"])
        with self.assertRaises(SystemExit):
            academy.find("fat", U, {"armfboy": "Fatboy", "corak": "Grunt"}.get)

    def test_a_shot_is_told_by_type_and_speed(self):
        """A Recluse's three rockets start at 80: 3.1 s to their reach, not the 1.3 of their top speed, and 40 % of them landed (owner, 2027-01-02:
        "projectile speeds and types need to be tracked in the academy")"""
        import academy
        rocket = dict(weapontype="MissileLauncher", burst=3, range=575, weaponvelocity=450, startvelocity=80, weaponacceleration=70, reloadtime=3.9, damage={"default": 200})
        s = academy.shot(rocket)
        self.assertEqual((s["type"], round(s["secs"], 1), round(s["dps"])), ("rocket salvo", 3.1, 154))
        beam = academy.shot(dict(weapontype="BeamLaser", range=300, weaponvelocity=900, reloadtime=1, damage={"default": 50}))
        self.assertEqual((beam["type"], beam["secs"]), ("beam", 0.0))
        self.assertEqual(academy.shot_type(dict(weapontype="MissileLauncher", tracks=True, turnrate=100)), "homing rocket")
        self.assertEqual(academy.shot_type(dict(weapontype="Cannon")), "shell")
        u = dict(weapondefs={"r": rocket}, weapons={1: {"def": "R"}})
        self.assertIn("speed 80 to 450, 3.1 s in the air at reach 575, one every 3.9 s; paper 154 a second, lands 40% = 62 (90 shots, 2 games)",
                      academy.shot_rows("armx", u, {"armx_r": (90, 0.4, 2)})[0][2])
        t = academy.shot_tables({"armx": dict(u, speed=40)}, str.upper, {"armx_r": (900, 0.4, 2)})
        self.assertIn("| rocket salvo | 1 | 3.1 s | 40% |", t)
        self.assertIn("| ARMX | rocket salvo | 80 to 450 | 3.1 s | 575 | 154 | 40% | **62** |", t)
        text = f"a\n{academy.MARK[0]}\nold\n{academy.MARK[1]}\nb"
        self.assertEqual(academy.into_readme(text, "new"), f"a\n{academy.MARK[0]}\nnew\n{academy.MARK[1]}\nb")
        with tempfile.TemporaryDirectory() as d:
            log = os.path.join(d, "l.txt")
            with open(log, "w") as f:       # the last count of each player's pair; their own guns are not counted as fired
                f.write("[ANV-LAND] f=1 armx_r on corak shots=8 share=0.50 of 1 @t0\n[ANV-LAND] f=2 armx_r on corak shots=16 share=0.25 of 1 @t0\n"
                        "[ANV-LAND] f=2 armx_r on corak shots=4 share=1.00 of 1 @t1\n[ANV-LAND] f=3 corak_g on armx shots=9 share=1.00 of 1 @t0\n")
            self.assertEqual(academy.landed_in(log, "arm"), {"armx_r": [20, 8.0]})

    def test_free_hits_need_both_reach_and_speed(self):
        import academy
        facts = [("mav", 50, 365), ("com", 37.5, 300), ("pawn", 87, 180), ("rocket", 51, 475)]
        self.assertEqual(academy.hunts(facts, "mav"), (["com"], ["rocket"]))      # the Pawn catches it: no free prey


class UnitsAsTheyTraded(unittest.TestCase):
    """unit_trades.py and real_fire.py"""

    def test_a_kill_goes_to_who_struck_last_and_a_frame_is_no_loss(self):
        import unit_trades
        defs = {"legamph": (600, True), "corgol": (2000, True), "cormex": (50, False)}
        deaths = [(1, 0, "legamph", 0, 0, 100, 4, "corgol"), (2, 4, "corgol", 0, 0, 100, 0, "~legamph"), (3, 4, "corgol", 0, 0, 40, 0, "legamph"),
                  (4, 4, "cormex", 0, 0, 100, 0, "legamph")]
        lost, killed = unit_trades.trades(deaths, defs)
        self.assertEqual((dict(lost), dict(killed)), ({"legamph": 600, "corgol": 2000}, {"corgol": 600, "legamph": 2050}))

    def test_hits_are_read_with_their_weapons_name(self):
        import real_fire
        names, got = real_fire.hits(["D 9 WeaponDef_getName 7", "K 9 1 slegbar_clusternapalm", "E 3 120", "E 17 501 33 39.9 -22", "E 14 5"])
        self.assertEqual((names, got), ({7: "slegbar_clusternapalm"}, [(120, 33, 39.9, -22)]))


class EveryToolIsNamed(unittest.TestCase):
    """The README names every tool (owner, 2027-01-02: "all the tools named")."""

    def test_the_readme_lists_each_one_as_it_describes_itself(self):
        import tool_names
        with open(os.path.join(tool_names.ROOT, "README.md"), encoding="utf-8") as fh:
            readme = fh.read()
        got = readme.split(tool_names.START)[1].split(tool_names.END)[0].strip()
        self.assertEqual(got, tool_names.listing(), "run tools/tool_names.py")
        self.assertNotRegex(got, r"(?m): .{0,11}$")       # none without a description


class NothingLeftOutAfterAGame(unittest.TestCase):
    """Every real game keeps its full record (owner, 2027-01-02: "deep capture dropped? why :'((("): it was skipped untold for 30 games."""

    def test_the_next_game_skips_nothing(self):
        import next_game
        cmd = next_game.swing_cmd({"run": "v1a271", "format": "4v4", "map": "Salt Reef 1.1", "we": "Legion", "they": "Armada"})
        self.assertFalse([x for x in cmd if x.startswith("--no-")])


class AttackStories(unittest.TestCase):
    """Each attack told from its sending to its end (owner, 2027-01-02: "great analysis i hope you have all of that tooled")."""

    def test_an_attack_given_up_ahead_is_marked(self):
        import attacks
        sent = "[ANV-RAIDP] f=%d sent n=%d of 87 to (%s) v=0.2 %s worth=441/4639 fell=4588 loss=283/422 t=200 us=%d them=3317 hp=196 @t0"
        got = attacks.course([sent % (46087, 79, "8136,5848", "armwin", 13547), sent % (53077, 23, "1904,7024", "armdrag", 4497),
                              "[ANV-RAIDP] f=53077 end n=59 spot (8136,5848): called off for a larger one @t0",
                              "[ANV-RAIDP] f=54000 end: the party is dead, razed=37 @t0"])
        self.assertEqual([(r[2], r[3], r[8], r[9]) for r in got], [(79, "armwin", 59, "called off for a larger one"), (23, "armdrag", 0, "the party is dead, razed=37")])
        self.assertEqual([attacks.given_up_ahead(r) for r in got], [True, False])

    def test_what_became_of_those_sent_is_read_from_the_recorder(self):
        import attacks
        row = lambda f, x, order: (f, x, 0, 100, order, "")  # noqa: E731
        units = {1: (True, 0, "armpw", [row(0, 0, 10), row(300, 500, 0)]),      # stood from 300 on, no row since: alive
                 2: (True, 0, "armpw", [row(0, 0, 10), row(300, 500, 0), row(1100, 9, 0)]),   # fell standing; its id a new unit's since
                 3: (True, 0, "armham", [row(0, 0, 10), row(600, 900, 20)]),    # fell shooting
                 9: (True, 0, "armham", [row(0, 0, 0)])}                        # not of the attack
        deaths = [(900, 2, True, 0, "armpw", 500, 0, 100, "77", "armmerl"), (960, 3, True, 0, "armham", 900, 0, 100, "78", "armbull"),
                  (960, 9, True, 0, "armham", 0, 0, 100, "78", "armbull")]
        alive, near, lost, by, path = attacks.fate(units, deaths, {1, 2, 3}, (1000, 0), 0, 1200, lambda k: {"armpw": 50, "armham": 130}[k])
        self.assertEqual((alive, near, lost, by), (1, 500, {"still": 50, "shooting": 130}, {"armmerl": 1}))
        self.assertEqual([p[:3] for p in path], [[0, 3, 0], [600, 3, 2], [1200, 1, 1]])


class DestroyedByType(unittest.TestCase):
    """What each unit type destroyed (owner, 2027-01-02: "also no damage chart on the live page?")."""

    def test_kills_go_to_the_kind_that_made_them(self):
        import live
        side = {0: "us", 4: "them"}
        rows = [[300, 0, "armpw", 1, 1, 100, 4, "corak"], [600, 0, "armlab", 1, 1, 50, 4, "corak"],
                [900, 4, "corak", 1, 1, 100, None, "~armpw"],            # its weapon named it: ours
                [930, 4, "corak", 1, 1, 100, None, "~"],                 # killed, by whom isn't known: ours, unnamed
                [960, 0, "armsolar", 1, 1, 100, None, ""],               # reclaimed: nobody's
                [990, 0, "armlab", 1, 1, 100, 0, "armack"]]              # v1a269's Gantry: taken down by our own
        got = [(r[1], r[2], r[4], r[5]) for r in live.destroyed(rows, side, lambda k: {"armpw": 50, "armlab": 500, "corak": 40}.get(k, 155))]
        self.assertEqual(got, [(4, "corak", 1, 50), (4, "corak", 2, 300), (0, "armpw", 1, 40), (0, "-", 1, 40)])


class RolesOnThePage(unittest.TestCase):
    """Each player's role, and why, on the page (owner, 2027-01-02: "yeah add roles to the live page too")."""

    def test_a_role_says_why_it_changed(self):
        import live
        say = "[f=0001] Skirmish AI <Anarva>: [ANV-ROLE] f={} {} secs=73 guards_h=627{} @t0\n"
        rows = live.chosen(live.as_log(say.format(300, "grows", "") + say.format(3405, "arms", " margin=-90 theirs=555 army=21 can=493 power=150")))
        self.assertEqual([(r[0], r[1], r[2]) for r in rows], [(10, 0, "grow"), (113.5, 0, "arm")])
        self.assertEqual(rows[0][14], [], "an older game logged no reason")
        self.assertEqual(rows[1][14], ["their army is reckoned at 555 metal; ours with what we can still make in time is 90 short",
                                       "this player could still make 493 metal of units in time"])


class VersionsSideBySide(unittest.TestCase):
    """Practice games of several versions read by a tool, not by hand (owner, 2027-01-02: "great approach, do you have it tooled?")."""

    def test_the_grower_is_who_makes_the_most(self):
        """v1a272: parts changed hands and the one named first to grow was read, 74 metal a second where Player 1 made 709. The opposite:
        an enemy who makes more is not ours"""
        import versions
        stats = {(t, 36): (100.0, inc, 0) for t, inc in enumerate((709.0, 84.0, 64.0, 74.0, 900.0, 1.0, 1.0, 1.0))}
        got = versions.row(stats, [(600, 3, "grows"), (900, 0, "grows")], {}, 36, 4)
        self.assertEqual((got[2], got[3]), (709.0, 64.0))

    def test_a_row_names_the_grower_the_poorest_and_who_fell(self):
        import versions
        stats = {(0, 18): (100.0, 27.0, 500.0), (1, 18): (900.0, 65.0, 900.0), (2, 18): (4000.0, 50.0, 9.0), (3, 18): (1.0, 40.0, 9.0)}
        roles = [(0.2, 1, "grows"), (2.0, 1, "arms")]
        self.assertEqual(versions.row(stats, roles, {(0, 18): (30, 7), (1, 18): (12, 1), (3, 16): (0, 9)}, 18, 2), (1000.0, 4001.0, 65.0, 27.0, 42, 8, 9))
        del stats[0, 18]   # it fell: nothing of it, and it is the poorest
        self.assertEqual(versions.row(stats, roles, {}, 18, 2), (900.0, 4001.0, 65.0, 0, 0, 0, 0))
        self.assertIsNone(versions.row(stats, roles, {}, 24, 2), "the game isn't there yet")

    def test_roles_are_told_with_their_times(self):
        import versions
        self.assertEqual(versions.spans([(0.5, 1, "grows"), (2.0, 1, "arms"), (3.25, 1, "grows")], 20), "T1 grows 0:30-2:00, arms 2:00-3:15, grows 3:15-20:00")


class PageWarm(unittest.TestCase):
    """The page's first look at a game (owner, 2027-01-01: "the page is so slow")."""

    def test_the_newest_real_games_without_a_copy_are_worked_out_ahead(self):
        import live
        names = ["v1a268", "e2e_v1a268", "owner_2027-01-01b"] + [f"v1a{n}" for n in range(267, 240, -1)]
        got = live.cold(names, lambda r: r == "v1a268")
        self.assertEqual(got, [f"v1a{n}" for n in range(267, 258, -1)])   # the ten newest, less the one kept
        self.assertEqual(live.cold(names, lambda r: True), [])


class WaitingHunters(unittest.TestCase):
    """A unit that stands still writes no row: it is where its last one put it, until it dies (hunt_arrive.py left each one that waited out)."""

    def test_one_that_stands_is_where_it_last_was(self):
        import hunt_arrive
        rows = {100: (5, 6, 100, 10, 0)}
        seen = {7: (rows, "armpw", True, [100])}
        self.assertEqual(hunt_arrive.where(seen, {}, 7, 900)[:2], (5, 6))
        self.assertIsNone(hunt_arrive.where(seen, {7: 500}, 7, 900), "dead by then")
        self.assertIsNone(hunt_arrive.where(seen, {}, 7, 50), "not yet made")


if __name__ == "__main__":
    unittest.main()
