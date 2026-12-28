//! What Anarva knows: its own units and its memory of the enemy, kept the way a player keeps it - what was seen, where
//! and when, how sure that still is. No threat grid: risk is computed from this memory when a decision asks for it.
use std::collections::BTreeMap;

use crate::defs::Defs;
use crate::game::{Game, Vec3};

/// The projectiles of one shot: `size` steps of a burst, `each` fired at every step; a weapon fires at least one.
/// Here and not in `defs.rs`: the memory games lay this file over any version's own `defs.rs` (`mem_of.py`)
pub fn salvo(size: i32, each: i32) -> f32 {
    (size.max(1) * each.max(1)) as f32
}

#[derive(Debug, Clone, PartialEq)]
pub enum Job {
    None,
    /// building def at pos, ordered at frame
    Build {
        def: i32,
        pos: Vec3,
    },
    Assist(i32),
    /// repairing a finished unit of ours (`repair_pick`): free in BAR (`modrules.lua` repair `energyCostFactor = 0`)
    Repair(i32),
    Reclaim(Vec3),
    Move(Vec3),
    Fight(Vec3),
    Attack(i32),
    Retreat(Vec3),
}

#[derive(Debug, Clone)]
pub struct Own {
    pub id: i32,
    pub def: i32,
    pub born: i32,
    pub done: bool,
    pub job: Job,
    pub job_frame: i32,
    /// metal/s this builder spends on its job: the job's metal over the seconds it is busy with it (walk + build)
    pub spend: f32,
    /// its build job as it was ordered: what it was worth then, and the share of that taken off for their raids and
    /// towers (`Pick::risk`). A foe seen later is weighed by what it adds to that share (`Brain::foe_undoes`)
    pub worth: (f32, f32),
    /// what one metal put into the job turns into (its value over its cost, picked against the other jobs)
    pub vpm: f32,
    pub pos: Vec3,
    /// the read at which its place last changed (its birth if never): one that read the same since stood still from
    /// here (`refresh`)
    pub rest: i32,
    /// the read at which its place was last asked (`refresh`): one far from every foe is asked every other read
    pub read: i32,
    /// its motion a frame between the last two places read of it, none while it stands (`refresh`): what every reader of
    /// our units' speed uses, with no question of its own
    pub vel: Vec3,
    /// the read at which it was last known to be at `pos` (`refresh`: read there, or at rest with nothing to move it)
    pub pos_at: i32,
    pub hp: f32,
    /// a builder of ours was mending it at the last read, or its repair of it ended since (`Brain::on_idle`): its health
    /// is asked once more when nobody mends it any longer (`refresh`)
    pub mended: bool,
    /// the builder that began it (the engine's creation event), -1 where that is not known: to begin a frame a builder has
    /// to have it in reach (`Brain::builders`)
    pub begun_by: i32,
    /// the share of it built when last read (`refresh`; 1 once finished): read again of an unfinished one only, at each
    /// world read. Read by every pick's economy, frame after frame, 4,786 of 7,129 answers a game minute were the one
    /// had: a frame nobody works on stands (rs275 replayed, 14:00, `Unit_getBuildProgress@eco`)
    pub progress: f32,
    /// frame the unit last took damage
    pub hit: i32,
    /// who dealt that damage (-1: none yet, or a shooter not known): `hits` forgets it before a plane shot down lands
    pub hit_by: i32,
    /// the hits it took lately: (frame, damage, attacker)
    pub hits: Vec<(i32, f32, i32)>,
    /// the hits lately from a shooter out of our sight and radar, placed where the shot came from: (frame, the nearest
    /// place it can stand, its weapon's reach, damage, the place it fires from). The engine sends the direction it was fired from, seen or not
    /// (`CEngineOutHandler::UnitDamaged`, `attackeeDir`), as a player sees the shot's trail; unseen, it stands at least as
    /// far as our unit's sight and at most its weapon's reach, so the nearest it can be is taken (the most ground under
    /// its fire). Without it a commander shot from the dark read no foe, every cover priced 0 fire, and it 'left' to where
    /// it stood until dead (owner's games 2026-12-06: armcom #22185, legcom #30774, corcom #26370, `foes=0 dps_in=300-573`).
    /// The last is the shooter itself, at its weapon's reach along the shot (a unit sent at a target stops once it is in
    /// range, `CMobileCAI`): the walk off it is read from there (`Brain::safety`)
    /// - and last the frames between two shots of that weapon: how long the shot stands for the gun's fire (`fire_rate`)
    pub heard: Vec<(i32, Vec3, f32, f32, Vec3, i32)>,
    /// cloaked by our order (BAR's personal cloak), paid in energy each second it stays on
    pub cloaked: bool,
    /// the share of it captured by the enemy when last read
    pub capture: f32,
    /// the part of the decision tree holding this unit (`Brain::take`): "" when free. One holder at a time (owner,
    /// 2026-12-11: "one brain, one decision tree, no competing")
    pub by: &'static str,
    /// what the holder's task is worth, in metal-equivalent: another part takes the unit only with more
    pub task_v: f32,
    /// the branch of the chain of command the unit belongs to (`Brain::assign`): only that branch orders it
    pub branch: Branch,
}

/// The branches of the chain of command (docs/wiki/decision-chain.md): command gives every unit of ours to one of them,
/// and only that branch orders it. `None`: not given (a building with nothing to order, or not finished)
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Branch {
    #[default]
    None,
    /// builders and construction turrets: what is built, repaired, reclaimed
    Economy,
    /// the labs: what is made
    Production,
    /// the fighters: where they go and what they shoot
    Army,
    /// radar planes, scouts, jammers and stockpilers: where they look
    Scouting,
}

impl Branch {
    /// The branch a part of the Brain orders for (the `from` an order is tagged with, `Brain::chain`). A part that is no
    /// branch (safety, rescue, the D-gun) is `None`: every order it gives is from outside the chain
    pub fn of(from: &str) -> Branch {
        match from {
            "job" | "eat" | "nano" | "yard" => Branch::Economy,
            "lab" => Branch::Production,
            "army" | "micro" | "hunt" | "raid" | "escort" | "scout" | "bomb" => Branch::Army,
            "eyes" => Branch::Scouting,
            _ => Branch::None,
        }
    }
}

/// the most a radar blip's place is off its unit's (elmos): Recoil `defBaseRadarErrorSize`, which BAR leaves as it is
/// (engine fact; `CUnit::GetErrorVector`)
pub const RADAR_ERROR: f32 = 96.0;

/// The fastest a radar blip drifts while its unit stands (elmos/s): every frame its error goes 1/256 of the way to a new
/// one drawn within a unit ball on the old one's side, so at most the root of 2 apart (Recoil `UpdatePosErrorParams`)
pub const RADAR_DRIFT: f32 = std::f32::consts::SQRT_2 * RADAR_ERROR / 256.0 * 30.0;

/// The motion read between two looks, as far as it says anything: on radar, one no faster than the blip's own drift is
/// none. Taken for a walk, all 46 still things whose speed was read in v1a163, 166 and 167 (0 to 12 a second) became
/// Construction Bots, the two Guards at Hooked's middle among them, and no dot on a metal spot was ever still enough to
/// be read as the extractor it was (`unseen_mexes`, the raids' list)
fn true_motion(vel: Vec3, radar: bool) -> Vec3 {
    // along: a speed, from the motion itself
    if radar && (vel.x * vel.x + vel.z * vel.z).sqrt() * 30.0 <= RADAR_DRIFT {
        Vec3 { x: 0.0, y: 0.0, z: 0.0 }
    } else {
        vel
    }
}

/// An ally's building still going up, as we see it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AllyFrame {
    /// how far it is, 0-1, at the last read and at the one before
    pub part: f32,
    pub was: f32,
    /// how far it was when we first saw it, and the frames of the first and the last read
    pub first: f32,
    pub since: i32,
    pub read: i32,
}

impl AllyFrame {
    /// The seconds until it stands, from the last read, at the pace it has kept since we first saw it: what its builders
    /// were really paid. `None` while it has no pace yet, and for one that falls apart: nobody builds that on
    pub fn left(&self) -> Option<f32> {
        let up = self.part - self.first;
        (up > 0.0 && self.part >= self.was).then(|| (1.0 - self.part) * (self.read - self.since) as f32 / up / crate::brain::FPS)
    }
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub id: i32,
    /// -1 while only a radar blip that was never seen
    pub def: i32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub seen: i32,
    pub los: bool,
    pub radar: bool,
    pub building: bool,
    pub hp: f32,
    /// the frame `hp` was read: healed on from there (`foe_hp`)
    pub hp_at: i32,
    /// the fastest it was ever measured moving (elmos/s): the engine gives a radar blip's true velocity (AICallback.cpp
    /// GetUnitVelocity: `unit->speed` for a unit in radar, only its position carries the radar error)
    pub top: f32,
    /// its def is read from that speed, not seen: read again as the speed grows, until seen
    pub by_speed: bool,
    /// whose it is (-1 not yet seen): read with its def when it comes into sight, as a player sees its colour. In a team
    /// game each enemy player has a base, and a base found is one player's (rs278 8v8: every scout went to the first)
    pub team: i32,
    /// the frame its place was last asked: one standing in sight is kept unasked while it can't have reached us (`refresh`)
    pub read: i32,
    /// where it was then: between reads its place is that plus its motion (`refresh`)
    pub at: Vec3,
    /// the frame it was first known: it existed from then at least (their income's walkers, `Brain::step` com_chain)
    pub since: i32,
    /// the course it is on, for `Courses`: the frame, place and motion it was read at when it took it
    pub course: Option<(i32, Vec3, Vec3)>,
}

/// How long their fighters hold a course, counted live over all we see: the seconds on one, and how often one was left.
///
/// A post was sent against every raider that could walk to a place of ours, as if it surely would. In v1a196 to v1a198 to
/// 14:00 (Angel Crossing 4v4) 2,697 raiders were weighed so and 134 came; the 25 that came from out of
/// reach were priced like the rest. They hold a course for 13 s on the mean (12.7 to 14.1 s over v1a194 to v1a198)
#[derive(Default)]
pub struct Courses {
    secs: f32,
    left: f32,
}

impl Courses {
    #[cfg(test)]
    /// A count to test with: this many seconds on a course, and this many left
    pub fn seen(secs: f32, left: f32) -> Courses {
        Courses { secs, left }
    }

    /// One read of a foe at `pos`, moving by `vel` a frame: whether it is still within its `reach` of the line it set out on.
    /// The time since its last read (`dt`, frames) counts as held either way; off the line, or walking for the first time, it
    /// takes a new course from here. One that stood has none
    fn saw(&mut self, on: Option<(i32, Vec3, Vec3)>, f: i32, dt: i32, pos: Vec3, vel: Vec3, reach: f32) -> Option<(i32, Vec3, Vec3)> {
        if let Some((from, at, v)) = on {
            self.secs += dt as f32 / 30.0;
            let k = (f - from) as f32;
            // along: how far it is off its line, on open ground or not
            if (pos.x - at.x - v.x * k).hypot(pos.z - at.z - v.z * k) <= reach {
                return on;
            }
            self.left += 1.0;
        }
        (vel.x != 0.0 || vel.z != 0.0).then_some((f, pos, vel))
    }

    /// How far a foe of this `speed` may be off its course after `t` seconds: its speed over the seconds it is expected to
    /// have left it by then, courses ending as often as they were seen to. Before any was seen left, the time watched is
    /// how long one is known to hold
    pub fn stray(&self, speed: f32, t: f32) -> f32 {
        let hold = self.secs / self.left.max(1.0);
        let on = if hold > 0.0 { hold * (1.0 - (-t / hold).exp()) } else { 0.0 };
        speed * (t - on).max(0.0)
    }
}

impl Enemy {
    /// How far it may have gone since last seen: its def's speed x the time unseen (a blip of unknown def: the
    /// fastest ground unit the game has, the worst case).
    ///
    /// (`stood`, below, is the other case: one that wasn't going anywhere)
    pub fn uncertainty(&self, defs: &Defs, frame: i32, unknown_speed: f32) -> f32 {
        let s = defs.get(self.def).map(|d| d.speed).unwrap_or(unknown_speed);
        s * (frame - self.seen).max(0) as f32 / 30.0
    }

    /// Whether it stood still when last seen: it went less than a square of the map (8 elmos, engine fact) between two of
    /// the engine's slow updates (15 frames, engine fact), which a blip's wandering radar error stays under too
    pub fn stood(&self) -> bool {
        self.vel.x.hypot(self.vel.z) * 15.0 < 8.0
    }
}

/// A building of theirs known only by what it fires: a player sees the beam come out of the dark and knows a tower
/// stands there. The engine tells the AI the weapon and nothing of where an unseen shooter is, so where it can stand is
/// kept as a set: the building cells within the weapon's reach of every hit, less all ground we have looked at since
/// (rs132: a Twin Guard and a Guardian, never seen, killed 14 Pawns in two attacks on the same place, 9:34 and 12:00,
/// the second valued at `taken=1795 loss=1130` against no tower)
pub struct Ghost {
    pub id: i32,
    pub def: i32,
    pub weapon: i32,
    pub range: f32,
    pub cells: Vec<Vec3>,
}

#[derive(Default)]
pub struct World {
    pub own: BTreeMap<i32, Own>,
    /// bumped whenever `own` gains or loses a unit or its units' places are read anew: lists drawn from `own` are kept
    /// while it stands (`Brain::own_lists`)
    pub own_gen: u64,
    pub enemies: BTreeMap<i32, Enemy>,
    /// each enemy commander's last place and frame seen, kept after `enemies` drops it (bounded by their players): a
    /// player hunting it starts from where it was, not from anywhere
    pub com_seen: BTreeMap<i32, (Vec3, i32)>,
    /// those of `enemies` out of sight whose last place one of ours has looked at since and found empty (`refresh`): where
    /// they are is not known any more. Let go when seen again or dead
    pub left: std::collections::BTreeSet<i32>,
    /// each jammer of theirs that hid a shooter: the metal of ours that died to a shooter we could not see standing within
    /// its jamming radius (`own_destroyed`), as a player sees its red circle and the shots come out of it, and the frame it
    /// was first known. Kept while it lives, through being forgotten and seen again (only its death ends it), so bounded by
    /// their jammers alive. v1a52: one Castro, seen at 22:33 and never attacked, hid the shooters of 81 of our losses,
    /// 14,310 metal, 22:00-32:00 (the deep capture: killer dark, inside its 450 circle)
    pub jam_hid: BTreeMap<i32, (f32, i32)>,
    /// each unit of theirs that killed ours: the metal of ours it killed (`own_destroyed`, the killer named by the engine)
    /// and the frame it was first known. Kept while it lives, through being forgotten and seen again (only its death ends
    /// it), so bounded by their units alive. Sim shot43, 2026-12-17: three Tremors (range 1470) standing at (4300,2800)
    /// on radar from 26:44, each read as a Tremor by its weapon, killed 21 Pawns, 10 Stumpies, 9 Pincers and 9 Lugers of
    /// ours 27:00-33:00 and none of them died: an armed unit was never a target of the attack, and the intercept weighs
    /// only what goes for our buildings
    pub took: BTreeMap<i32, (f32, i32)>,
    /// Our own fire on ours, by the shooter's kind: the metal of ours its shots and blasts hit, and the metal of ours they
    /// killed (owner, 2026-12-19: "you tend to wreck your own army with a tremor"). Read as an unseen foe until then: a
    /// hit by ours went to `unseen_hits` and a death by ours was charged to their nearest jammer. One entry a kind
    pub own_fire: BTreeMap<i32, (f32, f32)>,
    /// each unit of theirs that fired on ours: the last frame it hit or killed one (`damaged`, `own_destroyed`, the
    /// shooter named by the engine). A gun that kills with its first shell leaves no hit on a unit that lives, so its
    /// fire was told to no one: one Goliath #4844 (range 650, every one of our kinds there 280-575) killed 25 of ours,
    /// f=34164-47502, and was ordered attacked twice (gate od18). Dropped at its death: bounded by their units alive
    pub fired_on: BTreeMap<i32, i32>,
    /// bumped when an enemy is first known or is gone (killed, or a ghost let go): a builder's pick weighs the foes it
    /// knows, and one weighed before is weighed again only when this or another of its inputs changed (`Brain::pick_key`)
    pub enemy_gen: u64,
    /// the same for an armed building of theirs (`armed_static`), known, read as one, read as something else or gone, and a
    /// ghost heard: what a spot's hold reads (`memo::Forget::HoldNews`). A solar or an extractor of theirs seen first
    /// raids no spot, and a mobile one seen first or killed is read where it stands at the next news, as its moves are:
    /// each one was news, 75 a minute, every spot's hold worked out again at each (v1a02 replayed, 19:00: `held.def`
    /// 13,386 a minute). A radar dot of no known kind is news only once read (v1a42 replayed, 14:00: 6 of 13 hold news)
    pub armed_gen: u64,
    /// how long their fighters hold a course (`Courses`)
    pub courses: Courses,
    /// metal value of enemy units we killed / of ours lost
    pub killed_m: f32,
    /// the part of `killed_m` that was their army (armed, mobile, not a builder)
    pub killed_army_m: f32,
    /// how many of each kind of their army we killed (def id, count): the kinds they make, as those we see
    pub killed_kinds: BTreeMap<i32, f32>,
    /// metal of their builders we killed: spent by them, and neither army nor economy any more
    pub killed_builder_m: f32,
    /// their buildings we killed (def, frame first known): their builders' time went into them as into those standing
    /// (`Brain::update`, their commander's chain). One per building killed: bounded by what they built
    pub killed_static: Vec<(i32, i32)>,
    /// where extractors of theirs stood that we killed, and the frame the first one there was known: a spot they had
    /// taken, though a look finds it empty now (`est::claims::look`). One per spot: bounded by the map's spots
    pub killed_mex: Vec<(Vec3, i32)>,
    /// their constructors we killed (frame first known, frame killed): each worked for them between the two
    /// (`Brain::update`, their commander's chain). One per constructor killed
    pub killed_builders: Vec<(i32, i32)>,
    /// enemies we saw die: an enemy gone from memory is dead only if it is here (one proven out of our sight is
    /// dropped too; rs089 logged `end #18573 on #24554 raider dead` for a Crasher that lived)
    pub died: std::collections::BTreeSet<i32>,
    /// enemies told dead that the engine still lists (their death scripts): left out until a list leaves them out
    pub dying: std::collections::BTreeSet<i32>,
    /// what each unit of theirs was when last in sight (unit id -> def): a unit seen once is known on radar for what it is,
    /// as the engine shows it to a player. A memory dropped and found again on radar came back as a dot, and was read by
    /// its speed: their commander as a Pounder, and the guard and the army mix weighed it as one (rs260 f=7995 #9835,
    /// known as their commander at f=2925; 18 of ours lost to it 6:27-7:20)
    pub known: BTreeMap<i32, i32>,
    /// enemies whose kind was seen this refresh for the first time (id, def, where): their buildings change the
    /// ground (read and emptied by the brain after each refresh)
    pub first_seen: Vec<(i32, i32, Vec3)>,
    /// the frame each kind of theirs was first known (bounded by their kinds): how long it has had to do what it did
    /// to us (`job_tower_air` reads its kills against it)
    pub kind_first: BTreeMap<i32, i32>,
    pub lost_m: f32,
    /// the kinds of ours that died, how many of each: a unit of theirs of such a kind is one of our dead raised or
    /// taken (v1a39: 81 of our 375 deaths were to Blitz, Pawns and Centurions of theirs, 27 extractors among them)
    pub lost_kinds: BTreeMap<i32, f32>,
    /// their units of a kind we lost, each counted once (bounded by what we lost), and how many of each kind
    pub turned: std::collections::BTreeSet<i32>,
    pub turned_kinds: BTreeMap<i32, f32>,
    /// hits from shooters we could neither see nor had on radar, all game: (where, frame, metal lost - the damage times
    /// the victim's cost per hp, and the damage)
    pub unseen_hits: Vec<(Vec3, i32, f32, f32)>,
    /// the longest window, in frames, a reader has asked of `unseen_hits`: older hits are dropped as new ones come
    pub unseen_keep: std::cell::Cell<i32>,
    /// hits aimed by their radar: the shooter known, standing beyond its own sight of ours, and no unit of theirs we
    /// know within its sight of ours (`damaged`): (where, frame, metal lost, the victim moves). What a jammer of ours over
    /// it would have taken from their aim. v1a52 (the deep capture): 73 of our losses, 13,349 metal, from 23:34, to
    /// Diplomats, Goliaths and Banishers firing past their sight, while we built no jammer
    pub aimed_hits: Vec<(Vec3, i32, f32, bool)>,
    /// the longest window, in frames, a reader has asked of `aimed_hits` (as `unseen_keep`)
    pub aimed_keep: std::cell::Cell<i32>,
    /// buildings of theirs known only by their shots (Brain::hear_shot)
    pub ghosts: Vec<Ghost>,
    /// the farthest each enemy has hit one of ours from: its reach as the game measured it (height adds to a weapon's
    /// reach, which its def's range leaves out)
    pub hit_reach: std::collections::BTreeMap<i32, f32>,
    /// the ground reach the engine gives a unit whose def's range grows in play (BAR: with experience, the
    /// `rangexpscale` units, `unit_xp_range_bonus.lua`), asked after each hit it lands (`Brain::range_grew`); only
    /// such units, only alive: bounded by the units in play
    pub range_now: std::collections::BTreeMap<i32, f32>,
    /// each enemy's flanking side as the engine swings it at our hits (`crate::flank`), and the frame of its last
    /// refill: the engine tells us only of hits our units land (`CEngineOutHandler::UnitDamaged`), so in 1v1 every hit.
    /// Dropped at its death
    pub flank: std::collections::BTreeMap<i32, (crate::flank::Flank, i32)>,
    /// weapons of unseen shooters already logged once
    pub heard: std::collections::BTreeSet<i32>,
    /// own deaths: (def, where, frame, killer def or -1, frame it was begun, the part of it that was built: 1 when done)
    pub deaths: Vec<(i32, Vec3, i32, i32, i32, f32)>,
    /// how many of our mobile constructors (commander aside) died
    pub builder_dead: i32,
    /// the enemies our army's posts and hunts are after, set by the Brain before the read its next round decides on, and
    /// empty at every other read: their places are read, never carried on (`refresh`)
    pub followed: std::collections::BTreeSet<i32>,
    /// the frame of the last `refresh`: a unit not hit since keeps the health it had
    pub read_at: i32,
    /// the frame of the `refresh` before that: a unit of ours that read the same at both stood a whole read after it
    pub read_prev: i32,
    /// our allies' buildings (id -> def, where), read once each as it appears in the friendly list and dropped when it
    /// leaves it: an ally's extractor on a patch was read as an open spot, and BAR's extractor gadget refused ours there
    /// (v2a01, the 2v1: u=16853's extractor at (1952,1760) beside its ally's at (1872,1776), `never held`)
    pub ally_bld: BTreeMap<i32, (i32, Vec3)>,
    /// the extractors and labs of `ally_bld` still going up, and how far each is, read with the allies' list until they stand:
    /// BAR hands an upgrade ours begins at an ally's extractor to that ally at once, so the frame is none of `own`
    pub ally_frames: BTreeMap<i32, AllyFrame>,
    /// the facing of each allied lab in `ally_bld`, asked once as it appears (a building never turns): where its door is.
    /// Unread, an ally's Guards were set in front of our T2 lab's door (the owner's Angel Crossing game, 2026-12-24)
    pub ally_face: BTreeMap<i32, i32>,
    /// allied buildings first read since the last look (def, where, facing): a lab site kept there is no site any more
    pub ally_new: Vec<(i32, Vec3, i32)>,
    /// an allied building went since the last look: the ground it stood on is open (`Brain::ground_seen`)
    pub ally_gone: bool,
    /// our allies' buildings that fell since the last look (def, place): what raiders razed of theirs (`Brain::razes_read`)
    pub ally_fell: Vec<(i32, Vec3)>,
    /// our allies' mobile units and their kinds, by id: known, so the kind is not asked again
    pub ally_mob: BTreeMap<i32, i32>,
    /// each allied commander's place when first seen, its start: the spots nearer an ally's start than ours are its to
    /// take, as allies split the patches of a shared box by side (v2a02: both of ours planned the same patch, team 1's
    /// commander walked to (1872,1776) beside team 0's (1936,1760) site, 580 from its own start)
    pub ally_home: BTreeMap<i32, Vec3>,
    /// the team of each allied commander and extractor (`ally_home`, `ally_bld`), by id: who holds how many metal spots
    /// (`ally_shares` in econ.rs)
    pub ally_team: BTreeMap<i32, i32>,
    /// units of ours a decision wants read where they stand at the next world read (`refresh` takes it empty): the
    /// decision waits for the read instead of asking the engine itself (`Brain::builders`, a walker past its time)
    pub wanted: std::collections::BTreeSet<i32>,
}

impl Own {
    /// Its motion from the place it was last known at to `p`, read at `f` (`vel`); `pos` is the reader's to set
    fn moved(&mut self, p: Vec3, f: i32) {
        if f > self.pos_at {
            let dt = (f - self.pos_at) as f32;
            self.vel = Vec3 { x: (p.x - self.pos.x) / dt, y: (p.y - self.pos.y) / dt, z: (p.z - self.pos.z) / dt };
        }
        self.pos_at = f;
    }
}

impl World {
    /// Whether where `e` stands is known: in sight or on radar now, a building (it stays where it was seen, as a player
    /// keeps its ghost on the map), or one that stood still when last seen, until one of ours has looked at its place
    /// (`left`): it holds what its weapons reach and comes for nothing (sim cal22_4, econ's raid risk). Not used by the
    /// joins' fight forecast: of ours killed in joins' fights 266k metal fell to foes named before the join and not
    /// counted (kd, 4 seeds), but counting all of these at full fire took the joins' loss from 0.36x of the forecast to
    /// 0.28x and the wins later (kh: 17:58, 17:44, 23:36, - against 12:42, 17:34, 23:10, -): which remembered foe still
    /// fires there is not this
    pub fn stands(&self, e: &Enemy, defs: &Defs) -> bool {
        e.los || e.radar || defs.get(e.def).is_some_and(|d| !d.mobile) || e.stood() && !self.left.contains(&e.id)
    }

    pub fn add_own(&mut self, g: &Game, id: i32, done: bool) {
        self.own_gen += 1;
        let def = g.unit_def(id);
        let pos = g.unit_pos(id);
        g.lands(id, def, pos);
        self.own.entry(id).or_insert(Own {
            id,
            def,
            born: g.frame,
            done,
            job: Job::None,
            job_frame: g.frame,
            spend: 0.0,
            worth: (0.0, 0.0),
            vpm: 1.0,
            pos,
            rest: g.frame,
            read: g.frame,
            vel: Vec3::default(),
            pos_at: g.frame,
            hp: 0.0,
            mended: false, begun_by: -1,
            progress: if done { 1.0 } else { g.unit_progress(id) },
            hit: -1,
            hit_by: -1,
            hits: Vec::new(),
            heard: Vec::new(),
            cloaked: false,
            capture: 0.0,
            by: "",
            task_v: 0.0,
            branch: Branch::None,
        });
        if done {
            if let Some(o) = self.own.get_mut(&id) {
                o.done = true;
                o.progress = 1.0;
                // finished, it is sent out of its lab with no word to us (`CFactory`'s exit move): at rest only once seen
                // standing across a read from here
                o.rest = g.frame;
            }
        }
    }

    /// What can have changed since the last read, read again; nothing else is asked. A player is told when a unit of
    /// theirs dies or changes hands (the engine's events, `on_destroyed`, `EVENT_UNIT_CAPTURED`), sees a building stay
    /// where it was built and a unit's health bar move only when it is hit, built or mended. Asked of every unit at every
    /// read, the def, team, place and health were 99% the answer of the read before (rs266 replayed, 30:00:
    /// `Unit_getDef` 58339 of 58427, `Unit_getTeam` 27221 of 27235, `Unit_getHealth` 29037 of 31055 a minute), and
    /// the questions grew with the army; the def-and-team watch caught 2 losses the events missed in 1933 games
    /// (rs162 f=27585, rs184 f=5595, `[ANV-GONE]`) and no capture
    pub fn refresh(&mut self, g: &mut Game, defs: &Defs, allies: bool) {
        let f = g.frame;
        let since = self.read_at;
        let prev = self.read_prev;
        self.read_prev = since;
        self.read_at = f;
        let mut gone: Vec<i32> = Vec::new();
        let mut taken: Vec<i32> = Vec::new();
        // where a builder of ours can mend by now: a builder mends what it is ordered to repair, or what the unit it guards
        // is (its reach from where it stood at the last read, plus the way it can have come since: unit facts). Idle, it
        // mends nothing: an empty queue goes to `CMobileCAI::MobileAutoGenerateTarget`, which makes attack orders only
        // (Recoil `CBuilderCAI::SlowUpdate`). Read as mending in its reach, every hurt unit an idle builder passed was
        // asked at each update and came back the same (gate11 replayed, 17:00: `Unit_getHealth@w.refresh` 957 of 1,397
        // the answer it had; Warrior #569 at 649 health 30 s, idle builders 8193 and 24174 within 28-67). Any builder in
        // reach taken as one, busy or not, it was 2,931 of 4,008 (18:00).
        // A lab mends nothing (`CFactory`: no repair order). The queues are kept and read again only when they change,
        // and a builder's only for a hurt unit within the most it can reach (its walk): every builder's read at each
        // update, those waiting on an order were asked again for nothing (gate11 replayed, 23:00:
        // `Unit_CurrentCommand_getId@w.refresh` 534 of 618 the answer it had)
        let menders: Vec<(i32, Vec3, f32)> = self
            .own
            .values()
            .filter_map(|o| defs.get(o.def).filter(|d| d.builder && !d.factory && o.done).map(|d| (o, d)))
            .map(|(o, d)| (o.id, o.pos, d.build_distance + d.speed * (f - since).max(0) as f32 / 30.0))
            .collect();
        let mends = |g: &Game, u: i32, at: Vec3| {
            menders.iter().any(|&(b, p, walk)| {
                p.d2(&at) <= walk
                    && match g.unit_orders(b).first() {
                        // one target: only that one mends. A guard helps its target alone (a lab's: its builds, Recoil
                        // `CBuilderCAI::ExecuteGuard`); read as mending every hurt unit in its walk, the hurt buildings beside
                        // a guarded lab were asked their health at every read (v1a04 replayed, 35:00:
                        // `Unit_getHealth@w.refresh` 2,685 of 3,171 the answer it had)
                        Some((c, q)) if (*c == crate::game::CMD_REPAIR || *c == crate::game::CMD_GUARD) && q.len() == 1 => {
                            q[0] as i32 == u
                        }
                        // an area repair mends whatever is hurt in it
                        Some((c, _)) => *c == crate::game::CMD_REPAIR,
                        None => false,
                    }
            })
        };
        // A unit of ours that stood still is where it stood until something moves it, as a player sees: an order (ours,
        // or the next of its queue when the engine tells one done: `Game::still_since`), a hit's push, a unit walking
        // into it, or a foe it may turn on coming into its weapon's reach (a unit on manoeuvre goes after a target in
        // reach, Recoil `CMobileCAI::MobileAutoGenerateTarget`). Each of these before the read before last, and the place
        // the same at it and the last, it stood a whole read after them all: a reason just before a read may not have
        // shown in it yet. Timed from when it stopped instead, the builders at their frames, told an order done every few
        // seconds, were read for good (vs105 replayed, minute 18: 693 of 729). Read at every read, the army standing at its defend place
        // and the builders at their frames were asked again for the place they had: vs105 replayed, minute 18,
        // `Unit_getPos@w.refresh` 3,519 of 13,654 the answer it had, six Rocketeers and Construction Bots 120 times each
        // (at every read), asked again per unit in use 29.1 against the first half's 25.6. Only a unit whose queue is
        // empty or a build: one guarding, mending or fighting follows its target with no word to us
        let dt = (f - since).max(0) as f32 / 30.0;
        // (id, place, body, reach of its weapons) of those at rest; (place, how far it can have come, foe) of what moves
        let mut rest: Vec<(i32, Vec3, f32, f32)> = Vec::new();
        let mut movers: Vec<(Vec3, f32, bool)> = Vec::new();
        // A unit on the move read at the last read and out of every armed foe's reach is asked every other read: by the
        // one after no foe can have it in reach (each closes at most its speed over the two reads' time; a foe's place
        // where last known, as the rest below), and where it stands meanwhile is off by its own walk over one read - as a
        // player glances at the army walking or razing and watches the units under fire. Where it walks to fire on a
        // foe that can't shoot back, its place moves its walk all the same, which the other read catches.
        // Asked at every read, the army walking was 15,044 of minute 34's 31,208 questions, 14,343 of them a new place
        // (v1a04 replayed: 119 of 126 mobile units moving at each of the 120 reads)
        let dt2 = 2.0 * dt;
        // A foe's reach is that of the weapons that can fire on the one asked about: its reach on the ground for ours on
        // the ground, in the air for ours that fly (unit facts): an anti-air tower holds no ground unit in its reach.
        // (No count moved by it on v1a04 replayed, minute 34: 8,437 of 11,677 places asked for one near a foe before
        // and after; their anti-air there stood inside their ground weapons' reach.)
        let foes: Vec<(Vec3, f32, f32)> = self
            .enemies
            .values()
            .filter(|e| defs.get(e.def).is_none_or(|d| d.is_armed()))
            .map(|e| {
                let (ground, air, speed) = defs.get(e.def).map_or((0.0, 0.0, e.top), |d| {
                    let on = |r: f32| if r > 0.0 { r.max(d.radius) } else { 0.0 };
                    (on(d.range_ground), on(d.range_air), d.speed.max(e.top))
                });
                let came = if e.building { 0.0 } else { speed * dt2 };
                // one of an unknown kind may be anything: it is near where it can have come
                let known = defs.get(e.def).is_some();
                let at = |r: f32| if r > 0.0 || !known { r + came } else { -1.0 };
                (e.pos, at(ground), at(air))
            })
            .collect();
        let fside = (foes.iter().map(|x| x.1.max(x.2)).fold(0.0, f32::max)
            + self.own.values().filter_map(|o| defs.get(o.def)).filter(|d| d.mobile)
                .map(|d| d.radius + d.speed * dt2).fold(0.0, f32::max))
            .max(1.0);
        let fsq = |p: Vec3| ((p.x / fside).floor() as i32, (p.z / fside).floor() as i32);
        let mut fgrid: crate::det::HashMap<(i32, i32), Vec<usize>> = Default::default();
        for (i, x) in foes.iter().enumerate() {
            fgrid.entry(fsq(x.0)).or_default().push(i);
        }
        let near_foe = |at: Vec3, own: f32, flies: bool| {
            let (cx, cz) = fsq(at);
            (-1..=1).flat_map(|x| (-1..=1).map(move |z| (cx + x, cz + z))).any(|c| {
                fgrid.get(&c).is_some_and(|v| {
                    v.iter().any(|&i| {
                        let reach = if flies { foes[i].2 } else { foes[i].1 };
                        reach >= 0.0 && foes[i].0.d2(&at) <= reach + own
                    })
                })
            })
        };
        let wanted = std::mem::take(&mut self.wanted);
        for o in self.own.values_mut() {
            let Some(d) = defs.get(o.def) else {
                o.pos = g.unit_pos(o.id);
                continue;
            };
            if !d.mobile {
                continue;
            }
            // one still being built stands where it was begun, in its lab's yard, until it is done (read at its making):
            // asked at every read, the labs' frames were 487 of minute 34's 11,677 places (v1a04 replayed)
            if !o.done {
                continue;
            }
            // one a decision wants, and a builder with no job (its next is picked from where it stands), is read now
            let want = wanted.contains(&o.id);
            // at rest only when its last place read was the one before it (`read` after `rest`): a walker skipped at the
            // read between, below, had "not changed" either, so a builder on its way to a site stayed where it was last
            // read until a foe or one of ours came near it (sim unfin4: #2736 held at (3136,2916) from f=20685 to 20865
            // while it walked 210 elmos home, its danger and its next job weighed from there)
            if !want
                && o.read > o.rest
                && o.rest <= prev
                && prev < since
                && o.hit < prev
                && g.still_since(o.id, prev)
                && g.unit_orders(o.id).first().is_none_or(|c| c.0 < 0)
            {
                rest.push((o.id, o.pos, d.radius, d.range_ground.max(d.radius)));
                continue;
            }
            if !want
                && !(d.builder && o.job == Job::None)
                && o.read == since
                && since > prev
                && o.hit < prev
                && !near_foe(o.pos, d.radius + d.speed * dt2, d.flies)
            {
                // (it may have walked into one at rest of ours: counted as moving its walk over both reads)
                movers.push((o.pos, d.radius + d.speed * dt2, false));
                continue;
            }
            let p = g.unit_pos(o.id);
            o.read = f;
            o.moved(p, f);
            if p != o.pos {
                o.rest = f;
                movers.push((p, d.radius + d.speed * dt, false));
            }
            o.pos = p;
        }
        if !rest.is_empty() {
            // a foe known since the last read can have come its fastest since; a building of theirs stays
            for e in self.enemies.values() {
                let (body, speed) = defs.get(e.def).map_or((0.0, e.top), |d| (d.radius, d.speed.max(e.top)));
                movers.push((e.pos, body + if e.building { 0.0 } else { speed * dt }, true));
            }
            // looked up by square, the side the farthest reach: each one at rest looks at its own square and the eight
            // round it, so the work grows with what is near, not with all of it
            let side = (movers.iter().map(|m| m.1).fold(0.0, f32::max) + rest.iter().map(|r| r.3).fold(0.0, f32::max)).max(1.0);
            let sq = |p: Vec3| ((p.x / side).floor() as i32, (p.z / side).floor() as i32);
            let mut grid: crate::det::HashMap<(i32, i32), Vec<usize>> = Default::default();
            for (i, m) in movers.iter().enumerate() {
                grid.entry(sq(m.0)).or_default().push(i);
            }
            for (id, at, body, reach) in rest {
                let (cx, cz) = sq(at);
                let near = (-1..=1).flat_map(|x| (-1..=1).map(move |z| (cx + x, cz + z))).any(|c| {
                    grid.get(&c).is_some_and(|v| {
                        v.iter().any(|&i| {
                            let (p, came, foe) = movers[i];
                            p.d2(&at) <= came + if foe { reach } else { body }
                        })
                    })
                });
                let p = if near { g.unit_pos(id) } else { at };
                if let Some(o) = self.own.get_mut(&id) {
                    o.moved(p, f);
                    if o.pos != p {
                        o.pos = p;
                        o.rest = f;
                    }
                }
            }
        }
        for o in self.own.values_mut() {
            let d = defs.get(o.def);
            // a finished unit at its full health that nothing hit since the last read is as it was
            // a nanoframe's health moves with its progress, `maxHealth` times each build or decay step (Recoil Unit.cpp
            // `AddBuildPower` 2023, 2051; decay 1043): unhit and not reclaimed (progress not down), worked out, not asked.
            // Asked at each read, nanoframes were most of `Unit_getHealth@w.refresh` repeats (sim q20, 19:00: 460 of 755)
            let mut framed = None;
            if !o.done {
                let was = o.progress;
                o.progress = g.unit_progress(o.id);
                if let Some(d) = d.filter(|_| o.hp > 0.0 && o.hit < since && o.progress >= was) {
                    framed = Some((o.hp + (o.progress - was) * d.health).min(d.health));
                }
            }
            let full = o.done && d.is_some_and(|d| o.hp >= d.health) && o.hit < since;
            // a finished one hurt before, unhit since and out of every builder's reach regains only its own healing
            // (unit facts: `auto_heal` a second, `idle_heal` on top from `idle_time` frames after its last hit): worked
            // out, not asked. Asked again each read while damaged, the questions grew with the hurt units the game
            // piled up (rs275 replayed: `Unit_getHealth@w.refresh` 4.3 a unit in use a minute at 10:00-12:00, 13.7 at
            // 19:00-24:00). Read once it would be whole, to see it so
            // - and only from a health once read (`own_healing`)
            let healed = d.filter(|_| !full && o.done && o.hit < since).and_then(|d| {
                // a builder's queue read only for one still short of whole by its own healing
                let hp = own_healing(d, o.hp, o.hit, since, f)?;
                // and asked once more after the mending: a repair that ended between two reads was never seen, so the
                // Sentry #2631, whole again, was kept as hurt and healing by itself alone, and the builders #4465 and
                // #5214 were sent to mend it over and over, each order over as it landed (sim wd7 f=32641-33424, the
                // churn stop)
                let now = mends(g, o.id, o.pos);
                let was = std::mem::replace(&mut o.mended, now);
                (!now && !was).then_some(hp)
            });
            if let Some(hp) = framed.or(healed) {
                o.hp = hp;
            } else if !full {
                o.hp = g.unit_health(o.id);
                // a unit the engine no longer knows is gone, whether or not an event said so: kept, it reads (0,0) from
                // here on (rs116: from 12:00 the army stood on `defend kept (0,0)` for 8 minutes, the front being the
                // extractor of ours nearest their base)
                if o.hp <= 0.0 && g.unit_def_now(o.id) < 0 {
                    gone.push(o.id);
                    continue;
                }
            }
            // one being captured that changed team is gone from us too, whether or not the event came (rs194: the
            // Cortex commander captured our Tidal at f=8760-9060 and our Bot Lab at f=10050-10540)
            if o.capture > 0.0 && g.unit_team_now(o.id) != g.team {
                taken.push(o.id);
            }
        }
        for id in taken {
            g.forget_unit(id);
            if let Some(o) = self.own.remove(&id) {
                g.log(&format!(
                    "[ANV-CAPTURED] f={f} #{id} def={} at ({:.0},{:.0}) now team {}",
                    o.def,
                    o.pos.x,
                    o.pos.z,
                    g.unit_team_now(id)
                ));
            }
        }
        for id in gone {
            g.forget_unit(id);
            if let Some(o) = self.own.remove(&id) {
                g.falls(id);
                g.log(&format!(
                    "[ANV-GONE] f={f} #{id} def={} at ({:.0},{:.0}) no event",
                    o.def, o.pos.x, o.pos.z
                ));
            }
        }
        self.own_gen += 1;
        let los: std::collections::BTreeSet<i32> = g.enemies_los().into_iter().collect();
        let seen = g.enemies_seen();
        // a killed unit stays in the engine's lists until it is deleted, after its death script (Recoil `CUnit::KillUnit`,
        // `CUnitHandler::DeleteUnits`): listed after its `EVENT_ENEMY_DESTROYED`, it was taken back as a new enemy and,
        // never listed again, remembered where it died for good (gate14: the extractor #28556 their Rezzer raised on our
        // spot at (2432,3744), killed at f=12134, listed at 12135; the army's target 44 times to 22:40, flipping with their
        // commander, 61 such corpses in the game). An id is one unit at a time: while it is listed without a gap it is the
        // same dying one; the first list without it is its deletion, and the id is free again
        self.dying.retain(|id| seen.contains(id));
        // in sight at the last read: the same unit while it stays in sight (one that died in sight was told by
        // `EVENT_ENEMY_DESTROYED`)
        let was_los: std::collections::BTreeSet<i32> =
            self.enemies.values().filter(|e| e.los && e.seen == since).map(|e| e.id).collect();
        for e in self.enemies.values_mut() {
            e.los = false;
            e.radar = false;
        }
        let hits = g.take_hits();
        let map = g.map_size();
        let scope_prev = crate::tape::scope_enter("w.enemies");
        for id in seen {
            let in_los = los.contains(&id);
            if self.dying.contains(&id) {
                continue;
            }
            let kept = if in_los && was_los.contains(&id) { self.enemies.get(&id).cloned() } else { None };
            // a building seen in sight stays where it stood
            let still = kept.as_ref().filter(|e| defs.get(e.def).is_some_and(|d| !d.mobile));
            // one seen at both reads, in sight or on radar, shows its motion as a player sees a unit or a blip move: its
            // change of place over the frames between the reads. The engine's velocity only for one just seen. Asked of
            // every enemy at every read, `Unit_getVel@w.refresh` grew from 2 to 21 questions a unit in use from 10:00 to
            // 14:00 as their army came into sight and radar (rs275 replayed)
            let before = self.enemies.get(&id).filter(|e| e.seen == since);
            // one that stood still in sight between the last two reads can't have gone further since than its speed x the
            // time: while that is short of the gap between it and our nearest unit's reach (and ours of it), whatever it
            // did there touches nothing of ours, as a player leaves an idle army across the map unwatched until it could
            // matter. Asked at every read, standing enemies' places were 1,323 of 3,343 the answer they had a game minute
            // (sim q13, team 0, 18:00, `Unit_getPos@w.refresh`). A blip on radar too, once its kind is known (seen, or read
            // by its speed): its speed bounds it as a unit's in sight does, and the radar's error on its place is no
            // motion of it. Parked only in sight, standing blips were 1,535 of the 1,745 enemy places asked again for the
            // answer they had (vs105 replayed, minute 18; Cortex units on radar beside their base)
            //
            // One moving too, on the same bound, its place carried on along its motion until then (as a player follows
            // a column across the map with a glance now and then, and reads it closely once it is near): from where it
            // was read it can't have come within anyone's reach before the next read, whatever way it turned. Their army
            // walking into sight was asked unit by unit at every read (v1a42 replayed: `Unit_getPos@w.enemies` 369,
            // 1,081, 4,148, 5,071 a game minute at 9:00, 10:00, 12:00, 13:00, of 3,417 to 10,880 questions, 63 a unit
            // in use at 13:00 where the first half's busiest minute had 50)
            // Never one our army is after (`followed`): its place is where our units are sent, however far off they are
            // still, and it turns meanwhile. A Gator that turned south at (1132,304) was carried on north for 10 s while a
            // post of two chased it: they were sent to (917,-47), off the map, with it at (1286,954) (sim vq3 f=8377, the
            // `outside` stop). Nor one carried off the map: no unit leaves it, so it has turned
            let parked = before.filter(|k| k.def >= 0 && still.is_none() && !self.followed.contains(&id)).and_then(|k| {
                let d = defs.get(k.def)?;
                let dt = (f - k.read) as f32;
                let (x, z) = (k.at.x + k.vel.x * dt, k.at.z + k.vel.z * dt);
                if d.speed > 0.0 && !((0.0..=map.0).contains(&x) && (0.0..=map.1).contains(&z)) {
                    return None;
                }
                let far = d.speed * (f - k.read) as f32 / 30.0;
                let gap = self
                    .own
                    .values()
                    .map(|o| {
                        let ours = defs.get(o.def).map_or(0.0, |od| self.reach(o.id, od));
                        o.pos.d2(&k.at) - self.reach(k.id, d).max(ours)
                    })
                    .fold(f32::INFINITY, f32::min);
                (far < gap).then(|| k.clone())
            });
            let (pos, vel) = match (still.or(parked.as_ref()), before) {
                // what cannot move stands where it was read, whatever motion its id had before its kind was known: a blip
                // read as a Construction Bot by its speed and then seen as an extractor kept that speed, was never read
                // again (speed 0: it can't come within anyone's reach) and walked off the map, `cormex#17555@(-10660,
                // 20438)`, the army's one target for 7 minutes (v1a46 19:44-26:50)
                (Some(e), _) if defs.get(e.def).is_some_and(|d| d.speed <= 0.0) => (e.at, Vec3 { x: 0.0, y: 0.0, z: 0.0 }),
                (Some(e), _) => {
                    let dt = (f - e.read) as f32;
                    (Vec3 { x: e.at.x + e.vel.x * dt, y: e.at.y, z: e.at.z + e.vel.z * dt }, e.vel)
                }
                // its motion since it was last read, over the frames since then (a look ago, or more for one left unasked)
                (None, Some(k)) if f > k.read => {
                    let p = g.unit_pos(id);
                    let dt = (f - k.read) as f32;
                    (p, Vec3 { x: (p.x - k.at.x) / dt, y: (p.y - k.at.y) / dt, z: (p.z - k.at.z) / dt })
                }
                _ => (g.unit_pos(id), g.unit_vel(id)),
            };
            let vel = true_motion(vel, !in_los);
            let was = self.known.get(&id).copied().unwrap_or(-1);
            if !self.enemies.contains_key(&id) {
                self.enemy_gen += 1;
                // a dot whose kind is still unknown is no armed news: nothing that reads `armed_gen` weighs it (a spot's
                // `defenders` and their army in sight skip an unknown kind), and its kind becomes news when it is read
                // (below, `Brain::hear_shot`). Counted on first sight, 6 of minute 14's 13 hold news in v1a42 replayed were
                // such dots, each one every spot's hold and retake worked out again: `memo.held_miss` 1,726 and
                // `memo.back_miss` 1,078 calls that minute, all parts 61,641 against the 15,000 bound
                if armed_static(defs, was) {
                    self.armed_gen += 1;
                }
            }
            let e = self.enemies.entry(id).or_insert(Enemy {
                id,
                def: was,
                pos,
                vel,
                seen: f,
                los: false,
                radar: false,
                building: false,
                hp: 0.0,
                hp_at: f,
                top: 0.0,
                by_speed: false,
                team: -1,
                read: f,
                at: pos,
                since: f,
                course: None,
            });
            if still.is_none() && parked.is_none() {
                // its course is read on from its last read while it stayed in view, and anew once it was out of it
                if let Some(d) = defs.get(e.def).filter(|d| d.mobile && !d.flies && d.is_armed()) {
                    let on = e.course.filter(|_| e.los || e.radar);
                    e.course = self.courses.saw(on, f, f - e.read, pos, vel, d.range_ground);
                }
                e.read = f;
                e.at = pos;
            }
            e.pos = pos;
            e.vel = vel;
            // per frame -> per second (30 frames a second, engine fact)
            e.top = e.top.max((vel.x * vel.x + vel.z * vel.z).sqrt() * 30.0);
            e.seen = f;
            e.radar = !in_los;
            e.los = in_los;
            // a commander's last place and frame, kept after memory lets it go: where the hunt spreads from
            // (`Brain::com_hunt`)
            if defs.get(e.def).is_some_and(|d| d.commander) {
                self.com_seen.insert(id, (pos, f));
            }
            if in_los {
                // what it is, read when it comes into sight; in sight since, it is what it was
                let held = kept.as_ref().filter(|k| k.def >= 0);
                // asked of the engine when it comes into sight: one that died out of sight tells no event, and its id can
                // come back as another unit
                let d = held.map_or_else(
                    // one its shot unmasked is still shown as a wall when it comes back into sight: known for what it is
                    || defs.behind(self.known.get(&id).copied().unwrap_or(-1), g.unit_def_now(id)),
                    |k| k.def,
                );
                if held.is_none() || e.team < 0 {
                    e.team = g.unit_team_now(id);
                }
                if d >= 0 {
                    // an armed building of theirs known, or a dot read as one known for what it is: armed news
                    if e.def != d && (armed_static(defs, e.def) || armed_static(defs, d)) {
                        self.armed_gen += 1;
                    }
                    if e.def != d {
                        self.first_seen.push((id, d, pos));
                        self.kind_first.entry(d).or_insert(g.frame);
                        if self.lost_kinds.contains_key(&d) && self.turned.insert(id) {
                            *self.turned_kinds.entry(d).or_default() += 1.0;
                        }
                    }
                    e.def = d;
                    e.by_speed = false;
                    self.known.insert(id, d);
                }
                // its health bar, read for every decision of this update (`enemy_hp`): when it comes into sight, after a
                // hit the engine told (`Game::forget_hp`), and while it is being built
                if held.is_none_or(|k| k.building) || hits.contains(&id) {
                    e.hp = g.unit_health(id);
                    e.hp_at = f;
                }
                // a finished unit is never under construction again
                if held.is_none_or(|k| k.building) {
                    e.building = g.unit_being_built(id);
                }
            }
        }
        crate::tape::scope_leave(scope_prev);
        // a place where one of theirs was last seen, now in sight of ours with nothing seen there: it has gone (read from
        // the places already read, no question)
        let eyes: Vec<(Vec3, f32)> =
            self.own.values().filter(|o| o.done).filter_map(|o| defs.get(o.def).map(|d| (o.pos, d.los))).collect();
        let enemies = &self.enemies;
        self.left.retain(|id| enemies.get(id).is_some_and(|e| !e.los && !e.radar));
        for e in enemies.values().filter(|e| !e.los && !e.radar && defs.get(e.def).is_some_and(|d| d.mobile)) {
            if !self.left.contains(&e.id) && eyes.iter().any(|(p, r)| p.d2(&e.pos) <= *r) {
                self.left.insert(e.id);
            }
        }
        // our allies' units, as a player sees an ally's base: the list each read (moving state), each new unit's kind and,
        // for a building, its place asked once (a building stays where it stands)
        if allies {
            let fr: std::collections::BTreeSet<i32> =
                g.friendly_units().into_iter().filter(|id| !self.own.contains_key(id)).collect();
            let gone = &mut self.ally_gone;
            let fell = &mut self.ally_fell;
            self.ally_bld.retain(|id, b| {
                let stands = fr.contains(id);
                *gone |= !stands;
                if !stands {
                    fell.push(*b);
                    g.falls(*id);
                }
                stands
            });
            self.ally_face.retain(|id, _| fr.contains(id));
            self.ally_frames.retain(|id, f| {
                f.was = f.part;
                f.part = if fr.contains(id) { g.unit_progress(*id) } else { 1.0 };
                f.read = g.frame;
                f.part < 1.0
            });
            self.ally_mob.retain(|id, _| fr.contains(id));
            self.ally_home.retain(|id, _| fr.contains(id));
            self.ally_team.retain(|id, _| fr.contains(id));
            for id in fr {
                if self.ally_bld.contains_key(&id) || self.ally_mob.contains_key(&id) {
                    continue;
                }
                let d = g.unit_def(id);
                if d < 0 {
                    continue;
                }
                if defs.get(d).is_some_and(|x| x.commander || x.is_mex()) {
                    self.ally_team.insert(id, g.unit_team(id));
                }
                if defs.get(d).is_some_and(|x| !x.mobile) {
                    let at = g.unit_pos(id);
                    g.lands(id, d, at);
                    self.ally_bld.insert(id, (d, at));
                    if defs.get(d).is_some_and(|x| x.is_mex() || x.factory) && g.unit_being_built(id) {
                        let part = g.unit_progress(id);
                        self.ally_frames.insert(id, AllyFrame { part, was: part, first: part, since: g.frame, read: g.frame });
                    }
                    let face = if defs.get(d).is_some_and(|x| x.factory) { g.unit_facing(id).max(0) } else { 0 };
                    if defs.get(d).is_some_and(|x| x.factory) {
                        self.ally_face.insert(id, face);
                    }
                    self.ally_new.push((d, at, face));
                } else {
                    if defs.get(d).is_some_and(|x| x.commander) {
                        self.ally_home.insert(id, g.unit_pos(id));
                    }
                    self.ally_mob.insert(id, d);
                    // theirs until an ally captured it, or heard as theirs before we knew it: no enemy any more
                    if self.enemies.remove(&id).is_some() {
                        self.enemy_gen += 1;
                        self.armed_gen += 1;
                    }
                }
            }
        }
    }

    /// An enemy's health as the world read it (a player reads the bar of a unit they see, and remembers that it limped
    /// off), healed on since by its own healing (`foe_hp`). Read when it comes into sight and after each hit of ours (`refresh`), never by the decision: read
    /// of every enemy in sight at every read, it was 3,358 of 5,496 the same answer at 19:00 (rs275 replayed,
    /// `Unit_getHealth@w.refresh`). Two changes come with no event, so the number is off by them until the next hit or
    /// sight: what their builders repair, and what an ally's units deal it (`CEngineOutHandler::UnitDamaged` tells only ours)
    pub fn enemy_hp(&self, e: &Enemy, d: &crate::defs::Def) -> f32 {
        foe_hp(d, e.hp, e.hp_at, e.building && !e.los, self.read_at)
    }

    /// A unit's ground reach now: the engine's where its range grows in play (`range_now`), else its def's
    pub fn reach(&self, id: i32, d: &crate::defs::Def) -> f32 {
        self.range_now.get(&id).copied().unwrap_or(d.range_ground)
    }

    /// The side `id` turns to us, refilled to `frame` by its slow updates (one each 15 frames, `CUnit::SlowUpdate`)
    fn flank_at(&self, id: i32, fd: &crate::flank::FlankDef, frame: i32) -> crate::flank::Flank {
        match self.flank.get(&id) {
            Some(&(mut f, at)) => {
                for _ in 0..(frame - at).max(0) / 15 {
                    f.slow(fd);
                }
                f
            }
            None => crate::flank::Flank::new(fd),
        }
    }

    /// The damage multiplier of a shot at enemy `id` from `from`, its side left as it is
    pub fn flank_k(&self, id: i32, fd: &crate::flank::FlankDef, at: Vec3, from: Vec3, frame: i32) -> f32 {
        let mut f = self.flank_at(id, fd, frame);
        let a = crate::flank::normalize([from.x - at.x, from.y - at.y, from.z - at.z]);
        f.hit(fd, a, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
    }

    /// Our hit on enemy `id` from `from`: its side swings as the engine swings it
    pub fn flank_hit(&mut self, id: i32, fd: &crate::flank::FlankDef, at: Vec3, from: Vec3, frame: i32) {
        let mut f = self.flank_at(id, fd, frame);
        let a = crate::flank::normalize([from.x - at.x, from.y - at.y, from.z - at.z]);
        f.hit(fd, a, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let at_frame = frame - (frame - self.flank.get(&id).map_or(frame, |x| x.1)).max(0) % 15;
        self.flank.insert(id, (f, at_frame));
    }

    pub fn enemy_destroyed(&mut self, defs: &Defs, id: i32, frame: i32) {
        self.died.insert(id);
        self.dying.insert(id);
        self.com_seen.remove(&id);
        self.range_now.remove(&id);
        self.flank.remove(&id);
        self.hit_reach.remove(&id);
        self.jam_hid.remove(&id);
        self.took.remove(&id);
        self.fired_on.remove(&id);
        if let Some(e) = self.enemies.remove(&id) {
            self.enemy_gen += 1;
            if armed_static(defs, e.def) {
                self.armed_gen += 1;
            }
            if let Some(d) = defs.get(e.def) {
                self.killed_m += d.value(defs.e_per_m);
                if d.mobile && d.is_armed() && !d.builder {
                    self.killed_army_m += d.cost_m;
                    *self.killed_kinds.entry(d.id).or_insert(0.0) += 1.0;
                }
                if d.mobile && d.builder {
                    self.killed_builder_m += d.cost_m;
                    if !d.commander {
                        self.killed_builders.push((e.since, frame));
                    }
                }
                if !d.mobile {
                    self.killed_static.push((d.id, e.since));
                    if d.is_mex() {
                        // one built again on the same spot is the same claim: the first stays
                        let r = (d.xsize.max(d.zsize) * 8) as f32;
                        match self.killed_mex.iter_mut().find(|k| k.0.d2(&e.pos) <= r) {
                            Some(k) => k.1 = k.1.min(e.since),
                            None => self.killed_mex.push((e.pos, e.since)),
                        }
                    }
                }
            }
        }
    }

    /// Returns the jammer of theirs the loss was charged to, if any (`Enemy::hid`).
    pub fn own_destroyed(&mut self, g: &Game, defs: &Defs, id: i32, attacker: i32) -> Option<i32> {
        let mut charged = None;
        self.range_now.remove(&id);
        self.own_gen += 1;
        if let Some(o) = self.own.remove(&id) {
            if let Some(d) = defs.get(o.def) {
                if o.done {
                    self.lost_m += d.value(defs.e_per_m);
                    if d.mobile {
                        *self.lost_kinds.entry(o.def).or_default() += 1.0;
                    }
                    if d.builder && d.mobile && !d.commander {
                        self.builder_dead += 1;
                    }
                }
            }
            let kd = if attacker >= 0 {
                self.enemies.get(&attacker).map(|e| e.def).unwrap_or(-1)
            } else {
                -1
            };
            // killed by a shooter we could not see: charged to the jammer of theirs known nearest it whose circle holds a
            // place it could have fired from, its reach (its kind's when known, else the farthest of the kinds of theirs we
            // know) from where ours died. One death, one look over what we know of them: an event, a few hundred a game
            // (killed by ours is own fire, counted for its kind, and no jammer of theirs hid it)
            let by_ours = self.own.get(&attacker).map(|a| a.def);
            if let Some(k) = by_ours.filter(|_| o.done) {
                self.own_fire.entry(k).or_default().1 += defs.get(o.def).map_or(0.0, |d| d.value(defs.e_per_m));
            }
            let unseen = by_ours.is_none() && !self.enemies.get(&attacker).is_some_and(|e| e.los || e.radar);
            if o.done && unseen {
                let reach = defs.get(kd).map(|d| d.range_ground).filter(|r| *r > 0.0).unwrap_or_else(|| {
                    self.enemies
                        .values()
                        .filter_map(|e| defs.get(e.def))
                        .filter(|d| d.is_armed())
                        .map(|d| d.range_ground)
                        .fold(0.0, f32::max)
                });
                let lost = defs.get(o.def).map_or(0.0, |d| d.value(defs.e_per_m));
                let jam = self
                    .enemies
                    .values()
                    .filter_map(|e| defs.get(e.def).filter(|d| d.jammer >= defs.radar_cell).map(|d| (e.id, e.pos.d2(&o.pos), d.jammer)))
                    .filter(|&(_, dd, r)| dd <= r + reach)
                    .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
                    .map(|j| j.0);
                if let Some(e) = jam.and_then(|j| self.enemies.get(&j)) {
                    let h = self.jam_hid.entry(e.id).or_insert((0.0, e.since));
                    h.0 += lost;
                    h.1 = h.1.min(e.since);
                    charged = Some(e.id);
                }
            }
            // charged to the killer the engine named, where we know it
            if let Some(e) = self.enemies.get(&attacker).filter(|_| o.done) {
                let lost = defs.get(o.def).map_or(0.0, |d| d.value(defs.e_per_m));
                let t = self.took.entry(e.id).or_insert((0.0, e.since));
                t.0 += lost;
                t.1 = t.1.min(e.since);
            }
            if self.enemies.contains_key(&attacker) {
                self.fired_on.insert(attacker, g.frame);
            }
            self.deaths.push((o.def, o.pos, g.frame, kd, o.born, if o.done { 1.0 } else { o.progress.clamp(0.0, 1.0) }));
        }
        charged
    }

    pub fn damaged(&mut self, g: &Game, defs: &Defs, id: i32, attacker: i32, metal: f32, dmg: f32) {
        let f = g.frame;
        // aimed by their radar: the shooter stands beyond its own sight of ours (a long shot, the only case looked into
        // further: one hit, one comparison) and no unit of theirs we know sees ours
        let aimed = self.own.get(&id).and_then(|o| {
            let e = self.enemies.get(&attacker)?;
            let ed = defs.get(e.def)?;
            // inside a jammer of ours their radar did not have it: something we don't know of saw it, and no jammer more
            // would have hidden it (sim wg6: 39 jammers by 30:00, 3,120 of 4,422 energy a second)
            let hid = || {
                self.own.values().any(|j| j.done && defs.get(j.def).is_some_and(|d| d.jammer >= defs.radar_cell && j.pos.d2(&o.pos) <= d.jammer))
            };
            (ed.los > 0.0 && e.pos.d2(&o.pos) > ed.los
                && !self.enemies.values().any(|s| defs.get(s.def).is_some_and(|sd| s.pos.d2(&o.pos) <= sd.los))
                && !hid())
            .then(|| (o.pos, defs.get(o.def).is_some_and(|d| d.mobile)))
        });
        if let Some((pos, mobile)) = aimed {
            let keep = self.aimed_keep.get();
            if keep > 0 {
                let old = self.aimed_hits.iter().take_while(|h| f - h.1 > keep).count();
                self.aimed_hits.drain(..old);
            }
            self.aimed_hits.push((pos, f, metal, mobile));
        }
        // a hit by a shooter of ours (a blast, a stray shell) is not a foe's: counted as own fire, never heard as unseen
        let by_ours = self.own.get(&attacker).filter(|_| attacker != id).map(|a| a.def);
        if let Some(k) = by_ours {
            self.own_fire.entry(k).or_default().0 += metal;
        }
        let unseen = self.shot_unseen(attacker);
        if let Some(o) = self.own.get_mut(&id) {
            o.hit = f;
            o.hit_by = attacker;
            o.hits.push((f, dmg, attacker));
            if self.enemies.contains_key(&attacker) {
                self.fired_on.insert(attacker, f);
            }
            if unseen {
                // bounded by what is read of it: the longest window a reader asked (`unseen_keep`), in frame order
                let keep = self.unseen_keep.get();
                if keep > 0 {
                    let old = self.unseen_hits.iter().take_while(|h| f - h.1 > keep).count();
                    if old > 0 {
                        self.unseen_hits.drain(..old);
                    }
                }
                self.unseen_hits.push((o.pos, f, metal, dmg));
            }
        }
    }

    /// A hit by `attacker` came from a foe we don't see (-1: the engine names none): no shooter of ours or of an ally's,
    /// and none of theirs in sight or on radar. An ally's stray shot was heard as theirs, and its shooter kept as an enemy
    /// where its gun reaches from: 150 of the 201 shooters placed so in v1a189 were allies' units, 50 of 60 in v1a188
    pub fn shot_unseen(&self, attacker: i32) -> bool {
        !self.own.contains_key(&attacker)
            && !self.ally_mob.contains_key(&attacker)
            && !self.ally_bld.contains_key(&attacker)
            && (attacker < 0 || !self.enemies.get(&attacker).is_some_and(|e| e.los || e.radar))
    }

    pub fn count(&self, def: i32) -> usize {
        self.own.values().filter(|o| o.def == def).count()
    }
}

/// The engine's cause of a death by crash (`-CSolidObject::DAMAGE_AIRCRAFT_CRASHED`, SolidObject.h)
pub const CRASHED: i32 = -8;

/// Who killed a unit of ours: the `attacker` the engine names, and for a plane that crashed (`cause`) the one whose hit
/// was its `last`. A plane shot down falls for 118 frames (median, 257 at most: v1a101) and takes no more damage
/// (`CUnit::DoDamage`), then dies of the crash with nobody named (`ForcedKillUnit(nullptr, ..)`): 109 of the 111 planes
/// v1a101 lost with no killer had one, and what they cost us against Crossbows and Whistlers was never counted
/// (`Brain::did`). One eaten by its own side or blown up on order was not shot down, whatever hit it before
pub fn killer_of(attacker: i32, cause: i32, last: Option<i32>) -> i32 {
    if attacker < 0 && cause == CRASHED { last.unwrap_or(-1) } else { attacker }
}

/// The killer named for a plane shot down, and for no other death
#[cfg(test)]
mod killer_tests {
    use super::{killer_of, CRASHED};

    /// A Noctua shot down by Crossbow #14425 (v1a101): the crash names nobody, its last hit does
    #[test]
    fn a_plane_shot_down_was_killed_by_its_last_hit() {
        assert_eq!(killer_of(-1, CRASHED, Some(14425)), 14425);
    }

    /// One reclaimed (-12), self-destructed (-10) or given away was not killed by an old hit; a crash after a hit from
    /// nobody known names nobody; a killer the engine names stands
    #[test]
    fn no_other_death_is_blamed_on_an_old_hit() {
        for cause in [0, -10, -12] {
            assert_eq!(killer_of(-1, cause, Some(14425)), -1);
        }
        assert_eq!(killer_of(-1, CRASHED, Some(-1)), -1);
        assert_eq!(killer_of(-1, CRASHED, None), -1);
        assert_eq!(killer_of(7, CRASHED, Some(14425)), 7);
    }

    /// The engine's cause reaches us: the event is read with all three of its numbers
    #[test]
    fn the_cause_of_a_death_is_read() {
        let e = crate::ffi::events::SUnitDestroyedEvent { unit: 4759, attacker: -1, weaponDefID: CRASHED };
        // SAFETY: the event is of the topic's own type and outlives the call
        let n = unsafe { crate::engine::numbers(crate::ffi::events::EVENT_UNIT_DESTROYED, &e as *const _ as *const std::os::raw::c_void) };
        assert_eq!(n, Some(vec![4759.0, -1.0, -8.0]));
    }
}

/// Whether a kind of theirs is armed news (`World::armed_gen`): an armed building, the one a spot's hold reads where it
/// stands. A mobile one is read where it stands at the next news, and an unknown kind is read by none
pub fn armed_static(defs: &Defs, d: i32) -> bool {
    defs.get(d).is_some_and(|d| d.is_armed() && !d.mobile)
}

/// The health at frame `f` of a finished unit last read with `hp` at `since`, last hit at `hit`, by its own healing
/// alone. None where the engine must be asked: once it would be whole, and where no health of it was ever read. A unit
/// enters our books with 0 there, and healed on from that 0 our unhurt commander read `hp=850` of 3,700 at 1:55 and 2,905
/// at 5:20 of the owner's own game, never asked until 6:40 (`[ANV-SAFE]` of 24 openings and 5 real games, all alike)
fn own_healing(d: &crate::defs::Def, hp: f32, hit: i32, since: i32, f: i32) -> Option<f32> {
    if hp <= 0.0 {
        return None;
    }
    let secs = (f - since).max(0) as f32 / 30.0;
    let idle = (f - since.max(hit + d.idle_time)).max(0) as f32 / 30.0;
    Some(hp + d.auto_heal * secs + d.idle_heal * idle).filter(|&hp| hp < d.health)
}

/// A foe's health at frame `f`, last read as `hp` at frame `at`: that, and what it healed by itself since. Whole where it
/// was never read, and where it was last seen `unfinished` (it may stand finished by now). Out of sight it was whole at
/// once: their Commander limped home at 15% at 4:04 of v1a183 (Hooked), was at 54% by 6:54, and every attack on their
/// base until 9:10 was priced against a whole one (`gs_min` 2,387-3,415 with `enemy=` 489-851), so our army of 1,642 stood
fn foe_hp(d: &crate::defs::Def, hp: f32, at: i32, unfinished: bool, f: i32) -> f32 {
    if unfinished {
        return d.health;
    }
    own_healing(d, hp, at, at, f).unwrap_or(d.health)
}

/// The health a unit of `health` lacks at `hp` (0: never read, whole)
pub fn lacks(hp: f32, health: f32) -> f32 {
    if hp > 0.0 { (health - hp).max(0.0) } else { 0.0 }
}

#[cfg(test)]
mod healing_tests {
    use super::{foe_hp, lacks, own_healing};

    fn commander() -> crate::defs::Def {
        crate::defs::Def { health: 3700.0, auto_heal: 0.0, idle_heal: 10.0, idle_time: 900, ..Default::default() }
    }

    /// Never read, it is asked: healed on from 0 the unhurt commander read 850 of 3,700 at f=3450
    #[test]
    fn a_health_never_read_is_asked() {
        assert_eq!(own_healing(&commander(), 0.0, 0, 0, 3450), None);
    }

    /// Read and hurt, unhit since: worked out with no question, and asked again once it would be whole
    #[test]
    fn a_hurt_unit_heals_without_a_question() {
        assert_eq!(own_healing(&commander(), 1000.0, 0, 3000, 3300), Some(1100.0));
        assert_eq!(own_healing(&commander(), 3650.0, 0, 3000, 3300), None);
    }

    /// v1a183: seen at 15% at 4:04, their Commander is about half whole at 6:49 (54% true at 6:54), not whole
    #[test]
    fn a_foe_that_limped_off_is_remembered_hurt() {
        let hp = foe_hp(&commander(), 555.0, 7320, false, 12277);
        assert!(hp > 0.45 * 3700.0 && hp < 0.6 * 3700.0, "{hp}");
    }

    /// The opposite cases: healed by now, never read, or last seen half built, a foe counts whole
    #[test]
    fn a_foe_not_known_to_be_hurt_is_whole() {
        assert_eq!(foe_hp(&commander(), 555.0, 7320, false, 40000), 3700.0);
        assert_eq!(foe_hp(&commander(), 0.0, 7320, false, 7400), 3700.0);
        assert_eq!(foe_hp(&commander(), 555.0, 7320, true, 7400), 3700.0);
        assert_eq!(lacks(0.0, 3700.0), 0.0);
        assert_eq!(lacks(555.0, 3700.0), 3145.0);
    }
}

#[cfg(test)]
mod drift_tests {
    use super::{true_motion, Vec3};

    /// A Solar's blip read at 12 a second (v1a167) stands. The opposites: a walker's 28 on radar is a walk, and the same
    /// 12 seen by our own eyes is one too
    #[test]
    fn a_standing_blip_does_not_walk() {
        let v = |s: f32| Vec3 { x: s / 30.0, y: 0.0, z: 0.0 };
        assert_eq!(true_motion(v(12.0), true).x, 0.0);
        assert_eq!(true_motion(v(28.0), true).x, v(28.0).x);
        assert_eq!(true_motion(v(12.0), false).x, v(12.0).x);
    }
}

#[cfg(test)]
mod shot_unseen_tests {
    use super::World;

    /// An ally's unit or tower that hits ours is no foe; one not known, or not named, is
    #[test]
    fn an_allys_stray_shot_is_no_foe() {
        let mut w = World::default();
        w.ally_mob.insert(7, 1);
        w.ally_bld.insert(8, (2, Default::default()));
        assert!(!w.shot_unseen(7));
        assert!(!w.shot_unseen(8));
        assert!(w.shot_unseen(9));
        assert!(w.shot_unseen(-1));
    }
}

#[cfg(test)]
mod course_tests {
    use super::{Courses, Vec3};

    #[test]
    /// Checks `Courses`: a foe that walks straight on holds its course for as long as it is watched, one that turns off leaves
    /// it once it is out of reach of the line, and how far one may stray grows with the walk and with how often they turn
    fn a_course_is_held_until_it_is_left() {
        let p = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let mut c = Courses::default();
        assert_eq!(c.stray(60.0, 10.0), 600.0, "nothing seen: it may go anywhere");
        // 10 s straight on at 2 a frame, read every second
        let mut on = c.saw(None, 0, 0, p(0.0, 0.0), p(2.0, 0.0), 200.0);
        for k in 1..=10 {
            on = c.saw(on, 30 * k, 30, p(60.0 * k as f32, 0.0), p(2.0, 0.0), 200.0);
        }
        assert_eq!((c.secs, c.left), (10.0, 0.0));
        // it turns back: still near its line at first, off it after
        for k in 1..=4 {
            on = c.saw(on, 300 + 30 * k, 30, p(600.0 - 60.0 * k as f32, 0.0), p(-2.0, 0.0), 200.0);
        }
        assert_eq!((c.secs, c.left), (14.0, 1.0));
        assert_eq!(on.map(|o| o.0), Some(360), "a new course from where it was off the old one");
        // a moment ahead it is nearly where its course says, a minute ahead it may be anywhere
        assert!(c.stray(60.0, 1.0) < 6.0 && c.stray(60.0, 60.0) > 0.7 * 3600.0);
        let steady = Courses::seen(1000.0, 1.0);
        assert!(steady.stray(60.0, 60.0) < 0.1 * 3600.0);
    }
}
