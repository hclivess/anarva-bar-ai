//! The army: how strong a force is against the force it meets (Lanchester's square law: a force's strength is
//! sqrt(its damage per second x its health), each unit's damage counted against the armour it will actually hit), what
//! one more unit is worth, and where the army goes.
use std::collections::{BTreeMap, BTreeSet};

use super::est::raid::stop_takes;
use super::{Brain, FPS, SLOW};
use crate::defs::{Crowd, Def};
use crate::game::{Game, Vec3};

/// The owner's hard gate on the army's decisions (2026-12-11: "you are allowed to redecide every 10 seconds max"): its
/// mode and place stand at least this long once made, 10 game seconds at 30 frames a second; the owner's number, a gate
/// (AUDIT.md)
pub const REDECIDE_FRAMES: i32 = 10 * 30;

/// each member: where it is sent, whether it holds for the slowest, its distance to its place, and its place in the formation
type Places = Vec<(i32, Vec3, bool, f32, Vec3)>;

/// Each raider's best meeting place, for the body it was worked out on (`army_loop`)
pub(crate) type Rd = (
    i32,
    i32,
    i32,
    i32,
    bool,
    f32,
    f32,
    f32,
    f32,
    f32,
    f32,
    f32,
    f32,
    f32,
);
pub(crate) type Memo = (Vec<i32>, Vec<(f32, f32, Rd)>);

/// An army tick's run cut short (`army_loop`): the members still to decide, the raiders already met, the posts given
/// so far with their raiders, whether the army's own decision was taken, and the notes still to log
pub struct ArmyRun {
    pub alive: Vec<i32>,
    pub covered: BTreeSet<i32>,
    pub posts: BTreeMap<i32, Vec3>,
    pub post_rid: BTreeMap<i32, (i32, Option<i32>)>,
    pub carried: bool,
    pub notes: Vec<String>,
}

/// The attack of our side and the party sent to it: what stands there, who went, the way they take and what they razed. A larger
/// one takes its place (`goal_cost`): held to the end, 31 fighters of v1a210's T2 were on it at 37:00 and some 600 at home
/// (owner, 2026-12-28: "those 1000 units of yours arent doing anything")
#[derive(Default)]
pub struct Party {
    /// the raiding party (unit -> the spot of theirs it goes for), out of the body's orders while the army holds
    /// (`raid_party`)
    pub raid: BTreeMap<i32, Vec3>,
    /// the spot of theirs the goal is at now, whoever is left to take it. Read from our own members' entries, it was lost with
    /// the last of them, and the allies' units still on it were let go (`manned`)
    pub raid_at: Vec3,
    /// when the party was sent to its spot: the spot is done once looked at since with no building of theirs there
    pub raid_sent: i32,
    /// the party out as it was sent: the worth and the loss it was weighed at, and each member with its value
    pub raid_open: Option<(f32, f32, Vec<(i32, f32)>)>,
    /// what it was weighed to bring in all, less what it costs, and the frame it is to be done by (`goal_cost`)
    pub raid_pays: (f32, i32),
    /// our strength and theirs there as it was weighed, and what a second of its time is worth: what it takes less what it loses over how long it
    /// was to be out (`enough_there`)
    pub raid_odds: (f32, f32, f32),
    /// the building of theirs the party was sent at, where one was known there (none: a spot guessed)
    pub raid_prey: Option<i32>,
    /// the highest chance of being beaten the party out has gone on against (0 when sent): each higher one is logged once
    pub raid_dared: f32,
    /// the party's way, walked together (`raid_gather`): the leg every member walks to now, and those after it. A player
    /// sends a party with a gather wait at each waypoint (the "P" mode: the 1v1 winners' Gators and Flashes, 37 gather
    /// waits in 17 deep-captured replays) so it arrives as one body, as the square law it was weighed by assumes; the
    /// engine's gather wait reads the player's selection (Recoil `CWaitCommandsAI::GatherWait`), which an AI has none
    /// of, so the waiting is ours
    pub raid_leg: Option<Vec3>,
    pub raid_legs: std::collections::VecDeque<Vec3>,
    /// the members, an ally's too, yet to set off for the leg, and the frame each does: the sooner one is there the later it leaves,
    /// so all come at once and none follows another (`sets_off`)
    pub raid_goes: BTreeMap<i32, i32>,
    /// each member's place beside the party's last stop before the building, an ally's too (`drag_line`), from the stop
    pub raid_line: BTreeMap<i32, Vec3>,
    /// the goal's other hands: our allies' fighters called into the party, their def and where they last told they stood
    /// (`goal_allies`). Until 2026-12-28 a party was one army's few left over: v1a196-199 sent 151, promised 57,000 of
    /// worth and took 8,300, while the four armies together outweighed what stood by an enemy field at every minute looked at
    pub raid_allies: BTreeMap<i32, (i32, Vec3)>,
    /// the goal's buildings after `raid_prey`, in the order they are taken: (id, place, worth). The party goes on to the
    /// next when one falls; it ended with its first building until 2026-12-28 and stood in the enemy's base with no order
    pub raid_field: std::collections::VecDeque<(i32, Vec3, f32)>,
    /// the worth of the building the party is at, and of those of this goal that fell already (`raid_fell`)
    pub raid_now: f32,
    pub raid_razed: f32,
    /// what falls beside the building or Commander itself if this goal is reached: a side of theirs with its last
    /// Commander (`com_prize`). Kept apart from `raid_now`: in the record of what goals take, one failed try at a whole
    /// side's worth would price every later goal at nothing
    pub raid_prize: f32,
    /// the goal is their Commander, out of sight: the party walks to where it can be (`com_hunt`) until it is seen
    pub raid_hunt: bool,
    /// the frame by which every one of the party told to walk to `raid_leg` is there by its own walk: the party waits no
    /// longer for an ally's unit, and is not judged beaten before while it `raid_musters`
    pub raid_until: i32,
    pub raid_musters: bool,
    /// the seconds the party was last given to be at its leg: those late are given more only while they come on (`still_comes`)
    pub raid_span: f32,
    /// whether `goal_allies` has said that the allies' units are at the leg: said once a leg
    pub raid_met: bool,
}

impl std::ops::Deref for Army {
    type Target = Party;
    /// The goal in hand, read as the army's own
    fn deref(&self) -> &Party {
        &self.goal
    }
}

impl std::ops::DerefMut for Army {
    /// The goal in hand, changed as the army's own
    fn deref_mut(&mut self) -> &mut Party {
        &mut self.goal
    }
}

impl Party {
    /// Whether anybody is left on the goal, with `ours` of our own members alive: an ally's unit holds it as well as ours.
    /// Counted by ours alone, v1a238 let 106 allied units go in the middle of six attacks, 38 of 40 at 36:36, and v1a236 48
    fn manned(&self, ours: usize) -> bool {
        ours > 0 || !self.raid_allies.is_empty()
    }
    /// Whether there is anything to follow: fighters on their way, or a goal not yet closed
    fn is_out(&self) -> bool {
        !self.raid.is_empty() || self.raid_open.is_some()
    }

    /// Whether `u` goes with it, ours or an ally's
    fn has(&self, u: i32) -> bool {
        self.raid.contains_key(&u) || self.raid_allies.contains_key(&u)
    }

    /// What is left of it, by each member's value as it was sent or joined
    fn left_m(&self) -> f32 {
        self.raid_open.iter().flat_map(|o| &o.2).filter(|m| self.has(m.0)).map(|m| m.1).sum()
    }

    /// `ours` and `allies` go with it from now on, each worth what `worth` says, and the stop it was on is walked after the one where they meet.
    /// When it is to be done by (`raid_pays`) stays as it was told: put off by every wait, an attack was never overdue and kept its claim on
    /// the army for good. Player 3's of v1a274, sent at 90:45, was joined 18 times and still out at 166:45 (`goal_cost`)
    fn joined_by(&mut self, ours: &[i32], allies: &[(i32, (i32, Vec3))], worth: Vec<(i32, f32)>) {
        let spot = self.raid_at;
        self.raid.extend(ours.iter().map(|&u| (u, spot)));
        self.raid_allies.extend(allies.iter().copied());
        if let Some(o) = self.raid_open.as_mut() {
            o.2.extend(worth);
        }
        if let Some(l) = self.raid_leg.take() {
            self.raid_legs.push_front(l);
        }
        self.raid_musters = true;
    }

    /// The buildings it is sent at: the one it goes to and the rest of the field
    fn aims(&self) -> impl Iterator<Item = i32> + '_ {
        self.raid_prey.into_iter().chain(self.raid_field.iter().map(|x| x.0))
    }
}

#[derive(Default)]
pub struct Army {
    /// The last tick's raiders weighed (`Memo`) and the news they were weighed on: their seen and armed generations and our
    /// metal lost (`army_loop`)
    pub kept: Option<((u64, u64, u32), Memo)>,
    /// The intercept the body last chose: the generations of their units known and of their armed ones, how many of ours
    /// the army had, where it went, our metal lost by then and the loss it was weighed at. While nothing of theirs is seen
    /// or gone and no more of ours is lost than that, the choice stands: a march turned on what we do not see turns again at
    /// the next look (v1a44 12:00: the body walked north and east by turns 11 times)
    pub held: std::cell::Cell<Option<(u64, u64, usize, Vec3, f32, f32)>>,
    /// the front the body was sent to defend, until it decides for something else: it walks on there while that still
    /// pays (`kept_front`)
    pub front_to: std::cell::Cell<Option<Vec3>>,
    /// the raider the held intercept set out on (0: none): the intercept stands while it is known, on sight or
    /// radar, and ends when it dies or is lost, as a player keeps after the raider they sent the army to
    pub held_raider: std::cell::Cell<i32>,
    /// the front the body holds, as the last look weighed it: what is at stake there, the strength of what comes, and
    /// the towers' damage and health there. A post prices each member it takes at what the body's hold loses without
    /// it. Priced at its fighter value alone, every unit of their army in our base was a raider with its own post and
    /// the body read 29, 12, 26, 5, 18, 7 on six looks running (v1a45 f=42697-43117, their army 12,300 strong in it)
    pub front: std::cell::Cell<(f32, f32, f32, f32)>,
    pub members: BTreeSet<i32>,
    /// where each member was last sent by the body's formation (`form_up`)
    pub slot: BTreeMap<i32, Vec3>,
    /// the frame and place each unit was last moved to (`Brain::army_move`): the same place is not sent again while it
    /// walks there or stands at it; dropped with the unit (`on_destroyed`)
    pub moved_at: BTreeMap<i32, (i32, Vec3)>,
    /// the place each unit was sent before its last (`moved_at`), for the `dither` gate: a unit turned back toward it
    /// before it reached the last; dropped with the unit
    pub moved_before: BTreeMap<i32, Vec3>,
    /// where each member stood when `army_rest` last sent it on to its place, and that place: sent on again only when
    /// that walk brought it nearer; dropped with the unit
    pub sent_on: BTreeMap<i32, (Vec3, Vec3)>,
    /// the members the engine told idle since the army's last round (`on_idle`), given work at its end (`army_rest`)
    pub rested: BTreeSet<i32>,
    /// the enemies come into sight or radar since the hunt last ran (the engine's enter events), and whether one of them
    /// is a raider on ground we hold that no hunt is on (`raid_seen`): the hunt is run for it between two rounds. Emptied
    /// each time the hunt runs
    pub sighted: BTreeSet<i32>,
    pub raid_new: bool,
    /// the frame of the last order of each member whose part was asked for the next one between two rounds
    /// (`army_parts`): asked once for each order that ended
    pub asked: BTreeMap<i32, i32>,
    /// the building of ours a member was sent to patrol to, until it is moved or lost (no longer given at rest: `army_rest`)
    pub patrol: BTreeMap<i32, i32>,
    /// each member's place in the formation at the last tick and the target it was for (a held member is sent where it
    /// stands, not there): the line keeps its members' places while its target holds (`form_up`), and a new order says
    /// its cause (`[ANV-FORM] why=`)
    pub slot_t: BTreeMap<i32, (Vec3, Vec3)>,
    /// the place the round's plan gave a member that `army_go`'s 10 s hold kept from being sent: the place it is sent to
    /// when it comes to rest (`army_rest`), not its last order's. Dropped once a move is sent or the unit leaves the body
    pub want: BTreeMap<i32, Vec3>,
    /// each member's distance to its formation place at the last tick, and the members holding for the slowest
    pub slot_d: BTreeMap<i32, f32>,
    pub holding: BTreeSet<i32>,
    pub target: Option<Vec3>,
    pub mode: &'static str,
    /// the body's last decision's value per second and the army metal it was taken with: out (attack or raid) the
    /// decision's value, at home (defend, intercept) the base their army would raze over the horizon a second; what a
    /// member is worth in the body meanwhile is its metal's share of that rate (`Brain::in_body`)
    pub body_rate: (f32, f32),
    /// the worth of each fighter of ours that died times the seconds it lived (`fought_record`)
    pub fought_dead: f32,
    /// the worth of theirs our own fighters destroyed, each kill at the part of it they landed (`kill_shares`)
    pub fought_took: f32,
    /// What falls to those who come (`raze_rate`): the worth of our buildings their ground units took so far
    pub razed: f32,
    /// ...and their fighters seen on our own ground so far: who is counted already, and the worth of them all
    came_on_us: std::cell::RefCell<(BTreeSet<i32>, f32)>,
    pub order_frame: i32,
    /// members detached to run down one raider (unit -> enemy id); the rest of the army takes the main decision
    pub hunt: BTreeMap<i32, i32>,
    /// what each hunt on was told to gain (raider -> its save less its loss): what a defence that calls it off gives up
    /// (`called_off`)
    pub hunt_gain: BTreeMap<i32, f32>,
    /// the raiders on a hunt now, each with what its hunt was told and what its hunters did (`Hunted`), and the last hunts
    /// ended (`HUNT_BOOK` of them): the next hunt's catch, and what it kills of a pack are read from them (`catch_share`, `pack_share`)
    pub hunted: BTreeMap<i32, Hunted>,
    pub hunt_book: std::collections::VecDeque<Hunted>,
    /// the unit of ours that hit each unit of theirs last: at its death, the one that killed it (`hunt_killed`). Dropped with
    /// it or when it is found gone, as `Brain::landed`
    pub last_hit: BTreeMap<i32, i32>,
    /// how much of what raiders were told to raze they did raze, this game (`Razes::share`)
    pub razes: Razes,
    /// the frame each hunted raider is due to be reached by, as told: the hunt stands while the raider is out of sight
    /// until then (`Brain::hunt`). Its hunters go for the raider itself wherever it goes, so no place is kept
    pub hunt_due: BTreeMap<i32, i32>,
    /// the hunts we lead with allied fighters: raider -> (the meeting and the frame it leaves there, the allied units
    /// called). Told to our allies at each world read (`team.rs`, `read_calls`), and over with the hunt
    pub led: BTreeMap<i32, (Option<(Vec3, i32)>, Vec<i32>)>,
    /// the posts we hold with allied fighters: (raider, building guarded) -> (the place, the frame its fight is over, the
    /// allied units called and their kinds). Told to our allies as a hunt's calls are (`calls`), and over with the post
    pub post_led: std::cell::RefCell<BTreeMap<(i32, Option<i32>), (Vec3, i32, Vec<(i32, i32)>)>>,
    /// raiders no post won against with our allies' free fighters either, and when: not asked again within a plan's time,
    /// as where the allies stand is told anew within it
    pub post_no: std::cell::RefCell<BTreeMap<i32, i32>>,
    /// our units an ally's hunt calls, as last read: unit -> (raider, the meeting and the frame it leaves there)
    pub called: BTreeMap<i32, (i32, Option<(Vec3, i32)>)>,
    /// our allies' hunters of raiders met in a fight, as last read: the raider and the hunter (`go_in_together`)
    pub ally_on: Vec<(i32, Hunter)>,
    /// our hunters that stand till the last of their hunt is as near the raider as they are, and the frame each goes in (`hunters_go_in`)
    pub hunt_goes: BTreeMap<i32, i32>,
    /// ...and those called to a goal that are to stand yet, as they would be there before the rest (`raid_goes`)
    pub not_yet: BTreeSet<i32>,
    /// our units that answered such a call (unit -> raider). They stand in `hunt` too, which orders them; the ally that
    /// called them weighs that hunt, so ours neither weighs nor ends it
    pub joined: BTreeMap<i32, i32>,
    /// the units of theirs in sight on our side at the last weighing of the hunts (`hunt`)
    pub hunt_seen: BTreeSet<i32>,
    /// each hunted raider: when its hunt was last weighed, and the units of theirs that are no news to it: those then in
    /// sight on our side, and those it was weighed against in full, seen or remembered (`counted`, `hunt_stands`), and the
    /// seconds it was told to take
    pub hunt_saw: BTreeMap<i32, (i32, BTreeSet<i32>, f32)>,
    /// their fighters in a fight that ours beside it were sent into at the last weighing of the hunts (`into_fights`)
    pub fought: BTreeSet<i32>,
    /// the building of ours each hunter on a meeting guards there (unit -> building), until it is moved or the hunt ends
    pub hunt_guard: BTreeMap<i32, i32>,
    /// the raider each hunter's attack order names (`chase_unit`), until the hunter is moved or lost
    pub chasing: BTreeMap<i32, i32>,
    /// members posted at one of our buildings a raider is going for (unit -> where), decided again every army tick
    pub post: BTreeMap<i32, Vec3>,
    /// the raider each posted member was sent for (unit -> enemy id): a post is kept while that raider is seen and the
    /// members there beat what can meet them, as a player lets a detachment finish (rs191 f=14430-14790: the posts on
    /// #8903 and #17289 were picked anew every tick, 5-8 members in and out of the body, so the front flipped between
    /// (1096,1272) and (1984,1280) six times in 12 s and every flip re-ordered all 20: 30 of 45 units idle in range had
    /// just been re-ordered)
    pub post_rid: BTreeMap<i32, (i32, Option<i32>)>,
    /// each post's moments as it was sent (frames): when their army learns of it, and the end of the window it was
    /// judged over (the raider's kill, or the fight's end). Kept judged from now with neither, a post sent on what met it
    /// once they saw ours coming was dropped the next tick on everything that could reach it at once: Mace #30066 got a
    /// move a second for minutes, the post at (2472,1909) sent on `gs=284` and dropped on `gs=3561` (gate18 decide
    /// f=25207-25447; 937 moves at 14:00, the queue read again 793 of 810)
    pub post_when: std::cell::RefCell<BTreeMap<(i32, Option<i32>), (i32, i32, f32)>>,
    /// the member out to look at their base (rs094: `seen=-0` all game; the budget guessed their economy at 3513 against
    /// a real 5025 and read their army 2.3x its size, and the army stood on defend while 1.6x theirs)
    pub scout: Option<(i32, Vec3, i32)>,
    /// the spots of their box looked at with nothing new seen, and the seen economy they were looked at with
    /// the ground our scouts have seen with nothing of their base on it: where each stood, its sight and the frame. A
    /// building stays where a look found it absent; their commander walks, so a look rules it out of a disk that shrinks
    /// at its speed from that frame (`Brain::com_hunt`)
    pub looked: Vec<(Vec3, f32, i32)>,
    /// the cells their commander can be in, worked out from `looked` once per (frame, cell size, looks) for every asker
    /// (`Brain::com_hunt`): bounded by the map's cells
    pub hunt_cells: std::cell::RefCell<Option<((i32, u32, usize), Vec<(Vec3, i64)>)>>,
    pub looked_eco: f32,
    /// where our scouts died on the way, with what we had seen of them then (infinite for a second death within a sight
    /// of one before: something stands there): the road past it is held by something we
    /// did not see, and another scout down it dies the same (rs122: from 4:53 every scout went to (218,1812), 12 Pawns
    /// and 2 Fleas one after another, ~1000 metal, `looked` frozen at 19; rs120 7 to (429,1287); rs121 5 of 6)
    pub scout_dead: Vec<(Vec3, f32)>,
    /// the places our allies' scouts are on their way to, with their sight (`Brain::read_scouts`)
    pub ally_scouts: Vec<(Vec3, f32)>,
    /// what allies told of their scouting at the last reading (`team::scout_news`)
    pub scouts_told: Vec<f64>,
    /// Each member's road verdict against `scout_dead` (the death points it was weighed on): the spot it would look at,
    /// where it stood, and whether a death point lies on its road. Kept until the death points change, its spot moves or
    /// it walks off by half its sight: the test allows the sight on each side, and a move of d shifts both of its sides by
    /// at most d. Weighed again every army tick, every member's roads were asked anew as it stood (rs275 replayed 7:00:
    /// `q:path_length@scout.road=3912/1874` ms/calls a game minute, 65 ms an army tick)
    pub scout_roads: (Vec<(Vec3, f32)>, BTreeMap<i32, (Vec3, Vec3, bool)>),
    /// what the looks of all our side's teams did (`team::scouts_ended`, read once a world read): the worth they were told,
    /// the metal of their buildings they saw first (`saw_first`), the seconds out, and how many scouts died there (`Brain::look`)
    pub scout_book: [f32; 4],
    /// the scout out now: the worth its look was told, and where it has stood since it left, a place an army tick
    pub scout_told: (f32, Vec<Vec3>),
    /// Each member's other start when the likeliest one's road is held (`scout`): where it stood and the start whose
    /// road is open (none: every start left is past a death point). Cleared with `scout_roads`; kept while the member
    /// stays within half its sight and the start found is not ruled out (a look only takes starts away, so none found
    /// stays none)
    pub scout_alts: BTreeMap<i32, (Vec3, Option<Vec3>)>,
    /// The verdicts above shared by place: (move type, sight, where it was weighed, the spot, its road held, the other
    /// start if weighed). A member of the same move type and sight within half that sight of a place weighed takes its
    /// verdict, by the same bound as its own (a move of d shifts both sides of the test by at most d). Members stand in
    /// one body, so the walks grow with the places the army stands, not with its members (bb21 18:00: 34,141
    /// `scout.road` a minute, every member weighing its own roads after a death cleared them). Cleared with
    /// `scout_roads`, kept only near a member
    pub scout_shared: Vec<(i32, u32, Vec3, Vec3, bool, Option<Option<Vec3>>)>,
    /// where the scout out now was last seen alive, and its sight
    pub scout_at: (Vec3, f32),
    /// where the scout out now stood when it was sent
    pub scout_from: Vec3,
    /// no member has a place of theirs left to look at (`scout`: every spot of their box within a look, which a walker's
    /// look never loses to age), so a walking look is none to be had (`member_look_cost`, `lab_picks`, `eye_info`)
    pub scout_none: bool,
    /// The frame a lab's new scout, a better look than any member (`Look::net`), is forecast to be out by: the members
    /// stay till then, and once it is past with none sent the best member goes. None while no member waits
    pub look_wait: Option<i32>,
    /// the last scout sent: where, what of theirs was seen when it left (`their_eco_seen`), and its kind. A kind whose
    /// trip to a place added nothing to what is seen is not sent there again: the next kind goes (`scout`)
    pub scout_last: Option<(Vec3, f32, i32)>,
    /// members that stood still under a move order (its queue emptied without the unit moving): where they stand. They
    /// still get the body's orders but don't count in its strength or place until seen to move (rs213 f=26040-36000: a
    /// Centurion wedged by the Bot Lab at (2352,1343) was sent to scout and dropped its order 33 times; each time it came
    /// back it added 505 of strength the body could never bring, and the attack on their commander flipped with it)
    pub stuck: BTreeMap<i32, Vec3>,
    /// the frame each enemy unit in sight on our side came there: how long it has stayed says how long it will stay
    pub came: BTreeMap<i32, i32>,
    /// fighters sent ahead of a constructor (fighter -> constructor), the escorts out (constructor -> `escort::Escort`:
    /// its trip, both courses, how many were sent), and the constructors that set out since the last round (`Brain::escort`)
    pub escort: BTreeMap<i32, i32>,
    /// fighters on their way to be mended, or there (`Brain::mend`)
    pub mend: BTreeMap<i32, super::mend::Mend>,
    pub escorts: BTreeMap<i32, super::escort::Escort>,
    pub escort_new: BTreeSet<i32>,
    /// the team's front line (`Brain::line_up`), what it was worked out from, and the frame it was last looked at
    pub line: Vec<super::line::Stretch>,
    pub line_key: super::line::LineKey,
    pub line_at: Option<i32>,
    /// the kind of fighter the line is drawn for
    pub line_kind: Option<i32>,
    /// what the parties ended so far were weighed at against what they did: worth forecast, worth taken (the target
    /// gone at the end), loss forecast, loss in truth (the members dead at the end). The next party's forecast is
    /// weighed by them (`raid_party`). Of all our side's teams (`team::raids_ended`), read once a world read
    pub raid_book: [f32; 4],
    /// the same party by party, the last `HUNT_BOOK`: worth and what it took, loss and what it lost, 1 when sent on a guess, and
    /// what the party itself was worth
    pub raid_each: Vec<[f32; 6]>,
    /// the worth our own team's parties were weighed at, of `raid_book[0]`: what our labs bought for raids is known of our
    /// own team alone, and is set against this (`our_raid_takes`)
    pub raid_sent_worth: f32,
    /// the raid worth the labs bought: each unit begun at what its lab weighed its raids to take (`our_raid_one`), set
    /// against what the parties took (`raid_book[1]`) when the next is weighed (`our_raid_in`)
    pub prey_bought: f32,
    /// the last search found no party: their armed ones it knew (id: def, place, how far each could bring fire in a tick).
    /// A spot is weighed again only when what it was weighed on changed: one of these is gone that could have met a party
    /// there, a member is freed, or the building is new to us (`raid_party`). `None`: weighed whole next time
    pub raid_key: Option<BTreeMap<i32, (i32, Vec3, f32)>>,
    /// the buildings of theirs that search weighed, sorted: one newly seen adds its own target alone. Searched whole on
    /// each new building, an 8v8 seat weighed 504 targets a second, 314 of them `lost at` against 1,041 enemies,
    /// 147-206 ms a search (g8v8b t0 replayed, 19:00-22:00, the game stalled at 22:00)
    pub raid_weighed: Vec<i32>,
    /// the free members that search had, sorted: members taken since make no party win that all of them did not, so
    /// only a member freed asks again, and only the spots it could make pay
    pub raid_free: Vec<i32>,
    /// the other side of `raid_allies`: our members an ally's goal has called, the enemy building it is at and the place
    /// they are told to walk to (`lent_step`); `lent_new` where that changed and nobody was told yet
    pub lent: BTreeMap<i32, (i32, Vec3)>,
    /// the groups of theirs at bases of our side that fighters were ordered to, and who (`home_send`)
    pub home: Vec<Home>,
    /// why nobody of the goal was called home at the last asking, told when it changes (`Brain::home_asked`)
    pub home_why: std::cell::Cell<&'static str>,
    /// The fight the body waits for allies to start, and the frame it was told to start by (`form_up`): past it, only the
    /// allies already there are counted
    pub joint_by: std::cell::Cell<Option<(Vec3, i32)>>,
    pub lent_new: bool,
    /// the eyes: units made to see (`eyes::is_eye`), each sent where we have looked least lately per second of its
    /// flight (`Brain::eye_send`), with where and when it was sent, and where eyes died and when
    pub eyes: BTreeSet<i32>,
    pub eye_to: BTreeMap<i32, (Vec3, i32)>,
    /// the eyes with no look worth an order, circling where they are until a foe's death may open one (`eye_wait`)
    pub eye_waits: std::collections::BTreeSet<i32>,
    pub eye_dead: Vec<(Vec3, i32)>,
    /// the pulses (`eyes::pulse_weapon`): the frame each one's stock is ready, and the count of killable units of
    /// theirs known when the ready ones last found nothing worth a shot (they wait for it to change)
    pub pulses: BTreeMap<i32, i32>,
    /// the jammers that walk (`eyes::is_jam`): each with the member it guards and the frame it was told
    pub jams: BTreeSet<i32>,
    pub jam_to: BTreeMap<i32, (i32, i32)>,
    /// the wing: every member whose guns are bombs alone (`is_bomber`). It waits where it stands and goes out only as a
    /// run (`bomb_run`); the body, the hunt, the party and micro leave it out (`away`)
    pub wing: BTreeSet<i32>,
    /// the run out: each bomber on it and the building it bombs
    pub bomb: BTreeMap<i32, i32>,
    /// the run as it was sent, with its forecast (`BombRun`)
    pub bomb_sent: Option<super::bomb::BombRun>,
    /// what the runs flown took beyond the guns known, read into the next run's forecast (`BombBook`)
    pub bomb_book: super::bomb::BombBook,
    /// every run each bomber kind could fly, as last weighed: the bombers it takes, what it nets, its seconds there and
    /// back. The lab's price of a bomber (`bomb_value`); written whole at each weigh, so it never outgrows what is known
    pub bomb_runs: BTreeMap<i32, Vec<(f32, f32, f32)>>,
    /// of `rested`, those found standing under another part, and which (`still_theirs`); written anew each `army_rest`
    pub stood: BTreeMap<i32, &'static str>,
    /// what the last weigh that sent no run saw: the wing at home and how many buildings and guns of theirs were known.
    /// Weighed again only when one of them changes
    pub bomb_key: Option<(Vec<i32>, usize, usize)>,
    pub pulse_key: Option<usize>,
    /// what each cannon of ours is at (`Brain::cannon_fire`): the building and the frame it is down by; (-1, buildings known) with none in reach
    pub cannons: BTreeMap<i32, (i32, i32)>,
    /// the pulses' shots at what we still know of: place, radius and the frame each lands (`eyes::pulsed`)
    pub pulsed: Vec<(Vec3, f32, i32)>,
    /// the attack: the one our side has out, where it is ours to lead (`Brain::raid_parties`), blank while there is none
    pub goal: Party,
    /// that attack while a larger one is weighed against it
    pub out: Option<Party>,
    /// the largest target of theirs, while no party can be sent at it: what the labs build for (`Brain::siege_in`)
    pub siege: Option<Siege>,
}

/// The largest target of theirs we can't take yet, as the last look at it weighed it: what taking it is worth, who of theirs
/// is in that fight, and who of ours and our allies' was free for it
#[derive(Clone, Debug)]
pub struct Siege {
    pub id: i32,
    pub at: Vec3,
    pub worth: f32,
    pub them: Vec<(i32, f32)>,
    pub us: Vec<(i32, f32)>,
}

/// How much nearer a siege's fight is won with the new units than without: its `worth` by the rise of our share of the fight
/// (`share`), `ours` and `theirs` each as (without them, with them)
fn siege_worth(worth: f32, ours: (f32, f32), theirs: (f32, f32)) -> f32 {
    worth * (share(ours.1, theirs.1) - share(ours.0, theirs.0)).max(0.0)
}

impl Army {
    /// Whom of our allies' our joint hunts and joint posts call, told to them at each world read (`read_calls`): unit,
    /// raider, the meeting's x and z and the frame it is over (-1 for a hunt with no meeting), and the frame it sets off
    /// (-1 for at once)
    pub fn calls(&self) -> Vec<f64> {
        let hunts = self.led.iter().flat_map(|(&e, (met, us))| us.iter().map(move |&u| (u, e, *met, None)));
        let posts = self.post_led.borrow();
        let posts = posts.iter().flat_map(|(k, (at, until, us))| us.iter().map(move |u| (u.0, k.0, Some((*at, *until)), None)));
        // the goal's: told by a building's id below zero, which no hunt reads as its raider
        let goal = self.goals().filter_map(|p| Some((p, p.raid_at, p.raid_prey?))).flat_map(|(p, at, e)| {
            let (to, until) = (p.raid_leg.unwrap_or(at), p.raid_until.max(0));
            // (each to its own place in the party's line)
            p.raid_allies.keys().map(move |&u| (u, goal_mark(e), Some((p.raid_line.get(&u).map_or(to, |x| to.add(x)), until)), p.raid_goes.get(&u).copied()))
        });
        // and a base's: whoever of them its call took off a goal of ours (`home_send`)
        let home = self.home.iter().flat_map(|h| h.us.iter().map(move |&u| (u, goal_mark(h.foe), Some((h.at, 0)), None)));
        hunts
            .chain(posts)
            .chain(goal)
            .chain(home)
            .flat_map(|(u, e, met, pace)| {
                let (at, until) = met.unwrap_or((Vec3::default(), -1));
                [u as f64, e as f64, at.x as f64, at.z as f64, until as f64, pace.unwrap_or(-1) as f64]
            })
            .collect()
    }

    /// The allied units a post of ours has called: no hunt or other post of ours calls them too
    pub fn called_to_posts(&self) -> BTreeSet<i32> {
        self.post_led.borrow().values().flat_map(|l| l.2.iter().map(|u| u.0)).collect()
    }

    /// The attack out, and with it the one weighed against it
    pub fn goals(&self) -> impl Iterator<Item = &Party> {
        std::iter::once(&self.goal).chain(&self.out)
    }

    /// `goals`, to change
    pub fn goals_mut(&mut self) -> impl Iterator<Item = &mut Party> {
        std::iter::once(&mut self.goal).chain(&mut self.out)
    }

    /// The place `u` is sent to by the goal it is on; none when it is on none
    pub fn goal_at(&self, u: i32) -> Option<Vec3> {
        self.goals().find_map(|p| p.raid.get(&u).copied())
    }

    /// Takes unit `u` into the army's body: its members are what the army's passes command.
    pub fn join(&mut self, u: i32) {
        // one new to the body has no order: it is given work at once (`army_rest`), not at the next round, up to 10 s on.
        // Raised from their wrecks between two rounds, the Warrior #5641 and the Grunt #3702 stood where they rose (sims
        // vp2-vp6, five idle stops at 12:37-19:33)
        if self.members.insert(u) {
            self.rested.insert(u);
        }
    }
    /// Lets unit `u` go from the army: out of the members, and off any chase (`hunt`) or raid party it was on.
    pub fn leave(&mut self, u: i32) {
        self.members.remove(&u);
        self.wing.remove(&u);
        self.bomb.remove(&u);
        self.hunt.remove(&u);
        self.goals_mut().for_each(|p| {
            p.raid.remove(&u);
        });
        self.lent.remove(&u);
        self.escort.remove(&u);
    }
    /// Whether `u` may leave to be mended: a member not on its way already, no scout plane, and on no attack of ours or an ally's
    /// nor called to a base (`lent`). An attack was found to win with every gun it was sent with, and goes when it is over.
    /// Priced one by one, hurt units left v1a238's three large attacks in the middle of their fights: 5,530 of 10,815 metal,
    /// 11,430 of 17,923 and 9,385 of 20,573 were first taken off for repairs, a quarter of it at 90% health or more, and all three
    /// broke 800 to 3,200 short of their targets, though they outweighed what met them
    pub fn may_mend(&self, u: i32) -> bool {
        self.members.contains(&u) && !self.mend.contains_key(&u) && !self.wing.contains(&u) && self.goal_at(u).is_none() && !self.lent.contains_key(&u)
    }
    /// Takes `u` off whatever the army's parts had it on while it goes to be mended: it stays a member (`Brain::mend`)
    pub fn off_for_mend(&mut self, u: i32) {
        let member = self.members.contains(&u);
        self.leave(u);
        if member {
            self.members.insert(u);
        }
        self.joined.remove(&u);
        self.hunt_guard.remove(&u);
        self.post.remove(&u);
        self.post_rid.remove(&u);
        self.slot.remove(&u);
        self.want.remove(&u);
        self.rested.remove(&u);
    }
    /// Whether the building the party is at has fallen: the one it was sent at, or found at a guessed spot, is no longer
    /// known (`known`). Its worth is then razed, once. A guessed spot where none was ever seen razed nothing.
    fn raid_fell(&mut self, known: impl Fn(i32) -> bool) -> bool {
        let fell = self.raid_prey.is_some_and(|e| !known(e));
        if fell {
            self.raid_razed += std::mem::take(&mut self.raid_now);
        }
        fell
    }
    /// The goal's next building still standing (`known`), after the one that fell: the party goes on to it. One passed over
    /// because it is gone already was razed with the goal. `None`: the whole field is razed. It is one more stop of their way, so
    /// they gather first and come to it as one: their stops were wiped, and the 47 of v1a250 (29,055 metal), still gathering when an
    /// extractor fell to others 20 s after they were sent, were each told a place 6,000 off at their own speed. The Blitzes were dead a
    /// minute before the Fatboys came; v1a241's largest, 78, the same
    fn raid_next(&mut self, known: impl Fn(i32) -> bool) -> Option<Vec3> {
        while let Some((id, at, worth)) = self.raid_field.pop_front() {
            if known(id) {
                (self.raid_prey, self.raid_now) = (Some(id), worth);
                // (the one that fell is no stop any more)
                let was = self.raid_at;
                self.raid_leg = self.raid_leg.filter(|l| l.d2(&was) > f32::EPSILON);
                self.raid_legs.retain(|l| l.d2(&was) > f32::EPSILON);
                self.raid_legs.push_back(at);
                self.raid.values_mut().for_each(|p| *p = at);
                return Some(at);
            }
            self.raid_razed += worth;
        }
        None
    }
    /// Whether unit `u` is one of the army's members.
    pub fn has(&self, u: i32) -> bool {
        self.members.contains(&u)
    }
    /// The members out of the body's orders by what they are on, for the log: `mend/hunt/goal/lent/escort/rest`
    pub fn away_as(&self) -> String {
        let mut n = [0usize; 6];
        for u in self.members.iter().filter(|u| self.away(u)) {
            let on = [self.mend.contains_key(u), self.hunt.contains_key(u), self.goal_at(*u).is_some(), self.lent.contains_key(u), self.escort.contains_key(u)];
            n[on.iter().position(|x| *x).unwrap_or(5)] += 1;
        }
        n.map(|x| x.to_string()).join("/")
    }
    /// Whether a goal may take `u`: one of the body, or one on a hunt or a goal of our own, which it then calls off and pays for
    /// (`hunts_cost`, `goal_cost`)
    fn may_go(&self, u: &i32) -> bool {
        !self.away(u)
            || (self.hunt.contains_key(u) || self.goal_at(*u).is_some())
                && !self.mend.contains_key(u)
                && !self.lent.contains_key(u)
                && !self.escort.contains_key(u)
                && !self.wing.contains(u)
    }
    /// out of the body's orders: on a chase, a raid, a scouting run or ahead of a constructor
    pub fn away(&self, u: &i32) -> bool {
        self.mend.contains_key(u) || self.hunt.contains_key(u) || self.goal_at(*u).is_some() || self.lent.contains_key(u) || self.escort.contains_key(u) || self.scout.is_some_and(|(s, _, _)| s == *u) || self.wing.contains(u)
    }
}

/// The part of the enemy force taken once a frame (`Brain::enemy_ctx`): their units seen, our buildings, and their
/// budget spread over their mix.
#[derive(Default)]
pub struct EnemyCtx {
    /// their army as it stands now, without what they make while it comes (`budget_m` has both)
    pub standing_m: f32,
    pub seen: Vec<(i32, f32)>,
    pub base: Vec<(i32, f32)>,
    pub scaled: Vec<(i32, f32)>,
    /// metal they earned that nothing of theirs we have seen or killed accounts for: what a look at them would place
    pub unplaced_m: f32,
    /// metal of their army whose place we don't know now: the estimate (or the fighters seen, if more) less the fighters
    /// in our sight or on our radar this moment - one seen once and gone stands somewhere we don't know (rs114: `unseen=0`
    /// from f=7200 with 282 of BARb's army never seen; owner 2026-11-30 "WHY NO RADAR", #135)
    pub unknown_m: f32,
    /// their army we cannot rule out: with nothing of their base ever seen, the pace seen (a raider or two) says
    /// nothing of what their lab turned out, so all metal we can't place may be army, as much as their lab could make.
    /// Weighed only where a loss ends the game (the commander's jobs): the army's fights take the estimate (rs124)
    pub bound_m: f32,
    /// the estimate the `scaled` mix is spread over (`bound_m` scales it)
    pub budget_m: f32,
    /// the metal we can't place that is not their army either: their army estimate less the fighters seen is the army
    /// we have not seen, the rest of `unplaced_m` stands as buildings somewhere we have not looked (their store too)
    pub static_unseen_m: f32,
}

/// The kinds among `kinds` that do any damage to a raider, `dps` being one kind's against it, each asked once
fn that_hurt(kinds: impl Iterator<Item = i32>, dps: impl Fn(i32) -> f32) -> std::collections::BTreeSet<i32> {
    let mut all: std::collections::BTreeSet<i32> = kinds.collect();
    all.retain(|&k| dps(k) > 0.0);
    all
}

/// The seconds a hunt adds to a hunter's walk to where the body goes: from the meeting (`goal.0`) less from where it
/// stands (`goal.1`), and never more than its walk out `out`, as it can come back the way it went. With no goal it walks
/// back to where it stood. A meeting point the ground gives no way from read as a walk of a billion seconds: v1a110
/// f=14107, two Rovers left at `away=517380832` with one hunter 17 s off, 2,796 hunts of that game over 100,000
fn way_back(out: f32, goal: Option<(f32, f32)>) -> f32 {
    goal.map_or(out, |(there, here)| (there - here).max(0.0).min(out))
}

/// The side's fighting mix: our own units and our allies'. While we have no fighter `own` is only what our labs could make
/// (`guessed`), a stand-in for nothing to shoot at, so standing allies take its place.
fn side_mix(own: Vec<(i32, f32)>, guessed: bool, allies: &[(i32, f32)]) -> Vec<(i32, f32)> {
    if allies.is_empty() {
        return own;
    }
    let mut m: BTreeMap<i32, f32> = if guessed { BTreeMap::new() } else { own.into_iter().collect() };
    for &(k, n) in allies {
        *m.entry(k).or_default() += n;
    }
    m.into_iter().collect()
}

/// The nearest place to `from` on the way to `home` that `holds` (we are the stronger there): `from` itself where it does, else
/// found by halving to within `near`, and `home` where nothing before it does. An army that is weaker where it stands steps back
/// that far; all the way home it gave up every place in between and walked back out minutes later (Forge, 2026-12-30: 23 turns
/// home from 10:00 to 50:43, 12 of them weaker where it stood)
fn falls_back(from: Vec3, home: Vec3, near: f32, holds: impl Fn(Vec3) -> bool) -> Vec3 {
    if holds(from) {
        return from;
    }
    let way = home.sub(&from);
    let whole = from.d2(&home);
    let (mut bad, mut good) = (0.0f32, 1.0f32);
    while (good - bad) * whole > near.max(1.0) {
        let mid = (bad + good) / 2.0;
        if holds(from.add(&way.scale(mid))) {
            good = mid;
        } else {
            bad = mid;
        }
    }
    if good >= 1.0 { home } else { from.add(&way.scale(good)) }
}

#[cfg(test)]
mod side_mix_tests {
    use super::side_mix;

    /// Four allied armies are one side's: a kind both hold is counted together, and a guess gives way to who stands.
    #[test]
    fn allies_fighters_stand_with_ours() {
        assert_eq!(side_mix(vec![(1, 2.0)], false, &[(1, 3.0), (2, 4.0)]), vec![(1, 5.0), (2, 4.0)]);
        assert_eq!(side_mix(vec![(7, 1.0)], true, &[(2, 4.0)]), vec![(2, 4.0)]);
    }

    /// Without allies (a 1v1, or none with a fighter yet) nothing changes, the guess included.
    #[test]
    fn alone_the_mix_is_our_own() {
        assert_eq!(side_mix(vec![(1, 2.0)], false, &[]), vec![(1, 2.0)]);
        assert_eq!(side_mix(vec![(7, 1.0)], true, &[]), vec![(7, 1.0)]);
    }
}

#[cfg(test)]
mod way_back_tests {
    use super::*;

    /// v1a110 T0: a Valiant (1) shoots only aircraft and can't hunt a Rover; a Rascal (2) can. Against a plane the
    /// Valiant hunts and the Rascal doesn't
    #[test]
    fn only_who_can_hurt_a_raider_hunts_it() {
        let hunters = |dps: fn(i32) -> f32| that_hurt([1, 2, 1].into_iter(), dps).into_iter().collect::<Vec<_>>();
        assert_eq!(hunters(|k| if k == 2 { 40.0 } else { -0.0 }), vec![2]);
        assert_eq!(hunters(|k| if k == 1 { 90.0 } else { 0.0 }), vec![1]);
    }

    /// v1a110 f=14107: no way found from the meeting point, though the hunter gets there in 17 s
    #[test]
    fn a_hunter_can_always_come_back_the_way_it_went() {
        assert_eq!(way_back(17.0, Some((1.0e9, 20.0))), 17.0);
    }

    /// The opposite: a meeting off the body's way still costs its own detour, and one on the way costs none
    #[test]
    fn a_detour_costs_what_it_adds() {
        assert_eq!(way_back(17.0, Some((30.0, 20.0))), 10.0);
        assert_eq!(way_back(17.0, Some((10.0, 27.0))), 0.0);
        assert_eq!(way_back(17.0, None), 17.0);
    }
}

/// What a front (its stake, what comes at it, the towers' dps and health there) loses while the body stands as `left` in
/// place of `with` for `secs` of the horizon `h`: its stake times the share of it no longer held. The part `tied` of their
/// army is in the fight those gone are at, and can't come here meanwhile: counted in both, their whole army held its base
/// and came at the front left behind, and v1a210 refused its largest target in 159 looks from 20:00 to 30:00, nearly all of
/// them fights it won (30 for 10 buildings, `us=6821 them=4762`, `held=9555` over `worth=3361`)
fn front_lost(front: (f32, f32, f32, f32), with: Force, left: Force, tied: f32, secs: f32, h: f32) -> f32 {
    let (stake, comes, dps, hp) = front;
    let gone = (stake, comes * (1.0 - tied), dps, hp);
    (front_goes(gone, left) - front_goes(front, with)).max(0.0) * (secs / h.max(1.0 / FPS)).min(1.0)
}

/// What a front loses over the horizon with the body `with` there: its stake at the share of what comes that it doesn't hold
fn front_goes((stake, comes, dps, hp): (f32, f32, f32, f32), with: Force) -> f32 {
    stake * (1.0 - share(Force { dps: dps + with.dps, hp: hp + with.hp }.strength(), comes))
}

/// The part of their army (`mix`: kind, number) met in a fight (`met`, its towers and all), by worth: 0 none, 1 all of it
fn tied_part(mix: &[(i32, f32)], met: &[(i32, f32)], worth: impl Fn(i32) -> f32) -> f32 {
    let all: f32 = mix.iter().map(|&(k, n)| n * worth(k)).sum();
    let there = |k: i32| met.iter().filter(|m| m.0 == k).map(|m| m.1).sum::<f32>();
    let tied: f32 = mix.iter().map(|&(k, n)| there(k).min(n) * worth(k)).sum();
    if all > 0.0 { tied / all } else { 0.0 }
}

#[cfg(test)]
mod front_lost_tests {
    use super::*;

    /// v1a194 to 10:00: a hunt told 332 took one of the two units at a line worth 23,138 for 46 s, and paid nothing for it
    #[test]
    fn a_hunter_off_a_thin_line_costs_more_than_a_small_hunt_brings() {
        let one = Force { dps: 50.0, hp: 500.0 };
        let two = Force { dps: 100.0, hp: 1000.0 };
        assert!(front_lost((23138.0, 300.0, 0.0, 0.0), two, one, 0.0, 92.0, 600.0) > 332.0);
    }

    /// An attack that meets most of their army leaves little to come at the front it left; one that meets a few of them leaves
    /// the front in nearly all its danger. Towers met are no part of the army that could come
    #[test]
    fn who_defends_their_base_does_not_come_at_our_front() {
        let (two, one) = (Force { dps: 100.0, hp: 1000.0 }, Force { dps: 50.0, hp: 500.0 });
        let lost = |tied: f32| front_lost((23138.0, 300.0, 0.0, 0.0), two, one, tied, 200.0, 600.0);
        assert!(lost(0.0) > 332.0 && lost(0.9) == 0.0);
        assert!(lost(0.05) > 0.8 * lost(0.0), "{} {}", lost(0.05), lost(0.0));
        let mix = [(1, 10.0), (2, 5.0)];
        assert_eq!(tied_part(&mix, &[(1, 10.0), (9, 40.0)], |_| 100.0), 10.0 / 15.0);
        assert_eq!(tied_part(&mix, &[(2, 50.0)], |_| 100.0), 5.0 / 15.0);
        assert_eq!(tied_part(&[], &[(2, 50.0)], |_| 100.0), 0.0);
    }

    /// The other side: a line towers hold, one with a large body, one nothing comes at, and a short absence cost little, so
    /// raiders in our base are still hunted (v1a110: hunts refused while four Pawns took five of our extractors)
    #[test]
    fn a_hunter_off_a_line_held_without_it_is_nearly_free() {
        let one = Force { dps: 50.0, hp: 500.0 };
        let (many, less) = (Force { dps: 1000.0, hp: 10000.0 }, Force { dps: 950.0, hp: 9500.0 });
        let thin = front_lost((23138.0, 300.0, 0.0, 0.0), one, Force { dps: 0.0, hp: 0.0 }, 0.0, 92.0, 600.0);
        assert!(front_lost((23138.0, 300.0, 0.0, 0.0), many, less, 0.0, 92.0, 600.0) < thin / 10.0);
        assert!(front_lost((23138.0, 300.0, 1000.0, 9000.0), one, Force { dps: 0.0, hp: 0.0 }, 0.0, 92.0, 600.0) < thin / 10.0);
        assert!(front_lost((23138.0, 300.0, 0.0, 0.0), one, Force { dps: 0.0, hp: 0.0 }, 0.0, 9.2, 600.0) < thin / 9.0);
        assert_eq!(front_lost((23138.0, 0.0, 0.0, 0.0), one, one, 0.0, 92.0, 600.0), 0.0);
    }
}

/// Whether a kind is one of our fighters, whose time and kills `fought_record` counts: mobile, armed, no builder.
pub(super) fn fights(d: &Def) -> bool {
    d.mobile && d.is_armed() && !d.builder && !d.commander
}

/// What a unit worth `c` earns a second: its forecast `v` over the horizon `h` and all our fighters' record together, the
/// record (worth destroyed, worth times seconds) read in lives of such a unit.
fn earned_rate(v: f32, h: f32, c: f32, (took, spent): (f32, f32)) -> f32 {
    (v + took) / (h + spent / c.max(1.0)).max(1.0 / FPS)
}

/// The seconds until a hunter is on its raider, by going for the raider itself: its walk to where the raider is, where that
/// one `stays` that long; else it is run down from behind, at the speed the hunter has over it, before it is home. None
/// where it gets away. (`walk`: the hunter's own seconds to its reach of it.)
fn on_it(walk: f32, speed: f32, foe: f32, stays: f32, home: f32) -> Option<f32> {
    if walk <= stays {
        return Some(walk);
    }
    // along: a chase from behind closes at the difference of the two speeds
    let t = walk * speed / (speed - foe).max(f32::EPSILON);
    (speed > foe && t <= home).then_some(t)
}

/// Where a hunter is sent (`hunter_goes`)
#[derive(Debug, PartialEq)]
enum Goes {
    /// at the raider itself, followed as it moves
    Raider,
    /// to where it was heard hitting us
    Heard,
    /// to where it was last seen, for an ally's hunt
    There,
    /// to guard our building nearest to where it was last seen
    Guard,
}

/// Where a hunter goes: at its raider while that is seen, faster than it or not, and only without sight of it to a place.
/// Until v1a204 a slower one waited at the building the raider was foreseen to come to next; it came to 11-19% of them
fn hunter_goes(seen: bool, heard: bool, lent: bool) -> Goes {
    match (seen, heard, lent) {
        (true, ..) => Goes::Raider,
        (_, true, _) => Goes::Heard,
        (_, _, true) => Goes::There,
        _ => Goes::Guard,
    }
}

#[cfg(test)]
mod on_it_tests {
    use super::*;

    /// v1a203: a hunter slower than its raider goes for the raider, not for the building it was foreseen at
    #[test]
    fn a_seen_raider_is_gone_for_by_the_slower_too() {
        assert_eq!(hunter_goes(true, false, false), Goes::Raider);
        assert_eq!(hunter_goes(true, false, true), Goes::Raider);
        // a Stout (75) and an Incisor (85) at our extractors: met after the Stout's own walk
        assert_eq!(on_it(20.0, 75.0, 85.0, f32::INFINITY, 40.0), Some(20.0));
    }

    /// The opposite cases: one out of sight is waited for or gone to where it was heard, and one that runs home is chased
    /// only by a faster hunter that has it before it is there
    #[test]
    fn an_unseen_raider_is_waited_for_and_one_running_home_let_be() {
        assert_eq!(hunter_goes(false, false, false), Goes::Guard);
        assert_eq!(hunter_goes(false, true, false), Goes::Heard);
        assert_eq!(hunter_goes(false, false, true), Goes::There);
        assert_eq!(on_it(20.0, 75.0, 85.0, 0.0, 1000.0), None);
        assert_eq!(on_it(10.0, 100.0, 50.0, 0.0, 30.0), Some(20.0));
        assert_eq!(on_it(10.0, 100.0, 50.0, 0.0, 10.0), None);
        // a worker whose work is done before the hunter is there runs home from then on
        assert_eq!(on_it(10.0, 40.0, 50.0, 5.0, 30.0), None);
    }
}

/// What a hunt's hunters give up by being away, each as (its forecast worth over the horizon `h`, its own worth, its seconds
/// away): the seconds at what our fighters really earned (`earned_rate`), as a goal's party pays
pub(super) fn time_away(hunters: &[(f32, f32, f32)], h: f32, record: (f32, f32)) -> f32 {
    hunters.iter().map(|&(told, c, secs)| earned_rate(told, h, c, record) * secs).sum()
}

#[cfg(test)]
mod earned_tests {
    use super::*;

    /// v1a203: a hunter told dear is charged what fighters earned, and a far or large hunt still costs its whole time
    #[test]
    fn hunters_are_charged_what_fighters_earned() {
        let (c, h) = (150.0, 600.0);
        let record = (0.23 * 40_000.0, 40_000.0 * c);
        let one = |secs: f32| time_away(&[(5.47 * h, c, secs)], h, record);
        assert!(one(60.0) < 0.35 * 60.0, "{}", one(60.0));
        assert!((one(120.0) - 2.0 * one(60.0)).abs() < 0.01);
        assert!((time_away(&[(5.47 * h, c, 60.0); 20], h, record) - 20.0 * one(60.0)).abs() < 0.1);
        assert_eq!(time_away(&[], h, record), 0.0);
    }

    /// v1a198's record: 0.23 a unit-second. A forecast of 5.47 is brought down to it and one of 0.08 up to it
    #[test]
    fn time_away_costs_what_fighters_earned() {
        let (c, h) = (150.0, 600.0);
        let record = (0.23 * 40_000.0, 40_000.0 * c);
        for told in [0.08, 5.47] {
            let r = earned_rate(told * h, h, c, record);
            assert!((r - 0.23).abs() < 0.1, "{told} read as {r}");
        }
        // the other side: fighters that earn a lot at home are dear to send away, and before any fight the forecast stands
        assert!(earned_rate(0.08 * h, h, c, (3.0 * 40_000.0, 40_000.0 * c)) > 2.5);
        assert_eq!(earned_rate(0.5 * h, h, c, (0.0, 0.0)), 0.5);
    }
}

/// What a member worth `c` holds of a decision that brings `rate` a second by the `m` metal it takes to carry out: its
/// metal's share, and nothing where there is no body to be a member of
fn body_share(rate: f32, m: f32, c: f32) -> f32 {
    if m > 0.0 { rate * c / m } else { 0.0 }
}

#[cfg(test)]
mod body_share_tests {
    use super::*;

    /// v1a110's empty body: every fighter out on a post or a hunt, and each read as worth 10 billion at home
    #[test]
    fn a_member_of_no_body_holds_nothing() {
        assert_eq!(body_share(20.0, 0.0, 147.0), 0.0);
    }

    /// The opposite, v1a26 39:23: a body that stands keeps its members, each by its metal
    #[test]
    fn a_member_of_a_standing_body_holds_its_share() {
        assert_eq!(body_share(20.0, 1000.0, 100.0), 2.0);
    }
}

/// `Brain::force_ctx`: the per-frame part of a unit's force value.
pub struct ForceCtx {
    them: Vec<(i32, f32)>,
    us: Vec<(i32, f32)>,
    ours: Force,
    en: Force,
    raid: Option<RaidCtx>,
    /// the commanders as the fighters their armies meet at home (`home_guard`): ours against their mix, theirs against ours
    com: (Force, Force),
    /// their units seen and their budget's mix (`EnemyCtx`), each with its `MixSum` against `us` and its dps on our base
    seen: Vec<(i32, f32, MixSum, f32)>,
    scaled: Vec<(i32, f32, MixSum, f32)>,
    /// each of `fighters` with its `MixSum` against `us`
    answer: Vec<(i32, MixSum)>,
    /// their armed buildings we know, by kind, each with its `MixSum` against `us`: what holds their half beside their
    /// army and their commander (`force_value_t`)
    towers: Vec<(i32, f32, MixSum)>,
    /// what our own raid tours (`our_raid_takes`): their buildings and the spots they hold, and what guards them; taken
    /// at the first ask of the frame, and each kind's take once per count
    prey: std::cell::RefCell<Option<std::rc::Rc<Prey>>>,
    took: std::cell::RefCell<BTreeMap<(i32, u32), f32>>,
    /// the tours' walks, their lengths by move type and between which places: a tour of one more of a kind, or of another
    /// kind that walks the same, goes the same way
    legs: std::cell::RefCell<crate::det::HashMap<(i32, [u32; 4]), f32>>,
}

/// Their side as our raid meets it: each building or held spot (place, kind, its cost, its worth with what it makes over
/// the horizon), their towers and their commander where it was last seen (else at home)
pub(super) struct Prey {
    pub(super) at: Vec<(Vec3, i32, f32, f32)>,
    pub(super) guards: Vec<(Vec3, i32)>,
    /// `there`, by move type and reach
    pub(super) open: std::cell::RefCell<BTreeMap<(i32, u32), std::rc::Rc<Vec<(Vec3, i32, f32, f32)>>>>,
}

impl Prey {
    /// The targets a raid of ours can be for: those its guns get to (`gets`, the ground's answer from our start)
    /// of a unit of move type `pt` and reach `reach`, looked up once for all the kinds and counts that share both: asked for
    /// each, it was 1.08 ms of a tour's 1.12, some 180 tours in one thought about the next lab, two thirds of thoughts of 200-260 ms
    /// (v1a240 replayed 8:00-16:00; owner, 2026-12-30: "resolve the brain freeze you get in matches against real players")
    pub(super) fn there(&self, pt: i32, reach: f32, gets: impl Fn(Vec3) -> bool) -> std::rc::Rc<Vec<(Vec3, i32, f32, f32)>> {
        let mut open = self.open.borrow_mut();
        open.entry((pt, reach.to_bits())).or_insert_with(|| std::rc::Rc::new(self.at.iter().filter(|x| gets(x.0)).copied().collect())).clone()
    }
}

impl ForceCtx {
    /// the enemy mix the fights are weighed against (`decide --labs` prints it)
    pub fn them(&self) -> &[(i32, f32)] {
        &self.them
    }

    /// our mix the fights are weighed with
    pub fn us(&self) -> &[(i32, f32)] {
        &self.us
    }
}

/// `dps_vs(a, us)` kept as its sums, so the dps against `us` with `n` more of one kind is the one kind's term changed:
/// every other kind's term does not depend on it (a blast's share of one kind follows that kind's own count).
///
/// A shot is spent whole on the one it hits, so the fire a mix takes is the time it takes to go through all of it,
/// kind by kind: `time`, the sum of each kind's health over the dps on it (whole shots, `Defs::dps_n`: a shot kills at
/// most the health it hits). Their mean dps on it is its health over that time. Averaged by health instead (each kind's
/// dps weighted by its share of the health), a Tick soaking a whole 500-damage shell counted as 50 of health, a fiftieth
/// of the shell: one Titan and ten Ticks read 483 a reload against a Tremor-like 500 shell, where shot by shot they take
/// 36 shells, 375 a reload (owner, 2026-12-20: "a unit that costs 50 metal absorbs a 500 dmg projectile, the leftover
/// value is 450"; sim dc_3, 26:00-36:00: every tier-1 and tier-2 fighter refused beside a Gantry making one Titan at a
/// time, 30,000 metal in the store)
#[derive(Clone, Copy, Default)]
pub struct MixSum {
    /// the seconds of one shooter's fire the mix takes to go through what it reaches
    time: f32,
    /// the health it reaches, and all the health it can hurt (what it never reaches shields the rest no more than it is
    /// in the mix: its share of the health stands in no line of fire)
    reached: f32,
    all: f32,
}

impl MixSum {
    /// `hpw` of health whose kind takes `dps` (whole shots) for the share `r` of its life it is reached
    fn add(&mut self, hpw: f32, dps: f32, r: f32) {
        if dps > 0.0 && hpw > 0.0 {
            self.all += hpw;
            if r > 0.0 {
                self.time += hpw / (dps * r);
                self.reached += hpw;
            }
        }
    }

    /// the sums with `old` (one kind's part, as `add` gave it) taken out and `new` put in
    fn swap(self, old: MixSum, new: MixSum) -> MixSum {
        MixSum {
            time: (self.time - old.time + new.time).max(0.0),
            reached: (self.reached - old.reached + new.reached).max(0.0),
            all: (self.all - old.all + new.all).max(0.0),
        }
    }

    /// one shooter's mean dps on the mix: the health it reaches over the time it takes, for the share of the health it
    /// reaches
    fn rate(&self) -> f32 {
        if self.time > 0.0 && self.all > 0.0 {
            self.reached / self.time * (self.reached / self.all)
        } else {
            0.0
        }
    }
}

/// The share of a fight a gun of reach `own` fires against one of reach `theirs`: the ground it covers of what theirs covers,
/// (own / theirs) squared; all of it where it is not outranged. It takes the place of a walk under fire worked out from
/// speed, turn rate, health and how many walk: put to 362 decided fights of 4v4 replays the forecast with that walk called
/// 71 % right and 51 % of those near even in metal, with this 77 % and 65 %; on 140 of 1v1 replays, looked at only after the
/// rule was picked, 71 and 59 % against 77 and 76 % (PROGRESS.md, 2026-12-30). Those were armies that walk (`walks`). A tower
/// never comes closer: one outranged fires nothing at who stands out of its reach. Told to fire half the fight on a Mauser (820)
/// from 600, towers made artillery worth little more than a Bull's short gun, and v1a266 met 136,000 metal of armed buildings with
/// none in 47 minutes (owner, 2027-01-01: "you dont build t2 artillery to counter enemy porc")
fn reach_share(own: f32, theirs: f32, walks: bool) -> f32 {
    if own >= theirs {
        1.0
    } else if !walks {
        0.0
    } else {
        (own / theirs).powi(2)
    }
}

#[cfg(test)]
mod reach_tests {
    use super::reach_share;

    /// A gun outranged fires for less of the fight the further it is outranged, by the square: a Grunt's 200 on a Rocketeer's
    /// 475 for a sixth of it. Two armies of one metal then rank as they did in the replays: read at full fire, damage and
    /// health for the metal set the short cheap guns first, against what they did (rank agreement -0.64, 19 kinds)
    #[test]
    fn an_outranged_gun_fires_for_the_ground_it_covers() {
        assert!((reach_share(200.0, 400.0, true) - 0.25).abs() < 1e-6);
        assert!(reach_share(200.0, 475.0, true) < reach_share(300.0, 475.0, true));
    }

    /// The opposite case, so the rule isn't overdone: a gun not outranged fires for all of it and no more, and one outranged
    /// a little loses little, never everything (the walk it replaced read none at all for one no faster than its target)
    #[test]
    fn a_gun_not_outranged_fires_for_all_of_it() {
        assert_eq!(reach_share(400.0, 400.0, true), 1.0);
        assert_eq!(reach_share(650.0, 380.0, true), 1.0);
        assert!(reach_share(380.0, 400.0, true) > 0.9);
    }

    /// A tower of 600 fires nothing at a Mauser shooting it from 820. The opposites: at a Bull that must come into its reach it fires
    /// all the fight, and a walker of the same 600 still closes in on the Mauser
    #[test]
    fn a_tower_outranged_fires_nothing() {
        assert_eq!(reach_share(600.0, 820.0, false), 0.0);
        assert_eq!(reach_share(600.0, 460.0, false), 1.0);
        assert!(reach_share(600.0, 820.0, true) > 0.5);
    }
}

/// `Brain::raid_ctx`: the raid on our side (`inv`), our army (`mine`) and its force against it (`ours`), and what the
/// raid stands to take (`stake`).
struct RaidCtx {
    inv: Vec<(i32, f32)>,
    mine: Vec<(i32, f32)>,
    ours: Force,
    stake: f32,
    /// the raid as whole raiders (at least one), our army's force against it without the commander, and what the raid takes
    /// before it meets anything that beats it, times the chance that it comes (`raid_takes`)
    whole: Vec<(i32, f32)>,
    army: Vec<(i32, f32)>,
    alone: Force,
    far: f32,
    /// all our buildings and what they would make over the horizon: what the raid could take at most (told, `raid_expects`)
    owned: f32,
}

/// A force as the square law sees it: total damage per second against the other side, total health.
#[derive(Debug, Clone, Copy, Default)]
pub struct Force {
    pub dps: f32,
    pub hp: f32,
}

impl Force {
    /// The force's square-law strength: the square root of its damage a second times its hit points (0 for a
    /// negative product), the number `share` sets against the other side's.
    pub fn strength(&self) -> f32 {
        (self.dps * self.hp).max(0.0).sqrt()
    }

    /// A raid on `self` (what stays home) by `raiders` over `secs`, by the square law solved exactly: the raiders' share
    /// left is y(t) = cosh(kt) - r sinh(kt), with k = sqrt(home dps / raider hp x raider dps / home hp) and r the strength
    /// ratio home over raiders. They fire at y of their dps until they are dead (r > 1, at tanh(kt) = 1/r) or the home
    /// falls (r < 1, at tanh(kt) = r, after which sqrt(1 - r^2) of them raze on). Returns the seconds of their whole
    /// fire (the integral of y) and the share of them dead at the end. Both sides meet at r = 1 (1/k seconds), where
    /// the rule it replaces jumped from their hp over the home's dps to the whole trip: sim es29 f=17257-17287
    /// `home_lost=7970` then `979` with their army 1,418 and 1,430, the army turned between raid and attack 10 times in
    /// minute 10 and its 24 members were sent 442 times (the `rate` and `swing` refusals)
    pub fn raided(&self, raiders: &Force, secs: f32) -> (f32, f32) {
        let secs = secs.max(0.0) as f64;
        if secs <= 0.0 || raiders.hp <= 0.0 || raiders.dps <= 0.0 {
            return (0.0, 0.0);
        }
        if self.dps <= 0.0 || self.hp <= 0.0 {
            return (secs as f32, 0.0);
        }
        let k = ((self.dps as f64 / raiders.hp as f64) * (raiders.dps as f64 / self.hp as f64)).sqrt();
        let r = self.strength() as f64 / raiders.strength() as f64;
        // the end of the fight: their death (r > 1), the home's (r < 1), never at r = 1 (both fade together)
        let end = if r > 1.0 {
            (1.0 / r).atanh() / k
        } else if r < 1.0 {
            r.atanh() / k
        } else {
            f64::INFINITY
        };
        let t = secs.min(end);
        // y and its integral in exponentials, stable at r near 1: ((1-r)e^kt + (1+r)e^-kt) / 2
        let (ep, em) = ((k * t).exp(), (-k * t).exp());
        let y = ((1.0 - r) * ep + (1.0 + r) * em) / 2.0;
        let fire = ((1.0 - r) * (ep - 1.0) + (1.0 + r) * (1.0 - em)) / (2.0 * k);
        // the home fell before the trip's end: what is left of them razes on, unopposed
        let fire = fire + if r < 1.0 && secs > t { (1.0 - r * r).sqrt() * (secs - t) } else { 0.0 };
        (fire as f32, (1.0 - y.max(0.0)).min(1.0) as f32)
    }
}

/// Whether `p` is ground held by the buildings `ours`: nearer one of them than any of `theirs` known; with none of theirs
/// known, nearer one of ours than their base or on our half; with none of ours, on our half
fn holds(p: Vec3, home: Vec3, enemy_home: Vec3, ours: &[Vec3], theirs: &[Vec3]) -> bool {
    let near = |at: &[Vec3]| at.iter().map(|q| q.d2(&p)).fold(f32::INFINITY, f32::min);
    let half = p.d2(&home) < p.d2(&enemy_home);
    if ours.is_empty() {
        half
    } else if theirs.is_empty() {
        half || near(ours) < p.d2(&enemy_home)
    } else {
        near(ours) < near(theirs)
    }
}

/// Our share of what is fought over when two forces meet: the square law's strength ratio squared, as the share of
/// the total (a force twice as strong ends the fight with sqrt(3)/2 of itself; the other with nothing).
pub fn share(ours: f32, theirs: f32) -> f32 {
    let (a, b) = (ours * ours, theirs * theirs);
    if a + b <= 0.0 {
        0.5
    } else {
        a / (a + b)
    }
}

/// How much more of what is fought over `add` holds beside `ours` against `theirs` (`share`): whatever its speed
fn more_held(ours: &Force, add: &Force, theirs: f32) -> f32 {
    let with = Force { dps: ours.dps + add.dps, hp: ours.hp + add.hp };
    share(with.strength(), theirs) - share(ours.strength(), theirs)
}

#[cfg(test)]
mod more_held_tests {
    use super::{more_held, Force};

    /// the first fighter of a side without an army holds a part of what lies open, the tenth beside nine less than it, and
    /// one that can't hurt them nothing
    #[test]
    fn the_first_fighter_holds_something() {
        let bot = Force { dps: 14.0, hp: 740.0 };
        let theirs = 200.0;
        let first = more_held(&Force::default(), &bot, theirs);
        assert!(first > 0.15 && first < 0.25, "{first}");
        let nine = Force { dps: 9.0 * bot.dps, hp: 9.0 * bot.hp };
        let tenth = more_held(&nine, &bot, theirs);
        assert!(tenth > 0.0 && tenth < first, "{tenth}");
        assert_eq!(more_held(&Force::default(), &Force { dps: 0.0, hp: 740.0 }, theirs), 0.0);
    }
}

/// Our force at a post against what it fights there: the guard (their mix) and the raider (its own kind). Our damage
/// is what it deals over the time it takes to kill both, each at our rate against it: weighed against the whole mix
/// alone, a post of 12 read `a=2269` against `gs=2212` and was kept on a Poison Arrow it needed 563 s to kill
/// (`t_fight=563`), counted as covering it while it killed two labs, nine Construction Bots and the Solars round them
/// (v1a52 f=53767-55500, 29:50-30:35), and the body walked 3,000 away to Negotiators
pub fn facing(mix: Force, rd: Force, g_hp: f32, r_hp: f32) -> Force {
    let t = g_hp / mix.dps.max(f32::EPSILON) + r_hp / rd.dps.max(f32::EPSILON);
    if g_hp + r_hp <= 0.0 {
        return mix;
    }
    Force { dps: (g_hp + r_hp) / t.max(f32::EPSILON), hp: mix.hp }
}

/// What the armies fight over: both economies' income over the horizon (the value an extractor is built for), theirs
/// taken as ours while unseen - a player's worst case.
pub fn stakes_of(b: &Brain) -> f32 {
    let inc = b
        .m_inc
        .max(b.def(b.our_com).map(|c| c.make_m).unwrap_or(0.0));
    2.0 * inc * b.h
}

/// The ground distance (x and z only) from `p` to the nearest point of the segment `a`-`b`: whether a walk or a
/// line between two places passes within a reach of something standing beside it.
fn seg_dist(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    let l2 = dx * dx + dz * dz;
    let t = if l2 > 0.0 {
        (((p.x - a.x) * dx + (p.z - a.z) * dz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (qx, qz) = (a.x + t * dx, a.z + t * dz);
    ((p.x - qx).powi(2) + (p.z - qz).powi(2)).sqrt()
}

/// Whether a look from `l` with sight `r` held the start `p` with all its builder's `reach` around it: their first
/// buildings stand within that reach, so only then does a look that saw none of them rule the start out. Read as
/// within sight plus reach, a look 670 from their start with sight 635 ruled it out unseen, and the army hunted a
/// guess 2,000 from their base to the end (sim jq3). The one test for it: the scout, their base and the gate's log
pub(crate) fn look_holds(l: &Vec3, r: f32, p: &Vec3, reach: f32) -> bool {
    l.d2(p) + reach <= r
}

/// Whether a scout with sight `los` has something to see at `p`: no look made holds it, and no ally's scout is on its way to
/// within its own sight of it (`ally_scouts`): what that one sees, we see
pub(crate) fn look_open(looked: &[(Vec3, f32, i32)], ally_scouts: &[(Vec3, f32)], p: &Vec3, los: f32) -> bool {
    !looked.iter().any(|(l, r, _)| l.d2(p) < los.max(*r)) && !ally_scouts.iter().any(|(l, r)| l.d2(p) < *r)
}

/// A scout of our side with sight `los` died at `died`, `seen` of theirs known by then: the road past it is held until we know
/// more, or until one of ours sees the place when another died within a sight of it before (`Army::scout_dead`)
pub(crate) fn road_fell(dead: &mut Vec<(Vec3, f32)>, died: Vec3, los: f32, seen: f32) {
    let again = dead.iter().any(|(p, _)| p.d2(&died) <= los);
    dead.push((died, if again { f32::INFINITY } else { seen }));
}

/// How far along the straight way from `a` to `b` it first comes within `r` of `c` (over the ground), or none when it
/// never does. `a` is outside the circle
fn enters(a: Vec3, b: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let len = a.d2(&b);
    if len <= f32::EPSILON {
        return None;
    }
    let (ux, uz) = ((b.x - a.x) / len, (b.z - a.z) / len);
    // how far along the way its nearest point to `c` is, and how far from `c` that point is, squared
    let along = (c.x - a.x) * ux + (c.z - a.z) * uz;
    let off2 = a.d2(&c).powi(2) - along * along;
    let half2 = r * r - off2;
    if half2 <= 0.0 {
        return None;
    }
    let s = along - half2.sqrt();
    (s >= 0.0 && s <= len).then_some(s)
}

/// Whether a Commander out of sight is still taken to be `at` its last place: until one of the `party` (place, sight) has it in sight.
/// Unseen for some seconds it was gone from the goals, and 27 fighters 700 from it were turned away 20 s out, the Commander alive; booked
/// as 13,747 told and nothing taken, it cut what later attacks were worth to 6-9 % for 17 minutes (v1a265 6:01)
fn still_there(at: Vec3, mut party: impl Iterator<Item = (Vec3, f32)>) -> bool {
    !party.any(|(p, los)| p.d2(&at) <= los)
}

#[cfg(test)]
mod still_there_tests {
    use super::still_there;
    use crate::game::Vec3;

    /// v1a265 6:21: nobody of the party has looked yet, so it goes on; once one has and nobody is there, he is gone
    #[test]
    fn a_commander_out_of_sight_is_looked_for_where_he_was() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        assert!(still_there(at(700.0), [(at(0.0), 400.0), (at(100.0), 500.0)].into_iter()));
        assert!(!still_there(at(700.0), [(at(0.0), 400.0), (at(350.0), 400.0)].into_iter()));
    }
}

/// Those of ours (kind, place, how far it can fire within the time asked) who can fire at `at`, by kind: the same measure as theirs
/// who can (`them_in`)
fn fires_at(ours: &[(i32, Vec3, f32)], at: Vec3) -> Vec<(i32, f32)> {
    super::econ::merge_kinds(&ours.iter().filter(|o| o.1.d2(&at) <= o.2).map(|o| (o.0, 1.0)).collect::<Vec<_>>())
}

#[cfg(test)]
mod fires_at_tests {
    use super::fires_at;
    use crate::game::Vec3;

    /// v1a264 116:22: a crowd is judged as the crowd it is, and one that stands alone still alone
    #[test]
    fn a_fighter_is_judged_with_those_beside_it() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let ours: Vec<(i32, Vec3, f32)> = (0..200).map(|i| (7, at(i as f32), 300.0)).chain([(8, at(3000.0), 300.0)]).collect();
        assert_eq!(fires_at(&ours, at(100.0)), vec![(7, 200.0)]);
        assert_eq!(fires_at(&ours, at(3000.0)), vec![(8, 1.0)]);
    }
}

/// Where a party on its way from `from` to `to` lines up before it goes in: where the first of their `guns` (place, reach) begins to reach
/// the way. None where nothing of theirs does, or it stands in reach already. In 210 attacks of 14 and more (five 4v4s), when the first
/// of them fell 13 % of their metal stood within 400 of the foremost and half more than 777 behind it (owner, 2026-12-31: "please think
/// about how you organize the attack")
fn line_up(from: Vec3, to: Vec3, guns: &[(Vec3, f32)]) -> Option<Vec3> {
    if guns.iter().any(|g| g.0.d2(&from) <= g.1) {
        return None;
    }
    let first = guns.iter().filter_map(|g| enters(from, to, g.0, g.1)).fold(f32::INFINITY, f32::min);
    first.is_finite().then(|| from.add(&to.sub(&from).scale(first / from.d2(&to).max(f32::EPSILON))))
}

/// Where a party standing `at` waits for those who join it from `from`: there, or where their `guns` reach it, at the edge of their reach on the
/// joiners' way (no such edge where the joiners stand in reach too). v1a270 28:36: 53 of 79 were told to wait 122 s 1,120 to 1,430 from four
/// Gauntlets and three Ambassadors; 6 were left 40 s later, 37 killed by Ambassadors, and 7 of the 74 joiners had come
fn waits_out(at: Vec3, from: Vec3, guns: &[(Vec3, f32)]) -> Vec3 {
    if guns.iter().all(|g| g.0.d2(&at) > g.1) {
        return at;
    }
    line_up(from, at, guns).unwrap_or(at)
}

/// A party's line at its stop `leg` before what it goes for at `next`, as a player drags one: side by side across the way, the left ones
/// on the left so no path crosses another, a body apart or as far as their `blast` reaches. A row holds as many as have `next` in
/// their reach from a half circle round it, the short guns in the first; the next row stands behind. `us`: unit, place, reach, radius.
/// Gives each one's place from the stop. All sent to one point they came as a clump with a tail, 34-42 % of them with a foe in range
/// for the 46-64 % of theirs (v1a268, v1a266; owner: "just a tail behind other units, useless" / "do you know drag formations?")
fn drag_line(us: &[(i32, Vec3, f32, f32)], leg: Vec3, next: Vec3, blast: f32) -> Vec<(i32, Vec3)> {
    let far = leg.d2(&next);
    if us.len() < 2 || far <= f32::EPSILON {
        return Vec::new();
    }
    let on = next.sub(&leg).scale(1.0 / far);
    let side = Vec3::new(-on.z, 0.0, on.x);
    let across = |p: &Vec3| (p.x - leg.x) * side.x + (p.z - leg.z) * side.z;
    let wide = us.iter().map(|x| x.3).fold(0.0, f32::max);
    let gap = (2.0 * wide).max(blast + wide);
    let mut left: Vec<&(i32, Vec3, f32, f32)> = us.iter().collect();
    left.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
    let (mut out, mut back) = (Vec::new(), 0.0);
    while let Some(first) = left.first() {
        let holds = ((std::f32::consts::PI * first.2 / gap) as usize + 1).min(left.len());
        let mut row: Vec<_> = left.drain(..holds).collect();
        row.sort_by(|a, b| across(&a.1).total_cmp(&across(&b.1)).then(a.0.cmp(&b.0)));
        let mid = (row.len() - 1) as f32 / 2.0;
        out.extend(row.iter().enumerate().map(|(i, x)| (x.0, side.scale((i as f32 - mid) * gap).sub(&on.scale(back)))));
        back += gap;
    }
    out
}

/// Where a unit at `at` with a gun of `reach` stands for the party's stop at `stop`: its reach short of it on its own way there, and where it
/// is once it is nearer. So the short guns stand in front, the long ones behind, and all begin to fire at one place together. All
/// sent to the stop itself, the long guns stood 643 behind the foremost and the short ones 888 (the same 210 attacks)
fn stands_off(at: Vec3, stop: Vec3, reach: f32) -> Vec3 {
    let far = at.d2(&stop);
    if far <= reach { at } else { stop.add(&at.sub(&stop).scale(reach / far)) }
}

#[cfg(test)]
mod order_tests {
    use super::{drag_line, line_up, stands_off};
    use crate::game::Vec3;

    /// Eight short guns and two long in a clump before a building 600 off: the short ones abreast across the way, nobody's way
    /// over another's, the long ones in the row behind; the opposite: one alone has no line
    #[test]
    fn a_party_stands_abreast() {
        let (leg, next) = (Vec3::new(1000.0, 0.0, 1000.0), Vec3::new(1600.0, 0.0, 1000.0));
        let us: Vec<(i32, Vec3, f32, f32)> =
            (0..10).map(|i| (i, Vec3::new(700.0 - 20.0 * i as f32, 0.0, 1000.0 + (i * 7 % 10) as f32), if i < 8 { 100.0 } else { 700.0 }, 20.0)).collect();
        let out: std::collections::BTreeMap<i32, Vec3> = drag_line(&us, leg, next, 0.0).into_iter().collect();
        assert_eq!(out.len(), 10);
        let front: Vec<i32> = (0..8).filter(|i| out[i].x.abs() < 1.0).collect();
        assert_eq!(front.len(), 8);
        for a in 0..8 {
            for b in 0..8 {
                assert!(us[a as usize].1.z >= us[b as usize].1.z || out[&a].z < out[&b].z, "{a} {b}");
            }
        }
        assert!(out[&8].x < -30.0 && out[&9].x < -30.0);
        assert!(drag_line(&us[..1], leg, next, 0.0).is_empty());
    }

    /// A party 3,000 from a building with a gun of 600 beside it and one of 400 out on the way
    #[test]
    fn an_attack_lines_up_out_of_reach_with_the_short_guns_in_front() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let stop = line_up(at(0.0), at(3000.0), &[(at(3000.0), 600.0), (at(2000.0), 400.0)]).unwrap();
        assert!((stop.x - 1600.0).abs() < 1.0, "{stop:?}");
        let (tank, artillery) = (stands_off(at(0.0), stop, 230.0), stands_off(at(0.0), stop, 800.0));
        assert!((tank.x - 1370.0).abs() < 1.0 && (artillery.x - 800.0).abs() < 1.0, "{tank:?} {artillery:?}");
        // the opposite cases: nobody walks back to his place, and with no gun on the way, or in reach already, there is no stop
        assert_eq!(stands_off(at(1500.0), stop, 800.0).x, 1500.0);
        assert!(line_up(at(0.0), at(3000.0), &[(at(9000.0), 600.0)]).is_none());
        // those who wait for joiners wait out of reach, toward them; out of reach already, they stand
        let wait = super::waits_out(at(3000.0), at(0.0), &[(at(4200.0), 1400.0)]);
        assert!((wait.x - 2800.0).abs() < 1.0, "{wait:?}");
        assert_eq!(super::waits_out(at(3000.0), at(0.0), &[(at(4200.0), 1100.0)]).x, 3000.0);
        assert!(line_up(at(0.0), at(3000.0), &[(at(100.0), 600.0)]).is_none());
    }
}

/// The chance a party is beaten where it stands. `foes`: each kind that may meet it, by how many are expected; `beats`:
/// whether such a list beats the party. One or more expected are there. Less than one is a chance that a whole one is: it
/// either stands there and fires as one, or is not there. Read as one unit where it
/// stands, a Commander 2% likely to be there left a lone raider no shot and beat it for certain: 17 of
/// 64 parties turned back with less than one foe expected, and a foe named was near 2 of them (sims n57, cor_n57, 8 seeds)
fn beaten_odds(foes: &[(i32, f32)], beats: impl Fn(&[(i32, f32)]) -> bool) -> f32 {
    let (sure, maybe): (Vec<(i32, f32)>, Vec<(i32, f32)>) = foes.iter().partition(|x| x.1 >= 1.0);
    if !sure.is_empty() && beats(&sure) {
        return 1.0;
    }
    let with = |more: &[(i32, f32)]| -> Vec<(i32, f32)> {
        sure.iter().copied().chain(more.iter().map(|m| (m.0, 1.0))).collect()
    };
    // any one of these is enough: the party is safe only where none of them is there
    let (alone, helps): (Vec<(i32, f32)>, Vec<(i32, f32)>) = maybe.iter().partition(|&&m| beats(&with(&[m])));
    let none: f32 = alone.iter().map(|m| 1.0 - m.1).product();
    // the rest beat it only by coming together
    let all: f32 = if helps.len() > 1 && beats(&with(&helps)) { helps.iter().map(|m| m.1).product() } else { 0.0 };
    1.0 - none * (1.0 - all)
}

/// The way a party still has to walk from `from`: by the leg it is on and those after it to its target
fn way_left(from: Vec3, leg: Option<Vec3>, legs: impl Iterator<Item = Vec3>, to: Vec3) -> Vec<(Vec3, Vec3)> {
    let mut a = from;
    leg.into_iter().chain(legs).chain([to]).map(|b| (std::mem::replace(&mut a, b), b)).filter(|l| l.0.d2(&l.1) > 0.0).collect()
}

/// Who of `near` (each with its seconds to the party) joins it: the soonest there first, the fewest with whom it `wins`
/// (`fewest_that_win`), told how many and how long the last of them takes. One not there within the `span` the party needs to its
/// goal is no help. None where they lose too
fn join_in<T>(mut near: Vec<(T, f32)>, span: f32, wins: impl Fn(&[(T, f32)], f32) -> bool) -> Option<Vec<(T, f32)>> {
    near.retain(|r| r.1 <= span);
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    let n = fewest_that_win(near.len(), |n| wins(&near[..n], near[..n].last().map_or(0.0, |r| r.1)));
    near.truncate(n);
    (n > 0).then_some(near)
}

#[cfg(test)]
mod join_in_tests {
    use super::join_in;

    /// v1a264 40:46: 20 of ours (5,705) turned back with 16,351 of ours within 900 and no foe there
    #[test]
    fn those_beside_a_party_join_only_where_they_win_it() {
        let beside = || (0..37).map(|i| (285.0, 10.0 - i as f32 * 0.1)).collect::<Vec<(f32, f32)>>();
        let with = |r: &[(f32, f32)]| 5_705.0 + r.iter().map(|x| x.0).sum::<f32>();
        let went = join_in(beside(), 60.0, |r, _| with(r) > 7_000.0).unwrap();
        assert_eq!((went.len(), went[0].1 < went[4].1), (5, true));
        // the opposite cases: too few even all together, too far to be there in time, or foes who come while it waits
        assert!(join_in(beside(), 60.0, |r, _| with(r) > 40_000.0).is_none());
        assert!(join_in(beside(), 5.0, |r, _| with(r) > 7_000.0).is_none());
        assert!(join_in(beside(), 60.0, |r, wait| with(r) > 7_000.0 + wait * 5_000.0).is_none());
    }
}

/// Whether a party on its way turns back: what its spot is worth, for the chance it isn't beaten, is no more than what the
/// party is worth, for the chance it is
fn turns_back(odds: f32, worth: f32, party: f32) -> bool {
    (1.0 - odds) * worth <= odds * party
}

/// Whether the body's held intercept still stands beside what this look settled: not once its raider is answered
/// (`covered`: refused, met by a post or a hunt, or awaited by the guard at home). The hold is written when the
/// intercept is picked, before the raider is weighed for a post in the same look, so with nothing of theirs changed since,
/// it put a refused intercept straight back: all 25 refusals of the body's own raider in v1a167-178, 18 of its 63 intercept
/// orders that read their own fight as lost (v1a177 f=9577: one Cetus sent at their Commander, `loss=inf`)
fn still_held(raider: i32, covered: &BTreeSet<i32>) -> bool {
    !covered.contains(&raider)
}

#[cfg(test)]
mod still_held_tests {
    use super::{still_held, BTreeSet};

    /// The intercept of a raider refused in this look ends (v1a177 f=9577, #5846)
    #[test]
    fn an_answered_intercept_is_let_go() {
        assert!(!still_held(5846, &BTreeSet::from([5846])));
    }

    /// An intercept of a raider nobody answers is left as it is
    #[test]
    fn an_unanswered_intercept_stands() {
        assert!(still_held(2429, &BTreeSet::from([5846])));
    }
}

#[cfg(test)]
mod turns_back_tests {
    use super::{beaten_odds, seg_dist, turns_back, way_left, Vec3};

    /// Kind 1 beats the party alone, kind 2 only where two or more of it stand, or one beside a kind 3
    fn beats(l: &[(i32, f32)]) -> bool {
        let n = |k: i32| l.iter().filter(|x| x.0 == k).map(|x| x.1).sum::<f32>();
        n(1) > 0.0 || n(2) + n(3) >= 2.0
    }

    /// A Commander 2% likely to be there is a 2% chance of defeat, and a raider goes on past it to an extractor
    #[test]
    fn a_foe_hardly_there_turns_no_party_back() {
        let odds = beaten_odds(&[(1, 0.02)], beats);
        assert!((odds - 0.02).abs() < 1e-4);
        assert!(!turns_back(odds, 200.0, 126.0));
    }

    /// One in sight that beats the party turns it back whatever its spot is worth (v1a11: 54 parties sent from one fight)
    #[test]
    fn a_foe_that_is_there_turns_the_party_back() {
        let odds = beaten_odds(&[(1, 1.0)], beats);
        assert_eq!(odds, 1.0);
        assert!(turns_back(odds, 100_000.0, 126.0));
        assert!(turns_back(beaten_odds(&[(2, 2.0), (1, 0.01)], beats), 100_000.0, 126.0));
    }

    /// One likely there turns back a party worth more than the spot, and kinds that beat it only together count together
    #[test]
    fn a_foe_likely_there_is_weighed_by_its_chance() {
        assert!(turns_back(beaten_odds(&[(1, 0.7)], beats), 200.0, 126.0));
        assert!((beaten_odds(&[(2, 0.5), (3, 0.5)], beats) - 0.25).abs() < 1e-4);
        assert_eq!(beaten_odds(&[(2, 0.9)], beats), 0.0);
        assert!((beaten_odds(&[(2, 1.0), (3, 0.4)], beats) - 0.4).abs() < 1e-4);
    }

    // v1a241 34:19: their army stands across the way still ahead, out of its reach of the party now. The opposite: one behind the
    // party, or beside a leg it has walked already, meets it no more
    #[test]
    fn a_party_counts_what_stands_on_the_way_left() {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let way = way_left(at(1000.0, 0.0), Some(at(3000.0, 0.0)), [at(3000.0, 3000.0)].into_iter(), at(5000.0, 3000.0));
        let near = |p: Vec3| way.iter().any(|&(a, b)| seg_dist(p, a, b) <= 500.0);
        assert!(near(at(2900.0, 2000.0)), "on the second leg");
        assert!(near(at(5200.0, 3000.0)), "at its target");
        assert!(!near(at(0.0, 0.0)), "behind it");
        assert!(!near(at(2000.0, 1200.0)), "off the way, though near the straight line to its target");
    }
}

#[cfg(test)]
mod enters_tests {
    use super::{Vec3, enters};

    /// A point on level ground
    fn p(x: f32, z: f32) -> Vec3 {
        Vec3 { x, y: 0.0, z }
    }

    /// A way through a tower's reach comes under it where it enters; one beside, short of or away from it never does
    #[test]
    fn a_way_past_a_tower_comes_under_it_first() {
        // through its middle, beside it, short of it, away from it
        assert!((enters(p(0.0, 0.0), p(1000.0, 0.0), p(500.0, 0.0), 100.0).unwrap() - 400.0).abs() < 0.01);
        assert!(enters(p(0.0, 0.0), p(1000.0, 0.0), p(500.0, 150.0), 100.0).is_none());
        assert!(enters(p(0.0, 0.0), p(300.0, 0.0), p(500.0, 0.0), 100.0).is_none());
        assert!(enters(p(0.0, 0.0), p(-1000.0, 0.0), p(500.0, 0.0), 100.0).is_none());
    }
}

/// What a look at their side is worth and how long our scouts live there, for `net`
#[derive(Clone, Copy, Debug)]
pub(crate) struct Look {
    /// Their metal nothing seen accounts for
    pub unplaced: f32,
    /// Our army's metal, which what is seen decides over
    pub army: f32,
    /// Our metal income
    pub inc: f32,
    /// Seconds one look informs what we spend: until the armies meet, and while the scout lives on
    pub span: f32,
    /// Seconds a scout of ours lives out there, measured (the horizon with none dead)
    pub life: f32,
    /// The horizon
    pub h: f32,
    /// What our side's looks were told and found (`Army::scout_book`)
    pub book: [f32; 4],
}

impl Look {
    /// The metal a look decides over when it comes `delay` seconds from now: what we spend until then was spent blind
    pub(crate) fn value(&self, delay: f32) -> f32 {
        self.unplaced.min(self.army + self.inc * (self.span - delay).max(0.0))
    }

    /// What one look is told to find: its value by the chance the scout lives its `walk` seconds
    pub(crate) fn told(&self, delay: f32, walk: f32) -> f32 {
        self.value(delay) * (-walk / self.life).exp()
    }

    /// What one look nets: what it is told to find by what our side's looks found of what they were told (`raid_worth`: a
    /// look claims all we can't place; of 123 looks to 8:00 in v1a148 to v1a156 48 saw no new building), less the scout's own `worth` in
    /// metal by the chance it dies there, and by the share of the horizon it is away from the army when it lives
    pub(crate) fn net(&self, worth: f32, delay: f32, walk: f32) -> f32 {
        if walk == f32::INFINITY {
            return f32::MIN;
        }
        let lives = (-walk / self.life).exp();
        raid_worth(self.told(delay, walk), &self.book) - worth * ((1.0 - lives) + lives * (walk / self.h).min(1.0))
    }
}

/// The metal of the buildings `new` (place, metal), first known while a scout was out, that lay within its sight `los` of a
/// way: what it found itself, not what the army or an ally's scout saw elsewhere meanwhile. Its way is the lines between
/// the places it was known at: those are an army tick apart, 2,700 for a Rascal, and seen only from the places themselves
/// what it drove past was no find (v1a173 f=1057: 310 metal of buildings seen on the way, 0 booked)
fn saw_first(way: &[Vec3], los: f32, new: impl Iterator<Item = (Vec3, f32)>) -> f32 {
    // along: straight between two places it was known at, no path asked for a scout that has already walked it
    let passed = |at: &Vec3| match way {
        [p] => p.d2(at) <= los,
        _ => way.windows(2).any(|w| seg_dist(*at, w[0], w[1]) <= los),
    };
    new.filter(|(at, _)| passed(at)).map(|b| b.1).sum()
}

/// Which start to look at: the most value ruled out (`gain`) per second of the walk there, the last of equals. Walked to
/// from the most the straight line could make of one down, so one that can't be the best is not walked to. A start can be
/// worth less than nothing (`their_starts`): then a longer walk loses less a second, and nothing a second is the most it
/// can make, whatever its line
pub(crate) fn best_start(gain: &[f32], line: impl Fn(usize) -> f32, walk: impl Fn(usize) -> f32) -> Option<usize> {
    let n = gain.len();
    let rate = |i: usize, secs: f32| -(gain[i] / secs.max(1.0 / FPS));
    super::est::walk::nearest_of(
        n,
        |k| rate(n - 1 - k, line(n - 1 - k)).min(0.0),
        |k| rate(n - 1 - k, walk(n - 1 - k)),
    )
    .map(|x| n - 1 - x.1)
}

#[cfg(test)]
mod holds_tests {
    use super::{Vec3, holds};

    // v1a98 (4v4, Pinewood Derby), 17:00: raiders in team 1's base, nearer the enemy's start than team 2's and with none of
    // team 2's buildings by it. It is ground to hunt on only when the allies' buildings are counted, and only by them
    #[test]
    fn an_allys_base_is_ground_we_hold_when_it_is_counted() {
        let at = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let (home, enemy_home) = (at(300.0, 4800.0), at(5900.0, 800.0));
        let (ours, ally, theirs) = ([at(500.0, 4700.0)], at(3300.0, 900.0), [at(4300.0, 900.0)]);
        let raider = at(3400.0, 1000.0);
        assert!(!holds(raider, home, enemy_home, &ours, &theirs));
        assert!(holds(raider, home, enemy_home, &[ours[0], ally], &theirs));
        assert!(!holds(at(4200.0, 900.0), home, enemy_home, &[ours[0], ally], &theirs), "by their own building");
    }
}

#[cfg(test)]
mod look_tests {
    use super::{Look, best_start, look_open, road_fell, saw_first};
    use crate::game::Vec3;

    /// A start worth less than nothing is not the first looked at, however near; with only such ones the one that loses
    /// the least a second is, as when all of them are walked to (runs/v1a80 replayed, f=5827)
    #[test]
    fn a_start_worth_less_than_nothing_is_not_looked_at_first() {
        let t = [5.0, 40.0, 60.0];
        assert_eq!(best_start(&[-300.0, 500.0, 600.0], |i| t[i], |i| t[i] * 1.2), Some(1));
        assert_eq!(best_start(&[-300.0, -500.0, -600.0], |i| t[i], |i| t[i] * [1.0, 1.0, 9.0][i]), Some(2));
    }

    /// The best of 150 near-equal starts is the one asking all would give, for a few walks
    #[test]
    fn few_starts_are_walked_to() {
        let gain: Vec<f32> = (0..150).map(|i| 900.0 + (i % 7) as f32).collect();
        let line = |i: usize| ((i * 37) % 150) as f32 + 20.0;
        let walk = |i: usize| line(i) * (1.0 + ((i * 13) % 6) as f32 / 10.0);
        let all = (0..150).max_by(|&a, &b| (gain[a] / walk(a)).total_cmp(&(gain[b] / walk(b))));
        let asked = std::cell::Cell::new(0);
        assert_eq!(best_start(&gain, line, |i| { asked.set(asked.get() + 1); walk(i) }), all);
        assert!(asked.get() < 15, "walked to {}", asked.get());
    }

    /// The early game on Angel Crossing, our scouts living `life` seconds out there
    fn look(life: f32) -> Look {
        Look { unplaced: 900.0, army: 400.0, inc: 8.0, span: 160.0, life, h: 300.0, book: [0.0; 4] }
    }

    /// Angel Crossing, 2026-12-24: a Wolverine (213 metal, 144 s to their base) against a Rascal the same Vehicle Plant
    /// makes (31 metal, 20 s to build, 47 s to drive). By the old metal-seconds the member always went first
    #[test]
    fn the_artillery_stays_when_a_cheap_scout_can_be_made() {
        for life in [300.0, 60.0] {
            let l = look(life);
            assert!(l.net(31.0, 20.0 + 47.0, 47.0) > l.net(213.0, 144.0, 144.0), "life {life}");
        }
    }

    /// The opposite case: the Grunt at 0:41, standing there and as quick as a new one, goes; and with no lab to make
    /// another the artillery still looks when what is unseen outweighs it
    #[test]
    fn a_cheap_member_goes_and_so_does_the_only_one_there_is() {
        let l = look(300.0);
        assert!(l.net(57.0, 61.0, 61.0) > 0.0);
        // a new one goes only when it nets more (`scout`): with all that is unseen covered either way they are equal
        assert!(l.net(57.0, 20.0 + 61.0, 61.0) <= l.net(57.0, 61.0, 61.0));
        assert!(l.net(213.0, 144.0, 144.0) > 0.0);
    }

    /// One scout of the side to a place, and every other place still open to ours
    #[test]
    fn an_allys_scout_on_its_way_leaves_the_other_places_open() {
        let p = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let way = [(p(5676.0, 616.0), 450.0)];
        // v1a129 f=9217: the place the ally's scout walks to
        assert!(!look_open(&[], &way, &p(5676.0, 616.0), 400.0));
        // the opposite cases: another start, and the same one once that scout is gone
        assert!(look_open(&[], &way, &p(5600.0, 2300.0), 400.0));
        assert!(look_open(&[], &[], &p(5676.0, 616.0), 400.0));
        // a look made holds it as before
        assert!(!look_open(&[(p(5676.0, 700.0), 300.0, 9)], &[], &p(5676.0, 616.0), 400.0));
    }

    /// The first dead scout holds the road until we know more of them, a second one near it until one of ours sees the place
    #[test]
    fn a_road_two_scouts_died_on_is_held() {
        let p = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let mut dead = Vec::new();
        road_fell(&mut dead, p(4019.0, 1811.0), 450.0, 900.0);
        assert_eq!(dead[0].1, 900.0);
        road_fell(&mut dead, p(3127.0, 1459.0), 450.0, 950.0);
        assert_eq!(dead[1].1, 950.0, "far from the first");
        road_fell(&mut dead, p(4100.0, 1800.0), 450.0, 950.0);
        assert!(dead[2].1.is_infinite());
    }

    /// v1a153 f=3577: a Phobos (178 with its energy) sent on a 79 s walk as one that lives 1,226 s, after allies' scouts had
    /// died there and found nothing. The side's looks price the next one; with none ended yet it goes, the cheap one goes on,
    /// looks that found what they were told keep their worth, and the other side's say nothing about ours
    #[test]
    fn a_look_is_priced_by_what_the_allies_scouts_found() {
        use crate::brain::team::{forget, scout_ended, scouts_ended};
        let look = |ally: i32| {
            let v = scouts_ended(ally);
            let book: [f32; 4] = std::array::from_fn(|i| v.get(i).map_or(0.0, |&x| x as f32));
            let life = if book[3] > 0.0 { book[2] / book[3] } else { 1226.0 };
            Look { unplaced: 2172.0, army: 2172.0, inc: 8.0, span: 160.0, life, h: 1226.0, book }
        };
        forget();
        assert!(look(0).net(178.0, 79.0, 79.0) > 1000.0);
        for _ in 0..3 {
            scout_ended(0, [2000.0, 0.0, 49.0, 1.0]);
        }
        assert!(look(0).net(178.0, 79.0, 79.0) < 0.0, "{}", look(0).net(178.0, 79.0, 79.0));
        assert!(look(0).net(31.0, 20.0, 20.0) > 0.0);
        assert!(look(1).net(178.0, 79.0, 79.0) > 1000.0);
        // looks that live and find what they were told
        scout_ended(1, [2000.0, 2000.0, 79.0, 0.0]);
        assert!(look(1).net(178.0, 79.0, 79.0) > 1000.0);
        forget();
    }

    /// v1a159: a fight elsewhere was booked as found by the scout out meanwhile. Only a building within its own sight on its
    /// way counts, wherever on the way it was, and one that saw none found nothing
    #[test]
    fn a_scout_is_credited_with_what_it_saw_itself() {
        let v = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        let way = [v(0.0), v(500.0), v(1000.0)];
        let new = [(v(5000.0), 2600.0), (v(300.0), 50.0), (v(1350.0), 470.0)];
        assert_eq!(saw_first(&way, 400.0, new.into_iter()), 520.0);
        assert_eq!(saw_first(&way, 400.0, new[..1].iter().copied()), 0.0);
        assert_eq!(saw_first(&[], 400.0, new.into_iter()), 0.0);
        assert_eq!(saw_first(&way[..1], 400.0, new.into_iter()), 50.0);
    }

    /// v1a173 f=1057: a Rascal drove from our base and died 10 s later, before its place was noted once. What stood beside
    /// its drive is its find; what stands past the place it died at, or off to the side, is not
    #[test]
    fn a_scout_is_credited_with_what_it_drove_past() {
        let v = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let way = [v(761.0, 507.0), v(2032.0, 1273.0)];
        let new = [(v(1400.0, 1100.0), 310.0), (v(2700.0, 1900.0), 570.0), (v(900.0, 1700.0), 150.0)];
        assert_eq!(saw_first(&way, 400.0, new.into_iter()), 310.0);
    }

    /// Little left to see, and scouts dying in a minute: nobody is sent to die for it
    #[test]
    fn a_look_worth_less_than_the_scout_is_not_taken() {
        let l = Look { unplaced: 60.0, ..look(60.0) };
        assert!(l.net(213.0, 144.0, 144.0) < 0.0);
    }
}

impl Brain {
    /// Whether a unit def is a fighter: it moves, is armed, and is neither a builder nor a commander.
    pub fn is_fighter(&self, d: &Def) -> bool {
        d.mobile && !d.builder && !d.commander && d.is_armed()
    }

    /// What their labs make: the labs seen, once the scout has seen one - a player who sees a Vehicle Plant expects
    /// vehicles, not bots, at a Gator's speed (rs187: the scout saw their base at 2:01, the mix stayed every unit of their
    /// tier 1 and the raid forecast flat at 1.0/26 while a Gator burnt our base 2:59-3:51); and all of tier 1 while a player of
    /// theirs still lives of whom no lab is known (`made_by_them`)
    pub fn their_options(&self) -> Vec<i32> {
        let labs: Vec<(i32, &[i32])> =
            self.world.enemies.values().filter_map(|e| Some((e.team, self.def(e.def).filter(|d| d.factory)?.options.as_slice()))).collect();
        let theirs: Vec<i32> =
            self.their_teams.iter().copied().filter(|t| !self.coms_dead.contains(t)).collect();
        made_by_them(&labs, &theirs, &self.their_t1)
    }

    /// Who of theirs builds again what we raze: the quickest constructor on the ground their labs make, else their Commander. The
    /// labs alone named nobody once only an Aircraft Plant was seen, and no attack or base call was weighed for 18 of the 31
    /// minutes of v1a227
    fn their_rebuilder(&self) -> Option<&Def> {
        self.their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| d.mobile && d.builder && !d.flies)
            .max_by(|a, b| a.build_speed.total_cmp(&b.build_speed))
            .or(self.def(self.their_com))
    }

    /// The enemy's fighting mix as (def, count): their armed mobile non-builders we know of (towers stand where they
    /// are and are counted there, not here); none known, one of each fighter of `their_options` that is ground our
    /// walkers reach or flies.
    pub fn enemy_mix(&self) -> Vec<(i32, f32)> {
        let mut m: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
        for e in self.world.enemies.values() {
            // their army moves: a tower stands where it is and is counted there (`guard`). In the mix the budget is
            // spread over, a tower's hp per metal made their army read 2.6 strength a metal against our 0.4 (rs091
            // f=21600: `enemy=25328 ... budget=9564` against BARb's real army 5600)
            if self
                .def(e.def)
                .is_some_and(|d| d.is_armed() && !d.builder && d.mobile)
            {
                *m.entry(e.def).or_default() += 1.0;
            }
        }
        if m.is_empty() {
            // what we have that they would shoot at: our kinds standing, each once
            let mut ours: Vec<i32> = self.world.own.values().map(|o| o.def).collect();
            ours.sort_unstable();
            ours.dedup();
            // a kind that kills nothing of ours is no reply of theirs: none seen, the mix is what they could send against
            // us, and a unit that can't hurt what we field is not sent. Kept in it, the Bladewing (a paralyzer only,
            // `dps_reach`) stood in the unseen mix as metal free to kill, every lab with a gun that reaches air read
            // as earning it, and the opening plan swapped its Vehicle Plant for a Bot Lab (sim gate 2026-12-11 f=346:
            // `armlab ... (lab kind)` over `lab@1360,2448 armvp`; the 3 same-map winners opened with a Vehicle Plant)
            let hurts = |d: &Def| {
                ours.iter().filter_map(|&i| self.def(i)).any(|t| self.defs.dps_n(d, t, 1.0) > 0.0)
            };
            for o in self.their_options() {
                if self.def(o).is_some_and(|d| {
                    self.is_fighter(d) && (d.flies || self.reach.contains(&d.path_type)) && hurts(d)
                }) {
                    m.insert(o, 1.0);
                }
            }
        }
        m.into_iter().collect()
    }

    /// Our allies' fighting units as (def, count), counted as the enemy's are (`enemy_mix`): armed, mobile, no builders.
    /// As they stand now; what allies' labs add by the time the armies meet is not known and not counted.
    fn ally_mix(&self) -> Vec<(i32, f32)> {
        let mut m: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
        for &k in self.world.ally_mob.values() {
            if self.def(k).is_some_and(|d| d.is_armed() && !d.builder && d.mobile) {
                *m.entry(k).or_default() += 1.0;
            }
        }
        m.into_iter().collect()
    }

    /// Our fighting units, or before we have any, each fighter our labs can make once.
    pub fn our_mix(&self) -> Vec<(i32, f32)> {
        let mut m: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
        for &u in &self.army.members {
            if let Some(o) = self.world.own.get(&u) {
                *m.entry(o.def).or_default() += 1.0;
            }
        }
        if m.is_empty() {
            for d in self
                .world
                .own
                .values()
                .filter_map(|o| self.def(o.def))
                .filter(|d| d.factory)
            {
                for &o in &d.options {
                    if self.def(o).is_some_and(|d| self.is_fighter(d)) {
                        m.insert(o, 1.0);
                    }
                }
            }
        }
        // and before we have a lab, what the labs our commander can build would make: the enemy's units are as strong as
        // they are against what they will meet (against nothing they did no damage, and no army at all scored as an even
        // fight - share(0, 0) - so no lab was worth building, rs030-032)
        if m.is_empty() {
            for l in self
                .def(self.our_com)
                .map(|c| c.options.clone())
                .unwrap_or_default()
                .into_iter()
                .filter_map(|l| self.def(l))
                .filter(|l| l.factory)
            {
                for &o in &l.options {
                    if self.def(o).is_some_and(|d| self.is_fighter(d)) {
                        m.insert(o, 1.0);
                    }
                }
            }
        }
        m.into_iter().collect()
    }

    /// Damage per second of `a` against a mix, each target weighted by the health it brings (damage spreads over
    /// what is there to hit: the targets `a` can hurt, as it fires on nothing else), for the share of the ground its gun
    /// covers of theirs (`in_reach`). Kept by the kind and the mix: the same however many of `a` there are
    pub fn dps_vs(&self, a: &Def, mix: &[(i32, f32)]) -> f32 {
        let stamp = (
            self.defs.e_inc.to_bits(),
            self.defs.e_sto_theirs.to_bits(),
            self.crowd_gen,
            self.defs.landed_n,
        );
        let key = (a.id, mix.iter().map(|&(d, w)| (d, w.to_bits())).collect::<Vec<_>>());
        let g = self.dps_gen.of(stamp);
        if let Some(v) = self.dps_cache.get(g, &key) {
            return v;
        }
        let v = self.dps_vs_now(a, mix).rate();
        self.dps_cache.put(key, v);
        v
    }

    /// `dps_vs` worked out: the sums over the targets (`MixSum`)
    fn dps_vs_now(&self, a: &Def, mix: &[(i32, f32)]) -> MixSum {
        let mut m = MixSum::default();
        // a blast lands among the whole mix standing there, whatever their kinds: it hits as many as stand inside it of
        // all of them (`splash`, capped by the count), each kind its share. Counted among its own kind alone, a kind
        // fielded by the dozen took every Goliath shell's whole blast and a kind just added took one target's: a new
        // Platypus read 32 of their Goliaths' metal for its own (`corgol:...@32.13` beside Stumpies at 4804 dps from one
        // Goliath, 257 on the lone Platypus), the Advanced Bot Lab made 52 of them 26:07-29:54 and Goliaths killed 22
        // (the gate's game in memory, 2026-12-17, f=46051)
        let n_all = mix.iter().map(|p| p.1).sum::<f32>().max(1.0);
        for &(t, w) in mix {
            if let Some(td) = self.def(t) {
                // a unit fires on what it can hurt: its damage spreads over those targets' health, not the whole mix's
                // (`MixSum::add` counts none it can't hurt). Spread over all of ours, a Crasher (it hits aircraft only)
                // read weak against our Banshees as our ground's health diluted it; Banshees ranked first at the
                // Aircraft Plant from 3:31, and the army was 38% T1 air at 6:00 (sim mr3, the composition gate; the 3
                // same-map 1v1 winners: none)
                m.add(w * td.health, self.defs.dps_n(a, td, n_all), self.in_reach(a, td));
            }
        }
        m
    }

    /// The share of a fight `a` fires at `t` (`reach_share`): all of it on one that can't hurt it
    pub fn in_reach(&self, a: &Def, t: &Def) -> f32 {
        if self.defs.dps(t, a) <= 0.0 {
            return 1.0;
        }
        reach_share(self.defs.range_vs(a, t), self.defs.range_vs(t, a), a.mobile)
    }

    /// Where a member that holds for the others stands: `from`, or, inside the reach of an armed building of theirs we
    /// know or of a walker in sight that outranges it (`tower_reach`), pushed straight away from each such building to the edge of its reach (its range and the member's body). A
    /// hold is waiting, not fighting: inside a tower's reach the member is shot standing still. vs100 16:27-21:30: 58 of
    /// 60 held for a Hammer walking out from our lab (`waiting=58 slowest=104s`), at the LLT/HLLT belt at x 4000-5000;
    /// 59 of ours died to those towers and 0 of theirs, `killed=0`. Each push moves away from one building; the pass
    /// runs once per building known, so a member between two ends outside both or as far as the ground allows
    fn hold_at(&self, from: Vec3, d: &Def) -> Vec3 {
        let towers = self.tower_reach(d);
        let mut at = from;
        for _ in 0..towers.len() {
            let Some(&(p, r)) = towers.iter().filter(|t| t.0.d2(&at) < t.1).min_by(|a, b| (a.0.d2(&at) - a.1).total_cmp(&(b.0.d2(&at) - b.1))) else {
                break;
            };
            let dd = at.d2(&p);
            let away = if dd > f32::EPSILON { at.sub(&p).scale(1.0 / dd) } else { self.home.sub(&p).scale(1.0 / self.home.d2(&p).max(f32::EPSILON)) };
            let out = p.add(&away.scale(r));
            // the way out of its reach ends at the map's edge: it holds where it is
            if self.ground.get().is_some_and(|gr| !gr.on_map(out)) {
                break;
            }
            at = out;
            at.y = from.y;
        }
        at
    }

    /// What of theirs a member `m` that waits stays out of: where each armed building we know that can hit its kind
    /// stands, and how far from it the member's body is in reach (`hold_at`).
    /// - the reach is the one against its own kind (`range_vs`): a Crasher's on the ground is 0 and on aircraft 760-800,
    ///   and by the ground reach nothing that fires only at aircraft was there for a Banshee
    /// - a member that flies counts their walkers in sight as well: anti-air walks with their army. The Banshee #4017
    ///   waited beside #4199 and was shot by the Crasher #3801 (sim vx5 f=24930-25720); Crashers killed 9,147 of ours at
    ///   10:00-16:00 in eight games, 5,265 of it Banshees (sims vx1-8)
    /// - and a walker in sight or on radar that outranges the member is a tower that walks: it fires on the one waiting
    ///   where the one waiting can't fire back. Counted by buildings alone, the attack on the Light Laser Tower at
    ///   (2992,2832) gathered 40 at a place 577 from Sumo #5859 (reach 650; a Stumpy's 350) while the Fatboys walked 50-68 s
    ///   behind (`waiting=38 slowest=50s`); the Stumpies #8049, #7545 and #8077 waited there and died one by one, and 5
    ///   Sumos killed 63 of ours for one of them (sim shot18 f=51427-52623, truth.txt `dead`)
    pub(crate) fn tower_reach(&self, m: &Def) -> Vec<(Vec3, f32)> {
        self.world
            .enemies
            .values()
            .filter_map(|e| {
                let d = self.def(e.def).filter(|d| {
                    d.is_armed()
                        && (!d.mobile
                            || ((e.los || e.radar) && (m.flies || self.defs.range_vs(d, m) > self.defs.range_vs(m, d))))
                })?;
                let r = self.defs.range_vs(d, m);
                (r > 0.0).then(|| (e.pos, r + m.radius))
            })
            .collect()
    }

    /// The widest blast of what they have: the enemies known, their army and their towers, as a player spaces against
    /// the shells they see. `enemy_mix` stands in for an army not yet seen with every fighter their labs can make, and
    /// spacing by it set the gap by weapons never built: with their army dead, 106 members stood ~40 rows deep in
    /// `form_up`, each row two blasts behind the last, and the back rows reached our corner - `attack kept
    /// (6626,3408)` 12:00-30:00 while the army walked from their base home to (851,5308), a Warrior 287 from its
    /// place at (0,5652) (sim self92 f=52987). `form_up` places by it and `group_crowd` reads the splash by it
    fn their_blast(&self) -> f32 {
        self.world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| d.is_armed())
            .flat_map(|d| d.weapons.iter().map(|w| w.aoe))
            .fold(0.0f32, f32::max)
    }

    /// How the mobile units stand (`Crowd`): how many others of its side are round each, over ours and the enemies in sight, and by kind,
    /// with each kind's samples this look (`Brain::crowd_kept` keeps the fullest look of each)
    fn group_crowd(&self) -> (Crowd, std::collections::BTreeMap<i32, Crowd>, std::collections::BTreeMap<i32, usize>) {
        let mobile = |d: i32| self.def(d).is_some_and(|d| d.mobile);
        let ours: Vec<(i32, Vec3)> = self
            .world
            .own
            .values()
            .filter(|o| o.done && mobile(o.def))
            .map(|o| (o.def, o.pos))
            .collect();
        let theirs: Vec<(i32, Vec3)> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los && !e.building && mobile(e.def))
            .map(|e| (e.def, e.pos))
            .collect();
        // the armed enemies in sight, with their reach: a unit of ours inside one's reach is in a fight, and how it stands
        // there is the spacing their blasts meet (below, `in_fight`)
        let guns: Vec<(Vec3, f32)> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los)
            .filter_map(|e| self.def(e.def).filter(|d| d.is_armed()).map(|d| (e.pos, d.range_ground)))
            .filter(|g| g.1 > 0.0)
            .collect();
        let in_fight = |p: &Vec3| guns.iter().any(|(q, r)| p.d2(q) <= *r);
        // the distances to others, and how many units they are of
        type Seen = (Vec<f32>, usize);
        let mut fought: std::collections::BTreeMap<i32, Seen> = Default::default();
        let mut all: Seen = Default::default();
        let mut by: std::collections::BTreeMap<i32, Seen> = Default::default();
        for (s, side) in [&ours, &theirs].into_iter().enumerate() {
            for (i, (def, p)) in side.iter().enumerate() {
                if side.len() < 2 {
                    continue;
                }
                let d = side.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, (_, q))| p.d2(q)).filter(|d| *d <= 1024.0);
                let d: Vec<f32> = d.collect();
                let add = |x: &mut Seen| {
                    x.0.extend(&d);
                    x.1 += 1;
                };
                if s == 0 && in_fight(p) {
                    add(fought.entry(*def).or_default());
                }
                add(by.entry(*def).or_default());
                add(&mut all);
            }
        }
        if all.1 == 0 {
            return (Crowd::default(), Default::default(), Default::default());
        }

        // our fighters fight where `form_up` puts them: a blast and a body apart from the next (`gap` there), however
        // they stand while gathered. Read from the gathered army, 20 Pawns 20 apart at home took a Leveler's shell (aoe
        // 72) as 12 hits, dps=1385 against 117 for one, and the army read even with half its metal of theirs and stayed
        // on defend from 13:00 to the end (gate11 replayed, 13:00-15:00: `t=armpw n=20 sp=20 splash=11.83`); the clump
        // was the defend's own, so the reading held itself
        let blast = self.their_blast();
        let theirs_def: std::collections::BTreeSet<i32> = theirs.iter().map(|x| x.0).collect();
        //
        // ...as they stand under fire, once a look sees them there: inside the reach of an armed enemy, the gaps of those
        // of the kind in it are the ones a blast meets. Taken as `form_up`'s gap always, every shell read as hitting one
        // unit, while in v1a52 a Goliath's hit 2.1 of ours a shooting second (up to 10) and a Catapult's 2.2 in v1a51 (deep
        // capture, `d_dmg` victims by shooter and second); 54 Pawns then read above 10 Fidos against two Goliaths
        // (`decide --labs`, 25:00), and Goliaths killed 109 of ours, 32,704 metal
        let fights = |k: i32| {
            self.def(k)
                .filter(|d| d.is_armed() && !d.builder && !theirs_def.contains(&k))
                .map(|d| (2.0 * d.radius).max(blast + d.radius))
        };
        // the samples a kept look is set against (`crowd_kept`): for our fighters, those seen under fire only, so a fight's
        // picture is kept through the gathered looks after it (owner, 2026-12-11: what drives the losses is the AI's own
        // judgement), and the `form_up` gap stands until one is seen
        let n_of: std::collections::BTreeMap<i32, usize> = by
            .iter()
            .map(|(d, v)| (*d, if fights(*d).is_some() { fought.get(d).map_or(0, |f| f.1) } else { v.1 }))
            .collect();
        (
            Crowd::of(all.0.into_iter(), all.1),
            by.into_iter()
                .map(|(d, v)| match (fought.remove(&d).filter(|f| f.1 > 1), fights(d)) {
                    (Some(f), _) => (d, Crowd::of(f.0.into_iter(), f.1)),
                    (None, Some(gap)) => (d, Crowd::apart(gap)),
                    (None, None) => (d, Crowd::of(v.0.into_iter(), v.1)),
                })
                .collect(),
            n_of,
        )
    }

    /// The group's force on `against`: each kind's damage on it (`dps_vs`) and health, times how many there are.
    /// The kinds are summed first, so a kind is weighed once however many of it there are
    pub fn force_of(&self, units: &[(i32, f32)], against: &[(i32, f32)]) -> Force {
        let mut kinds: Vec<(&Def, f32)> = Vec::new();
        for &(u, w) in units {
            if let Some(d) = self.def(u) {
                match kinds.iter_mut().find(|k| k.0.id == d.id) {
                    Some(k) => k.1 += w,
                    None => kinds.push((d, w)),
                }
            }
        }
        let mut f = Force::default();
        for &(d, w) in &kinds {
            f.dps += w * self.dps_vs(d, against);
            f.hp += w * d.health;
        }
        f
    }

    /// Their cheapest energy, in metal per e/s of net yield, among their faction's buildings (infinite: none).
    pub fn their_e_cost(&self) -> f32 {
        let pre = self.def(self.their_com).and_then(|d| d.name.get(..3)).unwrap_or("");
        self.defs.all.iter().filter(|d| d.name.starts_with(pre) && !d.mobile && !d.factory && d.make_e - d.upkeep_e > 0.0)
            .map(|d| d.cost_m / (d.make_e - d.upkeep_e)).fold(f32::INFINITY, f32::min)
    }

    /// The metal in buildings their income shows they own and we have not seen: the extractors behind their income above
    /// their commander's make (at the mean spot's yield, their cheapest extractor) with the energy that pays their upkeep
    /// (their cheapest energy), less those seen; and their tier-1 lab while none of theirs is seen. A player reading their
    /// income knows it stands on extractors, not towers. Shared by the tier-2 lab race (`econ.rs`) and their unseen
    /// towers (`base_unseen` in the attack)
    pub fn their_eco_unseen_m(&self) -> f32 {
        let pre = self.def(self.their_com).and_then(|d| d.name.get(..3)).unwrap_or("");
        let theirs_of = |d: &&Def| d.name.starts_with(pre) && !d.mobile;
        let tier = |d: &Def| d.param("techlevel").and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(1.0).floor();
        let mex = self.defs.all.iter().filter(theirs_of).filter(|d| d.is_mex() && d.extracts > 0.0)
            .min_by(|x, y| x.cost_m.total_cmp(&y.cost_m));
        let spot_m = self.spots.iter().map(|s| s.metal).sum::<f32>() / self.spots.len().max(1) as f32;
        let com_m = self.def(self.their_com).map_or(0.0, |d| d.make_m);
        let e_cost = self.their_e_cost();
        let upkeep = |d: &Def| if e_cost.is_finite() { d.upkeep_e.max(0.0) * e_cost } else { 0.0 };
        let owned_mex = mex.map_or(0.0, |x| {
            let n = (self.their_m_inc - com_m).max(0.0) / (spot_m * x.extracts).max(f32::EPSILON);
            n * (x.cost_m + upkeep(x))
        });
        let seen_mex: f32 = self.world.enemies.values().filter_map(|e| self.def(e.def)).filter(|d| d.is_mex())
            .map(|d| d.cost_m + upkeep(d)).sum();
        let lab1 = if self.world.enemies.values().any(|e| self.def(e.def).is_some_and(|d| d.factory)) {
            0.0
        } else {
            self.defs.all.iter().filter(theirs_of).filter(|d| d.factory && tier(d) == 1.0)
                .map(|d| d.cost_m).fold(f32::INFINITY, f32::min)
        };
        (owned_mex - seen_mex).max(0.0) + if lab1.is_finite() { lab1 } else { 0.0 }
    }

    /// What one unit of def `d` brings in square-law strength for its metal: the root of its damage a second
    /// against the enemy's mix times its health, over its value in metal.
    pub fn strength_per_metal(&self, d: &Def) -> f32 {
        let mix = self.enemy_mix();
        (self.dps_vs(d, &mix) * d.health).sqrt() / d.value(self.defs.e_per_m).max(f32::EPSILON)
    }

    /// The enemy force: what we remember of it, or - when that is less - what they could have if they put into units
    /// all the metal we did not put into our economy (they earn as we do while unseen: a player's worst case).
    pub fn enemy_force(&self) -> Force {
        self.enemy_force_vs(&self.our_mix())
    }

    /// The enemy force we can't rule out (`EnemyCtx::bound_m`), against our mix.
    pub fn enemy_force_bound(&self) -> Force {
        let c = self.enemy_ctx();
        let us = self.our_mix();
        let k = c.bound_m / c.budget_m.max(f32::EPSILON);
        let mix: Vec<(i32, f32)> = c.scaled.iter().map(|&(u, w)| (u, w * k)).collect();
        let (fs, fe) = (
            self.force_on(&c.seen, &c.base, &us),
            self.force_on(&mix, &c.base, &us),
        );
        if fe.strength() > fs.strength() {
            fe
        } else {
            fs
        }
    }

    /// The enemy force against our mix `us`: its dps follows what it shoots at (area damage over a packed group,
    /// range against range), so it is taken against the army it meets.
    pub fn enemy_force_vs(&self, us: &[(i32, f32)]) -> Force {
        let c = self.enemy_ctx();
        let (fs, fe) = (
            self.force_on(&c.seen, &c.base, us),
            self.force_on(&c.scaled, &c.base, us),
        );
        if fe.strength() > fs.strength() {
            fe
        } else {
            fs
        }
    }

    /// Each of theirs fires on our army `us`, or when it can't, on what our army stands to defend - an army it can't
    /// shoot doesn't stop it taking the base. Against our army alone, an army of Thunderbirds read Cortex's vehicles
    /// as no force at all (rs087 8:42-11:00: `ours=1643 enemy=0 unseen=0 ... budget=4229` with BARb's army 4200), so
    /// every ground fighter read as a loss (armwar=-23.8 at f=17130: one gave them something to shoot)
    fn force_on(&self, units: &[(i32, f32)], base: &[(i32, f32)], us: &[(i32, f32)]) -> Force {
        let mut f = Force::default();
        for &(u, w) in units {
            if let Some(d) = self.def(u) {
                // on our army when it can hurt it: the army is what fights it. The more of the two over-read it - our
                // buildings stand packed, a blast hits many - and the army sat idle while stronger from 3:00 to 17:00
                // (rs090 f=21600: `ours=3567 enemy=13235` while BARb's army was 3034 to our 4190 at 14:00)
                let on_us = self.dps_vs(d, us);
                f.dps += w * if on_us > 0.0 {
                    on_us
                } else {
                    self.dps_vs(d, base)
                };
                f.hp += w * d.health;
            }
        }
        f
    }

    /// What of the enemy force does not depend on the army it meets: their units seen, our buildings, and the budget
    /// spread over their mix - taken once a frame. Rebuilt for every metal spot of every extractor choice, it slowed the
    /// game until the engine stopped our AI (rs099: a game minute took 40 s of real time at 5:00 and 10 min at 16:00, and
    /// the hang dump stood in `dps_vs` under `enemy_force_vs` under the extractor spots' `worth`).
    pub fn enemy_ctx(&self) -> std::rc::Rc<EnemyCtx> {
        if let Some((t, c)) = self.enemy_cache.borrow().as_ref() {
            if *t == self.now {
                return c.clone();
            }
        }
        let them = self.enemy_mix();
        let seen: Vec<(i32, f32)> = {
            let mut m: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
            for e in self.world.enemies.values() {
                if self
                    .def(e.def)
                    .is_some_and(|d| d.is_armed() && !d.builder && d.mobile)
                {
                    *m.entry(e.def).or_default() += 1.0;
                }
            }
            m.into_iter().collect()
        };
        // what our army stands to defend: our buildings, by kind
        let base: Vec<(i32, f32)> = {
            let mut m: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
            for o in self
                .world
                .own
                .values()
                .filter(|o| o.done && self.def(o.def).is_some_and(|d| !d.mobile))
            {
                *m.entry(o.def).or_default() += 1.0;
            }
            m.into_iter().collect()
        };
        let us = self.our_mix();
        let fs = self.force_on(&seen, &base, &us);
        // Their army as a player reckons it: what was seen of it, and for what was not, their labs taken to work as ours
        // do (`mirror` below), corrected by what we meet. How many fighters we chose says nothing of how many they did:
        // that share put on them read 84 against 592 true at 5:00 (rs125) and 40 against 538 at 4:00 (sim tw21)
        let meet = self.meet_secs();
        // their fighters seen, where last seen, and those we killed: all the army they have shown us
        let shown: f32 = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| self.is_fighter(d))
            .map(|d| d.cost_m)
            .sum();
        let dead = self.world.killed_army_m;
        // an army comes out of a lab: none before their commander has one up, and no faster than the labs seen (one at
        // least) turn metal into their quickest-made fighters
        let com = self.def(self.their_com);
        let lab = com.and_then(|c| {
            c.options
                .iter()
                .filter_map(|&l| self.def(l))
                .filter(|l| l.factory && l.build_speed > 0.0)
                .min_by(|a, b| a.build_time.total_cmp(&b.build_time))
                .map(|l| (l, l.build_time / c.build_speed.max(f32::EPSILON)))
        });
        let labs = self
            .world
            .enemies
            .values()
            .filter(|e| self.def(e.def).is_some_and(|d| d.factory))
            .count()
            .max(1) as f32;
        let cap = lab.map_or(0.0, |(l, _)| {
            labs * l.build_speed
                * self
                    .their_options()
                    .into_iter()
                    .filter_map(|i| self.def(i))
                    .filter(|d| self.is_fighter(d) && d.build_time > 0.0)
                    .map(|d| d.cost_m / d.build_time)
                    .fold(0.0, f32::max)
        });
        // ...and no more than their income can pay, which is the ceiling a player reckons with: the labs we saw at their own
        // power are a floor on what they can turn out, not a ceiling, as labs and nanos unseen assist them (v1a30
        // 16:00-32:00: `cap=12.86`, one Vehicle Plant's pace, while they had a tier-2 plant from 12:15, an Experimental
        // Gantry from 22:45 and 12-17 nanos; the budget read 0.49-0.65 of their army from 20:00 and we attacked into one
        // 1.3-1.6x ours)
        let cap = cap.max(self.their_m_inc);
        let up = lab.map_or(0.0, |(_, up)| up);
        let made = cap * (self.now + meet - up).max(0.0);
        // the pace they turn out fighters, as seen: their lab's time also goes into constructors, and what it made shows
        // the share (rs124: 43 metal of fighters by 7:00 from a lab that could make 2000). Nothing seen yet: the lab's
        // full pace, the most it can have sent
        // - and no slower than our own pace at their income: what we see of them is what our sight covers (v1a24: 9.1% of
        // the map), and a player who can't see the other army reckons it spends as they do, both facing the same choices
        // (as `their_first` reads their lab off ours). Read off what we saw alone, v1a25's budget was half the truth from
        // 10:00 (12:00: `budget=1805` against 3,513 of BARb's army, `shown=1662`), and the raid parties went into their
        // base on `them=824` and were beaten where they stood (5 of 8)
        //   What is taken of ours is all our labs turned out, constructors too, and not our fighters alone: their labs work
        //   as ours do, and which of their kinds came out is not known until seen, so each is as likely as another, by
        //   metal (as the rest of the budget is spread below). Taken of our fighters alone it read itself: no fighter
        //   made, none reckoned of theirs, so none worth making (sim tw21 f=2805-4260: `sofar=40` while 172 metal of
        //   theirs stood at 3:00 and 538 at 4:00, five Construction Bots before the first Pawn, and one Grunt then
        //   killed our radar, three extractors and a Construction Bot)
        let kinds_made: Vec<&Def> =
            self.their_options().into_iter().filter_map(|i| self.def(i)).filter(|d| d.mobile && !d.commander).collect();
        let fighter_part = kinds_made.iter().filter(|d| self.is_fighter(d)).count() as f32 / kinds_made.len().max(1) as f32;
        let ours_made: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .chain(self.world.deaths.iter().filter_map(|d| self.def(d.0)))
            .filter(|d| d.mobile && !d.commander)
            .map(|d| d.cost_m)
            .sum::<f32>()
            * fighter_part;
        // - the share is of all we have earned, taken of all they have: our labs' average pace over our income of the
        // moment read 76.5 a second at 18:00 and 28.1 at 20:00, as our own income dipped, and their army 21,968 against
        // 9,089 true (v1a42's tape)
        let our_share = (ours_made / (self.start_m.max(0.0) + self.our_income_total).max(f32::EPSILON)).min(1.0);
        let mirror = our_share * self.their_m_inc;
        // nothing of their army seen yet: our own pace at their income, never their lab's full output (the lab's first
        // minutes go into constructors, theirs as ours: summed from their lab's start at its full output, the estimate
        // read 1,998 at 2:43 against BARb's real 146 (memory bb6) and 2,857 against 258 at 3:06 (bb7), and the army
        // held home while 4.2x the larger). The lab's output stays the ceiling: no lab turns out more
        let rate = if shown + dead > 0.0 {
            made_pace(&mut self.their_made.borrow_mut(), up, self.now, shown + dead, meet).max(mirror)
        } else {
            mirror
        }
        .min(cap);
        // what they have made, reckoned as ours: our share of all they have earned, no more than their labs could turn out
        // and no less than they have shown. Their army out of sight is in it: read off the army in sight plus one
        // crossing's output, the estimate stood 3-7x under the truth from 6:00 on (v1a28 12:00: `budget=2483` against
        // 5,645 of BARb's army), and the army held home while it was the larger
        let made_so_far = (our_share * (self.start_m.max(0.0) + self.their_income_total))
            .min(cap * (self.now - up).max(0.0))
            .max(shown + dead);
        // - carried on from what the last crossing's meetings left of it (`Stood`), not guessed anew from all they earned
        let last = self.stood.get();
        let reckoned = reckoned_on(last, made_so_far, dead, shown);
        // ...and what we meet says how much of it we have not seen: of their fighters met within the last crossing
        // (`meet`), those known from before it are to all met as those known are to all there are. A player who keeps
        // meeting the same units knows there are few others; one who meets new ones each time knows there are more. The
        // reckoning above is one such meeting more: alone with none met, it counts for less the more are met. Without it
        // nothing seen ever took the reckoning down: 33,604 against 2,590 true at 20:00, 2,730 of it known, and our 6,199
        // stayed home from 14:00 while they built 23,000 of buildings (sim vy7, lost at 25:03); 1.2-3.5x the truth from
        // 12:00 in five real games replayed (v1a30, v1a34, v1a42, v1a45, v1a50)
        let since = ((self.now - meet) * FPS) as i32;
        let (met, again, new_m) = self
            .world
            .enemies
            .values()
            .filter(|e| e.seen >= since)
            .filter_map(|e| self.def(e.def).filter(|d| self.is_fighter(d)).map(|d| (e, d)))
            .fold((0.0f32, 0.0f32, 0.0f32), |(n, k, m), (e, d)| {
                if e.since < since { (n + 1.0, k + 1.0, m) } else { (n + 1.0, k, m + d.cost_m) }
            });
        // - those first met within the crossing are, up to their labs' output over it (`rate * meet`), the ones made in it,
        // which the budget below already adds: counted as unseen stock as well, each new unit off their plant stood for
        // a hidden army twice over. At 10:00, 3 met and none known before put `budget=12129` against 5,516 of BARb's
        // army (Brutes x12, Levelers x6, Incisors x7), 43-62 Weasels in the mix against 1 true, and 19 of ours held at
        // home while 12 Brutes chased a Construction Vehicle off four jobs in a row (sim hg2 f=17913-19668, the
        // `unfinished` stop). Only the new ones beyond that output say there are more than were reckoned
        let new = met - again;
        let past = if new_m > 0.0 { new * ((new_m - rate * meet).max(0.0) / new_m) } else { 0.0 };
        // - the ratio met to met again is put on what we knew before the crossing, the marked: those first met in it are
        // already in `shown`. Put on all of `shown`, each new one counted twice: 13 of 27 met new at 9:42 read
        // `budget=6645` against 3,402 of BARb's army (`shown=3723`), `fe=11700` against our `fs=7706`, and our army
        // went at them in parts of 1-8 while they killed 3,662 of ours for 840 by 11:00 (sim gate 2026-12-16 f=17437, lost
        // at 19:27). None known before, none marked: the reckoning stands, and no less than shown
        let before = (shown - new_m).max(0.0);
        let standing = if before > 0.0 {
            (before * ((again + past + reckoned / before) / (again + 1.0)).max(1.0)).max(shown)
        } else {
            reckoned.max(shown)
        };
        // the army we meet: what stands of what they made, and what their pace adds while their fastest raider crosses -
        // the moment our own force is taken at (`our_force_met`, our labs' pace likewise)
        let budget = standing + rate * meet;
        // one crossing's meetings are weighed once: kept as the start of the next only when a crossing has passed
        if last.map_or(true, |l| self.now - l.at >= meet) {
            self.stood.set(Some(Stood { at: self.now, army: standing, dead, made: made_so_far }));
        }
        // what a look at them would show: what they earned that nothing seen accounts for - their buildings and labs,
        // their constructors (seen or killed), their army (seen or killed). Not a guess of where it went: the metal we
        // can't place (their store is in it too, and a look doesn't show it - a player can't tell it apart either)
        let seen_static: f32 = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| !d.mobile)
            .map(|d| d.cost_m)
            .sum();
        let bought =
            |d: &&Def| d.mobile && d.builder && d.id != self.our_com && d.id != self.their_com;
        let seen_b: f32 = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(bought)
            .map(|d| d.cost_m)
            .sum::<f32>()
            + self.world.killed_builder_m;
        let so_far = self.start_m.max(0.0) + self.their_income_total;
        let placed_m = seen_static + seen_b + shown + dead;
        let unplaced = (so_far - placed_m).max(0.0);
        // the pace seen measures their output only once we have looked at where it is made: rs243 saw two Grunts and none
        // of their base, and read `budget=98 unplaced=2473` at 3:47 (f=6810) against 691 of BARb's army at 4:00; our
        // commander walked to a Floating Converter in the middle and died there at 4:51
        // - and a look is not a watch: gated on any building seen (rs244: `static=870` from 1:29), then on their lab seen
        // (rs244 offline: the scout's look before it died at 1:48 put `bound=budget=31` at f=3030 against 146 of BARb's
        // army at 2:00), the bound never acted, and the commander built the middle's Floating Converters at 1:43-3:31 on
        // `com_risk=3-205`. What we have seen is already off `unplaced`; what is left we can't rule out, whatever we saw
        let bound_m = budget.max((unplaced + shown).min((made - dead).max(shown)));
        // the army we meet: what we see of it, unit for unit, and the rest of the budget - metal we know they have and
        // have not seen - spread over every fighter their labs can make, by metal, as no look has ruled any of them out.
        // Spread over the mix seen instead, the two Grunts in sight stood for the whole army, the labs massed their answer
        // and met what we had not seen with it (v1a23: Skaters x3-7 to 6:00, Hammers x46-68 from 14:00 to 30:00 while
        // BARb went to tier 2; owner, 2026-12-09: "think about building a balanced mix because you wont be able to react
        // fast enough if your scouting skill is trash"). The more we look, the more of it is what we saw
        let seen_now: f32 = seen
            .iter()
            .filter_map(|&(t, w)| self.def(t).map(|d| w * d.cost_m))
            .sum();
        // each lab of theirs, seen or not ruled out, with the fighters it makes: the unseen metal comes out of labs, each at its
        // own pace. Their labs seen; none seen, the tier-1 kinds their commander's labs make, as one lab
        let open_of = |l: &Def| -> Vec<&Def> {
            l.options
                .iter()
                .filter_map(|&o| self.def(o))
                .filter(|d| self.is_fighter(d) && d.cost_m > 0.0 && (d.flies || self.reach.contains(&d.path_type)))
                .collect()
        };
        let mut labs: Vec<(Option<&Def>, Vec<&Def>)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| d.factory)
            .map(|l| (Some(l), open_of(l)))
            .collect();
        if labs.is_empty() {
            let t1: Vec<&Def> = self
                .their_t1
                .iter()
                .filter_map(|&o| self.def(o))
                .filter(|d| self.is_fighter(d) && d.cost_m > 0.0 && (d.flies || self.reach.contains(&d.path_type)))
                .collect();
            labs.push((None, t1));
        }
        // and an advanced lab we have not seen but cannot rule out: one their tier-1 constructor builds, paid for by the
        // metal nothing seen accounts for (`unplaced`), and finished by now - their lab up, the constructor made, the lab
        // built at that constructor's pace. A player does not need to see it to fear it (v1a23: BARb's tier 2 and 3 met
        // 68 Hammers at 24:00, no advanced lab of theirs ever in sight)
        let n_seen = labs.len();
        if let Some(c) = com {
            for l in c.options.iter().filter_map(|&o| self.def(o)).filter(|l| l.factory && l.build_speed > 0.0) {
                let l_up = l.build_time / c.build_speed.max(f32::EPSILON);
                for cv in l.options.iter().filter_map(|&o| self.def(o)).filter(|d| d.builder && d.mobile && d.build_speed > 0.0) {
                    let cv_out = l_up + cv.build_time / l.build_speed;
                    for a in cv.options.iter().filter_map(|&o| self.def(o)).filter(|a| a.factory && !c.options.contains(&a.id)) {
                        if unplaced >= a.cost_m
                            && self.now >= cv_out + a.build_time / cv.build_speed
                            && !labs.iter().any(|x| x.0.is_some_and(|x| x.id == a.id))
                        {
                            labs.push((Some(a), open_of(a)));
                        }
                    }
                }
            }
        }
        // (each marked whether we saw it or reckon it unseen)
        let labs: Vec<(Option<&Def>, Vec<&Def>, bool)> =
            labs.into_iter().enumerate().map(|(i, (l, o))| (l, o, i >= n_seen)).filter(|x| !x.1.is_empty()).collect();
        // its pace: the metal a second it turns into its fighters, its build power over their mean build time per metal
        // (as `cap` reckons a lab's output); none known, one share
        let pace = |l: &Option<&Def>, open: &[&Def]| {
            l.map_or(1.0, |l| {
                l.build_speed * open.iter().map(|d| d.cost_m / d.build_time.max(f32::EPSILON)).sum::<f32>() / open.len() as f32
            })
        };
        let raw: Vec<f32> = labs.iter().map(|(l, o, _)| pace(l, o)).collect();
        let raw_all: f32 = raw.iter().sum();
        // - and a lab reckoned unseen by how likely it stands given the fighters of theirs we know: were it up, each of them
        // came out of it by its share of their pace, so `k` known and none its own leave it `(1 - share)^k`. Every lab
        // their constructor could build stood in at full pace once their unplaced metal paid for it: in the plant's mix
        // at 21:21, 22.7 Roaches, 14.8 Vampires, 6.9 Hurricanes, Apexes and Salamanders, none ever built, around 1.7
        // Sumos; the Penetrator read `fight=890` against the Bulldog's 1,269, four Sumos killed 8,100 of ours and none
        // died (sim gq3 f=38431, lost at 25:15; owner, 2026-12-15: "of course youd send t1 vs t2")
        // (the fighters of theirs we have known: those in memory, and those we killed, each a unit that came out of a lab.
        // Read off memory alone, the dead fell out of the evidence: in gs1 at 19:00, 41 Brutes, 35 Levelers and 21
        // Incisors made, one Vehicle Plant theirs, the mix still held 1.9 Vampires and 0.9 Hurricanes)
        let known: Vec<(i32, f32)> = self
            .world
            .enemies
            .values()
            .filter(|e| self.def(e.def).is_some_and(|d| self.is_fighter(d)))
            .map(|e| (e.def, 1.0))
            .chain(self.world.killed_kinds.iter().map(|(&t, &n)| (t, n)))
            .collect();
        let paces: Vec<f32> = labs
            .iter()
            .zip(&raw)
            .map(|((_, open, guessed), &p)| {
                if !guessed {
                    return p;
                }
                let k: f32 = known.iter().filter(|t| !open.iter().any(|d| d.id == t.0)).map(|t| t.1).sum();
                p * (1.0 - p / raw_all.max(f32::EPSILON)).max(0.0).powf(k)
            })
            .collect();
        let all_pace: f32 = paces.iter().sum();
        let rest = (budget - seen_now).max(0.0);
        let mut mix: std::collections::BTreeMap<i32, f32> = seen.iter().copied().collect();
        if labs.is_empty() {
            // nothing they can make is known: the mix seen (or the fallback `them`) stands for it, as before
            let n: f32 = them.iter().map(|p| p.1).sum();
            let mean_cost = them
                .iter()
                .filter_map(|&(t, w)| self.def(t).map(|d| w * d.cost_m))
                .sum::<f32>()
                / n.max(f32::EPSILON);
            let k = budget / mean_cost.max(f32::EPSILON) / n.max(f32::EPSILON);
            mix = them.iter().map(|&(t, w)| (t, w * k)).collect();
        } else {
            // the rest of the budget by each lab's share of their pace, and within a lab by metal over every fighter it
            // makes, as no look has ruled any out. Spread by metal over every kind of every lab alike, the 31 tier-1 kinds
            // held most of it: at 30:35 the plant reckoned 16 Rovers, 6 Roaches and 3 Incisors of theirs, budget 27,181
            // where BARb had about 3 Reapers, 3 Vrocs and 2 Banishers, and our Bot Lab put Pawns first at `armpw=7.254`
            // against `armbull=2.912` from its tier-2 neighbour; from 28:00, 84 Ticks, 43 Stouts, 31 Pawns made, while
            // Goliaths and Karganeths took 33,700 of ours (sim gate 2026-12-15; owner, 2026-12-15: "of course youd send t1
            // vs t2")
            for ((_, open, _), p) in labs.iter().zip(&paces) {
                let share = rest * p / all_pace.max(f32::EPSILON) / open.len() as f32;
                for d in open {
                    *mix.entry(d.id).or_default() += share / d.cost_m;
                }
            }
        }
        let scaled: Vec<(i32, f32)> = mix.into_iter().filter(|p| p.1 > 0.0).collect();
        let fe = self.force_on(&scaled, &base, &us);
        // the mix the budget is spread over, each kind with its count, its dps on us and its hp: what makes the force
        // (rs091:  from , and the log could not say which units made it)
        let mix_note: Vec<String> = scaled
            .iter()
            .filter_map(|&(t, w)| self.def(t).map(|d| (d, w)))
            .map(|(d, w)| {
                format!(
                    "{}x{w:.1}(dps={:.0} hp={:.0} c={:.0})",
                    d.name,
                    self.force_on(&[(d.id, 1.0)], &base, &us).dps,
                    d.health,
                    d.cost_m
                )
            })
            .collect();
        self.prior_note.replace(format!(
            "[inc={:.1}(seen={:.1} com={:.1} floor={:.1} spent={:.0} shown={:.1}) earned={so_far:.0} static={seen_static:.0} builders={seen_b:.0} shown={shown:.0} dead={dead:.0} rate={rate:.2} sofar={made_so_far:.0} carried={reckoned:.0} newm={new_m:.0} mirror={mirror:.2} met={met:.0}/{again:.0} cap={cap:.2} up={up:.0} made={:.0} budget={budget:.0} unplaced={unplaced:.0} bound={bound_m:.0} fs={:.0} fe={:.0} mix={}]",
            self.their_m_inc,
            self.their_inc_parts[0],
            self.their_inc_parts[1],
            self.their_inc_parts[2],
            self.their_inc_parts[3],
            self.their_inc_parts[4],
            made.min(1e9),
            fs.strength(),
            fe.strength(),
            mix_note.join(",")
        ));
        let seen_m: f32 = seen
            .iter()
            .filter_map(|&(t, n)| self.def(t).map(|d| n * d.cost_m))
            .sum();
        let unplaced_m = unplaced;
        let now_m: f32 = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar)
            .filter_map(|e| self.def(e.def))
            .filter(|d| d.is_armed() && !d.builder && d.mobile)
            .map(|d| d.cost_m)
            .sum();
        let unknown_m = (budget.max(seen_m) - now_m).max(0.0);
        let c = std::rc::Rc::new(EnemyCtx {
            standing_m: standing,
            seen,
            base,
            scaled,
            unplaced_m,
            unknown_m,
            bound_m,
            budget_m: budget,
            static_unseen_m: (unplaced - (budget - shown).max(0.0)).max(0.0),
        });
        *self.enemy_cache.borrow_mut() = Some((self.now, c.clone()));
        c
    }

    /// What a look at their base is worth: the metal of their economy and army we only estimate - every decision the
    /// army makes reads it - and no more than the army those decisions move (#133, rs100: `budget=7115` against a real
    /// 2890, the army on defend all game).
    pub fn look_value(&self) -> f32 {
        self.look().value(0.0)
    }

    /// The parts of `look_value`, and how long our scouts live out there: what any one look nets (`Look::net`)
    pub(crate) fn look(&self) -> Look {
        let army_m: f32 = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .filter_map(|o| self.def(o.def))
            .map(|d| d.value(self.defs.e_per_m))
            .sum();
        // no more than the metal those decisions move: the army, and what we spend before what was seen is stale - one
        // crossing of their fastest raider, the time their army can change in (rs101: capped at the army alone, the look
        // was worth 0 while we had none, `scout=armflea:993/198 look=0`, and the lab never made a scout)
        // - and what we spend while the scout lives on: it goes from one place of theirs to the next until it dies, and
        // each place it reaches makes the last look new again. Its life is ours measured: the seconds our scouts were out
        // over how many died there (the mean of an exponential life, as the constructors' life), the whole horizon before
        // any has died. Cut to one walk to their base until one has died, it made the opening worse on eight openings of
        // BARb's played by both versions: the metal a second at 4:00 went 26 -> 20 and the radar 155 -> 237 s (medians,
        // sims bz189 and bz192, the same seeds). With no life counted at all, a Rover read 7.6 times its cost against 9-24 for each further constructor, the first was chosen at 2:46 and done at 3:20 in all eight sims, and lived 37-206 s (wy1-wy8, the comp stop at 3:00; the
        // three same-map winners' first Rovers 1:24-1:50: 57d1df, 18a204, ea2503)
        // - of all our side's teams
        let [_, _, out, died] = self.army.scout_book;
        // (none dead yet: the horizon, for the risk of one trip as well)
        let life = if died > 0.0 { (out / died).max(f32::EPSILON) } else { self.h.max(f32::EPSILON) };
        let lives = if died > 0.0 { life * (1.0 - (-self.h / life).exp()) } else { self.h };
        Look {
            // (only what the eyes in the air leave unseen: `eyes_leave`)
            unplaced: self.enemy_ctx().unplaced_m * self.eyes_leave(),
            army: army_m,
            inc: self.m_inc,
            span: self.meet_secs() + lives,
            life,
            h: self.h.max(f32::EPSILON),
            book: self.army.scout_book,
        }
    }

    /// One member for each kind and half a sight of ground: those beside it have the same way to walk, and are not asked
    /// for theirs (200 members asked 10,065-14,850 walks a minute for one scout, runs/v1a93 replayed, 8:00-13:00)
    pub(crate) fn look_from(&self, may: impl Fn(i32) -> bool) -> Vec<i32> {
        let mut out: Vec<(i32, i32, Vec3)> = Vec::new();
        for &u in self.army.members.iter().filter(|&&u| may(u)) {
            let Some(o) = self.world.own.get(&u) else { continue };
            let Some(d) = self.def(o.def).filter(|d| d.speed > 0.0 && d.los > 0.0) else { continue };
            if !out.iter().any(|x| x.1 == d.id && x.2.d2(&o.pos) <= d.los / 2.0) {
                out.push((u, d.id, o.pos));
            }
        }
        out.into_iter().map(|x| x.0).collect()
    }

    /// The most a member nets by looking at their base (`Look::net`, the scout's own measure): `f32::MIN` with none.
    /// A member whose road a dead scout holds (its verdict in `scout_roads`) is no look: it dies on the way like the one
    /// before it. Counted, it outbid the Scout plane of the Aircraft Plant built for exactly that held road
    /// (`eye_info`): sim es28 f=15375 `scout=armpeep:2563/1512`, the plant's first unit a Banshee, the army 6% tier-1 air
    /// at 6:00-10:00 (the `comp` stop; the 3 Comet Catcher winners build no air before 10:00), the Scout plane at 10:55
    /// None either once no member has a place left to look at (`scout_none`): sim idle49, every spot of their box looked
    /// at once by f=18367, no walker sent for the next 7,300 frames with 24,137 metal of theirs unplaced, and the Aircraft
    /// Plant refused its Finch for a Grunt's look that could not be (`scout=corfink:2319/770 look=12356`), empty at 14:15
    pub(crate) fn member_look(&self, look: &Look) -> f32 {
        if self.army.scout_none {
            return f32::MIN;
        }
        let of: Vec<(&Def, Vec3)> = self
            .look_from(|u| self.army.scout_roads.1.get(&u).is_none_or(|r| !r.2))
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .filter_map(|o| self.def(o.def).map(|d| (d, o.pos)))
            .collect();
        let net = |i: usize, t: f32| -look.net(of[i].0.value(self.defs.e_per_m), t, t);
        super::est::walk::nearest_of(
            of.len(),
            |i| net(i, self.line_own(of[i].0, of[i].1, self.enemy_home, 0.0)),
            |i| net(i, self.walk_own(of[i].0, of[i].1, self.enemy_home, 0.0)),
        )
        .map_or(f32::MIN, |x| -x.0)
    }

    /// The best look a lab of ours could make from now, `Look::net` with its build before its walk, and the seconds until
    /// it is out: what a member's look is held against (`scout`). Two Wolverines, 213 metal each, went alone at 2:29 and
    /// 6:42 and died at 4:38 and 7:47 (Angel Crossing, 2026-12-24) while the Vehicle Plant that made them makes a Rascal
    /// for 31, there sooner. None with no lab that makes one
    pub(crate) fn lab_look(&self, look: &Look) -> Option<(f32, f32)> {
        let mut best: Option<(f32, f32)> = None;
        for (l, o) in self.world.own.values().filter(|o| o.done).filter_map(|o| self.def(o.def).filter(|l| l.factory && !l.mobile).map(|l| (l, o))) {
            // what it has on its pad comes first
            let pad = self.world.own.values().filter(|q| !q.done && q.pos.d2(&o.pos) <= l.radius).filter_map(|q| self.def(q.def)).map(|q| q.build_time).fold(0.0, f32::max);
            for d in l.options.iter().filter_map(|&u| self.def(u)).filter(|d| d.mobile && !d.builder && !d.commander && d.speed > 0.0 && d.los > 0.0) {
                let made = (pad + d.build_time) / l.build_speed.max(f32::EPSILON);
                let worth = d.value(self.defs.e_per_m);
                let net = |t: f32| look.net(worth, made + t, t);
                // the ones that could still be the best by the line are walked
                if best.is_some_and(|b| net(self.line_own(d, o.pos, self.enemy_home, 0.0)) <= b.0) {
                    continue;
                }
                let n = net(self.walk_own(d, o.pos, self.enemy_home, 0.0));
                if best.is_none_or(|b| n > b.0) {
                    best = Some((n, made));
                }
            }
        }
        best
    }

    /// The same for a unit a lab of ours is already ordered to make (`fac_order`, `fac_next`): it is the
    /// look on its way, and `Army::scout` names it only once it is sent. Not counted, the Vehicle Plant queued a second
    /// Rover behind the first at f=2580 (`next armfav scout v=39.07` over a constructor at 22.9) in all eight sims
    /// xa1-xa8, the first still in its yard: the first constructor came 16 s later than in wy1-wy8, no radar stood by
    /// 3:00 and 10 extractors stood at 4:00 against 14. Once no walker has a place left to look at (`scout_none`) only
    /// an eye in the making is a look. `f32::MIN` with none.
    pub(crate) fn ordered_look(&self, g: &Game, look: &Look) -> f32 {
        self.fac_order
            .iter()
            .chain(self.fac_next.iter())
            .filter(|&(&lab, _)| self.lab_queued(g, lab))
            .filter_map(|(lab, &(_, u, _))| {
                let l = self.world.own.get(lab)?;
                let bp = self.def(l.def)?.build_speed.max(f32::EPSILON);
                let d = self.def(u).filter(|d| d.mobile && !d.builder && d.speed > 0.0 && d.los > 0.0)?;
                (!self.army.scout_none || super::eyes::is_eye(d)).then(|| {
                    let t = self.walk_own(d, l.pos, self.enemy_home, 0.0);
                    look.net(d.value(self.defs.e_per_m), d.build_time / bp + t, t)
                })
            })
            .fold(f32::MIN, f32::max)
    }

    /// Seconds until the armies meet, worked out once a frame (`meet_secs_now`): nothing of the asker's is in it, and each look at a lab's
    /// constructor asked it anew, 5 ms a time (v1a274 T0 80:00-97:00: 21 s in 4,234)
    pub fn meet_secs(&self) -> f32 {
        if let Some(v) = self.kept(&self.meet_kept, &()) {
            return v;
        }
        let v = self.meet_secs_now();
        self.keep(&self.meet_kept, (), v);
        v
    }

    /// Seconds until the armies meet: their fastest ground raider crossing between the bases.
    fn meet_secs_now(&self) -> f32 {
        // their fastest ground fighter; with only an Aircraft Plant left, its planes; with no fighter at all, their
        // commander, which walks too. rs226 f=35580: their only lab was a new Aircraft Plant, no ground fighter was left
        // among the options, the distance was divided by EPSILON, and their army read 88424448000 metal (`enemy=2.4e11`),
        // which turned a 6389-to-156 attack into a defend.
        let opts: Vec<&Def> = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| self.is_fighter(d) && d.speed > 0.0)
            .collect();
        // the soonest of each kind's walk between the bases over the ground it walks (`walk_own`): the fastest by speed
        // alone was timed along the line, and a kind that climbs round a cliff read as quick as one that crosses
        // (only the kinds that can still be the soonest are walked, and the next answer only where the one before is none)
        let soonest = |air: bool| {
            let of: Vec<&Def> = opts.iter().copied().filter(|d| air || !d.flies).collect();
            super::est::walk::nearest_of(
                of.len(),
                |i| self.line_own(of[i], self.enemy_home, self.home, 0.0),
                |i| self.walk_own(of[i], self.enemy_home, self.home, 0.0),
            )
            .map(|x| x.0)
            .filter(|t| t.is_finite())
        };
        soonest(false)
            .or_else(|| soonest(true))
            .or_else(|| self.def(self.their_com).map(|c| self.walk_own(c, self.enemy_home, self.home, 0.0)))
            .unwrap_or(f32::INFINITY)
    }

    /// Our army as it stands: the force of the army's living members, their damage taken against the enemy's mix.
    pub fn our_force(&self) -> Force {
        let them = self.enemy_mix();
        let us: Vec<(i32, f32)> = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.def, 1.0))
            .collect();
        self.force_of(&us, &them)
    }

    /// Our army when the armies meet, the same moment the enemy's force is taken at: what stands now plus what our labs
    /// go on making by then at the rate they have made fighters so far (fighter metal out, alive or dead, over the
    /// seconds since our first lab went up). A unit's worth is its margin on that army. Not the labs' capacity: valued
    /// against fighters it was assumed to make, each fighter looked small and the lab made constructors instead, so the
    /// assumed army never came (rs050: armck=11.8-21 against armpw=9.6-11, army 0 against 606 at 5:00; rs048: our army
    /// taken as it stood, 0, the first fighters took the whole share and a constructor's metal turned into a batch of
    /// them scored armck=569 against armpw=33).
    pub fn our_force_met(&self) -> Force {
        // once a frame, as the enemy's (`enemy_ctx`): it walks every unit and every death
        if let Some((t, f)) = self.met_cache.get() {
            if t == self.now {
                return f;
            }
        }
        let f = self.our_force_met_now();
        self.met_cache.set(Some((self.now, f)));
        f
    }

    /// `our_force_met` worked out afresh: the army now plus what our labs add by the time the armies meet, at the
    /// rate fighter metal has come out since our first lab (bounded by our metal income), over the time their fastest
    /// ground fighter takes from their home to ours.
    fn our_force_met_now(&self) -> Force {
        let them = self.enemy_mix();
        let now = self.our_force();
        let ev = self.defs.e_per_m;
        let fighter_v = |def: i32| {
            self.def(def)
                .filter(|d| self.is_fighter(d))
                .map_or(0.0, |d| d.value(ev))
        };
        let made_m: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .map(|o| fighter_v(o.def))
            .sum::<f32>()
            + self
                .world
                .deaths
                .iter()
                .map(|d| fighter_v(d.0))
                .sum::<f32>();
        let since = self.labs_since();
        let rate = since.map_or(0.0, |f| {
            made_m / (self.now - f as f32 / super::FPS).max(1.0 / super::FPS)
        });
        // their soonest ground fighter's walk between the bases, over the ground each walks
        // (the quickest on the line first: only those that can still be the soonest are walked, `meet_secs`)
        let foes: Vec<&Def> = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| self.is_fighter(d) && !d.flies && d.speed > 0.0)
            .collect();
        let meet = super::est::walk::nearest_of(
            foes.len(),
            |i| self.line_own(foes[i], self.enemy_home, self.home, 0.0),
            |i| self.walk_own(foes[i], self.enemy_home, self.home, 0.0),
        )
        .map_or(f32::INFINITY, |x| x.0);
        // none walks to us: they meet no sooner than the horizon, so what we add over it is counted
        let meet = meet.min(self.h);
        let budget = (rate * meet).min(self.m_inc * meet);
        let mix = self.our_mix();
        let n: f32 = mix.iter().map(|p| p.1).sum();
        let mean_cost = mix
            .iter()
            .filter_map(|&(t, w)| self.def(t).map(|d| w * d.value(ev)))
            .sum::<f32>()
            / n.max(f32::EPSILON);
        let k = budget / mean_cost.max(f32::EPSILON) / n.max(f32::EPSILON);
        let scaled: Vec<(i32, f32)> = mix.iter().map(|&(t, w)| (t, w * k)).collect();
        let more = self.force_of(&scaled, &them);
        Force {
            dps: now.dps + more.dps,
            hp: now.hp + more.hp,
        }
    }

    /// What a post's allied fighters add to it (kind, count, worth), those lost since left out: a joint post judged on our
    /// own alone is too weak at the next look, as it was when it called them
    fn led_to(&self, key: (i32, Option<i32>)) -> Vec<(i32, f32, f32)> {
        let led = self.army.post_led.borrow();
        let units = led.get(&key).into_iter().flat_map(|l| l.2.iter()).filter(|u| self.world.ally_mob.contains_key(&u.0));
        units.filter_map(|u| self.def(u.1)).map(|d| (d.id, 1.0, d.value(self.defs.e_per_m))).collect()
    }

    /// Our armed buildings and commander that fight a raider at `at` for sure: within their reach of it less the raider's
    /// own reach of them, so it cannot stand off and hit the building from outside them. As (def, 1, value). The fight at
    /// our building is not the detachment alone, as a player defends at home under the towers (rs218 f=14400-14550:
    /// `[ANV-SKIP] #20015 ... n=5 of 5 loss=inf gs=3122` with three Sentries and the commander at the base); counted by
    /// their reach of the building alone, six Sentries and the commander covered (2433,1601) `n=0 ... loss=0` while
    /// Leveler #27037, r315, killed the constructor and radars there from outside them (decide f=14400-14760)
    pub fn stand_at(&self, at: Vec3, rd: &Def) -> Vec<(i32, f32, f32)> {
        self.world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|d| (o, d)))
            .filter(|(o, d)| {
                d.is_armed()
                    && (!d.mobile || d.commander)
                    && o.pos.d2(&at) + self.defs.range_vs(rd, d).max(rd.range_ground)
                        <= self.defs.range_vs(d, rd)
            })
            .map(|(_, d)| (d.id, 1.0, d.value(self.defs.e_per_m)))
            .collect()
    }
    /// What one more of `d` is worth while the enemy answers it with the same metal.
    /// What a building of ours is worth standing: its cost, and an extractor's metal over the horizon (a lab's worth is
    /// the army it makes, priced where the fronts are weighed). The fronts and the intercepts weigh it alike: the save at an
    /// extractor counted its cost alone while the Pawn held there was weighed over the horizon, and one Pawn skipped the
    /// Grunt on our extractor six times (vs110 f=4387-4567, `[ANV-SKIP] ... save=124 loss=0 held=283`) and went raiding
    pub fn building_worth(&self, od: &Def, at: &Vec3) -> f32 {
        od.value(self.defs.e_per_m) + self.mex_yield(od, at) * self.h
    }

    /// The metal a second an extractor of ours brings on the spot nearest `at`; nothing for any other building. Apart from
    /// `building_worth` so the D-gun's price (`dgun_worth`) takes the same income
    pub(crate) fn mex_yield(&self, od: &Def, at: &Vec3) -> f32 {
        if od.is_mex() {
            self.spots
                .iter()
                .map(|sp| (sp.pos.d2(at), sp.metal))
                .min_by(|x, y| x.0.total_cmp(&y.0))
                .map_or(0.0, |x| x.1)
                * od.extracts
        } else {
            0.0
        }
    }

    /// What one member of this kind is worth in the body a second, the rate a post weighs it against: its fighter value over
    /// the horizon, or, while the body goes out (attack, raid), its metal's share of that decision's value a second,
    /// whichever is more. Weighed at its fighter value alone, an attack's members read as idle: v1a17 12:01-13:49, posts
    /// took 17 of the 22 attacking their base (`f=21757 attack kept n=22`, `f=21787 defend n=5`), and the rest made five
    /// 1-30 s attacks at exchange 0.19, two at `keep` 0.03 and 0.14 on what was left (`f=23167 attack n=15 ... keep=0.14`)
    pub fn in_body(&self, d: &Def) -> f32 {
        let idle = self.fighter_value(d).max(0.0) / self.h.max(1.0 / FPS);
        let (rate, m) = self.army.body_rate;
        idle.max(body_share(rate, m, d.value(self.defs.e_per_m)))
    }

    /// Our fighters beside a fight go into it, whatever raider they were on, as a player throws everyone near into the fight that is on, wins it
    /// and goes on. In v1a270 and v1a268 to 21:00 (`tools/contacts.py`) 209 and 122 meetings of fighters, those begun at two to one and better
    /// with five to seven times their metal within 900: 24 s in 14 and 13 % of ours had a foe in range, 52 and 58 % of theirs, and we lost
    /// 14,168 metal for 11,385 in the first game's. Who stood by walked past to a raider 71 s away, or stood
    /// - A fight is on where one of theirs and one of ours are in reach of each other; in it are all of theirs whose fire covers the place, and
    ///   those in sight who reach it before it is over (`with_latecomers`)
    /// - Who comes: the soonest there until together they win it, and who arrives before it is over (`wave_of`), allies near counted as they
    ///   stand. Lost by all of them, or worth less than the time it takes them from the rest (`in_body`), it pulls nobody in
    /// - A raider that lost a hunter to it is weighed again, so those left don't walk at it alone
    fn into_fights(&mut self, g: &Game, seen_now: &BTreeSet<i32>) {
        let (f, ev) = (g.frame, self.defs.e_per_m);
        self.army.fought.clear();
        // ours that may go: of the body and on hunts, not with a party, under repair, lent or on an escort
        let ours: Vec<(i32, Vec3, &Def)> = (self.army.members.iter())
            .filter(|u| self.army.hunt.contains_key(u) || !self.army.away(u))
            .filter_map(|u| self.world.own.get(u))
            .filter_map(|o| self.def(o.def).filter(|d| d.mobile && !d.flies && d.range_ground > 0.0).map(|d| (o.id, o.pos, d)))
            .collect();
        // theirs in sight: id, place, def, reach
        let foes: Vec<(i32, Vec3, &Def, f32)> = (self.world.enemies.values())
            .filter(|e| e.los || e.radar)
            .filter_map(|e| self.def(e.def).filter(|d| d.is_armed() && !d.flies && d.range_ground > 0.0).map(|d| (e.id, e.pos, d, self.world.reach(e.id, d))))
            .collect();
        let mut sent: Vec<(i32, i32)> = Vec::new();
        let mut saw: Vec<(i32, f32)> = Vec::new();
        let mut told: BTreeSet<i32> = BTreeSet::new();
        let mut fought: BTreeSet<i32> = BTreeSet::new();
        for e in foes.iter().filter(|e| e.2.mobile) {
            if fought.contains(&e.0) || !ours.iter().any(|u| u.1.d2(&e.1) <= u.2.range_ground.max(e.3)) {
                continue;
            }
            let pack: Vec<&(i32, Vec3, &Def, f32)> = foes.iter().filter(|o| o.1.d2(&e.1) <= o.3).collect();
            // along: theirs come by the straight way, the soonest they can be here
            let mut late: Vec<(f32, i32)> = (foes.iter().filter(|o| o.2.mobile && o.1.d2(&e.1) > o.3))
                .map(|o| ((o.1.d2(&e.1) - o.3) / o.2.speed.max(1.0), o.2.id))
                .collect();
            late.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let late_secs: Vec<f32> = late.iter().map(|l| l.0).collect();
            // theirs with so many of the late ones, each worked out once a fight: asked again for every one of ours who comes
            let sides: std::cell::RefCell<BTreeMap<usize, std::rc::Rc<Vec<(i32, f32)>>>> = Default::default();
            let theirs_now = |n: usize| super::econ::merge_kinds(&pack.iter().map(|o| o.2.id).chain(late[..n].iter().map(|l| l.1)).map(|k| (k, 1.0)).collect::<Vec<_>>());
            let worth: f32 = pack.iter().filter(|o| o.2.mobile).map(|o| o.2.value(ev)).sum();
            // whom each would go for: the nearest of them it can hurt, and how soon it has that in range
            let mut coming: Vec<(f32, i32, f32, i32, i32)> = Vec::new();
            let t_near = super::econ::TimeOnDrop::new(self, "fights.near");
            for &(u, at, d) in ours.iter().filter(|u| !told.contains(&u.0)) {
                let near = (pack.iter().filter(|o| o.2.mobile && self.defs.dps(d, o.2) > 0.0))
                    .min_by(|a, b| a.1.d2(&at).total_cmp(&b.1.d2(&at)).then(a.0.cmp(&b.0)));
                let Some(x) = near else { continue };
                // along: no walk is shorter than the straight way, so one too far off by that is not walked out
                let straight = (x.1.d2(&at) - d.range_ground).max(0.0) / d.speed.max(1.0);
                if straight * self.in_body(d) > worth {
                    continue;
                }
                let secs = if straight > 0.0 { self.walk_own(d, at, x.1, d.range_ground) } else { 0.0 };
                if secs.is_finite() {
                    coming.push((secs, d.id, 1.0, u, x.0));
                }
            }
            for &(at, k, n) in &self.ally_clumps {
                if let Some(d) = self.def(k).filter(|d| d.mobile && !d.flies && d.range_ground > 0.0) {
                    // along: an ally's clump is known by its middle only, so the straight way to the fight is as near as it can be told
                    let secs = (at.d2(&e.1) - d.range_ground).max(0.0) / d.speed.max(1.0);
                    if secs * self.in_body(d) <= worth {
                        coming.push((secs, k, n as f32, -1, -1));
                    }
                }
            }
            coming.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.3.cmp(&b.3)));
            let theirs = |n: usize| sides.borrow_mut().entry(n).or_insert_with(|| std::rc::Rc::new(theirs_now(n))).clone();
            let fight = |us: &[(i32, f32)], at: f32| -> Option<f32> {
                let us = super::econ::merge_kinds(us);
                with_latecomers(&late_secs, at, &|n| {
                    let them = theirs(n);
                    let (o, t) = (self.force_of(&us, &them), self.force_of(&them, &us));
                    (o.strength() > t.strength()).then(|| t.hp / o.dps.max(f32::EPSILON))
                })
            };
            let by: Vec<(f32, i32, f32)> = coming.iter().map(|c| (c.0, c.1, c.2)).collect();
            let rate = |k: i32| self.def(k).map_or(0.0, |d| self.in_body(d));
            drop(t_near);
            let t_price = super::econ::TimeOnDrop::new(self, "fights.price");
            let goes = who_goes_in(&by, worth, &rate, &fight);
            drop(t_price);
            let Some((reached, secs, price)) = goes else { continue };
            let wave = &coming[..reached];
            fought.extend(pack.iter().filter(|o| o.2.mobile).map(|o| o.0));
            let mut moved = 0;
            for &(_, _, _, u, x) in wave.iter().filter(|c| c.3 >= 0) {
                told.insert(u);
                // one on a foe of this fight already stays on it
                if self.army.hunt.get(&u).is_some_and(|h| pack.iter().any(|o| o.0 == *h)) {
                    continue;
                }
                moved += 1;
                sent.push((u, x));
                saw.push((x, secs));
            }
            if moved > 0 {
                g.log(&format!(
                    "[ANV-FIGHT] f={f} at ({:.0},{:.0}) foes={} worth={worth:.0} price={price:.0} secs={secs:.0} near={} in={reached} called={moved}",
                    e.1.x, e.1.z, pack.len(), coming.len()
                ));
            }
        }
        self.army.fought = fought;
        for (u, e) in sent {
            if let Some(was) = self.army.hunt.insert(u, e).filter(|w| *w != e) {
                self.army.hunt_saw.remove(&was);
            }
            self.army.joined.remove(&u);
        }
        for (e, secs) in saw {
            let fight = self.army.fought.iter().chain(seen_now).copied().collect();
            self.army.hunt_saw.insert(e, (f, fight, secs));
        }
    }

    /// Whether the hunters `us` beat raider `e` with every foe of `foes` that is in its fight now (`in_pack`), each a whole
    /// one as a hunt is priced: what lets a hunt stand through a newcomer (`hunt_stands`), and stay on its raider when
    /// weighed again (`stays_on`)
    fn beats_there<'a>(&self, us: &[i32], e: i32, foes: impl Iterator<Item = &'a i32>) -> bool {
        let Some(x) = self.world.enemies.get(&e) else { return false };
        let defs: Vec<&Def> = us.iter().filter_map(|u| self.def(self.world.own.get(u)?.def)).collect();
        let ours = defs.iter().map(|d| d.range_ground).sum::<f32>() / f32::max(defs.len() as f32, 1.0);
        let them: Vec<(i32, f32)> = (foes.collect::<BTreeSet<_>>().into_iter().filter(|&&n| n != e).filter_map(|n| self.world.enemies.get(n)))
            .filter_map(|n| Some((n, self.def(n.def).filter(|d| d.is_armed())?)))
            .filter(|(n, d)| in_pack(n.pos.d2(&x.pos), self.world.reach(n.id, d) + ours, 0.0) > 0.0)
            .map(|(n, _)| (n.def, 1.0))
            .chain([(x.def, 1.0)])
            .collect();
        let us: Vec<(i32, f32)> = defs.iter().map(|d| (d.id, 1.0)).collect();
        self.force_of(&us, &them).strength() > self.force_of(&them, &us).strength()
    }

    /// What our fighters have done in this game: (the worth they destroyed, the worth of them that was in the field times
    /// its seconds there, the dead ones' too). Asked once a goal search, bounded by the units we have.
    pub(super) fn fought_record(&self, now: i32) -> (f32, f32) {
        let ev = self.defs.e_per_m;
        let alive: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).filter(|d| fights(d)).map(|d| d.value(ev) * (now - o.born).max(0) as f32 / FPS))
            .sum();
        (self.army.fought_took, alive + self.army.fought_dead)
    }

    /// The units that hold our front (id, kind): the body the front was weighed with. Told to our allies with what the front
    /// is worth (`tell_calls`), so a goal of theirs that takes from it is charged as one of ours is
    pub(super) fn front_body(&self) -> Vec<(i32, i32)> {
        let a = &self.army;
        let there = a.members.iter().filter(|u| !a.away(u) && !a.post_rid.contains_key(u));
        there.filter_map(|u| self.world.own.get(u)).map(|o| (o.id, o.def)).collect()
    }

    /// What the front the body holds (`Army::front`) loses while `gone` of the `body`'s units are away for `secs`: the one
    /// price of taking a fighter off the line, paid by posts, hunts and escorts alike. Nothing where no front is held.
    /// Charged for the time away only: charged whole, one Pawn of three read `held=2824` against `save=2003 loss=31`, and
    /// Grunts #7706 and #7869 were skipped 53 times while they took two extractors (v1a47 f=4897-8797)
    pub(crate) fn front_less(&self, body: &[(i32, f32)], gone: &[i32], mix: &[(i32, f32)], met: &[(i32, f32)], secs: f32) -> f32 {
        self.front_without(self.army.front.get(), body, gone, mix, met, secs)
    }

    /// `front_less` for any front told: ours, or that of an ally whose fighters the side's goal would lend (`Brain::raid_party`)
    fn front_without(&self, front: (f32, f32, f32, f32), body: &[(i32, f32)], gone: &[i32], mix: &[(i32, f32)], met: &[(i32, f32)], secs: f32) -> f32 {
        if front.1 <= 0.0 || gone.is_empty() {
            return 0.0;
        }
        let left = without_kinds(body, gone);
        let tied = tied_part(mix, met, |k| self.def(k).map_or(0.0, |d| d.value(self.defs.e_per_m)));
        let with = self.force_of(body, mix);
        // at the part of what fronts are told to lose that raids do take (`Raids::front_share`)
        let part = self.raids.front_share(self.now, front_goes(front, with) * secs / self.h.max(1.0 / FPS));
        front_lost(front, with, self.force_of(&left, mix), tied, secs, self.h) * part
    }

    /// What a kind of ours has done in this game against what they field now, over what our fighters did together, by all of our
    /// side's players (`team::trades`, `trade_rel`): the lab's price for the kind is weighed by it (`fighters_gain`), and a new
    /// lab's units too. By pairing: a Pawn's kills of Grunts say nothing of it against a Sumo (v1a34). Each player's own pairings,
    /// set against a forecast of each, held a few units a cell and read 0.92-1.0 for nearly every kind with hundreds of them
    /// dead: `corthud ... did=0.94`, 353 lost for 0.52 killed a metal (v1a260). At 20-35 minutes of v1a254-260 the price ranked our
    /// kinds as they traded in the ten minutes after at 0.41, the price times this record at 0.56 (`what_foretells.py`). Tier 1
    /// was 41-64 % of the fighters made at 25:00-30:00 (owner: "tbh you build kinda too many t1 and not enough t2 units")
    /// - over the kinds its guns can hit: an anti-air bot is there for their aircraft, and set against all that walks it would read
    /// as next to nothing and no more be made. What it lost to the rest was spent on that all the same (`stray`): left out,
    /// Crossbows read 10.21 with nothing lost to an aircraft, and anti-air took 35 % of the fighters' metal at 15:00-20:00 where
    /// it had 5 % (sim es_tr_1)
    pub fn did_rel(&self, d: &Def) -> f32 {
        // a bomber's record is its runs', already in what the next run costs (`BombBook`): weighed here too it would count
        // every loss twice
        if self.is_bomber(d) {
            return 1.0;
        }
        let ev = self.defs.e_per_m;
        let hits = |t: i32| self.def(t).is_none_or(|t| self.defs.dps(d, t) > 0.0);
        let (own, all) = super::team::trades(self.ally, d.id);
        let (own, rest): (Vec<_>, Vec<_>) = own.into_iter().partition(|x| hits(x.0));
        let stray = rest.iter().map(|x| x.2).sum::<f32>();
        // their fighters, and their armed buildings we know, which it meets too: Pawns were made at 30:00 with 19 of them dead
        // to Light Laser Towers since 20:00 and nothing weighed for it (sim gate 2026-12-15)
        let towers = self.world.enemies.values().filter(|e| self.def(e.def).is_some_and(|t| !t.mobile && t.is_armed())).map(|e| (e.def, 1.0));
        let mix = self.enemy_mix().into_iter().chain(towers).filter(|x| hits(x.0));
        let field: Vec<(i32, f32)> = mix.filter_map(|(t, k)| Some((t, k * self.def(t)?.value(ev)))).collect();
        // what stands of the kind, ours and our allies'
        let up = self.force_ctx().us.iter().find(|x| x.0 == d.id).map_or(0.0, |x| x.1) * d.value(ev);
        trade_rel(&own, stray, up, all, d.value(ev), &field)
    }

    /// How many of itself a raider of this kind counts as against a post: the raiders of the kind posts were sent
    /// against over those of them killed, one kill counted before any is known (the first reads 1; each that gets away
    /// raises it). A kind that beats the posts sent is answered with more, never with less: the post must win against
    /// what the kind has shown it takes (owner, 2026-12-09: "so you are going to allow yourself be infinitely bullied
    /// by a better micromanaged unit ... and be even more passive?").
    pub fn post_need(&self, kind: i32) -> f32 {
        match self.post_book.borrow().get(&kind) {
            Some((sent, killed)) if !sent.is_empty() => (sent.len() as f32 + 1.0) / (killed + 1.0),
            _ => 1.0,
        }
    }

    /// What one more unit of fighter `d` is worth to our army against the enemy's answer of its own value in metal
    /// (`force_value` with n=1), kept for the frame by def in `fighter_vals`.
    pub fn fighter_value(&self, d: &Def) -> f32 {
        // the same all frame (the force context is taken once a frame): each lab's constructor value picked its best fighter
        // over every option again (rs266 38:00 replayed: `cv.head=3849/25156` ms/calls a game minute)
        if let Some(v) = self.kept(&self.fighter_vals, &d.id) {
                return v;
        }
        let v = self.force_value(d, 1.0, d.value(self.defs.e_per_m));
        self.fighter_vals.put(d.id, v);
        v
    }

    /// What `n` more of `d` are worth when the enemy meanwhile puts `their_metal` more into its army: the share of the
    /// stakes they move to our side. Each unit after the first adds less (the square law), and the enemy answers as a
    /// player does - with what it sees: the metal goes into whichever fighter its known labs make does most against our
    /// army with the new units in it (a bomber is met by anti-air, not by the mix that cannot shoot it).
    pub fn force_value(&self, d: &Def, n: f32, their_metal: f32) -> f32 {
        self.force_value_t(d, n, their_metal).0
    }

    /// `force_value`, and how long the fight it weighs lasts: until the weaker side is gone, our army with the `n` added
    /// living `hp / their dps`, theirs `hp / our dps` (the square law's fight ends with the first side down)
    pub fn force_value_t(&self, d: &Def, n: f32, their_metal: f32) -> (f32, f32) {
        // a bomber never fights in the army's line, it flies runs: it is worth the runs it makes possible, and nothing once
        // none pays (v1a96: priced as a fighter while 7 of the 8 sent died)
        if self.is_bomber(d) {
            return (self.bomb_value(d, n), 0.0);
        }
        let c = self.force_ctx();
        let w_old = c.us.iter().find(|p| p.0 == d.id).map_or(0.0, |p| p.1);
        let adds = self.dps_vs(d, &c.them);
        // a unit that hurts nothing they field, nor any fighter their metal could answer with, adds no force: they need
        // not shoot it, so its health shields nothing of ours. Counted by the square law, its health alone read as
        // force: a Fighter `dps=0 fight=2425` against Cortex ground with no air, and Fighters and Construction
        // Aircraft put up an Air Plant whose Banshees broke the composition gate (sim stall10 f=10561 `split=armap
        // 2xarmca +armfig`, 10:00 army T1 air 17%; the 3 same-map 1v1 winners 0%)
        if !c.them.is_empty()
            && adds <= 0.0
            && c.answer.iter().all(|&(i, _)| self.def(i).is_none_or(|r| self.dps_vs(d, &[(r.id, 1.0)]) <= 0.0))
        {
            return (self.raid_value_in(&c, d, n), 0.0);
        }
        let with = Force {
            dps: c.ours.dps + n * adds,
            hp: c.ours.hp + n * d.health,
        };
        // what they already have hits the army with the new units in it: area damage takes more of a bigger clump
        // (rs078: Pawns ranked first at every lab pick, armpw=4.5-9.8 against armwar=2.5-7.9, while Levelers killed
        // 59 of them; the enemy's dps was taken against the army before the Pawn was added). The clump is our whole
        // army, every kind in it (`dps_vs_now`): the new units' kind is hit at the count with them in it, `n_us + n`.
        // The others' terms stay at `n_us` from the frame's sums: a blast's count is capped by the units its area
        // holds (`splash`), which an army past a few dozen fills either way
        // `dps_vs(a, &us)` from the sums taken once a frame: the kind added is the only term that changes (rs264 decide
        // 12:00: rebuilt over the whole mix for every attacker at every spot, 7 us a call, 545k calls a game minute)
        let n_us = c.us.iter().map(|p| p.1).sum::<f32>();
        // the kind's own part of an attacker's sums at `w` of it (`MixSum::add`, as `force_ctx` summed it); its health
        // counts only to an attacker that can hurt it (`dps_vs_now`)
        let term = |a: &Def, w: f32| {
            let mut t = MixSum::default();
            if w > 0.0 {
                let all = (n_us - w_old + w).max(1.0);
                t.add(w * d.health, self.defs.dps_n(a, d, all), self.in_reach(a, d));
            }
            t
        };
        let with_new = |a: &Def, m: MixSum| m.swap(term(a, w_old), term(a, w_old + n));
        let plus = |a: &Def, m: MixSum| with_new(a, m).rate();
        let on = |set: &[(i32, f32, MixSum, f32)]| {
            let mut f = Force::default();
            for &(u, w, m, on_base) in set {
                if let Some(a) = self.def(u) {
                    let on_us = plus(a, m);
                    f.dps += w * if on_us > 0.0 { on_us } else { on_base };
                    f.hp += w * a.health;
                }
            }
            f
        };
        let (fs, fe) = (on(&c.seen), on(&c.scaled));
        let (en_with, en_set) = if fe.strength() > fs.strength() {
            (fe, &c.scaled)
        } else {
            (fs, &c.seen)
        };
        // how long the kind lives in the fight under the fire that can reach it: each of theirs spreads its fire over the
        // health of ours it can hurt (`plus`), so the kind's stack goes down at the sum, over their kinds, of their dps on
        // it over that health. Summed into one army, an anti-air bot's fire fell on the whole army's health, which its
        // ground soaked up, and the kind it alone hits read as living the whole fight: one Cortex anti-air bot (coraak, born
        // 16:09) killed about 70 of our aircraft 16:00-30:00 and never died, `armkam=0.699 ... did=0.26` at 25:03 with
        // Banshees made at 5-8 a minute (sim shot37 f=45107; 15,000 metal of air lost to the two of them). What the new
        // units add is counted for the share of the fight they live (`lives`, below)
        let fire: f32 = en_set
            .iter()
            .filter_map(|&(u, ka, m, _)| self.def(u).map(|a| (a, ka, m)))
            .map(|(a, ka, m)| {
                // each of the `ka` goes through the whole mix in its `time`, the kind's stack with it: the stack goes
                // down at `ka` over that time a second (whole shots, `MixSum`)
                let hit = self.defs.dps_n(a, d, (n_us + n).max(1.0)) * self.in_reach(a, d);
                let mm = with_new(a, m);
                if hit > 0.0 && mm.time > 0.0 { ka / mm.time } else { 0.0 }
            })
            .sum();
        // their metal goes into whichever of their fighters (`their_fighters`) does most against our army
        // - with the health `d` can hurt of what they put it in (`useful`, below)
        let answer = |en: Force, dps: &dyn Fn(&Def, MixSum) -> f32| {
            if their_metal <= 0.0 {
                return (en, 0.0);
            }
            let ev = self.defs.e_per_m;
            c.answer
                .iter()
                .filter_map(|&(i, m)| self.def(i).map(|r| (r, m)))
                .map(|(r, m)| {
                    let k = their_metal / r.value(ev).max(f32::EPSILON);
                    let f = Force { dps: en.dps + k * dps(r, m), hp: en.hp + k * r.health };
                    (f, if self.defs.dps(d, r) > 0.0 { k * r.health } else { 0.0 })
                })
                .max_by(|a, b| a.0.strength().total_cmp(&b.0.strength()))
                .unwrap_or((en, 0.0))
        };
        let (met, hurt_new) = answer(en_with, &|r, m| plus(r, m));
        // the enemy spends the metal either way: against our army with the new units, or against it without them
        let base = answer(c.en, &|_, m: MixSum| m.rate()).0;
        let lasts = (with.hp / met.dps.max(f32::EPSILON)).min(met.hp / with.dps.max(f32::EPSILON));
        // the share of the fight the new units live (`fire`, above): their fire and their health count for that share only
        let lives = if fire > 0.0 && lasts > 0.0 { (1.0 / fire / lasts).min(1.0) } else { 1.0 };
        // - and only while something it can hurt is left (`useful_share`): `adds` is its fire on the targets it can hit,
        // and the square law spent it on the health of all of theirs. The Noctua hits aircraft alone, yet counted 117 a
        // second against Pawns and Blitzes (`armpw:0.47 armkam:0.23 armflash:0.17`, v1a111 f=5701 `fight=2833`), and
        // before anything was seen 4,116 against the best bot's 3,304: all four teams opened with an Aircraft Plant
        // and lost 59 of 59 Noctuas in 18:15. 2 of 108 1v1 winners and none of 12 4v4 winners opened with one
        // (runs/replays.db). Past that it is harmless, they need not shoot it: its health counts for that share too
        let hurt = hurt_new
            + en_set
                .iter()
                .filter_map(|&(u, w, _, _)| self.def(u).filter(|a| self.defs.dps(d, a) > 0.0).map(|a| w * a.health))
                .sum::<f32>();
        let lives = lives * useful_share([w_old, n], adds, c.ours.dps, with.hp, met, hurt, lasts);
        let with = Force { dps: c.ours.dps + n * adds * lives, hp: c.ours.hp + n * d.health * lives };
        // what is fought over is two economies, each at its owner's home with its commander in the fight: our half is
        // ours by the share our army and our commander have against theirs, their half by the share our army has against
        // theirs and their commander. The spots count our commander so already (`spot_hold_now`). With the armies alone,
        // the first Pawns decided both economies' whole income over the horizon against an army of 157 metal, which
        // either commander beats by itself: two Pawns read 2,488 of it against 1,553 for a Construction Bot with 62 jobs
        // open, and the Bot Lab made fighters at 17 picks running, 4:31-7:08, three constructors alive (sim vy7 f=4710,
        // `armpw=23.850 armck=10.284`; the three same-map winners made a constructor every 30-60 s to 8:00, 9 builders
        // and 15-19 extractors there against our 3-13 and 5-20). As the armies outgrow the commanders the two halves
        // come to the armies' share
        // - and their half is held by their armed buildings too: what we take there we take under their towers. Weighed
        // by their army alone, Pawns read `armpw=8.435(n=30 dps=10 hp=370)` over `armbull=4.449` at 26:59 with their
        // T2 plant up for 12 minutes, and after it the plants made 53 Hammers, 46 Blitzes, 29 Stouts and 16 Pawns
        // against 15 Bulldogs and 14 Marauders (sim gh3 f=48586); in the gate game Doomsdays, Toasters, Light Laser
        // Towers and Punishers killed 192 of ours after 20:00, 136 Rovers lost in all (sim gate, 2026-12-15; owner,
        // 2026-12-15: "of course youd send t1 vs t2"). The towers fire on our mix with the new units in it, as their
        // army does (`plus`: the area of a Doomsday's shot takes more of a clump of one kind), and the new units' fire
        // there is spread over their army and their towers by health, closing on a tower that does not give ground
        // (`dps_vs`)
        let tw = |with_new: bool| {
            let mut f = Force::default();
            for &(u, w, m) in &c.towers {
                if let Some(a) = self.def(u) {
                    let on = if with_new { plus(a, m) } else { m.rate() };
                    f.dps += w * on;
                    f.hp += w * a.health;
                }
            }
            f
        };
        let (tw_with, tw_base) = (tw(true), tw(false));
        let hp_of = |set: &[(i32, f32)]| set.iter().filter_map(|&(u, w)| self.def(u).map(|a| w * a.health)).sum::<f32>();
        let tw_set: Vec<(i32, f32)> = c.towers.iter().map(|&(u, w, _)| (u, w)).collect();
        let (hp_them, hp_tw) = (hp_of(&c.them), hp_of(&tw_set));
        let adds_far = if hp_tw > 0.0 {
            (adds * hp_them + self.dps_vs(d, &tw_set) * hp_tw) / (hp_them + hp_tw)
        } else {
            adds
        };
        let far_with = Force { dps: c.ours.dps + n * adds_far * lives, hp: with.hp };
        let add = |a: Force, b: Force| Force { dps: a.dps + b.dps, hp: a.hp + b.hp };
        let held = |us: Force, far: Force, them: Force, towers: Force| {
            (share(add(us, c.com.0).strength(), them.strength())
                + share(far.strength(), add(add(them, c.com.1), towers).strength()))
                / 2.0
        };
        (
            super::start::map_share(self, d, false) * stakes_of(self) * (held(with, far_with, met, tw_with) - held(c.ours, c.ours, base, tw_base))
                + self.raid_value_in(&c, d, n)
                // (the raid and the siege take the same buildings: the one worth more, never both)
                + self.our_raid_in(&c, d, n).max(self.siege_in(&c, d, n)),
            lasts,
        )
    }

    /// What `n` more of `d` take of their side on a raid of our own (`our_raid_in`), for the lab's log line
    pub(crate) fn our_raid_value(&self, d: &Def, n: f32) -> f32 {
        self.our_raid_in(&self.force_ctx(), d, n)
    }

    /// What `n` more of `d` take of their buildings, raiding as theirs raid ours (`raid_takes`), beyond what the ones of
    /// the kind we have take: the worth a raider has that neither the fight of the armies nor the raid on our side counts.
    /// Without it a Rover was only its share of those two, `armfav=4.333(... fight=56 raid=113)` against a Blitz's 13.0
    /// at 2:38, and the lab made a Shellshocker, Blitzes and a Stout with one Rover by 3:24 (sim jo2), while both sides of
    /// the same-map 1v1 2026-11-23_20-29-12-133 had 20 Rovers by 3:24 and put their first Radar Tower up behind them at
    /// 2:34 and 2:55 (runs/replays.db `built`); the 2026-10-26 and 2026-11-22 winners had 2-19 by their radar at 2:34-3:50
    fn our_raid_in(&self, c: &ForceCtx, d: &Def, n: f32) -> f32 {
        if n <= 0.0 || d.speed <= 0.0 || !d.is_armed() || d.flies {
            return 0.0;
        }
        let w = c.us.iter().find(|p| p.0 == d.id).map_or(0.0, |p| p.1);
        let take = |k: f32| {
            if k <= 0.0 {
                return 0.0;
            }
            let key = (d.id, k.to_bits());
            if let Some(v) = c.took.borrow().get(&key) {
                return *v;
            }
            let v = self.our_raid_takes(c, d, k);
            c.took.borrow_mut().insert(key, v);
            v
        };
        // weighed by what our parties took of what they were sent for (`raid_book`), one unit of the kind at the forecast
        // as what is known before any party ended, as the record weighs a kind's fights (`trade_rel`). Forecast alone,
        // 17 Blitzes read `prey=64591` at 27:47 against `fight=11118`, and the Vehicle Plant made 27-42 Blitzes a minute
        // 20:00-36:00 while the parties had taken 1,506 of the 7,937 they were sent for and Blitzes destroyed 3,651 for
        // 18,150 lost, to Intimidators, Goliaths, Light Laser Towers and Catapults (sim yq2 f=50010, `[ANV-RAIDB]`)
        let c = d.value(self.defs.e_per_m);
        let b = self.army.raid_book;
        // - and set against the raid worth the labs bought, not only the parties sent: a kind bought for its raids and
        // never sent on one takes nothing, and the parties' book can't see it. Weighed by the parties alone, Hammers read
        // `armham=27.999 ... fight=210 prey=4187` at 15:56 with 7 parties sent all game, worth 2,039 weighed and 172
        // taken (sim yx4 f=28680, `[ANV-RAIDB]`). The book is the whole side's, the raid worth bought our own team's: what
        // we bought past what our own parties were sent for is added to it
        let sent = b[0] + (self.army.prey_bought - self.army.raid_sent_worth).max(0.0);
        (take(w + n) - take(w)).max(0.0) * (b[1] + c) / (sent + c).max(f32::EPSILON)
    }

    /// What `n` more of `d` bring toward the largest target we can't take yet (`Army::siege`): the attack orders its units
    /// from the labs. Weighed against their field army alone, each lab answered what they fielded, and what the attack was
    /// short of was known to nobody: v1a210 had 439,605 metal of army against 82,638 and never took a base, its looks at
    /// the largest one each reading `held=` over `worth=`. Aircraft are left out: no party takes them along (`raid_party`)
    fn siege_in(&self, c: &ForceCtx, d: &Def, n: f32) -> f32 {
        let Some(s) = self.army.siege.as_ref().filter(|_| n > 0.0 && d.speed > 0.0 && d.is_armed() && !d.flies) else { return 0.0 };
        // (kept with the raid's own takes, under the kind's number turned: no kind is below nothing)
        let key = (-1 - d.id, n.to_bits());
        if let Some(v) = c.took.borrow().get(&key) {
            return *v;
        }
        let mut with = s.us.clone();
        with.push((d.id, n));
        let with = super::econ::merge_kinds(&with);
        let on = |us: &[(i32, f32)]| (self.force_of(us, &s.them).strength(), self.force_of(&s.them, us).strength());
        let gets = super::start::gets_at(self, d.path_type, self.home, s.at, d.range_ground);
        let ((a0, b0), (a1, b1)) = (on(&s.us), on(&with));
        let v = if gets { siege_worth(s.worth, (a0, a1), (b0, b1)) } else { 0.0 };
        c.took.borrow_mut().insert(key, v);
        v
    }

    /// `siege_in` for the lab's log line
    pub(crate) fn siege_value(&self, d: &Def, n: f32) -> f32 {
        self.siege_in(&self.force_ctx(), d, n)
    }

    /// The raid worth one more of `d` is bought for, by the forecast alone: what the lab's choice of it is booked at
    /// (`prey_bought`)
    pub(crate) fn our_raid_one(&self, d: &Def) -> f32 {
        let c = self.force_ctx();
        if d.speed <= 0.0 || !d.is_armed() || d.flies {
            return 0.0;
        }
        let w = c.us.iter().find(|p| p.0 == d.id).map_or(0.0, |p| p.1);
        (self.our_raid_takes(&c, d, w + 1.0) - if w > 0.0 { self.our_raid_takes(&c, d, w) } else { 0.0 }).max(0.0)
    }

    /// Their side as our raid finds it (`Prey`). The buildings of theirs we know at their cost and what they make over the
    /// horizon; and their extractors forecast to stand and not seen yet (`unseen_mexes`, the forecast the raiding party
    /// walks by), at their extractor's cost and what it makes until their constructor has walked there again from the
    /// nearest of their homes and built it. Guessed before as "as many as we hold", the raid was worth nothing the moment
    /// they took ours: v1a88 read `prey=0` for every kind from 0:54 to 7:00 while 4 to 16 of theirs stood. The commander of
    /// each of their players not in sight stands at that player's home
    fn prey(&self) -> Prey {
        let ev = self.defs.e_per_m;
        let spot_of = |p: Vec3| {
            self.spots.iter().map(|s| (s.pos.d2(&p), s.metal)).min_by(|x, y| x.0.total_cmp(&y.0)).map_or(0.0, |x| x.1)
        };
        let (mut at, mut guards) = (Vec::new(), Vec::new());
        for e in self.world.enemies.values() {
            let Some(b) = self.def(e.def) else { continue };
            if b.mobile {
                if b.commander {
                    guards.push((e.pos, e.def));
                }
                continue;
            }
            if b.is_armed() {
                guards.push((e.pos, e.def));
                continue;
            }
            let makes = b.make_m + spot_of(e.pos) * b.extracts + ((b.make_e - b.upkeep_e) / ev.max(f32::EPSILON)).max(0.0);
            at.push((e.pos, e.def, b.value(ev), b.value(ev) + makes * self.h));
        }
        let mut homes = self.their_homes();
        // (a commander seen is its own player's: of the homes left, the one nearest it)
        let coms: Vec<Vec3> = guards.iter().filter(|g| self.def(g.1).is_some_and(|d| d.commander)).map(|g| g.0).collect();
        let mut unseen_at = homes.clone();
        for p in &coms {
            if let Some(k) = (0..unseen_at.len()).min_by(|&a, &b| unseen_at[a].d2(p).total_cmp(&unseen_at[b].d2(p))) {
                unseen_at.remove(k);
            }
        }
        guards.extend(unseen_at.into_iter().map(|h| (h, self.their_com)));
        let mex = self.def(self.their_com).and_then(|c| {
            c.options.iter().filter_map(|&o| self.def(o)).filter(|d| d.is_mex()).min_by(|a, b| a.cost_m.total_cmp(&b.cost_m))
        });
        let con = self.their_rebuilder();
        if let (Some(mex), Some(con)) = (mex, con) {
            let cost = mex.value(ev);
            for (_, p, rate) in self.unseen_mexes() {
                homes.sort_by(|a, b| a.d2(&p).total_cmp(&b.d2(&p)));
                let t_c = self.walk_own(con, homes[0], p, con.build_distance) + mex.build_time / con.build_speed.max(f32::EPSILON);
                if t_c.is_finite() {
                    at.push((p, mex.id, cost, cost + rate * t_c));
                }
            }
        }
        Prey { at, guards, open: Default::default() }
    }

    /// What `k` of `d` take on one raid through their side over the horizon: from our base to the nearest of theirs it
    /// can hurt, then the next, as `raid_takes` reads theirs on ours. Where their towers or their commander there beat
    /// it, it goes round what can't catch it and ends at what can. Their army, once the first hit shows the raid, walks
    /// from their base: a raid it beats and can catch ends where it comes before the raid is done; one it can't catch
    /// leaves in time and goes on
    fn our_raid_takes(&self, c: &ForceCtx, d: &Def, k: f32) -> f32 {
        let prey = {
            let mut p = c.prey.borrow_mut();
            p.get_or_insert_with(|| std::rc::Rc::new(self.prey())).clone()
        };
        let whole = [(d.id, k)];
        // (a leg's length once for all the kinds of one move type, each timed by its own reach and speed: asked for each
        // kind, 165,221 walks of v1a80 replayed to 31:11, 41,834 in its worst minute)
        let leg = |who: &Def, from: Vec3, to: Vec3| {
            let straight = from.d2(&to);
            if straight <= who.range_ground {
                return 0.0;
            }
            let path = if who.flies { -1 } else { who.path_type };
            let len = *c
                .legs
                .borrow_mut()
                .entry((path, [from.x.to_bits(), from.z.to_bits(), to.x.to_bits(), to.z.to_bits()]))
                .or_insert_with(|| self.walk_len(who, from, to));
            crate::brain::est::walk::secs_over(len, straight, who.range_ground, who.speed)
        };
        // what can catch it: the kinds of theirs seen, and the first fighter we forecast them to make. Read from the mix
        // their budget could buy, a Shadow bomber they never had ended every Rover raid at 0:20 (sim pdbg)
        let chaser = c
            .seen
            .iter()
            .map(|s| s.0)
            .chain(self.their_first_def().map(|f| f.id))
            .filter_map(|i| self.def(i))
            .filter(|x| x.speed >= d.speed && self.defs.dps(x, d) > 0.0)
            .max_by(|a, b| a.speed.total_cmp(&b.speed).then(b.id.cmp(&a.id)));
        let beaten = self.force_of(&c.them, &whole).strength() > self.force_of(&whole, &c.them).strength();
        let chaser = chaser.filter(|_| beaten);
        let open = prey.there(d.path_type, d.range_ground, |p| super::start::gets_at(self, d.path_type, self.home, p, d.range_ground));
        let mut left: Vec<(Vec3, f32, f32, f32, &Def)> = open
            .iter()
            // Only what its guns get to from our start: a walk's length ends at the nearest ground it can stand on, so v1a210's
            // yard in the closed lake of Angel Crossing priced a Dreadnought at `raid=3622 prey=511` and made three and an Epoch,
            // 29,900 metal, with 0, 2, 18 and 25 ground units of theirs ever in reach (owner, 2026-12-29: "you bulit 4 flagships
            // and attacked noone?")
            // (a Solar closes under the fire and takes near twice as long: `Def::kill_secs`)
            .filter_map(|&(p, b, cost, v)| self.def(b).map(|bd| (p, bd.kill_secs(bd.health, k * self.defs.dps(d, bd)), cost, v, bd)))
            .filter(|x| x.1.is_finite())
            .collect();
        let (mut at, mut t, mut taken, mut shown) = (self.home, 0.0f32, 0.0f32, None::<f32>);
        let mut far: Vec<Vec3> = Vec::new();
        while let Some(i) = (0..left.len()).min_by(|&a, &b| at.d2(&left[a].0).total_cmp(&at.d2(&left[b].0)).then(a.cmp(&b))) {
            let (p, kill, cost, v, bd) = left.swap_remove(i);
            // One whose line alone ends past the horizon ends the raid, if there is a way to it, and where there is none it
            // goes on to the next: walked to only once a next one is found that it could still take
            if bd.shut.is_none() && t + self.line_own(d, at, p, d.range_ground) + kill > self.h {
                far.push(p);
                continue;
            }
            if far.drain(..).any(|q| leg(d, at, q).is_finite()) {
                break;
            }
            let walk = leg(d, at, p);
            if !walk.is_finite() {
                continue;
            }
            // the horizon ends the raid here: a Solar it is still firing on is dark (`stop_takes`), anything else unhurt
            let late = t + walk + kill > self.h;
            if late && bd.shut.is_none() {
                break;
            }
            let there: Vec<(i32, f32)> = prey
                .guards
                .iter()
                .filter_map(|g| self.def(g.1).map(|gd| (g.0, gd)))
                .filter(|(gp, gd)| gp.d2(&p) <= gd.range_ground + gd.speed * kill)
                .map(|(_, gd)| (gd.id, 1.0))
                .collect();
            if !there.is_empty() && self.force_of(&there, &whole).strength() >= self.force_of(&whole, &there).strength() {
                if late || there.iter().filter_map(|x| self.def(x.0)).any(|g| g.speed >= d.speed) {
                    break;
                }
                continue;
            }
            let takes = |end: f32| stop_takes(bd, (cost, v), (t + walk, kill, end), self.h, self.defs.e_per_m);
            let start = *shown.get_or_insert(t + walk);
            if let Some(ch) = chaser {
                let done = t + walk + kill;
                // (walked only where the line there would let it come in time)
                if done > start + self.line_own(ch, self.enemy_home, p, ch.range_ground) {
                    let caught = start + leg(ch, self.enemy_home, p);
                    if done > caught {
                        // it leaves or dies when they come: what it fired on till then, if a Solar, is dark
                        taken += takes(caught);
                        break;
                    }
                }
            }
            taken += takes(f32::INFINITY);
            if late {
                break;
            }
            t += walk + kill;
            at = p;
        }
        taken
    }

    /// The commanders as each side's fight at home has them: ours (while it lives) by its fire on their mix, theirs by its
    /// fire on ours. Both stand: a side without its commander has lost the game
    fn home_guard(&self) -> (Force, Force) {
        let of = |def: i32, foes: &[(i32, f32)]| {
            self.def(def).map_or(Force::default(), |d| Force { dps: self.dps_vs(d, foes), hp: d.health })
        };
        (of(self.our_com, &self.enemy_mix()), of(self.their_com, &self.our_mix()))
    }

    /// What `force_value` and `raid_value` read that does not depend on the unit valued: both armies' mixes, our force
    /// met and theirs against it, their fighters, and the raid on our side with what our buildings stand to lose - taken
    /// once a frame, as `enemy_ctx`. Rebuilt for every unit at every metal spot of every lab the idle commander weighs,
    /// 950k calls a game minute at 12 us each froze the game (rs264 decide 12:00: `force_value=11507` ms of `lab=13086`
    /// a game minute; owner, 2026-12-02: "it was freezing down to 1 fps since the beginning")
    /// Kept for the slow pass (`memo_period`), and dropped by the events that change either side (`force_cache` set to none
    /// as a unit comes or goes): made anew each frame, the raid's tours in it were walked again for each kind and count,
    /// 1.55 million walks of v1a80 replayed to 31:11
    pub fn force_ctx(&self) -> std::rc::Rc<ForceCtx> {
        if let Some((t, c)) = self.force_cache.borrow().as_ref() {
            if *t == self.memo_period() {
                return c.clone();
            }
        }
        let them = self.enemy_mix();
        // theirs are the armies of every enemy team we have seen, so ours are the whole side's: weighed against one team's
        // alone, a 4v4 team read 12,212 of force against its own 96-1,173 (sim lab5 T0 to 20:00) and priced every fighter
        // and lab as in a war it had lost
        let allies = self.ally_mix();
        let us = side_mix(self.our_mix(), self.army.members.is_empty(), &allies);
        let (met, theirs) = (self.our_force_met(), self.force_of(&allies, &them));
        let ours = Force { dps: met.dps + theirs.dps, hp: met.hp + theirs.hp };
        let en = self.enemy_force_vs(&us);
        let fighters = self.their_fighters();
        // each shell among all of ours standing together, whatever their kind (`dps_vs_now`)
        let n_us = us.iter().map(|p| p.1).sum::<f32>().max(1.0);
        let sum = |a: &Def| {
            let mut m = MixSum::default();
            for &(t, w) in &us {
                if let Some(td) = self.def(t) {
                    // spread over what `a` can hurt, kind by kind in whole shots (`MixSum`, `dps_vs_now`)
                    m.add(w * td.health, self.defs.dps_n(a, td, n_us), self.in_reach(a, td));
                }
            }
            m
        };
        let e = self.enemy_ctx();
        let with_sums = |set: &[(i32, f32)]| -> Vec<(i32, f32, MixSum, f32)> {
            set.iter()
                .map(|&(u, w)| match self.def(u) {
                    Some(a) => (u, w, sum(a), self.dps_vs(a, &e.base)),
                    None => (u, w, MixSum::default(), 0.0),
                })
                .collect()
        };
        let (seen, scaled) = (with_sums(&e.seen), with_sums(&e.scaled));
        let answer = fighters
            .iter()
            .map(|&i| (i, self.def(i).map(|a| sum(a)).unwrap_or_default()))
            .collect();
        // their armed buildings we have seen, by kind: a tower stands where it was seen, so the one look is enough
        let towers: Vec<(i32, f32, MixSum)> = {
            let mut m: BTreeMap<i32, f32> = BTreeMap::new();
            for e in self.world.enemies.values() {
                if self.def(e.def).is_some_and(|d| d.is_armed() && !d.mobile) {
                    *m.entry(e.def).or_default() += 1.0;
                }
            }
            m.into_iter().filter_map(|(u, w)| self.def(u).map(|a| (u, w, sum(a)))).collect()
        };
        let c = std::rc::Rc::new(ForceCtx {
            them,
            us,
            ours,
            en,
            raid: self.raid_ctx(),
            com: self.home_guard(),
            seen,
            scaled,
            answer,
            towers,
            prey: Default::default(),
            took: Default::default(),
            legs: Default::default(),
        });
        *self.force_cache.borrow_mut() = Some((self.memo_period(), c.clone()));
        c
    }

    /// What `n` more of `d` are worth against the raiders seen on our side now: our standing buildings are what they
    /// take, and the units add the share they give the army we have against those raiders (square law). Valued only
    /// against the meeting of the whole armies, a Pawn read 0.009 of its cost while two Incisors took 8 extractors,
    /// 7 solars and 2 Construction Bots in 2:15 (rs052).
    pub fn raid_value(&self, d: &Def, n: f32) -> f32 {
        self.raid_value_in(&self.force_ctx(), d, n)
    }

    /// `raid_value` on a force context already taken: the stake the raid threatens times the gain in our share of
    /// the fight against the raiders (square law) once `n` of `d` join what we have against them; 0 when no raid is
    /// seen or forecast.
    fn raid_value_in(&self, c: &ForceCtx, d: &Def, n: f32) -> f32 {
        let Some(r) = &c.raid else {
            return 0.0;
        };
        let with = Force {
            dps: r.ours.dps + n * self.dps_vs(d, &r.inv),
            hp: r.ours.hp + n * d.health,
        };
        let mut against = r.mine.clone();
        against.push((d.id, n));
        let theirs = self.force_of(&r.inv, &against);
        let near = r.stake
            * (share(with.strength(), theirs.strength())
                - share(r.ours.strength(), theirs.strength()));
        // what the raid takes where our commander is not: there the army meets it alone (`raid_ctx`)
        let there = super::start::map_share(self, d, false);
        if r.far <= 0.0 {
            return there * near;
        }
        let add = Force { dps: n * self.dps_vs(d, &r.whole), hp: n * d.health };
        let mut against = r.army.clone();
        against.push((d.id, n));
        let theirs = self.force_of(&r.whole, &against).strength();
        there * (near + r.far * more_held(&r.alone, &add, theirs))
    }

    /// What the forecast raid takes of ours with the army as it stands, and all it could take: the forecast the labs weigh
    /// fighters by, to be closed with what raids really took (`raid_value_in` counts what one more fighter keeps of it)
    pub(crate) fn raid_expects(&self) -> (f32, f32) {
        self.force_ctx().raid.as_ref().map_or((0.0, 0.0), |r| {
            let near = r.stake * (1.0 - share(r.ours.strength(), self.force_of(&r.inv, &r.mine).strength()));
            let far = r.far * (1.0 - share(r.alone.strength(), self.force_of(&r.whole, &r.army).strength()));
            (near + far, r.owned)
        })
    }

    /// What the forecast raid takes where our commander is not (`RaidCtx::far`), for the lab's log line
    pub(crate) fn raid_far(&self) -> f32 {
        self.force_ctx().raid.as_ref().map_or(0.0, |r| r.far)
    }

    /// Which of our buildings (`worth`: place, kind, value) the raid `whole` takes before it meets what beats it, summed:
    /// it goes from `from` to the nearest of ours it can hurt, then to the next, as their raiders do (`raid_tour`), until
    /// the horizon is over. A building under towers of ours that beat it, or that our commander reaches before it falls and
    /// beats it at, is left standing: a raid faster than all that meets it there goes on to the next of ours, as a Rover
    /// at 168 does from our commander at 37, and one it can't outrun ends there. Every raid ended at the first such
    /// building, the forecast Rover took nothing at 1:24-1:53 (`raid=2 far=0`, sims cal24_1-16) and four Construction
    /// Vehicles came first, while their raiders killed 40% of the 43 extractors done in minute 2 within four minutes. A
    /// building taken later has made its metal till then: its loss is its cost and what it would make in the time left.
    /// Our commander was counted at every building at once: it killed the first Gator at 2:53, went
    /// 730 south to an extractor, and the next Gator took the Radar Tower, two extractors and three units round its old
    /// place 3:49-4:32 while the lab read a fighter at 2-3 times its cost against 13-23 for its fourth constructor (sims
    /// tw56-tw58, no fighter before 3:20; the three same-map winners had 8-14 Rovers by 3:00)
    /// With `opposed` false, what it takes with nothing of ours in its way: the stake our commander and towers keep
    /// from it is the difference (`raid_ctx`).
    /// `legs` keeps the walks' lengths for both tours, as the raid is the same and goes the same way until something stops
    /// it: walked twice over, 106,503 walks of v1a80 replayed to 31:11, 11,984 in its worst minute
    fn raid_takes(
        &self,
        from: Vec3,
        whole: &[(i32, f32)],
        worth: &[(Vec3, &Def, f32)],
        opposed: bool,
        legs: &mut BTreeMap<[u32; 4], f32>,
    ) -> f32 {
        let kinds: Vec<(&Def, f32)> = whole.iter().filter_map(|&(i, k)| self.def(i).map(|d| (d, k))).collect();
        // it moves together, at its slowest, and fires from its longest reach
        let speed = kinds.iter().map(|x| x.0.speed).fold(f32::INFINITY, f32::min).max(f32::EPSILON);
        let reach = kinds.iter().map(|x| x.0.range_ground).fold(0.0, f32::max);
        let guards: Vec<(Vec3, &Def)> = worth.iter().filter(|w| w.1.is_armed()).map(|w| (w.0, w.1)).collect();
        let com = self.world.own.values().find_map(|o| self.def(o.def).filter(|d| d.commander && o.done).map(|d| (o.pos, d)));
        let mut left: Vec<(Vec3, &Def, f32, f32)> = worth
            .iter()
            .map(|&(p, b, v)| {
                let dps = kinds.iter().map(|x| x.1 * self.defs.dps(x.0, b)).sum::<f32>();
                // a finished Solar closes under the fire and lasts near twice as long (`Def::kill_secs`); a frame, worth no
                // more than its cost here, does not
                let up = v > b.value(self.defs.e_per_m);
                (p, b, if up { b.kill_secs(b.health, dps) } else { b.health / dps }, v)
            })
            .filter(|x| x.2.is_finite())
            .collect();
        let (mut at, mut t, mut taken) = (from, 0.0, 0.0);
        while let Some(i) = (0..left.len()).min_by(|&a, &b| at.d2(&left[a].0).total_cmp(&at.d2(&left[b].0)).then(a.cmp(&b))) {
            let (p, b, kill, v) = left.swap_remove(i);
            let cost = b.value(self.defs.e_per_m).min(v);
            let straight = at.d2(&p);
            let timed = |len: f32| crate::brain::est::walk::secs_over(len, straight, reach, speed);
            // (one the line alone gets to past the horizon ends the raid too, and is not walked to)
            if t + timed(straight) + kill > self.h && (b.shut.is_none() || v <= cost) {
                break;
            }
            let walk = if straight <= reach {
                0.0
            } else {
                // (the group's walk at a speed of 1 is its length)
                timed(
                    *legs
                        .entry([at.x.to_bits(), at.z.to_bits(), p.x.to_bits(), p.z.to_bits()])
                        .or_insert_with(|| self.walk_group(kinds.iter().map(|x| x.0), at, p, 0.0, 1.0)),
                )
            };
            // the horizon ends the raid here: a finished Solar of ours under its fire is dark (`stop_takes`)
            let late = t + walk + kill > self.h;
            if late && (b.shut.is_none() || v <= cost) {
                break;
            }
            let mut there: Vec<(i32, f32)> =
                guards.iter().filter(|g| g.0.d2(&p) <= g.1.range_ground).map(|g| (g.1.id, 1.0)).collect();
            there.extend(com.filter(|c| c.0.d2(&p) <= c.1.range_ground + c.1.speed * kill).map(|c| (c.1.id, 1.0)));
            if opposed && !there.is_empty() && self.force_of(&there, whole).strength() >= self.force_of(whole, &there).strength() {
                // what meets it there is the stronger: it goes round what can't catch it, and ends at what can
                if late || there.iter().filter_map(|x| self.def(x.0)).any(|d| d.speed >= speed) {
                    break;
                }
                continue;
            }
            // (a frame makes no energy to lose: only its own worth)
            taken += if v > cost {
                stop_takes(b, (cost, v), (t + walk, kill, f32::INFINITY), self.h, self.defs.e_per_m)
            } else {
                cost
            };
            if late {
                break;
            }
            t += walk + kill;
            at = p;
        }
        taken
    }

    /// Whether a place is ground we hold: nearer a building of ours than any of theirs we know (with none of theirs
    /// known, nearer one of ours than their base, or on our half). Decides which raiders the army answers (`hunt`) and the
    /// lab counts as the raid on us (`raid_ctx`). Read as the half our base is on, the Incisor #1351 killed our
    /// extractors and Construction Vehicles past the middle (x 4533-5432 against the line at 4083) and was never
    /// hunted, 7 kills in 86 s, while the army attacked a Light Laser Tower (sim sg_v1a42 f=26252-27903). The buildings
    /// are listed once per ask, each place then weighed against them.
    ///
    /// `allies`: ground our allies' buildings hold counts too (`held_places`)
    fn held_ground(&self, allies: bool) -> impl Fn(Vec3) -> bool + use<> {
        let (home, enemy_home) = (self.home, self.enemy_home);
        // our buildings, and the sites our builders are taking: a spot we build on is ground we hold, its foe met there by
        // our units as at a building standing. Left out, a raider at a far extractor our Construction Vehicle walked to was
        // "home" (`raider home`, no hunter due: `met=0.00`), the builder was turned from it to the next spot, and from
        // that one, four times in 26-60 s with nothing built (sims gr4 #1133 f=19219-20993, gs2 #1700, gs3 #2491: the
        // `unfinished` stops at 11:39, 15:18, 12:39; owner, 2026-12-15: "address raids with units instead of running away")
        let ours = self.held_places(allies);
        let theirs: Vec<Vec3> =
            self.world.enemies.values().filter(|e| self.def(e.def).is_some_and(|d| !d.mobile)).map(|e| e.pos).collect();
        move |p: Vec3| holds(p, home, enemy_home, &ours, &theirs)
    }

    /// Where our buildings and our builders' sites stand, and with `allies` our allies' buildings: the ground a raider of
    /// theirs is hunted on. Our own alone, an ally's base fell while we watched: v1a97 (4v4, Angel Crossing), team 3
    /// razed by small groups from 3:00 to 18:00 while teams 0 and 2 had 50-150 units each, their hunts reading none of
    /// those raiders; v1a96's team 1 the same, 24,592 metal
    fn held_places(&self, allies: bool) -> Vec<Vec3> {
        let own = self.world.own.values().filter_map(|o| match &o.job {
            crate::world::Job::Build { pos, .. } => Some(*pos),
            _ => self.def(o.def).is_some_and(|d| !d.mobile).then_some(o.pos),
        });
        own.chain(self.world.ally_bld.values().filter(|_| allies).map(|b| b.1)).collect()
    }

    /// Whether an armed unit of theirs at `p`, moving `v` a frame with reach `range`, is raiding us: on ground we hold
    /// (`held_ground`), or walking onto it. A player answers the blip as it comes, not the extractor's damage. Walking
    /// onto it means its line passes within its own reach of a building or a site of ours, at a point on ground we hold.
    /// Counted only once on ground we hold, the v1a78 Grunts that crossed to our half from 6:30 were met at 7:08-7:55,
    /// and 14 of the 22 raiders to 12:00 after their first shot (`raid_stop.py`; the same-map winners met 35-48% before
    /// harm, we 32%; owner, 2026-12-21: "you react way too late to the starting raids... you should react once you see the
    /// blip not once your mex is starting to die")
    ///
    /// `allies`: raiding an ally of ours counts too (`held_places`)
    fn raid_ground(&self, allies: bool) -> impl Fn(Vec3, Vec3, f32) -> bool + use<> {
        let held = self.held_ground(allies);
        let ours = self.held_places(allies);
        move |p: Vec3, v: Vec3, range: f32| {
            if held(p) {
                return true;
            }
            let s = (v.x * v.x + v.z * v.z).sqrt();
            if s <= 0.0 {
                return false;
            }
            let (ux, uz) = (v.x / s, v.z / s);
            ours.iter().any(|b| {
                let (dx, dz) = (b.x - p.x, b.z - p.z);
                let t = dx * ux + dz * uz;
                let side = (dx * uz - dz * ux).abs();
                t > 0.0 && side <= range && held(Vec3::new(p.x + ux * t, 0.0, p.z + uz * t))
            })
        }
    }

    /// The farthest any weapon of def `d` reaches (0: unarmed or unknown)
    pub(crate) fn reach_of(&self, d: i32) -> f32 {
        self.def(d).map_or(0.0, |d| d.weapons.iter().map(|w| w.range).fold(0.0, f32::max))
    }

    /// The raid on ground we hold (`held_ground`) and what it meets, whatever unit is added: none when no raid is seen or
    /// forecast.
    fn raid_ctx(&self) -> Option<RaidCtx> {
        let (home, enemy_home) = (self.home, self.enemy_home);
        // our own ground only: a raid on an ally counted by every lab of the team would be built against four times over
        let held = self.held_ground(false);
        let mut inv: BTreeMap<i32, f32> = BTreeMap::new();
        for e in self
            .world
            .enemies
            .values()
            .filter(|e| (e.los || e.radar) && held(e.pos))
        {
            if self
                .def(e.def)
                .is_some_and(|r| r.is_armed() && r.mobile && !r.builder)
            {
                *inv.entry(e.def).or_default() += 1.0;
            }
        }
        // none on our side yet: the first raid that can stand at home (raid_first, as the builders read a spot's risk). A
        // player makes the fighters that meet it before it comes; valued at none until one was seen, the lab made only
        // constructors and one Gator took the lab and every frame after it (rs184: four Construction Bots and no fighter,
        // the Bot Lab killed by Gator #7997 at 3:10, three lab frames after it, first Pawn at 5:46; the 1v1 winners' army
        // 102 at 2:00, 338 at 3:00)
        // and once one is seen, the forecast still holds what is not seen: what we see is the least of the raid, as the
        // forecast holds the seen that walk to us in time and the unseen their labs have made. Seen alone, one Rascal on our
        // side priced the raid at 44-96 and the lab made Construction Bots while three Gators came (rs186 f=2655 and
        // f=4740; the Bot Lab lost at 4:00 with our army 506 against 885 there)
        for &(id, n) in self.raid_home.iter().filter(|r| r.1 > 0.0) {
            let k = inv.entry(id).or_default();
            *k = k.max(n);
        }
        let inv: Vec<(i32, f32)> = inv.into_iter().collect();
        if inv.is_empty() {
            return None;
        }
        let mut mine: BTreeMap<i32, f32> = BTreeMap::new();
        for o in self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
        {
            *mine.entry(o.def).or_default() += 1.0;
        }
        // and our commander, standing on our side: it meets their first raid as the army does (the plan counts it,
        // econ.rs `com_vs`, and `spot_hold` does). Left out, the lab read its first two Rovers as all that held the base
        // and made fighters where the plan had the commander hold until `turn_at` and the lab make its constructors: sim
        // gateM f=2625 `armfav=92.333 raid=4312` against `armcv=-0.713`, the first Construction Vehicle at 2:43, the
        // plan's Solars without a builder and energy empty 2:00-2:40 (same-map winners: a Construction Vehicle at
        // 1:31-1:46 after one or two Rovers)
        for o in self.world.own.values().filter(|o| {
            o.done && !self.army.has(o.id) && o.pos.d2(&home) < o.pos.d2(&enemy_home)
        }) {
            if self.def(o.def).is_some_and(|d| d.commander) {
                *mine.entry(o.def).or_default() += 1.0;
            }
        }
        let mine: Vec<(i32, f32)> = mine.into_iter().collect();
        // where our commander is not, the whole army meets it, slow kinds too: a raider stops to shoot and walks into what
        // stands there. Over v1a231 to v1a244 to 8:00 our fighters no faster than the raider killed 123 of their fighters
        // (7,772 metal), the faster ones 67 (5,366). Only what outran the raid was counted until 2026-12-30: every fighter of
        // a Bot Lab kept 0 of 6,000 out there (v1a244 T0 f=5115 `corstorm raid=0 far=6000`, `corck` made instead), 26
        // constructors and 9 fighters by 5:00
        let army: Vec<(i32, f32)> = mine
            .iter()
            .filter(|m| self.def(m.0).is_some_and(|d| !d.commander))
            .copied()
            .collect();
        let ours = self.force_of(&mine, &inv);
        let ev = self.defs.e_per_m;
        // a building is worth what it costs to replace plus what it makes over the horizon, as the jobs that build them
        // are valued: at cost alone, 7 extractors weighed ~350 here against ~1200 each in a constructor's job, and the
        // lab made constructors to rebuild what the raiders were taking (rs053: armck=15.8-17.3 against armpw=9.8-10.1
        // with raiders intercepted on our side 3:12-3:54)
        // - and what a raid kills first, standing on the field: our unarmed builders, at their cost, and the frames being
        // built, at the metal put in so far. Finished buildings alone, the forecast raid at 2:20 read `raid=77` while
        // 1.8 raiders stood forecast on our side and 4.8 within two minutes, the Blitz `raid=51` against the fourth
        // Construction Vehicle's `best=7007`, and the lab made Construction Vehicles to 3:42; the Incisors then killed 3
        // Construction Vehicles and 5 extractor frames 1,000-2,900 out (v1a69 f=4215, `[ANV-FAC]`, `[ANV-RAID]`). The
        // same-map winners met 35-48% of raiders before they harmed anything, with Rovers out by 1:24; we met 5-13%
        // (`tools/raid_stop.py`; owner, 2026-12-19: "you should prevent raids not come after your mexes are destroyed")
        let field = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def).map(|b| (o, b)))
            .filter(|(o, b)| if b.mobile { o.done && b.builder && !b.commander && !b.is_armed() } else { !o.done })
            .map(|(o, b)| (o.pos, b, b.value(ev) * if b.mobile { 1.0 } else { o.progress.clamp(0.0, 1.0) }));
        let stands = |pos: Vec3, b: &Def| {
            let spot = if b.extracts > 0.0 {
                self.spots
                    .iter()
                    .map(|s| (s.pos.d2(&pos), s.metal))
                    .min_by(|x, y| x.0.total_cmp(&y.0))
                    .map_or(0.0, |x| x.1)
                    * b.extracts
            } else {
                0.0
            };
            let makes = b.make_m + spot + ((b.make_e - b.upkeep_e) / ev.max(f32::EPSILON)).max(0.0);
            b.value(ev) + makes * self.h
        };
        // and the base of the one of us who grows, each of its guards its share of it: it makes no army of its own (`team::grows`).
        // Practice games es_gx_1 to 3: nobody made what it left out, the side's army 14 to 18k against theirs of 22 to 24k at 16:00,
        // where it led in each without the role. Counted whole by each, every guard would arm against the same raid
        let guarded = self.world.ally_bld.values().filter_map(|&(k, at)| {
            let share = super::team::guard_share(self.guarded, home, at);
            self.def(k).filter(|b| share > 0.0 && !b.mobile).map(|b| (at, b, stands(at, b) * share))
        });
        let worth: Vec<(Vec3, &Def, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|b| (o, b)))
            .filter(|(_, b)| !b.mobile)
            .map(|(o, b)| (o.pos, b, stands(o.pos, b)))
            .chain(guarded)
            .chain(field)
            .collect();
        // less than one raider forecast is one that may come: it takes what one takes, that often. As a part of a raider it
        // was beaten by any fighter, and the first Rover was credited with all that stands (sim gateM `armfav=92.333`)
        let count: f32 = inv.iter().map(|x| x.1).sum();
        let chance = count.min(1.0);
        let whole: Vec<(i32, f32)> = inv.iter().map(|&(i, k)| (i, k / chance.max(f32::EPSILON))).collect();
        // from the raider in sight on ground we hold nearest to us, else from their base
        let from = self
            .world
            .enemies
            .values()
            .filter(|e| (e.los || e.radar) && inv.iter().any(|x| x.0 == e.def))
            .map(|e| e.pos)
            .filter(|p| held(*p))
            .min_by(|a, b| a.d2(&home).total_cmp(&b.d2(&home)))
            .unwrap_or(enemy_home);
        // each building is at stake once: where the army meets the raid alone (`far`), or where our commander and towers
        // stand in its way (`stake`: what it takes unopposed less what it takes past them). What it never reaches in the
        // horizon is at stake nowhere: taken as everything not taken (`all - taken`), the whole base's worth read as
        // guarded by whatever stood with the commander, slow kinds too. Hammers read `raid=268` of their lab value
        // while 25 of them stood at home and the Instigators killed 25 outer extractors 10:10-19:51, hunts `not worth
        // it: saved=2472 loss=20260 n=25` for chases they could not close; 2 Sentries by 15:00 against the same-map
        // winners' 4-6 by 5:00 (sim seed_od26_4)
        let mut legs = BTreeMap::new();
        let taken = self.raid_takes(from, &whole, &worth, true, &mut legs);
        let bare = self.raid_takes(from, &whole, &worth, false, &mut legs);
        let (far, stake) = (chance * taken, chance * (bare - taken).max(0.0));
        let alone = self.force_of(&army, &whole);
        Some(RaidCtx {
            inv,
            mine,
            ours,
            stake,
            whole,
            army,
            alone,
            far,
            owned: worth.iter().map(|w| w.2).sum(),
        })
    }

    /// Their labs' options that fight (`their_options`).
    /// A lab's metal split between constructors and fighters, as a game against their best reply on this map. With `s`
    /// constructors of kind `c` we get the jobs `js[s]` (the constructor stream's first `s` gains) and fighters `d` of the
    /// rest of `metal`; they, on the same map and facing the same choices (the mirror `enemy_ctx` reads their pace by),
    /// take `t` constructors' jobs `js[t]` and put the rest into the kind of theirs that does most against `d`. The fights
    /// decide who keeps the jobs: our share of both sides' jobs is the square law's share of the forces as they stand at
    /// the fights, each kind there `lasts / (lasts + secs)` of its time (the fight's length against the walk to the next
    /// fight over this map's ground, `start::map_reach`) - the same stakes as `stakes_of`, both economies. The lab is worth
    /// the split that does best against their best reply: max over s of min over t. Without it a lab's worth was its
    /// constructor stream summed out to 18-25 constructors and its fighters near nothing (memory bb16 f=1: armlab
    /// `fight0=81 best=166071`, armvp 85/163343, armhp 69/159298), so every lab read the same and cheap slow constructors
    /// won on the tail, while the 1v1 winners make 2-3 constructors and then fighters. Their metal over the `span` is
    /// their own (`their_m_inc`), at most what a lab of `lab_bp` draws making their kind: paid from ours (the mirror),
    /// it rose with every metal our lab got, the share stood still, and the lab's worth did not grow with what it made
    /// (bb24 f=361: the extractor first with no energy beside it, its lab starved, `e+0 lab2 v=27970`; no energy copy
    /// could pay). Returns (value, s, t, their kind)
    pub fn split_value(
        &self,
        g: &Game,
        d: &Def,
        c: &Def,
        metal: f32,
        energy: f32,
        js: &[f32],
        span: f32,
        lab_bp: f32,
    ) -> (f32, usize, usize, i32) {
        let ctx = self.force_ctx();
        let n_of = |k: usize| -> f32 {
            let (m, e) = ((metal - k as f32 * c.cost_m).max(0.0), (energy - k as f32 * c.cost_e).max(0.0));
            let by_m = m / d.cost_m.max(f32::EPSILON);
            if d.cost_e > 0.0 { by_m.min(e / d.cost_e) } else { by_m }
        };
        let (secs_d, reach_d) = super::start::map_reach(self, g, d, false);
        // one of ours against one `r` and back (dps): a fact of the two defs, read once per kind, the counts only scale it
        // (asked in every cell of the split's table, `dps_vs` twice a cell made `lab.out` 13 ms over 28 calls on one frame,
        // perf_check v1a04 39:00)
        let pair = |r: &Def| (self.dps_vs(d, &[(r.id, 1.0)]), self.dps_vs(r, &[(d.id, 1.0)]));
        // the present strengths of n of ours against k of theirs (r, its pair dps `pr`)
        let present = |r: &Def, pr: (f32, f32), n: f32, k: f32, secs_r: f32, reach_r: f32| -> (f32, f32) {
            let (ud, uh) = (n * pr.0, n * d.health);
            let (td, th) = (k * pr.1, k * r.health);
            let (ud, uh) = (ud + ctx.ours.dps, uh + ctx.ours.hp);
            let (td, th) = (td + ctx.en.dps, th + ctx.en.hp);
            let lasts = (uh / td.max(f32::EPSILON)).min(th / ud.max(f32::EPSILON));
            let p_us = reach_d * lasts / (lasts + secs_d).max(f32::EPSILON);
            let p_them = reach_r * lasts / (lasts + secs_r).max(f32::EPSILON);
            ((ud * uh).max(0.0).sqrt() * p_us, (td * th).max(0.0).sqrt() * p_them)
        };
        // their reply: the fighter of theirs that holds most against `d` at the same metal
        let n0 = n_of(0);
        let Some((_, r, pr, secs_r, reach_r)) = self
            .their_fighters()
            .into_iter()
            .filter_map(|i| self.def(i))
            .map(|r| {
                let (sr, rr) = super::start::map_reach(self, g, r, true);
                let pr = pair(r);
                let f = present(r, pr, n0, n0 * d.cost_m / r.cost_m.max(f32::EPSILON), sr, rr);
                (share(f.1, f.0), r, pr, sr, rr)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
        else {
            return (js.last().copied().unwrap_or(0.0), js.len().saturating_sub(1), 0, -1);
        };
        // their fighters of the metal their t constructors leave (their constructors priced as ours: the mirror)
        let draw = r.cost_m * lab_bp / r.build_time.max(f32::EPSILON);
        let theirs = self.their_m_inc.min(draw) * span.max(0.0);
        let k_of = |t: usize| (theirs - t as f32 * c.cost_m).max(0.0) / r.cost_m.max(f32::EPSILON);
        // each side keeps its own jobs as far as its force holds them, and plays for the lead: what it keeps less what
        // the other keeps. (Both sides' jobs as one pot made their constructors ours to win: their reply never made one,
        // `them 0` on every look of bb18/bb19; the lead on that pot made a losing force shrink it, 0 constructors of
        // ours, bb20.) The lab is worth the share of both sides' jobs its force holds, ours kept and theirs taken (the
        // stakes of `stakes_of`, both economies): what we keep alone stops growing once our own are held, and a fighter
        // more read as worth nothing (bb22 f=361: the plan's lab worth `v=23297` against bb13's 98568, the extractor
        // first behind the lab and the first extractor at 2:16; the 3 same-map winners: 3 extractors before the lab)
        let mut best = (f32::MIN, 0.0, 0, 0);
        for (si, &j_s) in js.iter().enumerate() {
            let n = n_of(si);
            let mut worst = (f32::MAX, 0.0, 0);
            for (ti, &j_t) in js.iter().enumerate() {
                let (fs, ft) = present(r, pr, n, k_of(ti), secs_r, reach_r);
                let held = share(fs, ft);
                let kept = held * (j_s + j_t);
                let lead = held * j_s - (1.0 - held) * j_t;
                if lead < worst.0 {
                    worst = (lead, kept, ti);
                }
            }
            if worst.0 > best.0 {
                best = (worst.0, worst.1, si, worst.2);
            }
        }
        (best.1, best.2, best.3, r.id)
    }

    /// The fighters the enemy can make: the defs of `their_options` that are fighters (`is_fighter`).
    fn their_fighters(&self) -> Vec<i32> {
        self.their_options()
            .into_iter()
            .filter(|&i| self.def(i).is_some_and(|r| self.is_fighter(r)))
            .collect()
    }

    /// Raiders on our side that the army as a whole cannot catch (it moves at its slowest unit) are run down by the
    /// members faster than them: the nearest such members, as many as beat the raider and whatever of theirs can join
    /// it by the time they get there, while what they save (the raider and the buildings it reaches meanwhile) is worth
    /// more than what the square law says they lose (rs046: one Grunt killed 4 extractors alone; Grunts in sight took
    /// 27 extractors and 3 Bot Labs while 22 Pawns, Hammers and Rocketeers held as one body at the slowest one's pace).
    /// A player loses a raider once it is out of sight and radar: the chase ends there, or when it is back on its side.
    fn hunt(&mut self, g: &mut Game) {
        let mut tp = std::time::Instant::now();
        let f = g.frame;
        // what it answers now includes every enemy seen since it last ran
        self.army.sighted.clear();
        self.army.raid_new = false;
        let ev = self.defs.e_per_m;
        // units on an ally's hunt are set aside while ours are weighed, and put back below as far as the call still stands
        let joined = std::mem::take(&mut self.army.joined);
        for u in joined.keys() {
            self.army.hunt.remove(u);
        }
        // the economy our commander's stake is read at, once a round
        let stake_eco = self.eco(g);
        let (home, enemy_home) = (self.home, self.enemy_home);
        let ours_side = move |p: Vec3| p.d2(&home) < p.d2(&enemy_home);
        self.time_part("hunt.start", &mut tp);
        let held = self.held_ground(true);
        // a raider is one on ground we or our allies hold or walking onto it (`raid_ground`): hunted from its first blip
        let come = self.raid_ground(true);
        // one that comes at an ally's buildings and not at ours is the first of us's to hunt whose fighters win there: a
        // raider an ally already hunts is left to it, or four teams would run after one Tick
        let ours_come = self.raid_ground(false);
        let at_ally: BTreeSet<i32> = self
            .world
            .enemies
            .iter()
            .filter(|(_, e)| (e.los || e.radar) && self.def(e.def).is_some_and(|d| d.mobile && !d.flies))
            .filter(|(_, e)| {
                let reach = self.reach_of(e.def);
                come(e.pos, e.vel, reach) && !ours_come(e.pos, e.vel, reach)
            })
            .map(|(&id, _)| id)
            .collect();
        let ally_has: BTreeSet<i32> = if at_ally.is_empty() { BTreeSet::new() } else { super::team::hunted_by_allies(g) };
        // - and a foe firing on ours stands on ground we hold, wherever it is: the ground under our army in a fight is
        //   ours as much as a building's, and one shooting it is no raider gone home. Read by the buildings alone, the
        //   28 sent at Goliath #6818 at (4161,2829), in the middle of our attack on (3872,3552), were all called off 5 s
        //   on as `raider home`, and it killed 30 of ours there in the next 4 minutes, never hunted again until 29:45
        //   (sim seed_od36_0, f=43327-43477; it lived to the end, 36 of ours). Held while it fired within its own
        //   slowest reload (`World::fired_on`, set by the damage events): between two shots it is still at it
        self.time_part("hunt.ground", &mut tp);
        let fire_seen: BTreeSet<i32> = self
            .world
            .fired_on
            .iter()
            .filter(|&(id, &at)| {
                let reload = self.world.enemies.get(id).and_then(|e| self.def(e.def)).map_or(0, |d| {
                    d.weapons.iter().filter(|w| !w.shield && !w.manual).map(|w| (w.reload * FPS).ceil() as i32).max().unwrap_or(0)
                });
                f - at <= SLOW.max(reload)
            })
            .map(|(&id, _)| id)
            .collect();
        let fires = move |id: &i32| fire_seen.contains(id);
        // a constructor of theirs out in the open is prey wherever it stands: it can't shoot back, it runs slower than
        // our fast units, and dead it takes its build power with it. Hunted on our half only, and a raid party sent at
        // buildings only, none was ever a fast unit's job past the middle: v1a33, blips read as Construction Bots and a
        // Construction Vehicle at (4852,2191), (4304,1763), (4235,2818), (4346,1892), 20985-34275, the middle at x=4200;
        // of 156 attacks 37 went at Guards and Twin Guards, 8 at Dragon's Maws and Teeth, 35 at their commander, 2 at
        // a builder, and one hunt (owner, 2026-12-09: "there are 2 completely exposed builders you run to towers and
        // the base front instead")
        // - and their Commander once we hunt it, for as long as the hunt's own weighing holds (`stays_prey`)
        let prey: BTreeSet<i32> = self
            .world
            .enemies
            .iter()
            .filter(|(id, e)| self.def(e.def).is_some_and(|d| stays_prey(d, self.army.hunt.values().any(|h| h == *id))))
            .map(|(&id, _)| id)
            .collect();
        let prey = move |id: &i32| prey.contains(id);
        // what the hunts were weighed on: their units in sight on our side, and our hunters alive
        let seen_now: BTreeSet<i32> = self
            .world
            .enemies
            .iter()
            .filter(|(id, e)| (e.los || e.radar) && (come(e.pos, e.vel, self.reach_of(e.def)) || fires(id) || prey(id)))
            .filter(|(_, e)| self.def(e.def).is_some_and(|d| (d.is_armed() || d.builder) && d.mobile && !d.flies))
            .map(|(&id, _)| id)
            .collect();
        let hunter_lost = self.army.hunt.keys().any(|u| !self.world.own.contains_key(u));
        // the hunts let go for this weighing: each on what is new to it since its own weighing (`hunt_stands`), never all
        // of them for one newcomer. Weighed again together at every newcomer or blip that blinked, a hunter stood on its
        // raider for 3-4 s (median): 10,974 of 16,369 hunts called off so in 16 games, 5,347 for nothing else to do, 1,084
        // sent back within 10 s to the raider they had been taken off, and 23% of the raiders chased died (sims n14_0-15)
        // each with its reason, for the hunt's end line
        self.time_part("hunt.seen", &mut tp);
        let let_go: BTreeMap<i32, String> = {
            let on: BTreeSet<i32> = self.army.hunt.values().copied().collect();
            let lost: BTreeSet<i32> =
                self.army.hunt.iter().filter(|(u, _)| !self.world.own.contains_key(u)).map(|(_, &e)| e).collect();
            on.into_iter()
                .filter_map(|e| {
                    let (Some((at, saw, secs)), Some(x)) = (self.army.hunt_saw.get(&e), self.world.enemies.get(&e)) else {
                        return Some((e, "its raider is gone".to_string()));
                    };
                    // how far its hunters reach: a newcomer that near is in their fight, as the hunt was weighed (`in_pack`)
                    let (n, sum) = (self.army.hunt.iter().filter(|(_, r)| **r == e))
                        .filter_map(|(u, _)| self.world.own.get(u).and_then(|o| self.def(o.def)))
                        .fold((0.0, 0.0), |(n, s), d| (n + 1.0, s + d.range_ground));
                    let ours: f32 = sum / f32::max(n, 1.0);
                    let news: Vec<(f32, f32, bool)> = seen_now
                        .difference(saw)
                        .filter_map(|n| self.world.enemies.get(n))
                        .filter_map(|n| {
                            self.def(n.def).map(|d| {
                                let near = if d.is_armed() { self.world.reach(n.id, d) + ours } else { 0.0 };
                                (n.pos.d2(&x.pos), near, n.since <= *at)
                            })
                        })
                        .collect();
                    let gaps: Vec<(f32, f32)> = news.iter().map(|n| (n.0, n.1)).collect();
                    // whether its own hunters still beat the raider with all that is in its fight now, those it was
                    // weighed with and the newcomers, each a whole one as the hunt was priced
                    let wins = || {
                        let us: Vec<i32> = self.army.hunt.iter().filter(|(_, r)| **r == e).map(|(u, _)| *u).collect();
                        self.beats_there(&us, e, seen_now.union(saw))
                    };
                    if hunt_stands(f - at, *secs, &gaps, lost.contains(&e), wins) {
                        return None;
                    }
                    let met: Vec<bool> = news.iter().filter(|n| in_pack(n.0, n.1, 0.0) > 0.0).map(|n| n.2).collect();
                    Some((e, match (lost.contains(&e), met.len()) {
                        (true, _) => "a hunter died".to_string(),
                        (_, 0) => format!("{} s old, {} new elsewhere", (f - at) / FPS as i32, news.len()),
                        (_, n) => format!("{n} new in its fight, {} known before", met.iter().filter(|k| **k).count()),
                    }))
                })
                .collect()
        };
        // a raider gone (home, dead or out of sight) ends only its own hunt (`kept`, below) and frees its hunters for the
        // rest: it is no news to the hunts on the others. Read as news, every hunt was weighed again each second of a fight
        // on our side as one or another left sight: 47 rounds in a minute, 673 hunters taken off a hunt under way and
        // `hunt.force` at 2,862 (sim gr_2 f=27000-28800)
        let same = seen_now.is_subset(&self.army.hunt_seen) && !hunter_lost && let_go.is_empty();
        self.army.hunt_seen = seen_now.clone();
        self.time_part("hunt.let_go", &mut tp);
        let kept: BTreeMap<i32, i32> = self
            .army
            .hunt
            .iter()
            .filter(|(u, _)| self.world.own.contains_key(u) && self.army.members.contains(u))
            .filter(|(_, e)| {
                // - and one out of sight while its hunters are still due on it: a raider between two of our buildings is
                // seen at neither. Ended the moment it left sight, the Grunt #1120's hunts of f=6547 and f=6847 were
                // called off 90 and 210 frames on, and it killed the extractor at (1216,3792) at f=7532 with no hunter
                // there (sim hs3; four more of ours fell to it before the commander killed it)
                let due = self.army.hunt_due.get(e).is_some_and(|&by| f <= by);
                let age = self.army.hunt_saw.get(e).map_or(REDECIDE_FRAMES, |s| f - s.0);
                self.world
                    .enemies
                    .get(e)
                    .is_some_and(|x| ((x.los || x.radar) && (come(x.pos, x.vel, self.reach_of(x.def)) || fires(e) || prey(e) || turn_waits(age, ours_side(x.pos)))) || (due && !(x.los || x.radar)))
            })
            .map(|(&u, &e)| (u, e))
            .collect();
        // a hunt ends when the hunter or the raider is gone, or the raider is out of sight or back on their side: say
        // which (rs054: hunts started and vanished from the log with no word of how they ended)
        for (u, e) in self.army.hunt.iter().filter(|(u, _)| !kept.contains_key(u)) {
            let why = match self.world.enemies.get(e) {
                _ if !self.world.own.contains_key(u) => "hunter dead",
                None if self.world.died.contains(e) => "raider dead",
                None => "raider gone from sight",
                Some(x) if !(x.los || x.radar) => "raider lost",
                Some(_) => "raider home",
            };
            g.log(&format!("[ANV-HUNT] f={f} end #{u} on #{e} {why}"));
        }
        // Every raider in sight is weighed again, when an event says (below), with all of ours, its own hunters free for it or for
        // another: one decision over one pool, never a hunt kept apart from the rest. Kept from round to round, a hunt
        // held its hunters while a larger raid came: 15 waited at (1280,3696) for the Grunt #3563, and the 30 Thugs and
        // Pyros in our base at (1000,2100) were left `no win with 2 of 2` from f=29047 until the commander died at
        // f=29691 with 48 of our 56 fighters on hunts (sim jh3, lost at 16:30 with 11,601 of army to their 7,081). Only a
        // hunt on a raider out of sight whose hunters are still due is kept as it stands: there is nothing seen to weigh
        let seen_e = |e: &i32| self.world.enemies.get(e).is_some_and(|x| x.los || x.radar);
        // - but only when what it was weighed on changed: their units in sight on our side (one came, left or died), or a
        // hunter of ours died (`same`). Weighed again
        // at every round as the raider walked, the same Reaper #3808 was hunted by 11, 15, 10, 17, 13, 8, 5, 7, 10, 8
        // and 13 in 15 rounds 27397-27847 with the meeting flipping between (1856,1888), (2528,2176) and (1568,2576):
        // 1,086 hunters taken off a hunt under way against 44 raiders dead, the hunts caught 309 of 2,487 hunted, and
        // Instigators killed 26 extractors by 20:00 (sim seed_od27_4). A player sends a group after a raider and lets
        // it finish unless something new comes. New to that hunt (`let_go`): the others stand, their hunters with them
        let was: BTreeMap<i32, i32> =
            if same { BTreeMap::new() } else { kept.iter().filter(|(_, e)| seen_e(e) && let_go.contains_key(e)).map(|(&u, &e)| (u, e)).collect() };
        self.army.hunt = if same { kept } else { kept.into_iter().filter(|(_, e)| !seen_e(e) || !let_go.contains_key(e)).collect() };
        // An ally that can't beat a raider alone calls our free fighters by unit (`led`): they go, before our own
        // raiders are weighed, so none is promised twice
        let on_own: BTreeSet<i32> = self.army.hunt.values().copied().collect();
        let answered: Vec<(i32, i32)> = (self.army.called.iter())
            .filter(|(u, c)| {
                let ours = self.world.own.contains_key(u) && self.army.members.contains(u);
                answers(ours, self.army.away(u), on_own.contains(&c.0)) && self.world.enemies.contains_key(&c.0)
            })
            .map(|(&u, c)| (u, c.0))
            .collect();
        for &(u, e) in &answered {
            if joined.get(&u) != Some(&e) {
                g.log(&format!("[ANV-TEAM] f={f} joins #{u} on #{e}"));
            }
            self.army.hunt.insert(u, e);
            self.army.joined.insert(u, e);
        }
        for (u, e) in joined.iter().filter(|(u, e)| self.army.joined.get(u) != Some(e)) {
            g.log(&format!("[ANV-TEAM] f={f} leaves #{u} on #{e}"));
        }
        // when each one in sight on our side came: kept while it stays, dropped when it goes home or out of sight
        {
            let here: Vec<i32> = self
                .world
                .enemies
                .iter()
                .filter(|(id, e)| (e.los || e.radar) && (come(e.pos, e.vel, self.reach_of(e.def)) || fires(id)))
                .map(|(&id, _)| id)
                .collect();
            self.army.came.retain(|id, _| here.contains(id));
            for id in here {
                self.army.came.entry(id).or_insert(f);
            }
        }
        // our cheapest extractor: what an empty spot makes once built, and its build time
        self.into_fights(g, &seen_now);
        self.time_part("hunt.fights", &mut tp);
        let (mex_x, mex_time) = self
            .def(self.our_com)
            .map(|c| {
                c.options
                    .iter()
                    .filter_map(|&o| self.def(o))
                    .filter(|d| d.is_mex())
                    .min_by(|a, b| a.cost_m.total_cmp(&b.cost_m))
                    .map_or((0.0, 0.0), |d| (d.extracts, d.build_time))
            })
            .unwrap_or((0.0, 0.0));
        let mut free: Vec<(i32, Vec3, &Def)> = self
            .army
            .members
            .iter()
            .filter(|u| !self.army.away(u))
            // (one on a hunt that stands is not free for another)
            .filter(|u| !self.army.hunt.contains_key(u))
            // One at a post comes at the price of that post (`posts_left`), at none when the post is against this same
            // group. Free without a price, 2,152 of 2,169 posted went on hunts told to gain less than their post
            // (v1a145-149); not free at all, `no free` was the main reason for 45 of the 63 raiders v1a195 left to 10:00
            .filter_map(|u| self.world.own.get(u))
            .filter_map(|o| self.def(o.def).map(|d| (o.id, o.pos, d)))
            .collect();
        // what our fighters earned a second so far: what a hunter's time away is charged by (`time_away`)
        self.time_part("hunt.keep", &mut tp);
        let record = self.fought_record(f);
        let front_mix = self.enemy_mix();
        let raiders: Vec<(i32, Vec3, &Def)> = self
            .world
            .enemies
            .iter()
            .filter(|(id, e)| (e.los || e.radar) && (come(e.pos, e.vel, self.reach_of(e.def)) || fires(id) || prey(id)))
            // a builder of theirs on our side is hunted too: it is worth its metal dead, and one that raises our dead or
            // builds there takes more (rs090: BARb's 9 Rezzers raised our dead and our log has no line on a Rezzer)
            .filter_map(|(&id, e)| {
                self.def(e.def)
                    .filter(|d| (d.is_armed() || d.builder) && d.mobile && !d.flies)
                    .map(|d| (id, e.pos, d))
            })
            .filter(|(id, _, _)| !self.army.hunt.values().any(|h| h == id))
            .filter(|(id, _, _)| !(at_ally.contains(id) && ally_has.contains(id)))
            .collect();
        // Weighed largest first: the raider with the most of their armed units at it, its pack, as the hunt's fight there
        // is priced (`price`: every armed one of theirs whose reach and run covers the meeting). In the order of their ids,
        // the oldest raider took the hunters first whatever came with the others.
        // Once hunts are under way, a raider none of ours hunts weighs by what came to its pack since they were weighed
        // (`Claim`): what stood there then lost to them then. By the whole pack, every change of a few units dealt the
        // hunters out anew: they kept a raider 4-10 s (median) and left it alive, 600-1,050 away, for one worth the same
        // (gain 0.85-1.10 of the old) and as far, 1,250-2,100 from the first (v1a144, v1a145)
        self.time_part("hunt.record", &mut tp);
        let mut raiders = raiders;
        // what each raider hunted until now holds its hunters by, and what stands at each raider, for the pool below
        let claims: BTreeMap<i32, f32>;
        let packs: BTreeMap<i32, Vec<(i32, f32)>>;
        {
            let tick = (2 * super::SLOW) as f32 / FPS;
            let armed_seen: Vec<(Vec3, f32, f32, i32)> = self
                .world
                .enemies
                .values()
                .filter(|e| e.los || e.radar)
                .filter_map(|e| {
                    self.def(e.def)
                        .filter(|d| d.is_armed() && d.mobile)
                        .map(|d| (e.pos, self.world.reach(e.id, d) + d.speed * tick, d.value(ev), e.id))
                })
                .collect();
            packs = raiders
                .iter()
                .map(|r| (r.0, armed_seen.iter().filter(|a| a.0.d2(&r.1) <= a.1).map(|a| (a.3, a.2)).collect()))
                .collect();
            let pack = |id: i32| -> f32 { packs[&id].iter().map(|a| a.1).sum() };
            let hunted: BTreeSet<i32> = was.values().copied().collect();
            claims = raiders.iter().filter(|r| hunted.contains(&r.0)).map(|r| (r.0, pack(r.0))).collect();
            // what a raider is weighed by: its pack where it is hunted, else the most that is new there to any of those hunts
            let weight = |id: i32| -> f32 {
                if claims.is_empty() || claims.contains_key(&id) {
                    return pack(id);
                }
                claims.keys().map(|e| came_since(&packs[&id], &seen_now, self.army.hunt_saw.get(e).map(|s| &s.1))).fold(0.0, f32::max)
            };
            // A raider our hunters already fight - one of them within its reach or it within theirs - is weighed before any
            // pack: a hunter taken off it mid-fight leaves the rest to it. Weighed by pack alone, three of four hunters on
            // the Instigator #1169 at (1281,3387) were sent to #1302's pack when it came into sight, and it killed the two
            // Pawns left at 5:29 and 5:33 (sim seed_od32_1 f=9817)
            let fought: BTreeSet<i32> = was
                .iter()
                .filter(|(u, e)| {
                    let (Some(o), Some(x)) = (self.world.own.get(u), self.world.enemies.get(e)) else { return false };
                    let (Some(od), Some(xd)) = (self.def(o.def), self.def(x.def)) else { return false };
                    o.pos.d2(&x.pos) <= od.range_ground.max(self.world.reach(x.id, xd))
                })
                .map(|(_, &e)| e)
                .collect();
            // among equals the larger pack, then the older raider
            let mut keyed: Vec<(bool, f32, f32, (i32, Vec3, &Def))> = raiders
                .into_iter()
                .map(|r| (fought.contains(&r.0), weight(r.0), pack(r.0), r))
                .collect();
            keyed.sort_by(|a, b| {
                b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)).then(b.2.total_cmp(&a.2)).then(a.3 .0.cmp(&b.3 .0))
            });
            raiders = keyed.into_iter().map(|k| k.3).collect();
        }
        self.time_part("hunt.packs", &mut tp);
        let mut new: Vec<(i32, i32)> = Vec::new();
        let mut dues: Vec<(i32, i32)> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        // what does not change from one hunter to the next is taken once: each spot's metal with what our extractor
        // there makes (or our cheapest), and per raider the armed enemies, the buildings it would kill and ours its blasts
        // reach. Walked again for every hunter added, our units and the spots were scanned hunters x (units + spots x
        // units) times a raider (rs273 Glitters replayed, 14:00: `army.hunt=33/1` ms, 812 ms a game minute)
        // the spots a raider can keep us from: those no extractor stands on. One of ours goes on making until it is razed,
        // which `tour_takes` counts, and one of theirs or an ally's is no spot of ours to lose
        let ext = self.extractors(g);
        let standing: Vec<Vec3> = ext.ours.iter().map(|o| o.0).chain(ext.theirs.iter().copied()).collect();
        let spot_x: Vec<(Vec3, f32)> = free_spots(self.spots.iter().map(|s| (s.pos, s.metal * mex_x)), &standing, g.extractor_radius());
        // the seconds our slowest builder needs to raise that extractor: a raider there sooner stops it
        let mex_secs = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def).filter(|d| d.builder && d.mobile && d.build_speed > 0.0))
            .map(|d| mex_time / d.build_speed)
            .fold(0.0, f32::max);
        let their_bp = self.their_bp();
        // how far ahead a raider left alone is priced: the plans' horizon (`horizon`), what every value is weighed over
        let h = self.horizon(g);
        // Two passes over one pool, as one decision: the first gives every raider the fewest that win it, the second
        // tops each hunt up to the count that leaves the most from what the first left free. Each raider taking its best
        // count in turn took every free unit for the first one weighed: five went after a Weasel while an Incisor tore at
        // the commander's extractors, `no free of 5` (sim hq4 f=8137-9345, the `unfinished` stop at 5:11)
        let free0 = free.clone();
        let mut given: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
        // whom each hunt given was weighed against in full, by raider: no news to it later (`counted`)
        let mut against: BTreeMap<i32, BTreeSet<i32>> = BTreeMap::new();
        // the free fighters of our allies and the raiders they already lead a joint hunt on, read once and only when a
        // raider asks for them; the calls of this round and the allied units in them
        let allied = std::cell::OnceCell::new();
        let mut led: BTreeMap<i32, (Option<(Vec3, i32)>, Vec<i32>)> = BTreeMap::new();
        let mut in_call: BTreeSet<i32> = self.army.called_to_posts();
        let mut said: BTreeMap<i32, String> = BTreeMap::new();
        // each raider's walk and strength over theirs as told now, for the book of ended hunts (`hunt_book`)
        let mut told: BTreeMap<i32, Hunted> = BTreeMap::new();
        // and what each is told to gain (`Army::hunt_gain`)
        let mut gains: BTreeMap<i32, f32> = BTreeMap::new();
        // each hunt sent, with the fight it forecasts and who went (`[ANV-STANCE] ... hunt`, `[ANV-SENT]`): closed with what
        // happened by `tools/fight_close.py` and the `misjudged`/`overrated` stop gates, as an attack is. Only the attack
        // logged its forecast, and the hunts (380 a game in sim fk_1, 2,905 ended) went unclosed; owner, 2026-12-21: "can
        // you add forecasting wherever it is missing?"
        let mut fc_said: BTreeMap<i32, [String; 2]> = BTreeMap::new();
        // One hunt to a pack: the raiders in the fight of a hunt given in this round, the hunt it was given for. That
        // fight is priced against every armed one of theirs at the meeting and saves them all when won (`price`), so a
        // pack-mate is answered by it. Each weighed as its own raider, the Gators #2583, #2821 and #2912 running together
        // at (3300,500) took a hunt of 13 to 30 each, against the whole pack every time (`them=4165-8310`), sent to three
        // meetings, (2056,824), (960,608) and (728,952): 105 of our 130 units on hunts at 18:00, against an army of theirs
        // worth 6,035, while ours of 21,659 traded nothing and their income went from 57 to 176 (sim jh0 f=31987-43200)
        let mut in_fight: BTreeMap<i32, i32> = BTreeMap::new();
        // the raiders no count of ours beats, or none of ours is free for: who, its kind, and the building it gets to first
        // with no guns of ours there that beat it (`stops`). Told to allies below, once a raid (`Remarks::raids`)
        let mut beyond: Vec<(super::remarks::Raider, i32)> = Vec::new();
        // Each side's strength on the other, by the two lists of kinds and numbers: the halving of every raider asks it
        // of the same nearest hunters against the same pack again and again, pack-mates and the second pass the same
        // again. Asked fresh at each, one round weighed some 330 pairs, 6,577 a game minute (sim gq_2 minute 13,
        // `hunt.force`, limit 2,160). `force_of` reads the unit facts and `dps_vs`'s stamp alone (their energy, the
        // spacing, the shots measured), so the answer stands across rounds under that stamp (`hunt_fights`): kept for one
        // round, the next round a second on asked the same pairs again, 2,707 a game minute (sim gv_1 12:00); a miss is
        // counted
        let stamp = (self.defs.e_inc.to_bits(), self.defs.e_sto_theirs.to_bits(), self.crowd_gen, self.defs.landed_n);
        let fight = |us: &[(i32, f32)], them: &[(i32, f32)]| -> (f32, f32) {
            let key = |v: &[(i32, f32)]| v.iter().map(|&(k, n)| (k, n.to_bits())).collect::<Vec<(i32, u32)>>();
            let k = (stamp, key(us), key(them));
            if let Some(v) = self.kept(&self.hunt_fights, &k) {
                return v;
            }
            let _hf = super::econ::TimeOnDrop::new(self, "hunt.force");
            let v = (self.force_of(us, them).strength(), self.force_of(them, us).strength());
            self.hunt_fights.put(k, v);
            v
        };
        // What a raider does left alone (`stops`, `abroad`, `at_work`, its tour and when it gets to each of its legs) hangs
        // on the world and not on which of ours are free: worked out once a raider and round, the second pass reads the
        // first's. Each pass walked it all again (v1a80 replayed to 31:11: 206,764 walks for the stops, 70,050 for the legs)
        // (its stops only when a count of ours wins and is priced: `stops`)
        type Alone = (std::cell::OnceCell<Vec<(Stop, Vec3)>>, bool, Vec<(f32, f32)>, f32);
        let mut looked: BTreeMap<i32, std::rc::Rc<Alone>> = BTreeMap::new();
        // the whole tour each raider priced this round was told to raze, booked after the round (`Razes::tell`)
        let tours: std::cell::RefCell<BTreeMap<i32, (f32, f32)>> = Default::default();
        // who of theirs hit a building of any of our four, and when
        let hit = super::team::hitters_of(g).1;
        // The length of a hunter's walk to a place, asked of the ground once a round for all of one move type on one piece
        // of ground, each hunter timed by its own reach and speed: raiders' tours go to the same buildings of ours, and
        // the counts tried by halving are the same hunters again (v1a80 replayed to 31:11: 269,366 walks to the stops and
        // 29,769 back to the body with one such list a raider and none for the way back)
        let walked: std::cell::RefCell<crate::det::HashMap<((u32, u32), (i32, i32, i32)), f32>> = Default::default();
        let walk_to = |d: &Def, from: Vec3, at: Vec3, reach: f32| -> f32 {
            let straight = from.d2(&at);
            if straight <= reach {
                return 0.0;
            }
            let path = if d.flies { -1 } else { d.path_type };
            let len = *walked
                .borrow_mut()
                .entry(((at.x.to_bits(), at.z.to_bits()), crate::brain::clump(path, from)))
                .or_insert_with(|| self.walk_len(d, from, at));
            crate::brain::est::walk::secs_over(len, straight, reach, d.speed)
        };
        // the hunters another hunt still has a claim on while this raider is weighed, and the raiders weighed so far
        self.time_part("hunt.set", &mut tp);
        let mut aside: Vec<(i32, Vec3, &Def)> = Vec::new();
        let mut done: BTreeSet<i32> = BTreeSet::new();
        for (pass, &(rid, rpos, rd)) in [0, 1].into_iter().flat_map(|p| raiders.iter().map(move |r| (p, r))) {
            let mut tp = std::time::Instant::now();
            free.append(&mut aside);
            done.insert(rid);
            if let Some(&by) = in_fight.get(&rid).filter(|&&by| by != rid) {
                if pass == 0 {
                    said.insert(rid, format!("[ANV-HUNT] f={f} {} #{rid} at ({:.0},{:.0}) in the fight of the hunt on #{by}", rd.name, rpos.x, rpos.z));
                }
                continue;
            }
            // the second pass weighs again only the raiders the first gave a hunt, with their own hunters free again
            if pass == 1 {
                let Some(hs) = given.get(&rid) else { continue };
                free.extend(free0.iter().filter(|x| hs.contains(&x.0)).copied());
            }
            // a hunt weighed again has the first claim on its own hunters (`claimed`): another raider weighed before it
            // takes them only for what came since, worth more than what they hunt; what it doesn't need is free after it
            if pass == 0 {
                let kept: BTreeSet<i32> = claims
                    .iter()
                    .filter(|(e, _)| !done.contains(e))
                    .filter(|(e, &v)| claimed(v, came_since(&packs[&rid], &seen_now, self.army.hunt_saw.get(e).map(|s| &s.1)), one_fight((rid, &packs[&rid]), (**e, &packs[e]))))
                    .map(|(&e, _)| e)
                    .collect();
                let (held, rest): (Vec<_>, Vec<_>) = free.drain(..).partition(|x| was.get(&x.0).is_some_and(|e| kept.contains(e)));
                (aside, free) = (held, rest);
            }
            // Our allies' fighters answer it with ours, as one force from the first look: those free, on this raider already,
            // or posted against its group. Asked only when no set of ours won, and then not again for 10 s, enough stood in
            // reach of 44 of 56 groups on our side and came to 26 (v1a192 to v1a195, 2:00-10:00)
            self.time_part("hunt.claims", &mut tp);
            let group = |e: i32| e == rid || packs.get(&rid).is_some_and(|p| p.iter().any(|x| x.0 == e));
            let mates: Vec<(i32, Vec3, &Def)> = if free.is_empty() || self.world.ally_home.is_empty() {
                Vec::new()
            } else {
                let (mates, theirs) = allied.get_or_init(|| super::team::free_of_allies(g));
                let mine = led.get(&rid);
                mates
                    .iter()
                    .filter(|_| !theirs.contains(&rid))
                    .filter(|m| super::team::answers_to(m.3, group))
                    .filter(|m| !in_call.contains(&m.0) || mine.is_some_and(|l| l.1.contains(&m.0)))
                    .filter_map(|m| self.def(m.1).map(|d| (m.0, m.2, d)))
                    .collect()
            };
            // only who can hurt it hunts it: an anti-air Valiant "won" against a Rover through an aircraft in its pack, and
            // the hunt was to last until 0 damage a second had killed it (v1a110: 1,539 hunts to 15:00 at over 100,000)
            self.time_part("hunt.mates", &mut tp);
            let able_kinds = that_hurt(free.iter().chain(&mates).map(|p| p.2.id), |k| self.def(k).map_or(0.0, |d| self.defs.dps(d, rd)));
            let able: Vec<(i32, Vec3, &Def)> = free.iter().chain(&mates).copied().filter(|p| able_kinds.contains(&p.2.id)).collect();
            self.time_part("hunt.able", &mut tp);
            let _hr = super::econ::TimeOnDrop::new(self, "hunt.raider");
            // their armed units: def, place, reach, speed, how far an unseen one may be from its place, and which
            let armed: Vec<(i32, Vec3, f32, f32, f32, i32)> = self
                .world
                .enemies
                .values()
                .filter_map(|e| {
                    self.def(e.def)
                        .filter(|d| d.is_armed() && (!d.builder || d.commander))
                        .map(|d| (e, d))
                })
                .map(|(e, d)| {
                    let u = if e.los || e.radar {
                        0.0
                    } else {
                        e.uncertainty(&self.defs, f, d.speed)
                    };
                    (d.id, e.pos, d.range_ground, d.speed, u, e.id)
                })
                .collect();
            // ours a hunter's blast can reach at the raider: within the widest blast any hunter here carries
            let blast = free
                .iter()
                .flat_map(|c| c.2.weapons.iter())
                .filter(|w| !w.shield && !w.manual)
                .map(|w| w.aoe)
                .fold(0.0, f32::max);
            let in_blast: Vec<(i32, f32, &Def, f32)> = self
                .world
                .own
                .values()
                .filter_map(|o| self.def(o.def).map(|od| (o, od)))
                .map(|(o, od)| (o.id, o.pos.d2(&rpos), od, if o.hp > 0.0 { o.hp } else { od.health }))
                .filter(|x| x.1 < blast)
                .collect();
            // the armed ones that stand with it, itself among them, by kind: they raze together
            let mates = std::cell::OnceCell::new();
            let mates = || -> &Vec<(i32, f32)> {
                mates.get_or_init(|| {
                    super::econ::merge_kinds(
                        &armed.iter().filter(|a| a.5 == rid || a.1.d2(&rpos) + a.4 <= a.2).map(|a| (a.0, 1.0)).collect::<Vec<_>>(),
                    )
                })
            };
            let many = || mates().iter().map(|x| x.1).sum::<f32>().max(1.0);
            let pack_dps = |od: &Def, own: f32| mates().iter().filter_map(|&(k, n)| self.def(k).map(|d| n * self.defs.dps(d, od))).sum::<f32>().max(own);
            // the buildings it may kill while we close: its time to kill each, the value, where, its dark metal
            let near_all = std::cell::OnceCell::new();
            let near_all = || -> &Vec<(f32, f32, Vec3, f32)> {
                near_all.get_or_init(|| self.world
                .own
                .values()
                .filter_map(|o| self.def(o.def).filter(|od| !od.mobile || od.commander).map(|od| (o, od)))
                .filter_map(|(o, od)| {
                    let dps = self.defs.dps(rd, od);
                    let hp = if o.hp > 0.0 { o.hp } else { od.health };
                    // our commander among them, at its stake (`at_stake`: the game, where its death ends it): it stays at
                    // its work under a raider, and what answers the raider is the army. Counted for its buildings alone,
                    // six Levelers firing on it at (3900,1100) were each left `not worth it: saved=1026 loss=1691` and the
                    // commander died there 28 s later, the game lost at 11:01 (sim gl3 f=19267-19822)
                    // - at the share of the commander the raider takes before the commander kills it (its D-gun counted,
                    // `dps_reach`), as safety prices the commander's own fight (`chose=`): it fires back. At the whole game,
                    // one Reaper read `parts=[862,0,48,406613,..]` and a Leveler `[265,0,6664,672871,..]`, the hunt went at
                    // `us=12422 them=12407` on `saved=139497 loss=8636` (sims shot12 f=27907, shot13 f=25717), and Goliaths
                    // were hunted near even and killed 9,000 metal of ours (sim shot10 f=36817 `saved=19068056`, lost at 22:29)
                    let v = if od.commander {
                        let r_hp = self.world.enemies.get(&rid).map_or(rd.health, |e| self.world.enemy_hp(e, rd));
                        let mine = self.defs.dps_reach(od, rd, 1.0, self.defs.e_ours, self.defs.e_sto_ours, 0.0);
                        let taken = dps * r_hp / mine.max(f32::EPSILON);
                        self.at_stake(g, &stake_eco, od) * (taken / hp.max(f32::EPSILON)).min(1.0)
                    } else {
                        od.value(ev)
                    };
                    // a finished Solar closes under the fire: it lasts longer (`Def::kill_secs`), and makes nothing from the
                    // first hit (metal a second, for `tour_takes`)
                    let shuts = o.done && od.shut.is_some();
                    let dark = if shuts { (-od.upkeep_e).max(0.0) / ev } else { 0.0 };
                    let all = pack_dps(od, dps);
                    let kill = if o.done { od.kill_secs(hp, all) } else { hp / all };
                    (dps > 0.0).then_some((kill, v, o.pos, dark))
                })
                // an ally's building is worth to the team what ours is; its health isn't read, so it counts as whole
                .chain(self.world.ally_bld.values().filter_map(|&(d, at)| {
                    let od = self.def(d)?;
                    let dps = self.defs.dps(rd, od);
                    let dark = if od.shut.is_some() { (-od.upkeep_e).max(0.0) / ev } else { 0.0 };
                    (dps > 0.0).then(|| (od.kill_secs(od.health, pack_dps(od, dps)), od.value(ev), at, dark))
                }))
                .collect())
            };
            // which of them it gets to, left alone: a building in the reach of armed ones of ours that beat it and what goes
            // with it is not taken, hunted or not, as in the lab's forecast raid (`raid_takes`); they fire on what comes
            // into their reach without an order. Read as a tour nothing of ours shoots at, the largest single raider of
            // each two minutes before 8:00 was to take 5,336 of buildings, where all we lost to anyone was 85 in the next
            // two minutes and 926 in the next ten; 8 of ours went to lose 766 for 447 on `saved=695` (sims n27-n33; n27_0
            // f=24967)
            // Asked only where the answer is read: its whole way when a count of ours wins and is priced (`price`), up to the
            // first it takes when no count wins and allies are told where it goes. Walked for every raider looked at, some 50
            // walks each, 74,683 in the worst minute, while of 7,000 raiders 3,800 were `not met`, `no win` or had none of ours
            // free (played: sim pine_q3e61_4)
            let left_alone = |first: bool| -> Vec<(Stop, Vec3)> {
                let _hr = super::econ::TimeOnDrop::new(self, "hunt.raider");
                let near = near_all();
                let guards: Vec<(Vec3, &Def)> = self
                    .world
                    .own
                    .values()
                    .filter(|o| o.done)
                    .filter_map(|o| self.def(o.def).filter(|d| holds_unasked(d)).map(|d| (o.pos, d)))
                    // an ally's turrets stop a raider as ours do
                    .chain(self.world.ally_bld.values().filter_map(|&(d, at)| self.def(d).filter(|d| d.is_armed()).map(|d| (at, d))))
                    .collect();
                let pack = mates();
                raid_stops(
                    near,
                    h,
                    first,
                    |p| self.line_own(rd, p, rpos, rd.range_ground),
                    |p| self.walk_own(rd, p, rpos, rd.range_ground),
                    |q, p| self.line_own(rd, q, p, rd.range_ground),
                    |p| {
                        let there: Vec<&(Vec3, &Def)> = guards.iter().filter(|g| g.0.d2(&p) <= g.1.range_ground).collect();
                        let kinds = super::econ::merge_kinds(&there.iter().map(|g| (g.1.id, 1.0)).collect::<Vec<_>>());
                        let beaten = !there.is_empty()
                            && self.force_of(&kinds, pack).strength() >= self.force_of(pack, &kinds).strength();
                        if beaten { Held::Round } else { Held::Open }
                    },
                )
            };
            let alone = match looked.get(&rid) {
                Some(a) => {
                    drop(_hr);
                    a.clone()
                }
                None => {
                    // prey on their half runs for their base, not for the middle - unless it stands nearer a building of ours than
                    // its home: then it is touring ours, met there as on our half. Read by the half alone, the Incisor
                    // #3437 among our far extractors (4452,5824), nearer their start than ours, was left `not met, runs home
                    // first` and killed eight extractors, a Light Laser Tower frame and a radar there in 80 s (sim gh3
                    // f=33708-35349)
                    // Only whether any is nearer is read: those the line alone puts farther than its home are not walked to, and
                    // the first found nearer ends the asking (`none_nearer`)
                    let abroad = !ours_side(rpos) && {
                        let near = near_all();
                        none_nearer(
                            self.walk_own(rd, rpos, enemy_home, 0.0),
                            near.len(),
                            |i| self.line_own(rd, near[i].2, rpos, rd.range_ground),
                            |i| self.walk_own(rd, near[i].2, rpos, rd.range_ground),
                        )
                    };
                    drop(_hr);
                    // A builder of theirs at the wrecks on our side stands at its work: each wreck in its reach raised (or, one it
                    // can't raise, reclaimed), the seconds it takes there shared with every worker of theirs reaching it, and the
                    // unit or metal it gets. Taken to run home from the moment we set out, 23 Necros raising at (2700,2100) were
                    // each left `not met, runs home first` (f=24817), and 65 Necros raised 142 wrecks into their army, 14 of our
                    // Blitzes and 12 Stouts among them, which then killed our extractors; our army 1,061 against 19,179 at 24:00,
                    // the game lost at 24:55 (sim jj3)
                    let at_work: Vec<(f32, f32)> = if !rd.is_armed() && rd.builder && (rd.can_resurrect || rd.can_reclaim) && !abroad {
                        let mates = raiders
                            .iter()
                            .filter(|r| !r.2.is_armed() && (r.2.can_resurrect || r.2.can_reclaim))
                            .filter(|r| r.1.d2(&rpos) <= r.2.build_distance + rd.build_distance)
                            .count()
                            .max(1) as f32;
                        // (the wrecks as the world read found them: `fight_read`)
                        self.at_work.get(&rid).map_or_else(Vec::new, |w| w.iter().map(|&(s, v)| (s / mates, v)).collect())
                    } else {
                        Vec::new()
                    };
                    // how long it stays about where it is: a raider on our side as long as we let it, a worker there until
                    // its work is done. Prey on their half, and an unarmed one with no work on ours, runs home at once
                    let stays = if rd.is_armed() && !abroad { f32::INFINITY } else { at_work.iter().map(|x| x.0).sum() };
                    let a: std::rc::Rc<Alone> = std::rc::Rc::new((Default::default(), abroad, at_work, stays));
                    looked.insert(rid, a.clone());
                    a
                }
            };
            let (stops, abroad, at_work, stays) = (&alone.0, alone.1, &alone.2, alone.3);
            // the fewest nearest hunters that win, found by halving, as the raid party's (`raid_party`): weighed for every
            // count from one up, each raider every tick was two force values per hunter tried, and most raiders beat
            // every count (v1a12 17:00: `hunt.force` 14,239 calls a minute, an army of 38 at home against theirs). A count
            // whose chase outruns the raider's run home is passed over, and none wins if the most that may chase does not
            let (dx0, dz0) = (enemy_home.x - home.x, enemy_home.z - home.z);
            let span0 = (dx0 * dx0 + dz0 * dz0).sqrt().max(f32::EPSILON);
            let to_mid0 = if abroad {
                rpos.d2(&enemy_home)
            } else {
                (span0 / 2.0 - ((rpos.x - home.x) * dx0 + (rpos.z - home.z) * dz0) / span0).max(0.0)
            };
            type Hunters<'a> = [(i32, Vec3, &'a Def)];
            // The seconds until all `k` are on it. It is met where it is: its hunters go for it and follow it
            // (`chase_unit`), and what is seen of it is where it will be nearest to. Until v1a204 it was met at the
            // building of ours its forecast tour reached next, and its hunters waited there: of the hunters of v1a203 and
            // v1a204 that had walked as long as told, 40% and 52% stood at that place and the raider had come to it in 19%
            // and 11%. Walked over the raiders' true tracks, hunters slower than the raider had it within 500 in a minute
            // in 39% and 17% of their trips to the building against 70% and 59% going for the raider itself, faster ones
            // in 50% and 28% against 87% and 82%. How seldom a long walk catches one is the hunts' own record (`catch_share`)
            // what holds of the first hunters is kept while more are tried (`Firsts`): asked anew for each number tried, some eight
            // a raider, the arrivals and the ways took half the hunt's time (v1a212's T3 to 30:00: 14 of 28 s)
            let firsts: std::cell::RefCell<Firsts> = Default::default();
            let chase = |cands: &Hunters, k: usize| -> Option<f32> {
                let _t = super::econ::TimeOnDrop::new(self, "hunt.chase");
                firsts.borrow_mut().last_there(k, |i| {
                    let p = &cands[i];
                    let walk = walk_to(p.2, p.1, rpos, p.2.range_ground);
                    // along: `to_mid0` is the length of its own run home, as straight as the line it is measured on
                    on_it(walk, p.2.speed, rd.speed, stays, to_mid0 / rd.speed.max(f32::EPSILON))
                })
            };
            // whom the first `k` hunters fight where it is: its pack (`in_pack`), the raider itself always, and
            // every foe we know of whose guns cover their way there (`way_gap`), walking or built, on either half. Only towers
            // on their half were, until v1a150: of the hunts told in v1a145, 147, 148 and 150 the ones whose way passed known
            // foes of twice the hunters' metal lost 86 of 377 units, those with a clear way 169 of 8,003. Until v1a103 every
            // armed one that could have run there by then was counted: a lone Goblin (335) was read as 5,157-9,336, refused
            // 242 times and took six extractors
            let gap: Vec<f32> = armed.iter().map(|a| a.1.d2(&rpos)).collect();
            // each of them by the health it has, as are our hunters below (`stands_for`)
            let whole: Vec<f32> = armed
                .iter()
                .map(|a| self.world.enemies.get(&a.5).zip(self.def(a.0)).map_or(1.0, |(e, d)| stands_for(self.world.enemy_hp(e, d), d.health)))
                .collect();
            let whole = &whole;
            let pack = |cands: &Hunters, k: usize| -> Vec<(i32, f32)> {
                let _t = super::econ::TimeOnDrop::new(self, "hunt.pack");
                let ours = cands[..k].iter().map(|c| c.2.range_ground).sum::<f32>() / k.max(1) as f32;
                // the farthest of them: no way of theirs comes nearer to a foe than its distance from the raider less this one's
                let far = cands[..k].iter().map(|c| c.1.d2(&rpos)).fold(0.0, f32::max);
                let mut firsts = firsts.borrow_mut();
                let of = armed
                    .iter()
                    .zip(&gap)
                    .enumerate()
                    .filter_map(|(n, (&(id, p, reach, speed, u, eid), &now))| {
                        let near = if speed > 0.0 { reach + ours } else { reach };
                        let mut w = if eid == rid { 1.0 } else { in_pack(now, near, u) };
                        // (an elmo more than the rounding of the distances)
                        if w < 1.0 && now - far <= reach + u + 1.0 {
                            w = w.max(in_pack(firsts.way(n, k, |i| seg_dist(p, cands[i].1, rpos)), reach, u));
                        }
                        (w > 0.0).then_some((id, w * whole[n]))
                    })
                    .collect::<Vec<_>>();
                super::econ::merge_kinds(&of)
            };
            // whom that counts, for the log: each kind, those that stand with the raider + those only on a hunter's way
            let who = |hunters: &Hunters| -> String {
                let ours = hunters.iter().map(|c| c.2.range_ground).sum::<f32>() / hunters.len().max(1) as f32;
                let mut of: BTreeMap<i32, (f32, f32)> = BTreeMap::new();
                for (&(id, p, reach, speed, u, eid), &now) in armed.iter().zip(&gap) {
                    let here = if eid == rid { 1.0 } else { in_pack(now, if speed > 0.0 { reach + ours } else { reach }, u) };
                    let way = hunters.iter().map(|c| in_pack(seg_dist(p, c.1, rpos), reach, u)).fold(here, f32::max);
                    if way > 0.0 {
                        let e = of.entry(id).or_default();
                        (e.0, e.1) = (e.0 + here, e.1 + way - here);
                    }
                }
                let of: Vec<String> = of.iter().filter(|x| x.1 .0 + x.1 .1 >= 0.05).filter_map(|(&k, w)| Some(format!("{}:{:.1}+{:.1}", self.def(k)?.name, w.0, w.1))).collect();
                of.join(",")
            };
            // the fight nearest to won of those asked, for the log of a raider left: (us over them, hunters, seconds, us, them)
            let nearest_won = std::cell::Cell::new((0.0f32, 0usize, 0.0f32, 0.0f32, 0.0f32));
            let wins = |cands: &Hunters, k: usize| -> bool {
                let Some(t) = chase(cands, k) else { return false };
                let us = cands[..k].iter().map(|p| (p.2.id, self.world.own.get(&p.0).map_or(1.0, |o| stands_for(o.hp, p.2.health))));
                let us = super::econ::merge_kinds(&us.collect::<Vec<_>>());
                let them = pack(cands, k);
                let (a, b) = fight(&us, &them);
                if a / b.max(f32::EPSILON) > nearest_won.get().0 {
                    nearest_won.set((a / b.max(f32::EPSILON), k, t, a, b));
                }
                a > b
            };
            // the most of a list that are all on it in time: a longer list's slowest is slower and its farthest farther, so
            // what has it in time is the first counts, found by halving
            let reach_k = |cands: &Hunters| -> usize {
                let (mut lo, mut hi) = (0, cands.len());
                while lo < hi {
                    let mid = (lo + hi + 1) / 2;
                    if chase(cands, mid).is_some() {
                        lo = mid;
                    } else {
                        hi = mid - 1;
                    }
                }
                lo
            };
            // The fewest of a list that win, among those on it in time; 0 when none found does (`fewest_that_win`)
            let fewest = |cands: &Hunters, top: usize| -> usize { fewest_that_win(top, |k| wins(cands, k)) };
            // Who may be on it in time, nearest first: any of ours that can hurt it where it stays, only the faster where it
            // runs home (`on_it`). Hunters only from the faster let a lone Incisor #3493 kill a Solar and two frames at our
            // outpost (2360,500) from f=27058 to f=27535 while 69 of 72 free stood by, slower than it (sim ts_v1a35)
            let mut cands: Vec<(i32, Vec3, &Def)> = able.iter().copied().filter(|p| stays > 0.0 || p.2.speed > rd.speed).collect();
            // - and before them those whose way there is clear (`clear_way`): a foe on any hunter's way is fought by the whole hunt,
            // so one picked out of a base under attack brought its besiegers along. Two Grunts (86 metal) were read as 4,763 that way
            // and 11 sent at them, two Titans (27,000 metal) among them; the base one of them left fell (v1a250 37:03). Replayed, the
            // hunts of v1a250's T3 sent 54,460 metal for 79,708, those of v1a249 62,652 for 83,165, as many hunts for no less saved
            let near: BTreeMap<i32, (bool, f32)> = cands
                .iter()
                .map(|c| {
                    let d = c.1.d2(&rpos);
                    let foes = armed.iter().zip(&gap).map(|(a, &now)| (now, a.2, a.4, a.1));
                    (c.0, (!clear_way(d, foes, |p| seg_dist(p, c.1, rpos)), d))
                })
                .collect();
            cands.sort_by(|a, b| near[&a.0].0.cmp(&near[&b.0].0).then(near[&a.0].1.total_cmp(&near[&b.0].1)));
            let choose = |cands: &Hunters| -> (usize, usize) {
                let top = reach_k(cands);
                (fewest(cands, top), top)
            };
            let (mut want, mut top) = choose(&cands);
            // a set with none of ours in it is that ally's to lead, who weighs it too. We answer with what we have alone
            // where it doesn't: a raider it hunts by now isn't among ours (`ally_has`)
            if !with_ours(&cands, want.max(top.min(1)), |u| self.world.own.contains_key(&u)) {
                cands.retain(|p| self.world.own.contains_key(&p.0));
                firsts.take();
                // (the nearest to won was one of the longer list)
                nearest_won.take();
                (want, top) = choose(&cands);
            }
            let cands = &cands[..];
            let mut done = None;
            // what keeps it alone, for the log: nobody free, nobody faster, no chase that ends before it is home, no
            // count that wins, or a fight that costs more than it saves
            let mut why = match () {
                _ if free.is_empty() => format!("no free of {}", self.army.members.len()),
                _ if cands.is_empty() => format!("none that can catch it of {}", free.len()),
                _ if top == 0 => format!("not met, runs home first: gap={:.0} mid={to_mid0:.0}", cands[0].1.d2(&rpos)),
                _ if want == 0 => {
                    let (_, k, t, a, b) = nearest_won.get();
                    format!("no win with {top} of {}: nearest n={k} t={t:.0} us={a:.0} them={b:.0} of=[{}]", free.len(), who(&cands[..k]))
                }
                _ => String::new(),
            };
            // what a hunt by the first `k` of a list comes to: (saved, loss, seconds until all are on it, our strength,
            // theirs), None where it gets away or is not won
            // the parts of the last price, for the hunt's log: the raider, its work, the pack, the buildings it reaches,
            // the spots it denies, and the share caught
            let parts = std::cell::Cell::new([0.0f32; 8]);
            // the loss's parts the same way: the fight, the time away from the body, and our own blasts on ours
            let loss_parts = std::cell::Cell::new([0.0f32; 3]);
            // the part of the time away that is the front's loss, for the log
            let front_part = std::cell::Cell::new(0.0f32);
            // and the posts' it takes hunters from
            let post_part = std::cell::Cell::new(0.0f32);
            // the body these hunters would leave: every free member of ours, those another hunt has a claim on too
            let body: Vec<(i32, f32)> = free.iter().chain(&aside).filter(|x| !self.army.post_rid.contains_key(&x.0)).map(|x| (x.2.id, 1.0)).collect();
            let price = |cands: &Hunters, k: usize| -> Option<(f32, f32, f32, f32, f32)> {
                let _t = super::econ::TimeOnDrop::new(self, "hunt.price");
                let picked = &cands[..k];
                let away_s = std::cell::Cell::new(0.0f32);
                // one entry per kind, as the tower's raid is (`merge_kinds`): force_of weighs each pair of entries, and the
                // hunters and their armed units one by one were 642 force values in one hunt (rs273 Glitters replayed,
                // 14:00: `hunt.force=31/642` ms)
                let us: Vec<(i32, f32)> =
                    super::econ::merge_kinds(&picked.iter().map(|p| (p.2.id, 1.0)).collect::<Vec<_>>());
                // when it is met, where it is now. One that runs home is let be when it is there first: a chase longer than
                // its run catches nothing on ours (rs050: t=689 s after an Instigator, saved=1973 taken over the whole
                // chase; the Flea and a Pawn died at it far from base)
                let at = rpos;
                let t = chase(cands, picked.len())?;
                // what of theirs is in the fight then. (Counting only what reaches the raider while the fight lasts, without
                // those that go along with the raider, was tried: hunts sent rose from 348-707 a game to 1,906-4,871, metal
                // lost by 15:00 from 5,200-7,800 to 10,900-14,400, three of four seeds ended sooner; hk_0..3, ns_0..3)
                let them = pack(cands, picked.len());
                let (a, b) = fight(&us, &them);
                if a <= b {
                    return None;
                }
                let hunters_m: f32 = picked.iter().map(|p| p.2.value(ev)).sum();
                let mut loss = hunters_m * (1.0 - (1.0 - (b / a).powi(2)).sqrt());
                let fight_loss = loss;
                // An absence is paid once: ours by what the front loses without them (`front_less`), an ally's, whose front we
                // don't read, by its time away (`time_away`): its walk to the raider, the fight there and what the hunt adds
                // to its walk to the body's place. Ours paid both until v1a211, where 253 looks of 8:00-22:00 at a group of
                // 2,000 and more on our half that we would have beaten were refused, 1,966 of time away beside 1,260 of
                // front at the median. Paid by neither, 61 of ours (14,791) went at Brutes worth 2,764 (sim jm0 f=30937)
                let t_k0 = rd.health / picked.iter().map(|p| self.defs.dps(p.2, rd)).sum::<f32>().max(f32::EPSILON);
                // The walk back is only what the hunt adds to the walk the hunter owes the body anyway: from the raider
                // to where the body goes, less from where it stands to there (the old `2t`, when the body stands at the
                // hunter). Charged a full walk back whatever the body did, 14 of ours were kept off one Instigator at
                // (579,4590), `not worth it: saved=487 loss=5500 n=14`, while the body was sent at (748,4320) beside it;
                // that Instigator killed 11 of ours from 3:21 to 11:19 (sim seed_od31_1 f=19537)
                let goal = self.army.target;
                let away: Vec<(f32, f32, f32, bool)> = picked
                    .iter()
                    // (one at a post is out of the body already: what it is worth there is that post's, below)
                    .filter(|p| !self.army.post_rid.contains_key(&p.0))
                    .map(|p| {
                        let back = way_back(t, goal.map(|gp| (walk_to(p.2, at, gp, 0.0), walk_to(p.2, p.1, gp, 0.0))));
                        (self.fighter_value(p.2).max(0.0), p.2.value(ev), t + t_k0 + back, self.world.own.contains_key(&p.0))
                    })
                    .collect();
                away_s.set(away.iter().map(|a| a.2).fold(away_s.get(), f32::max));
                let lent: Vec<_> = away.iter().filter(|a| !a.3).map(|a| (a.0, a.1, a.2)).collect();
                loss += time_away(&lent, self.h, record);
                // and what the front loses without them for the longest of those times, as posts and escorts pay it
                // (`front_less`). Uncharged, hunts held 0.46 of the fighters' time to 10:00 at 0.18 of the way to the
                // enemy, and a median of 2 units stood at the line: a hunt was told to bring 332 where the line's best
                // place was told 4,148, and 85 of our constructors died to raiders in six games (v1a188 to v1a194)
                let gone: Vec<i32> = picked.iter().filter(|p| self.world.own.contains_key(&p.0) && !self.army.post_rid.contains_key(&p.0)).map(|p| p.2.id).collect();
                let front = {
                    let _t = super::econ::TimeOnDrop::new(self, "hunt.front");
                    self.front_less(&body, &gone, &front_mix, &them, away_s.get())
                };
                loss += front;
                // and what the posts they are taken from were sent to save, once a post: a lone scout is not worth it
                let posts = {
                    let when = self.army.post_when.borrow();
                    posts_left(picked.iter().filter_map(|p| self.army.post_rid.get(&p.0)), group, |k| when.get(k).map_or(0.0, |w| w.2))
                };
                loss += posts;
                post_part.set(posts);
                // and what their blasts do to ours around the raider until it dies: a blast hurts whatever stands inside
                // it, ours too, at the engine's falloff (rs084: Thunderbird #7077 hunting an Instigator in our base
                // killed our Construction Aircraft #30846 at 3:55)
                let on_raider: f32 = picked.iter().map(|p| self.defs.dps(p.2, rd)).sum();
                let t_k = rd.health / on_raider.max(f32::EPSILON);
                let ff: f32 = in_blast
                    .iter()
                    .filter(|o| !picked.iter().any(|p| p.0 == o.0))
                    .map(|&(_, dist, od, hp)| {
                        let dps: f32 = picked
                            .iter()
                            .flat_map(|p| p.2.weapons.iter())
                            .filter(|w| !w.shield && !w.manual && w.aoe > dist)
                            .map(|w| {
                                w.damages.get(od.armor).copied().unwrap_or(0.0) * w.salvo
                                    / w.reload.max(1.0 / 30.0)
                                    * (w.aoe - dist)
                                    / (w.aoe - dist * w.edge).max(f32::EPSILON)
                            })
                            .sum();
                        od.value(ev) * (dps * t_k / hp.max(f32::EPSILON)).min(1.0)
                    })
                    .sum();
                loss += ff;
                loss_parts.set([fight_loss, loss - fight_loss - ff, ff]);
                front_part.set(front);
                // what it would kill of ours, left alone, from when we have it on: the buildings nearest its path, each its
                // run there plus its hp over the raider's dps against it, over the plans' horizon. What falls before we are
                // on it falls hunted or not; what falls after is what the hunt saves. Priced the other way round - only
                // what it kills while we close - a lone Incisor was worth `saved=139` against `loss=232` and let be (sim
                // hg1 f=17107), then killed three extractors at f=17757-18370 and six in all before f=21973
                // (a constructor dead takes its build power's share of their income with it: `kill_worth`, as the attack
                // weighs it)
                let mut saved = if rd.builder && !rd.is_armed() { self.kill_worth(g, rd, rpos, their_bp) } else { rd.value(ev) };
                let mut pt = [saved, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
                // (and a builder at work, what it would raise or take after we are on it: what it finishes before falls
                // to it hunted or not)
                let mut busy = 0.0;
                for &(s, v) in at_work {
                    busy += s;
                    if busy > t {
                        saved += v;
                        pt[1] += v;
                    }
                }
                // - and every other armed unit of theirs the fight meets there (`them`, the raider's own entry less the
                // raider): a fight we win destroys them all, as the loss above is ours against all of them. Priced as the
                // raider alone against our loss to the whole pack, each of eight Brutes and a Leveler at (4644,2296) read
                // `not worth it: saved=2032 loss=3257 n=16` while 22 Stouts stood by unhurt, and a Construction Vehicle
                // was sent to four builds in 42 s that the pack held, none finished (sim gp1 f=19627, the `unfinished`
                // stop at 10:54; owner, 2026-12-15: "address raids with units instead of running away")
                saved += (them
                    .iter()
                    .filter_map(|&(t, k)| self.def(t).map(|td| k * td.value(ev)))
                    .sum::<f32>()
                    - rd.value(ev))
                .max(0.0);
                pt[2] = saved - pt[0] - pt[1];
                // - of that tour, the part raiders have carried out so far this game (`Razes::share`)
                let stops = stops.get_or_init(|| left_alone(false));
                let whole = tour_takes(stops, 0.0, h);
                tours.borrow_mut().insert(rid, (whole, many()));
                let kept = tour_takes(stops, t, h) * self.army.razes.share(f, whole, many());
                pt[3] = kept;
                // and what it denies by standing there: the spots in its reach make nothing while it stays - our
                // constructors leave them and build none there - for as long again as it has stayed so far (rs108: two
                // Grunts held our constructors off our spots from 6:39 to 13:20, 1784 `leave` lines, extractors 8 -> 1
                // while BARb's went 11 -> 27; a hunt priced only the Grunt and what it killed in the chase - nothing)
                let stay = (f - self.army.came.get(&rid).copied().unwrap_or(f)) as f32 / FPS;
                // Its reach is its range and the run it makes while an extractor goes up, not while we walk to it: with our
                // walk in it, the farther off a raider was the more it was told to deny, 6 a second under 10 s off and 162
                // over a minute off (v1a122-131), and 889 of v1a131's 1,154 hunts over 30 s off paid only by this and the
                // razing, while our bases fell
                let denied = denied_by(&spot_x, rpos, rd.range_ground + rd.speed * mex_secs) * stay;
                saved += denied;
                pt[4] = denied;
                // all of it is saved only if the raider is caught: weighed by how our hunts like this one ended, as near and
                // as strong against theirs (`catch_share`). Priced as caught every time, 63 of the 99 attacking their Moho Mine
                // went after a Mist and a Brute at (5416,1517) on `saved=14425`, the 35 left went home, and that game's
                // hunts ended `raider home` 1,455 times and `raider not met` 330 times against 458 `raider dead` (sim ys2
                // f=39697)
                // One share for them all sent the army after what it never reached: over v1a122-131 raiders under 10 s off
                // died in 141 of 484 chases, those over 30 s off in 337 of 4,039, on more than half of all the hunters' time
                let lp = loss_parts.get();
                let over = a / b.max(f32::EPSILON);
                // one that hits a building of ours is at work there: it is found where it stands, and those with it. The hunts
                // remembered are mostly of raiders that ran, and told 0.11-0.18 of the forty in the growing player's base would
                // be met, so nobody was sent while 58 buildings fell (v1a268, 20:00-21:00)
                let works = hit.get(&rid).is_some_and(|l| f - l <= REDECIDE_FRAMES);
                let shares = met_shares(works, || (catch_share(&self.army.hunt_book, t, over), pack_share(&self.army.hunt_book, t, over, pt[2])));
                // The pack counts at what hunts of packs like it killed of theirs (`pack_share`): at the catch, v1a193's 1,851
                // chases were told 1,016 of pack and raider each and their hunters killed 107 metal
                let (saved, loss) = at_share(saved - pt[2], pt[2], kept, rd.value(ev), lp[0] + lp[2], lp[1], shares);
                (pt[5], pt[6]) = shares;
                parts.set(pt);
                Some((saved, loss, t, a, b))
            };
            // how many go: the count whose fight leaves the most (saved less loss), not the fewest that win. The fewest
            // win by a hair and lose about half of themselves doing it: six Stouts went at two Reapers on `us=2473
            // them=2331`, eight at a Brute beside them on `us=2796 them=2462`, and the Reapers killed six Stouts one hunt
            // at a time while 20 stood in the attack (sim hp1 f=29647-30194, the `unfinished` stop at 16:48 with our
            // builder sent from site to site the pair held). Each one more is one more gun on the raider and less of
            // ours lost to it, as long as what it adds beats what it costs; the gain shrinks as the count grows, so the
            // best count is found by halving on the step from one count to the next
            // the count is for the fight that does happen, so it weighs that fight's whole loss, not its share: at the
            // share the walk would outweigh it and the fewest that win by a hair would go again
            let net = |k: usize| price(cands, k).map_or(f32::NEG_INFINITY, |p| p.0 - loss_parts.get().iter().sum::<f32>());
            // ... what the front loses with each gone is in `net` (`front_less`); the check here before that, whether the rest
            // still beat their whole army, changed 4 of 416 hunters of v1a193 replayed to 22:00
            // The first look sends the fewest where they pay, so the other raiders keep the rest; where they don't, it asks
            // the count worth most before it leaves the raider (`first_sent`)
            let n = match (want, pass) {
                (0, _) => 0,
                (_, 0) => first_sent(want, top, || price(cands, want).is_some_and(|p| p.0 > p.1), net),
                _ => hunters_sent(want, top, net),
            };
            if let Some((saved, loss, t, a, b)) = (n > 0).then(|| price(cands, n)).flatten() {
                if saved <= loss {
                    let lp = loss_parts.get();
                    why = format!(
                        "not worth it: saved={saved:.0} loss={loss:.0} n={n} t={t:.0} us={a:.0} them={b:.0} loss_parts=[fight={:.0} away={:.0} blast={:.0} front={:.0} posts={:.0}] parts={:?}",
                        lp[0], lp[1], lp[2], front_part.get(), post_part.get(), parts.get()
                    );
                } else {
                    done = Some((
                        cands[..n].iter().map(|p| p.0).collect::<Vec<i32>>(),
                        saved,
                        loss,
                        t,
                        a,
                        b,
                        f + (t * FPS) as i32,
                    ));
                }
            }
            if let Some((mut hs, saved, loss, t, a, b, due)) = done {
                led.remove(&rid);
                let (mine, called): (Vec<i32>, Vec<i32>) = hs.iter().partition(|h| self.world.own.contains_key(h));
                if !called.is_empty() {
                    notes.push(format!(
                        "[ANV-TEAM] f={f} joint #{rid} {} at ({:.0},{:.0}) ours={} called={} us={a:.0} them={b:.0} saved={saved:.0} loss={loss:.0} t={t:.0}",
                        rd.name, rpos.x, rpos.z, mine.len(), called.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",")
                    ));
                    in_call.extend(called.iter().copied());
                    led.insert(rid, (Some((rpos, due)), called));
                    hs = mine;
                }
                // the second pass's count replaces the first's
                dues.retain(|m| m.0 != rid);
                new.retain(|x| x.1 != rid);
                dues.push((rid, due));
                told.insert(rid, Hunted { secs: t, over: a / b.max(f32::EPSILON), pack: parts.get()[2], ..Default::default() });
                // (with the posts' part left in: a post takes back whom it is worth more than, `called_off`, and would at once
                // take whom a hunt paid it for)
                gains.insert(rid, saved - loss + post_part.get());
                said.insert(rid, format!(
                    "[ANV-HUNT] f={f} {} #{rid} at ({:.0},{:.0}) n={} saved={saved:.0} loss={loss:.0} t={t:.0} us={a:.0} them={b:.0} stayed={:.0} met={:.0},{:.0} caught={:.0}/{:.0} razed={:.0}/{:.0} parts={:?} of=[{}]",
                    rd.name, rpos.x, rpos.z, hs.len(), (f - self.army.came.get(&rid).copied().unwrap_or(f)) as f32 / FPS, rpos.x, rpos.z,
                    self.army.hunt_book.iter().filter(|x| x.caught).count(), self.army.hunt_book.len(),
                    self.army.razes.came, self.army.razes.told_by(f), parts.get().map(|x| (x * 100.0).round() / 100.0),
                    who(&cands.iter().copied().filter(|c| hs.contains(&c.0)).collect::<Vec<_>>())
                ));
                // the forecast: what dies of theirs is the raider and its pack (`pt[0]`, `pt[2]`), what dies of ours `loss`,
                // each at the hunts' measured share (`pt[5]`, `pt[6]`); the rest of `saved` is what of ours it keeps standing
                if let Some(&key) = hs.first() {
                    let pt = parts.get();
                    let ps: Vec<Vec3> = hs.iter().filter_map(|h| self.world.own.get(h).map(|o| o.pos)).collect();
                    let c = ps.iter().fold(Vec3::default(), |s, p| s.add(p)).scale(1.0 / ps.len().max(1) as f32);
                    let killed = pt[0] * pt[5] + pt[2] * pt[6];
                    fc_said.insert(rid, [
                        format!(
                            "[ANV-STANCE] f={f} squad=#{key} n={} at=({:.0},{:.0}) hunt to=({:.0},{:.0}) #{rid} rate=0.0 gain={:.0} walk={:.0}s fight=0s ours={a:.0} theirs={b:.0} lost={:.0} killed={:.0} saved={:.0}",
                            hs.len(), c.x, c.z, rpos.x, rpos.z, saved - loss, t.max(0.0), loss.max(0.0), killed.max(0.0), (saved - killed).max(0.0)
                        ),
                        format!("[ANV-SENT] f={f} squad=#{key} members={}", hs.iter().map(|h| h.to_string()).collect::<Vec<_>>().join(",")),
                    ]);
                }
                free.retain(|x| !hs.contains(&x.0));
                new.extend(hs.iter().map(|&h| (h, rid)));
                let (n, sum) = (free0.iter().filter(|x| hs.contains(&x.0))).fold((0.0, 0.0), |(n, s), x| (n + 1.0, s + x.2.range_ground));
                let ours = sum / f32::max(n, 1.0);
                let from: Vec<Vec3> = free0.iter().filter(|x| hs.contains(&x.0)).map(|x| x.1).collect();
                against.insert(rid, counted(armed.iter().flat_map(|&(_, p, reach, speed, u, eid)| {
                    // at the raider, or passed on the way there, as `pack` counts them
                    [
                        (eid, p.d2(&rpos), if speed > 0.0 { reach + ours } else { reach }, u),
                        (eid, way_gap(p, from.iter().copied(), rpos), reach, u),
                    ]
                })));
                given.insert(rid, hs);
                // the pack in this fight: answered by this hunt (a second pass's count replaces the first's). A pack is
                // the ones that fight beside the raider, each within its own reach of it now: what could
                // walk there in time goes where it raids. Taken as
                // answered, Grunts at (2024,926) and a Blitz at (1498,3598) were left `in the fight of the hunt on #4074`,
                // met at (1856,1712), and walked through our base unhunted: the builders' frames there read lost, each
                // re-picked, and three of five games stopped on `unfinished` (sim jl3 f=24757-26226, jl0, jl2)
                in_fight.retain(|_, by| *by != rid);
                for &(_, p, reach, _, u, eid) in &armed {
                    if p.d2(&rpos) <= reach + u {
                        in_fight.entry(eid).or_insert(rid);
                    }
                }
                // and the workers of theirs beside it, under the hunters' guns where they meet it: shot in the same fight
                // (23 Necros at one field, sim jj3 f=24817)
                let gun = free0.iter().filter(|x| given.get(&rid).is_some_and(|hs| hs.contains(&x.0))).map(|x| x.2.range_ground).fold(0.0, f32::max);
                for &(eid, p, ed) in &raiders {
                    if !ed.is_armed() && ed.builder && p.d2(&rpos) <= gun {
                        in_fight.entry(eid).or_insert(rid);
                    }
                }
            } else if let Some(hs) = given.get(&rid).filter(|_| pass == 1) {
                // none better found: the first pass's hunters keep it
                free.retain(|x| !hs.contains(&x.0));
            } else {
                let v = self.world.enemies.get(&rid).map_or(Vec3::default(), |e| e.vel);
                if rd.is_armed() && (free.is_empty() || top > 0 && want == 0) && ours_come(rpos, v, self.reach_of(rd.id)) {
                    if let Some(to) = left_alone(true).last().filter(|s| s.0 .4 == Held::Open).map(|s| s.1) {
                        let who = super::remarks::Raider { id: rid, pos: rpos, reach: self.world.reach(rid, rd) + rd.speed * (2 * super::SLOW) as f32 / FPS, to };
                        beyond.push((who, rd.id));
                    }
                }
                said.insert(rid, format!("[ANV-HUNT] f={f} left {} #{rid} at ({:.0},{:.0}) {why}", rd.name, rpos.x, rpos.z));
                fc_said.remove(&rid);
            }
        }
        self.time_part("hunt.weigh", &mut tp);
        notes.extend(raiders.iter().filter_map(|r| said.remove(&r.0)));
        notes.extend(raiders.iter().filter_map(|r| fc_said.remove(&r.0)).flatten());
        let weighed: BTreeSet<i32> = raiders.iter().map(|r| r.0).collect();
        drop(raiders);
        for n in notes {
            g.log(&n);
        }
        // help asked of allies for the raids left with no answer; one met in another raider's hunt has its answer
        self.time_part("hunt.log", &mut tp);
        beyond.retain(|b| !in_fight.contains_key(&b.0.id));
        self.ask_help(g, &beyond, |id| {
            let (e, d) = self.world.enemies.get(&id).and_then(|e| self.def(e.def).map(|d| (e, d)))?;
            let reach = self.world.reach(id, d);
            (come(e.pos, e.vel, reach) || ours_side(e.pos)).then(|| (e.pos, reach + d.speed * (2 * super::SLOW) as f32 / FPS))
        });
        // a hunter taken from the body that a jammer walked with: the jammer goes back to the body (`jams_join`)
        self.time_part("hunt.help", &mut tp);
        if new.iter().any(|(h, _)| self.army.jam_to.values().any(|t| t.0 == *h)) {
            self.due.push(super::Due::Jams);
        }
        for (_, e) in &new {
            let met = against.get(e).into_iter().flatten();
            let secs = told.get(e).map_or(0.0, |t| t.secs);
            self.army.hunt_saw.insert(*e, (f, seen_now.iter().chain(met).copied().collect(), secs));
        }
        // what goes to an ally's help, told once a raider: whom, with how many (`tools/help_close.py` closes it)
        for e in new.iter().map(|x| x.1).filter(|e| at_ally.contains(e) && !was.values().any(|w| w == e)).collect::<BTreeSet<i32>>() {
            if let Some(x) = self.world.enemies.get(&e) {
                g.log(&format!(
                    "[ANV-TEAM] f={f} help #{e} {} at ({:.0},{:.0}) n={}",
                    self.def(x.def).map_or("?", |d| &d.name), x.pos.x, x.pos.z, new.iter().filter(|n| n.1 == e).count()
                ));
            }
        }
        // a hunter newly sent is this hunt's only once claimed, as a goal's are: an ally's goal that took one of them in this same
        // moment has it, and is going already; without it the hunt isn't the one that was weighed
        let taken = hunts_taken(&new, &was, |us| self.world.ally_home.is_empty() || self.takes(g, us));
        for e in &taken {
            g.log(&format!("[ANV-HUNT] f={f} claimed #{e}: an ally's goal took some of its hunters first"));
        }
        new.retain(|n| !taken.contains(&n.1));
        self.army.hunt.extend(new);
        // The hunters this round gave nothing stay on their raider while they still beat all that is there (`stays_on`): a
        // hunt ends with its raider dead or gone, its hunters beaten, or better work for them. Let go because the rest of
        // the chase read `not worth it`, 71 of the 94 whose hunt far news had opened got nothing instead (v1a202 and
        // v1a203 replayed, teams 0 and 2, to 16:00). The larger raid comes first all the same: it was weighed above with
        // these hunters free
        self.time_part("hunt.new", &mut tp);
        let stay: BTreeMap<i32, i32> = stays_on(&was, &self.army.hunt, |us, e| {
            self.beats_there(us, e, seen_now.iter().chain(self.army.hunt_saw.get(&e).into_iter().flat_map(|s| &s.1)))
        });
        // it keeps its call to allies, when it is due and what it was told to take, and what is seen now is no news to it
        self.time_part("hunt.stay", &mut tp);
        let on: BTreeSet<i32> = stay.values().copied().collect();
        let weighed: BTreeSet<i32> = weighed.difference(&on).copied().collect();
        for e in &on {
            if let Some(s) = self.army.hunt_saw.get_mut(e) {
                s.0 = f;
                s.1.extend(seen_now.iter());
            }
            g.log(&format!("[ANV-HUNT] f={f} stay n={} on #{e} ({})", stay.values().filter(|r| *r == e).count(), let_go.get(e).map_or("", |w| w)));
        }
        self.army.hunt.extend(stay);
        self.army.hunt_gain.extend(gains);
        let hunted_now: BTreeSet<i32> = self.army.hunt.values().copied().collect();
        self.army.hunt_gain.retain(|e, _| hunted_now.contains(e));
        super::team::hunting(g, self.army.hunt.values().copied().collect());
        // the calls of the raiders weighed now replace theirs of before; one whose hunt is over calls nobody
        self.army.led.retain(|e, _| !weighed.contains(e));
        self.army.led.extend(led);
        let on = hunted_by_own(&self.army.hunt, &self.army.joined);
        self.army.led.retain(|e, _| on.contains(e));
        {
            let on: BTreeSet<i32> = self.army.hunt.values().copied().collect();
            self.army.hunt_saw.retain(|e, _| on.contains(e));
        }
        // a raider no hunter is on any more goes into the book by its fate: caught if it died, escaped if it went home or
        // out of sight; one newly hunted is entered at the walk and strength it was told at. One still in sight on our ground has no fate yet:
        // its hunt was dropped by this round's weighing (`not worth it`, its hunters given elsewhere), not outrun, and it
        // waits in `hunted` for one. Booked as escaped, every hunt the round let go lowered the share caught, which made
        // the next hunt worth less and let go again: 1,264 caught of 8,384 hunted (15%), so 14-25 hunters on Raiders and
        // Reapers at (3900,2400) read `not worth it: saved=838 loss=1937`, while those raiders turned a Construction
        // Vehicle from four builds in 39 s, none finished (sim shot23 f=28327-29348, the `unfinished` stop at 16:18)
        {
            for (rid, (whole, many)) in tours.into_inner() {
                self.army.razes.tell(rid, f, whole, h, many);
            }
            let on: BTreeSet<i32> = self.army.hunt.values().copied().collect();
            let ended: Vec<i32> = self
                .army
                .hunted
                .iter()
                .filter(|(e, _)| !on.contains(e))
                .filter(|(e, _)| !self.world.enemies.get(e).is_some_and(|x| (x.los || x.radar) && held(x.pos)))
                .map(|(&e, _)| e)
                .collect();
            for e in ended {
                let Some(h) = self.army.hunted.remove(&e) else { continue };
                if self.army.hunt_book.len() == HUNT_BOOK {
                    self.army.hunt_book.pop_front();
                }
                self.army.hunt_book.push_back(h);
            }
            // an ally's hunt we joined is booked by the ally, whose forecast it is
            for e in on.into_iter().filter(|e| !self.army.joined.values().any(|j| j == e)) {
                if let (false, Some(&at)) = (self.army.hunted.contains_key(&e), told.get(&e)) {
                    self.army.hunted.insert(e, at);
                }
            }
        }
        // when a raider is due is kept while a hunter is on it, told anew where the raider was weighed again; a hunter's
        // guard while it is still a hunter, so one given the same raider again is not told again (`hunt_wait`)
        {
            let on: BTreeSet<i32> = self.army.hunt.values().copied().collect();
            self.army.hunt_due.retain(|e, _| on.contains(e) && !weighed.contains(e));
            self.army.hunt_due.extend(dues);
            for (u, e) in &self.army.joined {
                match self.army.called.get(u).and_then(|c| c.1) {
                    Some((_, until)) => self.army.hunt_due.insert(*e, until),
                    None => self.army.hunt_due.remove(e),
                };
            }
            let hunters: BTreeSet<i32> = self.army.hunt.keys().copied().collect();
            self.army.hunt_guard.retain(|u, _| hunters.contains(u));
            self.army.hunt_goes.retain(|u, _| hunters.contains(u));
        }
        // a hunter the round gave another raider, or none, says so
        self.time_part("hunt.tidy", &mut tp);
        for (u, e) in &was {
            let why = let_go.get(e).map_or("", |w| w.as_str());
            match self.army.hunt.get(u) {
                Some(n) if n == e => {}
                Some(n) => g.log(&format!("[ANV-HUNT] f={f} end #{u} on #{e} weighed again ({why}): now on #{n}")),
                None => g.log(&format!("[ANV-HUNT] f={f} end #{u} on #{e} weighed again ({why}): none")),
            }
        }
        // the chase: each hunter is told once to attack its raider, as a player clicks a unit onto a foe, and the order
        // follows it while it is in sight or on radar, which is as long as the hunt lasts (`chase_unit`). Walked to where
        // the raider stood, each was sent again every 120 frames as the raider ran on: sim idle20 f=15277-15997, the Pawns
        // #2211, #2400 and #2477 after the Grunt #1904 from (2071,1508) to (3784,2101) in seven moves, the churn stop at
        // 8:53
        // the hunters the chase commands now: one in contact is micro's till it ends (`Brain::commander`; sim chain6
        // f=13447: a Rover moved by the chase while micro held it)
        let hunts: Vec<(i32, i32)> =
            self.army.hunt.iter().map(|(u, e)| (*u, *e)).filter(|&(u, _)| self.commander(u) == "hunt").collect();
        // A hunter goes for the raider itself, faster or slower than it (`chase`, above, with what waiting at our next
        // building brought). Two Stouts (speed 75) once trailed an Incisor (85) by 230-300 for 50 s while it killed three
        // extractors (sim hg1 f=17407-18907): one such hunt, which the hunts' record weighs with all others
        // A raider with armed company of theirs at it is met in a fight, not run down, and the hunt is priced as all its
        // hunters there at once (`price`, the last one's arrival). Each sent from where it stood, they came in one by one:
        // 16 Blitzes sent at the Construction Bot #1722 on `us=4949 them=4792`, four reached the five Thugs and five
        // Storms with it at f=17760 and died within 4 s while the rest stood 650-700 off, and the six that went in at
        // f=18000 died too, no Thug killed (sim ht0 f=17197-18150). As the raid party gathers (`raid_gather`), each
        // hunter of such a raider stands till the one with the longest walk is as near it, and all go in at once
        // - near the foe only (`go_in_together`): farther off than an order stands it walks on. Told to from anywhere, the front of
        // 85 hunters 18 s from their raider turned back round its own tail: a body of 30-95 stood at (1350-1830,1780-2460)
        // for two minutes while T2's and T3's bases fell 10-36 s away (v1a139 T1 f=49500-52900)
        let tick = (2 * super::SLOW) as f32 / FPS;
        self.time_part("hunt.was", &mut tp);
        let mut with: BTreeMap<i32, f32> = BTreeMap::new();
        let mut told_on: Vec<[f64; ON_ROW]> = Vec::new();
        {
            let mut by_e: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
            for &(u, e) in &hunts {
                by_e.entry(e).or_default().push(u);
            }
            // (one of ours alone waits too where allies hunt the same)
            let shared = |e: i32| {
                self.army.led.contains_key(&e) || self.army.joined.values().any(|&j| j == e) || self.army.ally_on.iter().any(|x| x.0 == e)
            };
            // (in a fight already going on nobody waits for the last: who came to it is who wins it, `into_fights`)
            for (e, us) in by_e.into_iter().filter(|x| (x.1.len() > 1 || shared(x.0)) && !self.army.fought.contains(&x.0)) {
                let Some(rp) = self.world.enemies.get(&e).filter(|x| x.los || x.radar).map(|x| x.pos) else { continue };
                let company = self.world.enemies.values().any(|o| {
                    o.id != e
                        && (o.los || o.radar)
                        && self.def(o.def).is_some_and(|d| d.is_armed() && o.pos.d2(&rp) <= self.world.reach(o.id, d) + d.speed * tick)
                });
                // - and so is one alone that kills each hunter before that hunter alone kills it: a heavy is company
                // enough. One Goliath #4263 (10,000 hp, reach 650) hunted by 20-24 of ours, `saved=4162 loss=2350`, met them
                // as each came, a Blitz, then two Stumpies, then five, then seven with Janus, and killed 21 and our
                // commander (sim seed_od21_1 f=33120-36540, the game lost at 20:18; seed_od21_2 the same at 27:46)
                let lone = !company
                    && self.world.enemies.get(&e).and_then(|x| self.def(x.def).map(|ed| (x, ed))).is_some_and(|(x, ed)| {
                        let hp = self.world.enemy_hp(x, ed);
                        us.iter().filter_map(|u| self.world.own.get(u).and_then(|o| self.def(o.def))).any(|ud| {
                            hp * self.defs.dps(ed, ud) > ud.health * self.defs.dps(ud, ed)
                        })
                    });
                if !company && !lone {
                    continue;
                }
                let left = |u: i32| {
                    self.world.own.get(&u).map_or(0.0, |o| self.def(o.def).map_or(0.0, |d| self.walk_own(d, o.pos, rp, d.range_ground)))
                };
                let walks: Vec<(i32, f32)> = us.iter().map(|&u| (u, left(u))).collect();
                // how far from the raider the farthest of its fight fires: a hunter nearer than that is shot at
                let brink = self
                    .world
                    .enemies
                    .values()
                    .filter(|o| o.los || o.radar)
                    .filter_map(|o| self.def(o.def).filter(|d| d.is_armed()).map(|d| (o.pos.d2(&rp), self.world.reach(o.id, d), d.speed * tick)))
                    .filter(|&(gap, reach, step)| gap <= reach + step)
                    .fold(0.0f32, |m, (gap, reach, _)| m.max(gap + reach));
                let far: Vec<Hunter> = walks
                    .iter()
                    .filter_map(|&(u, left)| {
                        let d = self.world.own.get(&u).and_then(|o| self.def(o.def))?;
                        // along: `left` is its walk over the ground to its own range; where they outreach it, the end of
                        // that walk is under fire
                        let secs = left - (brink - d.range_ground).max(0.0) / d.speed.max(1.0);
                        Some(Hunter { id: u, left, secs, held: self.army.hunt_guard.contains_key(&u) && self.order_stands(g, u) })
                    })
                    .collect();
                // told to our allies, whose hunters of this raider wait by the same rule beside ours
                told_on.extend(far.iter().map(|h| h.row(e)));
                // One hunt whoever's its hunters are: with each player waiting for the last of its own alone, 37-39% of a hunt
                // joined with allies were there when its first met the foe, 62-83% of one player's own (v1a231, 232 and 234),
                // while its odds count them all; 41-48% of the fighters lost from 5:00 to 20:00 fell on such hunts
                let all: Vec<Hunter> = far.into_iter().chain(self.army.ally_on.iter().filter(|x| x.0 == e).map(|x| x.1)).collect();
                with.extend(go_in_together(&all, REDECIDE_FRAMES as f32 / FPS, tick).into_iter().filter(|x| us.contains(&x.0)));
            }
        }
        super::team::hunters_on(g, told_on);
        self.time_part("hunt.gather", &mut tp);
        for (u, e) in hunts {
            if let Some(&wait) = with.get(&u) {
                self.hunt_stand(g, u, f.saturating_add((wait * FPS) as i32));
                continue;
            }
            self.army.hunt_goes.remove(&u);
            let seen = self.world.enemies.get(&e).is_some_and(|x| x.los || x.radar);
            // unseen but heard this slow update at our building (`on_damaged`): its place is known to within the hunter's
            // reach, so the hunter goes there, as a player sends the detachment to the alert (sim hc2: #1344 killed four
            // buildings in the dark while its hunters guarded the forecast meeting far off)
            let heard = self.world.enemies.get(&e).filter(|x| !x.los && !x.radar).filter(|x| {
                self.world.own.get(&u).and_then(|o| self.def(o.def)).is_some_and(|d| x.uncertainty(&self.defs, f, d.speed) <= d.range_ground)
            }).map(|x| x.pos);
            // - unless it stands there already: the alert's place is the last one heard, and walked to it the hunter had no
            // order left while the raider stayed unseen. The Thunder #4346 walked to (3778,4299) after the Incisor #1218 and
            // stood there with no order from f=32950 (sim gk3, the idle stop at 18:22)
            let here = self.world.own.get(&u).map(|o| o.pos);
            let heard = heard.filter(|p| {
                here.zip(self.world.own.get(&u).and_then(|o| self.def(o.def)))
                    .is_none_or(|(h, d)| h.d2(p) > d.range_ground.max(d.speed * (2 * super::SLOW) as f32 / FPS))
            });
            // out of sight, it waits on a guard of the building of ours nearest to where the raider was last seen, until it
            // shows again or the hunt ends: what a raider comes for is our buildings. One order that stands while it waits
            // and fights what comes there: walked to a place, the Blitz #1469 stood with no order at (1948,1880) from
            // f=9030 (sim hm1, the idle stop at 5:04). (One on an ally's hunt walks there: ours nearest is another base)
            let lost_at = self.world.enemies.get(&e).map(|x| x.pos);
            let near_own = |at: Vec3| {
                self.world
                    .own
                    .values()
                    .filter(|o| self.def(o.def).is_some_and(|d| !d.mobile))
                    .map(|o| (o.id, o.pos.d2(&at)))
                    .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
                    .map(|x| x.0)
            };
            match hunter_goes(seen, heard.is_some(), self.army.joined.contains_key(&u)) {
                Goes::Raider => {
                    self.chase_unit(g, u, e, "hunt");
                }
                Goes::Heard | Goes::There => {
                    if let Some(at) = heard.or(lost_at) {
                        self.army_move(g, u, at, "hunt");
                    }
                }
                Goes::Guard => {
                    if let Some(b) = lost_at.or(here).and_then(near_own) {
                        self.hunt_wait(g, u, b);
                    }
                }
            }
        }
        self.time_part("hunt.go", &mut tp);
    }

    /// Asks allies for help against each raid among `beyond` not told of yet (`Remarks::raids`; `on_ours` says which of
    /// those told of are still on our side): who comes, for what of ours, and where. The hunt weighed it and has no answer,
    /// so an ally's units are the only ones left to give it; in a game without human allies it is in the log alone
    fn ask_help(&self, g: &Game, beyond: &[(super::remarks::Raider, i32)], on_ours: impl Fn(i32) -> Option<(Vec3, f32)>) {
        let left: Vec<super::remarks::Raider> = beyond.iter().map(|b| b.0).collect();
        let raids = self.remarks.borrow_mut().raids(&left, on_ours);
        for raid in raids {
            let who = super::remarks::units(raid.iter().filter_map(|&i| self.def(beyond[i].1)).map(|d| d.human.as_str()));
            let at = left[raid[0]].to;
            let ours = self
                .world
                .own
                .values()
                .filter_map(|o| self.def(o.def).filter(|d| !d.mobile || d.commander).map(|d| (o.pos.d2(&at), o.id, d)))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
                .map_or("base", |x| super::remarks::called(x.2));
            let line = super::remarks::help(&who, ours, &super::remarks::place(at, g.map_size()));
            self.chat(g, g.frame, crate::game::Hear::Allies, &line);
        }
    }

    /// The raid's legs on ground every member stands on: a leg its members can't stand on (a slope, water: the ground read
    /// once) is walked back toward the leg before it, a square at a time, to the first all of them stand on, and dropped
    /// when there is none; the last, the spot raided, is kept as it is (the party is there once in its reach).
    /// Set beside a tower by geometry alone, the leg (5664,768) lay where no Stumpy could stand; each walk there ended short and idle, and the party's gather sent #2673 there again, 13 orders in 1,433 frames (sim
    /// gate, the churn stop at f=27120). The army's places have had the same rule since #145
    fn legs_on_ground(&self, from: Vec3, path: Vec<Vec3>, defs: &[i32]) -> Vec<Vec3> {
        let Some(gr) = self.ground.get() else { return path };
        let pts: Vec<i32> = defs.iter().filter_map(|&d| self.def(d)).filter(|d| !d.flies).map(|d| d.path_type).collect();
        let ok = |p: Vec3| gr.on_map(p) && pts.iter().all(|&pt| gr.stands_at(pt, p) != Some(false));
        let mut out = Vec::with_capacity(path.len());
        let mut a = from;
        let n = path.len();
        for (i, p) in path.into_iter().enumerate() {
            if i + 1 == n {
                out.push(p);
                break;
            }
            let steps = (a.d2(&p) / super::ground::SQ).ceil().max(1.0) as usize;
            let got = (0..steps).map(|k| {
                let r = 1.0 - k as f32 / steps as f32;
                Vec3 { x: a.x + (p.x - a.x) * r, y: p.y, z: a.z + (p.z - a.z) * r }
            }).find(|&q| ok(q));
            if let Some(q) = got {
                out.push(q);
                a = q;
            }
        }
        out
    }

    /// Whether party member `u` was told to walk to `p`, or to a place from which it covers the same ground (its reach, as
    /// `army_move` reads it): the last place it was given, so a member whose order was held is known from one that got it
    fn raid_told(&self, u: i32, p: Vec3) -> bool {
        let reach = self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.range_ground.max(d.radius));
        let p = self.line_place(u, p);
        self.army.moved_at.get(&u).is_some_and(|m| m.1.d2(&p) <= reach)
    }

    /// Where member `u` stands for the party's stop at `p`: its own place in the line there (`drag_line`), the stop where it has none
    fn line_place(&self, u: i32, p: Vec3) -> Vec3 {
        let here = self.army.raid_leg.is_some_and(|l| l.d2(&p) <= f32::EPSILON);
        self.army.raid_line.get(&u).filter(|_| here).map_or(p, |x| p.add(x))
    }

    /// The places of the party's line at its last stop `leg`, each drawn in by halves until its unit can walk there from the stop
    fn raid_lines_up(&self, leg: Vec3) -> BTreeMap<i32, Vec3> {
        let ours = self.army.raid.keys().filter_map(|u| self.world.own.get(u)).map(|o| (o.id, o.def, o.pos));
        let all = ours.chain(self.army.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1)));
        let us: Vec<(i32, Vec3, f32, f32)> = all
            .filter_map(|(u, k, at)| self.def(k).filter(|d| d.is_armed() && !d.flies).map(|d| (u, at, d.range_ground, d.radius)))
            .collect();
        let kind = |u: i32| self.world.own.get(&u).map(|o| o.def).or_else(|| self.army.raid_allies.get(&u).map(|a| a.0));
        drag_line(&us, leg, self.army.raid_at, self.their_blast())
            .into_iter()
            .filter_map(|(u, mut x)| {
                let d = self.def(kind(u)?)?;
                // (a way twice the line is round something)
                while x.d2(&Vec3::default()) > d.radius {
                    if self.walk_own(d, leg, leg.add(&x), 0.0) * d.speed <= 2.0 * x.d2(&Vec3::default()) {
                        return Some((u, x));
                    }
                    x = x.scale(0.5);
                }
                None
            })
            .collect()
    }

    /// The party's next leg (`None`: the building itself), and the frame by which the slowest of it, ours and our allies',
    /// is there by its own walk over the ground from where it stands now (`longest_walk`)
    fn raid_leg_to(&mut self, f: i32, leg: Option<Vec3>) {
        let to = leg.unwrap_or(self.army.raid_at);
        self.army.raid_leg = leg;
        // side by side at the last stop before the building, not on the way: a line doesn't pass a narrow
        self.army.raid_line = leg.filter(|_| self.army.raid_legs.is_empty()).map_or_else(Default::default, |l| self.raid_lines_up(l));
        let ours = self.army.raid.keys().filter_map(|u| self.world.own.get(u)).map(|o| (o.id, o.def, o.pos));
        let walks: Vec<(i32, f32)> = ours
            .chain(self.army.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1)))
            .filter_map(|(u, def, at)| Some((u, self.walk_own(self.def(def)?, at, self.line_place(u, to), 0.0))))
            .collect();
        let secs = longest_walk(walks.iter().map(|w| w.1));
        // at the building itself nobody is held back: there the line goes in as it stands
        self.army.raid_goes = if leg.is_some() { sets_off(f, &walks) } else { BTreeMap::new() };
        self.army.raid_span = secs;
        self.army.raid_until = f.saturating_add((secs * FPS) as i32);
        self.army.raid_met = false;
    }

    /// Sends a party's member on its way to the stop `p`, to its own place where the party has a line there. Each walks by itself and
    /// sets off so that all come at once (`raid_goes`). They guarded the slowest to take its speed, which made them a tail behind it that
    /// had a foe in gun range at 18-31 % of the looks with one near, against 29-39 % on a move (v1a265-268; owner: "of course they
    /// fight the least because they are just a tail behind other units, useless")
    #[track_caller]
    fn raid_walk(&mut self, g: &mut Game, u: i32, p: Vec3) -> bool {
        let own = self.world.own.get(&u).and_then(|o| Some((o.pos, self.def(o.def)?.range_ground)));
        let lined = self.army.raid_line.contains_key(&u);
        let p = self.line_place(u, p);
        self.army_move(g, u, own.filter(|_| !lined).map_or(p, |(at, reach)| stands_off(at, p, reach)), "raid")
    }

    /// Who joins a `party` about to turn back at `c`, with `ahead` still to walk to a goal of `worth`: the fewest of the free fighters,
    /// the body's and our allies', soonest there first, with whom it isn't beaten (`turns_back`) by the `foes` it meets, those
    /// who come while it waits counted. Only who is there before the party would be at its goal: a longer wait is a new attack.
    /// None where all of them together lose too
    fn joiners(
        &self,
        g: &Game,
        party: &[(i32, Vec3, i32, f32)],
        c: Vec3,
        ahead: &[(Vec3, Vec3)],
        worth: f32,
        foes: impl Fn(f32) -> Vec<(i32, f32)>,
    ) -> Option<Vec<(i32, i32, Vec3, f32)>> {
        let slow = party.iter().filter_map(|m| self.def(m.2)).map(|d| d.speed).fold(f32::INFINITY, f32::min);
        // along: the legs of the party's own walk, each found over the ground, so nearly straight
        let span = ahead.iter().map(|l| l.0.d2(&l.1)).sum::<f32>() / slow.max(f32::EPSILON);
        let asked = super::team::called_to_goals(g);
        let lent = super::team::free_of_allies(g).0.into_iter().filter(|r| super::team::comes_free(r.3)).map(|r| (r.0, r.1, r.2));
        let near: Vec<((i32, i32, Vec3), f32)> = self
            .army
            .members
            .iter()
            .filter(|u| !self.army.away(u) && !self.army.joined.contains_key(u) && !asked.contains(u))
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.id, o.def, o.pos))
            .chain(lent)
            .filter(|r| !party.iter().any(|m| m.0 == r.0))
            .filter_map(|(u, k, p)| self.def(k).filter(|d| d.is_armed() && d.mobile && !d.flies).map(|d| (u, k, p, d)))
            // along: no walk is shorter than the straight way, so one too late by that is not walked out
            .filter(|r| r.2.d2(&c) <= span * r.3.speed)
            .map(|(u, k, p, d)| ((u, k, p), self.walk_secs(d, p, c, 0.0, d.speed)))
            .collect();
        let ev = self.defs.e_per_m;
        // who stands beside it and why they are not asked, told with a party that turns back all the same
        let beside: Vec<i32> = self.army.members.iter().copied().filter(|u| !party.iter().any(|m| m.0 == *u) && self.world.own.get(u).is_some_and(|o| self.def(o.def).is_some_and(|d| o.pos.d2(&c) <= span * d.speed))).collect();
        let on = |f: &dyn Fn(&i32) -> bool| beside.iter().filter(|u| f(u)).count();
        g.log(&format!(
            "[ANV-RAIDP] f={} beside={} of ours within {span:.0} s: free={} hunt={} goal={} mend={} lent={} escort={} fight={}; allies' in time {}",
            g.frame, beside.len(), near.iter().filter(|r| self.world.own.contains_key(&r.0 .0)).count(), on(&|u| self.army.hunt.contains_key(u)),
            on(&|u| self.army.goal_at(*u).is_some()), on(&|u| self.army.mend.contains_key(u)), on(&|u| self.army.lent.contains_key(u)),
            on(&|u| self.army.escort.contains_key(u)), on(&|u| self.army.joined.contains_key(u)), near.iter().filter(|r| !self.world.own.contains_key(&r.0 .0) && r.1 <= span).count()
        ));
        let went = join_in(near, span, |with: &[((i32, i32, Vec3), f32)], wait: f32| {
            let all: Vec<(i32, f32)> = party.iter().map(|m| m.2).chain(with.iter().map(|r| r.0 .1)).map(|k| (k, 1.0)).collect();
            let us = super::econ::merge_kinds(&all);
            let them = foes(wait);
            let beats = |x: &[(i32, f32)]| self.force_of(&us, x).strength() <= self.force_of(x, &us).strength();
            let stake: f32 = all.iter().filter_map(|k| self.def(k.0)).map(|d| d.value(ev)).sum();
            !beats(&them) || !turns_back(beaten_odds(&them, beats), worth, stake)
        })?;
        Some(went.into_iter().map(|((u, k, p), t)| (u, k, p, t)).collect())
    }

    /// The guns of theirs we know the place of now: place and reach over the ground. One unseen for so long that it may have walked its own
    /// reach isn't known
    fn known_guns(&self, f: i32) -> Vec<(Vec3, f32)> {
        self.world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def).filter(|d| d.is_armed() && d.range_ground > 0.0).map(|d| (e, d)))
            .filter(|(e, d)| e.los || e.radar || e.uncertainty(&self.defs, f, d.speed) <= d.range_ground)
            .map(|(e, d)| (e.pos, d.range_ground))
            .collect()
    }

    /// `more` join the party: claimed for its goal, told to gather where its member nearest to `c` stands, or out of the reach of their
    /// guns toward the joiners (`waits_out`), and the way goes on from there together once they are there (`raid_gather`, `goal_allies`), as at its first stop. Where an ally's goal took
    /// one of them first, nothing changes and the next look asks again with those left
    fn party_joined(&mut self, g: &mut Game, party: &[(i32, Vec3, i32, f32)], c: Vec3, more: &[(i32, i32, Vec3, f32)]) {
        let Some(at) = party.iter().map(|m| m.1).min_by(|a, b| a.d2(&c).total_cmp(&b.d2(&c))) else { return };
        if !self.takes(g, &more.iter().map(|r| r.0).collect::<Vec<_>>()) {
            return;
        }
        let f = g.frame;
        type Joined<'a> = Vec<&'a (i32, i32, Vec3, f32)>;
        let (ours, allies): (Joined, Joined) = more.iter().partition(|r| self.world.own.contains_key(&r.0));
        let wait = more.last().map_or(0.0, |r| r.3);
        g.log(&format!(
            "[ANV-RAIDP] f={f} joined n={} allies={} to the party of {} at ({:.0},{:.0}) for ({:.0},{:.0}) wait={wait:.0} units={:?}",
            more.len(), allies.len(), party.len(), at.x, at.z, self.army.raid_at.x, self.army.raid_at.z, more.iter().map(|r| r.0).collect::<Vec<_>>()
        ));
        let from = more.iter().fold(Vec3::new(0.0, 0.0, 0.0), |s, r| s.add(&r.2)).scale(1.0 / more.len().max(1) as f32);
        let stop = waits_out(at, from, &self.known_guns(f));
        if stop.d2(&at) > 0.0 {
            g.log(&format!("[ANV-RAIDP] f={f} meets at ({:.0},{:.0}), {:.0} back: their guns reach ({:.0},{:.0})", stop.x, stop.z, stop.d2(&at), at.x, at.z));
        }
        let at = stop;
        let worth: Vec<(i32, f32)> = more.iter().filter_map(|r| self.def(r.1).map(|d| (r.0, d.value(self.defs.e_per_m)))).collect();
        let (ours, allies): (Vec<i32>, Vec<_>) = (ours.iter().map(|r| r.0).collect(), allies.iter().map(|r| (r.0, (r.1, r.2))).collect());
        self.army.goal.joined_by(&ours, &allies, worth);
        self.raid_leg_to(f, Some(at));
        // (the party stops where it is and the joiners come up behind it: nobody is held back)
        self.army.raid_goes.clear();
        let all: Vec<i32> = self.army.raid.keys().copied().collect();
        for u in all {
            if self.commander(u) == "raid" {
                self.army_move(g, u, at, "raid");
            }
        }
        self.due.push(super::Due::Jams);
        self.tell_calls(g);
    }

    /// Whether every ally's unit called to the goal stands at the leg, by where its army last told it to be
    fn goal_met(&self, leg: Vec3) -> bool {
        self.army.raid_allies.iter().all(|(&u, &(def, at))| self.at_leg(u, def, at, leg))
    }

    /// Whether the party goes on from the stop `leg` without those still coming (`enough_there`): who is there, ours and our allies', by worth,
    /// and as long as the last one was given to come
    fn goes_now(&self, f: i32, leg: Vec3) -> bool {
        let Some((_, _, sent)) = &self.army.raid_open else { return false };
        let at = |u: i32| self.world.own.get(&u).map(|o| (o.def, o.pos)).or_else(|| self.army.raid_allies.get(&u).copied());
        let here = sent.iter().filter(|m| at(m.0).is_some_and(|(k, p)| self.at_leg(m.0, k, p, leg))).map(|m| m.1).sum::<f32>();
        enough_there(here, sent.iter().map(|m| m.1).sum(), self.army.raid_odds, (self.army.raid_until - f) as f32 / FPS)
    }

    /// Whether the party's member `u` of kind `def`, standing at `at`, is at the stop `leg`: its guns cover its place there by the next look
    fn at_leg(&self, u: i32, def: i32, at: Vec3, leg: Vec3) -> bool {
        self.def(def).is_none_or(|d| at.d2(&self.line_place(u, leg)) <= d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS)
    }

    /// The goal's allied hands, at each world read: where they stand now, by what their armies tell (`free_of_allies`). One
    /// its army tells no more is dead or has other work, and one bound to a raider is on a hunt: neither is the goal's any
    /// longer. Once they are at the leg, or the time for it is over, the party walks on (`raid_gather`), said once a leg
    pub(super) fn goal_allies(&mut self, g: &Game) {
        let Some(leg) = self.army.raid_leg else {
            if self.army.raid_allies.is_empty() {
                return;
            }
            self.army.raid_allies = self.goal_told(g);
            return;
        };
        let called = !self.army.raid_allies.is_empty();
        if called {
            self.army.raid_allies = self.goal_told(g);
        }
        // whose time to set off has come is sent (`raid_gather`), an ally's by the call that holds it no longer (`calls`)
        let held = self.army.raid_goes.len();
        self.army.raid_goes.retain(|_, t| *t > g.frame);
        if self.army.raid_goes.len() < held {
            self.due.push(super::Due::Gather);
        }
        // (with no ally called, only the time: our own say by going idle that they are there)
        if !self.army.raid_met && (g.frame >= self.army.raid_until || called && self.goal_met(leg) || self.goes_now(g.frame, leg)) {
            self.army.raid_met = true;
            self.due.push(super::Due::Gather);
        }
    }

    /// The goal's allied hands still its own, and where their armies tell them to be (`goal_allies`)
    fn goal_told(&self, g: &Game) -> BTreeMap<i32, (i32, Vec3)> {
        let ours = |on: i32| at_goal(on, self.world.enemies.get(&on).and_then(|e| self.def(e.def)).map(|d| d.mobile));
        let told = super::team::free_of_allies(g).0;
        let had = &self.army.raid_allies;
        let mine: Vec<_> = told.into_iter().filter(|r| had.contains_key(&r.0)).collect();
        let left: BTreeMap<i32, (i32, Vec3)> = mine.iter().filter(|r| ours(r.3)).map(|r| (r.0, (r.1, r.2))).collect();
        // whom the goal lost since the last read, and by which of the two (a goal of 34 was one unit a second after it was sent,
        // and nothing said so: v1a220 17:57)
        if left.len() < had.len() {
            let on: Vec<String> = mine.iter().filter(|r| !ours(r.3)).take(4).map(|r| format!("#{}:{}", r.0, r.3)).collect();
            g.log(&format!(
                "[ANV-LENT] f={} {} of {} allied hands left the goal: {} not told free any more, {} bound to a raider [{}]",
                g.frame, had.len() - left.len(), had.len(), had.len() - mine.len(), mine.len() - left.len(), on.join(",")
            ));
        }
        left
    }

    /// Whether `units` are ours to order now: claimed in the book our AIs share (`team::claim`), all of them or none
    fn takes(&self, g: &Game, units: &[i32]) -> bool {
        let key = format!("Anv_claim {}", units.iter().map(i32::to_string).collect::<Vec<_>>().join(","));
        let got = crate::tape::shared(g.id, &key, || vec![f64::from(super::team::claim(g.ally, g.team, g.frame, units))]);
        got.first() != Some(&0.0)
    }

    /// Orders those a base calls to it (`home_calls`): ours are lent to the base at once, our allies are told (`Army::calls`).
    /// Only let go of by their attack, or counted as at hand, none was told to go: at all 66 places of v1a220 we had more
    /// fighters within 2,500 than they had there, 9,448 metal against 3,054, and 573 of it stood there a minute after the
    /// call (`tools/home_close.py`). A second call for the same group adds to the first
    /// - Claimed first, as a goal's are: two of our AIs that weigh one group at once would each send the same units
    fn home_send(&mut self, g: &Game, call: &HomeCall) {
        if !self.takes(g, &call.called) {
            g.log(&format!("[ANV-HOME] f={} claimed {} for ({:.0},{:.0}): an ally took some of them first", g.frame, call.called.len(), call.at.x, call.at.z));
            return;
        }
        let near = self.army.home.iter().position(|h| h.at.d2(&call.at) <= h.reach);
        let i = near.unwrap_or_else(|| {
            self.army.home.push(Home { foe: call.foe, at: call.at, reach: call.reach, until: call.until, us: BTreeSet::new() });
            self.army.home.len() - 1
        });
        let h = &mut self.army.home[i];
        h.us.extend(&call.called);
        h.until = h.until.max(call.until);
        let (foe, at) = (h.foe, h.at);
        for u in call.called.iter().filter(|u| self.world.own.contains_key(u)) {
            self.army.lent.insert(*u, (foe, at));
        }
        self.army.lent_new = true;
        g.log(&format!("[ANV-HOME] f={} {} ordered to ({:.0},{:.0}) units={:?}", g.frame, call.called.len(), at.x, at.z, call.called));
        // told at once, as a goal is: an ally that weighs its goal in this same frame takes none of these
        self.tell_calls(g);
    }

    /// The bases' calls at each world read: the place follows the group once it has left the reach it was called for, and the
    /// call is over when none of the group is on ground our side holds, so nobody chases it across the map. One out of sight or off our ground is
    /// gone for where it was last seen until those called were due there: ended with the sight, half the calls of v1a220
    /// replayed were over within 8 s, before anyone could arrive
    pub(super) fn home_follow(&mut self, g: &Game) {
        if self.army.home.is_empty() {
            return;
        }
        let mut homes = std::mem::take(&mut self.army.home);
        let foes = self.foes_on_our_ground(true);
        let mut changed = false;
        homes.retain_mut(|h| {
            h.us.retain(|u| self.world.own.contains_key(u) || self.world.ally_mob.contains_key(u));
            let seen: Vec<(i32, Vec3)> = foes.iter().map(|x| (x.0, x.1)).collect();
            let hides = awaited(g.frame, h.until, self.world.enemies.get(&h.foe).map(|e| e.los || e.radar));
            let next = follows(h.foe, h.at, h.reach, &seen, hides).filter(|_| !h.us.is_empty());
            let moved = next != Some((h.foe, h.at));
            if let Some(n) = next {
                (h.foe, h.at) = n;
            } else {
                // (and why: the one followed dead, gone from sight past the time they were due, or off our ground; and the nearest
                // other of theirs on it)
                let why = match self.world.enemies.get(&h.foe) {
                    _ if h.us.is_empty() => "nobody left",
                    None => "dead",
                    Some(e) if e.los || e.radar => "off our ground",
                    Some(_) => "unseen",
                };
                let next = foes.iter().map(|x| x.1.d2(&h.at)).fold(f32::INFINITY, f32::min);
                g.log(&format!("[ANV-HOME] f={} over at ({:.0},{:.0}), {} still on it: {why}, next={next:.0} reach={:.0} due={}", g.frame, h.at.x, h.at.z, h.us.len(), h.reach, (h.until - g.frame) / FPS as i32));
            }
            changed |= moved;
            next.is_some()
        });
        self.army.home = homes;
        self.army.lent_new |= changed;
    }

    /// The worth of ours that fell to a worth of theirs on our ground, over this game: what a base's call can save at most. The
    /// raze alone, one building after the next with nobody stopping it, told a median of 94,512 saved for calls at places where
    /// 76 metal then fell on average (524 calls of v1a226 with no goal to weigh; v1a222 50,794 and 77, v1a224 26,588 and 112;
    /// `tools/saved_close.py`); and what a tower on the line keeps standing behind it (`razable`). Without end while none has come
    pub(super) fn raze_rate(&self) -> f32 {
        let came = self.army.came_on_us.borrow().1;
        if came > 0.0 { self.army.razed / came } else { f32::INFINITY }
    }

    /// Counts those of theirs on our own ground who weren't counted yet (`raze_rate`), once a look of the army
    fn count_comers(&self) {
        let ev = self.defs.e_per_m;
        let mut came = self.army.came_on_us.borrow_mut();
        came.0.retain(|e| self.world.enemies.contains_key(e));
        for (e, _, d) in self.foes_on_our_ground(false) {
            if came.0.insert(e) {
                came.1 += d.value(ev);
            }
        }
    }

    /// Their armed ground units seen on ground our side holds (id, place, kind), or we ourselves (not `side`): what a base may
    /// need fighters against
    fn foes_on_our_ground(&self, side: bool) -> Vec<(i32, Vec3, &Def)> {
        let held = self.held_ground(side);
        self.world
            .enemies
            .values()
            .filter(|e| e.los || e.radar)
            .filter_map(|e| self.def(e.def).filter(|d| d.is_armed() && d.mobile && !d.flies && !d.builder).map(|d| (e.id, e.pos, d)))
            .filter(|x| held(x.1))
            .collect()
    }

    /// The members an ally's goal has called (`called`, a building's `goal_mark`), and those a base of ours has (`home`), go
    /// where it says: they are lent to it until it calls them no more, and take no other work (`away`). One let go is given work at once (`rested`); one in contact is
    /// micro's till that ends. At the building itself they shoot it as soon as they reach it
    fn lent_step(&mut self, g: &mut Game) {
        self.army.lent_new = false;
        let a = &self.army;
        let free = |u: &i32| a.lent.contains_key(u) || !a.away(u) && !a.joined.contains_key(u) && !a.post_rid.contains_key(u);
        let lent: BTreeMap<i32, (i32, Vec3)> = a
            .called
            .iter()
            .filter(|(u, _)| a.members.contains(u) && self.world.own.contains_key(u) && free(u))
            .filter_map(|(&u, c)| Some((u, (goal_of(c.0)?, c.1?.0))))
            .chain(a.home.iter().flat_map(|h| h.us.iter().filter(|u| self.world.own.contains_key(u) && free(u)).map(|&u| (u, (h.foe, h.at)))))
            .collect();
        let old = std::mem::replace(&mut self.army.lent, lent.clone());
        self.army.rested.extend(old.keys().filter(|u| !lent.contains_key(u)));
        if old.len() != lent.len() {
            g.log(&format!("[ANV-LENT] f={} {} of ours to an ally's goal or a base, {} before", g.frame, lent.len(), old.len()));
        }
        for (u, (e, p)) in lent {
            let Some(o) = self.world.own.get(&u).filter(|_| self.commander(u) == "raid") else { continue };
            let Some(d) = self.def(o.def) else { continue };
            let prey = self.world.enemies.get(&e).filter(|x| x.pos.d2(&p) <= d.radius && x.pos.d2(&o.pos) <= d.range_ground);
            let still = !g.order_on_way(u) && g.unit_order_count(u) == 0;
            if prey.is_some() {
                self.aim_unit(g, u, e, "raid");
            } else if !self.army.not_yet.contains(&u) && (!self.raid_told(u, p) || still && o.pos.d2(&p) > d.range_ground.max(d.radius)) {
                self.raid_walk(g, u, p);
            }
        }
    }

    /// The party's gather at its leg, on an event only: a member went idle (it reached the leg, or its order ended) or one
    /// died (the rest may stand waiting for it).
    /// - A member with no order that was never told this leg is told it now. Its order is held while it still walks an
    ///   older one (`army_move`): the Grunt #1582, sent to a place by the army 30 frames before the party of two left,
    ///   stood at that place while the other went alone (sim idle22 f=11647-11790, the idle stop at 6:33).
    /// - Nobody guards another: each sets off so that all come at once (`raid_goes`), and one there early stands till the last comes,
    ///   as long as the late ones still come on (`still_comes`).
    /// - Once none is still on its way, all walk on to the next leg; after the last leg the party is at its spot and `raid_party` fires on it.
    /// Asked of the party's members alone, a handful of order counts per event, nothing per tick
    pub fn raid_gather(&mut self, g: &mut Game) {
        let Some(leg) = self.army.raid_leg else { return };
        let party: Vec<i32> = self.army.raid.keys().copied().filter(|u| self.world.own.contains_key(u)).collect();
        let idle = |u: i32| !g.order_on_way(u) && g.unit_order_count(u) == 0;
        // the members with no order, and those still on their way. One on a guard (a hunter's, of a building) comes to no leg by it: it
        // is told its leg as an idle one is. Waited for as the last one walking, the Fatboy #15044, set to guard a Tidal Generator,
        // held the party of 21 for a minute (v1a266 T2 26:09)
        let (free, mut walking): (Vec<i32>, Vec<i32>) = party.iter().copied().partition(|&u| idle(u) || g.guard_sent_last(u));
        // (none is waited for past the time the slowest was told to need: one held up on its way held the party for good)
        // (nor when those there are enough: the rest come after, `goes_now`)
        let enough = self.goes_now(g.frame, leg);
        let waits = g.frame < self.army.raid_until && !enough;
        // the members the raid commands now: one in contact is micro's till it ends (`Brain::commander`)
        // told the leg and led off it since (a target, a guard of another that then died) is not at it: sent there again.
        // Counted as there, the Tick #7909, 1,560 from its leg when the Sharpshooter #5795 it guarded died, ended the leg
        // and stood with no order (sim vi7 f=47610-47670, the idle stop at 26:29)
        let at_leg = |u: i32| self.world.own.get(&u).is_some_and(|o| self.at_leg(u, o.def, o.pos, leg));
        let (late, there): (Vec<i32>, Vec<i32>) =
            free.into_iter().filter(|&u| self.commander(u) == "raid").partition(|&u| told_again(waits, self.raid_told(u, leg), at_leg(u)));
        for u in late {
            // (one whose time hasn't come stands where it is, and is waited for)
            if self.army.raid_goes.contains_key(&u) || self.raid_walk(g, u, leg) {
                walking.push(u);
            }
        }
        // those there first stand till the last one comes
        if waits && !walking.is_empty() {
            return;
        }
        // the time is over and some are still on their way, as all are to come at its end: given what they still need, as long as they come on
        if !waits && !enough {
            let ours = walking.iter().filter_map(|u| self.world.own.get(u)).map(|o| (o.id, o.def, o.pos));
            let all = ours.chain(self.army.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1)));
            let rest = all
                .filter(|&(u, k, p)| !self.at_leg(u, k, p, leg))
                .filter_map(|(u, k, p)| Some(self.walk_own(self.def(k)?, p, self.line_place(u, leg), 0.0)))
                .filter(|&s| still_comes(s, self.army.raid_span));
            let rest = longest_walk(rest);
            if rest > 0.0 {
                self.army.raid_span = rest;
                self.army.raid_until = g.frame.saturating_add((rest * FPS) as i32);
                self.army.raid_met = false;
                return;
            }
        }
        // (with none of ours left, the allies' go on by themselves)
        if there.is_empty() && !party.is_empty() {
            return;
        }
        // our allies' units walk to it too: `goal_allies` says when they are there
        if waits && !self.goal_met(leg) {
            return;
        }
        let next = self.army.raid_legs.pop_front();
        self.army.raid_musters = false;
        self.raid_leg_to(g.frame, next);
        g.log(&format!(
            "[ANV-GATHER] f={} n={} at ({:.0},{:.0}) -> {} legs left={} line={} wide={:.0} held={} for={:.0} enough={enough} late={}",
            g.frame,
            party.len(),
            leg.x,
            leg.z,
            next.map_or("the spot".to_string(), |p| format!("({:.0},{:.0})", p.x, p.z)),
            self.army.raid_legs.len(),
            self.army.raid_line.len(),
            2.0 * self.army.raid_line.values().map(|x| x.d2(&Vec3::default())).fold(0.0, f32::max),
            self.army.raid_goes.len(),
            self.army.raid_goes.values().max().map_or(0.0, |t| (t - g.frame) as f32 / FPS),
            walking.len()
        ));
        if let Some(p) = next {
            // (those still coming go straight to the next stop, not by the one left)
            for u in there.into_iter().chain(walking) {
                if !self.army.raid_goes.contains_key(&u) {
                    self.raid_walk(g, u, p);
                }
            }
        }
    }

    /// A party ended: what it was weighed at goes into the book against what it did. One sent on a guess that got there
    /// tells the side what it found at that spot too (`empty`, or a building of theirs, `raid_prey`); one that turned back
    /// or died before it saw the spot says nothing about it
    fn raid_close(&mut self, g: &mut Game, empty: bool) {
        let Some((worth, loss, sent)) = self.army.raid_open.take() else { return };
        // (an ally's unit is dead when the ally has it no more, not when its goal let it go)
        let dead: f32 =
            sent.iter().filter(|m| !self.world.own.contains_key(&m.0) && !self.world.ally_mob.contains_key(&m.0)).map(|m| m.1).sum();
        self.army.raid_allies.clear();
        self.army.raid_field.clear();
        self.army.raid_musters = false;
        (self.army.raid_hunt, self.army.raid_prize) = (false, 0.0);
        let took = std::mem::take(&mut self.army.raid_razed);
        // told to the whole side, and into our own copy at once: the next party is weighed in this same look
        let did = [worth, took, loss, dead];
        super::team::raid_ended(g.ally, did);
        // (the fifth told a raid on a guess, none of which is sent any more: kept 0, so that older tapes still replay)
        let each = [worth, took, loss, dead, 0.0, sent.iter().map(|m| m.1).sum()];
        super::team::raid_each(g.ally, each);
        self.army.raid_each.push(each);
        let spot = if empty { "empty" } else { "known" };
        self.army.raid_sent_worth += worth;
        let b = &mut self.army.raid_book;
        b.iter_mut().zip(did).for_each(|(sum, x)| *sum += x);
        g.log(&format!(
            "[ANV-RAIDB] f={} party of {} weighed worth={worth:.0} loss={loss:.0} spot={spot}: took={:.0} lost={dead:.0}; all so far worth={:.0} took={:.0} loss={:.0} lost={:.0}",
            g.frame, sent.len(), took, b[0], b[1], b[2], b[3]
        ));
        // a goal that took far more than it was sent for is told in chat (`Remarks::won`)
        let com = self.def(self.our_com).map_or(f32::INFINITY, |c| c.value(self.defs.e_per_m));
        let line = self.remarks.borrow_mut().won(took, dead, worth, loss, com);
        if let Some(line) = line {
            self.chat(g, g.frame, crate::game::Hear::All, &line);
        }
    }

    /// Follows the attack out and weighs a larger one in its place; with none out, weighs one for all of our side's free fighters.
    /// One attack for the whole side: only one of our players leads one at a time (`team::leads_attack`), and the fighters of the
    /// others go with it. Each player held several, and in six 4v4s five or more were out at once most of the time, 17 fighters
    /// (median) in the largest of 86 out in v1a264: each was weighed alone against all that stood ahead, and turned back beside
    /// the others (owner, 2026-12-31: "merge the attacks into one big attack - simplify the code, test that")
    fn raid_parties(&mut self, g: &mut Game) {
        if self.army.goal.is_out() {
            self.raid_party(g);
        }
        if !self.leads_attack(g, true) {
            return;
        }
        self.army.out = Some(std::mem::take(&mut self.army.goal)).filter(Party::is_out);
        self.raid_party(g);
        let was = self.army.out.take();
        if !self.army.goal.is_out() {
            self.army.goal = was.unwrap_or_default();
        }
        // with nothing to attack that pays by what this player has, another may lead
        if !self.army.goal.is_out() {
            self.leads_attack(g, false);
        }
    }

    /// Whether the side's attack is this player's to lead, taken or kept (`lead`) or let go in the book our AIs share
    fn leads_attack(&self, g: &Game, lead: bool) -> bool {
        let got = crate::tape::shared(g.id, &format!("Anv_attack {}", lead as i32), || vec![f64::from(super::team::leads_attack(g.ally, g.team, g.frame, lead))]);
        got.first() != Some(&0.0)
    }

    /// A raiding party, as a player sends a few fast units at what stands on their side while the army holds: the whole
    /// army went on every raid or none, so raids ended once the army was needed at home (vs103: 38 raid lines, all at
    /// 2:33-9:23; owner, 2026-12-07: "you seem to be focused on raiding his main base only").
    /// Sends a raid party at their buildings, or keeps the one out: weighs each extractor and unarmed building of
    /// theirs we know by what its death takes from them against what the party loses on the walk there (their armed
    /// units and towers in reach, a walk past each tower's reach), picks the free members that win it, and logs why
    /// no party went when none does. A party out is kept while its target holds and it still beats what stands there.
    fn raid_party(&mut self, g: &mut Game) {
        let f = g.frame;
        let mut t_setup = std::time::Instant::now();
        let ev = self.defs.e_per_m;
        let enemy_home = self.enemy_home;
        // the members still out
        let alive: BTreeMap<i32, Vec3> = self
            .army
            .raid
            .iter()
            .filter(|(u, _)| self.world.own.contains_key(u) && self.army.members.contains(u))
            .map(|(&u, &p)| (u, p))
            .collect();
        // their cheapest extractor (footprint, build time) and quickest constructor (speed, build
        // power), as numbers: nothing borrowed from the defs lives past here
        let mex = self.def(self.their_com).and_then(|c| {
            c.options
                .iter()
                .filter_map(|&o| self.def(o))
                .filter(|d| d.is_mex())
                .min_by(|a, b| a.cost_m.total_cmp(&b.cost_m))
                .map(|d| ((d.xsize.max(d.zsize) * 8) as f32, d.build_time, d.id, d.value(ev)))
        });
        let con = self.their_rebuilder().cloned();
        let (Some((footprint, mex_bt, mex_id, mex_v)), Some(con_d)) = (mex, con) else {
            g.log(&format!("[ANV-RAIDP] f={f} blind: their Commander's kind is not known"));
            self.army.raid.clear();
            return;
        };
        // an extractor mines its spot from anywhere within the engine's extractor radius (map fact, read once)
        let reach_m = footprint.max(g.extractor_radius());
        // their buildings known: id, place, an extractor's extraction (none for another kind) and value
        // Their buildings, and a Commander where a party would still see it on arriving: known within the shortest sight of
        // our fighters. Commanders and factories were the army's own strikes' alone, which lasted one 10 s look and walked
        // 7% of their way (v1a203, v1a204: 83,750 metal lost for 15,693): a goal names who goes and what ends it
        let sight = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .filter_map(|o| self.def(o.def))
            .map(|d| d.los)
            .fold(f32::MAX, f32::min);
        let built: Vec<(i32, Vec3, Option<f32>, f32)> = self
            .world
            .enemies
            .iter()
            .filter_map(|(&id, e)| {
                self.def(e.def)
                    // (and the one our attack is on its way to, until one of the party looks where it was seen last: `still_there`)
                    .filter(|d| {
                        !d.mobile
                            || d.commander
                                && (e.uncertainty(&self.defs, f, 0.0) <= sight
                                    || self.army.raid_prey == Some(id)
                                        && still_there(e.pos, self.army.raid.keys().filter_map(|u| self.world.own.get(u)).filter_map(|o| Some((o.pos, self.def(o.def)?.los)))))
                    })
                    .map(|d| (id, e.pos, d.is_mex().then_some(d.extracts), d.value(ev)))
            })
            .collect();
        // ...and each radar blip of theirs never seen moving that stands on a metal spot: read as their extractor there,
        // as a player reads a still dot on a spot, placed on the spot (the blip is off by up to the radar's error). Read
        // only by sight, the extractors our radar showed went unraided: 1 of their 9 known at 7:00 (sim jy_1; owner,
        // 2026-12-21: "thats why scouting and the fucking radars exist")
        let mex_x = self.def(mex_id).map_or(0.0, |d| d.extracts);
        let blips: Vec<(i32, Vec3, Option<f32>, f32)> = self
            .world
            .enemies
            .iter()
            .filter(|(_, e)| e.def < 0 && e.radar && !e.los && e.top <= 0.0)
            .filter_map(|(&id, e)| {
                let s = self.spots.iter().find(|s| s.pos.d2(&e.pos) <= reach_m + crate::world::RADAR_ERROR)?;
                Some(dot_on_spot(id, s.pos, mex_x, mex_v))
            })
            .collect();
        let mut built = built;
        built.extend(blips);
        // a building of theirs known at a spot (an extractor anywhere it mines the spot from)
        // (which of them walk: their Commanders)
        let walkers: BTreeSet<i32> = built
            .iter()
            .filter(|b| self.world.enemies.get(&b.0).and_then(|e| self.def(e.def)).is_some_and(|d| d.mobile))
            .map(|b| b.0)
            .collect();
        let roams = |id: i32| walkers.contains(&id);
        let at_spot = |p: Vec3| {
            built.iter().find(|b| b.1.d2(&p) <= footprint).or_else(|| built.iter().find(|b| b.2.is_some() && b.1.d2(&p) <= reach_m)).copied()
        };
        // their extractors not yet seen: each spot their chain has claimed by now (`their_claims`, the income's own
        // forecast) with nothing of theirs known on it and not looked at since it was forecast to stand; keyed by the
        // spot (the negative of its place in `spots`, apart from every unit id). Raided only once seen, their extractors
        // went untouched until the army found them: 9 of theirs stood at 7:00 and 1 was known, 14 and 1 at 9:00, and our
        // first extractor kill came at 6:52-17:06 (sim jy, 4 seeds); the same-map winners' Blitzes and Gators ran the
        // line of their spots, 11-18 extractors killed by 9:43-12:38 (replays 57d1df6a, 18a2046b, ea25036b)
        let guessed: Vec<(i32, Vec3, f32)> =
            self.unseen_mexes().into_iter().map(|(k, p, rate)| (-(k as i32) - 1, p, rate)).collect();
        // their armed units: def, place, reach, speed, how far an unseen one may be from its place
        let mut armed: Vec<(i32, Vec3, f32, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| {
                self.def(e.def)
                    .filter(|d| d.is_armed() && (!d.builder || d.commander))
                    .map(|d| (e, d))
            })
            .map(|(e, d)| {
                let u = if e.los || e.radar { 0.0 } else { e.uncertainty(&self.defs, f, d.speed) };
                (d.id, e.pos, d.range_ground, d.speed, u)
            })
            .collect();
        // by kind (stable: each kind's in the order they came), so what meets a walk is summed per kind in one pass. Summed
        // through a map, the 530 armed of theirs cost 18 of the 33 us a party is weighed in, 1,248 weighs a search
        // (g8v8b t0 replayed, 22:00)
        armed.sort_by_key(|a| a.0);
        // what of theirs is at `p` within `t`: every armed enemy whose reach plus its run covers it, an unseen one for the
        // share of the disc it may have crossed that does (as the hunt reads it)
        // (each enemy once, at the most of it any of the places `at` sees)
        // a tick of the army's (two slow updates)
        let tick = (2 * SLOW) as f32 / FPS;
        let them_in = |at: &[(Vec3, f32)], legs: &[(Vec3, Vec3)]| -> Vec<(i32, f32)> {
            let mut out: Vec<(i32, f32)> = Vec::new();
            // the walk's box: one whose reach doesn't come within it meets no leg (each leg lies inside it)
            let bx = legs.iter().flat_map(|&(a, b)| [a, b]).fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |q, p| {
                (q.0.min(p.x), q.1.min(p.z), q.2.max(p.x), q.3.max(p.z))
            });
            for (id, w) in armed.iter().filter_map(|&(id, pos, reach, speed, u)| {
                    let w = |near: f32| if u > near { (near / u).powi(2) } else { 1.0 };
                    let on_legs = {
                        let near = reach + speed * tick;
                        let r = near + u;
                        let in_box = pos.x >= bx.0 - r && pos.x <= bx.2 + r && pos.z >= bx.1 - r && pos.z <= bx.3 + r;
                        (in_box && legs.iter().any(|&(a, b)| seg_dist(pos, a, b) <= r)).then(|| w(near))
                    };
                    at.iter()
                        .filter_map(|&(p, t)| {
                            let near = reach + speed * t;
                            (pos.d2(&p) <= near + u).then(|| w(near))
                        })
                        .chain(on_legs)
                        .reduce(f32::max)
                        .map(|w| (id, w))
            }) {
                match out.last_mut() {
                    Some(l) if l.0 == id => l.1 += w,
                    _ => out.push((id, w)),
                }
            }
            out
        };
        let them_at = |p: Vec3, t: f32| them_in(&[(p, t)], &[]);
        // the party out: kept while its spot holds something of theirs or is unlooked since it was sent, and while going on
        // is worth more than turning back from what may meet it here. Turned back, its members go home; at a spot empty or
        // gone, they are weighed again from where they stand
        // the building it was at has fallen: the party goes on with its goal, never home with the field standing
        let mut alive = alive;
        if self.army.raid_open.is_some() && self.army.raid_fell(|e| self.world.enemies.contains_key(&e)) {
            if let Some(at) = self.army.raid_next(|e| self.world.enemies.contains_key(&e)) {
                self.army.raid_at = at;
                // (at a building already: the next one is walked to now)
                if self.army.raid_leg.is_none() {
                    let next = self.army.raid_legs.pop_front();
                    self.raid_leg_to(f, next);
                }
                g.log(&format!(
                    "[ANV-RAIDP] f={f} on n={} to ({:.0},{:.0}): razed={:.0}, {} left of the field",
                    alive.len() + self.army.raid_allies.len(), at.x, at.z, self.army.raid_razed, self.army.raid_field.len() + 1
                ));
            }
        }
        let known = |e: i32| self.world.enemies.contains_key(&e);
        // a Commander walks: the party goes to where it is now, and one hunted out of sight is the target once it is seen
        if self.army.raid_hunt {
            if let Some(b) = built.iter().find(|b| roams(b.0)) {
                (self.army.raid_prey, self.army.raid_hunt) = (Some(b.0), false);
            } else {
                // (what the party sees rules it out there, and the next place it can be is walked to)
                let seen: Vec<(Vec3, f32)> = alive
                    .keys()
                    .filter_map(|u| self.world.own.get(u))
                    .filter_map(|o| self.def(o.def).map(|d| (o.pos, d.los)))
                    .collect();
                for &(p, l) in seen.iter().filter(|x| x.1 > 0.0) {
                    Self::look_at(&mut self.army.looked, p, l, f);
                }
                let from = seen.iter().fold(Vec3::default(), |a, x| a.add(&x.0)).scale(1.0 / seen.len().max(1) as f32);
                if let Some(p) = self.com_hunt(f, from, sight) {
                    let p = Vec3::new(p.x, g.elevation(p.x, p.z), p.z);
                    self.army.raid_at = p;
                }
            }
        }
        let walker = self.army.raid_prey.filter(|&id| roams(id)).and_then(|id| built.iter().find(|b| b.0 == id)).copied();
        if let Some(b) = walker {
            self.army.raid_at = b.1;
        }
        if self.army.manned(alive.len()) {
            let spot = self.army.raid_at;
            alive.values_mut().for_each(|at| *at = spot);
            // each member: id, place, def, reach
            let party: Vec<(i32, Vec3, i32, f32)> = alive
                .keys()
                .filter_map(|u| self.world.own.get(u))
                .map(|o| (o.id, o.def, o.pos))
                .chain(self.army.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1)))
                .filter_map(|(u, def, at)| self.def(def).map(|d| (u, at, d.id, d.range_ground)))
                .collect();
            let c = party.iter().fold(Vec3::new(0.0, 0.0, 0.0), |s, p| s.add(&p.1)).scale(1.0 / party.len() as f32);
            let us = super::econ::merge_kinds(&party.iter().map(|p| (p.2, 1.0)).collect::<Vec<_>>());
            let target = walker.or_else(|| at_spot(spot));
            let raze_s = target.and_then(|t| self.world.enemies.get(&t.0)).and_then(|e| self.def(e.def)).map_or(0.0, |md| {
                let dps: f32 = party.iter().filter_map(|m| self.def(m.2)).map(|d| self.defs.dps(d, md)).sum();
                md.health / dps.max(f32::EPSILON)
            });
            // what meets it from here on, by what is known now: counted as it was when it was sent (`weigh`), over the walk left and
            // at its target until that falls. Counted only where it stood, a party learnt that it was beaten once their guns had
            // it: v1a241's of 34:19 left at us=30950 them=30238 and met their army four minutes later, and of the ten largest
            // parties 385 of 388 units died, 91,050 metal for 36,350
            let ahead = way_left(c, self.army.raid_leg, self.army.raid_legs.iter().copied(), spot);
            let here = them_in(&[(c, tick), (spot, raze_s)], &ahead);
            let beats = |foes: &[(i32, f32)]| self.force_of(&us, foes).strength() <= self.force_of(foes, &us).strength();
            // the odds asked only where the foes as expected beat it, so a party never turns back that did not before
            // (while it musters its members walk to it one by one, and it stands nowhere yet: each meets what it meets alone)
            let odds = if self.army.raid_musters || here.is_empty() || !beats(&here) { 0.0 } else { beaten_odds(&here, beats) };
            let stake: f32 = party.iter().filter_map(|m| self.def(m.2)).map(|d| d.value(ev)).sum();
            let beaten = odds > 0.0 && turns_back(odds, self.army.raid_open.as_ref().map_or(0.0, |o| o.0) + self.army.raid_prize, stake);
            // beaten alone, it takes those beside it along where they win it together, and turns back only where they don't
            if beaten {
                let worth = self.army.raid_open.as_ref().map_or(0.0, |o| o.0) + self.army.raid_prize;
                let foes = |wait: f32| them_in(&[(c, wait.max(tick)), (spot, raze_s)], &ahead);
                if let Some(more) = self.joiners(g, &party, c, &ahead, worth, foes) {
                    self.army.raid = alive;
                    self.party_joined(g, &party, c, &more);
                    return;
                }
            }
            // each higher risk the party goes on against is logged once
            if !beaten && odds > self.army.raid_dared {
                self.army.raid_dared = odds;
                g.log(&format!(
                    "[ANV-RAIDP] f={f} on n={} at ({:.0},{:.0}) spot ({:.0},{:.0}): odds={odds:.3} party={stake:.0}",
                    party.len(), c.x, c.z, spot.x, spot.z
                ));
            }
            // (a spot their chain claimed, unseen: walked to until it is in sight, then fired on or found empty)
            let empty = target.is_none() && !self.army.raid_hunt
                && self.spots.iter().find(|s| s.pos.d2(&spot) <= f32::EPSILON).is_some_and(|s| s.looked >= self.army.raid_sent);
            let guess = self.army.raid_hunt || target.is_none() && !empty && self.their_claims.borrow().iter().any(|c| c.0.d2(&spot) <= f32::EPSILON);
            // done once the extractor is gone from what we know of theirs (killed, or seen gone): a spot counted as looked at
            // when inside a member's sight disc ended parties 300-400 off with the extractor standing behind a rise
            // (vs104 f=7567 at (5835,2617) for (5704,2264), and 4:12, 8:04, 17:17; 48 parties, no extractor killed)
            // what the goal still has to take, against what falls at home while it is taken (`home_calls`): the worth it was
            // sent for less what it razed, the same sum it was held against before it set out. By its buildings' worth alone
            // a goal sent at 745 was called home at 237 a second later (v1a205 replayed, T3 f=22537-22567)
            let to_take = self.army.raid_open.as_ref().map_or(0.0, |o| (o.0 - self.army.raid_razed).max(0.0)) + self.army.raid_prize;
            let all: Vec<(i32, Vec3, i32)> = party.iter().map(|m| (m.0, m.1, m.2)).collect();
            let home = if beaten {
                None
            } else {
                let asked = self.home_calls(g, f, &all, spot, raze_s, to_take, |p, legs| them_in(&[(p, tick)], legs), || super::team::side_of_base(g));
                self.home_asked(f, g, asked)
            };
            // those called are let go; the others go on where they still beat what is known at the spot, else all come home
            // (free ones called alone leave the party as it is)
            let all_home = if let Some(HomeCall { called, .. }) = home.as_ref().filter(|h| h.called.iter().any(|u| party.iter().any(|m| m.0 == *u))) {
                let rest: Vec<(i32, f32)> = party.iter().filter(|m| !called.contains(&m.0)).map(|m| (m.2, 1.0)).collect();
                let rest = super::econ::merge_kinds(&rest);
                let there = them_at(spot, tick);
                let on = !rest.is_empty() && self.force_of(&rest, &there).strength() > self.force_of(&there, &rest).strength();
                if on {
                    for u in called {
                        alive.remove(u);
                        self.army.raid_allies.remove(u);
                        self.army.raid_goes.remove(u);
                    }
                    if let Some(o) = self.army.raid_open.as_mut() {
                        o.2.retain(|m| !called.contains(&m.0));
                    }
                }
                !on
            } else {
                false
            };
            let prey_known = self.army.raid_prey.is_some_and(known);
            if let Some(call) = &home {
                g.log(&format!("[ANV-RAIDP] f={f} home {}", call.said));
                self.home_send(g, call);
            }
            let why = if beaten {
                Some("beaten where it stands")
            } else if all_home {
                Some("a base of ours needs them")
            } else if empty {
                Some("the spot is empty")
            } else if target.is_none() && !guess {
                Some("the target is gone")
            } else {
                None
            };
            match why {
                None => {
                    self.army.raid = alive;
                    // what a guessed spot turned out to hold: the raid is closed against it (`raid_fell`)
                    if !prey_known {
                        self.army.raid_prey = target.map(|t| t.0).or(self.army.raid_prey);
                    }
                    // at a building of theirs: each member fires on it; on the way, walked (never an attack-move)
                    // the members the raid commands now: one in contact is micro's till it ends (`Brain::commander`)
                    let own: Vec<_> = party.iter().copied().filter(|m| self.army.raid.contains_key(&m.0) && self.commander(m.0) == "raid").collect();
                    for (u, p, _, reach) in own {
                        match target {
                            Some((id, ..)) if p.d2(&spot) <= reach + footprint => {
                                self.aim_unit(g, u, id, "raid");
                            }
                            // one not yet told the party's leg (its order held while it walked an older one, or micro
                            // had it) is told it as soon as its hold lets it go (`raid_gather`; sim idle22, #1582)
                            _ if self.army.raid_leg.is_some_and(|l| !self.army.raid_goes.contains_key(&u) && !self.raid_told(u, l)) => {
                                if let Some(l) = self.army.raid_leg {
                                    self.raid_walk(g, u, l);
                                }
                            }
                            _ if self.army.raid_leg.is_none() && g.unit_order_count(u) == 0 && p.d2(&spot) > reach => {
                                self.army_move(g, u, spot, "raid");
                            }
                            _ => {}
                        }
                    }
                    return;
                }
                Some(why) => {
                    g.log(&format!(
                        "[ANV-RAIDP] f={f} end n={} at ({:.0},{:.0}) spot ({:.0},{:.0}): {why} here=[{}] odds={odds:.3} party={stake:.0} sent={:.1}s",
                        party.len(),
                        c.x,
                        c.z,
                        spot.x,
                        spot.z,
                        here.iter()
                            .map(|&(k, w)| format!("{}:{w:.2}", self.def(k).map_or("?", |d| d.name.as_str())))
                            .collect::<Vec<_>>()
                            .join(","),
                        (f - self.army.raid_sent) as f32 / FPS
                    ));
                    // by the building itself, not by the reason: a killed one is gone from what we know of theirs, so its
                    // spot read as empty and 31 of 46 kills were booked as nothing taken (sims cor_n59_0-7)
                    self.raid_close(g, empty);
                    self.army.raid.clear();
                    self.army.raid_key = None;
                    self.army.raid_leg = None;
                    self.army.raid_legs.clear();
                    if beaten {
                        return;
                    }
                    // weighed again from here with the same members
                }
            }
        } else if self.army.raid_open.is_some() {
            // nobody of the party sent is left, of ours or of our allies: booked by its open forecast, as each death already took its unit off
            // `army.raid` (`Army::leave`); asked of that list, no dead party was ever booked (v1a150-157: 28 of 414)
            g.log(&format!("[ANV-RAIDP] f={f} end: the party is dead, razed={:.0}", self.army.raid_razed));
            self.raid_close(g, false);
            self.army.raid.clear();
            self.army.raid_key = None;
            self.army.raid_leg = None;
            self.army.raid_legs.clear();
        }
        // each free member: id, place, def, speed, value, hp, half width
        // - and our allies' that are bound to nothing: the goal is the side's, not one army's. Those an ally's goal took are
        //   not free (`free_of_allies`); the rest are, however many goals are out. Until v1a210 none was lent while an ally had
        //   one out, and what that goal left at home stood there
        // - and none of ours an ally's goal called a moment ago: it is that goal's before our own army has read it
        let (told, led) = super::team::free_of_allies(g);
        let asked = super::team::called_to_goals(g);
        // (who is left out, and why, told with a look that sends none: members away, allies' bound, one with a foe on it, one
        // that would lose where it stands)
        let allied = told.len();
        let lent: Vec<_> = told.into_iter().filter(|r| super::team::comes_free(r.3)).map(|r| (r.0, r.1, r.2)).collect();
        let (bound, foe_on, beaten) = (allied - lent.len(), std::cell::Cell::new(0usize), std::cell::Cell::new(0usize));
        let left_out = |n: &std::cell::Cell<usize>, stays: bool| {
            n.set(n.get() + !stays as usize);
            stays
        };
        let near: Vec<(i32, i32, Vec3)> = self
            .army
            .members
            .iter()
            // - and those on a hunt: a base is weighed against their hunts, not only with whom the hunts left over. Left out,
            //   12 of 360 fighters were free at 47:02 on Forge (4 of 336 at 45:52, 231 on hunts), each look at their base read
            //   `all 12 lose to what stands there`, and no attack was made all game (2026-12-30; owner: "you cannot see
            //   opportunity. that is the problem")
            .filter(|u| self.army.may_go(u) && !asked.contains(u))
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.id, o.def, o.pos))
            .chain(lent)
            // - and the allies' on the attack out: it can be called off for this one (`goal_cost`)
            .chain(self.army.out.iter().flat_map(|p| p.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1))))
            // one with an enemy on it this tick is in a fight, not free: the fewest that just won where they gathered were
            // beaten there a tick later by the next of theirs to come, and sent again from the same fight (v1a11
            // f=17197-18187 at (2600-2800,2400), our base under their raid: 54 sends and ends to (5664,768), every one
            // `beaten where it stands` 2-10 s out); the fight at home is the army's
            // (an enemy seen or on radar: an unseen one's disc of where it may be covers the whole base by then, and with it
            // counted no member was free from 7:05 on, replayed)
            .filter(|o| left_out(&foe_on, !armed.iter().any(|&(_, p, reach, speed, u)| u == 0.0 && p.d2(&o.2) <= reach + speed * tick)))
            .collect();
        // ...nor one the end check would call beaten where it stands: it reads the unseen too, by the share of the
        // disc they may have crossed, and a member sent from inside it was ended a second out and sent again from
        // the same place, 14 times a minute (sim gate 16:00-17:00, `beaten where it stands here=[corcom:0.00]`).
        // Read once for each piece of ground, all of ours who can fire there (`fires_at`) against all of theirs: each held
        // alone against all of theirs, 250 of 295 fighters were left out at 116:22 and 6 free, and from 47:00 on one attack was
        // made in 83 minutes (v1a264; owner, 2026-12-31: "please think about how you organize the attack")
        let reaches: Vec<(i32, Vec3, f32)> =
            near.iter().filter_map(|n| self.def(n.1).map(|d| (n.1, n.2, d.range_ground + d.speed * tick))).collect();
        let mut held: BTreeMap<(i32, i32), bool> = BTreeMap::new();
        for n in &near {
            let (_, x, z) = super::clump(0, n.2);
            held.entry((x, z)).or_insert_with(|| {
                let h = them_at(n.2, tick);
                h.is_empty() || {
                    let us = fires_at(&reaches, n.2);
                    self.force_of(&us, &h).strength() > self.force_of(&h, &us).strength()
                }
            });
        }
        let free: Vec<(i32, Vec3, i32, f32, f32, f32, f32)> = near
            .into_iter()
            .filter(|o| {
                let (_, x, z) = super::clump(0, o.2);
                left_out(&beaten, held.get(&(x, z)).copied().unwrap_or(true))
            })
            .filter_map(|o| {
                self.def(o.1)
                    .filter(|d| d.is_armed() && d.mobile && !d.flies)
                    .map(|d| (o.0, o.2, d.id, d.speed, d.value(ev), d.health, (d.xsize.max(d.zsize) * 4) as f32))
            })
            .collect();
        // (a goal is held by an army with a unit of its own in it)
        if !free.iter().any(|m| self.world.own.contains_key(&m.0)) {
            return;
        }
        let t_c = |p: Vec3| self.walk_own(&con_d, enemy_home, p, 0.0) + mex_bt / con_d.build_speed.max(f32::EPSILON);
        // Their Commander is all there is left to find: nothing of theirs that stands is known, nor a Commander where it can
        // be met, and no extractor they are thought to have that one of ours can walk to
        let hidden = self.com_ends()
            && self.def(self.their_com).is_some()
            && built.is_empty()
            && guessed.iter().all(|x| {
                free.iter().all(|m| self.def(m.2).is_none_or(|d| self.walk_secs(d, m.1, x.1, 0.0, m.3) >= f32::MAX))
            });
        // what changed since the search that found no party (`raid_key`): the members freed since, and their armed ones gone
        // that can shoot one of ours. Keyed by every enemy known, any one seen anywhere asked it again, 74 times a minute
        // (g8v8b t12 21:00-22:00); keyed by how many armed ones were known, any one of 540 dead anywhere weighed all 534
        // spots again, and one dead while another was seen asked nothing (g8v8b t0 replayed, f=38347-39487)
        let mut free_ids: Vec<i32> = free.iter().map(|m| m.0).collect();
        free_ids.sort_unstable();
        let armed_now: BTreeMap<i32, (i32, Vec3, f32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def).filter(|d| d.is_armed() && (!d.builder || d.commander)).map(|d| (e, d)))
            .map(|(e, d)| {
                let u = if e.los || e.radar { 0.0 } else { e.uncertainty(&self.defs, f, d.speed) };
                (e.id, (d.id, e.pos, d.range_ground + d.speed * tick + u))
            })
            .collect();
        let kept = self.army.raid_key.is_some();
        let freed: Vec<_> = free.iter().filter(|m| self.army.raid_free.binary_search(&m.0).is_err()).copied().collect();
        let gone: Vec<(i32, Vec3, f32)> = self.army.raid_key.as_ref().map_or(Vec::new(), |k| {
            k.iter()
                .filter(|(id, x)| {
                    !armed_now.contains_key(id)
                        && self.def(x.0).is_some_and(|e| free.iter().filter_map(|m| self.def(m.2)).any(|d| self.defs.dps(e, d) > 0.0))
                })
                .map(|(_, &x)| x)
                .collect()
        });
        let seen_new = built.iter().map(|b| b.0).chain(guessed.iter().map(|x| x.0)).chain(hidden.then_some(HUNTED)).any(|b| self.army.raid_weighed.binary_search(&b).is_err());
        if kept && freed.is_empty() && gone.is_empty() && !seen_new {
            self.army.raid_key = Some(armed_now);
            return;
        }
        // (logged with the outcome: every repeat names what changed)
        let why = if kept { format!("freed={} gone={} new={seen_new}", freed.len(), gone.len()) } else { "no search kept".to_string() };
        // their towers known: place, reach, def. A player walks round a sentry's reach to the extractor nobody guards
        // (owner, 2026-12-07: "YOU STILL DONT SEEM TO AVOID SENTRIES WHEN RAIDING, THERE ARE A LOT OF OPEN SPOTS")
        let towers: Vec<(Vec3, f32, i32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def).filter(|d| !d.mobile && d.is_armed()).map(|d| (e.pos, d.range_ground, d.id)))
            .collect();
        let (mw, mh) = g.map_size();
        let route = |from: Vec3, to: Vec3, pad: f32| round_towers(&towers, (mw, mh), from, to, pad);
        // the tower fire on a walk at `v` (damage, every tower not over its end): each one's dps on the walker for the
        // time the walk is in its reach
        let walk_fire = |from: Vec3, path: &[Vec3], md: i32, v: f32| -> f32 {
            let Some(md) = self.def(md) else { return 0.0 };
            let end = path.last().copied().unwrap_or(from);
            let mut a = from;
            let mut dmg = 0.0;
            for &b in path {
                let (dx, dz) = (b.x - a.x, b.z - a.z);
                let len = (dx * dx + dz * dz).sqrt();
                if len > f32::EPSILON {
                    for t in towers.iter().filter(|t| t.0.d2(&end) > t.1) {
                        let along = ((t.0.x - a.x) * dx + (t.0.z - a.z) * dz) / len;
                        let off2 = (t.0.x - a.x).powi(2) + (t.0.z - a.z).powi(2) - along * along;
                        if off2 < t.1 * t.1 {
                            let half = (t.1 * t.1 - off2).sqrt();
                            let chord = ((along + half).min(len) - (along - half).max(0.0)).max(0.0);
                            dmg += self.def(t.2).map_or(0.0, |td| self.defs.dps(td, md)) * chord / v.max(f32::EPSILON);
                        }
                    }
                }
                a = b;
            }
            dmg
        };
        // each extractor of theirs we know: place, worth (what it makes until they build it again, and itself), its
        // rate, and the most a party could make of it a second (its worth over the quickest member's straight trip, as no
        // party gets there sooner): taken best bound first, a spot whose bound is under the best found is passed. Only one
        // seen: a spot guessed held by the share of theirs we hold (`present`) sent 46 of 48 parties to ground with
        // nothing on it (vs104 `present=0.02-0.24`)
        // the seconds the quickest of `team` walks to a place: from the shortest line up, ending at the first whose line is
        // longer than the best walk found (`nearest_of`). Every free member was walked to every spot, 120,715 walks of
        // v1a80 replayed to 31:11 for 10 minutes with more than 20 free
        let quickest = |team: &[(i32, Vec3, i32, f32, f32, f32, f32)], at: Vec3| -> f32 {
            crate::brain::est::walk::nearest_of(
                team.len(),
                |i| crate::brain::est::walk::secs_over(team[i].1.d2(&at), team[i].1.d2(&at), 0.0, team[i].3),
                |i| self.def(team[i].2).map_or(f32::MAX, |d| self.walk_secs(d, team[i].1, at, 0.0, team[i].3)),
            )
            .map_or(f32::MAX, |x| x.0.min(f32::MAX))
        };
        let mut spots: Vec<(Vec3, f32, f32, f32, i32, i32)> = built
            .iter()
            .filter_map(|b| {
                let x = b.2?;
                // (a dot read as an extractor has no def of its own: it is raided as the extractor it is read as. Priced
                // with none, no dot was ever a goal: skipped at the weighing, 129 of v1a201's 316 looks named one as largest)
                let md = Some(self.world.enemies.get(&b.0)?.def).filter(|&m| m >= 0).unwrap_or(mex_id);
                // its spot: the one in its reach. BARb stands its extractors 82 off the engine's spot centre (vs104: all 7
                // known at the spot + (40,72), e.g. #6163 at (5008,1776) for (4968,1704)), mining the same; matched within
                // the footprint, none of them was ever a raid target
                let sp = self.spots.iter().find(|s| s.pos.d2(&b.1) <= reach_m)?;
                let rate = sp.metal * x;
                let worth = b.3 + rate * t_c(b.1);
                let t_min = quickest(&free, b.1);
                (worth > 0.0).then(|| (b.1, worth, rate, worth / t_min.max(1.0 / FPS), md, b.0))
            })
            .collect();
        // and every other unarmed building of theirs, at what its death takes from them (`kill_worth`): a Construction
        // Turret, a converter, a Fusion is what a player's raid goes for (owner, 2026-12-08: "the high value targets are
        // enemy construction turrets, converters, advanced fusions, fusions, constructors"); extractors alone were
        // weighed, and a party passed the turrets spending their income on its way to a 2-metal extractor
        // Factories are among them (left to the army's strikes before, they were never a goal), and a Commander, with the
        // side that falls with it. An armed building isn't: it is counted as razed on the way wherever a party meets it
        // (`felled`), and as a spot of its own it would be paid twice. But one that launches nukes stands behind, met by nobody, and fires over
        // the whole map: it is a goal for what it would still kill of ours (`launcher_kills`), its own worth counted as felled
        let their_bp = self.their_bp();
        let prizes: std::cell::RefCell<BTreeMap<i32, f32>> = Default::default();
        spots.extend(built.iter().filter(|b| b.2.is_none()).filter_map(|b| {
            let e = self.world.enemies.get(&b.0)?;
            let d = self.def(e.def).filter(|d| raid_goal(d))?;
            let prize = if d.commander { self.com_prize(g, e.team) } else { 0.0 };
            if prize > 0.0 {
                prizes.borrow_mut().insert(b.0, prize);
            }
            let armed = d.is_armed() && !d.commander;
            let (worth, own) =
                if armed { (self.launcher_kills(d), 0.0) } else { (self.kill_worth(g, d, b.1, their_bp) + self.hid_worth(e, d, g.frame) + prize, b.3) };
            let rate = (worth - own) / (b.3 / self.their_m_inc.max(f32::EPSILON)).min(self.h).max(1.0 / FPS);
            let t_min = quickest(&free, b.1);
            (worth > 0.0).then(|| (b.1, worth, rate, worth / t_min.max(1.0 / FPS), d.id, b.0))
        }));
        // Only what was seen is a goal: a spot where an extractor of theirs is only forecast is for the scouts to look at
        // (`claimed_unseen`). Raided unseen, 355 of the 688 parties of v1a256-261 went to a guess; 180 of the 203 that saw their
        // spot found nothing there, 40 to 69 fighters at a time (owner, 2026-12-31: "why do you guess")
        // Their Commander, hidden: hunted where it can be, or a won game is never ended (m1v1n 30:00-40:00: 600 units stood
        // to the end while it lived at (8138,5816))
        let from = free.iter().fold(Vec3::default(), |a, m| a.add(&m.1)).scale(1.0 / free.len().max(1) as f32);
        if let (true, Some(at), Some(d)) = (hidden, self.com_hunt(f, from, sight), self.def(self.their_com)) {
            let at = Vec3::new(at.x, g.elevation(at.x, at.z), at.z);
            let prize = self.com_prize(g, -1);
            prizes.borrow_mut().insert(HUNTED, prize);
            let worth = d.value(ev) + prize;
            spots.push((at, worth, 0.0, worth / quickest(&free, at).max(1.0 / FPS), d.id, HUNTED));
        }
        // ...none that already stands under our guns: it dies to what reaches it, sooner than a party walks there. With
        // the army in their base a party of one was sent 2,600 off to a Solar the army killed a second later, ended,
        // and sent to the next: `sent / end: the target is gone` 11 times in minute 17 (v1a44, f=30487-30637).
        // Judged by the damage they do it there, not by reach alone: a Juno reaches the whole map and harms no building,
        // and from the second one stood its player had no goal left at all (v1a210 T2 from 32:39 and T0 from 34:45 with up
        // to 320 fighters free, v1a209 T1 38:42-44:02 as the lead was lost, v1a204 T3 32:44-43:37)
        let guns: Vec<(Vec3, f32, i32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).filter(|d| d.range_ground > 0.0 && !d.builder).map(|d| (o.pos, d.range_ground, d.id)))
            .collect();
        // ...nor one a goal of ours or an ally's is out for: a second party there would be paid the same worth again
        let known_spots = spots.len();
        spots.retain(|s| !is_aimed(self.army.goals(), &led, s.5));
        let taken = known_spots - spots.len();
        spots.retain(|s| {
            let Some(md) = self.def(s.4) else { return true };
            // (`s.3` is its worth over the quickest member's walk)
            !falls_first(s.0, md.health, s.1 / s.3.max(f32::EPSILON), &guns, |g| self.def(g).map_or(0.0, |d| self.defs.dps_ours(d, md)))
        });
        // ...each with the buildings by it, as one goal: the side razes a field, not one extractor and home. Taken one by one,
        // v1a198's 78 parties were told 33,000 of worth and took 5,385 (`field_from` says where a field ends)
        let speed = free.iter().map(|m| m.3).fold(0.0, f32::max);
        let mut raze: BTreeMap<i32, f32> = BTreeMap::new();
        for s in &spots {
            raze.entry(s.4).or_insert_with(|| {
                self.def(s.4).map_or(f32::MAX, |md| {
                    let dps: f32 = free.iter().filter_map(|p| self.def(p.2)).map(|d| self.defs.dps(d, md)).sum();
                    md.health / dps.max(f32::EPSILON)
                })
            });
        }
        spots.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.5.cmp(&b.5)));
        let spots_x: Vec<(Vec3, f32, f32)> = spots.iter().map(|s| (s.0, s.1, raze[&s.4])).collect();
        // a guessed one is a goal alone: nothing is known to stand by it
        let mut left: Vec<bool> = spots.iter().map(|s| s.5 >= 0).collect();
        let secs = |i: usize| spots[i].1 / spots[i].3.max(f32::EPSILON) + spots_x[i].2;
        let mut seeds: Vec<usize> = (0..spots.len()).collect();
        // (their energy first, then their build power, whatever else stands there: `doctrine`. So a field with a reactor in it is
        // one to take the reactor)
        let class: BTreeMap<i32, u8> = spots.iter().map(|s| (s.4, self.def(s.4).map_or(u8::MAX, |d| d.doctrine()))).collect();
        seeds.sort_by(|&a, &b| {
            let pays = |i: usize| spots[i].1 / secs(i);
            class[&spots[a].4].cmp(&class[&spots[b].4]).then(pays(b).total_cmp(&pays(a))).then(a.cmp(&b))
        });
        // what killing `them` is worth: each one's value, by the share of it that comes
        // (the target itself is left out: a Commander fights, and is the goal's worth already)
        let felled = |them: &[(i32, f32)], md: i32| felled_worth(&without(them, md), |d| self.def(d).map_or(0.0, |d| d.value(ev)));
        let mut fields: Vec<(Vec3, f32, f32, f32, i32, i32, Vec<(i32, Vec3, f32, i32)>, f32)> = Vec::new();
        for i in seeds {
            let s = spots[i];
            if s.5 >= 0 && !left[i] {
                continue;
            }
            let (rest, worth, t) = if s.5 < 0 { (Vec::new(), s.1, secs(i)) } else { field_from(i, &mut left, &spots_x, secs(i), speed) };
            let rest: Vec<_> = rest.into_iter().map(|j| (spots[j].5, spots[j].0, spots[j].1, spots[j].4)).collect();
            // the defenders who can be at any of its buildings while all of them fall: what a party that wins there kills
            // besides. The searches' bounds count it, or a field worth its defenders is passed before it is weighed
            let met: Vec<(Vec3, f32)> = std::iter::once((s.0, t)).chain(rest.iter().map(|r: &(i32, Vec3, f32, i32)| (r.1, t))).collect();
            let fell = felled(&them_in(&met, &[]), s.4);
            fields.push((s.0, worth, s.2, (worth + fell) / t.max(1.0 / FPS), s.4, s.5, rest, fell));
        }
        let mut spots = fields;
        // the largest field of theirs we know and what this look says of it, told with the goal: v1a198's side never went at a
        // field of 4,301 metal held by 418 at 9:00, and nothing told whether it wasn't seen or was priced away
        let largest = spots.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|s| (s.5, s.0, s.1, s.6.len() + 1));
        let is_largest = |id: i32| largest.is_some_and(|l| l.0 == id);
        let mut verdict = String::from("nothing new there");
        // the largest target with all that could go at it, for the labs while no party goes (`Army::siege`)
        let siege: std::cell::RefCell<Option<Siege>> = Default::default();
        // after a search that found no party, only the spots something changed for (see `freed`, `gone` above):
        // - a building new to us;
        // - one a gone one of theirs stood by, or by the straight way there from any free member;
        // - all of them once a member is freed: any field may be won with it
        if kept {
            let seen = &self.army.raid_weighed;
            spots.retain(|s| {
                !freed.is_empty()
                    || std::iter::once(s.5).chain(s.6.iter().map(|r| r.0)).any(|e| seen.binary_search(&e).is_err())
                    || gone.iter().any(|x| free.iter().any(|m| seg_dist(x.1, m.1, s.0) <= x.2))
            });
        }
        spots.sort_by(|a, b| class[&a.4].cmp(&class[&b.4]).then(b.3.total_cmp(&a.3)));
        // why no party went: extractors known, those no party of ours wins at, those whose worth is under the loss
        let (known, mut lost, mut dear) = (spots.len(), 0, 0);
        let mut best: Option<Goal> = None;
        let mut best_class = u8::MAX;
        // the fronts of our side, each with who holds it, and what comes to them: a goal that takes from one is charged what
        // that front loses without them, an ally's as our own (`front_without`)
        let front_mix = self.enemy_mix();
        let fronts: Vec<super::team::Front> = std::iter::once((self.army.front.get(), self.front_body()))
            .chain(super::team::fronts_of_allies(g))
            .filter(|x| x.0 .1 > 0.0)
            .collect();
        let bodies: Vec<Vec<(i32, f32)>> = fronts.iter().map(|x| x.1.iter().map(|u| (u.1, 1.0)).collect()).collect();
        let us_all = super::econ::merge_kinds(&free.iter().map(|p| (p.2, 1.0)).collect::<Vec<_>>());
        self.time_part("raidp.setup", &mut t_setup);
        let mut t_loop = std::time::Instant::now();
        for (at, worth, rate, bound, md, id, rest, fell) in spots {
            let mut tq = std::time::Instant::now();
            let Some(mdef) = self.def(md) else { continue };
            let floor = best.as_ref().map_or(0.0, |b| b.v);
            // one that comes first in our doctrine is won: no other is looked at
            if class[&md] > best_class {
                if verdict.starts_with("nothing") {
                    verdict = format!("not looked at: a goal of class {best_class} comes before class {}", class[&md]);
                }
                break;
            }
            if bound <= floor {
                if verdict.starts_with("nothing") {
                    verdict = format!("not looked at: the goal chosen pays more a second ({floor:.1})");
                }
                continue;
            }
            // the most any party makes of the field a second: its worth as forecast over the quickest trip there and the
            // time all of them take to raze it (`bound`; fewer and slower ones take longer). One at no more than nothing, or than the best found, is passed unweighed: 184 of 512 won with all and
            // went through 7 weighs each, every one coming out under nothing, 44 ms of a 53 ms search (g8v8b t0 replayed, 22:00)
            // what parties like this one did, by what they were sent for and their own worth (`party_does`)
            let takes = |gain: f32, party: f32| party_does(&self.army.raid_each, (0, 1), gain, gain, party);
            let gain = worth + fell;
            let t_least = (gain / bound.max(f32::EPSILON)).max(1.0 / FPS);
            if gain / t_least <= floor {
                dear += 1;
                if is_largest(id) {
                    verdict = format!("pays {:.1} a second by the quickest, the best found {floor:.1}", gain / t_least);
                }
                continue;
            }
            // what stands at the first building itself meets any party there (every walk's ticks end with it, and a tick
            // only adds to what meets it): all of them beaten by that alone are beaten by the walk too, and no route is
            // asked. Weighed with the route and every tick of the walk, 293 of 319 spots were `lost at` each search,
            // 20-60 ms a search, 60 a minute (g8v8a replayed, t0 at 21:00-22:00)
            self.time_part("raidp.head", &mut tq);
            let there = them_at(at, raze[&md]);
            self.time_part("raidp.them", &mut tq);
            let lost_there = !there.is_empty() && self.force_of(&us_all, &there).strength() <= self.force_of(&there, &us_all).strength();
            self.time_part("raidp.force", &mut tq);
            if lost_there {
                lost += 1;
                if is_largest(id) {
                    verdict = format!("all {} lose to what stands there", free.len());
                }
                continue;
            }
            // our own first: an ally's is called only where ours are too few, or worth more with it. Then
            // fastest first: they get there before an answer and back out of it (sorted for the spots weighed only: for
            // every spot, 512 sorts of the army a search, g8v8b t0 replayed, 22:00)
            let mut cands = free.clone();
            let own = |u: i32| self.world.own.contains_key(&u);
            // (a guessed building has no id to call an ally by)
            cands.retain(|p| id >= 0 || own(p.0));
            cands.sort_by(|a, b| own(b.0).cmp(&own(a.0)).then(b.3.total_cmp(&a.3)).then(a.1.d2(&at).total_cmp(&b.1.d2(&at))));
            // the first `k` of them sent at the field's first building and the `n` after it: (time to the end, our strength,
            // theirs, what the towers on the way take, the way). They gather where most of them
            // stand (`musters`), on ground that is stood on, and set out together: with no tower on the way a party had no leg but
            // the target itself, and came to it one by one
            let weigh = |k: usize, n: usize| -> Weighed {
                let picked = &cands[..k];
                let hs = picked.iter().map(|p| p.3).fold(f32::MAX, f32::min);
                let slow = picked.iter().min_by(|a, b| a.3.total_cmp(&b.3)).map_or(0, |p| p.2);
                let pad = crowd_half(picked.iter().map(|p| p.6));
                let c = musters(picked.iter().map(|p| (p.1, p.4)), at);
                let mut path = self.legs_on_ground(c, route(c, at, pad), &picked.iter().map(|p| p.2).collect::<Vec<_>>());
                let gather = picked.iter().map(|p| p.1.d2(&c)).fold(0.0, f32::max);
                let walk = path.iter().fold((c, 0.0), |(a, l), &b| (b, l + a.d2(&b))).1;
                let (pm, php) = picked.iter().fold((0.0, 0.0), |(m, h), p| (m + p.4, h + p.5));
                let hit = walk_fire(c, &path, slow, hs).min(php) * pm / php.max(f32::EPSILON);
                let us = super::econ::merge_kinds(&picked.iter().map(|p| (p.2, 1.0)).collect::<Vec<_>>());
                // who of theirs meets them: whoever can reach a building before it falls, counted from their coming there
                let falls = |md: &Def| {
                    md.health / picked.iter().filter_map(|p| self.def(p.2)).map(|d| self.defs.dps(d, md)).sum::<f32>().max(f32::EPSILON)
                };
                let mut there = falls(mdef);
                let mut met = vec![(c, tick), (at, there)];
                let mut last = at;
                for r in &rest[..n] {
                    // along: between two buildings of one field, straight
                    there += last.d2(&r.1) / hs.max(f32::EPSILON) + self.def(r.3).map_or(0.0, falls);
                    met.push((r.1, there));
                    last = r.1;
                }
                let legs: Vec<(Vec3, Vec3)> = if hs * tick > 0.0 {
                    std::iter::once(c).chain(path.iter().copied()).zip(path.iter().copied()).collect()
                } else {
                    Vec::new()
                };
                let them = them_in(&met, &legs);
                if k > 1 {
                    path.insert(0, c);
                }
                let t = (gather + walk) / hs.max(f32::EPSILON) + there;
                let fell = felled(&them, md);
                if is_largest(id) && k == cands.len() && n == rest.len() {
                    let gain = worth + fell;
                    let worth = takes(gain, cands.iter().map(|p| p.4).sum());
                    *siege.borrow_mut() = Some(Siege { id, at, worth, them: them.clone(), us: us.clone() });
                }
                (t, self.force_of(&us, &them).strength(), self.force_of(&them, &us).strength(), hit, path, fell, them)
            };
            // up to every free fighter of the side: those that make the goal pay most go (`hunters_sent`)
            let k_most = cands.len();
            // a field held too strongly is taken in part: half its buildings, and half again, while all of them lose there
            let mut n = rest.len();
            let mut all = weigh(k_most, n);
            while all.1 <= all.2 && n > 0 {
                n /= 2;
                all = weigh(k_most, n);
            }
            self.time_part("raidp.all", &mut tq);
            if all.1 <= all.2 {
                if is_largest(id) {
                    verdict = format!("{k_most} of {} lose: us={:.0} them={:.0}", cands.len(), all.1, all.2);
                }
                if k_most < cands.len() {
                    dear += 1;
                } else {
                    lost += 1;
                }
                continue;
            }
            let now = worth - rest.iter().map(|r| r.2).sum::<f32>();
            let worth_f = now + rest[..n].iter().map(|r| r.2).sum::<f32>();
            let known_k: std::cell::RefCell<BTreeMap<usize, Weighed>> = std::cell::RefCell::new(BTreeMap::from([(k_most, all)]));
            let ask = |k: usize| -> Weighed {
                if let Some(w) = known_k.borrow().get(&k) {
                    return w.clone();
                }
                let w = weigh(k, n);
                known_k.borrow_mut().insert(k, w.clone());
                w
            };
            // what `k` of them make of it a second: (value, worth and loss by the book, their time away, the loss forecast)
            let value = |k: usize| -> (f32, f32, f32, f32, f32, f32) {
                let (t, a, b, hit, _, fell, met) = ask(k);
                // the field's buildings, and those who come to hold it: a party that wins has killed them. Counted by the
                // buildings alone, against our whole loss, the largest field was turned down on 57 of v1a201's looks though
                // we won there (22:53: 18,496 strong against 9,289, `v` below nothing), and single units went to empty spots
                let gain = worth_f + fell;
                let party_m: f32 = cands[..k].iter().map(|p| p.4).sum();
                let loss = party_m * (1.0 - (1.0 - (b / a).powi(2)).max(0.0).sqrt()) + hit;
                // the forecast weighed by what the parties before it did: this one's forecast is one more outcome beside
                // theirs, so with none ended it stands as it is, and each party that took less or lost more than it was
                // weighed at moves the next. Forecast alone, every party was weighed as if the last had done what it was
                // sent for: 13 of 15 beaten where they stood, the whole army of 3 and then of 4 sent at a Construction
                // Turret by their start on `loss=122` and `loss=98` and lost (v1a32 f=8077-12247; 2,438 metal lost for
                // 238 by 9:00)
                let worth_b = takes(gain, party_m);
                let loss_b = party_does(&self.army.raid_each, (2, 3), loss, gain, party_m).min(party_m.max(loss));
                // and what every front they leave loses without them, as a hunt is charged (v1a205 10:17: 25 fighters bound to
                // a far goal for 379 s while two bases fell). What they would have earned meanwhile was charged as well
                // until v1a210, by our fighters' record a second: it grew with each unit and second, so 272 of v1a209's
                // 282 priced goals gained more than they lost and were refused, 131 fighters for 20 buildings at 29:00 among
                // them, while two armies stood 24 minutes with no enemy in reach
                let ids: Vec<i32> = cands[..k].iter().map(|p| p.0).collect();
                // (a side's strength goes with its number: the part of it that isn't on the attack out already)
                let on_it = |u: i32| self.army.out.as_ref().is_some_and(|p| p.has(u));
                let fresh = cands[..k].iter().filter(|p| !on_it(p.0)).map(|p| p.4).sum::<f32>() / party_m.max(f32::EPSILON);
                // - and what the hunts it calls off were told to gain (`hunts_cost`)
                let held = fronts_lost(&fronts, &ids, |i, gone| self.front_without(fronts[i].0, &bodies[i], gone, &front_mix, &met, t))
                    + hunts_cost(&ids, &self.army.hunt, &self.army.hunt_gain)
                    + goal_cost(&ids, self.army.out.as_ref(), t, f, a * fresh > b, party_m);
                (goal_pays(a > b, worth_b, loss_b, held, t), worth_b, loss_b, held, loss, gain)
            };
            // as many go as make the most of it, from the fewest that win up. The fewest alone win by a hair and are
            // told to lose nearly all they are: most fields came out `worth under loss` by that count alone
            let k = hunters_sent(fewest_that_win(k_most, |k| { let w = ask(k); w.1 > w.2 }), k_most, |k| value(k).0);
            self.time_part("raidp.halve", &mut tq);
            let (t, a, b, hit, path, fell, _) = ask(k);
            let (v, worth, loss, held, loss_f, gain) = value(k);
            if v <= 0.0 {
                dear += 1;
            }
            if is_largest(id) {
                verdict = format!("{k} for {} of it: v={v:.1} worth={worth:.0}/{gain:.0} fell={fell:.0} loss={loss:.0} held={held:.0} t={t:.0} us={a:.0} them={b:.0}", n + 1);
                // what each front they leave is charged: its stake, what comes there, who holds it with and without them, the charge
                let ids: Vec<i32> = cands[..k].iter().map(|p| p.0).collect();
                for (f, body) in fronts.iter().zip(&bodies) {
                    let gone = taken_from(f, &ids);
                    if gone.is_empty() {
                        continue;
                    }
                    let left = self.force_of(&without_kinds(body, &gone), &front_mix).strength();
                    let cost = self.front_without(f.0, body, &gone, &front_mix, &ask(k).6, t);
                    let with = self.force_of(body, &front_mix).strength();
                    verdict.push_str(&format!(" front(stake={:.0} comes={:.0} with={with:.0} left={left:.0} n={}-{} cost={cost:.0})", f.0 .0, f.0 .1, f.1.len(), gone.len()));
                }
            }
            if v > floor {
                let round = path.len() - 1 - usize::from(k > 1);
                best_class = class[&md];
                best = Some(Goal {
                    t,
                    v,
                    at,
                    id,
                    party: cands[..k].iter().map(|p| (p.0, p.2, p.1, p.4)).collect(),
                    weighed: (gain, loss_f),
                    odds: (a, b, (worth - loss) / t.max(1.0)),
                    now,
                    field: rest[..n].iter().map(|r| (r.0, r.1, r.2)).collect(),
                    path,
                    note: format!(
                        "{} worth={worth:.0}/{gain:.0} fell={fell:.0} rate={rate:.2} t_c={:.0} loss={loss:.0}/{loss_f:.0} held={held:.0} walk_fire={hit:.0} round={round} t={t:.0} us={a:.0} them={b:.0} hp={:.0} field={}/{}",
                        mdef.name,
                        t_c(at),
                        mdef.health,
                        n + 1,
                        rest.len() + 1
                    ),
                });
            }
            self.time_part("raidp.tail", &mut tq);
        }
        self.time_part("raidp.loop", &mut t_loop);
        let largest_id = largest.map(|l| l.0);
        let largest = largest.map_or(if taken > 0 { format!("taken, all {taken}") } else { String::from("none") }, |l| format!("{:.0} in {} at ({:.0},{:.0}): {verdict}", l.2, l.3, l.1.x, l.1.z));
        // a base that needs these very units is not left for the goal: the same question as ends one on its way
        // (and with no goal found, our free fighters alone: they are ordered to the base too)
        let all: Vec<(i32, Vec3, i32)> = best.as_ref().map_or(Vec::new(), |b| b.party.iter().map(|p| (p.0, p.2, p.1)).collect());
        let (to, takes_m) = best.as_ref().map_or((Vec3::default(), 0.0), |b| (b.at, b.weighed.0));
        let md = best.as_ref().and_then(|b| self.world.enemies.get(&b.id)).map_or(mex_id, |e| e.def);
        let raze_s = raze.get(&md).copied().unwrap_or(0.0);
        let call = self.home_calls(g, f, &all, to, raze_s, takes_m, |p, legs| them_in(&[(p, tick)], legs), || super::team::side_of_base(g)).ok();
        let held_home = call.as_ref().filter(|h| h.called.iter().any(|u| all.iter().any(|m| m.0 == *u)));
        if let Some(h) = &call {
            g.log(&format!("[ANV-RAIDP] f={f} {} {}", if held_home.is_some() { "kept" } else { "home" }, h.said));
        }
        // the units are this goal's only once claimed: another of our AIs chose them in this same moment, and has them. Asked
        // again at the next look, with those left
        if let Some(b) = best.as_ref().filter(|_| held_home.is_none()) {
            let units: Vec<i32> = b.party.iter().map(|p| p.0).collect();
            if !self.takes(g, &units) {
                g.log(&format!("[ANV-RAIDP] f={f} claimed n={} to ({:.0},{:.0}): an ally's goal took some of them first", units.len(), b.at.x, b.at.z));
                return;
            }
        }
        // the siege is the last look's, until a party goes at it, a goal out has it, or its building is gone
        let went = best.as_ref().filter(|_| held_home.is_none()).map(|b| b.id);
        let enemies = &self.world.enemies;
        self.army.siege = siege
            .into_inner()
            .or(self.army.siege.take())
            .filter(|s| Some(s.id) != went && largest_id == Some(s.id) && (s.id < 0 || enemies.contains_key(&s.id)));
        match best.filter(|_| held_home.is_none()) {
            Some(Goal { v, t, at, id, party, weighed, odds, now, mut field, path, note }) => {
                // the prize is told apart from what is razed (`raid_prize`)
                let prizes = prizes.into_inner();
                let prize_of = |e: i32| prizes.get(&e).copied().unwrap_or(0.0);
                let prize = prize_of(id) + field.iter().map(|x| prize_of(x.0)).sum::<f32>();
                field.iter_mut().for_each(|x| x.2 -= prize_of(x.0));
                let (weighed, now) = ((weighed.0 - prize, weighed.1), now - prize_of(id));
                // what stands on the party where it gathers, as the end check reads it a tick on
                let pc = party.iter().fold(Vec3::new(0.0, 0.0, 0.0), |s, p| s.add(&p.2)).scale(1.0 / party.len().max(1) as f32);
                let (ours, allies): (Vec<_>, Vec<_>) = party.iter().copied().partition(|p| self.world.own.contains_key(&p.0));
                g.log(&format!(
                    "[ANV-RAIDP] f={f} sent n={} of {} to ({:.0},{:.0}) v={v:.1} {note} allies={} from=({:.0},{:.0}) here=[{}] legs=[{}] largest={largest} units={:?}",
                    party.len(),
                    free.len(),
                    at.x,
                    at.z,
                    allies.len(),
                    pc.x,
                    pc.z,
                    them_at(pc, tick)
                        .iter()
                        .map(|&(k, w)| format!("{}:{w:.2}", self.def(k).map_or("?", |d| d.name.as_str())))
                        .collect::<Vec<_>>()
                        .join(","),
                    // each place it waits at and how far that lies out of the nearest known gun's reach
                    path.iter().map(|&p| format!("({:.0},{:.0}):{:.0}", p.x, p.z, clear_of(&towers, p))).collect::<Vec<_>>().join(","),
                    // who goes, allies' too: `stop_gates.raids_closed` tells one sent to two goals
                    party.iter().map(|p| p.0).collect::<Vec<_>>()
                ));
                {
                    // the raid in chat, by its kinds (in-game names, `Def::human`)
                    let kinds = party.iter().map(|p| self.def(p.1).map_or("unit", |d| d.human.as_str()));
                    let line = super::remarks::raid(&super::remarks::units(kinds), &super::remarks::place(at, g.map_size()));
                    self.chat(g, f, crate::game::Hear::Allies, &line);
                }
                // walked leg by leg round the towers, together: each member is given the first leg only, and the next
                // once every member stands idle at this one (`raid_gather`, on the engine's idle event; never an
                // attack-move). Given the whole way queued, each walked it at its own speed and they came strung out
                let mut legs: std::collections::VecDeque<Vec3> = path.iter().copied().collect();
                // - and lined up before they go in: the last stop before the building is where the first gun of theirs we know
                //   the place of begins to reach (one unseen for so long that it may have walked its own reach isn't known)
                if let Some(end) = legs.pop_back() {
                    let from = legs.back().copied().unwrap_or(pc);
                    let guns: Vec<(Vec3, f32)> = armed.iter().filter(|e| e.4 <= e.2).map(|e| (e.1, e.2)).collect();
                    if let Some(p) = line_up(from, end, &guns) {
                        let kinds: Vec<i32> = party.iter().map(|m| m.1).collect();
                        let to: Vec<Vec3> = self.legs_on_ground(from, vec![p, end], &kinds);
                        g.log(&format!("[ANV-RAIDP] f={f} lines up at ({:.0},{:.0}), {:.0} before ({:.0},{:.0})", p.x, p.z, p.d2(&end), end.x, end.z));
                        legs.extend(to);
                    } else {
                        legs.push_back(end);
                    }
                }
                let first = legs.pop_front();
                // the army hands each member to the raid before the raid orders it (`Brain::chain`; sim chain6 f=8077: a
                // Rover ordered by the raid while the army still held it)
                // - and one in contact is micro's till that ends: told its leg then (`raid_gather`, `raid_told`). Ordered
                // here all the same, the Pawn #4927 was refused (sim vl10 f=29257, the insubordination stop at 16:15)
                self.army.raid_at = at;
                self.army.raid_pays = (v * t, f.saturating_add((t * FPS) as i32));
                self.army.raid_odds = odds;
                // the smaller attack it replaces is off: whom it doesn't take is free again
                if let Some(p) = self.army.out.take() {
                    g.log(&format!("[ANV-RAIDP] f={f} end n={} spot ({:.0},{:.0}): called off for another", p.raid.len() + p.raid_allies.len(), p.raid_at.x, p.raid_at.z));
                    self.army.rested.extend(p.raid.keys().filter(|u| !ours.iter().any(|m| m.0 == **u)));
                }
                for &(u, ..) in &ours {
                    self.army.hunt.remove(&u);
                    self.army.hunt_guard.remove(&u);
                    self.army.raid.insert(u, at);
                }
                // members left the body: a jammer walking with one goes back to the body (`jams_join`)
                self.due.push(super::Due::Jams);
                self.army.raid_open = Some((weighed.0, weighed.1, party.iter().map(|p| (p.0, p.3)).collect()));
                self.army.raid_prey = (id >= 0).then_some(id);
                self.army.raid_hunt = id == HUNTED;
                self.army.raid_prize = prize;
                self.army.raid_musters = party.len() > 1;
                self.army.raid_now = now;
                self.army.raid_razed = 0.0;
                self.army.raid_field = field;
                self.army.raid_allies = allies.iter().map(|p| (p.0, (p.1, p.2))).collect();
                self.army.raid_legs = legs;
                self.raid_leg_to(f, first);
                // (sent once the party's line is known, where its first stop is the last)
                for u in self.army.raid.keys().copied().collect::<Vec<_>>() {
                    if let Some(p) = first.filter(|_| !self.army.raid_goes.contains_key(&u) && self.commander(u) == "raid") {
                        self.army_move(g, u, self.line_place(u, p), "raid");
                    }
                }
                self.army.raid_sent = f;
                self.army.raid_dared = 0.0;
                self.army.raid_key = None;
                // told at once: an ally that weighs its goal in this same frame counts none of these too
                self.tell_calls(g);
            }
            None => {
                g.log(&format!(
                    "[ANV-RAIDP] f={f} none: free={} towers={} buildings={} extractors={} on spots={known} lost at={lost} worth under loss={dear} why: {why}; pool={}+{allied} away={}({}) bound={bound} foe={} beaten={}; largest={largest}",
                    free.len(),
                    towers.len(),
                    built.len(),
                    built.iter().filter(|b| b.2.is_some()).count(),
                    self.army.members.len(),
                    self.army.members.iter().filter(|u| self.army.away(u)).count(),
                    self.army.away_as(),
                    foe_on.get(),
                    beaten.get()
                ));
                self.army.raid_key = Some(armed_now);
                // every building known now is weighed: the new ones just now, the rest before (bounded by what is known)
                let mut ids: Vec<i32> = built.iter().map(|b| b.0).chain(guessed.iter().map(|x| x.0)).chain(hidden.then_some(HUNTED)).collect();
                ids.sort_unstable();
                self.army.raid_weighed = ids;
                self.army.raid_free = free_ids;
            }
        }
        // whoever a base called goes there, whether a goal was kept back for it, sent beside it, or none was found
        if let Some(call) = &call {
            self.home_send(g, call);
        }
    }

    /// Their buildings seen, labs aside: what we know of their economy.
    pub fn their_eco_seen(&self) -> f32 {
        self.world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| !d.mobile && !d.factory)
            .map(|d| d.cost_m)
            .sum()
    }

    /// A look at their base, as a player sends one: the part of their economy we only guess is metal the army's every
    /// decision may misread as army (rs094 7:00: `eco=3513` guessed, BARb's buildings 5025, `budget=2279` against a real
    /// army of 973, and the army on defend while 1.6x theirs). One member goes to look when that guessed metal is worth
    /// more than the member put at risk in their base; the one that ties up the least metal for the trip (its value x
    /// its travel time) goes. It looks at their base's centre, then at the spots of their box not yet looked at, one
    /// line of sight apart, until something new is seen.
    /// Their labs seen (whose, where), how many of their players' bases they show, and how many players they are. In a
    /// team game each enemy player has a base (rs278 8v8: after the first lab seen at the front every scout went round it,
    /// (7556,4719) and the box points nearest, while seven bases stood unseen deeper in their box). Their players are in
    /// the start script, their colours in sight (`Enemy::team`); alone, any lab is theirs
    fn bases_found(&self, g: &Game) -> (Vec<(i32, Vec3)>, usize, usize) {
        let their_players = self
            .setup
            .team_ally
            .values()
            .filter(|&&a| a != g.ally)
            .count()
            .max(1);
        let mut labs: Vec<(i32, Vec3)> = self
            .world
            .enemies
            .values()
            .filter(|e| self.def(e.def).is_some_and(|d| d.factory && !d.mobile))
            .map(|e| (e.team, e.pos))
            .collect();
        // and those seen and since killed (`their_built`, no player known: in a team game they show no base of one player):
        // a base found stays found when its lab dies, as a player knows where it stood. Live labs alone, the kill of
        // Liduric's only Vehicle Plant at 17:39 sent every scout back to the starts round it, one Blitz look at a time,
        // to 25:00, while his commander stood at (8,9) in his box's corner and 200 of ours attacked the empty base
        // (sim sc25_1 on the recorded Liduric; owner, 2026-12-20: "without any attempts at finding enemy buildings")
        labs.extend(
            self.their_built
                .iter()
                .filter(|(id, x)| x.2 && !self.world.enemies.contains_key(id))
                .map(|(_, x)| (-1, x.0)),
        );
        let found = if their_players == 1 {
            usize::from(!labs.is_empty())
        } else {
            labs.iter()
                .filter(|l| l.0 >= 0)
                .map(|l| l.0)
                .collect::<std::collections::BTreeSet<i32>>()
                .len()
        };
        (labs, found, their_players)
    }

    /// A look at `at` with sight `los` on frame `f`: the looks it holds inside it are dropped, so the list is bounded by
    /// the map's area over a sight's, never by the game's length (a place looked at again replaces its old look)
    pub(crate) fn look_at(looked: &mut Vec<(Vec3, f32, i32)>, at: Vec3, los: f32, f: i32) {
        looked.retain(|(l, r, _)| l.d2(&at) + r > los);
        looked.push((at, los, f));
    }

    /// A side is out when its commanders are dead (deathmode com, the game's default)
    pub(crate) fn com_ends(&self) -> bool {
        self.setup.modoption("deathmode").is_none_or(|m| m == "com")
    }

    /// Whether losing our Commander loses the game: no ally's Commander is left alive to keep the side in (deathmode com,
    /// BAR `game_team_com_ends.lua`: a side falls with its last one), or each player falls with their own (`own_com`).
    /// Every Commander's death was priced as the whole game before, so in a 4v4 each of the four stayed home for a loss
    /// three others stood against (the review of 2026-12-27)
    pub(crate) fn com_last(&self) -> bool {
        super::com_is_all(
            self.setup.modoption("deathmode"),
            self.world.ally_mob.values().any(|&k| self.def(k).is_some_and(|d| d.commander)),
        )
    }

    /// How many Commanders keep us in the game, ours among them: our allies' alive too, unless each player falls with their own
    /// (`com_last`)
    pub(crate) fn coms_standing(&self) -> usize {
        let allies = self.world.ally_mob.values().filter(|&&k| self.def(k).is_some_and(|d| d.commander)).count();
        if self.com_last() { 1 } else { 1 + allies }
    }

    /// What falls with the Commander of `team` of theirs: (its side, the game). A player whose Commander we saw die
    /// (`coms_dead`) counts as out unless one of theirs is known again: a decoy looks like a Commander until it dies
    pub(crate) fn their_com_takes(&self, g: &Game, team: i32) -> (bool, bool) {
        if !self.com_ends() {
            return (false, false);
        }
        let known = |t: i32| self.world.enemies.values().any(|e| e.team == t && self.def(e.def).is_some_and(|d| d.commander));
        super::com_takes(team, g.ally, &self.setup.team_ally, |t| self.coms_dead.contains(&t) && !known(t))
    }

    /// What falls with the Commander of `team` beside itself: the known worth of its side when it is that side's last, and
    /// all we own when the game ends with it, which is ours to keep. Nothing while others of its side stand
    fn com_prize(&self, g: &Game, team: i32) -> f32 {
        let (side, game) = self.their_com_takes(g, team);
        if !side {
            return 0.0;
        }
        let ev = self.defs.e_per_m;
        let worth = |d: i32| self.def(d).filter(|d| !d.commander).map_or(0.0, |d| d.value(ev));
        let theirs: f32 = self.world.enemies.values().map(|e| worth(e.def)).sum();
        let ours: f32 = if game { self.world.own.values().filter(|o| o.done).map(|o| worth(o.def)).sum() } else { 0.0 };
        theirs * self.side_share(g, team) + ours
    }

    /// Whether a base of our side's needs `party` (id, place, kind) more than its goal at `spot`, `raze_s` to raze once
    /// there and still worth `to_take`: said as a log line, `None` when not. Asked of each group of theirs seen on ground
    /// our side holds: those at hand without the party lose to it, with the party they win, and what it razes between the
    /// party's coming now and its coming after the goal is worth more than the goal (`home_first`). v1a205 11:30-13:28:
    /// a base, a hill and two Commanders fell, 13,767 lost for 3,097, while 25 fighters went on to a goal they never reached.
    /// At hand: the guns that reach it now, and those called there already; our free fighters who can be there as soon are called with the party's, the nearest
    /// first. With no party (`party` empty, no goal worth going to) the free ones alone are asked about. Counted by who could walk there, T3's last base fell at v1a206 24:53 with no call:
    /// T1's army of 18,863 metal stood 2,500 off, bound for an extractor across the map. `Err`: why nobody is called, of
    /// the largest group. With the line, who is called: the fewest that win there
    fn home_calls(
        &self,
        g: &Game,
        f: i32,
        party: &[(i32, Vec3, i32)],
        spot: Vec3,
        raze_s: f32,
        to_take: f32,
        them: impl Fn(Vec3, &[(Vec3, Vec3)]) -> Vec<(i32, f32)>,
        allies: impl Fn() -> Vec<(i32, Vec3, i32)>,
    ) -> Result<HomeCall, Option<(&'static str, String)>> {
        let mut foes = self.foes_on_our_ground(true);
        // only those who hit a building within the last decision: in 467 of the 699 calls of v1a247 to v1a254 none had been hit in the 10 s
        // before; they were 61 % of all the calls' cost and held 25 % of what fell there in the next 60 s (`hurt_now.py`)
        // - a building of any of our four: who leads the side's attack has everyone's fighters with it. Knowing only who hit its own, it let 36,000
        //   metal of them gather for two minutes with no enemy near, while 14,000 to 18,000 of theirs razed the other three's
        //   bases (v1a265, 24:30-26:30; lost at 29:04, the larger army ours until 26:00)
        let (rate, hit) = super::team::hitters_of(g);
        foes.retain(|x| hit.get(&x.0).is_some_and(|l| f - l <= REDECIDE_FRAMES));
        if foes.is_empty() {
            return Err(None);
        }
        let idle: Vec<(i32, Vec3, i32)> = (self.army.members.iter())
            .filter(|u| !self.army.away(u) && !self.army.joined.contains_key(u) && !self.army.post_rid.contains_key(u) && !party.iter().any(|m| m.0 == **u))
            .filter_map(|u| self.world.own.get(u).map(|o| (*u, o.pos, o.def)))
            .filter(|m| self.def(m.2).is_some_and(|d| d.is_armed() && !d.commander && !d.flies))
            .collect();
        // - and our allies' that are bound to nothing: the base is the side's. Each asking its own alone, a call was refused as
        //   lost at 7:28, 9:49 and 11:08 of v1a225 with 1,019, 1,770 and 1,870 metal of the four's fighters within 2,500 of
        //   518, 829 and 951 of theirs
        let mates: Vec<(i32, Vec3, i32)> = allies()
            .into_iter()
            .filter(|m| !party.iter().any(|p| p.0 == m.0) && !self.army.home.iter().any(|h| h.us.contains(&m.0)))
            .filter(|m| self.def(m.2).is_some_and(|d| d.is_armed() && !d.commander && !d.flies))
            .collect();
        // (the call is timed by our own slowest, by theirs only where we have none)
        let lead = [party, &idle[..], &mates[..]].into_iter().find(|l| !l.is_empty()).ok_or(None)?;
        let lead = lead.iter().filter_map(|m| self.def(m.2).map(|d| (m.1, d))).min_by(|a, b| a.1.speed.total_cmp(&b.1.speed)).ok_or(None)?;
        let mut stays: Option<(f32, &'static str, String)> = None;
        // the allies in the party: gone from the base with it, so none of them is counted at hand
        let lent: Vec<(i32, Vec3)> = party.iter().filter(|m| !self.world.own.contains_key(&m.0)).map(|m| (m.2, m.1)).collect();
        let record = self.fought_record(f);
        self.count_comers();
        let ev = self.defs.e_per_m;
        let ours: Vec<(Vec3, &Def)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .map(|o| (o.def, o.pos))
            .chain(self.world.ally_bld.values().copied())
            .filter_map(|(k, p)| self.def(k).filter(|d| !d.mobile).map(|d| (p, d)))
            .collect();
        let mut told: Vec<(Vec3, f32)> = Vec::new();
        for &(foe_id, at, d) in &foes {
            // (one group is asked about once: those within its guns' reach stand with it)
            if told.iter().any(|t| t.0.d2(&at) <= t.1) {
                continue;
            }
            told.push((at, d.range_ground));
            let now = self.walk_secs(lead.1, lead.0, at, lead.1.range_ground, lead.1.speed);
            let foe = them(at, &[]);
            // at hand: a gun that reaches them now, and who is called there already. One whose order would end there is not: in v1a255 at 19:23
            // 20 counted as there within 81 s, so nobody was called; the base was gone in 40, with 6 to 12 of ours near it and
            // 10,000 metal within 2,500. It can be called itself
            let reaches = |p: Vec3, k: i32| self.def(k).is_some_and(|d| d.is_armed() && !d.commander && p.d2(&at) <= d.range_ground);
            let is_called = |u: i32| self.army.home.iter().any(|h| h.at.d2(&at) <= d.range_ground && h.us.contains(&u));
            let mine = self.army.members.iter().filter(|u| !party.iter().any(|m| m.0 == **u)).filter_map(|u| self.world.own.get(u));
            let allies = beyond(&self.allies_by(at, 0.0), lent.iter().filter(|x| reaches(x.1, x.0)).map(|x| x.0));
            // (where one ally stands isn't known, only how many of a kind reach it: the called beyond those are still on their way)
            let called: Vec<(i32, f32)> = self.world.ally_mob.iter().filter(|m| is_called(*m.0)).map(|m| (*m.1, 1.0)).collect();
            let on_way = beyond(&called, allies.iter().flat_map(|a| std::iter::repeat_n(a.0, a.1 as usize)));
            let near: Vec<(i32, f32)> = mine
                .filter(|o| self.def(o.def).is_some_and(|d| at_hand(o.pos, at, d.range_ground, is_called(o.id))))
                .map(|o| (o.def, 1.0))
                .chain(allies)
                .chain(on_way)
                .chain(ours.iter().filter(|(p, d)| reaches(*p, d.id)).map(|(_, d)| (d.id, 1.0)))
                .collect();
            let walk = |d: &Def, a: Vec3, b: Vec3, t: f32| {
                if self.line_own(d, a, b, d.range_ground) > t { f32::INFINITY } else { self.walk_own(d, a, b, d.range_ground) }
            };
            // a gun of ours they can't get to before help is there fires, but takes none of their fire (`meets`): its health is no part of ours
            let reach = foe.iter().filter_map(|x| self.def(x.0)).map(|d| (d.range_ground, d.speed)).fold((0.0f32, 0.0f32), |a, b| (a.0.max(b.0), a.1.max(b.1)));
            let far: f32 = ours.iter().filter(|(p, d)| reaches(*p, d.id) && !meets(p.d2(&at), reach, now)).map(|x| x.1.health).sum();
            let ours_there = |us: &[(i32, f32)], foe: &[(i32, f32)]| {
                let f = self.force_of(us, foe);
                Force { hp: (f.hp - far).max(0.0), ..f }.strength()
            };
            let wins = |us: &[(i32, f32)], foe: &[(i32, f32)]| {
                let us = super::econ::merge_kinds(us);
                ours_there(&us, foe) > self.force_of(foe, &us).strength()
            };
            // whom it can call: the party, and our free ones there as soon as it (those with their guns on it already are at hand)
            let may = idle.iter().chain(&mates).filter(|m| {
                self.def(m.2).is_some_and(|d| m.1.d2(&at) > d.range_ground && walk(d, m.1, at, now) <= now)
            });
            // - those whose way is clear first, then the nearest; whom the others meet on their way is fought too (as a goal's
            //   party weighs its legs). Weighed against the group at the base alone, 456 of the 796 called that died in v1a222
            //   and 189 of the 428 of v1a223 fell short of it, where other guns stood already when they were called
            let count = |foe: &[(i32, f32)]| foe.iter().map(|x| x.1).sum::<f32>();
            let may: Vec<(i32, Vec3, i32)> = party.iter().chain(may).copied().collect();
            let (may, clear) = clear_first(may, at, |leg| count(&them(at, &[leg])) > count(&foe));
            let met = |some: &[(i32, Vec3, i32)]| them(at, &some.iter().map(|m| (m.1, at)).collect::<Vec<_>>());
            let with = |some: &[(i32, Vec3, i32)]| near.iter().copied().chain(some.iter().map(|m| (m.2, 1.0))).collect::<Vec<_>>();
            // what a call of these costs: their share of the fight, all at hand and called in it, and their time away
            let cost = |some: &[(i32, Vec3, i32)]| {
                let (us, foe) = (super::econ::merge_kinds(&with(some)), met(some));
                let (a, b) = (ours_there(&us, &foe), self.force_of(&foe, &us).strength());
                let m: f32 = us.iter().filter_map(|x| self.def(x.0).map(|d| d.value(ev) * x.1)).sum();
                let gone: Vec<(f32, f32, f32)> = some.iter().filter_map(|m| self.def(m.2)).map(|d| (self.fighter_value(d).max(0.0), d.value(ev), now)).collect();
                m * even_loss(a, b) + time_away(&gone, self.h, record)
            };
            let called = first_worth_most(&may, clear, |some| wins(&with(some), &met(some)), cost);
            // (those met on the way, told with the call: what came of it closes them)
            let count_on = |us: &[i32]| count(&met(&may.iter().filter(|m| us.contains(&m.0)).copied().collect::<Vec<_>>())) - count(&foe);
            let count = count(&foe);
            let said = format!(
                "n={} at=({:.0},{:.0}) foes={count:.0} near={:.0} of {} now={now:.0}s",
                party.len(), at.x, at.z, near.iter().map(|x| x.1).sum::<f32>().abs(), may.len()
            );
            let mut stay = |why: &'static str| {
                if stays.as_ref().is_none_or(|s| count > s.0) {
                    stays = Some((count, why, said.clone()));
                }
            };
            if wins(&near, &foe) {
                stay("those at hand win");
                continue;
            }
            if called.is_empty() {
                stay("lost with the party too");
                continue;
            }
            // what the group razes and when, nearest first: the way to each and its health against their guns
            let speed = foe.iter().filter_map(|x| self.def(x.0)).filter(|d| d.speed > 0.0).map(|d| d.speed).fold(f32::MAX, f32::min);
            let mut by: Vec<(f32, &Def)> = ours.iter().map(|(p, d)| (p.d2(&at), *d)).collect();
            by.sort_by(|a, b| a.0.total_cmp(&b.0));
            // along: a bound - the straight way between rings round the group, so what falls is told soon, never late
            let mut when = 0.0;
            let mut out = 0.0;
            // no base of ours: nothing there that it reaches before ours are there. 132 of v1a222's 347 calls had no building
            // within 900, a call to open ground our side counts as held
            let falls: Vec<(f32, f32)> = by
                .iter()
                .filter_map(|&(r, b)| {
                    let dps: f32 = foe.iter().filter_map(|x| self.def(x.0).map(|d| self.defs.dps(d, b) * x.1)).sum();
                    (dps > 0.0).then(|| {
                        when += (r - out).max(0.0) / speed + b.health / dps;
                        out = out.max(r);
                        (when, b.value(ev))
                    })
                })
                .collect();
            let there = self.walk_secs(lead.1, lead.0, spot, lead.1.range_ground, lead.1.speed) + raze_s;
            let after = there + self.walk_secs(lead.1, spot, at, lead.1.range_ground, lead.1.speed);
            // the goal is given up only by the party's own: where the free ones win it alone, nothing is weighed against it
            let ours_go = called.iter().any(|u| party.iter().any(|m| m.0 == *u));
            let (after, to_take) = if ours_go { (after, to_take) } else { (f32::INFINITY, 0.0) };
            let theirs: f32 = foe.iter().filter_map(|x| self.def(x.0).map(|d| d.value(ev) * x.1)).sum();
            let costs = cost(&may.iter().filter(|m| called.contains(&m.0)).copied().collect::<Vec<_>>());
            if let Some(saved) = home_first(&falls, now, after, rate * theirs, costs + to_take) {
                let said = format!("{said} after={after:.0}s saved={saved:.0} kills={theirs:.0} cost={costs:.0} left={to_take:.0} called={} met={:.0} rate={rate:.2}", called.len(), count_on(&called));
                let until = f.saturating_add((now * FPS) as i32);
                return Ok(HomeCall { said, called, foe: foe_id, at, reach: d.range_ground, until });
            }
            stay(if ours_go { "the goal takes more" } else { "costs more than it saves" });
        }
        Err(stays.map(|s| (s.1, s.2)))
    }

    /// `home_calls` as the log tells it: who is called home, or once per reason why nobody is. A call that was not made
    /// left no line, so the base that fell at v1a206 24:53 beside an idle army had to be traced in the code
    fn home_asked(&self, f: i32, g: &Game, asked: Result<HomeCall, Option<(&'static str, String)>>) -> Option<HomeCall> {
        let why = asked.as_ref().err().and_then(|e| e.as_ref()).map_or("", |e| e.0);
        let new = self.army.home_why.replace(why) != why;
        match asked {
            Ok(h) => Some(h),
            Err(e) => {
                if let Some((why, said)) = e.filter(|_| new) {
                    g.log(&format!("[ANV-RAIDP] f={f} stay {said}: {why}"));
                }
                None
            }
        }
    }

    /// Where fighter `u` is ordered: at the raider it hunts or is posted against, its goal, an ally's goal, the constructor
    /// it escorts, else where the body goes. `None` when that is not known. Told to our allies too (`tell_calls`)
    pub(super) fn bound_for(&self, u: i32) -> Option<Vec3> {
        let a = &self.army;
        let foe = |e: &i32| self.world.enemies.get(e).map(|x| x.pos);
        if let Some(e) = a.hunt.get(&u) {
            return foe(e);
        }
        if let Some(p) = a.goal_at(u) {
            return Some(p);
        }
        if let Some(l) = a.lent.get(&u) {
            return Some(l.1);
        }
        if let Some(b) = a.escort.get(&u) {
            return self.world.own.get(b).map(|o| o.pos);
        }
        if let Some(p) = a.post_rid.get(&u) {
            return foe(&p.0);
        }
        a.target.filter(|_| !a.away(&u))
    }

    /// The share of what we know of the enemies' that stands with the side of `team`: all of it where they are one side.
    /// With three sides against us, one Commander's death takes that side's alone
    pub(crate) fn side_share(&self, g: &Game, team: i32) -> f32 {
        let side = |t: i32| self.setup.team_ally.get(&t).copied();
        if self.setup.team_ally.values().filter(|&&a| a != g.ally).collect::<BTreeSet<_>>().len() <= 1 {
            return 1.0;
        }
        let (mut its, mut all) = (0.0f32, 0.0f32);
        for (e, d) in self.world.enemies.values().filter_map(|e| self.def(e.def).map(|d| (e, d))) {
            let v = d.value(self.defs.e_per_m);
            all += v;
            its += if side(e.team).is_some() && side(e.team) == side(team) { v } else { 0.0 };
        }
        its / all.max(f32::EPSILON)
    }

    /// Their commander is all we have left to find: the game ends with it (deathmode com), it is not in sight or
    /// memory, and nothing of theirs that stands still is known. A player then searches the map for it (m1v1n 30:00-40:00:
    /// their last building dead, a 600-unit army stood on its spot to the end while their commander lived at (8138,5816))
    pub(crate) fn com_hunting(&self) -> bool {
        self.com_ends()
            && self.def(self.their_com).is_some()
            && !self.world.enemies.values().any(|e| {
                e.def == self.their_com || self.def(e.def).is_some_and(|d| !d.mobile)
            })
    }

    /// Where their commander can be, nearest `from`: a point of the map, on a grid of the sight `los`, that no look rules
    /// out. A look rules their commander out of its disk only as it stood then: the disk shrinks at the commander's speed
    /// from the look's frame, as it may have walked in since. `None` when every point is ruled out
    pub(crate) fn com_hunt(&self, f: i32, from: Vec3, los: f32) -> Option<Vec3> {
        // Where it can be is worked out over the map's cells (each held whole by a look at its middle), once
        // per frame and sight for every asker (the body and each scout), then the nearest such cell to the asker.
        // A cell holds it only once it could have walked in from where it was last seen: the earliest frame each cell
        // may hold it, spread from there through the looks' frames at its walk across a cell. Read as each look ruled out for its own sight's walk alone (a disk shrinking at its speed),
        // every look of ours was open again within ~10 s, the nearest such spot to the body jumped each tick, and 182 of
        // ours flipped between (1522,5438), (3630,5610) and (2970,4290) every 5 s from 20:00 to 25:00, here=0, while
        // Liduric's commander stood at (8,9) (sim sd25_1 on the recorded Liduric; owner, 2026-12-20, of the scout: "back
        // and forth, without any reaction to the situation")
        // a cell's side is the square a look at its middle holds whole (its half-diagonal the sight: geometry): cells two
        // sights wide left their corners unseen, and the map's corner (8,9) is where Liduric's commander stood
        let step = (los * std::f32::consts::SQRT_2).max(f32::EPSILON);
        let key = (f, step.to_bits(), self.army.looked.len());
        let mut memo = self.army.hunt_cells.borrow_mut();
        if memo.as_ref().is_none_or(|m| m.0 != key) {
            let v = self.def(self.their_com).map_or(0.0, |d| d.speed).max(f32::EPSILON);
            let (nx, nz) = ((self.map.0 / step).ceil().max(1.0) as usize, (self.map.1 / step).ceil().max(1.0) as usize);
            let at = |i: usize, j: usize| {
                Vec3::new(((i as f32 + 0.5) * step).min(self.map.0), 0.0, ((j as f32 + 0.5) * step).min(self.map.1))
            };
            // along: a bound - the straight walk is the least time it can take to come in, so a cell is never read empty
            // for longer than it can be
            let fv = FPS / v;
            // each cell's own look: from its frame, it walks from the look's edge to the middle at the soonest (the latest
            // such look of all that hold the middle); never looked at: it may be there at any frame
            let own: Vec<i64> = (0..nx * nz)
                .map(|k| {
                    let p = at(k % nx, k / nx);
                    self.army
                        .looked
                        .iter()
                        .filter(|(l, r, _)| l.d2(&p) < *r)
                        .map(|(l, r, lf)| *lf as i64 + ((r - l.d2(&p)) * fv) as i64)
                        .max()
                        .unwrap_or(i64::MIN)
                })
                .collect();
            // ...and it comes from where it was: spread from its last place and frame seen (`World::com_seen`; never
            // seen, their start at the game's first frame), a cell's walk a step (a diagonal by its length over a side's:
            // geometry), never before the cell's own look. Spread from every cell never looked at as from anywhere at any
            // frame, the middle of the map stayed open, and 230 of ours walked from cell to cell of it, (3033-4434,
            // 3033-4900), from 22:00 to 25:00, while Liduric's commander stood in his corner (8,9) (sim hu25_1)
            let side = (step * fv) as i64;
            let diag = (step * std::f32::consts::SQRT_2 * fv) as i64;
            let cell = |p: Vec3| {
                let (i, j) = ((p.x / step).max(0.0) as usize, (p.z / step).max(0.0) as usize);
                j.min(nz - 1) * nx + i.min(nx - 1)
            };
            let mut early: Vec<i64> = vec![i64::MAX; nx * nz];
            let from_where: Vec<(Vec3, i32)> = if self.world.com_seen.is_empty() {
                vec![(self.enemy_home, 0)]
            } else {
                self.world.com_seen.values().copied().collect()
            };
            for (p, s) in from_where {
                let k = cell(p);
                early[k] = early[k].min((s as i64).max(own[k]));
            }
            let mut heap: std::collections::BinaryHeap<std::cmp::Reverse<(i64, usize)>> = early
                .iter()
                .enumerate()
                .filter(|(_, &e)| e < i64::MAX)
                .map(|(k, &e)| std::cmp::Reverse((e, k)))
                .collect();
            while let Some(std::cmp::Reverse((t, k))) = heap.pop() {
                if t != early[k] {
                    continue;
                }
                let (i, j) = ((k % nx) as i64, (k / nx) as i64);
                for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1), (1, 1)] {
                    let (a, b) = (i + di, j + dj);
                    if a < 0 || b < 0 || a >= nx as i64 || b >= nz as i64 {
                        continue;
                    }
                    let n = b as usize * nx + a as usize;
                    let walk = if di != 0 && dj != 0 { diag } else { side };
                    let come = t.saturating_add(walk).max(own[n]);
                    if come < early[n] {
                        early[n] = come;
                        heap.push(std::cmp::Reverse((come, n)));
                    }
                }
            }
            // every cell looked at and none it could have come from: it slipped through the looks, likeliest where the
            // look is oldest - those cells first (the soonest own frame)
            if !early.iter().any(|&e| e <= f as i64) {
                let least = own.iter().copied().min().unwrap_or(i64::MIN);
                early = own.iter().map(|&o| if o == least { i64::MIN } else { o }).collect();
            }
            let cells = early
                .iter()
                .enumerate()
                .filter(|(_, &e)| e <= f as i64)
                .map(|(k, &e)| (at(k % nx, k / nx), e))
                .collect();
            *memo = Some((key, cells));
        }
        // the open cell it could have reached soonest: the search goes out from where it was last seen, ring by ring,
        // equals by the least walk for ours. The open cell nearest ours instead drifted with ours: from 22:00 to 30:00
        // 260 of ours went (3967,3500) -> (4434,3033) -> (5367,2567) -> (6300,2567) -> (3033,1633), never to his corner,
        // while Liduric's commander stood at (8,9) (sim hw30_1)
        memo.as_ref().and_then(|m| {
            m.1.iter()
                .min_by(|a, b| a.1.cmp(&b.1).then(a.0.d2(&from).total_cmp(&b.0.d2(&from))))
                .map(|c| c.0)
        })
    }

    /// A scout's outing ended: booked for the whole side (`team::scout_ended`) with what it was told to find and the buildings
    /// of theirs it saw first (`saw_first`), logged as `[ANV-SCOUT] booked`. Not the rise of all their metal we can place: that held
    /// the fighters met and killed anywhere meanwhile, so three scouts dead with little seen read 11,836 found for 5,331
    /// told, and the next looks were priced 2.2 times too high (v1a159 f=13417). Their fighters seen aren't counted: they move on
    fn scout_close(&mut self, g: &mut Game, sent: i32, died: f32) {
        let (told, way) = std::mem::take(&mut self.army.scout_told);
        let new = self.world.enemies.values().filter(|e| e.since >= sent);
        let new = new.filter_map(|e| self.def(e.def).filter(|d| !d.mobile).map(|d| (e.pos, d.cost_m)));
        let found = saw_first(&way, self.army.scout_at.1, new);
        g.log(&format!("[ANV-SCOUT] f={} booked told={told:.0} found={found:.0} died={died:.0}", g.frame));
        super::team::scout_ended(g.ally, [told, found, (g.frame - sent) as f32 / FPS, died]);
    }

    /// The scout out died, told by the engine's event while its last place is still known (`on_destroyed`): the road past that
    /// place is held (`road_fell`), and its outing is booked with the way to there and the seconds it lived. What it saw is
    /// the way it walked, not the spot it was sent to (rs100: a scout dead at (6983,1287) marked its target looked and the
    /// next went the same way and died). Read at the next army tick instead, up to 10 s later, the place was the one
    /// noted a tick before, or none (`scout_told`)
    pub(crate) fn scout_fell(&mut self, g: &mut Game, u: i32) {
        let Some((_, at, sent)) = self.army.scout.filter(|s| s.0 == u) else { return };
        if let Some(p) = self.world.own.get(&u).map(|o| o.pos) {
            self.army.scout_at.0 = p;
            self.army.scout_told.1.push(p);
        }
        let (f, seen) = (g.frame, self.their_eco_seen());
        let (died, los) = self.army.scout_at;
        g.log(&format!("[ANV-SCOUT] f={f} end #{u} dead at ({:.0},{:.0}) on the way to ({:.0},{:.0}) seen={seen:.0} trail={}", died.x, died.z, at.x, at.z, self.army.looked.len()));
        road_fell(&mut self.army.scout_dead, died, los, seen);
        self.army.scout = None;
        self.scout_close(g, sent, 1.0);
    }

    /// Sends a scout to look at where their economy may stand, or follows the one out: clears the spots looked at
    /// once a new lab of theirs is seen and every base of theirs found, holds the roads where scouts died until one of
    /// ours sees the place and lives, ends a scout dead or arrived, and logs each send and end (`[ANV-SCOUT]`).
    fn scout(&mut self, g: &mut Game) {
        let f = g.frame;
        let ev = self.defs.e_per_m;
        let seen = self.their_eco_seen();
        // a lab of theirs seen since the last look: their base is found and moved, so the spots looked at count again.
        // Not any new building: an outlying extractor cleared the looks and pulled the next scout back to the same
        // spot, where seven died in turn (rs099 f=11910-18420: `send ... to (6556,2346) ... looked=0`, `end ... dead`,
        // while BARb's base stood at (6899,684), never looked at)
        let labs_seen: f32 = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| d.factory && !d.mobile)
            .map(|d| d.cost_m)
            .sum();
        // ...once every one of their players' bases is found: before, a new lab is another player's base, and the spots
        // looked at are still empty (rs278 8v8: each lab seen cleared the looks and sent the next scout back to the front)
        let (_, found, their_players) = { let _t = super::econ::TimeOnDrop::new(self, "scout.bases"); self.bases_found(g) };
        if labs_seen > self.army.looked_eco && found >= their_players {
            self.army.looked.clear();
            self.army.looked_eco = labs_seen;
            self.army.scout_dead.clear();
        }
        // a death point stops holding the road once one of ours sees it and lives: what killed the scout is then in our
        // sight, or gone from there. Let go once we knew more of them anywhere (`seen` above what it was at the death),
        // it held for one send at most: gate06, ten scouts dead one after another at (3511-4029, 2001-2120) from f=39307
        // to f=43207, 33 sent to (8076,72) over the game and none got there alive
        let sights: Vec<(Vec3, f32)> = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def).filter(|d| d.los > 0.0).map(|d| (o.pos, d.los)))
            .collect();
        // That alone held one send at most where something stands on the road (gate06 above), so a second death within a
        // sight of the first is kept until one of ours sees it (`then` infinite). Held only by sight, one death closed the
        // road for good: v1a04, one Tick dead at (5215,1529) at 8:52 with 1,005 of their buildings known held every road to
        // their starts closed until 25:59, 12,414 known by then, 82 members weighed and none sent through BARb's tier 2 and 3
        self.army.scout_dead.retain(|&(p, then)| seen <= then && !sights.iter().any(|(q, r)| q.d2(&p) <= *r));
        if self.army.scout_roads.0 != self.army.scout_dead {
            self.army.scout_roads = (self.army.scout_dead.clone(), BTreeMap::new());
            self.army.scout_alts.clear();
            self.army.scout_shared.clear();
        }
        let members = &self.army.members;
        self.army.scout_roads.1.retain(|u, _| members.contains(u));
        let near: Vec<(Vec3, f32)> = members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .filter_map(|o| self.def(o.def).map(|d| (o.pos, d.los / 2.0)))
            .collect();
        self.army.scout_shared.retain(|e| near.iter().any(|(q, r)| q.d2(&e.2) <= *r));
        if let Some((u, at, sent)) = self.army.scout {
            // (its death is told by the engine's event, `scout_fell`; gone without one, given away say, it ends here)
            let Some(o) = self.world.own.get(&u) else {
                self.scout_fell(g, u);
                return;
            };
            let los = self.def(o.def).map_or(0.0, |d| d.los);
            self.army.scout_at = (o.pos, los);
            self.army.scout_told.1.push(o.pos);
            // the ground it sees as it goes is looked at too: each time it has moved a sight past the last mark
            let (pos, last) = (o.pos, self.army.looked.last().copied());
            if last.is_none_or(|(l, _, _)| l.d2(&pos) >= los)
                && !self.army.looked.iter().any(|(l, r, _)| l.d2(&pos) < *r)
            {
                Self::look_at(&mut self.army.looked, pos, los, f);
            }
            // an empty queue says it stopped only once its order can have arrived: orders reach the unit up to the
            // slowest measured late (rs093: 15-62 frames)
            if o.pos.d2(&at) > los && (g.unit_order_count(u) > 0 || f - sent <= self.order_delay) {
                return;
            }
            // there, or stopped short (blocked, or the order dropped): what it saw is in; it rejoins the body. One that did not
            // move the way its speed covers in the slowest order delay is wedged: it rejoins without counting
            let speed = self.def(o.def).map_or(0.0, |d| d.speed);
            let wedged = o.pos.d2(&at) > los
                && o.pos.d2(&self.army.scout_from) <= speed * self.order_delay as f32 / FPS;
            if wedged {
                self.army.stuck.insert(u, o.pos);
                g.log(&format!(
                    "[ANV-WEDGED] f={} #{} {} at ({:.0},{:.0}) moved {:.0} of {:.0} (speed {speed:.0} x delay {}) from ({:.0},{:.0}), {:.0} short of ({:.0},{:.0})",
                    g.frame,
                    u,
                    self.def(o.def).map_or("?", |d| d.name.as_str()),
                    o.pos.x,
                    o.pos.z,
                    o.pos.d2(&self.army.scout_from),
                    speed * self.order_delay as f32 / FPS,
                    self.order_delay,
                    self.army.scout_from.x,
                    self.army.scout_from.z,
                    o.pos.d2(&at),
                    at.x,
                    at.z
                ));
            }
            // a wedged scout saw nothing new: marking where it stands as looked made ten wedged ends at our own lab count as
            // ten looks (rs216: `looked` 10 -> 20 while their buildings seen stayed at 770, a true 2326)
            if !wedged {
                Self::look_at(&mut self.army.looked, o.pos, los, f);
            }
            g.log(&format!(
                // the buildings of theirs we know (`e.building` is a frame still under construction, not a building)
                "[ANV-SCOUT] f={f} end #{u} at ({:.0},{:.0}) d={:.0} los={los:.0} seen={seen:.0} labs={labs_seen:.0} [{}]",
                at.x,
                at.z,
                o.pos.d2(&at),
                self.world.enemies.values().filter_map(|e| self.def(e.def)).filter(|d| !d.mobile).map(|d| d.name.as_str()).collect::<Vec<_>>().join(" ")
            ));
            self.army.scout = None;
            self.scout_close(g, sent, 0.0);
            // back under the army: its order. One in contact is micro's now (`commander`), and micro moves it: the Flea
            // #3331 ended its look under a Light Laser Tower's fire and was sent on by the army over micro (sim
            // seed_od20_4 f=24697, the insub stop at 13:43)
            if let Some(t) = self.army.target.filter(|_| self.commander(u) == "army") {
                self.army_move(g, u, t, "army");
            }
            return;
        }
        // what a look would place: the metal they earned that nothing seen accounts for
        let hunt = self.com_hunting().then_some(());
        let look = { let _t = super::econ::TimeOnDrop::new(self, "scout.ctx"); self.look() };
        let guessed = look.unplaced;
        // nothing of theirs left to place: no look pays whoever goes, so nobody's way is asked
        if guessed <= 0.0 && hunt.is_none() {
            return;
        }
        // what is kept of the roads is held apart while the members are gone through, and put back after
        let mut roads = std::mem::take(&mut self.army.scout_roads);
        let mut alts = std::mem::take(&mut self.army.scout_alts);
        let mut shares = std::mem::take(&mut self.army.scout_shared);
        // where to look: their base's centre, else the spot of their box nearest it not looked at, on a grid of the
        // scout's sight (each look covers a sight's radius)
        // (nor where an ally's scout is on its way to: v1a129 f=9217, T0's Phobos sent alone to (5676,616) behind the
        // allies' scouts, dead at (4019,1811))
        let lookable = |p: &Vec3, los: f32| look_open(&self.army.looked, &self.army.ally_scouts, p, los);
        let enemy_rect = self
            .setup
            .boxes
            .iter()
            .find(|(&a, _)| a != g.ally)
            .map(|(_, r)| *r);
        let home = self.enemy_home;
        // no lab of theirs seen: their base is at one of the starts they may have taken, and a player looks at the
        // likeliest not yet looked at - not at the box spot nearest a guess already found empty (rs100: the scouts
        // worked outward from (6626,2828) and died at z 2100-3100 while BARb stood at (6899,684))
        let (labs, found, their_players) = { let _t = super::econ::TimeOnDrop::new(self, "scout.bases"); self.bases_found(g) };
        let lab_seen = found >= their_players;
        // ...and a look rules out every start whose ground within their commander's build reach its sight held whole:
        // their first buildings stand there, and none was seen. A start only near the edge of the sight was not looked
        // at: read as within sight plus reach, the look at (6626,72) (sight 635) ruled out their real start (6899,684),
        // 670 away and itself unseen, their lab at (7200,848) 860 away; the army then hunted their commander at a guess
        // (5403,1483) from 5:32 to the end, fighting Thugs under a Light Laser Tower on the way (sim jq3, 50k lost to 12k).
        // Of the starts left, the look that rules out the most of their value
        // per second of the scout's travel - the starts are near equal in value (rs101: `(6626,2828)=152881
        // (6626,2682)=152879 ...`), so the likeliest one alone walked the scout from one empty spot to the next one
        // beside it around the box's centre while BARb stood at (6899,684)
        let reach = self.def(self.their_com).map_or(0.0, |c| c.build_distance);
        // the starts not yet ruled out are the same for every member, and a start's gain the same for every member of
        // one sight: worked out once each, not per member (vs105 replayed 24:00-27:00: `scout.spot` 12-15 ms a look, the
        // starts filtered and their pairwise gains summed again for each of ~200 members)
        let left: Vec<(f32, Vec3)> = if lab_seen {
            Vec::new()
        } else {
            self.their_starts
                .iter()
                // with their commander's walk before its lab (`their_lab_walk`): the same rule as their base's
                .filter(|(_, p)| !self.army.looked.iter().any(|(l, r, _)| look_holds(l, *r, p, reach + self.their_lab_walk())))
                // one an ally's scout is on its way to is left to it: another start, or none
                .filter(|(_, p)| look_open(&[], &self.army.ally_scouts, p, 0.0))
                // a start within their commander's build reach of a lab seen is that player's: found
                .filter(|(_, p)| !labs.iter().any(|(_, l)| l.d2(p) < reach))
                .copied()
                .collect()
        };
        // the spots their chain claimed by now with no building or still blip of theirs known within an extractor's reach,
        // and not looked at since the claim was forecast to stand
        let claimed_unseen: Vec<Vec3> = self.unseen_mexes().into_iter().map(|c| c.1).collect();
        let gains: std::cell::RefCell<crate::det::HashMap<u32, Vec<(f32, Vec3)>>> = Default::default();
        let spot = |los: f32, from: Vec3, sd: &Def| -> Option<Vec3> {
            let speed = sd.speed;
            if !lab_seen {
                // the starts a look from p holds whole with their build reach (the rule above)
                // (none held whole while their commander's walk is longer than the sight: then each start for itself,
                // the look at it the likeliest)
                let out = (los - reach - self.their_lab_walk()).max(0.0);
                let mut gains = gains.borrow_mut();
                let gain = gains.entry(los.to_bits()).or_insert_with(|| {
                    left.iter()
                        .map(|&(_, p)| (left.iter().filter(|(_, q)| q.d2(&p) <= out).map(|(v, _)| v).sum(), p))
                        .collect()
                });
                // every guessed start looked at and a player still unfound: the box is searched as below (a guess can be
                // wrong; one per player runs out where the box's every candidate never did)
                let best = best_start(
                    &gain.iter().map(|g| g.0).collect::<Vec<f32>>(),
                    |i| self.line_own(sd, from, gain[i].1, 0.0),
                    |i| self.walk_secs(sd, from, gain[i].1, 0.0, speed),
                );
                if let Some(i) = best {
                    return Some(gain[i].1);
                }
            }
            if lookable(&home, los) {
                return Some(home);
            }
            // their extractors not yet seen: the spots their chain claimed by now (`their_claims`) with nothing of theirs
            // known there and not looked at since, nearest their home first, as a player runs the line of their spots for
            // what to raid. The scout searched their box's grid outward from their home instead: 1 of their 9 extractors
            // known at 7:00, 5 of 27 at 13:00 (sim jy_1)
            if let Some(p) = claimed_unseen.iter().filter(|p| lookable(p, los)).min_by(|a, b| a.d2(&home).total_cmp(&b.d2(&home))) {
                return Some(*p);
            }
            // with no box of theirs (starts set before the game, no boxes), the whole map is where they may have built,
            // looked over nearest their home first. With none the search ended here: after the one look at the middle,
            // no scout went out from 2:11 to 13:07 in the puppet of Liduric's game (runs/puppet/lid_g1)
            let r = enemy_rect.unwrap_or(crate::setup::Rect { x0: 0.0, z0: 0.0, x1: self.map.0, z1: self.map.1 });
            let step = (2.0 * los).max(f32::EPSILON);
            let mut best: Option<Vec3> = None;
            let mut x = r.x0 + los;
            while x < r.x1 {
                let mut z = r.z0 + los;
                while z < r.z1 {
                    let p = Vec3::new(x, g.elevation(x, z), z);
                    if lookable(&p, los) && best.is_none_or(|b| p.d2(&home) < b.d2(&home)) {
                        best = Some(p);
                    }
                    z += step;
                }
                x += step;
            }
            // their box searched and nothing of theirs left to find in it: the commander they still have walks, and a
            // player searches the map for it (m1v1n 30:00-40:00: their box looked over by 30:00, the scout then idle and
            // a 600-unit army on their last base's spot while their commander stood at (8138,5816) to the end)
            best.or_else(|| {
                hunt.and_then(|_| self.com_hunt(f, from, los)).map(|p| Vec3::new(p.x, g.elevation(p.x, p.z), p.z))
            })
        };
        // the member whose look nets the most first (`Look::net`: what it would show, by when, the chance it gets there, and
        // its own metal lost or away), and ways walked only until one is clear. By cost x time alone, one Wolverine after
        // another drove into their guns, 10 of 10 dead (the three games of 2026-12-24)
        // with their base found, where to look depends on the sight alone (their box's grid at that sight, nearest their
        // base): worked out once per sight, not once per member - every member searched the whole grid against every
        // look, 44-48 ms a frame (gate17 replayed 21:00-23:00, `army.scout`, 269-308 units)
        let mut by_los: crate::det::HashMap<u32, Option<Vec3>> = Default::default();
        // the scout is one the army commands now and hands over: one in contact is micro's (`Brain::commander`; sim chain6
        // f=22447: a Stout in a fight sent to scout)
        let mut could: Vec<(i32, &Def, Vec3, Option<Vec3>)> = Vec::new();
        for u in self.look_from(|u| self.commander(u) == "army" && !self.army.post.contains_key(&u) && !self.army.stuck.contains_key(&u)) {
            let Some((o, d)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o, d))) else {
                continue;
            };
            let at = if lab_seen && hunt.is_none() {
                let at = *by_los.entry(d.los.to_bits()).or_insert_with(|| spot(d.los, o.pos, d));
                if at.is_none() {
                    continue;
                }
                at
            } else {
                None
            };
            could.push((u, d, o.pos, at));
        }
        let key = |d: &Def, t: f32| -look.net(d.value(ev), t, t);
        // no walk is shorter than the line to its place, nor, its place not chosen yet, than the line to the nearest start left
        let mut line = super::est::walk::Soonest::new(could.len(), |i| {
            let (_, d, from, at) = could[i];
            let t = match at {
                Some(p) => self.line_own(d, from, p, 0.0),
                None if left.is_empty() => 0.0,
                None => left.iter().map(|x| self.line_own(d, from, x.1, 0.0)).fold(f32::INFINITY, f32::min),
            };
            key(d, t)
        });
        let ats: std::cell::RefCell<Vec<Option<(Vec3, f32)>>> = std::cell::RefCell::new(vec![None; could.len()]);
        let mut pick: Option<(f32, i32, Vec3, f32, f32)> = None;
        while let Some((key, i)) = line.next(|i| {
            let _t = super::econ::TimeOnDrop::new(self, "scout.spot");
            let (_, d, from, at) = could[i];
            let Some(p) = at.or_else(|| spot(d.los, from, d)) else {
                return f32::INFINITY;
            };
            let t = self.walk_own(d, from, p, 0.0);
            ats.borrow_mut()[i] = Some((p, t));
            key(d, t)
        }) {
            let u = could[i].0;
            let Some((at, t)) = ats.borrow()[i] else {
                continue;
            };
            let cost = could[i].1.value(ev);
            let Some((o, d)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o, d))) else {
                continue;
            };
            // not the kind whose last trip to this place added nothing to what we see of theirs: it died or came back
            // and `seen` stands where it stood when it left, so one more of it buys what the last bought. The next
            // kind in the order goes (tougher, faster or seeing farther), and this kind again once something more is
            // seen. 62 scouts sent and 53 dead for 7,473 metal, 49 of them one after another to (7200,816), `seen`
            // at 5,973 through 18 trips (v1a36 22:34-26:20; `tools/decision_gate.py` scout)
            if hunt.is_none()
                && self.army.scout_last.is_some_and(|(p, s, k)| k == d.id && p.d2(&at) <= 0.0 && seen <= s)
            {
                continue;
            }
            // not down a road a scout died on: it was killed by what it did not see within its sight of that point, and
            // this one sees no further. The road is the ground path: a death point is on it when going by it is no
            // longer than the way itself, give or take the sight on each side (rs123: the straight line missed the hook
            // - deaths at (905,796), (990,869), (1001,720), (565,676), each scout sent on to (72,1522) after the last)
            let len = |a: Vec3, b: Vec3| {
                let _t = super::econ::TimeOnDrop::new(self, "scout.road");
                self.walk_len(d, a, b)
            };
            // no road walked when no scout died yet: the way's length only weighs against a death point
            if !self.army.scout_dead.is_empty() {
                let kept = roads
                    .1
                    .get(&u)
                    .filter(|r| r.0.d2(&at) <= f32::EPSILON && r.1.d2(&o.pos) <= d.los / 2.0)
                    .map(|r| r.2);
                let pt = d.path_type;
                let los_b = d.los.to_bits();
                let shared = shares
                    .iter()
                    .position(|e| e.0 == pt && e.1 == los_b && e.3.d2(&at) <= f32::EPSILON && e.2.d2(&o.pos) <= d.los / 2.0);
                let blocked = kept.or_else(|| shared.map(|i| shares[i].4)).unwrap_or_else(|| {
                    // a ground path is never shorter than the straight line, so a death point whose straight detour is
                    // already longer than the way is off the road without a walk (bb18 28:00: 23,839 walks a minute, one
                    // per death point per member, about 80 deaths by then)
                    let way = len(o.pos, at);
                    let room = way + 2.0 * d.los;
                    self.army.scout_dead.iter().any(|&(p, _)| {
                        o.pos.d2(&p) + p.d2(&at) <= room && len(o.pos, p) + len(p, at) <= room
                    })
                });
                // the likeliest start's road is held, not every start's: of the starts left, the best by the same
                // gain per second whose road no death point lies on. v1a05: one Tick dead at (3975,3136) at 2:24 held
                // the road to (6626,3118) and every member skipped it until 10:17, no scout out for 8 minutes while
                // (8076,1522) stood 26 below it in value (5274 against 5300) and BARb at (6899,684). Starts tested
                // within a sight of one found held share its verdict (the test allows a sight on each side), so a
                // search walks one road per sight of their box, once per member until something changes
                let (pos, speed, sdef) = (o.pos, d.speed, d.id);
                let alt: Option<(bool, Option<Vec3>)> = (blocked && !lab_seen).then(|| {
                    let kept_a = alts
                        .get(&u)
                        .filter(|(from, p)| {
                            from.d2(&o.pos) <= d.los / 2.0 && p.is_none_or(|p| left.iter().any(|(_, q)| q.d2(&p) <= f32::EPSILON))
                        })
                        .map(|x| x.1)
                        .or_else(|| {
                            shared
                                .and_then(|i| shares[i].5)
                                .filter(|p| p.is_none_or(|p| left.iter().any(|(_, q)| q.d2(&p) <= f32::EPSILON)))
                        });
                    let alt = kept_a.unwrap_or_else(|| {
                        let mut ranked: Vec<(f32, Vec3)> = gains
                            .borrow()
                            .get(&d.los.to_bits())
                            .map(|gs| {
                                gs.iter()
                                    .map(|&(gain, p)| (gain / (self.walk_own(d, o.pos, p, 0.0)).max(1.0 / FPS), p))
                                    .collect()
                            })
                            .unwrap_or_default();
                        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
                        // each death point's walk from here, walked only when its straight detour could be on a road
                        let mut to_dead: Vec<(Vec3, Option<f32>)> =
                            self.army.scout_dead.iter().map(|&(q, _)| (q, None)).collect();
                        let mut held: Vec<Vec3> = vec![at];
                        let mut found = None;
                        for (_, p) in ranked {
                            if held.iter().any(|h| h.d2(&p) <= d.los) {
                                continue;
                            }
                            let way = len(o.pos, p);
                            let room = way + 2.0 * d.los;
                            let on_road = to_dead.iter_mut().any(|(q, l)| {
                                if o.pos.d2(q) + q.d2(&p) > room {
                                    return false;
                                }
                                let l = *l.get_or_insert_with(|| len(o.pos, *q));
                                l + len(*q, p) <= room
                            });
                            if on_road {
                                held.push(p);
                                continue;
                            }
                            found = Some(p);
                            break;
                        }
                        found
                    });
                    (kept_a.is_none(), alt)
                });
                if kept.is_none() {
                    roads.1.insert(u, (at, pos, blocked));
                }
                let alt_now = alt.map(|x| x.1);
                match shared {
                    Some(i) => {
                        if alt.is_some_and(|x| x.0) {
                            shares[i].5 = alt_now;
                        }
                    }
                    None => shares.push((pt, los_b, pos, at, blocked, alt_now)),
                }
                if blocked {
                    let Some((fresh, alt)) = alt else {
                        continue;
                    };
                    if fresh {
                        alts.insert(u, (pos, alt));
                    }
                    let Some(p) = alt else {
                        // told once a member until its place or the dead change: a team that sends nobody says why
                        if fresh {
                            g.log(&format!("[ANV-SCOUT] f={f} held #{u} every road held, to ({:.0},{:.0}) first, by {} dead", at.x, at.z, self.army.scout_dead.len()));
                        }
                        continue;
                    };
                    pick = Some((key, u, p, cost, self.def(sdef).map_or(f32::INFINITY, |d| self.walk_secs(d, pos, p, 0.0, speed))));
                    break;
                }
            }
            pick = Some((key, u, at, cost, t));
            break;
        }
        let none = ats.borrow().iter().all(|a| a.is_none());
        drop(line);
        self.army.scout_roads = roads;
        self.army.scout_alts = alts;
        self.army.scout_shared = shares;
        // nobody has anywhere to go though members stand free to: said to the labs, whose eye flies over the old looks
        // again by their age (`eye_send`)
        self.army.scout_none = none && !self.army.members.is_empty();
        let Some((_, u, at, cost, t)) = pick else {
            return;
        };
        // (their commander hunted: finding it ends the game, worth all they own, more than any scout)
        let net = self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or(f32::MIN, |d| look.net(d.value(ev), t, t));
        if hunt.is_none() {
            if net <= 0.0 {
                return;
            }
            // a lab's new scout is the better look: the member stays with the army until that one is forecast out
            // (`look_wait`). Past it with none sent, that forecast was wrong and the member goes: held on without an end,
            // no scout went for 8 minutes and more (v1a04, v1a05)
            match self.army.look_wait {
                Some(till) if f < till => return,
                Some(_) => {}
                None => {
                    if let Some((_, made)) = self.lab_look(&look).filter(|x| x.0 > net) {
                        self.army.look_wait = Some(f + (made * FPS) as i32);
                        g.log(&format!("[ANV-SCOUT] f={f} wait #{u} nets {net:.0}, a lab's new one more, out in {made:.0} s"));
                        return;
                    }
                }
            }
        }
        // a scout only once its walk is sent: a held one (`army_move`) walks on to its last place, and recorded as a scout
        // it stood at that place while the log said it was sent (sim idle1 f=3157 and 3247, Tick #1091)
        // (the same place as its last only within its sight: it goes to see it)
        let sight = self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.los);
        if !self.army_go(g, u, at, "army", Some(sight), false) {
            return;
        }
        self.army.scout = Some((u, at, f));
        // where it leaves from is the first place of its way: dead before the next army tick it had none, and its death was
        // put at (0,0) or where the scout before it was last seen (v1a173 f=1357, #6312, #22696, #27316)
        let from = self.world.own.get(&u).map_or(at, |o| o.pos);
        self.army.scout_told = (look.told(t, t), vec![from]);
        self.army.scout_at = (from, sight);
        self.tell_scouts(g);
        self.army.look_wait = None;
        // the look took a member from the body: a jammer walking with it goes back to the body (`jams_join`)
        if self.army.jam_to.values().any(|t| t.0 == u) {
            self.due.push(super::Due::Jams);
        }
        self.army.scout_last = self.world.own.get(&u).map(|o| (at, seen, o.def));
        self.army.scout_from = self.world.own.get(&u).map_or(at, |o| o.pos);
        let name = self
            .world
            .own
            .get(&u)
            .and_then(|o| self.def(o.def))
            .map_or("?", |d| d.name.as_str());
        g.log(&format!(
            "[ANV-SCOUT] f={f} send {name}#{u} to ({:.0},{:.0}) t={t:.0} cost={cost:.0} net={net:.0} told={:.0} book={:.0}/{:.0} life={:.0} bld={:.0} guessed={guessed:.0} seen={seen:.0} looked={} bases={found}/{their_players} allies={}",
            at.x, at.z, self.army.scout_told.0, look.book[1], look.book[0], look.life, self.enemy_ctx().static_unseen_m, self.army.looked.len(), self.army.ally_scouts.len()
        ));
    }

    /// What becomes of the members that walked their last order out and got no new one this round (`rested`, the engine's
    /// idle event). The army is not under the no-idle rule (owner, 2026-12-20: "the no-idle rule was meant for builders
    /// not the army"): one at its hold or at the place it was last sent stands there, passive, till the round's plan moves
    /// it; only one whose walk ended short of its place is sent on. Kept busy instead (a guard beside a waiter, a patrol
    /// to a building), the body took 15,987 orders in sim sn_1, and an order no longer told a reaction from busy-work
    pub(crate) fn army_rest(&mut self, g: &mut Game) {
        let mut raider = false;
        let stood = std::mem::take(&mut self.army.stood);
        for u in std::mem::take(&mut self.army.rested) {
            // one found standing under another part, that part still its commander: nothing about it changed, and the army has
            // no say in it. Neither asked nor told again till it is somebody else's: 495 units, most of them escorts, were
            // asked and told 180 times each in v1a210's minute 47 (33,600 engine questions and log lines)
            if still_theirs(stood.get(&u).copied(), self.commander(u), self.joins.contains_key(&u)) {
                self.army.stood.insert(u, self.commander(u));
                self.army.rested.insert(u);
                continue;
            }
            if g.unit_order_count(u) > 0 {
                continue;
            }
            // an order still waited for: looked at again next round, when it is in the queue or no longer waited for. Let go
            // here, a tank #6811 whose step was over 2 frames after it arrived, its idle told before the wait for it had
            // ended, was never given work again (sim idle42 f=29673-29760, the idle stop at 16:32)
            if g.order_on_way(u) {
                self.army.rested.insert(u);
                continue;
            }
            // a bomber of the wing waits where it stands for its run (`bomb_run`, asked between rounds by `army_parts`)
            if self.commander(u) == "bomb" {
                continue;
            }
            // one a fight holds (`joins`) whose attack order is over: the hold ends with the order. The engine drops an attack
            // on a foe four slow updates off our radar, and the fight was priced with this unit walking in. Held to the
            // priced end all the same, it stood with no order under micro: Platypus #5389, sent at a Tzar 4,400 off at
            // f=37425, idle from f=37699 to 39366 (sim blip_1); 34-346 such stands of 3 s or more a game in memory, 78 in the
            // real loss v1a78, 920 of their 1,183 unit-seconds with the foe out of sight. The army's again, and free for
            // the next join: its slot went with the chase, so the round places it anew. Not sent on from here: its last
            // place is where the lost foe stood, and it would walk there alone. One still carrying its attack never gets
            // here (Pawn #2309, marched off at its first shot, sim jx_1)
            if !self.close.contains(&u) && self.joins.remove(&u).is_some() {
                self.step_at.remove(&u);
                self.army.slot.remove(&u);
                g.log(&format!("[ANV-REST] f={} #{u} its fight's order is over, back to {}", g.frame, self.commander(u)));
                continue;
            }
            // under another part this round (in contact, on a hunt): looked at again once it is back, if still with no order
            if self.commander(u) != "army" {
                if self.army.members.contains(&u) {
                    self.army.rested.insert(u);
                    self.army.stood.insert(u, self.commander(u));
                    // named, so one left standing can be traced: the Rocketeer #5235 had no order from f=37740 and got one
                    // 37 frames on, with nothing in the log of the rounds between (sim vm8, the idle stop at 21:00)
                    g.log(&format!("[ANV-REST] f={} #{u} has no order, left to {}", g.frame, self.commander(u)));
                }
                raider |= self.commander(u) == "raid";
                continue;
            }
            let Some((at, step)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o.pos, d.speed * (2 * super::SLOW) as f32 / FPS))) else {
                continue;
            };
            // A member at rest stands where the plan put it: spam is a stream with a mostly passive set of waypoints (owner,
            // 2026-12-20), and the no-idle rule was meant for builders, not the army (owner, 2026-12-20). Kept busy at
            // rest, the body took 15,987 orders in 36 minutes of sim sn_1, a Hammer #3583 one every 300 frames: a guard
            // beside another waiter (2,837 in the game), a patrol to a building, a fight on into the target from its slot.
            // So one holding for the wave stands at its hold, and one at the place it was last sent stands there till
            // the round's plan moves it (a new mode, target or slot: `form_up`) or contact gives it to micro
            if self.army.holding.contains(&u) {
                continue;
            }
            // its place is the one the round's plan gave it last, where the 10 s hold kept that from being sent (`want`),
            // else where it was last sent. Taken from its last order alone, a place the plan had moved on from was walked
            // to: the 22:14 attack on (4672,2560) found 52 members inside the hold of a step order at a Goliath (f=39975),
            // their new places were never sent, and when their walks ended all 52 were sent on to the old place
            // (5145,1609), 1,060 from the target priced, into the Goliaths, Karganeths and Banishers there: 8,999 lost
            // against a forecast of 2,328 (sim fk_1 f=40275). Taken from the formation's raw places (`slot_t`) instead,
            // members at holds stepped out of tower reach were walked back in: 483 sent on in sim sr_0 against 76, and
            // seed 1 lost at 33:04
            let sent = self.army.want.get(&u).copied().or_else(|| self.army.moved_at.get(&u).map(|m| m.1));
            if sent.is_none_or(|p| p.d2(&at) <= step) {
                continue;
            }
            // - one whose walk ended short of where it was sent (blocked, its path given up) is sent on to that place, its own:
            //   the formation set it out of the reach of the towers it knows (`hold_at`). Sent on to the body's target
            //   instead, a fight-move into their base, 982 went in sim ur_0 and towers killed 297 of ours by 30:00 against
            //   81 in sn_0 (Vipers, Toasters, Heavy Laser Towers; 220-336 over pr_2, ur_0, ur_2, ur_3). Patrolled to the
            //   nearest building of ours, the members walked home from the front one by one in the middle of the attack
            //   (the gate's game in memory, 2026-12-17, lost at 32:30)
            // - and only where that walk brought it nearer, by more than its own width: a place it cannot reach ends its
            //   walk at once, and sent again on every idle it was ordered without end. Cortex #23995 was sent to
            //   (7603,1897) about 1,000 times, standing 160-250 short all the while, every few frames: 7,313 of 15,247
            //   churn lines of the 4v4 on 2026-12-20 (owner: "how did you fucking churn when you had no units and were
            //   stalling completely"). Short and no nearer, it stands where its walk ended, until the plan moves it
            if let Some(p) = sent {
                let width = self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.radius);
                if self.army.sent_on.get(&u).is_some_and(|&(from, q)| q.d2(&p) <= width && (p.d2(&from) - p.d2(&at)) <= width) {
                    continue;
                }
                if self.army_go(g, u, p, "army", None, false) {
                    self.army.sent_on.insert(u, (at, p));
                    g.log(&format!("[ANV-REST] f={} #{u} short of its place, sent on ({:.0},{:.0}) to ({:.0},{:.0}) in {}", g.frame, at.x, at.z, p.x, p.z, self.army.mode));
                }
            }
        }
        // a raider back from contact with no order: its party's gather gives it work, the idle event having come while
        // micro commanded it
        if raider {
            self.raid_gather(g);
            self.army.lent_new |= !self.army.lent.is_empty();
        }
    }

    /// A hunter near a raider met in a fight stands where it is until frame `t`, when the last of its hunt is as near (`go_in_together`).
    /// One waiting beside a building of ours (`hunt_wait`) stands already
    fn hunt_stand(&mut self, g: &mut Game, u: i32, t: i32) {
        let stands = self.army.hunt_goes.insert(u, t).is_some() || self.army.hunt_guard.contains_key(&u);
        if let Some(at) = self.world.own.get(&u).map(|o| o.pos).filter(|_| !stands && (g.order_on_way(u) || g.unit_order_count(u) > 0)) {
            if !self.army_move(g, u, at, "hunt") {
                self.army.hunt_goes.remove(&u);
            }
        }
    }

    /// Our hunters whose time to go in has come are sent at their raider, at each world read: between two hunt rounds, as the round weighs
    /// every hunt anew and the last one's walk doesn't wait for it
    pub(super) fn hunters_go_in(&mut self, g: &mut Game) {
        let due: Vec<i32> = self.army.hunt_goes.iter().filter(|x| *x.1 <= g.frame).map(|x| *x.0).collect();
        for u in due {
            self.army.hunt_goes.remove(&u);
            let Some(&e) = self.army.hunt.get(&u).filter(|_| self.commander(u) == "hunt") else { continue };
            self.chase_unit(g, u, e, "hunt");
        }
    }

    /// A hunter guards `b`, the building of ours the raider is due at on a meeting, one order while it waits there.
    /// It keeps the 10 s hold of any order, and one already guarding `b` is not told again
    fn hunt_wait(&mut self, g: &mut Game, u: i32, b: i32) -> bool {
        let busy = g.order_on_way(u) || g.unit_order_count(u) > 0;
        if busy && self.army.hunt_guard.get(&u) == Some(&b) {
            return true;
        }
        if busy && self.order_stands(g, u) {
            return false;
        }
        let Some(at) = self.world.own.get(&b).map(|o| o.pos) else { return false };
        if !self.chain(g, u, "hunt") {
            return false;
        }
        g.guard(u, b, 0);
        self.army.moved_at.insert(u, (g.frame, at));
        self.army.slot.remove(&u);
        self.army.patrol.remove(&u);
        self.army.chasing.remove(&u);
        self.army.hunt_guard.insert(u, b);
        true
    }

    /// Where each member of a body goes to fight at `target`, and whether it holds for the others. Each stands at its
    /// own range from the target, so all fire at once (the square law counts the units firing, not the heap behind
    /// them), side by side in the order they stand across the approach so no path crosses another. Neighbours stand a
    /// body apart, and further where the enemy's widest blast would reach two at once. A ring holds a half circle at
    /// the shortest range in it; the rest stand further back, row after row. For `defend` the target is a place to
    /// hold, not an enemy: the members stand on a line through it, across the way from the enemy's base.
    /// They get there together: each one's time to its place, and those there a tick or more before the fight can start
    /// (the first arrival at which those come so far beat what meets them; `slowest` in the log, the wave's last `wave_t`)
    /// hold where they are, out of their towers' reach (`hold_at`), until they would not.
    fn form_up(
        &self,
        units: &[i32],
        target: Vec3,
        line: bool,
        tick: f32,
        f: i32,
        need: &dyn Fn(f32) -> (Force, Vec<(i32, f32)>),
        aims: &dyn Fn() -> Vec<(i32, Vec3, Vec3)>,
    ) -> (Places, f32, String) {
        let us: Vec<(i32, Vec3, &Def)> = units
            .iter()
            .filter_map(|u| {
                self.world
                    .own
                    .get(u)
                    .and_then(|o| self.def(o.def).map(|d| (*u, o.pos, d)))
            })
            .filter(|x| x.2.speed > 0.0)
            .collect();
        if us.is_empty() {
            return (Vec::new(), 0.0, String::new());
        }
        let c = us
            .iter()
            .fold(Vec3::default(), |a, x| a.add(&x.1))
            .scale(1.0 / us.len() as f32);
        // the way the formation faces: from the target to us, or for a held place from the enemy's base to it
        let (fx, fz) = if line {
            // on the team's line, towards where the foe's way comes from there: their base may lie round a corner
            let from = self.army.line.iter().find(|s| s.at.d2(&target) <= f32::EPSILON).map_or(self.enemy_home, |s| s.from);
            (target.x - from.x, target.z - from.z)
        } else {
            (c.x - target.x, c.z - target.z)
        };
        let l = (fx * fx + fz * fz).sqrt();
        let (ux, uz) = if l > f32::EPSILON {
            (fx / l, fz / l)
        } else {
            (1.0, 0.0)
        };
        let (px, pz) = (-uz, ux);
        let blast = self.their_blast();
        // each member's side along the line: where it was placed when it has a place for this target (it is walking
        // there), else where it stands. Sorted by where they stand, two walking past each other swapped places and both
        // were sent again (rs279 replayed: 283 defend orders were places moved after the line kept its offset)
        let side = |i: usize| {
            let p = self
                .army
                .slot_t
                .get(&us[i].0)
                .filter(|(t, _)| t.d2(&target) <= f32::EPSILON)
                .map_or(&us[i].1, |x| &x.1);
            (p.x - target.x) * px + (p.z - target.z) * pz
        };
        let mut order: Vec<usize> = (0..us.len()).collect();
        order.sort_by(|&a, &b| side(a).total_cmp(&side(b)));
        // the gap between two neighbours' centres: their bodies, or a blast on one not reaching the other
        let gap = |a: &Def, b: &Def| (a.radius + b.radius).max(blast + a.radius.max(b.radius));
        // a member that cannot shoot ground (a Falcon: `range_ground` 0) adds nothing to the fight at the target, so it
        // stands behind the deepest row that can, over the body its guns cover from their air. Placed at its reach of 0,
        // its place was the target itself: the gate game's Falcons led every attack into their tower line, 53 of 135
        // units lost 13:20-17:00 (sim gate 2026-12-11, #2771 hit by three towers within 10 s at (4450,1525))
        let deep = us.iter().map(|x| x.2.range_ground).fold(0.0, f32::max);
        let reach = |d: &Def| if d.range_ground > 0.0 { d.range_ground.max(d.radius) } else { deep + d.radius };
        // a body larger than the target's half circle holds spreads over what stands about it, as a player's army spreads
        // over a base: each further enemy, nearest the target first, takes the members nearest it on its own half circle,
        // as many as that holds. Kept on the target alone, 96 of 102 stood in rows beyond their reach of it while the
        // front fought (vs107 16:30-18:40 at (4643,1864), 2,105 killed in 2 min, 8 of our 97 dead there; the rest
        // stood). Only a place the rows behind would have stood as near to: the target's rows reach no farther
        let mut placed: Vec<(usize, Vec3)> = Vec::new();
        if !line && us.len() > 1 {
            let n = us.len();
            let step = order.windows(2).map(|w| gap(us[w[0]].2, us[w[1]].2)).sum::<f32>() / (n - 1) as f32;
            let near0 = us.iter().map(|x| reach(x.2)).fold(f32::MAX, f32::min);
            let deep0 = us.iter().map(|x| 2.0 * x.2.radius.max(blast)).fold(0.0f32, f32::max);
            let cap = |r: f32| ((std::f32::consts::PI * r / step.max(f32::EPSILON)).floor() as usize + 1).max(1);
            if step > f32::EPSILON && n > cap(near0) {
                // how far back the target's own rows would stand for the whole body
                let mut held = 0;
                let mut k = 0;
                while held < n {
                    held += cap(near0 + k as f32 * deep0);
                    k += 1;
                }
                let far = near0 + k as f32 * deep0;
                let mut spots: Vec<Vec3> = self
                    .world
                    .enemies
                    .values()
                    .filter(|e| e.pos.d2(&target) <= far && e.pos.d2(&target) > step)
                    .filter(|e| e.los || e.radar || self.def(e.def).is_some_and(|d| !d.mobile))
                    .filter(|e| self.def(e.def).is_some_and(|d| !d.flies))
                    .map(|e| e.pos)
                    .collect();
                spots.sort_by(|a, b| a.d2(&target).total_cmp(&b.d2(&target)));
                let mut free: Vec<bool> = vec![true; n];
                // the target keeps its own first ring
                let mut left = n - cap(near0);
                let mut taken: Vec<Vec3> = vec![target];
                for q in spots {
                    if left == 0 {
                        break;
                    }
                    if taken.iter().any(|t| t.d2(&q) <= near0) {
                        continue;
                    }
                    taken.push(q);
                    let (fx, fz) = (c.x - q.x, c.z - q.z);
                    let l = (fx * fx + fz * fz).sqrt();
                    let (qx, qz) = if l > f32::EPSILON { (fx / l, fz / l) } else { (ux, uz) };
                    let (rx, rz) = (-qz, qx);
                    // the members nearest it, so no walk crosses the body
                    let mut mine: Vec<usize> = (0..n).filter(|&i| free[i]).collect();
                    mine.sort_by(|&a, &b| us[a].1.d2(&q).total_cmp(&us[b].1.d2(&q)));
                    mine.truncate(cap(near0).min(left));
                    let side_q = |i: usize| (us[i].1.x - q.x) * rx + (us[i].1.z - q.z) * rz;
                    mine.sort_by(|&a, &b| side_q(a).total_cmp(&side_q(b)));
                    let mut at = vec![0.0f32; mine.len()];
                    for j in 1..mine.len() {
                        at[j] = at[j - 1] + gap(us[mine[j - 1]].2, us[mine[j]].2);
                    }
                    let mid = at.last().copied().unwrap_or(0.0) / 2.0;
                    for (j, &i) in mine.iter().enumerate() {
                        let r = reach(us[i].2);
                        let (sa, ca) = ((at[j] - mid) / r).sin_cos();
                        placed.push((i, Vec3 { x: q.x + r * (qx * ca + rx * sa), y: q.y, z: q.z + r * (qz * ca + rz * sa) }));
                        free[i] = false;
                    }
                    left -= mine.len();
                }
                order.retain(|&i| free[i]);
            }
        }
        let spread_to = placed.len();
        let width: f32 = order.windows(2).map(|w| gap(us[w[0]].2, us[w[1]].2)).sum();
        let near = us.iter().map(|x| reach(x.2)).fold(f32::MAX, f32::min);
        let deep = us
            .iter()
            .map(|x| 2.0 * x.2.radius.max(blast))
            .fold(0.0f32, f32::max);
        // a held line stands in the fewest rows whose farthest member still reaches the place held; where no number of
        // rows does, in those that bring the farthest nearest to it. In one row whatever its size, 77 fighters 118 apart
        // stood 9,000 wide on a map of 8,192 and 300 of them 36,000: 2,160 of 9,836 moves went off the map (sim vh4, to
        // x=36832), the members ended along the map's edges, out of every fight, and an army many times theirs won
        // nothing in 30 minutes; a Pawn sent to z=-1428 stood at the edge with its walk over (sim vh2, the idle stop at
        // 12:20)
        let rows = if line {
            let far = |k: usize| {
                let half = width / k as f32 / 2.0;
                let back = (k - 1) as f32 * deep;
                (half * half + back * back).sqrt()
            };
            let mut k = 1;
            while k < order.len() && far(k) > near && far(k + 1) < far(k) {
                k += 1;
            }
            k
        } else {
            ((width / (std::f32::consts::PI * near)).ceil() as usize).max(1)
        };
        // each row holds what its half circle holds: a row further back is a wider ring. Split into equal rows, the half
        // circle at a Pawn's reach held 5-6 of 100, so 18 rows stood `deep` apart and the last ones 1,000-1,800 behind
        // the target, out of every fight while the front rows fought one at a time (vs107 16:30-18:40, (4643,1864):
        // `n=85-102`, `slowest` 1,300 from it, 6,684 lost for 2,105 killed and 110 of the 44k forecast taken)
        let m = order.len();
        let step = if m > 1 { width / (m - 1) as f32 } else { width };
        let caps: Vec<usize> = if line || m <= 1 || step <= f32::EPSILON {
            vec![m.div_ceil(rows).max(1); rows]
        } else {
            let mut caps = Vec::new();
            let mut held = 0;
            while held < m {
                let r = near + caps.len() as f32 * deep;
                let k = ((std::f32::consts::PI * r / step).floor() as usize + 1).max(1);
                caps.push(k);
                held += k;
            }
            caps
        };
        let rows = caps.len();
        // members go to the rows in their order across the approach, each to the row furthest short of its share so
        // far, so every row spans the whole width and no path crosses another
        let mut rows_of: Vec<Vec<usize>> = vec![Vec::new(); rows];
        let total: usize = caps.iter().sum();
        for (j, &i) in order.iter().enumerate() {
            let k = (0..rows)
                .filter(|&k| rows_of[k].len() < caps[k])
                .max_by(|&a, &b| {
                    let need = |k: usize| caps[k] as f32 * (j + 1) as f32 / total as f32 - rows_of[k].len() as f32;
                    need(a).total_cmp(&need(b)).then(b.cmp(&a))
                })
                .unwrap_or(rows - 1);
            rows_of[k].push(i);
        }
        let mut place: Vec<Vec3> = vec![target; us.len()];
        for &(i, p) in &placed {
            place[i] = p;
        }
        for row in 0..rows {
            let mine: Vec<usize> = rows_of[row].clone();
            let mut at = vec![0.0f32; mine.len()];
            for k in 1..mine.len() {
                at[k] = at[k - 1] + gap(us[mine[k - 1]].2, us[mine[k]].2);
            }
            // a held line stays where it stood: centred on its new middle, every join or leave moved each member half a
            // gap and each was sent again (rs279 replayed, team 0 to 9:00: 438 of 516 defend orders were places moved
            // with the target still, while posts took a different 1-7 of the army each tick). So the line keeps the
            // offset its members already had (the median of theirs, where the target is the one they were sent for),
            // and only the side where one joined or left moves
            let mut mid = at.last().copied().unwrap_or(0.0) / 2.0;
            if line {
                let mut was: Vec<f32> = mine
                    .iter()
                    .enumerate()
                    .filter_map(|(k, &i)| {
                        let (t, p) = self.army.slot_t.get(&us[i].0)?;
                        (t.d2(&target) <= f32::EPSILON).then(|| at[k] - ((p.x - target.x) * px + (p.z - target.z) * pz))
                    })
                    .collect();
                if !was.is_empty() {
                    was.sort_by(f32::total_cmp);
                    mid = was[was.len() / 2];
                }
            }
            let back = row as f32 * deep;
            for (k, &i) in mine.iter().enumerate() {
                let s = at[k] - mid;
                place[i] = if line {
                    Vec3 {
                        // (behind the place held: `ux`, `uz` point from their base to it)
                        x: target.x + px * s + ux * back,
                        y: target.y,
                        z: target.z + pz * s + uz * back,
                    }
                } else {
                    let r = reach(us[i].2) + back;
                    let (sa, ca) = (s / r).sin_cos();
                    Vec3 {
                        x: target.x + r * (ux * ca + px * sa),
                        y: target.y,
                        z: target.z + r * (uz * ca + pz * sa),
                    }
                };
            }
        }
        // a place on ground the member's move type can't stand on (its slope, its water: the ground read once) is
        // walked back toward the member, a square at a time, to the first it stands on. Placed by geometry alone, the arc
        // at weapon reach fell on the mountains of the owner's mountain map, and every idle member short of its place was
        // sent there again each tick ("you kept trying to climb impassable terrain", #145)
        let mut off_ground = 0;
        if let Some(gr) = self.ground.get() {
            for (i, x) in us.iter().enumerate() {
                // (nothing stands off the map: the ground there reads as the edge's)
                if gr.on_map(place[i]) && gr.stands_at(x.2.path_type, place[i]) != Some(false) {
                    continue;
                }
                off_ground += 1;
                let (from, to) = (place[i], x.1);
                let steps = (from.d2(&to) / super::ground::SQ).ceil().max(1.0) as usize;
                place[i] = (1..=steps)
                    .map(|k| {
                        let a = k as f32 / steps as f32;
                        Vec3 { x: from.x + (to.x - from.x) * a, y: from.y, z: from.z + (to.z - from.z) * a }
                    })
                    .find(|q| gr.on_map(*q) && gr.stands_at(x.2.path_type, *q) == Some(true))
                    .unwrap_or(to);
            }
        }
        // when each is in the fight: at its place, or where its straight way there first comes under a tower of theirs that
        // can hit its kind, whichever is sooner. By its place alone a member whose place lies past a tower read as late,
        // was let go, and met the tower by itself: the Ticks #7062, #7069, #7090, #7118 and #7146 walked into the Guard
        // #1862 one after another, #7062 sent to (6031,624) 1,200 behind it, all dead in 245 frames and nothing taken with
        // 5,600 dps of ours about; the Blitz #6852 was set beside each in turn (sim wq5 f=37628-37873, the churn stop at
        // 21:02). One already under fire keeps the time to its place: it is in the fight, and isn't drawn out of it
        // (each kind's reaches read once)
        let mut fire: std::collections::BTreeMap<i32, Vec<(Vec3, f32)>> = Default::default();
        let t: Vec<f32> = us
            .iter()
            .zip(&place)
            .map(|(x, p)| {
                let way = x.1.d2(p);
                let towers = fire.entry(x.2.id).or_insert_with(|| self.tower_reach(x.2));
                let met = if towers.iter().any(|t| t.0.d2(&x.1) < t.1) {
                    way
                } else {
                    towers.iter().filter_map(|t| enters(x.1, *p, t.0, t.1)).fold(way, f32::min)
                };
                // the walk over the ground, to where the way first meets a tower's fire: the share of the line before it
                // (`met` of `way`) taken of the ground's walk
                self.walk_own(x.2, x.1, *p, 0.0) * (met / way.max(f32::EPSILON))
            })
            .collect();
        // only a member getting nearer its place is waited for: a wedged one, or one standing where its last order left
        // it, may never come (rs229 f=9000-10110: a Pawn parked in their base after its scouting held 3 others for 31 s,
        // `slowest=34-48s`)
        let mut coming: Vec<(f32, &(i32, Vec3, &Def), &Vec3)> = us
            .iter()
            .zip(&place)
            .zip(&t)
            // - except one holding on our order: it stands still because it was told to, at the front. Left out, the wave
            // counted only the walkers from the lab, which alone never beat the guard, so it reached to the farthest of
            // them and the front held for it while the lab sent more (vs100 16:00-21:30: `waiting=58 wave=34/34` of 60,
            // `slowest=104s` a Hammer at our base, the attack's `t` held at 218 s for five minutes, `killed=0`)
            // - nearer the place it was sent to, not the one it gets now: the target moves, and the way to the new place
            // against the way to the old read a walking front as standing. 18 of 21 waited 46 s for the one counted, a
            // Janus 2,504 away, and the body met nobody for 90 s at over twice their strength (sim tw67 f=14767-17257,
            // `wave=1/1`). One that is at that place has come, and one after a foe of theirs is in the fight
            .filter(|((x, _), _)| {
                !self.army.stuck.contains_key(&x.0)
                    && (self.army.holding.contains(&x.0)
                        || self.army.chasing.get(&x.0).is_some_and(|e| self.world.enemies.contains_key(e))
                        || match (self.army.slot_t.get(&x.0), self.army.slot_d.get(&x.0)) {
                            (Some((_, to)), Some(&was)) => {
                                let left = x.1.d2(to);
                                left < was || left <= x.2.speed * tick
                            }
                            _ => true,
                        })
            })
            .map(|((x, p), &ti)| (ti, x, p))
            .collect();
        coming.sort_by(|a, b| a.0.total_cmp(&b.0));
        // and only as many as the fight needs: the first to arrive, until together they beat what can meet them there by
        // then. The rest stream in behind. Waiting for every one, the Pawns at the front stood still for each Mace or
        // Hammer walking out from the lab, 1500-2000 away (rs230 f=9900-15240: `slowest=37-52s`, 3-6 of 4-8 holding for
        // three minutes). None enough: all of them, as the fight was taken on the whole body
        let mix = self.enemy_mix();
        // the wave ends where the fight it starts is over before the next member arrives: one that arrives while the
        // fight still runs is in that fight, so it goes with the wave instead of after it. Cut at the first force that
        // barely beats the guard, the wave kept nothing (square law: a strength just over theirs keeps ~0 of itself) and
        // the rest came one by one into a tower whose hp it had hardly dented (rs236 8:40-9:58: 1-5 of 8 in the Twin
        // Guard's reach at any time, `wave=5/6`, 10 lost to it and nothing taken)
        // The front holds only until the fight can start: the first arrival at which those come so far beat what meets them
        // there. The wave's later members arrive while the fight runs and join it; held for the wave's last member, the
        // whole front waited 74-107 s for a Hammer walking out from our lab with a wave of 55-61 (vs100 replayed, 18:00-22:30:
        // `wave=55/55 slowest=74s`, `wave=61/61 slowest=107s`, a fight against their base long enough for every member to
        // arrive in it)
        let fight = |wave: &[(i32, f32)], ti: f32| {
            // the wave's fire on what stands there, closing on what outranges it (`force_of`): weighed against their
            // army's mix, Blitzes read as beating two Light Laser Towers and the commander between them, went alone
            // ahead of the Stouts, and six died for one tower (sim hh1 f=12127-12542: `wave=13/15 beats=5106/2027`,
            // the towers' reach 435 against the Blitz's 172); their mix only where nothing is known to stand there
            let (g, there) = need(ti);
            let w = self.force_of(&super::econ::merge_kinds(wave), if there.is_empty() { &mix } else { &there });
            (w.strength() > g.strength()).then(|| g.hp / w.dps.max(f32::EPSILON))
        };
        let own: Vec<(f32, i32, f32)> = coming.iter().map(|c| (c.0, c.1.2.id, 1.0)).collect();
        // ours alone never win it: the allies whose orders take them to the same fight are in it too, each from when it gets
        // there. The front was chosen with them counted (`come_by`), and what stands there is all of theirs: by our own alone
        // T1's 16 waited 175 s for a wave of 6,487 against 50,118 (v1a207 25:13), as did every body no wave of its own would
        // do for. An ally that doesn't come holds nobody: the start told is a forecast, and once it is past, only those
        // already there count, until the body's place is decided anew
        let far = us.iter().map(|x| x.2.range_ground).fold(0.0f32, f32::max);
        let told = self.army.joint_by.get().filter(|j| j.0.d2(&target) <= far && self.army.order_frame <= j.1);
        let late = told.is_some_and(|j| f > j.1);
        let come = || {
            // those of a kind within a gun's reach of each other get there together: one walk for them all
            let mut near: std::collections::BTreeMap<(i32, i32, i32), (Vec3, f32)> = Default::default();
            for (kind, at, aim) in aims() {
                let Some(d) = self.def(kind).filter(|d| d.speed > 0.0 && !d.commander && d.is_armed()) else { continue };
                // the same fight: a foe between the two bodies is under the guns of both
                if aim.d2(&target) > d.range_ground + far {
                    continue;
                }
                let cell = d.range_ground.max(1.0);
                near.entry((kind, (at.x / cell) as i32, (at.z / cell) as i32)).or_insert((at, 0.0)).1 += 1.0;
            }
            near.into_iter()
                .filter_map(|((kind, ..), (at, n))| {
                    let d = self.def(kind)?;
                    if at.d2(&target) <= d.range_ground + far {
                        return Some((0.0, kind, n));
                    }
                    (!late).then(|| (self.walk_own(d, at, target, d.range_ground), kind, n))
                })
                .collect()
        };
        let ((wave, reached, begins), mates) = joint_wave(&own, come, &fight);
        let mut slowest = reached.checked_sub(1).map_or((0.0f32, None), |i| (coming[i].0, Some((coming[i].1, coming[i].2))));
        let wave_t = slowest.0;
        self.army.joint_by.set(match begins {
            Some(ti) if mates > 0.0 => told.or(Some((target, f + (ti * FPS) as i32))),
            _ => told.filter(|_| mates > 0.0),
        });
        if let Some(t0) = begins {
            // (who the start waits for: one of ours, or an ally that arrives then)
            slowest = (t0, coming.iter().find(|c| c.0 == t0).map(|c| (c.1, c.2)));
        }
        let who = slowest.1.map_or(String::new(), |(x, p)| {
            format!(
                "{}#{}@{:.0},{:.0} d={:.0} was={:.0}",
                x.2.name,
                x.0,
                x.1.x,
                x.1.z,
                x.1.d2(p),
                self.army.slot_d.get(&x.0).copied().unwrap_or(-1.0)
            )
        });
        let slowest = slowest.0;
        // how far behind the target the last row stands, and the rows: a body deeper than its reach fights in parts
        let behind = order
            .iter()
            .filter(|&&i| place[i].d2(&target) > reach(us[i].2) + us[i].2.radius)
            .count();
        let who = format!(
            "{who} wave={}/{} beats={:.0}/{:.0} wave_t={wave_t:.0}s foes={:.0} off_ground={off_ground} rows={rows} spread={spread_to} behind={behind} allies={mates:.0}",
            reached,
            coming.len(),
            // (the wave's strength over what it must beat by the time the fight starts)
            {
                let there = need(slowest).1;
                self.force_of(&super::econ::merge_kinds(&wave), if there.is_empty() { &mix } else { &there }).strength()
            },
            need(slowest).0.strength(),
            need(slowest).1.iter().map(|k| k.1).sum::<f32>()
        );
        let places = us
            .iter()
            .zip(place)
            .zip(t)
            .map(|((x, p), ti)| {
                let d = x.1.d2(&p);
                if ti + tick < slowest {
                    (x.0, x.1, true, d, p)
                } else {
                    (x.0, p, false, d, p)
                }
            })
            .collect();
        (places, slowest, who)
    }

    /// The army's move: attack the enemy asset that pays most for the travel when we outfight what guards it, else
    /// hold in front of our most exposed extractor.
    /// The looks this frame may take (`army_loop`; a pass is one, and each target it weighs one more): its share of the
    /// last tick's looks over the frames left to the
    /// next tick (counted, never timed, so the same game decides the same on any machine); once this tick has taken
    /// more than the whole last one, as many as it has taken so far, which leaves one frame half of it at most. All on
    /// the tick's frame, 76 passes took 40 ms and 31 frames a minute went over the 33 ms a frame has (rs266 replayed,
    /// 35:00), while the 29 frames to the next tick did nothing of the army's. Counted by passes alone, one frame took
    /// 28 passes that weighed 1273 targets, a route asked for each (rs273 Glitters replayed, 25:00: `army.attack=56/28`
    /// ms, `att.path=43/1273`): a pass near their base weighs every building of theirs, one far off none
    fn army_share(&mut self, f: i32) -> i64 {
        let tick = (f - SLOW / 2).div_euclid(2 * SLOW);
        if self.army_passes.2 != tick {
            self.army_passes = (0, self.army_passes.0, tick);
        }
        // the frames after this one up to the next tick that carry a run on (a slow update's frame does not)
        let left = (1..2 * SLOW)
            .take_while(|d| (f + d).rem_euclid(2 * SLOW) != SLOW / 2)
            .filter(|d| (f + d).rem_euclid(SLOW) != 0)
            .count() as i64;
        let (now, last) = (self.army_passes.0, self.army_passes.1);
        // past the whole last tick's count, the last says nothing of what is left: the frame's ceiling alone bounds it,
        // what the frame's measured time holds at the most one army look costs (`ARMY_MS`; owner, 2026-12-02: "anything
        // that grows without limit is unacceptable"). One pass always goes, or the army never moves
        // no cap (owner, 2026-12-04: "remove the frame cap"): a tick's passes all run on its frame
        let _ = (left, now, last);
        i64::MAX
    }

    /// What killing one of their units takes from them, in metal: its cost, which they pay again to have it back, and
    /// what it makes for them until then - they have it back once their income has paid it and a constructor of theirs has walked
    /// there and built it, whichever is later, and never later than our horizon (`gone_for`; by the income alone a Construction
    /// Turret was back in a second and a Fusion Reactor in ten at 380 metal a second, and what they do counted for next to
    /// nothing. Owner, 2026-12-29: "you should destroy build power - very valuable"). What it makes: its metal and its energy (at the converter's rate), a converter's
    /// metal, an extractor's at its spot, and a builder's share of their spending, its build power over all their known
    /// build power (a Construction Turret, a constructor, a lab: what their income goes through). The owner, 2026-12-08:
    /// "the high value targets are enemy construction turrets, converters, advanced fusions, fusions, constructors";
    /// weighed at cost alone, a 300-metal Construction Turret that spends a sixth of their income stood level with a
    /// 300-metal wall of nothing.
    pub(crate) fn kill_worth(&self, g: &Game, d: &Def, at: Vec3, theirs: TheirBuild) -> f32 {
        let e_per_m = self.defs.e_per_m;
        let value = d.value(e_per_m);
        let inc = self.their_m_inc;
        if inc <= 0.0 {
            return value;
        }
        let mut rate = d.make_m - d.upkeep_m + super::econ::energy_rate(d, g) / e_per_m;
        if let Some(c) = d.param("energyconv_capacity").and_then(|v| v.parse::<f32>().ok()) {
            rate += c / e_per_m;
        }
        if d.is_mex() {
            rate += self
                .spots
                .iter()
                .min_by(|a, b| a.pos.d2(&at).total_cmp(&b.pos.d2(&at)))
                .map_or(0.0, |s| s.metal * d.extracts);
        }
        if d.build_speed > 0.0 && theirs.all > 0.0 {
            rate += inc * (d.build_speed / theirs.all).min(1.0);
        }
        // along: a bound - the straight way from their start, so it is told back early, never late
        let way = at.d2(&self.enemy_home) / theirs.speed.max(f32::EPSILON);
        value + rate.max(0.0) * gone_for(value / inc, way, d.build_time / theirs.one.max(f32::EPSILON), self.h)
    }

    /// What they build with: their known build power (every unit of theirs seen that builds, their commander always: it is
    /// there, seen or not), and the power and speed of their quickest walking constructor. Not modelled: how many build at one place
    pub(crate) fn their_bp(&self) -> TheirBuild {
        let seen: f32 = self
            .world
            .enemies
            .values()
            .filter(|e| e.def != self.their_com)
            .filter_map(|e| self.def(e.def))
            .map(|d| d.build_speed)
            .sum();
        let con = self.their_rebuilder();
        TheirBuild {
            all: seen + self.def(self.their_com).map_or(0.0, |c| c.build_speed),
            one: con.map_or(0.0, |k| k.build_speed),
            speed: con.map_or(0.0, |k| k.speed),
        }
    }

    /// The army's tick: goes on with a run of passes cut short last frame (`army_run`, its members still alive and
    /// home), or starts a new one (`army_start`: hunts, raid party, scout) with the raiders already hunted counted as
    /// covered; then runs this frame's passes (`army_loop`).
    pub fn army_tick(&mut self, g: &mut Game) {
        let mut tp = std::time::Instant::now();
        // a tick's passes are spread over the frames to the next tick (`ArmyRun`): a run not done goes on from here
        let (alive, covered, posts, post_rid, carried, notes) = match self.army_run.take() {
            Some(r) => (
                r.alive
                    .into_iter()
                    .filter(|u| self.world.own.contains_key(u) && !self.army.away(u))
                    .collect::<Vec<i32>>(),
                r.covered,
                // (a hunt of the frames between may have taken one from its post)
                r.posts.into_iter().filter(|(u, _)| !self.army.away(u)).collect(),
                r.post_rid.into_iter().filter(|(u, _)| !self.army.away(u)).collect(),
                r.carried,
                r.notes,
            ),
            None => {
                let alive = self.army_start(g, &mut tp);
                // a raider a hunt is on is answered: the army does not weigh an intercept of it too. Weighed again without
                // the hunters, the army went intercept on the hunted Leveler and attack once the hunt ended, 10 reversals in
                // minute 20 of the gate game in memory (f=36547-36877, `[ANV-HUNT]` on #4760 n=5, the whole read n=14 / 19)
                let covered: BTreeSet<i32> = self.army.hunt.values().copied().collect();
                (
                    alive,
                    covered,
                    BTreeMap::new(),
                    BTreeMap::new(),
                    false,
                    Vec::new(),
                )
            }
        };
        self.army_loop(g, tp, alive, covered, posts, post_rid, carried, notes);
        let mut tp = std::time::Instant::now();
        self.army_rest(g);
        self.time_part("army.rest", &mut tp);
    }

    /// The members with no order, whether of the body or under a part of the army's own (a hunt, the raid, the scout), not
    /// yet asked for since their last order ended. The body's were left out, for the pass's `micro` to answer, but no pass
    /// comes without an event: the Tick #2274's step of 24 was over 6 frames after it arrived, its idle told while the
    /// order still counted as on its way, and nothing else happened for 45 frames (sim vs9 f=17827-17925, the idle stop at
    /// 9:58)
    pub(crate) fn army_asking(&self, g: &Game) -> Vec<(i32, &'static str)> {
        self.army
            .rested
            .iter()
            // (whether it was asked for already is known here, whether it has an order only by the engine: that one last)
            .filter(|&&u| self.army.asked.get(&u).copied() != Some(g.last_sent_at(u).unwrap_or(0)))
            // (a hunter that stands till its hunt goes in has its answer: `hunt_goes`)
            .filter(|&&u| !self.army.hunt_goes.contains_key(&u))
            .filter(|&&u| self.army.members.contains(&u) && !g.order_on_way(u) && g.unit_order_count(u) == 0)
            .map(|&u| (u, self.commander(u)))
            .filter(|(_, c)| matches!(*c, "army" | "hunt" | "raid" | "escort" | "scout" | "bomb"))
            .collect()
    }

    /// Whether an enemy come into sight or radar since the hunt last ran (`Army::sighted`) is a raider on ground we hold
    /// or walking onto it (`raid_ground`), that no hunt is on: the hunt is then run between two
    /// rounds (`army_parts`), as a player answers the raider when it shows up. Left to the round, which stands 10 s, four
    /// Incisors seen at our Construction Vehicle #2155's extractor site at f=17625 were hunted at f=17797, after the
    /// builder had left the site, and two more extractors and the builder died by f=18082 (sim gt2, the `unfinished`
    /// stop at 10:04; owner, 2026-12-15: "address raids with units instead of running away"). Each enemy is weighed once,
    /// at its first army frame after the event
    pub(crate) fn raid_seen(&mut self) -> bool {
        if self.army.sighted.is_empty() {
            return self.army.raid_new;
        }
        let come = self.raid_ground(true);
        let new = std::mem::take(&mut self.army.sighted).into_iter().any(|id| {
            self.world.enemies.get(&id).is_some_and(|e| {
                (e.los || e.radar)
                    && come(e.pos, e.vel, self.reach_of(e.def))
                    && !self.army.hunt.values().any(|h| *h == id)
                    && self.def(e.def).is_some_and(|d| d.is_armed() && d.mobile && !d.flies)
            })
        });
        self.army.raid_new |= new;
        self.army.raid_new
    }

    /// Between two rounds, the part that commands a member whose order is over says what it does next: its scout's next
    /// place, the party's next leg, the hunt's end. The army's own choice stands 10 s (`army_next`), but a walk that ends
    /// inside them is an event to answer: left to the round, the Tick #1063 stood at its scout's place (6626,72) from
    /// f=4440 to its next order at f=4477, which lands 31 frames later (sims vp1-vp3, the idle stop at 2:30; vp4's Pawn
    /// #1084 the same at 4:03). Only the parts asked for run, once for each order that ended. One let go by its part is
    /// the body's again, and is given work at once (`army_rest`)
    pub(crate) fn army_parts(&mut self, g: &mut Game) {
        let mut tp = std::time::Instant::now();
        let asking = self.army_asking(g);
        let own = &self.world.own;
        self.army.members.retain(|u| own.contains_key(u));
        self.army.asked.retain(|u, _| own.contains_key(u));
        for &(u, _) in &asking {
            self.army.asked.insert(u, g.last_sent_at(u).unwrap_or(0));
        }
        let of = |c: &str| asking.iter().any(|a| a.1 == c);
        // in the round's order: the hunt takes its members first, then the party, then the scout
        self.mend(g);
        if of("hunt") || self.army.raid_new {
            self.hunt(g);
        }
        self.time_part("army.hunt", &mut tp);
        if self.army.lent_new {
            self.lent_step(g);
        }
        if of("raid") {
            self.raid_parties(g);
        }
        self.time_part("army.raidp", &mut tp);
        if of("escort") || !self.army.escort_new.is_empty() {
            self.escort(g);
        }
        self.time_part("army.escort", &mut tp);
        if of("scout") {
            self.scout(g);
        }
        self.time_part("army.scout", &mut tp);
        if of("bomb") {
            self.bomb_run(g);
        }
        self.time_part("army.bomb", &mut tp);
        self.army_rest(g);
        self.time_part("army.rest", &mut tp);
    }

    /// The tick's start: the members, the wedged, the spacing, the hunt and the scout; the members free to decide
    fn army_start(&mut self, g: &mut Game, tp: &mut std::time::Instant) -> Vec<i32> {
        self.line_up(g);
        self.time_part("army.line", tp);
        let alive: Vec<i32> = self
            .army
            .members
            .iter()
            .copied()
            .filter(|u| self.world.own.contains_key(u))
            .collect();
        self.army.members = alive.iter().copied().collect();
        // what this decision weighs of theirs: where each enemy stands, and how far it may walk before it is weighed again
        let tick = (2 * super::SLOW) as f32 / FPS;
        self.army_seen = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar)
            .map(|e| {
                let d = self.def(e.def);
                (e.id, (e.pos, d.map_or(0.0, |d| d.weapons.iter().map(|w| w.range).fold(d.speed * tick, f32::max))))
            })
            .collect();
        let t = self.army_ticks.get();
        self.army_ticks.set((t.1, g.frame));
        // the routes kept are those a pass of the last tick walked on (`army_route`): the cache holds no more than the
        // bodies use. Trimmed instead to each group's own targets, one group's pass dropped the others' routes, and
        // 231,623 of 350,000 routes asked were ones the cache had held and lost (rs275 replayed to 24:15, 723 ends in all)
        self.route_cache.borrow_mut().retain(|_, routes| {
            routes.retain(|r| r.2 >= t.1);
            !routes.is_empty()
        });
        // a wedged member seen to move again (freed, or pushed) counts again
        let delay = self.order_delay as f32 / FPS;
        let stuck: BTreeMap<i32, Vec3> = self
            .army
            .stuck
            .iter()
            .filter(|(u, p)| {
                self.world.own.get(u).is_some_and(|o| {
                    o.pos.d2(p) <= self.def(o.def).map_or(0.0, |d| d.speed) * delay
                })
            })
            .map(|(u, p)| (*u, *p))
            .collect();
        for u in self.army.stuck.keys().filter(|u| !stuck.contains_key(u)) {
            g.log(&format!("[ANV-WEDGED] f={} #{u} free", g.frame));
        }
        self.army.stuck = stuck;
        let (crowd, mut crowd_of, n_of) = self.group_crowd();
        // a kind's spacing is kept from the look that saw the most of it: a player who saw eleven Grunts walk in a clump
        // keeps that picture while two of them are on the screen. A look takes its place when it sees as many, or all of
        // the kind we still know of. Read from each look alone, a kind out of sight took the overall median (our own
        // army's gaps, mostly) and came back with whatever two of it showed: the same 23 of ours read dps 1,057-1,408
        // on seven looks running as `spacing` went 40, 47, 41, 44, their Hammers' and Januses' blasts landing on more
        // and on fewer, and the attack on their commander was begun and called off 13 times in a minute (the gate's
        // game in memory, f=22177-22747)
        let mut known: BTreeMap<i32, usize> = BTreeMap::new();
        for d in self.world.enemies.values().map(|e| e.def).chain(self.world.own.values().map(|o| o.def)) {
            *known.entry(d).or_default() += 1;
        }
        for (k, n) in &n_of {
            let Some(v) = crowd_of.get(k) else { continue };
            let full = self.crowd_kept.get(k).is_none_or(|kept| *n >= kept.1.min(known.get(k).copied().unwrap_or(0)));
            if full {
                self.crowd_kept.insert(*k, (v.clone(), *n));
            }
        }
        for (k, kept) in &self.crowd_kept {
            crowd_of.insert(*k, kept.0.clone());
        }
        if crowd != self.defs.crowd || crowd_of != self.defs.crowd_of {
            self.defs.crowd_of = crowd_of;
            self.crowd_gen = self.crowd_gen.wrapping_add(1);
            self.defs.crowd_n = self.crowd_gen;
            // splash reads it: every dps changes, and the forces taken this frame with it (`force_ctx`, `our_force_met`).
            // Kept, the force values after it differed from the same values taken fresh (rs264 decide f=10950: a post's
            // `held=39` cached against 32 fresh)
            self.defs.crowd = crowd;
            *self.force_cache.borrow_mut() = None;
            self.met_cache.set(None);
        }
        self.time_part("army.start", tp);
        self.mend(g);
        self.hunt(g);
        self.time_part("army.hunt", tp);
        if self.army.lent_new {
            self.lent_step(g);
        }
        self.raid_parties(g);
        self.time_part("army.raidp", tp);
        self.escort(g);
        self.time_part("army.escort", tp);
        self.scout(g);
        self.time_part("army.scout", tp);
        self.bomb_run(g);
        self.time_part("army.bomb", tp);
        self.eyes_step(g);
        self.time_part("army.eyes", tp);
        alive.into_iter().filter(|u| !self.army.away(u)).collect()
    }

    /// The share of our dead they have fielded against us, by metal: their units of the kinds we lost over what we
    /// lost of those kinds. 0 until one is seen; it cannot pass 1 (an id used again is counted again)
    pub fn turned_share(&self) -> f32 {
        let m = |k: &BTreeMap<i32, f32>| -> f32 {
            k.iter()
                .filter_map(|(&d, &n)| self.def(d).map(|d| n * d.value(self.defs.e_per_m)))
                .sum()
        };
        (m(&self.world.turned_kinds) / m(&self.world.lost_kinds).max(f32::EPSILON)).min(1.0)
    }

    /// The tick's passes: an intercept takes the members it needs, nearest first, and the rest decide again (one raider
    /// took the whole army - rs059: 168 of 170 decisions were intercepts, n=105 on one Incisor, while their army of
    /// 29029 came on). Each frame takes its share of the passes (`army_share`); a run cut short is kept (`army_run`)
    /// and goes on next frame, the posts given only once it ends
    #[allow(clippy::too_many_arguments)]
    fn army_loop(
        &mut self,
        g: &mut Game,
        mut tp: std::time::Instant,
        mut alive: Vec<i32>,
        mut covered: BTreeSet<i32>,
        mut posts: BTreeMap<i32, Vec3>,
        mut post_rid: BTreeMap<i32, (i32, Option<i32>)>,
        mut carried: bool,
        mut notes: Vec<String>,
    ) {
        let mut passes = self.army_share(g.frame);
        // what our towers and commander hold at a building against a raider's kind: it reads only what stands (our armed
        // buildings, the commander), which no pass of this loop moves, so it is kept for the frame - made again for every
        // intercept it was 111 of a 292 ms frame (rs266 37:00 replayed: `rd.stand=111/50766` in one frame of 89 passes)
        let mut stand_s: BTreeMap<(i32, i32), f32> = BTreeMap::new();
        // the attack's value and each raider's best meeting place, for the body they were worked out on: a raider skipped
        // leaves the body as it was, and the next pass valued every target and every raider at every building again - once
        // per raider skipped, the square of the raiders (rs266 37:00 replayed: 73 skips a tick, `army.attack=97/89` and
        // `army.raiders=166/89` ms/passes in one 292 ms frame). Only `covered` grows between such passes, and it only filters
        // kept from the last tick while nothing of theirs was seen or gone and none of ours lost since (`Army::kept`): the
        // same news the attack's hold already trusts (`Army::held`). Weighed again on every wake, the army weighed every
        // target on every tick of a fight: in minute 14 of v1a42 replayed it held no tick (`army.held=0/1`), was woken 59
        // times, 22 of them by a hit on one of ours alone (`army.wake.damaged`), and weighed 1,508 targets (`att.eval`);
        // all parts together 75,555 calls that minute against the 15,000 bound (owner, 2026-12-10: "NOT MORE THAN 250
        // WHATEVER PER SECOND"). A hit changes no count, no place of theirs and no loss: what it takes shows as a loss
        let key0 = (self.world.enemy_gen, self.world.armed_gen, self.world.lost_m.to_bits());
        let mut memo: Option<Memo> = self.army.kept.take().filter(|k| k.0 == key0).map(|k| k.1);
        // the pass that must weigh the attack for the body as it now is (`sub` below)
        let mut fresh = false;
        // the frame's own: the groups read only their units and the clock, the same for every pass below
        let f = g.frame;
        let unknown = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| d.mobile)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        // their armed units as a player reads them: in groups, not one by one. Units of one kind within one weapon range of
        // the group's first, last seen within the time that kind needs to cross that range of it, fight as one; the
        // group is the disc that holds where every member may be. Every guard below walks the groups: walked unit by unit,
        // inside the loops over raiders, buildings and our units, the army took 331 of 364 s a minute at 55:00 with 182 of
        // theirs remembered - the game ran at a sixth of its speed (rs259 `[ANV-TIME] f=99000`)
        let groups: Vec<Group> = {
            let mut gs: Vec<Forming> = Vec::new();
            for e in self.world.enemies.values() {
                let Some(d) = self
                    .def(e.def)
                    .filter(|d| d.is_armed() && (!d.builder || d.commander))
                else {
                    continue;
                };
                let u = e.uncertainty(&self.defs, f, unknown);
                let join = gs.iter_mut().find(|(gr, seed, su, _)| {
                    gr.def == e.def
                        && seed.d2(&e.pos) <= d.range_ground
                        && (u - su).abs() <= d.range_ground
                });
                match join {
                    Some((gr, _, _, members)) => {
                        gr.n += 1.0;
                        gr.lacks += d.health - self.world.enemy_hp(e, d);
                        gr.vel.x += e.vel.x;
                        gr.vel.z += e.vel.z;
                        members.push((e.pos, u));
                    }
                    None => gs.push((
                        Group {
                            def: e.def,
                            pos: e.pos,
                            u,
                            n: 1.0,
                            lacks: d.health - self.world.enemy_hp(e, d),
                            vel: e.vel,
                        },
                        e.pos,
                        u,
                        vec![(e.pos, u)],
                    )),
                }
            }
            let mut out: Vec<Group> = gs
                .into_iter()
                .map(|(mut gr, _, _, members)| {
                    let k = members.len() as f32;
                    let (sx, sz) = members
                        .iter()
                        .fold((0.0, 0.0), |a, m| (a.0 + m.0.x, a.1 + m.0.z));
                    let mut c = members[0].0;
                    c.x = sx / k;
                    c.z = sz / k;
                    gr.pos = c;
                    gr.vel.x /= k;
                    gr.vel.z /= k;
                    gr.u = members.iter().map(|m| m.1 + m.0.d2(&c)).fold(0.0, f32::max);
                    gr
                })
                .collect();
            // their commander unseen stands where a player knows it is, at their start - where the attack below targets it
            // (`com_seen.unwrap_or(self.enemy_home)`) - so it guards there too: counted only when remembered, the waves into
            // their base read it as absent (sim self118 f=9007: `corcom#-1 meet=47`, 5 Pawns sent at (6704,3235) beside
            // corcom #1008 at (6626,3262) and 9 Grunts, all 5 dead at 5:24-5:26; ~50 more fighters died 1-2 at a time on
            // the same road 9:53-15:50)
            if !self.world.enemies.values().any(|e| e.def == self.their_com)
                && self.def(self.their_com).is_some()
            {
                out.push(Group {
                    def: self.their_com,
                    pos: self.enemy_home,
                    u: 0.0,
                    n: 1.0,
                    lacks: 0.0,
                    vel: Vec3::default(),
                });
            }
            out
        };
        let mut seen = self.army_looks.get();
        'pass: loop {
            self.time_part("army.icpt", &mut tp);
            // the targets the last pass weighed (`army_share`)
            let weighed = self.army_looks.get() - seen;
            seen += weighed;
            passes -= weighed;
            self.army_passes.0 += weighed;
            self.budget
                .army_ever.set(self.budget.army_ever.get() + weighed);
            if alive.is_empty() {
                break;
            }
            if passes <= 0 {
                self.army_run = Some(ArmyRun {
                    alive,
                    covered,
                    posts,
                    post_rid,
                    carried,
                    notes,
                });
                return;
            }
            passes -= 1;
            self.army_passes.0 += 1;
            self.budget.army_ever.set(self.budget.army_ever.get() + 1);
            // the members that can go: a wedged one gets the orders but adds no strength or place
            let body: Vec<i32> = alive
                .iter()
                .copied()
                .filter(|u| !self.army.stuck.contains_key(u))
                .collect();
            let body = if body.is_empty() { alive.clone() } else { body };
            let same = memo.as_ref().is_some_and(|m| m.0 == body);
            // the body less the posts this look has taken: a post is weighed against what the body it was taken from could
            // do by going out, and the rest can do no more than that body. So while a post still wins against that, it is
            // taken without weighing the attack again; when none does, the pass is run again for the body that is left.
            // Weighed afresh after every post, the attack ran 421-922 times a minute over about 25 targets each (v1a34:
            // `att.path` 19,410 at 34:00, 16,305 at 35:00, 14,192 at 20:00; 15-17 posts a look at 28:00-30:00). (A body
            // that leaves units home loses less there, so the rest's attack can read above the whole body's: the pass run
            // again is where that is weighed.)
            let sub = !same && !fresh && memo.as_ref().is_some_and(|m| body.iter().all(|u| m.0.contains(u)));
            fresh = false;
            let same = same || sub;
            let pos: Vec<Vec3> = body
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .map(|o| o.pos)
                .collect();
            let c = pos
                .iter()
                .fold(Vec3::default(), |a, p| a.add(p))
                .scale(1.0 / pos.len() as f32);
            // their Commander out of sight: what the body sees rules its place out as a scout's look does, and the goal that
            // hunts it reads those looks (`HUNTED`, `com_hunt`)
            let com_unseen = self.setup.modoption("deathmode").is_none_or(|m| m == "com")
                && self.def(self.their_com).is_some()
                && !self.world.enemies.values().any(|e| e.def == self.their_com && (e.los || e.radar));
            if com_unseen {
                let f = g.frame;
                for &u in &body {
                    let Some((p, l)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o.pos, d.los))) else {
                        continue;
                    };
                    if l > 0.0 && !self.army.looked.iter().any(|(q, r, lf)| *lf == f && q.d2(&p) + l <= *r) {
                        Self::look_at(&mut self.army.looked, p, l, f);
                    }
                }
            }
            let speed = body
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .filter_map(|o| self.def(o.def))
                .map(|d| d.speed)
                .fold(f32::MAX, f32::min);
            // the body's members' kinds: its walk is the longest of theirs (`walk_group`)
            let body_defs: Vec<&Def> = body.iter().filter_map(|u| self.world.own.get(u)).filter_map(|o| self.def(o.def)).collect();
            let us: Vec<(i32, f32)> = body
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .map(|o| (o.def, 1.0))
                .collect();
            // a kind of theirs' dps against our body, the same for every guard of this pass: worked out once per kind. `us`
            // holds our units one by one, so each was a walk over them and their weapons again for every guard of every
            // target (rs266 31:00: `army.attack=46902/1190` ms a game minute replayed)
            let dps_us: std::cell::RefCell<crate::det::HashMap<i32, f32>> = Default::default();
            let force_us = |m: &[(i32, f32)]| -> Force {
                let mut f = Force::default();
                for &(u, w) in m {
                    if let Some(d) = self.def(u) {
                        let v = *dps_us
                            .borrow_mut()
                            .entry(u)
                            .or_insert_with(|| self.dps_vs(d, &us));
                        f.dps += w * v;
                        f.hp += w * d.health;
                    }
                }
                f
            };
            // the main body: the members not out on a chase
            // - at the health they have, as theirs are (`Group::lacks`): a hurt one fires whole and dies sooner (v1a183's
            // Decurion #7888 fought its last five minutes at 14-24%)
            let mut ours = self.force_of(&us, &self.enemy_mix());
            ours.hp -= body
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .filter_map(|o| self.def(o.def).map(|d| crate::world::lacks(o.hp, d.health)))
                .sum::<f32>();
            // the metal the army is, and the reach it closes to: the shortest, as every unit must get into range to fire
            let army_m: f32 = us
                .iter()
                .filter_map(|&(i, _)| self.def(i))
                .map(|d| d.value(self.defs.e_per_m))
                .sum();
            let our_range = us
                .iter()
                .filter_map(|&(i, _)| self.def(i))
                .map(|d| d.range_ground)
                .fold(f32::MAX, f32::min);
            // the enemy force that can be at p when we arrive: every armed enemy remembered whose reach plus the ground it
            // may have covered since seen, plus what it covers while we travel, includes p
            let unseen = {
                let seen: Vec<(i32, f32)> = self
                    .world
                    .enemies
                    .values()
                    .filter(|e| {
                        self.def(e.def)
                            .is_some_and(|d| d.is_armed() && d.mobile && !d.builder)
                    })
                    .map(|e| (e.def, 1.0))
                    .collect();
                let (fe, fs) = (self.enemy_force(), force_us(&seen));
                Force {
                    dps: (fe.dps - fs.dps).max(0.0),
                    hp: (fe.hp - fs.hp).max(0.0),
                }
            };
            let mix = self.enemy_mix();
            // `from`: where the units would stand otherwise - the unseen part that reaches both meets them either way, so
            // only what reaches p and not there is what going to p adds
            // `army`: their army alone, without the towers and the commander, which stay where they are. Their army is what
            // can raid our base while ours is away; with the towers in, `enemy army - guard` read below 0 at every base of
            // theirs (rs210: `home_lost=0` on 287 of 289 attack lines, 10:26-11:37 the army went for their commander while
            // Levelers, Gators and Brute #1457 killed 2318 metal at our lab exits)
            // `mine`: the enemies counted at p (all of them, or those for which p is the nearest front) and whether the part of
            // their army we have not seen counts there
            // `react`: the seconds before they can know of the fight - their units walk toward it only from then, the ones we
            // remember and the ones we have not seen alike (rs258 f=4080: Grunt #955 last seen 1828 off at their side, its
            // disc grazing the reach, counted as a second Grunt at our middle extractor - `gs=274` - and our one Pawn never
            // went for the one Grunt that killed it)
            // the kinds of theirs at p by then, each by how much of it is there: what the guard is made of, and so what a
            // post there fights (`facing`)
            // `body`: the radius of the ground our units stand on around p (`body_r` for the whole body; 0 for a point)
            // our body's flanking bonus (`crate::flank`, BAR modrules: every unit 1x from the side it faces to 2x from behind):
            // the mean over our kinds of each one's middle and half-spread, by count
            let (fl_avg, fl_dif) = {
                let (mut a, mut d, mut n) = (0.0f32, 0.0f32, 0.0f32);
                for &(u, w) in &us {
                    if let Some(fd) = self.def(u).map(|d| d.flank) {
                        let (av, df) = if fd.mode > 0 { ((fd.max + fd.min) * 0.5, (fd.max - fd.min) * 0.5) } else { (1.0, 0.0) };
                        a += w * av;
                        d += w * df;
                        n += w;
                    }
                }
                if n > 0.0 { (a / n, d / n) } else { (1.0, 0.0) }
            };
            // what of theirs fires on a place `p` and from where: the kinds, and the sum of the directions their fire comes from
            // (each its dps on us over the way from p to it, `dps_us`) with the sum of that dps, read by `flank_of`
            // `share`: how much of a group counts there. Last, the health those counted lack: what guards a place falls that
            // much sooner and fires whole until then (v1a183 6:49-9:00, their Commander at 54-80%)
            let kinds_by = |p: Vec3, army: bool, mine: &dyn Fn(Vec3) -> bool, share: &dyn Fn(&Group, &Def) -> f32| -> (Vec<(i32, f32)>, [f32; 3], f32) {
                let mut m: Vec<(i32, f32)> = Vec::new();
                let mut lacks = 0.0f32;
                let mut dir = [0.0f32; 3];
                for e in &groups {
                    if !mine(e.pos) {
                        continue;
                    }
                    if army && self.def(e.def).is_some_and(|d| !d.mobile || d.commander) {
                        continue;
                    }
                    // their commander too: it builds, but it is armed and it is where it is (rs117: the attack on
                    // (376,1464) read `killed=251 loss=159` while BARb's commander #22344 stood there and killed 8 of our units
                    // 2:51-6:07, Pawns sent 1-5 at a time; 750 metal lost for 86 by 4:00 - an armed builder was no guard)
                    let Some(d) = self
                        .def(e.def)
                        .filter(|d| d.is_armed() && (!d.builder || d.commander))
                    else {
                        continue;
                    };
                    let w = e.n * share(e, d);
                    if w > 0.0 {
                        // unseen, it is somewhere in the disc it may have crossed: it is at p's reach for the part of that
                        // disc within it (rs041: every Grunt ever seen counted in full everywhere; 20+ defend/retreat flips
                        // with here=4215 against a real army of ~1400) - the area the two share, not the disc's size
                        // against the reach: a disc 1828 off grazing a reach of 1532 counted whole (rs258 f=4080)
                        m.push((e.def, w));
                        lacks += e.lacks * w / e.n;
                        let v = w * *dps_us.borrow_mut().entry(e.def).or_insert_with(|| self.dps_vs(d, &us));
                        let (dx, dz) = (e.pos.x - p.x, e.pos.z - p.z);
                        let len = (dx * dx + dz * dz).sqrt();
                        if len > 0.0 {
                            dir[0] += v * dx / len;
                            dir[1] += v * dz / len;
                        }
                        dir[2] += v;
                    }
                }
                (m, dir, lacks)
            };
            let guard_kinds = |p: Vec3, t_arrive: f32, react: f32, army: bool, mine: &dyn Fn(Vec3) -> bool, body: f32| {
                kinds_by(p, army, mine, &|e, d| {
                    // - and it fires on what of ours is in its reach, which is any of the ground the body stands on: with the
                    // reach taken to the point alone, the Light Laser Tower at (3744,1056) read `guard=411/8250 loss=1379`
                    // six times while the Heavy Laser Tower #3724 788 off (range 620) and the Punishers 1,000 off killed
                    // 57-105 of ours standing around it, 25,000 metal lost there for 1,700 (memory gm2 17:20-26:40)
                    let near = d.range_ground + d.speed * (t_arrive - react).max(0.0) + body;
                    disc_within(e.pos.d2(&p), e.u, near)
                })
            };
            // the kinds a post at `p` meets within `t` seconds: those on course for it (`comes`), and those near enough to
            // walk in and shoot, from when they know of the fight (`react`) to when the post may be weighed again
            // (`REDECIDE_FRAMES`), whichever way they go now.
            // Without those that walk in meanwhile, the refused defences of v1a148 were told under half of what came in
            // .52 of them, .19 with them (.09 by the old count); replayed to 20:00
            let post_kinds = |p: Vec3, t: f32, react: f32| {
                kinds_by(p, false, &|_| true, &|e, d| comes(e.pos, (e.vel.x * FPS, e.vel.z * FPS), e.u, d.range_ground + d.speed * (t - react).clamp(0.0, REDECIDE_FRAMES as f32 / FPS), p, t))
            };
            // the mean flanking bonus of fire from `dir` (`guard_kinds`) on our body: the engine swings a unit's front to its
            // first shooter and barely after (`crate::flank`: each hit spends the mobility that slow updates refill by 0.01),
            // so the fire's mean side is avg - dif x R, R how much of their fire comes from one side (the length of the sum of
            // its directions over the sum of its dps): 1x from one side, 1.5x from all round. Owner, 2026-12-20: "can you
            // weight bonus damage from surrounding enemy units?"; sim sn_1: 95 of our 268 deaths outnumbered where they died
            // while our whole army outweighed theirs (`micro.py` alone)
            let flank_of = |dir: [f32; 3]| -> f32 {
                if dir[2] <= 0.0 {
                    return 1.0;
                }
                let r = ((dir[0] * dir[0] + dir[1] * dir[1]).sqrt() / dir[2]).min(1.0);
                fl_avg - fl_dif * r
            };
            let guard_in = |p: Vec3,
                            t_arrive: f32,
                            react: f32,
                            from: Option<Vec3>,
                            army: bool,
                            mine: &dyn Fn(Vec3) -> bool,
                            unseen_here: bool,
                            body: f32|
             -> Force {
                let (kinds, mut dir, lacks) = guard_kinds(p, t_arrive, react, army, mine, body);
                let mut fg = force_us(&kinds);
                fg.hp = (fg.hp - lacks).max(0.0);
                // what of their army we have not seen stands where it comes from, their base, and defends what it reaches
                // before we do (rs033: every raid read here=0 from seen units alone; the army went in 1-14 at a time and
                // lost 2103 metal for 89)
                // - the part of it fast enough to get there: each kind at its own speed, by its share of their army's value
                // (rs072: 26 Pawns skipped Grunts in our base on gs=6105 against a real army of 949, `unknown` being their
                // fastest mobile - a plane - so the whole unseen army counted as arrived from across the map in 28 s)
                // - from when they can know of the fight: walking from their base the whole time our units take to get there,
                // one Grunt at our middle extractor read `gs=274` (the unseen Grunts arriving from their base 1436 off in 18 s)
                // against our one Pawn 590 away, so the Pawn stood by unfired while that one Grunt killed the extractor and the
                // Radar (rs258 f=4080 `[ANV-SKIP] #9015 ... n=1 of 1 loss=inf gs=274`); no other Grunt came before 2:27
                let t_unseen = (t_arrive - react).max(0.0);
                let part_at = |q: Vec3| -> f32 {
                    let dist = self.enemy_home.d2(&q);
                    let (mut there, mut all) = (0.0f32, 0.0f32);
                    for &(t, w) in &mix {
                        if let Some(d) = self.def(t) {
                            let v = w * d.value(self.defs.e_per_m);
                            all += v;
                            if d.speed * t_unseen >= dist {
                                there += v;
                            }
                        }
                    }
                    there / all.max(f32::EPSILON)
                };
                let part = if unseen_here {
                    (part_at(p) - from.map_or(0.0, part_at)).max(0.0)
                } else {
                    0.0
                };
                fg.dps += unseen.dps * part;
                fg.hp += unseen.hp * part;
                // the unseen part fires from where it comes, their base
                let (dx, dz) = (self.enemy_home.x - p.x, self.enemy_home.z - p.z);
                let len = (dx * dx + dz * dz).sqrt();
                if len > 0.0 {
                    dir[0] += unseen.dps * part * dx / len;
                    dir[1] += unseen.dps * part * dz / len;
                }
                dir[2] += unseen.dps * part;
                // and all of it at the flanking bonus its sides give it on our body
                fg.dps *= flank_of(dir);
                fg
            };
            let guard_kind = |p: Vec3, t_arrive: f32, from: Option<Vec3>, army: bool| {
                guard_in(p, t_arrive, 0.0, from, army, &|_| true, true, 0.0)
            };
            let guard_from =
                |p: Vec3, t_arrive: f32, from: Option<Vec3>| guard_kind(p, t_arrive, from, false);
            let guard = |p: Vec3, t_arrive: f32| guard_from(p, t_arrive, None);
            // those of theirs that fight, for who comes to a place (`line::meets`): their Commander builds and doesn't walk
            // to our line. Read by the front choice and by the wave that forms up there, so that both weigh the same foes
            let (foe_kinds, foes): (Vec<(i32, f32)>, Vec<crate::brain::line::Foe>) = groups
                .iter()
                .filter_map(|e| self.def(e.def).filter(|d| d.is_armed() && (!d.builder || d.commander)).map(|d| (e, d)))
                .map(|(e, d)| {
                    let speed = if d.commander { 0.0 } else { d.speed };
                    ((e.def, e.n), crate::brain::line::Foe { pos: e.pos, gone: e.u, range: d.range_ground, speed })
                })
                .unzip();
            // the places the front choice weighed this look, one of which a foe walks to
            let weighed_at: std::cell::RefCell<Vec<Vec3>> = Default::default();
            // what a post at `p` fights besides its raider within `t` seconds: the same for the rule that sends a post, the
            // ones that keep and trim it, and the raider's worth at a building
            let guard_post = |p: Vec3, t: f32, react: f32| -> Force {
                let (kinds, dir, lacks) = post_kinds(p, t, react);
                let mut fg = force_us(&kinds);
                fg.hp = (fg.hp - lacks).max(0.0);
                fg.dps *= flank_of(dir);
                fg
            };
            // what a post at p fights besides its raider: the kinds there by then, or their whole mix where none is seen
            // (what comes unseen comes from all they have)
            let local = |p: Vec3, t: f32, react: f32| -> Vec<(i32, f32)> {
                let k = post_kinds(p, t, react).0;
                if k.is_empty() { self.enemy_mix() } else { k }
            };
            // the raider itself at a post, at what posts against its kind have shown it takes (`post_need`): the part of
            // it the guard leaves out, a raider still walking in. One sum for the rule that sends a post and the one that
            // keeps it: sent with it and kept without, a post of 6 against `gs=1784` was cut to one member the next look
            // on `gs=15`, let go two looks on as the freed five moved the body's centre, and sent again, the same six
            // walking out and back every 3-6 s (the gate's game in memory, f=31297-31687, #3080 and #2800)
            let raider_at = |rid: i32, at: Vec3, t_arrive: f32, react: f32| -> Force {
                let Some((e, rd)) = self.world.enemies.get(&rid).and_then(|e| self.def(e.def).map(|d| (e, d))) else {
                    return Force { dps: 0.0, hp: 0.0 };
                };
                let u = e.uncertainty(&self.defs, f, unknown);
                let near = rd.range_ground + rd.speed * (t_arrive - react).max(0.0);
                let w = (1.0 - disc_within(e.pos.d2(&at), u, near)).max(0.0);
                force_us(&[(rd.id, w * self.post_need(rd.id))])
            };
            // the raiders a post at p fights: those its guard counted there in full over its window (every place each may be
            // is within its reach of p by then). The post was sized against them, so none of them gets a post of its own:
            // one post per raider split the army at one spot into posts of one unit each, every post sized against the
            // whole group again (gate07 f=30007: 15 posts at (1050,2182), each `n=1`, 9 dropped on `a=154 gs=655-912`;
            // 15,922 of 25,208 posts `n=1`; BARb's push of 25-30 at 17:00 met 1-6 of ours at a time, both labs gone by 18:00)
            let fought_at = |p: Vec3, t_arrive: f32, react: f32| -> Vec<i32> {
                self.world
                    .enemies
                    .values()
                    .filter(|e| {
                        self.def(e.def).is_some_and(|d| {
                            d.is_armed()
                                && d.mobile
                                && !d.builder
                                && disc_within(
                                    e.pos.d2(&p),
                                    e.uncertainty(&self.defs, f, unknown),
                                    d.range_ground + d.speed * (t_arrive - react).max(0.0),
                                ) >= 1.0
                        })
                    })
                    .map(|e| e.id)
                    .collect()
            };
            // the posts already out are kept first, on the body as it stood when they were sent: re-picked each tick from
            // the body's own centre, speed and size, a post came and went every tick and took the front with it (rs191
            // f=14460-14760, `[ANV-POST] #8903 ... n=5`, none, `n=6`). One is dropped when its raider is gone from sight
            // (an unseen one is not where it was, rs089) or when what can meet the members there beats them
            self.time_part("army.setup", &mut tp);
            if !carried {
                carried = true;
                let mut groups: BTreeMap<(i32, Option<i32>), Vec<i32>> = BTreeMap::new();
                for &u in &alive {
                    if let Some(&k) = self.army.post_rid.get(&u) {
                        groups.entry(k).or_default().push(u);
                    }
                }
                // where the rest of the body stands: a post given up is a walk back from there if the raider returns
                let body: Vec<Vec3> = alive
                    .iter()
                    .filter(|u| !self.army.post_rid.contains_key(u))
                    .filter_map(|u| self.world.own.get(u))
                    .map(|o| o.pos)
                    .collect();
                let c_body = if body.is_empty() {
                    c
                } else {
                    body.iter()
                        .fold(Vec3::default(), |a, p| a.add(p))
                        .scale(1.0 / body.len() as f32)
                };
                let mut kept_any = false;
                // a raider a kept post fights (`fought_at`): its own post joins that one, as one force at one place
                let mut joins: BTreeMap<i32, (Vec3, (i32, Option<i32>))> = BTreeMap::new();
                'post: for ((rid, guarded), group) in groups {
                    if let Some(&(at, key)) = joins.get(&rid) {
                        notes.push(format!(
                            "[ANV-POST] f={f} #{rid} joined #{} at ({:.0},{:.0}) n={}",
                            key.0, at.x, at.z, group.len()
                        ));
                        for &u in &group {
                            posts.insert(u, at);
                            post_rid.insert(u, key);
                        }
                        kept_any = true;
                        continue;
                    }
                    // every post that ends says why (rs192: posts whose raider died ended with no line)
                    let Some(e) = self.world.enemies.get(&rid) else {
                        notes.push(format!(
                            "[ANV-POST] f={f} #{rid} ended n={} raider gone",
                            group.len()
                        ));
                        continue;
                    };
                    let Some(rd) = self.def(e.def) else { continue };
                    // a post keeps the kind it was sent as: one by our unit stays by that unit; a hunt follows its raider
                    // while seen and ends when it is lost (rs089). Guessed again from the ground, the post at a constructor
                    // became a chase to (1071,665) by their army (rs191 f=14520, `gs=1782` against 529)
                    // and only while its raider is seen: an unseen one's disc grows over every post (`t_raider=0`), and
                    // posts on raiders long out of sight held 13 of 20 members (decide on rs191 f=17850: #5126, #6522,
                    // #6582); a post on one unseen is decided again each tick by the posting rule, as before
                    // - but one unseen that is hitting ours is where it hits: within its reach of the unit it hit last, as a
                    // player knows the raider is at the building that is dying (rs218 f=14490-14580: the post on Leveler
                    // #27037 ended `raider unseen` each tick and was re-made, so the members turned every second, while it
                    // killed 2 extractors, 2 radars and a constructor at our base and then 3 Sentries 7:59-8:22). Heard
                    // within the decision window the base raid is counted over (two slow ticks)
                    // (the engine names an attacker we cannot see as none, and the unit it hit last is often the one that
                    // died: so a hit by no one we see, inside the disc the raider can have crossed since last seen plus its
                    // reach, is its hit - the latest such)
                    let reach = e.uncertainty(&self.defs, f, unknown) + self.world.reach(e.id, rd);
                    let shot_at = self
                        .world
                        .unseen_hits
                        .iter()
                        .rev()
                        .take_while(|h| f - h.1 <= 2 * super::SLOW)
                        .find(|h| h.0.d2(&e.pos) <= reach)
                        .map(|h| h.0)
                        .or_else(|| {
                            self.world
                                .own
                                .values()
                                .filter_map(|o| {
                                    o.hits
                                        .iter()
                                        .rev()
                                        .find(|h| h.2 == rid && f - h.0 <= 2 * super::SLOW)
                                        .map(|h| (h.0, o.pos))
                                })
                                .max_by_key(|x| x.0)
                                .map(|x| x.1)
                        });
                    let seen = e.los || e.radar;
                    // - but a post at a unit of ours is judged as the posting rule sends it: on the raider's disc (where it
                    // may be since last seen) about the unit it guards. Ended there, the posting rule sent it again the same
                    // tick, and its members turned between it and the body every second: 340 such pairs in gate19, 22-27
                    // members on #13963/#27424/#23561 at (1019,3929) against the body at (550,4000), f=38107-38197,
                    // `command move@army.tick` 1,566 and `@army.post` 1,884 in 21:00-23:00
                    let disc = !seen && shot_at.is_none() && guarded.is_some();
                    if !seen && shot_at.is_none() && !disc {
                        notes.push(format!(
                            "[ANV-POST] f={f} #{rid} ended n={} raider unseen",
                            group.len()
                        ));
                        continue;
                    }
                    let e_pos = if seen {
                        e.pos
                    } else {
                        shot_at.unwrap_or(e.pos)
                    };
                    // and when it is back on its side, as a hunt ends: a raider parked at home raids nothing, and on a small
                    // map every seen enemy is within the horizon's reach of a post. Brute #19693 drove home at f=23400 and
                    // stood at (750-810,1935-1950) by BARb's base; the post on it held 8 of our units at (2312,1496) for
                    // 4.5 min (`kept ... t_raider=18 gs=0`, f=22560-31000) while the body's attacks found `here=0`
                    // (rs203: a quarter of our fighter time stood still between the post's order and the body's)
                    if e_pos.d2(&self.home) >= e_pos.d2(&self.enemy_home) {
                        notes.push(format!(
                            "[ANV-POST] f={f} #{rid} ended n={} raider home",
                            group.len()
                        ));
                        continue;
                    }
                    // - but a raider hitting ours now is fought where it hits, whatever the post guards: kept by the
                    // unit it was sent to, 102 of our units stood at (1480,4058) while a Leveler and a Thug 480 away killed
                    // 10 Advanced Bot Lab frames in 13 s (sim self72 20:35-20:53, truth.txt: 169 armed units of ours within
                    // 600, `kept at (1480,4058) n=102 ... t_fight=0`). Whether it is worth meeting there is the same test
                    // below (`a <= gs` drops it): a superior force goes, an inferior one does not feed itself to it
                    // - and a raider in sight is met where it is by members faster than it: a place we see against a guess
                    // of what it will hit next, and a faster unit walking at it closes on it whichever way it turns, while
                    // a slower one can only wait where it may come. Sent back to the unit it guards whenever the raider
                    // was between two shots, one Blitz walked between (688,1024) and the Grunt 1,500 away for 2:18 and
                    // never met it: Grunt #19409 (43 metal) killed 4 extractors, a Radar, a Solar, a Construction Turret,
                    // a Construction Vehicle and a Blitz in full sight (v1a32 f=11737-15967, `kept at (688,1024) ...
                    // on=guard` between `kept at (2294,536)/(2135,851)/(1665,1847) ... on=hit`)
                    let pace = group
                        .iter()
                        .filter_map(|u| self.world.own.get(u))
                        .filter_map(|o| self.def(o.def))
                        .map(|d| d.speed)
                        .fold(f32::MAX, f32::min);
                    // - and chased only while the chase wins where the raider stands: a guard post whose raider walked back
                    // into its army was judged there (`dropped at (4319,4345) n=3 a=534 gs=3385`) and sent again the same
                    // tick to the building it guards (`at (1312,3696) n=2 of 35 save=1776 loss=186`), 60 times in a minute
                    // (gate tape v1a35 in memory, 23:00, #3801): where the chase loses, the post is judged where it was sent
                    // - and met where it shoots only while that fight wins too: a post sent to guard a building the raider
                    // comes to next was judged where the raider shot now, among its own (`dropped at (3234,1269) n=1 a=159
                    // gs=236`), and sent again the same look to the building (`at (2928,1984) n=1 of 12 ... gs=112`), ten
                    // times in a minute (the gate tape in memory, 7:00, #1386)
                    // - and a post with allied fighters stays where they were called to: they walk there and nowhere else
                    let led = self.led_to((rid, guarded));
                    let mut chase = seen && pace > rd.speed && led.is_empty();
                    let mut meet = led.is_empty();
                    let (at, members, t_fight, t_raider, a, react, t_meet, save, gs, t_back) = loop {
                    let at = match guarded.filter(|_| !meet || (shot_at.is_none() && !chase)) {
                        Some(o) => match self.world.own.get(&o) {
                            Some(q) => q.pos,
                            None => {
                                notes.push(format!(
                                    "[ANV-POST] f={f} #{rid} ended n={} guarded #{o} gone",
                                    group.len()
                                ));
                                continue 'post;
                            }
                        },
                        None => e_pos,
                    };
                    let members: Vec<(i32, f32, f32)> = group
                        .iter()
                        .filter_map(|u| self.world.own.get(u))
                        .filter_map(|o| self.def(o.def).map(|d| (o.def, d.speed, o.pos.d2(&at))))
                        .collect();
                    let slowest = members.iter().map(|m| m.1).fold(f32::MAX, f32::min);
                    // judged as it was sent: with the stand that fights beside the members (posted with the Sentries at
                    // (2693,1520) `loss=39`, then dropped the next tick on the members alone `a=472 gs=1514`, rs218 decide
                    // f=14640-14790: the members turned back and forth while Leveler #27037 killed the Sentries)
                    let picked: Vec<(i32, f32)> = members
                        .iter()
                        .map(|m| (m.0, 1.0))
                        .chain(self.stand_at(at, rd).iter().chain(&led).map(|s| (s.0, s.1)))
                        .collect();
                    let t_u = members
                        .iter()
                        .map(|m| m.2 / m.1.max(f32::EPSILON))
                        .fold(0.0, f32::max);
                    let t_fight = rd.health
                        / self
                            .force_of(&picked, &[(rd.id, 1.0)])
                            .dps
                            .max(f32::EPSILON);
                    // held while the raider can reach the post within the horizon the save was valued over (the disc it
                    // may have crossed unseen counted as covered). Timed on the members' own walk, the window closed as they
                    // arrived (#8903 at the Solar given up at `off=600 reach=595`); timed on the walk back from the body,
                    // posts the posting rule sent again the same tick were given up (#17289 `t_raider=24 t_back=14`, rs191
                    // f=14520-14760)
                    let u = if seen || disc {
                        e.uncertainty(&self.defs, f, unknown)
                    } else {
                        0.0
                    };
                    // (the ground it may have crossed widens its reach: taken off, it walked farther the longer it was
                    // unseen, the sign slip `raid_by` had, sim ts_v1a35 f=27485)
                    let t_raider =
                        self.walk_own(rd, e_pos, at, rd.range_ground + u);
                    // the fight is when both are there: the later of our members' arrival and the raider's, then the fight.
                    // Counted to our arrival alone, a raider 46 s off read as met by one Pawn while its group came with it
                    // (gate07 f=30007: `kept ... n=1 gs=35-40 t_fight=9 t_raider=39-46`)
                    let (react, t_meet, save) = match self.army.post_when.borrow().get(&(rid, guarded)) {
                        Some(&(react_at, end_at, save)) => (
                            (react_at - f) as f32 / FPS,
                            (t_u.max(t_raider) + t_fight).min((end_at - f) as f32 / FPS),
                            save,
                        ),
                        None => (0.0, t_u.max(t_raider) + t_fight, f32::INFINITY),
                    };
                    let (g0, r) = (guard_post(at, t_meet, react.max(0.0)), raider_at(rid, at, t_meet, react.max(0.0)));
                    let gs = Force { dps: g0.dps + r.dps, hp: g0.hp + r.hp }.strength();
                    // weighed on what it fights there (`facing`), as the posting rule sends it
                    let a = facing(self.force_of(&picked, &local(at, t_meet, react.max(0.0))), self.force_of(&picked, &[(rd.id, 1.0)]), g0.hp, r.hp).strength();
                    // the members' walk back to the body, over the ground the slowest of each move type walks
                    let t_back = self.walk_group(members.iter().filter_map(|m| self.def(m.0)), at, c_body, 0.0, slowest);
                    if meet && (chase || shot_at.is_some()) && guarded.is_some() && a <= gs {
                        chase = false;
                        meet = false;
                        continue;
                    }
                    break (at, members, t_fight, t_raider, a, react, t_meet, save, gs, t_back);
                    };
                    // a guard post is let go once the body could walk back before the raider is even there, with room for the
                    // posting rule to send it again in time: the body's step away and the raider's step in over the tick
                    // before the next look, then that rule's two (4 ticks). Kept to the horizon, 8 posts held 37 fighters at
                    // the commander for Thuds 42 s out (vs95 f=25207, `t_back=19`)
                    // (the next look is the army's next round, `REDECIDE_FRAMES` on)
                    let (tick, round) = ((2 * super::SLOW) as f32 / FPS, REDECIDE_FRAMES as f32 / FPS);
                    if guarded.is_some() && shot_at.is_none() && t_back + round + 3.0 * tick < t_raider {
                        notes.push(format!(
                            "[ANV-POST] f={f} #{rid} let go at ({:.0},{:.0}) n={} t_raider={t_raider:.0} t_back={t_back:.0}: the body comes back in time",
                            at.x, at.z, group.len()
                        ));
                        continue;
                    }
                    if a <= gs || t_raider > self.h {
                        notes.push(format!(
                            "[ANV-POST] f={f} #{rid} dropped at ({:.0},{:.0}) n={} a={a:.0} gs={gs:.0} t_raider={t_raider:.0} t_back={t_back:.0}",
                            at.x, at.z, group.len()
                        ));
                        continue;
                    }
                    // and kept only while it still pays, by the test it was sent on: what it saves against what the fight
                    // there costs (the square law's loss on the members and the stand beside them) and what the members are
                    // worth in the body meanwhile. Kept on `a > gs` alone, a post held 30 of our units at (4944,4466) on an
                    // even fight (`a=6797 gs=6440`, 68% of them forecast lost) while the body met BARb's 37-55 with 10
                    // (vs106 f=21607; posts held 27-92 units at 18:00-20:00, the body 10-12)
                    let stand_m: f32 = self.stand_at(at, rd).iter().chain(&led).map(|s| s.2).sum();
                    let (m_post, per_s) = members.iter().filter_map(|m| self.def(m.0)).fold(
                        (stand_m, 0.0f32),
                        |(mm, ps), d| {
                            (
                                mm + d.value(self.defs.e_per_m),
                                ps + self.in_body(d),
                            )
                        },
                    );
                    let loss = m_post * (1.0 - (1.0 - (gs / a).powi(2)).max(0.0).sqrt());
                    let held = per_s * t_meet;
                    if save <= loss + held {
                        notes.push(format!(
                            "[ANV-POST] f={f} #{rid} dropped at ({:.0},{:.0}) n={} save={save:.0} loss={loss:.0} held={held:.0} a={a:.0} gs={gs:.0}: not worth it",
                            at.x, at.z, group.len()
                        ));
                        continue;
                    }
                    // and with only the members that still pay there: nearest first, each one more while it cuts the loss
                    // there by more than it is worth in the body over the fight, as the posting rule picks them. Posts that
                    // joined and members that stayed once the raid shrank were all kept: 43 units (`a=10674`) stood at
                    // (968,3469) against one raider (`gs=15`) while Pyros burnt 10 Construction Turrets 600 off (vs106
                    // f=33007-33300, 18:20-18:35); the rest go back to the body
                    let end_at = self.army.post_when.borrow().get(&(rid, guarded)).map(|w| w.1);
                    let rd_mix = [(rd.id, 1.0)];
                    let mut stand = self.stand_at(at, rd);
                    stand.extend(&led);
                    let stand_p: Vec<(i32, f32)> = stand.iter().map(|s| (s.0, s.1)).collect();
                    let at_mix = local(at, t_meet, react.max(0.0));
                    let (mut f_mix, mut f_rd) = (self.force_of(&stand_p, &at_mix), self.force_of(&stand_p, &rd_mix));
                    let (mut m_k, mut loss_k) = (stand_m, f32::INFINITY);
                    let mut order: Vec<(i32, i32, f32)> = group
                        .iter()
                        .filter_map(|u| self.world.own.get(u))
                        .filter_map(|o| self.def(o.def).map(|d| (o.id, o.def, self.walk_own(d, o.pos, at, 0.0))))
                        .collect();
                    order.sort_by(|x, y| x.2.total_cmp(&y.2).then(x.0.cmp(&y.0)));
                    let mut keep: Vec<i32> = Vec::new();
                    for (u, def, t_ui) in order {
                        let Some(d) = self.def(def) else { continue };
                        let one = [(def, 1.0)];
                        let (um_mix, um_rd) = (self.force_of(&one, &at_mix), self.force_of(&one, &rd_mix));
                        let w_mix = Force { dps: f_mix.dps + um_mix.dps, hp: f_mix.hp + um_mix.hp };
                        let w_rd = Force { dps: f_rd.dps + um_rd.dps, hp: f_rd.hp + um_rd.hp };
                        let t_f = rd.health / w_rd.dps.max(f32::EPSILON);
                        let mut t_m = t_ui.max(t_raider) + t_f;
                        if let Some(end) = end_at {
                            t_m = t_m.min((end - f) as f32 / FPS);
                        }
                        let (g0, r) = (guard_post(at, t_m, react.max(0.0)), raider_at(rid, at, t_m, react.max(0.0)));
                        let gs_k = Force { dps: g0.dps + r.dps, hp: g0.hp + r.hp }.strength();
                        let a_k = facing(w_mix, w_rd, g0.hp, r.hp).strength();
                        let um = d.value(self.defs.e_per_m);
                        let l = if a_k > gs_k {
                            (m_k + um) * (1.0 - (1.0 - (gs_k / a_k).powi(2)).max(0.0).sqrt())
                        } else {
                            f32::INFINITY
                        };
                        let per_u = self.in_body(d);
                        if loss_k.is_finite() && loss_k - l <= per_u * t_m {
                            break;
                        }
                        (f_mix, f_rd, m_k, loss_k) = (w_mix, w_rd, m_k + um, l);
                        keep.push(u);
                    }
                    let freed = group.len() - keep.len();
                    let group = keep;
                    notes.push(format!(
                        "[ANV-POST] f={f} #{rid} kept at ({:.0},{:.0}) n={} a={a:.0} gs={gs:.0} t_fight={t_fight:.0} t_raider={t_raider:.0} t_back={t_back:.0} on={} freed={freed} seen={} pace={pace:.0}/{:.0} age={:.0}",
                        at.x, at.z, group.len(), if shot_at.is_some() { "hit" } else if chase { "chase" } else if guarded.is_some() { "guard" } else { "hunt" },
                        if e.los { "los" } else if e.radar { "radar" } else { "no" }, rd.speed, (f - e.seen) as f32 / FPS
                    ));
                    for &u in &group {
                        posts.insert(u, at);
                        post_rid.insert(u, (rid, guarded));
                    }
                    covered.insert(rid);
                    for id in fought_at(at, t_meet, 0.0) {
                        if covered.insert(id) {
                            joins.insert(id, (at, (rid, guarded)));
                        }
                    }
                    kept_any = true;
                }
                if kept_any {
                    alive.retain(|u| !posts.contains_key(u));
                    continue;
                }
            }
            self.time_part("army.carried", &mut tp);
            let fe_all = self.enemy_force();
            let meet = self.meet_secs();
            let standing_m: f32 = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| {
                    self.def(o.def)
                        .filter(|d| !d.mobile)
                        .map(|d| d.value(self.defs.e_per_m))
                })
                .sum();
            // their dps destroys hit points, and a building's metal goes with its hit points: the metal lost is the damage
            // times our buildings' metal per hit point. Read as one metal per hit point, 19 s of their army out razed the
            // whole base and held a 7x army home (rs216 18:00: `home_lost=6025` = all standing, `t=47 meet=30`, against
            // `taken=5282 keep=0.98` for their commander)
            let standing_hp: f32 = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| self.def(o.def).filter(|d| !d.mobile).map(|d| d.health))
                .sum();
            let m_per_hp = standing_m / standing_hp.max(f32::EPSILON);
            let base_loss = |t: f32| -> f32 {
                (fe_all.dps * (2.0 * t - meet).max(0.0) * m_per_hp).min(standing_m)
            };
            // their army's metal: the estimate, or the fighters seen if more - what a fight that wins destroys of it is metal
            // they lose, the same metal our losses are counted in
            let their_army_m: f32 = {
                let ctx = self.enemy_ctx();
                let est: f32 = ctx
                    .scaled
                    .iter()
                    .filter_map(|&(u, w)| self.def(u).map(|d| w * d.value(self.defs.e_per_m)))
                    .sum();
                let seen: f32 = ctx
                    .seen
                    .iter()
                    .filter_map(|&(u, w)| self.def(u).map(|d| w * d.value(self.defs.e_per_m)))
                    .sum();
                est.max(seen)
            };
            let mut best: Option<(f32, Vec3)> = None;
            // the chosen intercept's inputs, for the log
            let mut why = String::new();
            // the runner-up intercept's value: a target that flips at a near tie shows here
            let mut second = 0.0f32;
            // their commander is a target too: where its death ends the game (deathmode com, the default) it takes everything
            // they own with it, as a player ahead goes for it rather than the next extractor (rs142: army 1773 against 525 and
            // income 18.3 against 9.1 at 18:00, `attack kept (496,1888)` and `(1240,1816)` - extractors - all game, and the
            // game ran out at 20:00 unwon). Unseen, it stands at their start, where a player knows it is.
            let ends = self.setup.modoption("deathmode").is_none_or(|m| m == "com");
            // a fighter of theirs on our side, in sight or on radar: what it reaches of our buildings by the time we are
            // there is what it takes if left, and itself is what we take. Going there does not leave the base, so the whole
            // enemy army need not be beaten - only what guards it (rs041: one Grunt killed two extractors, the Bot Lab, a
            // Solar and four Ticks from 3:30 to 4:36, in sight all along, while the army held at the front extractor)
            // A raider out of sight is still somewhere in the disc it may have crossed since: it counts for the part of that
            // disc that reaches the building in time (rs045: counted only while seen, the army flipped raid/intercept every
            // 1-10 s between targets 3500 apart as one raider went in and out of sight)
            // the chosen intercept: the raider, the building, our travel, the raider's time to kill it, the value it saves
            let mut icpt: Option<(i32, Vec3, f32, f32, Option<i32>)> = None;
            let standing: f32 = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| {
                    self.def(o.def)
                        .filter(|d| !d.mobile)
                        .map(|d| d.value(self.defs.e_per_m))
                })
                .sum();
            // what guards a building of ours by the time we get there, and what of ours stands at it against a raider's
            // kind, are the same for every raider: worked out once a pass, not once per raider and building (rs259 50:00:
            // the army took 85 of 107 s a minute with 155 of theirs seen, each guard a walk over all of them)
            let mut gs_at: BTreeMap<(i32, i32), f32> = BTreeMap::new();
            // and so are the places a raider can go for (our buildings, builders and commander) with our travel to each, and a
            // raider kind's dps against each kind of ours: the walk over our units and the weapons was made again for every
            // raider (rs266 31:00: `army.raiders=35853/1190` ms a game minute)
            let all_ours = standing + army_m;
            // what goes with our Commander beside itself: all of it where it is our side's last, nothing where an ally's
            // still stands (`com_last`)
            let with_com = if self.com_last() { all_ours } else { 0.0 };
            let mut rd_best: Vec<(f32, f32, Rd)> = Vec::new();
            if !same {
                // (our walk to each asked at its first raider that could make it a meeting, not before one is there: every
                // place of ours was walked to on each pass, 155,718 walks of v1a80 replayed to 31:11)
                struct Place<'a> {
                    o: &'a crate::world::Own,
                    od: &'a Def,
                    ours_com: bool,
                    hp: f32,
                    /// the length of the body's longest walk to it, and what losing it costs
                    len: std::cell::OnceCell<f32>,
                    worth: std::cell::OnceCell<f32>,
                }
                let places: Vec<Place> = self
                    .world
                    .own
                    .values()
                    .filter_map(|o| {
                        let ours_com = ends && o.def == self.our_com;
                        self.def(o.def)
                            .filter(|od| !od.mobile || (od.builder && !od.is_armed()) || ours_com)
                            .map(|od| {
                                let hp = if o.hp > 0.0 { o.hp } else { od.health };
                                Place { o, od, ours_com, hp, len: Default::default(), worth: Default::default() }
                            })
                    })
                    .collect();
                // the body's seconds until a place is within `reach` of it (the group's walk at a speed of 1 is its length)
                let ours_to = |p: &Place, reach: f32| -> f32 {
                    let straight = p.o.pos.d2(&c);
                    if straight <= reach {
                        return 0.0;
                    }
                    let len = *p.len.get_or_init(|| self.walk_group(body_defs.iter().copied(), p.o.pos, c, 0.0, 1.0));
                    crate::brain::est::walk::secs_over(len, straight, reach, speed)
                };
                let mut dps_of: crate::det::HashMap<(i32, i32), f32> = Default::default();
                for e in self
                    .world
                    .enemies
                    .values()
                    .filter(|e| !covered.contains(&e.id))
                {
                    let Some(d) = self
                        .def(e.def)
                        .filter(|d| d.is_armed() && d.mobile && !d.flies)
                    else {
                        continue;
                    };
                    let u = if e.los || e.radar {
                        0.0
                    } else {
                        e.uncertainty(&self.defs, f, unknown)
                    };
                    if e.pos.d2(&self.home) >= e.pos.d2(&self.enemy_home) {
                        continue;
                    }
                    // we meet a raider where it is going, not where it is: a unit faster than ours outruns a chase (rs044: 20
                    // Pawns followed one raider around the base for 26 s, here=0 throughout). Each building of ours it can
                    // reach is a meeting place, worth its value if we are there before the raider has killed it: the raider
                    // needs its run in reach plus the building's hp over its dps; we need our travel
                    // our builders too: a constructor at work stands like a building and can't answer (rs123: Grunts killed five
                    // Construction Bots at the middle extractors 5:13-8:27 while the army stood on defend at our corner, 2035 metal
                    // lost for 153 killed)
                    // - and our commander, when its death ends the game: armed, it fights back, but alone at the base it took on a
                    // raid that grew from one Grunt to three and a Pounder and died at 8:08 at (2530,1377), after killing seven,
                    // while the army intercepted at our corner 1000 off for a Construction Bot (rs144 f=14340-14453). Its loss
                    // is everything we have, as their commander is everything they have (the attack above)
                    let mut top: Option<(f32, f32, Rd)> = None;
                    // each place's save at best first (what it holds, our army keeping all of itself), then its guard in
                    // that order: once the best a place could be worth can't pass the raider's runner-up, nor can any
                    // after it, and their guards are not worked out. In the places' own order the runner-up rose late
                    // and `rd.guard` ran 26,515 times a game minute (v1a01 replayed, 22:00: 31 a pass, 841 passes)
                    // - and so are the walks: a place's save on the raider's straight line there is never under its save on
                    // the walk, so the places are walked to from the greatest of those down (`by_walk`), and the raider's way
                    // is asked of none that can't pass the runner-up. Each raider was walked to every place of ours, three
                    // times over (v1a80 replayed to 31:11: 120,099 walks, 22,762 in one minute)
                    // the raider itself is ours too only if it can't run: slower than us, or it must stand to kill
                    let catch = if d.speed < speed { d.value(self.defs.e_per_m) } else { 0.0 };
                    let dps_at: Vec<(f32, f32)> = places
                        .iter()
                        .map(|p| {
                            let dps = *dps_of.entry((d.id, p.od.id)).or_insert_with(|| self.defs.dps(d, p.od));
                            // (a finished Solar closes under the fire: `Def::kill_secs`; met in time where it was given up before)
                            (dps, if p.o.done { p.od.kill_secs(p.hp, dps) } else { p.hp / dps })
                        })
                        .collect();
                    let worth_of = |p: &Place| *p.worth.get_or_init(|| self.building_worth(p.od, &p.o.pos));
                    // what each place walked to came to: our travel, the raider's time to kill it, the share of the disc, the loss
                    let read: std::cell::RefCell<crate::det::HashMap<usize, (f32, f32, f32, f32, f32)>> = Default::default();
                    let most = |pi: usize| -> f32 {
                        let p = &places[pi];
                        let (dps, falls) = dps_at[pi];
                        if dps <= 0.0 {
                            return f32::INFINITY;
                        }
                        // the commander's loss is at most the game (below)
                        let lost = if p.ours_com { with_com + p.od.value(self.defs.e_per_m) } else { worth_of(p) };
                        let soonest = self.line_own(d, e.pos, p.o.pos, d.range_ground) + falls;
                        -(lost + catch) / soonest.max(1.0 / FPS)
                    };
                    // INFINITY for a place that is no meeting, which the walk over them never hands out
                    let save = |pi: usize| -> f32 {
                        let &Place { o, od, ours_com, hp, .. } = &places[pi];
                        let (dps, falls) = dps_at[pi];
                        if dps <= 0.0 {
                            return f32::INFINITY;
                        }
                        let t = ours_to(&places[pi], 0.0);
                        // a raider met at the building (not hunted where it is: unseen, or faster than us) is met there the tick
                        // waiting longer would leave the body too late - its walk into reach from the nearest place it may be,
                        // against ours, a decision tick for each side's step between looks. Sent at once, every raider 40 s out
                        // held its own post and the army stood at our base 12:00-21:00 at a ratio of 1.6-2.8 while their Thuds
                        // took our extractors from 32 to 6 (vs95 f=20677 `#108 kept at (1584,3536) n=25 t_raider=46 t_back=30`;
                        // `[ANV-CHECK] t=14m ... attack=0 raid=0 defend=39`). The commander fights for itself meanwhile: its
                        // time is the raiders' walk and their time on its hp (below)
                        // (the next look is the army's next round, `REDECIDE_FRAMES` on)
                        let wait_s = (REDECIDE_FRAMES + 2 * super::SLOW) as f32 / FPS;
                        let hunted = d.speed < speed && (e.los || e.radar);
                        // (on the line first: a raider that far off waits whatever its way is)
                        if !hunted && !ours_com && t + wait_s < self.line_own(d, o.pos, e.pos, d.range_ground + u) {
                            return f32::INFINITY;
                        }
                        let straight = e.pos.d2(&o.pos);
                        let len = if straight <= d.range_ground { straight } else { self.walk_len(d, e.pos, o.pos) };
                        let way = |reach: f32| crate::brain::est::walk::secs_over(len, straight, reach, d.speed);
                        let t_kill = way(d.range_ground) + falls;
                        if t >= t_kill || !hunted && !ours_com && t + wait_s < way(d.range_ground + u) {
                            return f32::INFINITY;
                        }
                        // the share of where it may be from which it reaches the building by the time we arrive
                        let reach = d.range_ground + d.speed * t;
                        let w = if u > reach { (reach / u).powi(2) } else { 1.0 };
                        // and the share of it that comes to the building at all: it is in reach of it now, or its course
                        // brings it there on its walk, until our next look, give or take how far foes stray from a course
                        // (`Courses`). What the building's save counts by; the raider's own metal counts by `w`, as one we
                        // can run down is caught wherever it goes. Every raider was counted as sure to come, and at 26 of
                        // the 367 posts sent in v1a196 to v1a198 to 14:00 one did (`come=` in the line)
                        let come = {
                            let v = if e.stood() { (0.0, 0.0) } else { (e.vel.x * FPS, e.vel.z * FPS) };
                            let till = way(d.range_ground) + REDECIDE_FRAMES as f32 / FPS;
                            let stray = self.world.courses.stray(d.speed, till);
                            comes(e.pos, v, u, d.range_ground, o.pos, 0.0)
                                .max(comes(e.pos, v, u + stray, d.range_ground, o.pos, till))
                        };
                        if come <= 0.0 && catch <= 0.0 {
                            return f32::INFINITY;
                        }
                        // the army is held there until the raider could have killed it (t_kill, past our arrival): that is the
                        // time the save takes, not our travel alone - over the travel a building the army already stands at was
                        // worth any attack's metal per second (rs051: ratio 1.43 and 14 units, intercept at our own extractors
                        // from 7:50 to 9:10 with ours=2555 against enemy=2202, attack=0, then BARb came in)
                        // the commander fights for itself: against what can meet it when the raider gets there it is lost
                        // only if that beats it (the square law); else what it loses winning is the hp it spends. Counted as lost
                        // whatever met it, a lone Grunt 930 from the commander at home drew our one Pawn there while the same
                        // Grunt killed the Bot Lab 790 off (rs174 f=6090-7050 replayed: `intercept (2365,1375)`, the commander's
                        // place; it beat Grunts alone at 2:43)
                        let lost = if ours_com {
                            let _t = super::econ::TimeOnDrop::new(self, "rd.com");
                            let walk = way(d.range_ground);
                            let them = guard(o.pos, walk);
                            // the commander's post, likewise, the tick waiting longer would leave the body too late: the raiders'
                            // walk and their time on its hp (vs95 f=25207: 8 posts at (1154,4066) for Thuds `t_raider=42`,
                            // `t_back=19`, the commander's time to die 117-124 s)
                            if t + wait_s < walk + hp / them.dps.max(dps) {
                                return f32::INFINITY;
                            }
                            let mine = self.force_of(&[(od.id, 1.0)], &[(d.id, 1.0)]).strength();
                            let ts = them.strength();
                            // and what meeting this one raider saves is its own part of the game: they beat the commander
                            // without it too, and the post against it alone saves nothing the body doesn't come for, so it
                            // counts its share of their strength (the square law's strength squared adds over units). Each
                            // raider counted the whole game, and the posts held more than the body on 73 looks (v1a19, 28
                            // posted to 1 in the body at 17:55; seven posts at (2400,2864), `save` 16-22k each, f=23077)
                            let one = force_us(&[(d.id, 1.0)]);
                            let ts_wo = ((them.dps - one.dps).max(0.0) * (them.hp - one.hp).max(0.0)).sqrt();
                            let game = with_com + od.value(self.defs.e_per_m);
                            if mine > ts {
                                od.value(self.defs.e_per_m)
                                    * (1.0 - (1.0 - (ts / mine).powi(2)).sqrt())
                            } else if mine > ts_wo {
                                game
                            } else {
                                game * (1.0 - (ts_wo / ts.max(f32::EPSILON)).powi(2)).max(0.0)
                            }
                        } else {
                            worth_of(&places[pi])
                        };
                        // what the save is worth at best, our army keeping all of itself: a pair that can't pass the
                        // raider's runner-up even so changes nothing below, and its guard is not worked out
                        read.borrow_mut().insert(pi, (t, t_kill, w, come, lost));
                        -(lost * come + catch * w) / t_kill.max(1.0 / FPS)
                    };
                    by_walk(places.len(), most, save, |ub, pi| {
                        if !ub.is_finite() || top.is_some_and(|(_, v2, _)| -ub <= v2) {
                            return false;
                        }
                        let &Place { o, od, ours_com, .. } = &places[pi];
                        let Some((t, t_kill, w, come, lost)) = read.borrow().get(&pi).copied() else { return true };
                        let dps = dps_at[pi].0;
                        // against those that come to it (`guard_post`), once the raider there sees ours coming: with their whole
                        // army read as arriving at every extractor of ours no save paid (v1a01 12:00-19:00, 16
                        // extractors killed by single Grunts and Blitzes in our sight, never targeted)
                        let gs = *gs_at.entry((o.id, d.id)).or_insert_with(|| {
                            let _t = super::econ::TimeOnDrop::new(self, "rd.guard");
                            guard_post(o.pos, t, ours_to(&places[pi], d.los)).strength()
                        });
                        let keep = 1.0 - (gs / ours.strength().max(f32::EPSILON)).powi(2);
                        if keep <= 0.0 {
                            return true;
                        }
                        // a building our towers and commander hold against what can meet them there needs no army, and its
                        // save is no reason to cover the raider: picked as its best meeting place, the post went out `n=0`
                        // on the stand alone and the raider counted as covered while it killed the buildings past it (rs219:
                        // 128 of 177 posts `n=0`; Grunt #1938 got 60 of them, `stand=armbeamer`, and killed a Twilight and
                        // 3 extractors, never answered)
                        if !ours_com {
                            let held = *stand_s.entry((o.id, d.id)).or_insert_with(|| {
                                let _t = super::econ::TimeOnDrop::new(self, "rd.stand");
                                let stand: Vec<(i32, f32)> =
                                    self.stand_at(o.pos, d).iter().map(|s| (s.0, s.1)).collect();
                                if stand.is_empty() {
                                    0.0
                                } else {
                                    self.force_of(&stand, &mix).strength()
                                }
                            });
                            if held > 0.0 && held > gs {
                                return true;
                            }
                        }
                        // less what the body loses winning there, by the square law as an attack counts it (`loss`
                        // above): priced at the save alone, 30 of ours with 11 Pincers and a Stumpy went to an extractor
                        // where what could meet them was 12,268 against 9,305, and intercepts lost 34,059 for 5,507
                        // killed while attacks counted their dead (sim yg0 f=41347-42247, the loss at 26:03). What of
                        // the guard dies too is not credited: it bounds the walk over places (`ub`) from above
                        let loss = army_m * (1.0 - keep.sqrt());
                        let v = ((lost * come + catch * w) * keep - loss) / t_kill.max(1.0 / FPS);
                        // a save worth nothing is no target: a raider long out of sight, its disc grown past every building,
                        // held the army in intercept and so kept it from ever looking at their side (rs056: corfav#6110 unseen,
                        // v=0.0, 162 of 283 target changes; n_att=0 all game - no building of theirs was ever seen)
                        if v <= 0.0 {
                            return true;
                        }
                        // the raider's best place (its first at the highest value) and the value of its next: what the passes
                        // below compare, as the walk over every pair did
                        let pair = (
                            e.id, d.id, o.id, od.id, ours_com, t, t_kill, dps, w, come, keep, v, catch,
                            lost,
                        );
                        match top {
                            Some((v1, v2, p)) if v <= v1 => top = Some((v1, v2.max(v), p)),
                            Some((v1, v2, _)) => top = Some((v, v1.max(v2), pair)),
                            None => top = Some((v, 0.0, pair)),
                        }
                        true
                    });
                    if let Some(t) = top {
                        rd_best.push(t);
                    }
                }
            }
            // A raider skipped, joined to a post already there or let go as the body comes back in time leaves the body as it
            // was: the next raider is weighed here, on the same attack and the same raiders, as the pass run again would
            // weigh it - its attack and raiders read back from the memo, its runner-up from 0. Run again, every skip weighed
            // the setup, the posts carried and the attack anew for the body unchanged: 1,648 skips in minute 20 of the gate
            // tape v1a42 replayed (59 decisions, 28 a decision, 1,368 of them `loss=inf n=1 of 1`, the one unit not posted
            // against every raider), `army.setup` 1,856 and `army.attack` 1,798 calls in that minute. A post taken changes
            // the body, so the pass is run again for the rest ('pass)
            let mut same = same;
            let mut again = false;
            'pick: loop {
                if again {
                    best = None;
                    why.clear();
                    second = 0.0;
                    icpt = None;
                    same = true;
                    self.budget.army_ever.set(self.budget.army_ever.get() + 1);
                }
                again = true;
                if let (true, Some(m)) = (same, &memo) {
                    rd_best = m.1.clone();
                }
                let mut pick: Option<Rd> = None;
                for &(v1, v2, p) in rd_best.iter().filter(|r| !covered.contains(&r.2 .0)) {
                    // the same running best and runner-up as over every pair: a raider's best may take the lead, its next only
                    // follows
                    if best.is_none_or(|b| v1 > b.0) {
                        second = second.max(best.map_or(0.0, |b| b.0));
                        let o_pos = self.world.own.get(&p.2).map_or(self.home, |o| o.pos);
                        best = Some((v1, o_pos));
                        // what the save holds is worked out once, for the raider and building that end up best: the walk
                        // over everything of ours around the building ran again at every better pair (rs266 57:00 replayed:
                        // `army.raiders=11293/1799` ms a game minute with 326 of ours and 293 of theirs)
                        pick = Some(p);
                    } else {
                        second = second.max(v1);
                    }
                    second = second.max(v2);
                }
                if !same {
                    memo = Some((body.clone(), std::mem::take(&mut rd_best)));
                }
                let pick = pick.and_then(
                    |(eid, did, oid, odid, ours_com, t, t_kill, dps, w, come, keep, v, catch, lost)| {
                        Some((
                            self.world.enemies.get(&eid)?,
                            self.def(did)?,
                            self.world.own.get(&oid)?,
                            self.def(odid)?,
                            ours_com,
                            t,
                            t_kill,
                            dps,
                            w,
                            come,
                            keep,
                            v,
                            catch,
                            lost,
                        ))
                    },
                );
                if let Some((e, d, o, od, ours_com, t, t_kill, dps, w, come, keep, v, catch, lost)) = pick {
                    // what a detachment saves is what the raider kills while unanswered, not the first building alone:
                    // one dropped keeps killing at its dps against our buildings' metal per hp, over the horizon, up
                    // to all we have standing (rs063: 39 of 66 losses before the wipe to raiders already skipped, the
                    // commander to a Leveler skipped at 15:21; #28824 skipped at 9:17 then killed 4 extractors, a
                    // Construction Bot and a Solar)
                    // - but only a detachment that can catch it ends that: one it outruns guards the building alone,
                    // and the raider kills the next (rs065: every save at the cap, 5057-5842, all we had standing; 27
                    // Pawns posted against Grunt #26197 at a building while it killed the commander at 13:00). So a
                    // raider slower than us is hunted where it is, for all it would kill; a faster one is met at the
                    // building, for that building
                    // - and only one we see is hunted where it is: an unseen one is not where we last saw it, a unit sent
                    // there stands at an empty spot (rs089: `[ANV-POST] #7296 at (3110,2411)` 82 times over 2 minutes after
                    // that Grunt had gone home); it is met at the building it may come to
                    // - and what it kills there is its part of what all their raiders there kill: the buildings in reach of
                    // several are gone once all of them have killed them, at their rates together, and this one's part is its
                    // rate over that time. Counted alone, each raider at our base held the whole base: four posts at
                    // (2400,2864) each read `save=16528-17454` while the body was down to 1-2 (v1a19 f=23077), 73 looks
                    // with more posted than in the body (28 to 1 at 17:55)
                    let bw_hp = self.building_worth(od, &o.pos) / od.health.max(f32::EPSILON);
                    let reach_t = d.range_ground + d.speed * t;
                    let rates: f32 = self
                        .world
                        .enemies
                        .values()
                        .filter_map(|x| self.def(x.def).map(|xd| (x, xd)))
                        .filter(|(_, xd)| xd.is_armed() && xd.mobile && !xd.flies)
                        .filter(|(x, xd)| x.pos.d2(&o.pos) <= xd.range_ground + xd.speed * t || x.id == e.id)
                        .map(|(_, xd)| self.defs.dps(xd, od) * bw_hp)
                        .sum::<f32>()
                        .max(dps * bw_hp);
                    let kills = |of: f32| -> f32 {
                        let rate = dps * bw_hp;
                        (rate * self.h.min(of / rates.max(f32::EPSILON))).max(self.building_worth(od, &o.pos))
                    };
                    let (left, post_at) = if d.speed < speed && (e.los || e.radar) {
                        (kills(standing), e.pos)
                    } else {
                        // it outruns us, but to kill it stands: met at the building, the detachment there holds what
                        // stands around it - each building the raider could go on to within its reach plus our travel,
                        // up to what it kills over the horizon (rs071: Pyros burnt the base 13:20-14:30, 4806 metal
                        // against 43, while the save was the one building, `[ANV-SKIP] f=24000 ... save=226 loss=376`)
                        let around: f32 = self
                            .world
                            .own
                            .values()
                            .filter(|q| q.done && q.pos.d2(&o.pos) <= reach_t)
                            .filter_map(|q| {
                                self.def(q.def)
                                    .filter(|qd| !qd.mobile && self.defs.dps(d, qd) > 0.0)
                                    .map(|qd| self.building_worth(qd, &q.pos))
                            })
                            .sum();
                        (kills(around), o.pos)
                    };
                    // the commander is met where it stands, and what the detachment saves is the game
                    let (left, post_at) = if ours_com {
                        (lost, o.pos)
                    } else {
                        (left, post_at)
                    };
                    // the time the save is lost in: the first building in t_kill, then the rest of what the save counts
                    // at the raider's rate. A unit there later than the first building's fall still keeps it off the rest:
                    // with the first building's time alone, one Pawn could arrive in time, lost alone, and both Gators
                    // were skipped while all four Pawns (675 against a guard of 571) were 8 s away and the Bot Lab died
                    // (rs188 f=7860-8227, `[ANV-SKIP] ... n=1 of 4 save=1021 loss=inf t_kill=7`)
                    let t_save = if ours_com {
                        t_kill
                    } else {
                        let rate = dps * self.building_worth(od, &o.pos) / od.health.max(f32::EPSILON);
                        t_kill + (left - self.building_worth(od, &o.pos)).max(0.0) / rate.max(f32::EPSILON)
                    };
                    // and the save itself: the buildings after the first at what raiders have razed of what they were told
                    // this game (`Razes::post_save`), the Commander whole
                    let left = if ours_com { left } else { self.army.razes.post_save(f, self.building_worth(od, &o.pos), left) };
                    // what the post stands by: our unit it meets the raider at, or none for a hunt
                    let guarded = (post_at.d2(&e.pos) > 0.0 || ours_com).then_some(o.id);
                    icpt = Some((e.id, post_at, t_save, left * come + catch * w, guarded));
                    // with the fight it forecasts, closed by `tools/fight_close.py` when the body goes (`[ANV-STANCE] ... intercept`):
                    // of theirs the raider, caught at our pace (`catch`, its share where it may be `w`) and the square law's
                    // share kept; of ours what that law spends winning (`loss` above)
                    let f_killed = catch * w * keep;
                    let f_lost = army_m * (1.0 - keep.sqrt());
                    why = format!("[raider={}#{} seen={} v={v:.1} save={} t={t:.0} t_kill={t_kill:.0} w={w:.2} come={come:.2} keep={keep:.2} f_killed={f_killed:.0} f_lost={f_lost:.0} kept_m={:.0}", d.name, e.id, e.los || e.radar, od.name, (left * come * keep).max(0.0));
                }
                // the army itself is losing where it stands: back to the base
                // what hits the army unseen is there too: a player whose units die to shells from out of sight knows a force
                // that outreaches them stands in reach. Its dps is what we took since the last decision; it is of the kind of
                // theirs that outreaches our sight the most (else their longest reach), as many as that dps takes (rs058: unseen
                // Wolverines took the army from 60 Pawns to 27 in 7 s at 10:24 with here=330 and no retreat)
                self.time_part("army.raiders", &mut tp);
                let spread = pos.iter().map(|p| p.d2(&c)).fold(0.0, f32::max);
                let span = (2 * super::SLOW) as f32 / FPS;
                let sight = alive
                    .iter()
                    .filter_map(|u| self.world.own.get(u))
                    .filter_map(|o| self.def(o.def))
                    .map(|d| d.los)
                    .fold(f32::MAX, f32::min);
                let shooter = self
                    .their_options()
                    .into_iter()
                    .filter_map(|i| self.def(i))
                    .filter(|d| d.mobile && d.is_armed() && !d.builder && !d.flies)
                    .max_by(|a, b| {
                        (a.range_ground > sight, a.range_ground)
                            .partial_cmp(&(b.range_ground > sight, b.range_ground))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                // over that shooter's reload and the one look we cannot tell apart: it is still there until a reload has gone
                // by with no shell. Summed over one look alone, artillery that fires slower than we look read as there on the
                // look its shell landed and gone on the next (the gate's game in memory, f=38407-39427: `hit=1048`, `hit=-0`,
                // retreat and defend by turns, 12 reversals in a minute)
                let window = span
                    + shooter.map_or(0.0, |d| {
                        d.weapons
                            .iter()
                            .max_by(|a, b| a.range.total_cmp(&b.range))
                            .map_or(0.0, |w| w.reload)
                    });
                let w_frames = (window * FPS).ceil() as i32;
                // (and the hits are kept no longer than the longest window asked of them: `World::on_hit`)
                self.world.unseen_keep.set(self.world.unseen_keep.get().max(w_frames));
                let taken: f32 = self
                    .world
                    .unseen_hits
                    .iter()
                    .rev()
                    .take_while(|h| f - h.1 <= w_frames)
                    .filter(|h| h.0.d2(&c) <= spread)
                    .map(|h| h.3)
                    .sum::<f32>()
                    / window;
                let hidden = shooter.map_or(Force::default(), |d| {
                    let one = force_us(&[(d.id, 1.0)]);
                    force_us(&[(d.id, taken / one.dps.max(f32::EPSILON))])
                });
                let g_here = guard(c, 0.0);
                let here = Force {
                    dps: g_here.dps + hidden.dps,
                    hp: g_here.hp + hidden.hp,
                }
                .strength();
                // a retreat goes where it is safer: home, while what stands at home is less than what stands here. Where
                // the fight is at home too, going home escapes nothing and the army stands there as at any defence (the
                // gate's game in memory, 23:00: `retreat (1232,2534)` and `defend (1232,2534)` by turns, 15 reversals in a
                // minute, the same place under both names while their army stood in our base)
                // a defend with nothing at stake: no fight at hand and no front of ours worth holding (`bare`). Only such
                // a defend lets a held intercept stand over it (below); a defend of a front under threat calls it home.
                // Held over any defend, the body stayed at `intercept (672,5312)` 3,000 from home while 14 Thugs stood in
                // our base, the front there read `w=15134 ... k=133132`, and the commander died at home (sim seed_od11_3
                // f=26137-27210: 10 Construction Bots, 9 LLTs, 5 Rectors lost, `held: nothing of theirs seen ...`)
                let mut bare = false;
                // our allies who can fire on them before their fire has killed us here fight beside us: the line is held by
                // four armies of 2-6 fighters each, and one weighed alone goes home from every fight the four would win
                let beside = if here > ours.strength() {
                    let mut all = us.clone();
                    all.extend(self.allies_by(c, ours.hp / (g_here.dps + hidden.dps).max(f32::EPSILON)));
                    self.force_of(&all, &self.enemy_mix()).strength()
                } else {
                    ours.strength()
                };
                let (target, mode) = if here > beside && guard(self.home, 0.0).strength() < here {
                    // no farther than it must: the nearest place on the way home where we are the stronger (`falls_back`)
                    (falls_back(c, self.home, our_range, |p| guard(p, 0.0).strength() < beside), "retreat")
                } else if here > beside {
                    (self.home, "defend")
                } else if let Some((_, p)) = best {
                    (p, "intercept")
                } else {
                    // the front is what we hold and what our constructors are going to take: a player brings the army to the
                    // spot being claimed, not back to the extractors already standing (rs123: one extractor at our corner, the
                    // army defending it at (2965,69) while each constructor walked 74-97 s alone to the middle spots and died there)
                    // each claim with the extractor going up there: what the front is held for. Valued at the buildings
                    // standing nearest it alone, a claim read nothing: v1a05 f=19837, the one front with their Maces coming
                    // (3456,3648) read `w=0/g=0.98`, every other `g=0.00`, and the army of 5214 stood at our start while 3.2
                    // Maces and Grunts took the spots being claimed (66 extractors lost 11:00-20:00)
                    let claimed: Vec<(Vec3, Option<i32>)> = self
                        .world
                        .own
                        .values()
                        .filter_map(|o| match o.job {
                            crate::world::Job::Build { def, pos }
                                if self.def(def).is_some_and(|d| d.is_mex()) =>
                            {
                                Some((pos, Some(def)))
                            }
                            _ => None,
                        })
                        .chain(self.leave_claim.iter().filter_map(|(b, &p)| {
                            self.world
                                .own
                                .get(b)
                                .filter(|o| {
                                    matches!(
                                        o.job,
                                        crate::world::Job::None | crate::world::Job::Fight(_)
                                    )
                                })
                                // the extractor its builder makes: the first of its options that is one
                                .map(|o| (p, self.def(o.def).and_then(|d| d.options.iter().copied().find(|&x| self.def(x).is_some_and(|x| x.is_mex())))))
                        }))
                        .collect();
                    let claims: Vec<Vec3> = claimed.iter().map(|c| c.0).collect();
                    // and the base itself: the lab and what stands around it are a front as the extractors are (rs238 7:04:
                    // `defend kept (2976,32)` at the corner extractor, the one front we beat (370), while their army (2053)
                    // came through the middle to the base; Pawns died one by one at the lab door 6:35-7:57, the lab at 8:18)
                    let cand: Vec<Vec3> = self
                        .world
                        .own
                        .values()
                        .filter(|o| self.def(o.def).is_some_and(|d| d.is_mex()))
                        .map(|o| o.pos)
                        .chain(claims)
                        .chain(std::iter::once(self.home))
                        .collect();
                    self.time_part("army.mode", &mut tp);
                    // each candidate with what can meet us there, for the log: a front that flips shows which input moved
                    // (all that can meet us at each front is worked out once, for the line and for the front's cost below)
                    // (the army's walk from home to each, read once for all that asks it below: three walks each before)
                    let walks: Vec<f32> =
                        cand.iter().map(|p| self.walk_group(body_defs.iter().copied(), self.home, *p, 0.0, speed)).collect();
                    let meets: Vec<Force> = cand.iter().zip(&walks).map(|(p, &t)| guard(*p, t)).collect();
                    why = format!(
                        "[front ours={:.0} {}]",
                        ours.strength(),
                        cand.iter()
                            .zip(meets.iter().zip(&walks))
                            .map(|(p, (all, &t))| {
                                let army = guard_kind(*p, t, None, true);
                                let seen = guard_kind(*p, t, Some(self.enemy_home), true);
                                // all = army + towers and commander; army = seen army + the unseen share that reaches p
                                format!(
                                    "{:.0},{:.0}:{:.0}(army={:.0} seen={:.0})",
                                    p.x,
                                    p.z,
                                    all.strength(),
                                    army.strength(),
                                    seen.strength()
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                    self.time_part("mode.log", &mut tp);
                    let fronts = cand.clone();
                    // one span for every front: the army's walk from home to the farthest of them. Each timed by its own
                    // walk, home read what reaches it in 0 s - nothing - and the base was never worth the army's presence
                    // (decide rs238 7:00: `2530,1374:w=1774/g=0.00` while their army of 2053 walked toward it)
                    let span = walks.iter().copied().fold(0.0, f32::max);
                    let mut held_log: Vec<String> = Vec::new();
                    // the commander is not a front's worth: it walks, and its own retreat and rescue keep it (rs240 3:30: its
                    // stakes, 5569-9039, put on the middle front it stood nearest while building a Sentry 900 out, held the
                    // army there while the lab died)
                    let labs = self
                        .world
                        .own
                        .values()
                        .filter(|o| o.done && self.def(o.def).is_some_and(|d| d.factory))
                        .count() as f32;
                    // each enemy's front (`nearest` below: the front of our building nearest it) is the same at every front
                    // weighed: found once an enemy place, not once a front. Searched over our buildings for each enemy at
                    // each front, one weighing took 23 ms (v1a04 replayed, 34:00: `army.mode=23/3`, 322 units of ours)
                    let statics: Vec<Vec3> = self
                        .world
                        .own
                        .values()
                        .filter(|o| self.def(o.def).is_some_and(|d| !d.mobile))
                        .map(|o| o.pos)
                        .collect();
                    let hit_front: std::cell::RefCell<crate::det::HashMap<(u32, u32), Option<Vec3>>> = Default::default();
                    // each building of ours goes to its nearest front once, with its worth, and the armed ones are listed
                    // once with their strength against their mix: asked again by every front (is another front nearer this
                    // building?) the weighing ran fronts x buildings x fronts and took 35 ms of one frame (v1a04 replayed,
                    // 34:00: `army.mode=35/3`, 322 units of ours). Summed in the same order as before, so no value changes
                    let mix = self.enemy_mix();
                    let mut front_worth: Vec<(f32, (f32, &str))> = vec![(0.0, (0.0, "-")); fronts.len()];
                    let mut armed: Vec<(Vec3, f32, f32, f32)> = Vec::new();
                    // the health and the worth of all we have standing: what a hit point of ours is worth
                    let mut built = (0.0f32, 0.0f32);
                    for o in self.world.own.values().filter(|o| o.done) {
                        let Some(od) = self.def(o.def).filter(|od| !od.mobile) else {
                            continue;
                        };
                        if od.is_armed() && od.range_ground > 0.0 {
                            armed.push((o.pos, od.range_ground, self.dps_vs(od, &mix), od.health));
                        }
                        let near = fronts.iter().map(|q| q.d2(&o.pos)).fold(f32::INFINITY, f32::min);
                        let yield_m = if od.factory {
                            // a lab yields the army: our income, as it is shared by the labs we have, turned into units
                            // over the same horizon as an extractor's metal. At its cost alone the only lab read w=516
                            // against the middle extractor's 8000+, and the army stood 600 out while one Incisor killed
                            // it (rs240 3:30-3:40); no lab finished again and the game was lost at 8:57
                            self.m_inc / labs.max(1.0)
                        } else {
                            0.0
                        };
                        let v = self.building_worth(od, &o.pos) + yield_m * self.h;
                        built = (built.0 + od.health, built.1 + v);
                        for (i, q) in fronts.iter().enumerate() {
                            if q.d2(&o.pos) <= near {
                                let fw = &mut front_worth[i];
                                if v > fw.1.0 {
                                    fw.1 = (v, od.name.as_str());
                                }
                                fw.0 += v;
                            }
                        }
                    }
                    // the pace their army walks on at: its slowest armed unit in sight
                    let pace = self
                        .world
                        .enemies
                        .values()
                        .filter(|e| e.los || e.radar)
                        .filter_map(|e| self.def(e.def))
                        .filter(|d| d.mobile && d.is_armed() && !d.flies)
                        .map(|d| d.speed)
                        .fold(f32::MAX, f32::min);
                    // not where a tower of theirs fires on us as we stand there
                    let clear = |p: Vec3| {
                        !alive
                            .iter()
                            .filter_map(|u| self.world.own.get(u))
                            .filter_map(|m| self.def(m.def))
                            .any(|md| self.tower_covers(p, md))
                    };
                    let line = &self.army.line;
                    // the stretch a foe comes to, if it is not through it already: worked out once a foe
                    let to_line: std::cell::RefCell<crate::det::HashMap<(u32, u32), Option<usize>>> = Default::default();
                    let comes_to = |q: Vec3| -> Option<usize> {
                        *to_line.borrow_mut().entry((q.x.to_bits(), q.z.to_bits())).or_insert_with(|| {
                            (0..line.len())
                                .min_by(|&a, &b| line[a].at.d2(&q).total_cmp(&line[b].at.d2(&q)))
                                .filter(|&k| !crate::brain::line::past(&line[k], q))
                        })
                    };
                    // the allies' fronts, as ours are ours: their extractors and homes, each with the worth of what stands
                    // nearest it. A foe through the line whose nearest building is an ally's is met there (`breached`). It was
                    // booked to our own building nearest it: an ally's burning base was no place to go, and made our quiet
                    // extractor read as the one attacked (v1a192 22:03-26:30: T1's base fell with T3's army 1,800 away)
                    let ally_b: Vec<(Vec3, f32, bool)> = self
                        .world
                        .ally_bld
                        .values()
                        .filter_map(|&(d, p)| self.def(d).filter(|d| !d.mobile).map(|d| (p, self.building_worth(d, &p), d.is_mex())))
                        .collect();
                    let ally_fronts: Vec<Vec3> =
                        ally_b.iter().filter(|b| b.2).map(|b| b.0).chain(self.world.ally_home.values().copied()).collect();
                    let ally_at: Vec<(Vec3, usize)> =
                        ally_b.iter().filter_map(|b| nearest_of(&ally_fronts, b.0).map(|k| (b.0, k))).collect();
                    let in_ally: std::cell::RefCell<crate::det::HashMap<(u32, u32), Option<usize>>> = Default::default();
                    // where a foe that breaks in walks on to, and what stands there: our fronts, then our allies'. An ally's
                    // razed front counted only the buildings nearest it, ours all that the foe went on to: T3 was told
                    // 1,050-2,400 for a field being razed, against 14,757-34,389 for a stretch nothing came to, and
                    // chose the empty one in 29 of 82 looks (v1a194) and 19 of 91 (v1a195)
                    let own_fronts: Vec<(Vec3, f32)> = fronts.iter().zip(&front_worth).map(|(p, w)| (*p, w.0)).collect();
                    let all_fronts = both_fronts(&own_fronts, &ally_fronts, ally_b.iter().map(|b| b.1).zip(ally_at.iter().map(|a| a.1)));
                    let breaks_at = |q: Vec3| -> Option<usize> {
                        if comes_to(q).is_some() {
                            return None;
                        }
                        *in_ally.borrow_mut().entry((q.x.to_bits(), q.z.to_bits())).or_insert_with(|| breached(q, &statics, &ally_at))
                    };
                    // the allies' fronts foes are at now, each once
                    let broke: std::collections::BTreeSet<usize> = groups
                        .iter()
                        .filter(|e| self.def(e.def).is_some_and(|d| d.is_armed() && d.mobile && !d.flies && !d.commander))
                        .filter_map(|e| breaks_at(e.pos))
                        .collect();
                    // the line's stretches, then those allies' fronts: (place, worth, stretch or front, the body's walk there)
                    let stands: Vec<(Vec3, f32, Result<usize, usize>, f32)> = line
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (s.at, s.worth, Ok(i)))
                        .chain(broke.iter().map(|&k| (ally_fronts[k], all_fronts[fronts.len() + k].1, Err(k))))
                        .filter(|s| clear(s.0))
                        .map(|(q, w, which)| (q, w, which, self.walk_group(body_defs.iter().copied(), c, q, 0.0, speed)))
                        .collect();
                    // how long a foe razes before the body answers it, the same for every place (`answer_time`)
                    let delay = answer_time(walks.iter().copied().chain(stands.iter().map(|s| s.3)));
                    let mut front = cand
                        .into_iter()
                        // the front our army can stand at: not inside an enemy tower's reach, where it is shot and can't answer
                        // the whole tower line (rs068: defend (4320,1840) n=49 under a Twin Guard)
                        .filter(|&p| clear(p))
                        // and where we beat what can meet us by the time we are there: a front we lose is not held, it is given
                        // (rs078: `defend (5520,3904) n=41 ours=6859 enemy=11230` 4000 out by BARb's base, 2826 lost for 220
                        // 11:47-13:08; after a retreat the next decision sent it back, `defend (5152,4144) n=16 ours=2231`)
                        // - timed from home, the base the front is held for: timed from where the army stands, each step it took
                        // changed which fronts passed and it turned back (rs187 3:20-3:32: `defend` (1096,1272), (1984,640),
                        // (2530,1374), (1096,1272), (1984,1280) ... 17 changes in 33 s while one Gator burnt two Solars, an
                        // Energy Converter and an extractor)
                        // where the army's being there is worth the most: what stands nearest that front (each building of
                        // ours to its nearest front, at its cost and an extractor's yield over the horizon) times how much more
                        // of it is held with the army than with the towers there alone, against what can meet us there by the
                        // time we are there - timed from home, the base the front is held for (rs187: timed from where the army
                        // stood, 17 changes in 33 s). Nearest-their-base among the fronts we beat sent the army to the one
                        // front with nothing coming while their army walked into the base (rs238 7:04, above); a front we
                        // lose still holds the share the square law gives, with the towers and the commander there (rs078:
                        // the far front we lose is worth little, so it is not taken)
                        .map(|p| {
                            let fi = fronts.iter().position(|q| q.d2(&p) <= 0.0);
                            let (mut worth, mut top) = fi.map_or((0.0f32, (0.0f32, "-")), |i| front_worth[i]);
                            // the extractors going up at this front, once each spot
                            let mut at_p: Vec<Vec3> = Vec::new();
                            for &(q, def) in &claimed {
                                if q.d2(&p) > f32::EPSILON || at_p.iter().any(|r| r.d2(&q) <= f32::EPSILON) {
                                    continue;
                                }
                                if let Some(od) = def.and_then(|x| self.def(x)) {
                                    at_p.push(q);
                                    let v = self.building_worth(od, &q);
                                    if v > top.0 {
                                        top = (v, od.name.as_str());
                                    }
                                    worth += v;
                                }
                            }
                            // what comes here: the enemies nearer this front than any other, and the unseen part of their
                            // army only at the front nearest their base, where it comes from. Each front read every enemy that
                            // could reach it in the span, so one army counted in full at every front: the base, which all of
                            // it reaches, read lost (g=0.06-0.08) and an empty corner winnable (g=0.39-0.50), and the army
                            // stood at (2976,32) while Pounders and Brutes from the south edge killed the base solars (rs239
                            // 13:08-13:33)
                            // - an enemy is at the front of what it shoots: our building nearest it, and that building's
                            // front. Counted at the front nearest where it stood, Pounder #22525 at (2091,1738) shelling the
                            // base counted at the middle, and the base read g=0.00-0.16 while the south-edge camp killed its
                            // solars, a converter and Sentries (rs241 14:00-18:00, the army 1400 west at (1104,640))
                            let front_of = |q: Vec3| -> Vec3 {
                                fronts
                                    .iter()
                                    .copied()
                                    .min_by(|a, b| a.d2(&q).total_cmp(&b.d2(&q)))
                                    .unwrap_or(self.home)
                            };
                            let nearest_front = |q: Vec3| !fronts.iter().any(|r| r.d2(&q) < p.d2(&q));
                            let nearest = |q: Vec3| {
                                if breaks_at(q).is_some() {
                                    return false;
                                }
                                let key = (q.x.to_bits(), q.z.to_bits());
                                let known = hit_front.borrow().get(&key).copied();
                                let hit = known.unwrap_or_else(|| {
                                    let h = statics
                                        .iter()
                                        .copied()
                                        .min_by(|a, b| a.d2(&q).total_cmp(&b.d2(&q)))
                                        .map(front_of);
                                    hit_front.borrow_mut().insert(key, h);
                                    h
                                });
                                match hit {
                                    Some(f) => f.d2(&p) <= 0.0,
                                    None => nearest_front(q),
                                }
                            };
                            let threat = guard_in(
                                p,
                                span,
                                0.0,
                                None,
                                false,
                                &nearest,
                                nearest_front(self.enemy_home),
                                0.0,
                            );
                            let mut st = Force::default();
                            for &(q, range, dps, hp) in armed.iter().filter(|a| a.0.d2(&p) <= a.1) {
                                let _ = (q, range);
                                st = Force {
                                    dps: st.dps + dps,
                                    hp: st.hp + hp,
                                };
                            }
                            let with = Force {
                                dps: st.dps + ours.dps,
                                hp: st.hp + ours.hp,
                            };
                            let gain = if threat.strength() <= 0.0 {
                                0.0
                            } else {
                                share(with.strength(), threat.strength())
                                    - share(st.strength(), threat.strength())
                            };
                            // and what the hold costs the army: the square law's losses, as the raid weighs them (`keep`
                            // above). Held on what it saves alone, an Advanced Metal Extractor of 1591 at (4272,1904) read
                            // g=0.99 against a force of 6062 strength to our 5291, and 34 units (2697 metal) died there in a
                            // minute (v1a14 11:07-12:07)
                            // what the stand costs is fought against all that can meet us there, not only those whose nearest
                            // front it is: the saving is this front's own, the fight is with whoever reaches it, and it is
                            // what the retreat reads once we stand there (`here`). Priced against its own share alone, a
                            // front read `c=569` with 6,373 able to meet our 1,851 there: the army walked out, read
                            // `here=3440`, came back and went again, 11 times in a minute (the gate's game in memory,
                            // f=36097-37447, `defend (2816,2944)` / `retreat`)
                            let met = fi.map_or(0.0, |i| meets[i].strength()).max(threat.strength());
                            let keep = if met <= 0.0 {
                                1.0
                            } else {
                                (1.0 - (met / with.strength().max(f32::EPSILON)).powi(2)).max(0.0)
                            };
                            let cost = army_m * (1.0 - keep.sqrt());
                            // what is at stake here is what the force coming here kills if it is not met: the buildings
                            // at this front, and those of the other fronts it walks on to before it is answered (each by the
                            // share of that time left after the walk), up to what its fire destroys at what a hit point of
                            // ours is worth before the body answers it (`delay`): one raider kills
                            // an extractor in that time, an army the base. Over the whole horizon one Grunt read as killing
                            // 969,039 (`k=`), every front with anything coming was worth the whole base, and the corner with
                            // its raider outbid the base with their army (g=1.00 against g=0.50). At the buildings nearest the front alone, their army of
                            // 12,300 in the base read `w=1986` at (2464,2800), level with a corner extractor and its one
                            // raider (`2176,496:w=1338/g=1.00`), and the body walked between them: nine places in 40 looks,
                            // the labs' fronts `w=24119` and `w=28149` at `g=0.00` (v1a45 f=42007-43177)
                            // (the walks on are asked last, below, and only where they can change which front is taken)
                            let killable = threat.dps * delay * built.1 / built.0.max(f32::EPSILON);
                            let line = |a: Vec3, b: Vec3, v: f32| (1.0 - a.d2(&b) / v.max(f32::EPSILON) / self.h.max(1.0 / FPS)).max(0.0);
                            let on = walks_on(p, fi, &all_fronts, pace, delay);
                            // and held only from when the body is there: the share of the horizon left after its walk from
                            // where it stands. A front as good as the one it stands at is not worth the walk, so the body
                            // stays until another is worth more by that much, and each step toward one chosen makes it
                            // worth more (what comes to a front is still timed from home, rs187)
                            let stay_most = line(c, p, speed);
                            held_log.push(format!(
                                "{:.0},{:.0}:w={worth:.0}({}={:.0})/g={gain:.2}/c={cost:.0}/m={met:.0}/k={killable:.0}",
                                p.x, p.z, top.1, top.0
                            ));
                            // a front where what meets us outweighs us is one the retreat leaves as soon as we stand there
                            // (`here > ours`): picked on its stake, the body walked to (5088,432) and (1952,816), read
                            // `here=3859` against `ours=442` and walked home, 16 times in a minute (the gate's game in memory,
                            // f=47017-47917, `defend` / `retreat`); that front is answered by the whole army or not at all
                            // - the most it can be worth, on the line no walk is under: 0 where we lose, or save nothing
                            let onward_most: f32 = on.iter().map(|x| x.0).sum();
                            let stake_most = worth.max((worth + onward_most).min(killable));
                            let most = if met >= with.strength() { 0.0 } else { stake_most * gain * stay_most - cost };
                            (p, most, (worth, killable, gain, cost), on, threat.strength(), st.dps, st.hp, met)
                        })
                        .collect::<Vec<_>>();
                    // The fronts from the most they can be worth down, each then walked, until none left can beat the best:
                    // the same front as walking them all. The walks on from one front to the others, the largest worth first,
                    // end once they reach what the force coming can kill (`killable`): more changes nothing. Every front was
                    // walked to every other, those we lose too (v1a80 replayed to 31:11: 78,356 walks, 23,160 in one minute)
                    // the team's line (`line.rs`): each stretch is worth all that lies behind it, whichever of the four teams
                    // owns it, and is held by what stands there and the allies who can come as soon as we. What we add is
                    // our part of what we and those who can come win together over what stands there (`line::part`), so a
                    // stretch held already draws nobody, and one that none can hold alone is held where the four can. v1a141: 63 of 151 foes through the one gap of
                    // Pinewood met nobody, the four armies each at its own extractors
                    // where a foe may be going
                    let places: Vec<Vec3> = fronts.iter().copied().chain(line.iter().map(|s| s.at)).chain(broke.iter().map(|&k| ally_fronts[k])).collect();
                    *weighed_at.borrow_mut() = places.clone();
                    // our allies' fighters that go where their body goes, those at posts and on hunts left out (`comes_free`)
                    let mates: Vec<(Vec3, i32, u32)> = if line.is_empty() || self.world.ally_home.is_empty() {
                        Vec::new()
                    } else {
                        let free = super::team::free_of_allies(g).0;
                        super::clumps(&free.iter().filter(|m| super::team::comes_free(m.3)).map(|m| (m.2, m.1)).collect::<Vec<_>>())
                    };
                    // and where each of our allies' fighters is sent: a stretch the nearest goes to is not walked to by all four
                    let aims = if mates.is_empty() { Vec::new() } else { super::team::aims_of_allies(g) };
                    for &(p, stands_for, which, t) in &stands {
                        let here = |q: Vec3| match which {
                            Ok(i) => comes_to(q) == Some(i),
                            Err(k) => breaks_at(q) == Some(k),
                        };
                        let threat = guard_in(p, span.max(t), 0.0, None, false, &here, here(self.enemy_home), 0.0);
                        // the allies there now, whatever they are bound to (in `st`), and the free ones who can be there as soon as we
                        // Those sent there who are there as soon as we count as standing there, and we add what they lack: only
                        // those free to come share the worth with us. The nearest is told of nobody sooner, so it goes
                        let bound = self.come_by(&super::clumps(&bound_there(&aims, p, our_range)), p, t);
                        let told = bound.iter().flat_map(|&(k, n)| std::iter::repeat_n(k, n as usize));
                        let free = beyond(&self.come_by(&mates, p, t), told);
                        let add = |a: Force, b: Force| Force { dps: a.dps + b.dps, hp: a.hp + b.hp };
                        let standing = add(self.force_of(&self.allies_by(p, 0.0), &mix), self.force_of(&bound, &mix));
                        let coming = self.force_of(&free, &mix);
                        let allies = Force { dps: standing.dps + coming.dps, hp: standing.hp + coming.hp };
                        let mut st = armed
                            .iter()
                            .filter(|a| a.0.d2(&p) <= a.1)
                            .fold(standing, |f, a| Force { dps: f.dps + a.2, hp: f.hp + a.3 });
                        for &(q, d) in &self.ally_towers {
                            if let Some(d) = self.def(d).filter(|d| q.d2(&p) <= d.range_ground) {
                                st = Force { dps: st.dps + self.dps_vs(d, &mix), hp: st.hp + d.health };
                            }
                        }
                        let with = Force { dps: st.dps + coming.dps + ours.dps, hp: st.hp + coming.hp + ours.hp };
                        let gain = crate::brain::line::part(st.strength(), with.strength(), ours.strength(), coming.strength(), threat.strength(), &share);
                        // what we fight there is what comes there (`line::meets`), not all that could get there (`threat`,
                        // what the stand is worth being ready for): counted so, the line was refused 511 times of 748
                        // though we were the stronger there (v1a144, v1a145)
                        let comes = crate::brain::line::meets(p, &places, &foes, span.max(t));
                        let met = force_us(&foe_kinds.iter().zip(&comes).filter(|x| *x.1).map(|x| *x.0).collect::<Vec<_>>()).strength();
                        // those in an ally's base are met there whatever else is near them, as at a front of ours
                        let met = if which.is_err() { met.max(threat.strength()) } else { met };
                        let keep = if met <= 0.0 { 1.0 } else { (1.0 - (met / with.strength().max(f32::EPSILON)).powi(2)).max(0.0) };
                        let cost = army_m * (1.0 - keep.sqrt());
                        // no more than what comes can shoot down before it is answered (as `killable` above)
                        let killable = threat.dps * delay * built.1 / built.0.max(f32::EPSILON);
                        let worth = stands_for.min(killable);
                        // a stretch counts all that lies behind it already; a foe in an ally's base goes on from there
                        let on = which.err().map_or(Vec::new(), |k| walks_on(p, Some(fronts.len() + k), &all_fronts, pace, delay));
                        let stake_most = worth.max((worth + on.iter().map(|x| x.0).sum::<f32>()).min(killable));
                        held_log.push(format!("{:.0},{:.0}:w={worth:.0}(line={:.0})/g={gain:.2}/c={cost:.0}/m={met:.0}/k={killable:.0}/t={:.0}/a={:.0}{}", p.x, p.z, stands_for, threat.strength(), allies.strength(), if which.is_err() { "/ally" } else { "" }));
                        let most = if met >= with.strength() { 0.0 } else { stake_most * gain - cost };
                        front.push((p, most, (worth, killable, gain, cost), on, threat.strength(), st.dps, st.hp, met));
                    }
                    let mut weigh = |k: usize| {
                        let (p, _, (worth, killable, gain, cost), on, threat, dps, hp, _) = &front[k];
                        let mut onward = 0.0f32;
                        for &(_, i) in on {
                            if worth + onward >= *killable {
                                break;
                            }
                            onward += all_fronts[i].1
                                * (1.0 - self.walk_group(body_defs.iter().copied(), *p, all_fronts[i].0, 0.0, pace) / delay.max(f32::EPSILON)).max(0.0);
                        }
                        let stake = worth.max((worth + onward).min(*killable));
                        let stay = (1.0 - self.walk_group(body_defs.iter().copied(), c, *p, 0.0, speed) / self.h.max(1.0 / FPS)).max(0.0);
                        if !held_log[k].contains("/s=") {
                            held_log[k].push_str(&format!("/o={onward:.0}/s={stay:.2}"));
                        }
                        (stake * gain * stay - cost, (*p, stake, *threat, *dps, *hp))
                    };
                    let best = best_first(&front.iter().map(|x| x.1).collect::<Vec<_>>(), |k| (weigh(k).0, k));
                    // a body on its way to a front ends that walk while the front still pays and is not lost, unless more comes
                    // elsewhere than could come there
                    let to = self.army.front_to.get();
                    let met: Vec<(Vec3, f32, f32)> = front.iter().map(|x| (x.0, x.7, x.4)).collect();
                    let most: Vec<f32> = front.iter().map(|x| x.1).collect();
                    let walk = best.map(|b| kept_front(to, c, our_range, &met, b, |k| most[k] > 0.0 && weigh(k).0 > 0.0));
                    let kept = walk.map(|w| w.0);
                    let front = kept.map(|k| weigh(k).1);
                    // why the walk was ended or goes on: the turns of a body could not be told from its log (v1a208: 37 turns)
                    if let Some(said) = walk.map(|w| w.1).filter(|s| !s.is_empty()) {
                        held_log.push(format!("walk={said}@{:.0}", to.map_or(0.0, |q| q.d2(&c))));
                    }
                    self.army.front.set(front.map_or((0.0, 0.0, 0.0, 0.0), |x| (x.1, x.2, x.3, x.4)));
                    // told to the book that closes it against what falls
                    let holds: Vec<(i32, f32)> = super::econ::merge_kinds(&self.front_body().iter().map(|u| (u.1, 1.0)).collect::<Vec<_>>());
                    let goes = front_goes(self.army.front.get(), self.force_of(&holds, &self.enemy_mix()));
                    if self.raids.front_told(self.now, goes / self.h.max(1.0 / FPS)) {
                        super::team::raids_are(g.ally, g.team, self.raids.sums());
                    }
                    bare = front.is_none();
                    // no front worth a walk: the army stays at the place it was given last, or the nearest behind it where we
                    // are the stronger. Sent home before, since the first version of 2026-12-01: on Forge 110 walked home at
                    // 40:22, 118 back out at 40:32, 12 home at 40:42 and 128 out at 40:52 (owner: "can you stop walking your
                    // entire army back to your base? this has been everpresent")
                    let front = front.map_or_else(
                        || falls_back(self.army.target.unwrap_or(c), self.home, our_range, |p| guard(p, 0.0).strength() < beside),
                        |x| x.0,
                    );
                    self.time_part("mode.fronts", &mut tp);
                    why = format!("{why} [held {}]", held_log.join(" "));
                    (front, "defend")
                };
                // an intercept needs only the members that win there in time: nearest first, each one more while it cuts the
                // loss there by more than it is worth in the main body over the hold - the share it moves against their army
                // over the horizon, per second (a rate from the body's last decision read 0 on defend, and posted every unit);
                // the rest decide again without this raider
                self.time_part("army.mode", &mut tp);
                // a body on its way out keeps its choice until something happens (`Army::held`)
                let n_all = alive.len() + posts.len();
                let gens = (self.world.enemy_gen, self.world.armed_gen);
                let lost = self.world.lost_m;
                // what the body expects to lose where it goes: its metal x (1 - sqrt(1 - (theirs/ours)^2)), all of it when
                // theirs is the stronger
                let expect = {
                    let (o, e) = (ours.strength(), self.enemy_force().strength());
                    let body_m: f32 = alive.iter().chain(posts.keys()).filter_map(|u| self.world.own.get(u)).filter_map(|o| self.def(o.def)).map(|d| d.value(self.defs.e_per_m)).sum();
                    body_m * (1.0 - (1.0 - (e / o.max(f32::EPSILON)).powi(2).min(1.0)).sqrt())
                };
                let held = self.army.held.get();
                let prey = self.army.held_raider.get();
                let known = self.world.enemies.get(&prey).map(|e| e.pos);
                // an intercept set out keeps on through news while its own raider, weighed again with that news, still
                // raider on each look, 50 of ours to (3008,5696) at f=45907 and back to (1136,1856) at f=46207, and the
                // army turned 704-1,377 units back before they got where they were sent in a game (sims hk_1..3, `dither`;
                // the 10 s hold on each unit's orders had hidden it by refusing the orders)
                let icpt_kept = held.is_some()
                    && rd_best.iter().any(|r| r.2 .0 == prey && r.2 .0 != 0 && r.0 > 0.0);
                let stands = held
                    .filter(|k| {
                            // nothing of theirs seen or gone since it set out; or, for an intercept called home to a bare defend,
                            // its raider still known: under a raid of 5,800 against our 830 something was seen or lost on
                            // every look, and the intercept went home and out again after each raider (corgator#1484,
                            // corak#1526), 12 reversals in minute 7 of the gate game in memory (f=12877-13777; HEAD's code
                            // flipped there too, under the bar). A player keeps after the raider until it dies or is lost
                        ((k.0, k.1) == gens || icpt_kept || (mode == "defend" && bare && known.is_some()))
                            && n_all >= k.2
                            // and no more of ours lost than the square law gave it at set-out: a count alone was kept up by
                            // the labs while the intercept at (896,688) lost 23,916 in 60 s, 3.1x the body, every look of it
                            // read `held` (v1a51 33:40-34:40). Ended on any loss, every fight's expected losses called it home
                            // and out again, 11 reversals in minute 11 of the gate game in memory (f=20017-20137)
                            && lost - k.4 <= k.5
                            && k.3.d2(&c) > our_range
                            // and an intercept set out is not called home on the next look with nothing new: the rest went
                            // intercept / defend at (2816,2928) look after look, 10 reversals in minute 15 of the gate game in
                            // memory (f=28567-28777, n=11), once their army was read nearer its truth. 
                            // (or on to another raider while its own still pays, `icpt_kept`)
                            // and never over a defend of a front of ours at stake (`bare` false): what is known and walks on
                            // our base is no news, so the hold stood while 35 Thugs known at set-out walked into the base and
                            // killed the commander, the body of 21 at (656,5312) 3,000 away, `held: nothing of theirs seen`
                            // (sim seed_od13_3 f=40050-40830; the same in seed_od11_3 f=26137-27210)
                            && (mode == "defend" && bare || mode == "intercept" && icpt_kept)
                    })
                    .map(|k| k.3);
                // an intercept that reached its meet point with its raider still known goes on after it, to where it is now:
                // let go there, the body went home to defend and out again after the same raider on the next look, 10
                // reversals in minute 15 of the gate game in memory (f=28477-28867, `let_go=there:intercept`, 9 Levelers in
                // our base). A player keeps after the raider until it dies or is lost
                let stands = stands.or_else(|| {
                    held.filter(|k| mode == "defend" && bare && k.3.d2(&c) <= our_range && n_all >= k.2 && lost - k.4 <= k.5).and(known)
                });
                // and neither stands once this look answered its raider otherwise (`still_held`)
                let answered = stands.is_some() && !still_held(prey, &covered);
                let stands = stands.filter(|_| !answered);
                let hold_on = stands.is_some();
                // why a hold set out was let go: the first of its conditions that failed
                if let (None, Some(k)) = (stands, held) {
                    let gone = if answered {
                        "answered"
                    } else if mode == "defend" && !bare {
                        "home"
                    } else if (k.0, k.1) != gens && !icpt_kept && !(mode == "defend" && bare && known.is_some()) {
                        "news"
                    } else if n_all < k.2 {
                        "fewer"
                    } else if lost - k.4 > k.5 {
                        "lost"
                    } else if k.3.d2(&c) <= our_range {
                        "there"
                    } else {
                        "turn"
                    };
                    why.push_str(&format!(" let_go={gone}"));
                }
                let (target, mode) = match stands {
                    Some(at) => {
                        // which of the hold's conditions kept it: read as `nothing seen` while it was the raider still known
                        // over a defend, 14 Thugs in our base went unexplained (sim seed_od11_3 f=26737)
                        why.push_str(if held.is_some_and(|k| (k.0, k.1) == gens) {
                            " held: nothing of theirs seen or gone and none of ours lost since it set out"
                        } else {
                            " held: its raider still known"
                        });
                        (at, "intercept")
                    }
                    None => (target, mode),
                };
                // a hold kept counts its losses from the set-out, against that look's forecast
                let (lost, expect) = held.filter(|_| hold_on).map_or((lost, expect), |k| (k.4, k.5));
                self.army.held.set((mode == "intercept").then_some((gens.0, gens.1, n_all, target, lost, expect)));
                if !hold_on {
                    self.army.held_raider.set(icpt.filter(|_| mode == "intercept").map_or(0, |i| i.0));
                }
                // the front the body is on its way to: those picked for a raider leave it, the rest walk on (`walk_after`)
                self.army.front_to.set(walk_after(self.army.front_to.get(), mode, (!bare).then_some(target)));
                if sub && mode != "intercept" {
                    fresh = true;
                    continue 'pass;
                }
                if let (Some((rid, at, t_kill, save, guarded)), "intercept") = (icpt, mode) {
                    // against the body where it stands: their unseen army that reaches both meets our units either way (rs094:
                    // 6814 skips on `loss=inf`, one Grunt at an extractor read as `gs=1417` - ten Grunts - every member that
                    // could get there in time picked, `n=1 of 1`, and Grunt #15756 took 9 buildings alone)
                    // - and as it stands when the fight is there: when the last unit picked arrives, until it has killed the
                    // raider - not over the raider's whole time to kill the building. Over that, every enemy remembered within a
                    // minute's walk stood at the building in full: one Pawn against one Grunt read `gs=1815` (their commander and
                    // three Grunts last seen 35 s before, 2200-2300 off), so the Grunt was skipped and killed our Bot Lab alone in
                    // 32 s with the Pawn 480 away (rs174 f=6090-7050, `[ANV-SKIP] ... loss=inf gs=1815 t_kill=59`)
                    let raider = self.world.enemies.get(&rid).and_then(|e| self.def(e.def));
                    // the raider at what posts against its kind have shown it takes: each forecast a win, 4,001 posts went
                    // out against 148 raiders and killed 4 of 31 Fiends, 0 of 6 Sumos, 0 of 3 Arbiters (49 of 55 Grunts), two
                    // thirds of the army at posts of 1-3 from 18:00 (v1a34). The post that goes is the one that wins against that
                    // the raider itself fights the post whenever it gets there: it is what the post is for. The guard counts an
                    // enemy within its reach and the walk it makes once it knows of the fight, so a raider still walking in, its
                    // sight far from ours, read as none of itself: v1a02 12:00-19:00, `gs=2-126`, 526 of 1,076 posts sent one unit
                    // (`f=26737 #27664 at (1392,2720) n=1 of 20 save=25763 held=195 gs=39` against an 820-hp Gator), 27
                    // extractors lost, Gator #3575 alive 4:27 to the end with 12 kills. The part of it the guard left out is added
                    // the guard and the raider at the post, each kept apart: what they deal is summed, and what we deal is
                    // weighed on each (`facing`)
                    let with_raider = |g: Force, t_arrive: f32, react: f32| -> (Force, Force) {
                        (g, raider_at(rid, at, t_arrive, react))
                    };
                    let sum = |(g, r): (Force, Force)| Force { dps: g.dps + r.dps, hp: g.hp + r.hp };
                    let mut gs = 0.0f32;
                    let mut near: Vec<(i32, f32, f32, f32)> = alive
                        .iter()
                        .filter_map(|u| self.world.own.get(u))
                        // (one the line alone brings too late is not walked)
                        .filter_map(|o| {
                            self.def(o.def).filter(|d| self.line_own(d, o.pos, at, 0.0) < t_kill).map(|d| {
                                (
                                    o.id,
                                    self.walk_own(d, o.pos, at, 0.0),
                                    d.value(self.defs.e_per_m),
                                    self.in_body(d),
                                )
                            })
                        })
                        .filter(|x| x.1 < t_kill)
                        .collect();
                    // those faster than the raider first, then by their walk: a slower one meets the raider only if it comes to
                    // where that one stands, a faster one meets it wherever it turns. Nearest first alone, the post on Grunt
                    // #19409 (speed 81) was a unit of speed 75 (54 before it) and trailed it for 2:18 without one meeting,
                    // with Blitzes (101) in the body (v1a32 replayed, `kept ... pace=75/81`, f=11737-15967)
                    let r_pace = raider.map_or(0.0, |rd| rd.speed);
                    let slow = |u: i32| {
                        self.world.own.get(&u).and_then(|o| self.def(o.def)).is_none_or(|d| d.speed <= r_pace)
                    };
                    near.sort_by(|a, b| slow(a.0).cmp(&slow(b.0)).then(a.1.total_cmp(&b.1)));
                    let stand: Vec<(i32, f32, f32)> =
                        raider.map_or(Vec::new(), |rd| self.stand_at(at, rd));
                    let stand_names: String = stand
                        .iter()
                        .filter_map(|s| self.def(s.0).map(|d| d.name.as_str()))
                        .collect::<Vec<_>>()
                        .join("+");
                    let mut picked: Vec<(i32, f32)> = stand.iter().map(|s| (s.0, s.1)).collect();
                    let stand_m: f32 = stand.iter().map(|s| s.2).sum();
                    let (mut m, mut loss) = (stand_m, f32::INFINITY);
                    // the window the last guard was counted over, and from when they react: the raiders it counted fight this post
                    let (mut win, mut win_react) = (0.0f32, 0.0f32);
                    // when the raider can be there: its walk into reach of the post from the nearest place it may be. The fight
                    // starts at the later of that and our arrival, and what meets us is counted to then (gate07 f=24667: three
                    // raiders 220 s from killing (1808,4240) each given one Pawn on `gs=28`, the guard counted to our arrival)
                    let t_raider = self.world.enemies.get(&rid).zip(raider).map_or(0.0, |(e, rd)| {
                        let u = if e.los || e.radar { 0.0 } else { e.uncertainty(&self.defs, f, unknown) };
                        // (from the nearest place it may be: the ground it may have crossed widens its reach)
                        self.walk_own(rd, e.pos, at, rd.range_ground + u)
                    });
                    // the post's force kept as a running sum while units join it (`force_of` is a sum over them, taken in the same
                    // order): summed again from the start for every unit added, with their mix built again each time, the post
                    // grew with the square of the army (rs266 57:00 replayed: `army.icpt=5681/1919` ms a game minute)
                    let mix = self.enemy_mix();
                    let rd_mix: Vec<(i32, f32)> = raider.map_or(Vec::new(), |rd| vec![(rd.id, 1.0)]);
                    // the post is weighed on what it fights at `at` over the longest it may stand there (`local`), the body
                    // on their whole mix
                    let at_mix = local(at, t_kill, 0.0);
                    let mut f_mix = self.force_of(&picked, &at_mix);
                    let mut f_rd = self.force_of(&picked, &rd_mix);
                    if !picked.is_empty() {
                        let t_fight = raider.map_or(0.0, |rd| rd.health / f_rd.dps.max(f32::EPSILON));
                        win = (t_raider + t_fight).min(t_kill);
                        let gr = with_raider(guard_post(at, win, 0.0), win, 0.0);
                        gs = sum(gr).strength();
                        let a = facing(f_mix, f_rd, gr.0.hp, gr.1.hp).strength();
                        if a > gs {
                            loss = m * (1.0 - (1.0 - (gs / a).powi(2)).sqrt());
                        }
                    }
                    // they know of the fight once their raider sees the first of ours coming (its sight from where it is), or
                    // now if something of ours already stands there
                    let react = if stand.is_empty() {
                        near.first()
                            .and_then(|x| self.world.own.get(&x.0))
                            .zip(self.world.enemies.get(&rid))
                            .zip(raider)
                            .and_then(|((o, e), rd)| {
                                self.def(o.def).map(|d| {
                                    self.walk_own(d, o.pos, e.pos, rd.los)
                                })
                            })
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    };
                    let mut held = 0.0f32;
                    // the body as it stands after those already posted: what its front loses with each is charged (`front_less`)
                    let mut rest: Vec<(i32, f32)> = alive
                        .iter()
                        .filter(|u| !posts.contains_key(u))
                        .filter_map(|u| self.world.own.get(u))
                        .map(|o| (o.def, 1.0))
                        .collect();
                    // the free fighters first; where they can't win, those on hunts worth less than what is saved here
                    // (`called_off`), looked at only then. The hunts choose first, so a defence had what they left: T2's
                    // buildings at (688,2960), a save of 8,078, were given up with 2 fighters weighed while a hunt told to
                    // gain 235 went on (v1a149 f=58657). Of the refused with nobody to win them, 10-46% had hunters near
                    // enough who outweighed what came and were after less (v1a144-149, straight distances)
                    let mut near: std::collections::VecDeque<(i32, f32, f32, f32, Option<f32>)> =
                        near.into_iter().map(|x| (x.0, x.1, x.2, x.3, None)).collect();
                    // and where they can't either, our allies' free fighters who are there in time, asked once a plan's
                    // time: each team weighed its posts alone, with 2-4 free fighters of the four teams' 12-16, and in v1a160
                    // 652 of 1,352 refusals to 20:00 were posts all four together would have won. Their going leaves our front
                    // as it is (a cost of 0), their share of the loss counts as ours does. One of ours goes with them: the post
                    // is kept and ended by it
                    let mut mates: BTreeMap<i32, i32> = BTreeMap::new();
                    let mut called: Vec<(i32, i32)> = Vec::new();
                    let mut stage = 0;
                    loop {
                        let Some((u, t_u, um, per_s, hunt_cost)) = near.pop_front() else {
                            stage += 1;
                            if stage > 2 || loss.is_finite() {
                                break;
                            }
                            if stage == 2 {
                                let lately = self.army.post_no.borrow().get(&rid).is_some_and(|&t| f - t < REDECIDE_FRAMES);
                                if lately || picked.len() == stand.len() || self.world.ally_home.is_empty() {
                                    break;
                                }
                                let (free, led) = super::team::free_of_allies(g);
                                if led.contains(&rid) {
                                    break;
                                }
                                let walk = |k: i32, from: Vec3| {
                                    let d = self.def(k).filter(|d| raider.is_some_and(|rd| self.defs.dps(d, rd) > 0.0))?;
                                    (self.line_own(d, from, at, 0.0) < t_kill).then(|| self.walk_own(d, from, at, 0.0))
                                };
                                for (u, k, secs) in called_to_post(&free, &self.army.called_to_posts(), t_kill, walk) {
                                    let Some(d) = self.def(k) else { continue };
                                    mates.insert(u, k);
                                    near.push_back((u, secs, d.value(self.defs.e_per_m), self.in_body(d), Some(0.0)));
                                }
                                continue;
                            }
                            let off: BTreeSet<i32> = posts.keys().filter_map(|u| self.army.hunt.get(u)).copied().collect();
                            let on: Vec<(i32, i32, f32, f32)> = self
                                .army
                                .hunt
                                .iter()
                                .filter(|(u, e)| !posts.contains_key(u) && (off.contains(e) || self.army.hunt_gain.get(e).is_some_and(|&v| v < save)))
                                .filter_map(|(u, &e)| self.world.own.get(u).map(|o| (o, e)))
                                .filter_map(|(o, e)| {
                                    let d = self.def(o.def).filter(|d| self.line_own(d, o.pos, at, 0.0) < t_kill)?;
                                    Some((o.id, e, self.walk_own(d, o.pos, at, 0.0), d.value(self.defs.e_per_m)))
                                })
                                .filter(|x| x.2 < t_kill)
                                .collect();
                            near = called_off(on, &self.army.hunt_gain, &off).into_iter().map(|x| (x.0, x.1, x.2, 0.0, Some(x.3))).collect();
                            continue;
                        };
                        let def = self.world.own.get(&u).map(|o| o.def).or(mates.get(&u).copied()).unwrap_or(-1);
                        picked.push((def, 1.0));
                        let (with_mix, with_rd) = (self.force_of(&picked, &at_mix), self.force_of(&picked, &rd_mix));
                        let t_fight =
                            raider.map_or(0.0, |rd| rd.health / with_rd.dps.max(f32::EPSILON));
                        let t_meet = (t_u.max(t_raider) + t_fight).min(t_kill);
                        // what the front loses without this member while it is away (a hunter is not in the body: its
                        // going costs its hunt, not the front)
                        let price = hunt_cost.unwrap_or_else(|| self.front_less(&rest, &[def], &mix, &[], t_meet + t_u));
                        // and the member's own worth in the body likewise, for the time it is away: charged over the raider's
                        // whole time to kill, two Catapults (range 1350) read `held=79205` against `save=18462 loss=787` at
                        // `t_kill=162` and were skipped 696 times; they killed 24,611 and took 69 damage (v1a51 26:56-34:00)
                        let away = (t_meet + t_u).min(t_kill);
                        let gr = with_raider(guard_post(at, t_meet, react), t_meet, react);
                        let gs_new = sum(gr).strength();
                        let a = facing(with_mix, with_rd, gr.0.hp, gr.1.hp).strength();
                        let l = if a > gs_new {
                            (m + um) * (1.0 - (1.0 - (gs_new / a).powi(2)).sqrt())
                        } else {
                            f32::INFINITY
                        };
                        if loss.is_finite() && loss - l <= per_s * away + price {
                            picked.pop();
                            break;
                        }
                        if let Some(i) = rest.iter().position(|r| r.0 == def).filter(|_| hunt_cost.is_none()) {
                            rest.swap_remove(i);
                        }
                        gs = gs_new;
                        (win, win_react) = (t_meet, react);
                        loss = l;
                        (f_mix, f_rd) = (with_mix, with_rd);
                        m += um;
                        held += per_s * away + price;
                        if mates.contains_key(&u) {
                            called.push((u, def));
                            continue;
                        }
                        posts.insert(u, at);
                        post_rid.insert(u, (rid, guarded));
                    }
                    // ours; the allied ones called are `called`
                    let n = picked.len() - stand.len() - called.len();
                    if stage == 2 && !mates.is_empty() && (!loss.is_finite() || save <= loss + held) {
                        self.army.post_no.borrow_mut().insert(rid, f);
                    }
                    // who may stand here: the body, and the hunters called off for it
                    let pool: Vec<i32> = alive.iter().copied().chain(self.army.hunt.keys().copied().filter(|u| post_rid.get(u) == Some(&(rid, guarded)))).collect();
                    // and a guard is not sent where the keeping rule lets it go the next tick (`let go ... the body comes back
                    // in time`): the same test, on the body the members would leave. Sent on the save alone and let go on the
                    // walk back, #2793's post of 2 came and went 12 times in a minute, its raider 44-47 s away and the body
                    // 21-29 s (the gate tape v1a35 in memory, f=29257-29407)
                    let mine = |u: &i32| post_rid.get(u) == Some(&(rid, guarded)) && posts.contains_key(u);
                    let back_in_time = called.is_empty() && guarded.is_some() && loss.is_finite() && n < pool.len() && {
                        let rest: Vec<Vec3> = alive.iter().filter(|u| !mine(u)).filter_map(|u| self.world.own.get(u)).map(|o| o.pos).collect();
                        let c_rest = if rest.is_empty() { c } else { rest.iter().fold(Vec3::default(), |a, p| a.add(p)).scale(1.0 / rest.len() as f32) };
                        let posted: Vec<&Def> = pool.iter().filter(|u| mine(u)).filter_map(|u| self.world.own.get(u)).filter_map(|o| self.def(o.def)).collect();
                        let slowest = posted.iter().map(|d| d.speed).fold(f32::MAX, f32::min);
                        let keeps = (REDECIDE_FRAMES + 6 * super::SLOW) as f32 / FPS;
                        // the posted walk back to the rest over the ground they walk
                        self.walk_group(posted.iter().copied(), at, c_rest, 0.0, slowest) + keeps < t_raider
                            && !self.world.own.values().any(|o| o.hits.iter().rev().any(|h| h.2 == rid && f - h.0 <= 2 * super::SLOW))
                    };
                    if back_in_time {
                        for u in pool.iter() {
                            posts.remove(u);
                        }
                        covered.insert(rid);
                        self.time_part("army.icpt", &mut tp);
                        continue 'pick;
                    }
                    // a post where another already stands is that post's fight: one force at one place, as a kept post takes
                    // the raiders it fights. Sent as its own, three one-unit posts on three Storms at (1984,816) were joined
                    // into one the next look, cut back to the one its raider needs, and the two freed sent again, at / joined
                    // by turns (the gate's game in memory, f=45667-46657, #7042, 10 reversals in a minute)
                    let other = post_rid
                        .iter()
                        .find(|(u, k)| **k != (rid, guarded) && posts.get(*u).is_some_and(|p| p.d2(&at) <= f32::EPSILON))
                        .map(|(_, k)| *k);
                    if let Some(key) = other.filter(|_| called.is_empty() && loss.is_finite() && save > loss + held) {
                        notes.push(format!("[ANV-POST] f={f} #{rid} joined #{} at ({:.0},{:.0}) n=0", key.0, at.x, at.z));
                        for u in pool.iter() {
                            if post_rid.get(u) == Some(&(rid, guarded)) {
                                posts.remove(u);
                                post_rid.remove(u);
                            }
                        }
                        covered.insert(rid);
                        self.time_part("army.icpt", &mut tp);
                        continue 'pick;
                    }
                    if loss.is_finite() && save > loss + held && sent_as_post(n, alive.len(), pool.len(), called.len()) {
                        notes.push(format!("[ANV-POST] f={f} #{rid} at ({:.0},{:.0}) n={n} of {} save={save:.0} loss={loss:.0} held={held:.0} gs={gs:.0} t_kill={t_kill:.0} react={win_react:.0} stand={stand_names}", at.x, at.z, alive.len()));
                        // the post sent, with the fight it forecasts and who went, closed as an attack is (`tools/fight_close.py`;
                        // owner, 2026-12-21: "can you add forecasting wherever it is missing?"): of ours `loss`; of theirs the
                        // raider, at the share of the posted the square law keeps (`loss` is the posted metal `m` less that
                        // share's root); the rest of `save` is what of ours it keeps standing
                        let posted: Vec<i32> = pool.iter().copied().filter(|u| mine(u)).collect();
                        if let Some(&key) = posted.first() {
                            let rv = self.world.enemies.get(&rid).and_then(|e| self.def(e.def)).map_or(0.0, |d| d.value(self.defs.e_per_m));
                            let keep = (1.0 - loss / m.max(f32::EPSILON)).clamp(0.0, 1.0).powi(2);
                            let ps: Vec<Vec3> = posted.iter().filter_map(|u| self.world.own.get(u).map(|o| o.pos)).collect();
                            let pc = ps.iter().fold(Vec3::default(), |s, p| s.add(p)).scale(1.0 / ps.len().max(1) as f32);
                            notes.push(format!(
                                "[ANV-STANCE] f={f} squad=#{key} n={} at=({:.0},{:.0}) post to=({:.0},{:.0}) #{rid} rate=0.0 gain={:.0} walk={:.0}s fight={:.0}s ours=0 theirs={gs:.0} lost={:.0} killed={:.0} saved={:.0}",
                                posted.len(), pc.x, pc.z, at.x, at.z, save - loss, win.max(0.0), (t_kill - win).max(0.0), loss.max(0.0), (rv * keep).max(0.0), (save - rv * keep).max(0.0)
                            ));
                            notes.push(format!("[ANV-SENT] f={f} squad=#{key} members={}", posted.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(",")));
                        }
                        self.army.post_when.borrow_mut().insert(
                            (rid, guarded),
                            (f + (win_react * FPS) as i32, f + (win * FPS).ceil() as i32, save),
                        );
                        if !called.is_empty() {
                            notes.push(format!(
                                "[ANV-TEAM] f={f} joint post #{rid} at ({:.0},{:.0}) ours={n} called={} [{}] save={save:.0} loss={loss:.0}",
                                at.x, at.z, called.len(), called.iter().map(|c| c.0.to_string()).collect::<Vec<_>>().join(",")
                            ));
                            self.army.post_led.borrow_mut().insert((rid, guarded), (at, f + (win * FPS).ceil() as i32, called));
                        }
                        if let Some(rd) = raider {
                            self.post_book.borrow_mut().entry(rd.id).or_default().0.insert(rid);
                        }
                        covered.insert(rid);
                        covered.extend(fought_at(at, win, win_react));
                        alive.retain(|u| !posts.contains_key(u));
                        continue 'pass;
                    }
                    // the units added nearest first stop where one more is worth more in the body than it cuts the loss: if
                    // those don't pay for the save, the whole body pays more still (each further unit is held as long and cuts
                    // the loss by less) - the raider is not worth the army; the rest decide again without it (rs061: 125 of 140
                    // intercepts on raiders out of sight, w=0.16-0.32, n=97-99 switching across the map every 2-4 s; no post
                    // after 12:07 as none paid, so the body went instead)
                    // and one no member reaches in time is not saved by the body either: its far members are later still
                    // (rs067: one Gator out of sight, w=0.02-0.04, no member within t_kill=13-49 s, so loss=inf and all 48
                    // went, to a different building every 2-4 s - attack=0 all game)
                    if !loss.is_finite() || save <= loss + held {
                        notes.push(format!("[ANV-SKIP] f={f} #{rid} at ({:.0},{:.0}) n={n} of {} save={save:.0} loss={loss:.0} held={held:.0} gs={gs:.0} t_kill={t_kill:.0} react={react:.0} stand={stand_names}", at.x, at.z, alive.len()));
                        for u in pool.iter() {
                            posts.remove(u);
                        }
                        covered.insert(rid);
                        self.time_part("army.icpt", &mut tp);
                        continue 'pick;
                    }
                    // all are needed and pay: the whole body goes
                    for u in pool.iter() {
                        posts.remove(u);
                    }
                }
                self.time_part("army.icpt", &mut tp);
                // the army's decision (its mode and its place) stands at least `REDECIDE_FRAMES` once made (owner,
                // 2026-12-11: "you are allowed to redecide every 10 seconds max", a hard gate). v1a52 20:14-22:48: the
                // attack turned between a Twin Guard at (4576,771) and a Moho 1,200 away at (3968,1824) six times in 22 s
                // (f=36427-37057, `second=0.0`), the target's own value jumping 10.6 -> 123.8 in a second, and each turn
                // sent 67 units the other way. A new choice inside that time is noted `[ANV-HOLDDEC]` and the standing one
                // kept; a change that still comes through is `[ANV-REDECIDE]` and ends the game (`redecide`)
                let (target, mode) = match self.army.target {
                    Some(t0)
                        if (t0.d2(&target) > speed * (2 * super::SLOW) as f32 / FPS || self.army.mode != mode)
                            && f - self.army.order_frame < REDECIDE_FRAMES =>
                    {
                        notes.push(format!(
                            "[ANV-HOLDDEC] f={f} {mode} ({:.0},{:.0}) held for {} ({:.0},{:.0}) decided f={}",
                            target.x, target.z, self.army.mode, t0.x, t0.z, self.army.order_frame
                        ));
                        (t0, self.army.mode)
                    }
                    _ => (target, mode),
                };
                let tick = (2 * super::SLOW) as f32 / FPS;
                let (places, slowest, who): (Places, f32, String) = if mode == "retreat" {
                    (
                        alive.iter().map(|&u| (u, target, false, 0.0, target)).collect(),
                        0.0,
                        String::new(),
                    )
                } else {
                    // the wave waits until it beats what comes to where it fights, by the count that sent it there
                    // (`line::meets`). Counted as all that could get there by the last arrival, T1's 34 waited 169 s at a
                    // stretch the choice read 7,154 to 5,560 and the form-up 6,609 to 57,664 (v1a207 20:03): the longer the
                    // wait, the more of the map could reach it, and nobody started
                    let places = weighed_at.borrow();
                    let bound: std::cell::OnceCell<Vec<usize>> = Default::default();
                    let need = |t: f32| {
                        let bound = bound.get_or_init(|| (0..foes.len()).filter(|&i| crate::brain::line::headed(target, &places, &foes[i])).collect());
                        let kinds: Vec<(i32, f32)> =
                            bound.iter().filter(|&&i| crate::brain::line::gets_to(target, &foes[i], t)).map(|&i| foe_kinds[i]).collect();
                        (force_us(&kinds), kinds)
                    };
                    self.form_up(&alive, target, mode == "defend", tick, f, &need, &|| super::team::aims_of_allies(g))
                };
                if mode == "retreat" {
                    self.ctr.pulled_back += 1;
                }
                let changed = self
                    .army
                    .target
                    .is_none_or(|t| t.d2(&target) > speed * (2 * super::SLOW) as f32 / FPS)
                    || self.army.mode != mode;
                if changed {
                    // an intercept sent, with the fight it forecasts (its pick's reasons carry it) and who went: closed as an
                    // attack is (`tools/fight_close.py`). Only attacks logged theirs (owner, 2026-12-21: "can you add
                    // forecasting wherever it is missing?")
                    if mode == "intercept" {
                        let num = |k: &str| why.split(&format!(" {k}=")).nth(1).and_then(|r| r.split([' ', ']']).next()).and_then(|x| x.parse::<f32>().ok());
                        if let (Some(&key), Some(fk), Some(fl)) = (alive.first(), num("f_killed"), num("f_lost")) {
                            let rid = why.split("#").nth(1).and_then(|r| r.split(' ').next()).and_then(|x| x.parse::<i32>().ok()).unwrap_or(0);
                            g.log(&format!(
                                "[ANV-STANCE] f={f} squad=#{key} n={} at=({:.0},{:.0}) intercept to=({:.0},{:.0}) #{rid} rate={:.1} gain={:.0} walk={:.0}s fight={:.0}s ours={:.0} theirs=0 lost={:.0} killed={:.0} saved={:.0}",
                                alive.len(), c.x, c.z, target.x, target.z, best.map_or(0.0, |b| b.0), fk - fl,
                                num("t").unwrap_or(0.0).max(0.0), (num("t_kill").unwrap_or(0.0) - num("t").unwrap_or(0.0)).max(0.0),
                                ours.strength().max(0.0), fl.max(0.0), fk.max(0.0), num("kept_m").unwrap_or(0.0)
                            ));
                            g.log(&format!("[ANV-SENT] f={f} squad=#{key} members={}", alive.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(",")));
                        }
                    }
                    self.army.target = Some(target);
                    self.army.mode = mode;
                    self.army.order_frame = f;
                }
                // and at home (defend, intercept) what the body holds off: their whole army's dps razing our buildings, in
                // metal a second (`base_loss`'s rate). At 0 there, posts weighed a member at its idle worth alone and held
                // 13-39 units at extractors against a body of 4-15 from 14:00, and the Cortex tier-2 push took the base on
                // 24:30 (v1a18 f=37327: five posts 39 of 49 units; lost 58,500 metal to 6,944 killed)
                // (a choice that stands keeps the rate it was made at)
                self.army.body_rate = match (mode, best) {
                    _ if hold_on => self.army.body_rate,
                    // a front that is held charges its own loss (`front_less`): the base's share beside it is the same stake twice
                    ("defend" | "intercept" | "retreat", _) if self.army.front.get().1 > 0.0 => (0.0, army_m),
                    // over the horizon, their walk here first (`base_loss`): at the bare dps every member read worth more
                    // home than any post while their army stood across the map
                    // a retreat falls back to hold the base too: at 0 there a member's worth in the body was its idle worth
                    // alone, which against their whole army reads ~0 by the square law, so every unit went to a post, the body
                    // shrank, read weaker still and retreated again (v1a26 39:23: 136 units at six posts, 50 at one point,
                    // against `n=1` in the body on retreat; 43,498 metal lost in the next minute)
                    // it holds off its own metal's worth of their army, no more: over our metal alone, the smaller the body
                    // the more of the whole base each member read as holding, and with nobody in it 10 billion. v1a110 (4v4,
                    // Salt Reef) 10:39-10:52: 344-1,173 metal at home against 10,861, four Pawns took five extractors in our
                    // base and the hunts were refused at `away=1854-2885`; 12,714 hunts of the game on this price alone
                    ("defend" | "intercept" | "retreat", _) => (base_loss(self.h) / self.h.max(1.0 / FPS), army_m.max(their_army_m)),
                    _ => (0.0, army_m),
                };
                // a retreat runs, each as fast as it can; a fight is taken in formation, every member at its place when the
                // slowest gets to its own (owner: "army moves one by one", "your formations are shit": one fight order to one
                // point for all, the fast ones met the enemy alone and the rest piled on that point, most out of range -
                // rs228: more members idle with a target in reach than firing, in 18 of its minutes)
                let (mut sent, mut waiting) = (0, 0);
                // holds stepped out of a tower's reach (`hold_at`)
                let mut out_of_reach = 0;
                // why each order was sent: a new member, the target moved, or its place in the formation moved
                let (mut why_new, mut why_tgt, mut why_form, mut why_go) = (0, 0, 0, 0);
                let mut holding = BTreeSet::new();
                // a member that blows up (a Tumbleweed: its weapon is its death) stands out of its blast's reach of our commander:
                // seven Brutes shot one at the forming point by the Advanced Bot Lab and the chain of blasts killed the commander at
                // full health, 1598 + 1004 + 922 from our own Tumbleweeds, and its death blast the two labs (rs241 22:15)
                let com_at: Vec<Vec3> = self
                    .world
                    .own
                    .values()
                    .filter(|o| self.def(o.def).is_some_and(|d| d.commander))
                    .map(|o| o.pos)
                    .collect();
                let places: Vec<_> = places
                    .into_iter()
                    .map(|(u, at, wait, d, fp)| {
                        let blast = self
                            .world
                            .own
                            .get(&u)
                            .and_then(|o| self.def(o.def))
                            .filter(|md| md.kamikaze)
                            .map_or(0.0, |md| {
                                md.weapons
                                    .iter()
                                    .map(|w| w.aoe)
                                    .fold(md.death_aoe, f32::max)
                            });
                        let mut at = at;
                        for c in &com_at {
                            let dd = at.d2(c);
                            if blast > 0.0 && dd < blast {
                                let away = if dd > f32::EPSILON {
                                    at.sub(c).scale(1.0 / dd)
                                } else {
                                    self.enemy_home
                                        .sub(c)
                                        .scale(1.0 / self.enemy_home.d2(c).max(f32::EPSILON))
                                };
                                at = c.add(&away.scale(blast));
                            }
                        }
                        (u, at, wait, d, fp)
                    })
                    .collect();
                // into a tower's reach together: a member whose place stands in the reach of an armed building of theirs we
                // know, or of a walker of theirs in sight or on radar (a Sumo is a tower that walks: sim shot18 f=51427-52623,
                // Stumpies walked one by one into 5 Sumos' reach of 650 and 63 of ours died for one of them), and which that
                // building outranges (it walks the gap under fire before it can shoot back), crosses into
                // that reach only with the last member so bound: until that one is within a tick of the reach's edge, it holds
                // out of reach (`hold_at`). A tower shoots one at a time, so the walk in is shared by those who make it at once,
                // and taken whole by each one who makes it alone (owner, 2026-12-07: "you cant just spend pawns to twin guards
                // and expect to win"; vs105 12:58-13:36: 20 Pawns at 87 against Hammers at 46 reached the belt at their base
                // one by one, ~2 s apart, each killed walking in by a Twin Guard (reach 490, ~320 dps on a Pawn: dead in 1.2 s
                // of a 3.6 s walk) or a Guard; 17:00-17:40 the same, 18 more. Together, 20 Pawns lose ~3 walking in and kill a
                // Twin Guard's 1,670 hp in about a second)
                let into = {
                    let towers: Vec<(Vec3, &Def)> = if mode == "retreat" {
                        Vec::new()
                    } else {
                        self.world
                            .enemies
                            .values()
                            .filter_map(|e| {
                                self.def(e.def)
                                    .filter(|td| td.is_armed() && (!td.mobile || e.los || e.radar))
                                    .map(|td| (e.pos, td))
                            })
                            .collect()
                    };
                    // each bound member's time to the first reach it enters, all towers as one front: the members cross
                    // together, so the last of them walks and the rest wait for it. Held by tower, a member last for one
                    // tower and not for another held at the second one's edge, and the first waited on a member that
                    // never walked: a Rocketeer #6887, the wave's first arrival, stood at (5933,1886) 41970-43000+ with
                    // 50 held at reach edges, 777 of 999 ticks of an army of 30 or more with 70% of it holding while it
                    // outweighed theirs 3-5 times (sim rc0b 23:00-30:00, `together=50`, 47,988 lost for 10,596 killed)
                    let mut edge: BTreeMap<i32, f32> = BTreeMap::new();
                    for &(u, at, wait, _, _) in &places {
                        let Some((o, md)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o, d))) else { continue };
                        if wait || md.speed <= 0.0 {
                            continue;
                        }
                        for (tp, td) in &towers {
                            let reach = self.defs.range_vs(td, md) + md.radius;
                            if reach <= md.radius || at.d2(tp) >= reach || self.defs.range_vs(md, td) >= self.defs.range_vs(td, md) {
                                continue;
                            }
                            // only the wave's (`slowest`, its last arrival): one walking from the lab past that joins the next
                            // fight, and waited for, each new one held the front again as the lab sent them on
                            // (the line first: where even it is past the wave, the walk is)
                            let mut t = self.line_own(md, o.pos, *tp, reach);
                            if t <= slowest {
                                t = self.walk_own(md, o.pos, *tp, reach);
                            }
                            if t <= slowest {
                                let e = edge.entry(u).or_insert(t);
                                *e = e.min(t);
                            }
                        }
                    }
                    let last = edge.values().copied().fold(0.0, f32::max);
                    edge.iter().filter(|x| last - *x.1 > tick).map(|x| *x.0).collect::<BTreeSet<i32>>()
                };
                let together = into.len();
                for (u, at, wait, d, fp) in places {
                    let wait = wait || into.contains(&u);
                    self.army.slot_d.insert(u, d);
                    let was_t = self.army.slot_t.insert(u, (target, fp)).map(|x| x.0);
                    // one holding already keeps its first hold: sent again where it stands each tick, the chase a fight order
                    // allows moved the hold with it - 570 off the target in 15 s (rs229 f=9030-9460)
                    // A hold is out of the reach of their armed buildings we know, and of their walkers in sight that
                    // outrange it (`hold_at`): the one kept, or where it stands
                    let mut at = at;
                    if wait {
                        let ud = self.world.own.get(&u).and_then(|o| self.def(o.def));
                        let kept = self.army.slot.get(&u).copied().filter(|_| self.army.holding.contains(&u) && !changed);
                        let h = ud.map_or(kept.unwrap_or(at), |ud| self.hold_at(kept.unwrap_or(at), ud));
                        let stepped = h.d2(&kept.unwrap_or(at)) > f32::EPSILON;
                        out_of_reach += i32::from(stepped);
                        if kept.is_some() && !stepped {
                            holding.insert(u);
                            waiting += 1;
                            continue;
                        }
                        at = h;
                    }
                    if wait {
                        holding.insert(u);
                    }
                    let pace = self
                        .world
                        .own
                        .get(&u)
                        .and_then(|o| self.def(o.def))
                        .map_or(0.0, |d| d.speed);
                    // a new order only where its place moved by more than the unit walks in a tick: the same order again
                    // only restarts its path
                    let moved = self
                        .army
                        .slot
                        .get(&u)
                        .is_none_or(|p| p.d2(&at) > pace * tick);
                    if changed || moved {
                        match (self.army.slot.get(&u), was_t) {
                            _ if !wait && self.army.holding.contains(&u) => why_go += 1,
                            (Some(p), Some(t)) => {
                                if target.d2(&t) >= at.sub(&target).d2(&p.sub(&t)) {
                                    why_tgt += 1
                                } else {
                                    why_form += 1
                                }
                            }
                            _ => why_new += 1,
                        }
                        // a place is walked to, as the players do: on the way a unit fires at whatever its weapon reaches. Under a
                        // fight order our Hammers on the move fired in 52 of 555 contacts with a clear shot, however old the order
                        // (rs248 13:00-18:00); the players' Hammers, moved with MOVE (2825 of 2884 orders to Hammers and Maces in
                        // the library's 1v1s), fired in 258 of 330 (deep capture d_cmd/d_pos/d_dmg)
                        // the members the army commands now; one in contact is micro's (`Brain::commander`)
                        // - one that waits is sent to its hold, and stands there once at it (`army_rest`): no guard beside
                        //   another waiter to keep it busy. 2,837 such guards in sim sn_1, renewed as the nearest waiter
                        //   changed; the army is not under the no-idle rule (owner, 2026-12-20)
                        if self.commander(u) == "army" {
                            // (the place is the slot only once the unit carries it: `army_move` held inside the unit's 10 s is
                            // sent again at the next tick past it)
                            if self.army_move(g, u, at, "army") {
                                self.army.slot.insert(u, at);
                            }
                        }
                        sent += 1;
                    }
                    waiting += i32::from(wait);
                }
                self.army.holding = holding;
                let members = &self.army.members;
                self.army.want.retain(|u, _| members.contains(u));
                self.army.slot.retain(|u, _| members.contains(u));
                self.army.slot_t.retain(|u, _| members.contains(u));
                self.army.slot_d.retain(|u, _| members.contains(u));
                notes.push(format!(
                    "[ANV-FORM] f={f} {mode} n={} sent={sent} why=new{why_new}/tgt{why_tgt}/form{why_form}/go{why_go} waiting={waiting} slowest={slowest:.0}s {who}{}",
                    alive.len(),
                    if out_of_reach > 0 { format!(" out_of_reach={out_of_reach}") } else { String::new() }
                        + &if together > 0 { format!(" together={together}") } else { String::new() }
                ));
                // every decision with its inputs, kept or changed (rs091: no line from f=16530 to f=17820 while 4 Levelers killed
                // 27 of ours - the inputs of the 43 s that lost the army were never seen)
                {
                    g.log(&format!(
                    "[ANV-ARMY] f={} {}{} ({:.0},{:.0}) n={} crowd={:.1} ours={:.0} enemy={:.0} unseen={:.0} unknown_m={:.0} here={:.0} hit={taken:.0} {} meet={meet:.0} {}",
                    f, mode, if changed { "" } else { " kept" }, target.x, target.z, alive.len(), self.defs.crowd.within(100.0), ours.strength(), self.enemy_force().strength(), unseen.strength(), self.enemy_ctx().unknown_m, here,
                    self.prior_note.borrow(),
                    match mode { "intercept" => format!("{why} second={second:.1}]"), "defend" => why.clone(), _ => String::new() }
                ));
                }
                if !changed {
                    let _scope = crate::tape::Scope::new("army.rejoin");
                    // a member that finished its orders short of the army's place (a new one, or one stopped on the way) gets
                    // the army's; one that arrived stands there. Sent to every member without an order, arrived ones too, it
                    // was `command fight@army.rejoin` 347 orders a game minute at 14:00 (rs275 replayed)
                    // Short of its own place, not of the army's: a member stands at its place in the formation, or at the
                    // last place it was sent (a hold drops the slot), and sent the army's middle from there it was sent its
                    // place again at the next tick, by turns (sim ch8 f=21547-23017: a Warrior #1420 told (3888,1840) by
                    // the rejoin and (3838,1410) by the formation, five moves in 1,470 frames, the churn stop at 12:57)
                    let tick = (2 * super::SLOW) as f32 / FPS;
                    for &u in &alive {
                        let Some(o) = self.world.own.get(&u) else { continue };
                        let step = self.def(o.def).map_or(0.0, |d| d.speed) * tick;
                        let place = self
                            .army
                            .slot
                            .get(&u)
                            .copied()
                            .or_else(|| self.army.moved_at.get(&u).map(|m| m.1))
                            .unwrap_or(target);
                        if o.pos.d2(&place) > step && g.unit_order_count(u) == 0 && self.commander(u) == "army" {
                            self.army_move(g, u, place, "army");
                        }
                    }
                }
                self.time_part("army.orders", &mut tp);
                break 'pass;
            }
        }
        for n in notes {
            g.log(&n);
        }
        self.time_part("army.loop", &mut tp);
        let _scope = crate::tape::Scope::new("army.post");
        // the posted members go to their building; one already sent there keeps its order
        // A post on a raider moves with it: sent again only where it moved farther than the member walks in an army tick,
        // or where the member's order ran out short of it. Sent on any change, and to every member standing at its post
        // with no order left, `command fight@army.post` was 3,652 orders a game minute at 19:00 (rs275 replayed)
        // - and only past its reach: a member sent to p fires on all within its weapon's range of p, so a post that moved
        // less than that is still served by the order it has. Past a tick's walk alone, a post following a raider or a
        // unit of ours moved past it every tick and every member was sent again: `command move@army.post` 1,884 in two
        // minutes (gate19 decide 21:00-23:00, `decide --orders`), the post on #11512 sent again 120 times
        // the weighing kept for the next tick, if nothing came while this run was spread over its frames
        if (self.world.enemy_gen, self.world.armed_gen, self.world.lost_m.to_bits()) == key0 {
            self.army.kept = memo.map(|m| (key0, m));
        }
        let tick = (2 * super::SLOW) as f32 / FPS;
        // A post guarding a unit of ours stands between it and the raider, clear of the ring our builders work it from: sent
        // onto the unit itself, 14 posted units ringed the Advanced Solar site at (1760,3568) and three Construction Bots
        // could not come within 330-360 of it (vs100 f=31027-33315, `[ANV-POST] ... kept at (1760,3568)`, `[ANV-STUCK] ...
        // best=332-363`; the nano site at (1704,3528) the same at f=15780-26985). Out by the unit's footprint, the widest
        // build distance of our builders and the member's own radius, toward the raider (toward the member, the raider not seen)
        let reach_b = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def))
            .filter(|d| d.builder && d.mobile)
            .map(|d| d.build_distance)
            .fold(0.0f32, f32::max);
        let mut kept: BTreeMap<i32, Vec3> = BTreeMap::new();
        // a hunt a post took hunters of is over: it was sent with the fewest that win. Its other hunters get new work
        // (`army_rest`)
        let off: BTreeMap<i32, i32> = posts.keys().filter_map(|u| self.army.hunt.get(u).map(|&e| (e, post_rid.get(u).map_or(-1, |p| p.0)))).collect();
        for (&u, e) in self.army.hunt.iter().filter(|(_, e)| off.contains_key(e)) {
            g.log(&format!("[ANV-HUNT] f={f} end #{u} on #{e} called off for the defence against #{}", off[e]));
            self.army.hunt_guard.remove(&u);
            if !posts.contains_key(&u) {
                self.army.rested.insert(u);
            }
        }
        self.army.hunt.retain(|_, e| !off.contains_key(e));
        self.army.hunt_gain.retain(|e, _| !off.contains_key(e));
        for (&u, &at) in &posts {
            let Some(o) = self.world.own.get(&u) else { continue };
            let at = match post_rid.get(&u).and_then(|&(rid, g_id)| g_id.map(|g_id| (rid, g_id))) {
                Some((rid, g_id)) => self.world.own.get(&g_id).filter(|q| q.pos.d2(&at) <= f32::EPSILON).map_or(at, |q| {
                    let foot = self.def(q.def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32 / 2.0);
                    let rad = self.def(o.def).map_or(0.0, |d| d.radius);
                    let toward = self.world.enemies.get(&rid).map_or(o.pos, |e| e.pos);
                    let (dx, dz) = (toward.x - at.x, toward.z - at.z);
                    let len = dx.hypot(dz);
                    if len <= f32::EPSILON {
                        at
                    } else {
                        let r = (foot + reach_b + rad).min(len);
                        Vec3::new(at.x + dx / len * r, at.y, at.z + dz / len * r)
                    }
                }),
                None => at,
            };
            let (pace, range) = self.def(o.def).map_or((0.0, 0.0), |d| (d.speed, d.range_ground));
            let step = (pace * tick).max(range);
            let sent = self.army.post.get(&u).copied();
            let off = sent.is_none_or(|p| p.d2(&at) > step);
            let short = sent.is_some() && o.pos.d2(&at) > step && g.unit_order_count(u) == 0;
            if (off || short) && self.commander(u) == "army" {
                // (the post's place is kept as sent only once the unit carries it; a move held is asked again next tick)
                if self.army_move(g, u, at, "army") {
                    kept.insert(u, at);
                } else if let Some(p) = sent {
                    kept.insert(u, p);
                }
            } else if let Some(p) = sent {
                kept.insert(u, p);
            }
        }
        // a member that leaves a post rejoins the body's order, unless that order is the one it carries: a post left
        // before its order was given still held the body's fight, sent again (self20 t1 f=5168, Grunt #1190 to
        // 4970,7752, `[ORD] same=Some(true)`). Its orders are asked once, on leaving
        let target = self.army.target;
        let left: Vec<i32> = self.army.post.keys().filter(|u| !posts.contains_key(u)).copied().collect();
        for u in left {
            if let Some(t) =
                target.filter(|_| self.world.own.contains_key(&u) && self.commander(u) == "army")
            {
                let on = g.unit_orders(u).first().is_some_and(|o| {
                    o.0 == crate::game::CMD_MOVE
                        && o.1.len() >= 3
                        && Vec3 { x: o.1[0], y: o.1[1], z: o.1[2] }.d2(&t) == 0.0
                });
                if !on {
                    self.army_move(g, u, t, "army");
                }
            }
        }
        post_rid.retain(|u, _| posts.contains_key(u));
        self.army.post_when.borrow_mut().retain(|k, _| post_rid.values().any(|v| v == k));
        // a post that is over calls nobody
        self.army.post_led.borrow_mut().retain(|k, _| post_rid.values().any(|v| v == k));
        self.army.post_no.borrow_mut().retain(|_, t| g.frame - *t < REDECIDE_FRAMES);
        self.army.post_rid = post_rid;
        self.army.post = kept;
        self.time_part("army.post", &mut tp);
    }

    /// The per-minute self-assessment the tools read (tools/check_game.py, swing.py): same keys as before.
    pub fn check(&mut self, g: &Game) {
        let eco = self.eco(g);
        // stalling: the store cannot cover one slow update of the demand beyond income (the engine then slows every job);
        // wasting: the room left fills within one slow update at the income we don't use (rs067: banked 1648/1650 read
        // "ok" for three minutes - full to within the last update's income, never to the exact unit). One rule with the
        // builders' plans (econ::eco_class)
        let (mc, ec) = self.eco_class(g, &eco);
        let m_state = ["ok", "WASTE", "STALL"][mc as usize];
        let e_state = match ec {
            1 => format!("WASTE {:.1}/s", (eco.e_inc - g.usage(g.res_e)).max(0.0)),
            2 => "STALL".to_string(),
            _ => "ok".to_string(),
        };
        let army_v: f32 = self
            .army
            .members
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .filter_map(|o| self.def(o.def))
            .map(|d| d.cost_m)
            .sum();
        let enemy_known: f32 = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| d.mobile && d.is_armed() && !d.builder)
            .map(|d| d.cost_m)
            .sum();
        let ratio = self.our_force().strength() / self.enemy_force().strength().max(f32::EPSILON);
        let moving = self
            .army
            .members
            .iter()
            .filter(|u| self.world.own.get(u).is_some_and(|o| o.vel.len2() > 0.0))
            .count();
        let builders: Vec<&crate::world::Own> = self
            .world
            .own
            .values()
            .filter(|o| o.done && self.def(o.def).is_some_and(|d| d.builder && !d.factory))
            .collect();
        let idle_b = builders
            .iter()
            .filter(|o| g.unit_order_count(o.id) == 0)
            .count();
        let labs: Vec<&crate::world::Own> = self
            .world
            .own
            .values()
            .filter(|o| o.done && self.def(o.def).is_some_and(|d| d.factory))
            .collect();
        let idle_f = labs
            .iter()
            .filter(|o| g.unit_order_count(o.id) == 0)
            .count();
        let mex = self
            .world
            .own
            .values()
            .filter(|o| o.done && self.def(o.def).is_some_and(|d| d.is_mex()))
            .count();
        // every enemy fighter we count as standing, with when it was last seen and how: set against the truth by
        // `tools/game_view.py foes` (rs188: their army read 995 against a real 235 at 9:00, 4.5x, and ours, 2x theirs, sat
        // on defend 8:00-11:00 - the units counted and the units alive were never compared)
        g.log(&format!(
            "[ANV-FOES] f={} n={} [{}]",
            g.frame,
            self.world
                .enemies
                .values()
                .filter(|e| self.def(e.def).is_some_and(|d| self.is_fighter(d)))
                .count(),
            self.world
                .enemies
                .values()
                .filter_map(|e| self
                    .def(e.def)
                    .filter(|d| self.is_fighter(d))
                    .map(|d| (e, d)))
                .map(|(e, d)| format!(
                    "{}#{}@{:.0},{:.0}:{}{}{}",
                    d.name,
                    e.id,
                    e.pos.x,
                    e.pos.z,
                    e.seen,
                    if e.los { "L" } else { "" },
                    if e.radar { "R" } else { "" }
                ))
                .collect::<Vec<_>>()
                .join(" ")
        ));
        // what a player keeps at all times, set down once a minute for the gates (`tools/decision_gate.py` radar, scouting):
        // the metal of our buildings inside a radar of ours over all of it, the buildings outside every radar, and how long
        // ago a building of theirs was last in sight (owner, 2026-12-09: "a lack of scouting gate and a lack of radar
        // coverage gate - these are core essentials that will not change"). v1a37: 103 of 306 losses to a killer neither
        // in sight nor on radar, 94 of them after 21:00, and no line said how much of the base stood in the dark
        {
            let radars: Vec<(Vec3, f32)> = self
                .world
                .own
                .values()
                .filter(|o| o.done)
                .filter_map(|o| self.def(o.def).filter(|d| d.radar > 0.0).map(|d| (o.pos, d.radar)))
                .collect();
            let (mut all, mut lit, mut dark) = (0.0f32, 0.0f32, 0);
            for o in self.world.own.values().filter(|o| o.done) {
                let Some(d) = self.def(o.def).filter(|d| !d.mobile) else { continue };
                let m = d.value(self.defs.e_per_m);
                all += m;
                if radars.iter().any(|(p, r)| p.d2(&o.pos) <= *r) {
                    lit += m;
                } else {
                    dark += 1;
                }
            }
            // their buildings by their def: `Enemy::building` is "being built" (v1a38: `theirs=0 look=-1` at 10:00 with
            // 2,400 metal of their buildings seen by the scouts)
            let theirs = self.world.enemies.values().filter(|e| self.def(e.def).is_some_and(|d| !d.mobile));
            let look = theirs.clone().map(|e| e.seen).max().map_or(-1, |f| (g.frame - f) / FPS as i32);
            g.log(&format!(
                "[ANV-COVER] f={} radar={lit:.0}/{all:.0} radars={} dark={dark} look={look} theirs={}",
                g.frame,
                radars.len(),
                theirs.count()
            ));
        }
        // and what we own and leave untended, for the gates that name no subsystem (`decision_gate.py` extractors,
        // repair, wrecks, idle; owner, 2026-12-09: "a gate for extractors lost while the army defends ... for not
        // repairing, not resurrecting"): the extractors standing, the metal of hit points missing on what was not hit
        // for a minute (a thing left hurt, not a fight), and what our builders are at. From the world we hold: no
        // engine question, one pass over our units a minute
        {
            let minute = (60.0 * FPS) as i32;
            let ev = self.defs.e_per_m;
            let (mut mex, mut hurt, mut hurt_n) = (0, 0.0f32, 0);
            let (mut cons, mut rep, mut rec, mut idle, mut rez) = (0, 0, 0, 0, 0);
            for o in self.world.own.values().filter(|o| o.done) {
                let Some(d) = self.def(o.def) else { continue };
                if d.extracts > 0.0 {
                    mex += 1;
                }
                if o.hp < d.health && g.frame - o.hit >= minute {
                    hurt += d.value(ev) * (1.0 - o.hp / d.health.max(f32::EPSILON));
                    hurt_n += 1;
                }
                if d.can_resurrect {
                    rez += 1;
                }
                if d.builder && d.mobile && !self.army.has(o.id) {
                    cons += 1;
                    match o.job {
                        crate::world::Job::Repair(_) => rep += 1,
                        crate::world::Job::Reclaim(_) => rec += 1,
                        crate::world::Job::None => idle += 1,
                        _ => {}
                    }
                }
            }
            g.log(&format!(
                "[ANV-CARE] f={} mex={mex} hurt={hurt:.0} hurt_n={hurt_n} builders={cons} repairing={rep} reclaiming={rec} idle={idle} rez={rez} turned={:.2} stance={}",
                g.frame, self.turned_share(), self.army.mode
            ));
        }
        let n = self.army.members.len();
        g.log(&format!(
            "[ANV-CHECK] t={}m metal={} energy={} banked={:.0}/{:.0} army={:.0} enemyArmyKnown={:.0} ratio={:.2} moving={}/{} army_n={} none={} goal={} killed={:.0} lost={:.0} idleBuilders={}/{} idleFactories={}/{} mInc={:.1} eInc={:.1} mex={} ops={} created={} pulledBack={} microContact={:.0} microFired={:.0} microNoReply={:.0} microOutranged={:.0} microIdleInRange={:.0} microStillHit={:.0} microShort={:.0} microStepped={} microAimed={} moveHeld={} aimHeld={} busyB={:.0}/{:.0}/{:.0}/{:.0}/{:.0}/{:.0} busyF={:.0}/{:.0} busyN={:.0}/{:.0}",
            g.frame / (60 * FPS as i32), m_state, e_state, eco.m_cur, eco.m_sto, army_v, enemy_known, ratio, moving, n, if self.army.mode.is_empty() { 0 } else { n },
            if self.army.mode.is_empty() { n } else { 0 }, self.army.goals().map(|p| p.raid.len()).sum::<usize>(), self.world.killed_m, self.world.lost_m, idle_b, builders.len(), idle_f, labs.len(),
            eco.m_inc, eco.e_inc, mex, self.fac_order.len(), self.ctr.created, self.ctr.pulled_back, self.ctr.contact, self.ctr.fired, self.ctr.no_reply, self.ctr.outranged,
            self.ctr.idle_in_range, self.ctr.still_hit, self.ctr.short, self.ctr.stepped, self.ctr.aimed, self.ctr.move_held, self.ctr.aim_held,
            self.ctr.busy[0], self.ctr.busy[1], self.ctr.busy[2], self.ctr.busy[3], self.ctr.busy[4], self.ctr.busy[5], self.ctr.labs[0], self.ctr.labs[1], self.ctr.nanos[0], self.ctr.nanos[1]
        ));
        // the micro counts are per minute
        let (created, pulled_back) = (self.ctr.created, self.ctr.pulled_back);
        self.ctr = crate::brain::Counters {
            created,
            pulled_back,
            ..Default::default()
        };
        // every builder's claim on our metal, so `spend=` can be read part by part: job, distance to the site, the rate it
        // counts (job metal over walk + build) and how long it has held the job (rs105 10:50: `spend=56.8` with 32.7 drawn,
        // 24/s on walkers whose extractors cost ~50 metal each - the log could not say which builder held it)
        let walk: Vec<String> = builders
            .iter()
            .filter(|o| o.spend > 0.0)
            .map(|o| {
                let (job, dist) = match o.job {
                    crate::world::Job::Build { def, pos } => (
                        self.def(def).map_or("?", |d| d.name.as_str()),
                        o.pos.d2(&pos),
                    ),
                    _ => ("none", 0.0),
                };
                format!(
                    "{}:{job}@{dist:.0} s={:.2} age={:.0}",
                    o.id,
                    o.spend,
                    (g.frame - o.job_frame) as f32 / FPS
                )
            })
            .collect();
        g.log(&format!(
            "[ANV-WALK] f={} sum={:.1} n={} {}",
            g.frame,
            builders.iter().map(|o| o.spend).sum::<f32>(),
            walk.len(),
            walk.join(" ")
        ));
        // the builders with orders but no job of ours (`busyB=` last part), each its first order, how long since its job
        // was ours, and whether the next pick may take it: self99 had 24-62% of builder time so from 5:00 and the log could
        // not say what they held
        let foreign: Vec<String> = builders
            .iter()
            .filter(|o| o.job == crate::world::Job::None && g.unit_order_count(o.id) > 0 && self.def(o.def).is_some_and(|d| d.mobile))
            .map(|o| {
                let q = g.unit_orders(o.id);
                let (c, p) = q.first().map_or((0, Vec::new()), |(c, p)| (*c, p.clone()));
                format!(
                    "{}:cmd{c}{}x{} age={:.0}{}",
                    o.id,
                    p.first().map_or(String::new(), |v| format!("({v:.0})")),
                    q.len(),
                    (g.frame - o.job_frame) as f32 / FPS,
                    if self.found_nothing.contains_key(&o.id) { " found-nothing" } else { "" }
                )
            })
            .collect();
        g.log(&format!("[ANV-FOREIGN] f={} n={} {}", g.frame, foreign.len(), foreign.join(" ")));
        // every unfinished building of ours, what it still owes and whether a builder works on it: the lab and turret jobs
        // hold the owed metal against the store (`owed=`), and with no line saying which frames stood, self53's `owed=4199`
        // against a full store (13:00, a lab read `free=13.7`) could not be traced
        let frames: Vec<String> = self
            .world
            .own
            .values()
            .filter(|q| !q.done)
            .filter_map(|q| {
                let qd = self.def(q.def).filter(|qd| !qd.mobile)?;
                let built = (q.hp / qd.health.max(f32::EPSILON)).clamp(0.0, 1.0);
                let r = (qd.xsize.max(qd.zsize) * 8) as f32;
                let on = builders.iter().filter(|o| match o.job {
                    crate::world::Job::Build { pos, .. } => pos.d2(&q.pos) <= r,
                    crate::world::Job::Assist(t) => t == q.id,
                    _ => false,
                }).count();
                Some(format!("{}@{:.0},{:.0}:{:.2}:{:.0}:{on}", qd.name, q.pos.x, q.pos.z, built, qd.cost_m * (1.0 - built)))
            })
            .collect();
        g.log(&format!("[ANV-FRAMES] f={} n={} {}", g.frame, frames.len(), frames.join(" ")));
    }
}

/// Their units of one kind that fight as one: where they are (the members' middle), the radius holding where every
/// member may be, and how many.
struct Group {
    def: i32,
    pos: Vec3,
    u: f32,
    n: f32,
    /// the health its members lack, all together (`World::enemy_hp`): they fire whole until they die, but fall sooner
    lacks: f32,
    /// the mean motion of its members when last seen, a frame
    vel: Vec3,
}

/// How much of a foe comes to the place `p` within `t` seconds, 0 to 1: it is at `at`, give or take `u`, moves by `vel` a
/// second, and fights at `p` once `p` is within `near` of it. The nearest it gets on the course it holds decides.
///
/// A post was priced against every foe that could walk to it in time, whichever way it went, and against a part of the
/// army we have not seen. Of the defences refused in v1a146, v1a147 and v1a148 it told 5,451, 2,712 and 4,958 (median
/// strength) where 479, 212 and 2,757 came within 45 s. Replayed to 20:00 with this rule, what a refused defence was told
/// is within half to twice of what came in .46 of them in v1a146 (.21 before), .39 in v1a147 (.21) and .57 in v1a148
/// (.51); of the posts sent in .18, .18 and .35 (.16, .23 and .35 before), so there it is no better
fn comes(at: Vec3, vel: (f32, f32), u: f32, near: f32, p: Vec3, t: f32) -> f32 {
    let v2 = vel.0 * vel.0 + vel.1 * vel.1;
    let s = if v2 > 0.0 { (((p.x - at.x) * vel.0 + (p.z - at.z) * vel.1) / v2).clamp(0.0, t.max(0.0)) } else { 0.0 };
    let q = Vec3 { x: at.x + vel.0 * s, y: at.y, z: at.z + vel.1 * s };
    disc_within(q.d2(&p), u, near)
}

/// A group while it forms: the group, its first member's place and uncertainty, and every member's.
type Forming = (Group, Vec3, f32, Vec<(Vec3, f32)>);

/// The share of a disc of radius `u` (where a unit may be) that lies within `reach` of a point `d` from its centre: the
/// area of the two circles' lens over the disc's area; a unit seen just now (`u` = 0) is in or out.
fn disc_within(d: f32, u: f32, reach: f32) -> f32 {
    if u <= f32::EPSILON {
        return if d <= reach { 1.0 } else { 0.0 };
    }
    if d >= u + reach {
        return 0.0;
    }
    if d + u <= reach {
        return 1.0;
    }
    if d + reach <= u {
        return (reach / u).powi(2);
    }
    let (r1, r2) = (u, reach);
    let a1 = ((d * d + r1 * r1 - r2 * r2) / (2.0 * d * r1))
        .clamp(-1.0, 1.0)
        .acos();
    let a2 = ((d * d + r2 * r2 - r1 * r1) / (2.0 * d * r2))
        .clamp(-1.0, 1.0)
        .acos();
    let k = ((-d + r1 + r2) * (d + r1 - r2) * (d - r1 + r2) * (d + r1 + r2))
        .max(0.0)
        .sqrt();
    let lens = r1 * r1 * a1 + r2 * r2 * a2 - 0.5 * k;
    (lens / (std::f32::consts::PI * r1 * r1)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    #[test]
    /// Checks `look_holds` on sim jq3's look: from (6626,72) with sight 635 their start (6899,684), 670 away, is not
    /// held (it was ruled out unseen); looked at from on top of it, it is; one whose reach pokes past the sight's edge
    /// is not.
    fn a_look_holds_a_start_only_with_its_whole_reach() {
        use super::look_holds;
        let p = |x: f32, z: f32| crate::game::Vec3 { x, y: 0.0, z };
        let reach = 150.0;
        assert!(!look_holds(&p(6626.0, 72.0), 635.0, &p(6899.0, 684.0), reach));
        assert!(look_holds(&p(6899.0, 684.0), 635.0, &p(6899.0, 684.0), reach));
        assert!(!look_holds(&p(0.0, 0.0), 635.0, &p(500.0, 0.0), reach));
        assert!(look_holds(&p(0.0, 0.0), 635.0, &p(485.0, 0.0), reach));
    }

    #[test]
    /// Checks `comes`: a push on course for a place counts there in full, and one of the same reach going elsewhere, or
    /// standing where it neither shoots at the place nor sees it, not at all.
    fn a_post_meets_only_the_foes_that_come_to_it() {
        use super::comes;
        let p = |x: f32, z: f32| crate::game::Vec3 { x, y: 0.0, z };
        let (post, near, t) = (p(0.0, 0.0), 400.0, 45.0);
        // on course from 2,000 off at 60 a second, and there already
        assert_eq!(comes(p(2000.0, 0.0), (-60.0, 0.0), 0.0, near, post, t), 1.0);
        assert_eq!(comes(p(300.0, 0.0), (0.0, 0.0), 0.0, near, post, t), 1.0);
        // it could be there in time, but walks away, past it to another base, or stands
        assert_eq!(comes(p(2000.0, 0.0), (60.0, 0.0), 0.0, near, post, t), 0.0);
        assert_eq!(comes(p(2000.0, 0.0), (0.0, 60.0), 0.0, near, post, t), 0.0);
        assert_eq!(comes(p(1500.0, 0.0), (0.0, 0.0), 0.0, near, post, t), 0.0);
        // on course, but too far off to be there in time
        assert_eq!(comes(p(5000.0, 0.0), (-60.0, 0.0), 0.0, near, post, t), 0.0);
    }

    #[test]
    /// Checks a raider's share with the stray of `Courses`: one a moment from the building on its way to it counts nearly in
    /// full, one a long walk off hardly, though its course points at the place, and one that turns off may still come
    fn a_raider_far_off_is_not_sure_to_come() {
        use super::comes;
        let p = |x: f32, z: f32| crate::game::Vec3 { x, y: 0.0, z };
        let courses = crate::world::Courses::seen(130.0, 10.0);
        let (post, reach) = (p(0.0, 0.0), 300.0);
        let share = |x: f32, vx: f32, t: f32| comes(p(x, 0.0), (vx, 0.0), courses.stray(60.0, t), reach, post, t);
        assert!(share(480.0, -60.0, 8.0) > 0.9, "3 s from its shot");
        assert!(share(3300.0, -60.0, 55.0) < 0.1, "50 s off");
        let (to, away) = (share(700.0, -60.0, 17.0), share(700.0, 60.0, 17.0));
        assert!(to > 0.3 && away < to / 2.0, "{to} {away}");
    }

    #[test]
    /// Checks `disc_within`: a disc wholly inside the reach counts 1, wholly out 0, a grazing one a sliver, one on
    /// the reach's edge about half.
    fn disc_within_is_the_lens_share() {
        use super::disc_within;
        assert_eq!(disc_within(10.0, 0.0, 20.0), 1.0);
        assert_eq!(disc_within(1828.0, 324.0, 1451.0), 0.0);
        assert_eq!(disc_within(100.0, 50.0, 200.0), 1.0);
        assert!((disc_within(0.0, 200.0, 100.0) - 0.25).abs() < 1e-4);
        // a disc grazing the reach is in by a sliver, not whole (rs258 f=4080)
        let w = disc_within(1828.0, 324.0, 1532.0);
        assert!(w > 0.0 && w < 0.1, "{w}");
        // half the disc's centre line in: about half
        let h = disc_within(1000.0, 10.0, 1000.0);
        assert!((h - 0.5).abs() < 0.02, "{h}");
    }

    use super::*;
    #[test]
    /// Checks `share`: equal forces split even, twice the strength takes 0.8, two empty forces 0.5.
    fn square_law_share() {
        assert_eq!(share(1.0, 1.0), 0.5);
        assert!((share(2.0, 1.0) - 0.8).abs() < 1e-6);
        assert_eq!(share(0.0, 0.0), 0.5);
    }
}

/// How near a foe at `p` the hunters standing at `from` pass on their way to `at`: with its reach for `near`, `in_pack` says
/// how much of it they walk into. (along: the straight line stands for the walk, as for every line under fire)
fn way_gap(p: Vec3, from: impl Iterator<Item = Vec3>, at: Vec3) -> f32 {
    from.map(|h| seg_dist(p, h, at)).fold(f32::INFINITY, f32::min)
}

/// What a hunt has read of the first of its hunters, nearest first, so that trying another number of them reads on instead of
/// again (`hunt`)
#[derive(Default)]
struct Firsts {
    /// when the last of the first 1, 2, .. is there; none once one of them can't catch the raider
    there: Vec<Option<f32>>,
    /// for each armed foe, how near the ways of the first 1, 2, .. pass it
    ways: Vec<Vec<f32>>,
}

impl Firsts {
    /// When the last of the first `k` hunters is there, each one's own time `of`
    fn last_there(&mut self, k: usize, of: impl Fn(usize) -> Option<f32>) -> Option<f32> {
        if k == 0 {
            return Some(0.0);
        }
        // one that can't catch it ends every larger number: nothing is read past it
        while self.there.len() < k && self.there.last().is_none_or(|t| t.is_some()) {
            let last = self.there.last().copied().flatten().unwrap_or(0.0);
            self.there.push(of(self.there.len()).map(|t| last.max(t)));
        }
        self.there.get(k - 1).copied().flatten()
    }

    /// How near the ways of the first `k` hunters pass foe `n`, each one's own distance `of`
    fn way(&mut self, n: usize, k: usize, of: impl Fn(usize) -> f32) -> f32 {
        if self.ways.len() <= n {
            self.ways.resize(n + 1, Vec::new());
        }
        let ways = &mut self.ways[n];
        while ways.len() < k {
            ways.push(ways.last().copied().unwrap_or(f32::INFINITY).min(of(ways.len())));
        }
        k.checked_sub(1).map_or(f32::INFINITY, |i| ways[i])
    }
}

/// How much of a foe is in the fight at a raider: 1 when its guns cover it or a hunter of ours that stands off it, from
/// `gap` away with `near` its reach and ours together; one unseen, for the share of the disc of radius `unsure` it may be
/// in that lies so near. `gap` is taken now, to the raider or to the meeting, whichever is nearer: some leave its pack and
/// others join it, and over 10-50 s the two even out. By metal on v1a102 and v1a103 (each raider looked at again later)
/// this comes to 0.98-1.06 of what was then there, all that could have come to 1.09-2.33, their own reach alone to 0.52-0.69
fn in_pack(gap: f32, near: f32, unsure: f32) -> f32 {
    if gap > near + unsure {
        0.0
    } else if unsure > near {
        (near / unsure).powi(2)
    } else {
        1.0
    }
}

/// Whether no foe covers a hunter's way to a raider `d` off but those that stand with the raider anyway (`in_pack`): each foe its
/// distance from the raider, its reach, how unsure its place is, and the place; `off` is how near the way passes it (`hunt`)
fn clear_way(d: f32, foes: impl Iterator<Item = (f32, f32, f32, Vec3)>, off: impl Fn(Vec3) -> f32) -> bool {
    // (no way comes nearer to a foe than its distance from the raider less the way's length; an elmo for the rounding)
    foes.filter(|f| f.0 > f.1 + f.2 && f.0 - d <= f.1 + f.2 + 1.0).all(|f| in_pack(off(f.3), f.1, f.2) <= 0.0)
}

/// Whether a set of hunters, the first `n` of `hunters`, is ours to lead: one of our own is in it. One that is all allies'
/// is led by the ally nearest to the raider, who weighs the same
fn with_ours(hunters: &[(i32, Vec3, &Def)], n: usize, ours: impl Fn(i32) -> bool) -> bool {
    n == 0 || hunters.iter().take(n).any(|p| ours(p.0))
}

/// What a hunt gives up at the posts it takes hunters from (`posts`: the post of each posted one): what each post was sent
/// to save, once a post however many of it go, and nothing of one sent against the same group (`group`), whose work the
/// hunt is
fn posts_left<'a>(
    posts: impl Iterator<Item = &'a (i32, Option<i32>)>,
    group: impl Fn(i32) -> bool,
    save: impl Fn(&(i32, Option<i32>)) -> f32,
) -> f32 {
    let left: BTreeSet<&(i32, Option<i32>)> = posts.filter(|k| !group(k.0)).collect();
    left.into_iter().map(save).sum()
}

/// Whether a paying defence goes out as a post of its own: not all of the body's `alive` are in it (`n`), hunters called off
/// are among those who may stand there (`pool`), or allies are `called`. Only what needs the whole body and nobody else is
/// the body's own order. A defence that needed all of ours and one ally's was the body's too: the ally was never told, and
/// ours went alone to the fight just forecast as too much for them (review 2026-12-27)
fn sent_as_post(n: usize, alive: usize, pool: usize, called: usize) -> bool {
    n < alive || pool > alive || called > 0
}

#[cfg(test)]
mod sent_as_post_tests {
    /// All of ours and an ally's go as one post; all of ours alone are the body's own order
    #[test]
    fn a_defence_with_an_ally_in_it_is_told_to_them() {
        assert!(super::sent_as_post(4, 4, 4, 1));
        assert!(!super::sent_as_post(4, 4, 4, 0));
        assert!(super::sent_as_post(3, 4, 4, 0));
    }
}

/// Our allies' fighters a post of ours can call (unit, kind, walk in s), nearest first: those in their team's body, in no
/// call of ours (`taken`), that are there before the raider has razed what the post saves (`t_kill`). `free` as
/// `team::free_of_allies` reads it; `walk` is asked only of the free ones, none for one that can't come or hurt the raider
fn called_to_post(
    free: &[(i32, i32, Vec3, i32)],
    taken: &BTreeSet<i32>,
    t_kill: f32,
    walk: impl Fn(i32, Vec3) -> Option<f32>,
) -> Vec<(i32, i32, f32)> {
    let can = free.iter().filter(|m| super::team::comes_free(m.3) && !taken.contains(&m.0));
    let mut near: Vec<(i32, i32, f32)> = can.filter_map(|m| walk(m.1, m.2).map(|t| (m.0, m.1, t))).filter(|x| x.2 < t_kill).collect();
    near.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
    near
}

/// The raiders a fighter of ours hunts for ourselves, those lent to an ally's hunt (`joined`) left out: a call of ours lasts
/// as long as its raider is among them. With the lent ones counted, two teams that had called each other's fighters on one
/// raider each kept its call for the other's units: 44 of T3's stood on Janus #22920 for up to 3 minutes of a hunt told to
/// take 23-43 s, 29 of them died, and T3's home fell with 1-4 units beside it (v1a123 f=40657-46147)
fn hunted_by_own(hunt: &BTreeMap<i32, i32>, joined: &BTreeMap<i32, i32>) -> BTreeSet<i32> {
    hunt.iter().filter(|(u, _)| !joined.contains_key(u)).map(|(_, &e)| e).collect()
}

/// Whether a unit an ally's hunt calls goes: it is still one of our army's, free of any hunt, raid or scouting trip, and we
/// hunt that raider with none of our own already
fn answers(ours: bool, away: bool, on_own_hunt: bool) -> bool {
    ours && !away && !on_own_hunt
}

/// The fewest of `top` hunters, nearest first, that win their fight; 0 when no size asked does. Asked of all of them, then
/// of half, a quarter and so on to the nearest one, and from the first size that wins halved down to the fewest.
/// More hunters are not always stronger: the meeting waits for the farthest of them, and every foe that can be there by
/// then is counted against them. Asking only all of them refused Grunt #7021 131 times as it walked alone across our side
/// (v1a102, 4v4, Salt Reef, 10:30-11:46), once as `no win with 39 of 39`
fn fewest_that_win(top: usize, wins: impl Fn(usize) -> bool) -> usize {
    let mut hi = top;
    while hi > 0 && !wins(hi) {
        hi /= 2;
    }
    let mut lo = 1;
    while lo < hi {
        let mid = (lo + hi) / 2;
        if wins(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    hi
}

/// What a party's count comes to at a field: (seconds to the end, our strength, theirs, worth lost to towers on the way, way,
/// the worth of theirs who come to hold it, `felled_worth`, and who of theirs is in the fight)
type Weighed = (f32, f32, f32, f32, Vec<Vec3>, f32, Vec<(i32, f32)>);

/// A radar dot `id` of theirs that stands still on the metal spot at `at`, read as their extractor there, as a seen one is
/// told: (id, place, what it draws of its spot's metal, value). The draw is the kind's own (`mex_x`): it was given times the
/// spot's metal, which the price multiplies in again, so one dot was priced at up to 1,649,303 (v1a201 f=28897)
fn dot_on_spot(id: i32, at: Vec3, mex_x: f32, mex_v: f32) -> (i32, Vec3, Option<f32>, f32) {
    (id, at, Some(mex_x), mex_v)
}

/// The mark of a goal on their Commander while it is out of sight: no unit's id and no guessed extractor's (those count
/// down from -1)
const HUNTED: i32 = i32::MIN;

/// `them` with one of kind `md` left out: the goal's target, when it fights itself
fn without(them: &[(i32, f32)], md: i32) -> Vec<(i32, f32)> {
    them.iter().map(|&(k, n)| (k, if k == md { (n - 1.0).max(0.0) } else { n })).collect()
}

/// What a call saves by being at the base `now` rather than `after` its goal, when it pays: the worth that falls (when, worth)
/// between the two, never above `most`, what those who hit us really take (`Hitters::takes`), is more than the call and the goal
/// left `cost`. What falls before it can be there is lost either way. The group itself is no gain: counted as dead with each call, 621
/// calls of v1a247 to v1a254 were told to kill 2,106,000 worth for 1,138,000 and killed 287,000 for 535,000
fn home_first(falls: &[(f32, f32)], now: f32, after: f32, most: f32, cost: f32) -> Option<f32> {
    let saved = falls.iter().filter(|x| x.0 > now && x.0 <= after).map(|x| x.1).sum::<f32>().min(most);
    (saved > cost).then_some(saved)
}

/// Those of theirs on the ground that hit a building of our side's (`team::building_hit`): when each did last, what they are worth together, and the worth they
/// shot off our buildings so far (a building's worth times the share of its health)
#[derive(Default)]
pub struct Hitters {
    pub last: BTreeMap<i32, i32>,
    worth: f32,
    took: f32,
}

impl Hitters {
    /// The one with id `e`, worth `worth`, shot `took` off a building of ours in frame `f`; `lives` says who is still known, so the list
    /// holds nobody longer than their list does
    pub fn hit(&mut self, e: i32, worth: f32, took: f32, f: i32, lives: impl Fn(i32) -> bool) {
        if self.last.insert(e, f).is_none() {
            self.worth += worth;
            self.last.retain(|&k, _| lives(k));
        }
        self.took += took;
    }

    /// What a worth of those who hit us takes of ours, over this game. By all who ever came (`raze_rate`) it is an average no attack is
    /// like: most take nothing, and a tenth of the calls held 72 to 86 % of what fell; held against it alone nobody was called, and
    /// attackers worth 1,000 to 1,700 metal took 5,900 with 8,800 of ours near (v1a255, 19:10). Nothing before the first hit
    pub fn takes(&self) -> f32 {
        if self.worth > 0.0 { self.took / self.worth } else { 0.0 }
    }
}

/// The wave that starts a fight, of those `coming` (seconds, kind, how many; soonest first): the first to arrive until together
/// they win it (`fight`: how long it then lasts, None while they lose it), and those who arrive while it lasts. Told are the wave,
/// how many of `coming` it reached, and when it can start: None where all of them together lose it
#[allow(clippy::type_complexity)]
fn wave_of(coming: &[(f32, i32, f32)], fight: &dyn Fn(&[(i32, f32)], f32) -> Option<f32>) -> (Vec<(i32, f32)>, usize, Option<f32>) {
    let mut wave: Vec<(i32, f32)> = Vec::new();
    let (mut ends, mut begins, mut reached) = (None::<f32>, None::<f32>, 0);
    for &(t, kind, n) in coming {
        if ends.is_some_and(|e| t > e) {
            break;
        }
        reached += 1;
        // kept by kind: the fight is asked again at every one who comes, and a fight lost to the last of a thousand was asked with a list a
        // thousand long (v1a274 60:00-97:00: 145 to 250 ms for each look at the fights, half the time the hunts took)
        match wave.iter_mut().find(|w| w.0 == kind) {
            Some(w) => w.1 += n,
            None => wave.push((kind, n)),
        }
        if let Some(lasts) = fight(&wave, t) {
            ends = Some(t + lasts);
            begins.get_or_insert(t);
        }
    }
    (wave, reached, begins)
}

/// How long a fight begun in `at` seconds lasts with those of theirs who reach it before it is over (`late`: their seconds to it, soonest
/// first; `fight`: how long it lasts with so many of them, None where we lose it). Theirs come to a fight as ours do: counted as only those
/// whose fire covered the place already, a call in v1a271 at 34:00 to 36:00 reckoned with 6 where 36 stood within 1,200, and 3 of 30
/// such fights came out ahead for us
fn with_latecomers(late: &[f32], at: f32, fight: &dyn Fn(usize) -> Option<f32>) -> Option<f32> {
    let by = |secs: f32| late.iter().take_while(|&&t| t <= secs).count();
    let mut n = by(at);
    loop {
        let lasts = fight(n)?;
        let more = by(at + lasts);
        if more <= n {
            return Some(lasts);
        }
        n = more;
    }
}

/// Who of those near a fight that is on goes into it (`into_fights`): how many of `coming` (seconds, kind, how many; soonest first), the
/// seconds until it is won, and what their time is worth elsewhere (`rate`, a kind's a second). None where all of them lose it, or where that
/// time is worth more than the foes' `worth`
fn who_goes_in(
    coming: &[(f32, i32, f32)],
    worth: f32,
    rate: &dyn Fn(i32) -> f32,
    fight: &dyn Fn(&[(i32, f32)], f32) -> Option<f32>,
) -> Option<(usize, f32, f32)> {
    let (wave, reached, begins) = wave_of(coming, fight);
    let lasts = fight(&wave, coming.get(reached.wrapping_sub(1))?.0)?;
    let price = coming[..reached].iter().map(|c| c.2 * (c.0 + lasts) * rate(c.1)).sum();
    (price <= worth).then_some((reached, begins? + lasts, price))
}

/// The wave of `ours` that starts a fight (`wave_of`), or, where all of ours together lose it, the one with the allies who
/// `come` to it as well (asked only then); how many of ours it reached, and how many allies were counted. Where all lose it
/// together too, the wave is ours alone
#[allow(clippy::type_complexity)]
fn joint_wave(
    ours: &[(f32, i32, f32)],
    come: impl FnOnce() -> Vec<(f32, i32, f32)>,
    fight: &dyn Fn(&[(i32, f32)], f32) -> Option<f32>,
) -> ((Vec<(i32, f32)>, usize, Option<f32>), f32) {
    let alone = wave_of(ours, fight);
    if alone.2.is_some() {
        return (alone, 0.0);
    }
    let mut all = come();
    let mates = all.iter().map(|x| x.2).sum();
    all.extend_from_slice(ours);
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let joint = wave_of(&all, fight);
    if joint.2.is_none() {
        return (alone, mates);
    }
    ((joint.0, alone.1, joint.2), mates)
}

/// Of the fighters that stand somewhere (kind, count), those beyond the ones `told` (a kind each): an ally's without an
/// order, or a human ally's, who tells no orders. Nobody is counted twice
fn beyond(stand: &[(i32, f32)], told: impl Iterator<Item = i32>) -> Vec<(i32, f32)> {
    let mut left: BTreeMap<i32, f32> = BTreeMap::new();
    for &(k, n) in stand {
        *left.entry(k).or_default() += n;
    }
    for k in told {
        left.entry(k).and_modify(|n| *n -= 1.0);
    }
    left.into_iter().filter(|x| x.1 > 0.0).collect()
}

/// The share of its metal a side of strength `a` loses in a fight it wins against `b`; all of it where it doesn't
fn even_loss(a: f32, b: f32) -> f32 {
    if a > b { 1.0 - (1.0 - (b / a).powi(2)).sqrt() } else { 1.0 }
}

/// `party` (id, place, kind) in the order a base at `at` asks them: those whose way to it is under no gun (`met`) first, and the
/// nearest first among each; and how many have a clear way
fn clear_first(party: Vec<(i32, Vec3, i32)>, at: Vec3, met: impl Fn((Vec3, Vec3)) -> bool) -> (Vec<(i32, Vec3, i32)>, usize) {
    // along: straight, as the legs of a goal's party are
    let mut asked: Vec<(bool, f32, (i32, Vec3, i32))> = party.into_iter().map(|m| (met((m.1, at)), m.1.d2(&at), m)).collect();
    asked.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.0.cmp(&b.2.0)));
    let clear = asked.iter().filter(|m| !m.0).count();
    (asked.into_iter().map(|m| m.2).collect(), clear)
}

/// The first of `party` (id, place, kind; in the order they are asked) that a base calls: at least the fewest that win by `wins`, and
/// as many more as lower what the call costs (`cost`), as a hunt picks its hunters (`hunters_sent`); none where all of them
/// lose. Called home whole, 131 fighters turned back for 10 foes (v1a219 replayed, 24:22). The fewest alone is an even fight,
/// which costs most of them: 243 of v1a222's 347 calls sent three or fewer, and 796 of the 1,214 sent were dead 90 s on
fn first_worth_most(party: &[(i32, Vec3, i32)], clear: usize, wins: impl Fn(&[(i32, Vec3, i32)]) -> bool, cost: impl Fn(&[(i32, Vec3, i32)]) -> f32) -> Vec<i32> {
    // (the `clear` ones alone, else all: halved from all of them the search steps over the size without a tower's fire)
    let of = |top: usize| Some((fewest_that_win(top, |k| wins(&party[..k])), top)).filter(|x| x.0 > 0);
    let n = of(clear).or_else(|| of(party.len())).map_or(0, |(want, top)| hunters_sent(want, top, |k| -cost(&party[..k])));
    party[..n].iter().map(|m| m.0).collect()
}

/// A base's call: as the log tells it, the units called, and the group they go against: one of it, where, and its guns' reach
struct HomeCall {
    said: String,
    called: Vec<i32>,
    foe: i32,
    at: Vec3,
    reach: f32,
    /// the frame the slowest of the called is there by
    until: i32,
}

/// Fighters ordered to a base of our side (`home_send`), ours and allies': against the group about `foe` at `at`, `reach` wide
pub struct Home {
    pub foe: i32,
    pub at: Vec3,
    pub reach: f32,
    pub until: i32,
    pub us: BTreeSet<i32>,
}

/// What of `behind` a group of theirs worth `group` takes once past our line: all of it at the most, and no more than such a worth
/// took of ours so far this game (`rate`, `raze_rate`). Read as all of it, a Pit Bull was weighed by the 323,050 that lay behind it,
/// while our whole side lost some 5,000 metal of buildings in five minutes: heavy towers went from 30,000 metal to 107,000 from
/// 48:00 to 57:00 of v1a228, our army being over twice theirs, and our Bulls had gone from 44 to 24
pub(super) fn razable(behind: f32, rate: f32, group: f32) -> f32 {
    behind.min(rate * group)
}

/// What their side can make: what the labs we know make (their player, the kinds), and all of tier 1 while one of `theirs`, the
/// players still alive, has no lab known. One player's lab says nothing of another's: T6's Aircraft Plant, the only one seen in
/// v1a227 from 2:44 to 17:05, read as four players who fly and nothing else
fn made_by_them(labs: &[(i32, &[i32])], theirs: &[i32], t1: &[i32]) -> Vec<i32> {
    let mut made: Vec<i32> = labs.iter().flat_map(|l| l.1.iter().copied()).collect();
    if labs.is_empty() || theirs.iter().any(|t| !labs.iter().any(|l| l.0 == *t)) {
        made.extend(t1);
    }
    made.sort_unstable();
    made.dedup();
    made
}

/// Whether a call is held for the one it follows though that one is not on our ground: while those called are still due there
/// (`until`) and it lives (`seen`: whether we see it now, None when dead), in sight or not. Our ground ends halfway to their nearest
/// building, so a building that falls moves it past the group: 196 of the 312 calls of v1a226 replayed ended on "off our ground"
/// before anyone was due, and in 327 of the 400 played theirs still stood within 700 while 4,206 fighters were sent off again
fn awaited(frame: i32, until: i32, seen: Option<bool>) -> bool {
    frame < until && seen.is_some()
}

/// Whom of a group of theirs, and where, those called to a base go for next, `seen` being theirs on our ground: the same one
/// while it is there, else the nearest within `reach` of the place, else the place itself while the one followed only `hides` (off
/// our ground or out of sight, and they are not due there yet: `awaited`), else none (the call is over). The place stays until the one
/// followed has left its reach: moved at every step of it, each step would be an order to everybody
fn follows(foe: i32, at: Vec3, reach: f32, seen: &[(i32, Vec3)], hides: bool) -> Option<(i32, Vec3)> {
    let near = || seen.iter().filter(|s| s.1.d2(&at) <= reach).min_by(|a, b| a.1.d2(&at).total_cmp(&b.1.d2(&at)).then(a.0.cmp(&b.0)));
    match seen.iter().find(|s| s.0 == foe).or_else(near) {
        Some(s) => Some((s.0, if s.1.d2(&at) <= reach { at } else { s.1 })),
        None => hides.then_some((foe, at)),
    }
}

/// Whether a fighter of ours at `from` with guns of `reach` is at hand against a group at `at`: it reaches it now, or is `called` there.
/// Counted by the seconds its own order needs, help that came after the raze kept help away (v1a255, 19:23)
fn at_hand(from: Vec3, at: Vec3, reach: f32, called: bool) -> bool {
    called || from.d2(&at) <= reach
}

/// Whether a group with guns of `reach.0` walking `reach.1` a second gets to one of our buildings `off` away within `now` seconds, so that the
/// building takes part of its fire. A Basilica doesn't: five of them held 39,260 metal of theirs "with those at hand" at 50:14 of v1a256, and
/// at 16 of 45 such answers of v1a258 no moving unit of ours had the attackers in range
fn meets(off: f32, reach: (f32, f32), now: f32) -> bool {
    // along: the straight way, a bound: what they get to at the soonest
    off <= reach.0 + reach.1 * now.max(0.0)
}

#[cfg(test)]
mod home_first_tests {
    use super::*;

    /// v1a256 50:14: a Basilica 4,000 off takes no hit for the base while help walks 30 s, so with it alone nobody holds it. The opposite: a
    /// Bulwark 700 off is walked up to and does
    #[test]
    fn a_gun_out_of_their_way_takes_none_of_their_fire() {
        assert!(!meets(4000.0, (450.0, 40.0), 30.0));
        assert!(meets(700.0, (450.0, 40.0), 30.0));
        assert_eq!(Force { dps: 300.0, hp: 0.0 }.strength(), 0.0);
    }

    /// v1a255 19:23: fighters 1,500 off whose order ends at the base, 81 s away, are not at hand, so they can be called to it; the
    /// opposite: one whose guns reach the group is, and one called already is, so nobody calls a second force
    #[test]
    fn only_who_reaches_them_or_was_called_is_at_hand() {
        let (base, off) = (Vec3::new(577.0, 0.0, 5099.0), Vec3::new(2077.0, 0.0, 5099.0));
        assert!(!at_hand(off, base, 300.0, false));
        assert!(at_hand(off, base, 300.0, true) && at_hand(Vec3::new(800.0, 0.0, 5099.0), base, 300.0, false));
    }

    /// v1a228 51:46: an army worth 60,000 whose like took a tenth of its worth so far doesn't flatten 323,050 behind a line; one that
    /// razes in earnest is still met for all it takes, a small base is lost whole, and before any came all of it is at stake
    #[test]
    fn an_army_takes_what_its_like_took() {
        assert_eq!(razable(323_050.0, 0.1, 60_000.0), 6_000.0);
        assert_eq!(razable(323_050.0, 4.0, 60_000.0), 240_000.0);
        assert_eq!(razable(2_000.0, 0.1, 60_000.0), 2_000.0);
        assert_eq!(razable(323_050.0, f32::INFINITY, 60_000.0), 323_050.0);
    }

    /// v1a227: one Aircraft Plant seen of four players leaves the others' tier 1 to be expected; seen of each player still alive, or
    /// of the only one, what the labs make is all there is
    #[test]
    fn one_lab_seen_is_not_the_whole_side() {
        let (t1, air, cars) = ([1, 2, 3, 4], [3, 9], [2]);
        assert_eq!(made_by_them(&[(6, &air)], &[4, 5, 6, 7], &t1), vec![1, 2, 3, 4, 9]);
        assert_eq!(made_by_them(&[(6, &air)], &[6], &t1), vec![3, 9]);
        assert_eq!(made_by_them(&[(4, &cars), (6, &air)], &[4, 6], &t1), vec![2, 3, 9]);
        assert_eq!(made_by_them(&[], &[4, 5], &t1), t1.to_vec());
    }

    /// v1a226: the raider in sight steps past the edge of our ground, 10 s into a walk of 99: the call holds till they are due, and
    /// no longer; and one dead is waited for by nobody
    #[test]
    fn a_call_holds_until_its_fighters_are_due() {
        let at = Vec3::new(1000.0, 0.0, 1000.0);
        let held = |frame, seen| follows(7, at, 230.0, &[], awaited(frame, 3000, seen));
        assert_eq!(held(300, Some(true)), Some((7, at)));
        assert_eq!(held(300, Some(false)), Some((7, at)));
        assert_eq!(held(3000, Some(true)), None);
        assert_eq!(held(300, None), None);
    }

    /// v1a226 28:05: three foes worth 400 would raze a base of 150,000 by the raze alone, and called 66 fighters over 99 s. What such
    /// foes took so far bounds it (half their worth), and a call that costs more than that isn't made, their own worth is no gain. A few
    /// near ones still go, and a group that razes in earnest still calls many
    #[test]
    fn a_call_that_costs_more_than_it_saves_is_not_made() {
        let base = [(60.0, 50_000.0), (300.0, 100_000.0)];
        let foes = 400.0;
        assert_eq!(home_first(&base, 40.0, f32::INFINITY, 0.5 * foes, 3000.0), None);
        assert_eq!(home_first(&base, 40.0, f32::INFINITY, 0.5 * foes, 300.0), None);
        assert_eq!(home_first(&base, 40.0, f32::INFINITY, 0.5 * foes, 100.0), Some(200.0));
        assert_eq!(home_first(&base, 40.0, f32::INFINITY, 4.0 * 8000.0, 20_000.0), Some(32_000.0));
    }

    /// v1a255 19:10: attackers worth 1,500 raze a base while others that hit nothing walk about: what a call saves is told by those who
    /// hit. Nobody has hit us: nothing to save. One hitting twice is counted once, and one dead leaves the list, its record stays
    #[test]
    fn those_who_hit_tell_what_a_call_saves() {
        let mut h = Hitters::default();
        assert_eq!(h.takes(), 0.0);
        h.hit(7, 1000.0, 1500.0, 30, |_| true);
        h.hit(7, 1000.0, 1500.0, 60, |_| true);
        assert_eq!((h.takes(), h.last[&7]), (3.0, 60));
        h.hit(8, 500.0, 0.0, 90, |e| e != 7);
        assert_eq!((h.takes(), h.last.len()), (2.0, 1));
    }

    /// v1a222: a base called its nearest fighters past towers. The near one behind a tower is asked after the far one with a clear
    /// way, and goes only where the fight with that tower in it is won; with no tower the nearest is asked first
    #[test]
    fn those_with_a_clear_way_are_called_first() {
        let at = Vec3::new(0.0, 0.0, 0.0);
        let party = vec![(1, Vec3::new(500.0, 0.0, 0.0), 7), (2, Vec3::new(0.0, 0.0, 900.0), 7), (3, Vec3::new(0.0, 0.0, 700.0), 7)];
        let tower = |leg: (Vec3, Vec3)| leg.0.x > 0.0;
        let ids = |v: &[(i32, Vec3, i32)]| v.iter().map(|m| m.0).collect::<Vec<_>>();
        assert_eq!(ids(&clear_first(party.clone(), at, tower).0), [3, 2, 1]);
        assert_eq!(ids(&clear_first(party.clone(), at, |_| false).0), [1, 3, 2]);
        // one foe at the base, the tower as strong as five: the one behind it is left where it is, or goes with enough
        let foes = |k: &[(i32, Vec3, i32)]| 1.0 + 5.0 * k.iter().any(|m| tower((m.1, at))) as i32 as f32;
        let call = |p: Vec<(i32, Vec3, i32)>| {
            let (p, clear) = clear_first(p, at, tower);
            first_worth_most(&p, clear, |k| k.len() as f32 > foes(k), |k| k.len() as f32 * 100.0 * even_loss(k.len() as f32, foes(k)))
        };
        assert_eq!(call(party), [3, 2]);
        let many: Vec<(i32, Vec3, i32)> = (0..20).map(|i| (i, Vec3::new(500.0, 0.0, 0.0), 7)).collect();
        assert!(call(many).len() > 6);
    }

    /// Two foes at a base call neither the two of 20 that just win, an even fight, nor all 20: as many as lower the loss by more
    /// than their time costs. One that takes all calls all, and one that beats them all calls nobody
    #[test]
    fn a_base_calls_enough_and_not_everybody() {
        let party: Vec<(i32, Vec3, i32)> = (0..20).map(|i| (i, Vec3::new(100.0 * i as f32, 0.0, 0.0), 7)).collect();
        type Some<'a> = &'a [(i32, Vec3, i32)];
        // 100 of metal each, foes as strong as 1.9 of them, 2 of metal a fighter for its time
        let cost = |foes: f32, time: f32| move |k: Some| k.len() as f32 * (100.0 * even_loss(k.len() as f32, foes) + time);
        let got = first_worth_most(&party, 20, |k| k.len() >= 2, cost(1.9, 2.0));
        assert_eq!(got[..2], [0, 1]);
        assert!((4..15).contains(&got.len()), "{}", got.len());
        // their time dear, the fewest go
        assert_eq!(first_worth_most(&party, 20, |k| k.len() >= 2, cost(1.0, 500.0)).len(), 2);
        assert_eq!(first_worth_most(&party, 20, |k| k.len() >= 20, cost(19.0, 2.0)).len(), 20);
        assert!(first_worth_most(&party, 20, |_| false, cost(1.9, 2.0)).is_empty());
    }

    /// Those called to a base stay at the place while the group is about it, go after it when it moves on over our ground, take
    /// the next of it when the first falls, and are done when it is gone
    #[test]
    fn a_base_call_follows_its_group_until_it_is_gone() {
        let p = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        assert_eq!(follows(1, p(0.0), 400.0, &[(1, p(300.0))], false), Some((1, p(0.0))));
        assert_eq!(follows(1, p(0.0), 400.0, &[(1, p(900.0)), (2, p(100.0))], false), Some((1, p(900.0))));
        assert_eq!(follows(1, p(0.0), 400.0, &[(3, p(350.0)), (2, p(100.0))], false), Some((2, p(0.0))));
        assert_eq!(follows(1, p(0.0), 400.0, &[(2, p(900.0))], false), None);
        // out of sight a moment, it is still gone for
        assert_eq!(follows(1, p(0.0), 400.0, &[], true), Some((1, p(0.0))));
    }

    /// Sixteen of ours that lose alone start with the allies who win it with them, when those arrive (v1a207 25:13), and
    /// where we win alone nobody waits for an ally farther off
    #[test]
    fn a_wave_starts_with_the_allies_who_win_it() {
        // thirty win it, in 5 s
        let fight = |w: &[(i32, f32)], _: f32| (w.iter().map(|x| x.1).sum::<f32>() >= 30.0).then_some(5.0);
        let ours: Vec<(f32, i32, f32)> = (0..16).map(|i| (i as f32, 1, 1.0)).collect();
        let ((wave, _, begins), _) = joint_wave(&ours, || vec![(20.0, 2, 20.0), (300.0, 2, 9.0)], &fight);
        assert_eq!(begins, Some(20.0));
        assert_eq!(wave.iter().map(|x| x.1).sum::<f32>(), 36.0);
        // too few allies change nothing
        assert_eq!(joint_wave(&ours, || vec![(20.0, 2, 3.0)], &fight).0 .2, None);
        // the opposite: forty of ours, the thirtieth there at 29 s, start then
        let many: Vec<(f32, i32, f32)> = (0..40).map(|i| (i as f32, 1, 1.0)).collect();
        let ((_, _, begins), mates) = joint_wave(&many, || vec![(0.0, 2, 20.0)], &fight);
        assert_eq!((begins, mates), (Some(29.0), 0.0));
    }

    /// A wave is weighed against the foes headed to where it fights: a hundred nearer to another place of ours don't keep
    /// it waiting, however long its last one walks (v1a207 20:03: 33 of 34 waited 169 s). The opposite: headed here, they do
    #[test]
    fn a_wave_waits_only_for_foes_headed_there() {
        use crate::brain::line::{gets_to, headed, Foe};
        let at = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        let (here, places) = (at(0.0), [at(0.0), at(5000.0)]);
        let foe = |x: f32| Foe { pos: at(x), gone: 0.0, range: 300.0, speed: 60.0 };
        // thirty of ours, the last there at 300 s: they beat the near ones at 90 s, when all of theirs have reached either place
        let ours: Vec<(f32, i32, f32)> = (0..30).map(|i| (10.0 * (i + 1) as f32, 1, 1.0)).collect();
        let begins = |foes: &[Foe]| {
            let fight = |w: &[(i32, f32)], t: f32| {
                let there = foes.iter().filter(|e| headed(here, &places, e) && gets_to(here, e, t)).count();
                (w.iter().map(|x| x.1).sum::<f32>() > there as f32).then_some(5.0)
            };
            joint_wave(&ours, Vec::new, &fight).0 .2
        };
        let near: Vec<Foe> = (0..8).map(|_| foe(500.0)).collect();
        let others: Vec<Foe> = near.iter().map(|e| foe(e.pos.x)).chain((0..100).map(|_| foe(4000.0))).collect();
        assert_eq!(begins(&others), begins(&near));
        assert!(begins(&others).is_some());
        let push: Vec<Foe> = (0..100).map(|_| foe(500.0)).collect();
        assert_eq!(begins(&push), None);
    }

    /// An ally's five Pawns in reach, all told, are five and not ten (v1a207: `near` held them twice), and the opposite:
    /// those who told no order still count
    #[test]
    fn an_ally_in_reach_is_counted_once() {
        assert!(beyond(&[(1, 3.0), (1, 2.0)], [1, 1, 1, 1, 1].into_iter()).is_empty());
        assert_eq!(beyond(&[(1, 5.0), (2, 4.0)], [1, 1].into_iter()), vec![(1, 3.0), (2, 4.0)]);
        assert_eq!(beyond(&[(2, 4.0)], [1].into_iter()), vec![(2, 4.0)]);
    }

    /// A base falling while the goal is far away calls the party home (v1a205 11:30: two bases fell, the goal went on)
    #[test]
    fn a_falling_base_calls_the_party_home() {
        let falls = [(20.0, 300.0), (60.0, 800.0), (120.0, 900.0), (400.0, 5000.0)];
        assert_eq!(home_first(&falls, 40.0, 200.0, f32::INFINITY, 600.0), Some(1700.0));
    }

    /// The opposite case: a raider that razes little before the goal is done, or a base that is lost before the party can
    /// be there, doesn't end a goal about to pay
    #[test]
    fn a_slow_raider_or_a_lost_base_ends_no_goal() {
        assert_eq!(home_first(&[(50.0, 100.0), (300.0, 2000.0)], 40.0, 90.0, f32::INFINITY, 600.0), None);
        assert_eq!(home_first(&[(10.0, 4000.0)], 40.0, 200.0, f32::INFINITY, 600.0), None);
    }

    /// The labs build for the target the attack can't take: a unit that turns its fight is worth most of it, one that changes
    /// nothing is worth nothing, and once we outweigh it many times over one more is worth next to nothing
    #[test]
    fn a_siege_is_worth_what_brings_it_nearer() {
        let v = |ours, theirs| siege_worth(10_000.0, ours, theirs);
        assert!(v((1000.0, 3000.0), (2000.0, 2000.0)) > 4000.0);
        assert_eq!(v((1000.0, 1000.0), (2000.0, 2000.0)), 0.0);
        assert!(v((20_000.0, 21_000.0), (2000.0, 2000.0)) < 20.0);
        assert_eq!(v((1000.0, 1100.0), (1000.0, 2000.0)), 0.0);
    }

    /// A party's wait has an end: one member with no way to the leg sets none, and with the time over whoever stands short of
    /// it is not sent there again. Before that it is, and one that has a way is waited for (v1a210: 13 and 27 minutes)
    #[test]
    fn a_party_waits_no_longer_than_its_slowest_walk() {
        assert_eq!(longest_walk([12.0, f32::MAX, 30.0, f32::INFINITY].into_iter()), 30.0);
        assert_eq!(longest_walk([f32::MAX].into_iter()), 0.0);
        assert!(told_again(true, true, false) && told_again(true, false, true) && !told_again(true, true, true));
        assert!(!told_again(false, true, false) && !told_again(false, false, false));
    }

    /// The attack out: its own are away and known by the place they go to, its allies are called, and what it is out for is
    /// weighed no second time. A building nobody is sent at still is, and one lost leaves the party
    #[test]
    fn the_attack_out_holds_its_fighters_and_its_goal() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let goal = Party {
            raid: [(1, at(100.0)), (2, at(100.0))].into(),
            raid_prey: Some(31),
            raid_field: [(32, at(100.0), 9.0)].into(),
            raid_allies: [(70, (5, at(0.0)))].into(),
            ..Default::default()
        };
        let mut army = Army { goal, ..Default::default() };
        assert!(army.away(&1) && !army.away(&3));
        assert_eq!((army.goal_at(1), army.goal_at(3)), (Some(at(100.0)), None));
        assert_eq!(army.calls().chunks(6).map(|c| c[0] as i32).collect::<Vec<_>>(), vec![70]);
        let led: BTreeSet<i32> = [goal_mark(51)].into();
        let aimed = |id: i32| is_aimed(army.goals(), &led, id);
        assert!([31, 32, 51].into_iter().all(aimed) && !aimed(61));
        army.leave(2);
        assert!(army.goal_at(2).is_none() && army.goal_at(1).is_some());
    }

    /// An escort standing with no order is asked once, not every 10 frames (v1a210 minute 47: 180 times each); one that came
    /// back to the army, went to another part or is in a fight it joined is looked at
    #[test]
    fn a_unit_standing_under_another_part_is_asked_once() {
        assert!(still_theirs(Some("escort"), "escort", false));
        assert!(!still_theirs(None, "escort", false));
        assert!(!still_theirs(Some("escort"), "army", false));
        assert!(!still_theirs(Some("escort"), "raid", false));
        assert!(!still_theirs(Some("micro"), "micro", true));
    }

    /// A Juno reaches everything and harms no building: what it reaches stays a goal (v1a210: T2 had none left from 32:39 to
    /// the end, 29 s after its Juno stood). What our army kills before a party could come is still none (v1a44: 11 parties
    /// in a minute sent to buildings already dying), and what it only scratches is one
    #[test]
    fn a_target_only_a_juno_reaches_stays_a_goal() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let dps = |kind: i32| if kind == 1 { 0.0 } else { 100.0 };
        let juno = (at(0.0), 32000.0, 1);
        let tank = (at(5800.0), 400.0, 2);
        assert!(!falls_first(at(6000.0), 3000.0, 120.0, &[juno], dps));
        assert!(falls_first(at(6000.0), 3000.0, 120.0, &[juno, tank], dps));
        assert!(!falls_first(at(6000.0), 30000.0, 120.0, &[juno, tank], dps));
        assert!(!falls_first(at(7000.0), 3000.0, 120.0, &[juno, tank], dps));
    }

    /// Each front is charged for its own units only: an ally's for the ally lent (until v1a210 only ours was, so an ally's
    /// front could be emptied for nothing), and none for a unit that holds no front, however far it goes
    #[test]
    fn a_goal_takes_from_the_front_its_units_hold() {
        let ours = ((1.0, 1.0, 0.0, 0.0), vec![(1, 5), (2, 6)]);
        let ally = ((1.0, 1.0, 0.0, 0.0), vec![(3, 5), (4, 7)]);
        assert_eq!((taken_from(&ours, &[2, 4, 9]), taken_from(&ally, &[2, 4, 9])), (vec![6], vec![7]));
        assert!(taken_from(&ours, &[9]).is_empty());
        // v1a209 29:00: 131 fighters that held no front, for a field worth 22949 at a loss of 9677. Charged 18225 for their
        // time away they were refused. Taken from fronts that lose more than the goal gains, they stay
        let (fronts, lost) = ([ours, ally], |i: usize, gone: &[i32]| gone.len() as f32 * [6000.0, 8000.0][i]);
        let pays = |ids: &[i32]| goal_pays(true, 22949.0, 9677.0, fronts_lost(&fronts, ids, lost), 256.0) > 0.0;
        assert!(pays(&(10..141).collect::<Vec<_>>()) && pays(&[2]) && pays(&[4]));
        assert!(!pays(&[2, 4]));
    }

    /// The Commander a goal is for isn't counted again among what falls on the way
    #[test]
    fn the_target_is_not_paid_twice() {
        assert_eq!(without(&[(1, 1.0), (2, 3.0)], 1), vec![(1, 0.0), (2, 3.0)]);
        assert_eq!(without(&[(2, 3.0)], 1), vec![(2, 3.0)]);
    }
}

/// What killing `them` is worth (def, how many of it come): the `value` of each kind by its count
fn felled_worth(them: &[(i32, f32)], value: impl Fn(i32) -> f32) -> f32 {
    them.iter().map(|&(d, n)| n * value(d)).sum()
}

/// What the enemy builds with (`Brain::their_bp`): all their build power, one constructor's, and that one's speed
#[derive(Clone, Copy)]
pub(crate) struct TheirBuild {
    pub all: f32,
    pub one: f32,
    pub speed: f32,
}

/// The seconds a razed building stays gone, at most the horizon `h`: until it is paid (`paid`), or until a constructor has walked
/// there (`way`) and built it (`build`), whichever is later
fn gone_for(paid: f32, way: f32, build: f32, h: f32) -> f32 {
    paid.max(way + build).min(h)
}

#[cfg(test)]
mod gone_tests {
    use super::gone_for;

    /// A Construction Turret paid in a second is gone until it is built again, a dear one until it is paid, and neither past the
    /// horizon
    #[test]
    fn a_building_is_gone_until_it_stands_again() {
        assert_eq!(gone_for(0.6, 40.0, 66.0, 900.0), 106.0);
        assert_eq!(gone_for(300.0, 40.0, 66.0, 900.0), 300.0);
        assert_eq!(gone_for(0.6, 40.0, 4000.0, 900.0), 900.0);
    }
}

/// When each of a party sets off at frame `f`, by its walk in seconds to its place at the next stop: so that it comes there with the last
/// one. The last itself, and one with no way there, leave at once and aren't in it. Each at its own speed from the same moment, v1a228's
/// parties of 46 to 168 a second came strung out and had 0.2 of the metal that stood against them, told 1.7 to 1
fn sets_off(f: i32, walks: &[(i32, f32)]) -> BTreeMap<i32, i32> {
    let last = longest_walk(walks.iter().map(|w| w.1));
    walks.iter().map(|w| (w.0, f.saturating_add(((last - w.1) * FPS) as i32))).filter(|w| w.1 > f).collect()
}

/// Whether those of a party that are at the stop (`here` of its worth `all`) go on without the rest, who come in `rest` seconds: they win alone,
/// and what they lose more than all of them together would (the square law) is less than what the party's time until then is worth (`odds`: our
/// strength, theirs, worth a second). A side's strength goes with its number. Waited for to the last one, 282 units of four players, 40,285 strong
/// against 10,691, stood 2,700 short of their goal from 27:30 to 29:35 with nine in ten of them there, and never went (v1a273 25:30; owner,
/// 2027-01-02: "you aolso need to learn to turn pressure into continous pressure advantage")
fn enough_there(here: f32, all: f32, (us, them, per_s): (f32, f32, f32), rest: f32) -> bool {
    let strong = us * here / all.max(f32::EPSILON);
    if strong <= them || here >= all {
        return strong > them && all > 0.0;
    }
    let lost = |worth: f32, strong: f32| worth * (1.0 - (1.0 - (them / strong).powi(2)).max(0.0).sqrt());
    lost(here, strong) - lost(all, us) < per_s.max(0.0) * rest.max(0.0)
}

#[cfg(test)]
mod enough_there_tests {
    use super::enough_there;

    /// v1a273 27:30-29:35: nine in ten of 282 stood for the last ones, four times as strong as what was ahead
    #[test]
    fn a_strong_party_goes_without_its_last_ones() {
        assert!(enough_there(63_000.0, 70_000.0, (40_285.0, 10_691.0, 11.7), 60.0));
        // two seconds more for the last ones are well spent
        assert!(!enough_there(63_000.0, 70_000.0, (40_285.0, 10_691.0, 11.7), 2.0));
    }

    /// The opposite: in an even fight every one counts (sim es_rf 15:54: 14,331 against 14,275), and a part that loses alone never goes
    #[test]
    fn an_even_fight_waits_for_everyone() {
        assert!(!enough_there(27_000.0, 30_000.0, (14_331.0, 14_275.0, 11.7), 60.0));
        assert!(!enough_there(7_000.0, 70_000.0, (40_285.0, 10_691.0, 11.7), 600.0));
    }
}

/// Whether one with `rest` seconds still to walk, the `span` it was given over, is waited for that much longer: it has come at least half
/// its way. One held up is not (a stuck Tick held T3's 22 fighters for 27 minutes, v1a210), and as each wait is at most half of the one
/// before, they are never over twice the first
fn still_comes(rest: f32, span: f32) -> bool {
    rest <= span / 2.0
}

/// Each kind of ours' part of a kill, by the damage `on` it landed on a foe of `health`. What we didn't land an ally or the foe's own
/// side did: we are told only our own units' hits. Shared among ours alone, each of four players booked the whole of a kill they made
/// together, against its own losses: v1a230's Satyrs read 1.38 destroyed for each metal lost where 0.20 is true, every kind of ours
/// read about 1 (`did`), and the labs made what died (`tools/kind_close.py`: the kind told as better was better in half the pairs)
pub(super) fn kill_shares(on: &[(i32, f32)], health: f32) -> Vec<(i32, f32)> {
    // (one that was mended took more than its health: the parts are of all that landed then)
    let all = on.iter().map(|x| x.1).sum::<f32>().max(health).max(f32::EPSILON);
    on.iter().map(|&(k, hp)| (k, hp / all)).collect()
}

/// What a kind destroyed for each metal it lost against what they `field` (their kind, metal), over what all our fighters did together
/// (`all`: destroyed, lost). `own` is its record with each of their kinds it can hit, `stray` what it lost to those it can't, a cost of
/// each pairing by the metal they field. One unit of it (`one`) is taken as known: in all at the
/// army's rate, in each pairing at what the kind did in all. So a kind not fielded yet reads 1, one unit's outcome moves it by half,
/// and hundreds make it what they did. The pairings count by the metal they field of each, in log, where twice and half cancel
/// - what still stands of the kind (`up`, in metal) has not had its whole fight: it is taken at the army's rate. By the lost alone a
/// kind just made, its kills in and its losses to come, read as a wonder and was ordered again: Sheldons at `did=14.70` and 10.02, and
/// of 224 picks with a Mammoth or a Tzar on offer none was taken (v1a272, v1a273 15:00-32:00), though the heavy was worth more for its
/// cost in the fight, the raid and the siege. Over 9 real 4v4s records over 2 told 3.11 and came to 1.05; with this the kinds rank as
/// before (0.57 for 0.56) and such a record misses by 1.35 times for 2.67 (`record_base.py`)
fn trade_rel(own: &[(i32, f32, f32)], stray: f32, up: f32, all: (f32, f32), one: f32, field: &[(i32, f32)]) -> f32 {
    let one = one.max(f32::EPSILON);
    let army = (all.0 + one) / (all.1 + one);
    // one unit at the rate `known`, `up` of it standing
    let rate = |took: f32, lost: f32, up: f32, known: f32| (took + known * one + army * up) / (lost + one + up);
    let sum = own.iter().fold((0.0, stray), |s, x| (s.0 + x.1, s.1 + x.2));
    let kind = rate(sum.0, sum.1, up, army);
    let w: f32 = field.iter().map(|x| x.1).sum();
    let mut ln = 0.0f32;
    for &(t, m) in field {
        let (took, lost) = own.iter().find(|x| x.0 == t).map_or((0.0, 0.0), |x| (x.1, x.2));
        let part = m / w.max(f32::EPSILON);
        ln += m * (rate(took, lost + stray * part, up * part, kind) / army).max(f32::EPSILON).ln();
    }
    if w > 0.0 { (ln / w).exp() } else { kind / army }
}

/// What a goal pays a second over its `t`: its gain (the buildings razed and the defenders killed) less what we lose and what
/// the fronts its party left lose without it. One the party loses pays nothing at any gain: it isn't taken
fn goal_pays(won: bool, gain: f32, loss: f32, held: f32, t: f32) -> f32 {
    if won { (gain - loss - held) / t.max(1.0 / FPS) } else { f32::MIN }
}

/// A front's `body` less one unit for each kind of `gone`
fn without_kinds(body: &[(i32, f32)], gone: &[i32]) -> Vec<(i32, f32)> {
    let mut left = body.to_vec();
    for k in gone {
        if let Some(i) = left.iter().position(|r| r.0 == *k) {
            left.swap_remove(i);
        }
    }
    left
}

/// The kinds a party of `ids` takes from those who hold a front
fn taken_from(front: &super::team::Front, ids: &[i32]) -> Vec<i32> {
    front.1.iter().filter(|u| ids.contains(&u.0)).map(|u| u.1).collect()
}

/// Whether a unit with no order, last found under the part `stood`, is that part's still (`now` its commander), so that the
/// army has nothing to look at. One in a fight it joined is looked at each time: its hold ends with its order
fn still_theirs(stood: Option<&str>, now: &str, joined: bool) -> bool {
    !joined && now != "army" && stood == Some(now)
}

/// The longest of a party's walks to its leg, in seconds, of those that have a way there: one with none is not waited for.
/// Counted, its endless walk set no end to the wait
fn longest_walk(walks: impl Iterator<Item = f32>) -> f32 {
    walks.filter(|&s| s.is_finite() && s < f32::MAX).fold(0.0, f32::max)
}

/// Whether a party member with no order is told its leg again: never `told` it or not `at` it, while the party still `waits`.
/// The time over, it goes on with the rest: T1's party was sent to a leg it couldn't reach for 13 minutes (v1a210)
fn told_again(waits: bool, told: bool, at: bool) -> bool {
    waits && !(told && at)
}

/// Whether a goal out is already for the target `id`: one of `ours`, by its building, its field, the Commander it
/// hunts, or an ally's (`led`, the marks its units are called by)
fn is_aimed<'a>(mut ours: impl Iterator<Item = &'a Party>, led: &BTreeSet<i32>, id: i32) -> bool {
    led.iter().any(|&e| goal_of(e) == Some(id))
        || ours.any(|p| p.aims().any(|e| e == id) || p.raid_hunt && id == HUNTED)
}

/// Whether a target at `at` with `health` dies to our `guns` (place, reach, kind) before a party gets there in `secs`: those
/// that reach it, at the damage a second each kind does it (`dps`). A gun that reaches it and does it no harm (a Juno, an
/// anti-nuke) leaves it a target
fn falls_first(at: Vec3, health: f32, secs: f32, guns: &[(Vec3, f32, i32)], dps: impl Fn(i32) -> f32) -> bool {
    let fire: f32 = guns.iter().filter(|g| g.0.d2(&at) <= g.1).map(|g| dps(g.2)).sum();
    fire > 0.0 && health / fire <= secs
}

/// What a goal's party is charged for being away: what each front of the side loses without those it takes from it (`lost`,
/// by the front's index and the kinds gone), and nothing else
fn fronts_lost(fronts: &[super::team::Front], ids: &[i32], lost: impl Fn(usize, &[i32]) -> f32) -> f32 {
    let taken = fronts.iter().map(|f| taken_from(f, ids)).enumerate();
    taken.filter(|(_, gone)| !gone.is_empty()).map(|(i, gone)| lost(i, &gone)).sum()
}

/// The goal a search found best: its value a second, the seconds it takes, the first building and its id, who goes (id, def, place, worth), the
/// worth and loss forecast, the first building's worth, the buildings after it, the way, and the words for the log
struct Goal {
    v: f32,
    t: f32,
    at: Vec3,
    id: i32,
    party: Vec<(i32, i32, Vec3, f32)>,
    weighed: (f32, f32),
    /// our strength and theirs there, and what a second of it is worth (`enough_there`)
    odds: (f32, f32, f32),
    now: f32,
    field: std::collections::VecDeque<(i32, Vec3, f32)>,
    path: Vec<Vec3>,
    note: String,
}

/// The raiders whose new hunt is off: `claim` refused the hunters newly given to them (`new` and `was`: hunter, raider), one of
/// which an ally's goal took in the same moment. A hunter already on its raider is claimed by nobody again. v1a221 6:57: T3 sent
/// 11 at a Vehicle Plant, 8 of them allies', and T0 and T2 gave six of those to hunts of their own in the same frame: gone after 0.8 s
fn hunts_taken(new: &[(i32, i32)], was: &BTreeMap<i32, i32>, claim: impl Fn(&[i32]) -> bool) -> BTreeSet<i32> {
    let mut by: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for (u, e) in new.iter().filter(|(u, e)| was.get(u) != Some(e)) {
        by.entry(*e).or_default().push(*u);
    }
    by.into_iter().filter(|(_, us)| !claim(us)).map(|(e, _)| e).collect()
}

#[cfg(test)]
mod hunts_taken_tests {
    use super::*;

    /// An attack goes on while an ally's unit is on it, told to the same spot, though the last of ours is gone (v1a238 36:36: 38
    /// of 40 were allies'). With nobody left it is over
    #[test]
    fn an_attack_lives_on_in_its_allies_units() {
        let (mut a, at) = (Army::default(), Vec3::new(6112.0, 0.0, 6608.0));
        (a.raid_at, a.raid_prey, a.raid_open) = (at, Some(9), Some((900.0, 100.0, Vec::new())));
        a.raid_allies.insert(70, (5, Vec3::default()));
        assert!(a.manned(0));
        let told = a.calls();
        assert_eq!((told[0], told[2], told[3]), (70.0, 6112.0, 6608.0));
        a.raid_allies.clear();
        assert!(!a.manned(0) && a.manned(1));
        assert!(a.calls().is_empty());
    }

    /// A hurt fighter of the army's body goes to be mended; one on an attack of ours, on an ally's or called to a base stays with
    /// it (v1a238: over half of the 77 sent at 28:01 were taken off in the fight). So does one already on its way, and one let go
    /// of by the attack may go again
    #[test]
    fn nobody_leaves_an_attack_to_be_mended() {
        let (mut a, at) = (Army::default(), Vec3::new(8560.0, 0.0, 1072.0));
        a.members.extend([1, 2, 3]);
        a.lent.insert(2, (9, at));
        a.mend.insert(3, super::super::mend::Mend { by: 7, secs: 5.0, told: None, until: 900 });
        assert!(a.may_mend(1));
        assert!(!a.may_mend(2));
        assert!(!a.may_mend(3));
        a.raid.insert(1, at);
        a.lent.remove(&2);
        assert!(!a.may_mend(1));
        assert!(a.may_mend(2));
    }

    /// A hunt whose hunter an ally's goal has just taken is off, the others go, and one already on its raider asks nothing. The
    /// goal in turn doesn't get a unit a hunt has just taken
    #[test]
    fn a_hunt_and_an_attack_never_take_the_same_unit() {
        let (ally, f) = (77, 5000);
        assert!(super::super::team::claim(ally, 3, f, &[10, 11, 12]));
        let new = [(10, 900), (20, 900), (21, 901), (12, 902)];
        let was = BTreeMap::from([(12, 902)]);
        let taken = hunts_taken(&new, &was, |us| super::super::team::claim(ally, 0, f, us));
        assert_eq!(taken, BTreeSet::from([900]));
        assert!(!super::super::team::claim(ally, 3, f, &[21, 30]));
        assert!(super::super::team::claim(ally, 3, f, &[20, 30]));
    }
}

/// How a goal's building is told among the calls (`Army::calls`): its id below zero, where a raider's stands as it is, so
/// that a hunt never answers one
pub(super) fn goal_mark(building: i32) -> i32 {
    -1 - building
}

/// The half width of a party standing together: the ground its members' bodies cover, as one disc. The least it can be: some 50
/// at a leg stood half of them within 180-240 of their middle (v1a220 17:30-18:15), where this tells about 130
fn crowd_half(halves: impl Iterator<Item = f32>) -> f32 {
    halves.map(|r| r * r).sum::<f32>().sqrt()
}

/// Where a party bound for `to` gathers: on the piece of ground (`clump`) where most of its worth (beside each place) stands, at the one
/// there nearest to `to`. The attack is there when its last one is, so a place farther on gains no time. At the foremost of all, often
/// one raider alone, the rest came one by one under their guns: v1a274 32:52, 284 units, 74,058 of their 84,098 metal lost before they
/// left it. Over the 38 attacks of 20 and more in v1a271, 273 and 274 this place has 31 % of ours within 600 (the foremost 16 %),
/// theirs in reach for 0.12 of our metal (0.25), and a mean walk of 1,823 (2,232); 15 % walk back 600 or more, for it (owner, 2026-12-30:
/// "did you fix the incessant group walkbacks?"). Their guns aren't asked: in v1a273 29:38 none known reached the foremost, 2,310 metal did
fn musters(from: impl Iterator<Item = (Vec3, f32)>, to: Vec3) -> Vec3 {
    let mut at: BTreeMap<(i32, i32, i32), (f32, Vec3)> = BTreeMap::new();
    for (p, m) in from {
        let e = at.entry(super::clump(0, p)).or_insert((0.0, p));
        e.0 += m;
        if p.d2(&to) < e.1.d2(&to) {
            e.1 = p;
        }
    }
    at.into_values().max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.d2(&to).total_cmp(&a.1.d2(&to)))).map_or(to, |e| e.1)
}

/// The walk of a party of half width `pad` from `from` to `to`: past each tower (place, reach, def) whose reach the line
/// crosses, a step beside it, out of its reach by the party's whole width. The party waits at the step for its last, so all of it
/// must have room there: stepped by its widest member's body, 29 waited 85 s at 635 from an Overwatch that reaches 620, and
/// towers took 2,508 of the 4,856 metal that fell there (v1a220 17:20-18:45). A tower over either end is fought there
/// (`them_at`) or walked out of, not round. Each tower is stepped round alone: a step may lie in another's reach (`legs=` tells)
fn round_towers(towers: &[(Vec3, f32, i32)], map: (f32, f32), from: Vec3, to: Vec3, pad: f32) -> Vec<Vec3> {
    let (dx, dz) = (to.x - from.x, to.z - from.z);
    let len = (dx * dx + dz * dz).sqrt().max(f32::EPSILON);
    let mut steps: Vec<(f32, Vec3)> = towers
        .iter()
        .filter(|t| t.0.d2(&to) > t.1 && t.0.d2(&from) > t.1)
        .filter_map(|t| {
            let along = (((t.0.x - from.x) * dx + (t.0.z - from.z) * dz) / len).clamp(0.0, len);
            let q = Vec3::new(from.x + dx * along / len, to.y, from.z + dz * along / len);
            let off = q.d2(&t.0);
            (off < t.1 + pad).then(|| {
                let (nx, nz) = if off > f32::EPSILON { ((q.x - t.0.x) / off, (q.z - t.0.z) / off) } else { (-dz / len, dx / len) };
                let r = t.1 + 2.0 * pad;
                (along, Vec3::new((t.0.x + nx * r).clamp(0.0, map.0), to.y, (t.0.z + nz * r).clamp(0.0, map.1)))
            })
        })
        .collect();
    steps.sort_by(|a, b| a.0.total_cmp(&b.0));
    steps.into_iter().map(|x| x.1).chain(std::iter::once(to)).collect()
}

/// How far `p` lies out of the reach of the nearest known tower's gun, below nothing inside it (`legs=` of a party sent)
fn clear_of(towers: &[(Vec3, f32, i32)], p: Vec3) -> f32 {
    towers.iter().map(|t| t.0.d2(&p) - t.1).fold(f32::INFINITY, f32::min)
}

#[cfg(test)]
mod round_towers_tests {
    use super::{clear_of, crowd_half, round_towers};
    use crate::game::Vec3;

    /// The step beside an Overwatch (reach 620) leaves room for all forty that wait there, and one raider alone still slips
    /// past it closely
    #[test]
    fn a_party_waits_where_all_of_it_has_room() {
        let at = |x, z| Vec3::new(x, 0.0, z);
        let tower = [(at(2000.0, 300.0), 620.0, 0)];
        let step = |n: usize| {
            let pad = crowd_half(std::iter::repeat_n(18.0, n));
            let path = round_towers(&tower, (9000.0, 9000.0), at(0.0, 400.0), at(4000.0, 400.0), pad);
            assert_eq!(path.len(), 2);
            (clear_of(&tower, path[0]), pad)
        };
        let (many, pad) = step(40);
        assert!(many - pad >= 100.0, "{many} clear for a party {pad} wide");
        let (one, _) = step(1);
        assert!((30.0..50.0).contains(&one), "{one}");
        // nothing in the way: straight there
        assert_eq!(round_towers(&tower, (9000.0, 9000.0), at(0.0, 4000.0), at(4000.0, 4000.0), 100.0).len(), 1);
    }
}

/// Whether an ally's unit bound to `on` (`team::bound_to`) is still the goal's that called it: bound to nothing yet, or to what
/// isn't known to move (`moves`: `None` for one gone or of a kind not known). Only a raider takes it away. A building out of our
/// sight has no known kind: read as a raider, the goal's own extractor took all 33 allied hands off an attack of 34 one second
/// after they set out, and one unit went on alone (v1a220 17:57, and 7 of 7 at 15:56)
fn at_goal(on: i32, moves: Option<bool>) -> bool {
    super::team::comes_free(on) || on >= 0 && moves != Some(true)
}

#[cfg(test)]
mod at_goal_tests {
    use super::at_goal;

    /// Hands stay at a building seen, unseen or razed, and those not yet told where they go; one sent after a raider, or at a post,
    /// has left
    #[test]
    fn hands_stay_at_a_building_out_of_sight() {
        assert!(at_goal(1389, None));
        assert!(at_goal(1389, Some(false)));
        assert!(at_goal(-1, None));
        assert!(!at_goal(25357, Some(true)));
        assert!(!at_goal(-15969, None));
    }
}

/// The building a call is for, where the call is a goal's (`goal_mark`)
pub(super) fn goal_of(mark: i32) -> Option<i32> {
    (mark < 0).then_some(-1 - mark)
}

/// The buildings razed after `seed` before the party leaves the field, in their order, with the worth of them all and the
/// time they take. `b` is (place, worth, seconds to raze) by growing x, `left` those no field has yet, `go` the seconds to
/// raze the seed counted from now, `speed` the party's. The next is the one that pays most for the walk to it and its
/// razing, and it is taken while it pays more a second than the whole trip so far: one that pays less makes the goal worse
/// than going home and out again, so the field ends there by itself, at no distance set by hand
fn field_from(seed: usize, left: &mut [bool], b: &[(Vec3, f32, f32)], go: f32, speed: f32) -> (Vec<usize>, f32, f32) {
    left[seed] = false;
    let top = b.iter().zip(left.iter()).filter(|x| *x.1).map(|x| x.0 .1).fold(0.0, f32::max);
    let (mut out, mut worth, mut secs, mut last) = (Vec::new(), b[seed].1, go, seed);
    loop {
        let at = b[last].0;
        let mut best = (worth / secs.max(f32::EPSILON), None);
        let sides: [&mut dyn Iterator<Item = usize>; 2] = [&mut (last + 1..b.len()), &mut (0..last).rev()];
        for side in sides {
            for i in side {
                // none further off along x can pay as much, whatever its worth: the look ends there
                if top * speed <= (b[i].0.x - at.x).abs() * best.0 {
                    break;
                }
                if left[i] {
                    // along: between two buildings of one field, straight
                    let t = at.d2(&b[i].0) / speed.max(f32::EPSILON) + b[i].2;
                    if b[i].1 / t.max(f32::EPSILON) > best.0 {
                        best = (b[i].1 / t.max(f32::EPSILON), Some((i, t)));
                    }
                }
            }
        }
        let Some((i, t)) = best.1 else { return (out, worth, secs) };
        left[i] = false;
        worth += b[i].1;
        secs += t;
        last = i;
        out.push(i);
    }
}

/// How many of `top` hunters go, `want` the fewest that win: the count worth most (`net`), what they hold at home in it. Until
/// 2026-12-26 the fewest went where home couldn't hold anyway: the 76 fighters v1a126 lost on hunts to 16:00 had been sent at a
/// median of 1.08 of the foe's strength (v1a123 1.15, v1a124 1.12)
fn hunters_sent(want: usize, top: usize, net: impl Fn(usize) -> f32) -> usize {
    let (mut lo, mut hi) = (want, top);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if net(mid + 1) > net(mid) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    // more can also lose what fewer win (`fewest_that_win`), so the halving can end on a count worth less
    if net(lo) >= net(want) { lo } else { want }
}

/// How many go at a raider's first look: the fewest that win where they pay, else the count worth most. The second look asks
/// for more only of raiders the first gave a hunt, so one refused at the fewest, an even fight that costs most of them, was
/// never asked with more: of v1a201's 67,725 hunts left as `not worth it` against a strength over 500, 91% were priced at
/// under 1.1 of it (T1 17:00: 32 at a Thug's group on `us=7463 them=7417`)
fn first_sent(want: usize, top: usize, pays: impl Fn() -> bool, net: impl Fn(usize) -> f32) -> usize {
    if pays() { want } else { hunters_sent(want, top, net) }
}

/// Whom a hunt was weighed against in full, of the foes `(id, gap, near, unsure)` (`in_pack`): they are no news to it when
/// they come into sight or step over to our side. Only those in sight on our side were remembered until 2026-12-26: of 221
/// hunts of v1a123 (replayed) weighed again for one "new in its fight", 189 had only foes in it that were known before they were
/// weighed, and the hunts were let go after a median of 3-4 s of the 21-25 told. One counted in part, its place unsure, is
/// news once it is there
fn counted(foes: impl Iterator<Item = (i32, f32, f32, f32)>) -> BTreeSet<i32> {
    foes.filter(|&(_, gap, near, unsure)| in_pack(gap, near, unsure) >= 1.0).map(|x| x.0).collect()
}

/// A hunter of a raider met in a fight, as `go_in_together` reads it: the seconds `left` to its own range of the raider, the
/// `secs` until their fire reaches it, and whether it is `held` by an order too young to be changed
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hunter {
    pub id: i32,
    pub left: f32,
    pub secs: f32,
    pub held: bool,
}

/// The numbers of a hunter's row as our AIs tell it to each other (`Hunter::row`)
pub const ON_ROW: usize = 5;

impl Hunter {
    /// This hunter of raider `e`, as numbers
    pub fn row(&self, e: i32) -> [f64; ON_ROW] {
        [e as f64, self.id as f64, self.left as f64, self.secs as f64, self.held as i32 as f64]
    }

    /// See `row`: the raider and the hunter
    pub fn of_row(r: &[f64; ON_ROW]) -> (i32, Hunter) {
        (r[0] as i32, Hunter { id: r[1] as i32, left: r[2] as f32, secs: r[3] as f32, held: r[4] > 0.0 })
    }
}

/// How long each hunter of one raider stands so that they go in as the one force their odds count: until the last, the one with the longest
/// walk whoever's it is, is as near its range as they are. Each of our AIs asks it of the same hunters and orders its own
/// - The last is one free to walk: one held by a young order goes nowhere, and half the waits of v1a139 T1 were for such a one
/// - Only those their fire reaches within `stand`, the seconds an order holds, wait: one farther off can be told again before it is shot
///   at, so it walks on. One less than a `look` ahead goes at once
/// - They guarded the last one, which took them back to it and in behind it: a tail (owner, 2027-01-01: "useless")
fn go_in_together(us: &[Hunter], stand: f32, look: f32) -> BTreeMap<i32, f32> {
    let Some(last) = us.iter().max_by(|a, b| b.held.cmp(&a.held).then(a.left.total_cmp(&b.left)).then(b.id.cmp(&a.id))) else {
        return BTreeMap::new();
    };
    us.iter().filter(|x| x.left > 0.0 && x.secs <= stand && last.left - x.left > look).map(|x| (x.id, last.left - x.left)).collect()
}

/// The hunters of the hunts weighed again (`was`: hunter to raider) that stay on their raider: the round gave them no other
/// work (`now`), nobody new was sent at it, and together they still beat what is there (`beats`)
fn stays_on(was: &BTreeMap<i32, i32>, now: &BTreeMap<i32, i32>, beats: impl Fn(&[i32], i32) -> bool) -> BTreeMap<i32, i32> {
    let taken: BTreeSet<i32> = now.values().copied().collect();
    let mut left: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for (&u, &e) in was.iter().filter(|(u, e)| !now.contains_key(u) && !taken.contains(e)) {
        left.entry(e).or_default().push(u);
    }
    left.into_iter().filter(|(e, us)| beats(us, *e)).flat_map(|(e, us)| us.into_iter().map(move |u| (u, e))).collect()
}

/// Whether a hunt under way stands as it was weighed. With nothing new to it, it does. News waits until the time the
/// hunt itself was told to take (`secs`) is over (`age`: frames since it was weighed; never sooner than `REDECIDE_FRAMES`, owner, 2026-12-11: "you are allowed to redecide every 10 seconds max"), unless it changes the hunt's own fight: one of
/// its hunters died (`lost`), or a foe it was not weighed with is in the fight by the test it was weighed by (`in_pack`).
/// Until 2026-12-27 any foe crossing our line anywhere opened every hunt older than ten seconds: of the 189 opened so in
/// v1a194 to v1a196, 169 had not had the time they were told to need, and most hunters got nothing in their place. A
/// larger raid elsewhere still gets its hunters: the defence takes them for its posts (`called off for the defence`)
/// A foe new in the fight ends the hunt only when its hunters no longer beat all that is there (`wins`): let go for any one
/// newcomer and priced from the start again, with the walk behind them for nothing, 840 of 1,207 such hunts of v1a198 to
/// v1a202 got no work in its place, and of 332 dropped by our own round 2% killed their raider against 24% of those seen
/// through. `news`: each such foe's distance to the fight, and how near it is in it
fn hunt_stands(age: i32, secs: f32, news: &[(f32, f32)], lost: bool, wins: impl Fn() -> bool) -> bool {
    let in_time = age < REDECIDE_FRAMES.max((secs * FPS) as i32);
    !lost && (news.is_empty() || in_time && (news.iter().all(|&(d, near)| in_pack(d, near, 0.0) == 0.0) || wins()))
}

/// Whether one of theirs is hunted wherever it stands: a constructor out in the open, and their Commander while a hunt of
/// ours is on it (`hunted`): its death ends the game, and what the chase costs, the towers on its way home with it, is in
/// the hunt's weighing. Let go the moment it crossed the middle, as any raider gone home, it left two hunts that were
/// winning (v1a173 f=24547, and f=33607: 7 on it, 1,159 against 290, it at 45%), and killed 4,040 metal of
/// ours after 18:40
fn stays_prey(d: &Def, hunted: bool) -> bool {
    d.mobile && !d.flies && d.builder && if d.commander { hunted } else { !d.is_armed() }
}

/// Whether a hunt goes on though its raider is on no ground we hold and walks at none of our buildings now
/// (`raid_ground`). On our half that is a turn of its course, news like any other, and waits until the hunt is
/// `REDECIDE_FRAMES` old (`hunt_stands`); back on theirs it has gone home. Ended at the first turn, 338 of v1a165's 899
/// joint hunts were over 3 s (median) after they were called, 281 of the 293 raiders seen then still on our half: of 493 let
/// go so, 160 were hunted again within 10 s and 268 within a minute, while their southern army stood beside our bases
fn turn_waits(age: i32, on_our_half: bool) -> bool {
    on_our_half && age < REDECIDE_FRAMES
}

/// Their army as it was reckoned to stand after a crossing's meetings, in metal: when, how much, and what they had lost
/// and made by then.
#[derive(Clone, Copy)]
pub struct Stood {
    at: f32,
    army: f32,
    dead: f32,
    made: f32,
}

/// The metal a second their labs put into fighters now, from what we know them to have made by `now` (`made`) since their lab stood at
/// `up`: its mean since then, times how it grows. What grows as the p-th power of time is made at p times its mean, and p is read off
/// what we knew at half the time; steady or slowing, it is the mean. `book` takes one look each `every` seconds and keeps no more than
/// the half needs. The mean alone told v1a272 at 46:00 96 a second where they made 413: our grower grew on to 49:22 with 35,000 to 54,000
/// metal unused, their army 95,000 at 40:00 and 209,000 at 49:00. Over 97 looks at nine 4v4s (v1a258-272, 8:00 to 68:00) 60 are within
/// half to twice the truth so, 15 by the mean
fn made_pace(book: &mut std::collections::VecDeque<(f32, f32)>, up: f32, now: f32, made: f32, every: f32) -> f32 {
    if book.back().is_none_or(|b| now - b.0 >= every) {
        book.push_back((now, made));
    }
    let half = (up + now) / 2.0;
    while book.get(1).is_some_and(|b| b.0 <= half) {
        book.pop_front();
    }
    let mean = made / (now - up).max(1.0 / FPS);
    let then = book.front().filter(|b| b.0 <= half && b.1 > 0.0).map_or(made / 2.0, |b| b.1);
    mean * (made / then).log2().max(1.0)
}

/// Their army before this crossing's meetings: what stood after the last one, with what they made since and without what
/// died since, and no less than we know of. With no crossing behind us, all they made less all that died. Guessed anew
/// from all they earned each time, what we had met counted for one crossing and was forgotten: in v1a173 at 18:50 every
/// foe met was one we knew, crossing after crossing, and the budget read 1,958 against 312 true, our army staying home.
/// Over 13 real 1v1s, where their army was over 300, 412 of 455 estimates are within half to twice so, 376 before
fn reckoned_on(last: Option<Stood>, made: f32, dead: f32, shown: f32) -> f32 {
    last.map_or(made - dead, |l| l.army + (made - l.made).max(0.0) - (dead - l.dead)).max(shown)
}

/// What came to a raider's pack since a hunt was weighed: the worth of those of `pack` (id, worth) on our side now
/// (`here`) and not then (`saw`, what the hunt was weighed on; none kept: all of it is new)
fn came_since(pack: &[(i32, f32)], here: &BTreeSet<i32>, saw: Option<&BTreeSet<i32>>) -> f32 {
    pack.iter().filter(|(id, _)| here.contains(id) && saw.is_none_or(|s| !s.contains(id))).map(|p| p.1).sum()
}

/// What a raid is worth by what our side's raids did before it (`Army::raid_book`), or a look by its looks (`scout_book`): its forecast is one more outcome beside
/// theirs, so with none ended it stands as it is, and each that took nothing of what it was sent for moves the next
fn raid_worth(worth: f32, book: &[f32; 4]) -> f32 {
    worth * (book[1] + worth) / (book[0] + worth).max(f32::EPSILON)
}

/// What a party sent for `worth`, itself worth `party`, does of what it is told, by the side's ended parties
/// (`Army::raid_each`, numbers `told` and `did` of each): `forecast` is one more outcome beside theirs, so with none ended
/// it stands. Read in three steps, each the start of the next: all of them, by their likeness in what they were sent for,
/// and by that and their own worth.
/// By the target alone each more unit changed nothing in what a party was told to take: over v1a205 to v1a214 single units
/// took 0.05 of it, parties of 10 to 29 0.10, those of 30 and more 0.28, and 421 of the 430 had fewer than 30. By target and
/// size at once, with nothing before it, few were like the next and its own forecast won: the 15 games of v1a200 to v1a214
/// read in order missed by 1,383k where the target alone missed by 1,013k; in the three steps by 564k, nearer in 13 of 15
fn party_does(each: &[[f32; 6]], (told, did): (usize, usize), forecast: f32, worth: f32, party: f32) -> f32 {
    if forecast <= 0.0 {
        return forecast;
    }
    let like = |a: f32, b: f32| a.min(b).max(f32::EPSILON) / a.max(b).max(f32::EPSILON);
    let step = |start: f32, by: &dyn Fn(&[f32; 6]) -> f32| {
        let (mut t, mut d) = (forecast, start);
        for e in each {
            let w = by(e);
            (t, d) = (t + w * e[told], d + w * e[did]);
        }
        forecast * d / t
    };
    let all = step(forecast, &|_| 1.0);
    let target = step(all, &|e| like(e[0], worth));
    step(target, &|e| like(e[0], worth) * like(e[5], party))
}

/// The hunters a defence may call off, in the order it takes them: (unit, raider, walk (s), metal) in `on`, each back with its
/// walk, metal and what its going costs. A hunt is sent with the fewest that win, so the first hunter taken costs all the hunt
/// was told to gain (`gain`) and the rest of it nothing more; one of `off`, called off already, costs nothing. The hunts that
/// give up least for the metal they bring come first, each whole, its nearest hunters first
fn called_off(on: Vec<(i32, i32, f32, f32)>, gain: &BTreeMap<i32, f32>, off: &BTreeSet<i32>) -> Vec<(i32, f32, f32, f32)> {
    let cost = |e: i32| if off.contains(&e) { 0.0 } else { gain.get(&e).map_or(f32::INFINITY, |g| g.max(0.0)) };
    let mut hunts: BTreeMap<i32, (f32, Vec<(i32, f32, f32)>)> = BTreeMap::new();
    for (u, e, walk, m) in on {
        let h = hunts.entry(e).or_default();
        h.0 += m;
        h.1.push((u, walk, m));
    }
    let mut order: Vec<_> = hunts.into_iter().map(|(e, (m, us))| (cost(e), cost(e) / m.max(f32::EPSILON), us)).collect();
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut out = Vec::new();
    for (cost, _, mut us) in order {
        us.sort_by(|a, b| a.1.total_cmp(&b.1));
        out.extend(us.into_iter().enumerate().map(|(i, (u, walk, m))| (u, walk, m, if i == 0 { cost } else { 0.0 })));
    }
    out
}

/// What the hunts cost that a goal's party `ids` calls off: what each was told to gain, once however many of its hunters go
/// (it was sent with the fewest that win), and nothing for one told to lose
fn hunts_cost(ids: &[i32], hunt: &BTreeMap<i32, i32>, gain: &BTreeMap<i32, f32>) -> f32 {
    let off: BTreeSet<i32> = ids.iter().filter_map(|u| hunt.get(u).copied()).collect();
    off.iter().filter_map(|e| gain.get(e)).map(|g| g.max(0.0)).sum()
}

/// How many whole units of its kind one with `hp` of its `health` fights as: it deals the same until it dies, and dies that much sooner. A
/// side's strength is the root of damage times health, and goes with its number, so the root of the share (0: never read, whole). Weighed
/// whole, their Commander at 13 % and 4 % health was `no win` for a Thug and for seven of ours beside it: `them=786`, `them=2308` against
/// 1,376 (v1a257 6:55, 16:19; won at 16:42, when it had walked on into them)
fn stands_for(hp: f32, health: f32) -> f32 {
    if hp > 0.0 && health > 0.0 { (hp / health).min(1.0).sqrt() } else { 1.0 }
}

/// Whether a building of theirs (or a Commander) is a goal of its own for an attack: what has no guns, and what launches nukes
pub(crate) fn raid_goal(d: &crate::defs::Def) -> bool {
    !d.is_armed() || d.commander || super::jobs::antinuke::launches(d).is_some()
}

/// What the attack out (`out`) costs a new one of `t` seconds that takes its place: what it would still bring a second until it is
/// done, for as long as the new one takes. So a new one pays only when it brings more a second, and one about to arrive is left
/// alone (it can go after). One that doesn't win without units of the party out (`alone`) is that party on its way to another goal, no
/// larger attack: it ends its own first. 145 parties were called off in v1a258, T3's 80 for 82 after 1 s at 29:10. Told by whether most of the
/// new one was the old, an army that doubled passed: in v1a271 from 21:02 to 29:51 eight attacks in a row, 25 to 80 strong, were called off for
/// another with half of the same units, and none came within 2,700 of its goal; seven of the new ones won by 12 to 34 % with them, and not without
/// Nor does one take its place that is done later than it: the army grows, so a larger one that wins is always found before the
/// last is there. In v1a273 92, 139, 282 and 87 units were called off from 23:08 to 29:38 for one done 49 to 254 s later, twice theirs by
/// 30:00, and none was ever at its goal; 22 of the 29 called off in v1a269-273 were. What is done no later can't put the arrival off
/// Nor a smaller one (`m`, its value, under what is left of the one out): 9 of the 32 called off in v1a271, 273 and 274 were, 532 units for
/// 20 at 139:39 and 742 for 280 at 156:50, by what their goals would bring a second
/// One over its time has no claim left: what it was told didn't come true. In v1a274 from 66:00, 141 looks at a larger goal were barred by such
/// a one, 100 to 170 fighters free each time and our army two to six times theirs
fn goal_cost(ids: &[i32], out: Option<&Party>, t: f32, f: i32, alone: bool, m: f32) -> f32 {
    let Some(p) = out else { return 0.0 };
    let left = (p.raid_pays.1 - f) as f32 / FPS;
    if left <= 0.0 {
        return 0.0;
    }
    if t > left || m < p.left_m() || !alone && ids.iter().any(|&u| p.has(u)) {
        return f32::INFINITY;
    }
    p.raid_pays.0.max(0.0) * t / left
}

/// Whether a hunt weighed again keeps its hunters from another raider: unless what came there since (`came`) is worth more
/// than the pack they hunt (`hunts`). What stood there when the hunt was weighed lost to it then, and a walk half made is
/// thrown away for nothing: 1,414 of 1,517 raiders left between 18:00 and 20:00 were alive, the next worth the same (v1a145)
/// Within one fight (`one`, `one_fight`) nobody has a claim: whoever hunts either raider meets both
fn claimed(hunts: f32, came: f32, one: bool) -> bool {
    !one && came <= hunts
}

/// Whether two raiders, each with its pack, stand in one fight: one is in the other's pack
fn one_fight(a: (i32, &[(i32, f32)]), b: (i32, &[(i32, f32)])) -> bool {
    a.1.iter().any(|p| p.0 == b.0) || b.1.iter().any(|p| p.0 == a.0)
}

/// Hands the places of `n` to `next` from the shortest walk up, the first of equals first, as sorting all their walks
/// would, until it says no more. `least(i)` is never over `walk(i)`: a place is walked to only once the line to it is no
/// longer than the next walk handed out, so the far ones nobody reads are never asked (`Brain::hunt`, the stops)
fn by_walk(n: usize, least: impl Fn(usize) -> f32, walk: impl Fn(usize) -> f32, mut next: impl FnMut(f32, usize) -> bool) {
    let mut order: Vec<(f32, usize)> = (0..n).map(|i| (least(i), i)).collect();
    order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut order = order.into_iter().peekable();
    let mut open: Vec<(f32, usize)> = Vec::new();
    loop {
        let first = open.iter().copied().enumerate().min_by(|a, b| a.1.0.total_cmp(&b.1.0).then(a.1.1.cmp(&b.1.1)));
        match (first, order.peek()) {
            (Some((k, (w, i))), l) if l.is_none_or(|l| l.0 > w) => {
                open.swap_remove(k);
                if !next(w, i) {
                    return;
                }
            }
            (_, Some(&(_, i))) => {
                open.push((walk(i), i));
                order.next();
            }
            (_, None) => return,
        }
    }
}

/// The choice worth the most, and over 0: the same as weighing them all, the last of equals. `most[k]` is never under
/// what `weigh(k)` finds it worth, so they are weighed from the greatest down, and none after the first that can't beat the
/// best found. The value is for the comparison alone; the choice's own facts are handed back
fn best_first<T>(most: &[f32], mut weigh: impl FnMut(usize) -> (f32, T)) -> Option<T> {
    let mut order: Vec<usize> = (0..most.len()).filter(|&k| most[k] > 0.0).collect();
    order.sort_by(|&a, &b| most[b].total_cmp(&most[a]).then(b.cmp(&a)));
    let mut best: Option<(f32, usize, T)> = None;
    for k in order {
        if best.as_ref().is_some_and(|b| most[k] < b.0) {
            break;
        }
        let (v, x) = weigh(k);
        if v > 0.0 && best.as_ref().is_none_or(|b| v > b.0 || v == b.0 && k > b.1) {
            best = Some((v, k, x));
        }
    }
    best.map(|b| b.2)
}

/// The place of `to` nearest `p`, by its index
fn nearest_of(to: &[Vec3], p: Vec3) -> Option<usize> {
    (0..to.len()).min_by(|&a, &b| to[a].d2(&p).total_cmp(&to[b].d2(&p)))
}

/// The ally's front a foe at `q` is at once it is through the line: that of the building nearest it (`ally`, each with its
/// front), none when a building of ours is nearer, whose own front then counts it
fn breached(q: Vec3, own: &[Vec3], ally: &[(Vec3, usize)]) -> Option<usize> {
    let near = ally.iter().min_by(|a, b| a.0.d2(&q).total_cmp(&b.0.d2(&q)))?;
    let ours = own.iter().map(|p| p.d2(&q)).fold(f32::INFINITY, f32::min);
    (near.0.d2(&q) < ours).then_some(near.1)
}

/// Our fronts (`ours`: each its place and what stands there), then our allies' (`ally`) with what stands at each: the worth of
/// their buildings (`worth`: a building's, and which of `ally` it is nearest)
fn both_fronts(ours: &[(Vec3, f32)], ally: &[Vec3], worth: impl Iterator<Item = (f32, usize)>) -> Vec<(Vec3, f32)> {
    let mut all: Vec<(Vec3, f32)> = ours.iter().copied().chain(ally.iter().map(|p| (*p, 0.0))).collect();
    for (w, k) in worth {
        all[ours.len() + k].1 += w;
    }
    all
}

/// How long a foe at any of our places razes before the body answers it: the mean of the body's walks to them (`walks`). One
/// time for all: what an army saves by leaving now and not later is that delay, however long the walk itself is. Each place timed by
/// the body's own walk to it, the farther one was the more there was to save there: T1's 93 units left for a 50-metal extractor
/// 144 s away in the far west, 851 of theirs told to raze 179,068 there, while 5,535 razed T3's base beside them (v1a206 23:56-24:55)
fn answer_time(walks: impl Iterator<Item = f32>) -> f32 {
    let (sum, n) = walks.fold((0.0f32, 0.0f32), |a, w| (a.0 + w, a.1 + 1.0));
    sum / n.max(1.0)
}

/// The fronts a foe that breaks in at `p` walks on to within the time `h`, of `all` (each its place and what stands there)
/// but the one it is at (`but`): the most each can add, on the straight line no walk is under, the largest first. One list for
/// ours and our allies': an ally's base falls to the same foe that then comes to ours
fn walks_on(p: Vec3, but: Option<usize>, all: &[(Vec3, f32)], pace: f32, h: f32) -> Vec<(f32, usize)> {
    let mut on: Vec<(f32, usize)> = all
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != but)
        // along: straight, the most it can be; the walk itself is asked only where it can change which front is taken
        .map(|(i, (q, w))| (w * (1.0 - p.d2(q) / pace.max(f32::EPSILON) / h.max(1.0 / FPS)).max(0.0), i))
        .filter(|x| x.0 > 0.0)
        .collect();
    on.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    on
}

/// The front a body at `at` goes on to, of `fronts` (each its place, what is met there and what could come there), `best` the
/// one worth the most now: the one it was sent to (`to`) until it is there (`reach`), while that still pays, unless more of
/// theirs is met at the best than could come where it goes. A walk turned round has defended nothing: T3's 13 units were sent
/// to the falling bottom base at 15:33 and to the far north at 15:43 (v1a162).
///
/// What is met was weighed against what is met: nobody is met at an open gap, so one foe anywhere turned the walk round. The
/// line is drawn anew with what is seen, and the place it was sent to moved off the list: the front nearest to it is the same
/// one, while it lies nearer than the walk is long. v1a208 replayed to 13:30: 40 of 95 looks turned a body round, 14 of them
/// for a place moved, and the gap in the west was walked to from 9:57 to 13:07 and never held. Told with its reason, for the log
fn kept_front(to: Option<Vec3>, at: Vec3, reach: f32, fronts: &[(Vec3, f32, f32)], best: usize, mut pays: impl FnMut(usize) -> bool) -> (usize, &'static str) {
    let Some(q) = to else {
        return (best, "");
    };
    if q.d2(&at) <= reach {
        return (best, "there");
    }
    let own = (0..fronts.len())
        .min_by(|&a, &b| fronts[a].0.d2(&q).total_cmp(&fronts[b].0.d2(&q)))
        // along: how far the place moved against how far it was, both straight, on ground the body walks anyway
        .filter(|&k| fronts[k].0.d2(&q) < q.d2(&at));
    match own {
        None => (best, "gone"),
        Some(k) if k == best => (best, "best"),
        Some(k) if fronts[best].1 > fronts[k].2 => (best, "elsewhere"),
        Some(k) if pays(k) => (k, "on"),
        Some(_) => (best, "unpaid"),
    }
}

/// The front the body is on its way to (`to`) once one choice of a look is made: the one it defends (`front`, none when it
/// has no front), and still the same after a choice that sends some of it after a raider. Those are picked first and the
/// rest chooses again in the same look: the first choice wiped the walk of them all, and 27 of the 37 turns of more than
/// 1,200 in v1a208 replayed to 13:30 were bodies that no longer knew where they had been sent
fn walk_after(to: Option<Vec3>, mode: &str, front: Option<Vec3>) -> Option<Vec3> {
    match mode {
        "intercept" => to,
        "defend" => front,
        _ => None,
    }
}

/// Of our allies' fighters told with their aims (kind, place, aim), those ordered to `at`: where they are sent, their guns
/// or ours (`reach`) are on it. They hold it once they are there, so we add only what they lack
fn bound_there(aims: &[(i32, Vec3, Vec3)], at: Vec3, reach: f32) -> Vec<(Vec3, i32)> {
    aims.iter().filter(|a| a.2.d2(&at) <= reach).map(|a| (a.1, a.0)).collect()
}

/// What a raider finds at a building of ours on its tour (`tour_takes`)
#[derive(Clone, Copy, PartialEq, Debug)]
enum Held {
    /// nothing there that beats it: it takes the building
    Open,
    /// guards that beat it but can't catch it: it goes on to the next
    Round,
    /// guards that beat it and are as fast: its tour ends there
    Ends,
}

/// One building on a raider's way: the seconds it runs there, those it takes to kill it, its value, the metal a second its
/// energy is worth if a hit shuts it (a Solar, else 0), and what holds it
type Stop = (f32, f32, f32, f32, Held);

/// The buildings of ours a raider left alone gets to by `h`, nearest first, and what holds each. `near`: for each building
/// the seconds to kill it, its value, where it stands, its dark metal; `least` is never over `walk`, both from where the
/// raider is; `between` is the least time from one building into reach of another. The way ends where its runs and kills
/// fill `h` and at guards that end its tour (`tour_takes` reads no further); with `first`, asked where it goes and not what
/// it takes, at the first it takes. No building after the end is walked to.
/// From one stop it runs to the next, not from where it was seen: the least that run can be is the longer of `between` and
/// how much farther the next lies from where it was seen. The whole walk from there was added for every building, so a
/// raider 30 s off a cluster of six was told to take two of them (review 2026-12-27). One it goes round costs it no time
fn raid_stops(
    near: &[(f32, f32, Vec3, f32)],
    h: f32,
    first: bool,
    least: impl Fn(Vec3) -> f32,
    walk: impl Fn(Vec3) -> f32,
    between: impl Fn(Vec3, Vec3) -> f32,
    holds: impl Fn(Vec3) -> Held,
) -> Vec<(Stop, Vec3)> {
    let (mut stops, mut when) = (Vec::new(), 0.0);
    let mut last: Option<(f32, Vec3)> = None;
    by_walk(
        near.len(),
        |i| least(near[i].2),
        |i| walk(near[i].2),
        |run, i| {
            let (kill, v, p, dark) = near[i];
            let leg = last.map_or(run, |(r, q)| (run - r).max(between(q, p)));
            if when + leg + kill > h {
                return false;
            }
            let held = holds(p);
            if held != Held::Round {
                when += leg + kill;
                last = Some((run, p));
            }
            stops.push(((leg, kill, v, dark, held), p));
            held != if first { Held::Open } else { Held::Ends }
        },
    );
    stops
}

/// Whether none of `n` places is as near as `than`, walked from the shortest line up: one the line alone puts farther is
/// not walked to, and the first found as near ends the asking
fn none_nearer(than: f32, n: usize, least: impl Fn(usize) -> f32, walk: impl Fn(usize) -> f32) -> bool {
    let mut near: Vec<(f32, usize)> = (0..n).map(|i| (least(i), i)).filter(|x| x.0 <= than).collect();
    near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    !near.iter().any(|&(_, i)| walk(i) <= than)
}

/// Of `spots` (where, the metal a second it makes) those no extractor of `standing` is within `r` of
fn free_spots(spots: impl Iterator<Item = (Vec3, f32)>, standing: &[Vec3], r: f32) -> Vec<(Vec3, f32)> {
    spots.filter(|(p, _)| !standing.iter().any(|q| q.d2(p) < r)).collect()
}

/// The metal a second a raider at `at` keeps us from: what the free spots within its `reach` would make
fn denied_by(free: &[(Vec3, f32)], at: Vec3, reach: f32) -> f32 {
    free.iter().filter(|(p, _)| p.d2(&at) <= reach).map(|x| x.1).sum()
}

/// What a raider left alone takes of ours from `t` on, when a hunt would have it, until `h`: its stops in order (the run
/// there, the seconds to kill it, its value, the metal a second its energy is worth if a hit shuts it (a Solar, else 0),
/// what holds it). What falls before `t` falls hunted or not, and a Solar's dark seconds before `t` are lost either way
fn tour_takes(stops: &[(Stop, Vec3)], t: f32, h: f32) -> f32 {
    let (mut when, mut taken) = (0.0, 0.0);
    for &((run, kill, v, dark, held), _) in stops {
        match held {
            Held::Ends => break,
            Held::Round => continue,
            Held::Open => {}
        }
        when += run + kill;
        if when > h {
            break;
        }
        if when > t {
            taken += v + dark * kill.min(when - t);
        }
    }
    taken
}

/// How many ended hunts the book keeps. The busiest game, v1a128, had 1,667 chases, about 417 a team, and each look at
/// the book is a sum over it.
pub(super) const HUNT_BOOK: usize = 256;

/// The chance that a hunt `secs` off and `over` times as strong as what it meets catches its raider, from how our hunts
/// ended: each weighed by its likeness to this one, the nearer walk over the farther times the lesser strength over the
/// greater, beside one outcome nothing is known of, half caught. Closed over the 6,621 chases of v1a122-131 it forecast
/// better than the one share before it in all ten games (log loss .854 to .607 in v1a126, .307 to .257 in v1a131). Most of
/// that is the unknown outcome: the old share took the raider at hand as caught already (told .71, .30 of them died). The
/// likeness adds a little, in eight of the ten. It does not end the far hunts: v1a131 replayed to 18:00, hunters sent over
/// 30 s went from 3,296 to 3,388.
fn catch_share(book: &std::collections::VecDeque<Hunted>, secs: f32, over: f32) -> f32 {
    let like = |a: f32, b: f32| a.min(b).max(f32::EPSILON) / a.max(b).max(f32::EPSILON);
    let (mut all, mut dead) = (1.0, 0.5);
    for h in book {
        let w = like(h.secs, secs) * like(h.over, over);
        all += w;
        dead += if h.caught { w } else { 0.0 };
    }
    dead / all
}

/// The share of a told pack a hunt kills, from the ended hunts: each weighed by its likeness to this one in walk, strength and
/// the pack's size, beside one that kills it all, as a fight we win does. A record of small chases says little of an army:
/// weighed alike, they put a group of 7,868 in our half at 0.05 of its worth, and in v1a211 13 of 16 groups there were met
/// by less than half their metal; those met by more in v1a209 died (59,921 of 48,565, with who came after them)
fn pack_share(book: &std::collections::VecDeque<Hunted>, secs: f32, over: f32, pack: f32) -> f32 {
    let like = |a: f32, b: f32| a.min(b).max(f32::EPSILON) / a.max(b).max(f32::EPSILON);
    let (mut all, mut dead) = (1.0, 1.0);
    for h in book.iter().filter(|h| h.pack > 0.0) {
        let w = like(h.secs, secs) * like(h.over, over) * like(h.pack, pack);
        all += w;
        dead += w * (h.killed / h.pack).min(1.0);
    }
    dead / all
}

/// One raider's hunt: what it was told when it began, and what its hunters did since. Closed into `Army::hunt_book`
#[derive(Clone, Copy, Default, Debug)]
pub struct Hunted {
    /// the walk to it (s) and our strength over theirs, as told
    pub secs: f32,
    pub over: f32,
    /// the worth of its pack, as told
    pub pack: f32,
    /// whether one of its hunters killed the raider, and the worth of others they killed
    pub caught: bool,
    pub killed: f32,
}

impl Army {
    /// A unit of theirs `e`, worth `v`, dead: if the unit of ours that hit it last was on a hunt, that hunt's catch or a kill
    /// among the pack. v1a193's book counted any raider dead by anyone: 81 of 376 were killed by their own hunters, 218 by
    /// others or long after
    pub fn hunt_killed(&mut self, e: i32, v: f32) {
        let Some(by) = self.last_hit.remove(&e) else { return };
        let Some(&r) = self.hunt.get(&by) else { return };
        if let Some(h) = self.hunted.get_mut(&r) {
            if r == e {
                h.caught = true;
            } else {
                h.killed += v;
            }
        }
    }

    /// An armed one of theirs, worth `v`, dead at `at` while a goal's party is out: the party's, if one of it stood within its
    /// reach of there (`stands`: each member's place and reach, an ally's too, whose hits aren't told us). The goal was
    /// weighed with those who hold the field as gain (`felled_worth`), so what it took counts them as well
    pub fn raid_killed(&mut self, at: Vec3, v: f32, stands: impl Iterator<Item = (Vec3, f32)>) {
        if self.raid_open.is_some() && { stands }.any(|(p, reach)| p.d2(&at) <= reach) {
            self.raid_razed += v;
        }
    }
}

/// The raiders' told razing closed against what they razed, the whole side's buildings. A raider left alone was priced as
/// razing one building of ours after another until the horizon, each of a pack the same ones: v1a131's 348 raiders were
/// told 857,608 and razed 18,868 metal, and that alone paid for hunts over 30 s off. Not one raider's own record tells
/// more: over v1a125-132 those that had razed before razed no more afterwards than the rest
///
/// A pack razes its buildings once, all its guns together: each of `many` is told its part of the one tour. And each is closed
/// beside packs of its size (`size`, as `pack_share`): one share over all raiders, the lone scouts with them, put forty that stood
/// in a base at 0.03 of its worth, and three guards with more metal left them be: 1,201-4,268 told, 13,404 metal and 125,790 energy
/// of buildings gone in two minutes (v1a268, 19:50-21:00)
#[derive(Default)]
pub struct Razes {
    /// raiders whose tour was told: from which frame, how much a frame, until which frame (the horizon it was told to), its
    /// pack's size
    open: BTreeMap<i32, (i32, f32, i32, usize)>,
    /// by the pack's size, told by the ended ones for the time they had, and what they razed
    done: [(f32, f32); 8],
    /// what they all razed
    pub came: f32,
    /// the whole tours told, and how many
    tours: (f32, f32),
}

impl Razes {
    /// Raider `id` told at `f` to raze `whole` within `h` seconds: its first telling holds until it ends
    /// `many`: how many raze it together, each told its part
    pub fn tell(&mut self, id: i32, f: i32, whole: f32, h: f32, many: f32) {
        if h > 0.0 && !self.open.contains_key(&id) {
            let frames = (h * FPS).max(1.0);
            let part = whole / many.max(1.0);
            self.open.insert(id, (f, part / frames, f + frames as i32, Self::size(many)));
            self.tours = (self.tours.0 + part, self.tours.1 + 1.0);
        }
    }

    /// A building worth `v` razed by `id`; nothing where no tour of its was told
    pub fn razed(&mut self, id: i32, v: f32) {
        if let Some(x) = self.open.get(&id) {
            self.came += v;
            self.done[x.3].1 += v;
        }
    }

    /// A pack's size as its place in `done`: each holds twice the one before
    fn size(many: f32) -> usize {
        (many.max(1.0).log2() as usize).min(7)
    }

    /// What was told to be razed by frame `f`, each raider for the time it has had
    pub fn told_by(&self, f: i32) -> f32 {
        self.done.iter().map(|x| x.0).sum::<f32>() + self.open.values().map(|&(from, rate, until, _)| rate * (f.min(until) - from) as f32).sum::<f32>()
    }

    /// Ends the tours of raiders gone (`lives` says who is not) and those whose horizon passed
    pub fn close(&mut self, f: i32, lives: impl Fn(i32) -> bool) {
        let done = &mut self.done;
        self.open.retain(|&id, &mut (from, rate, until, size)| {
            let on = f < until && lives(id);
            if !on {
                done[size].0 += rate * (f.min(until) - from) as f32;
            }
            on
        });
    }

    /// The part of a told tour a raider carries out: razed over told, beside one tour (the mean of those told, this one's
    /// `whole` among them) taken as carried out, so the first raider of a game counts in full. Packs of half or twice the size
    /// count half, and so on
    pub fn share(&self, f: i32, whole: f32, many: f32) -> f32 {
        let one = (self.tours.0 + whole / many.max(1.0)) / (self.tours.1 + 1.0);
        let like = |size: usize| 0.5f32.powi(size.abs_diff(Self::size(many)) as i32);
        let told = self.done.iter().enumerate().map(|(i, x)| like(i) * x.0).sum::<f32>()
            + self.open.values().map(|&(from, rate, until, size)| like(size) * rate * (f.min(until) - from) as f32).sum::<f32>();
        let came: f32 = self.done.iter().enumerate().map(|(i, x)| like(i) * x.1).sum();
        ((came + one) / (told + one).max(f32::EPSILON)).min(1.0)
    }
}

impl Razes {
    /// What a post saves of `all` the raider could raze from its first building on: the `first` whole, the rest at the part
    /// of their told razing raiders have carried out (`share`). Told whole, v1a193's 797 posts were told 9,873,334 and
    /// 85,652 metal fell in the two minutes after each; posts held 0.30 of the fighters' time to 10:00 in six 4v4s
    /// (v1a188 to v1a194) while a median of 2 units stood at the line
    fn post_save(&self, f: i32, first: f32, all: f32) -> f32 {
        first + (all - first).max(0.0) * self.share(f, all, 1.0)
    }
}

impl Brain {
    /// At each world read: our allies' buildings that fell with a told raider in reach of them are razed (their killer
    /// isn't told to us), and the tours of raiders gone are ended
    pub(super) fn razes_read(&mut self, f: i32) {
        for (d, at) in std::mem::take(&mut self.world.ally_fell) {
            let v = self.def(d).map_or(0.0, |d| d.value(self.defs.e_per_m));
            let by = self.army.razes.open.keys().copied().find(|id| {
                self.world.enemies.get(id).is_some_and(|e| self.def(e.def).is_some_and(|r| e.pos.d2(&at) <= r.range_ground))
            });
            if let Some(id) = by {
                self.army.razes.razed(id, v);
            }
        }
        let enemies = &self.world.enemies;
        self.army.razes.close(f, |id| enemies.contains_key(&id));
    }
}

/// The chance to catch a raider and the share of its pack a hunt kills: all of both where it `works` at a building of ours, what
/// our hunts remember (`book`) where it is on its way
fn met_shares(works: bool, book: impl Fn() -> (f32, f32)) -> (f32, f32) {
    if works { (1.0, 1.0) } else { book() }
}

/// Whether `d` holds a building against raiders when no hunt is sent: an armed building does, a fighter only if it is sent, which is
/// what the hunt asks. Counted as holding it, the 35-51 fighters beside the growing player's base made all that would fall there 0 (the
/// median of 894 looks), so none was worth sending, and 58 buildings fell (v1a268, 20:00-21:00)
fn holds_unasked(d: &Def) -> bool {
    d.is_armed() && !d.mobile
}

/// What a hunt saves and what it costs: the raider and what it would do (`own`) at the chance to catch it, its `pack` at the
/// share such hunts kill (`pack_share`), and the `fight` at the same two, each for its part of what is fought: a fight that
/// isn't met costs nothing and kills nothing. What they would raze (`raze`) is theirs together, as the fight is: paid at the chance
/// to catch the one alone, a base under forty was worth 0.03 of itself (v1a268, 20:41). The absence is paid whole
fn at_share(own: f32, pack: f32, raze: f32, raider: f32, fight: f32, away: f32, (catch, met): (f32, f32)) -> (f32, f32) {
    let lone = raider / (raider + pack).max(f32::EPSILON);
    let both = lone * catch + (1.0 - lone) * met;
    (own * catch + pack * met + raze * both, fight * both + away)
}

#[cfg(test)]
mod hunt_tests {
    /// v1a250 37:03: the Grunt north of a base under attack. The hunter at the base has its besiegers on its way, the one north of
    /// the Grunt has none, and is asked first. The opposite: foes that stand with the raider make no way unclear, they are fought
    /// by whoever comes
    #[test]
    fn a_way_past_other_foes_is_not_clear() {
        use super::{clear_way, seg_dist};
        let at = |x: f32, z: f32| super::Vec3::new(x, 0.0, z);
        let raider = at(40.0, 4646.0);
        let clear = |from: super::Vec3, foes: &[(f32, super::Vec3)]| {
            clear_way(from.d2(&raider), foes.iter().map(|f| (f.1.d2(&raider), f.0, 0.0, f.1)), |p| seg_dist(p, from, raider))
        };
        let besieger = (700.0, at(2300.0, 5900.0));
        assert!(!clear(at(2563.0, 6618.0), &[besieger]));
        assert!(clear(at(1500.0, 3000.0), &[besieger]));
        let mate = (380.0, at(100.0, 4700.0));
        assert!(clear(at(2563.0, 6618.0), &[mate]) && !clear(at(2563.0, 6618.0), &[mate, besieger]));
    }

    /// v1a156: 5 of 12 raids, all lone raiders that died, never reached the raids' book, as a death empties the list of
    /// raiders before the raid is looked at: the open forecast tells that one was out. And 31 of 46 kills were booked as
    /// nothing taken (sims cor_n59_0-7): a raid took its building where that is gone, not where it stands or none was seen
    #[test]
    fn a_raid_is_closed_by_what_it_was_sent_at() {
        let mut army = Army::default();
        army.raid.insert(7, Vec3::new(1.0, 0.0, 1.0));
        army.raid_open = Some((133.0, 0.0, vec![(7, 60.0)]));
        army.leave(7);
        assert!(army.raid.is_empty());
        assert!(army.raid_open.is_some());
        army.raid_now = 133.0;
        assert!(!army.raid_fell(|_| false));
        army.raid_prey = Some(31);
        assert!(!army.raid_fell(|e| e == 31) && army.raid_razed == 0.0);
        assert!(army.raid_fell(|e| e != 31) && army.raid_razed == 133.0);
        assert!(army.raid_fell(|e| e != 31) && army.raid_razed == 133.0);
    }
    /// v1a198: 78 parties of 1-3 units went out for one building each, told 33,000 of worth, and took 5,385; v1a200's plan
    /// reached 2 of 93 aims. The goal is a field: razed building by building, one gone already counted with it, and over
    /// only when none is left. A building that stands is never passed over
    #[test]
    fn a_goal_goes_on_to_its_next_building() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let mut army = Army::default();
        army.raid.insert(7, at(1.0));
        (army.raid_prey, army.raid_now) = (Some(31), 50.0);
        army.raid_field = [(32, at(2.0), 60.0), (33, at(3.0), 70.0)].into();
        assert!(!army.raid_fell(|_| true));
        // 31 and 32 are gone: on to 33, all three members of the field's worth told apart
        assert!(army.raid_fell(|e| e == 33));
        assert_eq!(army.raid_next(|e| e == 33), Some(at(3.0)));
        assert!(army.raid[&7] == at(3.0) && army.raid_prey == Some(33) && army.raid_razed == 110.0);
        assert!(army.raid_fell(|_| false) && army.raid_next(|_| false).is_none() && army.raid_razed == 180.0);
    }
    /// The field ends by itself where the next building pays less a second than the trip so far: v1a198's at (7824,7848)
    /// held 4,301 metal within reach of 418 of guards, and each party went for one extractor of it. Two near ones are one
    /// goal; one across the map, and one another field has taken, are not
    #[test]
    fn a_field_is_what_stands_together() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let b = [(at(100.0), 50.0, 5.0), (at(300.0), 50.0, 5.0), (at(500.0), 50.0, 5.0), (at(7000.0), 50.0, 5.0)];
        let mut left = [true; 4];
        let (rest, worth, secs) = field_from(0, &mut left, &b, 40.0, 50.0);
        assert_eq!(rest, [1, 2]);
        // 40 s to the first and its razing, then twice 4 s of walk and 5 s of razing
        assert!(worth == 150.0 && (secs - 58.0).abs() < 1e-3);
        assert_eq!(left, [false, false, false, true]);
        assert!(field_from(3, &mut left, &b, 40.0, 50.0).0.is_empty());
    }
    /// One held up is waited for no longer than twice its time. The opposite: one a little late is, so the party doesn't go on in pieces
    #[test]
    fn the_late_are_waited_for_while_they_come() {
        assert!(still_comes(3.0, 40.0) && still_comes(20.0, 40.0));
        assert!(!still_comes(39.0, 40.0) && !still_comes(21.0, 40.0));
    }

    /// A Thug of 1,000 health that three players brought down is one kill among them, not three. The opposites: brought down by one
    /// player's two kinds alone it is all theirs, and one mended under fire is still one kill
    #[test]
    fn a_kill_is_shared_with_the_allies_who_made_it() {
        let whole = |on: &[(i32, f32)]| kill_shares(on, 1000.0).iter().map(|x| x.1).sum::<f32>();
        let players = [[(1, 300.0)], [(1, 300.0)], [(2, 400.0)]];
        assert!((players.iter().map(|p| whole(p)).sum::<f32>() - 1.0).abs() < 1e-4);
        assert_eq!(kill_shares(&[(1, 750.0), (2, 250.0)], 1000.0), [(1, 0.75), (2, 0.25)]);
        assert!((whole(&[(1, 1500.0), (2, 500.0)]) - 1.0).abs() < 1e-4);
    }

    /// v1a228's parties mixed speeds from 46 to 168 and died strung out: over 1,680 the fast one leaves 26.5 s after the slow one and both
    /// come at 36.5 s. The opposites: the slowest leaves at once, one with no way there holds nobody back, equals all leave together
    #[test]
    fn all_of_a_party_come_at_once() {
        let way = |v: f32| 1680.0 / v;
        let goes = sets_off(900, &[(7, way(168.0)), (70, way(46.0)), (8, f32::MAX)]);
        assert!(!goes.contains_key(&70) && !goes.contains_key(&8));
        let comes = goes[&7] as f32 / FPS + way(168.0);
        assert!((comes - (30.0 + way(46.0))).abs() < 0.1, "{comes}");
        assert!(sets_off(900, &[(7, 20.0), (8, 20.0)]).is_empty());
        // an ally's unit is told when it sets off, and nothing once it may
        let mut army = Army::default();
        army.raid.insert(7, Vec3::default());
        army.raid_prey = Some(0);
        army.raid_allies.insert(70, (5, Vec3::default()));
        assert_eq!(army.calls()[5], -1.0);
        army.raid_goes.insert(70, 1200);
        assert_eq!(army.calls()[5], 1200.0);
    }

    /// v1a199's four armies together outweighed what stood by an enemy field at every minute looked at, and none ever
    /// asked another. A goal's call reaches the ally's unit with the party's leg, not the building, while they gather; a
    /// hunt's call is never read as a goal's, nor a goal's as a hunt's; and a unit lent is away from its own army
    #[test]
    fn a_goal_calls_the_allies_units() {
        let (at, leg) = (Vec3::new(9.0, 0.0, 9.0), Vec3::new(2.0, 0.0, 2.0));
        let mut army = Army::default();
        army.raid.insert(7, at);
        army.raid_at = at;
        army.raid_prey = Some(0);
        army.raid_allies.insert(70, (5, at));
        army.raid_leg = Some(leg);
        let told = |a: &Army| a.calls().chunks(5).find(|c| c[0] == 70.0).map(|c| (goal_of(c[1] as i32), c[2] as f32));
        assert_eq!(told(&army), Some((Some(0), leg.x)));
        army.raid_leg = None;
        assert_eq!(told(&army), Some((Some(0), at.x)));
        assert!(goal_of(31).is_none() && goal_of(0).is_none() && goal_of(goal_mark(31)) == Some(31));
        let mut theirs = Army::default();
        assert!(!theirs.away(&70));
        theirs.lent.insert(70, (0, at));
        assert!(theirs.away(&70));
        theirs.leave(70);
        assert!(!theirs.away(&70));
    }
    /// v1a154: T3 sent a lone Blitz at an extractor at 2:58 for its full worth, as each team did its first, whatever its
    /// allies' raids had brought. A raid is priced by what the whole side's did; one of a side whose raids took what they
    /// were sent for keeps its worth, and the other side's raids say nothing about ours
    #[test]
    fn a_raid_is_priced_by_what_the_allies_raids_did() {
        use crate::brain::team::{forget, raid_ended, raids_ended};
        let book = |ally: i32| -> [f32; 4] {
            let v = raids_ended(ally);
            std::array::from_fn(|i| v.get(i).map_or(0.0, |&x| x as f32))
        };
        forget();
        assert_eq!(raid_worth(154.0, &book(0)), 154.0);
        // two allied teams' parties found nothing
        raid_ended(0, [154.0, 0.0, 2.0, 110.0]);
        raid_ended(0, [154.0, 0.0, 2.0, 0.0]);
        let ours = raid_worth(154.0, &book(0));
        assert!((ours - 154.0 / 3.0).abs() < 0.01, "{ours}");
        assert_eq!(raid_worth(154.0, &book(1)), 154.0);
        // the other side's took all they went for
        raid_ended(1, [154.0, 154.0, 2.0, 0.0]);
        assert_eq!(raid_worth(154.0, &book(1)), 154.0);
        assert_eq!(raid_worth(154.0, &book(0)), ours);
        forget();
        assert_eq!(raid_worth(154.0, &book(0)), 154.0);
    }
    /// v1a200 to v1a212: small parties took little of what they were sent for and large ones paid. Small ones that failed price
    /// the next small one down and leave a large one most of its worth, and large ones that failed price a large one down
    #[test]
    fn a_party_is_priced_by_parties_of_its_size() {
        let sent = |worth: f32| [[worth, 0.0, 50.0, 400.0, 0.0, worth]; 8];
        let takes = |each: &[[f32; 6]], worth: f32| party_does(each, (0, 1), worth, worth, worth) / worth;
        assert!(takes(&sent(400.0), 400.0) < 0.05);
        assert!(takes(&sent(400.0), 12_000.0) > 5.0 * takes(&sent(400.0), 400.0));
        assert!(takes(&sent(12_000.0), 12_000.0) < 0.05);
    }
    /// v1a205 to v1a214: one Goblin sent at a base took nothing, thirty tanks sent at the same took a third of it. The more
    /// that go, the more a party is told to take there; and with no party ended each size stands at its forecast
    #[test]
    fn a_party_is_priced_by_parties_as_strong_as_it() {
        let base = 9000.0;
        let ended: Vec<[f32; 6]> = (0..12).map(|_| [base, 0.0, 50.0, 60.0, 0.0, 60.0]).chain((0..2).map(|_| [base, 3000.0, 900.0, 900.0, 0.0, 9000.0])).collect();
        let told = |each: &[[f32; 6]], party: f32| party_does(each, (0, 1), base, base, party);
        assert!(told(&ended, 9000.0) > 3.0 * told(&ended, 60.0), "{} {}", told(&ended, 9000.0), told(&ended, 60.0));
        assert!(told(&ended, 9000.0) > told(&ended, 2000.0));
        assert_eq!((told(&[], 60.0), told(&[], 9000.0)), (base, base));
    }

    /// v1a201: a dot on a spot was priced by the spot's metal twice, up to 1,649,303. It draws of its spot what a seen
    /// extractor of the same kind does, so both are worth the same
    #[test]
    fn a_dot_on_a_spot_is_priced_as_the_extractor_it_is() {
        let (metal, draw) = (2.24, 0.8);
        let at = Vec3::new(4096.0, 0.0, 4096.0);
        let dot = dot_on_spot(9, at, draw, 110.0);
        assert_eq!(dot.2.map(|x| x * metal), Some(draw * metal));
        assert!(dot.0 == 9 && dot.1 == at && dot.3 == 110.0);
    }

    /// v1a201 f=41190: 50 of ours, 18,496 strong against 9,289, turned down a field whose buildings were worth less than
    /// what we would lose, though we win there: its defenders killed count as well. A field we lose at stays refused
    /// whatever it holds, and so does an empty one whose buildings don't pay for the way
    #[test]
    fn a_goal_counts_the_defenders_it_kills() {
        let value = |d: i32| if d == 1 { 200.0 } else { 450.0 };
        let holders = [(1, 20.0), (2, 4.5)];
        let fell = felled_worth(&holders, value);
        assert_eq!(fell, 6025.0);
        let (razed, loss, held, t) = (2290.0, 4944.0, 2744.0, 60.0);
        assert!(goal_pays(true, razed + fell, loss, held, t) > 0.0);
        assert!(goal_pays(false, razed + fell, loss, held, t) == f32::MIN);
        assert!(goal_pays(true, 50.0 + felled_worth(&[], value), 0.0, 90.0, t) < 0.0);
    }

    /// What a goal's party took counts the armed ones of theirs that fell within its reach, as its forecast does; one that
    /// fell elsewhere, or with no party out, is not its kill
    #[test]
    fn a_goal_is_booked_the_defenders_that_fell_by_it() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let party = || [(at(0.0), 300.0), (at(900.0), 200.0)].into_iter();
        let mut army = Army::default();
        army.raid_killed(at(100.0), 80.0, party());
        assert_eq!(army.raid_razed, 0.0);
        army.raid_open = Some((500.0, 50.0, vec![(7, 60.0)]));
        army.raid_killed(at(1050.0), 80.0, party());
        army.raid_killed(at(500.0), 400.0, party());
        assert_eq!(army.raid_razed, 80.0);
    }

    /// What is kept of the first hunters is what reading them all again gives, in whatever order the numbers are tried; one that
    /// can't catch the raider ends every larger number, and no smaller one (`Firsts`)
    #[test]
    fn the_first_hunters_are_read_once() {
        let at = Vec3::new(1000.0, 0.0, 1000.0);
        let from: Vec<Vec3> = (0..40).map(|i| Vec3::new((i * 977 % 2003) as f32, 0.0, (i * 613 % 1999) as f32)).collect();
        let foe = Vec3::new(400.0, 0.0, 1300.0);
        let time = |i: usize| (i != 30).then_some((i * 7 % 11) as f32);
        let mut kept = Firsts::default();
        let reads = std::cell::Cell::new(0);
        for k in [40, 20, 10, 25, 31, 30, 0, 1, 40] {
            assert_eq!(kept.way(3, k, |i| seg_dist(foe, from[i], at)), way_gap(foe, from[..k].iter().copied(), at), "{k}");
            let there = kept.last_there(k, |i| {
                reads.set(reads.get() + 1);
                time(i)
            });
            assert_eq!(there, (0..k).try_fold(0.0f32, |last, i| Some(last.max(time(i)?))), "{k}");
        }
        assert_eq!(reads.get(), 31, "each once, and none past the one that can't");
    }

    /// v1a150: hunters walked through a force we knew of and that no price held. A foe whose guns cover the way of any of them
    /// is in the fight; one beside the way, out of its reach, is not, however soon it could be there (v1a103's lone Goblin)
    #[test]
    fn a_hunt_counts_the_foes_its_way_passes() {
        let v = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let (at, reach) = (v(3000.0, 0.0), 300.0);
        let hunters = [v(0.0, 0.0), v(0.0, 1500.0)];
        let met = |p: Vec3, n: usize| in_pack(way_gap(p, hunters[..n].iter().copied(), at), reach, 0.0);
        assert_eq!(met(v(1500.0, 200.0), 1), 1.0);
        assert_eq!(met(v(1500.0, 700.0), 1), 0.0);
        // the second hunter comes from elsewhere and passes it
        assert_eq!(met(v(1500.0, 700.0), 2), 1.0);
        // behind them, away from the way
        assert_eq!(met(v(-900.0, 0.0), 2), 0.0);
    }

    /// v1a149 T2 f=58657: buildings worth 8,078 were given up with 2 fighters weighed while a hunt told to gain 235 went on. A
    /// defence takes the hunt that gives up least first and pays for it once; one that gains more than is saved costs that much
    #[test]
    fn a_defence_calls_off_the_hunts_that_gain_least() {
        let gain: BTreeMap<i32, f32> = [(7, 9000.0), (8, 235.0), (9, 500.0)].into();
        let on = vec![(1, 7, 2.0, 100.0), (2, 8, 9.0, 100.0), (3, 8, 5.0, 100.0), (4, 9, 1.0, 100.0)];
        let got: Vec<(i32, f32)> = super::called_off(on.clone(), &gain, &BTreeSet::new()).iter().map(|x| (x.0, x.3)).collect();
        assert_eq!(got, [(3, 235.0), (2, 0.0), (4, 500.0), (1, 9000.0)]);
        // called off already: the rest of it is free; one never told what it gains is not taken
        let got: Vec<(i32, f32)> = super::called_off(on, &[(8, 235.0), (9, 500.0)].into(), &[9].into()).iter().map(|x| (x.0, x.3)).collect();
        assert_eq!(got, [(4, 0.0), (3, 235.0), (2, 0.0), (1, f32::INFINITY)]);
    }
    /// v1a145 T0 18:00-20:00: the pack beside a hunt's raider lost a unit to sight, another's, there all along, weighed
    /// more, and the hunters were sent 1,400 away to it, a new raider every 4 s
    #[test]
    fn a_hunt_keeps_its_hunters_from_what_stood_there() {
        let here: BTreeSet<i32> = [1, 2, 3, 4].into();
        let saw: BTreeSet<i32> = [1, 2, 3, 4].into();
        let other = [(2, 220.0), (3, 220.0), (4, 220.0)];
        assert!(claimed(300.0, came_since(&other, &here, Some(&saw)), false));
        // a lesser raid that is new doesn't take them either
        assert!(claimed(300.0, came_since(&[(5, 200.0)], &[1, 5].into(), Some(&saw)), false));
    }

    /// Two raiders of one pack are one fight: the hunt on the one takes the other's hunters, or neither wins it
    #[test]
    fn one_pack_is_hunted_together() {
        let (a, b) = ([(1, 220.0), (2, 220.0)], [(2, 220.0)]);
        assert!(one_fight((1, &a), (2, &b)) && one_fight((2, &b), (1, &a)));
        assert!(!claimed(440.0, 0.0, one_fight((2, &b), (1, &a))));
        assert!(!one_fight((1, &a), (3, &[(3, 220.0)])));
    }

    /// The opposite case: a push that marched onto our side since outweighs the small raid, and takes its hunters, also one
    /// known before while it stood on theirs (it is not in what the hunt was weighed on)
    #[test]
    fn a_push_that_came_since_takes_the_hunters() {
        let saw: BTreeSet<i32> = [1].into();
        let push = [(7, 600.0), (8, 600.0)];
        assert!(!claimed(300.0, came_since(&push, &[1, 7, 8].into(), Some(&saw)), false));
        // still on their side it has not come
        assert!(claimed(300.0, came_since(&push, &[1].into(), Some(&saw)), false));
    }

    /// Those beside a fight go into it where together they win it in time worth it, the far ones only while it lasts; nobody into one that
    /// all of them lose, nor many seconds for a foe worth little
    #[test]
    fn who_stands_beside_a_fight_goes_into_it() {
        // three of theirs: won by more than three, the quicker the more there are
        let fight = |us: &[(i32, f32)], _: f32| {
            let n: f32 = us.iter().map(|u| u.1).sum();
            (n > 3.0).then(|| 30.0 / n)
        };
        let near = [(0.0, 1, 1.0), (1.0, 1, 1.0), (2.0, 1, 1.0), (3.0, 1, 1.0), (5.0, 1, 1.0), (40.0, 1, 1.0)];
        let (n, secs, _) = super::who_goes_in(&near, 400.0, &|_| 1.0, &fight).unwrap();
        assert_eq!(n, 5, "one is in it, four come, the one 40 s away does not");
        assert!((secs - 9.0).abs() < 0.01, "{secs}");
        assert!(super::who_goes_in(&near[..3], 400.0, &|_| 1.0, &fight).is_none(), "lost by all of them");
        assert!(super::who_goes_in(&near, 20.0, &|_| 1.0, &fight).is_none(), "not worth their time");
    }

    /// Three of theirs in it and two a little way off: who beats three alone has five to beat, as its fight lasts long enough for them to come;
    /// and the opposite: one over before they are there is fought against the three
    #[test]
    fn theirs_come_to_a_fight_too() {
        let of = |us: f32| move |n: usize| (us > 3.0 + n as f32).then(|| 60.0 / us);
        assert_eq!(super::with_latecomers(&[10.0, 12.0], 0.0, &of(4.0)), None);
        assert_eq!(super::with_latecomers(&[10.0, 12.0], 0.0, &of(6.0)), Some(10.0), "four of them by then, and it is won");
        assert_eq!(super::with_latecomers(&[30.0, 32.0], 0.0, &of(4.0)), Some(15.0));
    }

    /// A hunter for `go_in_together`
    fn hunter(id: i32, left: f32, secs: f32, held: bool) -> Hunter {
        Hunter { id, left, secs, held }
    }

    /// v1a234, v1a232, v1a231: 37-39% of a hunt joined with allies were there at the first contact, each player's hunters
    /// waiting for the last of their own only. Ours (1, 2) wait for the ally's (9), the farthest, each as long as it is ahead of it.
    /// The opposites: our own last waits for nobody nearer, and with no ally ours wait for our own last
    #[test]
    fn hunters_wait_for_the_last_whoever_owns_it() {
        let ours = [hunter(1, 4.0, 1.0, false), hunter(2, 9.0, 6.0, false)];
        let row = Hunter::of_row(&hunter(9, 20.0, 17.0, false).row(55));
        assert_eq!(row, (55, hunter(9, 20.0, 17.0, false)));
        let all: Vec<Hunter> = ours.into_iter().chain([row.1]).collect();
        assert_eq!(go_in_together(&all, 10.0, 2.0), [(1, 16.0), (2, 11.0)].into());
        assert_eq!(go_in_together(&ours, 10.0, 2.0), [(1, 5.0)].into());
        let near = [ours[0], ours[1], hunter(9, 5.0, 2.0, false)];
        assert_eq!(go_in_together(&near, 10.0, 2.0), [(1, 5.0), (9, 4.0)].into());
        // less than a look ahead is not worth two orders
        assert!(go_in_together(&[hunter(1, 8.0, 5.0, false), ours[1]], 10.0, 2.0).is_empty());
    }

    /// v1a139 T1 f=49747-50385: hunters 18 s from their raider turned back round their own tail while two allies' bases fell. That
    /// far off they walk on
    #[test]
    fn hunters_far_from_the_foe_walk_on() {
        let us = [hunter(1, 18.0, 15.0, false), hunter(2, 20.0, 17.0, false), hunter(3, 30.0, 27.0, false)];
        assert!(go_in_together(&us, 10.0, 2.0).is_empty());
    }

    /// v1a139 T1: half the waits were for a hunter itself held, so neither walked
    #[test]
    fn no_hunter_waits_for_one_that_is_held() {
        let us = [hunter(1, 8.0, 5.0, false), hunter(2, 20.0, 17.0, false), hunter(3, 30.0, 27.0, true)];
        assert_eq!(go_in_together(&us, 10.0, 2.0), [(1, 12.0)].into());
    }

    /// The opposite, sims ht0 f=17197-18150 and seed_od21_1 f=33120-36540: hunters that went in as each came died one by
    /// one. Near the foe they still wait for the last, and one in reach already fights
    #[test]
    fn hunters_near_the_foe_go_in_together() {
        let us = [hunter(1, 0.0, -3.0, false), hunter(2, 5.0, 2.0, false), hunter(3, 9.0, 6.0, false), hunter(4, 25.0, 22.0, false)];
        assert_eq!(go_in_together(&us, 10.0, 2.0), [(2, 20.0), (3, 16.0)].into());
    }

    /// v1a131: a raider was told to deny every spot of the map's half, under anyone's extractor or none. It denies the free
    /// ones in its reach (rs108: two Grunts held our constructors off our spots for minutes), none that is far or taken
    #[test]
    fn a_raider_denies_the_free_spots_in_its_reach() {
        let at = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        let spots = [(at(100.0), 2.0), (at(500.0), 2.0), (at(900.0), 2.0), (at(5000.0), 2.0)];
        let free = free_spots(spots.into_iter(), &[at(510.0)], 80.0);
        assert_eq!(free.len(), 3, "the one under an extractor is no loss: {}", free.len());
        assert_eq!(denied_by(&free, at(0.0), 1000.0), 4.0);
        assert_eq!(denied_by(&free, at(3000.0), 1000.0), 0.0);
    }

    /// v1a131: 1,593 of 1,679 hunts caught nothing, most of them far off, and a near raider was priced by the same share.
    /// Raiders caught near and lost far: the near hunt is worth more than the far one, the strong one than the even one.
    /// The opposite: far hunts lost, however many, leave a near one well worth sending; and nothing known is no certainty
    #[test]
    fn a_hunt_is_weighed_by_the_hunts_like_it() {
        let near = super::Hunted { secs: 5.0, over: 2.0, caught: true, ..Default::default() };
        let far = super::Hunted { secs: 50.0, over: 1.1, ..Default::default() };
        let book: std::collections::VecDeque<_> = std::iter::repeat_n(near, 5).chain(std::iter::repeat_n(far, 40)).collect();
        let at = |secs, over| super::catch_share(&book, secs, over);
        assert!(at(5.0, 2.0) > 3.0 * at(50.0, 1.1), "{} {}", at(5.0, 2.0), at(50.0, 1.1));
        assert!(at(20.0, 2.0) > at(20.0, 1.1));
        assert!(at(5.0, 2.0) > 0.5);
        let none = super::catch_share(&Default::default(), 5.0, 2.0);
        assert!(none > 0.0 && none < 1.0, "{none}");
    }

    /// v1a193: hunts were told their raider's whole pack dead and killed a fiftieth of it, and raiders others killed counted as
    /// caught. Small packs that lived make the next small pack little; of an army they say little (v1a211: 7,868 at 0.05), and
    /// large packs that lived make an army little too. What others kill is no catch
    #[test]
    fn a_pack_counts_at_what_hunters_killed_of_packs_like_it() {
        let end = |pack, killed| super::Hunted { secs: 10.0, over: 2.0, pack, killed, ..Default::default() };
        let book = |h| std::iter::repeat_n(h, 10).collect::<std::collections::VecDeque<_>>();
        let share = |b: &_, pack| super::pack_share(b, 10.0, 2.0, pack);
        let large = book(end(8000.0, 100.0));
        let small = book(end(500.0, 10.0));
        assert!(share(&small, 500.0) < 0.15, "{}", share(&small, 500.0));
        assert!(share(&small, 8000.0) > 0.5, "{}", share(&small, 8000.0));
        assert!(share(&large, 8000.0) < 0.15);
        let dead = book(end(500.0, 500.0));
        assert!(share(&dead, 500.0) > 0.95);

        // hunters 1 and 2 on raider 9; unit 3 on none
        let mut a = super::Army::default();
        a.hunt = [(1, 9), (2, 9)].into();
        a.hunted.insert(9, super::Hunted::default());
        a.last_hit = [(9, 3), (8, 1)].into();
        a.hunt_killed(9, 50.0);
        a.hunt_killed(8, 70.0);
        let h = a.hunted[&9];
        assert!(!h.caught && h.killed == 70.0, "{h:?}");
        a.last_hit.insert(9, 1);
        a.hunt_killed(9, 50.0);
        assert!(a.hunted[&9].caught);
    }

    /// v1a268 20:41, the medians told: pack 10,066, what they raze 3,852, fight 7,501, time away 5,240. At work in the base they are
    /// fought; the opposite: on their way past it, remembered as raiders that run, they are not
    #[test]
    fn a_pack_at_work_is_met() {
        let goes = |works| {
            let (s, l) = at_share(193.0, 10_066.0, 3852.0, 193.0, 7501.0, 5240.0, met_shares(works, || (0.03, 0.11)));
            s > l
        };
        assert!(goes(true) && !goes(false));
    }

    /// v1a268 20:41: a fighter beside the base is no reason not to send it; the opposite, a tower there holds without being asked
    #[test]
    fn only_what_stands_holds_unasked() {
        let gun = || Def { weapons: vec![crate::defs::Weapon { damages: vec![10.0], ..Default::default() }], ..Default::default() };
        let (tower, fighter) = (gun(), Def { mobile: true, speed: 60.0, ..gun() });
        assert!(tower.is_armed() && super::holds_unasked(&tower));
        assert!(!super::holds_unasked(&fighter));
    }

    /// v1a268: lone scouts razed nothing of what they were told, packs of forty all of it. The next forty are told the base whole,
    /// and hunted for it at the chance to meet the pack; the opposite: the next scout is told next to nothing
    #[test]
    fn a_pack_in_the_base_is_no_scout() {
        let mut r = super::Razes::default();
        for id in 0..100 {
            r.tell(id, 0, 10_000.0, 100.0, 1.0);
        }
        for id in 100..140 {
            r.tell(id, 0, 13_000.0, 100.0, 40.0);
            r.razed(id, 13_000.0 / 40.0);
        }
        r.close(3000, |_| false);
        let (pack, scout) = (r.share(3000, 13_000.0, 40.0), r.share(3000, 10_000.0, 1.0));
        assert!(pack > 0.25 && scout < 0.05, "{pack} {scout}");
        let raze = |x: f32| at_share(0.0, 9_500.0, x, 500.0, 0.0, 0.0, (0.03, 0.3)).0 - at_share(0.0, 9_500.0, 0.0, 500.0, 0.0, 0.0, (0.03, 0.3)).0;
        assert!((raze(13_000.0) - 13_000.0 * 0.2865).abs() < 1.0);
    }

    /// A post is told the first building whole and the rest at what raiders have razed; the opposite: raiders that raze all
    #[test]
    fn a_post_saves_what_raiders_do_raze() {
        // v1a193: raiders told to raze far more than they did; the base razed for real (rs071: 4,806 metal) counts whole
        let mut idle = super::Razes::default();
        assert_eq!(idle.post_save(0, 200.0, 5000.0), 5000.0, "the first raider counts in full");
        for id in 0..50 {
            idle.tell(id, 0, 5000.0, 600.0, 1.0);
        }
        let quiet = idle.post_save(18000, 200.0, 5000.0);
        assert!(quiet > 200.0 && quiet < 500.0, "{quiet}");
        for id in 0..50 {
            idle.razed(id, 5000.0);
        }
        assert_eq!(idle.post_save(18000, 200.0, 5000.0), 5000.0, "a base that is razed is worth a post");
    }

    /// v1a131: 348 raiders told to raze 857,608 razed 18,868, and each next one was told its whole tour again. Raiders that
    /// razed little make the next one's told tour little. The opposite: the first raider counts in full, and raiders that do
    /// raze what they were told (sim gh3's Incisor, eight extractors in 80 s) keep the tour whole
    #[test]
    fn a_raider_razes_what_raiders_have_razed() {
        let mut idle = super::Razes::default();
        assert_eq!(idle.share(0, 1000.0, 1.0), 1.0);
        let mut real = super::Razes::default();
        for id in 0..20 {
            idle.tell(id, 0, 1000.0, 100.0, 1.0);
            real.tell(id, 0, 1000.0, 100.0, 1.0);
            real.razed(id, 1000.0);
        }
        idle.razed(3, 500.0);
        // one never told of is no part of it
        idle.razed(99, 50_000.0);
        assert!(idle.share(3000, 1000.0, 1.0) < 0.1, "{}", idle.share(3000, 1000.0, 1.0));
        assert_eq!(real.share(3000, 1000.0, 1.0), 1.0);
        // one gone half way is held to half its tour
        idle.close(1500, |id| id != 0);
        assert!((idle.told_by(3000) - 19_500.0).abs() < 1.0, "{}", idle.told_by(3000));
    }

    /// v1a195: `no free` was why 45 of 63 raiders were left to 10:00, their hunters at posts. A post against the raider's own
    /// group costs a hunt nothing; one against another raider costs what it saves, once however many of it go, so that a
    /// lone scout empties none
    #[test]
    fn a_hunt_pays_for_the_posts_it_empties() {
        let save = |k: &(i32, Option<i32>)| if k.0 == 7 { 900.0 } else { 400.0 };
        let group = |e: i32| e == 7 || e == 8;
        assert_eq!(posts_left([(7, Some(1)), (8, None)].iter(), group, save), 0.0);
        assert_eq!(posts_left([(9, Some(1)), (9, Some(1)), (7, None)].iter(), group, save), 400.0);
        assert_eq!(posts_left([].iter(), group, save), 0.0);
    }

    /// v1a160: raiders in the left corner were refused by four teams one by one. A post calls the allies' free fighters
    /// there in time, nearest first; none at a post or on a hunt, called already, too late, or that can't come
    #[test]
    fn a_post_calls_the_allies_free_fighters_in_time() {
        let at = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        let free = [(1, 7, at(30.0), -1), (2, 7, at(10.0), -1), (3, 7, at(5.0), -2), (4, 7, at(5.0), 55), (5, 7, at(90.0), -1), (6, 7, at(6.0), -1), (7, 8, at(1.0), -1)];
        let walk = |k: i32, p: Vec3| (k == 7).then_some(p.x);
        assert_eq!(called_to_post(&free, &BTreeSet::from([6]), 60.0, walk), vec![(2, 7, 10.0), (1, 7, 30.0)]);
        assert!(called_to_post(&free, &BTreeSet::new(), 1.0, walk).is_empty(), "nobody is there in time");
    }

    /// A joint post is told to our allies as a joint hunt is, and one that is over calls nobody
    #[test]
    fn a_joint_post_is_told_to_the_allies() {
        let mut a = Army::default();
        a.led.insert(55, (None, vec![7]));
        let at = Vec3 { x: 1352.0, y: 0.0, z: 4264.0 };
        a.post_led.borrow_mut().insert((66, Some(3)), (at, 1500, vec![(8, 1), (9, 1)]));
        let hunt = [7.0, 55.0, 0.0, 0.0, -1.0, -1.0];
        assert_eq!(a.calls(), [hunt, [8.0, 66.0, 1352.0, 4264.0, 1500.0, -1.0], [9.0, 66.0, 1352.0, 4264.0, 1500.0, -1.0]].concat());
        assert_eq!(a.called_to_posts(), BTreeSet::from([8, 9]));
        a.post_led.borrow_mut().clear();
        assert_eq!(a.calls(), hunt);
    }

    /// A called unit goes when it is free, and never off a hunt, raid or scouting trip it is on
    #[test]
    fn a_called_fighter_goes_only_when_free() {
        assert!(answers(true, false, false));
        assert!(!answers(true, true, false), "on another errand");
        assert!(!answers(false, false, false), "lost, or no longer the army's");
        assert!(!answers(true, false, true), "we hunt that raider ourselves");
    }

    /// v1a126: the count that goes is the one worth most, not the fewest that win; the opposite: where each one more costs more
    /// than it saves, the fewest go
    #[test]
    fn more_than_the_fewest_go_where_they_are_worth_it() {
        let best_at = |b: usize| move |k: usize| -(k as f32 - b as f32).abs();
        assert_eq!(hunters_sent(3, 12, best_at(8)), 8, "the count worth most");
        assert_eq!(hunters_sent(3, 12, best_at(20)), 12, "no more than there are");
        assert_eq!(hunters_sent(3, 12, best_at(1)), 3, "each one more costs more than it saves");
        assert_eq!(first_sent(3, 12, || false, best_at(8)), 8, "the fewest don't pay: more are asked before it is left");
        assert_eq!(first_sent(3, 12, || true, best_at(8)), 3, "the fewest pay: the rest stay free for the other raiders");
    }

    /// v1a125: a pack razing a base is hunted though few raiders are caught; a fight that costs more than all it saves,
    /// or a walk that costs more than the share of it, is not
    #[test]
    fn a_hunts_fight_is_paid_only_when_it_is_fought() {
        let goes = |saved, fight, away| {
            let (s, l) = at_share(saved, 0.0, 0.0, 500.0, fight, away, (0.14, 0.14));
            s > l
        };
        assert!(goes(6464.0, 1401.0, 295.0), "the medians of the raiders refused in v1a125");
        assert!(!goes(1401.0, 6464.0, 0.0), "a fight that costs more than it saves");
        assert!(!goes(13805.0, 7430.0, 1400.0), "a walk that costs more than the share of the fight brings");
    }

    /// v1a123: a foe the hunt was weighed against comes into sight, and the hunt stands
    #[test]
    fn a_foe_counted_in_the_fight_is_no_news() {
        let saw = counted([(1, 300.0, 600.0, 0.0), (2, 2000.0, 600.0, 0.0), (3, 300.0, 600.0, 1200.0)].into_iter());
        assert!(saw.contains(&1));
        // the opposite cases: too far off to be counted then, or counted in part, its place unsure
        assert!(!saw.contains(&2));
        assert!(!saw.contains(&3));
        assert!(!hunt_stands(90, 47.0, &[(300.0, 600.0)], false, || false), "one not counted, now in the fight, is news");
    }

    /// v1a123 f=40657: only lent units are left on the raider, so our call for it is over; with one of our own on it, it stands
    #[test]
    fn a_call_is_over_once_only_lent_units_hunt_its_raider() {
        let hunt = BTreeMap::from([(1, 22920), (2, 22920), (3, 500)]);
        assert!(!hunted_by_own(&hunt, &BTreeMap::from([(1, 22920), (2, 22920)])).contains(&22920));
        // the opposite cases: one of our own still hunts it, and a hunt with nothing lent
        assert!(hunted_by_own(&hunt, &BTreeMap::from([(1, 22920)])).contains(&22920));
        assert!(hunted_by_own(&hunt, &BTreeMap::new()).contains(&500));
    }

    // The failure it holds off (v1a192 22:03-26:30): foes in an ally's base counted at our own quiet extractor
    #[test]
    fn a_foe_in_an_allys_base_is_met_there() {
        let at = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let own = [at(6670.0, 400.0), at(6300.0, 1400.0)];
        let ally = [(at(7900.0, 2250.0), 0), (at(7600.0, 2500.0), 0), (at(5200.0, 2650.0), 1)];
        assert_eq!(breached(at(7700.0, 2700.0), &own, &ally), Some(0));
        assert_eq!(breached(at(5300.0, 2900.0), &own, &ally), Some(1));
        // the opposite cases: nearer a building of ours, and no ally at all
        assert_eq!(breached(at(6350.0, 1500.0), &own, &ally), None);
        assert_eq!(breached(at(7700.0, 2700.0), &own, &[]), None);
    }

    /// A foe razing an ally's outer field goes on to the ally's base and to ours, as it does from a field of ours: both are at
    /// stake there (v1a195 24:45: T3's falling base told 3,140, an empty stretch of T1's 34,389). What it can't reach within
    /// the horizon is not, and the front it stands at isn't counted twice
    #[test]
    fn a_foe_in_an_allys_base_goes_on_from_there() {
        let at = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        let all = both_fronts(&[(at(3000.0), 5000.0)], &[at(0.0), at(1000.0)], [(1000.0, 0), (8000.0, 1), (2000.0, 1)].into_iter());
        assert_eq!(all[2].1, 10000.0);
        // 50 a second over 100 s: 5,000 is as far as it comes
        let on = walks_on(at(0.0), Some(1), &all, 50.0, 100.0);
        assert_eq!(on.iter().map(|x| x.1).collect::<Vec<_>>(), vec![2, 0]);
        assert!((on[0].0 - 8000.0).abs() < 1.0 && (on[1].0 - 2000.0).abs() < 1.0);
        // one too slow to get to either within the horizon threatens only what it stands at
        assert!(walks_on(at(0.0), Some(1), &all, 5.0, 100.0).is_empty());
    }

    /// v1a206 23:56: a few of theirs at a far extractor of an ally's outbid the many in the base beside the body, because our own
    /// long walk there gave them longer to raze and to walk on. The base wins now; the same many at the far place still draw us
    #[test]
    fn a_long_walk_of_ours_adds_nothing_to_save() {
        let at = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        // the base beside the body (14 s off), the far extractor (144 s off), and the base 7,000 on from the extractor
        let all = [(at(7000.0), 60_000.0), (at(0.0), 2_900.0), (at(7300.0), 150_000.0)];
        let delay = answer_time([14.0f32, 144.0].into_iter());
        let stake = |k: usize, rate: f32| {
            let on: f32 = walks_on(all[k].0, Some(k), &all, 50.0, delay).iter().filter(|x| x.1 != 1).map(|x| x.0).sum();
            (all[k].1 + on).min(rate * delay)
        };
        let (few, many) = (1_200.0, 7_000.0);
        assert!(stake(0, many) > 10.0 * stake(1, few), "{} {}", stake(0, many), stake(1, few));
        // the opposite: as many at a far base as at none near is still worth going to
        assert!(stake(2, many) > stake(0, few), "{} {}", stake(2, many), stake(0, few));
        assert_eq!(answer_time(std::iter::empty()), 0.0);
    }

    // The failure it holds off (v1a162): T3's body sent to the bottom base at 15:33 was turned to the far north at 15:43
    #[test]
    fn a_body_ends_its_walk_to_a_front() {
        let at = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let (bottom, north) = (at(2648.0, 6728.0), at(2680.0, 632.0));
        let from = at(3200.0, 2400.0);
        // each front: what is met there now, and what could come to the bottom one
        let go = |to, at, met: (f32, f32), could: f32, pays| kept_front(to, at, 400.0, &[(bottom, met.0, could), (north, met.1, met.1)], 1, |_| pays).0;
        assert_eq!(go(Some(bottom), from, (3000.0, 1000.0), 3000.0, true), 0);
        // an open gap: nobody is met there yet, and one foe seen elsewhere (v1a208 10:17)
        assert_eq!(go(Some(bottom), from, (0.0, 160.0), 3000.0, true), 0);
        // the line's stretch is worked out again beside where it was, a little or 1,200 off
        assert_eq!(go(Some(at(2632.0, 6700.0)), from, (0.0, 1000.0), 3000.0, true), 0);
        assert_eq!(go(Some(at(3800.0, 6300.0)), from, (0.0, 1000.0), 3000.0, true), 0);
        // the opposite cases: more of theirs comes elsewhere than could come there, it no longer pays, it is there already,
        // it is no front any more (the nearest is as far as the walk was), and one sent nowhere
        assert_eq!(go(Some(bottom), from, (1000.0, 3500.0), 3000.0, true), 1);
        assert_eq!(go(Some(bottom), from, (3000.0, 1000.0), 3000.0, false), 1);
        assert_eq!(go(Some(bottom), at(2700.0, 6500.0), (3000.0, 1000.0), 3000.0, true), 1);
        assert_eq!(kept_front(Some(at(700.0, 2900.0)), from, 400.0, &[(bottom, 0.0, 9.0), (at(7000.0, 800.0), 0.0, 9.0)], 1, |_| true), (1, "gone"));
        assert_eq!(go(None, from, (3000.0, 1000.0), 3000.0, true), 1);
    }

    /// Forge, 2026-12-30, 47:02: a goal may take the fighters on hunts and is charged each hunt once. The opposite: one on its way
    /// to be mended or lent to an ally is not taken, and a party with no hunter in it is charged nothing
    #[test]
    fn a_goal_may_call_the_hunters_and_pays_their_hunts() {
        let mut army = super::Army::default();
        army.members.extend([1, 2, 3, 4, 5]);
        army.hunt.extend([(2, 90), (3, 90), (4, 91), (5, 92)]);
        army.hunt_gain.extend([(90, 300.0), (91, 50.0), (92, -20.0)]);
        army.lent.insert(4, (0, Vec3::default()));
        let go: Vec<i32> = (1..=5).filter(|u| army.may_go(u)).collect();
        assert_eq!(go, [1, 2, 3, 5]);
        assert_eq!(super::hunts_cost(&go, &army.hunt, &army.hunt_gain), 300.0);
        assert_eq!(super::hunts_cost(&[1], &army.hunt, &army.hunt_gain), 0.0);
    }

    /// v1a257 16:19: their Commander at 4 % of its health is beaten by the seven that a whole one beats, 2,308 to 1,376. The opposites: at half
    /// its health it isn't, nor by hunters at 4 % themselves, and one whose health was never read counts whole
    #[test]
    fn a_wounded_foe_is_weighed_by_the_health_it_has() {
        let (us, them) = (1376.0, 2308.0);
        assert!(us > them * super::stands_for(0.04 * 3700.0, 3700.0));
        assert!(us < them * super::stands_for(0.5 * 3700.0, 3700.0));
        assert!(us * super::stands_for(40.0, 1000.0) < them * super::stands_for(0.04 * 3700.0, 3700.0));
        assert_eq!(super::stands_for(0.0, 3700.0), 1.0);
    }

    /// An economy that snowballs makes more now than its mean: 8 times as much at twice the time is the third power, three times the mean. The
    /// opposite: one that makes as much every minute, or stops, is read at its mean, and so is one we have no look at half the time of
    #[test]
    fn a_growing_army_is_made_faster_than_its_mean() {
        let pace = |made: &dyn Fn(f32) -> f32| {
            let mut book = std::collections::VecDeque::new();
            let p = (1..=40).map(|i| super::made_pace(&mut book, 0.0, i as f32 * 60.0, made(i as f32 * 60.0), 60.0)).last().unwrap();
            assert!(book.len() <= 22, "{}", book.len());
            p
        };
        let near = |a: f32, b: f32| (a / b - 1.0).abs() < 0.01;
        assert!(near(pace(&|t| 1.0e-5 * t.powi(3)), 3.0e-5 * 2400.0f32.powi(2)));
        assert!(near(pace(&|t| 50.0 * t), 50.0));
        assert!(near(pace(&|t| 50.0 * t.min(600.0)), 12.5));
        assert!(near(super::made_pace(&mut Default::default(), 0.0, 600.0, 6000.0, 60.0), 10.0));
    }

    /// v1a256 30:00-42:00: a party of 5 with 400 s to walk for 300 gives way to a large goal of 9,000 in 400 s, and pays for it once
    /// however many go. The opposite: with 4 s left it is worth 30,000 to them, so it is finished first; a goal none of them is on is free
    #[test]
    fn a_larger_goal_calls_off_a_small_one_but_not_one_about_to_arrive() {
        let mut p = super::Party { raid_pays: (300.0, 12_000), ..Default::default() };
        // (400 s left at frame 0, and the new one takes 400)
        p.raid.extend((1..=4).map(|u| (u, Vec3::default())));
        p.raid_allies.insert(5, (7, Vec3::default()));
        let mut army = super::Army::default();
        army.members.extend(1..=4);
        army.goal = p;
        assert!(army.may_go(&1));
        let cost = |ids: &[i32], f| super::goal_cost(ids, Some(&army.goal), 400.0, f, true, 1.0).round();
        let needs = |ids: &[i32]| super::goal_cost(ids, Some(&army.goal), 400.0, 0, false, 1.0);
        assert_eq!((cost(&[1, 2, 5, 9, 10, 11, 12], 0), cost(&[5, 9], 0), super::goal_cost(&[9], None, 400.0, 0, false, 1.0)), (300.0, 300.0, 0.0));
        // done later than the one out, it waits, however much it brings (v1a273 T1 23:08: 154 s left, the new one needs 269)
        assert_eq!(cost(&[1, 9], 11_880), f32::INFINITY);
        assert_eq!(cost(&[9, 10], 3), f32::INFINITY);
        // one over its time bars nothing, its own units are free too (v1a274 T1)
        assert_eq!((cost(&[1, 9], 12_000), super::goal_cost(&[1, 2], Some(&army.goal), 400.0, 12_030, false, 1.0)), (0.0, 0.0));
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1, 9], 0), 400.0) > 0.0);
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1, 9], 11_880), 400.0) < 0.0);
        // v1a257: the same units with a farther goal are no larger attack, nor are they with one more (v1a258 29:10, 80 and 2)
        assert!(super::goal_pays(true, 9000.0, 1000.0, needs(&[1, 2, 5]), 400.0) < 0.0);
        assert!(super::goal_pays(true, 9000.0, 1000.0, needs(&[1, 2, 3, 4, 5, 9]), 400.0) < 0.0);
        // v1a271: nor twice as many that don't win without them; one that takes none of them is only charged what theirs brings
        assert!(super::goal_pays(true, 9000.0, 1000.0, needs(&[1, 2, 3, 4, 5, 9, 10, 11, 12, 13, 14]), 400.0) < 0.0);
        assert_eq!(needs(&[9, 10]), 300.0);
        // v1a274 139:39: a smaller one doesn't take its place, one as large does; the dead count no more, and over its time it bars nobody
        army.goal.raid_open = Some((0.0, 0.0, vec![(1, 100.0), (2, 100.0), (77, 500.0)]));
        let of = |m: f32, f| super::goal_cost(&[9], Some(&army.goal), 400.0, f, true, m);
        assert_eq!((of(199.0, 0), of(200.0, 0), of(1.0, 12_000)), (f32::INFINITY, 300.0, 0.0));
    }

    /// v1a274, Player 3's attack of 90:45: joined 18 times, and each time it was due that much later. Joined, it is larger and as due as before
    #[test]
    fn an_attack_joined_is_due_when_it_was() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let mut p = super::Party { raid_pays: (300.0, 12_000), raid_at: at(900.0), raid_leg: Some(at(500.0)), ..Default::default() };
        p.raid.insert(1, at(900.0));
        p.raid_open = Some((0.0, 0.0, vec![(1, 100.0)]));
        p.joined_by(&[2], &[(3, (7, at(5.0)))], vec![(2, 50.0), (3, 25.0)]);
        assert_eq!(p.raid_pays, (300.0, 12_000));
        assert_eq!((p.left_m(), p.raid[&2], p.has(3), p.raid_leg, p.raid_legs.front().copied()), (175.0, at(900.0), true, None, Some(at(500.0))));
    }

    /// Forge, 2026-12-30: an army with nothing to walk to stays where it is, and one outgunned steps back out of their reach, not
    /// home. The opposite: where nothing on the way is safe it does go home
    #[test]
    fn an_army_steps_back_no_farther_than_it_must() {
        let (front, home) = (Vec3 { x: 3000.0, y: 0.0, z: 5000.0 }, Vec3 { x: 7000.0, y: 0.0, z: 5000.0 });
        assert_eq!(falls_back(front, home, 300.0, |_| true), front);
        let back = falls_back(front, home, 300.0, |p| p.x > 3900.0);
        assert!(back.x > 3900.0 && back.x < 4300.0, "{back:?}");
        assert_eq!(falls_back(front, home, 300.0, |_| false), home);
    }


    // The failure it holds off (v1a208 11:26): two of T1's ten sent after a raider, and the other eight turned from the gap
    #[test]
    fn a_raider_ends_no_walk_of_the_rest() {
        let (gap, east) = (Vec3 { x: 1352.0, y: 0.0, z: 4264.0 }, Vec3 { x: 5568.0, y: 0.0, z: 1904.0 });
        assert_eq!(walk_after(Some(gap), "intercept", Some(east)), Some(gap));
        // the opposite: a front chosen anew is the walk from then on, and no front or a retreat ends it
        assert_eq!(walk_after(Some(gap), "defend", Some(east)), Some(east));
        assert_eq!(walk_after(Some(gap), "defend", None), None);
        assert_eq!(walk_after(Some(gap), "retreat", Some(east)), None);
    }

    // The failure it holds off (v1a208 10:00-13:00): the armies of T1 and T3, 6,000 away, walked to the gap beside T0's base
    #[test]
    fn a_front_an_ally_goes_to_needs_only_the_rest() {
        let at = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let (gap, east) = (at(1352.0, 4264.0), at(7024.0, 3200.0));
        let aims = [(1, at(1793.0, 2302.0), gap), (1, at(1800.0, 2300.0), at(1376.0, 4100.0)), (2, at(1300.0, 4000.0), east)];
        // the two sent there, not the one that stands beside it and is sent away
        assert_eq!(bound_there(&aims, gap, 400.0).len(), 2);
        assert_eq!(bound_there(&aims, east, 400.0), vec![(at(1300.0, 4000.0), 2)]);
        // so a gap they hold draws no more of us, and one they can't hold does
        let share = |us: f32, them: f32| us * us / (us * us + them * them);
        let part = |bound: f32, them: f32| crate::brain::line::part(bound, bound + 1000.0, 1000.0, 0.0, them, &share);
        assert!(part(3000.0, 500.0) < 0.02 && part(300.0, 1500.0) > 0.25, "{} {}", part(3000.0, 500.0), part(300.0, 1500.0));
    }

    // The failure it holds off (v1a80 replayed to 31:11): each front of ours walked to every other front, those that could
    // not be taken too. The same choice as weighing them all, and those that can't win not weighed
    #[test]
    fn what_cant_win_is_not_weighed() {
        let worth = |k: usize| ((k * 37) % 50) as f32 - 10.0;
        let most: Vec<f32> = (0..50).map(|k| worth(k) + (k % 3) as f32).collect();
        let mut asked = 0;
        let got = best_first(&most, |k| { asked += 1; (worth(k), k) });
        assert_eq!(got, (0..50).filter(|&k| worth(k) > 0.0).max_by(|&a, &b| worth(a).total_cmp(&worth(b))));
        assert!(asked < 6, "{asked} weighed of 50");
        // the opposite: where the most says nothing, every one that could win is weighed, and none worth nothing is taken
        asked = 0;
        assert_eq!(best_first(&[9.0; 20], |k| { asked += 1; (if k == 7 { 8.0 } else { 1.0 }, k) }), Some(7));
        assert_eq!(asked, 20);
        assert_eq!(best_first(&[5.0, 5.0], |k| (-1.0, k)), None);
    }

    // The failure it holds off (v1a80 replayed to 14:00): every raider walked to every building of ours, for the few it
    // can kill inside the horizon. The same order as sorting every walk, and the far ones not asked
    #[test]
    fn the_nearest_stops_are_found_without_walking_to_all() {
        let line = |i: usize| ((i * 37) % 200) as f32;
        let walk = |i: usize| line(i) * if i % 5 == 0 { 3.0 } else { 1.0 };
        let mut all: Vec<(f32, usize)> = (0..200).map(|i| (walk(i), i)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let asked = std::cell::Cell::new(0);
        let mut got = Vec::new();
        by_walk(200, line, |i| { asked.set(asked.get() + 1); walk(i) }, |w, i| { got.push((w, i)); got.len() < 10 });
        assert_eq!(got, all[..10]);
        assert!(asked.get() < 20, "{} walks for 10 stops of 200", asked.get());
        // the opposite: read to the end, it is every place, in order
        got.clear();
        by_walk(200, line, walk, |w, i| { got.push((w, i)); true });
        assert_eq!(got, all);
        // and places whose line says nothing (a cliff before each) are all walked to: none is guessed
        asked.set(0);
        by_walk(200, |_| 0.0, |i| { asked.set(asked.get() + 1); walk(i) }, |_, _| false);
        assert_eq!(asked.get(), 200);
    }

    /// The stops, each somewhere: `tour_takes` reads no place
    fn at<const N: usize>(s: [Stop; N]) -> [(Stop, Vec3); N] {
        s.map(|s| (s, Vec3::default()))
    }

    // The failure it holds off (played, sim pine_q3e61_4): every raider looked at walked to every building it had the time
    // for, where only the first it takes, or what it takes before our guards end its tour, was read
    #[test]
    fn a_raider_is_walked_no_further_than_its_way_is_read() {
        let place = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        // twenty buildings on a line, 10 s apart, 5 s to kill each; the first two held by slow guns, the fifth by a fast one
        let near: Vec<(f32, f32, Vec3, f32)> = (1..=20).map(|k| (5.0, 100.0, place(k as f32 * 10.0), 0.0)).collect();
        let holds = |p: Vec3| if p.x <= 20.0 { Held::Round } else if p.x == 50.0 { Held::Ends } else { Held::Open };
        let walks = std::cell::Cell::new(0);
        let go = |h: f32, first: bool, holds: &dyn Fn(Vec3) -> Held| {
            walks.set(0);
            let s = raid_stops(&near, h, first, |p| p.x, |p| { walks.set(walks.get() + 1); p.x }, |q, p| q.d2(&p), holds);
            (s, walks.get())
        };
        // where it goes: the third, the first it takes
        let (s, n) = go(10_000.0, true, &holds);
        assert_eq!((s.last().map(|s| s.1.x), n), (Some(30.0), 3));
        // what it takes: two before the guards that end its tour, the same as reading the whole list
        let (s, n) = go(10_000.0, false, &holds);
        assert_eq!((tour_takes(&s, 0.0, 10_000.0), n), (200.0, 5));
        // the opposite: with none of ours there its way is read whole, and over a short horizon as far as it gets
        let (s, n) = go(10_000.0, false, &|_| Held::Open);
        assert_eq!((tour_takes(&s, 0.0, 10_000.0), n), (2_000.0, 20));
        let (s, n) = go(80.0, false, &|_| Held::Open);
        // 10 s there and 5 for the first, then 10 and 5 for each: the fifth falls at 75 s
        assert_eq!((tour_takes(&s, 0.0, 80.0), s.len(), n), (500.0, 5, 6));
        // where it goes is read past guards that end its tour, as an ally was told it before, and by the way there, not the
        // line: the second by the line is the first it walks to
        let round = |p: Vec3| if p.x == 10.0 { 25.0 } else { p.x };
        let past = raid_stops(&near, 10_000.0, true, |p| p.x, round, |q, p| q.d2(&p), |p| if p.x == 20.0 { Held::Ends } else { Held::Open });
        assert_eq!(past.last().map(|s| s.1.x), Some(10.0));
    }

    /// A raider 30 s off a cluster takes it whole, running on from each to the next; the opposite, buildings on either side
    /// of it, each as near, cost it the way across though none is farther from where it was seen
    #[test]
    fn a_raider_runs_on_from_its_last_stop() {
        let place = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        let far = |p: Vec3| p.x.abs();
        let go = |at: &[f32]| {
            let near: Vec<(f32, f32, Vec3, f32)> = at.iter().map(|&x| (5.0, 100.0, place(x), 0.0)).collect();
            let s = raid_stops(&near, 100.0, false, far, far, |q, p| q.d2(&p), |_| Held::Open);
            tour_takes(&s, 0.0, 100.0)
        };
        assert_eq!(go(&[30.0, 31.0, 32.0, 33.0, 34.0, 35.0]), 600.0);
        assert_eq!(go(&[30.0, -30.0, 31.0]), 200.0);
    }

    // The same failure for a raider on their half: its nearest building of ours is read against its walk home alone
    #[test]
    fn one_deep_on_their_half_is_walked_to_none_of_our_buildings() {
        let walks = std::cell::Cell::new(0);
        let line = [300.0, 90.0, 40.0, 200.0];
        let ask = |home: f32, over: &[f32; 4]| {
            walks.set(0);
            let none = none_nearer(home, 4, |i| line[i], |i| { walks.set(walks.get() + 1); over[i] });
            (none, walks.get())
        };
        assert_eq!(ask(30.0, &line), (true, 0));
        // the opposite: one of ours nearer than its home is found, the nearest by the line first
        assert_eq!(ask(100.0, &line), (false, 1));
        // also behind a longer way round to the nearer one, and what is near by the line alone is not near
        assert_eq!(ask(100.0, &[300.0, 95.0, 400.0, 200.0]), (false, 2));
        assert_eq!(ask(100.0, &[300.0, 110.0, 400.0, 200.0]), (true, 2));
    }

    /// A raider among our buildings with nothing of ours in reach takes them all, but what falls before we are on it
    #[test]
    fn an_unguarded_tour_is_counted_whole() {
        let s = at([(10.0, 5.0, 100.0, 0.0, Held::Open), (10.0, 5.0, 200.0, 0.0, Held::Open), (10.0, 5.0, 400.0, 0.0, Held::Open)]);
        assert_eq!(tour_takes(&s, 0.0, 1000.0), 700.0);
        assert_eq!(tour_takes(&s, 20.0, 1000.0), 600.0);
        assert_eq!(tour_takes(&s, 0.0, 40.0), 300.0);
    }

    /// What our own guards beat is not saved by a hunt: the tour ends at guards that catch it, and goes round slower ones
    #[test]
    fn guards_end_a_tour() {
        let s = |h| at([(10.0, 5.0, 100.0, 0.0, Held::Open), (10.0, 5.0, 200.0, 0.0, h), (10.0, 5.0, 400.0, 0.0, Held::Open)]);
        assert_eq!(tour_takes(&s(Held::Ends), 0.0, 1000.0), 100.0);
        assert_eq!(tour_takes(&s(Held::Round), 0.0, 1000.0), 500.0);
    }

    /// A Solar under fire is dark from the first hit: the hunt that comes 4 s before it falls saves those 4 s of energy with
    /// it; the opposite, one our guards hold takes nothing, its energy neither
    #[test]
    fn a_solar_on_the_tour_loses_its_energy_too() {
        let s = |h| at([(10.0, 6.0, 100.0, 0.5, h)]);
        assert_eq!(tour_takes(&s(Held::Open), 0.0, 1000.0), 103.0);
        assert_eq!(tour_takes(&s(Held::Open), 12.0, 1000.0), 102.0);
        assert_eq!(tour_takes(&s(Held::Ends), 0.0, 1000.0), 0.0);
    }

    use super::*;

    /// v1a202 T0: 28 hunters let go for a foe elsewhere got nothing in its place; they stay. The opposite cases: one given
    /// another raider goes there, a raider with new hunters is theirs, and hunters that no longer win are let go
    #[test]
    fn hunters_with_no_other_work_stay_on_their_raider() {
        let was = BTreeMap::from([(1, 70), (2, 70), (3, 80), (4, 90)]);
        let now = BTreeMap::from([(2, 99), (7, 80)]);
        assert_eq!(stays_on(&was, &now, |_, _| true), BTreeMap::from([(1, 70), (4, 90)]));
        assert_eq!(stays_on(&was, &now, |us, e| e != 70 || us.len() > 1), BTreeMap::from([(4, 90)]), "one alone no longer wins");
        assert!(stays_on(&was, &now, |_, _| false).is_empty());
    }

    // A raider seen far from the hunt is no reason to weigh it again before the time the hunt was told to take is over
    // (v1a196: 46 of the 58 hunts so opened were still on their way)
    #[test]
    fn a_far_newcomer_waits_for_the_hunts_own_time() {
        assert!(hunt_stands(2 * REDECIDE_FRAMES, 47.0, &[(4000.0, 900.0)], false, || false));
        assert!(hunt_stands(90, 0.0, &[(4000.0, 900.0)], false, || false), "and never sooner than ten seconds");
    }

    // Time alone is no news: nothing changed, so nothing is decided again, however old the hunt is
    #[test]
    fn a_hunt_with_no_news_stands() {
        assert!(hunt_stands(5 * REDECIDE_FRAMES, 10.0, &[], false, || false));
    }

    /// v1a198 to v1a202: 613 hunts were let go for one foe new in their fight. One the hunters still beat with it stands;
    /// the opposite cases: it no longer wins, a hunter of it died, or its told time is over
    #[test]
    fn a_newcomer_the_hunters_still_beat_ends_no_hunt() {
        let near = [(300.0, 600.0)];
        assert!(hunt_stands(90, 47.0, &near, false, || true));
        assert!(!hunt_stands(90, 47.0, &near, false, || false));
        assert!(!hunt_stands(90, 47.0, &near, true, || true));
        assert!(!hunt_stands(5 * REDECIDE_FRAMES, 47.0, &near, false, || true));
    }

    // the opposite case (sim jh3: 30 raiders in our base unmet, 48 of our 56 fighters held on hunts)
    #[test]
    fn a_larger_raid_is_weighed_at_once_near_and_when_the_hunt_is_over_far() {
        assert!(!hunt_stands(90, 47.0, &[(700.0, 900.0)], false, || false));
        assert!(!hunt_stands(5 * REDECIDE_FRAMES, 47.0, &[(4000.0, 900.0)], false, || false));
    }

    // v1a165: 338 of 899 joint hunts were dropped 3 s after the call, their raider still on our half
    #[test]
    fn a_raider_that_turns_on_our_half_is_hunted_on() {
        assert!(turn_waits(90, true));
    }

    // v1a173 18:50: once the meetings have brought the estimate down to 600 it goes on from there, with the 50 made since,
    // and not back to the 6,000 their income could have paid. The opposite cases: what they make and what we see still
    // raise it, their dead come off it, and with nothing met before it is the whole reckoning
    #[test]
    fn what_we_met_is_not_forgotten() {
        let l = Some(Stood { at: 0.0, army: 600.0, dead: 890.0, made: 6890.0 });
        assert_eq!(reckoned_on(l, 6940.0, 890.0, 528.0), 650.0);
        assert_eq!(reckoned_on(l, 8890.0, 890.0, 528.0), 2600.0);
        assert_eq!(reckoned_on(l, 6890.0, 990.0, 100.0), 500.0);
        assert_eq!(reckoned_on(l, 6890.0, 890.0, 900.0), 900.0);
        assert_eq!(reckoned_on(None, 6890.0, 890.0, 528.0), 6000.0);
    }

    // v1a173 f=33607: their Commander, hunted by seven that were winning, was let go as it crossed the middle. The opposite
    // cases: one nobody hunts is no prey at home, nor is a fighter that goes home hunted
    #[test]
    fn their_commander_under_a_hunt_stays_prey() {
        let com = Def { mobile: true, builder: true, commander: true, ..Default::default() };
        assert!(stays_prey(&com, true) && !stays_prey(&com, false));
        let raider = Def { mobile: true, ..Default::default() };
        assert!(!stays_prey(&raider, true));
        let con = Def { mobile: true, builder: true, ..Default::default() };
        assert!(stays_prey(&con, false));
    }

    // The opposite case: one back on their half has gone home, and one that stays turned is let go with the hunt's hold
    #[test]
    fn a_raider_gone_home_is_let_go() {
        assert!(!turn_waits(90, false));
        assert!(!turn_waits(REDECIDE_FRAMES, true));
    }

    // The opposite case: a hunter lost changes what the hunt can win, so it is weighed at once
    #[test]
    fn a_dead_hunter_is_news() {
        assert!(!hunt_stands(90, 47.0, &[], true, || true));
    }
}

#[cfg(test)]
mod fewest_tests {
    use super::{fewest_that_win, in_pack};

    /// Goblin #21434's case: an army 2,000 away that could run there in the 40 s of the hunters' walk isn't in its fight
    #[test]
    fn a_far_army_is_not_in_a_lone_raiders_fight() {
        assert_eq!(in_pack(2000.0, 250.0 + 350.0, 0.0), 0.0);
    }

    /// The opposite: what stands by it is counted whole, and one unseen that may stand by it for its share
    #[test]
    fn a_raiders_company_is_in_its_fight() {
        assert_eq!(in_pack(550.0, 250.0 + 350.0, 0.0), 1.0);
        let unseen = in_pack(900.0, 600.0, 1200.0);
        assert!(unseen > 0.0 && unseen < 1.0, "{unseen}");
    }

    /// Grunt #7021's case: the nearest few are on it before its friends are, everyone together only after them
    #[test]
    fn the_nearest_few_go_where_waiting_for_all_would_lose() {
        assert_eq!(fewest_that_win(39, |k| (3..=6).contains(&k)), 3);
    }

    /// The opposite: a pack that beats any number of ours is left, at every size asked
    #[test]
    fn a_pack_too_strong_at_any_size_is_left() {
        assert_eq!(fewest_that_win(39, |_| false), 0);
        assert_eq!(fewest_that_win(0, |_| true), 0);
    }

    /// The other opposite: where it takes many, as many go as it takes, and all where only all win
    #[test]
    fn as_many_go_as_it_takes() {
        assert_eq!(fewest_that_win(39, |k| k >= 27), 27);
        assert_eq!(fewest_that_win(39, |k| k >= 39), 39);
        assert_eq!(fewest_that_win(39, |_| true), 1);
    }
}

/// The share of their fire that `n` more of a kind can use in a fight, beside the `old` of it there, each dealing `a` a second
/// to the targets it can hurt: together they deal no more than those targets' health, `hurt`. The fight lasts `lasts`,
/// or, where the kind can't hurt all of theirs, until the rest of our fire (`ours_dps` without the kind's own) is
/// through the health it can't, or our health `us_hp` is gone. 1 for a kind that can hurt everything.
fn useful_share([old, n]: [f32; 2], a: f32, ours_dps: f32, us_hp: f32, them: Force, hurt: f32, lasts: f32) -> f32 {
    if n <= 0.0 || a <= 0.0 || hurt >= them.hp {
        return 1.0;
    }
    let others = (ours_dps - old * a).max(f32::EPSILON);
    let t = lasts.max(((them.hp - hurt) / others).min(us_hp / them.dps.max(f32::EPSILON)));
    let deals = |k: f32| (k * a * t).min(hurt);
    (deals(old + n) - deals(old)) / (n * a * t).max(f32::EPSILON)
}

#[cfg(test)]
mod useful_share_tests {
    use super::*;

    /// v1a111 f=5701: Noctuas (117 a second, aircraft only) against an army of which a quarter is Banshees; and before
    /// anything is seen, met by ground units alone: nothing to shoot, no force
    #[test]
    fn a_fighter_plane_counts_only_against_aircraft() {
        let them = Force { dps: 400.0, hp: 8000.0 };
        assert_eq!(useful_share([0.0, 10.0], 117.0, 300.0, 6000.0, them, 0.0, 10.0), 0.0);
        let few = useful_share([0.0, 1.0], 117.0, 300.0, 6000.0, them, 2000.0, 10.0);
        let many = useful_share([0.0, 20.0], 117.0, 300.0, 6000.0, them, 2000.0, 10.0);
        assert!(few > 0.9, "the first one has Banshees to shoot all along: {few}");
        assert!(many < 0.1, "twenty are through them at once: {many}");
        // those we have already are through them: one more has nothing left
        assert_eq!(useful_share([20.0, 1.0], 117.0, 2640.0, 6000.0, them, 2000.0, 10.0), 0.0);
    }

    /// A kind that can hurt all they have keeps its whole worth, however many there are; so does anti-air against an
    /// army of aircraft alone
    #[test]
    fn a_kind_that_hits_everything_keeps_its_worth() {
        let them = Force { dps: 400.0, hp: 8000.0 };
        for n in [1.0, 20.0, 300.0] {
            assert_eq!(useful_share([5.0, n], 90.0, 450.0, 6000.0, them, 8000.0, 3.0), 1.0);
        }
    }
}

#[cfg(test)]
mod wave_tests {
    use super::wave_of;

    // a fight lost to the last of a thousand of two kinds is asked with two kinds each time, not with a list a thousand long (v1a274: half
    // the hunts' time); and who comes, how many and when stay as they were: won by the 4th, the 5th there while it lasts, the 6th too late
    #[test]
    fn a_wave_is_asked_by_kind() {
        let longest = std::cell::Cell::new(0);
        let many: Vec<(f32, i32, f32)> = (0..1000).map(|i| (i as f32, i % 2, 1.0)).collect();
        let lost = wave_of(&many, &|w, _| { longest.set(longest.get().max(w.len())); None });
        assert_eq!((longest.get(), lost), (2, (vec![(0, 500.0), (1, 500.0)], 1000, None)));
        let few = [(0.0, 7, 1.0), (1.0, 7, 1.0), (2.0, 8, 1.0), (3.0, 7, 1.0), (4.0, 8, 1.0), (9.0, 7, 1.0)];
        let won = wave_of(&few, &|w, _| (w.iter().map(|k| k.1).sum::<f32>() >= 4.0).then_some(2.0));
        assert_eq!(won, (vec![(7, 3.0), (8, 2.0)], 5, Some(3.0)));
    }
}

#[cfg(test)]
mod foremost_tests {
    use super::{musters, Vec3};

    /// Three strung out on the way to a goal at 5,000: they gather at the first, and none of them walks away from the goal. By their
    /// middle, two had to turn round. The opposite: the order they are named in and one far behind change nothing, and one alone
    /// gathers where it stands
    #[test]
    fn nobody_turns_round_to_gather() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let party = [at(1000.0), at(3000.0), at(2000.0), at(0.0)];
        let c = musters(party.iter().map(|&p| (p, 100.0)), at(5000.0));
        assert!(party.iter().all(|p| c.d2(&at(5000.0)) <= p.d2(&at(5000.0))));
        assert_eq!(c.x, 3000.0);
        assert_eq!(musters([(at(700.0), 100.0)].into_iter(), at(5000.0)).x, 700.0);
    }

    /// v1a274 32:52: one raider stood far ahead and the army came to it one by one. They gather at the front of where most stand.
    /// The opposite: a stronger body ahead is gathered at, however many weak ones are behind
    #[test]
    fn an_army_does_not_gather_at_its_lone_raider() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let army = [(at(4000.0), 100.0), (at(2060.0), 300.0), (at(2200.0), 300.0), (at(100.0), 200.0)];
        assert_eq!(musters(army.into_iter(), at(5000.0)).x, 2200.0);
        let army = [(at(4000.0), 900.0), (at(2060.0), 300.0), (at(2200.0), 300.0), (at(100.0), 200.0)];
        assert_eq!(musters(army.into_iter(), at(5000.0)).x, 4000.0);
    }

    /// The building they were sent at falls to others while they gather: they go on gathering, and the next one is the last stop of
    /// their way (v1a250 26:18). The opposite: one at its building already, with no stop left, has the next as its only one
    #[test]
    fn a_party_that_goes_on_still_gathers_first() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let mut a = super::Army::default();
        (a.raid_leg, a.raid_field) = (Some(at(1.0)), [(33, at(9.0), 5.0)].into());
        a.raid_legs.push_back(at(2.0));
        assert_eq!(a.raid_next(|_| true).map(|p| p.x), Some(9.0));
        assert_eq!((a.raid_leg.map(|p| p.x), a.raid_legs.iter().map(|p| p.x).collect::<Vec<_>>()), (Some(1.0), vec![2.0, 9.0]));
        // that one falls too, before they are there: nobody walks to it
        (a.raid_at, a.raid_field) = (at(9.0), [(34, at(12.0), 5.0)].into());
        a.raid_next(|_| true);
        assert_eq!((a.raid_leg.map(|p| p.x), a.raid_legs.iter().map(|p| p.x).collect::<Vec<_>>()), (Some(1.0), vec![2.0, 12.0]));
        let mut b = super::Army::default();
        b.raid_field = [(33, at(9.0), 5.0)].into();
        b.raid_next(|_| true);
        assert_eq!(b.raid_legs.iter().map(|p| p.x).collect::<Vec<_>>(), vec![9.0]);
    }
}

#[cfg(test)]
mod trade_tests {
    use super::*;

    /// The Thugs of v1a260 (54,151 metal lost, 28,313 killed) and Pyros (28,900, 24,900) against an army at 0.57: the Pyro is worth
    /// more of its forecast than the Thug, where both read about 1. The opposite: a kind that never fought is taken at the army's
    /// rate however badly that army does, one unit's loss moves it by half and no more, and a kill lifts it
    #[test]
    fn a_kind_is_weighed_by_what_it_did_beside_the_rest() {
        let all = (153_510.0, 269_867.0);
        let field = [(1, 1000.0)];
        let (thug, pyro) = (trade_rel(&[(1, 28_313.0, 54_151.0)], 0.0, 0.0, all, 180.0, &field), trade_rel(&[(1, 24_900.0, 28_900.0)], 0.0, 0.0, all, 296.0, &field));
        assert!(thug < 0.95 && pyro > 1.45, "{thug} {pyro}");
        assert!((trade_rel(&[], 0.0, 0.0, all, 180.0, &field) - 1.0).abs() < 1e-3);
        assert!((trade_rel(&[(-1, 0.0, 180.0)], 0.0, 0.0, all, 180.0, &field) - 0.5).abs() < 1e-3);
        assert!(trade_rel(&[(1, 180.0, 0.0)], 0.0, 0.0, all, 180.0, &field) > 1.5);
        assert!((trade_rel(&[], 0.0, 0.0, (0.0, 0.0), 180.0, &[]) - 1.0).abs() < 1e-3);
    }

    /// By pairing: a kind that beats their Grunts (1) and dies to their Mammoths (2) is worth less once Mammoths are what they field,
    /// and with a kind it never met (3) it is taken at what it did in all
    #[test]
    fn a_record_counts_against_what_they_field() {
        let own = [(1, 6000.0, 2000.0), (2, 500.0, 5000.0)];
        let at = |field: &[(i32, f32)]| trade_rel(&own, 0.0, 0.0, (10_000.0, 10_000.0), 50.0, field);
        assert!(at(&[(1, 900.0), (2, 100.0)]) > 1.5 && at(&[(1, 100.0), (2, 900.0)]) < 0.3);
        assert!((at(&[(3, 500.0)]) - 6500.0 / 7000.0).abs() < 0.02);
    }

    /// An anti-air bot that aircraft never hit but tanks killed is weighed by both: 900 of aircraft for 1,800 lost, in an army at 1, is
    /// half. The opposite: with nothing lost at all it reads over 1, so anti-air that works goes on being made
    #[test]
    fn what_it_lost_to_those_it_cant_hit_is_its_cost() {
        let at = |stray: f32| trade_rel(&[(1, 900.0, 0.0)], stray, 0.0, (10_000.0, 10_000.0), 140.0, &[(1, 500.0)]);
        assert!((0.4..0.65).contains(&at(1800.0)), "{}", at(1800.0));
        assert!(at(0.0) > 2.0);
    }

    /// Sheldons of which 9,000 metal stands and one is lost: what they killed so far is no record of 30 times the army's. The
    /// opposites: a kind with hundreds lost stays as bad with a few standing, and one never tried reads 1 however many stand
    #[test]
    fn a_kind_that_still_stands_has_not_proven_itself() {
        let (all, field) = ((60_000.0, 100_000.0), [(1, 1000.0)]);
        let at = |took: f32, lost: f32, up: f32| trade_rel(&[(1, took, lost)], 0.0, up, all, 450.0, &field);
        assert!((3.0..6.0).contains(&at(20_000.0, 450.0, 9_000.0)), "{}", at(20_000.0, 450.0, 9_000.0));
        assert!(at(12_000.0, 60_000.0, 3_000.0) < 0.4, "{}", at(12_000.0, 60_000.0, 3_000.0));
        assert!((at(0.0, 0.0, 9_000.0) - 1.0).abs() < 1e-3);
    }

    /// Four players' Thugs are one record: what one player's lost another's price knows of, and the other side's is its own
    #[test]
    fn the_sides_players_keep_one_record() {
        super::super::team::traded(71, 5, 1, 100.0, 400.0);
        super::super::team::traded(71, 5, 1, 50.0, 200.0);
        super::super::team::traded(71, 6, 2, 300.0, 100.0);
        super::super::team::traded(72, 5, 1, 900.0, 0.0);
        assert_eq!(super::super::team::trades(71, 5), (vec![(1, 150.0, 600.0)], (450.0, 700.0)));
        assert_eq!(super::super::team::trades(73, 5), (vec![], (0.0, 0.0)));
    }
}
