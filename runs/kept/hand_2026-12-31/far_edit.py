exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/army.rs',[
("""            let wins = |us: &[(i32, f32)], foe: &[(i32, f32)]| {
                let us = super::econ::merge_kinds(us);
                self.force_of(&us, foe).strength() > self.force_of(foe, &us).strength()
            };
            // whom it can call:""","""            // a gun of ours they can't get to before help is there fires, but takes none of their fire (`meets`): its health is no part of ours
            let reach = foe.iter().filter_map(|x| self.def(x.0)).map(|d| (d.range_ground, d.speed)).fold((0.0f32, 0.0f32), |a, b| (a.0.max(b.0), a.1.max(b.1)));
            let far: f32 = ours.iter().filter(|(p, d)| reaches(*p, d.id) && !meets(p.d2(&at), reach, now)).map(|x| x.1.health).sum();
            let ours_there = |us: &[(i32, f32)], foe: &[(i32, f32)]| {
                let f = self.force_of(us, foe);
                Force { hp: (f.hp - far).max(0.0), ..f }.strength()
            };
            let wins = |us: &[(i32, f32)], foe: &[(i32, f32)]| {
                let us = super::econ::merge_kinds(us);
                ours_there(&us, foe) > self.force_of(foe, &us).strength()
            };
            // whom it can call:"""),
("let (a, b) = (self.force_of(&us, &foe).strength(), self.force_of(&foe, &us).strength());\n                let m: f32 = us.iter()","let (a, b) = (ours_there(&us, &foe), self.force_of(&foe, &us).strength());\n                let m: f32 = us.iter()"),
("#[cfg(test)]\nmod home_first_tests {\n    use super::*;\n","""/// Whether a group with guns of `reach.0` walking `reach.1` a second gets to one of our buildings `off` away within `now` seconds, so that the
/// building takes part of its fire. A Basilica doesn't: five of them held 39,260 metal of theirs "with those at hand" at 50:14 of v1a256, and
/// at 16 of 45 such answers of v1a258 no moving unit of ours had the attackers in range
fn meets(off: f32, reach: (f32, f32), now: f32) -> bool {
    // along: the straight way, a bound: what they get to at the soonest
    off <= reach.0 + reach.1 * now.max(0.0)
}

#[cfg(test)]
mod home_first_tests {
    use super::*;

    /// v1a256 50:14: a Basilica 4,000 off takes no hit for the base while help walks 30 s, so with it alone nobody holds it. The opposite: a
    /// Bulwark 700 off is walked up to and does
    #[test]
    fn a_gun_out_of_their_way_takes_none_of_their_fire() {
        assert!(!meets(4000.0, (450.0, 40.0), 30.0));
        assert!(meets(700.0, (450.0, 40.0), 30.0));
        assert_eq!(Force { dps: 300.0, hp: 0.0 }.strength(), 0.0);
    }
"""),
])
