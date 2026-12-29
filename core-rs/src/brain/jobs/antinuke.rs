//! The builder's anti-nuke jobs: kind `antinuke` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.
//!
//! A building whose weapon stops their nukes in flight (`interceptor`) over the ground it guards (`coverage`): the
//! Citadel, the Antinuke. No other kind weighed it: its rocket hurts no unit, so it is not armed (`Def::is_armed`) and
//! no tower, and it carries a weapon, so it is no radar. v1a66: Cortex stood two Apocalypses up at 26:03 and 29:49,
//! their blasts landed at 33:07 (4,265 metal) and 36:07 (31,340, the Commander with it), and we never built a Citadel;
//! the only `[ANV-BELOW]` lines that named one were before 22:21, `unpriced` and `ewait`.
//!
//! What it is worth is what of ours their nukes would kill over the horizon and it stops: each blast aimed as a player
//! aims it, where it kills the most of ours that no anti-nuke ready by then guards. The game stocks it by itself to its
//! limit (`unit_stockpile_limit.lua`, the Citadel's `stockpilelimit` 20), so no order of ours follows its build.

use crate::brain::econ::{Eco, Pick};
use crate::brain::jobs::{JobCtx, Then};
use crate::brain::{Brain, FPS};
use crate::defs::{Def, Weapon};
use crate::game::{Game, Vec3};
use crate::world::Job;

/// The weapon a building stops their nukes with: an interceptor that guards ground. None on a tape from before the
/// defs were read whole (both facts read 0 there, `Weapon::interceptor`): no anti-nuke is weighed there.
pub(crate) fn interceptor(d: &Def) -> Option<&Weapon> {
    d.weapons.iter().chain(d.dgun.iter()).find(|w| w.interceptor != 0 && w.coverage > 0.0)
}

/// A shot an interceptor stops (`Weapon::targetable`): in BAR only the nukes' missiles (the Armageddon's, the
/// Apocalypse's, the Leviathan's and the Desolator's; every other weapon's `targetable` is 0, the unit files)
fn is_nuke(w: &Weapon) -> bool {
    w.targetable != 0
}

/// One of ours a nuke can hit: where, metal, hp left, health, armour
type Ours = (Vec3, f32, f32, f32, usize);

/// What of ours `blasts` (seconds from now, each with its weapon, in time order) kill, as metal: each aimed where it
/// kills the most of ours outside every guard (where, radius, ready from second) standing by then, as a player aims
/// it at what the anti-nuke does not cover; ours hit lose the share of their health it takes, and the next blast
/// aims at what is left. A blast with nothing unguarded to hit is held, and kills nothing.
fn nuke_loss(mut ours: Vec<Ours>, blasts: &[(f32, &Weapon)], guards: &[(Vec3, f32, f32)]) -> f32 {
    // the metal a blast of `w` at `c` takes from each of ours: the engine's falloff, (aoe - d) / (aoe - d x edge)
    // (Recoil `CGameHelper::DoExplosionDamage`), against the hp it has left
    let hits = |ours: &[Ours], w: &Weapon, c: Vec3| -> Vec<(usize, f32)> {
        ours.iter()
            .enumerate()
            .filter_map(|(i, u)| {
                let d = u.0.d2(&c);
                if d >= w.aoe {
                    return None;
                }
                let base = w.damages.get(u.4).or(w.damages.first()).copied().unwrap_or(0.0);
                let dmg = base * (w.aoe - d) / (w.aoe - d * w.edge).max(f32::EPSILON);
                Some((i, dmg.min(u.2).max(0.0)))
            })
            .collect()
    };
    let mut lost = 0.0;
    for &(t, w) in blasts {
        let guarded = |p: &Vec3| guards.iter().any(|g| g.2 <= t && g.0.d2(p) <= g.1);
        // aimed at the place one of ours stands, each of ours unguarded a place it can be aimed at
        let best = ours
            .iter()
            .map(|u| u.0)
            .filter(|c| !guarded(c))
            .map(|c| {
                let h = hits(&ours, w, c);
                let v: f32 = h.iter().map(|&(i, dmg)| ours[i].1 * dmg / ours[i].3).sum();
                (v, h)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((v, h)) = best.filter(|b| b.0 > 0.0) else { continue };
        lost += v;
        for (i, dmg) in h {
            ours[i].1 -= ours[i].1 * dmg / ours[i].3;
            ours[i].2 -= dmg;
        }
        ours.retain(|u| u.2 > 0.0 && u.1 > 0.0);
    }
    lost
}

/// The first nuke a side could have by the kinds of it seen (`seen`: def, the frame first known): of every builder of a unit that
/// carries one, the soonest told of - by itself, by a plant that makes it, or by a unit only such plants make - then the time that
/// builder alone puts the launcher up in, and the weapon's stock time (weapon, frame of the first blast)
fn first_nuke(defs: &[Def], seen: &std::collections::BTreeMap<i32, i32>) -> Option<(i32, i32)> {
    let get = |k: i32| defs.iter().find(|d| d.id == k);
    let plants: Vec<&Def> = defs.iter().filter(|d| d.factory).collect();
    let mut best: Option<(i32, i32)> = None;
    for b in defs.iter().filter(|d| d.builder && !d.factory && d.build_speed > 0.0) {
        for l in b.options.iter().filter_map(|&o| get(o)) {
            for w in l.weapons.iter().chain(l.dgun.iter()).filter(|w| is_nuke(w)) {
                let makes = |p: &Def| p.options.contains(&b.id);
                // (what plants of the tier below make too tells nothing)
                let only = |k: i32| {
                    let mut by = plants.iter().filter(|p| p.options.contains(&k)).peekable();
                    by.peek().is_some() && by.all(|p| makes(p))
                };
                let tells = |k: i32| k == b.id || get(k).is_some_and(|d| d.factory && makes(d)) || only(k);
                let Some(from) = seen.iter().filter(|x| tells(*x.0)).map(|x| *x.1).min() else { continue };
                let at = from + ((l.build_time / b.build_speed + w.reload) * FPS) as i32;
                if best.is_none_or(|x| at < x.1) {
                    best = Some((w.id, at));
                }
            }
        }
    }
    best
}

impl Brain {
    /// Their nukes known, per weapon: how many launchers of it. A launcher is any unit of theirs we know (seen, on radar
    /// or the ghost a blast out of the dark leaves, `hear_shot`) that carries one; a nuke that landed on ours with no
    /// launcher of it known counts as one, since the hand that fired it fires again (v1a66: the Apocalypse that fired
    /// at 33:07 was never seen, its ghost placed off the map at (38467,-3615), and it fired again at 36:07)
    /// - and with none known, the one they could have (`nuke_could`)
    ///
    /// With each, the frame its first blast can come at: 0 for one that is known
    pub(crate) fn nukes_known(&self) -> Vec<(&Weapon, usize, i32)> {
        let mut n: std::collections::BTreeMap<i32, usize> = std::collections::BTreeMap::new();
        for d in self.world.enemies.values().filter_map(|e| self.def(e.def)) {
            for w in d.weapons.iter().chain(d.dgun.iter()).filter(|w| is_nuke(w)) {
                *n.entry(w.id).or_insert(0) += 1;
            }
        }
        for w in self.nuked.keys() {
            n.entry(*w).or_insert(1);
        }
        let could = if n.is_empty() { self.nuke_could() } else { None };
        let known = n.into_iter().map(|(w, k)| (w, k, 0)).chain(could.map(|(w, f)| (w, 1, f)));
        known.filter_map(|(w, k, f)| self.defs.weapon.get(&w).map(|w| (w, k, f))).collect()
    }

    /// The first nuke they could have, by what we have seen of theirs: a silo begun when the first kind that tells of a builder of
    /// one was seen, put up by that one builder, and its first missile stocked (weapon, frame). None seen: none. In v1a236 their
    /// Armageddon stood from 37:45 where no unit of ours came within 900, every look read `nukes=[]`, and its missiles took 103,057
    /// metal from 60:58 on with no Aegis of ours; silos of theirs were done in six 4v4s before it (v1a209 to v1a230). Players don't wait for one:
    /// in ten of the eleven long replays with an anti-nuke one was begun before the other side had begun a silo
    /// (runs/replays_deep.db, most from 13:00 to 31:00). Worked out anew only when a new kind of theirs is seen
    fn nuke_could(&self) -> Option<(i32, i32)> {
        let seen = &self.world.kind_first;
        if let Some(k) = self.nuke_could_note.get().filter(|k| k.0 == seen.len()) {
            return k.1;
        }
        let found = first_nuke(&self.defs.all, seen);
        self.nuke_could_note.set(Some((seen.len(), found)));
        found
    }

    /// What of ours their nukes can hit (`nuke_loss`): the metal built of each, its spent share for a frame
    fn nuke_marks(&self) -> Vec<Ours> {
        self.world
            .own
            .values()
            .filter_map(|o| {
                self.def(o.def).map(|d| {
                    let share = if o.done { 1.0 } else { o.progress };
                    (o.pos, d.value(self.defs.e_per_m) * share, o.hp.max(0.0), d.health.max(f32::EPSILON), d.armor)
                })
            })
            .filter(|u| u.1 > 0.0)
            .collect()
    }

    /// An anti-nuke is worth what of ours it keeps from their nukes over the horizon (`nuke_loss` with the anti-nukes we
    /// have and those another builder is on its way to, less the same with this one standing where it would, from when
    /// its first stock is ready), less its cost and what the game stocks it with (`stock`). Their launchers known (`nukes_known`) each fire from now, one each
    /// stock time: a player who has seen a silo takes it as loaded. With none known it is weighed at its cost and no
    /// site is sought (v1a66: none was known until the first blast landed, 33:07).
    pub(crate) fn job_antinuke(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { bid, o, b, h, .. } = *cx;
        let Some(w) = interceptor(d) else { return Then::NextKind };
        if d.mobile {
            // an anti-nuke that moves goes with what it guards: the army's, not a builder's job
            return Then::NextKind;
        }
        let nukes = self.nukes_known();
        // every blast their launchers can fire within the horizon, one per stock time each (`Weapon::reload` holds the
        // stock time of a stockpiled weapon), in time order
        let mut blasts: Vec<(f32, &Weapon)> = nukes
            .iter()
            .flat_map(|&(nw, k, from)| {
                let from = (from - g.frame).max(0) as f32 / FPS;
                let every = nw.reload.max(f32::EPSILON);
                let n = ((h - from).max(0.0) / every).floor() as usize + 1;
                (0..k).flat_map(move |_| (0..n).map(move |i| (from + i as f32 * every, nw)))
            })
            .filter(|b| b.0 < h)
            .collect();
        blasts.sort_by(|a, b| a.0.total_cmp(&b.0));
        // the anti-nukes standing or going up, and those claimed by another builder: one done is stocked (the game fills
        // it), one still a frame is ready when the rest of its build and a stock are done, one claimed when this one is
        // (a building worth having pays its own cost back within the horizon at the least: what a second of it sooner is worth)
        let (tb, _, waits) = self.crew_secs(g, eco, bid, self.home, d, d.value(self.defs.e_per_m) / h.max(f32::EPSILON));
        let mut guards: Vec<(Vec3, f32, f32)> = self
            .world
            .own
            .values()
            .filter_map(|q| self.def(q.def).and_then(|qd| interceptor(qd).map(|qw| (q, qd, qw))))
            // a frame no builder is on guards nothing, and the one priced now to be built on (`frame_up`) is this one:
            // counted as a guard, a frame left by its builder made every anti-nuke worth nothing, its own finish too
            .filter(|(q, _, _)| {
                let foot = self.def(q.def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
                let priced = self.frame_up.get().is_some_and(|f| f.0 == q.def && f.1.d2(&q.pos) <= foot);
                q.done || !priced && self.world.own.values().any(|x| match x.job {
                    Job::Build { def, pos } => def == q.def && pos.d2(&q.pos) <= foot,
                    Job::Assist(t) => t == q.id,
                    _ => false,
                })
            })
            .map(|(q, qd, qw)| {
                let ready = if q.done { 0.0 } else { self.build_secs(eco, b.build_speed, qd) * (1.0 - q.progress) + qw.reload };
                (q.pos, qw.coverage, ready)
            })
            .collect();
        let claimed: Vec<(Vec3, f32)> = self
            .claims
            .iter()
            .filter(|c| c.2 != bid)
            .filter_map(|c| self.def(c.0).and_then(interceptor).map(|cw| (c.1, cw.coverage)))
            .collect();
        // the most it could be worth: all that their blasts kill past the anti-nukes there are, before a site is
        // sought; at or under its cost it is weighed at that, where the builder stands (as `job_pulse`, gate perf
        // 2026-12-10: no site search for an option that cannot pay)
        let ours = self.nuke_marks();
        let lost = nuke_loss(ours.clone(), &blasts, &guards);
        let (top, top_face) = eco.valued(|e| lost * e.p_m - e.cost(d));
        if top <= 0.0 {
            let known: Vec<String> =
                nukes.iter().map(|(nw, k, _)| format!("{}x{k}:aoe{:.0}:stock{:.0}", nw.name, nw.aoe, nw.reload)).collect();
            cx.out.push(Pick {
                def: opt,
                pos: o.pos,
                value: top,
                face: top_face,
                busy: 0.0,
                what: "antinuke",
                note: format!(
                    "[no nuke worth it: nukes=[{}] landed={} blasts={} guards={} lost={lost:.0} cover={:.0}]",
                    known.join(","),
                    self.nuked.len(),
                    blasts.len(),
                    guards.len() + claimed.len(),
                    w.coverage
                ),
                from: 0.0,
                pair: None,
                // weighed at home, where no raid of theirs is seen on the way (as a radar is)
                risk: 0.0, fight: None,
            });
            // even all their blasts can kill does not pay its cost: logged at that value where the builder stands
            return Then::NextOption;
        }
        // the site: as near the middle of our buildings' metal as stands open, within its own cover of that middle (a
        // site farther off guards none of the middle)
        let (sum, wsum) = self
            .world
            .own
            .values()
            .filter_map(|q| self.def(q.def).filter(|qd| !qd.mobile).map(|qd| (q.pos, qd.value(self.defs.e_per_m))))
            .fold((Vec3::new(0.0, 0.0, 0.0), 0.0f32), |(s, n), (p, v)| {
                (Vec3::new(s.x + p.x * v, s.y + p.y * v, s.z + p.z * v), n + v)
            });
        let centre = if wsum > 0.0 { Vec3::new(sum.x / wsum, sum.y / wsum, sum.z / wsum) } else { o.pos };
        let Some(pos) = self.site(g, opt, centre, w.coverage) else {
            // no buildable site within its cover of our middle: no job
            return Then::NextOption;
        };
        let tt = self.travel_secs(g, b, o.pos, pos);
        let ready = tt + tb + w.reload;
        // one that isn't needed yet waits: until it would be ready just in time if this try was lost and begun once more (v1a236:
        // the only constructor ever sent to one died on it, 62:19)
        if blasts.first().is_some_and(|x| x.0 > ready + tt + tb) {
            return Then::NextOption;
        }
        guards.extend(claimed.iter().map(|&(p, r)| (p, r, ready)));
        let without = nuke_loss(ours.clone(), &blasts, &guards);
        guards.push((pos, w.coverage, ready));
        let with = nuke_loss(ours, &blasts, &guards);
        let saved = without - with;
        // the missiles the game stocks it with over what is left of the horizon, one a stock time up to its limit, metal
        // and energy: a Citadel's 20 are 3,000 metal and 150,000 energy, twice what it costs, and no order of ours stops
        // them (`unit_stockpile_limit.lua`)
        let fit = ((h - tt - tb) / w.reload.max(f32::EPSILON)).max(0.0).floor();
        let stock = if w.stock_max > 0.0 { fit.min(w.stock_max) } else { fit };
        let shot = w.cost_m + w.cost_e / self.defs.e_per_m.max(f32::EPSILON);
        let (v, face) = eco.valued(|e| (saved - stock * shot) * e.p_m - e.cost(d) - waits);
        cx.out.push(Pick {
            def: opt,
            pos,
            value: v,
            face,
            busy: tt + tb,
            what: "antinuke",
            note: format!(
                "[saved={saved:.0} lost={without:.0}->{with:.0} blasts={} nukes={} landed={} guards={} stock={stock:.0}x{shot:.0} ready={ready:.0} cover={:.0} mid={:.0},{:.0}]",
                blasts.len(),
                nukes.iter().map(|n| n.1).sum::<usize>(),
                self.nuked.len(),
                guards.len() - 1,
                w.coverage,
                centre.x,
                centre.z
            ),
            from: 0.0,
            pair: None,
            // weighed at home, where no raid of theirs is seen on the way (as a radar is)
            risk: 0.0, fight: None,
        });
        // no other kind weighs what guards against nukes
        Then::NextOption
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Apocalypse's missile (corsilo.lua): 12,500 damage, 640 elmos out
    fn nuke() -> Weapon {
        Weapon { targetable: 1, aoe: 640.0, edge: 0.45, damages: vec![12500.0], ..Default::default() }
    }

    /// A base of ten buildings of 1,000 metal about the middle and one more 5,000 off
    fn base() -> Vec<Ours> {
        let at = |x: f32| (Vec3::new(x, 0.0, 0.0), 1000.0, 3000.0, 3000.0, 0);
        (0..10).map(|i| at(i as f32 * 20.0)).chain([at(5000.0)]).collect()
    }

    /// With no nuke of theirs known nothing is lost, so an anti-nuke is worth less than its cost and none is bought early
    #[test]
    fn no_nuke_known_loses_nothing() {
        assert_eq!(nuke_loss(base(), &[], &[]), 0.0);
    }

    /// v1a236: no silo was ever seen. A constructor of theirs that can build one, or a tank only its plant makes, tells of the
    /// first blast there can be; the opposite: a tank a plain plant makes too tells of none
    #[test]
    fn a_nuke_they_could_have_is_told_by_who_builds_it() {
        let d = |id: i32, f: &dyn Fn(&mut Def)| {
            let mut x = Def { id, ..Default::default() };
            f(&mut x);
            x
        };
        let defs: Vec<Def> = vec![
            d(1, &|x| (x.build_time, x.weapons) = (30_000.0, vec![Weapon { id: 9, reload: 180.0, ..nuke() }])),
            d(2, &|x| (x.builder, x.mobile, x.build_speed, x.options) = (true, true, 100.0, vec![1])),
            d(3, &|x| (x.builder, x.factory, x.options) = (true, true, vec![2, 5, 6])),
            d(4, &|x| (x.builder, x.factory, x.options) = (true, true, vec![6])),
            d(5, &|x| x.mobile = true),
            d(6, &|x| x.mobile = true),
        ];
        let seen = |k: i32| first_nuke(&defs, &[(k, 1000)].into());
        let at = 1000 + (480.0 * FPS) as i32;
        assert_eq!([2, 3, 5].map(seen), [Some((9, at)); 3]);
        assert_eq!([4, 6].map(seen), [None; 2]);
    }

    /// A blast goes where it kills the most: the whole base unguarded; what the guard leaves out once one stands
    #[test]
    fn a_guard_keeps_what_it_covers() {
        let w = nuke();
        let mid = Vec3::new(90.0, 0.0, 0.0);
        let without = nuke_loss(base(), &[(120.0, &w)], &[]);
        assert!(without > 9_900.0, "{without}");
        let with = nuke_loss(base(), &[(120.0, &w)], &[(mid, 2000.0, 60.0)]);
        assert!((with - 1000.0).abs() < 1.0, "{with}");
    }

    /// The opposite: a guard whose first missile is ready only after the blast keeps nothing from it
    #[test]
    fn a_guard_too_late_keeps_nothing() {
        let w = nuke();
        let guards = [(Vec3::new(90.0, 0.0, 0.0), 2000.0, 300.0)];
        assert_eq!(nuke_loss(base(), &[(120.0, &w)], &guards), nuke_loss(base(), &[(120.0, &w)], &[]));
    }

    /// What tells a nuke and what stops one: no plain gun is either, and an interceptor that guards no ground is none
    #[test]
    fn a_plain_gun_is_neither() {
        let gun = Weapon { damages: vec![100.0], ..Default::default() };
        assert!(is_nuke(&nuke()) && !is_nuke(&gun));
        let with = |w: Weapon| Def { weapons: vec![w], ..Default::default() };
        assert!(interceptor(&with(Weapon { interceptor: 1, coverage: 2000.0, ..Default::default() })).is_some());
        assert!(interceptor(&with(Weapon { interceptor: 1, ..Default::default() })).is_none());
        assert!(interceptor(&with(gun)).is_none());
    }
}
