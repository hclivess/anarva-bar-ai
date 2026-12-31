def ed(p,prs):
    t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
    for a,b in prs: assert t.count(a)==1,(p,a[:70],t.count(a)); t=t.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
ed('core-rs/src/brain/army.rs',[
("    /// the building of theirs the party was sent at, where one was known there (none: a spot guessed)\n","""    /// what it was weighed to bring in all, less what it costs, and the frame it is to be done by (`goals_cost`)
    pub raid_pays: (f32, i32),
    /// the building of theirs the party was sent at, where one was known there (none: a spot guessed)
"""),
("    /// Whether a goal may take `u`: one of the body, or one on a hunt and nothing else, whose hunt it then calls off and pays for\n    /// (`hunts_cost`)\n","    /// Whether a goal may take `u`: one of the body, or one on a hunt or a goal of our own, which it then calls off and pays for\n    /// (`hunts_cost`, `goals_cost`)\n"),
("            || self.hunt.contains_key(u)\n                && !self.mend.contains_key(u)\n                && self.goal_at(*u).is_none()\n","            || (self.hunt.contains_key(u) || self.goal_at(*u).is_some())\n                && !self.mend.contains_key(u)\n"),
("            .chain(lent)\n            // one with an enemy on it this tick","""            .chain(lent)
            // - and the allies' on goals of ours: those can be called off for this one (`goals_cost`)
            .chain(self.army.out.iter().flat_map(|p| p.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1))))
            // one with an enemy on it this tick"""),
("                    + hunts_cost(&ids, &self.army.hunt, &self.army.hunt_gain);\n","""                    + hunts_cost(&ids, &self.army.hunt, &self.army.hunt_gain)
                    + goals_cost(&ids, &self.army.out, t, f);
"""),
("                best = Some(Goal {\n","                best = Some(Goal {\n                    t,\n"),
("struct Goal {\n    v: f32,\n","struct Goal {\n    v: f32,\n    t: f32,\n"),
("/// The goal a search found best: its value a second,","/// The goal a search found best: its value a second, the seconds it takes,"),
("Some(Goal { v, at, id, party,","Some(Goal { v, t, at, id, party,"),
("                self.army.raid_at = at;\n                for &(u, ..) in &ours {\n","""                self.army.raid_at = at;
                self.army.raid_pays = (v * t, f.saturating_add((t * FPS) as i32));
                // the smaller goals it takes fighters from are off: what is left of their parties is free again
                for p in self.army.out.iter_mut().filter(|p| p.is_out() && party.iter().any(|m| p.has(m.0))) {
                    g.log(&format!("[ANV-RAIDP] f={f} end n={} spot ({:.0},{:.0}): called off for a larger one", p.raid.len() + p.raid_allies.len(), p.raid_at.x, p.raid_at.z));
                    self.army.rested.extend(p.raid.keys().filter(|u| !ours.iter().any(|m| m.0 == **u)));
                    *p = Party::default();
                }
                for &(u, ..) in &ours {
"""),
("    /// The buildings it is sent at: the one it goes to and the rest of the field\n","""    /// Whether `u` goes with it, ours or an ally's
    fn has(&self, u: i32) -> bool {
        self.raid.contains_key(&u) || self.raid_allies.contains_key(&u)
    }

    /// The buildings it is sent at: the one it goes to and the rest of the field
"""),
("/// Whether a hunt weighed again keeps its hunters from another raider:","""/// What the goals out cost that a new one of `t` seconds with `ids` calls off: what each would still bring a second until it is done,
/// for as long as the new one takes. So a new one pays only when it brings more a second than those, and one about to arrive is
/// left alone (it can go after). Bound to their goals for good, 41 of 115 fighters were on small ones and 13 free (median) at 775 looks
/// from 30:00 to 42:00 of v1a256: every large target "lost", with twice their army
fn goals_cost(ids: &[i32], out: &[Party], t: f32, f: i32) -> f32 {
    let off = out.iter().filter(|p| ids.iter().any(|&u| p.has(u)));
    off.map(|p| p.raid_pays.0.max(0.0) * t / ((p.raid_pays.1 - f) as f32 / FPS).max(1.0 / FPS)).sum()
}

/// Whether a hunt weighed again keeps its hunters from another raider:"""),
("        army.raid.insert(4, Vec3::default());\n        let go: Vec<i32> = (1..=5)","        army.lent.insert(4, (0, Vec3::default()));\n        let go: Vec<i32> = (1..=5)"),
("to be mended or already on a goal is not taken, and","to be mended or lent to an ally is not taken, and"),
("    /// Forge, 2026-12-30: an army with nothing to walk to stays where it is","""    /// v1a256 30:00-42:00: a party of 5 with 400 s to walk for 300 gives way to a large goal of 9,000 in 400 s, and pays for it once
    /// however many go. The opposite: with 4 s left it is worth 30,000 to them, so it is finished first; a goal none of them is on is free
    #[test]
    fn a_larger_goal_calls_off_a_small_one_but_not_one_about_to_arrive() {
        let mut p = super::Party { raid_pays: (300.0, 12_000), ..Default::default() };
        p.raid.extend((1..=4).map(|u| (u, Vec3::default())));
        p.raid_allies.insert(5, (7, Vec3::default()));
        let mut army = super::Army::default();
        army.members.extend(1..=4);
        army.out.push(p);
        assert!(army.may_go(&1));
        let cost = |ids: &[i32], f| super::goals_cost(ids, &army.out, 400.0, f).round();
        assert_eq!((cost(&[1, 2, 5, 9], 0), cost(&[5], 0), cost(&[9], 0)), (300.0, 300.0, 0.0));
        assert_eq!(cost(&[1], 11_880), 30_000.0);
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1], 0), 400.0) > 0.0);
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1], 11_880), 400.0) < 0.0);
    }

    /// Forge, 2026-12-30: an army with nothing to walk to stays where it is"""),
])
