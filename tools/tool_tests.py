"""Tests of the analysis tools (run by gate.py beside `cargo test`): a tool's fixed failure stays fixed.

    python -I tools/tool_tests.py
"""
import os
import re
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import army_close  # noqa: E402
import attack  # noqa: E402
import fight_close  # noqa: E402
import hold_check  # noqa: E402
import stop_gates  # noqa: E402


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


class TapeWrappers(unittest.TestCase):
    """Every engine question the core asks is wired in the replay's table (`tools/gen_tape.py` run after the change).
    `WeaponDef_getHighTrajectory` was asked and not wired: every replay and all 8 memory games of a version ended at their
    first weapon (2026-12-22, `play_nx`, `decide_f0`)"""

    @staticmethod
    def missing(sources, table):
        asked = set()
        for s in sources:
            asked |= set(re.findall(r"cb!\(\s*[\w.]+\s*,\s*([A-Z]\w+)", s))
        return sorted(asked - set(re.findall(r"c\.(\w+) = Some", table)))

    def test_every_question_is_wired(self):
        src = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "core-rs", "src")
        files = [os.path.join(d, f) for d, _, fs in os.walk(src) for f in fs if f.endswith(".rs") and f != "tape_gen.rs"]
        texts = [open(f, encoding="utf-8").read() for f in files]
        # `install` alone: the core's own table, `install_all` is a hosted AI's
        gen = open(os.path.join(src, "tape_gen.rs"), encoding="utf-8").read()
        table = gen[gen.index("pub fn install("):]
        end = table.find("\n}", 1)
        # the orders and the log are wrapped by hand (`tape.rs` `table_with`); `Name` is the macro's own example
        by_hand = re.findall(r"c\.(\w+) = Some\(w_(?:command|log)\)", open(os.path.join(src, "tape.rs"), encoding="utf-8").read())
        self.assertEqual(len(by_hand), 2)
        self.assertEqual([n for n in self.missing(texts, table[:end]) if n not in by_hand + ["Name"]], [])

    def test_a_missing_one_is_told(self):
        self.assertEqual(self.missing(["cb!(g, Unit_getPos, u) + cb!(g, Unit_getDef, u)"], "c.Unit_getPos = Some(w)"), ["Unit_getDef"])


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


class Doors(unittest.TestCase):
    """The questions many parts ask are counted at their one door, so the gates see them: `raid_home` had no count, and
    892,130 of them in 11 minutes stood behind a part told as 390 calls a minute (v1a80 replayed; owner, 2026-12-22:
    "completely unacceptable and your gates should tell you taht")"""

    DOORS = {"raid_home": "ask.home", "foe_reach": "ask.reach", "their_builder_reach": "ask.reach", "ours_in": "ask.ours",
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
        self.assertIn("{legion_option(args.side0, args.side1)}", src[src.index("[modoptions]"):src.index("ishost=1")])
        return run_match.legion_option(side0, side1)

    def test_the_option_is_set_for_legion_alone(self):
        self.assertIn("experimentallegionfaction=1;", self.script("Legion", "Cortex"))
        self.assertIn("experimentallegionfaction=1;", self.script("Armada", "Legion"))
        self.assertEqual(self.script("Cortex", "Armada"), "")


if __name__ == "__main__":
    unittest.main()
