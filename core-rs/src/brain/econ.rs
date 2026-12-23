//! Economy: what each builder does next and what each lab makes next, by one valuation (metal equivalent over the
//! horizon per second of the builder's or lab's time).
use super::jobs::{JobCtx, Then, JOB_KINDS};
use super::{rescue_secs, Brain, FPS, KINDS, PLAN, SLOW, SPOT};
use crate::defs::Def;
use crate::game::{Game, Vec3};
use crate::world::Job;
use std::collections::BTreeMap;

/// The share of a job's time (`busy` seconds from now) after the enemy can first be there (`reach` seconds from now).
pub(crate) fn exposure(reach: f32, busy: f32) -> f32 {
    ((busy - reach).max(0.0) / busy.max(f32::EPSILON)).min(1.0)
}

/// The seconds of warning a raid gives the commander: from the moment it shows (`warning`), or from now if it is nearer
/// than that. `r` is the raid's seconds already less the `after` seconds until the walk sets out, so they are given back:
/// a raid that comes while the job is done shows as it comes, it does not take the warning away. Left out, a raid 30 s
/// off read 70 s from now gave -40 s, and the walk home from a Solar 530 from home read as death (`com_risk=177856` of a
/// 181,348 stake with `way=0.00 caught=0.00`): every job at home was refused and the commander stood at mid-map from
/// 11:57 (sim un_3 f=21511-22950)
fn raid_warned(r: f32, after: f32, warning: f32) -> f32 {
    (r + after).max(0.0).min(warning)
}

/// The share of a walk to cover, `bk` seconds long, still ahead when the raid fires `warned` seconds after it showed: 0
/// at cover itself
fn walk_left(bk: f32, warned: f32) -> f32 {
    ((bk - warned).max(0.0) / bk.max(f32::EPSILON)).min(1.0)
}

/// The share of a raid that catches it, `warned` seconds after the raid showed: by the cover it is safest running to, of
/// the nearest that holds at each share (the share, the seconds' walk there). A longer walk is never safer, so of those
/// that hold alike only the nearest is asked (`Brain::com_cover`)
fn caught_by(warned: f32, covers: impl IntoIterator<Item = (f32, f32)>) -> f32 {
    covers.into_iter().map(|(hold, bk)| 1.0 - (1.0 - walk_left(bk, warned)) * hold).fold(1.0, f32::min)
}

/// What the foes in sight cost on a walk: `by` is each one's chance to be met (`est::raid::chance_met`) and its kind,
/// `lost` the share lost against a group. The worst of the groups, the likeliest met first: a foe that joins never makes
/// the walk safer, and one that only might be there is not counted as there. All of them counted as met at every place
/// they can reach by then, the 110 s walk home from the front read as certain death (`way=1.000 back=523692` of a 523,692
/// stake), and as a job is charged what it adds to that, every wreck farther out was free: the commander took ones of 59,
/// 209 and 354 with `risk=0` until a Catapult killed it, 461 to 168 metal/s ahead (sim n11_14 f=57483-60300)
fn worst_met(mut by: Vec<(f32, i32)>, lost: impl Fn(&[(i32, f32)]) -> f32) -> f32 {
    by.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut them: Vec<(i32, f32)> = Vec::with_capacity(by.len());
    let mut worst = 0.0f32;
    for (k, &(c, i)) in by.iter().enumerate() {
        // no group from here on can be worse: each is met less often than this one's chance
        if c <= worst {
            break;
        }
        them.push((i, 1.0));
        // those with one chance are met as one group
        if by.get(k + 1).is_none_or(|n| n.0 < c) {
            worst = worst.max(c * lost(&them));
        }
    }
    worst
}

/// What of a decision's shortage one job closes, in metal: an energy maker the energy gap, an extractor or converter the metal
/// gap up to what it brings in before it is lost (`brings`), and what multiplies the builders (a lab, a turret) either. A job that
/// loses more than this is not carried out (`Brain::jobs`): staying short costs less.
fn gap_answered(makes_energy: bool, makes_metal: bool, gap_e: f32, gap_m: f32, brings: f32) -> f32 {
    if makes_energy {
        gap_e
    } else if makes_metal {
        gap_m.min(brings)
    } else {
        gap_e + gap_m
    }
}

#[cfg(test)]
mod gap_tests {
    use super::gap_answered;

    /// The owner's game at 32:37: energy short by 31, metal by 114,577. The reactor that loses 4,298 answers 31 of it.
    #[test]
    fn an_energy_maker_is_not_paid_for_the_metal_short() {
        assert!(4298.0 > gap_answered(true, false, 31.0, 114577.0, f32::INFINITY));
        assert!(4964.0 > gap_answered(true, false, 614.0, 129896.0, f32::INFINITY));
    }

    /// The opposite: energy truly short is still answered at a small loss, and an extractor still answers the metal.
    #[test]
    fn a_shortage_is_still_answered_by_what_closes_it() {
        assert!(24.0 < gap_answered(true, false, 5000.0, 0.0, f32::INFINITY));
        assert!(300.0 < gap_answered(false, true, 31.0, 114577.0, 500.0));
        assert!(400.0 < gap_answered(false, false, 31.0, 1000.0, f32::INFINITY));
    }
}

#[cfg(test)]
mod caught_tests {
    use super::*;
    use crate::brain::est::raid::chance_met;

    /// The share lost to `n` foes, more with each
    fn lost(them: &[(i32, f32)]) -> f32 {
        let n = them.len() as f32;
        n * n / (n * n + 1.0)
    }

    /// Ten foes in sight on Comet Catcher, each at 62 a second, met on a walk `secs` long
    fn walk(secs: f32) -> f32 {
        let c = chance_met(2.0 * 450.0 * 62f32.hypot(37.0) * secs, 450.0, 62.0 * secs, 8192.0 * 6144.0);
        worst_met((0..10).map(|i| (c, i)).collect(), lost)
    }

    // A long walk home past foes in sight is not certain death, so a job farther out still costs more
    #[test]
    fn foes_far_off_may_not_be_met() {
        assert!(walk(110.0) < 0.5, "{}", walk(110.0));
    }

    // One close by is met, and those far off beside it never make it safer
    #[test]
    fn a_foe_close_by_is_met() {
        assert!(walk(5.0) > 0.9, "{}", walk(5.0));
        let near = worst_met(vec![(1.0, 1)], lost);
        assert!(worst_met(vec![(0.1, 2), (1.0, 1), (0.1, 3), (0.1, 4)], lost) >= near);
        assert_eq!(worst_met(vec![], lost), 0.0);
    }

    // The nearest cover is not the safest where it holds less; cover that can't be reached, or none, saves nobody
    #[test]
    fn the_cover_that_holds_is_run_to() {
        assert_eq!(caught_by(5.0, [(1.0, 4.0), (0.6, 1.0)]), 0.0);
        assert!((caught_by(5.0, [(1.0, 50.0), (0.6, 1.0)]) - 0.4).abs() < 1e-6);
        assert_eq!(caught_by(5.0, [(1.0, f32::INFINITY)]), 1.0);
        assert_eq!(caught_by(5.0, []), 1.0);
    }
}

/// The shares of a plant's full draw its worth is worked out at, halvings of it: how the work is spread, not a choice
const LAB_SHARES: [f32; 4] = [0.125, 0.25, 0.5, 1.0];

/// What a curve worked out at the shares `xs` (rising, nothing at none) says at `x`, on the line between the two points
/// around it; past the last, the last. Only those two are asked for (`Brain::lab_output_value`)
fn on_curve(xs: &[f32], x: f32, at: impl Fn(usize) -> f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let Some(k) = xs.iter().position(|&p| p >= x) else { return at(xs.len() - 1) };
    let (x0, y0) = if k > 0 { (xs[k - 1], at(k - 1)) } else { (0.0, 0.0) };
    y0 + (at(k) - y0) * (x - x0) / (xs[k] - x0)
}

#[cfg(test)]
mod valued_tests {
    use super::*;

    // a job that makes 8,000 of metal for 230: the price it is picked at is not told to the next price
    #[test]
    fn a_dear_metal_does_not_raise_the_face() {
        let worth = |e: &Eco| (8000.0 - 230.0) * e.p_m;
        let cheap = Eco { p_m: 1.0, ..Default::default() }.valued(worth);
        let dear = Eco { p_m: 12.25, ..Default::default() }.valued(worth);
        assert!(dear.0 > 12.0 * cheap.0, "the value still reads the price");
        assert_eq!(dear.1, cheap.1, "the face does not");
    }

    // the opposite case: a job worth many times its metal still says so, and raises the price of a metal that is short
    #[test]
    fn a_good_job_still_tells_its_worth() {
        let (_, face) = Eco { p_m: 12.25, ..Default::default() }.valued(|e| (8000.0 - 230.0) * e.p_m);
        assert!(face / 230.0 > 30.0);
    }
}

#[cfg(test)]
mod curve_tests {
    use super::*;

    // two builders asking of one plant at flows a little apart: one pair of points between them
    #[test]
    fn flows_a_little_apart_share_their_points() {
        let asked = std::cell::RefCell::new(std::collections::BTreeSet::new());
        let at = |k: usize| {
            asked.borrow_mut().insert(k);
            LAB_SHARES[k] * 100.0
        };
        assert!((on_curve(&LAB_SHARES, 0.13, at) - 13.0).abs() < 1e-3);
        assert!((on_curve(&LAB_SHARES, 0.14, at) - 14.0).abs() < 1e-3);
        assert_eq!(asked.borrow().len(), 2);
    }

    // more metal is still worth more, none is worth nothing, and past its full draw no more
    #[test]
    fn a_larger_flow_is_worth_more() {
        let at = |k: usize| [10.0, 18.0, 30.0, 45.0][k];
        assert_eq!(on_curve(&LAB_SHARES, 0.0, at), 0.0);
        assert_eq!(on_curve(&LAB_SHARES, 0.0625, at), 5.0);
        assert!(on_curve(&LAB_SHARES, 0.3, at) < on_curve(&LAB_SHARES, 0.6, at));
        assert_eq!(on_curve(&LAB_SHARES, 3.0, at), 45.0);
    }
}

/// Whether a round of decisions is over: what it read has changed since it began (`news`, `Brain::read_news`), and that was
/// 10 s ago (owner, 2026-12-11: "you are allowed to redecide every 10 seconds max")
fn round_due(began: Option<(i32, i64)>, news: i64, now: i32) -> bool {
    began.is_none_or(|(at, was)| was != news && now - at >= crate::brain::army::REDECIDE_FRAMES)
}

/// Whether the plants' and constructors' prices are worked out again (`Brain::read_news`): at once when who there is to do
/// the work has changed (`crew`: a second plant must see the constructor the first has just begun, which `key` does not
/// hold), and for anything else they read (`key`) once the last time is 10 s ago (owner, 2026-12-11: "you are allowed to redecide every 10 seconds max"). Taken at
/// every change, each job done of any builder's plan and each enemy seen threw every price away: 2,472 times in 31
/// minutes, 231 in one (v1a80 replayed)
fn news_due(was: Option<u64>, key: u64, last: Option<(i32, u64)>, crew: u64, now: i32) -> bool {
    last.is_none_or(|(at, c)| c != crew || (was != Some(key) && now - at >= crate::brain::army::REDECIDE_FRAMES))
}

/// Whether a helper's choice still stands: whom it helps was decided at `weighed` (`Brain::weighed_on`; none: that choice
/// is over - its plant's unit is done, the builder it helps went on to another site - and it is decided again at once).
/// Owner, 2026-12-11: "you are allowed to redecide every 10 seconds max". 1,592 of the 1,660 picks made within 10 s of
/// the same builder's last were helpers', each a whole search over every job, 840 of them since anything of ours was
/// begun or done anywhere (sims n8_0-3)
fn help_stands(weighed: Option<i32>, now: i32) -> bool {
    weighed.is_some_and(|at| now - at < crate::brain::army::REDECIDE_FRAMES)
}

#[cfg(test)]
mod news_tests {
    use super::*;

    // a far enemy seen or a builder's next job, 1 s after the last pricing: the prices stand
    #[test]
    fn a_change_elsewhere_waits() {
        assert!(!news_due(Some(1), 2, Some((3000, 7)), 7, 3030));
        assert!(news_due(Some(1), 2, Some((3000, 7)), 7, 3300), "and is taken 10 s on");
    }

    // a plant's worth stands for its round, and the next round takes what changed
    #[test]
    fn a_round_lasts_ten_seconds() {
        assert!(round_due(None, 1, 1));
        assert!(!round_due(Some((3000, 1)), 2, 3299));
        assert!(round_due(Some((3000, 1)), 2, 3300), "what changed at 5 s is taken");
        assert!(!round_due(Some((3000, 1)), 1, 9000), "nothing changed is never worked out again");
    }

    // a helper keeps its lab while a Solar is done elsewhere; its plant's unit done, it is decided again at once
    #[test]
    fn a_helper_stands_for_ten_seconds() {
        assert!(help_stands(Some(3000), 3299));
        assert!(!help_stands(Some(3000), 3300), "and is looked at again 10 s on");
        assert!(!help_stands(None, 3001), "what it helped is over");
    }

    // a constructor ordered, done or lost is seen at once, and so is the first pricing; nothing changed is never priced
    #[test]
    fn a_change_of_crew_does_not() {
        assert!(news_due(Some(1), 2, Some((3000, 7)), 8, 3001));
        assert!(news_due(Some(2), 2, Some((3000, 7)), 8, 3001), "a constructor ordered moves no other key");
        assert!(news_due(None, 2, None, 7, 1));
        assert!(!news_due(Some(2), 2, Some((3000, 7)), 7, 9000));
    }
}

#[cfg(test)]
mod raid_warned_tests {
    use super::*;

    /// Sim un_3 f=21511: a raid 30 s off, the walk home of 14 s set out 70 s from now, 20 s of warning
    #[test]
    fn a_later_walk_beside_home_is_not_death() {
        assert_eq!(walk_left(14.0, raid_warned(30.0 - 70.0, 70.0, 20.0)), 0.0);
        // at cover there is nothing left to walk, whenever it is read
        assert_eq!(walk_left(0.0, raid_warned(30.0 - 70.0, 70.0, 20.0)), 0.0);
    }

    /// Sim seed_od14_3: the wreck 65 s out, the nearest foe 88 s off and the walk home set out after 72 s: still caught
    /// for most of the way, and with no warning for all of it
    #[test]
    fn a_long_walk_home_is_still_charged() {
        assert!(walk_left(65.0, raid_warned(88.0 - 72.0, 72.0, 20.0)) > 0.6);
        assert_eq!(walk_left(65.0, raid_warned(88.0 - 72.0, 72.0, 0.0)), 1.0);
        // set out now, a raid nearer than its warning gives only its own seconds
        assert_eq!(raid_warned(5.0, 0.0, 20.0), 5.0);
    }
}

/// The length of the segment a-b (on the ground plane) inside the circle of radius r about c.
pub(crate) fn chord(a: Vec3, b: Vec3, c: Vec3, r: f32) -> f32 {
    chord_span(a, b, c, r).map_or(0.0, |(lo, hi)| hi - lo)
}

/// The stretch of the segment a-b (distances from a) inside the disc of radius r about c, if any.
pub(crate) fn chord_span(a: Vec3, b: Vec3, c: Vec3, r: f32) -> Option<(f32, f32)> {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    let len = (dx * dx + dz * dz).sqrt();
    if len <= f32::EPSILON {
        return None;
    }
    let (ux, uz) = (dx / len, dz / len);
    // the foot of c on the line, as a distance from a, and c's distance from the line
    let along = (c.x - a.x) * ux + (c.z - a.z) * uz;
    let off2 = (c.x - a.x).powi(2) + (c.z - a.z).powi(2) - along * along;
    if off2 >= r * r {
        return None;
    }
    let half = (r * r - off2).sqrt();
    let (lo, hi) = ((along - half).max(0.0), (along + half).min(len));
    (hi > lo).then_some((lo, hi))
}

/// How far a late builder still walks by the engine's `course` until it is within `reach` of its site, when that is a walk
/// to go on with: `None` where the course never comes within reach (a cliff: rs189's Beamer) or is no shorter than the one
/// it was last timed by (`last`: it walked that one's time and gained nothing, so it is wedged). A walk is forecast over
/// the ground without our own buildings; 17 of the 19 builders called stuck in sims n36_0-3 and cor_n36_0-3 were walking
/// round them at full speed, and the good site was barred to every builder of their kind (n36_0 f=22456, #2568: 362 forecast)
fn way_left(course: &[Vec3], site: Vec3, reach: f32, last: Option<f32>) -> Option<f32> {
    let mut len = 0.0;
    for (i, p) in course.iter().enumerate() {
        if i > 0 {
            len += p.d2(&course[i - 1]);
        }
        if p.d2(&site) <= reach {
            return Some(len).filter(|l| last.is_none_or(|b| *l < b));
        }
    }
    None
}

#[cfg(test)]
mod way_left_tests {
    use super::{Vec3, way_left};

    const SITE: Vec3 = Vec3 { x: 984.0, y: 0.0, z: 2248.0 };

    /// #2568's walk to its Construction Turret (sim n36_0 f=22456): round our buildings, and it gets there
    #[test]
    fn a_way_round_our_buildings_is_walked_on() {
        let course = [Vec3::new(890.0, 0.0, 2600.0), Vec3::new(751.0, 0.0, 2752.0), Vec3::new(640.0, 0.0, 2572.0), Vec3::new(900.0, 0.0, 2300.0)];
        let left = way_left(&course, SITE, 160.0, None).expect("it gets there");
        assert!(left > 362.0, "longer than the walk forecast without buildings: {left}");
        assert!(way_left(&course, SITE, 160.0, Some(left + 100.0)).is_some());
    }

    /// The opposite: a course that ends out of reach (the commander under the cliff, rs189), none at all, and one no
    /// shorter after its whole time was walked: stuck
    #[test]
    fn a_cliff_and_a_wedged_builder_are_stuck() {
        let beamer = Vec3::new(2176.0, 0.0, 1488.0);
        let cliff = [Vec3::new(2205.0, 0.0, 1740.0), Vec3::new(2205.0, 0.0, 1728.0)];
        assert!(way_left(&cliff, beamer, 200.0, None).is_none());
        assert!(way_left(&[], SITE, 160.0, None).is_none());
        let course = [Vec3::new(890.0, 0.0, 2600.0), Vec3::new(900.0, 0.0, 2300.0)];
        let left = way_left(&course, SITE, 160.0, None);
        assert!(left.is_some() && way_left(&course, SITE, 160.0, left).is_none());
    }
}

/// Whether the one job a builder was `offered` is the site it already walks to (`walk`, the same place within `foot`): the
/// weighing chose that walk again, and it is not called off
fn only_its_walk(offered: &[(i32, Vec3)], walk: (i32, Vec3), foot: f32) -> bool {
    matches!(offered, [(def, pos)] if *def == walk.0 && pos.d2(&walk.1) <= foot)
}

/// What a chosen fight is worth to a builder: what it `brings` (foes killed, ours saved), and its own `stake` by the share
/// of its health it would lose if it kept on with its task under foes it can't reach from there
fn fight_worth(brings: f32, stake: f32, share: f32) -> f32 {
    brings + stake * share.clamp(0.0, 1.0)
}

/// Whether any foe of a fight is still alive as far as we know: one gone from sight is, a dead one is not
fn foes_left(foes: &[(i32, f32)], known: impl Fn(&i32) -> bool) -> bool {
    foes.iter().any(|(f, _)| known(f))
}

/// The fire in `hits` (frame, damage, shooter) at frame `now`, as damage a second, and its shooters. A shooter fires
/// at the damage it landed within its own reload (`gap`, in frames) over that reload, and is on us till the reload has
/// passed: read over one second whatever the gun, a rocket bot's 251 every 3.4 s was 251 a second in the look after its
/// shot and no fire in the looks between. The commander stood under that reading (`dps_in=276 t_die=12.7` for a cover
/// 12.6 s off) and died there (sim cor_n39_4 f=26385-26721); over 405 looks of 90 memory games, 331 said more than twice
/// the fire that came in the next 3 s. One we don't know has no reload to go by: its hits of the last second are its rate
pub(crate) fn fire_rate(hits: &[(i32, f32, i32)], now: i32, gap: impl Fn(i32) -> Option<i32>) -> (f32, Vec<i32>) {
    let mut who: Vec<i32> = Vec::new();
    let mut dps = 0.0;
    for &(at, dmg, by) in hits {
        let known = gap(by);
        let span = known.map_or(2 * SLOW, |w| w.max(2 * SLOW));
        let on = if span > 2 * SLOW { now - at < span } else { now - at <= span };
        if !on {
            continue;
        }
        dps += dmg * FPS / span as f32;
        who.push(by);
    }
    who.sort_unstable();
    who.dedup();
    (dps, who)
}

#[cfg(test)]
mod fire_rate_tests {
    use super::fire_rate;

    /// a rocket bot's shot of 251 every 101 frames is 75 a second at every look between its shots, never 251 and never 0
    #[test]
    fn a_slow_gun_fires_at_its_own_rate() {
        for now in [1001, 1016, 1031, 1061, 1100] {
            let (dps, who) = fire_rate(&[(1000, 251.0, 7)], now, |_| Some(101));
            assert!((70.0..80.0).contains(&dps), "{dps} at {now}");
            assert_eq!(who, vec![7]);
        }
        assert_eq!(fire_rate(&[(1000, 251.0, 7)], 1101, |_| Some(101)), (0.0, vec![]));
    }

    /// and what is deadly still reads so: a fast gun by its hits of the last second, several shooters added up
    #[test]
    fn fast_guns_and_many_shooters_add_up() {
        let fast: Vec<(i32, f32, i32)> = (0..10).map(|i| (1000 + 3 * i, 30.0, 7)).collect();
        assert!((fire_rate(&fast, 1028, |_| Some(3)).0 - 300.0).abs() < 1.0);
        let many: Vec<(i32, f32, i32)> = (0..10).map(|i| (1000 + i, 251.0, i)).collect();
        let (dps, who) = fire_rate(&many, 1040, |_| Some(101));
        assert!(dps > 700.0 && who.len() == 10, "{dps}");
        assert_eq!(fire_rate(&[(1000, 300.0, 7)], 1010, |_| None), (300.0, vec![7]));
    }
}

#[cfg(test)]
mod chase_tests {
    use super::super::{put_off, rescue_secs};
    use super::{fight_worth, foes_left};

    /// Sim pc_0 f=3450: a Solar worth 15,520 over 470 s, one Rover (26 metal) 2,816 off, about 68 s of walk, no foe that
    /// outranges the commander
    #[test]
    fn a_far_raider_does_not_take_the_commander_off_its_job() {
        let secs = rescue_secs(68.0, 0.7);
        assert!(fight_worth(26.0, 0.0, 1.0) < put_off("job", 15520.0, secs, 470.0));
    }

    /// The opposites: a foe firing from beyond its reach is fought (sim es20: a stake of 43,516, dead within 15 s of
    /// standing there), and so is one near on an extractor of ours (sim rs180)
    #[test]
    fn a_foe_that_hurts_us_is_still_fought() {
        let secs = rescue_secs(4.0, 3.0);
        assert!(fight_worth(273.0, 43516.0, secs / 15.0) > put_off("job", 15520.0, secs, 470.0));
        assert!(fight_worth(600.0, 0.0, 0.0) > put_off("job", 15520.0, secs, 470.0));
    }

    /// A fight ends with its last foe; one only out of sight still holds it (sim rc4b)
    #[test]
    fn a_fight_ends_with_its_last_foe() {
        assert!(!foes_left(&[(1106, 2625.0)], |_| false));
        assert!(foes_left(&[(1106, 2625.0), (1107, 900.0)], |f| *f == 1107));
    }
}

#[cfg(test)]
mod only_walk_tests {
    use super::{Vec3, only_its_walk};

    // The Solar the Construction Bot #3506 walked to (sim cor_n19w_1 f=33346)
    const SOLAR: (i32, Vec3) = (7, Vec3 { x: 648.0, y: 0.0, z: 3464.0 });

    /// Weighed off under a new foe and offered nothing but that same Solar, it was stopped and sent there again 16 frames on
    #[test]
    fn a_walk_chosen_again_is_not_stopped() {
        assert!(only_its_walk(&[SOLAR], SOLAR, 40.0));
    }

    /// The opposite: another place, another building, a choice of several, or nothing at all, and the walk is off
    #[test]
    fn a_walk_with_another_answer_is_stopped() {
        let far = (7, Vec3::new(1128.0, 0.0, 3384.0));
        assert!(!only_its_walk(&[far], SOLAR, 40.0));
        assert!(!only_its_walk(&[(8, SOLAR.1)], SOLAR, 40.0));
        assert!(!only_its_walk(&[SOLAR, far], SOLAR, 40.0));
        assert!(!only_its_walk(&[], SOLAR, 40.0));
    }
}

/// When a builder walking `way` at `speed`, then `stand` seconds at its end, first comes within `r` of a foe that stands at
/// `at` and goes on by `vel` a second, and how many of those seconds it is in that reach; None: the two never meet. Each stretch of the walk is read as the
/// foe sees it, a straight line past it (`chord_span`)
fn met_on(way: &[Vec3], speed: f32, stand: f32, at: Vec3, vel: Vec3, r: f32) -> Option<(f32, f32)> {
    let seen = |p: Vec3, t: f32| Vec3::new(p.x - vel.x * t, p.y, p.z - vel.z * t);
    let (mut t, mut first, mut secs) = (0.0f32, None, 0.0f32);
    // along: the walk's own course (`walk_route`), stretch by stretch, and the stand at its end
    let walked = way.windows(2).map(|w| (w[0], w[1], w[0].d2(&w[1]) / speed.max(f32::EPSILON)));
    for (from, to, dt) in walked.chain(way.last().map(|&e| (e, e, stand))) {
        let (a, b) = (seen(from, t), seen(to, t + dt));
        let len = a.d2(&b);
        // (one that goes along with it at its own pace stays as far off as it is)
        let span = if len > f32::EPSILON {
            chord_span(a, b, at, r).map(|(lo, hi)| (lo / len * dt, hi / len * dt))
        } else {
            (dt > 0.0 && a.d2(&at) <= r).then_some((0.0, dt))
        };
        if let Some((lo, hi)) = span {
            first = first.or(Some(t + lo));
            secs += hi - lo;
        }
        t += dt;
    }
    first.map(|f| (f, secs))
}

/// The share of a builder of `hp` lost on a walk to the foes it meets there: `by` is each one's chance to be met and the
/// damage it deals while the walk is in its reach. The worst of the groups, the likeliest met first, as the commander's
/// walk is read (`worst_met`): one that only might be there is not counted as there
fn share_met(mut by: Vec<(f32, f32)>, hp: f32) -> f32 {
    by.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
    let (mut dmg, mut worst) = (0.0f32, 0.0f32);
    for (c, x) in by {
        dmg += x;
        worst = worst.max(c * (dmg / hp.max(f32::EPSILON)).min(1.0));
    }
    worst
}

/// What the foes met on the way take off a job worth `value`: the builder (`stake`), and the job with it, as one that dies
/// on its way builds nothing
fn way_loss(met: f32, stake: f32, value: f32) -> f32 {
    met * (stake + value.max(0.0))
}

#[cfg(test)]
mod way_tests {
    use super::{Vec3, met_on, share_met, way_loss};
    use crate::brain::put_off;

    // the owner's game of 2026-12-23: the Advanced Construction Vehicle #4587 (2150 hp, 46 a second) at (5248,2096) on its
    // way to (1280,320), an extractor worth 15,293 over 453 s, the builder 701 metal at 12.33
    const HP: f32 = 2150.0;
    const V: f32 = 15293.0;
    const STAKE: f32 = 701.0 * 12.33;

    // A place on the ground
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3::new(x, 0.0, z)
    }

    // The walk west, straight
    fn way() -> [Vec3; 2] {
        [at(5248.0, 2096.0), at(1280.0, 320.0)]
    }

    // (what walking on loses, what the walk to cover 15 s away and back puts off) against foes met as often as `came`
    fn weighed(foes: &[(Vec3, Vec3, f32, f32)], came: f32) -> (f32, f32) {
        let by = foes.iter().filter_map(|f| met_on(&way(), 46.0, 0.0, f.0, f.1, f.2).map(|m| (came, m.1 * f.3))).collect();
        (way_loss(share_met(by, HP), STAKE, V), put_off("job", V, 30.0, 453.0))
    }

    /// Their army coming up the road, as logged at f=28260: walking on loses more than the walk to cover puts off, and at
    /// f=27842 the job was worth less than the other one it had (7,671)
    #[test]
    fn an_army_on_the_road_is_not_walked_into() {
        let mut foes = vec![(at(4648.0, 1827.0), at(40.0, 0.0), 350.0, 56.0), (at(4434.0, 1956.0), at(40.0, 0.0), 350.0, 56.0), (at(4326.0, 1891.0), at(40.0, 0.0), 350.0, 56.0)];
        foes.extend([(4343.0, 2112.0), (4267.0, 2179.0), (4252.0, 2129.0), (4317.0, 2159.0)].map(|(x, z)| (at(x, z), at(40.0, 0.0), 350.0, 56.0)));
        let (loss, off) = weighed(&foes, 0.62);
        assert!(loss > off, "{loss} lost against {off} put off");
        assert!(V - loss < 7671.0, "still worth {}", V - loss);
    }

    /// The opposite: foes that stand far from the road, or cross it long before the builder is there, take nothing off it
    #[test]
    fn a_foe_off_the_road_stops_nothing() {
        let far = (at(3000.0, 4500.0), at(0.0, 0.0), 350.0, 56.0);
        let passed = (at(3000.0, 1100.0), at(0.0, 60.0), 350.0, 56.0);
        assert_eq!(weighed(&[far, passed], 1.0).0, 0.0);
    }

    /// The opposite: one light raider that passes, met as rarely as one so far ahead comes (40 of 190 that game), is walked
    /// past
    #[test]
    fn a_passing_raider_does_not_turn_it() {
        let (loss, off) = weighed(&[(at(4000.0, 1530.0), at(70.0, 31.0), 230.0, 50.0)], 41.0 / 191.0);
        assert!(loss > 0.0 && loss < off, "{loss} lost against {off} put off");
    }

    /// One almost at its site is still there when a raider comes after its last step: the stand to build counts with the walk
    /// (v1a80 replayed, f=21360: #2786 with three coming 23 s ahead read nothing met on the few steps left)
    #[test]
    fn a_raider_that_comes_after_the_walk_is_met_at_the_site() {
        let (w, foe) = ([at(0.0, 0.0), at(100.0, 0.0)], (at(1000.0, 0.0), at(-50.0, 0.0)));
        assert_eq!(met_on(&w, 50.0, 0.0, foe.0, foe.1, 200.0), None);
        assert_eq!(met_on(&w, 50.0, 40.0, foe.0, foe.1, 200.0), Some((14.0, 8.0)));
    }

    /// A foe on the same course at the same pace is as far off all the way, and one that stands is met as long as the walk
    /// is in its reach
    #[test]
    fn the_meeting_is_timed() {
        let w = [at(0.0, 0.0), at(1000.0, 0.0)];
        assert_eq!(met_on(&w, 50.0, 0.0, at(100.0, 0.0), at(50.0, 0.0), 200.0), Some((0.0, 20.0)));
        assert_eq!(met_on(&w, 50.0, 0.0, at(500.0, 0.0), at(0.0, 0.0), 100.0), Some((8.0, 4.0)));
    }
}

/// The length of the union of stretches on a line.
pub(crate) fn span_union(mut s: Vec<(f32, f32)>) -> f32 {
    s.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut total = 0.0;
    let mut cur: Option<(f32, f32)> = None;
    for (lo, hi) in s {
        cur = match cur {
            Some((a, b)) if lo <= b => Some((a, b.max(hi))),
            Some((a, b)) => {
                total += b - a;
                Some((lo, hi))
            }
            None => Some((lo, hi)),
        };
    }
    total + cur.map_or(0.0, |(a, b)| b - a)
}

/// The energy a second a unit's cloak draws while it wears one by our order, standing or moving (BAR's `cloakCost`,
/// `cloakCostMoving`): upkeep like any other, which the forecast counted only inside the engine's measured draw, read as
/// building (memory clk2 seed 2: a Twilight's 12/s)
pub fn cloak_draw(d: &Def, o: &crate::world::Own) -> f32 {
    if !o.cloaked || !d.can_cloak {
        0.0
    } else if o.vel.len2() > 0.0 {
        d.cloak_cost_moving
    } else {
        d.cloak_cost
    }
}

/// Expected energy per second of an energy building: its make minus its upkeep, plus the wind the engine reports
/// (capped by the generator), plus tidal.
pub fn energy_rate(d: &Def, g: &Game) -> f32 {
    let mut e = d.make_e - d.upkeep_e;
    if d.wind_gen > 0.0 {
        // the engine's wind forecast from its reading now over the plans' horizon (`Game::wind_ahead`: its walk as a
        // chain), E[min(strength, windGenerator)] (Recoil `CUnit::UpdateWind`). Was a uniform draw over the map's range: (min+max)/2
        // = 10 on Supreme Isthmus (1..19), where the engine's walk blows ~14.2 (2026-12-04)
        e += g.wind_ahead(d.wind_gen);
    }
    if d.tidal_gen > 0.0 {
        // the engine multiplies: a tidal generator makes the map's tide times its tidalgenerator (1 for every tidal
        // plant); taken as a cap, every one was worth 1 energy/s - on Hooked 1.1.1 (tidalStrength=80) an 80th of it
        e += g.tidal() * d.tidal_gen;
    }
    e
}

/// A walk over the spots by name: the lab, its site (x, z), the constructor, and whether metal is priced at face
pub type AskKey = (i32, i32, i32, i32, u64);

/// A walk over the spots a pick asked for: the lab's place, the extractors weighed with whether our builders share them,
/// and the constructors' news it was asked under (`Brain::con_for`)
pub type Asked = (Vec3, Vec<(i32, bool)>, i64);

/// Only the walks asked under the last news any was asked under are weighed for the next (`Brain::con_news_read`): what no
/// pick asks for any more drops out, and with no pick between two pieces of news the walks of the last picks stay
pub fn last_asked(asked: &mut BTreeMap<AskKey, Asked>) {
    let last = asked.values().map(|x| x.2).max();
    asked.retain(|_, x| Some(x.2) == last);
}

/// A constructor out of a lab, as every spot is weighed for it (`Brain::spot_ask`)
pub struct SpotAsk {
    pub lab_def: i32,
    pub lab: Vec3,
    pub cv: i32,
    /// the seconds the lab builds it, the horizon, and the seconds to the armies' meeting
    pub build: f32,
    pub h: f32,
    pub meet: f32,
    /// the lab's best fighter and what it costs
    pub fighter: Option<(i32, f32)>,
    /// how long our constructors live, in seconds
    pub life: f32,
    /// the metal/s our spending takes beyond the income, the store's room, and what an energy is worth in metal
    pub want: f32,
    pub room: f32,
    pub pe: f32,
    /// the metal's price here, and the plan's
    pub p_m: f32,
    pub p_plan: f32,
    pub kinds: Vec<SpotKind>,
}

impl SpotAsk {
    /// The walk's name (`AskKey`)
    pub fn key(&self) -> AskKey {
        (self.lab_def, self.lab.x as i32, self.lab.z as i32, self.cv, u64::from(self.p_m == 1.0))
    }
}

/// An extractor kind a constructor puts on the spots (`Brain::spot_kind`): its build seconds, the metal/s our spending has
/// room for with it, whether our builders build it too, and the spots open to it with what stands there now
pub struct SpotKind {
    pub opt: i32,
    pub tb: f32,
    pub want: f32,
    pub shared: bool,
    pub open: std::rc::Rc<Vec<(usize, f32)>>,
}

/// What a walk over the spots has seen so far (`Brain::weigh_spot`)
#[derive(Clone, Default)]
pub struct SpotWalk {
    /// the spots worth nothing: the kind, the place, its distance from the lab, what it brings, how far their base and our
    /// nearest fighter are. A spot behind one of them is no job either
    pub no_job: Vec<(i32, Vec3, f32, f32, f32, f32)>,
    /// the best spot worked out, for the note: value, spot, its hold, [travel, kept, left, metal, worth, lost]
    pub seen: Option<(f32, usize, f32, [f32; 6])>,
    /// the best one passed over at the straight line's travel, for the note while none is worked out
    pub passed: Option<(f32, usize, [f32; 6])>,
}

impl SpotWalk {
    /// What of the walk is kept once every spot is worked out: the note's two spots
    fn kept(&self) -> SpotWalk {
        SpotWalk { no_job: Vec::new(), ..self.clone() }
    }
}

/// The constructors' next set of spot values under way (`Brain::spot_refresh`): each walk with its spots left to weigh, the
/// news it is for and the frame it began
pub struct SpotRefresh {
    pub asks: Vec<(SpotAsk, SpotWalk, Vec<usize>)>,
    pub cause: Option<crate::cause::Cause>,
    pub began: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Eco {
    pub m_inc: f32,
    pub e_inc: f32,
    pub m_cur: f32,
    pub e_cur: f32,
    pub m_sto: f32,
    pub e_sto: f32,
    /// what our builders and labs would spend per second fully supplied (metal, energy)
    pub dem_m: f32,
    pub dem_e: f32,
    /// metal per energy: what an energy unit is worth now
    pub p_e: f32,
    /// metal per energy in a second energy binds: what the spending it lets run makes of it (`p_e` before its share of
    /// the binding seconds). Energy that fills a gap is worth this; its share of the time is in the gap's own mean
    pub p_e_bind: f32,
    /// metal per energy to make it: the cheapest producer our builders can put up over the horizon (`energy_make_price`); what
    /// a draw pays for energy never exceeds it (`cost`)
    pub e_make: f32,
    /// what a metal is worth now (1 = itself; more while our spending waits on metal)
    pub p_m: f32,
    /// the inputs of `p_m`, for the log: the share of the run's seconds metal binds over, the run's seconds, the seconds
    /// the next jobs reach to (energy's `span`), the share of those that bind, and the youngest consumer's value per metal
    pub m_why: (f32, f32, f32, f32, f32),
    /// the plan's price of metal (`p_m` as the plan set it), kept by a copy at face (`p_m: 1.0`): a value worked out at
    /// one price can be worked out at the other from the same walk (`constructor_value_now`'s spots)
    pub p_plan: f32,
    /// what a metal of our current spending turns into, at face value
    pub use_m: f32,
    /// metal/s we are committed to spend: builders on their jobs (job metal / busy seconds) and producing labs
    pub spend_m: f32,
    /// what surplus energy is worth (metal per energy): a converter's rate if we own one, else nothing
    pub e_floor: f32,
    /// the baseline forecast, the economy as it stands run to the horizon (`sim::State::run`), and at each second of
    /// it the energy/s and metal/s that would have let the jobs run faster where that input binds (`sim::Out::e_gap`,
    /// `m_gap`): the one count of shortage every price and every producer reads
    pub base: std::rc::Rc<super::sim::State>,
    pub gap_e: std::rc::Rc<Vec<f32>>,
    pub gap_m: std::rc::Rc<Vec<f32>>,
    /// the baseline forecast's energy store at each whole second (`sim::Out::e_path`): what a new job's draw is set
    /// against (`e_decide`, the side's one energy decision)
    pub e_path: std::rc::Rc<Vec<f32>>,
    /// the baseline forecast's energy/s thrown away (or burned into a full metal store) at each whole second
    /// (`sim::Out::e_spill`): what a new converter would turn into metal
    pub e_thrown: std::rc::Rc<Vec<f32>>,
    /// the baseline forecast's energy/s burned by the converters into metal kept, at each whole second (`sim::Out::e_conv`)
    pub e_conv: std::rc::Rc<Vec<f32>>,
    /// the builders whose kept plans the baseline forecast counts (`sim_state_planned`): a pick by one reads its energy
    /// without its own (`eco_for`), whether or not the plan is still kept when it picks
    pub planned: std::rc::Rc<Vec<i32>>,
    /// each builder's second its job under way is done in the baseline forecast (`sim::Out::done`), by id; a builder
    /// with none is free now. What an energy shortage is answered by starts there (`answer_by`)
    pub free_at: std::rc::Rc<BTreeMap<i32, f32>>,
    /// seconds the jobs under way run (the metal they still owe over what they draw, one at least): the energy the
    /// forecast throws away while they run is energy nothing of ours was going to draw
    pub run_now: f32,
    /// metal the baseline forecast throws away while our jobs under way run (the store full): metal spent from it costs
    /// nothing
    pub spill_m: f32,
    /// the metal nothing has a use for within the horizon: what the forecast's store holds at its end, every job under way
    /// and planned paid, and what it threw away on the way (`lab_picks`)
    pub left_m: f32,
    /// metal the baseline forecast throws away while the builders' planned jobs run, to the last of them done
    /// (`sim::Out::done`; the jobs under way at least): metal no planned job of ours spends. Past them the forecast holds
    /// no job and throws away everything (the tail `Eco::m_spare` read as spare: a converter at 1:14, sim self80-85)
    pub spill_m_plan: f32,
    /// metal/s our jobs leave unspent in the baseline forecast while the builders' plans run: what the store gains (or
    /// loses) up to the first chain's end and what it throws away on the way, over those seconds. `m_inc - spend_m` says
    /// it only for this moment, each walking builder's job drawing at full pace for good
    pub unspent_m: f32,
    /// the share of the metal our jobs leave that waits for energy (`Brain::eco`), 0 when energy can carry it
    pub held: f32,
    /// seconds of the forecast up to the first builder whose planned chain ends: past it the forecast holds that
    /// builder idle, so what it throws away then is the blind tail, not spare (`spill_m_plan` reads metal so)
    pub run_plan: f32,
    /// energy the baseline forecast keeps nothing of while our jobs under way run (`sim::Out::e_spill` over the run, a
    /// total like `spill_m`): thrown away, or turned into metal the store throws away - free to whatever would draw it.
    /// A total, not a rate: past the run the forecast holds no job, so its spill there says nothing (gate23 f=1, the rate
    /// spread over a lab's life: `eFree=30.0` with no job given, every value x12, the lab 20th in the opening)
    pub spill_e: f32,
    /// energy/s our standing units draw whatever is built (extractors 3 each, radar...): paid before anything else
    pub e_upkeep: f32,
    /// energy/s our builders and labs draw fully supplied (dem_e less the upkeep)
    pub e_build: f32,
    /// energy/s our builders still walking to their sites will draw once there (each at its build power x its job's
    /// energy per build second): spent ahead, as their metal is (`walking`). Left out, a builder given an Advanced
    /// Vehicle Plant read `eFree=374` and the next, one frame later, an Advanced Aircraft Plant on `eFree=417`: both
    /// began with the turrets on them, the energy store ran from 3,647 to 45 in 31 s (sim gateS f=17056-18031)
    pub e_walk: f32,
    /// metal/s we make with every upkeep paid: what stands makes, extractors at their spots' yield
    pub m_full: f32,
    /// of `m_full`, what is made only while its upkeep is paid (the extractors')
    pub m_upkept: f32,
}

/// one raider's way (`raid_tours`): its speed, the kinds it can be (def ids), and its stops as (where, the second it
/// leaves, its reach there, the line to the next)
pub(crate) type Tour = (f32, Vec<i32>, Vec<(Vec3, f32, f32, f32)>);

/// What a spot's yield `kept` and its extractor's cost `paid` come to when a raider is there `reach` seconds from now, the
/// builder in `tt` and the build takes `tb`: a raider there before the frame is done meets the frame, and only the share
/// `holds` of them stands, one that dies costing what went in by then. (yield, cost, share that stands.) `worth`: whether
/// the spot pays with its frame standing; at any price of metal the others are a loss already, so nothing is asked of
/// them. One reading for the builder that goes (`job_mex`) and the lab that would make another builder (`weigh_spot`):
/// v1a88 (Comet Catcher, 1v2) f=27814, the lab counted 73 open spots as jobs and bought a Construction Bot with 15
/// builders standing spare, each of which refused those spots at `frame=0.00 kept=0`
pub(super) fn frame_deal(kept: f32, paid: f32, value: f32, (reach, tt, tb): (f32, f32, f32), worth: bool, holds: impl FnOnce() -> f32) -> (f32, f32, f32) {
    if !worth || reach >= tt + tb {
        return (kept, paid, 1.0);
    }
    let done = ((reach - tt) / tb.max(f32::EPSILON)).clamp(0.0, 1.0);
    let w = holds();
    (kept * w, paid * w + value * done * (1.0 - w), w)
}

#[cfg(test)]
mod frame_tests {
    use super::frame_deal;

    // the raider is there 5 s after the builder, 10 s before the extractor stands, and nothing of ours holds the frame
    #[test]
    fn a_spot_whose_frame_a_raider_shoots_down_yields_nothing() {
        assert_eq!(frame_deal(400.0, 60.0, 60.0, (25.0, 20.0, 15.0), true, || 0.0), (0.0, 20.0, 0.0));
    }

    // the opposites: one that comes after the extractor stands takes nothing and asks nothing, and a frame we hold is whole
    #[test]
    fn a_spot_built_before_the_raider_comes_keeps_its_yield() {
        assert_eq!(frame_deal(400.0, 60.0, 60.0, (35.0, 20.0, 15.0), true, || unreachable!()), (400.0, 60.0, 1.0));
        assert_eq!(frame_deal(400.0, 60.0, 60.0, (f32::INFINITY, 20.0, 15.0), true, || unreachable!()), (400.0, 60.0, 1.0));
        assert_eq!(frame_deal(400.0, 60.0, 60.0, (25.0, 20.0, 15.0), true, || 1.0), (400.0, 60.0, 1.0));
    }
}

/// Whether what we own shows that a raider gone from sight did not go the way we reckoned (`foes_gone`): a stop of `legs`
/// is timed at when the raider has killed what stands there, so one whose time is past while the building stands was never
/// come to. Where it went instead is not known, and the raid from their base every spot is weighed against stays
/// (`raid_come`). `stood`: whether the building at a stop was there already when the raider was last seen; one begun since
/// says nothing. Left out, each raider was followed until it could have crossed the map: v1a88 (Comet Catcher, 1v2) lost no
/// building from 7:29 to 10:37, while Pawns and Blitzes out of sight were reckoned six to eight stops into our base, every
/// free extractor read `frame=0.00 kept=0`, and none was built from 7:27 to 12:46
fn tour_failed(legs: &[(Vec3, f32, f32, f32)], stood: impl Fn(Vec3) -> bool) -> bool {
    legs.iter().skip(1).any(|l| l.1 <= 0.0 && stood(l.0))
}

#[cfg(test)]
mod tour_tests {
    use super::tour_failed;
    use crate::game::Vec3;

    /// a stop of a tour: where, and when what stands there is dead
    fn stop(x: f32, t: f32) -> (Vec3, f32, f32, f32) {
        (Vec3 { x, y: 0.0, z: 0.0 }, t, 180.0, 300.0)
    }

    // seen 40 s ago, it would have shot the first building down 25 s ago: the building stands, so it went elsewhere
    #[test]
    fn a_building_that_stands_disproves_the_raider_said_to_have_killed_it() {
        assert!(tour_failed(&[stop(0.0, -40.0), stop(500.0, -25.0), stop(900.0, 5.0)], |_| true));
    }

    // the opposites: one still on its way or still shooting counts, and so does one whose stop was built after it left
    #[test]
    fn a_raider_still_on_its_way_counts() {
        assert!(!tour_failed(&[stop(0.0, -10.0), stop(500.0, 6.0), stop(900.0, 30.0)], |_| true));
        assert!(!tour_failed(&[stop(0.0, -40.0), stop(500.0, -25.0), stop(900.0, 5.0)], |at| at.x != 500.0));
    }
}

impl Eco {
    /// What a thing costs us now, in metal: its metal and its energy each at the price the forecast gives it. The engine
    /// trades neither for the other (a build step takes both or nothing, Recoil `CUnit::AddBuildPower`, Unit.cpp:2012);
    /// only a converter we own does. At a fixed exchange (`Def::value`, energy at the converter's rate) a Pawn's 900
    /// energy was 13 metal while energy bound at pE=0.34, the labs drew 250 energy/s for 20 metal/s, and a Solar's 155
    /// metal was paid in full from a store throwing 1000 metal away each 30 s (sim bind1 8:00)
    pub fn cost(&self, d: &Def) -> f32 {
        (d.cost_m - self.spill_m).max(0.0) * self.p_m + d.cost_e * self.p_e.min(self.e_make)
    }

    /// A job's value at the plan's price of metal, and at face (metal at 1), for `Pick::value` and `Pick::face`. The face
    /// is what the job's record tells the next price of metal (`o.vpm`, read as `cut_m`): a value at `p_m` told there
    /// feeds its own price. A Construction Turret picked at pM=12.25 for 98,132 made the next price 345 a metal, a Solar
    /// Collector then read 326,415 and a radar 113,627 (sim n16_0 f=5417, f=5957, f=7322)
    pub(super) fn valued(&self, worth: impl Fn(&Eco) -> f32) -> (f32, f32) {
        let v = worth(self);
        if self.p_m == 1.0 {
            return (v, v);
        }
        (v, worth(&Eco { p_m: 1.0, ..self.clone() }))
    }

    /// The energy a second left over `h` seconds once every job has what it wants, or what the forecast throws away when
    /// that is more: one term for what a lab makes (`lab_picks`) and whether it is eaten (`factories`)
    pub fn e_left(&self, h: f32) -> f32 {
        let h = h.max(f32::EPSILON);
        (self.e_inc + self.e_cur / h - self.dem_e).max(0.0).max(self.spill_e / h)
    }

    /// What the energy a thing draws while it stands costs over `secs`, in metal, at the price its building's energy has
    /// (`cost`). Left out, the Advanced Bot Lab made Erasers one after another, 25 standing and 2,261 energy a second of
    /// upkeep at 23:30, and the Vehicle Plant 7 Umbras in 70 s: the store emptied and every lab stood unpaid (sims vg6
    /// and vg2, the idle stops at 23:32 and 18:44)
    pub fn upkeep(&self, d: &Def, secs: f32) -> f32 {
        d.upkeep_e.max(0.0) * secs * self.p_e.min(self.e_make)
    }

    /// Energy/s still missing over the `left` seconds that begin `after` seconds from now (a producer's life once it is
    /// up), read off the baseline forecast: its mean energy gap there. The forecast plays the stores, the upkeep, the
    /// producers being built and the pace metal lets the jobs run, so one count holds every case the hand formulas it
    /// replaces each patched (rs038 stock, rs052 upkeep, rs118 producers coming, rs119 stock spent first, rs132 the
    /// pace metal sets; sim ord1 energy read short with metal at 0; gate15 9:14 read not short with energy at 0)
    pub fn e_gap_mean(&self, after: f32, left: f32) -> f32 {
        mean(&self.gap_e, after, left)
    }

    /// What a producer of `rate` energy/s fills of that gap over the same seconds: each second the lesser of its rate and
    /// the gap then, averaged. Taken as the lesser of its rate and the mean gap, a Solar built at 2:44 read 20 of 20
    /// useful over its whole life while the forecast had energy spilling for its first 300 s and 70-100 short only after,
    /// when the extractors under way raised what the labs could spend; the commander built 5 Solars from 1:23 to 3:45 with
    /// metal at 0 and the store at 1,600 of 1,600, 2-4 extractors at 3:00 against the 3 same-map winners' 6-8 (sim
    /// seed_od29_2 f=4939 `short=61.5`, the forecast's gap 0 to 300 s then 29-100; runs/replays.db Comet Catcher)
    pub fn e_gap_covered(&self, after: f32, left: f32, rate: f32) -> f32 {
        mean_capped(&self.gap_e, after, left, rate)
    }

    /// The baseline's energy gaps with `extra` drawing beside our spending: a lab we are about to build, at its metal
    /// and energy draw. The forecast is run again with it, so it draws only at the pace metal lets it (rs132: at full
    /// draw three Tidals went up before the first extractor, metal stalled)
    pub fn gap_e_with(&self, extra: super::sim::Flow, h: f32) -> Vec<f32> {
        let mut st = (*self.base).clone();
        st.flows.push(extra);
        st.run(h).e_gap
    }
}

/// The mean of a per-second path over `left` seconds from `after`, each second taken at most `cap` (what one producer
/// can fill of a gap); past its end, its last second goes on
pub fn mean_capped(path: &[f32], after: f32, left: f32, cap: f32) -> f32 {
    let Some(&last) = path.last() else { return 0.0 };
    let (a, n) = (after.max(0.0), left.max(0.0));
    if n <= 0.0 {
        return path.get(a as usize).copied().unwrap_or(last).min(cap);
    }
    let (i0, i1) = (a.floor() as usize, (a + n).ceil() as usize);
    let sum: f32 = (i0..i1).map(|i| {
        let s = i as f32;
        let w = (s + 1.0).min(a + n) - s.max(a);
        path.get(i).copied().unwrap_or(last).min(cap) * w.max(0.0)
    }).sum();
    sum / n
}

/// The metal a second our jobs leave over in the forecast's first `k` seconds (whole, one at least): what the store gains
/// from `now` and what it throws away on the way. The path holds the store at the end of each second (`sim::State::run`
/// pushes it after the step), so the store after `k` seconds is its entry `k - 1`. Read at `k`, a forecast of one second
/// counted our income twice: at 0:13 of v1a88's opening 8.6 a second were left of an income of 4.3, the Bot Lab read as
/// fed in full, an extractor's metal fell from the lab's price to 1 (v 40,305 at 0:00, 2,911 at 0:13) and the second
/// extractor went behind the lab: 2:37, the same-map winners' third by 1:00
fn unspent(path: &[f32], spill: &[f32], now: f32, k: f32) -> f32 {
    let end = path.get((k as usize).saturating_sub(1)).or(path.last()).copied().unwrap_or(now);
    (end - now) / k + mean(spill, 0.0, k)
}

#[cfg(test)]
mod unspent_tests {
    use super::unspent;

    // v1a88 at 0:13: 964 in store, 4.3 a second, no job drawing
    #[test]
    fn one_second_leaves_one_second_of_income() {
        let path: Vec<f32> = (1..=20).map(|t| 964.0 + 4.3 * t as f32).collect();
        for k in [1.0, 2.0, 10.0] {
            let u = unspent(&path, &[0.0; 20], 964.0, k);
            assert!((u - 4.3).abs() < 0.01, "{u} over {k} s");
        }
    }

    // the opposites: a full store's overflow is still all of it, and jobs that draw more than we make leave less than none
    #[test]
    fn a_full_store_and_a_draining_one_keep_their_sense() {
        assert!((unspent(&[1000.0; 20], &[4.3; 20], 1000.0, 1.0) - 4.3).abs() < 0.01);
        let path: Vec<f32> = (1..=20).map(|t| 500.0 - 6.0 * t as f32).collect();
        assert!((unspent(&path, &[0.0; 20], 500.0, 5.0) + 6.0).abs() < 0.01);
    }
}

/// The mean of a per-second path over `left` seconds from `after`; past its end, its last second goes on
pub fn mean(path: &[f32], after: f32, left: f32) -> f32 {
    let Some(&last) = path.last() else { return 0.0 };
    let (a, n) = (after.max(0.0), left.max(0.0));
    if n <= 0.0 {
        return path.get(a as usize).copied().unwrap_or(last);
    }
    let (i0, i1) = (a.floor() as usize, (a + n).ceil() as usize);
    let sum: f32 = (i0..i1).map(|i| {
        let s = i as f32;
        let w = (s + 1.0).min(a + n) - s.max(a);
        path.get(i).copied().unwrap_or(last) * w.max(0.0)
    }).sum();
    sum / n
}

/// What a builder's last full pick chose after the job it took: the rest of the best order, followed job by job while
/// nothing it rests on changed (owner, 2026-12-02: "idk why you have to requery ANYTHING more than once"; #125). A
/// player keeps a build order until something happens; weighed again at every free moment, the same search asked the
/// same walks again (rs275: `path waypoint@jobs` 434k of 849k questions at 31:00 answered as before)
/// A cut pick's order search, kept for its next attempt on the same jobs (`Brain::pick_order`): the walks found (rows
/// of `walk`/`to_at` filled up to `rows`, `known` the engine's), the order reached, and its cost once the search ended
pub struct PickOrder {
    pub bid: i32,
    pub key: Vec<(i32, u32, u32)>,
    pub own: Vec<f32>,
    pub walk: Vec<Vec<f32>>,
    pub to_at: Vec<Vec<Vec3>>,
    pub known: Vec<Vec<bool>>,
    pub order: Vec<usize>,
    pub rows: usize,
    pub held: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct Plan {
    /// the jobs still to do, in order: each at the site the search placed it from the job before, busy for the walk from
    /// there and its build, and whether no seen fighter could reach it before it was done when planned
    pub jobs: std::collections::VecDeque<(Pick, bool)>,
    /// the labs its economy run played to their finish: those under way when made, and the one its own job starts
    /// (`on_created`). A lab done that is not one of them brings constructors and fighters the plan was made without; one
    /// of them is the plan (self09: the second Bot Lab done at 6:46 threw five builders' plans away, 12196-13141, though
    /// it stood half built when each was made)
    pub labs_due: Vec<i32>,
    /// `Brain::wreck_gen` the wrecks were last weighed at, and the best wreck's value a second then (none: none paid)
    pub wreck_gen: u64,
    pub wreck_rate: Option<f32>,
    /// the economy's state (metal, energy) when made: `Brain::eco_class`
    pub eco: (u8, u8),
    pub frame: i32,
    /// the frame it was made, which never moves (`frame` waits while wrecks or a lab's help come first): the order the
    /// side's plans were committed in
    pub made: i32,
    /// the stores its order foresaw, metal and energy at each whole second from `frame` (sim::Out::m_path, e_path), and their sizes then (m_cap, e_cap): the
    /// plan is weighed again when the economy leaves the state it foresaw, not when it reaches one the plan's own jobs
    /// bring about (self06: an energy store crossing empty, as the jobs planned drew it, threw the plan away four
    /// times, 2-15 s of search each and another job each time). None: no forecast kept, the state when made is the test
    pub path: Option<std::rc::Rc<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>>,
    /// whether energy bound (`Eco::p_e` above its floor) when its jobs were priced: every job's value was weighed at
    /// that price, so the plan is weighed again when it turns. Its forecast foreseeing the store empty is no test of
    /// this: self102's commander kept a plan searched at frame 1 (`pE=0.017`, nothing drawing yet) of 3 Solars, the lab
    /// and 76 extractors, its store forecast empty and met, and ordered extractors through an energy stall from 2:00 to
    /// 4:50 (`banked=1098` at 5:00 where the same-map winners held 217, energy 124 where they made 220)
    pub e_binds: bool,
    /// whether metal bound (`Eco::p_m` above 1) when its jobs were priced: a plan priced on energy alone binding, which
    /// metal binds since and energy no longer, valued its energy jobs at a price gone and its extractors at none. Kept,
    /// v1a12's commander built three Solars at ~40 s each in a metal stall, metal at 0 and energy at 1,000-1,500, from
    /// 1:50 to 3:51 before its second extractor (plan f=2536 `pM=1.00 pE=0.560`, weighed again at f=6946 `pM=5.98
    /// pE=0.017`)
    pub m_binds: bool,
    /// the job given last, kept until its building stands done: a builder stopped on it (a safety retreat, a raid)
    /// comes back to its own frame before the job after it. Taken off at issue, each stop moved the plan on and left the
    /// frame to decay (vs102: 16 Mohos begun, 5 done; armack #635 `[ANV-SAFE] leave` f=48840 then `next as planned`
    /// f=48856 and f=48886, two Moho jobs gone in 2 s). Taken by another part before its frame was begun, it goes back
    /// to the plan's front there (`Brain::take`)
    pub issued: Option<(Pick, bool)>,
    /// made before their clock existed (`Brain::plan_lab` unset): weighed against the soonest the game allows their first
    /// fighter, which no player opens with. Its own lab then set their clock (they face the same choice), and the plan is
    /// weighed once more against it (vs110 f=1: `raid_at=62` from the floor, the Bot Lab 5th at 0:58 after one
    /// extractor; BARb's lab 0 at 1:00 in vs105-vs110, its first Grunt at our extractor at 2:02; the 3 same-map
    /// winners' plants at 1:09-1:21 after 2-3 extractors)
    pub blind: bool,
}

/// A job the commander weighed that carried a risk from foes out of our sight
#[derive(Debug, Clone, Copy)]
pub struct Trip {
    pub pos: Vec3,
    /// the seconds it takes, walk and work
    pub busy: f32,
    /// its value before the commander's risk is taken off
    pub worth: f32,
    /// the commander's risk in it (`com_risk_rel`)
    pub risk: f32,
}

/// What seeing a trip's site first is worth to the commander, whose death costs `stake`. Blind it goes and pays the risk, or
/// stays where the risk is more than the trip is worth. Seeing, it stays only where a foe is there (the chance the risk was
/// priced by: `risk / stake`), and goes free of it otherwise
pub(crate) fn seen_first(worth: f32, risk: f32, stake: f32) -> f32 {
    if worth <= 0.0 || risk <= 0.0 || stake <= 0.0 {
        return 0.0;
    }
    let there = (risk / stake).min(1.0);
    ((1.0 - there) * worth - (worth - risk).max(0.0)).max(0.0)
}

/// The trips `(gain, seconds)` one commander can make in `left` seconds, the best paid a second first: their gains together
pub(crate) fn trips_in(mut trips: Vec<(f32, f32)>, left: f32) -> f32 {
    let rate = |t: &(f32, f32)| t.0 / t.1.max(1.0 / FPS);
    trips.sort_by(|a, b| rate(b).total_cmp(&rate(a)));
    let (mut spent, mut sum) = (0.0, 0.0);
    for (gain, secs) in trips {
        spent += secs;
        if spent > left {
            break;
        }
        sum += gain;
    }
    sum
}

#[cfg(test)]
mod seen_first_tests {
    use super::*;

    // v1a90 f=4232 (2:21): the commander's two extractors carried `com_risk` 166 and 343 of a 12,953 stake from foes lost from
    // sight, no radar stood, and the radar was paid nothing for either
    #[test]
    fn a_radar_is_paid_for_the_foes_it_shows() {
        let (a, b) = (seen_first(1665.0, 166.0, 12953.0), seen_first(1605.0, 343.0, 12953.0));
        assert!(a > 100.0 && a < 166.0, "{a}");
        assert!(b > 250.0 && b < 343.0, "{b}");
        assert!((trips_in(vec![(a, 30.0), (b, 40.0)], 700.0) - a - b).abs() < 0.01);
        // a trip given up for its risk is opened again, for the part of the time nobody is there
        assert!((seen_first(1000.0, 3000.0, 12000.0) - 750.0).abs() < 0.01);
    }

    // The opposite cases: no risk, no worth or a foe surely there pays nothing, and one commander makes no more trips than
    // it has time for
    #[test]
    fn a_radar_that_shows_nothing_is_paid_nothing() {
        assert_eq!(seen_first(1000.0, 0.0, 12000.0), 0.0);
        assert_eq!(seen_first(-50.0, 300.0, 12000.0), 0.0);
        assert_eq!(seen_first(1000.0, 12000.0, 12000.0), 0.0);
        assert_eq!(trips_in(vec![(300.0, 40.0), (300.0, 40.0)], 50.0), 300.0);
        assert_eq!(trips_in(vec![(300.0, 40.0)], 0.0), 0.0);
    }
}

#[derive(Debug, Clone)]
pub struct Pick {
    pub def: i32,
    pub pos: Vec3,
    pub value: f32,
    /// the value with metal and energy at face (1 and the converter's rate): what the job's metal turns into by itself
    pub face: f32,
    pub busy: f32,
    pub what: &'static str,
    /// the inputs of the value, for the log
    pub note: String,
    /// seconds from now before which the job holds nothing: a tower guards from when a raid can first reach its
    /// site, and standing earlier buys nothing more (0: from when it stands)
    pub from: f32,
    /// the tower an extractor was valued with (`job_mex`'s pair): its def, its build seconds, what it adds to the
    /// extractor's value and the share the spot holds with it. The builder's next job (`pair_job`)
    pub pair: Option<(i32, f32, f32, f32)>,
    /// what their raids and towers take off `value`: what a foe seen on the way is weighed by (`Brain::foe_undoes`)
    pub risk: f32,
}

/// A draw set against the forecast's energy (`Brain::e_decide`): it begins `from` seconds ahead in the place of one of
/// `freed` a second, takes `total` over `secs`, and makes `make` a second from then on
#[derive(Clone, Copy, Debug)]
pub(crate) struct EDraw {
    from: f32,
    freed: f32,
    secs: f32,
    total: f32,
    make: f32,
}

/// The first second within `window` at which the store can't pay `draw`, and by how much: the forecast's store (`path`,
/// held at `sto`) and what the draw has changed in it so far, kept as a balance second by second. What the forecast throws
/// away (`thrown`) or converts (`conv`) pays the draw of that second and is kept only as far as the store has room;
/// `answered(t)` is what the forecast leaves unpaid by then, taken off (`Eco::gap_e`, so below 0 where the forecast itself
/// is short), asked once a second in order.
/// The balance is capped, never what came in: the freed energy was summed, held at the store's size, and only then the
/// whole draw taken off, so a unit dearer than the store read unpaid on an income that covered it. A Construction Vehicle
/// (1,950 energy over 17 s, 99 a second freed for it, 1,300 of store) was 3-31 short three times with 420-1,300 forecast in
/// store, three Blitzes worth half of it were made, and the second one came at 2:36 (sims xg1, xh1 f=3420-3870)
/// Every draw in `draws` is set against it together: those the round admitted already (`Brain::e_decide`) and the new one
fn e_short(path: &[f32], thrown: &[f32], conv: &[f32], sto: f32, window: f32, draws: &[&EDraw], answered: impl FnMut(usize) -> f32) -> Option<(usize, f32)> {
    let mut out = None;
    e_balance(path, thrown, conv, sto, window, draws, answered, |t, left| {
        if left < 0.0 {
            out = Some((t, -left));
        }
        out.is_none()
    });
    out
}

/// The lowest the balance of `e_short` stands within `window`, below 0 where the store can't pay: how deep a shortage the
/// draws make, so two sets of draws are set against each other (`Brain::e_decide`, a producer weighed)
fn e_low(path: &[f32], thrown: &[f32], conv: &[f32], sto: f32, window: f32, draws: &[&EDraw], answered: impl FnMut(usize) -> f32) -> f32 {
    let mut low = f32::INFINITY;
    e_balance(path, thrown, conv, sto, window, draws, answered, |_, left| {
        low = low.min(left);
        true
    });
    low
}

/// The balance of `e_short` second by second within `window`, each given to `each` (second, balance) until it answers false
#[allow(clippy::too_many_arguments)]
fn e_balance(path: &[f32], thrown: &[f32], conv: &[f32], sto: f32, window: f32, draws: &[&EDraw], mut answered: impl FnMut(usize) -> f32, mut each: impl FnMut(usize, f32) -> bool) {
    let mut drawn = vec![0.0f32; draws.len()];
    let mut change = 0.0f32;
    for (t, e) in path.iter().enumerate() {
        if t as f32 > window {
            break;
        }
        change += thrown.get(t).copied().unwrap_or(0.0) + conv.get(t).copied().unwrap_or(0.0);
        for (draw, drawn) in draws.iter().zip(drawn.iter_mut()) {
            let on = t as f32 - draw.from;
            if on >= 0.0 {
                let rate = draw.total / draw.secs.max(f32::EPSILON);
                let takes = if on < draw.secs { rate.min(draw.total - *drawn) } else { -draw.make };
                *drawn += takes.max(0.0);
                change += draw.freed - takes;
            }
        }
        change = change.min((sto - e).max(0.0));
        let left = e + change + answered(t);
        if !each(t, left) {
            return;
        }
    }
}

/// The job an assisting builder helps: its def, the frame's key (none for a lab's unit), where, and the helped unit's def
type Helped<'a> = (&'a Def, Option<(i32, i32, i32)>, Vec3, &'a Def);

impl Brain {
    /// The energy a second building `d` gives from the second it stands, less what it draws from then on: its own make
    /// (`energy_rate`), and for a Construction Turret the share of a lab's units it builds, as the forecast counts it
    /// (`Flow::then_e`). It guards a lab of ours in its reach (`on_finished`); where it goes is not known yet when its
    /// energy is asked, so the standing lab that asks least of it is taken. Asked at its make alone, a turret was checked
    /// as drawing nothing once up: ordered at 6:26 on a forecast empty 2 s ahead, it drew 135 energy a second from then on
    /// and the store went 1,765 -> 0 by 6:48 (sim cal3_3 f=11598-12240, the stall stop gate)
    pub(crate) fn e_stands(&self, g: &Game, d: &Def) -> f32 {
        let turret = d.builder && !d.mobile && !d.factory && d.build_speed > 0.0;
        let guards = self
            .world
            .own
            .values()
            .filter(|q| turret && q.done)
            .filter_map(|q| self.def(q.def).filter(|l| l.factory && l.build_speed > 0.0))
            .map(|l| self.lab_draw(l).1 * d.build_speed / l.build_speed)
            .min_by(f32::total_cmp)
            .unwrap_or(0.0);
        energy_rate(d, g) - guards
    }

    /// The draw of a lab producing: its build power x the mean cost per build-second of the mobile units it makes.
    pub fn lab_draw(&self, lab: &Def) -> (f32, f32) {
        let prods: Vec<&Def> = lab
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| d.mobile && d.build_time > 0.0)
            .collect();
        if prods.is_empty() {
            return (0.0, 0.0);
        }
        let n = prods.len() as f32;
        let m = prods.iter().map(|d| d.cost_m / d.build_time).sum::<f32>() / n;
        let e = prods.iter().map(|d| d.cost_e / d.build_time).sum::<f32>() / n;
        (lab.build_speed * m, lab.build_speed * e)
    }

    /// The economy as this frame reads it (`eco_read`), read once a frame and kept for every asker in it
    pub fn eco(&self, g: &Game) -> Eco {
        if let Some((f, e)) = self.eco_at.borrow().as_ref().filter(|x| x.0 == g.frame) {
            let _ = f;
            return e.clone();
        }
        let e = self.eco_read(g);
        *self.eco_at.borrow_mut() = Some((g.frame, e.clone()));
        e
    }

    /// The frame's economy as builder `bid`'s own pick reads its energy: the store's path and what it throws away without
    /// the jobs `bid`'s kept plan holds, the ones this pick chooses again (the order search's base leaves them out too,
    /// `sim_state_planned`). Read with them, a job of the plan was weighed against a path already drawing for it: the
    /// commander's radar, the plan's next job at 2:00, waited on 87 energy short at 2 s, the path at 0 by 2:10 with the
    /// converter and the radar itself in it, while the store never fell below 1,047; the plan was dropped for a Solar and
    /// the radar came at 3:29 (sim es12 f=3601 `waits: armrad@2s:87`, `path=573,0,154`; sim_check 2:05 e_sim 617 against
    /// 1,088; the noradar stop gate). Run again only for a builder whose plan the forecast counted, once a frame each:
    /// the plan is often dropped as stale just before the pick, after the frame's forecast was read with it (es13 f=3601)
    pub fn eco_for(&self, g: &Game, eco: &Eco, bid: i32) -> Eco {
        // - and a mobile one helping a lab: its draw on the lab's next units ends with its own job
        // (`sim_state_planned_ix_by`). A turret has no job of its own to go to, and is not run again for it
        let helps = self
            .world
            .own
            .get(&bid)
            .is_some_and(|o| matches!(o.job, Job::Assist(_)) && self.def(o.def).is_some_and(|d| d.speed > 0.0));
        if !eco.planned.contains(&bid) && !helps {
            return eco.clone();
        }
        let mut kept = self.eco_own.borrow_mut();
        kept.retain(|k| k.0 == g.frame);
        let (path, thrown, conv, gap) = match kept.iter().find(|k| k.1 == bid) {
            Some(k) => (k.2.clone(), k.3.clone(), k.4.clone(), k.5.clone()),
            None => {
                // with its gaps: the thrown and converted energy are recorded only then (`State::gaps`), and run without,
                // every builder holding a plan read none thrown
                let mut st = self.sim_state_planned(g, eco, Some(bid));
                st.gaps = true;
                let out = st.run(self.horizon(g));
                let v = (
                    std::rc::Rc::new(out.e_path),
                    std::rc::Rc::new(out.e_spill),
                    std::rc::Rc::new(out.e_conv),
                    std::rc::Rc::new(out.e_gap),
                );
                kept.push((g.frame, bid, v.0.clone(), v.1.clone(), v.2.clone(), v.3.clone()));
                v
            }
        };
        let mut e = eco.clone();
        e.e_path = path;
        e.e_thrown = thrown;
        e.e_conv = conv;
        e.gap_e = gap;
        e
    }

    /// Reads the economy from the engine and our units: income, stores, what our builders and labs draw (the engine's
    /// measured draw and the builders still walking to their sites), and the baseline forecast with the prices it
    /// gives metal and energy
    fn eco_read(&self, g: &Game) -> Eco {
        let mut dem_m = 0.0;
        let mut dem_e = 0.0;
        // what our metal goes to: the engine's measured draw (below), and the builders still walking to their sites at
        // the rate each job was priced at. Summed from every job's price, walks and shared sites included, it read
        // `spend=57.8` on an income of 45.6 with the store overflowing 9:00-11:00 (rs104: banked=2347/2350, a lab at
        // v=-1920 on `free=0.0`, 16 builders mostly walking 162-170 s to far extractors) - metal thrown away as spent
        let mut walking = 0.0;
        let mut e_walk = 0.0;
        // what the metal our consumers draw turns into, weighted by their draw
        let (mut worth, mut drawn) = (0.0, 0.0);
        // the youngest consumer drawing (made at, its value per metal): the job a shortage stops first, as the engine steps
        // its builders oldest first, each a whole step or none (sim.rs `Flow::rank`)
        let mut youngest: Option<(i32, f32)> = None;
        let mut young = |born: i32, vpm: f32| {
            if youngest.is_none_or(|y| born >= y.0) {
                youngest = Some((born, vpm));
            }
        };
        // the metal the jobs under way still owe: what our spending can draw from the store before it ends
        let mut owed = 0.0;
        for o in self.world.own.values().filter(|o| o.done) {
            let Some(d) = self.def(o.def) else { continue };
            if d.factory {
                // a producing lab draws its build power x the cost per build-second of the unit it makes now - only while its
                // queue holds an order (Recoil CFactory, as `sim_state`): the last unit ordered is kept after the queue
                // empties, and empty labs read as drawing put `spend=226.6` on an income of 197.9 with the metal store full
                // (self51 f=50072: `free=0.6` for every turret, Light Lasers built instead on metal read free)
                if let Some((u, vpm)) = self.lab_queued(g, o.id)
                    .then(|| self.fac_order.get(&o.id))
                    .flatten()
                    .and_then(|&(_, u, v)| self.def(u).map(|u| (u, v)))
                    .filter(|p| p.0.build_time > 0.0)
                {
                    let (m, e) = (
                        d.build_speed * u.cost_m / u.build_time,
                        d.build_speed * u.cost_e / u.build_time,
                    );
                    dem_m += m;
                    dem_e += e;
                    worth += m * vpm;
                    drawn += m;
                    young(o.born, vpm);
                    owed += u.cost_m;
                }
            } else if let Job::Assist(t) = o.job {
                // an assisting builder draws its own build power at the rate of the job it helps - a lab's unit, a
                // building under way - once within reach of it. Left out, the jobs read 7.9 m/s against an engine pull of
                // 40-75 with the store empty 13:20-14:15, and a third Bot Lab was begun on `free=3.4` (rs226 f=25605; the
                // pull, read at one frame, had dropped to 9.6 as a burst refilled the store for an instant)
                let Some(h) = self.world.own.get(&t) else {
                    continue;
                };
                let Some(hd) = self.def(h.def) else { continue };
                let job = if hd.factory {
                    // (a lab with an empty queue makes nothing, and its helpers draw nothing)
                    self.lab_queued(g, t)
                        .then(|| self.fac_order.get(&t))
                        .flatten()
                        .and_then(|&(_, u, _)| self.def(u))
                } else if let Job::Build { def, .. } = h.job {
                    self.def(def)
                } else if !h.done {
                    Some(hd)
                } else {
                    None
                };
                if let Some(b) = job.filter(|b| b.build_time > 0.0) {
                    if o.pos.d2(&h.pos)
                        <= d.build_distance + (hd.xsize.max(hd.zsize) * 8) as f32 / 2.0
                    {
                        let m = d.build_speed * b.cost_m / b.build_time;
                        dem_m += m;
                        dem_e += d.build_speed * b.cost_e / b.build_time;
                        worth += m * o.vpm;
                        drawn += m;
                        young(o.born, o.vpm);
                    }
                }
            } else if let Some((e, _, p, reach)) = self.raise_draw(g, o.id) {
                // a raise draws the unit's energy x the factor over its seconds, once the raiser is within reach (Recoil
                // `CBuilder::UpdateResurrect`: each step `UseEnergy`, whole or none); no metal. Left out, 30 Lazarus raising
                // drew the store to 0 from 12:00 on while energy read cheap (sim rez03)
                if o.pos.d2(&p) <= reach {
                    dem_e += e;
                }
            } else if let Job::Build { def, pos } = o.job {
                // a builder draws only once it is at the site - within its build distance of the footprint's edge
                // (footprints are in 8-elmo squares); on the way it draws nothing. Counted from the order, the demand
                // ran 44 m/s against 32 drawn with the store full 7:00-10:00, which read metal as binding and energy as
                // never short while the lab had no free energy (rs055: banked=1875/1900, short=0.0, eFree=0.0)
                let at = |b: &Def| {
                    o.pos.d2(&pos) <= d.build_distance + (b.xsize.max(b.zsize) * 8) as f32 / 2.0
                };
                // on the way, it will draw: what it owes once there counts as spent ahead (at the site, the engine's
                // measure below has it)
                if let Some(b) = self.def(def).filter(|b| !at(b)) {
                    walking += o.spend;
                    if b.build_time > 0.0 {
                        e_walk += d.build_speed * b.cost_e / b.build_time;
                    }
                }
                if let Some(b) = self.def(def).filter(|b| b.build_time > 0.0 && at(b)) {
                    let m = d.build_speed * b.cost_m / b.build_time;
                    dem_m += m;
                    dem_e += d.build_speed * b.cost_e / b.build_time;
                    worth += m * o.vpm;
                    drawn += m;
                    young(o.born, o.vpm);
                    // the job's cost less what it has drawn since it began (spend = cost / busy seconds)
                    owed += (b.cost_m - o.spend * (g.frame - o.job_frame) as f32 / FPS).max(0.0);
                }
            }
        }
        // what the engine says everything draws (unit upkeep, a lab between our orders, any build we did not order)
        // is demand too: our own sum missed it (rs040: pE=0.000 dem=4.9/81.8 with the energy store empty 3:00-6:00)
        // While the store holds stock what is drawn is what is used; only an empty store (less than a frame of the
        // pull) leaves demand unmet, and then the pull is the demand (rs042: a pull of 54.9 on an income of 50 with the
        // store full for minutes read as no free energy, and the lab was never built)
        // "Empty" is for as long as our jobs under way still run (owed over our metal draw): a store that can't cover
        // the pull beyond income that long will run dry while they run (rs044: e=179/2500 with the pull above income,
        // read as stock; pE=0 and six builders started labs inside 90 frames). A burst shorter than the stock is not a
        // shortage (rs042).
        let run = if dem_m > 0.0 { owed / dem_m } else { 0.0 };
        let drawn_of = |r| {
            if g.current(r) <= (g.pull(r) - g.income(r)).max(0.0) * run + g.pull(r) / FPS {
                g.pull(r)
            } else {
                g.usage(r)
            }
        };
        // what stands draws (upkeep, read from the defs: extractors 3/s each) and makes with that upkeep paid; a converter's
        // draw is its own choice (it switches off short), so it is not upkeep
        let (mut e_upkeep, mut m_full, mut m_upkept) = (0.0, 0.0, 0.0);
        for o in self.world.own.values().filter(|o| o.done) {
            let Some(d) = self.def(o.def) else { continue };
            // the engine gives a producer's output as negative upkeep (a solar -20): that is income, not draw (rs053:
            // upkeep=-62.0)
            if d.param("energyconv_capacity").is_none() {
                e_upkeep += d.upkeep_e.max(0.0);
            }
            e_upkeep += cloak_draw(d, o);
            m_full += d.make_m;
            if d.extracts > 0.0 {
                let x = self
                    .spots
                    .iter()
                    .map(|s| (s.pos.d2(&o.pos), s.metal))
                    .min_by(|x, y| x.0.total_cmp(&y.0))
                    .map_or(0.0, |x| x.1)
                    * d.extracts;
                m_full += x;
                if d.upkeep_e > 0.0 {
                    m_upkept += x;
                }
            }
        }
        // our guns firing draw beside the upkeep, at each one's cost over its reload, for as long as the fight holds them
        // (`firing`): the forecast had no term for them, and the store it held at 2,850 ran dry in 15 s of a tower fight
        // (sim edbg1 15:00-15:15, 1,048 energy in Beamer and LLT shots 15:21-15:30). A shooter past a reload and an update
        // with no hit has stopped; what the engine measures drawn holds the shots too, so they come off the build draw
        // below with the upkeep
        let e_shots: f32 = self
            .firing
            .iter()
            .filter(|(u, x)| self.world.own.contains_key(u) && g.frame - x.0 <= x.2 + SLOW)
            .map(|(_, x)| x.1)
            .sum();
        e_upkeep += e_shots;
        // what our building draws in energy: our own sum, or what the engine measures drawn less the upkeep and our
        // converters' share when that is more - our sum misses builders between our orders and assisting labs (rs105:
        // the pull 477/s on an income of 387 at 10:00 read `short=12.0`; energy stalled at 1, 5, 7, 8 and 10 min)
        let conv_e: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .filter_map(|d| {
                d.param("energyconv_capacity")
                    .and_then(|v| v.parse::<f32>().ok())
            })
            .sum();
        // - but converters run on stock only (BAR's converters switch off as the store falls below their level): with the
        // store empty they draw nothing, and taking their capacity off the pull then read a stall as no shortage (rs106:
        // `short=0.0` on every wind 10:00-15:00 with the energy store at 0 and eight converters standing)
        let dry = g.current(g.res_e)
            <= (g.pull(g.res_e) - g.income(g.res_e)).max(0.0) * run + g.pull(g.res_e) / FPS;
        let conv_e = if dry { 0.0 } else { conv_e };
        let e_build = dem_e.max(drawn_of(g.res_e) - e_upkeep - conv_e);
        let (dem_m, dem_e) = (
            dem_m.max(drawn_of(g.res_m)),
            (dem_e + e_upkeep).max(drawn_of(g.res_e)),
        );
        // spent: what is drawn now (the pull while the store runs dry, else the use) and what walking builders will draw
        // - and never less than what our jobs at their sites want (`dem_m`): a short store slows them all, and what they
        // draw then is the income, not what is left over. Read as drawn, the shortfall was free metal for one more lab
        // (rs207 f=10515: `dem=12.0 mInc=7.2 spend=6.2`, the store at 2/1250, `free=1.8` - a third Bot Lab begun at 5:52
        // with two standing and every job slowed)
        let spend_m = drawn_of(g.res_m).max(dem_m) + walking;
        // the engine's measure once it has one: its team update writes it every `TEAM_UPDATE` frames, none before the
        // first (the engine answered 0 at f=1, chk208), and read as 0 the commander's 30 energy a second counted for
        // nothing: the store's 1000 over the horizon was all the energy free (`eFree=0.6`) and the Vehicle Plant went up
        // first with no Solar and no extractor before it, 2.0 metal a second to 3:00 (sim m2v1g). Before it, the facts, as
        // the forecast's start reads them (`sim_state`)
        let e_inc = if g.frame > crate::game::TEAM_UPDATE {
            g.income(g.res_e)
        } else {
            self.world.own.values().filter(|o| o.done).filter_map(|o| self.def(o.def)).map(|d| energy_rate(d, g)).sum()
        };
        // surplus energy is metal only through a converter we own; without one it overflows the store
        // - or one we can put up: a builder of ours that has a converter among its options makes surplus metal of it at
        // the converter's rate once it stands, and that is what a player builds energy for where metal spots are few
        // (Hooked: 6 spots, ~18 metal/s at most; BARb reached 34.3 at 15:00 in rs113 on energy 558 while ours sat at
        // 117-124 from 2:00 to 15:00, `energy:armsolar ... short=0.0` and no converter, as neither was worth building
        // before the other stood)
        let converts = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .any(|d| {
                d.param("energyconv_capacity").is_some()
                    || (d.builder
                        && d.options
                            .iter()
                            .filter_map(|&i| self.def(i))
                            .any(|c| c.param("energyconv_capacity").is_some()))
            });
        let floor = if converts {
            1.0 / self.defs.e_per_m
        } else {
            0.0
        };
        let (m_inc, m_cur) = (self.metal_flow(g, g.income(g.res_m)), g.current(g.res_m));
        // what a metal of our spending turns into: the jobs' own values over their costs (never below itself - a job
        // worth less than its metal is not taken)
        let use_m = if drawn > 0.0 {
            (worth / drawn).max(1.0)
        } else {
            1.0
        };
        // the energy our extractors fail to make metal for want of their upkeep
        let lost_m = (m_full - m_inc).max(0.0);
        let mut eco = Eco {
            m_inc, e_inc, m_cur, e_cur: g.current(g.res_e),
            m_sto: g.storage(g.res_m), e_sto: g.storage(g.res_e), dem_m, dem_e, p_e: floor, p_e_bind: floor, p_m: 1.0, p_plan: 1.0, use_m, spend_m,
            e_floor: floor, e_upkeep, e_build: (dem_e - e_upkeep).max(e_build), e_walk, m_full, m_upkept,
            ..Default::default()
        };
        // which input holds our spending back, and by how much, is one count: the economy as it stands played forward
        // by the engine's rules (sim.rs), each second's gap recorded for the input that binds. Every price and every
        // shortage below and in the picks reads it. Seven hand formulas each guessed it from today's flows (e_cover,
        // m_cover, `fed`, e_short's run and coming terms) and each got a case wrong: pE=2.14 with metal at 0 and energy
        // full (sim ord1 1:35), pE=0.017 with both stores empty (gate15 9:14)
        eco.e_make = self.energy_make_price(g, self.horizon(g)).max(floor);
        let (mut base, ix) = self.sim_state_planned_ix(g, &eco, None);
        eco.planned = std::rc::Rc::new(self.plans.iter().filter(|p| !p.1.jobs.is_empty()).map(|p| *p.0).collect());
        base.gaps = true;
        let out = base.run(self.horizon(g));
        eco.free_at = std::rc::Rc::new(ix.iter().filter_map(|(&b, &i)| out.done.get(i).map(|&t| (b, t))).collect());
        // the planned producers are counted in the price as in the gaps: read without them, every Solar of an 80-job
        // opening plan was weighed against an economy with none, energy short over the whole plan, and the commander
        // built Solars before its second extractor (1:00: 24 metal thrown away, the store empty at 2:50: sim gate)
        let out_e = &out;
        // the jobs under way run for `run` seconds: an input is worth its use while it binds over that time. Metal
        // binding: worth what our spending makes of it (rs043: metal that only piles up is stock, worth itself); energy
        // binding: each energy lets dem_m/dem_e metal be spent, and lets the extractors make theirs (rs052); otherwise
        // energy is worth what a converter makes of it (the price of an input that does not bind is its floor)
        let now = run.max(1.0);
        // Metal short costs what the shortage stops: the youngest consumer's job (the engine's order, above), not the mean
        // worth of every job under way, and only for the share of the run's seconds that are short (as energy below).
        // Priced at the mean whenever any second was short, one cheap job read at 240x its metal priced every metal at it:
        // pM 1.00 -> 89.18 in 13 frames, a Solar `v=-1737633`, the Advanced Bot Lab idle with 1,784 metal banked
        // (`armack=0.000 power=0`) and labs eaten (vs100 f=41013-41565, `useM=135-241` at 22:00-23:05)
        let cut_m = youngest.map_or(1.0, |y| y.1.max(1.0));
        let m_secs = now.ceil() as usize;
        let m_binds = (0..m_secs)
            .filter(|&i| out.m_gap.get(i).or(out.m_gap.last()).copied().unwrap_or(0.0) > 0.0)
            .count() as f32
            / m_secs.max(1) as f32;
        eco.p_m = 1.0 + (cut_m - 1.0) * m_binds;
        eco.p_plan = eco.p_m;
        let m_raw = youngest.map_or(0.0, |y| y.1);
        // energy binds only by what it lacks beyond what the run keeps nothing of: what the converters burn above their
        // level stays in the store for a new draw, and so does what the store throws away, to cover a later gap.
        // Priced by any gap at all, energy read pE=0.99 with 1654 e/s burned into a full metal store; a Construction
        // Turret's energy then cost more than a lab, and 14 Bot Labs stood at 29:00 (self46 f=45541 `pE=0.992
        // eFree=1654.6 lab:corlab v=38 alt=2553`)
        // A new draw takes from each second of the run: free in a second the store throws energy away, at the full price
        // in a second energy binds. So the price is the full one over the share of the run's seconds that bind, each
        // second set against its own spill - not the run's mean gap against its mean spill, where energy thrown away
        // later cancelled a shortage now that the store cannot carry back (gate23 9:22: the store at 0/1800 read
        // `pE=0.017`, a Solar `v=-57` against extractors at +400; 12 of its 20 extractor orders came with the store
        // under 5%)
        // Over the seconds the jobs under way and each builder's next one take, not only those under way: the next job
        // is given as the current one ends, and the shortage it brings is one a producer begun now covers (sim gate
        // f=16306: the store at 1,406 over the 20 s run, empty from 45 s on as the next extractors drew 83 energy/s each;
        // `pE=0.017` and every Solar at v=-3 to 44, the stall at 9:49). Not the plans' whole span: over an 80-job opening
        // plan energy binds nearly throughout, each Solar read 3,000 against 416, and the commander's replan at 0:11 put
        // seven before its lab (sim gate: 1:00 24 metal thrown away, the store empty at 2:50)
        let next = |i: usize| match base.after.get(i).copied().flatten() {
            None => true,
            Some((j, _)) => base.after.get(j).copied().flatten().is_none(),
        };
        let span = out_e
            .done
            .iter()
            .enumerate()
            .filter(|&(i, t)| t.is_finite() && next(i))
            .map(|(_, &t)| t)
            .fold(now, f32::max);
        let secs = span.ceil() as usize;
        let last = |p: &[f32]| p.last().copied().unwrap_or(0.0);
        // (logged only: metal's binding share over the same seconds, to measure whether the next jobs' shortage is missed)
        let m_next = (0..secs).filter(|&i| out.m_gap.get(i).copied().unwrap_or(last(&out.m_gap)) > 0.0).count() as f32
            / secs.max(1) as f32;
        eco.m_why = (m_binds, now, span, m_next, m_raw);
        let binds = (0..secs)
            .filter(|&i| {
                out_e.e_gap.get(i).copied().unwrap_or(last(&out_e.e_gap))
                    > out_e.e_spill.get(i).copied().unwrap_or(last(&out_e.e_spill))
            })
            .count() as f32
            / secs.max(1) as f32;
        // and it binds on what never got into the forecast: a job the energy can't pay for is refused before it is begun
        // (`e_decide`), so its draw shows in no gap. What shows is the metal left when the jobs and the next ones are
        // done: spent on the mix our builders' plans and labs hold, at the pace they spend it, it takes energy, and the
        // share of it that the energy left then and the energy made meanwhile can't carry waits for energy. Read from the
        // gaps alone, energy stood at its floor, `pE=0.017`, from 2:50 to 4:30 with every turret, tower and Advanced
        // Solar refused for energy, builders on extractors (v=207-434) before Solars (v=150-159), and the metal store
        // went from 247 to 1,743 of 1,750 (sim cal5_4, the spill stop at 5:00; 12 of the 16 games cal6_1-16 threw metal
        // away; the three same-map winners held 39-510 metal 3:00-7:00)
        // - the plans' mix, not the job in hand's, and with what comes in over the time the spending takes: at 0:10 the
        // commander's extractor (10 energy a metal) stood for the whole 1,000 metal we start with, `pE=0.091`, while one
        // builder's power was what held it and the plan's Solars take no energy; a Solar and a radar went before the
        // second extractor and energy ran out at 2:30 in 9 of 16 games (sim cal7_1-16, f=301-2056)
        let at_end = |p: &[f32]| p.get(secs).copied().unwrap_or(last(p));
        let m_over = at_end(&out.m_path) + mean(&out.m_spill, 0.0, span) * span;
        let e_over = at_end(&out_e.e_path) + mean(&out_e.e_spill, 0.0, span) * span;
        let (mut mix_m, mut mix_e, mut mix_s, mut at_once) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for (i, f) in base.flows.iter().enumerate() {
            // a lab draws all along: for the span, like the jobs it runs beside
            let t = if f.left.is_finite() { f.left } else { (span - f.start).max(0.0) };
            mix_m += f.m * t;
            mix_e += f.e * t;
            // and the walk to it: no metal is spent on the way
            mix_s += t + base.after.get(i).copied().flatten().map_or(f.start, |x| x.1);
            if base.after.get(i).copied().flatten().is_none() {
                at_once += 1.0;
            }
        }
        // - and what our builders were refused for energy: a job the store can't pay for is turned away before any plan
        // holds it (`jobs_of`), so it is in no flow, and the more of it there is the less the plans' mix shows. Every
        // job turned away, the plans held no draw at all: energy read at its floor (pE=0.028) with the store at 12 of
        // 2,000 and every builder's every job `waits ... @0s`, so a Solar did not pay either and the Construction
        // Vehicle #1105 stood idle (memory gm1 f=12978, the idle stop at 7:13). Each such builder's next demand over the
        // span, as each builder's next job is counted (`span`)
        {
            let mut r = self.e_refused.borrow_mut();
            r.retain(|u, _| self.world.own.contains_key(u));
            for &(m, e) in r.values() {
                mix_m += m * span;
                mix_e += e * span;
                mix_s += span;
                at_once += 1.0;
            }
        }
        // what is made a second once the jobs and the next ones stand, net of the upkeep
        let e_then = base.e_make - base.e_upkeep
            + base.flows.iter().zip(&out.done).filter(|(_, &t)| t <= span).map(|(f, _)| f.gives_e).sum::<f32>();
        let held = if m_over > 0.0 && mix_m > 0.0 && mix_e > 0.0 {
            let pay = m_over * mix_s / (at_once.max(1.0) * mix_m);
            (1.0 - (e_over + e_then.max(0.0) * pay) * mix_m / (mix_e * m_over)).max(0.0)
        } else {
            0.0
        };
        eco.held = held;
        let binds = binds.max(held);
        if dem_e > 0.0 && binds > 0.0 {
            // What a draw pays for energy (`Eco::cost`) is never above what energy costs to make: a producer our builders
            // can put up pays its metal back in energy over the horizon, so energy dearer than that is bought by building
            // one, not by giving up what it draws. Read from the jobs' worth per metal alone (use_m 30-60, the stakes they move), energy cost up to
            // 2.4 metal and a Rocketeer read 2554 for its 137, so every lab stood idle beside full stores (sim self65
            // 6:00-30:00: 123 idle reads, 152 units in 30 min from 12 labs; dbg2 f=20250 `binds=0.67 use_m=32.61`
            // with the energy store at 2371/2400)
            // The producer itself is still worth energy's full price: building it is what brings the price down (capped
            // for both, a Solar read worth exactly its cost and team 0 of sim self66 stopped at 111 e/s from 6:00)
            // (each energy short stops the youngest job too: what it lets run is worth that job's metal, `cut_m`)
            eco.p_e = ((dem_m * cut_m + lost_m) / dem_e * binds).max(floor);
        }
        // the same price in a second energy binds, its share of the seconds left out: a producer's energy that fills a
        // gap is counted only for the gap's seconds already (`e_gap_mean`). Taken at `p_e` as well, a stall 10-15 s ahead
        // was priced twice by its share of the span: `pE=0.017` (the converter's floor) with `short=79.8` against a Solar's
        // 20, every Solar at v=-16 to -216, none put up 18:00-18:22 while the forecast went to 0 at 10 s, and the store
        // went 4,897 -> 250 by 18:30 (sim shot5 f=32449-33150, the stall stop at 18:28)
        if dem_e > 0.0 {
            eco.p_e_bind = ((dem_m * cut_m + lost_m) / dem_e).max(floor);
        }
        // - and while the store is full now, over the whole stretch it goes on throwing metal away unbroken: that metal
        // is spent by nothing of ours, whatever job takes it. Counted over the jobs under way alone, a side with no job
        // left counted one second of it free (`run` is one at least), so every job paid its metal in full from a full
        // store, read below zero, and none was taken: team 1 of sim self93 from 14:00 to 30:00, `idleBuilders=23/23
        // idleFactories=0/0 banked=2000/2000`, `pM=1.00 spend=0.0 room=0`, a Bot Lab at `v=-2513`, its order count
        // flat at ~2,000 while it lost. Overflow that only begins later is a forecast that holds no job past its plan
        // (the tail `Eco::m_spare` read as spare: a converter at 1:14, sim self80-85), so only a stretch from now counts
        let full_now = out.m_spill.iter().take_while(|&&x| x > 0.0).count() as f32;
        eco.spill_m = mean(&out.m_spill, 0.0, now.max(full_now)) * now.max(full_now);
        eco.left_m = out.m + out.m_waste;
        // the metal no planned job spends is thrown away only while every builder still holds a job of its plan: from the
        // first builder whose chain ends, the forecast holds it idle while we give it its next job, and what overflows
        // then is that blind tail, not spare. Up to the last chain's end, the turret read `free=27.1` against 11.2 income
        // and 9.4 spent at 1:53 (sim self119 f=3391, ~10,000 metal "thrown away" in 371 s), came at 2:34, tripled the
        // lab's draw, both stores ran empty at 4:10 (`m=0/1550 e=2/1600`) and Bot Lab #1070 was eaten at `pM=23.04`;
        // 6 Bot Labs and 5 Vehicle Plants were built and eaten in 30 min (self116, before: none)
        // (a chain whose end is not done within the horizon keeps its builder the whole run)
        let followed: std::collections::BTreeSet<usize> = base.after.iter().flatten().map(|&(p, _)| p).collect();
        // with no chain planned it is the jobs under way alone: from the horizon's end, the empty tail read 3,456 metal
        // thrown at 0:20 before the commander's first plan, and the decision spent on a converter and storage before
        // the second extractor; energy ran out at 2:50 in 3 of 5 games (sim hf0-hf4, the `opening` stop in 3)
        let planned = (0..base.after.len())
            .filter(|&i| base.after[i].is_some() && !followed.contains(&i))
            .filter_map(|i| out.done.get(i).copied())
            .reduce(f32::min)
            .map_or(now, |e| e.min(out.m_spill.len() as f32).max(now));
        eco.spill_m_plan = mean(&out.m_spill, 0.0, planned) * planned;
        eco.run_plan = planned;
        // what the jobs leave unspent, from the same run: the turret and the help at a lab count on it (`job_nano`,
        // `assist_lab`). With no chain planned the forecast says nothing past the jobs under way
        let chained = base.after.iter().any(|a| a.is_some());
        let k = (if chained { planned } else { now }).min(self.horizon(g)).ceil().max(1.0);
        eco.unspent_m = unspent(&out.m_path, &out.m_spill, m_cur, k);
        eco.spill_e = mean(&out.e_spill, 0.0, now) * now;
        eco.base = std::rc::Rc::new(base);
        eco.e_path = std::rc::Rc::new(out.e_path.clone());
        eco.gap_e = std::rc::Rc::new(out.e_gap);
        eco.e_thrown = std::rc::Rc::new(out.e_spill.clone());
        eco.e_conv = std::rc::Rc::new(out.e_conv.clone());
        eco.run_now = now;
        eco.gap_m = std::rc::Rc::new(out.m_gap);
        eco
    }

    /// Our economy as it stands, for `sim::State::run`: the stores, what stands makes and draws, and every job under way
    /// as a flow - a builder's from the moment it reaches its site, until its frame is paid; a producing lab's all along.
    pub fn sim_state(&self, g: &Game, eco: &Eco) -> super::sim::State {
        self.sim_state_ix(g, eco).0
    }

    /// `sim_state` with the jobs our builders' plans hold after the one they are on (`Plan::jobs`), each queued behind
    /// its builder's (`State::after`): the economy's own forecast and its prices. A player counts on the builders taking
    /// their next jobs; stopped at their current ones, the forecast read the energy store 75-230 above the world's at
    /// 3:00-9:00 and a Solar `short=0.0` with the store at 0 (sim self68 f=7351: income 111 e/s against a pull of 205). The
    /// order search's own base leaves them out: it is choosing them. `without`: a builder whose plan is left out, for
    /// its own pick (`eco_for`)
    pub fn sim_state_planned(&self, g: &Game, eco: &Eco, without: Option<i32>) -> super::sim::State {
        self.sim_state_planned_by(g, eco, without, None)
    }

    /// `sim_state_planned` with only the plans committed before `before`'s, made earlier or in the same frame by a lower
    /// id: the plans a pick of `before` counts as already taken
    pub fn sim_state_planned_by(&self, g: &Game, eco: &Eco, without: Option<i32>, before: Option<(i32, i32)>) -> super::sim::State {
        self.sim_state_planned_ix_by(g, eco, without, before).0
    }

    /// `sim_state_planned` with each builder's index of its job under way in the flows (`sim_state_ix`): when that job is
    /// done in the run is when the builder is free (`Eco::free_at`)
    fn sim_state_planned_ix(&self, g: &Game, eco: &Eco, without: Option<i32>) -> (super::sim::State, BTreeMap<i32, usize>) {
        self.sim_state_planned_ix_by(g, eco, without, None)
    }

    /// `sim_state_planned_by` with the index (`sim_state_planned_ix`)
    fn sim_state_planned_ix_by(&self, g: &Game, eco: &Eco, without: Option<i32>, before: Option<(i32, i32)>) -> (super::sim::State, BTreeMap<i32, usize>) {
        let (mut st, ix, then) = self.sim_state_ix(g, eco);
        // the builder weighed leaves the lab it guards when its own job is begun: its draw on the lab's next units is not
        // counted against that job. Counted, the commander's guard of the Vehicle Plant drew 135 energy a second to the
        // forecast's end, its own extractor read 17 short at 16 s on a path at 0 by 10 s, and it was replanned to a Solar:
        // 4 Solars and a radar before the third extractor, at 3:02, the metal income 7 at 3:00 against the same-map
        // winners' 14-16 (sims za0 and zb0 f=2957, `2.4:9.67:135.15:inf` of rank 0; the 3 winners' third extractor by
        // 0:31-0:52)
        for &i in without.and_then(|w| then.get(&w)).into_iter().flatten() {
            st.flows[i].left = 0.0;
        }
        let mut after: Vec<Option<(usize, f32)>> = vec![None; st.flows.len()];
        for (bid, plan) in self
            .plans
            .iter()
            .filter(|p| Some(*p.0) != without)
            .filter(|p| before.is_none_or(|b| (p.1.made, *p.0) < b))
        {
            let Some(o) = self.world.own.get(bid).filter(|o| o.done) else { continue };
            let Some(d) = self.def(o.def).filter(|d| d.build_speed > 0.0 && d.speed > 0.0) else { continue };
            // from its current job's site (or where it stands), the plan's jobs one after another
            let mut prev: Option<usize> = ix.get(bid).copied();
            let mut at = prev.and_then(|_| match &o.job {
                Job::Build { pos, .. } => Some(*pos),
                _ => None,
            }).unwrap_or(o.pos);
            for (j, _) in &plan.jobs {
                let Some(b) = self.def(j.def).filter(|b| b.build_time > 0.0) else { continue };
                let foot = (b.xsize.max(b.zsize) * 8) as f32;
                let walk = self.walk_own(d, at, j.pos, d.build_distance - foot / 2.0);
                let mut f = self.job_flow(g, d.build_speed, d.build_speed, b, j.pos, walk, 0.0);
                f.rank = o.born as f32;
                st.flows.push(f);
                after.push(prev.map(|p| (p, walk)));
                prev = Some(st.flows.len() - 1);
                at = j.pos;
            }
        }
        if after.iter().any(|a| a.is_some()) {
            st.after = after;
        }
        (st, ix)
    }

    /// whose draw a builder's flow is (`sim::Flow::who`)
    fn who(d: &Def) -> u8 {
        if d.commander {
            super::sim::WHO_COM
        } else if d.speed > 0.0 {
            super::sim::WHO_CON
        } else {
            super::sim::WHO_NANO
        }
    }

    /// The economy forecast's starting state filled from the live game (`sim_state`), with each builder's index in its
    /// flows: what every builder and lab works on, read from the engine's order queues first, else the job we recorded
    fn sim_state_ix(&self, g: &Game, eco: &Eco) -> (super::sim::State, BTreeMap<i32, usize>, BTreeMap<i32, Vec<usize>>) {
        // each builder's own flow (its build or its assist), for its plan's jobs to follow
        let mut ix: BTreeMap<i32, usize> = BTreeMap::new();
        // and each builder's draw on a lab's units after the one it is on (`back_to`, `on_lab`), left out for the builder
        // weighed
        let mut then_of: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
        let mut flows = vec![];
        // what each builder works on, from the engine's own order queue (its first order: a build, a repair, a guard),
        // else the job we recorded. The record drifts from the queue: at rs262 19:05 a Construction Bot recorded on a
        // building at (2184,1480) was putting up the Advanced Bot Lab at (2120,1592) ordered at 17:44 (14.5 m/s the model
        // never saw), and both Construction Turrets, guarding the lab since 9:06, were recorded idle (deep capture
        // `d_queue`). A lab's own production is read from its order (`fac_order`) below
        let mut jobs: BTreeMap<i32, Job> = BTreeMap::new();
        let mut back_to: BTreeMap<i32, i32> = BTreeMap::new();
        for o in self.world.own.values().filter(|o| o.done) {
            if !self
                .def(o.def)
                .is_some_and(|d| d.build_speed > 0.0 && !d.factory)
            {
                continue;
            }
            // ...but an order of ours still on its way is the job: the queue shows the one it replaces until it arrives,
            // and read for it at every pick of the wait, 1,382 of 1,407 queue reads a game minute were the answer already
            // had (v1a04 replayed, 30:00: `Unit_getCurrentCommands@pick`)
            if g.order_on_way(o.id) {
                jobs.insert(o.id, o.job.clone());
                continue;
            }
            let mut queue = g.unit_orders(o.id).into_iter();
            let first = queue.next();
            // the lab its queue sends it back to after the frame it is on (`[ANV-NANO] ... then lab`)
            if let Some(l) = queue
                .filter(|(c, p)| *c == crate::game::CMD_GUARD && p.len() == 1)
                .map(|(_, p)| p[0] as i32)
                .find(|l| self.world.own.get(l).is_some_and(|h| h.done && self.def(h.def).is_some_and(|hd| hd.factory)))
            {
                back_to.insert(o.id, l);
            }
            let job = match first {
                Some((c, p)) if c < 0 && p.len() >= 3 => Job::Build {
                    def: -c,
                    pos: Vec3 {
                        x: p[0],
                        y: p[1],
                        z: p[2],
                    },
                },
                Some((c, p))
                    if (c == crate::game::CMD_REPAIR || c == crate::game::CMD_GUARD)
                        && p.len() == 1 =>
                {
                    Job::Assist(p[0] as i32)
                }
                _ => o.job.clone(),
            };
            jobs.insert(o.id, job);
        }
        // build power on each frame: every builder ordered to it, walking or there (they finish it together)
        let mut bp_on: BTreeMap<(i32, i32, i32), f32> = BTreeMap::new();
        // the job an assisting builder helps: a lab's unit (`None`: the lab draws all along), a building another builder
        // puts up, a frame left standing; with the frame's key, to share its finish with every builder on it
        let helps = |t: i32| -> Option<Helped> {
            let h = self.world.own.get(&t)?;
            let hd = self.def(h.def)?;
            if hd.factory && h.done {
                // a lab makes only from its queue (Recoil CFactory, play.rs `Order::Build` on a lab): one left empty
                // draws nothing, and nor does a builder guarding it
                if !self.lab_queued(g, t) {
                    return None;
                }
                let u = self.fac_order.get(&t).and_then(|&(_, u, _)| self.def(u))?;
                Some((u, None, h.pos, hd))
            } else if let Some(Job::Build { def, pos }) = jobs.get(&t).cloned() {
                Some((
                    self.def(def)?,
                    Some((def, pos.x as i32, pos.z as i32)),
                    pos,
                    hd,
                ))
            } else if !h.done {
                Some((hd, Some((h.def, h.pos.x as i32, h.pos.z as i32)), h.pos, hd))
            } else {
                None
            }
        };
        for o in self.world.own.values().filter(|o| o.done) {
            let (Some(d), Some(job)) = (self.def(o.def), jobs.get(&o.id)) else {
                continue;
            };
            match job {
                Job::Build { def, pos } => {
                    *bp_on.entry((*def, pos.x as i32, pos.z as i32)).or_default() += d.build_speed;
                }
                Job::Assist(t) => {
                    if let Some((_, Some(k), _, _)) = helps(*t) {
                        *bp_on.entry(k).or_default() += d.build_speed;
                    }
                }
                _ => {}
            }
        }
        // every assisting builder draws its own build power at the rate of the job it helps, once there. Left out, the
        // model's draw was 8.9 m/s against an engine pull of 47.9 (rs262 10:25: the commander, two Construction Bots and a
        // Construction Turret on the lab's Hammer) and over whole games it read 43% (rs262) and 46% (rs259) of the metal
        // pull, half the energy pull (scratchpad comp: `[ANV-SIM] now flows` against `d_res` pull)
        let mut help: BTreeMap<i32, f32> = BTreeMap::new();
        let mut coming: BTreeMap<i32, Vec<(f32, f32)>> = BTreeMap::new();
        // the flows drawn on a lab's unit (the lab's own and its helpers'): (lab, flow, its build power)
        let mut on_lab: Vec<(i32, usize, f32)> = Vec::new();
        for o in self.world.own.values().filter(|o| o.done) {
            let (Some(Job::Assist(t)), Some(d)) = (jobs.get(&o.id), self.def(o.def)) else {
                continue;
            };
            // a guard on a standing lab is its help whether it has a queue or not: the lab's pick is made with it empty
            if self.world.own.get(t).is_some_and(|h| h.done && self.def(h.def).is_some_and(|hd| hd.factory)) {
                *help.entry(*t).or_default() += d.build_speed;
            }
            let Some((b, key, pos, hd)) = helps(*t).filter(|x| x.0.build_time > 0.0) else {
                continue;
            };
            let reach = d.build_distance + (hd.xsize.max(hd.zsize) * 8) as f32 / 2.0;
            let start = if d.speed > 0.0 {
                self.walk_own(d, o.pos, pos, reach)
            } else if o.pos.d2(&pos) <= reach {
                0.0
            } else {
                continue;
            };
            let bt = b.build_time;
            ix.insert(o.id, flows.len());
            if key.is_none() {
                on_lab.push((*t, flows.len(), d.build_speed));
            }
            match key {
                None => flows.push(super::sim::Flow {
                    start,
                    rank: o.born as f32,
                    who: Self::who(d),
                    m: d.build_speed * b.cost_m / bt,
                    e: d.build_speed * b.cost_e / bt,
                    left: f32::INFINITY,
                    gives_m: 0.0,
                    gives_e: 0.0,
                    then_m: 0.0,
                    then_e: 0.0,
                    ..Default::default()
                }),
                Some(k) => {
                    let foot = (b.xsize.max(b.zsize) * 8) as f32;
                    let at = Vec3 {
                        x: k.1 as f32,
                        y: pos.y,
                        z: k.2 as f32,
                    };
                    let done_part = self
                        .world
                        .own
                        .values()
                        .find(|q| !q.done && q.def == k.0 && q.pos.d2(&at) <= foot)
                        .map_or(0.0, |q| q.progress);
                    let bp = bp_on.get(&k).copied().unwrap_or(d.build_speed);
                    let mut f = self.job_flow(g, d.build_speed, bp, b, at, start, done_part);
                    // the income and the lab's own draw it gives once up are the builder's that put it there
                    f.gives_m = 0.0;
                    f.gives_e = 0.0;
                    f.then_m = 0.0;
                    f.then_e = 0.0;
                    f.sto_m = 0.0;
                    f.sto_e = 0.0;
                    f.rank = o.born as f32;
                    f.who = Self::who(d);
                    // - and the frame done, it draws on at the lab its queue names next. Its draw ended with the frame
                    // here: five Construction Turrets finished the Aircraft Plant at 8:55 and turned to the Bot Lab and
                    // the Vehicle Plant, the pull went 574 -> 1,263 energy a second on 732 made, the forecast of 8:55
                    // still held 2,700 in store 30 s ahead, and the plant's Construction Aircraft and a Shellshocker
                    // were begun on it: 3,400 -> 40 by 9:08 (sim tw75 f=16050-16426, the stall stop gate)
                    let done_at = f.start + f.left;
                    flows.push(f);
                    if let Some((lab, u, lp, ld)) = back_to.get(&o.id).filter(|_| done_at.is_finite()).and_then(|l| {
                        let h = self.world.own.get(l)?;
                        let u = self.fac_order.get(l).and_then(|x| self.def(x.1)).filter(|u| u.build_time > 0.0);
                        Some((*l, u, h.pos, self.def(h.def)?))
                    }) {
                        let reach = d.build_distance + (ld.xsize.max(ld.zsize) * 8) as f32 / 2.0;
                        let walk = if d.speed > 0.0 { self.walk_own(d, pos, lp, reach) } else { 0.0 };
                        // - up to the end its help was given for over a job of its own (`help_end`): then it goes to that
                        // job. Held on for ever, the commander's help to the Vehicle Plant drew 135 energy a second to the
                        // forecast's end, its own extractor (the job the help was given over) read 17 short at 16 s on a
                        // path that fell to 0 by 10 s, and it was replanned to a Solar: 4 Solars and a radar stood before
                        // the third extractor, at 3:02, and the metal income was 7 at 3:00 against the same-map winners'
                        // 14-16 (sim za0 f=2957; the 3 winners' third extractor by 0:31-0:52)
                        let until = self.help_end.get(&o.id).map_or(f32::INFINITY, |&e| (e - g.frame) as f32 / FPS - done_at - walk);
                        if (d.speed > 0.0 || o.pos.d2(&lp) <= reach) && until > 0.0 {
                            coming.entry(lab).or_default().push((done_at + walk, d.build_speed));
                            // - and onto a lab given its units one at a time (`next_phase`) as long as it is not idle: its
                            // queue is empty between two units, and read so the six Construction Turrets on the Vehicle
                            // Plant's Pincers drew 90-153 energy a second each in the engine while the forecast ended
                            // them with the frame 1-3 s ahead: it held the store full 30 s on at 12:15-12:30 where the
                            // game had 1,169 and 355, and stalled at 13:00 (the gate's game, sim_check `--blame` #1-#6)
                            let producing = self.lab_queued(g, lab) || !self.fac_idle.contains_key(&lab);
                            if let Some(u) = u.filter(|_| producing) {
                                on_lab.push((lab, flows.len(), d.build_speed));
                                then_of.entry(o.id).or_default().push(flows.len());
                                flows.push(super::sim::Flow {
                                    start: done_at + walk,
                                    rank: o.born as f32,
                                    who: Self::who(d),
                                    m: d.build_speed * u.cost_m / u.build_time,
                                    e: d.build_speed * u.cost_e / u.build_time,
                                    left: until,
                                    ..Default::default()
                                });
                            }
                        }
                    }
                }
            }
        }
        // the frames a builder's flow already gives the building's yield, storage and lab draw for: a second builder
        // ordered onto the same frame (not guarding the first) draws its own power on it, and the building is still one.
        // Given by each, the plant two builders were raising (two flows `0.0:9.00:17.10:3.5:..:7.29:80.85`) drew its
        // units' 80.8 energy a second twice once up: the forecast read the store at 0 30 s on against the
        // game's 2,200, every turret, lab and converter waited on energy that never ran short (`[ANV-EWAIT]`
        // `armnanotc@28s:66`), the turret was handed between 8 builders over 3 minutes and none was begun, and the metal
        // store rose to 2,400 by 9:00 against the same-map winners' 205 (sim jp0 f=11700, sim_check `--blame` `#6` and `#7`
        // each `e+1966`)
        let mut given: std::collections::BTreeSet<(i32, i32, i32)> = std::collections::BTreeSet::new();
        for o in self.world.own.values().filter(|o| o.done) {
            let Some(d) = self.def(o.def) else { continue };
            if d.factory {
                // only while its queue holds an order: `fac_order` keeps the last unit ordered after the queue ran
                // out, and every lab and every Construction Turret guarding it drew on in the forecast - 185 m/s
                // against the 37 the world spent, the metal store full from 20:00 with `spill=0` (self48 f=42000)
                if let Some(u) = self.lab_queued(g, o.id)
                    .then(|| self.fac_order.get(&o.id))
                    .flatten()
                    .and_then(|&(_, u, _)| self.def(u))
                    .filter(|u| u.build_time > 0.0)
                {
                    on_lab.push((o.id, flows.len(), d.build_speed));
                    flows.push(super::sim::Flow {
                        start: 0.0,
                        rank: o.born as f32,
                        who: super::sim::WHO_LAB,
                        m: d.build_speed * u.cost_m / u.build_time,
                        e: d.build_speed * u.cost_e / u.build_time,
                        left: f32::INFINITY,
                        gives_m: 0.0,
                        gives_e: 0.0,
                        then_m: 0.0,
                        then_e: 0.0,
                        ..Default::default()
                    });
                }
                continue;
            }
            let Some(Job::Build { def, pos }) = jobs.get(&o.id) else {
                continue;
            };
            let (def, pos) = (*def, *pos);
            let Some(b) = self.def(def).filter(|b| b.build_time > 0.0) else {
                continue;
            };
            let foot = (b.xsize.max(b.zsize) * 8) as f32;
            // a job whose building stands finished is over: the engine's queue shows its order until the builder's next
            // command update. Read as no frame, it was the whole job again from nothing: the commander's finished Energy
            // Converter drew 132.7 e/s for 8.7 s more in the forecast at 2:00, the path read 573 -> 51 by 2:10 while the
            // store never fell below 1,047, and the radar waited 87 short (sim es13 f=3600 `armcom!Build{def:145}`,
            // `[ANV] built armmakr t=119s`; the noradar stop gate, radar at 3:29)
            if self.world.own.values().any(|q| q.done && q.def == def && q.pos.d2(&pos) <= foot) {
                continue;
            }
            // the frame of this job standing already: begun, so a builder is on it now
            let frame = self
                .world
                .own
                .values()
                .find(|q| !q.done && q.def == def && q.pos.d2(&pos) <= foot);
            let done_part = frame.map_or(0.0, |q| q.progress);
            // the walk: straight-line, less the reach (the path query is kept for the choices; a sixth of the walks
            // here are under a few seconds). None once its frame stands: the frame is begun only by a builder in reach,
            // and the builder's recorded place is the one it had when last read, not where it walked to (sim gate, 2:00:
            // the commander building its extractor at 83 energy/s while the forecast had it 12 s from the site; it read
            // the store rising 30/s to 753 at 2:30, and the game's stood at 0 from 2:05, the plans pricing energy at the
            // floor through it)
            // Less the time it has walked to it since: the place is read only near something (world.rs `refresh`), and a
            // walker is on its way from it since that read or since the job was given, whichever is later (sim gate
            // f=9000: a constructor's extractor forecast to start in 36 s drew 75 energy/s 15 s later, the store forecast
            // at 982 at 5:30 against the game's 1, the stall unseen)
            let start = if frame.is_some() {
                0.0
            } else if d.speed > 0.0 {
                let since = (g.frame - o.read.max(o.job_frame)).max(0) as f32 / FPS;
                (self.walk_own(d, o.pos, pos, d.build_distance - foot / 2.0) - since).max(0.0)
            } else {
                0.0
            };
            let bp = bp_on
                .get(&(def, pos.x as i32, pos.z as i32))
                .copied()
                .unwrap_or(d.build_speed)
                .max(f32::EPSILON);
            ix.insert(o.id, flows.len());
            let mut f = super::sim::Flow { rank: o.born as f32, who: Self::who(d), ..self.job_flow(g, d.build_speed, bp, b, pos, start, done_part) };
            if !given.insert((def, pos.x as i32, pos.z as i32)) {
                (f.gives_m, f.gives_e, f.then_m, f.then_e, f.sto_m, f.sto_e) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            }
            flows.push(f);
        }
        // a lab and its helpers draw only while a unit is under way: between one unit done and the next begun the lab
        // waits for the yard and its slow update (`lab_gap`, measured on each lab's own units). Drawn all along, ten
        // Construction Turrets on two labs read 2,837 energy a second against the 1,965 the world used, the forecast
        // emptied a 6,900 store in 10 s, and every builder read `energy short` and put up Solars while the metal store
        // filled (the gate's game in memory, 2026-12-11: sim_check `--now` 10 s ahead, energy bias -1,793; 8:00-9:00
        // three helpers left the Bot Lab for Solars, metal 1,650 -> 2,450 and the spill stop at 9:00; the labs there
        // drew 79% and 60% of the time, gaps 62 frames on builds of 95-237). The unit's build seconds are at the lab's
        // whole power, its own and its helpers'
        // - and the unit queued behind it draws its own from the second this one is done: drawn at this one's rate for
        // good, a Construction Bot's 68 energy a second stood for the Grunt's 154 that came after it, the commander began
        // an extractor on the difference, and no unit the Bot Lab makes could be paid when it was done (sim idle3
        // f=5880, 347 in store +52/s, the idle stop at 3:18; the three same-map 1v1 winners held 784 at 3:00)
        // - and past the units it is known to make, it draws what its own units have drawn on average, by build second
        // (`lab_made`, the known ones counted in). Drawn at the queued one's rate for good, one Tick behind a Centurion
        // was 184 energy a second for the Bot Lab and its five turrets to the end of the forecast; the Tick took 2 s, the
        // Centurion after it drew 701, the store forecast to rise from 2,324 to 3,225 was empty 10 s later, and the
        // Advanced Vehicle Plant's first unit had been begun on it (the gate's game in memory, 2026-12-14, f=23550-23850,
        // the stall stop at 13:15)
        let by_flow: BTreeMap<usize, i32> = ix.iter().map(|(&u, &i)| (i, u)).collect();
        for &(lab, i, power) in &on_lab {
            let gap = self.lab_gap.get(&lab).filter(|e| e.3 > 0.0).map_or(0.0, |e| e.2 / e.3 / FPS);
            let Some(ld) = self.world.own.get(&lab).and_then(|o| self.def(o.def)) else {
                continue;
            };
            let Some(now) = self.fac_order.get(&lab).and_then(|x| self.def(x.1)) else { continue };
            let bp = ld.build_speed + help.get(&lab).copied().unwrap_or(0.0);
            let duty = |bt: f32| {
                let secs = bt / bp.max(f32::EPSILON);
                secs / (secs + gap).max(f32::EPSILON)
            };
            let next = self.fac_next.get(&lab).and_then(|x| self.def(x.1)).filter(|b| b.build_time > 0.0);
            // the one in the yard draws at its own kind's rate, whole, until it is done; the one ordered (`fac_order`) is the
            // one after it when a new order was given while it was in the making. Drawn at the order's kind and cut by the
            // gap between units, the Shellshocker in the Vehicle Plant's yard was 5.75 m/s and 74.6 e/s in every forecast
            // against the 6.75 and 110 it drew; the forecast's store held 450 energy 30 s ahead while it ran 293 -> 3 in
            // 10 s, and the commander's extractor (83 e/s) was begun on it (sim ln13 f=8250-8550, the stall stop at 4:44). Drawn so, no energy stall and won at 23:31 (sim ln16)
            let yard = self
                .lab_gap
                .get(&lab)
                .filter(|e| e.1 < 0)
                .and_then(|e| self.world.own.get(&e.0).filter(|o| !o.done))
                .and_then(|o| self.def(o.def))
                .filter(|y| y.build_time > 0.0);
            let first = yard.unwrap_or(now);
            let ordered = yard.filter(|y| y.id != now.id).map(|_| now);
            // the one in the yard: what is left of it, or the whole of the one ordered and not begun yet, once what is left
            // of the lab's gap is over (`lab_first`), counted from the last unit done or from its order if later
            let since = self.lab_gap.get(&lab).map_or(-1, |e| e.1).max(self.fac_order.get(&lab).map_or(-1, |x| x.0));
            let since = (g.frame - since).max(0) as f32 / FPS;
            let (wait, rem) = lab_first(self.lab_rem(lab, bp), now.build_time / bp.max(f32::EPSILON), gap, since);
            let end = flows[i].start + flows[i].left;
            // what follows it, each from the second the one before is done: (metal, energy, build seconds, until)
            let mut then: Vec<(f32, f32, f32, f32)> = Vec::new();
            let (mut n, mut cm, mut ce, mut bt) = self.lab_made.get(&lab).copied().unwrap_or((0.0, 0.0, 0.0, 0.0));
            for b in std::iter::once(first).chain(ordered).chain(next) {
                (n, cm, ce, bt) = (n + 1.0, cm + b.cost_m, ce + b.cost_e, bt + b.build_time);
            }
            let mut until = rem;
            for b in ordered.into_iter().chain(next) {
                until += b.build_time / bp.max(f32::EPSILON) + gap;
                then.push((b.cost_m, b.cost_e, b.build_time, until));
            }
            if bt > 0.0 {
                then.push((cm / n, ce / n, bt / n, f32::INFINITY));
                let mut at = rem;
                for (m, e, secs, to) in then {
                    // a unit known to come is drawn whole, its gap before it; the ones past them, whose seconds nobody
                    // knows, at their mean over build and gap
                    let known = to.is_finite();
                    let k = power / secs * if known { 1.0 } else { duty(secs) };
                    let from = flows[i].start.max(if known { at + gap } else { at });
                    if end.min(to) > from {
                        if let Some(&u) = by_flow.get(&i) {
                            then_of.entry(u).or_default().push(flows.len());
                        }
                        flows.push(super::sim::Flow { start: from, left: end.min(to) - from, m: m * k, e: e * k, ..flows[i].clone() });
                    }
                    at = to;
                }
                flows[i].start = flows[i].start.max(wait);
                flows[i].left = (rem.min(end) - flows[i].start).max(0.0);
            }
            // drawn whole while it is built: the gap stands before it (`wait`) or after it
            flows[i].m = power * first.cost_m / first.build_time;
            flows[i].e = power * first.cost_e / first.build_time;
        }
        // a lab or turret being eaten (`factories`, `eat`) hands its whole metal back at the end: the reclaim power of
        // every builder on it (the engine's reclaim order: `reclaim_speed` a second, the unit taken at
        // `build_time`), the share left read from its health (the engine's reclaim takes health, `Game::reclaim_unit`);
        // a walker counts once there. No draw (reclaim costs nothing in BAR)
        for &lid in self.eating.keys() {
            let Some(lo) = self.world.own.get(&lid) else { continue };
            let Some(ld) = self.def(lo.def) else { continue };
            let (lpos, part) = (lo.pos, (lo.hp / ld.health.max(f32::EPSILON)).clamp(0.0, 1.0));
            let mut power = 0.0f32;
            let mut walk = f32::INFINITY;
            for o in self.world.own.values().filter(|o| o.done) {
                let on = g.unit_orders(o.id).into_iter().next().is_some_and(|(c, p)| {
                    c == crate::game::CMD_RECLAIM && p.len() == 1 && p[0] as i32 == lid
                });
                let Some(d) = self.def(o.def).filter(|d| on && d.reclaim_speed > 0.0) else { continue };
                power += d.reclaim_speed;
                let reach = d.build_distance + ld.radius;
                let w = if d.speed > 0.0 { self.walk_own(d, o.pos, lpos, reach) } else { 0.0 };
                walk = walk.min(w);
            }
            if power <= 0.0 || ld.build_time <= 0.0 {
                continue;
            }
            flows.push(super::sim::Flow {
                start: walk,
                left: (ld.build_time * part / power).max(f32::EPSILON),
                back_m: ld.cost_m,
                rank: 0.0,
                ..Default::default()
            });
        }
        // each wreck reclaim under way or walked to: its metal over the seconds left of it (`reclaim_gives`), from when the
        // walk ends; it draws nothing. A builder off its reclaim brings none
        for o in self.world.own.values().filter(|o| o.done && matches!(o.job, Job::Reclaim(_))) {
            let Some(&(at, walk, secs, metal)) = self.reclaim_gives.get(&o.id) else { continue };
            let gone = (g.frame - at) as f32 / FPS;
            let left = secs - (gone - walk).max(0.0);
            if left > 0.0 {
                flows.push(super::sim::Flow {
                    start: (walk - gone).max(0.0),
                    left,
                    makes_m: metal / secs,
                    rank: o.born as f32,
                    ..Default::default()
                });
            }
        }
        // each raise under way or walked to: its energy draw over its seconds, stopped first as the youngest builder's step
        for o in self.world.own.values().filter(|o| o.done) {
            let Some((e, secs, p, reach)) = self.raise_draw(g, o.id) else { continue };
            let start = self.def(o.def).filter(|d| d.speed > 0.0).map_or(0.0, |d| self.walk_own(d, o.pos, p, reach));
            flows.push(super::sim::Flow { start, e, left: secs.max(f32::EPSILON), rank: o.born as f32, who: super::sim::WHO_RAISE, ..Default::default() });
        }
        let conv_e: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .filter_map(|d| {
                d.param("energyconv_capacity")
                    .and_then(|v| v.parse::<f32>().ok())
            })
            .sum();
        // what stands makes: the engine's measure, or, before it has measured anything (frame 0), the sum from the unit
        // facts - read as 0, every plan at f=0 ran on the starting stores alone and a plan without an energy job early
        // stalled for good (rs147 f=0: `mex@1976,1272:got=4275[19,-,-,...]`, the commander's own 2 metal and 30 energy
        // a second missing)
        let e_full: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .map(|d| energy_rate(d, g) + d.upkeep_e.max(0.0))
            .sum();
        // metal: what stands makes with its upkeep paid, from the facts (`m_full`); the model applies a shortage's cut
        // itself (`m_upkept`). The engine's measured income already holds that cut and the converters' metal (BAR's gadget
        // pays it as the converter's own make, `SetUnitResourcing("umm")`), which the model adds again: read as the
        // start, a stall was cut twice and converting counted twice (2026-12-04). Energy: the engine's measure (wind and
        // tidal as they blow), the facts before it has measured anything
        let m_make = eco.m_full;
        let e_make = if g.income(g.res_e) > 0.0 { g.income(g.res_e) } else { e_full };
        (super::sim::State {
            gaps: false,
            help,
            coming,
            m: eco.m_cur,
            e: eco.e_cur,
            m_sto: eco.m_sto,
            e_sto: eco.e_sto,
            m_make,
            e_make,
            e_upkeep: eco.e_upkeep,
            m_upkept: eco.m_upkept,
            conv_e,
            conv_m_per_e: 1.0 / self.defs.e_per_m,
            // the gadget's level; a game without it has no gadget running them on a level (any stock then)
            conv_level: g.mm_level(),
            flows,
            after: vec![],
        }, ix, then_of)
    }

    /// One builder's job as a flow: it draws at the builder's own power `own_bp` per its def, and takes `bp` (every
    /// builder on the frame) to finish what is left; once up it gives what it makes, and a lab then produces at its draw
    #[allow(clippy::too_many_arguments)]
    pub fn job_flow(
        &self,
        g: &Game,
        own_bp: f32,
        bp: f32,
        b: &Def,
        pos: Vec3,
        start: f32,
        done_part: f32,
    ) -> super::sim::Flow {
        let foot = (b.xsize.max(b.zsize) * 8) as f32;
        let left = (1.0 - done_part).max(0.0) * b.build_time / bp.max(f32::EPSILON);
        // an extractor gathers what lies within the engine's extraction radius, not under its footprint: the spot's
        // centre stands 80-93 off where the extractor is placed on Comet Catcher Remake, so read under the footprint
        // (64) every planned extractor made no metal in the plans' forecast, the lab stood on an empty metal store
        // with energy full, and no plan could see the energy its lab and extractors would lack (v1a06 f=376 replayed:
        // `gm=0.00` on all 34 extractors; energy 0 at 1:15-2:00 in the game with 600-860 metal banked)
        let reach = foot.max(g.extractor_radius());
        let gives_m = if b.extracts > 0.0 {
            b.extracts
                * self
                    .spots
                    .iter()
                    .filter(|s| s.pos.d2(&pos) <= reach)
                    .map(|s| s.metal)
                    .fold(0.0, f32::max)
        } else {
            b.make_m
        };
        // a converter's draw is its conversion (conv_e), not upkeep; a lab, once up, produces at its draw
        let gives_e = if b.param("energyconv_capacity").is_some() {
            0.0
        } else {
            energy_rate(b, g)
        };
        // - and a construction turret, once up, guards the nearest lab of ours in its reach (`on_finished`) and draws
        // that lab's units at its own build power (Recoil: a guarding builder assists the factory's build; play.rs
        // `Order::Guard`). Left out, a planned turret drew nothing in the forecast, the metal it would take still read
        // as thrown away, and every next turret was priced on the same free metal: 274 turrets in 30 min (sim self90;
        // the 1v1 winners have a median 7 by 20:00, runs/replays.db)
        let (then_m, then_e) = if b.factory {
            self.lab_draw(b)
        } else if b.builder && !b.mobile && b.build_speed > 0.0 {
            self.world
                .own
                .values()
                .filter(|q| q.done)
                .filter_map(|q| self.def(q.def).filter(|qd| qd.factory && qd.build_speed > 0.0).map(|qd| (qd, q.pos.d2(&pos))))
                // in reach: its build range to the lab's footprint edge (as jobs/nano.rs)
                .filter(|(qd, d)| *d <= b.build_distance + (qd.xsize.max(qd.zsize) * 8) as f32 / 2.0)
                .min_by(|x, y| x.1.total_cmp(&y.1))
                .map(|(ld, _)| {
                    let (m, e) = self.lab_draw(ld);
                    let k = b.build_speed / ld.build_speed;
                    (m * k, e * k)
                })
                .unwrap_or((0.0, 0.0))
        } else {
            (0.0, 0.0)
        };
        let bt = b.build_time.max(f32::EPSILON);
        super::sim::Flow {
            start,
            m: own_bp * b.cost_m / bt,
            e: own_bp * b.cost_e / bt,
            left,
            gives_m,
            gives_e,
            then_m,
            then_e,
            sto_m: b.storage_m,
            sto_e: b.storage_e,
            // its builder's age: set by the caller, or by the plan's crew when a builder takes it
            rank: 0.0,
            back_m: 0.0,
            makes_m: 0.0,
            who: 0,
        }
    }

    /// Whether `pos` lies within `half` of a frame of ours the enemy killed, while its killer lives and was not seen
    /// outside its reach of the site since (`frame_killed`): what happened there is the forecast. One test for the job
    /// and for the site search: the lab's site was kept on the ground its frame died on and the job there dropped, so
    /// the decided lab had no job at all and a radar was built in its place (the gate's game in memory, f=28171:
    /// `armavp sites=1`, the site dropped here, `no job for it`).
    /// And all the ground that killer reaches from where we know it is: what shot one frame down shoots the next. With the
    /// dead frame's own ground alone barred, the Construction Bot #3688 put its radar up 48 from the last one three times,
    /// each shelled by the same Wolverines (sim vl8 f=25669-26148, the unfinished stop at 14:31; vl9 #3002 and vl11 #1266
    /// the same with extractors, at 16:56 and 10:35)
    /// - and the ground a gun we never saw shot one down on, until we have looked where it can stand (`frame_dark`)
    pub fn killed_site(&self, pos: Vec3, half: f32) -> bool {
        self.frame_dark.iter().any(|x| x.holds(&pos, half)) || self.frame_killed.iter().any(|(s, k)| {
            (s.d2(&pos) <= half && self.killers_stand(*s, *k, half))
                || self
                    .world
                    .enemies
                    .get(k)
                    .is_some_and(|e| self.def(e.def).is_some_and(|d| e.pos.d2(&pos) <= d.range_ground + half))
        })
    }

    /// Whether the ground `s` where `k` killed a frame of ours is still theirs: the killer lives and was not seen out of
    /// its reach of it, or any other foe we know stands within its own. Read from the killer alone, the ground was open
    /// again the moment that one Storm stepped back, its party still on it: the Construction Bot #1532 put up extractors
    /// at (3904,1872) and (3888,1872) within 12 s, each shot down at once (sim vh10 f=19536-19909, the unfinished stop at
    /// 11:04)
    pub(crate) fn killers_stand(&self, s: Vec3, k: i32, half: f32) -> bool {
        self.world.enemies.get(&k).is_some_and(|e| {
            let reach = self.def(e.def).map_or(f32::INFINITY, |d| d.range_ground);
            !((e.los || e.radar) && e.pos.d2(&s) > reach + half)
        }) || self
            .world
            .enemies
            .values()
            .any(|e| self.def(e.def).is_some_and(|d| d.is_armed() && e.pos.d2(&s) <= d.range_ground + half))
    }

    /// Seconds a builder of build power `bp` needs to finish `d`. Short of a resource, the engine feeds every consumer
    /// from the same income: the job joins the demand with its own draw and progresses at the share income (plus the
    /// stock, spread over the job) covers of the whole - a stall slows it, it does not stop it.
    /// Seconds to build `d` at build power `bp`: its build time at full supply, slowed by the scarcer of metal and energy
    /// (income and the store spread over the build, against what is already drawn plus this build's draw)
    pub fn build_secs(&self, eco: &Eco, bp: f32, d: &Def) -> f32 {
        let t = d.build_time / bp.max(f32::EPSILON);
        let pace = |inc: f32, cur: f32, dem: f32, cost: f32| -> f32 {
            let draw = cost / t.max(f32::EPSILON);
            if draw <= 0.0 {
                return 1.0;
            }
            ((inc + cur / t.max(f32::EPSILON)) / (dem + draw)).clamp(f32::EPSILON, 1.0)
        };
        let f = pace(eco.m_inc, eco.m_cur, eco.dem_m, d.cost_m)
            .min(pace(eco.e_inc, eco.e_cur, eco.dem_e, d.cost_e));
        t / f
    }

    /// An engine query of `kind` that took `ms`, counted under the timed part that asked it (the innermost
    /// `TimeOnDrop`): the jobs line's `path@lab.site=` says which decision spends the engine's time (rs266 live:
    /// `path=41517/156479`, 311 a builder pick, and no line said whose)
    pub fn asked(&self, kind: &'static str, ms: f64) {
        let who = self.scope.borrow().last().copied().unwrap_or("-");
        let mut a = self.asked_by.borrow_mut();
        let e = a.entry((kind, who)).or_insert((0.0, 0));
        e.0 += ms;
        e.1 += 1;
    }

    /// A spot is open when no extractor stands on it (ours or one remembered of theirs) and no builder claimed it.
    pub fn spot_open(&self, g: &Game, s: &super::Spot, mex: i32) -> bool {
        self.spot_open_in(g, s, mex, &self.extractors())
    }

    /// The extractors standing or framed: ours (where, kind, finished) and theirs, in the world's order. What
    /// `spot_open` and the upgrade jobs look for at each spot, gathered once a job search instead of a walk over every
    /// unit at every spot (rs265 decide 20:00: `mex=1933` ms a game minute, of which the spots' own value took 567)
    pub fn extractors(&self) -> Extractors {
        let is_mex = |def: i32| self.def(def).is_some_and(|d| d.is_mex());
        Extractors {
            ours: self
                .world
                .own
                .values()
                .filter(|o| is_mex(o.def))
                .map(|o| (o.pos, o.def, o.done))
                .collect(),
            theirs: self
                .world
                .enemies
                .values()
                .filter(|e| is_mex(e.def))
                .map(|e| e.pos)
                // and our allies': a spot under anyone else's extractor is not ours to build on
                .chain(self.world.ally_bld.values().filter(|a| is_mex(a.0)).map(|a| a.1))
                .collect(),
        }
    }

    /// Why no spot gave an extractor job to `bid`: the spots counted by the first test of `spot_open_in` each fails
    /// (ours, theirs, claimed, theirs unseen, an ally's, unbuildable), and the open ones the builder has no path to.
    /// Logged with `[ANV-BELOW] no job of: armmex:unpriced[...]`, only when the kind gave no job: the commander had none
    /// from 2:43 to 6:05 with 5 extractors of 80 spots and #1175's planned spots open, and the line could not say why
    /// (the gate's game in memory, 2026-12-11, f=4951 and 5746; the comp and spill stops at 10:00 and 11:00)
    pub fn spots_why(&self, g: &Game, mex: i32, bid: i32) -> String {
        let x = self.extractors();
        let r = self.def(mex).map(|d| (d.xsize.max(d.zsize) * 8) as f32).unwrap_or(0.0).max(g.extractor_radius());
        let (Some(o), Some(b)) = (self.world.own.get(&bid), self.world.own.get(&bid).and_then(|o| self.def(o.def))) else {
            return String::new();
        };
        let mut n = [0usize; 8];
        // the spot nearest our home and what refused it (`open` when nothing did): the counts alone could not say whether the spots beside our start
        // were among them (sim t16_ids_0, team 2 at 0:43: `ally=409` of 432, its first extractor not until 2:29)
        let mut near: Option<(f32, usize, Vec3)> = None;
        for s in &self.spots {
            let k = if x.ours.iter().any(|q| q.0.d2(&s.pos) < r) {
                0
            } else if x.theirs.iter().any(|p| p.d2(&s.pos) < r) {
                1
            } else if self.claims.iter().any(|c| self.def(c.0).is_some_and(|d| d.is_mex()) && c.1.d2(&s.pos) < r) {
                2
            } else if self.theirs_unseen(g, s.pos) {
                3
            } else if !self.world.ally_home.values().all(|h| h.d2(&s.pos) >= self.home.d2(&s.pos)) {
                4
            } else if !g.can_build_at(mex, s.pos, 0) {
                5
            } else if !self.travel_secs(g, b, o.pos, s.pos).is_finite() {
                6
            } else {
                7
            };
            n[k] += 1;
            let d = self.home.d2(&s.pos);
            if near.is_none_or(|q| d < q.0) {
                near = Some((d, k, s.pos));
            }
        }
        let why = ["ours", "theirs", "claimed", "unseen", "ally", "unbuildable", "nopath", "open"];
        let near = near.map_or(String::new(), |(d, k, p)| format!(" nearest=({:.0},{:.0}) {d:.0} away:{}", p.x, p.z, why[k]));
        format!("[ours={} theirs={} claimed={} unseen={} ally={} unbuildable={} nopath={} open={}{near}]", n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7])
    }

    /// Why the extractor `mex` a builder walks to at `pos` reads as no job (`[ANV-WALK] no job of it now [...]`): the first
    /// test of `spot_open_in` its spot fails, or the ground its frame was killed on (`killed_site`). `priced`: none of
    /// them, so the pricing dropped it. 55 of the 174 walks dropped in sims cal5_1-16 and cal6_1-16 were extractors the
    /// energy test had not refused, and the line could not say which of these ended them
    fn walk_why(&self, g: &Game, mex: i32, pos: Vec3) -> &'static str {
        let Some(d) = self.def(mex).filter(|d| d.is_mex()) else { return "[not an extractor]" };
        let foot = (d.xsize.max(d.zsize) * 8) as f32;
        let r = foot.max(g.extractor_radius());
        let x = self.extractors();
        if x.ours.iter().any(|q| q.0.d2(&pos) < r) {
            "[ours stands]"
        } else if x.theirs.iter().any(|p| p.d2(&pos) < r) {
            "[theirs stands]"
        } else if self.claims.iter().any(|c| self.def(c.0).is_some_and(|d| d.is_mex()) && c.1.d2(&pos) < r) {
            "[claimed]"
        } else if self.theirs_unseen(g, pos) {
            "[theirs unseen]"
        } else if self.killed_site(pos, foot) {
            "[frame killed there]"
        } else if !g.can_build_at(mex, pos, 0) {
            "[unbuildable]"
        } else {
            "[priced]"
        }
    }

    /// `spot_open` against the extractors `x` (`extractors`)
    pub fn spot_open_in(&self, g: &Game, s: &super::Spot, mex: i32, x: &Extractors) -> bool {
        let r = self
            .def(mex)
            .map(|d| (d.xsize.max(d.zsize) * 8) as f32)
            .unwrap_or(0.0)
            .max(g.extractor_radius());
        let taken =
            |p: &Vec3, def: i32| self.def(def).is_some_and(|d| d.is_mex()) && p.d2(&s.pos) < r;
        !x.ours.iter().any(|o| o.0.d2(&s.pos) < r)
            && !x.theirs.iter().any(|p| p.d2(&s.pos) < r)
            && !self.claims.iter().any(|c| taken(&c.1, c.0))
            && !self.theirs_unseen(g, s.pos)
            // an ally's side: nearer its start than ours (`World::ally_home`), its to take
            && self.world.ally_home.values().all(|h| h.d2(&s.pos) >= self.home.d2(&s.pos))
            && g.can_build_at(mex, s.pos, 0)
    }

    /// A spot on an ally's side (`spot_open_in` leaves it to them) that no extractor of the ally's stands on, and that is
    /// open to us otherwise: work a constructor of ours has later, once the ally has not taken it. The humans of our
    /// team games took such spots from 1:54 on, the far ones their ally had left (n1219_g6: bookofmormon 12 of 23 by
    /// 7:00, Vritrasura 8 of 24; n1219_g4: biong 6 of 14), ours none
    pub(crate) fn spot_ally_left(&self, g: &Game, s: &super::Spot, mex: i32, x: &Extractors) -> bool {
        let r = self
            .def(mex)
            .map(|d| (d.xsize.max(d.zsize) * 8) as f32)
            .unwrap_or(0.0)
            .max(g.extractor_radius());
        !self.world.ally_home.values().all(|h| h.d2(&s.pos) >= self.home.d2(&s.pos))
            && !self.world.ally_bld.values().any(|(d, p)| self.def(*d).is_some_and(|d| d.is_mex()) && p.d2(&s.pos) < r)
            && !x.ours.iter().any(|o| o.0.d2(&s.pos) < r)
            && !x.theirs.iter().any(|p| p.d2(&s.pos) < r)
            && !self.theirs_unseen(g, s.pos)
            && g.can_build_at(mex, s.pos, 0)
    }

    /// The engine facing a building at `p` takes to face the enemy's base, along the larger of the two axes
    pub(crate) fn facing_to(&self, p: Vec3) -> i32 {
        // the engine's facings: 0 south (+z), 1 east (+x), 2 north, 3 west; a lab's exit faces the enemy
        let d = self.enemy_home.sub(&p);
        if d.x.abs() > d.z.abs() {
            if d.x > 0.0 {
                1
            } else {
                3
            }
        } else if d.z > 0.0 {
            0
        } else {
            2
        }
    }

    /// The widest ground unit that walks our base, in the engine's squares: what our labs make (the labs we have, not
    /// every lab a builder could build: rs116, a lab two steps away set the gap for every Solar, Wind and Converter, and
    /// from 7:46 none had a site) and our walking builders, the commander first, by the footprint the engine walks it
    /// with (its move data's, `TestMoveSquareRange`, where the tape has it)
    /// Every width our walkers come in, narrowest first: ground shut to the widest can still be open
    /// to the narrower, and a building that shuts it for them walls them in (sim self143 f=19397: tested at the Fatboy's
    /// 7 squares alone, a Construction Turret at (1208,3560) shut 48 squares a 6-wide walker stood on, passed as ground
    /// already shut)
    pub(crate) fn walker_widths(&self) -> Vec<i32> {
        let mut v: Vec<i32> = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def))
            .filter(|d| d.factory)
            .flat_map(|l| l.options.iter())
            .filter_map(|&o| self.def(o))
            .chain(self.world.own.values().filter_map(|o| self.def(o.def)).filter(|d| d.builder))
            .filter(|d| d.mobile && !d.flies)
            .map(|d| d.xsize.max(d.zsize).max(d.move_xsize))
            .filter(|&w| w > 0)
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// `walker_widths` with the walkers a building of `def` brings: a lab's own units walk past it too. Tested at the
    /// widths of the labs we had, the Advanced Bot Lab's site passed at 3-6 squares and its frame shut ground to the
    /// Fatboy it makes, 7 squares (vs99 f=21607 `[ANV-WALL] ... armalab at (1576,3960)`, `walker_widths` [3,4,5,6] at
    /// the search, [3,4,5,6,7] once it stood)
    pub(crate) fn walker_widths_for(&self, def: i32) -> Vec<i32> {
        let mut v = self.walker_widths();
        if let Some(d) = self.def(def).filter(|d| d.factory) {
            v.extend(
                d.options
                    .iter()
                    .filter_map(|&o| self.def(o))
                    .filter(|u| u.mobile && !u.flies)
                    .map(|u| u.xsize.max(u.zsize).max(u.move_xsize))
                    .filter(|&w| w > 0),
            );
            v.sort_unstable();
            v.dedup();
        }
        v
    }

    /// Space the engine's site search keeps about a new building (Recoil `CGameHelper::ClosestBuildPos`: no immobile
    /// object within its half plus `minDist` squares): half the widest walker, so two buildings set by it leave room
    /// between them only when each kept it. Ground cut off whole is refused apart (`site::walls_in`)
    pub(crate) fn spacing(&self) -> i32 {
        let biggest = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def))
            .filter(|d| d.factory)
            .flat_map(|l| l.options.iter())
            .filter_map(|&o| self.def(o))
            .filter(|d| d.mobile && !d.flies)
            .map(|d| d.xsize.max(d.zsize))
            .max()
            .unwrap_or(0);
        (biggest + 1) / 2
    }

    /// A unit at the prices our jobs are valued at: what its metal and energy would turn into if spent now.
    // Counted at its bare metal cost instead, a Construction Bot's rest read 90 against a stake at the jobs' prices
    // (p_m=86.8) of 1406126, and the commander refused to finish it at our lab (rs247 f=4200 `rest=90 com_risk=997`)
    pub fn priced(&self, d: &Def, eco: &Eco) -> f32 {
        d.cost_m * eco.p_m + d.cost_e * eco.p_e
    }

    /// What losing this builder costs: its own value, and for the commander where its death ends the game (deathmode
    /// com, the default) everything we own and the income we would earn over the horizon (rs073: the commander went
    /// 1700 out for an extractor on `risk=0` priced at its 2500 metal, and its death lost the game at 17:21)
    pub(crate) fn at_stake(&self, g: &Game, eco: &Eco, b: &Def) -> f32 {
        let v = self.priced(b, eco);
        if !b.commander
            || self
                .setup
                .modoption("deathmode")
                .is_some_and(|m| m != "com")
        {
            return v;
        }
        // the game: all we own and all we make over the horizon, at the prices the jobs it is set against are valued
        // at. Its energy left out, the stake read 7800 at 1:43 while the middle's Tidal read `v=32465` for its energy
        // over the same horizon, and the commander walked to it on `com_risk=2888 way=0.37` (rs244 f=3090, offline)
        let owned: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .map(|d| self.priced(d, eco))
            .sum();
        v.max(owned + (eco.m_inc * eco.p_m + eco.e_inc * eco.p_e) * self.horizon(g))
    }

    /// The commander's cover holds at our share of the fight against what of theirs we can't rule out.
    // cover saves the commander only as far as it holds: home fully (its towers, the lab, the way out), the army at
    // its share of the fight against what of theirs we can't rule out (`bound_m`: the commander's loss is the game).
    // Taken as cover at any strength, the army beside a site in the middle made the
    // commander's walk there read safe (rs243 f=7065: `convert:armfmkr@1512,1000 v=3197 [com_risk=101 way=0.00]`
    // with our army at 216 against their 691, while a Converter at home read `com_risk=3067`); it died there at
    // 4:51 to six Grunts and two Thuds
    fn com_hold(&self) -> f32 {
        super::army::share(
            self.force_of(&self.home_mix(), &self.enemy_mix())
                .strength(),
            self.enemy_force_bound().strength(),
        )
    }

    /// What the commander's job at `pos`, `busy` seconds from `from`, risks of `stake`: caught at the site by a raid
    /// before it is back under cover, or on the way there alone. Returns (risk, the way's share, route points).
    #[allow(clippy::too_many_arguments)]
    fn com_risk(
        &self,
        g: &Game,
        b: &Def,
        def: i32,
        from: Vec3,
        pos: Vec3,
        busy: f32,
        stake: f32,
        hold: f32,
        rr: (f32, f32),
    ) -> (f32, f32, usize, f32, f32) {
        self.com_risk_after(g, b, def, from, pos, busy, stake, hold, rr, 0.0)
    }

    /// What a commander `b` runs to from a raid, by the share each holds (`hold`: the army's), with the one search that
    /// says from anywhere how far the nearest of them is (`nearest_to`). Read once for every job and step weighed until the
    /// world is read again: each step of each road walked to every cover was 12.6 million walks of a 31-minute game, and
    /// to those that could still be the safest 6.6 million (v1a80 replayed; owner, 2026-12-22: "completely unacceptable")
    fn com_cover(&self, b: &Def, def: i32, hold: f32) -> std::rc::Rc<Vec<(f32, super::est::walk::Places)>> {
        let key = (self.now.to_bits(), hold.to_bits(), def);
        if let Some(c) = self.com_covers.borrow().as_ref().filter(|c| c.0 == key) {
            return c.1.clone();
        }
        // home holds at our share of the fight there while their armed units stand in reach of it, not fully: held at
        // 1.0 whatever stood at it, staying at a home under fire read no risk and every walk off it read caught, and the
        // commander stood at its start under a Sumo and three Thuds, 3753 hp to 257 in 44 s (vs106 f=59400-60660,
        // `home:shot (1377,3694):18346` against `957666` for the next cover)
        let at_home: Vec<(i32, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar)
            .filter_map(|e| {
                self.def(e.def)
                    .filter(|d| d.is_armed() && !d.flies)
                    .filter(|d| e.pos.d2(&self.home) <= self.world.reach(e.id, d))
                    .map(|_| (e.def, 1.0, e.pos.d2(&self.home)))
            })
            .collect();
        let far_home = at_home.iter().map(|x| x.2).fold(0.0, f32::max);
        let home_hold = if at_home.is_empty() {
            1.0
        } else {
            let them: Vec<(i32, f32)> = at_home.iter().map(|x| (x.0, x.1)).collect();
            let far = far_home;
            // - with the commander among them: its risk is read where it stands at home, and there it fights beside what
            // holds it. Left out while it stood away, a Gator among our Solars read home lost (`hold=0.08`) to the commander
            // that kills one alone (`share` 0.99 against a Grunt, 0.77 against four); every job at home and the walk there
            // read caught (`stay=19895` of a 66,576 stake), and it stood idle 1,700 out (sim ym4 f=9900-10140, the idle
            // stop at 5:38; owner, 2026-12-16: "grunt is no fucking risk for a commander")
            let mut ours: Vec<(i32, f32)> = self
                .world
                .own
                .values()
                .filter(|o| o.done && o.pos.d2(&self.home) <= far)
                .filter(|o| self.def(o.def).is_some_and(|d| d.is_armed() && !d.flies && (!d.builder || d.commander)))
                .map(|o| (o.def, 1.0))
                .collect();
            if b.commander && !ours.iter().any(|x| x.0 == def) {
                ours.push((def, 1.0));
            }
            super::army::share(
                self.force_of(&ours, &them).strength(),
                self.force_of(&them, &ours).strength(),
            )
        };
        let cover: Vec<(Vec3, f32)> = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.pos, hold))
            .chain(std::iter::once((self.home, home_hold)))
            // home is where what holds it stands, not the start point alone: our lab and our towers hold as it does.
            // Home read as one point, the commander 150 from it at our own lab read caught, and it refused to finish a
            // Construction Bot there at `com_risk=251327 way=0.00` and a Sentry at 303945 (rs247 f=4200)
            .chain(
                self.world
                    .own
                    .values()
                    .filter(|o| o.done)
                    .filter(|o| {
                        self.def(o.def)
                            .is_some_and(|d| d.factory || (!d.mobile && d.is_armed()))
                    })
                    // those standing in the fight at home hold as home does
                    .map(|o| (o.pos, if o.pos.d2(&self.home) <= far_home { home_hold } else { 1.0 })),
            )
            .collect();
        // those that hold alike are one question: the nearest of them
        let mut by: Vec<(f32, Vec<Vec3>)> = Vec::new();
        for (p, h) in cover {
            match by.iter_mut().find(|x| x.0 == h) {
                Some(x) => x.1.push(p),
                None => by.push((h, vec![p])),
            }
        }
        let c = std::rc::Rc::new(by.into_iter().map(|(h, at)| (h, self.nearest_to(b, at))).collect::<Vec<_>>());
        *self.com_covers.borrow_mut() = Some((key, c.clone()));
        c
    }

    /// `com_risk` for a walk that sets out `after` seconds from now: every raid has had those seconds to come. The way
    /// home from a job is walked when the job ends, not now
    #[allow(clippy::too_many_arguments)]
    fn com_risk_after(
        &self,
        g: &Game,
        b: &Def,
        def: i32,
        from: Vec3,
        pos: Vec3,
        busy: f32,
        stake: f32,
        hold: f32,
        (ready, raider): (f32, f32),
        after: f32,
    ) -> (f32, f32, usize, f32, f32) {
        let cover = self.com_cover(b, def, hold);
        // their ground fighters, the raid a warning is read against (`warning`: its fastest and its reach)
        let their_ground: Vec<(i32, f32)> = self
            .their_options()
            .into_iter()
            .filter(|&i| self.def(i).is_some_and(|d| !d.flies && d.mobile && d.is_armed()))
            .map(|i| (i, 1.0))
            .collect();
        // the share of a raid that catches it at q, `r` seconds before a raider gets there: by the cover it reaches
        // first among those that hold. It runs for cover from the moment the raid shows (`warning`: the seconds between
        // a raid coming into our sight or radar round q and its first shot), or from now if the raid is nearer than
        // that; caught for the part of its walk back still left when the raid fires. Read as the walk's share of `r`
        // (`bk / r`), the commander 4 s from its own Bot Lab with their nearest Grunt 2,070 off read `caught=0.15`
        // against a 150,727 stake: a Solar at home `com_risk=2926 face=-3156` while energy was short, the commander
        // sent to an extractor 1,250 out instead, and energy stalled at 5:06 (sim gate 2026-12-11 f=8461)
        // `r` comes in moved `after` seconds nearer, which says whether the raid is there by then (`exposure`); the warning
        // is what the raid gives from now (`raid_warned`)
        let caught_at = |q: &Vec3, r: f32| {
            let warned = raid_warned(r, after, self.warning(*q, b.los, &their_ground));
            caught_by(warned, cover.iter().map(|(h, p)| (*h, self.nearest_secs(b, p, *q))))
        };
        // two raids, each met as what it is: the one not seen, from their base (`ready`, the way from there), as many
        // as they can have sent by then (`raid_by`); and those in our sight or radar now, which are who they are. Read
        // as one - the nearest seen unit's seconds with the unseen raid's numbers - one Rascal in our base at 4:39-7:52
        // made every site off the home point `caught=1.00` against a raid the commander loses (`hold=0.04`), and the
        // commander, which kills a Rascal alone, built only what the fallback carried out, 5:00-11:00 (v1a40 replayed
        // f=8941: a Solar 280 from home `com_risk=5889 ... reach=3 caught=1.00`, every extractor `v=-60687` and
        // below; the same-map winners' commanders put up 3-6 buildings a minute there, runs/replays.db)
        let fastest = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| !d.flies)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        // (kind, where, how far it shoots, its speed; a tower's speed is 0, how far it may be from there), as `foe_reach`
        // reads them
        let seen: Vec<(i32, Vec3, f32, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar || self.def(e.def).is_some_and(|d| !d.mobile))
            .filter_map(|e| {
                self.def(e.def)
                    .filter(|d| d.is_armed() && (!d.mobile || !d.builder || d.commander))
                    .map(|d| {
                        let unsure = if d.mobile { e.uncertainty(&self.defs, g.frame, fastest) } else { 0.0 };
                        (e.def, e.pos, self.world.reach(e.id, d) + unsure, if d.mobile { d.speed } else { 0.0 }, unsure)
                    })
            })
            .collect();
        let (mw, mh) = g.map_size();
        // those of them that can be at `q` within `t` seconds, each with the chance it is met by a commander that sweeps
        // `ground` till then: it is somewhere on the ground it can have walked by then, as `raid_met` reads those not
        // seen; a tower is where it is
        let seen_by = |q: &Vec3, t: f32, ground: f32| -> Vec<(f32, i32)> {
            seen.iter()
                .filter(|x| (x.1.d2(q) - x.2).max(0.0) <= x.3 * (t + after))
                .map(|x| (super::est::raid::chance_met(ground, b.los, x.4 + x.3 * (t + after), mw * mh), x.0))
                .collect()
        };
        let mine = [(def, 1.0)];
        let won_alone = |them: &[(i32, f32)]| {
            if them.is_empty() {
                1.0
            } else {
                super::army::share(self.force_of(&mine, them).strength(), self.force_of(them, &mine).strength())
            }
        };
        // the raid not seen: from their base, or their fighters already out of it and out of our sight, which `raid_by`
        // below stands at the site (`unseen_from`). Timed from their base alone, a 70 s walk to a 43-metal wreck read
        // `risk=29` of 130,974 and the commander was shot there by a Shiva never seen (sim seed_od9_2 f=41211-43074)
        let first = self.their_first();
        let far_at = |q: &Vec3| self.raid_home(*q, ready, raider).min(self.unseen_from(g, *q, first)) - after;
        let near_at = |q: &Vec3| self.foe_reach(g, *q) - after;
        let (r_far, r_near) = (far_at(&pos), near_at(&pos));
        let reach = r_far.min(r_near);
        let caught = caught_at(&pos, reach);
        // the way there too: the walk passes points nearer their side than the site, each reached `t` seconds in;
        // where a raider gets there first the commander is caught on the way. Priced at the site alone, the walk
        // to a Converter on the shelf beside our base read `com_risk=338` while the only path up ran by BARb's
        // base; the commander died there on its third trip, our army 2-4x theirs (rs204 f=30555
        // `convert:armmakr@2568,1080 t=169`, at (580,256) f=32475, dead to a Brute at (520,563) 18:57)
        // the ground it sweeps in `secs` where the unseen raid can already be: all within its sight, at the pace the two
        // close. A raid that can be anywhere is met by the share of its ground swept (`raid_met`), not at every place
        let swept = |secs: f32, own: f32| 2.0 * b.los * raider.hypot(own) * secs.max(0.0);
        let route = self.walk_route(g, b.path_type, from, pos, b.build_distance);
        let pts = route.len();
        // no path given (already there, or none found): the straight walk, as `route_fire` reads it
        let route = if pts >= 2 { route } else { vec![from, pos] };
        let mut walked = 0.0f32;
        let mut on_way = 0.0f32;
        for w in route.windows(2) {
            walked += w[0].d2(&w[1]);
            // along: `route` is the ground's way (`walk_route`), or the line where it stands already there
            let t = walked / b.speed.max(f32::EPSILON);
            // those in sight first: who they are is known, and what the commander wins alone against them is its own
            let rn = near_at(&w[1]);
            // (the way back is looked at only where the raid can be there by then)
            let there = exposure(rn, t);
            let xn = if there > 0.0 { there * caught_at(&w[1], rn) } else { 0.0 };
            if xn > on_way {
                on_way = on_way.max(xn * worst_met(seen_by(&w[1], t, swept((t - rn).min(t), b.speed)), |x| 1.0 - won_alone(x)));
            }
            let r = far_at(&w[1]);
            // the seconds of the walk so far that it can be there: the most it can be met, before who they are is asked
            let x = if r < t { caught_at(&w[1], r) } else { 0.0 };
            if x <= on_way {
                continue;
            }
            // - and on the way it fights alone: the army's share (`whole`, 0.96 with ours 2-4x theirs) is won where
            // the army stands, not on a path through their side (rs204: `com_risk=812` with way=1.00 at f=30555)
            let them = self.raid_by(g, w[1], t + after, self.their_first());
            let met = self.raid_met(g, w[1], t + after, &them, swept((t - r).min(t), b.speed), b.los);
            on_way = on_way.max(x * met * (1.0 - won_alone(&them)));
        }
        // - and at the site it stands with the army's share or its own against what can come there by the job's end,
        // the better of the two: any raid read as one it loses, one Rascal-class raider 1.4 s off kept it from a Sentry
        // at our base it would have won alone (`com_risk=303945 hold=0.73 reach=1.4 caught=1.00`, rs247 f=4200)
        let them = self.raid_by(
            g,
            pos,
            // along: the same way's length (`walk_route`)
            walked / b.speed.max(f32::EPSILON) + busy + after,
            self.their_first(),
        );
        let alone = won_alone(&them);
        // along: the same way's length (`walk_route`)
        let t_site = walked / b.speed.max(f32::EPSILON) + busy;
        // the seconds of the job the unseen raid can be there, and the chance it is
        let met = self.raid_met(g, pos, t_site + after, &them, swept((busy - r_far).min(busy), 0.0), b.los);
        let at_site = ((1.0 - hold.max(alone)) * met * caught_at(&pos, r_far))
            // (those in sight are met there by the same chance, over the seconds of the job they can be there)
            .max(
                worst_met(seen_by(&pos, t_site, swept((busy - r_near).min(busy), 0.0)), |x| 1.0 - hold.max(won_alone(x)))
                    * exposure(r_near, busy)
                    * caught_at(&pos, r_near),
            );
        let risk = stake * at_site.max(on_way);
        (risk, on_way, pts, reach, caught)
    }

    /// `com_risk` less what the commander risks standing where it is for the same time: idle is a choice too, and where
    /// the commander stands it is caught whether it builds or not. Counted as 0, a commander out in the middle read every
    /// job home as the walk's risk alone and stayed there idle: gate18 f=13846 (7:41), u=8547 by (2968,1880), a Solar at
    /// home `com_risk=199949 way=0.56`, every job below zero, metal full 6:00-16:00 with builders idle. A job that takes it
    /// home is charged nothing for the walk; it is not paid for the safety (below)
    #[allow(clippy::too_many_arguments)]
    fn com_risk_rel(
        &self,
        g: &Game,
        b: &Def,
        def: i32,
        from: Vec3,
        pos: Vec3,
        busy: f32,
        stake: f32,
        hold: f32,
        rr: (f32, f32),
    ) -> (f32, f32, usize, f32, f32, f32) {
        let (risk, way, pts, reach, caught) = self.com_risk(g, b, def, from, pos, busy, stake, hold, rr);
        // the same seconds at `from`: the walk there and the job's
        let t = self.walk_own(b, pos, from, 0.0) + busy;
        let here = self.com_risk(g, b, def, from, from, t, stake, hold, rr).0;
        // - or walked home for them, which it can always do without any job: the safety home gives is the commander's
        // whatever it builds there, not the job's. Set against standing still alone, every job at home was credited with
        // home's safety, and a Hovercraft Platform on Comet Catcher that made nothing over our labs read `v=12989` on
        // `made=3706 kept=3706 com_risk=-14870` (gate21 19:49); 2 hover plants, 5 Bot Labs, 4 Vehicle Plants by 24:00
        // against the 1v1 winners' 3 labs by 15:00 (runs/replays.db 53 games)
        let stay = if from.d2(&self.home) > b.build_distance {
            let walk = self.walk_own(b, from, self.home, 0.0);
            here.min(
                self.com_risk(g, b, def, from, self.home, (t - walk).max(0.0), stake, hold, rr)
                    .0,
            )
        } else {
            here
        };
        // - and never below zero: a job is charged what it adds to the commander's risk, never paid for a risk it leaves
        // behind. The safety of another place is bought by walking there, which needs no building; paid to every job
        // that stands somewhere safer, it lifted jobs worth nothing above every real one: a Hovercraft Platform with
        // `made=0 kept=0` read `v=52100` on `com_risk=-91598 stay=91598` and was built (self38 f=38341-38851, 7 hover
        // plants and 17 labs by 30:00 against the 1v1 winners' 3 labs by 15:00, runs/replays.db). Danger where it stands
        // is the safety pass's (`safety`), which walks it out
        // - and what the job adds to its way home: the walk back from there less the walk back from here, which it has
        // to make whatever it does next. Set against standing still alone, a job of a few seconds was free wherever it
        // stood, each one a little farther out: team 1's commander took reclaims of 12-141 metal at the front from 11:21
        // on, `com_risk=0` each with a stake of 66,436-336,891, and was shot down among our Maces at (3318,2750), 3,300
        // from its home (sim idle51 f=20448-26265, the churn stop at 14:35). Over a chain of jobs these differences add
        // up to the whole way home from where the last one stands
        // - and the way home from the job is walked when the job ends, the raids nearer by then: priced as if it set out
        // now, the commander took a wreck 65 s out with the nearest foe 88 s from it (`foe=88 risk=0`), walked home with
        // that foe 16 s off, took the next wreck on the way as it stood nearer home than where it was, and was killed there
        // by seven Mortys (sim seed_od14_3 f=47133-49230, `[ANV-RECLAIM] ... (2763,436) ... walk=65 reclaim=7 foe=88`)
        let home = |p: Vec3, after: f32| {
            if p.d2(&self.home) > b.build_distance {
                self.com_risk_after(g, b, def, p, self.home, 0.0, stake, hold, rr, after).0
            } else {
                0.0
            }
        };
        let back = if pos.d2(&from) > 0.0 {
            (home(pos, self.walk_own(b, from, pos, 0.0) + busy) - home(from, 0.0)).max(0.0)
        } else {
            0.0
        };
        ((risk - stay).max(0.0) + back, way, pts, reach, caught, stay)
    }

    /// What a radar at `pos` reaching `r` adds by showing the commander the sites of its jobs as last weighed (`com_trips`),
    /// in the `left` seconds it stands: those in its reach that no eye of ours and no radar under way (`radars`) covers.
    // A radar was paid for the army it shows and for what our fighters keep, and nothing for the commander: with no army yet
    // it came second to an extractor at every pick (v1a90 f=4232: 25,988 against 26,353), and the first stood at 8:55 against
    // 3:20 for 99 of 107 1v1 winners (runs/replays.db). Of 425 foes met on trips priced safe that were not, and unseen as the
    // trip was picked, 40% stood within a radar's reach of the site (v1a87-v1a90). Its longer warning alone changes nothing:
    // a foe lost from sight can be at the site already (`reach=0`)
    pub(crate) fn eye_trips(&self, g: &Game, eco: &Eco, pos: Vec3, r: f32, left: f32, radars: &[(Vec3, f32)]) -> f32 {
        let trips = self.com_trips.borrow();
        if trips.is_empty() {
            return 0.0;
        }
        let Some(b) = self.world.own.values().find_map(|o| self.def(o.def).filter(|d| d.commander)) else {
            return 0.0;
        };
        let stake = self.at_stake(g, eco, b);
        let own = self.own_lists();
        let shown = |p: &Vec3| own.eyes.iter().chain(radars).any(|e| e.0.d2(p) <= e.1);
        let gains = trips
            .iter()
            .filter(|t| t.pos.d2(&pos) <= r && !shown(&t.pos))
            .map(|t| (seen_first(t.worth, t.risk, stake), t.busy))
            .collect();
        trips_in(gains, left)
    }

    /// What sending the builder `bid` to help at `pos` for `busy` seconds risks: 0 for all but the commander, whose death
    /// ends the game (`com_risk_rel`, as its builds are charged).
    // The helps - a lab, a frame, a repair, a builder guarded - carried no risk at all: with no job paying the commander
    // was sent to guard Construction Bot #5669 by their base, none of ours within 1,500 and 6 of theirs within 1,000,
    // and the game was lost there at 28:23 (sim vw4 f=49950-51068, our 427 units against 126)
    pub(crate) fn help_risk(&self, g: &Game, eco: &Eco, bid: i32, pos: Vec3, busy: f32) -> f32 {
        let Some((o, b)) = self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|b| (o, b))) else {
            return 0.0;
        };
        if !b.commander || self.setup.modoption("deathmode").is_some_and(|m| m != "com") {
            return 0.0;
        }
        let (_, raider, ready) = self.spot_hold(g);
        self.com_risk_rel(g, b, o.def, o.pos, pos, busy, self.at_stake(g, eco, b), self.com_hold(), (ready, raider)).0
    }

    /// The economy's state, metal and energy: 0 ok, 1 wasting (the room left fills within one slow update at the
    /// income not used), 2 stalling (the store can't cover one slow update of the demand beyond income). Read by the
    /// per-minute check (`[ANV-CHECK]`) and by a builder's plan: a plan made in one state is weighed again in another,
    /// as the prices it was made at (pM, pE) moved past what its order rested on
    pub fn eco_class(&self, g: &Game, eco: &Eco) -> (u8, u8) {
        let dt = SLOW as f32 / FPS;
        let one = |sto: f32, cur: f32, inc: f32, used: f32, dem: f32| {
            // strictly: a full store spending all it earns loses nothing (room 0, nothing unspent) and is not wasting;
            // `<=` read it as wasting, so one a hair below full and the same one full were two states (gate14 replayed
            // f=33136: `economy (0, 2) m=2000 ... foresaw (1, 2) m=2050`, a 16-job plan thrown away for the same job)
            if sto > 0.0 && sto - cur < (inc - used).max(0.0) * dt {
                1
            } else if cur < (dem - inc) * dt {
                2
            } else {
                0
            }
        };
        (
            one(eco.m_sto, eco.m_cur, eco.m_inc, g.usage(g.res_m), eco.dem_m),
            one(eco.e_sto, eco.e_cur, eco.e_inc, g.usage(g.res_e), eco.dem_e),
        )
    }

    /// What a waiting builder's pick reads that can change (`PickKey`)
    pub fn pick_key(&self, g: &Game, eco: &Eco) -> crate::brain::PickKey {
        let claims = self.claims.iter().fold(0u64, |h, c| {
            h.wrapping_mul(1_000_003)
                ^ (c.0 as u32 as u64) << 32
                ^ c.1.x.to_bits() as u64
                ^ (c.1.z.to_bits() as u64).rotate_left(16)
                ^ (c.2 as u32 as u64).rotate_left(48)
        });
        (self.wreck_gen, self.base_gen, self.world.enemy_gen, claims, self.eco_class(g, eco))
    }

    /// What a constructor's value over the spots reads (`memo::Forget::News`): the extractors, towers and labs of ours
    /// (each begun or done), the claims on extractor and tower sites, the builders' kept plans, the enemies known and the
    /// economy's class. Not the
    /// whole pick's key: every Solar begun or claimed moved it, and the news came at 31 of 39 picks (sim p4, vs113 tape,
    /// 4:00), each one every lab's constructors weighed again over every spot
    pub fn spot_news_key(&self, g: &Game, eco: &Eco, claims: bool) -> u64 {
        let counts = |def: i32| self.def(def).is_some_and(|d| !d.mobile && (d.is_mex() || d.is_armed() || d.factory));
        let mix = |h: u64, x: u64| (h ^ x).wrapping_mul(0x100_0000_01b3);
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        // a spot's news only our finished buildings: an unfinished one placed or let go is a claim made real, and its
        // frame neither holds a spot nor brings metal (v1a02 replayed 18:00-19:00: 4 of 12 changes of our buildings)
        for o in self.world.own.values().filter(|o| counts(o.def) && (claims || o.done)) {
            h = mix(h, (o.id as u32 as u64) << 1 | u64::from(o.done));
        }
        for c in self.claims.iter().filter(|c| claims && counts(c.0)) {
            h = mix(h, (c.0 as u32 as u64) << 32 ^ c.1.x.to_bits() as u64 ^ (c.1.z.to_bits() as u64).rotate_left(16));
        }
        let (a, b) = self.eco_class(g, eco);
        // the claims' news reads every enemy known and both stores' class; a spot's (no claims) only the armed enemies, all
        // its hold reads, and the metal's class: it reads energy only through its extractor's upkeep at the energy price,
        // which follows the demand against the income, not the store standing full. With both, the energy store crossing
        // full and back was 15 of a minute's 26 spot news (v1a02 replayed 19:00)
        // (a spot's metal class is the price's: whether metal binds over the jobs under way, `p_m` above 1, the one thing
        // a spot's value reads of it and what its cache is keyed by (`cv_spot_cache`'s face). By the store's state this
        // second, an empty store with demand twice the income read short and ok in turn as builders changed jobs: 10 of
        // a minute's 30 spot news, each 12 lab and constructor keys over ~40 spots, `cv.spot` 14,206 (v1a04 replayed
        // 39:00, m=0-20, income 144, demand 189-312))
        let (foes, a, b) =
            if claims { (self.world.enemy_gen, a, b) } else { (self.world.armed_gen, u8::from(eco.p_m > 1.0), 0) };
        // and their raiders that hit ours behind the front: the raid every spot there is weighed against (`raid_aimed`)
        let hit = (self.hit_book.0 as u64) << 32 | self.raiders_hit.len() as u64;
        // and the clock their raid comes by (`their_first` reads our plan's lab, `plan_lab`) and the army our plan forecasts
        // to meet it (`plan_held`), each set anew only when a plan is kept. Without the clock every spot's facts at 0:12
        // were those of frame 1, before any plan, when no raid could come (`arr=inf safe=1628`): the commander's opening
        // was searched against extractors no raid would reach, worth 101,364 each against 13,141 once read again with
        // their first fighter at 1:32 (sim gateN f=361, `arr=92 safe=78`)
        let clock = self.plan_lab.get().map_or(0, |t| t.to_bits() as u64);
        let army = self.plan_army.get().map_or(0, |(f, p, sp, _)| ((f.to_bits() as u64) << 32 | p.to_bits() as u64) ^ (sp.to_bits() as u64).rotate_left(17));
        // less the constructors our labs were given since (`plan_cons`): each one given is fewer fighters at every spot
        let army = self.plan_cons.borrow().iter().fold(army, |h, c| mix(h, (c.0.to_bits() as u64) << 32 | c.1.to_bits() as u64));
        // and, for the claims' news, each builder's kept plan (when it was made, the jobs left): a constructor's schedule
        // reads when each builder is free from its plan (`constructor_value_now`'s `frees`). Without it the plant's first
        // pick read the commander free at 0:00 from a stream valued before its 44-job plan (sim gateR f=3750, `frees=0`)
        let plans = if claims {
            self.plans.iter().fold(0u64, |h, (&id, p)| mix(h, (id as u64) << 40 ^ (p.frame as u64) << 8 ^ p.jobs.len() as u64))
        } else {
            0
        };
        mix(mix(mix(mix(mix(mix(h, foes), (a as u64) << 8 | b as u64), hit), clock), army), plans)
    }

    /// What a spot's hold reads (`memo::Forget::HoldNews`): their armed units known (`armed_gen`: one seen, lost or gone
    /// from sight) and our finished armed buildings (the towers over a spot). The rest of a spot's news reaches the hold
    /// only through the raid it is keyed by, or not at all (`memo::Forget::HoldNews`)
    pub fn hold_news_key(&self) -> u64 {
        let mix = |h: u64, x: u64| (h ^ x).wrapping_mul(0x100_0000_01b3);
        let armed = |def: i32| self.def(def).is_some_and(|d| !d.mobile && d.is_armed());
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for o in self.world.own.values().filter(|o| o.done && armed(o.def)) {
            h = mix(h, o.id as u32 as u64);
        }
        mix(h, self.world.armed_gen)
    }

    /// The tower an extractor was valued with (`Pick::pair`), as the builder's next job beside it. The extractor's value
    /// counted the tower's hold (`kept_t`), its metal (`guard_m`) and its build (`guard_s`), and only the extractor was
    /// ordered: v1a30-v1a32 chose `pair=armllt` 8, 11 and 2 times and built no Sentry all game, while the three Comet
    /// Catcher 1v1 winners put one within 300 of nearly every far extractor (18a2046b 25 by 10:00, 57d1df6a 12, ea25036b
    /// 10; `built` in runs/replays.db). None where an armed building of ours, standing, going up or ordered, reaches it
    fn pair_job(&self, g: &Game, bid: i32, j: &mut Pick) -> Option<(Pick, bool)> {
        let (t, secs, extra, held_t) = j.pair.take()?;
        let td = self.def(t)?;
        // the spot's hold read again now the extractor goes up: a plan's job keeps the pair it was valued with, and the
        // army our plan's labs make (`plan_held`) is known only once a plan is made. Valued at the first pick, before any,
        // the commander's extractor 95 s from their first raider paired a Sentry at 0:37 and another at 1:31, the energy
        // they cost not in the Solars, the plant at 2:19 and the first constructor's boost unpaid (sim gateR f=361
        // `held=0.00 pair=armllt held_t=0.98`; same-map winners: no tower before the plant, done at 1:09-1:21). A spot
        // our army holds as well as the tower would needs no tower
        if let (Some(b), Some(d)) = (self.world.own.get(&bid).and_then(|o| self.def(o.def)), self.def(j.def)) {
            let (whole, raider, ready) = self.spot_hold(g);
            let held = self.mex_facts_at(g, j.pos, b, d, ready, raider, whole).held;
            if held >= held_t {
                g.log(&format!(
                    "[ANV-PAIR] f={} {} by mex@{:.0},{:.0} not needed: held={held:.2} now, {held_t:.2} with it",
                    g.frame, td.name, j.pos.x, j.pos.z
                ));
                return None;
            }
        }
        let armed = |d: &Def| !d.mobile && !d.is_mex() && d.is_armed();
        let covered = self.world.own.values().any(|q| {
            self.def(q.def).is_some_and(|d| armed(d) && q.pos.d2(&j.pos) <= d.range_ground)
        }) || self.claims.iter().any(|c| self.def(c.0).is_some_and(|d| armed(d) && c.1.d2(&j.pos) <= d.range_ground));
        if covered {
            return None;
        }
        // beside the extractor on the side their raiders come from, clear of its ground (the extractor is not there yet,
        // and the nearest free ground to its spot is the spot), where its weapon reaches the extractor
        // (`footprint_half` is half a diagonal: a step of both along its longer side clears the two grounds at any angle)
        let mine = self.def(j.def).map_or(0.0, footprint_half);
        let off = mine + footprint_half(td);
        let (dx, dz) = (self.enemy_home.x - j.pos.x, self.enemy_home.z - j.pos.z);
        let to = dx.abs().max(dz.abs()).max(f32::EPSILON);
        let by = Vec3::new(j.pos.x + dx / to * off, j.pos.y, j.pos.z + dz / to * off);
        let found = self.site(g, t, by, td.range_ground);
        let Some(pos) = found.filter(|p| p.d2(&j.pos) > mine && p.d2(&j.pos) <= td.range_ground) else {
            g.log(&format!(
                "[ANV-PAIR] f={} no site for {} by mex@{:.0},{:.0}: searched from ({:.0},{:.0}), found {}",
                g.frame,
                td.name,
                j.pos.x,
                j.pos.z,
                by.x,
                by.z,
                found.map_or("none".to_string(), |p| format!("({:.0},{:.0}) {:.0} off", p.x, p.z, p.d2(&j.pos)))
            ));
            return None;
        };
        j.busy = (j.busy - secs).max(0.0);
        let safe = self.foe_reach(g, pos) >= j.busy + secs;
        g.log(&format!(
            "[ANV-PAIR] f={} {}@{:.0},{:.0} after mex@{:.0},{:.0} v={extra:.0} t={secs:.0}",
            g.frame, td.name, pos.x, pos.z, j.pos.x, j.pos.z
        ));
        let note = format!("[pair of mex@{:.0},{:.0}]", j.pos.x, j.pos.z);
        Some((Pick { def: t, pos, value: extra, face: extra, busy: secs, what: "tower", note, from: 0.0, pair: None, risk: 0.0 }, safe))
    }

    /// Gives builder `bid` the next job of its kept plan while nothing the plan rests on changed: its unfinished frame
    /// first, jobs another builder took skipped, the site moved to where the builder stands when the ground takes it.
    /// False when the plan is done or dropped (the builder is then weighed afresh), true when the plan gave the job
    fn follow_plan(&mut self, g: &mut Game, bid: i32) -> bool {
        // whether the plan's first job is the builder's own frame, come back to: never skipped as another builder's
        let mut back = false;
        // its last job's frame still standing unfinished: that job again, first (`Plan::issued`)
        if let Some((j, safe)) = self.plans.get(&bid).and_then(|p| p.issued.clone()) {
            let foot = self.def(j.def).map_or(0.0, |x| (x.xsize.max(x.zsize) * 8) as f32);
            // - at the frame's own place: a frame of the kind within a footprint of the job is not on its site. Sent back
            // to the planned site, the order fell on the Light Laser Tower beside it and was refused 10 times, the churn
            // stop (sim rc5b f=50731-51136: armbeamer planned at (1600,2400), frame #9190 at (1632,2400), LLT #9008 at
            // (1600,2400))
            let frame = self
                .world
                .own
                .values()
                .filter(|q| q.def == j.def && !q.done && q.pos.d2(&j.pos) <= foot)
                .min_by(|a, b| a.pos.d2(&j.pos).total_cmp(&b.pos.d2(&j.pos)))
                .map(|q| q.pos);
            let open = frame.is_some();
            let mut j = j;
            if let Some(at) = frame {
                j.pos = Vec3 { y: j.pos.y, ..at };
            }
            if let Some(p) = self.plans.get_mut(&bid) {
                p.issued = None;
                if open {
                    p.jobs.push_front((j.clone(), safe));
                }
            }
            back = open;
            if open {
                g.log(&format!(
                    "[ANV-PLAN] f={} u={bid} back to its frame: {}@{:.0},{:.0}",
                    g.frame,
                    self.def(j.def).map_or("?", |x| x.name.as_str()),
                    j.pos.x,
                    j.pos.z
                ));
            }
        }
        // a planned job another builder of ours has taken is still built, and its building is in the economy the plan
        // foresaw: the plan goes on with the job after it. Thrown away, it was searched again from nothing (gate06
        // replayed, 23:00-25:00: "its next site taken by another builder", 76 of 180 plans let go)
        while let Some((d, at)) = self.plans.get(&bid).and_then(|p| p.jobs.front()).map(|x| (x.0.def, x.0.pos)) {
            let foot = self.def(d).map_or(0.0, |x| (x.xsize.max(x.zsize) * 8) as f32);
            // - a claim ends when the frame goes up (`on_created`): from then on the other builder's job says it is being
            // built, and an extractor done on the spot that there is nothing left to build. Asked of the claims alone, a
            // Construction Bot was sent to the extractor another was building, 16 off its place, was refused by the
            // game's one-extractor-a-spot rule and stood idle (sim idle19 f=13936: #1253 to (5248,416), #1120's frame
            // #2485 at (5248,432), the idle stop at 7:46)
            // - an extractor's site is its whole patch, held by any extractor of ours about it, as the job search reads it
            // (`spot_open_in`) and the game refuses it: only one to go up on an older one's own place, to the bit, is an
            // upgrade. Asked for the same kind within a footprint, the Construction Vehicle #2051 was sent to a patch
            // with an Exploiter and an extractor of ours on it, 90 off the planned place, and stood idle (sim idle27
            // f=21407: cormex to (3808,4192), ours at (3904,4272) and (3744,4256), the idle stop at 11:56)
            let is_mex = |def: i32| self.def(def).is_some_and(|x| x.is_mex());
            let mex = is_mex(d);
            let patch = self.spots.iter().filter(|_| mex).map(|s| s.pos).min_by(|a, b| a.d2(&at).total_cmp(&b.d2(&at)));
            let (middle, reach) = patch.map_or((at, foot), |p| (p, foot.max(g.extractor_radius())));
            let lab = self.def(d).is_some_and(|x| x.factory);
            let begun = !back
                && self.world.own.iter().any(|(k, o)| {
                    let works = match o.job {
                        Job::Build { def, pos } if *k != bid => (def == d || mex && is_mex(def)) && pos.d2(&middle) < reach,
                        _ => false,
                    };
                    let here = o.pos.x == at.x && o.pos.z == at.z;
                    let held = mex && is_mex(o.def) && o.pos.d2(&middle) < reach && if o.done { o.def == d || !here } else { o.def != d };
                    // - and a lab of the kind done on its site is the planned one, built: a plan's lab job is the frame
                    // already up where there is one (`job_lab`), never a copy beside it as a second Solar is. Read as a
                    // site taken, the job was moved to free ground and a second lab of the kind begun there: the Bot Lab
                    // planned at (1296,2848) at f=7636 as a frame, finished by its own builder, ordered at (1168,2848)
                    // at f=8536 (sim cal9_9, the duplicate lab stop at 6:10; 7 of the 16 games cal9_1-16)
                    let stands = lab && o.done && o.def == d && o.pos.d2(&at) < foot;
                    works || held || stands
                });
            if !begun && !self.claims.iter().any(|c| c.2 != bid && (c.0 == d || mex && is_mex(c.0)) && c.1.d2(&middle) <= reach) {
                // a frame of the kind no builder works on stands on the site: finished where it stands. An order beside it
                // is refused by the ground or, an extractor's, by the same rule
                let left = self
                    .world
                    .own
                    .values()
                    .filter(|q| q.def == d && !q.done && q.pos.d2(&middle) < reach)
                    .min_by(|a, b| a.pos.d2(&at).total_cmp(&b.pos.d2(&at)))
                    .map(|q| q.pos);
                if let Some((p, j)) = left.zip(self.plans.get_mut(&bid).and_then(|p| p.jobs.front_mut())) {
                    j.0.pos = Vec3 { y: j.0.pos.y, ..p };
                }
                break;
            }
            if let Some(p) = self.plans.get_mut(&bid) {
                p.jobs.pop_front();
            }
            g.log(&format!(
                "[ANV-PLAN] f={} u={bid} skips {}@{:.0},{:.0}: another builder took it",
                g.frame,
                self.def(d).map_or("?", |x| x.name.as_str()),
                at.x,
                at.z
            ));
        }
        let Some(next) = self.plans.get(&bid).and_then(|p| p.jobs.front()).map(|x| (x.0.def, x.0.pos)) else {
            // every job given and its last done: the plan ends as it was made to, no news (`stale` counts news)
            if self.plans.remove(&bid).is_some() {
                self.plan_lost.remove(&bid);
            }
            return false;
        };
        // a job other than an extractor goes up where it was priced: its help, its danger and its worth are that place's.
        // Moved to wherever the builder stood, a Solar weighed at home at 6 s of work beside its Construction Turrets
        // (energy@6168,2696 b=6) was begun alone at the front, 47 s of work, and abandoned or shot down under the next foe
        // (sims idle46 f=21258 at (2088,3528), idle47 f=22368 at (2840,5544): the unfinished stops at 12:16 and 12:59)
        let reach_b = self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|d| d.build_distance));
        // (a lab keeps the site `lab_site` chose, its facing and door lane with it: searched again from the stand as a Solar
        // is, the Bot Lab went from (1488,3664) to (1296,3776), on the metal spot at (1256,3704) the plan's next job was,
        // sim op_x f=271 -> f=781 `its next site can't be built`)
        // - never a job whose frame of ours stands there: its site is taken by its own frame, and moved it began another
        // frame each time the builder came back to it (sim self161: 268 frames left at 0-2%, a Construction Turret's
        // `back to its frame` then `next as planned` at a new site, every 2-20 s)
        let framed = self.def(next.0).is_some_and(|d| {
            let foot = (d.xsize.max(d.zsize) * 8) as f32;
            self.world.own.values().any(|q| q.def == next.0 && !q.done && q.pos.d2(&next.1) <= foot)
        });
        if let Some(r) = reach_b.filter(|_| !framed && self.def(next.0).is_some_and(|d| !d.is_mex() && !d.factory)) {
            // - a planned site taken since (a lab and a Solar, vfy280 replayed f=1471, f=2521) is found again from that
            //   place, within the builder's reach of it; taken as a site search takes it (`site_holds`: claims, metal
            //   spots and lanes too), since the plan's place is the stand of the job before, bare where that job was
            //   skipped or refused (sims ia4 f=21318, hz2 f=43308)
            let open = self.site_holds(g, next.0, next.1);
            let p = if open { None } else { self.site(g, next.0, next.1, r + self.plan_stray(g, bid)) };
            // ground not read yet (`Game::wait_for`): the plan stands as it is and is followed when it is read
            if self.budget.cut() {
                return false;
            }
            if let Some(p) = p {
                // (what lies past the builder's reach of the planned place is walked: the job takes that much longer)
                let walk = self.world.own.get(&bid).and_then(|o| self.def(o.def)).map_or(f32::INFINITY, |d| self.walk_own(d, next.1, p, r));
                if let Some(j) = self.plans.get_mut(&bid).and_then(|p| p.jobs.front_mut()) {
                    j.0.pos = p;
                    j.0.busy += walk;
                }
            }
        }
        // a lab keeps its site (above), so a lab site that walls ground in among what went up since drops the plan: it is
        // planned again from a site searched now (sim self144: Bot Labs at (1648,3776) and (1488,3568) and the Advanced
        // Bot Lab at (1512,3800) went up from plans held from before their neighbours, each walling ground in)
        if self.def(next.0).is_some_and(|d| d.factory) && self.walls_at(g, next.0, next.1) {
            self.drop_plan(g, bid, "its lab site walls ground in now");
            return false;
        }
        let Some(plan) = self.plans.get(&bid) else {
            return false;
        };
        let eco = self.eco(g);
        // and a lab planned after the job that was to pay its energy is checked as its turn comes (`e_late`): begun on the
        // plan's word alone, what went otherwise since would empty the store. One whose frame stands is in the forecast
        // - and every other job the same, its draw from the second its builder gets there, as a fresh search tests it
        // (`jobs_of`). Asked of labs alone, the commander began a Radar Tower "next as planned" at 4:18 (166 energy a
        // second) and an extractor after it, half a second after that Radar Tower was refused another builder for 20
        // energy short at 7 s: the store 1,241 at 4:20, empty at 5:06, the stall stop gate (sim tw54 f=7741, f=7756,
        // f=7906)
        let broke = plan.jobs.front().filter(|_| !framed).and_then(|(j, _)| {
            let d = self.def(j.def)?;
            let (at, b) = self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|b| (o.pos, b)))?;
            let walk = self.walk_own(b, at, j.pos, b.build_distance);
            let secs = self.frame_secs(b, d, j.pos);
            // asked of the side's one energy decision (`e_decide`), from the second its builder gets there
            self.e_decide(g, bid, d.id, walk, 0.0, secs, d.cost_e, self.e_stands(g, d), false)
        });
        let class = self.eco_class(g, &eco);
        // the state its forecast had for now: the same test on the stores it foresaw at this second
        let sec = ((g.frame - plan.frame) as f32 / FPS) as usize;
        let foreseen = match &plan.path {
            Some(p) if sec < p.0.len().min(p.1.len()) => {
                // a store ahead of or behind its forecast by d, at a net flow of n a second, is the forecast's
                // trajectory d/n seconds off: the state anywhere in that span is the one it foresaw, not news (self10:
                // eight plans thrown away on "metal 0 where it foresaw 31-118", an empty store spending all it earns
                // either way, a few seconds early)
                // a store full in the forecast is full now, whatever its size: the forecast's grows with each building it
                // foresaw done (an extractor's 50 metal), and 2050 set against today's 2000 read as wasting while ours, full
                // and spending what it earns, read ok (gate14 replayed f=33136: a 6 s old plan of 16 jobs thrown away,
                // `economy (0, 2) m=2000 ... foresaw (1, 2) m=2050`, for the same job)
                // and at the size it had then: a store full at the forecast's 1100 is full, not 100 short of today's
                // 1200 (vs113 f=2491, the seeded winners' opening thrown away on `e=1200 where it foresaw e=1100`)
                let at = |k: usize| {
                    let mut e = eco.clone();
                    e.m_sto = p.2.get(k).copied().unwrap_or(eco.m_sto);
                    e.e_sto = p.3.get(k).copied().unwrap_or(eco.e_sto);
                    e.m_cur = p.0[k].min(e.m_sto);
                    e.e_cur = p.1[k].min(e.e_sto);
                    self.eco_class(g, &e)
                };
                // in whole steps of the forecast, rounded up: it moves a second at a time (sim::STEP), and a span under a
                // step cut to none asked the store to the frame (self29 f=541: `e=1060 where it foresaw (0, 1) e=1100 at
                // 18 s` at 60 energy a second, 0.7 s off; the plan that matched the winners' opener - three Solars, an
                // extractor, the lab at 53 s - was thrown away for the commander's walk to six far extractors, the lab at
                // 3:29)
                let span = |cur: f32, fore: f32, inc: f32, used: f32| {
                    ((fore - cur).abs() / (inc - used).abs().max(f32::EPSILON) / crate::brain::sim::STEP)
                        .ceil()
                        .min(p.0.len() as f32) as usize
                };
                let n = p.0.len().min(p.1.len());
                let near = |w: usize, pick: fn((u8, u8)) -> u8, want: u8| {
                    (sec.saturating_sub(w)..=(sec + w).min(n - 1)).find(|&k| pick(at(k)) == want)
                };
                let here = at(sec);
                // the store moves at what is earned less what is spent (the engine's usage), not less what is wanted: in an
                // energy stall the builders want 39.5 metal a second and spend what energy lets them, the store full and
                // rising (gate14 replayed f=32911: `m=2150 ... foresaw m=2129 at 8 s`, a 1 s span at inc - dem, 26 jobs
                // thrown away)
                let wm = span(eco.m_cur, p.0[sec], eco.m_inc, g.usage(g.res_m));
                let we = span(eco.e_cur, p.1[sec], eco.e_inc, g.usage(g.res_e));
                // and from our side: a store moving toward the forecast's and there within one step is on its trajectory,
                // whatever the forecast held a step before (self30 f=541: `e=1060` rising 60 a second to the `e=1100`
                // foreseen full since before 17 s - 0.7 s behind, read as news)
                // - within a step and the part of a second `sec` was floored by: the forecast is read at whole seconds of
                // the plan's age, so a plan 29.5 s old is set against its 29 s store, half a second of flow behind it
                // already (gate22 f=886: `e=1050 where it foresaw e=1100 at 29 s`, +47/s, 50 off against a one-step 47;
                // the winners' opener - extractor, Solar x3, lab at base - thrown away for a walk north, the lab at 3:30)
                let frac = (g.frame - plan.frame) as f32 / FPS - sec as f32;
                let reach = |cur: f32, fore: f32, inc: f32, used: f32| {
                    let net = inc - used;
                    (fore - cur) * net > 0.0 && (fore - cur).abs() <= net.abs() * (crate::brain::sim::STEP + frac)
                };
                // - and ours a step on (or back) at its own flow in the class the forecast had: a class is a band of the
                // store against our own size (full within a tick), so the store's distance to that band is the time off
                // the forecast, not its distance to the forecast's store. The forecast's energy full at its 1150 read as
                // 102 off where ours, 1048 of 1100 at +47 a second, was full a second on (v1a17 f=1006: `economy (0, 0)
                // m=725 e=1048 where it foresaw (0, 1) ... e=1150 at 21 s`, the plan v1a16 kept - Solars, the Bot Lab at
                // 1:58 - thrown away for a Hovercraft Platform at 1:03; 2.5 extractors at 5:00 against v1a16's 8.8)
                let stepped = |dir: f32| {
                    let t = (crate::brain::sim::STEP + frac) * dir;
                    let mut e = eco.clone();
                    e.m_cur = (eco.m_cur + (eco.m_inc - g.usage(g.res_m)) * t).clamp(0.0, eco.m_sto);
                    e.e_cur = (eco.e_cur + (eco.e_inc - g.usage(g.res_e)) * t).clamp(0.0, eco.e_sto);
                    self.eco_class(g, &e)
                };
                let (on, back) = (stepped(1.0), stepped(-1.0));
                let m = if near(wm, |c| c.0, class.0).is_some()
                    || reach(eco.m_cur, p.0[sec], eco.m_inc, g.usage(g.res_m))
                    || on.0 == here.0
                    || back.0 == here.0
                {
                    class.0
                } else {
                    here.0
                };
                let e = if near(we, |c| c.1, class.1).is_some()
                    || reach(eco.e_cur, p.1[sec], eco.e_inc, g.usage(g.res_e))
                    || on.1 == here.1
                    || back.1 == here.1
                {
                    class.1
                } else {
                    here.1
                };
                Some((m, e))
            }
            Some(_) => None,
            None => Some(plan.eco),
        };
        let mut moved: Option<Vec3> = None;
        let lab_new = self.labs_done.iter().find(|(l, f)| *f > plan.frame && !plan.labs_due.contains(l));
        // whether the reason found is about the plan's front job itself (its site, its reach, a foe at it) rather than the
        // whole plan (the economy, the binding input, the forecast, a lab)
        let mut front = false;
        let why = if let Some((t, short)) = broke {
            Some(format!("its next job would run {short:.0} energy short at {t} s"))
        } else if self.plan_lost.contains(&bid) {
            Some("a building lost on its ground or nearest it".to_string())
        } else if let Some((l, _)) = lab_new {
            Some(format!("a lab done it did not foresee (#{l})"))
        } else if plan.blind {
            Some(format!(
                "their clock set by its own lab: their first fighter at {:.0} s, weighed against the soonest {:.0} s",
                self.their_first(),
                self.their_first_physical()
            ))
        } else if !plan.e_binds && eco.p_e > eco.e_floor {
            // the other turn (priced binding, free now) only overvalued its energy jobs, which a stall's plan holds few of
            // and soon builds: weighed again at it too, self103 threw 245 plans away on it, each stall's end a search for
            // every builder
            Some(format!("energy binds since it was priced (pE={:.3}, floor {:.3})", eco.p_e, eco.e_floor))
        } else if plan.e_binds && !plan.m_binds && eco.p_e <= eco.e_floor && eco.p_m > 1.0 {
            // the binding input turned from energy to metal: not a stall's end (energy free, metal free: its energy jobs
            // soon built, self103), but each of its energy jobs now waits on the metal its extractors were priced too
            // low to bring
            Some(format!("metal binds where energy did when it was priced (pM={:.2}, pE={:.3})", eco.p_m, eco.p_e))
        } else if foreseen.is_none() {
            Some("past its forecast".to_string())
        } else if foreseen != Some(class) {
            // the stores against the forecast's, and the draw it was tested at: the feedback on the forecast (self09: six
            // energy stalls the commander's plan foresaw as fine, while sim_check read energy |err| 383)
            let (fm, fe) = plan.path.as_ref().map_or((-1.0, -1.0), |p| (p.0[sec], p.1[sec]));
            Some(format!(
                "economy {:?} m={:.0} e={:.0} where it foresaw {:?} m={fm:.0} e={fe:.0} at {sec} s (inc {:.1}/{:.0} dem {:.1}/{:.0})",
                class, eco.m_cur, eco.e_cur, foreseen.unwrap_or_default(), eco.m_inc, eco.e_inc, eco.dem_m, eco.dem_e
            ))
        } else if let Some((j, safe)) = plan.jobs.front() {
            front = true;
            let foot = self.def(j.def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
            let foe = self.foe_reach(g, j.pos);
            if super::place_refused(&self.refused.borrow(), j.def, &j.pos) {
                Some("its next job refused".to_string())
            } else if self
                .def(self.world.own.get(&bid).map_or(-1, |o| o.def))
                .is_some_and(|b| self.no_reach.iter().any(|(pt, p)| *pt == b.path_type && p.d2(&j.pos) <= b.build_distance))
            {
                // a site its move type was seen not to reach (`[ANV-STUCK]`, `no_reach`, the walk's own test) takes it
                // for ever: followed on, the Construction Vehicle #1133 was sent to the Solar at (776,2568) three times,
                // stuck 146-203 off each time, and nothing was built (sim hi1 f=15319-16459, the unfinished stop at 9:08)
                Some("its next site out of reach".to_string())
            } else if self.claims.iter().any(|c| c.2 != bid && c.0 == j.def && c.1.d2(&j.pos) <= foot) {
                Some("its next site taken by another builder".to_string())
            } else if *safe && foe < j.busy {
                Some(format!(
                    "a fighter of theirs reaches the next site in {foe:.0} s, before the job is done in {:.0} s",
                    j.busy
                ))
            } else if !self.world.own.values().any(|q| q.def == j.def && !q.done && q.pos.d2(&j.pos) <= foot)
                // an extractor built over a weaker one of ours has its place: the order goes where the old one stands,
                // to the bit (`mex_place`'s rule for BAR's `cmd_mex_denier`), and the ground under it reads taken
                && !self.world.own.values().any(|q| {
                    q.done
                        && q.pos.x == j.pos.x
                        && q.pos.z == j.pos.z
                        && self.def(q.def).zip(self.def(j.def)).is_some_and(|(a, b)| a.is_mex() && a.extracts < b.extracts)
                })
                && !g.can_build_at(j.def, j.pos, self.facing_for(j.def, j.pos))
                && {
                    // a site taken since the plan was made (a copy's, by the one before it, now standing) is found
                    // again from where it was, within the builder's reach of it: the job is the same, only its place
                    // moves. Refused there too, the plan is let go
                    let reach = self.def(self.world.own.get(&bid).map_or(-1, |o| o.def)).map_or(0.0, |b| b.build_distance)
                        + self.plan_stray(g, bid);
                    // - but an extractor's metal is at its spot: it has no other place, and the plan is let go. Moved as
                    // a building is, all 3 planned Moho Mines of sims vf1-12 were ordered beside the extractor they
                    // replace and refused by the gadget (vf4 f=40907, vf10 f=43638, idle stops at 22:46 and 24:16)
                    let fixed = self.def(j.def).is_some_and(|d| d.is_mex());
                    // (`d2` is the distance itself: tested against its square, the plant's Construction Turret planned at
                    // (1096,2296) was moved 1,460 off to (2536,2056) and guarded the plant from 1,639 away, never helping;
                    // 16 of the 73 turret guards of sims hx0-4 out of reach, the metal store full 5:00-15:00, hx1 f=9229)
                    match self.site(g, j.def, j.pos, reach).filter(|_| !fixed).filter(|p| p.d2(&j.pos) <= reach + foot) {
                        Some(p) => {
                            moved = Some(p);
                            false
                        }
                        None => true,
                    }
                }
            {
                Some(format!(
                    "its next site can't be built ({}:{} at {:.0},{:.0})",
                    j.what,
                    self.def(j.def).map_or("?", |d| d.name.as_str()),
                    j.pos.x,
                    j.pos.z
                ))
            } else {
                None
            }
        } else {
            Some("done".to_string())
        };
        // ground not read yet refuses nothing: the plan is judged again as it stands when it is read
        if self.budget.cut() {
            return false;
        }
        if let Some(w) = why {
            // the builder's own frame, come back to, is finished before what the plan held after it is weighed again: its
            // metal is in it, and a reason about the whole plan says nothing against it. Dropped with the plan, the
            // commander's extractor frame at (1856,1888), left for a rescue that ended 150 frames on, was given up when the
            // plan read `stale: economy`, the commander sent to an Energy Converter instead, the frame never finished
            // (sim shot50 f=6255-6678, the unfinished stop at 3:59). A reason about the frame itself drops it with the rest
            let frame = self.plans.get(&bid).and_then(|p| p.jobs.front().cloned()).filter(|_| back && !front);
            self.drop_plan(g, bid, &w);
            if let Some((j, _)) = frame {
                self.plan_was.remove(&bid);
                g.log(&format!(
                    "[ANV-PLAN] f={} u={bid} its frame finished first: {}@{:.0},{:.0}",
                    g.frame,
                    self.def(j.def).map_or("?", |d| d.name.as_str()),
                    j.pos.x,
                    j.pos.z
                ));
                return self.issue_job(g, bid, j);
            }
            return false;
        }
        if let Some((p, j)) = moved.zip(self.plans.get_mut(&bid).and_then(|x| x.jobs.front_mut())) {
            j.0.pos = p;
        }
        // a wreck can have fallen since the wrecks were weighed: weighed again then, and one that pays more a second than
        // the next job sends the builder to the full pick, which reclaims it
        let Some((j, _)) = self.plans.get(&bid).and_then(|p| p.jobs.front().cloned()) else {
            return false;
        };
        let rate = j.value / j.busy.max(f32::EPSILON);
        let wg = self.wreck_gen;
        if self.plans.get(&bid).is_some_and(|p| p.wreck_gen != wg) {
            let at = self.world.own.get(&bid).map_or(Vec3::default(), |o| o.pos);
            // set against the plan's paying jobs, this one and those after it: the least of them a second is the floor,
            // and the floor is kept as the most when nothing beats it (as in `jobs`)
            let floor = self.plans.get(&bid).map_or(0.0, |p| {
                p.jobs
                    .iter()
                    .filter(|x| x.0.value > f32::MIN_POSITIVE)
                    .map(|x| x.0.value / x.0.busy.max(f32::EPSILON))
                    .fold(f32::INFINITY, f32::min)
            });
            let floor = if floor.is_finite() { floor } else { 0.0 };
            let r = self
                .reclaim_best(g, &eco, bid, at, 0.0, &[], floor)
                .map(|x| x.2 / x.3.max(f32::EPSILON))
                .or((floor > 0.0).then_some(floor));
            // wrecks not read yet: looked at when they are
            if self.budget.cut() {
                return false;
            }
            if let Some(p) = self.plans.get_mut(&bid) {
                p.wreck_gen = wg;
                p.wreck_rate = r;
            }
        }
        // a decision carried out (its value the least there is: `jobs`) is not outbid by a wreck
        if j.value > f32::MIN_POSITIVE && self.plans.get(&bid).and_then(|p| p.wreck_rate).is_some_and(|r| r > rate) {
            // the wrecks go first and the plan waits for them: it was weighed without them, and they only add metal
            let at = self.world.own.get(&bid).map_or(Vec3::default(), |o| o.pos);
            // only one paying more than this job a second is taken: the search starts there
            let w = self.reclaim_best(g, &eco, bid, at, 0.0, &[], rate);
            if self.budget.cut() {
                return false;
            }
            if let Some(w) = w.filter(|w| w.2 / w.3.max(f32::EPSILON) > rate) {
                let (spent, left) = self.reclaim_run(g, &eco, bid, w, Some((rate, j.what)));
                if let Some(p) = self.plans.get_mut(&bid) {
                    // its forecast's clock stands still while the wrecks come in
                    p.frame += (spent * FPS) as i32;
                    p.wreck_rate = left;
                }
                self.search_end(bid, "reclaim");
                return true;
            }
            if let Some(p) = self.plans.get_mut(&bid) {
                p.wreck_rate = None;
            }
        }
        // a constructor of ours in a lab's yard finished first where that is worth more than the seconds the next job waits
        // for it: the plan was made when the store could not pay the help, and followed on it never asked again (sim tw47
        // f=2837 `short=1`, the Solar done at f=3136 and the commander off to an extractor, our first constructor built by
        // the plant alone to f=3375; the same-map winners' commanders stood at the plant for theirs, done 1:31-1:46). Its
        // own frame comes first: it decays while nobody builds it
        // - this is all a constructor begun at a lab brings: one job more, weighed here against the plan's next, and the
        // plan waits for it. The jobs it takes once it is out are skipped above. The plan was thrown away for each one
        // instead, and searched from nothing its second job stayed second: 1,076 plans in the 16 games cal6_1-16, the
        // Radar Tower planned next given up for an extractor 88 times (cal6_5 f=4307, f=5597), no radar by 3:36 in 6
        // (owner, 2026-12-09: "how do you make a decision and then drop it")
        if !back {
            let help = self.assist_lab(g, &eco, bid, j.busy, Some(&j), &[], true);
            if self.budget.cut() {
                return false;
            }
            if let Some(h) = help.as_ref().filter(|h| h.ctor && h.short <= 0.0 && h.over > 0.0) {
                if let Some(p) = self.plans.get_mut(&bid) {
                    // the plan waits for it, as for the wrecks above
                    p.frame += (h.secs * FPS) as i32;
                }
                self.give_help(g, bid, h, Some((j.value, j.busy)));
                return true;
            }
            // and a help refused here, with its inputs, as the pick logs one: the commander followed its plan past the
            // plant's first Construction Vehicle with no line saying why (sim ln4 1:03-1:38, the boost stop gate)
            if let Some(h) = help.filter(|h| h.v > 0.0) {
                g.log(&format!(
                    "[ANV-ASSIST] f={} u={bid} lab #{} v={:.0} over={:.0} under the planned v={:.0} t={:.0} {}",
                    g.frame, h.lab, h.v, h.over, j.value, j.busy, h.note
                ));
            }
        }
        // the tower beside it is sought before the job leaves the plan: its ground not read yet, the plan stands as it is
        let mut j = j;
        let tower = self.pair_job(g, bid, &mut j);
        if self.budget.cut() {
            return false;
        }
        let left = self.plans.get_mut(&bid).map_or(0, |p| {
            p.issued = p.jobs.pop_front();
            p.jobs.len()
        });
        self.plan_next.remove(&bid);
        if let Some(tw) = tower {
            if let Some(p) = self.plans.get_mut(&bid) {
                p.jobs.push_front(tw);
            }
        }
        g.log(&format!(
            "[ANV-PLAN] f={} u={bid} next as planned: {}:{}@{:.0},{:.0} v={:.0} t={:.0}, {left} left",
            g.frame,
            j.what,
            self.def(j.def).map_or("?", |d| d.name.as_str()),
            j.pos.x,
            j.pos.z,
            j.value,
            j.busy
        ));
        // (a plant given a constructor later in this round weighs it against this job: `help_given`)
        self.plan_stepped.push(bid);
        self.issue_job(g, bid, j);
        true
    }

    /// The constructor a plant was given in this round, weighed by a builder whose plan stepped to its next job earlier in
    /// the same round, its order still held to the split (`plan_stepped`): the help where it is worth more than that job,
    /// as `follow_plan` weighs it at a step, and the job back to the plan's front. The plants choose after the builders
    /// are priced (`next_phase`), so a constructor given in a step's round was weighed only at the next step: the
    /// commander went to an extractor in the frame the Vehicle Plant was given its first Construction Vehicle, the help
    /// was asked 24 s on, and the vehicle was done alone at 1:55 (sim yj1 f=2641-3723; the boost stop in all ten games
    /// yi0-4, yj0-4; the same-map winners' commanders at the plant for their first, done 1:31-1:46)
    pub(crate) fn help_given(&mut self, g: &mut Game, bid: i32) {
        let Some(j) = self.plans.get(&bid).and_then(|p| p.issued.as_ref()).map(|i| i.0.clone()) else {
            return;
        };
        // still on that job, nothing else having taken it since
        if !self.world.own.get(&bid).is_some_and(|o| matches!(o.job, Job::Build { def, pos } if def == j.def && pos.d2(&j.pos) <= 1.0)) {
            return;
        }
        let eco = self.eco(g);
        let help = self.assist_lab(g, &eco, bid, j.busy, Some(&j), &[], true);
        if self.budget.cut() {
            return;
        }
        let Some(h) = help.filter(|h| h.ctor && h.short <= 0.0 && h.over > 0.0) else {
            return;
        };
        // the job's order, held to the split, is never sent; its energy drawn this round and its claim are let go, and the
        // job goes back to the plan's front, which waits for the help as at a step
        g.acts.borrow_mut().retain(|a| !(a.u == bid && a.from == Some("job")));
        self.e_round.borrow_mut().1.retain(|x| x.0 != bid);
        self.claims.retain(|c| c.2 != bid);
        if let Some(p) = self.plans.get_mut(&bid) {
            if let Some(i) = p.issued.take() {
                p.jobs.push_front(i);
            }
            p.frame += (h.secs * FPS) as i32;
        }
        if let Some(o) = self.world.own.get_mut(&bid) {
            o.job = Job::None;
            o.spend = 0.0;
        }
        *self.eco_at.borrow_mut() = None;
        self.give_help(g, bid, &h, Some((j.value, j.busy)));
    }

    /// A lab's help given to the builder (`Brain::assist_lab` weighed it over `lead`, the job it was to do: worth and
    /// seconds): the order and the job it stands for, or nothing where another part holds the builder for more (`take`)
    fn give_help(&mut self, g: &mut Game, bid: i32, help: &super::jobs::nano::LabHelp, lead: Option<(f32, f32)>) {
        let super::jobs::nano::LabHelp { lab, unit, v, note, .. } = help;
        // a lab with another unit queued after the one in its yard is guarded, one order for them all, as a player helps a
        // plant that goes on making: the repair ends with each unit. Mended one by one, a Construction Vehicle was sent 13
        // repairs in 29 s, each new Construction Aircraft of Aircraft Plant #1749 (sim gate, #8532 f=48723-50462, the
        // churn stop at 28:02)
        let unit = unit.filter(|_| g.unit_order_count(*lab) <= 1);
        let to = unit.unwrap_or(*lab);
        g.log(&format!(
            "[ANV-ASSIST] f={} u={bid} lab #{lab} v={v:.0} over the lead {} {note}",
            g.frame,
            lead.map_or("none".to_string(), |l| format!("v={:.0} t={:.0}", l.0, l.1))
        ));
        // only over a task held by another part worth less (`take`)
        if !self.take(g, bid, "job", *v) {
            return;
        }
        // over a job of its own, the help ends where it was weighed to (`help_end`); weighed again while it runs, the end
        // stands
        if lead.is_none() {
            self.help_end.remove(&bid);
        } else {
            let end = g.frame + (help.secs * FPS) as i32;
            self.help_end.entry(bid).or_insert(end);
        }
        // the builder it counts on to take the job it puts off is booked for it till the help ends (`counted_on`)
        if let Some(t) = help.taker {
            let end = g.frame + (help.secs * FPS) as i32;
            let e = self.counted_on.entry(t).or_insert(end);
            *e = (*e).max(end);
        }
        self.counted_on.retain(|_, end| *end > g.frame);
        // a builder already guarding this lab is not told again: the repeat reset its queue each time the pick came round,
        // 10 guards of Bot Lab #1028 to the commander in 50 s (sim ch1 f=2011-4501, the churn gate's first catch)
        if self.world.own.get(&bid).is_some_and(|o| matches!(o.job, Job::Assist(l) if l == to)) {
            return;
        }
        if self.chain(g, bid, "job") {
            // the constructor itself is mended, an order that ends with it; a guard never ends, and went on drawing for the
            // plant's next unit (wr1 f=3060-3182, the store empty to 1:49)
            match unit {
                Some(u) => g.repair(bid, u, 0),
                None => g.guard(bid, *lab, 0),
            };
        }
        if let Some(o) = self.world.own.get_mut(&bid) {
            o.job = Job::Assist(to);
            o.job_frame = g.frame;
        }
    }

    /// A plan let go, and why (`[ANV-PLAN] ... stale`): the count of these against the jobs followed is the feedback on
    /// how long a plan holds
    fn drop_plan(&mut self, g: &Game, bid: i32, why: &str) {
        self.plan_lost.remove(&bid);
        if let Some(p) = self.plans.remove(&bid) {
            if let Some((j, _)) = p.jobs.front() {
                let kind = why.split([',', '(']).next().unwrap_or(why).trim().to_string();
                self.plan_was.insert(bid, (kind, j.def, j.pos));
            }
            g.log(&format!(
                "[ANV-PLAN] f={} u={bid} stale: {why}, {} jobs left, made at f={}",
                g.frame,
                p.jobs.len(),
                p.frame
            ));
        }
    }

    /// Seconds before an enemy fighter we know of can have p in its reach: the nearest of those remembered, from where
    /// it was last seen less the ground it may have covered since (rs073: 5 Brutes and a Reaper 300 from the
    /// commander's extractor while the job's risk read only their base, `safe=2 risk=0`).
    /// The raise builder `bid` is on (its `Job::Reclaim` a wreck it raises): energy/s drawn, seconds, the place and the
    /// reach it works from. What a wreck raises into is read once per wreck
    fn raise_draw(&self, g: &Game, bid: i32) -> Option<(f32, f32, Vec3, f32)> {
        let o = self.world.own.get(&bid)?;
        let Job::Reclaim(p) = o.job else { return None };
        let &(_, f) = self.raising.get(&bid)?.iter().find(|r| r.0.d2(&p) <= f32::EPSILON)?;
        let d = self.def(o.def).filter(|d| d.rez_speed > 0.0)?;
        let u = self.def(g.feature_rez_def(f)).filter(|u| u.build_time > 0.0)?;
        let secs = u.build_time / d.rez_speed;
        Some((u.cost_e * self.defs.rez_e / secs, secs, p, d.build_distance + u.radius))
    }

    /// The armed of theirs `foe_reach` counts, each as (where, the gap it closes at once: its reach and what we don't know
    /// of where it is, its speed; 0 for a tower): read once for many places. Read again for each, a lab's wreck fills
    /// went through all 1,127 of theirs for each of 240 cells, 25,655 times a minute, 22 ms of 50-60 ms frames (g8v8b t0
    /// replayed, 19:00-22:00, `cv.foe`)
    pub(crate) fn foes_reaching(&self, g: &Game) -> Vec<(Vec3, f32, f32, i32)> {
        self.foes_armed(g).into_iter().map(|(id, at, reach, speed)| (at, reach, speed, id)).collect()
    }

    /// `foes_reaching` with each one's kind first (`raid_tours` asks what it can kill)
    fn foes_armed(&self, g: &Game) -> Vec<(i32, Vec3, f32, f32)> {
        let fastest = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| !d.flies)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        self.world
            .enemies
            .values()
            // only those in sight or on radar now: one remembered long ago may be anywhere in a disc that grows with
            // the time since, and soon covers the base itself (rs076: every commander job, a converter at home as a
            // radar 1700 out, read `com_risk=23379` from 10:55, and it built nothing of its own after); the unseen are
            // the raid from their base above. A building stays where it was seen, as a player keeps its ghost on the
            // map: dropped once out of sight, a Cortex Exploiter our scout saw at 4:47 stopped counting and a Sentry was
            // sited 384 from it, inside its 435 reach; the frame died every 14 frames, 2,272 times 12:20-30:00, its
            // Construction Bot rebuilding it to the end (sim self92 f=22201, `[ANV-HEARD] corexp at (4160,2832)`)
            // And one that stood still when last seen is taken to stand there until one of ours looks at the place, as a
            // player does: it holds what its weapons reach and comes for nothing. Forgotten as it left the radar, the
            // Gator #1295 parked at (3941,218) from f=16500 to past 19470 read as `rh=inf risk=0` at the spot (3824,256)
            // beside it, 347 frames after it had turned the same Construction Vehicle back from there (sim cal22_4
            // f=18811 and f=19158, #1763: four builds ordered, none finished, the unfinished stop at 10:49)
            .filter(|e| self.world.stands(e, &self.defs))
            .filter_map(|e| {
                self.def(e.def)
                    .filter(|d| d.is_armed() && (!d.mobile || !d.builder || d.commander))
                    .map(|d| (e, d))
            })
            .map(|(e, d)| {
                // a tower never comes, but where it reaches it is there already: a wreck under its guns read as safe
                // while only the mobile were counted
                if !d.mobile {
                    return (d.id, e.pos, self.world.reach(e.id, d), 0.0);
                }
                // unseen and standing (above): where it was, for as long as nobody has looked
                if !e.los && !e.radar {
                    return (d.id, e.pos, self.world.reach(e.id, d), 0.0);
                }
                // seen standing: where it stands, over its reach, until it moves (a move ends `stood`, and the plans read
                // it again). Sent on its tour as one walking, the Gator #1141 standing at (1340,3270) 5970-6120 read as
                // 15 s from the extractor at (1872,1904), 1,490 off, and as gone 48 s from the spot beside it at
                // (1200,3328), where it had just killed ours: the Construction Vehicle #1133 was sent there, the frame
                // shot, and 4 builds ordered in 33 s, none finished (sim js4 f=6318-7294, the unfinished stop at 4:03)
                if e.stood() {
                    return (d.id, e.pos, self.world.reach(e.id, d), 0.0);
                }
                (d.id, e.pos, self.world.reach(e.id, d) + e.uncertainty(&self.defs, g.frame, fastest), d.speed.max(f32::EPSILON))
            })
            .collect()
    }

    /// Seconds until a raider of theirs we see comes to `p`, going to what of ours stands nearest to it first and killing
    /// each on its way (`raid_tours`): `p` is its turn once it is nearer than the next of our buildings. `foe_reach` is when
    /// one could be there at the soonest, and one Grunt can be anywhere soonest but not everywhere: with a single one at
    /// (2907,3310) every open spot from (1968,3296) to (4928,1776) read `held=0.76-0.97 frame=0.00 kept=0`, so builders took
    /// Solars worth nothing and 3-4 extractors were ordered 3:40-7:00 (sim tw5 f=7081), 7-10 standing at 6:00 against the
    /// 14-16 of the same-map winners (57d1df6a, 18a2046b, ea25036b). What their raiders killed was among the three
    /// nearest to them 10 s before in 137 of 202 trips, of about 60 buildings (sims wa1-8, wb1-8, to 12:00)
    /// `from`: the seconds until something of ours stands at `p`. Before that there is nothing there to come to: the raider
    /// goes on along its way, and turns to `p` from where it is by then. Asked without it, every spot whose turn came
    /// before the builder did read as a raider waiting on the empty ground: one Gator left every extractor on the map at
    /// `held=0.84-0.99 frame=0.00 kept=0`, 26 s away too, and metal stood at 11-14 a second from 3:00 to 9:00 (sim wk4
    /// f=6526-7218, 8 extractors at 8:00; the same-map winners 18-23)
    /// `with`: where the builder that would stand there is now. A raider it is nearer to than the next of our buildings goes
    /// after the builder, and is at `p` with it, or as soon as it can walk there. Sent on to our buildings alone, the Rover
    /// #1393 that followed the Construction Vehicle #1252 from (672,5312), 64-130 behind it, read as gone: `frame=1.00
    /// risk=0` on the very ground it had shot the last frame down on 11 s before (sim wm3 f=9956-10278, the unfinished
    /// stop at 5:42). None for a builder a lab has yet to make (`weigh_spot`): there is nothing to go after
    pub(crate) fn raid_turn(&self, g: &Game, p: Vec3, from: f32, with: Option<Vec3>) -> f32 {
        // (a raid from their base is kept under when it is ready and its speed, `raid_come`; those we see under none)
        let tours = match self.kept(&self.tour_cache, &(0, 0)) {
            Some(t) => t,
            None => {
                // only those that fire on the ground: what comes to `p` comes for a building or the builder at it. An
                // anti-air bot counted, the Crasher (corcrash, `range_ground` 0) was the raid that came first to 1,245 of
                // the 1,640 sites read as raided the moment the builder stood there (sim shot65 to 24:00, `rw=corcrash/0/
                // ../chase`), a Moho at home among them (`armmoho@1344,2752 frame=0.08 kept=35/418 rt=7 tt=7`, gate sim
                // f=28937), and metal short was decided and dropped 79 times by the commander alone (gate sim 12:41-23:38). The kind's
                // ground range, not the reach the world keeps: by that the Flak and the Slasher (corsent, corah) still came first
                // to 336 (sim shot66)
                let foes: Vec<_> = self.foes_armed(g).into_iter().filter(|f| self.def(f.0).is_some_and(|d| d.range_ground > 0.0)).map(|f| (f, 0.0)).collect();
                let mut tours = self.raid_tours(g, foes);
                // one gone from sight counts while its tour can still be true (`tour_failed`)
                let gone = self.foes_gone(g);
                let since: Vec<f32> = gone.iter().map(|x| x.1).collect();
                for (tour, out) in self.raid_tours(g, gone).into_iter().zip(since) {
                    let seen = g.frame + (out * FPS) as i32;
                    let stood = |at: Vec3| self.world.own.values().any(|o| o.born <= seen && o.pos.x == at.x && o.pos.z == at.z);
                    if !tour_failed(&tour.2, stood) {
                        tours.push(tour);
                    }
                }
                let t = std::rc::Rc::new(tours);
                self.keep(&self.tour_cache, (0, 0), t.clone());
                t
            }
        };
        self.turn_in(g, &tours, p, from, with)
    }

    /// The armed raiders of theirs we saw moving and see no more, each on its tour (`raid_tours`) from where it was last
    /// seen, set out as many seconds ago as it has been unseen: it goes on the way a raider goes, to what of ours stands
    /// nearest first, as a player expects the raider that left the screen to turn up at the next extractor. Not where it
    /// could be soonest (`foes_armed` leaves those out, rs076: a disc that grows with the time since soon covers the base
    /// itself), and a tour that has crossed the map since has come and gone with it. Left out, the Cortex raider
    /// (corstorm) out of sight left a far extractor at `rh=inf risk=0`; a Construction Bot walked 96 s toward it, met it
    /// on the way and was turned back twice, four builds ordered, none finished (sim shot34 u=3016 f=19998-20988, the
    /// unfinished stop at 12:00; shot36 u=1896 the same at 11:56)
    fn foes_gone(&self, g: &Game) -> Vec<((i32, Vec3, f32, f32), f32)> {
        let (mx, mz) = g.map_size();
        self.world
            .enemies
            .values()
            .filter(|e| !e.los && !e.radar && (!e.stood() || self.world.left.contains(&e.id)))
            .filter_map(|e| {
                let d = self.def(e.def).filter(|d| d.mobile && !d.flies && d.is_armed() && d.range_ground > 0.0 && (!d.builder || d.commander) && d.speed > 0.0)?;
                let ago = (g.frame - e.seen).max(0) as f32 / FPS;
                // its tour is followed until it could have crossed the map (`raid_tour`): past that it is over
                (ago * d.speed <= mx.hypot(mz)).then(|| ((d.id, e.pos, self.world.reach(e.id, d), d.speed), -ago))
            })
            .collect()
    }

    /// For the pick's note only: the moving foe we see whose way starts nearest `p` - its gap to `p`, its reach, and how far
    /// the first of ours it goes to is from it (`next`). What `raid_turn` weighed: with `rh=inf` it shows whether the foe was
    /// not counted at all or went past `p` to something of ours nearer to it. Read from the kept tours, no question asked
    /// (sim yi3 f=21501: a Construction Vehicle sent to (3280,2640) at `rh=inf` with 26 of their units 670 from it, on the
    /// spot 12 s later, the unfinished stop at 12:36; the log held nothing to tell which)
    pub(crate) fn raid_near_note(&self, p: Vec3) -> String {
        let Some(tours) = self.kept(&self.tour_cache, &(0, 0)) else { return "-".into() };
        tours
            .iter()
            .filter(|t| t.0 > 0.0)
            .filter_map(|t| t.2.first().map(|l| (l.0.d2(&p), l.2, l.3, t)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or("-".into(), |(gap, reach, next, t)| {
                let kind = t.1.first().and_then(|&i| self.def(i)).map_or("?", |d| d.name.as_str());
                format!("{gap:.0}/{reach:.0}/{next:.0}/{kind}/n{}", t.2.len())
            })
    }

    /// Seconds until any raider of theirs comes to `p`: one we see (`raid_turn`), or the one from their base we don't, ready
    /// in `ready` seconds at speed `raider`. That one is in one place too: it goes the same way, to what of ours stands
    /// nearest first. Read as at every spot as soon as it could walk there, it left 4,011 open extractor spots in 8 games
    /// in memory to 14:00 at `held=0.9 frame=0.00 kept=0`; a raider was in reach of the spot while the extractor would have
    /// gone up in 380 of them, 9% (4% where none was awaited; sims cal2_1-8, 2026-12-14), and "metal short" was decided and
    /// dropped 91 times in the gate's game for want of a spot worth its cost. With no kind known of that speed, it is at
    /// `p` as soon as it can walk there
    pub(crate) fn raid_come(&self, g: &Game, p: Vec3, (ready, raider): (f32, f32), from: f32, with: Option<Vec3>) -> f32 {
        let tours = self.raid_route(g, ready, raider);
        self.turn_in(g, &tours, p, from, with).min(self.raid_turn(g, p, from, with))
    }

    /// the way through our buildings of the raid from their base we don't see (`raid_come`), kept until a building changes
    pub(crate) fn raid_route(&self, g: &Game, ready: f32, raider: f32) -> std::rc::Rc<Vec<Tour>> {
        let key = (ready.to_bits(), raider.to_bits());
        if let Some(t) = self.kept(&self.tour_cache, &key) {
            return t;
        }
        // one unit of the kinds it can be (`raid_kinds`), at their mean reach
        let kinds = self.raid_kinds();
        let reach: f32 = kinds.iter().filter_map(|&(i, w)| self.def(i).map(|d| w * d.range_ground)).sum();
        let t = std::rc::Rc::new(match kinds.is_empty() {
            false => vec![self.raid_tour(g, &self.our_blocks(), &kinds, (self.enemy_home, reach, raider), reach, ready)],
            true => vec![(raider.max(f32::EPSILON), Vec::new(), vec![(self.enemy_home, ready, 0.0, f32::INFINITY)])],
        });
        self.keep(&self.tour_cache, key, t.clone());
        t
    }

    /// when the first of `tours` comes to `p` (`raid_turn`): at a stop it has `p` in reach at, at the stop `p` is nearer
    /// than the next of ours from, or on its way between two stops, where its course over the ground passes within its
    /// reach of `p` while `p` is ours (`pass_in`)
    fn turn_in(&self, g: &Game, tours: &[Tour], p: Vec3, from: f32, with: Option<Vec3>) -> f32 {
        let mut first = f32::INFINITY;
        let mut hit = String::from("-");
        // the note of what set `first` (`rw=`): read for the pick's note only
        let mut note = |first: f32, s: f32, kinds: &[i32], i: usize, at: Vec3, t: f32, how: &str| {
            if s < first {
                let k = kinds.first().and_then(|&k| self.def(k)).map_or("?", |d| d.name.as_str());
                hit = format!("{k}/{i}/{:.0},{:.0}/{t:.0}/{how}", at.x, at.z);
            }
        };
        for (speed, kinds, legs) in tours.iter() {
            // its walk over the ground its kinds stand on (`walk_group`); a raid of no kind known goes straight, and the
            // `line` gate counts it
            let walk_to = |at: Vec3, reach: f32| self.walk_kinds(kinds, at, p, reach, *speed);
            // a foe seen now (its tour starts now or later) near the builder goes after it. One gone from sight is not
            // where it was seen: its tour since says where it went (`foes_gone`). Read from where it was last seen, set
            // out `ago` seconds back, it was at every site the moment the builder came (the Crasher above and 208
            // Grunts, sim shot65, `rw=../chase` with its time below 0)
            if let Some(&(at, _, reach, next)) = legs.first().filter(|l| *speed > 0.0 && l.1 >= 0.0) {
                if with.is_some_and(|w| at.d2(&w) <= reach.max(next)) {
                    // one that can't come before the first found is not walked
                    if !super::est::walk::may_be_first(first, legs[0].1, at.d2(&p), reach, *speed) {
                        continue;
                    }
                    let s = from.max(legs[0].1 + walk_to(at, reach));
                    note(first, s, kinds, 0, at, legs[0].1, "chase");
                    first = first.min(s);
                    continue;
                }
            }
            for (i, &(at, t, reach, next)) in legs.iter().enumerate() {
                // a stop it has left by then is behind it
                if legs.get(i + 1).is_some_and(|n| n.1 <= from) {
                    continue;
                }
                // on its way to the next stop by then, as far as it has walked: no nearer than where it fires on it from
                let (at, t, reach, next) = match legs.get(i + 1) {
                    Some(n) if from > t && next > 0.0 => {
                        // along: where on its leg it stands by then, drawn on the line between the two stops
                        let gone = ((from - t) * speed).min((next - n.2).max(0.0));
                        let k = gone / next;
                        let on = Vec3 { x: at.x + (n.0.x - at.x) * k, y: at.y, z: at.z + (n.0.z - at.z) * k };
                        (on, from, if gone > 0.0 { n.2 } else { reach }, next - gone)
                    }
                    _ => (at, t.max(from), reach, next),
                };
                let gap = at.d2(&p);
                // in its reach where it stands, or nearer than what it would go to next
                if gap <= reach || gap <= next {
                    // one that can't come before the first found is not walked: 429,959 walks, 54,580 of them different
                    // (v1a80 replayed to 31:11)
                    if gap > reach && !super::est::walk::may_be_first(first, t, gap, reach, *speed) {
                        break;
                    }
                    let s = if gap <= reach { t } else if *speed > 0.0 { t + walk_to(at, reach) } else { f32::INFINITY };
                    note(first, s, kinds, i, at, t, if gap <= reach { "reach" } else { "next" });
                    first = first.min(s);
                    break;
                }
                // or passing it on the way to the next stop. Read only at the stops, a Grunt 488 from the extractor at
                // (3280,2640), on its way to our building 853 off, read as never coming (`rh=inf nf=488/218/853`), and a
                // 26-strong army 670 from it as gone: the Construction Vehicle sent there at `risk=0` was 12 s later
                // `under a new foe: risk=5668`, 4 builds ordered, none finished (sim yi3 f=21501-21871, the unfinished stop
                // at 12:36; yi2 the same at 11:52)
                if let Some(n) = legs.get(i + 1) {
                    if let Some(s) = self.pass_in(g, kinds, *speed, (at, t), (n.0, n.1, n.2), p, from) {
                        note(first, s, kinds, i, at, t, "pass");
                        first = first.min(s);
                        break;
                    }
                }
            }
        }
        *self.turn_hit.borrow_mut() = hit;
        first
    }

    /// When a foe walking from stop `a` (where, seconds from now) to stop `b` (where, when it is there, its reach there) at
    /// `speed` first has `p` in its reach at or after `from` (`turn_in`), or none: along its course over the ground of its
    /// kind (`walk_route`, read from the ground, never the engine's walk slot), each stretch within its reach of `p` timed
    /// by the distance walked along that course. It sets out when it is done at `a`: its walk before `b` at the end.
    /// A course can only come within `reach` of `p` where `p` lies inside the ellipse its length bounds about the two stops,
    /// so no course is read for a leg that cannot pass it (the length bound from the leg's time: walk and kill both)
    fn pass_in(&self, g: &Game, kinds: &[i32], speed: f32, (a, ta): (Vec3, f32), (b, tb, reach): (Vec3, f32, f32), p: Vec3, from: f32) -> Option<f32> {
        if speed <= 0.0 || tb < from {
            return None;
        }
        let d = kinds.first().and_then(|&i| self.def(i)).filter(|d| !d.flies && d.path_type >= 0)?;
        if a.d2(&p) + p.d2(&b) > (tb - ta) * speed + 2.0 * reach {
            return None;
        }
        if !crate::brain::start::ground_of(self, g).knows(d.path_type) {
            return None;
        }
        let mut way = self.walk_route(g, d.path_type, a, b, reach);
        if way.first().is_none_or(|q| q.d2(&a) > 0.0) {
            way.insert(0, a);
        }
        let len: f32 = way.windows(2).map(|w| w[0].d2(&w[1])).sum();
        // along: the course's own length, walked at its speed, ends at `tb`
        let out = tb - len / speed;
        let mut done = 0.0f32;
        for w in way.windows(2) {
            if let Some((lo, hi)) = chord_span(w[0], w[1], p, reach) {
                // along: the distance walked on the course to the stretch's ends
                let (enter, leave) = (out + (done + lo) / speed, out + (done + hi) / speed);
                if leave >= from {
                    return Some(enter.max(from));
                }
            }
            done += w[0].d2(&w[1]);
        }
        None
    }

    /// The way of each armed foe `foes` (kind, where, its reach, its speed, and the seconds until it sets out) through our buildings, nearest first, for `raid_turn`: its speed (0 for a tower,
    /// which stays) and its stops as (where, seconds from now, its reach there, how far the next of ours is). A stop lasts
    /// as long as the foe takes to kill what stands there. Followed until it could have crossed the whole map: past that a
    /// raid from their base, which every spot is weighed against anyway, has come too
    pub(crate) fn raid_tours(&self, g: &Game, foes: Vec<((i32, Vec3, f32, f32), f32)>) -> Vec<Tour> {
        let ours = self.our_blocks();
        foes.into_iter()
            .map(|((id, from, reach, speed), out)| {
                let Some(d) = self.def(id).filter(|_| speed > 0.0) else {
                    return (0.0, vec![id], vec![(from, 0.0, reach, 0.0)]);
                };
                self.raid_tour(g, &ours, &[(id, 1.0)], (from, reach, speed), d.range_ground, out)
            })
            .collect()
    }

    /// our buildings, frames too: what a raid goes from one to the next of (`raid_tour`)
    fn our_blocks(&self) -> Vec<(Vec3, &Def)> {
        self.world.own.values().filter_map(|o| self.def(o.def).filter(|d| !d.mobile).map(|d| (o.pos, d))).collect()
    }

    /// The way of one raider (`raid_tours`): what it is as shares of the kinds it can be (one kind for a foe we see,
    /// `raid_kinds` for one we don't), from where, its reach and its speed, its reach at each stop, and the seconds until it
    /// sets out. A stop lasts as long as those kinds take to kill it, each by its share
    fn raid_tour(
        &self,
        g: &Game,
        ours: &[(Vec3, &Def)],
        kinds: &[(i32, f32)],
        (from, reach, speed): (Vec3, f32, f32),
        stand: f32,
        out: f32,
    ) -> Tour {
        let (mx, mz) = g.map_size();
        let mut left: Vec<(Vec3, f32)> = ours
            .iter()
            .map(|&(q, qd)| (q, kinds.iter().filter_map(|&(i, w)| self.def(i).map(|d| w * self.defs.dps(d, qd))).sum::<f32>(), qd))
            .filter(|q| q.1 > 0.0)
            // (a Solar closes under the fire: `Def::kill_secs`)
            .map(|(q, dps, qd)| (q, qd.kill_secs(qd.health, dps)))
            .collect();
        let (mut at, mut t, mut r) = (from, out, reach);
        let mut legs = Vec::new();
        while speed > 0.0 && (t - out) * speed <= mx.hypot(mz) {
            let next = left.iter().enumerate().min_by(|a, b| at.d2(&a.1.0).total_cmp(&at.d2(&b.1.0)).then(a.0.cmp(&b.0)));
            let Some((i, &(q, kill))) = next else {
                // nothing of ours left to go to: whatever goes up is next
                legs.push((at, t, r, f32::INFINITY));
                break;
            };
            let gap = at.d2(&q);
            legs.push((at, t, r, gap));
            t += self.walk_kinds(&kinds.iter().map(|k| k.0).collect::<Vec<_>>(), at, q, r, speed) + kill;
            (at, r) = (q, stand);
            left.swap_remove(i);
        }
        (speed, kinds.iter().map(|k| k.0).collect(), legs)
    }

    /// seconds for a raid of `kinds` (def ids) at `speed` from `from` into `reach` of `to`, over the ground (`walk_group`)
    pub(crate) fn walk_kinds(&self, kinds: &[i32], from: Vec3, to: Vec3, reach: f32, speed: f32) -> f32 {
        self.walk_group(kinds.iter().filter_map(|&i| self.def(i)), from, to, reach, speed)
    }

    /// Our fighters as `our_guard_reach` counts them (as `foes_reaching`), read once for many places
    pub(crate) fn our_guards(&self) -> Vec<(Vec3, f32, f32, i32)> {
        self.world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| {
                self.def(o.def)
                    .filter(|d| d.is_armed() && (!d.builder || d.commander))
                    .map(|d| (o.pos, d))
            })
            .map(|(at, d)| (at, d.range_ground, if d.mobile { d.speed.max(f32::EPSILON) } else { 0.0 }, d.id))
            .collect()
    }

    /// Seconds until a builder of theirs (a constructor or the commander) can reclaim at `p`: from where it stands if in
    /// sight or on radar, else from their likeliest base (`their_starts`, best first) at their fastest builder's speed.
    /// When their resurrectors can be at `p`: those seen walk from where they are, the rest of the kinds seen from their
    /// start; none ever seen, never
    fn their_rez_reach(&self, p: Vec3) -> f32 {
        let mut fastest: Option<(f32, i32)> = None;
        let mut t = f32::INFINITY;
        for e in self.world.enemies.values() {
            let Some(d) = self.def(e.def).filter(|d| d.can_resurrect && d.mobile) else { continue };
            if e.los || e.radar {
                t = t.min(self.walk_own(d, e.pos, p, d.build_distance));
            }
            if fastest.is_none_or(|x| d.speed > x.0) {
                fastest = Some((d.speed, d.id));
            }
        }
        let from_base = self
            .their_starts
            .first()
            .zip(fastest)
            .and_then(|(&(_, s), (_, k))| self.def(k).map(|d| self.walk_own(d, s, p, d.build_distance)))
            .unwrap_or(f32::INFINITY);
        t.min(from_base)
    }

    /// Our first fighter, while we have none: the quickest ground fighter our lab makes, and the seconds until it can
    /// stand at `at` - the lab finished (a frame of it by the commander's build power, none by the commander building
    /// the quickest one now), the unit made, and its walk from the lab. The same clock that tells us when their first
    /// raider comes (spot_hold).
    fn first_guard(&self, g: &Game, at: Vec3) -> Option<(i32, f32, f32)> {
        self.first_from_lab(g, at, |u| self.is_fighter(u) && !u.flies)
    }

    /// The first unit of a kind (`want`) our lab can stand at `at`, as first_guard reads it: (its def, the seconds until it
    /// is there, the seconds each one takes).
    fn first_from_lab(
        &self,
        _g: &Game,
        at: Vec3,
        want: impl Fn(&Def) -> bool,
    ) -> Option<(i32, f32, f32)> {
        let com = self.def(self.our_com)?;
        let bp = com.build_speed.max(f32::EPSILON);
        let labs: Vec<(&Def, Vec3, f32)> = {
            let had: Vec<(&Def, Vec3, f32)> = self
                .world
                .own
                .values()
                .filter_map(|o| {
                    self.def(o.def).filter(|d| d.factory && !d.mobile).map(|d| {
                        (
                            d,
                            o.pos,
                            if o.done {
                                0.0
                            } else {
                                (1.0 - o.progress).max(0.0) * d.build_time / bp
                            },
                        )
                    })
                })
                .collect();
            if had.is_empty() {
                com.options
                    .iter()
                    .filter_map(|&l| self.def(l))
                    .filter(|l| l.factory && l.build_speed > 0.0)
                    .map(|l| (l, self.home, l.build_time / bp))
                    .collect()
            } else {
                had
            }
        };
        labs.iter()
            .flat_map(|(l, p, t)| {
                l.options
                    .iter()
                    .filter_map(|&u| self.def(u))
                    .filter(|u| want(u) && u.speed > 0.0)
                    .map(move |u| {
                        let each = u.build_time / l.build_speed.max(f32::EPSILON);
                        (u.id, t + each + self.walk_own(u, *p, at, 0.0), each)
                    })
            })
            .min_by(|x, y| x.1.total_cmp(&y.1))
    }

    /// How long our constructor takes to build `d`: the quickest builder of what our labs (or the commander's labs) make
    pub(crate) fn con_build_secs(&self, d: &Def) -> f32 {
        let com = self.def(self.our_com);
        let labs: Vec<&Def> = {
            let had: Vec<&Def> = self
                .world
                .own
                .values()
                .filter_map(|o| self.def(o.def))
                .filter(|l| l.factory && !l.mobile)
                .collect();
            if had.is_empty() {
                com.map_or(Vec::new(), |c| {
                    c.options
                        .iter()
                        .filter_map(|&l| self.def(l))
                        .filter(|l| l.factory)
                        .collect()
                })
            } else {
                had
            }
        };
        let bp = labs
            .iter()
            .flat_map(|l| l.options.iter().filter_map(|&u| self.def(u)))
            .filter(|u| {
                u.builder && u.mobile && !u.commander && !u.flies && u.options.contains(&d.id)
            })
            .map(|u| u.build_speed)
            .fold(0.0, f32::max);
        d.build_time / bp.max(f32::EPSILON)
    }

    /// When another of our builders can first be building at `at`: a constructor we have (its walk), or the first one our
    /// lab makes (first_from_lab). What the commander builds there is worth the income it brings forward of that.
    pub(crate) fn other_builder_at(&self, g: &Game, at: Vec3, me: i32) -> f32 {
        let have = self
            .world
            .own
            .values()
            .filter(|q| q.done && q.id != me)
            .filter_map(|q| {
                self.def(q.def)
                    .filter(|d| d.builder && d.mobile && !d.commander && d.speed > 0.0)
                    .map(|d| self.walk_own(d, q.pos, at, 0.0))
            })
            .fold(f32::INFINITY, f32::min);
        let made = self
            .first_from_lab(g, at, |u| u.builder && u.mobile && !u.commander && !u.flies)
            .map_or(f32::INFINITY, |x| x.1);
        have.min(made)
    }

    /// The guards our lab can have at `at` by `by` seconds from now, while we have no fighter: its first one, and one more
    /// for every unit it makes before then (a player counts the Pawns the lab will have made by the time the raid is
    /// there, not the first alone). Counting only the first, one Pawn met one Rover at even odds and a Sentry was worth
    /// more than the lab at 0:49 (rs170: `have=45 bare=54`, four Sentries before the lab at 4:05).
    pub(crate) fn guards_by(&self, g: &Game, at: Vec3, by: f32) -> Option<(i32, f32)> {
        // made within the planning horizon, as every job is counted: with no raid at the site `t_kill` is unbounded and
        // the count read 4e8 (rs169 decide, `guard=424673280`)
        let by = by.min(self.horizon(g));
        self.first_guard(g, at)
            .filter(|x| x.1 <= by)
            .map(|(d, t, each)| (d, 1.0 + ((by - t) / each.max(f32::EPSILON)).floor()))
    }

    /// Our army and the commander, as they stand at home to fight for what is near it (`spot_hold_now`'s share).
    pub(crate) fn home_mix(&self) -> Vec<(i32, f32)> {
        let mut home: Vec<(i32, f32)> = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.def, 1.0))
            .collect();
        if self
            .world
            .own
            .values()
            .any(|o| o.def == self.our_com && o.done)
        {
            home.push((self.our_com, 1.0));
        }
        home
    }

    /// Adds the time since `t` to the measured share of `part` (`[ANV-TIME] jobs`), and starts `t` again.
    fn job_time(&self, part: &'static str, t: &mut std::time::Instant) {
        let mut m = self.job_ms.borrow_mut();
        let e = m.entry(part).or_insert((0.0, 0));
        e.0 += t.elapsed().as_secs_f64() * 1000.0;
        e.1 += 1;
        *t = std::time::Instant::now();
    }

    /// The decision, before any site is searched (owner, 2026-12-07: "you ISSUE A DECISION AND ONLY THEN YOU CALL A
    /// FUCKING PICK OR A JOB"): what the economy lacks, read off the one forecast every price reads (`Eco::gap_e`,
    /// `gap_m`, `e_thrown`, `spill_m`), and only the builder's options that answer it are searched. Searching every
    /// option at every site and keeping the best cost 12.6 ms a pick, 7,660 picks in a 60-minute game in memory (sim t60,
    /// vs113 tape: `jobs=96215/7660`, walls 46k and towers 38k of those searches), where a player who sees energy short
    /// puts up energy. In order:
    /// - the input that held the jobs back longer over the horizon, at what each costs to make (a second of energy short
    ///   at `e_make` metal an energy against one of metal short): energy makers, or extractors (with converters while the
    ///   forecast throws energy away);
    /// - neither held them back and the forecast throws metal or energy away: what spends it (labs, turrets, radar...);
    /// - an armed enemy known adds the armed buildings to any of these: a raid is not an economy's shortage.
    ///
    /// None: every option (nothing binds and nothing is thrown away, or no option answers)
    pub fn decided(&self, g: &Game, eco: &Eco, bid: i32, b: &Def, _h: f32, skip: &[i32]) -> Option<(String, Vec<i32>)> {
        // nothing is answered until a branch says what: the gap a shortage closes, the throw a spending stops
        self.thrown_now.set((0.0, 0.0, 0.0, 0.0));
        let opts: Vec<&Def> =
            b.options.iter().filter_map(|&o| self.def(o)).filter(|d| !d.mobile && !skip.contains(&d.id)).collect();
        let is_energy = |d: &Def| energy_rate(d, g) > 0.0 && d.weapons.is_empty() && !d.factory && !d.is_mex();
        let is_conv = |d: &Def| d.param("energyconv_capacity").is_some();
        let pick = |f: &dyn Fn(&Def) -> bool| -> Vec<i32> { opts.iter().filter(|d| f(d)).map(|d| d.id).collect() };
        // an armed enemy in our sight or radar now: one seen once and gone is no raid on us now (every tower kind was
        // added to every decision for the rest of the game after the first one seen, sim dec12d)
        let threat = self
            .world
            .enemies
            .values()
            .any(|e| (e.los || e.radar) && self.def(e.def).is_some_and(|d| d.mobile && d.is_armed() && !d.builder));
        // a nuke of theirs known (a launcher seen, heard or landed, `nukes_known`): the anti-nuke rides in every
        // decision, weighed on what of ours it keeps (`jobs::antinuke`). Left to the spending branch alone, the Citadel was
        // weighed only while nothing was short: v1a66 named it in `[ANV-BELOW]` 6 times, all before 22:21, and never once
        // the two Apocalypses stood (26:03, 29:49) and their blasts landed (33:07, 36:07, 35,605 metal, the Commander)
        let nuke = !self.nukes_known().is_empty();
        let with_threat = |mut v: Vec<i32>| {
            if nuke {
                let add: Vec<i32> = opts
                    .iter()
                    .filter(|d| crate::brain::jobs::antinuke::interceptor(d).is_some() && !v.contains(&d.id))
                    .map(|d| d.id)
                    .collect();
                v.extend(add);
            }
            if threat {
                let add: Vec<i32> = opts.iter().filter(|d| d.is_armed() && !v.contains(&d.id)).map(|d| d.id).collect();
                v.extend(add);
            }
            // and what shows us the map, in every decision: knowing is not an economy's shortage either, and it does
            // not wait for a full store. Left to the spending branch, no radar was weighed before 5:06 and the first
            // stood at 9:06 (v1a35: 0 radars at 5:00, their army reckoned at half its truth 9:00-11:00; the three
            // same-map 1v1 winners' first radar at 2:45-3:34, 2-3 standing by 5:00, runs/replays.db `built`). The
            // radar job weighs what it shows against its cost (jobs/radar.rs)
            let add: Vec<i32> = opts
                .iter()
                .filter(|d| d.radar > 0.0 && d.weapons.is_empty() && !d.factory && !d.builder && !d.is_mex())
                .filter(|d| energy_rate(d, g) <= 0.0 && !v.contains(&d.id))
                .map(|d| d.id)
                .collect();
            v.extend(add);
            // and a lab of ours already going up, in every decision: the round that began it decided it, and finishing it
            // is weighed on its value against the decision's answer, as a player puts the constructors on the advanced lab
            // standing half built. Left to the decision that began it, the builders after asked only what the shortage
            // of the moment named: the Advanced Bot Lab's frame stood from 17:11 to 19:58, in 4 of the 53 picks made
            // while it stood, the rest sent to extractors far off (`metal short ... carried out: armmex@5664,2352
            // v=-196`), a second Bot Lab begun beside the first, and the store full (sim rd9a f=30061-35900: the `duplab`
            // and `spill` stops)
            let add: Vec<i32> = opts
                .iter()
                .filter(|d| d.factory && !v.contains(&d.id))
                .filter(|d| self.world.own.values().any(|q| !q.done && q.def == d.id))
                .map(|d| d.id)
                .collect();
            v.extend(add);
            v
        };
        // the tier first: a lower tier against a higher one loses (owner, 2026-12-07: "you can assume that t1 vs t2 will
        // always lose"; v2a02 played 37 min on tier 1, 314 Flashes, against BARb's `lab=1/2/1`). The tier is the game's
        // own (`techlevel` of the def). The next tier's lab is the decision once the enemy is on it, seen: ours stands in
        // its build time at every builder's power (`stands`), well inside theirs at their own (`theirs_up`), so an answer
        // on sight keeps ours level. Begun on the metal they *could* have put into one unseen, it was a forecast no game
        // closed: in 30 real games against BARb it fired at 4:10-11:00 and their tier 2 was first seen at 12:30-25:00, in
        // 7 never (v1a01-v1a32, `[ANV-DECIDE] tier 1 against theirs 1` against `... against theirs 2`); their unseen
        // metal was Air Plants, labs and towers. Our tier-2 lab at 6:52 took the metal of the army and the towers the
        // same-map 1v1 winners built, and its Platypus broke the composition gate (sim es23; the three Comet Catcher
        // winners built no tier 2 by 18:00, runs/replays.db). Tier 2 for its economy is the spending branches' (the
        // metal-short branch's Advanced Vehicle Plant for advanced extractors, sim es24 9:55)
        // A side lab's `techlevel` is 1.5 and it makes only tier-1 units (Hovercraft Platform, Amphibious Complex,
        // Seaplane Platform), so the tier is its whole part: read as 1.5, the Hovercraft Platform was "tier 2" and the
        // opening stopped for it at 0:20 (sim t2b: 4.3 metal at 3:00)
        let tier = |d: &Def| d.param("techlevel").and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(1.0).floor();
        let ours = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def))
            .filter(|d| d.factory && !d.mobile)
            .map(tier)
            .fold(0.0, f32::max);
        let up: Vec<i32> = pick(&|d: &Def| d.factory && tier(d) > ours);
        let next = up.iter().filter_map(|&i| self.def(i)).map(tier).fold(f32::INFINITY, f32::min);
        // the labs above ours that our income doesn't pay as fast as our builders put them up (`paid_in` past `stands`
        // below), and why: held from every branch, not only the tier's. The tier branch alone held them, and the
        // energy-overflow branch began the Advanced Bot Lab at 5:44 on 13.5 metal a second (v1a18 f=10321: `nothing
        // short ... thrown away ... energy 9424: spending: ...,armalab,...`): the metal store at 0 from 5:00 to 10:00,
        // the army 324 -> 174, the lab standing only at 9:06
        let mut held: (Vec<i32>, String) = (vec![], String::new());
        if ours > 0.0 && next.is_finite() {
            let theirs = self.world.enemies.values().filter_map(|e| self.def(e.def)).map(tier).fold(0.0, f32::max);
            // the seconds our lab takes to stand with every builder of ours on it, as a player puts the commander and
            // the constructors on a tier-2 lab (its build time, not the metal: at 3 metal a second the metal's pace read
            // 891 s, the enemy's income over it 18k, and the tier decision at 2:31 stopped our opening at 2.0 metal, sim
            // t2c). At one constructor's power it read 300 s, the enemy's income over it beat their lab's cost, and the
            // first constructor went to a tier-2 lab at 1:16 (sim m1v1a), where the 1v1 winners' first tier-2 lab came at
            // 7.2 min at the earliest tenth and 12.7 the median (41 of 110 built one, runs/replays.db `built` tl>=2 fac)
            let team_bp: f32 = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| self.def(o.def))
                .filter(|d| d.build_speed > 0.0 && d.speed > 0.0)
                .map(|d| d.build_speed)
                .sum::<f32>()
                .max(b.build_speed);
            let stands = up
                .iter()
                .filter_map(|&i| self.def(i))
                .filter(|d| tier(d) == next)
                .map(|d| d.build_time / team_bp.max(f32::EPSILON))
                .fold(f32::INFINITY, f32::min);
            // - and at the pace our income and store pay it (`stand`, below): past our builders' pace the metal,
            // not the build power, stands it, and every builder held to the lab and towers left the extractors a raid
            // took unbuilt, so the metal never came (v1a17 4:14: `armavp` begun on 9.9 metal a second, `stands` 52 s
            // against 2,600 metal; extractors 2 at 5:00 against the same-map winners' 10, the frame lost unfinished at
            // 5:55, their own tier-2 lab only at 17:55). A lab that can't be paid makes nothing (owner, 2026-12-06: "a
            // lab where you produce nothing is completely worthless"): the economy that pays it is the decision first
            let our_lab = up
                .iter()
                .filter_map(|&i| self.def(i))
                .filter(|d| tier(d) == next)
                .map(|d| d.cost_m)
                .fold(f32::INFINITY, f32::min);
            // paid against the lab's build time at our strongest one builder's power (the commander, as a player puts
            // it on the lab), not at every builder's: with 30 builders `stands` read 18-23 s, which no income pays (55
            // metal a second pays 2,600 in 47 s), and tier 2 was held for good. The 41 1v1 winners' first tier-2 lab
            // cost 43 s of their income at the median (10th-90th 23-64 s, runs/replays.db `built` tl>=2 fac static,
            // `stats` m_inc the minute before); ours was begun at 192 s (v1a18 5:44) and 263 s (v1a17 4:14)
            let one_bp = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| self.def(o.def))
                .filter(|d| d.build_speed > 0.0 && d.speed > 0.0)
                .map(|d| d.build_speed)
                .fold(b.build_speed, f32::max);
            let one = up
                .iter()
                .filter_map(|&i| self.def(i))
                .filter(|d| tier(d) == next)
                .map(|d| d.build_time / one_bp.max(f32::EPSILON))
                .fold(f32::INFINITY, f32::min);
            // paid from the store and from the lab's share of the income: a shortage is shared among all that draws
            // (the economy model's rule, `sim.rs`), so the lab gets what its own draw at that builder is of the whole
            // demand with it, not all we make. At the whole income the tier-2 lab read `paid in 46 s` and took 5:19
            // (v1a47 7:39-12:58), and the Experimental Gantry `paid in 194 s, one builder stands it in 207 s` at 37.6
            // metal a second: begun at 19:16, at 96% when the game ended at 32:37, the store at 0 from 19:35 to 24:00
            // and about 7,600 metal in a frame that made nothing while Mammoths took the base
            let lab_draw = our_lab / one.max(f32::EPSILON);
            let lab_share = lab_draw / (lab_draw + eco.dem_m.max(0.0)).max(f32::EPSILON);
            // - and never less than the metal no planned job of ours spends (what the forecast throws away while the
            // builders' plans run, `spill_m_plan`, and what they leave unspent, `unspent_m`, as the help at a lab reads
            // it, `job_nano`): nothing shares that with the lab. Priced at its share alone, the tier-2 lab read `paid in
            // 108 s, one builder stands it in 90 s` in the same decision that read `thrown away metal 412` (v1a58
            // f=12571), and was held from 6:25 to 8:41 while the store went 1,076 -> 2,036 and the `spill` stop came at
            // 9:00; the same in 12-46 decisions a game in memory (sim yf0-yf4)
            let spare = eco.unspent_m.max(eco.spill_m_plan / eco.run_plan.max(f32::EPSILON)).max(0.0);
            let paid_m = (our_lab - eco.m_cur).max(0.0) / (eco.m_inc * lab_share).max(spare.min(lab_draw)).max(f32::EPSILON);
            let paid_in = paid_m;
            // - held only when it can't stand within the horizon: it stands at the slower of its metal (`paid_in`) and one
            // builder's power (`one`), and makes for the rest of the horizon (`self.h`, what every plan looks over). Held
            // whenever its share paid it slower than one builder stands it, the Advanced Bot Lab read `paid in 112-332 s,
            // one builder stands it in 83 s` on 50-84 metal a second from 12:00 and was never begun; their Advanced Bot
            // Lab stood at 9:24, 26 Thugs took our commander at 16:46 (sim seed_od23_3; tier-2 at 14:51-19:24 in the other
            // three, BARb's at 9:24-12:27, their Mohos 10-11 by 20:00 against our 0-6). The same-map winners' first
            // tier-2 lab cost 43 s of their income at the median (runs/replays.db, 41 of 110 winners)
            let stand = paid_in.max(one);
            if stand >= self.h {
                held = (up.clone(), format!("; tier-{next:.0} labs held: paid in {paid_in:.0} s, one builder stands it in {one:.0} s, horizon {:.0} s", self.h));
            }
            // - and its energy by the check the builder's own job meets (`e_decide` on the builder's forecast,
            // `eco_for`), one reading for both: the decision and the job read energy apart and clashed. Paid by metal
            // alone, the Advanced Aircraft Plant was decided on `paid in 25 s, one builder stands it in 107 s` and its job
            // found it done in 735 s, past the horizon, so no job came of it; the decision carried out a Radar Tower in
            // its place, every second (the gate's game in memory, f=26897-27016; g8v8b, 500 radars). Then paid at today's
            // energy income alone, the Advanced Bot Lab read `paid in 83 s` with the forecast's store emptying in 40 s
            // under 325 e/s of demand, and the job held it at once (`waits: armalab@26s:11`): decided and dropped 3
            // times, 6:45-6:50 (the gate's game in memory, f=12166, the decision gate's `decide`)
            let lab_e = up
                .iter()
                .filter_map(|&i| self.def(i))
                .filter(|d| tier(d) == next && d.cost_m == our_lab)
                .find_map(|d| self.e_decide(g, bid, d.id, 0.0, 0.0, d.build_time / b.build_speed.max(f32::EPSILON), d.cost_e, self.e_stands(g, d), false));
            // - but a lab the energy alone holds back, while its metal is paid and the tier is due, is decided
            // with the energy producers that pay it: the builders' job list keeps it behind one (`e_late`), and the order
            // search puts the producer first, as a player puts up energy for the lab. Held out of the decision, every
            // option the builders were left with drew the energy as it freed, and the tier stayed held 3:40-21:00 on 5-54
            // energy short (the gate's game at b8c47c8, 85 holds); BARb's Advanced Vehicle Plant stood at 12:17, our
            // first tier-2 plant at 26:48, and their tier-2 and tier-3 army killed 857 of ours to 165. The same-map
            // winners' first tier-2 lab at 6:40-10:10
            // the tier is due when theirs stands at it, or when the forecast throws metal away (`spill_m`): metal our tier
            // can't spend is what the next tier's lab is for, as a player goes up on spare metal whatever the enemy's tier.
            // Due on theirs alone, our store stood full from 7:00 and 5,346 metal was thrown by 14:00 with every tier-2
            // lab held, BARb on tier 1 until its Advanced Bot Lab at 11:51; we lost at 14:11 (sim mw1). The same-map
            // winners' first tier-2 lab at 6:40-10:10
            let due = theirs >= next || eco.spill_m > 0.0;
            if let Some((t, short)) = lab_e {
                if due && stand < self.h {
                    let mut v: Vec<i32> = up.iter().copied().filter(|&i| self.def(i).is_some_and(|d| tier(d) == next)).collect();
                    v.extend(pick(&is_energy));
                    return Some((
                        format!(
                            "tier {ours:.0} against theirs {theirs:.0}: ours stands in {stands:.0} s; paid in {paid_in:.0} s, energy {short:.0} short at {t} s: with its energy"
                        ),
                        with_threat(v),
                    ));
                }
                held = (up.clone(), format!("; tier-{next:.0} labs held: energy {short:.0} short at {t} s"));
            }
            if due && stand < self.h && lab_e.is_none() {
                let v: Vec<i32> = up.iter().copied().filter(|&i| self.def(i).is_some_and(|d| tier(d) == next)).collect();
                return Some((
                    format!(
                        "tier {ours:.0} against theirs {theirs:.0}: ours stands in {stands:.0} s; paid in {paid_in:.0} s, one builder stands it in {one:.0} s"
                    ),
                    with_threat(v),
                ));
            }
        }
        let ge: f32 = eco.gap_e.iter().sum::<f32>() * eco.e_make;
        let gm: f32 = eco.gap_m.iter().sum();
        // the metal thrown away while the plans hold every builder (`spill_m_plan`, the turret's job reads the same):
        // weighed against the energy gap over the horizon, it is metal thrown over the plans' run, not over the jobs in
        // hand. Counted over those alone (`spill_m`, 2.6-6.5 s of assists at the lab), a store 200 short of full and
        // filling read `energy short (gap 126-306 metal-eq against metal 0, metal thrown 0)` while the forecast threw
        // 100-234 within 15 s and truth 281 (sim hc2 f=10681-10846, sim_check 5:55-6:10): Solars and towers only, no
        // turret weighed, and 431 metal thrown by 7:00 (the `spill` stop)
        let thrown_m = eco.spill_m_plan;
        // the energy thrown away while the plans still hold every builder: summed over the whole run, the idle tail
        // past the plans' end read 10,244 thrown at 0:20 with the store empty (sim t2d f=601), so metal read short,
        // the commander put up 7 extractors with no energy to run them and made 2.0 metal a second at 3:00
        // - and while the jobs under way still run (`run_now`): past them nothing of the forecast draws, a lab's queue
        // ended among them
        let thrown_e: f32 = eco.e_thrown.iter().take(eco.run_plan.min(eco.run_now).ceil() as usize).sum();
        // short of both over the horizon: the plan search, which plays each job forward, weighs which goes first. The
        // two sums are not one measure (the energy gap at what making it costs, the metal gap as the metal itself), and
        // over the whole horizon the later shortage outweighs the one binding now: at 0:20 energy bound first (the lab's
        // 72 e/s against 30, the store empty) and metal from ~150 s on, read `metal short (gap 9747 against energy 40)`,
        // and the commander put up seven extractors with no energy to run them (sim t2f: 2.0 metal a second at 3:00)
        // - and metal the energy shortage hides: the forecast counts each second's shortage for the input that binds, so
        // while energy stalls the jobs the metal sits unspent and reads as not short, though what we are committed to
        // spend (`spend_m`, the labs and the jobs at full pace) empties the store within the horizon once energy is
        // answered. Read as energy alone, every builder made energy and towers from 4:20 to 7:00 with the lab drawing
        // 29.2 metal a second against 18.1 made (v1a40 f=7801: `energy short (gap 612 metal-eq against metal 0)`,
        // m=583, three Advanced Solars and eight Solars, no extractor begun 3:40-7:12; extractors 7 at 5:00 and 7 at
        // 7:00, the same-map winners 10 and 16, runs/replays.db; the store at 0 from 6:00 to 11:00 with 75,427
        // energy thrown away)
        // - and what this builder will draw itself: it is asked between two jobs, when the engine's measure of what is
        // drawn (`spend_m`) holds whatever part of its last team update the finished job filled, and the same store and
        // the same producers read short or not by the frame the builder fell idle (v1a43 0:13: `spend=4.4`, energy
        // alone, a Solar then the lab and the second extractor at 0:43; the in-memory game from the same tape, asked 45
        // frames earlier: `spend=8.3`, both, the extractor at 0:11). Whatever it builds next of what answers either
        // shortage, it draws no less than the slowest-drawing of them at its own build power
        let own_m = opts
            .iter()
            .filter(|d| is_energy(d) || d.is_mex())
            .map(|d| d.cost_m * b.build_speed / d.build_time.max(f32::EPSILON))
            .fold(f32::INFINITY, f32::min);
        let spend = if own_m.is_finite() { eco.spend_m.max(own_m) } else { eco.spend_m };
        let hidden_m = ge > 0.0 && (spend - eco.m_full) * _h > eco.m_cur;
        let both = ge > 0.0 && (gm > 0.0 || hidden_m);
        // with no lab of ours, done or under way, its labs too: a lab is how the builders that close any gap multiply.
        // Without it, short of both at 0:10, the commander planned 77 Solars and extractors and worked them alone to
        // 4:38, no lab before 5:00 (sim m1v1g), where the same-map winners' lab stood at 56-71 s. The plan search weighs
        // it against the rest (at 0:00 it put a Solar before it)
        let no_lab = !self.world.own.values().any(|o| self.def(o.def).is_some_and(|d| d.factory && !d.mobile));
        let labs = || if no_lab { pick(&|d: &Def| d.factory && !d.mobile && tier(d) <= ours.max(1.0)) } else { vec![] };
        // the least a spending of the energy thrown can cost: the cheapest of what that decision would weigh (below).
        // Energy thrown alone, nothing short and no metal spilled, is a decision only when it pays for that much over
        // the horizon: below it, whatever is built to spend it costs more than it saves, and the decision's least loss
        // was carried out all the same: 12 energy thrown (0.2 metal at 58 a metal) put up an Aircraft Plant at
        // `v=-729`, done 12:37, and a second Vehicle Plant at `v=-15` at 20:40, the army 7% tier-1 air 10:00-14:00 and the
        // `duplab` stop (sim gate, 2026-12-11; the 3 Comet Catcher winners build one lab of each kind and no air
        // before 10:00, runs/replays.db). Metal thrown is a decision at any amount (the `spill` stop)
        let spend_least = || {
            opts.iter()
                .filter(|d| !is_energy(d))
                .map(|d| d.value(self.defs.e_per_m))
                .fold(f32::INFINITY, f32::min)
        };
        let (why, v) = if both {
            let mut v = pick(&is_energy);
            v.extend(pick(&|d: &Def| d.is_mex()));
            v.extend(labs());
            // - and the metal the forecast throws now, as where energy alone is short (below): metal short later
            // (`hidden_m`, what we are committed to spend outrunning income) is not metal in hand now, and the metal
            // thrown before then is build power going free. Answered with Solars and extractors alone, the store sat full
            // and 1,005 metal was thrown in minute 8 at 45.6 metal a second against 21-25 drawn (sim rd12a f=14206:
            // `energy and metal short (gap 387 metal-eq and metal 0)`, the next look `metal thrown 967`; the `spill` stop)
            self.thrown_now.set((ge, gm, thrown_m, 0.0));
            if thrown_m > 0.0 {
                v.extend(pick(&|d: &Def| d.builder && !d.factory && !d.mobile));
            }
            (format!("energy and metal short (gap {ge:.0} metal-eq and metal {gm:.0}, metal thrown {:.0})", thrown_m), v)
        } else if ge > gm && ge >= thrown_m {
            // the larger loss decides, both in metal: energy short over the whole horizon against the metal thrown while the
            // plans run (`thrown_m`). Set against the metal short alone, a gap of 36 late in the horizon outweighed 825 metal thrown now,
            // and 74 outweighed 4,279: every builder's answer 6:28-6:55 was Solars, the energy store full at 1,850 from 6:00,
            // no lab weighed, 1,499 metal thrown by 7:00 (sim tw51 f=11656-12466, the `spill` stop). The spending below
            // weighs the energy makers too, and a lab the energy can't pay for is refused by its own check (`e_decide`)
            let mut v = pick(&is_energy);
            v.extend(labs());
            // ...and metal thrown while energy is short: the energy makers are paid in metal, and what puts them up is
            // build power, so the metal thrown is free power. Answered with energy alone, 42 Solars went up and 1,029
            // metal was thrown 9:00-10:00 at 57-72 metal a second, the energy store 67-100% with the labs at full pace
            // (sim es27, the `spill` stop): the builders' pace was what bound. The turret's job weighs the power it adds
            // (jobs/nano.rs)
            self.thrown_now.set((ge, 0.0, thrown_m, 0.0));
            if thrown_m > 0.0 {
                v.extend(pick(&|d: &Def| d.builder && !d.factory && !d.mobile));
            }
            (format!("energy short (gap {ge:.0} metal-eq against metal {gm:.0}, metal thrown {:.0})", thrown_m), v)
        } else if gm > 0.0 {
            let mut v = pick(&|d: &Def| d.is_mex());
            v.extend(labs());
            // and the lab whose constructors put up a richer extractor than any this builder can (a player short of
            // metal with the spots taken goes up a tier for them): read off the defs, the lab's builders' options. Only
            // extractors were weighed while metal was short, so no advanced lab was ever weighed: v2a02 played 37 min on
            // tier 1 (`lab=1/0/0`, `2/0/0`, 314 Flashes) to BARb's `1/2/1`, `armavp` in none of 91k lines
            // - what this builder can put up is read off its def, not off this round's options: an extractor that found
            // no job this round (held by the energy wait, `skip`) read as none, every lab whose constructors put up the
            // plain extractor was then "richer", and the commander was sent to an Aircraft Plant on `metal short`
            // (sim rd2a f=11416: `armmex` waiting 3 s on 49 energy, the decision `armvp,armap`, the Aircraft Plant at
            // 6:53 and Falcons; the gate's game in memory 2026-12-11, the composition stop at 10:00, T1 air 37% against
            // the same-map winners' 0%)
            let here = b.options.iter().filter_map(|&o| self.def(o)).filter(|d| d.is_mex()).map(|d| d.extracts).fold(0.0, f32::max);
            let richer = |f: &Def| {
                f.options
                    .iter()
                    .filter_map(|&p| self.def(p))
                    .filter(|p| p.builder && p.mobile)
                    .flat_map(|p| p.options.iter())
                    .filter_map(|&m| self.def(m))
                    .any(|m| m.extracts > here)
            };
            // one such lab makes the constructors: a second is weighed only once the first is gone
            v.extend(pick(&|d: &Def| d.factory && richer(d) && !self.world.own.values().any(|q| q.def == d.id)));
            if thrown_e > 0.0 {
                v.extend(pick(&is_conv));
            }
            // - and the metal in store now that nothing draws before the shortage begins: metal short later is not metal
            // short now, as `both` reads it above. Answered with extractors alone, 12 of 30 builders reclaimed wrecks into
            // a store 3,663 -> 5,050 of 5,300 while two put up the Advanced Bot Lab, and 871 metal was thrown at 16:00
            // (gate sim after the gates stopped ending games, f=27026 `metal short (gap 3402 ...)`, the forecast's store
            // 4,850 in 30 s and 4,951 in 90; the `spill` stop). A player with that bank adds build power now; the turret's
            // job weighs what it adds (jobs/nano.rs), the value says where
            let t0 = eco.gap_m.iter().position(|&x| x > 0.0).unwrap_or(eco.gap_m.len()) as f32;
            let spare_now = eco.m_cur - (eco.spend_m - eco.m_inc).max(0.0) * t0;
            if spare_now > 0.0 {
                v.extend(pick(&|d: &Def| d.builder && !d.factory && !d.mobile));
            }
            self.thrown_now.set((0.0, gm, 0.0, thrown_e));
            (format!("metal short (gap {gm:.0} from {t0:.0} s against energy {ge:.0}, energy thrown {thrown_e:.0}, spare now {spare_now:.0})"), v)
        } else if thrown_m > 0.0 || thrown_e / self.defs.e_per_m >= spend_least() {
            let draw = opts.iter().map(|d| d.cost_m * b.build_speed / d.build_time.max(f32::EPSILON)).fold(0.0, f32::max);
            let outspent = draw > eco.m_inc;
            self.thrown_now.set((ge, 0.0, thrown_m, thrown_e));
            (
                format!("{} (gap {ge:.0} metal-eq and metal {gm:.0}), thrown away metal {:.0} energy {thrown_e:.0}: spending", if ge > 0.0 { "more thrown than short" } else { "nothing short" }, thrown_m),
                // and what pays the spending: the throw is forecast with nothing planned, so a spend makes the other
                // resource short. Spending alone, the commander's Vehicle Plant went up at 0:19 with no extractor and no
                // energy (`nothing short, thrown away metal 3284`, f=1), and made 3.1 metal at 1:00 and its first armed
                // unit at 3:46, where the same-map winners had 2-3 extractors and 2-4 energy before their lab at 56-71 s,
                // 7.7 metal at 1:00 and their first armed unit at 96 s (sim m1v1a). The plan search plays each forward and
                // weighs the order. What pays it is energy: metal is what is thrown, so no extractor (with them in, the
                // plan search put up extractor after extractor with the store full and no lab by 3:00, sim m1v1f) and no
                // converter
                // - and where energy is what is thrown and metal is not, no energy maker either: what is thrown away is
                // not what is lacked, and metal is then what the spending waits on (extractors, converters). With them
                // in, the commander put up a Solar on `thrown away metal 0 energy 844` (v1a40 f=11176, m=0; 10 Solars
                // and 2 extractors 5:00-11:00)
                // - but a store that this builder alone empties faster than metal comes in is no metal to spare: the
                // throw is forecast with nothing planned, and the first thing built ends it. Metal is then what the
                // spending waits on for the rest of the game, and the extractors are weighed with the rest (the plan
                // search orders them). Left out, the commander's whole first plan held two labs and a Solar: the
                // Vehicle Plant went up at f=1 with the energy store 1,000 -> 50, the one extractor after it took 32 s,
                // and we had 1, 1, 2, 3 extractors at 1:00-4:00 (v1a38-v1a41, every game the same four orders; the
                // same-map winners 57d1df, 18a204 and ea2503: 2-3 extractors by 0:31, 1-2 Solars, the Vehicle Plant at
                // 1:09-1:21). The draw is the builder's own: the costliest second of metal among what it can put up
                pick(&|d: &Def| if eco.spill_m > 0.0 { (!d.is_mex() || outspent) && !is_conv(d) } else { !is_energy(d) }),
            )
        } else {
            return None;
        };
        let mut v = v;
        let why = if v.iter().any(|i| held.0.contains(i)) {
            v.retain(|i| !held.0.contains(i));
            why + &held.1
        } else {
            why
        };
        if v.is_empty() {
            return None;
        }
        Some((why, with_threat(v)))
    }

    /// The decision (`decided`), then the search for it alone; every option only when the decision's found nothing
    pub fn jobs(&self, g: &Game, eco: &Eco, bid: i32) -> Vec<Pick> {
        let Some(b) = self.world.own.get(&bid).and_then(|o| self.def(o.def)) else {
            return vec![];
        };
        let h = self.horizon(g);
        self.decided_now.set(false);
        self.carried_now.set(false);
        self.answering_e.set(false);
        // a decided building with no job for this builder (a tower where no raid reaches: the tower kind places one
        // only against a raid) is passed over for the next decision, each building at most once a pick
        let news = (self.world.enemy_gen, self.world.own.len());
        let mut skip: Vec<i32> =
            self.no_job.borrow().iter().filter(|(k, v)| k.0 == b.id && **v == news).map(|(k, _)| k.1).collect();
        let known = skip.len();
        while let Some((why, only)) = self.decided(g, eco, bid, b, h, &skip) {
            let names: Vec<&str> = only.iter().filter_map(|&o| self.def(o)).map(|d| d.name.as_str()).collect();
            g.log(&format!("[ANV-DECIDE] f={} u={bid} {why}: {}", g.frame, names.join(",")));
            let mut out = self.jobs_of(g, eco, bid, Some(&only));
            // a site the game refused is no job of the decision: kept here and dropped only by the pick,
            // the opening's one site refused left every pick empty and the decision never passed to the next (v2a01, the
            // 2v1: u=19733's Solar at 1368,1256 dropped at f=1156 `can_build=true`, then 0 jobs at every pick for the
            // rest of the game, 1 extractor and 4.3 metal at 16:00)
            out.retain(|j| !super::place_refused(&self.refused.borrow(), j.def, &j.pos));
            // and a site that doesn't pay for itself even at face, the builder's risk counted (`face`), is no job of it:
            // the shortage's price is what the decision answered, the risk is not. With every near spot taken, the
            // nearest left stood in their half, and the decided extractor sent a Construction Vehicle there over and
            // over (v2a04 team 0, f=28366: `armmex@7456,800 v=-55112 kept=63 risk=55251`, 573 picks below zero);
            // dropped at the pick instead, the builder stood idle and was weighed again at every building (m1v1k:
            // picks 443 -> 1705), where here the decision passes to the next
            // what the decision found and what it dropped, logged: "no job for it" alone did not say whether the kind had
            // no site or a site valued below nothing (v1a35 13:15-23:11: no lab stood, the store full, 94 such lines)
            let below: Vec<String> = out
                .iter()
                .filter(|j| !(j.value > 0.0 || j.face > 0.0))
                .map(|j| format!("{}@{:.0},{:.0} v={:.0} face={:.0} {}", self.def(j.def).map_or("?", |d| d.name.as_str()), j.pos.x, j.pos.z, j.value, j.face, j.note))
                .collect();
            if !below.is_empty() {
                g.log(&format!("[ANV-BELOW] f={} u={bid} below nothing: {}", g.frame, below.join(" ; ")));
            }
            // and the decided kinds that gave no job at all, each with whether its site search found none (`nosite`) or it
            // was never priced (its own test ruled it out before a site, as an energy maker that can't pay within the
            // horizon): a Construction Bot decided energy short (gap 301) reclaimed rocks 2 minutes away while the
            // store filled, no Solar in the list and nothing logged of why (the gate's game in memory, 2026-12-11,
            // u=1168 f=9196, the `spill` stop at 7:00)
            let none: Vec<String> = only
                .iter()
                .filter(|&&k| !out.iter().any(|j| j.def == k))
                .filter_map(|&k| self.def(k).map(|d| format!("{}{}{}", d.name, if self.site_miss.borrow().contains(&k) { ":nosite".to_string() } else { self.kind_why.borrow().get(&k).map_or(":unpriced".to_string(), |w| format!(":{w}")) }, if d.is_mex() { self.spots_why(g, k, bid) } else { String::new() })))
                .collect();
            if !none.is_empty() {
                g.log(&format!("[ANV-BELOW] f={} u={bid} no job of: {}", g.frame, none.join(",")));
            }
            // a decision made is carried out (owner, 2026-12-09: "how do you make a decision and then drop it"). The
            // decision says whether: something is short, thrown away, or their tier is above ours. The job's value says
            // where: the best site among the decision's options, the builder's risk and the price counted. Read as a
            // second vote on whether, it dropped what was decided and the builder went to the next decision or stood:
            // once they raided better than we held, every site read lost (`held=0.00 up=0.00`), a Solar at home was
            // below nothing and we answered the loss by building less. v1a36: 23 kinds decided and dropped, every
            // decision of a pick 260 times; the Advanced Vehicle Plant decided at 7:46 stood at 23:27 against tier 3
            // (f=16032-40082 `below nothing: armavp v=-5460 made=7098 kept=7058`; `armsolar@904,2696 v=-2127
            // [frame_risk=456][up_risk=885 up=0.00]`), 12,020 metal thrown away. The extractor sent into their half
            // (v2a04 above) is not the best site of a decision that also holds a converter or one at home.
            // `tools/decision_gate.py` fails a game where a decision is dropped again
            // and it is carried out as what answers it. The towers and the radar (and the anti-nuke, a nuke of theirs
            // known) ride along in every decision (`with_threat`) to be weighed on their own value: they are not the
            // answer to energy short or to their tier, and below nothing they are not built in its place. Taken as the least bad of all, the cheapest
            // rider won every time: v1a37, of 281 carried out, Radar Tower 100, Sentry 51, Advanced Radar Tower 28,
            // Beamer 13, Pit Bull 8 against the second lab 11, the Vehicle Plant 2 and no Gantry (`f=14461 energy
            // short ... below nothing: armsolar@1288,2824 v=-6595`, `carried out: armrad@1856,2432 v=-708`); 106
            // such sites begun, 6,532 metal, all dead by the end
            let rider = |j: &Pick| {
                self.def(j.def).is_some_and(|d| {
                    !d.factory
                        && !d.builder
                        && !d.is_mex()
                        && energy_rate(d, g) <= 0.0
                        && (d.is_armed() || d.radar > 0.0 || crate::brain::jobs::antinuke::interceptor(d).is_some())
                })
            };
            // (a decision whose answer has no site left carries out no rider in its place either: with every spot near
            // taken in an 8v8, "metal short" held riders alone, and the fallback to the best of all built a radar each
            // time, 405 of team 4's 414 radar orders, 92 Radar Towers side by side; g8v8b; owner, 2026-12-10: "WHY DID
            // YOU BUID 200 RADAR TOWERS NEXT TO ONE ANOHTER")
            let best = out
                .iter()
                .filter(|j| !rider(j))
                .max_by(|a, b| a.value.total_cmp(&b.value))
                .cloned();
            // and a job worth nothing at face is not a job: priced at nothing while metal spills, a radar that showed
            // nothing new read `v=0` and passed `face >= 0` (g8v8b team 8, `cover=0.00 info=0 lost=0`)
            out.retain(|j| j.value > 0.0 || j.face > 0.0);
            // and energy decided short is answered before any rider: a tower or radar draws energy too, and taken in the
            // answer's place it deepens the shortage the decision was made on. The forecast held the store empty in 25 s
            // (`path=4820,4181,3568,2483,567,0`), the Solar read below nothing at the price of the energy it lets be
            // spent (`armsolar@1160,3208 v=-24`), and three builders in 2 frames took a Beamer and a Sentry at v=505-972:
            // the store 4,990 -> 31, the stall stop at 12:46 (sim rd10b f=22561-22981). The rider waits for the next pick,
            // when the answer stands; the energy wait (`e_decide`) counts a producer no builder was given as the
            // answer that covers it
            if why.starts_with("energy") && best.as_ref().is_some_and(|j| self.def(j.def).is_some_and(|d| energy_rate(d, g) > 0.0)) {
                out.retain(|j| !rider(j));
                self.answering_e.set(true);
            }
            // and a spend that loses more than what it answers is no answer to it: the throw it stops or the gap it
            // closes (`thrown_now`). Staying short or throwing the metal away costs less. Gap answered too: metal short
            // with the spots near taken, the only extractor left stood in their base, and the commander was sent to it
            // at `v=-435489` against a gap of 2,253 (`com_risk=218358 stake=220991 caught=1.00`), walked into their
            // towers and died there, the game lost at 22:38 (sim rb9c f=36466-40716; their Punisher). The throw:
            // carried out as the least bad, the commander began a second Bot Lab at 16:34 beside the first, `v=-447 ... made=0`, against 70 metal thrown away (sim gate 2026-12-11, the `duplab` stop gate); with
            // nothing that pays, the decision passes to the next
            // - and a throw is answered by a job only as far as the job spends what is thrown: its own metal and energy
            // cost, up to the throw. Set against the whole throw, the Aircraft Plant that would make nothing went up on
            // `armap@1736,2160 v=-595 ... made=0` against 3,401 energy thrown (its 1,400 energy was all it took of
            // it), and so did 46 more labs, 40 of them in 20:00-30:00, none lost (sim rd14b f=35566; the `duplab` stop
            // at 19:51)
            let (gap_e, gap_m, m_thrown, e_thrown) = self.thrown_now.get();
            // - and a gap by an extractor only as far as the metal it brings in before it is lost (`mex_brings`). Set
            // against the whole gap, 78,689, the Construction Aircraft #3072 was sent to `armmex@4768,3472 v=-1034
            // kept=0/461` with `lab #2981 v=12` to help, and the Construction Vehicle #1147 to four extractors 1,700-5,900
            // out at `v=-108..-327`, each left at the next foe seen and none built (sims we8 f=21978-22891 and we7
            // f=27271-28951, the unfinished stops at 12:43 and 16:05). The other kinds stand at home and answer the gap
            // whole: we don't answer a loss by building less there (v1a36 above)
            // - and each only the gap it closes (`gap_answered`): energy and metal short together, an energy maker answers
            // the energy alone. Set against the sum, two Fusion Reactors were ordered 2.5 s apart at `v=-4298` and
            // `v=-4964` with energy short by 31 and 614 and metal by 114,577 and 129,896; both drew energy and gave none
            // (owner's Comet Catcher game, 2026-12-23, f=58726-58801; 75 of its 227 losing orders)
            let brings = |j: &Pick| {
                let b = self.mex_brings.borrow();
                b.iter().find(|x| x.0 == j.def && x.1.d2(&j.pos) < f32::EPSILON).map_or(f32::INFINITY, |x| x.2)
            };
            let answers = |j: &Pick| {
                self.def(j.def).map_or(0.0, |d| gap_answered(energy_rate(d, g) > 0.0, d.is_mex() || d.param("energyconv_capacity").is_some(), gap_e, gap_m, brings(j)) + d.cost_m.min(m_thrown) + d.cost_e.min(e_thrown) / self.defs.e_per_m)
            };
            let best = best.filter(|j| gap_e + gap_m + m_thrown + e_thrown <= 0.0 || j.value > -answers(j));
            // nor is a place under a tower of theirs: what goes up there is dead before it yields, so it answers nothing.
            // With every open spot near taken, metal short sent the Construction Bot #2841 to `armmex@5504,1568 v=-196
            // [kept=0/293 held=0.00 tw=1]`, one of four builds in a minute none of which was finished (sim vh12 f=25606,
            // the unfinished stop at 14:24)
            let best = best.filter(|j| !self.def(j.def).is_some_and(|d| self.tower_covers(j.pos, d)));
            if let (true, Some(mut j)) = (out.is_empty(), best) {
                g.log(&format!("[ANV-DECIDE] f={} u={bid} carried out: {}@{:.0},{:.0} v={:.0}", g.frame, self.def(j.def).map_or("?", |d| d.name.as_str()), j.pos.x, j.pos.z, j.value));
                j.value = j.value.max(f32::MIN_POSITIVE);
                self.carried_now.set(true);
                j.face = j.face.max(0.0);
                out.push(j);
            }
            self.decided_now.set(!out.is_empty());
            if !out.is_empty() || self.budget.cut() {
                return out;
            }
            g.log(&format!("[ANV-DECIDE] f={} u={bid} no job for it: the next", g.frame));
            let mut nj = self.no_job.borrow_mut();
            nj.retain(|_, v| *v == news);
            for &o in &only {
                nj.insert((b.id, o), news);
            }
            skip.extend(only);
        }
        if skip.len() > known {
            g.log(&format!("[ANV-DECIDE] f={} u={bid} no decision left: every option", g.frame));
        } else {
            g.log(&format!("[ANV-DECIDE] f={} u={bid} nothing short, nothing thrown away: every option", g.frame));
        }
        self.jobs_of(g, eco, bid, None)
    }

    /// A lab makes from its queue (Recoil CFactory), and an order of ours on its way counts: the engine shows a build
    /// order only when it arrives, up to 30 frames after it is sent (`[ANV-ORDER] ... the slowest order took 30`). Read
    /// by the queue alone, the lab's draw left every forecast for that time after each order: at f=3166 of v1a09, 16
    /// frames after the first Rocketeer was ordered, the forecast held nothing drawing (`flows=-`), read `nothing short
    /// (gap 0 metal-eq and metal 0)` with 70 metal in store against the lab's 9 m/s, and the commander's plan dropped
    /// every extractor for a Hovercraft Platform it never finished (1 extractor at 3:00, the same-map winners 5)
    pub(crate) fn lab_queued(&self, g: &Game, lab: i32) -> bool {
        g.unit_order_count(lab) > 0 || g.build_on_way(lab)
    }

    /// The seconds until the unit in lab `lab`'s yard is done at build power `bp` (the lab's and its helpers'); none when
    /// nothing is in the making there
    pub(crate) fn lab_rem(&self, lab: i32, bp: f32) -> Option<f32> {
        let e = self.lab_gap.get(&lab).filter(|e| e.1 < 0)?;
        let o = self.world.own.get(&e.0).filter(|o| !o.done)?;
        Some(self.def(o.def)?.build_time * (1.0 - o.progress).max(0.0) / bp.max(f32::EPSILON))
    }

    /// THE ENERGY DECISION OF THE SIDE: the one place a draw on energy is weighed (owner, 2026-12-16: "there should be one
    /// decider" / "delete all other than the central decider"). Unit `who`'s draw of kind `what`: it begins `from` seconds
    /// ahead in the place of one of `freed` a second, takes `total` over `secs`, then makes `make` a second (a negative
    /// make: it draws from then on, `e_stands`). Set against the frame's forecast (`Eco::e_path`, every job, plan and
    /// producer under way) together with every draw this round admitted already (`e_round`), it is short at the first
    /// second the store can't pay all of them, what the forecast is short already (`Eco::gap_e`) counted against it, and
    /// read as far as the energy producer a free builder of ours could stand by then (`answer_by`, `e_answers`): the time a
    /// shortage can still be answered in, never energy counted as paid. Short: the second and by how much, and it is not
    /// begun. `book`: the round gives it, and every later draw of the round counts it.
    /// Five checks stood apart before this one (a builder's pick, a plan's next job, a lab's unit, a turret's help and the
    /// round's share), each with its own forecast and exemptions, and each let through what another had counted: the
    /// Advanced Solar and a Pincer begun on a store the forecast already showed empty, 588 -> 8 by 4:21 (sim ym3
    /// f=5656-7830, the stall stop gate; ym0 at 4:56). Every one of them now asks this
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn e_decide(&self, g: &Game, who: i32, what: i32, from: f32, freed: f32, secs: f32, total: f32, make: f32, book: bool) -> Option<(usize, f32)> {
        let eco = self.eco(g);
        // a builder's own kept plan is in the forecast: its draw is not counted twice when its next job is weighed (sim es12
        // f=3601, the radar waited on its own draw: `eco_for`)
        let eco = self.eco_for(g, &eco, who);
        let mut round = self.e_round.borrow_mut();
        // the round's draws are those the frame's forecast was read without: from the next frame on it holds them
        if round.0 != g.frame {
            *round = (g.frame, Vec::new());
        }
        // (a unit weighed again in the round replaces its own draw)
        let booked: Vec<EDraw> = round.1.iter().filter(|x| x.0 != who).map(|x| x.2).collect();
        let busy: BTreeMap<i32, f32> = round.1.iter().map(|x| (x.0, x.2.from + x.2.secs)).collect();
        drop(round);
        // the builder weighed is free once this draw is done: its kept plan is out of its forecast (`eco_for`), so not
        // counted busy to that plan's end either. Read busy so, the commander's own Solar was gone from both the path
        // and the answers, and its extractor, passed by the pick, was held at its order in the same frame for 35 short at
        // 19 s; it stood with nothing to do (sim yh4 f=10818, the idle stop gate at 6:03)
        let answers = self.e_answers(g, &self.answer_by(&eco, &busy, (who, from + secs)));
        let answer = answers.iter().map(|x| x.0).fold(f32::INFINITY, f32::min);
        // within the time it can still answer: the draw, then the quickest producer our builders stand. Read over the whole
        // forecast, every extractor waited on a lab's draw minutes ahead (sim stall2: 4.3 metal/s at 1:00, was 8.9).
        // The producer is the window's end only, never paid energy: the commander's boost of the first constructor
        // stood without it in five games of five (sims zm0-4; ye0-4 had lost it before the plan's own Solars were in
        // the forecast)
        let window = from + secs + if answer.is_finite() { answer } else { 0.0 };
        let draw = EDraw { from, freed, secs, total, make };
        let mut all: Vec<&EDraw> = booked.iter().collect();
        all.push(&draw);
        let short = |window: f32, draws: &[&EDraw]| {
            let mut owed = 0.0;
            e_short(&eco.e_path, &eco.e_thrown, &eco.e_conv, eco.e_sto, window, draws, |t| {
                // what the forecast is short already is owed first (`Eco::gap_e`): the same energy can't pay for that and
                // this draw too (sim tw72 f=14206-15210: two labs' next units passed on a forecast empty from 40 s, 2,056 ->
                // 2 by 8:27)
                let back = if t as f32 >= from { freed } else { 0.0 };
                owed += (eco.gap_e.get(t).copied().unwrap_or(0.0) - back).max(0.0);
                // What the forecast can't pay stands against the store: its store is held at 0, so with the unpaid part
                // cut at an answer, a shortage already in the forecast made no draw short. A builder helping the Vehicle
                // Plant, its draw in the forecast and asked as a draw of nothing, went on helping on a path at 0 15 s
                // ahead, and the store went 1,262 -> 7 at about 290 a second drawn on 176 (sim zj1 f=8415-9240, the
                // stall stop gate at 5:08).
                // Paid by nothing a builder was not given: a producer a free builder could put up paid every draw while
                // none was ordered. At tier 2 the best such answer is a Fusion Reactor while the builders put up Solars,
                // and the labs' units passed on 1,800-2,000 a second drawn against 1,243 made, the store 2,312 -> 316 in
                // 15 s (sim zl1 f=28815-29250, the stall stop at 16:17). Without it: 4 wins of 5 and 2 stalls before
                // 20:00, against 1 of 5 and 2 (sims zm0-4 against zl0-4). A producer ordered is in the forecast itself
                -owed
            })
        };
        let mut out = short(window, &all);
        // a producer is the answer to a shortage, not a draw on it: refused only where it makes the shortage deeper than
        // leaving it out would, over the time it takes to pay its own price back. Weighed as a draw alone, its make came
        // after the window: an Advanced Solar (80 energy a second) was held 46 short at 104 s on a falling store, and its
        // Construction Vehicle stood with nothing to do (sim yf4 f=11013, the idle stop gate at 6:10). Passed wherever
        // leaving it out was short at all, two Advanced Solars were built at once at 57 energy a second each on a store
        // already falling, and it was 1,555 -> 0 by 4:45 (sim zk0 f=7350-8550, the stall stop gate); a Solar, which costs
        // no energy, never makes it deeper, as a player short of energy puts up Solars
        // Only a producer a builder puts up as the answer (`e_answers`): a constructor's own trickle (7-10 energy a second)
        // read as one, and the Vehicle Plant's Construction Vehicle (1,950 energy) and the Bot Lab's Construction Bot (1,600)
        // were given on a balance already short (`[ANV-EGIVE] low=-291`, `low=-48`), the store 1,062 -> 64 by 10:00 (sim
        // shot17 f=17820-18000, the stall stop gate)
        let answer_kind = self.def(what).is_some_and(|p| self.is_e_answer(p, g));
        if out.is_some() && make > 0.0 && answer_kind {
            let repaid = from + secs + total / make;
            let low = |draws: &[&EDraw]| {
                let mut owed = 0.0;
                e_low(&eco.e_path, &eco.e_thrown, &eco.e_conv, eco.e_sto, repaid, draws, |t| {
                    let back = if t as f32 >= from { freed } else { 0.0 };
                    owed += (eco.gap_e.get(t).copied().unwrap_or(0.0) - back).max(0.0);
                    -owed
                })
            };
            // - but with the metal store full, the shortage its draw makes costs nothing: what the shortage slows is metal
            // spending, and every metal it would spend comes into a full store and is thrown away. There it is weighed as a
            // player weighs a Fusion with metal to spare: by the balance once it has paid its price back, more with it than
            // without. Held by the lowest point, a Fusion's own draw always deepened it: Fusions of team 5 were short 36-140
            // at 57-110 s at every look from 17:00 to 23:00, never begun, with 12,000 energy and 19,200 metal in store, every
            // lab's unit `unpaid` for energy and the labs idle (the 5v5 on Supreme Isthmus, 2026-12-20, teams 5-9 all ours:
            // metal stores full from 14:00, 6,766-19,198 thrown at every look)
            let full = eco.m_cur + eco.m_inc >= eco.m_sto;
            let end = |draws: &[&EDraw]| {
                let mut owed = 0.0;
                let mut last = 0.0f32;
                e_balance(&eco.e_path, &eco.e_thrown, &eco.e_conv, eco.e_sto, repaid, draws, |t| {
                    let back = if t as f32 >= from { freed } else { 0.0 };
                    owed += (eco.gap_e.get(t).copied().unwrap_or(0.0) - back).max(0.0);
                    -owed
                }, |_, left| {
                    last = left;
                    true
                });
                last
            };
            let without: Vec<&EDraw> = booked.iter().collect();
            if if full { end(&all) >= end(&without) } else { low(&all) >= low(&without) } {
                out = None;
            }
        }
        // what the hold was read from, each held draw logged with it: the forecast's store at the short second, what the
        // forecast is short already up to it, what the answers make by then, and the draws of the round set with it. A Flea
        // (300 energy) held 82 short at 4 s with 1,217 in store, and the lab stood to the idle stop (sim ze4 f=12345-12420)
        if let Some((t, s)) = out {
            let owed: f32 = eco.gap_e.iter().take(t + 1).sum();
            g.log(&format!(
                "[ANV-EHOLD] f={} who={who} what={what} t={t} short={s:.0} store={:.0} owed={owed:.0} booked={} window={window:.1} answer={answer:.1}",
                g.frame,
                eco.e_path.get(t).copied().unwrap_or(0.0),
                booked.len()
            ));
        }
        // and each draw given, with the lowest the balance stands within its window: only the holds were logged, so a stall
        // could not name what passed into it (sim shot15 f=19200-19680: the forecast's 30 s store went 700 -> 0 as its flows
        // rose 496 -> 733 a second, and the store 1,773 -> 24 by 10:56, the stall stop gate; no line said which draw)
        if book && out.is_none() {
            let lowest = {
                let mut owed = 0.0;
                e_low(&eco.e_path, &eco.e_thrown, &eco.e_conv, eco.e_sto, window, &all, |t| {
                    let back = if t as f32 >= from { freed } else { 0.0 };
                    owed += (eco.gap_e.get(t).copied().unwrap_or(0.0) - back).max(0.0);
                    -owed
                })
            };
            g.log(&format!(
                "[ANV-EGIVE] f={} who={who} what={what} from={from:.0} secs={secs:.0} total={total:.0} make={make:.1} low={lowest:.0} window={window:.1} booked={}",
                g.frame,
                booked.len()
            ));
        }
        if book && out.is_none() {
            let mut round = self.e_round.borrow_mut();
            round.1.retain(|x| x.0 != who);
            round.1.push((who, what, draw));
        }
        out
    }

    /// our standing mobile builders' kinds, each once with the first second one of that kind is free: who can answer an
    /// energy shortage with a producer, and from when (`e_decide`). Free when its job under way is done in the baseline
    /// forecast (`Eco::free_at`), or the draw the round gave it is (`busy`), now with neither; `who`, the builder whose draw
    /// is weighed, at the second given (that draw's end). Counted as free now, every
    /// builder answered at once: the commander 84 s from its Solar (walked there from (1232,3840) on a raider's news) and
    /// both constructors on their jobs, the Advanced Solar (56.6 e/s) and a Pincer (114.9 e/s) were begun on a store the
    /// forecast already showed empty, and it was 588 -> 8 by 4:21 (sim ym3 f=5656-7830, the stall stop gate; ym0 the same
    /// at 4:56). A builder helping a lab answers none: its help is the lab's draw, which the round weighs, and it holds it
    /// past any window. Counted free, the commander helping the Vehicle Plant paid for the Stumpy it helped make, 316
    /// energy a second drawn on 160 coming in, and no Solar was ordered: 1,165 -> 7 in 7 s (sim yd2 f=9151-9360, the stall
    /// stop gate at 5:11)
    fn answer_by(&self, eco: &Eco, busy: &BTreeMap<i32, f32>, who: (i32, f32)) -> Vec<(&Def, f32)> {
        let mut by: Vec<(&Def, f32)> = Vec::new();
        for o in self.world.own.values().filter(|o| o.done && !matches!(o.job, Job::Assist(_))) {
            if let Some(bd) = self.def(o.def).filter(|bd| bd.builder && bd.mobile) {
                let free = if o.id == who.0 {
                    who.1
                } else {
                    eco.free_at.get(&o.id).copied().unwrap_or(0.0).max(busy.get(&o.id).copied().unwrap_or(0.0))
                };
                match by.iter_mut().find(|x| x.0.id == bd.id) {
                    Some(x) => x.1 = x.1.min(free),
                    None => by.push((bd, free)),
                }
            }
        }
        by
    }

    /// every energy producer the builders `by` put up: the second it stands (begun when its builder is free, `answer_by`),
    /// its make a second, its energy cost
    fn e_answers(&self, g: &Game, by: &[(&Def, f32)]) -> Vec<(f32, f32, f32)> {
        by.iter()
            .flat_map(|&(ab, free)| {
                ab.options
                    .iter()
                    .filter_map(|&o| self.def(o))
                    .filter(|p| self.is_e_answer(p, g))
                    .map(move |p| (free + p.build_time / ab.build_speed.max(f32::EPSILON), energy_rate(p, g), p.cost_e))
            })
            .collect()
    }


    /// Whether kind `p` is an energy producer a builder puts up to answer a shortage: one that makes energy and does nothing
    /// else, no weapon, no lab, no extractor (`e_answers`, the producer's pass in `e_decide`)
    fn is_e_answer(&self, p: &Def, g: &Game) -> bool {
        energy_rate(p, g) > 0.0 && p.weapons.is_empty() && !p.factory && !p.is_mex() && !p.mobile
    }

    /// Whether kind `def` is a lab or an energy producer the energy could not pay for when `bid`'s jobs were last listed (`e_late`)
    fn is_late(&self, bid: i32, def: i32) -> bool {
        self.e_late.borrow().contains(&(bid, def))
    }

    /// Takes the labs and producers that wait for energy (`e_late`) out of `jobs` when nothing else there is worth doing: such a job is
    /// a place in an order after the job that pays for it, and with no such job it is none to begin.
    /// An energy producer is never taken out so: it is itself what pays for the wait, and with nothing else worth doing
    /// it is the plan's next step, as a player short of energy with nothing else to do builds power. Dropped with the
    /// labs, the waiting Fusion left every builder of the side with nothing: `no decision left` 296-676 times a game in
    /// each of last night's custom games, 4,881 `[ANV-NOWORK]` in the 5v5 on All That Glitters (2026-12-19 23:04, teams
    /// 5-9 ours), metal stores full from 14:00 (team 5 19,198/19,200) while the Fusion read `ewait` at every look from
    /// 17:00 to 23:00 (owner, 2026-12-20: "getting stuck should not even be an available state")
    fn drop_late(&self, bid: i32, g: &Game, jobs: &mut Vec<Pick>) {
        if !jobs.iter().any(|j| j.value > 0.0 && !self.is_late(bid, j.def)) {
            jobs.retain(|j| !self.is_late(bid, j.def) || self.def(j.def).is_some_and(|d| self.is_e_answer(d, g)));
        }
    }

    /// The jobs of the options given (every option: None), each at its sites, priced and ordered; an option whose draw
    /// would empty the energy store before an energy producer could answer it waits (`e_decide`, `[ANV-EWAIT]`)
    pub fn jobs_of(&self, g: &Game, eco: &Eco, bid: i32, only: Option<&[i32]>) -> Vec<Pick> {
        let mut tj = std::time::Instant::now();
        self.site_miss.borrow_mut().clear();
        self.kind_why.borrow_mut().clear();
        self.mex_brings.borrow_mut().clear();
        let Some(o) = self.world.own.get(&bid) else {
            return vec![];
        };
        let Some(b) = self.def(o.def) else {
            return vec![];
        };
        let h = self.horizon(g);
        let ev = self.defs.e_per_m;
        let (held, raider, ready) = self.spot_hold(g);
        let whole = held;
        let mut cx = JobCtx {
            bid,
            o,
            b,
            h,
            ev,
            held,
            raider,
            ready,
            out: Vec::new(),
            mexes: Vec::new(),
            towers: Vec::new(),
            planned: 0.0,
            planned_e: (0.0, 0.0),
            lab_rate: 1.0,
        };
        self.job_time("setup", &mut tj);
        // the labs before every option that searches a site: a lab's site, chosen first, is ground the others stay off
        // (`site_in`). Weighed in the def's order, a Solar searched beside the commander took the lab's ground and the
        // order kept only the one worth more (sim op_site f=1: every plan `lab-`, 6.6 metal/s from 1:00 to 6:00)
        let opts: Vec<i32> = b
            .options
            .iter()
            .copied()
            .filter(|&o| self.def(o).is_some_and(|d| d.factory))
            .chain(b.options.iter().copied().filter(|&o| self.def(o).is_none_or(|d| !d.factory)))
            .filter(|o| only.is_none_or(|v| v.contains(o)))
            .collect();
        // the economy's energy share: a job whose draw would empty the store waits, its option not weighed (`e_decide`);
        // each one held logged with the second the store would empty and by how much
        let mut wait = Vec::new();
        let eco_own = self.eco_for(g, eco, bid);
        // - but a lab the energy can't pay for now is one it can pay for after a Solar: kept among the jobs the order is
        // searched over, never the first of them (`e_late`), and checked again when its turn comes (`follow_plan`). Left
        // out, the order could not put the Solar before it: the Vehicle Plant 31 energy short at 17 s was no job at 0:35,
        // the plan made then held no lab, and none stood by 4:00 (sim dbgw f=1036; the 3 same-map winners' Vehicle Plant
        // at 1:09-1:21, after 2-3 Solars)
        self.e_late.borrow_mut().retain(|x| x.0 != bid);
        // - and an extractor's spot is where the map has it: its builder draws nothing until it has walked there, and each
        // spot is checked from that second (`from`, below). Checked as drawing at once, every extractor was no job for 15
        // energy short at 2 s, the nearest spot 17 s away with 407-849 in store by then: a Solar and a Hovercraft Platform
        // were all the commander had left to choose from, the extractors stayed at 3 and the income at 8.9 until 4:00 (sim
        // tw35 f=3481 `armmex@2s:15`, path 192,407,849; the 3 same-map winners 5-6 extractors at 3:00)
        let mut walked: Vec<(i32, String)> = Vec::new();
        // - and a job under way, priced again because a foe came in sight (`foe_asked`), is not tested: it passed when it
        // was given, and the foe alone is the news (`foe_undoes`). Tested again, a forecast some energy short at that
        // moment left it out, it read `no job of it now`, and its builder turned round: 105 of the 174 jobs dropped so,
        // 74 of them extractors (sims cal5_1-16 and cal6_1-16), the Construction Vehicle #2372's for 69 energy at
        // 10 s (cal5_4 f=19773), and #2064 left a Beamer for 27 at 53 s, its third job of four with none built (cal5_11
        // f=17551, the unfinished stop at 9:56). A frame already up is drawing, and the forecast holds it (`builds_on`)
        let news = self.foe_asked.get();
        // what this builder is refused for energy, at its own power: the demand the price's `held` share reads (below)
        let mut refused: Vec<(f32, f32)> = Vec::new();
        let opts: Vec<i32> = opts
            .into_iter()
            .filter(|&o| match self.def(o).filter(|_| !news).and_then(|d| {
                let secs = d.build_time / b.build_speed.max(f32::EPSILON);
                self.e_decide(g, bid, d.id, 0.0, 0.0, secs, d.cost_e, self.e_stands(g, d), false).map(|w| (d, w))
            }) {
                Some((d, (t, short))) => {
                    if d.is_mex() {
                        walked.push((d.id, format!("{}@{t}s:{short:.0}", d.name)));
                        return true;
                    }
                    wait.push(format!("{}@{t}s:{short:.0}", d.name));
                    let per = b.build_speed / d.build_time.max(f32::EPSILON);
                    refused.push((d.cost_m * per, d.cost_e * per));
                    // said in the builder's `no job of` line too: a held option read `unpriced` there (the gate's game at
                    // b8c47c8, f=9992: `armadvsol:unpriced` beside `waits: armadvsol@8s:93`)
                    self.kind_why.borrow_mut().insert(d.id, format!("ewait[{t}s:{short:.0}]"));
                    // A Construction Turret is not kept so: listed behind its Solar, it made the first constructor lead with a
                    // Solar worth 37 for a turret worth 2,811 that every new constructor's replan dropped again; 7
                    // extractors and 19 metal a second at 4:00 against 12 and 29 without it, 2 wins of 8 against 7 (memory
                    // ww1-8 against wv1-8, f=3272-4847)
                    // - but an energy producer is kept so, as a lab is: what it makes is the answer to the shortage that
                    // holds it, and a cheaper producer before it in the order pays its draw. Held out, the Advanced Solar
                    // was no job from 5:30 (`armadvsol:ewait[8s:93]`, 182 picks), the Solars alone were worth less than
                    // helping the plant, every plant and turret waited on energy, and 19,671 metal was thrown away by
                    // 26:00; lost at 30:07 (the gate's game at b8c47c8; sim ry1 the same, 63 picks)
                    let keep = d.factory || (energy_rate(d, g) > 0.0 && d.weapons.is_empty() && !d.is_mex());
                    if keep {
                        self.e_late.borrow_mut().push((bid, d.id));
                    }
                    keep
                }
                None => true,
            })
            .collect();
        if !news {
            let n = refused.len() as f32;
            let mut r = self.e_refused.borrow_mut();
            if n > 0.0 {
                r.insert(bid, (refused.iter().map(|x| x.0).sum::<f32>() / n, refused.iter().map(|x| x.1).sum::<f32>() / n));
            } else {
                r.remove(&bid);
            }
        }
        if !wait.is_empty() || !walked.is_empty() {
            wait.extend(walked.iter().map(|w| format!("{}:walk", w.1)));
            g.log(&format!(
                "[ANV-EWAIT] f={} u={bid} e={:.0} path={} waits: {}",
                g.frame,
                eco.e_cur,
                eco_own.e_path.iter().step_by(10).take(8).map(|e| format!("{e:.0}")).collect::<Vec<_>>().join(","),
                wait.join(" ")
            ));
        }
        for &opt in &opts {
            // the pick is cut for this frame (`may_miss`): its finds are kept, the rest is looked at next frame
            if self.budget.cut() {
                return vec![];
            }
            let Some(d) = self.def(opt) else { continue };
            // the part this option is timed under, from the time spent before the next one starts
            let part = if d.is_mex() {
                "mex"
            } else if d.factory {
                "lab"
            } else if d.builder {
                "nano"
            } else if d.is_armed() {
                "tower"
            } else if d.param("energyconv_capacity").is_some() {
                "convert"
            } else if d.jammer >= self.defs.radar_cell {
                "jammer"
            } else if d.radar > 0.0 {
                "radar"
            } else if crate::brain::jobs::antinuke::interceptor(d).is_some() {
                "antinuke"
            } else {
                "other"
            };
            let _t = TimeOnDrop::new(self, part);
            if d.mobile || (d.max_this > 0 && self.world.count(opt) as i32 >= d.max_this) {
                continue;
            }
            let start = cx.out.len();
            for (_, kind) in JOB_KINDS {
                if let Then::NextOption = kind(self, g, eco, &mut cx, opt, d) {
                    break;
                }
            }
            // a frame of this option that no builder works on is the same building with the metal already in it spent:
            // finishing it costs only what is left, as a player finishes what they began. The energy, turret, converter
            // and radar kinds searched a site afresh and charged the whole cost, so a frame whose builder left (a raid,
            // a new plan) stood for good (self59 10:00-14:00: a Hovercraft Platform at 0.46, two Construction Turrets
            // at 0.03 and 0.09, a Solar at 0.05 and a Light Laser at 0.01, no builder on any, the metal store full). The
            // lab and tower kinds weigh their own frames already; an extractor's frame stands on its spot
            if !d.factory && !d.is_mex() && !d.is_armed() {
                if let Some(tpl) = cx.out[start..].iter().filter(|p| p.def == opt).max_by(|a, b| a.value.total_cmp(&b.value)).cloned() {
                    let foot = (d.xsize.max(d.zsize) * 8) as f32;
                    let worked = |q: &crate::world::Own| {
                        self.world.own.values().any(|w| match w.job {
                            crate::world::Job::Build { def, pos } => def == opt && pos.d2(&q.pos) <= foot,
                            crate::world::Job::Assist(t) => t == q.id,
                            _ => false,
                        })
                    };
                    let frames: Vec<(Vec3, f32)> = self
                        .world
                        .own
                        .values()
                        .filter(|q| !q.done && q.def == opt && !worked(q))
                        .map(|q| (q.pos, q.progress.clamp(0.0, 1.0)))
                        .collect();
                    let _tf = TimeOnDrop::new(self, "opt.frames");
                    for (pos, done) in frames {
                        let tt = self.travel_secs(g, b, o.pos, pos);
                        if !tt.is_finite() {
                            continue;
                        }
                        let busy = tt + self.build_secs(eco, b.build_speed, d) * (1.0 - done);
                        cx.out.push(Pick {
                            pos,
                            value: tpl.value + eco.cost(d) * done,
                            face: tpl.face + d.value(ev) * done,
                            busy,
                            note: format!("{}[frame={done:.2}]", tpl.note),
                            ..tpl.clone()
                        });
                    }
                }
            }
        }
        let JobCtx { mut out, mexes, towers, planned, planned_e, lab_rate, .. } = cx;
        // the metal an extractor brings is worth its best use: what our spending makes of it now (pM), or what the
        // lab held back by metal would make of it
        // - but only the metal something will spend: what our spenders draw beyond the income, the best lab worth
        // building included, plus the room left in the store; metal nothing spends is worth nothing (a player builds
        // the lab once the extractors bring what it can turn into units, not a tenth extractor)
        self.job_time("options", &mut tj);
        let price = eco.p_m.max(lab_rate);
        let want = (eco.dem_m + planned - eco.m_inc).max(0.0);
        let room = (eco.m_sto - eco.m_cur).max(0.0);
        // what it costs is metal too, worth the same price: priced at 1 while its yield was priced at pM, a spot's risk
        // shrank next to its gain as metal ran short (rs112 f=5355: pM=14.01, `mex:armmex@32,1952 v=508256` on BARb's own
        // corner against `@1976,1272 v=205376`, and the constructors' choice flipped spot to spot every 15 frames as pM
        // went from 1 to 14 and back; one extractor until 5:15)
        for (i, m, e, cost, left) in mexes {
            out[i].value = (m.min(want * left + room) - cost) * price + e;
        }
        // a tower keeps that metal (the extractors' income behind it) and costs metal: at the same price, or an extractor
        // priced at pM always outranks the tower that would keep it (rs138 f=3465, pM=65: `tower:armllt v=1063 covers=6`
        // under `mex:armmex@1096,1272 v=67270`; the Grunts then killed 4 extractors and the lab 2:28-5:03)
        for i in towers {
            out[i].value *= price;
            out[i].face *= price;
        }
        // energy is short of the lab we are about to build too: a player puts up the energy a lab will draw with the lab,
        // as one move - its draw joins the shortage, each energy of it worth the metal it lets the lab spend (rs120 at
        // 0:13: `energy:armsolar v=1557 [er=20.0 short=15.1]` beat the Tidal Generator, its 80/s capped at a shortage
        // without the Bot Lab's ~82/s; energy at 0 at 2:00 with 737 metal banked. The winners on Hooked build the Tidal
        // with the lab: 1415ee.. TM_SlickLikeVik Tidal 46 s, Bot Lab 54 s, Tidal 72 s; f2b2c4.. thompha Tidal 27 s, lab
        // 38 s, Tidal 70 s - both by the pond)
        if planned_e.1 > 0.0 {
            let per_e = planned_e.0 / planned_e.1;
            // the lab drawing beside our spending, run once for every energy pick: it draws energy only at the pace
            // metal lets it build (a shortage slows each job by one share, the engine's rule the forecast plays)
            let lab_gap = eco.gap_e_with(
                super::sim::Flow { start: 0.0, m: planned_e.0, e: planned_e.1, left: f32::INFINITY, rank: super::sim::NEW, ..Default::default() },
                h,
            );
            for p in out.iter_mut().filter(|p| p.what == "energy") {
                let Some(pd) = self.def(p.def) else { continue };
                let er = energy_rate(pd, g);
                let left = (h - p.busy).max(0.0);
                let (now, with) = (eco.e_gap_mean(p.busy, left), mean(&lab_gap, p.busy, left));
                let more = er.min(with) - er.min(now);
                if more > 0.0 {
                    let add = more * (per_e * price - eco.e_floor).max(0.0) * left;
                    p.value += add;
                    p.face += more * (per_e - eco.e_floor).max(0.0) * left;
                    p.note.push_str(&format!(
                        "[lab_e={:.1} short={now:.1} short_lab={with:.1}]",
                        planned_e.1
                    ));
                }
            }
        }
        // every other job of the commander puts the game where it is built: priced as its extractors are, at the whole
        // army's share for the part of the trip and build an enemy can be there (rs075: it died picking
        // `radar:armrad@4288,3696` and `lab:armhp@3792,2880`, 2200-2700 out, neither job carrying any risk)
        // - but it leaves a job once an enemy shows closing in (safety), so it dies only if the enemy is on it before it is
        // back at cover (home, or the army): the part of the enemy's approach shorter than the commander's way to cover
        // (rs077: `lab:armap@1168,3512 ... [com_risk=4821]` 460 from home, no enemy within 2570, and from 14:00 none of
        // its jobs was worth doing)
        // and the frame itself: what goes up where an enemy is before it is done is lost at the share of a raid there we
        // don't win, as an extractor's yield is (rs083: an Aircraft Plant frame put up 8 times 3:11-3:45 beside
        // Instigator #20370, `lab:armap@2336,2888 v=3071 ... en=227`, each one killed)
        for p in out.iter_mut().filter(|p| p.what != "mex") {
            let Some(pd) = self.def(p.def) else { continue };
            // a site under a tower of theirs is lost at once and until the tower dies, as an extractor's is (`tw=`): the
            // raid share left it open (rs133: 91 Tidal frames at the pond under a Guard, `won=0.41-0.67`, 4:32-10:00)
            let towered = self.tower_covers(p.pos, pd);
            let tb = self.build_secs(eco, b.build_speed, pd).max(f32::EPSILON);
            // a raider we see comes when it is this place's turn, from where it is once the builder stands here (`raid_turn`,
            // as at an extractor), and so does the one from their base we don't see (`raid_come`)
            let turn = self.raid_turn(g, p.pos, (p.busy - tb).max(0.0), Some(o.pos));
            let reach = if towered {
                0.0
            } else {
                self.raid_come(g, p.pos, (ready, raider), (p.busy - tb).max(0.0), Some(o.pos))
            };
            // the raid standing there when it can first be there (raid_first, as every spot's risk reads it)
            let (raid, en_raid, _) =
                self.raid_aimed(g, p.pos, ready, raider, || self.raid_first(g, p.pos, ready, raider));
            // the frame's health when the raid reaches it: the share of its build done by then (the build starts once the
            // builder is there, `busy` less the build time)
            let done = ((reach - (p.busy - tb)) / tb).clamp(0.0, 1.0);
            let won = if towered {
                0.0
            } else {
                self.spot_held(
                    p.pos,
                    pd,
                    &raid,
                    en_raid,
                    whole,
                    Some(super::FrameMeet::new(pd.health, p.busy - tb, tb, reach)),
                    Some(bid),
                    None,
                )
            };
            // a frame that dies makes nothing either: what it would make (the job's value plus its cost) is had only
            // where it stands
            // a frame pays nothing before it is done: a foe that arrives before then takes all of it, not the share of the
            // build time it is there (that share is an extractor's, which yields until it dies). Priced by the share, a lab
            // frame beside a Grunt kept 2368 of its value (rs088 f=10710: `lab:armlab v=2368 [frame_risk=4470 won=0.00]`)
            // and about 20 lab frames went up in 30 s after our Bot Lab died at 5:55, none finished
            // - but a frame that dies is gone only until the place is ours again: the raid that killed it still has the
            // fight there to win, and once we win it back the job is put up again. Its cost is lost in full; what it would
            // make is lost for the time until it is retaken and rebuilt, and in full only at the share of that fight we
            // don't win. Lost for good, every low-health frame read as gone even beside the commander at home (rs117:
            // `armwin@2888,168 v=-92 [frame_risk=3152 won=0.00]` 100 elmos from our start, Wind health 196; Converter
            // `armmakr@2888,168 v=-115 [over=80.3 m=1.00][frame_risk=1937 won=0.00]`, health 167: no Wind and no
            // Converter all game while energy stalled minutes 4-10 and was wasted at 93-153/s in minutes 12-14)
            let (back, again) = self.retake_memo(p.pos, &raid, whole);
            // - under a tower the place is not won back by beating a raid: each frame dies at once, again and again, until
            // the tower itself is killed, which is the army's job (its attack on the tower), not this one's. The retake there
            // read the raid alone, so most of the value survived and 14 Tidal frames went up at the pond under a Guard 442
            // off, each killed within 0.4 s, none finished (rs144 3:07-4:30: `v=12171 ... short=34.8 frame_risk=10942
            // won=0.00`; rs143 the same at tw=1, v up to 17k)
            let gone = if towered {
                1.0
            } else {
                (1.0 - again) + again * ((back + p.busy) / h.max(f32::EPSILON)).min(1.0)
            };
            // - what a raid in time takes is two things, each at its own fight. The frame: the metal and energy put into
            // it by then, which the engine spends step by step as it is built (Recoil `CUnit::AddBuildPower`), at the
            // share of the fight over the frame as it stands then (`won`). What it would make: lost only where the place
            // is lost (at the share of the fight over a building there, `won_place`), and for the retake's time where
            // the frame dies but the place is held. Priced as one, a frame the raid reaches before its build starts
            // stood at health 0, nothing of ours reached it in 0 s, and the whole life's output went with it: a
            // Construction Turret beside our own Bot Lab read `made=21847 [frame_risk=20459 won=0.00]` (sim self69
            // f=7276), no turret while the metal store rose 556 -> 2124 from 4:00 to 7:00 and no raid came
            let won_place = if reach >= p.busy || won >= 1.0 || towered {
                won
            } else {
                self.spot_held(p.pos, pd, &raid, en_raid, whole, None, Some(bid), None).max(won)
            };
            // - and where the raid is one we see on its way to it, the frame that dies is this job's end: what the building
            // would make is a later trip's, as an extractor's is (`job_mex`). Only put off, a frame sure to die kept its
            // value: a Radar at (3696,2336) read `v=838 [won=0.00 place=0.57 done=0.00]` with Thud #2156 on the ground,
            // killed 2 frames after it was begun, ordered again 48 beside and killed again in 9 (sim tw45 f=16398-16943,
            // the unfinished stop at 9:42). A raid that only could come keeps the delay (self69 above: none came)
            let lost = if turn < p.busy && !towered {
                eco.cost(pd) * done * (1.0 - won) + p.value.max(0.0) * (1.0 - won)
            } else if reach < p.busy {
                let delay = ((back + p.busy) / h.max(f32::EPSILON)).min(1.0);
                // the frame's metal and energy at their price now (`Eco::cost`): what a full store would throw away is no
                // loss when the frame is (sim self93 team 1, every frame charged in full beside a full store)
                eco.cost(pd) * done * (1.0 - won)
                    + p.value.max(0.0) * (gone * (1.0 - won_place) + delay * (won_place - won).max(0.0))
            } else {
                0.0
            }
            .max(0.0);
            p.value -= lost;
            p.risk += lost;
            p.face -= lost;
            p.note.push_str(&format!(
                "[frame_risk={lost:.0} won={won:.2} place={won_place:.2} done={done:.2} back={back:.0} again={again:.2} tw={}]",
                towered as u8
            ));
            // a lab done before the raid comes still meets it, standing: it is kept at the share of that fight won by
            // what is there in time - and the commander is then at its work, by home, not beside the site it stands at
            // while it weighs the job. The frame risk above prices only a raid before the lab is done, so a lab 1150
            // from home read as safe and died to the first two Instigators at 2:32, a minute after it was done (rs163:
            // `lab:armlab@2864,272 v=3171 ... en=342`, our first Pawn at 3:00)
            // - whenever the raid comes: a frame the commander puts up beside it is held while it builds (`won=1.00`
            // above) and still stands alone once the commander walks home (rs164 0:49: `lab:armlab@2864,272 v=3171
            // [frame_risk=0 won=1.00]`, the raid read as coming before the lab was done, so no standing risk; base razed
            // by 6:00)
            // - and so does every building that yields while it stands: a Converter, a Solar, a Construction Turret pay
            // over time as the lab does and die to the same raid once done. Given the frame risk alone, a finished one
            // read as safe for good: 13 Converters went up 2:08-14:00 at the base edge and the pond with no ground force
            // of ours by them (rs206 f=4740: `convert:armmakr@2536,1464 v=9264 [frame_risk=1312 won=0.00]`), one
            // killed by a Grunt at 4:07, the pond's at 14:20. A tower is left out: its own fight is its value.
            if p.what != "tower" {
                let up = if towered {
                    0.0
                } else {
                    self.lab_held(g, p.pos, pd, &raid, en_raid, whole, reach)
                };
                // what its death costs us is what it cost us: metal the store was throwing away is no loss when the
                // building made of it dies. At its face value, with the store full and no lab standing, every lab
                // read below nothing and none was built for ten minutes, 20,834 metal thrown away (v1a35 f=23701:
                // `armvp v=-672 made=409 [up_risk=495 up=0.20]`, thrown away 2,611)
                let lost_up = (eco.cost(pd) + p.value.max(0.0) * gone).max(0.0) * (1.0 - up);
                p.value -= lost_up;
                p.risk += lost_up;
                p.face -= lost_up;
                p.note
                    .push_str(&format!("[up_risk={lost_up:.0} up={up:.2}]"));
            }
            // and the builder putting it up, as at an extractor: what comes for the frame comes for it, and it dies at its own
            // health, not the frame's (the commander's is com_risk below). Without it a Construction Bot was sent back to the
            // site the safety check had just pulled it off, every 6-18 frames (rs140 17:25: `armck #326 leave ... dps_in=81
            // t_die=9.4 [corraid#27203]`, 5 frames on `tower:armllt@2112,1904 v=4683 [frame_risk=0 won=1.00]`); 19 Sentry
            // frames left to decay 12:36-19:13 and the far extractor down 10 minutes
            if !b.commander {
                let own = if towered {
                    0.0
                } else {
                    // no frame and no builder of its own in it: the same answer for every builder of this kind at this
                    // site, kept as the spots' is (v1a04 replayed 32:00: `held.def` 13,105 a game minute, 4,807 of them
                    // through the cache)
                    self.spot_held_memo(p.pos, b, &raid, en_raid, whole, None)
                };
                // only the risk the job adds: a builder that declines it stands where it is, at that place's risk.
                // Charged whole, a job at home beside the builder cost it `b_risk=168` it bore either way (v1a35
                // f=23701, every option), and doing nothing read as the safe choice while the metal was thrown away
                let risk = self.at_stake(g, eco, b) * (self.spot_held_memo(o.pos, b, &raid, en_raid, whole, None) - own).max(0.0) * exposure(reach, p.busy);
                p.value -= risk;
                p.risk += risk;
                p.face -= risk;
                p.note
                    .push_str(&format!("[b_risk={risk:.0} b_won={own:.2}]"));
            }
        }
        let mut com_risks: Vec<f32> = Vec::new();
        if b.commander {
            let stake = self.at_stake(g, eco, b);
            let hold = self.com_hold();
            // every job, the extractors too (mex.rs keeps only the spot's record for the commander)
            com_risks.reserve(out.len());
            for p in out.iter_mut() {
                let (risk, on_way, pts, reach, caught, stay) = self.com_risk_rel(
                    g,
                    b,
                    o.def,
                    o.pos,
                    p.pos,
                    p.busy,
                    stake,
                    hold,
                    (ready, raider),
                );
                com_risks.push(risk);
                p.value -= risk;
                p.risk += risk;
                p.face -= risk;
                p.note
                    .push_str(&format!("[com_risk={risk:.0} stay={stay:.0} way={on_way:.2} pts={pts} stake={stake:.0} hold={hold:.2} reach={reach:.0} caught={caught:.2}]"));
            }
        }
        // the way there: a builder walking through a tower's reach is shot for the time it is in it, and stands in it
        // while it builds when the site is covered (rs111: the commander sent to a Tidal Generator in Hooked's pond past
        // Guard #3259, seen since f=7350; the site itself was out of the Guard's reach, `energy:armtide@1560,1032 held=0.98`,
        // and it died there at 5:01 with our army 770 against 454)
        if b.speed > 0.0 {
            let stake = self.at_stake(g, eco, b);
            let mine = self.priced(b, eco);
            // the way to a site is weighed once for all the jobs there (a spot's extractor, its energy kinds, its towers share
            // one route): only the seconds built there differ. And a job already worth nothing is never taken, so its way
            // is not weighed (bb10 31:00: `route_fire` 44,898 times a game minute, one route per job)
            let mut ways: Vec<(Vec3, (f32, f32, f32, f32, usize), f32)> = Vec::new();
            // - and their army on the road, for every builder that walks: only the commander's way counted those that move
            // (`com_risk_rel`). The Advanced Construction Vehicle #4587 was sent 102 s west for `cormoho@1280,320 v=15293
            // risk=0`, their tanks (`corraid`) and Thugs known by it, and was killed among them at (4797,1812) (the
            // owner's game of 2026-12-23, f=27842-28621)
            let movers = if b.commander || b.flies { Vec::new() } else { self.way_foes(b) };
            for p in out.iter_mut() {
                // (a job under way is asked what their fire adds whatever it is worth now: `foe_undoes`)
                if p.value <= 0.0 && !self.foe_asked.get() {
                    continue;
                }
                let (w, met) = match ways.iter().find(|w| w.0.d2(&p.pos) <= f32::EPSILON) {
                    Some(w) => (w.1, w.2),
                    None => {
                        let w = self.route_fire(g, b, o.pos, p.pos);
                        let met = self.way_met(g, b, b.health, (o.pos, p.pos), (w.0, 0.0), &movers);
                        ways.push((p.pos, w, met));
                        (w, met)
                    }
                };
                if met > 0.0 {
                    let risk = way_loss(met, stake, p.value);
                    p.value -= risk;
                    p.risk += risk;
                    p.face -= risk;
                    p.note.push_str(&format!("[way_met={risk:.0} share={met:.2}]"));
                }
                let tb = (p.busy - self.travel_secs(g, b, o.pos, p.pos)).max(0.0);
                let (secs, dmg, n) = (w.0 + tb * w.2, w.1 + tb * w.3, w.4);
                if dmg <= 0.0 {
                    continue;
                }
                let risk = if dmg >= b.health {
                    stake
                } else {
                    mine * dmg / b.health.max(f32::EPSILON)
                };
                p.value -= risk;
                p.risk += risk;
                p.face -= risk;
                p.note.push_str(&format!(
                    "[route_fire={risk:.0} secs={secs:.1} dmg={dmg:.0} pts={n}]"
                ));
            }
        }
        // the commander's jobs that carry a risk of its own are kept for the radar's price (`eye_trips`), every risk in.
        // Not one that a foe we see now, or a tower we know, can have in range by its end: that one needs no radar to show
        if b.commander && only.is_none() && !self.foe_asked.get() {
            let known: Vec<(Vec3, f32, f32)> = self
                .world
                .enemies
                .values()
                .filter_map(|e| self.def(e.def).filter(|d| d.is_armed()).map(|d| (e, d)))
                .filter(|(e, d)| e.los || e.radar || !d.mobile)
                .map(|(e, d)| (e.pos, self.world.reach(e.id, d), if d.mobile { d.speed } else { 0.0 }))
                .collect();
            *self.com_trips.borrow_mut() = out
                .iter()
                .zip(&com_risks)
                .filter(|(p, r)| **r > 0.0 && p.what != "radar" && p.value.is_finite() && p.busy.is_finite())
                .filter(|(p, _)| !known.iter().any(|k| k.0.d2(&p.pos) <= k.1 + k.2 * p.busy))
                .map(|(p, &risk)| Trip { pos: p.pos, busy: p.busy, worth: p.value + risk, risk })
                .collect();
            // - and paid to the radars in this very list: read from the round before, the first trips that carried a risk
            // (v1a90 f=4232) paid nothing to the radar weighed beside them
            for p in out.iter_mut().filter(|p| p.what == "radar") {
                let Some(d) = self.def(p.def) else { continue };
                let radars = self.radars_up(p.def, o.id);
                let trips = self.eye_trips(g, eco, p.pos, d.radar, (h - p.busy).max(0.0), &radars);
                p.value += trips;
                p.face += trips;
                p.note.push_str(&format!("[trips={trips:.0} of={}]", self.com_trips.borrow().len()));
            }
        }
        // one site per lab, the better one once every risk is in: a player builds the lab once, at the better place.
        // Two sites of one lab read as two labs to the order search, which planned both and put energy first (rs164 and
        // rs165 0:50: `lab@2864,272` and `lab@2384,1408` in one order, `energy@2536,1368 first`; no lab until 6:26)
        let mut keep = vec![true; out.len()];
        for i in 0..out.len() {
            if out[i].what == "lab"
                && out
                    .iter()
                    .any(|q| q.what == "lab" && q.def == out[i].def && q.value > out[i].value)
            {
                keep[i] = false;
            }
        }
        // the dropped site goes into the kept one's note, so the log shows both places and why one won
        let dropped: Vec<(i32, String)> = out
            .iter()
            .zip(&keep)
            .filter(|(_, k)| !**k)
            .map(|(p, _)| {
                (
                    p.def,
                    format!(
                        "[other_site@{:.0},{:.0} v={:.0} {}]",
                        p.pos.x, p.pos.z, p.value, p.note
                    ),
                )
            })
            .collect();
        let mut k = keep.into_iter();
        out.retain(|_| k.next().unwrap_or(true));
        for (def, n) in dropped {
            if let Some(p) = out.iter_mut().find(|p| p.what == "lab" && p.def == def) {
                p.note.push_str(&n);
            }
        }
        // a job at a site out of reach takes for ever (`travel_secs` infinite, see [ANV-STUCK]): it is no job
        out.retain(|p| p.busy.is_finite() && p.value.is_finite());
        // nor is one where a frame of ours was just killed, while its killer lives and was not seen outside its reach
        // of the site since (`frame_killed`): what happened there is the forecast
        if !(self.frame_killed.is_empty() && self.frame_dark.is_empty()) {
            out.retain(|p| !self.killed_site(p.pos, self.def(p.def).map_or(0.0, footprint_half)));
        }
        // an extractor the energy can't pay for from the second its builder stands at its spot waits (`walked`, above)
        if !walked.is_empty() {
            out.retain(|p| {
                let Some(d) = self.def(p.def).filter(|d| walked.iter().any(|w| w.0 == d.id)) else {
                    return true;
                };
                let tt = self.travel_secs(g, b, o.pos, p.pos);
                let secs = self.frame_secs(b, d, p.pos);
                self.e_decide(g, bid, d.id, tt, 0.0, secs, d.cost_e, self.e_stands(g, d), false).is_none()
            });
        }
        self.drop_late(bid, g, &mut out);
        // what this builder's list holds is what the lab's forecast may hand it: a builder with no extractor among its
        // jobs takes no open spot, whatever the forecast gave it. Counted as a taker, the commander at base stood
        // before every open spot in the lab's schedule, and the lab made one constructor in five minutes (v1a38
        // f=4861: the commander's jobs `energy:armsolar v=2 | radar:armrad v=7` while the lab read `armcv=0.041
        // [best=385 jobs=44 frees=114/7 spot=1216,3408:v=749]`; one Construction Vehicle and 6 extractors at 5:00,
        // the three same-map winners 2 by 3:00, 4-7 by 6:00 and 13-18 extractors, runs/replays.db 57d1df/18a204/ea2503)
        if only.is_none() {
            let has = out.iter().any(|p| self.def(p.def).is_some_and(|d| d.extracts > 0.0));
            let mut ns = self.no_spot.borrow_mut();
            ns.retain(|u| self.world.own.contains_key(u));
            if has {
                ns.remove(&bid);
            } else {
                ns.insert(bid);
            }
        }
        self.job_time("after", &mut tj);
        out
    }

    /// Their fighters on the ground that can hurt builder `b` and that we know the place of (in sight, on radar, or standing
    /// where nobody has looked since: `World::stands`), each as (where, its way a second, its reach, its fire on it). Read
    /// once for all the places a builder weighs
    fn way_foes(&self, b: &Def) -> Vec<(Vec3, Vec3, f32, f32)> {
        self.world
            .enemies
            .values()
            .filter(|e| self.world.stands(e, &self.defs))
            .filter_map(|e| {
                let d = self.def(e.def).filter(|d| d.mobile && !d.flies && d.is_armed() && (!d.builder || d.commander))?;
                let vel = if e.stood() { Vec3::default() } else { Vec3::new(e.vel.x * FPS, 0.0, e.vel.z * FPS) };
                Some((e.pos, vel, self.defs.range_vs(d, b), self.defs.dps(d, b)))
            })
            .filter(|f| f.2 > 0.0 && f.3 > 0.0)
            .collect()
    }

    /// The share of builder `b`, `hp` left, lost to `foes` (`way_foes`) on its walk from `from` to `to`: each met where its
    /// own way and the walk cross (`met_on`). One that moves is there as often as a raider read as coming that many seconds
    /// ahead did come this game (`threat_came`): a raider passing by far off takes little, one that stands on the road is
    /// there. The walk takes `walk` seconds and is followed by `stand` at its end: 0 for a job being priced, whose site is
    /// its own to price (`exposure`). One too far off to meet it in that time at both their speeds is left out before the
    /// route is asked
    fn way_met(&self, g: &Game, b: &Def, hp: f32, (from, to): (Vec3, Vec3), (walk, stand): (f32, f32), foes: &[(Vec3, Vec3, f32, f32)]) -> f32 {
        let near = |f: &&(Vec3, Vec3, f32, f32)| from.d2(&f.0) <= f.2 + b.speed * walk + f.1.d2(&Vec3::default()) * (walk + stand);
        if !foes.iter().any(|f| near(&f)) {
            return 0.0;
        }
        self.tally("ask.way");
        let route = self.walk_route(g, b.path_type, from, to, b.build_distance);
        let route = if route.len() >= 2 { route } else { vec![from, to] };
        let by = foes
            .iter()
            .filter(near)
            .filter_map(|&(at, vel, r, dps)| {
                let (first, secs) = met_on(&route, b.speed, stand, at, vel, r)?;
                let came = if vel.x == 0.0 && vel.z == 0.0 { 1.0 } else { self.threat_came(first) };
                Some((came, secs * dps))
            })
            .collect();
        share_met(by, hp)
    }

    /// The fire a builder takes on its way from `from` to `to` and while it builds there `tb` seconds: for each enemy
    /// tower we know of that can hurt it (and each walker, for a builder that flies), the stretch of the route inside the tower's reach (the engine's route; the
    /// straight line when the engine gives none) at the builder's speed. Returns (seconds under fire, damage, route
    /// points used, 0 for the straight line). A tower is looked at only when the route can touch its reach: a path of
    /// length l from a to b has every point p with |a-p| + |p-b| <= l.
    /// The seconds built at `to` are the caller's: the result is (seconds under fire on the way, damage on the way, the
    /// towers covering the site, their damage a second there, route points used).
    pub fn route_fire(&self, g: &Game, b: &Def, from: Vec3, to: Vec3) -> (f32, f32, f32, f32, usize) {
        let towers: Vec<(Vec3, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| {
                // the reach against this builder's own kind (`range_vs`): a Crasher's on the ground is 0, on aircraft
                // 760-800, so nothing that fires only at aircraft was on a Construction Aircraft's way (3,080 of them
                // lost to Crashers at 10:00-16:00, sims vx1-8)
                let t = self.def(e.def).filter(|t| t.is_armed() && (!t.mobile || b.flies))?;
                let r = self.defs.range_vs(t, b);
                // a builder that flies meets their walkers' anti-air too, which no raid on the ground counts. One out of
                // sight is anywhere within its walk since: it has a place in its reach for that reach's share of the ground
                // it may stand on
                let chance = if !t.mobile || e.los || e.radar {
                    1.0
                } else {
                    (r / e.uncertainty(&self.defs, g.frame, t.speed).max(f32::EPSILON)).powi(2).min(1.0)
                };
                Some((e.pos, r, self.defs.dps(t, b) * chance))
            })
            .filter(|t| t.1 > 0.0 && t.2 > 0.0)
            .collect();
        if towers.is_empty() {
            return (0.0, 0.0, 0.0, 0.0, 0);
        }
        let l = {
            let _t = TimeOnDrop::new(self, "route_fire");
            self.walk_len(b, from, to)
        };
        let near: Vec<&(Vec3, f32, f32)> = towers
            .iter()
            .filter(|t| t.0.d2(&from) + t.0.d2(&to) - 2.0 * t.1 <= l)
            .collect();
        if near.is_empty() {
            return (0.0, 0.0, 0.0, 0.0, 0);
        }
        let route = self.walk_route(g, b.path_type, from, to, b.build_distance);
        let n = route.len();
        let route = if n >= 2 { route } else { vec![from, to] };
        let end = *route.last().unwrap_or(&to);
        let (mut secs, mut dmg, mut cover, mut cover_dps) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for t in near {
            let mut inside = 0.0;
            for w in route.windows(2) {
                inside += chord(w[0], w[1], t.0, t.1);
            }
            // along: the stretch of its way (`route`) inside the tower's reach
            let s = inside / b.speed.max(f32::EPSILON);
            secs += s;
            dmg += s * t.2;
            if end.d2(&t.0) <= t.1 {
                cover += 1.0;
                cover_dps += t.2;
            }
        }
        (secs, dmg, cover, cover_dps, n)
    }

    /// What a lab at `pos` is worth for the `metal` it turns into units while it works: the best of putting it all into
    /// one fighter (the force it makes against the enemy putting the same metal into theirs, less the metal) or of the
    /// constructor it would make (that constructor's best job, less its cost).
    /// The lab works from `from` seconds on for `span` seconds: only the units out before the armies meet fight there
    /// (the share they move); the rest is the metal they take, at its price (rs051: 8 Bot Labs, each valued as if all
    /// it would make over the horizon stood at the next meeting).
    #[allow(clippy::too_many_arguments)]
    /// The metal one energy costs to make: the cheapest energy producer our builders can put up, its metal over the
    /// energy it makes in `h` seconds (wind and tide as `energy_rate` reads them). Infinite with none.
    pub(crate) fn energy_make_price(&self, g: &Game, h: f32) -> f32 {
        let mut opts: Vec<i32> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .filter(|d| d.builder)
            .flat_map(|d| d.options.iter().copied())
            .collect();
        opts.sort_unstable();
        opts.dedup();
        opts.iter()
            .filter_map(|&i| self.def(i))
            .filter(|d| !d.mobile)
            .filter_map(|d| {
                let e = energy_rate(d, g) * h - d.cost_e;
                (e > 0.0).then(|| d.cost_m / e)
            })
            .fold(f32::INFINITY, f32::min)
    }

    /// How far past the builder's reach the next job of its plan may go up when the ground it was planned on is taken:
    /// the walk there holds back that job and every one after it, each its value over the horizon a second, so it pays
    /// while the walk's seconds x (the job + the rest) stay under the horizon x the job; past that the job is worth
    /// less than the wait and the plan is let go. 0 for a job with no value of its own (one carried out).
    /// Looked for within the reach alone, the second Solar of the opening plan (extractor, two Solars, the Vehicle Plant)
    /// had no site beside the extractor at (1408,2800): the plan was let go at f=676 in all of sims tw1-9, the energy
    /// store full then, and the Bot Lab went up at 0:24 on one Solar with one extractor, 4.3 metal/s at 1:00 against
    /// the 8.9 of the 3 same-map winners (57d1df6a, 18a2046b, ea25036b: three extractors by 0:52, the plant at 1:10-1:22)
    fn plan_stray(&self, g: &Game, bid: i32) -> f32 {
        let speed = self.world.own.get(&bid).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.speed);
        let Some(plan) = self.plans.get(&bid) else { return 0.0 };
        let v = plan.jobs.front().map_or(0.0, |j| j.0.value.max(0.0));
        let all: f32 = plan.jobs.iter().map(|j| j.0.value.max(0.0)).sum();
        if all > 0.0 { speed * self.horizon(g) * v / all } else { 0.0 }
    }

    /// What a building of `d`, worth `worth` while it stands, loses at `at` to the raid that can come there once it is
    /// up, and the share of that raid it is held at: the standing loss of every job (`up_risk` in `jobs`), asked for the
    /// place an order puts it at
    pub(crate) fn stand_loss(&self, g: &Game, eco: &Eco, d: &Def, at: Vec3, worth: f32) -> (f32, f32) {
        let (whole, raider, ready) = self.spot_hold(g);
        let (raid, hp, _) = self.raid_aimed(g, at, ready, raider, || self.raid_first(g, at, ready, raider));
        let reach = self.raid_come(g, at, (ready, raider), 0.0, Some(at));
        let up = self.lab_held(g, at, d, &raid, hp, whole, reach);
        let (back, again) = self.retake_memo(at, &raid, whole);
        let gone = (1.0 - again) + again * (back / self.horizon(g).max(f32::EPSILON)).min(1.0);
        ((eco.cost(d) + worth.max(0.0) * gone).max(0.0) * (1.0 - up), up)
    }

    /// Whether the building of job `j`, next in an order whose builder then stands at `stand`, goes back to the site it
    /// was priced at (the seconds of that walk), or goes up beside the stand (None). Its worth and its danger were priced
    /// at its own site: beside the stand it loses what a raid takes there beyond what one takes at its own site
    /// (`stand_loss`), and going back it is had that much later. The larger of the two is avoided. Put beside the stand
    /// whatever stood there, four Solars planned at home (`energy@840,2568 up=0.98`) went up at the forward extractor
    /// (1184,3328) in every memory game: 15 of 33 so placed were dead by 5:00, none of 39 at home (sims nR_0-7), and with
    /// the energy went the extractors (nR_2, sL_2: none begun 3:09-4:23). The 3 same-map winners' first Solars stood
    /// 88-319 from their plant, two of 14 further (57d1df6a, 18a2046b, ea25036b)
    /// - a tower is left where it was: what it is worth is the place it covers, no loss of its own (`up_risk`)
    fn goes_back(&self, g: &Game, eco: &Eco, b: &Def, stand: Vec3, j: &Pick) -> Option<f32> {
        let d = self.def(j.def).filter(|d| !d.is_mex() && !d.factory && !d.is_armed())?;
        if stand.d2(&j.pos) <= b.build_distance {
            return None;
        }
        let walk = self.travel_secs(g, b, stand, j.pos);
        let worth = (j.value + j.risk).max(0.0);
        let more = self.stand_loss(g, eco, d, stand, worth).0 - self.stand_loss(g, eco, d, j.pos, worth).0;
        back_pays(more, worth, walk, self.horizon(g)).then_some(walk)
    }

    /// Where a job goes up after one at `from`: beside the builder's stand when the ground there takes its kind,
    /// read off the ground we hold (its water depth, a unit fact's least depth, a vent for a Geothermal), else at
    /// its own site. The order and the plan want only the walk, none to a site within reach; the site itself is
    /// the engine's when the job is issued, searched from the stand (`next as planned`), and no other part reads
    /// a plan's later sites. Asked of the engine for each pair the order takes, 10 of a 45 ms frame's 16 searches
    /// (gate23 replayed f=10561, a new Construction Bot's first pick: Solars and Radars after extractors as far as
    /// (6200,4264)); a full base shows at the issue, where a plan with no site is let go
    fn beside(&self, def: i32, own: Vec3, from: Vec3) -> Vec3 {
        let fits = self.def(def).is_some_and(|d| {
            let depth = self.ground.get().map_or(0.0, |gr| gr.depth_at(from));
            !d.is_mex()
                && !d.factory
                && !d.need_geo
                && if d.min_water > 0.0 { depth >= d.min_water } else { depth <= 0.0 || d.in_water }
        });
        if fits { from } else { own }
    }

    /// The enemy kinds the army weighs against (`force_ctx().them()`), as one number: a lab kind chosen against them is
    /// kept while it is the same (`lab_kind`). Their weights move with every metal they spend and are left out: what
    /// can change the lab a player opens is a kind of theirs not seen before, not one more of a kind already weighed
    pub(crate) fn their_kinds_sig(&self) -> u64 {
        let mut k: Vec<i32> = self.force_ctx().them().iter().map(|&(i, _)| i).collect();
        k.sort_unstable();
        k.iter().fold(0xcbf29ce484222325u64, |h, &i| (h ^ i as u32 as u64).wrapping_mul(0x100000001b3))
    }

    /// What `k` more fighters of kind `d` gain over the `alone` the lab makes anyway, less the part of their cost that is
    /// not `free` (metal nothing else spends): the one price of a lab's fighters, read by the lab's pick (`lab_picks`)
    /// and by the builder weighed to help it (`assist_lab`). Each had its own, and the decision split in two: the plant
    /// made a fighter at a median 8.8 per metal while the builder beside it read its help at 1.7 and refused 326 of 435
    /// (sims cal11_1-16, before 10:00), metal standing in the store and the army at 5:00 200 against the same-map
    /// winners' 468-815 (owner, 2026-12-14: "why did you vive plant it's own brain?")
    pub(crate) fn fighters_gain(&self, d: &Def, alone: f32, k: f32, free: f32) -> f32 {
        let cost = d.value(self.defs.e_per_m).max(f32::EPSILON);
        let force = |n: f32| if n > 0.0 { self.force_value(d, n, n * cost) } else { 0.0 };
        self.did_rel(d) * (force(alone + k) - force(alone)) - (k * cost - free).max(0.0)
    }

    /// What a lab of kind `lab` at `pos` is worth over `span` seconds from `from`, fed `metal` and `energy`: the force of
    /// the best fighter it makes of them (as many as the scarcer of the two pays for, whole units), with the metal it
    /// leaves in the store worth itself while there is room, and the split with the first constructors' jobs where
    /// those add to it
    pub fn lab_output_value(
        &self,
        g: &Game,
        eco: &Eco,
        lab: &Def,
        pos: Vec3,
        metal: f32,
        energy: f32,
        from: f32,
        span: f32,
    ) -> f32 {
        // scarce metal raises all a lab makes alike, its constructors' jobs and its fighters' fights, so what it makes is
        // chosen and valued with metal at 1, as the lab's own pick does (`lab_picks`), and the whole is priced after. Priced
        // on the constructors' jobs alone, five Advanced Construction Vehicles read 5x what the lab then saw in them and
        // the fighters 1x: the Advanced Vehicle Plant was bought at `pM=5.03 made=57238 split=armavp 5xarmacv` and
        // made artillery at `armmart=4.053` against `armacv=0.936` (sim wl2 f=15813, 20460; wl3 f=18259, 22920): 8,100 metal
        // of advanced labs at 50 metal/s, income flat for ten minutes, no win. None of the 3 same-map winners built an
        // advanced lab (57d1df6a, 18a2046b, ea25036b). Below 1 the price is metal thrown away, not a shortage: kept
        if eco.p_m > 1.0 {
            let fe = Eco { p_m: 1.0, ..eco.clone() };
            return eco.p_m * self.lab_output_value(g, &fe, lab, pos, metal, energy, from, span);
        }
        // Read off one curve a plant and place, worked out once a 10 s round (`plant_round`, `read_news`), not asked afresh for each builder's own flow and seconds: 16,103 valuations in
        // 31 minutes for 1,074 plants and places a 10 s, 3,293 in one minute (v1a80 replayed, n7)
        // - what limits it, the metal or the energy, as a share of its full draw (`lab_draw`)
        // - the seconds it has, at the nearest doubling, the worth taken by the second
        let (dm, de) = self.lab_draw(lab);
        if span <= 0.0 || dm <= 0.0 {
            return 0.0;
        }
        let by_e = if de > 0.0 { energy / (de * span) } else { f32::INFINITY };
        let share = (metal / (dm * span)).min(by_e);
        let doubling = span.log2().round();
        let whole = doubling.exp2();
        let at = |k: usize| -> f32 {
            let key = (lab.id, pos.x.to_bits(), pos.z.to_bits(), doubling as i32, k, eco.p_m < 1.0);
            if let Some(v) = self.kept(&self.lab_out_cache, &key) {
                return v;
            }
            let s = LAB_SHARES[k];
            let v = self.lab_output_now(g, eco, lab, pos, dm * whole * s, de * whole * s, whole);
            self.lab_out_cache.put(key, v);
            v
        };
        on_curve(&LAB_SHARES, share, at) * span / whole
    }

    /// `lab_output_value` worked out: what the lab's metal and energy over `span` make, at metal price at most 1
    fn lab_output_now(&self, g: &Game, eco: &Eco, lab: &Def, pos: Vec3, metal: f32, energy: f32, span: f32) -> f32 {
        let _t = TimeOnDrop::new(self, "lab.out");
        let ev = self.defs.e_per_m;
        // every unit made joins the army and fights for the rest of the game, the enemy putting the same metal into its
        // best answer (force_value's `their_metal`). Counted by force only up to the first raid's arrival (meet_secs,
        // ~60 s on Comet Catcher) and as metal x price after, every lab started later read its units as metal alone: all
        // kinds equal, so the lab that spends fastest won (gate23 sim f=16200: `armhp` 2557 metal -> 612 against
        // `armlab` 2245 -> 73, a Hovercraft Platform on a land map where 0 of 3 same-map winners built one and 2 of 110
        // 1v1 winners did, both on Supreme Isthmus) and units of spilled metal (p_m ~0) were worth nothing
        let early = 1.0;
        // the fighters this metal and energy make in the lab's best kind for it, and that kind
        let fight_of = |metal: f32, energy: f32| -> (f32, i32) {
            lab.options
                .iter()
                .filter_map(|&o| self.def(o))
                .filter(|d| d.mobile && self.is_fighter(d))
                .map(|d| {
                    // the metal is what nobody else spends (the flow is capped there): it would sit in the store, worth
                    // itself while there is room - the lab is worth the force it makes of it beyond that. A unit takes its
                    // metal and its energy: as many are made as the scarcer of the two pays for
                    let by_m = metal / d.cost_m.max(f32::EPSILON);
                    // and no more than the lab builds in the span: one every build time / build power seconds. Counted by
                    // the metal alone, a lab made as many Halberds as its metal paid for, however long each took (owner,
                    // 2026-12-11: "YOU WILL PICK HALBERDS AGAIN ... DONT EVEN KNOW HOW MANY YOUD BUILD PER MINUTE": the
                    // Hovercraft Platform first at f=361 in sim gateC; a Halberd's 3000 build time at 150 build power is
                    // 20 s, three a minute)
                    let by_t = span * lab.build_speed / d.build_time.max(f32::EPSILON);
                    let n = if d.cost_e > 0.0 {
                        by_m.min(energy / d.cost_e)
                    } else {
                        by_m
                    }
                    .min(by_t);
                    let used = n * d.cost_m;
                    // only as much as the store has room for would keep: the rest overflows, worth nothing unspent
                    let kept = used.min((eco.m_sto - eco.m_cur).max(0.0));
                    let ne = n * early;
                    // none made before the meeting moves no share: the metal alone (as constructor_value's `worth`)
                    // a lab makes whole units: the force of each whole count is worked out once a frame and the part
                    // unit between two counts read on the line between them. Valued at every metal level the stream
                    // steps through, each a new count, 19 lab valuations took 25 of a 45 ms frame (v1a01 replayed 25:00,
                    // `lab.out=25/19`) for counts that repeat from one level and one site to the next
                    let whole = |k: i32| -> (f32, f32) {
                        if k <= 0 {
                            return (0.0, 0.0);
                        }
                        let key = (d.id, k);
                        if let Some(v) = self.kept(&self.whole_force_cache, &key) {
                            return v;
                        }
                        let v = self.force_value_t(d, k as f32, k as f32 * d.value(ev));
                        self.whole_force_cache.put(key, v);
                        v
                    };
                    let (force, lasts) = if ne > 0.0 {
                        let k = ne.floor();
                        let (lo, _) = whole(k as i32);
                        let (hi, t) = whole(k as i32 + 1);
                        (lo + (ne - k) * (hi - lo), t)
                    } else {
                        (0.0, 0.0)
                    };
                    // ...and only from when it is where the fights are. `force` is what the units win in a fight
                    // (`force_value_t`, the square law), a stock the army holds while it lives, not a rate earned while
                    // it shoots: the walk delays it, it does not divide it. Read as a duty cycle (lasts / (lasts + walk)),
                    // every fighter kept 2-14% of its force (decide --labs on v1a42 f=3541: Pawn 0.038, Blitz 0.041,
                    // Halberd 0.103) and the constructors a lab makes chose the lab: the Hovercraft Platform for 12
                    // Construction Hovercraft (`split=armhp 12xarmch`) where the 3 same-map winners on Comet Catcher built
                    // a Vehicle Plant. A unit is of use from its walk to the fights (`map_reach`: the mean walk from our
                    // start to the map's spots at the kind's speed over the ground, `reached` the share of spots it gets
                    // to at all) and its turn to face them, `arrive`, until the span ends; made evenly over the span, the
                    // army stands at the fights for ((span - arrive) / span)^2 of what it would if it stood there the
                    // moment it was made (the integral of span - t - arrive over the units' birth times t, against that of
                    // span - t). A big map takes more from a slow kind, a hill shuts out the kinds that can't climb it
                    let (secs, reached) = super::start::map_reach(self, g, d, false);
                    // and turning to face a fight from any side, half a turn off on the mean: 90 degrees at the kind's
                    // turn rate. A vehicle turns 2-4 times slower than a bot (Stumpy 56, Janus 45 deg/s; Pawn 200, Hammer
                    // 207) (owner, 2026-11-24: "are you aware of the unit turning rates and how they negatively impact
                    // vehicle macro?"; 2026-12-11: "VEHICLES COST A LOT OF METAL PER UNIT AND ARE MORE MOBILE BUT LESS
                    // MANEUVERABLE")
                    let turn = if d.turn_rate > 0.0 { 90.0 / d.turn_rate } else { 0.0 };
                    let _ = lasts;
                    let stand = ((span - secs - turn) / span.max(f32::EPSILON)).max(0.0);
                    let present = reached * stand * stand;
                    // - and by what the kind has done against what they field now (`did_rel`), as the lab's own pick weighs
                    // it (`fighters_gain`): one price for a kind, whether a lab is bought for it or makes it. Left out here,
                    // the Advanced Vehicle Plant's units counted at their forecast while their record against Karganeths,
                    // Tzars and Shivas read far under it, the T3 gantry read below it (`alt=-2652 v=-18450`, sim jf1
                    // f=45422), went up at 31:40 against their Gantry at 21:40, and their T3 dealt 62% of the metal
                    // destroyed of ours in the last six minutes (jf1, jf2, jf4 alike)
                    let did = self.did_rel(d);
                    (did * force * present + (used - ne * d.cost_m) * eco.p_m - kept, d.id)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap_or((f32::MIN, -1))
        };
        // kept for the frame: the fighters of a metal and energy hang on the lab's kinds and the frame's force and store
        // alone, not on where the lab stands, and a lab kind was valued with the same metal at each site and for each lab
        // of its kind, every stream step again: 22 valuations of 36 steps of every fighter in one 53 ms frame, `lab.out`
        // 12 ms (gate23 replayed f=10561, a Construction Bot weighing the labs and a turret at our two Bot Labs)
        let fight_of = |metal: f32, energy: f32| -> (f32, i32) {
            let key = (lab.id, metal.to_bits(), energy.to_bits(), eco.p_m.to_bits(), (eco.m_sto - eco.m_cur).to_bits(), span.to_bits());
            if let Some(v) = self.kept(&self.fight_of_cache, &key) {
                return v;
            }
            let v = fight_of(metal, energy);
            self.fight_of_cache.put(key, v);
            v
        };
        let (fight0, _) = fight_of(metal, energy);
        // a lab makes constructors and fighters of the rest of the metal, not one or the other: as many constructors as
        // add more by their jobs (`constructor_stream`, each later one's gain) than the fighters their metal would have
        // made (rs228: the advanced lab's Advanced Construction Bot never counted beside its fighters; gate21: one counted,
        // so the upgrades it could do in parallel read as one at a time). The metal pays for at most what it buys
        let mut best = fight0;
        // (said beside the split: the fighters alone, what the split had to beat)
        let mut split = String::new();
        let t_streams = TimeOnDrop::new(self, "lab.streams");
        let streams = self.constructor_streams(g, eco, lab, pos);
        drop(t_streams);
        for (ci, stream) in streams.iter() {
            let Some(c) = self.def(*ci) else { continue };
            let by_m = metal / c.cost_m.max(f32::EPSILON);
            let afford = if c.cost_e > 0.0 {
                by_m.min(energy / c.cost_e)
            } else {
                by_m
            };
            // its energy at the converter's rate (its metal is paid out of the fighters' metal)
            let e_cost = c.cost_e / ev;
            // the jobs of the first s constructors, s up to what the metal pays for and while each adds
            let mut js = vec![0.0f32];
            for (i, &gain) in stream.iter().enumerate() {
                if i as f32 + 1.0 > afford || gain - e_cost <= 0.0 {
                    break;
                }
                js.push(js[i] + gain - e_cost);
            }
            // the split against their best reply (`split_value`), for the lab's fighter by that same measure: chosen once
            // until the news, every fighter weighed at the metal of the first look, and the one kept for the other metal
            // levels. Weighed for every fighter at every metal level a builder's pick asked, it ran 35,826 times a game
            // minute (v1a04 replayed, 41:00, `lab.split`); weighed only for the fighter `fight_of` ranks first (its
            // whole-game force, not the split against their reply), the Vehicle Plant read with a Pincer, the Bot Lab
            // with a Centurion and the Hovercraft Platform first at 0:36 (v1a31 f=1: `split=armvp 3xarmbeaver +armpincer`;
            // the 3 same-map winners: a Vehicle Plant, Rovers)
            let split_of = |d: &Def| -> (f32, usize, usize, i32) {
                let key = (
                    lab.id,
                    c.id,
                    d.id,
                    metal.to_bits(),
                    energy.to_bits(),
                    span.to_bits(),
                    js.last().copied().unwrap_or(0.0).to_bits(),
                );
                if let Some(v) = self.kept(&self.split_cache, &key) {
                    return v;
                }
                let _ts = TimeOnDrop::new(self, "lab.split");
                let v = self.split_value(g, d, c, metal, energy, &js, span, lab.build_speed);
                self.split_cache.put(key, v);
                v
            };
            // - with no constructor of `c` adding a job (`js` its zero alone) the split is the fighters alone against
            // their reply, both sides' jobs none: it is worth 0 (`split_value`, `held * (0 + 0)`), which beats the
            // fighters alone only where they are worth less. Weighed anyway, every fighter of the lab was weighed for a
            // split that could not be taken, and the fighter it ranked first, a tie of zeros, was kept for the lab and
            // constructor until the news (`split_fighter`), whatever jobs the next look's constructors had: `lab.split`
            // 2,058-2,386 calls a game minute, over the part's limit, at 12:00-13:00 on all 4 seeds of the gate's game
            // against BARb_det (hf_0-3, 2026-12-21)
            if js.len() < 2 && best >= 0.0 {
                continue;
            }
            let fighter = self.memo(&self.split_fighter, (lab.id, c.id), "lab.fighter", -1, || {
                lab.options
                    .iter()
                    .filter_map(|&o| self.def(o))
                    .filter(|d| d.mobile && self.is_fighter(d))
                    // every fighter the lab makes, its tier against theirs read in its force value alone (`MixSum`: the
                    // shots a cheap one soaks). Of its inputs our labs done are spot news, at which this memo is forgotten
                    .map(|d| (split_of(d).0, d.id))
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .map_or(-1, |x| x.1)
            });
            if let Some(d) = self.def(fighter) {
                let (v, si, ti, r) = split_of(d);
                if v > best {
                    best = v;
                    split = format!(
                        "{} {si}x{} +{} | them {ti} +{}",
                        lab.name,
                        c.name,
                        d.name,
                        self.def(r).map_or("-", |x| x.name.as_str())
                    );
                }
            }
        }
        // written on every valuation, "-" for none: kept from an earlier lab, the Hovercraft Platform's pick printed the
        // Vehicle Plant's split (sim comp2 f=7351 `lab:armhp ... split=armvp 5xarmcv +armfav`)
        *self.split_note.borrow_mut() = if split.is_empty() { "-".to_string() } else { split } + &format!(" fight={fight0:.0}");
        // a lab with constructors and no job for them makes nothing worth its metal: nothing, not f32::MIN
        if best == f32::MIN
            && lab
                .options
                .iter()
                .filter_map(|&o| self.def(o))
                .any(|d| d.mobile && d.builder && !d.is_armed())
        {
            0.0
        } else {
            best
        }
    }

    /// An armed enemy with a finished building or a constructor of ours (other than `me`) in its reach: it stands at what
    /// it fires on, so a fight with it comes to us at any speed (rs203 f=4605-4631, rs204 f=4620-4736, rs205 f=10470).
    /// Its reach is its range plus what it moves between two shots: a raider strafing between our Solars fires on one
    /// after another, and at its range alone it read as a faster foe moving on while the commander held 64-214 off each
    /// one an Incisor burnt (rs214 2:30-4:28: `fight ... corgator#10230:94@323` then `hold`, 8 Solars lost). And only a
    /// building the commander (`me` at `from`, as `md`) reaches before it is down (its hp over the raider's dps on it):
    /// one it gets to after saves nothing and the raider has moved on (rs215 f=10245: a Grunt 1856 off read as on ours
    /// and walked to for 17 s, no job built, while the extractor and Construction Bot it fired on were lost anyway)
    fn at_ours(&self, e: &crate::world::Enemy, me: i32, from: Vec3, md: &Def) -> bool {
        self.def(e.def).is_some_and(|ed| {
            // what can't walk to ours and shoot it is at ours only where the commander has it in reach already (no life of
            // ours is at stake below): the line says so, no walk is asked
            if !(ed.is_armed() && ed.mobile) {
                return self.line_own(md, from, e.pos, md.range_ground) <= 0.0;
            }
            let close = self.walk_own(md, from, e.pos, md.range_ground);
            let between = ed
                .weapons
                .iter()
                .filter(|w| !w.manual && w.damages.iter().any(|d| *d > 0.0))
                .map(|w| w.reload)
                .fold(0.0f32, f32::max);
            // at ours when we come: what it can walk to while we close is shot one after the other, so we come in time while
            // their lives together outlast the walk. Asked also to be at one now (in its reach, between shots), a Grunt in our
            // base 100 s chasing a fleeing Construction Vehicle 235-276 off read as at nothing, and the commander held 900 off
            // (v1a32 f=13680-14760, `on_ours=0`: the radar, 4 extractors, a Solar, the Construction Turret lost). Read off
            // the one under fire alone, an extractor dying before the walk ended read as nothing to walk to, and the
            // commander held 700 off while one Grunt took the field one extractor at a time (v1a31 f=5505-7125:
            // `hold t_kill=1.3 near=764 on_ours=0`; 0 extractors at 4:00 and 6:00, the same-map winners 7 and 15)
            let reach = self.world.reach(e.id, ed);
            let mut lives = 0.0f32;
            for b in self.world.own.values().filter(|b| b.done && b.id != me) {
                let gap = b.pos.d2(&e.pos);
                if gap > reach + ed.speed * (between + close) {
                    continue;
                }
                let Some(bd) = self.def(b.def).filter(|bd| !bd.mobile || bd.builder) else { continue };
                let hp = if b.hp > 0.0 { b.hp } else { bd.health };
                lives += bd.kill_secs(hp, self.dps_vs(ed, &[(b.def, 1.0)]).max(f32::EPSILON));
            }
            close <= lives
        })
    }

    /// The fire a unit of ours is under now, as damage a second, and from whom (the attackers we know of): each shooter's
    /// hits over its own reload (`fire_rate`).
    fn fire_on(&self, g: &Game, o: &crate::world::Own) -> (f32, Vec<i32>) {
        let (dps, mut who) = fire_rate(&o.hits, g.frame, |a| self.shot_gap(a));
        who.retain(|a| self.world.enemies.contains_key(a));
        (dps, who)
    }

    /// Frames between two shots of the enemy `id`, by its slowest weapon that fires by itself: how long a hit of its
    /// stands for its fire (`fire_on`), and how long the hit is kept. None for a shooter we don't know
    fn shot_gap(&self, id: i32) -> Option<i32> {
        let ed = self.def(self.world.enemies.get(&id)?.def)?;
        let secs = ed.weapons.iter().filter(|w| !w.manual && w.damages.iter().any(|d| *d > 0.0)).map(|w| w.reload).fold(0.0f32, f32::max);
        (secs > 0.0).then(|| (secs * FPS).ceil() as i32)
    }

    /// Seconds before an enemy's fire turns to our unit `me` at `from`: none unless it is busy at a building or constructor
    /// of ours (`at_ours`). Then it fires as the engine picks for it: every 65 frames an auto-targeting weapon takes the
    /// target of least priority in its reach (CWeapon::AllowWeaponAutoTarget, CGameHelper::GenerateWeaponTargets:
    /// `(dist * proximityPriority + range * 0.4 + 100) * (its damage a second + target hp) / (damage on target * power)`),
    /// so ours it ranks before `me` are killed first, each in its hp over its dps on it, and then it is on `me`. Read as
    /// its fire spread evenly over all of ours in its reach, two Banishers razing our base read 2 dps each on the commander;
    /// it fought, they turned to it at 133 each the next look and it died (gate03 f=44940-45135, `#16192:2/1.0` then
    /// `#16192:133/1.1`). Its own worth in the pick (power, health, armour) makes a commander a target taken early.
    /// Unread: a weapon's bad-target category, a Lua target weight, the angle it faces (SCRIPT_SIGHT.md)
    fn turn_to(&self, e: &crate::world::Enemy, ed: &Def, me: i32, from: Vec3, md: &Def) -> f32 {
        if !self.at_ours(e, me, from, md) {
            return 0.0;
        }
        let Some(w) = ed
            .weapons
            .iter()
            .filter(|w| !w.shield && !w.manual && w.reload > 0.0)
            .max_by(|a, b| {
                (a.damages.first().copied().unwrap_or(0.0) * a.salvo / a.reload)
                    .total_cmp(&(b.damages.first().copied().unwrap_or(0.0) * b.salvo / b.reload))
            })
        else {
            return 0.0;
        };
        let reach = self.world.reach(e.id, ed);
        let sec = w.damages.first().copied().unwrap_or(0.0) * w.salvo / w.reload;
        // the engine's pick value of one of ours (lower is taken first); its floor on the damage is the engine's own
        let pick = |at: Vec3, bd: &Def, hp: f32| -> f32 {
            let dist = at.d2(&e.pos);
            let dmg = w.damages.get(bd.armor).copied().unwrap_or(0.0).max(0.0001);
            (dist * w.proximity + w.range * 0.4 + 100.0) * (sec + hp) / (dmg * bd.power.max(f32::EPSILON))
        };
        let my_hp = self.world.own.get(&me).map(|o| o.hp).filter(|h| *h > 0.0).unwrap_or(md.health);
        let mine = pick(from, md, my_hp);
        self.world
            .own
            .values()
            .filter(|b| b.done && b.id != me && b.pos.d2(&e.pos) <= reach)
            .filter_map(|b| {
                let bd = self.def(b.def)?;
                let hp = if b.hp > 0.0 { b.hp } else { bd.health };
                let dps = self.dps_vs(ed, &[(b.def, 1.0)]);
                (dps > 0.0 && pick(b.pos, bd, hp) < mine).then(|| bd.kill_secs(hp, dps))
            })
            .sum()
    }

    /// Whether our unit `o` takes fire now: any damage per second from the hits it took recently (`fire_on`)
    pub fn under_fire(&self, g: &Game, o: &crate::world::Own) -> bool {
        self.fire_on(g, o).0 > 0.0
    }

    /// What is left of the frame the builder `o` stands at, in seconds at its own build power: none when it builds
    /// nothing or is not there yet (safety's threat: a raider that gets there later finds the frame done)
    pub fn frame_left(&self, o: &crate::world::Own, d: &Def) -> Option<f32> {
        match o.job {
            Job::Build { def, pos } => self.def(def).and_then(|bd| {
                self.world
                    .own
                    .values()
                    .filter(|q| {
                        !q.done
                            && q.def == def
                            && q.pos.d2(&pos) <= (bd.xsize.max(bd.zsize).max(1) * 8) as f32
                    })
                    .map(|q| {
                        let part = (q.hp / bd.health.max(f32::EPSILON)).clamp(0.0, 1.0);
                        bd.build_time * (1.0 - part) / d.build_speed.max(f32::EPSILON)
                    })
                    .next()
                    .filter(|_| {
                        o.pos.d2(&pos) <= d.build_distance + (bd.xsize.max(bd.zsize) * 8) as f32
                    })
            }),
            _ => None,
        }
    }

    /// What threatens a builder: the fire it takes, or, not hit yet, the armed enemies coming at it. Coming is what a
    /// player reads off the raider's heading: it is on its way when its line of travel passes within its reach of the
    /// builder ahead of it, and it gets there before the builder could reach cover (the nearest of our army or home).
    /// A player pulls the constructor when the raider shows, not when it fires (rs077: 45 of 47 constructors died within
    /// 60 s of a leave that began at t_die=0.2-6). Any heading with a part toward the builder was read as coming: in
    /// rs173 two Construction Bots 1400-2300 from a Grunt in BARb's half (blip #18578, read by its speed) left it 31
    /// times, each leave cut by the next job pick, and no extractor stood until 9:00 (`mex=0` at every ANV-CHECK).
    /// The third is the seconds before the first of that fire lands: 0 for fire taken, the walk of the nearest coming.
    /// The lead class of a forecast `t` seconds ahead: whole powers of two of its seconds (0-1, 1-3, 3-7, ...), each
    /// twice as far ahead as the last, as far as the counts kept
    fn lead_class(t: f32) -> usize {
        ((t.max(0.0) + 1.0).log2() as usize).min(15)
    }

    /// How often a raider read as coming for a builder `t` seconds ahead did come, measured this game (`threat_hits`): the
    /// forecast itself counts as one that came, so it is believed whole until one is seen to fail
    pub fn threat_came(&self, t: f32) -> f32 {
        let (hit, n) = self.threat_hits.borrow()[Self::lead_class(t)];
        (hit + 1) as f32 / (n + 1) as f32
    }

    /// The forecasts whose time has come are set against what the raider did: in reach of where the builder stood, or of
    /// the builder where it is now (one that fled and was followed), by the frame the leave counted on. A raider out of
    /// sight and radar then shows nothing either way and is not counted
    fn threat_settle(&self, g: &mut Game) {
        let mut fc = self.threat_fc.borrow_mut();
        if fc.is_empty() {
            return;
        }
        let mut hits = self.threat_hits.borrow_mut();
        let was = *hits;
        fc.retain(|&(b, e), &mut (due, at, reach, class)| {
            let seen = self.world.enemies.get(&e).filter(|x| x.los || x.radar);
            let came = seen.is_some_and(|x| {
                x.pos.d2(&at) <= reach || self.world.own.get(&b).is_some_and(|o| x.pos.d2(&o.pos) <= reach)
            });
            if came {
                hits[class].0 += 1;
                hits[class].1 += 1;
                return false;
            }
            if g.frame < due {
                return true;
            }
            if seen.is_some() {
                hits[class].1 += 1;
            }
            false
        });
        if *hits != was {
            g.log(&format!(
                "[ANV-SAFE] f={} forecasts came/all by lead (s, doubling): {}",
                g.frame,
                hits.iter()
                    .enumerate()
                    .filter(|(_, x)| x.1 > 0)
                    .map(|(i, x)| format!("<{}:{}/{}", (1u32 << (i + 1)) - 1, x.0, x.1))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
        }
    }

    /// The threat to our builder `o`, as (dps on it, the enemy ids, seconds until the first fires): the fire it takes
    /// now if any; else each armed ground unit of theirs seen or on radar whose line of travel brings the builder into
    /// its reach before the builder could walk to cover (the nearest army group, or home) and before its frame is done.
    /// Each such claim is kept to be checked later (`threat_settle`)
    pub fn threat(&self, g: &Game, o: &crate::world::Own, army: &[Vec3]) -> (f32, Vec<i32>, f32) {
        let (mut dps_in, mut who) = self.fire_on(g, o);
        if dps_in > 0.0 {
            return (dps_in, who, 0.0);
        }
        let Some(d) = self.def(o.def) else {
            return (0.0, who, 0.0);
        };
        let mut first = f32::INFINITY;
        // each walk read from the cover to the builder: the ground's steps cost the same both ways, and a walk's field is
        // made at its end. Ended at each group, whose place is its first unit's and moves, a field was made for every
        // group at every look: `walk_field` 31,895 of 47,019 a game minute asked by no part, 7,923 of 16,792 of them
        // here (sims ia4 and who4, 14:00), the limit 2,160. Ended at the builder, its cover points share one field
        //
        // and asked only once a foe's line of travel brings it into reach: with none on its way the walk decides nothing,
        // and asked for every builder at every look it was 1,402 of the fields of a 14-minute game (sim who4)
        let mut t_safe: Option<f32> = None;
        let mut safe_t = || {
            *t_safe.get_or_insert_with(|| {
                let from: Vec<Vec3> = army.iter().copied().chain(std::iter::once(self.home)).collect();
                super::est::walk::nearest_of(
                    from.len(),
                    |i| self.line_own(d, from[i], o.pos, 0.0),
                    |i| self.walk_own(d, from[i], o.pos, 0.0),
                )
                .map_or(f32::INFINITY, |x| x.0)
            })
        };
        // the frame it stands at finishes in what is left of its build time at its own build power: a raider that gets
        // there later finds it done, and the builder leaves then. Left at once, the frame decays and the metal in it is
        // lost (rs183 2:20: three Construction Bots left frames 82-91% built for one Gator 981-1523 off, `t_die=8.1`, none
        // came back, one extractor at 3:00). A shortage slows the build; the frame's own progress shows the pace so far
        let finish = self.frame_left(o, d);
        for e in self.world.enemies.values().filter(|e| e.los || e.radar) {
            let Some(ed) = self
                .def(e.def)
                .filter(|ed| ed.mobile && ed.is_armed() && !ed.flies)
            else {
                continue;
            };
            let hit = self.defs.dps(ed, d);
            let reach = self.defs.range_vs(ed, d);
            let v = (e.vel.x * e.vel.x + e.vel.z * e.vel.z).sqrt();
            if hit <= 0.0 || v <= 0.0 {
                continue;
            }
            // the builder against the enemy's line of travel: how far ahead along it, and how far off it
            let (rx, rz) = (o.pos.x - e.pos.x, o.pos.z - e.pos.z);
            let along = (rx * e.vel.x + rz * e.vel.z) / v;
            let off2 = (rx * rx + rz * rz - along * along).max(0.0);
            if along <= 0.0 || off2 > reach * reach {
                continue;
            }
            // it fires from where its reach first touches the builder on that line
            // along: their line of travel as they move now, the way they are already walking
            let t_arrive =
                (along - (reach * reach - off2).sqrt()).max(0.0) / ed.speed.max(f32::EPSILON);
            if finish.is_none_or(|f| f >= t_arrive) && t_arrive <= safe_t() {
                let t_safe = safe_t();
                // the claim, kept to be checked (`threat_settle`): in reach by the time the walk to cover would take
                self.threat_fc.borrow_mut().entry((o.id, e.id)).or_insert((
                    g.frame + (t_safe * FPS).ceil() as i32,
                    o.pos,
                    reach,
                    Self::lead_class(t_arrive),
                ));
                dps_in += hit;
                who.push(e.id);
                first = first.min(t_arrive);
            }
        }
        (dps_in, who, if first.is_finite() { first } else { 0.0 })
    }

    /// A builder under fire does what a player does with it: it fights back if it kills what shoots it before it dies,
    /// else it leaves for the army (or home), and picks a job again once the fire stops. It dies in hp / the dps it
    /// takes; it kills in their hp / its dps on them (rs065: the commander stood 18 s on a lab while one Grunt took it
    /// from 3724 hp to 0; rs061: a Leveler killed it at base on a build - nothing ever read that it was hit)
    pub fn safety(&mut self, g: &mut Game) {
        let _scope = crate::tape::Scope::new("safety");
        let ids: Vec<i32> = self
            .world
            .own
            .values()
            .filter(|o| {
                o.done
                    && !self.army.has(o.id)
                    && self
                        .def(o.def)
                        .is_some_and(|d| d.builder && !d.factory && d.mobile)
            })
            .map(|o| o.id)
            .collect();
        // the army as cover, as a player reads it: in groups. A member within its weapon's reach of a group's first fights
        // with it, so the group holds one place, its first unit's. Weighed member by member, every leave priced one walk
        // to each unit of the army, a new course each time: `path waypoint@safety` 4,764 and `path init@safety` 268 a
        // game minute at 19:00, the most of any part that grew with the units (rs275 replayed)
        let mut army: Vec<Vec3> = Vec::new();
        for o in self.army.members.iter().filter_map(|u| self.world.own.get(u)) {
            let reach = self.def(o.def).map_or(0.0, |d| d.range_ground);
            if !army.iter().any(|p| p.d2(&o.pos) <= reach) {
                army.push(o.pos);
            }
        }
        self.threat_settle(g);
        // cloak: who leaves under it this tick; the rest that wear it stop paying for it
        let mut hide: Vec<i32> = Vec::new();
        let mut left: Vec<(i32, Option<(Vec3, i32)>)> = Vec::new();
        // a leave sent at `at` is on its way while it is the last order sent to the unit and younger than the slowest
        // arrival measured (none measured: not known to be on its way)
        let (delay, frame) = (self.order_delay, g.frame);
        let going_of = move |last: Option<i32>, at: i32| delay > 0 && frame - at <= delay && last == Some(at);
        // under threat itself: no longer on a rescue (it fights or leaves as below)
        let mut threatened: Vec<i32> = Vec::new();
        let mut aimed: Vec<(i32, i32)> = Vec::new();
        let eco = self.eco(g);
        let ends = self.setup.modoption("deathmode").is_none_or(|m| m == "com");
        let everything: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .map(|d| d.value(self.defs.e_per_m))
            .sum();
        for id in ids {
            let Some(o) = self.world.own.get(&id) else {
                continue;
            };
            let Some(d) = self.def(o.def) else { continue };
            let (mut dps_in, who, mut fire_at) = self.threat(g, o, &army);
            if dps_in <= 0.0 {
                // a fight it took on holds while one of its foes is still there to fight: seen, and no farther off than
                // when the fight began. A raider weaving toward and away reads as a threat one tick and none the next,
                // and on the quiet tick the job pick sent the commander off to build (rs180 f=4320-4421: `fight` at
                // 4320 and 4350 against Incisor #16061 699 off, `build:armvp` at 4364, `build:armlab` at 4421, the
                // commander standing from 2:30 to 3:30 while that Incisor killed an extractor, two Construction Bots
                // and a Twilight). One moving off ends it: it is driven away, and following it is the chase that took the
                // commander 1100 from home (rs180 f=9090-10320)
                if let Some(foes) = self.engaged.get(&id) {
                    let on = foes.iter().any(|(f, d0)| {
                        self.world
                            .enemies
                            .get(f)
                            .is_some_and(|e| (e.los || e.radar) && e.pos.d2(&o.pos) <= *d0)
                    });
                    // - and the fight order stands 10 s from when it was sent (the owner's REDECIDE rule): a Grunt stepping
                    // past where it was met for one look ended the fight 15 frames after it began, the pick gave a job and
                    // the next look fought again (sim rc4b f=14505 fight, 14520 over, 14521 pick, 14640 fight: the
                    // commander's churn stop at f=15016, 11 orders in 47 s, against corak #1848 and #1862). Only while it
                    // has that order: walked out, there is nothing left for the 10 s to keep (sim idle24, `on_idle`)
                    let ordered = g.order_on_way(id) || g.unit_order_count(id) > 0;
                    // - and neither does a foe still in sight hold one whose order has run out: the commander reached the end
                    // of its fight walk with a Grunt still seen and stood there with no order (sim vw5 f=12300-12360, the idle
                    // stop at 6:52). The fight is over, and the pick or the next threat gives it work
                    // - and neither rule holds a fight whose foes are all dead: they can't step back into sight, and the walk
                    // to where one was is for nothing. The commander walked 38 s on after a Rover #1106 that had died at
                    // f=3514, its minute having no room, its Solar left and the plant short of energy (sims pc_0, pc_1, pd_0
                    // f=3495-4680: the first constructor at 4:03 for 1:48)
                    let left = foes_left(foes, |f| self.world.enemies.contains_key(f));
                    if left && ordered && (on || !g.order_room(id, crate::game::ORDER_PACE)) {
                        continue;
                    }
                    g.log(&format!(
                        "[ANV-SAFE] f={} {} #{id} fight over at ({:.0},{:.0})",
                        g.frame, d.name, o.pos.x, o.pos.z
                    ));
                    self.engaged.remove(&id);
                    // no stop: the job is freed below and the pick's order replaces the fight's at its next look; one
                    // that finds nothing is stopped there (`search_end` "nothing"). Stopped here, the pick's move came
                    // the next frame, two orders for one (sim hr2a f=12165/12166, the commander's churn stop at 6:45)
                    // - and one whose fight walk ended has no job left: its idle event cleared it while the fight still held
                    // it (`engaged`), so the pick passed it over. Given back only with the fight still its job, no one was
                    // told it was free and it waited for an event of something else: the commander, its walk after Grunt
                    // #1288 done by f=9450, the fight over at 9465, no search by 9510 (sim xf1, the idle stop at 5:17)
                    // - the rescue it was on before the fight ends with it: kept, the unit was not given back and the fight
                    // held it at its own worth after it was over, so the rescue weighed anew was refused each look and the
                    // commander #1000 stood with no order (sim cal16_10 f=9390-9480, `safe v=4428 kept against rescue
                    // v=1385` five times, the idle stop at 5:16). A building still in need takes it again by `take`
                    if matches!(o.job, Job::Fight(_) | Job::None) {
                        self.rescue_at.remove(&id);
                        self.rescue.remove(&id);
                        self.give_back(id, g.frame);
                    }
                    continue;
                }
                // not under threat itself: an armed builder may go to a building of ours under fire
                if d.is_armed() {
                    let rate = self.rescue.get(&id).map_or(o.spend * o.vpm, |r| r.0);
                    let on = match (&o.job, self.rescue.get(&id)) {
                        (Job::Fight(p), Some(r)) => Some((*p, r.1.clone())),
                        _ => None,
                    };
                    let pick = self.rescue_target(g, o, d, rate, on, &eco, ends);
                    let (pos, fighting, since) =
                        (o.pos, matches!(o.job, Job::Fight(_)), g.frame - o.job_frame);
                    let name = d.name.clone();
                    let my_speed = d.speed;
                    match pick {
                        Some((to, note, foes, worth, secs)) => {
                            if let Some(r) = self.rescue.get_mut(&id) {
                                r.1 = foes.clone();
                            }
                            // a rescue is for a building, not for the builder's own life: a new one waits until the
                            // builder's last order, whoever gave it, has stood 10 s. Each part held only its own
                            // orders, so the rescue and the pick took turns: the gate game's commander sent at f=22425
                            // to the Metal Extractor at (3312,2736), dropped and given a build at 22726, sent to
                            // (2928,272) at 22965, a build at 23266, ..., the churn stop at 13:17 (11 orders in 58 s)
                            if !fighting
                                && !g.order_room(id, crate::game::ORDER_PACE)
                            {
                                continue;
                            }
                            // the builder is taken from the task it holds only when the rescue saves more than that task
                            // is worth (`take`): one decision tree, the job's claim let go in the same step
                            // - for as long as it is away: the job is resumed after, so it loses that time and no more
                            if (since >= SLOW || !fighting) && !self.take_for(g, id, "rescue", worth, secs) {
                                continue;
                            }
                            if since >= SLOW || !fighting {
                                // straight at the raider it kills first while it is in sight or radar, else to the
                                // building; never a fight order: on one the commander stopped to repair a building
                                // beside it at every step and went 100 in 25 s, while a Grunt killed the Bot Lab 515
                                // off (rs175 f=4830-5600, `building=35` in the capture)
                                // a raider faster than us is not chased: it leaves when hit and the chase holds us
                                // away from both jobs; standing at the building drives it off as well (rs176 2:17-3:26:
                                // the commander after a Rover 146 elmo/s against its 30, 4 shots in 70 s, the half-built
                                // Hovercraft Platform left to decay)
                                let first = foes.first().copied().filter(|f| {
                                    self.world.enemies.get(f).is_some_and(|e| {
                                        (e.los || e.radar)
                                            && self
                                                .def(e.def)
                                                .is_some_and(|ed| ed.speed <= my_speed)
                                    })
                                });
                                // the same raider or the same place as the order under way is not ordered again: re-sent
                                // at every check the commander was told 'go there' every 15 frames while it walked there
                                // (self16 t1 3:00, #1008 to the lab 10 times, `same=Some(true)`)
                                let sent = self.rescue.get(&id).and_then(|r| r.2);
                                let key = (first, if first.is_some() { Vec3::default() } else { to });
                                let again = fighting && sent == Some(key);
                                // another raider or place within 10 s of the last rescue order is not ordered: the walk
                                // under way stands (owner, 2026-12-11: "you are allowed to redecide every 10 seconds
                                // max"; sim ch4 f=9510-9795 the commander sent to the Metal Extractor at (1968,3296),
                                // then at (1296,3696) 285 frames later after the same raider, the churn stop at 5:48)
                                // Only while it has that order: the commander #1000 at its Solar, the raider since in
                                // sight, was held from it with nothing to do (sim vc2 f=12105-12270, vc4 f=14100-14340,
                                // the idle stops at 6:49 and 7:58)
                                let ordered = g.order_on_way(id) || g.unit_order_count(id) > 0;
                                // there, and the same raider or place still its best: carried out, back to the jobs
                                if again && !ordered {
                                    self.rescue_at.remove(&id);
                                    if let Some(r) = self.rescue.remove(&id) {
                                        self.rescue_ran(g, id, &r.1, pos, my_speed);
                                    }
                                    g.log(&format!("[ANV-RESCUE] f={} {} #{id} there, done at ({:.0},{:.0})", g.frame, name, pos.x, pos.z));
                                    self.give_back(id, g.frame);
                                    continue;
                                }
                                if fighting
                                    && !again
                                    && ordered
                                    && !g.order_room(id, crate::game::ORDER_PACE)
                                {
                                    continue;
                                }
                                let how = match first {
                                    Some(f) => {
                                        if !again {
                                            if self.chain(g, id, "safe") {
                                                g.attack(id, f, 0);
                                            }
                                        }
                                        format!("attack #{f}")
                                    }
                                    None => {
                                        if !again {
                                            self.army_move(g, id, to, "safe");
                                        }
                                        "move".to_string()
                                    }
                                };
                                let how = if again { format!("{how} (under way)") } else { how };
                                g.log(&format!(
                                    "[ANV-RESCUE] f={} {} #{id} at ({:.0},{:.0}) to ({:.0},{:.0}) {how} rate={rate:.1} {note}",
                                    g.frame, name, pos.x, pos.z, to.x, to.z
                                ));
                                self.rescue.insert(id, (rate, foes, Some(key)));
                                if !again {
                                    self.rescue_at.insert(id, g.frame);
                                }
                                if !fighting {
                                    self.claims.retain(|c| c.2 != id);
                                }
                                if let Some(o) = self.world.own.get_mut(&id) {
                                    o.job = Job::Fight(to);
                                    o.spend = 0.0;
                                    o.job_frame = g.frame;
                                }
                            }
                        }
                        None => {
                            // a rescue ordered under 10 s ago is held, not dropped: the owner's limit on deciding anew
                            // (2026-12-11, "you are allowed to redecide every 10 seconds max"). Dropped on the next
                            // look, it cost three orders a turn, rescue move, stop, the pick's new job: sim ch3 f=7335
                            // the commander sent to the Metal Extractor at (2400,2928), 'done' at 7365 when a Pawn 352
                            // off counted as answering it, sent again at 7635 and done at 7755, the churn gate's stop
                            // at 4:39 (11 orders in 1,696 frames). Only while it has that order: walked out, there is nothing
                            // left for the 10 s to keep, as for a fight's (sim idle28: the commander #1008 at its Solar from
                            // f=14910, held to 14925, its next order there only past 14970, the idle stop at 8:19)
                            let ordered = g.order_on_way(id) || g.unit_order_count(id) > 0;
                            if ordered && !g.order_room(id, crate::game::ORDER_PACE)
                                && fighting
                            {
                                continue;
                            }
                            // the building is saved or lost: back to the jobs
                            self.rescue_at.remove(&id);
                            if let Some(r) = self.rescue.remove(&id) {
                                g.log(&format!(
                                    "[ANV-RESCUE] f={} {} #{id} done at ({:.0},{:.0})",
                                    g.frame, name, pos.x, pos.z
                                ));
                                self.rescue_ran(g, id, &r.1, pos, my_speed);
                                // no stop: the pick weighs it at the next slow update, and its order replaces the
                                // walk; one that finds nothing is stopped there (`search_end` "nothing")
                                self.give_back(id, g.frame);
                            }
                        }
                    }
                }
                continue;
            }
            threatened.push(id);
            let hp = if o.hp > 0.0 { o.hp } else { d.health };
            let foes: Vec<&crate::world::Enemy> = who
                .iter()
                .filter_map(|a| self.world.enemies.get(a))
                .collect();
            // a faster foe chooses its distance, but where it stands now is measured: a weapon of ours that reaches it there
            // lands now. Read at the foe's own reach alone, a Leveler with 213 hp left, 293 off and inside the commander's
            // 300 laser, read `dps=0 t_kill=inf`, and the commander took its fire from 1887 hp to death without a shot
            // (rs263 f=12330-12570)
            let land = |e: &crate::world::Enemy, ed: &Def| -> f32 {
                let reach = if ed.mobile && ed.speed >= d.speed {
                    self.defs.range_vs(ed, d).min(e.pos.d2(&o.pos))
                } else {
                    0.0
                };
                self.defs
                    .dps_reach(d, ed, 1.0, self.defs.e_ours, self.defs.e_sto_ours, reach)
            };
            let (mut their_hp, mut my_dps) = (0.0f32, 0.0f32);
            // and before it fires it walks into its reach of the nearest, under fire all the way (rs071: the commander
            // fought an Aggravator (corstorm) on t_kill=1.9 from hp 961 down to 214, the estimate never coming true)
            let mut run: f32 = 0.0;
            for e in &foes {
                if let Some(ed) = self.def(e.def) {
                    their_hp += self.world.enemy_hp(e, ed);
                    // one standing at a building or constructor of ours is closed on and every weapon lands, the D-gun too:
                    // read as choosing its distance, BARb's commander in our base was fought by our lasers alone
                    // (rs205 f=10470 `t_kill=172.3 dps=47` against `corcom#11289`, measured 92-154; it left at 0.34 hp)
                    my_dps += if self.at_ours(e, id, o.pos, d) {
                        self.defs
                            .dps_reach(d, ed, 1.0, self.defs.e_ours, self.defs.e_sto_ours, 0.0)
                    } else {
                        land(e, ed)
                    } / foes.len() as f32;
                    // under fire only inside its reach: from where its reach begins (or where it stands, nearer) to
                    // ours. Walked from where it stood, the whole gap was paid: one Grunt still 50 s off on radar read
                    // `t_kill=53.3 taken=3946` against hp 3700 and the commander left its lab-side job at 1:42 (rs171
                    // f=3075, `hold ... t_kill=4.2` once it was there)
                    // along: the band inside its reach, crossed under its fire toward it
                    run = run.max(
                        (e.pos.d2(&o.pos).min(self.defs.range_vs(ed, d)) - d.range_ground).max(0.0)
                            / d.speed.max(f32::EPSILON),
                    );
                }
            }
            let t_kill = if my_dps > 0.0 && their_hp > 0.0 {
                run + their_hp / my_dps
            } else {
                f32::INFINITY
            };
            // and the fight is with what joins it before it is won: every armed enemy we see that has us in its reach
            // within that time fires too and must be killed too (rs073: the commander fought one Brute on t_kill=6.5;
            // 30 frames later 5 were on it, t_die=0.8, and it died at 17:21)
            let (mut their_hp, mut n) = (their_hp, foes.len() as f32);
            let mut my_sum = my_dps * n;
            // each with the seconds before its fire is on us (`turn_to`)
            let mut joined: Vec<(i32, f32)> = Vec::new();
            if t_kill.is_finite() {
                // - a tower too, when its reach covers where we stand or where we would fight from, within our reach of
                // the nearest attacker (rs119: the commander fought toward a Grunt at (1307,929) with BARb's LLT
                // (corllt) by it, `foes=1`, then left at t_die=1.9 with 4 on it and died at 8:13)
                let nearest = foes
                    .iter()
                    .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)))
                    .map(|e| e.pos);
                // and one out of sight now that we remember, where we last saw it: a player keeps the Goliath seen by
                // the base half a minute ago in mind. Weighed by sight alone, the commander walked out after a Mauser
                // 900 off while the Goliath and a Banisher our posts had hunted 400-600 away were out of sight; 3,737 hp
                // to 449 in 7 s and the game (vs103 f=38550-38970; Goliath #8934 seen at (2895,3265) f=37800). An enemy
                // proven gone from where we saw it is dropped from memory (`World`), so what is kept may still be there
                for e in self
                    .world
                    .enemies
                    .values()
                    .filter(|e| !who.contains(&e.id))
                    .filter(|e| e.los || e.radar || self.def(e.def).is_some_and(|ed| ed.mobile))
                {
                    let Some(ed) = self.def(e.def).filter(|ed| ed.is_armed() && !ed.flies) else {
                        continue;
                    };
                    let hit = self.defs.dps(ed, d);
                    // its fire begins when it is in reach and turned to us: a mobile one's walk counts as much as its turn.
                    // Taken as the turn alone, every remembered foe within t_kill's walk fired from the first second: the
                    // commander read `dps_in=1169 t_die=3.2` at full hp with one Gator 742 off and the rest 73-108 s away,
                    // and stood till dead (vs104 f=41460: `#451:241/84.7`, `#24823:400/108.4`, all `@0`)
                    // A tower's begins when we walk into its reach on the way to the fight: one by the attacker counted
                    // from the first second, the commander read 6 towers 2,900 off by a mobile anti-nuke (`cormabm#1426`)
                    // as on it, `dps_in=1932 t_die=1.9` at hp 3700 (vs104 f=41490, replayed with the walk above)
                    let er = self.world.reach(e.id, ed);
                    let turn = if ed.mobile {
                        self.walk_own(ed, e.pos, o.pos, er).max(self.turn_to(e, ed, id, o.pos, d))
                    } else {
                        self.walk_own(d, o.pos, e.pos, er).max(self.turn_to(e, ed, id, o.pos, d))
                    };
                    let joins = if ed.mobile {
                        turn <= t_kill
                    } else {
                        e.pos.d2(&o.pos) <= self.world.reach(e.id, ed)
                            || nearest
                                .is_some_and(|p| e.pos.d2(&p) <= self.world.reach(e.id, ed) + d.range_ground)
                    };
                    if hit > 0.0 && joins {
                        // its fire counts toward how long we last once it is on us; till then, in the line below
                        if turn <= 0.0 {
                            dps_in += hit;
                            fire_at = 0.0;
                        }
                        their_hp += self.world.enemy_hp(e, ed);
                        my_sum += if self.at_ours(e, id, o.pos, d) {
                            self.defs.dps_reach(
                                d,
                                ed,
                                1.0,
                                self.defs.e_ours,
                                self.defs.e_sto_ours,
                                0.0,
                            )
                        } else {
                            land(e, ed)
                        };
                        n += 1.0;
                        joined.push((e.id, turn));
                    }
                }
            }
            let my_dps = my_sum / n.max(1.0);
            let t_kill = if my_dps > 0.0 && their_hp > 0.0 {
                run + their_hp / my_dps
            } else {
                f32::INFINITY
            };
            // - from when the first of it lands: a raider read coming by its heading fires only once it has walked into
            // reach. Taken as firing now, three Grunts 900-980 off read `t_die=4.1` (their walk ~10 s more) and the
            // Construction Bot stayed and left by turns as one Grunt came in and out of the count, 103 leaves before it
            // died (v1a21 f=18510-19230, #21254; 731 leaves in the game, 13 of 16 builders lost within 1 s of one)
            let t_die = fire_at + hp / dps_in;
            // but they don't all fire till the end: it kills them one at a time, and each stops firing once dead. What
            // it takes is each one's dps for as long as that one lives, the one hurting most per second of our fire
            // first; t_kill against t_die counted every attacker alive to the last (rs083: the commander left two
            // Instigators 9 times of 12 on `t_die=29.5 t_kill=39.4 foes=2`, while they lived in the base and killed a
            // Solar and 2 extractors; fought in turn it takes about 3/4 of that)
            // - and its D-gun is paid from one store for the whole fight: priced against each foe alone, every Grunt of eight
            // got the store's shots and died in 1.3-2.0 s; the commander fought at `t_die=5.1 taken=2672` against hp 2859
            // with `e_free=64`, the D-gun silent, and died 9 s later (rs243 f=8475)
            let n_all = (who.len() + joined.len()).max(1) as f32;
            let parts: Vec<(i32, f32, f32, f32)> = who
                .iter()
                .map(|&a| (a, 0.0))
                .chain(joined.iter().copied())
                .filter_map(|(a, turn)| self.world.enemies.get(&a).map(|e| (e, turn)))
                .filter_map(|(e, turn)| {
                    self.def(e.def).map(|ed| {
                        // closed on at a building of ours as in the first sum: read by `dps_ours` alone a Thud razing our
                        // lab outranged and outpaced the commander, `taken=inf`, and it left 25 times while the lab fell
                        // (rs217 f=13935-14850, `t_kill=37.7 taken=inf` 70-150 from Bot Lab #25101)
                        let mine = if self.at_ours(e, id, o.pos, d) {
                            self.defs.dps_reach(
                                d,
                                ed,
                                n_all,
                                self.defs.e_ours,
                                self.defs.e_sto_ours,
                                0.0,
                            )
                        } else {
                            self.defs.dps_ours_n(d, ed, n_all)
                        };
                        let ehp = self.world.enemy_hp(e, ed);
                        // one joining is walked to first, under fire, unless it comes into our reach itself: priced at
                        // our closed-on dps where it stood, two Banishers 500 off read 1.0 s each (gate03 f=44940)
                        let walk = if who.contains(&e.id) {
                            0.0
                        } else {
                            self.walk_own(d, e.pos, o.pos, self.defs.range_vs(d, ed))
                        };
                        (
                            e.id,
                            self.defs.dps(ed, d),
                            if mine > 0.0 {
                                walk + ehp / mine
                            } else {
                                f32::INFINITY
                            },
                            turn,
                        )
                    })
                })
                .collect();
            // each one's fire on us and our seconds to kill it, logged: one we cannot hurt reads `taken=inf`
            let line_why: String = parts
                .iter()
                .map(|(i, h, k, s)| {
                    if *s > 0.0 {
                        format!(" #{i}:{h:.0}/{k:.1}@{s:.1}")
                    } else {
                        format!(" #{i}:{h:.0}/{k:.1}")
                    }
                })
                .collect();
            // each one's fire on us from the second it turns to us (`turn_to`) to the second it is dead
            let mut line: Vec<(f32, f32, f32)> = parts.iter().map(|&(_, h, k, s)| (h, k, s)).collect();
            // one it cannot hurt (it outranges and outpaces us) fires on us while the fight lasts, until the last one it
            // can kill is dead and it walks off; read as forever, a Leveler 700 off (`#2450:106/inf`) made `taken=inf` and the
            // commander left its lab 25 times to three Thuds (rs217 f=13935-14850). With none it can kill, it cannot win
            let taken = if !line.iter().any(|x| x.1.is_finite()) {
                f32::INFINITY
            } else {
                let never: Vec<(f32, f32)> = line.iter().filter(|x| !x.1.is_finite()).map(|x| (x.0, x.2)).collect();
                line.retain(|x| x.1.is_finite());
                line.sort_by(|a, b| (b.0 * a.1).total_cmp(&(a.0 * b.1)));
                let mut t = run;
                let mut sum: f32 = 0.0;
                for &(h, k, s) in &line {
                    t += k;
                    sum += h * (t - s).max(0.0);
                }
                sum + never.iter().map(|&(h, s)| h * (t - s).max(0.0)).sum::<f32>()
            };
            let wins = taken < hp;
            let near = foes
                .iter()
                .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)))
                .map(|e| e.pos);
            // help on the way: a unit of ours that kills the attackers before the builder dies saves it at its post, as a
            // player keeps the constructor building while the commander or a Pawn takes the scout (rs079: 147 leaves in 4
            // min, four Construction Bots fleeing a Rover (corfav) at `t_die=23.9` while the commander fought it at
            // `t_kill=13.8`)
            if !wins && their_hp > 0.0 {
                // asked only whether one is in time, not when the first is: who can't hurt them, or by the line can't be
                // there, is not walked (95,667 walks, v1a80 replayed to 31:11)
                let helped = self
                    .world
                    .own
                    .values()
                    .filter(|q| q.done && q.id != id)
                    .filter_map(|q| {
                        self.def(q.def)
                            .filter(|qd| qd.mobile && qd.is_armed())
                            .map(|qd| (q, qd))
                    })
                    .any(|(q, qd)| {
                        let dps: f32 = foes
                            .iter()
                            .filter_map(|e| self.def(e.def))
                            .map(|ed| self.defs.dps(qd, ed))
                            .sum::<f32>()
                            / foes.len().max(1) as f32;
                        let Some(p) = near.filter(|_| dps > 0.0) else { return false };
                        let left = t_die - their_hp / dps;
                        self.line_own(qd, q.pos, p, qd.range_ground) < left && self.walk_own(qd, q.pos, p, qd.range_ground) < left
                    });
                if helped {
                    continue;
                }
            }
            // a fight it wins is fought where it stands when its reach covers theirs: what hits it is in its reach and it
            // fires while it builds, so walking at them only leaves the job, and a raider faster than it leads it on across
            // the map (rs117: the commander `fight at (2781,1300) to (1212,845)` after one Grunt, from minute 2 to 9 on
            // BARb's half at (461,698), while the Solar it rated v=10296 at home waited and energy stalled minutes 4-10).
            // It walks at them only when one outranges it and it can close on that one; one that outranges it and is
            // faster kites it, and it leaves.
            let outranging: Vec<(i32, &Def)> = foes
                .iter()
                .filter_map(|e| self.def(e.def).map(|ed| (e.id, ed)))
                .filter(|(_, ed)| ed.range_ground > d.range_ground)
                .collect();
            // - but one firing on a building of ours stands there till the building is down: it is not kiting, and the
            // commander closes on it (rs177 8:22-9:00: 44 `leave` at hp 98-100% from Thuds - 45 elmo/s against 37.5, reach
            // over its 300 - shelling the Vehicle Plant and the Bot Lab, `t_die=16.7 t_kill=12.7`; both labs lost)
            let on_ours: Vec<i32> = self
                .world
                .own
                .values()
                .filter(|b| self.def(b.def).is_some_and(|bd| !bd.mobile))
                // - one it reaches before the building is down: after, the walk saves nothing and the raider has moved on.
                // Any building's attackers at any distance read as on ours, so a Grunt coming on was walked at 1856 off
                // instead of met where the commander stood (rs215 f=10245 `fight at (2964,718) to (1108,755)
                // [corak#4469:74@1856]`, 17 s and no job while the extractor it fired on died anyway)
                .flat_map(|b| {
                    let (dps, who) = self.fire_on(g, b);
                    // nobody fires on it: nothing to walk to (176,101 walks to every building of ours, v1a80 replayed)
                    if who.is_empty() {
                        return who;
                    }
                    let hp = if b.hp > 0.0 {
                        b.hp
                    } else {
                        self.def(b.def).map_or(0.0, |bd| bd.health)
                    };
                    let close =
                        self.walk_own(d, o.pos, b.pos, d.range_ground);
                    if close <= hp / dps.max(f32::EPSILON) {
                        who
                    } else {
                        Vec::new()
                    }
                })
                // - and one with a building of ours in its reach, between shots or between targets: read off its shots
                // alone, a Gator on the lab dropped out each reload, read as `coming`, and the hold stopped the fight the
                // commander had picked the tick before (rs203 f=4605 `fight ... corgator#12390`, STOP at f=4631, the
                // commander still 17 s while it burnt the lab; again f=21414/21438). A constructor of ours is in it too: it
                // stands at its job like a building (rs204 f=4620-4736: the hold stopped the commander while a Grunt shot
                // Construction Bot #21145 and then an extractor)
                .chain(
                    self.world
                        .enemies
                        .iter()
                        .filter(|(_, e)| self.at_ours(e, id, o.pos, d))
                        .map(|(&eid, _)| eid),
                )
                .collect();
            // - nor one standing or coming on: kiting is moving off as we close, read off its heading as a player sees it
            // (rs177 f=15960-16050: Thuds standing 520-560 off and firing, `t_die=16.7 t_kill=12.7`, left 32 times)
            let going = |eid: &i32| {
                self.world.enemies.get(eid).is_some_and(|e| {
                    e.vel.x * (e.pos.x - o.pos.x) + e.vel.z * (e.pos.z - o.pos.z) > 0.0
                })
            };
            let kited = !outranging.is_empty()
                && outranging
                    .iter()
                    .all(|(eid, ed)| ed.speed >= d.speed && !on_ours.contains(eid) && going(eid));
            // - with no job too: idle, it waits where it stands for what comes into its reach rather than follow a raider
            // off (rs119: `fight at (1525,975) to (1307,929)` after one Grunt, into an LLT; dead at 8:13)
            // It holds only while what it fights is in its reach, or is a faster foe moving off (the rs117 chase): a foe
            // outside its reach shooting a building of ours is not fought from where it stands (rs179 2:43-2:57: 23 `hold`
            // at (2453,1338), `t_kill=0.7`, no shot fired, while a Grunt killed the Bot Lab frame 180 off and then an
            // extractor frame)
            let first = foes
                .iter()
                .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)));
            let in_reach = first.is_some_and(|e| e.pos.d2(&o.pos) <= d.range_ground);
            let fleeing = first.is_some_and(|e| {
                self.def(e.def).is_some_and(|ed| ed.speed >= d.speed)
                    && going(&e.id)
                    && !on_ours.contains(&e.id)
            });
            // - and one coming on: outranging nothing of ours, it must come into our reach to fire, and the commander fires
            // while it builds; walking at it gives up the job for a fight that comes to it anyway (rs186 f=3105: the
            // commander 280 off its Tidal turned back `fight at (1809,1158) to (2748,1487)` after a Rascal 996 off, the
            // Tidal never built; the Hooked winner f2b2c46a had one at that very site by 0:34). A foe standing still is
            // not coming: it fires on something else (the rs179 Grunt on the Bot Lab)
            // (rs186 decide f=3765: a Gator shooting our Solars read as coming and the commander held while it burnt them)
            let coming = first.is_some_and(|e| {
                !on_ours.contains(&e.id)
                    && e.vel.x * (o.pos.x - e.pos.x) + e.vel.z * (o.pos.z - e.pos.z) > 0.0
            });
            // - and one moving faster than it now, whatever its heading: the fight is its choice, a walk at it can't force
            // one, and the job waits for nothing (rs186 f=3046-3105: a Rascal crossing at 111 elmo/s, firing on a building
            // 996 off, drew the commander off its Tidal). One standing at a building of ours moves at nothing and is
            // walked to (the rs179 Grunt on the Bot Lab frame)
            // A raider firing on a building of ours is not that: it strafes while it fires, faster than the commander, and
            // stays till the building is down, so it is walked to like the others on ours (rs197 f=6825-7080: `hold
            // t_kill=4.7 t_die=39.5` while Incisor #3073 killed 5 Solars ~460 off; engaged later it killed 5 Incisors for
            // 73 hp. rs195 f=4200: Grunt #27508 killed the Tidal 415-720 off the holding commander)
            // Faster by its kind, not by its motion this look: a Gator standing 800 off read as slower, was walked at, turned
            // on the commander (held), stood again (walked at): hold / fight 15 times in a minute (the gate's game in
            // memory, f=16545-17220, Gators #1624 #1673). Its motion counts too, for a blip whose kind we don't know
            let outpaces = first.is_some_and(|e| {
                !on_ours.contains(&e.id)
                    && (self.def(e.def).is_some_and(|ed| ed.speed > d.speed)
                        || (e.vel.x * e.vel.x + e.vel.z * e.vel.z).sqrt() * FPS > d.speed)
            });
            // A fight under way is not stopped to stand: its order fires at what comes into reach on the walk, and stopped
            // it walked again as the foe stepped back out. A Gator strafing our Solars and turning on the commander, in and
            // out of its reach, read `fight` / `hold` 15 times in minute 9 of the gate game in memory (f=16545-17655,
            // Gators #1673 #1953). Only a faster foe running off ends it: the fight is its choice, the walk can't force one
            let fighting = matches!(o.job, Job::Fight(_));
            // A hold keeps a job going (a build, a fight): with none, it is standing with an empty queue under fire, and
            // the fight or the walk to cover below decides instead. Held with no job, the commander stood at (824,2396)
            // f=22530-22620 and f=22980-23070 with 1-5 Blitzes in reach (`hold ... reach=true`, every build of the
            // economy at -85k for its risk), the `idle` stop twice, and the raid took the Vehicle Plant and the base;
            // the game lost at 20:11 (the gate game in memory, 2026-12-20)
            if wins
                && (fighting || o.job != Job::None)
                && near.is_some()
                && outranging.is_empty()
                && (if fighting { fleeing && outpaces } else { in_reach || fleeing || coming || outpaces })
            {
                // a fight that ends here (the faster foe running off) ends as any: the economy's again, its next order in
                // place of the fight's (one with no job no longer holds: above)
                let over = self.commander(id) == "safe" && fighting;
                if g.frame - o.job_frame >= SLOW {
                    g.log(&format!(
                        "[ANV-SAFE] f={} {} #{} hold at ({:.0},{:.0}) hp={hp:.0} dps_in={dps_in:.0} t_die={t_die:.1} fire_at={fire_at:.1} t_kill={t_kill:.1} taken={taken:.0} range={:.0} foes={} near={:.0} reach={in_reach} fleeing={fleeing} coming={coming} outpaces={outpaces} on_ours={}",
                        g.frame, d.name, id, o.pos.x, o.pos.z, d.range_ground, foes.len(),
                        first.map_or(f32::NAN, |e| e.pos.d2(&o.pos)), on_ours.len()
                    ));
                }
                if over {
                    self.give_back(id, g.frame);
                }
                continue;
            }
            // a faster foe that outranges it is not left behind either: it follows and fires the whole walk out, so leaving
            // pays only where the walk to cover costs less than the fight (rs155 6:38-8:00: the commander left one Brute
            // 105 times in a row, `t_die=33.7 t_kill=5.0 taken=405` at hp=2723, cut each time by the next job pick, built
            // nothing and fell from 2723 hp to 1711; the Brute followed it all the way). The walk is the one to home or
            // the army, whichever is nearer
            let chased = kited && {
                // read from the cover to the builder, one field for all its cover points (`threat`)
                let cover = army
                    .iter()
                    .chain(std::iter::once(&self.home))
                    .map(|p| self.walk_own(d, *p, o.pos, 0.0))
                    .fold(f32::INFINITY, f32::min);
                dps_in * cover >= taken
            };
            // a fight nothing of ours needs is the commander's own choice, and it pays only if what it kills is worth the
            // share of its hp it gives, of the game it carries: `taken=1630` of 2931 for one tower 427 off in their half
            // read as won, and it walked on at 1410 hp to die to the raiders behind it (rs246 f=21060-22399)
            let chosen = on_ours.is_empty() && d.commander && ends;
            // its verdict is logged (`chose=kill/hp-share`): rs247's spectator could not tell a refusal from no fight
            let mut cover_why = String::new();
            let mut stay_why = String::new();
            // - and the walk to it: from where it stands to where its weapon reaches the foe it walks at, then the fight
            // there, against what can come there (`help_risk`, as a build at that place is charged). The fight was priced
            // by the foes in sight alone: the commander left our base's cover for one Grunt 763 off (`taken=71`) and was
            // among 11 of theirs 12 s later, 45 within 1,000; for one Aggravator 707 off (`taken=176`), and was among 12,
            // while an extractor beside that place read `com_risk=36172` the same second (sims vw2 f=28470-30187, vw7
            // f=22695-23444, both games lost there). Not walked to, the foe is fired on once it comes into reach
            let walk_risk = if d.commander && ends && wins {
                let at = foes
                    .iter()
                    .filter(|e| self.def(e.def).is_some_and(|ed| ed.range_ground > d.range_ground))
                    .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)))
                    .map(|e| e.pos)
                    .or(near);
                at.map_or(0.0, |p| {
                    let far = p.d2(&o.pos);
                    let go = (far - d.range_ground).max(0.0) / far.max(f32::EPSILON);
                    if go <= 0.0 {
                        return 0.0;
                    }
                    let q = Vec3::new(o.pos.x + (p.x - o.pos.x) * go, p.y, o.pos.z + (p.z - o.pos.z) * go);
                    self.help_risk(g, &eco, id, q, t_kill)
                })
            } else {
                0.0
            };
            // what stands in those foes' reach is what the fight saves, with the foes it kills: the walk is taken for that
            // - and what outranges it gives the whole stake to stand under, as a tower does (`standing` below): no unit
            // walks off a fight (the owner's 2026-12-10 rule), so standing there deals nothing and dies. The walk at it
            // was refused on its risk (`pays=false` at `wins=true t_kill=7.0 t_die=17.6`) and the commander stood under
            // one Arbiter #4536 from 3,700 hp to dead at (1537,2476), the game lost at 20:34 (sim seed_od5_3
            // f=36705-37018)
            // - only by those that reach it where it stands: one that outranges it from out of its own reach is not firing
            // on it, and standing gives nothing. Read by range alone, one Reaper 1,407 off held the commander off, and the
            // walk to it paid whatever it risked: it walked 1,400 into their side (`fight at (1715,2502) to (3117,2625)`),
            // stayed to reclaim the wrecks there and was shot by a Goliath (sim seed_od9_1 f=35880-36964, the game lost at
            // 20:33)
            let held_off = !foes.is_empty()
                && foes.iter().all(|e| {
                    self.def(e.def).is_some_and(|ed| {
                        (!ed.mobile || self.world.reach(e.id, ed) > d.range_ground)
                            && e.pos.d2(&o.pos) <= self.world.reach(e.id, ed)
                    })
                })
                && !in_reach;
            let mut gain = 0.0f32;
            // what the fight brings: the foes it kills, and what of ours stands in their reach
            let brings = || {
                let kill: f32 = foes.iter().filter_map(|e| self.def(e.def)).map(|ed| self.priced(ed, &eco)).sum();
                let saved: f32 = self
                    .world
                    .own
                    .values()
                    .filter(|b| b.id != id)
                    .filter(|b| {
                        foes.iter().any(|e| {
                            self.def(e.def).is_some_and(|ed| e.pos.d2(&b.pos) <= self.world.reach(e.id, ed))
                        })
                    })
                    .filter_map(|b| self.def(b.def))
                    .map(|bd| self.priced(bd, &eco))
                    .sum();
                kill + saved
            };
            let walk_pays = walk_risk <= 0.0 || held_off || {
                gain = brings();
                cover_why += &format!(" walk={walk_risk:.0}/{gain:.0}");
                gain > walk_risk
            };
            let pays = walk_pays && (!chosen || {
                let kill: f32 = foes
                    .iter()
                    .filter_map(|e| self.def(e.def))
                    .map(|ed| self.priced(ed, &eco))
                    .sum();
                let stake = self.at_stake(g, &eco, d);
                let give = (taken / hp.max(f32::EPSILON)).min(1.0) * stake;
                cover_why += &format!(" chose={kill:.0}/{give:.0}");
                // ... set against staying, not against nothing: no unit walks off (the stay below), and a standing weapon
                // never leaves, so staying under it gives the whole stake. Weighed as if staying cost nothing, the
                // commander refused to fight one Exploiter (`chose=273/43516`), stood at its extractor under it for 15 s
                // and the game was lost at 8:29 (sim es20 f=14803-15270)
                let standing = foes.iter().all(|e| self.def(e.def).is_some_and(|ed| !ed.mobile));
                standing || held_off || kill > give
            });
            // a walk out begun is walked: it turns back to fight only where the walk itself costs more than the fight
            // (`chased`), not because one of those firing on it left sight for a look. Judged afresh each look, the
            // commander turned `leave` / `fight` 12 times in a minute as `taken` read 5850, 3692, 6011 of its 3700 hp
            // with four, then five of the same foes counted (the gate tape in memory, f=52605-52635)
            let walking_out = self
                .leave_to
                .get(&id)
                .is_some_and(|l| l.0.d2(&o.pos) > d.speed * SLOW as f32 / FPS);
            let can_fight = wins && near.is_some() && (!kited || chased) && (!walking_out || chased);
            let target = foes
                .iter()
                .filter(|e| self.def(e.def).is_some_and(|ed| ed.range_ground > d.range_ground))
                .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)))
                .map(|e| e.pos)
                .or(near)
                .unwrap_or(o.pos);
            let (what, to) = if can_fight && pays {
                ("fight", target)
            } else {
                // away from what shoots it: the nearest of our army that stands farther from the attackers than the
                // builder does, else home (rs068: armck #21011 left 'to' the army, which was the fight, t_die=0.6)
                // - where the fire comes from: the foes weighed by their fire on it. The nearest one alone pointed the walk into
                // the others and turned it with each step (rs243 f=8550-8730: `to (1242,724)`, `(1358,751)`, `(1262,572)`,
                // `(1271,451)` with home at (2530,1374); dead at (1422,723))
                // - and the shooters it only hears, where their shots came from (World::Own::heard), each at the fire it
                // took from it in the window: unweighed, a commander shot from the dark had no threat to walk off and
                // stood (owner's games 2026-12-06, `foes=0`, three commanders)
                // - from where it fires, at its weapon's reach along the shot (`Own::heard`'s last): read from the nearest
                // place it could stand unseen (our sight) with its whole reach about that, a Catapult heard from (2299,2608)
                // 450 off put 1,020 of walk between the commander and the edge of its reach, every cover read more fire
                // than its hp (`cover=[home:shot ...:6531 ...:10007]`, hp 3305), and it stood at (1944,2884) till dead:
                // all 4 memory games on the v1a68 tape lost so, to Catapults, a Tremor and a Poison Arrow at 28:59-31:05
                // (sims tg_0..3)
                let span = (2 * SLOW) as f32 / FPS;
                let heard: Vec<(Vec3, f32, f32)> = o
                    .heard
                    .iter()
                    .filter(|h| g.frame - h.0 <= 2 * SLOW)
                    .map(|h| (h.4, h.2, h.3 / span))
                    .collect();
                let (fx, fz, fw) = foes
                    .iter()
                    .filter_map(|e| self.def(e.def).map(|ed| (e.pos, self.defs.dps(ed, d))))
                    .chain(heard.iter().map(|h| (h.0, h.2)))
                    .fold((0.0f32, 0.0f32, 0.0f32), |(x, z, w), (p, h)| {
                        (x + p.x * h, z + p.z * h, w + h)
                    });
                let threat = if fw > 0.0 {
                    Vec3::new(fx / fw, o.pos.y, fz / fw)
                } else {
                    near.unwrap_or(o.pos)
                };
                // - and out of the reach of every armed enemy we see there, or it stands under their fire still (rs074: the
                // commander 'left' to the nearest Pawn for 108 s, inside the Aggravators' 475 reach, and died at 13:13)
                let shot = |p: &Vec3| {
                    self.world
                        .enemies
                        .values()
                        // a tower seen stays where it was (`foe_reach`)
                        .filter(|e| e.los || e.radar || self.def(e.def).is_some_and(|d| !d.mobile))
                        .filter_map(|e| {
                            self.def(e.def)
                                .filter(|ed| ed.is_armed() && !ed.flies)
                                .map(|ed| (e, ed))
                        })
                        .any(|(e, ed)| e.pos.d2(p) <= self.world.reach(e.id, ed))
                        || heard.iter().any(|h| h.0.d2(p) <= h.1)
                };
                // home is cover too, and the nearer of the two wins (rs079: `armck #14928 leave at (1228,3196) to
                // (5978,4141)` - a Pawn 4800 out by BARb's base preferred to home 300 away)
                // home passes the same tests: when their army stands at our base, home is the fight, and a walk there
                // crosses it (rs162 15:40: the commander left the corner (2930,568) 'to' home (2530,1374) through a
                // Leveler, an Instigator and a Brute at our start, dps_in=771, and died at (2473,1370)). With no cover
                // that passes, it walks straight off the threat until out of every foe's reach, within the map
                let off = || {
                    let reach = foes
                        .iter()
                        .filter_map(|e| self.def(e.def))
                        .map(|ed| ed.range_ground)
                        .chain(heard.iter().map(|h| h.1))
                        .fold(0.0, f32::max);
                    let (dx, dz) = (o.pos.x - threat.x, o.pos.z - threat.z);
                    let n = (dx * dx + dz * dz).sqrt().max(f32::EPSILON);
                    let step = (reach - n).max(0.0) + d.speed * t_die.max(1.0 / 30.0);
                    let (w, h) = g.map_size();
                    let half = (d.xsize.max(d.zsize) * 4) as f32;
                    let at = |a: f32| {
                        let (c, s) = (a.cos(), a.sin());
                        let (ux, uz) = ((dx * c - dz * s) / n, (dx * s + dz * c) / n);
                        Vec3::new(
                            (o.pos.x + ux * step).clamp(half, w - half),
                            o.pos.y,
                            (o.pos.z + uz * step).clamp(half, h - half),
                        )
                    };
                    // straight off the threat, clamped to the map, slid the walk along the edge into the corner with its
                    // back to the wall (vs104 f=41460 `cover=[... (0,6144)]`, the map's corner): the ways off within a
                    // right angle of straight, a shortest reach of theirs apart at the walk's end, each ending as far out
                    // of their reach as it can (the least, over the foes, of the gap to the foe past its reach)
                    let short = foes
                        .iter()
                        .filter_map(|e| self.def(e.def))
                        .map(|ed| ed.range_ground)
                        .filter(|r| *r > 0.0)
                        .fold(f32::INFINITY, f32::min);
                    let da = if short.is_finite() { (short / step.max(f32::EPSILON)).max(f32::EPSILON) } else { std::f32::consts::FRAC_PI_2 };
                    let k = (std::f32::consts::FRAC_PI_2 / da).floor() as i32;
                    let clear = |p: &Vec3| {
                        foes.iter()
                            .filter_map(|e| self.def(e.def).map(|ed| e.pos.d2(p) - ed.range_ground))
                            .chain(heard.iter().map(|hh| hh.0.d2(p) - hh.1))
                            .fold(f32::INFINITY, f32::min)
                    };
                    (-k..=k)
                        .map(|i| at(i as f32 * da))
                        .max_by(|a, b| clear(a).total_cmp(&clear(b)))
                        .unwrap_or_else(|| at(0.0))
                };
                // - and of those, the one reached under the least fire: a foe as fast as it fires all the way, and past the
                // end too when the end is no cover (only cover ends a chase); a slower one while the walk is in its reach
                // (a walk past the threat pays for it: rs076, armck #12104 sent 1950 east to a Pawn beyond the enemy),
                // read every shortest reach of theirs along it so no reach is stepped over. Taken first by distance among
                // those passing the tests above, home passed one tick and failed the next as the nearest foe changed,
                // and the walk turned between home and the open ground toward their side (rs243 f=8505-8685: `to
                // (2320,1278)`, `(1120,505)`, `(2297,1348)`, `(1528,398)`, `(1065,623)`)
                let shortest = foes
                    .iter()
                    .filter_map(|e| self.def(e.def))
                    .map(|ed| ed.range_ground)
                    .chain(heard.iter().map(|h| h.1))
                    .filter(|r| *r > 0.0)
                    .fold(f32::INFINITY, f32::min);
                // a place ends a chase only once what stands there kills the chasers: our fighters whose reach covers it,
                // each chaser in turn, and never past the time it takes them to kill us. Home was read as ending it
                // whatever stood there, and the commander, at (2524,1381) with home at (2530,1374) and nothing of ours
                // armed left in the base, 'left' 9 off to `(2530,1374):208` against the army's 12955 while a Leveler
                // faster than it kept firing, and died at 6:59 (rs263 f=12330-12570)
                let after = |p: &Vec3| -> f32 {
                    let mut t = 0.0f32;
                    for (e, ed) in foes
                        .iter()
                        .filter_map(|e| self.def(e.def).map(|ed| (e, ed)))
                        .filter(|(_, ed)| ed.speed >= d.speed)
                    {
                        let ours: f32 = self
                            .world
                            .own
                            .values()
                            .filter(|u| u.done && u.id != o.id)
                            .filter_map(|u| {
                                self.def(u.def)
                                    .filter(|ud| ud.is_armed() && (!ud.builder || ud.commander))
                                    .filter(|ud| u.pos.d2(p) <= ud.range_ground)
                            })
                            .map(|ud| self.defs.dps(ud, ed))
                            .sum();
                        let ehp = self.world.enemy_hp(e, ed);
                        t += ehp / ours.max(f32::EPSILON);
                    }
                    t.min(t_die)
                };
                let walk_fire = |p: &Vec3, cover: bool| {
                    // read from the place to the builder, one field for all the places it weighs (`threat`)
                    let t_go = self.walk_own(d, *p, o.pos, 0.0);
                    let dist = o.pos.d2(p);
                    let t_after = if cover { after(p) } else { t_die };
                    let n = if shortest.is_finite() {
                        (dist / shortest).ceil().max(1.0)
                    } else {
                        1.0
                    };
                    // the walk's points, from here to the end
                    let at = |i: usize| {
                        let k = i as f32 / n;
                        Vec3::new(o.pos.x + (p.x - o.pos.x) * k, o.pos.y, o.pos.z + (p.z - o.pos.z) * k)
                    };
                    // a shooter heard stands where it fired from: it fires while the walk is in its reach, and on past the
                    // walk when the end is still in it
                    let unseen: f32 = heard
                        .iter()
                        .map(|&(s, r, h)| {
                            let inside = (0..=n as usize).filter(|&i| s.d2(&at(i)) <= r).count() as f32;
                            h * inside / (n + 1.0) * t_go + if s.d2(p) <= r { h * t_die } else { 0.0 }
                        })
                        .sum();
                    unseen + foes.iter()
                        .filter_map(|e| self.def(e.def).map(|ed| (e, ed)))
                        .map(|(e, ed)| {
                            let h = self.defs.dps(ed, d);
                            if ed.speed >= d.speed {
                                h * (t_go + t_after)
                            } else {
                                let inside = (0..=n as usize)
                                    .filter(|&i| {
                                        let k = i as f32 / n;
                                        let q = Vec3::new(
                                            o.pos.x + (p.x - o.pos.x) * k,
                                            o.pos.y,
                                            o.pos.z + (p.z - o.pos.z) * k,
                                        );
                                        e.pos.d2(&q) <= ed.range_ground
                                    })
                                    .count() as f32;
                                // and on past the walk when its end is no cover and still in their reach, as for a shooter
                                // heard: counted on the walk alone, home under fire 10 off read `18346` against `957666`
                                // for the next, and the commander stood at its start under a Sumo and three Thuds slower
                                // than it, 3753 hp to 257 in 44 s (vs106 f=59400-60660, `home:shot`, dead at 33:42)
                                let after = if !cover && e.pos.d2(p) <= ed.range_ground { h * t_die } else { 0.0 };
                                h * inside / (n + 1.0) * t_go + after
                            }
                        })
                        .sum::<f32>()
                };
                let off_at = off();
                // the commander's walk out risks the game on the way as its jobs' walks do: priced by the fire of the foes
                // it sees alone, a Pawn of ours deep in their half read as the cover, and it left `to (1173,778)`, `(905,0)`,
                // `(582,579)` with home at (2530,1374), walked into a tower's reach and died at 12:26 (rs246 f=20430-22399).
                // The fire taken is that share of its hp, so of the stake; the way's risk is `com_risk` along the path
                let com = (d.commander && ends).then(|| {
                    let (_, raider, ready) = self.spot_hold(g);
                    (self.at_stake(g, &eco, d), self.com_hold(), raider, ready)
                });
                let price = |p: &Vec3, cover: bool| {
                    let fire = walk_fire(p, cover);
                    let v = match com {
                        Some((stake, hold, raider, ready)) => {
                            (fire / hp.max(f32::EPSILON)).min(1.0) * stake
                                + self
                                    .com_risk(
                                        g,
                                        d,
                                        o.def,
                                        o.pos,
                                        *p,
                                        0.0,
                                        stake,
                                        hold,
                                        (ready, raider),
                                    )
                                    .0
                        }
                        None => fire,
                    };
                    // the fire itself ranks covers whose price is the whole stake: past the commander's hp every cover
                    // read alike and the nearest won, a new one each tick as it walked (vs103 f=38655-38865: `to
                    // (1548,3228)`, `(1853,3690)`, `(2063,3958)`, `(1710,3878)` at `cover=[...:47485 ...:47485]`, 180
                    // elmos in 14 s, dead at (2039,3577))
                    (v, fire)
                };
                // the covers it weighed, each with its price (home marked `shot` when under their reach): a leave
                // toward their side said nothing of why (rs246 f=20430-20805)
                // - and the commander weighs home under fire too, as no cover (the fire goes on past the walk, as on the
                // walk off): left out, the walk off the raiders at our base was the only way left and it led into their
                // half (rs246 f=20430 `cover=[home:shot (1173,778):11212]`)
                let home_shot = (com.is_some() && shot(&self.home))
                    .then(|| (self.home, price(&self.home, false)));
                let mut cands: Vec<(Vec3, (f32, f32))> = army
                    .iter()
                    .chain(std::iter::once(&self.home))
                    .filter(|p| !shot(p))
                    .map(|p| (*p, price(p, true)))
                    .chain(std::iter::once((off_at, price(&off_at, false))))
                    .chain(home_shot)
                    .collect();
                let rank = |a: &(f32, f32), b: &(f32, f32)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1));
                cands.sort_by(|a, b| rank(&a.1, &b.1));
                if !heard.is_empty() {
                    cover_why += &format!(
                        " heard=[{}]",
                        heard
                            .iter()
                            .map(|(s, r, h)| format!("({:.0},{:.0}):{r:.0}/{h:.0}", s.x, s.z))
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                }
                cover_why += &format!(
                    " cover=[{}{}]",
                    if shot(&self.home) { "home:shot " } else { "" },
                    cands
                        .iter()
                        .take(4)
                        .map(|(p, c)| format!("({:.0},{:.0}):{:.0}/{:.0}", p.x, p.z, c.0, c.1))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
                let best = cands
                    .into_iter()
                    .min_by(|a, b| rank(&a.1, &b.1).then(a.0.d2(&o.pos).total_cmp(&b.0.d2(&o.pos))));
                let to = best.map_or(off_at, |x| x.0);
                // the walk it is on keeps its end while that end is still out of every foe's reach: the cover it chose
                // is still cover, and an army cover slides with the army, so re-picked each tick it was a new order every
                // 15 frames, each a queue read again (gate02 replayed, 18:00-18:10: `armck #3333 leave ... to
                // (2203,740)`, `(2190,751)`, `(2174,758)`... from one Bandit, its queue asked 81 times in 300 frames)
                // - and while no other is better: one under their reach now is still the walk out when every other is
                // worse (the vs103 turns above)
                let last = g.last_sent_at(id);
                let going = |at: i32| going_of(last, at);
                let kept = self.leave_to.get(&id).copied().filter(|(k, at)| {
                    (!shot(k) || best.is_some_and(|b| rank(&price(k, false), &b.1).is_le()))
                        && (going(*at)
                            || g.unit_orders(id).first().is_some_and(|q| {
                                q.0 == crate::game::CMD_MOVE && q.1.len() >= 3 && Vec3 { x: q.1[0], y: q.1[1], z: q.1[2] }.d2(k) == 0.0
                            }))
                }).map(|x| x.0);
                let to = kept.unwrap_or(to);
                // a builder walking builds nothing (owner, 2026-12-08: "a walking builder is a dead investment" / "it
                // doesnt produce anything while moving" / "they will just die running from a raid"): it leaves only when
                // the walk saves it and saving it is worth the work the walk there and back gives up. One that dies on the
                // way anyway (the fire on the walk to its best cover at least its hp) stays at its job and builds till
                // help comes or it dies; the army's intercept counts our builders among what it guards. Dying on the way is
                // the walk alone against its seconds left (`t_go` against `t_die`): what follows at the cover is the cover's
                // to answer and is already in its price, and read into this test (`fire`, the chase on past a cover with no
                // fighter) it said every walk died, and 13 Construction Bots stood till dead where 1 had been lost (v1a19
                // tape in memory, 30:00: `fire=1520 hp=760 t_go=2.2`, twice its hp from the chase). v1a19: 5 of the
                // 7 builders lost died within a second of a leave order, each sent off 16-132 times before (armck #5107
                // 54 leaves, dead 12:54; armch #16746 132, dead 15:03). The commander keeps its own rule: its death
                // ends the game
                let rate = match &o.job {
                    Job::Build { def, .. } => self
                        .def(*def)
                        .map_or(0.0, |jd| d.build_speed / jd.build_time.max(f32::EPSILON) * jd.value(self.defs.e_per_m)),
                    _ => 0.0,
                };
                let fire = price(&to, !shot(&to)).1;
                let t_go = self.walk_own(d, o.pos, to, 0.0);
                // ... but only one that produces where it stands: one with no job there (a build, an assist, a reclaim)
                // builds nothing standing either, and stood till dead for nothing; walked, the raider chases it off our
                // buildings and help or another target may still save it (v1a20 replayed to 20:00: 399 of 711 stays had
                // no job, 33 builders lost, 30 within 0.6 s of a stay; armck #5675 stood idle 11.4 s off its cover, f=5355)
                let produces = matches!(o.job, Job::Build { .. } | Job::Assist(_) | Job::Repair(_) | Job::Reclaim(_));
                // a raider not yet firing is a forecast (its heading held `fire_at` seconds), and the builder is lost
                // only as often as such forecasts came true this game (`threat_came`, by how far ahead): the work given
                // up is certain, the loss it saves is not. Believed whole, 266 of 346 leaves began on a forecast, the
                // raider a median 746 off, and the builders walked while the metal store stood full from 11:00 to 27:00:
                // our jobs were to draw 54.8 metal a second and drew 38.4 (v1a33: 2,956 leave orders, 541 in minute 18;
                // `[ANV-SIM] now flows=` against `use=`)
                let came = if fire_at > 0.0 { self.threat_came(fire_at) } else { 1.0 };
                let at_risk = came * d.value(self.defs.e_per_m);
                // - and one still on its way to its site builds nothing yet: a stay is no stand, its order walks it on. What
                // it loses is what walking on into them and building there loses, the job with it (`way_met`, `way_loss`), and leaving puts its
                // job off by the walk to cover and back (`put_off`). Credited with the work it was not doing yet, the Advanced
                // Construction Vehicle #4587 read `stay` on 25 looks, its cover 15 s off under no fire (`t_go=15.0 t_die=25.9
                // work=491 worth=701 came=0.62`), and walked 530 on into their army, dead at (4797,1812) (the owner's game of
                // 2026-12-23, f=28260-28621)
                let site = match &o.job {
                    Job::Build { def, pos } if com.is_none() => self
                        .def(*def)
                        .filter(|jd| o.pos.d2(pos) > d.build_distance + (jd.xsize.max(jd.zsize) * 8) as f32)
                        .map(|jd| (*pos, jd.build_time / d.build_speed.max(f32::EPSILON))),
                    _ => None,
                };
                let (work, at_risk) = match site {
                    Some((p, stand)) => {
                        let walk = self.walk_own(d, o.pos, p, d.build_distance);
                        let met = self.way_met(g, d, hp, (o.pos, p), (walk, stand), &self.way_foes(d));
                        cover_why += &format!(" way_met={met:.2}");
                        (super::put_off("job", o.task_v, 2.0 * t_go, self.horizon(g)), way_loss(met, self.at_stake(g, &eco, d), o.task_v))
                    }
                    None => (rate * 2.0 * t_go, at_risk),
                };
                if com.is_none() && produces && (t_go >= t_die || work >= at_risk) {
                    stay_why = format!(
                        " fire={fire:.0} hp={hp:.0} t_go={t_go:.1} work={work:.0} worth={:.0} came={came:.2} job={}",
                        if site.is_some() { at_risk } else { d.value(self.defs.e_per_m) },
                        match &o.job {
                            Job::None => "none",
                            Job::Build { .. } => "build",
                            Job::Assist(_) => "assist",
                            Job::Repair(_) => "repair",
                            Job::Reclaim(_) => "reclaim",
                            Job::Move(_) => "move",
                            Job::Fight(_) => "fight",
                            Job::Attack(_) => "attack",
                            Job::Retreat(_) => "retreat",
                        }
                    );
                    ("stay", o.pos)
                } else if !shot(&to) && to.d2(&off_at) > 0.0 && (t_go * 10.0).round() < (t_die * 10.0).round() && fire < hp {
                    // ... except to cover it reaches alive (owner, 2026-12-17, "the fleeing rule is FUCKED", choosing
                    // "retreat to cover" after his 3v3 where every builder stood till dead): our fighters or home out of
                    // their reach, walked in less than its seconds left and under less fire than its hp. Every branch
                    // here stayed, and the commander, with no job (`pick ended nothing`) and a Starlight beaming it from
                    // past its own reach, stood at (2955,4621) from 26:11 to 27:34, `wins=false t_die=10.4` down to
                    // `1.2`, and died (owner's game 2026-12-19 on Comet Catcher, runs/owner1219: "you got your commander
                    // killed by a starlight just standing there"). Only what stays produces nothing or loses more than
                    // its work (above) is here, so a builder at work it pays to hold still holds it
                    cover_why += &format!(" to_cover=1 t_go={t_go:.1}");
                    // - and the commander leaves a fight it wins only where the leave is the cheaper of the two: the
                    // fight's walk was refused against doing nothing, and the leave taken instead cost more by its own
                    // price. One Grunt #1127 it would kill in 2.2 s for 92 of its 2,180 hp was left at `walk=1393/147`
                    // for a cover priced 6329, and took three extractors and four Solars of our base (sim km_3
                    // f=7440-9017). Over 24 memory games 18 such leaves were dearer than the fight, 25 of ours lost to
                    // those foes within 60 s; 18 were cheaper, 9 lost: those are still walked
                    let give = com.map_or(0.0, |c| (taken / hp.max(f32::EPSILON)).min(1.0) * c.0);
                    let leave = price(&to, true).0;
                    if can_fight && com.is_some() && fight_over_leave(walk_risk, give, gain, leave) {
                        cover_why += &format!(" fight_over={:.0}/{leave:.0}", walk_risk + give - gain);
                        ("fight", target)
                    } else {
                        ("leave", to)
                    }
                } else {
                    // no cover it reaches alive: it does not run into the open (owner, 2026-12-10, his game on Comet
                    // Catcher: two Grunts took the base while every builder and the commander ran, 282 `[ANV-SAFE]`
                    // lines in 6 minutes, "WHY DONT THEY REACT WITH AN LLT AND INSTEAD EVERYONE RUNS. COMPLETELY FUCKING
                    // REMOVE THAT FLEEING MECHANIC"): it stays, and what answers the raider is the pick (a tower, the army)
                    ("stay", o.pos)
                }
            };
            if what == "stay" {
                if g.frame - o.job_frame >= SLOW {
                    g.log(&format!(
                        "[ANV-SAFE] f={} {} #{} stay at ({:.0},{:.0}) dps_in={dps_in:.0} t_die={t_die:.1} fire_at={fire_at:.1} t_kill={t_kill:.1} hp={hp:.0} wins={wins} kited={kited} chased={chased} pays={pays} foes={}{stay_why}{cover_why}",
                        g.frame, d.name, id, o.pos.x, o.pos.z, foes.len()
                    ));
                }
                // a walk out it was on ends here: the pick gives it its work again instead of the move it carried. Only
                // the walk is stopped: a job it holds is not the walk's order
                if self.leave_to.contains_key(&id) {
                    if o.job == Job::None && self.commander(id) == "safe" {
                        self.stop_unit(g, id, "safe");
                    }
                    left.push((id, None));
                }
                // a cloak it wears is kept where it stands while what it hides from is still there: the weighing that
                // put it on, at the standing cost over the time the stand would last seen (`t_die`). Taken off at
                // each walk's end, a Spy among their army in our base was seen on arrival and left again, cloaked and
                // uncloaked 17 times in a minute (the gate's game in memory, 17:00: `#3429 on ... to (3135,2300)` /
                // `off at (3157,2304)` / `on` 0.5 s later, 15 of theirs in reach)
                if d.can_cloak && o.cloaked && t_die.is_finite() {
                    let need = d.cloak_cost * t_die;
                    let seen_by = foes.iter().any(|e| e.pos.d2(&o.pos) <= d.decloak_dist);
                    let came = if fire_at > 0.0 { self.threat_came(fire_at) } else { 1.0 };
                    let worth = came * if ends && d.commander { everything } else { d.value(self.defs.e_per_m) };
                    if !seen_by && eco.e_cur >= need && worth > need * eco.p_e {
                        hide.push(id);
                    }
                }
                let fight_on = matches!(o.job, Job::Fight(_));
                // - and a fight it is on ends here too: the look that stays is the look that no longer wins it, and its
                // order would walk it on into what it was not weighed against. The commander took a fight on `taken=2474`
                // of hp=2680 against six Rockos, read `stay wins=false` on each look after, and its fight order walked it
                // 300 on to (4661,2072), where an unseen Toaster's shell (cortoast #6902, 1,390 off) killed it (sim rc7c
                // f=42315-42690, the game lost at 23:43). Only a fight safety itself commands ends
                // - and its walk ends with it, stopped by safety while safety still commands it: a stay is a stand. Given
                // back with the walk still queued, the economy was trusted to replace it, found nothing (`no decision
                // left`, the pick ending on a wreck) and the commander walked on 34 s under `stay` toward the Goliath its
                // refused rescue had been sent at (`walk=68864` against `worth=3457`), killed by it at (2257,2554) (sim
                // shot12 f=32745-34198, the game lost at 18:59)
                // - and held by safety till the stop has landed: given back in the same look, the stop was refused when
                // command sent it (`not sent: #1000 Stop told by safe, now under job`), the pick found no job, and the
                // commander walked on 550 under `stay` into two Mortys, killed at (2128,2056), the game lost at 27:16
                // (sim shot74 f=48615-49066). Standing with no order it is given back below (`stood`)
                if fight_on && self.commander(id) == "safe" {
                    self.rescue.remove(&id);
                    self.rescue_at.remove(&id);
                    if g.order_on_way(id) || g.unit_order_count(id) > 0 {
                        self.stop_unit(g, id, "safe");
                        if let Some(o) = self.world.own.get_mut(&id) {
                            o.job = Job::None;
                            o.job_frame = g.frame;
                        }
                    } else {
                        self.give_back(id, g.frame);
                    }
                }
                // and the fight it walked out of is one it now stands in: that verdict is over
                self.left_foes.remove(&id);
                continue;
            }
            // a player cloaks the commander to walk out of a fight it can't win (owner, 2026-11-30: "also use the fucking
            // cloak"; rs144: the commander left at hp=424 with three Grunts on it, faster than it, and died 2 s later at
            // (2530,1377)). What can't be seen can't be aimed at: it pays when the share of the unit lost on the walk out,
            // at what the unit is worth (the commander: everything, when its death ends the game), exceeds the energy
            // the walk costs cloaked and moving at what energy is worth now. It hides only from foes farther than its
            // decloak distance, and only while the store pays the whole walk (an empty store drops it mid-way)
            if what == "leave" && d.can_cloak {
                let t_go = self.walk_own(d, o.pos, to, 0.0);
                let need = d.cloak_cost_moving * t_go;
                let seen_by = foes.iter().any(|e| e.pos.d2(&o.pos) <= d.decloak_dist);
                let worth = if ends && d.commander {
                    everything
                } else {
                    d.value(self.defs.e_per_m)
                } * (dps_in * t_go / hp.max(f32::EPSILON)).min(1.0);
                let cost = need * eco.p_e;
                if !seen_by && eco.e_cur >= need && worth > cost {
                    hide.push(id);
                    if !o.cloaked {
                        if self.chain(g, id, "cloak") {
                            g.cloak(id, true);
                        }
                        g.log(&format!(
                            "[ANV-CLOAK] f={} {} #{id} on at ({:.0},{:.0}) to ({:.0},{:.0}) t_go={t_go:.1} need_e={need:.0} e={:.0} worth={worth:.0} cost={cost:.0}",
                            g.frame, d.name, o.pos.x, o.pos.z, to.x, to.z, eco.e_cur
                        ));
                    }
                }
            }
            let pos = o.pos;
            // who shoots, with its dps on this builder and how far it is (it showed our dps on them: always -0 for an unarmed
            // builder, rs174 `corak#30170:-0@127` while `dps_in` was 57-373)
            let names: Vec<String> = foes
                .iter()
                .map(|e| {
                    format!(
                        "{}#{}:{:.0}@{:.0}",
                        self.def(e.def).map_or("?", |x| x.name.as_str()),
                        e.id,
                        self.def(e.def).map_or(0.0, |ed| self.defs.dps(ed, d)),
                        e.pos.d2(&pos)
                    )
                })
                .collect();
            // the order once per tick of fire: the engine keeps it until the next
            if g.frame - o.job_frame < SLOW && matches!(o.job, Job::None | Job::Fight(_)) {
                continue;
            }
            // an order it already carries is not given again: the engine keeps it until it is done (self22 f=7305-7320,
            // 14295-14355: `armck #1091 leave ... to (1378,2392)`, the same move re-sent each tick of fire)
            // walked either way: to fight, with the foe it ends soonest that hurts it most as its target (the square law, as
            // the army's micro picks: its dps on this builder over its health), never an attack-move that leaves the pick to
            // the engine (owner, 2026-12-04: "army should not use attack move, thats very noob")
            // and one on its way to it is carrying it: a move sent less than the slowest arrival ago, and the last order
            // sent to the unit, is in flight, not missing. Read as missing, the leave was sent again at every tick of fire
            // (15 frames, orders taking 30), and its queue read at every update while each was on its way (vs105
            // replayed, 18:00: armck #26673 `leave ... to (5064,4514)` f=32580, 32595, ..., its queue asked 116 times
            // for the answer it had)
            let last = g.last_sent_at(id);
            let going = |at: i32| going_of(last, at);
            let was = self.leave_to.get(&id).filter(|l| l.0.d2(&to) == 0.0).map(|l| l.1);
            let on = was.is_some_and(going)
                || g.unit_orders(id).first().is_some_and(|q| {
                    q.0 == crate::game::CMD_MOVE && q.1.len() >= 3 && Vec3 { x: q.1[0], y: q.1[1], z: q.1[2] }.d2(&to) == 0.0
                });
            // command hands safety the unit before safety orders it (chain of command, `Brain::chain`): what it keeps by
            // holding it is the unit and the task it carries, both lost with it; a task worth more keeps the unit where it
            // is and safety orders nothing (sim chain6 f=3750: the commander ordered to fight while the economy held it,
            // the hand-over logged after). The extractor it walks away from stays the one it is taking (rs187
            // f=6000-6150: constructor 7562's claim at (1096,1272) came and went with each leave from one Gator)
            // a fight it wins is a choice, not an escape: it is taken only once the unit's last order, whoever gave it, has
            // left its minute room for another (`Game::order_room`, as a rescue waits above). Taken at once, the pick's job and the fight
            // took turns on the commander as a Grunt raided 1000-1300 off: fight f=13845, job 14071, fight 14145, job
            // 14326, fight 14505 ... the churn stop at f=15016 (sim rc4b). A leave never waits: it is for the unit's life
            // - and so does a fight taken over from a rescue, whose job reads as a fight too: the rescue's order stands its
            // 10 s. Let through, the walk was refused by that hold and the rescue stopped below all the same: the
            // commander #1000, sent to a Metal Extractor at f=11220, stood stopped from 11430 with a Grunt 718 off, its
            // walk to it sent at 11460 (sim idle23, the idle stop at 6:23)
            if what == "fight"
                && (!matches!(o.job, Job::Fight(_)) || self.rescue.contains_key(&id))
                && !g.order_room(id, crate::game::ORDER_PACE)
            {
                continue;
            }
            // - a walk out is for the unit's life, with the task it carries: it beats that task whatever it is worth
            // - a fight is a choice: it is worth what it brings, and what the unit would lose to foes that hit it from
            // beyond its reach if it kept on with its task (`fight_worth`), against what the task loses while it is away
            // (`take_for`). Offered at the walk out's worth, any fight beat any job by construction: the commander left a
            // Solar worth 15,520 for one Rover 2,816 off (sims pc_0, pc_1 f=3450)
            // - one under way keeps the worth it was taken at
            let (keep, away) = if what != "fight" {
                (d.value(self.defs.e_per_m) + o.task_v, f32::INFINITY)
            } else if o.by == "safe" {
                (o.task_v, f32::INFINITY)
            } else {
                let secs = rescue_secs(self.walk_own(d, o.pos, to, d.range_ground), t_kill);
                let stake = if outranging.is_empty() { 0.0 } else { self.at_stake(g, &eco, d) };
                (fight_worth(brings(), stake, dps_in * (secs - fire_at).max(0.0) / hp.max(f32::EPSILON)), secs)
            };
            let mex = match self.world.own.get(&id).map(|o| o.job.clone()) {
                Some(Job::Build { def, pos }) if self.def(def).is_some_and(|d| d.is_mex()) => Some(pos),
                _ => None,
            };
            // its def and foes owned past the hand-over (`take` changes the Brain), only for a unit safety orders
            let d = &d.clone();
            let foes: Vec<crate::world::Enemy> = foes.into_iter().cloned().collect();
            if !self.take_for(g, id, "safe", keep, away) {
                continue;
            }
            if let Some(p) = mex {
                self.leave_claim.insert(id, p);
            }
            let at = if on { was.unwrap_or(g.frame) } else {
                self.army_move(g, id, to, "safe");
                g.frame
            };
            left.push((id, (what == "leave").then_some((to, at))));
            if what == "fight" {
                let best = foes
                    .iter()
                    .filter_map(|e| self.def(e.def).map(|ed| (e, ed)))
                    .filter(|(_, ed)| self.defs.dps(d, ed) > 0.0)
                    .map(|(e, ed)| (e.id, self.defs.dps(ed, d) * self.defs.dps(d, ed) / ed.health.max(f32::EPSILON)))
                    .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
                    .map(|x| x.0);
                // the foe already in reach of where it stands asks for no walk (`army_move`: the same ground), and the fight
                // was taken with no order given: it attacks the foe itself. The commander stood so with a Gator #2366 296
                // off, inside its own 300 (sim vf12 f=19380-19410, the idle stop at 10:48)
                if let Some(t) = best.filter(|_| !g.order_on_way(id) && g.unit_order_count(id) == 0) {
                    if self.chain(g, id, "safe") {
                        g.attack(id, t, 0);
                        self.army.moved_at.insert(id, (g.frame, pos));
                    }
                }
                if let Some(t) = best.filter(|t| self.aim.get(&id) != Some(t)) {
                    aimed.push((id, t));
                }
            }
            let took: Vec<(i32, f32)> = foes.iter().map(|e| (e.id, e.pos.d2(&pos))).collect();
            let left_hp: Vec<(i32, f32)> = foes
                .iter()
                .filter_map(|e| self.def(e.def).map(|ed| (e.id, self.world.enemy_hp(e, ed))))
                .collect();
            // the frame it stands at, seconds left at its build power: a coming foe that gets there later is not counted
            // (threat); logged so a leave from a frame shows what it weighed (rs184 spectator: the leave could not be read)
            let fin = self
                .world
                .own
                .get(&id)
                .and_then(|o| self.frame_left(o, d))
                .map_or("-".to_string(), |f| format!("{f:.1}"));
            g.log(&format!(
                "[ANV-SAFE] f={} {} #{} {} at ({:.0},{:.0}) to ({:.0},{:.0}) hp={hp:.0} dps_in={dps_in:.0} t_die={t_die:.1} fire_at={fire_at:.1} t_kill={t_kill:.1} taken={taken:.0} fin={fin} e_free={:.0} dps={my_dps:.0} foes={} [{}] line=[{line_why} ]{cover_why}",
                g.frame, d.name, id, what, pos.x, pos.z, to.x, to.z, self.defs.e_ours, foes.len(), names.join(" ")
            ));
            if what == "fight" {
                self.engaged.insert(id, took);
                self.left_foes.remove(&id);
            } else {
                self.engaged.remove(&id);
                // the foes it walks out of, as they stood: the verdict the rescue keeps to (`rescue_target`)
                if what == "leave" {
                    self.left_foes.insert(id, left_hp);
                }
            }
            if let Some(o) = self.world.own.get_mut(&id) {
                // a fight is a job: the pick leaves it be until it is over (above)
                o.job = if what == "fight" {
                    Job::Fight(to)
                } else {
                    Job::None
                };
                o.spend = 0.0;
                o.job_frame = g.frame;
            }
        }
        for (u, t) in aimed {
            self.aim_unit(g, u, t, "safe");
        }
        for (id, to) in left {
            match to {
                Some(p) => { self.leave_to.insert(id, p); }
                None => { self.leave_to.remove(&id); }
            }
        }
        // a rescue that turns into a threat to the rescuer ends with its order: the engine kept the commander's ATTACK on
        // a Rover for 70 s after safety took over, as `hold` gives no order (rs176 f=4100-6185, STOP only at the end)
        // - but not while its order is the one that stands (safety's fight waits out its 10 s, above), and a walk safety
        // sent this look has replaced it already: a stop then would only end that walk
        for &id in &threatened {
            let fights = self.world.own.get(&id).is_some_and(|o| matches!(o.job, Job::Fight(_)));
            let sent = g.last_sent_at(id) == Some(g.frame);
            if fights && !sent && self.rescue.contains_key(&id) && (g.order_on_way(id) || g.unit_order_count(id) > 0) {
                continue;
            }
            self.rescue_at.remove(&id);
            // - nor one this look gave back already (`stay` ends a fight it no longer wins, `give_back`): it is the jobs'
            // again, and the pick's order replaces the walk. Stopped here too, safety ordered a unit not its own (sims
            // vu3 f=22485, vu8 f=50370: the commander, the insub stops at 12:29 and 27:59)
            if self.rescue.remove(&id).is_some() && !(fights && sent) && self.commander(id) == "safe" {
                self.stop_unit(g, id, "safe");
            }
        }
        // a unit safety commands never stands with no order: it attacks the foe in its reach it ends soonest that hurts it
        // most (the fight's own pick, above), and with none in reach it is the pick's again. Every way out of the looks
        // above that gives no order ends here: the commander's walk to a fight was done at f=28310, the looks that
        // followed found the same ground or gave none, and it stood beside an Aggravator 140 off (sim vj9 f=28320-28380,
        // the idle stop at 15:46). An order made in this look and not sent yet is an order (`Game::no_order`)
        let stood: Vec<i32> =
            threatened.iter().copied().filter(|&id| self.commander(id) == "safe" && g.no_order(id)).collect();
        for id in stood {
            let Some((at, d)) = self.world.own.get(&id).and_then(|o| self.def(o.def).map(|d| (o.pos, d))) else { continue };
            let foe = self
                .world
                .enemies
                .values()
                .filter(|e| e.los || e.radar)
                .filter_map(|e| self.def(e.def).map(|ed| (e, ed)))
                .filter(|(e, ed)| self.defs.dps(d, ed) > 0.0 && e.pos.d2(&at) <= self.defs.range_vs(d, ed))
                .map(|(e, ed)| (e.id, self.defs.dps(ed, d) * self.defs.dps(d, ed) / ed.health.max(f32::EPSILON)))
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
                .map(|x| x.0);
            g.log(&format!("[ANV-SAFE] f={} #{id} stood with no order at ({:.0},{:.0}): {}", g.frame, at.x, at.z,
                foe.map_or("the pick's".to_string(), |e| format!("attacks #{e}"))));
            match foe {
                Some(e) if self.chain(g, id, "safe") => {
                    g.attack(id, e, 0);
                    self.army.moved_at.insert(id, (g.frame, at));
                }
                _ => self.give_back(id, g.frame),
            }
        }
        // a cloak put on for a walk out stays on until that walk is done: the energy was weighed for the whole of it. Taken
        // off at each look with no shot coming, a Spy cloaked and uncloaked five times in a minute on one walk, seen
        // again each time (the gate tape in memory, 26:00: `#6551 on ... t_go=15.6` / `off` 5 s later / `on ... t_go=12.0`)
        let walking: Vec<i32> = self
            .leave_to
            .iter()
            .filter(|(id, l)| {
                self.world.own.get(id).is_some_and(|o| {
                    o.cloaked && self.def(o.def).is_some_and(|d| o.pos.d2(&l.0) > d.speed * SLOW as f32 / FPS)
                })
            })
            .map(|(id, _)| *id)
            .collect();
        // and it stays on while one of theirs can have it in range before it could walk to cover: the time the threat
        // itself looks ahead (`threat`: the army or home), whichever way that one is heading now. It is weighed at the
        // standing cost of one look against the unit, as often as a forecast that far ahead came true this game
        // (`threat_came`). The threat counts who is heading for it, and their army in our base headed for it on one
        // look and past it on the next: the Spy uncloaked in their sight on each quiet look and cloaked again on the
        // next (the gate's game in memory, 17:00: `#3429 on` / `off` 17 times in the minute, the nearest of theirs
        // 457-555 off each time it came off)
        let look = (SLOW + self.order_delay) as f32 / FPS;
        // (the unit, the nearest of theirs that can: its name, how far, how far it reaches by then, the chance)
        let reached = |o: &crate::world::Own| -> Option<(String, f32, f32, f32)> {
            let d = self.def(o.def)?;
            // read from the cover to the unit, one field for all its cover points (`threat`)
            let cover = army.iter().chain(std::iter::once(&self.home)).map(|p| self.walk_own(d, *p, o.pos, 0.0)).fold(f32::INFINITY, f32::min);
            // (at least until the next look: a decision taken now stands that long. At cover the walk to it is 0 and only
            // one of theirs in reach that instant kept the cloak: the commander at the army's point uncloaked with a
            // Salamander 360 and a Gator 339 off, cloaked again for the next walk, 11 times in minute 18; the gate's game
            // in memory, f=32775-33930, `on ... to (1232,2534)` / `off ... near=-`)
            let t_safe = cover.max(look);
            self.world
                .enemies
                .values()
                .filter(|e| e.los || e.radar)
                .filter_map(|e| {
                    let ed = self.def(e.def).filter(|ed| ed.mobile && ed.is_armed() && !ed.flies)?;
                    let (dd, reach) = (e.pos.d2(&o.pos), self.defs.range_vs(ed, d));
                    (self.defs.dps(ed, d) > 0.0 && dd <= reach + ed.speed * t_safe).then(|| {
                        let t = self.walk_own(ed, e.pos, o.pos, reach);
                        (ed.name.clone(), dd, reach + ed.speed * t_safe, self.threat_came(t))
                    })
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        // A cloak held where it stands is paid for as long as the threat stands, which no look knows: it is held only on
        // energy the forecast can spare for good, the most more a second its store path carries without running dry
        // (min over t of the store at t over t, `e_path`), every cloak held counted against it. Weighed on the store for
        // one look, the commander cloaked at 1,419 in store and its 100/s ran it to 110 in 15 s, off, on again at 187,
        // three times in a minute (memory, seed 1, f=18315-18945)
        let spare = eco.e_path.iter().enumerate().skip(1).map(|(t, e)| e / t as f32).fold(f32::INFINITY, f32::min);
        // (no forecast yet: nothing known to spare)
        let spare = if spare.is_finite() { spare } else { 0.0 };
        // the forecast already pays every cloak worn (`cloak_draw` in the upkeep): what the keep below weighs them
        // against is the spare before them. Weighed after them, each cloak was paid twice and dropped on the next look:
        // a Twilight on at spare 14/s, off, on, off, 32 times a game (memory clk2 seed 2, #3856 f=25005-25965)
        let kept = |o: &&crate::world::Own| o.cloaked && !hide.contains(&o.id) && !walking.contains(&o.id);
        let spare = spare + self.world.own.values().filter(kept).filter_map(|o| self.def(o.def).map(|d| cloak_draw(d, o))).sum::<f32>();
        let mut held = 0.0f32;
        let mut hiding: Vec<i32> = Vec::new();
        for o in self.world.own.values().filter(kept) {
            let Some(d) = self.def(o.def) else { continue };
            let need = d.cloak_cost * look;
            if held + d.cloak_cost <= spare && reached(o).is_some_and(|r| r.3 * d.value(self.defs.e_per_m) > need * eco.p_e) {
                held += d.cloak_cost;
                hiding.push(o.id);
            }
        }
        // and a cloak goes on by the same test that keeps it, for every unit that has one, not only a builder leaving:
        // owner, 2026-12-19, of a game Anarva played: "you build invisible structures and units and you never ever turn
        // them invisible" (v1a74-v1a77 fielded Twilights, cloakable fusions, Pit Bulls, Ambushers, Eyes, Gremlins and
        // Snipers, and logged no `[ANV-CLOAK]` line: only the commander and builders walking out ever cloaked). Not
        // while one of theirs in sight stands inside its decloak distance: the engine would not cloak it there (Recoil
        // `CUnit::UpdateCloak`), so the energy would buy nothing
        // (on the same spare energy as those kept, after them)
        let mut cloak_on: Vec<(i32, String)> = Vec::new();
        for o in self.world.own.values().filter(|o| o.done && !o.cloaked && !hide.contains(&o.id) && !walking.contains(&o.id)) {
            let Some(d) = self.def(o.def).filter(|d| d.can_cloak) else { continue };
            let need = d.cloak_cost * look;
            if held + d.cloak_cost > spare || self.world.enemies.values().any(|e| e.los && e.pos.d2(&o.pos) <= d.decloak_dist) {
                continue;
            }
            let Some(r) = reached(o).filter(|r| r.3 * d.value(self.defs.e_per_m) > need * eco.p_e) else { continue };
            held += d.cloak_cost;
            cloak_on.push((o.id, format!("near={}@{:.0}/{:.0} came={:.2} cost={:.0}/s spare={spare:.0}/s e={:.0}", r.0, r.1, r.2, r.3, d.cloak_cost, eco.e_cur)));
        }
        for (id, why) in &cloak_on {
            let Some(o) = self.world.own.get(id) else { continue };
            if self.chain(g, *id, "cloak") {
                g.cloak(*id, true);
            }
            g.log(&format!("[ANV-CLOAK] f={} #{id} on at ({:.0},{:.0}) stay {why}", g.frame, o.pos.x, o.pos.z));
        }
        let hiding: Vec<i32> = hiding.into_iter().chain(cloak_on.iter().map(|c| c.0)).collect();
        // why a cloak comes off: none of theirs can reach it (`near=-`), or the chance and the store beside the one that can
        let off: Vec<(i32, String)> = self
            .world
            .own
            .values()
            .filter(|o| o.cloaked && !(hide.contains(&o.id) || walking.contains(&o.id) || hiding.contains(&o.id)))
            .map(|o| {
                let near = reached(o).map_or("-".to_string(), |(n, dd, r, c)| format!("{n}@{dd:.0}/{r:.0} came={c:.2}"));
                (o.id, format!("near={near} e={:.0}", eco.e_cur))
            })
            .collect();
        for (id, why) in &off {
            let Some(o) = self.world.own.get(id) else { continue };
            if self.chain(g, *id, "cloak") {
                g.cloak(*id, false);
            }
            g.log(&format!("[ANV-CLOAK] f={} #{id} off at ({:.0},{:.0}) {why}", g.frame, o.pos.x, o.pos.z));
        }
        for o in self.world.own.values_mut() {
            o.cloaked = hide.contains(&o.id) || walking.contains(&o.id) || hiding.contains(&o.id);
        }
        // old hits drop out once past the window
        // - a slow gun's hit stands for its fire till it can fire again (`shot_gap`), asked only for a hit past the window
        let f = g.frame;
        let gaps: std::collections::HashMap<i32, i32> = self
            .world
            .own
            .values()
            .flat_map(|o| o.hits.iter())
            .filter(|h| f - h.0 > 2 * SLOW)
            .filter_map(|h| Some((h.2, self.shot_gap(h.2)?)))
            .collect();
        for o in self.world.own.values_mut() {
            o.hits.retain(|h| f - h.0 <= 2 * SLOW || gaps.get(&h.2).is_some_and(|w| f - h.0 < *w));
            o.heard.retain(|h| f - h.0 <= 2 * SLOW);
        }
    }

    /// The worth in metal of `rate` energy a second over `secs` (a cost when negative). Energy short now is worth `p_e`, but
    /// a lasting draw is met by building its energy: our builder's cheapest producer per energy a second (its metal and
    /// energy cost, at what energy buys through a converter), paid once - so a draw costs the lesser of the two. Surplus
    /// energy is worth `p_e` while it covers the shortage only as long as no producer is cheaper, so it takes the same bound.
    pub fn energy_flow(&self, b: &Def, g: &Game, eco: &Eco, rate: f32, secs: f32) -> f32 {
        let at_price = rate * eco.p_e * secs;
        let make = b
            .options
            .iter()
            .filter_map(|&i| self.def(i))
            .filter(|d| d.weapons.is_empty() && !d.factory)
            .filter_map(|d| {
                let er = energy_rate(d, g);
                (er > 0.0).then(|| d.value(self.defs.e_per_m) / er)
            })
            .fold(f32::INFINITY, f32::min);
        if rate < 0.0 {
            at_price.max(rate * make)
        } else {
            at_price.min(rate * make).max(rate * eco.e_floor * secs)
        }
    }

    /// The measured life of an extractor at `at`: the time between our losses there - from when we first began one there
    /// to now, over how many died there (the mean of an exponential life, as the constructors' life is reckoned). None
    /// while none has died there. The time since counts while the spot stands empty too, so a spot the raids leave alone
    /// reads safer again by the minute, as a player retakes it once the raiders are gone. The raid model counts one raid
    /// and the army winning the spot back for the rest of the game; the game showed the raid coming back (rs180: (1984,640)
    /// begun 3 times and lost each time, after 10 to 64 s, while it read `kept=263/369 held=0.00 won=0.92`)
    pub(crate) fn spot_life(&self, g: &Game, at: Vec3, d: &Def) -> Option<f32> {
        // the same spot: within the extractor's footprint of it (8 elmos a footprint square)
        let r = (d.xsize.max(d.zsize).max(1) * 8) as f32;
        let is_mex = |def: i32| self.def(def).is_some_and(|x| x.is_mex());
        let (n, first) = self
            .world
            .deaths
            .iter()
            .filter(|x| is_mex(x.0) && x.1.d2(&at) <= r)
            .fold((0usize, g.frame), |(n, f), x| (n + 1, f.min(x.4)));
        (n > 0).then(|| (seconds(g.frame - first) / n as f32).max(1.0 / FPS))
    }

    /// Under a spot's measured life `l`: the seconds of `left` an extractor stands there once up, counting that its frame
    /// must first live through the `tb` seconds of its build (rs181: capping the standing time alone left `v=505
    /// kept=247/890` at (1984,1272), a frame begun at 9:25 and killed at 9:29 - 10 of 11 frames lost, 8 unfinished), and
    /// the share of a builder standing there `tb` seconds that meets the next raid
    pub(crate) fn spot_odds(l: Option<f32>, tb: f32, left: f32) -> (f32, f32) {
        match l {
            None => (left, 0.0),
            Some(l) => {
                let up = (-tb / l).exp();
                (up * l * (1.0 - (-left / l).exp()), 1.0 - up)
            }
        }
    }

    /// Which raiders of a rescue that ended ran from it: alive, faster than the builder that came, and out of its reach
    /// where it ended. Each is kept as one that runs (`ran`), so the next rescue no longer counts on its staying to be
    /// killed or on the builder's coming to end its raid (the gate's game at b8c47c8+ f=7455-8400: the commander after one
    /// scout three times, four builds begun and none finished)
    fn rescue_ran(&mut self, g: &Game, id: i32, foes: &[i32], pos: Vec3, speed: f32) {
        let reach = self.world.own.get(&id).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.range_ground);
        for e in foes {
            let Some(x) = self.world.enemies.get(e) else { continue };
            let Some(ed) = self.def(x.def) else { continue };
            if ed.speed > speed && x.pos.d2(&pos) > reach {
                let line = format!(
                    "[ANV-RESCUE] f={} #{id} ran {}#{e} at ({:.0},{:.0}) speed={:.0} against {speed:.0}",
                    g.frame, ed.name, x.pos.x, x.pos.z, ed.speed
                );
                if self.ran.insert(*e) {
                    g.log(&line);
                }
            }
        }
    }

    /// The building of ours under fire an armed builder (the commander) goes to save, as a player sends the commander at
    /// the raider on the lab: one it gets to before the attackers kill it (their dps on it against its hp), whose
    /// attackers it beats (what they take of it, killed one at a time as `safety` reckons them), and that is worth more
    /// than its time away - there and back and the fight, at the value a second of its time makes at its job (`rate`) -
    /// and the hp it spends, at its value per hp. Worth: the building's value and the builder time a rebuild takes at that
    /// rate. Without it one Grunt killed our Bot Lab in 32 s, 790 from the commander at home, which had beaten Grunts
    /// alone at 2:43 (rs174 3:23-3:55; the army's one Pawn stood 480 off).
    /// `on`: the building it is already going to. A raider fires in bursts and the last second's hits miss it between them,
    /// so there one in sight with the building in its reach counts too (counted by hits alone, the rescue of the Bot Lab
    /// ended and began again every 3-4 s in the rs174 replay, a stop order each time).
    fn rescue_target(
        &self,
        g: &Game,
        o: &crate::world::Own,
        d: &Def,
        rate: f32,
        on: Option<(Vec3, Vec<i32>)>,
        eco: &Eco,
        ends: bool,
    ) -> Option<(Vec3, String, Vec<i32>, f32, f32)> {
        let hp = if o.hp > 0.0 { o.hp } else { d.health };
        let ev = self.defs.e_per_m;
        // the commander's walk there risks the game as its jobs' walks do (`com_risk`: caught on the way or at the site,
        // towers on the route included), at the game's stake in the rescue's own units: all we own and make over the
        // horizon. Priced at its hp's share of its own value alone, it was sent 3,200 across the map to save an
        // extractor (`save=armmex@5952,1712 worth=7476 cost=2006`), walked into a Toaster's reach that had already killed
        // 8 of ours and died there with our army 5-9 times theirs (sim rd11b f=47580-49604, lost 27:34)
        let com = (d.commander && ends).then(|| {
            let (_, raider, ready) = self.spot_hold(g);
            let owned: f32 = self
                .world
                .own
                .values()
                .filter(|u| u.done)
                .filter_map(|u| self.def(u.def))
                .map(|ud| ud.value(ev))
                .sum();
            let stake = d.value(ev).max(owned + (eco.m_inc + eco.e_inc / ev.max(f32::EPSILON)) * self.horizon(g));
            (stake, self.com_hold(), raider, ready)
        });
        let mut best: Option<(f32, Vec3, String, Vec<i32>, f32, f32)> = None;
        // each building under fire that was not taken, and the first test it failed: the refusals were never logged,
        // and rs218's base raid (7:59-8:30, a Leveler and a Brute razing 12 buildings 150-450 from the commander) left
        // no line at all to say why the commander stayed
        let mut why: Vec<String> = Vec::new();
        // a raider left alone razes one building after another until something kills it: rs218 7:59-8:30 a Leveler and a
        // Brute took 3 Sentries, 3 radars, 2 nano turrets and 2 extractors, each refused alone as `late` (it fell before
        // the commander got there) while the next stood behind it (`raid`, below)
        // - each at what it costs us to have it again, its metal and the builder time at `rate`, as the building under fire
        // is (`here`): the walk is charged at that rate, and against metal alone the commander left two Grunts for an
        // extractor, `worth=1410 cost=2697`; they razed 6 Solars and killed 5 Construction Bots at the lab's exit
        // (sim xb8 f=8460-8985)
        let standing: Vec<(Vec3, f32, f32, &Def)> = self
            .world
            .own
            .values()
            .filter(|b| b.done)
            .filter_map(|b| self.def(b.def).filter(|bd| !bd.mobile).map(|bd| (b, bd)))
            .map(|(b, bd)| {
                let again = bd.value(ev) + rate * bd.build_time / d.build_speed.max(f32::EPSILON);
                (b.pos, again, if b.hp > 0.0 { b.hp } else { bd.health }, bd)
            })
            .collect();
        // what of ours shoots, and how far: where it stands a raid may end
        let guns: Vec<(i32, Vec3, f32)> = self
            .world
            .own
            .values()
            .filter(|u| u.done && u.id != o.id)
            .filter_map(|u| self.def(u.def).filter(|ud| ud.is_armed() && !ud.builder).map(|ud| (u.def, u.pos, ud.range_ground)))
            .collect();
        let horizon = self.horizon(g);
        // the fight safety walked it out of is not walked back into while it stands as it did: every one of those foes
        // alive and unhurt since. The two forecast one fight apart (safety pays the D-gun from one store for the whole
        // of it and counts who joins; here each foe is killed in its turn), and out of the foe's reach the unit's own
        // threat reads none: the commander left a Sumo on `t_die=5.1 t_kill=12.5` and was sent back at it 15 frames on,
        // `t_fight=1.0`, ten times in a minute (the gate's game in memory, f=37800-38130)
        let left: &[(i32, f32)] = self.left_foes.get(&o.id).map_or(&[], |l| l.as_slice());
        let left_stands = !left.is_empty()
            && left.iter().all(|(e, hp0)| {
                self.world
                    .enemies
                    .get(e)
                    .is_some_and(|x| self.def(x.def).is_some_and(|ed| self.world.enemy_hp(x, ed) >= *hp0))
            });
        // a frame too, for the share of it already built (rs179 2:54-3:00: a Grunt killed a Bot Lab frame and an
        // extractor frame while the commander stood 100-330 off; with finished buildings only, neither was a candidate)
        for b in self.world.own.values() {
            let Some(bd) = self.def(b.def).filter(|bd| !bd.mobile) else {
                continue;
            };
            let built = if b.done {
                1.0
            } else {
                b.progress.clamp(0.0, 1.0)
            };
            if built <= 0.0 {
                continue;
            }
            let (_, mut who) = self.fire_on(g, b);
            {
                // every armed enemy seen in reach of it fires on it, whether its shot has landed yet or not, in the
                // first weighing as in every one after: counted only once the rescue was on, the walk was begun
                // against the one that had fired and let go a look later against all in reach (the gate's game
                // f=47085-47145: a Gantry 78 s off `worth=8900` against one Mangonel, `worth=0` against those in
                // reach, three times in a minute)
                let had: &[i32] = on.as_ref().filter(|x| x.0.d2(&b.pos) <= f32::EPSILON).map_or(&[], |x| &x.1);
                // the raiders it came for stay until killed or seen gone (in sight or radar, out of their reach of it);
                // a raider shooting from the dark leaves no mark between hits (rs174 f=6180-6510: the Bot Lab's
                // Grunt out of sight, the rescue let go for 11 s), and one in sight in reach of it counts too
                let body = bd.radius;
                let reach = |e: &crate::world::Enemy| {
                    self.def(e.def).is_some_and(|ed| {
                        ed.mobile && ed.is_armed() && e.pos.d2(&b.pos) <= ed.range_ground + body
                    })
                };
                let more: Vec<i32> = self
                    .world
                    .enemies
                    .values()
                    .filter(|e| !who.contains(&e.id))
                    .filter(|e| {
                        if e.los || e.radar {
                            reach(e)
                        } else {
                            had.contains(&e.id)
                        }
                    })
                    .map(|e| e.id)
                    .collect();
                who.extend(more);
            }
            // only a foe that can hurt the building is one to save it from: the commander walked to a Solar under a
            // Fighter, which shoots aircraft only (owner's game 2026-12-19, `[ANV-RESCUE]` to armsolar@6792,264 from
            // armfig #23919)
            let foes: Vec<(&crate::world::Enemy, &Def)> = who
                .iter()
                .filter_map(|a| self.world.enemies.get(a))
                .filter_map(|e| {
                    self.def(e.def)
                        .filter(|ed| ed.mobile && ed.is_armed() && self.defs.dps(ed, bd) > 0.0)
                        .map(|ed| (e, ed))
                })
                .collect();
            if foes.is_empty() {
                continue;
            }
            if left_stands {
                if let Some((e, ed)) = foes.iter().find(|(e, _)| left.iter().any(|x| x.0 == e.id)) {
                    why.push(format!("{}#{} left {}#{}: the fight it walked out of stands", bd.name, b.id, ed.name, e.id));
                    continue;
                }
            }
            let on_b: f32 = foes.iter().map(|(_, ed)| self.defs.dps(ed, bd)).sum();
            let b_hp = if b.hp > 0.0 { b.hp } else { bd.health };
            // (a finished Solar closes under the fire and lasts longer: `Def::kill_secs`)
            let on_b = on_b.max(f32::EPSILON);
            let t_b = if b.done { bd.kill_secs(b_hp, on_b) } else { b_hp / on_b };
            let t_go = self.walk_own(d, o.pos, b.pos, d.range_ground);
            // the building itself is saved only if reached before it falls; the raid goes on either way
            let saved = t_go < t_b;
            // killed one at a time, the one hurting it most per second of our fire first (as in safety)
            let fight_line = |e: &crate::world::Enemy, ed: &Def| {
                // it stands at what it fires on, so it is closed on at any speed and every weapon counts (rs218
                // f=15375: a Brute at the Bot Lab read `unhurtable`, faster than the commander and out of its
                // laser's range as if it chose the distance)
                let mine =
                    self.defs
                        .dps_reach(d, ed, 1.0, self.defs.e_ours, self.defs.e_sto_ours, 0.0);
                let ehp = self.world.enemy_hp(e, ed);
                (
                    self.defs.dps(ed, d),
                    if mine > 0.0 {
                        ehp / mine
                    } else {
                        f32::INFINITY
                    },
                    e.id,
                )
            };
            // (dps on the commander, our time to kill it, id, seconds into the fight it starts firing)
            let mut line: Vec<(f32, f32, i32, f32)> = foes
                .iter()
                .map(|(e, ed)| {
                    let (h, k, id) = fight_line(e, ed);
                    (h, k, id, 0.0)
                })
                .collect();
            // and what comes to the fight joins it: every armed enemy in sight or radar that reaches the building before
            // the fight is over fires from the second it gets there, and is killed in its turn. Weighed against the raiders
            // at the building alone, the commander went to save a Tidal in the middle `worth=230 cost=34` at 23:14 and died
            // there at 24:25 to seven Levelers and a Pounder that came on it, 200-500 off (rs245 f=41820-43950)
            let mut joined = 0usize;
            loop {
                let t_end = t_go + line.iter().map(|x| x.1).sum::<f32>();
                let comers: Vec<(f32, f32, i32, f32)> = self
                    .world
                    .enemies
                    .values()
                    .filter(|e| (e.los || e.radar) && !line.iter().any(|x| x.2 == e.id))
                    .filter_map(|e| {
                        let ed = self
                            .def(e.def)
                            .filter(|ed| ed.mobile && ed.is_armed() && ed.speed > 0.0)?;
                        let at = self.walk_own(ed, e.pos, b.pos, ed.range_ground);
                        (at < t_end).then(|| {
                            let (h, k, id) = fight_line(e, ed);
                            (h, k, id, (at - t_go).max(0.0))
                        })
                    })
                    .collect();
                if comers.is_empty() {
                    break;
                }
                joined += comers.len();
                line.extend(comers);
                if line.iter().any(|x| !x.1.is_finite()) {
                    break;
                }
            }
            if line.iter().any(|x| !x.1.is_finite()) {
                let names: Vec<String> = foes
                    .iter()
                    .filter(|(_, ed)| self.defs.dps_ours(d, ed) <= 0.0)
                    .map(|(e, ed)| format!("{}#{}", ed.name, e.id))
                    .collect();
                why.push(format!(
                    "{}#{} unhurtable {}",
                    bd.name,
                    b.id,
                    names.join(",")
                ));
                continue;
            }
            line.sort_by(|a, b| (b.0 * a.1).total_cmp(&(a.0 * b.1)));
            let (mut t, mut taken) = (0.0f32, 0.0f32);
            for &(h, k, _, from) in &line {
                t = t.max(from) + k;
                taken += h * (t - from).max(0.0);
            }
            if taken >= hp {
                why.push(format!(
                    "{}#{} dies taken={taken:.0}/{hp:.0} joined={joined}",
                    bd.name, b.id
                ));
                continue;
            }
            let spent = taken / d.health.max(f32::EPSILON) * d.value(ev);
            let rebuild = bd.build_time / d.build_speed.max(f32::EPSILON);
            let here = if saved {
                (bd.value(ev) + rate * rebuild) * built
            } else {
                0.0
            };
            // only a raider that cannot open our reach over the walk and the fight is ours to kill, and only then does
            // its raid end: a faster one sees us coming and leaves to raid elsewhere (rs218 f=10380: a 29 s walk to an
            // Incisor, 85 against the commander's 37.5, at an outer extractor; rs176 the Rover at 146)
            // a raider stays in the fight when it can't outrun us, or when it must come inside our reach to hit what
            // we stand at (its range no longer than ours): faster, it still either razes inside our reach or leaves the
            // base alone. Read as speed alone, every Ak left (81 against the commander's 37.5), its raid and its kill
            // were 0 and every building `worth=0`: the owner's Comet Catcher game of 2026-12-10, two Grunts razed the
            // base while the commander built extractors 1,600 away ("YOU JUST HAD 2 FUCKING GRUNTS OBLITERATE YOUR BASE")
            // - and none that already ran from one of ours: a Cortex scout (corfav #1113, faster, its range under the
            // commander's) left each building as the commander came and razed the next, two extractors and a radar, the
            // commander walked after it three times in 27 s and finished none of four builds (the gate's game at
            // b8c47c8+, f=7455-8400, the `unfinished` stop at 4:51). Seen to run, it is known to (`ran`)
            let stays = |e: &crate::world::Enemy, ed: &Def| {
                !(ed.speed > d.speed && self.ran.contains(&e.id))
                    && (ed.range_ground <= d.range_ground || (ed.speed - d.speed).max(0.0) * (t_go + t) <= d.range_ground)
            };
            let on_all: f32 = foes
                .iter()
                .filter(|(e, ed)| stays(e, ed))
                .map(|(_, ed)| self.dps_vs(ed, &[(b.def, 1.0)]))
                .sum();
            // the raid runs until something of ours kills it: the first of our other armed units to get there and kill
            // what stays (its walk plus its kill time), else the horizon. Counted to the horizon alone, every raider at
            // any building was worth thousands and the commander walked 31.7 s for two Thuds while our army was 7x
            // theirs (rs216 f=23925, replayed)
            let by_other = self
                .world
                .own
                .values()
                .filter(|u| u.done && u.id != o.id)
                .filter_map(|u| {
                    self.def(u.def)
                        .filter(|ud| ud.mobile && !ud.builder && ud.is_armed())
                        .map(|ud| (u, ud))
                })
                .filter_map(|(u, ud)| {
                    let go =
                        self.walk_own(ud, u.pos, b.pos, ud.range_ground);
                    // only a unit already answering: in reach of the building, or hunting one of them. rs218 f=14820: a
                    // Warrior of the army's `defend kept (2530,1374)` read as the answer in 7.1 s, 538 from the Leveler
                    // and closing to 451, while the Leveler razed the Sentries and lived to 11:26
                    let coming = go <= 0.0
                        || self
                            .army
                            .hunt
                            .get(&u.id)
                            .is_some_and(|h| foes.iter().any(|(e, _)| e.id == *h));
                    if !coming {
                        return None;
                    }
                    let k: f32 = foes
                        .iter()
                        .filter(|(e, ed)| stays(e, ed))
                        .map(|(e, ed)| {
                            let ehp = self.world.enemy_hp(e, ed);
                            ehp / self
                                .defs
                                .dps_reach(ud, ed, 1.0, self.defs.e_ours, self.defs.e_sto_ours, 0.0)
                                .max(f32::EPSILON)
                        })
                        .sum();
                    // and only one that outlives them: rs218 f=14820 three units defended 250 from the Sentries and
                    // the Leveler, a riot tank of 1400 hp, lived to 11:26
                    let on_u: f32 = foes
                        .iter()
                        .filter(|(e, ed)| stays(e, ed))
                        .map(|(_, ed)| self.defs.dps(ed, ud))
                        .sum();
                    let u_hp = if u.hp > 0.0 { u.hp } else { ud.health };
                    (k < u_hp / on_u.max(f32::EPSILON)).then_some((
                        go + k,
                        u.id,
                        ud.name.as_str(),
                        u.pos,
                    ))
                })
                .fold(
                    (horizon, 0, "-", o.pos),
                    |a, x| if x.0 < a.0 { x } else { a },
                );
            let (by_other, by_id, by_name, by_at) = by_other;
            let by_d = foes
                .iter()
                .map(|(e, _)| e.pos.d2(&by_at))
                .fold(f32::INFINITY, f32::min);
            // what the raid razes after this building if it is left alone: our buildings by how far they stand from here,
            // each reached by their walk and brought down by their fire in turn, till something of ours answers or the
            // horizon ends, and no farther than the first one our guns hold against them. Only what falls after our fight
            // would be over is saved by it. Their fire times our metal per hp over the horizon, with no walk in it and no
            // guns on the way, credited one Guard 4,000 from home with nearly all we had (`raid=43901 by_other=700.4`, two
            // raiders on it); the commander went, and died there (sim vw4 f=50025-51068, lost at 28:23; 128 of the 141
            // rescues of sims vw1-8 were valued so)
            let raiders: Vec<(i32, f32)> = foes.iter().filter(|(e, ed)| stays(e, ed)).map(|(e, _)| (e.def, 1.0)).collect();
            let pace = foes.iter().filter(|(e, ed)| stays(e, ed)).map(|(_, ed)| ed.speed).fold(0.0f32, f32::max);
            let raider_ids: Vec<i32> = raiders.iter().map(|r| r.0).collect();
            // a gun of ours holds a building only where it reaches every place they can shoot it from: they stand on the
            // side away from the gun, their own range off. Held wherever the building itself was in the gun's range, one
            // Sentry 333 from our extractor ended the raid before it began (`raid=0`) while the Gator stood 430 from that
            // Sentry and shot the radar, the extractor, an Advanced Solar and four frames in the lab, the commander
            // refusing every look (sim tw28 f=5640-6240)
            let off = foes.iter().filter(|(e, ed)| stays(e, ed)).map(|(_, ed)| ed.range_ground).fold(0.0f32, f32::max);
            let mut raid = 0.0f32;
            if on_all > 0.0 && pace > 0.0 {
                let mut next: Vec<(f32, &(Vec3, f32, f32, &Def))> =
                    standing.iter().map(|s| (s.0.d2(&b.pos), s)).filter(|s| s.0 > f32::EPSILON).collect();
                next.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut razing = t_b;
                for (far, (at, v, shp, bd)) in next {
                    razing += bd.kill_secs(*shp, on_all);
                    // and walked there from this building, over the ground the raiders walk
                    let _ = far;
                    let falls = razing + self.walk_kinds(&raider_ids, b.pos, *at, 0.0, pace);
                    if falls >= by_other {
                        break;
                    }
                    let held: Vec<(i32, f32)> =
                        guns.iter().filter(|x| x.1.d2(at) + off <= x.2).map(|x| (x.0, 1.0)).collect();
                    if !held.is_empty()
                        && self.force_of(&held, &raiders).strength() >= self.force_of(&raiders, &held).strength()
                    {
                        break;
                    }
                    if falls > t_go + t {
                        raid += v;
                    }
                }
            }
            // ours to kill only if we are there first (rs216 f=23925: a 31.7 s walk for two Thuds the army met at 23.9)
            let first = t_go + t <= by_other;
            let kill: f32 = if first {
                foes.iter()
                    .filter(|(e, ed)| stays(e, ed))
                    .map(|(_, ed)| ed.value(ev))
                    .sum()
            } else {
                0.0
            };
            // and a lab making units loses each frame it begins while they stand in reach of its yard: the metal it draws
            // into them is thrown away until the raid ends, at `by_other` left alone and when our fight is over if it
            // goes. Valued at its building alone, one Pawn by the Vehicle Plant killed 52 Janus frames in 13 s, the plant
            // read `worth=57` (the Pawn's metal) against a 38 s walk, and the commander went on to a Solar 1,600 off
            // (sim ln5 f=5745-6510; the energy stall at 3:37 followed, four Solars razed meanwhile)
            let yard = if b.done && bd.factory && g.unit_order_count(b.id) > 0 {
                let (ldm, _) = self.lab_draw(bd);
                let span = (by_other.min(horizon) - (t_go + t)).max(0.0);
                let fed = ((eco.m_inc * span + eco.m_cur) / (ldm * span).max(f32::EPSILON)).clamp(0.0, 1.0);
                ldm * fed * span
            } else {
                0.0
            };
            let worth = here + raid + kill + yard;
            // (with its parts logged: the stake, the walk's share caught on the way, the caught share where it stands, the
            // risk of standing still and the way home it adds, to find which of them prices one Grunt's raid at 10,000)
            let mut parts = String::new();
            let walk = com.map_or(0.0, |(stake, hold, raider, ready)| {
                // what going there adds to what it risks anyway, as its jobs and its helps are charged: charged whole, the
                // walk home to one Gator it beats in 4 s read 265-1,000 while it walked the same way home to a Solar worth
                // 33 (sim tw28 f=5640-6390)
                let r = self.com_risk_rel(g, d, o.def, o.pos, b.pos, t, stake, hold, (ready, raider));
                let whole = self.com_risk(g, d, o.def, o.pos, b.pos, t, stake, hold, (ready, raider)).0;
                parts = format!(
                    "[stake={stake:.0} hold={hold:.2} risk={whole:.0} way={:.3} reach={:.1} caught={:.2} stay={:.0} back={:.0}]",
                    r.1, r.3, r.4, r.5, r.0 - (whole - r.5).max(0.0)
                );
                r.0
            });
            let cost = rate * rescue_secs(t_go, t) + spent + walk;
            let net = worth - cost;
            if net <= 0.0 {
                why.push(format!(
                    "{}#{} worth={worth:.0} raid={raid:.0} yard={yard:.0} by_other={by_other:.1}:{by_name}#{by_id}@{by_d:.0} kill={kill:.0} cost={cost:.0} walk={walk:.0}{parts} joined={joined} t_go={t_go:.1} t_fight={t:.1}",
                    bd.name, b.id
                ));
            }
            if net > 0.0 && best.as_ref().is_none_or(|x| net > x.0) {
                let note = format!(
                    "[save={}@{:.0},{:.0} worth={worth:.0} here={here:.0} raid={raid:.0} yard={yard:.0} by_other={by_other:.1}:{by_name}#{by_id}@{by_d:.0} kill={kill:.0} cost={cost:.0} walk={walk:.0} joined={joined} t_go={t_go:.1} t_b={t_b:.1} t_fight={t:.1} taken={taken:.0}/{hp:.0} foes={}]",
                    bd.name,
                    b.pos.x,
                    b.pos.z,
                    foes.iter().map(|(e, ed)| format!("{}#{}", ed.name, e.id)).collect::<Vec<_>>().join(",")
                );
                // in the order it kills them: the first is the one it attacks
                best = Some((net, b.pos, note, line.iter().map(|x| x.2).collect(), worth, rescue_secs(t_go, t)));
            }
        }
        if best.is_none() && !why.is_empty() {
            g.log(&format!(
                "[ANV-RESCUE] f={} {} #{} at ({:.0},{:.0}) none: {}",
                g.frame,
                d.name,
                o.id,
                o.pos.x,
                o.pos.z,
                why.join("; ")
            ));
        }
        // with what the rescue saves (`worth`), the value it offers `take_for` against the task the builder holds, and how
        // long it is away
        best.map(|(_, p, n, f, w, s)| (p, n, f, w, s))
    }

    /// Safety gives a builder back to the economy: its fight or rescue is over, and this same pass picks for it
    /// (`on_frame_in`, by `econ_dirty`). What was weighed for the job it had says nothing of the next: the threat and the
    /// nothing found on its way are weighed anew, as when a job ends idle (`on_idle`). The one way out of a fight: freed
    /// in four places by hand, two of them stopped the commander and told no one, and it stood with a Pawn on its way to
    /// it, weighed under that Pawn before and so passed over by every pick (sim idle31 f=7860, the idle stop at 4:24).
    /// No stop is sent: the pick's order replaces the fight's, and one that finds nothing is stopped there
    /// (`search_end` "nothing")
    pub(super) fn give_back(&mut self, id: i32, frame: i32) {
        self.engaged.remove(&id);
        self.threat_weighed.remove(&id);
        self.found_nothing.remove(&id);
        self.weighed_on.remove(&id);
        self.econ_dirty = true;
        if let Some(o) = self.world.own.get_mut(&id) {
            o.job = Job::None;
            o.spend = 0.0;
            o.job_frame = frame;
            // free for the tree again (`take`)
            o.by = "";
            o.task_v = 0.0;
        }
    }

    /// A build order given and not yet arrived at the unit (see `answer_orders`), and not found lost.
    pub fn in_flight(&self, u: i32) -> bool {
        self.order_watch.iter().any(|w| w.0 == u && !w.4)
    }

    /// The builders' slow update: drops the job of a builder whose walk no longer gets nearer its site, releases claims
    /// no builder works on, and queues the builders to be weighed (`pick_next`), those with nothing to do first, then
    /// the one helper longest unweighed; those under fire or with a raider coming are left to `safety`
    pub fn builders(&mut self, g: &mut Game) {
        self.idle_late(g);
        // a walk that does not get there: a builder that came no closer to its site than its best for as long as walking
        // the rest from there takes (and its order to arrive) is blocked - a player sees a unit that should have arrived
        // pushing at the same spot. Its job goes, and the site is out of reach for its move type (rs189: the commander's
        // Beamer order at (2176,1488) from 6:23 to 12:20, the commander pressing north at (2205,1728), z unchanged for
        // ten minutes, a cliff of 100 between it and the site; nothing built from 5:01 to 12:27)
        let walkers: Vec<(i32, Vec3, Vec3, i32, f32, f32, i32, i32, i32, f32)> = self
            .world
            .own
            .values()
            .filter_map(|o| match o.job {
                // reached from the footprint's edge: a builder at work stands up to half the building off its centre
                Job::Build { def, pos } => self
                    .def(o.def)
                    .filter(|d| d.mobile && d.speed > 0.0 && !d.flies)
                    .map(|d| {
                        let foot = self
                            .def(def)
                            .map_or(0.0, |b| (b.xsize.max(b.zsize) * 8) as f32);
                        (
                            o.id,
                            pos,
                            o.pos,
                            o.def,
                            d.build_distance + foot / 2.0,
                            d.speed,
                            d.path_type,
                            o.hit,
                            o.job_frame,
                            o.pos.d2(&pos),
                        )
                    }),
                _ => None,
            })
            .collect();
        let mut stuck: Vec<(i32, i32, Vec3, f32, f32, String)> = Vec::new();
        for (id, pos, at, def, reach, speed, pt, hit, since, near) in walkers {
            // one fighting or hit since is held by the fight or the safety check, not by the ground; and a walk is timed
            // from its order: one given the same site again after the safety check sent it off kept the best from before
            // its leave, and was out of reach at the first look (sim self116 f=5715: Construction Bot #1224 back to its
            // turret frame at (1576,3672) after 36 s away from a Grunt, `best=303 for 36 s`; the frame stood till 9:53
            // and the site was barred to every bot)
            let kept = self.walk_best.get(&id).copied();
            let fresh = kept.is_none_or(|e| {
                e.0.d2(&pos) > 0.0 || hit > e.2 || since > e.2 || self.engaged.contains_key(&id)
            });
            // the path is measured to the reach already; the reach to the footprint only tells one that arrived
            // - and the walk left is asked only when it can say "stuck": at the job's start, and once the walk from the best
            //   has had its own time. Before that no walk is late whatever it measures, and every builder with a building
            //   job was measured at every slow update: `walkers` over its limit, 2,137-2,600 calls a game minute in 8-19
            //   minutes of each of the gate's 4 games in memory against BARb_det (hf_0-3, ts_0-3, 2026-12-21). A walk
            //   that came nearer is seen at that time, not at once, and its time starts again from there
            let due = |e: (Vec3, f32, i32, Option<f32>)| {
                // along: `e.1`, the best walk left, is over the ground (`path_len`, else `walk_len`), as `rest` below
                let rest = if e.1 <= reach { 0.0 } else { e.3.unwrap_or(e.1) };
                rest > 0.0 && g.frame - e.2 > (rest / speed * FPS) as i32 + self.order_delay
            };
            if !fresh && !kept.is_some_and(due) {
                continue;
            }
            // the way left along the path: a detour walks off from the site in a straight line (rs189 f=18150-19350: a
            // Construction Bot 317 -> 681 straight off on its way round)
            let dist = {
                let _t = TimeOnDrop::new(self, "walkers");
                let Some(d) = self.def(def) else { continue };
                self.path_len(g, d.path_type, at, pos, d.build_distance).unwrap_or_else(|| self.walk_len(d, at, pos))
            };
            let e = match kept {
                Some(e) if !fresh && dist >= e.1 => e,
                _ => {
                    // the way round it was timed by stays with the same walk (`way_left` wants the next one shorter)
                    self.walk_best.insert(id, (pos, dist, g.frame, kept.filter(|_| !fresh).and_then(|e| e.3)));
                    continue;
                }
            };
            let (best, from, round) = (e.1, e.2, e.3);
            // by the engine's way round our buildings once it was asked (`way_left`), else by the ground's
            let rest = if best <= reach { 0.0 } else { round.unwrap_or(best) };
            // and still walking: one at work, or waiting on its order, stands (rs189 f=2100-2190: the commander built a
            // Solar from 185 off its centre, the reach counted to the footprint's corner, at speed 0)
            // asked last, of one that has way left and is past the time it takes: asked first, of every standing
            // builder at every look (one at work stands at its site), the velocity was 1,552 of 1,976 the answer it had a
            // game minute (sim q04, team 0, 18:00, `Unit_getVel@walkers`)
            // standing still counts too: one that has way left past its reach and has not come closer for the walk's
            // time is not at work there. Asked only of a moving one, the commander walled in by our own buildings stood
            // at speed 0 with its Vehicle Plant order 332 off for 66 s and was let be until a twitch (vs96 f=22096-24510:
            // `Unit_getVel` 0 from f=22515, `[ANV-STUCK] ... for 80 s` at the first non-zero)
            // ... but one standing beside a frame of its job is at work: it builds from past the reach counted here
            // (sim self124 with standing counted: 81 stuck, the commander at its extractor frame from 180-365 off; rs189).
            // The walled-in commander had no frame at its site
            // along: `rest` is the walk left over the ground (`path_len`, else `walk_len`)
            let late = rest > 0.0 && g.frame - from > (rest / speed * FPS) as i32 + self.order_delay;
            // the walk and `near` are measured from the position the world last read, and the world reads a builder's only
            // near something (world.rs `refresh`): a walker past its time is read where it is before it is called stuck,
            // once, the case being rare. Unread, the commander stood at work at its extractor frame at (1024,2416), 165 off,
            // while the world had it 370 off where it set out (tape: `Unit_getPos` unasked f=1995-2340), `best=417 for 12
            // s`; stopped, the frame decayed and the opening lost 20 s and a lab replan (v1a20 f=2340, v1a19, v1a09-v1a11)
            // - and only one that could have walked into its reach since the world read it, at its speed: read later, it
            // can't be there yet (the gate tape, 22:00: 32 of 44 re-reads the answer the world had). Tested as "not read
            // since its best", the read 15 frames after the best barred it: v1a21 f=2310, best set f=1950, read f=1965 at
            // (1347,2613) `near=379 reach=177`, the commander 153 off at f=2311; the extractor was never built
            let walked = |o: &crate::world::Own| near - speed * (g.frame - o.read) as f32 / FPS <= reach;
            if late && self.world.own.get(&id).is_some_and(walked) {
                // the world read looks at it next (`World::wanted`), and it is judged then; one read this very update is
                // judged now
                if self.world.own.get(&id).is_some_and(|o| o.read < g.frame) {
                    self.world.wanted.insert(id);
                    continue;
                }
            }
            // ... and one within its reach of a frame at its site is at work whether it stands or not: a builder shuffles as
            // it builds, and the commander's extractor frame at (1024,2416), begun from 161 off, was dropped as out of
            // reach while it built (v1a11 f=2310 `best=417`: the path measured to the frame's own blocked centre; the frame
            // died at 1:31, the commander walked 690 east to the lab and back west at f=3181; the same site in v1a09-v1a11)
            // - and the one that began the frame had it in reach, whatever is counted here: the first Construction Vehicle
            //   #1105 began its Solar at f=3290 and, still rolling to a stop 172 off against a counted 170, was called out of
            //   reach 10 frames later. In the sims wm2 and wm4 it left the Solar for a Hovercraft Platform, a second lab at
            //   1:53; in wn2-wn8, where that lab no longer paid, it had nothing (the idle stop at 1:52)
            let frames: Vec<i32> = if late {
                self
                    .world
                    .own
                    .values()
                    // `d2` is the distance (game.rs), so the old `<= 64 x 64` took any frame within 4,096 for the site's
                    .filter(|f| !f.done && self.def(f.def).is_some_and(|d| !d.mobile) && f.pos.d2(&pos) <= 64.0)
                    .map(|f| f.begun_by)
                    .collect()
            } else {
                Vec::new()
            };
            let (frame_here, began) = (!frames.is_empty(), frames.contains(&id));
            let walks = self.world.own.get(&id).is_some_and(|o| o.vel.x.hypot(o.vel.z) > 0.0);
            if late && !began && !(frame_here && near <= reach) && (walks || !frame_here) {
                let at = self.world.own.get(&id).map_or(pos, |o| o.pos);
                // late by a walk forecast without our buildings: the engine's own way, asked once for this late builder in
                // the one walk slot, tells one walking round them from one that can't get there. An answer asked for since
                // this walk was last timed is taken, however far the builder has come in that time
                if pt >= 0 {
                    let moved = speed * (g.frame - from) as f32 / FPS;
                    // to its build distance, as the forecast was (`path_len` above)
                    let goal = self.def(def).map_or(reach, |b| b.build_distance);
                    let Some(course) = self.engine_walk(g, pt, at, pos, goal, moved) else { continue };
                    if let Some(left) = way_left(&course, pos, reach, round) {
                        g.log(&format!("[ANV-ROUND] f={} #{id} site ({:.0},{:.0}) best={best:.0} left={left:.0} near={near:.0}", g.frame, pos.x, pos.z));
                        self.walk_best.insert(id, (pos, dist, g.frame, Some(left)));
                        continue;
                    }
                }
                stuck.push((id, pt, pos, best, (g.frame - from) as f32 / FPS,
                    format!(" at ({:.0},{:.0}) near={near:.0} reach={reach:.0} frame={frame_here}", at.x, at.z)));
            }
        }
        for (u, pt, pos, best, secs, inputs) in stuck {
            g.log(&format!("[ANV-STUCK] f={} #{u} site ({:.0},{:.0}) best={best:.0} for {secs:.0} s: out of reach{inputs}", g.frame, pos.x, pos.z));
            self.no_reach.push((pt, pos));
            self.walk_best.remove(&u);
            self.claims.retain(|c| c.2 != u);
            self.stop_unit(g, u, "job");
            if let Some(o) = self.world.own.get_mut(&u) {
                o.job = Job::None;
                o.spend = 0.0;
            }
        }
        let army: Vec<Vec3> = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .map(|o| o.pos)
            .collect();
        // a builder under a threat it has not been weighed under is news to its job, whatever it is doing: no unit of ours
        // walks off (safety stays or fights), so the pick is what answers a foe that would kill it at its site, with the
        // foe in the sites' risk (`exposure`). Left to safety, the commander built on at an extractor in their half for
        // 18 s while their commander walked at it (`fire_at=18.3 wins=false` f=15630), and the game was lost at 9:11
        // (sim es22). Once per new set of foes: the same set changes nothing the pick reads
        let threats: BTreeMap<i32, Vec<i32>> = self
            .world
            .own
            .values()
            .filter(|o| o.done && !self.army.has(o.id) && !self.engaged.contains_key(&o.id))
            .filter(|o| self.def(o.def).is_some_and(|d| d.builder && !d.factory && d.mobile))
            .filter_map(|o| {
                let (dps, mut who, _) = self.threat(g, o, &army);
                who.sort_unstable();
                (dps > 0.0).then_some((o.id, who))
            })
            .collect();
        self.threat_weighed.retain(|id, _| threats.contains_key(id));
        // and only where the builder's minute has room for another order (`Game::order_room`, the churn budget; no fixed
        // 10 s since the owner, 2026-12-21: "we want nothing hardcoded but optimise against churn"; the pick weighs the
        // foes it knows in the site's risk): a Gator walking in changed the set
        // each slow update, and the commander was weighed at 6646 and 6661, 7727 and 7741, each time sent the same guard
        // or reclaim again, 11 orders in 52 s (sim ch13o, the churn stop at 4:33)
        let new_threat = |o: &crate::world::Own| {
            // (one with no job decides for the first time since its last was done, not again: its frame is the one its work
            // ended on, and held to the 10 s the constructor #1295, its reclaim done with a Pawn in reach, stood with no
            // order, sim idle4 f=6503, the idle stop at 3:39)
            (o.job == Job::None || g.order_room(o.id, crate::game::ORDER_PACE))
                // (a foe not weighed before: one that went away only makes the job safer, no reason to leave it)
                && threats
                    .get(&o.id)
                    .is_some_and(|w| self.threat_weighed.get(&o.id).is_none_or(|was| w.iter().any(|x| !was.contains(x))))
        };
        let idle: Vec<i32> = self
            .world
            .own
            .values()
            // a helper (a guard never ends, so the engine never calls it idle) weighs the jobs again each slow update
            // (rs040: 7 picks between 1:40 and 5:00, the commander guarding the lab while extractors stood at 4)
            // a build order the engine dropped without starting it (no site, blocked) leaves no order and no idle call:
            // the builder is free once a slow update has passed with nothing queued (rs042: the commander stood from
            // 1:36 to the end after a wind order that never started)
            .filter(|o| {
                o.done
                    && (o.job == Job::None
                        || new_threat(o)
                        // (a repairer as a helper: weighed again for a job that pays more than the health it gives back)
                        // at most every 10 game seconds (owner, 2026-12-11: "you are allowed to redecide every 10 seconds
                        // max"): weighed each slow update, the commander went guard / build / guard / build at 6286,
                        // 6616, 7066, 7081, 11 orders in 52 s (sim ch3, the churn gate)
                        // - and never while its choice stands (`help_stands`)
                        || matches!(o.job, Job::Assist(_) | Job::Repair(_))
                            && !help_stands(self.weighed_on.get(&o.id).map(|w| w.2), g.frame)
                            && g.order_room(o.id, crate::game::ORDER_PACE)
                        // a reclaim order read as gone (its queue empty) is weighed again only where its minute has room
                        // (a finished reclaim frees the builder by its idle event, not here): at the next slow update the
                        // commander was sent the same wreck again, 15 frames after the first (sim ch12 f=16636/16651,
                        // feature 13), and its orders tripped the churn gate at 9:48
                        || matches!(o.job, Job::Reclaim(_))
                            && g.unit_order_count(o.id) == 0
                            && g.frame - o.job_frame > self.order_delay && g.order_room(o.id, crate::game::ORDER_PACE)
                        // (and a build only once the slowest order yet could have arrived: the watch of a frame that
                        // already stands ends at once, and its order still on its way read as dropped - the commander
                        // picked for at +15 and +30 frames for the Solar frame it had just been sent to, the gate's
                        // game f=51751-51781, orders taking 30)
                        || matches!(o.job, Job::Build { .. })
                            && g.unit_order_count(o.id) == 0
                            && g.frame - o.job_frame > self.order_delay
                            && !self.in_flight(o.id))
            })
            // one on its walk out is carrying a decision: it is picked for again when the walk ends (its idle, or
            // safety's `stay`). Taken as jobless at each slow update, the commander was given a solar a second and sent
            // off it a second later, 28 times in a minute, each pick a full search (`[ANV-DECIDE] #1000 energy /
            // carried`, the gate's game 25:00, six Aggravators on it); and a constructor's new job read as work to stay
            // for, the stay stopped it, jobless it left again (`[ANV-SAFE] #5949 stay / leave`, 11 in minute 24)
            // (its move in its queue, or sent no longer ago than the slowest order yet takes to arrive)
            .filter(|o| {
                !self
                    .leave_to
                    .get(&o.id)
                    .is_some_and(|l| g.frame - l.1 <= self.order_delay || g.unit_order_count(o.id) > 0)
            })
            .filter(|o| {
                self.def(o.def)
                    .is_some_and(|d| d.builder && !d.factory && d.mobile)
            })
            .filter(|o| !self.army.has(o.id))
            // one under fire, or with a raider coming at it, is weighed once for that threat (`new_threat`), then held to
            // the job that answer gave until the foes change: weighed at every look, one that left a raider still on its
            // way was sent back out by the next pick, 15 frames later (rs173: 31 leaves from blip #18578, `mex=0` to 9:00)
            .filter(|o| !threats.contains_key(&o.id) || new_threat(o))
            // nor one in a fight it took on: the engine calls it idle when its fight order reaches the spot, which clears
            // the job, and the pick sent it off with the foe still there (rs183 f=5190: `fight` on a Gator at 387 at
            // f=5175, `energy:armtide@1560,1032` picked 15 frames later, and the Gator killed three Solars behind it)
            .filter(|o| !self.engaged.contains_key(&o.id))
            .map(|o| o.id)
            .collect();
        for id in &idle {
            if let Some(w) = threats.get(id) {
                self.threat_weighed.insert(*id, w.clone());
            }
        }
        // the builders with nothing to do first, then the helpers, the longest unweighed first. A helper is building
        // already: weighing it again only asks whether a better job came up, so one helper is weighed a tick, the one
        // longest unweighed (a weighed helper's job_frame is reset, so they take turns). Weighed every slow update, 40
        // helpers took 170 s of compute per game minute and the game ran at a third of its speed (rs228 f=48600,
        // `options=151485/1196`). Bounded by the tick's wall time instead (1/30 s), a faster machine or a cheaper
        // valuation weighed other helpers and took other decisions on the same game (rs264 decide: posts' `held=`
        // changed from f=10950 when the force values became cheaper; owner, 2026-12-02: "i think the catch up actually
        // ruins your entire decision tree")
        // and one whose last weighing found nothing it could take or help is in the helper's place: weighing it again only
        // asks whether something came up since. It kept its old job frame, so it stayed the longest unweighed and was
        // weighed at every slow update, first (rs266 37:00 replayed: two builders with no job, 655 frames since their
        // last, at the head of all 120 queues of the minute; every pick logged that minute was a lab worth less than
        // nothing)
        self.found_nothing.retain(|id, _| idle.contains(id));
        // kept while the builder lives and waits (a helper just weighed is out of `idle` for a slow update)
        let own = &self.world.own;
        self.weighed_on
            .retain(|id, _| own.get(id).is_some_and(|o| matches!(o.job, Job::Assist(_) | Job::Repair(_) | Job::None)));
        let waits = |o: &crate::world::Own| {
            matches!(o.job, Job::Assist(_) | Job::Repair(_))
                // (and one whose reclaim's queue ran out and whose weighing found nothing: it is jobless but for the wreck
                // field it was left on. Not counted here, it was searched afresh at every slow update - the advanced
                // constructor #6604 eight full searches in minute 14 of the gate tape v1a42 replayed, each `no decision
                // left`, every open spot walked for each extractor kind)
                || matches!(o.job, Job::None | Job::Reclaim(_)) && self.found_nothing.contains_key(&o.id)
        };
        let weighed = |o: &crate::world::Own| {
            self.found_nothing
                .get(&o.id)
                .copied()
                .unwrap_or(o.job_frame)
        };
        // and before them all one that stands with no order: the others lose nothing by their turn coming later. An
        // Advanced Construction Bot #5732, its Advanced Fusion Reactor done, came after ten builders that had orders and
        // was given its lab 31 frames on, two too late to have it before the owner's 2 s (sim vi9 f=50700-50731, the
        // idle stop at 28:12)
        // and of the helpers, one whose lab finished the unit it was weighed for first, the one drawing most first
        // (`help_due`: its help goes on to a unit nobody weighed)
        let mut idle = idle;
        self.help_due.retain(|id| own.get(id).is_some_and(|o| matches!(o.job, Job::Assist(_))));
        idle.sort_by_cached_key(|id| {
            let ordered = g.order_on_way(*id) || g.unit_order_count(*id) > 0;
            let due = self.help_due.contains(id);
            self.world.own.get(id).map_or((ordered, false, true, 0, 0), |o| {
                let bp = self.def(o.def).map_or(0, |d| d.build_speed as i32);
                (ordered, waits(o), !due, if due { -bp } else { 0 }, weighed(o))
            })
        });
        // one builder is weighed a frame, in that order, over the frames to the next slow update (`pick_next`): weighed
        // all on the slow update's frame, the job search of ~7 idle builders at ~40 ms each made that one frame 300 ms
        // and every slow frame went over the 33 ms a frame has (rs266 replayed, team 1 at 30:00: `over=120` of 120,
        // worst 311 ms of builders) - the game froze to 1 fps on the owner's machine (2026-12-02). By frame number,
        // never by the clock: the same game takes the same decisions on any machine. A helper is building already, so
        // only the one longest unweighed is queued
        let mut queue = std::collections::VecDeque::new();
        let mut helper_queued = false;
        for bid in idle {
            let Some(o) = self.world.own.get(&bid) else {
                continue;
            };
            if waits(o) {
                if helper_queued {
                    continue;
                }
                helper_queued = true;
                self.help_due.remove(&bid);
            }
            queue.push_back((bid, o.job_frame));
        }
        // a pick cut short in the last update goes on first (`pick_next`): its plans played so far are kept
        // One whose builder took another job since (an order, a fight) or is gone is over: kept, it stood at the head in
        // the builder's place, passed over as stale on every frame, and the builder was never weighed again (vfy275: the
        // commander idle from 0:12 to the end)
        if let Some(c) = self.pick_cut {
            if self.world.own.get(&c.0).is_some_and(|o| o.job_frame == c.1) {
                queue.retain(|q| q.0 != c.0);
                queue.push_front(c);
            } else {
                self.drop_cut(g);
            }
        }
        // the picks start on the next frame: the slow pass's frame holds the world read and every part's update, and a
        // pick on it had no ceiling it could share (`frame_left`)
        // the round begins: every one of them is priced before any is given work (`next_phase`)
        self.gathering = !queue.is_empty();
        self.plan_stepped.clear();
        // a given constructor stands while the lab is ours and its order is still that unit (a lab gone or given another
        // never begins it)
        let (own, order) = (&self.world.own, &self.fac_order);
        self.lab_given.retain(|l, d| own.contains_key(l) && order.get(l).is_some_and(|x| x.1 == *d));
        self.offers.clear();
        self.again.clear();
        self.alone = false;
        self.booked = false;
        self.pick_queue = queue;
        // a claim the builder no longer works on is released
        let own = &self.world.own;
        self.claims.retain(|c| own.get(&c.2).is_some_and(|o| matches!(o.job, Job::Build { def, .. } if def == c.0)));
    }

    /// A cut pick that will not go on: its kept finds are let go, as when a pick ends
    fn drop_cut(&mut self, g: &Game) {
        if let Some((u, _)) = self.pick_cut {
            g.log(&format!("[ANV-CUTS] f={} u={u} dropped after {} attempts over {} frames, waited for {}: the builder moved on", g.frame, self.pick_tries.get(), g.frame - self.pick_frame.get(), g.waited()));
            // it never ended: no answer to "nothing changed since"
            self.weighed_on.remove(&u);
        }
        self.pick_cut = None;
        self.pick_jobs = None;
        self.plan_seen.borrow_mut().1.clear();
        self.plan_paths.borrow_mut().clear();
        self.plan_reach.borrow_mut().clear();
        *self.pick_order.borrow_mut() = None;
    }

    /// The world read for the pick about to begin: the wrecks its builder can walk to within the horizon, the circle
    /// `reclaim_best` weighs. Not for a pick going on (it has them). One that takes its share of the split needs them too:
    /// it searches the order of that share (left out, 1,396 of 1,450 stops for a wreck list were its, v1a80 replayed)
    pub(crate) fn read_wrecks(&self, g: &mut Game) {
        let Some(&(bid, queued)) = self.pick_queue.front() else { return };
        if self.pick_cut == Some((bid, queued)) {
            return;
        }
        let Some(o) = self.world.own.get(&bid) else { return };
        let Some(b) = self.def(o.def).filter(|b| b.can_reclaim && b.reclaim_speed > 0.0 && b.speed > 0.0) else { return };
        let r = b.speed * self.horizon(g);
        let (w, h) = g.map_size();
        let whole = [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)].iter().all(|&(x, z)| o.pos.d2(&Vec3::new(x, 0.0, z)) <= r);
        g.fresh_pick();
        g.read_wrecks(o.pos, r, whole);
        self.wrecks_for.set(Some((bid, queued)));
    }

    /// The next queued idle builder weighs its jobs and takes the best (`builders` queues them at the slow update). One
    /// given a job since it was queued, or gone, or taken into the army or a fight, is passed over
    /// In the round's first half it only hands up what it was priced (`Brain::offers`); command splits the work over all of
    /// them (`split`) and each then searches the order of its own share
    pub fn pick_next(&mut self, g: &mut Game) {
        loop {
            let Some((bid, queued)) = self.pick_queue.pop_front() else {
                // everyone in this half is done: the next half, or the round is whole
                if self.next_phase(g) {
                    continue;
                }
                return;
            };
            // (one lost or given away left `world.own` at its event)
            // - and one command handed to another part since it was queued (safety, a rescue, a lab to eat) is that part's,
            // not the economy's: a pick cut short and carried on past the handing over ordered it all the same, the
            // commander #1000 given safety between f=53431 and the pick's second attempt at 53434 and ordered by the job
            // (sim seed_od20_1, the insub stop at 29:41)
            let ok = !self.army.has(bid)
                && self.commander(bid) == "job"
                && !self.engaged.contains_key(&bid)
                && self
                    .world
                    .own
                    .get(&bid)
                    .is_some_and(|o| o.job_frame == queued);
            if !ok {
                if self.pick_cut == Some((bid, queued)) {
                    self.drop_cut(g);
                }
                self.offers.remove(&bid);
                continue;
            }
            // its share of the split, in place of a pricing of its own. What another builder of the round was given since is
            // in the economy now: a job whose energy it left unpaid is no longer the share's, and a share left with
            // nothing is priced again (`again`)
            if !self.gathering && self.pick_cut != Some((bid, queued)) {
                if let Some(of) = self.offers.remove(&bid) {
                    if !self.take_share(g, bid, of) {
                        self.again.push(bid);
                        continue;
                    }
                }
            }
            // where it stands, as the world read it when the event queued it (`World::refresh` reads a builder with no job
            // at each read). A pick cut short goes on
            // from where it stood when it began, as from that frame's clock (`pick_clock`): moved each frame, every path
            // and travel it had found was looked for again, and a moving builder's pick never ended (rs266 replayed:
            // no pick in 8 minutes the live game picked in)
            let (pos, hp) = if self.pick_cut == Some((bid, queued)) {
                self.pick_at
            } else {
                self.world.own.get(&bid).map_or((Vec3::default(), 0.0), |o| (o.pos, o.hp))
            };
            self.pick_at = (pos, hp);
            if let Some(o) = self.world.own.get_mut(&bid) {
                if o.pos != pos || o.hp != hp {
                    o.pos = pos;
                    o.hp = hp;
                    self.world.own_gen += 1;
                }
            }
            // the look a pick takes is spread over the update's frames: each frame fills at most its share of the cache
            // misses the last update filled (counted, never timed, so the same game picks the same on any machine), and
            // a pick cut short goes again next frame, its finds kept for the update. All at once, the first pick of each
            // update did the whole update's looking in one frame and the 14 after it nothing (rs266 replayed to 40:00:
            // `options` 45 ms on one frame; owner, 2026-12-02: "barb clicks a hundread times a seconds and still doesnt
            // freeze"). Each kind of look has its own share: a plan played in the economy costs as much as hundreds
            // of cache misses, and counted as one, the misses before it grew the share past every plan (rs266
            // replayed: 386 plans on one frame). Once this update has filled more of a kind than the whole last one
            // (the first update has none before it), the last says nothing of what is left: each frame then fills as
            // many as the update's frames before it together, which leaves one frame about half of it at most. A pick
            // not done when its update ends goes on into the next, which spreads it by what this one filled
            let left = (SLOW - 1 - g.frame.rem_euclid(SLOW)) as i64;
            self.may_miss_period();
            for k in 0..KINDS {
                let (now, last) = (self.budget.miss_now[k].get(), self.budget.miss_last[k].get());
                // past the whole last update's count, the last says nothing of what is left: the frame's ceiling
                // alone bounds it (`frame_left`)
                // a kind the last update took none of says nothing either: its share read 0, and a walk of a kind never
                // taken was cut every frame, so never taken (vfy274)
                let share = if now >= last { i64::MAX } else { (last + left) / (left + 1) };
                self.budget.miss_left[k].set(share.max(1));
            }
            self.budget.miss_over.set(false);
            let retry = self.pick_cut == Some((bid, queued));
            if !retry {
                // the news a fresh pick reads: held through a pick cut short, as its update is (`memo_period`)
                self.read_news(g, false);
                self.pick_period.set(self.period());
                self.pick_frame.set(g.frame);
                self.pick_tries.set(0);
            }
            self.budget.pick_floor.set(if retry { self.budget.pick_redone.get() + self.budget.pick_cut_ms.get() } else { 0.0 });
            self.budget.pick_spent.set(0.0);
            self.budget.pick_redone.set(0.0);
            let ever0: [i64; KINDS] = std::array::from_fn(|k| self.budget.looks_ever[k].get());
            let jobs0 = self.frame_tape.then(|| self.job_ms.borrow().iter().map(|(k, v)| (*k, v.1)).collect::<Vec<_>>());
            // the wrecks read for this one just before stand (`read_wrecks`); any other builder's are not its own
            if !retry && self.wrecks_for.get() != Some((bid, queued)) {
                g.fresh_pick();
            }
            // a fact the world read lacks cuts the pick from here on, and is read before it goes on (`answer_wants`)
            g.ask_for(Some((self.budget.miss_over.clone(), self.pick_frame.get())));
            self.weigh_builder(g, bid);
            g.ask_for(None);
            self.pick_tries.set(self.pick_tries.get() + 1);
            if let Some(j0) = jobs0 {
                // the frame tape: each attempt of a pick, what it took and where (`ANV_FRAMES`, perf_check --cost)
                let j0: std::collections::BTreeMap<&str, u64> = j0.into_iter().map(|(k, n)| (k, n as u64)).collect();
                let mut moved: Vec<(u64, &str)> = self
                    .job_ms
                    .borrow()
                    .iter()
                    .filter(|(k, _)| k.contains("miss") || **k == "path" || k.starts_with("plans.eval") || **k == "lab.cv")
                    .map(|(k, v)| ((v.1 as u64).saturating_sub(j0.get(k).copied().unwrap_or(0)), *k))
                    .filter(|x| x.0 > 0)
                    .collect();
                moved.sort_unstable_by(|a, b| b.cmp(a));
                eprintln!(
                    "[ANV-ATTEMPT] f={} bid={bid} retry={} cut={} spent={:.1} floor={:.1} looks={:?} kept=p{}:held{}/{}:facts{}/{}:raid{}/{} {}",
                    g.frame,
                    self.pick_cut == Some((bid, queued)),
                    self.budget.cut(),
                    self.budget.pick_spent.get(),
                    self.budget.pick_floor.get(),
                    std::array::from_fn::<i64, KINDS, _>(|k| self.budget.looks_ever[k].get() - ever0[k]),
                    self.memo_period(),
                    self.held_cache.stamp(),
                    self.held_cache.len(),
                    self.mex_facts.stamp(),
                    self.mex_facts.len(),
                    self.raid_first_cache.stamp(),
                    self.raid_first_cache.len(),
                    moved.iter().take(6).map(|(n, k)| format!("{k}={n}")).collect::<Vec<_>>().join(" ")
                );
            }
            for left in &self.budget.miss_left {
                left.set(i64::MAX);
            }
            if self.budget.miss_over.replace(false) {
                self.pick_queue.push_front((bid, queued));
                self.pick_cut = Some((bid, queued));
            } else {
                // a pick spread over frames says how many and how long (a pick that never ends shows as none here, and
                // as the builder idle in `[ANV-CHECK]`)
                if self.pick_tries.get() > 1 {
                    g.log(&format!("[ANV-CUTS] f={} u={bid} ended after {} attempts over {} frames, waited for {}", g.frame, self.pick_tries.get(), g.frame - self.pick_frame.get(), g.waited()));
                }
                // a pick that leaves its builder with no work says how it ended: the idle stops came after picks that
                // logged nothing of their end (sims seed_od21_1..3: `walk stopped`, then a second attempt and the
                // builder idle 3-4 s later)
                // - the held order and the gathering half told with it: an order still in command's hand (a stop) and
                // an offer handed up hid the end, so #1595 ended its second attempt with nothing said (sim seed_od22_1
                // f=20118, idle till f=20211)
                let none = self.world.own.get(&bid).is_some_and(|o| o.job == Job::None) && g.unit_order_count(bid) == 0;
                if none {
                    g.log(&format!(
                        "[ANV-NOWORK] f={} u={bid} pick ended `{}` with no work held={} gathering={}",
                        g.frame,
                        self.last_end.replace(""),
                        g.order_held(bid),
                        self.gathering
                    ));
                }
                self.pick_cut = None;
                self.pick_jobs = None;
                self.plan_seen.borrow_mut().1.clear();
                self.plan_paths.borrow_mut().clear();
                self.plan_reach.borrow_mut().clear();
                *self.pick_order.borrow_mut() = None;
                self.booked |= !self.gathering;
                // the last of this half: the next is queued now, so the round stays open between them (`econ_open`)
                if self.pick_queue.is_empty() {
                    self.next_phase(g);
                }
            }
            return;
        }
    }

    /// Weighs builder `bid`. One still on its walk to a site is asked one thing, as the news is a new foe in reach
    /// (`new_threat`): does that site still pay with the foe in its risk? It does: it walks on, no order sent. Only a
    /// site the foe makes worthless is weighed against the rest. Its claim and spend are let go for the weighing, as for
    /// a builder with no job; nothing found or the pick cut short, it walks on. Weighed against every job each time, the
    /// economy of the moment turned it round instead of the foe: #2253 left an extractor `v=615` for a Construction
    /// Turret on 626 energy thrown away, and that 10 s later for another extractor (sim idle34 f=16323-16953, the
    /// unfinished stop at 9:25). Before that its own claim closed its spot to it and the plan went on to the
    /// job after, so each new foe sent it elsewhere for certain: the Construction Bot #1120 left an extractor `v=2199`
    /// half way for a Solar `v=-52` 2,000 off at home, came back, and began nothing in 45 s (sim idle33 f=16502-17859,
    /// the unfinished stop at 9:55). One whose frame is already up is asked the same of the frame (`builds_on`)
    fn weigh_builder(&mut self, g: &mut Game, bid: i32) {
        let walk = self.world.own.get(&bid).and_then(|o| match o.job {
            Job::Build { def, pos } if g.unit_order_count(bid) > 0 || self.in_flight(bid) => {
                let foot = self.def(def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
                let up = self.world.own.values().any(|q| q.def == def && !q.done && q.pos.d2(&pos) <= foot);
                (!up).then_some((def, pos, o.job_frame, o.spend))
            }
            _ => None,
        });
        let Some((def, pos, frame, spend)) = walk else {
            if !self.builds_on(g, bid) {
                self.weigh_free(g, bid, None);
            }
            return;
        };
        let claim: Vec<_> = self.claims.iter().filter(|c| c.2 == bid).cloned().collect();
        self.claims.retain(|c| c.2 != bid);
        if let Some(o) = self.world.own.get_mut(&bid) {
            o.job = Job::None;
            o.spend = 0.0;
        }
        // the frame's economy was read with this job in it
        *self.eco_at.borrow_mut() = None;
        self.walk_off.set(false);
        self.weigh_free(g, bid, Some((def, pos)));
        // the walked site weighed off and nothing else taken: the walk is stopped and the claim let go. Given back, the
        // commander walked on to `armmex@2400,2880` read `no job of it now ... [frame killed there]` twice, through the
        // Pillagers that killed it there 25 s later (sim seed_od1_4 f=25876-26427, the game lost at 14:41)
        let mut off = self.walk_off.replace(false) && !self.budget.cut();
        // - but in the round's first half "nothing taken" is only "handed up" (`offers`): where the one job it was handed up
        // with is this very site (`decided` found it the least loss), the answer is to walk on. Stopped first, it was sent
        // there again by the split a moment later: 21 of the 24 walks stopped and given the same site within 2 s, in 11
        // games (#3506 `corsolar@648,3464`, sim cor_n19w_1 f=33346-33362)
        let foot = self.def(def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
        let offered = |of: &crate::brain::command::Offer| of.jobs.iter().map(|j| (j.def, j.pos)).collect::<Vec<_>>();
        if off && self.offers.get(&bid).is_some_and(|of| only_its_walk(&offered(of), (def, pos), foot)) {
            self.offers.remove(&bid);
            off = false;
            g.log(&format!("[ANV-WALK] f={} u={bid} walks on: its site is the one job it has", g.frame));
        }
        if off && self.world.own.get(&bid).is_some_and(|o| o.job == Job::None) {
            self.stop_unit(g, bid, "job");
            self.walk_best.remove(&bid);
            g.log(&format!("[ANV-WALK] f={} u={bid} walk stopped: its site is no job now and nothing else was taken", g.frame));
        } else if self.world.own.get(&bid).is_some_and(|o| o.job == Job::None) {
            // decided now unless the pick was cut: a cut one goes on under the frame it was queued by (`pick_next`)
            let frame = if self.budget.cut() { frame } else { g.frame };
            if let Some(o) = self.world.own.get_mut(&bid) {
                o.job = Job::Build { def, pos };
                o.spend = spend;
                o.job_frame = frame;
            }
            self.claims.extend(claim);
            self.found_nothing.remove(&bid);
        }
        *self.eco_at.borrow_mut() = None;
    }

    /// Whether a foe seen since builder `bid` was given its job undoes that job: what the foes known now add to the share
    /// they took when it was ordered (`Own::worth`) comes to all it was worth, with what is `paid` into its frame. The
    /// foe is what is new, so the foe alone is weighed: the job was decided on the economy as it was, and what the
    /// economy wants next is the next job's question. Priced again whole, a Construction Bot's Solars read `v=-783` and
    /// `v=-732` at `frame_risk=0 up_risk=1 b_risk=0` because the energy shortage they were ordered for had ended, and it
    /// turned round four times in 44 s with nothing built (sim idle48 #1603 f=26177-27496, the unfinished stop at 15:16)
    /// - but the foe and the job are set at one price: what the job yields with no foe now (`value + risk`, priced as the
    /// economy stands now) is what the foe can take, and only where that is nothing, the economy alone having made it a
    /// loss, is the foe set against the worth it was ordered at. Set against that worth at the pick's price, an extractor
    /// ordered at `pM=53.70 v=40505` read the Incisor that would kill its frame (`kept=0/399 risk=7294`, all it now
    /// yields at `pM` about 7) as taking a sixth of it: the Construction Vehicle #1140 walked on, the frame was killed
    /// there, and three more orders followed in 44 s (sim gate f=32101-33120, the unfinished stop at 18:24)
    fn foe_undoes(&self, bid: i32, value: f32, risk: f32, paid: f32) -> bool {
        self.world.own.get(&bid).is_none_or(|o| {
            let added = risk - o.worth.1;
            let yields = value + risk;
            added > 0.0 && if yields > 0.0 { risk >= yields + paid } else { added >= o.worth.0 + paid }
        })
    }

    /// Whether builder `bid`, weighed for a new foe with its frame already up, builds it on: the frame priced on its own
    /// ground (`frame_up`) with that foe in its risk, and the share of it already paid for, come to more than nothing. No
    /// order is sent then. Weighed as if nothing were built, the Construction Bot #1834 was sent its own Solar
    /// again after 10 s and left it 10 s later, most of it up, for a Light Laser Tower 79 s off, then for an Exploiter:
    /// four orders in 32 s, none built, and never hit (sim idle39 f=14868-15813, the unfinished stop at 8:47)
    fn builds_on(&mut self, g: &mut Game, bid: i32) -> bool {
        let Some(Job::Build { def, pos }) = self.world.own.get(&bid).map(|o| o.job.clone()) else {
            return false;
        };
        let alive = g.unit_order_count(bid) > 0 || self.in_flight(bid);
        // a full pick under way goes on, and one that found the frame worth nothing is not asked it again
        let began = self.world.own.get(&bid).map_or(0, |o| o.job_frame);
        let asked = self.pick_cut.is_some_and(|c| c.0 == bid) && self.frame_no == Some((bid, began));
        if !alive || asked || self.pick_jobs.as_ref().is_some_and(|p| p.0 == bid) {
            return false;
        }
        let Some(d) = self.def(def) else { return false };
        let foot = (d.xsize.max(d.zsize) * 8) as f32;
        let part = self
            .world
            .own
            .values()
            .filter(|q| q.def == def && !q.done && q.pos.d2(&pos) <= foot)
            .map(|q| (q.progress.clamp(0.0, 1.0), q.pos))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((part, stands)) = part else { return false };
        let eco = self.eco(g);
        // (a tower and a lab price what is left of their own frame: jobs/tower.rs, jobs/lab.rs)
        let paid = if d.factory || d.is_armed() { 0.0 } else { eco.cost(d) * part };
        self.frame_up.set(Some((def, stands, true)));
        self.foe_asked.set(true);
        let beside = self
            .jobs_of(g, &eco, bid, Some(&[def]))
            .into_iter()
            .filter(|j| j.def == def && j.pos.d2(&stands) <= foot)
            .map(|j| (j.value, j.risk))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        self.frame_up.set(None);
        self.foe_asked.set(false);
        // cut short: asked again next frame, the builder at work meanwhile
        if self.budget.cut() {
            return true;
        }
        // not priced at all, the foe took nothing off it: no raid comes to the tower's place, or the store could not begin
        // one more of its kind now, which is the next job's question and not this frame's. Read as worth nothing, 84 frames
        // were left half built in 64 games (35 Construction Turrets, 26 Sentries, 12 extractors, 11 Beamers; sims cal14_-
        // cal17_), and #1350 left a Sentry, a turret and an extractor one after the other (sim cal17_4 f=18991-19786, the
        // unfinished stop at 10:59; cal17_11 #2155 11:18 the same)
        let on = beside.is_none_or(|(v, risk)| v + paid > 0.0 || !self.foe_undoes(bid, v, risk, paid));
        g.log(&format!(
            "[ANV-WALK] f={} u={bid} {}@{:.0},{:.0} its frame up under a new foe: worth={} paid={paid:.0} {}",
            g.frame,
            self.def(def).map_or("?", |d| d.name.as_str()),
            pos.x,
            pos.z,
            beside.map_or("-".to_string(), |(v, r)| format!("{v:.0} risk={r:.0}")),
            if on { "builds on" } else { "weighed afresh" }
        ));
        if on {
            if let Some(o) = self.world.own.get_mut(&bid) {
                o.job_frame = g.frame;
            }
            self.search_end(bid, "builds on");
        } else {
            self.frame_no = Some((bid, began));
            // the jobs planned after it were priced without this foe too: the plan goes with the frame. Followed on, a
            // Construction Aircraft #2478 left an extractor worth -202 under a foe for the plan's Solar 90 away, priced
            // 28 s before, and lost it to the same foe 61 frames later (sim idle46 f=21256-21319, the unfinished stop
            // at 12:16)
            self.drop_plan(g, bid, "a foe made the frame it was building a loss");
        }
        on
    }

    /// The weighing itself: a build order the engine dropped is cleared with its claim, the kept plan is followed while
    /// it holds (`follow_plan`), and a waiting builder is weighed again only when something its pick reads changed
    /// (`PickKey`); else a full job search. `walk`: the site it is walking to, weighed with the rest (`weigh_builder`)
    fn weigh_free(&mut self, g: &mut Game, bid: i32, walk: Option<(i32, Vec3)>) {
        let _pw = super::ProfOnDrop(8, std::time::Instant::now());
        // weighed now: found nothing again only if `help` finds nothing either
        let found_none = self.found_nothing.remove(&bid).is_some();
        // a dropped build order is no job: its spend must not price the builder's next pick (rs043: an order given
        // as a building finished was dropped by the engine every time, and its 8.4 metal/s still counted raised pM
        // from 1.00 to 7.48 at the re-pick 15 frames later, which turned every Solar and lab pick into an extractor)
        // and its claim goes with it: kept, the spot was hidden from the very builder that dropped it, which then
        // took the next spot over and over (rs079: the commander's extractor orders at (1176,3336), (1256,3704),
        // (1992,3288) gone 15 frames after each, one more spot each time; one extractor until 2:12)
        let mut dropped = None;
        let in_flight = self.in_flight(bid);
        if let Some(o) = self.world.own.get_mut(&bid) {
            if let Job::Build { def, pos } = o.job {
                if g.unit_order_count(bid) == 0 && !in_flight {
                    dropped = Some((def, pos, g.frame - o.job_frame, o.pos));
                    o.job = Job::None;
                    o.spend = 0.0;
                }
            }
        }
        if let Some((def, pos, age, at)) = dropped {
            self.claims.retain(|c| c.2 != bid);
            // the job the plan rested on failed: the plan goes with it
            self.drop_plan(g, bid, "its order was dropped");
            // was it built? a building of ours of that def standing there now means the order ended in it
            let built = self.world.own.values().any(|q| {
                q.def == def
                    && q.pos.d2(&pos)
                        < self
                            .def(def)
                            .map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32)
            });
            if !built {
                g.log(&format!(
                    "[ANV-DROP] f={} u={bid} {} at ({:.0},{:.0}) after {age} frames, builder at ({:.0},{:.0}) can_build={}",
                    g.frame,
                    self.def(def).map_or("?", |d| d.name.as_str()),
                    pos.x,
                    pos.z,
                    at.x,
                    at.z,
                    g.can_build_at(def, pos, self.facing_for(def, pos))
                ));
            }
        }
        // a builder with orders but no job of ours is helping (a guard never ends): it takes a job as soon as one
        // pays, and keeps helping otherwise
        let helping = self
            .world
            .own
            .get(&bid)
            .is_some_and(|o| matches!(o.job, Job::Assist(_) | Job::Repair(_)))
            || walk.is_some()
            // (an order still in command's hand is what the round gives it now, not what the engine's queue still holds:
            // a walk weighed off and stopped, its stop not sent, read the stopped walk as a help, see `walk_off` below)
            || g.unit_order_count(bid) > 0 && !g.order_held(bid);
        // one set to guard a building under fire (`repair_pick`) helps no longer once that building is whole and no foe we
        // see can fire on it: its order never ends by itself, so it is free for the next repair here
        let mut helping = helping
            && !self.world.own.get(&bid).is_some_and(|o| match o.job {
                Job::Repair(h) => {
                    !self.hurt.contains(&h) && self.world.own.get(&h).is_some_and(|q| self.foe_reach(g, q.pos) > 0.0)
                }
                _ => false,
            });
        // the kept plan first, while nothing it rests on changed; a pick cut short is a full pick under way
        let fresh = self.pick_jobs.as_ref().is_none_or(|p| p.0 != bid);
        // the site it walks to, priced alone with the foes known now: worth something still, it walks on (`weigh_builder`)
        if let Some((def, pos)) = walk.filter(|_| fresh) {
            let eco = self.eco(g);
            // the same errand: an extractor's or a geothermal's is its spot, within its footprint; any other building
            // does the same from anywhere its builder reaches without another walk. Held to the footprint, a Radar
            // Tower's best place moved 48 at each new foe, read `no job of it now` and was ordered afresh, to
            // (4928,3392), (4880,3392) and back, four orders in 58 s and none built (sim idle38 #1904 f=14028-15760,
            // the unfinished stop at 8:45)
            let reach = self.world.own.get(&bid).and_then(|o| self.def(o.def)).map_or(0.0, |b| b.build_distance);
            let same = self.def(def).map_or(0.0, |d| {
                let foot = (d.xsize.max(d.zsize) * 8) as f32;
                if d.is_mex() || d.need_geo { foot } else { foot.max(reach) }
            });
            // - and priced there, not at the kind's best place now: another Solar site read better 11 s on, the one walked
            // to read `no job of it now`, and the Construction Bot #1980 turned to a third and a fourth (sim idle41
            // f=17942-18768, the unfinished stop at 10:25). An extractor is priced at its own spot too (`job_mex`, `walked`),
            // and a tower at its own place (`job_tower`, `asked`); a geothermal and a lab weigh their places themselves
            if self.def(def).is_some_and(|d| !d.need_geo && !d.factory) {
                self.frame_up.set(Some((def, pos, false)));
            }
            self.foe_asked.set(true);
            let mine = self.jobs_of(g, &eco, bid, Some(&[def])).into_iter().find(|j| j.def == def && j.pos.d2(&pos) <= same && !self.is_late(bid, def));
            self.frame_up.set(None);
            self.foe_asked.set(false);
            if self.budget.cut() {
                return;
            }
            let on = mine.as_ref().is_some_and(|j| j.value > 0.0 || !self.foe_undoes(bid, j.value, j.risk, 0.0));
            g.log(&format!(
                "[ANV-WALK] f={} u={bid} {}@{:.0},{:.0} under a new foe: {}",
                g.frame,
                self.def(def).map_or("?", |d| d.name.as_str()),
                pos.x,
                pos.z,
                mine.as_ref().map_or_else(|| format!("no job of it now, weighed afresh{} {}", self.kind_why.borrow().get(&def).map_or("", |w| w.as_str()), self.walk_why(g, def, pos)), |j| format!(
                    "v={:.0} risk={:.0}{} {}",
                    j.value,
                    j.risk,
                    if on { " walks on" } else { " weighed afresh" },
                    j.note
                ))
            ));
            if on {
                self.search_end(bid, "walks on");
                return;
            }
            self.walk_off.set(true);
            // weighed off its walk, it helps nothing: it is weighed as a free builder, every help and wreck with the jobs.
            // Read as helping (the walk its only order), it ended `helping` with nothing taken, was stopped, and stood till
            // other news: the Construction Bots #1672, #2078, #1938 and #3968 idle 3-6 s after `walk stopped: ... nothing
            // else was taken` (sims seed_od20_1..3, the idle stops at 11:30, 20:51, 14:13), #1973 in the gate's (od19 f=23371)
            helping = false;
        }
        // a builder weighed off a help has ended the help it was given over a job (`help_end`): within one round the job
        // is issued before the help is given (`help_given`), so it is let go here, where the weighing begins, and nowhere
        // later
        if fresh && !self.world.own.get(&bid).is_some_and(|o| matches!(o.job, Job::Assist(_))) {
            self.help_end.remove(&bid);
        }
        let tf = std::time::Instant::now();
        // (the plan holds what comes after the walk, never the site walked to: no answer to a foe on the way)
        let followed = fresh && walk.is_none() && self.follow_plan(g, bid);
        super::prof(6, tf);
        // the plan met ground not read yet: followed again, as it stands, when the world read has it
        if self.budget.cut() {
            if found_none {
                self.found_nothing.insert(bid, g.frame);
            }
            return;
        }
        if followed {
            return;
        }
        // a builder waiting (helping, or whose last weighing found nothing) is weighed again when something its pick reads
        // changed since (`PickKey`), as a player looks at a helper again when the game gives a reason: weighed at every
        // slow update, the commander assisting at 22:00 weighed every wreck in reach 120 times a minute, each answer the
        // one it had (gate14 replayed, `Feature_getReclaimLeft@reclaim.weigh` 10,231 of 10,231 asked again)
        let mut pre_eco = None;
        let waits = self
            .world
            .own
            .get(&bid)
            .is_some_and(|o| matches!(o.job, Job::Assist(_) | Job::Repair(_)) || matches!(o.job, Job::None | Job::Reclaim(_)) && found_none);
        if fresh && waits {
            let eco = self.eco(g);
            let key = self.pick_key(g, &eco);
            // a claim taken since only takes a site from a waiting builder: it is weighed again when one it saw was let
            // go. A helper too: weighed with no job worth taking, it keeps helping whom it helps (the "helping" end of the
            // pick), so a new job of another's can't move it (gate14 replayed: 107 of 438 weighings again were a claim
            // alone, one of 300 more)
            // one that found no job at all waits for something that could give it one: our buildings, wrecks, claims or the
            // economy. An enemy seen or lost only makes jobs riskier, and in a fight at our base it changes every update:
            // read too, the builders with nothing were weighed again at every turn, each pick walking every open spot for
            // each extractor kind (v1a26 40:00-41:00: 138 of 221 searches found nothing, `mex.walk` 21,139 and `route_fire`
            // 22,962 a minute against `CALLS_MAX`; 61 logged `weighed again: wrecks+base+enemies`)
            // (a reclaimer whose queue ran out is jobless too: its last weighing found nothing, see `waits`)
            let jobless = self.world.own.get(&bid).is_some_and(|o| matches!(o.job, Job::None | Job::Reclaim(_)));
            let same = self.weighed_on.get(&bid).is_some_and(|(was, saw, _)| {
                (was.0, was.1, was.4) == (key.0, key.1, key.4)
                    && (jobless || was.2 == key.2)
                    && (was.3 == key.3 || saw.iter().all(|c| self.claims.contains(c)))
            });
            if same {
                if let Some(o) = self.world.own.get_mut(&bid) {
                    if matches!(o.job, Job::Assist(_) | Job::Repair(_)) {
                        o.job_frame = g.frame;
                    }
                }
                if found_none {
                    self.found_nothing.insert(bid, g.frame);
                }
                self.search_end(bid, "unchanged");
                return;
            }
            // what moved since the last weighing, logged: the count of re-weighings by reason is the feedback on the key
            if let Some((was, ..)) = self.weighed_on.get(&bid) {
                let parts = [
                    (was.0 != key.0, "wrecks"),
                    (was.1 != key.1, "base"),
                    (was.2 != key.2, "enemies"),
                    (was.3 != key.3, "claims"),
                    (was.4 != key.4, "economy"),
                ];
                let why: Vec<&str> = parts.iter().filter(|x| x.0).map(|x| x.1).collect();
                g.log(&format!("[ANV-PLAN] f={} u={bid} weighed again: {}", g.frame, why.join("+")));
            }
            self.weighed_on.insert(bid, (key, self.claims.clone(), g.frame));
            pre_eco = Some(eco);
        } else if fresh {
            // (a pick that goes on keeps what its first attempt read: let go here, a helper whose pick took two frames was
            // weighed again at every pass, nothing changed)
            self.weighed_on.remove(&bid);
        }
        self.plans.remove(&bid);
        self.reclaim_queue.remove(&bid);
        self.raising.remove(&bid);
        let own = &self.world.own;
        self.reclaim_queue.retain(|u, _| own.contains_key(u));
        self.raising.retain(|u, _| own.contains_key(u));
        self.leave_to.retain(|u, _| own.contains_key(u));
        self.left_foes.retain(|u, _| own.contains_key(u));
        // a pick cut short goes on with the jobs it drew (`pick_jobs`): drawn again, their sites moved and none of the
        // plans it had played was met again (rs266 replayed: the first search done only at f=59, 364 plans on that frame)
        let (eco, mut jobs) = match self.pick_jobs.take().filter(|p| p.0 == bid) {
            // - less an extractor whose spot took a frame of ours of another kind since it was drawn: the engine builds
            // nothing over a frame, so the order is never held. Construction Vehicle #1938 left its Metal Extractor at
            // (2848,2864) at f=17957 as the frame went up (f=17962) and was sent a Twilight on the same spot from the
            // jobs drawn before it at f=17967, resent twice, never held (sim hp0, the unfinished stop at 10:07)
            Some((_, eco, mut jobs)) => {
                let frames: Vec<(i32, Vec3)> = self
                    .world
                    .own
                    .values()
                    .filter(|o| !o.done && self.def(o.def).is_some_and(|d| d.is_mex()))
                    .map(|o| (o.def, o.pos))
                    .collect();
                let r = g.extractor_radius();
                jobs.retain(|j| {
                    !self.def(j.def).is_some_and(|d| d.is_mex())
                        || !frames.iter().any(|f| f.0 != j.def && f.1.d2(&j.pos) < r)
                });
                (eco, jobs)
            }
            None => {
                // what the tape holds so far written out first: a search that never returns leaves the questions it began from
                crate::tape::flush(g.id);
                // timed as parts: untimed, a 55 ms frame showed ~20 ms in its named jobs and nothing for the rest (vfy280
                // replayed, f=69)
                *self.searches.borrow_mut().entry(bid).or_insert(0) += 1;
                let t = TimeOnDrop::new(self, "eco");
                let eco = pre_eco.take().unwrap_or_else(|| self.eco(g));
                drop(t);
                // what this weighing reads, kept for the look after it: a builder that had a job and goes to help from here
                // left no record, so its next look had nothing to compare with and searched every job again (752 of 1,660
                // picks within 10 s of the last, sims n8_0-3)
                if !self.weighed_on.contains_key(&bid) {
                    let key = self.pick_key(g, &eco);
                    self.weighed_on.insert(bid, (key, self.claims.clone(), g.frame));
                }
                let t = TimeOnDrop::new(self, "jobs");
                let tj = std::time::Instant::now();
                let jobs = self.jobs(g, &eco, bid);
                super::prof(7, tj);
                drop(t);
                if self.budget.cut() {
                    self.search_end(bid, "cut.jobs");
                    // the weighing did not end: it is no answer to "nothing changed since" (`weighed_on`), and a builder
                    // that had found nothing still has
                    self.weighed_on.remove(&bid);
                    if found_none {
                        self.found_nothing.insert(bid, g.frame);
                    }
                    return;
                }
                (eco, jobs)
            }
        };
        // the round's first half: what it was priced is handed up, and command decides who does what (`split`)
        if self.gathering {
            self.offers.insert(bid, crate::brain::command::Offer {
                jobs,
                decided: self.decided_now.get(),
                carried: self.carried_now.get(),
                answering: self.answering_e.get(),
            });
            self.search_end(bid, "offered");
            return;
        }
        self.pick_jobs = Some((bid, eco.clone(), jobs.clone()));
        jobs.retain(|j| {
            !super::place_refused(&self.refused.borrow(), j.def, &j.pos)
        });
        self.drop_late(bid, g, &mut jobs);
        jobs.sort_by(|a, b| {
            (b.value / b.busy.max(f32::EPSILON)).total_cmp(&(a.value / a.busy.max(f32::EPSILON)))
        });
        // the ratio rule (value per second of the builder's time) orders jobs that all start where the builder stands;
        // a job far off also leaves it there, and the next job waits the walk back. Of two jobs, A goes first when the
        // other waits less value that way: vB x (A's time + walk A->B - B's own walk) against vA x (B's time + walk B->A
        // - A's own walk) (rs133: the commander walked 46 s to the corner extractor `v=10972` before the middle one 18 s
        // off `v=4327`, a near tie by ratio; the lab went up at the corner, the middle extractor at 2:55, the first Tidal
        // at 2:39. The winner from the same start, 1415ee6a team 0: middle extractor 0:14, Tidal 0:46, lab 0:54 by the
        // pond, the corner extractor by a Construction Bot at 2:31)
        let mut new_plan = None;
        // the job the last plan put next, put back by an attempt that stops before its end (`stop!`): the search below takes
        // it and writes the next one, and the attempt after it would begin from that one
        let was_next = self.plan_next.get(&bid).cloned();
        // an attempt that met something not read yet, or ran out of its share, ends before it gives an order or writes the
        // builder down as busy, and goes on next frame. Gone on with, "not read yet" stood for "no wreck", and a commander
        // with nothing to do was written down as helping on it (v1a42 replayed, f=2014: no order, the pick let go)
        macro_rules! stop {
            ($how:expr) => {
                if self.budget.cut() {
                    match was_next {
                        Some(x) => {
                            self.plan_next.insert(bid, x);
                        }
                        None => {
                            self.plan_next.remove(&bid);
                        }
                    }
                    self.search_end(bid, $how);
                    return;
                }
            };
        }
        let mut new_path: Option<std::rc::Rc<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>> = None;
        // a builder at a lab whose help there is worth more than every job on offer, each over that job's own seconds,
        // stays whichever job would lead: the order among the jobs answers nothing, and is not searched. Searched, the
        // helper weighed again as buildings landed and enemies came played the same two jobs through the economy six
        // times in 18 s and went back to the lab each time (the gate tape in memory, f=40126-40652: `u=6075 n=2 ...
        // order convert@904,2824(v=454) > radar@5248,352(v=251)`, then `lab #1287 v=506 over the lead v=454`)
        let stays = !self.carried_now.get()
            && self.world.own.get(&bid).is_some_and(|o| matches!(o.job, Job::Assist(_)))
            && jobs.iter().any(|j| j.value > 0.0)
            && jobs
                .iter()
                .filter(|j| j.value > 0.0)
                .all(|j| self.assist_lab(g, &eco, bid, j.busy, Some(j), &jobs, false).is_some_and(|x| x.short <= 0.0 && x.over > 0.0));
        if let Some((bd, cur)) = self
            .world
            .own
            .get(&bid)
            .filter(|_| !stays)
            .and_then(|o| self.def(o.def).map(|d| (d, o.pos)))
        {
            // every job against every other: a running contest against the leader alone is not an order - the corner
            // extractor (57 s off) beat the Tidal, the Radar beside the builder beat the corner extractor, and the Radar
            // `v=157` went up first at 0:23 under the Tidal `v=4606` and the lab `v=3977`; the lab was done at 1:20
            // (rs139 f=645; the winner's at 0:54, 1415ee6a team 0). The order is the one that leaves the least value
            // waiting: each step - the walk to a job and its build - holds back every job not yet done, so the whole
            // order is costed exactly by the jobs done so far and the last one (a subset search); the first job of the
            // best order goes first. Pairwise advantages summed are not that order: they put the corner extractor first
            // again (rs141 f=0: `mex@2976,32 v=10972 t=46` over the middle one `v=4327 t=18`; the lab went up at the
            // corner at 1:08, 0 factories at 1:00 as in rs133)
            // after one job the other goes up where the builder then stands if the ground there takes it (the engine's
            // placement): a Solar or a lab is placed anywhere, a Tidal only in water (rs137: the Solar at the start
            // `first` at f=0, its wait read as the walk back from the middle extractor; the extractor went up at 1:56,
            // the winner's at 0:14 - 1415ee6a team 0); an extractor's worth is its spot: the engine places one
            // anywhere, it extracts only there (rs138: the extractor moved beside the Solar read as no walk, and the
            // Solar went first again at 0:07)
            let next = |x: &Pick, from: Vec3| self.beside(x.def, x.pos, from);
            // one site holds one building (engine fact): of the jobs of one role placed on the same ground, or of two that
            // cannot move, only the one worth most is in the order (below). Taken all, every order put up three labs on one site and two energy buildings on one
            // spot, and the labs' draw buried what energy first does (rs148 f=0: `lab@2384,1408` x3, `energy@2536,1368`
            // x2; the plans within 3% of each other)
            let mut live: Vec<usize> = Vec::new();
            // the labs left out for another job on their ground, logged with the order: which lab kind a site holds is the
            // opening's shape, and the order line showed only the kept one (vs108 f=1: `lab@1488,3664` the Bot Lab, the
            // Vehicle Plant searched at the same site and never shown; the Comet Catcher winners' plant at 1:09-1:21)
            let mut shadowed: Vec<String> = Vec::new();
            // the labs that share a site with the one kept, (kept job, other job): the plan plays its best order with each
            // in the lab's place and keeps the better (below, `lab_as`)
            let mut alts: Vec<(usize, usize)> = Vec::new();
            for i in (0..jobs.len()).take_while(|&i| jobs[i].value > 0.0) {
                let foot = |x: &Pick| {
                    self.def(x.def)
                        .map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32)
                };
                // the one worth most, as said: the jobs come in value per second, and the first of them on the ground
                // kept it (vs108 f=1: the Bot Lab, v=18686, built sooner, held the site from the Vehicle Plant, v=19069).
                // How soon a job pays is the order search's to weigh, among the jobs the ground can hold
                // ground decides between two jobs only where they hold one role (two lab kinds, two energy kinds: one is
                // built there, the other is its alternative) or where neither can move (an extractor or a geothermal on
                // its spot). A job of another role that can go up anywhere is searched a site again when it is ordered
                // (`find_build_site` at the order), so a neighbour's ground does not take it out of the plan: a Radar
                // Tower's site 47 elmos from the only Solar's took the Solar out, the order had no energy job, the search
                // of the lab with its energy never ran and the Bot Lab went first on one Solar (v1a54 f=391: `order
                // lab@1360,2720 > ... radar@1232,2592(v=999)`, no `energy@`; energy 1,000 to 173 by 1:00, 4.3 metal a
                // second against the 3 same-map winners' 9 with 3 extractors; its in-memory twin, the radar sited at
                // 1312,2640, kept `energy@1256,2552` and built an extractor first)
                let free = |x: &Pick| self.def(x.def).is_some_and(|d| d.extracts <= 0.0 && !d.need_geo);
                match live.iter().position(|&k| {
                    (jobs[k].what == jobs[i].what || !(free(&jobs[k]) || free(&jobs[i])))
                        && jobs[k].pos.d2(&jobs[i].pos) < (foot(&jobs[k]) + foot(&jobs[i])) / 2.0
                }) {
                    None => live.push(i),
                    Some(at) => {
                        let k = live[at];
                        let (keep, out) = if jobs[i].value > jobs[k].value { (i, k) } else { (k, i) };
                        live[at] = keep;
                        if jobs[out].what == "lab" && jobs[keep].what == "lab" {
                            // a lab that lost its site to another kept its place in the chain: the kept one stands for both
                            for a in alts.iter_mut().filter(|a| a.0 == out) {
                                a.0 = keep;
                            }
                            alts.push((keep, out));
                        }
                        if jobs[out].what == "lab" {
                            shadowed.push(format!(
                                "{} v={:.0} t={:.0} under {} v={:.0} {} kept as {}",
                                self.def(jobs[out].def).map_or("?", |d| d.name.as_str()),
                                jobs[out].value,
                                jobs[out].busy,
                                self.def(jobs[keep].def).map_or("?", |d| d.name.as_str()),
                                jobs[keep].value,
                                jobs[out].note,
                                // the kept lab's terms too: the pick line lists one job a kind, so a lab that won its site
                                // with no other kind above it showed no terms at all (sim op109 f=1006: `armhp v=9460`)
                                jobs[keep].note
                            ));
                        }
                    }
                }
            }
            // in value per second again, the order the search starts from
            live.sort_unstable();
            // every live job is ordered, with no cut by time: a search cut to what fits the machine's time made the same
            // game choose differently on a loaded machine, and a client catching up chose worse (owner, 2026-12-02: "i
            // think the catch up actually ruins your entire decision tree"). The exact search over every order (2^n x
            // n^2) froze the game at 1 fps from the start and panicked at 5:43 once n passed the bit set's width
            // (owner's game, Comet Catcher Remake: `index out of bounds: the len is 16 but the index is 16`); the
            // order below is polynomial and takes every job
            let bd_own = bd.clone();
            let _order_t = TimeOnDrop::new(self, "order");
            let n = live.len();
            // a pick cut short goes on where it stopped: the walks found, the order reached and, once the search ended,
            // its answer are kept for the next attempt on the same jobs. Searched afresh each attempt, the commander's
            // first pick ran the order search 95 times in 106 attempts over 116 frames (self11 f=117, `order=59/95`)
            let okey: Vec<(i32, u32, u32)> = live
                .iter()
                .map(|&i| (jobs[i].def, jobs[i].pos.x.to_bits(), jobs[i].pos.z.to_bits()))
                .collect();
            let kept = self.pick_order.borrow_mut().take().filter(|s| s.bid == bid && s.key == okey);
            // the walks from where the builder stands are asked each attempt (kept below them, in the walk fields): one
            // the share refused is a straight line, and kept it would stand for the engine's walk
            let own: Vec<f32> = live.iter().map(|&i| self.travel_secs(g, bd, cur, jobs[i].pos)).collect();
            let (mut walk, mut to_at, mut known, mut order, rows, held) = match kept {
                // an ended search whose walks from the builder came back other this time (a refused one answered) goes
                // on from its order: the one thing that changed
                Some(s) => {
                    let held = s.held.filter(|_| s.own == own);
                    (s.walk, s.to_at, s.known, s.order, s.rows, held)
                }
                None => (
                    vec![vec![0.0f32; n]; n],
                    vec![vec![Vec3::default(); n]; n],
                    vec![vec![false; n]; n],
                    (0..n).collect::<Vec<usize>>(),
                    0,
                    None,
                ),
            };
            let keep = |walk: &Vec<Vec<f32>>, to_at: &Vec<Vec<Vec3>>, known: &Vec<Vec<bool>>,
                        order: &Vec<usize>, rows: usize, held: Option<f32>| {
                *self.pick_order.borrow_mut() = Some(PickOrder {
                    bid,
                    key: okey.clone(),
                    own: own.clone(),
                    walk: walk.clone(),
                    to_at: to_at.clone(),
                    known: known.clone(),
                    order: order.clone(),
                    rows,
                    held,
                });
            };
            // the walk from one job to the next, the next placed where the builder then stands when the ground takes it
            // where a building of a kind goes up from where the builder stands depends on the kind and the stand, not
            // on which job of that kind it is (the engine's search there, kept by kind and place in `site_keep`). Asked
            // per pair, each ask laid out every lab's door lane again from all we own, n^2 x our units a pick (vfy280
            // replayed, 0:00-1:00: 128 orders of ~130 jobs, `order=598` ms)
            //
            // and asked only where an order goes, as the walks are (below): a building placed from a stand is sought
            // within the builder's reach of it, so the walk there is none (`travel_line_secs`), the bound every such pair
            // starts at. Asked for every pair before the search, the table took one engine search per kind and stand: 105
            // in one frame (gate06 replayed, 23:00: `site=79/105 order=74/1`, a 148 ms frame). A NaN place is one not yet
            // asked (`place!`)
            // whether a job goes back to its own site after another, and that walk (`goes_back`): one answer for the search,
            // each plan's run and the plan carried out, asked once for a pair a pick
            let backs: std::cell::RefCell<crate::det::HashMap<(usize, usize), Option<f32>>> = Default::default();
            macro_rules! back {
                ($k:expr, $m:expr) => {{
                    let key = ($k, $m);
                    let had = backs.borrow().get(&key).copied();
                    had.unwrap_or_else(|| {
                        let v = self.goes_back(g, &eco, &bd_own, jobs[live[key.0]].pos, &jobs[live[key.1]]);
                        backs.borrow_mut().insert(key, v);
                        v
                    })
                }};
            }
            macro_rules! place {
                ($to_at:expr, $k:expr, $m:expr) => {{
                    if $to_at[$k][$m].x.is_nan() {
                        let from = jobs[live[$k]].pos;
                        let b = &jobs[live[$m]];
                        // - or back at its own site, where the stand would lose more of it than the walk (`goes_back`)
                        $to_at[$k][$m] = if back!($k, $m).is_some() { b.pos } else { self.beside(b.def, b.pos, from) };
                    }
                    $to_at[$k][$m]
                }};
            }
            for k in rows..n {
                let from = jobs[live[k]].pos;
                for m in (0..n).filter(|&m| m != k) {
                    let b = &jobs[live[m]];
                    if self.def(b.def).is_some_and(|d| !d.is_mex() && !d.factory) {
                        to_at[k][m] = Vec3::new(f32::NAN, 0.0, f32::NAN);
                        walk[k][m] = 0.0;
                    } else {
                        to_at[k][m] = b.pos;
                        walk[k][m] = self.travel_line_secs(bd, from, b.pos);
                    }
                }
                // the pick ran out of its share (`path_len`): it goes on next frame from the next row, and an order
                // searched on walks it has not found would be thrown away
                if self.budget.cut() {
                    keep(&walk, &to_at, &known, &order, k + 1, None);
                    self.search_end(bid, "cut.walks");
                    return;
                }
            }
            let build: Vec<f32> = (0..n)
                .map(|m| (jobs[live[m]].busy - own[m]).max(0.0))
                .collect();
            let val: Vec<f32> = (0..n).map(|m| jobs[live[m]].value).collect();
            // the value held back by an order: each step's walk and build, times the value of the jobs still waiting
            // (that step's included)
            let total: f32 = val.iter().sum();
            let held_back = |ord: &[usize], walk: &[Vec<f32>]| -> f32 {
                let mut waiting = total;
                let mut c = 0.0;
                for (step, &m) in ord.iter().enumerate() {
                    let t = if step == 0 {
                        own[m]
                    } else {
                        walk[ord[step - 1]][m]
                    } + build[m];
                    c += t * waiting;
                    waiting -= val[m];
                }
                c
            };
            // without walks the best order is by value per second of the builder's time (the exchange rule: of two
            // jobs side by side, the one with more value per second first), which is how `jobs` comes sorted; the
            // walks are then taken in by moving each job to the place in the order that holds back least, until no
            // move gains. Each move lowers the value held back and the orders are finite, so it ends
            //
            // Every place of a job is priced in one pass over the rest of the order: the steps before the place keep
            // their cost, the steps after it wait on one job more, and only the two walks at the place change. Priced
            // by building each order anew, a sweep took n^3 steps (and n^2 copies of the order): with 130 jobs the
            // search alone was 41 ms of a 111 ms frame (rs273 Glitters replayed, 24:00: `order=41/1`). A move is taken
            // only when the whole order, counted again, holds back less, so the search still ends
            // the walks are asked only where an order goes. Every pair starts at its straight line, which no path is
            // shorter than; the search runs, the walks between the jobs its order puts one after the other are asked of
            // the engine, and it runs again from there until every walk its order takes is the engine's. A move the
            // search turns down on a straight line it would turn down on the longer path too, so the order it ends on
            // can't be bettered by one move on the engine's walks either: the same order as with every pair asked. Asked
            // all, every pick walked n^2 pairs (rs275 replayed, 24:00: `path length@order` 37,491 a minute, 26,224 of
            // them asked again after a building near their course, `q:path_length@order` 8.4 s a minute)
            let mut cur = held.unwrap_or(0.0);
            while held.is_none() {
            cur = held_back(&order, &walk);
            loop {
                let mut gained = false;
                for from in 0..n {
                    let mut rest = order.clone();
                    let m = rest.remove(from);
                    let r = rest.len();
                    // the rest's own steps: each one's time and the value still waiting when it starts (m's included)
                    let mut t_rest = vec![0.0f32; r];
                    let mut w_rest = vec![0.0f32; r];
                    let mut waiting = total;
                    for s in 0..r {
                        t_rest[s] = if s == 0 {
                            own[rest[0]]
                        } else {
                            walk[rest[s - 1]][rest[s]]
                        } + build[rest[s]];
                        w_rest[s] = waiting;
                        waiting -= val[rest[s]];
                    }
                    // after[s]: the steps past s, each waiting on m too (it is now ahead of them)
                    let mut after = vec![0.0f32; r + 1];
                    for s in (0..r).rev() {
                        after[s] = after[s + 1] + t_rest[s] * (w_rest[s] - val[m]);
                    }
                    let mut before = 0.0f32;
                    let mut best_here: Option<(f32, usize)> = None;
                    for to in 0..=r {
                        if to != from {
                            let w = if to < r { w_rest[to] } else { waiting };
                            let t_m = if to == 0 { own[m] } else { walk[rest[to - 1]][m] } + build[m];
                            let next = if to < r {
                                (walk[m][rest[to]] + build[rest[to]]) * (w_rest[to] - val[m]) + after[to + 1]
                            } else {
                                0.0
                            };
                            let c = before + t_m * w + next;
                            if c < cur && best_here.is_none_or(|b| c < b.0) {
                                best_here = Some((c, to));
                            }
                        }
                        if to < r {
                            before += t_rest[to] * w_rest[to];
                        }
                    }
                    if let Some((_, to)) = best_here {
                        rest.insert(to, m);
                        let c = held_back(&rest, &walk);
                        if c < cur {
                            order = rest;
                            cur = c;
                            gained = true;
                        }
                    }
                }
                if !gained {
                    break;
                }
            }
            let need: Vec<(usize, usize)> = order
                .windows(2)
                .map(|w| (w[0], w[1]))
                .filter(|&(a, b)| !known[a][b])
                .collect();
            if need.is_empty() {
                break;
            }
            for &(a, b) in &need {
                let to = place!(to_at, a, b);
                walk[a][b] = self.travel_secs(g, bd, jobs[live[a]].pos, to);
                known[a][b] = true;
            }
            // the pick ran out of its share: it goes on next frame from this order and these walks
            if self.budget.cut() {
                keep(&walk, &to_at, &known, &order, n, None);
                self.search_end(bid, "cut.order");
                return;
            }
            }
            // kept again when it was gone on with: taken out at the attempt's start, an attempt cut later (the plans) left
            // none and the next searched afresh
            keep(&walk, &to_at, &known, &order, n, Some(cur));
            drop(_order_t);
            // The search above times each job at full supply, alone. A job's time hangs on the others: a Tidal first
            // feeds the lab after it, a lab first drains the energy every later job then waits on (rs145: the lab at
            // 1:08 on 30 energy/s made its first Construction Bot in 71 s; the winner's two Tidals then the lab, one
            // in 13 s - 1415ee6a team 0, 0:53-1:24). So each first job's best order is played forward in the economy
            // simulator, on top of every job under way, and the one that holds the least value back by the times the
            // simulator gives wins: the same measure as the search, with the times the economy allows
            // (a lab waiting for energy leads no order: `e_late`)
            let mut lead = order.iter().find(|&&k| !self.is_late(bid, jobs[live[k]].def)).or(order.first()).map_or(0, |&k| live[k]);
            // the lab kind the plan chose for the site, (step in `live`, job): set in `live` once the search is done
            let mut lab_swap: Option<(usize, usize)> = None;
            // the economy search ran to its answer: its order is the decision, the plan the last one kept is not put
            // before it (`plan_next`)
            let mut searched = false;
            // the pace of the plan that won, for `plan_pace`, when its lab turns to the army, for `plan_army`, and when
            // its lab is done as its own run forecasts it, for `plan_lab`
            let mut won_pace: Option<(f32, f32, f32, f32)> = None;
            if n > 1 {
                let _plans_t = TimeOnDrop::new(self, "plans");
                let base = self.sim_state(g, &eco);
                let h = self.horizon(g).max(f32::EPSILON);
                let mut tried = Vec::new();
                // every job is tried first, the rest in the search's best order: the search offers a first only where an
                // order through it ends best, and at f=0 it weighed the corner extractor and a Solar but never the middle
                // extractor the winner takes at 0:14 (rs146 f=0, `sim h=1598` with two candidates; 1415ee6a team 0)
                let best = order.clone();
                // where the lab goes is a choice of the plan too: the search priced it on today's energy and put it last
                // (rs150 f=0: `lab v=1240` at the end of every order, so only the lab-first plan made constructors,
                // `b3`, and the rest had the commander build all nine jobs). Each first job is tried with the lab at
                // every step after it
                // the lab's kind as the plan plays it: the job's own, or another lab of the same site while that one is
                // tried in its place (`alts`)
                let lab_as: std::cell::Cell<Option<(usize, i32)>> = std::cell::Cell::new(None);
                let def_of = |m: usize| -> i32 {
                    match lab_as.get() {
                        Some((l, d)) if l == m => d,
                        _ => jobs[live[m]].def,
                    }
                };
                // what a metal a lab of kind `ld` at `at` spends is worth: what its units are worth (`lab_output_value`: the
                // fighters it builds of its full draw over the horizon, as many as its build power makes in that time, for
                // the share of their life they reach the fights and turn to them) over that metal. Valued at `use_m`, every
                // kind's metal was worth the same - 1.0 at the start, where nothing draws yet - so the lab that spent soonest
                // won and the kinds tied: sim gateC f=1 `armvp:1931006 armlab:1912040` (1% apart), the Hovercraft
                // Platform first at f=361 (owner, 2026-12-11: "I GAVE YOU CLEAR RULES ON HOW TO PICK THE MOTHERFUCKING
                // LAB... VEHICLES COST A LOT OF METAL PER UNIT AND ARE MORE MOBILE BUT LESS MANEUREAVABLE"). Once a kind a
                // search, at the site the plan has it
                // - what its worth rises by over the metal this plan puts into fighters, above what its constructors took
                // (`cons`): their jobs are the plan's own (`builders`, `x`). The slope of the curve's second half, read
                // before, paid a lab least whose fighters are worth most early: at f=1 the Vehicle Plant, worth more than the
                // Bot Lab at nearly every metal (80,346 against 44,406 at ~2,300, 189,902 against 139,002 at ~5,800), got
                // 6.77 a metal against 11.75, and sims tw27-29 opened with the Bot Lab: 2 Ticks at 3:00 where the 3 same-map
                // winners (57d1df, 18a204, ea2503), on the same metal, had a Vehicle Plant and 10-11 Rovers. The fighters'
                // worth without any constructor's jobs is no measure: `split_value` is the share of those jobs they hold
                // The curve at even steps of the full draw, the metal between two read on their line
                let lab_w_memo: std::cell::RefCell<BTreeMap<i32, (f32, Vec<f32>)>> = Default::default();
                let lab_w = |ld: i32, at: Vec3, cons: f32, made: f32| -> f32 {
                    let mut memo = lab_w_memo.borrow_mut();
                    let (step, curve) = memo.entry(ld).or_insert_with(|| {
                        let Some(d) = self.def(ld) else { return (1.0, vec![0.0, 0.0]) };
                        let (dm, de) = self.lab_draw(d);
                        let worth = |share: f32| self.lab_output_value(g, &eco, d, at, dm * h * share, de * h * share, 0.0, h).max(0.0);
                        // how many steps is work, not a choice: off a 64-step curve by 5% of its top on the mean and 20% at
                        // worst (one step's whole units), 8 steps 6% and 20%, 32 steps 3% and 14% (sim tw30, 12 curves in
                        // 5 minutes). One curve a kind a search, where a valuation a plan would be two for every order tried
                        let n = 16usize;
                        let c: Vec<f32> = (0..=n).map(|k| if k == 0 { 0.0 } else { worth(k as f32 / n as f32) }).collect();
                        ((dm * h / n as f32).max(f32::EPSILON), c)
                    });
                    let worth = |m: f32| -> f32 {
                        let x = (m / *step).clamp(0.0, (curve.len() - 1) as f32);
                        let k = (x as usize).min(curve.len() - 2);
                        curve[k] + (curve[k + 1] - curve[k]) * (x - k as f32)
                    };
                    if made > 0.0 { ((worth(cons + made) - worth(cons)) / made).max(0.0) } else { 0.0 }
                };
                let lab_m = best
                    .iter()
                    .copied()
                    .find(|&m| self.def(jobs[live[m]].def).is_some_and(|d| d.factory));
                // the energy job the search's order takes first
                let e0 = best.iter().copied().find(|&m| jobs[live[m]].what == "energy");
                // a plan: `f0` first, the lab `lab_at` steps after it (where the search's order has it when unset), the
                // rest in the search's order, the first energy job right after `f0` when `near`. Without it, an
                // extractor first carried its energy where the order by value per second put it, behind every near
                // extractor, and was weighed only so: each extractor built on the store alone, the lab second or
                // starved, and the Solar first won by 26% (gate19 f=1: `energy:got=530284` against `mex:got=420633
                // [lab1`; the lab at 0:32, the metal bank 0 at 2:00, players 190). The same run plays extractor,
                // extractor, Solar x4, lab at `got=561235`, the three same-map winners' opening (57d1df6a team 0,
                // 18a2046b team 1, ea25036b team 0: two extractors, Solar at 25-41 s, the plant at 69-81 s)
                let plan = |f0: usize, lab_at: Option<usize>, near: bool| -> Vec<usize> {
                    let mut rest: Vec<usize> = best
                        .iter()
                        .copied()
                        .filter(|&m| m != f0 && Some(m) != lab_m)
                        .collect();
                    if let Some(e) = e0.filter(|&e| near && e != f0) {
                        rest.retain(|&m| m != e);
                        rest.insert(0, e);
                    }
                    match lab_m.filter(|&l| l != f0) {
                        Some(l) => {
                            let at = lab_at
                                .unwrap_or_else(|| {
                                    best.iter()
                                        .take_while(|&&m| m != l)
                                        .filter(|&&m| m != f0)
                                        .count()
                                })
                                .min(rest.len());
                            let mut o = vec![f0];
                            o.extend_from_slice(&rest[..at]);
                            o.push(l);
                            o.extend_from_slice(&rest[at..]);
                            o
                        }
                        None => std::iter::once(f0).chain(rest.iter().copied()).collect(),
                    }
                };
                // the share a lone extractor is held at against the raid (spot_hold)
                let spot_held = self.spot_hold(g).0;
                // the open extractor spots (where, metal) for the lab's constructors, by the extractor they build: the
                // frame's own, the same for every plan. Asked again in each plan, each spot walked every unit and asked
                // the engine whether it can be built (rs266 1:00 replayed: `plans.expand=439/275` of a 462 ms frame)
                // (with when our constructors standing would have each: the crew's time, `crew_done`)
                let open_spots: std::cell::RefCell<Option<(i32, Vec<(Vec3, f32, f32)>)>,
                > =
                    std::cell::RefCell::new(None);
                // the energy-copy climb below asks for an order that keeps the first `j` jobs of one already run: the
                // run goes on from that one's record (sim::Rec) at job `j` instead of from the start, and keeps its own
                // record for the next round (`resume` in, `rec_out` out). The same economy, the steps before `j` not
                // played again: about half the climb's plan work (the self-play first pick: 21-36k plan jobs)
                let resume: std::cell::RefCell<Option<(std::rc::Rc<crate::brain::sim::Rec>, usize)>> = std::cell::RefCell::new(None);
                let rec_out: std::cell::RefCell<Option<std::rc::Rc<crate::brain::sim::Rec>>> = std::cell::RefCell::new(None);
                // a job's flow rests on the job and the one before it (where its builder comes from, `next`): made once a
                // search, not again in every plan that holds the pair (gate14 replayed, f=1: 12,825 `job_flow` in 152 plans)
                let flows_kept: std::cell::RefCell<crate::det::HashMap<(usize, Option<usize>), crate::brain::sim::Flow>> =
                    Default::default();
                // whether the plan's lab would make constructors, by the lab's own valuation (`lab_picks`: any constructor
                // it values above nothing), once a search for each lab job: the crew made one for every waiting job while
                // the lab made Fleas (self27). Asked as the lab's first pick, a Pawn ranked first (`armpw=24.3 armflea=15.9
                // armck=12.1`) left every plan without constructors (`b0`) and the commander built alone to the horizon,
                // where the lab's first unit was a Construction Bot (sim clock1 f=961; v1a53's at 1:17)
                let lab_cv: std::cell::RefCell<crate::det::HashMap<(usize, i32), bool>> = Default::default();
                // when the plan's lab turns to the army: their first raid at our home (Crew::army_from), one picture for
                // the frame
                let (army_from, army_after) = {
                    let (_, pace, ready) = self.spot_hold(g);
                    // at the pace of the fighter their clock times, while none is seen; then that of the raid they can send (`raid_kinds`)
                    let seen = self.world.enemies.values().any(|e| self.def(e.def).is_some_and(|d| d.is_armed() && !d.builder && d.mobile));
                    let raider = if seen { pace } else { self.their_first_speed() };
                    (
                        self.raid_first_memo(g, self.home, ready, raider).2,
                        self.raid_home(self.home, self.their_unit_secs(), raider),
                    )
                };
                // their first raid at our home, the same for every plan weighed: their opening is theirs, not a mirror
                // of the plan under weight. Read as one build after each plan's own lab (`army_after`), a plan that put
                // our lab off put their raid off with it, and a late lab cost nothing (vs109 f=1, constructors paced by
                // what the plan pays: the lab 25th, at 8:00; in truth their Grunts at our extractors from 2:39, seven
                // lost by 8:43). Before any forecast of theirs: the soonest the clock allows their first fighter
                // (`their_first_physical`, the lab's and the fighter's energy paid) and its walk here
                let raid_at = if army_from.is_finite() {
                    army_from
                } else {
                    (self.their_first_physical() - seconds(g.frame)).max(0.0) + (army_after - self.their_unit_secs()).max(0.0)
                };
                // their first fighter's metal: their quickest ground fighter, at the most metal a second a lab of the
                // plan's draws over its build
                let their_first_m = live
                    .iter()
                    .filter_map(|&j| self.def(jobs[j].def).filter(|d| d.factory))
                    .map(|d| self.lab_draw(d).0)
                    .fold(0.0, f32::max)
                    * self.their_unit_secs();
                // our commander stands at home and meets their first raid as a unit of the army does (`spot_hold` counts
                // it; the plan's own weight did not, and before the plan's lab every extractor was worth nothing from
                // `raid_at` on: v1a42 f=1, `raid_at=64`, the Vehicle Plant first at 0:22 on one extractor, 4.3 metal a
                // second to 2:02, BARb's first Incisor in sight at 4:00; the same-map winners: 3 extractors and 2 energy
                // before the plant at 70-82 s). Its strength in their metal (the unit `their_first_m` is in): against the
                // fighter of their first labs that is strongest a metal against it, as they would send (measured by
                // their quickest to build, the Rascal, 90 hp and dead before it is in reach, it read 182 billion metal);
                // and the walk it covers a building within: its range and what it walks while their first fighter takes
                // the building down
                let com_vs = self.def(self.our_com).filter(|_| self.world.own.values().any(|o| o.def == self.our_com)).and_then(|c| {
                    self.their_first_labs()
                        .into_iter()
                        .map(|r| {
                            let cs = (self.dps_vs(c, &[(r.id, 1.0)]) * c.health).max(0.0).sqrt();
                            let rs = (self.dps_vs(r, &[(c.id, 1.0)]) * r.health).max(0.0).sqrt();
                            (rs / (cs * r.cost_m).max(f32::EPSILON), r)
                        })
                        .filter(|x| x.0 > 0.0)
                        .max_by(|a, b| a.0.total_cmp(&b.0))
                        .map(|(per_m, r)| (1.0 / per_m, c, r))
                });
                let com_m = com_vs.map_or(0.0, |x| x.0);
                let com_reach = com_vs.and_then(|(_, c, _)| self.their_first_def().map(|r| (c, r)));
                let covered: Vec<bool> = (0..live.len())
                    .map(|m| {
                        com_reach.is_some_and(|(c, r)| {
                            let j = &jobs[live[m]];
                            let secs = self.def(j.def).map_or(0.0, |b| b.kill_secs(b.health, self.dps_vs(r, &[(b.id, 1.0)]).max(f32::EPSILON)));
                            j.pos.d2(&self.home) <= c.range_ground + c.speed * secs
                        })
                    })
                    .collect();
                // their lab's pace after their first fighter: the pace of our last plan's lab, the plan their clock was
                // set by (`plan_pace`, as `raid_at` is fixed for every plan weighed). Read as each plan's own, a plan
                // with more extractors grew their army with ours, the economy fell out of the share and only the head
                // start counted: the lab before the 2nd extractor whatever came (sim op114 from vs110's tape: the lab
                // at 0:41, the 2nd extractor 1:02; the 3 same-map winners: 2-3 extractors and energy, plants 1:09-1:21)
                // - while their raid is the clock's (no armed unit of theirs seen, as the raid's pace above): once one
                // is seen, their army is what is seen, and the opening's pace held at 18:00 made the search heavier
                // (vs109 tape: 1.7 s of AI in the minute against 1.2, a frame of 36 ms)
                let clock = !self.world.enemies.values().any(|e| self.def(e.def).is_some_and(|d| d.is_armed() && !d.builder && d.mobile));
                let their_pace = self.plan_pace.get().filter(|_| clock);
                // when the lab turns to the army whatever job waits: when their raid outgrows what stands at home without
                // it, the commander (their first fighter, then their lab at `their_pace`; before any plan of ours has set
                // it, at a lab's full draw). Turned at `raid_at` itself, a lab done after it never made a constructor and
                // the commander built every extractor of the horizon alone: only the plant first, done by 0:24, had one
                // (v1a42 f=1: `lab0 b1 made=2162` against `lab2 b0 made=1285`; the same-map winners' plants at 69-81 s,
                // their constructor at 91-106 s)
                let turn_at = {
                    let pace = their_pace.unwrap_or(their_first_m / self.their_unit_secs().max(f32::EPSILON));
                    if pace > 0.0 {
                        // along: a metal pace (metal a second), no walk
                        raid_at + (com_m - their_first_m).max(0.0) / pace
                    } else {
                        raid_at
                    }
                };
                // each plan's own pace, by its value: the one that wins sets theirs for the next search
                let paces: std::cell::RefCell<crate::det::HashMap<u32, (f32, f32, f32, f32)>> = Default::default();
                // how many of its order's jobs the last run reached (`sim::Out::taken`), for `eval`
                let reached: std::cell::Cell<usize> = std::cell::Cell::new(0);
                // `free`: the run with energy free (the bound on what energy copies can buy, below)
                let eval_now = |order: &[usize], free: bool| -> Option<(f32, String, Option<usize>)> {
                    let _te = TimeOnDrop::new(self, "plans.eval");
                    let _tp = TimeOnDrop::new(self, "plans.prep");
                    let mut st = base.clone();
                    let k0 = base.flows.len();
                    let mut ok = true;
                    for (step, &m) in order.iter().enumerate() {
                        let prev = step.checked_sub(1).map(|p| order[p]);
                        if let Some(f) = flows_kept.borrow().get(&(m, prev)) {
                            st.flows.push(f.clone());
                            continue;
                        }
                        let Some(b) = self.def(def_of(m)) else {
                            ok = false;
                            break;
                        };
                        let at = if step == 0 {
                            jobs[live[m]].pos
                        } else {
                            next(&jobs[live[m]], jobs[live[order[step - 1]]].pos)
                        };
                        // a frame of ours standing there is resumed, only what is left of it to build (rs149 0:50: the
                        // lab frame just placed at the corner priced afresh in every plan, dropped for the Tidal by
                        // 1.1%, `3925` against `3883`, and left to die at 1:01)
                        let foot = (b.xsize.max(b.zsize) * 8) as f32;
                        let part = self
                            .world
                            .own
                            .values()
                            .filter(|q| !q.done && q.def == b.id && q.pos.d2(&at) <= foot)
                            .map(|q| (q.hp / b.health.max(f32::EPSILON)).clamp(0.0, 1.0))
                            .fold(0.0, f32::max);
                        let _tj = TimeOnDrop::new(self, "plans.flow");
                        let f = self.job_flow(g, bd.build_speed, bd.build_speed, b, at, 0.0, part);
                        flows_kept.borrow_mut().insert((m, prev), f.clone());
                        st.flows.push(f);
                    }
                    if !ok {
                        return None;
                    }
                    // energy free: income enough for every flow at the most build power any builder puts on it, the upkeep
                    // and the converters at full, from a full store; no energy pace falls short and the converters run
                    // flat out at every step
                    let free_e = |st: &mut crate::brain::sim::State, power: f32| {
                        let want: f32 = st.flows.iter().map(|f| f.e.max(0.0) + f.then_e.max(0.0)).sum();
                        st.e_make = want * power.max(1.0) + st.e_upkeep + st.conv_e;
                        st.e = st.e_sto;
                    };
                    // the builders: the commander, and the constructors the plan's lab makes for the jobs still
                    // waiting (sim::Crew). The lab makes the constructor that puts most build power up per metal
                    // (unit facts); it walks from the lab at its own speed
                    let lab = order
                        .iter()
                        .position(|&m| self.def(def_of(m)).is_some_and(|d| d.factory));
                    let con = lab
                        .and_then(|l| self.def(def_of(order[l])))
                        .and_then(|ld| {
                            ld.options
                                .iter()
                                .filter_map(|&o| self.def(o))
                                // one that can build an extractor: the most build power per metal alone was a
                                // Lazarus (armrectr), which builds none (rs172 decide). (The Construction Bot builds
                                // no Tidal: the crew doesn't yet know which builder can take which job.)
                                .filter(|d| {
                                    d.builder
                                        && d.mobile
                                        && d.build_speed > 0.0
                                        && d.speed > 0.0
                                        && d.options
                                            .iter()
                                            .any(|&o| self.def(o).is_some_and(|x| x.is_mex()))
                                })
                                .max_by(|a, b| {
                                    (a.build_speed / a.value(self.defs.e_per_m).max(f32::EPSILON))
                                        .total_cmp(
                                            &(b.build_speed
                                                / b.value(self.defs.e_per_m).max(f32::EPSILON)),
                                        )
                                })
                        });
                    let crew = crate::brain::sim::Crew {
                        pool: (k0..k0 + order.len()).collect(),
                        first_walk: order.iter().map(|&m| own[m]).collect(),
                        // (a job this order puts right after another walks back to its own site where the plan carried
                        // out will: `goes_back`. The rest of the table keeps what the search found)
                        walk: order
                            .iter()
                            .enumerate()
                            .map(|(i, &a)| {
                                order
                                    .iter()
                                    .enumerate()
                                    .map(|(k, &b)| {
                                        if a == b {
                                            0.0
                                        } else if k == i + 1 {
                                            back!(a, b).unwrap_or(walk[a][b])
                                        } else {
                                            walk[a][b]
                                        }
                                    })
                                    .collect()
                            })
                            .collect(),
                        lab: con.and(lab).filter(|&l| {
                            let m = live[order[l]];
                            let md = def_of(order[l]);
                            *lab_cv.borrow_mut().entry((m, md)).or_insert_with(|| {
                                self.def(md).is_some_and(|ld| {
                                    self.lab_picks(g, &eco, ld, jobs[m].pos, None)
                                        .0
                                        .iter()
                                        .any(|p| p.2 == "constructor" && p.0 > 0.0)
                                })
                            })
                        }),
                        unit_m: con.map_or(0.0, |d| d.cost_m),
                        power: con
                            .map_or(0.0, |d| d.build_speed / bd.build_speed.max(f32::EPSILON)),
                        // along: a ratio of two speeds, no walk
                        slow: con.map_or(1.0, |d| bd.speed / d.speed.max(f32::EPSILON)),
                        rank: self.world.own.get(&bid).map_or(0.0, |o| o.born as f32),
                        army_from: Some(turn_at),
                        army_after: None,
                    };
                    if free {
                        free_e(&mut st, crew.power);
                    }
                    drop(_tp);
                    let mut out = {
                        let _ts = TimeOnDrop::new(self, "plans.sim");
                        match resume.borrow_mut().take() {
                            Some((r, j)) => {
                                let (o, n) = st.resume_crew(&r, k0, j, h, &crew, true);
                                *rec_out.borrow_mut() = n.map(std::rc::Rc::new);
                                o
                            }
                            None => st.run_crew(h, &crew),
                        }
                    };
                    reached.set(out.taken);
                    let _tq = TimeOnDrop::new(self, "plans.post");
                    if !free {
                        let key: Vec<(i32, u32, u32)> = order
                            .iter()
                            .map(|&m| {
                                let j = &jobs[live[m]];
                                (def_of(m), j.pos.x.to_bits(), j.pos.z.to_bits())
                            })
                            .collect();
                        self.plan_paths
                            .borrow_mut()
                            .insert(key, std::rc::Rc::new((
                                std::mem::take(&mut out.m_path),
                                std::mem::take(&mut out.e_path),
                                std::mem::take(&mut out.m_cap),
                                std::mem::take(&mut out.e_cap),
                            )));
                    }
                    // what the plan has realized by the horizon: each job its value for the share of the horizon it
                    // stands (the search's measure, value x seconds waited, turned around); a lab, what it makes. Its
                    // own value was priced on today's energy (rs146 f=0: `lab v=1240 [eFree=0.6 made=1756]`, the
                    // Tidals the plan puts up before it unseen); here it makes what the plan's energy and metal let it:
                    // the metal it spends producing, at what our spending turns a metal into
                    // the lab's part apart, logged (`made=`): what the plan's value rests on is read from the log, not
                    // guessed (owner, 2026-12-01: "always have feedback")
                    // and what our standing labs make in the same plan: a new lab's metal comes out of theirs when metal is
                    // short (the run slows every flow by one share), so counted for the new lab alone, a second Bot Lab
                    // read as made from nothing (rs207 f=8955: `lab@2288,1424:got=22285 made=20992` against
                    // `mex@1096,632:got=18656`, metal 118/1150 at 8.5 income; a third at f=10515, both while BARb had one
                    // lab and 6 constructors) - the same as the lab pick's own (#139)
                    let mine: f32 = (0..k0)
                        .filter(|&i| base.flows[i].left.is_infinite())
                        .map(|i| out.stood[i] * eco.use_m)
                        .sum();
                    let made: f32 = order
                        .iter()
                        .enumerate()
                        .filter(|(_, &m)| self.def(def_of(m)).is_some_and(|d| d.factory))
                        .map(|(step, &m)| out.stood[k0 + step] * lab_w(def_of(m), jobs[live[m]].pos, out.builders as f32 * crew.unit_m, out.made[k0 + step]))
                        .sum::<f32>()
                        + mine;
                    // what their raid leaves standing: from `raid_at` on, a building keeps our share (the square law,
                    // army::share) of the fighters there - ours, what the plan's lab has made by then at the pace the
                    // plan pays it (`made` from when it turns to the army), theirs their first fighter and their lab's at
                    // the pace this plan pays ours after (unseen, theirs taken as ours: the horizon's premise; at a
                    // lab's full draw, no plan's extractor outlived the raid and the plant first won with six Solars,
                    // `got` below 0 for every extractor first). `kept[n]`: the standing seconds from grid point n to the horizon, each held by
                    // that share, over the horizon. Counted as standing whole whatever came, an extractor was worth the
                    // same with no army to meet the raid and the plans that put the lab off read best (vs109: Grunts
                    // #21741 and #17282 killed 7 extractors and 5 Solars from 2:39 to 8:43, every one in sight; the
                    // same-map winners' plants at 1:09-1:21, a Rover every 3-7 s from 1:24-1:50)
                    let ours_from = lab.map_or(f32::INFINITY, |l| {
                        let done = out.done[k0 + l];
                        done.max(crew.turn(done))
                    });
                    let ours_pace = lab.map_or(0.0, |l| out.made[k0 + l] / (h - ours_from).max(f32::EPSILON));
                    // and the labs that stand and produce, from now, at what the run lets them spend: counted only for a
                    // planned lab, every spot read unheld once the plant stood, a lone Tick of 26 metal kept every
                    // extractor a constructor could take at `held=0 kept=0` (sim gateP f=4411: 61 of 62 spots below 0, the
                    // Construction Vehicle being made worth 11 to the commander's assist against a Solar's 242; the boost
                    // stop gate, the vehicle done alone at 2:47 while the same-map winners' commanders boost theirs out
                    // at 1:31-1:46)
                    let stand_pace: f32 = (0..k0).filter(|&i| base.flows[i].who == crate::brain::sim::WHO_LAB).map(|i| out.made[i]).sum::<f32>() / h;
                    let kept_of = |com: f32| -> Vec<f32> {
                        let pace_t = their_pace.unwrap_or(ours_pace);
                        // at the sim's own step
                        let dt = crate::brain::sim::STEP;
                        let n = (h / dt).ceil().max(1.0) as usize;
                        let w = |t: f32| {
                            if t < raid_at {
                                1.0
                            } else {
                                let ours = com + stand_pace * t + ours_pace * (t - ours_from).max(0.0);
                                let theirs = their_first_m + pace_t * (t - raid_at);
                                crate::brain::army::share(ours, theirs)
                            }
                        };
                        let mut kept = vec![0.0; n + 1];
                        for k in (0..n).rev() {
                            kept[k] = kept[k + 1] + w((k as f32 + 0.5) * dt) * dt / h;
                        }
                        kept
                    };
                    // what the commander covers, and what stands beyond it
                    let kept_far = kept_of(0.0);
                    let kept_home = if com_m > 0.0 { kept_of(com_m) } else { Vec::new() };
                    let kept_from = |t: f32, home: bool| {
                        let kept = if home && com_m > 0.0 { &kept_home } else { &kept_far };
                        let last = kept.len() - 1;
                        let x = t.clamp(0.0, h) / crate::brain::sim::STEP;
                        let k = (x.floor() as usize).min(last);
                        kept[k] + (kept[(k + 1).min(last)] - kept[k]) * (x - k as f32)
                    };
                    let got: f32 = order
                        .iter()
                        .enumerate()
                        .map(|(step, &m)| {
                            let i = k0 + step;
                            if self.def(def_of(m)).is_some_and(|d| d.factory) {
                                // each metal of fighters for the share of the horizon it stands, as every job (sim
                                // Out::stood), at what that kind's units make of a metal (`lab_w`)
                                out.stood[i] * lab_w(def_of(m), jobs[live[m]].pos, out.builders as f32 * crew.unit_m, out.made[i])
                            } else if order[..step].contains(&m) {
                                // a second of the same, built beside the first: worth what it lets the rest do, which
                                // the times of the others show
                                0.0
                            } else {
                                // from when it holds something (a tower: when a raid can be there), not before; a
                                // tower holds its own ground, anything else what our army holds there (`kept`)
                                let from = out.done[i].max(jobs[live[m]].from).min(h);
                                if self.def(def_of(m)).is_some_and(|d| d.is_armed()) {
                                    val[m] * (1.0 - from / h)
                                } else {
                                    val[m] * kept_from(from, covered[m])
                                }
                            }
                        })
                        .sum::<f32>()
                        + mine;
                    // the lab's constructors take the open extractor spots the plan leaves (the commander's own are
                    // in the order), one after another from the lab, each from when it is made: what an early lab
                    // buys. The crew makes constructors only for the plan's own jobs, so a lab's worth was its
                    // fighters and its first constructor, and the plans that put it after three Tidals read best
                    // (rs172: `lab@2384,1408:got=5687[lab0 b1]` against 6150, lab at 2:13, one extractor by 3:00;
                    // the winner 1415ee6a's constructor took the corner at 2:54, its lab done at 1:10)
                    let _tx = TimeOnDrop::new(self, "plans.expand");
                    // when each open spot stands by this plan (its own jobs, the crew's, the lab's constructors'), the
                    // promise `x` is made of: logged (`xt=`) and closed against the extractors that stood by
                    // tools/expand_close.py. Never closed before, `x` decided the opening at ten times the plan's own
                    // jobs (v1a87 f=2: `v=9219 x=111739`, energy first; the second extractor stood at 2:37)
                    let mut stands: Vec<f32> = Vec::new();
                    let expand: f32 = lab
                        .zip(con)
                        .and_then(|(l, cd)| {
                            let ld = self.def(def_of(order[l]))?;
                            let mx = cd
                                .options
                                .iter()
                                .filter_map(|&o| self.def(o))
                                .filter(|d| d.is_mex())
                                .max_by(|a, b| a.extracts.total_cmp(&b.extracts))?;
                            let at = jobs[live[order[l]]].pos;
                            let mut free = out.done[k0 + l];
                            if !free.is_finite() {
                                return None;
                            }
                            // a constructor every `each` while the plan's economy pays for one: the lab makes at the
                            // pace the plan's stores let it (`made`, the metal it spent producing from when it stood to
                            // the horizon), never faster than its build power. Counted at build power alone, a plant
                            // standing on an empty energy store read a constructor every 18 s from 0:22 and the plant
                            // first won by its expansion (vs109 f=1: `lab@1488,3664 got=497780 [lab0 x=33014]` against
                            // the lab 2nd after a Solar 463588; energy 0-3 from 0:30 to 3:00, the first constructor at
                            // 1:36; the 3 same-map winners: 2-3 extractors, the plant done at 1:09-1:21)
                            // the constructors the lab made for the plan's own jobs (`builders`) are its making too:
                            // `made` leaves their metal out, so left out here the lab's time on them read as idle and a
                            // plan whose lab made constructors expanded slower than one whose lab made none (sim gateN
                            // f=361: the lab first `b1 x=12884`, third `b3 x=8053`, seventh `b0 x=17169`; the plant built
                            // 2:44, the same-map winners' at 1:09-1:21)
                            let built = out.made.get(k0 + l).copied().unwrap_or(0.0) + out.builders as f32 * cd.cost_m;
                            // - and from when the run has it spending, not from when it stands: its spend read as one
                            // steady pace centred where the run's is (`stood` weighs each metal by 1 - t/h, so the mean
                            // second is h(1 - stood/built), and a steady pace from s0 to h has its mean at (s0 + h)/2).
                            // Paced from the lab's finish, a Bot Lab up at 0:41 beside one Solar read a Construction Bot
                            // every few seconds from then, `x=107858` won the lab second by 73 of 263,317 over the Vehicle
                            // Plant fourth, and the lab made Fleas till 1:34 with every other unit `unpaid` for energy;
                            // its 6 Construction Bots then waited on metal, 2-4 extractors at 3:00 (sims seed_od28_1-4,
                            // f=2: `armlab:263317@1` against `armvp:263244@4`; the 3 same-map winners 3 extractors and 2
                            // Solars before a Vehicle Plant done 1:09-1:21, 6-8 extractors at 3:00, runs/replays.db)
                            let stood = out.stood.get(k0 + l).copied().unwrap_or(0.0);
                            if built > 0.0 {
                                let mean = h * (1.0 - (stood / built).clamp(0.0, 1.0));
                                free = (2.0 * mean - h).clamp(free, h);
                            }
                            let pace = built / (h - free).max(f32::EPSILON);
                            // along: a metal pace (metal a second), no walk
                            let each = (cd.build_time / ld.build_speed.max(f32::EPSILON))
                                .max(cd.cost_m / pace.max(f32::EPSILON));
                            let tb = mx.build_time / cd.build_speed.max(f32::EPSILON);
                            // open spots, nearest the lab first; one the order already takes stands from when the
                            // order has it done, and a constructor adds only what it gets there sooner. Left out,
                            // a spot the commander's list held dropped from the lab's worth: rs174 f=525, the corner
                            // `mex@2976,32` (5.2 metal/s) joined the list, x fell 15866 -> 8617, a plan with the lab
                            // fifth won by 2.6% and the lab stood at 1:55 900 out (the order had that extractor at 225 s)
                            let mut cache = open_spots.borrow_mut();
                            if cache.as_ref().is_none_or(|c| c.0 != mx.id) {
                                let x = self.extractors();
                                let mut open: Vec<(Vec3, f32, f32)> = self
                                    .spots
                                    .iter()
                                    .filter(|sp| self.spot_open_in(g, sp, mx.id, &x))
                                    .map(|sp| (sp.pos, sp.metal, h))
                                    .collect();
                                // the constructors we have take these spots anyway, one after another, nearest home
                                // first, each when its job in hand is done: a lab's constructors bring a spot forward
                                // only from then. Counted from nothing, a second lab read the crew's whole expansion
                                // as its own (sim cvseq f=3301, 1:50: Hovercraft Platform `x=187589` of
                                // `got=286574`, on 8.9 metal income with a Bot Lab and 3 Construction Bots; metal
                                // stalled 3:00-8:00; the winners on this map: a second lab at 6.7-10.2 min on 31-55)
                                let mut crew: Vec<(f32, i32, f32)> = self
                                    .world
                                    .own
                                    .values()
                                    .filter(|o| o.done && o.id != bid && !self.army.has(o.id))
                                    .filter_map(|o| {
                                        let d = self.def(o.def)?;
                                        (d.mobile && !d.commander && d.options.contains(&mx.id)).then_some(())?;
                                        let busy = match o.job {
                                            Job::Build { def, .. } if o.spend > 0.0 => self.def(def).map_or(0.0, |b| {
                                                (b.cost_m / o.spend - seconds(g.frame - o.job_frame)).max(0.0)
                                            }),
                                            _ => 0.0,
                                        };
                                        Some((busy, d.id, mx.build_time / d.build_speed.max(f32::EPSILON)))
                                    })
                                    .collect();
                                // and the labs standing make constructors for them too, one after another: a new lab's
                                // constructors add only what comes before theirs would (each lab: when its next is out,
                                // the seconds between, that constructor's speed and build time of the extractor)
                                let mut labs_cv: Vec<(f32, f32, i32, f32)> = self
                                    .world
                                    .own
                                    .values()
                                    .filter(|o| o.done)
                                    .filter_map(|o| {
                                        let ld = self.def(o.def).filter(|d| d.factory)?;
                                        let c = ld
                                            .options
                                            .iter()
                                            .filter_map(|&u| self.def(u))
                                            .filter(|u| u.mobile && u.options.contains(&mx.id))
                                            .min_by(|a, b| a.build_time.total_cmp(&b.build_time))?;
                                        let each = c.build_time / ld.build_speed.max(f32::EPSILON);
                                        Some((each, each, c.id, mx.build_time / c.build_speed.max(f32::EPSILON)))
                                    })
                                    .collect();
                                open.sort_by(|a, b| a.0.d2(&self.home).total_cmp(&b.0.d2(&self.home)));
                                for sp in open.iter_mut() {
                                    let have = crew.iter().map(|c| c.0).fold(f32::INFINITY, f32::min);
                                    if let Some(l) = labs_cv.iter_mut().min_by(|a, b| a.0.total_cmp(&b.0)) {
                                        if l.0 < have {
                                            crew.push((l.0, l.2, l.3));
                                            l.0 += l.1;
                                        }
                                    }
                                    let Some(c) = crew.iter_mut().min_by(|a, b| a.0.total_cmp(&b.0)) else { break };
                                    c.0 += self.def(c.1).map_or(f32::INFINITY, |d| self.walk_own(d, self.home, sp.0, 0.0)) + c.2;
                                    sp.2 = c.0.min(h);
                                }
                                *cache = Some((mx.id, open));
                            }
                            // the order's extractors (where, when done), walked at each spot
                            let r = g.extractor_radius().max(1.0);
                            let mexes: Vec<(Vec3, f32)> = order
                                .iter()
                                .enumerate()
                                .filter(|(_, &m)| {
                                    self.def(def_of(m)).is_some_and(|d| d.is_mex())
                                })
                                .map(|(step, &m)| (jobs[live[m]].pos, out.done[k0 + step].min(h)))
                                .collect();
                            let mut spots: Vec<(f32, f32, f32)> = cache
                                .as_ref()
                                .map_or(&[][..], |c| &c.1[..])
                                .iter()
                                .map(|&(pos, metal, crew_done)| {
                                    let by_order = mexes
                                        .iter()
                                        .filter(|(p, _)| p.d2(&pos) < r)
                                        .map(|&(_, d)| d)
                                        .fold(crew_done, f32::min);
                                    (
                                        self.walk_own(cd, pos, at, 0.0),
                                        metal * mx.extracts,
                                        by_order,
                                    )
                                })
                                .collect();
                            drop(cache);
                            spots.sort_by(|a, b| a.0.total_cmp(&b.0));
                            let mut sum = 0.0;
                            // a constructor is paid for: its own cost and its extractor's, and the lab's time it takes is
                            // fighters the lab does not make then, which `stood` already counts the lab making to the
                            // horizon. Free, the plan bought one constructor per open spot (sim op_site4 f=1: the lab
                            // second, `b10 x=69667`) while the lab, weighing the same constructor against its fighters,
                            // made one and then Fleas and Pawns (`armck=0.245` against `armpw=44.2`, f=1530)
                            let ev = self.defs.e_per_m;
                            let lab_m = self.lab_draw(ld).0;
                            let paid = cd.value(ev) + mx.value(ev);
                            // and those constructors, their jobs in the plan done, go on to the open spots as a new one
                            // would, already paid for by the plan: free from the plan's last job, walking from the lab.
                            // Left out, the constructors a plan made counted only for its own few jobs
                            let order_end = out.done[k0..k0 + order.len()]
                                .iter()
                                .copied()
                                .filter(|d| d.is_finite() && *d <= h)
                                .fold(free, f32::max);
                            let mut made_free: Vec<f32> = vec![order_end; out.builders];
                            for (walk_s, gm, by_order) in spots {
                                // the plan's own constructor, when one is free before a new one would be out
                                if let Some(c) = made_free.iter_mut().filter(|c| **c < free + each).min_by(|a, b| a.total_cmp(b)) {
                                    let done = *c + walk_s + tb;
                                    let gain = (by_order - done).max(0.0);
                                    let net = gm * eco.p_m * spot_held * gain - mx.value(ev);
                                    if net > 0.0 {
                                        *c = done;
                                        sum += net;
                                        stands.push(done);
                                        continue;
                                    }
                                }
                                // one constructor per spot, made one after another, sent where it gains
                                let done = free + each + walk_s + tb;
                                let gain = (by_order - done).max(0.0);
                                let lost = lab_m * each * eco.use_m * (1.0 - (free + each).min(h) / h);
                                let net = gm * eco.p_m * spot_held * gain - paid - lost;
                                if net > 0.0 {
                                    free += each;
                                    sum += net;
                                }
                                stands.push(if net > 0.0 { done } else { by_order });
                            }
                            Some(sum)
                        })
                        .unwrap_or(0.0);
                    // the promise in short: when the 1st, 2nd, 3rd, 5th, 8th, 13th, 21st and 34th open spot stands
                    stands.retain(|t| *t < h);
                    stands.sort_by(f32::total_cmp);
                    let promised = [1, 2, 3, 5, 8, 13, 21, 34]
                        .iter()
                        .filter_map(|&n| stands.get(n - 1).map(|t| format!("{n}@{t:.0}")))
                        .collect::<Vec<_>>()
                        .join("/");
                    // what the plan makes and throws away: each job above is counted for what it makes to the horizon,
                    // its metal worth pM whether or not the store had room for it. Uncharged, an extractor 41 s out
                    // scored full while the store spilt for want of energy to spend it, and no energy job could show its
                    // worth (sim self26: the lab fifth and one Solar after it, the store full 0:40-12:00 with energy
                    // empty, `wasteM=251..556` a 30 s)
                    // Metal sunk into a copy is thrown away as well: a second of the same is worth what it lets the rest
                    // do (0 above), which the others' times and the lab's spending show. Uncharged, each copy read as
                    // its own cost saved from the spill, at pM: 36 Solars in a row (`spill=9715`, the last done at
                    // 1,294 s) over four extractors done by 146 s (`made=97697 spill=216612`, 9,530 metal at pM 22.7),
                    // and the commander built Solars from 1:16 to 3:54 with one extractor standing (v1a33 f=2296;
                    // same-map winners hold 7 at 4:00)
                    let sunk: f32 = order
                        .iter()
                        .enumerate()
                        .filter(|&(step, m)| order[..step].contains(m) && out.done[k0 + step] <= h)
                        .filter_map(|(_, &m)| self.def(def_of(m)))
                        .filter(|d| !d.factory)
                        .map(|d| d.cost_m)
                        .sum();
                    // thrown away only while this builder and every other still hold a job (`run_plan`, the first chain of
                    // the others to end, as `spill_m_plan`): past that, the forecast
                    // keeps it idle while we give it its next job, and what overflows then is the blind tail every
                    // order shares, not a cost of this one (`sim::Out::m_lost`, written for this and read by nothing).
                    // Counted to the horizon, more income read as more spilt: at v1a48 f=4861 an extractor 0 s away
                    // `spill=27374 wm=5807` lost to a converter `spill=20019 wm=4225` with 57 spots open, and the
                    // same-map winners held 7 extractors at 4:00 against our 3
                    let end = (0..order.len())
                        .filter_map(|step| out.done.get(k0 + step).copied())
                        .fold(0.0_f32, f32::max)
                        .min(eco.run_plan.max(1.0))
                        .min(h);
                    let upto = |v: &Vec<f32>, all: f32| {
                        if v.is_empty() { all } else { v[(end.ceil() as usize).min(v.len()) .saturating_sub(1)].min(all) }
                    };
                    let (lost_m, lost_e) = (upto(&out.m_lost, out.m_waste), upto(&out.e_lost, out.e_waste));
                    let spill = (lost_m + sunk) * eco.p_m + lost_e * eco.e_floor;
                    // the plan's terms apart, logged with it: what its jobs make kept from the raid (`v=`), its lab's
                    // constructors' spots (`x=`) and what it spills, so a lab's place shows which term moved it (vs113
                    // f=196 in memory: the lab 8th after six Solars at 525648, first at 452800, `x` 34993 against 17413)
                    let base = got;
                    let got = got + expand - spill;
                    let held = -got;
                    if clock && !free {
                        let lab_done = lab.map_or(f32::INFINITY, |l| out.done[k0 + l]);
                        paces.borrow_mut().insert(held.to_bits(), (ours_pace, ours_from, lab_done, stand_pace));
                    }
                    // whether more energy could have bought anything in this run (sim::Out::e_short, conv_room): the
                    // energy pace short of full, or metal short while converters stood idle for want of energy. Neither, and a copy of an energy job adds
                    // only its own build time before the jobs after it: no copy can gain (the climb below)
                    // and where it would first have bought it: the first step of the order done after energy first fell
                    // short, the first job the shortage slowed (the order's end when every job was done before it)
                    let starved = (out.e_short || out.conv_room).then(|| {
                        let at = out.short_at.unwrap_or(0.0);
                        (0..order.len()).find(|&s| out.done[k0 + s] > at).unwrap_or(order.len())
                    });
                    let lab_at = order
                        .iter()
                        .position(|&m| Some(m) == lab_m)
                        .map_or("-".to_string(), |p| p.to_string());
                    Some((
                        held,
                        format!(
                            "lab{lab_at} b{} made={made:.0} v={base:.0} x={expand:.0} spill={spill:.0} wm={lost_m:.0} ws={sunk:.0} we={lost_e:.0} to={end:.0} xt={promised} ",
                            out.builders
                        ) + &out.done[k0..]
                            .iter()
                            .map(|d| {
                                if d.is_finite() {
                                    format!("{d:.0}")
                                } else {
                                    "-".into()
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(","),
                        starved,
                    ))
                };
                // the same order is the same plan: the rounds and the energy copies below meet the same orders again,
                // and a pick cut short (`may_miss`) meets on the next frame those it already played. Kept for the
                // builder until its pick ends, by the jobs' kind and site (the job list is drawn again each frame)
                // how many orders this search asked for, and how many of them the joint lab-and-energy search (logged:
                // a search's cost is seen in its own line)
                let (asked, asked_joint) = (std::cell::Cell::new(0u32), std::cell::Cell::new(0u32));
                let eval = |order: &[usize]| -> Option<(f32, String, Option<usize>)> {
                    // no plan begins with a lab the energy can't pay for now (`e_late`)
                    if order.first().is_some_and(|&m| self.is_late(bid, def_of(m))) {
                        resume.borrow_mut().take();
                        return None;
                    }
                    asked.set(asked.get() + 1);
                    let key: Vec<(i32, u32, u32)> = order
                        .iter()
                        .map(|&m| {
                            let j = &jobs[live[m]];
                            (def_of(m), j.pos.x.to_bits(), j.pos.z.to_bits())
                        })
                        .collect();
                    {
                        let mut c = self.plan_seen.borrow_mut();
                        if c.0 != bid {
                            *c = (bid, Default::default());
                            self.plan_reach.borrow_mut().clear();
                        }
                        if let Some(r) = c.1.get(&key) {
                            return r.clone();
                        }
                    }
                    // an order that begins with every job an earlier run reached, that run ended with a job still waiting
                    // and one waiting here too, is that run: builders take the jobs in order, and past the last one taken
                    // only that another waits is read (`sim::Out::taken`). It is not played again. The moves below try
                    // each job at each place up to the lab, and a lab no builder reaches stands last: v1a42 f=16936, 48
                    // jobs of which 12 done by the horizon, the lab 47th, 1,536 plans played in one 64 ms frame, nearly
                    // all of them the same few. (The logged `lab` place is the played order's.)
                    let same = self.plan_reach.borrow().iter().take_while(|x| *x.0 < key.len()).find_map(|(&k, by)| by.get(&key[..k]).cloned());
                    if let Some(was) = same {
                        let r = self.plan_seen.borrow().1.get(&was).cloned();
                        if let Some(r) = r {
                            resume.borrow_mut().take();
                            self.plan_seen.borrow_mut().1.insert(key.clone(), r.clone());
                            let path = self.plan_paths.borrow().get(&was).cloned();
                            if let Some(p) = path {
                                self.plan_paths.borrow_mut().insert(key, p);
                            }
                            return r;
                        }
                    }
                    // a plan plays its order's jobs in the economy: its cost is by the jobs it holds, charged as one, a
                    // late plan of many jobs ran over the frame (rs273 replayed 24:00: 68 plans 47 ms on one frame,
                    // 0.69 ms each against 0.41 for one)
                    // the jobs a resumed run plays again (the climb's, from its job `j`)
                    let from = resume.borrow().as_ref().filter(|(r, j)| r.has(*j)).map_or(0, |x| x.1);
                    if !self.may_take(PLAN, order.len().saturating_sub(from).max(1) as i64) {
                        resume.borrow_mut().take();
                        return None;
                    }
                    let r = eval_now(order, false);
                    resume.borrow_mut().take();
                    if !self.budget.cut() {
                        if r.is_some() && reached.get() < key.len() {
                            let k = reached.get();
                            self.plan_reach.borrow_mut().entry(k).or_default().insert(key[..k].to_vec(), key.clone());
                        }
                        self.plan_seen.borrow_mut().1.insert(key, r.clone());
                    }
                    r
                };
                // energy is repeated beside the first while the plan gains by it: one Tidal can't feed a lab that
                // produces all along, and one site entered the order once (rs151 f=0: Tidal first, the lab done at
                // 50 s, the next job at 133 s on its draw; the winner's second Tidal went up at 1:12 and five stood by
                // 5:00, 1415ee6a team 0). A copy is added after each energy job in turn, the best kept, until none
                // gains
                // every job first and the lab at every step after it is n^2 runs of the economy, each with its energy
                // copies: 530 ms a pick at 1:00 on Comet Catcher Remake with 12 jobs (rs264 decide, `plans=2131/4`),
                // and the opening froze. The two choices are searched in turn instead: each job first with the lab
                // where the plan has it, then the lab at every step after the best first, again while the best plan
                // still gains (each round must hold back less than the last, so it ends)
                // the firsts worth a run: the best of each building in the search's order. Two jobs of one building differ
                // by place, value and walk, which the order search above has weighed already; what a run adds (the
                // building's draw, its make, the lab it feeds) is the building's, the same for both. Every job first was
                // 484 runs in one pick at 1:00 (gate11 replayed: `plans.eval=143/484`, a 157 ms frame), 19 of its 38
                // jobs extractors
                let mut heads: Vec<usize> = best
                    .iter()
                    .enumerate()
                    .filter(|&(k, &m)| !best[..k].iter().any(|&x| jobs[live[x]].def == jobs[live[m]].def))
                    .map(|(_, &m)| m)
                    .collect();
                // and the best of each building by value per second of the builder's own time (how the jobs come sorted,
                // the order before the walks between jobs were taken in), where the order's is another: the order search
                // climbs one move at a time to an order no move betters, and which of two it ends on turned on walks
                // under a second apart (v1a42's start in memory, the walks read off the fields made ahead: the extractor
                // at 800,2432 first, a 10 s walk, `got=392234`, where the one at 1024,2416, 3 s off, played out
                // `got=427706` and the lab 12 s sooner; only the order's was run). The economy played out decides
                for m in 0..n {
                    let d = jobs[live[m]].def;
                    if !(0..m).any(|x| jobs[live[x]].def == d) && !heads.contains(&m) {
                        heads.push(m);
                    }
                }
                let mut lab_at: Option<usize> = None;
                let mut won: Option<(f32, Vec<usize>, (f32, String, Option<usize>))> = None;
                // the best plan whose first job is not the lab: when the lab leads, the lab after the best other first
                // is what it is weighed against. Searched only after a first other than the lab, the lab first was set
                // against each extractor first with the lab where the ratio left it, 27th (e2e003 f=108: `lab@1408,2512:
                // got=134705[lab0` against `mex@1160,2136:got=126391[lab27`, the Bot Lab at 0:03 and no extractor until
                // 1:00, the 110 1v1 winners' lab at 63 s after 3)
                let mut other: Option<(f32, usize)> = None;
                // each first with its energy where the order has it and right after it (`plan`'s `near`): the best of
                // each, kept to carry the better one into the lab's steps and the energy copies below
                let mut by_near: BTreeMap<(usize, bool), f32> = BTreeMap::new();
                let near_of = |by: &BTreeMap<(usize, bool), f32>, f0: usize| {
                    by.get(&(f0, true)).is_some_and(|&t| by.get(&(f0, false)).is_none_or(|&p| t < p))
                };
                loop {
                    let mut round: Option<(f32, Vec<usize>, (f32, String, Option<usize>))> = None;
                    let mut firsts: Vec<(Vec<usize>, usize, bool)> = heads
                        .iter()
                        .flat_map(|&f0| {
                            let both = e0.is_some_and(|e| e != f0);
                            [(plan(f0, lab_at, false), f0, false)].into_iter().chain(both.then(|| (plan(f0, lab_at, true), f0, true)))
                        })
                        .collect();
                    let lead_first = won
                        .as_ref()
                        .map(|w| w.1[0])
                        .filter(|&f| Some(f) != lab_m)
                        .or(other.map(|o| o.1));
                    if let Some(f0) = lead_first {
                        // the lab at every step after the best first so far
                        if let Some(l) = lab_m.filter(|&l| l != f0) {
                            let len = best.iter().filter(|&&m| m != f0 && m != l).count();
                            let near = near_of(&by_near, f0);
                            firsts.extend((0..=len).map(|at| (plan(f0, Some(at), near), f0, near)));
                        }
                    }
                    // the lab at each step after the best other first, as scored: the curve the lab's place was chosen on
                    // (vs109 f=1: the extractor first best with the lab 26th, every step before it lower, and the plant
                    // first chosen over it; the same-map winners' plant after 2-3 extractors)
                    let mut curve: Vec<String> = Vec::new();
                    for (o, f0, near) in firsts {
                        let Some(r) = eval(&o) else { continue };
                        if Some(f0) == lead_first && Some(f0) != lab_m {
                            if let Some(p) = o.iter().position(|&m| Some(m) == lab_m) {
                                let terms: Vec<&str> = r
                                    .1
                                    .split_whitespace()
                                    .filter(|w| ["made=", "v=", "x=", "spill="].iter().any(|k| w.starts_with(k)))
                                    .collect();
                                // and the constructors its lab made and when its first steps were done: what the curve
                                // turns on
                                let crew: String = r
                                    .1
                                    .split_whitespace()
                                    .filter(|w| w.strip_prefix('b').is_some_and(|n| n.parse::<u32>().is_ok()))
                                    .chain(r.1.split_whitespace().last().map(|t| t.get(..t.len().min(40)).unwrap_or(t)))
                                    .collect::<Vec<_>>()
                                    .join("/");
                                curve.push(format!("{p}:{:.0}/{}/{crew}", -r.0, terms.join("/")));
                            }
                        }
                        let b = by_near.entry((f0, near)).or_insert(f32::INFINITY);
                        *b = b.min(r.0);
                        tried.push((o[0], r.0, "e+0 ".to_string() + &r.1));
                        if Some(o[0]) != lab_m && other.is_none_or(|b| r.0 < b.0) {
                            other = Some((r.0, o[0]));
                        }
                        if round.as_ref().is_none_or(|b| r.0 < b.0) {
                            round = Some((r.0, o, r));
                        }
                    }
                    if !curve.is_empty() {
                        g.log(&format!(
                            "[ANV-ORDER] f={} u={bid} labsteps after {}@{:.0},{:.0}: {}",
                            g.frame,
                            lead_first.map_or("?", |f| jobs[live[f]].what),
                            lead_first.map_or(0.0, |f| jobs[live[f]].pos.x),
                            lead_first.map_or(0.0, |f| jobs[live[f]].pos.z),
                            curve.join(" ")
                        ));
                    }
                    let Some(rb) = round else { break };
                    if won.as_ref().is_some_and(|w| rb.0 >= w.0) {
                        break;
                    }
                    lab_at = lab_m
                        .filter(|&l| l != rb.1[0])
                        .and_then(|l| rb.1.iter().skip(1).position(|&m| m == l));
                    won = Some(rb);
                }
                // energy copies on each first job's plan, the lab where the search put it: a copy can turn which first
                // is best (rs264 f=0: copies on the winner alone took a Tidal first, `energy:got=29653[e+2]`, where the
                // extractor first with its copies had led)
                // the best order in full, its energy copies with it: carried out as the plan, not only its first job
                // (self08 f=815: Solar first with 5 copies `got=311858` against 100518 for the best extractor first;
                // the commander's plan, made from the value-over-wait order, was 18 extractors on 30 energy/s and
                // the energy store stayed empty from 1:00 to 5:00)
                let mut full: Option<(f32, Vec<usize>)> = None;
                let lab_at = won.as_ref().and_then(|(_, o, _)| {
                    lab_m
                        .filter(|&l| l != o[0])
                        .and_then(|l| o.iter().skip(1).position(|&m| m == l))
                });
                // the firsts best first without copies, so the best plan so far is high early and the bound below
                // spares the most climbs
                let mut firsts: Vec<(usize, f32)> = heads
                    .iter()
                    .filter_map(|&f0| {
                        let o = plan(f0, lab_at, near_of(&by_near, f0));
                        let key: Vec<(i32, u32, u32)> = o
                            .iter()
                            .map(|&m| {
                                let j = &jobs[live[m]];
                                (j.def, j.pos.x.to_bits(), j.pos.z.to_bits())
                            })
                            .collect();
                        let seen = self.plan_seen.borrow();
                        Some((f0, seen.1.get(&key).and_then(|r| r.as_ref().map(|r| r.0)).unwrap_or(f32::NEG_INFINITY)))
                    })
                    .collect();
                firsts.sort_by(|a, b| a.1.total_cmp(&b.1));
                for (f0, _) in firsts {
                    let mut order = plan(f0, lab_at, near_of(&by_near, f0));
                    // the order's record: kept from a run with one asked (a run from the start keeps none, played
                    // again with its record when a copy is first tried on it)
                    rec_out.borrow_mut().take();
                    *resume.borrow_mut() = Some((std::rc::Rc::new(Default::default()), 0));
                    let Some(mut cur) = eval(&order) else {
                        continue;
                    };
                    let mut rec = rec_out.borrow_mut().take();
                    // the copies the best plan so far took, put on this first's order (each after the first of its job)
                    // and kept when they beat none: the energy a plan lacks is the team's more than its first job's, and
                    // each first climbed from no copy, a step at a time, through every energy job (gate06 replayed,
                    // 24:00: u=5175, 65 runs for the firsts and 424 for their copies in one search, 150 ms)
                    if let Some((_, bo)) = full.as_ref() {
                        let mut o = order.clone();
                        for (_, &m) in bo.iter().enumerate().filter(|(k, m)| bo[..*k].contains(m)) {
                            if let Some(p) = o.iter().position(|&x| x == m) {
                                o.insert(p + 1, m);
                            }
                        }
                        if o.len() > order.len() {
                            rec_out.borrow_mut().take();
                            *resume.borrow_mut() = Some((std::rc::Rc::new(Default::default()), 0));
                            if let Some(r) = eval(&o).filter(|r| r.0 < cur.0) {
                                order = o;
                                cur = r;
                                rec = rec_out.borrow_mut().take();
                            }
                        }
                    }
                    // climbed only while the run lacked what energy buys: with nothing short, every copy was played and
                    // none gained (gate06 replayed, 24:00: 138 searches a minute of up to 25 firsts, each first climbed
                    // through every energy job, all `e+0`; frames of 120-141 ms of `plans.sim`)
                    // and only while the run with energy free beats the best plan so far: every job done no later and
                    // the converters full, no number of copies does better than it (each costs metal and the builder's
                    // time; checked on gate06 to 25:00: 4,124 of 4,125 climbs ended at or under it, the other 0.02% over,
                    // a copy's extra waiting job bringing the plan's lab one more constructor). One run in place of a climb through every energy job (gate06 replayed, 24:00-25:00: single
                    // searches of 300-524 runs, 130-160 ms)
                    if cur.2.is_some() {
                        if let Some(b) = full.as_ref().map(|b| b.0) {
                            *resume.borrow_mut() = None;
                            let bound = eval_now(&order, true).map_or(f32::INFINITY, |r| r.0);
                            if bound >= b {
                                cur.2 = None;
                            }
                        }
                    }
                    while let Some(short) = cur.2 {
                        let mut better: Option<(Vec<usize>, (f32, String, Option<usize>), Option<std::rc::Rc<crate::brain::sim::Rec>>, usize, usize)> =
                            None;
                        // a copy put anywhere in a run of the same job is the same order: tried once a run, the
                        // first of it, as before. Tried after every copy, the copies ran the economy the square of their
                        // number of times (rs266 25:00 replayed: `e+38`, one 463 ms frame of `plans`)
                        // and once where energy first fell short, before the first job the shortage slowed: an energy job
                        // the order put after every extractor had its copies after it there too, where they bought
                        // nothing (gate13 f=1: the extractor first and the lab first held their one Solar 25th, each copy
                        // at 26 scored the same, `e+0`; the Solar first won with 5, the lab at 2:21 on 2.0 metal income
                        // and no extractor until 8:22, the 3 same-map winners' lab at 77 s after 3)
                        let runs: Vec<(usize, usize)> = order
                            .iter()
                            .enumerate()
                            .filter(|(_, &m)| jobs[live[m]].what == "energy")
                            .filter(|&(p, &m)| p == 0 || order[p - 1] != m)
                            .map(|(p, &m)| (p + 1, m))
                            .collect();
                        let mut at: Vec<(usize, usize)> = runs.clone();
                        // - and there for an energy job standing before it too: its copies went only right behind it, so a
                        // plan short of energy late held every copy early, ahead of what makes the metal they are built
                        // with (sim op1 f=361: `mex > lab > energy x7 > mex x40`, five Solars put up from 1:00 to 2:22 at
                        // `v=435` with the metal store at 0 and 10,038 energy thrown away by 3:00, the second extractor
                        // `v=42546` at 3:02; v1a41 f=3901: the fourth Solar with energy full and metal 0)
                        for &(_, m) in runs.iter() {
                            if !at.contains(&(short, m)) {
                                at.push((short, m));
                            }
                        }
                        for (p, m) in at {
                            let mut o = order.clone();
                            o.insert(p, m);
                            *resume.borrow_mut() = Some((
                                rec.clone().unwrap_or_else(|| std::rc::Rc::new(Default::default())),
                                p,
                            ));
                            rec_out.borrow_mut().take();
                            if let Some(r) = eval(&o) {
                                if r.0 < better.as_ref().map_or(cur.0, |b| b.1 .0) {
                                    better = Some((o, r, rec_out.borrow_mut().take(), p, m));
                                }
                            }
                        }
                        match better {
                            Some((o, r, nr, p, m)) => {
                                order = o;
                                cur = r;
                                rec = nr;
                                // the run that gained is grown a copy at a time while each gains, before every place is
                                // tried again: the climb added one Solar a round and tried every energy run each time,
                                // the same run winning round after round (vs104 replayed f=23821: 666 runs of the economy
                                // in one search, 4 firsts, 16 jobs; frames of 40-60 ms of `plans`). It still ends only on a
                                // round where no place gains
                                // - grown there only while energy is still short by that place: once the shortage moved
                                // on, the next copy belongs where it now is (the round above), not in this run
                                let mut q = p;
                                while cur.2.is_some_and(|s| s <= q + 1) {
                                    let mut o = order.clone();
                                    o.insert(q + 1, m);
                                    *resume.borrow_mut() = Some((
                                        rec.clone().unwrap_or_else(|| std::rc::Rc::new(Default::default())),
                                        q + 1,
                                    ));
                                    rec_out.borrow_mut().take();
                                    match eval(&o).filter(|r| r.0 < cur.0) {
                                        Some(r) => {
                                            order = o;
                                            cur = r;
                                            rec = rec_out.borrow_mut().take();
                                            q += 1;
                                        }
                                        None => break,
                                    }
                                }
                            }
                            None => break,
                        }
                    }
                    let extra = order.len()
                        - order
                            .iter()
                            .enumerate()
                            .filter(|(k, m)| !order[..*k].contains(m))
                            .count();
                    if full.as_ref().is_none_or(|b| cur.0 < b.0) {
                        full = Some((cur.0, order.clone()));
                    }
                    tried.push((order[0], cur.0, format!("e+{extra} ") + &cur.1));
                }
                // the lab's step and the energy before it, searched together: the lab at each step after the best other
                // first, energy put before it while each copy gains, to the first step that loses. Searched one after the
                // other, the lab's step was set with no energy before it, where a lab after extractors stalls and reads
                // low at every early step, and the copies then went around a lab put 11th (v1a42 f=1, probed: extractor,
                // extractor, Solar x3, lab at 73 s `got=402920 b2`, never played, against `lab0 got=346533` chosen and
                // `mex: lab10 b0 got=249173`; in the game the plant at 0:22 on one extractor, 4.3 metal a second to 2:02;
                // the 3 same-map winners' plants at 70-82 s after 3 extractors and 2 energy). A few runs a step, for
                // every first alike: run for the best other first alone, that first won by the search it alone was given
                // (sim op2 f=346: `radar:got=97494[e+6 lab8 b3]` against `mex:got=69309[e+5 lab12 b0]`, a Radar Tower at
                // 0:11 and the second extractor at 1:17)
                if let (Some(l), Some(en)) = (lab_m, e0) {
                    let before = asked.get();
                    for &f0 in heads.iter().filter(|&&f0| f0 != l) {
                        let len = best.iter().filter(|&&m| m != f0 && m != l).count();
                        let mut last: Option<f32> = None;
                        for at in 0..=len {
                            let mut o = plan(f0, Some(at), false);
                            let Some(p) = o.iter().position(|&m| m == l) else { break };
                            *resume.borrow_mut() = None;
                            let Some(mut cur) = eval(&o) else { break };
                            // a copy only while energy runs short in the run (the lab's own draw and its units' show
                            // after its place, so the place is not asked): where it never does, a copy buys nothing
                            // and is not run (gate, v1a04 26:00: 178 runs in one search, a 51 ms frame)
                            let mut p = p;
                            while cur.2.is_some() {
                                let mut o2 = o.clone();
                                o2.insert(p, en);
                                *resume.borrow_mut() = None;
                                match eval(&o2).filter(|r| r.0 < cur.0) {
                                    Some(r) => {
                                        o = o2;
                                        cur = r;
                                        p += 1;
                                    }
                                    None => break,
                                }
                            }
                            let extra = o.len() - o.iter().enumerate().filter(|(k, m)| !o[..*k].contains(m)).count();
                            tried.push((o[0], cur.0, format!("e+{extra} (lab with its energy) ") + &cur.1));
                            if full.as_ref().is_none_or(|b| cur.0 < b.0) {
                                full = Some((cur.0, o));
                            }
                            if last.is_some_and(|b| cur.0 >= b) {
                                break;
                            }
                            last = Some(cur.0);
                        }
                    }
                    asked_joint.set(asked.get() - before);
                }
                // the lab a step at a time through the best order with its energy copies, while each step gains: its
                // step was searched before the copies, against one Solar, where the lab second wins; the copies then
                // went after it (gate19 f=1, extractor first with its energy beside it: extractor, lab, Solar x3 at
                // `got=532935`, against `561235` for extractor, extractor, Solar x4, lab in the same run). Each step is
                // one run, and the climb ends at the first that loses.
                // Which lab the site holds is the plan's to choose, each lab of the site climbing its own step: kept by
                // its value alone, the Hovercraft Platform took the site (sim op110 f=1006: `armvp v=7401 t=25 under
                // armhp v=9460`; its constructor's first job 3448 against the Construction Vehicle's 2505, its Skater 77
                // against the Rover's 297, while the 58 s it held the commander against 25 s and the raid it met showed
                // only in the plan). Played only at the step the kept lab climbed to, the other lab lost there: vs110
                // f=1, the Bot Lab 5th (`e+2 armlab lab4`) after one extractor, where the Vehicle Plant's step is after a
                // second (sim op111 f=1006 replanned: extractor, then `armvp` at 1:07; the 3 same-map winners' plants
                // at 1:09-1:21 after 2-3 extractors). A few runs a lab of the site
                if let (Some(l), Some((bv0, bo0))) = (lab_m, full.clone()) {
                    if bo0[0] != l {
                        let mut kinds: Vec<Option<usize>> =
                            std::iter::once(None).chain(alts.iter().filter(|a| a.0 == live[l]).map(|a| Some(a.1))).collect();
                        // the kind chosen at an earlier look is carried out while their kinds are the ones it was chosen
                        // against: only its step is climbed again. Tried afresh each look, the plans' near ties flipped
                        // it - sim gateM: Vehicle Plant at f=1, Hovercraft Platform at f=361, Bot Lab at f=3541 and
                        // built at 2:40 (owner, 2026-12-11: "I GAVE YOU CLEAR RULES ON HOW TO PICK THE MOTHERFUCKING
                        // LAB"; CLAUDE.md: a decision tree keeps its branch until something happens that it did not
                        // expect). A kind of theirs not seen before is that: the trial runs again
                        let sig = self.their_kinds_sig();
                        let kind_def = |k: &Option<usize>| k.map_or(jobs[live[l]].def, |out| jobs[out].def);
                        let kept_kind = self.lab_kind.get().filter(|&(kd, ks)| ks == sig && kinds.iter().any(|k| kind_def(k) == kd));
                        if let Some((kd, _)) = kept_kind {
                            kinds.retain(|k| kind_def(k) == kd);
                        }
                        let mut won: Option<(f32, Vec<usize>, Option<usize>)> = None;
                        // each kind's result, logged once the trial ends (below)
                        let mut kind_log: Vec<String> = Vec::new();
                        for kind in kinds {
                            lab_as.set(kind.map(|out| (l, jobs[out].def)));
                            flows_kept.borrow_mut().clear();
                            let mut bv = bv0;
                            let mut bo = bo0.clone();
                            // the kept plan's own terms (`made=`, `x=`, `spill=`), logged with it: the line read `got=264993[e+6
                            // armlab at 5 (lab kind)]` and why Solars x5 beat the extractor first 16 times over was not in the
                            // log (vs113 f=301; the extractor at 1176,3336 left 16th, the 2nd extractor at 4:02)
                            let mut bn = String::new();
                            if kind.is_some() {
                                *resume.borrow_mut() = None;
                                rec_out.borrow_mut().take();
                                match eval(&bo) {
                                    Some(r) => {
                                        bv = r.0;
                                        bn = r.1;
                                    }
                                    None => {
                                        lab_as.set(None);
                                        flows_kept.borrow_mut().clear();
                                        continue;
                                    }
                                }
                            }
                            // later, a step at a time while each gains; earlier, through every energy job before it
                            // even past a step that loses, and only then to the first loss: the copies went in just before
                            // the lab (where energy first fell short) and the lab's worth over them is not one slope. Ended
                            // at the first loss, the lab stayed behind six Solars whatever the steps beyond paid (vs113
                            // tape in memory, f=196: the lab's steps at `e+0` read 96122, 95946, 96234 from the 1st to the
                            // 3rd; with its copies the plan kept extractor, Solar x6, Bot Lab at 1:32, the constructor at
                            // 2:37; the 3 same-map winners: 2 energy before the plant at 1:09-1:21). One run a copy
                            for dir in [1isize, -1] {
                                let mut probe = bo.clone();
                                while let Some(p) = probe.iter().position(|&m| m == l) {
                                    let q = p as isize + dir;
                                    if q < 1 || q as usize >= probe.len() {
                                        break;
                                    }
                                    let past_energy = dir < 0 && jobs[live[probe[q as usize]]].what == "energy";
                                    probe.swap(p, q as usize);
                                    *resume.borrow_mut() = None;
                                    rec_out.borrow_mut().take();
                                    match eval(&probe) {
                                        Some(r) if r.0 < bv => {
                                            bv = r.0;
                                            bn = r.1.clone();
                                            bo = probe.clone();
                                            let extra = bo.len() - bo.iter().enumerate().filter(|(k, m)| !bo[..*k].contains(m)).count();
                                            let name = kind.and_then(|out| self.def(jobs[out].def)).map_or(String::new(), |d| format!("{} ", d.name));
                                            tried.push((bo[0], bv, format!("e+{extra} {name}") + &r.1));
                                        }
                                        Some(_) if past_energy => {}
                                        _ => break,
                                    }
                                }
                            }
                            lab_as.set(None);
                            flows_kept.borrow_mut().clear();
                            // (the kept kind's terms are one more run, its state cleared after it as before it: logging changes
                            // no decision)
                            // every kind's best after its climb, the kept one and the losers alike: the line showed only
                            // the kind that won, and why the Bot Lab took the Vehicle Plant's site (sim gateB f=346, after
                            // the paralyzer left `dps_reach`) could not be read (owner, 2026-12-01: "always have feedback")
                            kind_log.push(format!(
                                "{}:{:.0}@{}[{}]",
                                self.def(kind.map_or(jobs[live[l]].def, |out| jobs[out].def)).map_or("?", |d| d.name.as_str()),
                                -bv,
                                bo.iter().position(|&m| m == l).unwrap_or(0),
                                if bn.is_empty() { *resume.borrow_mut() = None; rec_out.borrow_mut().take(); let t = eval(&bo).map_or("kept".to_string(), |r| r.1.split(' ').filter(|w| ["made=", "v=", "x=", "spill=", "b"].iter().any(|k| w.starts_with(k))).collect::<Vec<_>>().join(" ")); *resume.borrow_mut() = None; rec_out.borrow_mut().take(); flows_kept.borrow_mut().clear(); t } else { bn.split(' ').filter(|w| ["made=", "v=", "x=", "spill=", "b"].iter().any(|k| w.starts_with(k))).collect::<Vec<_>>().join(" ") }
                            ));
                            if let Some(out) = kind.filter(|_| bv < bv0) {
                                let extra = bo.len() - bo.iter().enumerate().filter(|(k, m)| !bo[..*k].contains(m)).count();
                                let name = self.def(jobs[out].def).map_or("?", |d| d.name.as_str());
                                let at = bo.iter().position(|&m| m == l).unwrap_or(0);
                                tried.push((bo[0], bv, format!("e+{extra} {name} at {at} (lab kind) ") + &bn));
                            }
                            if won.as_ref().is_none_or(|w| bv < w.0) {
                                won = Some((bv, bo, kind));
                            }
                        }
                        g.log(&format!(
                            "[ANV-ORDER] f={} u={bid} lab kinds{}: {}",
                            g.frame,
                            if kept_kind.is_some() { " (kept)" } else { "" },
                            kind_log.join(" ")
                        ));
                        if let Some((bv, bo, kind)) = won {
                            // the kind decided, kept for the next looks (above)
                            self.lab_kind.set(Some((kind_def(&kind), sig)));
                            lab_swap = kind.map(|out| (l, out));
                            if bv < bv0 {
                                full = Some((bv, bo));
                            }
                        }
                    }
                }
                // the best order's head, each job up to one past the lab's place moved to each earlier place while a move
                // gains (the first gain taken, then again from the front): every first was given its own rest of the order,
                // so the winner rested on rests the others never had (sim gate f=346: the Solar first won at `got=131070`
                // with `e+14 lab4`, the extractor first at `got=122211` with only `e+7 lab8`; the Comet Catcher winners:
                // extractor, extractor, then energy, the plant at 1:09-1:21 on 9 metal a second, ours at 1:06 on 4).
                // Neighbour swaps alone never moved the extractor past the lab before it. One run a move.
                // Each move is weighed with the lab kind the trial above chose, as the best it is set against was: weighed
                // with the site's first kind instead, no move could beat a best earned with another lab (sim gate on the
                // v1a35 tape, f=1: the Solar first at got=70994 with the Bot Lab, the extractor first at 48727 with the
                // Vehicle Plant; ours kept Solar, lab, Solar, Solar and the first extractor at 2:51, the 3 same-map winners
                // extractors at 0:09 and 0:16)
                if let Some((mut bv, mut bo)) = full.clone() {
                    lab_as.set(lab_swap.map(|(l, out)| (l, jobs[out].def)));
                    flows_kept.borrow_mut().clear();
                    let end = lab_m.and_then(|l| bo.iter().position(|&m| m == l)).map_or(0, |p| (p + 1).min(bo.len().saturating_sub(1)));
                    // the head ends where the run does: past the last job a builder reaches by the horizon the order is the
                    // order search's own, which weighed each of those jobs' places already; the first of each kind out
                    // there is still tried below. With a lab no builder reaches, standing last, "up to the lab" was the whole list (v1a42 f=16936: the
                    // lab 47th of 48, 12 jobs done by the horizon, 835 plans and a 42 ms frame)
                    let reach_of = |o: &[usize]| -> usize {
                        let key: Vec<(i32, u32, u32)> = o
                            .iter()
                            .map(|&m| {
                                let j = &jobs[live[m]];
                                (def_of(m), j.pos.x.to_bits(), j.pos.z.to_bits())
                            })
                            .collect();
                        self.plan_reach.borrow().iter().take_while(|x| *x.0 < key.len()).find(|(&k, by)| by.contains_key(&key[..k])).map_or(key.len(), |x| *x.0)
                    };
                    'moves: loop {
                        let end = end.min(reach_of(&bo));
                        // the places tried: up to one past the lab, and the first job of each kind past it (a kind's
                        // later jobs follow its first): the extractor four places down was never tried before the lab
                        // (sim gk1 on the v1a35 tape, f=1: `energy > lab > energy > energy > mex`, the lab at 1)
                        // - the first of each kind past it, whatever stands before it: with an extractor at the front
                        // the second, 7th behind the lab, was no "first", and extractor, extractor, Solars, lab was never
                        // played (sims tw6-13 f=2: one extractor before the plant, 4.3 metal a second at 1:00; the 3
                        // same-map winners three extractors by 0:52 and 8.9)
                        // (every job reached by the horizon tried, not only a kind's first, was played on BARb_det seeds 0-3
                        // as fr_0-3 and won none, against 2 wins at 19:50 and 27:39 for this: the third extractor still
                        // stood after the lab and the army at 4:00 was 21 metal against 314 (fr_3, lost at 27:56))
                        let mut from: Vec<usize> = (1..=end).collect();
                        for p in end + 1..bo.len() {
                            let w = jobs[live[bo[p]]].what;
                            if !bo[end + 1..p].iter().any(|&m| jobs[live[m]].what == w) {
                                from.push(p);
                            }
                        }
                        for p in from {
                            for q in 0..p {
                                if bo[q] == bo[p] || bo[..p].contains(&bo[p]) {
                                    continue;
                                }
                                let mut o = bo.clone();
                                let m = o.remove(p);
                                o.insert(q, m);
                                *resume.borrow_mut() = None;
                                rec_out.borrow_mut().take();
                                let got = eval(&o);
                                // a kind's first job tried first and losing: its terms beside the best's, so why it lost
                                // is in the log (sim gk1: the extractor first never shown against the Solar first)
                                if q == 0 && p > end {
                                    if let Some(r) = got.as_ref().filter(|r| r.0 >= bv) {
                                        g.log(&format!("[ANV-ORDER] f={} u={bid} {} first lost: got={:.0}[{}] against {:.0}", g.frame, jobs[live[m]].what, -r.0, r.1, -bv));
                                    }
                                }
                                if let Some(r) = got.filter(|r| r.0 < bv) {
                                    bv = r.0;
                                    bo = o;
                                    let extra = bo.len() - bo.iter().enumerate().filter(|(i, m)| !bo[..*i].contains(m)).count();
                                    tried.push((bo[0], bv, format!("e+{extra} (moved {p} to {q}) ") + &r.1));
                                    continue 'moves;
                                }
                            }
                        }
                        break;
                    }
                    lab_as.set(None);
                    flows_kept.borrow_mut().clear();
                    full = Some((bv, bo));
                }
                // cut short: the plans played so far are kept, the search goes on next frame
                if self.budget.cut() {
                    self.search_end(bid, "cut.plans");
                    return;
                }
                if let Some(&(f0, _, _)) = tried.iter().min_by(|a, b| a.1.total_cmp(&b.1)) {
                    // the best plan for each first job
                    let mut tops: Vec<&(usize, f32, String)> = Vec::new();
                    for t in &tried {
                        match tops.iter_mut().find(|x| x.0 == t.0) {
                            Some(x) => {
                                if t.1 < x.1 {
                                    *x = t;
                                }
                            }
                            None => tops.push(t),
                        }
                    }
                    let shown: Vec<String> = tops
                        .iter()
                        .map(|(f, v, d)| {
                            format!(
                                "{}@{:.0},{:.0}:got={:.0}[{d}]",
                                jobs[live[*f]].what, jobs[live[*f]].pos.x, jobs[live[*f]].pos.z, -v
                            )
                        })
                        .collect();
                    g.log(&format!(
                        "[ANV-ORDER] f={} u={bid} sim h={h:.0} army_from={army_from:.0}/{army_after:.0} raid_at={raid_at:.0} com={com_m:.0}[{}] turn_at={turn_at:.0} asked={}/{} {} -> {} | from {}",
                        g.frame,
                        com_vs.map_or(String::from("-"), |(_, c, r)| format!(
                            "{} dps={:.1} hp={:.0} | {} dps={:.1} hp={:.0} m={:.0}",
                            c.name, self.dps_vs(c, &[(r.id, 1.0)]), c.health,
                            r.name, self.dps_vs(r, &[(c.id, 1.0)]), r.health, r.cost_m
                        )),
                        asked.get(),
                        asked_joint.get(),
                        shown.join(" "),
                        jobs[live[f0]].what,
                        base.line()
                    ));
                    lead = live[f0];
                    searched = true;
                    match full.filter(|(_, o)| o.first() == Some(&f0)) {
                        Some((v, o)) => {
                            order = o;
                            won_pace = paces.borrow().get(&v.to_bits()).copied();
                        }
                        // the lab kind was chosen on the full order: on another, the kept lab stands
                        None => lab_swap = None,
                    }
                }
            }
            // the site's lab as the plan chose it, for the plan carried out and its record
            if let Some((l, out)) = lab_swap {
                if lead == live[l] {
                    lead = out;
                }
                live[l] = out;
            }
            // the search's inputs and answer: the best order in full and its cost, against the best order that starts with
            // the ratio leader (rs142: no `first` at f=0 and the commander walked to the corner again, while the four jobs
            // shown in the pick put the middle extractor first; the pick shows only the top jobs, so the log could not
            // tell which others the order weighed)
            if n > 1 {
                {
                    // ratio_first: the order by value per second alone, before the walks moved any job
                    let lead0 = held_back(&(0..n).collect::<Vec<_>>(), &walk);
                    let names: Vec<String> = order
                        .iter()
                        .map(|&m| {
                            format!(
                                "{}@{:.0},{:.0}(v={:.0} b={:.0} w={:.0})",
                                jobs[live[m]].what,
                                jobs[live[m]].pos.x,
                                jobs[live[m]].pos.z,
                                val[m],
                                build[m],
                                own[m]
                            )
                        })
                        .collect();
                    g.log(&format!(
                        "[ANV-ORDER] f={} u={bid} n={n} best={cur:.0} ratio_first={lead0:.0} order {}{}",
                        g.frame,
                        names.join(" > "),
                        if shadowed.is_empty() { String::new() } else { format!(" | shadowed: {}", shadowed.join(" ; ")) }
                    ));
                    // the lab in our best order while we have none: walks and builds up to it, in order
                    let no_lab = !self
                        .world
                        .own
                        .values()
                        .any(|o| self.def(o.def).is_some_and(|d| d.factory && !d.mobile));
                    if no_lab {
                        // (an order with no lab in it puts theirs no sooner than its end: the clock must exist once a
                        // plan does, or `their_first` would read no raid for good)
                        // when the plan's own run has its lab done, the economy it forecasts paying for it: summed from
                        // the walks and the build times alone, the lab stood where no store could pay for it, and their
                        // first fighter, read from it, came at 1:05 while the plan's own lab was done at 1:56 (sim gateO
                        // f=361: `their first fighter at 65 s`, the plan's lab `116`; every extractor read unheld from
                        // 1:30, a Sentry paired with each, the plant built at 2:44; the same-map winners' first Rovers
                        // at 1:24-1:50). The walk-and-build sum only where the run was not kept
                        let mut at = seconds(g.frame);
                        // and the seconds of it walked: how far their commander can be from its start when it lays
                        // its lab (`their_lab_walk`)
                        let mut walked = 0.0f32;
                        let mut prev: Option<usize> = None;
                        for &m in &order {
                            let w = prev.map_or(own[m], |k| walk[k][m]);
                            walked += w;
                            at += w + build[m];
                            prev = Some(m);
                            if self.def(jobs[live[m]].def).is_some_and(|d| d.factory) {
                                break;
                            }
                        }
                        if let Some(done) = won_pace.map(|w| w.2).filter(|d| d.is_finite()) {
                            at = seconds(g.frame) + done;
                        }
                        if self.plan_lab.get().is_none() {
                            self.plan_lab_first.set(Some(g.frame));
                        }
                        self.plan_lab.set(Some(at));
                        self.plan_walk.set(Some(walked));
                        if let Some((p, ..)) = won_pace {
                            self.plan_pace.set(Some(p));
                        }
                    }
                    // the army the plan's labs make, planned and standing, for the spots a constructor would take
                    // (`plan_held`): kept from the won plan whether or not a lab stands. Set only before the first lab,
                    // it kept that plan's turn to the army (4:11) after the plant stood and was making Rovers (sim gateP
                    // f=4411: `from=251 ours=0`)
                    if let Some((p, from, _, sp)) = won_pace {
                        let now = seconds(g.frame);
                        self.plan_army.set(Some((now + from, p, sp, now)));
                        // told, so that it is closed with the fighters the labs made (`tools/army_close.py`): every spot's
                        // hold reads it (`plan_held`), and it was said nowhere
                        g.log(&format!("[ANV-PLANARMY] f={} from={:.0} pace={p:.3} stand={sp:.3}", g.frame, now + from));
                    }
                }
            }
            // a plan is carried out: the job the last plan put next goes next while it is still offered. Each pick
            // weighed again put one more cheap job before the lab, the plans within 1-3% of each other, and the lab
            // that led every order from 0:17 on came at 4:27 (rs176: `lab@2384,1408 v=7018` second at f=510, 855,
            // 1410, 2145, 2490, 2775, 3105, each time after a Solar, a Tidal or a converter `first`)
            if let Some((pd, pp)) = self.plan_next.remove(&bid).filter(|_| !searched) {
                let r = self
                    .def(pd)
                    .map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
                // - while the fresh search still has it in its best order: a plan it dropped is a plan that changed,
                // not one more cheap job put before it (rs207 f=8970: the search put a Construction Turret first and
                // left the second Bot Lab out, `nano@2312,1416(v=7203) > convert > mex`, and the lab planned 15 frames
                // earlier went first anyway; two labs and no turret against BARb's one and a turret)
                let kept = (!order.is_empty()).then(|| order.clone()).is_some_and(|o| {
                    o.iter()
                        .any(|&m| jobs[live[m]].def == pd && jobs[live[m]].pos.d2(&pp) <= r)
                });
                if let Some(i) = jobs
                    .iter()
                    .position(|j| j.def == pd && j.pos.d2(&pp) <= r && !self.is_late(bid, j.def))
                    .filter(|_| kept)
                {
                    if i != lead {
                        g.log(&format!(
                            "[ANV-ORDER] f={} u={bid} {}@{:.0},{:.0} next as planned",
                            g.frame, jobs[i].what, jobs[i].pos.x, jobs[i].pos.z
                        ));
                        lead = i;
                    }
                }
            }
            // one site's labs, the kept one waiting for energy and nothing else in the order: the best job that does not wait
            if jobs.get(lead).is_some_and(|j| self.is_late(bid, j.def)) {
                if let Some(i) = jobs.iter().position(|j| j.value > 0.0 && !self.is_late(bid, j.def)) {
                    lead = i;
                }
            }
            // the lead is ordered at once, its energy asked of the side's one decision from the second the builder stands at
            // its site (`issue_job_as`, the same walk): one that decision refuses gives way to the best job it pays. Later
            // jobs of the order are asked as they come up, the economy then theirs. The search's own run let the Energy
            // Converter lead, the order held it `28 short at 38 s` and the commander stood with nothing to do (sim yk4
            // f=7084, the idle stop at 3:59; a Construction Vehicle's extractor `114 short at 29 s`, yk0 f=8088). Asked of
            // every job the pick weighs, the Vehicle Plant planned after a Solar was out of the order and four extractors
            // went up first (sims yl0-4, the opening stop at 1:12)
            let unpaid = |j: &Pick| -> bool {
                let Some((d, b, at)) = self.def(j.def).filter(|d| d.cost_e > 0.0).zip(self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|b| (b, o.pos)))).map(|(d, (b, at))| (d, b, at)) else {
                    return false;
                };
                let walk = self.walk_own(b, at, j.pos, b.build_distance);
                let secs = self.frame_secs(b, d, j.pos);
                self.e_decide(g, bid, d.id, walk, 0.0, secs, d.cost_e, self.e_stands(g, d), false).is_some()
            };
            if jobs.get(lead).is_some_and(|j| unpaid(j)) {
                if let Some(i) = jobs.iter().position(|j| j.value > 0.0 && !self.is_late(bid, j.def) && !unpaid(j)) {
                    g.log(&format!(
                        "[ANV-ORDER] f={} u={bid} {} first: {} waits on energy from its site",
                        g.frame, jobs[i].what, jobs[lead].what
                    ));
                    lead = i;
                }
            }
            let planned = (!order.is_empty())
                .then(|| order.clone())
                .and_then(|o| o.into_iter().map(|m| live[m]).find(|&i| i != lead))
                .map(|i| (jobs[i].def, jobs[i].pos));
            match planned {
                Some(x) => {
                    self.plan_next.insert(bid, x);
                }
                None => {
                    self.plan_next.remove(&bid);
                }
            }
            // the plan: the rest of the best order after the lead, each job at the site it goes up from the one before
            if let Some(lk) = live.iter().position(|&i| i == lead) {
                // the builder's def held apart from self: the steps asked below go through self's walk cache
                let bd = &bd_own;
                let mut prev = lk;
                let mut t = jobs[lead].busy;
                let mut seq = std::collections::VecDeque::new();
                // the lead alone leaves the order: its copies (an energy building again, `e+N`) stay, as the search
                // priced them. Taken out with every index equal to the lead's, the copies went too, and the plan carried
                // out was not the plan weighed (gate12 f=1: 5 Solars then the lab weighed, 1 Solar then the lab built,
                // the lab at 0:31 on 1 Solar's energy, metal income 3.1 at 1:00 against the winners' 8.9)
                let at_lead = order.iter().position(|&m| m == lk);
                for (_, &m) in order.iter().enumerate().filter(|&(k, _)| Some(k) != at_lead) {
                    let mut j = jobs[live[m]].clone();
                    // a copy (the same job again, `e+N`) goes up beside the one before, from the same stand, with no walk,
                    // as the search priced it (`a == b` is 0 there). The table's own diagonal is never filled: read
                    // through it, every copy was planned at (0,0) with a walk asked to the map's corner, and the plan
                    // was thrown away as "its next site can't be built" when it came up (gate15 replayed, 19:00-21:00:
                    // 22 of 52 plans let go, `armsolar at 0,0`). Its site is the engine's when it is issued, the one
                    // before it standing by then (`follow_plan`)
                    let w = if prev == m {
                        j.pos = seq.back().map_or(jobs[live[prev]].pos, |x: &(Pick, bool)| x.0.pos);
                        0.0
                    } else {
                        j.pos = place!(to_at, prev, m);
                        // a step the search's order didn't take (the lead taken out of it) is asked here: the plan
                        // follows engine walks, never a straight line
                        if !known[prev][m] {
                            walk[prev][m] = self.travel_secs(g, bd, jobs[live[prev]].pos, to_at[prev][m]);
                            known[prev][m] = true;
                        }
                        walk[prev][m]
                    };
                    if prev != m && back!(prev, m).is_some() {
                        g.log(&format!(
                            "[ANV-STAND] f={} u={bid} {} back to its site {:.0},{:.0} after {:.0},{:.0} walk={w:.0}",
                            g.frame, j.what, j.pos.x, j.pos.z, jobs[live[prev]].pos.x, jobs[live[prev]].pos.z
                        ));
                    }
                    j.busy = w + build[m];
                    t += j.busy;
                    let safe = self.foe_reach(g, j.pos) >= t;
                    seq.push_back((j, safe));
                    prev = m;
                }
                new_plan = (!seq.is_empty()).then_some(seq);
                let key: Vec<(i32, u32, u32)> = order
                    .iter()
                    .map(|&m| {
                        let j = &jobs[live[m]];
                        (j.def, j.pos.x.to_bits(), j.pos.z.to_bits())
                    })
                    .collect();
                new_path = self.plan_paths.borrow().get(&key).cloned();
            }
            if lead > 0 {
                let j = jobs.remove(lead);
                g.log(&format!(
                    "[ANV-ORDER] f={} u={bid} {}@{:.0},{:.0} first: the others wait least after it",
                    g.frame, j.what, j.pos.x, j.pos.z
                ));
                jobs.insert(0, j);
            }
        }
        // a wreck worth more a second of the builder's time than the job that leads goes first (the jobs are ranked
        // by value a second busy, and so is the wreck)
        let lead_rate = jobs
            .iter()
            .find(|j| j.value > 0.0)
            .map(|j| (j.value / j.busy.max(f32::EPSILON), j.what));
        // a decision carried out is not weighed again by its value: the value said where, and reads nothing (it stood
        // below nothing), so every wreck and every lab to help outbid it and the decision was dropped a second way.
        // v1a37: 281 carried out, 85 followed by `[ANV-RECLAIM] ... over <kind> rate=0.0` and 87 by `[ANV-ASSIST] ...
        // over the lead v=0`; the second lab carried out 11 times at 25:11-26:02 (`carried out: armlab@1328,2320
        // v=-6603`, then `u=38 lab #24536 v=171 over the lead v=0`) and never begun, 9,779 metal thrown away
        let carried = self.carried_now.get();
        let start = self.world.own.get(&bid).map(|o| o.pos);
        // the wreck is set against the lead now and, kept as the plan's (`wreck_rate`), against each paying job of the
        // plan as it comes up (`follow_plan`): what it must beat is the least of them a second. No lead: any wreck goes
        let floor = lead_rate.map_or(0.0, |(lr, _)| {
            new_plan
                .iter()
                .flatten()
                .filter(|j| j.0.value > f32::MIN_POSITIVE)
                .map(|j| j.0.value / j.0.busy.max(f32::EPSILON))
                .fold(lr, f32::min)
        });
        // - and a wreck worth nothing is no work: reclaimed, it ends at once, the builder is idle again and the round picks
        //   the same wreck. In the 4v4 on 2026-12-20, stalled for energy and every build waiting, Construction Vehicle
        //   #15507 was sent to feature 27727 at (6932,4078) `v=0 t=1 ... over nothing pays` every 15-20 frames: 1,764
        //   churn lines of the game's 15,247. With nothing that pays, the builder waits for the event that changes it
        let wreck = start
            .filter(|_| !carried)
            .and_then(|at| self.reclaim_best(g, &eco, bid, at, 0.0, &[], floor))
            .filter(|w| w.2 > 0.0);
        stop!("cut.wrecks");
        // none over the floor keeps the floor as the most a wreck pays: a job paired in below it (`pair_job`'s tower)
        // then asks the wrecks again in full when it comes up, as one under a wreck's rate did
        let wreck_rate = wreck.as_ref().map(|x| x.2 / x.3.max(f32::EPSILON)).or((floor > 0.0 && !carried).then_some(floor));
        if let Some((f, p, v, busy, note, raise)) = wreck {
            let rate = v / busy.max(f32::EPSILON);
            if lead_rate.is_none_or(|(lr, _)| rate > lr) {
                let (spent, left) = self.reclaim_run(g, &eco, bid, (f, p, v, busy, note, raise), lead_rate);
                // the order searched is kept, to begin when the wrecks are in: it was searched for the economy as it
                // stands, and the wrecks only add metal to it. Thrown away, the same builder searched it all again after
                // each wreck (gate06 replayed, 24:00-25:00: u=5175 four searches of 237-431 economy runs in 120 frames,
                // each ended "reclaim", the slowest frames of the game)
                if let (Some(mut seq), Some(lead)) = (new_plan, jobs.iter().find(|j| j.value > 0.0)) {
                    let safe = self.foe_reach(g, lead.pos) >= spent + lead.busy;
                    seq.push_front((lead.clone(), safe));
                    self.keep_plan(g, &eco, bid, seq, new_path, left, g.frame + (spent * FPS) as i32);
                }
                self.search_end(bid, "reclaim");
                return;
            }
        }
        if helping && !jobs.iter().any(|j| j.value > 0.0) {
            if let Some(o) = self.world.own.get_mut(&bid) {
                if matches!(o.job, Job::Assist(_) | Job::Repair(_)) {
                    o.job_frame = g.frame;
                } else {
                    // on an order that is no job of ours (a guard, a walk): weighed, and nothing came up
                    self.found_nothing.insert(bid, g.frame);
                }
            }
            self.search_end(bid, "helping");
            return;
        }
        // the top three, then the best of each other kind (why a kind lost is in its line)
        let mut shown: Vec<&Pick> = jobs.iter().take(3).collect();
        for j in &jobs {
            if !shown.iter().any(|s| s.what == j.what) {
                shown.push(j);
            }
        }
        let top: Vec<String> = shown
            .iter()
            .map(|j| {
                format!(
                    "{}:{}@{:.0},{:.0} v={:.0} t={:.0}{}",
                    j.what,
                    self.def(j.def).map(|d| d.name.as_str()).unwrap_or("?"),
                    j.pos.x,
                    j.pos.z,
                    j.value,
                    j.busy,
                    j.note
                )
            })
            .collect();
        g.log(&format!(
            "[ANV-PICK] f={} u={} H={:.0} pM={:.2}[{}] pE={:.3} dem={:.1}/{:.1} upkeep={:.1} mInc={:.1} mFull={:.1} spend={:.1} room={:.0} nosite={} | {}",
            g.frame, bid, self.horizon(g), eco.p_m,
            { let w = eco.m_why; format!("bind={:.2}/{:.0}s next={:.2}/{:.0}s cut={:.2}", w.0, w.1, w.3, w.2, w.4) },
            eco.p_e, eco.dem_m, eco.dem_e, eco.e_upkeep, eco.m_inc, eco.m_full, eco.spend_m, eco.m_sto - eco.m_cur,
            self.site_miss.borrow().iter().filter_map(|&i| self.def(i).map(|d| d.name.clone())).collect::<Vec<_>>().join(","), top.join(" | ")
        ));
        // the builder's time at a producing lab against the job that leads, over the same seconds: what its build power
        // adds there, from what nothing else spends (`assist_lab`); with no job paying, over the horizon
        let lead = jobs.iter().find(|j| j.value > 0.0).map(|j| (j.value, j.busy));
        // a help refused for a carried job, kept for the job's energy answer: held on energy with no job of its plan in
        // its place, the builder goes to the lab (`issue_job`)
        let mut spare = None;
        {
            let window = lead.map_or(self.horizon(g), |l| l.1);
            let help = self.assist_lab(g, &eco, bid, window, jobs.iter().find(|j| j.value > 0.0), &jobs, false);
            stop!("cut.help");
            if let Some(help) = help {
                // one that only finishes a constructor puts the job it was to do off by seconds, so it goes before a
                // carried one too: the plan made while the store could not pay the help went on to its extractor
                if help.short <= 0.0 && (!carried || help.ctor) && (lead.is_none() || help.over > 0.0) {
                    self.give_help(g, bid, &help, lead);
                    self.search_end(bid, "assist");
                    return;
                }
                let super::jobs::nano::LabHelp { lab, v, note, .. } = &help;
                // and a help refused, with its inputs: logged only when taken, the commander never boosting the plant's
                // first constructor left no line saying why (sim gateR 2:33, the boost stop gate)
                if *v > 0.0 {
                    g.log(&format!(
                        "[ANV-ASSIST] f={} u={bid} lab #{lab} v={v:.0} under the lead {}{} {note}",
                        g.frame,
                        lead.map_or("none".to_string(), |l| format!("v={:.0} t={:.0}", l.0, l.1)),
                        if carried { " (carried)" } else { "" }
                    ));
                }
                if help.short <= 0.0 && help.v > 0.0 {
                    spare = Some(help);
                }
            }
        }
        // a decided job is taken at its best site: the decision said whether (`decided`), the value only where
        // with none paying alone (an extractor before its energy: `v=-23` at 0:00, sim dbg), the decided kind at its
        // nearest site, as a player sent for an extractor takes the closest open spot: its best value then was a far
        // spot that kept nothing (`kept=0`, v=0, 148 s from our start at their base, sim dec12c)
        let decided = self.decided_now.get();
        // a decided kind with no job paying is still a shortage to answer, and a frame of ours already going up that makes
        // more of it per metal answers it better than one more of the kinds this builder can start: a player puts the
        // tier-1 constructors on the Fusion going up, not on Solars beside it (v1a26 25:00-30:00: 91 Solar picks, 253
        // of the game's 413 at `v<0` taken by the decision, `mInc=169` and the Advanced Solars and Fusions going up at
        // home). The yield per metal from the defs, both in metal-equivalent: its energy at the energy's price and its metal
        if decided && !jobs.iter().any(|j| j.value > 0.0) {
            let _t = TimeOnDrop::new(self, "assist.frame");
            let ev = self.defs.e_per_m.max(f32::EPSILON);
            let per_m = |d: &Def| (energy_rate(d, g).max(0.0) / ev + d.make_m.max(0.0)) / d.cost_m.max(f32::EPSILON);
            let best_job = jobs.iter().filter_map(|j| self.def(j.def)).map(|d| per_m(d)).fold(0.0f32, f32::max);
            let frame = self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|b| (o, b))).and_then(|(o, b)| {
                self.world
                    .own
                    .values()
                    .filter(|q| !q.done)
                    .filter(|q| self.def(q.def).is_some_and(|qd| !qd.mobile && qd.extracts <= 0.0 && per_m(qd) > best_job))
                    .map(|q| (q.id, self.travel_secs(g, b, o.pos, q.pos), q.def))
                    .filter(|x| x.1.is_finite())
                    // - and only one whose energy the store pays (`frame_short`)
                    .filter(|x| self.frame_short(g, &eco, o, b, x.0, x.1, x.2) <= 0.0)
                    .map(|x| (x.0, x.1))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
            });
            drop(_t);
            stop!("cut.help");
            if let Some((fr, tt)) = frame {
                g.log(&format!(
                    "[ANV-ASSIST] f={} u={bid} frame #{fr} t={tt:.0}: the decided kind yields less per metal ({best_job:.4})",
                    g.frame
                ));
                // a help with no value of its own: the builder only when free or already the job's (`take`)
                if !self.take(g, bid, "job", 0.0) {
                    return;
                }
                if self.chain(g, bid, "job") {
                    g.repair(bid, fr, 0);
                }
                if let Some(o) = self.world.own.get_mut(&bid) {
                    o.job = Job::Assist(fr);
                    o.job_frame = g.frame;
                }
                self.search_end(bid, "assist");
                return;
            }
        }
        let jobs = if decided && !jobs.iter().any(|j| j.value > 0.0) {
            jobs.into_iter().min_by(|a, b| a.busy.total_cmp(&b.busy)).into_iter().collect()
        } else {
            jobs
        };
        let Some(j) = jobs.into_iter().find(|j| decided || j.value > 0.0) else {
            // with no job paying, the nearest lab frame of ours: `job_lab` weighed it at the build power of every builder
            // with no job (`spare`), so the builder that finds none goes there, as a player puts the spare constructors
            // on the advanced lab (vs103: `bp=990` weighed, one builder on the Advanced Bot Lab from 12:00, 81% at 21:00)
            let frame = self.world.own.get(&bid).and_then(|o| {
                let b = self.def(o.def).filter(|b| b.mobile && b.builder)?;
                self.world
                    .own
                    .values()
                    .filter(|q| !q.done)
                    .filter(|q| self.def(q.def).is_some_and(|qd| qd.factory && !qd.mobile))
                    .map(|q| (q.id, self.travel_secs(g, b, o.pos, q.pos), q.pos, q.def))
                    .filter(|x| x.1.is_finite())
                    // only one whose energy the store pays (`frame_short`): this help has no value to set against a stall
                    .filter(|x| self.frame_short(g, &eco, o, b, x.0, x.1, x.3) <= 0.0)
                    // the commander only where the help adds no risk (`help_risk`): this help has no value to set against it
                    .filter(|x| self.help_risk(g, &eco, bid, x.2, crate::game::ORDER_PACE as f32 / FPS) <= 0.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|x| (x.0, x.1))
            });
            stop!("cut.help");
            if let Some((fr, tt)) = frame {
                g.log(&format!("[ANV-ASSIST] f={} u={bid} lab frame #{fr} t={tt:.0}: no job pays", g.frame));
                // a help with no value of its own: the builder only when free or already the job's (`take`)
                if !self.take(g, bid, "job", 0.0) {
                    return;
                }
                if self.chain(g, bid, "job") {
                    g.repair(bid, fr, 0);
                }
                if let Some(o) = self.world.own.get_mut(&bid) {
                    o.job = Job::Assist(fr);
                    o.job_frame = g.frame;
                }
                self.search_end(bid, "assist");
                return;
            }
            // no job pays and no frame to help: a unit of ours that was hit is health to give back, for nothing
            if self.repair_pick(g, &eco, bid) {
                self.search_end(bid, "repair");
                return;
            }
            // nor any health: the nearest builder of ours with a building to put up is guarded, its building done sooner
            // at no cost of its own, as a player sets a spare constructor behind another. The energy store emptying in
            // 15 s, all this one could begin waited on it and a Solar more read below nothing, and it stood with no order
            // 110 from where the Construction Bot #1099 had just been sent to put one up (sim idle6 f=6511-6630, #1295,
            // the idle stop at 3:41). Weighed again like any helper, for a job that pays. The forecast counts it
            // on that building (`sim_state_ix`, the assisting builders)
            let mate = self.world.own.get(&bid).and_then(|o| {
                let b = self.def(o.def).filter(|b| b.mobile && b.builder)?;
                // whether a builder of ours is putting a building up at all: with every other one on a wreck there is none
                // to help, and the builder #7223 (armfark) was left with no order (sim ww6 f=48182-48270, the idle stop
                // at 26:49). Then it helps a lab at work, as the commander does below
                let building = self.world.own.values().any(|q| {
                    q.id != bid
                        && q.done
                        && matches!(q.job, Job::Build { .. })
                        && self.def(q.def).is_some_and(|d| d.mobile && d.builder)
                });
                self.world
                    .own
                    .values()
                    .filter(|q| q.id != bid && q.done && matches!(q.job, Job::Build { .. }))
                    .filter(|q| self.def(q.def).is_some_and(|d| d.mobile && d.builder))
                    // where it builds is where the help stands, not where it walks now
                    .map(|q| (q.id, if let Job::Build { pos, .. } = &q.job { *pos } else { q.pos }, q.pos))
                    // - and for the commander a lab at work too, as it guards one when that pays (`assist_lab`): the
                    // least risk first (`help_risk`), then the least walk. With builders alone to choose from, the one
                    // out by their base was the nearest (sim vw4, above), and with none it would stand with no order
                    .chain(
                        self.world
                            .own
                            .values()
                            .filter(|q| (b.commander || !building) && q.done && g.unit_order_count(q.id) > 0)
                            .filter(|q| self.def(q.def).is_some_and(|d| d.factory && !d.mobile))
                            .map(|q| (q.id, q.pos, q.pos)),
                    )
                    .map(|(q, site, at)| {
                        (q, self.travel_secs(g, b, o.pos, at), self.help_risk(g, &eco, bid, site, crate::game::ORDER_PACE as f32 / FPS))
                    })
                    .filter(|x| x.1.is_finite())
                    // - and for the commander only a help that adds nothing to its risk: the help pays nothing of its own
                    // (no job pays, above), and its death ends the game, so any risk it adds is a loss with no return.
                    // Weighed only after the store's shortfall, the commander guarded Construction Bot #8007 2,800 from
                    // home, followed it on, and was killed by a Toaster at (2838,4393), the game lost at 29:16 with 39,030
                    // metal lost against 27,412 killed (sim shot72 f=52398-52674)
                    // - nor a builder on the move at all: a guard follows its builder to every job it takes next, and the risk
                    // is read only where it builds now. Read so, the commander guarded Construction Bot #6873 at no risk,
                    // followed it to (3944,3125), 3,100 from home, and a Catapult killed it there, the game lost at 26:30
                    // (sim shot73 f=44178-47692). A lab stays where it stands
                    .filter(|x| {
                        !b.commander
                            || (x.2 <= 0.0 && self.world.own.get(&x.0).and_then(|q| self.def(q.def)).is_some_and(|d| !d.mobile))
                    })
                    // the one the store pays first, then the one it is least short for (`help_short`): a help draws its energy
                    // like any job, a lab's units most of all, and a Solar going up draws none. Chosen by risk and walk
                    // alone, the commander the pick had just found no paying job for stayed on the Vehicle Plant at 131
                    // energy a second with two Solars going up beside it (sim cal3_2 f=8101, empty at 4:49)
                    .map(|x| {
                        let what = self.world.own.get(&x.0).and_then(|q| match &q.job {
                            Job::Build { def, .. } => self.def(*def).map(|d| d.cost_e / d.build_time.max(f32::EPSILON)),
                            _ => self.def(q.def).map(|l| self.lab_draw(l).1 / l.build_speed.max(f32::EPSILON)),
                        });
                        let short = self.help_short(g, &eco, o, b, x.0, x.1, what.unwrap_or(0.0) * b.build_speed);
                        (x.0, x.1, x.2, short)
                    })
                    .min_by(|a, b| a.3.total_cmp(&b.3).then(a.2.total_cmp(&b.2)).then(a.1.total_cmp(&b.1)))
                    .map(|x| (x.0, x.1))
            });
            stop!("cut.help");
            if let Some((m, tt)) = mate {
                g.log(&format!("[ANV-ASSIST] f={} u={bid} builder #{m} t={tt:.0}: no job pays", g.frame));
                // a help with no value of its own: the builder only when free or already the job's (`take`)
                if !self.take(g, bid, "job", 0.0) {
                    return;
                }
                if self.chain(g, bid, "job") {
                    g.guard(bid, m, 0);
                    if let Some(o) = self.world.own.get_mut(&bid) {
                        o.job = Job::Assist(m);
                        o.job_frame = g.frame;
                    }
                }
                self.search_end(bid, "assist");
                return;
            }
            // the walk a rescue or a fight left in its queue ends here, when nothing takes its place: the rescue's end
            // stopped it each time, and the pick's order 15 frames later came on top (sim ch15a f=15045/15061, rescue
            // move, stop, guard, three orders a turn, the churn stop at 8:58)
            if self.world.own.get(&bid).is_some_and(|o| o.job == Job::None) {
                self.stop_unit(g, bid, "job");
            }
            self.found_nothing.insert(bid, g.frame);
            self.search_end(bid, "nothing");
            return;
        };
        let mut j = j;
        let tower = self.pair_job(g, bid, &mut j);
        stop!("cut.pair");
        if let Some((why, pd, pp)) = self.plan_was.remove(&bid) {
            let foot = self.def(pd).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
            let same = j.def == pd && j.pos.d2(&pp) <= foot;
            g.log(&format!(
                "[ANV-PLAN] f={} u={bid} replanned ({why}): {} {}@{:.0},{:.0} (planned {}@{:.0},{:.0})",
                g.frame,
                if same { "same job" } else { "other job" },
                self.def(j.def).map_or("?", |d| d.name.as_str()),
                j.pos.x,
                j.pos.z,
                self.def(pd).map_or("?", |d| d.name.as_str()),
                pp.x,
                pp.z
            ));
        }
        if let Some(tw) = tower {
            let mut seq = new_plan.take().unwrap_or_default();
            seq.push_front(tw);
            new_plan = Some(seq);
        }
        if let Some(seq) = new_plan {
            self.keep_plan(g, &eco, bid, seq, new_path, wreck_rate, g.frame);
        }
        // the site it walks to is the best still: it walks on, no order sent (`weigh_builder` puts the job back)
        let foot = self.def(j.def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
        if walk.is_some_and(|w| w.0 == j.def && w.1.d2(&j.pos) <= foot) {
            g.log(&format!(
                "[ANV-GO] f={} u={bid} {}@{:.0},{:.0} v={:.0} held",
                g.frame,
                self.def(j.def).map_or("?", |d| d.name.as_str()),
                j.pos.x,
                j.pos.z,
                j.value
            ));
            self.search_end(bid, "walks on");
            return;
        }
        self.search_end(bid, "job");
        // its job held on energy with none of its plan in its place, the help its job was put before is given: the
        // Construction Vehicle #1154 stood idle with its Metal Storage held 14 energy short at 62 s and Vehicle Plant #1105
        // worth 259 refused for it (`under the lead v=0 (carried)`; sim ys4 f=10457, the idle stop at 5:52)
        // and with no help to give either, it walks to the job held, as a player sends the constructor to the site whose
        // energy is not there yet: the walk draws nothing, and the job is weighed again when it is there (its idle event),
        // its draw then beginning a walk sooner. Stood where it was, the Construction Vehicle #3387 waited 4,400 from
        // its Advanced Solar held 9-54 energy short at 102 s, its arrival, with nothing in its place (sim zd4 f=42063-42150,
        // the idle stop at 23:25)
        if !self.issue_job(g, bid, j.clone()) {
            if let Some(help) = spare {
                self.give_help(g, bid, &help, lead);
                self.search_end(bid, "assist");
            } else {
                self.walk_held(g, bid, &j);
            }
        }
    }

    /// The builder `bid` walks to where it builds job `j` from, the job held by the side's energy (`issue_job`): to the
    /// point of its build reach nearest it, sent once for the site (`held_walk`). Nothing is sent to one in reach already
    fn walk_held(&mut self, g: &mut Game, bid: i32, j: &Pick) {
        let Some((at, b)) = self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|b| (o.pos, b))) else { return };
        if b.speed <= 0.0 || self.held_walk.get(&bid).is_some_and(|p| p.d2(&j.pos) <= b.build_distance) {
            return;
        }
        let d = at.d2(&j.pos);
        if d <= b.build_distance {
            return;
        }
        // along: the point of its reach on the line to the site; the engine walks it there over the ground
        let k = (d - b.build_distance) / d.max(f32::EPSILON);
        let (x, z) = (at.x + (j.pos.x - at.x) * k, at.z + (j.pos.z - at.z) * k);
        let to = Vec3::new(x, g.elevation(x, z), z);
        if !self.chain(g, bid, "job") {
            return;
        }
        g.move_to(bid, to, 0);
        self.held_walk.insert(bid, j.pos);
        g.log(&format!(
            "[ANV-GO] f={} u={bid} walks to {}@{:.0},{:.0} held on energy ({:.0} away)",
            g.frame,
            self.def(j.def).map_or("?", |d| d.name.as_str()),
            j.pos.x,
            j.pos.z,
            d
        ));
    }

    /// The order searched, kept as the builder's plan from `frame` on (now, or when the wrecks it reclaims first are in)
    #[allow(clippy::too_many_arguments)]
    fn keep_plan(
        &mut self,
        g: &Game,
        eco: &Eco,
        bid: i32,
        seq: std::collections::VecDeque<(Pick, bool)>,
        path: Option<std::rc::Rc<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>>,
        wreck_rate: Option<f32>,
        frame: i32,
    ) {
        let class = self.eco_class(g, eco);
        self.plan_lost.remove(&bid);
        let labs_due = self
            .world
            .own
            .values()
            .filter(|o| !o.done && self.def(o.def).is_some_and(|d| d.factory && !d.mobile))
            .map(|o| o.id)
            .collect();
        self.plans.insert(
            bid,
            Plan {
                jobs: seq,
                labs_due,
                wreck_gen: self.wreck_gen,
                wreck_rate,
                eco: class,
                frame,
                made: g.frame,
                path,
                e_binds: eco.p_e > eco.e_floor,
                m_binds: eco.p_m > 1.0,
                issued: None,
                blind: self.plan_lab_first.get() == Some(g.frame),
            },
        );
    }

    /// The builder sent to reclaim `first` and the wrecks after it, each the best from where the last leaves the builder
    /// and still worth more a second than the job that leads (`lead_rate`), queued as a player drags an area reclaim over
    /// a field: one wreck a pick, the commander picked anew every 6 s, 110 picks in two minutes, each spread over ~20
    /// frames and each asking the economy again (gate02 replayed, 17:00-19:00, `[ANV-RECLAIM] ... over nothing pays`,
    /// `Economy_getUsage@eco` 2,280 of 2,330 asked again at 18:00). Bound by the horizon: busy adds up. Returns the seconds
    /// the queue keeps it busy and the value a second of the best wreck left after it (none: none pays)
    fn reclaim_run(
        &mut self,
        g: &mut Game,
        eco: &Eco,
        bid: i32,
        first: (i32, Vec3, f32, f32, String, bool),
        lead_rate: Option<(f32, &'static str)>,
    ) -> (f32, Option<f32>) {
        let (f, p, v, busy, note, raise) = first;
        let rate = v / busy.max(f32::EPSILON);
        // the wreck's value against a task another part holds the builder for (`take`): refused, nothing queued
        if !self.take(g, bid, "job", v) {
            return (0.0, None);
        }
        g.log(&format!(
            "[ANV-RECLAIM] f={} u={bid} feature {f} at ({:.0},{:.0}) v={v:.0} t={busy:.0} rate={rate:.1} over {} {note}",
            g.frame,
            p.x,
            p.z,
            lead_rate.map_or("nothing pays".to_string(), |(lr, w)| format!("{w} rate={lr:.1}"))
        ));
        // with no job that pays, the field round the wreck is cleared in one order, as a player drags an area reclaim:
        // every wreck within the builder's reach of this one, the engine taking the nearest each time one is done, the
        // builder free again (its idle, the event that weighs it anew) when the field is empty. Sent one wreck at a
        // time, a Resurrection Kit took 11 orders in 1,696 frames on wrecks of 32-62 metal (sim ch9 f=27691-29747, all
        // `over nothing pays`), the churn stop at 16:31 (owner, 2026-12-11: more than 10 orders a minute ends the game).
        // The wrecks in the circle are the builder's, taken from the other reclaimers (`reclaim_queue`)
        // - and with a job that pays less a second than this wreck, the wrecks round it are cleared in one order too, the
        // circle drawn to the last wreck nearer than any of the map's own features (whose rocks and trees the area order
        // would take as well, at the paying job's cost): sent one at a time, a Construction Vehicle #2876 took six reclaims
        // of 12-30 metal wrecks 60-75 frames apart, each `over mex rate=1.8` at rates of 7-13 (sim rb1c f=27196-27526),
        // the churn stop at 15:59
        // - and with nothing that pays, the circle takes the whole field short of their reach: drawn to the builder's
        // build reach alone, it held one wreck each time, and a Resurrection Bot #2911 took 11 area orders of 96 in
        // 1,635 frames on wrecks 100-900 apart, each done in 1-6 s (the gate's game in memory, 2026-12-11, f=24706-26341,
        // the churn stop). Its edge is each wreck's own test below, the same the first one passed: cut at the nearest foe's
        // reach whatever of ours stands there, the field beside a battle held none (892 of 1,509 fields in sims wh and wi),
        // and the Resurrection Bot #5690 took 11 wrecks worth 2,000-2,700 and 60-200 apart, our army round it, in an order
        // each (sim wi3 f=29718-31488, the churn stop)
        let reach = self.world.own.get(&bid).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.build_distance);
        let known = self.feats_known.borrow().0.clone();
        let map = self.map_feats.borrow();
        let mut near: Vec<(f32, bool, i32, Vec3)> = known
            .into_iter()
            .filter(|x| *x != f)
            .map(|x| (x, g.feature_pos(x)))
            .map(|(x, q)| (q.d2(&p), map.contains(&x), x, q))
            .filter(|q| lead_rate.is_none() || q.0 <= reach)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        // - and it ends before the first wreck that fails what the first one passed (`reclaim_best`): taken within the
        // horizon, no foe there before it is, and for the commander worth more than what it risks. The order is carried
        // out whole, so a wreck no one weighed is walked to all the same: the commander's one order at f=23403, its first
        // wreck worth 30 at home with no foe in sight, drew a circle of 4,075 and led it wreck by wreck into their base,
        // where it was shot down at f=30558 with our army at 30,176 against 4,190 (sim vs4, the game lost at 16:59).
        // When each is taken: after the walk straight from the first and the reclaim of those nearer
        let edge = {
            let o = self.world.own.get(&bid).map(|o| o.def);
            let b = o.and_then(|d| self.def(d)).filter(|b| b.speed > 0.0 && b.reclaim_speed > 0.0);
            let h = self.horizon(g);
            let com = b.filter(|b| b.commander).map(|b| {
                let (_, raider, ready) = self.spot_hold(g);
                (self.at_stake(g, eco, b), self.com_hold(), (ready, raider))
            });
            let mut spent = busy;
            b.zip(o).and_then(|(b, def)| {
                near.iter()
                    .filter(|q| !q.1)
                    .find(|&&(_, _, x, q)| {
                        let Some((m1, e1, t1, lk)) = g.feature_kept(x) else { return false };
                        let tr = t1 * lk / b.reclaim_speed;
                        spent += tr;
                        let t = spent + self.walk_own(b, p, q, 0.0);
                        let v = m1 * lk * eco.p_m + e1 * lk * eco.p_e;
                        t > h
                            || self.foe_reach(g, q) <= t && self.our_guard_reach(q) >= self.foe_reach(g, q)
                            || com.is_some_and(|(stake, hold, rr)| self.com_risk_rel(g, b, def, p, q, tr, stake, hold, rr).0 >= v)
                    })
                    .map(|q| q.0)
            })
        };
        // (nothing known to fail: the builder's own reach is cleared too, as before)
        let reach = if edge.is_some_and(|e| e <= reach) { 0.0 } else { reach };
        near.retain(|q| edge.is_none_or(|e| q.0 < e));
        g.log(&format!(
            "[ANV-FIELD] f={} u={bid} wrecks={} out to {:.0}, ended by {}",
            g.frame,
            near.iter().filter(|q| !q.1).count(),
            near.iter().filter(|q| !q.1).map(|q| q.0).fold(0.0, f32::max),
            edge.map_or("nothing".to_string(), |e| format!("the wreck at {e:.0}"))
        ));
        let reach = if lead_rate.is_none() {
            near.iter().filter(|q| !q.1).map(|q| q.0).fold(reach, f32::max)
        } else {
            let wall = near.iter().filter(|q| q.1).map(|q| q.0).fold(f32::INFINITY, f32::min);
            near.iter().filter(|q| !q.1 && q.0 < wall).map(|q| q.0).fold(0.0, f32::max)
        };
        drop(map);
        let area = !raise && reach > 0.0;
        // one already walking to this wreck on the order it was given is not given it again: a pick round coming up
        // while it walks (any event's) picked the same wreck and sent the same order, Construction Bot #1805 told to
        // reclaim feature 101 four times in 150 frames on its way there (sim v2_1 f=25714-25865, `[ANV-REPEAT]`)
        let on_it = g.unit_order_count(bid) > 0
            && self.world.own.get(&bid).is_some_and(|o| matches!(o.job, Job::Reclaim(q) if q.d2(&p) <= f32::EPSILON));
        if !on_it && self.chain(g, bid, "job") {
            if area {
                g.reclaim_area(bid, p, reach, 0);
            } else if raise {
                g.resurrect_feature(bid, f, 0);
            } else {
                g.reclaim_feature(bid, f, 0);
            }
        }
        let mut queued = vec![p];
        let mut taken = vec![f];
        if area {
            let known = self.feats_known.borrow().0.clone();
            let map = self.map_feats.borrow();
            for (x, q) in known
                .into_iter()
                .filter(|x| *x != f && !map.contains(x))
                .map(|x| (x, g.feature_pos(x)))
                .filter(|(_, q)| q.d2(&p) <= reach)
            {
                queued.push(q);
                taken.push(x);
            }
        }
        // what the order brings, for the forecast (`reclaim_gives`, `sim_state`): the metal of every wreck it takes and
        // the seconds their reclaim keeps the builder, after its walk to the first (the first's busy less its reclaim).
        // From the facts kept of each wreck, no question asked; a raise brings no metal
        let rs = self.world.own.get(&bid).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.reclaim_speed);
        if !raise && rs > 0.0 {
            let (mut metal, mut secs, mut first_t) = (0.0, 0.0, None);
            for x in &taken {
                if let Some((m1, _, t1, lk)) = g.feature_kept(*x) {
                    metal += m1 * lk;
                    secs += t1 * lk / rs;
                    first_t.get_or_insert(t1 * lk / rs);
                }
            }
            let walk = (busy - first_t.unwrap_or(0.0)).max(0.0);
            let own = &self.world.own;
            self.reclaim_gives.retain(|u, _| own.contains_key(u));
            if metal > 0.0 && secs > 0.0 {
                self.reclaim_gives.insert(bid, (g.frame, walk, secs, metal));
            } else {
                self.reclaim_gives.remove(&bid);
            }
        } else {
            self.reclaim_gives.remove(&bid);
        }
        let raises: Vec<(Vec3, i32)> = if raise { vec![(p, f)] } else { Vec::new() };
        // one wreck at a time: the builder's idle when this one is in is the event that weighs the next, on the wrecks as they
        // are then, and that search is the check (`wreck_rate` keeps this one's rate until it). Queued all at once, the chain
        // searched the whole field in one frame, each search against the ones queued before it: v1a29 10:02, 220 wrecks
        // queued, 496 s of work planned, 445 ms in one frame (`reclaim.best` 431 ms over 222 calls); the next one searched
        // here as well doubled the searches (bb11: `walk_len@reclaim.weigh` 20,799 calls a game minute)
        let left = Some(rate);
        let spent = busy;
        self.reclaim_queue.insert(bid, queued);
        self.raising.insert(bid, raises);
        self.claims.retain(|c| c.2 != bid);
        self.plan_next.remove(&bid);
        if let Some(o) = self.world.own.get_mut(&bid) {
            o.job = Job::Reclaim(p);
            o.job_frame = g.frame;
            o.spend = 0.0;
        }
        (spent, left)
    }

    /// how a job search ended, counted by builder for `[ANV-SEARCH]`
    fn search_end(&self, bid: i32, how: &'static str) {
        *self.search_ends.borrow_mut().entry((bid, how)).or_insert(0) += 1;
        self.last_end.set(how);
    }

    /// The job given to the builder: the order, its watch, the claim on the site and the builder's spend
    /// - and where the side's energy can't pay for it (`e_decide`), the next job of the builder's own plan that it can pay
    /// for is given in its place, in the same round, as a player whose first choice waits on energy builds the next one on
    /// their list. Held with nothing in its place, the Construction Vehicle #1763 stood 90 frames with its extractor at
    /// (5120,5920) held six times for 33-217 energy short at 47-53 s, while its plan held a Light Laser Tower and an
    /// Advanced Solar the store could pay (sim yo0 f=25563-25668, the idle stop at 14:16)
    /// Answers whether a job was given or refused for another task: false only when energy held it and the plan had
    /// nothing it pays for
    fn issue_job(&mut self, g: &mut Game, bid: i32, j: Pick) -> bool {
        if self.issue_job_as(g, bid, j, false) != Some(false) {
            return true;
        }
        let Some((at, b)) = self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|b| (o.pos, b))) else { return false };
        let jobs: Vec<Pick> = self.plans.get(&bid).map_or(Vec::new(), |p| p.jobs.iter().map(|x| x.0.clone()).collect());
        for (i, n) in jobs.into_iter().enumerate() {
            let Some(d) = self.def(n.def).filter(|_| n.value > 0.0) else { continue };
            let walk = self.walk_own(b, at, n.pos, b.build_distance);
            let secs = self.frame_secs(b, d, n.pos);
            if self.e_decide(g, bid, d.id, walk, 0.0, secs, d.cost_e, self.e_stands(g, d), false).is_some() {
                continue;
            }
            g.log(&format!("[ANV-PLAN] f={} u={bid} first held on energy: its job {} of the plan {}@{:.0},{:.0} v={:.0} in its place", g.frame, i + 1, d.name, n.pos.x, n.pos.z, n.value));
            if let Some(p) = self.plans.get_mut(&bid) {
                p.jobs.remove(i);
            }
            return self.issue_job_as(g, bid, n, false) != Some(false);
        }
        false
    }

    /// `held`: the engine already holds the build (queued ahead behind the job before): no order is sent. Answers whether
    /// the job is the builder's: Some(true) given, Some(false) held by the side's energy (`e_decide`), None refused for
    /// another task (`take`)
    fn issue_job_as(&mut self, g: &mut Game, bid: i32, j: Pick, held: bool) -> Option<bool> {
        // the job is the builder's only if it is worth more than the task another part holds it for (`take`: a rescue,
        // safety, the eating of a lab); refused, no order and no claim, the `[ANV-KEEP]` line says why
        if !self.take(g, bid, "job", j.value) {
            return None;
        }
        // the frame it is building now, its order alive: nothing is sent, and no claim is put on ground already built on.
        // Sent again, the order restarted what it was doing (sim idle39 #1834 f=15181, a Solar ordered twice)
        let on_it = !held
            && (g.unit_order_count(bid) > 0 || self.in_flight(bid))
            && self.world.own.get(&bid).is_some_and(|o| matches!(o.job, Job::Build { def, pos } if def == j.def && self.def(def).is_some_and(|d| {
                let foot = (d.xsize.max(d.zsize) * 8) as f32;
                pos.d2(&j.pos) <= foot && self.world.own.values().any(|q| q.def == def && !q.done && q.pos.d2(&pos) <= foot)
            })));
        if on_it {
            if let Some(o) = self.world.own.get_mut(&bid) {
                o.job_frame = g.frame;
            }
            g.log(&format!("[ANV-GO] f={} u={bid} {}@{:.0},{:.0} v={:.0} held", g.frame, self.def(j.def).map_or("?", |d| d.name.as_str()), j.pos.x, j.pos.z, j.value));
            return Some(true);
        }
        // its energy given by the side's one energy decision and booked, so every later draw of the round counts it
        // (`e_decide`); one it can't pay is not ordered
        if let Some((d, b, at)) = self.def(j.def).zip(self.world.own.get(&bid).and_then(|o| self.def(o.def).map(|b| (b, o.pos)))).map(|(d, (b, at))| (d, b, at)) {
            let walk = self.walk_own(b, at, j.pos, b.build_distance);
            let secs = self.frame_secs(b, d, j.pos);
            if let Some((t, short)) = self.e_decide(g, bid, d.id, walk, 0.0, secs, d.cost_e, self.e_stands(g, d), true) {
                g.log(&format!("[ANV-EWAIT] f={} u={bid} {}@{:.0},{:.0} held by the energy decision: {short:.0} short at {t} s", g.frame, d.name, j.pos.x, j.pos.z));
                return Some(false);
            }
        }
        let ret = if held { 0 } else { self.build_order(g, bid, j.def, j.pos) };
        self.held_walk.remove(&bid);
        // every job given leaves its line: a decision carried out is followed to its order by it (`tools/decision_gate.py`
        // outbid: v1a37, 58 of 281 carried out with nothing logged after, and no line could say whether an order went)
        g.log(&format!(
            "[ANV-GO] f={} u={bid} {}@{:.0},{:.0} v={:.0} t={:.1}{}",
            g.frame,
            self.def(j.def).map_or("?", |d| d.name.as_str()),
            j.pos.x,
            j.pos.z,
            j.value,
            // the seconds the pick forecast for the walk and the build, closed against the finish (`tools/finish_close.py`)
            j.busy,
            if held { " held" } else { "" }
        ));
        // what the engine said to the order, and whether the unit holds it at once (rs080: 106 orders gone at the
        // next slow update with can_build=true, the builder not moved)
        // (an AI's order reaches the unit through the net a frame or more later: whether it holds it is watched
        // at each pass: `read_orders`, `answer_orders`)
        if ret != 0 {
            g.log(&format!(
                "[ANV-ORDER] f={} u={bid} build {} at ({:.0},{:.0},{:.0}) ret={ret}",
                g.frame,
                self.def(j.def).map_or("?", |d| d.name.as_str()),
                j.pos.x,
                j.pos.y,
                j.pos.z
            ));
        }
        self.order_watch.retain(|w| w.0 != bid);
        self.order_watch
            .push((bid, g.frame, j.def, j.pos, false, 0));
        self.claims.push((j.def, j.pos, bid));
        // a kept lab site under the claimed building is no site: the claim takes that ground as a building put up does
        // (`forget_ground`). Kept, the Advanced Bot Lab's site was given out at (1608,2696) 44 frames after an Advanced
        // Vehicle Plant was claimed there, and the two builders were sent to one ground (the gate's game in memory,
        // 2026-12-11, f=19847 and f=19891)
        if let Some(on) = self.def(j.def).filter(|d| !d.mobile).map(|d| crate::brain::site::body(d, j.pos, 0)) {
            self.lab_sites.borrow_mut().retain(|e| {
                self.def(e.0).is_none_or(|ld| {
                    !crate::brain::site::body(ld, e.2, e.3).overlaps(&on) && !crate::brain::site::lane(ld, e.2, e.3).overlaps(&on)
                })
            });
        }
        self.leave_claim.remove(&bid);
        let cost = self.def(j.def).map(|d| d.cost_m).unwrap_or(0.0);
        let worth = self
            .def(j.def)
            .map(|d| d.value(self.defs.e_per_m))
            .unwrap_or(0.0)
            .max(f32::EPSILON);
        if let Some(o) = self.world.own.get_mut(&bid) {
            o.job = Job::Build {
                def: j.def,
                pos: j.pos,
            };
            o.job_frame = g.frame;
            o.spend = cost / j.busy.max(f32::EPSILON);
            // a decision carried out at a place worth nothing (`carried_now`) was decided worth its cost at least
            o.worth = (if j.value <= f32::MIN_POSITIVE { worth } else { j.value }, j.risk);
            // at face value: a job priced by pM or pE (which come from these records) would feed its own price
            o.vpm = (j.face.max(0.0) + worth) / worth;
        }
        // and whoever guards this builder was weighed for the building it had, at its site and its risk (`mate`): the
        // guard goes on to the new one, wherever it is, which nobody weighed. So they are due to be weighed again, as a
        // lab's helpers are for its next unit (`help_due`). Never weighed again, the commander set on Construction Vehicle
        // #1952 for its Energy Converter at (1112,296) followed it 1,800 across to its extractor at (2912,224) by their
        // base, and died there to Levelers at f=22340 (sim id1 f=20400-22340, the loss at 12:25)
        let helpers: Vec<i32> =
            self.world.own.values().filter(|o| o.by != "nano" && o.job == Job::Assist(bid)).map(|o| o.id).collect();
        for h in helpers {
            self.weighed_on.remove(&h);
            self.found_nothing.remove(&h);
            self.help_due.insert(h);
        }
        Some(true)
    }

    /// What raising wreck `f` gives builder `b` (one that can resurrect): the unit it raises, at its metal-equivalent, less
    /// the energy the raise draws (`Defs::rez_e` of its energy cost), and the seconds it takes (its build time over the
    /// builder's resurrect speed, as Recoil's `CBuilder` steps it). Only a whole wreck: a part reclaimed is left to reclaim
    fn rez_of(&self, g: &Game, eco: &Eco, b: &Def, f: i32, share: f32) -> Option<(f32, f32)> {
        if !b.can_resurrect || b.rez_speed <= 0.0 || share < 1.0 {
            return None;
        }
        let d = self.def(g.feature_rez_def(f))?;
        let v = d.value(self.defs.e_per_m) * eco.p_m - d.cost_e * self.defs.rez_e * eco.p_e;
        (v > 0.0).then_some((v, d.build_time / b.rez_speed))
    }

    /// The wreck or rock most worth this builder's time: what reclaiming it yields (metal at pM, energy at pE) over the
    /// walk and the reclaim (the feature's reclaim time left over the builder's reclaim speed, engine facts), taken
    /// only where no seen fighter of theirs can reach it before the builder is done. Players reclaim the wrecks after a
    /// fight: the winner's commander took the Solar wrecks by its base at 2:52-3:55, 93 metal each, and Construction
    /// Bots area-reclaimed the field at 7:04-9:42 (1415ee6a team 0, Hooked); we never reclaimed, and BARb's Necros
    /// raised our wrecks instead (rs192: 34 resurrect orders from 4:12, reclaim income 39/s at 10:00). Returns
    /// (feature, its place, value, seconds busy, note).
    fn reclaim_best(
        &self,
        g: &mut Game,
        eco: &Eco,
        bid: i32,
        at: Vec3,
        spent: f32,
        queued: &[Vec3],
        floor: f32,
    ) -> Option<(i32, Vec3, f32, f32, String, bool)> {
        let _scope = crate::tape::Scope::new("reclaim_best");
        let _t = TimeOnDrop::new(self, "reclaim.best");
        let o = self.world.own.get(&bid)?;
        let b = self.def(o.def)?;
        if !b.can_reclaim || b.reclaim_speed <= 0.0 || b.speed <= 0.0 {
            return None;
        }
        // what is left of the horizon after the wrecks queued before this one (`spent` seconds busy, from `at`)
        let h = self.horizon(g) - spent;
        if h <= 0.0 {
            return None;
        }
        // as far as it can walk within the horizon: a wreck past that is not reclaimed in it
        // a wreck kept and missing from the answer is gone only where one of ours sees its place (`Game::features_in`)
        let _tf = TimeOnDrop::new(self, "reclaim.feats");
        let feats = g.features_in(at, b.speed * h, |x| {
            self.world.own.values().any(|q| self.def(q.def).is_some_and(|d| q.pos.d2(&x) <= d.los))
        });
        // a list not read yet is empty, and says nothing of what lies there: kept below, every known wreck read as gone
        if self.budget.cut() {
            return None;
        }
        // the first look that covers the whole map is the map's rocks and trees (`map_feats`), kept for the game
        if !self.map_feats_read.get() {
            let (w, hm) = g.map_size();
            let far = [(0.0, 0.0), (w, 0.0), (0.0, hm), (w, hm)]
                .iter()
                .map(|&(x, z)| at.d2(&Vec3::new(x, 0.0, z)))
                .fold(0.0, f32::max);
            if b.speed * h >= far {
                self.map_feats_read.set(true);
                let (mut m, mut e) = (0.0f32, 0.0f32);
                for &x in &feats {
                    if let Some((m1, e1, _, lk)) = g.feature_kept(x) {
                        m += m1 * lk;
                        e += e1 * lk;
                    }
                }
                g.log(&format!(
                    "[ANV-MAPFEATS] f={} features={} metal={m:.0} energy={e:.0} map={w:.0}x{hm:.0}",
                    g.frame,
                    feats.len()
                ));
                *self.map_feats.borrow_mut() = feats.clone();
            }
        }
        // kept for the lab's wreck workers: the widest look this update stands (a wider one round another builder replaces it)
        {
            let mut k = self.feats_known.borrow_mut();
            if b.speed * h >= k.2 || g.frame != self.feats_frame.get() {
                // a wreck the last look kept, inside this look and missing from it, is gone: its ground is open again
                let r = b.speed * h;
                let gone = k.0.iter().filter(|f| !feats.contains(f) && g.feature_pos(**f).d2(&at) <= r).count();
                if gone > 0 {
                    self.wrecks_gone.set(self.wrecks_gone.get() + gone as u64);
                }
                *k = (feats.clone(), at, r);
                self.feats_frame.set(g.frame);
            }
        }
        drop(_tf);
        // taken by another builder of ours already (its job is that wreck)
        // (and the ones queued after it, ours this pick included)
        let taken: Vec<Vec3> = self
            .world
            .own
            .values()
            .filter(|q| q.id != bid && matches!(q.job, Job::Reclaim(_)))
            .flat_map(|q| {
                let first = match q.job { Job::Reclaim(p) => Some(p), _ => None };
                first.into_iter().chain(self.reclaim_queue.get(&q.id).cloned().unwrap_or_default())
            })
            .chain(queued.iter().copied())
            .collect();
        // the most a wreck's value can be below, taken by the horizon: what is kept grows with the time busy, so it is at
        // most what is kept over the whole horizon; denied is at most all its metal; the risk is never below none. Bound
        // by its whole metal and energy, a start among rocks (All That Glitters) priced every one above the store's room
        // and the search walked and risk-priced every rock: 53 ms of one 59 ms frame (vfy280 replayed, f=69)
        // - less what the wrecks already taken bring in (`taken`: the other reclaimers' and this one's queue before it): the
        // store's room and the spenders' gap are one budget for the side, shared by every reclaim, not each builder's
        // whole. Weighed apart, eight of thirteen builders reclaimed into one full store, each reading the whole room
        // (`kept=545/545`): 9,755 metal thrown 8:00-22:00 while income stood at 42-50 and the extractors at 22 against
        // their 50 (sim gq3 f=31128, `m=2350/2350 m_excess=4887` at 18:00; owner: "one brain, one decision tree, no
        // competing")
        let (coming_m, coming_e) = feats
            .iter()
            .filter(|&&f| {
                let p = g.feature_pos(f);
                taken.iter().any(|t| t.d2(&p) <= f32::EPSILON)
            })
            .filter_map(|&f| g.feature_kept(f).map(|(m1, e1, _, lk)| (m1 * lk, e1 * lk)))
            .fold((0.0f32, 0.0f32), |a, x| (a.0 + x.0, a.1 + x.1));
        let room_m = ((eco.dem_m - eco.m_inc).max(0.0) * h + (eco.m_sto - eco.m_cur).max(0.0) - coming_m).max(0.0);
        let room_e = ((eco.dem_e - eco.e_inc).max(0.0) * h + (eco.e_sto - eco.e_cur).max(0.0) - coming_e).max(0.0);
        // the wrecks worth anything and free, as the log has counted them (`feats=`)
        let mut worth = 0usize;
        // ranked on what was last read of each (`feature_kept`: content, place, share left), no question asked: the share
        // only falls, so the share kept bounds the value from above; only those the search weighs below are asked now
        // (every rock in reach asked at every pick was 40,000-100,000 questions a minute, rs278 tape_0)
        let mut cand: Vec<(f32, i32, Vec3, f32, f32)> = feats
            .into_iter()
            .filter_map(|f| {
                let (m1, e1, t1, lk) = g.feature_kept(f)?;
                let (m, e) = (m1 * lk, e1 * lk);
                let v = m * eco.p_m + e * eco.p_e;
                if v <= 0.0 {
                    return None;
                }
                let p = g.feature_pos(f);
                if taken.iter().any(|t| t.d2(&p) <= f32::EPSILON) {
                    return None;
                }
                worth += 1;
                // the straight walk bounds the path from below: busy is at least this, and past the horizon it is
                // never taken (below)
                let tt0 = self.walk_own(b, at, p, b.build_distance);
                if tt0 > h {
                    return None;
                }
                let tfull = t1 / b.reclaim_speed;
                let deny = self.their_builder_reach(p) <= h;
                // the rate at a share l: what is kept (capped by the room) and denied over the walk and the reclaim. Over
                // the shares it may hold now (0..the share kept, and busy within the horizon) it is highest at the share
                // kept or where a cap starts to bind: its bound is the most of those
                let rate = |l: f32| {
                    let most = ((m1 * l).min(room_m) + if deny { m1 * l } else { 0.0 }) * eco.p_m + (e1 * l).min(room_e) * eco.p_e;
                    most / (tt0 + tfull * l).max(f32::EPSILON)
                };
                let lmax = if tfull > 0.0 { lk.min((h - tt0) / tfull) } else { lk };
                if lmax <= 0.0 {
                    return None;
                }
                let mut bound = rate(lmax);
                for l in [room_m / m1.max(f32::EPSILON), room_e / e1.max(f32::EPSILON)] {
                    if l > 0.0 && l < lmax {
                        bound = bound.max(rate(l));
                    }
                }
                // and the unit a resurrector of theirs raises from it if left, denied once it is all taken (below): what
                // it raises into is fixed while the wreck lasts, read once
                if self.their_rez_reach(p) <= h && lk > 0.0 && tt0 + tfull * lk <= h {
                    let rez = self.def(g.feature_rez_def(f)).map_or(0.0, |d| d.value(self.defs.e_per_m));
                    if rez > 0.0 {
                        let kept_all = (m1 * lk).min(room_m) * eco.p_m + (e1 * lk).min(room_e) * eco.p_e;
                        bound = bound.max((kept_all + rez * eco.p_m) / (tt0 + tfull * lk).max(f32::EPSILON));
                    }
                }
                // or raised whole by a builder of ours that can (a player's Lazarus): the unit back for the energy of the raise
                if let Some((rv, rt)) = self.rez_of(g, eco, b, f, lk) {
                    let denied = if deny { m1 * eco.p_m } else { 0.0 };
                    bound = bound.max((rv + denied) / (tt0 + rt).max(f32::EPSILON));
                }
                if bound <= 0.0 {
                    return None;
                }
                Some((bound, f, p, tt0, tfull * lk))
            })
            .collect();
        cand.sort_by(|a, b| b.0.total_cmp(&a.0));
        let _tw = TimeOnDrop::new(self, "reclaim.weigh");
        let mut best: Option<(i32, Vec3, f32, f32, String, bool)> = None;
        // a wreck is taken only over the jobs it is set against (`floor`, the least a second of them): one that pays no
        // more is never taken, so the search ends at the first wreck whose bound is below it. Searched from nothing, every
        // pick went through every wreck under their guns, 77 stands a pick at 70 picks a minute, nearly all dropped for a
        // tower or a unit of theirs standing in reach (sim id2, 25:00: `reclaim.foe` 5,430 a game minute, 15,906 at 35:00;
        // rf2 to 12:27: 3,025 of 3,300 stands dropped with a foe in reach already)
        let mut best_rate = floor.max(0.0);
        let n = worth;
        // the commander's walk to a wreck risks the game as its walk to a site does: reclaim was the one job priced
        // without it, and the commander walked alone to wrecks on their side, `over nothing pays foe=inf`, 900 from our
        // army, and died there to their commander (rs244 f=24060-24565, (644,648) to (109,970))
        let _tc = TimeOnDrop::new(self, "reclaim.com");
        // - and every other builder's walk risks the builder, as a building job's does (`[b_risk=]` in `jobs_of`). Priced for
        // the commander alone, constructors walked to the wrecks at the front one after the other, each to the 66 metal of
        // the one that had died there before it: 68 of the 111 constructors killed had reclaim as their last job, and one
        // game lost 33 Construction Bots and 13 Construction Vehicles after 10:00 and was lost (sims xa1-8, xa6 f=20373-
        // 37593: `over nothing pays [... foe=inf ... com_risk=0]`, wrecks of 12-160 metal)
        let (_, raider, ready) = self.spot_hold(g);
        let stake = self.at_stake(g, eco, b);
        let hold = if b.commander { self.com_hold() } else { 0.0 };
        drop(_tc);
        let stand = (b.build_distance * std::f32::consts::SQRT_2).max(1.0);
        let mut risks: BTreeMap<(i32, i32), (f32, f32, f32)> = BTreeMap::new();
        // when a foe is at a stand, and our guns: one answer a stand as the risk is, its wrecks reclaimed from one place.
        // Asked for every wreck, each went through every enemy known: 13,624 a game minute against 126 of theirs (v1a04
        // replayed, 32:00, `reclaim.foe`)
        let mut reaches: BTreeMap<(i32, i32), (f32, f32)> = BTreeMap::new();
        // theirs in sight and ours that fight, read once for this pick's stands, not again for each (sim xd5, 28:00:
        // `reclaim.foe` 15,461 a game minute, each going through every unit known)
        let foes = self.foes_reaching(g);
        for (bound, f, p0, line, trk) in cand {
            if bound <= best_rate {
                break;
            }
            // a foe there before even the straight walk ends (never longer than the path) is there before the path's: out
            // without the path. Walked first, every wreck on the field was walked and then dropped for the foe at each
            // builder's pick (v1a04 replayed, 36:00: `walk_len@reclaim.weigh` 33,176 calls a game minute)
            // ...unless a fighter of ours covers it before the foe comes: then they fight there, and the risk below says how
            // that goes. Read as no foe at all, one Pawn by a wreck was cover against an army: 29 constructors of sim xd5
            // died on reclaims, nearly every line `foe=inf risk=0`
            let cell0 = ((p0.x / stand).floor() as i32, (p0.z / stand).floor() as i32);
            // (out of the update's time, a stand unknown is one a foe holds: not walked to)
            let (foe, guard) = *reaches.entry(cell0).or_insert_with(|| {
                self.memo(&self.reclaim_reach, (stand.to_bits(), cell0.0, cell0.1), "reclaim.foe", (0.0, f32::INFINITY), || {
                    (self.foe_reach(g, p0), self.our_guard_reach(p0))
                })
            });
            let fought = foe.is_finite() && guard < foe;
            let reach0 = if fought { f32::INFINITY } else { foe - spent };
            if reach0 <= line {
                continue;
            }
            // first what the place last read decides: the reclaim takes no less than nothing, so busy is at least the walk,
            // and a wreck whose walk alone outlasts the horizon, or that a foe reaches before the walk ends, is out whatever
            // its share is now. Asking every weighed wreck's share first was 18,027 questions in one minute with 17,989 of
            // them the answer they had (rs275 replayed, minute 34, `Feature_getReclaimLeft@reclaim_best`)
            let _tw0 = TimeOnDrop::new(self, "reclaim.walk");
            let tt0 = self.travel_secs_out(g, b, at, p0);
            drop(_tw0);
            if !tt0.is_finite() || tt0 > h {
                continue;
            }
            // set against when we are there: after the wrecks queued before this one too
            if reach0 <= tt0 {
                continue;
            }
            // weighed on the share and place kept; only the pick is asked again (below): asked for every wreck weighed, 1,327
            // of 1,327 came back as kept in one minute once our guns' cover let more wrecks through (v1a04 replayed, 23:00)
            let tr = trk;
            let p = p0;
            let moved = false;
            let tt = tt0;
            let busy = tt + tr;
            if !busy.is_finite() || busy > h {
                continue;
            }
            let reach = if moved && reach0.is_finite() { self.foe_reach(g, p) - spent } else { reach0 };
            if reach <= busy {
                continue;
            }
            // only what something spends is worth anything, as an extractor's metal is valued in `options`: what our
            // spenders draw beyond the income over the time it takes, plus the room left in the store (rs199: 1296 of
            // the 2342 metal reclaimed went into a full store; f=15990 our own lab's wreck taken `over lab rate=3.2` at
            // 1150/1150). `v` above, uncapped, stays the bound the sort breaks on: the cap only lowers a rate
            let (m, e) = g.feature_kept(f).map_or((0.0, 0.0), |(m1, e1, _, lk)| (m1 * lk, e1 * lk));
            // (less what the wrecks taken bring in, as `room_m` above)
            let keep_m =
                m.min(((eco.dem_m - eco.m_inc).max(0.0) * busy + (eco.m_sto - eco.m_cur).max(0.0) - coming_m).max(0.0));
            let keep_e =
                e.min(((eco.dem_e - eco.e_inc).max(0.0) * busy + (eco.e_sto - eco.e_cur).max(0.0) - coming_e).max(0.0));
            // and a wreck their builders walk to within the horizon is metal they take if we leave it: taking it denies
            // them all of it, whether our store has room or not (rs208: BARb's Construction Vehicles and commander reclaimed
            // about 1800 metal of wrecks on their side, a sixth of all it made, while ours were valued at the room left in
            // our store)
            // ...unless our fighters get there first: a wreck their builder walks to under our guns is not theirs (rs209:
            // all 50 picks read `deny` at full metal, 41 of them in our base, `t_them=14-42` from theirs)
            let _tt = TimeOnDrop::new(self, "reclaim.them");
            let t_them = self.their_builder_reach(p);
            let t_ours = self.our_guard_reach(p);
            let deny_m = if t_them <= h && t_them < t_ours {
                m
            } else {
                0.0
            };
            // and a wreck their resurrector reaches within the horizon is the whole unit raised against us, not its metal:
            // our guns near it did not stop that (vs106: 26 Graverobbers raised 113 of our dead - 36 extractors, 32 Pawns,
            // 22 Anacondas - which then killed 107 of our 503 losses, the commander's last hp among them; every reclaim line
            // read `deny=0`, `t_ours=0`). What it raises into is the engine's fact, read once per wreck
            let t_rez = self.their_rez_reach(p);
            let deny_m = if t_rez <= h {
                let rez = g.feature_rez_def(f);
                deny_m.max(self.def(rez).map_or(0.0, |d| d.value(self.defs.e_per_m)))
            } else {
                deny_m
            };
            // the risk is never below none: a wreck that can't beat the best without it is out before its walk is risk-priced
            // (gate14 21:00 replayed: 525 `com_risk` in one frame, 18 of its 29 ms, the queue's 11 picks each pricing every
            // wreck again)
            drop(_tt);
            let v0 = (keep_m + deny_m) * eco.p_m + keep_e * eco.p_e;
            // raised, the wreck is the unit (less the raise's energy) and denied to them all the same; taken where it pays
            // more a second than its reclaim, and only where no foe reaches it before the raise ends
            let rez = g
                .feature_kept(f)
                .and_then(|(_, _, _, lk)| self.rez_of(g, eco, b, f, lk))
                .map(|(rv, rt)| (rv + deny_m * eco.p_m, tt + rt))
                .filter(|&(rv, rb)| rb <= h && reach > rb && rv / rb.max(f32::EPSILON) > v0 / busy.max(f32::EPSILON));
            let (v0, busy) = rez.unwrap_or((v0, busy));
            if v0 / busy.max(f32::EPSILON) <= best_rate {
                continue;
            }
            let _tr = TimeOnDrop::new(self, "reclaim.risk");
            // the commander's walk priced once a stand: the wrecks and trees it reclaims from one stand (a square of side
            // build distance x sqrt 2, as `reclaim_fills` groups them) are one walk to one place, so one risk. Priced for
            // each tree, Canis River's pick priced 1,687 walks of the commander in one frame, 79 of its 82 ms (v1a29
            // replayed, f=8762, `reclaim.risk`). A risk priced for a longer stay is kept for a shorter one (never less
            // than the stay's own: the risk only grows with the time out); a longer one is priced again
            let cell = ((p.x / stand).floor() as i32, (p.z / stand).floor() as i32);
            let (risk, army_d) = match risks.get(&cell) {
                Some(&(r, a, long)) if busy <= long => (r, a),
                _ => {
                    let army_d = self
                        .army
                        .members
                        .iter()
                        .filter_map(|u| self.world.own.get(u))
                        .map(|q| q.pos.d2(&p))
                        .fold(f32::INFINITY, f32::min);
                    let r = if b.commander {
                        self.com_risk_rel(g, b, o.def, at, p, busy, stake, hold, (ready, raider)).0
                    } else {
                        // the chance it dies there: the share of the fight at the wreck we don't hold, for the part of
                        // the trip a raid can be there - one from their base, or one we see when it is this place's
                        // turn, whichever is first; and where ours and theirs both come (`fought`), from when theirs do.
                        // Set against no risk, not against the risk where the builder stands: taken off, a builder at
                        // the front read every wreck beside it as free, and the work at home it left for it had no
                        // credit for being safe (sim xd5: 29 constructors, `risk=0 over nothing pays`, 12-120 metal)
                        let (raid, en, _) = if fought {
                            self.raid_first_memo(g, p, ready, raider)
                        } else {
                            self.raid_aimed(g, p, ready, raider, || self.raid_first_memo(g, p, ready, raider))
                        };
                        let there = self.spot_held_memo(p, b, &raid, en, 1.0, None);
                        let come = self
                            .raid_come(g, p, (ready, raider), spent + tt, Some(at))
                            .min(if fought { foe.max(spent) } else { f32::INFINITY });
                        let site = (1.0 - there).max(0.0) * exposure(come - spent, busy);
                        // and on the way: where it passes nearest the foe that is first at its way, held as we hold
                        // that ground, from when that foe turns to it. Constructors were killed on walks of 53-68 s far
                        // from the wreck they went to (sim xd5 #1294: to (2480,881), dead at (4309,2826))
                        let len = at.d2(&p);
                        // the foe walks to that point over the ground its kind walks, the first of them found by search:
                        // the straight line is a bound below each walk, so the foes are taken nearest by it first and
                        // the search ends at the first whose bound is past the best walk found or past the trip. Every
                        // foe walked at every stand was 2,066 ms of a game minute, 6 ms a stand (sim dxr_1, 33:00,
                        // `reclaim.risk` 362 calls), the frames over 33 ms of the late game with it
                        let mut by: Vec<(f32, usize, f32, Vec3)> = foes
                            .iter()
                            .enumerate()
                            .filter(|(_, x)| x.2 > 0.0 && len > 0.0)
                            .map(|(i, &(q, r, s, _))| {
                                let k = (((q.x - at.x) * (p.x - at.x) + (q.z - at.z) * (p.z - at.z)) / (len * len))
                                    .clamp(0.0, 1.0);
                                let x = Vec3::new(at.x + (p.x - at.x) * k, at.y, at.z + (p.z - at.z) * k);
                                // along: a bound below the walk, to order the search; each one taken is walked
                                ((q.d2(&x) - r).max(0.0) / s.max(f32::EPSILON), i, k, x)
                            })
                            .filter(|y| y.0 <= tt)
                            .collect();
                        by.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                        let mut met: Option<(f32, f32, Vec3)> = None;
                        for (bound, i, k, x) in by {
                            if met.is_some_and(|m| bound >= m.0) {
                                break;
                            }
                            let (q, r, s, kind) = foes[i];
                            let t = self.def(kind).map_or(f32::INFINITY, |d| self.walk_secs(d, q, x, r, s));
                            if t <= tt && met.is_none_or(|m| t < m.0) {
                                met = Some((t, k, x));
                            }
                        }
                        let way = met.map_or(0.0, |(_, k, x)| {
                            let turn = self.raid_turn(g, x, spent + tt * k, Some(at));
                            let out = exposure(turn - spent, busy);
                            if out <= 0.0 {
                                return 0.0;
                            }
                            let (raid, en, _) = self.raid_first_memo(g, x, ready, raider);
                            (1.0 - self.spot_held_memo(x, b, &raid, en, 1.0, None)).max(0.0) * out
                        });
                        // their towers along it, as a building job's way is priced (`jobs_of`)
                        let (_, dmg, _, over, _) = self.route_fire(g, b, at, p);
                        let fire = ((dmg + over * (busy - tt)) / b.health.max(f32::EPSILON)).min(1.0);
                        // it dies once, of whichever of them
                        stake * (1.0 - (1.0 - site.max(way)) * (1.0 - fire))
                    };
                    risks.insert(cell, (r, army_d, busy));
                    (r, army_d)
                }
            };
            let v = v0 - risk;
            let rate = v / busy.max(f32::EPSILON);
            if rate > best_rate {
                best_rate = rate;
                best = Some((
                    f,
                    p,
                    v,
                    busy,
                    format!("[walk={tt:.0} reclaim={tr:.0} foe={foe:.0} ours={guard:.0} kept={keep_m:.0}/{m:.0} deny={deny_m:.0} t_them={t_them:.0} t_rez={t_rez:.0} t_ours={t_ours:.0} feats={n} risk={risk:.0} army_d={army_d:.0} raise={}]", rez.map_or("-".to_string(), |(rv, rb)| format!("{rv:.0}/{rb:.0}s"))),
                    rez.is_some(),
                ));
            }
        }
        // the pick asked now: the share left falls while something reclaims it and a blast shoves a wreck, with no event
        // for either. Changed, it is weighed again on the fresh facts (asked once a frame each, so this ends)
        if let Some((f, p, ..)) = &best {
            let was = g.feature_kept(*f).map(|k| (k.0, k.3));
            g.feature_value(*f);
            if self.budget.cut() {
                return None;
            }
            if g.feature_kept(*f).map(|k| (k.0, k.3)) != was || g.feature_pos(*f).d2(p) > f32::EPSILON {
                return self.reclaim_best(g, eco, bid, at, spent, queued, floor);
            }
        }
        // what the commander's risk there was read from, told with the pick: `risk=0` on an 81 s walk to their side for a
        // wreck of 37 said nothing of why, and the walk lost a game led 461 to 168 metal/s (sim n11_14 f=54800-60300)
        if b.commander {
            if let Some((_, p, _, busy, why, _)) = &mut best {
                let (risk, way, pts, reach, caught) = self.com_risk(g, b, o.def, at, *p, *busy, stake, hold, (ready, raider));
                let first = self.their_first();
                let them: f32 = self.raid_by(g, *p, *busy, first).iter().map(|&(i, n)| self.def(i).map_or(0.0, |d| d.cost_m * n)).sum();
                why.push_str(&format!(
                    "[com_risk={risk:.0} way={way:.2} pts={pts} reach={reach:.0} caught={caught:.2} stake={stake:.0} hold={hold:.2} seen={:.0} home={:.0} unseen={:.0} ready={ready:.0} raider={raider:.0} them={them:.0}]",
                    self.foe_reach(g, *p),
                    self.raid_home(*p, ready, raider),
                    self.unseen_from(g, *p, first)
                ));
            }
        }
        best
    }

    /// The spots extractor `opt` can take this frame, with what ours there extracts now (0 for a free spot): the same
    /// for every constructor and lab site, found once a frame (`cv_open`)
    fn cv_open_spots(
        &self,
        g: &Game,
        opt: i32,
        d: &Def,
        ext: &Extractors,
    ) -> std::rc::Rc<Vec<(usize, f32)>> {
        self.kept(&self.cv_open, &opt).unwrap_or_else(|| {
            let t_open = TimeOnDrop::new(self, "cv.open");
            let r = ((d.xsize.max(d.zsize) * 8) as f32).max(g.extractor_radius());
            let v: Vec<(usize, f32)> = self
                .spots
                .iter()
                .enumerate()
                .filter_map(|(i, s)| {
                    // a spot of ours whose extractor makes less is a job too, for the difference (a builder's upgrade job)
                    if self.spot_open_in(g, s, opt, ext) {
                        return Some((i, 0.0));
                    }
                    match ext
                        .ours
                        .iter()
                        .filter(|q| q.2 && q.0.d2(&s.pos) < r)
                        .find_map(|q| self.def(q.1).filter(|qd| qd.extracts < d.extracts))
                    {
                        Some(od) if !self.claims.iter().any(|c| c.1.d2(&s.pos) < r) => {
                            Some((i, od.extracts))
                        }
                        _ => None,
                    }
                })
                .collect();
            drop(t_open);
            let v = std::rc::Rc::new(v);
            if !self.budget.cut() {
                self.cv_open.put(opt, v.clone());
            }
            v
        })
    }

    /// One constructor of kind `cv` from the lab at `lab`, net: its first job's gain less its cost
    fn constructor_value(&self, g: &Game, eco: &Eco, lab_def: &Def, lab: Vec3, cv: &Def) -> f32 {
        // one constructor: its first job's gain less its cost (the factory's pick of the next unit)
        self.constructor_stream(g, eco, lab_def, lab, cv)
            .first()
            .copied()
            // with no job left for it, it gains nothing and costs all it costs
            .unwrap_or(0.0)
            - cv.value(self.defs.e_per_m)
    }

    /// Each constructor kind this lab makes, with its stream (`constructor_stream`): one question for the lab's output
    fn constructor_streams(&self, g: &Game, eco: &Eco, lab_def: &Def, lab: Vec3) -> std::rc::Rc<Vec<(i32, std::rc::Rc<Vec<f32>>)>> {
        let key = (lab_def.id, lab.x as i32, lab.z as i32, u64::from(eco.p_m == 1.0));
        self.memo(&self.cvs_cache, key, "lab.cvs", std::rc::Rc::new(Vec::new()), || {
            std::rc::Rc::new(
                lab_def
                    .options
                    .iter()
                    .filter_map(|&o| self.def(o))
                    .filter(|d| d.mobile && d.builder && !d.is_armed())
                    .map(|c| (c.id, self.constructor_stream(g, eco, lab_def, lab, c)))
                    .collect(),
            )
        })
    }

    /// Each further constructor's gain from this lab (gross of its cost), the 1st, 2nd, ... as the lab makes them; asked
    /// once a frame per (lab, site, constructor, prices): a lab option asks it for what it makes, for what each of our labs
    /// keeps, at face and for the plan - each a walk over every spot (rs108: `lab=72068/1848` ms/calls at 12:00, 86-96% of
    /// the builders' time, 84-91 s of real time a game minute)
    fn constructor_stream(&self, g: &Game, eco: &Eco, lab_def: &Def, lab: Vec3, cv: &Def) -> std::rc::Rc<Vec<f32>> {
        let _all = TimeOnDrop::new(self, "lab.cvall");
        // valued once an update, on the economy as the update found it, as a player assigns all their builders from one
        // look: keyed on every economy figure, each builder's pick changed them and the next builder valued every
        // constructor over every spot again (rs266 37:00 replayed: 848 builder picks a game minute, 23753 constructor
        // values over 1.17M spots, `lab=28531` ms - 0.3-0.8 s frames; BARb, acting far more often, never stalls). The
        // factory's own pick asks at face (metal at 1), a separate question
        let key = (
            lab_def.id,
            lab.x as i32,
            lab.z as i32,
            cv.id,
            u64::from(eco.p_m == 1.0),
        );
        // kept until the pick's news (`Forget::News`, `spot_news_key`): every pick weighs the same constructor alike until
        // then. Per frame, nothing was ever reused: the builders pick one at a time, about one pick every other frame
        // (rs266 38:00 replayed: 966 picks, 26620 constructor values computed a game minute - 27 a pick)
        self.memo(&self.cv_cache, key, "lab.cv", std::rc::Rc::new(Vec::new()), || self.constructor_value_now(g, eco, lab_def, lab, cv, None))
    }

    /// Each further wreck worker's gain (a builder with no build options: a Lazarus, a Graverobber), out of the lab at `lab`
    /// after `build` seconds: the wrecks known now that no builder of ours has taken and no foe reaches first, each raised
    /// (`rez_of`) or reclaimed, whichever pays more a second, the best first; each worker takes them until its horizon is
    /// spent, the next worker the rest. Wrecks still to come (the fights ahead) are not counted: a player builds one when
    /// there are wrecks to raise
    fn wreck_stream(&self, g: &Game, eco: &Eco, lab: Vec3, cv: &Def, build: f32, h: f32) -> Vec<f32> {
        let fills = self.reclaim_fills(g, eco, lab, cv, build, h);
        // the wreck workers we have (made or being made) fill their horizons first: the next one's gain is what is left
        // after them (rez03: the first fill was read for each, 30 Lazarus made, their raises drew the energy store to 0
        // from 12:00 to the end while metal filled)
        let have = self
            .world
            .own
            .values()
            .filter(|q| self.def(q.def).is_some_and(|d| d.mobile && d.options.is_empty() && (d.can_resurrect || d.can_reclaim)))
            .count();
        fills.into_iter().skip(have).map(|x| x.0).collect()
    }

    /// The wrecks and rocks a worker of kind `cv` out of the lab at `lab` after `build` seconds would work, as one fill of
    /// its horizon after another: (what a fill yields, the seconds it takes). The map's own rocks and trees (`map_feats`,
    /// read at the start) and the wrecks the builders' last search was told of (`feats_known`), each one no builder of
    /// ours has taken and no foe reaches first, raised (`rez_of`) or reclaimed, whichever pays more a second, the best
    /// first, walked over the ground for its kind (`walk_len`: its climb and its terrain's pace). A reclaiming constructor
    /// takes these fills as jobs beside its extractors (`constructor_value_now`), so a map strewn with reclaim weighs the
    /// lab whose constructors work it best: valued by extractors and energy only, the Construction Bot's reclaim weighed
    /// nothing in the lab choice (owner, 2026-12-09: "varied terrain with a lot of reclaim = bots")
    fn reclaim_fills(&self, g: &Game, eco: &Eco, lab: Vec3, cv: &Def, build: f32, h: f32) -> Vec<(f32, f32)> {
        let _t = TimeOnDrop::new(self, "cv.wrecks");
        let h = h - build;
        if h <= 0.0 || cv.speed <= 0.0 {
            return Vec::new();
        }
        let taken: Vec<Vec3> = self
            .world
            .own
            .values()
            .filter_map(|q| match q.job { Job::Reclaim(p) => Some((q.id, p)), _ => None })
            .flat_map(|(id, p)| std::iter::once(p).chain(self.reclaim_queue.get(&id).cloned().unwrap_or_default()))
            .collect();
        let mut feats = self.feats_known.borrow().0.clone();
        feats.extend(self.map_feats.borrow().iter().copied());
        feats.sort_unstable();
        feats.dedup();
        let known = feats.len();
        let mut raised = 0;
        // why each wreck was left: taken by a builder of ours, past the horizon's walk, worth nothing to this worker, a foe first
        let drop = std::cell::Cell::new([0usize; 4]);
        let out = |i: usize| {
            let mut d = drop.get();
            d[i] += 1;
            drop.set(d);
        };
        // a worker reclaims all it reaches from where it stands, as a player area-reclaims a field: the features fall into
        // cells it reaches whole from the cell's middle (a square of side build distance x sqrt 2), one walk a cell. Walked
        // to one by one from the lab, Canis River's 1,764 trees came to 189 fills of 2-3 trees each (v1a29 replayed, 1:30:
        // `armch ... reclaim=1969/189`), and every tree was a walk read
        let side = (cv.build_distance * std::f32::consts::SQRT_2).max(1.0);
        // each cell: (value, work seconds, raised count, sum of places, count)
        let mut cells: BTreeMap<(i32, i32), (f32, f32, usize, Vec3, f32)> = BTreeMap::new();
        let t_feats = TimeOnDrop::new(self, "cv.feats");
        for f in feats {
            // a rock the world read found gone holds nothing (its id stays in the map's list)
            let Some(((m1, e1, t1, lk), p)) = g.feature_held(f) else { continue };
            if taken.iter().any(|t| t.d2(&p) <= f32::EPSILON) {
                out(0);
                continue;
            }
            if lab.d2(&p) > cv.speed * h {
                out(1);
                continue;
            }
            let reclaim = (cv.can_reclaim && cv.reclaim_speed > 0.0)
                .then(|| ((m1 * eco.p_m + e1 * eco.p_e) * lk, t1 * lk / cv.reclaim_speed));
            let raise = self.rez_of(g, eco, cv, f, lk);
            // raised or reclaimed, whichever pays more a second of the work (the walk is the cell's, shared)
            let Some((v, t, r)) = [reclaim.map(|(v, t)| (v, t, false)), raise.map(|(v, t)| (v, t, true))]
                .into_iter()
                .flatten()
                .filter(|&(v, _, _)| v > 0.0)
                .max_by(|a, b| (a.0 / a.1.max(f32::EPSILON)).total_cmp(&(b.0 / b.1.max(f32::EPSILON))))
            else {
                out(2);
                continue;
            };
            let c = cells.entry(((p.x / side).floor() as i32, (p.z / side).floor() as i32)).or_insert((0.0, 0.0, 0, Vec3::new(0.0, 0.0, 0.0), 0.0));
            c.0 += v;
            c.1 += t;
            c.2 += usize::from(r);
            c.3 = Vec3::new(c.3.x + p.x, c.3.y + p.y, c.3.z + p.z);
            c.4 += 1.0;
        }
        std::mem::drop(t_feats);
        let _t_cells = TimeOnDrop::new(self, "cv.cells");
        let n_cells = cells.len();
        let mut jobs: Vec<(f32, f32, usize)> = Vec::new();
        for (_, (v, t, r, sum, n)) in cells {
            let p = Vec3::new(sum.x / n, sum.y / n, sum.z / n);
            // over the ground for its kind where the ground knows it (a field it can't reach is none of its work)
            // (nor one no ground of its kind comes within its build reach of: a ship's trees inland, `start::works_at`)
            let len = if cv.path_type >= 0 {
                if !super::start::works_at(self, cv.path_type, lab, p, cv.build_distance) {
                    out(1);
                    continue;
                }
                match super::start::walk_len_read(self, g, cv.path_type, p, lab, cv.build_distance) {
                    Some(l) => l,
                    None => {
                        out(1);
                        continue;
                    }
                }
            } else {
                (lab.d2(&p) - cv.build_distance).max(0.0)
            };
            // along: `len` is the ground's walk for its kind, or the line for one that flies
            let walk = len / cv.speed;
            // a cell it can't finish in the horizon yields the share it works
            let work = t.min((h - walk).max(0.0));
            if work <= 0.0 {
                out(1);
                continue;
            }
            // a foe there before the work ends takes the worker, not the wreck, unless our fighters cover the wreck before
            // it comes: it meets our guns first, as their builders do in the deny test (rez02: 262 of 270 wrecks out for
            // a foe, the field our army held among them; 3 raises a game)
            let foe = self.foe_reach(g, p);
            if foe <= build + walk + work && self.our_guard_reach(p) >= foe {
                out(3);
                continue;
            }
            jobs.push((v * work / t.max(f32::EPSILON), walk + work, r));
        }
        jobs.sort_by(|a, b| (b.0 / b.1.max(f32::EPSILON)).total_cmp(&(a.0 / a.1.max(f32::EPSILON))));
        let worked = jobs.len();
        // each worker in turn fills its horizon with the best left
        let mut stream: Vec<(f32, f32)> = Vec::new();
        let (mut sum, mut used) = (0.0, 0.0);
        for (v, t, r) in jobs {
            if used + t > h && used > 0.0 {
                stream.push((sum, used));
                (sum, used) = (0.0, 0.0);
            }
            if t <= h {
                sum += v;
                used += t;
                raised += r;
            }
        }
        if sum > 0.0 {
            stream.push((sum, used));
        }
        if cv.options.is_empty() {
            self.cv_note.borrow_mut().insert(
                (cv.id, eco.p_m == 1.0),
                format!(
                    "[wrecks={known} cells={n_cells} worth={worked} raised={raised} h={h:.0} stream={} out=taken:{} far:{} naught:{} foe:{}]",
                    stream.iter().map(|v| format!("{:.0}", v.0)).collect::<Vec<_>>().join("/"),
                    drop.get()[0],
                    drop.get()[1],
                    drop.get()[2],
                    drop.get()[3]
                ),
            );
        }
        stream
    }

    /// The gain of the constructor the lab `lab_id` is making now, its own (gross of its cost): the next constructor's,
    /// with the one in the lab left out of the crew that takes the jobs first. Read as `constructor_gain`, the one in the
    /// lab was already in that crew and the gain was the next one's after it, 0 while it was the first: the commander never
    /// boosted the first constructor (sim gateQ f=4411: `cv=0 saved=11.0`, a Solar at `v=242` taken; the Construction
    /// Vehicle done alone at 2:47; the same-map winners' commanders on the plant for their first, done at 1:31-1:46).
    /// Asked only when a builder weighs the lab while it makes a constructor, so not kept
    pub(crate) fn constructor_gain_own(&self, g: &Game, eco: &Eco, lab_def: &Def, lab_id: i32, lab: Vec3, cv: &Def) -> f32 {
        self.constructor_value_now(g, eco, lab_def, lab, cv, Some(lab_id)).first().copied().unwrap_or(0.0).max(0.0)
    }

    /// What a constructor `cv` out of the lab `lab_def` at `lab` is weighed by at every spot, whatever the spot: its build
    /// and life, the fighter its metal becomes, what our spending has room for. Taken once for a walk over the spots, by a
    /// pick (`constructor_value_now`) or by the news' refresh (`spot_refresh`), so all its spots are weighed on one economy.
    /// It has no kinds of extractor yet (`spot_kinds`)
    fn spot_ask(&self, g: &Game, eco: &Eco, lab_def: &Def, lab: Vec3, cv: &Def) -> SpotAsk {
        let h = self.horizon(g);
        let ev = self.defs.e_per_m;
        let (lab_bp, draw) = (lab_def.build_speed, self.lab_draw(lab_def).0);
        // the metal an extractor brings is worth what the lab turns it into, as a builder's extractor job prices it: the
        // force that metal makes in this lab's best fighter while the enemy puts the same metal into theirs (the square law
        // gives each later unit less), or the metal itself where nothing would make more of it (rs046: a Pawn valued at
        // 15x its cost by the share it moves, a Construction Bot at its extractors' bare metal - first one at 4:33)
        let fighter = lab_def
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| self.is_fighter(d))
            .map(|d| (d, d.value(ev).max(f32::EPSILON)))
            .max_by(|a, b| {
                ((self.fighter_value(a.0) - a.1) / a.1)
                    .total_cmp(&((self.fighter_value(b.0) - b.1) / b.1))
            });
        // only the metal that comes in before the armies meet can fight there: a fighter's value is the share it moves at
        // that meeting, and metal arriving after it changes no share there - it is metal, at its price. Valued as force
        // at the meeting, an extractor's yield over the whole horizon outweighed the fighters that decide it (rs054: the
        // lab made only Construction Bots 5:30-9:45, 22 by 10:00 against the winners' 7, armck 17 -> 38 as they grew)
        let meet = self.meet_secs();
        // `m` comes evenly over `span` seconds from `from` on; the part before the meeting is force, the rest is metal
        let build = cv.build_time / lab_bp.max(f32::EPSILON);
        // how long our constructors live in this game: their seconds at risk (the dead ones' lives and the living ones'
        // ages) over the deaths (the mean of an exponential life). A constructor gets its job's worth only if it lives
        // to finish the job, and is lost in the meantime with the rest of that chance (rs047: 151 Construction Bots,
        // 131 died to raiders in sight, each valued as if it lived the whole horizon)
        // - and this kind's own life once one of it has died: what kills one kind passes another by (their Fighters
        // shoot aircraft only). One life for all, the Air Plant kept making Construction Aircraft under three of their
        // Fighters, `armca=15.505 life=276` while 29 constructors had died (owner's game 2026-12-19 f=27286; owner: "you
        // keep building air constructors when there are 3 enemy fighter airplanes above your base")
        let alive = |kind: Option<i32>| -> f32 {
            self.world
                .own
                .values()
                .filter(|o| {
                    o.done
                        && kind.is_none_or(|k| o.def == k)
                        && self.def(o.def).is_some_and(|d| d.builder && d.mobile && !d.commander)
                })
                .map(|o| seconds(g.frame - o.born))
                .sum()
        };
        let life = match self.world.builder_dead_kind.get(&cv.id).filter(|k| k.0 > 0) {
            Some(&(n, s)) => (alive(Some(cv.id)) + s) / n as f32,
            None if self.world.builder_dead > 0 => (alive(None) + self.world.builder_dead_s) / self.world.builder_dead as f32,
            None => f32::INFINITY,
        };
        let want = (eco.dem_m + draw - eco.m_inc).max(0.0);
        let room = (eco.m_sto - eco.m_cur).max(0.0);
        // energy at its face, as a builder's pick records it: the metal it lets our spending use while short, else the
        // converter's rate. Not p_e: p_e is built from what our labs' orders record, and a lab that recorded a
        // constructor valued at p_e priced the next one higher (rs034: pM 1 -> 188563 in seven minutes, the lab made
        // only constructors)
        let pe = if eco.dem_e > eco.e_inc && eco.dem_e > 0.0 {
            (eco.dem_m / eco.dem_e).max(eco.e_floor)
        } else {
            eco.e_floor
        };
        SpotAsk {
            lab_def: lab_def.id,
            lab,
            cv: cv.id,
            build,
            h,
            meet,
            fighter: fighter.map(|(f, c)| (f.id, c)),
            life,
            want,
            room,
            pe,
            p_m: eco.p_m,
            p_plan: eco.p_plan,
            kinds: Vec::new(),
        }
    }

    /// What `m` metal coming evenly over `span` seconds from `from` on is worth to the lab of `a`, at the metal price `p_m`:
    /// the part before the armies meet as its best fighter's force, the rest as metal (`spot_ask`)
    fn ask_worth(&self, a: &SpotAsk, m: f32, from: f32, span: f32, p_m: f32) -> f32 {
        let (meet, fighter) = (a.meet, a.fighter.and_then(|(f, c)| self.def(f).map(|d| (d, c))));
        let early = if span > 0.0 {
            m * ((meet - from) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let bare = m * p_m;
        // none of it before the meeting: no units added, no share moved - the metal alone, without the force model
        // (rs266 37:50 replayed: every one of 83484 spot values had nothing before the meeting, the force model
        // answered 0 - or 0.004 of rounding - at 13 us a spot, `cv.line=17522` ms a game minute)
        if early <= 0.0 {
            return bare;
        }
        fighter.map_or(bare, |(f, c)| {
            bare.max(self.force_value(f, early / c, early) + (m - early) * p_m)
        })
    }

    /// The extractor kind `opt` as the constructor of `a` builds it: its build seconds, the metal our spending has room for
    /// with it, and the spots open to it
    fn spot_kind(&self, g: &Game, eco: &Eco, a: &SpotAsk, opt: i32, shared: bool, ext: &Extractors) -> Option<SpotKind> {
        let (cv, d) = (self.def(a.cv)?, self.def(opt).filter(|d| d.is_mex())?);
        let tb = self.build_secs(eco, cv.build_speed, d);
        // the new constructor is a spender too: while it builds it draws its job's metal, so the metal its extractors
        // bring is spent by it at least - capped by our spending without it, the extractor counted nothing while the
        // bank was full and the lab the only spender (rs057: no Construction Bot 3:00-8:00, banked=1665/1700, the
        // extractors 9-10 from 5:00 to 10:00 while BARb's went 9 -> 17)
        let want = a.want + d.cost_m / tb.max(1.0 / FPS);
        Some(SpotKind { opt, tb, want, shared, open: self.cv_open_spots(g, opt, d, ext) })
    }

    /// The key one spot's outcome is kept by (`cv_spot_cache`): the lab, its site, the constructor, the price of metal (at
    /// face or the plan's), the extractor and the spot
    fn spot_key(a: &SpotAsk, opt: i32, si: usize, face: bool) -> (i32, i32, i32, i32, u64, i32, usize) {
        (a.lab_def, a.lab.x as i32, a.lab.z as i32, a.cv, u64::from(face), opt, si)
    }

    /// One spot weighed for one constructor out of one lab (`a`): the best job there of the kinds it builds, as (value, value
    /// lost a second it waits, seconds it holds a builder, shared with our builders); none when it is worth nothing or was
    /// passed over. Kept in `cv_spot_cache`, so a spot is weighed once for each lab, constructor and price until the
    /// constructors' news. `raid`: `spot_hold` this frame. `behind`: the walk still has spots to weigh, so what lies behind
    /// a worthless one is noted (`SpotWalk::no_job`)
    fn weigh_spot(
        &self,
        g: &Game,
        a: &SpotAsk,
        w: &mut SpotWalk,
        si: usize,
        raid: (f32, f32, f32),
        behind: bool,
    ) -> Option<(f32, f32, f32, bool)> {
        let cv = self.def(a.cv)?;
        let ev = self.defs.e_per_m;
        let (whole, raider, ready) = raid;
        let lives = |secs: f32| (-secs / a.life).exp();
        let kept_at = |opt: i32, si: usize, face: bool| Self::spot_key(a, opt, si, face);
        let kept_key = |opt: i32, si: usize| kept_at(opt, si, a.p_m == 1.0);
        let lists = self.own_lists();
        let stands = |si: usize| {
            let p = self.spots[si].pos;
            (p.d2(&self.enemy_home), lists.fighters.iter().map(|f| f.0.d2(&p)).fold(f32::INFINITY, f32::min))
        };
        // (the spot's best job of any kind; the spot's work counted once, whatever kinds it weighs: `cv.spot`)
        let mut best: Option<(f32, f32, f32, bool)> = None;
        let mut t_spot = None;
        for &SpotKind { opt, tb, want, shared, ref open } in &a.kinds {
            let Some(d) = self.def(opt) else { continue };
            let Some(&(_, ox)) = open.iter().find(|e| e.0 == si) else {
                continue;
            };
            // (None: passed over on its bound)
            let kept = self.cv_spot_cache.peek(&kept_key(opt, si));
            let (away, brings) = (a.lab.d2(&self.spots[si].pos), self.spots[si].metal * (d.extracts - ox));
            if let Some(k) = kept {
                if let Some((v, rate, dur)) = k {
                    if best.is_none_or(|b| v > b.0) {
                        best = Some((v, rate, dur, shared));
                    }
                }
                // (only a walk with spots left to weigh asks what lies behind this one)
                if behind && k.is_none_or(|x| x.0 <= 0.0) {
                    let (foe, guard) = stands(si);
                    w.no_job.push((opt, self.spots[si].pos, away, brings, foe, guard));
                }
                continue;
            }
            let (foe_at, guard) = stands(si);
            if w.no_job.iter().any(|x| {
                x.0 == opt && x.2 < away && x.1.d2(&self.spots[si].pos) < away && x.3 >= brings && foe_at <= x.4 && guard >= x.5
            }) {
                self.keep(&self.cv_spot_cache, kept_key(opt, si), None);
                continue;
            }
            if t_spot.is_none() {
                t_spot = Some(TimeOnDrop::new(self, "cv.spot"));
            }
            self.spot_weighed(g.frame);
            let s = &self.spots[si];
            // each spot at its own hold, as a builder's job reads it: what of ours reaches it before the raid has
            // killed it, not the whole army and the commander at home (rs107 2:38: `armck=5.86` over `armpw=4.31` at
            // held=0.81 - the commander's strength counted at every spot - while three Incisors chased the two
            // constructors we had off every far spot; extractors stayed at 4 from 3:00 to 5:00)
            // the same from every lab site and lab: worked out once a set (spot_hold_cache), the misses counted
            // as the work (`cv.hold_miss`); a kept hold read is a map lookup, not a part (v1a02 replayed, 18:00-19:00:
            // `cv.hold=20868` calls, nearly all of them the hold read again for another lab, site or constructor)
            // - once for the piece of the map the spot lies in (`area_of`), whichever extractor: spots side by side face the
            //   same raid. Asked for each spot and kind, 16,889 holds were worked out in 31 minutes (v1a80 replayed, up to
            //   1,013 a minute), 98% of them within .10 of their piece's
            // - what differs from spot to spot inside a piece stays the spot's own: a tower of theirs that reaches it, and
            //   how long the extractors on it have lived
            let (held, back, won, raid, en_raid) = self.memo(&self.spot_hold_cache, (super::ground::area_of(&s.pos), a.build.to_bits()), "cv.hold_miss", Default::default(), || {
                let (raid, en_raid, arrive) =
                    self.raid_aimed(g, s.pos, ready, raider, || self.raid_first(g, s.pos, ready, raider));
                // held too by the army our plan's lab makes by the time the raid comes, as the plan counts it
                // (`plan_held`): the lab's constructor is the one the plan leaves its jobs to. Less the fighters this lab
                // would make in the seconds it makes the constructor instead: counted in full, the same seconds paid for
                // both (owner's game of 2026-12-23 f=5115: a Construction Vehicle at 26.2 over a Brute at 10.4 for the spot
                // (5664,768) read held .92, one fighter of ours alive from 2:43 to 5:03, a Grunt on it at 5:55)
                let held = self
                    .spot_held_memo(s.pos, d, &raid, en_raid, whole, None)
                    .max(self.plan_held(g, &raid, arrive, a.build));
                let (back, won) = self.retake_memo(s.pos, &raid, held);
                (held, back, won, std::rc::Rc::new(raid), en_raid)
            });
            let towered = self.tower_covers(s.pos, d);
            let (back_raid, won_raid) = if towered { (0.0, 0.0) } else { (back, won) };
            let life = self.spot_life(g, s.pos, d);
            // when their raid can be at the spot: one walk for the spot, the same for every lab, site, constructor, kind and
            // price that weighs it this frame. Worked out inside `value`, it was walked again at each of its calls, some
            // three times a weighing: about half of `cv.spot`'s 3,574 ms (v1a42 replayed to 21:00, 27,983 weighings)
            let raid_key = (s.pos.x as i32, s.pos.z as i32, ready.to_bits(), raider.to_bits());
            let raid_at = self.memo(&self.spot_raid_cache, raid_key, "cv.raid_miss", f32::INFINITY, || {
                self.raid_home(s.pos, ready, raider)
            });
            // the spot's value at a travel time `tt` (seconds to the spot plus the lab's build); `bound`: without the
            // rebuild, the one term that can fall as the travel grows (a spot reached too late to be raided and built
            // again owes no rebuild) - every other term falls with the travel: less time kept, more exposed
            // `reach`: when a raider is at the spot, the one from their base or one we follow (`raid_come`); a bound knows
            // none, and is no less for it
            let value = |tt: f32, reach: Option<f32>, p_m: f32| -> (f32, [f32; 6]) {
                let bound = reach.is_none();
                // kept as a builder's extractor job is: safe until a raider can be there, our share after, and only the
                // metal something spends (our spenders' draw beyond the income, a second lab like this one included)
                let left = (a.h - tt - tb).max(0.0);
                let safe = if towered {
                    0.0
                } else {
                    (raid_at - tt - tb).clamp(0.0, left)
                };
                // and won back after a raid, rebuilt, as the builder's job counts it: without it every spot a raid could
                // reach read as lost for good to a new constructor, while the same spot was worth taking to the commander
                // (rs159: one Construction Bot all game, at 1:16, armck missing from the lab's picks from 2:32; held=0.00 at
                // every spot, one extractor of ours against BARb's 3-4, swing at 11:00)
                let (back, won) = if towered {
                    (left, 0.0)
                } else {
                    (back_raid, won_raid)
                };
                let again = (left - safe - back - tb).max(0.0);
                let (spot_kept, spot_met) = Self::spot_odds(life, tb, left);
                let kept =
                    (safe + (left - safe) * held + (1.0 - held) * won * again).min(spot_kept);
                let rebuild = if again > 0.0 {
                    d.value(ev) * (1.0 - held) * won
                } else {
                    0.0
                };
                // a raider there before it stands meets its frame, as the builder this constructor becomes will reckon it
                // (`frame_deal`). A spot worth nothing even without it was passed over at its bound
                let raw = s.metal * (d.extracts - ox);
                let frame = reach.map(|r| (r, tt, tb)).filter(|_| !towered);
                let (kept, paid, _) = frame.map_or((kept, d.value(ev), 1.0), |t| {
                    frame_deal(kept, d.value(ev), d.value(ev), t, true, || {
                        let met = crate::brain::FrameMeet::new(d.health, tt, tb, t.0);
                        self.frame_held_memo(s.pos, d, &raid, en_raid, whole, met)
                    })
                });
                let m = (raw * kept).min(want * left + a.room);
                // the spot's record is what happened with whatever guard we had: not discounted by the hold again (rs182)
                let risk = cv.value(ev)
                    * ((1.0 - held)
                        * exposure(reach.map_or(raid_at, |r| r.min(raid_at)), tt + tb))
                    .max(spot_met);
                let lost = risk.max(cv.value(ev) * (1.0 - lives(tt + tb)));
                let got = self.ask_worth(a, m, tt + tb, left, p_m);
                (
                    lives(tt + tb) * (got + energy_rate(d, g) * a.pe * kept)
                        - paid
                        - if bound { 0.0 } else { rebuild }
                        - lost,
                    [tt, kept, left, m, got, lost],
                )
            };
            // the path is no shorter than the straight line, so the value at the line's travel time bounds the spot's: a
            // spot worth nothing even then is no job for anyone and is passed over without the engine's path (rs267
            // live 18:00: `path@cv.mexloop=4987/66204` ms/queries a game minute, `options=14663/191`)
            // and at the other price too, from the same walk and hold: the factory's pick asks each constructor at face
            // (metal at 1) and the lab valuation at the plan's price, and the spot's value differs only by the price
            // its metal is worth at. Each asked on its own, every spot was walked and valued twice on each news (v1a02
            // replayed 18:00-19:00: 14 lab, site, constructor and extractor keys, each 1,029 spots at the plan's price
            // and 402 more at face)
            let other_p = if a.p_m == 1.0 { a.p_plan } else { 1.0 };
            let face_too = other_p != a.p_m && !self.cv_spot_cache.has(&kept_at(opt, si, other_p == 1.0));
            let line_tt = self.travel_line_secs(cv, a.lab, s.pos) + a.build;
            let (line_v, line_p) = value(line_tt, None, a.p_m);
            if w.passed.as_ref().is_none_or(|b| line_v > b.0) {
                w.passed = Some((line_v, si, line_p));
            }
            // and a kind that can't beat the spot's best kind even at the line's travel is not the spot's job
            let passed = line_v <= 0.0 || best.is_some_and(|b| !face_too && line_v <= b.0);
            let face_passed = face_too && value(line_tt, None, other_p).0 <= 0.0;
            if face_passed {
                self.keep(&self.cv_spot_cache, kept_at(opt, si, other_p == 1.0), None);
            }
            if passed {
                // (worth nothing, not only less than another kind at the same spot)
                if line_v <= 0.0 {
                    w.no_job.push((opt, s.pos, away, brings, foe_at, guard));
                }
            }
            if passed && (!face_too || face_passed) {
                self.keep(&self.cv_spot_cache, kept_key(opt, si), None);
                continue;
            }
            let tt = self.travel_secs(g, cv, a.lab, s.pos) + a.build;
            let reach = Some(self.raid_come(g, s.pos, (ready, raider), tt, None));
            let (v, parts) = value(tt, reach, a.p_m);
            let face = (face_too && !face_passed).then(|| value(tt, reach, other_p));
            if let Some((fv, fp)) = face {
                let rate = fp[4] / fp[2].max(f32::EPSILON);
                self.keep(&self.cv_spot_cache, kept_at(opt, si, other_p == 1.0), Some((fv, rate, fp[0] - a.build + tb)));
            }
            if passed {
                self.keep(&self.cv_spot_cache, kept_key(opt, si), None);
                continue;
            }
            if v <= 0.0 {
                w.no_job.push((opt, s.pos, away, brings, foe_at, guard));
            }
            if w.seen.as_ref().is_none_or(|b: &(f32, usize, f32, [f32; 6])| v > b.0) {
                w.seen = Some((v, si, held, parts));
            }
            // (a second's wait loses a second of its metal at the share it is kept; it holds the builder for the walk
            // from the last job - the lab's walk stands in for it - and its build)
            let rate = parts[4] / parts[2].max(f32::EPSILON);
            let job = (v, rate, parts[0] - a.build + tb);
            self.keep(&self.cv_spot_cache, kept_key(opt, si), Some(job));
            if best.is_none_or(|b| job.0 > b.0) {
                best = Some((job.0, job.1, job.2, shared));
            }
        }
        drop(t_spot);
        best
    }

    /// Counts one spot worked out for one constructor and extractor (`weigh_spot`), whoever asked: the frame's count, and
    /// the minute's largest with its frame (`[ANV-SPOTS] most`). Counted where the work is done, so no share of it is
    /// left out by being named something else
    fn spot_weighed(&self, f: i32) {
        let (at, n) = self.spots_frame.get();
        let n = if at == f { n + 1 } else { 1 };
        self.spots_frame.set((f, n));
        let (_, most, all) = self.spots_most.get();
        self.spots_most.set(if n > most { (f, n, all + 1) } else { (self.spots_most.get().0, most, all + 1) });
    }

    /// Note a walk over the spots a pick asked for, for the constructors' next news (`con_news_read`). A walk the set in
    /// use lacks is queued to be worked out over the next frames: in the set under way, or else into the one in use
    /// (`cv_late`)
    fn spot_asked(&self, g: &Game, eco: &Eco, a: &SpotAsk) {
        if a.kinds.is_empty() {
            return;
        }
        let key = a.key();
        let opts: Vec<(i32, bool)> = a.kinds.iter().map(|k| (k.opt, k.shared)).collect();
        self.cv_asked.borrow_mut().insert(key, (a.lab, opts.clone(), self.con_for.get()));
        let under_way = self.cv_next.borrow().as_ref().map(|r| r.asks.iter().any(|x| x.0.key() == key));
        let queued = under_way.unwrap_or_else(|| {
            self.cv_seen.borrow().contains_key(&key) || self.cv_late.borrow().iter().any(|x| x.0 .0.key() == key)
        });
        if queued {
            return;
        }
        let Some(x) = self.spot_queue(g, eco, key, a.lab, &opts) else { return };
        match self.cv_next.borrow_mut().as_mut() {
            Some(r) => r.asks.push(x),
            None => self.cv_late.borrow_mut().push((x, crate::cause::now())),
        }
    }

    /// The site a walk over the spots is read from: its own when the set in use has it, else the nearest site the same lab
    /// and constructor were weighed from, until its own spots are worked out (`spot_asked`); none when the set has no walk
    /// of that lab and constructor. A planned lab's site moves a little as the base grows, and every spot was weighed anew
    /// for every lab kind in the pick that moved it: 742 in one frame at f=12151, 7 walks (v1a42 replayed)
    fn spot_site(&self, a: &SpotAsk) -> Option<Vec3> {
        let key = a.key();
        let seen = self.cv_seen.borrow();
        if seen.contains_key(&key) {
            return Some(a.lab);
        }
        seen.iter()
            .filter(|(k, _)| (k.0, k.3, k.4) == (key.0, key.3, key.4))
            .map(|(_, w)| w.0)
            .min_by(|x, y| x.d2(&a.lab).total_cmp(&y.d2(&a.lab)))
    }

    /// One walk of a refresh: the constructor out of its lab as it stands now (`spot_ask`), and the spots open to the
    /// extractors it was weighed by, the nearest to the lab first (`SpotWalk::no_job` reads what lies behind them)
    fn spot_queue(&self, g: &Game, eco: &Eco, key: AskKey, lab: Vec3, opts: &[(i32, bool)]) -> Option<(SpotAsk, SpotWalk, Vec<usize>)> {
        let (lab_def, cv) = (self.def(key.0)?, self.def(key.3)?);
        let mut eco = eco.clone();
        eco.p_m = if key.4 == 1 { 1.0 } else { eco.p_plan };
        let mut a = self.spot_ask(g, &eco, lab_def, lab, cv);
        let ext = self.extractors();
        a.kinds = opts.iter().filter_map(|&(o, s)| self.spot_kind(g, &eco, &a, o, s, &ext)).collect();
        let mut at: Vec<usize> = a.kinds.iter().flat_map(|k| k.open.iter().map(|&(si, _)| si)).collect();
        at.sort_unstable();
        at.dedup();
        at.sort_by(|&x, &y| lab.d2(&self.spots[x].pos).total_cmp(&lab.d2(&self.spots[y].pos)).then(x.cmp(&y)));
        Some((a, SpotWalk::default(), at))
    }

    /// The constructors' news (`memo::Forget::ConNews`): the spots changed (`spot_news`), so what a new constructor is worth
    /// at each is weighed again, one spot a frame (`spot_refresh`), for the walks asked since the last time. The picks read
    /// the last whole set until the new one is whole. With nothing asked the news waits for the first walk that is: turned at
    /// once, the set was left empty and the next pick weighed every walk whole (739 in one frame, v1a42 f=12151).
    /// Weighed at the first pick after the news, every spot for every lab, site and constructor came in that one frame: 840
    /// at f=6796, 7 to 11 walks over the same 120 spots, 51,144 of 58,874 of them walks the last set held too (v1a42
    /// replayed to 21:00)
    fn con_news_read(&self, g: &Game, eco: &Eco) {
        let n = self.spot_news.get().0;
        if self.con_for.get() == n || self.cv_next.borrow().is_some() || self.cv_asked.borrow().is_empty() {
            return;
        }
        self.con_for.set(n);
        // (a walk still being worked out into the set in use was asked too: it goes on in the new one)
        self.cv_late.borrow_mut().clear();
        // (kept, not taken: emptied, the news of two events with no pick between found nothing to weigh at the second)
        last_asked(&mut self.cv_asked.borrow_mut());
        let asked = self.cv_asked.borrow().clone();
        let asks = asked.iter().filter_map(|(k, (lab, opts, _))| self.spot_queue(g, eco, *k, *lab, opts)).collect();
        *self.cv_next.borrow_mut() = Some(SpotRefresh { asks, cause: crate::cause::now(), began: g.frame });
    }

    /// The spot values one spot further, for this frame: of the constructors' next set, or, with none under way, of the walks
    /// the set in use lacks (`cv_late`)
    pub fn spot_refresh(&self, g: &Game) {
        let next = self.cv_next.borrow_mut().take();
        if let Some(mut r) = next {
            let _c = crate::cause::Bound::new(r.cause);
            let _d = crate::cause::Decider::new();
            let raid = self.spot_hold(g);
            let n = self.con_news.get();
            self.spot_sides();
            self.con_news.set(n + 1);
            self.cv_spot_cache.turn(self.stamp_of(self.cv_spot_cache.forget));
            if self.spot_step(g, raid, r.asks.iter_mut()) {
                self.spot_sides();
                self.con_news.set(n);
                *self.cv_next.borrow_mut() = Some(r);
            } else {
                self.spots_whole(g, r);
            }
            return;
        }
        let mut late = std::mem::take(&mut *self.cv_late.borrow_mut());
        let Some(cause) = late.first().map(|x| x.1) else { return };
        let _c = crate::cause::Bound::new(cause);
        let _d = crate::cause::Decider::new();
        let raid = self.spot_hold(g);
        self.cv_spot_cache.turn(self.stamp_of(self.cv_spot_cache.forget));
        self.spot_step(g, raid, late.iter_mut().map(|x| &mut x.0));
        // a walk with every spot worked out is read from its own site from here on, and what was kept on another's is news
        let (done, left): (Vec<_>, Vec<_>) = late.into_iter().partition(|x| x.0 .2.is_empty());
        if !done.is_empty() {
            self.cv_seen.borrow_mut().extend(done.into_iter().map(|((a, w, _), _)| (a.key(), (a.lab, w.kept()))));
            let (n, k) = self.news.get();
            self.news.set((n + 1, k));
        }
        *self.cv_late.borrow_mut() = left;
    }

    /// One spot worked out for every walk of `asks` that has it left: the first walk's nearest, for its raid and its hold
    /// are the same for all of them. Whether there was one
    fn spot_step<'a>(
        &self,
        g: &Game,
        raid: (f32, f32, f32),
        asks: impl Iterator<Item = &'a mut (SpotAsk, SpotWalk, Vec<usize>)>,
    ) -> bool {
        let mut asks: Vec<_> = asks.collect();
        let Some(si) = asks.iter().find_map(|x| x.2.first().copied()) else { return false };
        for (a, w, left) in asks.iter_mut().map(|x| &mut **x) {
            if let Some(i) = left.iter().position(|&x| x == si) {
                left.remove(i);
                self.may_take(SPOT, 1);
                self.weigh_spot(g, a, w, si, raid, true);
            }
        }
        true
    }

    /// The new set of spot values is whole and in place (`spot_refresh`): what was kept on the old one is news. A lab and
    /// constructor nobody asked for since the last news keeps its last walk, unweighed, for a site of it asked later to be
    /// read from (`spot_site`): one a lab, constructor and price, so the set stays bounded by what we can build
    fn spots_whole(&self, g: &Game, r: SpotRefresh) {
        let mut seen: BTreeMap<AskKey, (Vec3, SpotWalk)> =
            r.asks.iter().map(|x| (x.0.key(), (x.0.lab, x.1.kept()))).collect();
        let of = |k: &AskKey| (k.0, k.3, k.4);
        for (k, w) in std::mem::take(&mut *self.cv_seen.borrow_mut()) {
            if !seen.keys().any(|x| of(x) == of(&k)) {
                seen.insert(k, w);
            }
        }
        let new: std::collections::BTreeSet<AskKey> = r.asks.iter().map(|x| x.0.key()).collect();
        for k in self.cv_spot_next.keys() {
            let of = (k.0, k.1, k.2, k.3, k.4);
            if seen.contains_key(&of) && !new.contains(&of) {
                if let Some(v) = self.cv_spot_next.peek(&k) {
                    self.cv_spot_cache.put(k, v);
                }
            }
        }
        *self.cv_seen.borrow_mut() = seen;
        self.hold_next.clear();
        self.cv_spot_next.clear();
        let (n, k) = self.news.get();
        self.news.set((n + 1, k));
        g.log(&format!("[ANV-SPOTS] f={} whole walks={} frames={}", g.frame, r.asks.len(), g.frame - r.began));
    }

    /// The two sets of spot values change places: the one the picks read and the one being worked out (`spot_refresh`)
    fn spot_sides(&self) {
        self.spot_hold_cache.swap(&self.hold_next);
        self.cv_spot_cache.swap(&self.cv_spot_next);
    }

    /// The value of one constructor from this lab: the best job it would take on arrival, less its own cost. `without`:
    /// a lab whose constructor in the making is left out of the crew (`constructor_gain_own`)
    fn constructor_value_now(
        &self,
        g: &Game,
        eco: &Eco,
        lab_def: &Def,
        lab: Vec3,
        cv: &Def,
        without: Option<i32>,
    ) -> std::rc::Rc<Vec<f32>> {
        let t_head = TimeOnDrop::new(self, "cv.head");
        let h = self.horizon(g);
        let ev = self.defs.e_per_m;
        let lab_bp = lab_def.build_speed;
        // a builder that builds nothing (a Lazarus, a Graverobber) works the wrecks: valued by them, not by build jobs
        // (it read 0 here: no job, so never made, while 79 of the 110 1v1 winners in runs/replays.db made one)
        if cv.options.is_empty() && (cv.can_resurrect || cv.can_reclaim) {
            drop(t_head);
            return std::rc::Rc::new(self.wreck_stream(g, eco, lab, cv, cv.build_time / lab_bp.max(f32::EPSILON), h));
        }
        let mut ask = self.spot_ask(g, eco, lab_def, lab, cv);
        let build = ask.build;
        // builders free before the new one is out take the best jobs first: those standing spare (no job of ours, or
        // helping), those whose job ends within the lab's build time, and the constructors labs are making now - a new
        // constructor gets the job after theirs (rs037: 180 Construction Bots, 17-25 idle at a time; rs047: 151, as
        // builders busy for a few seconds more counted as never free and every new one was given the best job)
        let free_by = |o: &crate::world::Own| match o.job {
            Job::None | Job::Assist(_) => true,
            Job::Build { def, pos } => self.def(def).is_some_and(|b| {
                if o.spend > 0.0 {
                    return b.cost_m / o.spend - seconds(g.frame - o.job_frame) <= build;
                }
                // not drawing yet: on its way, it is free once there and its build done. Read as free, a builder
                // walking to a far extractor stood in for the new one: armck `spare=3 unspent=0` against Pawns at
                // 2:30 with the commander 55 s from its spot, two Construction Bots until 4:25 and the bank at 1116 by
                // 5:00 (sim self74; the same-map winners 4-5 constructors and 217)
                self.def(o.def).is_some_and(|od| {
                    od.build_speed > 0.0
                        && self.travel_line_secs(od, o.pos, pos) + b.build_time / od.build_speed <= build
                })
            }),
            _ => false,
        };
        let spare = self
            .world
            .own
            .values()
            .filter(|o| o.done && free_by(o) && !self.army.has(o.id))
            .filter(|o| self.def(o.def).is_some_and(|d| d.builder && d.mobile))
            .count()
            + self
                .fac_order
                .iter()
                .chain(self.fac_next.iter())
                .filter(|&(&lab, &(_, u, _))| {
                    self.lab_queued(g, lab)
                        && self.def(u).is_some_and(|d| d.builder && d.mobile)
                })
                .count();
        // what the spare builders can build: a job none of them can (an Advanced Metal Extractor, for an Advanced
        // Construction Bot among Construction Bots) is the new constructor's alone, its best taken first. Ranked behind
        // every spare builder, 40 Construction Bots that can't build a Moho Mine stood before the first Advanced
        // Construction Bot, and the advanced lab stood 89% done for 15 minutes (rs228 f=48600 `lab:armalab frame=0.89
        // v=-324 made=19043 kept=19043`; owner: "mex upgrade provides 4x more income")
        let spare_defs: Vec<i32> = self
            .world
            .own
            .values()
            .filter(|o| o.done && free_by(o) && !self.army.has(o.id))
            .filter(|o| self.def(o.def).is_some_and(|d| d.builder && d.mobile))
            .map(|o| o.def)
            .chain(
                self.fac_order
                    .iter()
                    .chain(self.fac_next.iter())
                    .filter(|&(&lab, &(_, u, _))| {
                        Some(lab) != without
                            && self.lab_queued(g, lab)
                            && self.def(u).is_some_and(|d| d.builder && d.mobile)
                    })
                    .map(|(_, &(_, u, _))| u),
            )
            .collect();
        let shared = |job: i32| {
            spare_defs
                .iter()
                .any(|&sd| self.def(sd).is_some_and(|x| x.options.contains(&job)))
        };
        // every job it could take: (value begun on arrival, value lost a second it waits, seconds it holds a builder,
        // shared with our builders). A constructor builds one job after another for its whole life; valued by its first
        // job alone, the second Construction Bot read `best=1266` (one extractor, 8x its cost) against a Peewee's 31x,
        // and the lab made one constructor in six minutes while 15 spots stood open (dying1 1:06; the winners on this map
        // made their second at 2:12-2:48 and 4-7 by 5:00, 18a204/ea2503/57d1df, extractors 14-18 by 6:00)
        let mut jobs: Vec<(f32, f32, f32, bool)> = Vec::new();
        // when each builder of ours is free for the next of them: now for one standing spare or helping, at its job's
        // end for one building, at the lab's build time for one being made (the shared jobs go to the first free)
        // (those whose own job list holds no extractor first: the open spots are not theirs, `no_spot`)
        let no_spot = self.no_spot.borrow();
        let mut frees: Vec<(bool, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done && !self.army.has(o.id))
            .filter(|o| self.def(o.def).is_some_and(|d| d.builder && d.mobile))
            .map(|o| (no_spot.contains(&o.id), match o.job {
                Job::Build { def, .. } => self.def(def).map_or(0.0, |b| {
                    if o.spend > 0.0 {
                        (b.cost_m / o.spend - seconds(g.frame - o.job_frame)).max(0.0)
                    } else {
                        0.0
                    }
                }),
                _ => 0.0,
            // and then the jobs its kept plan holds it for, each its walk and build (`Pick::busy`): read free at its job's
            // end, the commander with 15 jobs planned took every open spot one after another in the schedule, and the
            // plant's first Construction Vehicle read 419 against a Rover's fight, made after three Rovers at 3:19 (sim
            // gateR f=3750 `frees=0 s0=3799 s1=4217`; the same-map winners' plants make their constructor first, at
            // 1:31-1:46)
            } + self.plans.get(&o.id).filter(|p| !p.jobs.is_empty()).map_or_else(
                || {
                    // asked between two plans of its own: a plant's pick looks again once it has the next (`read_news`)
                    self.read_free.borrow_mut().insert(o.id);
                    0.0
                },
                |p| p.jobs.iter().map(|(j, _)| j.busy).sum::<f32>(),
            )))
            .chain(
                self.fac_order
                    .iter()
                    .chain(self.fac_next.iter())
                    .filter(|&(&lab, &(_, u, _))| {
                        Some(lab) != without
                            && self.lab_queued(g, lab)
                            && self.def(u).is_some_and(|d| d.builder && d.mobile)
                    })
                    .map(|_| (false, build)),
            )
            .collect();
        drop(no_spot);
        frees.sort_by_key(|x| !x.0);
        let not_spot = frees.iter().filter(|x| x.0).count();
        let frees: Vec<f32> = frees.into_iter().map(|x| x.1).collect();
        let straight =
            |p: Vec3| self.walk_own(cv, lab, p, cv.build_distance);
        drop(t_head);
        let t_sh = TimeOnDrop::new(self, "cv.spot_hold");
        let (whole, raider, ready) = self.spot_hold(g);
        drop(t_sh);
        let life = ask.life;
        let lives = |secs: f32| (-secs / life).exp();
        let pe = ask.pe;
        // its energy jobs, valued as a builder's energy job is: built by the base, worth what it lets our spending run
        // while energy is short (rs033: the lab waited on energy with the commander the only builder, while the lab
        // weighed a constructor by extractors alone)
        for &opt in &cv.options {
            let Some(d) = self.def(opt) else { continue };
            let er = energy_rate(d, g);
            if d.mobile || er <= 0.0 || !d.weapons.is_empty() || d.factory {
                continue;
            }
            let tt = straight(self.home) + build;
            let tb = self.build_secs(eco, cv.build_speed, d);
            let left = (h - tt - tb).max(0.0);
            // each second the lesser of its rate and the gap then (`Eco::e_gap_covered`)
            let useful = eco.e_gap_covered(tt + tb, left, er);
            let v = lives(tt + tb) * (useful * pe + (er - useful) * eco.e_floor) * left
                - d.value(ev)
                - cv.value(ev) * (1.0 - lives(tt + tb));
            // (each second it waits is a second of its energy lost; it holds the builder for its walk and its build)
            let rate = (v + d.value(ev)).max(0.0) / left.max(f32::EPSILON);
            jobs.push((v, rate, tt - build + tb, shared(opt)));
        }
        // its reclaim, a fill of its horizon at a time (`reclaim_fills`), lost with it if it dies first; any of our builders
        // that reclaims takes it too. Waiting loses none of a rock (it stays), a wreck a foe takes is out of the fills already
        let fills = if cv.can_reclaim && cv.reclaim_speed > 0.0 {
            self.reclaim_fills(g, eco, lab, cv, build, h)
        } else {
            Vec::new()
        };
        let reclaim: f32 = fills.iter().map(|x| x.0).sum();
        for &(v, used) in &fills {
            jobs.push((lives(build + used) * v, 0.0, used, true));
        }
        // the best spot worked out in this call, for the note: (value, spot, its hold, [travel, kept, left, metal, worth, lost])
        let mut walk = SpotWalk::default();
        // and the best spot passed over at the straight line's travel, for the note while none is worked out: `spot=-`
        // told nothing of why the Advanced Construction Bot's upgrades came to nothing (sim seed_od25_3 11:32-20:22:
        // `armack=0.022[best=561 ... spot=-]`, 12 Recluses and 12 Zeus out of the Advanced Bot Lab, the first Advanced
        // Construction Bot at 20:22)
        let t_mexl = TimeOnDrop::new(self, "cv.mexloop");
        let ext = self.extractors();
        let shared_jobs: usize = cv
            .options
            .iter()
            .filter(|&&o| shared(o))
            .filter_map(|&o| self.def(o).filter(|d| d.is_mex()).map(|d| (o, d)))
            .map(|(o, d)| self.cv_open_spots(g, o, d, &ext).len())
            .sum();
        // each spot's outcome, kept for the pick's update (`memo_period`, the inputs the walk reads): a walk cut short
        // goes on from where it stopped instead of again from its first spot, so it is counted spot by spot and cut
        // anywhere. Charged as one walk that can't be split, a retry had to be let over the frame's ceiling to get past
        // it, and spent that on new looks: 43 ms frames at 0:00 (vfy279 f=11 `spot=608`, then f=12 `look=425`)
        self.cv_spot_cache.turn(self.stamp_of(self.cv_spot_cache.forget));
        // the kinds of extractor it builds, each with the spots open to it. A spot holds one extractor, so it is one job, of
        // the kind worth most there, as a player decides what to put on it: a job of each kind, the schedule gave the new
        // constructor the same spot twice (v1a02 replayed 18:00-19:00: a Construction Bot's every spot a job as a Metal
        // Extractor and again as a Twilight, 14 lab, site, constructor and kind keys valued at each spot news)
        for &opt in &cv.options {
            // every spot is weighed. A bound from the straight line (never longer than the path) to pass over spots that
            // cannot beat the best found cost a force value per spot, as the spot's own value does, and passed over 421 of
            // 746460 spots a game minute: it doubled the lab's cost for nothing (rs264 decide 13:00: `cv.open=746039/6380`,
            // `force_value=11397/1403477` ms, 858k of them bounds; `lab=13548` ms a game minute)
            let Some(kind) = self.spot_kind(g, eco, &ask, opt, shared(opt), &ext) else {
                continue;
            };
            // the spare builders take the best shared jobs before the new constructor: while they outnumber every shared
            // job there is (those valued so far and every open spot of each extractor they share), none of these is left to it and its value can't change
            // - the walk is skipped, not cut short (rs266 38:00 replayed: `cv.line=18686/1377914` ms/spots a game
            // minute with ~40 builders spare)
            if shared(opt) && jobs.iter().filter(|j| j.3).count() + shared_jobs <= spare {
                continue;
            }
            ask.kinds.push(kind);
        }
        // (asked: a walk the set lacks is worked out over the next frames, and the constructors' next news weighs it again)
        self.spot_asked(g, eco, &ask);
        // until then it is read from the nearest site the same lab and constructor were weighed from; with none, it is
        // weighed whole now, as the first of its kind
        let site = self.spot_site(&ask);
        ask.lab = site.unwrap_or(lab);
        let lab = ask.lab;
        if let Some(w) = self.cv_seen.borrow().get(&ask.key()) {
            walk = w.1.clone();
        }
        // the spots not yet weighed are charged as one walk (`may_take`): charged spot by spot, a walk cut halfway
        // was begun again on every retry after the plans were played again, and the commander's first pick ran 338
        // frames (vfy279 replayed: `plan=774` a frame from f=18, picked at f=429 against f=71 live)
        let left = ask
            .kinds
            .iter()
            .map(|k| k.open.iter().filter(|&&(si, _)| !self.cv_spot_cache.has(&Self::spot_key(&ask, k.opt, si, ask.p_m == 1.0))).count())
            .sum::<usize>() as i64;
        let take = left == 0 || self.may_take(SPOT, left);
        let mut at: Vec<usize> = ask.kinds.iter().flat_map(|k| k.open.iter().map(|&(si, _)| si)).collect();
        at.sort_unstable();
        at.dedup();
        // from the nearest to the lab out, and one behind a spot that is no job is none either, for the reasons a builder's
        // own are (`job_mex`, `lost`): the walk is longer, it brings no more, it lies nearer their base and no fighter of
        // ours is nearer to it. A spot worth nothing never enters the schedule below, so leaving it out changes no value.
        // Every spot was weighed for every lab, site and constructor at each spot news: 2,000-2,800 a game minute (v1a42
        // replayed, 13:00-21:00)
        at.sort_by(|&x, &y| lab.d2(&self.spots[x].pos).total_cmp(&lab.d2(&self.spots[y].pos)).then(x.cmp(&y)));
        let spots_from = jobs.len();
        let raid = (whole, raider, ready);
        for &si in at.iter().filter(|_| take) {
            if let Some(b) = self.weigh_spot(g, &ask, &mut walk, si, raid, left > 0) {
                jobs.push(b);
            }
        }
        if site.is_none() && !ask.kinds.is_empty() {
            // (its own walk is whole now: nothing of it is left to work out)
            let key = ask.key();
            // told by name: the first of its kind is the one walk still weighed in one frame, 127 spots at f=3275 (sim ev_0)
            g.log(&format!("[ANV-SPOTS] f={} first {}>{} spots={left} pm1={}", g.frame, lab_def.name, cv.name, key.4));
            self.cv_late.borrow_mut().retain(|x| x.0 .0.key() != key);
            self.cv_seen.borrow_mut().insert(key, (lab, walk.kept()));
        }
        drop(t_mexl);
        // (on the note: each extractor kind weighed with its open spots, whether the walk ran, and the spot jobs it left
        // with the best of them, cached or new - `spot=` names only a spot worked out this call, and read `-` all game
        // for the Advanced Construction Vehicle while 2 Moho Mines stood at 20:00 against BARb's 11: sim lo_1)
        let mex_note = format!(
            "{} take={take} spot_jobs={}/{:.0}",
            ask.kinds.iter().filter_map(|k| self.def(k.opt).map(|d| format!("{}:{}", d.name, k.open.len()))).collect::<Vec<_>>().join(","),
            jobs.len() - spots_from,
            jobs[spots_from..].iter().map(|j| j.0).fold(0.0f32, f32::max)
        );
        // our builders take the jobs best first, each the next free builder's, begun later by its wait; the constructor
        // is worth what the jobs come to with it against without it (the jobs only it can build are its own). The
        // horizon bounds the wait: a job begun past it is worth nothing
        let mut jobs: Vec<(f32, f32, f32, bool, bool)> =
            jobs.into_iter().enumerate().map(|(i, j)| (j.0, j.1, j.2, j.3, i >= spots_from)).collect();
        jobs.sort_by(|a, b| b.0.total_cmp(&a.0));
        // `k` new constructors from this lab, one a lab build time after another (as the lab makes them): the jobs only
        // they can build go to the first of them free. Counted as one constructor, the advanced lab's Advanced
        // Construction Bot did its upgrades one after another, each later one worth less by its wait, and the lab read
        // as one Advanced Metal Extractor (gate21 14:25: `armack best=1270` = the one spot's `v=1270`, `lab:armalab
        // v=-5760`; built at 23:50, no Advanced Metal Extractor all game; the 1v1 winners' advanced lab at 12:42
        // median and 6 Advanced Metal Extractors by 20:00, runs/replays.db 110 winners)
        // a job begun `wait` seconds on is the same job later: its gain and its cost both come that much later, at the rate
        // the economy turns what it owns over (the horizon), so the whole of it shrinks by e^(-wait/h). Taken as its
        // gain shortened at the horizon's end with its cost paid whole (`v - rate * wait`), a Moho Mine upgrade 90 s down
        // the new constructor's queue fell from 1,057 to 520 and a third to nothing, so one Advanced Construction Vehicle
        // read as two upgrades with 47 open: 0.4-1.0 against Bulldogs and Marauders at 2-4, 2 Moho Mines at 20:00 against
        // BARb's 11 (sim mn_1 f=30559 `new=1319>1319@0s/1057>520@90s`, lo_1; 31 of 39 same-map-kind 1v1 winners in
        // runs/replays.db made the advanced constructor first)
        let later = |v: f32, wait: f32| v * (-wait / h.max(f32::EPSILON)).exp();
        let sched = |k: usize| -> f32 {
            let mut free = frees.clone();
            let ns = free.len();
            free.extend((0..k).map(|i| i as f32 * build));
            let mut sum = 0.0;
            for &(v, _, dur, sh, spot) in &jobs {
                let from = if !sh { ns } else if spot { not_spot } else { 0 };
                let Some((i, _)) = free
                    .iter()
                    .enumerate()
                    .skip(from)
                    .min_by(|a, b| a.1.total_cmp(b.1))
                else {
                    continue;
                };
                let got = later(v, free[i]);
                if got <= 0.0 || free[i] >= h {
                    continue;
                }
                sum += got;
                free[i] += dur.max(1.0 / FPS);
            }
            sum
        };
        // each further constructor's gain, as long as one adds any and comes out within the horizon: bounded by the
        // jobs there are, not by a count
        let mut stream: Vec<f32> = Vec::new();
        let mut last = sched(0);
        while (stream.len() as f32) * build < h {
            let next = sched(stream.len() + 1);
            if next - last <= 0.0 {
                break;
            }
            stream.push(next - last);
            last = next;
        }
        let best = stream.first().copied().unwrap_or(0.0);
        // (on the note: what the schedule hands the one new constructor, job by job - value, what is left of it at its
        // start, the start - to see why its gain stands below its own best job: sim mn_1 `best=505` while the best Moho
        // Mine upgrade read 637-1,865)
        let new_jobs = {
            let mut free = frees.clone();
            let ns = free.len();
            free.push(0.0);
            let mut out = Vec::new();
            for &(v, _, dur, sh, spot) in &jobs {
                let from = if !sh { ns } else if spot { not_spot } else { 0 };
                let Some((i, _)) = free.iter().enumerate().skip(from).min_by(|a, b| a.1.total_cmp(b.1)) else {
                    continue;
                };
                let got = later(v, free[i]);
                if got <= 0.0 || free[i] >= h {
                    continue;
                }
                if i == ns && out.len() < 6 {
                    out.push(format!("{v:.0}>{got:.0}@{:.0}{}", free[i], if sh { "s" } else { "" }));
                }
                free[i] += dur.max(1.0 / FPS);
            }
            format!("h={h:.0} new={}", out.join("/"))
        };
        let top = jobs.len();
        // and the build power it adds: metal our builders and labs leave unspent fills the storage and is lost; a
        // constructor spends up to its build power's draw of it - the fastest metal per second among what it builds -
        // and that metal becomes buildings at face (rs067: metal banked full 6:00-9:00 with one Construction Bot, armck
        // 1.72 against armpw 2.76: its value was extractors alone)
        let spend = cv
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| !d.mobile && d.build_time > 0.0)
            .map(|d| d.cost_m * cv.build_speed / d.build_time)
            .fold(0.0, f32::max);
        // - unspent is what the forecast's jobs leave over (`Eco::unspent_m`, the builders' plans and the labs run), and
        // the stock spread over the time the constructor works (rs072: banked 1000-1776 from 5:00 to 14:00, Pawns only,
        // builders 4-8), as the turret reads it (`job_nano`)
        // - a builder with neither a job nor a plan, and a constructor a lab is making, would spend of it first: the
        // forecast has no draw for them. One that only ends its job soon is in the forecast already. Taken off at a full
        // draw each on top of it, 3-5 of them left `power=0 unspent=0` from 3:21 to 4:56 with 12 metal/s unspent: four
        // Shellshockers in a row, no constructor begun from 3:12 to 4:55, the store full at 5:15 and 391 metal thrown
        // away (sim tw69; the same-map winners 5-7 builders at 5:00 and 7-8 at 6:00)
        let work = (h - build).max(f32::EPSILON);
        let queued = self
            .fac_order
            .iter()
            .chain(self.fac_next.iter())
            .filter(|&(&lab, &(_, u, _))| {
                Some(lab) != without
                    && self.lab_queued(g, lab)
                    && self.def(u).is_some_and(|d| d.builder && d.mobile)
            })
            .count();
        // - helping counts as jobless: a helper leaves its help for a job of its own, as a player takes a constructor
        // off a plant's guard before making another. Counted busy, 28 Construction Vehicles guarded the plants at `spare=28` and each
        // new one still read `power=2,954` (sim nw2 f=17536, after the energy share above)
        // - but only for what it would spend beyond its help: the forecast holds its help's draw already (`sim_state`, every
        // assisting builder at the rate of the job it helps), so `unspent_m` is left after it. Taken off again at a whole
        // draw, three guards of Vehicle Plant 1063 read `power=0 unspent=0/9` from 4:20 while the store filled to 2,000
        // and 19,671 metal was thrown away by 26:00; the plant made Blitzes over constructors and we lost at 30:07 (the
        // gate's game at b8c47c8, f=7816-9811; the same-map winners 5-7 builders at 5:00, ours 4)
        let helped = |t: i32| -> f32 {
            let u = self.lab_gap.get(&t).filter(|e| e.1 < 0).map(|e| e.0).unwrap_or(t);
            self.world.own.get(&u).filter(|q| !q.done).and_then(|q| self.def(q.def)).map_or(0.0, |ud| ud.cost_m / ud.build_time.max(f32::EPSILON))
        };
        let jobless: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done && matches!(o.job, Job::None | Job::Assist(_)) && !self.army.has(o.id) && !self.plans.contains_key(&o.id))
            .filter_map(|o| self.def(o.def).filter(|d| d.builder && d.mobile).map(|d| (o, d)))
            .map(|(o, d)| match o.job {
                Job::Assist(t) => (spend - d.build_speed * helped(t)).max(0.0),
                _ => spend,
            })
            .sum();
        // - and only the share of it the energy can carry (`Eco::held`): what waits for energy is spent by a producer, not
        // by build power. Counted whole, the gate's game at 4326248 made Construction Vehicles as the plant's helpers on `power` while
        // every Construction Turret and plant waited for energy (`armnanotc@62s:93`, held 0.34-0.60 from 6:00): 30 and more
        // guarded Vehicle Plant 1063, 40 died, and the army was 244 against 6,235 at 9:00 (sim nw1, runs/sim/gate)
        let over = (eco.unspent_m + eco.m_cur / work).max(0.0) * (1.0 - eco.held).clamp(0.0, 1.0);
        let unspent = (over - queued as f32 * spend - jobless).max(0.0);
        let power = lives(build) * unspent.min(spend) * (h - build).max(0.0);
        // no job left for it (the builders out before it take them all, or it builds nothing: a Rector) is a job worth
        // nothing, not f32::MIN: rs168's lab line read `armrectr=-2.2e36`
        let passed_note = walk.passed.map_or("-".to_string(), |(v, si, p)| {
            let s = &self.spots[si];
            format!(
                "-(line {:.0},{:.0}:v={v:.0} tt={:.0} kept={:.0}/{:.0} m={:.0} worth={:.0} lost={:.0})",
                s.pos.x, s.pos.z, p[0], p[1], p[2], p[3], p[4], p[5]
            )
        });
        let spot = walk.seen.map_or(passed_note, |(v, si, held, p)| {
            let s = &self.spots[si];
            format!(
                "{:.0},{:.0}:v={v:.0} tt={:.0} kept={:.0}/{:.0} held={held:.2} m={:.0} worth={:.0} lost={:.0}",
                s.pos.x, s.pos.z, p[0], p[1], p[2], p[3], p[4], p[5]
            )
        });
        self.cv_note.borrow_mut().insert(
            (cv.id, eco.p_m == 1.0),
            format!(
                "[best={best:.0} jobs={top} reclaim={reclaim:.0}/{} frees={} spare={spare} waiting={} power={power:.0} unspent={unspent:.0}/{over:.0} draw={spend:.1} want={:.1} room={:.0} life={life:.0} cost={:.0} spot={spot} mex={mex_note} {new_jobs}]",
                fills.len(),
                frees.iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join("/"),
                // the constructors the lab has queued, and the metal a second the builders out of work would still take
                format!("{queued}+{jobless:.1}"),
                ask.want,
                ask.room,
                cv.value(ev)
            ),
        );
        // gross: each constructor's metal is paid by the lab's metal (`lab_output_value`), the first's build power too
        if let Some(f) = stream.first_mut() {
            *f += power;
        } else if power > 0.0 {
            stream.push(power);
        }
        std::rc::Rc::new(stream)
    }

    /// What a lab would make now, best first, with each constructor's value at face and each fighter's batch: the one
    /// valuation both the lab (`factories`) and the plans' crew (a plan's lab makes a constructor only while this ranks
    /// one first) read. The crew made a constructor for every job left waiting while the lab, weighing the same metal in
    /// fighters, made Fleas: self27 f=1 chose the extractor first on b44 constructors (`got=388211 ... b44`), and the
    /// lab's first Construction Bot came at 2:43 after four Fleas (`armck=7.141` < `armflea=15.603` at f=3705). `lid` is
    /// the lab when it stands (its last order is its own draw), `None` for a planned one
    pub(crate) fn lab_picks(
        &self,
        g: &Game,
        eco: &Eco,
        lab: &Def,
        lpos: Vec3,
        lid: Option<i32>,
    ) -> (
        Vec<(f32, i32, &'static str)>,
        std::collections::BTreeMap<i32, f32>,
        std::collections::BTreeMap<i32, f32>,
        String,
    ) {
        let mut picks: Vec<(f32, i32, &'static str)> = Vec::new();
        self.lab_short.borrow_mut().clear();
        let mut faces: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
        let mut batches: std::collections::BTreeMap<i32, f32> =
            std::collections::BTreeMap::new();
        // the metal the lab turns into fighters by the time a raid of theirs can cross, and over the horizon: as fast
        // as its quickest kind turns metal into units, as far as the metal held and coming in pays. Every kind is
        // weighed at the same metal: on the square law's flattening curve a smaller batch always shows the better
        // return per metal, so the cheap kind won whatever it was worth metal for metal (rs092: Rover n=5 for 185
        // metal 19.97 against Blitz n=3 for 378 16.38, with one Incisor seen - force per metal 1.41 against 1.97 -
        // and the Rovers lost an extractor, a Rover and most of a Construction Vehicle to it)
        let meet = self.meet_secs();
        let rate = lab
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| d.mobile && self.is_fighter(d) && d.build_time > 0.0)
            .map(|d| d.cost_m / d.build_time)
            .fold(0.0, f32::max);
        let metal = |t: f32| (lab.build_speed * t * rate).min(eco.m_cur + eco.m_inc * t);
        let (m_first, m_last) = (metal(meet), metal(self.h.max(meet)));
        // a scout, as a player makes one: a look at their base is due and this lab makes a unit that gets there for
        // less metal tied up (its value x its build and travel time) than any member - the cheapest look, not the
        // cheapest unit. Worth the look's value beyond its cost (#133: 1v1 winners make a Rover or a Tick by ~2.8 min,
        // 312 Rovers and 180 Ticks before 6:00 in 107 games, runs/replays.db `built`; rs100 sent Pawns, the one that
        // reached their base dead at (6983,1287) having seen 50 metal)
        // (an eye in the air is that look already: `Army::eyes`)
        let look = if self.army.scout.is_none() && self.army.eyes.is_empty() {
            self.look_value()
        } else {
            0.0
        };
        // (and one a lab is already making: `ordered_look_cost`)
        let member_look = self.member_look_cost().min(self.ordered_look_cost(g));
        let mut scout_note = String::new();
        if let Some((sv, so, sc)) = lab
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|d| d.mobile && !d.builder && d.speed > 0.0 && d.los > 0.0)
            // with no place left a walker would be sent to, only an eye is a look: it goes over the old ones again
            .filter(|d| !self.army.scout_none || super::eyes::is_eye(d))
            .map(|d| {
                let c = d.value(self.defs.e_per_m).max(f32::EPSILON);
                (
                    c * (d.build_time / lab.build_speed.max(f32::EPSILON)
                        + self.walk_own(d, lpos, self.enemy_home, 0.0)),
                    d.id,
                    c,
                )
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            scout_note = format!(
                " scout={}:{sv:.0}/{member_look:.0} look={look:.0}",
                self.def(so).map_or("?", |d| d.name.as_str())
            );
            if look > sc && sv < member_look {
                picks.push(((look - sc) / sc, so, "scout"));
            }
        }
        // a lab makes only what the energy free for building pays for, and only the energy the other spenders leave: the other labs and our builders draw the same income
        // (rs202 5:00-9:59: two labs each read the whole 84/s as free and drew 110/s apiece, `[ANV-SIM] f=9000
        // flows=0.0:9.64:110.71:inf;...;0.0:9.64:110.71:inf missE=146`; energy at 0 for five minutes, a Mace
        // took 78 s and the Advanced Solar 4.5 min). This lab's own draw, if its last order is still counted
        // in the building draw, is not another's; the builders still walking to their sites draw theirs once there (`Eco::e_walk`)
        let own_e = lid
            .and_then(|l| self.fac_order.get(&l))
            .and_then(|&(_, u, _)| self.def(u))
            .filter(|u| u.build_time > 0.0)
            .map_or(0.0, |u| lab.build_speed * u.cost_e / u.build_time);
        let others_e = (eco.e_build + eco.e_walk - own_e).max(0.0);
        // - and never less than the forecast leaves over the horizon (`Eco::e_left`), what the lab was planned on and is
        // eaten on: the others' draw of this moment, held for the whole horizon, ends with their jobs. Read so, a fighter's
        // batch fell to one with 10,000-16,000 energy in store, every kind just below its cost, and a lab judged to pay when
        // it was planned was eaten as it was done: five Bot Labs, Vehicle and Aircraft Plants from f=28320 to 29910 (sim
        // vj3, the churn stop at 16:37; vk4 f=32895, both advanced labs, 5,200 metal). Whether the store pays for a unit now
        // is asked of the forecast each second, below (`e_decide`, the side's one energy decision)
        let h = self.horizon(g);
        let e_free =
            |t: f32| (eco.e_cur + (eco.e_inc - eco.e_upkeep - others_e) * t).max(eco.e_left(h) * t);
        // (the net is the store's: when the others draw more than comes in, they drain what this lab would spend.
        // Floored at nothing, the third plant read the whole store as its own while the two before it drew 222 of 214
        // coming in, and every plant started its next unit: energy at 0 from 5:30 (sim bs2, `[ANV-EUSE] f=9900
        // lab=254.7`; the stall stop gate; the 3 same-map 1v1 winners ran one plant to 6:40-10:10))
        // (the energy terms, and every kind the energy refused, on the lab's line: which kinds a lab could not start
        // is a decision's input)
        scout_note += &format!(
            " e_net={:.1}(in={:.1} upkeep={:.1} build={:.1} walk={:.1} own={own_e:.1}) unpaid=",
            eco.e_inc - eco.e_upkeep - others_e,
            eco.e_inc,
            eco.e_upkeep,
            eco.e_build,
            eco.e_walk
        );
        // the lab's whole power, its own and its helpers'; with a unit in its yard, the seconds until that one is done and
        // the energy a second it draws till then: the pick is the next one's, which starts there
        let power = lab.build_speed + lid.and_then(|l| eco.base.help.get(&l)).copied().unwrap_or(0.0);
        let from = lid.and_then(|l| self.lab_rem(l, power));
        // - with the helpers whose frame is done by the time the next unit starts (`State::coming`)
        let power = power
            + lid.and_then(|l| eco.base.coming.get(&l)).map_or(0.0, |v| {
                v.iter().filter(|x| x.0 <= from.unwrap_or(0.0)).map(|x| x.1).sum::<f32>()
            });
        let freed = if from.is_some() { own_e / lab.build_speed.max(f32::EPSILON) * power } else { 0.0 };
        // (and kept for command, which books the unit it gives the lab with the side's energy decision: `next_phase`)
        if let Some(l) = lid {
            // (a lab that died is dropped here: the map holds only the labs we own)
            let mut when = self.lab_when.borrow_mut();
            when.retain(|k, _| self.world.own.contains_key(k));
            when.insert(l, (from.unwrap_or(0.0), freed, power));
            drop(when);
        }
        // every fighter kind's return at each step of one metal grid shared by all kinds (`m_first` doubling to `m_last`):
        // the kinds are set against each other at the same spend, below the loop
        let mut fight_rows: Vec<(i32, Vec<(f32, f32)>)> = Vec::new();
        let grid: Vec<f32> = {
            let mut v = vec![m_first.max(f32::EPSILON)];
            while *v.last().unwrap() < m_last {
                let x = (v.last().unwrap() * 2.0).min(m_last);
                v.push(x);
            }
            v
        };
        for &o in &lab.options {
            let Some(d) = self.def(o) else { continue };
            if !d.mobile {
                continue;
            }
            // a unit that would empty the energy store while the lab makes it is not started (`e_decide`: its draw
            // against the forecast's store each second, every other job counted): the lab draws its full rate whatever
            // comes in, and the shortage is shared by every draw (Recoil AddBuildPower) - the builders' energy jobs too,
            // which would end it (sim bs2: energy at 0 from 5:30 with three plants drawing). Set against the draw of
            // now held for the unit's whole build, the commander's 82-166 e/s for a Solar refused the first
            // Construction Bot until 3:58 (sim es1; bs2 1:56, the same-map winners 1:31-1:46). Only a standing lab's
            // pick of now (`lid`): the plan asks a planned lab what it would make (`Crew::lab`) and steps its energy
            // itself; asked against the store of now, its constructors were refused, the plan read the lab as making
            // none, and put it first at 0:19 (sim es3, stall at 2:11)
            // Made at the lab's power and its helpers' (`State::help`): the Bot Lab's Maces checked at its own 110 e/s
            // drew 700 with four turrets guarding it, and the store ran out at 12:46 (sim es10 f=22500)
            if let Some((at, short)) = lid.and_then(|_| {
                let secs = d.build_time / power.max(f32::EPSILON);
                self.e_decide(g, lid.unwrap_or(-1), d.id, from.unwrap_or(0.0), freed, secs, d.cost_e, energy_rate(d, g), false)
            }) {
                scout_note += &format!("{}@{at}s:{short:.0},", d.name);
                self.lab_short.borrow_mut().push((o, short));
                continue;
            }
            if d.builder && !d.is_armed() {
                // at face, metal at 1: the metal its extractors bring is worth what it is turned into, and so is the
                // metal it costs - scarce metal raises both alike, so the price cancels from its return on its
                // cost (a fighter's share is no price at all). Priced at pM it won while metal was short, which is
                // exactly when a raid is on (rs050: armck v=144 face=15.7 pM=13.3 against armpw=9.7, army 0 vs 606
                // at 5:00); recorded at pM it fed pM (rs048/rs049: pM 1 -> 18 -> 86, armck=569 against armpw=33)
                let face = Eco {
                    p_m: 1.0,
                    ..eco.clone()
                };
                // - over its cost at face too, as a fighter's is below and as its own deduction is (`constructor_value`);
                // whether the energy can be paid is asked of both alike above. Over its cost at the energy's price it
                // lost to the Pawn whenever energy was short, which every opening is: worth 4,428 at 2:15 it read 5.5,
                // over ~800 where its cost at face is 138, against the Pawn's 6.0 over 70 (sim wa8 f=4050; f=6750
                // 1.07 against 9.4), and 5-11 stood at 8:00 against the 9 of each same-map winner (57d1df6a,
                // 18a2046b, ea25036b, the commander counted)
                let c = d.value(self.defs.e_per_m).max(f32::EPSILON);
                // (what it does beyond the crew we have is in that value: `constructor_value_now` hands the jobs to the
                // standing builders first. Held to what it added to the jobs on offer this one round, the plants made 2-3
                // Construction Vehicles by 8:00 and the metal income at 14:00 fell to 34-53 from 75-123, sims cmd6_1-4
                // against cmd5_1-4: work that comes later was in no offer)
                let v = self.constructor_value(g, &face, lab, lpos, d) / c;
                faces.insert(o, v);
                picks.push((v, o, "constructor"));
            } else if super::eyes::is_jam(d, self.defs.radar_cell) {
                // a jammer that walks with the army (`Brain::jam_follow`): what their radar alone aimed at our moving units
                // outside our jammers (`World::aimed_hits`), at that rate over its life in the horizon, for the share of
                // the army it would be the one to hide (`jam_spot`), against its cost and its energy (owner, 2026-12-10:
                // "you never build or place jammers ... including units"; v1a52: 73 of our losses, 13,349 metal, to fire
                // past the shooter's sight, mostly on the army). Over the time since the newest jammer came out, the fewer
                // seconds had passed the more one more was worth: v=817 the moment after one, 39 of them by 30:00 drawing
                // 3,120 of 4,422 energy a second, the store empty from 22:00 and 14,765 metal thrown (sim wg6)
                self.world.aimed_keep.set(self.world.aimed_keep.get().max((self.h * FPS) as i32));
                let secs = (g.frame.min(self.world.aimed_keep.get()).max(1) as f32 / FPS).max(1.0 / FPS);
                let from = g.frame - self.world.aimed_keep.get();
                let aimed: f32 = self.world.aimed_hits.iter().filter(|x| x.3 && x.1 >= from).map(|x| x.2).sum();
                let coming = self
                    .world
                    .own
                    .values()
                    .filter(|w| !w.done && self.def(w.def).is_some_and(|w| super::eyes::is_jam(w, self.defs.radar_cell)))
                    .count();
                // nothing aimed at, nothing to hide: no look at who stands where
                let lost = if aimed > 0.0 { aimed * self.jam_spot(d.jammer, 0, coming).map_or(0.0, |s| s.1) } else { 0.0 };
                let life = (self.h - d.build_time / lab.build_speed.max(f32::EPSILON)).max(0.0);
                let c = d.value(self.defs.e_per_m).max(f32::EPSILON);
                let v = (lost / secs * life - c - eco.upkeep(d, life)) / c;
                faces.insert(o, v);
                picks.push((v, o, "jammer"));
            } else if self.is_fighter(d) {
                // a fighter of any tier, against theirs of any tier, weighed by its value alone: a tier below theirs was
                // refused outright while a higher lab of ours stood, and from 26:00 the Gantry made one Titan at a time
                // with every tier-1 and tier-2 fighter refused and 30,000 metal in the store (sim dc_3). Valued instead by
                // the whole shots a cheap one soaks off the rest (`MixSum`; owner, 2026-12-20: "a unit that costs 50 metal
                // absorbs a 500 dmg projectile, the leftover value is 450"), 3 of 4 memory games on the v1a68 tape stood
                // to 36:00 ahead (sims sn_0..3: income at 30:00 171-342 a second, theirs 208 in sn_1), where with the
                // refusal kept all 4 were lost (sk_0..3) and before both 2 (hf_0..3)
                // the enemy puts the same metal into its own mix meanwhile: the fighter is worth what it moves
                // beyond that (a constructor's income is weighed against the enemy's the same way)
                // and a lab that turns to fighters makes a batch by the time a raid of theirs can cross: what its
                // build power makes of them in that time, as far as the metal held and coming in pays. One unit at a
                // time against their whole force is worth next to nothing (the square law: the share grows with the
                // square of a small army), so the lab made constructors until the enemy was in our base (rs081,
                // rs082: three Construction Bots 1:52-2:22, Pawn 0.27-0.64 against 1.9-4.7, army 0 at 3:00 against
                // BARb's 266, 54 at 4:00 against 506)
                // ...and not only the batch of one crossing: the square law is convex while our army is small, so
                // the first batch moves the share by next to nothing however many follow it. With BARb's army 9x ours
                // (4200 against 450 at 10:00) every fighter read -17 against a constructor's 1.9 and the lab made 36
                // constructors to 9 fighters while our income was twice theirs (rs087, 44.7 against 20.4) until we
                // lost at 14:45. A player weighs the army the lab can make: the batch is the one with the best return
                // per unit, from one crossing's batch up to what the lab makes over the horizon, doubling
                // ...and as far as the energy free for building pays for them: a kind that costs more energy than
                // comes in by then is made in a smaller batch (rs093: four Blitz, 900 energy each, on ~25 energy a
                // second; the plant made two by 2:09 and stalled the base on energy from 1:31 to the stop at 4:00 -
                // the commander's wind turbine stood unfinished 81 s, no extractor 1:08-4:07)
                let by_e = |t: f32| {
                    if d.cost_e > 0.0 {
                        e_free(t) / d.cost_e
                    } else {
                        f32::MAX
                    }
                };
                let batch =
                    |m: f32, t: f32| (m / d.cost_m.max(f32::EPSILON)).min(by_e(t)).max(1.0);
                let last = batch(m_last, self.h.max(meet));
                // a fighter's worth is metal (theirs killed, ours kept) and so is its cost: both at face, as the lab's
                // forecast has it (`lab_output_value`). With the cost at the metal price, a shortage made every unit of
                // the costlier lab worth less than nothing while the Bot Lab, asked half a second later at price 1, bought
                // Hammers: the Advanced Vehicle Plant stood idle 90 s after it was built and was reclaimed, and its
                // metal went into Hammers and Centurions against four Tzars (v1a36 f=44850 `idle armavp pM=6.03
                // armbull=-0.293 c=1241 cost=6268 fight=3430`, `[ANV-EAT] armavp m=2600`; f=44880 `armham=7.285 pM=1.00`)
                let cost = d.value(self.defs.e_per_m).max(f32::EPSILON);
                // metal the store throws away, from the engine's own numbers: the store now, plus the income less what
                // our units draw (`Game::usage`) over the time the lab works on the batch (its build time at the lab's
                // power), above the store's size. The batch takes it, up to the batch's metal. Counted only while the
                // store was full within a second, a store at 3,877/4,000 filling at ~50 m/s read none and the plants stood
                // idle on (sim gateS f=29370).
                // Read from the forecast's spill instead (`Eco::spill_m`), the store full at 115 m/s read 31 metal
                // thrown, the forecast's jobs drawing every metal the engine said went unspent, and both plants stood
                // idle with every fighter below its cost while 4,060 metal was thrown from 14:00 (sim gateR f=29370-
                // 29700, `idle armvp m=3897+115.1/s ... armfav=-0.225(n=45 ... cost=6 fight=1278)`)
                let net_m = eco.m_inc - g.usage(g.res_m);
                let mut row = Vec::with_capacity(grid.len());
                for (j, &m) in grid.iter().enumerate() {
                    // the grid's metal in this kind, as far as the energy pays (`last`); the crossing's batch as the
                    // first step pays it by `meet`
                    let n = if j == 0 { batch(m, meet) } else { (m / d.cost_m.max(f32::EPSILON)).max(1.0) }.min(last);
                    // the forecast by what the kind has done in this game (`did_rel`), less what the batch costs us:
                    // its metal is free as far as the store throws metal away while the lab makes it, the return still
                    // per metal at face
                    let t_b = n * d.build_time / lab.build_speed.max(f32::EPSILON);
                    // - and free as far as nothing else spends it within the horizon the fight is valued over
                    // (`Eco::left_m`): metal standing in the store fights nothing. With income and draw level at that
                    // moment the first term read none, and the Bot Lab #1028 stood idle over 4,169 of 4,200 metal, its
                    // Mace worth 88 of a cost of 152 (sim vd6 f=25830, the idle stop at 14:23; vd12 12:32 the same)
                    let free = (eco.m_cur + net_m * t_b - eco.m_sto).max(eco.left_m).clamp(0.0, n * d.cost_m);
                    let r = self.fighters_gain(d, 0.0, n, free) / (n * cost);
                    row.push((r, n));
                }
                fight_rows.push((o, row));
            }
        }
        // the kinds weighed at the same metal: the step of the grid where the best kind returns most, and every kind's
        // return and batch at that step. Each kind at the batch of its own best return, the cheap kind's batch was the
        // larger and the square law's gain grows faster than the batch while our army is small: after the Advanced
        // Vehicle Plant, Rovers read 3.035 a metal at 59 (2,183 metal) against the Janus' 1.206 at 2 (570) and the
        // Blitz's 2.920 at 8 (1,008), and the plants made 322 Rovers, 76 Blitzes and 49 Ticks against their Goliaths,
        // Reapers and Sumos (sim gk1 f=45271, `armfav=3.035(n=59 ...)`; 114,000 metal lost, no win in 36 minutes)
        let step = (0..grid.len())
            .max_by(|&a, &b| {
                let top = |j: usize| fight_rows.iter().filter_map(|x| x.1.get(j)).map(|x| x.0).fold(f32::MIN, f32::max);
                top(a).total_cmp(&top(b))
            })
            .unwrap_or(0);
        for (o, row) in &fight_rows {
            if let Some(&(r, n)) = row.get(step) {
                batches.insert(*o, n);
                picks.push((r, *o, "fighter"));
            }
        }
        // which first: the most gained a second of what holds the unit back, the plant's time, the metal or the energy,
        // whichever it waits for longest. A unit holds the plant for its build time at the plant's power, its helpers'
        // counted; the metal it can be paid from is what the plant's last order draws and what the forecast leaves with
        // no use (`Eco::left_m`), the energy its own draw and what the others leave. Ranked by gain over cost alone, as if
        // metal were always what is short, a Construction Vehicle's 4,050 of build time against a Blitz's 2,000 and a
        // Rover's 1,100 counted for nothing while 440-930 metal lay in store from 5:00 on, and it was picked most at
        // every minute from 6:00 to 10:00: 18.5 made by 8:00 against the 3 same-map winners' 6 (57d1df6a, 18a2046b,
        // ea25036b), army 2,072 against 4,058 (sims cal17_1-16). At 3:00-4:00, the store at 50-120, metal still decides.
        // The value kept on the pick stays the gain over its cost: whether it pays at all, and what a turret weighs
        let own_m = lid
            .and_then(|l| self.fac_order.get(&l))
            .and_then(|&(_, u, _)| self.def(u))
            .filter(|u| u.build_time > 0.0)
            .map_or(0.0, |u| power * u.cost_m / u.build_time);
        let span = h.max(f32::EPSILON);
        // - and of that draw only the share the metal pays: short, the engine shares what comes in over every draw by its
        // size (Recoil AddBuildPower), the lab's among the builders'. Counted whole, the plant read 13.2 metal a second its
        // own with 6.6 coming in and the store empty, metal never held a unit back, and the shorter build time won: Blitz
        // pace 117.8 over the Construction Vehicle's 115.3 at `armcv=16.814` against `armflash=10.647` (v1a68 f=4275), 15
        // Blitzes by 6:00 while the store stood empty 145 s of 1:00-5:00; the extractors 7.5 at 6:00 against the 3
        // same-map winners' 15, who made Rovers and Construction Vehicles to 3:00 (57d1df6a, 18a2046b, ea25036b). The
        // 10 real games v1a59-v1a68 alike: the store under 50 for 105-170 s of 1:00-5:00, energy full
        let paid = ((eco.m_inc + eco.m_cur / span) / eco.dem_m.max(f32::EPSILON)).min(1.0);
        let own_m = own_m * paid;
        let (m_rate, e_rate) = (own_m + eco.left_m.max(0.0) / span, own_e + e_free(span).max(0.0) / span);
        let pace = |p: &(f32, i32, &'static str)| -> f32 {
            self.def(p.1).map_or(0.0, |d| {
                let secs = (d.build_time / power.max(f32::EPSILON))
                    .max(d.cost_m / m_rate.max(f32::EPSILON))
                    .max(d.cost_e / e_rate.max(f32::EPSILON));
                p.0 * d.value(self.defs.e_per_m) / secs.max(1.0 / FPS)
            })
        };
        picks.sort_by(|a, b| pace(b).total_cmp(&pace(a)));
        scout_note += &format!(" rate=m{m_rate:.1}(paid={paid:.2})/e{e_rate:.0}/bp{power:.0}");
        // (each pick's pace, in the order taken: what put one kind before another)
        scout_note += " pace=";
        scout_note += &picks
            .iter()
            .filter_map(|p| self.def(p.1).map(|d| format!("{}:{:.1}", d.name, pace(p))))
            .collect::<Vec<_>>()
            .join(",");
        (picks, faces, batches, scout_note)
    }

    /// Who there is to do the work a new constructor would do, which its price may never be behind on (`news_due`): our
    /// constructors done, and those ordered from our plants or next there. Not which builder has a plan: each pick takes the
    /// builder's plan and gives it the next, which moved the news 1,440 of 1,455 times in 31 minutes, and the 10 s never
    /// held (v1a80 replayed, n7); the plants' pick looks to that itself (`read_free`)
    fn crew_key(&self, g: &Game) -> u64 {
        let mix = |h: u64, x: u64| (h ^ x).wrapping_mul(0x100_0000_01b3);
        let builds = |def: i32| self.def(def).is_some_and(|d| d.builder && d.mobile);
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for o in self.world.own.values().filter(|o| o.done && builds(o.def)) {
            h = mix(h, o.id as u32 as u64);
        }
        for (&lab, &(_, u, _)) in self.fac_order.iter().chain(self.fac_next.iter()) {
            if builds(u) && self.lab_queued(g, lab) {
                h = mix(h, (lab as u32 as u64) << 32 | u as u32 as u64);
            }
        }
        h
    }

    /// The pick's news (`memo::Forget::News` / `SpotNews`): what every pick weighs alike is worked out again only when
    /// its key changed since the last pick read it. Read by both picks: the builders' and the labs'. Read only by the
    /// builders', the plant's first pick valued its Construction Vehicle on a stream kept from before the commander's plan,
    /// counting the commander free now (sim gateR f=3750, `frees=0`, Rovers first, the constructor at 3:19)
    ///
    /// What a spot is worth, and its hold, are decided again no sooner than 10 s after the last time (owner, 2026-12-11:
    /// "you are allowed to redecide every 10 seconds max"): what changes meanwhile is taken at the first pick after that,
    /// whose own event brings it. Each raider's first shot and each building of ours worked every spot out again: 207 spot
    /// news in 21 minutes, 16 to 27 in the minutes of a raid, 73 at 10 s apart (v1a42 replayed to 21:00)
    ///
    /// What a plant's constructor is worth is held to the same 10 s, unless who does the work has changed (`news_due`), or
    /// it is a plant that picks (`plant`) and a builder the prices read as free, asked between two plans of its own, has
    /// been given one since (`read_free`): the gateR case above
    fn read_news(&self, g: &Game, plant: bool) {
        let eco = self.eco(g);
        let key = self.spot_news_key(g, &eco, true);
        self.spot_news_read(g);
        let hold_at = self.spot_news_at.get().1;
        let stands = |at: Option<i32>| at.is_some_and(|f0| g.frame - f0 < crate::brain::army::REDECIDE_FRAMES);
        let hold_key = self.hold_news_key();
        let (n, was) = self.hold_news.get();
        if was != Some(hold_key) && !stands(hold_at) {
            self.spot_news_at.set((self.spot_news_at.get().0, Some(g.frame)));
            let _t = TimeOnDrop::new(self, "hold_news");
            self.hold_news.set((n + 1, Some(hold_key)));
        }
        let (n, was) = self.news.get();
        let crew = self.crew_key(g);
        let planned = plant && self.read_free.borrow().iter().any(|b| self.plans.get(b).is_some_and(|p| !p.jobs.is_empty()));
        if planned || news_due(was, key, self.news_at.get(), crew, g.frame) {
            self.read_free.borrow_mut().clear();
            let _t = TimeOnDrop::new(self, "news");
            self.news_at.set(Some((g.frame, crew)));
            self.news.set((n + 1, Some(key)));
        }
        // what a plant is worth to a builder choosing one waits the 10 s whatever the cause: a constructor just ordered or a
        // builder just planned matters to a plant's own next unit, which reads the constructors' prices themselves
        // (`lab_picks`). Thrown away with them, it was worked out 38 times in one minute for 19 plants and places, 1,393
        // valuations (v1a80 replayed to 31:00, n8)
        let (r, began) = self.plant_round.get();
        let news = self.news.get().0;
        if round_due(began, news, g.frame) {
            self.plant_round.set((r + 1, Some((g.frame, news))));
        }
    }

    /// The spots' news alone (`memo::Forget::SpotNews`), and the constructors' next set of spot values begun for it
    /// (`con_news_read`). Read by every pass once its events are answered, not only by a pick (`read_news`): the set takes
    /// 65-81 frames to be whole, so begun by the pick that reads it, the first pick after a quiet stretch weighed on the
    /// set of the last one. The news of f=900 and 1515, our first extractors done, waited for the Vehicle Plant's pick at
    /// f=2610, which read the set of f=709: 3 jobs a Construction Vehicle at 8.5 against 63 at 20.9 weighed whole, a
    /// Blitz ordered in its place and the first Construction Vehicle at 2:47 against 1:48 (sims sr_0, st_0; the same on
    /// seeds 1 and 2)
    pub fn spot_news_read(&self, g: &Game) {
        // (a change inside the 10 s the last one stands is taken by the first pass after: nothing to ask before)
        if self.spot_news_at.get().0.is_none_or(|f0| g.frame - f0 >= crate::brain::army::REDECIDE_FRAMES) {
            let spot_key = self.spot_news_key(g, &self.eco(g), false);
            let (n, was) = self.spot_news.get();
            if was != Some(spot_key) {
                self.spot_news_at.set((Some(g.frame), self.spot_news_at.get().1));
                let _t = TimeOnDrop::new(self, "spot_news");
                self.spot_news.set((n + 1, Some(spot_key)));
            }
        }
        if self.con_for.get() != self.spot_news.get().0 {
            self.con_news_read(g, &self.eco(g));
        }
    }

    /// The labs' update: each finished lab picks the unit worth most over its cost (none when every pick is worth less,
    /// and an idle lab says why), and labs and construction turrets left with nothing to do are eaten back into metal
    /// when that metal has a use, it binds, and our builders could put them up again in time
    pub fn factories(&mut self, g: &mut Game) {
        let mut labs: Vec<(i32, i32, Vec3)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter(|o| self.def(o.def).is_some_and(|d| d.factory))
            .map(|o| (o.id, o.def, o.pos))
            .collect();
        // the empty labs choose first, the oldest of them before the others: each pick's draw is counted against the labs
        // after it, and a lab with a unit in its yard picks only what comes after that one. In the order they were built,
        // the Vehicle Plant took the energy for its next Construction Vehicle, and the new Aircraft Plant #4059, asked
        // after it in the same round, was refused every unit, the nearest by 8 energy, with 2,193 metal in store (sim
        // idle43 f=20370, the idle stop at 11:21)
        labs.sort_by_key(|l| g.unit_order_count(l.0) > 0);
        let mut idle_now: Vec<(i32, Option<i32>)> = Vec::new();
        // an idle lab with the unit that loses least: what it loses, its kind, what for
        type Least = Option<(f32, i32, &'static str)>;
        let mut eat: Vec<(i32, Vec3, i32, Least)> = Vec::new();
        self.eating.retain(|l, _| self.world.own.contains_key(l));
        // and a lab nobody eats any more is decided again: its eaters lost, or sent elsewhere
        let wait = self.order_delay;
        let eaters = !self.eaters.is_empty();
        let (f0, own) = (g.frame, &self.world.own);
        self.eating.retain(|l, f| {
            f0 - *f <= wait
                || eaters
                || own.get(l).is_some_and(|x| own.values().any(|o| matches!(o.job, Job::Reclaim(p) if p.d2(&x.pos) < 1.0)))
        });
        // an eater is free again once what it ate is gone (nothing left being eaten keeps it)
        let was: Vec<i32> = self.eaters.iter().copied().collect();
        if self.eating.is_empty() {
            self.eaters.clear();
        } else {
            let own = &self.world.own;
            self.eaters.retain(|b| own.contains_key(b) && g.unit_order_count(*b) > 0);
        }
        // and free for the tree: the eating that held it is over (`take`)
        for b in was.into_iter().filter(|b| !self.eaters.contains(b)) {
            if let Some(o) = self.world.own.get_mut(&b).filter(|o| o.by == "eat") {
                o.by = "";
                o.task_v = 0.0;
            }
        }
        for (lid, ldef, lpos) in labs {
            // a lab being eaten makes nothing more: its metal is on its way back
            if self.eating.contains_key(&lid) {
                continue;
            }
            // a lab with a queue is busy, and so is one whose last order is still on its way (`Game::build_on_way`: until it
            // shows in the queue, or past twice the slowest arrival measured). Waited for one slow update only, an order
            // slower than that was read as none and a second unit queued behind it: sim gateR, the measured delay 30
            // frames, 4 of 13 Vehicle Plant orders before 5:20 sent twice 30 frames apart (f=8010 and 8040 two
            // Construction Vehicles), the plant tied 56 s to them while both stores filled; v1a42 none
            // - but one with a unit begun in its yard and nothing behind it picks the next one now, as a player queues
            // ahead (17 1v1 winners of runs/replays_deep.db: 1,202 of their labs' 1,267 queue records hold an order, 940
            // of them six or more). Picked once the yard was empty, the lab stood each time till the pick after, and when
            // the energy was taken it stood on (sim idle3 f=5880). Refused now, it is asked again while this one is built
            let ahead = g.unit_order_count(lid) == 1 && !self.fac_next.contains_key(&lid) && self.lab_rem(lid, 1.0).is_some();
            if (g.unit_order_count(lid) > 0 && !ahead) || g.build_on_way(lid) {
                continue;
            }
            let eco = self.eco(g);
            let Some(lab) = self.def(ldef) else { continue };
            // the news read as the builders' pick reads it: the streams it values are kept on it (`read_news`)
            self.read_news(g, true);
            let (picks, faces, batches, scout_note) = self.lab_picks(g, &eco, lab, lpos, Some(lid));
            // each pick with its inputs: a fighter's share of its life it can fire on the mix seen (r), its dps on that
            // mix, hp and cost (rs066: Pawns first all game and the line could not show whether the reach acted)
            let them = self.enemy_mix();
            // every pick: a constructor below the fourth fighter showed nowhere (rs160 2:32-5:57: armck absent from every
            // line), and the Centurion the Hooked winner on our start made first (1415ee.. 1:26, 1:36) never showed in rs258
            let line: Vec<String> = picks
                .iter()
                .map(|p| {
                    let Some(d) = self.def(p.1) else {
                        return format!("?={:.3}", p.0);
                    };
                    if p.2 == "constructor" {
                        let note = self.cv_note.borrow().get(&(d.id, true)).cloned().unwrap_or_default();
                        return format!("{}={:.3}{note}", d.name, p.0);
                    }
                    if p.2 != "fighter" || them.is_empty() {
                        return format!("{}={:.3}", d.name, p.0);
                    }
                    let n: f32 = them.iter().map(|t| t.1).sum::<f32>().max(f32::EPSILON);
                    let mine = self.force_ctx().us().iter().find(|p| p.0 == d.id).map_or(0.0, |p| p.1) + 1.0;
                    let r: f32 = them
                        .iter()
                        .filter_map(|&(t, k)| self.def(t).map(|td| self.in_reach_n(d, td, k, mine) * k))
                        .sum::<f32>()
                        / n;
                    // the value's three parts for the batch: the fight with their army as it answers, the raid on our side,
                    // and what it takes of theirs on a raid of our own (`our_raid_value`)
                    let k = batches.get(&p.1).copied().unwrap_or(1.0);
                    let c = d.value(self.defs.e_per_m);
                    let rv = self.raid_value(d, k);
                    let pv = self.our_raid_value(d, k);
                    let fv = self.force_value(d, k, k * c) - rv - pv;
                    // the record with the three pairings that weigh most in it, each `kind:weight:factor:destroyed/lost@forecast`
                    let (did, mut parts) = self.did_parts(d);
                    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
                    let by: Vec<String> = parts
                        .iter()
                        .take(3)
                        .map(|x| format!("{}:{:.2}:{:.2}:{:.0}/{:.0}@{:.2}", self.def(x.0).map_or("?", |t| t.name.as_str()), x.1, x.2.exp(), x.3, x.4, x.5))
                        .collect();
                    format!(
                        "{}={:.3}(n={k:.0} r={r:.2} did={:.2}[{}] dps={:.0} hp={:.0} c={c:.0} cost={:.0} fight={fv:.0} raid={rv:.0} prey={pv:.0})",
                        d.name,
                        p.0,
                        did,
                        by.join(","),
                        self.dps_vs(d, &them),
                        d.health,
                        eco.cost(d),
                    )
                })
                .collect();
            // a unit worth less than its cost is not made: the metal kept is worth itself, and the lab looks again next
            // update (rs051: armpw v=-0.371 made at f=8070, the best of four losing picks)
            // the lab's best fighter against the raiders on our side, whichever it picks (rs054: raid=0 on every
            // constructor line hid what a Pawn was worth while two Grunts were in)
            let raid = lab
                .options
                .iter()
                .filter_map(|&o| self.def(o))
                .filter(|d| self.is_fighter(d))
                .map(|d| self.raid_value(d, 1.0))
                .fold(0.0, f32::max);
            // a lab left idle says why, once when it stops and again when its best pick changes (rs259: the Advanced
            // Vehicle Plant done at 22:25 made one Bull, one Luger and one Advanced Construction Vehicle in 30 minutes, and
            // no line said why)
            let best = picks.first().map_or(-1, |p| p.1);
            if ahead && picks.first().is_none_or(|p| p.0 <= 0.0) {
                continue;
            }
            if picks.first().is_none_or(|p| p.0 <= 0.0) {
                if self.fac_idle.get(&lid) != Some(&best) {
                    g.log(&format!(
                        "[ANV-FAC] f={} idle {} #{lid} pM={:.2} m={:.0}+{:.1}/s e={:.0}+{:.1}/s build_e={:.0} | {}{}",
                        g.frame,
                        lab.name,
                        eco.p_m,
                        eco.m_cur,
                        eco.m_inc,
                        eco.e_cur,
                        eco.e_inc,
                        eco.e_build,
                        line.join(" "),
                        scout_note
                    ));
                }
                idle_now.push((lid, Some(best)));
                // its best unit, what it loses by it; with every unit refused for energy the cheapest of them, its worth
                // not weighed, with what our building loses while the energy is short
                let ev = self.defs.e_per_m;
                let least = picks
                    .first()
                    .and_then(|p| self.def(p.1).map(|d| (-p.0 * d.value(ev), p.1, p.2)))
                    .or_else(|| {
                        let stop = eco.dem_m.min(eco.m_inc) / eco.e_inc.max(f32::EPSILON);
                        let short = self.lab_short.borrow();
                        // - and what it draws for as long as it stands, as a pick's own value has it off
                        // (`Eco::upkeep`). On its cost and the gap alone the jammer, 80 energy a second for life, was the
                        // least lost 21 times: 49 stood at 30:00 drawing 3,920 of the 2,880 we made, every other unit
                        // unpaid for it, and 28,011 metal was thrown away (sim we3 from 17:00)
                        let bp = self.def(ldef).map_or(0.0, |l| l.build_speed).max(f32::EPSILON);
                        let life = |d: &Def| (self.h - d.build_time / bp).max(0.0);
                        short
                            .iter()
                            .filter_map(|&(o, s)| self.def(o).map(|d| (d.value(ev) + s * stop + eco.upkeep(d, life(d)), o, "unpaid")))
                            .min_by(|a, b| a.0.total_cmp(&b.0))
                    });
                eat.push((lid, lpos, ldef, least));
            } else {
                idle_now.push((lid, None));
            }
            if let Some(&(v, def, what)) = picks.first().filter(|p| p.0 > 0.0) {
                // proposed, not ordered: command gives a plant its unit (`next_phase`)
                self.proposed.push((lid, lpos, def));
                // the raid worth it is bought for, booked when it is begun (`prey_bought`)
                if let Some(pv) = self.def(def).map(|d| self.our_raid_one(d)) {
                    self.lab_prey.insert(lid, (def, pv));
                }
                let slot = if ahead { &mut self.fac_next } else { &mut self.fac_order };
                slot.insert(
                    lid,
                    (
                        g.frame,
                        def,
                        faces.get(&def).copied().unwrap_or(v).max(0.0) + 1.0,
                    ),
                );
                // the unit begun is news to the frame's forecast: the next lab in this round reads its draw (`eco_read`
                // counts a lab whose order is on its way). Read from the frame's one forecast, the Vehicle Plant's
                // Janus and the Bot Lab's Recluse were each checked without the other at f=17655, each fit alone, and
                // the energy store ran out 48 s later (sim es17, the stall stop gate at 9:58)
                *self.eco_at.borrow_mut() = None;
                self.eco_own.borrow_mut().clear();
                g.log(&format!(
                    "[ANV-FAC] f={} {} {} {} v={:.3} face={:.3} pM={:.2} useM={:.2} over={:.1} room={:.0} raid={:.0} far={:.0} meet={:.0} lives={} dead={} held={:.2} en={:.0} {} | {}{}",
                    g.frame, if ahead { "next" } else { "execute" }, self.def(def).map(|d| d.name.as_str()).unwrap_or("?"), what, v, faces.get(&def).copied().unwrap_or(v), eco.p_m, eco.use_m,
                    (eco.m_inc - eco.dem_m).max(0.0), (eco.m_sto - eco.m_cur).max(0.0),
                    raid, self.raid_far(), self.meet_secs(),
                    self.world.own.values().filter(|o| o.done && self.def(o.def).is_some_and(|d| d.builder && d.mobile && !d.commander)).count(), self.world.builder_dead, self.spot_hold(g).0, self.enemy_force().strength(), self.prior_note.borrow(), line.join(" "), scout_note
                ));
            }
        }
        for (lid, b) in idle_now {
            match b {
                Some(b) => self.fac_idle.insert(lid, b),
                None => self.fac_idle.remove(&lid),
            };
        }
        // a construction turret with no order left helps nothing: the lab it guarded is gone (eaten, killed), and no
        // job of ours gives a turret another (`on_finished` sets its one guard). Idle metal as the lab was, eaten by the
        // builders in its reach, the next turrets first (self105: 157 turrets idle 56-84% of 17-30 min once their labs
        // were eaten)
        let eco = self.eco(g);
        let idle_nanos: Vec<(i32, Vec3, i32, Least)> = self
            .world
            .own
            .values()
            .filter(|o| o.done && !self.eating.contains_key(&o.id))
            .filter(|o| self.def(o.def).is_some_and(|d| d.builder && !d.mobile && !d.factory))
            // and its last order has had time to land: a turret's guard reaches the engine `order_delay` after it is
            // given, and read before that it had no order (sim self117 f=9840: turret #1350 eaten 2 frames after it was
            // finished and set to guard Bot Lab #1070, which was busy; 104 turrets built and 29 eaten in 30 min, against
            // 14 and 2 in self116)
            .filter(|o| g.frame - o.job_frame > self.order_delay)
            .filter(|o| g.unit_order_count(o.id) == 0)
            .map(|o| (o.id, o.pos, o.def, None))
            .collect();
        // - eaten only for a use of its metal: metal back into a store the forecast already throws metal away from, or
        // has no room for it, is thrown away too, and the lab or turret is lost for nothing (self106: 78 eaten 20-30
        // min into a full store, metal thrown away 8.5k -> 24.8k against self105; `sim_check` on self107: the
        // forecast's 30 s spill 91k against the world's 149k, the metal eaten back unforeseen). The room is the store's
        // now, not the forecast's: the eating takes seconds, and a forecast that reads metal binding (pM above 1) by the
        // planned jobs' claim beside a full store still let 99 through (self110 25:00-30:00, the store at 8-15k full)
        let mut room = (eco.m_sto - eco.m_cur - eco.spill_m).max(0.0);
        // - and only what we can build again when its units are worth their cost once more (owner, 2026-12-06: "if you
        // want to eat labs you need to have enough build power to rebuild them when needed"): the mobile builders whose
        // options hold it, at the economy's pace (`build_secs`), must put it back up within the planning horizon. One
        // we could not rebuild in time is the option of its output given away for the whole plan; one no builder of
        // ours can make (an advanced lab with no advanced constructor) is never eaten
        let h = self.horizon(g);
        let ev = self.defs.e_per_m;
        for (lid, lpos, ldef, least) in eat.into_iter().chain(idle_nanos) {
            let Some(d) = self.def(ldef).cloned() else { continue };
            // - a turret only while metal binds: eaten, it becomes its metal, worth pM each. At pM 1 that metal buys no
            // more than it is, so the trade gives away the building (sim self120: 80 turrets built, 54 eaten). An idle
            // lab is eaten at any price (owner, 2026-12-06: "if it is idle, it should be eaten and repurposed"): held by
            // this too, the lone Aircraft or Vehicle Plant stood idle and ended 11 of 12 sims against BARb (vb1-vb12)
            // Kept, a turret helps whatever is built, mended or reclaimed in its reach: the standing fight order 16
            // winners' turrets hold (`runs/replays_deep.db` d_queue: 436 records FIGHT alone, 2,648 with the repair the
            // engine puts before it; 40 of 3,700 empty). Left with none once its Bot Lab was eaten, the Construction
            // Turret #1504 stood idle (sim vc3, the stop at 12:21)
            if !d.factory && eco.p_m <= 1.0 {
                self.turret_stands(g, lid, 0, "job");
                continue;
            }
            // (a lab's eating is weighed below against its own best unit)
            if !d.factory && d.cost_m > room {
                self.turret_stands(g, lid, 0, "job");
                continue;
            }
            // - a lab never stands idle (owner, 2026-12-06: "there should never be an idle lab. if it is idle, it should be
            // eaten and repurposed"): it makes the unit that loses least or it is eaten, whichever loses less. Held idle
            // by either loss alone, the Bot Lab #1028 stood over 4,003 of 4,050 metal with no room to eat it, its
            // Rocketeer 5 metal short of its cost (sim vg7 f=31215), and the Vehicle Plants #2673 and #2554 because fed
            // they would pay, their Stout 40 short (sims vg3 f=27285 and vg4 f=27480; the idle stops)
            // Eating loses the metal the store has no room for, and what the lab pays over its cost fed in full, at its
            // whole draw over the horizon with the energy it needs (`job_lab`, its extractors and the lab one decision),
            // for the build would put it up again. Eaten on the units it makes of the metal free this moment,
            // the Advanced Lab went 2 frames after it was done and again 26 s after its rebuild, 2,600 metal and its
            // energy each time, no Moho all game (sim self152 f=37425 and f=45900, `[ANV-EAT] armalab`, its constructor
            // read `armack=-0.266` at the moment it was born)
            let mut lost = 0.0;
            if d.factory {
                let (dm, _) = self.lab_draw(&d);
                let e_free = eco.e_left(h);
                let (fed, _, bought) = self.fed_output(g, &eco, &d, lpos, dm, e_free, 0.0, h);
                lost = (d.cost_m - room).max(0.0) + (fed - bought - d.value(ev)).max(0.0);
            }
            let bp: f32 = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| self.def(o.def).filter(|bd| bd.mobile && bd.builder && bd.options.contains(&ldef)))
                .map(|bd| bd.build_speed)
                .sum();
            let again = if bp > 0.0 { self.build_secs(&eco, bp, &d) } else { f32::INFINITY };
            if again > h {
                if !d.factory {
                    self.turret_stands(g, lid, 0, "job");
                    continue;
                }
                // not back within the horizon: what it makes is given away whole
                lost = f32::INFINITY;
            }
            // - never a lab of a kind the plan builds again (owner, 2026-12-19: "stop eating labs you're gonna use!!!"): a
            // builder ordered to a lab of its kind, or a frame of one standing, is the plan saying a lab of it is worth its
            // cost. Eaten, its metal paid that lab, and the lab was bought twice: 48 of the 80 labs eaten in 8 memory games
            // had their kind built again, 21 within two minutes (sims split_base_0..7, the v1a76 tape; v1a74 ate 13, an
            // Aircraft Plant as soon as it was done while builders ordered it again)
            if d.factory
                && (self.claims.iter().any(|c| c.0 == ldef)
                    || self.world.own.values().any(|q| q.def == ldef && !q.done))
            {
                lost = f32::INFINITY;
            }
            let eaten = least.is_none_or(|l| lost < l.0) && lost.is_finite() && self.eat(g, lid, lpos, &d, eco.p_m, again, h, d.factory && least.is_some());
            if eaten {
                room -= d.cost_m;
            } else if let (true, Some((loss, def, what))) = (d.factory, least) {
                // the unit: it loses less, or no builder of ours is free to eat the lab
                // proposed, not ordered: command gives a plant its unit (`next_phase`)
                self.proposed.push((lid, lpos, def));
                self.fac_order.insert(lid, (g.frame, def, 1.0));
                self.fac_idle.remove(&lid);
                // its draw is news to the next lab's check, as above
                *self.eco_at.borrow_mut() = None;
                self.eco_own.borrow_mut().clear();
                g.log(&format!(
                    "[ANV-FAC] f={} execute {} {what} v={:.3} pM={:.2} | least lost={loss:.0} eaten lost={lost:.0} room={room:.0}",
                    g.frame,
                    self.def(def).map_or("?", |x| x.name.as_str()),
                    -loss / self.def(def).map_or(1.0, |x| x.value(ev)).max(f32::EPSILON),
                    eco.p_m
                ));
            } else if d.factory {
                // neither: it makes nothing at all, or nobody can eat it
                g.log(&format!("[ANV-EATNOT] f={} {} #{lid} no unit and not eaten: lost={lost:.0} pM={:.2} room={room:.0}", g.frame, d.name, eco.p_m));
            }
        }
    }

    /// The build power the construction turrets on their fight order (`turret_stands`: no lab to guard, or it is gone)
    /// put on a frame at `pos` unasked: the engine has each help every frame in its reach. A draw priced at its builder's
    /// power alone left that help out of the side's energy decision: a Construction Turret begun at one Construction
    /// Vehicle's 54 energy a second was built at 2 x 120 more by the turrets #1714 and #2015 beside it, while the forecast
    /// held 1,004 in store 30 s ahead; the store went 1,543 -> 0 in 15 s (sim yn3 f=14400-14850, the stall stop at 8:15)
    pub(crate) fn fight_bp(&self, pos: Vec3, d: &Def) -> f32 {
        let half = (d.xsize.max(d.zsize) * 8) as f32 / 2.0;
        self.world
            .own
            .values()
            .filter(|q| q.done && !self.eating.contains_key(&q.id) && !self.eaters.contains(&q.id))
            .filter(|q| self.turret_base.get(&q.id).is_some_and(|l| *l == 0 || !self.world.own.contains_key(l)))
            .filter_map(|q| self.def(q.def).filter(|qd| qd.builder && !qd.mobile && !qd.factory && q.pos.d2(&pos) <= qd.build_distance + half))
            .map(|qd| qd.build_speed)
            .sum()
    }

    /// The seconds a frame of `d` at `pos` takes at builder `b`'s power and the turrets' that join it unasked (`fight_bp`)
    pub(crate) fn frame_secs(&self, b: &Def, d: &Def, pos: Vec3) -> f32 {
        d.build_time / (b.build_speed + self.fight_bp(pos, d)).max(f32::EPSILON)
    }

    /// A construction turret with no lab to guard, or once the lab it guards is gone, works for what is in its reach: one
    /// fight order two squares beside it. The engine carries it out where the turret stands: every frame and lab unit in
    /// its reach is helped unasked (Recoil `CBuilderCAI` fight, `FindRepairTargetAndRepair`), so every build decision
    /// counts that help in its draw (`fight_bp`)
    /// (`opt`: queued behind what it does now, or at once; `from`: the part that commands it)
    pub(crate) fn turret_stands(&mut self, g: &mut Game, t: i32, opt: i16, from: &'static str) {
        let Some(at) = self.world.own.get(&t).map(|o| o.pos) else { return };
        // the part that held it (a frame, an eating) has given it nothing more: it is the economy's again
        if from == "job" {
            if let Some(o) = self.world.own.get_mut(&t).filter(|o| matches!(o.by, "nano" | "eat")) {
                o.by = "";
                o.task_v = 0.0;
            }
        }
        if self.chain(g, t, from) {
            // towards the map's middle, so the place is on the map (Recoil's example widget `unit_immobile_builder.lua`)
            let (w, h) = g.map_size();
            let step = 16.0f32; // two squares of the engine's 8
            let p = Vec3 { x: at.x + step * (w / 2.0 - at.x).signum(), y: at.y, z: at.z + step * (h / 2.0 - at.z).signum() };
            g.fight_to(t, p, opt);
            if opt == 0 {
                self.turret_base.insert(t, 0);
            }
            if let Some(o) = self.world.own.get_mut(&t) {
                o.job_frame = g.frame;
            }
            g.log(&format!("[ANV-NANO] f={} #{t} {}: helps what is in its reach", g.frame, if opt == 0 { "no lab to guard" } else { "after its orders" }));
        }
    }

    /// A builder with nothing that pays to build or help repairs the unit of ours whose lost health it gives back
    /// soonest for its time: the unit's worth times the share of health it lacks, over the walk and the repair (the
    /// engine adds `repairSpeed / buildTime` of the unit's health a second, `repairSpeed` the builder's build power when
    /// its def sets none; free in BAR, `modrules.lua` repair `energyCostFactor = 0`). Standing idle gives back nothing,
    /// so the best repair is taken; a job that pays takes the builder back at its next weighing (`Job::Repair` waits as
    /// a helper does). The engine repairs on its own only for a builder idle with the hurt unit in reach, and ours were
    /// never idle there: `rep_hp` 0 in v1a22, 379 in v1a21, 1,312 in v1a20 while 63% of our build power stood unused
    /// (`/api/view/totals`). The Comet Catcher 1v1 winners repair: ea25036b's commander its Solars at 2:00 and an
    /// extractor at 4:00, towers and a Construction Turret at 14-15:00; 18a2046b's Construction Vehicles their Beamers in
    /// the fight at 11-12:00 (runs/replays_deep.db `d_cmd` REPAIR on finished units, 53 and 25 orders). Event-based: a
    /// unit enters `hurt` when hit, leaves at its most health or its death; weighed only when a builder found nothing
    pub(crate) fn repair_pick(&mut self, g: &mut Game, eco: &Eco, bid: i32) -> bool {
        let Some((bpos, d)) = self
            .world
            .own
            .get(&bid)
            .and_then(|o| self.def(o.def).filter(|d| d.can_repair && d.build_speed > 0.0).map(|d| (o.pos, d.clone())))
        else {
            return false;
        };
        let ev = self.defs.e_per_m;
        // (rate bound, id, worth back, repair seconds, position, reach): the least walk bounds the rate from above
        let mut cands: Vec<(f32, i32, f32, f32, Vec3, f32)> = Vec::new();
        let hurt: Vec<i32> = self.hurt.iter().copied().collect();
        for h in hurt {
            let Some((hpos, hp, hd)) = self
                .world
                .own
                .get(&h)
                .filter(|q| q.done && h != bid)
                .and_then(|q| self.def(q.def).map(|hd| (q.pos, q.hp, hd.clone())))
            else {
                self.hurt.remove(&h);
                continue;
            };
            if hp <= 0.0 || hp >= hd.health {
                self.hurt.remove(&h);
                continue;
            }
            let miss = (hd.health - hp) / hd.health.max(f32::EPSILON);
            let worth = hd.value(ev) * miss;
            let secs = miss * hd.build_time / d.build_speed;
            let reach = d.build_distance + hd.radius;
            let least = self.walk_own(&d, bpos, hpos, reach);
            if !d.mobile && least > 0.0 {
                continue;
            }
            cands.push((worth / (least + secs).max(f32::EPSILON), h, worth, secs, hpos, reach));
        }
        cands.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        // the engine's path asked only while a bound can still beat the best rate found
        let mut best: Option<(f32, i32, f32, f32, f32)> = None;
        for (bound, h, worth, secs, hpos, reach) in cands {
            if best.is_some_and(|b| bound <= b.0) {
                break;
            }
            let walk = if bpos.d2(&hpos) <= reach + 1.0 || !d.mobile {
                0.0
            } else {
                let _t = TimeOnDrop::new(self, "repair.walk");
                self.travel_secs(g, &d, bpos, hpos)
            };
            if !walk.is_finite() {
                continue;
            }
            // what the others of ours on it give back is not this one's: what they mend before it is there, and their share
            // from then on. Two Construction Bots were sent to the Sentry #2631 for one second's repair, one 24 s away
            // (sim wd7 f=32641). The worth and the seconds shrink alike, so the bound above still holds
            let (mut left, mut power) = (secs * d.build_speed, d.build_speed);
            for o in self.world.own.values().filter(|o| o.id != bid && matches!(o.job, Job::Repair(x) if x == h)) {
                let Some(od) = self.def(o.def) else { continue };
                let there = self.walk_own(od, o.pos, hpos, od.build_distance - (reach - d.build_distance));
                left -= (walk - there).max(0.0) * od.build_speed;
                power += od.build_speed;
            }
            if left <= 0.0 {
                continue;
            }
            let (worth, secs) = (worth * left / (secs * power), left / power);
            // the commander's walk there is charged as its builds are (`help_risk`): a repair of #5053 by their base was
            // taken for its health alone on the way to the death at 28:23 (sim vw4)
            let worth = worth - self.help_risk(g, eco, bid, hpos, secs) / eco.p_m.max(f32::EPSILON);
            if worth <= 0.0 {
                continue;
            }
            let rate = worth / (walk + secs).max(f32::EPSILON);
            if best.is_none_or(|b| rate > b.0) {
                best = Some((rate, h, worth, secs, walk));
            }
        }
        let Some((rate, h, worth, secs, walk)) = best else {
            return false;
        };
        // the health given back against a task another part holds the builder for (`take`)
        if !self.take(g, bid, "job", worth) {
            return false;
        }
        // a building a foe we see can fire on now is hit again as soon as it is whole: guarded, the builder mends it at
        // every hit under the one order (Recoil `CBuilderCAI::ExecuteGuard`: a repair put before the guard whenever the
        // guarded lacks health). Sent as a repair, each was done in a second and the Construction Bot #1140 was given the
        // same extractor ten times, f=6871-7996, the churn stop at 4:28 (sim tw19). A unit that walks is not guarded: it
        // would lead the builder off
        let under_fire = self
            .world
            .own
            .get(&h)
            .filter(|q| self.def(q.def).is_some_and(|x| !x.mobile))
            .map(|q| q.pos)
            .is_some_and(|p| self.foe_reach(g, p) <= 0.0);
        if self.chain(g, bid, "job") {
            if under_fire {
                g.guard(bid, h, 0);
            } else {
                g.repair(bid, h, 0);
            }
        }
        if let Some(o) = self.world.own.get_mut(&bid) {
            o.job = Job::Repair(h);
            o.job_frame = g.frame;
            o.spend = 0.0;
        }
        g.log(&format!(
            "[ANV-REPAIR] f={} u={bid} {} {} #{h} {} worth={worth:.0} in {secs:.0} s + walk {walk:.0} s rate={rate:.2} hurt={}",
            g.frame,
            d.name,
            if under_fire { "guards" } else { "repairs" },
            self.world.own.get(&h).and_then(|q| self.def(q.def)).map_or("?", |x| x.name.as_str()),
            self.hurt.len()
        ));
        true
    }

    /// Eat an idle lab: none of its units is worth its cost (`factories`), so the lab is metal standing idle; reclaimed,
    /// its whole metal cost comes back (BAR `modrules.lua` reclaim: `unitMethod = 1`, `unitEfficiency = 1`, no energy) to
    /// what is worth it now, priced at pM like any metal. Taken by every builder of ours already in reach of it (the
    /// turrets that helped it, a builder standing there) and the mobile builder with the least walk to it, as a player
    /// sends the nearest constructor (owner, 2026-12-06: "there should never be an idle lab. if it is idle, it should be
    /// eaten and repurposed"; sim self104: two Bot Labs and a Vehicle Plant idle 35-56% of 20-26 min, every tier-1 unit
    /// worth less than its cost, `armwar=-0.741 armpw=-0.798`)
    /// `fed`: the lab has a unit it can make. Then it is eaten only by a builder that begins where it stands: one that
    /// must walk first, the lab's own newborn out of its yard or one from farther, leaves it idle all the way, while the
    /// unit it makes meanwhile loses less than a lab standing still (the Bot Lab #1028 waited for its own Construction
    /// Bot #6733 to walk 93 out of it, sim vi1 f=33450, the idle stop at 18:37)
    /// False: no builder of ours is free for it
    #[allow(clippy::too_many_arguments)]
    fn eat(&mut self, g: &mut Game, lid: i32, lpos: Vec3, lab: &Def, p_m: f32, again: f32, h: f32, fed: bool) -> bool {
        let near: Vec<i32> = self
            .world
            .own
            .values()
            // not one being eaten itself, nor one already eating (it has its order): one turret eats the next, not both
            // each other
            .filter(|o| o.done && o.id != lid && !self.eating.contains_key(&o.id) && !self.eaters.contains(&o.id))
            .filter(|o| {
                self.def(o.def).is_some_and(|d| {
                    d.reclaim_speed > 0.0 && !d.factory && o.pos.d2(&lpos) <= d.build_distance + lab.radius
                })
            })
            .filter(|o| !fed || !g.on_pad(o.id))
            .map(|o| o.id)
            .collect();
        // the walker: a mobile builder not on a build under way (a frame left unbuilt is metal standing too), least walk
        let walker = self
            .world
            .own
            .values()
            .filter(|o| o.done && !near.contains(&o.id) && !matches!(o.job, Job::Reclaim(_)))
            .filter(|_| near.is_empty() && !fed)
            .filter(|o| {
                !matches!(o.job, Job::Build { .. }) || g.unit_order_count(o.id) == 0
            })
            .filter_map(|o| {
                let d = self.def(o.def)?;
                (d.mobile && d.reclaim_speed > 0.0).then_some((o.id, o.pos, d))
            })
            .map(|(id, p, d)| (id, self.travel_secs(g, d, p, lpos)))
            .filter(|(_, t)| t.is_finite())
            .min_by(|a, b| a.1.total_cmp(&b.1));
        // each eater is the eating's only over a task worth less than the metal it brings back, at pM (`take`): a builder
        // on a build worth more keeps it, its job and claim let go when it does not
        let back = lab.cost_m * p_m;
        let near: Vec<i32> = near.into_iter().filter(|&b| self.take(g, b, "eat", back)).collect();
        let walker = walker.filter(|w| self.take(g, w.0, "eat", back));
        let power: f32 = near
            .iter()
            .chain(walker.iter().map(|w| &w.0))
            .filter_map(|id| self.world.own.get(id).and_then(|o| self.def(o.def)))
            .map(|d| d.reclaim_speed)
            .sum();
        if power <= 0.0 {
            return false;
        }
        for &b in &near {
            // a turret with its standing orders (`give_due`) eats before them and they stay: one order. Replaced and sent
            // again behind each eating, the turrets #3212 and #3443 took 11 in 36 s over three labs eaten in a row (sim
            // vi10 f=32085-33120, the churn stop at 18:39)
            if self.turret_base.contains_key(&b) {
                if self.chain(g, b, "eat") {
                    g.reclaim_first(b, lid);
                }
                if let Some(o) = self.world.own.get_mut(&b) {
                    o.job_frame = g.frame;
                }
                self.eaters.insert(b);
                continue;
            }
            // a turret goes back to the lab it guarded once it has eaten: the reclaim replaces its guard, and with no
            // order after it the eater read idle and was eaten next (self117: turrets eaten in chains beside a busy lab)
            let kept = g
                .unit_orders(b)
                .first()
                .filter(|(c, _)| *c == crate::game::CMD_GUARD)
                .and_then(|(_, p)| p.first().map(|&t| t as i32))
                .filter(|&t| t != lid);
            // a builder that walks goes on to its next job instead, and holds the eating as its job like the one that
            // walks there: left with none, it was weighed for a job again each round, one builder a frame, and the next
            // in line waited past 2 s (sims vh6 #2568 and vh8 #1287, the idle stops at 19:02 and 20:31)
            let walks = self.world.own.get(&b).and_then(|o| self.def(o.def)).is_some_and(|d| d.mobile);
            let kept = kept.filter(|_| !walks);
            if self.chain(g, b, "eat") {
                g.reclaim_unit(b, lid, 0);
            }
            if walks {
                self.eats_now(g.frame, b, lpos);
            }
            if let Some(t) = kept {
                if self.chain(g, b, "eat") {
                    g.guard(b, t, crate::game::OPT_SHIFT);
                }
                // and behind the guard what is in its reach: the guard ends with its lab (`give_due`)
                if self.world.own.get(&b).and_then(|o| self.def(o.def)).is_some_and(|d| !d.mobile) {
                    self.turret_stands(g, b, crate::game::OPT_SHIFT, "eat");
                }
            } else if self.world.own.get(&b).and_then(|o| self.def(o.def)).is_some_and(|d| !d.mobile) {
                // with no lab to go back to it stands by for what is in its reach, queued behind the eating: given once
                // the reclaim was over, it came 45 frames after it (sim vd1, vd9, vd10, vd11, the idle stops)
                self.turret_stands(g, b, crate::game::OPT_SHIFT, "eat");
            }
            if let Some(o) = self.world.own.get_mut(&b) {
                o.job_frame = g.frame;
            }
            self.eaters.insert(b);
        }
        if let Some((w, _)) = walker {
            if self.chain(g, w, "eat") {
                g.reclaim_unit(w, lid, 0);
            }
            self.eats_now(g.frame, w, lpos);
        }
        self.eating.insert(lid, g.frame);
        g.log(&format!(
            "[ANV-EAT] f={} {} #{lid} m={:.0} back in {:.0} s (pM={:.2}) by {} in reach{} rebuilt in {:.0} s of h={:.0}",
            g.frame,
            lab.name,
            lab.cost_m,
            lab.build_time / power,
            p_m,
            near.len(),
            walker.map_or(String::new(), |(w, t)| format!(" + #{w} walking {t:.0} s")),
            again,
            h
        ));
        true
    }

    /// Builder `w` eats the lab at `at`: that is its job now, and what it had claimed or planned is let go
    fn eats_now(&mut self, frame: i32, w: i32, at: Vec3) {
        self.claims.retain(|c| c.2 != w);
        self.plan_next.remove(&w);
        self.reclaim_queue.insert(w, vec![at]);
        self.raising.remove(&w);
        if let Some(o) = self.world.own.get_mut(&w) {
            o.job = Job::Reclaim(at);
            o.job_frame = frame;
            o.spend = 0.0;
        }
    }
}

/// Half the diagonal of the ground a unit stands on: `xsize` by `zsize` squares of 8 elmos (engine: SQUARE_SIZE)
pub fn footprint_half(d: &Def) -> f32 {
    4.0 * ((d.xsize * d.xsize + d.zsize * d.zsize) as f32).sqrt()
}

/// The distance from `p` to the segment `a`-`b` on the ground plane
pub fn seg_d(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    path_near(&[a, b], p).0
}

/// The first step of path `pts` that passes within `r` of `p`, give or take that step's own length (a shorter way
/// through ground freed at `p` can leave the path anywhere along a step that near)
pub fn path_first_near(pts: &[Vec3], p: Vec3, r: f32) -> Option<usize> {
    if pts.first().is_some_and(|a| a.d2(&p) <= r) {
        return Some(0);
    }
    pts.windows(2).position(|w| {
        let (a, b) = (w[0], w[1]);
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let len2 = dx * dx + dz * dz;
        let t = if len2 > 0.0 { (((p.x - a.x) * dx + (p.z - a.z) * dz) / len2).clamp(0.0, 1.0) } else { 0.0 };
        (a.x + t * dx - p.x).hypot(a.z + t * dz - p.z) <= r + len2.sqrt()
    })
}

/// How near path `pts` passes to `p` (on the ground plane), and the length of the step that passes nearest
pub fn path_near(pts: &[Vec3], p: Vec3) -> (f32, f32) {
    let mut best = pts.first().map_or(f32::MAX, |a| a.d2(&p));
    let mut step = 0.0f32;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let len2 = dx * dx + dz * dz;
        let t = if len2 > 0.0 {
            (((p.x - a.x) * dx + (p.z - a.z) * dz) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (cx, cz) = (a.x + t * dx - p.x, a.z + t * dz - p.z);
        let d = (cx * cx + cz * cz).sqrt();
        if d < best {
            best = d;
            step = len2.sqrt();
        }
    }
    (best, step)
}

/// Game frames in game seconds
pub fn seconds(frames: i32) -> f32 {
    frames as f32 / FPS
}

/// Whether calls are counted by the part they were entered from (`ANV_PARENTS` set, for `examples/decide.rs` only): read
/// once a run
fn parents_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ANV_PARENTS").is_some())
}

thread_local! {
    /// Calls of each part by the part it was entered from, while `ANV_PARENTS` is set: which decision drives a part's
    /// count (perf_check's bound of 250 calls a game second, all parts together)
    static PARENTS: std::cell::RefCell<std::collections::BTreeMap<(&'static str, &'static str), u64>> = Default::default();
}

/// Takes the calls counted by (parent, part) since the last take (`ANV_PARENTS`)
pub fn take_parents() -> std::collections::BTreeMap<(&'static str, &'static str), u64> {
    PARENTS.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

/// Adds the time from its making to its drop to a part of the job search (each option's turn of the loop, whatever
/// `continue` ends it)
pub(crate) struct TimeOnDrop<'a>(
    pub &'a super::Brain,
    pub &'static str,
    pub std::time::Instant,
    /// the engine's calls and time when it began (`tape::engine_so_far`)
    pub (u64, u64),
    /// the part it was entered from (`tape::scope_enter`)
    pub &'static str,
);

impl<'a> TimeOnDrop<'a> {
    /// Times `name` until dropped; while it runs, the engine queries asked are counted under it too (`asked`).
    pub fn new(b: &'a super::Brain, name: &'static str) -> Self {
        // work done for no engine event is unbound (`cause`)
        crate::cause::check(name);
        {
            let mut s = b.scope.borrow_mut();
            if parents_on() {
                let parent = s.last().copied().unwrap_or("-");
                PARENTS.with(|p| *p.borrow_mut().entry((parent, name)).or_insert(0) += 1);
            }
            s.push(name);
        }
        let prev = crate::tape::scope_enter(name);
        TimeOnDrop(b, name, std::time::Instant::now(), crate::tape::engine_so_far(), prev)
    }
}

impl Drop for TimeOnDrop<'_> {
    /// Leaves the part's scope and adds its wall time, its call and the engine calls it asked to its counts
    fn drop(&mut self) {
        {
            let mut s = self.0.scope.borrow_mut();
            if let Some(i) = s.iter().rposition(|&n| n == self.1) {
                s.remove(i);
            }
        }
        crate::tape::scope_leave(self.4);
        let mut m = self.0.job_ms.borrow_mut();
        let e = m.entry(self.1).or_insert((0.0, 0));
        e.0 += self.2.elapsed().as_secs_f64() * 1000.0;
        e.1 += 1;
        drop(m);
        // what it asked of the engine, its inner parts with it (`eng@name=ms/calls` on the jobs line): rs274's
        // `tower.setup` took 76-202 ms a call live and 0-1 ms replayed on a tape that answered free, and no line said
        // which of its engine calls held the rest
        let (n, ns) = crate::tape::engine_so_far();
        if n > self.3 .0 {
            let mut a = self.0.asked_by.borrow_mut();
            let e = a.entry(("eng", self.1)).or_insert((0.0, 0));
            e.0 += (ns - self.3 .1) as f64 / 1e6;
            e.1 += (n - self.3 .0) as u32;
        }
    }
}

/// The way a raid comes to one of our buildings (`Brain::raid_ways`): where it stands to fire, the stretch of its path
/// walked up to that, and the box around both
#[derive(Clone)]
pub struct RaidWay {
    pub id: i32,
    /// the metal of the spot it stands on (an extractor's; none for the rest)
    pub spot: f32,
    pub stand: Vec3,
    /// the way up to `stand`, which ends it
    pub walk: Vec<Vec3>,
    pub lo: (f32, f32),
    pub hi: (f32, f32),
}

impl RaidWay {
    /// How near a tower at `at` stands to this building's raid way, when within `range`: to where the raider stands to
    /// fire, or to its last stretch up to there, the steps that lie within `range` of that stand. A tower of any kind
    /// reaching that far or farther fights the raider while it closes and while it fires, so one answer a site serves
    /// every tower kind weighed there. Read along the whole walk from their base, a tower anywhere on the raider's way
    /// counted as guarding the building at its end, though the raider walks through its reach in seconds and fires from
    /// beyond it: the commander's second plan put a Light Laser Tower at mid-map (3712,3200), 2,900 from the extractor
    /// at (800,2400) it was to guard, with a Solar Collector beside it, the lab dropped, and the metal spilled at 2:00
    /// (v1a57 f=318 `tower:armllt@3712,3200 covers=1`, its twin in memory the same)
    pub fn near(&self, at: Vec3, range: f32) -> Option<f32> {
        if self.stand.d2(&at) > 2.0 * range + 1.0 {
            return None;
        }
        let from = self.walk.iter().position(|p| p.d2(&self.stand) <= range).unwrap_or(self.walk.len().saturating_sub(1));
        // to the steps, not only the points they join: those stand about 256 elmos apart (`raid_paths`)
        let d = path_near(&self.walk[from..], at).0;
        (d <= range).then_some(d)
    }
}

/// The extractors standing or framed (`Brain::extractors`): ours as (where, kind, finished), theirs by where
pub struct Extractors {
    pub ours: Vec<(Vec3, i32, bool)>,
    pub theirs: Vec<Vec3>,
}

/// The same units with one entry per kind, the weights summed (`force_of` and `dps_vs` are sums over weighted kinds).
pub(crate) fn merge_kinds(u: &[(i32, f32)]) -> Vec<(i32, f32)> {
    let mut m: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
    for &(k, w) in u {
        *m.entry(k).or_default() += w;
    }
    m.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::{e_short, EDraw};

    /// The refused Construction Vehicle of sim xh1 f=3420: 1,950 energy over 17 s where 99 a second is freed for it.
    /// 700 in a store of 1,300 pays the rest; 100 doesn't
    #[test]
    fn a_draw_dearer_than_the_store_is_paid_as_the_energy_comes() {
        let draw = EDraw { from: 4.0, freed: 99.0, secs: 17.0, total: 1950.0, make: 0.0 };
        assert_eq!(e_short(&[700.0; 40], &[], &[], 1300.0, 40.0, &[&draw], |_| 0.0), None);
        assert!(e_short(&[100.0; 40], &[], &[], 1300.0, 40.0, &[&draw], |_| 0.0).is_some());
    }

    /// What a full store throws away pays the draw of its own second, and none of it is there for a later one
    #[test]
    fn what_was_thrown_before_the_draw_does_not_pay_it() {
        let mut thrown = vec![100.0; 10];
        thrown.resize(40, 0.0);
        let draw = EDraw { from: 10.0, freed: 0.0, secs: 10.0, total: 1500.0, make: 0.0 };
        assert!(e_short(&[1000.0; 40], &thrown, &[], 1000.0, 40.0, &[&draw], |_| 0.0).is_some());
        assert_eq!(e_short(&[1000.0; 40], &[100.0; 40], &[], 1000.0, 40.0, &[&draw], |_| 0.0), None);
    }
}

/// Whether a building worth `worth` a horizon `h` goes back to its own site: beside the builder's stand a raid takes
/// `more` of it than there, and the walk back puts it off by `walk` seconds of the horizon (`goes_back`)
fn back_pays(more: f32, worth: f32, walk: f32, h: f32) -> bool {
    walk.is_finite() && more > worth * walk / h.max(f32::EPSILON)
}

/// When a lab's first unit in the forecast draws, in seconds from now: (from, until). One in the yard (`under_way`: the
/// seconds left of it) draws from now; one not begun yet (`secs` to build) waits what is left of the lab's measured `gap`,
/// `since` seconds of it gone. Drawn from now at its mean over build and gap instead, every lab between two units, and
/// each Construction Turret and commander guarding it, took energy the world did not spend: jobs said 549 a second against
/// 454 drawn, and 74% of the Construction Turrets refused for energy would have fitted (sims mr_0, mt_0-6, 2026-12-22)
fn lab_first(under_way: Option<f32>, secs: f32, gap: f32, since: f32) -> (f32, f32) {
    match under_way {
        Some(rem) => (0.0, rem),
        None => {
            let wait = (gap - since).max(0.0);
            (wait, wait + secs)
        }
    }
}

/// Whether the commander takes a fight it wins rather than leave it: the fight's price (the risk of the walk to it `walk`,
/// and the share of the stake its hp gives there `give`, less what it kills and saves `gain`) under the leave's `leave`.
fn fight_over_leave(walk: f32, give: f32, gain: f32, leave: f32) -> bool {
    walk + give - gain < leave
}

#[cfg(test)]
mod fight_over_leave_tests {
    use super::fight_over_leave;

    /// One Grunt in our base, killed in 2.2 s, while the leave costs three times the fight (sim km_3 f=7440: walk=1393/147,
    /// 92 of 2180 hp of a stake of 22,185, cover 6329)
    #[test]
    fn a_grunt_at_home_is_fought() {
        assert!(fight_over_leave(1393.0, 92.0 / 2180.0 * 22185.0, 147.0, 6329.0));
    }
    /// The opposite: a walk into their army is left for the cheaper cover, however weak the foe it walks at (sim lg_3
    /// 13:20: the fight 276,857 against the leave's 18,346)
    #[test]
    fn a_walk_into_their_army_is_left() {
        assert!(!fight_over_leave(276_857.0, 0.0, 0.0, 18_346.0));
    }
}

#[cfg(test)]
mod lab_first_tests {
    use super::lab_first;

    /// a Vehicle Plant's unit just done (gap 1.1 s, 6.8 s builds: the medians of 543 units in sims mr_0-6): nothing is
    /// drawn until the gap is over, then the whole unit
    #[test]
    fn a_lab_between_two_units_draws_nothing_yet() {
        let (from, until) = lab_first(None, 6.8, 1.1, 0.0);
        assert!((from - 1.1).abs() < 1e-4 && (until - 7.9).abs() < 1e-4);
        assert!((lab_first(None, 6.8, 1.1, 0.6).0 - 0.5).abs() < 1e-4);
    }

    /// and one at work, one without a gap, or one past its gap draws from now
    #[test]
    fn a_lab_at_work_draws_now() {
        assert_eq!(lab_first(Some(3.0), 6.8, 1.1, 0.0), (0.0, 3.0));
        assert_eq!(lab_first(None, 6.8, 0.0, 0.0), (0.0, 6.8));
        assert_eq!(lab_first(None, 6.8, 1.1, 5.0), (0.0, 6.8));
    }
}

#[cfg(test)]
mod stand_tests {
    use super::back_pays;

    /// the opening's Solar after the forward extractor (1184,3328) as sim probe_0 read it at f=318: 305 more lost there
    /// than at home, 18 s of walk
    #[test]
    fn a_building_goes_back_from_a_stand_that_loses_more_than_the_walk() {
        assert!(back_pays(319.0 - 14.0, 3372.0, 18.0, 1086.0));
    }

    /// and a stand as safe as home is built on without a walk (the same Solar at f=2: 137 against 112), as is one no
    /// walk leads back from
    #[test]
    fn a_safe_stand_is_built_on() {
        assert!(!back_pays(137.0 - 112.0, 29158.0, 18.0, 1641.0));
        assert!(!back_pays(0.0, 0.0, 18.0, 1086.0));
        assert!(!back_pays(305.0, 3372.0, f32::INFINITY, 1086.0));
    }
}
