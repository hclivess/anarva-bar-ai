exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/econ.rs',[
("""        stop!("cut.wrecks");
""","""        stop!("cut.wrecks");
        // - or a working generator a larger kind of ours has made inefficient (`outdated`), where it brings more a second than either
        let old = start.filter(|_| !carried).and_then(|at| self.outdated(g, &eco, bid, at));
"""),
("""        if let Some((f, p, v, busy, note, raise)) = wreck {
            let rate = v / busy.max(f32::EPSILON);
""","""        if let Some((u, p, v, busy)) = old.filter(|x| x.2 / x.3.max(f32::EPSILON) > over) {
            if self.take(g, bid, "job", v) && self.chain(g, bid, "job") {
                g.reclaim_unit(bid, u, 0);
                g.log(&format!(
                    "[ANV-OLD] f={} u={bid} reclaims {} #{u} at ({:.0},{:.0}) v={v:.0} t={busy:.0} over rate={over:.1}",
                    g.frame,
                    self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or("?", |d| d.name.as_str()),
                    p.x,
                    p.z
                ));
                self.eats_now(g.frame, bid, p);
                self.search_end(bid, "reclaim");
                return;
            }
        }
        if let Some((f, p, v, busy, note, raise)) = wreck {
            let rate = v / busy.max(f32::EPSILON);
"""),
("""    /// The builder sent to reclaim `first` and the wrecks after it,""","""    /// The working generator of ours it pays `bid` best a second to reclaim, from `at`: one whose metal is worth more than its energy costs
    /// to make again in a larger kind we have standing (`jobs::energy::given_up`), so it is gone once we have outgrown it. Owner,
    /// 2026-12-31: "learn to scale, learn to reclaim inefficient buildings". 164 of the recorded players reclaimed 1,386 Solar Collectors, half
    /// of them at 18-24 minutes, 1.2 minutes after their first Fusion Reactor, 9 of 10 they had; on 292 of the places something stood within
    /// 3 minutes, so it was mostly for the metal (runs/kept/scale_2026-12-31/why.py). Advanced Solars went at 38-42 minutes: 350 metal against
    /// 357 in a Fusion and 259 in an Advanced Fusion. Returns it, its place, the value and the seconds busy
    fn outdated(&self, g: &Game, eco: &Eco, bid: i32, at: Vec3) -> Option<(i32, Vec3, f32, f32)> {
        let b = self.world.own.get(&bid).and_then(|o| self.def(o.def)).filter(|b| b.can_reclaim && b.reclaim_speed > 0.0 && b.speed > 0.0)?;
        // each kind of generator we have standing: what one makes, and what it costs
        let mut kinds: BTreeMap<i32, (f32, f32)> = BTreeMap::new();
        let olds: Vec<(i32, i32, Vec3)> = self
            .old_energy(g)
            .filter_map(|(id, e, _)| {
                let o = self.world.own.get(&id)?;
                kinds.entry(o.def).or_insert_with(|| (e, self.def(o.def).map_or(f32::INFINITY, |d| eco.cost(d))));
                Some((id, o.def, o.pos))
            })
            .collect();
        // what giving up one of each kind brings: the larger kind it is made again in, and the seconds one of those takes
        let all: Vec<(i32, f32, f32)> = kinds.iter().map(|(&k, x)| (k, x.0, x.1)).collect();
        let gain: BTreeMap<i32, f32> = all
            .iter()
            .filter_map(|&(k, e, _)| {
                let (big, share) = made_again(&all, e)?;
                let secs = self.crew_secs(g, eco, bid, self.home, self.def(big)?, 0.0).0;
                let v = super::jobs::energy::given_up(self.def(k)?.cost_m * eco.p_m, share, e * eco.p_e.max(eco.e_floor), secs);
                (v > 0.0).then_some((k, v))
            })
            .collect();
        let h = self.horizon(g);
        let rate = |k: i32, walk: f32| {
            let busy = walk + self.def(k).map_or(f32::INFINITY, |d| d.build_time) / b.reclaim_speed;
            (gain[&k] / busy.max(f32::EPSILON), busy)
        };
        let taken = |p: Vec3| self.world.own.values().any(|q| q.id != bid && matches!(q.job, Job::Reclaim(x) if x == p));
        // along: the nearest of a kind by the line, all of them about home; the one chosen is timed over the ground
        let (id, k, p) = olds
            .into_iter()
            .filter(|x| gain.contains_key(&x.1) && !taken(x.2))
            .max_by(|x, y| rate(x.1, x.2.d2(&at) / b.speed).0.total_cmp(&rate(y.1, y.2.d2(&at) / b.speed).0))?;
        let busy = rate(k, self.walk_own(b, at, p, b.build_distance)).1;
        (busy <= h && self.foe_reach(g, p) > busy).then(|| (id, p, gain[&k], busy))
    }

    /// The builder sent to reclaim `first` and the wrecks after it,"""),
])
ed('core-rs/src/brain/site.rs',[("    fn old_energy<'a>(","    pub(crate) fn old_energy<'a>(")])
ed('core-rs/src/brain/jobs/energy.rs',[("\nfn given_up(","\npub(crate) fn given_up(")])
p='core-rs/src/brain/econ.rs'; t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
t=t.rstrip('\n')+'''

/// Of our kinds of generator standing (`all`: def, energy, cost), the larger one a generator of `e` is made again in for the least, and that
/// cost; none: it is our largest. Only a larger one: two of a smaller kind would need the ground of two
fn made_again(all: &[(i32, f32, f32)], e: f32) -> Option<(i32, f32)> {
    all.iter().filter(|x| x.1 > e).map(|x| (x.0, x.2 * e / x.1)).min_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod outdated_tests {
    use super::made_again;
    use crate::brain::jobs::energy::given_up;

    /// What giving up a generator of `e` energy and `metal` brings, energy at the 60th part of metal and in no need of it, the next up in 90 s
    fn gain(all: &[(i32, f32, f32)], e: f32, metal: f32) -> Option<f32> {
        made_again(all, e).map(|(_, again)| given_up(metal, again, e / 60.0, 90.0))
    }

    /// As the players do: with a Fusion Reactor standing a Solar Collector goes and an Advanced Solar stays, which goes with an Advanced
    /// Fusion. The opposites: with nothing larger the Solar stays, and Wind Turbines are no reason to give it up
    #[test]
    fn a_generator_goes_once_a_larger_kind_makes_its_energy_for_less() {
        let of = |m: f32, e: f32| m + e / 60.0;
        let (win, solar) = ((1, 10.7, of(40.0, 175.0)), (2, 20.0, of(155.0, 0.0)));
        let (adv, fus, afus) = ((3, 80.0, of(350.0, 5000.0)), (4, 750.0, of(3350.0, 18000.0)), (5, 3000.0, of(9700.0, 69000.0)));
        assert_eq!(gain(&[win, solar], 20.0, 155.0), None);
        assert!(gain(&[win, solar, adv, fus], 20.0, 155.0).unwrap() > 0.0);
        assert!(gain(&[win, solar, adv, fus], 80.0, 350.0).unwrap() < 0.0);
        assert_eq!(made_again(&[adv, fus, afus], 80.0).unwrap().0, 5);
    }
}
'''
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
