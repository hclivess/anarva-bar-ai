//! A game played in memory: the engine's part, modelled, so the real brain plays without the engine (owner, 2026-12-03:
//! "YOU KNOW THE MAP, YOU KNOW YOUR DECISION TREE, YOU MUST SIMULATE IT ... OR PLAY AGAINST YOURSELF" / "WITHOUT EVER
//! STARTING THE GAME"). The brain asks its questions and gives its orders through the same table as live
//! (`tape::open_world`); this world answers them and plays the orders out frame by frame.
//!
//! The fixed facts (unit and weapon defs, the map's size, ground, metal spots, wind range, the converter level, the
//! setup) are read from a recorded tape: the engine's own answers. The rest is played by the engine's rules, each
//! written next to its code with where it comes from:
//!   - economy: a unit's make and upkeep, extraction as the def's share times the spot's metal (e2e003: three
//!     extractors' `Unit_getResourceMake` within 0.7% of it), the wind as the engine walks it (every 15 s the last
//!     vector pushed by (rand-0.5)*most and clamped to [least, most], smoothstep between: Recoil `EnvResourceHandler`),
//!     answered to `Map_getCurWind` and capped by the generator, BAR's converters above the team's `mmLevel`, stores capped;
//!   - building: a builder in reach (its build distance and the target's radius) adds build power x 1/buildTime a
//!     second and takes cost x the same share, a step taken only when the team holds both (Recoil `CBuilder`: no
//!     resources, no progress);
//!   - labs: one unit at a time at the lab, out in front when done;
//!   - reclaim of a unit: the reclaimer's `reclaim_speed` x 1/buildTime a second, the health going with it, the whole metal
//!     cost back at the end and no energy (BAR `modrules.lua` `unitMethod = 1`; Recoil `CUnit::AddBuildPower`);
//!   - movement: straight at the def's speed;
//!   - sight: an enemy is seen within the line of sight of a finished unit of ours, on radar within its radar range;
//!   - the end: a team with no commander alive (`customParams.iscommander`) is out, as under the game's
//!     `deathmode=com` (`World::alive_teams`; `examples/play.rs` writes the harness's result lines and stops);
//!   - combat: each finished armed unit fires each weapon when reloaded at the enemy in range the engine would pick
//!     (`pick_value`: nearness, hp, damage and worth), the weapon's damage to the target's armour class times its salvo.
//!
//!   - wrecks: a unit dies into its def's wreck (`UnitDef_getWreckName`: its metal and energy, its reclaim time);
//!     reclaimed at the builder's `reclaim_speed` / reclaim time a second, its resources back step by step to the store's
//!     room; raised at `rez_speed` / the unit's buildTime a second, each step paying the unit's energy x
//!     `Mod_getResurrectEnergyCostFactor` through the builders' flows (in use and pull, cut youngest first, as Recoil's
//!     `UseEnergy`), and the unit standing up whole at the end;
//!
//! Not modelled, so not to be judged here (docs/wiki/models.md, *The world model*): rocks and trees (only wrecks are features), the
//! curve of a turn (its time is) and the slowing at a path's bends, own units and ground in a shot's way, a
//! barrel's rise and the turret speeds only a unit's script holds, units pushing each other, terrain slope at build sites, water, air, stockpiles, the commander's D-gun, transports.
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::os::raw::{c_int, c_void};
use std::rc::Rc;

use crate::det::HashMap;
use crate::ffi::commands::*;

/// The engine's command ids as a unit's queue reads them (Recoil `Sim/Units/CommandAI/Command.h`)
const CMD_STOP: i32 = 0;
const CMD_REMOVE: i32 = 2;
const CMD_WAIT: i32 = 5;
const CMD_MOVE: i32 = 10;
const CMD_PATROL: i32 = 15;
const CMD_FIGHT: i32 = 16;
const CMD_ATTACK: i32 = 20;
const CMD_GUARD: i32 = 25;
const CMD_REPAIR: i32 = 40;
const CMD_RECLAIM: i32 = 90;
const CMD_RESURRECT: i32 = 125;
/// a feature in an order's parameter: its id past the units' (Recoil `GlobalConstants.h` `MAX_UNITS`; the engine adds its
/// game's unit limit, at most this)
const MAX_UNITS: f64 = 32000.0;
/// 30 frames a game second (engine fact)
const FPS: f32 = 30.0;
/// the map's square (elmos): build positions and footprints are counted in them (engine fact, `SQUARE_SIZE`)
const SQ: f32 = 8.0;

// ---- the fixed facts, from a tape ---------------------------------------------------------------------------------

/// The answers a tape holds, the last one per question: the fixed facts are the same in every game on the map
pub struct Facts {
    /// sorted, so a question asked with a buffer is found by its prefix in one range lookup: scanned key by key, each
    /// def the world read cost ~6 ms of the tape's ~80k keys, 1.3 s before the first frame (2026-12-07)
    last: std::collections::BTreeMap<String, String>,
    /// the feature defs by name, as the brain read them at load (`FeatureDef_getName`): a unit's wreck is found by its name
    feat_by_name: HashMap<String, i32>,
    /// each taped unit's first answered position, in the tape's order (`Unit_getPos`: the engine's mid position)
    first_pos: Vec<(i32, [f32; 3])>,
}

fn fields(a: &str) -> Vec<&str> {
    a.split('\t').filter(|f| !f.is_empty()).collect()
}
fn num_of(f: &str) -> f64 {
    f.get(1..).and_then(|r| r.trim_end_matches('d').parse().ok()).unwrap_or(0.0)
}
fn arr_of(f: &str) -> Vec<f64> {
    f.get(1..).unwrap_or("").split(' ').filter_map(|x| x.trim_end_matches('d').parse().ok()).collect()
}
fn strs_of(f: &str) -> Vec<String> {
    let r = f.get(1..).unwrap_or("");
    if r.is_empty() {
        Vec::new()
    } else {
        r.split('\x1e').map(String::from).collect()
    }
}
fn fmt(x: f64) -> String {
    format!("{}", x as f32)
}
fn n(x: f64) -> String {
    format!("n{}", fmt(x))
}
fn a(v: &[f64]) -> String {
    let s: Vec<String> = v.iter().map(|x| fmt(*x)).collect();
    format!("a{}", s.join(" "))
}

impl Facts {
    pub fn load(path: &str) -> std::io::Result<Facts> {
        let text = std::fs::read_to_string(path)?;
        let mut keys: HashMap<u32, String> = HashMap::default();
        let mut last: std::collections::BTreeMap<String, String> = Default::default();
        let mut first_pos: Vec<(i32, [f32; 3])> = Vec::new();
        let mut placed: std::collections::BTreeSet<i32> = Default::default();
        for l in text.lines() {
            if let Some(r) = l.strip_prefix("D ") {
                if let Some((i, k)) = r.split_once(' ') {
                    if let Ok(i) = i.parse() {
                        keys.insert(i, k.to_string());
                    }
                }
            } else if let Some(r) = l.strip_prefix("K ") {
                let mut w = r.splitn(3, ' ');
                if let (Some(i), Some(_), Some(ans)) = (w.next(), w.next(), w.next()) {
                    if let Some(k) = i.parse().ok().and_then(|i: u32| keys.get(&i)) {
                        if let Some(u) = k.strip_prefix("Unit_getPos ").and_then(|u| u.parse::<i32>().ok()) {
                            let p = arr_of(ans);
                            if p.len() == 3 && placed.insert(u) {
                                first_pos.push((u, [p[0] as f32, p[1] as f32, p[2] as f32]));
                            }
                        }
                        last.insert(k.clone(), ans.to_string());
                    }
                }
            }
        }
        let feat_by_name = last
            .range::<str, _>((std::ops::Bound::Included("FeatureDef_getName "), std::ops::Bound::Unbounded))
            .take_while(|(k, _)| k.starts_with("FeatureDef_getName "))
            .filter_map(|(k, a)| {
                let fd = k.rsplit(' ').next()?.parse().ok()?;
                Some((fields(a).first()?.get(1..)?.to_string(), fd))
            })
            .collect();
        Ok(Facts { last, feat_by_name, first_pos })
    }
    pub fn get(&self, k: &str) -> Option<&String> {
        self.last.get(k)
    }
    fn n(&self, k: &str) -> f64 {
        self.last.get(k).and_then(|a| fields(a).first().map(|f| num_of(f))).unwrap_or(0.0)
    }
    /// the answers whose question starts with `prefix`, in key order
    fn prefixed<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = (&'a String, &'a String)> + 'a {
        self.last.range::<str, _>((std::ops::Bound::Included(prefix), std::ops::Bound::Unbounded)).take_while(move |(k, _)| k.starts_with(prefix))
    }
    /// an array answer asked with a buffer: the one key starting with `prefix`
    fn arr_prefix(&self, prefix: &str) -> Vec<f64> {
        self.prefixed(prefix).last().and_then(|(_, a)| fields(a).first().map(|f| arr_of(f))).unwrap_or_default()
    }
}

/// The engine's wind state (`EnvResourceHandler`: curWindVec, oldWindVec, newWindVec, windDirTimer), xz
#[derive(Clone, Copy, Default, Debug)]
pub struct WindWalk {
    pub vec: [f32; 2],
    pub old: [f32; 2],
    pub new: [f32; 2],
    pub timer: i32,
}

/// Frames the game copy running the AI is behind the server at frame `f`: straight between the points given, the first
/// and the last held outside them (`Play::order_lag`)
fn lag_at(lag: &[(i32, i32)], f: i32) -> i32 {
    let i = lag.partition_point(|p| p.0 <= f);
    match (i.checked_sub(1).map(|j| lag[j]), lag.get(i)) {
        (Some(a), Some(b)) => a.1 + ((b.1 - a.1) as i64 * (f - a.0) as i64 / (b.0 - a.0) as i64) as i32,
        (Some(a), None) => a.1,
        (None, Some(b)) => b.1,
        (None, None) => 0,
    }
}
/// Recoil `EnvResourceHandler::Update`, one frame: every WIND_UPDATE_RATE (15 s) a new target, the last one pushed by
/// (rand-0.5)*most on x and z and its length clamped to [least, most]; between, a smoothstep blend. `rand` is the
/// engine's `gsRNG.NextFloat` in [0, 1). The strength now, None when the map has no wind. Checked against the engine's
/// own code by `tools/parity.py`
pub fn wind_step((lo, hi): (f32, f32), w: &mut WindWalk, rand: &mut impl FnMut() -> f32) -> Option<f32> {
    if hi <= 0.0 {
        return None;
    }
    let rate = 15 * FPS as i32;
    if w.timer == 0 {
        w.old = w.vec;
        let mut v = w.old;
        let mut l = 0.0f32;
        while l == 0.0 {
            v[0] -= (rand() - 0.5) * hi;
            v[1] -= (rand() - 0.5) * hi;
            l = (v[0] * v[0] + v[1] * v[1]).sqrt();
        }
        let c = l.clamp(lo, hi);
        w.new = [v[0] / l * c, v[1] / l * c];
    }
    let t = (w.timer as f32 / rate as f32).clamp(0.0, 1.0);
    let m = t * t * (3.0 - 2.0 * t);
    let v = [w.old[0] + (w.new[0] - w.old[0]) * m, w.old[1] + (w.new[1] - w.old[1]) * m];
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    let c = l.clamp(lo, hi);
    w.vec = if l > 0.0 { [v[0] / l * c, v[1] / l * c] } else { v };
    w.timer = (w.timer + 1) % (rate + 1);
    Some(c)
}

/// The flight of a shot, by the engine's weapon type
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Path {
    /// there at once: a beam, lightning, a rifle (`GetPredictedImpactTime` 0)
    #[default]
    Beam,
    /// straight at its speed: lasers, guns, flames, missiles that don't track
    Flat,
    /// a cannon's low arc, and its high one (`highTrajectory` 1; 2 is the unit's switch, low until pressed)
    Low,
    High,
    /// a tracking missile: it comes down where its target is by then
    Seek,
}

/// A shot in the air (`World::fire`), landing at `due` (`World::land`)
#[derive(Clone, Debug)]
struct Shell {
    due: i32,
    /// a tracking missile out of burn at this frame flies on to where its target was then
    steers_to: i32,
    from: [f32; 3],
    at: [f32; 3],
    /// along the ground and up, elmos a frame, at launch (a cannon's arc)
    go: [f32; 2],
    tgt: i32,
    flies: bool,
    by: i32,
    team: i32,
    df: Rc<Def>,
    w: usize,
    /// what the target did when it was shot at: `m` moved, `s` stood, `b` a building; and the frame of the shot (truth)
    was: char,
    shot: i32,
}

#[derive(Clone, Default, Debug)]
pub struct Wpn {
    pub def: i32,
    pub range: f32,
    /// frames between salvos
    pub reload: i32,
    pub salvo: f32,
    pub dmg: Vec<f64>,
    /// `proximityPriority`, the weight of nearness in the engine's pick (a tape without it: the engine's default, 1)
    pub proximity: f32,
    /// energy a salvo takes from the team's store (`WeaponDef_getCost w 1`, the def's `energypershot`): Recoil
    /// `CWeapon::UpdateFire` fires only when the team has it (`HaveResources`) and then takes it (`UseResources`).
    /// Left out, every shot was free in memory (owner, 2026-12-08: "some armada units draw energy firing")
    pub cost_e: f32,
    /// a manual-fire weapon (`WeaponDef_isManualFire`, the commander's D-gun): Recoil `CWeapon::TestTarget` lets it aim
    /// only under a manual-fire order (`isManualFire`) and only at that order's target, and every other weapon of a unit
    /// able to fire manually never under one. Read as a gun, the commander's D-gun (`armcom_disintegrator`, 500 energy
    /// a shot) fired on its own 10 times in a game in memory, and the one D-gun order the Brain sent was dropped: the
    /// order never ended, the D-gun's hold on the commander (`Brain::take`) refused every job after it, and the
    /// commander stood idle till dead (sim rw2 f=27615-27720, the idle stop at 15:24)
    pub manual: bool,
    /// the target categories the mount may fire on (`UnitDef_WeaponMount_getOnlyTargetCategory`, the def's
    /// `onlytargetcategory`), against a target def's `category`: Recoil `CWeapon::TestTarget` refuses a unit whose
    /// category shares no bit with it. Unread, every gun hit every unit: Bladewings (`only_target=128`) and Pawns shot
    /// Banshees (category 5242, the air bit 4096 not in 128) and about 70 Banshees died over the base 13:00-27:00 (sim
    /// gate, 2026-12-11). A tape without it: every category (-1)
    pub only: i32,
    /// a paralyzer's stun time, seconds (`WeaponDef_Damage_getParalyzeDamageTime`, when `WeaponDef_isParalyzer`): its
    /// damage stuns and never kills (`CUnit::DoDamage`). 0: a weapon that hurts. Read as damage, the Bladewing's 600-point
    /// lyzer killed what it only stuns (sim gate, 2026-12-11)
    pub para: f32,
    /// seconds a shot flies to its def range (`WeaponDef_getRange` / `WeaponDef_getProjectileSpeed`), and the blast it
    /// lands with (`WeaponDef_getAreaOfEffect`): a target moving at its speed drifts that far while the shot flies, and
    /// the shot lands in the share of that drift its body and the blast cover (the Brain's `defs::dodge`, the same rule).
    /// 0: a weapon that always lands (a beam, lightning, a rifle, a tracking missile, as `defs::weapon` reads them).
    /// Without it every shot hit at once: 30 Shadows (`corshad`, bombs at 234 a second from a 1,280 run) killed 131 of
    /// ours, constructors, Rovers and Pawns on the move among them, where the same-map winners' Shadows killed buildings
    /// (`runs/replays.db` dmg: 21 games, the largest victims Nano Turrets, fusions, the Gantry, winds; sim gate 2026-12-11)
    pub flight: f32,
    pub aoe: f32,
    /// the blast's falloff (`WeaponDef_getEdgeEffectiveness`), whether it hurts only what it hits
    /// (`WeaponDef_isImpactOnly`), and whether its shooter is spared (`isNoExplode` or `isNoSelfDamage`): `World::blast`
    pub edge: f32,
    pub impact_only: bool,
    pub spares_self: bool,
    /// how a shot flies (`World::fire`), as the engine's weapon types do: elmos a frame and a frame squared
    pub path: Path,
    /// most speed (`getProjectileSpeed`), speed at launch and its gain a frame (missiles), the fall (`getMyGravity`,
    /// else the map's)
    pub vel: f32,
    pub vel0: f32,
    pub acc: f32,
    pub grav: f32,
    /// the aim's scatter, standing and moving, and each shot's own (`getAccuracy`, `getMovingAccuracy`, `getSprayAngle`)
    pub scatter: [f32; 2],
    pub spray: f32,
    /// how well a moving target is led (`getPredictBoost`: 1 whole, 0 anywhere from none to twice) and the error its
    /// speed adds (`getTargetMoveError`)
    pub boost: f32,
    pub move_err: f32,
    /// a beam laser's fade: the least share it deals (`getMinIntensity`) and how much of the target's radius its reach
    /// gains (`getTargetBorder`). Recoil `CBeamLaser::FireInternal` deals `max(minIntensity, 1 - length / (2 * (range +
    /// radius * targetBorder)))` of its damage, the length from the muzzle to the body struck: a Grunt's laser lands 0.83
    /// of it at 107 elmos and 0.63-0.68 at 193 in the engine (runs/range0), where memory dealt it whole (0.997). None: no
    /// fade (every other kind, lightning and rifles too)
    pub fade: Option<(f32, f32)>,
    /// frames a tracking missile steers for, and frames a starburst climbs before it turns to its target
    pub steers: i32,
    pub climb: i32,
    /// a dropped weapon (`WeaponDef_isDropped`, a bomber's bomb): Recoil's `CBombDropper::TestTarget` takes no target
    /// in the air. Left to its category mask (NOTSUB, which fliers carry too), 30 Shadows bombed 76 of our Banshees in
    /// flight (sim gate 2026-12-11)
    pub dropped: bool,
    /// a torpedo launcher: takes no target out of the water (`aims_at`)
    pub torpedo: bool,
    /// its shot rolls along the ground (a D-gun)
    rolls: bool,
    /// the arc it may fire in: its middle off the hull's front (`UnitDef_WeaponMount_getMainDir`, radians) and the cosine
    /// of its half (`getMaxAngleDif`; -1: all round). Recoil `CWeapon::CheckTargetAngleConstraint`: a target outside is
    /// never taken. `armmart`, `armart` and `corwolv` hold 90 degrees either side: in 49 real games the
    /// `armmart` fired 14.8 a minute at foes within 45 degrees of its front and none past 135 (38% of its time in reach
    /// was past 90), where memory's fired all round (csh1-8)
    pub mid: f32,
    pub arc: f32,
    /// the turret's turn, radians a frame (`WeaponDef_getCustomParams` `turretspeedy`, degrees a second, set in the unit's
    /// script by BAR's gadget): the script's `AimWeapon` waits for the turn and only then may the gun fire. 0: the def
    /// names none (the number is in the script alone, unread here) and the turret is taken as there at once
    pub turn: f32,
    /// BAR's `sector_fire` (`unit_custom_weapons_behaviours.lua`, the Tremor's `max_range_reduction` 0.30 and
    /// `spread_angle` 22): each shell's ground speed, once fired, is cut to 1 - u^(1 + r) x r of itself and turned by up
    /// to half the angle either way, so it comes down short of its aim by up to r of the way and off its line. A shell
    /// that falls short lands among what stands between the gun and its target: our own front (owner, 2026-12-19: "you
    /// tend to wreck your own army with a tremor"). Unread, memory's Tremors landed every shell at their aim
    pub sector: Option<(f32, f32)>,
}

/// The game's `paralyzeDeclineRate` (BAR `gamedata/modrules.lua`, 40): a unit's paralyze damage falls by its health / 40 a
/// second (Recoil `CUnit::SlowUpdate`), and a paralyzer's stun piles up to its damage time past the health
/// (`CUnit::DoDamage`: at most health x (1 + time / 40))
const PARA_DECLINE: f32 = 40.0;

#[derive(Clone, Default, Debug)]
pub struct Def {
    pub name: String,
    /// how it closes when hit (a basic Solar Collector, `Shut`)
    pub shut: Option<Shut>,
    /// flanking (`UnitDef_FlankingBonus_*`): a tape from before 2026-12-04 has none, and a hit there is 1x
    pub flank: crate::flank::FlankDef,
    pub cost: [f32; 2],
    pub build_time: f32,
    pub build_speed: f32,
    /// how much ground it levels a second (`UnitDef_getTerraformSpeed`; BAR `alldefs_post.lua` sets it to 30 times the
    /// build power, which a tape from before it was asked stands in for)
    pub terra: f32,
    /// `UnitDef_getReclaimSpeed`: the build power a reclaim spends (BAR `modrules.lua` reclaim: `unitMethod = 1`, the
    /// whole unit taken at the end, `unitEfficiency = 1`, its metal cost back, `unitEnergyCostFactor = 0`)
    pub reclaim_speed: f32,
    /// a resurrector's speed (`UnitDef_getResurrectSpeed`, build power a second) when it can raise (`isAbleToResurrect`)
    pub rez_speed: f32,
    /// the corpse it leaves (its `_dead`, resurrectable: Recoil `CFeatureHandler::CreateWreckage` gives level 0 its unit
    /// def): the feature def, its metal and energy, and its reclaim time (the tape's, else the engine's default
    /// `(metal + energy) x 6`, `FeatureDefHandler`)
    pub wreck: Option<(i32, [f32; 2], f32)>,
    /// elmos a second
    pub speed: f32,
    /// the hull's turn, radians a frame (`UnitDef_getTurnRate`, 65536 a circle)
    pub turn: f32,
    /// its speed's gain, elmos a frame each frame (`UnitDef_getMaxAcceleration`)
    pub acc: f32,
    /// and its loss (`UnitDef_getMaxDeceleration`)
    pub dec: f32,
    /// the turn past which it slows to turn, radians, and the speed it never falls under while it does, elmos a frame (0
    /// for a unit that may turn on the spot: `turnInPlace`; Recoil `CGroundMoveType::ChangeSpeed`)
    pub wide: f32,
    pub crawl: f32,
    /// its move type in the engine's path finder (-1: none, a flier or a building): what ground it walks (`Ground`)
    pub path_type: i32,
    /// the engine's move facts that slow it on the ground (`ground::speed_mod`): slope modifier, speed class, the depth
    /// modifier per whole elmo of water (a tape without them: 0, -1/0, empty, and the ground slows nothing)
    pub slope_mod: f32,
    pub speed_class: i32,
    pub depth_mod: Vec<f32>,
    /// killed by a pulse (`customparams.juno_kill` or `mine`: BAR's `unit_juno_damage.lua`)
    pub pulse_kill: bool,
    /// a hand-fired, stockpiled pulse (a weapon named `*juno_pulse`, as the gadget knows it): its blast radius (the
    /// engine's damage area) and the seconds one stock takes
    pub pulse: Option<(f32, f32)>,
    /// whether it takes the D-gun's order (`UnitDef_canManualFire`): the commanders, not the Juno
    dguns: bool,
    pub make: [f32; 2],
    pub upkeep: [f32; 2],
    pub extracts: f32,
    pub storage: [f32; 2],
    pub health: f32,
    /// it flies (`UnitDef_isAbleToFly`): a bomb is never dropped on it (`Wpn::dropped`)
    pub flies: bool,
    /// health regained at each slow update, and on top once `idle_time` frames passed unhit and unbuilt (the engine's
    /// `autoHeal`, `idleAutoHeal`: per slow update as the callback gives them)
    pub heal: [f32; 2],
    pub idle_time: i32,
    /// the engine's worth of it as a target (`UnitDef_getPower`; a tape without it: the engine's default, metal + energy / 60)
    pub power: f32,
    /// footprint in squares
    pub xs: i32,
    pub zs: i32,
    /// its yard map unturned, one state a square (`build::offline_yard`, from the game's unit files); empty: all solid
    pub yard: Vec<u8>,
    pub build_dist: f32,
    pub radius: f32,
    pub wind: f32,
    pub builder: bool,
    pub mobile: bool,
    pub los: f32,
    pub radar: f32,
    /// the circle in which it hides its allies from radar (each allyteam jams its own units: BAR `modrules.lua`
    /// `separateJammers`)
    pub jammer: f32,
    /// its cloak (`UnitDef_isAbleToCloak`): the energy a second standing and moving, and the distance a foe's unit
    /// uncloaks it from (`getCloakCost`, `getCloakCostMoving`, `getDecloakDistance`)
    pub cloak: Option<(f32, f32, f32)>,
    /// off every foe's radar, cloaked or not (`UnitDef_isStealth`; Recoil `CLosHandler::InRadar`)
    pub stealth: bool,
    /// the water it needs under it (> 0: a ship or a tidal; the engine's "none" is -1e7)
    pub min_water: f32,
    /// stands only on a geothermal vent (unit fact, `UnitDef_isNeedGeo`)
    pub need_geo: bool,
    pub floater: bool,
    pub armor: usize,
    /// the def's category bits (`UnitDef_getCategory`), against a weapon's `only`; a tape without it: every bit (-1)
    pub category: i32,
    pub weapons: Vec<Wpn>,
    /// BAR converter: energy a second taken, metal per energy given
    pub conv: Option<(f32, f32)>,
    /// `customParams.iscommander`: a team with none alive is out under the game's `deathmode=com`
    /// (`tools/run_match.py`; BAR `game_end.lua`)
    pub commander: bool,
    /// what it builds (`UnitDef_getBuildOptions`) and its name as players read it: the page's unit snapshots mark a lab
    /// (an immobile builder of mobile units, as `defs.rs` tells one) and name each unit
    pub options: Vec<i32>,
    pub human: String,
}

fn load_def(f: &Facts, d: i32) -> Def {
    let g = |name: &str| f.n(&format!("UnitDef_{name} {d}")) as f32;
    let name: String =
        f.get(&format!("UnitDef_getName {d}")).and_then(|a| fields(a).first().map(|s| s[1..].to_string())).unwrap_or_default();
    let r = |name: &str, res: i32| f.n(&format!("UnitDef_{name} {d} {res}")) as f32;
    let pre = format!("UnitDef_getCustomParams {d} 1 ");
    let params: Vec<(String, String)> = f
        .prefixed(&pre)
        .next()
        .map(|(_, a)| {
            let fs = fields(a);
            let ks = fs.first().map(|x| strs_of(x)).unwrap_or_default();
            let vs = fs.get(1).map(|x| strs_of(x)).unwrap_or_default();
            ks.into_iter().zip(vs).collect()
        })
        .unwrap_or_default();
    let param = |k: &str| params.iter().find(|p| p.0 == k).and_then(|p| p.1.parse::<f32>().ok());
    let mounts = f.n(&format!("UnitDef_getWeaponMounts {d}")) as i32;
    let weapons = (0..mounts)
        .filter_map(|i| {
            let w = f.n(&format!("UnitDef_WeaponMount_getWeaponDef {d} {i}")) as i32;
            let kind = f.get(&format!("WeaponDef_getType {w}")).and_then(|a| fields(a).first().map(|s| s.get(1..).unwrap_or("").to_string())).unwrap_or_default();
            // the weapon's custom parameters, each asked by name (the tape holds the keys and the values side by side)
            let params: Vec<(String, String)> = f
                .prefixed(&format!("WeaponDef_getCustomParams {w} 1 "))
                .next()
                .and_then(|(_, a)| {
                    let fs = fields(a);
                    Some(strs_of(fs.first()?).into_iter().zip(strs_of(fs.get(1)?)).map(|(k, v)| (k.to_string(), v.to_string())).collect())
                })
                .unwrap_or_default();
            let param = |k: &str| params.iter().find(|p| p.0 == k).map(|p| p.1.clone());
            // the tapes hold no `WeaponDef_isDropped` (v1a35): a dropped weapon is told by its type, `AircraftBomb`
            // (Recoil `CBombDropper`); read by the missing callback alone, no bomb was ever dropped in memory and the
            // Shadows bombed from 1,280 away (sim gate 2026-12-11)
            let dropped = kind == "AircraftBomb" || f.n(&format!("WeaponDef_isDropped {w}")) != 0.0;
            // a dropped weapon (a bomber's `AircraftBomb`, `WeaponDef_isDropped`) has its def range only as the
            // distance the bomber starts its run from; the bomb hits where it falls, under the bomber, so its reach is
            // the blast's (`WeaponDef_getAreaOfEffect`, the engine's damageAreaOfEffect). Read as a gun, the bombers
            // parked at BARb's base struck our commander 1,263 away (bb2, 13:44)
            let range = if dropped {
                f.n(&format!("WeaponDef_getAreaOfEffect {w}")) as f32
            } else {
                f.n(&format!("WeaponDef_getRange {w}")) as f32
            };
            if range <= 0.0 {
                return None;
            }
            // an interceptor (the anti-nukes' rockets) fires at missiles in flight, never at a unit, and no missile flies
            // here: BARb's Citadel #9240 at (6656,512) killed our commander 6,600 away and the game was read as lost (sim
            // vi3 f=51776), another seven Fusion Reactors in a row (sim vh4). `defs.rs` had it since rb2a, the world not
            if f.n(&format!("WeaponDef_getInterceptor {w}")) != 0.0 {
                return None;
            }
            Some(Wpn {
                def: w,
                range,
                reload: ((f.n(&format!("WeaponDef_getReload {w}")) as f32) * FPS).round().max(1.0) as i32,
                salvo: crate::world::salvo(
                    f.n(&format!("WeaponDef_getSalvoSize {w}")) as i32,
                    f.n(&format!("WeaponDef_getProjectilesPerShot {w}")) as i32,
                ),
                dmg: f.arr_prefix(&format!("WeaponDef_Damage_getTypes {w} 1 ")),
                proximity: {
                    let k = format!("WeaponDef_getProximityPriority {w}");
                    f.get(&k).map(|_| f.n(&k) as f32).unwrap_or(1.0)
                },
                cost_e: f.n(&format!("WeaponDef_getCost {w} 1")) as f32,
                manual: f.n(&format!("WeaponDef_isManualFire {w}")) != 0.0,
                only: {
                    let k = format!("UnitDef_WeaponMount_getOnlyTargetCategory {d} {i}");
                    f.get(&k).map_or(-1, |_| f.n(&k) as i32)
                },
                para: if f.n(&format!("WeaponDef_isParalyzer {w}")) != 0.0 {
                    f.n(&format!("WeaponDef_Damage_getParalyzeDamageTime {w}")) as f32
                } else {
                    0.0
                },
                flight: {
                    let tracks = f.n(&format!("WeaponDef_isTracks {w}")) != 0.0;
                    let always = matches!(kind.as_str(), "BeamLaser" | "LightningCannon" | "Rifle")
                        || (tracks && matches!(kind.as_str(), "MissileLauncher" | "StarburstLauncher" | "TorpedoLauncher"));
                    let speed = f.n(&format!("WeaponDef_getProjectileSpeed {w}")) as f32 * FPS;
                    if always || speed <= 0.0 { 0.0 } else { f.n(&format!("WeaponDef_getRange {w}")) as f32 / speed }
                },
                aoe: f.n(&format!("WeaponDef_getAreaOfEffect {w}")) as f32,
                edge: f.n(&format!("WeaponDef_getEdgeEffectiveness {w}")) as f32,
                impact_only: f.n(&format!("WeaponDef_isImpactOnly {w}")) != 0.0,
                spares_self: f.n(&format!("WeaponDef_isNoExplode {w}")) != 0.0 || f.n(&format!("WeaponDef_isNoSelfDamage {w}")) != 0.0,
                dropped,
                torpedo: kind == "TorpedoLauncher",
                rolls: kind == "DGun",
                mid: {
                    let m = f.arr_prefix(&format!("UnitDef_WeaponMount_getMainDir {d} {i}"));
                    if m.len() >= 3 && (m[0] != 0.0 || m[2] != 0.0) { m[0].atan2(m[2]) as f32 } else { 0.0 }
                },
                arc: {
                    let k = format!("UnitDef_WeaponMount_getMaxAngleDif {d} {i}");
                    f.get(&k).map_or(-1.0, |_| f.n(&k) as f32)
                },
                turn: param("turretspeedy").and_then(|v| v.parse::<f32>().ok()).map_or(0.0, |v| v.to_radians() / FPS),
                // the gadget's clamps: the reduction to [0, 1], the angle in degrees
                sector: (param("speceffect").as_deref() == Some("sector_fire")).then(|| {
                    let red = param("max_range_reduction").and_then(|v| v.parse::<f32>().ok()).map_or(0.0, |v| v.clamp(0.0, 1.0));
                    let ang = param("spread_angle").and_then(|v| v.parse::<f32>().ok()).map_or(0.0, |v| v.to_radians());
                    (red, ang)
                }),
                path: {
                    let tracks = f.n(&format!("WeaponDef_isTracks {w}")) != 0.0;
                    match kind.as_str() {
                        "BeamLaser" | "LightningCannon" | "Rifle" => Path::Beam,
                        "Cannon" if f.n(&format!("WeaponDef_getHighTrajectory {w}")) == 1.0 => Path::High,
                        "Cannon" => Path::Low,
                        "MissileLauncher" | "StarburstLauncher" | "TorpedoLauncher" if tracks => Path::Seek,
                        _ => Path::Flat,
                    }
                },
                vel: f.n(&format!("WeaponDef_getProjectileSpeed {w}")) as f32,
                vel0: f.n(&format!("WeaponDef_getStartVelocity {w}")) as f32,
                acc: if matches!(kind.as_str(), "MissileLauncher" | "StarburstLauncher" | "TorpedoLauncher") {
                    f.n(&format!("WeaponDef_getWeaponAcceleration {w}")) as f32
                } else {
                    0.0
                },
                grav: {
                    let own = f.n(&format!("WeaponDef_getMyGravity {w}")) as f32;
                    if own > 0.0 { own } else { f.n("Map_getGravity") as f32 / (FPS * FPS) }
                },
                scatter: [f.n(&format!("WeaponDef_getAccuracy {w}")) as f32, f.n(&format!("WeaponDef_getMovingAccuracy {w}")) as f32],
                spray: f.n(&format!("WeaponDef_getSprayAngle {w}")) as f32,
                boost: f.n(&format!("WeaponDef_getPredictBoost {w}")) as f32,
                move_err: f.n(&format!("WeaponDef_getTargetMoveError {w}")) as f32,
                fade: (kind == "BeamLaser").then(|| {
                    let border = format!("WeaponDef_getTargetBorder {w}");
                    (f.n(&format!("WeaponDef_getMinIntensity {w}")) as f32, f.get(&border).map_or(0.0, |_| f.n(&border) as f32))
                }),
                steers: {
                    // `CMissileLauncher::FireImpl`: its flight time, else its range at full speed
                    let t = f.n(&format!("WeaponDef_getFlightTime {w}"));
                    if t > 0.0 { t as i32 } else { (f.n(&format!("WeaponDef_getRange {w}")) / f.n(&format!("WeaponDef_getProjectileSpeed {w}")).max(0.001)).ceil() as i32 }
                },
                climb: if kind == "StarburstLauncher" { (f.n(&format!("WeaponDef_getUpTime {w}")) as f32 * FPS) as i32 } else { 0 },
            })
        })
        .collect();
    // the unit's own word on the D-gun order; a tape without it: any weapon fired by hand that is not stockpiled
    let dguns = match f.get(&format!("UnitDef_canManualFire {d}")) {
        Some(_) => f.n(&format!("UnitDef_canManualFire {d}")) != 0.0,
        None => (0..mounts).any(|i| {
            let w = f.n(&format!("UnitDef_WeaponMount_getWeaponDef {d} {i}")) as i32;
            f.n(&format!("WeaponDef_isManualFire {w}")) != 0.0 && f.n(&format!("WeaponDef_isStockpileable {w}")) == 0.0
        }),
    };
    let pulse = (0..mounts).find_map(|i| {
        let w = f.n(&format!("UnitDef_WeaponMount_getWeaponDef {d} {i}")) as i32;
        let name = f.get(&format!("WeaponDef_getName {w}")).and_then(|a| fields(a).first().map(|s| s.get(1..).unwrap_or("").to_string())).unwrap_or_default();
        let manual = f.n(&format!("WeaponDef_isManualFire {w}")) != 0.0;
        let stock = f.n(&format!("WeaponDef_isStockpileable {w}")) != 0.0;
        (manual && stock && name.ends_with("juno_pulse")).then(|| {
            let t = (f.n(&format!("WeaponDef_getReload {w}")) as f32).max(f.n(&format!("WeaponDef_getStockpileTime {w}")) as f32 / FPS);
            (f.n(&format!("WeaponDef_getAreaOfEffect {w}")) as f32, t)
        })
    });
    // a fact this tape holds no answer for is the unit file's, never 0
    let has = |k: &str| f.get(&format!("UnitDef_{k} {d}")).is_some();
    let (file_dec, file_spot, file_crawl) = crate::build::offline_drive(&name);
    let spot = if has("isTurnInPlace") { g("isTurnInPlace") != 0.0 } else { file_spot };
    Def {
        pulse_kill: params.iter().any(|p| p.0 == "juno_kill" || p.0 == "mine"),
        pulse,
        dguns,
        name: name.clone(),
        cost: [r("getCost", 0), r("getCost", 1)],
        power: {
            let k = format!("UnitDef_getPower {d}");
            f.get(&k).map(|_| f.n(&k) as f32).filter(|p| *p > 0.0).unwrap_or(r("getCost", 0) + r("getCost", 1) / 60.0)
        },
        build_time: g("getBuildTime").max(1.0),
        build_speed: g("getBuildSpeed"),
        terra: if has("getTerraformSpeed") { g("getTerraformSpeed") } else { g("getBuildSpeed") * 30.0 },
        reclaim_speed: g("getReclaimSpeed"),
        rez_speed: if g("isAbleToResurrect") != 0.0 { g("getResurrectSpeed") } else { 0.0 },
        wreck: f
            .get(&format!("UnitDef_getWreckName {d}"))
            .and_then(|a| fields(a).first().and_then(|s| s.get(1..)).and_then(|w| f.feat_by_name.get(w)).copied())
            .map(|fd| {
                let res = [0, 1].map(|r| f.n(&format!("FeatureDef_getContainedResource {fd} {r}")) as f32);
                let k = format!("FeatureDef_getReclaimTime {fd}");
                let t = f.get(&k).map(|_| f.n(&k) as f32).unwrap_or((res[0] + res[1]) * 6.0).max(1.0);
                (fd, res, t)
            })
            .filter(|w| w.1[0] > 0.0),
        speed: g("getSpeed"),
        turn: g("getTurnRate") / 65536.0 * std::f32::consts::TAU,
        acc: g("getMaxAcceleration"),
        dec: if has("getMaxDeceleration") { g("getMaxDeceleration") } else { file_dec.unwrap_or(g("getMaxAcceleration")) },
        // one that can't turn on the spot slows for any turn, however narrow
        wide: if spot { crate::build::offline_turn(&name) } else { 0.0 },
        crawl: if spot {
            0.0
        } else if has("getTurnInPlaceSpeedLimit") {
            g("getTurnInPlaceSpeedLimit")
        } else {
            file_crawl
        },
        path_type: f.get(&format!("UnitDef_MoveData_getPathType {d}")).map_or(-1, |_| g("MoveData_getPathType") as i32),
        slope_mod: g("MoveData_getSlopeMod"),
        speed_class: g("MoveData_getSpeedModClass") as i32,
        depth_mod: {
            let key = |k: i32| format!("UnitDef_MoveData_getDepthMod {d} {}", fmt(0.0 - k as f64));
            // as the brain asked them (down to the map's deepest): the whole elmos the tape holds
            (0..).map_while(|k| f.get(&key(k)).map(|_| f.n(&key(k)) as f32)).collect()
        },
        make: [r("getResourceMake", 0), r("getResourceMake", 1)],
        upkeep: [r("getUpkeep", 0), r("getUpkeep", 1)],
        extracts: r("getExtractsResource", 0),
        storage: [r("getStorage", 0), r("getStorage", 1)],
        health: g("getHealth").max(1.0),
        flies: f.n(&format!("UnitDef_isAbleToFly {d}")) != 0.0,
        heal: [g("getAutoHeal"), g("getIdleAutoHeal")],
        idle_time: g("getIdleTime") as i32,
        xs: (g("getXSize") as i32).max(1),
        zs: (g("getZSize") as i32).max(1),
        yard: if g("isAbleToMove") != 0.0 && g("getSpeed") > 0.0 {
            Vec::new()
        } else {
            crate::build::offline_yard(&name, (g("getXSize") as i32).max(1), (g("getZSize") as i32).max(1))
        },
        build_dist: g("getBuildDistance"),
        radius: g("getRadius"),
        wind: r("getWindResourceGenerator", 1),
        builder: g("isBuilder") != 0.0,
        mobile: g("isAbleToMove") != 0.0 && g("getSpeed") > 0.0,
        los: g("getLosRadius"),
        flank: crate::flank::FlankDef {
            mode: g("FlankingBonus_getMode") as i32,
            dir: {
                let v = f.get(&format!("UnitDef_FlankingBonus_getDir {d}")).and_then(|a| fields(a).first().map(|s| arr_of(s)));
                let v = v.unwrap_or_default();
                [0, 1, 2].map(|i| v.get(i).copied().unwrap_or(0.0) as f32)
            },
            min: g("FlankingBonus_getMin"),
            max: g("FlankingBonus_getMax"),
            add: g("FlankingBonus_getMobilityAdd"),
        },
        min_water: g("getMinWaterDepth"),
        need_geo: g("isNeedGeo") != 0.0,
        floater: g("isFloater") != 0.0,
        radar: g("getRadarRadius"),
        jammer: g("getJammerRadius"),
        cloak: (g("isAbleToCloak") != 0.0).then(|| (g("getCloakCost"), g("getCloakCostMoving"), g("getDecloakDistance"))),
        stealth: g("isStealth") != 0.0,
        armor: g("getArmorType").max(0.0) as usize,
        category: {
            let k = format!("UnitDef_getCategory {d}");
            f.get(&k).map_or(-1, |_| f.n(&k) as i32)
        },
        weapons,
        conv: param("energyconv_capacity").zip(param("energyconv_efficiency")),
        commander: params.iter().any(|p| p.0 == "iscommander"),
        shut: Shut::of(&name, param("deactivate_time")),
        options: f
            .prefixed(&format!("UnitDef_getBuildOptions {d} "))
            .filter_map(|(_, a)| fields(a).first().map(|x| arr_of(x)))
            .max_by_key(|v| v.len())
            .map_or(Vec::new(), |v| v.into_iter().map(|x| x as i32).collect()),
        human: f.get(&format!("UnitDef_getHumanName {d}")).and_then(|a| fields(a).first().map(|s| s[1..].to_string())).unwrap_or_default(),
    }
}

// ---- the world ----------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub enum Order {
    Build { def: i32, pos: [f32; 3], facing: i32 },
    Move([f32; 3]),
    Fight([f32; 3]),
    Patrol([f32; 3]),
    Guard(i32),
    Repair(i32),
    Attack(i32),
    /// fire the manual weapon at a unit (`CMD_MANUALFIRE` with a unit, Recoil `CMobileCAI::ExecuteAttack`): walked like
    /// an attack into the manual weapon's reach, only that weapon aims at it (`Wpn::manual`), and done as an attack is,
    /// when the target is gone
    Dgun(i32),
    /// reclaim a unit: the reclaimers' power over its build time takes it whole at the end, its metal cost to the
    /// reclaimer's team (BAR `modrules.lua`: `unitMethod = 1`, `unitEfficiency = 1`)
    Reclaim(i32),
    /// reclaim a wreck (true: raise it), the feature's id
    Wreck(i32, bool),
    /// reclaim (true: raise) every wreck inside the circle, the nearest to the unit first, done when none is left in it
    /// (Recoil `CBuilderCAI::ExecuteReclaim`/`ExecuteResurrect` with an area: `FindReclaimTarget` takes the nearest
    /// reclaimable feature in the circle each time one is done). Rocks and trees in it are not modelled
    Area([f32; 3], f32, bool),
    /// a pause in front of the queue, taken off by the next one (Recoil `CCommandAI::GiveWaitCommand`): the orders behind
    /// it stand, nothing is walked, built, mended or reclaimed meanwhile (`CBuilder::Update*`, `CFactory::UpdateBuild`)
    Wait,
    /// the queue's orders of these command ids taken out (Recoil `CCommandAI::ExecuteRemove` by id); never in a queue itself
    Remove(Vec<i32>),
    /// an order with nothing to model: done at once
    Done(i32),
}

/// An order's option in the sim alone: put before the queue (`COMMAND_UNIT_CUSTOM` with `CMD_INSERT`)
const FIRST: i16 = 1 << 14;

/// A unit's corpse (BAR `featureVisibility = 3`: every team sees every feature). Reclaimed gradually (`reclaimMethod = 0`):
/// its metal and energy back as `left` falls; raised (Recoil `CBuilder::UpdateResurrect`) at the resurrect speed over the
/// unit's build time, each step paying the unit's energy x `resurrect.energyCostFactor` and no metal, the unit whole at
/// the end. Rocks, trees, heaps (a corpse destroyed) and a part-reclaimed corpse's repair before its raise are not modelled
#[derive(Clone, Debug)]
struct Wreck {
    fd: i32,
    pos: [f32; 3],
    left: f32,
    res: [f32; 2],
    rtime: f32,
    udef: i32,
    raised: f32,
}

impl Order {
    fn id_params(&self) -> (i32, Vec<f64>) {
        let p3 = |p: &[f32; 3]| p.iter().map(|x| *x as f64).collect::<Vec<_>>();
        match self {
            Order::Build { def, pos, facing } => (-def, [p3(pos), vec![*facing as f64]].concat()),
            Order::Move(p) => (CMD_MOVE, p3(p)),
            Order::Fight(p) => (CMD_FIGHT, p3(p)),
            Order::Patrol(p) => (CMD_PATROL, p3(p)),
            Order::Guard(u) => (CMD_GUARD, vec![*u as f64]),
            Order::Repair(u) => (CMD_REPAIR, vec![*u as f64]),
            Order::Attack(u) => (CMD_ATTACK, vec![*u as f64]),
            Order::Dgun(u) => (crate::game::CMD_MANUALFIRE, vec![*u as f64]),
            Order::Reclaim(u) => (CMD_RECLAIM, vec![*u as f64]),
            Order::Wreck(f, false) => (CMD_RECLAIM, vec![*f as f64 + MAX_UNITS]),
            Order::Wreck(f, true) => (CMD_RESURRECT, vec![*f as f64 + MAX_UNITS]),
            Order::Area(p, r, raise) => (if *raise { CMD_RESURRECT } else { CMD_RECLAIM }, [p3(p), vec![*r as f64]].concat()),
            Order::Wait => (CMD_WAIT, vec![]),
            Order::Remove(ids) => (CMD_REMOVE, ids.iter().map(|c| *c as f64).collect()),
            Order::Done(c) => (*c, vec![]),
        }
    }
    /// The order's kind as the engine names it in its finished event (Recoil `extractAICommandTopic`)
    fn topic(&self) -> i32 {
        match self {
            Order::Build { .. } => COMMAND_UNIT_BUILD,
            Order::Move(_) => COMMAND_UNIT_MOVE,
            Order::Fight(_) => COMMAND_UNIT_FIGHT,
            Order::Patrol(_) => COMMAND_UNIT_PATROL,
            Order::Guard(_) => COMMAND_UNIT_GUARD,
            Order::Repair(_) => COMMAND_UNIT_REPAIR,
            Order::Attack(_) => COMMAND_UNIT_ATTACK,
            Order::Dgun(_) => COMMAND_UNIT_D_GUN,
            Order::Reclaim(_) => COMMAND_UNIT_RECLAIM_UNIT,
            Order::Wreck(_, false) => COMMAND_UNIT_RECLAIM_FEATURE,
            Order::Wreck(_, true) => COMMAND_UNIT_RESURRECT,
            Order::Area(_, _, false) => COMMAND_UNIT_RECLAIM_AREA,
            Order::Area(_, _, true) => COMMAND_UNIT_RESURRECT_AREA,
            Order::Wait => COMMAND_UNIT_WAIT,
            Order::Remove(_) | Order::Done(_) => -1,
        }
    }
}

/// A walk planned whole: the engine's way to the goal (`Ground::way`) cut at each ground square (16 elmos, its speed holds within one), each leg
/// with the frame it ends at (from the start), where and how fast. Where the unit is at any frame is read off it, so a
/// walk is two events, the order and the arrival, as a player sees it: no look at each square
#[derive(Clone, Debug)]
pub struct Trip {
    to: [f32; 3],
    reach: f32,
    from: i32,
    start: [f32; 3],
    legs: Vec<(f32, [f32; 3], [f32; 3])>,
    arrive: i32,
    /// it ends short of the goal (no way there): the order is dropped at `arrive`
    short: bool,
}

impl Trip {
    /// where and how fast at frame `f`
    fn at(&self, f: i32) -> ([f32; 3], [f32; 3]) {
        Trip::along(&self.legs, self.start, (f - self.from) as f32)
    }

    /// where and how fast `s` frames into the legs from `start`
    fn along(legs: &[(f32, [f32; 3], [f32; 3])], start: [f32; 3], s: f32) -> ([f32; 3], [f32; 3]) {
        let i = legs.partition_point(|l| l.0 < s);
        match legs.get(i) {
            None => (legs.last().map_or(start, |l| l.1), [0.0; 3]),
            Some(l) => {
                let (t0, p0) = if i == 0 { (0.0, start) } else { (legs[i - 1].0, legs[i - 1].1) };
                let k = s - t0;
                ([p0[0] + l.2[0] * k, 0.0, p0[2] + l.2[2] * k], l.2)
            }
        }
    }
}

/// A weapon's turret: its turn off the hull, the frame it last had a target, and the frame it is next looked at (its turn
/// done, or the engine's next search for a target, `CWeapon::SlowUpdate`)
#[derive(Clone, Copy, Default, Debug)]
struct Gun {
    yaw: f32,
    on: i32,
    wait: i32,
}

/// The frame the first orders of a game land at (`Play::landing`)
const FIRST_LANDING: i32 = 30;

/// A point beside a unit's base, given as it lies with the unit facing south, once the unit has turned to `hull` (Recoil
/// `CSolidObject::GetObjectSpacePos`)
fn turned(m: [f32; 3], hull: f32) -> [f32; 3] {
    let (s, c) = hull.sin_cos();
    [m[0] * c + m[2] * s, m[1], m[2] * c - m[0] * s]
}

/// How a builder's script gets ready to build: facts of the game's unit scripts (`scripts/Units/*.bos`, `armcom_lus.lua`,
/// `StartBuilding` and `StopBuilding`), which no tape carries
struct Pose {
    /// frames its doors or arm take to open from rest
    open: f32,
    /// its torso's turn to the site, degrees a second (0: it doesn't wait for it)
    turn: f32,
    /// frames after a building it still stands ready
    hold: i32,
    /// frames after a building until it goes back to rest, and the torso's turn back, degrees a second
    rest: i32,
    back: f32,
    /// the arm moves while the torso turns, not before it
    arm: bool,
    /// frames it takes at least when it has just walked, its walk's last pose in the way. Measured, not read: 25 real games
    /// (v1a30-54), stop to frame laid: our commander 15, 30 or 45 frames (26, 110 and 115 times), BARb's 15 or 30 (186 and
    /// 182). What parts the two commonest is not known; the sooner is taken
    walked: i32,
    /// it waits for its arm's tilt, not its torso: the tilt on level ground in degrees, to which the slope down to the site
    /// is added (`turn` and `back` are the tilt's then)
    tilt: Option<f32>,
    /// frames from the order to the first slow update that can find it in its stance, the turn itself aside. A Lua script
    /// waiting for a turn goes on in the frame the turn ends (our commander's): 1. A COB one is woken by `AnimFinished` onto
    /// the waiting list, made running by the next frame's `CCobEngine::TickRunningThreads` and run in the frame after,
    /// after that frame's slow update (`SimFrame`: units, then scripts): 3, as `corcom.bos` says of itself ("seems to
    /// take 3 frames for wait-for-turn to process"). With 3, 256 of 398 starts of BARb's commander to 3,600 in the
    /// captured games came on the real frame, with 1 238 (world gate, e263)
    lag: i32,
}

impl Pose {
    /// The frame it stands ready to build toward `want` off its hull's front, sent to turn at `f`: its torso was left at
    /// `yaw` by the site it let go at `last`, and goes back to the front past its rest
    fn ready(&self, f: i32, (yaw, last): (f32, i32), want: f32, walked: bool) -> i32 {
        let idle = f.saturating_sub(last);
        if idle <= self.hold {
            return f;
        }
        let back = self.back.to_radians() / FPS * (idle - self.rest).max(0) as f32;
        let from = yaw.signum() * (yaw.abs() - back).max(0.0);
        let turn = if self.turn > 0.0 { wrap(want - from).abs() / (self.turn.to_radians() / FPS) } else { 0.0 };
        let open = if idle > self.rest { self.open } else { 0.0 };
        let ready = f + self.lag + if self.arm { open.max(turn) } else { open + turn }.ceil() as i32;
        if walked { ready.max(f + 1 + self.walked) } else { ready }
    }
}

/// A builder's `Pose` by its def's name; None: ready at once (aircraft, and any not read)
fn pose(name: &str) -> Option<Pose> {
    // constructors: (doors, turn). They hold their stance 6 s
    let (open, turn) = match name {
        "armcom" => return Some(Pose { open: 55.0 / 13.0, turn: 300.0, hold: -1, rest: 90, back: 105.0, arm: true, walked: 16, tilt: None, lag: 1 }),
        // `corcom.bos`: it turns its body too, and waits only for `aimx1`, to -20 less the pitch of the site at 90 a second,
        // back to 0 at the same speed 2 s after its last site. A fixed opening from rest (6.7 frames) and none within 2 s of
        // its last site began 15 of its Solars a slot early (world gate, e262)
        "corcom" => return Some(Pose { open: 0.0, turn: 90.0, hold: -1, rest: 60, back: 90.0, arm: true, walked: 0, tilt: Some(-20.0), lag: 3 }),
        "armck" => (14.0, 600.0),
        "corck" => (22.5, 600.0),
        "armcv" => (25.0, 160.0),
        "corcv" => (17.5, 160.0),
        "armch" => (71.0, 160.0),
        "corch" | "coracv" => (0.0, 160.0),
        "armbeaver" => (56.0, 160.0),
        "cormuskrat" => (25.0, 360.0),
        "armack" => (0.0, 160.0),
        "corack" => (29.6, 160.0),
        "armacv" => (15.0, 160.0),
        "armconsul" => (15.0, 360.0),
        _ => return None,
    };
    let hold = if name == "armack" { 105 } else { 180 };
    Some(Pose { open, turn, hold, rest: hold, back: turn, arm: false, walked: 0, tilt: None, lag: 1 })
}

/// A builder's own compiled unit script (`scripts/Units/<name>.cob`), run by Recoil's COB VM (`cob::Cob`) as the game runs
/// it, in place of a `Pose` read off it by hand. BAR's scripts, run against `play.rs`'s hand poses (`cob_check`), gave the
/// stance far from them for several builders: the Construction Hovercraft 3 frames from new where memory said 72, the
/// Muskrat 46 for 26, the Consul 28 for 16, the resurrection bots 3-25 where memory had them ready at once, and every one
/// holds its stance 182 frames after a building, not 180. The commanders keep their `Pose`: Armada's runs a Lua script
/// (`armcom_lus.lua`, not run here), and Cortex's stance after a stop (`left_posed`) stays as measured until its script is
/// set against the same captures
#[derive(Clone)]
struct Script {
    cob: crate::cob::Cob,
    /// the first frame whose tick is still to run
    at: i32,
}

impl std::fmt::Debug for Script {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Script({}, at {})", self.cob.file.name, self.at)
    }
}

impl Script {
    /// A finished unit's script from frame `f`: `Create` run (`CCobInstance::Create`), the unit whole
    fn made(file: std::sync::Arc<crate::cob::CobFile>, f: i32) -> Box<Script> {
        let mut cob = crate::cob::Cob::new(file);
        cob.set_value(crate::cob::val::BUILD_PERCENT_LEFT, 0);
        cob.create(f, 0);
        Box::new(Script { cob, at: f })
    }

    /// Every tick before frame `f` run, the frames where nothing moves and no thread is due skipped (`Cob::next_tick`):
    /// a call-in of frame `f` comes in its unit update, before its tick (Recoil `CGame::SimFrame`)
    fn upto(&mut self, f: i32) {
        while self.at < f {
            match self.cob.next_tick(self.at) {
                Some(k) if k < f => {
                    self.cob.tick(k);
                    self.at = k + 1;
                }
                _ => self.at = f,
            }
        }
    }
}

/// The frames from a plant's first order to its first unit's frame: its yard opens once, as its script moves it, and stays
/// open (Recoil `CFactory::Update`, `inBuildStance`). BAR's scripts run (`cob_check`) give the same within a frame, where the
/// game runs them compiled (`corlab` and `coralab` run Lua scripts). Measured over every captured real game, the same in nearly all of each
/// kind's plants: Bot Lab 803 of 824, Cortex's 183 of 190, Vehicle Plant 199 of 221, Cortex's 189 of 196, Hovercraft
/// Platform 81 of 81; afterwards 1, however long it stood idle. Without it BARb's first Rover was 32 frames early in 14 of
/// 16 games (`tools/world_gate.py`). 1: opened at once, and any not met
fn opening(name: &str) -> i32 {
    match name {
        "armlab" | "armalab" => 13,
        "armhp" => 66,
        "armavp" => 17,
        "corlab" => 98,
        "corvp" => 33,
        "corhp" => 11,
        "coravp" => 34,
        "coralab" => 53,
        _ => 1,
    }
}

/// Where a plant's units are built, from its middle: to its right and to its front (Recoil `CFactory::CalcBuildPos`, the
/// script's build piece). Read off every captured real game, one figure for each kind at each facing, to the elmo (armlab
/// 27,796 of 27,851 units, armvp 7,531 of 7,659, corvp 8,413 of 8,413). Memory built them in the plant's middle, so each
/// had that much further to go before the next could begin (v1a36: our first Blitz 70 frames late behind a Construction
/// Vehicle). 0, 0: the middle, and any not met (the Experimental Gantries' and shipyards' others)
fn piece(name: &str) -> (f32, f32) {
    match name {
        "armlab" => (0.0, 16.5),
        "armvp" => (0.0, 26.5),
        "armap" => (6.5, 0.5),
        "armalab" => (0.0, 23.5),
        "armavp" => (0.0, 33.5),
        "armshltx" => (0.0, 41.5),
        "corlab" => (-2.5, 1.5),
        "corvp" => (0.0, 17.5),
        "corap" => (24.5, 9.5),
        "coralab" => (0.0, 13.5),
        "coravp" => (0.0, 31.5),
        "corgant" => (0.0, 19.5),
        _ => (0.0, 0.0),
    }
}

/// So far to the right and to the front of a building facing `f` (0 south, 1 east, 2 north, 3 west), as x and z
fn turned_by(f: i32, (right, front): (f32, f32)) -> [f32; 2] {
    match f.rem_euclid(4) {
        0 => [right, front],
        1 => [front, -right],
        2 => [-right, -front],
        _ => [-front, right],
    }
}

fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// How a basic Solar Collector closes when it is hit: its unit script's facts (`HitByWeapon`, `Close`, `Open` in BAR's
/// `scripts/Units/{armsolar,corsolar,legsolar}`), which the engine tells an AI nothing of. The first hit stops its energy at
/// once; it is armoured once its dishes have folded; each further hit starts the wait again; `wait` after the last hit it
/// opens. On 408 player games in `runs/replays_deep.db` (Solars hit: 414) 231 shutdowns: on again a median 11 s after the
/// last hit (Armada, 162 of them) and 12 s (Cortex, 69), at one look a second, and no advanced Solar ever shut; the
/// scripts say 9.5 and 11 s
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shut {
    /// seconds from the last hit until it begins to open (`customparams.deactivate_time`)
    pub wait: f32,
    /// seconds from the first hit until it is armoured: its dishes' turn over their speed
    pub close: f32,
    /// seconds from the end of the wait until it makes energy again, and until it is no longer armoured
    pub open: f32,
    pub bare: f32,
    /// the share of a hit's damage it takes while armoured (`damagemodifier`)
    pub takes: f32,
}

impl Shut {
    /// The kind's own, by its def name: the dishes' turns (degrees over degrees a second) are in its script only, and
    /// `wait` is its `deactivate_time`. Jammers, spies and targeting facilities carry the same wait, but make no energy
    /// and are not armoured by it: None
    pub fn of(name: &str, wait: Option<f32>) -> Option<Shut> {
        let (close, open, bare) = match name {
            "armsolar" => (90.0 / 120.0, 90.0 / 60.0, 90.0 / 60.0),
            "corsolar" => (90.0 / 30.0, 90.0 / 30.0, 90.0 / 30.0),
            // (its script makes energy again before it unfolds: the two folds one after the other)
            "legsolar" => (179.0 / 100.0, 0.0, 179.0 / 80.0 + 134.0 / 120.0),
            _ => return None,
        };
        Some(Shut { wait: wait?, close, open, bare, takes: 0.5 })
    }

    /// The seconds `dps` takes for `hp` of it: all of it until it is armoured, `takes` of it from then on
    pub fn kill_secs(&self, hp: f32, dps: f32) -> f32 {
        let whole = hp / dps;
        if whole <= self.close { whole } else { self.close + (whole - self.close) / self.takes }
    }

    /// The seconds without energy after its last hit
    pub fn dark(&self) -> f32 {
        self.wait + self.open
    }
}

/// One such building closed by a hit (`Shut`), in frames: from when it is armoured, and its last hit. The world in memory
/// plays it by this, and the brain reads its hits' damage by it (`Brain::landed_hit`)
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Closed {
    from: i32,
    last: i32,
}

impl Closed {
    /// Hit at frame `f`: closed from now, or still closed and its wait begun again
    pub fn hit(was: Option<Closed>, s: &Shut, f: i32) -> Closed {
        let from = was.filter(|c| f < c.bare(s)).map_or(f + (s.close * FPS).ceil() as i32, |c| c.from);
        Closed { from, last: f }
    }
    /// the frame it makes energy again
    pub fn lit(&self, s: &Shut) -> i32 {
        self.last + (s.dark() * FPS).ceil() as i32
    }
    /// the frame it is no longer armoured: as before its first hit
    pub fn bare(&self, s: &Shut) -> i32 {
        self.last + ((s.wait + s.bare) * FPS).ceil() as i32
    }
    /// the share of a hit's damage it takes at frame `f`
    pub fn takes(&self, s: &Shut, f: i32) -> f32 {
        if f >= self.from && f < self.bare(s) { s.takes } else { 1.0 }
    }
}

/// How far a unit stopped at speed `v` has rolled `n` frames later, losing `dec` of its speed a frame (Recoil
/// `CGroundMoveType::ChangeSpeed` to 0, at rest under 0.01 elmo a frame). Our commander rolls 0.125 elmo, a Leveler 8
fn rolled(v: f32, dec: f32, n: i32) -> f32 {
    let dec = dec.max(0.01);
    let k = (n as f32).min((v / dec).floor()).max(0.0);
    k * v - dec * k * (k + 1.0) / 2.0
}

impl Unit {
    /// The frame a Solar closed by a hit makes energy again (`d` its def); None for one never hit and for any other unit
    fn lit(&self, d: Option<&Def>) -> Option<i32> {
        Some(self.closed?.lit(&d?.shut?))
    }

    /// Hit at frame `f`: the share of the damage it takes as it stands, then closed by the hit
    fn shut_hit(&mut self, s: &Shut, f: i32) -> f32 {
        let takes = self.closed.map_or(1.0, |c| c.takes(s, f));
        self.closed = Some(Closed::hit(self.closed, s, f));
        takes
    }

    /// Its walk ends or is cut. The engine stops only the wanted speed (Recoil `CGroundMoveType::StopEngine`, no hard
    /// stop): a unit sent on drives on at the speed it had, less what it braked since (`walk`). Put to 0 at each order,
    /// BARb's Levelers, ordered every 2-3 s and 2.7 s from standing to full speed, drove at 19.6 elmos/s in the median
    /// second from 8:00 to 18:00 (csn1-8) where 47 real games have 39.7; Brute 42 for 71, Gator 46 for 83; its bots,
    /// at speed at once, were right. With nothing to send it on it rolls on, braking (`rolled`)
    fn stop(&mut self, frame: i32) {
        let v = self.vel[0].hypot(self.vel[2]);
        if v > 0.0 {
            self.rolls = (v, frame);
        }
        self.vel = [0.0; 3];
        self.trip = None;
    }

    /// What it builds let go, done or called off (Recoil `CBuilder::StopBuild`, which calls the script's `StopBuilding`):
    /// its arm stays where the site left it, and goes back after its rest (`Pose::ready`) counted from here. A building
    /// done cleared `build_on` before this was noted, so every commander counted as rested and began its next building
    /// near by a slot early (our second Solar at 736 for 751 in v1a07, 09, 10, 12, 18, 19, 20, 50)
    fn let_go(&mut self, frame: i32) {
        if self.build_on.take().is_some() {
            self.torso.1 = frame;
            self.posed = None;
            if let Some(s) = self.script.as_mut() {
                s.upto(frame);
                s.cob.call(frame, "StopBuilding", &[]);
            }
        }
    }

    /// the first frame one of its weapons is loaded and due a look
    fn ready(&self) -> Option<i32> {
        self.reload.iter().zip(&self.guns).map(|(&r, g)| r.max(g.wait)).min()
    }
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub id: i32,
    pub team: i32,
    pub def: i32,
    pub pos: [f32; 3],
    vel: [f32; 3],
    /// the walk it is on, planned whole when ordered (`walk`)
    trip: Option<Trip>,
    /// the frame its attack order first looked for its target off radar (`Order::Attack`)
    lost: Option<i32>,
    pub hp: f32,
    /// 0..1 while built; the commander, spawned whole, reads 0 as in the engine
    pub progress: f32,
    /// a building whose ground its builder still levels: that builder, and the last frame it levels (`start_build`)
    level: Option<(i32, i32)>,
    pub built: bool,
    pub queue: VecDeque<Order>,
    facing: i32,
    /// where its hull points, radians (0 south, as the engine's heading): along its way, or at what it attacks standing
    hull: f32,
    /// it has set off on a walk before, so the engine holds a direction of its own for it
    walked: bool,
    /// the speed it had when its last walk ended or was cut, elmos a frame, and that frame (`stop`)
    rolls: (f32, i32),
    /// each weapon's turret (`Gun`)
    guns: Vec<Gun>,
    /// a lab's unit in the making
    pub making: Option<i32>,
    /// the frame its yard stands open and it can begin its first unit (`opening`)
    open: Option<i32>,
    /// a lab that was given orders for its units to take over, stock BARb's all (`SetIdleMode` on each plant it finishes):
    /// its units leave by another way (`exits`)
    passes: bool,
    /// a lab on repeat (`CMD_REPEAT`): each unit it finishes goes to the back of its queue again (Recoil
    /// `CFactoryCAI::FinishCommand`, `repeatOrders`); a recorded player's lab (Liduric's Vehicle Plant from 14:41)
    repeat: bool,
    /// a lab's orders for the units it finishes (Recoil `CFactoryCAI::newUnitCommands`): a move, fight or patrol given to
    /// the lab goes to them and leaves its build queue as it was. Taken as plain orders, liduric1's rally at 2:24 emptied
    /// the Vehicle Plant's queue: one Gator and three Rovers of his never built in memory
    rally: Vec<Order>,
    reload: Vec<i32>,
    /// the side it takes hits on (`crate::flank`)
    flank: crate::flank::Flank,
    /// its set target (BAR's `CMD_UNIT_SET_TARGET`): fired at whenever in range, whatever its orders
    aim: Option<i32>,
    /// BAR's personal cloak asked for (`CMD_WANT_CLOAK`), whether it is on now, and the frame it last fired (Recoil
    /// `CUnit::UpdateCloak`)
    want_cloak: bool,
    pub cloaked: bool,
    shot: i32,
    /// an extractor's metal spot value
    spot: f32,
    /// what the engine answers for this unit's make a second (`Unit_getResourceMake`): its last two slow updates' adds,
    /// summed at the start of a slow update before it adds its own (Recoil `CUnit::UpdateResources`,
    /// `resourcesMakeI + resourcesMakeOld`), so a new maker answers 0, then half, then its make
    made: [f32; 2],
    /// the make a second of its last two slow updates, the newest first
    made_hist: [[f32; 2]; 2],
    /// a converter's energy use a second, set by BAR's converter gadget at its team pass (`"uue"`); its make is this
    /// times its efficiency (`"umm"`), paid at the unit's slow update
    conv_use: f32,
    /// the frame it was last hit or built (the engine's `restTime` counts from it)
    rest_from: i32,
    /// the share of it reclaimed so far (0..1): taken whole at 1
    reclaimed: f32,
    /// the frame it was last given an order (the idle gate, `idle`)
    ordered: i32,
    /// the frame its last order ended in its own slow update: the engine runs the next one in that same update
    /// (`CCommandAI::FinishCommand` ends in `SlowUpdate`), memory looks the frame after and counts it as that look
    ended: i32,
    /// the next frame its orders are looked at (arrival, a square crossed, a wait over); i32::MAX: only an event wakes it
    due: i32,
    /// the nanoframe it adds build power to, and the unit it reclaims, between the frames it is looked at
    pub build_on: Option<i32>,
    /// the last frame its build power went into a nanoframe: the engine's builder updates once a frame, so an order that
    /// lands after that frame's step and sets it back on the same frame adds nothing more there (`start_build`)
    stepped: i32,
    reclaim_on: Option<i32>,
    /// the site it turns to build at and the frame its script says it stands ready (`stand_ready`)
    stance: Option<([f32; 3], i32)>,
    /// the frame a commander's script comes to its stance though the building it was for was called off (`left_posed`)
    posed: Option<i32>,
    /// the turn of its torso off its hull's front toward its last site (its arm's tilt where its script waits for that,
    /// `Pose::tilt`), and the last frame it built
    torso: (f32, i32),
    /// its compiled unit script, run as the game runs it (`Script`); None: none read, its `Pose` stands for it
    script: Option<Box<Script>>,
    /// where a lab told it to stand aside to (Recoil `CGameHelper::BuggerOff` from `CFactory::StartBuild` while the yard
    /// is blocked): walked to before its orders, which stay as they were (no command of any AI)
    aside: Option<[f32; 3]>,
    /// the first frame it sets out for there: its own next slow update (`clear_site`)
    aside_from: i32,
    /// the last frame it waited at its own build site for a unit standing there (`clear_site`): then its command AI calls
    /// `NonMoving` (Recoil `CBuilderCAI::ExecuteBuildCmd`, after `BuggerOffRectangle`), and it steps off another builder's
    /// site as an idle unit does
    waits: i32,
    /// the most speed its walk is set to, elmos a second; infinite for its own: an attack on a target running from it,
    /// in reach, follows at 1.1 times the target's speed (Recoil `CMobileCAI::ExecuteObjectAttack`, `SetGoal(... ,
    /// orderTarget->speed.w * 1.1f)`)
    cap: f32,
    /// the last foe that hit it and the frame (Recoil `CUnit::SetLastAttacker`, from `DoDamage`; an allied attacker is not
    /// kept): read by a fighter guarding it (`Order::Guard`)
    hit_by: (i32, i32),
    /// the finished unit of its team it repairs: health back at `build_speed / buildTime` of the unit's health a second
    /// (Recoil `CBuilder::Update`, repairSpeed = workerTime when the def sets none; free in BAR, `modrules.lua` repair
    /// `energyCostFactor = 0`). Unmodelled, the order was dropped at once and the builder stood idle: weighed again at every
    /// slow update, the lab and extractor valuations ran 13,067 and 16,350 times a game minute (sim bb27 25:00-26:00, a
    /// Construction Vehicle picked 47 times in 33 s, each time `repairs #4990 armadvsol`)
    repair_on: Option<i32>,
    /// the wreck it works (true: raising it)
    wreck_on: Option<(i32, bool)>,
    /// the frame its stun ends: until then it neither acts on its orders nor makes (Recoil `CUnit::SlowUpdate` returns
    /// before `UpdateResources` while stunned): the start commander's warp-in (`spawn_commanders`) and a paralyzer's hits
    /// (`combat`)
    stun: i32,
    /// closed by a hit (a basic Solar Collector, `Def::shut`): no energy, and armoured once folded, until it opens again
    closed: Option<Closed>,
    /// its paralyze damage at the frame `para_at`, falling by health / `PARA_DECLINE` a second from then
    para: f32,
    para_at: i32,
    /// on BAR's low build priority (`CMD_PRIORITY` 0; `unit_builder_priority.lua`): it builds only from what the high
    /// builders leave
    low: bool,
    /// a low builder the gadget's last update stalled: its build speed is 0 until the next (`priority_update`)
    held: bool,
}

/// A team's flows between two events, per frame: what is made, used and asked, and the share of its need each builder
/// and upkeep payer gets (all, or in a shortage the oldest first, as the engine steps its units in creation order)
#[derive(Default, Clone, Debug)]
struct Flow {
    inc: [f32; 2],
    used: [f32; 2],
    pull: [f32; 2],
    /// the stores' level the converters keep, and the converters' use a second
    level: f32,
    conv_s: f32,
    /// unit -> share of its need paid (builders and upkeep payers)
    paid: HashMap<i32, f32>,
    /// unit -> its make a second (metal, energy) at these flows
    make: HashMap<i32, [f32; 2]>,
    /// what came in over a full store, a frame
    over: [f32; 2],
    /// all it can make a frame: every extractor paid, every converter running
    gross: [f32; 2],
    /// a store is a cycle or less from empty, full or the converters' level: its frames are played one by one
    near: bool,
    /// who makes and who is paid (`Play::play_short`, `Play::lumped`)
    pay: Pay,
}

/// A team's makers and payers, as the engine goes through them
#[derive(Default, Clone, Debug)]
struct Pay {
    /// what the units of each slot of the slow-update cycle add at their slow update, no upkeep needed
    lumps: [[f32; 2]; UNIT_SLOW as usize],
    /// (slot, id, energy it needs at its slow update, metal it then extracts), in creation order
    ups: Vec<(i32, i32, f32, f32)>,
    /// (id, metal and energy of one step, the nanoframe and its share of it a step), in creation order
    draw: Vec<(i32, [f32; 2], Option<(i32, f32)>)>,
    /// (id, energy a frame, efficiency), the best first
    convs: Vec<(i32, f32, f32)>,
}

/// The books of a short team's stretch up to one frame: sums since its start
#[derive(Default, Clone, Debug)]
struct Sums {
    inc: [f32; 2],
    used: [f32; 2],
    over: [f32; 2],
    conv: f32,
    ups: Vec<(f32, f32)>,
    steps: Vec<f32>,
}

/// The owner's hard gate on idleness (2026-12-13, "ADD A HARD INACTIVITY GATE THAT STOPS THE GAME WHEN ANYTHING IS IDLE"):
/// a unit with nothing to do for this many frames ends the game. Two of the army's rounds (one each 30 frames, the
/// economy's each 15): the time our own loop takes to hear of an idle unit and order it. A gate, not a decision (AUDIT.md).
/// 2 s, 20% looser (the owner, 2026-12-14: "you are allowed to losen all gates by 20%")
pub const IDLE_FRAMES: i32 = 72;
/// Recoil `UNIT_SLOWUPDATE_RATE`: a unit's make, upkeep, healing and its command AI's look come every 15 frames
const UNIT_SLOW: i32 = 15;
/// how far off a target known by radar alone is aimed at, on average (elmos). Recoil `CUnit::UpdatePosErrorParams`: every
/// 15 frames the error turns 15/256 of the way to a new random vector of the unit ball (`y` x 0.2) on its own side, and
/// `GetErrorVector` scales it by the radar error size, 96 (`defBaseRadarErrorSize`; BAR sets no other). Played through
/// over 300 units x 300 updates its level length settles at 0.39 (a tenth under 0.34, a tenth over 0.44)
const RADAR_ERR: f32 = 0.39 * crate::world::RADAR_ERROR;
#[derive(Default, Clone, Debug)]
pub struct Team {
    pub cur: [f32; 2],
    base_sto: [f32; 2],
    /// the last game second's income, usage and pull (the engine's figures, per second)
    pub income: [f32; 2],
    pub usage: [f32; 2],
    pub pull: [f32; 2],
    acc: [[f32; 2]; 3],
    /// the frames `acc` holds (its sums are per frame): the figures are per second over them. A whole second but at the
    /// game's start, where frame 0 was published as the second (`income` 1.0 energy at f=1 where the engine reports none,
    /// so the opening was decided on other figures in memory than in the game: chk208's lab first, m2v1e's Solar)
    acc_s: f32,
    pub start: Option<[f32; 3]>,
    pub waste: [f32; 2],
    /// what came in over the store's room since the last team update: the engine holds it (`CTeam::AddResources`,
    /// `resDelayedShare`) and puts it back at the next (`CTeam::SlowUpdate`, every 30 frames), and only what still finds no
    /// room then is thrown away. Thrown away at once, the commander's 20 frames before its first extractor read as 1.3 metal
    /// wasted (sim tw48, 1:00), which the store had room for by f=30
    pub over: [f32; 2],
    /// the orders given (not queued behind others), those the unit was already carrying out (the same order again) and
    /// those that cut short a different one under way (and of those, a build): querytardation shows as the second, a plan
    /// thrown away as the third and fourth
    pub orders: [u32; 4],
    /// what the converter gadget published as the team's conversion a second (`mmUse`), unset until its first pass
    pub mm_use: Option<f32>,
    /// the frame BAR's builder priority gadget next weighs this team's low builders (`priority_update`)
    prio_due: i32,
    /// the lobby's bonus, 1 for +100 %: all it earns comes in raised by it (`CTeam::AddResources`, `TeamBase::SetAdvantage`)
    pub bonus: f32,
    /// the energy its shots have taken, all game (`Wpn::cost_e`)
    pub shot_e: f32,
    /// the metal of its units killed by the enemy and of the enemy's it killed, all game: the harness's `lost_m` and
    /// `killed_m`, which the page's charts and totals read from the stats line
    pub lost_m: f32,
    pub killed_m: f32,
}

pub struct Play {
    pub facts: Facts,
    defs: HashMap<i32, std::rc::Rc<Def>>,
    /// each def's mover for the ground's speed factor, made once a def
    movers: HashMap<i32, std::rc::Rc<crate::brain::ground::Mover>>,
    /// the ground every move type walks, as the engine's path finder reads it, buildings included (`None`: a tape without
    /// the slope map, walks then straight)
    ground: Option<crate::brain::ground::Ground>,
    /// the start commanders in the engine's own order (`spawn_commanders`)
    first: Vec<i32>,
    /// the most any unit loaded can move in one frame (elmos): its speed at the ground's best factor. Bounds how soon
    /// an enemy can come into a weapon's reach or a unit's sight
    vmax: f32,
    /// the best ground factor on this map (the terrain's speed map at its most, never below 1)
    ground_best: f32,
    /// each armed unit's next frame an enemy can be in its reach: before it, it neither looks for a target nor fires
    /// (`calm_until`, set from the nearest enemy and the fastest closing speed; woken by a unit appearing near it)
    calm: HashMap<i32, i32>,
    /// units told to hold their fire (`COMMAND_UNIT_SET_FIRE_STATE` 0): they pick no target themselves
    held_fire: std::collections::BTreeSet<i32>,
    /// per team, each enemy's next frame its sight or radar state can change; `sight_all`: look at all at the next look
    /// (a unit of the team finished or lost: its sight changed)
    sight_due: Vec<HashMap<i32, i32>>,
    sight_all: Vec<bool>,
    /// per team, the buildings of the others it has had in sight: aimed at without the radar's error from then on (Recoil
    /// `GetErrorVector`'s `seenGhost`)
    ghosts: Vec<std::collections::BTreeSet<i32>>,
    /// debug switch read once (`ANV_ORDERS`)
    orders_log: bool,
    pub frame: i32,
    pub units: BTreeMap<i32, Unit>,
    /// each team's allyteam, from the tape's setup script (`[teamN] allyteam=K`): allies share sight and never fight,
    /// and a side loses when every team of its allyteam has lost its commander (the engine's `deathmode=com`)
    pub ally: Vec<i32>,
    /// each allyteam's start box (the setup script's `startrect*`), for BAR's start guess (`guess_start`)
    boxes: HashMap<i32, crate::setup::Rect>,
    pub teams: Vec<Team>,
    next_id: i32,
    /// events per team, given to its brain after the frame
    pub events: Vec<Vec<Vec<f64>>>,
    map_w: f32,
    map_h: f32,
    heights: Vec<f32>,
    /// the deepest ground on the map, read once with the heights
    deepest: f32,
    /// the geothermal vents: every site the engine gave a vent-only kind on the tape (a vent is a feature, and features
    /// are unmodelled). With none, no Geothermal stands: on Comet Catcher Remake 1.8 the engine found no vent in the
    /// whole map (gate23 f=60433, radius 36,470: -1) while the model let 92 Geothermals up on open ground (self73)
    vents: Vec<[f32; 3]>,
    /// the terrain types' speed per slope-map square by move class, and the water's damage (`ground::speed_mod`)
    terrain: HashMap<i32, Vec<f32>>,
    water_dmg: f32,
    hw: usize,
    spots: Vec<[f32; 3]>,
    /// each spot's patch on the metal layer (None for every spot on a tape without the layer)
    patches: Vec<Option<crate::metal::Patch>>,
    ext_r: f32,
    wind: (f32, f32),
    wind_now: f32,
    /// the engine's wind vectors (x, z): now, the last target and the next, and the frame in the blend (Recoil
    /// `EnvResourceHandler`)
    wind_vec: [f32; 2],
    wind_old: [f32; 2],
    wind_new: [f32; 2],
    wind_timer: i32,
    mm_level: f32,
    /// the engine's dice for the wind (the world's, not a decision): xorshift, seeded per game
    rng: u64,
    /// occupied squares: structure (and nanoframe) per square
    occ: HashMap<(i32, i32), i32>,
    /// the offsets of `closest_site`'s search out to k double squares, nearest first: a fact of the ring, made once a
    /// size (bounded by the map's size in double squares)
    /// where a building can stand, by the engine's own rule (`crate::build`, the Brain's too); each kind told to it as met
    sites: crate::build::Sites,
    /// each open path's points still to give, the next one last
    paths: HashMap<c_int, Vec<[f32; 3]>>,
    next_path: c_int,
    /// the commander def of each team (from the tape's first unit)
    com_def: i32,
    /// each def's mid position from its base, as the tape shows it (`learn_mids`)
    mid: HashMap<i32, [f32; 3]>,
    pub misses: BTreeMap<String, u32>,
    pub kills: Vec<(i32, i32, i32, i32)>,
    /// each pulse's next stock (frame), from its first stockpile order; and the kills its blasts made, taken as hits by
    /// the next combat step (BAR's `unit_juno_damage.lua` destroys what the blast reaches; the shot's metal and energy
    /// draw is not modelled)
    pub pulse_ready: BTreeMap<i32, i32>,
    pub pulse_hits: Vec<(i32, i32, f32, i32)>,
    /// the side of each shooter whose shell came down this frame, for its hits' truth lines when it died meanwhile;
    /// emptied each frame's `combat`
    pub hit_team: crate::det::HashMap<i32, i32>,
    /// the shots in the air (bounded by the guns' reload)
    shells: Vec<Shell>,
    /// damage dealt by each unit type: (shooting team, shooter def) -> (hp taken off, no overkill; that hp in the hit unit's
    /// metal), summed over the game, as the harness widget sums it into `live_dmg_hist.txt` (the live page's `dmg` view)
    pub dealt: BTreeMap<(i32, i32), (f64, f64)>,
    /// the world's truth, as the deep capture holds a real game's: `done f team id def x z` for each unit finished and
    /// `dead f team id def x z by_team` for each killed (`<out>/g00/truth.txt`), so the tools that set a decision against
    /// what happened (`hold_check`) judge an in-memory game as they judge a real one (owner, 2026-12-06: "validate each
    /// decision against reality and simulation, not just numbers")
    pub truth: Vec<String>,
    /// debug (`ANV_DRAW=<frame>`): each builder's energy drawn over the 30 s from that frame - builder, frame def, e, steps
    pub draw: BTreeMap<i32, (i32, i32, f32, u32, u32)>,
    /// the killed, still in the engine's lists until deleted at the frame kept with them (Recoil `CUnit::KillUnit`, then
    /// `CUnitHandler::DeleteUnits` once the death script is done): their enemies read them as listed after the destroyed
    /// event (gate14: 13 ids listed 1-37+ frames after theirs). The death script's length is no def fact: the next frame,
    /// the least the tape shows (#28556, killed f=12134, listed at 12135 only)
    corpses: Vec<(Unit, i32)>,
    /// the wrecks lying, by feature id, and the next id (the engine's feature ids are their own, apart from units')
    wrecks: BTreeMap<i32, Wreck>,
    next_feat: i32,
    /// `resurrect.energyCostFactor` (the tape's `Mod_getResurrectEnergyCostFactor`, else the engine's default 0.5,
    /// Recoil `ModInfo.cpp`; BAR `modrules.lua` sets 0.5)
    rez_e: f32,
    /// builders whose building stands, their build order still queued until their slow update ends it (Recoil
    /// `CBuilderCAI`: the order is finished at the builder's next command update, and only then idle; gate13 f=381 done,
    /// idle at 391; gate14 f=286 done, idle at 301): the brain's next order meets that late idle, as in the engine. Those
    /// whose frame was killed under them wait here too: the engine ends their order the same way (`lost`)
    ending: std::collections::BTreeMap<i32, i32>,
    /// the brain's orders of this frame: an AI's command goes out as a net message and the engine applies it at a later
    /// sim frame, after the frame's slow updates (gate14 f=301: the Bot Lab ordered in the update, the builder's idle for
    /// the Solar done at 286 told the same frame); applied at the start of the sim frame after the update's own (the
    /// update of frame f comes before frame f's sim, the tape's `F f` / `E 3 f` / events), the floor of that delay. With
    /// it, the frame of the update that gave it
    pending: Vec<(i32, Order, i16, i32, usize)>,
    /// frames an order takes on its way past that floor: the net's, measured in the game the tape came from (the brain's
    /// `[ANV-DELAY]`, the slowest order held; vs115: 28 frames, at the harness's ~60x speed, where a 1x game's net is a
    /// frame or two). Without it memory gave every order the next frame, and each building of the opening came ~1 s
    /// sooner than the real game's (vs115 against its tape: the lab 72 s in memory, 86 s real)
    /// None: drawn (`landing`)
    pub order_delay: Option<i32>,
    /// How far the game copy running the AI is behind the server, over the game: (frame, frames behind), straight
    /// between two (`--order-lag`). The owner's DSD game of 2026-12-22 fell 6 minutes behind; empty: never
    pub order_lag: Vec<(i32, i32)>,
    /// The frames a recorded game's orders landed at, in order; empty: drawn (`Play::landing`)
    pub landings: Vec<i32>,
    /// the frame the orders on their way land at, and the net's own dice
    net: (i32, u64),
    /// what each team saw of each enemy at the last look (in sight, on radar): a change is an engine event
    sight: Vec<HashMap<i32, (bool, bool)>>,
}

/// BAR's sight grids' mip levels (`gamedata/modrules.lua` `los`), game facts
const LOS_MIP: u32 = 3;
const AIR_MIP: u32 = 4;
const RADAR_MIP: u32 = 2;

/// a place as the shared site rule takes it (`crate::build`)
fn v3(p: [f32; 3]) -> crate::game::Vec3 {
    crate::game::Vec3::new(p[0], p[1], p[2])
}

fn d2(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Whether a unit that has reached waypoint `k` of its way steers at the goal `to` from there: that waypoint lies inside
/// the goal's radius `reach` (Recoil `CGroundMoveType::CanSetNextWayPoint`: `earlyCurrWayPoint`, the one reached, within
/// `goalRadius` of `goalPos`, sets `atEndOfPath`), or the next one is the goal itself. The next one lying inside the
/// radius is not enough: read so, a Construction Bot at (1571,3184) with its last bend at (2584,2390), 136 elmos from the
/// site at (2560,2256), left that bend out, went straight at the site into a closed hollow at (2440,2376) and stood there
/// from f=11970 to the game's end, over 38 orders (sim lag_n26_3 u=1175)
fn to_goal(pts: &[crate::game::Vec3], k: usize, to: &[f32; 3], reach: f32) -> bool {
    let off = |i: usize| d2(&[pts[i].x, 0.0, pts[i].z], to);
    reach > 0.0 && (off(k) <= reach || k + 2 == pts.len() && off(k + 1) <= f32::EPSILON)
}

/// Which teams BARb plays when it is hosted: the last one, and every other team but ours (0) that the tape's start script
/// gives to it. Only the last was BARb, so no practice game was ever two against one, while v1a88 to v1a91 were four real
/// losses to two (owner, 2026-12-23: "you didnt play any in memory 1v2s?")
pub fn barb_teams(script: &str, teams: usize) -> Vec<usize> {
    let low = script.to_ascii_lowercase();
    let named = |t: usize| {
        low.split("[ai").skip(1).filter(|b| b.starts_with(|c: char| c.is_ascii_digit())).any(|b| {
            let has = |k: &str, v: &str| b.split([';', '\n', '{', '}']).any(|l| l.trim().split_once('=').is_some_and(|(a, x)| a == k && x == v));
            has("team", &t.to_string()) && has("shortname", "barb")
        })
    };
    (1..teams).filter(|&t| t + 1 == teams || named(t)).collect()
}

/// Whether mount `w` takes a target of this `category`, flying or not, over ground `up` high (under 0: water): a bomb takes
/// nothing in the air, a torpedo launcher nothing out of the water (Recoil `CTorpedoLauncher::TestTarget`, `TargetInWater`), a D-gun's ball
/// nothing in the air (`defs::hits_where`).
/// Without the last, a coastal launcher beside our base killed the commander on dry land at 4:21 and 4:37 of two memory games
/// on Hooked (hk_slow_2, _4)
fn aims_at(w: &Wpn, category: i32, flies: bool, up: f32) -> bool {
    w.only & category != 0 && !(w.dropped && flies) && !(w.torpedo && (flies || up >= 0.0)) && !(w.rolls && flies)
}

#[cfg(test)]
mod aims_tests {
    use super::{aims_at, Wpn};

    /// a torpedo hits what stands in water and nothing on land or in the air; a gun hits both, a bomb nothing that flies
    #[test]
    fn a_torpedo_takes_nothing_out_of_the_water() {
        let gun = Wpn { only: 1, ..Default::default() };
        let torpedo = Wpn { torpedo: true, ..gun.clone() };
        assert!(!aims_at(&torpedo, 1, false, 12.0) && !aims_at(&torpedo, 1, true, -20.0));
        assert!(aims_at(&torpedo, 1, false, -5.0));
        assert!(aims_at(&gun, 1, false, 12.0) && aims_at(&gun, 1, false, -5.0) && !aims_at(&gun, 2, false, 12.0));
        assert!(!aims_at(&Wpn { dropped: true, ..gun }, 1, true, 12.0));
    }
}

impl Pay {
    /// The lobby's bonus on what comes in (`by` 2 for +100 %): what units make, extractors and converters; what they use stays
    fn raise(&mut self, by: f32) {
        self.lumps.iter_mut().flatten().for_each(|x| *x *= by);
        self.ups.iter_mut().for_each(|u| u.3 *= by);
        self.convs.iter_mut().for_each(|c| c.2 *= by);
    }
}

#[cfg(test)]
mod raise_tests {
    use super::Pay;

    /// +100 % doubles what comes in and nothing that is used; no bonus changes nothing
    #[test]
    fn the_bonus_raises_income_alone() {
        let mut p = Pay { ups: vec![(0, 1, 1.5, 2.0)], convs: vec![(2, 70.0, 0.0172)], ..Default::default() };
        p.lumps[3] = [1.0, 15.0];
        p.raise(1.0);
        assert_eq!((p.lumps[3], p.ups[0].3), ([1.0, 15.0], 2.0));
        p.raise(2.0);
        assert_eq!((p.lumps[3], p.ups[0], p.convs[0]), ([2.0, 30.0], (0, 1, 1.5, 4.0), (2, 70.0, 0.0344)));
    }
}

#[cfg(test)]
mod barb_teams_tests {
    use super::barb_teams;

    /// A start script with these AIs, team by team, as `tools/run_match.py` writes it
    fn script(ais: &[&str]) -> String {
        let one = |(i, n): (usize, &&str)| {
            format!("[ai{i}]\r\n{{\r\n[options]\r\n{{\r\nprofile=hard_aggressive;game_config=1;\r\n}}\r\nshortname={n};\r\nteam={i};\r\n}}\r\n[team{i}]\r\n{{\r\nallyteam=1;\r\n}}\r\n")
        };
        ais.iter().enumerate().map(one).collect()
    }

    /// A tape of one against two is played against both
    #[test]
    fn both_of_two_opponents_are_barb() {
        assert_eq!(barb_teams(&script(&["Anarva", "BARb", "BARb"]), 3), vec![1, 2]);
    }

    /// One against one stays as it was, whoever the tape's opponent was, and an ally of ours is not made BARb
    #[test]
    fn a_lone_opponent_and_an_ally_stay_as_they_were() {
        assert_eq!(barb_teams(&script(&["Anarva", "BARb"]), 2), vec![1]);
        assert_eq!(barb_teams(&script(&["Anarva", "Anarva"]), 2), vec![1]);
        assert_eq!(barb_teams("", 2), vec![1]);
        assert_eq!(barb_teams(&script(&["Anarva", "Anarva", "BARb"]), 3), vec![2]);
    }
}

#[cfg(test)]
mod bend_tests {
    use super::*;
    use crate::game::Vec3;

    /// A bend far off is walked to though it lies within reach of the goal; a point reached inside that reach, or with
    /// only the goal after it, is where the unit turns to the goal
    #[test]
    fn the_last_bend_is_not_cut() {
        let to = [2560.0, 0.0, 2256.0];
        let way = [Vec3::new(1571.0, 0.0, 3184.0), Vec3::new(2584.0, 0.0, 2390.0), Vec3::new(2560.0, 0.0, 2256.0)];
        assert!(!to_goal(&way, 0, &to, 141.0));
        assert!(to_goal(&way, 1, &to, 141.0));
        // the commander of v1a78: its only waypoint (6980,636) lies in its build range of the site (7104,544)
        assert!(to_goal(&[Vec3::new(6980.0, 0.0, 636.0)], 0, &[7104.0, 0.0, 544.0], 160.0));
        assert!(to_goal(&way[1..], 0, &to, 100.0));
    }
}

impl Play {
    pub fn new(facts: Facts, teams: usize, seed: u64) -> Play {
        // without the unit files every fact a tape lacks read as 0 and nothing said so: in a copy of the code with no `ref`
        // beside it every unit crept through every turn (runs/sim/csp1-8, op50L_5-8: our commander 9 elmos behind v1a50's
        // at f=120, its first extractor built from 167 off instead of 160)
        assert!(crate::build::offline_files(), "no unit files in {}: the world in memory would be wrong", crate::build::UNIT_FILES);
        // nor without the unit scripts: built in a copy that had `ref/game` and not these, constructors began building
        // before their arms were out and nothing said so (runs/sim/pine_q3e61_1-4 and pine_split1_1-4, both void:
        // the same game with the scripts went another way from f=3450)
        let scripts = std::path::Path::new(crate::build::UNIT_SCRIPTS);
        assert!(crate::build::scripts_in(scripts), "no unit scripts in {}: the world in memory would be wrong", crate::build::UNIT_SCRIPTS);
        let rez_e = facts.get("Mod_getResurrectEnergyCostFactor").map_or(0.5, |_| facts.n("Mod_getResurrectEnergyCostFactor") as f32);
        let map_w = facts.n("Map_getWidth") as f32 * SQ;
        // each team's allyteam, from the setup script (`[teamN] ... allyteam=K;`, its newlines escaped on the tape)
        let setup = facts.get("Game_getSetupScript").cloned().unwrap_or_default().replace("\\n", "\n");
        let ally: Vec<i32> = (0..teams)
            .map(|t| {
                setup
                    .find(&format!("[team{t}]"))
                    .and_then(|i| {
                        let r = &setup[i..];
                        let end = r.find('}').unwrap_or(r.len());
                        let k = r[..end].find("allyteam=")?;
                        r[k + 9..end].split(';').next()?.trim().parse().ok()
                    })
                    .unwrap_or(t as i32)
            })
            .collect();
        let map_h = facts.n("Map_getHeight") as f32 * SQ;
        let heights: Vec<f32> = facts.arr_prefix("Map_getCornersHeightMap 1 ").iter().map(|x| *x as f32).collect();
        let hw = (map_w / SQ) as usize + 1;
        let sp = facts.arr_prefix("Map_getResourceMapSpotsPositions 0 1 ");
        let ext_r = facts.n("Map_getExtractorRadius 0") as f32;
        // the metal layer (a tape from 2026-12-07 on): each spot on its patch's middle, where BAR's spot finder puts it
        // (and `cmd_mex_denier` reads it), and an extractor paid for the share of the patch it takes (Recoil
        // `CExtractorBuilding`: the squares whose centre is inside its range); without it, the engine's spots as before
        let layer = {
            let (w, h) = ((map_w / crate::metal::SQ) as usize, (map_h / crate::metal::SQ) as usize);
            let m: Vec<i16> = facts.arr_prefix("Map_getResourceMapRaw 0 1 ").iter().map(|x| *x as i16).collect();
            if m.len() == w * h { crate::metal::Layer { w, h, m } } else { crate::metal::Layer::default() }
        };
        let raw: Vec<[f32; 3]> = sp.chunks(3).filter(|c| c.len() == 3).map(|c| [c[0] as f32, c[1] as f32, c[2] as f32]).collect();
        let patches: Vec<Option<crate::metal::Patch>> = raw.iter().map(|s| layer.patch(s[0], s[2], ext_r)).collect();
        let spots = raw.iter().zip(&patches).map(|(s, p)| p.as_ref().map_or(*s, |p| [p.mid.0, s[1], p.mid.1])).collect();
        let wind = (facts.n("Map_getMinWind") as f32, facts.n("Map_getMaxWind") as f32);
        let terrain: HashMap<i32, Vec<f32>> = (0..4)
            .map(|c| (c, facts.arr_prefix(&format!("Map_getSpeedModMap {c} ")).iter().map(|x| *x as f32).collect()))
            .collect();
        let water_dmg = facts.n("Map_getWaterDamage") as f32;
        let mm_level = facts.n("Team_getRulesParamFloat 0 mmLevel 0") as f32;
        let com_def = facts.n("Unit_getDef 7972") as i32;
        let mut vents: Vec<[f32; 3]> = Vec::new();
        for (k, ans) in facts.prefixed("Map_findClosestBuildSite ") {
            let Some(d) = k.strip_prefix("Map_findClosestBuildSite ").and_then(|r| r.split(' ').next()) else { continue };
            if facts.n(&format!("UnitDef_isNeedGeo {d}")) == 0.0 {
                continue;
            }
            let v = fields(ans).first().map(|f| arr_of(f)).unwrap_or_default();
            if v.len() == 3 && v[0] >= 0.0 && !vents.iter().any(|q| q[0] == v[0] as f32 && q[2] == v[2] as f32) {
                vents.push([v[0] as f32, v[1] as f32, v[2] as f32]);
            }
        }
        vents.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        crate::build::offline(vents.iter().map(|v| crate::game::Vec3::new(v[0], v[1], v[2])).collect());
        let mut p = Play {
            facts,
            defs: HashMap::default(),
            movers: HashMap::default(),
            ground: None,
            first: Vec::new(),
            vmax: 0.0,
            ground_best: 1.0,
            calm: HashMap::default(),
            held_fire: Default::default(),
            sight_due: vec![HashMap::default(); teams],
            sight_all: vec![true; teams],
            ghosts: vec![std::collections::BTreeSet::new(); teams],
            orders_log: std::env::var_os("ANV_ORDERS").is_some(),
            frame: -1,
            units: BTreeMap::new(),
            ally,
            boxes: crate::setup::Setup::read(&setup, map_w, map_h).boxes,
            teams: vec![Team::default(); teams],
            next_id: 1000,
            events: vec![Vec::new(); teams],
            map_w,
            map_h,
            deepest: heights.iter().copied().fold(f32::INFINITY, f32::min),
            vents,
            terrain,
            water_dmg,
            heights,
            hw,
            spots,
            patches,
            ext_r,
            wind,
            wind_now: 0.0,
            wind_vec: [0.0; 2],
            wind_old: [0.0; 2],
            wind_new: [0.0; 2],
            wind_timer: 0,
            mm_level,
            rng: seed.max(1),
            occ: HashMap::default(),
            sites: {
                let mut s = crate::build::Sites::default();
                s.size((map_w / SQ) as i32, (map_h / SQ) as i32);
                s.open = Some(Vec::new());
                s
            },
            paths: HashMap::default(),
            next_path: 1,
            com_def,
            mid: Default::default(),
            misses: BTreeMap::new(),
            kills: Vec::new(),
            pulse_ready: BTreeMap::new(),
            pulse_hits: Vec::new(),
            hit_team: Default::default(),
            shells: Vec::new(),
            dealt: BTreeMap::new(),
            truth: Vec::new(),
            draw: BTreeMap::new(),
            corpses: Vec::new(),
            wrecks: BTreeMap::new(),
            next_feat: 1,
            rez_e,
            ending: Default::default(),
            pending: Vec::new(),
            order_delay: None,
            order_lag: Vec::new(),
            landings: Vec::new(),
            net: (i32::MIN / 2, seed.max(1) ^ 0x9e37_79b9_7f4a_7c15),
            sight: vec![HashMap::default(); teams],
        };
        p.ground = p.load_ground();
        for v in p.vents.clone() {
            p.sites.vent(v3(v));
        }
        p.ground_best = p.terrain.values().flatten().copied().fold(1.0, f32::max);
        p.com_def = p.first_commander();
        // the team's own store: what the first answer had, less the commander's (it is counted with the units)
        let cd = p.def(p.com_def).storage;
        for t in &mut p.teams {
            t.cur = [1000.0, 1000.0];
            t.base_sto = [1000.0 - cd[0], 1000.0 - cd[1]];
        }
        p.load_wind();
        p
    }

    /// the tape's own commander: the def of the unit created before frame 0
    fn first_commander(&self) -> i32 {
        let ks: Vec<(&String, &String)> = self.facts.prefixed("Unit_getDef ").collect();
        // BAR's commanders are the defs named <faction>com: the one the tape's units include
        for (_, a) in &ks {
            let d = num_of(fields(a).first().copied().unwrap_or("n-1")) as i32;
            let name = self.facts.get(&format!("UnitDef_getName {d}")).cloned().unwrap_or_default();
            if name.ends_with("com") {
                return d;
            }
        }
        self.com_def
    }

    /// the teams still in the game under `deathmode=com` (the setup every real game is played with,
    /// `tools/run_match.py`): those with a commander alive, finished or not, as BAR's `game_end.lua` counts them
    /// two teams of different allyteams
    pub fn foe(&self, a: i32, b: i32) -> bool {
        self.ally.get(a as usize).copied().unwrap_or(a) != self.ally.get(b as usize).copied().unwrap_or(b)
    }

    /// The teams the engine names as a team's enemies: every one not allied with it, and Gaia, the map's own team, which
    /// Recoil keeps last (`TeamHandler::LoadFromSetup`, `skirmishAiCallback_getEnemyTeams`). BARb takes 1 off for Gaia, so
    /// without it here each hosted BARb counted no enemy team at all: the second of two gave all its fighters away
    /// (`MobileSlave`; v1a92's setup in memory: 12 of 12 never left their lab, in the real v1a90 it led 42 of its own), and
    /// each took our guns' reach at 0.4 from the first unit it saw, where the real one starts at 90 units
    fn enemy_teams(&self, team: i32) -> Vec<i32> {
        (0..=self.teams.len() as i32).filter(|&o| self.foe(o, team)).collect()
    }

    /// the allyteams with a commander standing: the game is over when one is left
    pub fn alive_sides(&mut self) -> Vec<i32> {
        let mut v: Vec<i32> = self.alive_teams().iter().map(|&t| self.ally.get(t as usize).copied().unwrap_or(t)).collect();
        v.dedup();
        v.sort();
        v.dedup();
        v
    }

    pub fn alive_teams(&mut self) -> Vec<i32> {
        let ud: Vec<(i32, i32)> = self.units.values().map(|u| (u.team, u.def)).collect();
        let mut alive: Vec<i32> = Vec::new();
        for (t, d) in ud {
            if !alive.contains(&t) && self.def(d).commander {
                alive.push(t);
            }
        }
        alive.sort();
        alive
    }

    /// a def already loaded (every standing unit's is, at its birth): for readers that hold the world shared
    pub fn def_loaded(&self, d: i32) -> Option<&Def> {
        self.defs.get(&d).map(|x| &**x)
    }
    pub fn def(&mut self, d: i32) -> &Def {
        if !self.defs.contains_key(&d) {
            let x = load_def(&self.facts, d);
            let v = self.step_most(&x);
            self.defs.insert(d, std::rc::Rc::new(x));
            if v > self.vmax {
                // a faster unit than any before: every calm and every sight forecast was made without it
                self.vmax = v;
                self.calm.clear();
                self.sight_all.iter_mut().for_each(|a| *a = true);
            }
        }
        &self.defs[&d]
    }

    /// the def, shared (no copy)
    fn rdef(&mut self, d: i32) -> std::rc::Rc<Def> {
        self.def(d);
        self.defs[&d].clone()
    }

    /// the most a unit of this def moves in a frame: its speed at the ground's best (climbing and water only slow it)
    fn step_most(&self, d: &Def) -> f32 {
        let deep = d.depth_mod.iter().copied().fold(1.0, f32::max);
        d.speed / FPS * self.ground_best * deep
    }

    /// a unit came to `p` without walking there (made, or put out of its lab): the calm of every armed enemy that
    /// could now reach it ends, and every team's sight of it is looked at again
    fn appear(&mut self, u: i32, _team: i32, _p: [f32; 3]) {
        self.stir(u);
        for d in &mut self.sight_due {
            d.remove(&u);
        }
    }

    /// the most `x` moves in a frame now: its def's most while on a trip, none standing (it stands until an order or an
    /// arrival, both events)
    fn moving(&self, x: &Unit) -> f32 {
        match &x.trip {
            Some(t) if t.arrive > self.frame => self.defs.get(&x.def).map_or(0.0, |d| self.step_most(d)),
            _ => 0.0,
        }
    }

    /// `u` appeared or began to move: its own calm is looked at again, and each enemy's calm is cut to when `u` can be in
    /// its reach at their speeds now
    fn stir(&mut self, u: i32) {
        let f = self.frame;
        self.calm.remove(&u);
        let Some(x) = self.units.get(&u) else { return };
        let (team, p, mu) = (x.team, x.pos, self.moving(x));
        let cut: Vec<(i32, i32)> = self
            .calm
            .iter()
            .filter(|(_, until)| **until > f)
            .filter_map(|(a, until)| {
                let y = self.units.get(a).filter(|y| self.foe(y.team, team))?;
                let df = self.defs.get(&y.def)?;
                let r = df.weapons.iter().map(|w| w.range).fold(0.0, f32::max);
                let gap = d2(&y.pos, &p) - r;
                let close = mu + self.moving(y);
                let k = if gap <= 0.0 {
                    0
                } else if close > 0.0 {
                    (gap / close).floor().min((i32::MAX / 4) as f32) as i32
                } else {
                    return None;
                };
                (f + k < *until).then_some((*a, f + k))
            })
            .collect();
        for (a, c) in cut {
            if c <= f {
                self.calm.remove(&a);
            } else {
                self.calm.insert(a, c);
            }
        }
    }

    fn rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Recoil `EnvResourceHandler::LoadWind`: a random direction at the mean of the map's least and most
    fn load_wind(&mut self) {
        let (mut x, mut z, mut l) = (0.0f32, 0.0f32, 0.0f32);
        while l == 0.0 {
            x = self.rand();
            z = self.rand();
            l = (x * x + z * z).sqrt();
        }
        let s = (self.wind.0 + self.wind.1) / 2.0;
        self.wind_vec = [x / l * s, z / l * s];
        self.wind_old = self.wind_vec;
        self.wind_now = s;
    }
    /// Recoil `EnvResourceHandler::Update`, once a frame (`wind_step`)
    fn update_wind(&mut self) {
        let mut w = WindWalk { vec: self.wind_vec, old: self.wind_old, new: self.wind_new, timer: self.wind_timer };
        let mut rng = self.rng;
        let mut rand = || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng >> 40) as f32 / (1u64 << 24) as f32
        };
        if let Some(now) = wind_step(self.wind, &mut w, &mut rand) {
            self.wind_now = now;
        }
        self.rng = rng;
        (self.wind_vec, self.wind_old, self.wind_new, self.wind_timer) = (w.vec, w.old, w.new, w.timer);
    }

    pub fn elevation(&self, x: f32, z: f32) -> f32 {
        if self.heights.is_empty() {
            return 0.0;
        }
        let fx = (x / SQ).clamp(0.0, (self.hw - 1) as f32);
        let hh = self.heights.len() / self.hw;
        let fz = (z / SQ).clamp(0.0, (hh - 1) as f32);
        let (x0, z0) = (fx.floor() as usize, fz.floor() as usize);
        let (x1, z1) = ((x0 + 1).min(self.hw - 1), (z0 + 1).min(hh - 1));
        let (tx, tz) = (fx - x0 as f32, fz - z0 as f32);
        let h = |x: usize, z: usize| self.heights[z * self.hw + x];
        let a = h(x0, z0) * (1.0 - tx) + h(x1, z0) * tx;
        let b = h(x0, z1) * (1.0 - tx) + h(x1, z1) * tx;
        a * (1.0 - tz) + b * tz
    }

    /// The ground as the engine's path finder reads it: the slope map, the heights and every move type on the tape (the
    /// brain's own model of it, `brain::start::ground_of`, made here from the same facts)
    fn load_ground(&self) -> Option<crate::brain::ground::Ground> {
        use crate::brain::ground::{Ground, Mover};
        let w = (self.map_w / 16.0) as usize;
        let slope: Vec<f32> = self.facts.arr_prefix("Map_getSlopeMap 1 ").iter().map(|x| *x as f32).collect();
        if w == 0 || slope.len() != w * (self.map_h / 16.0) as usize {
            return None;
        }
        let hh = 2 * slope.len() / w;
        let heights: Vec<f32> =
            (0..2 * w * hh).map(|i| self.elevation((i % (2 * w)) as f32 * 8.0 + 4.0, (i / (2 * w)) as f32 * 8.0 + 4.0)).collect();
        let mut movers: HashMap<i32, Mover> = HashMap::default();
        for (k, _) in self.facts.prefixed("UnitDef_MoveData_getPathType ") {
            let Some(d) = k.rsplit(' ').next().and_then(|d| d.parse::<i32>().ok()) else { continue };
            let g = |name: &str| self.facts.n(&format!("UnitDef_{name} {d}")) as f32;
            let pt = g("MoveData_getPathType") as i32;
            if pt < 0 || movers.contains_key(&pt) {
                continue;
            }
            let wet = g("isFloater") != 0.0 || g("isAbleToHover") != 0.0 || g("getMinWaterDepth") > 0.0;
            let df = load_def(&self.facts, d);
            movers.insert(pt, Mover {
                max_slope: g("MoveData_getMaxSlope"),
                max_depth: if wet { f32::INFINITY } else { g("MoveData_getDepth") },
                min_water: df.min_water,
                slope_mod: df.slope_mod,
                class: df.speed_class,
                depth_mod: if wet { Vec::new() } else { df.depth_mod },
                reach: Mover::reach_of(g("MoveData_getXSize") as i32),
            });
        }
        let mut gr = Ground::new(slope, w, &heights, movers);
        gr.set_terrain(self.terrain.iter().filter(|t| !t.1.is_empty()).map(|(k, v)| (*k, v.clone())).collect(), self.water_dmg);
        Some(gr)
    }

    /// The ground squares (16 elmos) under occupied squares `sq` (8 elmos): covered while any of the four is (what
    /// `Ground::built` reads); and each heightmap square told as it is (`cover8`: where each move type can stand)
    fn cover(&self, sq: impl Iterator<Item = (i32, i32)>) {
        let Some(g) = &self.ground else { return };
        for (x, z) in sq {
            let (x, z) = (x.div_euclid(2), z.div_euclid(2));
            let up = (0..4).any(|k| self.occ.contains_key(&(2 * x + k % 2, 2 * z + k / 2)));
            g.cover(x, z, up);
            for k in 0..4 {
                let (fx, fz) = (2 * x + k % 2, 2 * z + k / 2);
                g.cover8(fx, fz, self.occ.contains_key(&(fx, fz)));
            }
        }
    }

    /// The frame of the 15 a unit's slow update comes in, from its place in the engine's list: `(units / 15) + 1` are taken
    /// a frame from the front (Recoil `CUnitHandler::SlowUpdateUnits`), so it is the place in the list, never the id. By the
    /// id, our commander's builds came in frame 5 of 15 in memory and frame 1 in the engine (10,036 builds of the real
    /// games v1a30-v1a54: 0 and 1 stand out). `i`: its place by id
    fn slot_at(&self, u: i32, i: usize) -> i32 {
        let i = if self.first.contains(&u) {
            self.first.iter().filter(|c| self.units.contains_key(c)).position(|c| *c == u).unwrap_or(i)
        } else {
            i
        };
        (i / (self.units.len() / UNIT_SLOW as usize + 1)) as i32
    }

    /// How many frames past its last slow update a unit is at frame `f` (0: it has one now)
    fn since_slow(&self, f: i32, u: i32) -> i32 {
        (f - self.slot_at(u, self.units.range(..u).count())).rem_euclid(UNIT_SLOW)
    }

    /// The engine's speed factor on the ground under `pos` walking toward `to` (`ground::speed_mod`, as the brain's walk
    /// model costs it): the uphill slope and its normal from the heightmap, the water's depth, the terrain type
    fn ground_speed(&mut self, d: i32, pos: [f32; 3], to: [f32; 3]) -> f32 {
        let m = match self.movers.get(&d) {
            Some(m) => m.clone(),
            None => {
                let df = self.def(d);
                let m = std::rc::Rc::new(crate::brain::ground::Mover {
                    slope_mod: df.slope_mod,
                    class: df.speed_class,
                    depth_mod: df.depth_mod.clone(),
                    ..Default::default()
                });
                self.movers.insert(d, m.clone());
                m
            }
        };
        let (dx, dz) = (to[0] - pos[0], to[2] - pos[2]);
        let l = (dx * dx + dz * dz).sqrt();
        if l <= 0.0 {
            return 1.0;
        }
        // the slope map's square (16 elmos): its rise across, and the engine's slope = 1 - the normal's y
        let (x0, z0) = ((pos[0] / 16.0).floor() * 16.0, (pos[2] / 16.0).floor() * 16.0);
        let (a, b) = (self.elevation(x0, z0), self.elevation(x0 + 16.0, z0));
        let (c, e) = (self.elevation(x0, z0 + 16.0), self.elevation(x0 + 16.0, z0 + 16.0));
        let grad = (((b + e) - (a + c)) / 32.0, ((c + e) - (a + b)) / 32.0);
        let slope = 1.0 - 1.0 / (1.0 + grad.0 * grad.0 + grad.1 * grad.1).sqrt();
        let depth = (-self.elevation(pos[0], pos[2])).max(0.0);
        let sw = (self.map_w / 16.0) as usize;
        let i = (z0 / 16.0) as usize * sw + (x0 / 16.0) as usize;
        let t = self.terrain.get(&m.class).and_then(|v| v.get(i)).copied().unwrap_or(1.0);
        crate::brain::ground::speed_mod(&m, slope, grad, depth, (dx / l, dz / l), t, self.water_dmg)
    }

    /// the footprint in squares, turned by the facing (1 and 3 lie east-west)
    fn foot(&mut self, d: i32, facing: i32) -> (i32, i32) {
        let df = self.def(d);
        if facing % 2 == 1 {
            (df.zs, df.xs)
        } else {
            (df.xs, df.zs)
        }
    }
    /// Recoil `CGameHelper::Pos2BuildPos`: a footprint of an odd number of double squares sits on a square's middle
    fn snap(&mut self, d: i32, p: [f32; 3], facing: i32) -> [f32; 3] {
        let (xs, zs) = self.foot(d, facing);
        let s = |v: f32, size: i32| {
            if size & 2 != 0 {
                (v / (SQ * 2.0)).floor() * SQ * 2.0 + SQ
            } else {
                ((v + SQ) / (SQ * 2.0)).floor() * SQ * 2.0
            }
        };
        let (x, z) = (s(p[0], xs), s(p[2], zs));
        [x, self.elevation(x, z), z]
    }
    fn squares(&mut self, d: i32, p: [f32; 3], facing: i32, pad: i32) -> Vec<(i32, i32)> {
        let (xs, zs) = self.foot(d, facing);
        let x0 = ((p[0] / SQ) as i32) - xs / 2 - pad;
        let z0 = ((p[2] / SQ) as i32) - zs / 2 - pad;
        let mut v = Vec::with_capacity(((xs + 2 * pad) * (zs + 2 * pad)) as usize);
        for x in x0..x0 + xs + 2 * pad {
            for z in z0..z0 + zs + 2 * pad {
                v.push((x, z));
            }
        }
        v
    }
    /// The squares a building takes: its footprint less the open squares of its yard map (a Solar's corners are open,
    /// `yardmap` "yyoyy yoooy ooooo yoooy yyoyy", and players set them corner into corner: 346 pairs stand 48 or 64 elmos
    /// apart in `runs/replays_deep.db`). With the whole box taken, 9 Solars the game allows were refused in 7 minutes
    /// (sim unfin2) and the commander was sent from site to site
    fn taken(&mut self, d: i32, p: [f32; 3], facing: i32) -> Vec<(i32, i32)> {
        let df = self.def(d);
        let k = crate::build::Kind { xs: df.xs, zs: df.zs, yard: df.yard.clone(), ..Default::default() };
        let v = self.squares(d, p, facing, 0);
        let Some(&(x0, z0)) = v.first() else { return v };
        v.into_iter().filter(|&(x, z)| k.yard_at(facing, x - x0, z - z0) != Some(0)).collect()
    }
    /// what the build rule needs of a kind, told to it once
    fn knows_site(&mut self, d: i32) {
        if self.sites.kinds.contains_key(&d) {
            return;
        }
        let df = self.rdef(d);
        // a tape that never asked (v1a16 and before): the unit's own file
        let (dif, deep, line, levels) = crate::build::offline_ground(&df.name);
        let fact = |k: &str| self.facts.get(&format!("UnitDef_{k} {d}")).map(|_| self.facts.n(&format!("UnitDef_{k} {d}")) as f32);
        let kind = crate::build::Kind {
            xs: df.xs,
            zs: df.zs,
            dif: fact("getMaxHeightDif").unwrap_or(dif),
            min_water: df.min_water,
            max_water: fact("getMaxWaterDepth").unwrap_or(deep),
            waterline: fact("getWaterline").unwrap_or(line),
            floats: df.floater,
            levels: fact("isLevelGround").map_or(levels, |x| x != 0.0),
            geo: df.need_geo,
            yard: df.yard.clone(),
            ..Default::default()
        }
        .shaped();
        self.sites.kinds.insert(d, kind);
    }
    /// Whether a building can stand there (Recoil `CGameHelper::TestUnitBuildSquare`: the slope and the water under each
    /// square, and what stands on it; a mobile unit stands aside)
    fn free(&mut self, d: i32, p: [f32; 3], facing: i32) -> bool {
        self.knows_site(d);
        let g = crate::build::Ground { c: &self.heights, w: (self.map_w / SQ) as i32, h: (self.map_h / SQ) as i32 };
        self.sites.fits(&g, d, v3(p), facing).is_some()
    }
    /// Recoil `CGameHelper::ClosestBuildPos`: the nearest place within the radius that takes the building with `min_dist`
    /// squares clear round it (`build::Sites::nearest`); (-1, 0, 0) when there is none
    fn closest_site(&mut self, d: i32, p: [f32; 3], radius: f32, min_dist: i32, facing: i32) -> [f32; 3] {
        // what needs water deeper than the map's deepest ground stands nowhere on it: the whole radius was tried and
        // built as offsets each call, 19.5 s for 3 Floating Converter sites on All That Glitters (self06 0:21,
        // `site@convert=19450/3`; the engine's 12 ms for the same 3, e2e003)
        let need = self.def(d).min_water;
        if need > 0.0 && self.deepest > -need {
            return [-1.0, 0.0, 0.0];
        }
        self.knows_site(d);
        let f = self.frame;
        self.sites.open = Some(self.units.values().filter(|u| u.open.is_some_and(|o| o <= f)).map(|u| u.id).collect());
        let g = crate::build::Ground { c: &self.heights, w: (self.map_w / SQ) as i32, h: (self.map_h / SQ) as i32 };
        match self.sites.nearest(&g, d, v3(p), radius, min_dist, facing) {
            Some((x, z)) => [x, self.elevation(x, z), z],
            None => [-1.0, 0.0, 0.0],
        }
    }
    /// a wreck came to lie there or is gone: the ground it keeps from being clear (one that blocks nothing keeps none)
    fn wreck_lies(&mut self, fd: i32, p: [f32; 3], there: bool) {
        let n = |k: &str| self.facts.n(&format!("FeatureDef_{k} {fd}"));
        if n("isBlocking") != 0.0 {
            let (xs, zs) = (n("getXSize") as i32, n("getZSize") as i32);
            self.sites.wreck(v3(p), xs, zs, there);
        }
    }
    fn place(&mut self, u: i32) {
        let (d, p, f) = {
            let x = &self.units[&u];
            (x.def, x.pos, x.facing)
        };
        if self.def(d).mobile {
            return;
        }
        self.knows_site(d);
        self.sites.lands(u, d, v3(p), f);
        if self.units[&u].built {
            self.sites.finished(u);
        }
        let sq = self.taken(d, p, f);
        for s in &sq {
            self.occ.insert(*s, u);
        }
        self.cover(sq.into_iter());
    }
    fn unplace(&mut self, u: i32) {
        self.sites.falls(u);
        let mut freed = Vec::new();
        self.occ.retain(|s, v| {
            if *v == u {
                freed.push(*s);
            }
            *v != u
        });
        self.cover(freed.into_iter());
        // an extractor stacked over another one held its squares: the one beneath holds them again when it goes
        let under: Vec<i32> = self
            .units
            .values()
            .filter(|y| self.defs.get(&y.def).is_some_and(|d| !d.mobile && d.extracts > 0.0))
            .map(|y| y.id)
            .collect();
        for e in under {
            let (d, p, f) = (self.units[&e].def, self.units[&e].pos, self.units[&e].facing);
            if self.taken(d, p, f).iter().all(|s| !self.occ.contains_key(s)) {
                self.place(e);
            }
        }
    }

    /// a team's store capacity: the start's and every finished building's
    pub fn storage(&mut self, t: i32) -> [f32; 2] {
        let mut s = self.teams[t as usize].base_sto;
        let ids: Vec<(i32, bool)> = self.units.values().filter(|u| u.team == t).map(|u| (u.def, u.built)).collect();
        for (d, b) in ids {
            if b {
                let st = self.def(d).storage;
                s[0] += st[0];
                s[1] += st[1];
            }
        }
        s
    }

    /// a unit put into the world; `by` is the unit that began it (its builder, lab or raiser; -1 for none: a commander at the
    /// start), told last on the truth's `born` line so a tool can say what each builder's time went to, as the replays'
    /// deep capture does (`builder_u`). Without it our constructors could not be set beside a winner's
    fn new_unit(&mut self, team: i32, def: i32, pos: [f32; 3], facing: i32, built: bool, by: i32) -> i32 {
        // one id for one unit: each new unit's id is the counter plus its team, the counter stepping by at least the number
        // of teams (7 kept for up to 7 teams, so every smaller game's ids stay as they were). Stepped by 7 in a 16-team
        // game, team 8's Instigator and team 1's Solar both got #15358 one frame apart (sim t16_nostuck_0 f=20547-20548):
        // the Light Laser Tower that shot the Instigator in their base read as hitting our Solar 10,623 away, its reach
        // (`hit_reach`) covered our whole base, and every frame of team 1 read `tw=1` from 11:43 to the end with 5,445
        // metal thrown away
        let id = self.next_id + team;
        self.next_id += (self.teams.len() as i32).max(7);
        let df = self.rdef(def);
        self.truth.push(format!("born {} {team} {id} {} {:.0} {:.0} {by}", self.frame, df.name, pos[0], pos[2]));
        let spot = if df.extracts > 0.0 && self.patches.iter().any(|p| p.is_some()) {
            self.spots
                .iter()
                .zip(&self.patches)
                .filter_map(|(s, p)| p.as_ref().map(|p| s[1] * p.taken(pos[0], pos[2], self.ext_r) / p.worth().max(f32::EPSILON)))
                .sum()
        } else if df.extracts > 0.0 {
            self.spots
                .iter()
                .filter(|s| d2(s, &pos) <= self.ext_r + SQ * 2.0)
                .map(|s| s[1])
                .fold(0.0, f32::max)
        } else {
            0.0
        };
        self.units.insert(
            id,
            Unit {
                id,
                team,
                def,
                pos,
                vel: [0.0; 3],
                trip: None,
                lost: None,
                hp: if built { df.health } else { (df.health * 0.0001).max(0.1) },
                progress: 0.0,
                built,
                queue: VecDeque::new(),
                facing,
                hull: facing as f32 * std::f32::consts::FRAC_PI_2,
                walked: false,
                rolls: (0.0, 0),
                guns: vec![Gun::default(); df.weapons.len()],
                making: None,
                open: None,
                passes: false,
                repeat: false,
                rally: Vec::new(),
                reload: vec![0; df.weapons.len()],
                flank: crate::flank::Flank::new(&df.flank),
                aim: None,
                want_cloak: false,
                cloaked: false,
                shot: i32::MIN / 2,
                spot,
                made: [0.0; 2],
                made_hist: [[0.0; 2]; 2],
                conv_use: 0.0,
                rest_from: self.frame,
                reclaimed: 0.0,
                ordered: i32::MIN,
                ended: i32::MIN,
                due: if built { self.frame + 1 } else { i32::MAX },
                build_on: None,
                stepped: i32::MIN,
                level: None,
                reclaim_on: None,
                stance: None,
                posed: None,
                torso: (0.0, i32::MIN / 2),
                script: None,
                aside: None,
                aside_from: 0,
                waits: i32::MIN,
                cap: f32::INFINITY,
                hit_by: (-1, i32::MIN / 2),
                repair_on: None,
                wreck_on: None,
                stun: i32::MIN,
                closed: None,
                para: 0.0,
                para_at: 0,
                low: false,
                held: false,
            },
        );
        self.place(id);
        self.appear(id, team, pos);
        if built {
            self.sight_changed(team, def);
        }
        id
    }

    fn ev(&mut self, team: i32, e: Vec<f64>) {
        self.events[team as usize].push(e);
    }

    /// The start sent: the commander is put there before frame 0 (created and finished, as the engine tells it)
    /// `coms`: each team's commander def, by its side in the setup (the engine's start unit; the brain reads the same rule,
    /// `brain::commander_of`)
    /// A def by its name (a hosted AI's commander: the side its start script gives it)
    /// every def fact on the tape (`UnitDef_*`, `WeaponDef_*`, `FeatureDef_*`), as asked and answered: what a hosted AI's
    /// own threads read (`tape::share_defs`)
    pub fn def_facts(&self) -> Vec<(String, String)> {
        ["UnitDef_", "WeaponDef_", "FeatureDef_"]
            .iter()
            .flat_map(|p| self.facts.last.range(p.to_string()..).take_while(move |(k, _)| k.starts_with(p)))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// A def by its name, from the tape's `UnitDef_getName` answers and loaded on the way: the defs are loaded as first
    /// asked, and searched among the loaded ones alone, `corcom` was none at the spawn, the hosted BARb started on the
    /// fallback's Armada Commander and played Armada in every game in memory (sim vb42 on the v1a42 tape: `armmex` x13,
    /// `armstump` x11; the real BARb, `side=Cortex`, Cortex)
    pub fn def_named(&mut self, name: &str) -> Option<i32> {
        if let Some((k, _)) = self.defs.iter().find(|(_, d)| d.name == name) {
            return Some(*k);
        }
        let want = format!("s{name}");
        let d = self
            .facts
            .prefixed("UnitDef_getName ")
            .find(|(_, a)| **a == want)
            .and_then(|(k, _)| k.strip_prefix("UnitDef_getName ")?.split(' ').next()?.parse::<i32>().ok())?;
        self.def(d);
        Some(d)
    }

    /// The engine answers a unit's place with its mid position (Recoil `skirmishAiCallback_Unit_getPos`: `midPos`), the
    /// model's middle and not the ground under it: v1a42's Vehicle Plant on the site (1360,2448) answers (1360,241.9,2446)
    /// over ground 236.9, its Solar on (1256,2664) answers y 253.1 over 237.1, and the commander started at
    /// (1232.5,2537.5) answers (1232,260.1,2534) (v1a35-v1a42; v1a04 (1377.5,2682.5) -> (1377,260.1,2679); v2a03
    /// (1957.5,1377.5) -> (1957,259.6,1374): the start in whole elmos and the mid 3 behind and 23 above). Answered
    /// with the base, memory's commander read 3.5 further south, its Solar's nearer free side was the north one
    /// (62.5 against 66.5) where the engine's was the south (the `twin` gate, v1a42 f=1: `armsolar@1240,2472` in
    /// memory, `@1240,2600` in the game), and the order's first job was another. Each def's offset is read off the
    /// tape: a building's from the site its first answer snaps to and the ground there, the commander's from the
    /// start it was given, as it stood there, facing south. It turns with the hull (`turned`): v1a50's commander at
    /// (1159,2502), turned -126 degrees, answered (1162.1,2504.4) at f=391, and unturned (1159,2499) here put its second
    /// Solar at 1224,2504 where the game's went to 1160,2440. Unmodelled still: a mobile unit's offset other than the
    /// commander's (none on the tape to read it from)
    fn learn_mids(&mut self, com: i32, start: [f32; 3]) {
        assert!(crate::build::offline_mid("armcom").is_some(), "no models.txt beside {}: run tools/model_mids.py", crate::build::UNIT_FILES);
        let firsts = self.facts.first_pos.clone();
        for (u, p) in firsts {
            let Some(d) = self.facts.get(&format!("Unit_getDef {u}")).map(|a| num_of(fields(a).first().copied().unwrap_or("n-1")) as i32) else { continue };
            if self.mid.contains_key(&d) || !self.defs.contains_key(&d) {
                continue;
            }
            let base = if d == com {
                start
            } else if !self.def(d).mobile {
                self.snap(d, p, 0)
            } else {
                continue;
            };
            let (dx, dz) = (p[0] - base[0], p[2] - base[2]);
            // a start other than the tape's (another code's choice): only the height is read
            let near = dx.abs() < SQ && dz.abs() < SQ;
            let (bx, bz) = if near { (base[0], base[2]) } else { (p[0], p[2]) };
            self.mid.insert(d, [p[0] - bx, p[1] - self.elevation(bx, bz), p[2] - bz]);
        }
    }

    /// a def's middle from its base: as a tape showed it (`learn_mids`), else its model's. Without the model's, BARb's
    /// commander, never seen standing near enough to read, was aimed from its feet: v1a21, its first extractor 210 late
    fn mid_of(&self, d: i32, name: &str) -> [f32; 3] {
        self.mid.get(&d).copied().or_else(|| crate::build::offline_mid(name)).unwrap_or([0.0; 3])
    }

    pub fn spawn_commanders(&mut self, coms: &[i32]) {
        // BAR's `game_initial_spawn` at `GameStart` (choose in game): a team with no start of its own (BARb: its
        // `CanChooseStartPos` is false, it never sends one) gets `GuessStartSpot`'s, in team order, each one placed
        // counted as claimed by the next
        for t in 0..self.teams.len() {
            if self.teams[t].start.is_none() {
                let p = self.guess_start(t);
                eprintln!("team {t}: no start of its own, BAR's guess {p:?}");
                self.teams[t].start = p;
            }
        }
        for t in 0..self.teams.len() as i32 {
            let Some(p) = self.teams[t as usize].start else { continue };
            // the game starts a commander on whole elmos (the tapes above: 1232.5 -> 1232, 1377.5 -> 1377, 1957.5 -> 1957)
            let p = [p[0].trunc(), self.elevation(p[0].trunc(), p[2].trunc()), p[2].trunc()];
            let d = coms.get(t as usize).copied().filter(|d| *d > 0).unwrap_or(self.com_def);
            if t == 0 {
                self.learn_mids(d, p);
            }
            let c = self.new_unit(t, d, p, 0, true, -1);
            // team 0's commander is the last in the engine's list (every real game captured: unit 0 is team 1's, ours the
            // next), so its slow update comes after the others'
            self.first.insert(if t == 0 { 0 } else { self.first.len() - 1 }, c);
            // BAR's `game_initial_spawn` warps the commander in stunned: paralyze damage set to its health plus
            // 3 x 0.025 of it, which the engine takes off at health / paralyzeDeclineRate (40, `gamedata/modrules.lua`)
            // a second, so 0.075 x 40 = 3 s, and the gadget clears it at `Game.spawnWarpInFrame` (3 x gameSpeed, the
            // game's `Game` table), the same frame. Unmodelled, memory's
            // commander began its first build at f=32 where the engine's began at f=106-120 (v2a03, vs115), made
            // 3 s of metal it never had (v2a03 t1 f=300: 11.6 made, memory 17.9) and planned its opening on it
            let warp = 3.0 * 0.025 * PARA_DECLINE * FPS;
            if let Some(x) = self.units.get_mut(&c) {
                x.stun = warp as i32;
                x.due = x.stun;
            }
            self.ev(t, vec![5.0, c as f64, -1.0]);
            self.ev(t, vec![6.0, c as f64]);
        }
    }

    /// BAR's start guess (`common/lib_startpoint_guesser.lua` `GuessOne`, the game's rule, its numbers the game's):
    /// the free metal spots in the box (none within the claim radius and height of a start already set) each scored by
    /// its neighbours, free ones in the box and the walkable ones outside it (10 within the claim cylinder, r^-1/2
    /// beyond); the start is 120 elmos from the best toward its nearest free neighbour, or on the spot where that is
    /// too steep. No free spot in the box: the box's point nearest the nearest walkable spot. None at all: the box's
    /// middle (`MiddleOfStartbox`)
    fn guess_start(&self, t: usize) -> Option<[f32; 3]> {
        let b = *self.boxes.get(&self.ally[t])?;
        let (claim, claim_h, walk) = (250.0 * 2.3f32, 300.0f32, 250.0 * 3.0f32);
        let inside = |x: f32, z: f32| b.x0 < x && x < b.x1 && b.z0 < z && z < b.z1;
        let nearest = |x: f32, z: f32| (x.clamp(b.x0, b.x1), z.clamp(b.z0, b.z1));
        // the engine's walkable slope (`Movedefs.lua`: acos(1 - 0.41221) less 0.02), checked 5 elmos each way
        let mtta = (1.0f32 - 0.41221).acos() - 0.02;
        let steep = |x: f32, z: f32| {
            let y = self.elevation(x, z);
            [(5.0, 0.0), (0.0, 5.0), (-5.0, 0.0), (0.0, -5.0)].iter().any(|(dx, dz)| {
                let dy = self.elevation(x + dx, z + dz) - y;
                dy.abs() > 0.1 && (dy / 5.0f32).atan().abs() > mtta
            })
        };
        let starts: Vec<[f32; 3]> = self.teams.iter().filter_map(|x| x.start).collect();
        let (mut free, mut walkable) = (Vec::new(), Vec::new());
        for s in &self.spots {
            let (mx, mz) = (s[0], s[2]);
            let my = self.elevation(mx, mz);
            let taken = starts.iter().any(|p| {
                (p[0] - mx).powi(2) + (p[2] - mz).powi(2) <= claim * claim && (my - self.elevation(p[0], p[2])).abs() <= claim_h
            });
            if taken {
                continue;
            }
            let (nx, nz) = nearest(mx, mz);
            if inside(mx, mz) {
                free.push((mx, mz, my));
            } else if (mx - nx).powi(2) + (mz - nz).powi(2) <= walk * walk {
                walkable.push((mx, mz, my));
            }
        }
        let at = |x: f32, z: f32| Some([x, self.elevation(x, z), z]);
        if free.is_empty() {
            // the Lua keeps the last walkable spot's box point that is not steep (its best distance never updates)
            let p = walkable.iter().map(|(mx, mz, _)| nearest(*mx, *mz)).filter(|(x, z)| !steep(*x, *z)).last();
            let c = b.center();
            return p.map_or(at(c.x, c.z), |(x, z)| at(x, z));
        }
        let score = |i: usize| -> f32 {
            let (ix, iz, iy) = free[i];
            free.iter().chain(walkable.iter()).filter(|(jx, jz, _)| *jx != ix || *jz != iz).map(|(jx, jz, jy)| {
                let r = ((ix - jx).powi(2) + (iz - jz).powi(2)).sqrt();
                if r <= claim && (iy - jy).abs() <= claim_h { 10.0 } else { r.powf(-0.5) }
            }).sum()
        };
        // the last of equal best (the Lua's `>=`)
        let mut best = 0;
        for i in 1..free.len() {
            if score(i) >= score(best) {
                best = i;
            }
        }
        let (bx, bz, _) = free[best];
        let near = free.iter().enumerate().filter(|(i, _)| *i != best)
            .min_by(|a, c| ((bx - a.1 .0).powi(2) + (bz - a.1 .1).powi(2)).total_cmp(&((bx - c.1 .0).powi(2) + (bz - c.1 .1).powi(2))))
            .map(|(_, p)| (p.0, p.1));
        // no other free spot (or one on the same line): the Lua's fallback toward (bx + 1, bx + 1)
        let (nx, nz) = near.filter(|(x, z)| *x != bx && *z != bz).unwrap_or((bx + 1.0, bx + 1.0));
        let norm = ((bx - nx).powi(2) + (bz - nz).powi(2)).sqrt();
        let (x, z) = (bx + 120.0 * (nx - bx) / norm, bz + 120.0 * (nz - bz) / norm);
        if steep(x, z) { at(bx, bz) } else { at(x, z) }
    }

    /// The world to frame `to`, event to event: between two events every unit moves, builds and reclaims at a constant
    /// rate and every store fills or drains at a constant flow, so the frames between are one closed-form step
    /// (`integrate`); at an event (`due`) the world does what happens then (`discrete`): an order applied, a unit's look
    /// at its orders, a build or reclaim done, a shot, a look at sight, a store at empty, full or the converters' level,
    /// the second's accounts. Nothing is stepped frame by frame
    pub fn advance_to(&mut self, to: i32) {
        while self.frame < to {
            self.take_orders();
            let (next, flows) = self.ahead(to);
            self.integrate(next - self.frame, &flows);
            self.frame = next;
            self.discrete();
            self.priority_update();
        }
    }

    /// BAR's builder priority (`luarules/gadgets/unit_builder_priority.lua`, `UpdatePassiveBuilders`), as the gadget
    /// runs it for a team with any builder on low: every `interval` frames (the stores over the incomes in frames, one
    /// at least and six at most) the high builders' draw is taken from what the team has (the store less a margin, plus
    /// the income less the pull over the interval), and each low builder in turn builds if its own draw over the
    /// interval still fits, else its build speed is 0 to the next update. The gadget's turn is its table's `pairs()`
    /// order, which no one sets; memory takes the units' ids
    fn priority_update(&mut self) {
        let f = self.frame;
        for t in 0..self.teams.len() {
            if self.teams[t].prio_due > f {
                continue;
            }
            let ti = t as i32;
            let lows: Vec<i32> = self.units.values().filter(|x| x.team == ti && x.low && x.built).map(|x| x.id).collect();
            if lows.is_empty() {
                // (no low builder: the gadget skips the team; a builder set low wakes it (`set_priority`))
                self.teams[t].prio_due = i32::MAX;
                continue;
            }
            // (draw of a builder on an unfinished target: metal under 1 counts none, as the gadget's `mcost <= 1`)
            let draw = |x: &Unit| -> Option<[f32; 2]> {
                let fr = x.build_on.and_then(|b| self.units.get(&b)).filter(|b| !b.built)?;
                let (bd, fd) = (self.defs.get(&x.def)?, self.defs.get(&fr.def)?);
                let rate = bd.build_speed / fd.build_time.max(f32::EPSILON);
                Some([if fd.cost[0] <= 1.0 { 0.0 } else { fd.cost[0] * rate }, fd.cost[1] * rate])
            };
            let sto = self.storage_of(ti);
            let tm = &self.teams[t];
            let (cur, inc, pull) = (tm.cur, tm.income, tm.pull);
            let mut interval = 1;
            if inc[0] > 0.0 {
                interval = interval.max((sto[0] * FPS / inc[0]).floor() as i32 + 1);
            }
            if interval < 6 && inc[1] > 0.0 {
                interval = interval.max((sto[1] * FPS / inc[1]).floor() as i32 + 1);
            }
            let interval = interval.min(6);
            let dur = interval as f32 / FPS;
            let low_draw: Vec<(i32, Option<[f32; 2]>)> = lows.iter().map(|u| (*u, draw(&self.units[u]))).collect();
            let any = low_draw.iter().any(|d| d.1.is_some());
            let mut high = [0.0f32; 2];
            if any {
                for x in self.units.values().filter(|x| x.team == ti && x.built && !x.low) {
                    if let Some(d) = draw(x) {
                        high[0] += d[0];
                        high[1] += d[1];
                    }
                }
            }
            // the engine's share levels at their defaults (Recoil `CTeam`: `resShare(0.99f, 0.95f)`)
            let (m_share, e_share) = (0.99, 0.95);
            let mut st_m = cur[0] - (inc[0] * 0.2).max(sto[0] * m_share * 0.01) - 1.0 + dur * (inc[0] - high[0]);
            let e_sto = sto[1] * e_share;
            let e_margin = (inc[1] * 0.4).max(e_sto * 0.01).min(e_sto);
            let conv = tm.mm_use.unwrap_or(0.0);
            let non_conv = (pull[1] - conv).max(0.0);
            let mut st_e = cur[1] - e_margin - 1.0 + dur * (inc[1] - non_conv - high[1]);
            let low_e: f32 = low_draw.iter().filter_map(|d| d.1).map(|d| d[1]).sum();
            if any && st_e - dur * low_e <= 1.0 {
                // the builders' own pull out of the team's, the rest is the non-builders' (`sumEnergyPull`): what a
                // builder pulls is its draw while it builds, none while stalled
                let pulled: f32 = self
                    .units
                    .values()
                    .filter(|x| x.team == ti && x.built && !x.held)
                    .filter_map(|x| draw(x))
                    .map(|d| d[1])
                    .sum();
                let others = (non_conv - pulled).max(0.0);
                st_e = cur[1] - e_margin - 1.0 + dur * (inc[1] - others - high[1]);
            }
            for (u, d) in low_draw {
                let mut stall = false;
                if let Some(d) = d {
                    let (pm, pe) = (d[0] * dur, d[1] * dur);
                    if pm > 0.0 || pe > 0.0 {
                        if (st_m - pm <= 0.0 && pm > 0.0) || (st_e - pe <= 0.0 && pe > 0.0) {
                            stall = true;
                        } else {
                            st_m -= pm;
                            st_e -= pe;
                        }
                    }
                }
                if let Some(x) = self.units.get_mut(&u) {
                    x.held = stall;
                }
            }
            self.teams[t].prio_due = f + interval;
        }
    }

    /// The orders landed by this frame's end, taken before the next frame runs: the engine reads them from the net between
    /// two frames and looks at them at once (`CGame::ClientReadNet`, `CCommandAI::GiveAllowedCommand`: `SlowUpdate`), so a
    /// unit drives from the very next frame. Taken at the end of the frame after, BARb's commander left a frame late on
    /// every first leg (its order of f=95 over v1a01-54: the real track 0 frames behind memory's where 1 is the same)
    fn take_orders(&mut self) {
        let f = self.frame;
        if !self.pending.iter().any(|p| p.3 <= f) {
            return;
        }
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending).into_iter().partition(|p| p.3 <= f);
        self.pending = later;
        for (u, o, opt, _, place) in now {
            if place > 0 {
                if let Some(x) = self.units.get_mut(&u) {
                    let i = place.min(x.queue.len());
                    x.queue.insert(i, o);
                }
                continue;
            }
            let unit = matches!(o, Order::Build { .. }) && self.units.get(&u).map(|x| x.def).is_some_and(|d| !self.def(d).mobile);
            self.apply(u, o, opt);
            let Some(x) = self.units.get_mut(&u).filter(|x| x.due <= f) else { continue };
            if unit {
                // a plant only notes the unit (`CFactory::StartBuild`) and begins it in its own update, the next frame's
                // (v1a32-41: the first Rover on the real frame in all ten so, one early without)
                x.due = f + 1;
            } else {
                self.act(u);
            }
        }
    }

    /// The next event up to frame `to`, and every team's flows until then. A store is the engine's own all the time: what a
    /// unit makes comes in at its slow updates, half a second's at once. A team whose store may not pay one slow-update
    /// cycle, may not hold one cycle's make, or is a cycle from the converters' level has its frames played one by one
    /// (`play_short`); else nothing is refused or lost, and the step's sums are counted (`lumped`). Held as a smooth flow
    /// instead and cut at its room, the store lost what was made but not yet in: 15 energy and 2 metal under the real one
    /// from v1a36's first building on
    fn ahead(&mut self, to: i32) -> (i32, Vec<Flow>) {
        let mut flows: Vec<Flow> = (0..self.teams.len() as i32).map(|t| self.flow(t)).collect();
        let mut next = self.due_with(&flows).min(to);
        let mut books = Vec::new();
        for (t, fl) in flows.iter().enumerate().filter(|(_, fl)| fl.near) {
            let b = self.play_short(t as i32, fl, next);
            next = b.0;
            books.push((t, b));
        }
        for (t, (end, b)) in books {
            // a building of the other side's done first ends the step for both
            let b = if end > next { self.play_short(t as i32, &flows[t], next).1 } else { b };
            Self::settle(&mut flows[t], &b, self.frame, next);
        }
        for fl in flows.iter_mut().filter(|fl| !fl.near) {
            Self::lumped(fl, self.frame, next);
        }
        (next, flows)
    }

    /// The flows of a team short of nothing over the frames after `from` to `to`: each unit's make and upkeep as often as
    /// its slot of the slow-update cycle comes in them
    fn lumped(fl: &mut Flow, from: i32, to: i32) {
        let n = |k: i32| ((to - k).div_euclid(UNIT_SLOW) - (from - k).div_euclid(UNIT_SLOW)) as f32;
        let frames = (to - from) as f32;
        let conv_m: f32 = fl.pay.convs.iter().map(|c| c.1 * c.2).sum::<f32>() * if fl.conv_s > 0.0 { 1.0 } else { 0.0 };
        let mut inc = [conv_m * frames, 0.0];
        let mut used = [0.0, fl.conv_s / FPS * frames];
        for (k, l) in fl.pay.lumps.iter().enumerate() {
            for r in 0..2 {
                inc[r] += l[r] * n(k as i32);
            }
        }
        for &(k, _, need, ext) in &fl.pay.ups {
            used[1] += need * n(k);
            inc[0] += ext * n(k);
        }
        for d in &fl.pay.draw {
            for r in 0..2 {
                used[r] += d.1[r] * frames;
            }
        }
        fl.inc = inc.map(|x| x / frames);
        fl.used = used.map(|x| x / frames);
    }

    /// A team's stores (for a comparison with a real game's recorded ones, `examples/world_check.rs`)
    pub fn books(&self, t: i32) -> [f32; 2] {
        self.teams[t as usize].cur
    }

    /// A team's last second's income, usage and pull, metal then energy (beside `d_res`'s `m_inc`, `m_exp`, `m_pull`)
    pub fn flows(&self, t: i32) -> [[f32; 2]; 3] {
        let x = &self.teams[t as usize];
        [x.income, x.usage, x.pull]
    }

    /// A short team's frames one by one, as the engine pays them, to frame `to` or the first in which a building of its
    /// own is done: at its slot of the cycle a unit's make for half a second comes in and its upkeep for half a second is
    /// paid, all or none (Recoil `CUnitHandler::SlowUpdateUnits`, `CUnit::SlowUpdate`; an extractor unpaid extracts
    /// nothing); then each builder in creation order draws its step, whole or none, of both metal and energy
    /// (`UpdateUnits`, `CUnit::AddBuildPower`). What a round leaves decides who draws the next step, so no average does:
    /// played over one cycle and spread over the frames, the Rover beside our commander's extractor was done 18-22 frames
    /// early in all ten games v1a32-41; frame by frame it is done on the real frame in all ten, the store right to 0.1
    fn play_short(&self, t: i32, fl: &Flow, to: i32) -> (i32, Sums) {
        let sh = &fl.pay;
        let sto = self.storage_of(t);
        let mut have = self.teams[t as usize].cur;
        let mut left: HashMap<i32, f32> = HashMap::default();
        for (fr, _) in sh.draw.iter().filter_map(|d| d.2) {
            left.insert(fr, 1.0 - self.units[&fr].progress);
        }
        let mut s = Sums { ups: vec![(0.0, 0.0); sh.ups.len()], steps: vec![0.0; sh.draw.len()], ..Default::default() };
        let mut f = self.frame;
        while f < to.max(self.frame + 1) {
            f += 1;
            let k = f.rem_euclid(UNIT_SLOW);
            for r in 0..2 {
                have[r] += sh.lumps[k as usize][r];
                s.inc[r] += sh.lumps[k as usize][r];
            }
            for (i, &(_, _, need, ext)) in sh.ups.iter().enumerate().filter(|(_, u)| u.0 == k) {
                if have[1] >= need {
                    have[1] -= need;
                    have[0] += ext;
                    s.used[1] += need;
                    s.inc[0] += ext;
                    s.ups[i].0 += need;
                    s.ups[i].1 += ext;
                }
            }
            // the converters take what is above their level (BAR `game_energy_conversion.lua`)
            let mut spare = (have[1] - fl.level).max(0.0);
            for &(_, c, eff) in &sh.convs {
                let a = spare.min(c);
                spare -= a;
                have[1] -= a;
                have[0] += a * eff;
                s.used[1] += a;
                s.inc[0] += a * eff;
                s.conv += a;
            }
            for r in 0..2 {
                s.over[r] += (have[r] - sto[r]).max(0.0);
                have[r] = have[r].min(sto[r]);
            }
            let mut done = false;
            for (i, &(_, n, on)) in sh.draw.iter().enumerate() {
                if have[0] >= n[0] && have[1] >= n[1] {
                    for r in 0..2 {
                        have[r] -= n[r];
                        s.used[r] += n[r];
                    }
                    s.steps[i] += 1.0;
                    if let Some((fr, share)) = on {
                        let l = left.get_mut(&fr).expect("frame");
                        *l -= share;
                        done |= *l <= 1e-5;
                    }
                }
            }
            if done {
                break;
            }
        }
        (f, s)
    }

    /// A short team's flows over its played frames after `from` to `to`: the sums a frame, so `integrate` over the same
    /// frames gives them. What one unit made and paid is counted by its own slow updates in them, half a second's each,
    /// never by the frames: a step of one frame with an extractor's update in it read 34.4 metal a second for 2.295, and
    /// the Brain, which adds up its units' makes, counted up to 1,240 metal a second it never had (sims csm, csn, cso)
    fn settle(fl: &mut Flow, s: &Sums, from: i32, to: i32) {
        let k = (to - from) as f32;
        let sh = std::mem::take(&mut fl.pay);
        fl.inc = [s.inc[0] / k, s.inc[1] / k];
        fl.used = [s.used[0] / k, s.used[1] / k];
        fl.over = [s.over[0] / k, s.over[1] / k];
        fl.conv_s = s.conv / k * FPS;
        for (i, &(slot, id, need, _)) in sh.ups.iter().enumerate() {
            let n = (to - slot).div_euclid(UNIT_SLOW) - (from - slot).div_euclid(UNIT_SLOW);
            if n <= 0 {
                continue;
            }
            fl.paid.insert(id, if need > 0.0 { (s.ups[i].0 / need / n as f32).min(1.0) } else { 1.0 });
            if let Some(m) = fl.make.get_mut(&id) {
                m[0] += s.ups[i].1 / (n * UNIT_SLOW) as f32 * FPS;
            }
        }
        for (i, d) in sh.draw.iter().enumerate() {
            fl.paid.insert(d.0, s.steps[i] / k);
        }
        let mut left = s.conv / k;
        for &(id, c, eff) in &sh.convs {
            let a = left.min(c);
            left -= a;
            if let Some(m) = fl.make.get_mut(&id) {
                m[0] += a * eff * FPS;
            }
        }
        fl.pay = sh;
    }

    /// one sim frame (the old driver's call)
    pub fn step(&mut self) {
        let to = self.frame + 1;
        self.advance_to(to);
    }

    /// the next frame the world has something to do or tell
    pub fn due(&mut self) -> i32 {
        self.ahead(i32::MAX).0
    }

    pub fn due_why(&mut self) -> &'static str {
        let d = self.ahead(i32::MAX).0;
        let g = self.frame;
        if self.pending.iter().any(|p| p.3.max(g + 1) == d) { return "pending"; }
        if self.units.values().any(|x| x.due == d) {
            let x = self.units.values().find(|x| x.due == d).unwrap();
            return match x.queue.front() { Some(Order::Move(_)) => "unit-move", Some(Order::Fight(_)) => "unit-fight", Some(Order::Patrol(_)) => "unit-patrol", Some(Order::Attack(_) | Order::Dgun(_)) => "unit-attack", Some(Order::Build{..}) => "unit-build", Some(Order::Guard(_)) => "unit-guard", Some(Order::Repair(_)) => "unit-repair", Some(Order::Reclaim(_)) => "unit-reclaim", _ => "unit-other" };
        }
        for x in self.units.values() {
            if x.built && self.defs.get(&x.def).is_some_and(|df| !df.weapons.is_empty()) {
                let c = self.calm.get(&x.id).copied().unwrap_or(i32::MIN);
                let v = if c > g { c } else { x.ready().unwrap_or(g + 1) };
                if v.max(g+1) == d { return if c > g { "calm" } else { "reload" }; }
            }
        }
        if d % 30 == 0 { return "second"; }
        if d % 15 == 0 { return "sight"; }
        "other"
    }

    fn due_with(&self, flows: &[Flow]) -> i32 {
        let g = self.frame;
        // the second's accounts (income, usage, pull; the deep capture's positions)
        let mut d = (g.div_euclid(FPS as i32) + 1) * FPS as i32;
        for p in &self.pending {
            d = d.min(p.3.max(g + 1));
        }
        for s in &self.shells {
            d = d.min(s.due.min(s.steers_to));
        }
        // each nanoframe's and reclaimed unit's rate, summed over the units on it: one pass
        let mut build: HashMap<i32, f32> = HashMap::default();
        let mut recl: HashMap<i32, f32> = HashMap::default();
        // each wreck's share a frame: reclaimed (left falling) and raised (raised rising), summed over its workers
        let mut wrk: HashMap<(i32, bool), f32> = HashMap::default();
        for x in self.units.values() {
            d = d.min(x.due);
            // a closed Solar makes energy again: the flows change there
            if let Some(l) = x.lit(self.defs.get(&x.def).map(|d| &**d)).filter(|&l| l > g) {
                d = d.min(l);
            }
            if let Some((w, raise)) = x.wreck_on {
                if let (Some(wr), Some(bd)) = (self.wrecks.get(&w), self.defs.get(&x.def)) {
                    let r = if raise {
                        bd.rez_speed / self.defs.get(&wr.udef).map_or(f32::MAX, |u| u.build_time.max(f32::EPSILON))
                    } else {
                        bd.reclaim_speed / wr.rtime
                    };
                    *wrk.entry((w, raise)).or_insert(0.0) += r / FPS;
                }
            }
            if let Some(fr) = x.build_on.and_then(|b| self.units.get(&b)).filter(|b| !b.built) {
                // the frame after its levelling its power goes in: the step ends there
                if let Some((_, last)) = fr.level.filter(|l| l.0 == x.id && l.1 > g) {
                    d = d.min(last);
                }
                let bp = self.defs.get(&x.def).map_or(0.0, |d| d.build_speed);
                let bt = self.defs.get(&fr.def).map_or(f32::EPSILON, |d| d.build_time.max(f32::EPSILON));
                let paid = flows.get(x.team as usize).and_then(|fl| fl.paid.get(&x.id)).copied().unwrap_or(0.0);
                *build.entry(fr.id).or_insert(0.0) += bp / bt / FPS * paid;
            }
            if let Some(e) = x.reclaim_on.and_then(|e| self.units.get(&e)) {
                let rs = self.defs.get(&x.def).map_or(0.0, |d| d.reclaim_speed);
                let bt = self.defs.get(&e.def).map_or(f32::EPSILON, |d| d.build_time.max(f32::EPSILON));
                *recl.entry(e.id).or_insert(0.0) += rs / bt / FPS;
            }
            if x.built && self.defs.get(&x.def).is_some_and(|df| !df.weapons.is_empty()) {
                let c = self.calm.get(&x.id).copied().unwrap_or(i32::MIN);
                d = d.min(if c > g { c } else { x.ready().unwrap_or(g + 1) });
            }
        }
        for (fr, r) in build {
            if r > 0.0 {
                d = d.min(g + ((1.0 - self.units[&fr].progress) / r).ceil().max(1.0) as i32);
            }
        }
        for (e, r) in recl {
            if r > 0.0 {
                d = d.min(g + ((1.0 - self.units[&e].reclaimed) / r).ceil().max(1.0) as i32);
            }
        }
        for ((w, raise), r) in wrk {
            if let Some(x) = self.wrecks.get(&w).filter(|_| r > 0.0) {
                let left = if raise { 1.0 - x.raised } else { x.left };
                d = d.min(g + (left / r).ceil().max(1.0) as i32);
            }
        }
        // sight is looked at with the slow update, the pairs that can have changed
        let sight = if self.sight_all.iter().any(|a| *a) {
            g + 1
        } else {
            self.sight_due.iter().flat_map(|m| m.values().copied()).min().unwrap_or(i32::MAX)
        };
        if sight < i32::MAX {
            d = d.min((sight.max(g + 1) + UNIT_SLOW - 1).div_euclid(UNIT_SLOW) * UNIT_SLOW);
        }
        // BAR's builder priority weighs a team's low builders again (`priority_update`)
        for tm in &self.teams {
            d = d.min(tm.prio_due.max(g + 1));
        }
        // a store at empty, full or the converters' level
        // (a short team's are met frame by frame in `play_short`)
        for (t, fl) in flows.iter().enumerate().filter(|(_, fl)| !fl.near) {
            let sto = self.storage_of(t as i32);
            let cur = self.teams[t].cur;
            for r in 0..2 {
                let net = fl.inc[r] - fl.used[r];
                let mut cross = |k: f32| d = d.min(g + k.ceil().max(1.0) as i32);
                // where its frames are played one by one again (`ahead`)
                let (cycle, room) = ((fl.pull[r] + fl.gross[r]) * UNIT_SLOW as f32, fl.gross[r] * UNIT_SLOW as f32);
                if net < 0.0 {
                    cross((cur[r] - cycle) / -net);
                }
                if net > 0.0 {
                    cross((sto[r] - room - cur[r]) / net);
                }
                if r == 1 && !fl.pay.convs.is_empty() {
                    if net < 0.0 && cur[1] > fl.level {
                        cross((cur[1] - fl.level - cycle) / -net);
                    }
                    if net > 0.0 && cur[1] < fl.level {
                        cross((fl.level - cycle - cur[1]) / net);
                    }
                }
            }
        }
        d.max(g + 1)
    }

    fn storage_of(&self, t: i32) -> [f32; 2] {
        let mut s = self.teams[t as usize].base_sto;
        for x in self.units.values().filter(|x| x.team == t && x.built) {
            if let Some(d) = self.defs.get(&x.def) {
                s[0] += d.storage[0];
                s[1] += d.storage[1];
            }
        }
        s
    }

    /// A team's flows now. Every built unit makes its make, its negative upkeep, its wind; an upkeep payer pays its
    /// energy (an extractor unpaid extracts nothing, Recoil `CUnit::SlowUpdate`); a builder draws build power x cost /
    /// build time. With the stores above a cycle's need all is paid; a short team's frames are played one by one
    /// (`play_short`), and this gives what they are played with. The converters (BAR `game_energy_conversion.lua`) take the energy
    /// above the team's `mmLevel` at their capacity, and at the level what is left over
    fn flow(&self, t: i32) -> Flow {
        let mut fl = Flow::default();
        let sto = self.storage_of(t);
        let cur = self.teams[t as usize].cur;
        fl.level = sto[1] * self.mm_level;
        let mut base = [0.0f32; 2];
        // (id, energy need a frame, metal it extracts a frame when paid)
        let mut upkeep: Vec<(i32, f32, f32)> = Vec::new();
        // (id, metal and energy need a frame, the nanoframe and its share of it a step)
        let mut builders: Vec<(i32, [f32; 2], Option<(i32, f32)>)> = Vec::new();
        // (id, energy capacity a second, efficiency)
        let mut convs: Vec<(i32, f32, f32)> = Vec::new();
        for x in self.units.values().filter(|x| x.team == t) {
            let Some(df) = self.defs.get(&x.def) else { continue };
            if x.built && self.frame >= x.stun {
                let mut m = [df.make[0], df.make[1]];
                // (a Solar closed by a hit makes none until it is open: its script's `ACTIVATION`)
                if df.upkeep[1] < 0.0 && x.lit(Some(df)).is_none_or(|l| self.frame >= l) {
                    m[1] -= df.upkeep[1];
                }
                if df.wind > 0.0 {
                    m[1] += self.wind_now.min(df.wind);
                }
                base[0] += m[0];
                base[1] += m[1];
                fl.make.insert(x.id, m);
                // a cloak on is paid each slow update as an upkeep is (Recoil `CUnit::UpdateCloak`, `UseEnergy`), moving at
                // its moving cost; unpaid, it drops (`cloaks`)
                let cloak_e = df.cloak.filter(|_| x.cloaked).map_or(0.0, |c| if x.vel[0] != 0.0 || x.vel[2] != 0.0 { c.1 } else { c.0 });
                if df.upkeep[1] > 0.0 || cloak_e > 0.0 {
                    // (an extractor with no upkeep of its own extracts whether its cloak is paid or not)
                    let ext = if df.upkeep[1] > 0.0 { df.extracts * x.spot / FPS } else { 0.0 };
                    upkeep.push((x.id, (df.upkeep[1].max(0.0) + cloak_e) / FPS, ext));
                }
                if df.upkeep[1] <= 0.0 && df.extracts > 0.0 {
                    let e = fl.make.get_mut(&x.id).expect("made");
                    e[0] += df.extracts * x.spot;
                    base[0] += df.extracts * x.spot;
                }
                if let Some((c, eff)) = df.conv {
                    convs.push((x.id, c, eff));
                }
            }
            // (a low builder the priority gadget stalled has build speed 0: it draws and builds nothing, `priority_update`)
            if let Some(f) = x.build_on.and_then(|f| self.units.get(&f)).filter(|f| !x.held && !f.built && !self.levels(f, x.id)) {
                if let Some(fd) = self.defs.get(&f.def) {
                    let share = df.build_speed / fd.build_time.max(f32::EPSILON) / FPS;
                    builders.push((x.id, [fd.cost[0] * share, fd.cost[1] * share], Some((f.id, share))));
                }
            }
            // a raise is the builder's own step, as a build is (Recoil `CBuilder::Update`, resurrect: `UseEnergy` of the
            // unit's energy x the factor x the step): in the team's use and pull, and cut with the youngest builders' jobs.
            // Paid from the store beside the books, the raises emptied it unseen: rez06 22:00, the forecast at 6,488
            // energy 30 s on against 0 in the game, 34,603 metal thrown away while energy stood at 0
            if let Some(ud) = x.wreck_on.filter(|w| w.1).and_then(|w| self.wrecks.get(&w.0)).and_then(|wr| self.defs.get(&wr.udef)) {
                let share = df.rez_speed / ud.build_time.max(f32::EPSILON) / FPS;
                builders.push((x.id, [0.0, ud.cost[1] * self.rez_e * share], None));
            }
        }
        let inc_e = base[1] / FPS;
        fl.gross = [
            base[0] / FPS + upkeep.iter().map(|u| u.2).sum::<f32>() + convs.iter().map(|c| c.1 * c.2).sum::<f32>() / FPS,
            inc_e,
        ];
        // both inputs in one check, as the engine's step is (`CUnit::AddBuildPower`, `HaveResources`). Paid to the oldest
        // first instead, each its share of the metal and its energy at that share, the oldest jobs' energy ran on: 3,391
        // energy a second on 188 metal and the stall stop at 19:38 (sim rd15b f=35250-35341), where v1a51 1:00-2:00 paid
        // 0.34 of the metal pulled and 0.35 of the energy
        convs.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        fl.pay.convs = convs.iter().map(|c| (c.0, c.1 / FPS, c.2)).collect();
        let mut up = upkeep.iter().peekable();
        for (i, (&id, _)) in self.units.iter().enumerate().filter(|(_, (_, x))| x.team == t) {
            let Some(m) = fl.make.get(&id) else { continue };
            let k = self.slot_at(id, i).rem_euclid(UNIT_SLOW);
            let paid = up.next_if(|u| u.0 == id);
            // an extractor without upkeep has its metal in its make already; one with, when it is paid
            for r in 0..2 {
                fl.pay.lumps[k as usize][r] += m[r] * UNIT_SLOW as f32 / FPS;
            }
            if let Some(u) = paid {
                fl.pay.ups.push((k, id, u.1 * UNIT_SLOW as f32, u.2 * UNIT_SLOW as f32));
            }
        }
        fl.pay.raise(1.0 + self.teams[t as usize].bonus);
        let need: [f32; 2] = [0, 1].map(|r| builders.iter().map(|b| b.1[r]).sum::<f32>());
        fl.pull = [need[0], need[1] + upkeep.iter().map(|u| u.1).sum::<f32>()];
        fl.near = (0..2).any(|r| {
            let cycle = (fl.pull[r] + fl.gross[r]) * UNIT_SLOW as f32;
            fl.pull[r] > 0.0 && cur[r] < cycle
                || cur[r] + fl.gross[r] * UNIT_SLOW as f32 > sto[r]
                || r == 1 && !convs.is_empty() && (cur[1] - fl.level).abs() < cycle
        });
        fl.pay.draw = builders;
        if fl.near {
            return fl;
        }
        let builders = &fl.pay.draw;
        let paid_up: f32 = upkeep.iter().map(|u| u.1).sum();
        // metal: base and extraction
        let mut inc_m = base[0] / FPS;
        for &(id, _, ext) in &upkeep {
            inc_m += ext;
            if let Some(m) = fl.make.get_mut(&id) {
                m[0] += ext * FPS;
            }
        }
        // converters, the best first
        let cap: f32 = convs.iter().map(|c| c.1).sum::<f32>() / FPS;
        let conv = if cur[1] > fl.level { cap } else { 0.0 };
        fl.conv_s = conv * FPS;
        let mut left = fl.conv_s;
        for &(id, c, eff) in &convs {
            let a = left.min(c).max(0.0);
            left -= c;
            inc_m += a * eff / FPS;
            if let Some(m) = fl.make.get_mut(&id) {
                m[0] += a * eff;
            }
        }
        let mut used = [0.0f32, paid_up + conv];
        let mut pull = [0.0f32, upkeep.iter().map(|u| u.1).sum::<f32>() + cap.min(conv.max(0.0))];
        for &(id, n, _) in builders {
            for r in 0..2 {
                used[r] += n[r];
                pull[r] += n[r];
            }
            fl.paid.insert(id, 1.0);
        }
        for &(id, _, _) in &upkeep {
            fl.paid.insert(id, 1.0);
        }
        fl.inc = [inc_m, inc_e];
        fl.used = used;
        fl.pull = pull;
        fl
    }

    /// `dt` frames at the flows: stores, builds, reclaims, movement, the slow updates' healing and make answers
    fn integrate(&mut self, dt: i32, flows: &[Flow]) {
        if dt <= 0 {
            return;
        }
        let (f0, k) = (self.frame, dt as f32);
        for _ in 0..dt {
            self.update_wind();
        }
        for (t, fl) in flows.iter().enumerate() {
            let sto = self.storage_of(t as i32);
            let tm = &mut self.teams[t];
            for r in 0..2 {
                let was = tm.cur[r];
                let mut c = was + (fl.inc[r] - fl.used[r] - fl.over[r]) * k;
                tm.over[r] += fl.over[r] * k;
                if c > sto[r] {
                    tm.over[r] += c - sto[r];
                    c = sto[r];
                }
                tm.cur[r] = c.max(0.0);
                tm.acc[0][r] += fl.inc[r] * k;
                tm.acc[1][r] += fl.used[r] * k;
                tm.acc[2][r] += fl.pull[r] * k;
            }
            tm.acc_s += k;
            if fl.conv_s > 0.0 || tm.mm_use.is_some() || fl.level > 0.0 && fl.conv_s > 0.0 {
                tm.mm_use = Some(fl.conv_s);
            }
        }
        // builds and reclaims
        let work: Vec<(i32, i32, f32)> = self
            .units
            .values()
            .filter_map(|b| b.build_on.map(|f| (b.id, f, flows.get(b.team as usize).and_then(|fl| fl.paid.get(&b.id)).copied().unwrap_or(0.0))))
            .collect();
        for (b, f, paid) in work {
            let bp = self.units.get(&b).and_then(|x| self.defs.get(&x.def)).map_or(0.0, |d| d.build_speed);
            let Some(fd) = self.units.get(&f).filter(|x| !x.built).and_then(|x| self.defs.get(&x.def)).cloned() else { continue };
            let share = bp / fd.build_time.max(f32::EPSILON) / FPS * paid * k;
            if share <= 0.0 {
                continue;
            }
            let x = self.units.get_mut(&f).expect("frame");
            x.progress = (x.progress + share).min(1.0);
            x.hp = (x.hp + fd.health * share).min(fd.health);
            x.rest_from = f0 + dt;
            self.units.get_mut(&b).expect("builder").stepped = f0 + dt;
        }
        let rep: Vec<(i32, i32)> = self.units.values().filter_map(|b| b.repair_on.map(|e| (b.id, e))).collect();
        for (b, e) in rep {
            let bp = self.units.get(&b).and_then(|x| self.defs.get(&x.def)).map_or(0.0, |d| d.build_speed);
            let Some(ed) = self.units.get(&e).filter(|x| x.built).and_then(|x| self.defs.get(&x.def)).cloned() else { continue };
            let x = self.units.get_mut(&e).expect("repaired");
            x.hp = (x.hp + ed.health * bp / ed.build_time.max(f32::EPSILON) / FPS * k).min(ed.health);
        }
        let recl: Vec<(i32, i32)> = self.units.values().filter_map(|b| b.reclaim_on.map(|e| (b.id, e))).collect();
        for (b, e) in recl {
            let rs = self.units.get(&b).and_then(|x| self.defs.get(&x.def)).map_or(0.0, |d| d.reclaim_speed);
            let Some(ed) = self.units.get(&e).and_then(|x| self.defs.get(&x.def)).cloned() else { continue };
            let x = self.units.get_mut(&e).expect("reclaimed");
            x.reclaimed += rs / ed.build_time.max(f32::EPSILON) / FPS * k;
            x.hp = (x.hp - ed.health * rs / ed.build_time.max(f32::EPSILON) / FPS * k).max(0.0);
        }
        // wrecks worked: a reclaim gives back its share of the corpse's metal and energy (to the store's room); a raise steps
        // by the share of its energy step the team paid (in the builders' flows, youngest cut first)
        let ww: Vec<(i32, i32, i32, bool)> = self.units.values().filter_map(|b| b.wreck_on.map(|(w, r)| (b.id, b.team, w, r))).collect();
        for (b, t, w, raise) in ww {
            let Some(bd) = self.units.get(&b).and_then(|x| self.defs.get(&x.def)).cloned() else { continue };
            let Some(x) = self.wrecks.get(&w).cloned() else { continue };
            let sto = self.storage_of(t);
            if raise {
                // its energy is in the team's books (the builders' flows above): the step is the share they paid
                let Some(ud) = self.defs.get(&x.udef).cloned() else { continue };
                let paid = flows.get(t as usize).and_then(|fl| fl.paid.get(&b)).copied().unwrap_or(0.0);
                let step = (bd.rez_speed / ud.build_time.max(f32::EPSILON) / FPS * k * paid).min(1.0 - x.raised);
                self.wrecks.get_mut(&w).expect("wreck").raised += step;
            } else {
                let step = (bd.reclaim_speed / x.rtime / FPS * k).min(x.left);
                let tm = &mut self.teams[t as usize];
                // a wreck pays with the bonus, a unit taken apart without it (`CUnit::AddResources`, `useIncomeMultiplier`)
                let step_paid = step * (1.0 + tm.bonus);
                for r in 0..2 {
                    // counted as income, as Recoil's `CTeam::AddMetal`/`AddEnergy` count a reclaim in `resIncome`: kept
                    // out, the income the Brain read missed 14 reclaimers' ~90 m/s (sim shot2 f=33450, inc 34 m/s)
                    tm.acc[0][r] += x.res[r] * step_paid;
                    let c = tm.cur[r] + x.res[r] * step_paid;
                    tm.over[r] += (c - sto[r]).max(0.0);
                    tm.cur[r] = c.min(sto[r]);
                }
                self.wrecks.get_mut(&w).expect("wreck").left -= step;
            }
        }
        // movement, and each unit's slow updates in the step (healing, the flank's swing, the make it answers)
        let (mw, mh) = (self.map_w, self.map_h);
        let ids: Vec<i32> = self.units.keys().copied().collect();
        for (i, u) in ids.into_iter().enumerate() {
            let (moved, d, team, built, blocked) = {
                let x = &self.units[&u];
                let mut moved = x.trip.as_ref().map(|t| t.at(f0 + dt));
                // stopped: what is left of its speed carries it on along its front, onto no ground it can't stand on and
                // into no building (`slide`): where the whole step is blocked it stops there, its speed gone
                let mut blocked = false;
                if moved.is_none() && x.built && x.rolls.0 > 0.0 {
                    let dec = self.defs.get(&x.def).filter(|d| d.mobile && !d.flies && d.dec > 0.0).map(|d| d.dec);
                    let go = dec.map_or(0.0, |dec| rolled(x.rolls.0, dec, f0 + dt - x.rolls.1) - rolled(x.rolls.0, dec, f0 - x.rolls.1));
                    if go > 0.0 {
                        let to = self.slide(x.def, x.pos, [x.pos[0] + x.hull.sin() * go, x.pos[1], x.pos[2] + x.hull.cos() * go], x.hull);
                        blocked = to == x.pos;
                        moved = Some((to, x.vel));
                    }
                }
                (moved, x.def, x.team, x.built, blocked)
            };
            if blocked {
                self.units.get_mut(&u).expect("u").rolls.0 = 0.0;
            }
            if let Some((p, v)) = moved {
                let (nx, nz) = (p[0].clamp(0.0, mw), p[2].clamp(0.0, mh));
                let y = self.elevation(nx, nz);
                let x = self.units.get_mut(&u).expect("u");
                x.pos = [nx, y, nz];
                x.vel = v;
            }
            self.turn_hull(u, dt);
            let n = {
                let s = self.slot_at(u, i);
                (f0 + dt - s).div_euclid(UNIT_SLOW) - (f0 - s).div_euclid(UNIT_SLOW)
            };
            if n <= 0 || !built {
                continue;
            }
            let Some(df) = self.defs.get(&d).cloned() else { continue };
            let make = flows.get(team as usize).and_then(|fl| fl.make.get(&u)).copied().unwrap_or([0.0; 2]);
            let conv = flows.get(team as usize).filter(|_| df.conv.is_some()).map(|fl| fl.conv_s);
            let end = f0 + dt;
            let x = self.units.get_mut(&u).expect("u");
            for _ in 0..n.min(3) {
                x.made = [(x.made_hist[0][0] + x.made_hist[1][0]) / 2.0, (x.made_hist[0][1] + x.made_hist[1][1]) / 2.0];
                x.made_hist = [make, x.made_hist[0]];
            }
            for _ in 0..n {
                x.flank.slow(&df.flank);
            }
            if x.hp < df.health {
                let idle = if end - x.rest_from > df.idle_time { df.heal[1] } else { 0.0 };
                x.hp = (x.hp + (idle + df.heal[0]) * n as f32).min(df.health);
            }
            if let (Some((c, eff)), Some(_)) = (df.conv, conv) {
                x.conv_use = if eff > 0.0 { (make[0] / eff).min(c) } else { 0.0 };
            }
        }
    }

    /// what happens at this frame
    fn discrete(&mut self) {
        let f = self.frame;
        self.corpses.retain(|c| c.1 >= f);
        // builds done
        let done: Vec<i32> = self.units.values().filter(|x| !x.built && x.progress >= 1.0 - 1e-5).map(|x| x.id).collect();
        for u in done {
            self.finish(u);
        }
        // reclaims done
        let gone: Vec<i32> = self.units.values().filter(|x| x.reclaimed >= 1.0 - 1e-5).map(|x| x.id).collect();
        for e in gone {
            self.reclaimed(e);
        }
        // wrecks reclaimed away or raised
        let ends: Vec<(i32, bool)> = self
            .wrecks
            .iter()
            .filter_map(|(&w, x)| if x.raised >= 1.0 - 1e-5 { Some((w, true)) } else if x.left <= 1e-5 { Some((w, false)) } else { None })
            .collect();
        for (w, raised) in ends {
            self.wreck_done(w, raised);
        }
        let ids: Vec<i32> = self.units.values().filter(|x| x.due <= f).map(|x| x.id).collect();
        for u in ids {
            if self.units.get(&u).is_some_and(|x| x.due <= f) {
                self.act(u);
            }
        }
        self.combat();
        // the engine's sight is redrawn as units move and tells the AI each enemy entering and leaving it (13-16): the
        // brain runs on those events, never polls for them. Looked at with the slow update
        if f % UNIT_SLOW == 0 {
            self.cloaks();
            self.sight_events();
        }
        if f % FPS as i32 == 0 {
            // where the armed mobile units stand and point, each second, as the deep capture samples a real game (`d_pos`)
            let at: Vec<String> = self
                .units
                .values()
                .filter(|u| u.built && self.defs.get(&u.def).is_some_and(|d| !d.weapons.is_empty() && d.speed > 0.0 && d.build_speed <= 0.0))
                .map(|u| format!("pos {} {} {} {} {:.0} {:.0} {:.2}", f, u.team, u.id, self.defs[&u.def].name, u.pos[0], u.pos[2], u.hull))
                .collect();
            self.truth.extend(at);
            // and the builders that walk, in rows of their own (`bpos`): what closes the walk forecast every job is weighed
            // by (`walk_secs`) against the walk made. Without them it could only be closed on the building's first frame,
            // which holds the build's wait too
            let at: Vec<String> = self
                .units
                .values()
                .filter(|u| u.built && self.defs.get(&u.def).is_some_and(|d| d.speed > 0.0 && d.build_speed > 0.0))
                .map(|u| format!("bpos {} {} {} {} {:.0} {:.0} {:.2}", f, u.team, u.id, self.defs[&u.def].name, u.pos[0], u.pos[2], u.hull))
                .collect();
            self.truth.extend(at);
            // the engine's figures are written by its team update (`CTeam::ResetResourceState`), none of which has run at
            // the start: its income at f=1 is 0 (chk208: `eFree=0.6`, the store's 1000 over the 1641 s horizon and no
            // income), so the first second's frames go into the next one's figures
            let room: Vec<[f32; 2]> = (0..self.teams.len()).map(|t| self.storage_of(t as i32)).collect();
            for (t, sto) in self.teams.iter_mut().zip(room).filter(|_| f > 0) {
                // what was held over the store's room goes back in, and the rest is thrown away (`Team::over`)
                for r in 0..2 {
                    let c = t.cur[r] + std::mem::take(&mut t.over[r]);
                    t.waste[r] += (c - sto[r]).max(0.0);
                    t.cur[r] = c.min(sto[r]);
                }
                if t.acc_s > 0.0 {
                    let per = |a: [f32; 2]| a.map(|x| x * FPS / t.acc_s);
                    t.income = per(t.acc[0]);
                    t.usage = per(t.acc[1]);
                    t.pull = per(t.acc[2]);
                }
                t.acc = [[0.0; 2]; 3];
                t.acc_s = 0.0;
            }
            // what each team made, was asked for and paid that second, so a store forecast that missed can be split into
            // income read wrong, draws that never came and draws not foreseen (sim mt_3 f=17550: 553 energy forecast 10 s
            // on, 1,671 in the game, and only the draws asked for in the log): `rate f team m_inc m_pull m_paid e_inc
            // e_pull e_paid`
            let rates: Vec<String> = self
                .teams
                .iter()
                .enumerate()
                .map(|(i, t)| format!("rate {f} {i} {:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", t.income[0], t.pull[0], t.usage[0], t.income[1], t.pull[1], t.usage[1]))
                .collect();
            self.truth.extend(rates);
        }
    }

    /// a nanoframe done: built, told, its builders' orders ended (`done_building`) and those on it looked at
    fn finish(&mut self, f: i32) {
        let df = {
            let d = self.units[&f].def;
            self.rdef(d)
        };
        let frame = self.frame;
        let script = self.script_of(&df, frame);
        let x = self.units.get_mut(&f).expect("frame");
        x.built = true;
        x.script = script;
        x.progress = 1.0;
        x.hp = df.health;
        x.due = frame + 1;
        let (xt, xp) = (x.team, x.pos);
        self.sight_changed(xt, self.units[&f].def);
        self.sites.finished(f);
        self.truth.push(format!("done {frame} {xt} {f} {} {:.0} {:.0}", df.name, xp[0], xp[2]));
        self.ev(xt, vec![6.0, f as f64]);
        // BAR's `unit_mex_upgrade_reclaimer`: an extractor done over another (within 10 of its centre) destroys it and
        // refunds its metal cost to the new one's team
        if df.extracts > 0.0 {
            let beneath: Vec<(i32, i32, i32, [f32; 3])> = self
                .units
                .values()
                .filter(|y| y.id != f && y.built && d2(&y.pos, &xp) <= 10.0)
                .map(|y| (y.id, y.team, y.def, y.pos))
                .collect();
            for (e, et, ed, ep) in beneath {
                let (ext, cost, name) = {
                    let d = self.def(ed);
                    (d.extracts, d.cost[0], d.name.clone())
                };
                if ext <= 0.0 {
                    continue;
                }
                self.teams[xt as usize].cur[0] += cost;
                self.truth.push(format!("reclaimed {frame} {et} {e} {name} {:.0} {:.0} {xt}", ep[0], ep[2]));
                self.units.remove(&e);
                self.unplace(e);
                self.sight_changed(et, ed);
                self.ev(et, vec![10.0, e as f64, -1.0]);
                self.lost(e);
            }
        }
        self.done_building(f);
        if let Some(l) = self.units.values().find(|b| b.making == Some(f)).map(|b| b.id) {
            self.lab_out(l, f);
        }
        // the lab or a helper on it looks at its order now
        let on: Vec<i32> = self.units.values().filter(|b| b.build_on == Some(f)).map(|b| b.id).collect();
        for b in on {
            let x = self.units.get_mut(&b).expect("b");
            x.let_go(frame);
            x.due = x.due.min(frame);
        }
    }

    /// A lab's unit done goes out from its pad and the lab's build order ends, in the frame it is done (Recoil
    /// `CFactory::Update` calls `FinishBuild` every frame, paused or not; `CFactoryCAI::DecreaseQueueCount` ends the build
    /// order beneath a wait and puts the wait back). Left to the lab's next look at its build order, a lab paused at the
    /// finish kept the done unit as its `making`: v1a76's Cortex lab finished its Thug at 6230 under BARb's waits, the order
    /// was taken out at 6274, and the Grunt ordered at 6298 was counted done by that Thug, so every Grunt after came late
    /// (+257 to +1235 frames) in the world check
    fn lab_out(&mut self, u: i32, fr: i32) {
        let f = self.frame;
        let (pos, face, t, name) = {
            let x = &self.units[&u];
            (x.pos, x.facing, x.team, self.def(x.def).name.clone())
        };
        let spot = turned_by(face, piece(&name));
        let (sx, sz) = (pos[0] + spot[0], pos[2] + spot[1]);
        let pad = [sx, self.elevation(sx, sz), sz];
        // born on the pad, the engine's way out its orders (`CFactory::AssignBuildeeOrders`): an order of ours without
        // shift takes their place
        let outs = self.exits(u, fr, pad);
        let rally = self.units[&u].rally.clone();
        let nu = self.units.get_mut(&fr).expect("made");
        nu.pos = pad;
        nu.queue.extend(outs.into_iter().map(Order::Move));
        nu.queue.extend(rally);
        nu.due = nu.due.min(f);
        self.appear(fr, t, pad);
        self.units.get_mut(&u).expect("lab").making = None;
        self.ev(t, vec![7.0, fr as f64]);
        let waits = matches!(self.units[&u].queue.front(), Some(Order::Wait));
        if waits {
            self.units.get_mut(&u).expect("lab").queue.pop_front();
        }
        if matches!(self.units[&u].queue.front(), Some(Order::Build { .. })) {
            self.pop(u);
        }
        if waits {
            let x = self.units.get_mut(&u).expect("lab");
            x.queue.push_front(Order::Wait);
        }
    }

    /// `e` reclaimed whole: its metal to the reclaimer's team, gone, the reclaimers' orders done
    fn reclaimed(&mut self, e: i32) {
        let frame = self.frame;
        let Some((ep, ed, et)) = self.units.get(&e).map(|x| (x.pos, x.def, x.team)) else { return };
        let by: Vec<i32> = self.units.values().filter(|y| y.reclaim_on == Some(e)).map(|y| y.id).collect();
        let t = by.first().and_then(|b| self.units.get(b)).map_or(et, |b| b.team);
        let (cost, name) = {
            let d = self.def(ed);
            (d.cost[0], d.name.clone())
        };
        self.teams[t as usize].cur[0] += cost;
        self.truth.push(format!("reclaimed {frame} {et} {e} {name} {:.0} {:.0} {t}", ep[0], ep[2]));
        self.units.remove(&e);
        self.unplace(e);
        self.sight_changed(et, ed);
        self.ev(et, vec![10.0, e as f64, -1.0]);
        let on: Vec<i32> = self
            .units
            .values()
            .filter(|y| matches!(y.queue.front(), Some(Order::Reclaim(r)) if *r == e))
            .map(|y| y.id)
            .collect();
        for b in on {
            self.pop(b);
        }
        self.lost(e);
    }

    /// wreck `w` gone, reclaimed away or raised: a raised unit stands whole for the first of its raisers' team (Recoil
    /// `CBuilder::UpdateResurrect`: loaded whole, `beingBuilt = false`), and every order on the wreck is done
    fn wreck_done(&mut self, w: i32, raised: bool) {
        let Some(x) = self.wrecks.remove(&w) else { return };
        self.wreck_lies(x.fd, x.pos, false);
        let on: Vec<i32> = self
            .units
            .values()
            .filter(|y| y.wreck_on.is_some_and(|o| o.0 == w) || matches!(y.queue.front(), Some(Order::Wreck(f, _)) if *f == w))
            .map(|y| y.id)
            .collect();
        if raised {
            if let Some(&b) = on.iter().find(|b| self.units.get(b).is_some_and(|y| y.wreck_on == Some((w, true)))) {
                let t = self.units[&b].team;
                let nu = self.new_unit(t, x.udef, x.pos, 0, false, b);
                self.ev(t, vec![5.0, nu as f64, b as f64]);
                self.finish(nu);
                let name = self.def(x.udef).name.clone();
                self.truth.push(format!("raised {} {t} {nu} {name} {:.0} {:.0} {b}", self.frame, x.pos[0], x.pos[2]));
            }
        }
        for b in on {
            if let Some(y) = self.units.get_mut(&b) {
                y.wreck_on = None;
            }
            if self.units.get(&b).is_some_and(|y| matches!(y.queue.front(), Some(Order::Wreck(f, _)) if *f == w)) {
                self.pop(b);
            }
        }
    }

    /// `e` is gone: those working on it or ordered at it look at their orders the next frame. A builder whose own frame
    /// it was has its build order over at its next slow update (Recoil `CBuilderCAI::ExecuteBuildCmd`: `building` with no
    /// `curBuild` left is `StopMoveAndFinishCommand`); a lab begins its unit anew (`CFactory::DependentDied`, the queue
    /// kept). Kept standing before, one order began a new frame every 15 frames under the enemy's gun: one Grunt killed
    /// some 14 frames of one Advanced Solar from f=6245 to 6418 (sims tw12-tw14)
    fn lost(&mut self, e: i32) {
        let frame = self.frame;
        let on: Vec<i32> = self
            .units
            .values()
            .filter(|x| x.build_on == Some(e) && matches!(x.queue.front(), Some(Order::Build { .. })))
            .filter(|x| self.defs.get(&x.def).is_some_and(|d| d.mobile))
            .map(|x| x.id)
            .collect();
        self.ending.extend(on.into_iter().map(|u| (u, frame)));
        for x in self.units.values_mut() {
            let at = x.build_on == Some(e)
                || x.reclaim_on == Some(e)
                || x.repair_on == Some(e)
                || matches!(x.queue.front(), Some(Order::Attack(r) | Order::Dgun(r) | Order::Guard(r) | Order::Repair(r) | Order::Reclaim(r)) if *r == e);
            if at {
                x.build_on = x.build_on.filter(|b| *b != e);
                x.reclaim_on = x.reclaim_on.filter(|b| *b != e);
                x.repair_on = x.repair_on.filter(|b| *b != e);
                x.due = x.due.min(frame + 1);
            }
        }
        self.calm.remove(&e);
    }

    fn wake_by(&mut self, u: i32, at: i32) {
        if let Some(x) = self.units.get_mut(&u) {
            x.due = x.due.min(at);
        }
    }
    /// the unit's order done: next one, the engine's word, and idle when none is left
    #[track_caller]
    fn pop(&mut self, u: i32) {
        let frame = self.frame;
        if self.orders_log {
            if let Some(x) = self.units.get(&u).filter(|x| matches!(x.queue.front(), Some(Order::Build { .. }))) {
                // which rule ended a build order, and where the builder stood: read with `ANV_ORDERS=1`
                eprintln!("[POP] f={frame} u={u} build {:?} at={:?} by {}", x.queue.front().map(|o| o.id_params()), x.pos, std::panic::Location::caller());
            }
        }
        let slow = self.units.get(&u).is_some_and(|x| x.queue.len() > 1) && self.since_slow(frame, u) == 0;
        let Some(x) = self.units.get_mut(&u) else { return };
        x.let_go(frame);
        if slow {
            x.ended = frame;
        }
        // the order done, as the engine tells it: its command id and its kind
        let popped = x.queue.pop_front();
        if x.repeat {
            if let Some(o @ Order::Build { .. }) = &popped {
                x.queue.push_back(o.clone());
            }
        }
        let done = popped.map_or((-1, -1), |o| (o.id_params().0, o.topic()));
        x.stop(frame);
        x.lost = None;
        x.stance = None;
        x.reclaim_on = None;
        x.repair_on = None;
        x.wreck_on = None;
        x.due = x.due.min(self.frame + 1);
        let (t, empty) = (x.team, x.queue.is_empty());
        self.ev(t, vec![22.0, u as f64, done.0 as f64, done.1 as f64]);
        if empty {
            self.ev(t, vec![7.0, u as f64]);
        }
    }

    /// The unit's order done, and the next one looked at in the same frame at the speed it has (Recoil
    /// `CCommandAI::FinishCommand` ends in `SlowUpdate`). Looked at the frame after, a unit stood still for a frame at each
    /// hand-over from one move to the next (v1a04, BARb's commander at 106 and 136)
    fn next_now(&mut self, u: i32) {
        let f = self.frame;
        self.pop(u);
        if let Some(x) = self.units.get_mut(&u).filter(|x| !x.queue.is_empty()) {
            x.ended = f - 1;
            self.act(u);
        }
    }

    /// A finished unit's compiled script, if it is a mobile builder the game runs one for and not a commander (`Script`)
    fn script_of(&self, df: &Def, f: i32) -> Option<Box<Script>> {
        let commander = pose(&df.name).is_some_and(|p| p.hold < 0);
        (df.mobile && df.build_speed > 0.0 && !commander)
            .then(|| crate::build::offline_cob(&df.name))
            .flatten()
            .map(|file| Script::made(file, f))
    }

    /// A builder with its own script looked at for `site` in its slow update (Recoil `CBuilder::StartBuild` ->
    /// `ScriptStartBuilding`, again at each slow update until it finds the stance, each call signalling the last one's
    /// thread off): `StartBuilding(heading, pitch)` with the site's heading off its hull and its pitch from its middle, and
    /// now when the script set `INBUILDSTANCE` in the call, else never yet (looked at again at its next slow update). Its
    /// own pitch on a slope is not modelled (0)
    fn script_stance(&mut self, u: i32, site: [f32; 3]) -> i32 {
        let f = self.frame;
        let (d, pos, hull) = {
            let x = &self.units[&u];
            (x.def, x.pos, x.hull)
        };
        let name = self.rdef(d).name.clone();
        let m = self.mid_of(d, &name)[1];
        let heading = wrap((site[0] - pos[0]).atan2(site[2] - pos[2]) - hull);
        let pitch = (site[1] - pos[1] - m).atan2((site[0] - pos[0]).hypot(site[2] - pos[2]));
        let s = self.units.get_mut(&u).expect("u").script.as_mut().expect("script");
        s.upto(f);
        s.cob.start_building(f, heading, pitch);
        if s.cob.value(crate::cob::val::INBUILDSTANCE) != 0 { f } else { i32::MAX }
    }

    /// The frame a builder that begins to turn to `site` now stands ready to build, as its script says (`INBUILDSTANCE`):
    /// its doors open, then its torso turned from where its last site left it. Still in its stance from the last building,
    /// it is ready at once. `walked`: it has just stopped
    fn stand_ready(&mut self, u: i32, site: [f32; 3], walked: bool) -> i32 {
        let f = self.frame;
        let (d, pos, hull, (yaw, last)) = {
            let x = &self.units[&u];
            (x.def, x.pos, x.hull, x.torso)
        };
        let Some(p) = pose(&self.rdef(d).name) else { return f };
        let want = match p.tilt {
            None => wrap((site[0] - pos[0]).atan2(site[2] - pos[2]) - hull),
            // seen from its middle (Recoil `CBuilder::ScriptStartBuilding`)
            Some(level) => {
                let name = self.rdef(d).name.clone();
                let m = self.mid_of(d, &name)[1];
                level.to_radians() - (site[1] - pos[1] - m).atan2((site[0] - pos[0]).hypot(site[2] - pos[2]))
            }
        };
        self.units.get_mut(&u).expect("u").torso.0 = want;
        let posed = self.units[&u].posed.unwrap_or(i32::MAX).max(f);
        if posed == f {
            return f;
        }
        posed.min(p.ready(f, (yaw, last), want, walked))
    }

    /// A finished unit that walks stands on the site's squares. It stands on an odd number of them about the one it is on
    /// (`MoveDef`: `xsize` less one when even): a commander's 5, a bot's 3. In 25 real games no commander began a building
    /// nearer its edge than 16, no Construction Bot nearer than 11
    fn stood_on(&mut self, def: i32, site: [f32; 3], facing: i32) -> bool {
        let (xs, zs) = self.foot(def, facing);
        let over = |p: f32, m: f32, n: i32, size: i32| {
            let (q, a) = ((p / SQ) as i32, (m / SQ) as i32 - size / 2);
            q + n >= a && q - n < a + size
        };
        self.units.values().filter(|y| y.built).any(|y| {
            self.defs.get(&y.def).filter(|d| d.mobile && !d.flies).is_some_and(|yd| {
                over(y.pos[0], site[0], (yd.xs - 1) / 2, xs) && over(y.pos[2], site[2], (yd.zs - 1) / 2, zs)
            })
        })
    }

    /// The frame a commander's script stands in its building stance though the order it turned for is now replaced; None:
    /// it ended its stance. Its `StartBuilding` sets no signal mask (`corcom.bos`, `armcom_lus.lua`), so `StopBuilding`
    /// leaves it running and it sets `INBUILDSTANCE` after all, until the next building ends. A build order in reach starts
    /// it in the frame it lands, if no unit stands on the site. BARb's first orders are a build and, in its place in the
    /// same frame, a walk: back at that site its extractor was begun the frame it had stepped off it (v1a10: 264, 315 here
    /// before; v1a30: 270, 285)
    fn left_posed(&mut self, u: i32) -> Option<i32> {
        let f = self.frame;
        let (d, pos) = (self.units[&u].def, self.units[&u].pos);
        let holds = pose(&self.rdef(d).name).is_none_or(|p| p.hold >= 0);
        let x = &self.units[&u];
        if holds || x.build_on.is_some() {
            return None;
        }
        if let Some(at) = x.posed.filter(|at| *at > f) {
            return Some(at);
        }
        if let Some((_, ready)) = x.stance {
            return (ready > f).then_some(ready);
        }
        let landed = x.ordered == f && x.queue.len() == 1;
        let Some(&Order::Build { def, pos: site, facing }) = x.queue.front() else { return None };
        let reach = self.rdef(d).build_dist + self.def(def).radius;
        if !landed || d2(&pos, &site) > reach || !self.free(def, site, facing) || self.stood_on(def, site, facing) {
            return None;
        }
        Some(self.stand_ready(u, site, false))
    }

    /// Nothing is begun on a site a unit stands on, the builder itself included (Recoil `CBuilder::StartBuild` refuses the
    /// taken squares, `CGameHelper::BuggerOffRectangle` sends those with nothing to do out from its middle, and the builder
    /// at once, `CMobileCAI::NonMoving`). True: not clear yet. Without it a frame was laid under the commander's feet: v1a50,
    /// BARb's third Solar ordered 24 from where it stood at 1519, begun at 1650 from 125 away, in memory at 1530
    /// (`tools/world_gate.py`). Unmodelled: a move def's footprint unlike its unit's, the turned tries where the
    /// place it is sent to is taken
    fn clear_site(&mut self, u: i32, def: i32, site: [f32; 3], facing: i32) -> bool {
        if !self.stood_on(def, site, facing) {
            return false;
        }
        let (f, t) = (self.frame, self.units[&u].team);
        self.units.get_mut(&u).expect("u").waits = f;
        let (xs, zs) = self.foot(def, facing);
        let (hx, hz) = (xs as f32 * SQ / 2.0, zs as f32 * SQ / 2.0);
        let mut told: Vec<(i32, [f32; 3])> = Vec::new();
        for y in self.units.values().filter(|y| y.built) {
            let Some(yd) = self.defs.get(&y.def).filter(|d| d.mobile && !d.flies) else { continue };
            let (dx, dz) = (y.pos[0] - site[0], y.pos[2] - site[2]);
            let (nx, nz) = ((yd.xs - 1) / 2, (yd.zs - 1) / 2);
            // told when its footprint and a square more touch the site; it goes when nearer than the circle and 1.4 of its radius
            let (fx, fz) = ((nx + 1) as f32 * SQ, (nz + 1) as f32 * SQ);
            // a unit with orders steps off only while it is itself waiting at its own blocked site, at its slow update
            // (`NonMoving`): told only when idle, a Construction Vehicle waiting on the Solar site at (904,2568) for our
            // commander to leave its own held #1105's Solar there for 20 slow updates (sim stk2 f=14236-14535, u=1189)
            let waiting = y.waits >= f - UNIT_SLOW;
            // ... and a fighter guarding one that stands, at its guard spot (Recoil `CMobileCAI::ExecuteGuard`: `guardeeStopped`
            // and near its goal, `StopMove` then `NonMoving`). Told only when idle, a Janus guarding #3933 stood on the Solar
            // site at (1160,2168) for 274 frames and the Construction Vehicle #4346 was given it four times (sim hx3
            // f=29673-30497, the `unfinished` stop)
            let waiting = waiting || matches!(y.queue.front(), Some(Order::Guard(g)) if y.vel == [0.0; 3]
                && self.units.get(g).is_some_and(|gx| gx.vel == [0.0; 3]));
            if y.team != t || dx.abs() > hx + fx || dz.abs() > hz + fz || y.id != u && !y.queue.is_empty() && !waiting {
                continue;
            }
            let out = (hx * hx + hz * hz).sqrt() + SQ + (fx * fx + fz * fz).sqrt();
            let l = (dx * dx + dz * dz).sqrt();
            if l < out + yd.radius * 1.4 {
                told.push((y.id, [0.0; 3]));
            }
        }
        for i in 0..told.len() {
            let (y, _) = told[i];
            let out = {
                let yd = self.def(self.units[&y].def);
                let (fx, fz) = ((((yd.xs - 1) / 2) + 1) as f32 * SQ, (((yd.zs - 1) / 2) + 1) as f32 * SQ);
                (hx * hx + hz * hz).sqrt() + SQ + (fx * fx + fz * fz).sqrt()
            };
            told[i].1 = self.bugger_spot(y, site, out);
        }
        // under `ANV_ORDERS`: who stands on the site, and who of them was told to go
        if self.orders_log {
            let on: Vec<String> = self.units.values().filter(|y| y.built && self.defs.get(&y.def).is_some_and(|d| d.mobile && !d.flies))
                .filter(|y| (y.pos[0] - site[0]).abs() <= hx + SQ * 3.0 && (y.pos[2] - site[2]).abs() <= hz + SQ * 3.0)
                .map(|y| format!("{}:{}@{:.0},{:.0}:t{}:q{}", y.id, self.defs.get(&y.def).map_or("?", |d| d.name.as_str()), y.pos[0], y.pos[2], y.team, y.queue.len())).collect();
            eprintln!("[CLEAR] f={f} u={u} site={:.0},{:.0} on={} told={}", site[0], site[2], on.join(" "), told.len());
        }
        for (y, a) in told {
            let a = [a[0], self.elevation(a[0], a[2]), a[2]];
            // the order to step off is only put before its others: it sets out at its own next slow update. Sent off at once,
            // BARb's commander left its first site 15 frames before the real one (v1a04: stood 166-180, gone at 167 here)
            let from = f + UNIT_SLOW - self.since_slow(f, y);
            let x = self.units.get_mut(&y).expect("told");
            if x.aside.is_none() {
                x.aside_from = from;
            }
            x.aside = Some(a);
            x.stance = None;
            x.due = x.due.min(from);
        }
        self.wake_by(u, f + UNIT_SLOW);
        true
    }

    /// Where a unit told to step off a circle goes (Recoil `CMobileCAI::NonMoving`, first try): straight out from the
    /// circle's middle to its edge and its own radius more; where that place's squares hold a building or ground it can't
    /// stand on (`MoveDef::TestMoveSquare`), the direction is snapped to the nearest axis and then turned by 45 degrees,
    /// up to 10 tries, the last one taken. Sent straight out whatever stood there, the world's commander stepped off
    /// v1a76's second Extractor site (768,2448) north to (801,2342) at 0:34 where the engine's, finding the Solar at
    /// (728,2344) north and the first Extractor at (864,2384) north-east, went east to (881,2448); it stood 153 elmos from
    /// the real one for 70 s and every walk after started elsewhere (`tools/world_gate.py --units`). Unmodelled: map
    /// features in the way, the slope of each square of the footprint (the middle's only), the tries growing with failures
    fn bugger_spot(&mut self, y: i32, c: [f32; 3], radius: f32) -> [f32; 3] {
        let (pos, d) = (self.units[&y].pos, self.units[&y].def);
        let (r, nx, nz) = { let yd = self.def(d); (yd.radius, (yd.xs - 1) / 2, (yd.zs - 1) / 2) };
        let k = radius + r;
        let (vx, vz) = (c[0] - pos[0], c[2] - pos[2]);
        let l = (vx * vx + vz * vz).sqrt();
        let mut dir = if l < 1e-4 { (1.0, 0.0) } else { (-vx / l, -vz / l) };
        let h = std::f32::consts::FRAC_1_SQRT_2;
        let mut at = c;
        for i in 0..10 {
            at = [c[0] + dir.0 * k, 0.0, c[2] + dir.1 * k];
            let inside = at[0] >= 0.0 && at[2] >= 0.0 && at[0] <= self.map_w && at[2] <= self.map_h;
            if inside {
                let (sx, sz) = ((at[0] / SQ) as i32, (at[2] / SQ) as i32);
                let built = (sx - nx..=sx + nx).any(|x| (sz - nz..=sz + nz).any(|z| self.occ.contains_key(&(x, z))));
                let ahead = [at[0] + dir.0, at[1], at[2] + dir.1];
                if !built && self.ground_speed(d, at, ahead) > 0.0 {
                    break;
                }
            }
            dir = if i == 0 {
                if dir.0.abs() > dir.1.abs() { (dir.0.signum(), 0.0) } else { (0.0, dir.1.signum()) }
            } else {
                (dir.0 * h - dir.1 * h, dir.0 * h + dir.1 * h)
            };
        }
        [at[0].clamp(0.0, self.map_w), 0.0, at[2].clamp(0.0, self.map_h)]
    }

    /// The way out a plant gives its finished unit (Recoil `CFactory::AssignBuildeeOrders`). A plant that was given orders
    /// for its units to take over (`Unit.passes`): past its front by twice its radius from the pad. Else first past its
    /// front by both radii, then on to the first free place on the arc four of both out, from straight ahead round
    /// (`SendToEmptySpot`). v1a36: our Blitz to 1360, 2528 and 1319.9, 2765.5 from the plant at 1360, 2448; BARb's units to
    /// 7062.5, 816 from the pad at 7182, 816. Not modelled: the engine's dice when no place is free (straight ahead here)
    fn exits(&mut self, lab: i32, unit: i32, pad: [f32; 3]) -> Vec<[f32; 3]> {
        let (d, pos, face, passes) = { let x = &self.units[&lab]; (x.def, x.pos, x.facing, x.passes) };
        let (r, ud) = (self.def(d).radius, self.rdef(self.units[&unit].def));
        let (ahead, right) = (turned_by(face, (0.0, 1.0)), turned_by(face, (1.0, 0.0)));
        let go = |p: [f32; 3], a: f32, b: f32| [p[0] + ahead[0] * a + right[0] * b, 0.0, p[2] + ahead[1] * a + right[1] * b];
        let inside = |p: &[f32; 3], w: f32, h: f32| p[0] >= 0.0 && p[2] >= 0.0 && p[0] <= w && p[2] <= h;
        let (w, h) = (self.map_w, self.map_h);
        let mut out = Vec::new();
        if passes {
            out.push(if ud.flies { pad } else { go(pad, 2.0 * r, 0.0) });
        } else {
            let first = go(pos, r + ud.radius, 0.0);
            if !ud.flies && inside(&first, w, h) {
                out.push(first);
            }
            let far = 4.0 * (r + ud.radius);
            let solid: Vec<([f32; 3], f32)> = self
                .units
                .values()
                .filter(|y| y.id != unit)
                .filter_map(|y| self.defs.get(&y.def).map(|d| (y.pos, d.radius)))
                .filter(|(p, yr)| d2(p, &pos) < far + ud.radius * 1.5 + yr)
                .collect();
            // a hundred steps of a circle, the front half of it
            let step = std::f32::consts::PI / 50.0;
            let spot = (0..100).map(|i| (i as f32 * step).sin_cos()).filter(|a| a.1 >= 0.0).map(|(b, a)| go(pos, far * a, far * b)).find(|p| {
                inside(p, w, h)
                    && solid.iter().all(|(q, yr)| d2(p, q) >= ud.radius * 1.5 + yr)
                    && (ud.flies
                        || self.ground.as_ref().and_then(|g| g.stands_at(ud.path_type, crate::game::Vec3::new(p[0], 0.0, p[2]))).unwrap_or(true))
            });
            out.push(spot.unwrap_or_else(|| go(pos, far, 0.0)));
        }
        out.into_iter().map(|p| [p[0].clamp(0.0, w), self.elevation(p[0], p[2]), p[2].clamp(0.0, h)]).collect()
    }

    /// a lab put on repeat or taken off it (a recorded game's `CMD_REPEAT`)
    pub fn repeat_on(&mut self, u: i32, on: bool) {
        if let Some(x) = self.units.get_mut(&u) {
            x.repeat = on;
        }
    }

    /// A lab is given an order for its units to take over (Recoil `CFactoryCAI::newUnitCommands`)
    pub fn passes_on(&mut self, u: i32) {
        if let Some(x) = self.units.get_mut(&u) {
            x.passes = true;
        }
    }

    fn halt(&mut self, u: i32) {
        let frame = self.frame;
        if let Some(x) = self.units.get_mut(&u) {
            x.stop(frame);
        }
    }

    /// No way to where its order sends it: a step aside is forgotten, an order ends (Recoil `CMobileCAI::ExecuteMove`: a
    /// failed move is finished)
    fn give_up(&mut self, u: i32) {
        self.halt(u);
        if self.units.get(&u).is_some_and(|x| x.aside.is_some()) {
            self.units.get_mut(&u).expect("u").aside = None;
            self.wake_by(u, self.frame + 1);
        } else {
            self.pop(u);
        }
    }

    /// Where a ground unit of `d` with its hull at `head` stepping from `cur` toward `nxt` ends, as the engine moves it
    /// (Recoil `CGroundMoveType::UpdatePos`), in heightmap squares of 8 elmos (`Ground::open8`):
    /// - a step within its square, or onto an open one, is taken whole; corner to corner only when one of the two squares
    ///   beside it is open;
    /// - onto a closed square, the step is shifted sideways along its hull's right, 1 to 8 elmos each way in turn, to the
    ///   first open square. Corner to corner, it slides along one axis instead (its facing's, `GetFacingFromHeading`), no
    ///   further than its speed. Straight on, it is cut to its speed;
    /// - none open: it stands, unless it stands closed in already (`positionStuck`), when it moves anyway.
    /// The step is the speed it asked for. Its speed is not cut to what it moved (`UpdateOwnerPos` sets it first). Our own
    /// split into the two axes had the v1a58 commander standing at x 848.8 beside its first extractor at f=373 and braking to
    /// 0. The real one was shifted 2.1 elmos south and ran on at 1.25 (`trace_replay` v1a58 f=361-380). Every move of a
    /// unit goes through here: its turning arc (`set_off`) and its roll while braking (`integrate`). Unchecked in the roll,
    /// a Janus attacking from (2637,1631) ran 53 elmos off its way into a hollow of steep ground at (2680,1688) and stood
    /// there with every walk `there=false` for 6.5 minutes (sim sb2 u=1819 f=13635-29220)
    fn slide(&self, d: i32, cur: [f32; 3], nxt: [f32; 3], head: f32) -> [f32; 3] {
        let Some(df) = self.defs.get(&d) else { return nxt };
        let Some(g) = self.ground.as_ref().filter(|g| !df.flies && g.knows(df.path_type)) else { return nxt };
        let pt = df.path_type;
        let open = |a: [f32; 3]| g.open8(pt, crate::game::Vec3::new(a[0], 0.0, a[2]));
        let sq = |a: [f32; 3]| ((a[0] / 8.0).floor() as i32, (a[2] / 8.0).floor() as i32);
        let (ps, ns) = (sq(cur), sq(nxt));
        let stuck = !open(cur);
        if !stuck && ps == ns {
            return nxt;
        }
        if open(nxt) {
            let (dx, dz) = (ns.0 - ps.0, ns.1 - ps.1);
            if dx != 0 && dz != 0 {
                let at = |x: i32, z: i32| [x as f32 * 8.0 + 1.0, 0.0, z as f32 * 8.0 + 1.0];
                if !open(at(ns.0 - dx.signum(), ns.1)) && !open(at(ns.0, ns.1 - dz.signum())) {
                    return cur;
                }
            }
            return nxt;
        }
        let speed = d2(&cur, &nxt);
        let (rx, rz) = (-head.cos(), head.sin());
        // the shifted step, from `cur`, when the square it lands on is open and not the closed one
        let shift = |t: [f32; 3]| (sq(t) != ns && open(t)).then(|| [t[0] - cur[0], 0.0, t[2] - cur[2]]);
        let found = (1..=8).flat_map(|n| [n as f32, -(n as f32)]).find_map(|n| shift([nxt[0] + rx * n, 0.0, nxt[2] + rz * n]));
        let Some(mv) = found else { return if stuck { nxt } else { cur } };
        let to = sq([cur[0] + mv[0], 0.0, cur[2] + mv[2]]);
        if to.0 != ps.0 && to.1 != ps.1 {
            // its facing by the hull: south within 45 degrees of +z, east, north, west (`GetFacingFromHeading`); north and
            // south slide along x, east and west along z
            let h = head.to_degrees();
            let along_x = h.abs() < 45.0 || h.abs() >= 135.0;
            let disp = if along_x { mv[0] } else { mv[2] };
            let off = disp.signum() * disp.abs().min(speed);
            let t = if along_x { [cur[0] + off, 0.0, cur[2]] } else { [cur[0], 0.0, cur[2] + off] };
            return if open(t) { t } else { cur };
        }
        let l = (mv[0] * mv[0] + mv[2] * mv[2]).sqrt();
        if l > speed {
            let t = [cur[0] + mv[0] * speed / l, 0.0, cur[2] + mv[2] * speed / l];
            return if sq(t) != ns && open(t) { t } else { cur };
        }
        [cur[0] + mv[0], 0.0, cur[2] + mv[2]]
    }

    /// The start of a walk, frame by frame as the engine steps it (Recoil `CGroundMoveType::ChangeHeading`, `ChangeSpeed`):
    /// the hull turns to the next point of the way, gaining and braking its own turn, and the unit always drives where its
    /// hull points, so it leaves in a curve. It slows only for a turn wider than its own limit. A leg a frame into `legs`,
    /// until it points at its way at full speed, from where the way is straight. Returns where that is, the point it heads
    /// for (past the way's end when it steers at `to` itself), and whether it is already within a step of `reach` of `to`. Turned on the spot and then straight before,
    /// BARb's commander stopped 5 elmos off, on its first Solar's site, and began it up to 105 frames late (v1a01: real
    /// 675, 765 here; v1a35: 660, 765).
    /// It steers by the direction of the frame before (the engine picks the heading in `UpdateObstacleAvoidance`, then
    /// works out the new direction in `FollowPath`): `old` is what the last walk left. 24 recorded commanders of v1a01-54
    /// turned a step the wrong way first and were 2.4 frames later round than without this (92.1 degrees 3 frames after
    /// the order, 85.9 at 5, 42.3 at 12).
    /// Not modelled: the curve at later bends, the engine's test that a point skipped has clear ground behind it, reversing
    fn set_off(&mut self, d: i32, pos: [f32; 3], (hull, old): (f32, f32), v0: f32, pts: &[crate::game::Vec3], to: [f32; 3], reach: f32, cap: f32, legs: &mut Vec<(f32, [f32; 3], [f32; 3])>) -> ([f32; 3], usize, bool) {
        let df = self.rdef(d);
        let top = df.speed.min(cap) / FPS;
        // the engine's floor for both rates; a tape without them: full speed at once
        let (acc, dec) = if df.acc > 0.0 { (df.acc.max(0.01), df.dec.max(0.01)) } else { (top, top) };
        // a ship gains its turn a tenth as fast
        let gain = df.turn * if df.speed_class == 3 { 0.033 } else { 0.333 };
        let (mut cur, mut head, mut sp, mut spin, mut k) = (pos, hull, v0, 0.0f32, 0usize);
        let mut seen = old;
        // steering at the goal itself: the engine's `atEndOfPath`, set when the waypoint it has reached lies inside the
        // goal's radius (`to_goal`; `CanSetNextWayPoint`: `earlyCurrWayPoint` within `goalRadius` of `goalPos`, then both
        // waypoints are the goal). Steered at the raw search's square to the end instead, our commander walked 1.25 a frame straight
        // into its build range; the real one came within 7.6 of the square (6980,636) at f=414, turned to the extractor's
        // site (7104,544) at 0.41 a frame, was stopped by its slow update at f=420 2 elmos short of ours, and that 2 elmos
        // later put it on the Solar's site (v1a78 Cortex commander, `tools/trace_replay.py`)
        let mut end = false;
        // twice a whole circle and the time to its speed: one that has not found its way by then goes straight
        let most = (2.0 * std::f32::consts::TAU / df.turn + top / acc).min(1e4) as i32;
        for s in 1..=most {
            let want = std::mem::replace(&mut seen, f32::NAN);
            // how far its waypoint is as the frame begins (`currWayPointDist`, taken before the waypoint moves on)
            let mut was = f32::NAN;
            loop {
                let q = if end { to } else { [pts[k].x, 0.0, pts[k].z] };
                let n = d2(&cur, &q);
                if was.is_nan() {
                    was = n;
                }
                seen = (q[0] - cur[0]).atan2(q[2] - cur[2]);
                if end {
                    break;
                }
                // a point inside its turning circle and not ahead, or reached, is passed (`CanSetNextWayPoint`); the
                // last one is passed onto itself (`NextWayPoint` gives the last again)
                let round = (sp / df.turn).max(sp * 1.05) * 2.0;
                let near = n < SQ - 1.0 || n <= round && (n <= SQ.max(sp * 1.05) || wrap(seen - head).cos() < 0.995);
                if !near {
                    break;
                }
                let last = k + 1 == pts.len();
                if to_goal(pts, k, &to, reach) {
                    end = true;
                    continue;
                }
                if last {
                    break;
                }
                k += 1;
            }
            // the turn (`GetDeltaHeading`): it looks ahead by what it needs to stop turning
            let lead = if spin.abs() >= gain { spin * spin.abs() / (2.0 * gain) } else { 0.0 };
            let off = wrap(want - head - lead);
            spin = if spin.abs() >= gain { spin } else { 0.0 } + off.clamp(-gain, gain);
            spin = spin.clamp(-df.turn, df.turn);
            head = wrap(head + spin);
            // the speed (`ChangeSpeed`), on the ground it stands on, along its front
            let left = wrap(want - head).abs();
            let bend = top * (df.turn / left.max(f32::EPSILON)).clamp(0.1, 1.0);
            let mut aim = if left > df.wide { bend.max(df.crawl.min(top)) } else { top };
            // at its path's end and not facing its goal, no faster than turns it round within the distance left
            // (`ChangeSpeed`: `currWayPointDist * PI / (SPRING_CIRCLE_DIVS / turnRate)`). In the frame the goal became its
            // waypoint the distance is the old waypoint's: the real commander's 1.25 cut to 7.6 * 0.0543 = 0.41 (v1a78 f=415)
            if end && wrap(seen - head).abs() >= std::f32::consts::TAU / 65536.0 {
                aim = aim.min(was * df.turn / 2.0);
            }
            let (ux, uz) = (head.sin(), head.cos());
            let m = self.ground_speed(d, cur, [cur[0] + ux, 0.0, cur[2] + uz]);
            let aim = aim * m;
            sp = if aim > sp { (sp + acc).min(aim) } else { (sp - dec).max(aim) };
            let mut nxt = [(cur[0] + ux * sp).clamp(0.0, self.map_w), 0.0, (cur[2] + uz * sp).clamp(0.0, self.map_h)];
            // its turning arc does not carry it into a building or onto ground it can't stand on: the step is moved as the
            // engine moves it (`slide`). Turned through the corner unchecked, a Construction Vehicle setting out from
            // (1203,2725) to the Vehicle Plant stood inside the Solar at (1256,2728), in the pocket at (1224,2712) with no
            // way out, and three builds were dropped in 1,724 frames (sim ro2, b8c47c8+).
            // Its speed is kept: the engine sets the velocity it asked for and only holds the place back (`UpdateOwnerPos`:
            // `SetVelocityAndSpeed(newSpeedVector)`, then `UpdatePos`). Cut to what it moved, the v1a46 commander pressed
            // against the edge the Solar at (1160,2440) closes fell to 0.07 a frame and took 14 frames to regain 1.2; the
            // real one slid along z 2496 at 1.25 (`trace_replay` v1a46 f=1058-1080)
            let slid = self.slide(d, cur, nxt, head);
            nxt = slid;
            let moved = d2(&cur, &nxt);
            let (ux, uz) = if moved > 0.0 { ((nxt[0] - cur[0]) / moved, (nxt[2] - cur[2]) / moved) } else { (ux, uz) };
            cur = nxt;
            legs.push((s as f32, cur, [ux * moved, 0.0, uz * moved]));
            // there at the first frame that starts inside the goal's radius (`atGoal`, `SqDistance2D < Square(goalRadius)`)
            if (end || k + 1 == pts.len()) && d2(&cur, &to) < reach {
                return (cur, k, true);
            }
            // straight on: what is left to turn is less than the engine's own step of a heading's table
            if left < 1e-3 && wrap(seen - head).abs() < 1e-3 && sp >= aim && m > 0.0 || m <= 0.0 {
                break;
            }
        }
        // steering at the goal, the rest of the way is the straight line to it: said by a point past the way's end
        (cur, if end { pts.len() } else { k }, false)
    }

    /// Toward p at the def's speed on the ground it crosses, the engine's way round what it can't (`Ground::way`), planned
    /// whole at the order (`Trip`) and looked at again at the arrival. True when there (within `reach`). With no way there it
    /// goes as near as it can and its order is dropped (`give_up`). Straight whatever lay between, every unit crossed cliffs
    /// and deep water (owner, 2026-12-14: "crossing anywhere / are you fucking serious")
    fn walk(&mut self, u: i32, p: [f32; 3], reach: f32) -> bool {
        let f = self.frame;
        let p = [p[0].clamp(0.0, self.map_w), p[1], p[2].clamp(0.0, self.map_h)];
        let (pos, d, hull, now, rolls, same, old, cap) = {
            let x = &self.units[&u];
            // the direction it steers by in its first frame: its last walk's; with none yet the engine's empty vector,
            // which reads as west (`GetHeadingFromVectorF`)
            let old = if x.walked { x.hull } else { -std::f32::consts::FRAC_PI_2 };
            let same = x.trip.as_ref().filter(|t| t.to == p && t.reach == reach).map(|t| (t.arrive, t.short));
            (x.pos, x.def, x.hull, x.vel[0].hypot(x.vel[2]), x.rolls, same, old, x.cap)
        };
        if let Some((arrive, short)) = same {
            if f < arrive {
                self.wake_by(u, arrive);
                return false;
            }
            if short {
                self.give_up(u);
                return false;
            }
            self.halt(u);
            // on its last order it braked to stop on the point itself (`ChangeSpeed`, `startBraking`), so within `reach` of
            // it it has no more speed than it can lose in `reach`. The time that braking takes is not modelled
            let last = (2.0 * self.rdef(d).dec.max(0.01) * reach).sqrt();
            let x = self.units.get_mut(&u).expect("u");
            if x.queue.len() <= 1 && x.rolls.1 == f {
                x.rolls.0 = x.rolls.0.min(last);
            }
            return true;
        }
        let df = self.rdef(d);
        // the speed it has: its own, or what is left of its last walk's after braking since (`Unit::stop`)
        let v0 = now.max(rolls.0 - df.dec.max(0.01) * (f - rolls.1) as f32);
        let speed = df.speed.min(cap) / FPS;
        // there inside the goal's radius, as the engine's `atGoal` is (`SqDistance2D < Square(goalRadius + extraRadius)`,
        // checked at the start of each frame); outside it, one more step is taken, which always lands inside (the walk
        // below counts whole frames past the circle)
        if d2(&pos, &p) < reach {
            self.halt(u);
            return true;
        }
        let v3 = |a: [f32; 3]| crate::game::Vec3::new(a[0], a[1], a[2]);
        let way = match &self.ground {
            // the straight way first, steered at the point the engine's own search gives (`Ground::raw`), then round
            // - but a straight way that crosses a building is not walked through it: the raw search passes over the
            // blocked squares within `reach` of the goal, and the engine's unit then runs into what stands there and is
            // pushed round it (`CGroundMoveType::HandleStaticObjectCollision`) on a way searched again. Walked through, a
            // Construction Vehicle guarding the Vehicle Plant from (1161,2740) stopped inside the Solar at (1256,2728),
            // stood there from f=13800 with every way out refused, and the game stopped on `unfinished` at 10:51 (sim
            // t2e1). Round it by the search, which keeps off every building
            Some(g) if !df.flies && g.knows(df.path_type) => match g.raw(df.path_type, v3(pos), v3(p), reach) {
                Some(q) if g.line_open(df.path_type, v3(pos), q) => Some((vec![q], true)),
                _ => g.way(df.path_type, v3(pos), v3(p), reach),
            },
            _ => Some((vec![v3(p)], true)),
        };
        let (mut pts, mut there) = way.unwrap_or_default();
        // every walk planned, under `ANV_ORDERS`: where from, where to, the way's points and whether it gets there
        if self.orders_log {
            eprintln!("[WALK] f={f} u={u} from={:.0},{:.0} to={:.0},{:.0} reach={reach:.0} there={there} pts={}", pos[0], pos[2], p[0], p[2], pts.iter().map(|q| format!("{:.0},{:.0}", q.x, q.z)).collect::<Vec<_>>().join(" "));
        }
        // where it stops: within `reach` of the goal, or with no way there at the last point
        let goal = if there { p } else { pts.last().map_or(p, |q| [q.x, 0.0, q.z]) };
        let mut t = 0i32;
        let mut legs = Vec::new();
        let mut cur = pos;
        let mut k0 = 0;
        let mut done = false;
        // steering at the goal itself (`atEndOfPath`): the way is the line to it, walked straight to `reach`
        let mut ends = false;
        if !df.flies && df.turn > 0.0 && !pts.is_empty() {
            (cur, k0, done) = self.set_off(d, pos, (hull, old), v0, &pts, goal, if there { reach } else { 0.0 }, cap, &mut legs);
            t = legs.len() as i32;
            // steering at the goal already: the way left is the line to it
            if !done && k0 >= pts.len() && there {
                pts = vec![v3(p)];
                k0 = 0;
                ends = true;
            }
            // its arc ends off the way: from there to the way's next point is a straight line the search never tried. Closed
            // (ground it can't stand on, a building), the engine's unit is pushed off it at the first blocked square
            // (`slide`) and asks for a way again from where it is (`CGroundMoveType::ReRequestPath`), so the rest is the
            // search's way from the arc's end. Run straight, a Janus attacking from (2637,1631) left its way and stood in
            // a hollow at (2680,1688) for 6.5 minutes (sim sb2 u=1819 f=13635)
            let next = pts.get(k0).map(|q| [q.x, 0.0, q.z]);
            if let (false, Some(q), Some(g)) = (done, next, self.ground.as_ref().filter(|g| g.knows(df.path_type))) {
                let v = |a: [f32; 3]| crate::game::Vec3::new(a[0], 0.0, a[2]);
                if !g.line_open(df.path_type, v(cur), v(q)) {
                    (pts, there) = g.way(df.path_type, v(cur), v(p), reach).unwrap_or_default();
                    k0 = 0;
                    if self.orders_log {
                        eprintln!("[WALK] f={f} u={u} again from the arc's end {:.0},{:.0} there={there} pts={}", cur[0], cur[2], pts.iter().map(|q| format!("{:.0},{:.0}", q.x, q.z)).collect::<Vec<_>>().join(" "));
                    }
                }
            }
        }
        // the distance along the line to the next square's edge
        let edge = |x: f32, v: f32| {
            if v > 0.0 {
                ((x / 16.0).floor() * 16.0 + 16.0 - x) / v
            } else if v < 0.0 {
                (x - (x / 16.0).floor() * 16.0) / -v
            } else {
                f32::INFINITY
            }
        };
        // frame by frame as the engine steps it: each frame's step at the speed of the square it starts in, and there at
        // the first frame that starts inside `reach` (`atGoal`), so it ends up to a step inside the circle, never short of
        // it. Stopped a step outside instead, our commander stood 1.9 elmos east of the real one after its first step off
        // a site (v1a76 0:07, 769.9,2442.2 against 768,2443); its next step-off search then found the spot north free
        // where the engine's, straight north, met the Solar's last square and turned east (v1a76 0:34, 801,2342 against
        // 881,2448), and every building after was begun from the wrong place. Whole frames in each square, so a leg ends
        // where a frame starts
        let mut short = !there;
        let mut next = if done { pts.len() } else { k0 };
        'way: while next < pts.len() {
            let k = next;
            next += 1;
            let q = [pts[k].x, 0.0, pts[k].z];
            let dist = d2(&cur, &q);
            if dist <= 0.0 {
                continue;
            }
            let (ux, uz) = ((q[0] - cur[0]) / dist, (q[2] - cur[2]) / dist);
            let mut left = dist;
            let mut last = false;
            // this waypoint inside the goal's radius, or the next one the goal itself: within a square of this one the
            // engine steers at the goal (`to_goal`), slowed and turning; `set_off` walks that part frame by frame. How far
            // along this line that is
            // - a ground unit alone, as at its setting off: an aircraft has no such steering, and turned by a turn rate of 0 its
            //   place read NaN for the rest of its life (Thunder #5291 at f=30900, sim off_3; three of the four games blip_0-3).
            //   BARb's threat map was then indexed by it and faulted (`CThreatMap::GetThreatAt`)
            let fin = !df.flies && df.turn > 0.0 && there && !ends && to_goal(&pts, k, &p, reach);
            let mut swing = if fin { dist - SQ } else { f32::INFINITY };
            if there && k + 1 == pts.len() {
                // how far along this line it comes within `reach` of the goal, which may lie off the line; a line that
                // passes wide of it is walked to its end
                let (gx, gz) = (p[0] - cur[0], p[2] - cur[2]);
                let (along, off) = (gx * ux + gz * uz, gx * uz - gz * ux);
                if reach >= off.abs() {
                    let into = along - (reach * reach - off * off).sqrt();
                    last = into < left;
                    left = left.min(into);
                }
            }
            if left <= 0.0 {
                continue;
            }
            loop {
                let sp = speed * self.ground_speed(d, cur, q);
                if sp <= 0.0 {
                    short = true;
                    break 'way;
                }
                // the first frame that starts past the square's edge, and the first that starts inside reach (on the last
                // line; on another, its end)
                let past = (edge(cur[0], ux).min(edge(cur[2], uz)) / sp).floor().min(1e7) as i32 + 1;
                let stop = if last { (left / sp).floor().min(1e7) as i32 + 1 } else { ((left - sp) / sp).ceil().max(1.0).min(1e7) as i32 };
                // the first frame that starts within a square (or a step) of the waypoint: there it turns to the goal
                let turn = if swing.is_finite() { ((swing + SQ - SQ.max(sp * 1.05)).max(0.0) / sp).ceil().min(1e7) as i32 } else { i32::MAX };
                if turn > 0 && !last && left <= sp && !fin {
                    break;
                }
                let n = past.min(stop).min(turn);
                let go = n as f32 * sp;
                if n > 0 {
                    cur = [cur[0] + ux * go, 0.0, cur[2] + uz * go];
                    left -= go;
                    swing -= go;
                    t += n;
                    legs.push((t as f32, cur, [ux * sp, 0.0, uz * sp]));
                }
                // inside the goal's radius first: there (`atGoal` is looked at before the waypoint moves on)
                if n == stop && last {
                    break;
                }
                if n == turn {
                    let mut tail = Vec::new();
                    let face = ux.atan2(uz);
                    let (c, j, ok) = self.set_off(d, cur, (face, face), sp, &pts[k..], p, reach, cap, &mut tail);
                    for (s, at, v) in tail {
                        legs.push((t as f32 + s, at, v));
                    }
                    t = legs.last().map_or(t, |l| l.0 as i32);
                    cur = c;
                    short = !ok;
                    // facing the goal and short of it: the straight line to it is left
                    if !ok && j >= pts.len() - k {
                        pts = vec![v3(p)];
                        next = 0;
                        ends = true;
                        short = false;
                        continue 'way;
                    }
                    break 'way;
                }
                if n == stop {
                    break;
                }
            }
        }
        // a builder asks for a way again at its slow updates and drops the order at the sixth refusal (`ExecuteBuildCmd`'s
        // `buildRetries` over 5)
        let site = matches!(self.units[&u].queue.front(), Some(Order::Build { .. }));
        let arrive = f + t.max(1) + if short && site { 6 * UNIT_SLOW } else { 0 };
        // and how it ends: the frames walked, where, and whether short of its goal
        if self.orders_log {
            eprintln!("[WALK] f={f} u={u} planned {} legs {t} frames to {:.0},{:.0} short={short} arrive={arrive}", legs.len(), cur[0], cur[2]);
        }
        let x = self.units.get_mut(&u).expect("u");
        x.vel = legs.first().map_or([0.0; 3], |l| l.2);
        x.walked = true;
        x.trip = Some(Trip { to: p, reach, from: f, start: pos, legs, arrive, short });
        x.due = x.due.min(arrive);
        self.stir(u);
        false
    }

    /// A unit's look at its orders, at its due frame: it sets what the unit does until the next (a walk, a build, a
    /// reclaim) and when it looks again
    fn act(&mut self, u: i32) {
        let f = self.frame;
        let (t, d, built, head, pos) = {
            let x = self.units.get_mut(&u).expect("u");
            x.due = i32::MAX;
            // its own speed again unless the attack below sets a follow's
            x.cap = f32::INFINITY;
            (x.team, x.def, x.built, x.queue.front().cloned(), x.pos)
        };
        if !built {
            return;
        }
        let stun = self.units[&u].stun;
        if f < stun {
            // an order given to a stunned unit is only queued (`CCommandAI::GiveAllowedCommand`), and a unit looks at its
            // queue only in its own slow updates: the first one from the stun's end on. Our commander's is frame 91, BARb's
            // 90 (v1a50: ours first seen moving at 120, as far as a start at 92 takes it); both set off at 90 before, ours
            // a frame early
            let r = self.since_slow(stun, u);
            self.wake_by(u, stun + if r == 0 { 0 } else { UNIT_SLOW - r });
            return;
        }
        if let Some(&fin) = self.ending.get(&u) {
            // its build order ends at its own slow update, never the one in the frame after the finish (v1a42, 40 of the
            // commander's builds: the idle 2 to 16 frames after the building's finish, none at 1; the Vehicle Plant done
            // at 675 with the slow update at 676, idle at 691)
            let r = self.since_slow(f, u);
            if r == 0 && f > fin + 1 {
                self.ending.remove(&u);
                self.pop(u);
            } else {
                self.wake_by(u, f + if r == 0 { UNIT_SLOW } else { UNIT_SLOW - r });
            }
            return;
        }
        // told by a lab to stand aside: off the yard first, its orders after, as they were
        if let Some(a) = self.units[&u].aside {
            let from = self.units[&u].aside_from;
            if f < from {
                self.wake_by(u, from);
                return;
            }
            if !self.walk(u, a, SQ) {
                return;
            }
            // there: its next order is looked at in the same frame (`CGroundMoveType::Arrived` runs the command AI's
            // `SlowUpdate`)
            let x = self.units.get_mut(&u).expect("u");
            x.aside = None;
            x.ended = f - 1;
        }
        let Some(o) = head else { return };
        let df = self.rdef(d);
        match o {
            // paused: looked at again when the pause is taken off (`pause`)
            Order::Wait => {}
            Order::Remove(_) | Order::Done(_) => self.pop(u),
            Order::Area(p, r, raise) => {
                let at = self.units[&u].pos;
                let near = self
                    .wrecks
                    .iter()
                    .filter(|(_, w)| ((w.pos[0] - p[0]).powi(2) + (w.pos[2] - p[2]).powi(2)).sqrt() <= r)
                    .filter(|(_, w)| !raise || w.left >= 1.0 && w.udef > 0)
                    .min_by(|a, b| {
                        let d = |w: &Wreck| (w.pos[0] - at[0]).powi(2) + (w.pos[2] - at[2]).powi(2);
                        d(a.1).total_cmp(&d(b.1)).then(a.0.cmp(b.0))
                    })
                    .map(|(&w, _)| w);
                match near {
                    Some(w) if (raise && df.rez_speed > 0.0) || (!raise && df.reclaim_speed > 0.0) => {
                        self.units.get_mut(&u).expect("u").queue.push_front(Order::Wreck(w, raise));
                        self.wake_by(u, f + 1);
                    }
                    _ => self.pop(u),
                }
            }
            // ended by the first slow update that finds it there, or, with another order to go to after it, within its turn
            // and two squares, between 32 and 45, and it walks on without a stop (Recoil `CMobileCAI::ExecuteMove`,
            // `CalculateCancelDistance`). v1a50: BARb's commander turned back for its first site 30 short of the last of its
            // three moves; walked to the point, memory began that extractor 75 late
            Order::Move(p) => {
                let slot = self.since_slow(f, u);
                let next = f + UNIT_SLOW - slot;
                let x = &self.units[&u];
                let at = x.pos;
                let more = x.queue.iter().skip(1).any(|o| !matches!(o, Order::Wait | Order::Remove(_) | Order::Done(_)));
                let v = df.speed / FPS;
                let turn = if df.turn > 0.0 { v / df.turn } else { 0.0 };
                let near = (turn + 2.0 * SQ).powi(2).clamp(1024.0, 2048.0).sqrt();
                let far = d2(&at, &p) - near;
                if more && far < 0.0 && slot == 0 {
                    self.next_now(u);
                } else if self.walk(u, p, SQ) {
                    // at its point: ended in that frame, whatever its slot, and the next order looked at with it
                    // (`CGroundMoveType::Arrived` runs the command AI's `SlowUpdate`)
                    self.next_now(u);
                } else if more {
                    let soon = (far / v.max(f32::EPSILON)).clamp(0.0, 1e6) as i32;
                    self.wake_by(u, next + (soon - (next - f)).max(0) / UNIT_SLOW * UNIT_SLOW);
                }
            }
            // an immobile builder never arrives: it works on the nearest frame of its team in its reach, the repair put
            // before the fight order as the engine does (a turret's queue in the captures: REPAIR > FIGHT), and looks again
            // at its slow update. The mending and reclaiming it would also do are not modelled
            Order::Fight(_) | Order::Patrol(_) if self.units.get(&u).map(|x| x.def).is_some_and(|d| !self.def(d).mobile) => {
                let (team, at, def) = { let x = &self.units[&u]; (x.team, x.pos, x.def) };
                let reach = self.def(def).build_dist;
                let near = self
                    .units
                    .values()
                    .filter(|x| x.team == team && !x.built && x.id != u)
                    .filter(|x| d2(&x.pos, &at) <= reach + self.def_loaded(x.def).map_or(0.0, |d| d.radius))
                    .min_by(|a, b| d2(&a.pos, &at).total_cmp(&d2(&b.pos, &at)).then(a.id.cmp(&b.id)))
                    .map(|x| x.id);
                if let Some(e) = near {
                    if let Some(x) = self.units.get_mut(&u) {
                        x.queue.push_front(Order::Repair(e));
                    }
                    self.wake_by(u, f + 1);
                } else {
                    self.wake_by(u, f + UNIT_SLOW);
                }
            }
            Order::Fight(p) | Order::Patrol(p) => {
                if self.target_in_range(u).is_some() {
                    // it stands and fights; its command AI looks again at its slow update
                    self.halt(u);
                    self.wake_by(u, f + UNIT_SLOW);
                    return;
                }
                if self.walk(u, p, SQ) {
                    if matches!(o, Order::Fight(_)) {
                        self.pop(u);
                        return;
                    }
                    // a patrol's leg is walked: it goes to the queue's end and the next one starts (Recoil
                    // `CMobileCAI::ExecutePatrol`). Left at the front, the unit stood at the far end for good
                    if let Some(x) = self.units.get_mut(&u) {
                        x.queue.rotate_left(1);
                        x.trip = None;
                    }
                }
                // an enemy can come into reach when its calm ends
                let c = self.calm.get(&u).copied().unwrap_or(f + 1);
                self.wake_by(u, c.max(f + 1));
            }
            Order::Attack(e) | Order::Dgun(e) => {
                let manual = matches!(o, Order::Dgun(_));
                let Some((ep, ed)) = self.units.get(&e).map(|x| (x.pos, x.def)) else {
                    self.pop(u);
                    return;
                };
                // a target that moves is followed while on the team's radar, and lost at the fourth slow update without it
                // (Recoil `CCommandAI::UpdateTargetLostTimer`, `TARGET_LOST_TIMER` 4); a building is never lost. Followed
                // for ever, a chase in memory knew where a raider went that the engine would have let go
                let t = self.units[&u].team as usize;
                let seen = !self.def(ed).mobile || self.sight[t].contains_key(&e);
                let since = if seen { None } else { Some(self.units[&u].lost.unwrap_or(f)) };
                if since.is_some_and(|a| f - a >= 3 * UNIT_SLOW) {
                    self.pop(u);
                    return;
                }
                if let Some(x) = self.units.get_mut(&u) {
                    x.lost = since;
                }
                // into the reach of the weapons the order fires: the manual one alone under a D-gun order
                let r = df.weapons.iter().filter(|w| !manual || w.manual).map(|w| w.range).fold(0.0, f32::max);
                // in reach of a target that runs from it, it follows at 1.1 times the target's speed toward where the target
                // will be in 80 frames, so it keeps firing (Recoil `CMobileCAI::ExecuteObjectAttack`, `targetBehind`; BAR
                // sets no `stopToAttack` on a ground fighter). Walked to 0.9 of its reach and halted there at each slow
                // update, two Blitzes trailed a lone Incisor at 150-215 at 65 a second to its 77 and fell to its longer
                // reach one after the other (sim hm2 f=14196-14923, the hunt on #1351)
                let ev = self.units.get(&e).map_or([0.0; 3], |x| x.vel);
                let (away, apart) = ([pos[0] - ep[0], 0.0, pos[2] - ep[2]], d2(&pos, &ep));
                let flees = away[0] * ev[0] + away[2] * ev[2] < 0.0;
                if apart <= r && flees && !df.flies {
                    let v = ev[0].hypot(ev[2]);
                    self.units.get_mut(&u).expect("u").cap = v * 1.1 * FPS;
                    self.walk(u, [pos[0] + ev[0] * 80.0, ep[1], pos[2] + ev[2] * 80.0], 8.0);
                } else {
                    self.units.get_mut(&u).expect("u").cap = f32::INFINITY;
                    self.walk(u, ep, r * 0.9);
                }
                // the target moves: looked at again with the command AI's slow update
                self.wake_by(u, f + UNIT_SLOW);
            }
            Order::Build { def, pos: site, facing } => {
                if !df.mobile {
                    let face = self.units[&u].facing;
                    let spot = turned_by(face, piece(&df.name));
                    let (sx, sz) = (pos[0] + spot[0], pos[2] + spot[1]);
                    let spot = [sx, self.elevation(sx, sz), sz];
                    let fr = match self.units[&u].making {
                        Some(x) if self.units.contains_key(&x) => x,
                        _ => {
                            let open = self.units[&u].open.unwrap_or(f + opening(&df.name) - 1);
                            self.units.get_mut(&u).expect("lab").open = Some(open);
                            if f < open {
                                self.wake_by(u, open);
                                return;
                            }
                            // the engine's lab begins nothing while the one square under its build piece holds another
                            // object (Recoil `CFactory::StartBuild`: `GroundBlocked(buildPos, this)`), and looks every frame
                            // (`CFactory::Update`): looked at again the frame the unit on it has walked off. A unit blocks
                            // its footprint's squares from its own less half of them (`CSolidObject::GetMapPos`).
                            // The whole plant's footprint was tested before, and that held the hosted BARb's Bot Lab at
                            // every slow update from 5:00 to 12:00 (sim vb42e on the v1a42 tape: its army 480 metal at 12:00
                            // against the real BARb's 4,565). A builder working from the build square still holds it
                            // (v1a41, the Vehicle Plant 8:32-13:35)
                            let on = |p: [f32; 3], xs: i32, zs: i32| {
                                let at = |p: f32, b: f32, n: i32| {
                                    let a = (p / SQ) as i32 - n / 2;
                                    let s = (b / SQ) as i32;
                                    a <= s && s < a + n
                                };
                                at(p[0], spot[0], xs) && at(p[2], spot[2], zs)
                            };
                            let stood: Vec<i32> = self.units.values().filter(|y| {
                                y.id != u && y.built && self.defs.get(&y.def).is_some_and(|yd| yd.mobile && !yd.flies && on(y.pos, yd.xs, yd.zs))
                            }).map(|y| y.id).collect();
                            let (xs, zs) = self.foot(d, self.units[&u].facing);
                            let (hx, hz) = (xs as f32 * SQ / 2.0, zs as f32 * SQ / 2.0);
                            if !stood.is_empty() {
                                // the engine tells them to stand aside (`CGameHelper::BuggerOff` from `CFactory::StartBuild`)
                                // and the lab begins once the yard is open. Without it a unit standing in the yard held the
                                // lab for good: the hosted BARb's Bot Lab held at every slow update from 5:00, its army 129
                                // metal from 5:00 to 12:00 against the real BARb's 1,020 at 6:00 and 4,565 at 12:00 (sim
                                // vb42c on the v1a42 tape, `[ORD-YARD]` 631 times in 8 minutes): every game in memory was
                                // played against a lab that stopped
                                // the engine's own rule (Recoil `CFactory::Update` -> `CGameHelper::BuggerOff`,
                                // `CMobileCAI::BuggerOff`/`NonMoving`): a circle ahead of the plant by half its radius,
                                // of half its radius and two squares; a unit at rest in it (with its own radius x 1.4) walks
                                // straight away from its middle to that circle's edge plus its own radius. The old rule set it
                                // one square past the box's edge, its own body still on the pad: v1a76's 5th constructor
                                // stood there 6722-8779 and held the Vehicle Plant, its Blitzes 2,229-2,575 frames late in
                                // memory, the real one left at once (`world_gate --units`, 2026-12-21). Not modelled: the
                                // radius growing by 0.4 of its own each failed try, the 45-degree turns off a blocked square
                                let r = self.def(d).radius;
                                let ahead = turned_by(face, (0.0, 1.0));
                                let c = [pos[0] + ahead[0] * r * 0.5, pos[1], pos[2] + ahead[1] * r * 0.5];
                                let big = r * 0.5 + 2.0 * SQ;
                                let near: Vec<i32> = self.units.values().filter(|y| {
                                    y.id != u && y.team == t && y.built && y.trip.is_none()
                                        && self.defs.get(&y.def).is_some_and(|yd| yd.mobile && !yd.flies && d2(&y.pos, &c) < big + 1.4 * yd.radius)
                                }).map(|y| y.id).collect();
                                for y in stood.iter().copied().filter(|y| self.units[y].team == t).chain(near).collect::<std::collections::BTreeSet<_>>() {
                                    // out from the pad's middle, turned where a building or the ground is in the way
                                    // (`bugger_spot`); right on its middle: to the right (`RgtVector`)
                                    let a = self.bugger_spot(y, c, big);
                                    let a = [a[0], self.elevation(a[0], a[2]), a[2]];
                                    let from = f + UNIT_SLOW - self.since_slow(f, y);
                                    // one on its way out already goes on
                                    let x = self.units.get_mut(&y).expect("stood");
                                    if x.trip.is_some() {
                                        continue;
                                    }
                                    if x.aside.is_none() {
                                        x.aside_from = from;
                                    }
                                    x.aside = Some(a);
                                    x.let_go(f);
                                    x.due = x.due.min(x.aside_from.max(f + 1));
                                }
                                if self.orders_log {
                                    eprintln!("[ORD-YARD] f={f} t={t} lab={u} def={}", self.def(def).name);
                                    for y in self.units.values().filter(|y| y.id != u && y.team == t && y.built && (y.pos[0] - pos[0]).abs() <= hx && (y.pos[2] - pos[2]).abs() <= hz) {
                                        eprintln!("[ORD-YARD-UNIT] f={f} t={t} lab={u} unit={} def={} head={:?} aside={:?}", y.id, self.defs.get(&y.def).map_or("?", |d| d.name.as_str()), y.queue.front().map(|o| o.id_params()), y.aside);
                                    }
                                }
                                let left = stood.iter().map(|y| {
                                    let y = &self.units[y];
                                    let (Some(yd), Some(w)) = (self.defs.get(&y.def), &y.trip) else { return UNIT_SLOW };
                                    (f + 1..w.arrive).find(|&k| !on(w.at(k).0, yd.xs, yd.zs)).map_or((w.arrive - f).max(1), |k| k - f)
                                }).max().unwrap_or(0);
                                self.wake_by(u, f + left.max(1));
                                return;
                            }
                            let x = self.new_unit(t, def, spot, face, false, u);
                            self.units.get_mut(&u).expect("lab").making = Some(x);
                            self.ev(t, vec![5.0, x as f64, u as f64]);
                            x
                        }
                    };
                    if self.units.get(&fr).is_some_and(|x| x.built) {
                        self.lab_out(u, fr);
                    } else {
                        self.start_build(u, fr, false);
                    }
                    return;
                }
                let r = df.build_dist + self.def(def).radius;
                if self.units[&u].build_on.is_none() {
                    // its command AI looks at the order at its slow updates (Recoil `CBuilderCAI::ExecuteBuildCmd` runs in
                    // `SlowUpdate`), and at once when the order reaches it with nothing else queued
                    // (`CCommandAI::GiveAllowedCommand`). v1a42: the commander's frames were born at 106, 796, 1726, 2011,
                    // 2311, 2985 and 3705, each on its slot of 15
                    let slot = self.since_slow(f, u);
                    let x = &self.units[&u];
                    // and at once when its walk ends (`CGroundMoveType::Arrived` runs the command AI's `SlowUpdate`)
                    let there = x.trip.as_ref().is_some_and(|t| f >= t.arrive && !t.short);
                    let fresh = x.ordered == f && x.queue.len() == 1 || x.ended == f - 1 || there;
                    let next = f + UNIT_SLOW - slot;
                    let (pos, stance, moving) = (x.pos, x.stance, x.vel != [0.0; 3]);
                    let far = d2(&pos, &site) - r;
                    if far > 0.0 {
                        // it sets out for 0.9 of its reach (`MoveInBuildRange`) and is stopped by the first slow update that
                        // finds it in reach: looked at again at the slot it can first be there. v1a50: our commander
                        // stopped 160 from its first site, its reach 167; stopped at 167, memory laid that frame 15 early
                        if !self.walk(u, site, r * 0.9) {
                            let soon = (far / (df.speed / FPS).max(f32::EPSILON)).min(1e6) as i32;
                            self.wake_by(u, next + (soon - (next - f)).max(0) / UNIT_SLOW * UNIT_SLOW);
                            return;
                        }
                    }
                    if slot != 0 && !fresh {
                        self.wake_by(u, next);
                        return;
                    }
                    self.halt(u);
                    // the engine looks for a unit on the site before it calls the script (`CBuilder::StartBuild`): turned for
                    // the stance first, BARb's commander stepped off its site a slot late
                    if self.free(def, site, facing) && self.clear_site(u, def, site, facing) {
                        return;
                    }
                    // the frame is laid by the first look that finds it in its build stance (Recoil `CBuilder::StartBuild`,
                    // `inBuildStance`)
                    let ready = match stance {
                        _ if self.units[&u].script.is_some() => self.script_stance(u, site),
                        Some((at, ready)) if at == site => ready,
                        _ => {
                            let ready = self.stand_ready(u, site, moving);
                            self.units.get_mut(&u).expect("u").stance = Some((site, ready));
                            ready
                        }
                    };
                    if f < ready {
                        self.wake_by(u, next);
                        return;
                    }
                }
                // a frame of the same kind on any square of the site is helped, not refused (Recoil `CBuilder::StartBuild`
                // looks through every cell of the footprint for a buildee it `CanAssistUnit`). By the first square alone, an
                // Experimental Gantry ordered at (768,2800) beside its own frame #9764 at (768,2816) was refused four times
                // (sim rw1 f=61700-62223, the `unfinished` stop)
                let sq = self.taken(def, site, facing);
                let there = sq.iter().filter_map(|s| self.occ.get(s).copied())
                    .find(|x| self.units.get(x).is_some_and(|y| y.team == t && y.def == def && !y.built));
                let (fr, laid) = match there {
                    Some(x) => (x, false),
                    _ => {
                        if !self.free(def, site, facing) {
                            // the engine refuses a build on taken ground (`CBuilderCAI` drops the order): logged under
                            // `ANV_ORDERS`, as every refused order of a hosted AI is otherwise unseen
                            if self.orders_log {
                                let g = crate::build::Ground { c: &self.heights, w: (self.map_w / SQ) as i32, h: (self.map_h / SQ) as i32 };
                                let why = self.sites.refusal(&g, def, v3(site), facing);
                                eprintln!("[ORD-REFUSED] f={f} t={t} u={u} def={} site={site:?} facing={facing} {why}", self.def(def).name);
                            }
                            self.pop(u);
                            return;
                        }
                        if self.clear_site(u, def, site, facing) {
                            return;
                        }
                        let x = self.new_unit(t, def, site, facing, false, u);
                        self.ev(t, vec![5.0, x as f64, u as f64]);
                        (x, true)
                    }
                };
                self.start_build(u, fr, laid);
            }
            Order::Reclaim(e) => {
                let Some(ep) = self.units.get(&e).map(|x| x.pos) else {
                    self.pop(u);
                    return;
                };
                let er = self.units.get(&e).map(|x| x.def).map_or(0.0, |ed| self.def(ed).radius);
                if !self.walk(u, ep, df.build_dist + er) {
                    return;
                }
                self.units.get_mut(&u).expect("u").reclaim_on = Some(e);
            }
            Order::Wreck(w, raise) => {
                // a raise needs the corpse whole (a part-reclaimed one is repaired first in the engine: not modelled)
                let Some((wp, ud)) = self.wrecks.get(&w).filter(|x| !raise || x.left >= 1.0).map(|x| (x.pos, x.udef)) else {
                    self.pop(u);
                    return;
                };
                if raise && df.rez_speed <= 0.0 || !raise && df.reclaim_speed <= 0.0 {
                    self.pop(u);
                    return;
                }
                let r = self.def(ud).radius;
                if !self.walk(u, wp, df.build_dist + r) {
                    return;
                }
                self.units.get_mut(&u).expect("u").wreck_on = Some((w, raise));
            }
            Order::Guard(g) | Order::Repair(g) => {
                let Some(gx) = self.units.get(&g).cloned() else {
                    self.pop(u);
                    return;
                };
                let job = if !gx.built {
                    Some(g)
                } else if let Some(m) = gx.making.filter(|m| self.units.contains_key(m)) {
                    Some(m)
                } else {
                    match gx.queue.front() {
                        Some(Order::Build { pos: s, def: bd, facing: bf }) => {
                            let s = *s;
                            let (bd, bf) = (*bd, *bf);
                            self.taken(bd, s, bf).first().and_then(|q| self.occ.get(q).copied())
                                .filter(|f| self.units.get(f).is_some_and(|x| !x.built && x.team == t))
                        }
                        _ => None,
                    }
                };
                let reach = df.build_dist + self.def(gx.def).radius;
                match job.filter(|j| self.units.get(j).is_some_and(|x| !x.built)) {
                    Some(j) => {
                        let jp = self.units[&j].pos;
                        let jr = self.def(self.units[&j].def).radius;
                        if self.walk(u, jp, df.build_dist + jr) {
                            self.start_build(u, j, false);
                        }
                    }
                    None => {
                        if matches!(o, Order::Repair(_)) {
                            // a finished unit short of health: walked to, then health back each frame (`integrate`) until
                            // whole, the order done then
                            let (hp, full) = (gx.hp, self.def(gx.def).health);
                            let rate = df.build_speed / self.def(gx.def).build_time.max(f32::EPSILON) * full / FPS;
                            if hp >= full || gx.team != t || rate <= 0.0 {
                                self.pop(u);
                            } else if self.walk(u, gx.pos, reach) {
                                self.units.get_mut(&u).expect("u").repair_on = Some(g);
                                self.wake_by(u, f + ((full - hp) / rate).ceil().max(1.0) as i32);
                            } else {
                                self.units.get_mut(&u).expect("u").repair_on = None;
                            }
                        } else if let Some(a) = {
                            // a fighter guarding a unit hit by a foe in the last 40 frames attacks that foe first, the guard
                            // standing after it (Recoil `CMobileCAI::ExecuteGuard`, `pushAttackCommand`, retaliationTimeout
                            // 40; a builder's guard, `CBuilderCAI::ExecuteGuard`, has none). Unmodelled, a Blitz guarding the
                            // Solar a Grunt was due at stood by while the Grunt killed it (sim hh3, #1399 on #1189, f=6666-6992)
                            let (a, at) = gx.hit_by;
                            let armed = df.build_speed <= 0.0 && df.weapons.iter().any(|w| !w.manual && w.range > 0.0);
                            (armed && at + 40 > f && self.units.get(&a).is_some_and(|x| self.foe(x.team, t) && x.hp > 0.0)).then_some(a)
                        } {
                            self.units.get_mut(&u).expect("u").queue.push_front(Order::Attack(a));
                            self.act(u);
                        } else {
                            // a guard ends only with the one guarded gone or lost from sight (Recoil `CMobileCAI::ExecuteGuard`
                            // finishes on nothing else): a way that falls short is walked as far as it goes and planned again
                            // at the next slow update, never dropped. Dropped (`walk`'s give-up), two Stumpies guarding each
                            // other went idle 25 frames after each guard and were sent 13 guards in 1,680 frames (sim gate,
                            // #2617 beside #2379, the churn stop at f=23947)
                            let short = self.units[&u].trip.as_ref().is_some_and(|tr| tr.to == gx.pos && tr.reach == reach && tr.short && f >= tr.arrive);
                            if short {
                                self.units.get_mut(&u).expect("u").trip = None;
                                self.halt(u);
                                self.wake_by(u, f + UNIT_SLOW);
                                return;
                            }
                            // in reach, what it guards is mended while it lacks health (Recoil `CBuilderCAI::ExecuteGuard`
                            // puts a repair before the guard each time `health < maxHealth`, the guard standing after it)
                            let near = self.walk(u, gx.pos, reach);
                            let gd = self.def(gx.def);
                            let mend = near && gx.team == t && gx.hp < gd.health && gd.build_time > 0.0 && df.build_speed > 0.0;
                            self.units.get_mut(&u).expect("u").repair_on = mend.then_some(g);
                            // what it guards takes up a job, or is hit: seen at its command AI's slow update
                            self.wake_by(u, f + UNIT_SLOW);
                        }
                    }
                }
            }
        }
    }

    /// whether builder `b` still levels the ground of nanoframe `f` in the frames after this one (`start_build`): it adds
    /// no build power there and draws nothing
    fn levels(&self, f: &Unit, b: i32) -> bool {
        f.level.is_some_and(|(lb, last)| lb == b && last > self.frame)
    }
    /// a builder set on a nanoframe. One it has just laid on ground to level (`laid`) gets no power until that is done: the
    /// engine's builder spends its frames on `UpdateTerraform` from the frame it lays the building (the command AI's
    /// `StartBuild` in the slow update, then `CBuilder::Update` the same frame, terraform first and alone), until its
    /// `terraformLeft` (`build::Sites::level_cost`) is gone at its terraform speed, at least that one frame. v1a50's deep
    /// capture: the Extractor born 196 was done at 376 and the Solar born 451 at 711, 180 and 260 steps from the frame
    /// after; the Bot Lab born 1096 took 3 frames of levelling, its 0.02/0.08/0.20 at 1110/1140/1200 counting steps from
    /// 1099. Any other start (a plant's unit, a frame joined) is stepped in its own frame, whole or not at all as each step
    /// is (`CFactory::Update` builds right after `StartBuild`: the Pawn born 1646 read 0.38 at 1770); the frames after
    /// are the flow's (`integrate`)
    fn start_build(&mut self, u: i32, fr: i32, laid: bool) {
        let Some(x) = self.units.get(&u) else { return };
        if x.build_on == Some(fr) {
            return;
        }
        let (t, bp, terra) = (x.team as usize, self.defs.get(&x.def).map_or(0.0, |d| d.build_speed), self.defs.get(&x.def).map_or(0.0, |d| d.terra));
        self.units.get_mut(&u).expect("u").build_on = Some(fr);
        if laid {
            let Some((d, p, facing)) = self.units.get(&fr).map(|y| (y.def, y.pos, y.facing)) else { return };
            self.knows_site(d);
            let g = crate::build::Ground { c: &self.heights, w: (self.map_w / SQ) as i32, h: (self.map_h / SQ) as i32 };
            if let Some(cost) = self.sites.level_cost(&g, d, p[0], p[2], facing) {
                // `terraformLeft -= terraformSpeed` once a frame, the frame it reaches 0 or below the last
                let n = (cost / (terra / FPS).max(f32::EPSILON)).ceil().max(1.0) as i32;
                let f = self.frame;
                let y = self.units.get_mut(&fr).expect("frame");
                y.level = Some((u, f + n - 1));
                y.rest_from = f;
                return;
            }
        }
        // its step of this frame went in before the order that set it here (v1a50: BARb's commander repairs its own
        // Solar at 863, an order without shift; paid twice, memory's Solars came one frame early, 279 frames against 280)
        if self.units[&u].stepped >= self.frame {
            return;
        }
        let Some(fd) = self.units.get(&fr).filter(|y| !y.built).and_then(|y| self.defs.get(&y.def)).cloned() else { return };
        let share = bp / fd.build_time.max(f32::EPSILON) / FPS;
        let need = [fd.cost[0] * share, fd.cost[1] * share];
        let tm = &mut self.teams[t];
        tm.acc[2][0] += need[0];
        tm.acc[2][1] += need[1];
        if tm.cur[0] < need[0] || tm.cur[1] < need[1] {
            return;
        }
        tm.cur[0] -= need[0];
        tm.cur[1] -= need[1];
        tm.acc[1][0] += need[0];
        tm.acc[1][1] += need[1];
        self.units.get_mut(&u).expect("u").stepped = self.frame;
        let y = self.units.get_mut(&fr).expect("frame");
        y.progress = (y.progress + share).min(1.0);
        y.hp = (y.hp + fd.health * share).min(fd.health);
        y.rest_from = self.frame;
        if y.progress >= 1.0 - 1e-5 {
            self.finish(fr);
        }
    }

    fn done_building(&mut self, f: i32) {
        let (fd, fp, team) = {
            let x = &self.units[&f];
            (x.def, x.pos, x.team)
        };
        let on: Vec<i32> = self
            .units
            .values()
            .filter(|x| x.team == team)
            .filter(|x| match x.queue.front() {
                Some(Order::Build { def, pos, .. }) => *def == fd && d2(pos, &fp) < SQ * 2.0,
                Some(Order::Repair(r)) => *r == f,
                _ => false,
            })
            .map(|x| x.id)
            .collect();
        let frame = self.frame;
        self.ending.extend(on.into_iter().map(|u| (u, frame)));
    }

    /// A unit of `team` and def `def` finished or gone: what its side sees is looked at again, and with a jammer what
    /// every side sees of them
    fn sight_changed(&mut self, team: i32, def: i32) {
        let jams = self.defs.get(&def).is_some_and(|d| d.jammer > 0.0);
        for t in 0..self.teams.len() as i32 {
            if jams || !self.foe(t, team) {
                self.sight_all[t as usize] = true;
            }
        }
    }

    /// The circles that hide from team `t`'s radar: every finished jammer of a side not its own, with whose it is
    fn jams_on(&self, t: i32) -> Vec<(i32, [f32; 3], f32)> {
        self.units
            .values()
            .filter(|x| x.built && self.foe(x.team, t))
            .filter_map(|x| self.defs.get(&x.def).filter(|d| d.jammer > 0.0).map(|d| (x.team, x.pos, d.jammer)))
            .collect()
    }

    /// Whether team `t` has `e` in sight or on radar: without it no weapon of theirs may fire on it, set target or not
    /// (Recoil `CWeapon::TestTarget`: `losStatus & (LOS_INLOS | LOS_INRADAR)`). `(in sight, seen at all)`
    fn has(&self, t: i32, e: i32) -> (bool, bool) {
        self.sight[t as usize].get(&e).copied().unwrap_or((false, false))
    }

    /// BAR's personal cloak at the slow update (Recoil `CUnit::UpdateCloak`): a unit that wants it is cloaked while its
    /// team's store pays the update's cost, it has not fired within the cloak timeout (`decloakOnFire`), and no unit of a
    /// foe stands within its decloak distance. A change redraws what its foes see
    fn cloaks(&mut self) {
        // the engine's default cloak timeout, frames (Recoil `UnitDef::cloakTimeout` 128; not on the AI interface)
        const CLOAK_TIMEOUT: i32 = 128;
        let f = self.frame;
        let ids: Vec<i32> = self.units.values().filter(|x| x.want_cloak || x.cloaked).map(|x| x.id).collect();
        let mut changed: Vec<i32> = Vec::new();
        for id in ids {
            let x = &self.units[&id];
            let on = self.defs.get(&x.def).and_then(|d| d.cloak).filter(|_| x.want_cloak && x.built).is_some_and(|(c, cm, dd)| {
                let moving = x.vel[0] != 0.0 || x.vel[2] != 0.0;
                let cost = if moving { cm } else { c } * UNIT_SLOW as f32 / FPS;
                self.teams[x.team as usize].cur[1] >= cost
                    && f - x.shot >= CLOAK_TIMEOUT
                    && !self.units.values().any(|e| e.built && self.foe(e.team, x.team) && d2(&e.pos, &x.pos) <= dd)
            });
            if on != x.cloaked {
                changed.push(x.team);
                if let Some(x) = self.units.get_mut(&id) {
                    x.cloaked = on;
                }
            }
        }
        for team in changed {
            for t in 0..self.teams.len() as i32 {
                if self.foe(t, team) {
                    self.sight_all[t as usize] = true;
                }
            }
        }
    }

    fn sight_events(&mut self) {
        let f = self.frame;
        for t in 0..self.teams.len() as i32 {
            let all = std::mem::replace(&mut self.sight_all[t as usize], false);
            let viewers: Vec<([f32; 3], f32, f32)> = self
                .units
                .values()
                .filter(|x| !self.foe(x.team, t) && x.built)
                .filter_map(|x| self.defs.get(&x.def).map(|d| (x.pos, d.los, d.radar)))
                .collect();
            let jams = self.jams_on(t);
            // (with whether it is cloaked, and stealthy)
            let enemies: Vec<(i32, [f32; 3], f32, i32, bool, bool)> = self
                .units
                .values()
                .filter(|e| self.foe(e.team, t))
                .filter(|e| all || self.sight_due[t as usize].get(&e.id).is_none_or(|&d| d <= f))
                .map(|e| {
                    let d = self.defs.get(&e.def);
                    (e.id, e.pos, d.map_or(self.vmax, |d| self.step_most(d)), e.team, e.cloaked, d.is_some_and(|d| d.stealth))
                })
                .collect();
            let mut evs = Vec::new();
            for (id, p, ve, et, cloaked, stealth) in enemies {
                // in sight or on radar of the nearest viewer that has it; the margin to the nearest edge of any viewer's
                // sight or radar is how far the two must close or part before it changes
                let (mut los, mut radar, mut margin) = (false, false, f32::INFINITY);
                for &(vp, l, r) in &viewers {
                    let d = d2(&vp, &p);
                    los |= d <= l;
                    radar |= d <= r;
                    margin = margin.min((d - l).abs());
                    if r > 0.0 {
                        margin = margin.min((d - r).abs());
                    }
                }
                // out of sight cloaked, and off radar stealthy (Recoil `CLosHandler::InLos`, `InRadar`)
                los &= !cloaked;
                radar &= !stealth;
                // on no radar inside a jammer of its own side (Recoil `CLosHandler::InRadar`); in sight all the same
                for &(jt, jp, r) in &jams {
                    if !self.foe(jt, et) {
                        let d = d2(&jp, &p);
                        radar &= d > r;
                        margin = margin.min((d - r).abs());
                    }
                }
                let radar = los || radar;
                let close = ve + self.vmax;
                let k = if close > 0.0 { (margin / close).floor().min((i32::MAX / 4) as f32) as i32 } else { i32::MAX / 4 };
                self.sight_due[t as usize].insert(id, f + k.max(1));
                let (l0, r0) = self.sight[t as usize].get(&id).copied().unwrap_or((false, false));
                if los != l0 {
                    evs.push(vec![if los { 13.0 } else { 14.0 }, id as f64]);
                }
                if radar != r0 {
                    evs.push(vec![if radar { 15.0 } else { 16.0 }, id as f64]);
                }
                if los && self.units.get(&id).and_then(|x| self.defs.get(&x.def)).is_some_and(|d| !d.mobile) {
                    self.ghosts[t as usize].insert(id);
                }
                if los || radar {
                    self.sight[t as usize].insert(id, (los, radar));
                } else {
                    self.sight[t as usize].remove(&id);
                }
            }
            // the gone leave the lists (the engine tells their end as destroyed, not as leaving sight)
            let units = &self.units;
            self.sight[t as usize].retain(|id, _| units.contains_key(id));
            self.sight_due[t as usize].retain(|id, _| units.contains_key(id));
            self.ghosts[t as usize].retain(|id| units.contains_key(id));
            for e in evs {
                self.ev(t, e);
            }
        }
    }

    fn visible(&self, team: i32, e: &Unit) -> (bool, bool) {
        let mut los = false;
        let mut radar = false;
        // allies share their sight (the engine's line of sight is per allyteam)
        for x in self.units.values().filter(|x| !self.foe(x.team, team) && x.built) {
            let Some(df) = self.defs.get(&x.def) else { continue };
            let dist = d2(&x.pos, &e.pos);
            // (a cloaked one is in no sight: only radar can have it)
            if dist <= df.los && !e.cloaked {
                los = true;
                break;
            }
            if dist <= df.radar {
                radar = true;
            }
        }
        // off radar stealthy (`sight_events`)
        let radar = radar && !self.defs.get(&e.def).is_some_and(|d| d.stealth);
        // only what their radar alone has can be jammed (`sight_events`)
        let radar = radar
            && (los || !self.jams_on(team).iter().any(|&(jt, jp, r)| !self.foe(jt, e.team) && d2(&jp, &e.pos) <= r));
        (los, los || radar)
    }

    /// A mobile unit's hull turns at its own rate along its way, or, standing on an attack (or a fight that met a foe), at
    /// the target (Recoil `CMobileCAI::ExecuteAttack`, `KeepPointingTo`). One standing on no such order keeps its heading:
    /// its guns with an arc stay silent at what is behind it. A walk's first turn is `set_off`'s; not
    /// modelled: the curve at its later bends
    fn turn_hull(&mut self, u: i32, dt: i32) {
        let x = &self.units[&u];
        let Some(df) = self.defs.get(&x.def).filter(|d| d.mobile && x.built) else { return };
        let turn = df.turn;
        let to = if x.vel[0] != 0.0 || x.vel[2] != 0.0 {
            Some([x.vel[0], x.vel[2]])
        } else if let Some(l) = x.trip.as_ref().and_then(|t| t.legs.iter().find(|l| l.2 != [0.0; 3])).filter(|_| self.frame <= x.trip.as_ref().map_or(0, |t| t.arrive)) {
            // turning to set off
            Some([l.2[0], l.2[2]])
        } else if df.weapons.is_empty() {
            None
        } else {
            let e = match x.queue.front() {
                Some(Order::Attack(e) | Order::Dgun(e)) => Some(*e),
                Some(Order::Fight(_) | Order::Patrol(_)) => self.target_in_range(u),
                _ => None,
            };
            e.and_then(|e| self.units.get(&e)).map(|e| [e.pos[0] - x.pos[0], e.pos[2] - x.pos[2]])
        };
        let Some(to) = to.filter(|t| t[0] != 0.0 || t[1] != 0.0) else { return };
        let off = wrap(to[0].atan2(to[1]) - x.hull);
        let most = turn * dt as f32;
        let x = self.units.get_mut(&u).expect("u");
        x.hull = wrap(x.hull + if turn > 0.0 { off.clamp(-most, most) } else { off });
    }

    /// Whether `x`'s weapon `w` may take `e`, seen or on radar, where the engine tests it: the place it leads the target to
    /// (`CWeapon::GetLeadTargetPos`) within its range (`TestRange`) and its arc. A flier's arc is not held to: its attack
    /// runs are not modelled
    fn bears(&self, x: &Unit, w: &Wpn, e: &Unit) -> bool {
        let t = if w.path != Path::Beam && w.vel > 0.0 { d2(&e.pos, &x.pos) / w.vel } else { 0.0 };
        let v = [e.pos[0] + e.vel[0] * t - x.pos[0], e.pos[2] + e.vel[2] * t - x.pos[2]];
        let n = (v[0] * v[0] + v[1] * v[1]).sqrt();
        if n > w.range {
            return false;
        }
        let flies = self.defs.get(&x.def).is_some_and(|d| d.flies);
        w.arc <= -1.0 || flies || n <= 0.0 || (v[0].atan2(v[1]) - x.hull - w.mid).cos() >= w.arc
    }

    /// The turret of `x`'s weapon `i` turned to `e`: true when it is there and the gun may fire. Its turn since it last had
    /// a target counts (it follows its target while the gun loads); after twice the reload without one it is back at
    /// the front (the scripts' `RestoreAfterDelay`, `restore_delay = reloadMS * 2`) and starts now. Short of the target, it
    /// is looked at again when there, at most 15 frames on (`reaimTime`), the target having moved. Not modelled: the
    /// barrel's rise
    fn turned(&mut self, x: &Unit, w: &Wpn, i: usize, e: i32) -> bool {
        let f = self.frame;
        let Some(tp) = self.units.get(&e).map(|t| t.pos) else { return false };
        let want = wrap((tp[0] - x.pos[0]).atan2(tp[2] - x.pos[2]) - x.hull);
        let Some(g) = self.units.get_mut(&x.id).and_then(|x| x.guns.get_mut(i)) else { return true };
        let idle = f - g.on;
        if idle > w.reload * 2 {
            g.yaw = 0.0;
        }
        let credit = if idle > w.reload + UNIT_SLOW { 0 } else { idle };
        g.on = f;
        let off = wrap(want - g.yaw);
        let most = w.turn * credit as f32;
        if w.turn <= 0.0 || off.abs() <= most.max(w.turn) {
            g.yaw = want;
            return true;
        }
        g.yaw = wrap(g.yaw + off.clamp(-most, most));
        g.wait = f + (((off.abs() - most) / w.turn).ceil() as i32).clamp(1, UNIT_SLOW);
        false
    }

    /// The engine's value of a target for a weapon at `from`, least taken first (CGameHelper::GenerateWeaponTargets):
    /// `(dist * proximityPriority + range * 0.4 + 100) * (its damage a second + target hp) / (damage on target * power)`.
    /// Read as the nearest, two Banishers razing our base were never on the commander (gate03 f=44940). Not here: the
    /// engine keeps a target up to 65 frames between picks, a bad-target category, Lua target weights, the angle faced
    /// whether mount `w` may fire on `e` at all: its target categories share a bit with `e`'s (Recoil
    /// `CWeapon::TestTarget`, `onlyTargetCategory`), so a ground gun never shoots a flier nor an anti-air missile a Pawn
    fn can_hit(&self, w: &Wpn, e: &Unit) -> bool {
        self.defs.get(&e.def).is_some_and(|d| aims_at(w, d.category, d.flies, self.elevation(e.pos[0], e.pos[2])))
    }

    /// One its side has on radar alone is ten times as far down, its health read as 10,000 (the same function)
    fn pick_value(&self, w: &Wpn, from: &[f32; 3], e: &Unit, los: bool) -> f32 {
        // every unit's def is loaded when it is made
        let Some(ed) = self.defs.get(&e.def) else { return f32::INFINITY };
        let sec = w.dmg.first().copied().unwrap_or(0.0) as f32 * w.salvo * FPS / w.reload.max(1) as f32;
        let dmg = (w.dmg.get(ed.armor).or(w.dmg.first()).copied().unwrap_or(0.0) as f32).max(0.0001);
        (d2(&e.pos, from) * w.proximity + w.range * 0.4 + 100.0) * if los { sec + e.hp } else { 10.0 * (sec + 10000.0) } / (dmg * ed.power.max(f32::EPSILON))
    }

    fn target_in_range(&self, u: i32) -> Option<i32> {
        if self.held_fire.contains(&u) || self.calm.get(&u).is_some_and(|&c| c > self.frame) {
            return None;
        }
        let x = &self.units[&u];
        let df = self.defs.get(&x.def)?;
        let r = df.weapons.iter().map(|w| w.range).fold(0.0, f32::max);
        if r <= 0.0 {
            return None;
        }
        self.units
            .values()
            .filter(|e| {
                self.foe(e.team, x.team)
                    && self.has(x.team, e.id).1
                    && df.weapons.iter().any(|w| d2(&e.pos, &x.pos) <= w.range && self.can_hit(w, e))
            })
            .min_by(|a, b| d2(&a.pos, &x.pos).total_cmp(&d2(&b.pos, &x.pos)).then(a.id.cmp(&b.id)))
            .map(|e| e.id)
    }

    /// What the shot of `u` that lands at `e` does to the others around it, by the engine's rule
    /// (`CGameHelper::DoExplosionDamage`): every unit whose body is within the blast takes the damage to its own armour
    /// class times (R - d) / (R - d x edge), whole within 1 elmo. Own units too (`ignoreOwner` spares the shooter alone);
    /// `impactOnly` weapons hurt only what they hit. The shot's landed share counts for the neighbours as for the target.
    /// Units never overlap in the engine but do here (27-31% of v1a50's army stood within 8 elmos of another, sim can1-8;
    /// the real games' nearest tenth 24-32): two on the move are taken at least their footprints apart.
    /// Not modelled: a flier is hurt only by a shot at a flier, the blast's travel time, the blast of a shot that misses
    fn blast(&self, w: &Wpn, u: i32, e: i32, landed: f32, hits: &mut Vec<(i32, i32, f32, i32)>) {
        if w.impact_only || w.aoe <= 1.0 {
            return;
        }
        let Some(t) = self.units.get(&e) else { return };
        let Some(td) = self.defs.get(&t.def) else { return };
        for (id, x) in &self.units {
            if *id == e || (*id == u && w.spares_self) {
                continue;
            }
            let gap = d2(&x.pos, &t.pos);
            // the cheap look first: no body in the game's defs is asked for a unit far outside
            let Some(xd) = self.defs.get(&x.def) else { continue };
            if gap > w.aoe + xd.radius || xd.flies != td.flies {
                continue;
            }
            let apart = if xd.mobile && td.mobile { (xd.xs + td.xs) as f32 * SQ / 2.0 } else { 0.0 };
            let d = (gap.max(apart) - xd.radius).max(0.0);
            if d > w.aoe {
                continue;
            }
            let k = if w.edge == 1.0 || d < 1.0 { 1.0 } else { (w.aoe + 0.001 - d) / (w.aoe + 0.001 - d * w.edge) };
            let dmg = w.dmg.get(xd.armor).or(w.dmg.first()).copied().unwrap_or(0.0) as f32 * w.salvo * landed * k;
            if dmg > 0.0 {
                hits.push((*id, u, dmg, w.def));
            }
        }
    }

    /// a random vector of the unit ball (Recoil `gsRNG.NextVector`), off the world's own dice
    fn ball(&mut self) -> [f32; 3] {
        loop {
            let v = [self.rand() * 2.0 - 1.0, self.rand() * 2.0 - 1.0, self.rand() * 2.0 - 1.0];
            if v.iter().map(|a| a * a).sum::<f32>() <= 1.0 {
                return v;
            }
        }
    }

    /// `x` fires its weapon `i` at `e`: where the shot comes down and when, by the engine's rules. The target is led by
    /// its speed x the straight distance / the shot's speed (`CWeapon::GetLeadVec`, `GetPredictedImpactTime`), times
    /// anything from 0 to 2 without a predict boost (`predictSpeedMod`); one on radar alone is aimed at off its place;
    /// the launch is turned by the scatter (`SalvoErrorExperience`, `SprayAngleExperience`). A high arc is in the air
    /// far longer than the lead counts: a Wolverine's shell 4.5 s at full range, led for 1.2 s. Without it memory's
    /// Wolverines killed 45 metal a minute alive where the real ones killed 7.6 (49 real games, cbl/cwt)
    fn fire(&mut self, x: &Unit, df: &Rc<Def>, i: usize, e: i32) {
        // a shot uncloaks it for the cloak timeout (`cloaks`)
        if let Some(u) = self.units.get_mut(&x.id) {
            u.shot = self.frame;
        }
        let w = &df.weapons[i];
        let Some((tp, tv, td)) = self.units.get(&e).map(|t| (t.pos, t.vel, t.def)) else { return };
        let (flies, mobile, t_r, t_name) = { let d = self.def(td); (d.flies, d.mobile, d.radius, d.name.clone()) };
        let sure = self.has(x.team, e).0 || self.ghosts[x.team as usize].contains(&e);
        // fired from the shooter's middle at the target's (the engine's `aimFromPos` and `aimPos`, both at a body's middle
        // where a model has no piece for them): each model's middle height (`mid_of`, as `Unit_getPos` answers), else, a
        // model not read, its radius high, as `land` strikes the body. A
        // shell flies on until it meets a body or the ground: a low arc sprayed downward still crosses the target's body.
        // Fired from the ground at the ground, a Blitz's shell turned down by its spray came down 12-67 elmos out while its
        // target stood 100-160 off, and half its salvos dealt nothing (129 of 256, sim sd0 to 10:00; 0.44-0.59 of its
        // damage landed in ht0, where a Thug's landed 0.59-0.88)
        let high = |m: [f32; 3], r: f32| if m[1] > 0.0 { m[1] } else { r };
        let muzzle = x.pos[1] + high(self.mid_of(x.def, &df.name), df.radius);
        let ground = tp[1];
        let mut aim = tp;
        if !flies {
            aim[1] += high(self.mid_of(td, &t_name), t_r);
        }
        let sp = (tv[0] * tv[0] + tv[2] * tv[2]).sqrt();
        if w.path != Path::Beam && w.vel > 0.0 && sp > 0.0 {
            let t = d2(&tp, &x.pos) / w.vel;
            let k = self.rand() * 2.0;
            let k = k + (1.0 - k) * w.boost;
            let m = self.ball();
            for c in [0, 2] {
                aim[c] += tv[c] * t * k + m[c] * w.move_err * FPS * sp;
            }
        }
        if !sure {
            let a = self.rand() * std::f32::consts::TAU;
            aim[0] += a.cos() * RADAR_ERR;
            aim[2] += a.sin() * RADAR_ERR;
        }
        let dist = d2(&aim, &x.pos).max(1.0);
        let dir = [(aim[0] - x.pos[0]) / dist, (aim[2] - x.pos[2]) / dist];
        let still = x.vel[0] == 0.0 && x.vel[2] == 0.0;
        let (a, b) = (self.ball(), self.ball());
        let off: [f32; 3] = std::array::from_fn(|c| a[c] * w.scatter[if still { 0 } else { 1 }] + b[c] * w.spray);
        let (mut at, mut go, mut t) = (aim, [0.0; 2], 0.0f32);
        match w.path {
            Path::Low | Path::High if w.vel > 0.0 && w.grav > 0.0 => {
                // the arc to the aim (`CCannon::CalcWantedDir`), turned by the scatter, down to the target's height
                let (v2, g, dy) = (w.vel * w.vel, w.grav, aim[1] - muzzle);
                let root = v2 * v2 - g * (g * dist * dist + 2.0 * dy * v2);
                let (root, dy) = if root >= 0.0 { (root, dy) } else { ((v2 * v2 - g * g * dist * dist).max(0.0), 0.0) };
                let up = (v2 + if w.path == Path::High { root.sqrt() } else { -root.sqrt() }) / (g * dist);
                let c = 1.0 / (1.0 + up * up).sqrt();
                let l = [dir[0] * c + off[0], up * c + off[1], dir[1] * c + off[2]];
                let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt().max(f32::EPSILON);
                let mut l = l.map(|q| q / n * w.vel);
                // `sector_fire`: the ground speed cut and turned as the gadget does, its z from the x already turned (as
                // its Lua reads); the fall's time is the upward speed's alone and stays
                if let Some((red, ang)) = w.sector {
                    let cut = 1.0 - self.rand().powf(1.0 + red) * red;
                    let a = ang * (self.rand() - 0.5);
                    let (c, sn) = (a.cos(), a.sin());
                    l[0] = (l[0] * c - l[2] * sn) * cut;
                    l[2] = (l[0] * sn + l[2] * c) * cut;
                }
                // down to the ground at the target, or to a flier's height
                let fall = if flies { dy } else { ground - muzzle };
                t = (l[1] + (l[1] * l[1] - 2.0 * g * fall).max(0.0).sqrt()) / g;
                at = [x.pos[0] + l[0] * t, if flies { aim[1] } else { ground }, x.pos[2] + l[2] * t];
                go = [(l[0] * l[0] + l[2] * l[2]).sqrt(), l[1]];
            }
            _ => {
                if w.path != Path::Seek {
                    at[0] += off[0] * dist;
                    at[2] += off[2] * dist;
                }
                if w.path != Path::Beam && w.vel > 0.0 {
                    // straight up first (a starburst), then the way to the target, gaining speed to its most
                    let gain = |v: f32, n: f32| if w.acc > 0.0 { (v + w.acc * n).min(w.vel) } else { w.vel };
                    let mut v = if w.acc > 0.0 { w.vel0.min(w.vel) } else { w.vel };
                    let mut high = 0.0;
                    for _ in 0..w.climb {
                        v = gain(v, 1.0);
                        high += v;
                    }
                    let way = (dist * dist + high * high).sqrt();
                    let run = if w.acc > 0.0 { (w.vel - v) / w.acc } else { 0.0 };
                    let ran = (v + w.vel) / 2.0 * run;
                    t = w.climb as f32
                        + if ran >= way { ((v * v + 2.0 * w.acc * way).sqrt() - v) / w.acc } else { run + (way - ran) / w.vel };
                }
            }
        }
        let due = self.frame + t.ceil().min(1e6) as i32;
        let steers_to = if w.path == Path::Seek { self.frame + w.steers.max(1) } else { i32::MAX };
        let was = if !mobile { 'b' } else if sp > 0.0 { 'm' } else { 's' };
        self.shells.push(Shell { due, steers_to, from: [x.pos[0], muzzle, x.pos[2]], at, go, tgt: e, flies, by: x.id, team: x.team, df: df.clone(), w: i, was, shot: self.frame });
    }

    /// The shots that come down now. A flat one and a low arc strike their target's body when it stands across their way
    /// (an overshoot passes through it), a high arc only what stands where it falls; a tracking missile its target. What
    /// is hit, and all within the blast, is `burst`'s. Not modelled: other bodies and the ground in a shot's way, a
    /// missile's turn rate, a salvo's shots one by one, the scatter's fall with experience
    fn land(&mut self, hits: &mut Vec<(i32, i32, f32, i32)>) {
        let f = self.frame;
        if self.shells.iter().all(|s| s.due > f && s.steers_to > f) {
            return;
        }
        let mut air = Vec::new();
        for mut s in std::mem::take(&mut self.shells) {
            let w = &s.df.weapons[s.w];
            let tgt = self.units.get(&s.tgt).map(|t| (t.pos, self.defs.get(&t.def).map_or(0.0, |d| d.radius)));
            if let (Some((p, _)), true) = (tgt, w.path == Path::Seek && s.steers_to < i32::MAX) {
                s.at = p;
            }
            if s.steers_to <= f {
                s.steers_to = i32::MAX;
            }
            if s.due > f {
                air.push(s);
                continue;
            }
            let direct = tgt.is_some_and(|(p, r)| {
                let (dx, dz) = (s.at[0] - s.from[0], s.at[2] - s.from[2]);
                let l = (dx * dx + dz * dz).sqrt().max(f32::EPSILON);
                let (px, pz) = (p[0] - s.from[0], p[2] - s.from[2]);
                let along = (px * dx + pz * dz) / l;
                let side = (px * dz - pz * dx).abs() / l;
                match w.path {
                    Path::High | Path::Seek => d2(&p, &s.at) <= r,
                    // a low arc over the body's top misses it
                    Path::Low if s.go[0] > 0.0 => {
                        let n = along / s.go[0];
                        side <= r && along >= 0.0 && along <= l + r && s.from[1] + s.go[1] * n - w.grav * n * n / 2.0 <= p[1] + 2.0 * r
                    }
                    _ => side <= r && along >= 0.0 && along <= l.max(w.range) + r,
                }
            });
            let first = hits.len();
            self.burst(&s, direct.then_some(s.tgt), hits);
            // each shot with what it did to the other side, to be set against the real games' `d_shot` and `d_dmg`
            let (mut dealt, mut n) = (0.0, 0);
            for h in &hits[first..] {
                if self.units.get(&h.0).is_some_and(|x| self.foe(x.team, s.team)) {
                    dealt += h.2;
                    n += 1;
                }
            }
            let nominal = w.dmg.first().copied().unwrap_or(0.0) as f32 * w.salvo;
            let line = format!("shot {} {} {} {} {} {} {nominal:.0} {dealt:.0} {n} {}", s.shot, s.team, s.by, s.df.name, w.def, s.was, f - s.shot);
            self.truth.push(line);
            // its side, for the `hit` truth line written where the hit is dealt (`combat`), its shooter maybe gone by then
            self.hit_team.insert(s.by, s.team);
        }
        // only `land` empties it and nothing fires meanwhile
        self.shells = air;
    }

    /// What a shot that comes down does, by `blast`'s rule (`CGameHelper::DoExplosionDamage`) from the place it struck:
    /// the body it hit (`direct`) whole, the others by their distance to it
    fn burst(&self, s: &Shell, direct: Option<i32>, hits: &mut Vec<(i32, i32, f32, i32)>) {
        let w = &s.df.weapons[s.w];
        let at = direct.and_then(|e| self.units.get(&e)).map_or(s.at, |t| t.pos);
        let reach = if w.impact_only || w.aoe <= 1.0 { 0.0 } else { w.aoe };
        let mut near: Vec<(f32, i32, &Def)> = self
            .units
            .iter()
            .filter(|(id, _)| !(**id == s.by && w.spares_self))
            .filter_map(|(id, x)| {
                let d = self.defs.get(&x.def)?;
                let gap = if direct == Some(*id) { -1.0 } else { d2(&x.pos, &at) };
                (gap <= reach + d.radius && d.flies == s.flies).then_some((gap, *id, &**d))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // the body struck: the others stand at least their footprints from it, as in `blast`
        let struck = near.first().filter(|n| n.0 <= n.2.radius).map(|n| (n.1, n.2));
        // a beam's fade (`Wpn::fade`) over its length from the muzzle to the body it strikes; the blast is the beam's, faded
        // the same (Recoil scales the explosion's damages)
        let fade = match (w.fade, struck.and_then(|k| self.units.get(&k.0).map(|t| (t.pos, k.1.radius)))) {
            (Some((least, border)), Some((p, r))) => {
                let (dx, dy, dz) = (p[0] - s.from[0], p[1] + r - s.from[1], p[2] - s.from[2]);
                let len = ((dx * dx + dy * dy + dz * dz).sqrt() - r).max(0.0);
                least.max(1.0 - len / (2.0 * (w.range + r * border.max(0.0))))
            }
            _ => 1.0,
        };
        for (gap, id, d) in near {
            let on = struck.is_some_and(|k| k.0 == id);
            if !on && reach <= 0.0 {
                continue;
            }
            let apart = struck.filter(|k| !on && k.1.mobile && d.mobile).map_or(0.0, |k| (k.1.xs + d.xs) as f32 * SQ / 2.0);
            let r = (gap.max(apart) - d.radius).max(0.0);
            if r > reach {
                continue;
            }
            let k = if on || w.edge == 1.0 || r < 1.0 { 1.0 } else { (w.aoe + 0.001 - r) / (w.aoe + 0.001 - r * w.edge) };
            let dmg = w.dmg.get(d.armor).or(w.dmg.first()).copied().unwrap_or(0.0) as f32 * w.salvo * k * fade;
            if dmg > 0.0 {
                hits.push((id, s.by, dmg, w.def));
            }
        }
    }

    /// The share of a hit's damage the unit `e` takes now, the hit told to it: 1 for all but a finished Solar folded shut
    /// (`Def::shut`), which the hit closes, or keeps closed for its whole wait again
    fn shut_hit(&mut self, e: i32) -> f32 {
        let f = self.frame;
        let Some(x) = self.units.get_mut(&e).filter(|x| x.built) else { return 1.0 };
        let Some(s) = self.defs.get(&x.def).and_then(|d| d.shut) else { return 1.0 };
        x.shut_hit(&s, f)
    }

    fn combat(&mut self) {
        let f = self.frame;
        // only the units whose calm is over and a weapon is loaded look
        let ids: Vec<i32> = self
            .units
            .values()
            // a stunned unit fires nothing till its stun ends (Recoil `CWeapon::Update`: `owner->IsStunned()`)
            .filter(|x| {
                x.built && x.stun <= f && self.calm.get(&x.id).is_none_or(|&c| c <= f) && x.ready().is_some_and(|r| r <= f)
            })
            .map(|x| x.id)
            .collect();
        let mut hits: Vec<(i32, i32, f32, i32)> = std::mem::take(&mut self.pulse_hits);
        self.land(&mut hits);
        if ids.is_empty() && hits.is_empty() {
            return;
        }

        for u in ids {
            if self.calm.get(&u).is_some_and(|&c| c > f) {
                continue;
            }
            let (x, df) = {
                let x = &self.units[&u];
                if !x.built || self.defs.get(&x.def).is_some_and(|d| d.weapons.is_empty()) {
                    continue;
                }
                let x = x.clone();
                let df = self.rdef(x.def);
                (x, df)
            };
            if df.weapons.is_empty() {
                continue;
            }
            if x.ready().is_none_or(|r| r > f) {
                continue;
            }
            // none within reach: none can be before the gap to one closes at the speeds they move at now (a unit standing
            // stays till an order or an arrival moves it, and a trip begun cuts the calm then: `stir`)
            let maxr = df.weapons.iter().map(|w| w.range).fold(0.0, f32::max);
            let mu = self.moving(&x);
            let mut calm = i32::MAX / 4;
            let mut inside = false;
            // only the foes some mount of it may fire on: a Pawn under a Banshee would look again each frame for a shot
            // it can never take
            for e in self.units.values().filter(|e| self.foe(e.team, x.team) && df.weapons.iter().any(|w| self.can_hit(w, e))) {
                let gap = d2(&e.pos, &x.pos) - maxr;
                if gap <= 0.0 {
                    if self.has(x.team, e.id).1 {
                        inside = true;
                        break;
                    }
                    // in reach but neither seen nor on radar: sight is redrawn with the slow update, not before
                    calm = calm.min(UNIT_SLOW - f.rem_euclid(UNIT_SLOW));
                    continue;
                }
                let close = mu + self.moving(e);
                if close > 0.0 {
                    calm = calm.min((gap / close).floor().min((i32::MAX / 4) as f32) as i32);
                }
            }
            if !inside {
                self.calm.insert(u, f + calm.max(1));
                continue;
            }
            for (i, w) in df.weapons.iter().enumerate() {
                if x.reload.get(i).copied().unwrap_or(0).max(x.guns.get(i).map_or(0, |g| g.wait)) > self.frame {
                    continue;
                }
                // a manual weapon aims only under its order and only at the order's target (`Wpn::manual`): nothing to
                // look for in between, its order wakes the unit (`give`)
                let ordered = match x.queue.front() {
                    Some(Order::Dgun(t)) => Some(*t),
                    _ => None,
                };
                if w.manual && ordered.is_none() {
                    continue;
                }
                // its set target when in range (the gadget's `setTargetActive`), else the engine's own pick
                // (`pick_value`)
                let set = if w.manual { ordered } else { x.aim }
                    .and_then(|t| self.units.get(&t))
                    .filter(|e| self.foe(e.team, x.team) && self.has(x.team, e.id).1 && self.can_hit(w, e) && self.bears(&x, w, e))
                    .map(|e| (e.id, e.def));
                let tgt = set.or_else(|| {
                    if w.manual {
                        return None;
                    }
                    self.units
                        .values()
                        .filter(|e| self.foe(e.team, x.team) && self.has(x.team, e.id).1 && self.can_hit(w, e) && self.bears(&x, w, e))
                        .map(|e| (self.pick_value(w, &x.pos, e, self.has(x.team, e.id).0), e))
                        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)))
                        .map(|(_, e)| (e.id, e.def))
                });
                // none it may take: the engine searches again at the unit's next slow update (`CWeapon::SlowUpdate`)
                let Some((e, ed)) = tgt else {
                    // a manual weapon has nothing to search for: its order alone gives it its target
                    if w.manual {
                        continue;
                    }
                    let next = f + UNIT_SLOW - self.since_slow(f, u);
                    if let Some(g) = self.units.get_mut(&u).and_then(|x| x.guns.get_mut(i)) {
                        g.wait = next;
                    }
                    continue;
                };
                if !self.turned(&x, w, i, e) {
                    continue;
                }
                // a shot that costs energy waits, loaded, for a store that holds it; fired, it takes it at once
                if w.cost_e > 0.0 {
                    let tm = &mut self.teams[x.team as usize];
                    if tm.cur[1] < w.cost_e {
                        continue;
                    }
                    tm.cur[1] -= w.cost_e;
                    tm.acc[1][1] += w.cost_e;
                    tm.acc[2][1] += w.cost_e;
                    tm.shot_e += w.cost_e;
                }
                if w.dropped {
                    let armor = self.def(ed).armor;
                    // a bomb: a target on the move drifts while it falls, and it lands its share (`Wpn::flight`), as an
                    // expected hurt, no dice; one standing still (building, waiting, at a post) takes the whole
                    let landed = match self.units.get(&e) {
                        Some(t) if w.flight > 0.0 && self.moving(t) > 0.0 => {
                            let td = self.def(ed);
                            ((td.radius + w.aoe) / (td.speed * w.flight).max(f32::EPSILON)).min(1.0)
                        }
                        _ => 1.0,
                    };
                    // one on radar alone is aimed at off its place, a building once seen excepted: the shot lands the share of
                    // the error its blast and the target's size make up (an expected hurt, no dice, as above)
                    let landed = if self.has(x.team, e).0 || self.ghosts[x.team as usize].contains(&e) {
                        landed
                    } else {
                        landed * ((self.def(ed).radius + w.aoe) / RADAR_ERR).min(1.0)
                    };
                    let dmg = w.dmg.get(armor).or(w.dmg.first()).copied().unwrap_or(0.0) as f32 * w.salvo * landed;
                    hits.push((e, u, dmg, w.def));
                    self.blast(w, u, e, landed, &mut hits);
                } else {
                    self.fire(&x, &df, i, e);
                }
                if let Some(r) = self.units.get_mut(&u).and_then(|x| x.reload.get_mut(i)) {
                    *r = self.frame + w.reload;
                }
                // the engine tells a salvo only to a unit running an attack order (Recoil `CCommandAI::WeaponFired`,
                // CommandAI.cpp:1765-1808: `inCommand == CMD_ATTACK`, queue not empty), as `EVENT_WEAPON_FIRED`
                if matches!(x.queue.front(), Some(Order::Attack(_) | Order::Dgun(_))) {
                    self.ev(x.team, vec![19.0, u as f64]);
                }
            }
        }
        for (e, by, dmg, wd) in hits {
            let Some(t) = self.units.get(&e).map(|x| x.team) else { continue };
            // a shell whose shooter died carries no attacker (Recoil: the projectile's owner gone), so no kill is credited
            let bt = self.units.get(&by).map_or(-1, |x| x.team);
            // whom of the other side it hit and by how much as dealt, flanking bonus in, as the deep capture's `d_dmg` has
            // the engine's damage: who met a raider and whom it harmed first (`tools/raid_stop.py`, the `raided` and `slow`
            // stop gates; owner, 2026-12-19: "add a gate around slow reaction and lack of reaction"), and what a fight dealt
            // against its forecast (`tools/join_close.py`). Written before the bonus, a Blitz behind a Gator logged 297 of
            // the 406 it dealt (sim jx_0, 14355-14446) and fights read as dealing a third of their forecast (sim jg)
            let other = self.units.get(&by).map(|x| x.team).or_else(|| self.hit_team.get(&by).copied()).is_some_and(|b| self.foe(b, t));
            let bt_seen = self.units.get(&by).map(|x| x.team).or_else(|| self.hit_team.get(&by).copied()).unwrap_or(-1);
            let tell = |dealt: f32, truth: &mut Vec<String>, fr: i32| {
                if other {
                    truth.push(format!("hit {fr} {bt_seen} {by} {e} {dealt:.0}"));
                }
            };
            // the flanking bonus, swinging the target's side to face this shooter (`crate::flank`, `CUnit::DoDamage`)
            let from = self.units.get(&by).map(|b| b.pos);
            // a paralyzer's hit adds to the paralyze damage, not to the hurt: past the unit's health it is stunned, for as
            // long as the excess takes to fall at health / 40 a second, the pile capped at its damage time past the
            // health (Recoil `CUnit::DoDamage`, `SlowUpdate`). It fires, moves and makes nothing meanwhile; its orders
            // wait and it walks on after (`stun`, `halt`)
            let para = self
                .units
                .get(&by)
                .and_then(|b| self.defs.get(&b.def))
                .and_then(|d| d.weapons.iter().find(|w| w.def == wd))
                // a shot outlives its shooter
                .or_else(|| self.defs.values().flat_map(|d| &d.weapons).find(|w| w.def == wd))
                .map_or(0.0, |w| w.para);
            // a Solar folded shut takes its script's share of it, a paralyzer's too, and the hit closes it or starts its
            // wait again (Recoil `CUnit::DoDamage`: `curArmorMultiple`, then `HitByWeapon`, whatever the weapon)
            let dmg = dmg * self.shut_hit(e);
            if para > 0.0 {
                let h = self.def(self.units[&e].def).health.max(1.0);
                let fr = self.frame;
                let x = self.units.get_mut(&e).expect("hit");
                let fall = h / PARA_DECLINE * (fr - x.para_at).max(0) as f32 / FPS;
                x.para = ((x.para - fall).max(0.0) + dmg).min(h * (1.0 + para / PARA_DECLINE));
                x.para_at = fr;
                let stunned = x.para > h;
                if stunned {
                    x.stun = x.stun.max(fr + ((x.para - h) / (h / PARA_DECLINE) * FPS).ceil() as i32);
                    x.due = x.due.min(x.stun);
                }
                let seen = self.units.get(&by).is_some_and(|b| self.visible(t, b).1);
                tell(dmg, &mut self.truth, fr);
                self.ev(t, vec![9.0, e as f64, if seen { by as f64 } else { -1.0 }, dmg as f64, wd as f64, 0.0, 0.0, 0.0]);
                if stunned {
                    self.halt(e);
                }
                continue;
            }
            let (hp, dmg, took) = {
                let fd = self.def(self.units[&e].def).flank;
                let x = self.units.get_mut(&e).expect("hit");
                let k = from.map_or(1.0, |b| {
                    let adir = crate::flank::normalize([b[0] - x.pos[0], b[1] - x.pos[1], b[2] - x.pos[2]]);
                    // the unit's axes, for modes 2 and 3 (none in BAR): front along its motion, else its facing
                    let v = crate::flank::normalize([x.vel[0], 0.0, x.vel[2]]);
                    let front = if v == [0.0; 3] {
                        [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [-1.0, 0.0, 0.0]][x.facing.rem_euclid(4) as usize]
                    } else {
                        v
                    };
                    x.flank.hit(&fd, adir, [[-front[2], 0.0, front[0]], [0.0, 1.0, 0.0], front])
                });
                let took = (dmg * k).min(x.hp.max(0.0));
                x.hp -= dmg * k;
                x.rest_from = self.frame;
                (x.hp, dmg * k, took)
            };
            let (hp, dmg, took) = (hp, dmg, took);
            tell(dmg, &mut self.truth, self.frame);
            // a blast on one's own side is nobody's kill (the harness credits only a foe's)
            let foe = bt >= 0 && self.foe(bt, t);
            if foe && self.units.contains_key(&by) {
                let fr = self.frame;
                self.units.get_mut(&e).expect("hit").hit_by = (by, fr);
            }
            if let (true, Some(bd), Some(hd)) = (foe, self.units.get(&by).map(|b| b.def), self.units.get(&e).map(|x| x.def)) {
                let hdf = self.def(hd);
                let m = took as f64 * hdf.cost[0] as f64 / (hdf.health as f64).max(1.0);
                let v = self.dealt.entry((bt, bd)).or_default();
                v.0 += took as f64;
                v.1 += m;
            }
            // the engine names the attacker to the team hit only when it is in that team's sight or radar, and sends the
            // direction it fired from whether seen or not (`CEngineOutHandler::UnitDamaged`: `visibleAttackerUnitId`,
            // `attackeeDir = (attacker->GetErrorPos(allyteam) - damaged.pos).ANormalize()`). Named always, the brain heard
            // every shooter in the dark and the model never showed a commander shot from out of sight (owner's games,
            // 2026-12-06: three commanders stood still under `foes=0` fire until dead). The radar error of the position
            // is not modelled (docs/wiki/models.md, SCRIPT_SIGHT.md)
            let seen = self.units.get(&by).is_some_and(|b| self.visible(t, b).1);
            let dir = match (from, self.units.get(&e)) {
                (Some(b), Some(x)) => crate::flank::normalize([b[0] - x.pos[0], b[1] - x.pos[1], b[2] - x.pos[2]]),
                _ => [0.0; 3],
            };
            self.ev(
                t,
                vec![9.0, e as f64, if seen { by as f64 } else { -1.0 }, dmg as f64, wd as f64, dir[0] as f64, dir[1] as f64, dir[2] as f64],
            );
            if foe {
                self.ev(bt, vec![17.0, e as f64, by as f64, dmg as f64, wd as f64]);
            }
            if hp <= 0.0 {
                let ed = self.units[&e].def;
                self.kills.push((self.frame, e, ed, by));
                let xp = self.units[&e].pos;
                let name = self.defs.get(&ed).map_or_else(|| ed.to_string(), |d| d.name.clone());
                // and what killed it (id and kind, after the killer's team): what killed our metal is the first ranking of
                // every game (CLAUDE.md, large issues first), and without it Shadows razing four labs at 13:21-15:11 read
                // only as deaths (sim gateB, 2026-12-11)
                let by_name = self.units.get(&by).and_then(|b| self.defs.get(&b.def)).map_or("-", |d| d.name.as_str()).to_string();
                let whole = if self.units[&e].built { 1.0 } else { self.units[&e].progress };
                self.truth.push(format!("dead {} {t} {e} {name} {:.0} {:.0} {bt} {by} {by_name} {:.0}", self.frame, xp[0], xp[2], (100.0 * whole).floor()));
                // the metal built into it, as the harness counts a death (`UnitDestroyed`: the cost times the progress): a
                // frame counted whole before, and sim tw9 read 45,497 metal lost
                // every team against it that holds it in sight or radar is told it died, whoever killed it (Recoil
                // `CEngineOutHandler::UnitDestroyed`: `EnemyDestroyed` to each enemy allyteam with `LOS_INLOS | LOS_INRADAR`).
                // Told only to the killer's team, a Leveler their own Wolverine killed beside our army stood in our world
                // for 16 minutes, and the army walked corner to corner after it (sim seed_od7_2 f=25240-41977, #1743)
                let told: Vec<i32> = (0..self.teams.len() as i32)
                    .filter(|&w| self.foe(w, t) && self.units.get(&e).is_some_and(|x| self.visible(w, x).1))
                    .collect();
                let (whole, share) = self.units.get(&e).map_or((true, 1.0), |x| (x.built, if x.built { 1.0 } else { x.progress }));
                let cm = self.defs.get(&ed).map_or(0.0, |d| d.cost[0]) * share;
                self.teams[t as usize].lost_m += cm;
                if foe {
                    self.teams[bt as usize].killed_m += cm;
                }
                self.sight_changed(t, ed);
                if let Some(x) = self.units.remove(&e) {
                    self.corpses.push((x, self.frame + 1));
                }
                // its corpse where it fell (a building's too); one destroyed to a heap is not modelled. A frame leaves none
                // (Recoil `CUnit::ForcedKillUnit`: `deathScriptFinished = (reclaimed || beingBuilt)`, so no script sets
                // the wreck's level)
                if let Some((fd, res, rtime)) = self.def(ed).wreck.filter(|_| whole) {
                    let id = self.next_feat;
                    self.next_feat += 1;
                    self.wrecks.insert(id, Wreck { fd, pos: xp, left: 1.0, res, rtime, udef: ed, raised: 0.0 });
                    self.wreck_lies(fd, xp, true);
                }
                self.unplace(e);
                self.lost(e);
                // the killer is named only in its team's sight or radar, as a hit's shooter is (Recoil
                // `CEngineOutHandler::UnitDestroyed`: -1 otherwise). Named always, a frame shot from the dark never read as
                // the decayed one the real engine's -1 makes it look like (sim wf5 f=13067-13697)
                self.ev(t, vec![10.0, e as f64, if seen { by as f64 } else { -1.0 }]);
                for w in told {
                    self.ev(w, vec![18.0, e as f64]);
                }
            }
        }
        self.hit_team.clear();
    }

    /// The idle gate's question (owner, 2026-12-13): the units of team `t` that could work and have nothing to do, with
    /// the frame of their last order: finished, not stunned (the commander warps in stunned), able to build,
    /// no order in the queue and, for a lab, nothing in the making. A lab a builder of its team is reclaiming at this
    /// moment is not idle (owner, 2026-12-13: "dont count lab as idle"); one only ordered eaten, its builder still
    /// walking, is. The harness's widget asks the engine the same
    pub fn idle(&self, t: i32) -> Vec<(i32, i32)> {
        self.units
            .values()
            .filter(|u| u.team == t && u.built && u.stun <= self.frame && u.queue.is_empty() && u.making.is_none())
            // only what builds: the rule was meant for builders, not the army (owner, 2026-12-20: "the no-idle rule was
            // meant for builders not the army"). A fighter at rest in the body stands passive till the plan moves it; kept
            // busy for this gate, it took 2,837 guards beside another waiter and patrols on top (sim sn_1)
            .filter(|u| self.def_loaded(u.def).is_some_and(|d| d.build_speed > 0.0))
            .filter(|u| {
                // a lab as `defs.rs` knows one: immobile, and it builds units that leave it (a turret builds none)
                let lab = self.def_loaded(u.def).is_some_and(|d| {
                    d.builder && !d.mobile && d.options.iter().any(|&o| self.def_loaded(o).is_some_and(|o| o.mobile))
                });
                !(lab
                    && self.units.values().any(|b| b.team == t && b.reclaim_on == Some(u.id)))
            })
            .map(|u| (u.id, u.ordered))
            .collect()
    }

    /// An order to a mobile unit, in the truth log: `order f team id def cmd x z` as given, `refused ...` where the
    /// world took none. A hosted AI's orders were in no file (`orders_t1.txt` empty: `tape::take_orders` holds the core's
    /// own), and BARb's extractors stood at 12-16 from 8:00 with 47-54 spots free, where in the real game they went on to
    /// 30 by 16:00 (sims cal1, cal3, vs10 against v1a50), with nothing to say what its builders were told. Its fighters'
    /// too: they were a third as long at our extractors as the real one's (csm1-8), and no line said where they were sent
    fn asked(&mut self, u: i32, o: &Order, how: &str) {
        let Some((t, d)) = self.units.get(&u).map(|x| (x.team, x.def)) else { return };
        let (f, df) = (self.frame, self.def(d));
        if !df.mobile {
            return;
        }
        let name = df.name.clone();
        let (c, p) = o.id_params();
        let what = if c < 0 { self.defs.get(&-c).map_or_else(|| c.to_string(), |d| d.name.clone()) } else { c.to_string() };
        let at = p.iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" ");
        self.truth.push(format!("{how} {} {t} {u} {} {what} {at}", f, name));
    }

    /// The frame an order given now lands at. The server makes its frames in batches, about one a second, ahead of the
    /// client (`CGameServer::CreateNewFrame`): all given during one batch land together, at the next batch's start.
    /// Measured over 25 real games (v1a30-54, every recorded command): the first batch's orders land at frame 30 in all of
    /// them, the next seen at 74 to 90, then one every 28 or 29 frames until about 12000. Not modelled: later the batches
    /// come closer (4 to 12 frames from 20000 on), and now and then the grid shifts by about 11. Read from `[ANV-DELAY]`,
    /// which a game logs once, it was 30 for every order of every game in memory
    fn landing(&mut self) -> i32 {
        self.landing_near() + lag_at(&self.order_lag, self.frame)
    }

    /// The landing with the game copy level with the server
    fn landing_near(&mut self) -> i32 {
        // a recorded game's own landings, while they last (`--landings`)
        if let Some(&f) = self.landings.iter().find(|&&f| f >= self.frame) {
            return f;
        }
        if let Some(n) = self.order_delay {
            return self.frame + 1 + n;
        }
        while self.net.0 < self.frame {
            let mut x = self.net.1;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let die = (x >> 32) as i32 & 0x7fff_ffff;
            let step = match self.net.0 {
                n if n < FIRST_LANDING => FIRST_LANDING - n,
                FIRST_LANDING => 16 + die % 17,
                _ => 28 + die % 2,
            };
            self.net = (self.net.0 + step, x);
        }
        self.net.0
    }

    /// A recorded game's order put into the world at the frame the engine took it, no AI asked (`examples/world_check.rs`)
    pub fn order_at(&mut self, u: i32, o: Order, opt: i16, at: i32) {
        let Some(d) = self.units.get(&u).map(|x| x.def) else { return };
        if !self.def(d).mobile && !matches!(o, Order::Build { .. } | Order::Wait | Order::Remove(_)) {
            self.rally(u, o, opt);
            return;
        }
        let (o, opt) = match o {
            Order::Build { def, .. } if !self.def(d).mobile => {
                // a lab's order counts 5 with shift and 20 with control, both 100 (Recoil `CFactoryCAI::GiveCommandReal`,
                // `numItems`); with the right button it takes that many of the kind off the queue's back, now
                let c = opt as c_int;
                let n = if c & UNIT_COMMAND_OPTION_SHIFT_KEY != 0 { 5 } else { 1 }
                    * if c & UNIT_COMMAND_OPTION_CONTROL_KEY != 0 { 20 } else { 1 };
                if c & UNIT_COMMAND_OPTION_RIGHT_MOUSE_KEY != 0 {
                    if let Some(x) = self.units.get_mut(&u) {
                        for _ in 0..n {
                            // the one being built (the queue's head) is left: the engine cancels it only when none wait
                            let Some(i) = x.queue.iter().rposition(|q| matches!(q, Order::Build { def: k, .. } if *k == def))
                            else {
                                break;
                            };
                            if i == 0 && x.queue.len() > 1 {
                                break;
                            }
                            x.queue.remove(i);
                        }
                    }
                    return;
                }
                // with alt, before the rest of the queue (`CFactoryCAI`: `ALT_KEY`); liduric1's constructors at 3:17, 5:54
                // and 6:38 were begun the frame after, ahead of 400 Gators
                let q = (UNIT_COMMAND_OPTION_SHIFT_KEY | (c & UNIT_COMMAND_OPTION_ALT_KEY)) as i16;
                for _ in 1..n {
                    self.pending.push((u, Order::Build { def, pos: [0.0; 3], facing: 0 }, q, at, 0));
                }
                (Order::Build { def, pos: [0.0; 3], facing: 0 }, q)
            }
            Order::Build { def, pos, facing } => (Order::Build { def, pos: self.snap(def, pos, facing), facing }, opt),
            o => (o, opt),
        };
        self.pending.push((u, o, opt, at, 0));
    }

    /// A team's start as a recorded game had it (`examples/world_check.rs`)
    pub fn start_at(&mut self, t: usize, p: [f32; 3]) {
        self.teams[t].start = Some(p);
    }

    fn give(&mut self, u: i32, o: Order, opt: i16) {
        // asked in the update of the frame after the last sim (`step` comes after the update)
        let at = self.landing();
        self.asked(u, &o, "order");
        self.pending.push((u, o, opt, at, 0));
    }

    /// A pause put on or taken off (Recoil `CCommandAI::GiveWaitCommand`). Stock BARb pauses its builders at a site, its
    /// labs and its repairing turrets each time its energy is empty (`IBuilderTask::Update`, `CRecruitTask::Update`,
    /// `CSRepairTask::Update`): 1.7 a builder-minute from 5:00 to 10:00 over 47 real games (v1a50: 206 to its turrets, 162
    /// and 108 to its constructors, 153 to its Vehicle Plant). The world dropped the order, so BARb in memory built on
    /// through every shortage: its store stood at 84 metal at 6:00 where the real one's stood at 515
    fn pause(&mut self, u: i32, opt: i16) {
        let frame = self.frame;
        let Some(x) = self.units.get_mut(&u) else { return };
        x.ordered = frame;
        let shift = (opt as c_int) & UNIT_COMMAND_OPTION_SHIFT_KEY != 0;
        let on = if shift { x.queue.back() } else { x.queue.front() };
        if matches!(on, Some(Order::Wait)) {
            if shift {
                x.queue.pop_back();
            } else {
                x.queue.pop_front();
            }
            x.due = frame;
            if x.queue.is_empty() {
                let t = x.team;
                self.ev(t, vec![7.0, u as f64]);
            }
            return;
        }
        if shift && !x.queue.is_empty() {
            x.queue.push_back(Order::Wait);
            return;
        }
        x.queue.push_front(Order::Wait);
        x.stop(frame);
        x.let_go(frame);
        x.reclaim_on = None;
        x.repair_on = None;
        x.wreck_on = None;
    }

    /// Orders taken out of a queue by their command ids (Recoil `CCommandAI::ExecuteRemove`). A mobile unit's first one
    /// taken from the front ends as a finished order, the others go without a word. A lab's front one stops its work
    /// whatever the order is, a pause too (`CFactoryCAI::ExecuteStop`, `CFactory::StopBuild`): the unit in the yard is gone,
    /// the metal in it back, the energy not. Not modelled: the engine keeps a unit whose order was taken out behind a pause
    /// till the pause ends; here it goes at once
    fn take_out(&mut self, u: i32, ids: &[i32]) {
        let Some((d, t)) = self.units.get(&u).map(|x| (x.def, x.team)) else { return };
        let lab = !self.def(d).mobile;
        let (mut told, mut stop) = (false, false);
        for &c in ids {
            while let Some(i) = self.units[&u].queue.iter().position(|o| o.id_params().0 == c) {
                if i == 0 {
                    self.ending.remove(&u);
                    if lab {
                        stop = true;
                    } else if !told {
                        told = true;
                        self.pop(u);
                        continue;
                    }
                }
                let frame = self.frame;
                let x = self.units.get_mut(&u).expect("u");
                x.queue.remove(i);
                x.due = x.due.min(frame);
            }
        }
        let Some(m) = self.units[&u].making else { return };
        let Some((md, done, mp, built)) = self.units.get(&m).map(|y| (y.def, y.progress, y.pos, y.built)) else { return };
        let next = self.units[&u].queue.iter().find_map(|o| if let Order::Build { def, .. } = o { Some(*def) } else { None });
        if built || (!stop && next == Some(md)) {
            return;
        }
        let (back, name) = {
            let y = self.def(md);
            (y.cost[0] * done, y.name.clone())
        };
        self.teams[t as usize].cur[0] += back;
        self.truth.push(format!("cancelled {} {t} {m} {name} {:.0} {:.0} {u}", self.frame, mp[0], mp[2]));
        self.units.remove(&m);
        self.unplace(m);
        self.sight_changed(t, md);
        self.ev(t, vec![10.0, m as f64, -1.0]);
        self.lost(m);
        let x = self.units.get_mut(&u).expect("lab");
        x.making = None;
        x.build_on = None;
    }

    /// An order for the units a lab finishes, set on the lab (Recoil `CFactoryCAI::GiveCommandReal`: a move, fight or
    /// patrol given to a factory goes to `newUnitCommands`, without shift in place of those before)
    fn rally(&mut self, u: i32, o: Order, opt: i16) {
        let shift = (opt as c_int) & UNIT_COMMAND_OPTION_SHIFT_KEY != 0;
        if let Some(x) = self.units.get_mut(&u) {
            if !shift {
                x.rally.clear();
            }
            x.rally.push(o);
            x.passes = true;
        }
    }

    fn apply(&mut self, u: i32, o: Order, opt: i16) {
        // an AI's walk order to a lab is the lab's order for its units, as a recorded one is (`order_at`): put in its
        // build queue instead, the lab's next unit waited behind a walk it could never make
        // - a lab's alone: a construction turret is a builder that does not move either, and its fight order is its
        //   standing work (the immobile-builder arm of `step`). Taken as a rally, the turret's queue stayed empty, the
        //   economy read it idle and gave it the order again each look: Construction Turret #3842 13 orders in 482
        //   frames (the gate's game in memory 2026-12-21, f=36812-37172, the `churn` and `idle` stop gates)
        let lab = |w: &mut Self, d: i32| {
            let x = w.def(d);
            if x.mobile || !x.builder {
                return false;
            }
            let opts = x.options.clone();
            opts.iter().any(|&o| w.def_loaded(o).is_some_and(|o| o.mobile))
        };
        if matches!(o, Order::Move(_) | Order::Fight(_) | Order::Patrol(_))
            && self.units.get(&u).map(|x| x.def).is_some_and(|d| lab(self, d))
        {
            return self.rally(u, o, opt);
        }
        match &o {
            Order::Wait => return self.pause(u, opt),
            Order::Remove(ids) => return self.take_out(u, ids),
            _ => {}
        }
        let frame = self.frame;
        let new = (opt as c_int) & UNIT_COMMAND_OPTION_SHIFT_KEY == 0;
        let posed = if new && self.units.contains_key(&u) { self.left_posed(u) } else { None };
        // a queued build placed where one is queued already takes that one out and is not queued itself: the last build
        // in the queue whose middle lies within half the larger footprint of the new one's (Recoil
        // `CCommandAI::GetCancelQueued`, `GiveAllowedCommand`). liduric1 0:30: the Bot Lab shift-placed 8 elmos from the
        // third solar took that solar out and was never built; the second solar 72 elmos off stood. The head being built
        // stays here (the engine ends it: `FinishCommand`; not modelled, no recorded order showed it)
        if let (false, Order::Build { def, pos, facing }) = (new, &o) {
            let ud = self.units.get(&u).map(|x| x.def);
            if ud.is_some_and(|d| self.def(d).mobile) {
                let (xs, zs) = self.foot(*def, *facing);
                let queued: Vec<(usize, i32, [f32; 3], i32)> = self.units[&u]
                    .queue
                    .iter()
                    .enumerate()
                    .filter_map(|(i, q)| match q {
                        Order::Build { def: d, pos: p, facing: fa } => Some((i, *d, *p, *fa)),
                        _ => None,
                    })
                    .collect();
                let begun = self.units[&u].build_on.is_some();
                let mut hit = None;
                for (i, d, p, fa) in queued.into_iter().rev() {
                    if i == 0 && begun {
                        continue;
                    }
                    let (xs2, zs2) = self.foot(d, fa);
                    if (p[0] - pos[0]).abs() * 2.0 <= xs.max(xs2) as f32 * SQ && (p[2] - pos[2]).abs() * 2.0 <= zs.max(zs2) as f32 * SQ {
                        hit = Some(i);
                        break;
                    }
                }
                if let Some(i) = hit {
                    if let Some(x) = self.units.get_mut(&u) {
                        x.queue.remove(i);
                    }
                    return;
                }
            }
        }
        let Some(x) = self.units.get_mut(&u) else { return };
        x.ordered = frame;
        if (opt as c_int) & UNIT_COMMAND_OPTION_SHIFT_KEY == 0 {
            // a new order in place of the queue: a build order waiting to end (`ending`) goes with it
            self.ending.remove(&u);
            let same = x.queue.front().map(|f| f.id_params() == o.id_params());
            let build_cut = matches!(x.queue.front(), Some(Order::Build { .. })) && same == Some(false);
            if let Some(t) = self.teams.get_mut(x.team as usize) {
                t.orders[0] += 1;
                match same {
                    Some(true) => t.orders[1] += 1,
                    Some(false) => t.orders[2] += 1,
                    None => {}
                }
                t.orders[3] += u32::from(build_cut);
                if same.is_some() && self.orders_log {
                    eprintln!("[ORD] f={frame} t={} u={u} same={same:?} from={:?} to={:?} at={:?}", x.team, x.queue.front().map(|f| f.id_params()), o.id_params(), x.pos);
                }
            }
            x.queue.clear();
            x.stop(frame);
            x.let_go(frame);
            x.stance = None;
            x.posed = posed;
            x.reclaim_on = None;
            x.wreck_on = None;
            x.due = frame;
        }
        if x.queue.is_empty() {
            x.due = frame;
        }
        // a patrol walks back to where it was ordered from, and out again (Recoil `CCommandAI::GiveAllowedCommand`: a
        // patrol given to a unit with none gets one back to the unit's place)
        if matches!(o, Order::Patrol(_)) && !x.queue.iter().any(|q| matches!(q, Order::Patrol(_))) {
            let back = x.pos;
            x.queue.push_back(o);
            x.queue.push_back(Order::Patrol(back));
            return;
        }
        if opt & FIRST != 0 {
            // before everything queued: what the unit worked on is let go till this one is done
            x.let_go(frame);
            x.reclaim_on = None;
            x.wreck_on = None;
            x.due = frame;
            x.queue.push_front(o);
            return;
        }
        if (opt as c_int) & UNIT_COMMAND_OPTION_ALT_KEY != 0 && matches!(o, Order::Build { .. }) && x.making.is_some() {
            // a lab's unit put first: after the one it is making, which the engine sets aside and memory finishes first
            // (not modelled: one unit's time late)
            let i = x.queue.len().min(1);
            x.queue.insert(i, o);
            return;
        }
        if (opt as c_int) & UNIT_COMMAND_OPTION_ALT_KEY != 0 && matches!(o, Order::Build { .. }) && x.making.is_none() {
            x.queue.push_front(o);
            return;
        }
        x.queue.push_back(o);
    }

    /// A recorded game's order put into the unit's queue at `place` at the frame the engine took it (`CMD_INSERT`,
    /// Recoil `CCommandAI::ExecuteInsert`: before the queue's `place`-th order, or at its end when the queue is shorter).
    /// At 0 it comes before what the unit works on; further in, the unit's work is kept. vritra1's constructors had 338
    /// extractors filed this way at places 0-13, a widget ordering each by its own walk; dropped, his 74 extractors
    /// were left unbuilt in memory
    pub fn insert_at(&mut self, u: i32, o: Order, at: i32, place: usize) {
        self.pending.push((u, o, FIRST, at, place));
    }

    // ---- the questions --------------------------------------------------------------------------------------------

    fn unit_answer(&mut self, team: i32, name: &str, args: &[f64]) -> Option<String> {
        let u = *args.first()? as i32;
        // a killed unit is the engine's until its death script ends (`corpses`): asked in the AI's update before its
        // destroyed event, it answers where it stood. Answered as gone, our Flea #1238 killed by their Guard at their base
        // read at (0,0), and the Guard's reach from that hit (`hit_reach`, 7428) covered the whole map: every frame of
        // ours read under a tower (`tw=1`), none was worth building, and metal overflowed from 8:00 to the end (sim
        // cvseq20 f=10125)
        let x = self.units.get(&u).or_else(|| self.corpses.iter().map(|c| &c.0).find(|c| c.id == u)).cloned();
        let Some(x) = x else {
            // gone: what the engine gives for a dead id
            return Some(match name {
                "Unit_getDef" | "Unit_getTeam" => n(-1.0),
                "Unit_getPos" | "Unit_getVel" => a(&[0.0, 0.0, 0.0]),
                "Unit_CurrentCommand_getParams" => format!("a\t{}", n(0.0)),
                _ => n(0.0),
            });
        };
        let own = !self.foe(x.team, team);
        let (los, seen) = if own { (true, true) } else { self.visible(team, &x) };
        if !seen {
            return Some(match name {
                "Unit_getDef" => n(-1.0),
                "Unit_getTeam" => n(x.team as f64),
                "Unit_getPos" | "Unit_getVel" => a(&[0.0, 0.0, 0.0]),
                _ => n(0.0),
            });
        }
        let df = self.def(x.def).clone();
        Some(match name {
            "Unit_getPos" => {
                let m = self.mid_of(x.def, &df.name);
                // a mover's middle turns with it (`learn_mids`); a building's was read as it stands
                let m = if df.mobile { turned(m, x.hull) } else { m };
                let at = [x.pos[0] + m[0], x.pos[1] + m[1], x.pos[2] + m[2]];
                // a place off the map is one the engine never answers (Recoil keeps every unit in bounds), and BARb indexes
                // its threat map by it unchecked: `CThreatMap::GetThreatAt` from `CScoutTask::FallbackScout` faulted at
                // +0x1b770 (memory ov_0 22:00, ov_3 26:00, base_0 27:00, the same minute again when replayed). Each such
                // unit is named once, so the move that put it there can be found
                if !(at[0].is_finite() && at[2].is_finite() && (0.0..=self.map_w).contains(&at[0]) && (0.0..=self.map_h).contains(&at[2])) {
                    thread_local!(static OFF: std::cell::RefCell<std::collections::HashSet<i32>> = Default::default());
                    if OFF.with(|o| o.borrow_mut().insert(u)) {
                        eprintln!("OFFMAP f={} #{u} {} team {} at ({:.1},{:.1},{:.1}) pos ({:.1},{:.1}) vel {:?} built {}", self.frame, df.name, x.team, at[0], at[1], at[2], x.pos[0], x.pos[2], x.vel, x.built);
                    }
                }
                a(&[at[0] as f64, at[1] as f64, at[2] as f64])
            }
            "Unit_getVel" => a(&x.vel.map(|v| v as f64)),
            "Unit_getDef" => n(if los { x.def as f64 } else { -1.0 }),
            "Unit_getTeam" => n(x.team as f64),
            "Unit_getAllyTeam" => n(self.ally.get(x.team as usize).copied().unwrap_or(x.team) as f64),
            "Unit_getHealth" => n(x.hp as f64),
            "Unit_getMaxHealth" => n(df.health as f64),
            "Unit_getBuildProgress" => n(x.progress as f64),
            "Unit_isBeingBuilt" => n(if x.built { 0.0 } else { 1.0 }),
            "Unit_getCurrentCommands" => n(x.queue.len() as f64),
            "Unit_CurrentCommand_getId" => {
                let i = *args.get(1)? as usize;
                n(x.queue.get(i).map_or(0, |o| o.id_params().0) as f64)
            }
            "Unit_CurrentCommand_getParams" => {
                let i = *args.get(1)? as usize;
                let p = x.queue.get(i).map(|o| o.id_params().1).unwrap_or_default();
                format!("{}\t{}", a(&p), n(p.len() as f64))
            }
            "Unit_getWeapons" => n(df.weapons.len() as f64),
            // experience is not played here (its rate, modrules' experienceMult, is no callback): a weapon keeps its def's
            // range, as an unblooded unit's
            "Unit_Weapon_getRange" => n(df.weapons.get(*args.get(1)? as usize).map_or(0.0, |w| w.range) as f64),
            "Unit_Weapon_getReloadTime" => n(df.weapons.get(*args.get(1)? as usize).map_or(0, |w| w.reload) as f64),
            "Unit_Weapon_getReloadFrame" => n(x.reload.get(*args.get(1)? as usize).copied().unwrap_or(0) as f64),
            "Unit_getResourceMake" => n(x.made.get(*args.get(1)? as usize).copied().unwrap_or(0.0) as f64),
            // what it draws a second for the frame it builds (Recoil `CUnit::resourcesUse`), unpaid steps in a shortage not
            // left out; a hosted BARb takes a still builder that draws nothing away from its site as one that lost its order
            "Unit_getResourceUse" => {
                let on = x.build_on.and_then(|b| self.units.get(&b)).and_then(|b| self.defs.get(&b.def));
                let r = (*args.get(1)? as usize).min(1);
                n(on.map_or(0.0, |b| b.cost[r] * df.build_speed / b.build_time.max(f32::EPSILON)) as f64)
            }
            "Unit_getBuildingFacing" => n(x.facing as f64),
            "Unit_isActivated" => n(if x.lit(Some(&df)).is_some_and(|l| self.frame < l) { 0.0 } else { 1.0 }),
            "Unit_isCloaked" => n(if x.cloaked { 1.0 } else { 0.0 }),
            "Unit_isParalyzed" | "Unit_getStockpile" | "Unit_getStockpileQueued" => n(0.0),
            "Unit_getSpeed" => n(df.speed as f64),
            // asked by a hosted BARb: nothing on the map is neutral or being captured here, and no gadget sets a unit's
            // rules params, so each answers the default the AI gave (the engine's for an unset param)
            "Unit_isNeutral" | "Unit_getCaptureProgress" => n(0.0),
            "Unit_getRulesParamFloat" => n(args.last().copied().filter(|_| args.len() > 1).unwrap_or(0.0)),
            "Unit_getMaxRange" => n(df.weapons.iter().map(|w| w.range).fold(0.0f32, f32::max) as f64),
            // the mount carrying weapon def `args[1]` (Recoil `CUnit::GetWeapon` by def), -1 if none
            "Unit_getWeapon" => {
                let wd = *args.get(1)? as i32;
                n(df.weapons.iter().position(|w| w.def == wd).map_or(-1.0, |i| i as f64))
            }
            _ => return None,
        })
    }

    fn list(ids: Vec<i32>) -> String {
        let v: Vec<f64> = ids.iter().map(|x| *x as f64).collect();
        format!("{}\t{}", a(&v), n(v.len() as f64))
    }

    /// The engine's sight grid for `team`'s allyteam at mip level `mip` (Recoil `ILosType`: (mapx >> mip) x (mapy >> mip)
    /// squares, each the count of the allied units whose `range` covers its middle), as `Map_getLosMap` and the like
    /// answer. Each viewer stamps its own disk: the work is the covered squares, not the map times the units
    fn sight_map(&self, team: i32, mip: u32, range: impl Fn(&Def) -> f32) -> String {
        let (w, h) = ((self.facts.n("Map_getWidth") as usize) >> mip, (self.facts.n("Map_getHeight") as usize) >> mip);
        let sq = SQ * (1u32 << mip) as f32;
        let mut v = vec![0.0f64; w * h];
        for x in self.units.values().filter(|x| !self.foe(x.team, team) && x.built) {
            let Some(r) = self.defs.get(&x.def).map(|d| range(d)).filter(|r| *r > 0.0) else { continue };
            let (x0, x1) = (((x.pos[0] - r) / sq).floor().max(0.0) as usize, (((x.pos[0] + r) / sq).ceil().max(0.0) as usize).min(w));
            let (z0, z1) = (((x.pos[2] - r) / sq).floor().max(0.0) as usize, (((x.pos[2] + r) / sq).ceil().max(0.0) as usize).min(h));
            for gz in z0..z1 {
                for gx in x0..x1 {
                    let (cx, cz) = ((gx as f32 + 0.5) * sq, (gz as f32 + 0.5) * sq);
                    if (cx - x.pos[0]).powi(2) + (cz - x.pos[2]).powi(2) <= r * r {
                        v[gz * w + gx] += 1.0;
                    }
                }
            }
        }
        format!("{}	{}", a(&v), n(v.len() as f64))
    }

    /// The engine's bit for a unit category word (`CCategoryHandler::GetCategory`): the bit every def naming the word holds
    /// (`UnitDef_getCategoryString`) and no other def does. On Comet Catcher's tape each of the 20 words leaves exactly
    /// one. 0 for a word no def names
    fn category_bit(&self, word: &str) -> u32 {
        let (mut with, mut without, mut any) = (u32::MAX, 0u32, false);
        for (k, s) in self.facts.prefixed("UnitDef_getCategoryString ") {
            let d = k.rsplit(' ').next().unwrap_or("");
            let b = self.facts.n(&format!("UnitDef_getCategory {d}")) as i64 as u32;
            if s.get(1..).unwrap_or("").replace("\\s", " ").split_whitespace().any(|w| w.eq_ignore_ascii_case(word)) {
                (with, any) = (with & b, true);
            } else {
                without |= b;
            }
        }
        if any { with & !without } else { 0 }
    }

    /// The frame up to which what our allied AIs told is read: the brains run in the frame after the world's
    /// (`examples/play.rs`: `advance_to(f - 1)`, then the update of `f`). Read at the world's own frame, all an ally told
    /// in the same frame was left out as not told yet: its labs seemed gone and three orders at them were taken back (sim
    /// lab1_ac, f=21210, 21885 and 23640)
    pub fn told_by(&self) -> i32 {
        self.frame + 1
    }

    pub fn answer_for(&mut self, team: i32, key: &str, name: &str) -> Option<String> {
        let args: Vec<f64> = key.split(' ').skip(1).filter_map(|s| s.trim_end_matches('d').parse().ok()).collect();
        if name.starts_with("Unit_") && !name.starts_with("UnitDef_") && name != "Unit_getMax" {
            return self.unit_answer(team, name, &args);
        }
        let t = team as usize;
        let res = || args.first().copied().unwrap_or(0.0) as usize;
        let r = match name {
            "Unit_getMax" => n(MAX_UNITS),
            "Game_getMyTeam" => n(team as f64),
            "Game_getMyAllyTeam" => n(self.ally.get(t).copied().unwrap_or(team) as f64),
            "Game_getCurrentFrame" => n(self.frame as f64),
            "Map_getCurWind" => n(self.wind_now as f64),
            // BAR's Build Blocking gadget (the game's rule, `unit_restrictions.isWindDisabled`): every wind def is
            // blocked when the map's (windMin+windMax)/2 is under 5, and an order for it refused
            "Team_getRulesParamString" if key.split(' ').nth(2).is_some_and(|w| w.starts_with("unitdef_blocked_")) => {
                let d: i32 = key.split(' ').nth(2).and_then(|w| w["unitdef_blocked_".len()..].parse().ok()).unwrap_or(-1);
                // the game's own answer where the tape holds it (the map's blocks are the same for every team): the
                // rule alone knew the wind's reason and left every water def an option, 97 defs the game blocks on
                // Comet Catcher (`terrain_water`: the Shipyard, the Tidal, the Floating Hovercraft Platform), so the
                // in-memory commander weighed and searched sites for what the real one never saw (v1a42 f=1:
                // `nosite=armfhp,armsy` in memory, none in the game; the `twin` gate)
                let taped = self.facts.prefixed(&format!("Team_getRulesParamString 0 unitdef_blocked_{d} ")).next().map(|(_, a)| a.clone());
                let calm = (self.wind.0 + self.wind.1) / 2.0 < 5.0;
                match taped {
                    Some(a) => a,
                    None if calm && self.def(d).wind > 0.0 => "sterrain_wind".to_string(),
                    None => "s".to_string(),
                }
            }
            "Economy_getCurrent" => n(self.teams[t].cur[res().min(1)] as f64),
            "Economy_getIncome" => n(self.teams[t].income[res().min(1)] as f64),
            "Economy_getUsage" => n(self.teams[t].usage[res().min(1)] as f64),
            "Economy_getPull" => n(self.teams[t].pull[res().min(1)] as f64),
            "Economy_getStorage" => n(self.storage(team)[res().min(1)] as f64),
            "Economy_getExcess" => n(0.0),
            // an ally's store, as BARb reads it before it shares; the engine answers -1 of a team that is no ally.
            // Without it a practice 4v4 on Pinewood Derby stopped at f=150 (sim help1_pw, `STOP unanswered`)
            "Game_getTeamResourceCurrent" | "Game_getTeamResourceStorage" => {
                let of = args.first().copied().unwrap_or(-1.0) as i32;
                let r = (args.get(1).copied().unwrap_or(0.0) as usize).min(1);
                if of < 0 || of as usize >= self.teams.len() || self.ally.get(of as usize) != self.ally.get(t) {
                    n(-1.0)
                } else if name == "Game_getTeamResourceCurrent" {
                    n(self.teams[of as usize].cur[r] as f64)
                } else {
                    n(self.storage(of)[r] as f64)
                }
            }
            // the starts our allies sent before us (`engine::start`, the live AIs' shared list): every team of the asked
            // allyteam whose start is in, as x, z pairs. Answered empty, both allies of a 2v1 chose (1958,1378) and the
            // second's Vehicle Plant order there sat refused for 8.6 min (sim m2v1a)
            "shared" if key.starts_with("Anv_allyStarts ") => {
                let al: i32 = key.split(' ').nth(1).and_then(|w| w.parse().ok()).unwrap_or(-1);
                let v: Vec<f64> = (0..self.teams.len())
                    .filter(|&u| u != t && self.ally.get(u) == Some(&al))
                    .filter_map(|u| self.teams[u].start)
                    .flat_map(|p| [p[0] as f64, p[2] as f64])
                    .collect();
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("	")
            }
            // what our allied AIs lack: they run in this process as in a game
            "shared" if key.starts_with("Anv_allyNeeds ") => {
                let v = crate::brain::team::needs(self.ally.get(t).copied().unwrap_or(-1), team, self.told_by());
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("	")
            }
            // the raiders our allied AIs hunt
            "shared" if key.starts_with("Anv_allyHunts ") => {
                let v = crate::brain::team::hunted(self.ally.get(t).copied().unwrap_or(-1), team, self.told_by());
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("	")
            }
            // the spots our allied AIs' builders walk to
            "shared" if key.starts_with("Anv_allyTrips ") => {
                let v = crate::brain::team::trips(self.ally.get(t).copied().unwrap_or(-1), team, self.told_by());
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("	")
            }
            // what our side's builders walked, and how many died on the way
            "shared" if key.starts_with("Anv_allyWalks ") => {
                let v = crate::brain::team::walks(self.ally.get(t).copied().unwrap_or(-1));
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // how long our side's builders lived on their jobs
            "shared" if key.starts_with("Anv_allyFates ") => {
                let v = crate::brain::team::lives_told(self.ally.get(t).copied().unwrap_or(-1));
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // what raids took of our side's buildings
            "shared" if key.starts_with("Anv_allyRaids ") => {
                let v = crate::brain::team::raids(self.ally.get(t).copied().unwrap_or(-1));
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // what aircraft took of our side
            "shared" if key.starts_with("Anv_allyAirTook ") => {
                let v = crate::brain::team::air_took(self.ally.get(t).copied().unwrap_or(-1));
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // what our side's own raids were weighed at and did
            "shared" if key.starts_with("Anv_allyRaidsSent ") => {
                let v = crate::brain::team::raids_ended(self.ally.get(t).copied().unwrap_or(-1));
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // each of those raids on its own
            "shared" if key.starts_with("Anv_allyParties ") => {
                let v = crate::brain::team::raids_each(self.ally.get(t).copied().unwrap_or(-1));
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // what the side's scouts found
            "shared" if key.starts_with("Anv_allyScoutsSent ") => {
                let v = crate::brain::team::scouts_ended(self.ally.get(t).copied().unwrap_or(-1));
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // where our allied AIs' fighters stand
            "shared" if key.starts_with("Anv_allyFighters ") => {
                let v = crate::brain::team::fighters(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame);
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // the fighters our allied AIs have free, and those of ours their hunts call
            "shared" if key.starts_with("Anv_allyFree ") || key.starts_with("Anv_allyCalls ") || key.starts_with("Anv_allyOn ") => {
                let ally = self.ally.get(t).copied().unwrap_or(-1);
                let v = match key.split(' ').next() {
                    Some("Anv_allyFree") => crate::brain::team::free_told(ally, t as i32, self.frame),
                    Some("Anv_allyOn") => crate::brain::team::on_told(ally, t as i32, self.frame),
                    _ => crate::brain::team::calls_told(ally, t as i32, self.frame),
                };
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // the units a goal takes, theirs unless another of our AIs took one first
            "shared" if key.starts_with("Anv_claim ") => {
                let units: Vec<i32> = key["Anv_claim ".len()..].split(',').filter_map(|u| u.parse().ok()).collect();
                let got = crate::brain::team::claim(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame, &units);
                format!("{}\t{}", n(1.0), n(f64::from(got)))
            }
            // who of theirs hit a building of our side's
            "shared" if key.starts_with("Anv_allyHitters ") => {
                let v = crate::brain::team::hitters_told(self.ally.get(t).copied().unwrap_or(-1));
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // who leads the one attack of our side
            "shared" if key.starts_with("Anv_attack ") => {
                let got = crate::brain::team::leads_attack(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame, key.ends_with('1'));
                format!("{}\t{}", n(1.0), n(f64::from(got)))
            }
            // a team's colour: the recorded worlds were taped before we asked it, and nothing is played by it; black is no colour we name
            // (es_qp_1: unanswered, every practice game stopped in its first frame)
            // a bomblet's def: the recorded worlds were taped before we asked it; none is found, and a shell counts alone as it did
            "getWeaponDefByName" => n(-1.0),
            "Game_getTeamColor" => a(&[0.0; 3]),
            // each player's part in its side: who grows and who makes units
            "shared" if key.starts_with("Anv_grows ") => {
                let told = |i: usize| key.split(' ').nth(i).and_then(|w| w.parse().ok()).unwrap_or(0.0f32);
                let me = crate::brain::team::Told { secs: told(1), h: told(2), home: [told(3), told(4)], army: told(5), can: told(6), asked: crate::brain::team::asked(told(9)), warn: told(10) };
                let got = crate::brain::team::part(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame, me, told(7), told(8));
                std::iter::once(n(got.len() as f64)).chain(got.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // the fronts our allied AIs hold, and who holds them
            "shared" if key.starts_with("Anv_allyFronts ") => {
                let v = crate::brain::team::fronts_told(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame);
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // where our allied AIs' fighters are ordered
            "shared" if key.starts_with("Anv_allyAims ") => {
                let v = crate::brain::team::aims_told(self.ally.get(t).copied().unwrap_or(-1), t as i32, self.frame);
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            // our allied AIs' labs, and what they ask of ours
            "shared" if key.starts_with("Anv_allyLabs ") || key.starts_with("Anv_allyOrders ") => {
                let read = if key.starts_with("Anv_allyLabs ") { crate::brain::team::labs } else { crate::brain::team::orders };
                let v = read(self.ally.get(t).copied().unwrap_or(-1), team, self.told_by());
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("	")
            }
            // the constructors our allied AIs would order of an advanced lab
            "shared" if key.starts_with("Anv_allyWishes ") => {
                let v = crate::brain::team::wishes(self.ally.get(t).copied().unwrap_or(-1), team, self.told_by());
                std::iter::once(n(v.len() as f64)).chain(v.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\t")
            }
            "shared" => n(0.0),
            // a hosted AI's start (BARb, `host.rs`): the callback, where ours sends `COMMAND_SEND_START_POS`
            "Game_sendStartPosition" => {
                if args.len() >= 4 {
                    self.teams[t].start = Some([args[1] as f32, args[2] as f32, args[3] as f32]);
                }
                n(0.0)
            }
            "Map_getStartPos" => a(&self.teams[t].start.unwrap_or([0.0; 3]).map(|v| v as f64)),
            "Map_getElevationAt" => n(self.elevation(args[0] as f32, args[1] as f32) as f64),
            "Map_isPossibleToBuildAt" => {
                let (d, f) = (args[0] as i32, args[4] as i32);
                let p = self.snap(d, [args[1] as f32, args[2] as f32, args[3] as f32], f);
                n(if self.free(d, p, f) { 1.0 } else { 0.0 })
            }
            "Map_findClosestBuildSite" => {
                let d = args[0] as i32;
                let p = [args[1] as f32, args[2] as f32, args[3] as f32];
                let q = self.closest_site(d, p, args[4] as f32, args[5] as i32, args[6] as i32);
                a(&q.map(|v| v as f64))
            }
            "getEnemyUnits" | "getEnemyUnitsInRadarAndLos" => {
                let radar = name.ends_with("RadarAndLos");
                let es: Vec<Unit> = self
                    .units
                    .values()
                    .chain(self.corpses.iter().map(|c| &c.0))
                    .filter(|x| self.foe(x.team, team))
                    .cloned()
                    .collect();
                let ids = es
                    .iter()
                    .filter(|e| {
                        let (l, s) = self.visible(team, e);
                        if radar { s } else { l }
                    })
                    .map(|e| e.id)
                    .collect();
                Self::list(ids)
            }
            // the same, in a circle (`x y z r`): the engine's quad-field search, here the units within r
            "getEnemyUnitsIn" | "getEnemyUnitsInRadarAndLosIn" | "getFriendlyUnitsIn" | "getNeutralUnitsIn" | "getTeamUnitsIn" => {
                let (p, r) = ([args.first().copied().unwrap_or(0.0) as f32, 0.0, args.get(2).copied().unwrap_or(0.0) as f32], args.get(3).copied().unwrap_or(0.0) as f32);
                let near = |x: &Unit| (x.pos[0] - p[0]).powi(2) + (x.pos[2] - p[2]).powi(2) <= r * r;
                let ids = match name {
                    "getFriendlyUnitsIn" => self.units.values().filter(|x| !self.foe(x.team, team) && near(x)).map(|x| x.id).collect(),
                    "getTeamUnitsIn" => self.units.values().filter(|x| x.team == team && near(x)).map(|x| x.id).collect(),
                    "getNeutralUnitsIn" => Vec::new(),
                    _ => {
                        let radar = name.contains("Radar");
                        self.units.values().filter(|x| self.foe(x.team, team) && near(x)).filter(|e| {
                            let (l, s) = self.visible(team, e);
                            if radar { s } else { l }
                        }).map(|x| x.id).collect()
                    }
                };
                Self::list(ids)
            }
            "getEnemyTeams" => Self::list(self.enemy_teams(team)),
            // no team gives another resources here
            "Economy_getReceived" => n(0.0),
            // the bits of the category words asked (Recoil `CCategoryHandler::GetCategories`), read off the tape's defs.
            // Unanswered until 2026-12-13, 0 for air, land and water: a hosted BARb rates each weapon by these
            // (`CCircuitDef`: `weaponCat & GetLandCategory()`), so in memory none of its guns, nor any of ours, could hit
            // anything, and v1a50's brain, which lost to it for real at 27:23, beat it in 5 of 8 (cam1-8)
            "Game_getCategoriesFlag" => {
                let names = key.split_once(' ').map_or("", |k| k.1).replace("\\s", " ").to_uppercase();
                n(names.split_whitespace().fold(0u32, |b, w| b | self.category_bit(w)) as i32 as f64)
            }
            // the squares of a building's yard map (Recoil `UnitDef::yardmap`, none for a unit whose file gives none: the
            // Construction Turret). Asked by a hosted BARb for the size alone, to tell a lab from a turret that assists;
            // unanswered, every lab was one
            "UnitDef_getYardMap" => {
                let d = self.def(args.first().copied().unwrap_or(-1.0) as i32).clone();
                let whole = args.get(2) != Some(&0.0);
                let yard: Vec<f64> = if whole { d.yard.iter().map(|&y| y as f64).collect() } else { Vec::new() };
                format!("{}\t{}", a(&yard), n(d.yard.len() as f64))
            }
            // the side in the start script, in small letters as the engine keeps it (`TeamBase::SetValue`)
            "Game_getTeamSide" => {
                let sc = self.facts.get("Game_getSetupScript").cloned().unwrap_or_default().replace("\\n", "\n").to_lowercase();
                let of = format!("[team{}]", args.first().copied().unwrap_or(0.0) as i32);
                let side = sc.split(&of).nth(1).and_then(|b| b.split('}').next()?.split("side=").nth(1)?.split(';').next().map(|v| v.trim().to_string()));
                format!("s{}", side.unwrap_or_default())
            }
            "getTeamUnits" => Self::list(self.units.values().filter(|x| x.team == team).map(|x| x.id).collect()),
            // every unit of our allyteam, ours among them, as the engine gives it
            "getFriendlyUnits" => {
                Self::list(self.units.values().filter(|x| !self.foe(x.team, team)).map(|x| x.id).collect())
            }
            // every feature is in sight (BAR `featureVisibility = 3`); the wrecks only: no rocks or trees
            "getFeaturesIn" => {
                let (p, r) = ([args.first().copied().unwrap_or(0.0) as f32, 0.0, args.get(2).copied().unwrap_or(0.0) as f32], args.get(3).copied().unwrap_or(0.0) as f32);
                Self::list(self.wrecks.iter().filter(|(_, x)| d2(&x.pos, &p) <= r).map(|(&w, _)| w).collect())
            }
            "getFeatures" => Self::list(self.wrecks.keys().copied().collect()),
            "Feature_getDef" => n(self.wrecks.get(&(args.first().copied().unwrap_or(-1.0) as i32)).map_or(-1.0, |x| x.fd as f64)),
            "Feature_getReclaimLeft" => n(self.wrecks.get(&(args.first().copied().unwrap_or(-1.0) as i32)).map_or(0.0, |x| x.left as f64)),
            "Feature_getPosition" => a(&self.wrecks.get(&(args.first().copied().unwrap_or(-1.0) as i32)).map_or([0.0; 3], |x| x.pos).map(|v| v as f64)),
            "Feature_getResurrectDef" => n(self.wrecks.get(&(args.first().copied().unwrap_or(-1.0) as i32)).map_or(-1.0, |x| x.udef as f64)),
            "Mod_getResurrectEnergyCostFactor" => n(self.rez_e as f64),
            // a wreck kind the recorded game never asked about (a corpse it never saw): its facts as the world made it, from
            // the dead unit's def (`Def::wreck`); unanswered before (rez07: 50 of each)
            "FeatureDef_getContainedResource" | "FeatureDef_getReclaimTime" if self.facts.get(key).is_none() => {
                let fd = args.first().copied().unwrap_or(-1.0) as i32;
                let w = self.defs.values().filter_map(|d| d.wreck).find(|w| w.0 == fd);
                let r = args.get(1).copied().unwrap_or(0.0) as usize;
                n(w.map_or(0.0, |w| if name == "FeatureDef_getReclaimTime" { w.2 } else { w.1[r.min(1)] }) as f64)
            }
            // a mount's cone, asked from 2026-12-08: a tape from before answers as the engine's default (`UnitDef.h`:
            // `maxMainDirAngleDif = -1`, all round; `mainDir` forward)
            // the sight grids' resolution, game facts (BAR `gamedata/modrules.lua` `los`: losMipLevel 3, airMipLevel 4,
            // radarMipLevel 2), asked by a hosted BARb, never by the core
            "Mod_getLosMipLevel" => n(LOS_MIP as f64),
            "Mod_getAirMipLevel" => n(AIR_MIP as f64),
            "Mod_getRadarMipLevel" => n(RADAR_MIP as f64),
            "Map_getLosMap" => self.sight_map(team, LOS_MIP, |d| d.los),
            "Map_getAirLosMap" => self.sight_map(team, AIR_MIP, |d| d.los),
            "Map_getRadarMap" => self.sight_map(team, RADAR_MIP, |d| d.radar),
            // sonar, jamming and seismic ranges are not modelled: grids of the engine's size, none covered
            "Map_getSonarMap" | "Map_getJammerMap" | "Map_getSeismicMap" => self.sight_map(team, RADAR_MIP, |_| 0.0),
            // BAR's spot finder (`common/upgets/api_resource_spot_finder.lua` `setMexGameRules`) publishes each spot for
            // the AIs as game rules: `mex_count`, then `mex_x<i>`, `mex_y<i>` (the ground), `mex_z<i>` and `mex_metal<i>`
            // (the patch's metal). Unanswered, a hosted BARb fell back to its own metal-map analysis and took 8 extractors
            // by 18:00 in memory where the real one held 22 at 17:00 (v1a28)
            "Game_getRulesParamFloat" => {
                let p = key.split(' ').nth(1).unwrap_or("");
                let i = |pre: &str| p.strip_prefix(pre).and_then(|w| w.parse::<usize>().ok()).and_then(|i| i.checked_sub(1)).and_then(|i| self.spots.get(i));
                if p == "mex_count" {
                    n(self.spots.len() as f64)
                } else if let Some(s) = i("mex_metal") {
                    n(s[1] as f64)
                } else if let Some(s) = i("mex_x") {
                    n(s[0] as f64)
                } else if let Some(s) = i("mex_y") {
                    n(self.elevation(s[0], s[2]) as f64)
                } else if let Some(s) = i("mex_z") {
                    n(s[2] as f64)
                } else {
                    // a rule no gadget sets here: the default the AI gave, as the engine answers an unset param
                    self.facts.get(key).cloned().unwrap_or_else(|| n(args.last().copied().unwrap_or(0.0)))
                }
            }
            // the metal of the richest square (Recoil `CMetalMap::GetMaxMetal`, 255 x the map's scale): each spot's metal
            // over its patch's raw sum is that scale
            "Map_getMaxResource" => n(self
                .spots
                .iter()
                .zip(&self.patches)
                .filter_map(|(s, p)| p.as_ref().map(|p| s[1] / p.worth().max(f32::EPSILON)))
                .fold(0.0f32, f32::max) as f64
                * 255.0),
            "UnitDef_WeaponMount_getMaxAngleDif" => self.facts.get(key).cloned().unwrap_or_else(|| n(-1.0)),
            "UnitDef_WeaponMount_getMainDir" => self.facts.get(key).cloned().unwrap_or_else(|| a(&[0.0, 0.0, 1.0])),
            _ => {
                // a fixed fact: the tape's answer (the team's own rules read as team 0's)
                if name == "Team_getRulesParamFloat" && key.split(' ').nth(2) == Some("mmUse") {
                    let t: usize = key.split(' ').nth(1).and_then(|w| w.parse().ok()).unwrap_or(0);
                    let d: f64 = key.split(' ').nth(3).and_then(|w| w.parse().ok()).unwrap_or(0.0);
                    return Some(n(self.teams.get(t).and_then(|x| x.mm_use).map_or(d, |v| v as f64)));
                }
                let k = if name == "Team_getRulesParamFloat" {
                    let mut w: Vec<&str> = key.split(' ').collect();
                    if w.len() > 1 {
                        w[1] = "0";
                    }
                    w.join(" ")
                } else {
                    key.to_string()
                };
                match self.facts.get(&k).cloned().or_else(|| self.any_size(name, &k)) {
                    Some(a) => a,
                    // a team rule no gadget sets here (Zero-K's `OD_*`, `extra*Pull`): the AI's default, as the engine gives
                    None if name == "Team_getRulesParamFloat" => n(args.last().copied().unwrap_or(0.0)),
                    // a tape from before the game's name file was read (2026-12-23) holds no file: not there, as the engine
                    // says it, and the kinds go by their codes (`names::human`)
                    None if name == "File_getSize" => n(-1.0),
                    None => {
                        *self.misses.entry(name.to_string()).or_insert(0) += 1;
                        return None;
                    }
                }
            }
        };
        Some(r)
    }

    /// An array question asked with another buffer size than the tape's: the key holds (buffer given, size), and a
    /// hosted AI asks `name 0 -1` for the count where the core asked `name 0 0`. The tape's filled answer for that name
    /// serves any size (its count is the same). The centre heightmap, never asked by the core, is the engine's: each
    /// square the mean of its four corners (Recoil `CReadMap::UpdateCenterHeightmap`), from the recorded corners.
    fn any_size(&self, name: &str, key: &str) -> Option<String> {
        // `name [args...] flag size`: the leading args (a weapon, a move class) stay, the flag and size go
        let w: Vec<&str> = key.split(' ').collect();
        if w.len() < 3 || !matches!(w[w.len() - 2], "0" | "1") {
            return None;
        }
        if name == "Map_getHeightMap" {
            let c = self.facts.arr_prefix("Map_getCornersHeightMap 1 ");
            let (w, h) = (self.facts.n("Map_getWidth") as usize, self.facts.n("Map_getHeight") as usize);
            if c.len() < (w + 1) * (h + 1) {
                return None;
            }
            let mut v = Vec::with_capacity(w * h);
            for y in 0..h {
                for x in 0..w {
                    let i = y * (w + 1) + x;
                    v.push((c[i] + c[i + 1] + c[i + w + 1] + c[i + w + 2]) / 4.0);
                }
            }
            return Some(format!("{}	{}", a(&v), n(v.len() as f64)));
        }
        self.facts.prefixed(&format!("{} 1 ", w[..w.len() - 2].join(" "))).last().map(|(_, a)| a.clone())
    }

    pub unsafe fn command_for(&mut self, team: i32, topic: c_int, data: *mut c_void) -> c_int {
        let p3 = |p: *mut f32| -> [f32; 3] {
            if p.is_null() {
                [0.0; 3]
            } else {
                let s = std::slice::from_raw_parts(p, 3);
                [s[0], s[1], s[2]]
            }
        };
        match topic {
            // a share: out of our store into the ally's (`NETMSG_AI_SHARE`; it counts as no one's income)
            COMMAND_SEND_RESOURCES => {
                let c = &mut *(data as *mut SSendResourcesCommand);
                let (r, to) = (c.resourceId.clamp(0, 1) as usize, c.receivingTeamId as usize);
                if to < self.teams.len() && to != team as usize {
                    let x = c.amount.clamp(0.0, self.teams[team as usize].cur[r]);
                    let room = (self.storage(to as i32)[r] - self.teams[to].cur[r]).max(0.0);
                    let x = x.min(room);
                    self.teams[team as usize].cur[r] -= x;
                    self.teams[to].cur[r] += x;
                    c.ret_isExecuted = true;
                }
            }
            // a unit given to an ally stops where it stands and is theirs; both are told (`NETMSG_AI_SHARE`)
            COMMAND_SEND_UNITS => {
                let c = &mut *(data as *mut SSendUnitsCommand);
                let (to, u) = (c.receivingTeamId, if c.unitIds_size > 0 { *c.unitIds } else { -1 });
                let alive = self.units.values().any(|x| x.team == to);
                if let Some(x) = self.units.get_mut(&u).filter(|x| x.team == team && x.built && alive && to != team) {
                    x.team = to;
                    x.queue.clear();
                    x.trip = None;
                    let (def, pos) = (x.def, x.pos);
                    self.sight_changed(team, def);
                    self.sight_changed(to, def);
                    self.truth.push(format!("given {} {team} {u} {def} {:.0} {:.0} {to}", self.frame, pos[0], pos[2]));
                    for t in [team, to] {
                        self.ev(t, vec![11.0, u as f64, to as f64]);
                    }
                    c.ret_sentUnits = 1;
                }
            }
            COMMAND_SEND_START_POS => {
                let c = &*(data as *const SSendStartPosCommand);
                self.teams[team as usize].start = Some(p3(c.pos_posF3));
            }
            COMMAND_PATH_GET_APPROXIMATE_LENGTH => {
                let c = &mut *(data as *mut SGetApproximateLengthPathCommand);
                let (a, b) = (p3(c.start_posF3), p3(c.end_posF3));
                // no way is the engine's -1 (v1a50: ships asked to set out from dry land)
                c.ret_approximatePathLength = match &self.ground {
                    Some(g) if g.knows(c.pathType) => {
                        let v = |a: [f32; 3]| crate::game::Vec3::new(a[0], a[1], a[2]);
                        g.length(c.pathType, v(a), v(b), c.goalRadius, self.frame).unwrap_or(-1.0)
                    }
                    _ => d2(&a, &b),
                };
            }
            COMMAND_PATH_INIT => {
                let c = &mut *(data as *mut SInitPathCommand);
                let (a, b) = (p3(c.start_posF3), p3(c.end_posF3));
                let v = |a: [f32; 3]| crate::game::Vec3::new(a[0], a[1], a[2]);
                let way = match &self.ground {
                    Some(g) if g.knows(c.pathType) => g.way(c.pathType, v(a), v(b), c.goalRadius),
                    _ => Some((vec![v(b)], true)),
                };
                c.ret_pathId = 0;
                if let Some((pts, _)) = way {
                    // given no further apart than 128 elmos (the engine's on v1a50's recorded paths)
                    let (mut out, mut cur) = (Vec::new(), a);
                    for q in pts {
                        let q = [q.x, 0.0, q.z];
                        let n = (d2(&cur, &q) / 128.0).ceil().max(1.0) as i32;
                        for k in 1..=n {
                            let t = k as f32 / n as f32;
                            out.push([cur[0] + (q[0] - cur[0]) * t, 0.0, cur[2] + (q[2] - cur[2]) * t]);
                        }
                        cur = q;
                    }
                    out.reverse();
                    let id = self.next_path;
                    self.next_path += 1;
                    self.paths.insert(id, out);
                    c.ret_pathId = id;
                }
            }
            COMMAND_PATH_GET_NEXT_WAYPOINT => {
                let c = &mut *(data as *mut SGetNextWaypointPathCommand);
                let o = std::slice::from_raw_parts_mut(c.ret_nextWaypoint_posF3_out, 3);
                match self.paths.get_mut(&c.pathId).and_then(|p| p.pop()) {
                    Some(q) => o.copy_from_slice(&q),
                    None => o.fill(-1.0),
                }
            }
            COMMAND_PATH_FREE => {
                let c = &*(data as *const SFreePathCommand);
                self.paths.remove(&c.pathId);
            }
            COMMAND_UNIT_BUILD => {
                let c = &*(data as *const SBuildUnitCommand);
                // the gadget's block: the order refused, no word back (`AllowCommand` false)
                let blocked = (self.wind.0 + self.wind.1) / 2.0 < 5.0 && self.def(c.toBuildUnitDefId).wind > 0.0;
                // BAR's `cmd_mex_denier`: an extractor order is refused where an extractor of the team stands within the
                // extractor radius of the spot nearest the order, unless the order's x and z are that unit's own, to the
                // bit (vs100: every Moho order sent to the spot's centre refused, `[ANV-DROP] ... armmoho`)
                let raw = p3(c.buildPos_posF3);
                let sp = self.spots.iter().copied().min_by(|a, b| d2(a, &raw).total_cmp(&d2(b, &raw)));
                let near: Vec<(i32, [f32; 3])> = sp.map_or(Vec::new(), |sp| {
                    self.units.values().filter(|x| x.team == team && d2(&sp, &x.pos) <= self.ext_r).map(|x| (x.def, x.pos)).collect()
                });
                let denied = self.def(c.toBuildUnitDefId).extracts > 0.0
                    && near.into_iter().any(|(d, p)| self.def(d).extracts > 0.0 && !(p[0] == raw[0] && p[2] == raw[2]));
                let blocked = blocked || denied;
                if blocked && self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    self.asked(c.unitId, &Order::Build { def: c.toBuildUnitDefId, pos: raw, facing: c.facing }, "refused");
                }
                if !blocked && self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    let lab = self.units.get(&c.unitId).map(|x| x.def).map(|d| !self.def(d).mobile).unwrap_or(false);
                    let pos = if lab { [0.0; 3] } else { self.snap(c.toBuildUnitDefId, p3(c.buildPos_posF3), c.facing) };
                    // a lab's order is queued behind its others whatever the option (the engine's factory queue)
                    let opt = if lab { UNIT_COMMAND_OPTION_SHIFT_KEY as i16 } else { c.options };
                    self.give(c.unitId, Order::Build { def: c.toBuildUnitDefId, pos, facing: c.facing }, opt);
                }
            }
            COMMAND_UNIT_STOP => {
                let c = &*(data as *const SStopUnitCommand);
                let frame = self.frame;
                let mut was = false;
                if let Some(x) = self.units.get_mut(&c.unitId).filter(|x| x.team == team) {
                    was = !x.queue.is_empty();
                    x.queue.clear();
                    x.stop(frame);
                    x.let_go(frame);
                    x.reclaim_on = None;
                    x.wreck_on = None;
                }
                // a stop on a unit with orders ends in `FinishCommand` with the queue empty, which tells the unit idle in the
                // same frame (Recoil `CCommandAI::ExecuteStop`): 146 of our 233 stops in v1a76 and 72 of 146 in v1a75 were
                // followed by `UnitIdle` at the stop's frame (tape `E 7` against the deep capture's `STOP`). Without it, the
                // Resurrection Bot #2120 stopped by safety at f=19620 waited for a look that never came (the gate's game,
                // the idle stop at 10:57)
                if was {
                    self.ev(team, vec![7.0, c.unitId as f64]);
                }
                let _ = CMD_STOP;
            }
            COMMAND_UNIT_SET_FIRE_STATE => {
                let c = &*(data as *const SSetFireStateUnitCommand);
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    if c.fireState == 0 {
                        self.held_fire.insert(c.unitId);
                    } else {
                        self.held_fire.remove(&c.unitId);
                    }
                }
            }
            COMMAND_UNIT_SET_IDLE_MODE => {
                let c = &*(data as *const SSetIdleModeUnitCommand);
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    self.passes_on(c.unitId);
                }
            }
            COMMAND_UNIT_WAIT => {
                let c = &*(data as *const SWaitUnitCommand);
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    self.give(c.unitId, Order::Wait, c.options);
                }
            }
            COMMAND_UNIT_MOVE | COMMAND_UNIT_FIGHT | COMMAND_UNIT_PATROL => {
                let c = &*(data as *const SMoveUnitCommand);
                let p = p3(c.toPos_posF3);
                let o = match topic {
                    COMMAND_UNIT_MOVE => Order::Move(p),
                    COMMAND_UNIT_FIGHT => Order::Fight(p),
                    _ => Order::Patrol(p),
                };
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    self.give(c.unitId, o, c.options);
                }
            }
            COMMAND_UNIT_GUARD | COMMAND_UNIT_REPAIR | COMMAND_UNIT_ATTACK => {
                let c = &*(data as *const SGuardUnitCommand);
                let o = match topic {
                    COMMAND_UNIT_GUARD => Order::Guard(c.toGuardUnitId),
                    COMMAND_UNIT_REPAIR => Order::Repair(c.toGuardUnitId),
                    _ => Order::Attack(c.toGuardUnitId),
                };
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    self.give(c.unitId, o, c.options);
                }
            }
            COMMAND_UNIT_CUSTOM => {
                let c = &*(data as *const SCustomUnitCommand);
                // a repair put before the queue (`Game::repair_first`; Recoil `CCommandAI::ExecuteInsert` at place 0).
                // Not modelled: the engine also tells the order it was put before as finished; other inserts
                // and a unit's reclaim the same way (`Game::reclaim_first`)
                if c.cmdId == crate::game::CMD_INSERT && c.params_size == 4 && *c.params as i32 == 0 {
                    let t = *c.params.add(3) as i32;
                    let o = match *c.params.add(1) as i32 {
                        crate::game::CMD_REPAIR => Some(Order::Repair(t)),
                        crate::game::CMD_RECLAIM => Some(Order::Reclaim(t)),
                        _ => None,
                    };
                    if let Some(o) = o.filter(|_| self.units.get(&c.unitId).is_some_and(|x| x.team == team)) {
                        self.give(c.unitId, o, FIRST | UNIT_COMMAND_OPTION_SHIFT_KEY as i16);
                    }
                }
                // a repair of a unit about a place (`Game::repair_near`). Not modelled: the engine ends it once the unit has
                // left the place, here the builder follows
                if c.cmdId == crate::game::CMD_REPAIR && c.params_size == 5 {
                    let o = Order::Repair(*c.params as i32);
                    if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                        self.give(c.unitId, o, c.options);
                    }
                }
                // BAR's build priority (`unit_builder_priority.lua` `AllowCommand`): a builder or a lab low from now, weighed at the
                // gadget's next update; set high, its build speed is whole again at once. Taken as it is sent, a frame before
                // the engine reads it from the net: the gadget's update comes up to six frames after either way
                if c.cmdId == crate::game::CMD_BAR_PRIORITY && c.params_size >= 1 {
                    let low = *c.params == 0.0;
                    let ud = self.units.get(&c.unitId).filter(|x| x.team == team).map(|x| x.def);
                    let can = ud.is_some_and(|d| self.def(d).build_speed > 0.0);
                    if can {
                        let f = self.frame;
                        let x = self.units.get_mut(&c.unitId).expect("unit");
                        x.low = low;
                        if !low {
                            x.held = false;
                        }
                        if low {
                            let tm = &mut self.teams[team as usize];
                            tm.prio_due = tm.prio_due.min(f + 1);
                        }
                    }
                }
                // orders taken out by their ids (`Order::Remove`): by id with alt; a lab's own queue only with control (without,
                // the orders its new units get, which BARb never asks)
                let (alt, ctrl) = (c.options as c_int & UNIT_COMMAND_OPTION_ALT_KEY != 0, c.options as c_int & UNIT_COMMAND_OPTION_CONTROL_KEY != 0);
                if c.cmdId == CMD_REMOVE && c.params_size > 0 && alt {
                    let lab = self.units.get(&c.unitId).filter(|x| x.team == team).map(|x| x.def).map(|d| !self.def(d).mobile);
                    if lab.is_some_and(|lab| ctrl || !lab) {
                        let ids = std::slice::from_raw_parts(c.params, c.params_size as usize).iter().map(|v| *v as i32).collect();
                        self.give(c.unitId, Order::Remove(ids), c.options);
                    }
                }
                // the manual weapon's shot at a unit (`Game::manual_fire`): an order like an attack (`Order::Dgun`), for a
                // unit whose def takes it (`canManualFire`; Recoil `CCommandAI::AllowedCommand` refuses it to others, the Juno
                // among them: its weapon is fired by hand, by an attack order)
                if c.cmdId == crate::game::CMD_MANUALFIRE && c.params_size == 1 {
                    let t = *c.params as i32;
                    let d = self.units.get(&c.unitId).filter(|x| x.team == team && x.built).map(|x| x.def);
                    let can = d.is_some_and(|d| self.def(d).dguns);
                    if can {
                        self.give(c.unitId, Order::Dgun(t), c.options);
                    }
                }
                // BAR's set-target on one unit: replaces the unit's target, leaves its orders (others: nothing modelled)
                let pulse = self.units.get(&c.unitId).filter(|x| x.team == team && x.built).map(|x| x.def);
                let pulse = pulse.and_then(|d| self.def(d).pulse);
                if let (Some((_, t)), true) = (pulse, c.cmdId == crate::game::CMD_STOCKPILE) {
                    let f = self.frame;
                    self.pulse_ready.entry(c.unitId).or_insert(f + (t * FPS) as i32);
                } else if let (Some((r, t)), true) = (pulse, c.cmdId == CMD_ATTACK && c.params_size == 3) {
                    // an attack order at a place, the only one that fires it (`Weapon.cpp` lets a unit without `canManualFire`
                    // fire such a weapon at any target). It took the D-gun's order here, so no practice Juno ever fired
                    let f = self.frame;
                    if self.pulse_ready.get(&c.unitId).is_some_and(|&at| f >= at) {
                        let p = std::slice::from_raw_parts(c.params, 3);
                        let at = [p[0], p[1], p[2]];
                        let near: Vec<(i32, i32, f32)> = self
                            .units
                            .values()
                            .filter(|x| self.foe(team, x.team) && d2(&x.pos, &at) <= r)
                            .map(|x| (x.id, x.def, x.hp + 1.0))
                            .collect();
                        let mut kill: Vec<(i32, f32)> = Vec::new();
                        for (e, d, hp) in near {
                            if self.def(d).pulse_kill {
                                kill.push((e, hp));
                            }
                        }
                        self.truth.push(format!("pulse {f} {team} {} {:.0} {:.0} {}", c.unitId, at[0], at[2], kill.len()));
                        self.pulse_hits.extend(kill.into_iter().map(|(e, hp)| (e, c.unitId, hp, -1)));
                        self.pulse_ready.insert(c.unitId, f + (t * FPS) as i32);
                    }
                } else if c.cmdId == crate::game::CMD_WANT_CLOAK && c.params_size == 1 {
                    // BAR's personal cloak (`unit_cloak.lua`): wanted, it goes on at the next slow update it can (`cloaks`)
                    let on = *c.params != 0.0;
                    if let Some(x) = self.units.get_mut(&c.unitId).filter(|x| x.team == team) {
                        x.want_cloak = on;
                    }
                } else if c.cmdId == crate::game::CMD_UNIT_SET_TARGET && c.params_size == 1 {
                    let t = *c.params as i32;
                    if let Some(x) = self.units.get_mut(&c.unitId).filter(|x| x.team == team) {
                        x.aim = Some(t);
                    }
                }
            }
            COMMAND_UNIT_RECLAIM_UNIT => {
                let c = &*(data as *const crate::ffi::commands::SReclaimUnitUnitCommand);
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    self.give(c.unitId, Order::Reclaim(c.toReclaimUnitId), c.options);
                }
            }
            COMMAND_UNIT_RECLAIM_FEATURE => {
                let c = &*(data as *const SReclaimFeatureUnitCommand);
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    let o = if self.wrecks.contains_key(&c.toReclaimFeatureId) { Order::Wreck(c.toReclaimFeatureId, false) } else { Order::Done(90) };
                    self.give(c.unitId, o, c.options);
                }
            }
            COMMAND_UNIT_RESURRECT => {
                let c = &*(data as *const SResurrectUnitCommand);
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    let o = raise_order(c.toResurrectFeatureId, |f| self.wrecks.contains_key(&f));
                    self.give(c.unitId, o, c.options);
                }
            }
            COMMAND_UNIT_RECLAIM_AREA | COMMAND_UNIT_RESURRECT_AREA => {
                // the two structs share their layout (`SReclaimAreaUnitCommand`, `SResurrectAreaUnitCommand`)
                let c = &*(data as *const SReclaimAreaUnitCommand);
                if self.units.get(&c.unitId).is_some_and(|x| x.team == team) {
                    let q = std::slice::from_raw_parts(c.pos_posF3, 3);
                    let raise = topic == COMMAND_UNIT_RESURRECT_AREA;
                    self.give(c.unitId, Order::Area([q[0], q[1], q[2]], c.radius, raise), c.options);
                }
            }
            _ => {}
        }
        0
    }
}

/// A raise as the engine reads its target (Recoil 2026.09.03 `CBuilderCAI::ExecuteResurrect`): from the unit limit up a
/// wreck, below it a unit, whose raise is over at once. Taken bare before, the wreck was raised here and never in a
/// real game, and the memory games paid Lazaruses for work the engine refused (v1a80: 110 raises ordered, none made)
fn raise_order(target: i32, lies: impl Fn(i32) -> bool) -> Order {
    let f = target - MAX_UNITS as i32;
    if f >= 0 && lies(f) {
        Order::Wreck(f, true)
    } else {
        Order::Done(CMD_RESURRECT)
    }
}

/// A `dead` line of the truth as `live_track.txt` has it (`Play::track`), with how much of the unit was built; nothing for another line
fn death_row(l: &str) -> String {
    match l.split(' ').collect::<Vec<_>>()[..] {
        ["dead", f, t, e, name, x, z, bt, by, kind, whole] => format!("D\t{f}\t{e}\t{t}\t{name}\t{x}\t{z}\t{whole}\t{}\t{bt}\t{kind}\n", if by == "-1" { "-" } else { by }),
        _ => String::new(),
    }
}

#[cfg(test)]
mod death_row_tests {
    use super::death_row;

    /// 72 Maces shot in their lab as each was begun read as 72 whole ones (sim el_rf_3 19:29-19:33); a whole one still reads whole
    #[test]
    fn a_death_says_how_much_of_it_was_built() {
        assert_eq!(death_row("dead 35144 1 15577 armham 1536 784 5 13221 corak 2"), "D\t35144\t15577\t1\tarmham\t1536\t784\t2\t13221\t5\tcorak\n");
        assert_eq!(death_row("dead 9 1 7 armham 1 2 5 -1 - 100"), "D\t9\t7\t1\tarmham\t1\t2\t100\t-\t5\t-\n");
        assert_eq!(death_row("born 9 1 7 armham 1 2"), "");
    }
}

/// The world as the tape layer sees it: one per process, the AIs' ids are their teams
pub struct Shared(pub Rc<RefCell<Play>>);

impl crate::tape::World for Shared {
    fn answer(&mut self, id: c_int, key: &str, name: &str) -> Option<String> {
        self.0.borrow_mut().answer_for(id, key, name)
    }
    unsafe fn command(&mut self, id: c_int, topic: c_int, data: *mut c_void) -> c_int {
        // SAFETY: as the trait's: `data` is the struct for `topic`
        unsafe { self.0.borrow_mut().command_for(id, topic, data) }
    }
}

impl Play {
    /// every unit's id, place, speed, health and build progress (`world_check`: beside the real game's recorded places and
    /// health, `d_pos`, once a second; owner, 2026-12-21: "make memory match the real game exactly, every unit")
    pub fn tracks(&self) -> Vec<String> {
        self.units.values().map(|u| format!("{} {:.1} {:.1} {:.3} {:.3} {:.0} {:.3}", u.id, u.pos[0], u.pos[2], u.vel[0], u.vel[2], u.hp, u.progress)).collect()
    }

    /// The game's movement and deaths since truth line `from`, as the harness widget writes `live_track.txt` every 2 s: `F frame`,
    /// `U id team kind x z health% order target`, `D frame id team kind x z built% killer its-team its-kind`. The `hands*.py` tools
    /// read a memory game by it as they read a real one. A death says how much of it was built: written as whole, 72 Maces shot in
    /// their lab as each was begun read as 9,360 metal lost in 4 s (sim el_rf_3 19:29-19:33)
    pub fn track(&self, frame: i32, from: usize) -> String {
        let mut o = format!("F\t{frame}\n");
        for l in &self.truth[from..] {
            o += &death_row(l);
        }
        for u in self.units.values().filter(|u| u.built) {
            let Some(d) = self.def_loaded(u.def).filter(|d| d.mobile) else { continue };
            let (cmd, at) = u.queue.front().map_or((0, Vec::new()), |q| q.id_params());
            let to = match at[..] {
                [x, _, z, ..] => format!("{x:.0},{z:.0}"),
                [id] => format!("#{id:.0}"),
                _ => "-".into(),
            };
            let hp = (100.0 * u.hp / d.health.max(1.0)).floor();
            o += &format!("U\t{}\t{}\t{}\t{:.0}\t{:.0}\t{hp:.0}\t{cmd}\t{to}\n", u.id, u.team, d.name, u.pos[0], u.pos[2]);
        }
        o
    }

    /// the units and their orders, one line each (the world's state for a trace)
    pub fn describe(&self) -> String {
        let mut o = String::new();
        for u in self.units.values() {
            let name = self.defs.get(&u.def).map_or("?", |d| d.name.as_str());
            o += &format!(
                "  {} t{} {} ({:.2},{:.2}) hull={:.0} hp={:.0} p={:.2} q={:?}
",
                u.id, u.team, name, u.pos[0], u.pos[2], u.hull / std::f32::consts::PI * 32768.0, u.hp, u.progress,
                u.queue.iter().map(|q| q.id_params()).collect::<Vec<_>>()
            );
        }
        o
    }
}

pub fn order_name(o: i32) -> &'static str {
    match o {
        CMD_MOVE => "move",
        CMD_FIGHT => "fight",
        CMD_PATROL => "patrol",
        CMD_GUARD => "guard",
        CMD_REPAIR => "repair",
        CMD_ATTACK => "attack",
        _ => "build",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v1a50's commander let its first Solar go at 711 with its torso at 166 degrees and turned at 721 to one at -54, its
    /// slots at 1 past each 15: the engine laid it at 751. Long at rest it turns from the front instead
    #[test]
    fn a_commander_turns_from_its_last_site() {
        let p = pose("armcom").expect("stance");
        let (left, want) = (2.8965523, -0.940469);
        let soon = p.ready(721, (left, 711), want, false);
        assert!(soon > 736 && soon <= 751, "{soon}");
        assert!(p.ready(721, (left, 0), want, false) < 736);
    }

    /// v1a21: BARb's commander, at rest, told at 97 to build 120 away on level ground, its middle 23 above its feet: its
    /// arm tilts to -20 + 10.8 in 4 frames, its script runs on 3 frames later, and its slow update at 105 began it. Aimed
    /// from its feet (no middle known), the 20 degrees took to 107 and it walked off at the next order (memory: 315)
    #[test]
    fn a_cob_commander_is_ready_three_frames_after_its_arm() {
        let p = pose("corcom").expect("stance");
        let down = (23.0f32).atan2(120.0);
        assert_eq!(p.ready(97, (0.0, i32::MIN / 2), (-20.0f32).to_radians() + down, false), 104);
        assert_eq!(p.ready(97, (0.0, i32::MIN / 2), (-20.0f32).to_radians(), false), 107);
    }

    /// the engine raises a wreck named past the unit limit, and ends a raise that names it bare, or one that is gone
    #[test]
    fn a_raise_that_names_a_unit_is_over_at_once() {
        let lies = |f: i32| f == 17427;
        assert!(matches!(raise_order(MAX_UNITS as i32 + 17427, lies), Order::Wreck(17427, true)));
        assert!(matches!(raise_order(17427, lies), Order::Done(CMD_RESURRECT)));
        assert!(matches!(raise_order(MAX_UNITS as i32 + 5, lies), Order::Done(CMD_RESURRECT)));
    }

    #[test]
    fn a_stopped_unit_rolls_out_its_speed() {
        assert!((rolled(1.25, 1.125, 5) - 0.125).abs() < 1e-5);
        assert_eq!(rolled(1.0, 2.0, 9), 0.0);
        let (a, b) = (rolled(1.33, 0.1, 4), rolled(1.33, 0.1, 400));
        assert!(a < b && (b - rolled(1.33, 0.1, 13)).abs() < 1e-5);
    }

    #[test]
    fn a_movers_middle_turns_with_it() {
        // v1a50's commander: 3 to 4 behind its base, turned -126.1 degrees at (1159,2502), answered (1162.1,2504.4)
        let m = turned([0.0, 23.0, -3.9], -22957.0 / 32768.0 * std::f32::consts::PI);
        assert!((m[0] - 3.1).abs() < 0.2 && (m[2] - 2.4).abs() < 0.2 && m[1] == 23.0, "{m:?}");
    }
    /// What an extractor answers it makes a second is the same however long the step its slow update falls in. Divided by
    /// the step's frames it answered 15 times too much after a step of one, and no check of the stores saw it (cso1-8)
    #[test]
    fn a_unit_makes_the_same_in_a_step_of_any_length() {
        let (slot, id, ext) = (4, 7, 2.295f32);
        for frames in 1..=40 {
            // the last frame of the step is an update of the extractor's
            let to = slot + 10 * UNIT_SLOW;
            let from = to - frames;
            let n = (from + 1..=to).filter(|f| f.rem_euclid(UNIT_SLOW) == slot).count() as f32;
            let cycle = ext * UNIT_SLOW as f32 / FPS;
            let mut fl = Flow { near: true, ..Default::default() };
            fl.make.insert(id, [0.0; 2]);
            fl.pay.ups.push((slot, id, 1.5, cycle));
            let s = Sums { ups: vec![(1.5 * n, cycle * n)], ..Default::default() };
            Play::settle(&mut fl, &s, from, to);
            assert!((fl.make[&id][0] - ext).abs() < 1e-4, "{frames} frames: {}", fl.make[&id][0]);
            assert!((fl.paid[&id] - 1.0).abs() < 1e-4, "{frames} frames paid: {}", fl.paid[&id]);
        }
    }

    /// BARb's count of its enemy teams (what the world names, less Gaia) is the engine's: one each in 1v1; in 1v2 two for
    /// the one alone and one for each of the pair, so neither of them gives its fighters away (its rule: enemies < allies /
    /// 2). The opposite: three against one still do, as in the engine
    #[test]
    fn a_hosted_barb_counts_its_enemy_teams_as_in_the_engine() {
        let counts = |ally: &[i32]| -> Vec<usize> {
            let mut last: std::collections::BTreeMap<String, String> = Default::default();
            last.insert("Map_getWidth".into(), "n64".into());
            last.insert("Map_getHeight".into(), "n64".into());
            let mut p = Play::new(Facts { last, feat_by_name: Default::default(), first_pos: Vec::new() }, ally.len(), 1);
            p.ally = ally.to_vec();
            (0..ally.len() as i32).map(|t| p.enemy_teams(t).len() - 1).collect()
        };
        assert_eq!(counts(&[0, 1]), [1, 1]);
        assert_eq!(counts(&[0, 1, 1]), [2, 1, 1]);
        let gives = |enemies: usize, allies: usize| (enemies as f32) < allies as f32 / 2.0;
        assert!(!gives(counts(&[0, 1, 1])[1], 2));
        assert!(gives(counts(&[0, 1, 1, 1])[1], 3));
    }

    /// What an allied AI told in the frame the brains run in is read in that same frame, and what a later frame tells is not
    #[test]
    fn what_an_ally_told_this_frame_is_read() {
        let mut last: std::collections::BTreeMap<String, String> = Default::default();
        last.insert("Map_getWidth".into(), "n64".into());
        last.insert("Map_getHeight".into(), "n64".into());
        let mut p = Play::new(Facts { last, feat_by_name: Default::default(), first_pos: Vec::new() }, 2, 1);
        p.ally = vec![0, 0];
        // the update of frame 11 runs with the world stepped to 10
        p.frame = 10;
        let mut told = |frame| {
            let at = crate::game::Vec3 { x: 100.0, y: 0.0, z: 100.0 };
            let lab = crate::brain::team::AllyLab { ally: 0, team: 1, frame, lab: 40, def: 1, at, wait: 0.0, making: -1, room: [0.0; 2] };
            crate::brain::team::labs_are(0, 1, frame, vec![lab]);
            p.answer_for(0, "Anv_allyLabs 0", "shared").unwrap_or_default()
        };
        assert!(told(11).starts_with("n10"));
        assert_eq!(told(12), "n0");
        crate::brain::team::forget();
    }

    /// A basic Solar and an advanced one hit for 100 at frame 0, 60 and 120 through the world's own hits: the basic one
    /// makes nothing from the first, takes half once folded, and makes its 20 again 9.5 s after the last hit. The opposite:
    /// the advanced one takes every hit whole and never stops
    #[test]
    fn a_hit_solar_shuts_and_opens_again() {
        let mut last: std::collections::BTreeMap<String, String> = Default::default();
        for (d, name, wait) in [(1, "armsolar", "deactivate_time\u{1e}techlevel\ts8\u{1e}1"), (2, "armadvsol", "techlevel\ts2")] {
            last.insert(format!("UnitDef_getName {d}"), format!("s{name}"));
            last.insert(format!("UnitDef_getCustomParams {d} 1 "), format!("s{wait}"));
            last.insert(format!("UnitDef_getHealth {d}"), "n340".into());
            last.insert(format!("UnitDef_getUpkeep {d} 1"), "n-20".into());
            last.insert(format!("UnitDef_getXSize {d}"), "n10".into());
            last.insert(format!("UnitDef_getZSize {d}"), "n10".into());
        }
        last.insert("Map_getWidth".into(), "n64".into());
        last.insert("Map_getHeight".into(), "n64".into());
        let mut p = Play::new(Facts { last, feat_by_name: Default::default(), first_pos: Vec::new() }, 2, 1);
        p.frame = 0;
        let u = [p.new_unit(0, 1, [100.0, 0.0, 100.0], 0, true, -1), p.new_unit(1, 2, [400.0, 0.0, 400.0], 0, true, -1)];
        let makes = |p: &Play| [0, 1].map(|t| p.flow(t).make[&u[t as usize]][1]);
        assert_eq!(makes(&p), [20.0, 20.0]);
        let mut took = Vec::new();
        for f in [0, 60, 120] {
            p.frame = f;
            let was = u.map(|i| p.units[&i].hp);
            p.pulse_hits.extend(u.map(|i| (i, -1, 100.0, -1)));
            p.combat();
            took.push([was[0] - p.units[&u[0]].hp, was[1] - p.units[&u[1]].hp]);
            assert_eq!(makes(&p), [0.0, 20.0], "at {f}");
        }
        assert_eq!(took, [[100.0, 100.0], [50.0, 100.0], [50.0, 100.0]]);
        // open 285 frames after the last hit, and the flows are made anew at that frame
        let back = p.units[&u[0]].lit(p.defs.get(&1).map(|d| &**d));
        assert_eq!(back, Some(405));
        p.frame = 404;
        assert_eq!(makes(&p), [0.0, 20.0]);
        p.frame = 405;
        assert_eq!(makes(&p), [20.0, 20.0]);
    }

    thread_local! { static JUNO: RefCell<Option<Play>> = const { RefCell::new(None) }; }

    /// Our own firing code against the practice world, which answers as the engine does: a Juno told to fire at a radar
    /// kills it by the order `fire_pulse` sends, and not by the D-gun's, which it doesn't take (2026-12-24: 85 shots told
    /// in 9 real games, none fired). The opposite: a commander still takes the D-gun's order at a unit
    #[test]
    fn a_juno_fires_by_an_attack_order_and_a_commander_by_the_dguns() {
        use crate::ffi::callback::SSkirmishAICallback;
        use crate::game::{Game, Vec3, CMD_MANUALFIRE};
        unsafe extern "C" fn zero(_: c_int) -> c_int { 0 }
        unsafe extern "C" fn limit(_: c_int) -> c_int { 32000 }
        unsafe extern "C" fn resource(_: c_int, _: *const std::os::raw::c_char) -> c_int { 0 }
        unsafe extern "C" fn log(_: c_int, _: *const std::os::raw::c_char) {}
        /// the engine's end of an order: the practice world's
        unsafe extern "C" fn sent(_: c_int, _: c_int, _: c_int, topic: c_int, data: *mut c_void) -> c_int {
            JUNO.with(|p| unsafe { p.borrow_mut().as_mut().expect("world").command_for(0, topic, data) })
        }
        let mut last: std::collections::BTreeMap<String, String> = Default::default();
        for (d, name, params) in [(1, "corjuno", ""), (2, "armrad", "juno_kill\ts1"), (3, "corcom", "")] {
            last.insert(format!("UnitDef_getName {d}"), format!("s{name}"));
            last.insert(format!("UnitDef_getCustomParams {d} 1 "), format!("s{params}"));
            last.insert(format!("UnitDef_getHealth {d}"), "n100".into());
            for side in ["X", "Z"] {
                last.insert(format!("UnitDef_get{side}Size {d}"), "n4".into());
            }
        }
        for (d, w, name, stock, dguns) in [(1, 11, "corjuno_juno_pulse", 1, 0), (3, 13, "corcom_disintegrator", 0, 1)] {
            last.insert(format!("UnitDef_getWeaponMounts {d}"), "n1".into());
            last.insert(format!("UnitDef_WeaponMount_getWeaponDef {d} 0"), format!("n{w}"));
            last.insert(format!("UnitDef_canManualFire {d}"), format!("n{dguns}"));
            last.insert(format!("WeaponDef_getName {w}"), format!("s{name}"));
            last.insert(format!("WeaponDef_isManualFire {w}"), "n1".into());
            last.insert(format!("WeaponDef_isStockpileable {w}"), format!("n{stock}"));
            last.insert(format!("WeaponDef_getAreaOfEffect {w}"), "n700".into());
        }
        last.insert("Map_getWidth".into(), "n64".into());
        last.insert("Map_getHeight".into(), "n64".into());
        let mut p = Play::new(Facts { last, feat_by_name: Default::default(), first_pos: Vec::new() }, 2, 1);
        let juno = p.new_unit(0, 1, [100.0, 0.0, 100.0], 0, true, -1);
        let radar = p.new_unit(1, 2, [400.0, 0.0, 400.0], 0, true, -1);
        let com = p.new_unit(0, 3, [100.0, 0.0, 400.0], 0, true, -1);
        p.pulse_ready.insert(juno, p.frame);
        JUNO.with(|w| *w.borrow_mut() = Some(p));
        let mut cb: SSkirmishAICallback = unsafe { std::mem::zeroed() };
        cb.Game_getMyTeam = Some(zero);
        cb.Game_getMyAllyTeam = Some(zero);
        cb.getResourceByName = Some(resource);
        cb.Log_log = Some(log);
        cb.Unit_getMax = Some(limit);
        cb.Engine_handleCommand = Some(sent);
        let g = Game::new(0, Box::leak(Box::new(cb)));
        g.commanded.set(true);
        let hit = || JUNO.with(|w| w.borrow().as_ref().expect("world").pulse_hits.iter().map(|h| h.0).collect::<Vec<_>>());
        let told = |u: i32| JUNO.with(|w| w.borrow().as_ref().expect("world").pending.iter().filter(|q| q.0 == u).count());
        g.custom(juno, CMD_MANUALFIRE, &[400.0, 0.0, 400.0], 0);
        g.manual_fire(juno, radar);
        assert_eq!((hit(), told(juno)), (vec![], 0), "the engine refuses a Juno the D-gun's order");
        g.manual_fire(com, radar);
        assert_eq!(told(com), 1, "a commander takes it");
        crate::brain::eyes::fire_pulse(&g, juno, Vec3::new(400.0, 0.0, 400.0));
        assert_eq!(hit(), vec![radar]);
    }
}
