exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/team.rs',[
("""    /// Which of our players leads its side's attack:""","""    /// Who of each side grows while the others protect it: ally side, team, frame last told, the seconds the enemy needs to its base,
    /// whether it is the one (`grows`)
    static GROW: std::cell::RefCell<Vec<(i32, i32, i32, f32, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Which of our players leads its side's attack:"""),
("""    ATTACK.with(|a| a.borrow_mut().clear());""","""    ATTACK.with(|a| a.borrow_mut().clear());
    GROW.with(|a| a.borrow_mut().clear());"""),
("""/// Whether `team` leads the one attack of its side:""","""/// Whether `team` is the one of its side that grows, the others its guard: the player the enemy needs longest to reach (`secs`), kept
/// until it falls silent. Each tells its seconds and is named only a round later, when all have told. Looked up and taken in one hold
/// of the book, as `claim`. One left alone has nobody to guard it and grows for nobody: it makes its own army.
/// Owner, 2027-01-01: "make one anarva eco while the others protect it". The Fallendell 3v3 (`ours-bar`): one of the three who won put 5 %
/// of its metal to 12:00 into fighters behind allies with 34 and 44, and made 471 metal a second at 28:00; our three each put in 51 to 56 %
/// and made 25 to 33
pub fn grows(ally: i32, team: i32, frame: i32, secs: f32) -> bool {
    GROW.with(|r| {
        let mut r = r.borrow_mut();
        r.retain(|a| (0..=2 * army::REDECIDE_FRAMES).contains(&(frame - a.2)));
        let was = r.iter().find(|a| (a.0, a.1) == (ally, team)).copied();
        r.retain(|a| (a.0, a.1) != (ally, team));
        let others = || r.iter().filter(|a| a.0 == ally);
        let farthest = others().all(|a| a.3 < secs || (a.3 == secs && a.1 > team));
        let it = others().next().is_some() && was.is_some_and(|w| w.4 || (farthest && !others().any(|a| a.4)));
        r.push((ally, team, frame, secs, it));
        it
    })
}

/// Whether a unit of this `cost` may be made by who grows: a fighter only of the metal its forecast would throw away (`spill`), as the
/// grower's army is its allies'; anything else as ever
pub fn grower_makes(fighter: bool, cost: f32, spill: f32) -> bool {
    !fighter || spill >= cost
}

#[cfg(test)]
mod grows_tests {
    use super::{army::REDECIDE_FRAMES, grower_makes, grows};

    /// Fallendell 3v3, 2027-01-01: our three made the same army each and nobody grew. One does, the farthest from the enemy
    #[test]
    fn one_of_a_side_grows_until_it_falls() {
        let all = |f: i32, on: &[(i32, f32)]| on.iter().map(|&(t, s)| grows(95, t, f, s)).collect::<Vec<_>>();
        let side = [(1, 60.0), (2, 90.0), (3, 70.0)];
        assert_eq!(all(300, &side), [false; 3], "nobody before all have told");
        assert_eq!(all(600, &side), [false, true, false]);
        assert_eq!(all(900, &[(1, 99.0), (2, 90.0), (3, 70.0)]), [false, true, false], "kept, whatever moves");
        let after = 900 + 2 * REDECIDE_FRAMES + 1;
        all(after - REDECIDE_FRAMES, &[(1, 60.0), (3, 70.0)]);
        assert_eq!(all(after, &[(1, 60.0), (3, 70.0)]), [false, true], "it fell: the next one");
    }

    /// The opposite: nobody grows without a guard, and the grower still makes builders, and fighters of what it would throw away
    #[test]
    fn alone_nobody_grows_and_spare_metal_arms() {
        assert!(!grows(96, 1, 300, 60.0) && !grows(96, 1, 600, 60.0));
        assert!(!grower_makes(true, 130.0, 0.0) && grower_makes(true, 130.0, 400.0) && grower_makes(false, 130.0, 0.0));
    }
}

/// Whether `team` leads the one attack of its side:"""),
("""        self.shared_at = Some(g.frame);
        self.read_labs(g);
        let (ally, team, frame) = (g.ally, g.team, g.frame);
""","""        self.shared_at = Some(g.frame);
        self.read_labs(g);
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        // who of us grows, and who guards it
        let secs = self.meet_secs();
        let it = crate::tape::shared(g.id, &format!("Anv_grows {secs}"), || vec![f64::from(grows(ally, team, frame, secs))]);
        let it = it.first().is_some_and(|&x| x > 0.0);
        if it != self.grower {
            self.grower = it;
            g.log(&format!("[ANV-ROLE] f={frame} {} secs={secs:.0}", if it { "grows" } else { "guards" }));
        }
"""),
])
ed('core-rs/src/brain/mod.rs',[
("    pub shared_at: Option<i32>,","    pub shared_at: Option<i32>,\n    /// whether we are the one of our side that grows while the others guard it (`team::grows`)\n    pub grower: bool,"),
("            shared_at: None,","            shared_at: None,\n            grower: false,"),
])
ed('core-rs/src/brain/econ.rs',[
("""        // which first: the most gained a second of what holds the unit back, the plant's time,""","""        // who grows for the side leaves the army to its guards, but for metal it would throw away (`team::grows`)
        if self.grower {
            let cost = |u: i32| self.def(u).map_or(0.0, |d| d.cost_m);
            picks.retain(|p| super::team::grower_makes(p.2 == "fighter", cost(p.1), eco.spill_m));
        }
        // which first: the most gained a second of what holds the unit back, the plant's time,"""),
])
ed('core-rs/src/play.rs',[("""            // the fronts our allied AIs hold, and who holds them
            "shared" if key.starts_with("Anv_allyFronts ") => {""","""            // who of the side grows while the others guard it
            "shared" if key.starts_with("Anv_grows ") => {
                let secs: f32 = key.split(' ').nth(1).and_then(|w| w.parse().ok()).unwrap_or(0.0);
                let got = crate::brain::team::grows(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame, secs);
                format!("{}\\t{}", n(1.0), n(f64::from(got)))
            }
            // the fronts our allied AIs hold, and who holds them
            "shared" if key.starts_with("Anv_allyFronts ") => {""")])
