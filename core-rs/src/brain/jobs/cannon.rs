//! The builder's cannon jobs: kind `cannon` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.
//!
//! A gun that stands and shoots further than it sees (the Basilica, Basilisk, Olympus, Ragnarok, Calamity, Starfall) is
//! worth what it razes of theirs. `job_tower` prices the same building by the raids it keeps from our own ground alone:
//! owner, 2026-12-28: "youve never built any long range weapons like basilicas, basiliscs, starlights or calamities
//! despite large advantage"; one Basilica in 214 recorded games, and v1a210 made 850-1,240 metal a second against 170-440
//! from 40:00 to 55:00 with the Basilica told as below nothing.

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick, energy_rate};
use crate::brain::eyes::{is_cannon, pulsed};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};

/// What guns raze of `targets` (its worth, the seconds one gun takes) in `more` gun-seconds, after others of ours had `have`
/// gun-seconds at them: the most worth a second first, each razed whole or not at all. (worth, gun-seconds taken)
pub(crate) fn razes(targets: &[(f32, f32)], have: f32, more: f32) -> (f32, f32) {
    let mut t: Vec<(f32, f32)> = targets.iter().copied().filter(|x| x.0 > 0.0 && x.1.is_finite()).collect();
    t.sort_by(|a, b| (b.0 / b.1.max(f32::EPSILON)).total_cmp(&(a.0 / a.1.max(f32::EPSILON))));
    let take = |t: &mut Vec<(f32, f32)>, mut secs: f32| {
        let (mut worth, all) = (0.0, secs);
        t.retain(|x| {
            let hit = x.1 <= secs;
            if hit {
                secs -= x.1;
                worth += x.0;
            }
            !hit
        });
        (worth, all - secs)
    };
    take(&mut t, have);
    take(&mut t, more)
}

/// What razing a building of theirs takes from them: its price (`value`) and what it would still have made in the `h` seconds until
/// it stands again (`gone_for`), metal
/// and energy a second, the energy at `e_per_m` to one metal. Owner, 2026-12-29: "i hope you want to target their eco with
/// them"; until then an extractor counted its metal and a reactor nothing beyond its price
fn taken(value: f32, metal: f32, energy: f32, e_per_m: f32, h: f32) -> f32 {
    value + (metal + energy.max(0.0) / e_per_m.max(f32::EPSILON)) * h
}

/// A building of theirs as an explosion finds it: place, worth, health, and its own explosion's radius and damage
pub(crate) type Standing = (Vec3, f32, f32, f32, f32);

/// What falls with building `first` of `all`: itself, each one its explosion leaves no health, and what theirs take in turn.
/// Owner, 2026-12-29, of advanced fusion reactors and advanced geothermals: "they EXPLODE BIG and hinder the energy income
/// completely! they are the game changers!!!". Damage falls off evenly to the edge of the blast (the least the engine's own
/// falloff gives); one only damaged counts nothing, as it can be repaired
pub(crate) fn goes_up(all: &[Standing], first: usize) -> f32 {
    let mut left: Vec<f32> = all.iter().map(|b| b.2).collect();
    let mut down = vec![first];
    left[first] = 0.0;
    let mut k = 0;
    while k < down.len() {
        let (at, _, _, aoe, damage) = all[down[k]];
        for i in 0..all.len() {
            let d = all[i].0.d2(&at);
            if left[i] > 0.0 && d < aoe {
                left[i] -= damage * (aoe - d) / aoe;
                if left[i] <= 0.0 {
                    down.push(i);
                }
            }
        }
        k += 1;
    }
    down.iter().map(|&i| all[i].1).sum()
}

/// The seconds a razed building stays gone, at most the horizon `h`: their constructor's way to it (`way`) and its building there
/// with `power`. A Solar Collector is back in a minute and an advanced reactor isn't. Not modelled: how many build at it, and
/// what they can pay
fn gone_for(way: f32, build_time: f32, power: f32, h: f32) -> f32 {
    (way + build_time / power.max(f32::EPSILON)).min(h)
}

impl Brain {
    /// Their buildings we know of within `d`'s reach of `at`, not taken as razed by shots of ours (`pulsed`): each one's
    /// id, place, worth over `h` (`taken`, `gone_for`; a converter counts its price alone) and the seconds one `d` takes to raze it
    pub(crate) fn cannon_targets(&self, g: &Game, d: &Def, at: Vec3, h: f32) -> Vec<(i32, Vec3, f32, f32)> {
        let ev = self.defs.e_per_m;
        // who builds it again: their quickest constructor that walks, from their start
        let kinds = self.their_options().into_iter().filter_map(|i| self.def(i)).filter(|k| k.mobile && k.builder && !k.flies);
        let con = kinds.max_by(|a, b| a.build_speed.total_cmp(&b.build_speed)).map(|k| (k.build_speed, k.speed.max(f32::EPSILON)));
        self.world
            .enemies
            .values()
            .filter(|e| e.pos.d2(&at) <= d.range_ground && !pulsed(&self.army.pulsed, e.pos, e.seen))
            .filter_map(|e| self.def(e.def).filter(|t| !t.mobile).map(|t| (e, t)))
            .map(|(e, t)| {
                let secs = t.health / self.dps_vs(d, &[(t.id, 1.0)]).max(f32::EPSILON);
                // along: a bound - the straight way, so a building is told back early, never late
                let gone = con.map_or(h, |c| gone_for(e.pos.d2(&self.enemy_home) / c.1, t.build_time, c.0, h));
                (e.id, e.pos, taken(t.value(ev), self.mex_yield(t, &e.pos), energy_rate(t, g), ev, gone), secs)
            })
            .collect()
    }

    /// A cannon is worth what it razes of theirs over what is left of the horizon once it stands, beyond what those we have
    /// or are building take first, less its cost and its shots' energy. It stands by the building of ours from which it
    /// reaches the most. Not modelled: their shields and repairs, and what the gun misses by its spread until the hits of
    /// its kind are measured (`Defs::landed_share`)
    pub(crate) fn job_cannon(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { bid, o, b, h, .. } = *cx;
        if !is_cannon(d) {
            return Then::NextKind;
        }
        // the places it could stand: by each building of ours, one of each stretch of its build distance
        let mut by: Vec<Vec3> = Vec::new();
        for q in self.world.own.values().filter(|q| q.done && self.def(q.def).is_some_and(|x| !x.mobile)) {
            if by.iter().all(|p| p.d2(&q.pos) > b.build_distance) {
                by.push(q.pos);
            }
        }
        let have = self.world.own.values().filter(|q| q.def == opt).count()
            + self.claims.iter().filter(|c| c.0 == opt && c.2 != bid).count();
        let of = |at: Vec3, left: f32| {
            let t: Vec<(f32, f32)> = self.cannon_targets(g, d, at, left).iter().map(|x| (x.2, x.3)).collect();
            let (worth, secs) = razes(&t, have as f32 * left, left);
            (worth, secs, t.len())
        };
        let Some((at, _)) = by.into_iter().map(|p| (p, of(p, h).0)).filter(|x| x.1 > eco.cost(d)).max_by(|a, b| a.1.total_cmp(&b.1)) else {
            // nothing of theirs in reach pays for it: the other kinds weigh it for what it guards
            return Then::NextKind;
        };
        let Some(pos) = self.site(g, opt, at, b.build_distance) else {
            // no room there
            return Then::NextKind;
        };
        let tt = self.travel_secs(g, b, o.pos, pos);
        let tb = self.build_secs(eco, b.build_speed + self.spare_bp(bid, pos, d), d);
        let left = (h - tt - tb).max(0.0);
        let (worth, secs, n) = of(pos, left);
        let e_shot: f32 = d.weapons.iter().map(|w| w.cost_e / w.reload.max(f32::EPSILON)).sum();
        let (value, face) = eco.valued(|e| worth * e.p_m - secs * e_shot * e.e_worth() - e.cost(d));
        cx.out.push(Pick {
            def: opt,
            pos,
            value,
            face,
            busy: tt + tb,
            what: "cannon",
            note: format!("[razes={worth:.0} in={secs:.0}s of={n} have={have} eShot={e_shot:.0} left={left:.0} tt={tt:.0} tb={tb:.0}]"),
            from: 0.0,
            pair: None, risk: 0.0, fight: None,
        });
        Then::NextKind
    }
}

#[cfg(test)]
mod tests {
    use super::{Standing, goes_up, gone_for, razes, taken};
    use crate::game::Vec3;

    /// A reactor takes the converter beside it and, by that one's own explosion, the lab beyond: the three fall for one. One that
    /// only damages its neighbour, or stands alone, is worth itself, and so is what doesn't explode
    #[test]
    fn a_reactor_takes_its_neighbours_along() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let base: [Standing; 4] =
            [(at(0.0), 9000.0, 7900.0, 500.0, 9500.0), (at(100.0), 400.0, 500.0, 200.0, 4000.0), (at(250.0), 2900.0, 900.0, 0.0, 0.0), (at(900.0), 50.0, 200.0, 0.0, 0.0)];
        assert_eq!(goes_up(&base[..], 0), 12300.0);
        assert_eq!(goes_up(&base[..], 1), 3300.0);
        assert_eq!(goes_up(&base[..], 3), 50.0);
        let hard: [Standing; 2] = [base[0], (at(100.0), 400.0, 60000.0, 0.0, 0.0)];
        assert_eq!(goes_up(&hard[..], 0), 9000.0);
    }

    /// What is built again soon is gone only until then, and what takes longer than the time left is gone for all of it
    #[test]
    fn a_reactor_is_gone_longer_than_a_solar() {
        assert_eq!(gone_for(20.0, 2000.0, 80.0, 900.0), 45.0);
        assert_eq!(gone_for(20.0, 330000.0, 80.0, 900.0), 900.0);
    }

    /// Of a reactor and a lab of one price the reactor is shot first, by what it would still make; with no time left both are
    /// worth their price, and what only draws energy takes nothing off it
    #[test]
    fn a_reactor_counts_what_it_would_make() {
        assert_eq!(taken(4000.0, 0.0, 700.0, 70.0, 600.0), 10000.0);
        assert_eq!(taken(4000.0, 0.0, 700.0, 70.0, 0.0), 4000.0);
        assert_eq!(taken(4000.0, 0.0, -50.0, 70.0, 600.0), 4000.0);
        assert_eq!(taken(50.0, 2.0, 0.0, 70.0, 600.0), 1250.0);
    }

    /// 600 s of one gun at a base: a lab of 2,900 razed in 60 s goes first, then an extractor, and the wall of little worth last.
    /// The opposites: a target it can't raze in the time counts nothing, guns we have take theirs first, and nothing in
    /// reach is worth nothing
    #[test]
    fn a_cannon_is_worth_what_it_razes() {
        let base = [(8.0, 100.0), (2900.0, 60.0), (900.0, 30.0)];
        assert_eq!(razes(&base, 0.0, 600.0), (3808.0, 190.0));
        assert_eq!(razes(&base, 0.0, 95.0), (3800.0, 90.0));
        assert_eq!(razes(&base, 0.0, 20.0), (0.0, 0.0));
        assert_eq!(razes(&base, 90.0, 600.0), (8.0, 100.0));
        assert_eq!(razes(&[], 0.0, 600.0), (0.0, 0.0));
    }
}
