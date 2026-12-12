//! The engine, made safe: one `Game` per AI instance wraps the callback table. Every query the brain makes goes
//! through here; nothing above this file touches a raw pointer.
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_float, c_int, c_void};

use crate::ffi::callback::SSkirmishAICallback;
use crate::ffi::commands::*;

/// Call one engine function: `cb!(g, Name, args...)`. A missing entry is an engine/interface mismatch, a bug worth
/// a panic (caught at the event boundary and logged).
#[macro_export]
macro_rules! cb {
    ($g:expr, $f:ident $(, $a:expr)*) => {
        unsafe { ($g.cb.$f.expect(stringify!($f)))($g.id $(, $a)*) }
    };
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }
    pub fn d2(&self, o: &Vec3) -> f32 {
        ((self.x - o.x).powi(2) + (self.z - o.z).powi(2)).sqrt()
    }
    pub fn add(&self, o: &Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(&self, o: &Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(&self, k: f32) -> Vec3 {
        Vec3::new(self.x * k, self.y * k, self.z * k)
    }
    pub fn len2(&self) -> f32 {
        (self.x * self.x + self.z * self.z).sqrt()
    }
    /// The point `t` of the way from self to o (2D, height kept from self).
    pub fn lerp(&self, o: &Vec3, t: f32) -> Vec3 {
        Vec3::new(
            self.x + (o.x - self.x) * t,
            self.y,
            self.z + (o.z - self.z) * t,
        )
    }
    fn arr(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
    fn of(a: [f32; 3]) -> Vec3 {
        Vec3::new(a[0], a[1], a[2])
    }
}

pub(crate) fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// Order modifiers (AISCommands.h).
pub const OPT_SHIFT: i16 = UNIT_COMMAND_OPTION_SHIFT_KEY as i16;
pub const OPT_ALT: i16 = UNIT_COMMAND_OPTION_ALT_KEY as i16;
pub const OPT_CTRL: i16 = UNIT_COMMAND_OPTION_CONTROL_KEY as i16;
/// The owner's hard gate on orders (2026-12-11, "more than 10 commands per minute ... end the game instatnly"): at most
/// `CHURN_N` orders to one unit within `CHURN_FRAMES` (a game minute at 30 frames a second); the owner's number, a gate,
/// not a decision (AUDIT.md)
pub const CHURN_N: usize = 10;
pub const CHURN_FRAMES: i32 = 60 * 30;
/// Game command ids (engine Sim/Units/CommandAI/Command.h and BAR's gadgets).
pub const CMD_MOVE: i32 = 10;
pub const CMD_FIGHT: i32 = 16;
pub const CMD_ATTACK: i32 = 20;
/// engine command ids (Sim/Units/CommandAI/Command.h)
pub const CMD_GUARD: i32 = 25;
pub const CMD_REPAIR: i32 = 40;
/// Recoil `CMD_RECLAIM`
pub const CMD_RECLAIM: i32 = 90;
pub const CMD_STOCKPILE: i32 = 100;
pub const CMD_MANUALFIRE: i32 = 105;
pub const CMD_TRAJECTORY: i32 = 120;
pub const CMD_UNIT_SET_TARGET: i32 = 34923;
pub const CMD_WANT_CLOAK: i32 = 37382;
pub const CMD_BAR_PRIORITY: i32 = 34571;
/// "No time-out" as the engine reads it (AISCommands.h: timeOut = INT_MAX).
const NO_TIMEOUT: c_int = c_int::MAX;

/// The team's income and pull move every 15 frames, as measured: gate16's tape, 450 changes of `Economy_getIncome`, 167
/// at frame%30 == 1 and 283 at 15. Recoil's source reads 30 (GlobalConstants.h `TEAM_SLOWUPDATE_RATE`, TeamHandler.cpp
/// `GameFrame`), but kept for 30 the replay left the game at 1:00 (`mInc` 4.3 against 3.1): the engine BAR runs is not
/// ref/recoil's here, so the tape decides (rs275, `team_seen`)
pub const TEAM_UPDATE: i32 = 15;

pub struct Game {
    pub id: c_int,
    pub cb: &'static SSkirmishAICallback,
    pub team: c_int,
    pub ally: c_int,
    /// a game with allies: each line of ours ends with ` @t<team>`, as the engine's prefix names no team and two of us
    /// log into one infolog (v2a01: swing.py read team 0, check_game team 1, vs_winners both); split after the game by
    /// `tools/swing.py` (`split_log`) into `infolog.txt` (team 0) and `infolog_t<k>.txt`, as the in-memory game writes them
    pub log_team: bool,
    pub res_m: c_int,
    pub res_e: c_int,
    pub frame: i32,
    ids: Vec<c_int>,
    /// `can_build_at`'s answers, kept until the ground near the site changes (`forget_sites`): bounded by the sites
    /// the map has. Asked again for every metal spot of every lab site and builder, 619k callbacks a game minute (rs264
    /// decide 12:00: 623 ms in the replay alone)
    build_seen: std::cell::RefCell<crate::det::HashMap<(c_int, u32, u32, i32), bool>>,
    /// the wind as the engine reports it (`Map_getCurWind`, what a player reads on screen): (frame read, strength now,
    /// sum of the readings, readings). Moving state, read once an update (the first `wind_now` of a frame); bounded
    wind_seen: std::cell::Cell<(i32, f32, f64, u32)>,
    /// the horizon the brain plans over (`Brain::horizon`, seconds), recorded when it is computed: how far `wind_ahead`
    /// looks. 0 until the first plan
    pub wind_h: std::cell::Cell<f32>,
    /// the engine's wind walk as a chain over the wind's length (`wind_chain`), built once from the map's min and max
    wind_walk: std::sync::OnceLock<WindChain>,
    /// `wind_ahead`'s last answer: (length bin now, steps ahead, generator cap bits, answer); asked again only when one
    /// of them moved (the wind crosses a bin every few seconds, the horizon moves with what we own)
    wind_fc: std::cell::Cell<(usize, usize, u32, f32)>,
    /// `find_build_site`'s answers, kept the same way: a site search was asked again for the site it had found 442 times
    /// in 632 (vfy279 replayed, `Map_findClosestBuildSite@order`)
    site_seen: std::cell::RefCell<crate::det::HashMap<(c_int, u32, u32, u32, i32, i32), Option<Vec3>>>,
    /// The map's facts, fixed for the game: read once on first use. Asked of the engine at every use, the extractor
    /// radius alone was 3.3M callbacks a game minute in the extractor pick and the winds and tides 0.6M (rs274 21:00,
    /// `q:Map_getExtractorRadius@mex`)
    facts: std::cell::OnceCell<MapFacts>,
    /// the converter level (`mm_level`), read once
    mm_level: std::cell::OnceCell<f32>,
    /// the heightmap's vertices, read once (`corners`)
    corners: std::cell::RefCell<Option<Vec<f32>>>,
    /// the metal layer, read once (`metal_layer`)
    metal: std::cell::OnceCell<std::rc::Rc<crate::metal::Layer>>,
    /// The team's economy readings this frame, by reading and resource: the engine moves them only as the sim steps.
    /// Asked again by every job's value, the tower job alone read the income 122k times a game minute (rs274 21:00,
    /// `q:Economy_getIncome@tower.raid`)
    econ_seen: std::cell::RefCell<(i32, crate::det::HashMap<(u8, c_int), f32>)>,
    /// The team's income and pull, kept for the engine's team update: they move only when it runs, every
    /// `TEAM_UPDATE` frames (rs275 to the end: Economy_getPull's 2,548 changes all at the frame after a 15th, Economy_
    /// getIncome's 2,818 all but 7; the usage is the same engine field's kin, `resPrevExpense`; the stores are read each update)
    team_seen: std::cell::RefCell<(i32, crate::det::HashMap<(u8, c_int), f32>)>,
    /// The team's stores by resource, until our units change (`storage`)
    storage_seen: std::cell::RefCell<crate::det::HashMap<c_int, f32>>,
    /// A unit's moving state this frame (velocity, build progress, the last shot): it changes only when the sim steps, so
    /// it is read once a frame and kept for the frame (let go at the next frame or event). Read anew at each ask, one
    /// update asked the same unit's again (rs275 replayed, 21:00: `Unit_getBuildProgress@mex` 30,783 of 30,799 and
    /// `Unit_Weapon_getReloadFrame` 24,099 of 24,148 asked again for the answer they had). Bounded by the units in use
    moving_seen: std::cell::RefCell<(i32, crate::det::HashMap<(u8, c_int), Vec3>)>,
    /// A unit's facts for its life, read once: a building's facing, its weapons and their reload times; let go when it
    /// dies or changes hands (`forget_unit`). Asked at every look, the facing was 76k callbacks a game minute and the
    /// weapons 7k (rs266 replayed, 30:00 and 20:00: `Unit_getBuildingFacing@lab.site` 40836 of 40836 the same answer)
    unit_seen: std::cell::RefCell<crate::det::HashMap<c_int, UnitFacts>>,
    /// can a def move (`UnitDef_isAbleToMove`): a def fact, read once
    /// (`Defs::load` reads it through here: read there and kept here apart, each unit def was asked twice, the second time
    /// at its first unit's creation; gate06 replayed: `UnitDef_isAbleToMove@ev.created` 23 of 23)
    def_moves: std::cell::RefCell<crate::det::HashMap<c_int, bool>>,
    /// Our units' order queues, read once an event: a queue moves only as the sim steps or as we order, and an order
    /// lets them all go (`command`). Read again by every look at a builder, 24k-40k a game minute, 99.9% the same
    /// (rs266 replayed, 30:00: `Unit_getCurrentCommands@cv.head` 39912 of 39914)
    orders_seen: std::cell::RefCell<crate::det::HashMap<c_int, Vec<(i32, Vec<f32>)>>>,
    /// the engine has told a finished order (`EVENT_COMMAND_FINISHED`): from then on a kept queue goes only with its unit's
    /// own events. Read again at every event of the game, 85,903 of 86,480 queue questions a game minute were the answer
    /// already had (rs275 replayed, 23:00: `Unit_getCurrentCommands`, `Unit_CurrentCommand_getId/getParams`)
    orders_told: std::cell::Cell<bool>,
    /// Units with an order sent and not yet in their queue, with the queue before it (when it was read): the order reaches
    /// the queue some frames on (30-42, e2e001 and rs275 `[ANV-DELAY]`) and no event tells it, so their queue is read again
    /// each update until it holds the order (a build: its def's order), or, for another order, until it differs from the
    /// one before; or an event of the unit tells it. A build waits for its own order: the queue changed by the build before
    /// it ending read as the new one arrived (e2e002 f=6391-6434, held the frame after its resend). Kept until the next event, the
    /// queue read in the frame of the order stood as the order's: every build order read as lost and resent, and the
    /// slowest order rose 2 frames with each (e2e001: 21 resends in 6 minutes, `the slowest order took` 30 to 63; rs275,
    /// read again at every update: 2 in 34)
    orders_sent: std::cell::RefCell<crate::det::HashMap<c_int, (Option<Vec<(i32, Vec<f32>)>>, Option<i32>)>>,
    /// The frames of each unit's last `CHURN_N` orders (`order`), dropped with the unit (`forget_unit`)
    order_frames: std::cell::RefCell<crate::det::HashMap<c_int, std::collections::VecDeque<i32>>>,
    /// Orders over the churn gate (`order`): any one ends the game
    pub churn: std::cell::Cell<u32>,
    /// The frame each wait in `orders_sent` began, and the slowest an order has taken to arrive (the Brain's
    /// `order_delay`, measured): an order other than a build whose queue has not changed once it is older than that
    /// arrived as the queue it replaced (a move resent to the place it had) or was lost, and reading the queue again
    /// tells neither. Waited for until an event, it was read at every update (gate06 replayed, 16:00:
    /// `Unit_getCurrentCommands@update` 3,325 of 3,397 the answer it had)
    sent_at: std::cell::RefCell<crate::det::HashMap<c_int, i32>>,
    /// The frame of the last order sent to each unit of ours, kept while it lives (`order_came_after`)
    last_sent: std::cell::RefCell<crate::det::HashMap<c_int, i32>>,
    /// orders given to units since the rate line last took them (`[ANV-RATE] orders=`)
    orders_n: std::cell::Cell<u32>,
    /// the same orders by the part that gave them (`tape::scope`), for `[ANV-RATE] orders_by=`
    orders_by: std::cell::RefCell<std::collections::BTreeMap<&'static str, u32>>,
    pub order_delay: std::cell::Cell<i32>,
    /// A queue's length alone, for a unit whose orders were not read (`unit_order_count`), let go with them. Asked anew at
    /// each look at a builder's head, 11,340 of 11,344 a game minute were the answer already had (rs275 replayed with the
    /// finished orders told, 23:00: `Unit_getCurrentCommands@cv.head`)
    count_seen: std::cell::RefCell<crate::det::HashMap<c_int, i32>>,
    /// A unit born in a lab and not yet ordered out: the lab's yard (centre, half width, half depth) and the point
    /// past its exit (`born_in`, `leave`). Bounded by the units alive: taken at the unit's first order, or at its death
    pads: std::cell::RefCell<crate::det::HashMap<c_int, (Vec3, f32, f32, Vec3)>>,
    /// The last full read of a queue waited for (`orders_sent`), let go at the update: the engine tells every change of a
    /// queue but our order's arrival (`orders_told`), and that changes its length (appended: one more; replacing: one), so
    /// the next update asks the length alone and reads it whole only when the length moved, or the queue held one order
    /// (replaced by one, its length stays). Read whole at every update of the wait, the commander's 31 orders were asked
    /// 62 questions a frame for 330 frames (gate14 replayed, 30:00: `Unit_CurrentCommand_getId@update` 9,024 of 9,024 the
    /// answer it had, over 330 queue reads)
    orders_last: std::cell::RefCell<crate::det::HashMap<c_int, Vec<(i32, Vec<f32>)>>>,
    /// A feature def's facts, fixed for the game: (metal, energy, reclaim time). Asked at every look at a wreck
    /// (vfy279 replayed, 2:00: `FeatureDef_getContainedResource` 320 of 324 the same)
    fdef_seen: std::cell::RefCell<crate::det::HashMap<c_int, (f32, f32, f32)>>,
    /// A feature def's contained resource, by (def, resource): `Defs::load` reads a wreck's metal through here, and a
    /// wreck looked at later takes it from here (gate06 replayed: `FeatureDef_getContainedResource` 23 of 64 asked again,
    /// once at load and once at the first look)
    fres_seen: std::cell::RefCell<crate::det::HashMap<(c_int, c_int), f32>>,
    /// Each feature's facts while it lasts (`FeatFacts`): its def and place never change, its reclaim share only falls.
    /// Cleared at every update before, so every builder's pick asked every rock in reach again: 40,000-100,000 a minute of
    /// `Feature_getReclaimLeft`, `getDef`, `getPosition`, a third to three quarters of all questions, while over the game
    /// 0 of 2,925 defs changed, positions only in height (craters), 806 shares (rs278 tape_0, all 16 minutes)
    feature_seen: std::cell::RefCell<crate::det::HashMap<c_int, FeatFacts>>,
    /// per feature def: does it block the ground (`feature_def_blocking`)
    feature_blocking: std::cell::RefCell<crate::det::HashMap<c_int, bool>>,
}

/// A feature as last read: def, place, the share left to reclaim (and the frame it was read), what it raises into.
#[derive(Clone, Copy)]
pub struct FeatFacts {
    pub def: c_int,
    pub pos: Vec3,
    pub left: f32,
    pub left_frame: i32,
    pub rez: Option<c_int>,
}


#[derive(Default, Clone)]
struct UnitFacts {
    facing: Option<i32>,
    /// what it is and whose: changed only by its death or a change of hands, which the engine tells
    /// (`EVENT_UNIT_DESTROYED`, `EVENT_ENEMY_DESTROYED`, `EVENT_UNIT_GIVEN`, `EVENT_UNIT_CAPTURED`: `forget_unit`)
    def: Option<i32>,
    team: Option<i32>,
    /// each weapon's reload time (frames)
    reload: Option<Vec<i32>>,
    /// The last shot read and the first frame any weapon of it is reloaded: no weapon fires before it is reloaded, so the
    /// last shot holds until then. Read at every micro look, 13,570 of 13,600 a game minute were the answer had (rs275
    /// replayed, 23:00, `Unit_Weapon_getReloadFrame`)
    shot: Option<(i32, i32)>,
    /// the engine tells each shot of it (EVENT_WEAPON_FIRED) under the order it holds: the engine raises the event for
    /// every salvo while the unit runs an attack order (Recoil `CCommandAI::WeaponFired`: `inCommand == CMD_ATTACK`,
    /// called from `CWeapon::Update` at each salvo), and one told proves it runs one. Its last shot is then the last told,
    /// with no reload question, until the order changes (`Game::command`, `forget_orders`)
    fire_told: bool,
    /// a changing fact settled until the engine tells it changed (`settled`), by `moving`'s kind: 0 velocity, 1 build
    /// progress, 2 being built, 3 place, 4 health, 5 last shot (read once an update, never settled)
    settled: [Option<Vec3>; 6],
    /// its most health (`Unit_getMaxHealth`): grows only with the experience its hits earn, so let go at each hit it
    /// lands (`forget_hp`)
    max_hp: Option<f32>,
    /// ordered reclaimed by us: its health falls with no hit event, so it is never settled again (till it dies)
    reclaimed: bool,
    /// the frame the engine last told its queue changed (`forget_orders`: an order done, the unit idle): its next order
    /// can set it walking with no word from us (`still_since`)
    told: i32,
}

#[derive(Clone, Copy)]
struct MapFacts {
    size: (f32, f32),
    wind: (f32, f32),
    tidal: f32,
    gravity: f32,
    extractor_radius: f32,
}

impl Game {
    pub fn new(id: c_int, cb: &'static SSkirmishAICallback) -> Game {
        let mut g = Game {
            id,
            cb,
            team: 0,
            ally: 0,
            log_team: false,
            res_m: 0,
            res_e: 1,
            frame: 0,
            ids: vec![0; 32768],
            build_seen: Default::default(),
            wind_seen: std::cell::Cell::new((-1, 0.0, 0.0, 0)),
            wind_h: std::cell::Cell::new(0.0),
            wind_walk: std::sync::OnceLock::new(),
            wind_fc: std::cell::Cell::new((usize::MAX, 0, 0, 0.0)),
            facts: Default::default(),
            corners: Default::default(),
            metal: Default::default(),
            site_seen: Default::default(),
            econ_seen: Default::default(),
            team_seen: Default::default(),
            storage_seen: Default::default(),
            moving_seen: Default::default(),
            unit_seen: Default::default(),
            def_moves: Default::default(),
            orders_seen: Default::default(),
            count_seen: Default::default(),
            pads: Default::default(),
            orders_last: Default::default(),
            mm_level: Default::default(),
            orders_told: Default::default(),
            orders_sent: Default::default(),
            order_frames: Default::default(),
            churn: Default::default(),
            sent_at: Default::default(),
            last_sent: Default::default(),
            orders_n: Default::default(),
            orders_by: Default::default(),
            order_delay: Default::default(),
            fdef_seen: Default::default(),
            fres_seen: Default::default(),
            feature_seen: Default::default(),
            feature_blocking: Default::default(),
        };
        g.team = cb!(g, Game_getMyTeam);
        g.ally = cb!(g, Game_getMyAllyTeam);
        let m = CString::new("Metal").unwrap();
        let e = CString::new("Energy").unwrap();
        g.res_m = cb!(g, getResourceByName, m.as_ptr());
        g.res_e = cb!(g, getResourceByName, e.as_ptr());
        g
    }

    pub fn log(&self, msg: &str) {
        // the tools read "[f=NNNNNN]" from the engine's own prefix; the message itself keeps the [ANV-*] tags
        let s = if self.log_team { format!("{msg} @t{}", self.team) } else { msg.to_string() };
        let s = CString::new(s.replace('\0', " ")).unwrap_or_default();
        cb!(self, Log_log, s.as_ptr());
    }

    pub fn say(&self, msg: &str) {
        let s = CString::new(msg).unwrap_or_default();
        let mut c = SSendTextMessageCommand {
            text: s.as_ptr(),
            zone: 0,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_SEND_TEXT_MESSAGE, &mut c);
    }

    /// The orders given to units since the last call (`[ANV-RATE] orders=`), and the count begun again
    pub fn orders_take(&self) -> u32 {
        self.orders_n.replace(0)
    }

    /// The orders by the part that gave them since the last call, most first (`[ANV-RATE] orders_by=`)
    pub fn orders_by_take(&self) -> Vec<(&'static str, u32)> {
        let mut v: Vec<_> = std::mem::take(&mut *self.orders_by.borrow_mut()).into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        v
    }

    pub fn command<T>(&self, to: c_int, topic: c_int, data: &mut T) -> c_int {
        // every order a unit is given is one decision carried to the engine: counted for `[ANV-RATE] orders=`, the
        // decisions against the observations (owner, 2026-12-10: "1 DECISION FOR EVERY 50 OBSERVATIONS ... NEVER MORE
        // THAN 1 DECISION PER ONE OBSERVATION")
        if (COMMAND_UNIT_BUILD..=COMMAND_UNIT_CUSTOM).contains(&topic) || topic == COMMAND_UNIT_RECLAIM_FEATURE {
            self.orders_n.set(self.orders_n.get() + 1);
            *self.orders_by.borrow_mut().entry(crate::tape::scope()).or_insert(0) += 1;
        }
        // an order changes one unit's queue: only that unit's kept queue goes. Every unit command's struct starts with the
        // unit's id (src/ffi/commands.rs, `S*UnitCommand`); the unit topics are 35..=78 and 82 (79-81: cheats, trace,
        // pause). Cleared for all on every order, the queues of every builder were asked again after each order given
        // (rs275 replayed, 23:00: `Unit_getCurrentCommands` 27,470 of 28,228 asked again for the answer they had)
        // A state (fire, move, on/off, repeat, trajectory, repair level, idle mode, speed, base) and BAR's queue-less
        // customs (set-target, cloak, build priority, stockpile) leave the queue as it was: waited for as a change, the
        // queue of every unit aimed was read again at every update for good (gate02 replayed, minute 17:
        // `Unit_getCurrentCommands@update` 9,872 of 9,906 the answer it had)
        let state = matches!(
            topic,
            COMMAND_UNIT_SET_FIRE_STATE
                | COMMAND_UNIT_SET_MOVE_STATE
                | COMMAND_UNIT_SET_BASE
                | COMMAND_UNIT_SET_WANTED_MAX_SPEED
                | COMMAND_UNIT_SET_ON_OFF
                | COMMAND_UNIT_SET_REPEAT
                | COMMAND_UNIT_SET_TRAJECTORY
                | COMMAND_UNIT_SET_AUTO_REPAIR_LEVEL
                | COMMAND_UNIT_SET_IDLE_MODE
        ) || (topic == COMMAND_UNIT_CUSTOM
            && matches!(
                unsafe { (*(data as *mut T as *const SCustomUnitCommand)).cmdId },
                CMD_UNIT_SET_TARGET | CMD_WANT_CLOAK | CMD_BAR_PRIORITY | CMD_STOCKPILE | CMD_TRAJECTORY
            ));
        if !state && ((COMMAND_UNIT_BUILD..=COMMAND_UNIT_CUSTOM).contains(&topic) || topic == COMMAND_UNIT_RECLAIM_FEATURE) {
            let u = unsafe { *(data as *mut T as *const c_int) };
            self.orders_last.borrow_mut().remove(&u);
            if let Some(f) = self.unit_seen.borrow_mut().get_mut(&u) {
                f.fire_told = false;
            }
            let mut before = self.orders_seen.borrow_mut().remove(&u);
            // a queue known only by its length stands as that many unknown orders: a move sent on a count read (the army's
            // rejoin) kept no queue before, so nothing ever ended its wait and its count was read again at every update of
            // the walk (gate03 replayed, 18:00: `Unit_getCurrentCommands@army.rejoin` 2,350 of 2,657 the answer it had)
            if let Some(n) = self.count_seen.borrow_mut().remove(&u) {
                before = before.or_else(|| Some(vec![(i32::MIN, Vec::new()); n.max(0) as usize]));
            }
            // a build is told by its own order in the queue (`-def`, the engine's id of a build order)
            let want = (topic == COMMAND_UNIT_BUILD)
                .then(|| -unsafe { (*(data as *mut T as *const SBuildUnitCommand)).toBuildUnitDefId });
            // the first order's queue before stands for a second one sent before the first arrived; the latest build is
            // waited for, and a move or leave order after it does not end the wait (e2e002 f=6181-6434: an `[ANV-SAFE] leave`
            // sent while a build was on its way, the queue's change by it read as the build arrived)
            let mut sent = self.orders_sent.borrow_mut();
            let e = sent.entry(u).or_insert((before, None));
            self.sent_at.borrow_mut().insert(u, self.frame);
            self.last_sent.borrow_mut().insert(u, self.frame);
            if want.is_some() {
                e.1 = want;
            }
        }
        cb!(
            self,
            Engine_handleCommand,
            to,
            -1,
            topic,
            data as *mut T as *mut c_void
        )
    }

    /// An order to the engine, its content named (`what`) for the replay's order trail (`tape::note_order`)
    #[track_caller]
    fn order<T>(&self, u: c_int, topic: c_int, data: &mut T, what: impl FnOnce() -> String) -> c_int {
        // the line of the Brain that gave it (`#[track_caller]` through every order of Game): an order flood names its
        // sender's line, not only its part (gate, 15:00: 584 moves of `army.tick` from ten call sites)
        let at = std::panic::Location::caller();
        // given for an event and inside the one decision round (`cause`; owner, 2026-12-12, hard rules)
        crate::cause::check_order(crate::tape::scope());
        // at most `CHURN_N` orders to one unit in a game minute, a hard gate (owner, 2026-12-11: "add a gate that will
        // slap you over fingers when you add more than 10 commands per minute - make it end the game instatnly, hard
        // gate"). v1a52 20:14-22:48: our fighters took 16.6 orders a minute each, a new place about every second (median
        // 32 frames apart, 90% of them over 100 away from the last), and died beside 3x their armed metal; a 1v1 winner's
        // units took 2.9 a minute (deep capture `d_cmd`, ea25036b77 15:00-25:00). Each unit keeps the frames of its last
        // orders, no more than the gate reads; one over the gate inside a minute is logged `[ANV-CHURN]` and counted in
        // `churn`, which ends a sim (`examples/play.rs`) and a real game (`tools/stop_gates.py` churn). A lab's unit queue
        // (`produce`, u = -1) is production, not an order a unit must follow, and is not counted
        if u >= 0 {
            let mut m = self.order_frames.borrow_mut();
            let q = m.entry(u).or_default();
            q.push_back(self.frame);
            if q.len() > CHURN_N {
                let first = q.pop_front().unwrap_or(self.frame);
                if self.frame - first < CHURN_FRAMES {
                    self.churn.set(self.churn.get() + 1);
                    let line = format!(
                        "[ANV-CHURN] f={} u={u} {} orders in {} frames, the last {topic} {} ~{}:{}",
                        self.frame,
                        CHURN_N + 1,
                        self.frame - first,
                        what(),
                        at.file().rsplit(['/', '\\']).next().unwrap_or(""),
                        at.line()
                    );
                    self.log(&line);
                    crate::tape::note_order(self.id, || line.clone());
                    return self.command(COMMAND_TO_ID_ENGINE, topic, data);
                }
            }
        }
        crate::tape::note_order(self.id, || format!("{topic} {} ~{}:{}", what(), at.file().rsplit(['/', '\\']).next().unwrap_or(""), at.line()));
        self.command(COMMAND_TO_ID_ENGINE, topic, data)
    }

    fn list(&mut self, mut f: impl FnMut(&Game, *mut c_int, c_int) -> c_int) -> Vec<c_int> {
        let mut ids = std::mem::take(&mut self.ids);
        let n = f(self, ids.as_mut_ptr(), ids.len() as c_int).max(0) as usize;
        let out = ids[..n.min(ids.len())].to_vec();
        self.ids = ids;
        out
    }

    // ---- units -------------------------------------------------------------------------------------------------
    pub fn team_units(&mut self) -> Vec<c_int> {
        self.list(|g, p, n| cb!(g, getTeamUnits, p, n))
    }
    /// Our units and our allies' (`getFriendlyUnits`: every unit of our ally team, as a player sees an ally's base on
    /// screen); asked only in a game with allies (`Setup::team_ally`)
    pub fn friendly_units(&mut self) -> Vec<c_int> {
        self.list(|g, p, n| cb!(g, getFriendlyUnits, p, n))
    }
    /// Every enemy unit in our LOS or radar (the engine's own answer: what a player sees on screen).
    pub fn enemies_seen(&mut self) -> Vec<c_int> {
        self.list(|g, p, n| cb!(g, getEnemyUnitsInRadarAndLos, p, n))
    }
    /// Enemies in LOS only.
    pub fn enemies_los(&mut self) -> Vec<c_int> {
        self.list(|g, p, n| cb!(g, getEnemyUnits, p, n))
    }
    /// The features in a circle (the engine's cylinder: every feature whose middle lies within r is in it), of those in
    /// our sight only (`CAICallback::GetFeatures`: `IsInLosForAllyTeam`). A kept one the answer leaves out stays kept, as a
    /// player remembers a wreck: the engine's sight is a grid shaded by the ground, and one let go when missing where a
    /// unit's sight radius reached it (`sees`) went in and out of the answer and was read anew each time it came back
    /// (gate11 replayed, 23:00: 551 let go and 574 read again, `Feature_getDef@reclaim_best` 527 of 574 the answer it had,
    /// one wreck 16 times; gate06, read anew for its absence alone out of sight: 1,002 of 1,081). Only the ids in an answer
    /// are weighed, so a gone one kept is never offered; its id given to another feature is told when it is weighed
    /// (`feature_left`: more share, or another place). Bounded by the engine's feature ids, which it gives out again
    pub fn features_in(&mut self, p: Vec3, r: f32, _sees: impl Fn(Vec3) -> bool) -> Vec<c_int> {
        let mut a = p.arr();
        self.list(move |g, ids, n| cb!(g, getFeaturesIn, a.as_mut_ptr(), r, false, ids, n))
    }
    /// What a unit is: read once while it lives (`UnitFacts`). Asked at every event that named it, 1,768 of 1,799 a game
    /// minute were the answer already had (rs275 replayed, 23:00, `Unit_getDef`); a unit not yet known (-1) is asked again
    pub fn unit_def(&self, u: c_int) -> c_int {
        if let Some(d) = self.unit_seen.borrow().get(&u).and_then(|f| f.def) {
            return d;
        }
        let d = self.unit_def_now(u);
        if d >= 0 {
            self.unit_seen.borrow_mut().entry(u).or_default().def = Some(d);
        }
        d
    }
    /// The engine asked now: whether the unit still exists, for a loss no event told (`World::refresh`, `[ANV-GONE]`)
    pub fn unit_def_now(&self, u: c_int) -> c_int {
        cb!(self, Unit_getDef, u)
    }
    /// Whose a unit is: read once while it lives, as its def (1,482 of 1,493 asked again, rs275 23:00 `Unit_getTeam`).
    /// None readable (-1: an enemy out of sight, or an id that died unseen) is kept too: it is not ours, and an id becoming
    /// ours is told (`forget_unit` at its creation, gift or capture). Asked again while -1, an id held after its unit died
    /// was asked at every update for good (gate11 replayed, 23:00: `Unit_getTeam@w.refresh` 853 of 858 the answer it had,
    /// each id 119 times a minute, from `stands`). Readers of an enemy's team ask it now (`unit_team_now`)
    pub fn unit_team(&self, u: c_int) -> c_int {
        if let Some(t) = self.unit_seen.borrow().get(&u).and_then(|f| f.team) {
            return t;
        }
        let t = self.unit_team_now(u);
        self.unit_seen.borrow_mut().entry(u).or_default().team = Some(t);
        t
    }
    /// The engine asked now: a capture under way, which may change hands with no event (`World::refresh`)
    pub fn unit_team_now(&self, u: c_int) -> c_int {
        cb!(self, Unit_getTeam, u)
    }
    pub fn unit_pos(&self, u: c_int) -> Vec3 {
        let v = self.moving(3, u, || {
            let mut a = [0f32; 3];
            cb!(self, Unit_getPos, u, a.as_mut_ptr());
            Vec3::of(a)
        });
        if self.stands(u) {
            self.settle(3, u, v);
        }
        v
    }
    /// One of ours that can't move: its place and velocity never change (an enemy's read place on radar carries the
    /// radar's drifting error, so only ours). Its def's mobility is a def fact, read once
    fn stands(&self, u: c_int) -> bool {
        if self.unit_team(u) != self.team {
            return false;
        }
        let d = self.unit_def(u);
        if d < 0 {
            return false;
        }
        !self.def_can_move(d)
    }
    /// can a def move (`UnitDef_isAbleToMove`), read once for the game (`def_moves`)
    pub fn def_can_move(&self, d: c_int) -> bool {
        if let Some(&m) = self.def_moves.borrow().get(&d) {
            return m;
        }
        let m = cb!(self, UnitDef_isAbleToMove, d);
        self.def_moves.borrow_mut().insert(d, m);
        m
    }
    /// a feature def's contained resource, read once for the game (`fres_seen`)
    pub fn fdef_res(&self, fd: c_int, res: c_int) -> f32 {
        if let Some(&v) = self.fres_seen.borrow().get(&(fd, res)) {
            return v;
        }
        let v = cb!(self, FeatureDef_getContainedResource, fd, res);
        if fd >= 0 {
            self.fres_seen.borrow_mut().insert((fd, res), v);
        }
        v
    }
    /// Keep a fact of a unit until the engine tells it changed: every reader of it then gets this answer with no
    /// question, whoever asks and however often. The one place a changing fact's reason to be asked again is kept
    /// (`moving`'s kinds; the reasons: `forget_unit`, `forget_hp`)
    fn settle(&self, kind: u8, u: c_int, v: Vec3) {
        self.unit_seen.borrow_mut().entry(u).or_default().settled[kind as usize] = Some(v);
    }
    /// A hit taken or landed: its health may have changed, and the most health of the one that landed it. Experience,
    /// which scales the most health and the health with it, goes to the attacker alone (Recoil `CUnit::DoDamage`:
    /// `attacker->AddExperience`), so the unit hit keeps its most health. Let go on both sides of every hit, it was
    /// asked again 222 of 302 times the answer it had (gate11 replayed, 23:00, `Unit_getMaxHealth@w.refresh`)
    pub fn forget_hp(&self, u: c_int, landed: bool) {
        if let Some(f) = self.unit_seen.borrow_mut().get_mut(&u) {
            f.settled[4] = None;
            if landed {
                f.max_hp = None;
            }
        }
    }
    /// A unit's moving state, kept for the frame (`moving_seen`), or until the engine tells it changed (`settle`)
    fn moving(&self, kind: u8, u: c_int, read: impl FnOnce() -> Vec3) -> Vec3 {
        if let Some(v) = self.unit_seen.borrow().get(&u).and_then(|f| f.settled[kind as usize]) {
            return v;
        }
        if let Some(v) = {
            let mut c = self.moving_seen.borrow_mut();
            if c.0 != self.frame {
                c.0 = self.frame;
                c.1.clear();
            }
            c.1.get(&(kind, u)).copied()
        } {
            return v;
        }
        let v = read();
        self.moving_seen.borrow_mut().1.insert((kind, u), v);
        v
    }
    pub fn unit_vel(&self, u: c_int) -> Vec3 {
        if self.stands(u) {
            self.settle(0, u, Vec3::default());
        }
        self.moving(0, u, || {
            let mut a = [0f32; 3];
            cb!(self, Unit_getVel, u, a.as_mut_ptr());
            Vec3::of(a)
        })
    }
    /// A unit at its most health keeps it until it is hit (`forget_hp`): healing stops at the most, and only a hit takes
    /// it down; the engine tells each one ours takes (`EVENT_UNIT_DAMAGED`) and each one we land (`EVENT_ENEMY_DAMAGED`;
    /// in a 1v1 nothing else hits theirs). Below its most it heals or is built or repaired with no event, so it is asked
    /// once a frame. Asked at every read, enemies' health was 447 of 1,713 the answer it had a game minute (sim q07, team
    /// 0, 18:00, `Unit_getHealth@w.refresh`)
    pub fn unit_health(&self, u: c_int) -> f32 {
        let h = self.moving(4, u, || Vec3 { x: cb!(self, Unit_getHealth, u), y: 0.0, z: 0.0 }).x;
        let reclaimed = self.unit_seen.borrow().get(&u).is_some_and(|f| f.reclaimed);
        if !reclaimed && h > 0.0 && h >= self.unit_max_health(u) {
            self.settle(4, u, Vec3 { x: h, y: 0.0, z: 0.0 });
        }
        h
    }
    /// The frame each weapon of a unit last fired: the frame it is reloaded again less its reload time (the engine's
    /// `reloadStatus`); only our own units' weapons are readable. Asked only of a unit the engine does not tell
    /// its shots: EVENT_WEAPON_FIRED comes for every salvo, but only under an attack order (`fire_told`)
    /// A shot the engine told (EVENT_WEAPON_FIRED): the unit fired now, and no weapon of it fires again before the
    /// soonest reload of its guns. Told only under an attack order (`fire_told`)
    pub fn weapon_fired(&self, u: c_int) {
        let mut seen = self.unit_seen.borrow_mut();
        let f = seen.entry(u).or_default();
        let soonest = f.reload.as_ref().and_then(|t| t.iter().copied().filter(|&t| t > 0).min()).unwrap_or(1);
        f.shot = Some((self.frame, self.frame + soonest));
        f.fire_told = true;
    }
    /// The last shot read of a unit, with no question: for a unit nothing could have come in reach of since
    pub fn unit_shot_kept(&self, u: c_int) -> Option<i32> {
        self.unit_seen.borrow().get(&u).and_then(|f| f.shot).map(|s| s.0)
    }
    pub fn unit_last_shot(&self, u: c_int) -> i32 {
        let known = self.unit_seen.borrow().get(&u).and_then(|f| f.reload.clone());
        let times = known.unwrap_or_else(|| {
            let n: c_int = cb!(self, Unit_getWeapons, u);
            let t: Vec<i32> = (0..n).map(|w| cb!(self, Unit_Weapon_getReloadTime, u, w)).collect();
            self.unit_seen.borrow_mut().entry(u).or_default().reload = Some(t.clone());
            t
        });
        if let Some((last, ready)) = self.unit_seen.borrow().get(&u).and_then(|f| f.shot) {
            if self.frame < ready {
                return last;
            }
        }
        // a weapon ready can fire at any update: read once an update (`moving_seen`), the frame kept as a float (exact
        // below 2^24, every frame a game reaches)
        if let Some((last, _)) = self.unit_seen.borrow().get(&u).filter(|f| f.fire_told).and_then(|f| f.shot) {
            return last;
        }
        let v = self.moving(5, u, || {
            let mut ready = i32::MAX;
            let last = times
                .iter()
                .enumerate()
                .map(|(w, &t)| {
                    let r: c_int = cb!(self, Unit_Weapon_getReloadFrame, u, w as c_int);
                    ready = ready.min(r);
                    if r < 0 {
                        i32::MIN
                    } else {
                        r - t
                    }
                })
                .max()
                .unwrap_or(i32::MIN);
            self.unit_seen.borrow_mut().entry(u).or_default().shot = Some((last, ready));
            Vec3 { x: last as f32, y: (last == i32::MIN) as i32 as f32, z: 0.0 }
        });
        if v.y > 0.0 {
            i32::MIN
        } else {
            v.x as i32
        }
    }
    /// The share of the unit an enemy has captured so far (0..1; at 1 it changes team)
    pub fn unit_capture_progress(&self, u: c_int) -> f32 {
        cb!(self, Unit_getCaptureProgress, u)
    }
    /// A weapon's range now (`CWeapon::range`): its def's until Lua changes it in play (BAR: experience). Asked only
    /// of a unit whose def's range grows, after it lands a hit (`Brain::range_grew`)
    pub fn unit_weapon_range(&self, u: c_int, w: c_int) -> f32 {
        cb!(self, Unit_Weapon_getRange, u, w)
    }
    pub fn unit_max_health(&self, u: c_int) -> f32 {
        if let Some(m) = self.unit_seen.borrow().get(&u).and_then(|f| f.max_hp) {
            return m;
        }
        let m = cb!(self, Unit_getMaxHealth, u);
        if m > 0.0 {
            self.unit_seen.borrow_mut().entry(u).or_default().max_hp = Some(m);
        }
        m
    }
    /// A finished unit stays finished: its progress (1) and its "being built" (no) are kept until it dies
    pub fn unit_progress(&self, u: c_int) -> f32 {
        let p = self.moving(1, u, || Vec3 { x: cb!(self, Unit_getBuildProgress, u), y: 0.0, z: 0.0 }).x;
        if p >= 1.0 {
            self.settle(1, u, Vec3 { x: p, y: 0.0, z: 0.0 });
        }
        p
    }
    pub fn unit_being_built(&self, u: c_int) -> bool {
        let b = self.moving(2, u, || Vec3 { x: cb!(self, Unit_isBeingBuilt, u) as i32 as f32, y: 0.0, z: 0.0 }).x > 0.0;
        if !b && self.unit_team(u) == self.team {
            self.settle(2, u, Vec3::default());
        }
        b
    }
    pub fn unit_paralyzed(&self, u: c_int) -> bool {
        cb!(self, Unit_isParalyzed, u)
    }
    pub fn unit_stockpile(&self, u: c_int) -> (i32, i32) {
        (
            cb!(self, Unit_getStockpile, u),
            cb!(self, Unit_getStockpileQueued, u),
        )
    }
    /// The unit's queued orders: (command id, params).
    pub fn unit_orders(&self, u: c_int) -> Vec<(i32, Vec<f32>)> {
        if let Some(v) = self.orders_seen.borrow().get(&u) {
            return v.clone();
        }
        let last = self.orders_last.borrow_mut().remove(&u).filter(|l| l.len() != 1);
        if let Some(l) = last.filter(|l| cb!(self, Unit_getCurrentCommands, u).max(0) as usize == l.len()) {
            self.orders_seen.borrow_mut().insert(u, l.clone());
            return l;
        }
        let v = self.unit_orders_read(u);
        self.orders_seen.borrow_mut().insert(u, v.clone());
        let mut sent = self.orders_sent.borrow_mut();
        match sent.get_mut(&u) {
            Some((_, Some(id))) => {
                if v.iter().any(|o| o.0 == *id) {
                    sent.remove(&u);
                }
            }
            // read in the frame it was sent, or not read before: what is read now is the queue the order has to change
            Some((b @ None, None)) => *b = Some(v.clone()),
            // a queue before known only by its length (`i32::MIN` orders) is told changed by its length alone
            Some((Some(b), None))
                if if b.first().is_some_and(|o| o.0 == i32::MIN) { b.len() != v.len() } else { *b != v } =>
            {
                sent.remove(&u);
            }
            _ => {}
        }
        v
    }
    fn unit_orders_read(&self, u: c_int) -> Vec<(i32, Vec<f32>)> {
        let n = cb!(self, Unit_getCurrentCommands, u).max(0);
        let mut out = Vec::with_capacity(n as usize);
        for i in 0..n {
            let id = cb!(self, Unit_CurrentCommand_getId, u, i);
            let mut p = [0f32; 8];
            let k = cb!(
                self,
                Unit_CurrentCommand_getParams,
                u,
                i,
                p.as_mut_ptr(),
                p.len() as c_int
            )
            .max(0) as usize;
            out.push((id, p[..k.min(8)].to_vec()));
        }
        out
    }
    /// The facing a building was built with (0 south, 1 east, 2 north, 3 west).
    pub fn unit_facing(&self, u: c_int) -> i32 {
        if let Some(f) = self.unit_seen.borrow().get(&u).and_then(|f| f.facing) {
            return f;
        }
        let f = cb!(self, Unit_getBuildingFacing, u);
        self.unit_seen.borrow_mut().entry(u).or_default().facing = Some(f);
        f
    }
    /// A unit's queue changed by the engine (an order done, the unit idle or gone): read again when next asked
    pub fn forget_orders(&self, u: c_int, finished: bool) {
        if finished {
            self.orders_told.set(true);
        }
        self.orders_seen.borrow_mut().remove(&u);
        self.count_seen.borrow_mut().remove(&u);
        self.orders_last.borrow_mut().remove(&u);
        if let Some(f) = self.unit_seen.borrow_mut().get_mut(&u) {
            f.fire_told = false;
            f.told = self.frame;
        }
        // a build sent and not yet in the queue stays waited for: an event of the unit tells its queue changed (the order
        // before it done), not that the build arrived. Let go here, the queue read at the event stood until the unit's
        // next event, the build was seen held only when its resend read the queue again, and the slowest order grew by
        // the 2 frames between with each (gate06: `[ANV-DELAY]` 53, 55, 57 ... 113 frames over the game, its first 30-32;
        // replayed to 12:00, 71 build waits ended by an event against 133 by the build seen). It ends when the build is
        // seen, or when the brain gives the order up (`order_given_up`)
        // - and any other order the same: the event is the order before's (a build done, popped as it stood). Let go
        // here, the idle that came with it read nothing on its way and freed the job of the guard sent 4 frames before
        // it, and the pick sent the same guard again 15 frames on (sim hr3e: the Bot Lab popped at f=2015, the
        // commander's guard of it sent at 2011 and again at 2026; 24 such pairs in 12 minutes of hr3d, each an order
        // against the churn gate). Its queue before is now the queue after the event, read when next asked, and the
        // wait ends when that changes (`unit_orders`, `unit_order_count`) or past the slowest arrival (`forget_econ`)
        let mut sent = self.orders_sent.borrow_mut();
        if let Some(e) = sent.get_mut(&u).filter(|x| x.1.is_none()) {
            e.0 = None;
        }
    }
    /// The brain gave a sent build up (read as lost, or the builder given another job): its queue is no longer read at
    /// every update for it. Waited for until an event, one never taken was read at every update for as long as the
    /// builder's job lasted (gate06 replayed: 1,000-5,000 queue reads a minute past 300 frames of waiting, of
    /// orders that take 30-60). A change of the queue since the order before is still waited for
    pub fn order_given_up(&self, u: c_int, def: c_int) {
        if let Some(e) = self.orders_sent.borrow_mut().get_mut(&u).filter(|e| e.1 == Some(-def)) {
            e.1 = None;
        }
    }
    /// A unit died or changed hands: its id may come back as another unit
    pub fn forget_unit(&self, u: c_int) {
        self.unit_seen.borrow_mut().remove(&u);
        self.pads.borrow_mut().remove(&u);
        self.orders_sent.borrow_mut().remove(&u);
        self.last_sent.borrow_mut().remove(&u);
        self.orders_last.borrow_mut().remove(&u);
        self.order_frames.borrow_mut().remove(&u);
    }
    /// Nothing of ours or the engine's queue has set the unit going since `f0`: no order on its way, the last one sent
    /// arrived before `f0` (sent longer than the slowest arrival measured before it; none measured, it may not have), and
    /// no change of its queue told since. A unit of ours never read (no facts kept) is not known still
    pub fn still_since(&self, u: c_int, f0: i32) -> bool {
        if self.orders_sent.borrow().contains_key(&u) {
            return false;
        }
        let delay = self.order_delay.get();
        if self.last_sent.borrow().get(&u).is_some_and(|&s| delay <= 0 || s + delay >= f0) {
            return false;
        }
        self.unit_seen.borrow().get(&u).is_some_and(|f| f.told < f0)
    }
    /// Any order sent to the unit is still on its way (`orders_sent`): its queue shows the one it replaces until it
    /// arrives, and is read again at every update of the wait
    pub fn order_on_way(&self, u: c_int) -> bool {
        self.orders_sent.borrow().contains_key(&u)
    }
    /// A build sent to the unit is still on its way: an idle told now is the engine's for the order before it
    pub fn build_on_way(&self, u: c_int) -> bool {
        self.orders_sent.borrow().get(&u).is_some_and(|e| e.1.is_some())
    }
    /// An order sent to the unit after frame `f0` is no longer waited for (arrived, or past the slowest arrival): one
    /// unit's orders arrive in the order sent, so any sent to it at or before `f0` has arrived or never will
    /// The frame the last order of ours to the unit was sent
    pub fn last_sent_at(&self, u: c_int) -> Option<i32> {
        self.last_sent.borrow().get(&u).copied()
    }
    pub fn order_came_after(&self, u: c_int, f0: i32) -> bool {
        self.last_sent.borrow().get(&u).is_some_and(|&f| f > f0) && !self.orders_sent.borrow().contains_key(&u)
    }
    /// The engine's slope map: squares of 16 elmos (half the heightmap's), row by row, and the row's width.
    /// The terrain types' speed for move class `class` per slope-map square (`Map_getSpeedModMap`: the typemap's
    /// tankSpeed/kbotSpeed/hoverSpeed/shipSpeed), read once with the ground; empty when the engine gives none
    pub fn speed_mod_map(&self, class: i32) -> Vec<f32> {
        let (mw, mh) = self.map_size();
        let mut v = vec![0f32; (mw / 16.0) as usize * (mh / 16.0) as usize];
        let n = cb!(self, Map_getSpeedModMap, class, v.as_mut_ptr(), v.len() as c_int).max(0) as usize;
        v.truncate(n);
        v
    }
    /// The map's water damage (`ground::speed_mod` turns it into the engine's water rules), read once with the ground
    pub fn water_damage(&self) -> f32 {
        cb!(self, Map_getWaterDamage)
    }
    /// The engine's speed factor for def `def`'s move type at `height` (`MoveDef::GetDepthMod`), a fixed fact
    pub fn depth_mod(&self, def: i32, height: f32) -> f32 {
        cb!(self, UnitDef_MoveData_getDepthMod, def, height)
    }
    pub fn slope_map(&self) -> (Vec<f32>, usize) {
        // the slope map's squares are 2 heightmap squares of 8 elmos (engine fact)
        let (mw, mh) = self.map_size();
        let (w, h) = ((mw / 16.0) as usize, (mh / 16.0) as usize);
        let mut v = vec![0f32; w * h];
        let n = cb!(self, Map_getSlopeMap, v.as_mut_ptr(), v.len() as c_int).max(0) as usize;
        v.truncate(n);
        (v, w)
    }
    pub fn unit_order_count(&self, u: c_int) -> i32 {
        if let Some(v) = self.orders_seen.borrow().get(&u) {
            return v.len() as i32;
        }
        if let Some(&n) = self.count_seen.borrow().get(&u) {
            return n;
        }
        // a build waited for is told only by the queue's content: counted alone, the wait never ended and the count was
        // let go and read again at every update for good, a lab's for its whole life (gate02 replayed, 18:00:
        // `Unit_getCurrentCommands@cv.head` 1,424 of 1,426 the answer it had)
        if self.orders_sent.borrow().get(&u).is_some_and(|(_, want)| want.is_some()) {
            return self.unit_orders(u).len() as i32;
        }
        let n = cb!(self, Unit_getCurrentCommands, u);
        self.count_seen.borrow_mut().insert(u, n);
        // a queue of another length than before the order has it (one of the same length is told by a full read or an event)
        let mut sent = self.orders_sent.borrow_mut();
        if sent.get(&u).is_some_and(|(b, want)| want.is_none() && b.as_ref().is_some_and(|b| b.len() as i32 != n)) {
            sent.remove(&u);
        }
        n
    }
    pub fn unit_resource_use(&self, u: c_int, res: c_int) -> f32 {
        cb!(self, Unit_getResourceUse, u, res)
    }
    /// What the unit makes of a resource this moment: its own make, plus what it reclaims.
    pub fn unit_resource_make(&self, u: c_int, res: c_int) -> f32 {
        cb!(self, Unit_getResourceMake, u, res)
    }

    // ---- economy -----------------------------------------------------------------------------------------------
    /// A new update: the sim stepped. Only then: no answer changed between two askings in one update, the events
    /// included (rs275, 126,474 events to the end: 0 changes inside an update of Economy_getCurrent's 58,851, Unit_getPos's
    /// 428,090, Unit_getVel's 261,513, Unit_getHealth's 61,078, the queues', the features'). Let go at every event
    /// before, the economy was asked 1.7 times an update, 98% the same (rs275 replayed, 23:00: `Economy_getStorage@eco`
    /// 2,974 of 2,986)
    pub fn forget_econ(&self) {
        self.econ_seen.borrow_mut().1.clear();
        self.moving_seen.borrow_mut().1.clear();
        // a game that tells its finished orders tells every change of a queue but ours; one that has not yet (a tape
        // recorded before the event was read) has the queues read again at every event as before
        if !self.orders_told.get() {
            self.orders_seen.borrow_mut().clear();
            self.count_seen.borrow_mut().clear();
        } else {
            // a wait past the slowest arrival measured ends (`sent_at`), a build's past twice it, when the Brain reads it as
            // lost (resent at the slowest delay, and that resend given the slowest delay to arrive); none measured yet, it
            // waits on. A build the Brain stopped watching otherwise (its building found standing, gate06 replayed: u=21270's
            // Extractor waited 900 frames) ends here too
            let delay = self.order_delay.get();
            if delay > 0 {
                let at = self.sent_at.borrow();
                self.orders_sent.borrow_mut().retain(|u, e| {
                    let wait = if e.1.is_some() { 2 * delay } else { delay };
                    at.get(u).is_none_or(|&f0| self.frame - f0 <= wait)
                });
            }
            self.sent_at.borrow_mut().retain(|u, _| self.orders_sent.borrow().contains_key(u));
            let (mut seen, mut count, mut last) =
                (self.orders_seen.borrow_mut(), self.count_seen.borrow_mut(), self.orders_last.borrow_mut());
            last.retain(|u, _| self.orders_sent.borrow().contains_key(u));
            for u in self.orders_sent.borrow().keys() {
                if let Some(v) = seen.remove(u) {
                    last.insert(*u, v);
                }
                count.remove(u);
            }
        }
    }
    fn econ(&self, kind: u8, res: c_int, read: impl FnOnce() -> f32) -> f32 {
        let mut c = self.econ_seen.borrow_mut();
        if c.0 != self.frame {
            c.0 = self.frame;
            c.1.clear();
        }
        *c.1.entry((kind, res)).or_insert_with(read)
    }
    pub fn current(&self, res: c_int) -> f32 {
        self.econ(0, res, || cb!(self, Economy_getCurrent, res))
    }
    /// kept for the team update this frame falls in (`team_seen`)
    fn team_flow(&self, kind: u8, res: c_int, read: impl FnOnce() -> f32) -> f32 {
        let at = (self.frame - 1).div_euclid(TEAM_UPDATE);
        let mut c = self.team_seen.borrow_mut();
        if c.0 != at {
            c.0 = at;
            c.1.clear();
        }
        *c.1.entry((kind, res)).or_insert_with(read)
    }
    pub fn income(&self, res: c_int) -> f32 {
        self.team_flow(1, res, || cb!(self, Economy_getIncome, res))
    }
    /// kept for the team update as the income and pull are: the engine answers `resPrevExpense`, written only by
    /// `CTeam::ResetResourceState` beside them (ref/recoil Team.cpp:262, TeamHandler.cpp:147). Read each frame, 2,280 of
    /// 2,330 a game minute were the answer it had (gate02 replayed, 18:00, `Economy_getUsage@eco`)
    pub fn usage(&self, res: c_int) -> f32 {
        self.team_flow(2, res, || cb!(self, Economy_getUsage, res))
    }
    /// kept until a unit of ours is finished, lost or changes hands (`forget_storage`): the stores are the units' that hold
    /// them. Read at every update it was asked, 2,702 of 2,710 a game minute were the answer had (rs275 replayed, 24:00,
    /// `Economy_getStorage@eco`)
    pub fn storage(&self, res: c_int) -> f32 {
        if let Some(&v) = self.storage_seen.borrow().get(&res) {
            return v;
        }
        let v = cb!(self, Economy_getStorage, res);
        self.storage_seen.borrow_mut().insert(res, v);
        v
    }
    pub fn forget_storage(&self) {
        self.storage_seen.borrow_mut().clear();
    }
    pub fn pull(&self, res: c_int) -> f32 {
        self.team_flow(4, res, || cb!(self, Economy_getPull, res))
    }
    pub fn team_income(&self, team: c_int, res: c_int) -> f32 {
        cb!(self, Game_getTeamResourceIncome, team, res)
    }

    // ---- map ---------------------------------------------------------------------------------------------------
    fn facts(&self) -> MapFacts {
        *self.facts.get_or_init(|| MapFacts {
            // the engine counts heightmap squares of 8 elmos
            size: (
                cb!(self, Map_getWidth) as f32 * 8.0,
                cb!(self, Map_getHeight) as f32 * 8.0,
            ),
            wind: (cb!(self, Map_getMinWind), cb!(self, Map_getMaxWind)),
            tidal: cb!(self, Map_getTidalStrength),
            gravity: cb!(self, Map_getGravity),
            extractor_radius: cb!(self, Map_getExtractorRadius, self.res_m),
        })
    }
    pub fn map_size(&self) -> (f32, f32) {
        self.facts().size
    }
    pub fn map_name(&self) -> String {
        cstr(cb!(self, Map_getName))
    }
    pub fn elevation(&self, x: f32, z: f32) -> f32 {
        // the ground's height from the heightmap read once, as the engine reads it (CGround::GetHeightReal: the square's
        // upper-left or lower-right triangle, linear over it). Asked of the engine point by point, the tidal-site scan
        // and the start's reasoning were 277k questions in the first minute (vfy279 replayed, `Map_getElevationAt`)
        let (w, h) = self.map_size();
        let c = self.corners();
        if c.is_empty() {
            drop(c);
            return cb!(self, Map_getElevationAt, x, z);
        }
        // heightmap squares of 8 elmos (engine fact); the engine clamps to the map
        let (x, z) = (x.clamp(0.0, w - 1.0), z.clamp(0.0, h - 1.0));
        let cw = (w / 8.0) as usize + 1;
        let (sx, sz) = ((x / 8.0) as usize, (z / 8.0) as usize);
        let (dx, dz) = ((x - sx as f32 * 8.0) / 8.0, (z - sz as f32 * 8.0) / 8.0);
        let i = sx + sz * cw;
        if dx + dz < 1.0 {
            let (h00, h10, h01) = (c[i], c[i + 1], c[i + cw]);
            h00 + dx * (h10 - h00) + dz * (h01 - h00)
        } else {
            let (h11, h10, h01) = (c[i + 1 + cw], c[i + 1], c[i + cw]);
            h11 + (1.0 - dx) * (h01 - h11) + (1.0 - dz) * (h10 - h11)
        }
    }
    /// The heightmap's vertices ((width+1) x (height+1), row by row), read once: the ground does not change height
    /// (empty when the engine gives none: then each point is asked)
    fn corners(&self) -> std::cell::Ref<'_, Vec<f32>> {
        if self.corners.borrow().is_none() {
            let (w, h) = self.map_size();
            let n = ((w / 8.0) as usize + 1) * ((h / 8.0) as usize + 1);
            let mut v = vec![0f32; n];
            let got = cb!(self, Map_getCornersHeightMap, v.as_mut_ptr(), n as c_int).max(0) as usize;
            v.truncate(if got == n { n } else { 0 });
            // feedback, once: the steepest square's vertex and two points inside it against the engine's own answers
            // (on flat ground any reading would agree)
            if !v.is_empty() {
                let cw = (w / 8.0) as usize + 1;
                let rows = v.len() / cw;
                let steep = |i: usize| (v[i + 1] - v[i]).abs() + (v[i + cw] - v[i]).abs() + (v[i + cw + 1] - v[i]).abs();
                let i = (0..rows.saturating_sub(1))
                    .flat_map(|z| (0..cw - 1).map(move |x| z * cw + x))
                    .max_by(|&a, &b| steep(a).total_cmp(&steep(b)))
                    .unwrap_or(0);
                let (ix, iz) = (i % cw, i / cw);
                let (x, z) = (ix as f32 * 8.0, iz as f32 * 8.0);
                let engine = cb!(self, Map_getElevationAt, x, z);
                // and between vertices, on each of the square's two triangles
                let (a, b) = ((x + 2.0, z + 3.0), (x + 6.0, z + 5.0));
                let (ea, eb) = (cb!(self, Map_getElevationAt, a.0, a.1), cb!(self, Map_getElevationAt, b.0, b.1));
                *self.corners.borrow_mut() = Some(v.clone());
                let (ma, mb) = (self.elevation(a.0, a.1), self.elevation(b.0, b.1));
                self.log(&format!("[ANV-GROUND] heightmap read once: {n} vertices; vertex ({x:.0},{z:.0}) map={:.2} engine={engine:.2}; between map={ma:.3},{mb:.3} engine={ea:.3},{eb:.3}", v[iz * cw + ix]));
            }
            *self.corners.borrow_mut() = Some(v);
        }
        std::cell::Ref::map(self.corners.borrow(), |c| c.as_ref().unwrap())
    }
    pub fn wind(&self) -> (f32, f32) {
        self.facts().wind
    }
    /// the wind's strength now, read from the engine once a frame
    pub fn wind_now(&self) -> f32 {
        let (f, w, sum, n) = self.wind_seen.get();
        if f == self.frame {
            return w;
        }
        let w = cb!(self, Map_getCurWind);
        self.wind_seen.set((self.frame, w, sum + w as f64, n + 1));
        w
    }
    /// the wind this game has blown so far: the mean of the engine's readings (`wind_now`), now included. The engine's
    /// wind is a walk (Recoil `EnvResourceHandler::Update`: each 15 s it adds (rand-0.5)*max to the last wind's x and z
    /// and clamps the length to [min, max]), so what it blew is the measure of what it will blow, not the map's range
    pub fn wind_mean(&self) -> f32 {
        let now = self.wind_now();
        let (_, _, sum, n) = self.wind_seen.get();
        if n > 0 { (sum / n as f64) as f32 } else { now }
    }
    /// The engine's wind walk (Recoil `EnvResourceHandler::Update`) as a chain over the wind's length: every
    /// `WIND_UPDATE_RATE` (15 s) the vector moves by (rand-0.5)*max on x and on z, and its length is clamped to
    /// [min, max]. Row i is where a length in bin i lands one step later. The step's uniform square is taken on a midpoint
    /// lattice and the vector's direction over the square's eighth (its symmetry), so the chain is computed, not drawn.
    /// Bins are half a wind unit wide (a resolution: doubling it moves the 1..19 mean by under 0.05, the unit test)
    fn wind_chain(&self) -> &WindChain {
        self.wind_walk.get_or_init(|| wind_chain(self.wind(), 2.0))
    }
    /// The wind a generator capped at `cap` makes, on average over the brain's horizon (`wind_h`), forecast from the
    /// reading now by the engine's own walk (`wind_chain`): E[min(r, cap)] stepped every 15 s, the steps between
    /// averaged as the engine blends them. Before the first plan, the readings' mean (`wind_mean`)
    pub fn wind_ahead(&self, cap: f32) -> f32 {
        let (lo, hi) = self.wind();
        let h = self.wind_h.get();
        if hi <= 0.0 || h <= 0.0 {
            return self.wind_mean().min(cap);
        }
        let chain = self.wind_chain();
        let bin = wind_bin((lo, hi), chain.step.len(), self.wind_now());
        // the engine's step: WIND_UPDATE_RATE = 15 game seconds
        let steps = (h / 15.0).ceil().max(1.0) as usize;
        let (b0, s0, c0, v0) = self.wind_fc.get();
        if (b0, s0, c0) == (bin, steps, cap.to_bits()) {
            return v0;
        }
        let v = wind_forecast(chain, (lo, hi), bin, steps, cap);
        self.wind_fc.set((bin, steps, cap.to_bits(), v));
        v
    }
    /// The share of the energy store above which BAR's converter gadget runs our converters (team rules param `mmLevel`;
    /// 0 with no gadget: none run on a level). A fixed fact for an AI team: the gadget sets it at its start (0.75,
    /// `game_energy_conversion.lua` Initialize) and changes it only on a human player's message (`RecvLuaMsg`), which an AI
    /// team never sends. Asked at every forecast, 225 of 225 a game minute were the answer it had (gate16 replayed, 17:00,
    /// `Team_getRulesParamFloat@safety`, `@pick`)
    pub fn mm_level(&self) -> f32 {
        *self.mm_level.get_or_init(|| self.team_param("mmLevel", 0.0).clamp(0.0, 1.0))
    }
    /// A rules param of our team (`default` when the game sets none): BAR's converter gadget publishes the energy share
    /// above which our converters run (`mmLevel`) and what they convert now (`mmUse`)
    pub fn team_param(&self, name: &str, default: f32) -> f32 {
        let n = CString::new(name).unwrap_or_default();
        cb!(
            self,
            Team_getRulesParamFloat,
            self.team,
            n.as_ptr(),
            default
        )
    }
    /// A game rules param (`default` when the game sets none): BAR's start gadget publishes `tooCloseToSpawn`, the
    /// least distance between two players' starts
    pub fn game_param(&self, name: &str, default: f32) -> f32 {
        let n = CString::new(name).unwrap_or_default();
        cb!(self, Game_getRulesParamFloat, n.as_ptr(), default)
    }
    /// Does a feature of this def block the ground (a def fact, read once)
    pub fn feature_def_blocking(&self, def: c_int) -> bool {
        if let Some(&x) = self.feature_blocking.borrow().get(&def) {
            return x;
        }
        let x = cb!(self, FeatureDef_isBlocking, def);
        self.feature_blocking.borrow_mut().insert(def, x);
        x
    }
    pub fn tidal(&self) -> f32 {
        self.facts().tidal
    }
    pub fn gravity(&self) -> f32 {
        self.facts().gravity
    }
    pub fn extractor_radius(&self) -> f32 {
        self.facts().extractor_radius
    }
    pub fn start_pos(&self) -> Vec3 {
        let mut a = [0f32; 3];
        cb!(self, Map_getStartPos, a.as_mut_ptr());
        Vec3::of(a)
    }
    /// The map's metal spots: position (y = the spot's metal per second at full extraction, as the engine gives it).
    pub fn metal_spots(&self) -> Vec<Vec3> {
        let n = cb!(
            self,
            Map_getResourceMapSpotsPositions,
            self.res_m,
            std::ptr::null_mut(),
            0
        )
        .max(0) as usize;
        let mut v = vec![0f32; n * 3];
        let k = cb!(
            self,
            Map_getResourceMapSpotsPositions,
            self.res_m,
            v.as_mut_ptr(),
            (n * 3) as c_int
        )
        .max(0) as usize;
        v[..(k * 3).min(v.len())]
            .chunks(3)
            .map(|c| Vec3::new(c[0], c[1], c[2]))
            .collect()
    }
    /// The map's metal layer, one value a metal square of 16 elmos (half the heightmap's squares each way), read once: the
    /// metal under the ground is a fixed fact (empty when the engine gives none)
    pub fn metal_layer(&self) -> std::rc::Rc<crate::metal::Layer> {
        self.metal
            .get_or_init(|| {
                let (w, h) = self.map_size();
                let (w, h) = ((w / crate::metal::SQ) as usize, (h / crate::metal::SQ) as usize);
                let mut m = vec![0i16; w * h];
                let got = cb!(self, Map_getResourceMapRaw, self.res_m, m.as_mut_ptr(), (w * h) as c_int).max(0) as usize;
                if got != w * h {
                    m.clear();
                }
                std::rc::Rc::new(crate::metal::Layer { w, h, m })
            })
            .clone()
    }
    pub fn can_build_at(&self, def: c_int, p: Vec3, facing: i32) -> bool {
        let key = (def, p.x.to_bits(), p.z.to_bits(), facing);
        if let Some(&ok) = self.build_seen.borrow().get(&key) {
            return ok;
        }
        let mut a = p.arr();
        let ok = cb!(self, Map_isPossibleToBuildAt, def, a.as_mut_ptr(), facing);
        self.build_seen.borrow_mut().insert(key, ok);
        ok
    }

    /// Drop `can_build_at`'s answers for the sites within `reach` of `at`: something that blocks the ground (a
    /// building, a wreck) came or went there. A site's answer is a fact of its ground, kept until then: dropped at every
    /// unit created or gone anywhere, the extractor and expansion sites were asked again for the answer they had (vfy279
    /// replayed, first minute: `isPossibleToBuildAt@plans.expand` 16532 of 16532, `@mex` 9220 of 9220)
    pub fn forget_sites(&self, at: Vec3, reach: f32) {
        self.build_seen.borrow_mut().retain(|k, _| {
            let (x, z) = (f32::from_bits(k.1), f32::from_bits(k.2));
            (x - at.x).hypot(z - at.z) > reach
        });
        // a search sees every site within its radius of its point
        self.site_seen.borrow_mut().retain(|k, _| {
            let (x, z, r) = (f32::from_bits(k.1), f32::from_bits(k.2), f32::from_bits(k.3));
            (x - at.x).hypot(z - at.z) > reach + r
        });
    }
    /// Whether `find_build_site` has this answer already (no engine search)
    pub fn site_known(&self, def: c_int, p: Vec3, radius: f32, min_dist: i32, facing: i32) -> bool {
        let key = (def, p.x.to_bits(), p.z.to_bits(), radius.to_bits(), min_dist, facing);
        self.site_seen.borrow().contains_key(&key)
    }
    /// The engine's nearest buildable site within `radius`, `min_dist` squares clear of other buildings; None if none.
    pub fn find_build_site(
        &self,
        def: c_int,
        p: Vec3,
        radius: f32,
        min_dist: i32,
        facing: i32,
    ) -> Option<Vec3> {
        let key = (def, p.x.to_bits(), p.z.to_bits(), radius.to_bits(), min_dist, facing);
        if let Some(&o) = self.site_seen.borrow().get(&key) {
            return o;
        }
        let mut a = p.arr();
        let mut o = [0f32; 3];
        cb!(
            self,
            Map_findClosestBuildSite,
            def,
            a.as_mut_ptr(),
            radius,
            min_dist,
            facing,
            o.as_mut_ptr()
        );
        let found = if o[0] < 0.0 { None } else { Some(Vec3::of(o)) };
        self.site_seen.borrow_mut().insert(key, found);
        found
    }
    /// The engine pathfinder's length from a to b for a move type (path type from the def's MoveData); None when
    /// there is no path. Never less than the straight line.
    pub fn path_length(&self, path_type: i32, a: Vec3, b: Vec3, goal: f32) -> Option<f32> {
        // no move type (a flyer, a building): the engine would dereference it unchecked (rs009 crash)
        if path_type < 0 {
            return None;
        }
        let mut s = a.arr();
        let mut e = b.arr();
        let mut c = SGetApproximateLengthPathCommand {
            start_posF3: s.as_mut_ptr(),
            end_posF3: e.as_mut_ptr(),
            pathType: path_type,
            goalRadius: goal,
            ret_approximatePathLength: 0.0,
        };
        self.command(
            COMMAND_TO_ID_ENGINE,
            COMMAND_PATH_GET_APPROXIMATE_LENGTH,
            &mut c,
        );
        let l = c.ret_approximatePathLength;
        if l <= 0.0 {
            None
        } else {
            Some(l.max(a.d2(&b)))
        }
    }
    /// The engine pathfinder's waypoints from a to b for a move type, a first; empty when it gives none (no move type,
    /// no path, or a search not finished in the call). Stops at the first repeat or invalid point; the count is bounded
    /// by the map's squares along both sides (a waypoint per square at most), a guard against an engine that repeats.
    pub fn path_points(&self, path_type: i32, a: Vec3, b: Vec3, goal: f32) -> Vec<Vec3> {
        if path_type < 0 {
            return Vec::new();
        }
        let mut s = a.arr();
        let mut e = b.arr();
        let mut c = SInitPathCommand {
            start_posF3: s.as_mut_ptr(),
            end_posF3: e.as_mut_ptr(),
            pathType: path_type,
            goalRadius: goal,
            ret_pathId: 0,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_PATH_INIT, &mut c);
        let id = c.ret_pathId;
        if id <= 0 {
            return Vec::new();
        }
        let (mx, mz) = self.map_size();
        let guard = ((mx + mz) / 8.0) as usize;
        let mut pts = vec![a];
        for _ in 0..guard {
            let mut o = [0.0f32; 3];
            let mut w = SGetNextWaypointPathCommand {
                pathId: id,
                ret_nextWaypoint_posF3_out: o.as_mut_ptr(),
            };
            self.command(COMMAND_TO_ID_ENGINE, COMMAND_PATH_GET_NEXT_WAYPOINT, &mut w);
            if o[0] < 0.0 || o[2] < 0.0 {
                break;
            }
            let p = Vec3::of(o);
            if pts.last().is_some_and(|q| q.d2(&p) < 1.0) {
                break;
            }
            pts.push(p);
        }
        let mut f = SFreePathCommand { pathId: id };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_PATH_FREE, &mut f);
        if pts.len() < 2 {
            Vec::new()
        } else {
            pts
        }
    }
    pub fn setup_script(&self) -> String {
        cstr(cb!(self, Game_getSetupScript))
    }

    /// The faction the engine gave team `t` (a lobby's `Random` side is drawn by then: the script still says `Random`)
    pub fn team_side(&self, t: c_int) -> String {
        cstr(cb!(self, Game_getTeamSide, t))
    }

    // ---- features ----------------------------------------------------------------------------------------------
    /// The feature's facts, read once while it lasts (def, place, share left); None for one gone (def -1)
    pub fn feature_facts(&self, f: c_int) -> Option<FeatFacts> {
        if let Some(x) = self.feature_seen.borrow().get(&f) {
            return Some(*x);
        }
        let def = cb!(self, Feature_getDef, f);
        if def < 0 {
            return None;
        }
        let mut a = [0f32; 3];
        cb!(self, Feature_getPosition, f, a.as_mut_ptr());
        let x = FeatFacts { def, pos: Vec3::of(a), left: cb!(self, Feature_getReclaimLeft, f), left_frame: self.frame, rez: None };
        self.feature_seen.borrow_mut().insert(f, x);
        Some(x)
    }
    pub fn feature_pos(&self, f: c_int) -> Vec3 {
        self.feature_facts(f).map_or(Vec3::new(0.0, 0.0, 0.0), |x| x.pos)
    }
    /// The share left to reclaim and the place, asked now (once an update) for a feature weighed: the share falls while
    /// something reclaims it, and an explosion shoves a wreck, with no event for either (rs278: 144 places changed in 16
    /// minutes, f=14429 feature 1757 x 7556 kept against 7557). A share above the one kept is another feature under the
    /// same id (ids are let go when a feature goes, no event tells), and so is one in another place: read anew
    fn feature_left(&self, f: c_int) -> f32 {
        let Some(x) = self.feature_facts(f) else { return 0.0 };
        if x.left_frame == self.frame {
            return x.left;
        }
        let left = cb!(self, Feature_getReclaimLeft, f);
        let mut a = [0f32; 3];
        cb!(self, Feature_getPosition, f, a.as_mut_ptr());
        // more share, or another place: another feature under the id (or a wreck shoved), read anew with its def
        if left > x.left + f32::EPSILON || Vec3::of(a).d2(&x.pos) > f32::EPSILON {
            self.feature_seen.borrow_mut().remove(&f);
            return self.feature_facts(f).map_or(0.0, |y| y.left);
        }
        if let Some(y) = self.feature_seen.borrow_mut().get_mut(&f) {
            y.left = left;
            y.left_frame = self.frame;
            y.pos = Vec3::of(a);
        }
        left
    }
    /// What reclaiming the feature yields now (metal, energy).
    pub fn feature_value(&self, f: c_int) -> (f32, f32) {
        let left = self.feature_left(f);
        let (m, e, _) = self.fdef(self.feature_def(f));
        (m * left, e * left)
    }
    /// The feature's whole content (metal, energy, reclaim time at a share of 1) and the share last read: the share only
    /// falls, so the share kept bounds what it holds now from above (`reclaim_best` ranks by it, asks only those it weighs)
    pub fn feature_kept(&self, f: c_int) -> Option<(f32, f32, f32, f32)> {
        let x = self.feature_facts(f)?;
        let (m, e, t) = self.fdef(x.def);
        Some((m, e, t, x.left))
    }
    fn feature_def(&self, f: c_int) -> c_int {
        self.feature_facts(f).map_or(-1, |x| x.def)
    }
    fn fdef(&self, fd: c_int) -> (f32, f32, f32) {
        if let Some(&v) = self.fdef_seen.borrow().get(&fd) {
            return v;
        }
        let v = (
            self.fdef_res(fd, self.res_m),
            self.fdef_res(fd, self.res_e),
            cb!(self, FeatureDef_getReclaimTime, fd),
        );
        // an unknown def (the feature gone) answers nothing worth keeping
        if fd >= 0 {
            self.fdef_seen.borrow_mut().insert(fd, v);
        }
        v
    }
    /// The feature's reclaim time left (engine: the def's reclaim time x the share still to reclaim); a builder takes
    /// this over its reclaim speed in seconds.
    pub fn feature_reclaim_time(&self, f: c_int) -> f32 {
        let fd = self.feature_def(f);
        self.fdef(fd).2 * self.feature_left(f)
    }
    /// What the feature raises into: fixed while it lasts, read once
    pub fn feature_rez_def(&self, f: c_int) -> c_int {
        if let Some(r) = self.feature_seen.borrow().get(&f).and_then(|x| x.rez) {
            return r;
        }
        let r = cb!(self, Feature_getResurrectDef, f);
        if let Some(x) = self.feature_seen.borrow_mut().get_mut(&f) {
            x.rez = Some(r);
        }
        r
    }

    // ---- orders ------------------------------------------------------------------------------------------------
    /// A unit finished inside a lab's yard: its first order is sent behind a move out of it (`leave`)
    pub fn born_in(&self, u: c_int, yard: Vec3, hx: f32, hz: f32, exit: Vec3) {
        self.pads.borrow_mut().insert(u, (yard, hx, hz, exit));
    }
    pub fn pad_gone(&self, u: c_int) {
        self.pads.borrow_mut().remove(&u);
    }
    /// The option an order of work takes for a unit still standing in the yard of the lab that made it: the engine holds a
    /// lab's next unit while anything stands in its yard, and gives the newborn two queued moves out, which an order sent
    /// without shift replaces. A builder whose job was in its reach from the pad then never left: v1a41, Construction
    /// Vehicle #18944 put up the Advanced Vehicle Plant 168 away from (1359,2477) inside Vehicle Plant #5112 from 8:32 to
    /// 13:35, the plant's queued unit unbegun all that time, the metal store 362 -> 1,770 of 1,825 and 890 thrown away,
    /// the army 1,320 -> 617 metal. So the move out goes first and the order behind it, as a player's rally point does
    fn leave(&self, u: c_int) -> i16 {
        let Some((yard, hx, hz, exit)) = self.pads.borrow_mut().remove(&u) else { return 0 };
        let p = self.unit_pos(u);
        if (p.x - yard.x).abs() > hx || (p.z - yard.z).abs() > hz {
            return 0;
        }
        self.move_to(u, exit, 0);
        OPT_SHIFT
    }
    #[track_caller]
    pub fn build(&self, u: c_int, def: c_int, p: Vec3, facing: i32, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SBuildUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt | self.leave(u),
            timeOut: NO_TIMEOUT,
            toBuildUnitDefId: def,
            buildPos_posF3: a.as_mut_ptr(),
            facing,
        };
        self.order(u, COMMAND_UNIT_BUILD, &mut c, || format!("{u} {def} {p:?} {facing} {opt}"))
    }
    /// A factory's order to make one unit: at the factory's own position and with no facing, as the engine's factory
    /// AI takes it (a made-up position made the order a no-op: rs010/rs011 labs ordered every 4 s built nothing).
    #[track_caller]
    pub fn produce(&self, lab: c_int, def: c_int, opt: i16) -> c_int {
        let mut a = self.unit_pos(lab).arr();
        let mut c = SBuildUnitCommand {
            unitId: lab,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toBuildUnitDefId: def,
            buildPos_posF3: a.as_mut_ptr(),
            facing: crate::ffi::commands::UNIT_COMMAND_BUILD_NO_FACING,
        };
        self.order(-1, COMMAND_UNIT_BUILD, &mut c, || format!("{lab} {def} {opt}"))
    }
    #[track_caller]
    pub fn stop(&self, u: c_int) -> c_int {
        let mut c = SStopUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
        };
        self.order(u, COMMAND_UNIT_STOP, &mut c, || format!("{u}"))
    }
    #[track_caller]
    pub fn move_to(&self, u: c_int, p: Vec3, opt: i16) -> c_int {
        self.pads.borrow_mut().remove(&u);
        let mut a = p.arr();
        let mut c = SMoveUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toPos_posF3: a.as_mut_ptr(),
        };
        let r = self.order(u, COMMAND_UNIT_MOVE, &mut c, || format!("{u} {p:?} {opt}"));
        // a move without shift leaves the queue that one move (the engine clears it first): known when sent, it is kept
        // as the unit's queue until an event of the unit says otherwise. Waited for like any order, a move that replaced a
        // move left the queue's length the same, so nothing ended the wait and the queue was read again at every update
        // of the walk (gate03 replayed, 18:00: `Unit_getCurrentCommands@army.rejoin` 1,159 of 1,466 the answer it had,
        // after 946 moves of `army.tick`). A build waited for stays waited for
        if opt & OPT_SHIFT == 0 {
            let mut sent = self.orders_sent.borrow_mut();
            if sent.get(&u).is_some_and(|(_, want)| want.is_none()) {
                sent.remove(&u);
                self.count_seen.borrow_mut().remove(&u);
                self.orders_seen.borrow_mut().insert(u, vec![(CMD_MOVE, p.arr().to_vec())]);
            }
        }
        r
    }
    #[track_caller]
    pub fn fight_to(&self, u: c_int, p: Vec3, opt: i16) -> c_int {
        self.pads.borrow_mut().remove(&u);
        let mut a = p.arr();
        let mut c = SFightUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toPos_posF3: a.as_mut_ptr(),
        };
        self.order(u, COMMAND_UNIT_FIGHT, &mut c, || format!("{u} {p:?} {opt}"))
    }
    #[track_caller]
    pub fn patrol_to(&self, u: c_int, p: Vec3, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SPatrolUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toPos_posF3: a.as_mut_ptr(),
        };
        self.order(u, COMMAND_UNIT_PATROL, &mut c, || format!("{u} {p:?} {opt}"))
    }
    #[track_caller]
    pub fn attack(&self, u: c_int, target: c_int, opt: i16) -> c_int {
        let mut c = SAttackUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toAttackUnitId: target,
        };
        self.order(u, COMMAND_UNIT_ATTACK, &mut c, || format!("{u} {target} {opt}"))
    }
    #[track_caller]
    pub fn attack_area(&self, u: c_int, p: Vec3, r: f32, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SAttackAreaUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toAttackPos_posF3: a.as_mut_ptr(),
            radius: r,
        };
        self.order(u, COMMAND_UNIT_ATTACK_AREA, &mut c, || format!("{u} {p:?} {r} {opt}"))
    }
    #[track_caller]
    pub fn guard(&self, u: c_int, target: c_int, opt: i16) -> c_int {
        let mut c = SGuardUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt | self.leave(u),
            timeOut: NO_TIMEOUT,
            toGuardUnitId: target,
        };
        self.order(u, COMMAND_UNIT_GUARD, &mut c, || format!("{u} {target} {opt}"))
    }
    #[track_caller]
    pub fn repair(&self, u: c_int, target: c_int, opt: i16) -> c_int {
        let mut c = SRepairUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt | self.leave(u),
            timeOut: NO_TIMEOUT,
            toRepairUnitId: target,
        };
        self.order(u, COMMAND_UNIT_REPAIR, &mut c, || format!("{u} {target} {opt}"))
    }
    #[track_caller]
    pub fn reclaim_unit(&self, u: c_int, target: c_int, opt: i16) -> c_int {
        // reclaim takes health with no hit event: its kept health goes now, and is asked once a frame till it is gone
        self.forget_hp(target, false);
        self.unit_seen.borrow_mut().entry(target).or_default().reclaimed = true;
        let mut c = SReclaimUnitUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt | self.leave(u),
            timeOut: NO_TIMEOUT,
            toReclaimUnitId: target,
        };
        self.order(u, COMMAND_UNIT_RECLAIM_UNIT, &mut c, || format!("{u} {target} {opt}"))
    }
    #[track_caller]
    pub fn reclaim_feature(&self, u: c_int, f: c_int, opt: i16) -> c_int {
        let mut c = SReclaimFeatureUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt | self.leave(u),
            timeOut: NO_TIMEOUT,
            toReclaimFeatureId: f,
        };
        self.order(u, COMMAND_UNIT_RECLAIM_FEATURE, &mut c, || format!("{u} {f} {opt}"))
    }
    #[track_caller]
    pub fn reclaim_area(&self, u: c_int, p: Vec3, r: f32, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SReclaimAreaUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt | self.leave(u),
            timeOut: NO_TIMEOUT,
            pos_posF3: a.as_mut_ptr(),
            radius: r,
        };
        self.order(u, COMMAND_UNIT_RECLAIM_AREA, &mut c, || format!("{u} {p:?} {r} {opt}"))
    }
    #[track_caller]
    pub fn resurrect_feature(&self, u: c_int, f: c_int, opt: i16) -> c_int {
        let mut c = SResurrectUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt | self.leave(u),
            timeOut: NO_TIMEOUT,
            toResurrectFeatureId: f,
        };
        self.order(u, COMMAND_UNIT_RESURRECT, &mut c, || format!("{u} {f} {opt}"))
    }
    #[track_caller]
    pub fn resurrect_area(&self, u: c_int, p: Vec3, r: f32, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SResurrectAreaUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt | self.leave(u),
            timeOut: NO_TIMEOUT,
            pos_posF3: a.as_mut_ptr(),
            radius: r,
        };
        self.order(u, COMMAND_UNIT_RESURRECT_AREA, &mut c, || format!("{u} {p:?} {r} {opt}"))
    }
    #[track_caller]
    pub fn dgun(&self, u: c_int, target: c_int) -> c_int {
        let mut c = SDGunUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            toAttackUnitId: target,
        };
        self.order(u, COMMAND_UNIT_D_GUN, &mut c, || format!("{u} {target}"))
    }
    #[track_caller]
    pub fn dgun_pos(&self, u: c_int, p: Vec3) -> c_int {
        let mut a = p.arr();
        let mut c = SDGunPosUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            pos_posF3: a.as_mut_ptr(),
        };
        self.order(u, COMMAND_UNIT_D_GUN_POS, &mut c, || format!("{u} {p:?}"))
    }
    #[track_caller]
    pub fn fire_state(&self, u: c_int, s: i32) -> c_int {
        let mut c = SSetFireStateUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            fireState: s,
        };
        self.order(u, COMMAND_UNIT_SET_FIRE_STATE, &mut c, || format!("{u} {s}"))
    }
    #[track_caller]
    pub fn move_state(&self, u: c_int, s: i32) -> c_int {
        let mut c = SSetMoveStateUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            moveState: s,
        };
        self.order(u, COMMAND_UNIT_SET_MOVE_STATE, &mut c, || format!("{u} {s}"))
    }
    /// Fire the manual weapon (the commander's D-gun) at a unit: the engine's CMD_MANUALFIRE.
    pub fn manual_fire(&self, u: c_int, target: c_int) -> c_int {
        self.custom(u, CMD_MANUALFIRE, &[target as f32], 0)
    }
    /// Fire at the ground (the engine's CMD_ATTACK with a position).
    pub fn attack_ground(&self, u: c_int, p: Vec3, opt: i16) -> c_int {
        self.custom(u, CMD_ATTACK, &[p.x, p.y, p.z], opt)
    }
    /// BAR's set-target: the unit keeps its orders and fires at this one when in range.
    pub fn set_target(&self, u: c_int, target: c_int) -> c_int {
        self.custom(u, CMD_UNIT_SET_TARGET, &[target as f32], 0)
    }
    /// BAR's build priority for a builder (1 high, 0 low).
    pub fn build_priority(&self, u: c_int, high: bool) -> c_int {
        self.custom(u, CMD_BAR_PRIORITY, &[if high { 1.0 } else { 0.0 }], 0)
    }
    pub fn cloak(&self, u: c_int, on: bool) -> c_int {
        // BAR's personal cloak toggle (the engine's CLOAK command is not wired in BAR)
        self.custom(u, CMD_WANT_CLOAK, &[if on { 1.0 } else { 0.0 }], 0)
    }
    #[track_caller]
    pub fn on_off(&self, u: c_int, on: bool) -> c_int {
        let mut c = SSetOnOffUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            on,
        };
        self.order(u, COMMAND_UNIT_SET_ON_OFF, &mut c, || format!("{u} {on}"))
    }
    /// A game command by id with parameters (stockpile, trajectory, ... the commands without a struct of their own).
    #[track_caller]
    pub fn custom(&self, u: c_int, cmd: i32, params: &[f32], opt: i16) -> c_int {
        let mut p: Vec<c_float> = params.to_vec();
        let mut c = SCustomUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            cmdId: cmd,
            params: p.as_mut_ptr(),
            params_size: p.len() as c_int,
        };
        self.order(u, COMMAND_UNIT_CUSTOM, &mut c, || format!("{u} {cmd} {params:?} {opt}"))
    }
    #[track_caller]
    pub fn send_start(&self, p: Vec3) -> c_int {
        let mut a = p.arr();
        let mut c = SSendStartPosCommand {
            ready: true,
            pos_posF3: a.as_mut_ptr(),
        };
        self.order(-1, COMMAND_SEND_START_POS, &mut c, || format!("{p:?}"))
    }
}

/// The engine's wind walk as a chain over the length (see `Game::wind_chain`), `per` bins a wind unit between min and
/// max, and two more for min and max themselves (the clamp lands a share there exactly).
/// `step[i]`: where a length in bin i lands one step (15 s) later. `blend[i]`: the lengths the frames of that step pass
/// through, for the engine blends the vectors (`mix(oldWindVec, newWindVec, smoothstep(timer / 450))`) and takes the
/// length of the blend, which is shorter than the blend of the lengths when the wind turns (parity.py: averaging the
/// lengths read 0.4-0.5 high from the mean strength, 2026-12-04)
pub struct WindChain {
    pub step: Vec<Vec<f32>>,
    pub blend: Vec<Vec<f32>>,
}
pub fn wind_chain((lo, hi): (f32, f32), per: f32) -> WindChain {
    let n = (((hi - lo) * per).ceil() as usize).max(1);
    let val = wind_vals((lo, hi), n + 2);
    let w = (hi - lo) / n as f32;
    let at = |l: f32| {
        if l <= lo {
            n
        } else if l >= hi {
            n + 1
        } else {
            (((l - lo) / w.max(f32::EPSILON)) as usize).min(n - 1)
        }
    };
    // the lattices: the step's square, the direction's eighth and the step's frames (midpoints of the 451-frame cycle,
    // timer 0..=450), fine enough that the answer holds (unit test; parity.py against the engine's Update)
    let (m, k, tf) = (24usize, 12usize, 16usize);
    let ease: Vec<f32> = (0..tf)
        .map(|j| {
            let t = (j as f32 + 0.5) / tf as f32;
            t * t * (3.0 - 2.0 * t)
        })
        .collect();
    let (mut step, mut blend) = (Vec::new(), Vec::new());
    for &r in &val {
        let (mut row, mut br) = (vec![0.0f32; n + 2], vec![0.0f32; n + 2]);
        let mut tot = 0.0f32;
        for t in 0..k {
            let th = (t as f32 + 0.5) / k as f32 * std::f32::consts::FRAC_PI_4;
            let (x, z) = (r * th.cos(), r * th.sin());
            for a in 0..m {
                for b in 0..m {
                    let dx = ((a as f32 + 0.5) / m as f32 - 0.5) * hi;
                    let dz = ((b as f32 + 0.5) / m as f32 - 0.5) * hi;
                    let (nx, nz) = (x - dx, z - dz);
                    let l = nx.hypot(nz);
                    if l == 0.0 {
                        continue;
                    }
                    let c = l.clamp(lo, hi) / l;
                    let (nx, nz) = (nx * c, nz * c);
                    row[at(l)] += 1.0;
                    for &e in &ease {
                        let bl = (x + (nx - x) * e).hypot(z + (nz - z) * e);
                        br[at(bl.clamp(lo, hi))] += 1.0 / tf as f32;
                    }
                    tot += 1.0;
                }
            }
        }
        row.iter_mut().for_each(|p| *p /= tot.max(f32::EPSILON));
        br.iter_mut().for_each(|p| *p /= tot.max(f32::EPSILON));
        step.push(row);
        blend.push(br);
    }
    WindChain { step, blend }
}

/// each bin's length: the interior bins' centres, then min and max
fn wind_vals((lo, hi): (f32, f32), len: usize) -> Vec<f32> {
    let n = len - 2;
    let w = (hi - lo) / n as f32;
    (0..n).map(|i| lo + (i as f32 + 0.5) * w).chain([lo, hi]).collect()
}

/// the bin a length now falls in (`wind_chain`'s layout)
pub fn wind_bin((lo, hi): (f32, f32), len: usize, l: f32) -> usize {
    let n = len - 2;
    if l <= lo {
        n
    } else if l >= hi {
        n + 1
    } else {
        (((l - lo) / ((hi - lo) / n as f32).max(f32::EPSILON)) as usize).min(n - 1)
    }
}

/// E[min(r, cap)] over `steps` of the chain from bin `bin`, each step's frames as the engine blends them (`blend`)
pub fn wind_forecast(chain: &WindChain, (lo, hi): (f32, f32), bin: usize, steps: usize, cap: f32) -> f32 {
    let len = chain.step.len();
    let val = wind_vals((lo, hi), len);
    let during: Vec<f32> =
        chain.blend.iter().map(|b| b.iter().zip(&val).map(|(q, v)| q * v.min(cap)).sum::<f32>()).collect();
    let mut p = vec![0.0f32; len];
    p[bin] = 1.0;
    let mut sum = 0.0;
    for _ in 0..steps {
        sum += p.iter().zip(&during).map(|(a, b)| a * b).sum::<f32>();
        let mut q = vec![0.0f32; len];
        for (i, pi) in p.iter().enumerate().filter(|(_, pi)| **pi > 0.0) {
            for (j, t) in chain.step[i].iter().enumerate() {
                q[j] += pi * t;
            }
        }
        p = q;
    }
    sum / steps as f32
}

#[cfg(test)]
mod wind_tests {
    use super::*;
    #[test]
    fn chain_resolution_and_mean() {
        // the stationary mean on 1..19 (the walk run long) holds at twice the resolution, and sits near the ~14.2 the
        // engine's walk gives when sampled (2026-12-04)
        let a = wind_chain((1.0, 19.0), 2.0);
        let b = wind_chain((1.0, 19.0), 4.0);
        let ma = wind_forecast(&a, (1.0, 19.0), wind_bin((1.0, 19.0), a.step.len(), 10.0), 400, f32::INFINITY);
        let mb = wind_forecast(&b, (1.0, 19.0), wind_bin((1.0, 19.0), b.step.len(), 10.0), 400, f32::INFINITY);
        assert!((ma - mb).abs() < 0.05, "{ma} {mb}");
        assert!((ma - 14.2).abs() < 0.6, "{ma}");
        // from a calm reading the next minute is below the mean, from a gale above
        assert!(wind_forecast(&a, (1.0, 19.0), wind_bin((1.0, 19.0), a.step.len(), 1.0), 4, f32::INFINITY) < ma);
        assert!(wind_forecast(&a, (1.0, 19.0), wind_bin((1.0, 19.0), a.step.len(), 19.0), 4, f32::INFINITY) > ma);
    }
}
