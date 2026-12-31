exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/command.rs',[
("    /// Only while it has no lab (`labless`): asked so for every lab, v1a118's T3 put an Advanced Vehicle Plant up at 5:14\n    /// beside the ally's of 3:31 (replayed)\n",
"""    /// Only while it has no lab (`labless`): asked so for every lab, v1a118's T3 put an Advanced Vehicle Plant up at 5:14
    /// beside the ally's of 3:31 (replayed). And an energy producer always (`slowed`): it answers the shortage it waits for. Put behind a
    /// small one that was to pay for it, the Advanced Solar was its builder's next order in 12 of 115 cases, and in 78 it never came
    /// (v1a255, v1a256 6:00-31:00): 26 Solars a player before the first Fusion Reactor, where players have 11
"""),
("frame_pace(d.factory && self.labless(), d.build_time,","frame_pace(slowed(d.factory && self.labless(), self.is_e_answer(d, g)), d.build_time,"),
("        let lab = |def: i32| self.def(def).is_some_and(|d| d.factory);\n        paced.retain(|u, _| self.world.own.get(u).is_some_and(|o| lab(o.def) || matches!(o.job, Job::Build { def, .. } if lab(def))));",
"        let lab = |def: i32| self.def(def).is_some_and(|d| d.factory);\n        let slow = |def: i32| self.def(def).is_some_and(|d| slowed(d.factory, self.is_e_answer(d, g)));\n        paced.retain(|u, _| self.world.own.get(u).is_some_and(|o| lab(o.def) || matches!(o.job, Job::Build { def, .. } if slow(def))));"),
("/// Only the lab of a team without one (`lab`) is built slower: such a team makes nothing at all, and waiting for the last few energy cost\n/// v1a119's T3 25 minutes. Anything else short of energy waits as before, for a producer first\n",
"/// Only what `slowed` names (`lab`) is built slower. Anything else short of energy waits, for a producer first\n"),
("/// The seconds a builder's frame of `build` build time takes that the energy pays","""/// What is built slower rather than not at all where the energy is short: the lab of a team without one, which makes nothing at all (waiting
/// for the last few energy cost v1a119's T3 25 minutes), and an energy producer, which ends the shortage (`Brain::e_frame`)
fn slowed(first_lab: bool, makes_energy: bool) -> bool {
    first_lab || makes_energy
}

/// The seconds a builder's frame of `build` build time takes that the energy pays"""),
("mod frame_pace_tests {\n    use super::frame_pace;\n","mod frame_pace_tests {\n    use super::{frame_pace, slowed};\n\n"
"""    /// v1a256: an Advanced Solar (7,950 build time, 5,000 energy) of a constructor (80 power) 124 energy short is put up slower, not left for
    /// a Solar. The opposites: on nothing to spare it waits, and a building that makes no energy is never slowed
    #[test]
    fn a_generator_a_little_short_is_built_slower() {
        let fast = 7950.0 / 80.0;
        let lacks = |secs: f32, inc: f32| (5000.0 - inc * secs > 0.0).then_some((13, 5000.0 - inc * secs));
        let inc = (5000.0 - 124.0) / fast;
        let (s, pace) = frame_pace(slowed(false, true), 7950.0, fast, 80.0, 480.0, true, |s| lacks(s, inc)).unwrap();
        assert!(s > fast && s < fast + 5.0, "{s}");
        assert!(pace.is_some_and(|p| p < 80.0), "{pace:?}");
        assert!(frame_pace(slowed(false, true), 7950.0, fast, 80.0, 480.0, true, |s| lacks(s, 0.0)).is_err());
        assert!(frame_pace(slowed(false, false), 7950.0, fast, 80.0, 480.0, true, |s| lacks(s, inc)).is_err());
    }
"""),
])
ed('core-rs/src/brain/econ.rs',[("    fn is_e_answer(&self, p: &Def, g: &Game) -> bool {","    pub(crate) fn is_e_answer(&self, p: &Def, g: &Game) -> bool {")])
ed('core-rs/src/brain/jobs/energy.rs',[("            let clear = work / b.reclaim_speed.max(f32::EPSILON);\n","""            let clear = work / b.reclaim_speed.max(f32::EPSILON);
            // (as slow as the energy pays, where that is slower: `e_frame`)
            let tb = self.e_frame(g, bid, b, d, (tt + clear, tb), false).map_or(tb, |x| x.0);
""")])
