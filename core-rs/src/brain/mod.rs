//! The brain: every decision a player makes, made from the live game. One valuation runs through all of it - metal
//! equivalent over the horizon `H` (how long what we own keeps paying before the enemy can take it), per second of the
//! actor's time - so a builder's extractor, a solar, a lab and a lab's constructor or raider are compared on one scale.
pub mod army;
pub mod bomb;
pub mod budget;
pub mod command;
pub mod econ;
pub mod escort;
pub mod mend;
pub mod est;
pub mod eyes;
pub mod ground;
pub mod jobs;
pub mod line;
pub mod memo;
pub mod remarks;
pub mod sim;
pub mod site;
pub mod start;
pub mod team;

/// values computed once per frame: the frame they were computed in and the values by key
/// a path query: (move type, from x, from z, to x, to z, goal radius)
pub type PathKey = (i32, i32, i32, i32, i32, i32);
/// Milliseconds and calls.
pub type Timed = (f64, u32);
/// A build-site query: def, anchor x and z, radius, facing.
pub type SiteKey = (i32, i32, i32, i32);
/// what the ground a site is tested against was worked out from (`site::ground_key`)
pub type GroundKey = ((u64, u64, i32), u64, i32, bool);
/// `spot_held`'s inputs as bits: the spot, the extractor, the raid, its hp, the share held without it, the tower by it
pub type HeldKey = (u32, u32, i32, Vec<(i32, u32)>, u32);
/// a spot's hold before the tower we would put beside it (`spot_held_parts`): what of ours gets there in time, their
/// strength, and what of theirs comes or stands there
#[derive(Debug, Clone)]
pub struct HeldParts {
    pub have: army::Force,
    pub en: f32,
    pub them: std::rc::Rc<[(i32, f32)]>,
    /// a frame's own race: the raid's damage to it a second, and the raid's health; None for a standing building
    pub race: Option<(FrameMeet, f32, f32)>,
}
/// the fight at a spot against a raid, whatever stands or goes up there (`Brain::spot_fight`)
pub struct SpotFight {
    /// the raid and what of theirs stands there
    pub them: std::rc::Rc<[(i32, f32)]>,
    /// their health together, and their strength
    pub hp: f32,
    pub en: f32,
    /// our towers that reach where the raid stands to fire on the spot
    pub towers: army::Force,
    /// the widest circle of sight or radar round the spot and the raid's longest reach (where it stands to fire,
    /// `raider_stand`)
    pub cover: f32,
    pub reach: f32,
    /// each moving kind of the raid: its reach, its speed and its share of the raid (`notice`)
    pub kinds: Vec<(f32, f32, f32)>,
    /// our ground fighters that hold the spot, by the seconds until each is in its reach of it
    pub walk: Vec<(f32, i32)>,
    /// the first so many of them as one group, for the counts asked so far
    pub group: std::cell::RefCell<Vec<(usize, army::Force)>>,
}
/// how a frame meets the raid: its health when the raid fires on it and what it gains a second while built, the seconds
/// from now until both are there, and how long the raid has been there by then (our fighters fight it meanwhile)
#[derive(Debug, Clone, Copy)]
pub struct FrameMeet {
    pub h0: f32,
    pub grow: f32,
    pub meet: f32,
    pub lead: f32,
    /// the seconds of building left when both are there
    pub fin: f32,
}

impl SpotFight {
    /// The seconds between the raid showing in a circle of sight or radar `cover` round the spot and its first shot there:
    /// each kind it can be walks from that edge to its own reach at its own speed, the kinds weighed by their share.
    /// Taken as the longest reach of any kind at the fastest kind's speed, a raider that fires from 710 at 153 a second
    /// (a Shellshocker's reach on a Rover's legs), a radar's warning came to 7 s against a 27 s walk of our nearest
    /// fighter, `warns=0` at every building, and the radar priced at 345-717 beside an extractor's 1,901-10,676 was put
    /// up at 4:18-5:50 in all five games (sims jn0-jn4, the noradar stop at 3:36; same-map winners 2:45-3:34)
    pub fn notice(&self, cover: f32) -> f32 {
        let all: f32 = self.kinds.iter().map(|k| k.2).sum();
        if all <= 0.0 {
            return 0.0;
        }
        self.kinds.iter().map(|&(r, s, n)| n * (cover - r).max(0.0) / s).sum::<f32>() / all
    }
}

impl FrameMeet {
    /// The frame of a building of `health` the builder starts in `walk` seconds and builds in `tb`, met by a raid that is
    /// there in `reach` seconds
    pub fn new(health: f32, walk: f32, tb: f32, reach: f32) -> FrameMeet {
        let tb = tb.max(f32::EPSILON);
        let done = ((reach - walk) / tb).clamp(0.0, 1.0);
        FrameMeet { h0: health * done, grow: health / tb, meet: reach.max(walk), lead: (walk - reach).max(0.0), fin: tb * (1.0 - done) }
    }

    /// The chance the frame stands under a raid that does `dps` to it and that our fighters there, winning `won` of the fight, would
    /// have killed after `kill` seconds (none there: never): the better of its two ways through.
    /// - The raid dies first. It lives `kill` seconds less what it has already taken by the time the frame is there, its fire
    ///   falling to nothing over that time (half of the whole, as it dies evenly), against the frame's health and what the builder
    ///   adds meanwhile. The fight won is not the frame kept: priced by the fight alone, an extractor begun with an enemy already in
    ///   range of it read 0.81-0.84 and 1 of 93 was finished (none near: 1,938 begun, 93% finished; sims wd, we, wf, wg, wh)
    /// - It is done before the raid has shot it down, whoever wins. With none of ours there it read as lost for certain, whatever came:
    ///   a Vehicle Plant of 3,000 health three quarters built was dropped for a Rover and a Tick (v1a232 T1 5:03, no lab until
    ///   9:15), the side's one Advanced Vehicle Plant at 31% for a bomber with 11 health left (v1a233 T2 6:15)
    pub fn kept(&self, dps: f32, kill: f32, won: f32) -> f32 {
        let killed = if kill.is_finite() {
            let left = (kill - self.lead).max(0.0);
            won * if left <= 0.0 { 1.0 } else { army::share(self.h0 + self.grow * left, dps * left / 2.0) }
        } else {
            0.0
        };
        let done = if self.fin <= 0.0 { 1.0 } else { army::share(self.h0 + self.grow * self.fin, dps * self.fin) };
        killed.max(done)
    }
}

impl HeldParts {
    /// the share held, with tower `guard` of ours beside the spot: it stands there, so whatever reaches the spot is in its
    /// reach. The spot is kept at our share of the fight over it: what of ours gets there before the raid has killed it
    /// against the raid. Their whole army coming is a threat to every building alike (a solar, a tower, the lab), and it
    /// is the army's fight; capping the extractor alone by it made every spot, the ones at home too, worth less than a
    /// solar while our army was behind (rs069: extractors stuck at 6 from 7:00, near spots at v=-290, builders on solars
    /// and Dragon's Claws, metal stalled 3:00-12:00)
    pub fn with(&self, b: &Brain, guard: Option<&crate::defs::Def>) -> f32 {
        let mut have = self.have;
        if let Some(t) = guard {
            have = army::Force { dps: have.dps + b.dps_vs(t, &self.them), hp: have.hp + t.health };
        }
        let won = army::share(have.strength(), self.en);
        // a frame has its own race with the raid (`FrameMeet::kept`)
        self.race.map_or(won, |(f, dps, hp)| f.kept(dps, if have.dps > 0.0 { hp / have.dps } else { f32::INFINITY }, won))
    }
}
#[cfg(test)]
mod frame_meet_tests {
    use super::FrameMeet;

    /// v1a232 T1, 5:03: a Vehicle Plant (3,000 health, 66 s) three quarters built, a Rover and a Tick there (40 damage a second),
    /// none of ours: it is done first. The opposites: an extractor (275 health, 22 s) under a Grunt (60) and a plant just begun under
    /// ten of them are shot down; with fighters there that win at once the extractor stands
    #[test]
    fn a_frame_done_before_it_is_shot_down_stands() {
        let none = f32::INFINITY;
        assert!(FrameMeet::new(3000.0, -49.5, 66.0, 0.0).kept(40.0, none, 0.0) > 0.9);
        assert!(FrameMeet::new(275.0, 0.0, 22.0, 0.0).kept(60.0, none, 0.0) < 0.1);
        assert!(FrameMeet::new(3000.0, 0.0, 66.0, 0.0).kept(600.0, none, 0.0) < 0.01);
        assert!(FrameMeet::new(275.0, 0.0, 22.0, 0.0).kept(60.0, 0.0, 0.9) > 0.85);
    }
}

/// a spot's win-back inputs as bits: the spot, when their first raider is ready, its speed, the share held
pub type BackKey = (u32, u32, u32, u32, u32);
/// what a spot holds for an extractor of one kind put up by a builder of one kind this update, whoever the builder is
/// (`Brain::mex_facts`): everything of the extractor pick but the builder's own walk and what depends on it
pub struct MexFacts {
    pub towered: bool,
    pub guarded: bool,
    pub raid: Vec<(i32, f32)>,
    pub raid_hp: f32,
    pub arrive: f32,
    pub held: f32,
    pub back: f32,
    pub won: f32,
    pub life: Option<f32>,
    pub own: f32,
    pub reach: f32,
    /// each tower the builder can put beside it; the share held with it is asked by the pick only for a tower that can
    /// beat the best pair so far (`job_mex`)
    pub towers: Vec<i32>,
}
/// a raid against our mix, with the prices its dps reads (`Defs::dps_n`: their energy income and store, the spacing)
pub type EnKey = (Vec<(i32, u32)>, Vec<(i32, u32)>, u32, u32, u32);
/// the hold of a piece of the map (`ground::area_of`) against their raid: held, back, won, and that raid with its hit
/// points, for the frame it would meet (`frame_deal`)
pub type SpotHold = (f32, f32, f32, std::rc::Rc<Vec<(i32, f32)>>, f32);

use crate::det::HashMap;
use std::collections::{BTreeMap, BTreeSet};

use crate::defs::{Def, Defs};
use crate::game::{Game, Hear, Vec3};
use crate::setup::Setup;
use crate::world::{Branch, Job, World};

/// The engine's unit slow-update period (UNIT_SLOWUPDATE_RATE, frames): orders given faster than this act no sooner.
pub const SLOW: i32 = 15;
/// The branches of the pass a piece of news is for (`Brain::event_news`, `cause`): the world read, the economy (builders
/// and labs), the fight (safety, the D-gun) and the army round
pub const NEWS_WORLD: usize = 0;
pub const NEWS_ECON: usize = 1;
pub const NEWS_FIGHT: usize = 2;
pub const NEWS_ARMY: usize = 3;
pub static PARTS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];
/// What the world read found of the fight, for `micro` to decide from (`Brain::fight_read`)
struct FightRead {
    /// the value a second each resurrector of theirs in sight can raise at the best wreck it reaches
    raise: BTreeMap<i32, f32>,
    /// the fighters no enemy could close on since the last look (`Brain::quiet`)
    quiet: BTreeSet<i32>,
    /// each unarmed worker of theirs on our side: the wrecks in its reach (`Brain::at_work`)
    at_work: BTreeMap<i32, Vec<(f32, f32)>>,
}
/// What the world read found of the orders watched, in the lists' order (`Brain::read_orders`)
struct OrderReads {
    /// per watched order: its building stands at the site; the unit's queue holds the build (None: not read, not due),
    /// and holds it at its very site
    watch: Vec<(bool, Option<(bool, bool)>)>,
    /// per watched order: the short walk sent behind its resend has landed (`witness_at`)
    seen: Vec<bool>,
}
/// What becomes of a build order not yet seen in its unit's queue (`order_fate`)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Fate {
    /// still under way: the builder keeps its job
    Wait,
    /// it landed and was not taken, or nothing sent after it can tell: sent once more
    Resend,
    /// landed twice and not taken: the game refuses it
    Refused,
}
/// Whether a build order not held is under way or refused. Told by proof, never by a clock: the server takes our orders
/// one by one in the order sent (the owner's DSD game of 2026-12-22: 1,097 sends paired with their arrivals, none out of
/// order between any two units), so an order landed proves every one sent before it landed too. Written off at twice the
/// slowest arrival, 499 orders of that game were called refused and 497 of them were still on their way: the owner's
/// game ran up to 6 minutes behind the server
/// `sent`, `resent` (0: not yet): its frames; `heard`: the send frame of the latest order seen landed; `witness`: the walk
/// sent behind the resend has landed; `alone`: past the slowest arrival, with no order of ours after it that could tell
pub(crate) fn order_fate(sent: i32, resent: i32, heard: i32, witness: bool, alone: bool) -> Fate {
    if resent > 0 {
        // the resend itself landed, and the order is not there
        if heard > resent || witness { Fate::Refused } else { Fate::Wait }
    } else if heard > sent || alone {
        Fate::Resend
    } else {
        Fate::Wait
    }
}
/// The frame sent of the order a builder's queue shows, a build of `def` at `site`: the earliest it can be. Of its `sends`
/// (oldest first) the last one landed by `heard` may still stand in the queue, and any after it may have come; the same
/// building at the same place sent twice is taken for the first, as the second may be on its way yet
pub(crate) fn first_sent(sends: &[(i32, i32, Vec3)], heard: i32, def: i32, site: Vec3) -> Option<i32> {
    let from = sends.iter().rposition(|s| s.0 <= heard).unwrap_or(0);
    sends[from..].iter().find(|s| s.1 == def && s.2.d2(&site) < 1.0).map(|s| s.0)
}
/// Whether a building of half-size `half` at `at` stands on the place refused, `reach` about `site` (its footprint, or an
/// extractor's whole spot, which the game's rule reads)
pub(crate) fn place_changed(site: Vec3, reach: f32, at: Vec3, half: f32) -> bool {
    site.d2(&at) < reach + half
}
/// Whether the building is barred at that place (`Brain::refused`), whoever asks
pub(crate) fn place_refused(refused: &[(i32, Vec3, f32)], def: i32, pos: &Vec3) -> bool {
    refused.iter().any(|r| r.0 == def && r.1.d2(pos) < f32::EPSILON)
}
/// Where a builder at `from` is told to walk behind the resend of a build at `site` it reaches from `reach`: the point it
/// would build from; in reach already, its own `body` further from the site. The build taken, the walk waits behind it;
/// the build refused, the walk is what the queue holds, and it tells that both landed. Without it the only builder's
/// refused order has nothing sent after it to tell (rs093: the commander's Wind Turbine, its queue empty 1:33-2:55)
pub(crate) fn witness_at(from: Vec3, site: Vec3, reach: f32, body: f32) -> Vec3 {
    let d = from.d2(&site);
    let to = if d > reach + body { reach } else { d + body };
    let k = if d > f32::EPSILON { to / d } else { 0.0 };
    if k > 0.0 {
        Vec3::new(site.x + (from.x - site.x) * k, from.y, site.z + (from.z - site.z) * k)
    } else {
        Vec3::new(site.x + to, from.y, site.z)
    }
}
pub static PROF: [std::sync::atomic::AtomicU64; 12] = [const { std::sync::atomic::AtomicU64::new(0) }; 12];
pub(crate) struct ProfOnDrop(pub usize, pub std::time::Instant);
impl Drop for ProfOnDrop { fn drop(&mut self) { prof(self.0, self.1) } }
/// Adds the microseconds since `t` to profile slot `i` (`PROF`)
pub(crate) fn prof(i: usize, t: std::time::Instant) { PROF[i].fetch_add(t.elapsed().as_micros() as u64, std::sync::atomic::Ordering::Relaxed); }
/// What a builder's pick reads that can change while it waits: the wrecks (`wreck_gen`), our base (`base_gen`), the foes
/// known (`World::enemy_gen`), the sites other builders claim, and the economy's class (a store full or running empty)
pub type PickKey = (u64, u64, u64, u64, (u8, u8));
pub const FPS: f32 = 30.0;
pub use budget::{ARMY_MS, BUILD, FIELD, FRAME_MS, KINDS, LOOK, LOOK_MS, PLAN, REDONE, SITE, SPOT, WALK};

#[derive(Debug, Clone)]
pub struct Spot {
    pub pos: Vec3,
    /// metal/s an extractor of extraction 1 makes here
    pub metal: f32,
    /// last frame one of our units had it in sight
    pub looked: i32,
    /// its metal on the map's layer (`metal::Layer::patch`): `pos` is the patch's middle and an extractor stands where it
    /// still takes every square (`Brain::mex_place`); None when the engine gives no layer (tapes before 2026-12-07)
    pub patch: Option<std::rc::Rc<crate::metal::Patch>>,
}

/// Counters the per-minute check line reports.
#[derive(Default, Debug)]
pub struct Counters {
    pub created: i32,
    pub pulled_back: i32,
    /// army moves not sent this minute: the unit's place stood under its 10-second hold (`army_move`)
    pub move_held: i32,
    /// aims not sent this minute: the unit's aim stood under its 10-second hold (`aim_unit`)
    pub aim_held: i32,
    /// unit-seconds of our army this minute (Brain::micro): with something it can hit in its reach; firing; in reach
    /// and not firing; hit and not firing; hit by what outranges it; hit, standing still and not firing
    pub contact: f32,
    pub fired: f32,
    pub idle_in_range: f32,
    pub no_reply: f32,
    pub outranged: f32,
    pub still_hit: f32,
    /// unit-seconds with an enemy inside its flat range but out of its reach at that height (Weapon::reach_at), and the
    /// steps into reach ordered for them
    pub short: f32,
    pub stepped: i32,
    /// targets given (`[ANV-AIM]`, one per change of a unit's pick)
    pub aimed: i32,
    /// builder-seconds this minute (`Brain::count_busy`): at its site or helping a build or a producing lab in reach,
    /// walking to it, helping what builds nothing (a finished frame, a lab with an empty queue, one gone), moved away
    /// (fleeing, fighting), with nothing to do, and with orders but no job of ours
    pub busy: [f32; 6],
    /// lab-seconds this minute: producing, and with an empty queue
    pub labs: [f32; 2],
    /// construction-turret-seconds this minute: helping a build or a producing lab, and with nothing to help
    pub nanos: [f32; 2],
}

/// What a spot's hold reads of ours: the ground fighters (and the commander) and the armed buildings, (place, def)
#[derive(Default)]
pub struct OwnLists {
    pub fighters: Vec<(Vec3, i32)>,
    /// `fighters` as the clumps they stand in: (where one of them stands, its kind, how many of the kind stand on that
    /// piece of ground, `clump`). What asks how long each fighter walks asks it once a clump
    pub clumps: Vec<(Vec3, i32, u32)>,
    pub towers: Vec<(Vec3, i32)>,
    /// what of ours sees or hears: (where, its sight or radar radius, the larger), for the warning a raid gives as it comes
    /// into view (`Brain::warning`)
    pub eyes: Vec<(Vec3, f32)>,
}

/// The piece of ground a unit of a kind stands on, the pieces the walks are read over (`ground::BLOCK`): units of one kind
/// on one piece walk alike to anywhere, to within the piece's width
pub(crate) fn clump(def: i32, p: Vec3) -> (i32, i32, i32) {
    let w = 2.0 * ground::SQ * ground::BLOCK as f32;
    (def, (p.x / w).floor() as i32, (p.z / w).floor() as i32)
}

/// Who walks behind one of theirs at `at` going `vel`: the nearest of `others` that is more behind it than beside it, and how far
/// off. None for one that stands
fn walks_behind(id: i32, at: Vec3, vel: Vec3, others: impl Iterator<Item = (i32, Vec3)>) -> Option<(i32, f32)> {
    let v = vel.len2();
    if v <= 0.0 {
        return None;
    }
    others
        .filter(|o| o.0 != id)
        .filter_map(|(o, p)| {
            let (gap, back) = (p.d2(&at), ((at.x - p.x) * vel.x + (at.z - p.z) * vel.z) / v);
            (back > 0.0 && 2.0 * back * back >= gap * gap).then_some((o, gap))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The damage a second of a gun's misses that the one `gap` behind its target takes: a shell in the air while the target walks on
/// (`speed`) comes down up to that far from it, and its blast reaches further; `share` of the shots land on the target, `rate` does
/// that. Nothing from a beam, nor where the next is too far back. Owner, 2027-01-01: "target the first unit in the direction of the
/// movement so it hits those walking behind it". Six lost 4v4s (`tools/ballistics.py`): guns set on the front third of a walking
/// group landed 1.28 (two games) and 1.47 (four, looked at after) times what those on its rear third did
fn lands_behind(rate: f32, share: f32, gun: &crate::defs::Weapon, dist: f32, speed: f32, gap: f32) -> f32 {
    if gun.always_hits || gun.speed <= 0.0 || share <= 0.0 || gap > speed * gun.flight(dist) + gun.aoe {
        return 0.0;
    }
    rate * (1.0 / share - 1.0).max(0.0)
}

#[cfg(test)]
mod front_tests {
    use super::{lands_behind, walks_behind};
    use crate::defs::Weapon;
    use crate::game::Vec3;

    /// A column of three walking east: the first has the second behind it, the last nobody; one standing has nobody behind it, and
    /// one beside is not behind
    #[test]
    fn the_first_of_a_column_has_the_next_behind_it() {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let all = [(1, at(200.0, 0.0)), (2, at(140.0, 10.0)), (3, at(70.0, 0.0))];
        let east = at(3.0, 0.0);
        assert_eq!(walks_behind(1, all[0].1, east, all.into_iter()).map(|x| x.0), Some(2));
        assert_eq!(walks_behind(3, all[2].1, east, all.into_iter()), None);
        assert_eq!(walks_behind(1, all[0].1, at(0.0, 0.0), all.into_iter()), None);
        assert_eq!(walks_behind(1, at(200.0, 0.0), east, [(2, at(140.0, 70.0))].into_iter()), None);
    }

    /// A Hammer's shell at 380: what misses lands on one 60 behind, not on one 200 behind; a beam's nowhere, and a gun that always
    /// lands has nothing left over
    #[test]
    fn a_miss_lands_on_the_next_one() {
        let ham = Weapon { speed: 286.0, aoe: 18.0, ..Default::default() };
        assert!((lands_behind(30.0, 0.5, &ham, 380.0, 50.0, 60.0) - 30.0).abs() < 1e-3);
        assert_eq!(lands_behind(30.0, 0.5, &ham, 380.0, 50.0, 200.0), 0.0);
        assert_eq!(lands_behind(30.0, 1.0, &ham, 380.0, 50.0, 60.0), 0.0);
        assert_eq!(lands_behind(30.0, 0.5, &Weapon { always_hits: true, ..ham }, 380.0, 50.0, 60.0), 0.0);
    }
}

/// Units as the clumps they stand in, in the order met (`OwnLists::clumps`)
pub(crate) fn clumps(units: &[(Vec3, i32)]) -> Vec<(Vec3, i32, u32)> {
    let mut at: crate::det::HashMap<(i32, i32, i32), usize> = Default::default();
    let mut out: Vec<(Vec3, i32, u32)> = Vec::new();
    for &(p, d) in units {
        let i = *at.entry(clump(d, p)).or_insert(out.len());
        match out.get_mut(i) {
            Some(c) => c.2 += 1,
            None => out.push((p, d, 1)),
        }
    }
    out
}

/// Whether an order sent at `sent` has just become later than the slowest one yet: true at one update of each order, the
/// first past it
fn overdue(frame: i32, sent: i32, slowest: i32) -> bool {
    let late = frame - sent - slowest;
    (1..=SLOW).contains(&late)
}

#[cfg(test)]
mod overdue_tests {
    use super::{overdue, SLOW};

    // v1a98, team 0: the extractor ordered at f=1381, its idle told at 1382, the slowest order yet 14 frames. Its pass came
    // at f=3375. It is woken once, not before the order can have come and not again
    #[test]
    fn an_order_never_answered_wakes_one_pass() {
        let woken: Vec<i32> = (1380..3375).filter(|f| f % SLOW == 0 && overdue(*f, 1381, 14)).collect();
        assert_eq!(woken, [1410]);
    }
}

#[cfg(test)]
mod order_fate_tests {
    use super::*;

    /// An order two minutes under way is no refusal, however old: 497 of the owner's DSD game's 499 written off were
    /// The order in the queue is dated to the first send it can be, never to a later one still on its way, and one whose
    /// site was never sent dates nothing (the frame standing there before the order: sim lag_n26_0, 136 written off)
    #[test]
    fn an_order_seen_is_the_first_it_can_be() {
        let (a, b) = (Vec3::new(8.0, 0.0, 8.0), Vec3::new(800.0, 0.0, 8.0));
        let sends = [(100, 7, a), (500, 7, a), (600, 7, b)];
        assert_eq!(first_sent(&sends, -1, 7, a), Some(100));
        assert_eq!(first_sent(&sends, 100, 7, a), Some(100));
        // known landed later: the first can't show any more
        assert_eq!(first_sent(&sends, 550, 7, a), Some(500));
        assert_eq!(first_sent(&sends, -1, 7, b), Some(600));
        assert_eq!(first_sent(&sends, -1, 8, a), None);
    }
    /// An order nothing sent after it has overtaken is late, not refused: it is waited for
    #[test]
    fn a_late_order_is_waited_for() {
        assert_eq!(order_fate(36_000, 0, 35_990, false, false), Fate::Wait);
        assert_eq!(order_fate(36_000, 36_600, 36_500, false, false), Fate::Wait);
    }

    /// The opposite case: orders sent after it landed, and it is not there. Sent once more, then given up
    #[test]
    fn a_refused_order_is_given_up() {
        assert_eq!(order_fate(1_000, 0, 1_004, false, false), Fate::Resend);
        assert_eq!(order_fate(1_000, 1_030, 1_031, false, false), Fate::Refused);
    }

    /// The only builder's order has nothing sent after it to tell: the walk behind its resend does (rs093)
    #[test]
    fn a_lone_order_is_told_by_the_walk_behind_it() {
        assert_eq!(order_fate(1_000, 0, 0, false, true), Fate::Resend);
        assert_eq!(order_fate(1_000, 1_030, 0, false, true), Fate::Wait);
        assert_eq!(order_fate(1_000, 1_030, 0, true, true), Fate::Refused);
    }

    /// A place refused bars that building there and nothing else, until a building comes or goes on it
    #[test]
    fn a_refused_place_is_barred_until_it_changes() {
        let at = Vec3::new(672.0, 0.0, 4096.0);
        let list = [(9, at, 32.0)];
        assert!(place_refused(&list, 9, &at));
        assert!(!place_refused(&list, 8, &at));
        assert!(!place_refused(&list, 9, &Vec3::new(900.0, 0.0, 4096.0)));
        assert!(place_changed(at, 32.0, Vec3::new(700.0, 0.0, 4096.0), 32.0));
        assert!(!place_changed(at, 32.0, Vec3::new(1700.0, 0.0, 4096.0), 32.0));
    }

    /// The walk is always one to make: never the ground the builder stands on, and in reach of the site from afar
    #[test]
    fn the_walk_behind_is_a_walk() {
        let site = Vec3::new(1000.0, 0.0, 1000.0);
        let far = witness_at(Vec3::new(2000.0, 0.0, 1000.0), site, 150.0, 32.0);
        assert!((far.x - 1150.0).abs() < 0.1, "{far:?}");
        let by = Vec3::new(1100.0, 0.0, 1000.0);
        assert!(witness_at(by, site, 150.0, 32.0).d2(&by) > 31.0);
        assert!(witness_at(site, site, 150.0, 32.0).d2(&site) > 31.0);
    }
}

#[cfg(test)]
mod commander_tests {
    use super::*;

    /// A kind with only what the choice reads: its id, its name, and whether it is a commander
    fn def(id: i32, name: &str, commander: bool) -> Def {
        Def { id, name: name.into(), commander, ..Default::default() }
    }

    /// The Fallendell 3v3: two Commanders sent to extractors in the enemy's ground died, as the danger nobody saw was charged to every builder but them.
    /// It is charged to a Commander as to a constructor. The opposite: where nobody died it costs neither anything
    #[test]
    fn the_unseen_danger_is_a_commanders_too() {
        let d = team::WayDeaths::once_in;
        let (com, bot) = (def(1, "armcom", true), def(2, "armck", false));
        let asked = |ways: &[team::WayDeaths; 2], b: &Def| team::unseen(ways, b, 0.0, 1.0, 121.0);
        let died = [d(150.0), d(0.0)];
        assert!(asked(&died, &com) > 0.0 && asked(&died, &com) == asked(&died, &bot));
        assert_eq!(asked(&[d(0.0), d(0.0)], &com), 0.0);
    }

    /// A faction the lobby left to the draw still has commanders to weigh a start with (without it: (0,0) was sent), and
    /// the stand-in the game publishes meanwhile is not one of them
    #[test]
    fn a_faction_not_drawn_yet_still_has_a_start_to_weigh() {
        let all = [def(1, "armcom", true), def(2, "corcom", true), def(3, "dummycom", false), def(4, "armpw", false)];
        assert_eq!(commanders_to_weigh(&all, -1), vec![1, 2]);
        assert_eq!(commanders_to_weigh(&all, 3), vec![1, 2]);
    }

    /// A known faction is weighed as itself alone
    #[test]
    fn a_known_faction_is_weighed_as_itself() {
        let all = [def(1, "armcom", true), def(2, "corcom", true)];
        assert_eq!(commanders_to_weigh(&all, 2), vec![2]);
    }
}

#[cfg(test)]
mod clump_tests {
    use super::*;

    /// 90 fighters of three kinds in two places are six walks, and every fighter is still counted
    #[test]
    fn an_army_in_two_places_is_a_few_walks() {
        let units: Vec<(Vec3, i32)> = (0..90)
            .map(|i| (Vec3::new(if i % 2 == 0 { 1100.0 } else { 5000.0 } + (i % 7) as f32 * 8.0, 0.0, 1100.0), i % 3))
            .collect();
        let c = clumps(&units);
        assert_eq!(c.len(), 6);
        assert_eq!(c.iter().map(|x| x.2).sum::<u32>(), 90);
    }

    /// The opposite: fighters spread over the map stay apart, and two kinds on one piece do too
    #[test]
    fn fighters_apart_are_not_one() {
        let units: Vec<(Vec3, i32)> = (0..10).map(|i| (Vec3::new(i as f32 * 600.0, 0.0, 0.0), 1)).collect();
        assert_eq!(clumps(&units).len(), 10);
        assert_eq!(clumps(&[(Vec3::default(), 1), (Vec3::default(), 2)]).len(), 2);
    }
}

/// The army's wake by engine event topic (`crate::ffi::events`), the part named in `[ANV-TIME] jobs`
const WAKE_NAMES: [&str; 28] = [
    "army.wake.null", "army.wake.init", "army.wake.release", "army.wake.update", "army.wake.message",
    "army.wake.created", "army.wake.finished", "army.wake.idle", "army.wake.move_failed", "army.wake.damaged",
    "army.wake.destroyed", "army.wake.given", "army.wake.captured", "army.wake.enter_los", "army.wake.leave_los",
    "army.wake.enter_radar", "army.wake.leave_radar", "army.wake.enemy_damaged", "army.wake.enemy_destroyed",
    "army.wake.fired", "army.wake.player_command", "army.wake.seismic", "army.wake.command_finished", "army.wake.load",
    "army.wake.save", "army.wake.enemy_created", "army.wake.enemy_finished", "army.wake.lua_message",
];

/// A commander's route: each place it builds at, and when the build there is done (game seconds)
pub type Route = Vec<(Vec3, f32)>;

/// An order an event calls for, written down by its handler and given by the round (`Brain::give_due`)
#[derive(Clone, Copy, Debug)]
pub enum Due {
    /// this turret builds the frame, then guards the lab, ordered by this part
    Turret(i32, Option<i32>, Option<i32>, &'static str),
    /// this builder's own frame went up on the ground its newer order wanted: it builds the frame on
    Frame(i32, i32),
    /// a unit finished: an eye, jammer or pulse of ours starts its work
    EyeDone(i32),
    /// a unit fell idle: an eye or jammer goes on
    EyeIdle(i32),
    /// a fighter joined: a jammer walking with no one goes with it
    Jams,
    /// a raid party member stopped or died: the party walks on once all are there
    Gather,
    /// a building of ours was begun: the builders on their way to other jobs are asked whether it is worth more (`call_crew`)
    Crew(i32),
}

pub struct Brain {
    pub defs: Defs,
    pub world: World,
    pub setup: Setup,
    /// our side's number, by which what its players share is kept (`team::trades`)
    pub ally: i32,
    pub spots: Vec<Spot>,
    /// where each of our tidal generators can stand, sampled once at its footprint: (def, the points it can be built at)
    pub tide_sites: Vec<(i32, Vec<Vec3>)>,
    /// the energy/s every building that makes energy yields on this map (econ::energy_rate: its make, the map's wind and
    /// tide), taken once: the start is valued by the opening's energy too, and a Tidal on Hooked makes 4x a Solar
    pub e_rates: BTreeMap<i32, f32>,
    pub map: (f32, f32),
    pub home: Vec3,
    pub enemy_home: Vec3,
    /// the starts our allies sent before ours (engine.rs `SENT`): the places their commanders take first are our side's
    pub ally_starts: Vec<Vec3>,
    /// the start we sent, until the game placed us: a start it refused is put elsewhere by its guesser, with no event
    pub start_sent: Option<Vec3>,
    /// the candidates whose route the last start reasoning searched (the rest were bounded out, start.rs)
    pub start_searched: std::cell::Cell<usize>,
    pub our_com: i32,
    /// every commander we may be given: ours alone once known (`commanders_to_weigh`), read by the ground made before frame 0
    pub our_coms: Vec<i32>,
    pub their_com: i32,
    /// Their commander was seen nearer our home than theirs this game (`est::raid::com_comes`)
    pub com_came: std::cell::Cell<bool>,
    /// what was said in chat already, so each event is told once (`remarks`)
    pub remarks: std::cell::RefCell<remarks::Remarks>,
    /// defs the enemy's faction can make in tier 1 (its commander's options and their labs' options)
    pub their_t1: Vec<i32>,
    /// every def the enemy's faction can make, at any tier (their commander's build tree; every starting commander's while
    /// their faction is unknown): a dot faster than their tier 1 is still one of theirs. Read from every def in the
    /// game, Armada's Rovers and Flashes were read into Cortex's army (sim ln6: 15 of our losses put to `armflash` and
    /// `armfav` killers, the plant's mix against `armfavx1.0`)
    pub their_all: Vec<i32>,
    /// every starting commander of the game, read once (`their_coms`: their first lab while their faction is unknown)
    pub start_coms: Vec<i32>,
    /// The energy each side starts with (ours at the start: the game gives both the same), what a commander's first
    /// buildings run on before any energy building stands
    pub start_e: f32,
    /// Move types (path types) that have a way between the start boxes.
    pub reach: BTreeSet<i32>,
    /// the engine's slope map (squares of 16 elmos) and its width in squares, read at start
    pub slope: Vec<f32>,
    pub slope_w: usize,
    /// the facing chosen for each lab site (brain/site.rs)
    pub lab_facing: std::cell::RefCell<Vec<(Vec3, i32)>>,
    /// A lab's site as `lab_site` chose it (def, radius, site, facing, note, the update it was last used), one per kind,
    /// kept while it lies within the search's radius of where it is asked about and no building of ours lands on its body
    /// or door lane (`forget_ground`)
    pub lab_sites: std::cell::RefCell<Vec<(i32, f32, Vec3, i32, String, i32)>>,
    /// Where a lab search found no site (def, centre, radius, the update it was last used): no site within that disk
    /// until a building goes (`forget_ground`); one per kind and radius, the wider standing for the narrower. The last
    /// field: buildings of ours gone within it since (where, their footprint's half), searched about on the next ask
    pub lab_none: std::cell::RefCell<Vec<(i32, Vec3, f32, i32, Vec<(Vec3, f32)>)>>,
    pub ctr: Counters,
    /// each unit's step to a firing place (`[ANV-STEP]`): the target, the place and the frame by which it must have fired
    /// (the walk there at its speed and one reload), and whether it has reached the place (from then, one reload more)
    pub step_at: HashMap<i32, (i32, Vec3, i32, bool)>,
    /// the units micro took into a fight (`[ANV-STEP] ... joins`): the foe and the frame its fight was priced to end for
    /// that unit (its fall, or the unit's forecast death), micro's till then while both live (`commander`)
    pub joins: BTreeMap<i32, (i32, i32)>,
    /// the units micro placed at its last look (kite, strafe, step): in contact, where each stands is micro's, the
    /// army branch's own fighting at the army's place; the army's, chase's, raid's and scout's moves wait (`army_move`).
    /// Bounded by the army
    pub close: BTreeSet<i32>,
    /// each unit circling its target to spoil the aim of the shots it takes (`[ANV-STRAFE]`): the way round it last
    /// took (+1 anticlockwise, -1 clockwise). Kept only for the units circling at the last look
    pub strafe: BTreeMap<i32, f32>,
    /// each unit stepped out of its foes' reach while its guns reload (`[ANV-RELOAD]`): the foe it fired at and the frame
    /// its guns are ready again. Sent back at that foe as they come ready. Bounded by the army
    pub reload_back: BTreeMap<i32, (i32, i32)>,
    /// (our kind, their unit) a step was walked for and no shot came from the place: the engine's verdict that this kind
    /// can't fire at that unit from below it. Each unit's script limits how high its gun can aim, and the AI interface does
    /// not show that limit (SCRIPT_SIGHT.md). Steps aimed at Thugs on the plateau 145-190 above, 49-130 out, ended at the
    /// foot of the cliff without a shot: 53 of 55 in rs251, one Hammer stepping four times to its death
    pub out_of_aim: BTreeSet<(i32, i32)>,
    /// Army units with no enemy its guns could reach within one update at its last micro look: a weapon fires only at a
    /// target in reach, so until one comes the last shot read holds (`Game::unit_shot_kept`). Bounded by the army
    pub quiet: BTreeSet<i32>,
    /// each unarmed worker of theirs in sight on our side (one that raises or reclaims): per wreck in its reach, the
    /// seconds its work there takes it alone and what it gets, the unit raised or the metal taken. Read in the world
    /// read (`fight_read`), for the hunt to meet it at its work (`hunt`). Bounded by their workers in sight
    pub at_work: BTreeMap<i32, Vec<(f32, f32)>>,
    /// our units told to hold their fire (`micro`): a foe in their reach stands where their blast would cost us more than
    /// it. They fire only at what they are ordered to until none does
    pub fire_held: BTreeSet<i32>,
    /// the enemy each army unit was ordered to fire at (`micro`): ordered again only when its best target changes
    pub aim: BTreeMap<i32, i32>,
    /// the frame each aim was set: micro keeps a target alive, in reach and clear while the aim stands, and a new aim is
    /// sent only where the unit's minute has room (`aim_unit`, `Game::order_room`; no fixed hold since the owner,
    /// 2026-12-21: "we want nothing hardcoded but optimise against churn"); dropped with the unit or its aim
    pub aim_at: BTreeMap<i32, i32>,
    /// the terms of the last prior on the enemy army, for the log
    pub prior_note: std::cell::RefCell<String>,
    /// their army as it stood after the last crossing's meetings: the next estimate goes on from it (`reckoned_on`)
    pub stood: std::cell::Cell<Option<army::Stood>>,
    /// what we knew their labs to have made of fighters, (second, metal), once a crossing, back to half the time they have made them
    /// (`army::made_pace`)
    pub their_made: std::cell::RefCell<std::collections::VecDeque<(f32, f32)>>,
    /// milliseconds this minute inside the builders' job search, per part (`[ANV-TIME] jobs:`): the builders' total
    /// grew from 202 s to 1080 s per game minute 13:00-15:00 in rs106 with no way to say which part
    pub job_ms: std::cell::RefCell<BTreeMap<&'static str, (f64, u32)>>,
    /// the timed parts running now, innermost last, and the engine queries each asked this minute (`Brain::asked`)
    pub scope: std::cell::RefCell<Vec<&'static str>>,
    pub asked_by: std::cell::RefCell<BTreeMap<(&'static str, &'static str), Timed>>,
    /// the engine's closest build site per (def, x, z, radius, facing) this frame: the same in a frame for every builder
    /// (an order places nothing until it starts), and each query walks out square by square, slower as the base fills
    /// the options this builder's jobs found no site for (cleared per builder, printed in its pick line): an option
    /// that is absent from the line was either never valued or had nowhere to go (rs114: the Converter missing from
    /// every pick after 3:40 with energy wasted, and the log could not say which)
    pub site_miss: std::cell::RefCell<std::collections::BTreeSet<i32>>,
    /// why a job kind gave an option no pick, when it was not the site (cleared per builder with `site_miss`, printed
    /// in `[ANV-BELOW] no job of:` in place of `unpriced`): the gate game's Advanced Vehicle Plant read only
    /// `armavp:unpriced` from 13:00 with 4,200 metal thrown away, and the log could not say which step dropped it
    pub kind_why: std::cell::RefCell<BTreeMap<i32, String>>,
    /// what each builder was refused for energy the last time its options were weighed, as metal and energy a second at
    /// its build power (the mean over the kinds held): spending the store can't carry now, which no plan holds and so no
    /// forecast flow shows. The energy price's `held` share weighs it (`Brain::eco`). Bounded by our builders
    pub e_refused: std::cell::RefCell<BTreeMap<i32, (f32, f32)>>,
    /// a site search that found nothing, per def: the ground it was asked on (our base, the wrecks gone and the claimed ground: what can open ground), where
    /// and how far. Asked again on the same ground, as near and no farther, it finds nothing again (vs103 replayed,
    /// 15:00: an Advanced Solar searched in every pick with no site, 100 wall checks and 29 ms on one frame)
    pub site_fail: std::cell::RefCell<BTreeMap<i32, ((u64, u64, u64), Vec3, f32)>>,
    /// def -> the ground old generators of ours stand on that takes it, and those generators (`Brain::over_old`), on what ground
    pub site_old: std::cell::RefCell<BTreeMap<i32, ((u64, u64), Option<(Vec3, Vec<i32>)>)>>,
    /// per def, where its last ring walk found a site and on what ground (`site::RingFrom`): the next walk resumes there.
    /// Bounded by the defs; each entry by the claims, held lab sites and builders
    pub ring_from: std::cell::RefCell<BTreeMap<i32, site::RingFrom>>,
    /// def -> the site found last, from where, on what ground (`base_gen`, a wreck come, the lab sites held, the claimed ground): one from
    /// the same place on the same ground is that site again at any radius that reaches it (`Brain::site`)
    pub site_ok: std::cell::RefCell<BTreeMap<i32, ((u64, u64, usize, u64), Vec3, Vec3)>>,
    /// `walls_any`'s answers (`walls_kept`): the hash of our grounds (`own_bodies`) last seen and those grounds, and per
    /// walker widths and footprint the answer with the ground it read. A pocket is a fact of those grounds and the
    /// footprint alone, so it is asked again only when a ground came or went where its flood could read otherwise (gone:
    /// within its reach; added: on the squares it read, or moving its window, `site::WallRead`); the same Construction
    /// Turret site was flood-filled 15 times a search, 10 ms each, 20-odd searches in a row with the base unchanged (vs99
    /// replayed 11:00-16:00: 1,026 ms of site searches at 15:00, `found=Some((1672, 3768))` every time). Bounded by the
    /// sites tried about the grounds we hold
    /// (two books: among all our grounds, and among what stands alone: `shuts`)
    pub wall_seen: std::cell::RefCell<[(u64, Vec<site::Block>, crate::det::HashMap<(u64, site::BlockBits), (bool, site::Rect2, Option<site::WallRead>)>, site::Chains); 2]>,
    /// per (def, x, z, facing), with the radius it was searched to (`build_site`)
    pub site_cache: memo::Memo<SiteKey, (f32, Option<Vec3>)>,
    /// the ground sites are tested against this frame (`Brain::site_ground`), one for each answer of `site::ground_key`
    pub site_grounds: memo::Memo<GroundKey, std::rc::Rc<site::SiteGround>>,
    /// the engine's closest build sites kept past their frame, each with the frame it was found: valid while nothing
    /// immobile we know of has gone since (`static_gone`). The engine takes the first square, nearest out, that no
    /// immobile object blocks within the spacing, so a building or wreck added can only fail squares: a kept site the
    /// engine still passes is the one it would find again (re-tested at the site itself, 4 squares instead of up to
    /// (2 x radius / 16)^2). rs266 live: `site=33843/23627` ms a game minute, the lab sites searched again each pass
    /// Kept with the radius searched (`build_site`); those found before the last removal are let go with it.
    pub site_keep: std::cell::RefCell<HashMap<SiteKey, (i32, f32, Option<Vec3>)>>,
    /// the kinds (def, facing) a search found no site for anywhere on the map (its radius past the farthest corner):
    /// none from one point is none from every point, until a removal frees ground that fits the kind (let go with
    /// `site_keep`). Kept by the point searched from only, a builder a step away searched the map again for the none it
    /// had: vs105 f=29821, the Advanced Fusion, Experimental Gantry and the rest from (1377,3694), 5 searches, 28 ms
    /// of engine time live. Bounded by the kinds
    pub site_none: std::cell::RefCell<crate::det::HashSet<(i32, i32)>>,
    /// the economy read this frame, its baseline forecast run once (`eco`): every decision of the frame reads the same
    /// count, none runs it again
    pub eco_at: std::cell::RefCell<Option<(i32, econ::Eco)>>,
    /// each builder's own energy path this frame, without its kept plan (`eco_for`): (frame, builder, e_path, e_spill, e_conv,
    /// e_gap)
    #[allow(clippy::type_complexity)]
    pub eco_own: std::cell::RefCell<Vec<(i32, i32, std::rc::Rc<Vec<f32>>, std::rc::Rc<Vec<f32>>, std::rc::Rc<Vec<f32>>, std::rc::Rc<Vec<f32>>)>>,
    /// the immobile units we knew of at the last world read (ours, and the enemy's buildings), each with its def and place,
    /// and the frame one of them was last found gone: a removal can free a nearer square within its reach, so the sites
    /// kept whose search could reach its ground are searched again
    pub statics: BTreeMap<i32, (i32, Vec3)>,
    pub static_gone: i32,
    /// each walk's length (`path_len`), by (move type, from, to, goal): a fact of the ground, kept while in use and let
    /// go where a building can have turned it (`forget_ground`)
    pub path_cache: memo::Memo<PathKey, Option<f32>>,
    /// each walk's length over the ground read once (`start::walk_len`), by (move type, from, to, goal): the ground model
    /// has no buildings, so a walk is a fact of the map, kept while in use
    pub ground_walks: memo::Memo<PathKey, Option<f32>>,
    /// how near a move type's part of the ground comes to a place, squared (`start::gets_at`)
    pub ground_off: memo::Memo<(i32, u32, u32, u32), f32>,
    /// each move type's largest walker half-diagonal (`pt_half`)
    pub pt_halves: memo::Memo<i32, f32>,
    /// each walk's course (its waypoints) and the update it was last asked in (`walk_route`): kept like the lengths,
    /// until a building can stand on it, and bounded the same way
    pub walk_routes: memo::Memo<PathKey, Vec<Vec3>>,
    /// `raid_first` at a tower site for this frame, by site, `ready` and `raider` (their bits): every builder's tower job
    /// asked it for the same sites (rs265 decide 20:00: `tower.raid=4617/585933`)
    pub raid_first_cache: memo::Memo<(u32, u32, u32, u32), (Vec<(i32, f32)>, f32, f32)>,
    /// `Brain::front_lead`: the slow pass (`memo_period`) it was worked out in and their largest lead over our fighters at any building of ours
    pub front_cache: std::cell::Cell<(i32, f32)>,
    /// `spot_held` by its inputs (`spot_held_memo`): the same spot, raid and extractor for every builder, until a hold news
    pub held_cache: memo::Memo<HeldKey, Option<std::rc::Rc<HeldParts>>>,
    /// `retake` by its inputs (`retake_memo`): the spot, the raid by kind and the share held, until a hold news
    pub retake_cache: memo::Memo<HeldKey, (f32, f32)>,
    /// how long each piece of our ground fighters walks to a spot (`Brain::muster`), by the spot alone, for the muster
    /// round (`muster_round`)
    pub musters: memo::Memo<(u32, u32), std::rc::Rc<[est::hold::Mustered]>>,
    /// the muster round, and the frame and hold news it began at (`est::hold::muster_due`)
    pub muster_round: std::cell::Cell<(i64, Option<(i32, i64)>)>,
    /// `spot_fight` by the spot and the raid
    pub fight_cache: memo::Memo<HeldKey, Option<std::rc::Rc<SpotFight>>>,
    /// what is in time for a building's frame by its health as the raid comes and its gain a second (`frame_held_memo`),
    /// kept as the holds are: the spots and kinds in use
    pub frame_cache: memo::Memo<(HeldKey, [u32; 4]), Option<std::rc::Rc<HeldParts>>>,
    /// the frame's share of looks and the pick's charge (`budget::Budget`)
    pub budget: budget::Budget,
    /// `spot_hold` at the frame a pick weighs (`pick_clock`)
    pub hold_seen: std::cell::RefCell<BTreeMap<i32, (f32, f32, f32)>>,
    /// the update the pick being weighed began in (`memo_period`)
    pub pick_period: std::cell::Cell<i32>,
    /// the pick's news (`memo::Forget::News`): its count and the key it was last read at
    pub news: std::cell::Cell<(i64, Option<u64>)>,
    /// the frame that news last moved on, and who there was to work then (`econ::news_due`)
    pub news_at: std::cell::Cell<Option<(i32, u64)>>,
    /// the builder in the pick queue the wrecks were read for (`read_wrecks`)
    pub wrecks_for: std::cell::Cell<Option<(i32, i32)>>,
    /// the round the plants' worth to a builder is worked out in, the frame it began and the news then (econ.rs
    /// `lab_output_value`)
    pub plant_round: std::cell::Cell<(i64, Option<(i32, i64)>)>,
    /// the builders the prices since then read as free for want of a plan (econ.rs `constructor_value_now`, `read_news`)
    pub read_free: std::cell::RefCell<std::collections::BTreeSet<i32>>,
    /// the same without the claims (`memo::Forget::SpotNews`): what one spot is worth to a new constructor
    pub spot_news: std::cell::Cell<(i64, Option<u64>)>,
    /// a spot's hold's news (`memo::Forget::HoldNews`): its count and the key it was last read at
    pub hold_news: std::cell::Cell<(i64, Option<u64>)>,
    /// the frame each of those two last moved on, the spots' then the hold's: neither does again for 10 s (`read_news`)
    pub spot_news_at: std::cell::Cell<(Option<i32>, Option<i32>)>,
    /// the spots worked out for a new constructor (`econ::spot_weighed`): this frame's (frame, count), and the minute's
    /// (frame of the most, the most, all)
    pub spots_frame: std::cell::Cell<(i32, i64)>,
    pub spots_most: std::cell::Cell<(i32, i64, i64)>,
    /// the constructors' news (`memo::Forget::ConNews`): its count, and the spots' news it was last worked out for
    pub con_news: std::cell::Cell<i64>,
    pub con_for: std::cell::Cell<i64>,
    /// the walks over the spots the picks asked for under the last news any asked under: the lab's place, the extractors
    /// weighed with whether our builders share them, and that news (`econ::spot_asked`, `econ::last_asked`)
    pub cv_asked: std::cell::RefCell<BTreeMap<econ::AskKey, econ::Asked>>,
    /// the set of spot values being worked out, and what it has kept so far (`econ::spot_refresh`)
    pub cv_next: std::cell::RefCell<Option<econ::SpotRefresh>>,
    pub hold_next: memo::Memo<((i32, i32), u32), SpotHold>,
    pub cv_spot_next: memo::Memo<(i32, i32, i32, i32, u64, i32, usize), Option<(f32, f32, f32)>>,
    /// the walks the set in use has whole: the lab's place, and the best spot and best one passed over for the note
    /// (`cv_note`)
    pub cv_seen: std::cell::RefCell<BTreeMap<econ::AskKey, (Vec3, econ::SpotWalk)>>,
    /// the walks asked that the set in use lacks, each with the event it was asked for (`econ::spot_asked`)
    pub cv_late: std::cell::RefCell<Vec<((econ::SpotAsk, econ::SpotWalk, Vec<usize>), Option<crate::cause::Cause>)>>,
    pub pick_frame: std::cell::Cell<i32>,
    /// the attempts the pick under way has taken (`[ANV-CUTS]` when it ends or is dropped)
    pub pick_tries: std::cell::Cell<u32>,
    /// where the pick being weighed began from, and its builder's health then
    pub pick_at: (Vec3, f32),
    /// the pick cut short and still going (builder, its queued job frame), and the jobs it drew
    pub pick_cut: Option<(i32, i32)>,
    /// The building being priced on its own ground: the frame a builder stands at (`builds_on`, true) or the site it
    /// walks to (`weigh_free`, false). It is the site of its kind for that one question
    pub frame_up: std::cell::Cell<Option<(i32, Vec3, bool)>>,
    /// how long an extractor of ours stands before it is lost, and the frame it was read at (`mex_life`)
    pub mex_life_at: std::cell::Cell<Option<(i32, f32)>>,
    /// set while a job under way is priced for a new foe: its fire on the way counts whatever the job is worth now
    pub foe_asked: std::cell::Cell<bool>,
    /// The commander's jobs as last weighed that carried a risk from foes out of sight (`Brain::jobs`): what a new radar can make safer
    /// (`eye_trips`)
    pub com_trips: std::cell::RefCell<Vec<econ::Trip>>,
    /// the site a builder walked to, weighed under a new foe, is no job now (`weigh_free`): when the pick after finds
    /// nothing, the walk is stopped, not given back (`weigh_builder`)
    pub walk_off: std::cell::Cell<bool>,
    /// The builder and job frame whose standing frame was priced below nothing: not asked again as its pick goes on
    pub frame_no: Option<(i32, i32)>,
    pub pick_jobs: Option<(i32, crate::brain::econ::Eco, Vec<crate::brain::econ::Pick>)>,
    /// the plans a builder's search played in its pick so far (builder, order by job kind and site -> its worth)
    pub plan_seen: std::cell::RefCell<(
        i32,
        crate::det::HashMap<Vec<(i32, u32, u32)>, Option<(f32, String, Option<usize>)>>,
    )>,
    /// the stores (metal, energy, each whole second) each plan played in this pick foresaw, by the same key as
    /// `plan_seen`: the winner's are kept with its plan (econ::Plan::path). Cleared with `plan_seen`
    /// a cut pick's order search, gone on with at its next attempt (`econ::PickOrder`)
    pub pick_order: std::cell::RefCell<Option<econ::PickOrder>>,
    /// the job searches begun this minute by builder (a search drawn afresh: its economy and jobs), logged each minute
    /// as `[ANV-SEARCH]`: a builder searching at every update is a decision thrown away as soon as made
    pub searches: std::cell::RefCell<BTreeMap<i32, u32>>,
    /// how they ended (`search_end`): a job given, help, reclaim, nothing while helping, or cut by the frame's share
    pub search_ends: std::cell::RefCell<BTreeMap<(i32, &'static str), u32>>,
    /// how the last pick ended (`search_end`), read when it leaves its builder with no work (`[ANV-NOWORK]`)
    pub last_end: std::cell::Cell<&'static str>,
    /// the minute's orders refused (part, the unit's commander), for `[ANV-CHAIN]` (`chain`)
    pub chain_n: std::cell::RefCell<BTreeMap<(&'static str, &'static str), u32>>,
    /// orders refused this game: any one ends it (`chain`; the sim's loop reads it)
    pub insub: std::cell::Cell<u32>,
    /// the plan of the side that stands (`command`), and the orders of units that decided apart from it: any one ends the
    /// game (`[ANV-APART]`; the sim's loop reads it)
    pub side: command::SidePlan,
    pub apart: std::cell::Cell<u32>,
    /// trips of a ground unit timed along the straight line, not along the ground (`walk_secs`): any one ends the game
    /// (owner, 2026-12-15: "we are adding a new hard gate against walking in straight lines. a gate that terminates the
    /// game"; `[ANV-LINE]`, the sim's loop reads it), and the first one's words, said at the next update
    pub line: std::cell::Cell<u32>,
    pub line_why: std::cell::RefCell<Option<String>>,
    /// how far a raid from their base walks to each place asked (`raid_home`), kept until their home or their raid's move
    /// types change
    pub home_walks: std::cell::RefCell<est::walk::HomeWalks>,
    /// what the commander runs to (`com_cover`), by the clock it was read at, the army's share and the commander's kind:
    /// one answer for every job and every step weighed until the world is read again
    pub com_covers: std::cell::RefCell<Option<((u32, u32, i32), std::rc::Rc<econ::ComCover>)>>,
    /// when the first can be at a place, kept over one slow pass (`est::arrive`): their armed units, our guards, their
    /// builders
    pub arrivals: std::cell::RefCell<[Option<(i32, std::rc::Rc<est::arrive::Arrivals>)>; 4]>,
    /// who is first at the fields of wrecks a lab's constructors are weighed by, by the piece of ground (`reclaim_fills`)
    pub field_firsts: std::cell::RefCell<est::arrive::Firsts>,
    /// the owner's hard rules broken (`cause`; 2026-12-12), the game ends on any: work done for no engine event
    /// (`[ANV-UNBOUND]`), an engine question outside the one world read (`[ANV-READER]`), an order outside the one
    /// decision round (`[ANV-DECIDER]`)
    pub breaches: std::cell::Cell<[u32; 3]>,
    /// the news each branch of the next pass answers (`cause`): the latest event since the last pass that moved the
    /// world read (any), the economy, the fight or the army, set with the branch's flag in `engine::dispatch_in`
    pub event_news: [Option<crate::cause::Cause>; 4],
    /// the event whose economy round queued the picks (`pick_queue`), and the one whose army round is going on
    /// (`army_run`): the work they do on later frames is done for it (`cause`, work spread over slots)
    pub pick_cause: Option<crate::cause::Cause>,
    pub army_cause: Option<crate::cause::Cause>,
    /// Units turned back toward a place they were sent away from before they reached the place between (`[ANV-DITHER]`,
    /// `army_go`): each one fails the `dither` gate
    pub dither: std::cell::Cell<u32>,
    /// each finished lab's yard, read once (its facing is fixed from its birth): (centre, half x, half z). See `build_order`
    pub yards: std::cell::RefCell<BTreeMap<i32, (Vec3, f32, f32)>>,
    pub plan_paths: std::cell::RefCell<crate::det::HashMap<Vec<(i32, u32, u32)>, econ::PlanPath>>,
    /// of the plans in `plan_seen` whose run ended with jobs still waiting: the jobs it reached (`sim::Out::taken`), by
    /// how many, and the whole order it was played for. Cleared with `plan_seen`
    pub plan_reach: std::cell::RefCell<std::collections::BTreeMap<usize, crate::det::HashMap<Vec<(i32, u32, u32)>, Vec<(i32, u32, u32)>>>>,
    /// the tower sites a pick cut short already walked, by tower kind: its best site and the frames standing (cleared when
    /// the pick ends or another begins)
    pub tower_seen: std::cell::RefCell<
        crate::det::HashMap<i32, (Option<(f32, Vec3, String, f32, f32, f32)>, Vec<(Vec3, f32)>)>,
    >,
    /// what the tower sites were weighed on: our base (`tower_gen`) and the enemy's fighters seen (`enemy_mix`). Where a
    /// tower pays is the base's decision, not the asking builder's: weighed again only when one of them changed, never
    /// at each builder's pick (vs113 sim 0:00-33:29: 12,792 tower weighings, 345,141 raid forecasts, cleared per pick)
    pub tower_inputs: std::cell::RefCell<Option<(u64, u64, Vec<(i32, f32)>, f32)>>,
    /// the army tick's run cut short, its passes taken this tick and in the last (and the tick), and the runs cut
    pub army_run: Option<crate::brain::army::ArmyRun>,
    pub army_passes: (i64, i64, i32),
    /// the work the army has weighed, in shares of its time a round (`ARMY_MS`; est/walk.rs adds it, `army_loop` reads it)
    pub army_looks: std::cell::Cell<i64>,
    /// our finished ground fighters (the commander among them) and armed buildings, (place, def) in id order: every
    /// spot's hold walked all we own for them (rs266 39:00 replayed: 766 `spot_held`s on one builder's pick, each over
    /// ~160 units twice). Kept while `world.own_gen` stands
    pub own_lists_cache: std::cell::RefCell<(u64, std::rc::Rc<OwnLists>)>,
    /// a spot's win-back after the first raid this frame, by (spot, ready, raider, held): the mex job's `retake`s and
    /// `raid_by`, the same for every builder
    pub back_cache: memo::Memo<BackKey, (f32, f32)>,
    /// a spot's facts for the extractor pick, by (spot, builder kind, extractor kind), for the update (`MexFacts`): the
    /// same for every builder of a kind, worked out once instead of at each builder's pick (rs275 replayed, 33:00:
    /// `mex=7272/2596` ms/picks a game minute over 226,676 spots). Bounded by the spots and the kinds
    /// and the share held, the raider's speed and when it can come (their bits), kept until a spot news (as the
    /// constructor's spot holds are, `spot_hold_cache`)
    pub mex_facts: memo::Memo<(usize, i32, i32, u32, u32), std::rc::Rc<MexFacts>>,
    /// Who of theirs a raid is counted from, for the frame (`Brain::raid_side`)
    pub raid_side: memo::Memo<(), std::rc::Rc<est::raid::RaidSide>>,
    /// `raid_by`'s part that doesn't read the time asked, by place for the frame: each known armed enemy's walk there,
    /// asked once a time given could hold it. Walked over every
    /// enemy at each call, the commander's round trip at every spot alone was `mex.r.com=421/123239` ms a game minute
    /// (rs275 replayed, 12:00). Bounded by the places asked in one frame
    pub raid_by_base:
        memo::Memo<(u32, u32), std::rc::Rc<est::raid::RaidPlace>>,
    /// a raid's strength against our mix (`raid_strength`), by everything it reads; emptied every frame. Every spot's
    /// hold asked it again for the same raid (rs266 31:00 replayed: `held.en=1739/89374` ms)
    pub en_cache: memo::Memo<EnKey, f32>,
    /// `dps_vs` by (shooter, mix), under the stamp of everything else it reads (their energy income and store, the
    /// group spacing, the shots measured): emptied when the stamp moves. Every spot's retake asked each kind's dps
    /// against the same raid again (rs266 31:00 replayed: `rt.force=19/381` ms of a 45 ms frame)
    pub dps_cache: memo::Memo<(i32, Vec<(i32, u32)>), f32>,
    /// the stamp `dps_cache` turns by: their energy income and store, the group spacing (bits), the shots measured
    pub dps_gen: memo::Gen<(u32, u32, u32, u64)>,
    /// bumped when either side stands otherwise (`group_crowd`): the dps cache's stamp
    pub crowd_gen: u32,
    /// how each kind stands (`Crowd`) from the look that saw the most of it, with how many it saw (`army_start`); one entry a kind
    pub crowd_kept: BTreeMap<i32, (crate::defs::Crowd, usize)>,
    /// The way of each foe in sight through our buildings (`raid_tour`), one for all the spots weighed in an update
    pub tour_cache: memo::Memo<(u32, u32), std::rc::Rc<Vec<econ::Tour>>>,
    /// the way of each foe we see, or saw go, for those spots, each followed as far as a spot had to know (`FoeWay`)
    pub foe_ways: memo::Memo<(), std::rc::Rc<Vec<econ::FoeWay>>>,
    /// what set the last `turn_in`'s time, for the pick's note (`rw=`): the foe's kind, the stop, where it stood, its time there and how it came
    pub turn_hit: std::cell::RefCell<String>,
    /// How a raid comes to each of our buildings, by the raid's reach (`raid_ways`), kept as the behind cache is
    pub raid_way_cache: memo::Memo<u32, std::rc::Rc<Vec<econ::RaidWay>>>,
    /// Their raider's way to each of our buildings, by building id, for the ground kind and the square of their base it was
    /// read from (`raid_paths`): let go when either changes, a building's when it is gone. Bounded by our buildings
    #[allow(clippy::type_complexity)]
    pub raid_path_cache: std::cell::RefCell<(Option<(i32, i32, i32)>, HashMap<i32, Vec<Vec3>>)>,
    /// the frame of the last engine walk (`engine_walk`): one per `WALK_FRAMES`
    pub walk_last: std::cell::Cell<i32>,
    /// the walk a decision waits for (`engine_walk`): move type, from, to, how near the end
    #[allow(clippy::type_complexity)]
    pub walk_want: std::cell::RefCell<Option<(i32, Vec3, Vec3, f32)>>,
    /// the walks read and not yet taken by their asker (`read_walk`), one an end
    #[allow(clippy::type_complexity)]
    pub walk_got: std::cell::RefCell<Vec<((i32, Vec3, Vec3, f32), Vec<Vec3>)>>,
    /// the army's routes by move type and end, each with its walker's half-diagonal (`army_route`); kept like the raid
    /// paths, until a building comes or goes near one (`forget_ground`)
    pub route_cache: std::cell::RefCell<HashMap<(i32, i32, i32), Vec<(f32, Vec<Vec3>, i32)>>>,
    /// The frames the last army tick and this one began: a kept route no pass of either walked on is let go
    pub army_ticks: std::cell::Cell<(i32, i32)>,
    /// each piece's tower fire for the army's walker, by move type and their towers seen (`start::clear_way`): made
    /// again only when a tower of theirs is seen or dies
    pub clear_fire: std::cell::RefCell<Option<(i32, u64, std::rc::Rc<Vec<f32>>)>>,
    /// the fields of least tower fire by move type, target and their towers seen, each with the frame it was last
    /// walked on: let go as the army's routes are, when no pass of this tick or the last used it
    pub clear_fields: std::cell::RefCell<HashMap<(i32, i32, i32, u64), (Option<std::rc::Rc<ground::Clear>>, i32)>>,
    /// `metal_flow` this frame, by the frame and our units' count and finished count
    pub flow_seen: std::cell::Cell<Option<((i32, usize, usize), f32)>>,
    /// what a maker made when last read, the frame it was read, and whether it is settled (kept): see `metal_flow_read`
    pub make_seen: std::cell::RefCell<crate::det::HashMap<i32, (f32, i32, bool)>>,
    /// the converter gadget's `mmUse` when last read, and the frame: read once a team update, the converters' metal is
    /// worked out from it (`metal_flow_read`)
    pub mm_use_seen: std::cell::Cell<(f32, i32)>,
    /// the team's metal income when the extractors' makes were last asked in a stall (`metal_flow_read`)
    pub stall_inc_seen: std::cell::Cell<(u32, i32, i8)>,
    /// the frame our energy began to stall (the engine paid less than was pulled), for `[ANV-STALL]` (the owner's gate,
    /// 2026-12-10: "STALL ENERGY AT ANY POINT DURING THE GAME - GATE FAIL, INSTANT GAME STOP")
    pub e_stall: Option<i32>,
    /// the least energy in store over a team update: (the update, its least so far, the last update's least)
    pub e_low: std::cell::Cell<(i32, f32, f32)>,
    /// The tower job's buildings behind a site (its `behind`), by site, the tower's reach and the raid's reach (their bits):
    /// the buildings whose raid path or raider stand comes into the tower's reach, each with its spot's metal (an
    /// extractor's; 0 for the rest). Geometry only, so kept as long as the
    /// raid paths are, and cleared with them (`forget_ground`) and when a building finishes (its path joins the set).
    /// Asked afresh by every builder for every site, it took 25 s of the tower job's 38 s per game minute at 20:00 on
    /// rs265 (decide: `tower.behind=25270/585933`), with 310 units and 75 Sentries standing
    pub behind_cache: memo::Memo<(u32, u32, u32), std::rc::Rc<(f32, Vec<(i32, f32, f32)>)>>,
    /// the first raid that can stand at home (raid_first), set each update before the builders and the labs weigh
    /// fighters: what a fighter is worth against before any raider of theirs is seen on our side (Brain::raid_value)
    pub raid_home: Vec<(i32, f32)>,
    /// constructor_value per update: (lab def, site x, z, constructor def, at face)
    pub cv_cache: memo::Memo<(i32, i32, i32, i32, u64), std::rc::Rc<Vec<f32>>>,
    /// every constructor kind's stream from one lab (`constructor_streams`), as one answer: a lab's output was weighed
    /// for each job a builder looked at and asked each kind's stream apart (v1a04 replayed, 32:00: `lab.out` 6,206
    /// calls, `lab.cvall` 13,272 lookups for 3,459 streams worked out)
    pub cvs_cache: memo::Memo<(i32, i32, i32, u64), std::rc::Rc<Vec<(i32, std::rc::Rc<Vec<f32>>)>>>,
    /// the inputs of the last constructor value worked out, per (constructor def, at face): the lab line prints them (a
    /// constructor read `armck=8.199` with nothing behind it, dying1 1:06, while the lab made Peewees on one Construction Bot)
    pub cv_note: std::cell::RefCell<std::collections::BTreeMap<(i32, bool), String>>,
    /// the builders of ours whose last job list held no extractor: the lab's forecast does not hand them the open
    /// spots (`cv_value`); kept by `jobs_of`, bounded by the builders alive
    pub no_spot: std::cell::RefCell<BTreeSet<i32>>,
    /// a builder's least bad extractor where every spot was a loss, per (builder, kind), until the spots' news
    /// (`Forget::SpotNews`): the spot's index, the pick, and its row for the price (`job_mex`)
    pub spots_lost: memo::Memo<(i32, i32), (usize, crate::brain::econ::Pick, (f32, f32, f32, f32))>,
    /// the wrecks and rocks the builders' last wreck search was told of (`reclaim_best`), with the place it asked round and
    /// how far: a wreck worker the lab weighs (`wreck_stream`) reads these, no question of its own. Bounded by the engine's
    /// feature ids in that answer
    pub feats_known: std::cell::RefCell<(Vec<i32>, Vec3, f32)>,
    /// the map's own rocks and trees: the first wreck list that covers the whole map (`read_wrecks`, before the
    /// first builder's pick), kept for the game - a fact of the map a player reads at a look, what a lab's constructors
    /// could reclaim (`reclaim_fills`). No question of its own: one reclaimed is read gone from its kept share
    /// (`feature_kept`), and wrecks come through `feats_known`
    pub map_feats: std::cell::RefCell<Vec<i32>>,
    pub map_feats_read: std::cell::Cell<bool>,
    /// Each wreck the looks have shown since the map's own features were read, in the order it was first seen: what falls in the
    /// time ahead is told from it (`econ::more_wrecks`). One gone and older than a horizon is let go (`read_wrecks`)
    pub fallen: std::cell::RefCell<Vec<econ::Wreck>>,
    /// Wrecks we knew that a later look covering their place found gone (reclaimed, raised, burnt out): the only way a
    /// wreck opens ground. A site search that found none is kept until our base or this changes (`Brain::site`)
    pub wrecks_gone: std::cell::Cell<u64>,
    pub feats_frame: std::cell::Cell<i32>,
    /// the spots an extractor def can take this frame, with what ours there extracts now (0 for a free spot) and
    /// the seconds until an ally would take it: the same for every constructor and lab site, found once instead of on
    /// every walk
    pub cv_open: memo::Memo<i32, std::rc::Rc<Vec<(usize, f32, f32)>>>,
    /// the metal spots our allies' builders are on their way to, at the last world read (`Brain::read_trips`)
    pub ally_trips: Vec<Vec3>,
    /// our allies' fighters as the clumps they stand in, and their armed buildings: (where, kind[, how many]), as last
    /// told and seen (`read_guards`)
    pub ally_clumps: Vec<(Vec3, i32, u32)>,
    pub ally_towers: Vec<(Vec3, i32)>,
    /// how deadly the way is for our side's builders, by where it leads: on the ground, in the air (`read_walks`)
    pub way_deaths: [team::WayDeaths; 2],
    /// how long our side's builders lived on their jobs, by how far out those were (`builder_life`, `read_walks`)
    pub fates: team::Fates,
    /// how often raids take our buildings, against the fight each was told (`Raids::stands`)
    pub raids: est::hold::Raids,
    /// the builders on their way to a job: since which frame, the walk's seconds, where to, the chance told that it dies
    /// and how far out it set out (`sets_out`, `walk_over`)
    pub walking: BTreeMap<i32, (i32, f32, Vec3, f32, f32)>,
    /// when an ally would take each spot itself (`econ::ally_shares`), by the extractors and starts it was worked out for
    pub ally_spots: std::cell::RefCell<(Vec<(i32, i32)>, std::rc::Rc<Vec<f32>>)>,
    /// per frame: one more of a fighter def, at its own cost, against the army as seen this frame (`fighter_value`)
    pub fighter_vals: memo::Memo<i32, f32>,
    /// when the armies meet, this frame's (`Brain::meet_secs`)
    pub meet_kept: memo::Memo<(), f32>,
    /// `lab_output_value`'s fighters of a metal and energy in a lab's kinds (lab def, metal, energy, metal price, store room, span:
    /// the lab builds no more than the span lets it).
    /// Held for the engine's update (`Forget::Update`), as every decision's weights are: forgotten each frame they were
    /// worked out again for picks a frame apart that act at the same update's end (sim gt_2 15:00: `lab.out=1182/1606`
    /// ms/calls, 570 ms of it these fighters' forces; `lab.split` 3,562 misses a game minute, over the 2,160 a part)
    pub fight_of_cache: memo::Memo<(i32, u32, u32, u32, u32, u32), (f32, i32)>,
    /// the lab kind the plan chose for the first lab site (its def) and the enemy kinds it was chosen against
    /// (`their_kinds_sig`): kept until a kind of theirs is seen that was not, so the kind is decided once and carried out
    /// (`plan_jobs`' lab-kind trial, `job_lab`)
    pub lab_kind: std::cell::Cell<Option<(i32, u64)>>,
    /// (builder, kind of lab) the energy could not pay for when the builder's jobs were last listed (`jobs_of`): in its
    /// order, never the first of it
    pub e_late: std::cell::RefCell<Vec<(i32, i32)>>,
    /// the energy draws this round admitted (`Brain::e_decide`), by unit and kind, for the frame whose forecast was read
    /// without them; bounded by the units that drew this frame
    pub(crate) e_round: std::cell::RefCell<(i32, Vec<(i32, i32, econ::EDraw)>)>,
    /// each standing lab's next unit's draw as its pick read it: from when, what it frees a second, at what power
    /// (`lab_picks`), for command's booking of the unit it gives (`next_phase`); one per lab, dropped with the lab
    pub lab_when: std::cell::RefCell<BTreeMap<i32, (f32, f32, f32)>>,
    /// a fighter kind's force value at a whole count, for the update (`lab_output_value`, `fight_of_cache`)
    pub whole_force_cache: memo::Memo<(i32, i32), (f32, f32)>,
    /// `split_value` per (lab, constructor, fighter, metal, energy, span, jobs), for the update (`fight_of_cache`)
    pub split_cache: memo::Memo<(i32, i32, i32, u32, u32, u32, u32), (f32, usize, usize, i32)>,
    /// The hunts' fights: each side's strength on the other (`force_of`) by `dps_vs`'s stamp and the two lists of kinds
    /// and numbers, kept while in use (`hunt`)
    pub hunt_fights: memo::Memo<((u32, u32, u32, u64), Vec<(i32, u32)>, Vec<(i32, u32)>), (f32, f32)>,
    /// `lab_output_value`'s curve: (lab, site, seconds as a power of two, share of its full draw, metal priced below 1) ->
    /// worth, for the 10 s round (`plant_round`)
    pub lab_out_cache: memo::Memo<(i32, u32, u32, i32, usize, bool), f32>,
    /// Each lab's fighter beside each constructor kind, by the split's own measure (`split_value`), until the news
    pub split_fighter: memo::Memo<(i32, i32), i32>,
    /// When a foe reaches a reclaim stand and when our guns do (`reclaim_best`), by the stand's size and cell, for the
    /// update: kept for one pick alone, the 2 picks of an update asked each stand again (seed 1 of the gate's game
    /// against BARb_det to 22:00, 2026-12-21: minute 21, 148 picks in 78 updates, 2,101 stands; `reclaim.foe` over its
    /// limit in 7-14 minutes of each of the 4 seeds, hf_0-3)
    pub reclaim_reach: memo::Memo<(u32, i32, i32), (f32, f32)>,
    /// A lab kind's search radius about home: four build distances of the farthest-reaching builder kind that can put it
    /// up (a def fact, read once a kind)
    pub lab_reach: std::cell::RefCell<BTreeMap<i32, f32>>,
    /// the last lab split weighed (`lab_output_value`), for the lab's note
    pub split_note: std::cell::RefCell<String>,
    /// the hold of each piece of the map with an open spot, the same from every lab site and lab and for every spot and
    /// extractor in it: `ground::area_of` -> (held, back, won). Worked out again for every site, the lab pick took 40 ms a call on Comet Catcher
    /// Remake (rs264 4:24 `lab=32349/750`), the game at a third of real time
    pub spot_hold_cache: memo::Memo<((i32, i32), u32), SpotHold>,
    /// when their raid can be at a spot (`raid_home`), by the spot, their raid's start and pace: one walk a spot and frame
    /// for every lab and constructor that weighs it (`constructor_value_now`)
    pub spot_raid_cache: memo::Memo<(i32, i32, u32, u32), f32>,
    /// each spot's outcome in a constructor's value (`constructor_value_now`), kept for the pick's update so a cut walk
    /// goes on where it stopped: (lab def, lab x, z, constructor, at face, extractor, spot) -> value, None if passed over
    pub cv_spot_cache: memo::Memo<(i32, i32, i32, i32, u64, i32, usize), Option<(f32, f32, f32)>>,
    /// the enemy force's frame-invariant part and the time it was taken at (army.rs `enemy_ctx`)
    pub met_cache: std::cell::Cell<Option<(f32, army::Force)>>,
    /// When our own best order puts our first lab up, in seconds of the game: the mirror of when theirs can be (econ.rs
    /// `their_first`); the last plan made before our first lab was begun
    pub plan_lab: std::cell::Cell<Option<f32>>,
    /// The seconds our best order walks before its lab is up, set with `plan_lab`: the mirror of how far their commander
    /// walks from its start before it lays theirs (`their_lab_walk`)
    pub plan_walk: std::cell::Cell<Option<f32>>,
    /// the frame `plan_lab` was first set: the plan made then was weighed with no clock of theirs (`Plan::blind`)
    pub plan_lab_first: std::cell::Cell<Option<i32>>,
    /// the pace (metal a second) our last plan's lab made fighters at: their lab's after their first fighter, as their
    /// clock is ours (the order search's `their_pace`)
    pub plan_pace: std::cell::Cell<Option<f32>>,
    /// our own army as that plan forecasts it: (the game second its lab turns to fighters, the metal a second it makes them
    /// at, the metal a second our standing labs make, the game second the plan was made), what a spot's hold counts against
    /// their raid when it comes (`plan_held`), as the plan's own `kept_of` does
    pub plan_army: std::cell::Cell<Option<(f32, f32, f32, f32)>>,
    /// the constructors our labs were given since that forecast's plan: (the game second begun, the seconds it takes its lab,
    /// that lab's share of our labs). No fighter is made in them (`est::hold::army_by`). Those done before the forecast in
    /// force was made are dropped as the next is given, so it holds no more than one plan's constructors
    pub plan_cons: std::cell::RefCell<Vec<(f32, f32, f32)>>,
    /// their commander's route from where we read their start (`their_com_route`), kept for that start
    pub their_route: std::cell::RefCell<Option<(Vec3, Route)>>,
    /// the walks between two places of the start model's routes (unit kind, place, place -> seconds): the places are the
    /// map's spots and Tidal sites, so it holds at most their number squared per commander kind
    pub route_walks: memo::Memo<(i32, u32, u32), f32>,
    /// the start's walks from each candidate to its places, by builder kind (`start::walks_from`): bounded by the
    /// candidates of the boxes
    pub start_walks: memo::Memo<(i32, i32, i32, i32), std::rc::Rc<Vec<f32>>>,
    /// how far the map is for a unit kind (`start::map_reach`), by kind, side and that side's start (theirs moves as we come
    /// to know it: a few places a game): the mean seconds from the start to the metal spots and the
    /// share of them it reaches, a fact of the map and the kind, kept for the game
    pub map_reach: memo::Memo<(i32, bool, i32, i32), (f32, f32)>,
    /// The share of the map each kind gets its guns to (`start::map_share`)
    pub map_share: memo::Memo<(i32, bool, i32, i32), f32>,
    /// what each commander kind builds on the way in the start model (`start::places`), made once from fixed facts: one
    /// entry a commander kind
    pub places_kept: memo::Memo<i32, std::rc::Rc<(Vec<start::Item>, f32)>>,
    /// The ground, read once when a walk first needs it (`walk_len`): the slope map, the water depth, the move types
    pub ground: std::cell::OnceCell<ground::Ground>,
    /// each move type's pieces (`ground::Coarse`), made once: the ground has no building at the start
    pub coarse: memo::Memo<i32, Option<std::rc::Rc<ground::Coarse>>>,
    /// the fields from the walks' starts, by (move type, square), for the update they were made in: the start's
    /// reasoning walks from one place to all it weighs, then moves on (see `walk_len`)
    pub coarse_fields: memo::Memo<(i32, u32), Option<std::rc::Rc<(Vec<u32>, Vec<f32>)>>>,
    pub enemy_cache: std::cell::RefCell<Option<(f32, std::rc::Rc<army::EnemyCtx>)>>,
    /// the frame our first lab was begun, kept once it is gone (`labs_since`)
    pub first_lab: Option<i32>,
    /// when anything out of their advanced lab (or the lab) was first seen or heard (seconds; infinite until then): from
    /// it their income counts their extractors upgraded
    pub their_t2_at: std::cell::Cell<f32>,
    pub force_cache: std::cell::RefCell<Option<(i32, std::rc::Rc<army::ForceCtx>)>>,
    /// their metal income as read from their extractors seen (at least ours), and its sum over the game
    pub their_m_inc: f32,
    /// what `their_m_inc` was the most of: their extractors seen, their commander's chain of extractors, our own peak
    /// (capped by the spots free to them); then the walker seconds (`their_spent_s`) and the least pace that paid for
    /// what we have seen of theirs; logged as `inc=x(seen= com= floor= spent= shown=)`
    pub their_inc_parts: [f32; 5],
    /// the walker seconds their known buildings took off the commander's chain (`spent=` in the income bracket)
    pub their_spent_s: std::cell::Cell<f32>,
    /// our metal in extractors over the game, what their claims are paced by (`est::claims::Pace`)
    pub mex_pace: std::cell::RefCell<est::claims::Pace>,
    /// how eagerly they take spots next to us, fitted to our looks (`est::claims::eager`), and what it was fitted to: the
    /// spots looked at, those seen taken, our pace's steps, their builders known, the spots free to them. Fitted again
    /// when one of these changed
    pub their_eager: std::cell::Cell<(f32, [usize; 5])>,
    /// the spots their chain has claimed by now (`com_chain`): place, the second its extractor is forecast to stand, its
    /// rate. What a player knows of the other side's extractors before seeing them: the ones nearest their start, taken
    /// in the order a builder reaches them. Read by the raid (`raid_party`) as extractors not yet seen, and closed
    /// against where theirs stand (`[ANV-CLAIM]`, `tools/claim_close.py`)
    pub their_claims: std::cell::RefCell<Vec<(Vec3, f32, f32)>>,
    /// how many players the other side has (the start script), at least one: each walks from their own start
    /// (`their_homes`)
    pub their_n: usize,
    /// ...and who they are
    pub their_teams: Vec<i32>,
    /// the enemy players whose Commander we saw die: the last one's death ends their side (`their_com_takes`)
    pub coms_dead: BTreeSet<i32>,
    /// how far from its spot an extractor still mines it (`Game::extractor_radius`, a map fact read once)
    pub mine_r: f32,
    /// how many claims were logged last (`[ANV-CLAIM]`, told when that changes)
    pub claims_told: usize,
    pub their_income_total: f32,
    /// the metal we have earned over the game, counted as theirs is: what our share in fighters is taken of (`enemy_ctx`)
    pub our_income_total: f32,
    /// the most our extractors and commander have yielded at once
    pub our_peak_inc: f32,
    /// metal income now (/s)
    pub m_inc: f32,
    /// metal in the store at the start: both sides begin with it
    pub start_m: f32,
    /// the frame our commander last fired its D-gun
    pub dgun_at: i32,
    /// the foe its last D-gun order was given at (`dgun`: weighed again while the order waits)
    pub dgun_on: i32,
    /// the energy store a team holds by the game's setup, apart from its units' (our store less our units' storages,
    /// read once: the same for both teams, a fact a player knows)
    pub e_sto_base: Option<f32>,
    /// metal value of the labs we finished (spent, and not army)
    pub lab_value: f32,
    /// the planning horizon this slow update (s)
    pub h: f32,
    /// game seconds at the last update
    pub now: f32,
    /// factory -> (frame its current order was given, the unit ordered)
    /// lab -> (frame, unit ordered, what one metal put into it turns into)
    pub fac_order: BTreeMap<i32, (i32, i32, f32)>,
    /// lab -> its next unit, queued behind the one in its yard (as `fac_order`, which it becomes when that one is done):
    /// chosen once the lab has begun the one before (`factories`), so the forecast holds its draw a unit ahead
    pub fac_next: BTreeMap<i32, (i32, i32, f32)>,
    /// the builders and labs we set on BAR's low build priority (`Brain::priorities`): they build only from what the high
    /// ones leave
    pub low: std::collections::BTreeSet<i32>,
    /// The labs whose unit was given at a pace below their own power, the only one the energy pays (`Brain::e_unit`), and
    /// that power: on low until the next unit is given. And the builders putting up a lab so (`Brain::e_frame`), until their
    /// next order
    pub paced: BTreeMap<i32, f32>,
    /// each builder's and lab's work at the switch's last decision (`Brain::priorities`): unit, the kind it builds, the
    /// frame or lab it works. A unit's switch is decided again only when its entry changes
    pub prio_key: Option<Vec<(i32, i32, i64)>>,
    /// The builders and labs that run first, what each draws a second, metal and energy, and its worth per metal, as last decided
    /// (`Brain::priorities`): what a new job finds ahead of it (`Brain::first_secs`)
    pub high: Vec<(i32, [f32; 2], f32)>,
    /// and the work given and not begun, which will draw once its builder is there (`Brain::over_first`)
    pub coming: Vec<(i32, [f32; 2], f32)>,
    /// a frame or a lab's unit was begun since the switch was last decided: it draws from now (`Brain::priorities`)
    pub prio_due: Option<crate::cause::Cause>,
    /// When we last looked whether an ally can use what our jobs leave over (`Brain::share`)
    pub shared_at: Option<i32>,
    /// whether we are the one of our side that grows while the others guard it (`team::grows`)
    pub grower: bool,
    /// the seconds our guards' plans look ahead, while we grow (`horizon`); none for a guard
    pub guard_h: f32,
    /// the base of the one of us who grows, and how many guard it, ours among them (`raid_ctx`); none for it
    pub guarded: Option<(Vec3, f32)>,
    /// the energy a second our allies' plans miss, as they last told (`team::needs`)
    pub allies_lack_e: f32,
    /// Our part in our side now (`team::part`): "grows" or "arms", which makes units; by how much our side holds their army, and the metal of fighters
    /// we can still make before it is here
    pub role: &'static str,
    /// The part a teammate asked of us in chat (`on_message`): to grow, to make units, or none: as the side decides
    pub asked_part: Option<bool>,
    pub hold_margin: f32,
    /// the same at the end of all we plan for (`h`), both sides' whole income put into fighters till then
    pub hold_later: f32,
    pub can_make: f32,
    /// The energy a second our allies send us (`team::streams`): income in our forecast
    pub given_e: f32,
    /// What we send a second: ally, energy, its store (`stream_on`); down to this much of ours, last sent at this frame
    pub giving: Vec<(i32, f32, f32)>,
    pub give_floor: f32,
    pub streamed_at: Option<i32>,
    /// when the side's energy decision last turned something down (`e_decide`)
    pub(crate) e_short_at: std::cell::Cell<Option<i32>>,
    /// Our allies' labs and what they ask of ours, as last read (`Brain::read_labs`)
    pub ally_labs: Vec<team::AllyLab>,
    /// The kinds of our own labs under way as last told to our allies, to log each change once (`Brain::tell_labs`)
    pub told_coming: Vec<i32>,
    pub ally_orders: Vec<team::Order>,
    /// what each ally would order of a lab of the tier above, had one of us one: worth, metal (`asked_of`)
    pub ally_wishes: Vec<(f32, f32)>,
    /// lab of ours -> the allies it builds a constructor for, and which: in its yard, then behind it (`team::taken`)
    pub for_ally: BTreeMap<i32, Vec<(i32, i32)>>,
    /// the constructor we asked an ally's lab for, and the metal and energy still owed to its team
    pub bought: Option<team::Order>,
    pub owed: Option<(i32, [f32; 2])>,
    /// what of it goes out a second while it is among the work that runs first (`Brain::priorities`), and when the last
    /// part went (`Brain::pay_on`)
    pub paying: Option<[f32; 2]>,
    pub paid_at: Option<i32>,
    /// what was left to pay, to which team and for which kind, of an order taken back (`team::due`)
    pub part_paid: Option<(i32, i32, [f32; 2])>,
    /// lab -> (the unit it builds now, the frame its last unit was done or -1, the frames between a unit done and the
    /// next begun summed, how many): the lab's gap between units, measured from its own units' events (`on_created`,
    /// `on_finished`); the economy model draws a lab and its helpers only while a unit is under way (`sim_state_ix`).
    /// The lab's own slow update and its yard: a unit begins once the last one has left the build square, at the lab's
    /// next slow update (Recoil `CFactory::StartBuild`). Bounded by the labs we own
    pub lab_gap: BTreeMap<i32, (i32, i32, f32, f32)>,
    /// each lab's unit proposed and the raid worth it was bought for (`our_raid_one`), booked when the lab begins it
    /// (`prey_bought`); one per lab
    pub lab_prey: BTreeMap<i32, (i32, f32)>,
    /// each builder sent to help a lab over a job of its own: the frame the help was given to end at, when the job is
    /// begun (`assist_lab` weighs it again only for the seconds left); one per builder
    pub help_end: BTreeMap<i32, i32>,
    /// each builder a help counted on to take the job it put off (`LabHelp::taker`): the frame that help ends, till when
    /// it is given no help of its own (`assist_lab`); one per builder
    pub counted_on: BTreeMap<i32, i32>,
    /// each builder walking to its job while the side's energy holds the job (`walk_held`): the site, so the walk is sent
    /// once and not at every pick that holds it again; one per builder, gone with the next order its plan gives it
    pub held_walk: BTreeMap<i32, Vec3>,
    /// lab -> (how many units it has made, their metal, energy and build seconds summed), from its own units' events
    /// (`on_finished`): what it draws past the units it is known to make, in the forecast (`sim_state_ix`)
    pub lab_made: BTreeMap<i32, (f32, f32, f32, f32)>,
    /// per lab left idle, the best pick it was logged with (none of its picks worth its cost)
    pub fac_idle: BTreeMap<i32, i32>,
    /// labs being eaten (reclaimed) -> the frame it began: a lab none of whose units is worth its cost is metal standing
    /// idle (owner, 2026-12-06: "there should never be an idle lab. if it is idle, it should be eaten and repurposed")
    pub eating: BTreeMap<i32, i32>,
    /// builders given a reclaim of something being eaten, until it is gone
    pub eaters: std::collections::BTreeSet<i32>,
    /// each construction turret's standing orders: the lab it guards (0: none), its fight order behind (`give_due`)
    pub turret_base: std::collections::BTreeMap<i32, i32>,
    /// the units the last lab asked could not pay the energy of, each with the energy short (`lab_picks`)
    pub lab_short: std::cell::RefCell<Vec<(i32, f32)>>,
    /// planned buildings not yet placed (def, pos, builder) to keep two builders off one site
    pub claims: Vec<(i32, Vec3, i32)>,
    /// their nukes that landed on ours (weapon -> the frame it first did), kept until a launcher of it is killed: one
    /// fired from the dark fires again (`jobs::antinuke`; v1a66: the unseen Apocalypse's blasts at 33:07 and 36:07).
    /// Bounded by the nuke weapons there are
    pub nuked: BTreeMap<i32, i32>,
    /// the first nuke they could have (weapon, frame), worked out at this many kinds of theirs seen (`jobs::antinuke`)
    pub nuke_could_note: std::cell::Cell<Option<(usize, Option<(i32, i32)>)>>,
    /// idle builders waiting to weigh their jobs, one a frame (`pick_next`), with the job frame they were queued at
    pub pick_queue: std::collections::VecDeque<(i32, i32)>,
    /// the round's first half: each free builder's jobs are priced and handed up (`offers`), none given yet (`next_phase`)
    pub gathering: bool,
    /// builder -> the jobs it was priced this round, waiting for command's split (`split`), then for its turn (`pick_next`)
    pub offers: BTreeMap<i32, command::Offer>,
    /// builder -> the kinds of building command's last split gave it: an economy order of another kind is a breach
    /// (`planned_build`). Holds no more than our builders
    pub shares: BTreeMap<i32, std::collections::BTreeSet<i32>>,
    /// builders whose first choice went to another in the split: priced again once that one is booked (`next_phase`)
    pub again: Vec<i32>,
    /// a builder was given its work since the offers were priced: what a share draws is asked again (`pick_next`)
    pub booked: bool,
    /// Whether the round now prices one builder alone, after its first split (`next_phase`)
    pub alone: bool,
    /// the units the plants' part proposes this round, (plant, where, unit): command gives them (`next_phase`)
    pub proposed: Vec<(i32, Vec3, i32)>,
    /// the round still has the plants to decide (`next_phase`): they choose on the jobs its builders were priced
    pub plants_due: bool,
    /// builders whose last weighing found nothing to take or help, and the frame of it: they wait their turn as helpers do
    pub found_nothing: BTreeMap<i32, i32>,
    /// helpers whose lab finished the unit they were weighed for: weighed again first of the helpers (`builders`)
    pub help_due: BTreeSet<i32>,
    /// lab -> the constructor command gave it this round, not yet begun (`next_phase` puts it in, the lab's unit begun
    /// takes it out, `on_created`): its help is weighed before the lab has a frame in its yard (`assist_lab`). At most one
    /// a lab of ours
    pub lab_given: BTreeMap<i32, i32>,
    /// builders whose plan stepped to its next job in this round, the job's order held to the split (`follow_plan`): the
    /// constructor a plant is given after them is weighed against that job (`help_given`). Cleared as each round begins
    pub plan_stepped: Vec<i32>,
    /// Our units hit and not yet seen whole again (`on_damaged` puts them in; `repair_pick` takes them out once whole or
    /// gone, so it holds no more than our units): what a builder with nothing to do can repair
    pub hurt: std::collections::BTreeSet<i32>,
    /// the last `jobs` answered a decision (`Brain::decided`): its best job is taken whatever its value alone, the
    /// decision having said whether, the search only where
    pub decided_now: std::cell::Cell<bool>,
    /// what the decision being searched answers (`Brain::decided`): the energy gap in metal-eq, the metal gap, the metal
    /// the forecast throws away, and the energy it throws away (in energy); all 0 for their tier. The two gaps are kept
    /// apart: added up, a Fusion Reactor was credited with the metal short (`gap_answered`). A spend that loses
    /// more than the gap and the part of the throw its own cost takes is no answer to it (`Brain::jobs`)
    pub thrown_now: std::cell::Cell<(f32, f32, f32, f32)>,
    /// the metal each extractor priced in this search brings in before it is lost, by its kind and spot (`job_mex`): as
    /// much of a metal gap as it closes (`jobs`). Begun again at each search (`jobs_of`)
    pub mex_brings: std::cell::RefCell<Vec<(i32, Vec3, f32)>>,
    /// the pick's only job is a decision carried out below nothing (`jobs`): nothing weighed against its value outbids it
    pub carried_now: std::cell::Cell<bool>,
    /// the decision being searched is energy short and its best job makes energy (`jobs`): what draws energy beside it
    /// (a lab helped, `assist_lab`) takes only the energy nothing else draws, not a share of the answer's
    pub answering_e: std::cell::Cell<bool>,
    /// buildings a decision named that found no job, with what they were weighed against (the enemies known: `enemy_gen`;
    /// our units: their count): not named again till either changes. Asked again with nothing changed, a tower where no
    /// raid reached was searched 1,936 times in 60 minutes and found nothing 1,980 times (sim dec60: tower 3.6 s of 4.8 s)
    pub no_job: std::cell::RefCell<BTreeMap<(i32, i32), (u64, usize)>>,
    /// bumped when a building or a builder of ours is begun, finished or lost, or any unit of ours is lost: what a
    /// builder's pick can take, help or claim (a fighter finished changes none of it)
    pub base_gen: u64,
    /// bumped when what the tower sites are weighed on changes (`engine::base_changed`): a building done or lost, an
    /// armed one begun, a fighter or the commander lost. Keyed by `base_gen`, every frame begun or constructor done
    /// weighed every site again (v1a04 replayed 30:00-34:00: 150 weighings in 4 minutes, 24,841 raid forecasts a minute)
    pub tower_gen: u64,
    /// bumped when a fighter of ours or the commander is lost (`engine::base_changed`): who reaches a tower site in time
    /// changed, not its raid or what stands behind it (`tower_site` is kept)
    pub tower_fgen: u64,
    /// Their raiders that have hit a building or a constructor of ours on our side and live, by unit id -> def: what came
    /// behind our front, whatever the forecast says of it (`raid_aimed`: none behind the front). v1a32: Grunt #19409 hit
    /// 9 of ours 6:30-8:29 with every tower site at home weighed on `bare=0 held=1.000`
    pub raiders_hit: est::raid::RaidersHit,
    /// the kind of their last raider that hit ours on our side, living or dead: what the next one is taken to be at a
    /// tower site behind the front (`job_tower`). 98% of the raids before 6:00 were one raider alone (54 raids, sims
    /// cal18_1-16 and cal19_1-16)
    pub raid_last: Option<i32>,
    /// (the buildings of ours each living raider has hit, by raider and building; all such visits so far): how often a
    /// building of ours on our side is come for, which a tower site behind the front is weighed at (`job_tower`)
    pub raid_visits: (BTreeSet<(i32, i32)>, f32),
    /// the damage each of our kinds has landed on each unit of theirs still alive, by their unit: (our kind, hp), booked
    /// into our side's record (`team::traded`) when it dies, and dropped with it or when it is found gone
    pub landed: BTreeMap<i32, Vec<(i32, f32)>>,
    /// each unit of ours whose energy weapon is landing hits: (the frame of its last hit, the energy/s it fires at, its
    /// reload in frames). A shot of an energy weapon takes its cost from the store as it fires (Beamer 6, LLT 20, HLT 75,
    /// Titan 1300), and the forecast had no term for it: sim edbg1 15:21-15:30 our Beamers and LLTs took 1,048 energy in
    /// 85 + 37 shots while the forecast at 15:00 held the store at 2,850 and the truth emptied it by 15:15. Kept from the
    /// hits the engine tells (`on_enemy_damaged`), read as draw while it fires (`eco_read`); bounded by our armed units
    pub firing: BTreeMap<i32, (i32, f32, i32)>,
    /// their raiders by kind: (those a post was sent against, those of them killed). The force a post needs is set by it
    /// (`post_need`): v1a34 sent posts against 31 Fiends and killed 4, 6 Sumos and 0, 3 Arbiters and 0 (55 Grunts
    /// and 49), each of the 4,001 posts forecast as a win
    pub post_book: std::cell::RefCell<BTreeMap<i32, (BTreeSet<i32>, f32)>>,
    /// each tower site's raid and what stands behind it, by (tower kind, site): kept while their raiders
    /// that hit ours (`raid_gen`) are the same. A building of ours that comes or goes lets go of the sites whose list behind them changed
    /// (`patch_behind`); the sites at the front, whose raid is the forecast, go at every change (`tower_inputs`)
    pub tower_site: std::cell::RefCell<crate::det::HashMap<(i32, u32, u32), std::rc::Rc<TowerSite>>>,
    /// the `raid_gen` the kept sites were weighed at
    pub tower_site_raid: std::cell::Cell<u64>,
    /// the kinds of the raid behind our front the kept sites were weighed against (`behind_raid`): those sites go when
    /// they change, not with each raider's hit or death
    pub tower_site_kinds: std::cell::RefCell<Vec<i32>>,
    /// the sites behind our front weighed against the kinds before the last change, and those kinds: put back when the
    /// raid behind turns back to them, let go at the next change. Each change let them go, and the kinds behind flipped
    /// to Pawns and back, none and back: 6 changes in minute 12 threw away 1,855 sites, two of three of every drop, each
    /// weighed again (the gate's game in memory against BARb_det, seed 0, 2026-12-21: `tower.raid` 2,844 a game
    /// minute, the lean stop on all 4 seeds). Their raid hangs on the kinds alone (`behind`), so the sites put aside are
    /// let go with the same news as the kept ones: what stands behind them (`patch_behind`), a lead crossing the front,
    /// their base (`raid_ways`)
    pub tower_site_was: std::cell::RefCell<(Vec<i32>, crate::det::HashMap<(i32, u32, u32), std::rc::Rc<TowerSite>>)>,
    /// bumped when a raider of theirs first hits what doesn't fight back, or one that did dies (`raiders_hit`)
    pub raid_gen: u64,
    /// what a helper's (or a builder that found nothing's) last weighing read (`pick_key`): it is weighed again when that
    /// changed, not at every slow update (gate14 replayed, minute 22: the commander assisting, weighed every 15 frames,
    /// each weighing every wreck again: `Feature_getReclaimLeft@reclaim.weigh` 10,231 of 10,231 asked again)
    /// the key each builder was weighed on, the claims it saw then and the frame (`follow_plan`'s caller; `help_stands`)
    pub weighed_on: BTreeMap<i32, (PickKey, Vec<(i32, Vec3, i32)>, i32)>,
    /// the frame the world was last read (`world.refresh`): the memos of a pass (`memo::Forget::Frame`) hold while the world they
    /// read stands, so the builders weighed one a frame after a slow update share them as they did weighed together
    pub epoch: i32,
    /// armed builders gone to a building of ours under fire (econ::rescue_target): builder -> the value a second of its
    /// time made at the job it left, the price of every further second there, and the raiders on that building
    /// the rescuer's rate, the foes it saves the building from, and the order it was last given (the raider it attacks, or
    /// the place it walks to): an order already under way is not given again
    pub rescue: BTreeMap<i32, (f32, Vec<i32>, Option<(Option<i32>, Vec3)>)>,
    /// rescuer -> the frame of its last rescue order: changed or dropped only where its minute has room (`Game::order_room`);
    /// `job_frame` moves at every look
    pub rescue_at: BTreeMap<i32, i32>,
    /// builder -> the generator it goes on to build where it now reclaims smaller ones (`clears`)
    pub clearing: BTreeMap<i32, econ::Pick>,
    /// builder -> the job its plan put after the one it was given (def, site): taken next unless gone (econ, the order)
    pub plan_next: BTreeMap<i32, (i32, Vec3)>,
    /// A plan let go: why, and the job it would have issued next (def, site). The full pick that follows says whether it
    /// chose that job anyway (`[ANV-PLAN] ... replanned`): the feedback on whether a reason to let a plan go changes the
    /// builder's next job. One per builder, taken by its next pick
    pub plan_was: BTreeMap<i32, (String, i32, Vec3)>,
    /// builder -> the rest of the order its last full pick chose (econ::follow_plan): followed while nothing it rests on
    /// changed, as a player keeps a build order until something happens. Bounded by our builders
    pub plans: BTreeMap<i32, crate::brain::econ::Plan>,
    /// the wrecks a builder was sent to reclaim, in its queue's order (the first is its `Job::Reclaim`): taken, for the
    /// others; let go at its next pick
    pub reclaim_queue: BTreeMap<i32, Vec<Vec3>>,
    /// what each builder's reclaim order brings: (the frame it was sent, its walk to the first wreck in seconds, the
    /// seconds its wrecks take it, their metal), read by the forecast as metal coming (`sim_state`, `Flow::makes_m`).
    /// Bounded by our builders
    pub reclaim_gives: BTreeMap<i32, (i32, f32, f32, f32)>,
    /// of those, the wrecks it raises (place, feature): a raise draws energy (the unit's energy x the mod's factor over the
    /// raise's seconds) that the economy and its forecast count. Kept and let go with `reclaim_queue`
    pub raising: BTreeMap<i32, Vec<(Vec3, i32)>>,
    /// where a threatened unit was sent out of reach (`[ANV-SAFE] leave`): kept while it is still out of every foe's reach
    /// - and whether it is only a step out of reach, no cover (`out_of_reach`)
    pub leave_to: BTreeMap<i32, (Vec3, i32, bool)>,
    /// the foes a unit of ours last walked out of, each with its hp then: the rescue does not send the unit back at
    /// one of them while all still live unhurt (`rescue_target`); ended by a fight or a stay of safety's, or the unit gone
    pub left_foes: BTreeMap<i32, Vec<(i32, f32)>>,
    /// raiders faster than the builder that went after them, seen to leave a rescue alive out of its reach: each one
    /// runs from what comes for it rather than stand in its reach, so the rescue no longer counts on its staying
    /// (`rescue_target`). Set when a rescue ends (`[ANV-RESCUE] ran`), let go when the raider dies
    pub ran: std::collections::BTreeSet<i32>,
    /// A raider read as coming for a builder by its heading (`threat`), still to be shown right or wrong: by (builder,
    /// raider), the frame by which it is to be in reach (the builder's walk to cover from then, the claim the leave rests
    /// on), where the builder stood, the raider's reach, and the lead's class (whole powers of two of its seconds)
    pub threat_fc: std::cell::RefCell<BTreeMap<(i32, i32), (i32, Vec3, f32, usize)>>,
    /// those forecasts as they turned out, by lead class: (came into reach, all). What a leave on a forecast is weighed by
    pub threat_hits: std::cell::RefCell<[(u32, u32); 16]>,
    /// bumped by what makes every builder's plan stale: a building or builder of ours lost or hit, a lab done
    /// builders whose plan a building lost made stale (`on_destroyed`): one with a job on its ground, and the nearest
    pub plan_lost: std::collections::BTreeSet<i32>,
    /// the orders the events since the last round call for, in the order they came: the round gives them
    /// (`give_due`), an event's handler never does. Emptied each round
    pub due: Vec<Due>,
    /// builders weighed again for a threat, with the foes it was (`pick_all`): a new set is news to its job, the same is not
    pub threat_weighed: BTreeMap<i32, Vec<i32>>,
    /// units told idle with an order of ours on its way: the order before's idle, or that order's own, done as soon as it
    /// arrived (unit -> the frame that order was sent). A second idle for the same one is its own (`on_idle`); after one
    /// alone, which it was is known once the order has arrived (`idle_late`)
    /// - with the event that told it: told apart only once the wait is over, that event is the cause of the pass that does
    /// it (`on_frame_in`). Left to the next pass any event woke, the Construction Bot #1140's reclaim, over within the
    /// wait, was told apart by none: nothing else happened for 73 frames (sim vu6 f=13217-13290, the idle stop at 7:23)
    pub idle_kept: BTreeMap<i32, (i32, Option<crate::cause::Cause>)>,
    /// the frame each unit's queue was last told empty with no order of ours on its way: every order sent before it is
    /// done (`on_idle`)
    pub idle_at: BTreeMap<i32, i32>,
    /// units that landed a hit since the last world read and whose range grows with it (`range_grew`, `read_ranges`)
    range_ask: BTreeSet<i32>,
    /// labs done (unit, frame), kept while a plan made before them stands (`Plan::labs_due`)
    pub labs_done: Vec<(i32, i32)>,
    /// bumped when a wreck can have appeared (a unit of ours or theirs died): a plan followed then looks at wrecks again
    pub wreck_gen: u64,
    /// builder -> the extractor site it was building when safety walked it out (econ::safety): still the spot it is
    /// taking, so the army's front stays there until the builder gets its next job (army, the front)
    pub leave_claim: BTreeMap<i32, Vec3>,
    /// a walking builder's closest distance to its site so far: (site, distance, frame it got there)
    /// and, once it was late, how long the engine's own way round our buildings was (`way_left`), which times it since
    pub walk_best: BTreeMap<i32, (Vec3, f32, i32, Option<f32>)>,
    /// sites a builder of a move type walked at and never got closer to, from anywhere or from where it stood wedged
    pub no_reach: Vec<est::walk::NoWay>,
    /// ground builders of ours are shut in on (`pen_of`): from there only what is in reach of it is a job (`can_work`).
    /// Let go with `no_reach`, when a building goes
    pub pens: Vec<site::Pen>,
    /// builder -> the foes its safety fight took on, each with its distance when the fight began (econ::safety)
    pub engaged: BTreeMap<i32, Vec<(i32, f32)>>,
    /// build orders watched frame by frame until they are held or let go: (builder, frame, def, place, held yet)
    /// (unit, frame sent, def, where, held, frame resent or 0), and the walk sent behind each resend, by unit
    pub order_watch: Vec<(i32, i32, i32, Vec3, bool, i32)>,
    pub order_witness: BTreeMap<i32, Vec3>,
    /// The loop is driven by events, never by the clock (owner, 2026-12-07: "The whole loop becomes event-driven. Nothing
    /// runs per frame"; 2026-12-12: "implement the work done only on events"). `dirty`: an engine event came since the
    /// last pass; the pass runs at the slow update's frame after it, and at no other
    pub dirty: bool,
    /// an event came since the army last decided
    pub army_dirty: bool,
    /// where each enemy in sight or on radar stood when the army last decided, and how far it may walk before the army
    /// decides again (`army_moved`); the frame of its last round, and the enemy the last world read found past it
    pub army_seen: BTreeMap<i32, (Vec3, f32)>,
    pub army_round: i32,
    pub army_walked: Option<(i32, f32, f32)>,
    /// the engine event that last woke the army, by its topic number (the `[ANV-HOLD]` line's `why`)
    pub army_why: i32,
    /// what the events since the last pass can have changed: the economy (a unit of ours begun, finished or lost, a
    /// builder or lab done with its order) or the fight (damage, an enemy seen or lost, a fighter done with its order).
    /// A pass decides only the parts whose inputs moved
    pub econ_dirty: bool,
    pub combat_dirty: bool,
    /// the frame of the last pass: what the pass integrates over (`their_income_total`) spans the time since
    pub last_pass: i32,
    /// (def, site, how far about it the game's rule reads) the game refused twice (`order_fate`): a rule about the place, so no builder is offered it until a
    /// building comes or goes there (`forget_ground`). Kept per builder, each builder asked in turn: one Advanced Extractor
    /// at (672,4096) 16 times, 276 of 341 refusals at a place already refused (runs/cortape, Cortex, 40 min)
    pub refused: std::cell::RefCell<Vec<(i32, Vec3, f32)>>,
    /// (site, killer) of each frame of ours an enemy killed: no job there while that enemy is alive and not seen
    /// outside its reach of the site (`jobs_of`). The frame went up again under it each time the builder picked
    /// (the in-memory gate game, 20:56-21:03: an Extractor at (1888,1760) ordered five times in seven seconds, each
    /// frame killed within a second by the same unit, `v=556..810`). Bounded by the enemies alive
    pub frame_killed: Vec<(Vec3, i32)>,
    /// the frames of ours shot down by a gun we did not see, and where it can stand (`FrameDark`): their ground is
    /// no site until we have looked there (`killed_site`). One per site; each ends in `update_ghosts`
    pub frame_dark: Vec<FrameDark>,
    /// the send frame of the latest order seen landed: every order sent before it has landed too (`order_fate`)
    pub order_heard: i32,
    /// Each builder's build orders that may still show in its queue, oldest first: frame sent, building, site
    /// (`first_sent`). Kept to those sent since the last known landed, and that one
    pub order_sends: std::cell::RefCell<BTreeMap<i32, Vec<(i32, i32, Vec3)>>>,
    /// the longest an order of ours has taken to reach its unit so far (frames)
    pub order_delay: i32,
    /// `order_delay` is only a bound: no look told the order it was read on not yet held within a pass before. Orders are
    /// looked at on each pass an event brings until one is timed to a pass (`answer_orders`), and the frame of the last
    /// such look
    pub order_loose: bool,
    pub order_look: i32,
    pub army: army::Army,
    pub last_check: i32,
    /// this game minute's engine events by topic (`engine::dispatch`), and the engine calls and their time asked while
    /// handling them and the updates (`tape::engine_so_far`): `[ANV-RATE]`, the live page's queries and events a minute
    /// (owner, 2026-12-08: "the most important chart should be queries per minute ... another chart: events per minute")
    pub ev_n: [u32; 32],
    /// each event kind's wall time this minute and its longest single call (ns): what the engine waits on us for, where
    /// `q_ns` counts only the questions (the owner's Comet Catcher game, 2026-12-10: 1-4 s freezes every 150 frames from
    /// 3:43 while `[ANV-TIME]` showed 23 ms at worst)
    pub ev_ns: [u64; 32],
    pub ev_max: [u64; 32],
    pub q_n: u64,
    pub q_ns: u64,
    /// their candidate starts with the value each has for them, best first (start.rs `start_values`)
    pub their_starts: Vec<(f32, Vec3)>,
    /// every building of theirs ever seen (unit id -> where, metal), kept after it dies: where they built tells where
    /// their start is when nothing of theirs is known to stand (gate08: their extractor at (6626,1522) seen at f=9487
    /// and killed; with it forgotten the start fallback sent the army to (7496,5872), 5200 from BARb at (6899,684), for
    /// six minutes). Bounded by what they built. With whether it is a lab: a start looked at with no lab of theirs
    /// near it is not their base
    pub their_built: BTreeMap<i32, (Vec3, f32, bool)>,
    /// the start the fallback chose, by (their buildings seen, looks taken, the labs at the last clear of the looks): weighed
    /// again only when one of them changed
    pub their_pick: Option<((usize, usize, f32), Vec3)>,
    /// which of their starts a look has ruled out and been logged (`[ANV-RULED]`), and the newest look read for it: each
    /// start logged once, each look read once. Bounded by their starts
    pub ruled: (Vec<bool>, i32),
    /// their start box: where their base is, as a player reads the lobby's boxes
    pub their_box: Option<crate::setup::Rect>,
    /// milliseconds spent this minute: world, safety, builders, factories, army (`[ANV-TIME]`)
    pub time_ms: [f64; 5],
    /// this minute's slowest frame (ms) and the frames over the engine's frame time (1000 / FPS ms): a frame the AI holds
    /// longer slows the whole game, and a run of them is the freeze the owner saw (Comet Catcher, two Anarvas, 1 fps)
    pub frame_worst: (f64, u32),
    /// that slowest frame by part (world, safety, builders, factories, army) and its frame number
    pub frame_worst_parts: ([f64; 5], i32),
    /// the timed jobs at this frame's start, and the worst frame's own jobs (ms/calls), most first: which part of a part
    /// made the minute's worst frame (rs266 37:00 replayed: `worst_parts=1/0/0/0/262`, the army, with nothing to say which)
    pub frame_jobs_start: BTreeMap<&'static str, (f64, u32)>,
    pub frame_worst_jobs: String,
    pub frame_looks: ([i64; KINDS], i64),
    pub frame_tape: bool,
    /// runs of hits landing now: (attacker, victim, weapon) -> (victim def, first hit's frame, last hit's frame, damage
    /// so far). A run lasts while the gun stays on that one; it fired a salvo each reload of it, so its salvos are its
    /// length over the reload and one, measured into `Defs::landed` when it ends
    pub shots: crate::det::HashMap<(i32, i32, i32), (i32, i32, i32, f32)>,
    /// our fighters' shots at the target each is set on: unit -> (target, what was fired and what landed)
    pub stint: BTreeMap<i32, (i32, crate::defs::Stint)>,
    /// the Solars of either side closed by the hits we were told of (`defs::Closed`), gone once open: what a hit on one
    /// would have done to it open (`landed_hit`)
    pub closed: crate::det::HashMap<i32, (crate::defs::Shut, crate::defs::Closed)>,
}

/// The commander a faction starts with, from the defs alone (BAR leaves human names empty and the engine does not
/// expose the side's start unit): a root commander - nothing builds it, it is no other's evolution and no variant of
/// another (`i18nfromunit`, `evocomlvl`, `decoyfor`) - whose name shares the most leading letters with the side's
/// name; among equals the one other defs refer back to. The spawned or seen commander replaces it (`learn_commander`).
pub fn commander_of(defs: &Defs, side: &str) -> i32 {
    match defs.com_of.get(&side.to_lowercase()) {
        Some(&c) => c,
        None => commander_in(&defs.all, side),
    }
}

/// The commanders we may be given: ours alone once it is known, else every faction's. A lobby's `Random` faction is drawn
/// as the commanders spawn, and until then the game publishes a stand-in (`dummycom`, game_initial_spawn.lua:151, 581), so
/// nothing can name ours before frame 0. Read as no commander at all, no start was weighed: (0,0) was sent and refused and
/// the game put the commander down itself (the owner's games on Comet Catcher, 2026-12-23, and DSD, 2026-12-22:
/// `ourCom=-`, `sent (0,0) REFUSED`). The first is the one the start is weighed with; the spawned one replaces it
/// (`learn_commander`)
pub fn commanders_to_weigh(all: &[Def], known: i32) -> Vec<i32> {
    if all.iter().any(|d| d.id == known && d.commander) {
        vec![known]
    } else {
        starting_commanders(all)
    }
}

/// Every faction's starting commander: a commander no def builds or evolves into and no stand-in (the tests
/// `commander_in` applies before it matches a side's name)
pub fn starting_commanders(all: &[Def]) -> Vec<i32> {
    let built: crate::det::HashSet<i32> = all.iter().flat_map(|d| d.options.iter().copied()).collect();
    let evolved: crate::det::HashSet<&str> = all.iter().filter_map(|d| d.param("evolution_target")).collect();
    all.iter()
        .filter(|d| d.commander && !built.contains(&d.id) && !evolved.contains(d.name.as_str()))
        .filter(|d| ["i18nfromunit", "evocomlvl", "decoyfor"].iter().all(|k| d.param(k).is_none()))
        .map(|d| d.id)
        .collect()
}

/// The commander of a faction among these defs (name, tags and build lists are enough)
pub fn commander_in(all: &[Def], side: &str) -> i32 {
    let side = side.to_lowercase();
    let built: crate::det::HashSet<i32> = all
        .iter()
        .flat_map(|d| d.options.iter().copied())
        .collect();
    let evolved: crate::det::HashSet<&str> = all
        .iter()
        .filter_map(|d| d.param("evolution_target"))
        .collect();
    let refs = |name: &str| {
        all
            .iter()
            .filter(|d| d.params.values().any(|v| v == name))
            .count()
    };
    let prefix = |name: &str| {
        name.chars()
            .zip(side.chars())
            .take_while(|(a, b)| a == b)
            .count()
    };
    all
        .iter()
        .filter(|d| d.commander && !built.contains(&d.id) && !evolved.contains(d.name.as_str()))
        .filter(|d| {
            ["i18nfromunit", "evocomlvl", "decoyfor"]
                .iter()
                .all(|k| d.param(k).is_none())
        })
        .map(|d| (prefix(&d.name), refs(&d.name), d.id))
        .filter(|&(p, _, _)| p > 0)
        .max()
        .map(|t| t.2)
        .unwrap_or(-1)
}

/// Every def `roots` can make, themselves and through what they make (unit facts: each def's build options), once each
fn tree_of(defs: &Defs, roots: &[i32]) -> Vec<i32> {
    let mut seen: Vec<i32> = roots.to_vec();
    let mut i = 0;
    while i < seen.len() {
        if let Some(d) = defs.get(seen[i]) {
            for &o in &d.options {
                if !seen.contains(&o) {
                    seen.push(o);
                }
            }
        }
        i += 1;
    }
    seen
}

/// What a commander's faction fields in tier 1: its own options and its labs' options.
pub fn t1_of(defs: &Defs, com: i32) -> Vec<i32> {
    let mut t1 = Vec::new();
    if let Some(c) = defs.get(com) {
        for &o in &c.options {
            t1.push(o);
            if let Some(l) = defs.get(o).filter(|d| d.factory) {
                t1.extend(l.options.iter().copied());
            }
        }
    }
    t1.sort();
    t1.dedup();
    t1
}

/// A tower site's part that reads our buildings and their fighters seen, not our fighters (`Brain::tower_site`)
#[derive(Clone)]
pub struct TowerSite {
    /// their lead here when it was weighed, and whether the front was here (`raid_aimed_lead`)
    pub lead: (f32, bool),
    /// its raid is one more like their last raider, none being here now (`Brain::raid_last`): weighed at its chance
    pub next: bool,
    /// the raid's reach, and the buildings behind the site (`behind_cache`): what lets it go (`patch_behind`)
    pub r_raid: f32,
    pub ids: std::rc::Rc<(f32, Vec<(i32, f32, f32)>)>,
    /// what lies behind the stretch of the front line in its reach (`Brain::line_behind`), and the part of it not in `worth`
    pub line: f32,
    pub line_worth: f32,
    pub raid: Vec<(i32, f32)>,
    pub en: f32,
    pub vs_raid: Vec<(i32, f32)>,
    pub worth: f32,
    pub have: crate::brain::army::Force,
    /// the armed buildings of ours in its reach, by kind: what `have` is made of, read again against a raid of the same
    /// kinds and other numbers behind the front
    pub armed: Vec<i32>,
    pub hp: f32,
    pub covered: i32,
    pub stands: Vec<(i32, f32)>,
    pub kind_dps: crate::det::HashMap<i32, f32>,
}

/// Whether a unit is still bound for the place it was last sent to: `near` it, or with an order under way (`busy`), and not `led` by one
/// it guards, which takes it wherever that one goes (v1a266 T2 26:50, `army_go`)
fn still_goes(near: bool, busy: impl FnOnce() -> bool, led: bool) -> bool {
    !led && (near || busy())
}

/// Whether a place `apart` from the one a unit was last sent is that same place, so that no new order is sent: within
/// `reach` of it, and not one that takes it off a place a tower of theirs reaches (`into_fire`). Told by our own gun's
/// reach alone, the commander's fight moved from (1123,804), under a Sentry's 430, to (1064,740), 476 from it, was "the
/// same ground": it walked on into the Sentry and went from 3,487 health to 2,549 (v1a176 f=8775-9015)
fn same_place(apart: f32, reach: f32, into_fire: bool) -> bool {
    apart <= reach && !into_fire
}

/// How far from its last place safety's next one still counts as the same: while the unit walks there, its gun's `reach`
/// for a fight and a `step` for a walk out of fire (`life`); once it is there (`there`), a step for both. A fight's place is
/// chosen at the edge of our reach, so one 100 further on is the one we can shoot from: told by the gun's reach, the
/// commander's next place at a Sentry (1020,918) was the same as (1019,820) where it stood, was never sent, and it stood
/// under the Sentry without a shot till it died (v1a185 f=26085-26590)
fn same_within(reach: f32, step: f32, life: bool, there: bool) -> f32 {
    if life || there { step } else { reach }
}

/// Whether a fight a unit wins waits for room in its minute (`Game::order_room`; `full`: there is none): only over an order
/// still under way, as that room is counted. One with nothing left to do undoes nothing by it. The commander, its walk
/// over and its job cleared by that, was held so for 17 looks under a Sentry (v1a185 f=26145-26400)
pub(crate) fn fight_waits(full: bool, under_way: bool) -> bool {
    full && under_way
}

/// Whether a walk waits for room in the unit's minute (`Game::order_room`; `full`: there is none). One out of fire (`life`)
/// never does: the unit has no later minute if it stays. The commander's was refused from f=9015 to 9180 because two cloak
/// switches, four aims and a stop had used the minute up, and it lost 1,081 health standing there (v1a176). The churn gate
/// counts it as any other order
fn walk_waits(full: bool, life: bool) -> bool {
    full && !life
}

#[cfg(test)]
mod walk_sent_tests {
    use super::*;

    /// v1a176 f=8805: 87 apart, our reach 300, the old place under the Sentry and the new one not: a new order. Opposite:
    /// sim ch6's places 9-80 apart with no tower between them stay one order
    #[test]
    fn a_place_off_a_tower_is_not_the_same_place() {
        assert!(!same_place(87.0, 300.0, true));
        assert!(same_place(80.0, 300.0, false));
        assert!(!same_place(301.0, 300.0, false));
    }

    /// v1a176 f=9015: the minute full, the walk out goes. Opposite: rc4b's fight and job by turns still wait
    #[test]
    fn a_walk_out_of_fire_never_waits() {
        assert!(!walk_waits(true, true));
        assert!(walk_waits(true, false));
        assert!(!walk_waits(false, false));
    }

    /// v1a185 f=26160: at its last place, the next 98 on, reach 300, a step 37: a new order. Opposite: still walking there
    /// (sim ch6's places 9-80 apart), or there and the place within a step, it is the same one
    #[test]
    fn a_fight_place_further_on_is_sent_once_the_last_is_reached() {
        assert!(!same_place(98.0, same_within(300.0, 37.5, false, true), false));
        assert!(same_place(80.0, same_within(300.0, 37.5, false, false), false));
        assert!(same_place(20.0, same_within(300.0, 37.5, false, true), false));
        assert!(!same_place(98.0, same_within(300.0, 37.5, true, false), false));
    }

    /// v1a266 T2 26:50: the Fatboy #508, on a guard, is told to walk on though it stands near its next stop. Opposite: one walking there,
    /// or standing there with no order, is not told again, and one far off with none is
    #[test]
    fn one_that_guards_is_bound_for_no_place() {
        assert!(!still_goes(false, || true, true));
        assert!(!still_goes(true, || true, true));
        assert!(still_goes(false, || true, false));
        assert!(still_goes(true, || false, false));
        assert!(!still_goes(false, || false, false));
    }

    /// v1a185 f=26145-26400: the minute full, nothing under way: the fight goes. Opposite: rc4b's fight and job by turns,
    /// each sent over the other, still wait
    #[test]
    fn a_fight_waits_only_over_an_order_under_way() {
        assert!(!fight_waits(true, false));
        assert!(fight_waits(true, true));
        assert!(!fight_waits(false, true));
    }
}

impl Brain {
    /// Says a line in the game's chat and logs it (`[ANV-CHAT]`, read by the live page). Chat says only the few decisions
    /// a watcher would follow (the greeting, a goal of the army, a bomber run; owner, 2026-12-21: "btw please add chit chat
    /// please"), a raid we can't answer, a big kill or trade and the end of the game. Each line begins with our name: the
    /// engine sends it in the name of the player hosting us (`Setup::allies_hear`), who would seem to have said it. The words are in `remarks`, each event told once. A line of words, never an order: no
    /// unit's queue is touched and the order count (`[ANV-RATE]`) does not see it.
    ///
    /// Who hears it: what is over (an attack closed, a big kill, "gg") and the greeting go to all; what is about to happen
    /// (a goal of the army, a bomber run) and where we need help tell our plan, so only to human allies (owner,
    /// 2026-12-23: remarks in all chat, plans to allies), and to nobody when ally chat would not reach them or would reach the enemy (`Setup::allies_hear`). The log keeps
    /// every line, with who heard it
    pub fn chat(&self, g: &Game, f: i32, to: Hear, msg: &str) {
        let heard = to == Hear::All || self.setup.allies_hear(g.team, g.ally);
        if heard {
            g.say(to, &format!("Anarva: {msg}"));
        }
        let who = match to {
            _ if !heard => "nobody",
            Hear::All => "all",
            Hear::Allies => "allies",
        };
        g.log(&format!("[ANV-CHAT] f={f} to={who} {msg}"));
    }

    /// The truth replaces the estimate: our spawned commander, or theirs once seen.
    pub fn learn_commander(&mut self, def: i32, ours: bool) {
        if !self.def(def).is_some_and(|d| d.commander) {
            return;
        }
        if ours {
            self.our_com = def;
            self.our_coms = vec![def];
        } else if self.their_com != def {
            self.their_com = def;
            self.their_t1 = t1_of(&self.defs, def);
            self.their_all = tree_of(&self.defs, &[def]);
        }
    }

    /// The Brain at the AI's start: the unit defs read once (`Defs::load`) and the fighters' facts logged; the setup,
    /// both commanders, the metal spots (each on its metal) and the Tidal stands read; and their start reasoned
    /// (`[ANV-THEIRSTART]`) before anything is seen
    pub fn new(g: &mut Game) -> Brain {
        let defs = Defs::load(g);
        // where a building can stand is worked out from here on, never asked
        g.sites_load(&defs);
        // the facts of every armed mobile unit, once: a fight's outcome is read against them afterwards (rs091: 4 Levelers
        // killed 27 of ours and lost none, and nothing in the log said what a Leveler is); the towers too (rs177: 700
        // metal of `armdl` at the corner extractor against Grunts, and nothing in the log said what it hits); and every
        // unit that moves, armed or not: a radar dot is read by its speed against all of them (rs188: Construction Vehicles
        // read as Lashers, and no line said how fast a Construction Vehicle is)
        for d in defs
            .all
            .iter()
            .filter(|d| !d.name.is_empty() && (d.is_armed() || d.mobile) && !d.factory)
        {
            // the D-gun too, kept apart in `Def::dgun` (manual, with its energy per shot): rs182's dump showed BARb's
            // commander as two lasers
            let w: Vec<String> = d
                .weapons
                .iter()
                .chain(d.dgun.iter())
                .filter(|w| !w.shield)
                .map(|w| {
                    format!(
                        "{}:{}:r{:.0}:d{:.0}:x{:.0}:t{:.2}:a{:.0}:m{}{}{}",
                        w.name,
                        w.kind,
                        w.range,
                        w.damages.first().copied().unwrap_or(0.0),
                        w.salvo,
                        w.reload,
                        w.aoe,
                        w.only_target,
                        if w.submersed { ":sub" } else { "" },
                        if w.manual {
                            format!(":manual:e{:.0}", w.cost_e)
                        } else {
                            String::new()
                        }
                    )
                })
                .collect();
            g.log(&format!(
                "[ANV-DEF] {} hp={:.0} m={:.0} e={:.0} spd={:.1} los={:.0} armor={} cat={} w={}",
                d.name,
                d.health,
                d.cost_m,
                d.cost_e,
                d.speed,
                d.los,
                d.armor,
                d.category,
                w.join(",")
            ));
        }
        let map = g.map_size();
        let setup = Setup::read(&g.setup_script(), map.0, map.1);
        let side = |t: i32| setup.sides.get(&t).cloned().unwrap_or_default();
        // a lobby's `Random` faction names no commander in the script: the side the engine drew for us is asked then (the
        // owner's 7v7 on All That Glitters, 2026-12-10: every Anarva `ourCom=-`, the start sent at (0,0) and the ground
        // read on frame 1, 0.9 s each)
        let our_side = match side(g.team) {
            s if s.is_empty() || s.eq_ignore_ascii_case("random") => g.team_side(g.team),
            s => s,
        };
        // BAR picks the faction in game (the pregame faction window): its spawn gadget publishes the commander each team
        // will get as the team rules param `startUnit`, to the team and its allies (game_initial_spawn.lua:282, 333). The
        // script's side is only the lobby's first answer; read empty or `Random`, the owner's games on Comet Catcher
        // (2026-12-10) began `ourCom=- theirCom=-`, the start sent at (0,0) and REFUSED, every building rescued at worth=0
        let our_com = match g.team_param("startUnit", -1.0) as i32 {
            d if defs.get(d).is_some_and(|c| c.commander) => d,
            _ => commander_of(&defs, &our_side),
        };
        // not drawn yet: weighed with the first the game could give us, never with none (`commanders_to_weigh`)
        let our_coms = commanders_to_weigh(&defs.all, our_com);
        if our_coms.len() > 1 {
            let names: Vec<&str> = our_coms.iter().filter_map(|&c| defs.get(c)).map(|d| d.name.as_str()).collect();
            g.log(&format!("[ANV-INIT] our faction is not drawn yet: one of {}, the start weighed with the first", names.join(",")));
        }
        let our_com = our_coms.first().copied().unwrap_or(our_com);
        // the engine's spot is the metal's centre; where an extractor does not fit there (the map's edge), a player puts
        // it where it fits and still reaches the metal - the nearest buildable site inside the extractor's reach
        // (rs109, Hooked 1.1.1: the corner spot by our start at (3024,48) was never offered, all game; players build it
        // at (2992,112) at 0:09 - f644ae.. and f2b2c4.. team 0 at (32,2016), 1415ee.. team 0 at (2992,112) at 2:54)
        let mex = defs
            .get(our_com)
            .map(|c| c.options.clone())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|i| defs.get(i))
            .filter(|d| d.is_mex())
            .min_by(|a, b| a.cost_m.total_cmp(&b.cost_m))
            .map(|d| (d.id, d.xsize.max(d.zsize) as f32 * 8.0 / 2.0));
        let reach_m = g.extractor_radius();
        // the engine pads its list with empty entries at (0,0) (rs110 on Hooked: 18 spots, 12 of them `(0,0)` with no metal)
        // each spot on its metal: the engine's list puts it off the patch (Comet Catcher Remake 1.8: all 80 at (-40,-72)
        // from the middle, `tools/map_metal.py`); the layer's patch within the extractor's reach gives the middle
        let layer = g.metal_layer();
        let spots: Vec<Spot> = g.metal_spots().into_iter().filter(|p| p.y > 0.0).map(|p| {
            let patch = layer.patch(p.x, p.z, reach_m).map(std::rc::Rc::new);
            let (px, pz) = patch.as_ref().map_or((p.x, p.z), |q| q.mid);
            let at = Vec3::new(px, g.elevation(px, pz), pz);
            let pos = match mex {
                Some((m, half)) if !g.can_build_at(m, at, 0) => match g.find_build_site(m, at, (reach_m - half).max(0.0), 0, 0) {
                    Some(q) => {
                        g.log(&format!("[ANV-SPOT] ({:.0},{:.0}) does not take an extractor: moved to ({:.0},{:.0}) d={:.0} of reach {reach_m:.0}", at.x, at.z, q.x, q.z, q.d2(&at)));
                        q
                    }
                    None => {
                        g.log(&format!("[ANV-SPOT] ({:.0},{:.0}) does not take an extractor and none fits in reach {reach_m:.0}", at.x, at.z));
                        at
                    }
                },
                _ => at,
            };
            Spot { pos, metal: p.y, looked: 0, patch }
        }).collect();
        // the water a tidal generator stands in, as a player sees it on the map: every point at the generator's own
        // footprint where the engine lets it be built (rs109 on Hooked: sites were searched round the start only, the one
        // pond 1800 away never; players put 3-4 there by 0:34-1:30 - f644ae.. sakura, f2b2c4.. thompha, 1415ee.. draintic)
        // (of every commander we may be given: with the faction not drawn yet the list was empty all game)
        let tide_sites: Vec<(i32, Vec<Vec3>)> = our_coms
            .iter()
            .filter_map(|&c| defs.get(c))
            .flat_map(|c| c.options.iter().copied())
            .collect::<BTreeSet<i32>>()
            .into_iter()
            .filter_map(|i| defs.get(i))
            .filter(|d| d.tidal_gen > 0.0 && !d.mobile)
            .map(|d| {
                // searched on the engine's build grid (a building's centre snaps to 2 squares of 8), then thinned to
                // footprints that don't overlap: each point is one generator that can stand beside the others. Stepped
                // by the whole footprint, the grid hit the Hooked pond at 2 points (rs219/rs220 `[ANV-TIDE] armtide can
                // stand at 2 points`) where the winners put 4-5 (1415ee.. TM_SlickLikeVik (1544,1064) (1576,1016)
                // (1560,1000) (1560,1048); f2b2c4.. thompha (1560,1032) (1528,984) (1560,1048))
                let grid = 16.0f32;
                let (fx, fz) = ((d.xsize.max(1) * 8) as f32, (d.zsize.max(1) * 8) as f32);
                let mut pts: Vec<Vec3> = Vec::new();
                let mut z = grid / 2.0;
                while z < map.1 {
                    let mut x = grid / 2.0;
                    while x < map.0 {
                        let y = g.elevation(x, z);
                        if y < 0.0
                            && !pts
                                .iter()
                                .any(|q| (q.x - x).abs() < fx && (q.z - z).abs() < fz)
                            && g.can_build_at(d.id, Vec3::new(x, y, z), 0)
                        {
                            pts.push(Vec3::new(x, y, z));
                        }
                        x += grid;
                    }
                    z += grid;
                }
                g.log(&format!(
                    "[ANV-TIDE] {} can stand at {} points: {}",
                    d.name,
                    pts.len(),
                    pts.iter()
                        .map(|p| format!("({:.0},{:.0})", p.x, p.z))
                        .collect::<Vec<_>>()
                        .join(" ")
                ));
                (d.id, pts)
            })
            .collect();
        let e_rates: BTreeMap<i32, f32> = defs
            .all
            .iter()
            .filter(|d| !d.mobile && !d.name.is_empty())
            .map(|d| (d.id, econ::energy_rate(d, g)))
            .filter(|x| x.1 > 0.0)
            .collect();
        g.log(&format!(
            "[ANV-SPOTS] layer {}x{} {} {}",
            layer.w,
            layer.h,
            if layer.is_empty() { "none (spots as the engine gives them)" } else { "read (spots on their patch's middle)" },
            spots
                .iter()
                .map(|s| match &s.patch {
                    Some(q) => format!("({:.0},{:.0})={:.2}/{}sq", s.pos.x, s.pos.z, s.metal, q.squares.len()),
                    None => format!("({:.0},{:.0})={:.2}", s.pos.x, s.pos.z, s.metal),
                })
                .collect::<Vec<_>>()
                .join(" ")
        ));
        let enemy_team = setup
            .team_ally
            .iter()
            .find(|(_, &a)| a != g.ally)
            .map(|(&t, _)| t)
            .unwrap_or(-1);
        // their faction as ours is read: a lobby's `Random` names none in the script, so the engine's side for them is
        // asked; still none (a side it will not tell), their first lab is any starting commander's: the soonest of them
        // is the soonest their raid can be, and their tier 1 every faction's. Left at none, their first fighter read
        // 3.4e38 s, no raid ever came and the plan built 88 extractors and no lab while the metal ran over (the owner's
        // game, 2026-12-10, f=1: `their first fighter at 340282346638528859811704183484516925440 s`, `theirCom=-`)
        let their_side = match side(enemy_team) {
            s if (s.is_empty() || s.eq_ignore_ascii_case("random")) && enemy_team >= 0 => g.team_side(enemy_team),
            s => s,
        };
        let start_coms = starting_commanders(&defs.all);
        let their_com = commander_of(&defs, &their_side);
        let their_t1 = if defs.get(their_com).is_some() {
            t1_of(&defs, their_com)
        } else {
            let mut t: Vec<i32> = start_coms.iter().flat_map(|&c| t1_of(&defs, c)).collect();
            t.sort();
            t.dedup();
            t
        };
        let their_all = tree_of(&defs, &if defs.get(their_com).is_some() { vec![their_com] } else { start_coms.clone() });
        let their_box = setup
            .boxes
            .iter()
            .find(|(&a, _)| a != g.ally)
            .map(|(_, r)| *r);
        let enemy_box = setup
            .boxes
            .iter()
            .find(|(&a, _)| a != g.ally)
            .map(|(_, r)| r.center());
        let enemy_home = enemy_box.unwrap_or(Vec3::new(map.0 / 2.0, 0.0, map.1 / 2.0));
        // the move types that have a way between the start boxes, as a player sees from the map: their ships can't
        // reach us on a land map (rs092: before anything was seen, their army was spread over every Cortex kind,
        // Sea Snakes and Hydras on Comet Catcher among them)
        let our_box = setup
            .boxes
            .get(&g.ally)
            .map(|r| r.center())
            .unwrap_or(g.start_pos());
        let (from, to) = (
            Vec3::new(
                enemy_home.x,
                g.elevation(enemy_home.x, enemy_home.z),
                enemy_home.z,
            ),
            Vec3::new(our_box.x, g.elevation(our_box.x, our_box.z), our_box.z),
        );
        let types: BTreeSet<i32> = defs
            .all
            .iter()
            .filter(|d| d.path_type >= 0)
            .map(|d| d.path_type)
            .collect();
        let reach: BTreeSet<i32> = types
            .into_iter()
            .filter(|&t| g.path_length(t, from, to, 0.0).is_some())
            .collect();
        g.log(&format!(
            "[ANV-REACH] move types with a path between the boxes: {:?}",
            reach
        ));
        let (slope, slope_w) = g.slope_map();
        let mut b = Brain {
            defs,
            world: World::default(),
            setup,
            ally: g.ally,
            spots,
            tide_sites,
            e_rates,
            map,
            home: g.start_pos(),
            enemy_home,
            ally_starts: Vec::new(),
            start_sent: None,
            start_searched: Default::default(),
            our_com,
            our_coms,
            their_com,
            com_came: Default::default(),
            their_t1,
            their_all,
            start_coms,
            start_e: g.current(g.res_e),
            reach,
            slope,
            slope_w,
            lab_facing: Default::default(),
            eco_at: Default::default(),
            eco_own: Default::default(),
            lab_sites: Default::default(),
            lab_none: Default::default(),
            ctr: Counters::default(),
            step_at: Default::default(),
            joins: Default::default(),
            close: Default::default(),
            strafe: Default::default(),
            reload_back: Default::default(),
            out_of_aim: Default::default(),
            quiet: Default::default(),
            at_work: Default::default(),
            aim: Default::default(),
            fire_held: Default::default(),
            aim_at: Default::default(),
            prior_note: Default::default(),
            stood: Default::default(),
            their_made: Default::default(),
            job_ms: Default::default(),
            scope: Default::default(),
            asked_by: Default::default(),
            site_cache: memo::Memo::new("site_cache", memo::Forget::Frame),
            site_grounds: memo::Memo::new("site_grounds", memo::Forget::Frame),
            site_keep: Default::default(),
            site_none: Default::default(),
            statics: Default::default(),
            static_gone: 0,
            site_miss: Default::default(),
            kind_why: Default::default(),
            e_refused: Default::default(),
            site_fail: Default::default(),
            ring_from: Default::default(),
            site_ok: Default::default(),
            site_old: Default::default(),
            wall_seen: Default::default(),
            path_cache: memo::Memo::new("path_cache", memo::Forget::Unused),
            ground_walks: memo::Memo::new("ground_walks", memo::Forget::Unused),
            pt_halves: memo::Memo::new("pt_halves", memo::Forget::Never),
            ground_off: memo::Memo::new("ground_off", memo::Forget::Never),
            walk_routes: memo::Memo::new("walk_routes", memo::Forget::Unused),
            raid_path_cache: Default::default(),
            walk_last: std::cell::Cell::new(i32::MIN / 2),
            walk_want: Default::default(),
            walk_got: Default::default(),
            route_cache: Default::default(),
            army_ticks: std::cell::Cell::new((0, 0)),
            clear_fire: Default::default(),
            clear_fields: Default::default(),
            flow_seen: std::cell::Cell::new(None),
            make_seen: Default::default(),
            mm_use_seen: std::cell::Cell::new((f32::NAN, i32::MIN / 2)),
            stall_inc_seen: std::cell::Cell::new((u32::MAX, i32::MIN / 2, 0)),
            e_stall: None,
            e_low: std::cell::Cell::new((-1, 0.0, 0.0)),
            raid_first_cache: memo::Memo::new("raid_first_cache", memo::Forget::Update),
            front_cache: std::cell::Cell::new((-1, f32::NEG_INFINITY)),
            held_cache: memo::Memo::new("held_cache", memo::Forget::HoldNews),
            retake_cache: memo::Memo::new("retake_cache", memo::Forget::HoldNews),
            musters: memo::Memo::new("musters", memo::Forget::Stamp),
            muster_round: std::cell::Cell::new((0, None)),
            fight_cache: memo::Memo::new("fight_cache", memo::Forget::HoldNews),
            frame_cache: memo::Memo::new("frame_cache", memo::Forget::HoldNews),
            budget: Default::default(),
            hold_seen: Default::default(),
            pick_period: std::cell::Cell::new(0),
            news: std::cell::Cell::new((0, None)),
            news_at: std::cell::Cell::new(None),
            plant_round: std::cell::Cell::new((0, None)),
            wrecks_for: std::cell::Cell::new(None),
            read_free: Default::default(),
            spot_news: std::cell::Cell::new((0, None)),
            hold_news: std::cell::Cell::new((0, None)),
            spot_news_at: std::cell::Cell::new((None, None)),
            spots_frame: std::cell::Cell::new((-1, 0)),
            spots_most: std::cell::Cell::new((0, 0, 0)),
            con_news: std::cell::Cell::new(0),
            con_for: std::cell::Cell::new(0),
            cv_asked: Default::default(),
            cv_next: Default::default(),
            hold_next: memo::Memo::new("hold_next", memo::Forget::ConNews),
            cv_spot_next: memo::Memo::new("cv_spot_next", memo::Forget::ConNews),
            cv_seen: Default::default(),
            cv_late: Default::default(),
            pick_frame: std::cell::Cell::new(0),
            pick_tries: std::cell::Cell::new(0),
            pick_at: (Vec3::default(), 0.0),
            pick_cut: None,
            frame_up: Default::default(),
            mex_life_at: Default::default(),
            foe_asked: Default::default(),
            com_trips: Default::default(),
            walk_off: Default::default(),
            frame_no: None,
            army_run: None,
            army_passes: (0, 0, -1),
            army_looks: std::cell::Cell::new(0),
            pick_jobs: None,
            plan_seen: std::cell::RefCell::new((-1, Default::default())),
            plan_paths: Default::default(),
            plan_reach: Default::default(),
            pick_order: Default::default(),
            searches: Default::default(),
            search_ends: Default::default(),
            last_end: std::cell::Cell::new(""),
            yards: Default::default(),
            chain_n: Default::default(),
            insub: Default::default(),
            side: Default::default(),
            apart: Default::default(),
            line: Default::default(),
            line_why: Default::default(),
            remarks: Default::default(),
            home_walks: Default::default(),
            arrivals: Default::default(),
            field_firsts: Default::default(),
            com_covers: Default::default(),
            breaches: Default::default(),
            // the first pass answers the engine's init, under which the brain is made (`engine::start`)
            event_news: [crate::cause::now(); 4],
            pick_cause: None,
            army_cause: None,
            dither: Default::default(),
            tower_seen: Default::default(),
            tower_inputs: Default::default(),
            own_lists_cache: std::cell::RefCell::new((u64::MAX, Default::default())),
            en_cache: memo::Memo::new("en_cache", memo::Forget::Frame),
            dps_cache: memo::Memo::new("dps_cache", memo::Forget::Stamp),
            dps_gen: Default::default(),
            crowd_gen: 0,
            crowd_kept: BTreeMap::new(),
            pick_queue: Default::default(),
            gathering: false,
            offers: Default::default(),
            shares: Default::default(),
            again: Default::default(),
            booked: false,
            alone: false,
            proposed: Vec::new(),
            plants_due: false,
            found_nothing: Default::default(),
            help_due: Default::default(),
            lab_given: Default::default(),
            plan_stepped: Vec::new(),
            hurt: Default::default(),
            decided_now: Default::default(),
            thrown_now: Default::default(),
            mex_brings: Default::default(),
            answering_e: Default::default(),
            carried_now: Default::default(),
            no_job: Default::default(),
            base_gen: 0,
            tower_gen: 0,
            tower_fgen: 0,
            raiders_hit: Default::default(),
            raid_last: None,
            raid_visits: (BTreeSet::new(), 0.0),
            landed: Default::default(),
            firing: Default::default(),
            post_book: Default::default(),
            tower_site: Default::default(),
            tower_site_raid: Default::default(),
            tower_site_kinds: Default::default(),
            tower_site_was: Default::default(),
            raid_gen: 0,
            weighed_on: Default::default(),
            epoch: -1,
            back_cache: memo::Memo::new("back_cache", memo::Forget::Update),
            mex_facts: memo::Memo::new("mex_facts", memo::Forget::SpotNews),
            raid_side: memo::Memo::new("raid_side", memo::Forget::Frame),
            raid_by_base: memo::Memo::new("raid_by_base", memo::Forget::Frame),
            tour_cache: memo::Memo::new("tour_cache", memo::Forget::Update),
            foe_ways: memo::Memo::new("foe_ways", memo::Forget::Update),
            turn_hit: Default::default(),
            raid_way_cache: memo::Memo::new("raid_way_cache", memo::Forget::Never),
            behind_cache: memo::Memo::new("behind_cache", memo::Forget::Never),
            raid_home: Vec::new(),
            cv_cache: memo::Memo::new("cv_cache", memo::Forget::News),
            cvs_cache: memo::Memo::new("cvs_cache", memo::Forget::News),
            cv_note: Default::default(),
            no_spot: Default::default(),
            spots_lost: memo::Memo::new("spots_lost", memo::Forget::SpotNews),
            feats_known: Default::default(),
            map_feats: Default::default(),
            map_feats_read: Default::default(),
            fallen: Default::default(),
            wrecks_gone: Default::default(),
            feats_frame: Default::default(),
            cv_open: memo::Memo::new("cv_open", memo::Forget::Frame),
            ally_spots: Default::default(),
            ally_trips: Vec::new(),
            ally_clumps: Vec::new(),
            ally_towers: Vec::new(),
            way_deaths: Default::default(),
            fates: team::Fates::default(),
            raids: Default::default(),
            walking: BTreeMap::new(),
            fighter_vals: memo::Memo::new("fighter_vals", memo::Forget::Frame),
            meet_kept: memo::Memo::new("meet_secs", memo::Forget::Frame),
            fight_of_cache: memo::Memo::new("fight_of_cache", memo::Forget::Update),
            lab_kind: Default::default(),
            e_late: Default::default(),
            e_round: std::cell::RefCell::new((-1, Vec::new())),
            lab_when: Default::default(),
            whole_force_cache: memo::Memo::new("whole_force_cache", memo::Forget::Update),
            split_cache: memo::Memo::new("split_cache", memo::Forget::Update),
            lab_out_cache: memo::Memo::new("lab_out_cache", memo::Forget::Round),
            hunt_fights: memo::Memo::new("hunt_fights", memo::Forget::Unused),
            // not at a claim: a claim takes one spot from the constructors' stream and changes no fighter's trade against
            // their reply. Forgotten at every claim, each builder's pick weighed every fighter of every lab again (v1a04
            // replayed 32:00: `lab.fighter` 907 misses and `lab.split` 13,866 a game minute for 217 picks)
            split_fighter: memo::Memo::new("split_fighter", memo::Forget::SpotNews),
            reclaim_reach: memo::Memo::new("reclaim_reach", memo::Forget::Update),
            lab_reach: Default::default(),
            split_note: Default::default(),
            spot_hold_cache: memo::Memo::new("spot_hold_cache", memo::Forget::ConNews),
            spot_raid_cache: memo::Memo::new("spot_raid_cache", memo::Forget::Frame),
            cv_spot_cache: memo::Memo::new("cv_spot_cache", memo::Forget::ConNews),
            enemy_cache: Default::default(),
            first_lab: None,
            their_t2_at: std::cell::Cell::new(f32::INFINITY),
            force_cache: Default::default(),
            met_cache: Default::default(),
            plan_lab: Default::default(),
            plan_walk: Default::default(),
            plan_lab_first: Default::default(),
            plan_pace: Default::default(),
            plan_army: Default::default(),
            plan_cons: Default::default(),
            their_route: Default::default(),
            route_walks: memo::Memo::new("route_walks", memo::Forget::Never),
            start_walks: memo::Memo::new("start_walks", memo::Forget::Never),
            map_share: memo::Memo::new("map_share", memo::Forget::Never),
            map_reach: memo::Memo::new("map_reach", memo::Forget::Never),
            places_kept: memo::Memo::new("places_kept", memo::Forget::Never),
            ground: Default::default(),
            coarse: memo::Memo::new("coarse", memo::Forget::Never),
            coarse_fields: memo::Memo::new("coarse_fields", memo::Forget::Unused),
            their_m_inc: 0.0,
            their_inc_parts: [0.0; 5],
            their_spent_s: std::cell::Cell::new(0.0),
            mex_pace: Default::default(),
            their_eager: std::cell::Cell::new((1.0, [usize::MAX; 5])),
            their_claims: std::cell::RefCell::new(Vec::new()),
            their_n: 1,
            their_teams: Vec::new(),
            coms_dead: Default::default(),
            mine_r: reach_m,
            claims_told: 0,
            their_income_total: 0.0,
            our_income_total: 0.0,
            our_peak_inc: 0.0,
            m_inc: 0.0,
            start_m: -1.0,
            dgun_at: i32::MIN / 2,
            dgun_on: 0,
            e_sto_base: None,
            lab_value: 0.0,
            h: 0.0,
            now: 0.0,
            fac_order: BTreeMap::new(),
            fac_next: BTreeMap::new(),
            low: Default::default(),
            paced: BTreeMap::new(),
            prio_key: None,
            coming: Vec::new(),
            prio_due: None,
            high: Vec::new(),
            shared_at: None,
            grower: false,
            guard_h: 0.0,
            guarded: None,
            allies_lack_e: 0.0,
            role: "",
            asked_part: None,
            hold_margin: 0.0,
            hold_later: 0.0,
            can_make: 0.0,
            given_e: 0.0,
            giving: Vec::new(),
            give_floor: 0.0,
            streamed_at: None,
            e_short_at: Default::default(),
            ally_labs: Vec::new(),
            told_coming: Vec::new(),
            ally_orders: Vec::new(),
            ally_wishes: Vec::new(),
            for_ally: BTreeMap::new(),
            bought: None,
            owed: None,
            paying: None,
            paid_at: None,
            part_paid: None,
            lab_gap: BTreeMap::new(),
            lab_prey: BTreeMap::new(),
            help_end: BTreeMap::new(),
            counted_on: BTreeMap::new(),
            held_walk: BTreeMap::new(),
            lab_made: BTreeMap::new(),
            fac_idle: BTreeMap::new(),
            eating: BTreeMap::new(),
            eaters: Default::default(),
            turret_base: Default::default(),
            lab_short: Default::default(),
            claims: Vec::new(),
            nuked: BTreeMap::new(),
            nuke_could_note: std::cell::Cell::new(None),
            rescue: BTreeMap::new(),
            rescue_at: BTreeMap::new(),
            plan_next: BTreeMap::new(),
            clearing: BTreeMap::new(),
            plan_was: BTreeMap::new(),
            plans: BTreeMap::new(),
            reclaim_queue: BTreeMap::new(),
            reclaim_gives: BTreeMap::new(),
            raising: BTreeMap::new(),
            leave_to: BTreeMap::new(),
            left_foes: BTreeMap::new(),
            ran: Default::default(),
            threat_fc: Default::default(),
            threat_hits: Default::default(),
            plan_lost: Default::default(),
            due: Vec::new(),
            threat_weighed: Default::default(),
            idle_kept: Default::default(),
            idle_at: Default::default(),
            range_ask: Default::default(),
            labs_done: Vec::new(),
            wreck_gen: 0,
            leave_claim: BTreeMap::new(),
            walk_best: BTreeMap::new(),
            no_reach: Vec::new(),
            pens: Vec::new(),
            engaged: BTreeMap::new(),
            order_watch: Vec::new(),
            dirty: true,
            army_dirty: true,
            army_seen: BTreeMap::new(),
            army_round: 0,
            army_walked: None,
            army_why: -1,
            econ_dirty: true,
            combat_dirty: true,
            last_pass: 0,
            order_witness: BTreeMap::new(),
            refused: Default::default(),
            frame_killed: Vec::new(),
            frame_dark: Vec::new(),
            order_heard: -1,
            order_sends: Default::default(),
            order_delay: 0,
            order_loose: true,
            order_look: 0,
            army: army::Army::default(),
            last_check: 0,
            ev_n: [0; 32],
            ev_ns: [0; 32],
            ev_max: [0; 32],
            q_n: 0,
            q_ns: 0,
            their_starts: Vec::new(),
            their_built: BTreeMap::new(),
            their_pick: None,
            ruled: (Vec::new(), i32::MIN),
            their_box,
            time_ms: [0.0; 5],
            frame_worst: (0.0, 0),
            frame_worst_parts: ([0.0; 5], 0),
            frame_jobs_start: Default::default(),
            frame_worst_jobs: String::new(),
            frame_looks: ([0; KINDS], 0),
            frame_tape: std::env::var_os("ANV_FRAMES").is_some(),
            shots: Default::default(),
            stint: Default::default(),
            closed: Default::default(),
        };
        // the ground every walk is measured over, read once as the Brain is made: the start's reasoning below walks the
        // map before the first frame, and timed with no ground those walks went along the straight line (`[ANV-LINE] f=0
        // n=2004 armpw ... the ground not read yet`, sim ln1, the line stop at 0:00)
        let _ = start::ground_of(&b, g);
        {
            // the scale check: a move type's max slope and the map's slopes are both 1 - the ground normal's height
            let labs: Vec<String> = b
                .def(b.our_com)
                .map(|c| c.options.clone())
                .unwrap_or_default()
                .iter()
                .filter_map(|&o| b.def(o))
                .filter(|d| d.factory && !d.mobile)
                .filter_map(|d| {
                    d.options
                        .iter()
                        .filter_map(|&o| b.def(o))
                        .filter(|u| u.mobile && !u.flies && u.path_type >= 0)
                        .map(|u| u.max_slope)
                        .min_by(|a, c| a.total_cmp(c))
                        .map(|m| format!("{}={m:.3}", d.name))
                })
                .collect();
            let steep = b.slope.iter().filter(|&&v| v > 0.0).count();
            g.log(&format!(
                "[ANV-SLOPE] squares={}x{} max={:.3} sloped={steep} labs' least climb: {}",
                b.slope_w,
                b.slope.len() / b.slope_w.max(1),
                b.slope.iter().copied().fold(0.0, f32::max),
                labs.join(" ")
            ));
        }
        g.log(&format!(
            "[ANV-INIT] core-rs {} defs={} spots={} map={:.0}x{:.0} ourCom={} theirCom={} theirT1={} ePerM={:.1} start={} ourLabs={}",
            env!("CARGO_PKG_VERSION"), b.defs.all.len(), b.spots.len(), map.0, map.1,
            b.defs.get(our_com).map(|d| d.name.as_str()).unwrap_or("-"), b.defs.get(their_com).map(|d| d.name.as_str()).unwrap_or("-"),
            b.their_t1.len(), b.defs.e_per_m, b.setup.start_type,
            b.def(our_com).map(|c| c.options.iter().filter_map(|&o| b.def(o)).filter(|d| d.factory).map(|d| d.name.as_str()).collect::<Vec<_>>().join(",")).unwrap_or_default()
        ));
        // where they stand before anything is seen: where we would in their box, as a player assumes it and scouts
        // there (rs095: the scout looked from their box's centre (7373,3072) outward while BARb stood at (6899,684),
        // and 12 looks saw nothing)
        let boxes = (
            b.setup.boxes.get(&g.ally).copied(),
            b.setup
                .boxes
                .iter()
                .find(|(&a, _)| a != g.ally)
                .map(|(_, r)| *r),
        );
        if let ((ours, Some(theirs)), Some(oc)) = (boxes, b.def(our_com)) {
            let tc = b.def(their_com).unwrap_or(oc);
            // a player's reasoning about the other start: their best start against ours anywhere in our box, then ours
            // against that, then theirs against ours - each a best reply to the other's single start (a start valued
            // against every point of the other box at once put each side's commander on every spot first, rs131)
            let t0 = std::time::Instant::now();
            let first = b.best_start(g, theirs, (ours, None), tc, oc, &[]).0 .1;
            let t_first = t0.elapsed().as_secs_f64() * 1e3;
            let first = Vec3::new(first.x, g.elevation(first.x, first.z), first.z);
            let mine = ours
                .map(|r| {
                    b.best_start(g, r, (Some(theirs), Some(first)), oc, tc, &[])
                        .0
                         .1
                })
                .map(|m| Vec3::new(m.x, g.elevation(m.x, m.z), m.z));
            let t_mine = t0.elapsed().as_secs_f64() * 1e3 - t_first;
            let starts = b.start_values(g, theirs, (ours, mine), tc, oc);
            let t_values = t0.elapsed().as_secs_f64() * 1e3 - t_first - t_mine;
            let n = starts.len();
            let (v, p) = starts
                .first()
                .copied()
                .unwrap_or((f32::MIN, theirs.center()));
            // where they may stand, likeliest first: where a scout looks while no lab of theirs is seen. One player: every
            // start it may have taken. n players: one start each, as each chooses seeing its allies' (start.rs
            // `their_players_starts`): the box's every candidate summed near our corner and drew every scout there (rs278)
            let n_their = b.setup.team_ally.values().filter(|&&a| a != g.ally).count();
            let guessed = if n_their > 1 {
                // what one look rules out: the least sight of the fighters our labs make (a scout is one of them) and their
                // commander's build reach, where its first buildings stand (army.rs `scout`: `out`)
                let sight = oc
                    .options
                    .iter()
                    .filter_map(|&l| b.def(l))
                    .filter(|l| l.factory)
                    .flat_map(|l| l.options.iter().filter_map(|&u| b.def(u)))
                    .filter(|u| u.mobile && !u.builder && u.los > 0.0)
                    .map(|u| u.los)
                    .fold(f32::INFINITY, f32::min);
                let look = if sight.is_finite() { sight + tc.build_distance } else { 0.0 };
                b.their_players_starts(g, theirs, (ours, mine), tc, oc, &starts, n_their, look)
            } else {
                starts
                    .into_iter()
                    .map(|(v, p)| (v, Vec3::new(p.x, g.elevation(p.x, p.z), p.z)))
                    .collect()
            };
            // what each step of the guess cost (the owner's 7v7 on All That Glitters, 2026-12-10: 37 s before frame 0)
            g.log(&format!(
                "[ANV-THEIRSTART] ms: theirs={t_first:.0} ours={t_mine:.0} values={t_values:.0} players={:.0} n_their={n_their} parts {}",
                t0.elapsed().as_secs_f64() * 1e3 - t_first - t_mine - t_values,
                b.job_ms.borrow().iter().filter(|(k, _)| k.starts_with("start") || k.starts_with("walk") || **k == "path").map(|(k, (t, c))| format!("{k}={t:.0}/{c}")).collect::<Vec<_>>().join(" ")
            ));
            // a value below zero is a start too: what the other side holds counts against it (start.rs), so any weighed
            // candidate stands (rs128: v=-182 left the assumed start at the box centre)
            // (the first the game allows: a start it refuses is not where they stand)
            if let Some(&(_, q)) = guessed.first() {
                b.enemy_home = q;
            } else if v > f32::MIN {
                b.enemy_home = Vec3::new(p.x, g.elevation(p.x, p.z), p.z);
            }
            b.their_starts = guessed;
            let top: Vec<String> = b
                .their_starts
                .iter()
                .take(8)
                .map(|(v, p)| format!("({:.0},{:.0})={v:.0}", p.x, p.z))
                .collect();
            g.log(&format!("[ANV-THEIRSTART] likeliest: {}", top.join(" ")));
            g.log(&format!("[ANV-THEIRSTART] box centre ({:.0},{:.0}) assumed start ({:.0},{:.0}) v={v:.0} cands={n}", theirs.center().x, theirs.center().z, b.enemy_home.x, b.enemy_home.z));
        }
        b.their_teams = b.setup.team_ally.iter().filter(|(_, &a)| a != g.ally).map(|(&t, _)| t).collect();
        b.their_n = b.their_teams.len().max(1);
        // a start the script places is no guess: every player saw their commander's marker before the game, and the first
        // scout looks there. Guessed with no box at all, their home was the map's centre: the puppet of Liduric's game
        // (runs/puppet/lid_g1, Comet Catcher, starts set before the game, no boxes) sent its first Tick to (4096,3072)
        // at 1:41 while Liduric stood at (6899,684), and the owner watched it go "in the middle of the map"
        let mut placed: Vec<(i32, Vec3)> = b
            .setup
            .starts
            .iter()
            .filter(|(t, _)| b.setup.team_ally.get(t).is_some_and(|&a| a != g.ally))
            .map(|(&t, &(x, z))| (t, Vec3::new(x, g.elevation(x, z), z)))
            .collect();
        placed.sort_by_key(|p| p.0);
        if !placed.is_empty() {
            b.their_starts = placed.iter().map(|&(_, p)| (1.0, p)).collect();
            b.enemy_home = placed[0].1;
            g.log(&format!(
                "[ANV-THEIRSTART] placed before the game: {}",
                placed.iter().map(|(t, p)| format!("team {t} ({:.0},{:.0})", p.x, p.z)).collect::<Vec<_>>().join(" ")
            ));
        }
        // the greeting, once at the start, and to allies what their chat will carry from here on (`Brain::chat`). The
        // engine takes chat this early: its command table stands before the AIs are made (Recoil `CGame::Load`), and it
        // sends its own messages about the AI over the same connection around this event (`CreateSkirmishAI`)
        // one of us says it for the side: three Anarvas greeted three times over (Angel Crossing, 2026-12-24)
        if b.setup.greets(g.team, g.ally) {
            // (not where the game hides who is who: to name our colour would tell it)
            let hidden = b.setup.modoption("teamcolors_anonymous_mode").is_some_and(|m| !m.is_empty() && m != "disabled");
            let teams = if hidden { Vec::new() } else { b.setup.of_our_kind(g.team, g.ally) };
            let ours: Vec<String> = teams.iter().filter_map(|&t| remarks::colour(g.team_color(t))).collect();
            b.chat(g, -1, Hear::All, &remarks::greeting(&ours));
            b.chat(g, -1, Hear::Allies, "I'll call out attacks, raids and where I need help");
        }
        b
    }

    /// A chat line that names us (`remarks::to_us`). A teammate's word on our part goes before what the side would decide (`team::part`), till
    /// they say `auto`; an opponent's or a spectator's changes nothing. One of us answers for all
    pub fn on_message(&mut self, g: &mut Game, player: i32, said: &str) {
        let Some((part, whom)) = remarks::to_us(said).filter(|_| self.setup.plays_for(player, g.ally)) else { return };
        let ours = self.setup.of_our_kind(g.team, g.ally);
        // (where the game hides who is who we go by our number only)
        let hidden = self.setup.modoption("teamcolors_anonymous_mode").is_some_and(|m| !m.is_empty() && m != "disabled");
        let colour = if hidden { None } else { remarks::colour(g.team_color(g.team)) };
        let number = ours.iter().position(|&t| t == g.team).map_or(0, |i| i + 1);
        if !remarks::is_for(&whom, colour.as_deref(), number) {
            return;
        }
        self.asked_part = part;
        g.log(&format!("[ANV-ASKED] f={} player={player} part={} for={}", g.frame, part.map_or("auto", |p| if p { "grows" } else { "arms" }), if whom.is_empty() { "all" } else { &whom }));
        if !whom.is_empty() || self.setup.greets(g.team, g.ally) {
            self.chat(g, -1, Hear::Allies, &remarks::takes((!whom.is_empty()).then_some(whom.as_str()), part));
        }
    }

    /// The unit def `id`, from the defs read once at the start; `None` for an unknown id
    pub fn def(&self, id: i32) -> Option<&Def> {
        self.defs.get(id)
    }

    /// `OwnLists` as `own` stands now
    pub fn own_lists(&self) -> std::rc::Rc<OwnLists> {
        let gen = self.world.own_gen;
        if self.own_lists_cache.borrow().0 == gen {
            return self.own_lists_cache.borrow().1.clone();
        }
        let mut l = OwnLists::default();
        for o in self.world.own.values().filter(|o| o.done) {
            let Some(d) = self.def(o.def) else { continue };
            if (self.is_fighter(d) || d.commander) && !d.flies {
                l.fighters.push((o.pos, o.def));
            }
            if !d.mobile && d.is_armed() && d.range_ground > 0.0 {
                l.towers.push((o.pos, o.def));
            }
            if d.los.max(d.radar) > 0.0 {
                l.eyes.push((o.pos, d.los.max(d.radar)));
            }
        }
        l.clumps = clumps(&l.fighters);
        let l = std::rc::Rc::new(l);
        *self.own_lists_cache.borrow_mut() = (gen, l.clone());
        l
    }

    /// Planning horizon (s): the time the enemy needs to build a force worth all we own (each enemy earns as fast as
    /// we do while unseen) plus the time to cross the map at the speed of the fastest raider they can field.
    /// Our metal income as a flow: the engine's, less what our builders reclaim this moment. Reclaim is a stock picked up
    /// once (a field of wrecks), not income that goes on; read as income it planned 13 labs and plants in 2 minutes
    /// (rs209 17:07-19:13, `mInc=38.9-52.7` against 11-15 from the extractors, every one a frame that died unfinished,
    /// 1750 metal of labs and plants lost). What is reclaimed reaches the store and is spent from it as stock.
    /// Summed over the units that make it, each by the engine's own reading, so one clock measures every part: the team
    /// income less our builders' reclaim mixed two windows (rs210: `mInc=46.8` at f=22140 with the builders reclaiming,
    /// and 0.0 at f=7860, 13860, 32040). A mobile builder adds only its own make (the commander's), never its reclaim.
    /// `inc` (the engine's total) stands only until our first unit is read.
    pub fn metal_flow(&self, g: &Game, inc: f32) -> f32 {
        // the engine's readings move only as the sim steps, and our units only as they come, finish and go: summed again
        // by every job's value, 157k unit callbacks a game minute (rs274 21:00, `q:Unit_getResourceMake@-`)
        // read with the world (`World::refresh`, twice a slow pass): what the units make is part of what was seen then,
        // like their places and health. Read every frame, it was 92k callbacks a game minute at 30:00, 99.8% the same
        // (rs266 replayed, `Unit_getResourceMake`)
        let done = self.world.own.values().filter(|o| o.done).count();
        let key = (self.world.read_at, self.world.own.len(), done);
        if let Some((k, v)) = self.flow_seen.get() {
            if k == key {
                return if done > 0 { v } else { inc };
            }
            // a unit came or went since: what the world read last found stands until the next one sums it again (one
            // entity reads the world, owner 2026-12-12; a pick going on after such an event asked every unit's make
            // itself, v1a42 and g8v8b replayed, `Unit_getResourceMake@eco`)
            if !crate::cause::reading() {
                return if done > 0 { v } else { inc };
            }
        }
        let v = self.metal_flow_read(g, inc);
        self.flow_seen.set(Some((key, v)));
        v
    }

    /// The metal flow read from our units' makes (what `metal_flow` keeps): each extractor's make kept and asked again
    /// only when it can have changed (its upkeep deniable in a stall and the income moved its way), converters asked at
    /// every read, builders by their def's make. Returns the team's income `inc` when no unit's make was read
    fn metal_flow_read(&self, g: &Game, inc: f32) -> f32 {
        let mut any = false;
        // An extractor's make changes while it stands only when its energy upkeep can't be paid (the engine scales it
        // down) or when an extractor near it comes or goes (they share the spot's metal; `dispatch` lets the kept
        // makes go then). So it is kept, and asked again only while the energy store can't pay the pull to the next
        // team update. Asked at every read before: `Unit_getResourceMake@-` 3,581 of 3,641 the same answer at 19:00
        // (rs275 replayed). A converter (its make follows the energy level) is asked at every read. A builder, mobile or
        // standing, adds only its own make, a def fact, and is not asked at all: what it reclaims is stock, not income
        // (see `metal_flow`). A standing builder's reclaim was still read as income, and every lab (which makes nothing)
        // asked at every read: `Unit_getResourceMake@update` 2,850 of 2,904 the same at 15:00 (rs275 replayed).
        // in a stall an extractor makes its whole metal or none at each slow update (it pays its upkeep or not), and
        // every flip moves the team's metal income (`Economy_getIncome`, the last team update's sum of every make): an
        // income the same to the bit means none flipped. Asked at each team update of a stall instead, the stalled
        // extractors' makes were 3,675 of 3,714 the answer they had a game minute (sim q11, team 0, 18:00, energy store
        // empty, `Unit_getResourceMake@update`). `flipped`: the frame the income last moved in a stall; a make kept from
        // before it is asked again. Only an extractor that can be denied is: one whose half second of upkeep is above the
        // least energy the store held this team update or the last (`e_low`, read each frame): above it, the engine's
        // `UseResources` paid it at every slow update. Tested on the whole team's pull instead, every extractor was asked
        // again at each move of the income: 1,431 of 1,476 makes the answer they had (sim q19, team 0, 19:00)
        let low = { let (_, a, b) = self.e_low.get(); a.min(b) };
        // and which way it moved: the engine pays the upkeep oldest first (`activeUnits` in creation order), so the paid
        // extractors are the oldest ones and a stall moves the line between them. Income up, the line moved to younger
        // ones: an extractor kept making still makes, only one kept at 0 can have come on; income down, the reverse.
        // Asked again on every move whichever way, the stalled extractors' makes were 1,889 of 2,089 the answer they had
        // (v1a04 replayed, 25:00, the Fusions raised with the helpers' build power drawing the store empty)
        let (flipped, up) = if g.current(g.res_e) < g.pull(g.res_e) * crate::game::TEAM_UPDATE as f32 / 30.0 {
            let inc_m = g.income(g.res_m);
            let now = inc_m.to_bits();
            let (was, at, dir) = self.stall_inc_seen.get();
            let (at, dir) = if now != was {
                (g.frame, if was == u32::MAX { 0 } else if inc_m > f32::from_bits(was) { 1 } else { -1 })
            } else {
                (at, dir)
            };
            self.stall_inc_seen.set((now, at, dir));
            (at, dir)
        } else {
            (i32::MIN, 0)
        };
        // the converters' metal, worked out from the team's use the gadget publishes (`mmUse`, read once a team update):
        // the gadget spreads that use over the converters by efficiency, the best first, each to its capacity
        // (`UpdateMetalMakers`), so the metal is the use filling each efficiency's capacity in turn, times that
        // efficiency. Asked of each converter instead, their makes were 4,261 of 4,371 the answer they had a game minute
        // (sim q10, team 0, 18:00, `Unit_getResourceMake@update`): only the one converter filled in part changes
        // read only while a converter of ours stands: without one there is no use to spread (sim q20, 18:00: `mmUse` read
        // at each of the minute's 120 team updates, the same answer every time)
        let any_conv = self.world.own.values().any(|o| o.done && self.def(o.def).is_some_and(|d| d.param("energyconv_capacity").is_some()));
        let mm_use = if !any_conv {
            -1.0
        } else {
            let (was, at) = self.mm_use_seen.get();
            if g.frame - at >= crate::game::TEAM_UPDATE && crate::cause::reading() {
                let now = g.team_param("mmUse", -1.0);
                self.mm_use_seen.set((now, g.frame));
                now
            } else {
                was
            }
        };
        let conv_m = (mm_use >= 0.0).then(|| {
            let mut steps: Vec<(f32, f32)> = Vec::new();
            for o in self.world.own.values().filter(|o| o.done) {
                let Some(d) = self.def(o.def) else { continue };
                let (Some(c), Some(e)) = (
                    d.param("energyconv_capacity").and_then(|v| v.parse::<f32>().ok()),
                    d.param("energyconv_efficiency").and_then(|v| v.parse::<f32>().ok()),
                ) else {
                    continue;
                };
                match steps.iter_mut().find(|s| s.0 == e) {
                    Some(s) => s.1 += c,
                    None => steps.push((e, c)),
                }
            }
            steps.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mut left = mm_use;
            steps
                .iter()
                .map(|&(e, c)| {
                    let u = left.min(c).max(0.0);
                    left -= c;
                    u * e
                })
                .sum::<f32>()
        });
        let mut kept = self.make_seen.borrow_mut();
        let flow: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|d| (o.id, d, o.pos)))
            .inspect(|_| any = true)
            // asked only of a unit whose def can make metal: an extractor, a converter, a unit with its own make, a
            // standing builder (it reclaims); a mobile builder's share is capped at its own make, and every other unit
            // makes none. Asked of every unit, 211k questions a game minute at 30:00, 99.9% the same answer (rs266
            // replayed, `Unit_getResourceMake`); on rs266 the defs that made metal were exactly these (Extractor,
            // Advanced Extractor, Exploiter, both converters, the commander, and the constructors' reclaim)
            .filter(|(_, d, _)| d.make_m > 0.0 || d.is_mex() || d.param("energyconv_capacity").is_some())
            .map(|(u, d, at_pos)| {
                if d.builder {
                    return d.make_m.max(0.0);
                }
                let fixed = !d.builder && d.param("energyconv_capacity").is_none();
                if !fixed && conv_m.is_some() {
                    return 0.0;
                }
                // a converter's make is set by BAR's converter gadget once a team in 15 frames
                // (`game_energy_conversion.lua` GameFrame, `resourceRefreshRate`), and a stalled extractor's by the
                // engine at its slow update, once in the same 15 frames: read twice in them by the world's reads (two a
                // slow pass), the second was the first's answer by construction. Asked at every read, the converters and
                // stalled extractors were 6,415 of 6,458 makes the answer they had a game minute (sim q02, team 0, 18:00,
                // `Unit_getResourceMake@update` and `@eco`)
                // a make is settled once two reads a slow update apart agree, an extractor's 0 only while the store
                // can't pay its upkeep: the engine answers the last two slow updates' make (`CUnit::UpdateResources`,
                // `resourcesMakeI + resourcesMakeOld`, summed before the update adds its own) and an extractor extracts
                // only once activated, so a new one answers 0, then half, then its make. Its first answer kept as a
                // fixed fact, vs112 counted only the commander's 2.0 metal from the 0:09 extractor to 33:00 (tape: 0 at
                // f=300, never asked again; `mInc=2.0` against the harness's 4.3), and the opening stacked Solars over a
                // 2nd extractor
                // Until settled, a paid extractor counts what its spot yields (`building_worth`'s yield: the spot's metal x
                // its extraction), what the engine's answer reaches two updates on: a player reads the income step up at
                // once. Read at its lag, the opening's first extractor counted 0 at the replan 0:07 after it, and the
                // order put five Solars and the lab before a second extractor (sim op119 on vs112's tape, as vs112 did)
                let paid = d.upkeep_e * crate::game::TEAM_UPDATE as f32 / 30.0 <= low;
                let full = |v: f32, sure: bool| {
                    if d.is_mex() && paid && !sure {
                        v.max(self.spots.iter().map(|sp| (sp.pos.d2(&at_pos), sp.metal)).min_by(|x, y| x.0.total_cmp(&y.0)).map_or(0.0, |x| x.1) * d.extracts)
                    } else {
                        v
                    }
                };
                let last = kept.get(&u).copied();
                if let Some((v, at, sure)) = last {
                    let unmoved = (up > 0 && v > 0.0) || (up < 0 && v <= 0.0);
                    if (sure && fixed && (paid || at >= flipped || unmoved)) || g.frame - at < crate::game::TEAM_UPDATE {
                        return full(v, sure);
                    }
                }
                let made = g.unit_resource_make(u, g.res_m);
                let sure = last.is_some_and(|(v, at, _)| v.to_bits() == made.to_bits() && g.frame - at >= crate::game::TEAM_UPDATE)
                    && (made > 0.0 || !d.is_mex() || !paid);
                kept.insert(u, (made, g.frame, sure));
                full(made, sure)
            })
            .sum::<f32>()
            + conv_m.unwrap_or(0.0);
        if any {
            flow
        } else {
            inc
        }
    }

    /// The planning horizon in seconds: what we own (at least the commander's value) over the standing metal income
    /// (`metal_flow`: what we reclaim is paid once and is no income to plan on), plus the
    /// map's diagonal at the speed of their fastest ground raider (or our commander's). Sets the wind forecast's reach
    /// (`wind_h`) to it
    pub fn horizon(&self, g: &Game) -> f32 {
        let com = self.def(self.our_com);
        let owned: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .map(|d| d.value(self.defs.e_per_m))
            .sum::<f32>()
            .max(com.map(|d| d.value(self.defs.e_per_m)).unwrap_or(0.0));
        // the engine's income counts what a builder reclaims. Read here, each wreck the commander took cut the plan's
        // look-ahead from 473-733 s to 74-141 s, a Bot Lab was worth less than nothing on it, and none was built from
        // 5:54 to 10:30 while 1,857 metal ran over a full store (v1a186 f=8700, 11250, 13500-14476, 15045)
        let inc = self
            .m_inc
            .max(com.map(|d| d.make_m).unwrap_or(0.0))
            .max(f32::EPSILON);
        let raid = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| d.mobile && !d.flies && d.is_armed() && !d.commander)
            .map(|d| d.speed)
            .fold(0.0, f32::max)
            .max(com.map(|d| d.speed).unwrap_or(0.0))
            .max(f32::EPSILON);
        // along: a span of time, the map's diagonal at their pace, no trip to a place
        // - and for who grows behind guards (`team::grows`), theirs first: the enemy has to get through them before it. On its own
        // alone the better it grew the shorter it looked: more income, and no army among what it owns. Practice game es_gv_1, T0: 817 s
        // at 1:00, 340 at 9:00, where the same player without the role looked 629, and no Fusion or advanced lab pays back in that
        let h = owned / inc + (self.map.0.hypot(self.map.1)) / raid + self.guard_h;
        // the wind forecast looks as far as the plans do (`Game::wind_ahead`)
        g.wind_h.set(h);
        h
    }

    /// Whether one more look of kind `k` may be taken now (`miss_left`); once not, `miss_over` holds until the pick
    /// ends
    pub fn may_miss(&self, k: usize) -> bool {
        self.may_take(k, 1)
    }

    /// Whether `n` looks of kind `k` that can't be split (one walk over `n` spots) may be taken now: within the kind's
    /// share and the frame's ceiling, or at once whatever they cost until the pick has charged more than its last
    /// attempt (`pick_floor`; none for a new pick, so its first take always goes) - a walk longer than a frame's
    /// ceiling would otherwise never be taken, and it is bounded by the map's spots or sites
    pub fn may_take(&self, k: usize, n: i64) -> bool {
        self.budget.take(k, n, self.period())
    }

    /// a new update: its looks start from none (`Budget::turn`)
    pub fn may_miss_period(&self) {
        self.budget.turn(self.period());
    }

    /// The engine's slow-update period this frame falls in: an order given on any frame of it acts no sooner than its
    /// end, so what a decision weighs (paths, holds, raids) is the same on all its frames. Memos of those kept for one
    /// frame were never reused: the builders pick about once every other frame (rs266 38:00 replayed)
    pub fn period(&self) -> i32 {
        self.epoch / SLOW
    }

    /// The frame a pick weighs the clock at: the one it began on while it is cut short (`memo_period`)
    pub fn pick_clock(&self, now: i32) -> i32 {
        if self.pick_cut.is_some() {
            self.pick_frame.get()
        } else {
            now
        }
    }

    /// The update the look caches hold: the clock's, but while a pick is cut short the one it began in, so what it found
    /// is kept until it ends and it weighs one game throughout. Emptied at each new update, a pick longer than one update
    /// lost its looks and began again, every update: the builders froze (rs266 replayed, 17:00-37:00: no pick in 16
    /// minutes the live game picked in; rs273: 178 picks against 703)
    pub fn memo_period(&self) -> i32 {
        if self.pick_cut.is_some() {
            self.pick_period.get()
        } else {
            self.period()
        }
    }

    /// The stamp a memo of kind `f` holds its answers for (`memo::Forget`); a `Stamp` memo is given its own
    pub fn stamp_of(&self, f: memo::Forget) -> i64 {
        match f {
            memo::Forget::Never | memo::Forget::Stamp => 0,
            memo::Forget::Update => self.memo_period() as i64,
            memo::Forget::News => self.news.get().0,
            memo::Forget::Round => self.plant_round.get().0,
            memo::Forget::SpotNews => self.spot_news.get().0,
            memo::Forget::ConNews => self.con_news.get(),
            memo::Forget::HoldNews => self.hold_news.get().0,
            memo::Forget::Frame => self.epoch as i64,
            memo::Forget::Unused => self.period() as i64
        }
    }

    /// What memo `m` holds for `k` now, its use marked
    pub fn kept<K: std::hash::Hash + Eq, V: Clone>(
        &self,
        m: &memo::Memo<K, V>,
        k: &K
    ) -> Option<V> {
        m.get(self.stamp_of(m.forget), k)
    }

    /// Keep `v` in `m` for `k`, unless the pick was cut while it was worked out (`miss_over`): an answer reached on looks
    /// refused part way is not the answer
    pub fn keep<K: std::hash::Hash + Eq, V>(&self, m: &memo::Memo<K, V>, k: K, v: V) {
        if !self.budget.cut() {
            m.put(k, v);
        }
    }

    /// What `m` holds for `k`, or worked out by `f` as one look of the pick (`LOOK`, timed as `part`) and kept: `none`
    /// when the pick has no look left (it goes on next frame)
    pub fn memo<K: std::hash::Hash + Eq, V: Clone>(
        &self,
        m: &memo::Memo<K, V>,
        k: K,
        part: &'static str,
        none: V,
        f: impl FnOnce() -> V
    ) -> V {
        if let Some(v) = self.kept(m, &k) {
            return v;
        }
        if !self.may_miss(LOOK) {
            return none;
        }
        let t = econ::TimeOnDrop::new(self, part);
        let v = f();
        drop(t);
        self.keep(m, k, v.clone());
        v
    }

    /// After a world read: the pass memos start again, and an immobile unit gone since the last read is noted
    fn new_epoch(&mut self, g: &Game, f: i32) {
        self.epoch = f;
        let now: BTreeMap<i32, (i32, Vec3)> = self
            .world
            .own
            .values()
            .filter(|o| self.def(o.def).is_some_and(|d| !d.mobile))
            .map(|o| (o.id, (o.def, o.pos)))
            .chain(
                self.world
                    .enemies
                    .values()
                    .filter(|e| self.def(e.def).is_some_and(|d| !d.mobile))
                    .map(|e| (e.id, (e.def, e.pos))),
            )
            .collect();
        let gone: Vec<(i32, Vec3)> = self.statics.iter().filter(|(k, _)| !now.contains_key(k)).map(|(_, v)| *v).collect();
        if !gone.is_empty() {
            self.static_gone = f;
            // a site kept is searched again if asked when a removal is within its reach: the squares its search passed
            // over (to the site found, or the whole radius when none) and the two bodies with the spacing between. A
            // removal beyond that frees no square nearer than the kept site. Every kept site let go at any removal on
            // the map, a raid's losses had every builder search all its sites again (gate06 replayed, 22:45: f=40935,
            // 121 searches on one frame)
            // Within reach, the removal frees only its own ground. A kind that needs water (its least water depth, a
            // unit fact) gets nothing from ground shallower than that (the ground read once), one that needs a vent
            // (a Geothermal) nothing but where another Geothermal stood; otherwise one search on that
            // ground for the kind (def, facing) says whether any square was freed for it. None, and the kept answer stands
            // as it was; a map-wide "no site" was searched again at every loss on the map (gate06 replayed: one Geothermal
            // search from the base, 283 times to 25:00, each over a radius of 3,300-13,800)
            let gap = |d: i32| self.spacing(d) as f32 * 8.0;
            let half = |d: i32| self.def(d).map_or(0.0, econ::footprint_half);
            let gone: Vec<(Vec3, f32, i32)> = gone.iter().map(|&(d, p)| (p, half(d), d)).collect();
            let ground = self.ground.get();
            let fits = |d: i32, p: Vec3, gd: i32| {
                let Some(k) = self.def(d) else { return true };
                (k.min_water <= 0.0 || ground.is_none_or(|gr| gr.depth_at(p) >= k.min_water))
                    && (!k.need_geo || self.def(gd).is_some_and(|g| g.need_geo))
            };
            let mut freed: HashMap<(i32, i32, usize), bool> = HashMap::default();
            let mut keep = self.site_keep.borrow_mut();
            keep.retain(|k, v| {
                let at = Vec3::new(k.1 as f32, 0.0, k.2 as f32);
                let hb = half(k.0);
                let reach = v.2.map_or(v.1, |q| q.d2(&at)) + hb + gap(k.0);
                !gone.iter().enumerate().any(|(i, (p, h, gd))| {
                    p.d2(&at) <= reach + h
                        && fits(k.0, *p, *gd)
                        && *freed
                            .entry((k.0, k.3, i))
                            .or_insert_with(|| g.find_build_site(k.0, *p, h + hb + gap(k.0), self.spacing(k.0), k.3).is_some())
                })
            });
            drop(keep);
            // a map-wide none: any removal on the map is within its reach, the same check on the freed ground
            self.site_none.borrow_mut().retain(|&(d, fc)| {
                let hb = half(d);
                !gone.iter().enumerate().any(|(i, (p, h, gd))| {
                    fits(d, *p, *gd)
                        && *freed
                            .entry((d, fc, i))
                            .or_insert_with(|| g.find_build_site(d, *p, h + hb + gap(d), self.spacing(d), fc).is_some())
                })
            });
        }
        self.statics = now;
    }

    /// A part's time, counted as a job (`worst_jobs=` in `[ANV-TIME]`) where `TimeOnDrop` can't hold `self` across it
    fn job_done(&self, name: &'static str, t: std::time::Instant) {
        crate::cause::check(name);
        let mut m = self.job_ms.borrow_mut();
        let e = m.entry(name).or_insert((0.0, 0));
        e.0 += t.elapsed().as_secs_f64() * 1000.0;
        e.1 += 1;
    }

    /// The frame's wall time against the frame's budget (1/30 s): the worst frame of the minute, its split by part and
    /// the frames over budget, logged in `[ANV-TIME]` - a stall is one frame, which a per-minute total hides
    fn frame_cost(&mut self, t0: crate::clock::Instant, f: i32, before: [f64; 5]) {
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if self.frame_tape {
            let now: [i64; KINDS] = std::array::from_fn(|k| self.budget.looks_ever[k].get());
            let army = self.budget.army_ever.get();
            let (l0, a0) = self.frame_looks;
            let parts: Vec<String> = (0..5).map(|i| format!("{:.2}", self.time_ms[i] - before[i])).collect();
            eprintln!(
                "[ANV-FRAME] f={f} ms={ms:.3} parts={} look={} plan={} spot={} site={} walk={} build={} field={} army={}",
                parts.join("/"), now[LOOK] - l0[LOOK], now[PLAN] - l0[PLAN], now[SPOT] - l0[SPOT], now[SITE] - l0[SITE],
                now[WALK] - l0[WALK], now[BUILD] - l0[BUILD], now[FIELD] - l0[FIELD],
                army - a0
            );
            self.frame_looks = (now, army);
        }
        if ms > self.frame_worst.0 {
            let mut parts = [0.0; 5];
            for (i, p) in parts.iter_mut().enumerate() {
                *p = self.time_ms[i] - before[i];
            }
            self.frame_worst_parts = (parts, f);
            let mut jobs: Vec<(f64, u32, &str)> = self
                .job_ms
                .borrow()
                .iter()
                .map(|(k, &(ms, n))| {
                    let (ms0, n0) = self.frame_jobs_start.get(k).copied().unwrap_or((0.0, 0));
                    (ms - ms0, n - n0, *k)
                })
                .filter(|j| j.1 > 0)
                .collect();
            jobs.sort_by(|a, b| b.0.total_cmp(&a.0));
            self.frame_worst_jobs = jobs
                .iter()
                .map(|(ms, n, k)| format!("{k}={ms:.0}/{n}"))
                .collect::<Vec<_>>()
                .join(",");
        }
        self.frame_worst.0 = self.frame_worst.0.max(ms);
        if ms > 1000.0 / FPS as f64 {
            self.frame_worst.1 += 1;
        }
    }

    /// The engine's update: runs `on_frame_in` and adds its time to the profile, slow-update frames apart from the rest
    pub fn on_frame(&mut self, g: &mut Game) {
        let t = std::time::Instant::now();
        let slow = g.frame % SLOW == 0;
        // the ground is read once, a fixed fact, before anything walks on it (`walk_len`): a walk weighed before it was
        // read is measured straight, and the `line` gate ends the game on it
        let _ = start::ground_of(self, g);
        // (a test of the owner's, off in every other game: `hands_over`)
        if !self.hands_over(g) {
            self.on_frame_in(g);
        }
        let us = t.elapsed().as_micros() as u64;
        PROF[slow as usize].fetch_add(us, std::sync::atomic::Ordering::Relaxed);
    }
    /// One update's work: the start store read at the first, the energy stall's begin and end logged, the order watch,
    /// then on the frames due the economy's and the army's passes, our units' targets (`micro`), the enemy memory (units
    /// gone, ghosts) and their income as we read it, and the minute's `[ANV-TIME]` lines; sets the next wake (`next_wake`)
    fn on_frame_in(&mut self, g: &mut Game) {
        let t0 = std::time::Instant::now();
        // the frame's own time (`frame_cost`): in a replay the thread's cycles, not what the machine gave elsewhere
        // (`clock`); two reads a frame, the parts' timers stay on the wall clock (a cycle read each part's entry and exit,
        // millions a minute, doubled the time it measured: rs275 replayed to 5:00, 1569 ms against 705)
        let c0 = crate::clock::Instant::now();
        let f = g.frame;
        // an idle told while an order was on its way is told apart once that wait is over (`idle_late`, in the builders'
        // pass): the event not yet answered wakes the pass, with itself as the cause
        // - and once more when the order is later than the slowest yet (`overdue`): whether a build order arrived is read
        // in a pass alone, so where nothing else happened the wait had no end. The Commander of v1a98's team 0, idle at
        // f=1382 on a spot an ally had taken, stood until a scout of theirs came by at f=3375
        if f % SLOW == 0 && !self.idle_kept.is_empty() {
            let slowest = self.order_delay.max(g.order_delay.get());
            let answer = |(u, k): &(&i32, &(i32, Option<crate::cause::Cause>))| !g.order_on_way(**u) || overdue(f, k.0, slowest);
            if let Some(c) = self.idle_kept.iter().find(answer).and_then(|(_, k)| k.1) {
                self.dirty = true;
                self.econ_dirty = true;
                self.event_news[NEWS_ECON].get_or_insert(c);
                self.event_news[NEWS_WORLD].get_or_insert(c);
            }
        }
        // what a new constructor is worth at the spots, worked out one spot further for the news that changed it. On every
        // frame, not in the pass below: that one runs on every fifteenth, and the set took 434-989 frames to be whole
        // where it has some 120 spots (v1a42 and g8v8b replayed)
        let refreshing = self.cv_next.borrow().is_some() || !self.cv_late.borrow().is_empty();
        if refreshing {
            self.now = f as f32 / FPS;
            let t = std::time::Instant::now();
            let prev = crate::tape::scope_enter("spots");
            self.spot_refresh(g);
            crate::tape::scope_leave(prev);
            self.time_ms[2] += t.elapsed().as_secs_f64() * 1000.0;
        }
        // a pass runs on an engine event only, never on the clock (owner, 2026-12-12: "implement the work done only on events")
        if f % SLOW != 0 || !self.dirty {
            // the army decides on its own frame, the one farthest from the slow passes on either side (7 and 8 frames
            // off). On the slow pass's frame it stacked on the builders' job search: rs266 replayed to 31:00, the worst
            // frame 557 ms (172 ms builders + 378 ms army, f=54360) and 113 frames a minute over the 33 ms a frame has,
            // while the 14 frames between did nothing - the game froze to 1 fps on the owner's machine (2026-12-02). Set
            // by frame number, never by the clock: the same game takes the same decisions on any machine
            // each frame starts with its whole time to count against (`frame_left`)
            self.budget.frame_left.set(FRAME_MS);
            // the army decides again on an event (`army_dirty`: ours made, done, idle, hit or lost; theirs seen, gone or
            // killed) or on an enemy that walked out of what the last decision weighed (`army_moved`), never because time
            // passed: woken every tick while any enemy moved in sight, it decided 60 times a game minute through the
            // whole middle game, 863 `army.attack` calls in v1a12's 17th minute (owner, 2026-12-08: "event-based wherever
            // possible")
            // - and at most once in the time its decision stands (`REDECIDE_FRAMES`): the choice of a round inside it was worked
            // out whole and thrown away (341 `[ANV-HOLDDEC]` in 773 rounds of v1a42 replayed to 21:00, `army.mode` 1,946 and
            // `rd.guard` 2,954 calls in its 20th minute). The news waits for the next round; a unit with nothing to do is
            // answered meanwhile (`army_rest`), and one in contact fights (`micro`)
            let army_due = f % (2 * SLOW) == SLOW / 2 && f >= self.army_next();
            if army_due && self.army_dirty {
                // an enemy the last world read found walked out of what the last decision weighed (`army_moved`)
                let moved = self.army_walked.take();
                // the army's ticks since its last round that had nothing new to decide, told by the frames between them:
                // counted on each tick, the count was work done for no event
                let tick = 2 * SLOW;
                let held = (f - self.army_round) / tick - 1;
                if held > 0 {
                    let why = moved.map_or(format!("event {}", self.army_why), |(id, d, a)| format!("#{id} walked {d:.0} (over {a:.0})"));
                    g.log(&format!("[ANV-HOLD] f={f} held={held} since f={} why={why}", self.army_round + tick));
                    // counted in `[ANV-TIME] jobs` as the ticks held
                    self.job_ms.borrow_mut().entry("army.held").or_insert((0.0, 0)).1 += held as u32;
                }
                self.army_round = f;
                self.army_dirty = false;
                // the army round answers the army's news (`cause`), kept for the run's later frames (`army_run`)
                self.army_cause = self.event_news[NEWS_ARMY].take();
                let _cause = crate::cause::Bound::new(self.army_cause);
                // the one decision round's army branch (`cause::Decider`)
                let _d = crate::cause::Decider::new();
                // what woke it, counted a minute in `[ANV-TIME] jobs` as `army.wake.<event>` (`walked`: an enemy out of what
                // the last decision weighed): the army held no tick of minute 14 of v1a42 replayed (`army.held=0/1`,
                // `army.attack=110`, `att.eval=1508`), and the `[ANV-HOLD]` line names only a wake after a hold
                let woke: &'static str = if moved.is_some() {
                    "army.wake.walked"
                } else {
                    WAKE_NAMES.get(self.army_why.max(0) as usize).copied().unwrap_or("army.wake.other")
                };
                {
                    let mut jm = self.job_ms.borrow_mut();
                    let e = jm.entry(woke).or_insert((0.0, 0));
                    e.1 += 1;
                }
                let mut acc = self.time_ms;
                let before = acc;
                self.frame_jobs_start = self.job_ms.borrow().clone();
                let mut t = t0;
                self.now = f as f32 / FPS;
                // the army decides on the world the slow pass read at this period's start: an order given on any frame of
                // the engine's slow update acts at its end (`period`), so a read 7 frames later weighs the same. Read again
                // here, every unit's place was asked three times a second and grew with the army (rs275 replayed:
                // `Unit_getPos` 13.1k a game minute at 12:00, 24.4k at 19:00)
                acc[0] += t.elapsed().as_secs_f64() * 1000.0;
                t = std::time::Instant::now();
                let prev = crate::tape::scope_enter("army.tick");
                let tp = std::time::Instant::now();
                self.army_tick(g);
                let mut tc = std::time::Instant::now();
                self.carry_out(g);
                self.time_part("army.carry", &mut tc);
                prof(3, tp);
                crate::tape::scope_leave(prev);
                acc[4] += t.elapsed().as_secs_f64() * 1000.0;
                self.time_ms = acc;
                self.frame_cost(c0, f, before);
            } else if f % (2 * SLOW) == SLOW / 2 && self.army_run.is_none() && self.event_news[NEWS_ARMY].is_some() && (!self.army_asking(g).is_empty() || self.raid_seen() || self.army.lent_new || !self.army.escort_new.is_empty()) {
                // between two rounds: the part of a member whose order is over gives it the next one (`army_parts`), for
                // the event that told it over, and the hunt answers a raider come onto our ground (`raid_seen`). The news
                // stays for the round
                let before = self.time_ms;
                self.frame_jobs_start = self.job_ms.borrow().clone();
                let _cause = crate::cause::Bound::new(self.event_news[NEWS_ARMY]);
                let _d = crate::cause::Decider::new();
                self.now = f as f32 / FPS;
                let t = std::time::Instant::now();
                let prev = crate::tape::scope_enter("army.tick");
                self.army_parts(g);
                let mut tc = std::time::Instant::now();
                self.carry_out(g);
                self.time_part("army.carry", &mut tc);
                crate::tape::scope_leave(prev);
                self.time_ms[4] += t.elapsed().as_secs_f64() * 1000.0;
                self.frame_cost(c0, f, before);
            } else if self.army_run.is_some() || !self.pick_queue.is_empty() {
                let before = self.time_ms;
                self.frame_jobs_start = self.job_ms.borrow().clone();
                // the army's run goes on (`army_share`), then the next pick
                if self.army_run.is_some() {
                    // the round's work going on in a later frame: for the event that began it, in the decision round
                    let _cause = crate::cause::Bound::new(self.army_cause);
                    let _d = crate::cause::Decider::new();
                    let t = std::time::Instant::now();
                    let a0 = self.budget.army_ever.get();
                    let prev = crate::tape::scope_enter("army.tick");
                    let tp = std::time::Instant::now();
                    self.army_tick(g);
                    let mut tc = std::time::Instant::now();
                    self.carry_out(g);
                    self.time_part("army.carry", &mut tc);
                    prof(5, tp);
                    crate::tape::scope_leave(prev);
                    // what the army took leaves the pick the rest of the frame
                    self.budget.frame_left.set(self.budget.frame_left.get() - ARMY_MS * (self.budget.army_ever.get() - a0) as f64);
                    self.time_ms[4] += t.elapsed().as_secs_f64() * 1000.0;
                }
                if !self.pick_queue.is_empty() {
                    // the economy round's picks, one builder a frame: for the event that queued them, in the decision round
                    let _cause = crate::cause::Bound::new(self.pick_cause);
                    {
                        // what the pick cut last frame waits for (`Game::wait_for`) and the one walk asked for, read before
                        // it goes on
                        let _reader = crate::cause::Reader::new();
                        let prev = crate::tape::scope_enter("w.ground");
                        g.ask_for(Some((self.budget.miss_over.clone(), self.pick_frame.get())));
                        g.answer_wants();
                        self.read_wrecks(g);
                        g.ask_for(None);
                        self.read_walk(g);
                        crate::tape::scope_leave(prev);
                    }
                    let _d = crate::cause::Decider::new();
                    let t = std::time::Instant::now();
                    let prev = crate::tape::scope_enter("pick");
                    let tp = std::time::Instant::now();
                    self.pick_next(g);
                    self.carry_out(g);
                    prof(4, tp);
                    crate::tape::scope_leave(prev);
                    self.time_ms[2] += t.elapsed().as_secs_f64() * 1000.0;
                }
                self.frame_cost(c0, f, before);
            } else if refreshing {
                self.frame_jobs_start = self.job_ms.borrow().clone();
                self.frame_cost(c0, f, self.time_ms);
            }
            return;
        }
        // the slow pass's own looks are not shared out (no pick runs on its frame)
        self.budget.frame_left.set(f64::INFINITY);
        // the economy's parts run on its events, the fight's on its own
        let (econ, combat) = (self.econ_dirty, self.combat_dirty);
        PARTS[0].fetch_add(econ as u64, std::sync::atomic::Ordering::Relaxed);
        PARTS[1].fetch_add(combat as u64, std::sync::atomic::Ordering::Relaxed);
        self.dirty = false;
        self.econ_dirty = false;
        self.combat_dirty = false;
        // the pass's work answers the news since the last pass, branch by branch (`cause`): the world read the latest
        // event, the economy and the fight theirs. The army's news waits for the army round
        let army_news = self.event_news[NEWS_ARMY];
        let news = std::mem::replace(&mut self.event_news, [None, None, None, army_news]);
        let _cause = crate::cause::Bound::new(news[NEWS_WORLD]);
        // the one world read (`cause::Reader`): the engine is asked from here to `w.rest` only
        let reader = crate::cause::Reader::new();
        let since = self.last_pass;
        self.last_pass = f;
        let tw = std::time::Instant::now();
        let prev = crate::tape::scope_enter("w.econ");
        g.begin_read();
        g.read_econ();
        // where the game put us against where we asked (asked once, at the first world read). The engine places the
        // commander within a ground square of the point sent (v1a52-v1a56: (1251,2701) placed (1250,2700), (852,2392)
        // placed (851,2392)); a refused start is the box's default, far off. Read as refused at over a square: v1a56 was
        // stopped at 0:13 on a 1-elmo move
        if let Some(p) = self.start_sent.take() {
            let at = g.start_pos();
            const SQUARE: f32 = 8.0;
            g.log(&format!(
                "[ANV-START] placed ({:.0},{:.0}) sent ({:.0},{:.0}){}",
                at.x,
                at.z,
                p.x,
                p.z,
                if at.d2(&p) > SQUARE { " REFUSED" } else { "" }
            ));
        }
        g.read_queues();
        self.read_walk(g);
        self.read_ranges(g);
        crate::tape::scope_leave(prev);
        // the starting store is handed out after the AI's init: read it at the first world read, before anything is spent
        if self.start_m < 0.0 {
            self.start_m = g.current(g.res_m);
            g.log(&format!(
                "[ANV-INIT] f={f} startMetal={:.0} startEnergy={:.0}",
                self.start_m,
                g.current(g.res_e)
            ));
        }
        // the energy stall, by the engine's own word: what it paid out (usage) short of what was pulled, read at each
        // world read and written when it begins and when it ends. Work runs on events only (owner, 2026-12-12), so a stall
        // that comes and goes between two events is not seen here: the harness watches the store for the stall gate
        if f > 1 {
            let (pull, used) = (g.pull(g.res_e), g.usage(g.res_e));
            // short of energy only while the store cannot cover the pull over a team update's 15 frames: paid
            // under the pull with energy in store is metal holding the builders back (sim gate 3:54: `e=1089/1450 ...
            // paid=110.8 m=0` read as an energy stall, a metal store at 0 stopping the steps that draw both)
            let short = used + f32::EPSILON.sqrt() * pull.max(1.0) < pull
                && g.current(g.res_e) < pull * 15.0 / FPS as f32;
            match (self.e_stall, short) {
                (None, true) => {
                    self.e_stall = Some(f);
                    g.log(&format!(
                        "[ANV-STALL] f={f} energy begins e={:.0}/{:.0} inc={:.1} pull={:.1} paid={:.1} m={:.0}",
                        g.current(g.res_e),
                        g.storage(g.res_e),
                        g.income(g.res_e),
                        pull,
                        used,
                        g.current(g.res_m)
                    ));
                }
                (Some(f0), false) => {
                    self.e_stall = None;
                    g.log(&format!("[ANV-STALL] f={f} energy ends secs={:.1}", (f - f0) as f32 / FPS as f32));
                }
                _ => {}
            }
        }
        self.job_done("w.econ", tw);
        let tw = std::time::Instant::now();
        // its questions counted under its name (`[ANV-ASK-AGAIN]`), not with the untimed rest
        let prev = crate::tape::scope_enter("w.refresh");
        let allies = self.setup.team_ally.iter().any(|(&t, &a)| t != g.team && Some(&a) == self.setup.team_ally.get(&g.team));
        // the enemies our posts and hunts are after are read for the army's next round: in the passes of the last army tick
        // before it, as that round sends our units to where they are (`World::followed`). Between rounds no order follows
        // them, so no read does
        self.world.followed = if f + 2 * SLOW > self.army_next() {
            self.army.post_rid.values().map(|r| r.0).chain(self.army.hunt.values().copied()).collect()
        } else {
            Default::default()
        };
        self.world.refresh(g, &self.defs, allies);
        crate::tape::scope_leave(prev);
        self.ground_seen(g);
        self.read_trips(g);
        self.read_walks(g);
        self.read_calls(g);
        self.read_scouts(g);
        self.razes_read(g.frame);
        self.new_epoch(g, f);
        self.job_done("w.refresh", tw);
        let tw = std::time::Instant::now();
        let prev = crate::tape::scope_enter("w.captures");
        self.captures(g);
        crate::tape::scope_leave(prev);
        self.job_done("w.captures", tw);
        let tw = std::time::Instant::now();
        let prev = crate::tape::scope_enter("w.read_blips");
        self.read_blips(g);
        crate::tape::scope_leave(prev);
        self.job_done("w.blips", tw);
        let tw = std::time::Instant::now();
        let prev = crate::tape::scope_enter("w.micro");
        let mut fight = self.fight_read(g);
        self.at_work = std::mem::take(&mut fight.at_work);
        self.count_busy(g);
        crate::tape::scope_leave(prev);
        self.job_done("w.micro", tw);
        let tw = std::time::Instant::now();
        // a remembered mobile enemy is gone when all the ground it can have reached since it was last seen lies in our
        // sight now and it isn't there: a player looking at the spot knows (rs069: a Grunt #17273, dead at
        // f=6386, was still intercepted at f=6810; 17 of 43 skip targets at f=21600 were already dead). A blip of an
        // unknown def can be anywhere the fastest of the game's ground units reaches.
        let fastest = self
            .defs
            .all
            .iter()
            .filter(|d| d.mobile && !d.flies)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        let eyes: Vec<(Vec3, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|d| (o.pos, d.los)))
            .filter(|x| x.1 > 0.0)
            .collect();
        let gone: Vec<i32> = self
            .world
            .enemies
            .values()
            .filter(|e| {
                !e.los && !e.radar && !e.building && self.def(e.def).is_none_or(|d| d.mobile)
            })
            .filter(|e| {
                let r = e.uncertainty(&self.defs, f, fastest);
                eyes.iter().any(|(p, los)| p.d2(&e.pos) + r <= *los)
            })
            .map(|e| e.id)
            .collect();
        // a remembered building is gone when its whole body lies in our sight now and we don't see it: it can't have
        // walked, so a look at its spot says it all, as the engine's ghost of it goes when sight comes back (`CUnit` ghosts,
        // `LOS_PREVLOS`). Kept for mobile units only, an extractor of Liduric's our Stumpy killed from outside its sight
        // (dead at f=17306, no `EnemyDestroyed` reached us) was the army's target from 20:00 to 30:00 while 500 of ours stood
        // on its spot, `attack kept (4256,5376) here=0 approach=0` (lid_7, liduric1 replayed in memory)
        let built_gone: Vec<i32> = self
            .world
            .enemies
            .values()
            .filter(|e| !e.los && e.id >= 0)
            .filter_map(|e| self.def(e.def).filter(|d| !d.mobile).map(|d| (e, d.radius)))
            .filter(|(e, r)| eyes.iter().any(|(p, los)| p.d2(&e.pos) + r <= *los))
            .map(|(e, _)| e.id)
            .collect();
        // their commander is one unit, known to exist: remembered at a spot we look at now and not there, the memory is
        // wrong and is dropped, and it stands at their start until seen again. Skipped only while the spot is in sight,
        // the memory came back each time our army walked off, and the army's target flipped every 2-4 s between it and
        // their start, 10 minutes long (rs157 5:07-15:35, `attack (92,1297)` / `(496,1888)`, 40x their army, no building
        // killed); kept, 27 units stood 2.5 min on it (rs154 14:27-16:58)
        let com_gone: Vec<i32> = self
            .world
            .enemies
            .values()
            .filter(|e| !e.los && !e.radar && e.def == self.their_com && e.id >= 0)
            .filter(|e| eyes.iter().any(|(p, los)| p.d2(&e.pos) <= *los))
            .map(|e| e.id)
            .collect();
        for id in gone.into_iter().chain(built_gone).chain(com_gone) {
            if self
                .world
                .enemies
                .remove(&id)
                .is_some_and(|e| e.def == self.their_com)
            {
                g.log(&format!("[ANV-HEARD] f={f} their commander #{id} not where last seen: at their start until seen"));
            }
        }
        self.job_done("w.gone", tw);
        // a walk measured along the straight line since the last update (`walk_len`): said, and the game ends on it
        if let Some(w) = self.line_why.borrow_mut().take() {
            g.log(&format!("[ANV-LINE] f={f} n={} {w}", self.line.get()));
        }
        let tw = std::time::Instant::now();
        self.update_ghosts(g);
        self.job_done("w.ghosts", tw);
        let tw = std::time::Instant::now();
        let seen_com = self
            .world
            .enemies
            .values()
            .map(|e| e.def)
            .find(|&d| self.def(d).is_some_and(|d| d.commander));
        if let Some(d) = seen_com {
            self.learn_commander(d, false);
        }
        let mi = g.income(g.res_m);
        let dt = (f - since).max(0) as f32 / FPS;
        // what they earn, as a player reads it: at least what the extractors of theirs we have seen (and not seen die)
        // yield on their spots, plus their commander; at least what we earn (they play the same map). Taken as what we
        // earn alone, the budget fell to 0 once we had killed more than we earned (rs080: `earned=3979 dead=4075
        // budget=0`, unseen=0 from 9:40 with BARb's income 2.3x ours, 58.7 to 25.0)
        let seen_inc: f32 = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.defs.get(e.def).filter(|d| d.is_mex()).map(|d| (e, d)))
            .map(|(e, d)| {
                let r = (d.xsize.max(d.zsize) * 8) as f32;
                d.extracts
                    * self
                        .spots
                        .iter()
                        .filter(|s| s.pos.d2(&e.pos) <= r)
                        .map(|s| s.metal)
                        .fold(0.0, f32::max)
            })
            .sum::<f32>()
            + self.defs.get(self.their_com).map_or(0.0, |c| c.make_m) * self.their_n as f32;
        // the floor is what our own extractors and commander yield on the same map, not our income: that holds the metal
        // reclaimed from our dead frames too (rs082: `inc=18.9` at 4:00, 3.7x BARb's real, as our lab frames were reclaimed)
        let ours_inc: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.defs.get(o.def).filter(|d| d.is_mex()).map(|d| (o, d)))
            .map(|(o, d)| {
                let r = (d.xsize.max(d.zsize) * 8) as f32;
                d.extracts
                    * self
                        .spots
                        .iter()
                        .filter(|s| s.pos.d2(&o.pos) <= r)
                        .map(|s| s.metal)
                        .fold(0.0, f32::max)
            })
            .sum::<f32>()
            + self.defs.get(self.our_com).map_or(0.0, |c| c.make_m);
        // at its peak: our extractors raided away leave theirs standing (rs082: ours went 3 -> 0 by 4:18, theirs on)
        self.our_peak_inc = self.our_peak_inc.max(ours_inc);
        // ...but no more than the spots we don't hold can yield: two players can't own one spot. Our peak (57.1 from
        // 10:00, 23 extractors) was taken as theirs while BARb earned 41 at 10:00 - the budget read 1.8-4.1x BARb's real
        // army from 4:00 to 16:00 and our army, 1.05-1.48x theirs, stood on defend (rs086, `inc=57.1 earned=7234 ...
        // budget=7062` at 9:47 against a real 1737)
        // at the rate of their own tier-1 extractor (their commander builds it)
        let ext = self
            .their_t1
            .iter()
            .filter_map(|&i| self.defs.get(i))
            .filter(|d| d.is_mex())
            .map(|d| d.extracts)
            .fold(0.0, f32::max);
        let mex_r: Vec<(Vec3, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| {
                self.defs
                    .get(o.def)
                    .filter(|d| d.is_mex())
                    .map(|d| (o.pos, (d.xsize.max(d.zsize) * 8) as f32))
            })
            // ...and our allies' extractors: a spot an ally holds is no more theirs than one we hold (g8v8a, 8v8 on All That
            // Glitters Extended: 40 allied extractors at 5:00 read as spots their chain could claim)
            .chain(self.world.ally_bld.values().filter_map(|&(def, pos)| {
                self.defs.get(def).filter(|d| d.is_mex()).map(|d| (pos, (d.xsize.max(d.zsize) * 8) as f32))
            }))
            .collect();
        // ...and not the spots we have watched stand empty: one seen empty more recently than their quickest constructor can
        // raise their extractor yields nothing for them yet - a player who sees a spot empty knows it isn't theirs
        // (rs106: their income read 64.0 at 13:43, our peak, while BARb earned 46-52; every spot we did not hold counted)
        let claim = self
            .their_t1
            .iter()
            .filter_map(|&i| self.defs.get(i))
            .filter(|d| d.is_mex())
            .map(|d| d.build_time)
            .fold(f32::MAX, f32::min)
            / self
                .their_t1
                .iter()
                .filter_map(|&i| self.defs.get(i))
                .filter(|d| d.mobile && d.builder)
                .map(|d| d.build_speed)
                .fold(0.0, f32::max)
                .max(f32::EPSILON);
        let empty = |s: &Spot| {
            s.looked > 0
                && (f - s.looked) as f32 / FPS < claim
                && !self.world.enemies.values().any(|e| {
                    self.defs.get(e.def).is_some_and(|d| {
                        d.is_mex() && e.pos.d2(&s.pos) <= ((d.xsize.max(d.zsize) * 8) as f32)
                    })
                })
        };
        let free: f32 = self
            .spots
            .iter()
            .filter(|s| !mex_r.iter().any(|(p, r)| p.d2(&s.pos) <= *r) && !empty(s))
            .map(|s| s.metal * ext)
            .sum::<f32>()
            + self.defs.get(self.their_com).map_or(0.0, |c| c.make_m) * self.their_n as f32;
        // ...and at least what their commander has built by now: it walks from their start to the spot it reaches
        // soonest, builds there and walks on, as ours does - spots we hold or have watched stand empty left out. A player
        // knows the other side's commander has not stood still because ours fell behind (rs136: their income read
        // `inc=2.0`, their commander alone, until 2:37 while BARb earned 7.2 from minute 1, and our lab made four
        // Construction Bots before its first Pawn; their commander killed the lab at 3:36)
        let com_chain = self.defs.get(self.their_com).map_or(0.0, |c| {
            let build = self
                .their_t1
                .iter()
                .filter_map(|&i| self.defs.get(i))
                .filter(|d| d.is_mex())
                .map(|d| d.build_time)
                .fold(f32::MAX, f32::min)
                / c.build_speed.max(f32::EPSILON);
            // ...and it is a player's commander: it puts up their lab (their quickest tier-1 lab at its power, once)
            // and the energy that pays each extractor's upkeep (their quickest energy per e/s at its power). Read as
            // extractors back to back, their income was 22.7 at 3:18 against 12.4 true at 3:00 (sim m1v1c), and the
            // tier-2 lab was started at 3:09
            let t1 = || self.their_t1.iter().filter_map(|&i| self.defs.get(i));
            let lab_s = t1().filter(|d| d.factory && !d.mobile && d.build_speed > 0.0)
                .map(|d| d.build_time).fold(f32::INFINITY, f32::min);
            let lab_s = if lab_s.is_finite() { lab_s / c.build_speed.max(f32::EPSILON) } else { 0.0 };
            let e_s = t1().filter(|d| !d.mobile && !d.factory && d.make_e - d.upkeep_e > 0.0)
                .map(|d| d.build_time / (d.make_e - d.upkeep_e)).fold(f32::INFINITY, f32::min);
            let upkeep = t1().filter(|d| d.is_mex()).map(|d| d.upkeep_e.max(0.0)).fold(0.0, f32::max);
            let build = build + if e_s.is_finite() { upkeep * e_s / c.build_speed.max(f32::EPSILON) } else { 0.0 };
            let now = f as f32 / FPS - lab_s;
            // spots we hold are out; a spot we looked at is weighed in the walk itself (below), at the time the chain reaches
            // it. Also dropped from the walk while seen empty within `claim` seconds, it came back when that window closed,
            // its time counted again, and the walk took other spots after it: their income read 20.4, 8.9, 11.2, 6.6, 8.9
            // inside minute 6 against 15.8 true throughout, and the best attack's sign went with it 10 times (sim es25)
            let mut left: Vec<&Spot> = self
                .spots
                .iter()
                .filter(|s| !mex_r.iter().any(|(p, r)| p.d2(&s.pos) <= *r))
                .collect();
            // ...and not their commander alone: every constructor of theirs we know of (in sight now or killed) claims
            // spots beside it, the chain walked at their joint pace. One walker read their income 70.8 at 24:00 against
            // 210.8 true, 43 tier-1 extractors and 27 constructors (v1a50: `inc=70.8(seen=47.9 com=70.8`, harness
            // `mex=43/12 con=27`); their army read 7,718 against 13,485 and ours walked into four Tzars
            // ...each from when it was first known, not from the start: it existed from then at least. Every constructor
            // known read as walking since 0:00, 34 of them in an 8v8 at 5:00 claimed what 42 builders had not (g8v8a:
            // `com=537.9` against 112 true). In the chain's clock (from their lab up), sorted
            let mut starts: Vec<f32> = self.world.enemies.values()
                .filter(|e| self.defs.get(e.def).is_some_and(|d| d.mobile && d.builder && !d.commander))
                .map(|e| e.since as f32 / FPS - lab_s)
                .collect();
            starts.sort_by(|a, b| a.total_cmp(b));
            // ...and one we killed only between the two: counted from 0:00 and after its death, their income read 130.5 at
            // 8:00 against 37.2 true (sim idle54)
            let in_chain = |f: i32| f as f32 / FPS - lab_s;
            starts.extend(self.world.killed_builders.iter().map(|k| in_chain(k.0)));
            starts.sort_by(|a, b| a.total_cmp(b));
            let mut ends: Vec<f32> = self.world.killed_builders.iter().map(|k| in_chain(k.1)).collect();
            ends.sort_by(|a, b| a.total_cmp(b));
            let walkers = |clock: f32| {
                1.0 + (starts.partition_point(|&s| s <= clock) - ends.partition_point(|&s| s <= clock)) as f32
            };
            // ...and a builder of theirs is not only claiming: it raises their energy, labs and towers too. Every building of
            // theirs we know (standing or killed) took its build time at a walker's pace, spent no later than we first saw
            // it, and the walk loses that time there; the energy that pays the claimed extractors' upkeep is in each claim
            // already and is not spent twice. Every walker read as claiming non-stop, their income read 538 at 5:00
            // against 112 true (g8v8a: 8 commanders and 34 constructors had 52 extractors). Taken as the share of their
            // build time known now, applied to the whole walk from 0:00, the opening's extractors were paced at today's
            // mix: 0.87 at 5:00 fell to 0.21 at 7:00 as their labs came in sight, and their income read 2.0-4.3 against
            // 15.8 true with 6 extractors (sim es25, harness `m_inc`)
            // (chain clock when first known, walker seconds, energy producer, lab)
            let mut spent: Vec<(f32, f32, bool, bool)> = self.world.enemies.values().map(|e| (e.def, e.since))
                .chain(self.world.killed_static.iter().copied())
                .filter_map(|(d, since)| self.defs.get(d).filter(|d| !d.mobile && !d.is_mex() && d.build_time > 0.0)
                    .map(|d| (since as f32 / FPS - lab_s, d.build_time / c.build_speed.max(f32::EPSILON),
                              !d.factory && d.make_e - d.upkeep_e > 0.0, d.factory)))
                .collect();
            spent.sort_by(|a, b| a.0.total_cmp(&b.0));
            // each player of theirs walks from their own start, with their own commander, purse and clock; the builders and
            // buildings we know are shared out evenly between them (`est::claims::homes`)
            let homes = self.their_homes();
            let players = homes.len().max(1) as f32;
            // their first lab is in `lab_s` already (the chain's clock starts once it stands): each player's first lab
            // known is off
            for l in spent.iter_mut().filter(|x| x.3).take(homes.len()) {
                l.1 = 0.0;
            }
            let com_m = c.make_m * players;
            // what one claim spends on the energy for its extractor's upkeep (in `build`)
            let upkeep_s = upkeep * if e_s.is_finite() { e_s / c.build_speed.max(f32::EPSILON) } else { 0.0 };
            // ...and it pays for each extractor (with the energy its upkeep takes) out of the share of its metal that we
            // put into ours, both facing the same choices (as the army's `mirror` reads their pace off ours): the rest
            // goes to labs, fighters and towers we have not seen. Claims free of charge, their income read 121.3 at 7:00
            // against 25.0 true (sim idle52, team 1); paid out of all they earned, 82.3 at 7:00 against 31.8 (sim idle53).
            // The share is the one we had put in at that same second, times how eagerly they expand next to us, which our
            // looks tell (`est::claims`). Two players' shares differ 1.4-1.7x in the median 1v1 (368 of them in
            // runs/replays_deep.db, at 4:00-10:00), so ours alone says little: with ours at .27 against .15 theirs, their income
            // read 66 at 6:00 against 24 true, and the army we feared with it (sims sh_0-6)
            let e_m = t1().filter(|d| !d.mobile && !d.factory && d.make_e - d.upkeep_e > 0.0)
                .map(|d| d.cost_m / (d.make_e - d.upkeep_e)).fold(f32::INFINITY, f32::min);
            let paid_m = |d: &Def| d.cost_m + if e_m.is_finite() { d.upkeep_e.max(0.0) * e_m } else { 0.0 };
            let claim_m = t1().filter(|d| d.is_mex()).map(paid_m).fold(f32::INFINITY, f32::min);
            let claim_m = if claim_m.is_finite() { claim_m } else { 0.0 };
            let spot_r = t1().filter(|d| d.is_mex()).map(|d| (d.xsize.max(d.zsize) * 8) as f32).fold(0.0, f32::max);
            // one shot down half built cost the part that was built: counted whole, v1a90's 12 lost frames by 10:00 stood
            // beside 11 finished and doubled the share their pace is read off (64 extractors said, 18 true)
            let on_mex = est::claims::sunk(
                self.world.own.values().filter(|o| o.done).map(|o| (o.def, o.pos, 1.0))
                    .chain(self.world.deaths.iter().map(|d| (d.0, d.1, d.5)))
                    .filter_map(|(d, at, part)| self.defs.get(d).filter(|d| d.is_mex()).map(|d| (at, paid_m(d), part))),
                spot_r,
            );
            let our_earned = self.start_m.max(0.0) + self.our_income_total;
            let now_s = f as f32 / FPS;
            self.mex_pace.borrow_mut().told(now_s, on_mex, our_earned, self.spots.len());
            let pace_m = self.mex_pace.borrow();
            // a spot we saw empty is theirs again from that look on, once a builder of theirs has been back to it: dropped
            // for good at the first look, their income fell the more we looked, from 121.3 at 7:00 to 4.3 at 17:00 against
            // 89.2 true with 33 extractors (sim idle52). In the chain's clock; none for one not looked at or seen taken
            let seen_mex: Vec<(Vec3, f32)> = self.world.enemies.values()
                .filter_map(|e| self.defs.get(e.def).filter(|d| d.is_mex())
                    .map(|d| (e.pos, (d.xsize.max(d.zsize) * 8) as f32)))
                .collect();
            let left: Vec<(&Spot, f32)> = left.drain(..).map(|s| {
                let taken = seen_mex.iter().any(|(p, r)| p.d2(&s.pos) <= *r);
                (s, if s.looked > 0 && !taken { s.looked as f32 / FPS - lab_s } else { f32::NEG_INFINITY })
            }).collect();
            // the walk, at how eagerly they expand: the spots claimed, when each was paid (in the chain's clock: the upgrades
            // below are paid after them), what they yield and the seconds their known buildings took. `line`: the spots
            // are walked in the order given, each with its walk's seconds beside it, and no look moves a claim (what the
            // looks are then held against), each player's own
            type Line<'a> = Vec<(&'a Spot, f32)>;
            let chain = |eager: f32, mut left: Line, mut lines: Option<Vec<Line>>| {
            let mut spent_s = 0.0f32;
            let mut claimed: Vec<Spot> = Vec::new();
            let mut paid_at: Vec<f32> = Vec::new();
            // each starts with what they earned while their lab went up
            let earned = self.start_m.max(0.0) + c.make_m * lab_s;
            let mut fronts: Vec<est::claims::Front> = homes.iter().map(|&at| est::claims::Front {
                at, clock: 0.0, sum: 0.0, earned, claims: 0, next_spent: 0, upkeep_paid: 0.0,
            }).collect();
            for l in lines.iter_mut().flatten() {
                l.reverse();
            }
            // the walkers of one player: their commander and their share of the constructors known
            let walkers = |clock: f32| 1.0 + (walkers(clock) - 1.0) / players;
            est::claims::walk_fronts(&mut fronts, |who, w| {
                // the buildings known by now took their time first (energy past what the claims' upkeep paid)
                while w.next_spent < spent.len() && spent[w.next_spent].0 <= w.clock {
                    let (_, t, energy, _) = spent[w.next_spent];
                    let t = t / players;
                    let t = if energy {
                        let paid = w.upkeep_paid.min(t);
                        w.upkeep_paid -= paid;
                        t - paid
                    } else {
                        t
                    };
                    spent_s += t;
                    let to = w.clock + t / walkers(w.clock);
                    w.earned += (c.make_m + w.sum) * (to - w.clock);
                    w.clock = to;
                    w.next_spent += 1;
                }
                let (at, clock) = (w.at, w.clock);
                if clock > now {
                    return false;
                }
                // when each would stand: the walk and the build at the walkers' pace, and no sooner than its build after we
                // looked at that spot and saw none (v1a12: the chain read 43.3 at 8:00 against 22.7 true, every spot
                // within its walk counted though our eyes had seen them empty)
                let pace = walkers(clock);
                // along: `walk` is the door's, or its bound (`line_own`); `pace` is how many walk at once
                let ends = |walk: f32| clock + (walk + build) / pace;
                let (s, to) = if let Some(l) = lines.as_mut() {
                    let Some((s, walk)) = l[who].pop() else { return false };
                    // along: `walk` is the door's (`walk_own`, read once per spot below); `pace` is how many walk at once
                    (s, clock + (walk + build) / pace)
                } else {
                    // the spot whose claim stands first: walked to only while it can still be the one. Every spot left
                    // walked to at every claim was 8.5 million walks of a 31-minute game (v1a80 replayed)
                    let Some((to, k)) = est::walk::nearest_of(
                        left.len(),
                        |i| est::walk::claim_least(left[i].1, ends(self.line_own(c, at, left[i].0.pos, 0.0))),
                        |i| est::walk::claim_up(left[i].1, ends(self.walk_own(c, at, left[i].0.pos, 0.0)), build),
                    ) else {
                        return false;
                    };
                    (left.swap_remove(k).0, to)
                };
                w.earned += (c.make_m + w.sum) * (to - clock);
                w.clock = to;
                // not paid for yet: it stands once their share for extractors has paid it and those before it
                let need = claim_m * (w.claims + 1) as f32;
                let paid = pace_m.paid_when(eager, to + lab_s, w.earned, c.make_m + w.sum, need, now_s, our_earned) - lab_s;
                if paid > now {
                    return false;
                }
                w.earned += (c.make_m + w.sum) * (paid - to).max(0.0);
                w.clock = to.max(paid);
                paid_at.push(w.clock);
                w.sum += s.metal * ext;
                w.upkeep_paid += upkeep_s;
                w.at = s.pos;
                w.claims += 1;
                claimed.push(s.clone());
                true
            });
            (claimed, paid_at, fronts.iter().map(|w| w.sum).sum::<f32>(), spent_s)
            };
            // how eagerly they expand next to us, by our looks: each spot looked at was taken then or it was not, and the
            // walk says for each whether it was. An extractor of theirs known counts from when we first knew it, one we
            // killed too: the spot is empty by our doing, not by their pace (sim lk_3: killed at 2:29 at (6800,752), looked at
            // 2:32, and their pace read slower for it)
            let looks: Vec<(Vec3, f32, bool)> = left.iter().filter_map(|&(s, _)| {
                let since = self.world.enemies.values()
                    .filter(|e| self.defs.get(e.def).is_some_and(|d| d.is_mex() && e.pos.d2(&s.pos) <= (d.xsize.max(d.zsize) * 8) as f32))
                    .map(|e| e.since).min();
                let killed = self.world.killed_mex.iter().filter(|k| k.0.d2(&s.pos) <= spot_r).map(|k| k.1).min();
                est::claims::look(s.looked, since, killed).map(|(t, taken)| (s.pos, t as f32 / FPS - lab_s, taken))
            }).collect();
            let seen = looks.iter().filter(|o| o.2).count();
            let key = [looks.len(), seen, pace_m.len(), starts.len() + ends.len(), left.len()];
            if self.their_eager.get().1 != key {
                // the spots in the order their walk goes, nearest next, each walk read once; their players take turns
                let (mut rest, mut from) = (left.clone(), homes.clone());
                let mut lines: Vec<Line> = vec![Vec::new(); homes.len()];
                for who in (0..homes.len()).cycle() {
                    let Some(k) = (0..rest.len()).min_by(|&x, &y| rest[x].0.pos.d2(&from[who]).total_cmp(&rest[y].0.pos.d2(&from[who]))) else {
                        break;
                    };
                    let (s, _) = rest.swap_remove(k);
                    lines[who].push((s, self.walk_own(c, from[who], s.pos, 0.0)));
                    from[who] = s.pos;
                }
                let pred = |k: f32| {
                    let (cl, at, _, _) = chain(k, Vec::new(), Some(lines.clone()));
                    looks.iter().filter(|o| cl.iter().zip(&at).any(|(s, &t)| s.pos.d2(&o.0) <= f32::EPSILON && t <= o.1)).count()
                };
                // ...and by each second as many claims, wherever, as extractors of theirs known by it
                let known: Vec<f32> = looks.iter().filter(|o| o.2).map(|o| o.1).collect();
                let made = |k: f32| est::claims::enough(&chain(k, Vec::new(), Some(lines.clone())).1, &known);
                let k = est::claims::eager(pred, made, seen, pace_m.most_eager(our_earned));
                self.their_eager.set((k, key));
            }
            let eager = self.their_eager.get().0;
            let (mut claimed, paid_at, mut sum, spent_s) = chain(eager, left, None);
            // the share of what they earn now that goes into extractors: the upgrades' below
            let share = (pace_m.share(our_earned) * eager).min(1.0);
            self.their_spent_s.set(spent_s);
            // (the claims as forecast, in game seconds: the raid's extractors not yet seen)
            self.their_claims.replace(claimed.iter().zip(paid_at.iter()).map(|(s, &t)| (s.pos, t + lab_s, s.metal * ext)).collect());
            // ...and a player's chain does not stop at the last free spot: once their advanced constructor can stand (their
            // lab, its constructor, the advanced lab it raises, the first advanced constructor out of it), it walks the
            // spots claimed and upgrades each to their best extractor, one after another at its pace. Without it their
            // income stopped at the tier-1 spots, 77.7 at 24:00 against 210.8 true with 12 of their 55 extractors
            // upgraded (v1a50, harness `mex=43/12`). It starts from their tier 2 shown, not from the bare build times: read from
            // those (lab, constructor, advanced lab, its constructor at full pace, ~5 min) their income was 107.6 at 12:00
            // against 46.2 true, their advanced lab up at ~15:00 (v1a50). A player counts the upgrades once anything out
            // of the advanced lab is seen or heard
            let mut up2: Option<(f32, f32, f32, f32)> = None; // (when the first advanced constructor is out, its job's seconds, rate, metal it costs)
            for l in c.options.iter().filter_map(|&o| self.defs.get(o)).filter(|l| l.factory && l.build_speed > 0.0) {
                let l_up = l.build_time / c.build_speed.max(f32::EPSILON);
                for cv in l.options.iter().filter_map(|&o| self.defs.get(o)).filter(|d| d.builder && d.mobile && d.build_speed > 0.0) {
                    let cv_out = l_up + cv.build_time / l.build_speed;
                    for a in cv.options.iter().filter_map(|&o| self.defs.get(o)).filter(|a| a.factory && a.build_speed > 0.0 && !c.options.contains(&a.id)) {
                        let a_up = cv_out + a.build_time / cv.build_speed;
                        if !self.their_t2_at.get().is_finite()
                            && self.world.enemies.values().any(|e| e.def == a.id || a.options.contains(&e.def))
                        {
                            self.their_t2_at.set(f as f32 / FPS);
                        }
                        let shown = self.their_t2_at.get();
                        if !shown.is_finite() {
                            continue;
                        }
                        for cv2 in a.options.iter().filter_map(|&o| self.defs.get(o)).filter(|d| d.builder && d.mobile && d.build_speed > 0.0) {
                            let out = (a_up + cv2.build_time / a.build_speed).max(shown + lab_s);
                            for m2 in cv2.options.iter().filter_map(|&o| self.defs.get(o)).filter(|d| d.is_mex() && d.extracts > ext) {
                                let job = m2.build_time / cv2.build_speed;
                                if up2.is_none_or(|u| (out, job) < (u.0, u.1)) {
                                    up2 = Some((out, job, m2.extracts, paid_m(m2)));
                                }
                            }
                        }
                    }
                }
            }
            if let Some((out, job, ext2, cost2)) = up2 {
                let adv = 1.0 + self.world.enemies.values()
                    .filter(|e| self.defs.get(e.def).is_some_and(|d| d.mobile && d.builder && !d.commander && d.extracts == 0.0
                        && d.options.iter().any(|&o| self.defs.get(o).is_some_and(|m| m.is_mex() && m.extracts > ext))))
                    .count() as f32;
                let mut t = out - lab_s;
                let mut at = self.enemy_home;
                // ...and each upgrade is paid for, as each claim is: out of the share of their income that we put into
                // extractors, from the first advanced constructor out, less what the tier-1 claims took after it. The game
                // gives back the extractor under it (`unit_mex_upgrade_reclaimer.lua`: `AddTeamResource` of its cost).
                // Upgraded free, at the walk's pace alone, their income read 263.6 at 23:00 against 130.5 true, with 11
                // of their extractors upgraded; their army read 34,028 against 1,810, and ours held home while 5.9x the
                // larger (sim ro7, b8c47c8+)
                let net = (cost2 - claim_m).max(0.0);
                let mut bank2 = -claim_m * paid_at.iter().filter(|&&p| p > t).count() as f32;
                while !claimed.is_empty() {
                    let k = (0..claimed.len()).min_by(|&x, &y| claimed[x].pos.d2(&at).total_cmp(&claimed[y].pos.d2(&at))).unwrap_or(0);
                    let s = claimed.swap_remove(k);
                    let to = t + (self.walk_own(c, at, s.pos, 0.0) + job) / adv;
                    bank2 += (com_m + sum) * share * (to - t);
                    t = to;
                    // not paid for yet: it stands once what comes in has paid the rest
                    if bank2 < net {
                        t += (net - bank2) / ((com_m + sum) * share).max(f32::EPSILON);
                        bank2 = net;
                    }
                    if t > now {
                        break;
                    }
                    bank2 -= net;
                    sum += s.metal * (ext2 - ext);
                    at = s.pos;
                }
            }
            sum + com_m
        });
        // (no extractor known for them yet: no cap to read)
        let floor = if ext > 0.0 { self.our_peak_inc.min(free) } else { self.our_peak_inc };
        self.their_inc_parts = [seen_inc, com_chain, floor, self.their_spent_s.get(), 0.0];
        // ...and what we have seen of theirs was paid for: all of it, standing or killed, less the metal they started with,
        // is the least they have earned, and over the game so far the least pace they earned it at. Without it their
        // income read 4.3 at 17:00 and all they ever earned 31,041, beside 41,437 of theirs seen (89.2 and 69,050 true):
        // a look at them was worth 0, and their army was reckoned at that pace (sim idle52, the idle stop at 17:47)
        let known: f32 = self.world.enemies.values().map(|e| e.def)
            .chain(self.world.killed_static.iter().map(|k| k.0))
            .filter_map(|d| self.defs.get(d).filter(|d| !d.commander).map(|d| d.cost_m))
            .sum::<f32>() + self.world.killed_army_m + self.world.killed_builder_m;
        let paid = (known - self.start_m.max(0.0)).max(0.0);
        let shown_inc = paid / (f as f32 / FPS).max(1.0 / FPS);
        self.their_inc_parts[4] = shown_inc;
        self.their_m_inc = seen_inc.max(com_chain).max(floor).max(shown_inc);
        // the claims forecast, told when their number changes, so each is closed against where theirs stood then
        // (`tools/claim_close.py`)
        let told = self.their_claims.borrow().len();
        if told != self.claims_told {
            self.claims_told = told;
            let at = self.their_claims.borrow().iter().map(|(p, t, _)| format!("{:.0},{:.0},{:.0}", p.x, p.z, t)).collect::<Vec<_>>().join(";");
            let (k, by) = self.their_eager.get();
            g.log(&format!("[ANV-CLAIM] f={} n={told} at={at} eager={k:.2} looked={} taken={}", g.frame, by[0], by[1]));
        }
        self.their_income_total = (self.their_income_total + self.their_m_inc * dt).max(paid);
        self.m_inc = self.metal_flow(g, mi);
        self.our_income_total += self.m_inc * dt;
        self.h = self.horizon(g);
        self.now = g.frame as f32 / FPS;
        // what our eyes cover now: a spot inside some unit's sight radius is seen this frame
        let eyes: Vec<(Vec3, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.defs.get(o.def).map(|d| (o.pos, d.los)))
            .collect();
        for s in self.spots.iter_mut() {
            if eyes.iter().any(|(p, r)| p.d2(&s.pos) <= *r) {
                s.looked = f;
            }
        }
        // where the frame's time goes, logged each minute (`[ANV-TIME]`): a part whose cost grows with the game shows
        // there before the game slows (rs099: 976 real s for game minute 16, and nothing said which part)
        let lap = |i: usize, t: &mut std::time::Instant, acc: &mut [f64; 5]| {
            acc[i] += t.elapsed().as_secs_f64() * 1000.0;
            *t = std::time::Instant::now();
        };
        self.job_done("w.rest", tw);
        // the queues of the builders whose orders are watched, for the decision round to answer (`answer_orders`)
        let tw = std::time::Instant::now();
        let prev = crate::tape::scope_enter("w.orders");
        let order_reads = self.read_orders(g);
        crate::tape::scope_leave(prev);
        self.job_done("w.orders", tw);
        drop(reader);
        let (mut t, mut acc) = (t0, self.time_ms);
        let before = acc;
        self.frame_jobs_start = self.job_ms.borrow().clone();
        // an enemy the read found walked out of what the army's last decision weighed: the army decides again at its
        // round, for the event that brought the read
        if !self.army_dirty {
            self.army_walked = self.army_moved();
            if self.army_walked.is_some() {
                self.army_dirty = true;
                self.event_news[NEWS_ARMY] = news[NEWS_WORLD];
            }
        }
        {
            let _d = crate::cause::Decider::new();
            self.give_due(g);
            self.answer_orders(g, order_reads);
            // what each fighter in contact shoots at and where it steps, from what the read found of the fight
            let tw = std::time::Instant::now();
            let prev = crate::tape::scope_enter("micro");
            self.micro(g, fight);
            crate::tape::scope_leave(prev);
            self.job_done("micro", tw);
            self.carry_out(g);
        }
        self.refine_enemy_home();
        self.log_ruled(g);
        lap(0, &mut t, &mut acc);
        if combat {
            let _c = crate::cause::Bound::new(news[NEWS_FIGHT]);
            let _d = crate::cause::Decider::new();
            self.safety(g);
            self.carry_out(g);
        }
        // a builder the fight just let go is the economy's in this same pass, for the event the fight answered. What the
        // economy had to do was read before the fight ran, so a builder freed with no economy event of its own waited
        // a whole pass more (sim idle28: the commander freed at f=14925, queued at 14940, the idle stop at 8:19)
        let freed = std::mem::take(&mut self.econ_dirty);
        let econ_news = if econ { news[NEWS_ECON] } else { news[NEWS_FIGHT] };
        let econ = econ || freed;
        // theirs: energy kept to their metal as ours is to our metal - their metal income is what we read of their economy
        // (extractors and commander seen). Our whole energy income read as theirs paid BARb's D-gun 0.9 shots a second:
        // rs211 f=22740 `e=447` while BARb earned 200 (metal 7.2 vs our 18.3), and its commander alone read dps 1519 -
        // a 4799 front against an army of 1577 - turning the attack on it (ours 6433) to defend
        // - and spent as we spend ours: only the part the other draws leave pays a shot, as ours is paid (`e_ours`). Their
        // whole income read as free paid the D-gun every reload for the whole fight: vs99 9:34 `e_inc=921` against
        // 500 a shot, their commander read 1237 dps against their whole army's 1004, and every attack of an army 1.8x
        // theirs read `None` (`gs_min=6515`, g=5815 with g_army=3342) while 3 Gators killed 12 extractors and
        // constructors (9:30-11:30); their commander killed 0-3 of ours a game in vs95-vs99, one with the D-gun
        self.defs.e_ours = (g.income(g.res_e) - g.usage(g.res_e)).max(0.0);
        self.defs.e_inc = self.defs.e_ours * self.their_m_inc / self.m_inc.max(f32::EPSILON);
        self.defs.e_sto_ours = g.current(g.res_e);
        {
            let (w, a, b) = self.e_low.get();
            let now = g.frame / crate::game::TEAM_UPDATE;
            let e = self.defs.e_sto_ours;
            self.e_low.set(if now == w { (w, a.min(e), b) } else { (now, e, if now == w + 1 { a } else { e }) });
        }
        // theirs: the storage of what we have seen of them, read as full, on the store every team has by the setup (the
        // seen storages alone were 100 at vs99 9:34, under one 500-energy shot: the engine fires a shot only from what
        // the store holds)
        if self.e_sto_base.is_none() && self.world.own.values().any(|o| o.done) {
            let units: f32 = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| self.def(o.def))
                .map(|d| d.storage_e)
                .sum();
            self.e_sto_base = Some((g.storage(g.res_e) - units).max(0.0));
        }
        self.defs.e_sto_theirs = self.e_sto_base.unwrap_or(0.0)
            + self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .map(|d| d.storage_e)
            .sum::<f32>();
        if combat {
            let _c = crate::cause::Bound::new(news[NEWS_FIGHT]);
            let _d = crate::cause::Decider::new();
            self.dgun(g);
            self.carry_out(g);
        }
        lap(1, &mut t, &mut acc);
        if econ || combat {
            let (_, raider, ready) = self.spot_hold(g);
            self.raid_home = self.raid_first(g, self.home, ready, raider).0;
            // the force values read it (`force_ctx`): those taken earlier this frame (the D-gun's) are stale
            *self.force_cache.borrow_mut() = None;
        }
        // the plants and the builders are one decision (the owner, 2026-12-14: "why did you vive plant it's own brain?"):
        // the free builders are priced, then the plants choose knowing that work, then the work is split (`next_phase`).
        // With no builder to price the plants are decided at once
        // one round at a time: what happens while command still decides the last one is the next round's news, so no builder or
        // plant gets work from a second round the first doesn't know (`econ_open`, `carry_out`)
        let econ = if econ && self.econ_open() {
            self.dirty = true;
            self.econ_dirty = true;
            self.event_news[NEWS_ECON] = self.event_news[NEWS_ECON].or(econ_news);
            self.event_news[NEWS_WORLD] = self.event_news[NEWS_WORLD].or(econ_news);
            false
        } else {
            econ
        };
        if econ {
            let _c = crate::cause::Bound::new(econ_news);
            let _d = crate::cause::Decider::new();
            self.builders(g);
            self.plants_due = true;
            if self.pick_queue.is_empty() {
                self.next_phase(g);
            }
            self.carry_out(g);
            // what our jobs leave over goes to the ally who is short of it
            self.share(g);
            // the picks it queued are weighed on the frames after, for this event
            self.pick_cause = crate::cause::now();
        }
        // a building or a unit begun since the last ranking draws now, so who builds first is decided again at once: a round
        // may be a minute away. While a round is open its own end ranks them (`next_phase`)
        if self.pick_queue.is_empty() && !self.plants_due {
            if let Some(begun) = self.prio_due.take() {
                let _c = crate::cause::Bound::new(Some(begun));
                let _d = crate::cause::Decider::new();
                self.priorities(g);
            }
        }
        // an ally's lab is paid as it builds, not once a round
        self.pay_on(g);
        // and so is the energy an ally's idle metal waits for
        self.stream_on(g);
        // what the pass's events changed for a new constructor's spots starts their next set now, not at the next pick
        // (`spot_news_read`)
        self.spot_news_read(g);
        lap(3, &mut t, &mut acc);
        lap(2, &mut t, &mut acc);
        // the economy forecast, logged at the harness's own sampling of the truth (live_series: every 5 game seconds)
        // so `examples/sim_check.rs` can replay the model against what happened
        // a cadence line is due when its mark was crossed since the last pass: no pass runs for a log's sake
        let crossed = |n: i32| f / n > since / n;
        if crossed(60 * FPS as i32) {
            let s = std::mem::take(&mut *self.searches.borrow_mut());
            let ends = std::mem::take(&mut *self.search_ends.borrow_mut());
            let mut v: Vec<(i32, u32)> = s.into_iter().collect();
            v.sort_by(|a, b| b.1.cmp(&a.1));
            let names: Vec<String> = v
                .iter()
                .map(|&(b, n)| {
                    let d = self.world.own.get(&b).and_then(|o| self.def(o.def)).map_or("?", |d| d.name.as_str());
                    let ends: Vec<String> =
                        ends.iter().filter(|((u, _), _)| *u == b).map(|((_, h), k)| format!("{h}:{k}")).collect();
                    format!("{d}#{b}={n}({})", ends.join(","))
                })
                .collect();
            g.log(&format!("[ANV-SEARCH] m={} total={} {}", f / (60 * FPS as i32) - 1, v.iter().map(|x| x.1).sum::<u32>(), names.join(" ")));
        }
        if crossed(5 * FPS as i32) {
            let eco = self.eco(g);
            let st = self.sim_state_planned(g, &eco, None);
            let o = st.run(30.0);
            // and further out, where the builders' plans rather than the jobs under way claim the metal: the store stood near
            // 1,000 from 5:00 to 10:00 while the round read nothing thrown away (sims cal11_1-16; right at 30 s)
            let far = {
                let (a, b) = (st.run(60.0), st.run(90.0));
                (a.m, b.m, b.m_waste)
            };
            // and what the engine measures drawn now against the flows' own sum: a flow that draws nothing in truth (a lab
            // between orders, a builder blocked) shows as model > use (rs122 4:30: 366 energy/s of flows, the store full)
            let (fm, fe) = st
                .flows
                .iter()
                .enumerate()
                .filter(|(i, x)| x.start <= 0.0 && x.left > 0.0 && st.after.get(*i).is_none_or(|a| a.is_none()))
                .map(|(_, x)| x)
                .fold((0.0, 0.0), |a, x| (a.0 + x.m, a.1 + x.e));
            // the wind as the engine reports it, and whether a wind generator can be built: on a map whose turbines the game
            // blocks (Comet Catcher, wind 1-4: `[ANV-INIT] blocked by the game: ...armwin`) it is weather, no energy of ours
            // (owner, 2026-12-08: "there is no wind on comet catcher" / "the wind blow chart should probably also be there")
            let wind = format!(
                " | wind now={:.1} ahead={:.1} h={:.0} turbines={}",
                g.wind_now(),
                g.wind_ahead(f32::INFINITY),
                g.wind_h.get(),
                if self.defs.wind_buildable() { "yes" } else { "blocked" }
            );
            // the lowest the forecast's energy store stands within the 30 s, and the second: the store at 30 s alone read 4,141
            // while the store ran 1,585 -> 325 in 5 s to the stall, so no line said whether the model saw the drain (sim shot31
            // f=35400, the stall stop at 19:48)
            let elow = o.e_path.iter().enumerate().fold((0usize, f32::INFINITY), |b, (i, &v)| if v < b.1 { (i, v) } else { b });
            g.log(&format!(
                "[ANV-SIM] f={f} {} | in30 m={:.0} e={:.0} elow={:.0}@{} wasteM={:.0} missE={:.1} | now flows={fm:.1}/{fe:.1} use={:.1}/{:.1} pull={:.1}/{:.1}{wind} | far m60={:.0} m90={:.0} waste90={:.0}",
                st.line(), o.m, o.e, elow.1, elow.0, o.m_waste, o.e_missing, g.usage(g.res_m), g.usage(g.res_e), g.pull(g.res_m), g.pull(g.res_e), far.0, far.1, far.2,
            ));
            // the energy drawn now by origin, as the model holds it (each flow's `who`, the upkeep, the converters' gadget
            // figure `mmUse`), against the engine's measured use: `rest` is what the model does not hold (shots that cost
            // energy, a cloak, a shield). Owner, 2026-12-08: "there should be an energy draw chart on the web interface split
            // by origin"; "con turrets and rezbots draw energy"; "some armada units draw energy firing"
            let mut by = [0.0f32; 6];
            for (i, x) in st.flows.iter().enumerate() {
                if x.start <= 0.0 && x.left > 0.0 && st.after.get(i).is_none_or(|a| a.is_none()) {
                    by[(x.who as usize).min(5)] += x.e;
                }
            }
            // what the forecast has each origin draw a second over its 30 s: read against the `use` the next six of these
            // lines measure, it says whose jobs it starts too soon or too many of. The forecast's store ended 480-1,021
            // energy under the true one at 8:00-10:00 (sims cal6_1-16), jobs refused for shortages that never came
            let mut ahead = [0.0f32; 6];
            for (i, x) in st.flows.iter().enumerate() {
                let begins = match st.after.get(i).copied().flatten() {
                    Some((j, walk)) => o.done.get(j).copied().unwrap_or(f32::INFINITY) + walk,
                    None => x.start,
                };
                let secs = x.left.min(30.0 - begins).max(0.0);
                ahead[(x.who as usize).min(5)] += if secs > 0.0 { x.e * secs / 30.0 } else { 0.0 };
                // what it draws itself once it stands
                let then = 30.0 - o.done.get(i).copied().unwrap_or(f32::INFINITY);
                ahead[0] += if then > 0.0 { x.then_e * then / 30.0 } else { 0.0 };
            }
            // the gadget's figure as the world read has it (`metal_flow_read`; none read yet: NaN, taken as 0), only
            // while a converter of ours stands
            let conv = if st.conv_e > 0.0 { self.mm_use_seen.get().0.max(0.0) } else { 0.0 };
            let upkeep = eco.e_upkeep.max(0.0);
            let use_e = g.usage(g.res_e);
            let held: f32 = by.iter().sum::<f32>() + conv + upkeep;
            g.log(&format!(
                "[ANV-EUSE] f={f} use={use_e:.1} com={:.1} con={:.1} nano={:.1} lab={:.1} raise={:.1} upkeep={upkeep:.1} conv={conv:.1} rest={:.1} waits={:.2} pE={:.3} ahead={:.0}/{:.0}/{:.0}/{:.0}/{:.0}/{:.0}",
                by[sim::WHO_COM as usize], by[sim::WHO_CON as usize],
                by[sim::WHO_NANO as usize], by[sim::WHO_LAB as usize],
                by[sim::WHO_RAISE as usize],
                use_e - held,
                // the share of the metal left over that waits for energy, and the price it gives energy (`Eco::held`)
                eco.held, eco.p_e,
                // commander, constructors, turrets, labs, raises, then what stands only later
                ahead[sim::WHO_COM as usize], ahead[sim::WHO_CON as usize], ahead[sim::WHO_NANO as usize],
                ahead[sim::WHO_LAB as usize], ahead[sim::WHO_RAISE as usize], ahead[0]
            ));
        }
        // the raid forecast, logged every 30 game seconds: what can stand at the middle of the map (the edge of our
        // half) now and 30, 60 and 120 s from now, as raid_by reads it; tools/raid_check.py sets it against the enemy
        // fighters that really stood on our half then (owner, 2026-12-01: "nothing is to be left unmodelled, always have
        // feedback")
        if crossed(30 * FPS as i32) {
            let (_, _, ready) = self.spot_hold(g);
            // the clock of their first fighter, as raid_by reads it
            let mid = Vec3 {
                x: (self.home.x + self.enemy_home.x) / 2.0,
                y: 0.0,
                z: (self.home.z + self.enemy_home.z) / 2.0,
            };
            let fc: Vec<String> = [0.0f32, 30.0, 60.0, 120.0]
                .iter()
                .map(|&t| {
                    let r = self.raid_by(g, mid, t, self.their_first());
                    // their commander apart (`c`): it costs as much as twenty raiders, and raid_check shows it apart
                    let com = r.iter().any(|x| self.def(x.0).is_some_and(|d| d.commander));
                    let (n, m) = r
                        .iter()
                        .filter(|x| self.def(x.0).is_some_and(|d| !d.commander))
                        .fold((0.0, 0.0), |a, &(i, k)| {
                            (a.0 + k, a.1 + k * self.def(i).map_or(0.0, |d| d.cost_m))
                        });
                    format!("+{t:.0}:{n:.1}/{m:.0}{}", if com { "c" } else { "" })
                })
                .collect();
            g.log(&format!(
                "[ANV-RAID] f={f} ready={ready:.0} mid={:.0},{:.0} their_home={:.0},{:.0} n/metal {}",
                mid.x,
                mid.z,
                self.enemy_home.x,
                self.enemy_home.z,
                fc.join(" ")
            ));
        }
        lap(4, &mut t, &mut acc);
        self.time_ms = acc;
        self.frame_cost(c0, f, before);
        if crossed(60 * FPS as i32) {
            self.last_check = f;
            self.check(g);
            let a = self.time_ms;
            g.log(&format!(
                "[ANV-TIME] f={f} ms per minute: world={:.0} safety={:.0} builders={:.0} factories={:.0} army={:.0} total={:.0} own={} enemies={} worst={:.0} over={} worst_at={} worst_parts={:.0}/{:.0}/{:.0}/{:.0}/{:.0} worst_jobs={}",
                a[0], a[1], a[2], a[3], a[4], a.iter().sum::<f64>(), self.world.own.len(), self.world.enemies.len(),
                self.frame_worst.0, self.frame_worst.1, self.frame_worst_parts.1,
                self.frame_worst_parts.0[0], self.frame_worst_parts.0[1], self.frame_worst_parts.0[2],
                self.frame_worst_parts.0[3], self.frame_worst_parts.0[4], self.frame_worst_jobs
            ));
            self.time_ms = [0.0; 5];
            self.frame_worst = (0.0, 0);
            let parts: Vec<String> = self
                .job_ms
                .borrow()
                .iter()
                .map(|(k, (ms, n))| format!("{k}={ms:.0}/{n}"))
                .chain(
                    self.asked_by
                        .borrow()
                        .iter()
                        .map(|((k, w), (ms, n))| format!("{k}@{w}={ms:.0}/{n}")),
                )
                .collect();
            self.asked_by.borrow_mut().clear();
            // offline, the engine calls each part made by callback, most first: the line's `q:callback@part=ms/calls`
            let mut by = crate::tape::take_by();
            by.sort_by_key(|b| std::cmp::Reverse(b.1 .0));
            let parts: Vec<String> = parts
                .into_iter()
                .chain(by.iter().map(|((w, k), (n, ns))| {
                    format!("q:{}@{w}={:.0}/{n}", k.replace(' ', "_"), *ns as f64 / 1e6)
                }))
                .collect();
            // (the most spots worked out for a new constructor in one frame: `perf_check` fails on a burst)
            let (at, most, all) = self.spots_most.replace((0, 0, 0));
            g.log(&format!("[ANV-SPOTS] f={f} most={most} at={at} all={all}"));
            g.log(&format!(
                "[ANV-TIME] f={f} jobs ms/calls: {}",
                parts.join(" ")
            ));
            self.job_ms.borrow_mut().clear();
            // the frames questions were asked in, those asked too soon after another (`cause::ASK_FRAMES`) and by whom,
            // most first: `tools/calls_gate.py` and the stop gate `asking` refuse any
            let asking = crate::cause::take_asking();
            let mut early: Vec<_> = asking.by.iter().collect();
            early.sort_by_key(|x| std::cmp::Reverse(*x.1));
            g.log(&format!(
                "[ANV-ASKING] f={f} frames={} early={} questions={} by={}",
                asking.frames,
                asking.early,
                early.iter().map(|x| *x.1).sum::<u32>(),
                if early.is_empty() {
                    "-".to_string()
                } else {
                    early.iter().map(|((k, p), n)| format!("{k}@{p}:{n}")).collect::<Vec<_>>().join(",")
                }
            ));
            // the minute's engine questions and events: what the event model asks of the engine, against what happened
            use crate::ffi::events::*;
            let names = [
                (EVENT_UPDATE, "update"), (EVENT_UNIT_CREATED, "created"), (EVENT_UNIT_FINISHED, "finished"),
                (EVENT_UNIT_IDLE, "idle"), (EVENT_UNIT_MOVE_FAILED, "move_failed"), (EVENT_UNIT_DAMAGED, "damaged"),
                (EVENT_UNIT_DESTROYED, "destroyed"), (EVENT_UNIT_GIVEN, "given"), (EVENT_UNIT_CAPTURED, "captured"),
                (EVENT_ENEMY_ENTER_LOS, "enter_los"), (EVENT_ENEMY_LEAVE_LOS, "leave_los"),
                (EVENT_ENEMY_ENTER_RADAR, "enter_radar"), (EVENT_ENEMY_LEAVE_RADAR, "leave_radar"),
                (EVENT_ENEMY_DAMAGED, "enemy_damaged"), (EVENT_ENEMY_DESTROYED, "enemy_destroyed"),
                (EVENT_WEAPON_FIRED, "fired"), (EVENT_SEISMIC_PING, "seismic"), (EVENT_COMMAND_FINISHED, "cmd_done"),
                (EVENT_ENEMY_CREATED, "enemy_created"), (EVENT_ENEMY_FINISHED, "enemy_finished"),
            ];
            let by: Vec<String> = names
                .iter()
                .filter(|(t, _)| self.ev_n[*t as usize] > 0)
                .map(|(t, n)| {
                    let k = *t as usize;
                    format!("{n}:{}/{:.0}ms/{:.0}ms", self.ev_n[k], self.ev_ns[k] as f64 / 1e6, self.ev_max[k] as f64 / 1e6)
                })
                .collect();
            let ev: u32 = self.ev_n.iter().enumerate().filter(|(t, _)| *t as i32 != EVENT_UPDATE).map(|(_, n)| n).sum();
            g.log(&format!(
                "[ANV-RATE] f={f} q={} q_ms={:.0} ev={ev} orders={} by={} orders_by={}",
                self.q_n,
                self.q_ns as f64 / 1e6,
                g.orders_take(),
                if by.is_empty() { "-".to_string() } else { by.join(",") },
                {
                    let ob: Vec<String> = g.orders_by_take().iter().map(|(k, n)| format!("{k}:{n}")).collect();
                    if ob.is_empty() { "-".to_string() } else { ob.join(",") }
                }
            ));
            // the minute's orders refused by the chain of command (`chain`)
            {
                let mut n = self.chain_n.borrow_mut();
                let refused: Vec<String> = n.iter().map(|(k, c)| format!("{}>{}:{c}", k.0, k.1)).collect();
                g.log(&format!(
                    "[ANV-CHAIN] f={f} refused={}",
                    if refused.is_empty() { "-".to_string() } else { refused.join(",") }
                ));
                n.clear();
            }
            self.ev_n = [0; 32];
            self.ev_ns = [0; 32];
            self.ev_max = [0; 32];
            self.q_n = 0;
            self.q_ns = 0;
        }
    }

    /// What the engine holds of the orders still watched (`order_watch`), read by the world read for
    /// `answer_orders`. An AI's orders reach the units through the net, in the order given, 15-62 frames later in a fast
    /// headless game (rs080: 35 of 36 orders read as dropped at the next slow update arrived after it). Read when an event
    /// brings a pass, never on an order's own clock: read at every update, 724 of 729 queue reads of the first minute were
    /// the answer had (v1a42 replayed, `Unit_getCurrentCommands@update`)
    fn read_orders(&self, g: &Game) -> OrderReads {
        let f = g.frame;
        // held: the unit's queue has this build in it (a build's command id is minus the def), not merely some
        // order - a guarding builder holds its guard before ours arrives (rs081: two orders read as lost, as a
        // builder's guard counted as the later order held; they arrived 31 and 43 frames on)
        let has = |g: &Game, u: i32, def: i32| g.unit_orders(u).iter().any(|o| o.0 == -def);
        // this very order: the build at its site (a re-pick may give the same building elsewhere)
        let has_at = |g: &Game, u: i32, def: i32, pos: Vec3| {
            g.unit_orders(u).iter().any(|o| {
                o.0 == -def
                    && o.1.len() >= 3
                    && (o.1[0] - pos.x).abs() < 1.0
                    && (o.1[2] - pos.z).abs() < 1.0
            })
        };
        // or the building stands there already: the order ended in it
        let standing = |def: i32, pos: Vec3| {
            let r = self
                .def(def)
                .map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
            self.world
                .own
                .values()
                .any(|q| q.def == def && q.pos.d2(&pos) < r)
        };
        // the queue is read at each pass past the slowest arrival yet, until the order is there or known refused; before
        // that at none, as an order held sooner changes no measure (gate11 replayed, 18:00: read at every update,
        // `Unit_CurrentCommand_getId@update` 2,226 of 2,355 the answer it had). One an order sent later has overtaken
        // has landed: read at once
        let delay = self.order_delay;
        let due = |w: &(i32, i32, i32, Vec3, bool, i32)| {
            // - and at every pass while the slowest is only a bound (`order_loose`)
            delay == 0 || self.order_loose || self.order_heard > w.1 || f - w.1 > delay
        };
        let watch = self
            .order_watch
            .iter()
            .map(|w| {
                let stand = standing(w.2, w.3);
                (stand, (stand || due(w)).then(|| (has(g, w.0, w.2), has_at(g, w.0, w.2, w.3))))
            })
            .collect();
        // the walk behind a resend: in the queue, or walked (the unit stands on it, within its body and what it walks
        // between two passes)
        let seen = self
            .order_watch
            .iter()
            .map(|w| {
                w.5 > 0
                    && self.order_witness.get(&w.0).is_some_and(|p| {
                        g.unit_orders(w.0).iter().any(|o| {
                            o.0 == crate::game::CMD_MOVE && o.1.len() >= 3 && (o.1[0] - p.x).abs() < 1.0 && (o.1[2] - p.z).abs() < 1.0
                        }) || self.world.own.get(&w.0).is_some_and(|o| {
                            self.def(o.def).is_some_and(|d| {
                                o.pos.d2(p) < (d.xsize.max(d.zsize) * 4) as f32 && !g.order_on_way(w.0)
                            })
                        })
                    })
            })
            .collect();
        OrderReads { watch, seen }
    }

    /// The orders the events since the last round called for (`due`), given here: an event's handler only writes down what
    /// happened (owner, 2026-12-12: "one entity making decisions"; CLAUDE.md: "a unit reports, the round decides and gives
    /// the orders"; g8v8b replayed, an eye sent from `on_finished` and `on_idle`). What an event asked for is given only
    /// while it still holds: a unit lost since gets nothing
    fn give_due(&mut self, g: &mut Game) {
        let mut gathered = false;
        for x in std::mem::take(&mut self.due) {
            match x {
                Due::Turret(t, frame, lab, from) => {
                    // a frame done or lost since is no work; the lab it guards after may be lost too
                    let frame = frame.filter(|f| self.world.own.get(f).is_some_and(|o| !o.done));
                    // - and its help on the frame is a draw of energy like any builder's: the side's one energy decision
                    // weighs it (`e_decide`), the frame's rest at the turret's power. Sent unweighed, three turrets put
                    // 544 energy a second on an Advanced Aircraft Plant's frame on 1,312 made, the labs' units held for
                    // that shortage (`[ANV-EHOLD]`) while the store went 2,446 -> 0 in 15 s (gate sim after the gates stopped
                    // ending games, f=30750-31125, `[HARNESS] draws`, the stall at 17:17). Held, it guards its lab alone
                    let frame = frame.filter(|&fr| {
                        let (Some(o), Some(td)) = (self.world.own.get(&fr), self.world.own.get(&t).and_then(|o| self.def(o.def))) else {
                            return false;
                        };
                        let Some(fd) = self.def(o.def) else { return false };
                        let left = (1.0 - o.progress).clamp(0.0, 1.0);
                        let secs = fd.build_time * left / td.build_speed.max(f32::EPSILON);
                        self.e_decide(g, t, o.def, 0.0, 0.0, secs, fd.cost_e * left, 0.0, true).is_none()
                    });
                    // - or being eaten: the turret #3373 was set to guard the Aircraft Plant #1770 5 s into its eating
                    // (sim vg10 f=27235)
                    let lab = lab.filter(|l| self.world.own.contains_key(l) && !self.eating.contains_key(l));
                    // and what one part asked for a turret another has taken since is no longer that part's to order: the
                    // order of the part that has it is in the same list. #4283 had one from each, and the first was
                    // refused (sim vh1, the insub stop at 14:11)
                    if !self.world.own.contains_key(&t) || self.commander(t) != from {
                        continue;
                    }
                    // its standing orders, the guard and the fight order behind it, are given once: a frame goes before
                    // them and they stay. Sent again with every frame, three orders each time, the turrets #1910, #2421
                    // and #2834 took 11 in 24-60 s (sims vg8, vg9 and vg11, the churn stops at 9:23, 14:36 and 12:05)
                    // - and they stay whichever lab is the nearest now: the fight order behind a guard takes up every frame in
                    // the turret's reach, a lab's unit too (Recoil `FindRepairTargetAndRepair`), so it works on once its lab is
                    // gone. Sent again for each new nearest lab, the turret #3555 took 11 in 1,695 frames over the four lab
                    // frames #6250, #6362, #6369 and #6404 (sim vm2 f=32565-34260, the churn stop at 19:02)
                    let base = lab.unwrap_or(0);
                    if self.turret_base.contains_key(&t) {
                        if let Some(fr) = frame {
                            if self.chain(g, t, from) {
                                g.repair_first(t, fr);
                            }
                            if let Some(o) = self.world.own.get_mut(&t) {
                                o.job_frame = g.frame;
                            }
                        }
                        continue;
                    }
                    if let Some(fr) = frame {
                        if self.chain(g, t, from) {
                            g.repair(t, fr, 0);
                        }
                    }
                    if let Some(l) = lab {
                        if self.chain(g, t, from) {
                            g.guard(t, l, if frame.is_some() { crate::game::OPT_SHIFT } else { 0 });
                        }
                        // and behind the guard what is in its reach (`turret_stands`), so a lab eaten or lost leaves it work:
                        // turrets #4269 and #3527, queued behind the Bot Lab #1028, stood empty once it was eaten (sim vf3
                        // f=37165, vf6 f=28906, the idle stops at 20:46 and 16:07). The 17 1v1 winners' turrets hold
                        // REPAIR > FIGHT > FIGHT in 2,648 of their queue records (runs/replays_deep.db `d_queue`)
                        self.turret_stands(g, t, crate::game::OPT_SHIFT, from);
                    } else {
                        // no lab to guard: it stands by for what is in its reach
                        let opt = if frame.is_some() { crate::game::OPT_SHIFT } else { 0 };
                        self.turret_stands(g, t, opt, from);
                    }
                    self.turret_base.insert(t, base);
                    // the frame its order was given: it lands `order_delay` later, and till then it is not idle
                    if let Some(o) = self.world.own.get_mut(&t) {
                        o.job_frame = g.frame;
                    }
                }
                Due::Frame(b, fr) => {
                    // the frame done or lost since is no work, and a builder given another job since does that one
                    let Some((def, pos)) = self.world.own.get(&fr).filter(|o| !o.done).map(|o| (o.def, o.pos)) else { continue };
                    let foot = self.def(def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
                    let wants = self.world.own.get(&b).is_some_and(|o| matches!(o.job, Job::Build { pos: p, .. } if p.d2(&pos) <= foot));
                    if !wants || !self.chain(g, b, "job") {
                        continue;
                    }
                    g.repair(b, fr, 0);
                    // the order it replaces is waited for no longer
                    self.order_watch.retain(|w| w.0 != b);
                    if let Some(o) = self.world.own.get_mut(&b) {
                        o.job = Job::Build { def, pos };
                        o.job_frame = g.frame;
                    }
                    g.log(&format!("[ANV-GO] f={} u={b} its own frame #{fr} stands there: builds it on", g.frame));
                }
                Due::EyeDone(u) => {
                    if let Some(d) = self.world.own.get(&u).and_then(|o| self.def(o.def)).cloned() {
                        self.eyes_done(g, u, &d);
                    }
                }
                Due::EyeIdle(u) => self.eye_idle(g, u),
                Due::Jams => self.jams_join(g),
                Due::Crew(f) => self.call_crew(g, f),
                // one look a round at whether the party stands at its leg, however many of it stopped
                Due::Gather => {
                    if !std::mem::replace(&mut gathered, true) {
                        self.raid_gather(g);
                    }
                }
            }
        }
    }

    /// Each build order is watched until the unit holds it and lets it go, from what the world read found (`read_orders`):
    /// held, it ends its wait and may time the slowest arrival (`order_delay`); an order sent after it landed and it not
    /// held, it is sent again once; the same again, its site is refused to that builder (`order_fate`). An order is in
    /// flight until one of these is seen, however long that takes, so no wait is guessed
    fn answer_orders(&mut self, g: &mut Game, reads: OrderReads) {
        // the slowest the game layer timed on an order that landed late (`Game::landed`) holds for the builds too
        self.order_delay = self.order_delay.max(g.order_delay.get());
        if self.order_watch.is_empty() {
            g.watch_builds(Vec::new());
            return;
        }
        let f = g.frame;
        let mut watch = std::mem::take(&mut self.order_watch);
        for (w, (stand, holds)) in watch.iter_mut().zip(reads.watch) {
            // not read: not due yet, and nothing stands there
            let Some((holds, here)) = holds else {
                continue;
            };
            // measured from the first send, resent or not: measured only on orders held before their resend, the
            // slowest could never pass the resend's age (rs096: `the slowest order took 11` all game, 40 orders read
            // as lost and 19 jobs dropped - the commander's Vehicle Plant became a Bot Lab - while most were built)
            if !w.4 && (stand || holds) {
                w.4 = true;
                // its own order at its own site, in its own queue: one of the same kind elsewhere in the queue is an order
                // before it. The building standing there tells nothing: a builder sent to a frame begun before read as
                // landed 12 frames on, where orders took 474 (the lagging Cortex game in memory, seed 0 f=27450), and
                // every order sent before it was called refused with it, 136 in that game, all still on their way
                if here {
                    if let Some(at) = self.order_sends.borrow().get(&w.0).and_then(|s| first_sent(s, self.order_heard, w.2, w.3)) {
                        self.order_heard = self.order_heard.max(at);
                    }
                }
                // the delay is measured on an order seen held: one first seen as the building standing was held at some
                // time before, and its age is the walk and the build too. Read as the delay, it set `order_delay` to
                // 1177 frames for the rest of rs213 (late orders logged at 56 at most): a scout that walked 819 of a
                // Hammer's 1813 read as wedged (f=32400), and every wait on an order's arrival stretched to 39 s
                // and an order resent and held within the slowest yet of its resend is the resend arriving, the first
                // lost: read from the first send, the resend's wait was added to it (gate11 replayed: an Extractor sent
                // f=19906, resent at 19962, held at 19986 read as 80 frames against 55, and every wait on an order
                // from 11:06 on was half as long again)
                // and it is timed only where its arrival is known to the update: none measured yet (read at every
                // update), or seen not held at the update before (resent, and read at every update since). Held at
                // its one read past the slowest yet, it came at some time before: read as the delay, each read's age
                // became the slowest and the next read came later still (gate11 replayed: 55 frames grew to 261 by
                // 23:00, and every wait on an order with it)
                // - the first measured is a bound alone when the look before it lies more than a pass back: the opening
                // brings no event while the first building is walked to, so an order that took 31 frames was first looked
                // at after 103, and for the whole game an order refused on arrival stood as on its way 72 frames longer
                // (sim idle29 f=15997: the Pawn #1217's attack on a Construction Bot dead a frame before it arrived, the
                // idle stop at 8:57; `[ANV-DELAY] ... held after 103 frames` the game's only one). Until one is timed to
                // a pass, an order seen held sooner lowers it; a slower one raises it again as ever. Held at its own site:
                // a Solar still in the queue from the order before read as this one's, 28 frames where none arrives
                // under 31 (sim idle30 f=6570, u=1049)
                if self.order_loose && here && w.5 == 0 {
                    let age = f - w.1;
                    if self.order_delay == 0 || age < self.order_delay {
                        self.order_delay = age;
                        self.order_loose = f - self.order_look.max(w.1) > SLOW;
                        g.order_delay.set(age);
                        g.log(&format!("[ANV-DELAY] f={f} u={} {} sent f={} held after {age} frames (timed={})", w.0, self.def(w.2).map_or("?", |d| d.name.as_str()), w.1, !self.order_loose));
                    }
                }
                // timed: the look before this one read it as not yet held (every pass past the slowest does)
                let timed = w.5 > 0 || self.order_look - w.1 > self.order_delay;
                // It came some time after the look before this one (`order_look`, not held then), so the resend is the one
                // held when it could have arrived within the slowest by that look. Judged by this look's age, a pass 15
                // frames later read the resend as too old to be it: a Sentry sent f=20012, resent f=20055, held at the look
                // of f=20100 read as 88 frames where orders take 31, and the order that army units rest on was waited for
                // past two seconds (sim wv1 f=24735-24840, three Blitzes idle, the stop at 13:48)
                let resend_came = w.5 > 0 && self.order_look - w.5 <= self.order_delay;
                // - and the first send was not held at its resend, a read of that frame's queue: it had not landed by then,
                // as orders given within one of the server's batches all land at the next one. The slowest is at least that
                // old. Taken as the resend's arrival alone, the slowest stood at the 14 frames of the game's first timed
                // order while orders land up to 29 apart, and every build waited past 14 was sent again and counted as
                // another build (sims gf1, gf3 and gf4: 12-20 resends, each stopped by `unfinished`; gf1's Construction
                // Turret at f=42246 resent at 24 frames, a Solar after it at 27)
                if resend_came && w.5 - w.1 > self.order_delay {
                    g.log(&format!("[ANV-DELAY] f={f} u={} {} sent f={} not held at its resend f={}: the slowest at least {}", w.0, self.def(w.2).map_or("?", |d| d.name.as_str()), w.1, w.5, w.5 - w.1));
                    self.order_delay = w.5 - w.1;
                    g.order_delay.set(self.order_delay);
                }
                if timed && (!stand || holds) && f - w.1 > self.order_delay && !resend_came {
                    g.log(&format!("[ANV-DELAY] f={f} u={} {} sent f={} held after {} frames (stands={stand})", w.0, self.def(w.2).map_or("?", |d| d.name.as_str()), w.1, f - w.1));
                    self.order_delay = f - w.1;
                    g.order_delay.set(self.order_delay);
                }
            }
        }
        self.order_look = f;
        // each order still not held: under way, sent once more, or refused (`order_fate`). Only a builder that lives and
        // still has that job is sent it again: one gone, or given another since, has its watch dropped below. Sent before
        // that was looked at, a Construction Bot #2806 shot dead on its walk was ordered to its extractor once more (sim
        // idle50 f=23190, `ordered by job, its commander is none`, the insub stop at 12:53)
        let (heard, delay) = (self.order_heard, self.order_delay);
        let last = watch.iter().filter(|w| !w.4 && !g.order_held(w.0)).map(|w| w.1.max(w.5)).max().unwrap_or(0);
        let fate: Vec<Fate> = watch
            .iter()
            .zip(&reads.seen)
            .map(|(w, &seen)| {
                // one command still holds for the round's split is not sent yet, so not late: resent, it left twice in one
                // frame (sim ln2o f=7725, the Construction Vehicle #1301's extractor)
                if w.4 || g.order_held(w.0) {
                    return Fate::Wait;
                }
                let alone = delay > 0 && f - w.1 > delay && w.1 >= last;
                order_fate(w.1, w.5, heard, seen, alone)
            })
            .collect();
        let own = &self.world.own;
        let due: Vec<usize> = (0..watch.len())
            .filter(|&i| {
                let w = &watch[i];
                fate[i] == Fate::Resend && own.get(&w.0).is_some_and(|o| o.job == Job::Build { def: w.2, pos: w.3 })
            })
            .collect();
        for i in due {
            let w = &mut watch[i];
            self.build_order(g, w.0, w.2, w.3);
            // and the walk behind it that tells it landed
            let from = self.world.own.get(&w.0).and_then(|o| self.def(o.def).filter(|d| d.mobile).map(|d| (o.pos, d)));
            if let (Some((at, d)), Some(sd)) = (from, self.def(w.2)) {
                let half = |d: &Def| (d.xsize.max(d.zsize) * 4) as f32;
                let p = witness_at(at, w.3, d.build_distance + half(sd), 2.0 * half(d));
                if self.chain(g, w.0, "job") {
                    g.move_to(w.0, p, crate::game::OPT_SHIFT);
                    self.order_witness.insert(w.0, p);
                }
            }
            g.log(&format!("[ANV-ORDER] f={f} u={} build {} resent: {} frames, the slowest order took {delay}", w.0, self.def(w.2).map_or("?", |d| d.name.as_str()), f - w.1));
            w.5 = f;
        }
        let mut fates = fate.into_iter();
        watch.retain(|&(u, at, def, pos, held, resent)| {
            let name = self.def(def).map_or("?", |d| d.name.as_str());
            if fates.next() == Some(Fate::Refused) {
                g.log(&format!("[ANV-ORDER] f={f} u={u} build {name} at ({:.0},{:.0}) refused: {} frames, resent {} ago, an order after it landed", pos.x, pos.z, f - at, f - resent));
                // a player whose order is refused builds elsewhere (rs134: the commander's Wind Turbine at
                // (2536,1368) never held 15 times from 0:37 to 2:40, `can_build=true` each time, picked again each time)
                let reach = self.def(def).map_or(0.0, |d| {
                    let foot = econ::footprint_half(d);
                    if d.extracts > 0.0 { foot.max(g.extractor_radius()) } else { foot }
                });
                self.refused.borrow_mut().push((def, pos, reach));
                // and its queue is no longer read at every update for it (`Game::order_given_up`)
                g.order_given_up(u, def);
                return false;
            }
            // held: its wait is over, and the queue is not read for it again
            if held {
                return false;
            }
            // a unit gone, or given a job since, drops its watch, and the queue's wait for the build with it
            let keep = self.world.own.get(&u).is_some_and(|o| o.job == Job::Build { def, pos });
            if !keep && !held {
                g.order_given_up(u, def);
            }
            keep
        });
        // a unit gone has no queue to read
        self.order_sends.borrow_mut().retain(|u, _| self.world.own.contains_key(u));
        self.order_witness.retain(|u, _| watch.iter().any(|w| w.0 == *u && w.5 > 0));
        g.watch_builds(watch.iter().map(|w| w.0).collect());
        self.order_watch = watch;
    }


    /// The first frame from `from` on at which an update does anything: a pick or the army's run going on; the slow pass
    /// on its frame when an event came; the army's on its own. Between, an update returns at once, so it is not called:
    /// the driver jumps to this frame (`examples/play.rs`), as the engine would call it there. None (`i32::MAX`) until
    /// an event comes
    pub fn due(&self, from: i32) -> i32 {
        if self.army_run.is_some() || !self.pick_queue.is_empty() {
            return from;
        }
        // the first frame from `from` on that is r modulo m
        let at = |m: i32, r: i32| from + (r - from).rem_euclid(m);
        let pass = if self.dirty { at(SLOW, 0) } else { i32::MAX };
        let army = |from: i32| from + (SLOW / 2 - from).rem_euclid(2 * SLOW);
        // (a member with no order is looked at on the army's next frame, not at its next round: `army_parts`)
        // (nor a raider come into sight: `raid_seen`; nor a constructor that set out: `escort`)
        let part = if self.army.rested.is_empty() && self.army.sighted.is_empty() && !self.army.raid_new && !self.army.lent_new && self.army.escort_new.is_empty() { i32::MAX } else { army(from) };
        pass.min(part).min(if self.army_dirty { army(from.max(self.army_next())) } else { i32::MAX })
    }

    /// The first frame the army may decide again: its last round's decision stands `REDECIDE_FRAMES` (owner, 2026-12-11:
    /// "you are allowed to redecide every 10 seconds max"). Before its first round, at once
    fn army_next(&self) -> i32 {
        if self.army_round > 0 { self.army_round + army::REDECIDE_FRAMES } else { 0 }
    }

    /// Why `due(from)` is due, as a name for the log: the army's run or a pick going on, the slow pass, the army's round
    pub fn due_why(&self, from: i32) -> &'static str {
        if self.army_run.is_some() { return "army_run"; }
        if !self.pick_queue.is_empty() { return "pick_queue"; }
        if self.dirty && self.due(from) % SLOW == 0 { "pass" } else { "army" }
    }

    /// An enemy in sight or on radar that walked out of what the army's last decision weighed: farther from where it
    /// stood then than its own reach (the ground it threatens no longer the ground weighed) or one tick's walk, whichever
    /// is more. Returns the first, how far it walked and its allowance
    fn army_moved(&self) -> Option<(i32, f32, f32)> {
        self.world.enemies.values().filter(|e| e.los || e.radar).find_map(|e| {
            let (p, a) = self.army_seen.get(&e.id)?;
            let d = e.pos.d2(p);
            (d > *a).then_some((e.id, d, *a))
        })
    }

    /// Whether the look from `l` with sight `r` rules their start `p` out: its sight held the start's whole build reach
    /// (`army::look_holds`) and no lab of theirs was seen near it. One that saw a lab there keeps it open (rs226: their
    /// real base (32,1952) found by a look at f=8850, then ruled out by that same look). The one test for their base and
    /// the `[ANV-RULED]` log: logged on the sight alone, sims jr0 and jr4 named their real start ruled out at 19:13-19:23
    /// while their Vehicle Plant stood 425 inside the look and was seen
    fn rules_out(&self, l: &Vec3, r: f32, p: &Vec3, reach: f32) -> bool {
        let reach = reach + self.their_lab_walk();
        army::look_holds(l, r, p, reach) && !self.their_built.values().any(|&(b, _, lab)| lab && b.d2(p) < r + reach)
    }

    /// How far their commander walks from its start before it lays its first lab: their first lab stands within its
    /// build reach of where it then stands, not of its start. A player reads the opponent's opening by their own: their
    /// commander walks as far as our best order walks before its lab is up (`plan_walk`), at their commander's pace.
    /// Taken as the start's build reach alone, a look that held (6916,652) with its 145 around it and saw nothing ruled
    /// out their real start (6899,684) at 2:58: their commander had walked to (7107,738) and its Vehicle Plant stood ~290
    /// from its start, outside the look (sim yd3 on the v1a57 tape, f=5355); in sim jq3 their lab stood 344 from its
    /// start. Taken as their pace over the whole time to our lab (`plan_lab`, walks and builds, ~4,300 for a Cortex
    /// commander at 1:56), no look short of that could rule out any start: a Rover ended at (888,2447) 2 from the
    /// likeliest start with 635 of sight, saw Cortex extractors and a radar and no lab, and was sent back to the same
    /// point five times until 8:30 (sims cc_prio4_1/3 against the recorded Liduric, whose lab stood far from there;
    /// owner, 2026-12-20: "you patrol it back into the middle, back and forth, without any reaction"). No plan yet, no
    /// start is ruled out
    pub(crate) fn their_lab_walk(&self) -> f32 {
        let speed = self.defs.get(self.their_com).map_or(0.0, |c| c.speed);
        self.plan_walk.get().map_or(f32::INFINITY, |t| speed * t)
    }

    /// Every start of theirs a new look rules out, logged once (`[ANV-RULED]`): the stop gate `ruledout` reads it
    /// against where their commander truly began. A start ruled out unseen sent the army after a guess 2,000 from their
    /// base for the rest of the game (sim jq3, 5:32 on). Read on a new look only (the newest look's frame), each start once
    fn log_ruled(&mut self, g: &Game) {
        let newest = self.army.looked.iter().map(|l| l.2).max().unwrap_or(i32::MIN);
        if newest <= self.ruled.1 {
            return;
        }
        let reach = self.defs.get(self.their_com).map_or(0.0, |c| c.build_distance);
        let shown = reach + self.their_lab_walk();
        self.ruled.0.resize(self.their_starts.len(), false);
        let mut marked = std::mem::take(&mut self.ruled.0);
        for (l, r, _) in self.army.looked.iter().filter(|x| x.2 > self.ruled.1) {
            let mut out = String::new();
            for (i, (_, p)) in self.their_starts.iter().enumerate() {
                if !marked[i] && self.rules_out(l, *r, p, reach) {
                    marked[i] = true;
                    out += &format!(" ({:.0},{:.0})", p.x, p.z);
                }
            }
            if !out.is_empty() {
                g.log(&format!(
                    "[ANV-RULED] f={} look=({:.0},{:.0}) r={r:.0} reach={shown:.0} starts:{out}",
                    g.frame, l.x, l.z
                ));
            }
        }
        self.ruled.0 = marked;
        self.ruled.1 = newest;
    }

    /// Where each of their players walks out from (`est::claims::homes`). One player: their base as we know it. More: the
    /// start guessed for each, or the middle of that player's labs once one is seen (`Enemy::team`, its colour).
    pub(crate) fn their_homes(&self) -> Vec<Vec3> {
        if self.their_n <= 1 || self.their_starts.is_empty() {
            return vec![self.enemy_home];
        }
        let mut labs: std::collections::BTreeMap<i32, (Vec3, f32)> = Default::default();
        for e in self.world.enemies.values().filter(|e| e.team >= 0 && self.defs.get(e.def).is_some_and(|d| d.factory && !d.mobile)) {
            let l = labs.entry(e.team).or_default();
            *l = (l.0.add(&e.pos), l.1 + 1.0);
        }
        let labs: Vec<Vec3> = labs.values().map(|(p, n)| p.scale(1.0 / n)).collect();
        let starts: Vec<Vec3> = self.their_starts.iter().map(|s| s.1).collect();
        est::claims::homes(&starts, &labs, self.their_n)
    }

    /// Their extractors forecast to stand by now that we have not seen (`est::claims::unseen`): its place in `spots`,
    /// where, and its metal a second. A building of theirs on the spot, an extractor that mines it from beside it, or a
    /// radar blip never seen moving there is known, and no guess.
    pub(crate) fn unseen_mexes(&self) -> Vec<(usize, Vec3, f32)> {
        let looked = |p: &Vec3| {
            self.spots.iter().position(|s| s.pos.d2(p) <= f32::EPSILON).map(|k| (k, self.spots[k].looked as f32 / FPS))
        };
        let foot = self.their_t1.iter().filter_map(|&i| self.defs.get(i)).filter(|d| d.is_mex())
            .map(|d| (d.xsize.max(d.zsize) * 8) as f32).fold(0.0, f32::max);
        let mines = foot.max(self.mine_r);
        let known = |p: &Vec3| {
            self.world.enemies.values().any(|e| match self.defs.get(e.def) {
                Some(d) => !d.mobile && e.pos.d2(p) <= if d.is_mex() { mines } else { foot },
                None => e.radar && !e.los && e.top <= 0.0 && e.pos.d2(p) <= mines + crate::world::RADAR_ERROR,
            })
        };
        est::claims::unseen(&self.their_claims.borrow(), self.now, looked, known)
    }

    /// Their base is where their labs are: the centroid of the enemy labs remembered, else the start assumed for them.
    /// Not every building: extractors stand spread over the map by design, and their centroid is no base (rs099: one
    /// extractor at (7604,1750) and a few more put their base at (6556,2346), 1700 from BARb's at (6899,684); the
    /// scouts went there, and the army's every estimate took that point as where their units come from).
    fn refine_enemy_home(&mut self) {
        let labs: Vec<(i32, Vec3)> = self
            .world
            .enemies
            .iter()
            .filter(|(_, e)| self.defs.get(e.def).is_some_and(|d| !d.mobile && d.factory))
            // one whose player isn't known stands for a base of its own
            .map(|(id, e)| (if self.their_n <= 1 { 0 } else if e.team >= 0 { e.team } else { -1 - id }, e.pos))
            .collect();
        if let Some(p) = near_base(&labs, &self.home) {
            self.enemy_home = p;
            return;
        }
        let reach = self
            .defs
            .get(self.their_com)
            .map_or(0.0, |c| c.build_distance);
        // no lab standing: their base is where their buildings still stand, as a player reads it - the costliest one
        // known and those around it within their commander's reach, weighed by cost. rs226 f=33210: their Vehicle Plant
        // died, the start fallback below ruled out their real base (32,1952), which a look had found at f=8850, and sent
        // the army to (362,218), 1650 away, for 80 s
        // Their buildings inside their start box: a Guard and extractors out at the middle are their front, not their
        // base (rs238: no lab of theirs seen, the base read (1864,1080) by 6:00, 670 from ours, from their middle
        // buildings; the defend front "nearest their base" and the attacks followed it while BARb stood at (48,1880))
        let boxed = |p: &Vec3| self.their_box.is_none_or(|r| r.contains(p));
        let st_all: Vec<(Vec3, f32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| {
                self.defs
                    .get(e.def)
                    .filter(|d| !d.mobile)
                    .map(|d| (e.pos, d.cost_m))
            })
            .collect();
        let in_box: Vec<(Vec3, f32)> = st_all.iter().copied().filter(|(p, _)| boxed(p)).collect();
        // a start is ruled out by a look over it that found no lab of theirs near it: their first lab stands within
        // their commander's reach of where it walked before laying it (`their_lab_walk`), so a start with none is not their base,
        // whatever else stands there (gate10 f=11917: a look at (6626,1812) saw towers, extractors and a radar and no
        // lab; read open for those, it became their base, 1,130 from (6899,684)). One that saw a lab there keeps it open
        // (rs226: their real base (32,1952) found by a look at f=8850, then ruled out by that same look)
        // A look rules a start out only when its sight held the start's whole build reach (army.rs `scout`: sim jq3, a
        // look 670 from their start with sight 635 ruled it out unseen, and their base was read 2,000 away to the end)
        let open = |p: &Vec3| !self.army.looked.iter().any(|(l, r, _)| self.rules_out(l, *r, p, reach));
        let open_start = self.their_starts.iter().any(|(_, p)| open(p));
        // their buildings stand for their base only once every start was ruled out: while one is open, their buildings
        // say which start it is (below), as their builders walk out from it. Taken first, the costliest building known
        // in their box was read as their base: gate10 f=12600, (6832,2576), 1,893 from their start (6899,684), the
        // army's every estimate following it to the end. Outside their box only once nothing in it is known
        let st = if open_start {
            Vec::new()
        } else if in_box.is_empty() {
            st_all
        } else {
            in_box
        };
        if let Some(&(top, _)) = st.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
            let near: Vec<&(Vec3, f32)> = st.iter().filter(|(p, _)| p.d2(&top) <= reach).collect();
            let w: f32 = near.iter().map(|(_, c)| c).sum();
            if w > 0.0 {
                let nh = near
                    .iter()
                    .fold(Vec3::default(), |a, (p, c)| a.add(&p.scale(*c)))
                    .scale(1.0 / w);
                self.enemy_home = nh;
                return;
            }
        }
        // nothing of theirs known to stand: the best of their starts that no look has ruled out (a look clears their
        // commander's build reach around where the scout stood: their first buildings would be there), so the army's
        // every estimate and the scout's next look follow what was found empty (army.rs `scout`). Where they built
        // before says which: their builders walk out from their start, so of the starts left the one nearest their
        // buildings ever seen (by metal) is theirs, as a player reads it, those out of their box too (gate08: all four seen
        // stood west of it, at x 4224-6175); none seen, the start reasoning's order
        let key = (self.their_built.len(), self.army.looked.len(), self.army.looked_eco);
        if let Some((_, p)) = self.their_pick.filter(|x| x.0 == key) {
            self.enemy_home = p;
            return;
        }
        let built: Vec<(Vec3, f32)> = self.their_built.values().map(|&(b, c, _)| (b, c)).collect();
        let w: f32 = built.iter().map(|b| b.1).sum();
        let pick = if w > 0.0 {
            let far = |p: &Vec3| built.iter().map(|(b, c)| c * b.d2(p)).sum::<f32>();
            self.their_starts.iter().filter(|(_, p)| open(p)).min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)))
        } else {
            self.their_starts.iter().find(|(_, p)| open(p))
        };
        if let Some(&(_, mut p)) = pick {
            // a start is a guess good to their commander's build reach (their first lab stands within it of where it
            // walked, above), so a new pick within that reach of the guess held says nothing new and the guess stands.
            // Taken each time, it tipped between neighbouring starts one reach apart as each building of theirs was
            // seen, and every tip let go every raid way, list behind and tower site (`raid_paths`): sim dx_3 (seed 3,
            // no lab of theirs seen by 16:00) z 2247 <-> 2392 five times, 300-700 sites priced again at each
            let held = self.enemy_home;
            if self.their_pick.is_some() && p.d2(&held) <= reach && open(&held) == open(&p) {
                p = held;
            }
            self.enemy_home = p;
            self.their_pick = Some((key, p));
        }
    }

    /// The frame our labs began to work: the first one's, standing or not. What our fighters cost is summed over the whole
    /// game, so the pace is taken over the whole time: read off the labs that stand, eating the oldest one restarted the
    /// clock and the pace jumped from 1.98 to 63.96 metal a second in one look, and with it the army we reckon they have
    /// (sim vj3 f=29227, 9,155 to 11,006; vi12 f=48997)
    pub(crate) fn labs_since(&self) -> Option<i32> {
        let stand = self.world.own.values().filter(|o| self.def(o.def).is_some_and(|d| d.factory)).map(|o| o.born).min();
        self.first_lab.into_iter().chain(stand).min()
    }

    /// A unit of ours begun by `builder`: added to our units; a lab begun is noted in the builder's plan; a
    /// building's ground and sites near it are asked again
    pub fn on_created(&mut self, g: &mut Game, u: i32, builder: i32) {
        self.world.add_own(g, u, false);
        if let Some(o) = self.world.own.get_mut(&u) {
            o.begun_by = builder;
        }
        // it draws from now: who builds first is decided again
        self.prio_due = crate::cause::now();
        if self.def(g.unit_def(u)).is_some_and(|d| !d.mobile) {
            self.due.push(Due::Crew(u));
        }
        // the lab a plan's own job starts is one its economy run played to the finish
        if self.def(g.unit_def(u)).is_some_and(|d| d.factory && !d.mobile) {
            self.first_lab.get_or_insert(g.frame);
            if let Some(p) = self.plans.get_mut(&builder) {
                p.labs_due.push(u);
            }
        }
        // a lab's unit begun: the gap since its last unit was done, from when it was given the order if later (a lab left
        // without one waits on us, not on its yard)
        if self.def(g.unit_def(u)).is_some_and(|d| d.mobile)
            && self.world.own.get(&builder).and_then(|o| self.def(o.def)).is_some_and(|d| d.factory && !d.mobile)
        {
            // the unit given it is begun: its frame is in the yard now
            self.lab_given.remove(&builder);
            // the raid worth it was bought for is booked (`prey_bought`)
            if let Some((k, pv)) = self.lab_prey.remove(&builder) {
                if k == g.unit_def(u) {
                    self.army.prey_bought += pv;
                }
            }
            let ordered = self.fac_order.get(&builder).map_or(-1, |x| x.0);
            let e = self.lab_gap.entry(builder).or_insert((u, -1, 0.0, 0.0));
            if e.1 >= 0 {
                let gap = (g.frame - e.1.max(ordered)).max(0) as f32;
                e.2 += gap;
                e.3 += 1.0;
                g.log(&format!("[ANV-LABGAP] f={} lab={builder} gap={gap:.0} mean={:.1} n={:.0}", g.frame, e.2 / e.3, e.3));
            }
            e.0 = u;
            e.1 = -1;
        }
        if let Some(d) = self.def(g.unit_def(u)).filter(|d| !d.mobile) {
            let at = self.world.own.get(&u).map_or_else(|| g.unit_pos(u), |o| o.pos);
            self.forget_ground(at, d, None, false);
        }
        // a lab's frame is built by every construction turret whose reach covers it, then each goes back to the lab it
        // guarded: `job_lab` weighs the frame at the build power of those turrets (`spare`), and a turret's one guard
        // (`on_finished`) kept it on its own lab (vs103: the Advanced Bot Lab weighed at `bp=990`, built by one builder
        // from 12:00, 81% at 21:00 when the game was lost)
        // - and so is an energy producer's frame, by each turret whose help there is worth more than at its lab
        // (`turret_gain`). A guard alone kept five turrets drawing 464 energy a second on one Bot Lab while the store's
        // forecast stood at 0 from 8 to 32 s ahead, 2,193 metal lay in store and Solars went up at one builder's pace;
        // the new Aircraft Plant could pay no unit (sim idle44 f=20325-20430, the idle stop at 11:21). Of the 17 1v1
        // winners in runs/replays_deep.db the turrets of 15 built energy, 19% of the records of what they were building
        let frame = self
            .def(g.unit_def(u))
            .filter(|d| !d.mobile && (d.factory || econ::energy_rate(d, g) > 0.0 && d.weapons.is_empty() && !d.is_mex()))
            .map(|d| (d.name.clone(), (d.xsize.max(d.zsize) * 8) as f32 / 2.0, d.value(self.defs.e_per_m), d.factory));
        if let Some((name, half, worth, is_lab)) = frame {
            let at = self.world.own.get(&u).map_or_else(|| g.unit_pos(u), |o| o.pos);
            // (each with half its footprint, the reach a turret has to it)
            let labs: Vec<(i32, Vec3, f32)> = self
                .world
                .own
                .values()
                .filter(|q| q.done && !self.eating.contains_key(&q.id))
                .filter_map(|q| self.def(q.def).filter(|qd| qd.factory && !qd.mobile).map(|qd| (q.id, q.pos, (qd.xsize.max(qd.zsize) * 8) as f32 / 2.0)))
                .collect();
            // (nor one eating an idle lab: 32 frames after they began on the Aircraft Plant #1770 its eaters were sent to
            // the Advanced Bot Lab's frame, nobody ate on, and it stood idle to the stop, sim vg10 f=27107, 15:08)
            let mut turrets: Vec<(i32, Vec3, f32)> = self
                .world
                .own
                .values()
                .filter(|q| q.done && !self.eating.contains_key(&q.id) && !self.eaters.contains(&q.id))
                .filter_map(|q| {
                    self.def(q.def)
                        .filter(|qd| qd.builder && !qd.mobile && !qd.factory && q.pos.d2(&at) <= qd.build_distance + half)
                        .map(|qd| (q.id, q.pos, qd.build_speed))
                })
                .collect();
            // each turret's help is a draw on top of the builder's: the frame's energy at their joint power, against the
            // forecast's store, booked one by one by the side's energy decision (`e_decide`), the nearest first; a turret whose help would empty it keeps its lab
            turrets.sort_by(|a, b| a.1.d2(&at).total_cmp(&b.1.d2(&at)));
            let (fd_e, fd_t) = self.def(g.unit_def(u)).map_or((0.0, 0.0), |d| (d.cost_e, d.build_time));
            let own_p = self.world.own.get(&builder).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.build_speed);
            let eco = self.eco(g);
            let mut help = 0.0;
            let mut held = Vec::new();
            turrets.retain(|&(t, _, p)| {
                let all = own_p + help + p;
                let secs = fd_t / all.max(f32::EPSILON);
                if !is_lab && self.turret_gain(g, &eco, u, t, own_p + help, p) <= 0.0 {
                    return false;
                }
                match self.e_decide(g, t, g.unit_def(u), 0.0, 0.0, secs, fd_e * p / all.max(f32::EPSILON), 0.0, true) {
                    Some((at_s, short)) => {
                        held.push(format!("#{t}@{at_s}s:{short:.0}"));
                        false
                    }
                    None => {
                        help += p;
                        true
                    }
                }
            });
            if !held.is_empty() {
                g.log(&format!("[ANV-EWAIT] f={} lab frame #{u} {name} turrets held: {}", g.frame, held.join(" ")));
            }
            for (t, tp, _) in turrets {
                // the frame is the turret's task only over one worth less another part holds it for (`take`), and its
                // job says so, so the frame's finish frees it (`on_finished`)
                if !self.take(g, t, "nano", worth) {
                    continue;
                }
                if let Some(o) = self.world.own.get_mut(&t) {
                    o.job = Job::Assist(u);
                }
                // back to a lab in its reach: a turret does not move (sim hx1 #1595 guarded a plant 1,639 off)
                let reach = self.world.own.get(&t).and_then(|o| self.def(o.def)).map_or(0.0, |td| td.build_distance);
                let back = labs.iter().filter(|l| l.1.d2(&tp) <= reach + l.2).min_by(|a, b| a.1.d2(&tp).total_cmp(&b.1.d2(&tp))).map(|l| l.0);
                self.due.push(Due::Turret(t, Some(u), back, "nano"));
                if let Some(o) = self.world.own.get_mut(&t) {
                    o.job_frame = g.frame;
                }
                g.log(&format!(
                    "[ANV-NANO] f={} #{t} builds lab frame #{u} {} d={:.0}, then lab {}",
                    g.frame,
                    name,
                    tp.d2(&at),
                    back.map_or("-".to_string(), |l| format!("#{l}"))
                ));
            }
        }
        self.ctr.created += 1;
        let def = g.unit_def(u);
        // the builder placed what it was told: its claim becomes the unit
        if builder >= 0 {
            self.claims.retain(|c| !(c.2 == builder && c.0 == def));
        }
        // and any other builder's claim on the ground it went up on is void: that ground is taken, and the claim was
        // the only thing that still said a building would stand there. Kept, `job_lab` read it as "a frame another
        // builder is on its way to place" and gave it to every next builder, each order refused by the ground: an
        // Advanced Bot Lab claimed at (1608,2696) two frames before an Advanced Vehicle Plant went up there was ordered
        // 20 times by six builders, 11 to one of them in 734 frames (the gate's game in memory, 2026-12-11,
        // f=19891-22426, the churn stop)
        if let Some(d) = self.def(def).filter(|d| !d.mobile) {
            let at = self.world.own.get(&u).map_or_else(|| g.unit_pos(u), |o| o.pos);
            let on = site::body(d, at, 0);
            let void: Vec<(i32, Vec3, i32)> = self
                .claims
                .iter()
                .filter(|c| self.def(c.0).is_some_and(|k| !k.mobile && site::body(k, c.1, 0).overlaps(&on)))
                .copied()
                .collect();
            for c in &void {
                g.log(&format!(
                    "[ANV-CLAIM] f={} u={} {} at ({:.0},{:.0}) void: #{u} {} went up on its ground",
                    g.frame,
                    c.2,
                    self.def(c.0).map_or("?", |k| k.name.as_str()),
                    c.1.x,
                    c.1.z,
                    d.name
                ));
            }
            self.claims.retain(|c| !void.contains(c));
            // - and where the newer order is the same builder's, its older one landed first: the ground is taken by its own
            // frame, so the newer one can never start, and it builds the frame on (`Due::Frame`). Left with the order, the
            // Construction Vehicle #1392 stood 103 frames under fire beside its own Extractor's frame with a Twilight
            // ordered on the same spot, sent twice, and #1301 89 frames the same way (sims cal14_12 f=16022-16127 and
            // cal14_10 f=19067-19156, the unfinished stops at 8:57 and 10:38)
            if void.iter().any(|c| c.2 == builder) {
                self.due.push(Due::Frame(builder, u));
            }
        }
        // a building of ours that went up walling ground in among what stands (`site::walls_in`, our standing buildings
        // alone): every site is tested before its order, so one logged here came by a way the test missed (`walled.py`
        // finds the pockets from the truth; this names the building, its builder and the job it was on)
        if let (Some(d), Some(o)) = (self.def(def).filter(|d| !d.mobile), self.world.own.get(&u)) {
            let me = site::block(g, d, o.pos, if d.factory { g.unit_facing(u) } else { 0 });
            // a building of ours in a lab's doorway, ours or an ally's, or a lab of ours whose own doorway is built on, is
            // told for the gate `door`: every way a building is placed has to keep doors free, and this sees what stands
            // (the owner's Angel Crossing game, 2026-12-24: "AGAIN YOUR T2 LAB IS BLOCKED"). An extractor counts too: it
            // stands on its metal or nowhere, so the lab is what was put wrong (`metal_in_door`). Let be, v1a215's lab shut
            // for 36 minutes was told by no gate. A plant whose units all fly doesn't count (`has_door`)
            let up = site::standing(&self.world, |k| self.def(k), |x| g.unit_facing(x));
            let doors: Vec<_> = up.iter().filter(|l| site::has_door(l.0, |k| self.def(k))).copied().collect();
            let shut = site::door_lanes(&doors).iter().filter(|l| l.overlaps(&me.rect)).count();
            let own = if site::has_door(d, |k| self.def(k)) { site::in_door(&up, &site::lane(d, o.pos, g.unit_facing(u))) } else { 0 };
            if shut + own > 0 {
                let what = if own > 0 { "is a lab with its door built on" } else { "stands in a lab's door" };
                g.log(&format!("[ANV-DOOR] f={} u={u} {} at ({:.0},{:.0}) {what}: builder={builder}", g.frame, d.name, o.pos.x, o.pos.z));
            }
            let stand: Vec<site::Block> = self
                .world
                .own
                .values()
                .filter(|o2| o2.id != u)
                .filter_map(|o2| {
                    self.def(o2.def)
                        .filter(|d2| !d2.mobile)
                        .map(|d2| site::block(g, d2, o2.pos, if d2.factory { g.unit_facing(o2.id) } else { 0 }))
                })
                .chain(self.ally_bodies(g))
                .collect();
            // with the cliffs and the allies' buildings, as the site was asked (`walls_kept`)
            if site::walls_read(&stand, me, &self.walkers(None), self.ground.get()).0 {
                let job = self.world.own.get(&builder).map_or_else(|| "-".to_string(), |b| format!("{:?}", b.job));
                // how much ground is shut to whom: each walker's width and the squares its corner can stand on in there
                let shut = self
                    .walkers(None)
                    .into_iter()
                    .filter_map(|k| {
                        let n = site::walls_read(&stand, me, &[k], self.ground.get()).1.map_or(0, |r| r.shut);
                        (n > 0).then(|| format!("{}:{n}", k.w))
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                g.log(&format!(
                    "[ANV-WALL] f={} u={u} {} at ({:.0},{:.0}) walls ground in: builder={builder} job={job} plan={} shut={shut} quick={} given={}",
                    g.frame,
                    d.name,
                    o.pos.x,
                    o.pos.z,
                    self.plans.contains_key(&builder),
                    self.quick_sees(&stand, &me, self.walkers(None)),
                    self.world.own.get(&builder).map_or(0, |b| b.job_frame)
                ));
            }
        }
        // a lab's held site that now walls ground in among what stands is dropped and found again: kept, it counted as
        // the wall that had already cut that ground off, and every building beside it passed (sim self134 f=25144: the
        // Advanced Vehicle Plant's site at (1672,3784), held while the base grew about it, let the Bot Lab at (1600,3664)
        // shut 143 squares)
        if self.def(def).is_some_and(|d| !d.mobile) && !self.lab_sites.borrow().is_empty() {
            let all = self.own_bodies(g).blocks;
            let sites: Vec<(i32, Vec3, i32)> = self.lab_sites.borrow().iter().map(|e| (e.0, e.2, e.3)).collect();
            let gone: Vec<bool> = sites
                .iter()
                .map(|&(ld, at, face)| {
                    self.def(ld).is_some_and(|ld| {
                        let me = site::block(g, ld, at, face);
                        let rest: Vec<site::Block> = all.iter().copied().filter(|b| !b.same(&me)).collect();
                        site::walls_read(&rest, me, &self.walkers(Some(ld.id)), self.ground.get()).0
                    })
                })
                .collect();
            if gone.iter().any(|&x| x) {
                let mut k = 0;
                self.lab_sites.borrow_mut().retain(|_| {
                    k += 1;
                    !gone[k - 1]
                });
                for (s, _) in sites.iter().zip(&gone).filter(|x| *x.1) {
                    g.log(&format!(
                        "[ANV-LABSITE] f={} {} site ({:.0},{:.0}) walls ground in now: dropped",
                        g.frame,
                        self.def(s.0).map_or("?", |d| d.name.as_str()),
                        s.1.x,
                        s.1.z
                    ));
                }
            }
        }
    }

    /// A building `d` of either side went up or came down at `at` (`gone`: ours, destroyed): the walks it can have turned
    /// and what lies behind each site are found again, and a building of ours gone lets its raid way go
    /// `freed`: the building went (ours or an enemy's destroyed) rather than came up or came into sight. A building put
    /// up only blocks ground, so a walk found to have no path still has none; only one taken down can open one.
    pub fn forget_ground(&self, at: Vec3, d: &Def, gone: Option<i32>, freed: bool) {
        // a place the game refused is asked again once a building came or went on it, or an extractor on its spot
        self.refused.borrow_mut().retain(|r| !place_changed(r.1, r.2, at, econ::footprint_half(d)));
        // a kept lab site stays while the building is off its body and its door lane: the only ground its choice read
        // besides the walk from each door, which a building off the lab moves alike for every facing
        let on = site::body(d, at, 0);
        // a walk read and not yet taken (`engine_walk`) goes when the building can have turned it, as the paths below
        self.walk_got.borrow_mut().retain(|((pt, ..), r)| {
            let reach = econ::footprint_half(d) + self.pt_half(*pt);
            if r.len() < 2 { !freed } else { econ::path_first_near(r, at, reach).is_none() }
        });
        if freed {
            // a building gone can open a site where none was, only on its own ground: kept with the spot, the next ask
            // searches about it alone (`lab_site`). Dropped whole, every building of ours destroyed near home sent each
            // lab kind's full search again (v1a04 replayed, 38:00-41:00: 12-19 searches a minute, 14 ms of a 34 ms frame)
            let h = econ::footprint_half(d);
            for e in self.lab_none.borrow_mut().iter_mut().filter(|e| e.1.d2(&at) <= e.2 + h) {
                if !e.4.iter().any(|(p, _)| p.x == at.x && p.z == at.z) {
                    e.4.push((at, h));
                }
            }
        }
        self.drop_lab_sites(&on);
        // a path of length L from a that ends within its goal radius of b runs inside the ellipse |p-a| + |p-b| <= L +
        // goal: a building outside it, by more than its own half and the walker's, can't have turned it (one put up
        // can only lengthen a path through its ground; one taken down only shortens one, whose new course lies inside
        // the old ellipse). A path not found is dropped when a building goes. Emptied whole at every building, the builders
        // asked again for the paths they had (vfy279)
        let bh = econ::footprint_half(d);
        let halves: HashMap<i32, f32> = {
            let pts: std::collections::BTreeSet<i32> =
                self.path_cache.keys().into_iter().map(|k| k.0).collect();
            pts.into_iter().map(|pt| (pt, self.pt_half(pt))).collect()
        };
        self.path_cache.retain(|k, v| {
            // no path: a building put up can't open one (rs275 replayed, 23:00: 349 walks with none asked 2,728 times,
            // dropped at every building, `cv.full`)
            let Some(l) = *v else { return !freed };
            let (a, b) = ((k.1 as f32, k.2 as f32), (k.3 as f32, k.4 as f32));
            // the walk is asked again when the building can be on its course: not a question asked twice, the ground
            // changed. vfy280 replayed (0:00-3:00): of 4426 walks asked again so, 1104 came back changed (5-95%: -1.7%
            // to +1.3%, the most -30%), the engine's own estimate moving with the ground. Its length is the coarse
            // estimator's, which moves with a building anywhere in its blocks near the route, not only on the course: a
            // bound tight to the course kept 124 more and kept answers the engine had changed (vfy280 f=1034, a far
            // Extractor job valued 23259 against the live 19789)
            let sum = (at.x - a.0).hypot(at.z - a.1) + (at.x - b.0).hypot(at.z - b.1);
            sum > l + k.5 as f32 + 2.0 * (bh + halves.get(&k.0).copied().unwrap_or(0.0))
        });
        // the raid's ways are read off the ground itself, which a building doesn't change (`raid_paths`): only a building
        // of ours gone lets its own go
        if let Some(id) = gone {
            self.raid_path_cache.borrow_mut().1.remove(&id);
        }
        // a walk's course comes from the same estimator as its length and is let go by the same ellipse (its length the
        // course's own); a walk with no course found goes when a building goes
        self.walk_routes.retain(|k, v| {
            if v.len() < 2 {
                return !freed;
            }
            let l: f32 = v.windows(2).map(|w| w[0].d2(&w[1])).sum();
            let (a, b) = ((k.1 as f32, k.2 as f32), (k.3 as f32, k.4 as f32));
            let sum = (at.x - a.0).hypot(at.z - a.1) + (at.x - b.0).hypot(at.z - b.1);
            sum > l + k.5 as f32 + 2.0 * (bh + halves.get(&k.0).copied().unwrap_or_else(|| self.pt_half(k.0)))
        });
        self.route_cache.borrow_mut().retain(|_, routes| {
            routes.retain(|(half, p, _)| {
                // a walk with none found may have one once a building goes
                if p.len() < 2 {
                    return !freed;
                }
                let (near, step) = econ::path_near(p, at);
                near > econ::footprint_half(d) + *half + step
            });
            !routes.is_empty()
        });
        if let Some(id) = gone {
            self.patch_behind(id, true);
        }
    }

    /// A unit of ours finished: marked done and logged (`[ANV] built`); the builder whose building it is goes on to its
    /// next job, one born in a lab is moved out of its yard first, a lab done makes the plans stale, an eye or a pulse
    /// goes to its part (`eyes_done`); a building clears the raid caches that read our base
    pub fn on_finished(&mut self, g: &mut Game, u: i32) {
        // an armed building's way goes into the lists behind the tower sites as it stands (`patch_behind`); an unarmed
        // one's once its road is read (`raid_paths`, a frame or a few later), so its sites are not weighed twice
        self.world.add_own(g, u, true);
        if self.def(g.unit_def(u)).is_some_and(|d| !d.mobile && d.is_armed()) {
            self.patch_behind(u, false);
        }
        let def = g.unit_def(u);
        let Some(d) = self.def(def).cloned() else {
            return;
        };
        // a building stands open to raids from here on (`Raids`)
        if !d.mobile {
            if let Some(by) = self.world.own.get(&u).map(|o| o.begun_by) {
                self.raids.stood_up(u, by, def, g.frame);
                team::raids_are(g.ally, g.team, self.raids.sums());
            }
        }
        // a lab's unit done: its next one's gap starts here (`lab_gap`)
        if d.mobile {
            if let Some((lab, e)) = self.lab_gap.iter_mut().find(|e| e.1.0 == u) {
                e.1 = g.frame;
                // and it counts in what the lab makes (`lab_made`)
                let made = self.lab_made.entry(*lab).or_insert((0.0, 0.0, 0.0, 0.0));
                *made = (made.0 + 1.0, made.1 + d.cost_m, made.2 + d.cost_e, made.3 + d.build_time);
                // the unit queued behind it is the lab's order now
                if let Some(next) = self.fac_next.remove(lab) {
                    self.fac_order.insert(*lab, next);
                }
                // a builder helping the lab was weighed for the unit just done (`give_help`), and its guard goes on to the
                // next one, which nobody weighed: it is due to be weighed again, before every other helper and the one
                // drawing most first (`help_due`, `builders`), the next unit's help against its plan's next job. Never
                // weighed again, the commander weighed onto the Vehicle Plant for the 4 s left of Construction Vehicle #1644
                // helped the Stout after it for 9 s more at 185 energy/s, the store 1,600 -> 0 (sim hj1 f=10518-10891, the
                // stall stop at 6:03). Weighed all at once, one at a time in rounds of their own (`again`), the ~40 helpers
                // held the round open 3 frames each and the plant's next unit waited past the idle stop (sims ho0/ho1:
                // Vehicle Plant #4101 idle f=49230-49320 behind the ASSIST train of its own helpers)
                let lab = *lab;
                let helpers: Vec<i32> =
                    self.world.own.values().filter(|o| o.by != "nano" && o.job == Job::Assist(lab)).map(|o| o.id).collect();
                for h in helpers {
                    self.weighed_on.remove(&h);
                    self.found_nothing.remove(&h);
                    self.help_due.insert(h);
                }
                // built for an ally: it goes to them, and no branch of ours is given it
                if self.deliver(g, lab, u, &d) {
                    return;
                }
            }
        }
        // command gives it to its branch: only that branch orders it (`chain`)
        self.assign(u, &d);
        g.log(&format!(
            "[ANV] built {} t={}s",
            d.name,
            g.frame / FPS as i32
        ));
        // the builder whose building this is goes on to its next job now, as a player's queued next building does: the
        // engine ends its build order at the builder's next command update and only then calls it idle, which our slow
        // update met one look later (gate13: each Solar done at f=381/696/1011/1326/1641, the commander idle at +10, the
        // next ordered at +25 each time, 2 s of the commander's first minute stood still)
        // one born in a lab stands in its yard, and the lab begins nothing more until it is out: its first order of work
        // goes behind a move past the exit (`Game::leave`). The yard is the lab's ground (footprints are in 8-elmo squares,
        // turned with the facing); the point out is past the edge the lab faces by the unit's own size
        if d.mobile {
            let at = g.unit_pos(u);
            let labs: Vec<(i32, Vec3, f32, f32)> = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| self.def(o.def).filter(|l| l.factory && !l.mobile).map(|l| (o.id, o.pos, l.xsize as f32 * 4.0, l.zsize as f32 * 4.0)))
                .collect();
            // an ally's lab too: what it built for us stands in its yard when it becomes ours, and must clear it
            let theirs = self.ally_labs.iter().filter(|l| l.lab != 0).filter_map(|l| {
                self.def(l.def).map(|d| (l.lab, l.at, d.xsize as f32 * 4.0, d.zsize as f32 * 4.0))
            });
            let labs: Vec<(i32, Vec3, f32, f32)> = labs.into_iter().chain(theirs).collect();
            for (lid, lp, x, z) in labs {
                let face = self.world.ally_face.get(&lid).copied().unwrap_or_else(|| g.unit_facing(lid));
                let (hx, hz) = if face % 2 == 0 { (x, z) } else { (z, x) };
                if (at.x - lp.x).abs() > hx || (at.z - lp.z).abs() > hz {
                    continue;
                }
                let own = 2.0 * econ::footprint_half(&d);
                let (dx, dz) = match face {
                    0 => (0.0, hz + own),
                    1 => (hx + own, 0.0),
                    2 => (0.0, -hz - own),
                    _ => (-hx - own, 0.0),
                };
                let mut out = lp;
                out.x += dx;
                out.z += dz;
                g.born_in(u, lp, hx, hz, out);
                break;
            }
        }
        // a lab standing is news to the plan's army forecast (`plan_held`): the plan made before it put its turn to the
        // army after the constructors it planned for it (`crew.turn`), and once the lab stands, which it makes first is
        // its own pick's decision, weighed there against the army itself. Kept as planned, the lab's first pick read
        // every spot its constructor could take unheld (sim es11/exp1 f=3000: the 0:12 plan's `plan_held=0`, `held=0
        // won=0`, `armck=-0.89 jobs=3 spot=-`, a Pawn first), and the commander's replan 300 frames later read the same
        // spot at 0.97 (`armck=23.8 best=3418`); the constructor came after the Pawns, the boost stop gate at 2:29, while
        // the same-map winners' labs make their constructor first. From the lab's finish, at the plan's own pace
        if d.factory && !d.mobile {
            let now = g.frame as f32 / FPS;
            if let Some((from, pace, stand, set)) = self.plan_army.get().filter(|p| p.0 > now) {
                self.plan_army.set(Some((now.min(from), pace, stand, set)));
            }
        }
        if !d.mobile {
            let at = g.unit_pos(u);
            let r = (d.xsize.max(d.zsize) * 8) as f32;
            // whoever was sent to build it has finished one (`Game::count_open`, the unfinished gate)
            g.building_stands(def, at, r);
            let mut done_by: Vec<i32> = Vec::new();
            for o in self.world.own.values_mut() {
                if matches!(o.job, Job::Build { def: b, pos } if b == def && pos.d2(&at) < r) {
                    o.job = Job::None;
                    o.spend = 0.0;
                    o.vpm = 1.0;
                    o.job_frame = g.frame;
                    done_by.push(o.id);
                }
            }
            // and while a round is still being decided, they are in it, first: no round begins before it ends
            // (`econ_open`), and the helpers priced again one at a time after the split (`again`) held it open past
            // the owner's 3 s. The Beaver #8798, its Solar done at f=50831, stood behind 40 helpers of the Vehicle
            // Plant priced again one every 3 frames to the idle stop at 50940 (sim hm2, 28:18)
            if self.econ_open() || !self.again.is_empty() {
                for b in done_by.into_iter().rev() {
                    self.again.retain(|x| *x != b);
                    self.again.insert(0, b);
                }
            }
        }
        let d = &d;
        let (builder, factory, armed) = (d.builder, d.factory, d.is_armed());
        let (mobile, commander) = (d.mobile, d.commander);
        // a lab done: constructors and fighters to come, which a plan made without it did not foresee (econ::follow_plan)
        if factory && !mobile {
            let oldest = self.plans.values().map(|p| p.frame).min().unwrap_or(g.frame);
            self.labs_done.retain(|&(_, f)| f > oldest);
            self.labs_done.push((u, g.frame));
        }
        if commander {
            self.learn_commander(def, true);
        }
        if commander
            && self
                .world
                .own
                .values()
                .filter(|o| self.def(o.def).is_some_and(|d| d.commander))
                .count()
                == 1
        {
            self.home = g.unit_pos(u);
        }
        if factory {
            self.fac_order.remove(&u);
            self.fac_next.remove(&u);
            self.lab_value += d.cost_m;
            // the turrets that built this frame are free again for the tree: their next order, the guard, was queued
            // behind it and holds no task (`take`, `on_created`)
            for o in self.world.own.values_mut().filter(|o| o.by == "nano" && o.job == Job::Assist(u)) {
                o.by = "";
                o.task_v = 0.0;
                o.job = Job::None;
            }
        } else if builder && !mobile {
            // a construction turret is the lab's build power: it assists the lab of ours in its reach (the nearest)
            self.lab_value += d.cost_m;
            let at = g.unit_pos(u);
            let lab = self
                .world
                .own
                .values()
                // - in its reach: a turret does not move, and one 1,639 off its nearest lab guarded it and never helped
                // (sim hx1 #1595, f=11003)
                .filter(|q| {
                    q.done
                        && !self.eating.contains_key(&q.id)
                        && self.def(q.def).is_some_and(|qd| {
                            qd.factory && !qd.mobile && q.pos.d2(&at) <= d.build_distance + (qd.xsize.max(qd.zsize) * 8) as f32 / 2.0
                        })
                })
                .min_by(|a, b| a.pos.d2(&at).total_cmp(&b.pos.d2(&at)))
                .map(|q| (q.id, q.pos));
            // - a lab's frame in its reach first (as `on_created` sends the turrets standing when it was begun)
            let frame = self
                .world
                .own
                .values()
                .filter(|q| !q.done)
                .find(|q| {
                    self.def(q.def).is_some_and(|qd| {
                        qd.factory && !qd.mobile && q.pos.d2(&at) <= d.build_distance + (qd.xsize.max(qd.zsize) * 8) as f32 / 2.0
                    })
                })
                .map(|q| q.id);
            if let Some(fr) = frame {
                g.log(&format!("[ANV-NANO] f={} #{u} builds lab frame #{fr}, then the lab it guards", g.frame));
            }
            self.due.push(Due::Turret(u, frame, lab.map(|l| l.0), "job"));
            if let Some((l, lp)) = lab {
                // the frame its guard was given: it lands `order_delay` later, and till then the turret has no order and
                // is not idle (`factories`, the idle turrets eaten)
                if let Some(o) = self.world.own.get_mut(&u) {
                    o.job_frame = g.frame;
                }
                g.log(&format!(
                    "[ANV-NANO] f={} #{u} guards lab #{l} d={:.0}",
                    g.frame,
                    lp.d2(&at)
                ));
            }
        } else if mobile && armed && !builder {
            // a builder with a gun (the commander, a combat engineer) builds first: in the army the builders' step never
            // picks for it (rs126: the commander joined the army at 0:00 and built nothing in 3 minutes)
            self.army.join(u);
            *self.force_cache.borrow_mut() = None;
            self.due.push(Due::Jams);
        }
        // an eye is sent to look, a pulse starts its stock: neither joins the army nor builds
        self.due.push(Due::EyeDone(u));
    }

    /// Command gives a finished unit to its branch, from what it is (docs/wiki/decision-chain.md): a lab to production,
    /// a builder (the commander too: it builds first, rs126) to the economy, a radar plane, scout, jammer or stockpiler
    /// to scouting, any other armed mobile unit to the army. A building with nothing to order stays with none (one that
    /// cloaks is the cloak's, `commander`)
    pub fn assign(&mut self, u: i32, d: &Def) {
        let b = if d.factory {
            Branch::Production
        } else if d.builder {
            Branch::Economy
        } else if eyes::is_eye(d) || eyes::is_jam(d, self.defs.radar_cell) || eyes::pulse_weapon(d).is_some() || eyes::is_cannon(d) {
            Branch::Scouting
        } else if d.mobile && d.is_armed() {
            Branch::Army
        } else {
            Branch::None
        };
        if let Some(o) = self.world.own.get_mut(&u) {
            o.branch = b;
        }
    }

    /// The part that commands unit `u` now: the one part whose orders it obeys (chain of command, owner 2026-12-11: "do
    /// you know what happens to subordinates who do not obey orders in the army?"). Set by command alone: its branch's
    /// head (`assign`), or the part command handed it to (`take`: rescue, safety, eating a lab, a lab frame's turrets, the
    /// D-gun), or within the army the part the army's pass gave it to (a chase, a raid party, the scout, and micro in
    /// contact: `close`). Kept micro's for a whole step (`step_at`), its turn-backs with a step under way were gone (0 of 348-1,635),
    /// but the army lost the members it needed: 2 wins of 4 against 3, and 52,000-113,000 lost (sim v1 against v2)
    pub fn commander(&self, u: i32) -> &'static str {
        let Some(o) = self.world.own.get(&u) else { return "" };
        if !o.by.is_empty() && o.by != "job" {
            return if o.by == "rescue" { "safe" } else { o.by };
        }
        match o.branch {
            Branch::Economy => "job",
            Branch::Production => "lab",
            Branch::Scouting => "eyes",
            // one on its way to be mended is that part's until it is whole (`mend`): before micro, which would step it back in
            Branch::Army if self.army.mend.contains_key(&u) => "mend",
            // a bomber is the wing's, waiting or on its run (`bomb_run`): before contact and joins, which sent them one at
            // a time (sim ka_3: 23 Thunders, none of them ever on a run of several, 0 kills, all 23 lost)
            Branch::Army if self.army.wing.contains(&u) => "bomb",
            Branch::Army if self.close.contains(&u) => "micro",
            // - and one micro took into a fight, until that step ends: left the army's, the army sent it back to its
            //   place before it fired, and of 14,443 sent so only 1,292 ever hit the foe, with four times their damage on
            //   others (Hammer #4878 joined at Toaster #5180 f=36165, sent back by the army 142 frames later, sim jn_3).
            //   Every step micro's (`step_at`) lost games, the army short of the members it needed (above); a join is
            //   priced as the fight its units make in the order they come (`come_as_they_walk`)
            //   The fight is the unit's for the time it was priced at, not its step alone: back at the army's at its first
            //   shot, the army's form-up marched it to its slot mid-fight and the next join took it again, and joined
            //   units dealt 0.37 of the fire forecast for them per second of their fights (Pawn #2309 joined an LLT at
            //   f=23730 priced to 9.4 s, hit it from 3.1 s, moved off at 3.2 by the attack's `[ANV-FORM]`, sim jx_1)
            Branch::Army if self.joins.contains_key(&u) => "micro",
            Branch::Army if self.army.hunt.contains_key(&u) => "hunt",
            Branch::Army if self.army.goal_at(u).is_some() || self.army.lent.contains_key(&u) => "raid",
            Branch::Army if self.army.escort.contains_key(&u) => "escort",
            Branch::Army if self.army.scout.is_some_and(|s| s.0 == u) => "scout",
            Branch::Army => "army",
            // a finished building whose one order is its cloak (a Twilight, a cloakable fusion) is the cloak's: the plan
            // gives it that task, so the cloak's order is the plan's. With no commander it had no task, and every cloak
            // put on it was a unit deciding apart (sims gate, gs_coh, gs_aa, aa_3: `apart` at 24:12, 14:17, 13:09, 9:24,
            // `#.. armamex ordered by cloak: command's plan has no task for it`)
            Branch::None if o.done && self.def(o.def).is_some_and(|d| d.can_cloak) => "cloak",
            Branch::None => "",
        }
    }

    /// Whether branch `from` commands unit `u` now: its own commander, the yard's clearing for a builder, the cloak for any
    /// unit that has one, the aim for the army's parts
    pub fn commands(&self, u: i32, from: &str) -> bool {
        let cmd = self.commander(u);
        from == cmd
            || (from == "yard" && cmd == "job")
            || from == "cloak"
            || (from == "aim" && matches!(cmd, "army" | "micro" | "hunt" | "raid" | "escort" | "scout" | "bomb" | "mend"))
    }

    /// Every order of the Brain passes here with the part that gives it, and goes out only from the unit's commander
    /// (`commander`); any other part's is refused, never sent, and counted for `[ANV-CHAIN]` (part > commander). Two
    /// parts under one commander act through it: the economy's yard keeping a builder out of a lab's yard (its own
    /// build order's step), safety's cloak on any unit (it changes no order its commander gave), and the army's fire (micro's aim) on any unit of the army's, whichever of its parts moves it:
    /// the part moving it says where, fire says at what (sim chain4: 276 aims refused on chasing units, lost at 23:14). Sim chain1 14:00,
    /// before: micro and the army loop moved the same units 89 and 74 times a minute, safety ordered builders 43
    /// A refusal is insubordination, a part ordering a unit not under it, and ends the game at once (owner,
    /// 2026-12-11: "ANY 1 INSUBORDINANCE INSTANTLY ENDS A RUNNING GAME OR A SIMULATION"): logged here as
    /// `[ANV-INSUB]` (`tools/stop_gates.py` insub stops a real game; the sim ends on `insub`)
    pub fn chain(&self, g: &Game, u: i32, from: &'static str) -> bool {
        let cmd = self.commander(u);
        let ok = self.commands(u, from);
        if !ok {
            *self.chain_n.borrow_mut().entry((from, cmd)).or_insert(0) += 1;
            self.insub.set(self.insub.get() + 1);
            g.log(&format!(
                "[ANV-INSUB] f={} #{u} {} ordered by {from}, its commander is {}",
                g.frame,
                self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or("?", |d| d.name.as_str()),
                if cmd.is_empty() { "none" } else { cmd }
            ));
        }
        // whose order the next one handed up for it is: command sends it, if its plan gave it (`carry_out`)
        // A cloak put on or off a unit the army commands is that part's fighting micro, and goes up as its own: the
        // churn gate leaves the fighting micro uncapped (owner, 2026-12-20: "for fighting micro no cap"). Handed up as
        // the cloak's, a hunting #4458 cloaking as each of theirs came near and uncloaking as it left stopped the gate's
        // game at 17:34 (sim gate, `13 orders in 945 frames, the last 78 4458 37382`)
        let from = if from == "cloak" && crate::game::fighting(cmd) { cmd } else { from };
        if ok {
            g.told.borrow_mut().insert(u, from);
        } else {
            g.told.borrow_mut().remove(&u);
        }
        ok
    }

    /// A stop to a unit, from its commander only (`chain`), sent only when the unit carries an order: an idle unit has
    /// nothing to stop, and the stop is one more order a minute (the churn gate). Sim ch7 f=19170-19290: the commander
    /// stopped by safety's rescue end and again by its fight end 120 frames later, both inside the churn stop at 10:44
    pub fn stop_unit(&self, g: &mut Game, u: i32, from: &'static str) {
        if self.chain(g, u, from) && g.unit_order_count(u) > 0 {
            g.stop(u);
        }
    }

    /// Every move of a unit goes out here, the army's and safety's (a builder's leave, fight or rescue walk; sim ch7
    /// f=19170-19200: safety walked the commander at a foe three times in 30 frames, the churn stop at 10:44), from the unit's commander only (`chain`): the army's pass gives the
    /// place (formation), or the part it handed the unit to (a chase, a raid party, the scout); a unit in contact is
    /// micro's (`close`: kite, strafe, step from the fire on its place now) and is given back when contact ends. A pull
    /// back (`army.mode` retreat) hands no unit to micro: micro steps none while it lasts. Sim chain1 14:00: micro and
    /// the army loop moved the same units 89 and 74 times a minute, each undoing the other's
    /// Returns whether the unit now carries a walk to `to` (sent here, or the one it carries covers the same ground):
    /// a caller records a place as sent only then. Recorded whatever this said, a move held below was read as sent and
    /// never sent again: the member stood on its old hold while the form-up waited on it (sim rb8a f=26947-27037, a
    /// Warrior #4087 the wave's last at (3069,2006), `d=3123 was=3123 sent=0`; 676 of 1,086 ticks of an army of 30 or
    /// more with 70% of it holding, 14:00-30:00)
    #[track_caller]
    pub fn army_move(&mut self, g: &mut Game, u: i32, to: Vec3, from: &'static str) -> bool {
        self.army_go(g, u, to, from, None, false)
    }

    /// `army_move`, with how near a place must be to the one last given to count as the same: `look`, the sight of a unit
    /// sent to see a place (a scout); None for one sent to fight, which covers the ground its guns reach. `life`: the walk
    /// takes the unit out of fire (`safety`'s leave), and waits for nothing (`walk_waits`)
    #[track_caller]
    pub fn army_go(&mut self, g: &mut Game, u: i32, to: Vec3, from: &'static str, look: Option<f32>, life: bool) -> bool {
        // refused when another part commands it: its place is forgotten, so the army sends it again once the unit is
        // back under it
        if !self.chain(g, u, from) {
            self.army.slot.remove(&u);
            return false;
        }
        // a unit's place stands 10 game seconds once given (owner, 2026-12-11: "you are allowed to redecide every 10
        // seconds max"; the churn gate, at most 10 orders a unit a minute). Sim ch2 f=4927-5617: armpw #1210 sent 11
        // times in 23 s by the army's tick, its rejoin and a post by turns (1256,2664) -> (3191,2358) -> (1580,2747) ->
        // (2431,2719), each part undoing the last; v1a52's fighters took 16.6 moves a minute and died 3:1. A move inside
        // the hold is not sent and its slot forgotten, so the army sends the place it then holds once the hold is over
        // (`[ANV-MOVEHOLD]` counts them a minute in `[ANV-CHECK]`)
        // a place inside its own reach of the one it was last sent, while it still walks there or stands at it, is no new
        // order: from either it covers the same ground, and sent again it only restarts the path. The hold below drops
        // the slot, and the army sent the same place again as each hold ended: sim ch5 f=19447-20947, a Hammer #1777
        // told (4598,1961) six times 300 frames apart, the churn stop at 12:06; sim ch6 f=21457-23017, a Warrior #2449
        // told places 9-80 apart as the formation's middle drifted, the churn stop at 12:55
        // - and only while that walk is the unit's last order: a builder is given jobs between two walks. The commander
        // #1000, walked to (1840,2880) at f=46682 and since on a guard, was to rescue the Sentry there: the guard in its
        // queue passed for the old walk, the rescue was logged `under way` for 435 frames and never sent (sim vu8
        // f=49920-50355). A member of the body keeps its place under the aims and patrols the army gives it there
        let member = self.army.members.contains(&u);
        let walks = |f0: i32| member || g.last_sent_at(u) == Some(f0);
        if let Some(last) = self.army.moved_at.get(&u).filter(|w| walks(w.0)).map(|w| w.1) {
            if let Some((o, d)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o, d))) {
                // a step in contact is for the distance to a foe, not for the ground covered: it is the same only within
                // what it walks in a tick, and only while it walks there. Read by its reach, a Thug #1463 under a Pawn's
                // fire 133 away was told to step back 238, found that inside its own 380, and stood with no order while
                // each look logged the step as sent (sim idle21 f=16950-17010, the idle stop at 9:27)
                let step = d.speed * (2 * SLOW) as f32 / FPS;
                let micro = from == "micro";
                // - and a scout's place is for what it sees from there: read by its bombs' reach, a spot 1,130 from its
                // last place was the same place to the Stormbringer #6943, which stood with no order while the log said it
                // was sent (sim vi4 f=34117, the idle stop at 19:00)
                let reach = if micro { step } else { look.unwrap_or(d.range_ground.max(d.radius)) };
                let near = !micro && o.pos.d2(&last) <= step;
                // - and safety's place is chosen for the fire on it: one a tower of theirs reaches is not the same as one
                // it doesn't (asked for safety's walks only: the army goes into a tower's reach by a plan that weighed it)
                let into_fire = from == "safe" && last.d2(&to) <= reach && {
                    let d = d.clone();
                    self.tower_covers(last, &d) && !self.tower_covers(to, &d)
                };
                // (one chasing a foe walks to the foe, one guarding the last of the wave walks with it: not to that place)
                // - a guard: asked of the last order itself. Kept in a list nothing wrote to any more, it never held: v1a266 T2
                // 26:50, the Fatboy #508 was to lead 21 on, its guard of #15044 passed for a walk there, #15044 was told to
                // guard it, and the side's attack stood 210 s in that ring
                if same_place(last.d2(&to), same_within(reach, step, life, from == "safe" && near), into_fire) && still_goes(near, || g.unit_order_count(u) > 0, g.guard_sent_last(u)) && !self.army.chasing.contains_key(&u) {
                    self.army.want.remove(&u);
                    return true;
                }
            }
        }
        // the hold is for a place still being walked to: a unit with no order left carried its last one out, and its next
        // place undoes nothing. Held too, a Tick that reached its place stood with no order till its 10 s were over (sim
        // idle1 f=3240-3300, Tick #1091, its scout walks of f=3157 and 3247 both held; the idle gate's stop at 1:50)
        // - but a unit the army's round commands keeps the whole 10 s: one there early is given work by it (`army_rest`),
        // and let out on arrival it took a place at every short hop, a Grunt #1393 ten in 1,440 frames, 30, 90 and 60
        // apart (sim idle11 f=7027-8467, the churn stop at 4:53). One in contact, hunting, raiding or scouting has no
        // such rest: held too, a Pawn #1259 at its place stood before a Grunt 204 away, its reach 180, micro's step to it
        // refused 7 frames before the hold was over (sim idle12 f=6600, the idle stop at 3:42)
        let body = self.army.members.contains(&u) && self.commander(u) == "army";
        let busy = body || g.order_on_way(u) || g.unit_order_count(u) > 0;
        if busy && walk_waits(self.order_stands(g, u), life) {
            self.army.slot.remove(&u);
            // the plan's place, kept for when it comes to rest: sent on to its old order's place instead, 52 members walked
            // into the Goliaths 1,060 from the attack's target (sim fk_1 f=40275, `Army::want`)
            if body && from == "army" {
                self.army.want.insert(u, to);
            }
            self.ctr.move_held += 1;
            // a member whose place is held back and that has no order is given work by this round: left out, the Pawn
            // #3268, its walk over at the map's edge, stood till the next round, 37 frames on (sim vh2, the idle stop at
            // 12:20)
            if body && !g.order_on_way(u) && g.unit_order_count(u) == 0 {
                self.army.rested.insert(u);
            }
            return false;
        }
        // a member with no order told to go where it stands has no walk to make: the round gives it work instead, one
        // order and not two
        if body && !g.order_on_way(u) && g.unit_order_count(u) == 0 {
            let there = self.world.own.get(&u).is_some_and(|o| self.def(o.def).is_some_and(|d| o.pos.d2(&to) <= d.speed * SLOW as f32 / FPS));
            if there {
                self.army.rested.insert(u);
                self.army.want.remove(&u);
                return true;
            }
        }
        // the `dither` gate (owner, 2026-12-21, of the 10 s every order stood: "we want nothing hardcoded but optimise
        // against churn"; it replaces the `redecide` gate on that hold): a unit turned back toward the place it was sent
        // away from, while it still walks to the place between, farther apart than its guns reach. Such an order undoes
        // the last and gains nothing over keeping it: v1a52 turned its attack between a Twin Guard and a Moho 1,200 apart
        // six times in 22 s (f=36427-37057). The fighting micro's steps are for the distance to a foe and not counted
        if let (Some(&(f0, b)), Some(&a), Some(o)) = (self.army.moved_at.get(&u), self.army.moved_before.get(&u), self.world.own.get(&u)) {
            let reach = self.def(o.def).map_or(0.0, |d| d.range_ground.max(d.radius));
            let walking = g.order_on_way(u) || g.unit_order_count(u) > 0;
            if from != "micro" && walking && a.d2(&b) > reach && o.pos.d2(&b) > reach && to.d2(&a) < to.d2(&b) {
                self.dither.set(self.dither.get() + 1);
                g.log(&format!(
                    "[ANV-DITHER] f={} u={u} from={from} back to ({:.0},{:.0}) from ({:.0},{:.0}) sent f={f0}, before ({:.0},{:.0}), at ({:.0},{:.0}) step={} close={} mode={}",
                    g.frame, to.x, to.z, b.x, b.z, a.x, a.z, o.pos.x, o.pos.z,
                    self.step_at.contains_key(&u) as u8, self.close.contains(&u) as u8, self.army.mode
                ));
            }
        }
        if let Some(&(_, b)) = self.army.moved_at.get(&u) {
            self.army.moved_before.insert(u, b);
        }
        self.army.moved_at.insert(u, (g.frame, to));
        self.army.patrol.remove(&u);
        self.army.want.remove(&u);
        self.army.chasing.remove(&u);
        self.army.hunt_guard.remove(&u);
        g.move_to(u, to, 0);
        true
    }

    /// One foe run down by one fighter: an attack order naming it, given once. The engine's order follows the foe and
    /// ends when it dies or has been off our radar for four of the unit's slow updates (Recoil
    /// `CCommandAI::UpdateTargetLostTimer`), so nothing is sent again while it stands. It is a targeted attack, never an
    /// attack-move (owner, 2026-12-04: "army should not use attack move, thats very noob"). It keeps the 10 s hold of
    /// `army_move` against the unit's last place and is held by it in turn; a unit with no order left is not held.
    /// Micro sends a fighter that can't fire from where it stands by it too. Returns whether the unit now carries it
    pub fn chase_unit(&mut self, g: &mut Game, u: i32, e: i32, from: &'static str) -> bool {
        let busy = g.order_on_way(u) || g.unit_order_count(u) > 0;
        if !self.chain(g, u, from) {
            return false;
        }
        if busy && self.army.chasing.get(&u) == Some(&e) {
            return true;
        }
        if self.order_stands(g, u) {
            self.ctr.move_held += 1;
            return false;
        }
        // (with none left too: its guns fire at what comes near while it stands. It was told to guard a mate instead, and followed it
        // about, `v1a268`: a follower had a foe in range at 18 % of the looks with one near, an attacker at 33 %)
        let Some(at) = self.world.enemies.get(&e).map(|x| x.pos) else { return false };
        // the army's place for it is let go: it is sent there again once the chase is over
        self.army.slot.remove(&u);
        self.army.patrol.remove(&u);
        self.army.moved_at.insert(u, (g.frame, at));
        self.army.hunt_guard.remove(&u);
        self.army.chasing.insert(u, e);
        self.aim.insert(u, e);
        self.aim_at.insert(u, g.frame);
        g.attack(u, e, 0);
        true
    }

    /// Whether a new order to `u` would take from what its minute needs (`Game::order_room`): the churn gate's budget,
    /// whichever part gives it and whatever kind it is. Each kind held only against its own last one, an aim and a move
    /// came 7 and 97 frames apart by turns: 11 orders in 1,755 frames to a Wolverine #6068 and in 1,747 to a Jethro #1903
    /// (sims vm9 and vm3, the churn stops at 21:56 and 15:58). No order stands a fixed time: the 10 s it stood till
    /// 2026-12-21 was a crutch (owner: "10s guard is hardcided? we want nothing hardcoded but optimise against churn"); an
    /// order that undoes the last is the `dither` gate's (`army_go`), and the fighting micro is not counted
    pub(crate) fn order_stands(&self, g: &Game, u: i32) -> bool {
        !g.order_room(u, crate::game::ORDER_PACE)
    }

    /// Every aim goes out here: a unit's fire is set on `e` by the part `from` that commands it (`chain`). An aim stands
    /// 10 game seconds once set (owner, 2026-12-11: "you are allowed to
    /// redecide every 10 seconds max"); a new one inside the hold is not sent. Three parts set aims each on its own and
    /// undid each other: sim ch6 f=23130-23257, a Warrior #2449 set on a Muskrat #2464 by the chase and on a Construction
    /// Vehicle #1190 by micro by turns, five aims in 127 frames, the churn stop at 12:55. Returns whether `e` is its aim
    pub fn aim_unit(&mut self, g: &mut Game, u: i32, e: i32, from: &'static str) -> bool {
        // a fighter with no order left is told to attack: the order is its work, and it follows the foe out of its reach,
        // as a player clicks a unit onto a foe. BAR's set-target is no order: a Pawn #1259 at its place with a Grunt
        // aimed at stood with an empty queue (sim idle14 f=6600-6660, the idle stop at 3:42). Neither hold below is for
        // it: they keep an order from being undone, and it has none
        let free = self.world.own.get(&u).is_some_and(|o| self.def(o.def).is_some_and(|d| d.mobile && !d.builder))
            && !g.order_on_way(u)
            && g.unit_order_count(u) == 0;
        if free {
            // - but only while its minute has room for it: a foe that falls at once leaves it free again, and an attack a kill was four
            // orders in 285 frames to a Banshee #4654 (sim idle40 f=24405-24690). Its guns pick their own targets till then
            if self.order_stands(g, u) {
                return false;
            }
            if self.chain(g, u, from) {
                g.attack(u, e, 0);
                // it patrols no more
                self.army.patrol.remove(&u);
                // and it stands the 10 s of any order the army gives a member: not marked, the round sent the Jethro #1903
                // to wait beside another 7 frames after its attack order (sim vm3 f=27900-27907, the churn stop at 15:58)
                if let Some(at) = self.world.own.get(&u).map(|o| o.pos) {
                    self.army.moved_at.insert(u, (g.frame, at));
                }
            }
            self.aim.insert(u, e);
            self.aim_at.insert(u, g.frame);
            return true;
        }
        if self.aim.get(&u) == Some(&e) {
            return true;
        }
        // held whether or not the last target still stands: once it dies the engine's own pick fires on until the hold
        // ends (sim ch8 f=22245-22455: a Warrior #1420 set on five Rockos one after another as each fell, the churn
        // stop at 12:57)
        if !g.order_room(u, crate::game::ORDER_PACE) {
            self.ctr.aim_held += 1;
            return false;
        }
        // - and so is one inside the hold of the unit's last order of any kind: an aim only sharpens what the engine fires
        // at on its own, and a move and an aim each held 10 s apart still came 5 s apart to one unit (sim rb1a f=15637-17340,
        // a member #1210 moved by the army every 300-450 frames and aimed by micro between, 1827, 2163, 2051, 2023, 2079,
        // the churn stop at 9:38)
        if self.order_stands(g, u) {
            self.ctr.aim_held += 1;
            return false;
        }
        if self.chain(g, u, from) {
            g.set_target(u, e);
        }
        self.aim.insert(u, e);
        self.aim_at.insert(u, g.frame);
        true
    }

    /// One holder per unit, one decision tree (owner, 2026-12-11: "one brain, one decision tree, no competing"). A part
    /// that orders a unit takes it here first, with what its task is worth in metal-equivalent: a free unit, or one its
    /// own part holds, is taken; one held by another part only with more value, and then the old task is let go in the
    /// same step (its job, claim, plan and spend), so the forecast stops counting what the unit no longer does. Without
    /// it each part ordered on its own: the eating of an idle lab sent a reclaim over a builder's build with its job and
    /// claim kept, the turrets' assist was replaced by a newer frame's repair whatever they held. `[ANV-TAKE]` logs each
    /// taking from another part and `[ANV-KEEP]` each refused, for the gates' back-and-forth (`flip`) reading
    pub fn take(&mut self, g: &Game, u: i32, by: &'static str, v: f32) -> bool {
        self.take_for(g, u, by, v, f32::INFINITY)
    }

    /// `take` for a task that holds the unit `secs`: an economy job it interrupts waits for it, so the
    /// task has to beat only what the wait costs (`put_off`), and holds the unit at both worths while it runs
    pub(crate) fn take_for(&mut self, g: &Game, u: i32, by: &'static str, v: f32, secs: f32) -> bool {
        let lost = self.world.own.get(&u).map_or(0.0, |o| put_off(o.by, o.task_v, secs, self.h));
        self.take_over(g, u, by, v, lost)
    }

    /// `take_for` where what the task it interrupts loses is known already (`was_v`)
    fn take_over(&mut self, g: &Game, u: i32, by: &'static str, v: f32, was_v: f32) -> bool {
        let Some(o) = self.world.own.get(&u) else { return true };
        let was = o.by;
        // the job it goes back to is still its work: held at the shot's worth alone, the economy's next look would take the
        // unit back for that same job before the shot
        let v_held = if was_v < o.task_v { v + o.task_v } else { v };
        if was.is_empty() || was == by {
            if let Some(o) = self.world.own.get_mut(&u) {
                o.by = by;
                o.task_v = v;
            }
            return true;
        }
        if v <= was_v {
            g.log(&format!("[ANV-KEEP] f={} u={u} {was} v={was_v:.0} kept against {by} v={v:.0}", g.frame));
            return false;
        }
        g.log(&format!("[ANV-TAKE] f={} u={u} {by} v={v:.0} from {was} v={was_v:.0}", g.frame));
        // what is taken off its work decides anew when it is given back (`Plan::broken_off`)
        if matches!(o.job, Job::Build { .. } | Job::Assist(_)) {
            if let Some(p) = self.plans.get_mut(&u) {
                p.broken_off();
            }
        }
        self.claims.retain(|c| c.2 != u);
        self.clearing.remove(&u);
        self.reclaim_queue.remove(&u);
        self.reclaim_gives.remove(&u);
        self.raising.remove(&u);
        if let Some(o) = self.world.own.get_mut(&u) {
            o.job = Job::None;
            o.spend = 0.0;
            o.vpm = 1.0;
            o.job_frame = g.frame;
            o.by = by;
            o.task_v = v_held;
        }
        true
    }

    /// What turret `t` (build power `p`) gains on the energy producer's frame `u`, on which `on` build power works already,
    /// over staying at its lab, in metal. Gained: the producer stands sooner and makes its energy for that time, and the
    /// energy the turret would have drawn at the lab meanwhile stays in the store, both at the economy's price of energy
    /// (`Eco::p_e`: its floor while energy is plenty, so the turret then stays). Lost: the units its power would have made
    /// of the metal meanwhile, at the worth the lab's pick had. A turret whose minute has no room for another order
    /// (`Game::order_room`) is not asked again: nothing gained
    fn turret_gain(&self, g: &Game, eco: &econ::Eco, u: i32, t: i32, on: f32, p: f32) -> f32 {
        let (Some(d), Some(o)) = (self.def(g.unit_def(u)), self.world.own.get(&t)) else { return 0.0 };
        if !g.order_room(t, crate::game::ORDER_PACE) {
            return 0.0;
        }
        let secs = d.build_time / (on + p).max(f32::EPSILON);
        let sooner = d.build_time / on.max(f32::EPSILON) - secs;
        // the lab it guards: the nearest, as `on_finished` gives it
        let lab = self
            .world
            .own
            .values()
            .filter(|q| q.done && self.def(q.def).is_some_and(|qd| qd.factory))
            .min_by(|a, b| a.pos.d2(&o.pos).total_cmp(&b.pos.d2(&o.pos)));
        let (m, e, worth) = lab
            .filter(|l| self.lab_queued(g, l.id))
            .and_then(|l| self.fac_order.get(&l.id))
            .and_then(|&(_, x, w)| self.def(x).map(|x| (x, w)))
            .filter(|(x, _)| x.build_time > 0.0)
            .map_or((0.0, 0.0, 0.0), |(x, w)| (p * x.cost_m / x.build_time, p * x.cost_e / x.build_time, w));
        (econ::energy_rate(d, g) * sooner + e * secs) * eco.p_e - m * secs * worth
    }

    /// A unit of ours with nothing to do: an eye looks and goes on, a raid party member at its leg lets the party walk
    /// on, a build order given up by the engine is logged, and a lab with no orders left is no longer counted as making
    pub fn on_idle(&mut self, g: &mut Game, u: i32) {
        // an order of it still in command's hand, sent when the round is whole (`carry_out`): the idle is the order
        // before's, and what the round gave it stands. Read as the new order's own end, the job was let go before it was
        // sent and the plan went on to the one after: the Construction Vehicle #1973's Sentry given at f=20268 and sent at
        // 20272, idle told in between, its Construction Turret given at 20284 (sim cal25_4, the unfinished stop at 12:05;
        // cal25_16 #1196 f=18752-18766 the same)
        if g.order_held(u) {
            if g.unit_order_count(u) == 0 {
                self.idle_at.insert(u, g.frame);
            }
            return;
        }
        // the second idle since one order was sent: the first was the order before's, so this one is the order's own, come
        // and gone between two reads of the queue. Read as still on its way, the Construction Bot #1295's area reclaim
        // (sent f=6513; idle told at 6518 and 6544) left it a reclaimer with no order (sim idle9, the idle stop at 3:41)
        let sent = g.last_sent_at(u);
        // - with every order before the last one told done (`idle_at` after the one before it was sent), the first idle is
        // the last one's own
        // - and so is the idle after a finished order of the last one's kind, the one before it of another
        // (`own_order_done`): the commander #1008, walking, was sent at f=10638 to a wreck of 12 metal beside it. The
        // reclaim replaced the walk and was done by f=10677, and that one idle read as the walk's (sim idle15, the idle
        // stop at 5:58)
        let twice = self.idle_kept.remove(&u).is_some_and(|(f, _)| Some(f) == sent);
        let before = g.sent_before(u).is_some_and(|p| self.idle_at.get(&u).is_some_and(|&t| t > p));
        // - and so is one told with the unit on the place its last order sent it to (within its own footprint, and what it
        // walks between two reads, its place being the last read's): it walked there (sim vd8 f=24600-24690: the Stout
        // #2337 at its step's end, the idle read as the one of the order before, the idle stop at 13:44)
        // - of a walk alone: a guard or a patrol keeps as its place the ground the unit stood on when it was given, so the
        // idle of the walk before it passed for its own and it got another order on top, 23 frames after the guard: the
        // Janus #4535 eleven in 1,680 frames (sim vi2 f=30097/30120 and 31177/31200, the churn stop at 17:39)
        let there = g.walk_sent_last(u) && self.army.moved_at.get(&u).is_some_and(|&(f0, p)| {
            Some(f0) == sent
                && self.world.own.get(&u).is_some_and(|o| {
                    self.def(o.def).is_some_and(|d| {
                        o.pos.d2(&p) <= (d.xsize.max(d.zsize) * 8) as f32 + d.speed * SLOW as f32 / FPS
                    })
                })
        });
        if (twice || before || there || g.own_order_done(u)) && g.unit_order_count(u) == 0 {
            g.order_over(u);
        }
        if !g.order_on_way(u) && g.unit_order_count(u) == 0 {
            self.idle_at.insert(u, g.frame);
        }
        // a fighter's, with what decides who answers it: the Banshee #2155 stood from f=18840 to its order at f=18900 with
        // no line saying why no part had given it one (sim tw37, the idle stop at 10:30)
        if self.army.members.contains(&u) {
            g.log(&format!(
                "[ANV-REST] f={} #{u} idle: {} way={} queue={} sent={:?} asked={:?}",
                g.frame, self.commander(u), g.order_on_way(u), g.unit_order_count(u), sent, self.army.asked.get(&u)
            ));
        }
        // an eye that stopped looks where it stands and goes on
        self.due.push(Due::EyeIdle(u));
        // a fighter of the body with nothing to do: the army's round gives it work (`army_rest`)
        if self.army.members.contains(&u) {
            self.army.rested.insert(u);
        }
        // a party member at its leg: the party walks on once all are there
        if self.army.goal_at(u).is_some() {
            self.due.push(Due::Gather);
        }
        // one lent to an ally's goal, where it was told to go: it shoots the building there (`lent_step`)
        self.army.lent_new |= self.army.lent.contains_key(&u);
        // a build order ended with nothing of its kind standing there: the engine gave it up (when, and where the
        // builder stood, tell why)
        if let Some(o) = self.world.own.get(&u) {
            if let Job::Build { def, pos } = o.job {
                let r = self
                    .def(def)
                    .map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
                if !self
                    .world
                    .own
                    .values()
                    .any(|q| q.def == def && q.pos.d2(&pos) < r)
                {
                    g.log(&format!(
                        "[ANV-ORDER] f={} u={u} build {} at ({:.0},{:.0}) idle after {} frames, builder at ({:.0},{:.0})",
                        g.frame, self.def(def).map_or("?", |d| d.name.as_str()), pos.x, pos.z, g.frame - o.job_frame, o.pos.x, o.pos.z
                    ));
                }
            }
        }
        // the D-gun's fight goes on past its shot while a foe in sight is in its reach (read before the unit is borrowed)
        let dgun_on = self.world.own.get(&u).is_some_and(|o| o.by == "dgun" && self.dgun_foe_near(o.pos));
        if let Some(o) = self.world.own.get_mut(&u) {
            if o.job != Job::None && (g.order_on_way(u) || g.unit_order_count(u) > 0) {
                // the idle of the order before: a builder goes on to its next job as its building stands (`on_finished`),
                // and the engine's idle for the finished order comes a command update later, while the next build is on
                // its way; it erased that job (gate14: the Bot Lab ordered at f=301 and f=901, each erased at the same
                // frame, the lab stood at 3:04 where the winners' stood at 77 s). So for any order on its way, not a
                // build alone: the commander's guard of Bot Lab #1028 sent at f=12391 lost its job to the idle of the
                // build before, and the pick 15 frames later sent the same guard again (sim ch14b, the churn stop at
                // 7:19; ch13o f=6646/6661 the same, and the area reclaim at 7727/7741). And for one already arrived: a
                // finished build's idle comes a command update after it stands (`ending`), and the guard sent meanwhile
                // was in the queue when the idle was read - the commander's guard of #1028 at f=2011 cleared at 2015 and
                // sent again at 2026 (sim ch17g; 11 such pairs in ch17f). An idle with an order in the queue is the
                // order before's
                // - or that order's own, over the moment it arrived: told apart when it is no longer on its way (`idle_late`)
                if let Some(f) = sent.filter(|_| g.order_on_way(u)) {
                    self.idle_kept.insert(u, (f, crate::cause::now()));
                }
            } else if self.rescue.contains_key(&u) {
                // on a rescue, idle means it got there or lost the raider from sight: still the rescue's, sent again at
                // the next look (rs174 f=6180: the commander idle, the rescue let go while the Grunt still shot the lab)
                o.job_frame = g.frame - SLOW;
                // and that look is safety's, which runs on news of the fight: a builder's idle is news to the economy
                // alone (`engine.rs`), so the rescue was ended by nobody (sims vf7, vf8 f=7170-7216, the commander
                // there, the idle stops at 4:01)
                self.combat_dirty = true;
                self.dirty = true;
                self.event_news[NEWS_FIGHT] = crate::cause::now();
                self.event_news[NEWS_WORLD] = crate::cause::now();
            } else {
                // a fight whose walk ended with none of its foes left in sight is over now, and the unit the tree's
                // again: the commander #1000 killed its Grunt at f=11568, walked on to where it had stood, and was held
                // by the fight until 10 s after its order (sim idle24 f=11520-11880, the idle stop at 6:36)
                let gone = |f: &Vec<(i32, f32)>| {
                    !f.iter().any(|(e, _)| self.world.enemies.get(e).is_some_and(|e| e.los || e.radar))
                };
                if matches!(o.job, Job::Fight(_)) && self.engaged.get(&u).is_some_and(gone) {
                    self.engaged.remove(&u);
                    o.by = "";
                    o.task_v = 0.0;
                }
                let mended = match o.job {
                    Job::Repair(h) => Some(h),
                    _ => None,
                };
                o.job = Job::None;
                o.spend = 0.0;
                o.vpm = 1.0;
                o.job_frame = g.frame;
                // idle, its task is over: free for any part of the tree (`take`) - but for the D-gun's commander with a
                // foe in sight still in the shot's reach: the shot is one order and the fight is not over at it, it
                // reloads there (`dgun` lets it go when none is left). Let go at the shot, the economy sent it to a
                // Solar 1,100 off and the D-gun took it back the next frame, 13 orders in 43 s with two raiders on it
                // (sim gy3 f=24365-25668, #1000, the churn stop at 14:15)
                if !dgun_on {
                    o.by = "";
                    o.task_v = 0.0;
                }
                // its repair is over: what it mended is read again (`World::refresh`), the mending perhaps begun and done
                // between two reads (sim wd7 f=32641, the Sentry #2631)
                if let Some(q) = mended.and_then(|h| self.world.own.get_mut(&h)) {
                    q.mended = true;
                }
                // a walk out ends with its move
                self.leave_to.remove(&u);
                // and the job its threat was weighed for is over: the same foes are weighed again for the next one. Kept,
                // the Construction Bot #1295 was passed over by every pick once its wreck was in, a Pawn it had been
                // weighed under still about (sim idle7 f=6570, the idle stop at 3:41)
                self.threat_weighed.remove(&u);
                // and so is what was found for it on its way: a builder under an order is weighed only for a job that pays
                // (`helping`), never for a lab to help or a builder to guard. Kept, that nothing was read as unchanged once it
                // stood: the Construction Bot #1344, weighed on its walk out of the Bot Lab at f=6842, was passed over
                // until the base changed at 6921, when the lab's help was worth 154 (sim idle10, the idle stop at 3:51)
                self.found_nothing.remove(&u);
                self.weighed_on.remove(&u);
            }
        }
        // a lab's idle is its queue gone empty, read when the event is handled: the update of the same frame may already
        // have given it the next unit, and the idle that came before it then erased that order, so its draw left the
        // economy state until the unit was done (self05 f=5550: the Construction Bot ordered, the idle with 1 order
        // queued, the lab missing from `[ANV-SIM] flows` 5700-6750 while the engine pulled 85 e/s more than the model)
        if self.fac_order.contains_key(&u) && g.unit_order_count(u) == 0 {
            self.fac_order.remove(&u);
            self.fac_next.remove(&u);
        }
    }

    /// The idles told while an order was on its way (`idle_kept`), each weighed once that order has arrived or never will:
    /// with nothing in the queue the idle was that order's own, and the unit is free; with an order there it was the one
    /// before's
    pub fn idle_late(&mut self, g: &mut Game) {
        for u in self.idle_kept.keys().copied().collect::<Vec<_>>() {
            if !self.world.own.contains_key(&u) {
                self.idle_kept.remove(&u);
            } else if !g.order_on_way(u) {
                self.idle_kept.remove(&u);
                if g.unit_order_count(u) == 0 {
                    self.on_idle(g, u);
                }
            }
        }
    }

    /// A unit of ours lost to `attacker` (negative: none): its plan records let go, a raid party waiting on it gathered, a building killed by the
    /// enemy weighed again as a job (one we ate, one replaced by a stronger extractor or a frame left to decay is no
    /// loss), its builders' orders on a killed frame dropped, and its metal counted against the killer's kind (`team::traded`)
    pub fn on_destroyed(&mut self, g: &mut Game, u: i32, attacker: i32) {
        self.walk_over(g, u, true);
        self.turret_base.remove(&u);
        // our commander dead where that ends the game for our side: "gg", once (`Remarks::lost`, `falls_for_good`)
        let com = |id: &i32| self.world.own.get(id).and_then(|o| self.def(o.def)).filter(|d| d.commander);
        let turns = self.setup.modoption("evocom") == Some("1");
        if com(&u).is_some_and(|d| falls_for_good(attacker >= 0, turns && d.params.contains_key("evolution_target"), self.com_last()))
            && !self.world.own.keys().any(|o| *o != u && com(o).is_some())
        {
            let line = self.remarks.borrow_mut().lost();
            if let Some(line) = line {
                self.chat(g, g.frame, Hear::All, &line);
            }
        }
        // a finished unit of ours lost, said as its `built` line is: what we still have is read from both (the stop
        // gates' `duplab`: an Aircraft Plant rebuilt after raiders killed the first read as a second one, sim gate 8:23)
        if let Some(name) = self.world.own.get(&u).filter(|o| o.done).and_then(|o| self.def(o.def)).map(|d| d.name.clone()) {
            // and what killed it, by kind as we know it (`-` none or unseen): sim ch11 lost 71 Shellers and 58 Janus with
            // 55,000 army metal against their 3,000, and nothing said what killed them
            let by = self.world.enemies.get(&attacker).and_then(|e| self.def(e.def)).map_or("-".to_string(), |d| d.name.clone());
            // and where, and the killer from when we knew it (`since`; -1 never known), so each fight's forecast is closed
            // with what it cost there and split into what the forecast could count and what it could not
            // (`tools/fight_close.py`; gate od103 11:12: a squad of 23 sent with `ours=7942 theirs=6028` lost 1,333 metal in
            // 30 s, and no line said where). Written by 25c4433 and eb671e9, lost in the reset of 12-19 (eb31df2): the fight
            // gates closed every fight at nothing lost (sim fl_0..3, 46 attacks, 2026-12-21)
            let at = self.world.own.get(&u).map_or(Vec3::default(), |o| o.pos);
            let since = self.world.enemies.get(&attacker).map_or(-1, |e| e.since);
            g.log(&format!(
                "[ANV] lost {} t={}s by={by} at=({:.0},{:.0}) f={} u={u} kid={attacker} since={since}",
                name,
                g.frame / FPS as i32,
                at.x,
                at.z,
                g.frame
            ));
        } else if let Some(name) = self.world.own.get(&u).and_then(|o| self.def(o.def)).map(|d| d.name.clone()) {
            // and a frame lost unfinished, said apart: the `duplab` gate read the Advanced Bot Lab begun at 13:48 as a
            // second while the first, a frame, died at 13:42 (sim gate 2026-12-11)
            g.log(&format!("[ANV] lost frame {} t={}s", name, g.frame / FPS as i32));
        }
        // a party member lost: the rest may be standing at the leg waiting for it (asked after it leaves our units)
        let gather = self.army.goal_at(u).is_some();
        self.lab_gap.remove(&u);
        // a dead lab owes its ally nothing: the ally reads it gone and asks elsewhere (`Brain::buy`)
        self.for_ally.remove(&u);
        self.lab_prey.remove(&u);
        self.help_end.remove(&u);
        self.counted_on.remove(&u);
        self.held_walk.remove(&u);
        self.lab_made.remove(&u);
        self.army.moved_at.remove(&u);
        self.army.moved_before.remove(&u);
        self.army.sent_on.remove(&u);
        self.army.rested.remove(&u);
        self.idle_at.remove(&u);
        self.army.chasing.remove(&u);
        self.army.patrol.remove(&u);
        // a dead rescuer leaves the rescue lists: they are bounded by the units in use
        self.rescue.remove(&u);
        self.rescue_at.remove(&u);
        self.plan_was.remove(&u);
        self.plan_lost.remove(&u);
        // a building of ours lost is a job more (its ground to take again), weighed by the builder nearest it, as a
        // player sends one; and a plan with a job on its ground is weighed again. The rest stand: a builder fewer
        // shows in the economy against each plan's forecast, and a raider at a site in `foe_reach`. Every plan thrown
        // away at any loss was 501 of 650 plans let go (gate06 replayed to 25:00), each a full search of every job
        // - and one we ate ourselves is no loss: its ground is not to be taken back, and the plans near it hold (self107
        // 23:30-24:00: each eaten turret threw away the plans of the builders nearest it, `stale: a building lost on
        // its ground`, five replans in 30 s, each picking sites 70-105 s' walk away while 3,062 metal spilled)
        let eaten = self.eating.remove(&u).is_some();
        // nor is an extractor BAR took away under our stronger one (`unit_mex_upgrade_reclaimer`: destroyed with no
        // attacker when the one on top within 10 of it is done, its metal refunded): its spot is ours and better. Read as a
        // loss, each Moho done threw the plans near it away (vs102: `stale: a building lost on its ground` 7 s after
        // each, the Advanced Constructors hopping between Moho sites)
        let replaced = attacker < 0
            && self.world.own.get(&u).is_some_and(|o| {
                let ext = self.def(o.def).map_or(0.0, |d| d.extracts);
                ext > 0.0
                    && self.world.own.values().any(|q| {
                        q.id != u && q.pos.d2(&o.pos) <= 10.0 && self.defs.get(q.def).is_some_and(|d| d.extracts > ext)
                    })
            });
        // nor a frame of ours never finished that went with no attacker: its builder walked off it and BAR let the empty
        // frame decay. Its ground is free to take and nothing was lost; read as a loss, the commander's opening plan was
        // thrown away and its Bot Lab became a Hovercraft Platform on a map with no water (v1a19 f=2662: extractor frame
        // #10102 at (1024,2416), begun f=2341 when the commander was `out of reach` of it and went on to (800,2448);
        // `stale: a building lost on its ground` at f=2746, `other job armhp@1488,2720 (planned armlab@1488,2720)`)
        // - but one hit this very frame by a gun unseen was shot down: the engine names no killer out of our sight and
        // radar (`CEngineOutHandler::UnitDestroyed`), and the shot's direction and reach say where it can stand
        // (`Own::heard`, `FrameDark`). Read as decayed, its ground stayed free: the Construction Vehicle #1105 raised one
        // extractor at (5776,2416) four times under a Wolverine 650 off (sim wf5 f=13067-13697, the unfinished stop)
        let dark = self.world.own.get(&u).filter(|o| !o.done && !self.world.enemies.contains_key(&attacker)).and_then(|o| {
            let &(_, src, reach, ..) = o.heard.iter().rev().find(|h| h.0 == g.frame)?;
            Some(FrameDark::new(o.pos, src, reach))
        });
        let left_frame = attacker < 0 && dark.is_none() && self.world.own.get(&u).is_some_and(|o| !o.done);
        let eaten = eaten || replaced || left_frame;
        if let Some((at, half, lost)) = self
            .world
            .own
            .get(&u)
            .filter(|_| !eaten)
            .and_then(|o| self.def(o.def).filter(|d| !d.mobile).map(|d| (o.pos, econ::footprint_half(d), d.id)))
        {
            let on: Vec<i32> = self
                .plans
                .iter()
                .filter(|(_, p)| {
                    p.jobs.iter().any(|(j, _)| {
                        j.pos.d2(&at) <= half + self.def(j.def).map_or(0.0, econ::footprint_half)
                    })
                })
                .map(|(b, _)| *b)
                .collect();
            let near = self
                .plans
                .keys()
                .filter_map(|b| self.world.own.get(b).map(|o| (*b, o.pos.d2(&at))))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|x| x.0)
                // only when it can take the ground back before a fighter of theirs is on it: a straight walk and the
                // build at full power are the least it takes, and a site a fighter reaches sooner is no job (the plan's
                // `safe`). Its killer still there, each loss in a raid sent the same builder to a full search that came
                // back without it (gate15 replayed, 19:00-21:00: 27 of 52 plans let go, `a building lost`, the slowest
                // frames of the game)
                .filter(|b| {
                    let (Some(o), Some(ld)) = (self.world.own.get(b), self.def(lost)) else { return false };
                    let Some(bd) = self.def(o.def) else { return false };
                    let least = self.travel_line_secs(bd, o.pos, at) + ld.build_time / bd.build_speed.max(f32::EPSILON);
                    self.foe_reach(g, at) >= least
                });
            self.plan_lost.extend(on.into_iter().chain(near));
        }
        // a frame of ours the enemy killed: the engine keeps its builder's order and puts the frame up again where the
        // killer still reaches, so the builder never goes idle and its job is never weighed again (sim self92: a
        // Construction Bot's Sentry at (3776,2832) died to an Exploiter 2,272 times, 12:20-30:00). The loss is the news:
        // the builders ordered to build it stop and pick again, the killer now heard where it shot from
        // (or unseen, `dark`: where its shot came from)
        if (attacker >= 0 || dark.is_some()) && !self.world.own.contains_key(&attacker) {
            if let Some((at, def)) = self.world.own.get(&u).filter(|o| !o.done).map(|o| (o.pos, o.def)) {
                let half = self.def(def).map_or(0.0, econ::footprint_half);
                let alive: Vec<bool> = self
                    .frame_killed
                    .iter()
                    .map(|&(s, k)| self.world.enemies.contains_key(&k) || self.killers_stand(s, k, half))
                    .collect();
                let mut alive = alive.into_iter();
                self.frame_killed.retain(|_| alive.next().unwrap_or(false));
                // a killer we know holds it by where it is; one unseen by where it can be, the last shot's line in place
                // of an earlier one's at the same site
                if let Some(x) = dark {
                    g.log(&format!(
                        "[ANV-DARK] f={} frame at ({:.0},{:.0}) shot from the dark: reach={:.0} places={}",
                        g.frame, at.x, at.z, x.reach, x.places.len()
                    ));
                    self.frame_dark.retain(|y| y.at.d2(&at) > half);
                    self.frame_dark.push(x);
                } else if !self.frame_killed.iter().any(|(s, k)| *k == attacker && s.d2(&at) <= half) {
                    self.frame_killed.push((at, attacker));
                }
                // and the lab site kept there is searched again: the site search passes over that ground now
                // (`killed_site`), and the job on the kept site was dropped, so the decided lab had no job
                self.lab_sites.borrow_mut().retain(|e| !(e.0 == def && e.2.d2(&at) <= half));
                let ordered: Vec<i32> = self
                    .world
                    .own
                    .iter()
                    .filter(|(_, b)| matches!(b.job, Job::Build { def: d, pos } if d == def && pos.d2(&at) <= half))
                    .map(|(b, _)| *b)
                    .collect();
                // the builder is not stopped: the pick's order takes the place of the one it has, and a pick that finds
                // nothing stops it. Stopped here, it stood with no order until that pick: the Construction Vehicle #2107,
                // its Construction Turret shot down by a Pawn, from f=14790 past 14850 (sim idle26, the idle stop at 8:15)
                for b in ordered {
                    g.log(&format!(
                        "[ANV-ORDER] f={} u={b} build {} at ({:.0},{:.0}) frame killed by #{attacker}: picks again",
                        g.frame,
                        self.def(def).map_or("?", |d| d.name.as_str()),
                        at.x,
                        at.z
                    ));
                    self.plan_lost.insert(b);
                    // and what was weighed for the frame goes with it (`give_back`): with the threat kept, the same foe
                    // still about was no news, and every pick passed the builder over. The Construction Bot #3443, its
                    // extractor shot down by a foe it had been weighed under, stood from f=27945 (sim ww4, the idle stop
                    // at 15:34)
                    self.give_back(b, g.frame);
                }
            }
        }
        self.wreck_gen += 1;
        self.plans.remove(&u);
        // a building gone frees its ground, a unit gone leaves its wreck on its own
        g.falls(u);
        if let Some(o) = self.world.own.get(&u) {
            if let Some(d) = self.def(o.def).filter(|d| !d.mobile) {
                self.forget_ground(o.pos, d, Some(u), true);
                // a building gone can open the way to a site a walk did not reach, as it drops a path not found: kept
                // for good, one walled-in walk barred the only lab site for the rest of the game (vs96: barred at f=24510,
                // the walls died at f=27000, no lab offered in 636 picks to the end)
                self.no_reach.clear();
                self.pens.clear();
            }
        }
        // a building their ground units took: what those who come onto our ground really raze (`raze_rate`)
        if let Some(d) = self.world.own.get(&u).filter(|o| o.done).and_then(|o| self.def(o.def)).filter(|d| !d.mobile) {
            if self.world.enemies.get(&attacker).and_then(|e| self.def(e.def)).is_some_and(|k| k.mobile && !k.flies) {
                self.army.razed += d.value(self.defs.e_per_m);
            }
        }
        // a fighter's time in the field ends: its seconds stay in the record its kills are read against (`fought_record`)
        if let Some(o) = self.world.own.get(&u).filter(|o| o.done) {
            if let Some(d) = self.def(o.def).filter(|d| army::fights(d)) {
                let v = d.value(self.defs.e_per_m) * (g.frame - o.born).max(0) as f32 / FPS;
                self.army.fought_dead += v;
            }
        }
        self.engaged.remove(&u);
        self.leave_claim.remove(&u);
        self.walk_best.remove(&u);
        // a finished unit of ours killed by one of theirs: its kind's metal lost (`team::traded`)
        // a building (or the commander, a stop of a raider's tour too) razed by a raider whose tour was told
        if let Some(d) = self.world.own.get(&u).and_then(|o| self.def(o.def)).filter(|d| !d.mobile || d.commander) {
            let v = d.value(self.defs.e_per_m);
            self.army.razes.razed(attacker, v);
            self.raiders_hit.razed(attacker);
        }
        // (whoever killed it: a shell from past our sight has no name, and the kinds that die to those were never booked)
        let by = self.world.enemies.get(&attacker).map_or(-1, |e| e.def);
        if let Some(o) = self.world.own.get(&u).filter(|o| o.done) {
            if let Some(d) = self.def(o.def).filter(|d| army::fights(d)) {
                team::traded(self.ally, d.id, by, 0.0, d.value(self.defs.e_per_m));
            }
        }
        self.eye_dead(g, u);
        self.scout_fell(g, u);
        let lost = self.world.own.get(&u).and_then(|o| self.def(o.def)).map(|d| d.name.clone());
        // one of ours killed by ours (a stray shell, a blast): told with the shooter's kind and all it has cost so far
        // (`World::own_fire`; owner, 2026-12-19: "you tend to wreck your own army with a tremor")
        let own_shot = (attacker != u)
            .then(|| self.world.own.get(&attacker).map(|a| (a.def, a.pos)))
            .flatten()
            .zip(self.world.own.get(&u).map(|o| o.pos));
        let fell = self.world.deaths.len();
        let jam = self.world.own_destroyed(g, &self.defs, u, attacker);
        // a building of ours is gone: a raid's loss where the world counts it among our deaths, else only its time ends
        // one more for their aircraft, told to all of us
        if let Some(x) = self.world.deaths.get(fell).filter(|x| self.def(x.3).is_some_and(|k| k.flies)) {
            team::air_fell(g.ally, self.def(x.0).map_or(0.0, |d| d.value(self.defs.e_per_m)));
        }
        let taken = self.world.deaths.get(fell).and_then(|x| self.def(x.0).filter(|d| !d.mobile).map(|d| d.value(self.defs.e_per_m) * x.5.min(1.0)));
        self.raids.front_fell(taken.unwrap_or(0.0));
        if self.raids.gone(u, g.frame, self.world.deaths.len() > fell) || taken.is_some() {
            team::raids_are(g.ally, g.team, self.raids.sums());
        }
        if let Some(j) = jam {
            // the feedback of `hid_worth`: what a jammer of theirs hid, and what killing it is now worth
            if let Some((e, d)) = self.world.enemies.get(&j).and_then(|e| self.def(e.def).map(|d| (e, d))) {
                g.log(&format!(
                    "[ANV-JAM] f={} {}#{}@({:.0},{:.0}) hid {} killed by unseen #{attacker}: hid={:.0} known={} worth={:.0} again={:.0}",
                    g.frame,
                    d.name,
                    e.id,
                    e.pos.x,
                    e.pos.z,
                    lost.as_deref().unwrap_or("-"),
                    self.world.jam_hid.get(&j).map_or(0.0, |h| h.0),
                    self.world.jam_hid.get(&j).map_or(0, |h| h.1),
                    self.hid_worth(e, d, g.frame),
                    self.again_s(d, e.pos, self.h)
                ));
            }
        }
        if let Some(((k, from), at)) = own_shot {
            let (hit, killed) = self.world.own_fire.get(&k).copied().unwrap_or_default();
            g.log(&format!(
                "[ANV-OWNFIRE] f={} {} #{attacker}@({:.0},{:.0}) killed our {} #{u}@({:.0},{:.0}): its kind's hits on ours={hit:.0} killed={killed:.0}",
                g.frame,
                self.def(k).map_or("-", |d| d.name.as_str()),
                from.x,
                from.z,
                lost.as_deref().unwrap_or("-"),
                at.x,
                at.z
            ));
        }
        self.army.leave(u);
        *self.force_cache.borrow_mut() = None;
        self.claims.retain(|c| c.2 != u);
        self.clearing.remove(&u);
        self.fac_order.remove(&u);
        self.fac_next.remove(&u);
        if gather {
            self.army.goals_mut().for_each(|p| {
                p.raid.remove(&u);
            });
            self.due.push(Due::Gather);
        }
    }

    /// A foe in sight within our commander's D-gun reach of `at`: the fight the shot is part of goes on
    fn dgun_foe_near(&self, at: Vec3) -> bool {
        let Some(w) = self.def(self.our_com).and_then(|d| d.dgun.as_ref()) else { return false };
        self.world.enemies.values().any(|e| e.los && e.pos.d2(&at) <= w.range && self.def(e.def).is_some_and(|d| crate::defs::hits_where(w, d)))
    }

    /// Our commander's D-gun, fired as a player fires it: at the enemy whose blast kills the most value, our own units
    /// caught in it taken off, when that beats the energy the shot costs (in metal, at the converter's rate). It was
    /// never fired (rs124: BARb's commander D-gunned 20 of our Pawns 9:48-10:26; ours fired nothing all game).
    fn dgun(&mut self, g: &mut Game) {
        let f = g.frame;
        let Some(com) = self
            .world
            .own
            .values()
            .find(|o| o.def == self.our_com && o.done)
        else {
            return;
        };
        let Some(w) = self.def(com.def).and_then(|d| d.dgun.clone()) else {
            return;
        };
        // the fight the shot began is over when no foe in sight is left in its reach: the commander is free for the plan
        // again (held through the reload, see the idle handler), and the economy's round picks for it at the next pass.
        // Freed here by hand, it asked for a pass and told no one why: no round ran for it, and it stood with nothing to
        // do until a later fight's end freed it (v1a179 f=11940-13950, 14490-16140, 18240-20235, the store full and no
        // plant standing)
        if com.by == "dgun" && g.unit_order_count(com.id) == 0 && !self.dgun_foe_near(com.pos) {
            let cid = com.id;
            self.give_back(cid, f);
            self.event_news[NEWS_ECON] = crate::cause::now();
            self.dirty = true;
            g.log(&format!("[ANV-DGUN] f={f} over #{cid}"));
            return;
        }
        // an order not carried out yet is weighed again at each look, from where both stand now: the shot is priced for its
        // line, and the line turns while the commander steps and aims. Priced once, a shot at a Pawn (`f=7260 v=40 gain=49
        // ours=-0`) left 48 frames later, when the Pawn had run behind our only lab, and killed the lab, a Lasher and a
        // Solar (v1a170 f=7308, no lab for the rest of the game). In the games to v1a170, 123 of ours died within 4 s of
        // such an order, eight of them labs
        let waiting = (com.by == "dgun" && g.unit_order_count(com.id) > 0).then_some(self.dgun_on);
        if waiting.is_none() && ((f - self.dgun_at) as f32 / FPS < w.reload || g.current(g.res_e) < w.cost_e) {
            return;
        }
        // the part of each unit's value one shot takes: its health or less, over its health
        // (nothing of what flies over it: `hits_where`)
        let hits = |def: i32| self.def(def).is_some_and(|d| crate::defs::hits_where(&w, d));
        let took = |def: i32, hp: f32| -> f32 {
            self.def(def).filter(|_| hits(def)).map_or(0.0, |d| {
                let hp = if hp > 0.0 { hp } else { d.health };
                let hit = w.damages.get(d.armor).copied().unwrap_or(0.0);
                (hit / hp.max(f32::EPSILON)).min(1.0) * d.value(self.defs.e_per_m)
            })
        };
        let cost = w.cost_e / self.defs.e_per_m.max(f32::EPSILON);
        // What the shot adds at its target is only the health the commander's other weapons would not take before the
        // D-gun is ready again: they fire at it meanwhile. Counted whole, a Grunt the laser was finishing was shot at
        // twice for `v=49 gain=57` (#2800 at f=26745 and f=26775), and the commander's D-Gun orders came to 13 in a minute,
        // the `churn` stop at 15:02 (sim ji3)
        let com_def = com.def;
        // its other weapons' damage a second on a kind. Its underwater laser fires only while it is under water
        // (`underwater_gun`): counted on land, a Blitz read 387.5 a second and not 187.5 (v1a88 f=13380), half the time it
        // fires on the commander
        let laser_dps = |def: i32| -> f32 {
            let (Some(cd), Some(d)) = (self.def(com_def), self.def(def)) else { return 0.0 };
            cd.weapons
                .iter()
                .filter(|x| !x.shield && !x.manual && !crate::defs::underwater_gun(cd, x, d))
                .map(|x| x.damages.get(d.armor).copied().unwrap_or(0.0) * x.salvo / x.reload.max(1.0 / FPS))
                .sum()
        };
        let laser = |def: i32, hp: f32| -> f32 {
            let Some(d) = self.def(def) else { return 0.0 };
            let hp = if hp > 0.0 { hp } else { d.health };
            (laser_dps(def) * w.reload / hp.max(f32::EPSILON)).min(1.0) * d.value(self.defs.e_per_m)
        };
        let mut best: Option<(f32, i32, f32, f32, f32)> = None;
        // the shot does not stop at its target: it runs on along the ground to the weapon's reach and hits everything
        // within its blast of that line (rs135 7:12: `[ANV-DGUN] at corgator ... ours=-0` from (2305,1409), and four
        // Energy Converters, two Solars and a Radar Tower of ours east of it died in the same second), so what it takes
        // is counted along the whole path, theirs and ours
        let r = w.aoe.max(f32::EPSILON);
        // the blast reaches a unit at its surface: its body's radius farther than its centre (rs173 2:23: `[ANV-DGUN] at
        // corak#18385 ... ours=-0`, and Construction Bot #11460, 34 from the Grunt, died to the shot; `ours` read -0 on all
        // ten D-Gun shots of that game)
        // A building's body is its footprint (def squares of 8 elmos, to its corner), not its model's radius: a Bot Lab
        // 87 off the commander died to the shot at a Gator (rs187 f=4309, the only lab, `ours=-0`)
        let body = |def: i32| {
            self.def(def).map_or(0.0, |d| {
                if d.mobile {
                    d.radius
                } else {
                    d.radius
                        .max((d.xsize as f32).hypot(d.zsize as f32) * 8.0 / 2.0)
                }
            })
        };
        // and the shot leaves from the commander's own body: what touches the blast around it is caught too, whichever way
        // it aims (rs187 f=4308: the commander beside the Bot Lab it assisted fired east at a Gator, and the lab north of it
        // took 4954 from the shot)
        let muzzle = self.def(com.def).map_or(0.0, |d| d.radius);
        let path = |q: Vec3, to: Vec3| -> f32 { ShotLine { from: com.pos, to, range: w.range }.off(q).0 };
        // where the commander is by the next look: a shot not ordered yet is taken from where it stands
        let com_next = if waiting.is_some() { moved_on(com.pos, com.vel, SLOW as f32) } else { com.pos };
        // and ours walk on while it flies: each is where its velocity has it when the shot passes its point of the line
        // (engine velocity in elmos a frame), and it is caught if either place lies in the blast (rs140 f=32190:
        // `at corgator#1926 ... ours=-0`, and Construction Bot #167 died to our commander 19 frames later at (2447,1584))
        // Asked only with a target in reach, and only of ours the shot can catch: the line runs at most its range from the
        // commander, and in the shot's flight (range over its speed) a unit walks at most its speed times that. Read of
        // every unit we had at every reloaded look, the velocities grew with the base (rs275 replayed: `Unit_getVel` 15.7k
        // a game minute at 12:00, 24.5k at 23:00)
        if waiting.is_none() && !self.dgun_foe_near(com.pos) {
            return;
        }
        // ...and what the shot saves of the commander (`dgun_saves`): every foe seen now that reaches it fires on it until
        // its other weapons have killed it. Weighed at the metal of the kill alone, the commander at hp 50 under four Thugs
        // kept building (`[ANV-KEEP] u=1000 job v=2481 kept against dgun v=212`) and died 0.6 s later, the game lost at
        // 10:47 (sim shot26 f=19380-19427, `t_die=0.1 wins=false`)
        let com_d = self.def(com.def);
        // everything in the shot's price is bare metal, the game its death ends too: at the jobs' prices, which jump, the
        // game read 17,811 at p_m=1.00 and 474,805 a second later at 41.91 against the same extractor of ours at its bare
        // metal (v1a88 f=13380, f=13410, `gain=40740 ours=209`)
        let eco = self.eco(g);
        let face = econ::Eco { p_m: 1.0, p_e: 1.0 / self.defs.e_per_m.max(f32::EPSILON), ..eco.clone() };
        let com_v = com_d.map_or(0.0, |d| d.value(self.defs.e_per_m));
        let game = com_d.map_or(0.0, |cd| self.at_stake(g, &face, cd));
        let com_hp = com.hp.max(f32::EPSILON);
        let on_com: Vec<(i32, ComFoe)> = self
            .world
            .enemies
            .values()
            .filter(|q| q.los || q.radar)
            .filter_map(|q| {
                let (cd, d) = (com_d?, self.def(q.def)?);
                if q.pos.d2(&com.pos) > self.world.reach(q.id, d) + cd.radius {
                    return None;
                }
                let hp = if q.hp > 0.0 { q.hp } else { d.health };
                Some((q.id, ComFoe {
                    secs: hp / laser_dps(q.def).max(f32::EPSILON),
                    dps: self.defs.dps(d, cd),
                    shot: (w.damages.get(d.armor).copied().unwrap_or(0.0) / hp.max(f32::EPSILON)).min(1.0),
                    hit: false,
                }))
            })
            .collect();
        // the shots the store pays for after this one, with what comes in while the commander lives under their fire (v1a88
        // f=31350: 1,466 energy held, under twelve foes)
        let life = com_hp / on_com.iter().map(|q| q.1.dps).sum::<f32>().max(f32::EPSILON);
        let more = ((g.current(g.res_e) + self.defs.e_ours * life.min(self.h)) / w.cost_e.max(f32::EPSILON) - 1.0).max(0.0) as usize;
        // along: a shot's flight, through the air
        let flight = w.range / w.speed.max(f32::EPSILON);
        // each of ours the shot can catch, weighed at what it is worth standing (`dgun_worth`)
        let mine: Vec<(Vec3, Vec3, i32, f32, bool)> = self
            .world
            .own
            .values()
            .filter(|q| q.id != com.id)
            .filter(|q| {
                let walk = self.def(q.def).map_or(0.0, |d| d.speed * flight);
                q.pos.d2(&com.pos) <= w.range + r + body(q.def) + muzzle + walk + com_next.d2(&com.pos)
            })
            // a building's velocity is none, told by its def; asked of the buildings in reach too, the velocity at update
            // was 597 of 804 questions a game minute the answer it had (gate03 replayed, 18:00, `Unit_getVel@update`)
            .map(|q| {
                let moves = self.def(q.def).is_some_and(|d| d.mobile);
                (q.pos, if moves { q.vel } else { Vec3::default() }, q.def, q.hp, q.done)
            })
            .collect();
        // our finished labs, for what one of them on the line would still make (`lab_brings`)
        let labs: Vec<(i32, Vec3)> = self
            .world
            .own
            .values()
            .filter(|q| q.done && self.def(q.def).is_some_and(|d| d.factory))
            .map(|q| (q.def, q.pos))
            .collect();
        for e in self
            .world
            .enemies
            .values()
            .filter(|e| e.los && hits(e.def) && waiting.is_none_or(|id| id == e.id))
        {
            // the shot leaves between this look and the next: its line now and its line then, both in reach
            let Some(lines) = shot_lines((com.pos, com_next), (e.pos, moved_on(e.pos, e.vel, SLOW as f32)), w.range) else { continue };
            let kills: f32 = self
                .world
                .enemies
                .values()
                .filter(|q| q.los && path(q.pos, e.pos) <= r + body(q.def))
                .map(|q| took(q.def, q.hp))
                .sum::<f32>()
                - laser(e.def, e.hp).min(took(e.def, e.hp));
            // the foes on the commander, those this line takes marked: only what is in sight is aimed at or counted as hit
            let foes: Vec<ComFoe> = on_com
                .iter()
                .map(|(id, q)| ComFoe {
                    hit: self.world.enemies.get(id).is_some_and(|x| x.los && hits(x.def) && path(x.pos, e.pos) <= r + body(x.def)),
                    ..*q
                })
                .collect();
            let saves = dgun_saves(&foes, com_hp, com_v, game, more, w.reload);
            let caught: Vec<(f32, f32, f32)> = mine
                .iter()
                .filter(|(p, v, def, _, _)| lines.iter().any(|l| l.takes(*p, *v, r + body(*def), muzzle, w.speed)))
                .filter_map(|&(p, _, def, hp, done)| {
                    let d = self.def(def)?;
                    let price = d.value(self.defs.e_per_m);
                    // an extractor brings its metal, a lab what our income becomes in it. At its cost alone our only
                    // Vehicle Plant was shot for one Grunt (`f=18075 at corak v=174 gain=800 ours=617`, v1a112) and no
                    // lab stood there for the 14 minutes left; so died a plant in v1a107 and one in v1a113
                    let brings = if d.factory && done {
                        lab_brings(&labs, (def, p), |ls| {
                            let ls: Vec<_> = ls.iter().map(|&(k, at)| (k, at, 0.0)).collect();
                            self.shared_output(g, &eco, &ls, eco.m_inc, eco.e_inc, 0.0, self.h)
                        }) / self.h.max(f32::EPSILON)
                    } else {
                        self.mex_yield(d, &p)
                    };
                    Some((took(def, hp) / price.max(f32::EPSILON), price, brings))
                })
                .collect();
            let gain = kills + saves;
            let (v, ours) = dgun_worth(gain, &caught, self.h, cost);
            if v > 0.0 && best.is_none_or(|b| v > b.0) {
                best = Some((v, e.id, gain, ours, saves));
            }
        }
        // the waiting shot is called off where it is no longer worth its price or its foe has left its reach: the walk after
        // it was never weighed. It is stopped by its own commander, and let go when the stop has landed (above)
        if let Some(id) = waiting {
            if best.is_none() {
                self.stop_unit(g, com.id, "dgun");
                self.dgun_at = i32::MIN / 2;
                g.log(&format!("[ANV-DGUN] f={f} off #{id} from=({:.0},{:.0})", com.pos.x, com.pos.z));
            }
            return;
        }
        if let Some((v, id, gain, ours, saves)) = best {
            // the shot replaces the commander's queue, for as long as it takes to fly and be ready again, when it is
            // weighed anew: a job of the economy waits that long and is not lost (`put_off`). Weighed against the whole
            // job, the commander walked past Incisor #3524 210 off, in reach of its D-gun with 1300 energy, on its way to a
            // Bot Lab 712 off (`job v=2005 kept against dgun v=1829`, five times), while its safety held to the job for a
            // kill in 2.5 s that counted the very shot refused; the Incisor lived (owner's game 2026-12-22, DSD, f=16095)
            let cid = com.id;
            let secs = flight + w.reload;
            // the other tasks are worth what they are at the jobs' prices, so the shot is set against them at those
            let taken = if com.by == "safe" {
                // (the commander's own fight or walk to safety goes on after the shot: it loses what the foes in reach do meanwhile)
                let fire: f32 = on_com.iter().map(|q| q.1.dps).sum();
                self.take_over(g, cid, "dgun", v * eco.p_m, fire_waits(!matches!(com.job, Job::Fight(_)), fire * secs / com_hp, com_v, game) * eco.p_m)
            } else {
                self.take_for(g, cid, "dgun", v * eco.p_m, secs)
            };
            if !taken {
                return;
            }
            if self.chain(g, cid, "dgun") {
                g.manual_fire(cid, id);
            }
            self.dgun_at = f;
            self.dgun_on = id;
            let name = self
                .world
                .enemies
                .get(&id)
                .and_then(|e| self.def(e.def))
                .map_or("?", |d| d.name.as_str());
            g.log(&format!("[ANV-DGUN] f={f} at {name}#{id} v={v:.0} gain={gain:.0} ours={ours:.0} cost={cost:.0} saves={saves:.0}"));
        }
    }

    /// A capture under way is an attack: the share taken since the last read, as the hit points it is worth, from the
    /// nearest seen enemy able to capture, so the rescue and the fights answer it as they answer fire. A player sees the
    /// capture bar on their own unit (rs194: the Cortex commander took our Tidal at f=8760-9060 and our Bot Lab at
    /// f=10050-10540 - no factory for 89 s, army 0 at 6-8 min - and no line of ours knew; our commander left the fight)
    fn captures(&mut self, g: &mut Game) {
        // a capture is build power at build distance: the bar is read only on a unit an enemy able to capture can reach
        // now - one known, or a blip of unknown kind taken as their likeliest capturer - from where it was seen, as far
        // as it can have walked since, and on one already being taken. Read on every unit, 99.9% of the answers were the
        // same nought (rs266 replayed, 30:00: `Unit_getCaptureProgress` 27292 of 27324 a game minute)
        let f = g.frame;
        let capturers: Vec<&Def> = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| d.can_capture)
            .collect();
        let blind_reach = capturers.iter().map(|d| d.build_distance).fold(0.0, f32::max);
        let blind_speed = capturers.iter().map(|d| d.speed).fold(0.0, f32::max);
        // (where, its build reach, how far it may have gone since seen, in our sight or radar now). One capturing a unit of
        // ours stands within its build reach of it, inside that unit's sight when the unit sees farther: a capturer not
        // seen now is weighed only for the units that see less than its reach. Weighed for all with its walk since, a
        // blip of long ago reached the whole army and every unit was asked at every update (rs278 tape_0 15:00: 9,903 of
        // 9,912 `Unit_getCaptureProgress` a minute the answer of the time before)
        let reach: Vec<(Vec3, f32, f32, bool)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| {
                let r = match self.def(e.def) {
                    Some(d) if d.can_capture => d.build_distance,
                    None if !capturers.is_empty() => blind_reach,
                    _ => return None,
                };
                let now = e.los || e.radar;
                Some((e.pos, r, e.uncertainty(&self.defs, f, blind_speed), now))
            })
            .collect();
        let ids: Vec<i32> = self.world.own.keys().copied().collect();
        for id in ids {
            let Some(o) = self.world.own.get(&id) else {
                continue;
            };
            let (was, at, def) = (o.capture, o.pos, o.def);
            let half = self.def(def).map_or(0.0, econ::footprint_half);
            let los = self.def(def).map_or(0.0, |d| d.los);
            if was <= 0.0
                && !reach
                    .iter()
                    .any(|&(p, r, unc, now)| (now || los < r + half) && p.d2(&at) <= r + half + unc)
            {
                continue;
            }
            let p = g.unit_capture_progress(id);
            if let Some(o) = self.world.own.get_mut(&id) {
                o.capture = p;
            }
            if p <= was {
                continue;
            }
            let by = self
                .world
                .enemies
                .values()
                .filter(|e| e.los || e.radar)
                .filter(|e| self.def(e.def).is_some_and(|d| d.can_capture))
                .min_by(|a, b| a.pos.d2(&at).total_cmp(&b.pos.d2(&at)))
                .map_or(-1, |e| e.id);
            let hp = g.unit_max_health(id);
            let dmg = (p - was) * hp;
            let per_hp = self.def(def).map_or(0.0, |d| {
                d.value(self.defs.e_per_m) / d.health.max(f32::EPSILON)
            });
            g.log(&format!(
                "[ANV-CAPTURE] f={} #{id} at ({:.0},{:.0}) taken={p:.2} (+{:.2}) by #{by}",
                g.frame,
                at.x,
                at.z,
                p - was
            ));
            self.world.damaged(g, &self.defs, id, by, dmg * per_hp, dmg);
        }
    }

    /// `salvos` shots of `weapon` at the kind `vd` measured, `dmg` landed of them (`Defs::land`), logged when first measured and at each
    /// doubling: the share as it settles, and what the shot's flight and scatter told of it before any was measured (`told`, `defs::dodge`)
    fn shots_measured(&mut self, g: &Game, weapon: i32, vd: i32, dmg: f32, salvos: f32) {
        let Some((n, share, was)) = self.defs.land(weapon, vd, dmg, salvos) else { return };
        if was == 0.0 || (n.max(1.0) as u64).ilog2() != (was.max(1.0) as u64).ilog2() {
            let w = self.defs.weapon.get(&weapon).map_or("", |x| x.name.as_str());
            let v = self.def(vd).map_or("", |d| d.name.as_str());
            let told = self.defs.weapon.get(&weapon).zip(self.def(vd)).map_or(1.0, |(w, t)| crate::defs::dodge(w, t));
            g.log(&format!("[ANV-LAND] f={} {w} on {v} shots={n:.0} share={share:.2} told={told:.2} of {salvos:.1} shots {dmg:.0}", g.frame));
        }
    }

    /// Our fighters' shots since the last look, each at the target it is set on (`Stint`): a unit set on another ends its stint, and
    /// what it fired and landed there is measured. `seen`: the unit, its target and that one's kind, the frame of its last shot
    fn shots_fired(&mut self, g: &Game, seen: Vec<(i32, i32, i32, i32)>) {
        let mut done = Vec::new();
        for (u, e, def, shot) in seen {
            let guns: Vec<(i32, f32)> = match (self.world.own.get(&u).and_then(|o| self.def(o.def)), self.def(def)) {
                (Some(d), Some(ed)) => self.defs.can_hit(d, ed).map(|w| (w.id, w.reload * FPS)).collect(),
                _ => continue,
            };
            let s = self.stint.entry(u).or_insert_with(|| (e, crate::defs::Stint { def, shot, ..Default::default() }));
            if s.0 != e {
                done.push(std::mem::replace(s, (e, crate::defs::Stint { def, shot, ..Default::default() })).1);
            } else {
                s.1.look(shot, SLOW as f32, guns.into_iter());
            }
        }
        let own = &self.world.own;
        self.stint.retain(|u, s| own.contains_key(u) || { done.push(std::mem::take(&mut s.1)); false });
        for s in done {
            for (w, n) in s.fired.iter().filter(|x| x.1 > 0.0) {
                let dmg = s.dealt.iter().find(|x| x.0 == *w).map_or(0.0, |x| x.1);
                // a shot lands once here at most: what its blast does to those around is `splash`'s
                let whole = self.defs.weapon.get(w).zip(self.def(s.def)).map_or(0.0, |(w, t)| {
                    w.damages.get(t.armor).copied().unwrap_or(0.0) * w.salvo.max(1.0)
                });
                self.shots_measured(g, *w, s.def, dmg.min(whole * n), *n);
            }
        }
    }

    /// A hit landed, ours on them or theirs on us: added to its shot, and the shots whose reload has passed measured
    fn landed_hit(
        &mut self,
        g: &mut Game,
        victim: i32,
        victim_def: i32,
        attacker: i32,
        dmg: f32,
        weapon: i32,
    ) {
        let reload = |defs: &Defs, w: i32| {
            defs.weapon
                .get(&w)
                .map(|x| (x.reload * FPS).max(1.0) as i32)
        };
        let f = g.frame;
        // a run ends when its gun has missed a whole reload on it: no hit for two reloads since its last. Cut at one
        // reload from its first hit instead, a burst's later shells and the next salvo's fell in one shot's count, and
        // shares read over 1, as no gun lands: Blitz on Goliath 1.47, Rocko 1.32-1.80 (sim jg_0), Blitz on a Nano
        // Turret 1.32-1.94 (v1a76), and our fire on a fight forecast at 1.3-2x what landed: Pawns 116-200 a second
        // against the 90 they dealt there and the 71-79 they dealt in real games (sim jg, `replays_deep.db` ours-v1a*)
        let done: Vec<(i32, i32, i32)> = self
            .shots
            .iter()
            .filter(|(k, v)| reload(&self.defs, k.2).is_none_or(|r| f - v.2 >= 2 * r))
            .map(|(k, _)| *k)
            .collect();
        for k in done {
            if let Some((vd, first, last, sum)) = self.shots.remove(&k) {
                let salvos = reload(&self.defs, k.2).map_or(1.0, |r| ((last - first) as f32 / r as f32).round() + 1.0);
                self.shots_measured(g, k.2, vd, sum, salvos);
            }
        }
        if weapon < 0 || victim_def < 0 {
            return;
        }
        // a hit on a folded Solar is told at the half it did: measured at what it would do to it open. The kill time halves it
        // itself (`Def::kill_secs`); taken as told, the gun would read as missing half its shots on Solars and the half be
        // counted twice. A frame of ours is not closed by a hit
        let mut dmg = dmg;
        if let Some(s) = self.def(victim_def).and_then(|d| d.shut).filter(|_| self.world.own.get(&victim).is_none_or(|o| o.done)) {
            self.closed.retain(|_, (k, c)| f < c.bare(k));
            dmg = open_hit(&mut self.closed, victim, &s, f, dmg);
        }
        // a fighter of ours has its shots counted as it fires them (`shots_fired`): only what lands is told here, on whomever. Told
        // for its target alone, a Negotiator's missiles that came down on another read as misses: 0.02 landed where it was 0.23
        if let Some((_, s)) = self.stint.get_mut(&attacker) {
            crate::defs::add(&mut s.dealt, weapon, dmg);
            return;
        }
        let run = self.shots.entry((attacker, victim, weapon)).or_insert((victim_def, f, f, 0.0));
        run.2 = f;
        run.3 += dmg;
    }

    /// One of ours hit one of theirs: measured as a shot of ours
    /// A hit gives its shooter experience (`CUnit::DoDamage` -> `AddExperience`), and BAR grows some units' range
    /// with it (`rangexpscale`, `unit_xp_range_bonus.lua`: armmav up to x1.6): its reach is asked again then, of ours
    /// and of theirs in sight (a player reads a seen unit's range ring), and of no other unit
    /// The hit only names the unit: the next world read asks (`read_ranges`), once however many hits it landed since
    /// (asked in the hit's own handler, outside the one reader: sim wi8 f=53559, the reader stop at 29:45)
    fn range_grew(&mut self, attacker: i32) {
        let def = match (self.world.own.get(&attacker), self.world.enemies.get(&attacker)) {
            (Some(o), _) => o.def,
            (None, Some(e)) => e.def,
            _ => return,
        };
        if self.def(def).is_some_and(|d| d.range_grows) {
            self.range_ask.insert(attacker);
        }
    }

    /// The reach of each unit that landed a hit since the last world read and whose range grows with it (`range_grew`):
    /// asked of the engine, of ours and of theirs in sight at this read
    fn read_ranges(&mut self, g: &Game) {
        for u in std::mem::take(&mut self.range_ask) {
            self.read_range(g, u);
        }
    }

    /// One unit's reach now, kept where it changed (`World::range_now`)
    fn read_range(&mut self, g: &Game, attacker: i32) {
        let def = match (self.world.own.get(&attacker), self.world.enemies.get(&attacker)) {
            (Some(o), _) => o.def,
            (None, Some(e)) if e.los => e.def,
            _ => return,
        };
        let Some(d) = self.def(def).filter(|d| d.range_grows) else { return };
        let r = d.ground_mounts.iter().map(|&m| g.unit_weapon_range(attacker, m)).fold(0.0, f32::max);
        let line = format!("[ANV-REACH] f={} #{} {} reach={:.0} def={:.0}", g.frame, attacker, d.name, r, d.range_ground);
        if r > 0.0 && self.world.range_now.insert(attacker, r) != Some(r) {
            g.log(&line);
        }
    }

    /// An enemy `e` hit by our `attacker`: the damage kept for our kind's part of the kill (`landed`), the hit
    /// recorded (`landed_hit`), the shooter's reach checked (`range_grew`) and the enemy's flank turned toward it
    pub fn on_enemy_damaged(&mut self, g: &mut Game, e: i32, attacker: i32, dmg: f32, weapon: i32) {
        let vd = self.world.enemies.get(&e).map_or(-1, |x| x.def);
        // the damage the shooter's kind landed on it, booked as metal destroyed when it dies (`landed`)
        let dealt = self.def(vd).map(|v| dmg.min(v.health));
        if let (Some(k), Some(hp)) = (self.world.own.get(&attacker).map(|o| o.def), dealt) {
            let on = self.landed.entry(e).or_default();
            match on.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 += hp,
                None => on.push((k, hp)),
            }
        }
        // who hit it last, for the hunt that kills it (`Army::hunt_killed`)
        if self.world.own.contains_key(&attacker) {
            self.army.last_hit.insert(e, attacker);
        }
        self.landed_hit(g, e, vd, attacker, dmg, weapon);
        // an energy weapon of ours landing: it fires at its cost over its reload for as long as the fight holds it, the
        // draw the forecast takes on (`firing`, `eco_read`). A manual weapon (the D-gun) fires only when we order it
        if let Some(w) = self.defs.weapon.get(&weapon).filter(|w| w.cost_e > 0.0 && !w.manual && w.reload > 0.0) {
            if self.world.own.contains_key(&attacker) {
                let reload = (w.reload * FPS).ceil() as i32;
                self.firing.insert(attacker, (g.frame, w.cost_e / w.reload, reload));
            }
        }
        // a shooter gone, or one past a reload and an update with no hit landed, has stopped firing
        let f = g.frame;
        let own = &self.world.own;
        self.firing.retain(|u, x| own.contains_key(u) && f - x.0 <= x.2 + SLOW);
        self.range_grew(attacker);
        // its side swings toward our shooter, as the engine swings it (`World::flank_hit`)
        let fd = self.def(vd).map(|d| d.flank);
        let at = self.world.enemies.get(&e).map(|x| x.pos);
        let from = self.world.own.get(&attacker).map(|o| o.pos);
        if let (Some(fd), Some(at), Some(from)) = (fd, at, from) {
            self.world.flank_hit(e, &fd, at, from, g.frame);
        }
    }

    /// A unit of ours `u` hit by `attacker`: the hit recorded (`landed_hit`), a raider hitting a non-fighting unit on our
    /// side counted once (`hit_book`), the shooter's reach checked, and the damage as metal counted; the plans stand
    pub fn on_damaged(&mut self, g: &mut Game, u: i32, attacker: i32, dmg: f32, weapon: i32, dir: Option<Vec3>) {
        let vd = self.world.own.get(&u).map_or(-1, |o| o.def);
        // first of all who fired: one shown as a wall is the tower its shot names (`Defs::unmasked`), and everything below and
        // after reads its range and threat. In sight or not: what the game shows is the wall either way
        let shown = self.world.enemies.get(&attacker).map_or(-1, |e| e.def);
        if let Some(def) = self.defs.unmasked(shown, weapon) {
            if let Some(e) = self.world.enemies.get_mut(&attacker) {
                e.def = def;
                e.by_speed = false;
            }
            self.world.known.insert(attacker, def);
            // a wall read as a tower: armed news, and a new kind among theirs
            self.world.armed_gen += 1;
            self.world.enemy_gen += 1;
            let name = |d: i32| self.def(d).map_or("-", |d| d.name.as_str());
            g.log(&format!("[ANV-HEARD] f={} #{attacker} shown as {} is {} by its weapon", g.frame, name(shown), name(def)));
        }
        // a hit leaves the plans standing: each planned job is weighed at its turn against the fighters that can reach its
        // site (`follow_plan`). Let go at every hit on a building, every builder's plan went at once, wherever the hit
        // (rs275 replayed to 25:00: 298 of 330 plans let go for a loss or a hit, 17 jobs followed)
        self.landed_hit(g, u, vd, attacker, dmg, weapon);
        // a building hit by their ground units: who hits us and what they take, which calls fighters to a base (`home_calls`)
        let ev = self.defs.e_per_m;
        let took = self.world.own.get(&u).filter(|o| o.done).and_then(|o| self.def(o.def)).filter(|d| !d.mobile).map(|d| d.value(ev) * (dmg / d.health).min(1.0));
        let by = self.world.enemies.get(&attacker).and_then(|e| self.def(e.def)).filter(|k| k.mobile && !k.flies).map(|k| k.value(ev));
        if let (Some(took), Some(by)) = (took, by) {
            let theirs = &self.world.enemies;
            team::building_hit(g.ally, attacker, by, took, g.frame, |e| theirs.contains_key(&e));
        }
        // a nuke landed on ours: their launcher is known by it, seen or not (v1a66: the Apocalypse that hit at 33:07 was
        // never seen; `jobs::antinuke` weighs the Citadel against it)
        let theirs = !self.world.own.contains_key(&attacker);
        if theirs && self.defs.weapon.get(&weapon).is_some_and(|w| w.targetable != 0) && !self.nuked.contains_key(&weapon) {
            self.nuked.insert(weapon, g.frame);
            g.log(&format!("[ANV-NUKE] f={} weapon {weapon} landed on #{u}: a nuke of theirs known", g.frame));
        }
        // a raider of theirs hitting what does not fight back, on our side: counted once, until it dies (`hit_book`)
        if !self.raiders_hit.live.contains_key(&attacker) {
            let ours = self.world.own.get(&u).filter(|o| o.pos.d2(&self.home) < o.pos.d2(&self.enemy_home)).and_then(|o| {
                self.def(o.def).filter(|d| !d.commander && (!d.mobile || d.builder)).map(|d| (d.name.clone(), o.pos))
            });
            let theirs = self.world.enemies.get(&attacker).and_then(|e| self.def(e.def)).filter(|d| d.mobile && d.is_armed()).map(|d| (d.id, d.name.clone()));
            if let (Some((victim, at)), Some((rd, rn))) = (ours, theirs) {
                self.raiders_hit.hits(attacker, rd);
                self.raid_last = Some(rd);
                self.tower_gen += 1;
                self.raid_gen += 1;
                g.log(&format!(
                    "[ANV-HITB] f={} {rn} #{attacker} hit {victim} at ({:.0},{:.0}): raiders that hit ours={:.0} stopped={:.0} live={}",
                    g.frame, at.x, at.z, self.raiders_hit.came, self.raiders_hit.stopped, self.raiders_hit.live.len()
                ));
            }
        }
        // each building a raider comes for, counted once a raider: how often ours are visited (`raid_visits`)
        if self.raiders_hit.live.contains_key(&attacker)
            && self.world.own.get(&u).is_some_and(|o| {
                o.pos.d2(&self.home) < o.pos.d2(&self.enemy_home) && self.def(o.def).is_some_and(|d| !d.mobile && !d.is_armed())
            })
            && self.raid_visits.0.insert((attacker, u))
        {
            self.raid_visits.1 += 1.0;
        }
        self.range_grew(attacker);
        // the damage as metal: the victim's cost per hp of it
        let per_hp = self
            .world
            .own
            .get(&u)
            .and_then(|o| self.def(o.def))
            .map_or(0.0, |d| {
                d.value(self.defs.e_per_m) / d.health.max(f32::EPSILON)
            });
        self.world.damaged(g, &self.defs, u, attacker, dmg * per_hp, dmg);
        // a unit of ours hit is a repair to weigh (`repair_pick`), a fighter too (owner, 2026-12-26: "allow pulling back
        // units for repair"). Until then no army member was ever put in, and no builder of ours ever mended a fighter
        if self.world.own.contains_key(&u) {
            self.hurt.insert(u);
        }
        // unseen as World::damaged reads it: the engine names the attacker even out of our sight and radar (rs133: a
        // Guardian killed 15 Tidals 9:27-10:00 at 0% sight; a gate on `attacker < 0` heard none of it)
        // our own shots and blasts are not theirs (rs135: our Pawns' fire and our D-gun were 'heard', spectator note), nor
        // an ally's
        let unseen = self.world.shot_unseen(attacker);
        if unseen && weapon >= 0 {
            self.hear_shot(g, u, weapon, dir);
            // where it came from: along the shot's direction, as near as it can stand unseen (our unit's sight) and no
            // farther than its weapon reaches (World::Own::heard, the line `FrameDark` walks out to the reach)
            let (reach, reload) = self
                .defs
                .all
                .iter()
                .flat_map(|d| d.weapons.iter())
                .filter(|w| w.id == weapon)
                .fold((0.0f32, 0.0f32), |m, w| (m.0.max(w.range), m.1.max(w.reload)));
            let n = dir.map_or(0.0, |v| (v.x * v.x + v.z * v.z).sqrt());
            if let (Some(v), Some(o)) = (dir.filter(|_| reach > 0.0 && n > 0.0), self.world.own.get(&u)) {
                let at = self.def(o.def).map_or(reach, |d| d.los.min(reach));
                let src = Vec3::new(o.pos.x + v.x / n * at, o.pos.y, o.pos.z + v.z / n * at);
                // the shooter itself, at its weapon's reach: a unit sent at a target stops as soon as the target is in
                // its weapon's range (engine: `CMobileCAI` moves until in range), so it fires from its reach; our sight
                // is only the nearest it can stand unseen. Placed at our sight, three Tremors shelling from (5513,1341)
                // were read at (4398,1420), 1,100 short; the army, twice their metal (16,041 against 7,664), stood on
                // `defend (3888,1840)` from 18:00 and lost 89,251 metal to 16,945, the Tremors never killed (sim
                // seed_od30_2 f=32010-36000)
                let fires_from = Vec3::new(o.pos.x + v.x / n * reach, o.pos.y, o.pos.z + v.z / n * reach);
                let f = g.frame;
                if let Some(o) = self.world.own.get_mut(&u) {
                    o.heard.push((f, src, reach, dmg, fires_from, (reload * FPS).ceil() as i32));
                }
                // and a unit of theirs we know by its id is placed there, as a player placed it from the alert that our
                // building is under fire: its last place is where it shoots from now. Kept where it was last seen, the
                // Incisor #1344 killed an Extractor, a Solar and two more Extractors at (664,4008)-(592,4528) from f=9124
                // to f=9937 in the dark, its radar killed first, while its two hunters stood on a guard far off at the
                // meeting forecast from its old place (sim hc2)
                let moves = self.world.enemies.get(&attacker).and_then(|e| self.def(e.def)).is_some_and(|d| d.mobile);
                if let Some(e) = self.world.enemies.get_mut(&attacker).filter(|_| moves) {
                    e.pos = fires_from;
                    e.at = fires_from;
                    e.vel = Vec3::new(0.0, 0.0, 0.0);
                    e.seen = f;
                    e.read = f;
                }
                // - and one never seen, known now by its id and its weapon: the costliest mobile unit that carries that
                // weapon, where it fires from. A player hearing shells from the dark knows the gun and where to go for
                // it; left out of the enemies, the three Tremors that shelled our base from 18:05 to the end were never a
                // target, their hits read only where they struck, and the army held the struck ground under their fire
                // (sim seed_od30_2 f=32010-57724: 89,251 metal lost to 16,945, the commander dead at 32:04)
                if attacker >= 0 && !self.world.enemies.contains_key(&attacker) {
                    let carrier = self
                        .defs
                        .all
                        .iter()
                        .filter(|d| d.mobile && d.weapons.iter().any(|w| w.id == weapon))
                        .max_by(|a, b| a.value(self.defs.e_per_m).total_cmp(&b.value(self.defs.e_per_m)))
                        .map(|d| (d.id, d.health));
                    if let Some((def, hp)) = carrier {
                        let pos = Vec3::new(fires_from.x, g.elevation(fires_from.x, fires_from.z), fires_from.z);
                        self.world.enemy_gen += 1;
                        self.world.armed_gen += 1;
                        self.world.enemies.insert(
                            attacker,
                            crate::world::Enemy {
                                id: attacker,
                                def,
                                pos,
                                vel: Vec3::default(),
                                seen: f,
                                los: false,
                                radar: false,
                                building: false,
                                hp,
                                hp_at: f,
                                top: 0.0,
                                by_speed: false,
                                team: -1,
                                read: f,
                                at: pos,
                                since: f,
                                course: None,
                            },
                        );
                        g.log(&format!(
                            "[ANV-HEARD] f={f} #{attacker} {} placed at ({:.0},{:.0}) from a hit on #{u}, reach={reach:.0}",
                            self.def(def).map_or("?", |d| d.name.as_str()), pos.x, pos.z
                        ));
                    }
                }
            }
        }
        // a tower that hits us from farther than its def's range reaches that far (rs136: a Guard on the heights at
        // (1232,1344) killed 13 Tidal frames at (1560,1032), 452 away, while every pick read `tw=0`)
        if let (Some(e), Some(o)) = (self.world.enemies.get(&attacker), self.world.own.get(&u)) {
            let d = e.pos.d2(&o.pos);
            let was = self.world.hit_reach.get(&attacker).copied().unwrap_or(0.0);
            if d > was && self.def(e.def).is_some_and(|t| !t.mobile && d > t.range_ground) {
                g.log(&format!(
                    "[ANV-HEARD] f={} tower #{attacker} {} at ({:.0},{:.0}) hit #{u} at ({:.0},{:.0}), {d:.0} away (range {:.0}) los={} radar={}",
                    g.frame, self.def(e.def).map_or("-", |t| t.name.as_str()), e.pos.x, e.pos.z, o.pos.x, o.pos.z,
                    self.def(e.def).map_or(0.0, |t| t.range_ground), e.los as u8, e.radar as u8
                ));
            }
            let r = self.world.hit_reach.entry(attacker).or_insert(0.0);
            *r = r.max(d);
        }
        // a blip that hits us is known by its weapon, as a player reads the shot: the costliest def that carries it (a
        // blip has no def; rs133: Guard corllt#18039, on radar all along and never in sight, killed 91 Tidal frames at the
        // pond 4:32-10:00 while every pick read the site as free of towers)
        // - and a blip read by its speed is read again by its weapon when the def guessed can't fire it: the speed fits many
        // defs, the weapon few. Read by speed, their commander was a Leveler all game while its laser hit us (rs270 f=7830
        // `#4732 read as corlevlr by its speed 37`, then `[ANV-LAND] f=10141 corcom_corcomlaser`; rs271 the same at f=10185
        // and f=10686) - and it killed the Bot Lab in rs269, rs270 and rs271 at a Leveler's health in every risk read
        let carries = |defs: &crate::defs::Defs, d: i32| {
            defs.get(d)
                .is_some_and(|d| d.weapons.iter().any(|w| w.id == weapon))
        };
        if let Some(e) = self.world.enemies.get(&attacker).filter(|e| {
            e.radar && !e.los && (e.def < 0 || e.by_speed && !carries(&self.defs, e.def))
        }) {
            let id = e.id;
            let guess = self
                .defs
                .all
                .iter()
                .filter(|d| d.weapons.iter().any(|w| w.id == weapon))
                .max_by(|a, b| {
                    a.value(self.defs.e_per_m)
                        .total_cmp(&b.value(self.defs.e_per_m))
                })
                .map(|d| (d.id, d.health, d.name.clone()));
            if let Some((def, hp, name)) = guess {
                if let Some(e) = self.world.enemies.get_mut(&id) {
                    // read as an armed building, or no longer as one: armed news (`crate::world::armed_static`)
                    if e.def != def && (crate::world::armed_static(&self.defs, e.def) || crate::world::armed_static(&self.defs, def)) {
                        self.world.armed_gen += 1;
                    }
                    e.def = def;
                    e.hp = hp;
                    e.hp_at = g.frame;
                    // (its weapon now names it: no later speed reading replaces that)
                    e.by_speed = false;
                    g.log(&format!(
                        "[ANV-HEARD] f={} blip #{id} at ({:.0},{:.0}) read as {name} by its weapon",
                        g.frame, e.pos.x, e.pos.z
                    ));
                }
            }
        }
    }

    /// How our army fights, one slow update at a time, for the per-minute check (CHECKLIST.md: units with an enemy in
    /// reach not firing were 20-35% of contacts in the C++ core's `[ANV-IDLE]`; the Rust core logged `microContact=0` and
    /// the four others as fixed zeros, so check_game's micro checks never ran)
    /// Adds the time since `t` to the part `name` of the `[ANV-TIME] jobs` line and starts `t` again (rs259: the army took
    /// 189 of 213 s a minute at 52:00 and the line could not say on what)
    pub(crate) fn time_part(&self, name: &'static str, t: &mut std::time::Instant) {
        crate::cause::check(name);
        let now = std::time::Instant::now();
        let mut m = self.job_ms.borrow_mut();
        let e = m.entry(name).or_insert((0.0, 0));
        e.0 += (now - *t).as_secs_f64() * 1000.0;
        e.1 += 1;
        *t = now;
    }

    /// Where our builders' and labs' time goes, update by update, summed for the minute (`[ANV-CHECK] busyB= busyF=`).
    /// The minute's snapshot of idle builders read 0-2 while the owner watched them stand periodically from the start
    /// (owner, 2026-12-06: "the ai goes idle periodically since the very start but it gets especially bad later on"),
    /// and the copy of sim self93 sat with 23 of 23 idle for 16 minutes. Read from what we know (the job we gave, where
    /// the builder stands, our frames, the order count the engine's events keep): no new engine question
    fn count_busy(&mut self, g: &Game) {
        let dt = SLOW as f32 / FPS;
        let (mut busy, mut labs, mut nanos) = ([0f32; 6], [0f32; 2], [0f32; 2]);
        for o in self.world.own.values().filter(|o| o.done) {
            let Some(d) = self.def(o.def) else { continue };
            if d.factory {
                labs[usize::from(g.unit_order_count(o.id) == 0)] += dt;
                continue;
            }
            if !d.builder || d.build_speed <= 0.0 {
                continue;
            }
            // a construction turret holds the guard `on_finished` gave it, no job of ours: busy while what it guards builds
            if !d.mobile {
                let busy_lab = g.unit_orders(o.id).first().is_some_and(|(c, p)| {
                    *c == crate::game::CMD_GUARD
                        && p.first().is_some_and(|&t| g.unit_order_count(t as i32) > 0)
                });
                nanos[usize::from(!busy_lab)] += dt;
                continue;
            }
            // in reach within one update's walk: a builder stops at the edge of its reach, where the engine and the sim world
            // call it there within a step (play.rs `walk`), and the site we ordered is the frame's centre only to its
            // snapping. Without the slack, self101's builders on their frames at 144-158 counted as walking for 60-128 s
            let reach = |at: Vec3, r: f32| o.pos.d2(&at) <= d.build_distance + r + d.speed * dt;
            let k = match o.job {
                Job::None if g.unit_order_count(o.id) == 0 => 4,
                Job::None => 5,
                Job::Build { def, pos } => {
                    if reach(pos, self.def(def).map_or(0.0, |q| q.radius)) { 0 } else { 1 }
                }
                Job::Assist(t) => match self.world.own.get(&t) {
                    Some(q)
                        if !q.done
                            || self.def(q.def).is_some_and(|qd| qd.factory) && g.unit_order_count(t) > 0 =>
                    {
                        if reach(q.pos, self.def(q.def).map_or(0.0, |qd| qd.radius)) { 0 } else { 1 }
                    }
                    _ => 2,
                },
                Job::Reclaim(_) => 0,
                _ => 3,
            };
            busy[k] += dt;
        }
        for (a, b) in self.ctr.busy.iter_mut().zip(busy) {
            *a += b;
        }
        for (a, b) in self.ctr.labs.iter_mut().zip(labs) {
            *a += b;
        }
        for (a, b) in self.ctr.nanos.iter_mut().zip(nanos) {
            *a += b;
        }
    }

    /// The world read's part of the fight, for `micro` to decide from in the decision round: each fighter's last shot
    /// (kept by `Game`, read of one that could have fired since), and what each resurrector of theirs raises a second
    fn fight_read(&self, g: &mut Game) -> FightRead {
        // a resurrector raises the dead into their army, ours too: it takes the value it raises a second at the best wreck
        // it reaches by the next look, its resurrect speed over that unit's build time (vs108: 19 Graverobbers raised 44
        // of our units, 17 Pawns and 11 Hammers among them, and those killed 97 of ours; with no gun its threat was 0 and
        // every armed foe in reach was shot first, 15 of the 19 died after 12:00). Asked once a look for each one in sight
        // that a member can hit: it walks, and the wrecks in its reach with it
        let reach_dt = SLOW as f32 / FPS;
        let raisers: Vec<(i32, Vec3, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los)
            .filter_map(|e| {
                let ed = self.def(e.def).filter(|d| d.can_resurrect)?;
                // the engine raises at `resurrectSpeed / buildTime` a second (Recoil `CBuilder`), its speed defaulting to
                // the build speed, and a unit that can resurrect has one above 0 (`UnitDef.cpp`): 0 is a tape from before
                // the question was asked, answered as the engine's default
                let speed = if ed.rez_speed > 0.0 { ed.rez_speed } else { ed.build_speed };
                self.army
                    .members
                    .iter()
                    .filter_map(|m| self.world.own.get(m))
                    .filter_map(|m| self.def(m.def).map(|md| (m, md)))
                    .any(|(m, md)| e.pos.d2(&m.pos) <= self.defs.range_vs(md, ed) && self.defs.dps(md, ed) > 0.0)
                    .then_some((e.id, e.pos, ed.build_distance + ed.speed * reach_dt, speed))
            })
            .collect();
        let mut raise: BTreeMap<i32, f32> = BTreeMap::new();
        for (id, at, r, speed) in raisers {
            let best = g
                .features_in(at, r, |_| true)
                .into_iter()
                // its facts first, so what it raises into is kept with them (`Game::feature_rez_def`), read once
                .filter_map(|f| g.feature_facts(f).and_then(|_| self.def(g.feature_rez_def(f))))
                .map(|rd| speed * rd.value(self.defs.e_per_m) / rd.build_time.max(1.0))
                .fold(0.0f32, f32::max);
            if best > 0.0 {
                raise.insert(id, best);
            }
        }
        let dt = SLOW as f32 / FPS;
        let mut quiet = BTreeSet::new();
        for &u in &self.army.members {
            let Some(o) = self.world.own.get(&u) else { continue };
            let Some(d) = self.def(o.def) else { continue };
            // no enemy its guns can hurt that it or the enemy could close on within an update, now nor at its last look:
            // nothing came in reach between, so no shot was fired and the last one read holds. Read at every look, 13,532
            // of 13,562 reload questions a game minute were the answer had (rs275 replayed, 23:00)
            let still = !self.world.enemies.values().filter(|e| e.los || e.radar).any(|e| {
                self.def(e.def).is_some_and(|ed| {
                    self.defs.dps(d, ed) > 0.0
                        && e.pos.d2(&o.pos) <= self.defs.range_vs(d, ed) + (d.speed + ed.speed) * dt
                })
            });
            if still {
                quiet.insert(u);
            }
            if !(still && self.quiet.contains(&u) && g.unit_shot_kept(u).is_some()) {
                g.unit_last_shot(u);
            }
        }
        // An unarmed worker of theirs on our side stands at the wrecks in its reach while it works them: each one raised
        // if it can raise (or reclaimed), its seconds there and what it gets, for the hunt to meet it there. Asked here,
        // in the world read, once a look for each one in sight on our side: asked from the hunt, outside the read, the
        // games stopped on `reader` (sim jk0-jk3). Taken to run home, 23 Necros raising at (2700,2100) were each left
        // `not met, runs home first` and raised 142 wrecks into their army (sim jj3 f=24817, lost at 24:55)
        let (home, enemy_home) = (self.home, self.enemy_home);
        let ev = self.defs.e_per_m;
        let workers: Vec<(i32, Vec3, &Def)> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los && e.pos.d2(&home) < e.pos.d2(&enemy_home))
            .filter_map(|e| {
                self.def(e.def)
                    .filter(|d| d.mobile && d.builder && !d.is_armed() && (d.can_resurrect || d.can_reclaim))
                    .map(|d| (e.id, e.pos, d))
            })
            .collect();
        let mut at_work: BTreeMap<i32, Vec<(f32, f32)>> = BTreeMap::new();
        for (id, at, wd) in workers {
            let rez = if wd.rez_speed > 0.0 { wd.rez_speed } else { wd.build_speed };
            let work: Vec<(f32, f32)> = g
                .features_in(at, wd.build_distance, |_| true)
                .into_iter()
                .filter_map(|wf| {
                    g.feature_facts(wf)?;
                    let raised = self
                        .def(g.feature_rez_def(wf))
                        .filter(|_| wd.can_resurrect && rez > 0.0)
                        .map(|ud| (ud.build_time / rez, ud.value(ev)));
                    raised.or_else(|| {
                        let ((m, e, t, left), _) = g.feature_held(wf)?;
                        (wd.can_reclaim && wd.reclaim_speed > 0.0).then(|| (t * left / wd.reclaim_speed, (m + e / ev) * left))
                    })
                })
                .collect();
            if !work.is_empty() {
                at_work.insert(id, work);
            }
        }
        FightRead { raise, quiet, at_work }
    }

    /// Each slow update, every army unit's target chosen by us: the enemy in reach whose threat to our army (damage a
    /// second, a resurrector's raised value a second) over the seconds to kill it is highest, fire already given counted;
    /// a target is sent only when the pick changes, and the unit's steps (strafing, out of reach) are set
    fn micro(&mut self, g: &mut Game, read: FightRead) {
        let FightRead { raise, quiet, .. } = read;
        let dt = SLOW as f32 / FPS;
        let mut steps: Vec<(i32, Vec3, String)> = Vec::new();
        // the steps that close on a foe the unit can't fire at from where it stands, and that foe: sent as an attack on it
        let mut strike: BTreeMap<i32, i32> = BTreeMap::new();
        // the units closing on each foe this look and the seconds each walks under its fire first (`ANV-STEP`): weighed as
        // one body after every unit is looked at (`close_worth`)
        let mut closing: BTreeMap<i32, Vec<(i32, f32, Vec3)>> = BTreeMap::new();
        let (mut ended, mut began, mut out, mut arrived) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut strafe: BTreeMap<i32, f32> = BTreeMap::new();
        let (mut backs, mut unback): (Vec<(i32, (i32, i32))>, Vec<i32>) = (Vec::new(), Vec::new());
        // the target each unit fires at is ours to choose, as a player's is (owner, 2026-12-04: "targeting should
        // absolutely not be automatic"). Square law: an enemy's worth killing first is the damage it deals our army each
        // second over the seconds it takes to kill (Lanchester: the fire it takes off us per second of ours spent). Its
        // threat: the value its guns take off the members within their reach a second (each one's damage a second on a
        // member times what that member is worth a hit point), once a look; in value, so that one taking it by other
        // means than guns weighs on the same scale
        let threat: BTreeMap<i32, f32> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar)
            .filter_map(|e| {
                let ed = self.def(e.def)?;
                let t: f32 = self
                    .army
                    .members
                    .iter()
                    .filter_map(|m| self.world.own.get(m))
                    .filter_map(|m| self.def(m.def).map(|md| (m, md)))
                    .filter(|(m, md)| e.pos.d2(&m.pos) <= self.defs.range_vs(ed, md))
                    .map(|(_, md)| self.defs.dps(ed, md) * md.value(self.defs.e_per_m) / md.health.max(1.0))
                    .sum();
                Some((e.id, t + raise.get(&e.id).copied().unwrap_or(0.0)))
            })
            .collect();
        // the fire already given to each enemy this look (damage a second), and its health, asked once a look of an enemy
        // some unit could hit (a player reads the bar of one in sight; out of sight, its def's)
        // the guns of theirs seen firing on ours within a look (`World::fired_on`), once a look: (id, place)
        let over_fire: Vec<(i32, Vec3)> = self
            .world
            .fired_on
            .iter()
            .filter(|&(_, &f)| g.frame - f <= SLOW)
            .filter_map(|(id, _)| self.world.enemies.get(id).filter(|e| e.los || e.radar))
            .map(|e| (e.id, e.pos))
            .collect();
        let mut given: BTreeMap<i32, f32> = BTreeMap::new();
        // who gives it: each unit's target and its fire on it, so one that also joins a fight is not counted twice
        let mut given_by: BTreeMap<i32, (i32, f32)> = BTreeMap::new();
        let mut hp_of: BTreeMap<i32, f32> = BTreeMap::new();
        // their walkers in sight by the clump of ground each stands in, and who walks behind each one aimed at (`walks_behind`): found
        // once a look for all our guns, among those of the clumps round it alone
        let mut walkers: crate::det::HashMap<(i32, i32, i32), Vec<(i32, Vec3)>> = Default::default();
        for e in self.world.enemies.values().filter(|e| e.los && self.def(e.def).is_some_and(|d| d.mobile && !d.flies)) {
            walkers.entry(clump(0, e.pos)).or_default().push((e.id, e.pos));
        }
        let mut next_of: BTreeMap<i32, Option<(i32, f32)>> = BTreeMap::new();
        let mut aims: Vec<(i32, i32, String)> = Vec::new();
        let mut seen: Vec<(i32, i32, i32, i32)> = Vec::new();
        // who changes between holding its fire and firing at will
        let mut fire: Vec<(i32, bool)> = Vec::new();
        for &u in &self.army.members {
            // (the wing's bombers are flown by their run alone, `bomb_run`)
            if self.army.wing.contains(&u) || self.army.mend.contains_key(&u) {
                continue;
            }
            let Some(o) = self.world.own.get(&u) else {
                continue;
            };
            let Some(d) = self.def(o.def) else { continue };
            // in reach at the target's height, as the engine tests a shot (Weapon::reach_at): read flat, Hammers 100-190
            // below Thugs and Levelers counted in reach at 300 and stood idle there (rs248 13:00-18:00)
            // the nearest one inside the flat range but out of reach at its height: where the unit must step to fire
            let mut short: Option<(f32, Vec3, f32, f32, i32)> = None;
            // a step walked to its place with no shot from there: that target is out of this kind's aim
            // its last shot, as the read found it (`fight_read`)
            let last_shot = g.unit_shot_kept(u).unwrap_or(i32::MIN);
            let fired_now = last_shot > g.frame - SLOW;
            let mut learned = None;
            // the target of a step still under way: not ordered again while it walks. Ordered anew each update toward a
            // moving Thug, the place moved with it and the step never ended (rs253 minute 29: Mace #13002 stepped 19 times
            // at Thug #24652 in 10 s and never fired, and no [ANV-NOREACH] was logged)
            // - nor at another target: the nearest changed as Grunts moved on the ledge above, and each new step replaced the
            // one under way (rs257 19:10-19:17: three Maces, 15 steps in 210 frames over 4 Grunts at dy 175-188, no shot)
            let mut walking = None;
            // at the place it still has one reload to fire: reaching it ended the step at once, half a second after it
            // began (rs255: all 3 `[ANV-NOREACH]` 15 frames after their step, Mace #25053 sent 16 away at f=29850)
            let reload = d
                .weapons
                .iter()
                .filter(|w| !w.shield && !w.manual)
                .map(|w| (w.reload * FPS).ceil() as i32)
                .max()
                .unwrap_or(0);
            if let Some(&(eid, to, due, there)) = self.step_at.get(&u) {
                let after = self.army.chasing.get(&u) == Some(&eid);
                if fired_now || !self.world.enemies.contains_key(&eid) {
                    ended.push(u);
                } else if after && o.vel.len2() > 0.0 {
                    // its attack order still walks it after the foe, which may have moved on from where it was when the
                    // step was measured: no shot yet says nothing of its aim
                    walking = Some(eid);
                } else if !after && !there {
                    // the army gave it another order since: this step is over and taught nothing
                    ended.push(u);
                } else if !there && o.pos.d2(&to) <= d.speed * dt {
                    arrived.push((u, (eid, to, due.max(g.frame + reload), true)));
                    walking = Some(eid);
                } else if g.frame >= due
                    && !self.world.enemies.get(&eid).is_some_and(|e| self.def(e.def).is_some_and(|ed| e.pos.d2(&o.pos) <= self.defs.range_vs(d, ed)))
                {
                    // out of its reach when its time is over, it never got to a place to fire from: that says nothing of
                    // its aim. Taken as the verdict all the same, the whole kind was never sent at that foe again: 188 of
                    // 275 verdicts on four seeds were from out of reach, Hammers at Mammoths and Tzars (sims blip_0-3)
                    ended.push(u);
                } else if g.frame >= due {
                    learned = Some((o.def, eid));
                    ended.push(u);
                    g.log(&format!(
                        "[ANV-NOREACH] f={} u={u} {} at ({:.0},{:.0}) #{eid}: no shot from its step",
                        g.frame, d.name, o.pos.x, o.pos.z
                    ));
                } else {
                    walking = Some(eid);
                }
            }
            let aimless = |k: (i32, i32)| {
                self.out_of_aim.contains(&k) || learned == Some(k) || out.contains(&k)
            };
            // a shot within the slowest reload of its guns: between two shots a weapon reloads, and a Hammer (reload over a
            // second) read as idle two updates in three. Within one update alone, rs208 logged idleInRange 46-85 against
            // fired 20-38 a minute from 10:00 while the army fought
            let fired = last_shot > g.frame - SLOW.max(reload);
            // muzzle and target at their bodies' middles, a radius above the ground they stand on
            let ground = |x: f32, z: f32| g.elevation(x, z);
            let y0 = o.pos.y + d.radius;
            let clear_from =
                |e: &crate::world::Enemy, ed: &crate::defs::Def, x: f32, z: f32, y: f32| {
                    let y1 = e.pos.y + ed.radius;
                    self.defs.can_hit(d, ed).any(|w| {
                        w.path_clear(x, y, z, e.pos.x, y1, e.pos.z, &ground)
                            && ((x - e.pos.x).powi(2) + (z - e.pos.z).powi(2)).sqrt()
                                <= w.reach_at(y1 - y)
                    })
                };
            // the farthest distance from `e` on the line to this unit, from `from` in to `to`, its shot clears from
            let fires_from = |e: &crate::world::Enemy, ed: &crate::defs::Def, from: f32, to: f32| {
                let dist = e.pos.d2(&o.pos).max(f32::EPSILON);
                farthest_clear(from, to, |r| {
                    let (x, z) = (e.pos.x + (o.pos.x - e.pos.x) * r / dist, e.pos.z + (o.pos.z - e.pos.z) * r / dist);
                    clear_from(e, ed, x, z, g.elevation(x, z) + d.radius)
                })
            };
            // those its guns can hurt within their flat range, nearest first (a stable sort: equals keep the order they
            // were met in, so the step picked below is the one the single pass picked)
            let mut near: Vec<(f32, &crate::world::Enemy, &crate::defs::Def)> = self
                .world
                .enemies
                .values()
                .filter(|e| e.los || e.radar)
                .filter_map(|e| {
                    let ed = self.def(e.def)?;
                    let dist = e.pos.d2(&o.pos);
                    (dist <= self.defs.range_vs(d, ed) && self.defs.dps(d, ed) > 0.0)
                        .then_some((dist, e, ed))
                })
                .collect();
            // - a foe whose surroundings are ours is no target where the blast costs us more than it (`blast_costs`), and while
            //   one is in reach the gun holds its fire: standing idle, the engine picks the target itself
            let all = near.len();
            if d.weapons.iter().any(|w| w.aoe > 0.0 && !w.shield && !w.manual) {
                near.retain(|&(dist, e, ed)| {
                    let gain = self.defs.dps(d, ed) / self.world.enemy_hp(e, ed).max(1.0) * ed.value(self.defs.e_per_m);
                    let cost: f32 = self
                        .defs
                        .can_hit(d, ed)
                        .map(|w| {
                            let beside = self.world.own.values().filter(|x| x.id != u).filter_map(|x| {
                                self.def(x.def).map(|xd| (x.pos.d2(&e.pos), xd.radius, x.hp, xd.value(self.defs.e_per_m), xd.armor))
                            });
                            crate::defs::blast_costs(w, ed, dist, beside)
                        })
                        .sum();
                    cost <= gain
                });
            }
            if (near.len() < all) != self.fire_held.contains(&u) {
                fire.push((u, near.len() < all));
            }
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            // the candidates ranked by worth before any is traced, and the first clear one taken: one trace in the usual
            // case, as when one in reach was enough (rs266 39:00, f=68760: 74 ms of a 107 ms frame here, every target traced
            // from every unit). Worth: threat x this unit's damage a second on it (flank side included, `World::flank_k`)
            // over the health left after the fire already given to it lands for one of this unit's reloads; one that dies
            // before this unit's next shot would land is ranked last (the shot is spent). Among equals (what deals us
            // nothing: buildings, builders), its value killed a second; then the nearest. What misses one that walks comes down where
            // the next of its column walks (`lands_behind`), and that is worth what it does there: so the first of a column
            let reload_s = reload as f32 / FPS;
            let mut ranked: Vec<(f32, f32, f32, f32, &crate::world::Enemy, &crate::defs::Def)> = near
                .iter()
                .map(|&(dist, e, ed)| {
                    let hp = *hp_of.entry(e.id).or_insert_with(|| self.world.enemy_hp(e, ed));
                    let rate = self.defs.dps(d, ed) * self.world.flank_k(e.id, &ed.flank, e.pos, o.pos, g.frame);
                    let left = hp - given.get(&e.id).copied().unwrap_or(0.0) * reload_s;
                    let (w, v) = if left > 0.0 {
                        let k = rate / left;
                        let of = |id: i32, d: &crate::defs::Def, k: f32| (threat.get(&id).copied().unwrap_or(0.0) * k, d.value(self.defs.e_per_m) * k);
                        let (w, v) = of(e.id, ed, k);
                        let next = *next_of.entry(e.id).or_insert_with(|| {
                            let c = clump(0, e.pos);
                            let round = (-1..=1).flat_map(|x| (-1..=1).map(move |z| (c.0, c.1 + x, c.2 + z)));
                            walks_behind(e.id, e.pos, e.vel, round.filter_map(|k| walkers.get(&k)).flatten().copied())
                        });
                        let behind = next.and_then(|(n, gap)| {
                            let (ne, gun) = (self.world.enemies.get(&n)?, self.defs.can_hit(d, ed).next()?);
                            let nd = self.def(ne.def)?;
                            let missed = lands_behind(rate, self.defs.landed_share(gun, ed), gun, dist, e.vel.len2() * FPS, gap - nd.radius);
                            Some(of(n, nd, missed / self.world.enemy_hp(ne, nd).max(1.0)))
                        });
                        behind.map_or((w, v), |b| (w + b.0, v + b.1))
                    } else {
                        (0.0, 0.0)
                    };
                    (w, v, rate, left, e, ed)
                })
                .collect();
            // who shoots at us first; of those that don't, by our doctrine (`Def::doctrine`; one already falling to the others'
            // fire is last), then by worth. A stable sort: equals keep the nearest-first order of `near`
            let class = |r: &(f32, f32, f32, f32, &crate::world::Enemy, &crate::defs::Def)| if r.3 > 0.0 { r.5.doctrine() } else { u8::MAX };
            ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(class(a).cmp(&class(b))).then(b.1.total_cmp(&a.1)));
            // the target aimed under 10 s ago stays while it lives past the fire given to it and is clear: the fire
            // already given moves between looks, and the pick flipped with it (owner, 2026-12-11: "you are allowed to
            // redecide every 10 seconds max"; sim ch5 f=21450-21585, a Hammer #1777 set on Metal Extractors #2625,
            // #2499, a Light Laser Tower #2737 and #2499 again in 135 frames, the churn stop at 12:06)
            let held = self
                .aim
                .get(&u)
                .copied()
                .filter(|_| self.aim_at.contains_key(&u))
                .and_then(|c| {
                    ranked.iter().find(|r| r.4.id == c && r.3 > 0.0 && clear_from(r.4, r.5, o.pos.x, o.pos.z, y0))
                });
            let best = held.or_else(|| ranked.iter().find(|r| clear_from(r.4, r.5, o.pos.x, o.pos.z, y0)));
            let in_reach = best.is_some();
            if let Some(&(w, v, rate, left, e, ed)) = best {
                *given.entry(e.id).or_insert(0.0) += rate;
                given_by.insert(u, (e.id, rate));
                seen.push((u, e.id, e.def, last_shot));
                if self.aim.get(&u) != Some(&e.id) {
                    aims.push((
                        u,
                        e.id,
                        format!(
                            "[ANV-AIM] f={} u={u} {} #{} {} threat={:.0} rate={rate:.1} left={left:.0} worth={w:.2} value={v:.2} of={} was={}",
                            g.frame,
                            d.name,
                            e.id,
                            ed.name,
                            threat.get(&e.id).copied().unwrap_or(0.0),
                            ranked.len(),
                            self.aim.get(&u).map_or("-".to_string(), |x| format!("#{x}"))
                        ),
                    ));
                }
            }
            // the nearest place on the way to the nearest target it can fire from: from its own distance in, a map square
            // at a time, to the target's body. Wanted only by a unit that neither fired nor has one in reach
            if !in_reach && !fired {
                // and, after those, the known guns that reach it from beyond its own reach, nearest first: standing, it is
                // shot unanswered for as long as it stands; walked in, it fires. Only in-range foes were weighed, so a
                // Punisher on radar at (6064,736) shelled the army from 1,245 while it held 400-800 away, out of its sight
                // and its reach, for 15 minutes: 178 of ours killed by Punishers, never once aimed at (sim hr1b,
                // 2026-12-11, 15:25-30:00; the gate's game the same, 102)
                let mut over: Vec<(f32, &crate::world::Enemy, &crate::defs::Def)> = self
                    .world
                    .enemies
                    .values()
                    // - and one in the dark that hit this unit since the last look: placed where its shot came from
                    //   (`fires_from`, the hit's direction out to its reach). Skipped while unseen, Catapults shelled our
                    //   army standing still from the dark: 49-51% of its damage taken outranged and firing none, against
                    //   24-31% while busy-work kept it moving (sims pr_1, pr_2 against sn_1, sn_2; 43,564 on Pawns by
                    //   Catapults in pr_1)
                    .filter(|e| e.los || e.radar || o.hits.iter().any(|h| h.2 == e.id && g.frame - h.0 <= SLOW))
                    .filter_map(|e| {
                        let ed = self.def(e.def)?;
                        let dist = e.pos.d2(&o.pos);
                        (dist > self.defs.range_vs(d, ed)
                            && dist <= self.defs.range_vs(ed, d)
                            && self.defs.dps(d, ed) > 0.0
                            && self.defs.dps(ed, d) > 0.0)
                            .then_some((dist, e, ed))
                    })
                    .collect();
                over.sort_by(|a, b| a.0.total_cmp(&b.0));
                for &(dist, e, ed) in near.iter().chain(over.iter()) {
                    if aimless((o.def, e.id)) {
                        continue;
                    }
                    // from its own reach in: no shot clears from beyond it, so nothing farther is traced
                    let at = fires_from(e, ed, dist.min(self.defs.range_vs(d, ed)), ed.radius);
                    // - and only where the step pays: the metal it destroys a second there (its dps on the target, the
                    //   target's metal by its health) above the metal it loses a second to the fire it walks into (every
                    //   gun that reaches the place by the next look and not where it stands, its dps on the unit, the unit's
                    //   metal by its health). Standing, it loses what reaches it here and kills nothing; stepped, it loses
                    //   that and the rest. Closed on the nearest that outranged it whatever stood beside it, Rocketeers and
                    //   Hammers walked at a Punisher under two Sumos (reach 604): 68 attack orders on Punisher #5880 and 22
                    //   of ours killed by Sumos at 23:00, 123 by them in the game with neither Sumo killed (sim op_3
                    //   f=36990-41400)
                    let pays = at.is_some_and(|r| {
                        let k = r / dist.max(f32::EPSILON);
                        let p = Vec3 { x: e.pos.x + (o.pos.x - e.pos.x) * k, y: o.pos.y, z: e.pos.z + (o.pos.z - e.pos.z) * k };
                        let more: f32 = self
                            .world
                            .enemies
                            .values()
                            .filter(|x| x.los || x.radar || o.hits.iter().any(|h| h.2 == x.id && g.frame - h.0 <= SLOW))
                            .filter_map(|x| self.def(x.def).map(|xd| (x, xd)))
                            .filter(|(x, xd)| {
                                let reach = self.defs.range_vs(xd, d) + xd.speed * dt;
                                x.pos.d2(&p) <= reach && x.pos.d2(&o.pos) > reach
                            })
                            .map(|(_, xd)| self.defs.dps(xd, d))
                            .sum();
                        let kill = self.defs.dps(d, ed) * ed.value(self.defs.e_per_m) / ed.health.max(f32::EPSILON);
                        let lose = more * d.value(self.defs.e_per_m) / d.health.max(f32::EPSILON);
                        kill > lose
                    });
                    if let (Some(r), true) = (at, pays) {
                        short = Some((dist, e.pos, r, e.pos.y - o.pos.y, e.id));
                        break;
                    }
                }
            }
            let hits: Vec<i32> = o
                .hits
                .iter()
                .filter(|h| g.frame - h.0 <= SLOW)
                .map(|h| h.2)
                .collect();
            let hit = !hits.is_empty();
            // under a gun that outranges it: one that hit it, or one firing on ours now (`fired_on`) that reaches where
            // it stands. A Goliath's shell kills a Rocko with its first hit, so the hit was on a unit gone, and those
            // beside it walked on under the same gun: Goliath #4844 killed 25 of ours, f=34164-47502, two of them ever
            // sent at it (gate od18)
            let outranged = hits.iter().any(|a| {
                self.world
                    .enemies
                    .get(a)
                    .and_then(|e| self.def(e.def))
                    .is_some_and(|ed| self.defs.range_vs(ed, d) > self.defs.range_vs(d, ed))
            }) || over_fire.iter().any(|&(eid, at)| {
                self.world.enemies.get(&eid).and_then(|e| self.def(e.def)).is_some_and(|ed| {
                    o.pos.d2(&at) <= self.defs.range_vs(ed, d) && self.defs.range_vs(ed, d) > self.defs.range_vs(d, ed)
                })
            });
            // circling its target, as players run boats and heavy vehicles under fire (owner, 2026-12-08: "with boats +
            // heavy non atrillery vehicles the movement should be circular to avoid projectiles"): a shell is aimed where
            // the unit stood when it was fired, so a unit that moves its own radius and the shell's blast radius before
            // the shell lands takes nothing from it. Worth it only when that holds for what hits it: every gun of the
            // shooters (seen ones; one in the dark leaves the case unknown, and the unit holds) flies slower than that
            // (`speed`), and none hits on the instant or tracks (`always_hits`). And only when it fires on: its target stays
            // in reach round the circle and its guns turn to the side, the target square to its motion inside every
            // mount's cone (`arc`, the cosine of the half-angle: at most 0 about the front). A unit walking a step, in a
            // pull-back or sent away keeps that order
            let dodges = hit
                && !hits.is_empty()
                && hits.iter().all(|a| {
                    self.world.enemies.get(a).filter(|e| e.los || e.radar).and_then(|e| self.def(e.def).map(|ed| (e, ed))).is_some_and(|(e, ed)| {
                        let dist = e.pos.d2(&o.pos);
                        let mut guns = self.defs.can_hit(ed, d).peekable();
                        guns.peek().is_some()
                            && guns.all(|w| {
                                !w.always_hits && w.speed > 0.0 && d.speed * w.flight(dist) > d.radius + w.aoe // along: how far it moves while a shot flies, no walk
                            })
                    })
                });
            let turns = d.weapons.iter().filter(|w| !w.shield && !w.manual).all(|w| {
                // the target square to the motion: at right angles to the front, on the side its cone looks to
                w.arc <= 0.0 || w.main_dir[0].abs() >= w.arc
            });
            // its own range kept (players hold a unit that outranges its target at the edge of its range, out of the
            // target's: the target's guns never reach it while its own do): a unit inside what its target reaches by the
            // next look (its reach and its walk in that time), whose own reach still covers the target from beyond that,
            // steps back along the line to its own edge when less of their fire reaches it there (every enemy seen,
            // not the target alone: a step back into another's reach is no gain). Weighed only in that case, so a unit out
            // of reach, or outranged, or level costs nothing more. Its own edge is the farthest place beyond their reach its
            // shot clears from (`fires_from`): asked at its full flat range alone, a target whose body stands higher was
            // just out of reach there, and on level ground no step was ever taken (v1a171: Decurions, reach 361, walked in
            // to 180-290 of a commander, reach 300, D-gun 262, and died one by one; no `[ANV-KITE]` in four Hooked games).
            // A hunting unit steps too: its foe stays in its reach, so the hunt goes on (v1a171 #8826, #29505)
            // the fire of every foe seen that reaches `p` by the next look
            let fire_at = |p: &Vec3| -> f32 {
                self.world
                    .enemies
                    .values()
                    .filter(|x| x.los || x.radar)
                    .filter_map(|x| self.def(x.def).map(|xd| (x, xd)))
                    .filter(|(x, xd)| x.pos.d2(p) <= self.defs.range_vs(xd, d) + xd.speed * dt)
                    .map(|(_, xd)| self.defs.dps(xd, d))
                    .sum()
            };
            let mut kited = false;
            if let (None, Some(&(_, _, _, _, e, ed))) = (walking, best) {
                let theirs = self.defs.range_vs(ed, d);
                let closes = theirs + ed.speed * dt;
                let dist = e.pos.d2(&o.pos);
                // the place `r` from the target on the line to this unit
                let place = |r: f32| {
                    let k = r / dist.max(f32::EPSILON);
                    let (x, z) = (e.pos.x + (o.pos.x - e.pos.x) * k, e.pos.z + (o.pos.z - e.pos.z) * k);
                    Vec3 { x, y: g.elevation(x, z), z }
                };
                let ours = self.defs.stand_range(d, ed, |r| {
                    fire_at(&place(r)) * d.value(self.defs.e_per_m) / d.health.max(f32::EPSILON)
                });
                let steps_own = self.army.mode != "retreat"
                    && (!self.army.away(&u) || self.army.hunt.contains_key(&u))
                    && d.speed > 0.0;
                // in to where the most of its guns pay (`stand_range`): an attack order stops the unit at its longest gun's
                // reach, so it is walked the rest, firing as it goes; not for less than it walks in a look
                if steps_own && dist > ours + d.speed * dt {
                    if let Some(r) = fires_from(e, ed, ours, ed.radius) {
                        let to = place(r);
                        kited = true;
                        steps.push((
                            u,
                            to,
                            format!(
                                "[ANV-CLOSE] f={} u={u} {} at ({:.0},{:.0}) #{} {} dist={dist:.0} stand={ours:.0} fire={:.0}->{:.0} -> ({:.0},{:.0})",
                                g.frame, d.name, o.pos.x, o.pos.z, e.id, ed.name, fire_at(&o.pos), fire_at(&to), to.x, to.z
                            ),
                        ));
                    }
                }
                let edge = if steps_own
                    && !kited
                    && self.defs.dps(ed, d) > 0.0
                    && dist <= closes
                {
                    fires_from(e, ed, ours, closes)
                } else {
                    None
                };
                if let Some(edge) = edge {
                    let (rx, rz) = (o.pos.x - e.pos.x, o.pos.z - e.pos.z);
                    let k = edge / rx.hypot(rz).max(f32::EPSILON);
                    let (x, z) = (e.pos.x + rx * k, e.pos.z + rz * k);
                    let to = Vec3 { x, y: g.elevation(x, z), z };
                    let (here, there) = (fire_at(&o.pos), fire_at(&to));
                    if there < here {
                        kited = true;
                        steps.push((
                            u,
                            to,
                            format!(
                                "[ANV-KITE] f={} u={u} {} at ({:.0},{:.0}) #{} {} dist={dist:.0} theirs={theirs:.0} ours={ours:.0} fire={here:.0}->{there:.0} -> ({:.0},{:.0})",
                                g.frame, d.name, o.pos.x, o.pos.z, e.id, ed.name, to.x, to.z
                            ),
                        ));
                    }
                }
            }
            // out of their reach while its guns reload (owner, 2026-12-15: "do you realize you have to pull janus back from
            // battle to reload?"): a unit that has just fired can't fire again until its slowest gun is ready, and standing
            // in reach meanwhile it only takes their fire. A Janus (reach 380, a salvo every 7.5 s) stood at a Thug's
            // reach (380, a shell every 1.73 s) through each reload, so kiting (theirs below ours) never moved it: 9 Janus
            // lost to Thugs (sim ln6). It steps back along the line from its target to the edge of what that target
            // reaches by the next look, when the walk out and back in to its own reach fits inside the time left to
            // reload and less of their fire (every enemy seen) reaches it there. It goes back at the target as its guns
            // come ready (below), so no shot is lost
            if let (false, true, None, Some(&(_, _, _, _, e, ed))) = (kited, fired_now, walking, best) {
                let ready = last_shot.saturating_add(reload);
                let theirs = self.defs.range_vs(ed, d);
                let ours = self.defs.range_vs(d, ed);
                let edge = theirs + ed.speed * dt + d.radius;
                let dist = e.pos.d2(&o.pos);
                if self.army.mode != "retreat" && !self.army.away(&u) && d.speed > 0.0 && dist < edge {
                    let (rx, rz) = (o.pos.x - e.pos.x, o.pos.z - e.pos.z);
                    let k = edge / rx.hypot(rz).max(f32::EPSILON);
                    let (x, z) = (e.pos.x + rx * k, e.pos.z + rz * k);
                    let to = Vec3 { x, y: g.elevation(x, z), z };
                    // the walk out and back into its own reach, over the ground (`walk_own`): a cliff behind it makes the
                    // step back a long way round, or none (the line gate)
                    let walk = (self.walk_own(d, o.pos, to, 0.0) + self.walk_own(d, to, e.pos, ours)) * FPS;
                    if (g.frame as f32) + walk + SLOW as f32 <= ready as f32 {
                        let (here, there) = (fire_at(&o.pos), fire_at(&to));
                        if there < here {
                            kited = true;
                            backs.push((u, (e.id, ready)));
                            steps.push((
                                u,
                                to,
                                format!(
                                    "[ANV-RELOAD] f={} u={u} {} at ({:.0},{:.0}) #{} {} dist={dist:.0} edge={edge:.0} ready={ready} walk={walk:.0} fire={here:.0}->{there:.0} -> ({:.0},{:.0})",
                                    g.frame, d.name, o.pos.x, o.pos.z, e.id, ed.name, to.x, to.z
                                ),
                            ));
                        }
                    }
                }
            }
            // back at the foe it stepped away from as its guns come ready: the walk in to its own reach ends as they are
            // (one attack order: the engine walks it into reach and fires)
            if let (false, None, Some(&(eid, ready))) = (kited, walking, self.reload_back.get(&u)) {
                let back_in = self.world.enemies.get(&eid).filter(|x| x.los || x.radar).and_then(|x| {
                    let xd = self.def(x.def)?;
                    // the walk back into its own reach, over the ground (`walk_own`; the line gate)
                    Some(self.walk_own(d, o.pos, x.pos, self.defs.range_vs(d, xd)) * FPS)
                });
                match back_in {
                    Some(w) if (g.frame as f32) + w + SLOW as f32 >= ready as f32 => {
                        kited = true;
                        strike.insert(u, eid);
                        steps.push((u, o.pos, format!("[ANV-RELOAD] f={} u={u} {} at ({:.0},{:.0}) back at #{eid}: ready={ready}", g.frame, d.name, o.pos.x, o.pos.z)));
                        unback.push(u);
                    }
                    Some(_) => {}
                    None => unback.push(u),
                }
            }
            if let (false, true, true, true, Some(&(_, _, _, _, e, ed))) = (kited, dodges, turns, walking.is_none(), best) {
                if self.army.mode != "retreat" && !self.army.away(&u) && d.speed > 0.0 {
                    let reach = self.defs.range_vs(d, ed);
                    // round its own edge when that is beyond the target's reach (`ANV-KITE`), otherwise where it stands
                    let r = if reach > self.defs.range_vs(ed, d) { reach } else { e.pos.d2(&o.pos).min(reach) };
                    // how far round, as an angle: what it walks in its minute's even share of orders (`ORDER_PACE`), a quarter at most
                    // (its guns keep to the side). The walk is the chord, its middle nearer the target than its ends
                    // (r cos(th/2)): no farther round than keeps that middle where every shell of the shooters still lands
                    // behind it (`dodges`), and out of the target's reach when it circles from beyond it. One look's walk was
                    // over before the next look, and the unit, with no order then, was sent another each time: a Stumpy
                    // #5536 six times in 135 frames before a Tiger (sim wx7 f=33525-33660, the churn stop at 18:42)
                    let mut near = hits
                        .iter()
                        .filter_map(|a| self.world.enemies.get(a).and_then(|e| self.def(e.def)))
                        .flat_map(|sd| self.defs.can_hit(sd, d).map(|w| (d.radius + w.aoe) * w.speed / d.speed)) // along: a range where a shot outruns a dodge, no walk
                        .fold(0.0, f32::max);
                    if reach > self.defs.range_vs(ed, d) {
                        near = near.max(self.defs.range_vs(ed, d));
                    }
                    let look = d.speed * dt / r.max(d.radius.max(1.0));
                    let th = (d.speed * crate::game::ORDER_PACE as f32 / FPS / r.max(d.radius.max(1.0)))
                        .min(2.0 * (near / r.max(f32::EPSILON)).min(1.0).acos())
                        .max(look)
                        .min(std::f32::consts::FRAC_PI_2);
                    let (rx, rz) = (o.pos.x - e.pos.x, o.pos.z - e.pos.z);
                    let k = r / rx.hypot(rz).max(f32::EPSILON);
                    let at = |side: f32| {
                        let (c, sn) = (th.cos(), (side * th).sin());
                        let (x, z) = (e.pos.x + (rx * c - rz * sn) * k, e.pos.z + (rx * sn + rz * c) * k);
                        Vec3 { x, y: g.elevation(x, z), z }
                    };
                    // the way round with less of their fire on its place: the damage a second of every enemy seen that
                    // reaches it there; equal, the way it went last
                    let fire = |p: &Vec3| -> f32 {
                        self.world
                            .enemies
                            .values()
                            .filter(|x| x.los || x.radar)
                            .filter_map(|x| self.def(x.def).map(|xd| (x, xd)))
                            .filter(|(x, xd)| x.pos.d2(p) <= self.defs.range_vs(xd, d))
                            .map(|(_, xd)| self.defs.dps(xd, d))
                            .sum()
                    };
                    let was = self.strafe.get(&u).copied().unwrap_or(1.0);
                    let mut ways: Vec<(f32, f32, Vec3)> = [was, -was]
                        .into_iter()
                        .map(|sd| at(sd))
                        .zip([was, -was])
                        .filter(|(p, _)| clear_from(e, ed, p.x, p.z, p.y + d.radius))
                        .map(|(p, sd)| (fire(&p), sd, p))
                        .collect();
                    // a stable sort: on equal fire the way it went last stays first
                    ways.sort_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some(&(f, sd, to)) = ways.first() {
                        strafe.insert(u, sd);
                        steps.push((
                            u,
                            to,
                            format!(
                                "[ANV-STRAFE] f={} u={u} {} at ({:.0},{:.0}) #{} {} r={r:.0} side={sd:+.0} fire={f:.0} shooters={} -> ({:.0},{:.0})",
                                g.frame, d.name, o.pos.x, o.pos.z, e.id, ed.name, hits.len(), to.x, to.z
                            ),
                        ));
                    }
                }
            }
            let is_short = !in_reach && !fired && short.is_some();
            if let (false, false, Some((dist, at, reach, dy, eid))) = (in_reach, fired, short) {
                // a player walks a unit that can't fire from where it holds to where it can; on hold position it never
                // closes by itself (players' Hammers too run on hold: 322 of 322 states in the library). Not while the
                // army pulls back: that move is the order
                // - nor while on a hunt or raid, whose order is its own, unless a gun that outranges it is firing on it:
                //   that the hunt's order does not answer. Left to the hunt, Recluses guarding the last hunter of #7154
                //   stood 1,365 from the Tremor #4704 (reach 1,470 against their 575) from f=46177 and 34 of them died
                //   to it and the guns beside it in minute 26 with no step taken (sim seed_oc5_2 f=46177-47107)
                if self.army.mode != "retreat" && (!self.army.away(&u) || outranged) && walking.is_none() {
                    let back = o.pos.sub(&at);
                    let to = at.add(&back.scale(reach / dist.max(f32::EPSILON)));
                    let walk = (self.walk_own(d, o.pos, to, 0.0) * FPS).ceil() as i32;
                    // (one already there, within what it walks in a look, has no step to make: it waits its reload there
                    // and is then out of aim. The Banshee #4920 was sent the 14 to its place a second time after the first
                    // gave no shot, one of its 11 orders in 1,597 frames: sim vk2 f=29040 and f=29160, the churn stop at 16:50)
                    let there = o.pos.d2(&to) <= d.speed * dt;
                    began.push((u, (eid, to, g.frame + walk + reload, there)));
                    if !there {
                        // one attack order on that foe, not a walk to the place: the engine walks the unit until its gun
                        // can fire and it fires until the foe falls. The walk was over in two seconds and the unit, with
                        // no order then, needed a second one each time: 11 orders in 1,080 frames (sim vl6 #5851
                        // f=37995-39075, the churn stop at 21:42; vl2 #5256 f=31425-31815, the one at 17:40)
                        strike.insert(u, eid);
                        closing.entry(eid).or_default().push((u, walk as f32 / FPS, to));
                        steps.push((
                            u,
                            to,
                            format!(
                                "[ANV-STEP] f={} u={u} {} at ({:.0},{:.0}) #{eid} dist={dist:.0} dy={dy:.0} reach={reach:.0} -> ({:.0},{:.0})",
                                g.frame, d.name, o.pos.x, o.pos.z, to.x, to.z
                            ),
                        ));
                    }
                }
            }
            out.extend(learned);
            let c = &mut self.ctr;
            if in_reach {
                c.contact += dt;
                if !fired {
                    c.idle_in_range += dt;
                }
            }
            if fired {
                c.fired += dt;
            }
            if hit && !fired {
                c.no_reply += dt;
                if o.vel.len2() <= 0.0 {
                    c.still_hit += dt;
                }
            }
            if outranged {
                c.outranged += dt;
            }
            if is_short {
                c.short += dt;
            }
        }
        for u in ended {
            self.step_at.remove(&u);
        }
        // the units closing on one foe go in together or not at all, as a player sends the group at a Sumo or keeps it
        // out of the Sumo's reach. Each unit's step was its own: Sumo #4242 (15,600 hp, reach 650) killed 30 of ours one
        // every 2-6 s, f=35757-41813, Stumpies, Hammers, Rockos and Janus each stepping in alone, and never died (sim
        // seed_od19_3). Worth the walk when what the foe is worth is above what it takes of them before it falls: the
        // fire already given it this look and the closers' own kill it in its health over that fire, after their longest
        // walk, and its fire takes their value a second in that time (its damage a second on each, over each one's
        // health) with every other gun seen that reaches where it fires from, at most all of them. Not worth it, they go
        // to the edge of its reach instead: inside it and not closing they lose the same with nothing for it
        let mut outside: Vec<(i32, Vec3, String)> = Vec::new();
        // the army's own units no closing group holds, nor any foe's step: those that may be sent with a group
        let mut free: BTreeSet<i32> = self
            .world
            .own
            .values()
            // (one already walking at a foe, its step or a join kept in `step_at`, is on its way: sent again at each look,
            // one Rocko was given the same Shiva 26 times, sim gn_3 #9835)
            .filter(|o| o.done && self.commander(o.id) == "army" && !strike.contains_key(&o.id) && !self.step_at.contains_key(&o.id))
            // (nor one in a fight that still holds it: `joins`, read in `commander` above)
            .filter(|o| self.def(o.def).is_some_and(|d| d.mobile && d.is_armed() && d.speed > 0.0))
            .map(|o| o.id)
            .collect();
        for g0 in closing.values() {
            for c in g0 {
                free.remove(&c.0);
            }
        }
        // nor one given a step of its own this look: sent twice, the first order's refusal handed it back to the army,
        // and the second went out from micro, no longer its commander (sim go_1 f=34485, Platypus #4276, `insub`)
        for st in &steps {
            free.remove(&st.0);
        }
        // the units joined to a fight this look, and its foe (`joins`)
        let mut taken: Vec<(i32, (i32, i32))> = Vec::new();
        for (eid, group0) in &closing {
            let Some((e, ed)) = self.world.enemies.get(eid).and_then(|e| self.def(e.def).map(|ed| (e, ed))) else { continue };
            let ev = self.defs.e_per_m;
            let hp = hp_of.get(eid).copied().unwrap_or_else(|| self.world.enemy_hp(e, ed));
            // the group sent at it is every unit of the army that reaches its own range of it within the fight, not the
            // few whose step fell on this look: those alone were weighed, 1-7 at a time, and held off a Karganeth and the
            // Shivas at each look while 200 of ours (65,131 strong to 16,869) stood on the same target ten minutes
            // (sim gm_3 f=54277-63877, 36:00 with no end). The fight's time is the group's own first: a unit that walks
            // longer than that joins after it is over
            let mut group = group0.clone();
            let fire0: f32 = group
                .iter()
                .filter_map(|c| self.world.own.get(&c.0).and_then(|o| self.def(o.def)))
                .map(|ud| self.defs.dps(ud, ed))
                .sum::<f32>()
                + given.get(eid).copied().unwrap_or(0.0);
            let t0 = group.iter().map(|c| c.1).fold(0.0f32, f32::max) + hp / fire0.max(f32::EPSILON);
            // the walk to a firing place on a foe that walks too: a unit closing at its speed on one leaving at `away`
            // gains only the difference, and one no faster never comes. Priced as standing, joins sent at a walking
            // Shiva, Goliath or Reaper forecast their fall in 7 s from 1,300 away; the foe walked 312 off meanwhile and
            // 867 of 2,595 joined units kept their order and never fired (sim ja_2, 58 of 302 forecast falls came)
            let (evx, evz) = (e.vel.x * FPS, e.vel.z * FPS);
            let chase = |from: Vec3, speed: f32, w: f32| -> f32 {
                let (dx, dz) = (e.pos.x - from.x, e.pos.z - from.z);
                let away = (evx * dx + evz * dz) / dx.hypot(dz).max(f32::EPSILON);
                // along: `w` is already the ground's walk (`walk_own`); this is a ratio of speeds on it
                if w <= 0.0 { 0.0 } else if speed > away { w * speed / (speed - away) } else { f32::INFINITY }
            };
            let mut joined: Vec<i32> = Vec::new();
            for &u in &free {
                let Some((o, ud)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|ud| (o, ud))) else { continue };
                let reach = self.defs.range_vs(ud, ed);
                if self.defs.dps(ud, ed) <= 0.0 {
                    continue;
                }
                let dist = o.pos.d2(&e.pos);
                // (a bound before the walk is asked: farther in a line than its reach and its walk in that time, it can't)
                if dist > reach + ud.speed * t0 {
                    continue;
                }
                let to = if dist > reach { e.pos.add(&o.pos.sub(&e.pos).scale(reach / dist.max(f32::EPSILON))) } else { o.pos };
                let w = chase(o.pos, ud.speed, self.walk_own(ud, o.pos, to, 0.0));
                if w <= t0 {
                    group.push((u, w, to));
                    joined.push(u);
                }
            }
            let group = &group;
            let mut fire = given.get(eid).copied().unwrap_or(0.0);
            let mut all = 0.0f32;
            // each closer as it comes: (when it fires, when it enters the foe's reach, its fire on the foe, the guns' fire
            // on it where it stands, its health, its worth), for the fight played in the order they come (`come_as_they_walk`)
            let mut comers: Vec<Comer> = Vec::with_capacity(group.len());
            // every foe a closer's guns reach from its firing place: what it shoots on its way and there, not the target
            // alone. A unit sent at a far foe fires at will at whatever its guns reach first, and the target's screen
            // takes it: joined units put 301,134 on others and 139,497 on their targets in their fights' time, and the
            // fall forecast on the target alone came in 85 joins of 389 (sim jl, 4 seeds). A player weighs the clump
            let mut clump: BTreeSet<i32> = BTreeSet::from([*eid]);
            for &(u, w, to) in group {
                let Some((o, ud)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|ud| (o, ud))) else { continue };
                // (the closers already on their way walk after it the same; the joined have it already)
                let w = if joined.contains(&u) { w } else { chase(o.pos, ud.speed, w) };
                // (the target's own fire always, seen now or not: a Punisher out of sight and radar was left out with
                // the unseen, and 90 sent at it were priced at no loss; they lost 10,255 and it stood, sim jf_2 #3850)
                // (nor a tower we know of, seen now or not: it stands where it was)
                // (when it enters the foe's reach: its own walk over the ground to that reach's edge, chased as its walk is)
                let enters = chase(o.pos, ud.speed, self.walk_own(ud, o.pos, e.pos, self.defs.range_vs(ed, ud))).min(w);
                // - and after a foe that walks away, their towers along the ground it is led over, each from when it comes
                //   into that one's reach until it is out of it (`fire_on_chase`). Counted at the first firing place alone,
                //   Crocodile #23530 was priced at a loss of 32 against an Aggravator leaving at 42 a second, and followed
                //   it under the two Guards known for five minutes, 456 from that place: dead 5 s later (v1a167 f=13395)
                let (dx, dz) = (e.pos.x - o.pos.x, e.pos.z - o.pos.z);
                let led = if evx * dx + evz * dz > 0.0 { (evx, evz) } else { (0.0, 0.0) };
                let guns: Vec<Gun> = self
                    .world
                    .enemies
                    .values()
                    .filter_map(|x| self.def(x.def).map(|xd| (x, xd)))
                    .filter(|(x, xd)| x.id == *eid || x.los || x.radar || xd.is_armed() && !xd.mobile)
                    .filter_map(|(x, xd)| {
                        let (from, to) = if x.id == *eid {
                            (enters, f32::INFINITY)
                        } else {
                            let led = if xd.mobile { (0.0, 0.0) } else { led };
                            fire_on_chase(to, led, w, enters, x.pos, self.defs.range_vs(xd, ud))?
                        };
                        Some(Gun { id: x.id, dps: self.defs.dps(xd, ud), from, to })
                    })
                    .collect();
                clump.extend(
                    self.world
                        .enemies
                        .values()
                        .filter(|x| x.los || x.radar)
                        .filter_map(|x| self.def(x.def).map(|xd| (x, xd)))
                        .filter(|(x, xd)| self.defs.dps(ud, xd) > 0.0 && x.pos.d2(&to) <= self.defs.range_vs(ud, xd))
                        .map(|(x, _)| x.id),
                );
                comers.push(Comer {
                    id: u,
                    fires: w,
                    enters,
                    fire: self.defs.dps(ud, ed),
                    aims: Vec::new(),
                    guns,
                    health: health_now(o.hp, ud.health),
                    worth: ud.value(ev),
                    until: f32::INFINITY,
                    dealt: 0.0,
                });
                fire += self.defs.dps(ud, ed);
                all += ud.value(ev);
            }
            // - and taken only when the closers live through it: what its fire takes of them over that time is under
            //   what they are all worth. Capped at all of them and weighed against its worth whatever the cap, a few sent
            //   at a big unit always read as worth it (all they are worth was under its own) though every one died before
            //   it fell, and nothing was taken: Goliath #4256 (10,000 hp, reach 650) killed 75 of ours, one every 7 s,
            //   16:27-25:05, Hammers, Rockos, Pawns and Janus sent 1-4 at a time (`[ANV-STEP]`, f=30945 four), and lived
            //   with 12,339 damage given it over nine minutes (sim tk_1). The guns counted are every one seen that reaches
            //   a closer's firing place, the target's and those beside it: a Bulldog sent at a Toaster was priced on the
            //   Toaster's fire alone, and the Punisher (reach 1,245) and Doomsday next to it shot it too; it died 13 s into
            //   a walk forecast as worth it (sim nl_3 f=41205-41606, the tower line at (3888,3728), 5,320 of ours for none)
            // - played in the order they come, not as one: each closer fires from its own arrival, and the guns shoot the
            //   one in front until it dies. Priced as if all fired from the last one's arrival and the fire was spread on
            //   them all (that fire over their number, the whole fight long), a join read as worth it while its units
            //   came one by one from where each stood: Goliath #5397 killed 47 of ours in 19:10-20:10, 26 of them sent at
            //   it (20 by a join), with 0-5 of ours on it each 10 s; it killed 65 (8,597 metal) and our 162 fighters lost
            //   21,465 for 6,350 in that fight (sim v3_0, `tactics.py`; the same-map winners' first to last shot 20-45 s,
            //   ours 175 s). Refused, they go to the edge of the guns (below) and come again from there, as one
            // (the clump's health and worth: the target's as read above, the others' as seen)
            let hp_t = hp;
            let (hp, worth) = clump.iter().filter(|x| *x != eid).filter_map(|x| self.world.enemies.get(x)).filter_map(|x| self.def(x.def).map(|xd| (x, xd))).fold(
                (hp, ed.value(ev)),
                |(h, v), (x, xd)| (h + self.world.enemy_hp(x, xd), v + xd.value(ev)),
            );
            // - with every unit of ours already there: an armed one of ours whose guns reach one of the clump where it
            //   stands fires on it from the start and draws its guns' fire too, sent or not. Left out, the fight's own
            //   units dealt the clump 0.31 of its health in the forecast's time and all of ours 0.61, and the loss came in
            //   at 0.59 of the forecast (sim jw, 457 fights, `tools/join_close.py`): half the fire on it was ours not priced
            let foes: Vec<(&crate::world::Enemy, &Def)> =
                clump.iter().filter_map(|x| self.world.enemies.get(x)).filter_map(|x| self.def(x.def).map(|xd| (x, xd))).collect();
            // (the clump member by member, the target first: what each of ours shoots and in what order. A unit sent at the
            // target shoots it first, its attack order, then the nearest it reaches from its firing place; one already
            // there, the nearest it reaches. Each member's health as read above; the target's own given fire is on it)
            let members: Vec<(&crate::world::Enemy, &Def)> =
                foes.iter().filter(|(x, _)| x.id == *eid).chain(foes.iter().filter(|(x, _)| x.id != *eid)).copied().collect();
            let mhp: Vec<f32> = members.iter().map(|(x, xd)| if x.id == *eid { hp_t } else { self.world.enemy_hp(x, xd) }).collect();
            let aims_from = |ud: &Def, at: Vec3, first: Option<i32>| -> Vec<(usize, f32)> {
                let mut v: Vec<(usize, f32, f32)> = members
                    .iter()
                    .enumerate()
                    .filter(|(_, (x, xd))| self.defs.dps(ud, xd) > 0.0 && (Some(x.id) == first || x.pos.d2(&at) <= self.defs.range_vs(ud, xd)))
                    .map(|(k, (x, xd))| (k, self.defs.dps(ud, xd), if Some(x.id) == first { -1.0 } else { x.pos.d2(&at) }))
                    .collect();
                v.sort_by(|a, b| a.2.total_cmp(&b.2));
                v.into_iter().map(|(k, d, _)| (k, d)).collect()
            };
            for c in comers.iter_mut() {
                let Some(&(_, _, to)) = group.iter().find(|x| x.0 == c.id) else { continue };
                if let Some(ud) = self.world.own.get(&c.id).and_then(|o| self.def(o.def)) {
                    c.aims = aims_from(ud, to, Some(*eid));
                }
            }
            for o in self.world.own.values() {
                if !o.done || comers.iter().any(|c| c.id == o.id) {
                    continue;
                }
                let Some(ud) = self.def(o.def).filter(|d| d.mobile && d.is_armed()) else { continue };
                // (what it already shoots at first, as it goes on doing; else the first in its reach)
                let on = given_by.get(&o.id).map(|x| x.0);
                let reached = |(x, xd): &&(&crate::world::Enemy, &Def)| self.defs.dps(ud, xd) > 0.0 && x.pos.d2(&o.pos) <= self.defs.range_vs(ud, xd);
                let Some((_, xd)) = foes.iter().filter(reached).min_by_key(|(x, _)| Some(x.id) != on) else {
                    continue;
                };
                let guns: Vec<Gun> = foes
                    .iter()
                    .filter(|(x, xd)| x.pos.d2(&o.pos) <= self.defs.range_vs(xd, ud))
                    .map(|(x, xd)| Gun { id: x.id, dps: self.defs.dps(xd, ud), from: 0.0, to: f32::INFINITY })
                    .collect();
                let aims = aims_from(ud, o.pos, on);
                comers.push(Comer { id: o.id, fires: 0.0, enters: 0.0, fire: self.defs.dps(ud, xd), aims, guns, health: health_now(o.hp, ud.health), worth: ud.value(ev), until: f32::INFINITY, dealt: 0.0 });
                fire += self.defs.dps(ud, xd);
                all += ud.value(ev);
            }
            // the fire on it of those that are no part of this fight: a member's own is played as the member's. Counted as
            // both, two Pawns at a foe and a third joining read as five, and the foe fell on paper before it could fire
            // back (the review of 2026-12-27)
            let twice = given.get(eid).copied().unwrap_or(0.0);
            let beside = fire_beside(twice, &given_by, *eid, comers.iter().map(|c| c.id));
            fire -= twice - beside;
            let (t, spent) = come_as_they_walk(&mut comers, &mhp, beside);
            // - and takes only those that fire before it falls: one that comes after adds nothing to the fight and leaves
            //   its own place for the walk. Taken in when it could come by the time the closers alone would take, Fleas,
            //   Fatboys and Hammers 2,000-4,400 away joined a Goliath forecast to fall in 13 s; not one of the 35 fired
            //   before it walked off (sim jc_1 f=31410 #4445, 61 joined, 8 hit it). Priced again without them: the
            //   last-comers' fire was never in it, their bodies in front were
            let late: Vec<i32> = comers.iter().filter(|c| joined.contains(&c.id) && c.fires > t).map(|c| c.id).collect();
            let (t, spent, all, fire) = if late.is_empty() || !t.is_finite() {
                (t, spent, all, fire)
            } else {
                joined.retain(|u| !late.contains(u));
                comers.retain(|c| !late.contains(&c.id));
                let (t, spent) = come_as_they_walk(&mut comers, &mhp, beside);
                let all = comers.iter().map(|c| c.worth).sum::<f32>();
                (t, spent, all, beside + comers.iter().map(|c| c.fire).sum::<f32>())
            };
            let loss = spent.min(all);
            // (those it took in go with it: each an attack order on the foe, as the step gives)
            // (kept in `step_at` as a step is, so it walks on without being sent again until it gets there)
            let send = |strike: &mut BTreeMap<i32, i32>, steps: &mut Vec<(i32, Vec3, String)>, free: &mut BTreeSet<i32>, began: &mut Vec<_>| {
                for &u in &joined {
                    free.remove(&u);
                    strike.insert(u, *eid);
                    if let Some(&(_, w, to)) = group.iter().find(|c| c.0 == u) {
                        began.push((u, (*eid, to, g.frame + (w * FPS).ceil() as i32, false)));
                        // (with when this one fires and enters the guns' reach, as priced: `tools/join_close.py`)
                        let (at, enters) = comers.iter().find(|c| c.id == u).map_or((w, w), |c| (c.fires, c.enters));
                        steps.push((u, to, format!("[ANV-STEP] f={} u={u} joins #{eid} with {} loss={loss:.0} worth={worth:.0} all={all:.0} t={t:.0} fire={fire:.0} hp={hp:.0} at={at:.1} enters={enters:.1} clump={}", g.frame, comers.len(), clump.len())));
                    }
                }
            };
            // the whole fight as priced, once a join: its clump and every unit in it, ours already there and joined, so
            // what it forecast is closed against all its fire, not the joined units' alone (`tools/join_close.py`)
            // how long each sent unit's fight holds it: till the fall it was priced at, or its own forecast death before
            // it; a fight priced with no end holds it as its step does, to its first shot after its walk
            let held = |u: i32, w: f32| -> i32 {
                let end = comers.iter().find(|c| c.id == u).map_or(t, |c| c.until.min(t));
                (if end.is_finite() { end } else { w } * FPS).ceil() as i32
            };
            // (logged only, not priced: the remembered foes out of sight and radar that stood when last seen, no one of ours
            // having looked there since (`World::stands`), whose guns reach where one of ours fights, each with the seconds
            // since it was seen. Priced all at full fire, the joins' loss went from 0.36x to 0.28x of the forecast and the
            // wins later (sim kh); unpriced, 266k of ours died to foes named before the join (kd). Closed against which of
            // them fired on the fight's units (`tools/join_close.py`), to find which still stand there)
            let mem = || -> String {
                let at: Vec<(Vec3, &Def)> = comers
                    .iter()
                    .filter_map(|c| {
                        let o = self.world.own.get(&c.id)?;
                        let p = group.iter().find(|x| x.0 == c.id).map_or(o.pos, |x| x.2);
                        Some((p, self.def(o.def)?))
                    })
                    .collect();
                self.world
                    .enemies
                    .values()
                    .filter(|x| !x.los && !x.radar && self.world.stands(x, &self.defs))
                    .filter_map(|x| self.def(x.def).filter(|xd| xd.is_armed()).map(|xd| (x, xd)))
                    .filter(|(x, xd)| at.iter().any(|(p, ud)| x.pos.d2(p) <= self.defs.range_vs(xd, ud)))
                    .map(|(x, _)| format!("{}:{:.0}", x.id, (g.frame - x.seen) as f32 / FPS))
                    .collect::<Vec<_>>()
                    .join(",")
            };
            // (each foe whose fire was counted: how many of ours it reaches, its fire on one, from when)
            let shot_by = || -> String {
                let mut by: BTreeMap<i32, (usize, f32, f32)> = BTreeMap::new();
                for x in comers.iter().flat_map(|c| &c.guns).filter(|x| x.dps > 0.0) {
                    let b = by.entry(x.id).or_insert((0, 0.0, f32::INFINITY));
                    *b = (b.0 + 1, b.1.max(x.dps), b.2.min(x.from));
                }
                by.iter().map(|(id, (n, dps, from))| format!("{id}:{n}:{dps:.0}:{from:.1}")).collect::<Vec<_>>().join(",")
            };
            let tell = |why: &str| {
                let ids = |v: &mut dyn Iterator<Item = i32>| v.map(|x| x.to_string()).collect::<Vec<_>>().join(",");
                g.log(&format!(
                    "[ANV-JOIN] f={} #{eid} {why} t={t:.1} hp={hp:.0} worth={worth:.0} loss={loss:.0} all={all:.0} clump={} ours={} mem={} guns={}",
                    g.frame,
                    ids(&mut clump.iter().copied()),
                    comers.iter().map(|c| format!("{}:{:.0}:{:.1}:{:.1}:{:.0}", c.id, c.fire, c.fires, c.until.min(t), c.dealt)).collect::<Vec<_>>().join(","),
                    mem(),
                    shot_by()
                ));
            };
            if fire > 0.0 && spent < all && worth > loss {
                tell("worth");
                send(&mut strike, &mut steps, &mut free, &mut began);
                taken.extend(group.iter().map(|&(u, w, _)| (u, (*eid, g.frame + held(u, w)))));
                continue;
            }
            for &(u, _, _) in group0 {
                strike.remove(&u);
                let Some((o, ud)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|ud| (o, ud))) else { continue };
                // out of every gun seen that reaches it, not the target's reach alone: held at the Toaster's edge, a unit
                // stood inside the Punisher's beside it and was shot doing nothing (sim ln_0, 577 held off against 121,
                // 23% of the damage taken with a foe in reach and no shot back). The nearest such place straight back
                // from the target, found by halving the way back (none reaches it past the farthest reach of those guns)
                let covers = |p: &Vec3| {
                    self.world
                        .enemies
                        .values()
                        .filter(|x| x.los || x.radar)
                        .filter_map(|x| self.def(x.def).map(|xd| (x, xd)))
                        .any(|(x, xd)| self.defs.dps(xd, ud) > 0.0 && x.pos.d2(p) <= self.defs.range_vs(xd, ud) + ud.radius)
                };
                if !covers(&o.pos) {
                    continue;
                }
                let dist = o.pos.d2(&e.pos);
                let away = o.pos.sub(&e.pos).scale(1.0 / dist.max(f32::EPSILON));
                let far = self
                    .world
                    .enemies
                    .values()
                    .filter(|x| x.los || x.radar)
                    .filter_map(|x| self.def(x.def).map(|xd| (x, xd)))
                    .filter(|(x, xd)| x.pos.d2(&o.pos) <= self.defs.range_vs(xd, ud) + ud.radius)
                    .map(|(_, xd)| self.defs.range_vs(xd, ud) + ud.radius)
                    .fold(0.0f32, f32::max);
                // - and on the map: a place past its edge is no place to stand, so it counts as still in their reach.
                //   Halved along the line alone, Pawn #5536 held off a Punisher at our map's top edge was sent to
                //   (6190,-144) (the gate's game in memory 2026-12-21, f=34155, the `outside` stop gate). One whose way
                //   back is in their reach to the edge has no step out along it and is not sent
                let on = |p: &Vec3| self.ground.get().is_none_or(|gr| gr.on_map(*p));
                let (mut lo, mut hi) = (0.0f32, 2.0 * far);
                while hi - lo > ud.radius.max(1.0) {
                    let mid = (lo + hi) / 2.0;
                    let p = o.pos.add(&away.scale(mid));
                    if !on(&p) || covers(&p) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let to = o.pos.add(&away.scale(hi));
                if !on(&to) {
                    continue;
                }
                outside.push((
                    u,
                    to,
                    format!(
                        "[ANV-OUTSTEP] f={} u={u} {} #{eid} {} closers={} worth={worth:.0} loss={loss:.0} t={t:.1}s -> ({:.0},{:.0})",
                        g.frame, ud.name, ed.name, group.len(), to.x, to.z
                    ),
                ));
            }
        }
        let held_off: BTreeSet<i32> = closing
            .values()
            .flatten()
            .map(|c| c.0)
            .filter(|u| !strike.contains_key(u))
            .collect();
        if !held_off.is_empty() {
            began.retain(|b| !held_off.contains(&b.0));
            steps.retain(|s| !held_off.contains(&s.0));
            steps.extend(outside);
        }
        self.step_at.extend(arrived);
        self.step_at.extend(began);
        // a join lasts as long as its fight was priced for that unit, while the unit and its foe live (`commander`)
        let (own, enemies, f) = (&self.world.own, &self.world.enemies, g.frame);
        self.joins.retain(|u, (e, end)| own.contains_key(u) && enemies.contains_key(e) && f <= *end);
        self.joins.extend(taken);
        self.out_of_aim.extend(out);
        self.quiet = quiet;
        self.strafe = strafe;
        for u in unback {
            self.reload_back.remove(&u);
        }
        self.reload_back.extend(backs);
        let members = &self.army.members;
        self.reload_back.retain(|u, _| members.contains(u));
        // hold fire or fire at will, sent only on a change (`fire_held`)
        self.fire_held.retain(|u| members.contains(u));
        for (u, hold) in fire {
            // (through the chain as any order: sent past it, the Ballista #14432 was ordered by no branch, v1a268 8:03)
            if !self.chain(g, u, "aim") {
                continue;
            }
            g.fire_state(u, if hold { 0 } else { 2 });
            if hold {
                self.fire_held.insert(u);
            } else {
                self.fire_held.remove(&u);
            }
            g.log(&format!("[ANV-FIRE] f={} u={u} {}", g.frame, if hold { "holds its fire: the blast costs us more than the foe" } else { "fires at will" }));
        }
        self.shots_fired(g, seen);
        // each unit's target, sent only when its pick changed: BAR's set-target holds through move and fight orders and
        // is dropped by the game only when the target dies or leaves sight and radar (`unit_target_on_the_move.lua`)
        for (u, e, note) in aims {
            if self.aim_unit(g, u, e, "aim") {
                self.ctr.aimed += 1;
                g.log(&note);
            }
        }
        // kept while ours lives and its target is in sight or radar (the commander's, given by `econ`, too)
        let (own, enemies) = (&self.world.own, &self.world.enemies);
        self.aim.retain(|u, e| own.contains_key(u) && enemies.get(e).is_some_and(|x| x.los || x.radar));
        // an aim's frame outlives the aim (its target may die first) until its hold is over
        let f = g.frame;
        self.aim_at.retain(|u, a| own.contains_key(u) && self.aim.contains_key(u) && *a <= f);
        // the units out of contact since the last look go back to the army's place: their sent place is forgotten, so
        // the army's next pass sends it again (`army_move`)
        let now: BTreeSet<i32> = steps.iter().map(|s| s.0).collect();
        for u in self.close.difference(&now) {
            self.army.slot.remove(u);
        }
        self.close = now;
        for (u, to, note) in steps {
            // walked, as the army's places are (a fight order keeps a moving unit from firing: army.rs form-up)
            // a step the hold refused is not under way: kept in `step_at`, the Pawn #1259's refused step at f=6600 read as
            // a walk at the next look, and it stood 204 from a Grunt with a reach of 180 (sim idle13, the idle stop at 3:42)
            let sent = match strike.get(&u) {
                Some(&e) => self.chase_unit(g, u, e, "micro"),
                None => self.army_move(g, u, to, "micro"),
            };
            if sent {
                self.ctr.stepped += 1;
                g.log(&note);
            } else {
                self.step_at.remove(&u);
            }
            // a unit micro has nothing for (its step refused, or where it stands already) and that carries no order is the
            // army's again at once: kept in contact, the army's rest skipped it (sim vc6 f=19470-19530, a Tick #1819, its
            // step walked out, no shot from there: the idle stop at 10:51)
            if !g.order_on_way(u) && g.unit_order_count(u) == 0 {
                self.close.remove(&u);
                self.army.slot.remove(&u);
                if self.army.members.contains(&u) {
                    self.army.rested.insert(u);
                }
            }
        }
        // whoever has nothing to do now is given work now, not at the army's next round up to a second later
        if !self.army.rested.is_empty() {
            self.army_rest(g);
        }
    }

    /// A blip is known by its speed, as a player reads a fast dot on radar as a raider (owner, 2026-12-01: "you can get
    /// the unit from it's speed on the radar"). A unit can't go faster than its def's top speed, and moves at it while it
    /// travels, so the fastest it was measured is read as the def whose top speed is the nearest at or above it: among
    /// what their faction makes in tier 1, else among every mobile def (none of tier 1 is that fast). A blip never
    /// measured moving stays unknown; one read by its weapon or seen keeps that def.
    fn read_blips(&mut self, g: &Game) {
        let ids: Vec<i32> = self
            .world
            .enemies
            .values()
            .filter(|e| !e.los && e.top > 0.0 && (e.def < 0 || e.by_speed))
            .map(|e| e.id)
            .collect();
        for id in ids {
            let (top, old, at) = (
                self.world.enemies[&id].top,
                self.world.enemies[&id].def,
                self.world.enemies[&id].pos,
            );
            // and only what can stand where the dot is: a dot on land is no ship (rs226 f=25575: two blips in BARb's base on land,
            // measured at 82, read as Riptides `corpship` - the slowest of their faction's defs that fast was a ship - and
            // their army read 2510 against a real 1755 at 15:00, our army on defend with `home_lost` from it)
            let ground = g.elevation(at.x, at.z);
            // constructors too: a dot is whatever moves that fast, and their constructors are on the map more than their
            // army early on (rs188: Construction Vehicles, top speed 51, measured at 51 and read as Lashers, 52, with
            // constructors left out; five of them made their army 995 against a real 235 at 9:00 and ours sat on defend)
            let fits =
                |d: &&crate::defs::Def| d.speed >= top && (ground < 0.0 || d.min_water <= 0.0);
            let pick = |set: &mut dyn Iterator<Item = &crate::defs::Def>| {
                set.filter(fits)
                    .min_by(|a, b| a.speed.total_cmp(&b.speed))
                    .map(|d| (d.id, d.health))
            };
            let guess = pick(
                &mut self
                    .their_t1
                    .iter()
                    .filter_map(|&i| self.defs.get(i))
                    .filter(|d| d.speed > 0.0),
            )
            .or_else(|| pick(&mut self.their_all.iter().filter_map(|&i| self.defs.get(i)).filter(|d| d.speed > 0.0)));
            let Some((def, hp)) = guess else { continue };
            if def != old {
                let name = self.def(def).map_or("?", |d| d.name.as_str()).to_string();
                let e = self.world.enemies.get_mut(&id).expect("listed above");
                // a dot read as a mover is no longer an armed building it may have been read as (`armed_static`)
                if crate::world::armed_static(&self.defs, e.def) {
                    self.world.armed_gen += 1;
                }
                e.def = def;
                e.hp = hp;
                e.hp_at = g.frame;
                e.by_speed = true;
                g.log(&format!(
                    "[ANV-HEARD] f={} blip #{id} at ({:.0},{:.0}) read as {} by its speed {top:.0}",
                    g.frame, e.pos.x, e.pos.z, name
                ));
            }
        }
    }

    /// What we see now: each finished unit of ours and its sight
    fn eyes(&self) -> Vec<(Vec3, f32)> {
        self.world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|d| (o.pos, d.los)))
            .filter(|x| x.1 > 0.0)
            .collect()
    }

    /// A hit from a shooter we don't see: if only buildings carry its weapon, a building of theirs stands within the
    /// weapon's reach of the hit, in ground we don't see (World::Ghost)
    fn hear_shot(&mut self, g: &Game, u: i32, weapon: i32, dir: Option<Vec3>) {
        let Some(q) = self.world.own.get(&u).map(|o| o.pos) else {
            return;
        };
        let carriers: Vec<&crate::defs::Def> = self
            .defs
            .all
            .iter()
            .filter(|d| d.weapons.iter().any(|w| w.id == weapon))
            .collect();
        if self.world.heard.insert(weapon) {
            // no unit fires it: a blast as a unit dies, its owner already gone (rs172 logged `carriers ` empty for
            // weapons 788 and 753 with no attacker), not a shooter in the dark
            let who = if carriers.is_empty() {
                "none: a death blast".to_string()
            } else {
                carriers
                    .iter()
                    .map(|d| format!("{}{}", d.name, if d.mobile { "(mobile)" } else { "" }))
                    .collect::<Vec<_>>()
                    .join(",")
            };
            g.log(&format!(
                "[ANV-HEARD] f={} unseen weapon {weapon} on #{u}: carriers {who}",
                g.frame
            ));
        }
        if carriers.is_empty() || carriers.iter().any(|d| d.mobile) {
            // a mobile shooter moves on: the unseen hits already count it where it struck (army.rs, econ.rs)
            return;
        }
        // the shot names the weapon, not which of its carriers fired it: the costliest is what the army has to beat
        // there (under-read, the army went in against nothing, rs132)
        let Some(d) = carriers.iter().max_by(|a, b| {
            a.value(self.defs.e_per_m)
                .total_cmp(&b.value(self.defs.e_per_m))
        }) else {
            return;
        };
        let range = d
            .weapons
            .iter()
            .filter(|w| w.id == weapon)
            .map(|w| w.range)
            .fold(0.0, f32::max);
        let (def, hp, size) = (d.id, d.health, d.xsize.max(1));
        // a carrier of it we already know within its reach of the hit is the one that fired: no second building stands in
        // the dark for it. Placed anyway, it was called gone at the next look (`update_ghosts`: one of that kind known in
        // reach) and placed again at the next hit, `corexp at ... / #-1000000 gone` 20 times in a minute, the enemy list
        // changed each time (the gate tape v1a35 in memory, 10:00: Exploiter #1729 seen at f=18052)
        if self.world.enemies.values().any(|e| e.id >= 0 && carriers.iter().any(|c| c.id == e.def) && e.pos.d2(&q) <= range) {
            return;
        }
        let f = g.frame;
        let eyes = self.eyes();
        // a cell a known one of that kind stands on (within its footprint) holds that one, not a second in the dark: kept
        // as a place, the next look read the known one there as the ghost found and took it away, and the next hit placed
        // it again, `corllt at (6295,832) cells=66 / #-1000000 gone` 14 times in minute 23 (the gate's game in memory,
        // f=42063-42527; `update_ghosts`' own test)
        let step_k = (size * 8) as f32;
        let taken: Vec<Vec3> =
            self.world.enemies.values().filter(|e| e.id >= 0 && e.def == def).map(|e| e.pos).collect();
        let free = |c: &Vec3| !taken.iter().any(|t| t.d2(c) <= step_k);
        // the shot's direction (`CEngineOutHandler::UnitDamaged` sends it seen or not, toward the shooter): a player sees
        // the shell's trail come from one side, so the gun stands on that line, within one footprint of it, out to its
        // reach - not anywhere on the disc. Spread over the disc, the ghost stood at its middle, 400 from the hit, while
        // the Punishers fired from 1,300 away: the army attacked the empty middle (6916,1378) for ten minutes under
        // their fire, 102 of ours killed by Punishers and 107 more by guns unseen (the gate's game in memory, 2026-12-11,
        // f=30041 `corpun at (7108,1120) ... from a hit at (6724,1248)`, theirs at (5572-5888,403-641))
        let flat = dir.map(|v| Vec3::new(v.x, 0.0, v.z)).filter(|v| v.x * v.x + v.z * v.z > 0.0);
        let on_ray = |c: &Vec3| {
            flat.is_none_or(|v| {
                let n = (v.x * v.x + v.z * v.z).sqrt();
                let (dx, dz) = (c.x - q.x, c.z - q.z);
                let along = (dx * v.x + dz * v.z) / n;
                let across = (dx * v.z - dz * v.x).abs() / n;
                along >= 0.0 && across <= step_k
            })
        };
        let at = self
            .world
            .ghosts
            .iter()
            .position(|h| h.weapon == weapon && h.cells.iter().any(|c| c.d2(&q) <= range));
        // each hit narrows the ghost to the cells every shot's line passes; a line that misses all of them (the engine
        // bends it by the radar error when the gun is out of sight, `GetErrorPos`) starts the ghost again from this hit
        let at = at.filter(|&i| self.world.ghosts[i].cells.iter().any(|c| c.d2(&q) <= range && free(c) && on_ray(c)));
        if let Some(i) = at.or_else(|| self.world.ghosts.iter().position(|h| h.weapon == weapon && h.cells.iter().any(|c| c.d2(&q) <= range))) {
            if at.is_none() {
                // restarted below from this hit's line: the old cells were all off it
                self.world.ghosts[i].cells.clear();
            }
        }
        let i = match at {
            Some(i) => {
                self.world.ghosts[i].cells.retain(|c| c.d2(&q) <= range && free(c) && on_ray(c));
                i
            }
            None => {
                // a building stands on its footprint's grid: the cells are that far apart (8 elmos a footprint square,
                // engine fact)
                let step = (size * 8) as f32;
                let cells = dark_cells(q, range, step, self.map, |c| free(c) && on_ray(c) && !eyes.iter().any(|(p, los)| p.d2(c) <= *los));
                if cells.is_empty() {
                    // nowhere left for a second one to stand: the known one fired
                    return;
                }
                let id = -1_000_000 - self.world.ghosts.len() as i32;
                self.world.ghosts.push(crate::world::Ghost {
                    id,
                    def,
                    weapon,
                    range,
                    cells,
                });
                self.world.ghosts.len() - 1
            }
        };
        let h = &self.world.ghosts[i];
        let Some(pos) = ghost_pos(&h.cells) else {
            return;
        };
        let (id, n) = (h.id, h.cells.len());
        let pos = Vec3::new(pos.x, g.elevation(pos.x, pos.z), pos.z);
        let known = self.world.enemies.contains_key(&id);
        if !known {
            self.world.enemy_gen += 1;
            self.world.armed_gen += 1;
        }
        let since = self.world.enemies.get(&id).map_or(f, |e| e.since);
        self.world.enemies.insert(
            id,
            crate::world::Enemy {
                id,
                def,
                pos,
                vel: Vec3::default(),
                seen: f,
                los: false,
                radar: false,
                building: false,
                hp,
                hp_at: f,
                top: 0.0,
                by_speed: false,
                team: -1,
                read: f,
                at: pos,
                since,
                course: None,
            },
        );
        if !known {
            g.log(&format!("[ANV-HEARD] f={f} {} at ({:.0},{:.0}) cells={n} from a hit at ({:.0},{:.0}) reach={range:.0}", self.def(def).map_or("?", |d| d.name.as_str()), pos.x, pos.z, q.x, q.z));
        }
    }

    /// Each tick: the ground looked at since takes cells off every ghost; a ghost that is now seen for what it is, or
    /// has nowhere left to stand, is gone
    /// - and off every place a gun that shot a frame of ours from the dark could stand (`frame_dark`)
    fn update_ghosts(&mut self, g: &Game) {
        let eyes = self.eyes();
        // an enemy we now know with a weapon of that reach, in its reach of the site, is the gun: from here the site is
        // held by where it is (`frame_killed`). Else each place our eyes cover is empty, and with none left the ground
        // is open again: it went, and we have looked
        let mut known = Vec::new();
        let (defs, enemies) = (&self.defs, &self.world.enemies);
        self.frame_dark.retain_mut(|x| {
            let gun = enemies.values().find(|e| {
                e.pos.d2(&x.at) <= x.reach
                    && defs.get(e.def).is_some_and(|d| d.weapons.iter().any(|w| w.range == x.reach))
            });
            if let Some(e) = gun {
                known.push((x.at, e.id));
                return false;
            }
            x.places.retain(|c| !eyes.iter().any(|(p, los)| p.d2(c) <= *los));
            if x.places.is_empty() {
                g.log(&format!("[ANV-DARK] f={} ({:.0},{:.0}) looked at: open", g.frame, x.at.x, x.at.z));
            }
            !x.places.is_empty()
        });
        for k in known {
            g.log(&format!("[ANV-DARK] f={} ({:.0},{:.0}) its gun is #{}", g.frame, k.0.x, k.0.z, k.1));
            if !self.frame_killed.contains(&k) {
                self.frame_killed.push(k);
            }
        }
        let mut gone = Vec::new();
        for h in self.world.ghosts.iter_mut() {
            h.cells
                .retain(|c| !eyes.iter().any(|(p, los)| p.d2(c) <= *los));
            // one of that kind known where the ghost can stand (a cell's own footprint off, the grid the cells were laid
            // on) is the ghost seen for what it is. Read as one within the weapon's range of any cell, a known tower up to
            // twice its range from the hit, which cannot have fired it, took the ghost away, and the next hit placed it
            // again: `corllt at ... / #-1000001 gone` 14 times in minute 8 (v1a44, the hit's own test in `hear_shot` is
            // the range from the hit)
            let step = self.defs.get(h.def).map_or(0.0, |d| (d.xsize.max(1) * 8) as f32);
            let found = self.world.enemies.values().any(|e| {
                e.id >= 0 && e.def == h.def && h.cells.iter().any(|c| c.d2(&e.pos) <= step)
            });
            match ghost_pos(&h.cells).filter(|_| !found) {
                Some(p) => {
                    if let Some(e) = self.world.enemies.get_mut(&h.id) {
                        e.pos = Vec3::new(p.x, g.elevation(p.x, p.z), p.z);
                    }
                }
                None => gone.push(h.id),
            }
        }
        for id in gone {
            self.world.enemies.remove(&id);
            self.landed.remove(&id);
            self.army.last_hit.remove(&id);
            // the ground a guessed building was held to take is free again
            g.falls(id);
            self.world.enemy_gen += 1;
            self.world.armed_gen += 1;
            self.world.ghosts.retain(|h| h.id != id);
            g.log(&format!("[ANV-HEARD] f={} #{id} gone", g.frame));
        }
    }

    /// The remark on an enemy `e` killed, if it is one worth saying (`Remarks::killed`): a big one of ours, or the commander
    /// that ends the game. Ours when we shot off most of its health (`landed`). One that can turn into its next form and that
    /// we did not kill has only done that. A decoy commander shows as the commander until it dies, to us as to a player, and
    /// is told as one
    fn kill_said(&self, g: &Game, e: i32) {
        let Some(x) = self.world.enemies.get(&e) else { return };
        let Some(d) = self.def(x.def) else { return };
        let hit: f32 = self.landed.get(&e).map_or(0.0, |on| on.iter().map(|x| x.1).sum());
        let ours = 2.0 * hit > d.health;
        if d.commander && !ours && d.params.contains_key("evolution_target") {
            return;
        }
        let theirs = self.setup.team_ally.values().filter(|&&a| a != g.ally).count().max(1);
        let line = self.remarks.borrow_mut().killed(remarks::Kill {
            name: &d.human,
            value: d.value(self.defs.e_per_m),
            ours,
            commander: d.commander,
            ends_at: self.com_ends().then_some(theirs),
            com_value: self.def(self.our_com).map_or(f32::INFINITY, |c| c.value(self.defs.e_per_m)),
        });
        if let Some(line) = line {
            self.chat(g, g.frame, Hear::All, &line);
        }
    }

    /// An enemy `e` killed: wrecks changed (`wreck_gen`), a raider a post was sent against or one that hit ours counted
    /// killed (`post_book`, `hit_book`), and a raid party's target extractor killed is logged with its nearest member
    pub fn on_enemy_destroyed(&mut self, g: &Game, e: i32) {
        self.wreck_gen += 1;
        // a kill of ours, where and when, so each fight's forecast is closed with what it took there
        // (`tools/fight_close.py`): only our losses were said, the fight's other side was nowhere (25c4433; lost in the
        // reset of 12-19, eb31df2)
        if let Some(x) = self.world.enemies.get(&e) {
            if let Some(d) = self.def(x.def) {
                g.log(&format!("[ANV] killed {} t={}s at=({:.0},{:.0}) f={} u={e}", d.name, g.frame / FPS as i32, x.pos.x, x.pos.z, g.frame));
            }
        }
        self.kill_said(g, e);
        // (one that only turned into its next form stands again as that: known, it is no dead one, `their_com_takes`)
        if let Some(x) = self.world.enemies.get(&e).filter(|x| x.team >= 0 && self.def(x.def).is_some_and(|d| d.commander)) {
            self.coms_dead.insert(x.team);
        }
        // the kill of a hunter, booked to its hunt (`hunt_shares`)
        let v = self.world.enemies.get(&e).and_then(|x| self.def(x.def)).map_or(0.0, |d| d.value(self.defs.e_per_m));
        self.army.hunt_killed(e, v);
        // the kill of a goal's party, booked to the goal (its buildings are booked as they fall, `raid_fell`)
        if let Some(at) = self.world.enemies.get(&e).filter(|x| self.def(x.def).is_some_and(|d| d.is_armed())).map(|x| x.pos) {
            let own = self.army.raid.keys().filter_map(|u| self.world.own.get(u)).map(|o| (o.def, o.pos));
            let all: Vec<(Vec3, f32)> =
                own.chain(self.army.raid_allies.values().copied()).filter_map(|(d, p)| Some((p, self.def(d)?.range_ground))).collect();
            self.army.raid_killed(at, v, all.into_iter());
        }
        // its metal destroyed, shared among our kinds by the damage each landed on it (`team::traded`)
        if let Some(on) = self.landed.remove(&e) {
            let vd = self.world.enemies.get(&e).map_or(-1, |x| x.def);
            if let Some((m, health)) = self.def(vd).map(|v| (v.value(self.defs.e_per_m), v.health)) {
                for (k, part) in army::kill_shares(&on, health) {
                    if self.def(k).is_some_and(army::fights) {
                        team::traded(self.ally, k, vd, m * part, 0.0);
                        self.army.fought_took += m * part;
                    }
                }
            }
        }
        // a runner dead runs no more (`ran`)
        self.ran.remove(&e);
        // a gun of theirs less may open a look to an eye that waits for one (`eye_wait`)
        for u in std::mem::take(&mut self.army.eye_waits) {
            self.due.push(Due::EyeIdle(u));
        }
        // a raider a post was sent against, killed (`post_book`)
        if let Some(k) = self.world.enemies.get(&e).map(|x| x.def) {
            if let Some(b) = self.post_book.borrow_mut().get_mut(&k) {
                if b.0.contains(&e) {
                    b.1 += 1.0;
                }
            }
        }
        if self.raiders_hit.killed(e) {
            self.raid_visits.0.retain(|x| x.0 != e);
            self.tower_gen += 1;
            self.raid_gen += 1;
            g.log(&format!(
                "[ANV-HITB] f={} #{e} killed: raiders that hit ours={:.0} stopped={:.0} live={}",
                g.frame, self.raiders_hit.came, self.raiders_hit.stopped, self.raiders_hit.live.len()
            ));
        }
        // the raiding party's extractor destroyed: what the party is for, told with how near its nearest member stood
        // (a party's end said only that the extractor was gone from what we know, killed or not: sim raid01)
        let party = |at: Vec3| self.army.goals().find(|p| p.raid_open.is_some() && p.raid_at.d2(&at) <= 1.0);
        if let Some((x, p)) = self.world.enemies.get(&e).and_then(|x| Some((x, party(x.pos)?))) {
            let near = p
                .raid
                .keys()
                .filter_map(|u| self.world.own.get(u))
                .map(|o| o.pos.d2(&x.pos))
                .fold(f32::INFINITY, f32::min);
            g.log(&format!(
                "[ANV-RAIDP] f={} killed #{e} {} at ({:.0},{:.0}): the nearest member {near:.0} off",
                g.frame,
                self.def(x.def).map_or("?", |d| d.name.as_str()),
                x.pos.x,
                x.pos.z
            ));
        }
        g.falls(e);
        if let Some((at, d)) = self
            .world
            .enemies
            .get(&e)
            .and_then(|x| self.def(x.def).filter(|d| !d.mobile).map(|d| (x.pos, d)))
        {
            // a building of theirs gone frees its ground (by its def: `x.building` is a frame still going up, and read so
            // every Instigator and Halberd killed as a frame sent the raid paths about the fight back to the engine, 1,661
            // and 461 of the cuts in sim self141 11:00-13:00, while their finished buildings destroyed freed nothing)
            self.forget_ground(at, d, None, true);
            self.no_reach.clear();
            self.pens.clear();
        }
        // a launcher of a nuke that landed killed: the blasts known are its (`nuked`)
        if let Some(d) = self.world.enemies.get(&e).filter(|x| x.id >= 0).and_then(|x| self.defs.get(x.def)) {
            for w in d.weapons.iter().chain(d.dgun.iter()) {
                self.nuked.remove(&w.id);
            }
        }
        self.world.enemy_destroyed(&self.defs, e, g.frame);
    }
}

/// A frame of ours shot down by a gun we did not see: its site, the gun's reach, and the places it can stand
pub struct FrameDark {
    pub at: Vec3,
    pub reach: f32,
    /// along the shot's line, from the nearest it can be unseen (`Own::heard`: the hit unit's sight) to its reach, one
    /// every such sight: what a look at one place covers
    pub places: Vec<Vec3>,
}

impl FrameDark {
    /// From the site, the nearest place the shot can have come from and the weapon's reach: the line through both
    fn new(at: Vec3, src: Vec3, reach: f32) -> Self {
        let step = src.d2(&at);
        let mut places = vec![src];
        if step > 0.0 {
            let on = |r: f32| Vec3::new(at.x + (src.x - at.x) / step * r, src.y, at.z + (src.z - at.z) / step * r);
            let mut r = step + step;
            while r < reach {
                places.push(on(r));
                r += step;
            }
            if step < reach {
                places.push(on(reach));
            }
        }
        FrameDark { at, reach, places }
    }

    /// Whether the gun reaches `pos` (give or take `half`, the building's) wherever of its places it stands
    pub fn holds(&self, pos: &Vec3, half: f32) -> bool {
        self.at.d2(pos) <= half || self.places.iter().all(|p| p.d2(pos) <= self.reach + half)
    }
}

/// The places a building that fired at `q` from within `range` can stand, `step` apart, on the map (`map`, its width and depth) and by `ok`.
/// An Apocalypse reaches 72,000: looked for past the edge too, its ghost stood at (33617,22821) on a map of 12,288 by 8,192 (v1a274 83:52), at
/// (38467,-3615) in v1a66, and the army had nothing to go for; and each such search went over some five million places
fn dark_cells(q: Vec3, range: f32, step: f32, map: (f32, f32), ok: impl Fn(&Vec3) -> bool) -> Vec<Vec3> {
    let span = |at: f32, end: f32| ((-range).max(-at) / step).ceil() as i32..=(range.min(end - at) / step).floor() as i32;
    span(q.x, map.0)
        .flat_map(|ix| span(q.z, map.1).map(move |iz| Vec3::new(q.x + ix as f32 * step, 0.0, q.z + iz as f32 * step)))
        .filter(|c| c.d2(&q) <= range && ok(c))
        .collect()
}

/// Where a ghost stands as one point: the cell of its set nearest the set's middle (the middle itself can lie in ground
/// we see, when the set is split around it)
fn ghost_pos(cells: &[Vec3]) -> Option<Vec3> {
    if cells.is_empty() {
        return None;
    }
    let n = cells.len() as f32;
    let m = Vec3::new(
        cells.iter().map(|c| c.x).sum::<f32>() / n,
        0.0,
        cells.iter().map(|c| c.z).sum::<f32>() / n,
    );
    cells
        .iter()
        .min_by(|a, b| a.d2(&m).total_cmp(&b.d2(&m)))
        .copied()
}

/// The name a branch is logged by (`[ANV-CHAIN]`)
pub fn branch_name(b: Branch) -> &'static str {
    match b {
        Branch::None => "none",
        Branch::Economy => "economy",
        Branch::Production => "production",
        Branch::Army => "army",
        Branch::Scouting => "scouting",
    }
}

/// A gun of theirs on one of ours in a fight: its fire on it, and the seconds from now it has it in reach
#[derive(Clone, Copy)]
pub struct Gun {
    pub id: i32,
    pub dps: f32,
    pub from: f32,
    pub to: f32,
}

/// The seconds a gun at `gun` with `reach` has one of ours in reach that chases a foe walking at `led` a second: ours fires
/// from `to` were it there now, comes to its firing place after `w`, and goes on with the foe. One in reach on arrival has
/// it from `enters`, as in a fight that stands (`led` nothing: from then on, or never); one it is led to, from there on; one
/// it is led past, until then. None for a gun it never comes under
pub fn fire_on_chase(to: Vec3, led: (f32, f32), w: f32, enters: f32, gun: Vec3, reach: f32) -> Option<(f32, f32)> {
    let off = gun.d2(&to);
    let a = led.0 * led.0 + led.1 * led.1;
    if a <= 0.0 {
        return (off <= reach).then_some((enters, f32::INFINITY));
    }
    // (one that never comes to its firing place is still led from where it enters the foe's reach)
    let w = if w.is_finite() { w } else { enters };
    let b = (to.x - gun.x) * led.0 + (to.z - gun.z) * led.1;
    let root = (b * b - a * (off * off - reach * reach)).max(0.0).sqrt();
    let (first, last) = ((-b - root) / a, (-b + root) / a);
    (root > 0.0 && last > w).then_some((if first <= w { enters } else { first }, last))
}

/// Whether a dead Commander of ours, our last, lost our side the game and wasn't only turned into its next form: it was `killed` by
/// somebody we know or can't `turn` at all (a blast names no killer), and nobody of our side plays on (`last`, `com_last`). An ally in the
/// start setup counted as one who plays on until 2026-12-30, so no team game ever ended with our "gg" (the owner's 4v4 of that night, 29:27)
pub(crate) fn falls_for_good(killed: bool, turns: bool, last: bool) -> bool {
    last && (killed || !turns)
}

/// Whether our own Commander's death is our game's end: under `own_com` always, under `com` (BAR's default) where no
/// ally's Commander lives, else never
pub(crate) fn com_is_all(deathmode: Option<&str>, allys_alive: bool) -> bool {
    match deathmode {
        Some("own_com") => true,
        None | Some("com") => !allys_alive,
        _ => false,
    }
}

/// What falls with the Commander of `team`, in a game where a side falls with its last one: (its side, the game), from
/// the sides (`team_ally`), ours (`ally`) and who is `out`. Of an unknown player (-1): their one side's while there is one
pub(crate) fn com_takes(
    team: i32,
    ally: i32,
    team_ally: &std::collections::HashMap<i32, i32, impl std::hash::BuildHasher>,
    out: impl Fn(i32) -> bool,
) -> (bool, bool) {
    let left: Vec<(i32, i32)> = team_ally.iter().map(|(&t, &a)| (t, a)).filter(|&(t, a)| a != ally && t != team && !out(t)).collect();
    // (an unknown one is itself among those left)
    let others = if team_ally.contains_key(&team) { left.len() } else { left.len().saturating_sub(1) };
    let side = team_ally.get(&team).copied();
    let mates = left.iter().filter(|x| side.is_none_or(|s| x.1 == s)).count();
    (others == 0 || side.is_some() && mates == 0, others == 0)
}

/// The fire already on foe `eid` (`given` a second) of units that are not `members` of the fight worked out
fn fire_beside(given: f32, by: &BTreeMap<i32, (i32, f32)>, eid: i32, members: impl Iterator<Item = i32>) -> f32 {
    let own: f32 = members.filter_map(|u| by.get(&u)).filter(|x| x.0 == eid).map(|x| x.1).sum();
    (given - own).max(0.0)
}

/// The health one of ours has: as read, or its kind's where it was never read
fn health_now(hp: f32, full: f32) -> f32 {
    if hp > 0.0 { hp } else { full.max(1.0) }
}

/// One of ours coming into a fight, for `come_as_they_walk`: seconds from now to its first shot and to its entry into
/// the foe's reach, its fire on the target, the members of the clump its guns reach from its firing place with its fire
/// on each, in the order it shoots them, the fire of the guns that reach where it stands on it, its health and its worth;
/// `until`, set by the fight, the second its fire ends (its death, or the last member it reaches fallen; infinite when it
/// fires to the end), and `dealt`, the damage it is forecast to give, so each unit's forecast is closed against what it
/// dealt (`[ANV-JOIN]`, `tools/join_close.py`)
pub struct Comer {
    pub id: i32,
    pub fires: f32,
    pub enters: f32,
    pub fire: f32,
    pub aims: Vec<(usize, f32)>,
    pub guns: Vec<Gun>,
    pub health: f32,
    pub worth: f32,
    pub until: f32,
    pub dealt: f32,
}

/// A fight played in the order our units come: each member of the clump (`members`, their health; the target first,
/// already under `given` fire) loses the fire of every one of ours shooting it, each of ours on the first member of its
/// own list still standing, from its first shot; one whose members are all down fires no more, and the clump falls with
/// its last member. Each of its guns puts its fire on the first of ours in its own reach until that one dies (whoever
/// entered first), then the next, apart from the others. Played as if all the guns shot one of ours at a time, the
/// forecast saw 561 of ours die in their fights and 1,196 did, 493 of the rest by the clump's own guns (sim jq, 4 seeds).
/// Played as if every one of ours shot the whole clump to its fall, one in reach of a single member went on firing on
/// paper after that one died, at a pool it could not reach; per unit-second ours dealt 0.42 of their forecast (sim jy, 4
/// seeds, `secclose`). Returns the
/// seconds until the clump falls (infinite when ours all die first or none reaches what stands) and the worth of ours
/// lost by then, counted in part for one hurt and alive. Each step is one event (a shot begun, an entry, a death, a
/// member's fall), sorted once
pub fn come_as_they_walk(c: &mut [Comer], members: &[f32], given: f32) -> (f32, f32) {
    let n = c.len();
    let m = members.len();
    c.iter_mut().for_each(|x| {
        x.until = f32::INFINITY;
        x.dealt = 0.0;
    });
    let mut by_fire: Vec<usize> = (0..n).collect();
    by_fire.sort_by(|&a, &b| c[a].fires.total_cmp(&c[b].fires));
    // each gun with the ones of ours it reaches, in the order they enter, and its fire on each; it shoots the first of
    // them alive and in, apart from the others (`aim` below)
    let mut by_gun: BTreeMap<i32, Vec<(usize, Gun)>> = BTreeMap::new();
    for (i, x) in c.iter().enumerate() {
        for &g in x.guns.iter().filter(|g| g.dps > 0.0) {
            by_gun.entry(g.id).or_default().push((i, g));
        }
    }
    // (every second one of ours comes into a gun's reach or leaves it)
    let mut entries: Vec<f32> = by_gun.values().flatten().flat_map(|(_, g)| [g.from, g.to]).filter(|t| t.is_finite()).collect();
    entries.sort_by(f32::total_cmp);
    entries.dedup();
    let mut guns: Vec<(Vec<(usize, Gun)>, usize)> = by_gun
        .into_values()
        .map(|mut v| {
            v.sort_by(|a, b| a.1.from.total_cmp(&b.1.from));
            (v, 0)
        })
        .collect();
    let (mut now, mut lost) = (0.0f32, 0.0f32);
    let mut left: Vec<f32> = members.to_vec();
    let mut fallen = vec![false; m];
    let mut down = 0usize;
    let mut health: Vec<f32> = c.iter().map(|x| x.health).collect();
    let mut dead = vec![false; n];
    let mut firing = vec![false; n];
    // (where each of ours is in its own list of members: the first still standing)
    let mut at = vec![0usize; n];
    let (mut nf, mut ne, mut gone) = (0usize, 0usize, 0usize);
    let mut aimed: Vec<(usize, f32)> = Vec::with_capacity(guns.len());
    let mut on: Vec<f32> = vec![0.0; m];
    loop {
        if gone >= n || m == 0 {
            return (f32::INFINITY, lost);
        }
        // (aim: every gun on the first of its list still alive, once that one is in its reach)
        aimed.clear();
        for (v, p) in guns.iter_mut() {
            while *p < v.len() && dead[v[*p].0] {
                *p += 1;
            }
            let first = v[*p..].iter().take_while(|(_, g)| g.from <= now).find(|(i, g)| !dead[*i] && now < g.to);
            if let Some((i, d)) = first.map(|&(i, g)| (i, g.dps)) {
                match aimed.iter_mut().find(|(j, _)| *j == i) {
                    Some(a) => a.1 += d,
                    None => aimed.push((i, d)),
                }
            }
        }
        // (and ours: each firing one on the first member of its own still standing; the fire from outside on the target)
        on.iter_mut().for_each(|x| *x = 0.0);
        if !fallen[0] {
            on[0] = given;
        }
        for i in 0..n {
            while at[i] < c[i].aims.len() && fallen[c[i].aims[at[i]].0] {
                at[i] += 1;
            }
            if firing[i] && !dead[i] {
                if let Some(&(k, d)) = c[i].aims.get(at[i]) {
                    on[k] += d;
                }
            }
        }
        let t_fire = if nf < n { c[by_fire[nf]].fires } else { f32::INFINITY };
        let t_enter = if ne < entries.len() { entries[ne] } else { f32::INFINITY };
        let (t_death, who) = aimed.iter().map(|&(i, d)| (now + health[i] / d, i)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((f32::INFINITY, n));
        let (t_fall, which) = (0..m)
            .filter(|&k| !fallen[k] && on[k] > 0.0)
            .map(|k| (now + left[k] / on[k], k))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((f32::INFINITY, m));
        let next = t_fire.min(t_enter).min(t_death).min(t_fall);
        if !next.is_finite() {
            return (f32::INFINITY, lost);
        }
        let dt = next - now;
        for k in 0..m {
            left[k] -= on[k] * dt;
        }
        for i in 0..n {
            if firing[i] && !dead[i] {
                if let Some(&(_, d)) = c[i].aims.get(at[i]) {
                    c[i].dealt += d * dt;
                }
            }
        }
        for &(i, d) in &aimed {
            let hit = (d * dt).min(health[i]);
            health[i] -= hit;
            lost += c[i].worth * hit / c[i].health;
        }
        now = next;
        if t_fall <= next {
            fallen[which] = true;
            down += 1;
            if down >= m {
                return (now, lost);
            }
            // (one of ours whose every member is down has nothing left in reach: its fire ends here)
            for i in 0..n {
                if !dead[i] && c[i].until.is_infinite() && c[i].aims.iter().all(|&(k, _)| fallen[k]) {
                    c[i].until = now;
                }
            }
        } else if t_death <= next {
            dead[who] = true;
            gone += 1;
            c[who].until = c[who].until.min(now);
        } else if t_fire <= next {
            let i = by_fire[nf];
            nf += 1;
            if !dead[i] {
                firing[i] = true;
            }
        } else {
            ne += 1;
        }
    }
}

/// What a unit loses when its task `by`, worth `v`, is put off `secs` of the horizon `h`: a job of the economy earns its worth
/// over the horizon and is resumed after, so it loses that share of it. Any other task is for now (a walk out of fire, a
/// rescue before the building falls): put off, it is lost whole
pub(crate) fn put_off(by: &str, v: f32, secs: f32, h: f32) -> f32 {
    if by == "job" && v > 0.0 {
        v * (secs / h.max(1.0 / FPS)).min(1.0)
    } else {
        v
    }
}

/// What the commander's own safety loses when it waits for one D-gun shot: the share `hurt` of its health the foes that reach it
/// take meanwhile, of its worth `com_v`, or the `game` where they take all of it. The walk goes on after the shot, a second later.
/// Put off, it was read as lost whole (`put_off`), so no shot was ever worth it: 129 refused in ten games. v1a245 5:38: five shots
/// worth 7,400 in a row at 714 health and 122 damage a second, dead five seconds later and the game with it; v1a251 5:28: a Thug
/// 249 off with 975 energy in store, the shot 634 against `safe v=9445`. That Commander never fired.
/// Only one that `walks` loses it: in its own fight it stands under that fire whether it shoots or not, and the shot is part of the
/// fight (sim tn_251_shot f=7665-7785: the fight kept at 287, 339 and 406 against a shot worth 254)
fn fire_waits(walks: bool, hurt: f32, com_v: f32, game: f32) -> f32 {
    match (walks, hurt >= 1.0) {
        (false, _) => 0.0,
        (true, true) => game,
        (true, false) => hurt * com_v,
    }
}

/// How long a rescue keeps its builder from its job: the walk there, the fight and the walk back, the time its own cost is
/// charged for. Taken as for good (`take`), the rescue had to be worth more than the whole job it interrupts: the
/// commander kept a job worth 9663 against a rescue worth 4185, then 3950, at every look from 2:47 to 2:51 while a Grunt
/// shot our building (owner's game 2026-12-23, f=5010-5115)
pub(crate) fn rescue_secs(t_go: f32, t_fight: f32) -> f32 {
    2.0 * t_go + t_fight
}

/// A foe that fires on our commander: how long the commander's other weapons need to kill it, its damage a second on the
/// commander, the share of its health one D-gun shot takes, and whether the shot weighed takes it
#[derive(Clone, Copy)]
pub(crate) struct ComFoe {
    pub secs: f32,
    pub dps: f32,
    pub shot: f32,
    pub hit: bool,
}

/// Where a thing at `at` moving `v` a frame is `frames` later
fn moved_on(at: Vec3, v: Vec3, frames: f32) -> Vec3 {
    Vec3::new(at.x + v.x * frames, at.y, at.z + v.z * frames)
}

/// The line one D-gun shot runs along: from the commander through its foe, on to the weapon's reach
struct ShotLine {
    from: Vec3,
    to: Vec3,
    range: f32,
}

impl ShotLine {
    /// How far `q` lies off the line, and how far along it the shot passes nearest to it
    fn off(&self, q: Vec3) -> (f32, f32) {
        let (dx, dz) = (self.to.x - self.from.x, self.to.z - self.from.z);
        let len = (dx * dx + dz * dz).sqrt().max(f32::EPSILON);
        let (ux, uz) = (dx / len, dz / len);
        let t = ((q.x - self.from.x) * ux + (q.z - self.from.z) * uz).clamp(0.0, self.range);
        ((self.from.x + ux * t - q.x).hypot(self.from.z + uz * t - q.z), t)
    }

    /// Whether the shot takes a thing at `p` moving `v` a frame, touched within `r` of its middle: where it stands, where it
    /// has walked when the shot passes, or at the commander's own body (`muzzle`). `speed` is the shot's, a second
    fn takes(&self, p: Vec3, v: Vec3, r: f32, muzzle: f32, speed: f32) -> bool {
        let (off, t) = self.off(p);
        // along: a shot's flight, through the air
        let frames = t / speed.max(f32::EPSILON) * FPS;
        off <= r || p.d2(&self.from) <= r + muzzle || self.off(moved_on(p, v, frames)).0 <= r
    }
}

/// The lines of a shot that leaves between this look and the next: the commander and the foe where they are (`.0`) and where
/// they will be (`.1`). None where the foe is out of reach at either: the commander would walk after it, and only the shot
/// is weighed, not the walk (v1a170 f=7260: the Pawn 258 off and running on)
fn shot_lines(com: (Vec3, Vec3), foe: (Vec3, Vec3), range: f32) -> Option<[ShotLine; 2]> {
    if foe.0.d2(&com.0) > range || foe.1.d2(&com.1) > range {
        return None;
    }
    Some([ShotLine { from: com.0, to: foe.0, range }, ShotLine { from: com.1, to: foe.1, range }])
}

/// What a D-gun shot saves of our commander, in metal: what the fight against all the foes on it costs without the shot,
/// less what it costs with it. A commander that beats them loses its own worth by the share of its hp spent; one that
/// doesn't loses the game, as the posts price a raider at it (army.rs, `lost`). Where one shot doesn't turn a lost fight it
/// is worth its share of the fire, if the shots the store still pays for (`more`, one a `reload`) win it together, and
/// nothing if they don't: the commander is lost with it or without.
/// Each foe's share of the hp was that share of the whole game before, whatever the fight's end: a Centurion taking a
/// tenth of the hp read 2,062 and paid for ten Construction Bots on the line, seven of which died to the shot (v1a88
/// f=31320, `gain=2307 ours=1502`); three Blitzes the laser was beating read 2,504 (f=13380)
pub(crate) fn dgun_saves(foes: &[ComFoe], hp: f32, com_v: f32, game: f32, more: usize, reload: f32) -> f32 {
    // the hp lost till all are killed one after another from `t` on, the most fire for the time it takes first
    let hurt = |mut left: Vec<(f32, f32)>, mut t: f32| -> f32 {
        left.sort_by(|a, b| (b.1 * a.0).total_cmp(&(a.1 * b.0)));
        left.iter().map(|(secs, dps)| { t += secs; dps * t }).sum()
    };
    let was = hurt(foes.iter().map(|q| (q.secs, q.dps)).collect(), 0.0);
    let after: Vec<ComFoe> =
        foes.iter().map(|q| ComFoe { secs: if q.hit { q.secs * (1.0 - q.shot) } else { q.secs }, ..*q }).filter(|q| q.secs > 0.0).collect();
    let with = hurt(after.iter().map(|q| (q.secs, q.dps)).collect(), 0.0);
    let loss = |x: f32| if x < hp { com_v * x / hp } else { game };
    if with < hp {
        return (loss(was) - loss(with)).max(0.0);
    }
    // the shots still paid for, at the most fire first, all that are left firing meanwhile; then the laser on the rest
    let mut rest = after;
    rest.sort_by(|a, b| b.dps.total_cmp(&a.dps));
    let mut spent = 0.0;
    let shots = more.min(rest.len());
    for i in 0..shots {
        spent += reload * rest[i..].iter().map(|q| q.dps).sum::<f32>();
        rest[i].secs *= 1.0 - rest[i].shot;
    }
    let end = spent + hurt(rest.iter().filter(|q| q.secs > 0.0).map(|q| (q.secs, q.dps)).collect(), 0.0);
    if end < hp { game * (1.0 - with / was.max(f32::EPSILON)).max(0.0) } else { 0.0 }
}

/// What a D-gun shot is worth in metal, and what it costs us of ours: the gain (their metal killed, the commander saved),
/// less each of ours it catches as (share of it the shot takes, its price, the metal a second it brings), less the energy.
/// An extractor is lost with its metal over the horizon `h`, as the raids price it (`building_worth`). At its bare price
/// our last one read 59 of the 3,339 it was worth, and was shot with a Solar for three Blitzes the commander's laser was
/// beating (v1a88 f=13380, `ours=461`)
pub(crate) fn dgun_worth(gain: f32, ours: &[(f32, f32, f32)], h: f32, cost: f32) -> (f32, f32) {
    let lost: f32 = ours.iter().map(|&(share, price, brings)| share * (price + brings * h)).sum();
    (gain - lost - cost, lost)
}

/// What losing the lab `hit` takes from us: what `labs` make of our income together (`output`), less what the others make
/// of it without that one. The only lab loses all of it, one of two alike nothing beyond its cost. Over the whole
/// horizon, as an extractor's metal: of the labs our own Commanders shot in v1a102-113 none was built again there
pub(crate) fn lab_brings(labs: &[(i32, Vec3)], hit: (i32, Vec3), output: impl Fn(&[(i32, Vec3)]) -> f32) -> f32 {
    let rest: Vec<(i32, Vec3)> = labs.iter().filter(|l| l.0 != hit.0 || l.1.d2(&hit.1) > 1.0).copied().collect();
    (output(labs) - output(&rest)).max(0.0)
}

#[cfg(test)]
mod dgun_tests {
    use super::{dgun_saves, dgun_worth, lab_brings, moved_on, shot_lines, ComFoe, Vec3};

    /// v1a170 f=7260-7308: the Pawn runs west at (840,745), the Commander steps after it from (938,506), and our only Vehicle
    /// Plant at (816,544) comes between them: off the line at the order, on it when the shot left. The opposite: a foe
    /// standing still in reach keeps its shot, and the plant beside that line is not on it
    #[test]
    fn a_waiting_shot_is_weighed_where_its_line_has_turned_to() {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let still = Vec3::default();
        let (plant, body) = (at(816.0, 544.0), 60.0);
        let on_plant = |com: (Vec3, Vec3), foe: (Vec3, Vec3)| {
            shot_lines(com, foe, 300.0).map(|ls| ls.iter().any(|l| l.takes(plant, still, body, 20.0, 300.0)))
        };
        let first = (at(938.0, 506.0), at(840.0, 745.0));
        assert_eq!(on_plant((first.0, first.0), (first.1, first.1)), Some(false));
        // three looks later (f=7305), three quarters of the Pawn's way of 60 frames to (689,687) walked
        let run = at((689.0 - 840.0) / 60.0, (687.0 - 745.0) / 60.0);
        let (com, foe) = (at(955.0, 546.0), moved_on(first.1, run, 45.0));
        let reached = |com: Vec3, foe: Vec3| on_plant((com, com), (foe, moved_on(foe, run, 15.0)));
        assert_ne!(reached(com, foe), Some(false), "the plant stands on the line or the Pawn is out of reach");
        assert_eq!(on_plant((com, com), (at(720.0, 600.0), at(700.0, 590.0))), Some(true));
        // a foe that runs out of reach before the shot can leave is not shot at
        assert_eq!(on_plant((com, com), (at(954.0, 830.0), at(954.0, 860.0))), None);
    }

    /// v1a112 f=18075: a Grunt worth 800 to shoot, our only Vehicle Plant (617) on the line, 9.8 metal a second coming in.
    /// The shot is not fired; it is with a second plant beside it, and to save a Commander worth far more
    #[test]
    fn our_only_lab_is_not_shot_for_one_grunt() {
        let at = |x: f32| Vec3::new(x, 0.0, 2848.0);
        let made = |ls: &[(i32, Vec3)]| if ls.is_empty() { 0.0 } else { 9.8 * 900.0 };
        let shot = |gain: f32, labs: &[(i32, Vec3)]| {
            dgun_worth(gain, &[(1.0, 617.0, lab_brings(labs, (1, at(3534.0)), made) / 900.0)], 900.0, COST).0
        };
        assert!(shot(800.0, &[(1, at(3534.0))]) < 0.0);
        assert!(shot(800.0, &[(1, at(3534.0)), (1, at(3800.0))]) > 0.0);
        assert!(shot(75443.0, &[(1, at(3534.0))]) > 0.0);
    }

    /// A foe of `hp` under the commander's laser (187.5 a second on land), which one shot kills
    fn foe(hp: f32, dps: f32, hit: bool) -> ComFoe {
        ComFoe { secs: hp / 187.5, dps, shot: 1.0, hit }
    }
    /// The commander's own worth, and the D-gun's reload and energy cost in metal, as in v1a88
    const COM: f32 = 3148.0;
    const RELOAD: f32 = 0.9;
    const COST: f32 = 9.0;

    /// v1a88 f=13380: four Blitzes on the commander at 3552 hp, three on the line with our last extractor (59 metal, 2.3 a
    /// second over 1429 s) and a Solar. It was fired and killed both of ours
    #[test]
    fn our_extractor_is_not_shot_for_blitzes_the_laser_beats() {
        let foes = [foe(673.0, 90.0, true), foe(729.0, 90.0, true), foe(748.0, 90.0, true), foe(743.0, 90.0, false)];
        let gain = 3.0 * 126.0 + dgun_saves(&foes, 3552.0, COM, 17811.0, 2, RELOAD);
        assert!(dgun_worth(gain, &[(1.0, 59.0, 2.3), (1.0, 150.0, 0.0)], 1429.0, COST).0 < 0.0);
    }

    /// v1a88 f=31320: ten foes on the commander at 3740 hp, one Centurion of 323 metal on the line with ten Construction
    /// Bots at 150. It was fired, and seven of the bots died to it. The energy held paid for two more shots
    #[test]
    fn ten_builders_are_not_shot_for_one_centurion() {
        let mut foes = vec![foe(1432.0, 100.0, true), foe(1402.0, 300.0, false)];
        foes.extend([(730.0, 41.0), (742.0, 41.0), (1252.0, 74.0), (1247.0, 74.0)].map(|(h, d)| foe(h, d, false)));
        foes.extend([1009.0, 1019.0, 1029.0, 1009.0].map(|h| foe(h, 60.0, false)));
        let gain = 323.0 + dgun_saves(&foes, 3740.0, COM, 20901.0, 2, RELOAD);
        assert!(dgun_worth(gain, &[(1.0, 150.0, 0.0); 10], 1335.0, COST).0 < 0.0);
        // and one that beats a lone Centurion loses only the hp it spends, never a share of the game
        let alone = dgun_saves(&[foe(1432.0, 100.0, true)], 3740.0, COM, 20901.0, 2, RELOAD);
        assert!(alone > 0.0 && alone < 1000.0, "{alone}");
    }

    /// The opposite: the shot that turns a lost fight is worth the game, over an extractor and builders of ours; and so is
    /// one of the few that turn it together, by its share
    #[test]
    fn a_shot_that_saves_the_commander_is_fired_over_ours() {
        let ours = [(1.0, 59.0, 2.3), (1.0, 150.0, 0.0), (1.0, 150.0, 0.0)];
        let foes = [foe(1402.0, 300.0, true), foe(370.0, 90.0, false)];
        let one = dgun_saves(&foes, 1500.0, COM, 17811.0, 0, RELOAD);
        assert!(dgun_worth(one, &ours, 1429.0, COST).0 > 0.0, "{one}");
        let foes = [foe(1402.0, 300.0, true), foe(1402.0, 300.0, false)];
        let two = dgun_saves(&foes, 1500.0, COM, 17811.0, 1, RELOAD);
        assert!(dgun_worth(two, &ours, 1429.0, COST).0 > 0.0, "{two}");
        // with no energy for the second shot the first saves nothing
        assert_eq!(dgun_saves(&foes, 1500.0, COM, 17811.0, 0, RELOAD), 0.0);
    }

    /// The opposite: a weak raider beside the commander with none of ours on the line is still shot (the owner's Incisor,
    /// 2026-12-22, DSD, f=16095), and over the two seconds a job waits for it
    #[test]
    fn a_weak_raider_beside_the_commander_is_shot() {
        let saves = dgun_saves(&[foe(748.0, 90.0, true)], 3552.0, COM, 17811.0, 2, RELOAD);
        // its metal less what the laser takes of it in a reload
        let gain = 126.0 * (1.0 - 187.5 * RELOAD / 748.0) + saves;
        let v = dgun_worth(gain, &[], 1429.0, COST).0;
        assert!(v > super::put_off("job", 2005.0, 0.9 + 262.0 / 300.0, 599.0), "{v}");
    }
}

#[cfg(test)]
mod fire_waits_tests {
    use super::fire_waits;

    /// The Commander's worth in metal, the game its death ends, and the seconds a shot takes (its flight and reload)
    const COM: f32 = 3133.0;
    const GAME: f32 = 17811.0;
    const SHOT: f32 = 0.9 + 262.0 / 300.0;

    /// v1a245 f=10170 and v1a251 f=9840: the shot brings more than the foes take while it waits for it, and it is fired
    #[test]
    fn a_shot_worth_the_second_is_fired_on_the_way_to_safety() {
        assert!(7486.0 > fire_waits(true, 122.0 * SHOT / 714.0, COM, GAME));
        assert!(634.0 > fire_waits(true, 161.0 * SHOT / 3614.0, COM, GAME));
    }

    /// In its own fight the commander is under that fire anyway: any shot worth its energy is fired
    #[test]
    fn a_shot_in_its_own_fight_waits_for_nothing() {
        assert_eq!(fire_waits(false, 180.0 * SHOT / 1727.0, COM, GAME), 0.0);
        assert!(248.0 < fire_waits(true, 180.0 * SHOT / 1727.0, COM, GAME));
    }

    /// The opposite, v1a250 f=36705: under 970 damage a second a shot worth 348 doesn't stop the walk, and none does that would
    /// have the commander killed where it stands
    #[test]
    fn a_shot_under_heavy_fire_waits_for_the_walk() {
        assert!(348.0 < fire_waits(true, 970.0 * SHOT / 3661.0, COM, GAME));
        assert!(7486.0 < fire_waits(true, 583.0 * SHOT / 251.0, COM, GAME));
    }
}

#[cfg(test)]
mod put_off_tests {
    use super::{put_off, rescue_secs};

    /// The owner's game of 2026-12-23, f=5100: a job worth 9663 kept against a rescue worth 3950. The walk and the fight
    /// are of the size logged for the same commander at f=6795 (6.4 s and 1.9 s), the horizon that of the shot below
    #[test]
    fn a_rescue_puts_a_job_off_and_does_not_end_it() {
        assert!(3950.0 > put_off("job", 9663.0, rescue_secs(6.4, 1.9), 599.0));
    }

    /// The opposite: a rescue worth less than the time it takes from the job is refused, here and far off
    #[test]
    fn a_rescue_worth_less_than_its_time_is_refused() {
        assert!(57.0 < put_off("job", 9663.0, rescue_secs(6.4, 1.9), 599.0));
        assert!(3950.0 < put_off("job", 9663.0, rescue_secs(140.0, 5.0), 599.0));
    }

    /// The owner's game of 2026-12-22 (DSD, f=16095): an Incisor in D-gun reach, the shot worth 1829, the commander walking
    /// to a Bot Lab worth 2005 over a horizon of 599 s
    #[test]
    fn a_shot_puts_a_job_off_and_does_not_end_it() {
        assert!(1829.0 > put_off("job", 2005.0, 1.5, 599.0));
        assert!(968.0 > put_off("job", 2005.0, 1.5, 599.0));
    }

    /// The opposite: a shot worth less than the wait is not fired, a wait as long as the horizon loses the whole job, and a
    /// walk out of fire or a rescue is never put off for a smaller worth
    #[test]
    fn a_wait_has_its_cost_and_a_retreat_is_not_put_off() {
        assert!(3.0 < put_off("job", 2005.0, 1.5, 599.0));
        assert_eq!(put_off("job", 2005.0, f32::INFINITY, 599.0), 2005.0);
        assert_eq!(put_off("safe", 2005.0, 1.5, 599.0), 2005.0);
        assert_eq!(put_off("rescue", 2005.0, 1.5, 599.0), 2005.0);
    }
}

/// What a hit of `dmg` told on the Solar `u` at frame `f` would have done to it open, the hit then closing it (`closed`): the
/// engine tells the damage after the armour's share (Recoil `CUnit::DoDamage`), and a folded Solar takes half
fn open_hit(closed: &mut crate::det::HashMap<i32, (crate::defs::Shut, crate::defs::Closed)>, u: i32, s: &crate::defs::Shut, f: i32, dmg: f32) -> f32 {
    let was = closed.get(&u).map(|x| x.1);
    closed.insert(u, (*s, crate::defs::Closed::hit(was, s, f)));
    dmg / was.map_or(1.0, |c| c.takes(s, f))
}

#[cfg(test)]
mod open_hit_tests {
    use super::open_hit;
    use crate::defs::Shut;

    /// Hits of 100 on a Solar are told as 100, then as 50 each once it has folded: the gun landed 100 each time. The
    /// opposite: after it has opened again a told 50 is a 50
    #[test]
    fn a_folded_solar_does_not_make_a_gun_miss() {
        let s = Shut::of("armsolar", Some(8.0)).expect("a Solar");
        let mut m = Default::default();
        let got: Vec<f32> = [(0, 100.0), (30, 50.0), (60, 50.0), (60 + 30 * 10, 50.0)].iter().map(|&(f, d)| open_hit(&mut m, 7, &s, f, d)).collect();
        assert_eq!(got, [100.0, 100.0, 100.0, 50.0]);
    }
}

#[cfg(test)]
mod chase_tests {
    use super::{com_is_all, com_takes, falls_for_good, come_as_they_walk, fire_beside, health_now, fire_on_chase, Comer, Gun, Vec3};

    /// A place on flat ground
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3 { x, y: 0.0, z }
    }

    /// Crocodile #23530 after an Aggravator that leaves toward its Guard, 465 from the firing place and reaching 435
    /// (v1a167 f=13395): the Guard has it soon after. The opposites: the same foe standing, or leaving the other way, never
    /// brings it under that Guard, and a gun reaching the firing place has it from its entry on
    #[test]
    fn a_foe_that_leads_us_under_its_tower_brings_the_tower() {
        let (to, guard) = (at(1487.0, 513.0), at(1840.0, 816.0));
        let (from, until) = fire_on_chase(to, (40.0, 14.0), 1.0, 0.5, guard, 435.0).expect("led under the Guard");
        assert!(from >= 0.5 && from < 3.0 && until > 8.0, "{from} {until}");
        assert_eq!(fire_on_chase(to, (0.0, 0.0), 1.0, 0.5, guard, 435.0), None);
        assert_eq!(fire_on_chase(to, (-40.0, -14.0), 1.0, 0.5, guard, 435.0), None);
        assert_eq!(fire_on_chase(to, (0.0, 0.0), 1.0, 0.5, guard, 500.0), Some((0.5, f32::INFINITY)));
    }

    /// A unit shooting at the foe that is also a member of the fight counts once; one outside it, or shooting at another
    /// foe, changes nothing
    #[test]
    fn a_member_already_shooting_counts_once() {
        let by = std::collections::BTreeMap::from([(1, (9, 10.0)), (2, (9, 5.0)), (3, (8, 7.0))]);
        assert_eq!(fire_beside(15.0, &by, 9, [1, 3].into_iter()), 5.0);
        assert_eq!(fire_beside(15.0, &by, 9, [3, 4].into_iter()), 15.0);
        assert_eq!(fire_beside(15.0, &by, 9, [1, 2].into_iter()), 0.0);
    }

    /// A hurt unit joins with the health it has; one whose health was never read joins with its kind's
    #[test]
    fn a_hurt_unit_joins_with_the_health_it_has() {
        assert_eq!(health_now(80.0, 370.0), 80.0);
        assert_eq!(health_now(0.0, 370.0), 370.0);
    }

    /// A Commander's death is the game only where it is its side's last. 4v4: nothing falls with the first, everything with
    /// the fourth. 1v1: everything. Three single players: that player, and the game once the others are out
    #[test]
    fn a_commander_is_the_game_only_as_the_last_of_its_side() {
        let teams = |a: &[i32]| -> std::collections::HashMap<i32, i32> { a.iter().enumerate().map(|(t, &s)| (t as i32, s)).collect() };
        let four = teams(&[0, 0, 0, 0, 1, 1, 1, 1]);
        assert_eq!(com_takes(5, 0, &four, |_| false), (false, false));
        assert_eq!(com_takes(5, 0, &four, |t| t != 5), (true, true));
        // unseen, whose it is unknown: the same by the players left
        assert_eq!(com_takes(-1, 0, &four, |_| false), (false, false));
        assert_eq!(com_takes(-1, 0, &four, |t| t > 4), (true, true));
        assert_eq!(com_takes(1, 0, &teams(&[0, 1]), |_| false), (true, true));
        assert_eq!(com_takes(-1, 0, &teams(&[0, 1]), |_| false), (true, true));
        let ffa = teams(&[0, 1, 2, 3]);
        assert_eq!(com_takes(2, 0, &ffa, |_| false), (true, false));
        assert_eq!(com_takes(2, 0, &ffa, |t| t != 2), (true, true));
        // ours: with an ally's Commander alive not the game, unless each player falls with their own
        assert!(com_is_all(None, false) && com_is_all(Some("com"), false) && !com_is_all(Some("com"), true));
        assert!(com_is_all(Some("own_com"), true) && !com_is_all(Some("killall"), false));
    }

    /// Owner, 2026-12-30: "and you didnt even say gg at the end!" The last Commander of four fell to a blast without a killer: that is the
    /// end. While an ally's stands it isn't, nor when ours only turned into its next form
    #[test]
    fn the_last_commander_of_a_team_says_gg() {
        let com = |killed, turns, allys_alive| falls_for_good(killed, turns, com_is_all(None, allys_alive));
        assert!(com(true, false, false) && com(false, false, false));
        assert!(!com(true, false, true) && !com(false, true, false));
    }

    /// One of ours that needs 8 s to kill its foe under a gun that kills it in 4: lost when the gun has it from the first
    /// second, alive and winning when it is led past in 2 s, or led there only after the foe is down
    #[test]
    fn a_gun_fires_only_while_it_has_us_in_reach() {
        let fight = |from: f32, to: f32| {
            let guns = vec![Gun { id: 9, dps: 25.0, from, to }];
            let mut c = [Comer { id: 1, fires: 0.0, enters: 0.0, fire: 10.0, aims: vec![(0, 10.0)], guns, health: 100.0, worth: 100.0, until: 0.0, dealt: 0.0 }];
            come_as_they_walk(&mut c, &[80.0], 0.0)
        };
        let (t, lost) = fight(1.0, f32::INFINITY);
        assert!(t.is_infinite() && (lost - 100.0).abs() < 0.1, "{t} {lost}");
        let (t, lost) = fight(1.0, 3.0);
        assert!((t - 8.0).abs() < 0.01 && (lost - 50.0).abs() < 0.1, "{t} {lost}");
        let (t, lost) = fight(20.0, 30.0);
        assert!((t - 8.0).abs() < 0.01 && lost == 0.0, "{t} {lost}");
    }
}

/// The farthest distance from a target, from `from` in and still beyond `to`, a shot is clear from (`clear`), a map square
/// (8 elmos) at a time; none where no place in between has one.
fn farthest_clear(from: f32, to: f32, clear: impl Fn(f32) -> bool) -> Option<f32> {
    let mut r = from;
    while r > to {
        if clear(r) {
            return Some(r);
        }
        r -= 8.0;
    }
    None
}

#[cfg(test)]
mod farthest_clear_tests {
    use super::farthest_clear;

    /// A Decurion (reach 361) against a commander whose body stands 24 higher and who reaches 319 by the next look: at its
    /// full range the shot falls short, a square nearer it holds (v1a171 f=14730, no step taken and the tank lost). And the
    /// opposite: no step for a unit with no room beyond their reach, nor where a cliff hides the target all the way.
    #[test]
    fn a_step_back_ends_where_the_shot_still_clears() {
        let reach = (361.0f32 * 361.0 - 24.0 * 24.0).sqrt();
        assert!(reach < 361.0, "the full flat range is out of reach");
        assert_eq!(farthest_clear(361.0, 319.0, |r| r <= reach), Some(353.0));
        assert_eq!(farthest_clear(319.0, 319.0, |r| r <= reach), None);
        assert_eq!(farthest_clear(361.0, 319.0, |_| false), None);
    }
}

/// Their base as one place, of the labs known, each with whose it is: the middle of one player's labs, of several players'
/// the one nearest `home`. The middle of all their labs together was no base: with four of theirs side by side along the
/// far edge it is a point between them, and where raids come from, our half of the map and the army's way were all read
/// from it (review 2026-12-27)
fn near_base(labs: &[(i32, Vec3)], home: &Vec3) -> Option<Vec3> {
    let mut by: std::collections::BTreeMap<i32, (Vec3, f32)> = Default::default();
    for (who, p) in labs {
        let l = by.entry(*who).or_default();
        *l = (l.0.add(p), l.1 + 1.0);
    }
    // along: which of their bases faces ours, not how long the walk there is
    by.values().map(|(p, n)| p.scale(1.0 / n)).min_by(|a, b| a.d2(home).total_cmp(&b.d2(home)))
}

#[cfg(test)]
mod near_base_tests {
    use super::{near_base, Vec3};

    /// A point of the flat ground
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3 { x, y: 0.0, z }
    }

    /// Of two players' labs the nearer player's, never the empty ground between; one player's two labs still give their middle
    #[test]
    fn their_base_is_one_players_and_no_middle_of_two() {
        let home = at(1000.0, 0.0);
        let two = [(4, at(1000.0, 7000.0)), (5, at(7000.0, 7000.0))];
        assert_eq!(near_base(&two, &home).map(|p| (p.x, p.z)), Some((1000.0, 7000.0)));
        let one = [(4, at(1000.0, 7000.0)), (4, at(1200.0, 7000.0))];
        assert_eq!(near_base(&one, &home).map(|p| (p.x, p.z)), Some((1100.0, 7000.0)));
        assert!(near_base(&[], &home).is_none());
    }
}

#[cfg(test)]
mod dark_tests {
    use super::{dark_cells, Vec3};

    /// v1a274 83:52: a missile from the east is fired from a place on the map. The opposite: a short gun's places are those in its reach,
    /// all of them where the edge is far
    #[test]
    fn a_launcher_in_the_dark_stands_on_the_map() {
        let (q, map) = (Vec3::new(3489.0, 0.0, 1541.0), (12288.0, 8192.0));
        let far = dark_cells(q, 72_000.0, 64.0, map, |c| c.x > q.x);
        assert!(!far.is_empty() && far.iter().all(|c| (0.0..=map.0).contains(&c.x) && (0.0..=map.1).contains(&c.z)));
        assert!(far.iter().any(|c| c.d2(&Vec3::new(10056.0, 0.0, 2760.0)) <= 64.0), "where it stood");
        let near = dark_cells(q, 640.0, 64.0, map, |_| true);
        assert_eq!(near.len(), 317, "the whole disc of ten steps");
    }
}
