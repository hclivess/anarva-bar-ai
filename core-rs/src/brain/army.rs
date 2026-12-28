//! The army: how strong a force is against the force it meets (Lanchester's square law: a force's strength is
//! sqrt(its damage per second x its health), each unit's damage counted against the armour it will actually hit), what
//! one more unit is worth, and where the army goes.
use std::collections::{BTreeMap, BTreeSet};

use super::est::raid::stop_takes;
use super::{Brain, FPS, SLOW};
use crate::defs::Def;
use crate::game::{Game, Vec3};

/// The owner's hard gate on the army's decisions (2026-12-11: "you are allowed to redecide every 10 seconds max"): its
/// mode and place stand at least this long once made, 10 game seconds at 30 frames a second; the owner's number, a gate
/// (AUDIT.md)
pub const REDECIDE_FRAMES: i32 = 10 * 30;

/// each member: where it is sent, whether it holds for the slowest, its distance to its place, and its place in the formation
type Places = Vec<(i32, Vec3, bool, f32, Vec3)>;

/// The attack's value, each raider's best meeting place and the raids, for the body they were worked out on (`army_loop`)
pub(crate) type Att = (
    Option<(f32, Vec3, &'static str)>,
    String,
    (f32, usize),
    String,
    (f32, Vec3, [f32; 5]),
);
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
pub(crate) type Memo = (Vec<i32>, Att, Vec<(f32, f32, Rd)>, Vec<(f32, Vec3, String)>);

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

#[derive(Default)]
pub struct Army {
    /// The last tick's attack weighing (`Memo`) and the news it was weighed on: their seen and armed generations and our
    /// metal lost (`army_loop`)
    pub kept: Option<((u64, u64, u32), Memo)>,
    /// The attack weighing the body's standing decision was made on (`army_loop`): read back while the decision is held,
    /// as no other choice can be carried out then
    pub decided_att: Option<Att>,
    /// Whether this look has weighed the army whole, before any post standing from the last look is kept: a post was
    /// weighed against the body going out only when it was sent, and kept from then on before the attack was looked
    /// at, so the attack was weighed for what the posts left (v1a38 14:00-21:00: our army 5,991 metal against their
    /// 4,119 at 16:00, the body n=1-3, `[ANV-ATT] defend of 2`, 25 attack lines all game, `defend` 81% of it,
    /// extractors 14 to 8). True from the start when no post stands
    pub whole: std::cell::Cell<bool>,
    /// Whether the army weighed whole would go out this look (`whole` just set): the posts standing are then kept
    /// while the rest still goes out without them, and end only when it does not. Ended whenever the whole went out,
    /// a post of 2 of 33 on a raider came and went every tick, its members turning between the raider and the body,
    /// while one Incisor after another took the extractors (v1a43 19:51-20:34: #1566 four extractors, `n=2 of 33
    /// save=8374 loss=35` then `all let go n=2` 21 times; 23 extractors to single Incisors all game)
    pub out: std::cell::Cell<bool>,
    /// What stood when the body last chose to go out (`attack` or `raid`): the generations of their units known and
    /// of their armed ones, and how many of ours the army had. While none of them has changed - nothing of theirs
    /// seen or gone, none of ours lost - and the body is still on its way, the choice stands: only the reckoning of
    /// what we do not see has moved, and a march turned on that turns again at the next look (the gate tape in memory,
    /// 17:00: `attack (5088,1696)` / `defend (2912,240)` 14 times in a minute, the fight there read won at keep=0.02
    /// and lost by turns with `seen=0`; v1a44 12:00: `attack` / `raid` 11 times, the body walking north and east by turns)
    /// One for the army weighed whole and one for the rest after the posts: shared, the rest's `raid` held the whole
    /// to its raid spot while the whole read `intercept`, and every raider coming into sight let it go (the gate game
    /// in memory, 14:00: `raid` / `intercept` 13 times in a minute, the same body, the whole's `v=` steady)
    pub held: std::cell::Cell<[Option<(u64, u64, usize, &'static str, Vec3, f32, f32)>; 2]>,
    /// the front each body was sent to defend, until it decides for something else: it walks on there while that still
    /// pays (`kept_front`)
    pub front_to: std::cell::Cell<[Option<Vec3>; 2]>,
    /// the raider each body's held intercept set out on (0: none): the intercept stands while it is known, on sight or
    /// radar, and ends when it dies or is lost, as a player keeps after the raider they sent the army to
    pub held_raider: std::cell::Cell<[i32; 2]>,
    /// the enemy each body's held attack set out on (`[{name}#{eid}` in the attack's reasons): news of theirs lets the
    /// attack go only when this target, weighed again with that news, no longer pays (`held_v` in `army_tick`)
    pub held_eid: std::cell::Cell<[Option<i32>; 2]>,
    /// each body's held decision's forecast as it set out: what it takes and kills, what it loses, its walk there and
    /// its fight, in seconds (`att_open`)
    pub held_fc: std::cell::Cell<[(f32, f32, f32, f32); 2]>,
    /// the same forecast's gain and loss before the book weighed them (`att_book`): what the book is closed against
    pub held_raw: std::cell::Cell<[(f32, f32); 2]>,
    /// the front the body holds, as the last look weighed it: what is at stake there, the strength of what comes, and
    /// the towers' damage and health there. A post prices each member it takes at what the body's hold loses without
    /// it. Priced at its fighter value alone, every unit of their army in our base was a raider with its own post and
    /// the body read 29, 12, 26, 5, 18, 7 on six looks running (v1a45 f=42697-43117, their army 12,300 strong in it)
    pub front: std::cell::Cell<(f32, f32, f32, f32)>,
    /// the attack's walk round their towers, with its target, when that walk was worth more than the shortest
    /// (`army_loop`): the body marches it leg by leg
    pub via: std::cell::RefCell<Option<(Vec3, Vec<Vec3>)>>,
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
    /// the unit each member guards while it waits, where a guard was given (`hunt`); none is given at rest since 2026-12-20
    pub waits_on: BTreeMap<i32, i32>,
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
    pub order_frame: i32,
    /// members detached to run down one raider (unit -> enemy id); the rest of the army takes the main decision
    pub hunt: BTreeMap<i32, i32>,
    /// what each hunt on was told to gain (raider -> its save less its loss): what a defence that calls it off gives up
    /// (`called_off`)
    pub hunt_gain: BTreeMap<i32, f32>,
    /// the raiders on a hunt now, each with what its hunt was told and what its hunters did (`Hunted`), and the last hunts
    /// ended (`HUNT_BOOK` of them): the next hunt's catch, kills and losses are read from them (`hunt_shares`)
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
    /// our units that answered such a call (unit -> raider). They stand in `hunt` too, which orders them; the ally that
    /// called them weighs that hunt, so ours neither weighs nor ends it
    pub joined: BTreeMap<i32, i32>,
    /// the units of theirs in sight on our side at the last weighing of the hunts (`hunt`)
    pub hunt_seen: BTreeSet<i32>,
    /// each hunted raider: when its hunt was last weighed, and the units of theirs that are no news to it: those then in
    /// sight on our side, and those it was weighed against in full, seen or remembered (`counted`, `hunt_stands`), and the
    /// seconds it was told to take
    pub hunt_saw: BTreeMap<i32, (i32, BTreeSet<i32>, f32)>,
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
    /// the raiding party (unit -> the spot of theirs it goes for), out of the body's orders while the army holds
    /// (`raid_party`)
    pub raid: BTreeMap<i32, Vec3>,
    /// fighters sent ahead of a constructor (fighter -> constructor), the escorts out (constructor -> `escort::Escort`:
    /// its trip, both courses, how many were sent), and the constructors that set out since the last round (`Brain::escort`)
    pub escort: BTreeMap<i32, i32>,
    pub escorts: BTreeMap<i32, super::escort::Escort>,
    pub escort_new: BTreeSet<i32>,
    /// the team's front line (`Brain::line_up`), what it was worked out from, and the frame it was last looked at
    pub line: Vec<super::line::Stretch>,
    pub line_key: super::line::LineKey,
    pub line_at: Option<i32>,
    /// the kind of fighter the line is drawn for
    pub line_kind: Option<i32>,
    /// when the party was sent to its spot: the spot is done once looked at since with no building of theirs there
    pub raid_sent: i32,
    /// the party out as it was sent: the worth and the loss it was weighed at, and each member with its value
    pub raid_open: Option<(f32, f32, Vec<(i32, f32)>)>,
    /// the building of theirs the party was sent at, where one was known there (none: a spot guessed)
    pub raid_prey: Option<i32>,
    /// the spot the party was sent to on a guess, none of theirs known there when it left
    pub raid_guess: Option<Vec3>,
    /// what the whole side's raids found at each spot they were sent to on a guess (`team::guess_ended`)
    pub raid_spots: super::team::RaidSpots,
    /// the highest chance of being beaten the party out has gone on against (0 when sent): each higher one is logged once
    pub raid_dared: f32,
    /// what the parties ended so far were weighed at against what they did: worth forecast, worth taken (the target
    /// gone at the end), loss forecast, loss in truth (the members dead at the end). The next party's forecast is
    /// weighed by them (`raid_party`). Of all our side's teams (`team::raids_ended`), read once a world read
    pub raid_book: [f32; 4],
    /// the worth our own team's parties were weighed at, of `raid_book[0]`: what our labs bought for raids is known of our
    /// own team alone, and is set against this (`our_raid_takes`)
    pub raid_sent_worth: f32,
    /// the attack out as it was chosen: what it was weighed to destroy (`taken + killed`) and to lose, both before
    /// `att_book` weighed them, the body's members
    /// with the metal of each, their kinds, and the metal those kinds had destroyed when it went (`did`)
    pub att_open: Option<(f32, f32, Vec<(i32, f32)>, BTreeSet<i32>, f32, i32, f32, f32)>,
    /// what the attacks ended so far were weighed at against what they did, as `raid_book` for the parties: destroyed
    /// forecast, destroyed by the members' kinds while it lasted, loss forecast, the members dead at its end. The next
    /// attack's forecast is weighed by them
    pub att_book: [f32; 4],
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
    /// the party's way, walked together (`raid_gather`): the leg every member walks to now, and those after it. A player
    /// sends a party with a gather wait at each waypoint (the "P" mode: the 1v1 winners' Gators and Flashes, 37 gather
    /// waits in 17 deep-captured replays) so it arrives as one body, as the square law it was weighed by assumes; the
    /// engine's gather wait reads the player's selection (Recoil `CWaitCommandsAI::GatherWait`), which an AI has none
    /// of, so the waiting is ours
    pub raid_leg: Option<Vec3>,
    pub raid_legs: std::collections::VecDeque<Vec3>,
    /// the members that were at the leg first and guard one still on its way (`raid_gather`)
    pub raid_wait: BTreeSet<i32>,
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
    /// whether `goal_allies` has said that the allies' units are at the leg: said once a leg
    pub raid_met: bool,
    /// the other side of `raid_allies`: our members an ally's goal has called, the enemy building it is at and the place
    /// they are told to walk to (`lent_step`); `lent_new` where that changed and nobody was told yet
    pub lent: BTreeMap<i32, (i32, Vec3)>,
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
    /// what the last weigh that sent no run saw: the wing at home and how many buildings and guns of theirs were known.
    /// Weighed again only when one of them changes
    pub bomb_key: Option<(Vec<i32>, usize, usize)>,
    pub pulse_key: Option<usize>,
    /// the pulses' shots at what we still know of: place, radius and the frame each lands (`eyes::pulsed`)
    pub pulsed: Vec<(Vec3, f32, i32)>,
}

impl Army {
    /// Whom of our allies' our joint hunts and joint posts call, told to them at each world read (`read_calls`): unit,
    /// raider, the meeting's x and z and the frame it is over (-1 for a hunt with no meeting)
    pub fn calls(&self) -> Vec<f64> {
        let hunts = self.led.iter().flat_map(|(&e, (met, us))| us.iter().map(move |&u| (u, e, *met)));
        let posts = self.post_led.borrow();
        let posts = posts.iter().flat_map(|(k, (at, until, us))| us.iter().map(move |u| (u.0, k.0, Some((*at, *until)))));
        // the goal's: told by a building's id below zero, which no hunt reads as its raider
        let goal = self.raid.values().next().copied().zip(self.raid_prey);
        let goal = goal.into_iter().flat_map(|(at, e)| {
            let to = (self.raid_leg.unwrap_or(at), self.raid_until.max(0));
            self.raid_allies.keys().map(move |&u| (u, goal_mark(e), Some(to)))
        });
        hunts
            .chain(posts)
            .chain(goal)
            .flat_map(|(u, e, met)| {
                let (at, until) = met.unwrap_or((Vec3::default(), -1));
                [u as f64, e as f64, at.x as f64, at.z as f64, until as f64]
            })
            .collect()
    }

    /// The allied units a post of ours has called: no hunt or other post of ours calls them too
    pub fn called_to_posts(&self) -> BTreeSet<i32> {
        self.post_led.borrow().values().flat_map(|l| l.2.iter().map(|u| u.0)).collect()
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
        self.raid.remove(&u);
        self.lent.remove(&u);
        self.escort.remove(&u);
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
    /// because it is gone already was razed with the goal. `None`: the whole field is razed
    fn raid_next(&mut self, known: impl Fn(i32) -> bool) -> Option<Vec3> {
        while let Some((id, at, worth)) = self.raid_field.pop_front() {
            if known(id) {
                (self.raid_prey, self.raid_now) = (Some(id), worth);
                self.raid_leg = None;
                self.raid_legs.clear();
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
    /// out of the body's orders: on a chase, a raid, a scouting run or ahead of a constructor
    pub fn away(&self, u: &i32) -> bool {
        self.hunt.contains_key(u) || self.raid.contains_key(u) || self.lent.contains_key(u) || self.escort.contains_key(u) || self.scout.is_some_and(|(s, _, _)| s == *u) || self.wing.contains(u)
    }
}

/// The part of the enemy force taken once a frame (`Brain::enemy_ctx`): their units seen, our buildings, and their
/// budget spread over their mix.
pub struct EnemyCtx {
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
/// place of `with` for `secs` of the horizon `h`: its stake times the share of it no longer held
fn front_lost((stake, comes, dps, hp): (f32, f32, f32, f32), with: Force, left: Force, secs: f32, h: f32) -> f32 {
    let hold = |b: Force| share(Force { dps: dps + b.dps, hp: hp + b.hp }.strength(), comes);
    stake * (hold(with) - hold(left)).max(0.0) * (secs / h.max(1.0 / FPS)).min(1.0)
}

#[cfg(test)]
mod front_lost_tests {
    use super::*;

    /// v1a194 to 10:00: a hunt told 332 took one of the two units at a line worth 23,138 for 46 s, and paid nothing for it
    #[test]
    fn a_hunter_off_a_thin_line_costs_more_than_a_small_hunt_brings() {
        let one = Force { dps: 50.0, hp: 500.0 };
        let two = Force { dps: 100.0, hp: 1000.0 };
        assert!(front_lost((23138.0, 300.0, 0.0, 0.0), two, one, 92.0, 600.0) > 332.0);
    }

    /// The other side: a line towers hold, one with a large body, one nothing comes at, and a short absence cost little, so
    /// raiders in our base are still hunted (v1a110: hunts refused while four Pawns took five of our extractors)
    #[test]
    fn a_hunter_off_a_line_held_without_it_is_nearly_free() {
        let one = Force { dps: 50.0, hp: 500.0 };
        let (many, less) = (Force { dps: 1000.0, hp: 10000.0 }, Force { dps: 950.0, hp: 9500.0 });
        let thin = front_lost((23138.0, 300.0, 0.0, 0.0), one, Force { dps: 0.0, hp: 0.0 }, 92.0, 600.0);
        assert!(front_lost((23138.0, 300.0, 0.0, 0.0), many, less, 92.0, 600.0) < thin / 10.0);
        assert!(front_lost((23138.0, 300.0, 1000.0, 9000.0), one, Force { dps: 0.0, hp: 0.0 }, 92.0, 600.0) < thin / 10.0);
        assert!(front_lost((23138.0, 300.0, 0.0, 0.0), one, Force { dps: 0.0, hp: 0.0 }, 9.2, 600.0) < thin / 9.0);
        assert_eq!(front_lost((23138.0, 0.0, 0.0, 0.0), one, one, 92.0, 600.0), 0.0);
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
fn time_away(hunters: &[(f32, f32, f32)], h: f32, record: (f32, f32)) -> f32 {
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
struct Prey {
    at: Vec<(Vec3, i32, f32, f32)>,
    guards: Vec<(Vec3, i32)>,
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
    /// the raid's speed, its slowest kind's: only what outruns it meets it where the army meets it alone
    speed: f32,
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

/// How long their army has to gather at a target we attack: from our last chance to turn back (the attack is weighed again
/// every `REDECIDE_FRAMES`), or from when they can first know of us (`react`) if that is later, to our arrival after `t`
/// seconds, and then while the target is killed (`kill`). Counted over the whole walk, nearly their whole army guarded
/// everything: v1a164 (4v4, Angel Crossing) 32:07-43:37, a Geothermal Powerplant in the corner with 1-7 defenders was told a
/// guard of 26,680-31,407 over walks of 124-172 s, and no team attacked in the whole game. In 66 cases of 8 or more of ours
/// beside a building of theirs (v1a155-162), 18,955-64,505 of theirs a game could have walked in within two minutes and
/// 2,400-6,020 stood there two minutes on (`guardcame.py`).
fn gathers(t: f32, react: f32, kill: f32) -> f32 {
    (t - react).clamp(0.0, REDECIDE_FRAMES as f32 / FPS) + kill
}

/// How far a walk goes before anything of theirs can see it: the length walked to the first point inside one of their
/// sight or radar discs (`sight`: centre and reach), the walk's whole length when it crosses none. A segment enters a
/// disc at the smaller root of |a + s(b-a) - p|^2 = r^2, or stands in it from its start.
fn unseen_len(walk: &[Vec3], sight: &[(Vec3, f32)]) -> f32 {
    let mut gone = 0.0f32;
    for w in walk.windows(2) {
        let (dx, dz) = (w[1].x - w[0].x, w[1].z - w[0].z);
        let len = (dx * dx + dz * dz).sqrt();
        let mut first = f32::INFINITY;
        for &(p, r) in sight {
            let (fx, fz) = (w[0].x - p.x, w[0].z - p.z);
            let cc = fx * fx + fz * fz - r * r;
            if cc <= 0.0 {
                return gone;
            }
            if len <= 0.0 {
                continue;
            }
            // unit direction: s in world units along the segment
            let b = (fx * dx + fz * dz) / len;
            let disc = b * b - cc;
            if disc >= 0.0 {
                let s = -b - disc.sqrt();
                if s >= 0.0 && s <= len {
                    first = first.min(s);
                }
            }
        }
        if first.is_finite() {
            return gone + first;
        }
        gone += len;
    }
    gone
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

/// The chance a party is beaten where it stands. `foes`: each kind that may meet it, by how many are expected; `beats`:
/// whether such a list beats the party. One or more expected are there. Less than one is a chance that a whole one is: it
/// either stands there and fires as one, or is not there. The fire on a walk counts a share of a unit as one unit where it
/// stands (`reach_parts`), so a Commander 2% likely to be there left a lone raider no shot and beat it for certain: 17 of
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

/// Whether a party on its way turns back: what its spot is worth, for the chance it isn't beaten, is no more than what the
/// party is worth, for the chance it is
fn turns_back(odds: f32, worth: f32, party: f32) -> bool {
    (1.0 - odds) * worth <= odds * party
}

/// Whether the body's held choice still stands beside what this look settled: an intercept doesn't once its raider is
/// answered (`covered`: refused, met by a post or a hunt, or awaited by the guard at home). The hold is written when the
/// intercept is picked, before the raider is weighed for a post in the same look, so with nothing of theirs changed since,
/// it put a refused intercept straight back: all 25 refusals of the body's own raider in v1a167-178, 18 of its 63 intercept
/// orders that read their own fight as lost (v1a177 f=9577: one Cetus sent at their Commander, `loss=inf`). An attack, a
/// raid and an intercept still unanswered stay held: the army must not turn about on each look
fn still_held(held: &str, raider: i32, covered: &BTreeSet<i32>) -> bool {
    held != "intercept" || !covered.contains(&raider)
}

#[cfg(test)]
mod still_held_tests {
    use super::{still_held, BTreeSet};

    /// The intercept of a raider refused in this look ends (v1a177 f=9577, #5846)
    #[test]
    fn an_answered_intercept_is_let_go() {
        assert!(!still_held("intercept", 5846, &BTreeSet::from([5846])));
    }

    /// An intercept of a raider nobody answers, an attack and a raid are left as they are
    #[test]
    fn every_other_hold_stands() {
        assert!(still_held("intercept", 2429, &BTreeSet::from([5846])));
        assert!(still_held("attack", 5846, &BTreeSet::from([5846])));
        assert!(still_held("raid", 5846, &BTreeSet::from([5846])));
    }
}

/// What an attack has proved wrong of its forecast `fc` (destroyed, lost) goes into the book `b`, each side alone: its dead
/// past the loss, or what it destroyed past the gain. A side not yet contradicted is untested and adds nothing
fn book_proved(b: &mut [f32; 4], fc: (f32, f32), did: f32, dead: f32) {
    if dead > fc.1 {
        b[2] += fc.1;
        b[3] += dead;
    }
    if did > fc.0 {
        b[0] += fc.0;
        b[1] += did;
    }
}

/// A forecast `fc` (destroyed, lost) weighed by the book `b` of the attacks before it, itself one more outcome beside
/// theirs (so an empty book leaves it as it is), its loss at most the `most` the body is worth
fn booked(b: &[f32; 4], fc: (f32, f32), most: f32) -> (f32, f32) {
    let gain = if fc.0 > 0.0 { fc.0 * (b[1] + fc.0) / (b[0] + fc.0) } else { fc.0 };
    let loss = if fc.1 > 0.0 { (fc.1 * (b[3] + fc.1) / (b[2] + fc.1)).min(most.max(fc.1)) } else { fc.1 };
    (gain, loss)
}

/// A forecast before the book weighed it, as the attack's reasons carry it beside the weighed one (`raw_read` reads it)
fn raw_said(fc: (f32, f32)) -> String {
    format!("raw_gain={:.0} raw_loss={:.0}", fc.0, fc.1)
}

/// The forecast before the book weighed it, out of an attack's reasons: what the book is closed against
fn raw_read(why: &str) -> (f32, f32) {
    let num = |k: &str| why.split(k).nth(1).and_then(|r| r.split(' ').next()).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
    (num(" raw_gain="), num(" raw_loss="))
}

#[cfg(test)]
mod att_book_tests {
    use super::{book_proved, booked, raw_read, raw_said};

    /// Forecasts always ten times the truth: the book comes to a tenth of what they say; a true one is left as it is
    #[test]
    fn a_forecast_always_ten_times_too_high_comes_to_a_tenth() {
        let run = |truth: f32| {
            let mut b = [0.0f32; 4];
            let raw = (1000.0, 500.0);
            for _ in 0..500 {
                let (gain, loss) = booked(&b, raw, f32::INFINITY);
                let why = format!("taken={gain:.0} killed=0 {} loss={loss:.0} t=9", raw_said(raw));
                let fc = raw_read(&why);
                b[0] += fc.0;
                b[1] += raw.0 * truth;
                b[2] += fc.1;
                b[3] += raw.1;
            }
            booked(&b, raw, f32::INFINITY).0 / raw.0
        };
        assert!((run(0.1) - 0.1).abs() < 0.01, "{}", run(0.1));
        assert!((run(1.0) - 1.0).abs() < 1e-3);
    }

    /// An attack shot to pieces on its way books its loss; one turned home whole books nothing
    #[test]
    fn an_attack_shot_on_its_way_books_its_dead() {
        let mut b = [0.0f32; 4];
        book_proved(&mut b, (5000.0, 400.0), 0.0, 4072.0);
        assert_eq!(b, [0.0, 0.0, 400.0, 4072.0]);
        assert!(booked(&b, (5000.0, 400.0), 9000.0).1 > 2000.0);
        let mut b = [0.0f32; 4];
        book_proved(&mut b, (5000.0, 400.0), 0.0, 154.0);
        assert_eq!(b, [0.0; 4]);
    }
}

#[cfg(test)]
mod turns_back_tests {
    use super::{beaten_odds, turns_back};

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
    /// tier 1 and the raid forecast flat at 1.0/26 while a Gator burnt our base 2:59-3:51); before that, all of tier 1
    pub fn their_options(&self) -> Vec<i32> {
        let mut labs: Vec<i32> = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| d.factory)
            .flat_map(|d| d.options.iter().copied())
            .collect();
        labs.sort_unstable();
        labs.dedup();
        if labs.is_empty() {
            self.their_t1.clone()
        } else {
            labs
        }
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
    /// what is there to hit: the targets `a` can hurt, as it fires on nothing else).
    pub fn dps_vs(&self, a: &Def, mix: &[(i32, f32)]) -> f32 {
        self.dps_vs_g(a, 1.0, mix, false)
    }

    /// `dps_vs` for one of `k` of its kind: what out-ranges them fires on the `k` as they walk in, each taking its share
    /// (`in_reach_n`)
    pub fn dps_vs_k(&self, a: &Def, k: f32, mix: &[(i32, f32)]) -> f32 {
        self.dps_vs_g(a, k, mix, true)
    }

    /// `gives`: the mix is free to give ground as it fires (two armies meeting in the open). One that came for what
    /// stands here (a raider on an extractor, with the commander beside it) leaves its raid when it backs off, so it
    /// stands, and `a` closes at its own speed: with every target giving ground, `armcom dps=0.0` against a Brute at
    /// frame 1 (faster, and it out-ranges the commander), the opening held nothing by its commander, turned at 64 s
    /// and weighed 191 plans where it had weighed 131 (v1a42 replayed, 1:00: 34 ms)
    fn dps_vs_g(&self, a: &Def, k: f32, mix: &[(i32, f32)], gives: bool) -> f32 {
        let stamp = (
            self.defs.e_inc.to_bits(),
            self.defs.e_sto_theirs.to_bits(),
            self.spacing_gen,
            self.defs.landed_n,
        );
        let key = (
            a.id,
            gives,
            mix.iter()
                .map(|&(d, w)| (d, w.to_bits()))
                .collect::<Vec<_>>(),
        );
        let g = self.dps_gen.of(stamp);
        let (flat, walks) = match self.dps_cache.get(g, &key) {
            Some(v) => v,
            None => {
                let v = self.dps_vs_now(a, mix, gives);
                self.dps_cache.put(key, v.clone());
                v
            }
        };
        let mut m = flat;
        for &(hpw, dps, life, close, t) in walks.iter() {
            m.add(hpw, dps, Self::walk_share(life, close, self.def(t).map_or(k, |td| self.fire_shares(td, a, k))));
        }
        m.rate()
    }

    /// `a`'s damage on a mix, apart from how many of `a` there are: the sums over the targets it need not walk to (or
    /// never reaches, `MixSum`), and for each target it must close on its health, the dps on it and the walk's two
    /// times (`reach_parts`). Kept so, a new count of `a` is a sum over the few kinds that out-range it; keyed by the count,
    /// every count the opening's plans tried was the whole mix weighed again (perf tape v1a42 1:00: 36 ms a frame)
    fn dps_vs_now(&self, a: &Def, mix: &[(i32, f32)], gives: bool) -> (MixSum, std::rc::Rc<[(f32, f32, f32, f32, i32)]>) {
        let mut flat = MixSum::default();
        let mut walks = Vec::new();
        // a blast lands among the whole mix standing there, whatever their kinds: it hits as many as stand inside it of
        // all of them (`splash`, capped by the count), each kind its share. Counted among its own kind alone, a kind
        // fielded by the dozen took every Goliath shell's whole blast and a kind just added took one target's: a new
        // Platypus read 32 of their Goliaths' metal for its own (`corgol:...@32.13` beside Stumpies at 4804 dps from one
        // Goliath, 257 on the lone Platypus), the Advanced Bot Lab made 52 of them 26:07-29:54 and Goliaths killed 22
        // (the gate's game in memory, 2026-12-17, f=46051)
        let n_all = mix.iter().map(|p| p.1).sum::<f32>().max(1.0);
        for &(t, w) in mix {
            if let Some(td) = self.def(t) {
                let (hpw, dps) = (w * td.health, self.defs.dps_n(a, td, n_all));
                // a unit fires on what it can hurt: its damage spreads over those targets' health, not the whole mix's
                // (`MixSum::add` counts none it can't hurt). Spread over all of ours, a Crasher (it hits aircraft only)
                // read weak against our Banshees as our ground's health diluted it; Banshees ranked first at the
                // Aircraft Plant from 3:31, and the army was 38% T1 air at 6:00 (sim mr3, the composition gate; the 3
                // same-map 1v1 winners: none)
                match self.reach_parts(a, td, w, gives) {
                    Ok(r) => flat.add(hpw, dps, r),
                    Err((life, close)) => walks.push((hpw, dps, life, close, t)),
                }
            }
        }
        (flat, walks.into())
    }

    /// The walk on a target that out-ranges `a`: Ok(the share of its life it fires) where no count of `a` changes it
    /// (1: not out-ranged or not hurt; 0: never reached), else the life of one `a` alone under all the shooters' fire
    /// and the time the gap takes to close
    fn reach_parts(&self, a: &Def, t: &Def, shooters: f32, gives: bool) -> Result<f32, (f32, f32)> {
        let gap = (self.defs.range_vs(t, a) - self.defs.range_vs(a, t)).max(0.0);
        if gap <= 0.0 {
            return Ok(1.0);
        }
        let incoming = self.defs.dps(t, a) * shooters.max(1.0);
        if incoming <= 0.0 {
            return Ok(1.0);
        }
        // the gap closes at what `a` has over `t`: one that out-ranges it gives ground as it fires, as a player backs
        // its Tzars off a Welder, and one as fast or faster is never reached at all. A tower stands (speed 0). Closed
        // at `a`'s own speed, every slow short-ranged kind read as if their line stood still for it. One that does
        // not give ground (`dps_vs_g`) is closed on at `a`'s own speed
        //
        // It gives ground only once it has turned about, and `a` closes at its full speed for that half turn (the
        // unit's own turn rate). Closed at the difference from the first step, a gap of 35 took a Pawn (87) 5.8 s on a
        // Grunt (81) that turns about in under a second, longer than one Pawn lives under it: `ours=0` for an army of
        // 3 to 16 from 2:43, no raid and no attack in the minutes v1a44 won by (their losses by 6:00: 1,766 in v1a44,
        // 43 in v1a46, lost at 36:02). A Tzar's half turn leaves a Welder most of the gap still to close at 9 a second
        if !gives || t.speed <= 0.0 {
            // along: the gap between two units already fighting, shut along the line of fire
            return Err((a.health / incoming, gap / a.speed.max(f32::EPSILON)));
        }
        let turn = if t.turn_rate > 0.0 { 180.0 / t.turn_rate } else { 0.0 };
        let left = gap - a.speed * turn;
        if left <= 0.0 {
            // along: the gap between two units already fighting, shut along the line of fire
            return Err((a.health / incoming, gap / a.speed.max(f32::EPSILON)));
        }
        let over = a.speed - t.speed;
        if over <= 0.0 {
            return Ok(0.0);
        }
        Err((a.health / incoming, turn + left / over))
    }

    /// How many lives of one `a` the fire of `t` must take to kill `walkers` of `a` walking at it together: the walkers,
    /// less what one shot's blast takes beyond its target (`dps_n` over `dps`). Shared one each, sixty Pawns lived sixty
    /// times one Pawn's life under a Goliath's shells, though each 900 shell (area 130) took several: 54 Pawns read
    /// 20,437 against two Goliaths and Fidos (range 650, no walk) 14,278 (v1a52 25:00, `decide --labs`), and Goliaths
    /// killed 109 of ours, 32,704 metal, Hammers 49 of them for no Goliath (deep capture: 627 dps a shooting second on
    /// massed Hammers, 257 on one)
    pub fn fire_shares(&self, t: &Def, a: &Def, walkers: f32) -> f32 {
        let one = self.defs.dps(t, a);
        let all = self.defs.dps_n(t, a, walkers.max(1.0));
        if one > 0.0 && all > one {
            walkers * one / all
        } else {
            walkers
        }
    }

    /// The share of its life a walker fires: its life alone times the walkers that share the fire, less the walk
    fn walk_share(life: f32, close: f32, walkers: f32) -> f32 {
        let life = life * walkers.max(1.0);
        ((life - close) / life).max(0.0)
    }

    /// The share of its life `a` fires at `t`: one outranged walks the gap under fire first, at its speed, while `t`'s
    /// dps on it runs its health down; it fires for what is left (none if it dies first, or can't move). From the unit
    /// facts alone (rs064: Pawns ranked first over Hammers and Warriors - armpw=3.066 armham=2.076 - and ~30 died to
    /// Pounders and Brutes at 13:34-14:01; the force had no range in it, so a Pawn under a Pounder's shells counted its
    /// full dps from the first second)
    pub fn in_reach(&self, a: &Def, t: &Def) -> f32 {
        self.in_reach_n(a, t, 1.0, 1.0)
    }

    /// `in_reach` for `walkers` of `a` closing on `shooters` of `t`: every `t` fires the whole walk and the walkers
    /// share it. One against one, a Welder (range 280) read `r=0.93` over their mix with 6 Tzars (range 650) in it and
    /// was made 20 times: all 20 died, 15,423 metal of ours to Tzars, for 5,500 damage on them (v1a45 18:14-28:37;
    /// owner, 2026-12-10: "sending slow low range welders against tzars and tigers"). The same count is why many
    /// cheap units are the answer to a few slow-firing ones: sixty walkers take a sixtieth each (owner, 2026-12-10:
    /// "banishers have a high reload time and the most effective method against them is spam"). A kind held as a
    /// share of one unit (their budget's mix) is one unit where it stands
    pub fn in_reach_n(&self, a: &Def, t: &Def, shooters: f32, walkers: f32) -> f32 {
        match self.reach_parts(a, t, shooters, true) {
            Ok(r) => r,
            Err((life, close)) => Self::walk_share(life, close, self.fire_shares(t, a, walkers)),
        }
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
    /// place at (0,5652) (sim self92 f=52987). `form_up` places by it and `group_spacing` reads the splash by it
    fn their_blast(&self) -> f32 {
        self.world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def))
            .filter(|d| d.is_armed())
            .flat_map(|d| d.weapons.iter().map(|w| w.aoe))
            .fold(0.0f32, f32::max)
    }

    /// The ground one unit of a moving group takes: the median distance from each mobile unit to its nearest mobile
    /// neighbour of its own side, over ours and the enemies in sight, squared. The median, as a unit alone across the
    /// map is not in any group a blast would hit. 0 (packed, footprint to footprint) until two units stand together.
    /// with each kind's samples this look (`Brain::spacing_kept` keeps the fullest look of each)
    fn group_spacing(&self) -> (f32, std::collections::BTreeMap<i32, f32>, std::collections::BTreeMap<i32, usize>) {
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
        let mut fought: std::collections::BTreeMap<i32, Vec<f32>> = Default::default();
        let mut near: Vec<f32> = Vec::new();
        let mut by: std::collections::BTreeMap<i32, Vec<f32>> = Default::default();
        for (s, side) in [&ours, &theirs].into_iter().enumerate() {
            for (i, (def, p)) in side.iter().enumerate() {
                let d = side
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(_, (_, q))| p.d2(q))
                    .fold(f32::MAX, f32::min);
                if d < f32::MAX {
                    near.push(d);
                    by.entry(*def).or_default().push(d);
                    if s == 0 && in_fight(p) {
                        fought.entry(*def).or_default().push(d);
                    }
                }
            }
        }
        // squared: `splash` sets it against a footprint's area (elmos^2). The distance itself went there until rs180, so
        // Pawns 144 apart read as packed (`spacing=12` in the log, its root) and every blast as hitting the whole group
        let median = |v: &mut Vec<f32>| {
            v.sort_by(|a, b| a.total_cmp(b));
            v[v.len() / 2].powi(2)
        };
        if near.is_empty() {
            return (0.0, Default::default(), Default::default());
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
        // the samples a kept look is set against (`spacing_kept`): for our fighters, those seen under fire only, so a fight's
        // picture is kept through the gathered looks after it (owner, 2026-12-11: what drives the losses is the AI's own
        // judgement), and the `form_up` gap stands until one is seen
        let n_of: std::collections::BTreeMap<i32, usize> = by
            .iter()
            .map(|(d, v)| (*d, if fights(*d).is_some() { fought.get(d).map_or(0, |f| f.len()) } else { v.len() }))
            .collect();
        (
            median(&mut near),
            by.into_iter()
                .map(|(d, mut v)| {
                    let m = median(&mut v);
                    match fought.get_mut(&d).filter(|f| f.len() > 1) {
                        Some(f) => (d, median(f)),
                        None => (d, fights(d).map_or(m, |g| m.max(g * g))),
                    }
                })
                .collect(),
            n_of,
        )
    }

    /// The group's force on `against`. Every member walks the gap to what out-ranges it together, so the fire on the
    /// walk is shared by the whole group, not by each entry alone: given one entry a unit, every Pawn read as one Pawn
    /// under the fire of 13 Grunts (0.4 s to live, a gap of 35 to close) and fired nothing; 35 Pawns read 642 against
    /// their 3,854, and 84% of the raids they met were refused at `loss=inf` (v1a49 8:53, 7,125 metal raided unmet).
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
        let walkers: f32 = kinds.iter().map(|k| k.1).sum();
        let mut f = Force::default();
        for &(d, w) in &kinds {
            f.dps += w * self.dps_vs_k(d, walkers, against);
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
                let on_us = self.dps_vs_k(d, w, us);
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
            ((shown + dead) / (self.now - up).max(1.0 / FPS)).max(mirror)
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
            unplaced: self.enemy_ctx().unplaced_m,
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

    /// Seconds until the armies meet: their fastest ground raider crossing between the bases.
    pub fn meet_secs(&self) -> f32 {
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
    fn fought_record(&self, now: i32) -> (f32, f32) {
        let ev = self.defs.e_per_m;
        let took = self.did.iter().filter(|x| self.def(x.0 .0).is_some_and(fights)).map(|x| x.1 .0).sum();
        let alive: f32 = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).filter(|d| fights(d)).map(|d| d.value(ev) * (now - o.born).max(0) as f32 / FPS))
            .sum();
        (took, alive + self.army.fought_dead)
    }

    /// What a member of this kind gives up a second by going out with the side's goal: what our fighters really earned a
    /// second so far (`fought_record`), one unit's forecast (`fighter_value`) being what is known before they have fought.
    /// Not the share of the body's own aim (`in_body`): an aim is held 10 s at the median and seldom carried out, yet the
    /// largest field was charged by it 0.63 a unit-second at the median, 5.47 at the most, and a lone raider 0.08-0.10,
    /// where our fighters earned 0.23-0.49 (v1a196-v1a200): one Incisor at one extractor paid, twenty at a field never did
    fn away_rate(&self, d: &Def, record: (f32, f32)) -> f32 {
        earned_rate(self.fighter_value(d).max(0.0), self.h, d.value(self.defs.e_per_m), record)
    }

    /// What the front the body holds (`Army::front`) loses while `gone` of the `body`'s units are away for `secs`: the one
    /// price of taking a fighter off the line, paid by posts, hunts and escorts alike. Nothing where no front is held.
    /// Charged for the time away only: charged whole, one Pawn of three read `held=2824` against `save=2003 loss=31`, and
    /// Grunts #7706 and #7869 were skipped 53 times while they took two extractors (v1a47 f=4897-8797)
    pub(crate) fn front_less(&self, body: &[(i32, f32)], gone: &[i32], mix: &[(i32, f32)], secs: f32) -> f32 {
        let front = self.army.front.get();
        if front.1 <= 0.0 || gone.is_empty() {
            return 0.0;
        }
        let mut left = body.to_vec();
        for k in gone {
            if let Some(i) = left.iter().position(|r| r.0 == *k) {
                left.swap_remove(i);
            }
        }
        front_lost(front, self.force_of(body, mix), self.force_of(&left, mix), secs, self.h)
    }

    /// What a kind of ours has done against what they field now, in this game, over what the forecast expected of it:
    /// its metal destroyed over the pairings with each of their kinds, over what the forecast's exchange for each
    /// (`army_exchange`) expected of the metal it lost there, with one unit of the pairing (ours lost or theirs destroyed, the larger) at that exchange as what is known before the two
    /// have met (a pairing that never met reads 1: the forecast stands; one unit's outcome moves it by half), each
    /// pairing weighed by the metal they hold of that kind (`enemy_mix`). The lab's forecast for the kind is weighed
    /// by it. The exchange itself, not the exchange over our whole army's: taken over the army's, a kind read above 1
    /// whenever the rest lost worse, and no record could say a whole tier loses (v1a37 27:45: `armjanus ... did=1.19`
    /// with 50 of 51 Januses dead, 13 to Tzars, 9 to Banishers, 7 to Tigers, 7 to Karganeths, the army at 10,272
    /// destroyed for 57,220 lost; the unmet Bulldog and Starlight read 1.00 beneath it and the Janus was made 51 times)
    pub fn did_rel(&self, d: &Def) -> f32 {
        self.did_parts(d).0
    }

    /// `did_rel` with its pairings: each kind of theirs, its weight and its log of the game over the forecast, for the
    /// lab's line to say which pairings make a kind's record (`[ANV-FAC] ... did=` read 9.06 on Hammers with 124 of
    /// them dead for 31 kills, sim ji0 f=54946, and nothing said which pairing lifted it)
    pub fn did_parts(&self, d: &Def) -> (f32, Vec<(i32, f32, f32, f32, f32, f32)>) {
        // kept for the frame: it reads the world as read this frame, their kinds and our record, and each lab valuation
        // asked it again for every fighter: `lab.out` 6,649 calls and 10.5 s of one game minute (sim gs_3 36:00)
        if let Some(v) = self.kept(&self.did_cache, &d.id) {
            return v;
        }
        // a bomber's record is its runs', already in what the next run costs (`BombBook`): weighed here too it would count
        // every loss twice
        let v = if self.is_bomber(d) { (1.0, Vec::new()) } else { self.did_parts_now(d) };
        self.did_cache.put(d.id, v.clone());
        v
    }

    /// `did_parts` worked out (kept for the frame by it)
    fn did_parts_now(&self, d: &Def) -> (f32, Vec<(i32, f32, f32, f32, f32, f32)>) {
        let mut parts: Vec<(i32, f32, f32, f32, f32, f32)> = Vec::new();
        let c = d.value(self.defs.e_per_m);
        let mut mix = self.enemy_mix();
        // and their armed buildings we know that can hit the kind: it meets them too, and what it lost to them is booked
        // (`on_unit_destroyed`) - left out of the weighing, a loss to a tower counted neither as booked nor as unseen.
        // Pawns read `did=0.69` and were made at 30:00 while they had destroyed 1,350 for 5,600 lost since 20:00, 19 of
        // them to Light Laser Towers; Warriors 5,810 for 18,411 against Doomsdays and Sentinels (sim gate 2026-12-15,
        // `armpw=7.254` over `armbull=2.912`)
        for e in self.world.enemies.values() {
            if self.def(e.def).is_some_and(|td| !td.mobile && td.is_armed() && self.defs.range_vs(td, d) > 0.0) {
                match mix.iter_mut().find(|x| x.0 == e.def) {
                    Some(x) => x.1 += 1.0,
                    None => mix.push((e.def, 1.0)),
                }
            }
        }
        // those of the kind lost to a killer never seen: every one lost, less those a known kind killed. A shell from
        // past our sight came from what out-ranges the kind, so they are theirs, by the metal of each they hold; with
        // none that does, the whole mix's. Left out, the kinds that killed most were the ones never booked: `armzeus
        // ... did=1.03`, then `1.09`, with 20 of 20 Welders dead to Tzars, Negotiators and a Banisher that fired from
        // past their sight (v1a45 f=38895-42720)
        let booked: f32 = self.did.range((d.id, i32::MIN)..=(d.id, i32::MAX)).map(|x| x.1 .1).sum();
        let unseen = (self.world.lost_kinds.get(&d.id).copied().unwrap_or(0.0) * c - booked).max(0.0);
        let metal = |t: i32, k: f32| self.def(t).map_or(0.0, |td| k * td.value(self.defs.e_per_m));
        let far = |t: i32| self.def(t).is_some_and(|td| self.defs.range_vs(td, d) > self.defs.range_vs(d, td));
        // asked only once one was lost so: before it, every pairing reads as booked
        let (far_m, all_m): (f32, f32) = if unseen > 0.0 {
            (mix.iter().filter(|x| far(x.0)).map(|x| metal(x.0, x.1)).sum(), mix.iter().map(|x| metal(x.0, x.1)).sum())
        } else {
            (0.0, 0.0)
        };
        let (mut sum, mut w) = (0.0f32, 0.0f32);
        for (t, k) in mix {
            let m = metal(t, k);
            let (kd, kl) = self.did.get(&(d.id, t)).copied().unwrap_or((0.0, 0.0));
            let theirs = if unseen <= 0.0 {
                0.0
            } else if far_m > 0.0 {
                if far(t) { unseen * m / far_m } else { 0.0 }
            } else {
                unseen * m / all_m.max(f32::EPSILON)
            };
            // what the kind destroys against what it loses over the whole mix, each pairing weighed by the metal they
            // hold of it and the metal that changed hands in it, not each alike. Each alike, the kinds that cannot
            // shoot back outvoted the one that kills it: 138 Banshees made 15:00-26:00, 84 dead to Slashers, ~4,000
            // destroyed for 24,000 lost, and the record read `armkam ... did=1.44` while Pillagers that never fire at
            // air held 3,290 of the mix's 6,600 at 1.00 each (sim rc2a f=36030, `cormistx8.1 corraidx14.0`)
            // - and against what the forecast expected of the pairing, not against an even trade: the forecast already
            // holds the kind's exchange by the square law, so the record scales it only by how far the game fell short
            // of it or passed it. Set against an even trade, a kind the forecast held three times better than it was
            // stayed ahead with its record at half: Blitzes read `did=0.49` and `armflash=2.875` over `armbull=2.145`
            // at 23:42 with Karganeths, Goliaths and Reapers out, the forecast before the record about 5.9 a metal; 134
            // Blitzes made, 14 killed by Karganeths, 12 by Goliaths, 7 by Reapers (sim gw1; owner, 2026-12-15: "of
            // course youd send t1 vs t2")
            // Each pairing's destroyed over its own exchange, with no prior and weighed alike, read `armstump ...
            // did=5.40` (sim gx1 f=45106, Stouts made at 10.2 a metal over Bulldogs at 1.7 against Karganeths, Shivas
            // and Catapults) where the forecast expected next to nothing of a pairing and a few kills came of it; with
            // one unit at the forecast as the prior, and the pairing weighed by the metal traded in it, a few kills move
            // it by what they were against what was lost there. A pairing one side can't
            // hurt the other in holds no exchange to set the record against, and is left to the forecast, which
            // already counts it (`force_value_t`: a kind that hurts nothing adds no force)
            // - and the forecast is the kind's exchange inside our army as it stands (`army_exchange`), as the lab's force
            // weighs it, not alone: a kind that fires from behind the rest kills while the rest takes the fire, and set
            // against its lone duel that read as the game beating the forecast. 44 Shellshockers were made by 14:41,
            // `armart ... did=2.89 fight=446` at 10:03 with 22 of them made and none lost or killing alone, over Blitzes
            // at `did=0.34`; Incisors then killed 15 extractors, 8 Blitzes, 9 Rovers and 4 Shellshockers (sim hm0
            // f=18061-26448; the 18 Armada 1v1 winners who opened a Vehicle Plant made 5 Shellshockers in all by 15:00,
            // 814 Blitzes)
            // - each pairing's game against its forecast, `(destroyed + x c) / (x (lost + c))`, averaged in log over the
            // pairings, each weighed by the metal they hold of the kind and the metal that changed hands there. Summed as
            // destroyed over the forecast's expectation, each pairing weighed by its own exchange: a pairing the kind cannot
            // be hurt in bore `x` in the thousands and outweighed every one that was fought, and the record stood at 1
            // whatever came of the fights: Blitzes `did=0.96` with 13 lost and 2 Incisors killed, the Shadow scout plane
            // at `x=2106` weighing 60.8M against the Brutes' 3.2M (sim dd1 12:00; the same metal-weighted, 0.33), and
            // the lab made 60 Blitzes by 11:00 against Grunts, Thugs and Storms that killed 31 of them for 9 (sim hs0).
            // In log, a pairing the game beat by some factor and one it fell short of by the same factor cancel
            // - and a pairing the forecast holds they can't hurt the kind in (`x` without end: it outranges them) still
            // counts what they did to it: the record's limit as `x` grows, `c / (lost + c)`, which is 1 until one is lost
            // and falls with each. Left out, the Thugs that walked under the Shellers' range were never booked against
            // them: `armart=8.497 ... did=1.00[corgator:1.00:1.00]` with 16 Thugs in the mix and 4 Shellers lost to them,
            // and the Vehicle Plant made 15 Shellers and 29 Blitzes while 28 Thugs took the commander at 14:52 (sim yv3
            // f=20235)
            // - and a pairing the forecast holds the kind destroys nothing in (`x` 0: outranged, or it can't aim at them)
            // still counts what it lost there, as what it destroyed against what it lost, one unit of it on each side:
            // 1 until one is lost and falling with each, rising only with a kill the forecast did not expect. Left out,
            // the Pawns lost to Goliaths, Shivas and Karganeths were weighed nowhere, the record stood on the Light Laser
            // Towers alone, `armpw=12.646 ... did=3.19[corllt:0.98:3.29:8/377,corthud:0.02]`, over Hammers at 0.18, and
            // 56 Pawns were made after 25:00, 65 dead for 10 kills, 18 to Shivas, 13 to Goliaths, 12 to Karganeths (sim
            // zg4 f=46080)
            let x = self.def(t).map_or(1.0, |td| self.army_exchange(d, td));
            if x.is_nan() {
                continue;
            }
            // - and the prior is one unit of the pairing on each side, the larger of one of ours lost and one of theirs
            // destroyed at the forecast's exchange, so that one unit's outcome moves it by half whichever side it fell on.
            // Taken as one of ours alone, a cheap kind's share of one tower's death read as a record: the Rovers'
            // damage on two Toasters that Hammers and Bulldogs killed booked 211 against a prior of one Rover at 37,
            // `armfav=15.286 ... did=2.99[cortoast:0.64:6.63:211/0]` over Stumpies at 3.770, and the Vehicle Plant made
            // 75 Rovers 25:45-30:06, 23 of them dead to one Pillager in one frame (the gate's game in memory,
            // 2026-12-17, f=48030 and f=54738)
            let ct = self.def(t).map_or(c, |td| td.value(self.defs.e_per_m));
            let wt = m * (kd + kl + theirs + c);
            let ln = if x <= 0.0 {
                let one = c.max(ct);
                ((kd + one) / (kl + theirs + one)).ln()
            } else if x.is_finite() {
                let one = c.max(ct / x);
                ((kd + x * one) / (x * (kl + theirs + one))).ln()
            } else {
                (c / (kl + theirs + c)).ln()
            };
            sum += wt * ln;
            w += wt;
            parts.push((t, wt, ln, kd, kl + theirs, x));
        }
        if w > 0.0 {
            parts.iter_mut().for_each(|p| p.1 /= w);
            ((sum / w).exp(), parts)
        } else {
            (1.0, parts)
        }
    }

    /// The exchange the forecast expects of kind `d` against kind `t`, the same metal of each meeting: metal of theirs
    /// destroyed per metal of ours lost, by the square law the force is weighed with (`force_value_t`). Each side's
    /// strength per metal is `sqrt(dps x hp)` over its cost, its dps on the other taken at the share of its life it
    /// fires (`in_reach`); the stronger destroys all of the other and loses `1 - sqrt(1 - r^2)` of itself, `r` the
    /// weaker's strength over its own. Infinite where `t` can't hurt `d`, 0 where `d` can't hurt `t`; `did_rel`
    /// sets the game's record of the pairing against it
    pub fn duel_exchange(&self, d: &Def, t: &Def) -> f32 {
        let ev = self.defs.e_per_m;
        let s = |a: &Def, b: &Def| {
            (self.defs.dps_n(a, b, 1.0) * self.in_reach(a, b) * a.health).max(0.0).sqrt() / a.value(ev).max(f32::EPSILON)
        };
        Self::square_exchange(s(d, t), s(t, d))
    }

    /// The square law's exchange between two sides of strength per metal `sd` (ours) and `st` (theirs): the stronger
    /// destroys all of the other and loses `1 - sqrt(1 - r^2)` of itself, `r` the weaker's strength over its own
    fn square_exchange(sd: f32, st: f32) -> f32 {
        if sd <= 0.0 {
            return 0.0;
        }
        if st <= 0.0 {
            return f32::INFINITY;
        }
        if sd >= st {
            1.0 / (1.0 - (1.0 - (st / sd).powi(2)).sqrt()).max(f32::EPSILON)
        } else {
            1.0 - (1.0 - (sd / st).powi(2)).sqrt()
        }
    }

    /// The exchange the forecast expects of kind `d` against kind `t` inside our army as it stands (`force_ctx().us()`,
    /// one of `d` added where none is fielded), as `force_value_t` weighs that army: the army's exchange against `t` by
    /// the square law (`square_exchange`, the strengths per metal as `duel_exchange` takes them), of which `d` destroys
    /// its share of the army's dps on `t` and loses its share of the metal `t`'s fire takes, `t` spreading its fire over
    /// our health as the force does. Alone in the army it is `duel_exchange`. 0 where `d` can't hurt `t`, infinite where
    /// `t` can't hurt `d`
    pub fn army_exchange(&self, d: &Def, t: &Def) -> f32 {
        let ev = self.defs.e_per_m;
        let c = self.force_ctx();
        let added = (!c.us().iter().any(|p| p.0 == d.id)).then_some((d.id, 1.0));
        // how many of ours stand together: a shell of `t` lands among them all, whatever their kind (`dps_vs_now`)
        let n_us = c.us().iter().chain(added.iter()).map(|p| p.1).sum::<f32>().max(1.0);
        let (mut kill, mut kill_d, mut lost, mut lost_d) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let (mut hp, mut on_hp, mut cost) = (0.0f32, 0.0f32, 0.0f32);
        // the same metal of `t` as of our army: as many of them stand together as our army's metal buys
        let n_t = c.us().iter().chain(added.iter())
            .filter_map(|&(k, w)| self.def(k).map(|a| w * a.value(ev)))
            .sum::<f32>() / t.value(ev).max(f32::EPSILON);
        for &(k, w) in c.us().iter().chain(added.iter()) {
            let Some(a) = self.def(k) else { continue };
            // our dps on `t`, and `t`'s on one of ours, each at the share of its life it fires (`in_reach`), and each
            // shell on all it lands among: ours on the `n_t` of `t`, theirs on all `n_us` of ours whatever their kind
            // (`dps_n`, as the force takes it, `dps_vs_now`): a Thug's
            // shell (aoe 18) falls among packed Blitzes as the force's forecast has it. Its effect is small (a Blitz
            // against a Thug x=2.60 on one unit, 3.18 counted so; sims dd5, dd6), and the Blitz's edge stands: in the
            // engine it lands 0.93-1.03 of its damage on a Thug, still or running (runs/range0), where memory landed
            // 0.44-0.59 before shells flew from a body's middle (`play.rs` `fire`; sim ht0's 17 Blitzes lost to Thugs)
            // - and each side's walk counted at the numbers that walk and fire, as `force_value_t` counts them
            // (`in_reach_n`): the `n_t` of `t` close on the `w` of this kind and share its fire, as the `w` close on
            // the `n_t`. One against one, a Pawn (87, reach 180, 370 hp) never reached a Wolverine (48, reach 710, a
            // 300 shell every 7.1 s) that gives ground: 10.7 s to close against 8.8 s to live. The pairing read as
            // one they can't hurt, `corwolv=16.765(... did=1.00[armpw:1.00:1.00:0/0@inf] ...)`, the Vehicle Plant's
            // first pick over Gators and Pillagers at 3:28 with Pawns raiding our extractors. Two Wolverines then
            // went at the Pawns in an intercept (owner's game 2026-12-19 on Comet Catcher, `[ANV-FORM] f=10837
            // intercept n=2 ... corwolv`; owner: "you jsut sent artillery to die against raiders"). Six Pawns for
            // their metal walk under one shell in 7 s and reach them
            let on_t = w * (self.defs.dps_n(a, t, n_t.max(1.0)) * self.in_reach_n(a, t, n_t.max(1.0), w)).max(0.0);
            let on_a = (self.defs.dps_n(t, a, n_us) * self.in_reach_n(t, a, w, n_t.max(1.0))).max(0.0);
            // the metal of this kind its fire takes a second: its share of our health, times the dps on it, over its
            // health, times its cost
            let m_lost = w * a.value(ev) * on_a;
            hp += w * a.health;
            on_hp += w * a.health * on_a;
            cost += w * a.value(ev);
            kill += on_t;
            lost += m_lost;
            if k == d.id {
                kill_d += on_t;
                lost_d += m_lost;
            }
        }
        if kill_d <= 0.0 || hp <= 0.0 || cost <= 0.0 {
            return 0.0;
        }
        if lost_d <= 0.0 {
            return f32::INFINITY;
        }
        let s_us = (kill * hp).sqrt() / cost;
        let s_t = (on_hp / hp * t.health).max(0.0).sqrt() / t.value(ev).max(f32::EPSILON);
        Self::square_exchange(s_us, s_t) * (kill_d / kill) / (lost_d / lost)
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
    /// player does - with what it sees: the metal goes into whichever of its tier-1 fighters does most against our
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
        let adds = self.dps_vs_k(d, w_old + n, &c.them);
        // a unit that hurts nothing they field, nor any fighter their metal could answer with, adds no force: they need
        // not shoot it, so its health shields nothing of ours. Counted by the square law, its health alone read as
        // force: a Fighter `dps=0 fight=2425` against Cortex ground with no air, and Fighters and Construction
        // Aircraft put up an Air Plant whose Banshees broke the composition gate (sim stall10 f=10561 `split=armap
        // 2xarmca +armfig`, 10:00 army T1 air 17%; the 3 same-map 1v1 winners 0%)
        if !c.them.is_empty()
            && adds <= 0.0
            && c.answer.iter().all(|&(i, _)| self.def(i).is_none_or(|r| self.dps_vs_k(d, n, &[(r.id, 1.0)]) <= 0.0))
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
        // `ka`: how many of `a` walk at ours, as the sums were taken with (`force_ctx`)
        let n_us = c.us.iter().map(|p| p.1).sum::<f32>();
        // the kind's own part of an attacker's sums at `w` of it (`MixSum::add`, as `force_ctx` summed it); its health
        // counts only to an attacker that can hurt it (`dps_vs_now`)
        let term = |a: &Def, w: f32, ka: f32| {
            let mut t = MixSum::default();
            if w > 0.0 {
                let all = (n_us - w_old + w).max(1.0);
                t.add(w * d.health, self.defs.dps_n(a, d, all), self.in_reach_n(a, d, w, ka));
            }
            t
        };
        let with_new = |a: &Def, m: MixSum, ka: f32| m.swap(term(a, w_old, ka), term(a, w_old + n, ka));
        let plus = |a: &Def, m: MixSum, ka: f32| with_new(a, m, ka).rate();
        let on = |set: &[(i32, f32, MixSum, f32)]| {
            let mut f = Force::default();
            for &(u, w, m, on_base) in set {
                if let Some(a) = self.def(u) {
                    let on_us = plus(a, m, w);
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
        let stack = w_old + n;
        let fire: f32 = en_set
            .iter()
            .filter_map(|&(u, ka, m, _)| self.def(u).map(|a| (a, ka, m)))
            .map(|(a, ka, m)| {
                // each of the `ka` goes through the whole mix in its `time`, the kind's stack with it: the stack goes
                // down at `ka` over that time a second (whole shots, `MixSum`)
                let hit = self.defs.dps_n(a, d, (n_us + n).max(1.0)) * self.in_reach_n(a, d, stack, ka);
                let mm = with_new(a, m, ka);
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
        let (met, hurt_new) = answer(en_with, &|r, m| plus(r, m, 1.0));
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
        // (`dps_vs_g`: one outranged walks the gap under fire first)
        let tw = |with_new: bool| {
            let mut f = Force::default();
            for &(u, w, m) in &c.towers {
                if let Some(a) = self.def(u) {
                    let on = if with_new { plus(a, m, w) } else { m.rate() };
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
            (adds * hp_them + self.dps_vs_g(d, w_old + n, &tw_set, false) * hp_tw) / (hp_them + hp_tw)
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
            stakes_of(self) * (held(with, far_with, met, tw_with) - held(c.ours, c.ours, base, tw_base))
                + self.raid_value_in(&c, d, n)
                + self.our_raid_in(&c, d, n),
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
        // as what is known before any party ended, as the record weighs a kind's fights (`did_parts`). Forecast alone,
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
        let con = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| d.mobile && d.builder && !d.flies)
            .max_by(|a, b| a.build_speed.total_cmp(&b.build_speed));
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
        Prey { at, guards }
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
        let mut left: Vec<(Vec3, f32, f32, f32, &Def)> = prey
            .at
            .iter()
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
        let sum = |a: &Def, ka: f32| {
            let mut m = MixSum::default();
            for &(t, w) in &us {
                if let Some(td) = self.def(t) {
                    // spread over what `a` can hurt, kind by kind in whole shots (`MixSum`, `dps_vs_now`)
                    m.add(w * td.health, self.defs.dps_n(a, td, n_us), self.in_reach_n(a, td, w, ka));
                }
            }
            m
        };
        let e = self.enemy_ctx();
        let with_sums = |set: &[(i32, f32)]| -> Vec<(i32, f32, MixSum, f32)> {
            set.iter()
                .map(|&(u, w)| match self.def(u) {
                    Some(a) => (u, w, sum(a, w), self.dps_vs(a, &e.base)),
                    None => (u, w, MixSum::default(), 0.0),
                })
                .collect()
        };
        let (seen, scaled) = (with_sums(&e.seen), with_sums(&e.scaled));
        let answer = fighters
            .iter()
            .map(|&i| (i, self.def(i).map(|a| sum(a, 1.0)).unwrap_or_default()))
            .collect();
        // their armed buildings we have seen, by kind: a tower stands where it was seen, so the one look is enough
        let towers: Vec<(i32, f32, MixSum)> = {
            let mut m: BTreeMap<i32, f32> = BTreeMap::new();
            for e in self.world.enemies.values() {
                if self.def(e.def).is_some_and(|d| d.is_armed() && !d.mobile) {
                    *m.entry(e.def).or_default() += 1.0;
                }
            }
            m.into_iter().filter_map(|(u, w)| self.def(u).map(|a| (u, w, sum(a, w)))).collect()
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
        // what the raid takes where our commander is not: there the army meets it alone, and only a unit that outruns it
        // meets it there (`raid_ctx`, `speed`)
        if r.far <= 0.0 || d.speed <= r.speed {
            return near;
        }
        let with = Force {
            dps: r.alone.dps + n * self.dps_vs(d, &r.whole),
            hp: r.alone.hp + n * d.health,
        };
        let mut against = r.army.clone();
        against.push((d.id, n));
        let theirs = self.force_of(&r.whole, &against).strength();
        near + r.far * (share(with.strength(), theirs) - share(r.alone.strength(), theirs))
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
        // the raid moves at its slowest (`raid_takes`): where the army meets it alone, only what outruns it meets it at all,
        // the rest come to where it was. Counted whole, Janus, Hammers and Stumpies beat it on paper and no lab made one
        // that could catch a Grunt: our hunts caught 99 raiders and lost 167 home, 29 extractors fell to Grunts and Pyros
        // in 12:35-17:55 with 8,000 of army standing, income 70 -> 27, the game lost at 22:53 (sim seed_od2_3)
        let speed = inv.iter().filter_map(|x| self.def(x.0)).map(|d| d.speed).fold(f32::INFINITY, f32::min);
        let army: Vec<(i32, f32)> = mine
            .iter()
            .filter(|m| self.def(m.0).is_some_and(|d| !d.commander && d.speed > speed))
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
        let worth: Vec<(Vec3, &Def, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|b| (o, b)))
            .filter(|(_, b)| !b.mobile)
            .map(|(o, b)| {
                let spot = if b.extracts > 0.0 {
                    self.spots
                        .iter()
                        .map(|s| (s.pos.d2(&o.pos), s.metal))
                        .min_by(|x, y| x.0.total_cmp(&y.0))
                        .map_or(0.0, |x| x.1)
                        * b.extracts
                } else {
                    0.0
                };
                let makes =
                    b.make_m + spot + ((b.make_e - b.upkeep_e) / ev.max(f32::EPSILON)).max(0.0);
                (o.pos, b, b.value(ev) + makes * self.h)
            })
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
            speed,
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
        let stamp = (self.defs.e_inc.to_bits(), self.defs.e_sto_theirs.to_bits(), self.spacing_gen, self.defs.landed_n);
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
        let tours: std::cell::RefCell<BTreeMap<i32, f32>> = Default::default();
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
        let mut aside: Vec<(i32, Vec3, &Def)> = Vec::new();
        let mut done: BTreeSet<i32> = BTreeSet::new();
        for (pass, &(rid, rpos, rd)) in [0, 1].into_iter().flat_map(|p| raiders.iter().map(move |r| (p, r))) {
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
            let able_kinds = that_hurt(free.iter().chain(&mates).map(|p| p.2.id), |k| self.def(k).map_or(0.0, |d| self.defs.dps(d, rd)));
            let able: Vec<(i32, Vec3, &Def)> = free.iter().chain(&mates).copied().filter(|p| able_kinds.contains(&p.2.id)).collect();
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
                    let kill = if o.done { od.kill_secs(hp, dps) } else { hp / dps };
                    (dps > 0.0).then_some((kill, v, o.pos, dark))
                })
                // an ally's building is worth to the team what ours is; its health isn't read, so it counts as whole
                .chain(self.world.ally_bld.values().filter_map(|&(d, at)| {
                    let od = self.def(d)?;
                    let dps = self.defs.dps(rd, od);
                    let dark = if od.shut.is_some() { (-od.upkeep_e).max(0.0) / ev } else { 0.0 };
                    (dps > 0.0).then(|| (od.kill_secs(od.health, dps), od.value(ev), at, dark))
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
                    .filter_map(|o| self.def(o.def).filter(|d| d.is_armed()).map(|d| (o.pos, d)))
                    // an ally's turrets stop a raider as ours do
                    .chain(self.world.ally_bld.values().filter_map(|&(d, at)| self.def(d).filter(|d| d.is_armed()).map(|d| (at, d))))
                    .collect();
                let pack: Vec<(i32, f32)> = super::econ::merge_kinds(
                    &armed
                        .iter()
                        .filter(|a| a.5 == rid || a.1.d2(&rpos) + a.4 <= a.2)
                        .map(|a| (a.0, 1.0))
                        .collect::<Vec<_>>(),
                );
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
                            && self.force_of(&kinds, &pack).strength() >= self.force_of(&pack, &kinds).strength();
                        match beaten {
                            false => Held::Open,
                            true if there.iter().any(|g| g.1.speed >= rd.speed) => Held::Ends,
                            true => Held::Round,
                        }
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
            // in 50% and 28% against 87% and 82%. How seldom a long walk catches one is the hunts' own record (`hunt_shares`)
            let chase = |cands: &Hunters, k: usize| -> Option<f32> {
                cands[..k].iter().try_fold(0.0f32, |last, p| {
                    let walk = walk_to(p.2, p.1, rpos, p.2.range_ground);
                    // along: `to_mid0` is the length of its own run home, as straight as the line it is measured on
                    Some(last.max(on_it(walk, p.2.speed, rd.speed, stays, to_mid0 / rd.speed.max(f32::EPSILON))?))
                })
            };
            // whom the first `k` hunters fight where it is: its pack (`in_pack`), the raider itself always, and
            // every foe we know of whose guns cover their way there (`way_gap`), walking or built, on either half. Only towers
            // on their half were, until v1a150: of the hunts told in v1a145, 147, 148 and 150 the ones whose way passed known
            // foes of twice the hunters' metal lost 86 of 377 units, those with a clear way 169 of 8,003. Until v1a103 every
            // armed one that could have run there by then was counted: a lone Goblin (335) was read as 5,157-9,336, refused
            // 242 times and took six extractors
            let gap: Vec<f32> = armed.iter().map(|a| a.1.d2(&rpos)).collect();
            let pack = |cands: &Hunters, k: usize| -> Vec<(i32, f32)> {
                let ours = cands[..k].iter().map(|c| c.2.range_ground).sum::<f32>() / k.max(1) as f32;
                let of = armed
                    .iter()
                    .zip(&gap)
                    .filter_map(|(&(id, p, reach, speed, u, eid), &now)| {
                        let near = if speed > 0.0 { reach + ours } else { reach };
                        let mut w = if eid == rid { 1.0 } else { in_pack(now, near, u) };
                        if w < 1.0 {
                            w = w.max(in_pack(way_gap(p, cands[..k].iter().map(|c| c.1), rpos), reach, u));
                        }
                        (w > 0.0).then_some((id, w))
                    })
                    .collect::<Vec<_>>();
                super::econ::merge_kinds(&of)
            };
            // the fight nearest to won of those asked, for the log of a raider left: (us over them, hunters, seconds, us, them)
            let nearest_won = std::cell::Cell::new((0.0f32, 0usize, 0.0f32, 0.0f32, 0.0f32));
            let wins = |cands: &Hunters, k: usize| -> bool {
                let Some(t) = chase(cands, k) else { return false };
                let us = super::econ::merge_kinds(&cands[..k].iter().map(|p| (p.2.id, 1.0)).collect::<Vec<_>>());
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
            cands.sort_by(|a, b| a.1.d2(&rpos).total_cmp(&b.1.d2(&rpos)));
            let choose = |cands: &Hunters| -> (usize, usize) {
                let top = reach_k(cands);
                (fewest(cands, top), top)
            };
            let (mut want, mut top) = choose(&cands);
            // a set with none of ours in it is that ally's to lead, who weighs it too. We answer with what we have alone
            // where it doesn't: a raider it hunts by now isn't among ours (`ally_has`)
            if !with_ours(&cands, want.max(top.min(1)), |u| self.world.own.contains_key(&u)) {
                cands.retain(|p| self.world.own.contains_key(&p.0));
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
                    format!("no win with {top} of {}: nearest n={k} t={t:.0} us={a:.0} them={b:.0}", free.len())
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
                // and each hunter's time away from the body, as a goal's party is charged (`time_away`): its walk to the
                // raider, the fight there and its walk back over the same ground. By its share of the body's own aim
                // (`in_body`) it was charged 0.53-0.99 a unit-second where our fighters earned 0.23-0.49, and hunts that would
                // have won were refused on it: saved 283-363 against 3,396-6,012 of time away (v1a203 to 16:00). Uncharged, each one more only cut the loss under
                // the square law, and the count stopped only where the rest no longer held: 61 of ours (14,791) went at a
                // pack of Brutes worth 2,764 at (2578,2885), the body attacked with 7 to 11, and our army of 15,700 against
                // their 5,555 at 17:00 traded nothing while their income went from 112 to 215 (sim jm0 f=30937-41400)
                let t_k0 = rd.health / picked.iter().map(|p| self.defs.dps(p.2, rd)).sum::<f32>().max(f32::EPSILON);
                // The walk back is only what the hunt adds to the walk the hunter owes the body anyway: from the raider
                // to where the body goes, less from where it stands to there (the old `2t`, when the body stands at the
                // hunter). Charged a full walk back whatever the body did, 14 of ours were kept off one Instigator at
                // (579,4590), `not worth it: saved=487 loss=5500 n=14`, while the body was sent at (748,4320) beside it;
                // that Instigator killed 11 of ours from 3:21 to 11:19 (sim seed_od31_1 f=19537)
                let goal = self.army.target;
                let away: Vec<(f32, f32, f32)> = picked
                    .iter()
                    // (one at a post is out of the body already: what it is worth there is that post's, below)
                    .filter(|p| !self.army.post_rid.contains_key(&p.0))
                    .map(|p| {
                        let back = way_back(t, goal.map(|gp| (walk_to(p.2, at, gp, 0.0), walk_to(p.2, p.1, gp, 0.0))));
                        (self.fighter_value(p.2).max(0.0), p.2.value(ev), t + t_k0 + back)
                    })
                    .collect();
                away_s.set(away.iter().map(|a| a.2).fold(away_s.get(), f32::max));
                loss += time_away(&away, self.h, record);
                // and what the front loses without them for the longest of those times, as posts and escorts pay it
                // (`front_less`). Uncharged, hunts held 0.46 of the fighters' time to 10:00 at 0.18 of the way to the
                // enemy, and a median of 2 units stood at the line: a hunt was told to bring 332 where the line's best
                // place was told 4,148, and 85 of our constructors died to raiders in six games (v1a188 to v1a194)
                let gone: Vec<i32> = picked.iter().filter(|p| self.world.own.contains_key(&p.0) && !self.army.post_rid.contains_key(&p.0)).map(|p| p.2.id).collect();
                let front = self.front_less(&body, &gone, &front_mix, away_s.get());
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
                tours.borrow_mut().insert(rid, whole);
                let kept = tour_takes(stops, t, h) * self.army.razes.share(f, whole);
                saved += kept;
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
                let shares = hunt_shares(&self.army.hunt_book, (t, a / b.max(f32::EPSILON)), pt[2], lp[0] + lp[2]);
                // The pack and the fight's cost are no matter of the catch: each counts at what our ended hunts killed and
                // lost of what they were told (`hunt_shares`). At the catch, v1a193's 1,851 chases were told 1,016 of pack
                // and raider each and their hunters killed 107 metal; and nine tenths of what hunters lost over v1a122-131
                // fell on hunts whose raider got away
                let (saved, loss) = at_share(saved - pt[2], pt[2], lp[0] + lp[2], lp[1], shares);
                (pt[5], pt[6], pt[7]) = shares;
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
                let lp = loss_parts.get();
                told.insert(rid, Hunted { secs: t, over: a / b.max(f32::EPSILON), pack: parts.get()[2], cost: lp[0] + lp[2], ..Default::default() });
                // (with the posts' part left in: a post takes back whom it is worth more than, `called_off`, and would at once
                // take whom a hunt paid it for)
                gains.insert(rid, saved - loss + post_part.get());
                said.insert(rid, format!(
                    "[ANV-HUNT] f={f} {} #{rid} at ({:.0},{:.0}) n={} saved={saved:.0} loss={loss:.0} t={t:.0} us={a:.0} them={b:.0} stayed={:.0} met={:.0},{:.0} caught={:.0}/{:.0} razed={:.0}/{:.0} parts={:?}",
                    rd.name, rpos.x, rpos.z, hs.len(), (f - self.army.came.get(&rid).copied().unwrap_or(f)) as f32 / FPS, rpos.x, rpos.z,
                    self.army.hunt_book.iter().filter(|x| x.caught).count(), self.army.hunt_book.len(),
                    self.army.razes.came, self.army.razes.told_by(f), parts.get().map(|x| (x * 100.0).round() / 100.0)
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
        notes.extend(raiders.iter().filter_map(|r| said.remove(&r.0)));
        notes.extend(raiders.iter().filter_map(|r| fc_said.remove(&r.0)).flatten());
        let weighed: BTreeSet<i32> = raiders.iter().map(|r| r.0).collect();
        drop(raiders);
        for n in notes {
            g.log(&n);
        }
        // help asked of allies for the raids left with no answer; one met in another raider's hunt has its answer
        beyond.retain(|b| !in_fight.contains_key(&b.0.id));
        self.ask_help(g, &beyond, |id| {
            let (e, d) = self.world.enemies.get(&id).and_then(|e| self.def(e.def).map(|d| (e, d)))?;
            let reach = self.world.reach(id, d);
            (come(e.pos, e.vel, reach) || ours_side(e.pos)).then(|| (e.pos, reach + d.speed * (2 * super::SLOW) as f32 / FPS))
        });
        // a hunter taken from the body that a jammer walked with: the jammer goes back to the body (`jams_join`)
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
        self.army.hunt.extend(new);
        // The hunters this round gave nothing stay on their raider while they still beat all that is there (`stays_on`): a
        // hunt ends with its raider dead or gone, its hunters beaten, or better work for them. Let go because the rest of
        // the chase read `not worth it`, 71 of the 94 whose hunt far news had opened got nothing instead (v1a202 and
        // v1a203 replayed, teams 0 and 2, to 16:00). The larger raid comes first all the same: it was weighed above with
        // these hunters free
        let stay: BTreeMap<i32, i32> = stays_on(&was, &self.army.hunt, |us, e| {
            self.beats_there(us, e, seen_now.iter().chain(self.army.hunt_saw.get(&e).into_iter().flat_map(|s| &s.1)))
        });
        // it keeps its call to allies, when it is due and what it was told to take, and what is seen now is no news to it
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
            for (rid, whole) in tours.into_inner() {
                self.army.razes.tell(rid, f, whole, h);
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
        }
        // a hunter the round gave another raider, or none, says so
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
        // hunter of such a raider but the one with the longest walk to it guards that one and goes in with it
        // - near the foe only (`waits_for`): farther off than an order stands it walks on. Told to from anywhere, the front of
        // 85 hunters 18 s from their raider turned back round its own tail: a body of 30-95 stood at (1350-1830,1780-2460)
        // for two minutes while T2's and T3's bases fell 10-36 s away (v1a139 T1 f=49500-52900)
        let tick = (2 * super::SLOW) as f32 / FPS;
        let mut with: BTreeMap<i32, i32> = BTreeMap::new();
        {
            let mut by_e: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
            for &(u, e) in &hunts {
                by_e.entry(e).or_default().push(u);
            }
            for (e, us) in by_e.into_iter().filter(|x| x.1.len() > 1) {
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
                let Some((last, wait)) = waits_for(&far, REDECIDE_FRAMES as f32 / FPS) else { continue };
                // the last one in reach already: none is behind it, all go. One already guarding a hunter of the same
                // raider still on its way keeps it: the last changes as they walk, and each change was a new order
                // (sim hv0: 3,865 guards given in a game)
                let on_way = |m: i32| walks.iter().any(|x| x.0 == m && x.1 > 0.0);
                for &u in &wait {
                    let kept = self.army.hunt_guard.get(&u).copied().filter(|&m| m != u && us.contains(&m) && on_way(m));
                    with.insert(u, kept.unwrap_or(last));
                }
                // a ring of kept guards (each following another, none walking) stands still: its members guard the last
                let ring: Vec<i32> = wait
                    .iter()
                    .copied()
                    .filter(|&u| {
                        let mut at = u;
                        (0..us.len()).all(|_| match with.get(&at) {
                            Some(&m) => {
                                at = m;
                                true
                            }
                            None => false,
                        })
                    })
                    .collect();
                for u in ring {
                    with.insert(u, last);
                }
            }
        }
        for (u, e) in hunts {
            if let Some(&m) = with.get(&u) {
                let was = self.army.hunt_guard.get(&u) == Some(&m);
                if self.hunt_wait(g, u, m) && !was && self.army.hunt_guard.get(&u) == Some(&m) {
                    g.log(&format!("[ANV-REST] f={} #{u} guards #{m}, the last of the hunt on #{e}", g.frame));
                }
                continue;
            }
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
        self.army.moved_at.get(&u).is_some_and(|m| m.1.d2(&p) <= reach)
    }

    /// The party's next leg (`None`: the building itself), and the frame by which the slowest of it, ours and our allies',
    /// is there by its own walk over the ground from where it stands now
    fn raid_leg_to(&mut self, f: i32, leg: Option<Vec3>) {
        let to = leg.or(self.army.raid.values().next().copied());
        let ours = self.army.raid.keys().filter_map(|u| self.world.own.get(u)).map(|o| (o.def, o.pos));
        let walks = ours.chain(self.army.raid_allies.values().copied()).filter_map(|(def, at)| Some((self.def(def)?, at)));
        let secs = to.map_or(0.0, |to| walks.map(|(d, at)| self.walk_own(d, at, to, 0.0)).fold(0.0, f32::max));
        self.army.raid_leg = leg;
        self.army.raid_until = f.saturating_add((secs * FPS) as i32);
        self.army.raid_met = false;
    }

    /// Whether every ally's unit called to the goal stands at the leg, by where its army last told it to be
    fn goal_met(&self, leg: Vec3) -> bool {
        self.army.raid_allies.values().all(|&(def, at)| {
            self.def(def).is_none_or(|d| at.d2(&leg) <= d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS)
        })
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
        // (with no ally called, only the time: our own say by going idle that they are there)
        if !self.army.raid_met && (g.frame >= self.army.raid_until || called && self.goal_met(leg)) {
            self.army.raid_met = true;
            self.due.push(super::Due::Gather);
        }
    }

    /// The goal's allied hands still its own, and where their armies tell them to be (`goal_allies`)
    fn goal_told(&self, g: &Game) -> BTreeMap<i32, (i32, Vec3)> {
        let ours = |on: i32| {
            super::team::comes_free(on)
                || on >= 0 && self.world.enemies.get(&on).is_none_or(|e| self.def(e.def).is_some_and(|d| !d.mobile))
        };
        let told = super::team::free_of_allies(g).0;
        told.into_iter().filter(|r| self.army.raid_allies.contains_key(&r.0) && ours(r.3)).map(|r| (r.0, (r.1, r.2))).collect()
    }

    /// The members an ally's goal has called (`called`, a building's `goal_mark`) go where it says: they are lent to it until
    /// it calls them no more, and take no other work (`away`). One let go is given work at once (`rested`); one in contact is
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
            .collect();
        let old = std::mem::replace(&mut self.army.lent, lent.clone());
        self.army.rested.extend(old.keys().filter(|u| !lent.contains_key(u)));
        if old.len() != lent.len() {
            g.log(&format!("[ANV-LENT] f={} {} of ours to an ally's goal, {} before", g.frame, lent.len(), old.len()));
        }
        for (u, (e, p)) in lent {
            let Some(o) = self.world.own.get(&u).filter(|_| self.commander(u) == "raid") else { continue };
            let Some(d) = self.def(o.def) else { continue };
            let prey = self.world.enemies.get(&e).filter(|x| x.pos.d2(&p) <= d.radius && x.pos.d2(&o.pos) <= d.range_ground);
            let still = !g.order_on_way(u) && g.unit_order_count(u) == 0;
            if prey.is_some() {
                self.aim_unit(g, u, e, "raid");
            } else if !self.raid_told(u, p) || still && o.pos.d2(&p) > d.range_ground.max(d.radius) {
                self.army_move(g, u, p, "raid");
            }
        }
    }

    /// The party's gather at its leg, on an event only: a member went idle (it reached the leg, or its order ended) or one
    /// died (the rest may stand waiting for it).
    /// - A member with no order that was never told this leg is told it now. Its order is held while it still walks an
    ///   older one (`army_move`): the Grunt #1582, sent to a place by the army 30 frames before the party of two left,
    ///   stood at that place while the other went alone (sim idle22 f=11647-11790, the idle stop at 6:33).
    /// - One at the leg before the others guards the member with the longest walk left (its distance over its speed), so
    ///   none stands idle and the last does not walk alone, as the army's round does for a wave (`army_rest`).
    /// - Once none is still on its way, those with no order walk on to the next leg and the guarding ones go with them, no
    ///   order of their own needed; after the last leg the party is at its spot and `raid_party` fires on it.
    /// Asked of the party's members alone, a handful of order counts per event, nothing per tick
    pub fn raid_gather(&mut self, g: &mut Game) {
        let Some(leg) = self.army.raid_leg else { return };
        let party: Vec<i32> = self.army.raid.keys().copied().filter(|u| self.world.own.contains_key(u)).collect();
        let idle = |u: i32| !g.order_on_way(u) && g.unit_order_count(u) == 0;
        // the members with no order, and those still on their way: not idle and not guarding one that is. One whose guard
        // ended (the guarded one died) guards no longer
        let (free, busy): (Vec<i32>, Vec<i32>) = party.iter().copied().partition(|&u| idle(u));
        for u in &free {
            self.army.raid_wait.remove(u);
        }
        let mut walking: Vec<i32> = busy.into_iter().filter(|u| !self.army.raid_wait.contains(u)).collect();
        // the members the raid commands now: one in contact is micro's till it ends (`Brain::commander`)
        // told the leg and led off it since (a target, a guard of another that then died) is not at it: sent there again.
        // Counted as there, the Tick #7909, 1,560 from its leg when the Sharpshooter #5795 it guarded died, ended the leg
        // and stood with no order (sim vi7 f=47610-47670, the idle stop at 26:29)
        let at_leg = |u: i32| {
            self.world.own.get(&u).is_some_and(|o| {
                self.def(o.def).is_some_and(|d| o.pos.d2(&leg) <= d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS)
            })
        };
        let (late, there): (Vec<i32>, Vec<i32>) =
            free.into_iter().filter(|&u| self.commander(u) == "raid").partition(|&u| !self.raid_told(u, leg) || !at_leg(u));
        for u in late {
            if self.army_move(g, u, leg, "raid") {
                walking.push(u);
            }
        }
        let left = |u: i32| {
            self.world.own.get(&u).map_or(0.0, |o| self.def(o.def).map_or(0.0, |d| self.walk_own(d, o.pos, leg, 0.0)))
        };
        // (none is waited for past the time the slowest was told to need: one held up on its way held the party for good)
        let waits = g.frame < self.army.raid_until;
        if let Some(last) = walking.iter().copied().max_by(|&a, &b| left(a).total_cmp(&left(b)).then(b.cmp(&a))).filter(|_| waits || there.is_empty()) {
            for u in there {
                if self.chain(g, u, "raid") {
                    g.guard(u, last, 0);
                    self.army.raid_wait.insert(u);
                    // the order stands 10 s like any other, its place still this leg
                    if let Some(m) = self.army.moved_at.get_mut(&u) {
                        m.0 = g.frame;
                    }
                    g.log(&format!("[ANV-REST] f={} #{u} guards #{last}, the last of the raid party", g.frame));
                }
            }
            return;
        }
        // the time is over with the last of them still held up: those that guard it there walk on without it
        let there = if there.is_empty() && !waits { std::mem::take(&mut self.army.raid_wait).into_iter().collect() } else { there };
        if there.is_empty() {
            return;
        }
        // our allies' units walk to it too: `goal_allies` says when they are there
        if waits && !self.goal_met(leg) {
            return;
        }
        let next = self.army.raid_legs.pop_front();
        g.log(&format!(
            "[ANV-GATHER] f={} n={} at ({:.0},{:.0}) -> {} legs left={}",
            g.frame,
            party.len(),
            leg.x,
            leg.z,
            next.map_or("the spot".to_string(), |p| format!("({:.0},{:.0})", p.x, p.z)),
            self.army.raid_legs.len()
        ));
        self.army.raid_musters = false;
        self.raid_leg_to(g.frame, next);
        if let Some(p) = next {
            for u in there {
                self.army_move(g, u, p, "raid");
            }
        }
    }

    /// What the kinds of these members have destroyed so far this game (`did`), the attack book's measure of what an
    /// attack destroyed: what the kinds destroyed while it lasted. Kinds, not units: the engine's damage is booked by kind
    fn did_of(&self, kinds: &BTreeSet<i32>) -> f32 {
        kinds.iter().map(|&k| self.did.range((k, i32::MIN)..=(k, i32::MAX)).map(|x| x.1 .0).sum::<f32>()).sum()
    }

    /// The attack book with the attack still going counted where it has already proved its forecast wrong: its dead past
    /// the loss it was weighed at, or what it destroyed past the gain. Closed only when the body left attack, the book
    /// learned nothing while one attack of 54 ran four minutes into Punishers, Goliaths and Banishers: weighed at
    /// `loss=1892`, it lost 7,690 for 8,435 destroyed, every target in it read `loss=2398` on a book of 2192/98
    /// (sim seed_od6_1 f=28057-35257, 15:35-19:35); a player sees the fight going badly while it goes.
    /// A forecast not yet contradicted adds nothing: the fight has not reached its end, and it counted in full against
    /// the dead so far read every walk to the fight as an attack that lost nothing
    fn att_book_live(&self) -> [f32; 4] {
        let mut b = self.army.att_book;
        let Some((worth, loss, sent, kinds, kd, ..)) = self.army.att_open.as_ref() else { return b };
        let dead: f32 = sent.iter().filter(|m| !self.world.own.contains_key(&m.0)).map(|m| m.1).sum();
        let did = (self.did_of(kinds) - kd).max(0.0);
        book_proved(&mut b, (*worth, *loss), did, dead);
        b
    }

    /// An attack ended (the body's mode changed): what it was weighed at goes into the book against what it did, once it
    /// reached its fight. The forecast's gain and loss are the fight's, after a walk of `t` s; an attack turned home on
    /// the way tested none of it. Booked whole, two attacks turned to defend after 10 s of walking read
    /// `weighed destroyed=8192 ... destroyed=154` and `8088 ... destroyed=0`: the book stood at 154/16280 from 8:15, every
    /// attack after it was priced at 1% of its gain, and an army of 42 (14,000 metal, 1.3x theirs) stood on intercepts
    /// at home till their tier-2 push took the commander at 22:23 (sim gate od16 f=11557-14857, `att=-2.1` at f=26257)
    fn att_close(&mut self, g: &mut Game) {
        let Some((worth, loss, sent, kinds, kd, from, t, t_fight)) = self.army.att_open.take() else { return };
        // (from 0.0: an empty sum of floats is -0.0, logged and said as "-0 lost", v1a87)
        let dead: f32 = sent.iter().filter(|m| !self.world.own.contains_key(&m.0)).fold(0.0, |s, m| s + m.1);
        // the kinds as they went: those of the dead are gone from `own` by now
        let did = (self.did_of(&kinds) - kd).max(0.0);
        // an attack turned before its walk was over tested nothing, and books nothing, neither the forecast nor what it
        // met on the way: its fights last seconds (`t_fight` 0-6 s against walks of 20-110 s), so a share of the fight
        // read 0 for almost every attack, and what the walk met alone went in: the book stood at 17,964 destroyed for
        // 6,655 weighed and an attack of 51 lost 4,072 for 91 (sim seed_od17_1 f=48427). Dead past the loss it was
        // weighed at are no untested forecast but one proved wrong: they stay in, as `att_book_live` counted them while
        // it went on. Dropped here, an attack shot to pieces on its way was forgotten as it ended (review 2026-12-27)
        let went = (g.frame - from) as f32 / FPS;
        if went < t {
            book_proved(&mut self.army.att_book, (worth, loss), 0.0, dead);
            g.log(&format!(
                "[ANV-ATTB] f={} attack of {} turned after {went:.0}s of a {t:.0}s walk: {} (destroyed={did:.0} lost={dead:.0} loss={loss:.0})",
                g.frame, sent.len(), if dead > loss { "its loss booked" } else { "not booked" }
            ));
            return;
        }
        let b = &mut self.army.att_book;
        b[0] += worth;
        b[1] += did;
        b[2] += loss;
        b[3] += dead;
        g.log(&format!(
            "[ANV-ATTB] f={} attack of {} after {went:.0}s of walk {t:.0}s fight {t_fight:.0}s weighed destroyed={worth:.0} loss={loss:.0}: destroyed={did:.0} lost={dead:.0}; all so far destroyed={:.0}/{:.0} loss={:.0}/{:.0}",
            g.frame, sent.len(), b[1], b[0], b[3], b[2]
        ));
        // in chat only a dunk gets a word (`Remarks::won`); every attack is closed against its forecast in the line above
        let com = self.def(self.our_com).map_or(f32::INFINITY, |c| c.value(self.defs.e_per_m));
        let line = self.remarks.borrow_mut().won(did, dead, worth, loss, com);
        if let Some(line) = line {
            self.chat(g, g.frame, crate::game::Hear::All, &line);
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
        let held = self.army.raid_prey.is_some();
        let spot = match (self.army.raid_guess.is_some(), held, empty) {
            (false, ..) => "known",
            (_, true, _) => "held",
            (_, _, true) => "empty",
            _ => "unseen",
        };
        // (one beaten before it saw the spot took nothing there either: left out, it was priced as a raid on a building seen)
        if let Some(at) = self.army.raid_guess.take() {
            super::team::guess_ended(g.ally, &at, worth, held);
            let s = self.army.raid_spots.entry(super::team::spot_key(&at)).or_default();
            s[0] += worth;
            s[1] += if held { worth } else { 0.0 };
        }
        self.army.raid_sent_worth += worth;
        let b = &mut self.army.raid_book;
        b.iter_mut().zip(did).for_each(|(sum, x)| *sum += x);
        g.log(&format!(
            "[ANV-RAIDB] f={} party of {} weighed worth={worth:.0} loss={loss:.0} spot={spot}: took={:.0} lost={dead:.0}; all so far worth={:.0} took={:.0} loss={:.0} lost={:.0}",
            g.frame, sent.len(), took, b[0], b[1], b[2], b[3]
        ));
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
        let con = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| d.mobile && d.builder && !d.flies)
            .max_by(|a, b| a.build_speed.total_cmp(&b.build_speed))
            .cloned();
        let (Some((footprint, mex_bt, mex_id, mex_v)), Some(con_d)) = (mex, con) else {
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
                    .filter(|d| !d.mobile || (d.commander && e.uncertainty(&self.defs, f, 0.0) <= sight))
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
        let known = |e: i32| self.world.enemies.contains_key(&e);
        let mut alive = alive;
        if self.army.raid_open.is_some() && self.army.raid_fell(known) {
            if let Some(at) = self.army.raid_next(known) {
                alive.values_mut().for_each(|p| *p = at);
                g.log(&format!(
                    "[ANV-RAIDP] f={f} on n={} to ({:.0},{:.0}): razed={:.0}, {} left of the field",
                    alive.len() + self.army.raid_allies.len(), at.x, at.z, self.army.raid_razed, self.army.raid_field.len() + 1
                ));
            }
        }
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
                    alive.values_mut().for_each(|at| *at = p);
                }
            }
        }
        let walker = self.army.raid_prey.filter(|&id| roams(id)).and_then(|id| built.iter().find(|b| b.0 == id)).copied();
        if let Some(b) = walker {
            alive.values_mut().for_each(|at| *at = b.1);
        }
        if !alive.is_empty() {
            let spot = *alive.values().next().unwrap_or(&enemy_home);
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
            // what meets it where it stands now: the enemies whose reach covers it this tick
            let here = them_at(c, tick);
            let beats = |foes: &[(i32, f32)]| self.force_of(&us, foes).strength() <= self.force_of(foes, &us).strength();
            // the odds asked only where the foes as expected beat it, so a party never turns back that did not before
            // (while it musters its members walk to it one by one, and it stands nowhere yet: each meets what it meets alone)
            let odds = if self.army.raid_musters || here.is_empty() || !beats(&here) { 0.0 } else { beaten_odds(&here, beats) };
            let stake: f32 = party.iter().filter_map(|m| self.def(m.2)).map(|d| d.value(ev)).sum();
            let beaten = odds > 0.0 && turns_back(odds, self.army.raid_open.as_ref().map_or(0.0, |o| o.0) + self.army.raid_prize, stake);
            // each higher risk the party goes on against is logged once
            if !beaten && odds > self.army.raid_dared {
                self.army.raid_dared = odds;
                g.log(&format!(
                    "[ANV-RAIDP] f={f} on n={} at ({:.0},{:.0}) spot ({:.0},{:.0}): odds={odds:.3} party={stake:.0}",
                    party.len(), c.x, c.z, spot.x, spot.z
                ));
            }
            let target = walker.or_else(|| at_spot(spot));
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
            let raze_s = target.and_then(|t| self.world.enemies.get(&t.0)).and_then(|e| self.def(e.def)).map_or(0.0, |md| {
                let dps: f32 = party.iter().filter_map(|m| self.def(m.2)).map(|d| self.defs.dps(d, md)).sum();
                md.health / dps.max(f32::EPSILON)
            });
            let mine: Vec<(i32, Vec3, i32)> = party.iter().filter(|m| alive.contains_key(&m.0)).map(|m| (m.0, m.1, m.2)).collect();
            let home = if beaten { None } else { self.home_calls(&mine, spot, raze_s, to_take, |p| them_at(p, tick)) };
            let why = if beaten {
                Some("beaten where it stands")
            } else if let Some(h) = &home {
                g.log(&format!("[ANV-RAIDP] f={f} home {h}"));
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
                    if !self.army.raid_prey.is_some_and(known) {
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
                            _ if self.army.raid_leg.is_some_and(|l| !self.army.raid_wait.contains(&u) && !self.raid_told(u, l)) => {
                                if let Some(l) = self.army.raid_leg {
                                    self.army_move(g, u, l, "raid");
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
            // nobody of the party sent is left: booked by its open forecast, as each death already took its unit off
            // `army.raid` (`Army::leave`); asked of that list, no dead party was ever booked (v1a150-157: 28 of 414)
            g.log(&format!("[ANV-RAIDP] f={f} end: the party is dead, razed={:.0}", self.army.raid_razed));
            self.raid_close(g, false);
            self.army.raid.clear();
            self.army.raid_key = None;
            self.army.raid_leg = None;
            self.army.raid_legs.clear();
        }
        // each free member: id, place, def, speed, value, hp, half width
        // - and our allies' that are bound to nothing: the goal is the side's, not one army's. No second goal calls them
        //   while an ally has one out, so the side's armies take one field together (`goal_mark`)
        // - and none of ours an ally's goal called a moment ago: it is that goal's before our own army has read it
        let (told, led) = super::team::free_of_allies(g);
        let asked = super::team::called_to_goals(g);
        let one_out = led.iter().any(|&e| goal_of(e).is_some());
        let lent = told.into_iter().filter(|r| !one_out && super::team::comes_free(r.3)).map(|r| (r.0, r.1, r.2));
        let free: Vec<(i32, Vec3, i32, f32, f32, f32, f32)> = self
            .army
            .members
            .iter()
            .filter(|u| !self.army.away(u) && !asked.contains(u))
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.id, o.def, o.pos))
            .chain(lent)
            // one with an enemy on it this tick is in a fight, not free: the fewest that just won where they gathered were
            // beaten there a tick later by the next of theirs to come, and sent again from the same fight (v1a11
            // f=17197-18187 at (2600-2800,2400), our base under their raid: 54 sends and ends to (5664,768), every one
            // `beaten where it stands` 2-10 s out); the fight at home is the army's
            // (an enemy seen or on radar: an unseen one's disc of where it may be covers the whole base by then, and with it
            // counted no member was free from 7:05 on, replayed)
            .filter(|o| !armed.iter().any(|&(_, p, reach, speed, u)| u == 0.0 && p.d2(&o.2) <= reach + speed * tick))
            // ...nor one the end check would call beaten where it stands: it reads the unseen too, by the share of the
            // disc they may have crossed, and a member sent from inside it was ended a second out and sent again from
            // the same place, 14 times a minute (sim gate 16:00-17:00, `beaten where it stands here=[corcom:0.00]`)
            .filter(|o| {
                let h = them_at(o.2, tick);
                h.is_empty() || {
                    let me = [(o.1, 1.0)];
                    self.force_of(&me, &h).strength() > self.force_of(&h, &me).strength()
                }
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
        // the walk from `from` to `to`: past each tower whose reach the line crosses, a step beside it, just out of its
        // reach (`pad`, the walker's own half width: a weapon reaches the body's edge). A tower over the spot itself is
        // fought there (`them_at`), not walked round, and one already on us is walked out of, not round
        let route = |from: Vec3, to: Vec3, pad: f32| -> Vec<Vec3> {
            let (dx, dz) = (to.x - from.x, to.z - from.z);
            let len = (dx * dx + dz * dz).sqrt().max(f32::EPSILON);
            let mut steps: Vec<(f32, Vec3)> = towers
                .iter()
                .filter(|t| t.0.d2(&to) > t.1 + pad && t.0.d2(&from) > t.1 + pad)
                .filter_map(|t| {
                    let along = (((t.0.x - from.x) * dx + (t.0.z - from.z) * dz) / len).clamp(0.0, len);
                    let q = Vec3::new(from.x + dx * along / len, to.y, from.z + dz * along / len);
                    let off = q.d2(&t.0);
                    (off < t.1 + pad).then(|| {
                        let (nx, nz) = if off > f32::EPSILON { ((q.x - t.0.x) / off, (q.z - t.0.z) / off) } else { (-dz / len, dx / len) };
                        let r = t.1 + 2.0 * pad;
                        (along, Vec3::new((t.0.x + nx * r).clamp(0.0, mw), to.y, (t.0.z + nz * r).clamp(0.0, mh)))
                    })
                })
                .collect();
            steps.sort_by(|a, b| a.0.total_cmp(&b.0));
            steps.into_iter().map(|x| x.1).chain(std::iter::once(to)).collect()
        };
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
        // (`felled`), and as a spot of its own it would be paid twice
        let their_bp = self.their_bp();
        let prizes: std::cell::RefCell<BTreeMap<i32, f32>> = Default::default();
        spots.extend(built.iter().filter(|b| b.2.is_none()).filter_map(|b| {
            let e = self.world.enemies.get(&b.0)?;
            let d = self.def(e.def).filter(|d| !d.is_armed() || d.commander)?;
            let prize = if d.commander { self.com_prize(g, e.team) } else { 0.0 };
            if prize > 0.0 {
                prizes.borrow_mut().insert(b.0, prize);
            }
            let worth = self.kill_worth(g, d, b.1, their_bp) + self.hid_worth(e, d, g.frame) + prize;
            let rate = (worth - b.3) / (b.3 / self.their_m_inc.max(f32::EPSILON)).min(self.h).max(1.0 / FPS);
            let t_min = quickest(&free, b.1);
            (worth > 0.0).then(|| (b.1, worth, rate, worth / t_min.max(1.0 / FPS), d.id, b.0))
        }));
        // and each extractor of theirs forecast and not seen (`guessed`), weighed as a seen one is. Left out, with only
        // seen spots raided, the raids all but stopped and every game went slower: sim kf (with the need floor below)
        // 18:15/28:07/-/- against kd's 12:42/17:34/23:10/-, 0-2 parties a game. That ke_0's early parties ended at empty
        // spots (`lit=0/8`) is for the scout to answer by looking, not for the raid to answer by staying home
        spots.extend(guessed.iter().filter_map(|&(id, at, rate)| {
            let worth = mex_v + rate * t_c(at);
            let t_min = quickest(&free, at);
            (worth > 0.0).then(|| (at, worth, rate, worth / t_min.max(1.0 / FPS), mex_id, id))
        }));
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
        // and sent to the next: `sent / end: the target is gone` 11 times in minute 17 (v1a44, f=30487-30637)
        let guns: Vec<(Vec3, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).filter(|d| d.range_ground > 0.0 && !d.builder).map(|d| (o.pos, d.range_ground)))
            .collect();
        spots.retain(|s| !guns.iter().any(|(p, r)| p.d2(&s.0) <= *r));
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
        seeds.sort_by(|&a, &b| (spots[b].1 / secs(b)).total_cmp(&(spots[a].1 / secs(a))).then(a.cmp(&b)));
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
        let record = self.fought_record(f);
        // the largest field of theirs we know and what this look says of it, told with the goal: v1a198's side never went at a
        // field of 4,301 metal held by 418 at 9:00, and nothing told whether it wasn't seen or was priced away
        let largest = spots.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|s| (s.5, s.0, s.1, s.6.len() + 1));
        let is_largest = |id: i32| largest.is_some_and(|l| l.0 == id);
        let mut verdict = String::from("nothing new there");
        // after a search that found no party, only the spots something changed for (see `freed`, `gone` above):
        // - a building new to us;
        // - one a gone one of theirs stood by, or by the straight way there from any free member;
        // - one a freed member makes pay: a party without it was weighed, so its own trip is the least the party takes,
        //   and the worth by the book over that, less what its time away costs, must come out over nothing
        if kept {
            let (seen, book, found) = (&self.army.raid_weighed, self.army.raid_book, &self.army.raid_spots);
            let books = [book_of(&book, found, false), book_of(&book, found, true)];
            let body = freed.iter().filter_map(|m| self.def(m.2)).map(|d| self.away_rate(d, record)).fold(f32::MAX, f32::min);
            spots.retain(|s| {
                let gain = s.1 + s.7;
                let worth_up = guess_worth(raid_worth(gain, &books[usize::from(s.5 < 0)]).max(gain), gain, &s.0, s.5, found);
                std::iter::once(s.5).chain(s.6.iter().map(|r| r.0)).any(|e| seen.binary_search(&e).is_err())
                    || worth_up / quickest(&freed, s.0).max(1.0 / FPS) > body
                    || gone.iter().any(|x| free.iter().any(|m| seg_dist(x.1, m.1, s.0) <= x.2))
            });
        }
        spots.sort_by(|a, b| b.3.total_cmp(&a.3));
        // why no party went: extractors known, those no party of ours wins at, those whose worth is under the loss
        let (known, mut lost, mut dear) = (spots.len(), 0, 0);
        let mut best: Option<Goal> = None;
        // the least any party is charged for its time away: its cheapest member in the body (`in_body`) over the
        // straight trip. A spot whose worth, weighed by the book as below at the most, is under that is passed before any
        // party is weighed there: none can win it. Weighed whole, 273 of 289 spots went through the halving each search,
        // every one `worth under loss`, 60 searches a minute up to 108 ms each (g8v8a, the 8v8, t3 at 18:00-28:00)
        let least_body = free.iter().filter_map(|m| self.def(m.2)).map(|d| self.away_rate(d, record)).fold(f32::MAX, f32::min);
        let found = self.army.raid_spots.clone();
        // the body the front was weighed with, and what comes to it: a goal that takes from it is charged (`front_less`)
        let front_mix = self.enemy_mix();
        let at_front: Vec<(i32, f32)> = self
            .army
            .members
            .iter()
            .filter(|u| !self.army.away(u) && !self.army.post_rid.contains_key(u))
            .filter_map(|u| self.world.own.get(u))
            .map(|o| (o.def, 1.0))
            .collect();
        let books = [book_of(&self.army.raid_book, &found, false), book_of(&self.army.raid_book, &found, true)];
        let us_all = super::econ::merge_kinds(&free.iter().map(|p| (p.2, 1.0)).collect::<Vec<_>>());
        self.time_part("raidp.setup", &mut t_setup);
        let mut t_loop = std::time::Instant::now();
        for (at, worth, rate, bound, md, id, rest, fell) in spots {
            let mut tq = std::time::Instant::now();
            let Some(mdef) = self.def(md) else { continue };
            let floor = best.as_ref().map_or(0.0, |b| b.v);
            if bound <= floor {
                if verdict.starts_with("nothing") {
                    verdict = format!("not looked at: the goal chosen pays more a second ({floor:.1})");
                }
                break;
            }
            // the most any party makes of the field a second: its worth by the book over the quickest trip there and the
            // time all of them take to raze it (`bound`; fewer and slower ones take longer), less the least its time away
            // costs. One at no more than nothing, or than the best found, is passed unweighed: 184 of 512 won with all and
            // went through 7 weighs each, every one coming out under nothing, 44 ms of a 53 ms search (g8v8b t0 replayed, 22:00)
            let book = books[usize::from(id < 0)];
            let gain = worth + fell;
            let worth_up = guess_worth(raid_worth(gain, &book).max(gain), gain, &at, id, &found);
            let t_least = (gain / bound.max(f32::EPSILON)).max(1.0 / FPS);
            if worth_up / t_least - least_body <= floor {
                dear += 1;
                if is_largest(id) {
                    verdict = format!("pays {:.1} a second by the quickest, one unit's place {least_body:.1}", worth_up / t_least);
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
            // theirs, what the towers on the way take, the way). They gather where the one of them nearest their middle
            // stands, on ground that is stood on, and set out together: with no tower on the way a party had no leg but the
            // target itself, and came to it one by one
            let weigh = |k: usize, n: usize| -> Weighed {
                let picked = &cands[..k];
                let hs = picked.iter().map(|p| p.3).fold(f32::MAX, f32::min);
                let slow = picked.iter().min_by(|a, b| a.3.total_cmp(&b.3)).map_or(0, |p| p.2);
                let pad = picked.iter().map(|p| p.6).fold(0.0, f32::max);
                let c = picked.iter().fold(Vec3::new(0.0, 0.0, 0.0), |s, p| s.add(&p.1)).scale(1.0 / k as f32);
                let c = picked.iter().map(|p| p.1).min_by(|a, b| a.d2(&c).total_cmp(&b.d2(&c))).unwrap_or(c);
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
                (t, self.force_of(&us, &them).strength(), self.force_of(&them, &us).strength(), hit, path, felled(&them, md))
            };
            // no more go than the field pays for: each away costs at least `least_body` a second
            let k_most = ((worth_up / t_least - floor) / least_body.max(f32::EPSILON)).ceil();
            let k_most = if k_most.is_finite() { (k_most.max(1.0) as usize).min(cands.len()) } else { cands.len() };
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
                let (t, a, b, hit, _, fell) = ask(k);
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
                // - and one only guessed held by what the side's raids found at that very spot (`guess_worth`)
                let worth_b = guess_worth(raid_worth(gain, &book), gain, &at, id, &found);
                let loss_b = (loss * (book[3] + loss) / (book[2] + loss).max(f32::EPSILON)).min(party_m.max(loss));
                // and what its members would have earned meanwhile (`away_rate`): free, a party
                // of one went out on `v=0.1` for a worth of 16 (v1a32 replayed f=12187), 51% of the army away at the mean
                let held: f32 = cands[..k].iter().filter_map(|p| self.def(p.2)).map(|d| self.away_rate(d, record)).sum::<f32>() * t;
                // and what the front they leave loses without them, as a hunt is charged (v1a205 10:17: 25 fighters bound to
                // a far goal for 379 s while two bases fell)
                let gone: Vec<i32> = cands[..k].iter().filter(|p| own(p.0)).map(|p| p.2).collect();
                let held = held + self.front_less(&at_front, &gone, &front_mix, t);
                (goal_pays(a > b, worth_b, loss_b, held, t), worth_b, loss_b, held, loss, gain)
            };
            // as many go as make the most of it, from the fewest that win up. The fewest alone win by a hair and are
            // told to lose nearly all they are: most fields came out `worth under loss` by that count alone
            let k = hunters_sent(fewest_that_win(k_most, |k| { let w = ask(k); w.1 > w.2 }), k_most, |k| value(k).0);
            self.time_part("raidp.halve", &mut tq);
            let (t, a, b, hit, path, fell) = ask(k);
            let (v, worth, loss, held, loss_f, gain) = value(k);
            if v <= 0.0 {
                dear += 1;
            }
            if is_largest(id) {
                verdict = format!("{k} for {} of it: v={v:.1} worth={worth:.0}/{gain:.0} fell={fell:.0} loss={loss:.0} held={held:.0} t={t:.0} us={a:.0} them={b:.0}", n + 1);
            }
            if v > floor {
                let round = path.len() - 1 - usize::from(k > 1);
                best = Some(Goal {
                    v,
                    at,
                    id,
                    party: cands[..k].iter().map(|p| (p.0, p.2, p.1, p.4)).collect(),
                    weighed: (gain, loss_f),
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
        let largest = largest.map_or(String::from("none"), |l| format!("{:.0} in {} at ({:.0},{:.0}): {verdict}", l.2, l.3, l.1.x, l.1.z));
        // a base that needs these very units is not left for the goal: the same question as ends one on its way
        let held_home = best.as_ref().and_then(|b| {
            let mine: Vec<(i32, Vec3, i32)> =
                b.party.iter().filter(|p| self.world.own.contains_key(&p.0)).map(|p| (p.0, p.2, p.1)).collect();
            let md = self.world.enemies.get(&b.id).map_or(mex_id, |e| e.def);
            self.home_calls(&mine, b.at, raze.get(&md).copied().unwrap_or(0.0), b.weighed.0, |p| them_at(p, tick))
        });
        if let Some(h) = &held_home {
            g.log(&format!("[ANV-RAIDP] f={f} kept {h}"));
        }
        match best.filter(|_| held_home.is_none()) {
            Some(Goal { v, at, id, party, weighed, now, mut field, path, note }) => {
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
                    "[ANV-RAIDP] f={f} sent n={} of {} to ({:.0},{:.0}) v={v:.1} {note} allies={} from=({:.0},{:.0}) here=[{}] largest={largest} units={:?}",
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
                let first = legs.pop_front();
                self.army.raid_wait.clear();
                // the army hands each member to the raid before the raid orders it (`Brain::chain`; sim chain6 f=8077: a
                // Rover ordered by the raid while the army still held it)
                // - and one in contact is micro's till that ends: told its leg then (`raid_gather`, `raid_told`). Ordered
                // here all the same, the Pawn #4927 was refused (sim vl10 f=29257, the insubordination stop at 16:15)
                for &(u, ..) in &ours {
                    self.army.raid.insert(u, at);
                    if let Some(p) = first.filter(|_| self.commander(u) == "raid") {
                        self.army_move(g, u, p, "raid");
                    }
                }
                // members left the body: a jammer walking with one goes back to the body (`jams_join`)
                self.due.push(super::Due::Jams);
                self.army.raid_open = Some((weighed.0, weighed.1, party.iter().map(|p| (p.0, p.3)).collect()));
                self.army.raid_prey = (id >= 0).then_some(id);
                self.army.raid_hunt = id == HUNTED;
                self.army.raid_prize = prize;
                self.army.raid_guess = (self.army.raid_prey.is_none() && !self.army.raid_hunt).then_some(at);
                self.army.raid_musters = party.len() > 1;
                self.army.raid_now = now;
                self.army.raid_razed = 0.0;
                self.army.raid_field = field;
                self.army.raid_allies = allies.iter().map(|p| (p.0, (p.1, p.2))).collect();
                self.raid_leg_to(f, first);
                self.army.raid_legs = legs;
                self.army.raid_sent = f;
                self.army.raid_dared = 0.0;
                self.army.raid_key = None;
                // told at once: an ally that weighs its goal in this same frame counts none of these too
                self.tell_calls(g);
            }
            None => {
                g.log(&format!(
                    "[ANV-RAIDP] f={f} none: free={} towers={} buildings={} extractors={} on spots={known} lost at={lost} worth under loss={dear} why: {why}; largest={largest}",
                    free.len(),
                    towers.len(),
                    built.len(),
                    built.iter().filter(|b| b.2.is_some()).count()
                ));
                self.army.raid_key = Some(armed_now);
                // every building known now is weighed: the new ones just now, the rest before (bounded by what is known)
                let mut ids: Vec<i32> = built.iter().map(|b| b.0).chain(guessed.iter().map(|x| x.0)).chain(hidden.then_some(HUNTED)).collect();
                ids.sort_unstable();
                self.army.raid_weighed = ids;
                self.army.raid_free = free_ids;
            }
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
    /// party's coming now and its coming after the goal is worth more than the goal (`home_first`). At hand: our other
    /// fighters and the allies' that reach it by the time the party would, and the guns that stand there. v1a205 11:30-13:28:
    /// a base, a hill and two Commanders fell, 13,767 lost for 3,097, while 25 fighters went on to a goal they never reached
    fn home_calls(
        &self,
        party: &[(i32, Vec3, i32)],
        spot: Vec3,
        raze_s: f32,
        to_take: f32,
        them: impl Fn(Vec3) -> Vec<(i32, f32)>,
    ) -> Option<String> {
        let lead = party.iter().filter_map(|m| self.def(m.2).map(|d| (m.1, d))).min_by(|a, b| a.1.speed.total_cmp(&b.1.speed))?;
        let held = self.held_ground(true);
        let foes: Vec<(Vec3, &Def)> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar)
            .filter_map(|e| self.def(e.def).filter(|d| d.is_armed() && d.mobile && !d.flies && !d.builder).map(|d| (e.pos, d)))
            .filter(|x| held(x.0))
            .collect();
        if foes.is_empty() {
            return None;
        }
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
        for &(at, d) in &foes {
            // (one group is asked about once: those within its guns' reach stand with it)
            if told.iter().any(|t| t.0.d2(&at) <= t.1) {
                continue;
            }
            told.push((at, d.range_ground));
            let foe = them(at);
            let now = self.walk_secs(lead.1, lead.0, at, lead.1.range_ground, lead.1.speed);
            let near: Vec<(i32, f32)> = self
                .army
                .members
                .iter()
                .filter(|u| !party.iter().any(|m| m.0 == **u))
                .filter_map(|u| self.world.own.get(u))
                .filter_map(|o| self.def(o.def).map(|d| (o.pos, d)))
                .filter(|(p, d)| d.is_armed() && self.walks_by(d, *p, at, d.range_ground, now))
                .map(|(_, d)| (d.id, 1.0))
                .chain(self.allies_by(at, now))
                .chain(ours.iter().filter(|(p, d)| d.is_armed() && p.d2(&at) <= d.range_ground).map(|(_, d)| (d.id, 1.0)))
                .collect();
            let wins = |us: &[(i32, f32)]| {
                let us = super::econ::merge_kinds(us);
                self.force_of(&us, &foe).strength() > self.force_of(&foe, &us).strength()
            };
            let with: Vec<(i32, f32)> = near.iter().copied().chain(party.iter().map(|m| (m.2, 1.0))).collect();
            if wins(&near) || !wins(&with) {
                continue;
            }
            // what the group razes and when, nearest first: the way to each and its health against their guns
            let speed = foe.iter().filter_map(|x| self.def(x.0)).filter(|d| d.speed > 0.0).map(|d| d.speed).fold(f32::MAX, f32::min);
            let mut by: Vec<(f32, &Def)> = ours.iter().map(|(p, d)| (p.d2(&at), *d)).collect();
            by.sort_by(|a, b| a.0.total_cmp(&b.0));
            // along: a bound - the straight way between rings round the group, so what falls is told soon, never late
            let mut when = 0.0;
            let mut out = 0.0;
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
            if let Some(saved) = home_first(&falls, now, after, to_take) {
                return Some(format!(
                    "n={} at=({:.0},{:.0}) foes={} near={} now={now:.0}s after={after:.0}s saved={saved:.0} left={to_take:.0}",
                    party.len(), at.x, at.z, foe.iter().map(|x| x.1).sum::<f32>().round(), near.len()
                ));
            }
        }
        None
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
        for u in std::mem::take(&mut self.army.rested) {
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

    /// A hunter guards `b`: on a meeting, the building of ours the raider is due at, one order while it waits there; on a
    /// raider with armed company, the hunter with the longest walk to it, so they go in together (`hunt`).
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
        self.army.waits_on.remove(&u);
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
        need: &dyn Fn(f32) -> (Force, Vec<(i32, f32)>),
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
        let mut wave: Vec<(i32, f32)> = Vec::new();
        let mut slowest = (0.0f32, None);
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
        let mut fight_end: Option<f32> = None;
        let mut start: Option<(f32, Option<(&(i32, Vec3, &Def), &Vec3)>)> = None;
        for &(ti, x, p) in &coming {
            if fight_end.is_some_and(|e| ti > e) {
                break;
            }
            wave.push((x.2.id, 1.0));
            slowest = (ti, Some((x, p)));
            // the wave's fire on what stands there, closing on what outranges it (`force_of`): weighed against their
            // army's mix, Blitzes read as beating two Light Laser Towers and the commander between them, went alone
            // ahead of the Stouts, and six died for one tower (sim hh1 f=12127-12542: `wave=13/15 beats=5106/2027`,
            // the towers' reach 435 against the Blitz's 172); their mix only where nothing is known to stand there
            let (g, there) = need(ti);
            let w = self.force_of(&wave, if there.is_empty() { &mix } else { &there });
            if w.strength() > g.strength() {
                fight_end = Some(ti + g.hp / w.dps.max(f32::EPSILON));
                start.get_or_insert((ti, Some((x, p))));
            }
        }
        let wave_t = slowest.0;
        if let Some(s0) = start {
            slowest = s0;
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
            "{who} wave={}/{} beats={:.0}/{:.0} wave_t={wave_t:.0}s off_ground={off_ground} rows={rows} spread={spread_to} behind={behind}",
            wave.len(),
            coming.len(),
            // (the wave's strength over what it must beat by the time the fight starts)
            {
                let there = need(slowest).1;
                self.force_of(&wave, if there.is_empty() { &mix } else { &there }).strength()
            },
            need(slowest).0.strength()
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

    /// Whether our unit `u` can bring its gun to bear on their unit `e` by going after it: it hurts it, and it has it in
    /// reach or is the faster. One that can't is sent to its place instead, where the foe comes to it or does not: sent
    /// after a faster one, it trails it out of every fight (the Gator #1253 led 12-19 of ours from 9:43 to 10:13 in sim
    /// tw64 and lost nothing)
    /// - and only into company: the fight at it, ours already in reach of it with this one against theirs whose reach
    ///   covers it, is won by the square law. A member let go on its own after the unit met ran ahead of the body into
    ///   that unit's company: owner, 2026-12-19: "in the engagements, every unit of yours walks on its own, no coherence -
    ///   resulting in losses"; in memory (seeds 1-4 and the gate's, scatter model, 2026-12-19, `alone.py`) 34-67% of our
    ///   army's deaths came outnumbered where they died, 12-32% while our army outnumbered theirs, the chase
    ///   (`chase_unit` from the army's round) the last order of the most of those after the plain walk. Not backed, it
    ///   walks to its place with the body, which fights there in formation (`form_up`)
    fn runs_down(&self, u: i32, e: i32) -> bool {
        let (Some(o), Some(x)) = (self.world.own.get(&u), self.world.enemies.get(&e)) else { return false };
        let (Some(od), Some(xd)) = (self.def(o.def), self.def(x.def)) else { return false };
        if !(self.defs.dps(od, xd) > 0.0 && (o.pos.d2(&x.pos) <= self.defs.range_vs(od, xd) || od.speed > xd.speed)) {
            return false;
        }
        let ours: Vec<(i32, f32)> = self
            .army
            .members
            .iter()
            .filter_map(|m| self.world.own.get(m))
            .filter_map(|m| self.def(m.def).filter(|d| d.is_armed()).map(|d| (m, d)))
            .filter(|(m, d)| m.id == u || m.pos.d2(&x.pos) <= self.defs.range_vs(d, xd))
            .map(|(_, d)| (d.id, 1.0))
            .collect();
        let theirs: Vec<(i32, f32)> = self
            .world
            .enemies
            .values()
            .filter(|y| y.id == e || y.los || y.radar)
            .filter_map(|y| self.def(y.def).filter(|d| d.is_armed()).map(|d| (y, d)))
            .filter(|(y, d)| y.id == e || y.pos.d2(&x.pos) <= self.defs.range_vs(d, od))
            .map(|(_, d)| (d.id, 1.0))
            .collect();
        self.force_of(&ours, &theirs).strength() > self.force_of(&theirs, &ours).strength()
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
    /// what it makes for them until then - their income buys it back no sooner than its cost over that income, and
    /// never later than our horizon. What it makes: its metal and its energy (at the converter's rate), a converter's
    /// metal, an extractor's at its spot, and a builder's share of their spending, its build power over all their known
    /// build power (a Construction Turret, a constructor, a lab: what their income goes through). The owner, 2026-12-08:
    /// "the high value targets are enemy construction turrets, converters, advanced fusions, fusions, constructors";
    /// weighed at cost alone, a 300-metal Construction Turret that spends a sixth of their income stood level with a
    /// 300-metal wall of nothing.
    pub(crate) fn kill_worth(&self, g: &Game, d: &Def, at: Vec3, their_bp: f32) -> f32 {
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
        if d.build_speed > 0.0 && their_bp > 0.0 {
            rate += inc * (d.build_speed / their_bp).min(1.0);
        }
        value + rate.max(0.0) * (value / inc).min(self.h)
    }

    /// Their known build power: every unit of theirs seen that builds, their commander always (it is there, seen or not).
    pub(crate) fn their_bp(&self) -> f32 {
        let seen: f32 = self
            .world
            .enemies
            .values()
            .filter(|e| e.def != self.their_com)
            .filter_map(|e| self.def(e.def))
            .map(|d| d.build_speed)
            .sum();
        seen + self.def(self.their_com).map_or(0.0, |c| c.build_speed)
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
                self.army.whole.set(!alive.iter().any(|u| self.army.post_rid.contains_key(u)));
                self.army.out.set(false);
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
        self.army_rest(g);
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
            .filter(|&&u| g.unit_order_count(u) == 0 && !g.order_on_way(u) && self.army.members.contains(&u))
            .filter(|&&u| self.army.asked.get(&u).copied() != Some(g.last_sent_at(u).unwrap_or(0)))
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
        let asking = self.army_asking(g);
        let own = &self.world.own;
        self.army.members.retain(|u| own.contains_key(u));
        self.army.asked.retain(|u, _| own.contains_key(u));
        for &(u, _) in &asking {
            self.army.asked.insert(u, g.last_sent_at(u).unwrap_or(0));
        }
        let of = |c: &str| asking.iter().any(|a| a.1 == c);
        // in the round's order: the hunt takes its members first, then the party, then the scout
        if of("hunt") || self.army.raid_new {
            self.hunt(g);
        }
        if self.army.lent_new {
            self.lent_step(g);
        }
        if of("raid") {
            self.raid_party(g);
        }
        if of("escort") || !self.army.escort_new.is_empty() {
            self.escort(g);
        }
        if of("scout") {
            self.scout(g);
        }
        if of("bomb") {
            self.bomb_run(g);
        }
        self.army_rest(g);
    }

    /// The tick's start: the members, the wedged, the spacing, the hunt and the scout; the members free to decide
    fn army_start(&mut self, g: &mut Game, tp: &mut std::time::Instant) -> Vec<i32> {
        self.line_up(g);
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
        let (spacing, mut spacing_of, n_of) = self.group_spacing();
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
            let Some(&v) = spacing_of.get(k) else { continue };
            let full = self.spacing_kept.get(k).is_none_or(|kept| *n >= kept.1.min(known.get(k).copied().unwrap_or(0)));
            if full {
                self.spacing_kept.insert(*k, (v, *n));
            }
        }
        for (k, kept) in &self.spacing_kept {
            spacing_of.insert(*k, kept.0);
        }
        if spacing != self.defs.spacing || spacing_of != self.defs.spacing_of {
            self.defs.spacing_of = spacing_of;
            self.spacing_gen = self.spacing_gen.wrapping_add(1);
            // splash reads it: every dps changes, and the forces taken this frame with it (`force_ctx`, `our_force_met`).
            // Kept, the force values after it differed from the same values taken fresh (rs264 decide f=10950: a post's
            // `held=39` cached against 32 fresh)
            self.defs.spacing = spacing;
            *self.force_cache.borrow_mut() = None;
            self.met_cache.set(None);
        }
        self.hunt(g);
        self.time_part("army.hunt", tp);
        if self.army.lent_new {
            self.lent_step(g);
        }
        self.raid_party(g);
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
            // how far the members stand from the middle: the body walks anywhere within it (`army_route`)
            let spread = pos.iter().map(|p| p.d2(&c)).fold(0.0, f32::max);
            // their commander hunted: what the body sees rules it out as a scout's look does, and the body goes to where it
            // can still be once their base's spot is ruled out (m1v1n 34:00-40:00: `attack kept (6626,3118) here=0`, 600
            // units on their dead base's spot while their commander stood 3,100 away)
            // The body hunts once their commander is out of its sight, whatever of their buildings is still known: their
            // buildings say where their base was, not where the commander walks. Hunted only with none of their buildings
            // known (`com_hunting`, the scouts' rule), 500 of ours stood at their base's middle (1522,5438) from 16:40 to
            // 38:00, `attack kept here=0`, while his commander stood 630 away at (894,5495) beside 17 extractors and 3
            // Sentries we knew (lid_6, liduric1 replayed in memory: 1,688 units and 857 metal a second against his 20 and
            // 25, kills stuck at 142)
            let com_unseen = self.setup.modoption("deathmode").is_none_or(|m| m == "com")
                && self.def(self.their_com).is_some()
                && !self.world.enemies.values().any(|e| e.def == self.their_com && (e.los || e.radar));
            let hunt_at: Option<Vec3> = if com_unseen {
                let f = g.frame;
                let mut los = f32::MAX;
                for &u in &body {
                    let Some((p, l)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o.pos, d.los))) else {
                        continue;
                    };
                    los = los.min(l);
                    if l > 0.0 && !self.army.looked.iter().any(|(q, r, lf)| *lf == f && q.d2(&p) + l <= *r) {
                        Self::look_at(&mut self.army.looked, p, l, f);
                    }
                }
                // where it can be is spread from its last sighting, their home when never seen (`com_hunt`): home is one
                // of those cells, not a gate before them. Gated on a look holding home for its sight's walk alone (~10 s),
                // the body went back to their dead base (1522,5438) every third tick from 18:00 to 25:00 while the hunt led
                // it toward his commander at (8,9) (sim hv25_1)
                if los < f32::MAX {
                    self.com_hunt(f, c, los).map(|p| Vec3::new(p.x, g.elevation(p.x, p.z), p.z))
                } else {
                    None
                }
            } else {
                None
            };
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
            // the ground the body stands on where it fights: its members each hold `spacing` (the square of the gap kept
            // between them, `group_spacing`), so a disc of that many times the area. A guard is what reaches any of it, not
            // only the point aimed at (`guard_kinds`)
            let body_r = (us.len() as f32 * self.defs.spacing / std::f32::consts::PI).sqrt();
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
            // the move type of the kind that sets the body's pace: the route the army walks is its route
            let walker = body
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .filter_map(|o| self.def(o.def))
                .filter(|d| d.path_type >= 0)
                .min_by(|a, b| a.speed.total_cmp(&b.speed))
                .map(|d| d.path_type);
            let walker_half = body
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .filter_map(|o| self.def(o.def))
                .filter(|d| Some(d.path_type) == walker)
                .map(super::econ::footprint_half)
                .fold(0.0, f32::max);
            // the main body: the members not out on a chase
            // - at the health they have, as theirs are (`Group::lacks`): a hurt one fires whole and dies sooner (v1a183's
            // Decurion #7888 fought its last five minutes at 14-24%)
            let mut ours = self.force_of(&us, &self.enemy_mix());
            ours.hp -= body
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .filter_map(|o| self.def(o.def).map(|d| crate::world::lacks(o.hp, d.health)))
                .sum::<f32>();
            // how long each kind of their army stays in our fire once the fight turns against it: a kind faster than the
            // body leaves our reach (its members' mean) at the gap of the two speeds, one no faster can't leave and dies
            // where it fights. Each as (its share of their army's hp, those seconds). Counted as standing to the last,
            // every won fight killed the whole guard: `killed=24493`, their whole army, at coralab#2716 (f=42367) and
            // `killed=6024` for one unit at a Guard; seed 3's attacks booked 52,567 destroyed for 18,720 done, while the
            // loss forecast held (28,282 for 28,791), and 59 of 61 of their fighters hurt past half lived 30 s on (sim
            // tw_3, `micro.py`). Giving them the choice to leave the fight whole instead read our loss as the towers'
            // alone (gv_0 2,734 forecast for 13,073 lost) and lost both games tw won (sim gv_0-3)
            let body_reach = body_defs.iter().map(|d| d.range_ground).sum::<f32>() / body_defs.len().max(1) as f32;
            let flee: Vec<(f32, f32)> = {
                let ks: Vec<(f32, f32)> = self
                    .enemy_ctx()
                    .scaled
                    .iter()
                    .filter_map(|&(u, w)| self.def(u).map(|d| (d, w)))
                    .filter(|(d, _)| d.mobile && !d.commander && d.is_armed())
                    .map(|(d, w)| {
                        // along: no walk between two places - the time a faster unit of theirs takes to open our body's
                        // reach behind it, at the two speeds' difference, wherever on the ground the fight stands
                        let t = if d.speed > speed { body_reach / (d.speed - speed) } else { f32::INFINITY };
                        (w * d.health, t)
                    })
                    .collect();
                let hp: f32 = ks.iter().map(|k| k.0).sum();
                ks.into_iter().map(|(h, t)| (h / hp.max(f32::EPSILON), t)).collect()
            };
            // what stays home while the body is out: the members posted on raiders or out on a chase, our armed buildings,
            // and the commander while it stands nearer our base than theirs. Their raiders meet it before they reach the
            // rest of the base (rs227 f=11010: `home_lost=453` against `killed=200` with ours=1191 of which 432 went - the 759
            // left at home and the commander were not counted, and the army defended from 6:07 to the end)
            let home_force = {
                let mut at_home: Vec<(i32, f32)> = self
                    .army
                    .members
                    .iter()
                    .filter(|u| !body.contains(u))
                    .filter_map(|u| self.world.own.get(u))
                    .map(|o| (o.def, 1.0))
                    .collect();
                at_home.extend(
                    self.world
                        .own
                        .values()
                        .filter(|o| o.done)
                        .filter(|o| {
                            self.def(o.def).is_some_and(|d| {
                                (!d.mobile && d.is_armed())
                                    || (o.def == self.our_com
                                        && !self.army.members.contains(&o.id)
                                        && o.pos.d2(&self.home) < o.pos.d2(&self.enemy_home))
                            })
                        })
                        .map(|o| (o.def, 1.0)),
                );
                self.force_of(&at_home, &self.enemy_mix())
            };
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
            // the farthest any of the body sees: what one sees, all of them can fire at
            let our_sight = us.iter().filter_map(|&(i, _)| self.def(i)).map(|d| d.los).fold(0.0f32, f32::max);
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
            // (the kinds as well as their force: the wave that starts the fight is weighed against the kinds that stand
            // there, `form_up`)
            let guard_ink = |p: Vec3,
                            t_arrive: f32,
                            react: f32,
                            from: Option<Vec3>,
                            army: bool,
                            mine: &dyn Fn(Vec3) -> bool,
                            unseen_here: bool,
                            body: f32|
             -> (Force, Vec<(i32, f32)>) {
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
                (fg, kinds)
            };
            let guard_in = |p: Vec3,
                            t_arrive: f32,
                            react: f32,
                            from: Option<Vec3>,
                            army: bool,
                            mine: &dyn Fn(Vec3) -> bool,
                            unseen_here: bool,
                            body: f32|
             -> Force { guard_ink(p, t_arrive, react, from, army, mine, unseen_here, body).0 };
            let guard_kind = |p: Vec3, t_arrive: f32, from: Option<Vec3>, army: bool| {
                guard_in(p, t_arrive, 0.0, from, army, &|_| true, true, 0.0)
            };
            let guard_from =
                |p: Vec3, t_arrive: f32, from: Option<Vec3>| guard_kind(p, t_arrive, from, false);
            let guard = |p: Vec3, t_arrive: f32| guard_from(p, t_arrive, None);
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
            if !carried && self.army.whole.get() {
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
            // the whole enemy army, the unseen part included, can reach our base while ours is away: an army that would
            // lose to it in the field leaves the base to it. Away only while it beats them; else it holds at home, where
            // the commander fights with it (rs036: three Pawns raided their side, 420 against 454, while their raiders took
            // 2435 metal of our base)
            // ...not as a gate on their whole army, though: a player goes when the trade pays - what the attack takes, less
            // what the fight costs, less what their army can destroy of our base while ours is out (their raiders cross in
            // `meet` seconds; what stands at home is lost at their dps for the rest of our trip there and back, at most all of
            // it). Gated on the whole estimated army, ours never left: rs100 attack=0 all game, ours 3591 against a real
            // 2890 at 10:00 and BARb's buildings 6055 (19080 by 17:00, its income 75 to our 35), the estimate `budget=7115`
            self.time_part("army.carried", &mut tp);
            // the body's decision stands `REDECIDE_FRAMES` once made (owner, 2026-12-11, the `redecide` gate), and it stands on
            // the attack weighed when it was made: inside that time no other target or mode is carried out, so weighing every
            // target again decides nothing. Weighed afresh at every army round, the attack was 3,800 calls of the 69,335 in
            // minute 14 of the gate tape v1a42 replayed (`att.path`, `att.cover`, `att.eval`, `att.guard`, `army.route`, 760
            // each, 59 rounds a minute, most of them inside a held decision). The raiders, posts and hunts are still weighed
            // fresh each round: they are not held by it
            let held_att: Option<Att> = (self.army.target.is_some() && f - self.army.order_frame < REDECIDE_FRAMES)
                .then(|| self.army.decided_att.clone())
                .flatten();
            let skip = same || held_att.is_some();
            let fe_all = self.enemy_force();
            // our allies' armies, which hold their part of that army while ours is out (`unheld`)
            let allied = self.force_of(&self.ally_mix(), &self.enemy_mix());
            // their fighters already standing on ground we hold (`held_ground`), in sight or on radar: a raid made, not
            // one our leaving invites, so it razes while the body is away whatever they would choose (`in_raid` below)
            let in_raid = {
                let held = self.held_ground(false);
                let set: Vec<(i32, f32)> = self
                    .world
                    .enemies
                    .values()
                    .filter(|e| (e.los || e.radar) && held(e.pos))
                    .filter(|e| self.def(e.def).is_some_and(|d| d.mobile && d.is_armed() && !d.flies && !d.builder))
                    .map(|e| (e.def, 1.0))
                    .collect();
                self.force_of(&set, &self.our_mix())
            };
            let meet = self.meet_secs();
            // the seconds a raid from their base to ours walks before our buildings' radar or sight shows it (theirs is
            // `sight` below): the body turns home from there, not once the raid has landed. Only buildings count, the body's
            // own eyes leave with it. The road is the straight line between the bases, as `meet_secs` takes it
            let raid_seen = {
                let eyes: Vec<(Vec3, f32)> = self
                    .world
                    .own
                    .values()
                    .filter(|o| o.done)
                    .filter_map(|o| self.def(o.def).filter(|d| !d.mobile).map(|d| (o.pos, d.radar.max(d.los))))
                    .filter(|e| e.1 > 0.0)
                    .collect();
                let road = [self.enemy_home, self.home];
                meet * (unseen_len(&road, &eyes) / road[0].d2(&road[1]).max(f32::EPSILON)).min(1.0)
            };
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
            let turned = self.turned_share();
            let mut best: Option<(f32, Vec3, &'static str)> = None;
            // the attack held from the last look (`Army::held_eid`), weighed again this look: its value and where it is now.
            // Every attack was let go on any news of theirs, and in a fight there is news on every look: 55 of fl_0's attack
            // holds ended `let_go=news`, the target turned in 96 of 136 looks 1,000-3,600 away, the body never arrived
            // whole (`turned after 10-50s of a 50-330s walk` for 12 of 14 attacks), and one Goliath walked through the
            // strung-out column from 16:55 to 22:35 killing ~80 of ours, 0-15 of our 60-100 within 700 of it at any time
            // (sim fl_0, BARb_det seed 0)
            let held_id = self.army.held_eid.get()[usize::from(self.army.whole.get())];
            let mut held_v: Option<(f32, Vec3)> = None;
            let mut best_eid: Option<i32> = None;
            // the chosen attack's inputs, for the log
            let mut why = String::new();
            // the runner-up intercept's value: a target that flips at a near tie shows here
            let mut second = 0.0f32;
            // the best attack whether taken or not, and how many enemy buildings we know: an army that never attacks shows
            // why here (rs055: 183 intercepts and no attack, ratio 1.56 at 11:00, ours=12956 against enemy=7394)
            let mut att: (f32, usize) = (f32::MIN, 0);
            // the best attack's terms whether it pays or not: `att=-5.7` alone did not say which term held a 7x army at home
            // (rs216 16:00-20:00: ours=6582-9662 against enemy=1202-1338, 240 `defend` ticks, `att=-5.1..-7.6`)
            let mut att_why = String::new();
            // the least guarded target, its guard (seen, unseen share, towers on the way) against our strength: `att=-` alone
            // did not say why no attack paid (rs200 14:00-20:00: 37 ticks `att=- n_att=8` with ours=5228 enemy=670)
            // with what it is made of (their guard there, the towers on the way, what their labs add over the fight, the fight's
            // and the walk's seconds): vs99 9:30-11:30 held 1.6x their known army home on `gs_min=6583` alone
            let mut att_gs: (f32, Vec3, [f32; 5]) = (f32::INFINITY, Vec3::default(), [0.0; 5]);
            // their commander is a target too: where its death ends the game (deathmode com, the default) it takes everything
            // they own with it, as a player ahead goes for it rather than the next extractor (rs142: army 1773 against 525 and
            // income 18.3 against 9.1 at 18:00, `attack kept (496,1888)` and `(1240,1816)` - extractors - all game, and the
            // game ran out at 20:00 unwon). Unseen, it stands at their start, where a player knows it is.
            let ends = self.setup.modoption("deathmode").is_none_or(|m| m == "com");
            // (a commander remembered where we look now and not seen there is dropped from memory, Brain::on_frame: it then
            // stands where a player knows it to be, at their start)
            // A remembered commander is where it was seen only while it could not have walked out of the body's sight
            // since (`Enemy::uncertainty`): past that, the spot is empty to a player, who looks for it where it lives.
            // Held at its last spot, sim jr3's army marched three times, at 8:08, 11:58 and 13:08, to (5212,1397), where
            // their commander had been seen at 5:08 building, while it stood at (6496,608) and beyond, behind its towers
            let body_los = body
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .filter_map(|o| self.def(o.def))
                .map(|d| d.los)
                .fold(f32::MAX, f32::min);
            let com_one = self
                .world
                .enemies
                .values()
                .find(|e| e.def == self.their_com && e.uncertainty(&self.defs, g.frame, 0.0) <= body_los);
            let com_seen = com_one.map(|e| e.pos);
            // what falls with it: its side only where it is that side's last Commander, the game only where no other side
            // stands either (`their_com_takes`)
            let com_side = com_one.map_or(-1, |e| e.team);
            let (com_side_falls, com_game) = self.their_com_takes(g, com_side);
            let com_share = if com_side_falls { self.side_share(g, com_side) } else { 0.0 };
            let mut cands: Vec<(Vec3, i32, bool, i32)> = self
                .world
                .enemies
                .values()
                .filter(|_| !skip)
                // an armed unit of theirs is a target once it has killed ours where it stands (`World::took`), on sight
                // or radar, and is weighed at what it took (`took_worth`); the rest of their army is met by the
                // intercept, at what it goes for. Three Tremors shelled our army from (4300,2800) 27:00-33:00 while it
                // went for a Light Laser Tower at (3984,4224), and none of them died (sim shot43)
                .filter(|e| {
                    self.def(e.def).is_some_and(|d| {
                        !(d.is_armed() && d.mobile)
                            || (!d.flies && (e.los || e.radar) && self.world.took.contains_key(&e.id))
                    })
                })
                .map(|e| (e.pos, e.def, false, e.id))
                .collect();
            // a place is attacked, not each unit in it: a building within our reach of one worth more is fought in the
            // same fight - the same walk, the same guard, the same towers over it and the same buildings taken under their
            // cover - so the place is weighed once, at the building there worth most. Weighed building by building, the
            // army's pass walked 442 targets a tick, the same few places over (v1a04 replayed 37:00-41:00: `att.path`
            // 24,840 calls a game minute)
            // (each at what its death takes from them, `kill_worth`: a Construction Turret or a Fusion stands for the
            // place, not the wall beside it)
            // (worked out once a pass, each of their units: read again per target, every building was weighed once a target)
            let their_bp = self.their_bp();
            let worth: crate::det::HashMap<i32, f32> = self
                .world
                .enemies
                .values()
                .filter(|_| !skip)
                // a jammer's at what it was measured to cost us while it stood (`hid_worth`): v1a52's Castro hid the
                // shooters of 14,310 metal of ours and was weighed as a target once, at `taken=0`
                // an armed unit at what it took of ours alone: its own metal is in the guard the fight kills (`killed`)
                .filter_map(|e| {
                    self.def(e.def).map(|d| {
                        let own = if d.is_armed() && d.mobile { 0.0 } else { self.kill_worth(g, d, e.pos, their_bp) };
                        (e.id, own + self.hid_worth(e, d, g.frame) + self.took_worth(e, d, g.frame))
                    })
                })
                .collect();
            cands.sort_by(|a, b| {
                let v = |x: &(Vec3, i32, bool, i32)| worth.get(&x.3).copied().unwrap_or(0.0);
                v(b).total_cmp(&v(a)).then(a.3.cmp(&b.3))
            });
            // (a unit runs from the army and a building does not, `flees` below: their constructors are a place of their
            // own, the one there worth most standing for them all - at 41:00, 86 of the 112 targets were constructors,
            // most of them Muskrats and Construction Hovercraft remembered where last seen)
            let mut places: [Vec<Vec3>; 2] = [Vec::new(), Vec::new()];
            cands.retain(|x| {
                let k = self.def(x.1).is_some_and(|d| d.mobile) as usize;
                if places[k].iter().any(|p| p.d2(&x.0) <= our_range) {
                    return false;
                }
                places[k].push(x.0);
                true
            });
            if ends && self.def(self.their_com).is_some() {
                cands.push((
                    com_seen.or(hunt_at).unwrap_or(self.enemy_home),
                    self.their_com,
                    com_seen.is_none(),
                    -1,
                ));
            }
            let all_theirs: f32 = self
                .world
                .enemies
                .values()
                .filter(|_| !skip)
                .filter(|e| e.def != self.their_com)
                .filter_map(|e| self.def(e.def).filter(|d| !d.mobile))
                .map(|d| d.value(self.defs.e_per_m))
                .sum::<f32>()
                + their_army_m;
            // their armed buildings, each with its dps against our body: the same for every target, worked out once
            // instead of again for each target and each case (rs266 31:00: `army.attack=82170/1190` ms a game minute, every
            // enemy unit walked five times per target)
            let mut tower_dps: crate::det::HashMap<i32, f32> = Default::default();
            // (all three read by the attack loop alone, which a pass on the same body takes from the memo)
            // - and whether we see it now (in sight or on radar): a tower known only by its fire (`[ANV-HEARD]`) can't be
            // shot back until our body's own sight reaches it (the approach, below)
            let armed_static: Vec<(i32, Vec3, f32, f32, bool)> = self
                .world
                .enemies
                .values()
                .filter(|_| !skip)
                .filter_map(|s| {
                    self.def(s.def)
                        .filter(|sd| !sd.mobile && sd.is_armed())
                        .map(|sd| (s.def, s.pos, sd.range_ground, s.los || s.radar))
                })
                .map(|(k, p, r, seen)| {
                    let dps = *tower_dps
                        .entry(k)
                        .or_insert_with(|| force_us(&[(k, 1.0)]).dps);
                    (k, p, r, dps, seen)
                })
                .collect();
            // and their armed groups that walk (no aircraft), each with its reach and its dps against our body, worked out
            // once a pass as the towers are: one that outreaches us at a target fires unanswered while we close on it too
            // (the approach, below)
            let armed_mobile: Vec<(Vec3, f32, f32, f32, f32)> = groups
                .iter()
                .filter(|_| !skip)
                .filter_map(|e| self.def(e.def).filter(|d| d.mobile && !d.flies && d.is_armed()).map(|d| (e, d)))
                .filter(|(_, d)| d.range_ground > our_range)
                .map(|(e, d)| {
                    let dps = *tower_dps.entry(d.id).or_insert_with(|| force_us(&[(d.id, 1.0)]).dps);
                    (e.pos, e.u, e.n, d.range_ground, dps)
                })
                .collect();
            // the same towers for the walk round them (`start::clear_way`): place, reach of the walker's edge and dps, and
            // a key that names the set, so the fields made for it are read again until a tower is seen or dies
            let fire_towers: Vec<(Vec3, f32, f32)> =
                armed_static.iter().map(|t| (t.1, t.2 + walker_half, t.3)).collect();
            let fire_key = {
                use std::hash::{Hash, Hasher};
                let mut hs = std::collections::hash_map::DefaultHasher::new();
                let mut ks: Vec<(i32, i32, i32, bool)> = armed_static.iter().map(|t| (t.0, t.1.x as i32, t.1.z as i32, t.4)).collect();
                ks.sort_unstable();
                ks.hash(&mut hs);
                hs.finish()
            };
            let mut best_via: Option<(Vec3, Vec<Vec3>)> = None;
            // every target weighed this pass, for the line written when the body's target changes (`[ANV-ATT]`)
            let mut att_all: Vec<(f32, String)> = Vec::new();
            // their buildings we have not seen, as towers: the armed share of the static metal seen at the strength a metal
            // of the towers seen (none seen: no tower of theirs to measure, and none counted)
            let base_unseen: Force = {
                let (mut all_m, mut armed_m) = (0.0f32, 0.0f32);
                let mut kinds: Vec<(i32, f32)> = Vec::new();
                for e in self.world.enemies.values() {
                    let Some(sd) = self.def(e.def).filter(|sd| !sd.mobile) else { continue };
                    all_m += sd.cost_m;
                    if sd.is_armed() {
                        armed_m += sd.cost_m;
                        kinds.push((e.def, 1.0));
                    }
                }
                if skip || armed_m <= 0.0 {
                    Force::default()
                } else {
                    let seen_t = force_us(&kinds);
                    // ...of what is left once the buildings their income shows (extractors, the energy their spending
                    // burns at the energy-to-metal of what we have seen them build, their lab) are taken off: a player
                    // knows an income stands on an economy. Spread at the armed share seen, the towers at the front we
                    // happen to see, it read 17,963-18,091 strength unseen at their base at 9:29 against 1,190 metal of
                    // defence in truth (v1a12 f=17017), and their commander could never be attacked
                    let (sm, se) = self.world.enemies.values().filter_map(|e| self.def(e.def))
                        .fold((0.0f32, 0.0f32), |(m, e), d| (m + d.cost_m, e + d.cost_e));
                    let e_cost = self.their_e_cost();
                    let e_seen: f32 = self.world.enemies.values().filter_map(|e| self.def(e.def))
                        .filter(|d| !d.mobile && !d.factory && d.make_e - d.upkeep_e > 0.0)
                        .map(|d| d.make_e - d.upkeep_e).sum();
                    let e_need = self.their_m_inc * se / sm.max(f32::EPSILON);
                    let energy = if e_cost.is_finite() { (e_need - e_seen).max(0.0) * e_cost } else { 0.0 };
                    let towers = (self.enemy_ctx().static_unseen_m - self.their_eco_unseen_m() - energy).max(0.0);
                    let k = towers * (armed_m / all_m) / armed_m;
                    Force {
                        dps: seen_t.dps * k,
                        hp: seen_t.hp * k,
                    }
                }
            };
            // what of theirs can see a walk of ours coming: every unit and building we know, by its sight or its radar, the
            // farther. Their army starts for the fight when one of these has us, not when we set out
            let sight: Vec<(Vec3, f32)> = self
                .world
                .enemies
                .values()
                .filter(|_| !skip)
                .filter_map(|e| self.def(e.def).map(|d| (e.pos, d.los.max(d.radar))))
                .collect();
            // their armed buildings as the guard weighs them (by group, each group's share of its spread in reach): what
            // stands over a target whatever the walk or the time, the least any guard there holds
            let tower_groups: Vec<(i32, Vec3, f32, f32, f32)> = groups
                .iter()
                .filter(|_| !skip)
                .filter_map(|e| self.def(e.def).filter(|d| !d.mobile).map(|d| (e.def, e.pos, e.u, e.n, d.range_ground)))
                .collect();
            let ours_s = ours.strength();
            for &(at, def, unseen_com, eid) in if skip { &[][..] } else { &cands[..] } {
                let Some(d) = self.def(def) else { continue };
                let is_com = def == self.their_com;
                att.1 += 1;
                self.army_looks.set(self.army_looks.get() + 1);
                // a commander is killed where it is found: one out of sight is somewhere in the disc it may have crossed since
                // seen, or, never seen, somewhere among their buildings, and the army walks that ground before it fights
                // (rs210 10:26-11:37: the army went to (442,599), the middle of their base, while their commander built at
                // (100-210,1050-1420); 2908 metal of army killed 120)
                // A commander seen long ago is no farther than that ground either: its disc grows with the time since,
                // past the map and past every building it could be at, and the whole radius read as a walk held a 7x army
                // home (rs216 18:00: `com=1 search=11850 t=292 home_lost=6025 keep=0.91` against `taken=5282`, ours=8386
                // enemy=1313, 240 `defend` ticks 16:00-20:00 and a points win instead of the kill)
                let among = || {
                    self.world
                        .enemies
                        .values()
                        // (a building of theirs by its def: `e.building` is a frame still going up, of any kind)
                        .filter(|e| self.def(e.def).is_some_and(|d| !d.mobile))
                        .map(|e| e.pos.d2(&at))
                        .fold(0.0, f32::max)
                };
                let search = if !is_com {
                    0.0
                } else if unseen_com {
                    among()
                } else {
                    self.world
                        .enemies
                        .values()
                        .find(|e| e.def == def)
                        .map_or(0.0, |e| e.uncertainty(&self.defs, f, unknown))
                        .min(among())
                };
                // a unit of theirs runs once the body comes for it, straight away from it at its own speed: the body closes
                // only at what it has over that, and never on one as fast. Walked at as if it stood, 94 of ours chased a
                // vehicle along the north edge, its place moving 46 a second west, and turned to another target when it
                // got away (vs107 f=43027-43237: `attack (2782,452)` to `(2505,460)`, then `(3952,1008)`, 13 lost)
                // (their commander too: BARb's walks off from the army as any unit does, under its towers. Read as standing,
                // every attack of the gate game's 16:40-27:00 went at it, `taken` 43k-85k for the game, `killed=0` each
                // time; it was never caught, and we lost 52k walking under a Punisher at (5792,528) that killed 131
                // (sim gate 2026-12-11, its place (6200,860), (6048,2449), (6205,1663) as the army came))
                let flees = self.def(def).filter(|d| d.mobile).map_or(0.0, |d| d.speed);
                // ...and it runs from what it sees: until the body is within its sight it stands or works on, and the body
                // closes at its full speed; one caught inside our range before it sees us is not chased at all. Taken as
                // running from the moment we set out, a constructor 2000 away read as 2-3 times as far as the tower line
                // in front of it, and any as fast as our slowest member as out of reach for good (v1a33: Construction
                // Bots and a Construction Vehicle heard at (4304,1763), (4235,2818), (4346,1892), f=20985-34275, the body
                // at x=3000-3800; 2 of 156 attacks went at a builder, 37 at Guards and Twin Guards, 35 at their commander;
                // owner, 2026-12-09: "there are 2 completely exposed builders you run to towers and the base front instead")
                let sees = if flees > 0.0 { self.def(def).map_or(0.0, |d| d.los) } else { 0.0 };
                if flees >= speed && at.d2(&c).min(sees) > our_range {
                    continue;
                }
                let walk_t = |l: f32| {
                    let chase = l.min(sees);
                    let run = if chase > our_range { (speed - flees).max(f32::EPSILON) } else { speed };
                    // along: `l` is the walk's length over the ground (`line` below)
                    (l - chase + search) / speed.max(f32::EPSILON) + chase / run
                };
                // the towers on the way are fought too: every armed building whose reach crosses the route from our army to
                // the target (rs076: `attack (5784,1608) n=11 ... approach=0` through a belt of LLTs and HLLTs at x=4900-5800;
                // 14 Pawns lost for no kill, 10:55-11:09). The route is the one the army walks, the engine's path for its
                // slowest kind: the straight line missed what the ground bends the walk past (rs252 9:16: `attack (72,1232)
                // ... way=0/0` along z=1250, the walk went by z=860-940 under Guards #62 (1232,752), seen at 4:46, and #73;
                // 5 Pawns and a Centurion lost). A path of length l keeps every point p with |c-p| + |p-at| <= l, so only
                // towers whose reach touches that ellipse can be on it, and the path is asked for only when one does.
                // the towers over the target alone are in every guard of it (the guard at our arrival holds them and more),
                // so a fight they win is lost by any walk, and its path is not asked. Each target was walked first, 26,046
                // targets a game minute, 434 a look (g8v8a replayed, t0 at 23:00, `att.path`)
                let over: Vec<(i32, f32)> = tower_groups
                    .iter()
                    .map(|&(k, p, u, n, r)| (k, n * disc_within(p.d2(&at), u, r)))
                    .filter(|x| x.1 > 0.0)
                    .collect();
                if !over.is_empty() {
                    let bare = force_us(&over).strength();
                    if us.len() as f32 * (1.0 - (bare / ours_s.max(f32::EPSILON)).powi(2)).max(0.0).sqrt() < 1.0 {
                        continue;
                    }
                }
                let towers: Vec<(i32, Vec3, f32)> = armed_static
                    .iter()
                    .filter(|t| t.1.d2(&at) > t.2)
                    .map(|t| (t.0, t.1, t.2))
                    .collect();
                let _tp = super::econ::TimeOnDrop::new(self, "att.path");
                // a path is no shorter than the straight line: a tower inside the line's ellipse is near whatever the path,
                // one past it needs the path to say. With none past it the engine is not asked (rs266 decide 31:00: 25484
                // of 44061 path queries a game minute were this one, ~212 an army tick, most for targets with no tower about)
                // the walk over the ground the body's kinds stand on (`walk_group`), never shorter than the line; the
                // towers' ellipse below is still drawn on the line (a path is no shorter than it)
                let straight = c.d2(&at);
                let line = (self.walk_group(body_defs.iter().copied(), c, at, 0.0, speed) * speed).max(straight);
                let reach = |t: &(i32, Vec3, f32)| t.1.d2(&c) + t.1.d2(&at) - 2.0 * t.2;
                // the walk's length is the kept route's (`army_route`: the engine's path to this target, asked again only
                // when the army stands off it). Asked as a walk from the army's middle, every tick asked anew - the middle
                // moves as the army walks (rs275: `att.path` 165-347k questions a game minute, 47 in the 1,681 ms frame
                // at 31:00)
                let route = if towers.iter().any(|t| reach(t) > line) {
                    walker.map_or(Vec::new(), |pt| {
                        let _t = super::econ::TimeOnDrop::new(self, "army.route");
                        // no walker stands inside the target: the walk ends where its edge meets the target's
                        // (`army_route`)
                        let goal = super::econ::footprint_half(d) + walker_half;
                        self.army_route(g, pt, walker_half, spread, c, at, goal)
                    })
                } else {
                    Vec::new()
                };
                let l = if route.len() >= 2 {
                    route.windows(2).map(|w| w[0].d2(&w[1])).sum::<f32>().max(line)
                } else {
                    line
                };
                let near: Vec<&(i32, Vec3, f32)> =
                    towers.iter().filter(|t| reach(t) <= l).collect();
                // (the walk's time is the route's, where one was asked)
                let t = walk_t(l);
                let route = if route.len() >= 2 { route } else { vec![c, at] };
                let on_way: Vec<(i32, f32)> = near
                    .iter()
                    .filter(|t| route.windows(2).any(|w| seg_dist(t.1, w[0], w[1]) <= t.2))
                    .map(|t| (t.0, 1.0))
                    .collect();
                // the hole in their defence: with towers on the shortest walk, the walk that takes the least of their fire
                // is weighed beside it - longer, so later and with their army gathered longer, but with fewer or no towers
                // to fight on the way. The better of the two is the attack; a player walks round a tower line to what
                // stands open behind it. Only the shortest walk was weighed, its towers a cost: the choice was to pay them
                // or stay home (v1a33: 156 attacks, every one `way=0/0` or straight in; 37 at Guards and Twin Guards
                // themselves; owner, 2026-12-09: "you build 60 blitz and never look for holes in the enemy defense but
                // strike them head on like an idiot")
                drop(_tp);
                // the round walk is weighed only where it can win: later than the short one, it is worth no more than the
                // short walk with nothing lost on it. Weighed for every target with a tower on its way, the pass's work
                // doubled (v1a04 replayed, 40:00: `att.eval` 16,966 calls a game minute)
                let worst_loss = std::cell::Cell::new(0.0f32);
                let mut short: Option<(f32, f32)> = None;
                let bare_lost = std::cell::Cell::new(false);
                let short_walk = (t, on_way.clone(), vec![c, at], false);
                for k in 0..2 {
                // ...and its way round the towers is searched only then: searched for every target with a tower on its
                // short walk before that walk was weighed, `army.clear` ran 29,681 times a minute, 1.8 s of it (g8v8a, the
                // 8v8, t6 at 19:00), for round walks that could not win
                let (t, on_way, walk, clear) = if k == 0 {
                    short_walk.clone()
                } else {
                    if bare_lost.get() {
                        break;
                    }
                    if let Some((sv, st)) = short {
                        let gain = sv * st + worst_loss.get();
                        if gain <= 0.0 || best.as_ref().map_or(false, |b| gain / st.max(1.0 / FPS) <= b.0) {
                            break;
                        }
                    }
                    let mut walks: Vec<(f32, Vec<(i32, f32)>, Vec<Vec3>, bool)> = Vec::new();
                if let (false, Some(pt)) = (on_way.is_empty(), walker) {
                    let _t = super::econ::TimeOnDrop::new(self, "army.clear");
                    let goal = super::econ::footprint_half(d) + walker_half;
                    let mut made = false;
                    let r = super::start::clear_way(self, g, pt, c, at, goal, &fire_towers, fire_key, &mut made)
                        .unwrap_or_default();
                    if made {
                        self.army_looks.set(
                            self.army_looks.get() + (crate::brain::LOOK_MS[crate::brain::FIELD] / crate::brain::ARMY_MS).ceil() as i64,
                        );
                    }
                    if r.len() >= 2 {
                        let l2 = r.windows(2).map(|w| w[0].d2(&w[1])).sum::<f32>().max(line);
                        let on2: Vec<(i32, f32)> = towers
                            .iter()
                            .filter(|t| r.windows(2).any(|w| seg_dist(t.1, w[0], w[1]) <= t.2))
                            .map(|t| (t.0, 1.0))
                            .collect();
                        if on2.len() < on_way.len() {
                            walks.push((walk_t(l2), on2, r, true));
                        }
                    }
                }
                    match walks.pop() {
                        Some(w) => w,
                        None => break,
                    }
                };
                    if let (true, Some((sv, st))) = (clear, short) {
                        // the short walk's gains with nothing lost, over the short time when they are a gain and over
                        // the round one when they are a cost (a cost spread over a longer walk is less a second)
                        let gain = sv * st + worst_loss.get();
                        let top = gain / if gain > 0.0 { st } else { t }.max(1.0 / FPS);
                        // a round walk only saves what the towers on the short one take: a target worth nothing with
                        // nothing lost is worth nothing by any walk
                        if gain <= 0.0 || best.as_ref().map_or(false, |b| top <= b.0) {
                            continue;
                        }
                    }
                    // the short walk's fight is lost even with no tower on the way: no walk wins it
                    if clear && bare_lost.get() {
                        continue;
                    }
                    let _tg = super::econ::TimeOnDrop::new(self, "att.guard");
                    let way = force_us(&on_way);
                    // the guard is what can be at the target while we fight there, moving from the moment they can know we
                    // come: the walk up to their first sight or radar is walked unseen, and the fight lasts the target's
                    // own kill time past our arrival. Counted from the moment we set out, their whole army guarded every
                    // target on the map - a lone constructor or extractor 73 s away read as held by all they had, each
                    // attack a fair fight with everything of theirs, and none was taken (v1a34: `corck#12167 taken=155
                    // keep=0.01 t=73 gs=6507` against ours 6548, f=29347; `cormex keep=0.03 gs=7036`, f=36157; 1439 defend
                    // ticks against 53 attack, `[ANV-CHECK]` 15:00-19:00 ours 1.24-1.83 times theirs with attack=0 while
                    // Fiends killed 19 extractors; owner, 2026-12-09: "you were on the defense the whole fucking game and
                    // losing")
                    // along: `walk` is the route asked of the engine, or the line where no tower stood near it
                    let seen_at = unseen_len(&walk, &sight) / speed.max(f32::EPSILON);
                    let react = seen_at.min(t);
                    let kill = d.kill_secs(d.health, ours.dps.max(f32::EPSILON));
                    // - and of that walk only what is left after our last look counts: the attack is weighed again on the way,
                    // so an army that comes to meet us is seen and turned away from (`gathers`)
                    let late = gathers(t, react, kill);
                    let mut g = guard_in(at, late, 0.0, None, false, &|_| true, true, body_r);
                    // the commander we have not seen is not in the guard by itself: it stands there and fights
                    // - and where we have not looked, their base, stands what they built that we have not seen: the metal we
                    // can't place less their unseen army, armed in the share their buildings seen are, as strong a metal as
                    // their towers seen. Only what we had seen guarded it: vs105 attacked their start 24 times from 18:58
                    // (`corcom#-1 taken=44148-65204 guard=831/9144`) with 10-13% of their static metal seen, against
                    // 15,000-46,000 metal of towers there, and killed nothing
                    if unseen_com {
                        let c = force_us(&[(def, 1.0)]);
                        g = Force {
                            dps: g.dps + c.dps + base_unseen.dps,
                            hp: g.hp + c.hp + base_unseen.hp,
                        };
                    }
                    // their army either comes home to guard the target or stays out raiding ours; it can't do both, and it does
                    // what hurts us more. Taken as both at once, every unit of theirs that could drive home in time guarded the
                    // target and none raided (rs210 10:26: Levelers and Brute #1457 at our lab exits read as guards of their
                    // base, `home_lost=0`, while they killed 2318 metal of ours). So the attack is valued twice - their army
                    // home (the guard as it can gather, the rest raiding) and their army out (only what stands there now
                    // guards, all else raids) - and it is worth the lesser
                    let g_army = guard_in(at, late, 0.0, None, true, &|_| true, true, body_r);
                    let g_there = guard_in(at, 0.0, 0.0, None, true, &|_| true, true, body_r);
                    let less = |a: Force, b: Force| Force {
                        dps: (a.dps - b.dps).max(0.0),
                        hp: (a.hp - b.hp).max(0.0),
                    };
                    // - and what of their army stands where its guns reach our walk is fought on the way, as the towers
                    // there are, whichever of the two the rest of it does: it is neither at home nor out raiding. Each
                    // group by the share of its disc within its reach of the walk (which ends at the target, so one that
                    // stands there is in it once). Only what stood at the target was counted with their army out: 6 Brutes
                    // and 3 Levelers in sight beside the way to an extractor read `case=out killed=11 loss=0`, and 27 of
                    // ours walked past them in a column, 1-7 of 20 in reach of a foe (sim tw59 f=17437, 9:41-10:30: 5-10
                    // lost each 20 s for 0-3)
                    let met: Vec<(i32, f32)> = groups
                        .iter()
                        .filter_map(|e| self.def(e.def).filter(|d| d.mobile && !d.commander).map(|d| (e, d)))
                        .map(|(e, d)| {
                            let off = walk.windows(2).map(|w| seg_dist(e.pos, w[0], w[1])).fold(f32::INFINITY, f32::min);
                            (e.def, e.n * disc_within(off, e.u, d.range_ground))
                        })
                        .filter(|x| x.1 > 0.0)
                        .collect();
                    let met = if met.is_empty() { Force::default() } else { force_us(&met) };
                    let plus = |a: Force, b: Force| Force { dps: a.dps + b.dps, hp: a.hp + b.hp };
                    let lack = less(met, g_army);
                    let (g, g_army) = (plus(g, lack), plus(g_army, lack));
                    let g_there = plus(g_there, less(met, g_there));
                    let back = less(g_army, g_there);
                    drop(_tg);
                    let _ta = super::econ::TimeOnDrop::new(self, "att.cover");
                    // what the fight costs: by the square law the winner keeps sqrt(1 - (b/a)^2) of its strength, so that share of
                    // our army is lost; and a tower that outreaches us fires unanswered while we close the difference. What it
                    // buys: every building of theirs under the same towers is ours once they fall (rs045: 22 Pawns went at two
                    // light laser towers on value x keep alone and lost 12 units, 653 metal for 290)
                    let mut approach = 0.0;
                    let mut cover = 0.0f32;
                    // the gap closed under fire ends where we can shoot back: our reach at a tower we see, else where our
                    // sight first falls on it. A Toaster (reach 1,390) heard and never seen was weighed by our reach alone:
                    // the army held its attack beside it and 20,000 metal of ours died to Toasters, 40 units at the one
                    // at (5568,2016) from 13:53 to 22:41, Bulldogs, Shellshockers, Crocs and Ticks (the gate's game in
                    // memory after 37acbdf, truth.txt `dead`)
                    // (the armed buildings this fight does not meet: what stands under one of them is not taken by it)
                    let mut unmet: Vec<(Vec3, f32)> = Vec::new();
                    for &(_, pos, range, dps, seen) in &armed_static {
                        let at_target = pos.d2(&at) <= range;
                        if !at_target && !walk.windows(2).any(|w| seg_dist(pos, w[0], w[1]) <= range) {
                            unmet.push((pos, range));
                            continue;
                        }
                        if at_target {
                            cover = cover.max(range);
                        }
                        let gap = (range - if seen { our_range } else { our_range.min(our_sight) }).max(0.0);
                        // along: the band between their reach and ours, crossed under fire toward the target
                        approach += dps * gap / speed.max(f32::EPSILON);
                    }
                    // - and the same band before each armed group of theirs at the target that outreaches us, for the share
                    // of it that stands within its reach of the target (`disc_within`). Counted for towers alone, the
                    // attack read `t_fight=4 approach=0 loss=60` on a Sumo (reach 650, 15,600 health) against our Bulldogs
                    // (460) and Stumpies (350); seven Sumos killed 112 of ours 17:00-28:00, 83 of them 500-650 from the
                    // Sumo that killed them, and none died (sim shot47, `[ANV-ATT] f=35347`)
                    for &(pos, u, n, range, dps) in &armed_mobile {
                        let share = n * disc_within(pos.d2(&at), u, range);
                        if share > 0.0 {
                            // along: the band between their reach and ours, crossed under fire toward the group
                            approach += share * dps * (range - our_range) / speed.max(f32::EPSILON);
                        }
                    }
                    // what the fight takes is what stands under the towers it fights and under no other: a building also
                    // in the reach of a tower the fight never meets is still guarded when the fight is won. Every building
                    // within the widest reach at the target was read as taken: a Toaster there (reach 1,390) put their whole
                    // base in each attack, `taken=24955-32697` for 22-24 targets (5536,3200)-(4624,624) alike, the loss of
                    // each 7,154-20,131, and the army flipped among them every 10-20 s, 33-48 of 60-180 fighting at a time
                    // (sim sw_1 f=45247-47047; the gate's game, seed 1, 23:22-35:55, 0.46 traded, 289 died outweighed)
                    let guarded = |s: &crate::world::Enemy| unmet.iter().any(|&(p, r)| p.d2(&s.pos) <= r);
                    let taken_all: f32 = self
                        .world
                        .enemies
                        .values()
                        .filter(|s| s.pos.d2(&at) <= cover && (s.id == eid || !guarded(s)))
                        // and every killer of ours there, at what it took (the place's fight is one fight)
                        .filter(|s| self.def(s.def).is_some_and(|sd| !sd.mobile) || self.world.took.contains_key(&s.id))
                        .filter_map(|s| worth.get(&s.id).copied())
                        .sum::<f32>()
                        .max(worth.get(&eid).copied().unwrap_or_else(|| d.value(self.defs.e_per_m)));
                    // and only the survivors take them: our sqrt(keep) left after the fight destroys buildings at its dps until
                    // their new units (their army's strength a metal, at their income) stand as strong as it. A near-even fight
                    // read the whole base as taken by the few left (rs208: forecast 80899 metal taken over the game's attacks,
                    // 145 taken; `taken=6518 keep=0.23` at 10:20)
                    let taken_hp: f32 = self
                        .world
                        .enemies
                        .values()
                        .filter(|s| s.pos.d2(&at) <= cover && (s.id == eid || !guarded(s)))
                        .filter_map(|s| self.def(s.def).filter(|sd| !sd.mobile))
                        .map(|sd| sd.health)
                        .sum::<f32>()
                        .max(d.health);
                    drop(_ta);
                    let _te = super::econ::TimeOnDrop::new(self, "att.eval");
                    // the metal/s our labs turn into army: every lab of ours at its draw, no more than we make
                    let our_lab_m: f32 = self
                        .world
                        .own
                        .values()
                        .filter(|q| q.done)
                        .filter_map(|q| self.def(q.def).filter(|ld| ld.factory && ld.build_speed > 0.0))
                        .map(|ld| self.lab_draw(ld).0)
                        .sum::<f32>()
                        .min(self.m_inc);
                    // `g_mob`: the part of the guard that is their army (no towers, no commander), the only part `killed` counts
                    let eval = |g: Force, g_mob: Force, rest: Force| -> ((f32, [f32; 5]), Option<(f32, String)>) {
                        // theirs is the army of all their teams, so what our allies' armies hold of it neither takes the
                        // field from us nor raids our home: one team's survivors set against all four of theirs held no
                        // field in 830 of v1a165's 834 attack forecasts (`t_hold=0`: nothing razed, our dead raised
                        // against us), while our side's army was the larger from 22:00 to 39:00
                        let rest = unheld(rest, &allied);
                        // their labs make units while we fight: over the fight (the guard's hp at our dps) their income adds its metal
                        // of their army's mix to the guard (rs208: 24 attacks begun at keep 0.00-0.24, every one into a base whose
                        // lab kept making Levelers; 6527 metal lost for 4169 killed, `game_view.py fights rs208`)
                        let reinf = |secs: f32| -> Force {
                            let share = self.their_m_inc * secs / their_army_m.max(f32::EPSILON);
                            Force {
                                dps: fe_all.dps * share,
                                hp: fe_all.hp * share,
                            }
                        };
                        let t_fight = (g.hp + way.hp) / ours.dps.max(f32::EPSILON);
                        let more = reinf(t_fight);
                        let gs = Force {
                            dps: g.dps + way.dps + more.dps,
                            hp: g.hp + way.hp + more.hp,
                        }
                        .strength();
                        let parts = [g.strength(), way.strength(), more.strength(), t_fight, t];
                        let keep = 1.0 - (gs / ours.strength().max(f32::EPSILON)).powi(2);
                        // units are whole: the fight is won only if at least one of ours is left standing, the n of the body
                        // times the survivors' share sqrt(keep). Less than one is the last unit dying too, and nothing taken:
                        // rs217 f=7590 attacked their commander with 8 units at `keep=0.01` (0.8 left) on `taken=3233`, and
                        // the army fell 1236 -> 341 with the commander alive
                        if us.len() as f32 * keep.max(0.0).sqrt() < 1.0 {
                            // the same fight with no tower on the way (their lab's units over the guard's fight alone):
                            // lost too, a round walk has nothing to save, and is not weighed (v1a04 replayed, 40:00:
                            // 5,441 round walks a game minute weighed for targets whose short walk was a lost fight)
                            let m0 = reinf(g.hp / ours.dps.max(f32::EPSILON));
                            let bare = Force {
                                dps: g.dps + m0.dps,
                                hp: g.hp + m0.hp,
                            }
                            .strength();
                            let keep0 = 1.0 - (bare / ours.strength().max(f32::EPSILON)).powi(2);
                            if us.len() as f32 * keep0.max(0.0).sqrt() < 1.0 {
                                bare_lost.set(true);
                            }
                            return ((gs, parts), None);
                        }
                        let surv = keep.sqrt();
                        // the field is ours while our survivors outfight what else of their army is left plus what their labs make
                        // meanwhile. Strength goes as the square of an army's size (square law), so sizes are compared by its
                        // root: ours sqrt(strength * keep), the rest of theirs sqrt(strength), and the new units' size grows at
                        // their income times their army's size a metal. Read as strength over a strength rate, it held the field
                        // 165-265 s after a fight that kept 0.11-0.22 of ours (rs209: `hold=0.63-0.90 keep=0.11-0.22`)
                        // (`strength` is already an army's size, sqrt(dps * hp): survivors are `surv` of ours)
                        // - less what our labs add to ours meanwhile, by the same rule: their draw (capped by our income) at
                        // our army's strength a metal. Their side alone grew: 2447 against 460 after a fight that kept all
                        // of ours read the field lost in 18 s (`t_hold=18 hold=0.03`, self42 f=24847), and the army
                        // defended at home 63% of its ticks in the owner's games (#145; f=19447 ours=2500 enemy=1180)
                        let grow =
                            fe_all.strength() / their_army_m.max(f32::EPSILON) * self.their_m_inc
                                - ours.strength() / army_m.max(f32::EPSILON) * our_lab_m;
                        let lead = ours.strength() * surv - rest.strength();
                        let t_hold = if lead <= 0.0 {
                            0.0
                        } else if grow > 0.0 {
                            lead / grow
                        } else {
                            self.h
                        };
                        let razed = (self.force_of(&us, &[(def, 1.0)]).dps * surv * t_hold.min(self.h)
                            / taken_hp.max(f32::EPSILON))
                        .min(1.0);
                        let taken = taken_all * razed;
                        // and the way out: a tower the fight doesn't raze fires on the army again as it walks back across the
                        // same gap (rs236 7:49-9:40: loss forecast 1030 and 1057 lost in the attack, then 1080 more of Centurions
                        // to a Twin Guard 9:40-10:01 on the way back; `game_view.py fights rs236`, column `after`)
                        let loss = army_m * (1.0 - keep.sqrt())
                            + army_m * (approach * (2.0 - razed) / ours.hp.max(f32::EPSILON)).min(1.0);
                        // what dies where we do not hold the field afterwards is theirs to raise: the share of our dead
                        // they have fielded so far comes back as their unit, to be killed again (v1a39 9:00-15:00: 52
                        // Pawns and Blitz lost in parties of 8-16 at their towers, `loss=116-123` forecast; raised, they
                        // made 81 of our 375 deaths)
                        let loss = loss * (1.0 + turned * (1.0 - (t_hold / self.h.max(f32::EPSILON)).min(1.0)));
                        // what the fight buys besides the buildings: the part of their army that meets us there dies (we keep
                        // `keep` of ours, so we win it), by its hp's share of their whole army (rs115 7:40-9:10: `defend` with
                        // ours=4717 against enemy=2995 and `att=-46.1`, BARb's real army 815 against our 2325 - the fight was counted
                        // as cost and never as gain, and the army was lost piecemeal by 14:00)
                        // the commander's death takes all they own, their army with it - when it dies: our survivors must put its
                        // hp (and its guard's) down while they hold the field (`razed` reaches 1). A commander left wounded is
                        // repaired and takes nothing; the whole prize on a fight we can't finish sent the army out on keep 0.01
                        // (rs255 f=10350: `com=1 taken=4031 loss=838 keep=0.01 razed=0.02`, 15 lost for 3 Grunts)
                        // - and when its death ends the game (`deathmode=com`) it is the game: nothing of ours can be lost after
                        // the end, so the kill keeps all we hold for good, our base and our army, the raid and the fight's
                        // losses taken from them below. Counted as material alone, the kill was worth all of theirs against
                        // their army's raid on our base meanwhile, and the raid grew with our base: self115 13:00-19:00,
                        // `com=1 case=out taken=15208 loss=345 home_lost=15315 keep=0.96`, att -4 to -81, 3x their army held
                        // at home on `defend`; the game ended only at 25:24
                        let taken = if is_com {
                            if razed >= 1.0 {
                                // (one of four Commanders dead takes itself alone: the other three keep their side in,
                                // and the attack on it was priced as the game, the review of 2026-12-27)
                                d.value(self.defs.e_per_m)
                                    + all_theirs * com_share
                                    + if com_game { standing_m + army_m } else { 0.0 }
                            } else {
                                0.0
                            }
                        } else {
                            taken
                        };
                        // - and of each kind only what our fire puts down before it is out of reach (`flee`): the
                        // guard's hp goes down at our dps, each kind's share of it for its own seconds
                        let stays = if flee.is_empty() {
                            1.0
                        } else {
                            flee.iter()
                                .map(|&(s, t)| s * (ours.dps * t / g_mob.hp.max(f32::EPSILON)).min(1.0))
                                .sum::<f32>()
                        };
                        let killed = if is_com {
                            0.0
                        } else {
                            // their army's share of the guard only: towers are buildings, counted in `taken` by what the
                            // survivors raze, and their commander is not their army. Read as the whole guard's hp, two Twin
                            // Guards at an extractor were their army killed (vs105: `killed=4000-8000` on 30 attacks at
                            // (4224,1952)-(4408,2680), 4,421 killed in all 64 against 101,714 forecast)
                            their_army_m * (g_mob.hp / fe_all.hp.max(f32::EPSILON)).min(1.0) * stays
                        };
                        // and what of their army defends there is not raiding our base meanwhile: counted once, where it stands.
                        // Our base is open while the army is away: there and back, or - when their commander's death ends the game -
                        // until it dies, as nothing is lost after the end and there is no way back to walk. Counting the way back
                        // cancelled the whole kill (rs213 f=29940-30480: `com=1 case=out taken=4885 home_lost=4363 keep=0.77` with
                        // ours=3774 against enemy=1015, attack value 1.6 against -1.7 defending; the army turned about every second
                        // as a stuck Centurion came and went, and never reached the commander it would have killed)
                        let away = if is_com && com_game { t + t_fight } else { 2.0 * t };
                        // their raiders destroy our base only while they live: what stays home fights them by the square law
                        // (`Force::raided`), their fire fading as they die, and after the home falls the rest of them raze on
                        let (raid_t, raid_dead) = home_force.raided(&rest, away - meet);
                        let home_lost = (rest.dps * raid_t * m_per_hp).min(standing_m);
                        // and the raid is a fight both ways: what stays home kills the raiders while they raze (`raided`: all of
                        // them when it is the stronger, else the square law's share of them before it falls). Charged what the raid razes and never credited the raiders it killed, an army 3.6x theirs held
                        // at home: v1a10 f=40027 (real 1v1, loss 35:46), ours=24579 against enemy=6917, their army at their
                        // extractor (3872,880) read `killed=2412 home_lost=4991 home=7404/5091 raid_t=13`, att=-18.5, and the
                        // army stood on `defend` 90% of the game at 0.1-0.2 of the way to their start, where the 1v1 winners'
                        // stands at 0.4-0.5 and pushes when ahead (`tools/army_moves.py`; Comet Catcher 57d1df6a, Hellontoast
                        // from 8:00 on 3506 against 1920)
                        let raiders = their_army_m * (rest.hp / fe_all.hp.max(f32::EPSILON)).min(1.0) * raid_dead;
                        // ...both against what the same raid does with the body at home, for the raid comes whatever we attack:
                        // the attack owns only what its absence changes - what more they raze, what fewer of them die. Credited
                        // the whole fight at home, a lump the same for every target and divided by the walk, the nearest
                        // target won whatever it was worth: v1a33 f=31657 `corllt#28296@(3744,800) v=80.0 t=28 taken=0
                        // killed=32 loss=449 home_lost=3878 raiders=6803`, a Guard attacked at a loss of 417 for a fight
                        // at our base; 37 of 156 attacks went at Guards and Twin Guards, 35 at their commander behind them
                        // (owner, 2026-12-09: "you run to towers and the base front instead")
                        let stay = Force { dps: home_force.dps + ours.dps, hp: home_force.hp + ours.hp };
                        let (fire_stay, dead_stay) = stay.raided(&rest, away - meet);
                        let lost_stay = (rest.dps * fire_stay * m_per_hp).min(standing_m);
                        let home_lost = (home_lost - lost_stay).max(0.0);
                        let raiders = raiders
                            - their_army_m * (rest.hp / fe_all.hp.max(f32::EPSILON)).min(1.0) * dead_stay;
                        // the fight's dead stay on the field as wrecks (their metal the share measured from the wrecks seen,
                        // `wreck_share`), and whoever holds the field reclaims them: we hold it while our survivors outlast their new
                        // units (`t_hold` over the horizon), else they reclaim our dead and theirs. Feeding them is a loss twice over
                        // (rs208: 7052 metal of wrecks on their side, 3692 of it ours; BARb's Construction Vehicles and commander
                        // reclaimed about 1800 near their base, a sixth of all the metal it made, while our army won and walked away)
                        let hold = if keep > 0.0 {
                            (t_hold / self.h.max(f32::EPSILON)).min(1.0)
                        } else {
                            0.0
                        };
                        // the forecast weighed by what the attacks before it did (`att_book`), as a raid party's is by the
                        // parties before it: this one is one more outcome beside theirs, so with none ended it stands as it
                        // is. Forecast alone, the army of 61 went at their Moho Mine on `killed=5364 taken=9972 loss=12748`
                        // and its attacks 20:19-22:09 took 16 of theirs, about 2,000 metal, for 64 of ours, about 10,000;
                        // Goliaths killed 20,000 of the army by 31:20 and the game was lost (sim yr0 f=36577-39877)
                        let b = self.att_book_live();
                        let gain = taken + killed;
                        let raw = (gain, loss);
                        let (told, loss) = booked(&b, raw, army_m);
                        let by = if gain > 0.0 { told / gain } else { 1.0 };
                        let (taken, killed) = (taken * by, killed * by);
                        worst_loss.set(worst_loss.get().max(loss));
                        let wrecks = self.wreck_share * (loss + killed);
                        let field = wrecks * (2.0 * hold - 1.0);
                        let v_on = (taken + killed + raiders - loss - home_lost + field) / t.max(1.0 / FPS);
                        // - or the army comes back: their raid shows on our radar at `raid_seen`, and a player turns round and
                        // meets it with everything. The way back is what the army has walked by then (`min(raid_seen, t)`), the
                        // raid still walks `meet - raid_seen`, and the base is open only for what of our way back is left when
                        // it lands. What it finished before it turned it keeps; what it had not reached it gives up. Turned only
                        // once the raid had landed, the base read open for the 35 s of the whole walk back with 29 radars up:
                        // `home_lost=20312 raiders=10149` on every target, and 187 units, 57,000 metal against 8,400, swung
                        // between `raid` and `defend` from 16:40 to 21:50 without one attack (sim vq12, no win by 30:00). The raid is their choice, made only because we left - staying home, it
                        // never comes - so the raiders our whole army kills are theirs lost against nothing: counted as a raid
                        // that comes whatever we do, the army 6.6x theirs held home on `defend` 70% of the gate's game in
                        // memory (2026-12-11, 19:00-30:00: `ours=58318 enemy=8794`, `corap#1085 taken=6401 killed=5124
                        // home_lost=12561` and `home_lost=116242-185833` on every other target, 0 standing razed - for their
                        // 8.8k army razing our 150k base over the whole trip there and back). Their reply is still the worse
                        // for us (`out` against `home` below), so a target we would lose the fight at is no better for it
                        let back = (raid_seen.min(t) - (meet - raid_seen)).max(0.0);
                        let (fire_b, _) = home_force.raided(&rest, back);
                        let lost_b = (rest.dps * fire_b * m_per_hp).min(standing_m);
                        let (_, dead_b) = stay.raided(&rest, (away - meet - back).max(0.0));
                        let raiders_b = their_army_m * (rest.hp / fe_all.hp.max(f32::EPSILON)).min(1.0) * dead_b;
                        let done = raid_seen >= t + t_fight;
                        let v_back = (if done { taken + killed + field - loss } else { 0.0 } + raiders_b - lost_b) / t.max(1.0 / FPS);
                        let (v, home_lost, raiders) = if v_back > v_on && rest.dps > 0.0 { (v_back, lost_b, raiders_b) } else { (v_on, home_lost, raiders) };
                        // and they raid only when it hurts us: a raid our army turns on and kills for less than it razes is one
                        // they don't make, and the attack is worth its own fight. Credited with their raid's death, every
                        // target read the same lump over its walk and the nearest won whatever it was worth (v1a33, above)
                        // - but a raid already on our ground is made: what it razes while the body is away, more than with
                        // the body home, is lost whatever they choose. Dropped with the raid not yet made, it read
                        // `home_lost=0` on every target while Brutes, Incisors and a Leveler killed six extractors and two
                        // Construction Vehicles in our forward ground, the army sent to a new target 40-70 s off at every
                        // round, and Construction Vehicle #1105 sent there to rebuild three times in 54 s (sim gv1
                        // f=30246-32149, the unfinished stop at 17:51)
                        let made = if in_raid.dps > 0.0 {
                            let (fire_go, _) = home_force.raided(&in_raid, away);
                            let (fire_home, _) = stay.raided(&in_raid, away);
                            (in_raid.dps * (fire_go - fire_home) * m_per_hp).clamp(0.0, standing_m)
                        } else {
                            0.0
                        };
                        let v_none = (taken + killed + field - loss - made) / t.max(1.0 / FPS);
                        let (v, home_lost, raiders) = if v_none < v { (v_none, made, 0.0) } else { (v, home_lost, raiders) };
                        let home_s = home_force.strength();
                        let rest_s = rest.strength();
                        let why = format!("taken={taken:.0} killed={killed:.0} {} stays={stays:.2}/{speed:.0}/{body_reach:.0} loss={loss:.0} home_lost={home_lost:.0} raiders={raiders:.0} back={} home={home_s:.0}/{rest_s:.0} raid_t={raid_t:.0} raid_seen={raid_seen:.0} army_m={army_m:.0} keep={keep:.2} approach={approach:.0} t={t:.0} seen={react:.0} t_fight={t_fight:.0} reinf={:.0} razed={razed:.2} t_hold={t_hold:.0} lab_m={our_lab_m:.1} field={field:.0} hold={hold:.2} gs={gs:.0} guard={:.0}/{:.0} way={:.0}/{:.0} route={} ours={:.0}/{:.0} mob={:.0} base_t={:.0}/{:.0}", raw_said(raw), (v_back > v_on && rest.dps > 0.0) as u8, more.strength(), g.dps, g.hp, way.dps, way.hp, if near.is_empty() { 0 } else { route.len() }, ours.dps, ours.hp, g_mob.hp, if unseen_com { base_unseen.dps } else { 0.0 }, if unseen_com { base_unseen.hp } else { 0.0 });
                        ((gs, parts), Some((v, why)))
                    };
                    let ((gs, parts), home) = eval(g, g_army, less(fe_all, g_army));
                    if gs < att_gs.0 {
                        att_gs = (gs, at, parts);
                    }
                    let (_, out) = eval(less(g, back), g_there, less(fe_all, g_there));
                    let (Some((vh, wh)), Some((vo, wo))) = (home, out) else {
                        continue;
                    };
                    let (v, w, case) = if vo < vh {
                        (vo, wo, "out")
                    } else {
                        (vh, wh, "home")
                    };
                    if v > att.0 {
                        // what of their army we have not seen lately counts here only by the share of its disc in reach:
                        // `unsure=` that share's metal / the metal of those groups whole, and their widest disc
                        let (mut part_m, mut whole_m, mut widest) = (0.0f32, 0.0f32, 0.0f32);
                        for e in groups.iter().filter(|e| e.u > 0.0) {
                            let Some(ed) = self.def(e.def).filter(|ed| ed.mobile && !ed.commander && ed.is_armed()) else {
                                continue;
                            };
                            let s = disc_within(e.pos.d2(&at), e.u, ed.range_ground + ed.speed * late + body_r);
                            if s > 0.0 && s < 1.0 {
                                let m = e.n * ed.value(self.defs.e_per_m);
                                part_m += m * s;
                                whole_m += m;
                                widest = widest.max(e.u);
                            }
                        }
                        att_why = format!(
                            " best_att=[({:.0},{:.0}) {}#{eid} com={} search={search:.0} case={case} unsure={part_m:.0}/{whole_m:.0}/{widest:.0} {w}]",
                            at.x, at.z, d.name, is_com as u8
                        );
                    }
                    att.0 = att.0.max(v);
                    if !clear {
                        short = Some((v, t));
                    }
                    att_all.push((
                        v,
                        format!(
                            "{}#{eid}@({:.0},{:.0}) v={v:.1} t={t:.0} on_way={} {} {}",
                            d.name,
                            at.x,
                            at.z,
                            on_way.len(),
                            if clear { "round" } else { "short" },
                            w.split(" home=").next().unwrap_or("")
                        ),
                    ));
                    if held_id == Some(eid) && held_v.is_none_or(|h| v > h.0) {
                        held_v = Some((v, at));
                    }
                    if v <= 0.0 {
                        continue;
                    }
                    if best.is_none_or(|b| v > b.0) {
                        best = Some((v, at, "attack"));
                        best_eid = Some(eid);
                        best_via = clear.then(|| (at, walk.clone()));
                        why = format!(
                            "[{}#{eid} com={} search={search:.0} case={case} {w} ws={:.2} other={:.1} walk={}]",
                            d.name,
                            is_com as u8,
                            self.wreck_share,
                            if case == "out" { vh } else { vo },
                            if clear { "round" } else { "short" }
                        );
                    }
                }
            }
            // a fighter of theirs on our side, in sight or on radar: what it reaches of our buildings by the time we are
            // there is what it takes if left, and itself is what we take. Going there does not leave the base, so the whole
            // enemy army need not be beaten - only what guards it (rs041: one Grunt killed two extractors, the Bot Lab, a
            // Solar and four Ticks from 3:30 to 4:36, in sight all along, while the army held at the front extractor)
            // A raider out of sight is still somewhere in the disc it may have crossed since: it counts for the part of that
            // disc that reaches the building in time (rs045: counted only while seen, the army flipped raid/intercept every
            // 1-10 s between targets 3500 apart as one raider went in and out of sight)
            // the chosen intercept: the raider, the building, our travel, the raider's time to kill it, the value it saves
            if let (true, Some(m)) = (same, &memo) {
                (best, why, att, att_why, att_gs) = m.1.clone();
            } else if let Some(h) = held_att.clone() {
                (best, why, att, att_why, att_gs) = h;
            } else {
                *self.army.via.borrow_mut() = best_via;
            }
            let att_state: Att = (best, why.clone(), att, att_why.clone(), att_gs);
            self.time_part("army.attack", &mut tp);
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
                    if let Some(m) = &memo {
                        (best, why, att, att_why, att_gs) = m.1.clone();
                    }
                    second = 0.0;
                    icpt = None;
                    same = true;
                    self.budget.army_ever.set(self.budget.army_ever.get() + 1);
                }
                again = true;
                if let (true, Some(m)) = (same, &memo) {
                    rd_best = m.2.clone();
                }
                let mut pick: Option<Rd> = None;
                for &(v1, v2, p) in rd_best.iter().filter(|r| !covered.contains(&r.2 .0)) {
                    // the same running best and runner-up as over every pair: a raider's best may take the lead, its next only
                    // follows
                    if best.is_none_or(|b| v1 > b.0) {
                        second = second.max(best.map_or(0.0, |b| b.0));
                        let o_pos = self.world.own.get(&p.2).map_or(self.home, |o| o.pos);
                        best = Some((v1, o_pos, "intercept"));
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
                    memo = Some((body.clone(), att_state.clone(), std::mem::take(&mut rd_best), Vec::new()));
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
                // their extractors we have not seen, as their players' walks forecast them (`unseen_mexes`, the one forecast the
                // raiding party and the lab's raid worth read too). Read before as "as many as we hold", spread evenly over
                // every spot of their side: nothing to raid once ours were lost (v1a88 from 7:27). A raid there is an attack on what it holds, at the same cost as any attack (rs057: the raid was
                // worth 0.0, so any intercept beat it - 204 intercepts of raiders mostly unseen, 6 raids, n_att=0 all game)
                let mut raids: Vec<(f32, Vec3, String)> = Vec::new();
                if !same {
                    let homes = self.their_homes();
                    let com = self.def(self.their_com);
                    let mex = com.and_then(|c| {
                        c.options
                            .iter()
                            .filter_map(|&o| self.def(o))
                            .filter(|d| d.is_mex())
                            .min_by(|a, b| a.cost_m.total_cmp(&b.cost_m))
                    });
                    let con = self
                        .their_options()
                        .into_iter()
                        .filter_map(|i| self.def(i))
                        .filter(|d| d.mobile && d.builder && !d.flies)
                        .max_by(|a, b| a.build_speed.total_cmp(&b.build_speed));
                    if let (Some(mex), Some(con)) = (mex, con) {
                        // (one known there is an attack target already, and not among these)
                        for (_, at, rate) in self.unseen_mexes() {
                            let from = homes.iter().min_by(|a, b| a.d2(&at).total_cmp(&b.d2(&at))).copied().unwrap_or(self.enemy_home);
                            let t_c = self.walk_own(con, at, from, 0.0)
                                + mex.build_time / con.build_speed.max(f32::EPSILON);
                            // the extractor and what it would have made until they build it again (`raid_party` reads it
                            // the same): its cost alone, a raid read as ~50 metal, and from 9:23 no raid paid (vs103)
                            let worth = mex.value(self.defs.e_per_m) + rate * t_c;
                            let t = self.walk_group(body_defs.iter().copied(), at, c, 0.0, speed);
                            let gs = guard(at, t).strength();
                            let keep = 1.0 - (gs / ours.strength().max(f32::EPSILON)).powi(2);
                            if keep <= 0.0 {
                                continue;
                            }
                            let loss = army_m * (1.0 - keep.sqrt()) + base_loss(t);
                            let v = (worth - loss) / t.max(1.0 / FPS);
                            if v > 0.0 {
                                raids.push((v, at, format!("[v={v:.1} worth={worth:.0} t_c={t_c:.0} loss={loss:.0} t={t:.0}]")));
                            }
                        }
                    }
                }
                if let (true, Some(m)) = (same, &memo) {
                    raids = m.3.clone();
                }
                for (v, at, w) in &raids {
                    if best.is_none_or(|b| *v > b.0) {
                        second = second.max(best.map_or(0.0, |b| b.0));
                        best = Some((*v, *at, "raid"));
                        why = w.clone();
                    }
                }
                if !same {
                    if let Some(m) = memo.as_mut() {
                        m.3 = raids;
                    }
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
                    (self.home, "retreat")
                } else if here > beside {
                    (self.home, "defend")
                } else if let Some((_, p, m)) = best {
                    (p, m)
                } else if !self.army.whole.get() {
                    // the army weighed whole found nothing worth going out for: the posts are kept and the rest finds its
                    // front, so none is worked out here (it was 23 ms of a 35 ms frame worked out twice, v1a04 replayed 34:00)
                    bare = true;
                    (self.home, "defend")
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
                            // at this front, and those of the other fronts it walks on to within the horizon (each by the
                            // share of the horizon left after that walk), up to what its fire destroys at what a hit point of
                            // ours is worth before the body can be back from the farthest front (`span`): one raider kills
                            // an extractor in that time, an army the base. Over the whole horizon one Grunt read as killing
                            // 969,039 (`k=`), every front with anything coming was worth the whole base, and the corner with
                            // its raider outbid the base with their army (g=1.00 against g=0.50). At the buildings nearest the front alone, their army of
                            // 12,300 in the base read `w=1986` at (2464,2800), level with a corner extractor and its one
                            // raider (`2176,496:w=1338/g=1.00`), and the body walked between them: nine places in 40 looks,
                            // the labs' fronts `w=24119` and `w=28149` at `g=0.00` (v1a45 f=42007-43177)
                            // (the walks on are asked last, below, and only where they can change which front is taken)
                            let killable = threat.dps * span * built.1 / built.0.max(f32::EPSILON);
                            let line = |a: Vec3, b: Vec3, v: f32| (1.0 - a.d2(&b) / v.max(f32::EPSILON) / self.h.max(1.0 / FPS)).max(0.0);
                            let on = walks_on(p, fi, &all_fronts, pace, self.h);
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
                    // the allies' fronts foes are at now, each once
                    let broke: std::collections::BTreeSet<usize> = groups
                        .iter()
                        .filter(|e| self.def(e.def).is_some_and(|d| d.is_armed() && d.mobile && !d.flies && !d.commander))
                        .filter_map(|e| breaks_at(e.pos))
                        .collect();
                    // where a foe may be going, and the foes: their Commander builds and doesn't walk to our line
                    let places: Vec<Vec3> = fronts.iter().copied().chain(line.iter().map(|s| s.at)).chain(broke.iter().map(|&k| ally_fronts[k])).collect();
                    let (foe_kinds, foes): (Vec<(i32, f32)>, Vec<crate::brain::line::Foe>) = groups
                        .iter()
                        .filter_map(|e| self.def(e.def).map(|d| (e, d)))
                        .map(|(e, d)| {
                            let speed = if d.commander { 0.0 } else { d.speed };
                            ((e.def, e.n), crate::brain::line::Foe { pos: e.pos, gone: e.u, range: d.range_ground, speed })
                        })
                        .unzip();
                    // our allies' fighters that go where their body goes, those at posts and on hunts left out (`comes_free`)
                    let mates: Vec<(Vec3, i32, u32)> = if line.is_empty() || self.world.ally_home.is_empty() {
                        Vec::new()
                    } else {
                        let free = super::team::free_of_allies(g).0;
                        super::clumps(&free.iter().filter(|m| super::team::comes_free(m.3)).map(|m| (m.2, m.1)).collect::<Vec<_>>())
                    };
                    // the line's stretches, then those allies' fronts: (place, worth, stretch or front)
                    let stands: Vec<(Vec3, f32, Result<usize, usize>)> = line
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (s.at, s.worth, Ok(i)))
                        .chain(broke.iter().map(|&k| (ally_fronts[k], all_fronts[fronts.len() + k].1, Err(k))))
                        .filter(|s| clear(s.0))
                        .collect();
                    for &(p, stands_for, which) in &stands {
                        let here = |q: Vec3| match which {
                            Ok(i) => comes_to(q) == Some(i),
                            Err(k) => breaks_at(q) == Some(k),
                        };
                        let t = self.walk_group(body_defs.iter().copied(), c, p, 0.0, speed);
                        let threat = guard_in(p, span.max(t), 0.0, None, false, &here, here(self.enemy_home), 0.0);
                        // the allies there now, whatever they are bound to (in `st`), and the free ones who can be there as soon as we
                        let standing = self.force_of(&self.allies_by(p, 0.0), &mix);
                        let coming = self.force_of(&self.come_by(&mates, p, t), &mix);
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
                        // no more than what comes can shoot down in the time we would take to come back (as `killable` above)
                        let killable = threat.dps * span.max(t) * built.1 / built.0.max(f32::EPSILON);
                        let worth = stands_for.min(killable);
                        // a stretch counts all that lies behind it already; a foe in an ally's base goes on from there
                        let on = which.err().map_or(Vec::new(), |k| walks_on(p, Some(fronts.len() + k), &all_fronts, pace, self.h));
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
                                * (1.0 - self.walk_group(body_defs.iter().copied(), *p, all_fronts[i].0, 0.0, pace) / self.h.max(f32::EPSILON)).max(0.0);
                        }
                        let stake = worth.max((worth + onward).min(*killable));
                        let stay = (1.0 - self.walk_group(body_defs.iter().copied(), c, *p, 0.0, speed) / self.h.max(1.0 / FPS)).max(0.0);
                        if !held_log[k].contains("/s=") {
                            held_log[k].push_str(&format!("/o={onward:.0}/s={stay:.2}"));
                        }
                        (stake * gain * stay - cost, (*p, stake, *threat, *dps, *hp))
                    };
                    let best = best_first(&front.iter().map(|x| x.1).collect::<Vec<_>>(), |k| (weigh(k).0, k));
                    // a body on its way to a front ends that walk while the front still pays, unless more comes elsewhere
                    let to = self.army.front_to.get()[usize::from(self.army.whole.get())];
                    let met: Vec<(Vec3, f32)> = front.iter().map(|x| (x.0, x.7)).collect();
                    let kept = best.map(|b| kept_front(to, c, our_range, &met, b, |k| weigh(k).0 > 0.0));
                    let front = kept.map(|k| weigh(k).1);
                    if kept != best {
                        held_log.push("walks on".to_string());
                    }
                    self.army.front.set(front.map_or((0.0, 0.0, 0.0, 0.0), |x| (x.1, x.2, x.3, x.4)));
                    bare = front.is_none();
                    let front = front.map_or(self.home, |x| x.0);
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
                let pass = usize::from(self.army.whole.get());
                let mut held = self.army.held.get();
                // an attack or raid set out over an intercept is not called back to that intercept on the next look's news:
                // the raider was known when the attack was chosen over it. The whole army went attack / intercept 10 times in
                // minute 20 of the gate game in memory (f=36547-36877, Leveler #4886 and #4760 known throughout, `att=` 78 /
                // 42 as their army was read 4,276 / 5,068 look to look, `let_go=news`). A new raider is news and is weighed
                // an attack set out keeps on through news while its own target, weighed again with that news, still pays:
                // a player finishes the attack under way unless what they now see makes it a loss. The others' values
                // differ from it by the shared lump of their army met wherever we go (`killed=5711-5750 raiders=5569-5734`
                // on all four of fl_0's top targets at f=33067, v=89.4-91.6), and the look-to-look choice among them
                // walked the body back and forth (`Army::held_eid`)
                let news_kept = held[pass].is_some_and(|k| k.3 == "attack") && held_v.is_some_and(|h| h.0 > 0.0);
                // and an intercept set out keeps on through news while its own raider, weighed again with that news, still
                // pays, as an attack does (`news_kept`): let go on every enemy seen or gone, the body was sent after another
                // raider on each look, 50 of ours to (3008,5696) at f=45907 and back to (1136,1856) at f=46207, and the
                // army turned 704-1,377 units back before they got where they were sent in a game (sims hk_1..3, `dither`;
                // the 10 s hold on each unit's orders had hidden it by refusing the orders)
                let icpt_kept = held[pass].is_some_and(|k| k.3 == "intercept")
                    && rd_best.iter().any(|r| r.2 .0 == self.army.held_raider.get()[pass] && r.2 .0 != 0 && r.0 > 0.0);
                let same_raider = held[pass].is_some_and(|k| matches!(k.3, "attack" | "raid"))
                    && mode == "intercept"
                    && icpt.is_some_and(|i| i.0 == self.army.held_raider.get()[pass] && i.0 != 0);
                let stands = match held[pass] {
                    Some(k)
                        if matches!(k.3, "attack" | "raid" | "intercept")
                            // nothing of theirs seen or gone since it set out; or, for an intercept called home to a bare defend,
                            // its raider still known: under a raid of 5,800 against our 830 something was seen or lost on
                            // every look, and the intercept went home and out again after each raider (corgator#1484,
                            // corak#1526), 12 reversals in minute 7 of the gate game in memory (f=12877-13777; HEAD's code
                            // flipped there too, under the bar). A player keeps after the raider until it dies or is lost
                            && ((k.0, k.1) == gens
                                || news_kept
                                || icpt_kept
                                || (k.3 == "intercept" && mode == "defend" && bare
                                    && self.world.enemies.contains_key(&self.army.held_raider.get()[pass]))
                                || same_raider)
                            && n_all >= k.2
                            // and no more of ours lost than the square law gave it at set-out: a count alone was kept up by
                            // the labs while the intercept at (896,688) lost 23,916 in 60 s, 3.1x the body, every look of it
                            // read `held` (v1a51 33:40-34:40). Ended on any loss, every fight's expected losses called it home
                            // and out again, 11 reversals in minute 11 of the gate game in memory (f=20017-20137)
                            && lost - k.5 <= k.6
                            && k.4.d2(&c) > our_range
                            // an intercept is no news either: its raider was known when the body set out (a new one is an
                            // enemy event and ends the hold). Let go to `intercept` on the same raiders, the whole army went
                            // attack / intercept 10 times in minute 8 of the gate game in memory, on a commander's kill
                            // forecast at a 3% margin (`keep` 0.06 / 0.02, `att=` +78 / -22, the guard's guess moved 2%)
                            // - nor another target of its own mode... was tried: held on its target with nothing new (the
                            //   body went attack (3744,912) / (3135,2267) / (3744,912) on three looks, sim sn_1
                            //   f=36697-37297), it stood on a target while unseen Catapults shelled it: trade 0.27-0.42
                            //   against 0.50-0.87, Catapults' damage on Pawns 130,766 outranged (sims kp_0..3 against sn_0..3)
                            && (matches!(mode, "defend" | "intercept") || (matches!(mode, "attack" | "raid") && mode != k.3) || news_kept)
                            // and an intercept set out is not called home on the next look with nothing new: the rest went
                            // intercept / defend at (2816,2928) look after look, 10 reversals in minute 15 of the gate game in
                            // memory (f=28567-28777, n=11), once their army was read nearer its truth. It may still turn to
                            // attack or raid: that is more, not less
                            // (or on to another raider while its own still pays, `icpt_kept`)
                            && (k.3 != "intercept" || mode == "defend" || (mode == "intercept" && icpt_kept))
                            // and never over a defend of a front of ours at stake (`bare` false): what is known and walks on
                            // our base is no news, so the hold stood while 35 Thugs known at set-out walked into the base and
                            // killed the commander, the body of 21 at (656,5312) 3,000 away, `held: nothing of theirs seen`
                            // (sim seed_od13_3 f=40050-40830; the same in seed_od11_3 f=26137-27210)
                            && (mode != "defend" || bare) =>
                    {
                        Some((k.4, k.3))
                    }
                    _ => None,
                };
                // an intercept that reached its meet point with its raider still known goes on after it, to where it is now:
                // let go there, the body went home to defend and out again after the same raider on the next look, 10
                // reversals in minute 15 of the gate game in memory (f=28477-28867, `let_go=there:intercept`, 9 Levelers in
                // our base). A player keeps after the raider until it dies or is lost
                let stands = stands.or_else(|| match held[pass] {
                    Some(k)
                        if k.3 == "intercept"
                            && mode == "defend"
                            && bare
                            && k.4.d2(&c) <= our_range
                            && n_all >= k.2
                            && lost - k.5 <= k.6 =>
                    {
                        self.world.enemies.get(&self.army.held_raider.get()[pass]).map(|e| (e.pos, "intercept"))
                    }
                    _ => None,
                });
                // and neither stands once this look answered its raider otherwise (`still_held`)
                let answered = stands.is_some_and(|s| !still_held(s.1, self.army.held_raider.get()[pass], &covered));
                let stands = stands.filter(|_| !answered);
                let hold_on = stands.is_some();
                // why a hold set out was let go: the first of its conditions that failed
                if let (None, Some(k)) = (stands, held[pass]) {
                    let gone = if answered {
                        "answered"
                    } else if mode == "defend" && !bare {
                        "home"
                    } else if (k.0, k.1) != gens
                        && !news_kept
                        && !icpt_kept
                        && !same_raider
                        && !(k.3 == "intercept" && mode == "defend" && bare && self.world.enemies.contains_key(&self.army.held_raider.get()[pass]))
                    {
                        "news"
                    } else if n_all < k.2 {
                        "fewer"
                    } else if lost - k.5 > k.6 {
                        "lost"
                    } else if k.4.d2(&c) <= our_range {
                        "there"
                    } else {
                        "turn"
                    };
                    why.push_str(&format!(" let_go={gone}:{}", k.3));
                }
                let (target, mode) = match stands {
                    Some((a, was)) => {
                        // which of the hold's conditions kept it: read as `nothing seen` while it was the raider still known
                        // over a defend, 14 Thugs in our base went unexplained (sim seed_od11_3 f=26737)
                        if held[pass].is_some_and(|k| (k.0, k.1) == gens) {
                            why.push_str(" held: nothing of theirs seen or gone and none of ours lost since it set out");
                        } else if news_kept {
                            why.push_str(&format!(" held: its target still pays v={:.1}", held_v.map_or(0.0, |h| h.0)));
                        } else if same_raider {
                            why.push_str(" held: the same raider it set out past");
                        } else {
                            why.push_str(" held: its raider still known");
                        }
                        // a held attack goes where its target is now: a unit of theirs walks
                        (if was == "attack" && news_kept { held_v.map_or(a, |h| h.1) } else { a }, was)
                    }
                    None => (target, mode),
                };
                // a hold kept counts its losses from the set-out, against that look's forecast
                let (lost, expect) = match held[pass] {
                    Some(k) if hold_on => (k.5, k.6),
                    _ => (lost, expect),
                };
                held[pass] = matches!(mode, "attack" | "raid" | "intercept").then_some((gens.0, gens.1, n_all, mode, target, lost, expect));
                // the forecast the body set out on (what it takes and kills, what it loses), kept with the hold: a look that
                // holds the attack carries its own reasons, not the attack's, and the book opened on them read
                // `weighed destroyed=0 loss=0` for 5 of 6 attacks, every unit lost in them counted against a forecast of
                // nothing; the book read `loss=8031/2590` by 23:00 and priced each attack after at three times its loss
                // while the army stood 1.3-2.4x theirs at home from 14:00 to 30:00 (sim seed_od8b_2 f=25597, `[raider=corwolv
                // ... held: ...]` on an attack of 43)
                let att_fc = {
                    let num = |k: &str| {
                        why.split(k).nth(1).and_then(|r| r.split(' ').next()).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0)
                    };
                    let mut fc = self.army.held_fc.get();
                    if !hold_on {
                        fc[pass] = (num(" taken=") + num(" killed="), num(" loss="), num(" t="), num(" t_fight="));
                        self.army.held_fc.set(fc);
                        let mut raw = self.army.held_raw.get();
                        raw[pass] = raw_read(&why);
                        self.army.held_raw.set(raw);
                    }
                    fc[pass]
                };
                if !hold_on {
                    let mut he = self.army.held_eid.get();
                    he[pass] = if mode == "attack" { best_eid } else { None };
                    self.army.held_eid.set(he);
                    let mut hr = self.army.held_raider.get();
                    hr[pass] = icpt.filter(|_| matches!(mode, "intercept" | "attack" | "raid")).map_or(0, |i| i.0);
                    self.army.held_raider.set(hr);
                }
                self.army.held.set(held);
                let mut to = self.army.front_to.get();
                to[pass] = (mode == "defend" && !bare).then_some(target);
                self.army.front_to.set(to);
                // the army whole was weighed first; the posts standing are then kept as they were sent and the rest decides
                // again. When the whole would go out and the rest, less the posts kept, would not, the posts are what keeps
                // it home (v1a38): they end and all of it goes. While the rest still goes out, the posts stay on their
                // raiders (v1a43, `Army::out`)
                if !self.army.whole.get() {
                    self.army.whole.set(true);
                    self.army.out.set(matches!(mode, "attack" | "raid"));
                    // the whole's weighing with its inputs: what the rest's stance below is set against
                    notes.push(format!(
                        "[ANV-WHOLE] f={f} {mode} n={} body={} dps={:.0} hp={:.0} ours={:.0} att={} n_att={} here={here:.0}{att_why}",
                        alive.len(),
                        super::econ::merge_kinds(&us).iter().map(|k| format!("{}x{:.0}", self.def(k.0).map_or("?", |d| d.name.as_str()), k.1)).collect::<Vec<_>>().join(","),
                        ours.dps,
                        ours.hp,
                        ours.strength(),
                        if att.1 > 0 && att.0 > f32::MIN { format!("{:.1}", att.0) } else { "-".into() },
                        att.1
                    ));
                    continue 'pass;
                }
                if self.army.out.replace(false) && !matches!(mode, "attack" | "raid") && !posts.is_empty() {
                    notes.push(format!(
                        "[ANV-POST] f={f} all let go n={}: the army whole goes out, the rest alone would not ({mode})",
                        posts.len()
                    ));
                    alive.extend(posts.keys().copied());
                    alive.sort_unstable();
                    posts.clear();
                    post_rid.clear();
                    covered.clear();
                    fresh = true;
                    continue 'pass;
                }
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
                        let price = hunt_cost.unwrap_or_else(|| self.front_less(&rest, &[def], &mix, t_meet + t_u));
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
                // the unit of theirs the body fights first on its way (`met=` in the why), none when the way is free
                let mut met: Option<(i32, Vec3)> = None;
                let (places, slowest, who): (Places, f32, String) = if mode == "retreat" {
                    (
                        alive.iter().map(|&u| (u, target, false, 0.0, target)).collect(),
                        0.0,
                        String::new(),
                    )
                } else {
                    // an attack that goes round their towers is marched leg by leg: the engine walks a unit the shortest way
                    // to where it is sent, through the towers the walk was chosen to miss. The leg is the farthest point of
                    // the walk the body reaches in a straight line under no tower's reach; with none, the next point farther
                    // than one tick's walk. At the last leg the body forms up on the target as ever
                    let leg = (mode == "attack")
                        .then(|| self.army.via.borrow().clone())
                        .flatten()
                        .filter(|v| v.0.d2(&target) <= f32::EPSILON && v.1.len() > 2)
                        .and_then(|(_, r)| {
                            let i = r
                                .windows(2)
                                .enumerate()
                                .min_by(|a, b| seg_dist(c, a.1[0], a.1[1]).total_cmp(&seg_dist(c, b.1[0], b.1[1])))
                                .map_or(0, |(i, _)| i);
                            let open = |p: Vec3| !armed_static.iter().any(|t| seg_dist(t.1, c, p) <= t.2 + walker_half);
                            let j = (i + 1..r.len())
                                .rev()
                                .find(|&j| open(r[j]))
                                .or_else(|| (i + 1..r.len()).find(|&j| r[j].d2(&c) > speed * tick))?;
                            (j + 1 < r.len()).then(|| r[j])
                        });
                    // - and the first of their army in sight whose guns reach the way to there is fought before the body
                    // goes on: it forms up on that one, each member at its own range of it, as a player turns the army on
                    // the army in front of it. Formed up on the extractor behind them, 33 of ours were near 9 of theirs and
                    // 6 could shoot, and their Brutes' 350 of reach shot our Blitzes' 180 down one at a time (sim tw59
                    // 9:37-10:30). The first along the way, so the body meets them from its own side
                    if mode == "attack" {
                        let end = leg.unwrap_or(target);
                        met = self
                            .world
                            .enemies
                            .values()
                            .filter(|e| e.los || e.radar)
                            .filter_map(|e| self.def(e.def).filter(|d| d.mobile && !d.builder && d.is_armed()).map(|d| (e, d)))
                            .filter(|(e, d)| seg_dist(e.pos, c, end) <= d.range_ground && self.force_of(&us, &[(e.def, 1.0)]).dps > 0.0)
                            .min_by(|x, y| x.0.pos.d2(&c).total_cmp(&y.0.pos.d2(&c)).then(x.0.id.cmp(&y.0.id)))
                            .map(|(e, d)| {
                                why.push_str(&format!(" met={}#{}", d.name, e.id));
                                (e.id, e.pos)
                            });
                    }
                    let leg = met.map(|m| m.1).or(leg);
                    // the wave waits until it beats what stands where it fights: the army met on the way, else the target's
                    // guard. Read at the extractor behind them, 2 of 11, 2 of 16 and 2 of 31 were enough to start, and the
                    // Blitzes met 3 Brutes and a Wolverine one or two at a time (sim tw64 f=17497-20197, 10:19-10:34: 6
                    // lost, none killed)
                    // (with the kinds standing there, which the wave's own force is weighed against: `form_up`)
                    let need = |t: f32| guard_ink(met.map_or(target, |m| m.1), t, 0.0, None, false, &|_| true, true, 0.0);
                    if let Some(p) = leg {
                        why.push_str(&format!(" via=({:.0},{:.0})", p.x, p.z));
                    }
                    self.form_up(&alive, leg.unwrap_or(target), mode == "defend", tick, &need)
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
                    // what the attack weighed, best first: read offline, the choice among targets shows why one was taken
                    // (the units of theirs out in the open against the towers in front of them)
                    att_all.sort_by(|a, b| b.0.total_cmp(&a.0));
                    if !att_all.is_empty() {
                        notes.push(format!(
                            "[ANV-ATT] f={f} {mode} of {}: {}",
                            att_all.len(),
                            att_all.iter().take(8).map(|x| x.1.as_str()).collect::<Vec<_>>().join(" | ")
                        ));
                    }
                    // the attack that ends goes into the book against what it did, and the one chosen is opened at what
                    // it was weighed (its reasons, `why`, carry the forecast it was chosen on, kept with it through the memo).
                    // An attack is the body's time in attack, its target turns inside it: closed at each turn, most of them
                    // ended within 10 s of walking and read destroyed=0 (36 of 54 in sim ys2), weighing every attack down
                    // for a walk that had not reached the fight
                    if self.army.mode == "attack" && mode != "attack" {
                        self.att_close(g);
                    }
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
                    if mode == "attack" && self.army.att_open.is_none() {
                        let members: Vec<(i32, f32)> = alive
                            .iter()
                            .filter_map(|u| self.world.own.get(u).and_then(|o| self.def(o.def)).map(|d| (*u, d.value(self.defs.e_per_m))))
                            .collect();
                        let kinds: BTreeSet<i32> = alive.iter().filter_map(|u| self.world.own.get(u).map(|o| o.def)).collect();
                        let kd = self.did_of(&kinds);
                        // the fight sent, with the forecast it opens on and who went, so it is closed with what happened
                        // (`tools/fight_close.py`, the `misjudged`, `overrated` and `unclosed` stop gates). Their only writer
                        // was `brain/stance.rs`, out of the build since 12-19: the gates read no fight and passed in every
                        // game after (owner, 2026-12-21: "fix the dead fight gates, make the army log its forecast").
                        // `ours` and `theirs` are the strengths weighed (ours, the guard there `gs`); the squad is named by
                        // its first member
                        if let Some(&(key, _)) = members.first() {
                            let gs = why
                                .split(" gs=")
                                .nth(1)
                                .and_then(|r| r.split(' ').next())
                                .and_then(|x| x.parse::<f32>().ok())
                                .unwrap_or(0.0);
                            g.log(&format!(
                                "[ANV-STANCE] f={f} squad=#{key} n={} at=({:.0},{:.0}) strike to=({:.0},{:.0}) #{} rate={:.1} gain={:.0} walk={:.0}s fight={:.0}s ours={:.0} theirs={:.0} lost={:.0} killed={:.0}",
                                members.len(),
                                c.x,
                                c.z,
                                target.x,
                                target.z,
                                self.army.held_eid.get()[pass].unwrap_or(0),
                                best.map_or(0.0, |b| b.0),
                                att_fc.0 - att_fc.1,
                                att_fc.2.max(0.0),
                                att_fc.3.max(0.0),
                                ours.strength().max(0.0),
                                gs.max(0.0),
                                att_fc.1.max(0.0),
                                att_fc.0.max(0.0)
                            ));
                            let ids: Vec<String> = members.iter().map(|m| m.0.to_string()).collect();
                            g.log(&format!("[ANV-SENT] f={f} squad=#{key} members={}", ids.join(",")));
                            // with what it goes for and where, so an ally can come along (`remarks::attack`)
                            let foe = self.army.held_eid.get()[pass]
                                .and_then(|e| self.world.enemies.get(&e))
                                .and_then(|e| self.def(e.def))
                                .map(super::remarks::called);
                            let at = super::remarks::place(target, g.map_size());
                            self.chat(
                                g,
                                f,
                                crate::game::Hear::Allies,
                                &super::remarks::attack(foe, &at),
                            );
                        }
                        // booked against the forecast as it was before the book weighed it: closed against the weighed
                        // one, a forecast ten times too high drove the book to about 0.32 and never to 0.1, and every
                        // attack after it was still told three times what it did (review 2026-12-27)
                        let raw = self.army.held_raw.get()[pass];
                        self.army.att_open = Some((raw.0, raw.1, members, kinds, kd, f, att_fc.2, att_fc.3));
                    }
                    self.army.target = Some(target);
                    self.army.mode = mode;
                    self.army.order_frame = f;
                    self.army.decided_att = Some(att_state.clone());
                }
                // and at home (defend, intercept) what the body holds off: their whole army's dps razing our buildings, in
                // metal a second (`base_loss`'s rate). At 0 there, posts weighed a member at its idle worth alone and held
                // 13-39 units at extractors against a body of 4-15 from 14:00, and the Cortex tier-2 push took the base on
                // 24:30 (v1a18 f=37327: five posts 39 of 49 units; lost 58,500 metal to 6,944 killed)
                // (a choice that stands keeps the rate it was made at)
                // a body that goes out holds no front: its members are charged their share of that decision (`body_rate`).
                // The stake stood from the last time the fronts were weighed, and a party of one out raiding paid 2,142
                // for a front it was not at (v1a47 f=4897, `raid (5664,768) n=1`, `[ANV-SKIP] ... n=1 of 1 save=1525 held=2142`)
                if matches!(mode, "attack" | "raid") {
                    self.army.front.set((0.0, 0.0, 0.0, 0.0));
                }
                self.army.body_rate = match (mode, best) {
                    _ if hold_on => self.army.body_rate,
                    // a front that is held charges its own loss (`front_less`): the base's share beside it is the same stake twice
                    ("defend" | "intercept" | "retreat", _) if self.army.front.get().1 > 0.0 => (0.0, army_m),
                    ("attack" | "raid", Some((v, _, _))) => (v.max(0.0), army_m),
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
                // members past the wave that would go alone after a unit met that outranges them (below)
                let mut late: BTreeSet<i32> = BTreeSet::new();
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
                        // a member let go at the unit met on the way (the chase below) goes where that unit stands, not to
                        // its place: bound only by its place, each one that could run a Sumo down was sent at it from where
                        // it stood, a median 1,500 away, and came into its reach of 650 alone - Stumpies firing once in 28 s
                        // against a 1.2 s reload, two Sumos dealing 102,600 against 93,000 from 78-120 of ours (sim shot51
                        // 26:00-29:00: 155 of 184 orders at Sumos from the army's tick, each a chase)
                        let goal = met.filter(|&(e, _)| self.commander(u) == "army" && self.runs_down(u, e)).map_or(at, |m| m.1);
                        for (tp, td) in &towers {
                            let reach = self.defs.range_vs(td, md) + md.radius;
                            if reach <= md.radius || goal.d2(tp) >= reach || self.defs.range_vs(md, td) >= self.defs.range_vs(td, md) {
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
                            } else if goal.d2(&at) > f32::EPSILON {
                                // one past the wave goes to its place in the next fight, not alone after the unit met
                                late.insert(u);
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
                        if !wait
                            && !late.contains(&u)
                            && self.commander(u) == "army"
                            && met.is_some_and(|(e, _)| self.runs_down(u, e))
                            && met.is_some_and(|(e, _)| self.chase_unit(g, u, e, "army"))
                        {
                            // let go against an army on the way, it attacks the unit met itself: the order follows it. A place
                            // at gun range of where a Brute stood is empty 10 s later, 720 further on: of 10-14 near three
                            // Brutes 0-3 could shoot (sim tw64 10:10-10:46)
                        } else if self.commander(u) == "army" {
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
                self.army.waits_on.retain(|u, _| members.contains(u));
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
                    "[ANV-ARMY] f={} {}{} ({:.0},{:.0}) n={} spacing={:.0} ours={:.0} enemy={:.0} unseen={:.0} unknown_m={:.0} here={:.0} hit={taken:.0} {} meet={meet:.0} att={} n_att={} gs_min={:.0}@{:.0},{:.0}(g={:.0} way={:.0} more={:.0} t_fight={:.0} t={:.0}) {}",
                    f, mode, if changed { "" } else { " kept" }, target.x, target.z, alive.len(), self.defs.spacing.sqrt(), ours.strength(), self.enemy_force().strength(), unseen.strength(), self.enemy_ctx().unknown_m, here,
                    self.prior_note.borrow(), if att.1 > 0 && att.0 > f32::MIN { format!("{:.1}", att.0) } else { "-".into() }, att.1, att_gs.0, att_gs.1.x, att_gs.1.z, att_gs.2[0], att_gs.2[1], att_gs.2[2], att_gs.2[3], att_gs.2[4],
                    match mode { "attack" | "raid" => format!("{why} second={second:.1}"), "intercept" => format!("{why} second={second:.1}]"), "defend" => format!("{why}{att_why}"), _ => String::new() }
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
        let (att, raid, def) = match self.army.mode {
            "attack" => (n, 0, 0),
            "raid" => (0, n, 0),
            "defend" | "retreat" | "intercept" => (0, 0, n),
            _ => (0, 0, 0),
        };
        g.log(&format!(
            "[ANV-CHECK] t={}m metal={} energy={} banked={:.0}/{:.0} army={:.0} enemyArmyKnown={:.0} ratio={:.2} moving={}/{} attack={} raid={} defend={} none={} killed={:.0} lost={:.0} idleBuilders={}/{} idleFactories={}/{} mInc={:.1} eInc={:.1} mex={} ops={} created={} pulledBack={} microContact={:.0} microFired={:.0} microNoReply={:.0} microOutranged={:.0} microIdleInRange={:.0} microStillHit={:.0} microShort={:.0} microStepped={} microAimed={} moveHeld={} aimHeld={} busyB={:.0}/{:.0}/{:.0}/{:.0}/{:.0}/{:.0} busyF={:.0}/{:.0} busyN={:.0}/{:.0}",
            g.frame / (60 * FPS as i32), m_state, e_state, eco.m_cur, eco.m_sto, army_v, enemy_known, ratio, moving, n, att, raid, def,
            if self.army.mode.is_empty() { n } else { 0 }, self.world.killed_m, self.world.lost_m, idle_b, builders.len(), idle_f, labs.len(),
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
/// the worth of theirs who come to hold it, `felled_worth`)
type Weighed = (f32, f32, f32, f32, Vec<Vec3>, f32);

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

/// What a party saves by coming home `now` rather than `after` its goal, when that is more than the goal still has to
/// take: the worth that falls (when, worth) between the two. What falls before it can be there is lost either way
fn home_first(falls: &[(f32, f32)], now: f32, after: f32, to_take: f32) -> Option<f32> {
    let saved: f32 = falls.iter().filter(|x| x.0 > now && x.0 <= after).map(|x| x.1).sum();
    (saved > to_take).then_some(saved)
}

#[cfg(test)]
mod home_first_tests {
    use super::*;

    /// A base falling while the goal is far away calls the party home (v1a205 11:30: two bases fell, the goal went on)
    #[test]
    fn a_falling_base_calls_the_party_home() {
        let falls = [(20.0, 300.0), (60.0, 800.0), (120.0, 900.0), (400.0, 5000.0)];
        assert_eq!(home_first(&falls, 40.0, 200.0, 600.0), Some(1700.0));
    }

    /// The opposite case: a raider that razes little before the goal is done, or a base that is lost before the party can
    /// be there, doesn't end a goal about to pay
    #[test]
    fn a_slow_raider_or_a_lost_base_ends_no_goal() {
        assert_eq!(home_first(&[(50.0, 100.0), (300.0, 2000.0)], 40.0, 90.0, 600.0), None);
        assert_eq!(home_first(&[(10.0, 4000.0)], 40.0, 200.0, 600.0), None);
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

/// What a goal pays a second over its `t`: its gain (the buildings razed and the defenders killed) less what we lose and what
/// its party would have earned meanwhile. One the party loses pays nothing at any gain: it isn't taken
fn goal_pays(won: bool, gain: f32, loss: f32, held: f32, t: f32) -> f32 {
    if won { (gain - loss - held) / t.max(1.0 / FPS) } else { f32::MIN }
}

/// The goal a search found best: its value a second, the first building and its id, who goes (id, def, place, worth), the
/// worth and loss forecast, the first building's worth, the buildings after it, the way, and the words for the log
struct Goal {
    v: f32,
    at: Vec3,
    id: i32,
    party: Vec<(i32, i32, Vec3, f32)>,
    weighed: (f32, f32),
    now: f32,
    field: std::collections::VecDeque<(i32, Vec3, f32)>,
    path: Vec<Vec3>,
    note: String,
}

/// How a goal's building is told among the calls (`Army::calls`): its id below zero, where a raider's stands as it is, so
/// that a hunt never answers one
fn goal_mark(building: i32) -> i32 {
    -1 - building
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

/// A hunter of a raider met in a fight, as `waits_for` reads it: the seconds `left` to its own range of the raider, the
/// `secs` until their fire reaches it, and whether it is `held` on a guard younger than an order's hold
struct Hunter {
    id: i32,
    left: f32,
    secs: f32,
    held: bool,
}

/// The hunter the others go in with, and those that wait for it. It is the one with the longest walk of those free to
/// take a walk: one still held on a guard goes nowhere, and half the guards of v1a139 T1 were on such a one. Only those
/// their fire reaches within `stand`, the seconds an order holds, wait: one farther off can be told again before it is
/// shot at, so it walks on
fn waits_for(us: &[Hunter], stand: f32) -> Option<(i32, Vec<i32>)> {
    let last = us.iter().max_by(|a, b| b.held.cmp(&a.held).then(a.left.total_cmp(&b.left)).then(b.id.cmp(&a.id)))?.id;
    Some((last, us.iter().filter(|x| x.id != last && x.left > 0.0 && x.secs <= stand).map(|x| x.id).collect()))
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

/// Their army before this crossing's meetings: what stood after the last one, with what they made since and without what
/// died since, and no less than we know of. With no crossing behind us, all they made less all that died. Guessed anew
/// from all they earned each time, what we had met counted for one crossing and was forgotten: in v1a173 at 18:50 every
/// foe met was one we knew, crossing after crossing, and the budget read 1,958 against 312 true, our army staying home.
/// Over 13 real 1v1s, where their army was over 300, 412 of 455 estimates are within half to twice so, 376 before
fn reckoned_on(last: Option<Stood>, made: f32, dead: f32, shown: f32) -> f32 {
    last.map_or(made - dead, |l| l.army + (made - l.made).max(0.0) - (dead - l.dead)).max(shown)
}

/// What is left of their army `rest` once our allies' armies have met it: the square law's survivors, sqrt(r^2 - a^2) of
/// it, and nothing when the allies are the stronger. It takes the allies to stand and fight; without allies it is `rest`.
fn unheld(rest: Force, allied: &Force) -> Force {
    let (r, a) = (rest.strength(), allied.strength());
    let left = if r > 0.0 { (1.0 - (a / r).powi(2)).max(0.0).sqrt() } else { 1.0 };
    Force { dps: rest.dps * left, hp: rest.hp * left }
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

/// The part of the side's `book` (`Army::raid_book`) that tells how a raid like this one goes: those sent to a spot on a
/// `guess`, or those sent at a building we had seen. `found` has what was weighed and found at the guesses, the rest is the
/// others'; the losses are of both, no row tells them apart. One book priced both: in six 4v4s (v1a190, 193, 196 to 199) raids
/// at seen buildings took 7,873 of the worth 12,738 they were sent for and those at guesses 1,269 of 59,403, so a goal of
/// 1,087 we saw read 708, one of 812 read 189, and single units went where an army should have
fn book_of(book: &[f32; 4], found: &super::team::RaidSpots, guess: bool) -> [f32; 4] {
    let (sent, held) = found.values().fold((0.0, 0.0), |s, r| (s.0 + r[0], s.1 + r[1]));
    if guess {
        [sent, held, book[2], book[3]]
    } else {
        [(book[0] - sent).max(0.0), (book[1] - held).max(0.0), book[2], book[3]]
    }
}

/// What a raid at `at`, forecast to take `worth` and priced `priced` by the side's book, is worth once what the side's raids
/// found at that very spot is counted: a spot only guessed held (`id` below 0) is priced by how often it was, this
/// forecast one more outcome beside those. Their claims are forecast anew after every look, so a spot by our own home
/// was guessed held again each time enough seconds had passed: of 670 raids of v1a148 to v1a158, 350 went back to a spot
/// on our half where the last had found nothing, and 337 of those found nothing again. A building of theirs we know
/// there is no guess, and keeps its price
fn guess_worth(priced: f32, worth: f32, at: &Vec3, id: i32, found: &super::team::RaidSpots) -> f32 {
    let own = found.get(&super::team::spot_key(at)).filter(|_| id < 0).copied().unwrap_or_default();
    priced * (own[1] + worth) / (own[0] + worth).max(f32::EPSILON)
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

/// The fronts a foe that breaks in at `p` walks on to within the horizon `h`, of `all` (each its place and what stands there)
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

/// The front a body at `at` goes on to, of `fronts` (each its place and what is met there), `best` the one worth the most
/// now: the one it was sent to (`to`, or the front that a stand there covers, within `reach`) until it is there, while that
/// still pays, unless more of theirs is met at the best. A walk turned round has defended nothing: the best changed with
/// each look's sightings and the teams' bodies were turned to a front over 1,000 away 225 times from 5:00 to 30:00, half of
/// them within 20 s (v1a162: T3's 13 units sent to the falling bottom base at 15:33 and to the
/// far north at 15:43). An attack or an intercept under way was kept so already (`Army::held`)
fn kept_front(to: Option<Vec3>, at: Vec3, reach: f32, fronts: &[(Vec3, f32)], best: usize, mut pays: impl FnMut(usize) -> bool) -> usize {
    let Some(q) = to.filter(|q| q.d2(&at) > reach) else {
        return best;
    };
    let own = (0..fronts.len())
        .filter(|&k| fronts[k].0.d2(&q) <= reach)
        .min_by(|&a, &b| fronts[a].0.d2(&q).total_cmp(&fronts[b].0.d2(&q)));
    match own {
        Some(k) if k != best && fronts[best].1 <= fronts[k].1 && pays(k) => k,
        _ => best,
    }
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
const HUNT_BOOK: usize = 256;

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

/// What a hunt told at `(walk s, strength over theirs)` with `pack` to kill and `cost` to lose really brings, from the ended
/// hunts: its chance to catch the raider (`catch_share`), the share of the told pack hunters killed, and the share of the told
/// cost they lost. "A fight we win destroys them all" (sim gp1) paid for nearly every hunt: over v1a193's 2,946 hunts the
/// pack was 5,116 of the 5,998 told, and the hunters killed 107 metal a chase. Beside the ended hunts stands this one, as
/// told at its catch: with no hunt ended all three are the catch, and a record of small hunts says little of a large one
fn hunt_shares(book: &std::collections::VecDeque<Hunted>, (secs, over): (f32, f32), pack: f32, cost: f32) -> (f32, f32, f32) {
    let catch = catch_share(book, secs, over);
    let sum = |v: fn(&Hunted) -> f32| book.iter().map(v).sum::<f32>();
    let part = |came: f32, told: f32, now: f32| if told + now > 0.0 { (came + now * catch) / (told + now) } else { catch };
    (catch, part(sum(|h| h.killed), sum(|h| h.pack), pack), part(sum(|h| h.lost), sum(|h| h.cost), cost))
}

/// One raider's hunt: what it was told when it began, and what its hunters did since. Closed into `Army::hunt_book`
#[derive(Clone, Copy, Default, Debug)]
pub struct Hunted {
    /// the walk to it (s) and our strength over theirs, as told
    pub secs: f32,
    pub over: f32,
    /// the worth of its pack and what the fight would cost us, as told
    pub pack: f32,
    pub cost: f32,
    /// whether one of its hunters killed the raider, the worth of others they killed, and of hunters lost
    pub caught: bool,
    pub killed: f32,
    pub lost: f32,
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

    /// A unit of ours `u`, worth `v`, dead: if it was on a hunt, that hunt lost it
    pub fn hunt_lost(&mut self, u: i32, v: f32) {
        if let Some(h) = self.hunt.get(&u).and_then(|r| self.hunted.get_mut(r)) {
            h.lost += v;
        }
    }
}

/// The raiders' told razing closed against what they razed, the whole side's buildings. A raider left alone was priced as
/// razing one building of ours after another until the horizon, each of a pack the same ones: v1a131's 348 raiders were
/// told 857,608 and razed 18,868 metal, and that alone paid for hunts over 30 s off. Not one raider's own record tells
/// more: over v1a125-132 those that had razed before razed no more afterwards than the rest
#[derive(Default)]
pub struct Razes {
    /// raiders whose tour was told: from which frame, how much a frame, until which frame (the horizon it was told to)
    open: BTreeMap<i32, (i32, f32, i32)>,
    /// told by the ended ones, for the time they had, and what they all razed
    told: f32,
    pub came: f32,
    /// the whole tours told, and how many
    tours: (f32, f32),
}

impl Razes {
    /// Raider `id` told at `f` to raze `whole` within `h` seconds: its first telling holds until it ends
    pub fn tell(&mut self, id: i32, f: i32, whole: f32, h: f32) {
        if h > 0.0 && !self.open.contains_key(&id) {
            let frames = (h * FPS).max(1.0);
            self.open.insert(id, (f, whole / frames, f + frames as i32));
            self.tours = (self.tours.0 + whole, self.tours.1 + 1.0);
        }
    }

    /// A building worth `v` razed by `id`; nothing where no tour of its was told
    pub fn razed(&mut self, id: i32, v: f32) {
        if self.open.contains_key(&id) {
            self.came += v;
        }
    }

    /// What was told to be razed by frame `f`, each raider for the time it has had
    pub fn told_by(&self, f: i32) -> f32 {
        self.told + self.open.values().map(|&(from, rate, until)| rate * (f.min(until) - from) as f32).sum::<f32>()
    }

    /// Ends the tours of raiders gone (`lives` says who is not) and those whose horizon passed
    pub fn close(&mut self, f: i32, lives: impl Fn(i32) -> bool) {
        let told = &mut self.told;
        self.open.retain(|&id, &mut (from, rate, until)| {
            let on = f < until && lives(id);
            if !on {
                *told += rate * (f.min(until) - from) as f32;
            }
            on
        });
    }

    /// The part of a told tour a raider carries out: razed over told, beside one tour (the mean of those told, this one's
    /// `whole` among them) taken as carried out, so the first raider of a game counts in full
    pub fn share(&self, f: i32, whole: f32) -> f32 {
        let one = (self.tours.0 + whole) / (self.tours.1 + 1.0);
        ((self.came + one) / (self.told_by(f) + one).max(f32::EPSILON)).min(1.0)
    }
}

impl Razes {
    /// What a post saves of `all` the raider could raze from its first building on: the `first` whole, the rest at the part
    /// of their told razing raiders have carried out (`share`). Told whole, v1a193's 797 posts were told 9,873,334 and
    /// 85,652 metal fell in the two minutes after each; posts held 0.30 of the fighters' time to 10:00 in six 4v4s
    /// (v1a188 to v1a194) while a median of 2 units stood at the line
    fn post_save(&self, f: i32, first: f32, all: f32) -> f32 {
        first + (all - first).max(0.0) * self.share(f, all)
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

/// What a hunt saves and what it costs: the raider and what it would do (`own`) at the chance to catch it, the `pack` and
/// the `fight` at what our hunts killed and lost of what they were told (`hunt_shares`). The time away from the body is
/// paid whole
fn at_share(own: f32, pack: f32, fight: f32, away: f32, (catch, kills, cost): (f32, f32, f32)) -> (f32, f32) {
    (own * catch + pack * kills, fight * cost + away)
}

#[cfg(test)]
mod hunt_tests {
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
    /// v1a199's four armies together outweighed what stood by an enemy field at every minute looked at, and none ever
    /// asked another. A goal's call reaches the ally's unit with the party's leg, not the building, while they gather; a
    /// hunt's call is never read as a goal's, nor a goal's as a hunt's; and a unit lent is away from its own army
    #[test]
    fn a_goal_calls_the_allies_units() {
        let (at, leg) = (Vec3::new(9.0, 0.0, 9.0), Vec3::new(2.0, 0.0, 2.0));
        let mut army = Army::default();
        army.raid.insert(7, at);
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
    /// v1a198: raids at empty guesses made a field we saw read a fifth of its worth. Guesses that found nothing price the
    /// next guess down and leave a seen building its worth; raids at seen buildings that took nothing price those down
    #[test]
    fn guesses_dont_price_what_we_see() {
        use crate::brain::team::RaidSpots;
        let mut found = RaidSpots::new();
        found.insert((608, 704), [900.0, 0.0]);
        let all = [1000.0, 100.0, 5.0, 5.0];
        assert_eq!(raid_worth(400.0, &book_of(&all, &found, false)), 400.0);
        assert!(raid_worth(400.0, &book_of(&all, &found, true)) < 130.0);
        let beaten = [1300.0, 100.0, 5.0, 5.0];
        assert!(raid_worth(400.0, &book_of(&beaten, &found, false)) < 300.0);
    }
    /// v1a158: 51 of 55 raids went to a guessed spot on our own half, most where one had just found nothing. A spot a raid of
    /// the side found empty is worth less to the next; one found held is not, nor is another spot, nor the same spot once
    /// a building of theirs is known on it, nor the other side's price
    #[test]
    fn a_guessed_spot_found_empty_is_priced_down_for_the_side() {
        use crate::brain::team::{forget, guess_ended, guesses, raid_ended, raids_ended};
        let v = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let (home, theirs) = (v(608.0, 704.0), v(7000.0, 704.0));
        forget();
        for _ in 0..3 {
            raid_ended(0, [240.0, 0.0, 2.0, 0.0]);
            guess_ended(0, &home, 240.0, false);
        }
        raid_ended(0, [240.0, 240.0, 2.0, 0.0]);
        guess_ended(0, &theirs, 240.0, true);
        let ours = guesses(&raids_ended(0));
        assert_eq!(guess_worth(100.0, 240.0, &home, -1, &ours), 25.0);
        assert_eq!(guess_worth(100.0, 240.0, &theirs, -2, &ours), 100.0);
        assert_eq!(guess_worth(100.0, 240.0, &v(608.0, 1700.0), -3, &ours), 100.0);
        assert_eq!(guess_worth(100.0, 240.0, &home, 31, &ours), 100.0);
        assert_eq!(guess_worth(100.0, 240.0, &home, -1, &guesses(&raids_ended(1))), 100.0);
        forget();
        assert!(guesses(&raids_ended(0)).is_empty());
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

    /// A hunter for `waits_for`
    fn hunter(id: i32, left: f32, secs: f32, held: bool) -> Hunter {
        Hunter { id, left, secs, held }
    }

    /// v1a139 T1 f=49747-50385: hunters 18 s from their raider were told to guard the rearmost and turned back round their
    /// own tail while two allies' bases fell. That far off they walk on
    #[test]
    fn hunters_far_from_the_foe_walk_on() {
        let us = [hunter(1, 18.0, 15.0, false), hunter(2, 20.0, 17.0, false), hunter(3, 30.0, 27.0, false)];
        assert_eq!(waits_for(&us, 10.0), Some((3, vec![])));
    }

    /// v1a139 T1: half the guards were on a hunter itself held on a guard, so neither walked
    #[test]
    fn no_hunter_waits_for_one_that_is_held() {
        let us = [hunter(1, 8.0, 5.0, false), hunter(2, 20.0, 17.0, false), hunter(3, 30.0, 27.0, true)];
        assert_eq!(waits_for(&us, 10.0), Some((2, vec![1])));
    }

    /// The opposite, sims ht0 f=17197-18150 and seed_od21_1 f=33120-36540: hunters that went in as each came died one by
    /// one. Near the foe they still wait for the last, and one in reach already fights
    #[test]
    fn hunters_near_the_foe_go_in_together() {
        let us = [hunter(1, 0.0, -3.0, false), hunter(2, 5.0, 2.0, false), hunter(3, 9.0, 6.0, false), hunter(4, 25.0, 22.0, false)];
        assert_eq!(waits_for(&us, 10.0), Some((4, vec![2, 3])));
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
    /// caught. Told packs that lived make the next hunt's pack little, and what others kill is no catch. The opposite: hunts
    /// that killed their packs keep the pack's price, losses as told keep the cost, and a first hunt is told all at its catch
    #[test]
    fn a_pack_counts_at_what_hunters_killed_of_packs() {
        let end = |killed, lost| super::Hunted { secs: 10.0, over: 2.0, pack: 1000.0, cost: 400.0, killed, lost, caught: false };
        let book = |h| std::iter::repeat_n(h, 40).collect::<std::collections::VecDeque<_>>();
        let (_, pack, cost) = super::hunt_shares(&book(end(20.0, 400.0)), (10.0, 2.0), 1000.0, 400.0);
        assert!(pack < 0.1 && cost > 0.9, "{pack} {cost}");
        let (_, pack, cost) = super::hunt_shares(&book(end(1000.0, 20.0)), (10.0, 2.0), 1000.0, 400.0);
        assert!(pack > 0.9 && cost < 0.1, "{pack} {cost}");
        let (catch, pack, cost) = super::hunt_shares(&Default::default(), (10.0, 2.0), 1000.0, 400.0);
        assert!(catch == pack && catch == cost, "{catch} {pack} {cost}");

        // hunters 1 and 2 on raider 9; unit 3 on none
        let mut a = super::Army::default();
        a.hunt = [(1, 9), (2, 9)].into();
        a.hunted.insert(9, super::Hunted::default());
        a.last_hit = [(9, 3), (8, 1)].into();
        a.hunt_killed(9, 50.0);
        a.hunt_killed(8, 70.0);
        a.hunt_lost(2, 30.0);
        a.hunt_lost(3, 90.0);
        let h = a.hunted[&9];
        assert!(!h.caught && h.killed == 70.0 && h.lost == 30.0, "{h:?}");
        a.last_hit.insert(9, 1);
        a.hunt_killed(9, 50.0);
        assert!(a.hunted[&9].caught);
    }

    /// A post is told the first building whole and the rest at what raiders have razed; the opposite: raiders that raze all
    #[test]
    fn a_post_saves_what_raiders_do_raze() {
        // v1a193: raiders told to raze far more than they did; the base razed for real (rs071: 4,806 metal) counts whole
        let mut idle = super::Razes::default();
        assert_eq!(idle.post_save(0, 200.0, 5000.0), 5000.0, "the first raider counts in full");
        for id in 0..50 {
            idle.tell(id, 0, 5000.0, 600.0);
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
        assert_eq!(idle.share(0, 1000.0), 1.0);
        let mut real = super::Razes::default();
        for id in 0..20 {
            idle.tell(id, 0, 1000.0, 100.0);
            real.tell(id, 0, 1000.0, 100.0);
            real.razed(id, 1000.0);
        }
        idle.razed(3, 500.0);
        // one never told of is no part of it
        idle.razed(99, 50_000.0);
        assert!(idle.share(3000, 1000.0) < 0.1, "{}", idle.share(3000, 1000.0));
        assert_eq!(real.share(3000, 1000.0), 1.0);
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
        let hunt = [7.0, 55.0, 0.0, 0.0, -1.0];
        assert_eq!(a.calls(), [hunt, [8.0, 66.0, 1352.0, 4264.0, 1500.0], [9.0, 66.0, 1352.0, 4264.0, 1500.0]].concat());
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
            let (s, l) = at_share(saved, 0.0, fight, away, (0.14, 0.14, 0.14));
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

    // The failure it holds off (v1a162): T3's body sent to the bottom base at 15:33 was turned to the far north at 15:43
    #[test]
    fn a_body_ends_its_walk_to_a_front() {
        let at = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let (bottom, north) = (at(2648.0, 6728.0), at(2680.0, 632.0));
        let from = at(3200.0, 2400.0);
        let go = |to, at, met: (f32, f32), pays| kept_front(to, at, 400.0, &[(bottom, met.0), (north, met.1)], 1, |_| pays);
        assert_eq!(go(Some(bottom), from, (3000.0, 1000.0), true), 0);
        // the line's stretch is worked out again a little beside where it was
        assert_eq!(go(Some(at(2632.0, 6700.0)), from, (3000.0, 1000.0), true), 0);
        // the opposite cases: more of theirs comes elsewhere, it no longer pays, it is there already, it is no front any
        // more, and one sent nowhere
        assert_eq!(go(Some(bottom), from, (1000.0, 3000.0), true), 1);
        assert_eq!(go(Some(bottom), from, (3000.0, 1000.0), false), 1);
        assert_eq!(go(Some(bottom), at(2700.0, 6500.0), (3000.0, 1000.0), true), 1);
        assert_eq!(go(Some(at(700.0, 2900.0)), from, (3000.0, 1000.0), true), 1);
        assert_eq!(go(None, from, (3000.0, 1000.0), true), 1);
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

    /// v1a165: their army is held in part by our allies'. The opposite cases: alone (a 1v1, allies fallen) all of it is
    /// ours to face, and an army far larger than our allies' still comes nearly whole
    #[test]
    fn our_allies_hold_their_part_of_their_army() {
        let f = |s: f32| Force { dps: s, hp: s };
        assert_eq!(unheld(f(100.0), &f(0.0)).strength(), 100.0, "no allies");
        assert!((unheld(f(100.0), &f(80.0)).strength() - 60.0).abs() < 0.1, "the square law's survivors");
        assert_eq!(unheld(f(100.0), &f(120.0)).strength(), 0.0, "allies stronger than what is left of them");
        assert!(unheld(f(100.0), &f(20.0)).strength() > 97.0, "small allies hold next to nothing");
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
mod gather_tests {
    use super::{disc_within, gathers};

    /// v1a164 32:07: a walk of 139 s to the Geothermal Powerplant, known of from its start; a Grunt (81 a second, reach
    /// 215) 3,000 away does not guard it, one 700 away does: it is there before we can turn back
    #[test]
    fn an_army_across_the_map_does_not_guard_a_corner() {
        let near = 215.0 + 81.0 * gathers(139.0, 0.0, 10.0);
        assert_eq!(disc_within(3000.0, 0.0, near), 0.0);
        assert_eq!(disc_within(700.0, 0.0, near), 1.0);
    }

    /// the opposite cases: a long fight over the target lets their army come in all the while it lasts, and a walk they
    /// know nothing of until its end gives them only the fight
    #[test]
    fn a_long_siege_draws_their_army() {
        assert!(gathers(139.0, 0.0, 60.0) > gathers(139.0, 0.0, 10.0) + 49.0);
        assert_eq!(gathers(20.0, 20.0, 5.0), 5.0);
        assert_eq!(gathers(4.0, 0.0, 5.0), 9.0);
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
