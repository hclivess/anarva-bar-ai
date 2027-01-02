//! Who can raid where, and when: their raiders' walks to our ground, the first of them to arrive, the defenders
//! that reach it in time, and the strength they meet.

use crate::brain::econ::{RaidWay, TimeOnDrop, seconds};
use crate::brain::{Brain, FPS};
use crate::defs::Def;
use crate::game::{Game, Vec3};

/// The chance that a fighter somewhere within `gone` of where it was last seen (or anywhere on the `map`'s ground, if that
/// is less) is on the `swept` ground: the share of its ground swept. One whose whole ground is in `sight` is there
pub(crate) fn chance_met(swept: f32, sight: f32, gone: f32, map: f32) -> f32 {
    let r = (gone - sight).max(0.0);
    let ground = (std::f32::consts::PI * r * r).min(map);
    if ground <= swept { 1.0 } else { swept / ground }
}

/// What a raid takes at one building `b` it fires on: worth `v` standing, `cost` of it its own, the fire on it from
/// `start` and `kill` seconds long unless something ends it at `end`, all in seconds from now over the horizon `h`. Read
/// by both raids forecast, ours on theirs and theirs on ours (`our_raid_takes`, `raid_takes`), only where the raid is not
/// beaten there. Felled, it takes the cost, and what the building would make in the time left. A Solar stops at the first
/// hit (`Def::shut`), so its energy is taken from then, not from its fall; and one left standing stays dark for its wait
/// after the last hit, where any other building loses nothing
pub(crate) fn stop_takes(b: &Def, (cost, v): (f32, f32), (start, kill, end): (f32, f32, f32), h: f32, ev: f32) -> f32 {
    // metal-equivalent a second (its upkeep is negative: that is its energy)
    let makes = (-b.upkeep_e).max(0.0) / ev.max(f32::EPSILON);
    let fell = start + kill;
    if fell <= end.min(h) {
        let dark = if b.shut.is_some() { kill * makes } else { 0.0 };
        return cost + (v - cost).max(0.0) * (1.0 - fell / h.max(f32::EPSILON)).max(0.0) + dark;
    }
    let fired = end.min(h) - start;
    match b.shut {
        Some(s) if fired > 0.0 => (fired + s.dark()).min(h - start) * makes,
        _ => 0.0,
    }
}

/// Their raiders that have hit a building or a constructor of ours on our side (`Brain::behind_raid`), and how often ours answer one in time
#[derive(Default)]
pub struct RaidersHit {
    /// those that live, by unit id: the kind, and whether it has razed anything of ours
    pub live: std::collections::BTreeMap<i32, (i32, bool)>,
    /// all that came
    pub came: f32,
    /// those we killed before they razed anything: the share of `came` our fighters are counted at where they could be in time
    /// (`job_tower`). All we killed, however late, were counted until v1a272: 37-67 % to 20:00 in v1a266-272, where 17-44 % were stopped
    pub stopped: f32,
}

impl RaidersHit {
    /// One of them, of kind `def`, hits ours for the first time
    pub fn hits(&mut self, id: i32, def: i32) {
        self.live.insert(id, (def, false));
        self.came += 1.0;
    }

    /// It has razed a building of ours: killed later, it was not stopped
    pub fn razed(&mut self, id: i32) {
        if let Some(r) = self.live.get_mut(&id) {
            r.1 = true;
        }
    }

    /// It is dead. Whether it was one of them
    pub fn killed(&mut self, id: i32) -> bool {
        let was = self.live.remove(&id);
        self.stopped += if was.is_some_and(|r| !r.1) { 1.0 } else { 0.0 };
        was.is_some()
    }
}

/// How many packs raiders stand in, each told by where it is and how far it fires: two are of one pack when both can fire on what
/// stands between them
fn packs(at: &[(Vec3, f32)]) -> usize {
    let mut of: Vec<usize> = (0..at.len()).collect();
    for i in 0..at.len() {
        for j in 0..i {
            // along: two guns' reach, no walk
            if of[i] != of[j] && at[i].0.d2(&at[j].0) <= at[i].1 + at[j].1 {
                let (a, b) = (of[i], of[j]);
                of.iter_mut().filter(|x| **x == a).for_each(|x| *x = b);
            }
        }
    }
    of.sort_unstable();
    of.dedup();
    of.len()
}

#[cfg(test)]
mod raiders_tests {
    use super::{packs, RaidersHit};
    use crate::game::Vec3;

    /// Three packs of Grunts over a base are three, and a file of them one behind another is one pack; the opposite: eight together
    /// are one pack of eight, and nobody is none
    #[test]
    fn raiders_come_in_packs() {
        let at = |x: f32, z: f32| (Vec3 { x, y: 0.0, z }, 200.0);
        assert_eq!(packs(&[at(0.0, 0.0), at(100.0, 0.0), at(3000.0, 0.0), at(0.0, 2500.0), at(50.0, 2600.0)]), 3);
        assert_eq!(packs(&[at(0.0, 0.0), at(900.0, 0.0), at(300.0, 0.0), at(600.0, 0.0)]), 1);
        assert_eq!(packs(&(0..8).map(|i| at(i as f32 * 40.0, 0.0)).collect::<Vec<_>>()), 1);
        assert_eq!(packs(&[]), 0);
    }

    /// A raider killed after it razed something was not stopped, one killed before was; one that never hit ours is none of them
    #[test]
    fn a_raider_killed_too_late_was_not_stopped() {
        let mut r = RaidersHit::default();
        r.hits(1, 7);
        r.hits(2, 7);
        r.razed(1);
        r.razed(9);
        assert!(r.killed(1) && r.killed(2) && !r.killed(9));
        assert_eq!((r.came, r.stopped, r.live.len()), (2.0, 1.0, 0));
    }
}

#[cfg(test)]
mod stop_takes_tests {
    use super::stop_takes;
    use crate::defs::{Def, Shut};

    /// a Solar (BAR: 155 metal, 20 energy a second, 340 health) and an advanced one (no `Shut`)
    fn solar(shut: Option<Shut>) -> Def {
        Def { health: 340.0, upkeep_e: -20.0, cost_m: 155.0, shut, ..Default::default() }
    }
    const EV: f32 = 60.0;
    const H: f32 = 300.0;

    /// A raid driven off after 5 s of fire has still taken 14.5 s of its energy; one that fells it takes its energy from the
    /// first hit
    #[test]
    fn a_solar_hit_and_left_standing_costs_its_energy() {
        let b = solar(Shut::of("armsolar", Some(8.0)));
        let got = stop_takes(&b, (155.0, 255.0), (10.0, 60.0, 15.0), H, EV);
        assert!((got - 14.5 * 20.0 / EV).abs() < 1e-3, "{got}");
        let fell = stop_takes(&b, (155.0, 255.0), (10.0, 20.0, f32::INFINITY), H, EV);
        assert!((fell - (155.0 + 100.0 * 0.9 + 20.0 * 20.0 / EV)).abs() < 1e-3, "{fell}");
    }

    /// The opposite: an advanced Solar loses nothing it is not killed for, a raid ended before it fires takes nothing, and
    /// a dark Solar is far less than the Pawn (54 metal) that would die for it
    #[test]
    fn the_dark_alone_is_no_reason_to_die() {
        assert_eq!(stop_takes(&solar(None), (155.0, 255.0), (10.0, 60.0, 15.0), H, EV), 0.0);
        let b = solar(Shut::of("armsolar", Some(8.0)));
        assert_eq!(stop_takes(&b, (155.0, 255.0), (10.0, 60.0, 9.0), H, EV), 0.0);
        assert!(stop_takes(&b, (155.0, 255.0), (10.0, 60.0, 40.0), H, EV) < 54.0);
    }
}

#[cfg(test)]
mod chance_met_tests {
    use super::chance_met;

    /// Comet Catcher's ground, a commander's sight, and what a walk of `secs` sweeps with a Grunt's pace across it
    const MAP: f32 = 8192.0 * 6144.0;
    const SIGHT: f32 = 450.0;
    /// The ground a walk of `secs` seconds sweeps with its sight, a Grunt crossing it at its own pace
    fn swept(secs: f32) -> f32 {
        2.0 * SIGHT * 81.0f32.hypot(37.0) * secs
    }

    /// Sim pr_3 f=6270: the walk home of 34 s after killing one Grunt was priced as met by all five never seen, 5,838 of a
    /// 13,975 stake, against 6,201 gained; the rest of the cost was 3,600
    #[test]
    fn an_unseen_raid_is_not_everywhere() {
        assert!(5838.0 * chance_met(swept(34.0), SIGHT, f32::INFINITY, MAP) + 3600.0 < 6201.0);
    }

    /// The opposite: one that went out of sight beside it 5 s ago is there
    #[test]
    fn one_just_out_of_sight_is_there() {
        assert_eq!(chance_met(swept(5.0), SIGHT, 81.0 * 5.0, MAP), 1.0);
    }

    /// The opposite: ten minutes of walking in the open are all but surely found
    #[test]
    fn a_long_stay_is_found() {
        assert!(chance_met(swept(600.0), SIGHT, f32::INFINITY, MAP) > 0.9);
    }
}

/// Whether a walk ends within `t` seconds: `line` is the least it can take, `kept` its seconds once `walk` was asked. One
/// the line says is too late is not asked (`Brain::known_by`)
fn in_time(line: f32, t: f32, kept: &std::cell::OnceCell<f32>, walk: impl FnOnce() -> f32) -> bool {
    line <= t && *kept.get_or_init(walk) <= t
}

/// The seconds until a fighter that sets out in `out` seconds at `pace` has walked `len`: one that set out before is there
/// already where its walk is over (`Brain::unseen_from`)
pub(crate) fn unseen_at(out: f32, pace: f32, len: f32) -> f32 {
    if pace <= 0.0 { f32::INFINITY } else { (out + len / pace).max(0.0) }
}

/// The chance their commander comes to a place of ours within `t` seconds, `now` seconds into the game. It has come `came`
/// times so far, and what the next seconds bring is told from those that passed: the longer it stayed away, the surer it
/// stays. That it could walk there was read as its being there: it stood whole in every raid from 0:47 on and halved what
/// our commander could win (v1a170 f=7306: `alone=0.21` against it, a Tick and three Pawns, for a site 140 off), where in
/// ten real games' tracks (v1a163-170) 7 of 2,063 looks had the two within 600 of each other
pub(crate) fn com_comes(now: f32, t: f32, came: bool) -> f32 {
    let stays = now.max(0.0) / (now.max(0.0) + t.max(0.0)).max(f32::EPSILON);
    1.0 - if came { stays * stays } else { stays }
}

#[cfg(test)]
mod com_comes_tests {
    use super::com_comes;

    // v1a170: four minutes in and never seen on our half, a two-minute job doesn't meet it as a sure thing; a job of
    // seconds hardly does. The opposite: right at the start a long job may well meet it, and one that has come once
    // (rs167: it killed our Bot Lab at 5:09) comes again more likely than one that never did
    #[test]
    fn a_commander_that_stayed_away_is_not_in_every_raid() {
        assert!(com_comes(243.0, 119.0, false) < 0.35);
        assert!(com_comes(243.0, 5.0, false) < 0.03);
        assert!(com_comes(10.0, 119.0, false) > 0.9);
        assert!(com_comes(243.0, 119.0, true) > 1.5 * com_comes(243.0, 119.0, false));
        assert_eq!(com_comes(243.0, 0.0, true), 0.0);
    }
}

/// Who of theirs a raid is counted from, the same for every place (`Brain::raid_side`)
pub struct RaidSide {
    /// each fighter on the ground we know, in the world's order: kind, where, how far it may have gone since
    known: Vec<(i32, Vec3, f32)>,
    /// their metal, the commander left out
    known_m: f32,
    /// what their raid is made of, by share (`raid_kinds`)
    kinds: Vec<(i32, f32)>,
    com_known: bool,
    /// their commander was seen nearer our home than theirs this game
    com_came: bool,
}

/// A raid as one place reads it (`Brain::raid_place`): each known fighter's seconds there, in `RaidSide::known`'s order,
/// asked when first needed
pub struct RaidPlace {
    side: std::rc::Rc<RaidSide>,
    walks: Vec<std::cell::OnceCell<f32>>,
}

/// What of theirs we have not seen, by what they can make (`Brain::unseen_made`)
struct Unseen {
    /// the kinds, by share, one such fighter's metal and its pace
    mix: Vec<(i32, f32)>,
    unit_m: f32,
    pace: f32,
    /// the fighter metal a second they have shown, and what a lab of theirs makes unseen from `blind_from` seconds on
    rate: f32,
    blind: f32,
    blind_from: f32,
    /// the fighter metal we know of, alive and killed
    known: f32,
}

impl Unseen {
    /// The fighters of theirs unseen that have been made and have set out `left` seconds after the first could be out
    fn count(&self, left: f32) -> f32 {
        // none before the first is out: with no rate shown, one fighter stood the first at every spot from 0:00 whatever
        // `first` said (rs170 spectator: `held=0.00 raid=1.0` at the corner extractor at 0:00, four Sentries before
        // the lab)
        // within a frame of none is the first itself: raid_first sets `t` to its walk after `first`, and `left` is then
        // 0 but for rounding, the side of 0 it fell on deciding whether the lab saw any raid (v1a06 in memory, f=2610 to
        // f=3750: `raid=0` on every lab pick, two Construction Bots before the first Pawn at 145 s)
        let made_m = if left < -1.0 / FPS {
            0.0
        } else {
            self.unit_m + (left * self.rate).max((left - self.blind_from).max(0.0) * self.blind)
        };
        // a lab makes whole fighters: one not finished stands nowhere. Counted as the metal made so far, the raid grew
        // by a fraction of a fighter every frame and at every builder's arrival time, so every spot's hold was asked
        // as a new question: `held.*` 6,853 calls a game minute for 11 minutes, 41k of 65k misses on keys never seen
        // (v1a42 replayed; the gate game in memory, 20 minutes). Whole, the raid changes when one more is out
        let made_m = (made_m / self.unit_m).floor() * self.unit_m;
        (made_m - self.known).max(0.0) / self.unit_m
    }
}

impl Brain {
    /// A spot in their start box that their commander could have reached and put an extractor on by now, and that none
    /// of ours sees free this moment: a player takes it as theirs - the opponent's start metal is the first thing it
    /// builds (rs119: from 3:28 to 5:27 our builders' top pick was `armmex@32,1952`, BARb's start spot, `held=0.00`,
    /// 65 picks; three Construction Bots died on the way and constructors fell from 6 to 2)
    pub fn theirs_unseen(&self, g: &Game, at: Vec3) -> bool {
        let Some(r) = self
            .setup
            .boxes
            .iter()
            .find(|(&a, _)| a != g.ally)
            .map(|(_, r)| *r)
        else {
            return false;
        };
        if at.x < r.x0 || at.x > r.x1 || at.z < r.z0 || at.z > r.z1 {
            return false;
        }
        let Some(c) = self.def(self.their_com) else {
            return false;
        };
        // their extractor: the quickest one their commander builds
        let build = c
            .options
            .iter()
            .filter_map(|&i| self.def(i))
            .filter(|d| d.is_mex())
            .map(|d| d.build_time / c.build_speed.max(f32::EPSILON))
            .fold(f32::INFINITY, f32::min);
        let walk =
            self.walk_own(c, self.enemy_home, at, c.build_distance);
        if g.frame as f32 / FPS < walk + build {
            return false;
        }
        !self
            .world
            .own
            .values()
            .any(|o| self.def(o.def).is_some_and(|d| o.pos.d2(&at) <= d.los))
    }

    /// Where a raider of reach `r` stands to hit `target`: the first point of its way in (`path`, from their base) within
    /// its reach of the target, or with no way known, the target moved by its reach toward their base. A tower guards a
    /// building only if it reaches that point: the raider never has to come nearer (rs237: our Sentries at (2304,1312)
    /// and (2336,1472), 321 and 400 behind the middle extractor (1984,1280) on our side, read it covered at reach 430;
    /// Gators (reach 230) killed it from the west 6 times 2:01-11:58. The Hooked winner 1415ee6a put its Sentry at
    /// (1696,1104) at 0:39, on the raiders' side of its middle extractor (2048,1344), where they stand to fire)
    pub fn raider_stand(&self, target: Vec3, r: f32, path: Option<&[Vec3]>) -> Vec3 {
        // (where the step crosses into reach, not the next waypoint: the road's points stand a block of the ground apart,
        // about 256 elmos, farther than a Gator reaches, and the first one in reach can be the building itself)
        if let Some(p) = path.filter(|p| p.iter().any(|x| x.d2(&target) <= r)) {
            if let Some(s) = crate::brain::ground::cut_at(p.to_vec(), target, r).last() {
                return *s;
            }
        }
        let to = self.enemy_home.sub(&target);
        let n = to.len2();
        if n <= r {
            return self.enemy_home;
        }
        target.add(&to.scale(r / n))
    }

    /// The reach a raid fires from: its longest-reaching ground weapon (the raider stops at its own reach)
    pub fn raid_reach(&self, raid: &[(i32, f32)]) -> f32 {
        raid.iter()
            .filter_map(|&(i, _)| self.def(i))
            .map(|d| d.range_ground)
            .fold(0.0, f32::max)
    }

    /// Whether an enemy tower we have seen (still standing as far as we know) reaches `p` against `u`.
    pub fn tower_covers(&self, p: Vec3, u: &Def) -> bool {
        // to the building's edge, not its middle: the shot lands anywhere on its footprint (8 elmos a footprint square,
        // engine fact) (rs141 3:11-3:43: a Guard heard 442 from the Tidal sites, reach 435, `tw=0`; 11 Tidal frames killed
        // in 1-10 s each)
        let edge = if u.mobile {
            0.0
        } else {
            (u.xsize.max(u.zsize) * 4) as f32
        };
        self.world.enemies.values().any(|e| {
            self.def(e.def).is_some_and(|t| {
                !t.mobile
                    && t.is_armed()
                    && self.defs.dps(t, u) > 0.0
                    && e.pos.d2(&p)
                        <= self
                            .defs
                            .range_vs(t, u)
                            .max(self.world.hit_reach.get(&e.id).copied().unwrap_or(0.0))
                            + edge
            })
        })
    }

    /// What of theirs fights for `at` within `t` seconds besides the raid on our side: their towers whose reach covers it,
    /// their armed units on their side that get there in time (from where last seen), and their commander - from its last
    /// known place, or before it was seen from their start, where a player knows it stands (rs110 on Hooked: our commander
    /// sent for the extractor on BARb's own corner, `mex:armmex@32,1952 ... held=0.00 won=1.00`, their army 0 but their
    /// commander and a Guard there; it died to the Guard at 7:41 with our army 735 against 0)
    pub fn defenders(&self, at: Vec3, t: f32) -> Vec<(i32, f32)> {
        let mut out = Vec::new();
        let mut com_known = false;
        for e in self.world.enemies.values() {
            let Some(d) = self.def(e.def).filter(|d| d.is_armed() && !d.flies) else {
                continue;
            };
            // a mobile one out of our sight and radar is not where we saw it: it is in the army we place below
            if d.mobile && !(e.los || e.radar) {
                continue;
            }
            com_known |= d.commander;
            let ours = e.pos.d2(&self.home) < e.pos.d2(&self.enemy_home);
            let reach = if d.mobile {
                !ours && self.walks_by(d, e.pos, at, d.range_ground, t)
            } else {
                e.pos.d2(&at) <= d.range_ground
            };
            if reach {
                out.push((e.def, 1.0));
            }
        }
        // what comes from their base makes one walk, whatever its kind: asked of the ground once a move type
        let mut from_home = super::walk::OneWalk::default();
        if !com_known {
            if let Some(c) = self.def(self.their_com) {
                if self.walks_by_once(&mut from_home, c, self.enemy_home, at, c.range_ground, t) {
                    out.push((c.id, 1.0));
                }
            }
        }
        // and the part of their army we have not seen stands where it comes from, their base, as a player takes it: what
        // they made and we never saw is between their labs and us, not nowhere (rs112: BARb's own corner (32,1952) read
        // unguarded with only its commander and Grunts there, last seen elsewhere - `mex:armmex@32,1952 v=19322
        // held=0.00`, the commander's top pick five times, 10 Construction Bots lost in BARb's half)
        let ctx = self.enemy_ctx();
        let total: f32 = ctx
            .scaled
            .iter()
            .filter_map(|&(u, w)| self.def(u).map(|d| w * d.cost_m))
            .sum();
        if ctx.unknown_m > 0.0 && total > 0.0 {
            let share = (ctx.unknown_m / total).min(1.0);
            for &(u, w) in &ctx.scaled {
                let Some(d) = self.def(u).filter(|d| !d.flies) else {
                    continue;
                };
                if self.walks_by_once(&mut from_home, d, self.enemy_home, at, d.range_ground, t) {
                    out.push((u, w * share));
                }
            }
        }
        out
    }

    /// When their first ground fighter can be out, in seconds of the game: the quickest lab a commander builds, then
    /// their quickest ground fighter from it (the clock tells a player as much; our commander's options and build power
    /// stand for theirs). A build runs only as fast as its energy comes: the lab draws its energy cost over its build,
    /// and past the energy the game starts us with, a commander's own make pays it - unless it puts up energy first, which
    /// is what a player does and takes as long: the lab done no sooner than its energy beyond the start is made. Charged
    /// build time alone it read 0:24, every spot raided from 1:00 on (rs168 raid_check: 119-221 metal at the middle at
    /// 1:00-1:30 against 0-26); BARb's lab stood at 1:04-1:20 after an extractor and three Solars, its first fighter at
    /// 1:20-1:28 (rs167-rs169 deep capture). That is the soonest the game allows, not when a player has it: the
    /// starting store pays for a lab at 0:25 and leaves the commander no income, and no player does it (rs170: `ready=25`,
    /// every spot raided from 0:25, four Sentries before the lab at 4:05; BARb's lab at 1:14). A player reads the
    /// opponent's opening by their own: they face the same choice, so their lab stands no sooner than our best order puts
    /// ours (`plan_lab`, the order search), and their first fighter one build after it.
    /// Before our first plan there is no such clock, and the physical floor stood in: `ready=25` at 0:00 made every spot
    /// read raided, the first plan put the lab first (0:31, no extractor before it) and that lab became their clock, a
    /// fixed point of its own making (gate11 raid_check: their first fighter forecast at the middle by 0:50, in truth
    /// 1:30; the winners on Comet Catcher put three extractors and two energy before the lab at 1:17). A player's first
    /// plan is drawn with nothing of theirs able to come yet, and the lab it puts is the clock from then on.
    pub fn their_first(&self) -> f32 {
        self.their_first_physical().max(
            self.plan_lab
                .get()
                .map_or(f32::INFINITY, |lab| lab + self.their_unit_secs()),
        )
    }

    /// The speed of the fighter `their_unit_secs` times: their first raid walks at its own pace. Walked at their fastest
    /// ground fighter's of any lab (a hovercraft's), the first Grunt crossed Comet Catcher in 28 s and the plan met
    /// it at 1:31 (vs110 replayed, sim op113 f=196: `army_from=91`, their first fighter at 63 s; in truth a Grunt at our
    /// extractor at 2:02)
    pub(crate) fn their_first_speed(&self) -> f32 {
        self.their_coms()
            .into_iter()
            .flat_map(|c| c.options.iter())
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                    .map(move |d| (d.build_time / l.build_speed.max(f32::EPSILON), d.speed))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(0.0, |x| x.1)
    }

    /// The fighter `their_unit_secs` times: their quickest ground fighter to build, their first raid.
    pub(crate) fn their_first_def(&self) -> Option<&Def> {
        self.their_coms()
            .into_iter()
            .flat_map(|c| c.options.iter())
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                    .map(move |d| (d.build_time / l.build_speed.max(f32::EPSILON), d))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }

    /// Every ground fighter the labs their commander builds can make: what their first raids are made of.
    pub(crate) fn their_first_labs(&self) -> Vec<&Def> {
        let mut v: Vec<&Def> = self
            .their_coms()
            .into_iter()
            .flat_map(|c| c.options.iter())
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
            })
            .collect();
        v.sort_by_key(|d| d.id);
        v.dedup_by_key(|d| d.id);
        v
    }

    /// Their quickest ground fighter's build time at their quickest lab.
    pub(crate) fn their_unit_secs(&self) -> f32 {
        let coms = self.their_coms();
        if coms.is_empty() {
            return 0.0;
        }
        coms.into_iter()
            .flat_map(|c| c.options.iter())
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                    .map(move |d| d.build_time / l.build_speed.max(f32::EPSILON))
            })
            .fold(f32::MAX, f32::min)
    }

    /// The soonest their lab and first fighter can be, by build time and the energy beyond the start alone: the lab's
    /// and the fighter's both, the fighter being paid from the same commander's make once the start is spent (charged
    /// the lab's alone, a plant on the starting store read its first fighter at 0:25+; vs109, our own plant at 0:22 on
    /// that store, its first fighter at 2:00, the energy empty from 0:30)
    pub(crate) fn their_first_physical(&self) -> f32 {
        let unit = |l: &Def| {
            self.their_t1
                .iter()
                .filter_map(|&i| self.def(i))
                .filter(|d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                .map(|d| (d.build_time / l.build_speed.max(f32::EPSILON), d.cost_e))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap_or((f32::MAX, 0.0))
        };
        let coms = self.their_coms();
        if coms.is_empty() {
            return 0.0;
        }
        coms.into_iter()
            .flat_map(|c| {
                c.options
                    .iter()
                    .filter_map(|&l| self.def(l))
                    .filter(|l| l.factory && l.build_speed > 0.0)
                    .map(move |l| (c, l))
            })
            .map(|(c, l)| {
                let (secs, unit_e) = unit(l);
                let built = l.build_time / c.build_speed.max(f32::EPSILON) + secs;
                let paid = (l.cost_e + unit_e - self.start_e).max(0.0) / c.make_e.max(f32::EPSILON);
                built.max(paid)
            })
            .fold(f32::MAX, f32::min)
    }

    /// The commanders their first lab can come from: theirs once known (the setup, the engine's side, or seen), else
    /// every starting commander of the game, their raid as soon as any of them can make it (`Brain::new`)
    pub(crate) fn their_coms(&self) -> Vec<&Def> {
        match self.def(self.their_com) {
            Some(c) => vec![c],
            None => self.start_coms.iter().filter_map(|&c| self.def(c)).collect(),
        }
    }

    /// What a fighter of theirs we have not seen is: each ground kind with its share, for every reader of a raid (`raid_by`,
    /// its walk in `spot_hold`, its way through our buildings in `raid_route`, what a radar warns of in `warn_gain`). The
    /// kinds seen and killed, one for each unit, and one unit more spread evenly over the ground fighters their labs can
    /// make: before any is seen nothing tells one kind from another, and each one seen weighs as much as all of that.
    /// Taken as their fastest until one was seen, the raid was Rovers of 26 metal, 4-12 of them, held at 1.00 by our first
    /// fighters, to 4:30 and later (sim cal27_1 `[ANV-RAID]` f=1035-5415), while their plant had made Gators of 120 metal
    /// since 1:30-2:15 in 13 of 16 games and those killed 25 of the 34 buildings we lost from 2:00 to 5:00 (cal27_1-16);
    /// extractors read `held=0.90-0.99` where 60-76% stood, and a radar warned of nothing worth having
    pub(crate) fn raid_kinds(&self) -> Vec<(i32, f32)> {
        let ground = |d: &&Def| self.is_fighter(d) && !d.flies && d.range_ground > 0.0 && d.speed > 0.0;
        let can: Vec<i32> = self.their_options().into_iter().filter(|&i| self.def(i).as_ref().is_some_and(ground)).collect();
        let mut n: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
        for &i in &can {
            *n.entry(i).or_insert(0.0) += 1.0 / can.len() as f32;
        }
        for e in self.world.enemies.values().filter(|e| self.def(e.def).as_ref().is_some_and(ground)) {
            *n.entry(e.def).or_insert(0.0) += 1.0;
        }
        // those we killed show what they make as well as those alive: counted only while alive, the forecast went back to
        // Rascals once the Grunt that showed their Bot Lab died (rs171 spectator: `corfav` expected from 1:42 to the end
        // against Grunts)
        for (&i, &k) in self.world.killed_kinds.iter().filter(|x| self.def(*x.0).as_ref().is_some_and(ground)) {
            *n.entry(i).or_insert(0.0) += k;
        }
        let all: f32 = n.values().sum();
        n.into_iter().map(|(i, k)| (i, k / all.max(f32::EPSILON))).collect()
    }

    /// How fast the raid of `raid_kinds` walks: its mean time over a way, the same for when it comes (`spot_hold`) and for
    /// what stands there by then (`raid_by`). Two speeds made a raid that came with nobody in it
    pub(crate) fn raid_speed(&self, kinds: &[(i32, f32)]) -> f32 {
        // along: a mean pace (each kind's share over its speed), no walk; the walk itself is the door's (`walk_kinds`)
        let slow: f32 = kinds.iter().filter_map(|&(i, w)| self.def(i).map(|d| w / d.speed.max(f32::EPSILON))).sum();
        if slow > 0.0 { 1.0 / slow } else { 0.0 }
    }

    /// The raid that can stand at `at` within `t` seconds: every fighter of theirs that can be there by then, and what
    /// it is. Checked against the truth by tools/raid_check.py on the `[ANV-RAID]` line (owner, 2026-12-01: "nothing is
    /// to be left unmodelled, always have feedback"); rs167 set the parts:
    /// - each armed ground unit of theirs we know of, by its walk from where it was last seen less the ground it may
    ///   have covered since. Their commander too, from their start while never seen (building there until then): it is their
    ///   strongest unit early and it walks (rs167: their commander on our half from 3:00, `c` in raid_check, killed the second Bot Lab at 5:09;
    ///   counted only while in sight, the model read our commander alone as winning every spot back, `won=1.00`);
    /// - what their labs have made and we haven't seen, on the game clock: a lab up and its first fighter out `first`
    ///   seconds into the game (spot_hold's clock, a player's too), then fighter metal as fast as the lab's build power
    ///   and their metal (theirs taken as ours while unseen, the horizon's premise) let it, less the fighters we know of
    ///   and those we killed. Counted from now instead, every forecast began again at none (rs167 `[ANV-RAID]` 1:00-4:30:
    ///   `+0:0.0` each time with one or two of theirs on our half);
    /// - made as the kinds of fighter they can be (`raid_kinds`). As the fastest always, the
    ///   metal was right and the count three times too high, scouts our commander beats (rs167: forecast 15.6 by +120 s,
    ///   five 120-metal fighters in truth).
    pub fn raid_by(&self, g: &Game, at: Vec3, t: f32, first: f32) -> Vec<(i32, f32)> {
        let place = self.raid_place(g, at);
        let mut out: Vec<(i32, f32)> = self.known_by(at, &place, t).map(|k| (k.0, self.counts_as(g, at, t, &place.side, k))).collect();
        if !place.side.com_known {
            if let Some(c) = self.def(self.their_com) {
                // never seen: at their start now, building there (a commander builds its base first) and walking from
                // there. Walking since the game began, it stood at every spot by the time a raid did and no spot was
                // held (rs169 decide: `armck=-0.192` at 1:16); raid_check had it forecast and not there 15-17 times in a
                // game against 4 times there (rs167, rs168)
                // - and building its base means walking its route, place to place (their_com_route, as the start reads
                // it): from home straight at every site we weigh, their commander stood at the pond by 0:30 and every
                // Tidal there read as lost (rs224 f=630: `energy:armtide@1576,1016 [frame_risk=270 won=0.00]`,
                // `[ANV-RAID] +30:1.0/26c` - the `c` their commander), so the commander built a Radar and the lab at home
                // while the start had been chosen for the pond; in truth BARb's commander built at its corner start
                // planned again only once their base is read past their commander's build reach from where it was
                // planned: a start within its reach builds what that one would (start.rs `grid`). Planned again at every
                // move of the base's estimate (a lab's centroid, buildings weighed by cost), it was ~9500 path queries
                // on one frame (rs273 replayed 9:22: `path=38/9488`, `path@walk_s=146528` in the 10:00 minute)
                let stale = self
                    .their_route
                    .borrow()
                    .as_ref()
                    .is_none_or(|r| r.0.d2(&self.enemy_home) > c.build_distance);
                if stale {
                    let r = self.their_com_route(g, self.enemy_home);
                    *self.their_route.borrow_mut() = Some((self.enemy_home, r));
                }
                let route = self.their_route.borrow();
                let route = route.as_ref().map_or(&[][..], |r| &r.1[..]);
                let when = seconds(g.frame) + t;
                let there = match route.iter().position(|r| r.1 > when) {
                    // still on its route: building at its last place, or walking to the next
                    Some(k) => {
                        let last = if k == 0 {
                            self.enemy_home
                        } else {
                            route[k - 1].0
                        };
                        self.walks_by(c, at, last, c.range_ground, 0.0) || self.walks_by(c, at, route[k].0, c.range_ground, 0.0)
                    }
                    // done with it (or none): free to walk from its last place since
                    None => match route.last() {
                        Some(&(last, done)) => self.walks_by(c, at, last, c.range_ground, when - done),
                        None => self.walks_by(c, at, self.enemy_home, c.range_ground, t),
                    },
                };
                if there {
                    out.push((c.id, com_comes(when - t, t, place.side.com_came)));
                }
            }
        }
        // the unseen: what they make, by `raid_kinds`
        if let Some(u) = self.unseen_made(g, first, &place.side) {
            // their raid's walk from their home over the ground its kinds walk, needed only where the line leaves it the
            // time to be here with one fighter past those we know
            let since = seconds(g.frame) + t - first;
            // along: a bound below every walk, never an answer
            let soonest = since - at.d2(&self.enemy_home) / u.pace;
            if u.count(soonest) > 0.0 {
                let unseen = u.count(since - self.raid_len(at) / u.pace);
                for &(i, w) in &u.mix {
                    if unseen * w > 0.0 {
                        out.push((i, unseen * w));
                    }
                }
            }
        }
        out
    }

    /// Seconds until `raid_by` at `at` holds a fighter of theirs we have not seen: the same count, solved for the time.
    /// A fighter out of sight was made when it was and has walked since, not from their home now: timed by the walk from
    /// their base alone (`raid_home`), the commander's walk to a 43-metal wreck 70 s out read `risk=29` against a 130,974
    /// stake while `raid_by` itself stood their unseen army there; a Shiva never seen, standing in the middle since
    /// 22:40, shot it at 23:56 (sim seed_od9_2 f=41211-43074, the game lost with 26 Zeus and 14 Hammers alive)
    pub(crate) fn unseen_from(&self, g: &Game, at: Vec3, first: f32) -> f32 {
        let (out, pace) = self.unseen_clock(g, first);
        match out.is_finite() {
            true => unseen_at(out, pace, self.raid_len(at)),
            false => f32::INFINITY,
        }
    }

    /// `unseen_from` before the walk, the same for every place: the seconds until the first fighter of theirs we have not
    /// seen sets out from their base (below 0: it has; INFINITY: none can be made), and its pace (`unseen_at`). Read once
    /// for all the places of a walk
    pub(crate) fn unseen_clock(&self, g: &Game, first: f32) -> (f32, f32) {
        self.unseen_made(g, first, &self.raid_side(g)).map_or((f32::INFINITY, 0.0), |u| {
            // the first whole fighter past those known and killed is made when either rate has made the metal past the
            // first (`Unseen::count`)
            let need = (u.known / u.unit_m).floor() * u.unit_m;
            let by_rate = if u.rate > 0.0 { need / u.rate } else { f32::INFINITY };
            let by_blind = if u.blind > 0.0 { u.blind_from + need / u.blind } else { f32::INFINITY };
            (by_rate.min(by_blind).max(-1.0 / FPS) + first - seconds(g.frame), u.pace)
        })
    }

    /// Who of theirs a raid is counted from, the same for every place (`RaidSide`): read once a frame
    fn raid_side(&self, g: &Game) -> std::rc::Rc<RaidSide> {
        if let Some(s) = self.raid_side.get(g.frame as i64, &()) {
            return s;
        }
        let fastest = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| !d.flies)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        let mut s = RaidSide { known: Vec::new(), known_m: 0.0, kinds: self.raid_kinds(), com_known: false, com_came: self.com_came.get() };
        for e in self.world.enemies.values() {
            let Some(d) = self
                .def(e.def)
                .filter(|d| d.mobile && d.is_armed() && (!d.builder || d.commander) && !d.flies)
            else {
                continue;
            };
            s.com_known |= d.commander;
            if d.commander {
                s.com_came |= e.pos.d2(&self.home) < e.pos.d2(&self.enemy_home);
            } else {
                s.known_m += d.cost_m;
            }
            s.known.push((e.def, e.pos, e.uncertainty(&self.defs, g.frame, fastest)));
        }
        self.com_came.set(s.com_came);
        let s = std::rc::Rc::new(s);
        self.raid_side.put((), s.clone());
        s
    }

    /// The raid as a place reads it, for the frame (`RaidPlace`): nothing is walked until a time asked could hold it
    fn raid_place(&self, g: &Game, at: Vec3) -> std::rc::Rc<RaidPlace> {
        let key = (at.x.to_bits(), at.z.to_bits());
        if let Some(p) = self.raid_by_base.get(g.frame as i64, &key) {
            return p;
        }
        let side = self.raid_side(g);
        let walks = side.known.iter().map(|_| std::cell::OnceCell::new()).collect();
        let p = std::rc::Rc::new(RaidPlace { side, walks });
        self.raid_by_base.put(key, p.clone());
        p
    }

    /// Those of theirs we know (kind, where, how far it may have gone since it was seen) that can be at `at` within `t`
    /// seconds. One the line alone keeps away longer is not walked, its answer being no either way: every one of them was
    /// walked to every place the commander might pass, at every frame (18,815 walks a game minute, v1a80 replayed,
    /// 30:00-31:00)
    /// The ground it may have covered since it was seen widens its reach, as `foes_armed` reads it: taken off the reach,
    /// each second out of sight walked it farther away, and the Incisor #3493 lost from sight beside our outpost read
    /// `raid=-0.0` against `arr=6` at (2272,528); a Construction Aircraft was sent there and its frame shot (sim ts_v1a35
    /// f=27485-27535, the unfinished stop at 15:18)
    fn known_by<'a>(&'a self, at: Vec3, place: &'a RaidPlace, t: f32) -> impl Iterator<Item = &'a (i32, Vec3, f32)> + 'a {
        place.side.known.iter().zip(&place.walks).filter_map(move |(k, w)| {
            let d = self.def(k.0)?;
            let reach = d.range_ground + k.2;
            in_time(self.line_own(d, at, k.1, reach), t, w, || self.walk_own(d, at, k.1, reach)).then_some(k)
        })
    }

    /// How much of a known one of theirs counts in a raid at `at` within `t` seconds: a fighter whole, their commander by the
    /// chance it comes (`com_comes`), and whole too where the place is under its gun already
    fn counts_as(&self, g: &Game, at: Vec3, t: f32, side: &RaidSide, &(i, p, _): &(i32, Vec3, f32)) -> f32 {
        match self.def(i) {
            Some(d) if d.commander && p.d2(&at) > d.range_ground => com_comes(seconds(g.frame), t, side.com_came),
            _ => 1.0,
        }
    }

    /// The chance that the raid `them` (`raid_by` at `at` within `t` seconds) is met by one of ours that sweeps `swept` of
    /// ground: `raid_by` says who can be there, this says whether they are. Each is somewhere on the ground it can have
    /// reached by then: one known, round where it was last seen (`unsure`, and its walk since); one never seen, anywhere on
    /// the map. Weighed by metal over the raid, which comes as one group. Priced as all of them there at every place at
    /// once, the commander's risk read 0.63 of its stake on 6,829 trips of 20 memory games where the fighters that came
    /// near would have cost it 0.05 (tools/com_close.py), and it left one Grunt 21 s away to kill five extractors
    /// (`back=5838` of `stake=13975`, sim pr_3 f=6270)
    pub(crate) fn raid_met(&self, g: &Game, at: Vec3, t: f32, them: &[(i32, f32)], swept: f32, sight: f32) -> f32 {
        let (mw, mh) = g.map_size();
        let map = mw * mh;
        let metal = |i: i32, n: f32| self.def(i).map_or(0.0, |d| d.cost_m * n);
        let all: f32 = them.iter().map(|&(i, n)| metal(i, n)).sum();
        if all <= 0.0 {
            return 0.0;
        }
        let (mut known, mut met) = (0.0, 0.0);
        let place = self.raid_place(g, at);
        for k @ &(i, _, unsure) in self.known_by(at, &place, t) {
            let gone = unsure + self.def(i).map_or(0.0, |d| d.speed) * t;
            let m = metal(i, self.counts_as(g, at, t, &place.side, k));
            known += m;
            met += m * chance_met(swept, sight, gone, map);
        }
        (met + (all - known).max(0.0) * chance_met(swept, sight, f32::INFINITY, map)) / all
    }

    /// What of theirs we have not seen is made as, and how fast (`Unseen`): the same for every place. None when no kind of
    /// theirs can be a raid
    fn unseen_made(&self, g: &Game, first: f32, side: &RaidSide) -> Option<Unseen> {
        let kinds = &side.kinds;
        let mix: Vec<(&Def, f32)> = kinds.iter().filter_map(|&(i, w)| self.def(i).map(|d| (d, w))).collect();
        let unit_m: f32 = mix.iter().map(|(d, w)| w * d.cost_m).sum();
        let unit_bt: f32 = mix.iter().map(|(d, w)| w * d.build_time).sum();
        let pace = self.raid_speed(kinds);
        if unit_m <= 0.0 || pace <= 0.0 {
            return None;
        }
        // the lab that makes it soonest: the quickest a commander puts up (our commander's options, as spot_hold reads)
        let lab_bp = self
            .def(self.our_com)
            .map(|c| {
                c.options
                    .iter()
                    .filter_map(|&l| self.def(l))
                    .filter(|l| l.factory)
                    .map(|l| l.build_speed)
                    .fold(0.0, f32::max)
            })
            .unwrap_or(0.0);
        // fighter metal a second: the rate they have shown, the fighter metal seen and killed over the time since their
        // first could be out. Before any is seen that is none beyond the first (the one that can be out, the raid a
        // player guards against blind). Priced at the most their lab and metal can make while none was seen, the
        // forecast put 119-221 metal of raiders at the middle at 1:00-1:30 against 0-26 in truth (rs168 raid_check),
        // every spot read raided and a Construction Bot from the lab was worth less than its cost (rs169 decide:
        // `armck=-0.438` at 1:16, a Pawn made instead); and a lab bound after one was seen read 12 fighters by 2:00
        // against 2 (their lab made constructors too, rs167)
        let shown = side.known_m + self.world.killed_army_m;
        let one = unit_bt / lab_bp.max(f32::EPSILON);
        let rate_m = shown / (seconds(g.frame) - first).max(one);
        // - but what we have not seen is not none: a lab, once its first fighter is out, makes one build of its own
        // choice (a constructor, as ours does) and then fighters as fast as its build power and their income (ours,
        // the horizon's premise) let it. With the rate shown alone, one Rascal stood for their whole raid until a
        // unit was seen, `+120:1.0/26` at 1:25 while the army read `enemy=389`; one Pawn beat that, every second
        // fighter read `raid=55-120`, and the lab made three Construction Bots before an Incisor took the middle at
        // 2:05 (rs263 f=2550). BARb's true army 43-146 at 2:00 and 120-386 at 3:00 (rs259-rs263 `[HARNESS] stats`);
        // the full rate from `first` read 119-221 by 1:30 against 0-26 (rs168), which the one build of its own sets.
        // The lab keeps taking turns: a build of its own choice, then a fighter, its time and metal shared between the
        // two; the whole of it read 243 by 2:00 and 446 by 3:00 against BARb's 120 and 240 (rs263 decide f=1800, the
        // truth 2 metal a second of fighters on 7.2 income)
        let turns = 2.0;
        let blind_rate = (unit_m / one.max(f32::EPSILON)).min(g.income(g.res_m)) / turns;
        Some(Unseen {
            mix: mix.iter().map(|(d, w)| (d.id, *w)).collect(),
            unit_m,
            pace,
            rate: rate_m,
            blind: blind_rate,
            blind_from: one,
            known: shown,
        })
    }

    /// The first raid that can stand at `at`, as every reader of a spot's risk sees it (an extractor job, its builder, a
    /// tower, the lab's constructor): when it can first be there - their raider's walk from their base once a fighter of
    /// theirs can be out (`ready`, `raider` from spot_hold), or sooner where a unit of theirs already stands near - and
    /// the raid_by force standing there then, with its health. One picture for all: the lab valued constructors against
    /// the units seen on our side (`raid_mix`) while the builders it made picked spots against raid_by, so the lab and
    /// its builders read different raids at the same spot (rs168).
    pub fn raid_first(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
    ) -> (Vec<(i32, f32)>, f32, f32) {
        let arrive = self.come_first(g, at, ready, raider);
        self.raid_then(g, at, arrive)
    }

    /// Their largest lead at any building of ours, standing or a frame: where their army goes first. Once a slow pass
    /// (`memo_period`). Each building reads when they and we can first be there (`foe_reach`, `ours_in`: one search a
    /// side for all the buildings). Walked fighter by fighter and once a frame, it was 2.9 of the 13 million walks of a
    /// 31-minute game (v1a80 replayed, 2026-12-22)
    pub(crate) fn front_lead(&self, g: &Game, ready: f32, raider: f32) -> f32 {
        let (f, v) = self.front_cache.get();
        let now = self.memo_period();
        if f == now {
            return v;
        }
        let _t = crate::brain::econ::TimeOnDrop::new(self, "raid.front");
        let v = self
            .world
            .own
            .values()
            .filter(|o| self.def(o.def).is_some_and(|d| !d.mobile))
            .fold(f32::NEG_INFINITY, |best, o| {
                // when we can be there first: where even the line leaves them no greater lead than the best found, they are
                // not asked about. Asked in full at every building, the front was 54,132 questions of one game minute
                // (v1a80 replayed, 30:00-31:00)
                let ours = self.ours_in(o.pos);
                if ours - self.come_line(g, o.pos, ready, raider) <= best {
                    return best;
                }
                let come = self.come_first(g, o.pos, ready, raider);
                // a place they never reach leads nothing
                if come.is_finite() { best.max(ours - come) } else { best }
            });
        self.front_cache.set((now, v));
        v
    }

    /// The raid at a site we weigh (raid_first), aimed as a player aims one: their army is one force and goes first to
    /// the building of ours where it has the most time before our fighters answer. A site with less lead than that is
    /// behind our front: the raid meets the front first, and our fighters meet the raid there. Counted at every site at
    /// once, their whole army stood at each: the corner extractor (600,872) read `raid=17.4 held=0.00` at 5:40 with all 15
    /// Cortex units 5,000+ away, and 61 of 62 buildings priced under 0.25 stood through their horizon (sim self75,
    /// hold_check); the same in self74 (45 of 46). Vritrasura (#145 thread): a site past the front is the one the front
    /// can't back, whatever it is worth.
    /// Behind the front the raid is what has come there: their raiders that hit ours on our side and live
    /// (`Brain::raiders_hit`), for every reader at once (the extractor and its tower pair, the tower sites, the builder's
    /// risk). With none forecast there, v1a32's Grunt #19409 hit 9 of ours 6:30-8:29 while every site by our start read
    /// `bare=0 held=1.000` and the extractors `pair=` twice all game
    pub(crate) fn raid_aimed(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
        r: impl FnOnce() -> (Vec<(i32, f32)>, f32, f32),
    ) -> (Vec<(i32, f32)>, f32, f32) {
        self.raid_aimed_lead(g, at, ready, raider, r).1
    }

    /// `raid_aimed` with their lead at the site and whether the front is there (the forecast comes to it): a site kept
    /// as behind the front holds until the front's lead falls to its own (the retain in `job_tower`)
    pub(crate) fn raid_aimed_lead(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
        r: impl FnOnce() -> (Vec<(i32, f32)>, f32, f32),
    ) -> ((f32, bool), (Vec<(i32, f32)>, f32, f32)) {
        // the forecast (`r`) is worked out only where it comes: worked out first, it was thrown away at every place
        // behind the front, all but one or two of those a builder or a tower weighs
        let arrive = self.come_first(g, at, ready, raider);
        let lead = self.ours_in(at) - arrive;
        if lead >= self.front_lead(g, ready, raider) {
            ((lead, true), r())
        } else {
            let hit = self.behind_raid();
            let hp = hit.iter().filter_map(|&(i, k)| self.def(i).map(|d| k * d.health)).sum();
            ((lead, false), (hit, hp, arrive))
        }
    }

    /// Their armed units in our sight or on our radar that can fire on `at` within `t` seconds, by kind
    pub(crate) fn raiders_by(&self, at: Vec3, t: f32) -> Vec<(i32, f32)> {
        let mut out: Vec<(i32, f32)> = Vec::new();
        for e in self.world.enemies.values().filter(|e| e.los || e.radar) {
            let Some(d) = self.def(e.def).filter(|d| d.mobile && d.is_armed() && d.range_ground > 0.0) else { continue };
            // along: the straight way, the soonest it can be there
            if e.pos.d2(&at) <= d.range_ground + d.speed * t {
                match out.iter_mut().find(|x| x.0 == e.def) {
                    Some(x) => x.1 += 1.0,
                    None => out.push((e.def, 1.0)),
                }
            }
        }
        out
    }

    /// A raid by kind, for the log: how many of each
    pub(crate) fn kinds_said(&self, raid: &[(i32, f32)]) -> String {
        raid.iter().map(|&(k, n)| format!("{n:.1}x{}", self.def(k).map_or("-", |d| d.name.as_str()))).collect::<Vec<_>>().join("+")
    }

    /// The raid behind our front: their raiders that hit ours on our side and live, by kind (`raiders_hit`), as large as they come: one pack
    /// of them (`packs`), the same at every place behind it. All of them at once stood at every place before: v1a272 at 17:14 weighed the
    /// extractor (1056,5712) against 8 raiders, where four Sentries were too dear, and three Grunts razed it. Of 403 extractors lost to
    /// 20:00 in v1a266-272, half fell to packs of 4 or fewer, a quarter to one
    pub(crate) fn behind_raid(&self) -> Vec<(i32, f32)> {
        let here: Vec<(i32, Vec3, f32)> = self
            .raiders_hit
            .live
            .iter()
            .filter_map(|(id, &(k, _))| self.world.enemies.get(id).map(|e| (k, e.pos, self.def(k).map_or(0.0, |d| d.range_ground))))
            .collect();
        let part = 1.0 / packs(&here.iter().map(|x| (x.1, x.2)).collect::<Vec<_>>()).max(1) as f32;
        let mut hit: Vec<(i32, f32)> = Vec::new();
        for (k, ..) in here {
            match hit.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 += part,
                None => hit.push((k, part)),
            }
        }
        hit
    }

    /// One building of ours came, went (`gone`) or got its raid road read (`raid_paths`): its way is taken out of every
    /// list kept and put in again as it is now, in `raid_way_cache` (by the raid's reach) and in `behind_cache` (by site),
    /// and the tower sites whose list changed are let go, to be weighed again. The other buildings' ways stand: a
    /// way is a fact of one building's place and road. Let go whole at each building, every list was worked out again
    /// from every building at the next site weighed (sims gz_1, gz_2 at 10:00-11:00: `tower.behind` 3,453-3,641 calls a
    /// game minute, over its limit; sim dbgt_0 11:00-13:00: 389-853 sites a minute let go for a building)
    pub(crate) fn patch_behind(&self, id: i32, gone: bool) {
        let paths = self.raid_path_cache.borrow();
        let path = paths.1.get(&id).filter(|w| !w.is_empty()).map(|w| w.as_slice());
        let own = (!gone)
            .then(|| self.world.own.get(&id))
            .flatten()
            .and_then(|q| self.def(q.def).filter(|d| !d.mobile).map(|d| (q.pos, d.is_mex())));
        let way = |r: f32| own.map(|(pos, mex)| self.raid_way_one(id, pos, mex, r, path));
        // each reach's list: this building's way replaced, one raider stand worked out per reach kept
        let mut by_reach: Vec<(u32, Option<RaidWay>)> = Vec::new();
        for r in self.raid_way_cache.keys() {
            let Some(mut list) = self.raid_way_cache.peek_quiet(&r) else { continue };
            let w = way(f32::from_bits(r));
            let v = std::rc::Rc::make_mut(&mut list);
            v.retain(|x| x.id != id);
            v.extend(w.clone());
            self.raid_way_cache.put(r, list);
            by_reach.push((r, w));
        }
        // each site's list: the building's entry taken out, and put in where its way now comes within the reach kept
        let mut changed: Vec<(u32, u32, u32)> = Vec::new();
        for k in self.behind_cache.keys() {
            let Some(c) = self.behind_cache.peek_quiet(&k) else { continue };
            let w = match by_reach.iter().find(|x| x.0 == k.2) {
                Some(x) => x.1.clone(),
                None => way(f32::from_bits(k.2)),
            };
            let at = Vec3::new(f32::from_bits(k.0), 0.0, f32::from_bits(k.1));
            let entry = w.and_then(|w| w.near(at, c.0).map(|near| (w.id, w.spot, near)));
            let had = c.1.iter().any(|x| x.0 == id);
            if !had && entry.is_none() {
                continue;
            }
            let mut list: Vec<(i32, f32, f32)> = c.1.iter().filter(|x| x.0 != id).copied().collect();
            list.extend(entry);
            self.behind_cache.put(k, std::rc::Rc::new((c.0, list)));
            changed.push(k);
        }
        // the sites whose list changed are weighed again whole, their raid with them: the raid's own inputs (`raid_first`,
        // `front_lead`) read what stands of ours. Keeping the raid and weighing only what stood behind (sims gz_0-7) is
        // not settled: it was set against gy_0-3 before BARb played alike each run (`BARb_det`, `--barb-seed`), and gy
        // itself replayed then went from ahead on all 4 seeds to behind on 3 (gyr_0-3)
        let keep = |k: &(i32, u32, u32), s: &mut std::rc::Rc<crate::brain::TowerSite>| {
            !s.ids.1.iter().any(|x| x.0 == id) && !changed.contains(&(k.1, k.2, s.r_raid.to_bits()))
        };
        self.tower_site.borrow_mut().retain(keep);
        self.tower_site_was.borrow_mut().1.retain(keep);
    }

    /// `raid_first` kept by its inputs (the site, `ready`, `raider`) in `raid_first_cache`: the same site asked again for
    /// the same raid is answered from the memo (a miss counted in `memo.raid_miss`)
    pub fn raid_first_memo(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
    ) -> (Vec<(i32, f32)>, f32, f32) {
        let key = (
            at.x.to_bits(),
            at.z.to_bits(),
            ready.to_bits(),
            raider.to_bits(),
        );
        self.memo(
            &self.raid_first_cache,
            key,
            "memo.raid_miss",
            (Vec::new(), 0.0, 0.0),
            || self.raid_first(g, at, ready, raider)
        )
    }

    /// How a raid reaching `r_raid` comes to one building of ours at `pos` (`mex`: an extractor, with its spot's metal),
    /// along its raid `path` where it has one: where it stands to fire, the stretch walked up to there, the box of both
    pub(crate) fn raid_way_one(&self, id: i32, pos: Vec3, mex: bool, r_raid: f32, path: Option<&[Vec3]>) -> RaidWay {
        let stand = self.raider_stand(pos, r_raid, path);
        let mut walk: Vec<Vec3> = path.map_or(Vec::new(), |p| p.iter().take_while(|x| x.d2(&pos) > r_raid).copied().collect());
        // its last step ends where it stands to fire
        walk.push(stand);
        let (mut lo, mut hi) = ((stand.x, stand.z), (stand.x, stand.z));
        for x in &walk {
            lo = (lo.0.min(x.x), lo.1.min(x.z));
            hi = (hi.0.max(x.x), hi.1.max(x.z));
        }
        let spot = if mex {
            self.spots.iter().map(|s| (s.pos.d2(&pos), s.metal)).min_by(|x, y| x.0.total_cmp(&y.0)).map_or(0.0, |x| x.1)
        } else {
            0.0
        };
        RaidWay { id, spot, stand, walk, lo, hi }
    }

    /// How a raid reaching `r_raid` comes to each of our buildings, along its raid path (`raid_paths`) where it has one:
    /// the same for every tower site, worked out once per reach until a building goes up or comes down (rs265 decide
    /// 20:00: `tower.behind_miss=1054/25710` ms, every own building's stand worked out again at each site)
    pub fn raid_ways(
        &self,
        r_raid: f32,
        path_of: &crate::det::HashMap<i32, &Vec<Vec3>>,
    ) -> std::rc::Rc<Vec<RaidWay>> {
        if let Some(w) = self.raid_way_cache.peek(&r_raid.to_bits()) {
            return w;
        }
        let ways: Vec<RaidWay> = self
            .world
            .own
            .values()
            .filter_map(|q| self.def(q.def).filter(|qd| !qd.mobile).map(|qd| (q, qd)))
            .map(|(q, qd)| self.raid_way_one(q.id, q.pos, qd.is_mex(), r_raid, path_of.get(&q.id).map(|p| p.as_slice())))
            .collect();
        let ways = std::rc::Rc::new(ways);
        self.raid_way_cache
            .put(r_raid.to_bits(), ways.clone());
        ways
    }

    /// The raid_by force standing at `at` at `t` seconds from now, with its health
    pub fn raid_then(&self, g: &Game, at: Vec3, t: f32) -> (Vec<(i32, f32)>, f32, f32) {
        let raid = self.raid_by(g, at, t, self.their_first());
        let en = raid
            .iter()
            .filter_map(|&(i, k)| self.def(i).map(|d| k * d.health))
            .sum();
        (raid, en, t)
    }

    /// The way their raider walks from their base to each finished unarmed building of ours, by building id: the ground it
    /// must cross to reach it. Every way leaves from one place, so one field over our own ground from their base
    /// (`start::walk_way_back`) holds them all and each is read off it: no engine question. Asked of the engine, one
    /// walk a building and one a slot (`WALK_FRAMES`), they never caught up: 1-11 of 40-135 ways known all game, the
    /// towers sited almost blind to where raids come from, and every tower weighed went through the missing ones again
    /// (sims wm2, wm4, wm7, wn1: `raid_paths.miss` 9,411-17,797 a minute at 13:00-18:00; `[ANV-RPATH] kept=` 1-11)
    pub fn raid_paths(&self, g: &Game) -> Vec<(i32, Vec<Vec3>)> {
        // the ground kind whose walks the raid paths are: the one already walked while it is still in the raid (a branch kept
        // until what it rests on goes), else the one carrying the most of the
        // raid's metal (the towers are there to stop its force). Taken as the first in the list (their oldest live raider,
        // by id), the kind changed 21 times in vs100 and each of 10 kinds first met walked every building's path across
        // the map in one frame: 37 -> 30 -> 24 -> 6 in 27:15-28:12, 47 and 37 walks, 80 ms. The most metal alone changed 36
        // times; kept while in the raid, once (vs100 replayed: type 16, in the raid all game). The cost: the paths are one
        // ground kind's while the raid holds up to 12 (vs100 28:58), close on flat ground, apart where slopes part them
        let mut by_pt: Vec<(i32, f32)> = Vec::new();
        for (d, k) in self.raid_by(g, self.home, self.horizon(g), self.their_first()) {
            let Some(d) = self.def(d).filter(|d| d.path_type >= 0) else { continue };
            match by_pt.iter_mut().find(|x| x.0 == d.path_type) {
                Some(x) => x.1 += k * d.cost_m,
                None => by_pt.push((d.path_type, k * d.cost_m)),
            }
        }
        let raider = {
            let last = self.raid_path_cache.borrow().0.map(|k| k.0);
            by_pt
                .iter()
                .find(|x| Some(x.0) == last)
                .or_else(|| by_pt.iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))))
                .map(|x| x.0)
        };
        let Some(pt) = raider else { return Vec::new() };
        // their base by its square of the ground, as the field from it is kept (`start::walk_field`)
        let sq = |v: f32| (v / crate::brain::ground::SQ) as i32;
        let key = (pt, sq(self.enemy_home.x), sq(self.enemy_home.z));
        let mut c = self.raid_path_cache.borrow_mut();
        let was = c.0;
        if was != Some(key) {
            // their base moved, or the raid is of another ground kind: every way is another
            c.0 = Some(key);
            c.1.clear();
            self.behind_cache.clear();
            self.tower_site.borrow_mut().clear();
            self.tower_site_was.borrow_mut().1.clear();
        }
        // what stands now and has no way read: a building finished since, or all of them after a move. A way is a fact of
        // the ground between two places; a building put up turns it by at most its own sides (`Ground::change`), so none
        // is read again for one
        let goals: Vec<(i32, Vec3)> = self
            .world
            .own
            .values()
            .filter(|o| o.done && self.def(o.def).is_some_and(|d| !d.mobile && !d.is_armed()))
            .map(|o| (o.id, o.pos))
            .collect();
        let new: Vec<(i32, Vec3)> = goals.iter().filter(|o| !c.1.contains_key(&o.0)).copied().collect();
        let mut read: Vec<i32> = Vec::new();
        // the field is the one work here, a look the pick counts (`may_miss`); past its share the ways are read next frame
        if !new.is_empty() && (crate::brain::start::walk_kept(self, pt, self.enemy_home) || self.may_miss(crate::brain::FIELD)) {
            let _t = TimeOnDrop::new(self, "raid_paths.miss");
            for &(id, at) in &new {
                // (none: no ground of the raider's kind joins the two, kept as none)
                let way = crate::brain::start::walk_way_back(self, g, pt, self.enemy_home, at, 0.0).unwrap_or_default();
                c.1.insert(id, way);
                read.push(id);
            }
            g.log(&format!(
                "[ANV-RPATH] f={} pt={pt} base={:.0},{:.0} read={} kept={} empty={}{}",
                g.frame,
                self.enemy_home.x,
                self.enemy_home.z,
                new.len(),
                c.1.len(),
                c.1.values().filter(|w| w.is_empty()).count(),
                if was == Some(key) { "" } else { " moved" }
            ));
        }
        let out = goals.iter().filter_map(|(id, _)| c.1.get(id).filter(|w| !w.is_empty()).map(|w| (*id, w.clone()))).collect();
        drop(c);
        // each road read puts its building's way in, where it passes, in what was drawn without it
        for id in read {
            self.patch_behind(id, false);
        }
        out
    }

    /// Their `them` against our mix: the strength a spot's hold sets ours against, once a frame per raid (`en_cache`)
    pub(crate) fn raid_strength(&self, them: &[(i32, f32)]) -> f32 {
        let mix = self.our_mix();
        let bits = |v: &[(i32, f32)]| v.iter().map(|&(d, w)| (d, w.to_bits())).collect::<Vec<_>>();
        let key = (
            bits(them),
            bits(&mix),
            self.defs.e_inc.to_bits(),
            self.defs.e_sto_theirs.to_bits(),
            self.spacing_gen,
        );
        if let Some(v) = self.en_cache.get(self.stamp_of(crate::brain::memo::Forget::Frame), &key) {
            return v;
        }
        let v = self.force_of(them, &mix).strength();
        self.en_cache.put(key, v);
        v
    }

    /// The seconds between a raid on `at` coming into our sight or radar and its first shot: the radius around `at` that
    /// we surely see (each eye's radius less its distance; `own` the building's own sight once it stands), less the
    /// raid's reach, at its fastest raider's speed. A player answers a raid from the moment it shows; counted only from
    /// its first shot, every place away from the army read as lost (sim self70 4:00: the Construction Turret by our lab
    /// `place=0.00` with no raid within 950 of it until 8:00; self71: 13 extractors before 10:00 priced 0.04, 3
    /// buildings lost all game)
    pub fn warning(&self, at: Vec3, own: f32, them: &[(i32, f32)]) -> f32 {
        let cover = self
            .own_lists()
            .eyes
            .iter()
            .map(|&(p, r)| r - p.d2(&at))
            .fold(own, f32::max);
        let fast = them
            .iter()
            .filter_map(|&(i, _)| self.def(i))
            .filter(|d| d.range_ground > 0.0)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        if fast <= 0.0 {
            return 0.0;
        }
        (cover - self.raid_reach(them)).max(0.0) / fast
    }
}
