//! Hurt fighters go back to a repairer and return.
//!
//! Owner, 2026-12-26: "allow pulling back units for repair". Until 20:00 in v1a231, 232, 234 and 235 BARb's fighters got back
//! 27-51% of the health they lost and 63 to 87 a game that had fallen under half came back over 80%; ours got back 2-7%, and 0
//! to 11 did. (Winners of 1v1s and 4v4s get back 10%.) A repair takes no metal (BAR `modrules.lua`, repair
//! `energyCostFactor = 0`), and gives a unit's worth back as fast as the same build power makes that unit.
//!
//! The army's part: a fighter on its way to a repairer is this part's (`Brain::commander`) until it is whole.

use super::army::{fights, time_away};
use super::econ::dies_on_way;
use super::{Brain, FPS};
use crate::game::{Game, Vec3};
use crate::world::Job;

/// A fighter on its way to be mended, or there: by whom, the seconds of that one's work it needs, the frame its repair was
/// ordered, and the frame the trip is given up, twice as long as it was told
#[derive(Clone, Copy, Debug)]
pub struct Mend {
    pub by: i32,
    pub secs: f32,
    pub told: Option<i32>,
    pub until: i32,
}

/// What a hurt fighter gains by going to be mended over staying, None where it had better stay: the worth of the health it lacks
/// (`lacks`), less what it would have earned until it is back after `away` seconds, or until it dies after `t_die`: `fire` a second
/// while its fight `lasts`, `earns` a second out of one. One about to die has little left to earn and goes for less,
/// where it lives through the walk (`in_reach_secs`).
/// Its life is no gain: counted, fighters with 97 to 99% of their health left whoever outranged them, which is flight
/// (v1a235 replayed, 96 sent to 16:00, 25 of them at over 90%)
fn mend_gain(lacks: f32, (fire, lasts): (f32, f32), earns: f32, t_die: f32, away: f32) -> Option<f32> {
    let stays = away.min(t_die);
    let fights = lasts.min(stays);
    let gain = lacks - fire.max(earns) * fights - earns * (stays - fights);
    (gain > 0.0).then_some(gain)
}

/// Whether a hurt fighter is mended where it stands: a repairer that walks to it has it whole in `there` seconds, before it dies
/// (`t_die`) and no later than its own trip would (`trip`), and it fights on all the while. A Tzar at 82 % walked 83 s back to be
/// mended and a Shiva at 77 % 120 s (v1a249), with 36 Graverobbers made (owner, 2026-12-30: "why do you even pull the units out ?
/// you can send repair bots to fix them")
fn mended_there(there: f32, trip: f32, t_die: f32) -> bool {
    there < t_die && there <= trip
}

/// The seconds a walk straight from `from` to `to` at `speed` is in reach of any of `guns` (place, reach, speed): until it leaves
/// the last of them, for those come closer on the way too. A gun that has it in reach follows it, and one as fast never loses it.
/// Taken as standing still, a Tzar with 7 s to live was told 5.3 s of fire on a walk of 59 and sent home from the fight: in v1a238
/// 204 fighters, 44,098 metal, a quarter of all we lost to 40:00, died on that walk, half of them within 3.3 s of turning round,
/// at 0.83 of their health (median of those sent off under fire)
fn in_reach_secs(from: Vec3, to: Vec3, speed: f32, guns: &[(Vec3, f32, f32)]) -> f32 {
    let len = from.d2(&to);
    if len <= 0.0 || speed <= 0.0 {
        return if guns.iter().any(|g| g.0.d2(&from) <= g.1) { f32::INFINITY } else { 0.0 };
    }
    let (ux, uz) = ((to.x - from.x) / len, (to.z - from.z) / len);
    let out = guns.iter().filter_map(|&(p, r, v)| {
        let (dx, dz) = (p.x - from.x, p.z - from.z);
        let (along, gap) = (dx * ux + dz * uz, dx * dx + dz * dz - r * r);
        let v = if gap <= 0.0 { v } else { 0.0 };
        if v >= speed {
            return Some(f32::INFINITY);
        }
        // the last second at which it is `r` from a gun coming after it: (speed t)^2 - 2 speed t along + gap = 2 r v t + (v t)^2
        let (a, b) = (speed * speed - v * v, speed * along + r * v);
        let root = b * b - a * gap;
        (root >= 0.0).then(|| (b + root.sqrt()) / a).filter(|&t| t > 0.0)
    });
    // along: the straight walk's part under fire, as straight as the shots
    out.fold(0.0f32, f32::max).min(len / speed)
}

impl Brain {
    /// Hurt fighters to a repairer of ours and back: those on their way are kept until whole, whoever is there is told to mend
    /// them, and each other hurt one is weighed (`mend_gain`). Run before the hunts, which then don't count on them
    pub(super) fn mend(&mut self, g: &mut Game) {
        let mut tp = std::time::Instant::now();
        self.mend_serve(g);
        self.mend_send(g);
        self.time_part("army.mend", &mut tp);
    }

    /// Those on their way: whole or gone, or their repairer gone or the trip twice as long as told, they are the army's again; the rest are mended once
    /// in its reach. The order goes before the repairer's own work, which it keeps (`Game::repair_first`)
    fn mend_serve(&mut self, g: &mut Game) {
        let on: Vec<(i32, Mend)> = self.army.mend.iter().map(|(&u, &m)| (u, m)).collect();
        for (u, m) in on {
            let unit = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o.pos, o.hp, d.health, d.radius)));
            let by = self.world.own.get(&m.by).and_then(|o| self.def(o.def).map(|d| (o.pos, d.build_distance)));
            let over = match (unit, by) {
                (None, _) => Some("dead"),
                (Some((_, hp, full, _)), _) if hp >= full => Some("whole"),
                (_, None) => Some("no repairer"),
                (Some((at, _, _, r)), Some((to, reach))) => {
                    let there = at.d2(&to) <= reach + r;
                    if there {
                        // its health is read, not worked out from its own healing: a repair of two seconds between two reads
                        // was never seen, and the Pawn #2648, mended, was sent to the same turret four times (sim mend4_5)
                        if let Some(o) = self.world.own.get_mut(&u) {
                            o.mended = true;
                        }
                        // told again when the time it takes is over and it isn't whole
                        let due = m.told.is_none_or(|f| (g.frame - f) as f32 / FPS > m.secs + (2 * super::SLOW) as f32 / FPS);
                        if due && self.commander(m.by) == "job" && self.chain(g, m.by, "job") {
                            g.repair_first(m.by, u);
                            if let Some(x) = self.army.mend.get_mut(&u) {
                                x.told = Some(g.frame);
                            }
                        }
                    } else if !g.order_on_way(u) && g.unit_order_count(u) == 0 {
                        // stopped short of it: sent on, its last place no longer the same as this one
                        self.army.moved_at.remove(&u);
                        self.army_go(g, u, to, "mend", Some(reach / 2.0), true);
                    }
                    (g.frame > m.until).then_some("too long")
                }
            };
            if let Some(why) = over {
                self.army.mend.remove(&u);
                if self.world.own.contains_key(&u) {
                    self.army.rested.insert(u);
                }
                let hp = unit.map_or(0.0, |x| x.1 / x.2.max(f32::EPSILON));
                let off = unit.zip(by).map_or(-1.0, |(a, b)| a.0.d2(&b.0) - b.1 - a.3);
                let told = m.told.map_or(-1.0, |f| (g.frame - f) as f32 / FPS);
                g.log(&format!("[ANV-MEND] f={} #{u} over: {why} hp={hp:.2} by=#{} off={off:.0} told={told:.0}", g.frame, m.by));
            }
        }
    }

    /// Each hurt fighter not on its way yet: the repairer that has it whole soonest, those before it there counted, and whether
    /// going there pays (`mend_gain`). Only one that may go (`Army::may_mend`), and not one that would die on the way out of their fire (`dies_on_way`): it shoots till it falls
    fn mend_send(&mut self, g: &mut Game) {
        let ev = self.defs.e_per_m;
        let hurt: Vec<i32> = self
            .hurt
            .iter()
            .copied()
            .filter(|u| self.army.may_mend(*u))
            .collect();
        if hurt.is_empty() {
            return;
        }
        // who mends: turrets, and builders at a frame that keeps them until the fighter is there. One counted wherever it stood was
        // gone at 217 of 324 arrivals (played, 18 minutes, sim mend4_1). (id, place, reach, power, seconds taken, seconds it stays)
        let mut by: Vec<(i32, Vec3, f32, f32, f32, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done && self.commander(o.id) == "job")
            .filter_map(|o| self.def(o.def).filter(|d| d.can_repair && d.build_speed > 0.0 && !d.factory && !d.flies).map(|d| (o, d)))
            .filter_map(|(o, d)| {
                let stays = if !d.mobile {
                    f32::INFINITY
                } else {
                    let (def, done, _) = self.work_target(o).filter(|_| matches!(o.job, Job::Build { .. } | Job::Assist(_)))?;
                    // (with all that help it: its frame is done sooner)
                    let with = |q: &crate::world::Own| match (&q.job, &o.job) {
                        (Job::Assist(t), _) if *t == o.id => true,
                        (Job::Build { pos: a, .. }, Job::Build { pos: b, .. }) => a.d2(b) <= 1.0,
                        (Job::Assist(a), Job::Assist(b)) => a == b,
                        _ => false,
                    };
                    let crew: f32 = self.world.own.values().filter(|q| with(q)).filter_map(|q| self.def(q.def)).map(|q| q.build_speed).sum();
                    (1.0 - done?).max(0.0) * self.def(def)?.build_time / crew.max(d.build_speed)
                };
                Some((o.id, o.pos, d.build_distance, d.build_speed, 0.0, stays))
            })
            .collect();
        for b in &mut by {
            b.4 = self.army.mend.values().filter(|m| m.by == b.0).map(|m| m.secs).sum();
        }
        let record = self.fought_record(g.frame);
        // their guns we know of, and how far they reach
        let guns: Vec<(Vec3, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar || e.building)
            .filter_map(|e| self.def(e.def).filter(|d| d.is_armed() && d.range_ground > 0.0).map(|d| (e.pos, self.world.reach(e.id, d), if e.building { 0.0 } else { d.speed })))
            .collect();
        let mut left: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
        for u in hurt {
            let Some((pos, hp, d)) = self.world.own.get(&u).filter(|o| o.done).and_then(|o| self.def(o.def).map(|d| (o.pos, o.hp, d.clone()))) else {
                continue;
            };
            if !fights(&d) || d.flies || hp <= 0.0 || hp >= d.health {
                continue;
            }
            // one a builder is on its way to is mended where it fights (`repair_pick`)
            if self.world.own.values().any(|q| matches!(q.job, Job::Repair(x) if x == u)) {
                continue;
            }
            let (h, v) = (hp / d.health, d.value(ev));
            let work = (1.0 - h) * d.build_time;
            let best = by
                .iter()
                .enumerate()
                .map(|(i, b)| (self.walk_own(&d, pos, b.1, b.2), work / b.3, i))
                .filter(|&(walk, _, i)| walk <= by[i].5)
                .map(|(walk, secs, i)| (walk.max(by[i].4) + secs, walk, secs, i))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(by[a.3].0.cmp(&by[b.3].0)));
            let Some((whole, walk, secs, i)) = best else { continue };
            let away = whole + walk;
            let (dps, _) = self.world.own.get(&u).map_or((0.0, Vec::new()), |o| self.fire_on(g, o));
            let t_die = if dps > 0.0 { hp / dps } else { f32::INFINITY };
            // what it earns where it is: in a fight the worth its fire takes off its target, else what our fighters earned a second
            // of this game (`time_away`)
            let on = self.aim.get(&u).and_then(|e| self.world.enemies.get(e)).and_then(|e| self.def(e.def).map(|ed| (e, ed)));
            let fire = on
                .filter(|(e, _)| e.pos.d2(&pos) <= d.range_ground + d.radius)
                .map_or(0.0, |(_, ed)| self.defs.dps(&d, ed) / ed.health.max(f32::EPSILON) * ed.value(ev));
            // its fight lasts until its target falls to all of ours that shoot at it
            let lasts = on.filter(|_| fire > 0.0).map_or(0.0, |(e, _)| *left.entry(e.id).or_insert_with(|| self.falls_after(e.id)));
            let earns = time_away(&[(self.fighter_value(&d).max(0.0), v * h, 1.0)], self.h, record);
            let pays = |away: f32| mend_gain(v * (1.0 - h), (fire, lasts), earns, t_die, away);
            let Some(gain) = pays(away) else { continue };
            // one of ours that mends can come to it sooner: it stays, and that one's next work is weighed with it (`repair_pick`)
            // along: `walk_own`, the repairer's way to it over the ground as the fighter's own to a repairer is timed above
            let there = self
                .world
                .own
                .values()
                .filter(|o| o.done && !matches!(o.job, Job::Repair(_)) && self.commander(o.id) == "job")
                .filter_map(|o| self.def(o.def).filter(|b| b.can_repair && b.mobile && !b.commander && b.build_speed > 0.0).map(|b| (o, b)))
                .map(|(o, b)| self.walk_own(b, o.pos, pos, b.build_distance + d.radius) + work / b.build_speed)
                .fold(f32::INFINITY, f32::min);
            if mended_there(there, whole, t_die) {
                continue;
            }
            let to = by[i].1;
            let under = in_reach_secs(pos, to, d.speed, &guns);
            // (the walk's own fire is what is on it now; shot by nobody, it doesn't walk into their reach to be mended)
            if dies_on_way(dps * under, hp) || dps <= 0.0 && under > 0.0 {
                continue;
            }
            // over the ground, once, for the one that would go
            let walked = self.travel_secs(g, &d, pos, to);
            if !walked.is_finite() || pays(away + 2.0 * (walked - walk).max(0.0)).is_none() {
                continue;
            }
            // to a place well in the repairer's reach, on its own side of it
            let gap = pos.d2(&to);
            let k = (by[i].2 / 2.0 / gap.max(f32::EPSILON)).min(1.0);
            let place = Vec3 { x: to.x + (pos.x - to.x) * k, y: to.y, z: to.z + (pos.z - to.z) * k };
            self.army.mend.insert(u, Mend { by: by[i].0, secs, told: None, until: g.frame + (2.0 * whole * FPS) as i32 + 4 * super::SLOW });
            let near = gap <= by[i].2;
            // (the same place as its last only within the repairer's reach: within its own guns' reach, 360 of 798 never set out)
            if !near && !self.army_go(g, u, place, "mend", Some(by[i].2 / 2.0), dps > 0.0) {
                self.army.mend.remove(&u);
                continue;
            }
            self.army.off_for_mend(u);
            self.joins.remove(&u);
            self.step_at.remove(&u);
            by[i].4 += secs;
            g.log(&format!(
                "[ANV-MEND] f={} #{u} {} hp={h:.2} to #{} walk={walked:.0} secs={secs:.0} gain={gain:.0} earns={earns:.2} t_die={t_die:.0} lasts={lasts:.0} under={under:.1}",
                g.frame, d.name, if by[i].5.is_finite() { format!("{} builder", by[i].0) } else { format!("{} turret", by[i].0) }
            ));
        }
    }

    /// The seconds until enemy `e` falls to those of ours that shoot at it now: its health over their fire. For ever when none does
    fn falls_after(&self, e: i32) -> f32 {
        let Some((x, ed)) = self.world.enemies.get(&e).and_then(|x| self.def(x.def).map(|ed| (x, ed))) else { return 0.0 };
        let fire: f32 = self
            .aim
            .iter()
            .filter(|a| *a.1 == e)
            .filter_map(|(u, _)| self.world.own.get(u))
            .filter_map(|o| self.def(o.def).filter(|d| o.pos.d2(&x.pos) <= d.range_ground + d.radius))
            .map(|d| self.defs.dps(d, ed))
            .sum();
        if fire > 0.0 { self.world.enemy_hp(x, ed) / fire } else { f32::INFINITY }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Graverobber 20 s off has the Tzar whole before its own walk back would: it stays and fights. The opposites: one that would be
    /// dead by then goes, and so does one whose nearest repairer is farther off than the turret it can walk to
    #[test]
    fn a_fighter_stays_where_a_repairer_comes_to_it() {
        assert!(mended_there(20.0 + 36.0, 83.0 + 36.0, f32::INFINITY));
        assert!(!mended_there(20.0 + 36.0, 83.0 + 36.0, 30.0));
        assert!(!mended_there(150.0, 60.0, f32::INFINITY));
    }

    /// v1a231 to v1a235: 0 to 11 of 129 to 270 fighters that fell under half were ever mended. A Thug (150) at 40% with 5 s to live
    /// goes to a turret 30 s off, and so does one nobody shoots at. The opposites: lightly hurt in a fight it lives through it
    /// stays, and for a scratch nobody walks a minute
    #[test]
    fn a_hurt_fighter_goes_when_its_health_is_worth_more_than_its_fire() {
        let none = f32::INFINITY;
        assert!(mend_gain(90.0, (10.0, 40.0), 0.3, 5.0, 68.0).is_some());
        assert!(mend_gain(90.0, (0.0, 0.0), 0.3, none, 68.0).is_some());
        assert_eq!(mend_gain(30.0, (10.0, 40.0), 0.3, none, 68.0), None);
        assert_eq!(mend_gain(7.0, (0.0, 0.0), 0.3, none, 68.0), None);
        // a Pounder with 94% of its health does not run from fire that would kill it in 40 s
        assert_eq!(mend_gain(13.0, (0.0, 0.0), 0.6, 40.0, 180.0), None);
    }

    /// The walk counts the seconds until it is out of the last gun's reach: one that stands behind it soon, one it walks
    /// towards for longer, one off its way not at all
    #[test]
    fn a_walk_is_under_fire_until_it_leaves_the_last_gun() {
        let at = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        assert_eq!(in_reach_secs(at(0.0, 0.0), at(1000.0, 0.0), 50.0, &[(at(-200.0, 0.0), 300.0, 0.0)]), 2.0);
        assert_eq!(in_reach_secs(at(0.0, 0.0), at(1000.0, 0.0), 50.0, &[(at(200.0, 0.0), 300.0, 0.0)]), 10.0);
        assert_eq!(in_reach_secs(at(0.0, 0.0), at(1000.0, 0.0), 50.0, &[(at(500.0, 900.0), 300.0, 0.0)]), 0.0);
    }

    /// Whoever shoots at it comes after it: one as fast has it under fire all the way, a slower one until it is left behind, and one
    /// that has it not in reach does not follow. The opposite: a tower, and a slow gun, are soon left, so the hurt still go home
    #[test]
    fn a_gun_follows_who_leaves_it() {
        let at = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let secs = |g: (Vec3, f32, f32)| in_reach_secs(at(0.0, 0.0), at(1000.0, 0.0), 50.0, &[g]);
        assert_eq!(secs((at(-200.0, 0.0), 300.0, 50.0)), 20.0);
        assert!((secs((at(-200.0, 0.0), 300.0, 25.0)) - 4.0).abs() < 0.01);
        assert_eq!(secs((at(-200.0, 0.0), 300.0, 0.0)), 2.0);
        assert_eq!(secs((at(-400.0, 0.0), 300.0, 90.0)), 0.0);
    }
}
