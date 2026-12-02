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
/// Game command ids (engine Sim/Units/CommandAI/Command.h and BAR's gadgets).
pub const CMD_ATTACK: i32 = 20;
/// engine command ids (Sim/Units/CommandAI/Command.h)
pub const CMD_GUARD: i32 = 25;
pub const CMD_REPAIR: i32 = 40;
pub const CMD_STOCKPILE: i32 = 100;
pub const CMD_MANUALFIRE: i32 = 105;
pub const CMD_TRAJECTORY: i32 = 120;
pub const CMD_UNIT_SET_TARGET: i32 = 34923;
pub const CMD_WANT_CLOAK: i32 = 37382;
pub const CMD_BAR_PRIORITY: i32 = 34571;
/// "No time-out" as the engine reads it (AISCommands.h: timeOut = INT_MAX).
const NO_TIMEOUT: c_int = c_int::MAX;

pub struct Game {
    pub id: c_int,
    pub cb: &'static SSkirmishAICallback,
    pub team: c_int,
    pub ally: c_int,
    pub res_m: c_int,
    pub res_e: c_int,
    pub frame: i32,
    ids: Vec<c_int>,
    /// `can_build_at`'s answers this frame (`build_frame`): the ground's blocking changes only as the sim steps or a unit
    /// is created or dies (`forget_sites`). Asked again for every metal spot of every lab site and builder, 619k callbacks
    /// a game minute (rs264 decide 12:00: 623 ms in the replay alone)
    build_seen: std::cell::RefCell<crate::det::HashMap<(c_int, u32, u32, i32), bool>>,
    build_frame: std::cell::Cell<i32>,
}

impl Game {
    pub fn new(id: c_int, cb: &'static SSkirmishAICallback) -> Game {
        let mut g = Game {
            id,
            cb,
            team: 0,
            ally: 0,
            res_m: 0,
            res_e: 1,
            frame: 0,
            ids: vec![0; 32768],
            build_seen: Default::default(),
            build_frame: std::cell::Cell::new(-1),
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
        let s = CString::new(msg.replace('\0', " ")).unwrap_or_default();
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

    pub fn command<T>(&self, to: c_int, topic: c_int, data: &mut T) -> c_int {
        cb!(
            self,
            Engine_handleCommand,
            to,
            -1,
            topic,
            data as *mut T as *mut c_void
        )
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
    /// Every enemy unit in our LOS or radar (the engine's own answer: what a player sees on screen).
    pub fn enemies_seen(&mut self) -> Vec<c_int> {
        self.list(|g, p, n| cb!(g, getEnemyUnitsInRadarAndLos, p, n))
    }
    /// Enemies in LOS only.
    pub fn enemies_los(&mut self) -> Vec<c_int> {
        self.list(|g, p, n| cb!(g, getEnemyUnits, p, n))
    }
    pub fn features_in(&mut self, p: Vec3, r: f32) -> Vec<c_int> {
        let mut a = p.arr();
        self.list(move |g, ids, n| cb!(g, getFeaturesIn, a.as_mut_ptr(), r, false, ids, n))
    }
    pub fn unit_def(&self, u: c_int) -> c_int {
        cb!(self, Unit_getDef, u)
    }
    pub fn unit_team(&self, u: c_int) -> c_int {
        cb!(self, Unit_getTeam, u)
    }
    pub fn unit_pos(&self, u: c_int) -> Vec3 {
        let mut a = [0f32; 3];
        cb!(self, Unit_getPos, u, a.as_mut_ptr());
        Vec3::of(a)
    }
    pub fn unit_vel(&self, u: c_int) -> Vec3 {
        let mut a = [0f32; 3];
        cb!(self, Unit_getVel, u, a.as_mut_ptr());
        Vec3::of(a)
    }
    pub fn unit_health(&self, u: c_int) -> f32 {
        cb!(self, Unit_getHealth, u)
    }
    /// The frame each weapon of a unit last fired: the frame it is reloaded again less its reload time (the engine's
    /// `reloadStatus`); only our own units' weapons are readable. Exposed for the micro check (EVENT_WEAPON_FIRED
    /// comes only for manual-fire weapons, the D-Gun: `microFired` counted D-Gun shots)
    pub fn unit_last_shot(&self, u: c_int) -> i32 {
        let n: c_int = cb!(self, Unit_getWeapons, u);
        (0..n)
            .map(|w| {
                let r: c_int = cb!(self, Unit_Weapon_getReloadFrame, u, w);
                let t: c_int = cb!(self, Unit_Weapon_getReloadTime, u, w);
                if r < 0 {
                    i32::MIN
                } else {
                    r - t
                }
            })
            .max()
            .unwrap_or(i32::MIN)
    }
    /// The share of the unit an enemy has captured so far (0..1; at 1 it changes team)
    pub fn unit_capture_progress(&self, u: c_int) -> f32 {
        cb!(self, Unit_getCaptureProgress, u)
    }
    pub fn unit_max_health(&self, u: c_int) -> f32 {
        cb!(self, Unit_getMaxHealth, u)
    }
    pub fn unit_progress(&self, u: c_int) -> f32 {
        cb!(self, Unit_getBuildProgress, u)
    }
    pub fn unit_being_built(&self, u: c_int) -> bool {
        cb!(self, Unit_isBeingBuilt, u)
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
        cb!(self, Unit_getBuildingFacing, u)
    }
    /// The engine's slope map: squares of 16 elmos (half the heightmap's), row by row, and the row's width.
    pub fn slope_map(&self) -> (Vec<f32>, usize) {
        let w = (cb!(self, Map_getWidth) / 2).max(0) as usize;
        let h = (cb!(self, Map_getHeight) / 2).max(0) as usize;
        let mut v = vec![0f32; w * h];
        let n = cb!(self, Map_getSlopeMap, v.as_mut_ptr(), v.len() as c_int).max(0) as usize;
        v.truncate(n);
        (v, w)
    }
    pub fn unit_order_count(&self, u: c_int) -> i32 {
        cb!(self, Unit_getCurrentCommands, u)
    }
    pub fn unit_resource_use(&self, u: c_int, res: c_int) -> f32 {
        cb!(self, Unit_getResourceUse, u, res)
    }
    /// What the unit makes of a resource this moment: its own make, plus what it reclaims.
    pub fn unit_resource_make(&self, u: c_int, res: c_int) -> f32 {
        cb!(self, Unit_getResourceMake, u, res)
    }

    // ---- economy -----------------------------------------------------------------------------------------------
    pub fn current(&self, res: c_int) -> f32 {
        cb!(self, Economy_getCurrent, res)
    }
    pub fn income(&self, res: c_int) -> f32 {
        cb!(self, Economy_getIncome, res)
    }
    pub fn usage(&self, res: c_int) -> f32 {
        cb!(self, Economy_getUsage, res)
    }
    pub fn storage(&self, res: c_int) -> f32 {
        cb!(self, Economy_getStorage, res)
    }
    pub fn pull(&self, res: c_int) -> f32 {
        cb!(self, Economy_getPull, res)
    }
    pub fn team_income(&self, team: c_int, res: c_int) -> f32 {
        cb!(self, Game_getTeamResourceIncome, team, res)
    }

    // ---- map ---------------------------------------------------------------------------------------------------
    pub fn map_size(&self) -> (f32, f32) {
        // the engine counts heightmap squares of 8 elmos
        (
            cb!(self, Map_getWidth) as f32 * 8.0,
            cb!(self, Map_getHeight) as f32 * 8.0,
        )
    }
    pub fn map_name(&self) -> String {
        cstr(cb!(self, Map_getName))
    }
    pub fn elevation(&self, x: f32, z: f32) -> f32 {
        cb!(self, Map_getElevationAt, x, z)
    }
    pub fn wind(&self) -> (f32, f32) {
        (cb!(self, Map_getMinWind), cb!(self, Map_getMaxWind))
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
    pub fn tidal(&self) -> f32 {
        cb!(self, Map_getTidalStrength)
    }
    pub fn gravity(&self) -> f32 {
        cb!(self, Map_getGravity)
    }
    pub fn extractor_radius(&self) -> f32 {
        cb!(self, Map_getExtractorRadius, self.res_m)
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
    pub fn can_build_at(&self, def: c_int, p: Vec3, facing: i32) -> bool {
        if self.build_frame.get() != self.frame {
            self.forget_sites();
            self.build_frame.set(self.frame);
        }
        let key = (def, p.x.to_bits(), p.z.to_bits(), facing);
        if let Some(&ok) = self.build_seen.borrow().get(&key) {
            return ok;
        }
        let mut a = p.arr();
        let ok = cb!(self, Map_isPossibleToBuildAt, def, a.as_mut_ptr(), facing);
        self.build_seen.borrow_mut().insert(key, ok);
        ok
    }

    /// Drop `can_build_at`'s answers: a unit was created or died, and the ground it blocks with it.
    pub fn forget_sites(&self) {
        self.build_seen.borrow_mut().clear();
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
        if o[0] < 0.0 {
            None
        } else {
            Some(Vec3::of(o))
        }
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

    // ---- features ----------------------------------------------------------------------------------------------
    pub fn feature_pos(&self, f: c_int) -> Vec3 {
        let mut a = [0f32; 3];
        cb!(self, Feature_getPosition, f, a.as_mut_ptr());
        Vec3::of(a)
    }
    /// What reclaiming the feature yields now (metal, energy).
    pub fn feature_value(&self, f: c_int) -> (f32, f32) {
        let fd = cb!(self, Feature_getDef, f);
        let left = cb!(self, Feature_getReclaimLeft, f);
        (
            cb!(self, FeatureDef_getContainedResource, fd, self.res_m) * left,
            cb!(self, FeatureDef_getContainedResource, fd, self.res_e) * left,
        )
    }
    /// The feature's reclaim time left (engine: the def's reclaim time x the share still to reclaim); a builder takes
    /// this over its reclaim speed in seconds.
    pub fn feature_reclaim_time(&self, f: c_int) -> f32 {
        let fd = cb!(self, Feature_getDef, f);
        cb!(self, FeatureDef_getReclaimTime, fd) * cb!(self, Feature_getReclaimLeft, f)
    }
    pub fn feature_rez_def(&self, f: c_int) -> c_int {
        cb!(self, Feature_getResurrectDef, f)
    }

    // ---- orders ------------------------------------------------------------------------------------------------
    pub fn build(&self, u: c_int, def: c_int, p: Vec3, facing: i32, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SBuildUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toBuildUnitDefId: def,
            buildPos_posF3: a.as_mut_ptr(),
            facing,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_BUILD, &mut c)
    }
    /// A factory's order to make one unit: at the factory's own position and with no facing, as the engine's factory
    /// AI takes it (a made-up position made the order a no-op: rs010/rs011 labs ordered every 4 s built nothing).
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
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_BUILD, &mut c)
    }
    pub fn stop(&self, u: c_int) -> c_int {
        let mut c = SStopUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_STOP, &mut c)
    }
    pub fn move_to(&self, u: c_int, p: Vec3, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SMoveUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toPos_posF3: a.as_mut_ptr(),
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_MOVE, &mut c)
    }
    pub fn fight_to(&self, u: c_int, p: Vec3, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SFightUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toPos_posF3: a.as_mut_ptr(),
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_FIGHT, &mut c)
    }
    pub fn patrol_to(&self, u: c_int, p: Vec3, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SPatrolUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toPos_posF3: a.as_mut_ptr(),
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_PATROL, &mut c)
    }
    pub fn attack(&self, u: c_int, target: c_int, opt: i16) -> c_int {
        let mut c = SAttackUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toAttackUnitId: target,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_ATTACK, &mut c)
    }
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
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_ATTACK_AREA, &mut c)
    }
    pub fn guard(&self, u: c_int, target: c_int, opt: i16) -> c_int {
        let mut c = SGuardUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toGuardUnitId: target,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_GUARD, &mut c)
    }
    pub fn repair(&self, u: c_int, target: c_int, opt: i16) -> c_int {
        let mut c = SRepairUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toRepairUnitId: target,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_REPAIR, &mut c)
    }
    pub fn reclaim_unit(&self, u: c_int, target: c_int, opt: i16) -> c_int {
        let mut c = SReclaimUnitUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toReclaimUnitId: target,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_RECLAIM_UNIT, &mut c)
    }
    pub fn reclaim_feature(&self, u: c_int, f: c_int, opt: i16) -> c_int {
        let mut c = SReclaimFeatureUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            toReclaimFeatureId: f,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_RECLAIM_FEATURE, &mut c)
    }
    pub fn reclaim_area(&self, u: c_int, p: Vec3, r: f32, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SReclaimAreaUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            pos_posF3: a.as_mut_ptr(),
            radius: r,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_RECLAIM_AREA, &mut c)
    }
    pub fn resurrect_area(&self, u: c_int, p: Vec3, r: f32, opt: i16) -> c_int {
        let mut a = p.arr();
        let mut c = SResurrectAreaUnitCommand {
            unitId: u,
            groupId: -1,
            options: opt,
            timeOut: NO_TIMEOUT,
            pos_posF3: a.as_mut_ptr(),
            radius: r,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_RESURRECT_AREA, &mut c)
    }
    pub fn dgun(&self, u: c_int, target: c_int) -> c_int {
        let mut c = SDGunUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            toAttackUnitId: target,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_D_GUN, &mut c)
    }
    pub fn dgun_pos(&self, u: c_int, p: Vec3) -> c_int {
        let mut a = p.arr();
        let mut c = SDGunPosUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            pos_posF3: a.as_mut_ptr(),
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_D_GUN_POS, &mut c)
    }
    pub fn fire_state(&self, u: c_int, s: i32) -> c_int {
        let mut c = SSetFireStateUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            fireState: s,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_SET_FIRE_STATE, &mut c)
    }
    pub fn move_state(&self, u: c_int, s: i32) -> c_int {
        let mut c = SSetMoveStateUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            moveState: s,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_SET_MOVE_STATE, &mut c)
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
    pub fn on_off(&self, u: c_int, on: bool) -> c_int {
        let mut c = SSetOnOffUnitCommand {
            unitId: u,
            groupId: -1,
            options: 0,
            timeOut: NO_TIMEOUT,
            on,
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_SET_ON_OFF, &mut c)
    }
    /// A game command by id with parameters (stockpile, trajectory, ... the commands without a struct of their own).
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
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_UNIT_CUSTOM, &mut c)
    }
    pub fn send_start(&self, p: Vec3) -> c_int {
        let mut a = p.arr();
        let mut c = SSendStartPosCommand {
            ready: true,
            pos_posF3: a.as_mut_ptr(),
        };
        self.command(COMMAND_TO_ID_ENGINE, COMMAND_SEND_START_POS, &mut c)
    }
}
