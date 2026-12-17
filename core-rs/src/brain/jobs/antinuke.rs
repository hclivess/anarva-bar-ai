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
use crate::brain::Brain;
use crate::defs::{Def, Weapon};
use crate::game::{Game, Vec3};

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

impl Brain {
    /// Their nukes known, per weapon: how many launchers of it. A launcher is any unit of theirs we know (seen, on radar
    /// or the ghost a blast out of the dark leaves, `hear_shot`) that carries one; a nuke that landed on ours with no
    /// launcher of it known counts as one, since the hand that fired it fires again (v1a66: the Apocalypse that fired
    /// at 33:07 was never seen, its ghost placed off the map at (38467,-3615), and it fired again at 36:07)
    pub(crate) fn nukes_known(&self) -> Vec<(&Weapon, usize)> {
        let mut n: std::collections::BTreeMap<i32, usize> = std::collections::BTreeMap::new();
        for d in self.world.enemies.values().filter_map(|e| self.def(e.def)) {
            for w in d.weapons.iter().chain(d.dgun.iter()).filter(|w| is_nuke(w)) {
                *n.entry(w.id).or_insert(0) += 1;
            }
        }
        for w in self.nuked.keys() {
            n.entry(*w).or_insert(1);
        }
        n.into_iter().filter_map(|(w, k)| self.defs.weapon.get(&w).map(|w| (w, k))).collect()
    }

    /// What of ours `blasts` (seconds from now, each with its weapon, in time order) kill, as metal: each aimed where it
    /// kills the most of ours outside every guard (where, radius, ready from second) standing by then, as a player aims
    /// it at what the anti-nuke does not cover; ours hit lose the share of their health it takes, and the next blast
    /// aims at what is left. A blast with nothing unguarded to hit is held, and kills nothing.
    fn nuke_loss(&self, blasts: &[(f32, &Weapon)], guards: &[(Vec3, f32, f32)]) -> f32 {
        // ours as (where, metal, hp left, health, armour): what is built of each, its spent share for a frame
        let mut ours: Vec<(Vec3, f32, f32, f32, usize)> = self
            .world
            .own
            .values()
            .filter_map(|o| {
                self.def(o.def).map(|d| {
                    let share = if o.done { 1.0 } else { o.progress };
                    (o.pos, d.value(self.defs.e_per_m) * share, o.hp.max(0.0), d.health.max(f32::EPSILON), d.armor)
                })
            })
            .filter(|u| u.1 > 0.0)
            .collect();
        // the metal a blast of `w` at `c` takes from each of ours: the engine's falloff, (aoe - d) / (aoe - d x edge)
        // (Recoil `CGameHelper::DoExplosionDamage`), against the hp it has left
        let hits = |ours: &[(Vec3, f32, f32, f32, usize)], w: &Weapon, c: Vec3| -> Vec<(usize, f32)> {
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

    /// An anti-nuke is worth what of ours it keeps from their nukes over the horizon (`nuke_loss` with the anti-nukes we
    /// have and those another builder is on its way to, less the same with this one standing where it would, from when
    /// its first stock is ready), less its cost. Their launchers known (`nukes_known`) each fire from now, one each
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
            .flat_map(|&(nw, k)| {
                let every = nw.reload.max(f32::EPSILON);
                let n = (h / every).floor() as usize + 1;
                (0..k).flat_map(move |_| (0..n).map(move |i| (i as f32 * every, nw)))
            })
            .filter(|b| b.0 < h)
            .collect();
        blasts.sort_by(|a, b| a.0.total_cmp(&b.0));
        // the anti-nukes standing or going up, and those claimed by another builder: one done is stocked (the game fills
        // it), one still a frame is ready when the rest of its build and a stock are done, one claimed when this one is
        let tb = self.build_secs(eco, b.build_speed, d);
        let mut guards: Vec<(Vec3, f32, f32)> = self
            .world
            .own
            .values()
            .filter_map(|q| self.def(q.def).and_then(|qd| interceptor(qd).map(|qw| (q, qd, qw))))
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
        let top = self.nuke_loss(&blasts, &guards) * eco.p_m;
        if top <= eco.cost(d) {
            let known: Vec<String> =
                nukes.iter().map(|(nw, k)| format!("{}x{k}:aoe{:.0}:stock{:.0}", nw.name, nw.aoe, nw.reload)).collect();
            cx.out.push(Pick {
                def: opt,
                pos: o.pos,
                value: top - eco.cost(d),
                face: top - eco.cost(d),
                busy: 0.0,
                what: "antinuke",
                note: format!(
                    "[no nuke worth it: nukes=[{}] landed={} blasts={} guards={} lost={top:.0} cover={:.0}]",
                    known.join(","),
                    self.nuked.len(),
                    blasts.len(),
                    guards.len() + claimed.len(),
                    w.coverage
                ),
                from: 0.0,
                pair: None,
                // weighed at home, where no raid of theirs is seen on the way (as a radar is)
                risk: 0.0,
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
        guards.extend(claimed.iter().map(|&(p, r)| (p, r, ready)));
        let without = self.nuke_loss(&blasts, &guards);
        guards.push((pos, w.coverage, ready));
        let with = self.nuke_loss(&blasts, &guards);
        let saved = (without - with) * eco.p_m;
        let v = saved - eco.cost(d);
        cx.out.push(Pick {
            def: opt,
            pos,
            value: v,
            face: v,
            busy: tt + tb,
            what: "antinuke",
            note: format!(
                "[saved={saved:.0} lost={without:.0}->{with:.0} blasts={} nukes={} landed={} guards={} ready={ready:.0} cover={:.0} mid={:.0},{:.0}]",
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
                risk: 0.0,
        });
        Then::NextOption
    }
}
