//! Unit and weapon facts, read live from the game's defs at start. They replace facts.as (gen_facts.py), the
//! CircuitDef threat numbers and the JSON configs: what a unit is, costs, builds and does to each other unit comes
//! from here and nowhere else.
use crate::det::HashMap;
use std::ffi::CString;
use std::os::raw::{c_char, c_int};

use crate::cb;
use crate::game::{cstr, Game};
use crate::world::salvo;


#[derive(Debug, Clone, Default)]
pub struct Weapon {
    pub id: i32,
    pub name: String,
    pub kind: String,
    pub range: f32,
    /// seconds between salvos; for a stockpiled weapon the stockpile time when longer
    pub reload: f32,
    pub salvo: f32,
    /// radius of the blast, elmos (the engine halves the def's areaOfEffect)
    pub aoe: f32,
    /// the engine's damage at distance d from the blast: (aoe - d) / (aoe - d * edge)
    pub edge: f32,
    pub speed: f32,
    /// damage per armour type (index = a def's `armor`)
    pub damages: Vec<f32>,
    pub only_target: i32,
    pub manual: bool,
    /// the game marks a stand-in weapon `customParams.bogus` (a crawling bomb's detonator, whose firing the unit's script
    /// answers by destroying the unit; BAR's own gadgets skip it as a damage dealer: game_zombies.lua:423,
    /// unit_aa_targeting_priority.lua:63)
    pub bogus: bool,
    /// energy a shot takes from the store (the commander's D-gun)
    pub cost_e: f32,
    pub shield: bool,
    pub water: bool,
    /// fires with its muzzle under water (the engine's fireSubmersed): with another weapon beside it that doesn't, it is the
    /// unit's underwater gun
    pub submersed: bool,
    pub tracks: bool,
    pub paralyzer: bool,
    pub stockpile: bool,
    pub height_mod: f32,
    pub gravity: f32,
    pub height_boost: f32,
    /// how much nearness weighs in the engine's own pick of a target (`proximityPriority`, CGameHelper::GenerateWeaponTargets:
    /// `dist * proximityPriority + range * 0.4 + 100`); BAR sets it per weapon from -1 (far first) to 10
    pub proximity: f32,
    /// how well a moving target is led (`WeaponDef_getPredictBoost`: 1 led whole, 0 led by anything from none to twice
    /// its run, Recoil `predictSpeedMod`) and the miss its speed adds (`WeaponDef_getTargetMoveError`, seconds of its run):
    /// `dodge`, as the world model aims (`play.rs` `fire`)
    pub boost: f32,
    pub move_err: f32,
    /// how a rocket gets up to `speed` (`flight`): the speed it leaves at, what it gains a second (0: it flies at `speed` all the way) and
    /// the seconds it climbs first (`WeaponDef_getStartVelocity`, `getWeaponAcceleration`, `getUpTime`; a starburst alone climbs)
    pub start: f32,
    pub accel: f32,
    pub climb: f32,
    /// how far off its line a shot goes for each elmo it flies, at most (`getAccuracy`, `getSprayAngle`, as the world model's `fire`)
    pub scatter: f32,
    /// a beam laser's fade (Recoil `CBeamLaser::FireInternal`): it deals `max(min_intensity, 1 - length / (2 * (range +
    /// radius * border)))` of its damage, the length from its muzzle to the body struck (`WeaponDef_getMinIntensity`,
    /// `WeaponDef_getTargetBorder`; `fade` false for every other kind). Read whole, a Grunt's laser counted 1.0 of its
    /// damage where the engine lands 0.63-0.83 of it (runs/range0, `firing_range.py`)
    pub fade: bool,
    pub min_intensity: f32,
    pub border: f32,
    /// instant-hit or tracking: can't be dodged by moving
    pub always_hits: bool,
    /// lightning that jumps on from who it hits: to how many, how far, and the share of the hit each takes (unit_lightning_splash_dmg.lua,
    /// `customParams.spark_*`); 0: it doesn't
    pub jumps: [f32; 3],
    /// the mount's firing cone: the cosine of half its angle about `main_dir` (`UnitDef_WeaponMount_getMaxAngleDif`, the
    /// engine's `maxMainDirAngleDif = cos(maxAngleDif / 2)`, -1 for a gun that fires all round). A tape recorded before it
    /// was read answers 0, a half-circle cone, which still fires square to the unit's motion
    pub arc: f32,
    /// the cone's centre in the unit's own axes (x right, z front; `UnitDef_WeaponMount_getMainDir`), forward when unread
    pub main_dir: [f32; 3],
    /// the bits of the shots it fires at (`WeaponDef_getInterceptor`, the def's `interceptor`): an anti-nuke's rocket
    /// stops a shot whose `targetable` shares a bit with them (Recoil `CWeapon::AutoTarget` / `CInterceptHandler`). 0 for
    /// every other weapon. Every tape that read the defs whole (`tape_gen::read_defs`) holds it; one from before answers 0
    pub interceptor: i32,
    /// the radius it guards (`WeaponDef_getCoverageRange`, the def's `coverage`): a targetable shot landing inside it is
    /// one it fires at (the Citadel's 2,000, v1a35's tape). 0 on a tape from before it was read: an anti-nuke then
    /// guards nothing and is weighed at its cost
    pub coverage: f32,
    /// the bits an interceptor can stop it by (`WeaponDef_getTargetable`, the def's `targetable`): a nuke's missile (the
    /// Apocalypse's and the Armageddon's 1, v1a35's tape). 0 on a tape from before it was read: no nuke known there
    pub targetable: i32,
    /// metal a stocked shot takes (the Citadel's missile 150, the unit file's `metalpershot`), its energy `cost_e`
    pub cost_m: f32,
    /// the shots the game stocks it to by itself (`customParams.stockpilelimit`, unit_stockpile_limit.lua); 0: not told
    pub stock_max: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Def {
    pub id: i32,
    pub name: String,
    pub human: String,
    pub cost_m: f32,
    pub cost_e: f32,
    pub health: f32,
    /// the engine's worth of the unit as a target (`power`, UnitDef.cpp: metal + energy / 60 unless the def sets it): a
    /// weapon's pick divides by it, so the dearer of two equal targets is shot first
    pub power: f32,
    /// elmos per second
    pub speed: f32,
    /// degrees per second
    pub turn_rate: f32,
    pub build_time: f32,
    pub build_speed: f32,
    /// what it reclaims a second (engine: a feature's reclaim time over this is the seconds it takes)
    pub reclaim_speed: f32,
    /// its body's radius, elmos: an explosion hits a unit when its blast reaches the unit's surface, not its centre
    /// (GameHelper.cpp DoExplosionDamage: `GetPointSurfaceDistance`)
    pub radius: f32,
    pub build_distance: f32,
    pub los: f32,
    pub radar: f32,
    pub jammer: f32,
    pub storage_m: f32,
    pub storage_e: f32,
    pub make_m: f32,
    pub make_e: f32,
    pub upkeep_m: f32,
    pub upkeep_e: f32,
    /// metal extracted per unit of spot metal (extractors)
    pub extracts: f32,
    pub wind_gen: f32,
    pub tidal_gen: f32,
    pub xsize: i32,
    pub zsize: i32,
    pub category: i32,
    pub armor: usize,
    /// the kind the game shows this one as to its foes (a Dragon's Maw as Dragon's Teeth), 0 for none: BAR's `decoyfor`,
    /// which every player knows (`Defs::unmasked`)
    pub decoy: i32,
    pub mobile: bool,
    /// the metal its wreck holds (`UnitDef_getWreckName` -> the feature def of that name ->
    /// `FeatureDef_getContainedResource`), 0 when it leaves none: a def fact, read once at load. Watched for at each death
    /// before, until its wreck showed, at every slow pass (sim q06: `getFeaturesIn@update` 714 of 720 the same a minute)
    pub wreck_m: f32,
    pub flies: bool,
    pub builder: bool,
    /// a builder that makes units in place (a lab): builds without moving and has a yard
    pub factory: bool,
    pub can_repair: bool,
    pub can_reclaim: bool,
    /// takes units over by its build power (BAR's commanders and Decoy/Commando units): a capture is an attack
    pub can_capture: bool,
    pub can_resurrect: bool,
    /// the build time it raises a second (`UnitDef_getResurrectSpeed`; the engine's default is its build speed)
    pub rez_speed: f32,
    pub can_cloak: bool,
    pub cloak_cost: f32,
    /// energy per second while cloaked and moving, and how near an enemy reveals it (unit facts)
    pub cloak_cost_moving: f32,
    pub decloak_dist: f32,
    /// rests on the water's surface (`UnitDef_isFloater`), as the build test reads it (`build::Kind`)
    pub floats: bool,
    pub commander: bool,
    /// destroys itself to deal its damage (unit fact, `isAbleToKamikaze`: the Tumbleweed): its weapon fires once a life
    pub kamikaze: bool,
    pub max_this: i32,
    pub path_type: i32,
    /// its move type's footprint in heightmap squares (unit fact, `MoveData_getXSize`): the ground the engine tests under
    /// it for a move or a start (`TestMoveSquareRange`: `xsize/2` squares each side); 0 for none or a tape without it
    pub move_xsize: i32,
    /// health it regains a second on its own (unit fact, `UnitDef_getAutoHeal`), and on top of it once `idle_time`
    /// frames passed unhit (`getIdleAutoHeal`, `getIdleTime`): with a builder's repair, the only ways its health changes
    /// without an event (`World::refresh`); 0 on a tape without them
    pub auto_heal: f32,
    pub idle_heal: f32,
    pub idle_time: i32,
    pub max_slope: f32,
    /// the engine's slowing on a slope (`MoveDef::slopeMod`: speed x 1/(1 + uphill slope x slopeMod)) - move fact
    pub slope_mod: f32,
    /// which terrain-type speed applies (`MoveDef::speedModClass`: 0 tank, 1 bot, 2 hover, 3 ship; -1 none)
    pub speed_class: i32,
    /// stands or moves in water (a ship, a hovercraft, a floating or underwater building): what a torpedo can hit
    pub in_water: bool,
    /// the least water depth it moves in (a ship or a submarine: above 0, it can't stand on land) - unit fact
    pub min_water: f32,
    /// stands only on a geothermal vent (unit fact, `UnitDef_isNeedGeo`)
    pub need_geo: bool,
    /// the deepest water it moves in: its move type's depth for a walker (unit fact, `MoveData_getDepth`); a ship's, a
    /// hovercraft's and anything that floats: no bound
    pub max_depth: f32,
    pub options: Vec<i32>,
    pub params: HashMap<String, String>,
    pub weapons: Vec<Weapon>,
    /// the longest range at ground targets and at air targets
    pub range_ground: f32,
    /// the weapon mounts `range_ground` is the longest of (the engine's weapon index: `Unit_Weapon_getRange`)
    pub ground_mounts: Vec<i32>,
    /// its range grows in play (BAR's `rangexpscale`: with experience, `unit_xp_range_bonus.lua`), so a unit's reach
    /// is asked of the engine (`World::range_now`) instead of read off the def
    pub range_grows: bool,
    /// the flanking bonus (`crate::flank`): BAR's every unit 1x from the side it faces to 2x from behind
    pub flank: crate::flank::FlankDef,
    pub range_air: f32,
    pub death_aoe: f32,
    pub death_damage: f32,
    pub has_dgun: bool,
    pub dgun: Option<Weapon>,
    /// how it closes when hit (a basic Solar Collector); None for whatever keeps running under fire
    pub shut: Option<Shut>,
}

/// How a basic Solar Collector closes when hit, and one closed. They stand with the world in memory (`tools/mem_of.py`
/// `WORLD`), which plays an older Brain too: kept here, today's world did not build with v1a88's Brain
pub use crate::play::{Closed, Shut};

impl Def {
    /// The seconds `dps` takes for `hp` of it standing finished: a Solar closes under the fire (`Shut`), any other takes
    /// all of it
    pub fn kill_secs(&self, hp: f32, dps: f32) -> f32 {
        self.shut.map_or(hp / dps, |s| s.kill_secs(hp, dps))
    }
    /// Which of their things is destroyed first, 0 before 1 before 2: what makes their energy, then what they build with (Construction
    /// Turrets, constructors, their Commander among them), then all else, factories too. Where a choice of a target has
    /// one of a lower number that can be won, no other is taken; within one number the worth decides. The owner's doctrine,
    /// 2027-01-01: "i need you to set priority 1 to destroyng energy production and priority 2 destruction of build power (turrets,
    /// cons)" / "that will be our doctrine". By worth alone 597 of the 768 goals of v1a258 to v1a267 were extractors, about 50 made
    /// energy and 5 were Construction Turrets
    pub fn doctrine(&self) -> u8 {
        let makes_e = self.make_e > self.upkeep_e || self.wind_gen > 0.0 || self.tidal_gen > 0.0;
        match (self.mobile, self.factory) {
            (false, false) if makes_e => 0,
            (_, false) if self.build_speed > 0.0 => 1,
            _ => 2,
        }
    }

    pub fn is_mex(&self) -> bool {
        self.extracts > 0.0
    }
    /// Whether it does the same wherever it stands: it makes, turns or stores energy or metal and nothing else, off a spot or
    /// a vent. What shoots, sees, hides, builds or walls is worth its place
    pub fn does_same_anywhere(&self) -> bool {
        let energy = self.make_e - self.upkeep_e > 0.0 || self.wind_gen > 0.0 || self.tidal_gen > 0.0;
        let gives = energy || self.param("energyconv_capacity").is_some() || self.storage_m > 0.0 || self.storage_e > 0.0;
        gives && !self.is_mex() && !self.need_geo && !self.factory && !self.builder && !self.is_armed()
    }
    pub fn param(&self, k: &str) -> Option<&str> {
        self.params.get(k).map(|s| s.as_str())
    }
    /// Metal-equivalent cost: energy converted at the game's own converter rate (`Defs::e_per_m`).
    pub fn value(&self, e_per_m: f32) -> f32 {
        self.cost_m + self.cost_e / e_per_m
    }
    pub fn is_armed(&self) -> bool {
        self.weapons
            .iter()
            .any(|w| !w.manual && !w.shield && w.damages.iter().any(|d| *d > 0.0))
    }
}

#[derive(Default)]
pub struct Defs {
    pub all: Vec<Def>,
    /// each faction of the setup's commander (lower-case side name), chosen once from the defs' tags at load
    pub com_of: HashMap<String, i32>,
    by_name: HashMap<String, usize>,
    /// category flags of the domains, from the game's own category names
    pub cat_air: i32,
    pub cat_surface: i32,
    pub cat_under: i32,
    /// energy per metal of the game's energy converter (the rate a player trades at): from the converter def's
    /// customParams (energyconv_capacity / energyconv_efficiency)
    pub e_per_m: f32,
    /// the energy a resurrection draws, as a share of the raised unit's energy cost (the game's mod rules, Recoil
    /// `CBuilder` pays `energy x resurrectEnergyCostFactor` over the raise): read once. 0 on a tape from before it was read
    pub rez_e: f32,
    /// the side of one radar cell in elmos: 8 (a heightmap square, engine fact) x 2^radarMipLevel (the game's mod rules,
    /// BAR 2). A jammer whose radius is under one cell jams nothing (BAR `unit_jammed_fix.lua`: "Jammers under one cell
    /// in radius, like claws and maws, have no coverage at all"). Read once; 8 on a tape from before it was read
    pub radar_cell: f32,
    /// how many others stand round one unit of a moving group, measured live over the mobile units of each side (`Brain::group_crowd`);
    /// none measured: packed footprint to footprint
    pub crowd: Crowd,
    /// the same by target def, among its own side's mobile units. A blast lands on the side it is fired at, so it is weighed by how that
    /// side stands: one measure over both sides swung with the enemy column in sight, a Leveler's dps on our army reading 268, 428, 529,
    /// 423, 269, 509 on six reads a second apart and the defend point flipping between two posts 1,700 apart (gate04 f=22207-22447,
    /// enemy=9644-12407)
    pub crowd_of: std::collections::BTreeMap<i32, Crowd>,
    /// energy income a manual-fire shot is paid from, measured live (ours; they earn as we do, as the enemy force
    /// assumes): 0 until measured
    pub e_inc: f32,
    /// the energy store an enemy's manual-fire shots may draw on: the storage of every enemy unit seen, their commander's
    /// own included, read as full - a player who has not seen it fire takes the D-gun as charged. Paid from the income
    /// alone, BARb's commander read about 0.3 shots a second while it fired one each reload: rs191 f=18030, our attack
    /// on it at `ours=2366 enemy=2414` lost 9 Pawns, a Tick and an LLT in 4 s and killed nothing
    pub e_sto_theirs: f32,
    /// our energy store now, which our own manual-fire shots draw on over one reload
    pub e_sto_ours: f32,
    /// energy our own manual-fire shots are paid from: the income nothing else spends, measured live (income less the
    /// engine's measured use); the store is added over one reload (`e_sto_ours`). The whole income counted for ours read the D-gun firing
    /// while the store stood empty: rs190 f=23235-23700, the commander fought two Brutes on `t_kill=1.6-4.0` with the
    /// energy store at 1-15 of 1600 (a shot costs 500), never fired it, and died at 13:11 from 1648 hp
    pub e_ours: f32,
    /// what a shot of a weapon really lands on an armour type, measured live from the engine's damage events: (weapon id,
    /// armour) -> (sum of landed / the def's damage, shots). BAR's game scripts change damage outside the def, and a
    /// beam lands over several frames: rs205 f=10470-10620, BARb's commander's laser (75 a hit, 187.5 a second by the
    /// def) did 190 to ours in 5 s, and ours did 732 to it in 7 s against `dps=47-62` - the duel read `t_die=8.6
    /// t_kill=172` and our commander left it at 0.34 hp in our base
    /// and the third, the sum of `dodge` over those shots: the armour's victims ran some and stood some, so the share is
    /// read as a standing target's (divided by their mean dodge) before it is set to the kind asked about
    pub landed: HashMap<(i32, usize), (f32, f32, f32)>,
    /// the same, by the victim's kind: (weapon id, def id) -> (sum of landed / the def's damage, shots). One armour type
    /// holds the Flea, the Pawn and the Bulldog, and a slow shell lands on the one that stands and misses the one that
    /// runs: shots on the target a unit aimed at, 352 recorded games (`runs/replays_deep.db` d_shot/d_dmg/d_pos,
    /// 2026-12-10), landed 0.46-0.54 a shot while it moved under ~30 elmos in the shell's flight, 0.20-0.25 past 48; the
    /// Instigator's light cannon 0.27 -> 0.07, the Stumpy's 0.34 -> 0.16. Read by armour alone, the lab and the square law
    /// gave slow guns their whole damage on raiders (owner, 2026-12-10: "it absolutely fucking does")
    pub landed_def: HashMap<(i32, i32), (f32, f32)>,
    /// shots measured into `landed` so far: what a cache of the damage it shapes is stamped with
    pub landed_n: u64,
    /// moved when the groups stand otherwise (`Brain::group_crowd`)
    pub crowd_n: u32,
    /// what each kind does to each other one, as last measured (`fire`)
    fires: std::cell::RefCell<Fires>,
    /// every weapon by its id, once (a hit names its weapon)
    pub weapon: HashMap<i32, Weapon>,
}

fn params(
    g: &Game,
    f: impl Fn(*mut *const c_char, *mut *const c_char) -> c_int,
) -> HashMap<String, String> {
    let n = f(std::ptr::null_mut(), std::ptr::null_mut()).max(0) as usize;
    let mut k = vec![std::ptr::null::<c_char>(); n];
    let mut v = vec![std::ptr::null::<c_char>(); n];
    let n2 = f(k.as_mut_ptr(), v.as_mut_ptr()).max(0) as usize;
    let _ = g;
    (0..n2.min(n)).map(|i| (cstr(k[i]), cstr(v[i]))).collect()
}

/// The beams of one sweep and the seconds from one sweep to the next. A sweeping heat ray's def says a beam each frame (`reload`), and its unit's
/// script lets it burn for `fire` seconds of every `cycle` (legamph.bos: `cooldown` counts from the first beam, aiming is refused past
/// `fireTime`, and it starts again past `reloadTime`); BAR's own stats window reads it so (gui_unit_stats.lua). Read as burning without
/// end, a Telchine had three times its fire: the labs of v1a271 rated it 1.93 against 0.69 for the next best and made 101 of 167
/// looks' units of it, which lost 70,200 metal for 29,335 from 20:00 on. Any other weapon stays as its def has it
fn sweeps(reload: f32, fire: Option<f32>, cycle: Option<f32>) -> (f32, f32) {
    match (fire, cycle) {
        (Some(fire), Some(cycle)) if cycle > reload => ((fire.min(cycle) / reload.max(1.0 / 30.0)).max(1.0), cycle),
        _ => (1.0, reload),
    }
}

/// A hit with what it brings along, by armour type: its `bomblets`, thrown out round the target so that it takes the edge of each of their
/// blasts, and `burnt`, what the ground under it burns until the gun's next shell or its end. On nothing the shell itself can't hurt.
/// Left out, v1a271's Barrages had a quarter of their fire (burning ground was 77 % of what they did) and its Astraeuses 70 %
/// (`tools/real_fire.py`). Not in it yet: lightning that jumps on, rockets that split
fn with_extras(hit: &[f32], bomblets: &[f32], burnt: f32) -> Vec<f32> {
    hit.iter().enumerate().map(|(i, &d)| if d > 0.0 { d + bomblets.get(i).copied().unwrap_or(0.0) + burnt } else { d }).collect()
}

#[cfg(test)]
mod sweep_tests {
    /// An Astraeus's shell with six bomblets of 100 at edge 0.3, a Barrage's with five seconds of burning ground; and the opposite: a shell
    /// with neither, and a target it can't hurt
    #[test]
    fn a_shell_brings_its_bomblets_and_its_fire() {
        assert_eq!(super::with_extras(&[600.0, 0.0], &[180.0, 180.0], 0.0), [780.0, 0.0]);
        assert_eq!(super::with_extras(&[60.0], &[], 300.0), [360.0]);
        assert_eq!(super::with_extras(&[170.0, 27.0], &[], 0.0), [170.0, 27.0]);
    }

    /// A Telchine burns one second in three: 33 a beam is 330 a second, not 990; and the opposite: a weapon that doesn't sweep, and one whose
    /// def holds its burst already (the Phoenix), stay as they are
    #[test]
    fn a_sweeping_beam_pauses() {
        let dps = |hit: f32, (beams, reload): (f32, f32)| hit * beams / reload;
        assert!((dps(33.0, super::sweeps(0.033, Some(1.0), Some(3.0))) - 330.0).abs() < 1.0);
        assert!((dps(25.0, super::sweeps(0.033, Some(1.8), Some(3.0))) - 450.0).abs() < 1.0);
        assert_eq!(super::sweeps(8.0, Some(2.1667), None), (1.0, 8.0));
        assert_eq!(super::sweeps(0.5, None, None), (1.0, 0.5));
    }
}

fn weapon(g: &Game, wd: i32) -> Weapon {
    let kind = cstr(cb!(g, WeaponDef_getType, wd));
    let n = cb!(g, WeaponDef_Damage_getTypes, wd, std::ptr::null_mut(), 0).max(0) as usize;
    let mut damages = vec![0f32; n];
    cb!(
        g,
        WeaponDef_Damage_getTypes,
        wd,
        damages.as_mut_ptr(),
        n as c_int
    );
    let wp = params(g, |k, v| cb!(g, WeaponDef_getCustomParams, wd, k, v));
    // BAR states a weapon's true per-hit damage in statsdamage where the def's damage is a placeholder (lightning
    // chains, area weapons): take it for every armour type
    if let Some(sd) = wp.get("statsdamage").and_then(|s| s.parse::<f32>().ok()) {
        damages.iter_mut().for_each(|d| *d = sd);
    }
    if wp.contains_key("fake_weapon") {
        damages.iter_mut().for_each(|d| *d = 0.0);
    }
    // an interceptor (`WeaponDef_getInterceptor`, the anti-nukes' rockets) fires at missiles in flight, never at a unit:
    // its damage counted against units, the sim's Fortitude anti-nuke shot our commander dead at (4097,1745) and a Juno
    // (rb2a f=48598, f=49244, the game lost at 27:22), and every read of dps or arms counted it as a tower
    let interceptor = cb!(g, WeaponDef_getInterceptor, wd);
    if interceptor != 0 {
        damages.iter_mut().for_each(|d| *d = 0.0);
    }
    let stockpile = cb!(g, WeaponDef_isStockpileable, wd);
    let reload = cb!(g, WeaponDef_getReload, wd);
    // the stock time comes in frames (Recoil `WeaponDef::stockpileTime`, read as `stockpiletime x GAME_SPEED`), the
    // reload in seconds: compared raw, the Juno's 75 s stock read as 2,250 s and no shot fitted any horizon
    let reload = if stockpile {
        reload.max(cb!(g, WeaponDef_getStockpileTime, wd) / 30.0)
    } else {
        reload
    };
    let told = |k: &str| wp.get(k).and_then(|s| s.trim().parse::<f32>().ok());
    // what the game's own gadgets add to a hit, which the engine's def doesn't hold: a shell's bomblets, and the ground it leaves burning
    let bomblets = wp.get("cluster_def").map_or(Vec::new(), |name| {
        let c = CString::new(name.as_str()).unwrap_or_default();
        let b = cb!(g, getWeaponDefByName, c.as_ptr());
        // (a tape from before we asked answers 0, which is another weapon: told by its name)
        if b < 0 || cstr(cb!(g, WeaponDef_getName, b)) != *name {
            return Vec::new();
        }
        let mut hit = vec![0f32; n];
        cb!(g, WeaponDef_Damage_getTypes, b, hit.as_mut_ptr(), n as c_int);
        let many = told("cluster_number").unwrap_or(0.0) * cb!(g, WeaponDef_getEdgeEffectiveness, b);
        hit.iter().map(|d| d * many).collect()
    });
    let burnt = told("area_onhit_damage").unwrap_or(0.0) * told("area_onhit_time").unwrap_or(0.0).min(reload);
    damages = with_extras(&damages, &bomblets, burnt);
    let (beams, reload) = sweeps(reload, told("sweepfire_firetime"), told("sweepfire_reloadtime"));
    let tracks = cb!(g, WeaponDef_isTracks, wd);
    let my_g = cb!(g, WeaponDef_getMyGravity, wd);
    Weapon {
        id: wd,
        name: cstr(cb!(g, WeaponDef_getName, wd)),
        range: cb!(g, WeaponDef_getRange, wd),
        reload,
        // every projectile of one shot: the engine fires `projectilesPerShot` at each of a salvo's `salvoSize` steps
        // (Recoil Weapon.cpp `CWeapon::UpdateSalvo`). Read as the steps alone, a Prowler's 14 pellets counted as one, a
        // Juggernaut's 10 and an Alaris's 5: 25 unit files of the game's, most of them Legion's, valued at a fraction of
        // their fire (review 2026-12-27)
        salvo: beams * salvo(cb!(g, WeaponDef_getSalvoSize, wd), cb!(g, WeaponDef_getProjectilesPerShot, wd)),
        aoe: cb!(g, WeaponDef_getAreaOfEffect, wd),
        edge: cb!(g, WeaponDef_getEdgeEffectiveness, wd),
        speed: cb!(g, WeaponDef_getProjectileSpeed, wd) * 30.0, // elmos per frame -> per second
        damages,
        only_target: 0,
        manual: cb!(g, WeaponDef_isManualFire, wd),
        bogus: wp.contains_key("bogus"),
        cost_e: beams * cb!(g, WeaponDef_getCost, wd, g.res_e),
        shield: cb!(g, WeaponDef_isShield, wd),
        water: cb!(g, WeaponDef_isWaterWeapon, wd),
        submersed: cb!(g, WeaponDef_isFireSubmersed, wd),
        tracks,
        paralyzer: cb!(g, WeaponDef_isParalyzer, wd),
        stockpile,
        height_mod: cb!(g, WeaponDef_getHeightMod, wd),
        // elmos per second squared, negative down (the engine gives elmos per frame squared)
        gravity: -(if my_g != 0.0 { my_g } else { g.gravity() }).abs() * 900.0,
        height_boost: cb!(g, WeaponDef_getHeightBoostFactor, wd),
        proximity: cb!(g, WeaponDef_getProximityPriority, wd),
        boost: cb!(g, WeaponDef_getPredictBoost, wd),
        move_err: cb!(g, WeaponDef_getTargetMoveError, wd),
        // (the engine gives both a frame and a frame squared)
        start: cb!(g, WeaponDef_getStartVelocity, wd) * 30.0,
        accel: if matches!(kind.as_str(), "MissileLauncher" | "StarburstLauncher" | "TorpedoLauncher") {
            cb!(g, WeaponDef_getWeaponAcceleration, wd) * 900.0
        } else {
            0.0
        },
        climb: if kind == "StarburstLauncher" { cb!(g, WeaponDef_getUpTime, wd) } else { 0.0 },
        scatter: cb!(g, WeaponDef_getAccuracy, wd).hypot(cb!(g, WeaponDef_getSprayAngle, wd)),
        jumps: ["spark_maxunits", "spark_range", "spark_forkdamage"].map(|k| told(k).unwrap_or(0.0)),
        fade: kind == "BeamLaser",
        min_intensity: cb!(g, WeaponDef_getMinIntensity, wd),
        border: cb!(g, WeaponDef_getTargetBorder, wd),
        always_hits: matches!(kind.as_str(), "BeamLaser" | "LightningCannon" | "Rifle")
            || (tracks
                && matches!(
                    kind.as_str(),
                    "MissileLauncher" | "StarburstLauncher" | "TorpedoLauncher"
                )),
        // the def's own (no mount): all round, forward; a mount's are read with it
        arc: -1.0,
        main_dir: [0.0, 0.0, 1.0],
        interceptor,
        coverage: cb!(g, WeaponDef_getCoverageRange, wd),
        // a tape from before the defs were read whole (3bc92d6, 2026-12-09) answers 0 here and for the coverage: no
        // nuke is known in its replay, and an anti-nuke guards nothing there. Not told by `customParams.nuclear`: the
        // game marks the Liche's bomb and the Catalyst's tactical missile so too, which no anti-nuke stops (armliche.lua,
        // cortron.lua: no `targetable`)
        targetable: cb!(g, WeaponDef_getTargetable, wd),
        cost_m: cb!(g, WeaponDef_getCost, wd, g.res_m),
        stock_max: wp.get("stockpilelimit").and_then(|s| s.trim().parse().ok()).unwrap_or(0.0),
        kind,
    }
}

impl Weapon {
    /// Its reach on the ground plane against a target `dy` elmos above its muzzle (below when negative), as the engine
    /// tests it before a shot (CWeapon::TestRange: a sphere of the range less `dy * heightmod`; a Cannon's own ballistic
    /// range at that height, CCannon::GetStaticRange2D, with its range and height boosts). Read flat, a Hammer's 380
    /// against Thugs and Levelers 100-190 up the slope at Cortex's side of Hooked was out of its real reach: at 300 away
    /// the Hammers stood idle 226 times and fired twice (rs248 13:00-18:00, deep capture d_pos/d_dmg). The engine's
    /// cylinder targeting is not in the AI interface (SCRIPT_SIGHT.md), so every weapon is read by the sphere.
    pub fn reach_at(&self, dy: f32) -> f32 {
        let ydiff = dy * self.height_mod;
        if self.kind != "Cannon" || self.speed <= 0.0 || self.gravity >= 0.0 {
            return (self.range * self.range - ydiff * ydiff).max(0.0).sqrt();
        }
        // CCannon::GetStaticRange2D: launched at 45 degrees (sin = cos = sqrt(0.5)); firing down a slope gains by the
        // height boost, smoothed over the engine's first 100 elmos of drop
        let calc = |h: f32, rb: f32, hb: f32| {
            let s2 = self.speed * std::f32::consts::FRAC_1_SQRT_2;
            let sq = s2 * s2;
            let h = if h < -100.0 {
                h * hb
            } else if h < 0.0 {
                h * (1.0 + (hb - 1.0) * -h / 100.0)
            } else {
                h
            };
            let root = sq + 2.0 * self.gravity * h;
            if root < 0.0 {
                0.0
            } else {
                rb * (sq + s2 * root.sqrt()) / -self.gravity
            }
        };
        let rb = (self.range / calc(0.0, 1.0, self.height_boost).max(f32::EPSILON)).clamp(0.0, 1.0);
        let hb = if self.height_boost < 0.0 && rb > 0.0 {
            (2.0 - rb) / rb.sqrt()
        } else {
            self.height_boost
        };
        calc(ydiff, rb, hb)
    }

    /// Whether its shot from (x0, y0, z0) to (x1, y1, z1) passes over the ground (`ground(x, z)`, the map's height), tested
    /// every map square (8 elmos, the engine's unit of ground) to the square before the target: a Cannon's low arc at its
    /// projectile speed and gravity (the engine launches at the lower of the two angles that reach), any other weapon
    /// in a straight line. A shot into a ridge is no shot: the engine takes no target it can't fire at
    /// (CCannon::HaveFreeLineOfFire), and our Hammers stood behind the slope at Cortex's side of Hooked with a target in
    /// reach - the arc ran into the ground in 640 of their contacts, 567 without a shot; the players' Hammers in 3
    /// (rs248 13:00-18:00 against the library's Hammer games, deep capture d_pos/d_terrain/d_dmg).
    #[allow(clippy::too_many_arguments)]
    pub fn path_clear(
        &self,
        x0: f32,
        y0: f32,
        z0: f32,
        x1: f32,
        y1: f32,
        z1: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> bool {
        const SQUARE: f32 = 8.0;
        let dist = ((x1 - x0).powi(2) + (z1 - z0).powi(2)).sqrt();
        if dist <= SQUARE {
            return true;
        }
        let h = y1 - y0;
        let height_at: Box<dyn Fn(f32) -> f32> =
            if self.kind == "Cannon" && self.speed > 0.0 && self.gravity < 0.0 {
                let (v, g) = (self.speed, -self.gravity);
                let disc = v.powi(4) - g * (g * dist * dist + 2.0 * h * v * v);
                if disc < 0.0 {
                    return false;
                }
                let t = ((v * v - disc.sqrt()) / (g * dist)).atan();
                let (tan, c2) = (t.tan(), t.cos().powi(2));
                Box::new(move |x| y0 + x * tan - g * x * x / (2.0 * v * v * c2))
            } else {
                Box::new(move |x| y0 + h * x / dist)
            };
        let mut x = SQUARE;
        while x < dist - SQUARE {
            let k = x / dist;
            if ground(x0 + (x1 - x0) * k, z0 + (z1 - z0) * k) > height_at(x) {
                return false;
            }
            x += SQUARE;
        }
        true
    }
}

impl Defs {
    /// Can any builder build a wind generator: the game blocks them where the map's mean wind is under 5 (the options
    /// lose them at load: `[ANV-INIT] blocked by the game`), and there the wind is read by nothing
    pub fn wind_buildable(&self) -> bool {
        self.all.iter().flat_map(|d| d.options.iter()).any(|&o| self.all.get(o as usize).is_some_and(|w| w.wind_gen > 0.0))
    }

    pub fn load(g: &mut Game) -> Defs {
        let flag = |g: &Game, n: &str| {
            let s = CString::new(n).unwrap();
            cb!(g, Game_getCategoryFlag, s.as_ptr())
        };
        let cat_air = flag(g, "VTOL");
        let cat_surface = flag(g, "SURFACE");
        let cat_under = flag(g, "UNDERWATER");
        let n = cb!(g, getUnitDefs, std::ptr::null_mut(), 0).max(0) as usize;
        let mut ids = vec![0; n];
        let n = cb!(g, getUnitDefs, ids.as_mut_ptr(), n as c_int).max(0) as usize;
        // a player knows the factions in the lobby and what their commanders build, not every def the game ships: each
        // def's name, tags and build list first (what tells a faction's commander and its tree apart), then every fact
        // only of the defs some commander of the setup's factions can come to field - its build tree, and the defs its
        // tags name (evolutions, drones). Every def of every faction read in full was ~30,000 questions a brain at
        // minute 0 (vs113 tape: UnitDef x1148, WeaponDef x645, FeatureDef_getName x964)
        let mut light: Vec<Def> = ids[..n]
            .iter()
            .map(|&id| {
                let mut d = Def {
                    id,
                    name: cstr(cb!(g, UnitDef_getName, id)),
                    ..Default::default()
                };
                d.params = params(g, |k, v| cb!(g, UnitDef_getCustomParams, id, k, v));
                d.commander = d.params.contains_key("iscommander");
                let no = cb!(g, UnitDef_getBuildOptions, id, std::ptr::null_mut(), 0).max(0) as usize;
                d.options = vec![0; no];
                let no = cb!(g, UnitDef_getBuildOptions, id, d.options.as_mut_ptr(), no as c_int).max(0) as usize;
                d.options.truncate(no);
                d
            })
            .collect();
        // the factions a player knows: every faction's starting commander (a commander no def builds or evolves into,
        // and no stand-in: `commander_in`'s own tests), whichever the lobby put against us; the setup's sides name theirs
        let mut com_of: HashMap<String, i32> = HashMap::default();
        let map = g.map_size();
        let setup = crate::setup::Setup::read(&g.setup_script(), map.0, map.1);
        for side in setup.sides.values() {
            let side = side.to_lowercase();
            if !com_of.contains_key(&side) {
                com_of.insert(side.clone(), crate::brain::commander_in(&light, &side));
            }
        }
        let starts = crate::brain::starting_commanders(&light);
        let light_by_name: HashMap<&str, usize> = light.iter().enumerate().map(|(i, d)| (d.name.as_str(), i)).collect();
        let light_by_id: HashMap<i32, usize> = light.iter().enumerate().map(|(i, d)| (d.id, i)).collect();
        let mut want: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
        let mut stack: Vec<i32> = com_of.values().copied().filter(|&c| c >= 0).chain(starts.iter().copied()).collect();
        while let Some(id) = stack.pop() {
            if !want.insert(id) {
                continue;
            }
            let Some(&i) = light_by_id.get(&id) else { continue };
            let d = &light[i];
            stack.extend(d.options.iter().copied());
            stack.extend(d.params.values().filter_map(|v| light_by_name.get(v.as_str())).map(|&j| light[j].id));
        }
        // a setup whose factions name no commander (a custom side): every def, as before
        if want.is_empty() {
            want = ids[..n].iter().copied().collect();
        }
        drop(light_by_name);
        let light_names: HashMap<i32, String> = light.iter().map(|d| (d.id, d.name.clone())).collect();
        let mut light: HashMap<i32, Def> = light.drain(..).map(|d| (d.id, d)).collect();
        let ids: Vec<i32> = ids[..n].iter().copied().filter(|id| want.contains(id)).collect();
        let n = ids.len();
        g.log(&format!(
            "[ANV-INIT] defs read in full: {} of {} (the factions' trees from {})",
            n,
            n + light.len(),
            starts.iter().filter_map(|c| light_names.get(c)).cloned().collect::<Vec<_>>().join(",")
        ));
        // what a weapon can hit is read against the categories the units carry: the bits of every unit that flies, and
        // of every unit that does not. Read against the names "SURFACE"/"UNDERWATER"/"VTOL" no BAR weapon matched - its
        // weapons aim at categories such as NOTSUB (rs118: `armcom_armcomlaser ... r300 ... m64` and every Pawn, Grunt and
        // Instigator `m64` with range_ground 0, so the commander read every foe as outranging it, or none)
        let (mut cats_ground, mut cats_air) = (0, 0);
        // read once here and kept for the defs below (a def's facts are fixed)
        let mut cat_of: HashMap<i32, (c_int, bool)> = HashMap::default();
        for &id in &ids[..n] {
            let c = cb!(g, UnitDef_getCategory, id);
            let flies = cb!(g, UnitDef_isAbleToFly, id);
            cat_of.insert(id, (c, flies));
            if flies {
                cats_air |= c;
            } else {
                cats_ground |= c;
            }
        }
        let (rm, re) = (g.res_m, g.res_e);
        // what the game calls each kind: its own file, asked once (the engine's name is empty in every game, `names`)
        let names = crate::names::read(g);
        let mut named = 0;
        let mut all = Vec::with_capacity(n);
        // a weapon def is read once: many units share one (death explosions above all), and its facts are the same
        let mut seen_w: HashMap<i32, Weapon> = HashMap::default();
        let mut read = |wd: i32| seen_w.entry(wd).or_insert_with(|| weapon(g, wd)).clone();
        for &id in &ids[..n] {
            let lt = light.remove(&id).unwrap_or_default();
            // what a kind builds, mends, takes, raises and hides with is asked only of one that can: the engine answers 0
            // for the others (v1a42 and g8v8b, all 574 kinds: 169 builders, 91 cloakers; none outside them has a build,
            // reclaim or raise speed or a cloak's cost but two drop pods no faction builds). Its build distance is asked of
            // all: the engine gives 128 to every kind
            let builder = cb!(g, UnitDef_isBuilder, id);
            let can_cloak = cb!(g, UnitDef_isAbleToCloak, id);
            let engine_name = cstr(cb!(g, UnitDef_getHumanName, id));
            let human = crate::names::human(&names, &lt.name, lt.params.get("i18nfromunit").map(String::as_str), engine_name);
            named += (human != lt.name) as usize;
            let mut d = Def {
                id,
                name: lt.name,
                human,
                cost_m: cb!(g, UnitDef_getCost, id, rm),
                cost_e: cb!(g, UnitDef_getCost, id, re),
                health: cb!(g, UnitDef_getHealth, id),
                power: cb!(g, UnitDef_getPower, id),
                speed: cb!(g, UnitDef_getSpeed, id),
                turn_rate: cb!(g, UnitDef_getTurnRate, id) * 30.0 * 360.0 / 65536.0,
                build_time: cb!(g, UnitDef_getBuildTime, id),
                build_speed: if builder { cb!(g, UnitDef_getBuildSpeed, id) } else { 0.0 },
                reclaim_speed: if builder { cb!(g, UnitDef_getReclaimSpeed, id) } else { 0.0 },
                radius: cb!(g, UnitDef_getRadius, id),
                build_distance: cb!(g, UnitDef_getBuildDistance, id),
                los: cb!(g, UnitDef_getLosRadius, id),
                radar: cb!(g, UnitDef_getRadarRadius, id) as f32,
                jammer: cb!(g, UnitDef_getJammerRadius, id) as f32,
                storage_m: cb!(g, UnitDef_getStorage, id, rm),
                storage_e: cb!(g, UnitDef_getStorage, id, re),
                make_m: cb!(g, UnitDef_getResourceMake, id, rm),
                make_e: cb!(g, UnitDef_getResourceMake, id, re),
                upkeep_m: cb!(g, UnitDef_getUpkeep, id, rm),
                upkeep_e: cb!(g, UnitDef_getUpkeep, id, re),
                extracts: cb!(g, UnitDef_getExtractsResource, id, rm),
                wind_gen: cb!(g, UnitDef_getWindResourceGenerator, id, re),
                tidal_gen: cb!(g, UnitDef_getTidalResourceGenerator, id, re),
                xsize: cb!(g, UnitDef_getXSize, id),
                zsize: cb!(g, UnitDef_getZSize, id),
                // the engine keeps both per slow update (`UnitDef.cpp`: `autoHeal * (UNIT_SLOWUPDATE_RATE *
                // INV_GAME_SPEED)`), and the callback hands that on: a second's is twice it (15 frames of 30). Read as a
                // second's, the healing worked out between reads was half the engine's
                auto_heal: cb!(g, UnitDef_getAutoHeal, id) * 30.0 / 15.0,
                idle_heal: cb!(g, UnitDef_getIdleAutoHeal, id) * 30.0 / 15.0,
                idle_time: cb!(g, UnitDef_getIdleTime, id),
                category: cat_of[&id].0,
                armor: cb!(g, UnitDef_getArmorType, id).max(0) as usize,
                decoy: cb!(g, UnitDef_getDecoyDef, id).max(0),
                mobile: g.def_can_move(id),
                flies: cat_of[&id].1,
                builder,
                can_repair: builder && cb!(g, UnitDef_isAbleToRepair, id),
                can_reclaim: builder && cb!(g, UnitDef_isAbleToReclaim, id),
                can_capture: builder && cb!(g, UnitDef_isAbleToCapture, id),
                can_resurrect: builder && cb!(g, UnitDef_isAbleToResurrect, id),
                rez_speed: if builder { cb!(g, UnitDef_getResurrectSpeed, id) } else { 0.0 },
                can_cloak,
                cloak_cost: if can_cloak { cb!(g, UnitDef_getCloakCost, id) } else { 0.0 },
                cloak_cost_moving: if can_cloak { cb!(g, UnitDef_getCloakCostMoving, id) } else { 0.0 },
                decloak_dist: if can_cloak { cb!(g, UnitDef_getDecloakDistance, id) } else { 0.0 },
                max_this: cb!(g, UnitDef_getMaxThisUnit, id),
                has_dgun: cb!(g, UnitDef_canManualFire, id),
                kamikaze: cb!(g, UnitDef_isAbleToKamikaze, id),
                ..Default::default()
            };
            // a tape recorded before `power` was asked answers 0: the engine's own default for a def that sets none
            if d.power <= 0.0 {
                d.power = d.cost_m + d.cost_e / 60.0;
            }
            d.params = lt.params;
            d.shut = Shut::of(&d.name, d.param("deactivate_time").and_then(|v| v.parse().ok()));
            d.range_grows = d.param("rangexpscale").is_some();
            let mut fdir = [0.0f32; 3];
            cb!(g, UnitDef_FlankingBonus_getDir, id, fdir.as_mut_ptr());
            d.flank = crate::flank::FlankDef {
                mode: cb!(g, UnitDef_FlankingBonus_getMode, id),
                dir: fdir,
                min: cb!(g, UnitDef_FlankingBonus_getMin, id),
                max: cb!(g, UnitDef_FlankingBonus_getMax, id),
                add: cb!(g, UnitDef_FlankingBonus_getMobilityAdd, id),
            };
            d.commander = d.params.contains_key("iscommander");
            d.min_water = cb!(g, UnitDef_getMinWaterDepth, id);
            d.need_geo = cb!(g, UnitDef_isNeedGeo, id);
            d.floats = cb!(g, UnitDef_isFloater, id);
            d.in_water = d.floats
                || cb!(g, UnitDef_isAbleToHover, id)
                || d.min_water > 0.0;
            if let Some(c) = d
                .param("energyconv_capacity")
                .and_then(|s| s.parse::<f32>().ok())
            {
                d.upkeep_e += c;
            }
            // the engine's MoveData getters dereference the def's move type unchecked: aircraft (mobile, no ground
            // path) have none, and asking for it was a segfault at load (rs002/rs003)
            if cb!(g, UnitDef_isMoveDataAvailable, id) {
                d.path_type = cb!(g, UnitDef_MoveData_getPathType, id);
                d.max_slope = cb!(g, UnitDef_MoveData_getMaxSlope, id);
                d.move_xsize = cb!(g, UnitDef_MoveData_getXSize, id);
                d.max_depth = if d.in_water { f32::INFINITY } else { cb!(g, UnitDef_MoveData_getDepth, id) };
                d.slope_mod = cb!(g, UnitDef_MoveData_getSlopeMod, id);
                d.speed_class = cb!(g, UnitDef_MoveData_getSpeedModClass, id);
            } else {
                d.path_type = -1;
                d.speed_class = -1;
            }
            // mobile as the engine decides it (UnitDef::IsImmobileUnit): a move type or flight. canMove alone is not:
            // BAR's labs carry it, for their rally orders (rs008: no lab was a factory, none was ever built)
            d.mobile = d.path_type >= 0 || d.flies;
            // (the options read in the first pass: those outside the factions' trees are no option of theirs)
            d.options = lt.options.into_iter().filter(|o| want.contains(o)).collect();
            for m in 0..cb!(g, UnitDef_getWeaponMounts, id) {
                let wd = cb!(g, UnitDef_WeaponMount_getWeaponDef, id, m);
                if wd < 0 {
                    continue;
                }
                let mut w = read(wd);
                w.only_target = cb!(g, UnitDef_WeaponMount_getOnlyTargetCategory, id, m);
                w.arc = cb!(g, UnitDef_WeaponMount_getMaxAngleDif, id, m);
                let mut md = [0.0f32; 3];
                cb!(g, UnitDef_WeaponMount_getMainDir, id, m, md.as_mut_ptr());
                w.main_dir = if md == [0.0; 3] { [0.0, 0.0, 1.0] } else { md };
                if w.manual && d.has_dgun {
                    if d.dgun.as_ref().is_none_or(|o| o.reload > w.reload) {
                        d.dgun = Some(w);
                    }
                    continue;
                }
                if !w.shield {
                    if w.only_target & (cat_air | cats_air) != 0 {
                        d.range_air = d.range_air.max(w.range);
                    }
                    if w.only_target & (cat_surface | cat_under | cats_ground) != 0 {
                        d.range_ground = d.range_ground.max(w.range);
                        d.ground_mounts.push(m);
                    }
                }
                d.weapons.push(w);
            }
            // a unit armed only with stand-ins fires once a life: the crawling bomb's detonator is its blast, and the unit
            // is gone with it (armvader.lua: no `kamikaze` tag, so the engine's flag reads false; its weapons, a 0-damage
            // melee dummy and a 1000-damage detonator at range 1, are both `bogus`). Per reload, 13 Tumbleweeds read
            // `dps=2173` each and their front 40524 against our 6697 (self49 f=45007)
            if d.weapons.iter().any(|w| w.damages.iter().any(|&x| x > 0.0)) && d.weapons.iter().all(|w| w.bogus) {
                d.kamikaze = true;
            }
            let de = cb!(g, UnitDef_getDeathExplosion, id);
            if de >= 0 {
                let w = read(de);
                d.death_aoe = w.aoe;
                d.death_damage = w.damages.first().copied().unwrap_or(0.0);
            }
            all.push(d);
        }
        // the feature defs by name, read once, for the wrecks the unit defs name
        let fn_ = cb!(g, getFeatureDefs, std::ptr::null_mut(), 0).max(0);
        let mut fids = vec![0 as c_int; fn_ as usize];
        let fn_ = cb!(g, getFeatureDefs, fids.as_mut_ptr(), fn_).max(0) as usize;
        // the wrecks our defs leave, by name; the feature defs are read only until each is found
        let wrecks: Vec<String> = all.iter().map(|d| cstr(cb!(g, UnitDef_getWreckName, d.id))).collect();
        let mut missing: std::collections::BTreeSet<&str> = wrecks.iter().map(|w| w.as_str()).filter(|w| !w.is_empty()).collect();
        let mut by_fname: HashMap<String, c_int> = HashMap::default();
        // a slot the engine left unfilled stays 0, no def: `getFeatureDefs` counted 999 and wrote 998 ids, and
        // `FeatureDef_getName(0)` crashed the engine at load (gate05, tape_0 lines 114408-114411)
        for &f in fids[..fn_.min(fids.len())].iter().filter(|&&f| f > 0) {
            if missing.is_empty() {
                break;
            }
            let name = cstr(cb!(g, FeatureDef_getName, f));
            if missing.remove(name.as_str()) {
                by_fname.insert(name, f);
            }
        }
        for (d, w) in all.iter_mut().zip(&wrecks) {
            if let Some(&f) = by_fname.get(w) {
                d.wreck_m = g.fdef_res(f, rm);
            }
        }
        // the defs come in id order with gaps possible: index by id
        let maxid = all.iter().map(|d| d.id).max().unwrap_or(0).max(0) as usize;
        let mut by_id: Vec<Def> = (0..=maxid)
            // a gap (id 0 always: the engine's ids start at 1) has no move type: read as path type 0, the ground's
            // setup asked the engine the depth modifier of def 0, a null def, and the game crashed at load (rs276)
            .map(|i| Def {
                id: i as i32,
                path_type: -1,
                speed_class: -1,
                ..Default::default()
            })
            .collect();
        for d in all {
            let i = d.id as usize;
            by_id[i] = d;
        }
        g.log(&format!("[ANV-INIT] names of kinds: {named} of {n} known ({} in {})", names.len(), crate::names::FILE));
        // a build the game refuses is no option: BAR's Build Blocking gadget refuses every order for a def it blocks
        // (`AllowCommand` false, no word back) and publishes the block as our team's rules param `unitdef_blocked_<id>`
        // (its reasons: `terrain_wind` when the map's (windMin+windMax)/2 is under 5, `terrain_water`, modoptions).
        // Unread, Comet Catcher's wind 1-4 left the Wind Turbine an option: picked, ordered, never held and dropped
        // (gate06-10: 19 orders, none held; rs134: the commander's 15 times from 0:37 to 2:40). Read once, for each def
        // some builder can build: the map's blocks are set before the game starts. A block set later (a unit limit, the
        // geothermal vents counted at the first frame) still shows as a refused order (`refused`)
        let buildable: std::collections::BTreeSet<i32> = by_id.iter().flat_map(|d| d.options.iter().copied()).collect();
        let blocked: std::collections::BTreeSet<i32> = buildable
            .into_iter()
            .filter(|&o| {
                let (k, none) = (CString::new(format!("unitdef_blocked_{o}")).unwrap_or_default(), CString::default());
                !cstr(cb!(g, Team_getRulesParamString, g.team, k.as_ptr(), none.as_ptr())).is_empty()
            })
            .collect();
        for d in by_id.iter_mut() {
            d.options.retain(|o| !blocked.contains(o));
        }
        if !blocked.is_empty() {
            g.log(&format!(
                "[ANV-INIT] blocked by the game: {}",
                blocked.iter().map(|&o| by_id[o as usize].name.as_str()).collect::<Vec<_>>().join(",")
            ));
        }
        // a factory, as the engine makes one: an immobile builder whose builds are units that leave it (mobile); an
        // immobile builder with nothing or only buildings to build (a nano turret) places nothing of its own
        let mobile: Vec<bool> = by_id.iter().map(|d| d.mobile).collect();
        for d in by_id.iter_mut() {
            d.factory = d.builder
                && !d.mobile
                && d.options
                    .iter()
                    .any(|&o| mobile.get(o as usize).copied().unwrap_or(false));
        }
        let by_name = by_id
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.name.is_empty())
            .map(|(i, d)| (d.name.clone(), i))
            .collect();
        // the converter rate: the best energy-to-metal def the game has (BAR: energyconv_capacity energy/s buys
        // capacity x energyconv_efficiency metal/s)
        let e_per_m = by_id
            .iter()
            .filter_map(|d| {
                let eff = d.param("energyconv_efficiency")?.parse::<f32>().ok()?;
                (eff > 0.0).then_some(1.0 / eff)
            })
            .fold(f32::MAX, f32::min);
        // a game without a converter: the energy a typical unit costs per metal (the median over the defs) is what
        // energy is worth in metal there
        let e_per_m = if e_per_m < f32::MAX {
            e_per_m
        } else {
            let mut r: Vec<f32> = by_id
                .iter()
                .filter(|d| d.cost_m > 0.0)
                .map(|d| d.cost_e / d.cost_m)
                .collect();
            r.sort_by(|a, b| a.total_cmp(b));
            r.get(r.len() / 2).copied().unwrap_or(1.0).max(f32::EPSILON)
        };
        let weapon = by_id
            .iter()
            .flat_map(|d| d.weapons.iter().chain(d.dgun.iter()))
            .map(|w| (w.id, w.clone()))
            .collect();
        Defs {
            weapon,
            com_of,
            all: by_id,
            by_name,
            cat_air,
            cat_surface,
            cat_under,
            e_per_m,
            rez_e: cb!(g, Mod_getResurrectEnergyCostFactor),
            radar_cell: 8.0 * (1u32 << cb!(g, Mod_getRadarMipLevel).clamp(0, 6)) as f32,
            crowd: Default::default(),
            crowd_of: Default::default(),
            e_inc: 0.0,
            e_ours: 0.0,
            e_sto_theirs: 0.0,
            e_sto_ours: 0.0,
            landed: HashMap::default(),
            landed_def: HashMap::default(),
            landed_n: 0,
            crowd_n: 0,
            fires: Default::default(),
        }
    }

    /// The share of a weapon's def damage its shots land on an armour type, as measured so far. What was thought before counts as
    /// one shot more: a gun that missed its first is not worth nothing, it would never be aimed again
    pub fn landed_share(&self, w: &Weapon, t: &Def) -> f32 {
        let stood = self.landed.get(&(w.id, t.armor)).map_or(1.0, |l| (l.0 + 1.0) / (l.2 + 1.0));
        let thought = stood * dodge(w, t);
        // measured on this kind: what it lands is what it lands
        self.landed_def.get(&(w.id, t.id)).map_or(thought, |l| (l.0 + thought) / (l.1 + 1.0))
    }

    /// `salvos` shots measured: `dmg` landed by `weapon` on a unit of def `victim` over them. Returns the shots measured
    /// for that pair, its share now and the shots before, or None when the weapon is unknown or its def damage there is 0
    pub fn land(&mut self, weapon: i32, victim: i32, dmg: f32, salvos: f32) -> Option<(f32, f32, f32)> {
        let t = self.get(victim)?;
        let armor = t.armor;
        let w = self.weapon.get(&weapon).filter(|w| !w.manual)?;
        // a shot is the whole salvo: each of its projectiles lands as its own hit within the reload
        let hit = w.damages.get(armor).map(|h| h * w.salvo.max(1.0)).filter(|h| *h > 0.0)?;
        let ran = dodge(w, t);
        let d = self.landed_def.entry((weapon, victim)).or_insert((0.0, 0.0));
        d.0 += dmg / hit;
        d.1 += salvos;
        let l = self.landed.entry((weapon, armor)).or_insert((0.0, 0.0, 0.0));
        let was = l.1;
        l.0 += dmg / hit;
        l.1 += salvos;
        l.2 += ran * salvos;
        self.landed_n += 1;
        Some((l.1, l.0 / l.1, was))
    }

    pub fn get(&self, id: i32) -> Option<&Def> {
        self.all
            .get(id.max(0) as usize)
            .filter(|d| !d.name.is_empty())
    }
    /// What one of theirs shown as `seen` really is, told by the shot of `weapon` it hit us with: the kind that carries that
    /// weapon and is shown as `seen`. None when `seen` carries it itself, or nothing that does hides as it: a wall never
    /// fires, so it stays a wall. A player knows a Dragon's Maw by its flame; read on as Dragon's Teeth, #9322 stood at
    /// threat 0 and range 0 while it killed four Blitzes in 3 s (v1a79 f=28873-28957), 1,844 metal to such towers that game
    pub fn unmasked(&self, seen: i32, weapon: i32) -> Option<i32> {
        unmasked(&self.all, seen, weapon)
    }
    /// The kind of one of theirs coming into sight shown as `shown`, that we knew as `was`: still `was` when that kind hides
    /// as what is shown. Read afresh, Dragon's Maw #9765 was a wall again 13 s after its flame named it (v1a79 replayed,
    /// unmasked at f=34158 and again at f=34548)
    pub fn behind(&self, was: i32, shown: i32) -> i32 {
        behind(&self.all, was, shown)
    }
    pub fn by_name(&self, n: &str) -> Option<&Def> {
        self.by_name.get(n).map(|&i| &self.all[i])
    }
    pub fn id(&self, n: &str) -> i32 {
        self.by_name(n).map(|d| d.id).unwrap_or(-1)
    }

    /// Sustained damage per second unit `a` deals to unit `t`, from a's weapons against t's armour type, counting only
    /// the weapons whose target categories include t (no averages over armour classes, no manual fire).
    /// how a unit of `t` stands among its side (`crowd_of`), or as units do on the whole while none of it is seen
    pub fn crowd_for(&self, t: &Def) -> &Crowd {
        self.crowd_of.get(&t.id).unwrap_or(&self.crowd)
    }

    pub fn dps(&self, a: &Def, t: &Def) -> f32 {
        self.dps_n(a, t, 1.0)
    }

    /// Damage per second of `a` against `n` of `t` standing together: a blast also hits the others inside its radius
    /// (rs035: Levelers' shells killed Pawns in clumps; scored one target a shot, massed Pawns looked worth it).
    /// A commander's D-gun counts too: the AI fires it (rs124 9:48-10:26: BARb's commander killed 20 Pawns in sight,
    /// the attack reading `here=197` against `ours=3944` with the D-gun left out). A shot kills at most the target's
    /// health, and fires no faster than its reload nor than the energy income pays for it.
    pub fn dps_n(&self, a: &Def, t: &Def, n: f32) -> f32 {
        self.dps_paid(a, t, n, self.e_inc, self.e_sto_theirs)
    }

    /// `dps` for one of our own units: its manual-fire shots paid from the energy we have free for them (`e_ours`)
    /// Only the weapons that can land: a mobile foe at least as fast as us chooses the distance and stands at its own
    /// reach, so a weapon of ours shorter than that never fires (rs192 f=7845-8280: the commander fought a Thud, speed 45
    /// and reach 380 against its 37.5 and its laser 300 and D-Gun 250, on `dps=1410`; it closed to 393 and the Thud
    /// walked off, no shot of ours landed and no `[ANV-DGUN]` was fired all game). One slower than us, or a building,
    /// is closed on and every weapon counts.
    pub fn dps_ours(&self, a: &Def, t: &Def) -> f32 {
        self.dps_ours_at(a, t, 1.0, f32::INFINITY)
    }

    /// `dps_ours` on one now `dist` off, in a fight against `n` of them. A faster foe chooses its distance, but a weapon
    /// that reaches it where it stands lands now: read at the foe's own reach alone, a Leveler 293 off and inside the
    /// commander's 300 laser read `dps=0 t_kill=inf`, and the commander took its fire from 1887 hp to death without a
    /// shot (rs263 f=12330-12570). A manual weapon's store is spread over the whole fight, not paid again for each one
    /// killed in turn
    pub fn dps_ours_at(&self, a: &Def, t: &Def, n: f32, dist: f32) -> f32 {
        let reach = if t.mobile && t.speed >= a.speed {
            self.range_vs(t, a).min(dist)
        } else {
            0.0
        };
        self.dps_reach(a, t, n, self.e_ours, self.e_sto_ours, reach)
    }

    /// `dps_n` with the manual-fire shots paid from `e` energy a second
    pub fn dps_paid(&self, a: &Def, t: &Def, n: f32, e: f32, store: f32) -> f32 {
        self.dps_reach(a, t, n, e, store, 0.0)
    }

    /// `dps_paid` from the weapons that reach at least `reach`
    pub fn dps_reach(&self, a: &Def, t: &Def, n: f32, e: f32, store: f32, reach: f32) -> f32 {
        if reach <= 0.0 {
            if let Some(v) = self.fire(a, t, |f| f.volley.as_ref().map(|v| v.on(n))).flatten() {
                return v;
            }
        }
        // the D-gun is kept apart from the weapons (`Def::dgun`, for our own manual fire), so it is added here: left in
        // `weapons` alone it never counted, and BARb's commander read as its lasers (rs182 8:54-10:54: it killed 17 Pawns
        // in two attacks on it, one-shot hits of 6000-108000 in the capture, the attacks reading `keep=0.33-0.75`)
        a.weapons
            .iter()
            .chain(a.dgun.iter().filter(|_| a.commander))
            // a paralyzer kills nothing: its damage stuns while it stays above the target's health and wears off at
            // health/40 a second (Recoil `paralyzeDeclineRate`); the target lives. Counted as killing damage, the
            // Bladewing's 600 every 1.2 s read 500 dps and nine of them their best reply to every lab of ours, so both
            // sides of the in-memory game built an Aircraft Plant by 5:00 (us: three Banshees, 20% air at 6:00-10:00,
            // outside every same-map winner's army; sim gate 2026-12-11, `split=armvp 2xarmcv +armfav | them 9 +corbw`).
            // What the stun lends their killers is not weighed here (docs/wiki/models.md, *The world model*)
            .filter(|w| {
                !w.shield
                    && !w.paralyzer
                    && (!w.manual || a.commander)
                    && (w.only_target & t.category) != 0
                    && hits_where(w, t)
                    && !underwater_gun(a, w, t)
                    && w.range >= reach
            })
            .map(|w| {
                let hit = w.damages.get(t.armor).copied().unwrap_or(0.0)
                    * self.landed_share(w, t);
                if a.kamikaze {
                    // a unit that destroys itself to hit fires once a life: its damage spread over the fight it lives
                    // through under the fire of the n it meets, never per reload (rs233 f=23250: the Tumbleweed's one
                    // 1000-damage blast read `dps=4455`; the Advanced Bot Lab made 12 at 5800 energy each, 9 died to
                    // Guards and Thugs)
                    let incoming: f32 = n * t
                        .weapons
                        .iter()
                        .filter(|v| {
                            !v.shield
                                && !v.manual
                                && (v.only_target & a.category) != 0
                                && hits_where(v, a)
                        })
                        .map(|v| {
                            v.damages.get(a.armor).copied().unwrap_or(0.0)
                                * self.landed_share(v, a)
                                * v.salvo
                                / v.reload.max(1.0 / 30.0)
                        })
                        .sum::<f32>();
                    // and it must reach them first: across the range of their guns that hit it, at its own speed. A
                    // bomb killed sooner dies short of them and hits nothing; spread over its life alone, the more of
                    // them fired on it the shorter its life and the larger its damage a second - 13 Tumbleweeds read
                    // `dps=2173` each and the enemy front 40524 against our 6697, and an army 1.4-3.5x theirs stood at
                    // home 14:00-29:00 (self49 f=45007). The blast is the game's `selfdestructas` once a life
                    // (armvader.lua: both its weapons `bogus`, the detonator 1000 at range 1)
                    let life = a.health / incoming.max(f32::EPSILON);
                    let gun = t
                        .weapons
                        .iter()
                        .filter(|v| !v.shield && !v.manual && (v.only_target & a.category) != 0 && hits_where(v, a))
                        .map(|v| v.range)
                        .fold(0.0f32, f32::max);
                    let approach = (gun - w.range).max(0.0) / a.speed.max(f32::EPSILON);
                    let reached = if approach > 0.0 { (life / approach).min(1.0) } else { 1.0 };
                    let fight = life.max(approach).max(w.reload.max(1.0 / 30.0));
                    hit * w.salvo * reached / fight * splash(w, t, n, self.crowd_for(t))
                } else if w.manual {
                    // paid from the income, and from the store spread over the fight: the store holds store/cost shots
                    // once, and the fight lasts while the shooter lives under the fire of the n it fights (their plain
                    // weapons; a manual one would loop back here). Spread over one reload instead, a full store read
                    // as a D-gun firing every reload for good: rs211 f=22740 BARb's commander alone read 3222 of a
                    // `4799` front against their whole army of 1577, and the attack on it (ours 6433) turned to defend
                    let reload = w.reload.max(1.0 / 30.0);
                    let incoming: f32 = n * t
                        .weapons
                        .iter()
                        .filter(|v| {
                            !v.shield
                                && !v.manual
                                && (v.only_target & a.category) != 0
                                && hits_where(v, a)
                        })
                        .map(|v| {
                            v.damages.get(a.armor).copied().unwrap_or(0.0)
                                * self.landed_share(v, a)
                                * v.salvo
                                / v.reload.max(1.0 / 30.0)
                        })
                        .sum::<f32>();
                    let fight = (a.health / incoming.max(f32::EPSILON)).max(reload);
                    let rate = (1.0 / reload).min(if w.cost_e > 0.0 {
                        (e + store / fight) / w.cost_e
                    } else {
                        f32::MAX
                    });
                    hit.min(t.health) * w.salvo * rate * splash(w, t, n, self.crowd_for(t))
                } else {
                    // a shot kills at most what it hits: the rest of a heavy shot is lost in a small target, and the
                    // gun waits out its reload all the same. Counted in full, a slow heavy gun read its whole shot
                    // into every Pawn, and the cheap many that soak one shot a reload read as losing to it (owner,
                    // 2026-12-10: "banishers have a high reload time and the most effective method against them is spam")
                    let landed = if t.health > 0.0 { hit.min(t.health) } else { hit };
                    landed * w.salvo / w.reload.max(1.0 / 30.0) * splash(w, t, n, self.crowd_for(t))
                }
            })
            .sum()
    }
    /// What `dps_n(a, t, n)` adds up for any `n`, weapon by weapon; none for one whose rate is no plain fire (a manual gun paid
    /// from the energy, a unit that dies to hit): those are asked in full. The numbers are the same to the last bit
    fn volley(&self, a: &Def, t: &Def) -> Option<Volley> {
        if a.kamikaze || a.commander && (a.dgun.is_some() || a.weapons.iter().any(|w| w.manual)) {
            return None;
        }
        let shots = a.weapons.iter().filter(|w| {
            !w.shield && !w.paralyzer && !w.manual && (w.only_target & t.category) != 0 && hits_where(w, t) && !underwater_gun(a, w, t) && w.range >= 0.0
        });
        let crowd = self.crowd_for(t);
        Some(Volley(shots.map(|w| {
            let hit = w.damages.get(t.armor).copied().unwrap_or(0.0) * self.landed_share(w, t);
            let landed = if t.health > 0.0 { hit.min(t.health) } else { hit };
            let (room, mean) = blast(w, t, crowd);
            (landed * w.salvo / w.reload.max(1.0 / 30.0), room, mean)
        }).collect()))
    }

    /// The weapons of `a` that can hurt `t` where it stands (`hurts`), bombs left out: they have no reach of their own
    pub fn can_hit<'a>(&self, a: &'a Def, t: &'a Def) -> impl Iterator<Item = &'a Weapon> + 'a {
        a.weapons.iter().filter(move |w| w.kind != "AircraftBomb" && hurts(w, t))
    }

    /// `range_vs` against a target `dy` above the shooter: each weapon's reach at that height (Weapon::reach_at)
    pub fn range_vs_at(&self, a: &Def, t: &Def, dy: f32) -> f32 {
        self.can_hit(a, t).map(|w| w.reach_at(dy)).fold(0.0, f32::max)
    }

    /// The longest reach of a's weapons that can hit t. A bomb has none: the engine releases it over the target, so the
    /// bomber flies to what it hits whatever its weapon's range reads (rs089: a Crasher read as unable to fire on a
    /// Thunderbird - its range is shorter than the bomb's - `f=9870 corcrash #24554 ... us=248 them=0`, and three
    /// Crashers killed both Thunderbirds, the Banshee and the Construction Aircraft by 6:00)
    pub fn range_vs(&self, a: &Def, t: &Def) -> f32 {
        self.fire(a, t, |f| f.range).unwrap_or_else(|| self.longest(a, t))
    }

    /// How far from `t` a unit of `a` stands to fight it: of its guns' reaches the one where the metal it destroys a second
    /// (the guns that reach that far, `t`'s metal by its health) is most above `loses`, the metal it loses a second there to the
    /// fire of all of them; of equals the farthest. At its longest gun's reach before: a Juggernaut stood 950 from its foes with
    /// its rocket alone (167 damage a second) and its laser (1,375 at 900) silent, 2026-12-30 on Forge ("you are standing on
    /// the max range of his rocket dealing minimal damage and getting smashed by 3 targets in return")
    pub fn stand_range(&self, a: &Def, t: &Def, loses: impl Fn(f32) -> f32) -> f32 {
        let far = self.range_vs(a, t);
        let net = |r: f32| {
            self.dps_reach(a, t, 1.0, self.e_ours, self.e_sto_ours, r) * t.value(self.e_per_m) / t.health.max(f32::EPSILON)
                - loses(r)
        };
        let mut best: Option<(f32, f32)> = None;
        for r in self.can_hit(a, t).map(|w| w.range).filter(|r| *r < far) {
            let v = net(r);
            if best.is_none_or(|b| v > b.0 || (v == b.0 && r > b.1)) {
                best = Some((v, r));
            }
        }
        // one reach alone needs no weighing
        best.filter(|b| b.0 > net(far)).map_or(far, |b| b.1)
    }

    /// `range_vs`, read off the weapons
    fn longest(&self, a: &Def, t: &Def) -> f32 {
        self.can_hit(a, t).map(|w| w.range).fold(0.0, f32::max)
    }

    /// `read` of what `a` does to `t`, two of the loaded kinds (none for a def made elsewhere): worked out once until a shot is
    /// measured or the groups' spacing moves. A hunt weighs some 120 pairs of kinds for each group it tries, no two groups
    /// alike (v1a212's T3 to 30:00: 165,000 groups, 11 s), and labs, towers and attacks ask the same pairs
    fn fire<R>(&self, a: &Def, t: &Def, read: impl FnOnce(&Fire) -> R) -> Option<R> {
        let place = |d: &Def| {
            let at = (d as *const Def as usize).checked_sub(self.all.as_ptr() as usize)? / std::mem::size_of::<Def>();
            (at < self.all.len()).then_some(at)
        };
        let k = place(a)? * self.all.len() + place(t)?;
        let mut fires = self.fires.borrow_mut();
        let Fires { stamp, at, kept } = &mut *fires;
        let now = (self.landed_n, self.crowd_n, self.all.len());
        if *stamp != now {
            *stamp = now;
            at.resize(self.all.len() * self.all.len(), 0);
            for (k, _) in kept.drain(..) {
                at[k] = 0;
            }
        }
        if at[k] == 0 {
            kept.push((k, Fire { volley: self.volley(a, t), range: self.longest(a, t) }));
            at[k] = kept.len() as u32;
        }
        Some(read(&kept[at[k] as usize - 1].1))
    }
}

/// A torpedo runs in water and hits only what is in it: the engine's TorpedoLauncher takes no target on land, whatever its
/// target categories say (rs180 2:49 and rs177: the commander built Anemones - `armdl`, a depth-charge launcher, mask 16
/// against a Grunt's category 2042 - at the corner extractor against Cortex's land bots, `tower:armdl worth=3532`). A land
/// unit wading in shallow water can be hit there too; that is a place, not a def, and is left out.
/// A unit carrying a weapon that fires submerged beside one that doesn't fires the first only while it is under water,
/// at what is in water: on land its other weapon fires. The commander's underwater laser (armcomsealaser, 200 a second)
/// counted on land doubled its dps: rs190 f=23235-23700 `dps=392` against two Brutes, while the capture shows 3 shots of
/// that laser all game against 54 of armcomlaser (187.5 a second), every hit on the Brutes from armcomlaser; it fought
/// on `t_kill=4-8` from 1648 hp and died at 13:11.
pub fn underwater_gun(a: &Def, w: &Weapon, t: &Def) -> bool {
    w.submersed
        && !t.in_water
        && a.weapons
            .iter()
            .any(|o| !o.submersed && !o.shield && (o.only_target & t.category) != 0)
}

/// What one of our units fired at one target, and what of it landed there, weapon by weapon (its id): the shots counted when they are
/// fired, not when they hit. Counted by the hits, a shot that hit nothing was never seen: in v1a249 Negotiators read 0.63-1.0
/// of their damage and landed 0.23 of it with a foe in range, Tremors 0.43 and 0.09, Quakers, Pounders and Tzars about what they
/// read, and 34,050 metal of artillery killed 0.15 of its worth (owner, 2026-12-30: "you seem to love long range artillery")
#[derive(Clone, Debug, Default)]
pub struct Stint {
    /// the target's kind
    pub def: i32,
    /// the frame of the last shot counted
    pub shot: i32,
    pub fired: Vec<(i32, f32)>,
    pub dealt: Vec<(i32, f32)>,
}

impl Stint {
    /// The unit's last shot is of frame `shot` now: the salvos of each weapon since the last look, `guns` their ids and reloads
    /// in frames, a look every `pace` frames. Within two reloads, or two looks, it fired all the while; after a longer pause, once
    pub fn look(&mut self, shot: i32, pace: f32, guns: impl Iterator<Item = (i32, f32)>) {
        if shot <= self.shot {
            return;
        }
        let gap = shot.saturating_sub(self.shot) as f32;
        for (id, reload) in guns {
            let n = gap / reload.max(1.0);
            let n = if gap <= 2.0 * reload.max(pace) { n } else { n.min(1.0) };
            add(&mut self.fired, id, n);
        }
        self.shot = shot;
    }
}

/// `n` more for the weapon `id` in a short list by weapon
pub fn add(list: &mut Vec<(i32, f32)>, id: i32, n: f32) {
    match list.iter_mut().find(|x| x.0 == id) {
        Some(x) => x.1 += n,
        None => list.push((id, n)),
    }
}

/// The share of a shot that lands on a unit of `t` that runs, before any is measured on its kind: a shell that neither
/// hits at once nor tracks flies `range / speed` seconds while the target walks `t.speed` times that, and the shell lands
/// only on the part of its miss its body's radius and the blast cover. A building, a beam, a tracking missile or a target
/// whose miss the blast covers takes it all. Measured on the kind, `landed_def` replaces it.
/// The miss is the engine's: the gun leads the target by its run over the flight times k, drawn from 0 to 2 and pulled
/// to 1 by the predict boost (Recoil `CWeapon::GetLeadVec`, `predictSpeedMod`), so the lead misses by the run times
/// |k - 1|, on average half of it times (1 - boost); and it adds the target-move error times the speed in a random
/// direction of the unit ball, whose mean length across the ground is 3*pi/16 (the mean of sqrt(x^2 + z^2) over the
/// ball). Taken as the whole run, unled, a Rover read 0.43 of a Goliath's shells and its batch fired at the enemy's whole
/// fire over our army: 322 Rovers made after the Advanced Vehicle Plant, 52 of them killed by Goliaths, the Rovers
/// trading 1,026 for 7,844 (sim gk1); 80 in gl4, 26 for 2,553. The world model aims so (`play.rs` `fire`)
/// A beam's fade is in it too (`Weapon::fade`), at the length it fires over in a fight held at its reach (`range`, the
/// engine counting a target in reach by its body's edge with `targetBorder` 1): a Grunt's 215 on a Pawn 0.53 of its damage
pub fn dodge(w: &Weapon, t: &Def) -> f32 {
    let fade = if w.fade {
        w.min_intensity.max(1.0 - w.range / (2.0 * (w.range + t.radius * w.border.max(0.0))).max(f32::EPSILON))
    } else {
        1.0
    };
    fade * dodge_run(w, t)
}

/// What a second's fire of `w` at a target `dist` away costs those of ours beside it, in their worth: the shell comes down
/// somewhere within its blast and what the target runs while it flies, so each of ours in that circle is hit by the blast's
/// share of it. `ours`: how far from the target, body radius, health, worth, armour class. Our Tremors fired at Pawns in our
/// own base from 1,000 away and killed 2,490 metal of it (the game on Forge, 2026-12-30, 23:44-24:07; owner: "you are
/// tremoring your own base because there are some pawns in it, be careful"). The targets' side of it is `dps`, dodge counted
pub fn blast_costs(w: &Weapon, t: &Def, dist: f32, ours: impl Iterator<Item = (f32, f32, f32, f32, usize)>) -> f32 {
    if w.aoe <= 0.0 {
        return 0.0;
    }
    let run = if w.always_hits || !t.mobile || w.speed <= 0.0 { 0.0 } else { t.speed * w.flight(dist) };
    let circle = w.aoe + run;
    let share = (w.aoe / circle).powi(2);
    ours.filter(|o| o.0 <= circle + o.1)
        .map(|(_, _, hp, worth, armor)| {
            let dmg = w.damages.get(armor).or(w.damages.first()).copied().unwrap_or(0.0) * w.salvo / w.reload.max(1.0 / 30.0);
            share * dmg / hp.max(1.0) * worth
        })
        .sum()
}

/// `dodge` before a beam's fade: the share of the run the shot covers
///
/// A rocket is longer on its way than the gun leads for: it leaves slowly and some climb first (`Weapon::flight`), the lead is for the
/// whole way at full speed, and the target walks on in the seconds between. And a gun throws its shots off its own line (`scatter`).
/// Both left out, a Recluse's three rockets were taken to land whole on whatever walks: 40 % of them did, over 14 real games. Over
/// 3,242 guns and kinds in 75 real games the typical miss of this forecast fell from x2.8 to x2.0 for rocket salvos, x2.9 to x1.5 for
/// those that climb, x1.42 to x1.19 for laser bolts in salvos (runs/kept/scatter_check.py; owner, 2027-01-02: "are you miscalculating
/// recluse damage again?", "maybe add shot types like rocket salvo versus precise laser")
fn dodge_run(w: &Weapon, t: &Def) -> f32 {
    if w.always_hits || !t.mobile || w.speed <= 0.0 || t.speed <= 0.0 {
        return 1.0;
    }
    // the mean length across the ground of a random place in the unit ball
    let ball = 3.0 * std::f32::consts::PI / 16.0;
    let led = w.range / w.speed;
    let run = t.speed * led * 0.5 * (1.0 - w.boost.clamp(0.0, 1.0)) + w.move_err * t.speed * ball;
    let late = t.speed * (w.flight(w.range) - led).max(0.0);
    let miss = (run + late).hypot(w.scatter * w.range * ball);
    ((t.radius + w.aoe) / miss.max(f32::EPSILON)).min(1.0)
}

impl Weapon {
    /// The seconds a shot is on its way to a place `dist` off: a starburst's climb, then from the speed it has by then up to `speed`
    pub fn flight(&self, dist: f32) -> f32 {
        let full = self.speed.max(f32::EPSILON);
        if self.accel <= 0.0 {
            return self.climb + dist / full;
        }
        let v = (self.start + self.accel * self.climb).min(full);
        let up = (full - v) / self.accel;
        let ran = (v + full) / 2.0 * up;
        self.climb + if ran >= dist { ((v * v + 2.0 * self.accel * dist).sqrt() - v) / self.accel } else { up + (dist - ran) / full }
    }
}

/// Whether a shot of `w` can hurt `t` at all: no shield and nothing fired by hand, a kind of target the game lets it aim at
/// (a submarine's torpedo takes everything but hovercraft), where that target is (`hits_where`), and damage to its armour
pub fn hurts(w: &Weapon, t: &Def) -> bool {
    !w.shield
        && !w.manual
        && (w.only_target & t.category) != 0
        && hits_where(w, t)
        && w.damages.get(t.armor).copied().unwrap_or(0.0) > 0.0
}

/// Whether `w` reaches the element `t` is in: a torpedo hits only what is in water, and a D-gun's ball rolls along the ground,
/// under whatever flies, though the game lets the commander aim at it. Of 2,685 D-gun orders of ours at ground units in the
/// recorded games to v1a252, 74 % killed their target within 3 s; of 1,079 at aircraft 7 %, each for 500 energy
pub fn hits_where(w: &Weapon, t: &Def) -> bool {
    match w.kind.as_str() {
        "TorpedoLauncher" => t.in_water,
        "DGun" => !t.flies,
        _ => true,
    }
}

/// How many others stand round one unit, by how far they are: `at[i]` within 4 * i^2 elmos (to 1,024, a nuke's blast), none within `clear`.
/// A blast's room was its area over the square of the median gap to the nearest neighbour, as if the whole group stood that tight all
/// round. Groups are strings and clusters: within 50 elmos 0.7 others stood where it took 0.9, within 110 2.4 where it took 8.0, within 140
/// 3.3 where it took 13.6 (true places, v1a272 and v1a273 10:00 on, runs/kept/crowd_check.py). So the wider a blast the more it was overpriced:
/// a Fatboy read 96-445 damage a second where a shell of its that landed did 1.04 of its 114 in all (1,915 shells), and Fatboys were 68 % of
/// our army's metal (runs/air2 35:40; owner, 2027-01-02: "now you have nothing but fatboys")
#[derive(Clone, Debug, PartialEq)]
pub struct Crowd {
    pub clear: f32,
    pub at: [f32; 17],
}

impl Default for Crowd {
    /// not measured: as many as there is ground for
    fn default() -> Self {
        Crowd { clear: 0.0, at: [f32::INFINITY; 17] }
    }
}

impl Crowd {
    /// Each `gap` from the next all round: nobody nearer, and beyond it one to each square of the gap
    pub fn apart(gap: f32) -> Self {
        let cell = (gap * gap).max(f32::EPSILON);
        Crowd { clear: gap, at: std::array::from_fn(|i| std::f32::consts::PI * (4 * i * i).pow(2) as f32 / cell) }
    }

    /// The mean over units that have others at these distances, `units` of them
    pub fn of(dists: impl Iterator<Item = f32>, units: usize) -> Self {
        let mut at = [0.0f32; 17];
        for d in dists {
            let i = (d.max(0.0).sqrt() / 2.0).ceil() as usize;
            if let Some(x) = at.get_mut(i) {
                *x += 1.0 / units.max(1) as f32;
            }
        }
        for i in 1..at.len() {
            at[i] += at[i - 1];
        }
        Crowd { clear: 0.0, at }
    }

    /// How many others stand within `r`
    pub fn within(&self, r: f32) -> f32 {
        if r <= self.clear {
            return 0.0;
        }
        let i = ((r / 4.0).sqrt() as usize).min(self.at.len() - 2);
        if self.at[i + 1].is_infinite() {
            return f32::INFINITY;
        }
        let (a, b) = ((4 * i * i) as f32, (4 * (i + 1) * (i + 1)) as f32);
        self.at[i] + (self.at[i + 1] - self.at[i]) * ((r - a) / (b - a)).clamp(0.0, 1.0)
    }
}

/// Targets one shot of `w` damages, in whole-hit equivalents, among `n` of `t` packed footprint to footprint (a group
/// that moves and fights together - the worst case a player sees): the one hit, plus the others whose footprints fit in
/// the blast (an engine square is 8 elmos), each taking the engine's falloff averaged over the blast's disc.
pub fn splash(w: &Weapon, t: &Def, n: f32, crowd: &Crowd) -> f32 {
    // (one alone is hit alone: nothing to work out)
    if n <= 1.0 {
        return 1.0;
    }
    let (room, mean) = blast(w, t, crowd);
    hits(room, mean, n)
}

/// How many times its one hit a shot does among `n`, where its blast holds `room` of them and lands `mean` of itself on each
fn hits(room: f32, mean: f32, n: f32) -> f32 {
    let inside = room.min(n);
    if n <= 1.0 || inside <= 1.0 {
        return 1.0;
    }
    1.0 + (inside - 1.0) * mean
}

/// A unit's plain fire on one kind (`Defs::volley`): each weapon's damage a second on one target, how many of them its blast
/// has room for and the share it lands on each of those
#[derive(Debug, Default)]
struct Volley(Vec<(f32, f32, f32)>);

impl Volley {
    /// The damage a second against `n` standing together (`Defs::dps_n`)
    pub fn on(&self, n: f32) -> f32 {
        self.0.iter().map(|&(one, room, mean)| one * hits(room, mean, n)).sum()
    }
}

/// What one kind does to another: its plain fire (`Defs::volley`) and its longest reach (`Defs::range_vs`)
struct Fire {
    volley: Option<Volley>,
    range: f32,
}

/// The pairs of kinds asked about (`Defs::fire`): for each pair its place in `kept` (from 1), and what they hold for
#[derive(Default)]
struct Fires {
    stamp: (u64, u32, usize),
    at: Vec<u32>,
    kept: Vec<(usize, Fire)>,
}

/// How many of `t` a blast of `w` has room for (0: it hits its target alone), and the share of its damage it lands on each
/// Lightning that jumps (`Weapon::jumps`) reaches as many as stand in its jump, up to its number, and lands its share on each. A Welder's was
/// 9 % of its damage in v1a269 (weapon -7, `tools/real_fire.py`); a Thor's goes to five
fn blast(w: &Weapon, t: &Def, crowd: &Crowd) -> (f32, f32) {
    const SQUARE: f32 = 8.0;
    let [many, far, share] = w.jumps;
    if many > 0.0 {
        let near = blast(&Weapon { aoe: far, edge: 1.0, jumps: [0.0; 3], ..w.clone() }, t, crowd).0;
        return (near.min(1.0 + many), share);
    }
    if w.aoe <= 0.0 {
        return (0.0, 0.0);
    }
    // a unit takes its footprint, or the ground its group leaves it when measured: packed footprint to footprint, a
    // Pounder's shell (aoe 72) read as hitting 63 Pawns and one Pounder as dps=1037 against an Incisor's 93 (rs097:
    // `f=16200 [ANV-ARMY] defend kept ... enemy=18416 ... corlevlrx10.0(dps=1037 ...)` while their army was 2310 -
    // 572 defends, 1 raid, with the larger army from 2:00 to 8:00)
    // (Recoil's explosion reaches a unit by its body's edge), and never more than stand there footprint to footprint
    let cell = (t.xsize.max(1) * t.zsize.max(1)) as f32 * SQUARE * SQUARE;
    let room = (1.0 + crowd.within(w.aoe + t.radius)).min(std::f32::consts::PI * w.aoe * w.aoe / cell);
    if room <= 1.0 {
        return (room, 0.0);
    }
    // the mean over the disc of (R - r)/(R - r e), weighted by the ring's area 2 pi r dr / (pi R^2): midpoint rule
    let steps = 64; // quadrature points: the integrand is smooth, 64 midpoints are exact to f32 for every edge in [0, 1)
    let mean = (0..steps)
        .map(|i| {
            let x = (i as f32 + 0.5) / steps as f32; // r / R
            2.0 * x * (1.0 - x) / (1.0 - x * w.edge).max(f32::EPSILON) / steps as f32
        })
        .sum::<f32>();
    (room, mean)
}

/// `Defs::behind` over the kinds `all`.
fn behind(all: &[Def], was: i32, shown: i32) -> i32 {
    if shown > 0 && all.iter().any(|d| d.id == was && d.decoy == shown) { was } else { shown }
}

/// `Defs::unmasked` over the kinds `all`.
fn unmasked(all: &[Def], seen: i32, weapon: i32) -> Option<i32> {
    let fires = |d: &Def| d.weapons.iter().any(|w| w.id == weapon);
    if seen <= 0 || all.iter().any(|d| d.id == seen && fires(d)) {
        return None;
    }
    all.iter().find(|d| d.decoy == seen && fires(d)).map(|d| d.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 1 a wall, 2 a flame tower shown as it, 3 a plain gun; weapons 7 (the flame) and 8 (the gun's)
    fn masked() -> Vec<Def> {
        let d = |id: i32, name: &str, decoy: i32, w: Option<i32>| Def {
            id,
            name: name.into(),
            decoy,
            weapons: w.map(|id| Weapon { id, ..Default::default() }).into_iter().collect(),
            ..Default::default()
        };
        vec![Def::default(), d(1, "wall", 0, None), d(2, "maw", 1, Some(7)), d(3, "gun", 0, Some(8))]
    }
    /// A wall whose flame hit us is the tower that hides as one (v1a79 #9322, read at threat 0 while it killed Blitzes).
    #[test]
    fn a_wall_that_fires_is_the_tower_behind_it() {
        assert_eq!(unmasked(&masked(), 1, 7), Some(2));
    }
    /// Known by its flame, it stays the tower when it comes back into sight shown as a wall (v1a79 #9765); anything else is
    /// what it is shown as, and one never known is the wall it looks like.
    #[test]
    fn a_wall_known_for_a_tower_stays_one() {
        let defs = masked();
        assert_eq!(behind(&defs, 2, 1), 2);
        assert_eq!(behind(&defs, 2, 3), 3);
        assert_eq!(behind(&defs, -1, 1), 1);
        assert_eq!(behind(&defs, 3, 1), 1);
        assert_eq!(behind(&defs, 2, -1), -1);
    }
    /// The opposite: a weapon nothing hidden as a wall carries leaves the wall one, and a gun known for its own is kept.
    #[test]
    fn a_wall_is_no_tower_without_its_shot() {
        let defs = masked();
        assert_eq!(unmasked(&defs, 1, 8), None);
        assert_eq!(unmasked(&defs, 1, -1), None);
        assert_eq!(unmasked(&defs, 3, 8), None);
        assert_eq!(unmasked(&defs, 3, 7), None);
        assert_eq!(unmasked(&defs, -1, 7), None);
    }
    /// A torpedo as the game defines a submarine's (`onlytargetcategory = "NOTHOVER"`, armsub.lua): bit 1 is NOTHOVER
    fn torpedo() -> Weapon {
        Weapon { kind: "TorpedoLauncher".into(), only_target: 1, range: 500.0, damages: vec![100.0], ..Default::default() }
    }
    /// A target of the category bits `category`, in water or not
    fn target(category: i32, in_water: bool) -> Def {
        Def { category, in_water, ..Default::default() }
    }
    /// The owner, 2026-12-23: "a submarine cannot attack a hovercraft". It floats over the water the torpedo runs in, so
    /// only its category (HOVER, bit 2) keeps it safe.
    #[test]
    fn a_submarine_cannot_hurt_a_hovercraft() {
        assert!(!hurts(&torpedo(), &target(2, true)));
    }
    /// The opposite: the same torpedo hurts a ship, and nothing that stands on land.
    #[test]
    fn a_submarine_hurts_a_ship_and_nothing_on_land() {
        assert!(hurts(&torpedo(), &target(1, true)));
        assert!(!hurts(&torpedo(), &target(1, false)));
    }
    /// v1a252: seven of twelve D-gun orders went to Noctuas and Mosquitos overhead and killed none. The opposite: it still takes
    /// what stands on the ground, and a gun that isn't a D-gun still takes what flies
    #[test]
    fn a_dgun_hits_nothing_that_flies() {
        let (dgun, laser) = (Weapon { kind: "DGun".into(), ..Default::default() }, Weapon { kind: "BeamLaser".into(), ..Default::default() });
        let (plane, bot) = (Def { flies: true, ..Default::default() }, Def::default());
        assert!(!hits_where(&dgun, &plane));
        assert!(hits_where(&dgun, &bot) && hits_where(&laser, &plane));
    }
    /// The kept fire of a pair (`volley`) is `dps_n` to the last bit, for any number of them. The opposite: a commander's manual
    /// gun, paid from the energy, is not kept
    #[test]
    fn a_volley_is_the_full_count() {
        let gun = |aoe: f32, damage: f32| Weapon { aoe, damages: vec![damage], range: 300.0, reload: 0.7, salvo: 3.0, only_target: 1, edge: 0.3, ..Default::default() };
        let t = Def { id: 2, category: 1, health: 370.0, xsize: 2, zsize: 2, radius: 12.0, ..Default::default() };
        let a = Def { id: 1, weapons: vec![gun(0.0, 11.0), gun(96.0, 45.0), gun(20.0, 900.0)], ..Default::default() };
        let d = Defs::default();
        let v = d.volley(&a, &t).unwrap();
        for n in [0.5, 1.0, 2.5, 7.0, 300.0] {
            assert_eq!(v.on(n).to_bits(), d.dps_n(&a, &t, n).to_bits(), "{n}");
        }
        assert!(v.on(7.0) > v.on(1.0));
        assert!(d.volley(&Def { commander: true, dgun: Some(gun(0.0, 1.0)), ..a.clone() }, &t).is_none());
    }

    /// Forge, 24:04: a Tremor 1,000 from a Pawn that runs between our wind turbines and Solars costs us more than it does
    /// them. The opposite: the same Pawn in the open, or our base beside a fast shot from near by, is fired at
    #[test]
    fn a_slow_blast_is_not_fired_into_our_own_base() {
        let pawn = Def { mobile: true, speed: 87.0, radius: 15.0, ..Default::default() };
        let tremor = Weapon { aoe: 105.0, speed: 420.0, reload: 0.5, salvo: 1.0, damages: vec![200.0], ..Default::default() };
        let ours = [(60.0, 24.0, 200.0, 45.0, 0), (120.0, 24.0, 200.0, 45.0, 0), (150.0, 40.0, 350.0, 150.0, 0), (200.0, 40.0, 350.0, 150.0, 0)];
        // a Pawn of 54 metal and 370 health, a shell in five landing on it as it runs
        let gain = 0.2 * 400.0 / 370.0 * 54.0;
        assert!(blast_costs(&tremor, &pawn, 1000.0, ours.into_iter()) > gain);
        assert_eq!(blast_costs(&tremor, &pawn, 1000.0, ours.into_iter().map(|o| (o.0 + 400.0, o.1, o.2, o.3, o.4))), 0.0);
        let cannon = Weapon { aoe: 24.0, speed: 500.0, reload: 1.5, salvo: 1.0, damages: vec![60.0], ..Default::default() };
        assert!(blast_costs(&cannon, &pawn, 250.0, ours.into_iter()) < 40.0 / 370.0 * 54.0);
    }

    /// Lightning jumps to two more at a third each, however many stand there; to nobody where they stand apart, and a gun that doesn't jump hits one
    #[test]
    fn lightning_jumps_to_a_few() {
        let t = Def { xsize: 2, zsize: 2, ..Default::default() };
        let welder = Weapon { aoe: 8.0, jumps: [2.0, 60.0, 0.33], ..Default::default() };
        assert!((splash(&welder, &t, 10.0, &Crowd::default()) - 1.66).abs() < 1e-3);
        assert_eq!(splash(&welder, &t, 1.0, &Crowd::default()), 1.0);
        assert_eq!(splash(&welder, &t, 10.0, &Crowd::apart(300.0)), 1.0);
        assert_eq!(splash(&Weapon::default(), &t, 10.0, &Crowd::default()), 1.0);
    }
    #[test]
    fn splash_falloff_means() {
        let t = Def {
            xsize: 2,
            zsize: 2,
            ..Default::default()
        };
        let mut w = Weapon {
            aoe: 0.0,
            ..Default::default()
        };
        assert_eq!(splash(&w, &t, 10.0, &Crowd::default()), 1.0);
        // a blast covering every one of 1000: 1 + 999 x the disc's mean falloff, 1/3 at edge 0, 1 at edge 1 (no falloff)
        w.aoe = 1000.0;
        assert!(((splash(&w, &t, 1000.0, &Crowd::default()) - 1.0) / 999.0 - 1.0 / 3.0).abs() < 1e-3);
        w.edge = 1.0;
        assert!(((splash(&w, &t, 1000.0, &Crowd::default()) - 1.0) / 999.0 - 1.0).abs() < 1e-3);
    }
    /// A Fatboy's blast of 140 on a string of units 50 apart hits the few that stand in it, not the disc full of them the gap to the next
    /// told of (24); a clump is hit as a clump, and a small blast reads as it did
    #[test]
    fn a_wide_blast_hits_who_stands_in_it() {
        let t = Def { xsize: 2, zsize: 2, radius: 10.0, ..Default::default() };
        let shell = |aoe| Weapon { aoe, edge: 1.0, ..Default::default() };
        // twenty in a line, 50 apart
        let line: Vec<f32> = (0..20i32).flat_map(|i| (0..20i32).filter(move |j| *j != i).map(move |j| ((i - j).abs() * 50) as f32)).collect();
        let crowd = Crowd::of(line.into_iter(), 20);
        let wide = splash(&shell(140.0), &t, 20.0, &crowd);
        // (6.4 by the line itself; the steps of `Crowd::at` read a little under)
        assert!((4.5..7.0).contains(&wide), "{wide}");
        assert!(splash(&shell(20.0), &t, 20.0, &crowd) < 1.5);
        // all of twenty within 30 of each other: all hit
        let clump = Crowd::of((0..20 * 19).map(|_| 30.0), 20);
        assert!(splash(&shell(140.0), &t, 20.0, &clump) > 19.9);
        // where a line-up keeps them a blast and a body apart, one
        assert_eq!(splash(&shell(140.0), &t, 20.0, &Crowd::apart(150.0)), 1.0);
    }

    /// A Recluse's rocket leaves at 80 and gains 70 a second: 3 s to its reach of 575, not the 1.3 its gun leads for, and a walking Grunt
    /// is out of its blast by then (40 % of its shots landed, 14 real games). The same rocket takes a building whole, and one that tracks
    /// or leaves at full speed is led as before; a gun's own scatter takes its part too
    #[test]
    fn a_slow_rocket_comes_where_its_target_was() {
        let rocket = Weapon { range: 575.0, speed: 450.0, start: 80.0, accel: 70.0, aoe: 50.0, move_err: 0.2, ..Default::default() };
        let grunt = Def { mobile: true, speed: 82.0, radius: 15.0, ..Default::default() };
        assert!((rocket.flight(575.0) - 3.07).abs() < 0.02, "{}", rocket.flight(575.0));
        let lands = dodge_run(&rocket, &grunt);
        assert!((0.25..0.5).contains(&lands), "{lands}");
        assert_eq!(dodge_run(&rocket, &Def { mobile: false, ..grunt.clone() }), 1.0);
        assert_eq!(dodge_run(&Weapon { always_hits: true, ..rocket.clone() }, &grunt), 1.0);
        let quick = Weapon { start: 0.0, accel: 0.0, ..rocket.clone() };
        assert!(dodge_run(&quick, &grunt) > 0.95);
        assert!(dodge_run(&Weapon { scatter: 0.3, ..quick }, &grunt) < 0.75);
        // a climb of 2 s comes on top
        assert!((Weapon { climb: 2.0, accel: 0.0, ..rocket }.flight(450.0) - 3.0).abs() < 1e-3);
    }

    /// A Prowler's shot is its 14 pellets at once; a gun of one projectile, or a burst of three, is as before
    #[test]
    fn a_shotgun_counts_every_pellet() {
        assert_eq!(salvo(1, 14), 14.0);
        assert_eq!(salvo(1, 1), 1.0);
        assert_eq!(salvo(3, 1), 3.0);
        assert_eq!(salvo(0, 0), 1.0);
    }
    #[test]
    fn underwater_gun_only_in_water() {
        // the commander's two lasers as rs190's `[ANV-DEF] armcom` reads them: armcomlaser d75 t0.40, armcomsealaser
        // d200 t1.00 firing submerged; a Brute on land, a Tidal in water
        let laser = Weapon {
            damages: vec![75.0],
            reload: 0.4,
            salvo: 1.0,
            only_target: 1,
            ..Default::default()
        };
        let sea = Weapon {
            damages: vec![200.0],
            reload: 1.0,
            salvo: 1.0,
            only_target: 1,
            submersed: true,
            ..Default::default()
        };
        let com = Def {
            weapons: vec![laser, sea],
            ..Default::default()
        };
        let brute = Def {
            category: 1,
            health: 2000.0,
            ..Default::default()
        };
        let tidal = Def {
            category: 1,
            health: 2000.0,
            in_water: true,
            ..Default::default()
        };
        let defs = Defs {
            com_of: Default::default(),
            all: vec![],
            by_name: Default::default(),
            cat_air: 0,
            cat_surface: 0,
            cat_under: 0,
            e_per_m: 1.0,
            rez_e: 0.0,
            radar_cell: 8.0,
            crowd: Default::default(),
            crowd_of: Default::default(),
            e_inc: 0.0,
            e_ours: 0.0,
            e_sto_theirs: 0.0,
            e_sto_ours: 0.0,
            landed: Default::default(),
            landed_def: Default::default(),
            landed_n: 0,
            crowd_n: 0,
            fires: Default::default(),
            weapon: Default::default(),
        };
        assert!((defs.dps(&com, &brute) - 187.5).abs() < 1e-3);
        assert!((defs.dps(&com, &tidal) - 387.5).abs() < 1e-3);
        // a submarine's only weapon fires submerged and is its gun everywhere it can hit
        let sub = Def {
            weapons: vec![com.weapons[1].clone()],
            ..Default::default()
        };
        assert!((defs.dps(&sub, &brute) - 200.0).abs() < 1e-3);
    }
    /// Forge, 2026-12-30: a Juggernaut before three Fatboys (reach 700) fires from 900, where its laser reaches, not from 950
    /// with its rocket alone. The opposite: before one alone it walks on, its fire at 590 paying more than that gun costs it;
    /// and a unit whose short gun adds less than the fire it walks into, or that has one gun, keeps its whole reach
    #[test]
    fn a_unit_stands_where_its_strongest_guns_reach() {
        let gun = |range: f32, damage: f32, reload: f32| Weapon { range, reload, salvo: 1.0, only_target: 1, damages: vec![damage], ..Default::default() };
        let unit = |health: f32, metal: f32, weapons: Vec<Weapon>| Def { category: 1, mobile: true, speed: 37.0, health, cost_m: metal, weapons, ..Default::default() };
        let defs = Defs { e_per_m: 60.0, ..Default::default() };
        // what `n` guns of `reach` and `dps` cost a unit of this health and metal a second
        let under = |n: f32, reach: f32, dps: f32, health: f32, metal: f32| move |r: f32| if r <= reach { n * dps * metal / health } else { 0.0 };
        let juggernaut = unit(149_000.0, 29_000.0, vec![gun(590.0, 165.0, 1.4), gun(900.0, 5500.0, 4.0), gun(950.0, 1000.0, 6.0)]);
        let fatboy = unit(7_000.0, 1_400.0, vec![gun(700.0, 800.0, 7.0)]);
        assert_eq!(defs.stand_range(&juggernaut, &fatboy, under(3.0, 700.0, 800.0 / 7.0, 149_000.0, 29_000.0)), 900.0);
        assert_eq!(defs.stand_range(&juggernaut, &fatboy, under(1.0, 700.0, 800.0 / 7.0, 149_000.0, 29_000.0)), 590.0);
        let mace = unit(1_000.0, 130.0, vec![gun(380.0, 100.0, 1.0)]);
        assert_eq!(defs.stand_range(&mace, &fatboy, under(1.0, 700.0, 800.0 / 7.0, 1_000.0, 130.0)), 380.0);
        let light = unit(500.0, 400.0, vec![gun(300.0, 20.0, 1.0), gun(600.0, 60.0, 1.0)]);
        let heavy = unit(4_000.0, 400.0, vec![gun(400.0, 200.0, 1.0)]);
        assert_eq!(defs.stand_range(&light, &heavy, under(1.0, 400.0, 200.0, 500.0, 400.0)), 600.0);
    }
    #[test]
    fn dgun_paid_from_income_and_store() {
        // their commander's D-gun as corcom reads: d99999 reload 0.9 cost 500 e; their commander's storage 500 read full
        // (rs191 f=18030: one shot a reload against our Pawns), the income 150/s; a Pawn of 370 hp
        let dgun = Weapon {
            damages: vec![99999.0],
            reload: 0.9,
            salvo: 1.0,
            only_target: 1,
            manual: true,
            cost_e: 500.0,
            ..Default::default()
        };
        let com = Def {
            commander: true,
            dgun: Some(dgun),
            ..Default::default()
        };
        let pawn = Def {
            category: 1,
            health: 370.0,
            ..Default::default()
        };
        let mut defs = Defs {
            com_of: Default::default(),
            all: vec![],
            by_name: Default::default(),
            cat_air: 0,
            cat_surface: 0,
            cat_under: 0,
            e_per_m: 1.0,
            rez_e: 0.0,
            radar_cell: 8.0,
            crowd: Default::default(),
            crowd_of: Default::default(),
            e_inc: 150.0,
            e_ours: 0.0,
            e_sto_theirs: 500.0,
            e_sto_ours: 0.0,
            landed: Default::default(),
            landed_def: Default::default(),
            landed_n: 0,
            crowd_n: 0,
            fires: Default::default(),
            weapon: Default::default(),
        };
        // (150 + 500/0.9)/500 = 1.41 shots a second, capped at one a reload: 370/0.9
        assert!((defs.dps(&com, &pawn) - 370.0 / 0.9).abs() < 1e-2);
        // from the income alone: 0.3 shots a second
        defs.e_sto_theirs = 0.0;
        assert!((defs.dps(&com, &pawn) - 370.0 * 0.3).abs() < 1e-2);
        // ours with nothing free and an empty store: no shot (rs190)
        assert!(defs.dps_ours(&com, &pawn).abs() < 1e-6);
    }

    #[test]
    fn ours_only_from_weapons_that_land() {
        // rs192 f=7845: our commander (speed 37.5, laser 300) against a Thud (speed 45, reach 380) - the Thud stands at
        // its reach and the laser never fires; against one slower than us the laser counts
        let laser = Weapon {
            damages: vec![100.0],
            reload: 1.0,
            salvo: 1.0,
            only_target: 1,
            range: 300.0,
            ..Default::default()
        };
        let cannon = Weapon {
            damages: vec![100.0],
            reload: 1.0,
            salvo: 1.0,
            only_target: 1,
            range: 380.0,
            ..Default::default()
        };
        let com = Def {
            category: 1,
            commander: true,
            mobile: true,
            speed: 37.5,
            weapons: vec![laser],
            ..Default::default()
        };
        let mut thud = Def {
            category: 1,
            health: 1000.0,
            mobile: true,
            speed: 45.0,
            weapons: vec![cannon],
            ..Default::default()
        };
        let defs = Defs {
            com_of: Default::default(),
            all: vec![],
            by_name: Default::default(),
            cat_air: 0,
            cat_surface: 0,
            cat_under: 0,
            e_per_m: 1.0,
            rez_e: 0.0,
            radar_cell: 8.0,
            crowd: Default::default(),
            crowd_of: Default::default(),
            e_inc: 0.0,
            e_ours: 0.0,
            e_sto_theirs: 0.0,
            e_sto_ours: 0.0,
            landed: Default::default(),
            landed_def: Default::default(),
            landed_n: 0,
            crowd_n: 0,
            fires: Default::default(),
            weapon: Default::default(),
        };
        assert!(defs.dps_ours(&com, &thud).abs() < 1e-6);
        // it stands inside our reach: the laser is hitting it now (v1a177 f=11385, a Pounder). The opposite: just past it,
        // nothing of ours lands
        assert!((defs.dps_ours_at(&com, &thud, 1.0, 290.0) - 100.0).abs() < 1e-3);
        assert!(defs.dps_ours_at(&com, &thud, 1.0, 358.0).abs() < 1e-6);
        thud.speed = 30.0;
        assert!((defs.dps_ours(&com, &thud) - 100.0).abs() < 1e-3);
    }
}

#[cfg(test)]
mod place_tests {
    use super::Def;

    /// A Solar and a store go up beside the builder; a tower, a radar, a jammer and a wall do not, nor does an extractor
    /// that stores metal too
    #[test]
    fn only_what_makes_or_stores_goes_anywhere() {
        let kind = |f: fn(&mut Def)| {
            let mut d = Def::default();
            f(&mut d);
            d.does_same_anywhere()
        };
        assert!(kind(|d| d.upkeep_e = -20.0) && kind(|d| d.storage_m = 3000.0) && kind(|d| d.wind_gen = 25.0));
        assert!(!kind(|d| d.range_ground = 430.0) && !kind(|d| d.radar = 2100.0) && !kind(|d| d.jammer = 500.0) && !kind(|_| ()));
        assert!(!kind(|d| (d.extracts, d.storage_m) = (0.001, 50.0)));
    }
}

#[cfg(test)]
mod shut_tests {
    use super::{Closed, Def, Shut};

    fn solar(name: &str) -> Shut {
        Shut::of(name, Some(8.0)).expect("a Solar")
    }

    /// The table against the game's own unit files: each basic Solar's wait and armour are theirs. The opposite: no
    /// advanced Solar closes, whatever wait it is given
    #[test]
    fn the_table_is_the_games() {
        assert!(crate::build::offline_files(), "no unit files");
        for n in ["armsolar", "corsolar", "legsolar"] {
            let (wait, takes) = crate::build::offline_shut(n).expect(n);
            let s = Shut::of(n, Some(wait)).expect(n);
            assert_eq!((s.wait, s.takes), (8.0, takes), "{n}");
        }
        for n in ["armadvsol", "coradvsol", "legadvsol"] {
            assert_eq!(crate::build::offline_shut(n), None, "{n}");
            assert_eq!(Shut::of(n, Some(8.0)), None, "{n}");
        }
    }

    /// Fire of 34 a second on a Solar's 340 health: 0.75 s at the whole, the rest at half. The opposites: an advanced one
    /// takes the plain 10 s, and one volley that fells it before it folds is not slowed
    #[test]
    fn a_solar_lasts_longer_under_fire() {
        let b = Def { shut: Some(solar("armsolar")), ..Default::default() };
        assert!((b.kill_secs(340.0, 34.0) - (0.75 + 9.25 * 2.0)).abs() < 1e-3);
        assert_eq!(Def::default().kill_secs(340.0, 34.0), 10.0);
        assert_eq!(b.kill_secs(340.0, 680.0), 0.5);
    }

    /// A Solar, a Wind Turbine and a reactor that eats some of its own go before a Construction Turret and a Construction Bot, and
    /// those before the rest. The opposites: a factory that makes a little energy and a Converter, which eats it, are no energy, and a
    /// walking unit that makes some isn't either
    #[test]
    fn their_energy_falls_first_then_what_builds() {
        let d = |make_e: f32, upkeep_e: f32, build_speed: f32, mobile: bool, factory: bool| Def { make_e, upkeep_e, build_speed, mobile, factory, ..Default::default() };
        let wind = Def { wind_gen: 25.0, ..Default::default() };
        assert_eq!([d(20.0, 0.0, 0.0, false, false).doctrine(), d(1000.0, 50.0, 0.0, false, false).doctrine(), wind.doctrine()], [0, 0, 0]);
        assert_eq!([d(0.0, 0.0, 200.0, false, false).doctrine(), d(0.0, 0.0, 80.0, true, false).doctrine(), d(25.0, 0.0, 300.0, true, false).doctrine()], [1, 1, 1]);
        assert_eq!([d(5.0, 0.0, 100.0, false, true).doctrine(), d(0.0, 70.0, 0.0, false, false).doctrine(), d(1.0, 0.0, 0.0, true, false).doctrine()], [2, 2, 2]);
    }

    /// Dark from the first hit, armoured from its fold, each further hit starting the wait again, then as before
    #[test]
    fn each_hit_starts_the_wait_again() {
        let s = solar("armsolar");
        let c = Closed::hit(None, &s, 0);
        assert_eq!((c.lit(&s), c.takes(&s, 22), c.takes(&s, 23), c.takes(&s, 284), c.takes(&s, 285)), (285, 1.0, 0.5, 0.5, 1.0));
        let c = Closed::hit(Some(c), &s, 200);
        assert_eq!((c.lit(&s), c.takes(&s, 285)), (485, 0.5));
        let c = Closed::hit(Some(c), &s, 600);
        assert_eq!((c.lit(&s), c.takes(&s, 610), c.takes(&s, 623)), (885, 1.0, 0.5));
    }
}

#[cfg(test)]
mod stint_tests {
    use super::*;

    /// A gun of 15 s that fires for a minute at one target and lands one shot of the four reads a good quarter, not all of its damage;
    /// the opposite: one of 2 s that lands every shot over that minute keeps it all. After a pause of a minute it fired once
    #[test]
    fn a_shot_that_missed_is_counted() {
        let share = |reload: f32, looks: i32, landed: f32| {
            let mut s = Stint::default();
            for k in 1..=looks {
                s.look((k as f32 * reload) as i32, 30.0, std::iter::once((7, reload)));
            }
            (landed + 1.0) / (s.fired[0].1 + 1.0)
        };
        assert!(share(450.0, 4, 1.0) < 0.45, "{}", share(450.0, 4, 1.0));
        assert!((share(60.0, 30, 30.0) - 1.0).abs() < 0.02);
        let mut s = Stint::default();
        s.look(1800, 30.0, std::iter::once((7, 60.0)));
        assert_eq!(s.fired, vec![(7, 1.0)]);
        // looked at again with no new shot, nothing was fired
        s.look(1800, 30.0, std::iter::once((7, 60.0)));
        assert_eq!(s.fired, vec![(7, 1.0)]);
    }
}
