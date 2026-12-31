exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
p='core-rs/src/brain/econ.rs'
t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
def cut(a,b,new):
    global t
    assert t.count(a)==1,(t.count(a),a[:60]); i=t.index(a); j=t.index(b,i); t=t[:i]+new+t[j:]
cut("    /// The working generator of ours it pays `bid` best a second to reclaim, from `at`","    /// The builder sent to reclaim `first` and the wrecks after it",'''    /// The working generator of ours it pays `bid` best a second to reclaim, from `at`: one we have outgrown, a larger kind standing, whose
    /// energy we can do without to the end of the forecast. Owner, 2026-12-31: "learn to scale, learn to reclaim inefficient buildings". 164 of
    /// the recorded players reclaimed 1,386 Solar Collectors, half of them at 18-24 minutes, 1.2 minutes after their first Fusion Reactor with
    /// the energy store 78 % full; on 292 of the places something stood within 3 minutes, so it was mostly for the metal
    /// (runs/kept/scale_2026-12-31/why.py). Giving one up is a draw like a lab's (`e_decide`, `outgrown`). Priced as made again in the largest
    /// kind standing, 92 were ordered away in v1a258: T3 gave up 51 Solars from 25:00 to 35:00 while it built 65 Solars and Wind Turbines, for a
    /// surplus its forecast saw only later. Returns it, its place, the value and the seconds busy
    fn outdated(&self, g: &Game, eco: &Eco, bid: i32, at: Vec3) -> Option<(i32, Vec3, f32, f32)> {
        let b = self.world.own.get(&bid).and_then(|o| self.def(o.def)).filter(|b| b.can_reclaim && b.reclaim_speed > 0.0 && b.speed > 0.0)?;
        let olds: Vec<(i32, f32, &Def, Vec3)> = self
            .old_energy(g)
            .filter_map(|(id, e, _)| self.world.own.get(&id).and_then(|o| Some((id, e, self.def(o.def)?, o.pos))))
            .collect();
        let largest = olds.iter().map(|x| x.1).fold(0.0, f32::max);
        let taken = |p: Vec3| self.world.own.values().any(|q| q.id != bid && matches!(q.job, Job::Reclaim(x) if x == p));
        // what others reclaim already is gone as well, and what overflows here goes to an ally who lacks it
        let (gone, olds): (Vec<_>, Vec<_>) = olds.into_iter().filter(|x| x.1 < largest).partition(|x| taken(x.3));
        let others = gone.iter().map(|x| x.1).sum::<f32>() + self.allies_lack_e;
        let h = self.horizon(g);
        let busy = |x: &(i32, f32, &Def, Vec3), walk: f32| walk + x.2.build_time / b.reclaim_speed;
        let rate = |x: &(i32, f32, &Def, Vec3)| x.2.cost_m / busy(x, x.3.d2(&at) / b.speed).max(f32::EPSILON);
        // the best of each kind, the best kind first
        let mut best: BTreeMap<i32, (i32, f32, &Def, Vec3)> = BTreeMap::new();
        // along: the nearest of a kind by the line, all of them about home; the one chosen is timed over the ground
        for x in olds {
            if best.get(&x.2.id).is_none_or(|y| rate(&x) > rate(y)) {
                best.insert(x.2.id, x);
            }
        }
        let mut best: Vec<_> = best.into_values().collect();
        best.sort_by(|x, y| rate(y).total_cmp(&rate(x)));
        best.into_iter().find_map(|x| {
            let busy = busy(&x, self.walk_own(b, at, x.3, b.build_distance));
            let (secs, total, make) = outgrown(x.1 + others, busy, h)?;
            let safe = self.e_decide(g, bid, x.2.id, busy, 0.0, secs, total, make, false).is_none() && self.foe_reach(g, x.3) > busy;
            safe.then(|| (x.0, x.3, x.2.cost_m * eco.p_m, busy))
        })
    }

''')
cut("/// What giving up a generator of `e` energy a second brings: its metal","    #[test]\n    fn a_generator_goes_when_its_energy_is_thrown_away",'''/// Giving up `e` energy a second `busy` seconds from now, as a draw for `e_decide`: over the seconds left of the forecast's `h`, its energy
/// in them, and what it makes from then on; none where the forecast ends first
fn outgrown(e: f32, busy: f32, h: f32) -> Option<(f32, f32, f32)> {
    let secs = h - busy;
    (secs > 0.0).then_some((secs, e * secs, -e))
}

#[cfg(test)]
mod outdated_tests {
    use super::{EDraw, e_short, outgrown};

    /// Whether 20 energy a second (a Solar Collector) can be given up, with `others` beside it: a store of 2,000 over `h` seconds, `thrown`
    /// of it a second lost
    fn goes(path: &[f32], thrown: &[f32], others: f32) -> bool {
        let h = path.len() as f32;
        let (secs, total, make) = outgrown(20.0 + others, 13.0, h).unwrap();
        e_short(path, thrown, &[], 2000.0, h, &[&EDraw { from: 13.0, freed: 0.0, secs, total, make }], |_| 0.0).is_none()
    }

    /// v1a258 T3 25:00: a store half empty that fills only once the Fusion Reactor stands keeps its Solars until then. The opposites: with a full
    /// store thrown over to the end one goes, not where an ally lacks that energy, and none when the forecast ends before it is gone
''')
i=t.index("    #[test]\n    fn a_generator_goes_when_its_energy_is_thrown_away"); j=t.index("\n}\n",i)+3
t=t[:i]+'''    #[test]
    fn a_generator_goes_when_its_energy_is_never_missed() {
        let full = [2000.0; 300];
        assert!(goes(&full, &[60.0; 300], 0.0));
        assert!(!goes(&full, &[60.0; 300], 100.0));
        let later: Vec<f32> = (0..300).map(|s| if s < 200 { 1000.0 - 4.9 * s as f32 } else { 2000.0 }).collect();
        let thrown: Vec<f32> = (0..300).map(|s| if s < 200 { 0.0 } else { 700.0 }).collect();
        assert!(!goes(&later, &thrown, 0.0));
        assert_eq!(outgrown(20.0, 500.0, 480.0), None);
    }
}
'''+t[j:]
a="    /// Energy/s the forecast throws away over the `left` seconds from `after`, each second at most `cap` of it\n"
cut(a,"    /// The baseline's energy gaps with `extra`","")
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
ed('core-rs/src/brain/team.rs',[("        self.shared_at = Some(g.frame);\n        self.read_labs(g);\n","""        self.shared_at = Some(g.frame);
        self.read_labs(g);
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        // read as the allies' starts are, inside a world read: outside one, the replay told it as a question asked out of
        // turn and parted from the game (the check game of 77475d4)
        let seen = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyNeeds {ally}"), || needs(ally, team, frame))
        };
        // the energy a second they miss, over the time we plan for: what overflows here goes to them (`outdated`)
        self.allies_lack_e = seen.as_chunks::<5>().0.iter().map(|c| c[4] as f32).sum::<f32>() / eco.run_plan.max(1.0);
"""),
("""        let (ally, team, frame) = (g.ally, g.team, g.frame);
        // read as the allies' starts are, inside a world read: outside one, the replay told it as a question asked out of
        // turn and parted from the game (the check game of 77475d4)
        let seen = {
            let _reader = crate::cause::Reader::new();
            crate::tape::shared(g.id, &format!("Anv_allyNeeds {ally}"), || needs(ally, team, frame))
        };
        for (r,""","        for (r,")])
t=open('core-rs/src/brain/mod.rs',encoding='utf8',newline='').read()
import re
m=re.search(r'( *)(pub[^\n]*|)shared_at: Option<i32>,',t); print(repr(m and m[0]))
ed('core-rs/src/brain/mod.rs',[("    pub shared_at: Option<i32>,","    pub shared_at: Option<i32>,\n    /// the energy a second our allies' plans miss, as they last told (`team::needs`)\n    pub allies_lack_e: f32,"),("            shared_at: None,","            shared_at: None,\n            allies_lack_e: 0.0,")])
