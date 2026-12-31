exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
import re
p='core-rs/src/brain/econ.rs'
t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
a=t.index("    /// The working generator of ours it pays `bid` best a second to reclaim, from `at`"); b=t.index("    /// The builder sent to reclaim `first` and the wrecks after it")
t=t[:a]+'''    /// The working generator of ours it pays `bid` best a second to reclaim, from `at`: one we have outgrown, a larger kind standing, whose
    /// energy the forecast throws away (`outgrown`). Owner, 2026-12-31: "learn to scale, learn to reclaim inefficient buildings". 164 of the
    /// recorded players reclaimed 1,386 Solar Collectors, half of them at 18-24 minutes, 1.2 minutes after their first Fusion Reactor with
    /// the energy store 78 % full; on 292 of the places something stood within 3 minutes, so it was mostly for the metal
    /// (runs/kept/scale_2026-12-31/why.py). Returns it, its place, the value and the seconds busy
    fn outdated(&self, g: &Game, eco: &Eco, bid: i32, at: Vec3) -> Option<(i32, Vec3, f32, f32)> {
        let b = self.world.own.get(&bid).and_then(|o| self.def(o.def)).filter(|b| b.can_reclaim && b.reclaim_speed > 0.0 && b.speed > 0.0)?;
        let olds: Vec<(i32, f32, &Def, Vec3)> = self
            .old_energy(g)
            .filter_map(|(id, e, _)| self.world.own.get(&id).and_then(|o| Some((id, e, self.def(o.def)?, o.pos))))
            .collect();
        let largest = olds.iter().map(|x| x.1).fold(0.0, f32::max);
        let taken = |p: Vec3| self.world.own.values().any(|q| q.id != bid && matches!(q.job, Job::Reclaim(x) if x == p));
        // what others reclaim already takes its part of what is thrown away
        let (gone, olds): (Vec<_>, Vec<_>) = olds.into_iter().filter(|x| x.1 < largest).partition(|x| taken(x.3));
        let going: f32 = gone.iter().map(|x| x.1).sum();
        let h = self.horizon(g);
        let priced = |x: &(i32, f32, &Def, Vec3), walk: f32| {
            let busy = walk + x.2.build_time / b.reclaim_speed;
            (outgrown(x.2.cost_m * eco.p_m, eco.cost(x.2), x.1, going, |cap| eco.e_thrown_mean(busy, (h - busy).max(0.0), cap)), busy)
        };
        // along: the nearest of a kind by the line, all of them about home; the one chosen is timed over the ground
        let rate = |x: &(i32, f32, &Def, Vec3)| {
            let (v, busy) = priced(x, x.3.d2(&at) / b.speed);
            v / busy.max(f32::EPSILON)
        };
        let best = olds.into_iter().max_by(|x, y| rate(x).total_cmp(&rate(y)))?;
        let (v, busy) = priced(&best, self.walk_own(b, at, best.3, b.build_distance));
        (v > 0.0 && busy <= h && self.foe_reach(g, best.3) > busy).then_some((best.0, best.3, v, busy))
    }

'''+t[b:]
a=t.index("/// Of our kinds of generator standing (`all`: def, energy, cost)"); b=t.index("    #[test]\n    fn a_generator_goes_once_a_larger_kind")
e=t.index("}\n",t.index("assert_eq!(made_again(&[adv, fus, afus]",b)); e=t.index("}\n",e+2)+2
t=t[:a]+'''/// What giving up a generator of `e` energy a second brings: its metal `back`, less its `cost` for the part of its energy that is used, which
/// has to be made again. `thrown(cap)`: the energy a second the forecast throws away, up to `cap`; others being reclaimed (`going`) take
/// theirs of it first. Priced as made again in the largest kind standing, 14 Solar Collectors went from 7:57 to 11:34 of v1a258 for an
/// Advanced Solar's sake while builders put up others: 1,887 energy a second at 15:00 against 2,936 in v1a256
fn outgrown(back: f32, cost: f32, e: f32, going: f32, thrown: impl Fn(f32) -> f32) -> f32 {
    let free = (thrown(e + going) - going).clamp(0.0, e);
    back - cost * (e - free) / e.max(f32::EPSILON)
}

#[cfg(test)]
mod outdated_tests {
    use super::outgrown;

    /// A Solar Collector (155 metal, 20 energy) goes for its metal when the forecast throws away as much. The opposites: with all its
    /// energy used it stays (v1a258 7:57), also beside another being reclaimed that takes what is thrown away, and an Advanced Solar half
    /// used brings less than half its metal
    #[test]
    fn a_generator_goes_when_its_energy_is_thrown_away() {
        let of = |thrown: f32| move |cap: f32| thrown.min(cap);
        assert_eq!(outgrown(155.0, 155.0, 20.0, 0.0, of(300.0)), 155.0);
        assert!(outgrown(155.0, 155.0, 20.0, 0.0, of(0.0)) <= 0.0);
        assert!(outgrown(155.0, 155.0, 20.0, 20.0, of(20.0)) <= 0.0);
        assert!(outgrown(350.0, 433.0, 80.0, 0.0, of(40.0)) < 175.0);
    }
}
'''+t[e:]
m="    /// The baseline's energy gaps with `extra` drawing beside our spending"
assert t.count(m)==1
t=t.replace(m,'''    /// Energy/s the forecast throws away over the `left` seconds from `after`, each second at most `cap` of it
    pub fn e_thrown_mean(&self, after: f32, left: f32, cap: f32) -> f32 {
        mean_capped(&self.e_thrown, after, left, cap)
    }

'''+m)
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
