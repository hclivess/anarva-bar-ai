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
//! Not modelled, so not to be judged here (README, *play*): rocks and trees (only wrecks are features), pathing
//! (straight lines; a cliff is no detour), acceleration and turning, accuracy and projectile flight (every shot hits at
//! once), terrain slope at build sites, water, air, cloak, stockpiles, the commander's D-gun, transports.
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::os::raw::{c_int, c_void};
use std::rc::Rc;

use crate::det::HashMap;
use crate::ffi::commands::*;

/// The engine's command ids as a unit's queue reads them (Recoil `Sim/Units/CommandAI/Command.h`)
const CMD_STOP: i32 = 0;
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
    /// a dropped weapon (`WeaponDef_isDropped`, a bomber's bomb): Recoil's `CBombDropper::TestTarget` takes no target
    /// in the air. Left to its category mask (NOTSUB, which fliers carry too), 30 Shadows bombed 76 of our Banshees in
    /// flight (sim gate 2026-12-11)
    pub dropped: bool,
}

/// The game's `paralyzeDeclineRate` (BAR `gamedata/modrules.lua`, 40): a unit's paralyze damage falls by its health / 40 a
/// second (Recoil `CUnit::SlowUpdate`), and a paralyzer's stun piles up to its damage time past the health
/// (`CUnit::DoDamage`: at most health x (1 + time / 40))
const PARA_DECLINE: f32 = 40.0;

#[derive(Clone, Default, Debug)]
pub struct Def {
    pub name: String,
    /// flanking (`UnitDef_FlankingBonus_*`): a tape from before 2026-12-04 has none, and a hit there is 1x
    pub flank: crate::flank::FlankDef,
    pub cost: [f32; 2],
    pub build_time: f32,
    pub build_speed: f32,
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
    pub build_dist: f32,
    pub radius: f32,
    pub wind: f32,
    pub builder: bool,
    pub mobile: bool,
    pub los: f32,
    pub radar: f32,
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
            Some(Wpn {
                def: w,
                range,
                reload: ((f.n(&format!("WeaponDef_getReload {w}")) as f32) * FPS).round().max(1.0) as i32,
                salvo: (f.n(&format!("WeaponDef_getSalvoSize {w}")) as f32).max(1.0),
                dmg: f.arr_prefix(&format!("WeaponDef_Damage_getTypes {w} 1 ")),
                proximity: {
                    let k = format!("WeaponDef_getProximityPriority {w}");
                    f.get(&k).map(|_| f.n(&k) as f32).unwrap_or(1.0)
                },
                cost_e: f.n(&format!("WeaponDef_getCost {w} 1")) as f32,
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
                dropped,
            })
        })
        .collect();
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
    Def {
        pulse_kill: params.iter().any(|p| p.0 == "juno_kill" || p.0 == "mine"),
        pulse,
        name: f.get(&format!("UnitDef_getName {d}")).and_then(|a| fields(a).first().map(|s| s[1..].to_string())).unwrap_or_default(),
        cost: [r("getCost", 0), r("getCost", 1)],
        power: {
            let k = format!("UnitDef_getPower {d}");
            f.get(&k).map(|_| f.n(&k) as f32).filter(|p| *p > 0.0).unwrap_or(r("getCost", 0) + r("getCost", 1) / 60.0)
        },
        build_time: g("getBuildTime").max(1.0),
        build_speed: g("getBuildSpeed"),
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
        armor: g("getArmorType").max(0.0) as usize,
        category: {
            let k = format!("UnitDef_getCategory {d}");
            f.get(&k).map_or(-1, |_| f.n(&k) as i32)
        },
        weapons,
        conv: param("energyconv_capacity").zip(param("energyconv_efficiency")),
        commander: params.iter().any(|p| p.0 == "iscommander"),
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
    /// reclaim a unit: the reclaimers' power over its build time takes it whole at the end, its metal cost to the
    /// reclaimer's team (BAR `modrules.lua`: `unitMethod = 1`, `unitEfficiency = 1`)
    Reclaim(i32),
    /// reclaim a wreck (true: raise it), the feature's id
    Wreck(i32, bool),
    /// reclaim (true: raise) every wreck inside the circle, the nearest to the unit first, done when none is left in it
    /// (Recoil `CBuilderCAI::ExecuteReclaim`/`ExecuteResurrect` with an area: `FindReclaimTarget` takes the nearest
    /// reclaimable feature in the circle each time one is done). Rocks and trees in it are not modelled
    Area([f32; 3], f32, bool),
    /// an order with nothing to model: done at once
    Done(i32),
}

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
            Order::Reclaim(u) => (CMD_RECLAIM, vec![*u as f64]),
            Order::Wreck(f, false) => (CMD_RECLAIM, vec![*f as f64 + MAX_UNITS]),
            Order::Wreck(f, true) => (CMD_RESURRECT, vec![*f as f64 + MAX_UNITS]),
            Order::Area(p, r, raise) => (if *raise { CMD_RESURRECT } else { CMD_RECLAIM }, [p3(p), vec![*r as f64]].concat()),
            Order::Done(c) => (*c, vec![]),
        }
    }
}

/// A walk planned whole: the line to the goal cut at each ground square (16 elmos, its speed holds within one), each leg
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
    blocked: bool,
}

impl Trip {
    /// where and how fast at frame `f`
    fn at(&self, f: i32) -> ([f32; 3], [f32; 3]) {
        let s = (f - self.from) as f32;
        let i = self.legs.partition_point(|l| l.0 < s);
        match self.legs.get(i) {
            None => (self.legs.last().map_or(self.start, |l| l.1), [0.0; 3]),
            Some(l) => {
                let (t0, p0) = if i == 0 { (0.0, self.start) } else { (self.legs[i - 1].0, self.legs[i - 1].1) };
                let k = s - t0;
                ([p0[0] + l.2[0] * k, 0.0, p0[2] + l.2[2] * k], l.2)
            }
        }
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
    pub hp: f32,
    /// 0..1 while built; the commander, spawned whole, reads 0 as in the engine
    pub progress: f32,
    pub built: bool,
    pub queue: VecDeque<Order>,
    facing: i32,
    /// a lab's unit in the making
    pub making: Option<i32>,
    reload: Vec<i32>,
    /// the side it takes hits on (`crate::flank`)
    flank: crate::flank::Flank,
    /// its set target (BAR's `CMD_UNIT_SET_TARGET`): fired at whenever in range, whatever its orders
    aim: Option<i32>,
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
    /// the next frame its orders are looked at (arrival, a square crossed, a wait over); i32::MAX: only an event wakes it
    due: i32,
    /// the nanoframe it adds build power to, and the unit it reclaims, between the frames it is looked at
    pub build_on: Option<i32>,
    reclaim_on: Option<i32>,
    /// where a lab told it to stand aside to (Recoil `CGameHelper::BuggerOff` from `CFactory::StartBuild` while the yard
    /// is blocked): walked to before its orders, which stay as they were (no command of any AI)
    aside: Option<[f32; 3]>,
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
    /// its paralyze damage at the frame `para_at`, falling by health / `PARA_DECLINE` a second from then
    para: f32,
    para_at: i32,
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
}

/// Recoil `UNIT_SLOWUPDATE_RATE`: a unit's make, upkeep, healing and its command AI's look come every 15 frames
const UNIT_SLOW: i32 = 15;
/// a store this close to empty, full or the converters' level is at it (numeric guard)
const AT: f32 = 1e-3;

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
    /// the orders given (not queued behind others), those the unit was already carrying out (the same order again) and
    /// those that cut short a different one under way (and of those, a build): querytardation shows as the second, a plan
    /// thrown away as the third and fourth
    pub orders: [u32; 4],
    /// what the converter gadget published as the team's conversion a second (`mmUse`), unset until its first pass
    pub mm_use: Option<f32>,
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
    /// the most any unit loaded can move in one frame (elmos): its speed at the ground's best factor. Bounds how soon
    /// an enemy can come into a weapon's reach or a unit's sight
    vmax: f32,
    /// the best ground factor on this map (the terrain's speed map at its most, never below 1)
    ground_best: f32,
    /// each armed unit's next frame an enemy can be in its reach: before it, it neither looks for a target nor fires
    /// (`calm_until`, set from the nearest enemy and the fastest closing speed; woken by a unit appearing near it)
    calm: HashMap<i32, i32>,
    /// per team, each enemy's next frame its sight or radar state can change; `sight_all`: look at all at the next look
    /// (a unit of the team finished or lost: its sight changed)
    sight_due: Vec<HashMap<i32, i32>>,
    sight_all: Vec<bool>,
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
    rings: HashMap<i32, std::rc::Rc<Vec<(i32, i32)>>>,
    paths: HashMap<c_int, ([f32; 3], u32)>,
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
    /// idle at 391; gate14 f=286 done, idle at 301): the brain's next order meets that late idle, as in the engine
    ending: std::collections::BTreeMap<i32, i32>,
    /// the brain's orders of this frame: an AI's command goes out as a net message and the engine applies it at a later
    /// sim frame, after the frame's slow updates (gate14 f=301: the Bot Lab ordered in the update, the builder's idle for
    /// the Solar done at 286 told the same frame); applied at the start of the sim frame after the update's own (the
    /// update of frame f comes before frame f's sim, the tape's `F f` / `E 3 f` / events), the floor of that delay. With
    /// it, the frame of the update that gave it
    pending: Vec<(i32, Order, i16, i32)>,
    /// frames an order takes on its way past that floor: the net's, measured in the game the tape came from (the brain's
    /// `[ANV-DELAY]`, the slowest order held; vs115: 28 frames, at the harness's ~60x speed, where a 1x game's net is a
    /// frame or two). Without it memory gave every order the next frame, and each building of the opening came ~1 s
    /// sooner than the real game's (vs115 against its tape: the lab 72 s in memory, 86 s real)
    pub order_delay: i32,
    /// what each team saw of each enemy at the last look (in sight, on radar): a change is an engine event
    sight: Vec<HashMap<i32, (bool, bool)>>,
}

/// BAR's sight grids' mip levels (`gamedata/modrules.lua` `los`), game facts
const LOS_MIP: u32 = 3;
const AIR_MIP: u32 = 4;
const RADAR_MIP: u32 = 2;

fn d2(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

impl Play {
    pub fn new(facts: Facts, teams: usize, seed: u64) -> Play {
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
        let mut p = Play {
            facts,
            defs: HashMap::default(),
            movers: HashMap::default(),
            vmax: 0.0,
            ground_best: 1.0,
            calm: HashMap::default(),
            sight_due: vec![HashMap::default(); teams],
            sight_all: vec![true; teams],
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
            rings: HashMap::default(),
            paths: HashMap::default(),
            next_path: 1,
            com_def,
            mid: Default::default(),
            misses: BTreeMap::new(),
            kills: Vec::new(),
            pulse_ready: BTreeMap::new(),
            pulse_hits: Vec::new(),
            dealt: BTreeMap::new(),
            truth: Vec::new(),
            draw: BTreeMap::new(),
            corpses: Vec::new(),
            wrecks: BTreeMap::new(),
            next_feat: 1,
            rez_e,
            ending: Default::default(),
            pending: Vec::new(),
            order_delay: 0,
            sight: vec![HashMap::default(); teams],
        };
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
            Some(t) if t.arrive > self.frame || t.blocked => self.defs.get(&x.def).map_or(0.0, |d| self.step_most(d)),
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
    /// free to build on: in the map and no structure on any square (a mobile unit stands aside)
    fn free(&mut self, d: i32, p: [f32; 3], facing: i32, pad: i32, except: Option<i32>) -> bool {
        // the water under it: what needs water stands in it as deep as it asks, the rest on land unless it floats
        // (self01 before this: a Shipyard, Decades and a Tidal built on All That Glitters, which has no water)
        let (mw_need, floats, geo, half) = {
            let df = self.def(d);
            (df.min_water, df.floater, df.need_geo, [df.xs as f32 * SQ / 2.0, df.zs as f32 * SQ / 2.0])
        };
        // a vent-only kind stands where its footprint holds a vent (Recoil CGameHelper::TestUnitBuildSquare: the
        // geothermal feature under it)
        if geo && !self.vents.iter().any(|v| (v[0] - p[0]).abs() <= half[0] && (v[2] - p[2]).abs() <= half[1]) {
            return false;
        }
        let h = self.elevation(p[0], p[2]);
        if (mw_need > 0.0 && h > -mw_need) || (mw_need <= 0.0 && !floats && h < 0.0) {
            return false;
        }
        let (mw, mh) = ((self.map_w / SQ) as i32, (self.map_h / SQ) as i32);
        // an extractor stacks on a weaker one centred where it is: their yardmaps interlock (`yardmap` "h cbbbbbbc
        // bsossbsb..." armmex under "h cbbbbbbc bssssssb..." armmoho, Recoil CGameHelper::TestBlock `YARDMAP_STACKABLE`
        // and TestBlockSquareForBuildOnly); refused here, every Moho order the Brain gave read `can_build=false` (sim
        // self153 f=49006-49831, `[ANV-DROP] ... armmoho`)
        let ext = self.def(d).extracts;
        let under: Option<i32> = (ext > 0.0)
            .then(|| {
                self.units
                    .values()
                    .find(|u| u.pos[0] == p[0] && u.pos[2] == p[2] && u.def != d)
                    .map(|u| (u.id, u.def))
            })
            .flatten()
            .filter(|&(_, ud)| {
                let ue = self.def(ud).extracts;
                ue > 0.0 && ue < ext
            })
            .map(|(id, _)| id);
        self.squares(d, p, facing, pad).iter().all(|&(x, z)| {
            x >= 0 && z >= 0 && x < mw && z < mh && self.occ.get(&(x, z)).is_none_or(|u| Some(*u) == except || Some(*u) == under)
        })
    }
    /// Recoil `CGameHelper::ClosestBuildPos`: the nearest place within the radius, out from the asked place by
    /// distance, where the footprint (with minDist squares round it) is free; (-1, 0, 0) when there is none
    fn closest_site(&mut self, d: i32, p: [f32; 3], radius: f32, min_dist: i32, facing: i32) -> [f32; 3] {
        // what needs water deeper than the map's deepest ground stands nowhere on it: the whole radius was tried and
        // built as offsets each call, 19.5 s for 3 Floating Converter sites on All That Glitters (self06 0:21,
        // `site@convert=19450/3`; the engine's 12 ms for the same 3, e2e003)
        let need = self.def(d).min_water;
        if need > 0.0 && self.deepest > -need {
            return [-1.0, 0.0, 0.0];
        }
        if self.def(d).need_geo {
            // the nearest free vent within the radius
            let mut vs: Vec<[f32; 3]> = self.vents.iter().copied().filter(|v| d2(v, &p) <= radius).collect();
            vs.sort_by(|a, b| d2(a, &p).partial_cmp(&d2(b, &p)).unwrap_or(std::cmp::Ordering::Equal));
            for v in vs {
                let q = self.snap(d, v, facing);
                if self.free(d, q, facing, min_dist / 2, None) {
                    return q;
                }
            }
            return [-1.0, 0.0, 0.0];
        }
        let step = SQ * 2.0;
        let k = (radius / step).ceil().min((self.map_w.max(self.map_h) / step).ceil()) as i32;
        let ring = self
            .rings
            .entry(k)
            .or_insert_with(|| {
                let mut offs: Vec<(i32, i32)> = Vec::new();
                for i in -k..=k {
                    for j in -k..=k {
                        if i * i + j * j <= k * k {
                            offs.push((i, j));
                        }
                    }
                }
                offs.sort_by_key(|&(i, j)| (i * i + j * j, j, i));
                std::rc::Rc::new(offs)
            })
            .clone();
        for &(i, j) in ring.iter().filter(|&&(i, j)| ((i * i + j * j) as f32).sqrt() * step <= radius) {
            let q = self.snap(d, [p[0] + i as f32 * step, p[1], p[2] + j as f32 * step], facing);
            if self.free(d, q, facing, min_dist / 2, None) {
                return q;
            }
        }
        [-1.0, 0.0, 0.0]
    }
    fn place(&mut self, u: i32) {
        let (d, p, f) = {
            let x = &self.units[&u];
            (x.def, x.pos, x.facing)
        };
        if self.def(d).mobile {
            return;
        }
        for s in self.squares(d, p, f, 0) {
            self.occ.insert(s, u);
        }
    }
    fn unplace(&mut self, u: i32) {
        self.occ.retain(|_, v| *v != u);
        // an extractor stacked over another one held its squares: the one beneath holds them again when it goes
        let under: Vec<i32> = self
            .units
            .values()
            .filter(|y| self.defs.get(&y.def).is_some_and(|d| !d.mobile && d.extracts > 0.0))
            .map(|y| y.id)
            .collect();
        for e in under {
            let (d, p, f) = (self.units[&e].def, self.units[&e].pos, self.units[&e].facing);
            if self.squares(d, p, f, 0).iter().all(|s| !self.occ.contains_key(s)) {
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

    fn new_unit(&mut self, team: i32, def: i32, pos: [f32; 3], facing: i32, built: bool) -> i32 {
        let id = self.next_id + team;
        self.next_id += 7;
        let df = self.rdef(def);
        self.truth.push(format!("born {} {team} {id} {} {:.0} {:.0}", self.frame, df.name, pos[0], pos[2]));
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
                hp: if built { df.health } else { (df.health * 0.0001).max(0.1) },
                progress: 0.0,
                built,
                queue: VecDeque::new(),
                facing,
                making: None,
                reload: vec![0; df.weapons.len()],
                flank: crate::flank::Flank::new(&df.flank),
                aim: None,
                spot,
                made: [0.0; 2],
                made_hist: [[0.0; 2]; 2],
                conv_use: 0.0,
                rest_from: self.frame,
                reclaimed: 0.0,
                due: if built { self.frame + 1 } else { i32::MAX },
                build_on: None,
                reclaim_on: None,
                aside: None,
                repair_on: None,
                wreck_on: None,
                stun: i32::MIN,
                para: 0.0,
                para_at: 0,
            },
        );
        self.place(id);
        self.appear(id, team, pos);
        if built {
            self.sight_all[team as usize] = true;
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
    /// start it was given. Unmodelled still: a mobile unit's offset other than the commander's (none on the tape to
    /// read it from), and its turn with the unit's heading (the world keeps none)
    fn learn_mids(&mut self, com: i32, start: [f32; 3]) {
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
            let c = self.new_unit(t, d, p, 0, true);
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
            let flows: Vec<Flow> = (0..self.teams.len() as i32).map(|t| self.flow(t)).collect();
            let next = self.due_with(&flows).min(to);
            self.integrate(next - self.frame, &flows);
            self.frame = next;
            self.discrete();
        }
    }

    /// one sim frame (the old driver's call)
    pub fn step(&mut self) {
        let to = self.frame + 1;
        self.advance_to(to);
    }

    /// the next frame the world has something to do or tell
    pub fn due(&mut self) -> i32 {
        let flows: Vec<Flow> = (0..self.teams.len() as i32).map(|t| self.flow(t)).collect();
        self.due_with(&flows)
    }

    pub fn due_why(&mut self) -> &'static str {
        let flows: Vec<Flow> = (0..self.teams.len() as i32).map(|t| self.flow(t)).collect();
        let d = self.due_with(&flows);
        let g = self.frame;
        if self.pending.iter().any(|p| p.3 + 1 == d) { return "pending"; }
        if self.units.values().any(|x| x.due == d) {
            let x = self.units.values().find(|x| x.due == d).unwrap();
            return match x.queue.front() { Some(Order::Move(_)) => "unit-move", Some(Order::Fight(_)) => "unit-fight", Some(Order::Patrol(_)) => "unit-patrol", Some(Order::Attack(_)) => "unit-attack", Some(Order::Build{..}) => "unit-build", Some(Order::Guard(_)) => "unit-guard", Some(Order::Repair(_)) => "unit-repair", Some(Order::Reclaim(_)) => "unit-reclaim", _ => "unit-other" };
        }
        for x in self.units.values() {
            if x.built && self.defs.get(&x.def).is_some_and(|df| !df.weapons.is_empty()) {
                let c = self.calm.get(&x.id).copied().unwrap_or(i32::MIN);
                let v = if c > g { c } else { x.reload.iter().copied().min().unwrap_or(g + 1) };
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
            d = d.min(p.3 + 1);
        }
        // each nanoframe's and reclaimed unit's rate, summed over the units on it: one pass
        let mut build: HashMap<i32, f32> = HashMap::default();
        let mut recl: HashMap<i32, f32> = HashMap::default();
        // each wreck's share a frame: reclaimed (left falling) and raised (raised rising), summed over its workers
        let mut wrk: HashMap<(i32, bool), f32> = HashMap::default();
        for x in self.units.values() {
            d = d.min(x.due);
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
                d = d.min(if c > g { c } else { x.reload.iter().copied().min().unwrap_or(g + 1) });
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
        // a store at empty, full or the converters' level
        for (t, fl) in flows.iter().enumerate() {
            let sto = self.storage_of(t as i32);
            let cur = self.teams[t].cur;
            for r in 0..2 {
                let net = fl.inc[r] - fl.used[r];
                let mut cross = |k: f32| d = d.min(g + k.ceil().max(1.0) as i32);
                if net < 0.0 && cur[r] > AT {
                    cross(cur[r] / -net);
                }
                if net > 0.0 && cur[r] < sto[r] - AT {
                    cross((sto[r] - cur[r]) / net);
                }
                if r == 1 && fl.level > 0.0 {
                    if net < 0.0 && cur[1] > fl.level + AT {
                        cross((cur[1] - fl.level) / -net);
                    }
                    if net > 0.0 && cur[1] < fl.level - AT {
                        cross((fl.level - cur[1]) / net);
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
    /// build time. With the stores above empty all is paid; at an empty store, energy or metal, the income is shared in
    /// the engine's rounds of whole steps (`cycle_paid`: the engine steps its units in creation order, `activeUnits`, a
    /// whole step or none, the income coming in at the slow updates). The converters (BAR `game_energy_conversion.lua`) take the energy
    /// above the team's `mmLevel` at their capacity, and at the level what is left over
    fn flow(&self, t: i32) -> Flow {
        let mut fl = Flow::default();
        let sto = self.storage_of(t);
        let cur = self.teams[t as usize].cur;
        fl.level = sto[1] * self.mm_level;
        let mut base = [0.0f32; 2];
        // (id, energy need a frame, metal it extracts a frame when paid)
        let mut upkeep: Vec<(i32, f32, f32)> = Vec::new();
        // (id, metal and energy need a frame)
        let mut builders: Vec<(i32, [f32; 2])> = Vec::new();
        // (id, energy capacity a second, efficiency)
        let mut convs: Vec<(i32, f32, f32)> = Vec::new();
        for x in self.units.values().filter(|x| x.team == t) {
            let Some(df) = self.defs.get(&x.def) else { continue };
            if x.built && self.frame >= x.stun {
                let mut m = [df.make[0], df.make[1]];
                if df.upkeep[1] < 0.0 {
                    m[1] -= df.upkeep[1];
                }
                if df.wind > 0.0 {
                    m[1] += self.wind_now.min(df.wind);
                }
                base[0] += m[0];
                base[1] += m[1];
                fl.make.insert(x.id, m);
                if df.upkeep[1] > 0.0 {
                    upkeep.push((x.id, df.upkeep[1] / FPS, df.extracts * x.spot / FPS));
                } else if df.extracts > 0.0 {
                    let e = fl.make.get_mut(&x.id).expect("made");
                    e[0] += df.extracts * x.spot;
                    base[0] += df.extracts * x.spot;
                }
                if let Some((c, eff)) = df.conv {
                    convs.push((x.id, c, eff));
                }
            }
            if let Some(f) = x.build_on.and_then(|f| self.units.get(&f)).filter(|f| !f.built) {
                if let Some(fd) = self.defs.get(&f.def) {
                    let share = df.build_speed / fd.build_time.max(f32::EPSILON) / FPS;
                    builders.push((x.id, [fd.cost[0] * share, fd.cost[1] * share]));
                }
            }
            // a raise is the builder's own step, as a build is (Recoil `CBuilder::Update`, resurrect: `UseEnergy` of the
            // unit's energy x the factor x the step): in the team's use and pull, and cut with the youngest builders' jobs.
            // Paid from the store beside the books, the raises emptied it unseen: rez06 22:00, the forecast at 6,488
            // energy 30 s on against 0 in the game, 34,603 metal thrown away while energy stood at 0
            if let Some(ud) = x.wreck_on.filter(|w| w.1).and_then(|w| self.wrecks.get(&w.0)).and_then(|wr| self.defs.get(&wr.udef)) {
                let share = df.rez_speed / ud.build_time.max(f32::EPSILON) / FPS;
                builders.push((x.id, [0.0, ud.cost[1] * self.rez_e * share]));
            }
        }
        let inc_e = base[1] / FPS;
        // energy: upkeep and builders, by age
        let mut need_e: Vec<(i32, f32)> = upkeep.iter().map(|u| (u.0, u.1)).chain(builders.iter().map(|b| (b.0, b.1[1]))).collect();
        need_e.sort_by_key(|n| n.0);
        let dem_e: f32 = need_e.iter().map(|n| n.1).sum();
        let mut fe: HashMap<i32, f32> = HashMap::default();
        // the cycle is played as soon as the store cannot pay one frame's shortfall, with what is in it (`have = cur`):
        // only at a store of nothing, the cycle's leftover (a tenth of an energy) paid every builder its whole step the
        // next frame, the store was held at 0 from below and the cycle came back the frame after, energy made from nothing
        // (v1a42's twin 0:30-0:45, the commander on an extractor and the Vehicle Plant on a Construction Vehicle at
        // an income of 30: 39.2 energy and 3.4 metal a second used, the game 28.7-31.1 and 2.5-2.7; the extractor
        // done 0:45 in memory, 0:56 in the game)
        // - and so is a metal store that cannot pay one frame's shortfall: the engine's step is one check of both inputs
        // (`CUnit::AddBuildPower`, `HaveResources`), so metal short is shared in the same rounds. Paid instead to the
        // oldest first, each its share of the metal and its energy at that share, the oldest jobs' energy ran on: the
        // Advanced Solars' and the Experimental Gantry's builders drew 3,391 energy a second on 188 metal (an energy
        // per metal of 18 against 12 for all the jobs), where the forecast's rounds drew 2,230; energy 4,751 -> 10 in 3 s
        // and the stall stop at 19:38 (sim rd15b f=35250-35341; rd12c 19:25, rd15a 18:33 alike). The game shares it so:
        // with metal at 0 and energy full, v1a51 1:00-2:00 paid 0.34 of the metal pulled and 0.35 of the energy, 0.73
        // and 0.75, 0.38 and 0.40 (`[ANV-SIM] use=` against `pull=`), one pace for both. The converters' metal is
        // not in the cycle's make: it is added after, from the energy the cycle leaves
        let inc_m0 = base[0] / FPS + upkeep.iter().map(|u| u.2).sum::<f32>();
        let dem_m0: f32 = builders.iter().map(|b| b.1[0]).sum();
        let cycled = (dem_e > inc_e && cur[1] <= AT.max(dem_e - inc_e)) || (dem_m0 > inc_m0 && cur[0] <= AT.max(dem_m0 - inc_m0));
        if cycled {
            fe = self.cycle_paid(t, cur, &fl.make, &upkeep, &builders);
        } else {
            for &(id, _) in &need_e {
                fe.insert(id, 1.0);
            }
        }
        let paid_up: f32 = upkeep.iter().map(|u| u.1 * fe[&u.0]).sum();
        // metal: base, extraction paid, and the builders' metal at their energy share
        let mut inc_m = base[0] / FPS;
        for &(id, _, ext) in &upkeep {
            let k = fe[&id];
            inc_m += ext * k;
            if let Some(m) = fl.make.get_mut(&id) {
                m[0] += ext * FPS * k;
            }
        }
        // converters, the best first
        convs.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        let cap: f32 = convs.iter().map(|c| c.1).sum::<f32>() / FPS;
        let paid_b_e0: f32 = builders.iter().map(|b| b.1[1] * fe[&b.0]).sum();
        let surplus = inc_e - paid_up - paid_b_e0;
        let conv = if cap <= 0.0 {
            0.0
        } else if cur[1] > fl.level + AT {
            cap
        } else if cur[1] >= fl.level - AT {
            surplus.clamp(0.0, cap)
        } else {
            0.0
        };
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
        let mut need_m: Vec<(i32, f32)> = builders.iter().map(|b| (b.0, b.1[0] * fe[&b.0])).collect();
        need_m.sort_by_key(|n| n.0);
        let dem_m: f32 = need_m.iter().map(|n| n.1).sum();
        let mut fm: HashMap<i32, f32> = HashMap::default();
        // (the cycle paid the builders' metal steps too)
        if !cycled && cur[0] <= AT && dem_m > inc_m {
            let mut left = inc_m;
            for &(id, n) in &need_m {
                let k = if n > 0.0 { (left / n).clamp(0.0, 1.0) } else { 1.0 };
                left -= n * k;
                fm.insert(id, k);
            }
        }
        let mut used = [0.0f32, paid_up + conv];
        let mut pull = [0.0f32, upkeep.iter().map(|u| u.1).sum::<f32>() + cap.min(conv.max(0.0))];
        for &(id, n) in &builders {
            let k = fe[&id] * fm.get(&id).copied().unwrap_or(1.0);
            used[0] += n[0] * k;
            used[1] += n[1] * k;
            pull[0] += n[0];
            pull[1] += n[1];
            fl.paid.insert(id, k);
        }
        for &(id, _, _) in &upkeep {
            fl.paid.insert(id, fe[&id]);
        }
        fl.inc = [inc_m, inc_e];
        fl.used = used;
        fl.pull = pull;
        fl
    }

    /// At an empty energy store, who is paid follows the engine's order within one slow-update cycle, played through:
    /// Recoil `CUnitHandler::SlowUpdateUnits` slow-updates `activeUnits.size() / 15 + 1` units a frame in creation order
    /// from the cycle's frame 0, and `CUnit::SlowUpdate` adds a unit's make for half a second and pays its upkeep for
    /// half a second, all or none (an extractor unpaid extracts nothing); every frame each builder then draws its step,
    /// all or none (`CUnit::AddBuildPower`). The income comes in chunks at its producers' slots, so an extractor whose
    /// slot falls before the builders have drawn the chunk away is paid. Read as the oldest first over a smooth income,
    /// the lab (older) took it all and seven extractors made nothing for four minutes (sim t2g: 2.0 metal a second
    /// 2:00-4:00, store empty). Returns each payer's share of its need over the cycle (builders: steps paid / 15).
    fn cycle_paid(
        &self,
        t: i32,
        cur: [f32; 2],
        make: &HashMap<i32, [f32; 2]>,
        upkeep: &[(i32, f32, f32)],
        builders: &[(i32, [f32; 2])],
    ) -> HashMap<i32, f32> {
        let sto = self.storage_of(t);
        let per = self.units.len() / UNIT_SLOW as usize + 1;
        // the team's units with their slot in the cycle, in creation order (`units` iterates by id, ids rise with creation)
        let slot: Vec<(i32, i32)> = self
            .units
            .keys()
            .enumerate()
            .filter(|(_, id)| self.units[id].team == t)
            .map(|(i, &id)| (id, (i / per) as i32))
            .collect();
        let half = UNIT_SLOW as f32 / FPS;
        let mut have = cur;
        let mut paid: HashMap<i32, f32> = HashMap::default();
        let mut steps: HashMap<i32, f32> = HashMap::default();
        for k in 0..UNIT_SLOW {
            for &(id, _) in slot.iter().filter(|s| s.1 == k) {
                if let Some(m) = make.get(&id) {
                    // the make before it is paid for: an extractor's metal is added below, only when its upkeep is paid
                    let ext = upkeep.iter().find(|u| u.0 == id).map_or(0.0, |u| u.2 * FPS);
                    have[0] += (m[0] - ext).max(0.0) * half;
                    have[1] += m[1] * half;
                }
                if let Some(&(_, need, ext)) = upkeep.iter().find(|u| u.0 == id) {
                    let n = need * UNIT_SLOW as f32;
                    if have[1] >= n {
                        have[1] -= n;
                        have[0] += ext * UNIT_SLOW as f32;
                        paid.insert(id, 1.0);
                    } else {
                        paid.insert(id, 0.0);
                    }
                }
                have[0] = have[0].min(sto[0]);
                have[1] = have[1].min(sto[1]);
            }
            for &(id, n) in builders {
                if have[0] >= n[0] && have[1] >= n[1] {
                    have[0] -= n[0];
                    have[1] -= n[1];
                    *steps.entry(id).or_default() += 1.0;
                }
            }
        }
        for &(id, _) in builders {
            paid.insert(id, steps.get(&id).copied().unwrap_or(0.0) / UNIT_SLOW as f32);
        }
        paid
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
            let level = fl.level;
            let tm = &mut self.teams[t];
            for r in 0..2 {
                let was = tm.cur[r];
                let mut c = was + (fl.inc[r] - fl.used[r]) * k;
                // a crossing is an event: the step ends on it
                if r == 1 && level > 0.0 && (was - level) * (c - level) < 0.0 {
                    c = level;
                }
                if c > sto[r] {
                    tm.waste[r] += c - sto[r];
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
                for r in 0..2 {
                    let c = tm.cur[r] + x.res[r] * step;
                    tm.waste[r] += (c - sto[r]).max(0.0);
                    tm.cur[r] = c.min(sto[r]);
                }
                self.wrecks.get_mut(&w).expect("wreck").left -= step;
            }
        }
        // movement, and each unit's slow updates in the step (healing, the flank's swing, the make it answers)
        let (mw, mh) = (self.map_w, self.map_h);
        let ids: Vec<i32> = self.units.keys().copied().collect();
        for u in ids {
            let (moved, d, team, built) = {
                let x = &self.units[&u];
                (x.trip.as_ref().map(|t| t.at(f0 + dt)), x.def, x.team, x.built)
            };
            if let Some((p, v)) = moved {
                let (nx, nz) = (p[0].clamp(0.0, mw), p[2].clamp(0.0, mh));
                let y = self.elevation(nx, nz);
                let x = self.units.get_mut(&u).expect("u");
                x.pos = [nx, y, nz];
                x.vel = v;
            }
            let n = (f0 + dt + u).div_euclid(UNIT_SLOW) - (f0 + u).div_euclid(UNIT_SLOW);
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
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending).into_iter().partition(|p| p.3 < f);
        self.pending = later;
        for (u, o, opt, _) in now {
            self.apply(u, o, opt);
        }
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
            self.sight_events();
        }
        if f % FPS as i32 == 0 {
            // where the armed mobile units stand, each second, as the deep capture samples a real game (`d_pos`)
            let at: Vec<String> = self
                .units
                .values()
                .filter(|u| u.built && self.defs.get(&u.def).is_some_and(|d| !d.weapons.is_empty() && d.speed > 0.0 && d.build_speed <= 0.0))
                .map(|u| format!("pos {} {} {} {} {:.0} {:.0}", f, u.team, u.id, self.defs[&u.def].name, u.pos[0], u.pos[2]))
                .collect();
            self.truth.extend(at);
            // the engine's figures are written by its team update (`CTeam::ResetResourceState`), none of which has run at
            // the start: its income at f=1 is 0 (chk208: `eFree=0.6`, the store's 1000 over the 1641 s horizon and no
            // income), so the first second's frames go into the next one's figures
            for t in self.teams.iter_mut().filter(|_| f > 0) {
                if t.acc_s > 0.0 {
                    let per = |a: [f32; 2]| a.map(|x| x * FPS / t.acc_s);
                    t.income = per(t.acc[0]);
                    t.usage = per(t.acc[1]);
                    t.pull = per(t.acc[2]);
                }
                t.acc = [[0.0; 2]; 3];
                t.acc_s = 0.0;
            }
        }
    }

    /// a nanoframe done: built, told, its builders' orders ended (`done_building`) and those on it looked at
    fn finish(&mut self, f: i32) {
        let df = {
            let d = self.units[&f].def;
            self.rdef(d)
        };
        let frame = self.frame;
        let x = self.units.get_mut(&f).expect("frame");
        x.built = true;
        x.progress = 1.0;
        x.hp = df.health;
        x.due = frame + 1;
        let (xt, xp) = (x.team, x.pos);
        self.sight_all[xt as usize] = true;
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
                self.sight_all[et as usize] = true;
                self.ev(et, vec![10.0, e as f64, -1.0]);
                self.lost(e);
            }
        }
        self.done_building(f);
        // the lab or a helper on it looks at its order now
        let on: Vec<i32> = self.units.values().filter(|b| b.build_on == Some(f)).map(|b| b.id).collect();
        for b in on {
            let x = self.units.get_mut(&b).expect("b");
            x.build_on = None;
            x.due = x.due.min(frame);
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
        self.sight_all[et as usize] = true;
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
        let on: Vec<i32> = self
            .units
            .values()
            .filter(|y| y.wreck_on.is_some_and(|o| o.0 == w) || matches!(y.queue.front(), Some(Order::Wreck(f, _)) if *f == w))
            .map(|y| y.id)
            .collect();
        if raised {
            if let Some(&b) = on.iter().find(|b| self.units.get(b).is_some_and(|y| y.wreck_on == Some((w, true)))) {
                let t = self.units[&b].team;
                let nu = self.new_unit(t, x.udef, x.pos, 0, false);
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

    /// `e` is gone: those working on it or ordered at it look at their orders the next frame
    fn lost(&mut self, e: i32) {
        let frame = self.frame;
        for x in self.units.values_mut() {
            let at = x.build_on == Some(e)
                || x.reclaim_on == Some(e)
                || x.repair_on == Some(e)
                || matches!(x.queue.front(), Some(Order::Attack(r) | Order::Guard(r) | Order::Repair(r) | Order::Reclaim(r)) if *r == e);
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
    fn pop(&mut self, u: i32) {
        let Some(x) = self.units.get_mut(&u) else { return };
        x.queue.pop_front();
        x.vel = [0.0; 3];
        x.trip = None;
        x.build_on = None;
        x.reclaim_on = None;
        x.repair_on = None;
        x.wreck_on = None;
        x.due = x.due.min(self.frame + 1);
        let (t, empty) = (x.team, x.queue.is_empty());
        self.ev(t, vec![22.0, u as f64]);
        if empty {
            self.ev(t, vec![7.0, u as f64]);
        }
    }

    fn halt(&mut self, u: i32) {
        if let Some(x) = self.units.get_mut(&u) {
            x.vel = [0.0; 3];
            x.trip = None;
        }
    }

    /// Toward p at the def's speed on the ground it crosses, planned whole at the order (`Trip`) and looked at again at
    /// the arrival. True when there (within `reach`)
    fn walk(&mut self, u: i32, p: [f32; 3], reach: f32) -> bool {
        let f = self.frame;
        let p = [p[0].clamp(0.0, self.map_w), p[1], p[2].clamp(0.0, self.map_h)];
        let (pos, d, same) = {
            let x = &self.units[&u];
            let same = x.trip.as_ref().filter(|t| t.to == p && t.reach == reach).map(|t| (t.arrive, t.blocked));
            (x.pos, x.def, same)
        };
        if let Some((arrive, blocked)) = same {
            if blocked {
                return false;
            }
            if f >= arrive {
                self.halt(u);
                return true;
            }
            self.wake_by(u, arrive);
            return false;
        }
        let speed = self.def(d).speed / FPS;
        let sp0 = speed * self.ground_speed(d, pos, p);
        let dist = d2(&pos, &p);
        // within one step of reach is there: the step left would be lost to rounding (self01: 178.0006 from a site
        // reached at 178, a step of 0.0006 a frame that never landed, the commander stood still for 9 minutes)
        if dist <= reach + sp0 {
            self.halt(u);
            return true;
        }
        let (ux, uz) = ((p[0] - pos[0]) / dist, (p[2] - pos[2]) / dist);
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
        // frame by frame as the engine steps it: each frame's step at the speed of the square it starts in, and there
        // once within one step of reach. Whole frames in each square, so a leg ends where a frame starts
        let (mut cur, mut left, mut t) = (pos, dist - reach, 0i32);
        let mut legs = Vec::new();
        let mut blocked = false;
        loop {
            let sp = speed * self.ground_speed(d, cur, p);
            if left <= sp {
                break;
            }
            if sp <= 0.0 {
                blocked = true;
                break;
            }
            // the first frame that starts past the square's edge, and the first within a step of reach
            let past = (edge(cur[0], ux).min(edge(cur[2], uz)) / sp).floor().min(1e7) as i32 + 1;
            let stop = ((left - sp) / sp).ceil().max(1.0).min(1e7) as i32;
            let n = past.min(stop);
            let go = n as f32 * sp;
            cur = [cur[0] + ux * go, 0.0, cur[2] + uz * go];
            left -= go;
            t += n;
            legs.push((t as f32, cur, [ux * sp, 0.0, uz * sp]));
            if n == stop {
                break;
            }
        }
        let arrive = f + t.max(1);
        let x = self.units.get_mut(&u).expect("u");
        x.vel = legs.first().map_or([0.0; 3], |l| l.2);
        x.trip = Some(Trip { to: p, reach, from: f, start: pos, legs, arrive, blocked });
        if !blocked {
            x.due = x.due.min(arrive);
        }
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
            (x.team, x.def, x.built, x.queue.front().cloned(), x.pos)
        };
        if !built {
            return;
        }
        let stun = self.units[&u].stun;
        if f < stun {
            self.wake_by(u, stun);
            return;
        }
        if let Some(&fin) = self.ending.get(&u) {
            // its build order ends at its own slow update, never the one in the frame after the finish (v1a42, 40 of the
            // commander's builds: the idle 2 to 16 frames after the building's finish, none at 1; the Vehicle Plant done
            // at 675 with the slow update at 676, idle at 691)
            let r = (f + u).rem_euclid(UNIT_SLOW);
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
            if !self.walk(u, a, SQ) {
                return;
            }
            self.units.get_mut(&u).expect("u").aside = None;
        }
        let Some(o) = head else { return };
        let df = self.rdef(d);
        match o {
            Order::Done(_) => self.pop(u),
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
            Order::Move(p) => {
                if self.walk(u, p, SQ) {
                    self.pop(u);
                }
            }
            Order::Fight(p) | Order::Patrol(p) => {
                if self.target_in_range(u).is_some() {
                    // it stands and fights; its command AI looks again at its slow update
                    self.halt(u);
                    self.wake_by(u, f + UNIT_SLOW);
                    return;
                }
                if self.walk(u, p, SQ) && matches!(o, Order::Fight(_)) {
                    self.pop(u);
                    return;
                }
                // an enemy can come into reach when its calm ends
                let c = self.calm.get(&u).copied().unwrap_or(f + 1);
                self.wake_by(u, c.max(f + 1));
            }
            Order::Attack(e) => {
                let Some(ep) = self.units.get(&e).map(|x| x.pos) else {
                    self.pop(u);
                    return;
                };
                let r = df.weapons.iter().map(|w| w.range).fold(0.0, f32::max);
                self.walk(u, ep, r * 0.9);
                // the target moves: looked at again with the command AI's slow update
                self.wake_by(u, f + UNIT_SLOW);
            }
            Order::Build { def, pos: site, facing } => {
                if !df.mobile {
                    let fr = match self.units[&u].making {
                        Some(x) if self.units.contains_key(&x) => x,
                        _ => {
                            // the engine's lab begins nothing while the one square at its build point holds another
                            // object (Recoil `CFactory::StartBuild`: `GroundBlocked(buildPos, this)`, the square under the
                            // build piece, which sits in the yard's middle): looked at again at the lab's next slow update.
                            // A unit blocks the squares of its own footprint. The whole plant's footprint was tested before,
                            // and that held the hosted BARb's Bot Lab at every slow update from 5:00 to 12:00 (sim vb42e on the
                            // v1a42 tape: `[ORD-YARD]` 120 a minute, its army 480 metal at 12:00 against the real BARb's
                            // 4,565). A builder working from the build square still holds it (v1a41, the Vehicle Plant
                            // 8:32-13:35)
                            let (sx, sz) = ((pos[0] / SQ).floor() * SQ + SQ / 2.0, (pos[2] / SQ).floor() * SQ + SQ / 2.0);
                            let stood: Vec<i32> = self.units.values().filter(|y| {
                                y.id != u && y.built && self.defs.get(&y.def).is_some_and(|yd| {
                                    let (ys, yz) = if y.facing % 2 == 1 { (yd.zs, yd.xs) } else { (yd.xs, yd.zs) };
                                    yd.mobile && !yd.flies
                                        && (y.pos[0] - sx).abs() < (ys as f32 + 1.0) * SQ / 2.0
                                        && (y.pos[2] - sz).abs() < (yz as f32 + 1.0) * SQ / 2.0
                                })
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
                                for y in stood.iter().copied().filter(|y| self.units[y].team == t).collect::<Vec<_>>() {
                                    let yp = self.units[&y].pos;
                                    let (dx, dz) = (yp[0] - pos[0], yp[2] - pos[2]);
                                    // out along its line from the yard's middle, past the box's edge by a square; from the
                                    // middle itself, out of the yard's front as its units leave
                                    let (ux, uz) = if dx.abs() + dz.abs() < 1.0 { (0.0, 1.0) } else { let l = (dx * dx + dz * dz).sqrt(); (dx / l, dz / l) };
                                    let k = (if ux.abs() > 1e-3 { hx / ux.abs() } else { f32::INFINITY }).min(if uz.abs() > 1e-3 { hz / uz.abs() } else { f32::INFINITY }) + SQ;
                                    let a = [(pos[0] + ux * k).clamp(0.0, self.map_w), 0.0, (pos[2] + uz * k).clamp(0.0, self.map_h)];
                                    let a = [a[0], self.elevation(a[0], a[2]), a[2]];
                                    let x = self.units.get_mut(&y).expect("stood");
                                    x.aside = Some(a);
                                    x.build_on = None;
                                    x.due = x.due.min(f + 1);
                                }
                                if self.orders_log {
                                    eprintln!("[ORD-YARD] f={f} t={t} lab={u} def={}", self.def(def).name);
                                    for y in self.units.values().filter(|y| y.id != u && y.team == t && y.built && (y.pos[0] - pos[0]).abs() <= hx && (y.pos[2] - pos[2]).abs() <= hz) {
                                        eprintln!("[ORD-YARD-UNIT] f={f} t={t} lab={u} unit={} def={} head={:?} aside={:?}", y.id, self.defs.get(&y.def).map_or("?", |d| d.name.as_str()), y.queue.front().map(|o| o.id_params()), y.aside);
                                    }
                                }
                                self.wake_by(u, f + UNIT_SLOW);
                                return;
                            }
                            let x = self.new_unit(t, def, pos, 0, false);
                            self.units.get_mut(&u).expect("lab").making = Some(x);
                            self.ev(t, vec![5.0, x as f64, u as f64]);
                            x
                        }
                    };
                    if self.units.get(&fr).is_some_and(|x| x.built) {
                        let (_, zs) = self.foot(d, self.units[&u].facing);
                        let out = [pos[0], 0.0, (pos[2] + zs as f32 * SQ / 2.0 + SQ * 2.0).min(self.map_h)];
                        let out = [out[0], self.elevation(out[0], out[2]), out[2]];
                        // born on the pad, the engine's move out its one order (`CFactory::AssignBuildeeOrders`): an order
                        // of ours without shift takes its place
                        let pad = [pos[0], self.elevation(pos[0], pos[2]), pos[2]];
                        let nu = self.units.get_mut(&fr).expect("made");
                        nu.pos = pad;
                        nu.queue.push_back(Order::Move(out));
                        nu.due = nu.due.min(f);
                        self.appear(fr, t, pad);
                        self.units.get_mut(&u).expect("lab").making = None;
                        self.ev(t, vec![7.0, fr as f64]);
                        self.pop(u);
                    } else {
                        self.start_build(u, fr);
                    }
                    return;
                }
                let r = df.build_dist + self.def(def).radius;
                if !self.walk(u, site, r) {
                    return;
                }
                // in reach, its command AI begins the build at its own slow update (Recoil `CBuilderCAI::ExecuteBuildCmd`
                // runs in `SlowUpdate`): v1a42, the commander's first seven frames were born at 106, 796, 1726, 2011, 2311,
                // 2985 and 3705, each on its slot of 15; begun the frame it arrived, the Vehicle Plant stood 16 frames early
                // in memory and every whole-second decision after it 30
                let slot = (f + u).rem_euclid(UNIT_SLOW);
                if slot != 0 && self.units[&u].build_on.is_none() {
                    self.wake_by(u, f + UNIT_SLOW - slot);
                    return;
                }
                let sq = self.squares(def, site, facing, 0);
                let there = sq.first().and_then(|s| self.occ.get(s).copied());
                let fr = match there {
                    Some(x) if self.units.get(&x).is_some_and(|y| y.team == t && y.def == def && !y.built) => x,
                    _ => {
                        if !self.free(def, site, facing, 0, None) {
                            // the engine refuses a build on taken ground (`CBuilderCAI` drops the order): logged under
                            // `ANV_ORDERS`, as every refused order of a hosted AI is otherwise unseen
                            if self.orders_log {
                                eprintln!("[ORD-REFUSED] f={f} t={t} u={u} def={} site={site:?} facing={facing}", self.def(def).name);
                            }
                            self.pop(u);
                            return;
                        }
                        let x = self.new_unit(t, def, site, facing, false);
                        self.ev(t, vec![5.0, x as f64, u as f64]);
                        x
                    }
                };
                self.start_build(u, fr);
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
                            self.squares(bd, s, bf, 0).first().and_then(|q| self.occ.get(q).copied())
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
                            self.start_build(u, j);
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
                        } else {
                            self.walk(u, gx.pos, reach);
                            // what it guards takes up a job: seen at its command AI's slow update
                            self.wake_by(u, f + UNIT_SLOW);
                        }
                    }
                }
            }
        }
    }

    /// a builder set on a nanoframe: the engine's builder steps it in the frame it reaches it (Recoil `CBuilder::Update`
    /// after the command AI's start), so that frame's step is paid here, whole or not at all as each step is; the frames
    /// after are the flow's (`integrate`)
    fn start_build(&mut self, u: i32, fr: i32) {
        let Some(x) = self.units.get(&u) else { return };
        if x.build_on == Some(fr) {
            return;
        }
        let (t, bp) = (x.team as usize, self.defs.get(&x.def).map_or(0.0, |d| d.build_speed));
        self.units.get_mut(&u).expect("u").build_on = Some(fr);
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

    fn sight_events(&mut self) {
        let f = self.frame;
        for t in 0..self.teams.len() as i32 {
            let all = std::mem::replace(&mut self.sight_all[t as usize], false);
            let viewers: Vec<([f32; 3], f32, f32)> = self
                .units
                .values()
                .filter(|x| x.team == t && x.built)
                .filter_map(|x| self.defs.get(&x.def).map(|d| (x.pos, d.los, d.radar)))
                .collect();
            let enemies: Vec<(i32, [f32; 3], f32)> = self
                .units
                .values()
                .filter(|e| self.foe(e.team, t))
                .filter(|e| all || self.sight_due[t as usize].get(&e.id).is_none_or(|&d| d <= f))
                .map(|e| (e.id, e.pos, self.defs.get(&e.def).map_or(self.vmax, |d| self.step_most(d))))
                .collect();
            let mut evs = Vec::new();
            for (id, p, ve) in enemies {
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
            if dist <= df.los {
                los = true;
                break;
            }
            if dist <= df.radar {
                radar = true;
            }
        }
        (los, los || radar)
    }

    /// The engine's value of a target for a weapon at `from`, least taken first (CGameHelper::GenerateWeaponTargets):
    /// `(dist * proximityPriority + range * 0.4 + 100) * (its damage a second + target hp) / (damage on target * power)`.
    /// Read as the nearest, two Banishers razing our base were never on the commander (gate03 f=44940). Not here: the
    /// engine keeps a target up to 65 frames between picks, a bad-target category, Lua target weights, the angle faced
    /// whether mount `w` may fire on `e` at all: its target categories share a bit with `e`'s (Recoil
    /// `CWeapon::TestTarget`, `onlyTargetCategory`), so a ground gun never shoots a flier nor an anti-air missile a Pawn
    fn can_hit(&self, w: &Wpn, e: &Unit) -> bool {
        self.defs.get(&e.def).is_some_and(|d| w.only & d.category != 0 && !(w.dropped && d.flies))
    }

    fn pick_value(&self, w: &Wpn, from: &[f32; 3], e: &Unit) -> f32 {
        // every unit's def is loaded when it is made
        let Some(ed) = self.defs.get(&e.def) else { return f32::INFINITY };
        let sec = w.dmg.first().copied().unwrap_or(0.0) as f32 * w.salvo * FPS / w.reload.max(1) as f32;
        let dmg = (w.dmg.get(ed.armor).or(w.dmg.first()).copied().unwrap_or(0.0) as f32).max(0.0001);
        (d2(&e.pos, from) * w.proximity + w.range * 0.4 + 100.0) * (sec + e.hp) / (dmg * ed.power.max(f32::EPSILON))
    }

    fn target_in_range(&self, u: i32) -> Option<i32> {
        if self.calm.get(&u).is_some_and(|&c| c > self.frame) {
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
                self.foe(e.team, x.team) && df.weapons.iter().any(|w| d2(&e.pos, &x.pos) <= w.range && self.can_hit(w, e))
            })
            .min_by(|a, b| d2(&a.pos, &x.pos).total_cmp(&d2(&b.pos, &x.pos)).then(a.id.cmp(&b.id)))
            .map(|e| e.id)
    }

    fn combat(&mut self) {
        let f = self.frame;
        // only the units whose calm is over and a weapon is loaded look
        let ids: Vec<i32> = self
            .units
            .values()
            // a stunned unit fires nothing till its stun ends (Recoil `CWeapon::Update`: `owner->IsStunned()`)
            .filter(|x| {
                x.built && x.stun <= f && self.calm.get(&x.id).is_none_or(|&c| c <= f) && x.reload.iter().any(|&r| r <= f)
            })
            .map(|x| x.id)
            .collect();
        if ids.is_empty() {
            return;
        }
        let mut hits: Vec<(i32, i32, f32, i32)> = std::mem::take(&mut self.pulse_hits);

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
            if x.reload.iter().all(|&r| r > f) {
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
                    inside = true;
                    break;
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
                if x.reload.get(i).copied().unwrap_or(0) > self.frame {
                    continue;
                }
                // its set target when in range (the gadget's `setTargetActive`), else the engine's own pick
                // (`pick_value`)
                let set = x
                    .aim
                    .and_then(|t| self.units.get(&t))
                    .filter(|e| self.foe(e.team, x.team) && d2(&e.pos, &x.pos) <= w.range && self.can_hit(w, e))
                    .map(|e| (e.id, e.def));
                let tgt = set.or_else(|| {
                    self.units
                        .values()
                        .filter(|e| self.foe(e.team, x.team) && d2(&e.pos, &x.pos) <= w.range && self.can_hit(w, e))
                        .map(|e| (self.pick_value(w, &x.pos, e), e))
                        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)))
                        .map(|(_, e)| (e.id, e.def))
                });
                let Some((e, ed)) = tgt else { continue };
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
                let armor = self.def(ed).armor;
                // a target on the move drifts while the shot flies: the shot lands its share (`Wpn::flight`), as an
                // expected hurt, no dice; one standing still (building, waiting, at a post) takes the whole
                let landed = match self.units.get(&e) {
                    Some(t) if w.flight > 0.0 && self.moving(t) > 0.0 => {
                        let td = self.def(ed);
                        ((td.radius + w.aoe) / (td.speed * w.flight).max(f32::EPSILON)).min(1.0)
                    }
                    _ => 1.0,
                };
                let dmg = w.dmg.get(armor).or(w.dmg.first()).copied().unwrap_or(0.0) as f32 * w.salvo * landed;
                hits.push((e, u, dmg, w.def));
                if let Some(r) = self.units.get_mut(&u).and_then(|x| x.reload.get_mut(i)) {
                    *r = self.frame + w.reload;
                }
                // the engine tells a salvo only to a unit running an attack order (Recoil `CCommandAI::WeaponFired`,
                // CommandAI.cpp:1765-1808: `inCommand == CMD_ATTACK`, queue not empty), as `EVENT_WEAPON_FIRED`
                if matches!(x.queue.front(), Some(Order::Attack(_))) {
                    self.ev(x.team, vec![19.0, u as f64]);
                }
            }
        }
        for (e, by, dmg, wd) in hits {
            let Some(t) = self.units.get(&e).map(|x| x.team) else { continue };
            let bt = self.units.get(&by).map_or(-1, |x| x.team);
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
                .map_or(0.0, |w| w.para);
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
            if let (Some(bd), Some(hd)) = (self.units.get(&by).map(|b| b.def), self.units.get(&e).map(|x| x.def)) {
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
            // is not modelled (README, SCRIPT_SIGHT.md)
            let seen = self.units.get(&by).is_some_and(|b| self.visible(t, b).1);
            let dir = match (from, self.units.get(&e)) {
                (Some(b), Some(x)) => crate::flank::normalize([b[0] - x.pos[0], b[1] - x.pos[1], b[2] - x.pos[2]]),
                _ => [0.0; 3],
            };
            self.ev(
                t,
                vec![9.0, e as f64, if seen { by as f64 } else { -1.0 }, dmg as f64, wd as f64, dir[0] as f64, dir[1] as f64, dir[2] as f64],
            );
            if bt >= 0 {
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
                self.truth.push(format!("dead {} {t} {e} {name} {:.0} {:.0} {bt} {by} {by_name}", self.frame, xp[0], xp[2]));
                let cm = self.defs.get(&ed).map_or(0.0, |d| d.cost[0]);
                self.teams[t as usize].lost_m += cm;
                if bt >= 0 {
                    self.teams[bt as usize].killed_m += cm;
                }
                self.sight_all[t as usize] = true;
                if let Some(x) = self.units.remove(&e) {
                    self.corpses.push((x, self.frame + 1));
                }
                // its corpse where it fell (a building's too); one destroyed to a heap is not modelled
                if let Some((fd, res, rtime)) = self.def(ed).wreck {
                    let id = self.next_feat;
                    self.next_feat += 1;
                    self.wrecks.insert(id, Wreck { fd, pos: xp, left: 1.0, res, rtime, udef: ed, raised: 0.0 });
                }
                self.unplace(e);
                self.lost(e);
                self.ev(t, vec![10.0, e as f64, by as f64]);
                if bt >= 0 {
                    self.ev(bt, vec![18.0, e as f64]);
                }
            }
        }
    }

    fn give(&mut self, u: i32, o: Order, opt: i16) {
        // asked in the update of the frame after the last sim (`step` comes after the update)
        let at = self.frame + 1 + self.order_delay;
        self.pending.push((u, o, opt, at));
    }

    fn apply(&mut self, u: i32, o: Order, opt: i16) {
        let frame = self.frame;
        let Some(x) = self.units.get_mut(&u) else { return };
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
            x.vel = [0.0; 3];
            x.trip = None;
            x.build_on = None;
            x.reclaim_on = None;
            x.wreck_on = None;
            x.due = frame;
        }
        if x.queue.is_empty() {
            x.due = frame;
        }
        x.queue.push_back(o);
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
                let m = self.mid.get(&x.def).copied().unwrap_or([0.0; 3]);
                a(&[(x.pos[0] + m[0]) as f64, (x.pos[1] + m[1]) as f64, (x.pos[2] + m[2]) as f64])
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
            "Unit_getBuildingFacing" => n(x.facing as f64),
            "Unit_isActivated" => n(1.0),
            "Unit_isCloaked" | "Unit_isParalyzed" | "Unit_getStockpile" | "Unit_getStockpileQueued" => n(0.0),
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

    pub fn answer_for(&mut self, team: i32, key: &str, name: &str) -> Option<String> {
        let args: Vec<f64> = key.split(' ').skip(1).filter_map(|s| s.trim_end_matches('d').parse().ok()).collect();
        if name.starts_with("Unit_") && !name.starts_with("UnitDef_") {
            return self.unit_answer(team, name, &args);
        }
        let t = team as usize;
        let res = || args.first().copied().unwrap_or(0.0) as usize;
        let r = match name {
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
                n(if self.free(d, p, f, 0, None) { 1.0 } else { 0.0 })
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
            "getEnemyTeams" => Self::list((0..self.teams.len() as i32).filter(|o| self.foe(*o, team)).collect()),
            // no team gives another resources here
            "Economy_getReceived" => n(0.0),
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
            COMMAND_SEND_START_POS => {
                let c = &*(data as *const SSendStartPosCommand);
                self.teams[team as usize].start = Some(p3(c.pos_posF3));
            }
            COMMAND_PATH_GET_APPROXIMATE_LENGTH => {
                let c = &mut *(data as *mut SGetApproximateLengthPathCommand);
                c.ret_approximatePathLength = d2(&p3(c.start_posF3), &p3(c.end_posF3));
            }
            COMMAND_PATH_INIT => {
                let c = &mut *(data as *mut SInitPathCommand);
                let id = self.next_path;
                self.next_path += 1;
                self.paths.insert(id, (p3(c.end_posF3), 0));
                c.ret_pathId = id;
            }
            COMMAND_PATH_GET_NEXT_WAYPOINT => {
                let c = &mut *(data as *mut SGetNextWaypointPathCommand);
                let o = std::slice::from_raw_parts_mut(c.ret_nextWaypoint_posF3_out, 3);
                match self.paths.get_mut(&c.pathId) {
                    Some((end, k)) if *k == 0 => {
                        *k = 1;
                        o.copy_from_slice(end);
                    }
                    _ => o.fill(-1.0),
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
                if let Some(x) = self.units.get_mut(&c.unitId).filter(|x| x.team == team) {
                    x.queue.clear();
                    x.vel = [0.0; 3];
                    x.trip = None;
                    x.build_on = None;
                    x.reclaim_on = None;
            x.wreck_on = None;
                }
                let _ = CMD_STOP;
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
                // BAR's set-target on one unit: replaces the unit's target, leaves its orders (others: nothing modelled)
                let pulse = self.units.get(&c.unitId).filter(|x| x.team == team && x.built).map(|x| x.def);
                let pulse = pulse.and_then(|d| self.def(d).pulse);
                if let (Some((_, t)), true) = (pulse, c.cmdId == crate::game::CMD_STOCKPILE) {
                    let f = self.frame;
                    self.pulse_ready.entry(c.unitId).or_insert(f + (t * FPS) as i32);
                } else if let (Some((r, t)), true) = (pulse, c.cmdId == crate::game::CMD_MANUALFIRE && c.params_size == 3) {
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
                    let o = if self.wrecks.contains_key(&c.toResurrectFeatureId) { Order::Wreck(c.toResurrectFeatureId, true) } else { Order::Done(CMD_RESURRECT) };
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
    /// the units and their orders, one line each (the world's state for a trace)
    pub fn describe(&self) -> String {
        let mut o = String::new();
        for u in self.units.values() {
            let name = self.defs.get(&u.def).map_or("?", |d| d.name.as_str());
            o += &format!(
                "  {} t{} {} ({:.0},{:.0}) hp={:.0} p={:.2} q={:?}
",
                u.id, u.team, name, u.pos[0], u.pos[2], u.hp, u.progress,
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
