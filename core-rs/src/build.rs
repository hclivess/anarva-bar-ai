//! Where a building can stand, worked out from what we know: the ground (the heightmap read once) and the buildings we put
//! up or saw. Nothing is asked of the engine (owner, 2026-12-13: "why are you fucking asking the engine where to build you
//! know the map and where you placed stuff"; g8v8b replayed: 130,485 `Map_isPossibleToBuildAt` in minute 1). The rules are
//! the engine's (Recoil `CGameHelper::TestUnitBuildSquare`, `GetBuildHeight`, `ClosestBuildPos`).
//!
//! A build can still fail, rarely (owner, 2026-12-13: "building may still fail due to unforeseen circumstances but
//! rarely"): what we have not seen can stand there. That is an event the builder answers with another place
//! (`Brain::refused`), not a question asked before every order.
use crate::det::HashMap;
use crate::game::Vec3;

/// a heightmap square's side, elmos (engine fact, SQUARE_SIZE)
const SQ: f32 = 8.0;

/// What the build rule needs of a building's kind (unit facts, read once)
#[derive(Debug, Clone, Default)]
pub struct Kind {
    pub xs: i32,
    pub zs: i32,
    /// the most the ground's squares may differ from the height it is built at
    pub dif: f32,
    /// the water depth it stands in (negative: ground above the water)
    pub min_water: f32,
    pub max_water: f32,
    pub waterline: f32,
    pub floats: bool,
    /// built at the mean height of its middle, not at the ground's own (Recoil `levelGround`)
    pub levels: bool,
    pub geo: bool,
    /// its yard map, unturned, one state a square (Recoil `YardmapStates`); empty for none
    pub yard: Vec<u8>,
    /// the squares it blocks for walkers, by facing (`shaped`)
    pub shapes: [Shape; 4],
}

/// Which squares of a building's turned footprint a walker can cross: the yard map's open ones (`y`), as the engine lets
/// units over a Solar's corners. `id` 0 is a footprint blocked whole; equal shapes have one id, so a shape is compared and
/// keyed by it. Each distinct shape is kept once for the program's life: there are as many as the unit files have yards
#[derive(Clone, Copy, Debug, Default)]
pub struct Shape {
    pub id: u32,
    mask: Option<&'static Mask>,
}

/// A shape's squares: its width, and row by row whether each is open
#[derive(Debug, PartialEq)]
struct Mask {
    xs: usize,
    open: Vec<bool>,
}

static SHAPES: std::sync::Mutex<Vec<&'static Mask>> = std::sync::Mutex::new(Vec::new());

impl Shape {
    /// The shape of a footprint `xs` squares wide whose squares, row by row, are `open`
    pub fn of(xs: i32, open: Vec<bool>) -> Shape {
        if xs <= 0 || !open.contains(&true) {
            return Shape::default();
        }
        let m = Mask { xs: xs as usize, open };
        let mut all = SHAPES.lock().unwrap_or_else(|e| e.into_inner());
        let k = all.iter().position(|o| **o == m).unwrap_or_else(|| {
            all.push(Box::leak(Box::new(m)));
            all.len() - 1
        });
        Shape { id: k as u32 + 1, mask: Some(all[k]) }
    }
    /// whether square (x, z) of the footprint blocks a walker
    pub fn blocks(&self, x: usize, z: usize) -> bool {
        self.mask.is_none_or(|m| x >= m.xs || !m.open.get(z * m.xs + x).copied().unwrap_or(false))
    }
}

impl Kind {
    /// This kind with the squares it blocks worked out for each facing, once as its facts are read
    pub fn shaped(mut self) -> Kind {
        self.shapes = std::array::from_fn(|f| {
            let (xs, zs) = self.foot(f as i32);
            Shape::of(xs, (0..zs).flat_map(|z| (0..xs).map(move |x| (x, z))).map(|(x, z)| self.yard_at(f as i32, x, z) == Some(0)).collect())
        });
        self
    }
    /// footprint in squares as it stands turned (`facing` odd: its sides swap)
    fn foot(&self, facing: i32) -> (i32, i32) {
        if facing % 2 == 0 { (self.xs, self.zs) } else { (self.zs, self.xs) }
    }
    /// the yard's state at square (x, z) of the turned footprint (Recoil `CGameHelper::GetYardMapIndex`); None: no map
    pub fn yard_at(&self, facing: i32, x: i32, z: i32) -> Option<u8> {
        let (xs, zs) = self.foot(facing);
        let i = match facing {
            2 => (xs - x - 1) + xs * (zs - z - 1),
            1 => (zs - z - 1) + zs * x,
            3 => z + zs * (xs - x - 1),
            _ => x + xs * z,
        };
        self.yard.get(i as usize).copied()
    }
    /// whether how it is turned changes what ground it takes
    fn turns(&self) -> bool {
        self.xs != self.zs
            || (0..self.zs).any(|z| (0..self.xs).any(|x| (1..4).any(|f| self.yard_at(f, x, z) != self.yard_at(0, x, z))))
    }
    /// a building with a yard that can open: extractors and geothermals, in the game's unit files of 2026-12 (a plant's
    /// units leave over exit-only squares, which are no yard)
    fn opens(&self) -> bool {
        self.yard.contains(&YARD)
    }
    fn half(&self) -> f32 {
        SQ / 2.0 * ((self.xs * self.xs + self.zs * self.zs) as f32).sqrt()
    }
}

/// Yard states (Recoil `SolidObject.h`, `YardmapStates`)
const STACKABLE: u8 = 1;
const GEO_STACKABLE: u8 = 2;
const YARD: u8 = 4;
const UNBUILDABLE: u8 = 16;
const BUILD_ONLY: u8 = 32;
const EXIT_ONLY: u8 = 64;
const BLOCKED: u8 = 0xFF & !(8 | EXIT_ONLY | UNBUILDABLE);

/// A yard map as the game's unit files write it (Recoil `UnitDef::CreateYardMap`): a leading `h` gives one letter a square,
/// otherwise one letter covers 2x2. Empty for an empty string
pub fn parse_yard(s: &str, xs: i32, zs: i32) -> Vec<u8> {
    if s.is_empty() {
        return Vec::new();
    }
    let high = s.starts_with(['h', 'H']);
    let sh = if high { 0 } else { 1 };
    let (hx, hz) = ((xs >> sh) as usize, (zs >> sh) as usize);
    let mut y: Vec<u8> = s[usize::from(high)..]
        .chars()
        .filter(|c| !c.is_whitespace())
        .take(hx * hz)
        .map(|c| match c.to_ascii_lowercase() {
            'j' => GEO_STACKABLE,
            'y' => 0,
            's' => STACKABLE,
            'c' => YARD,
            'i' => 8,
            'b' => BUILD_ONLY,
            'u' => UNBUILDABLE,
            'e' => EXIT_ONLY,
            _ => BLOCKED,
        })
        .collect();
    y.resize(hx * hz, BLOCKED);
    (0..zs).flat_map(|z| (0..xs).map(move |x| (x, z))).map(|(x, z)| y[(x >> sh) as usize + (z >> sh) as usize * hx]).collect()
}

static OFFLINE: std::sync::Mutex<Option<Vec<Vec3>>> = std::sync::Mutex::new(None);

/// A tape or a world in memory answers in the engine's place, with the vents its sites show (no tape holds the map's
/// features: they were read near a place only)
pub fn offline(vents: Vec<Vec3>) {
    *OFFLINE.lock().unwrap_or_else(|e| e.into_inner()) = Some(vents);
}
/// those vents; None in a game
pub fn offline_vents() -> Option<Vec<Vec3>> {
    OFFLINE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// What the game's own unit files (`ref/game/units`) say that a tape may not hold, by the unit's name
#[derive(Clone, Default)]
struct Written {
    /// its yard map as written
    yard: Option<String>,
    /// the widest turn it drives through at full speed, degrees (`turninplaceanglelimit`)
    angle: Option<f32>,
    /// how fast it brakes, elmos a frame each frame (`maxdec`)
    dec: Option<f32>,
    /// whether it turns on the spot (`turninplace`, the engine's default yes), and if not its slowest speed in a turn,
    /// elmos a frame (`turninplacespeedlimit`)
    spot: Option<bool>,
    crawl: Option<f32>,
    /// the slope it can be built on, degrees (`maxslope`), the deepest water (`maxwaterdepth`), how deep it floats
    /// (`waterline`), and whether the ground is levelled for it (`levelground`)
    slope: Option<f32>,
    deep: Option<f32>,
    line: Option<f32>,
    levels: Option<bool>,
    /// its model's file, from `objectname`
    model: Option<String>,
    /// its unit script's file, from `script` (the engine's default without one: `<name>.cob`)
    script: Option<String>,
    /// the seconds it stays shut after a hit (`deactivate_time`) and the share of the damage it takes then (`damagemodifier`)
    #[cfg(test)]
    shut: Option<(f32, f32)>,
}

/// Offline only: how long it stays shut after a hit and the damage it takes then (the test of `defs::Shut::of`)
#[cfg(test)]
pub fn offline_shut(name: &str) -> Option<(f32, f32)> {
    written(name).shut
}

/// where they are: beside this code's folder
pub const UNIT_FILES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../ref/game/units");
/// Offline only: whether they are there (the world in memory does not start without them, `Play::new`)
pub fn offline_files() -> bool {
    std::path::Path::new(UNIT_FILES).join("armcom.lua").is_file()
}

/// Offline only: those of this unit; nothing when the files are not there
fn written(name: &str) -> Written {
    thread_local! {
        static FILES: std::cell::OnceCell<HashMap<String, Written>> = const { std::cell::OnceCell::new() };
    }
    FILES.with(|f| {
        let m = f.get_or_init(|| {
            let mut m = HashMap::default();
            let mut dirs = vec![std::path::PathBuf::from(UNIT_FILES)];
            while let Some(d) = dirs.pop() {
                for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        dirs.push(p);
                    } else if let (Some(n), Ok(t)) = (p.file_stem().and_then(|n| n.to_str()), std::fs::read_to_string(&p)) {
                        let y = t.split_once("yardmap").and_then(|x| x.1.split('"').nth(1)).map(str::to_string);
                        // the value of a key written alone on its line
                        let of = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(k)?.trim_start().strip_prefix('=').map(|v| v.trim().trim_end_matches(',').to_string()));
                        let num = |k: &str| of(k).and_then(|v| v.parse::<f32>().ok());
                        let w = Written { yard: y, angle: num("turninplaceanglelimit"), dec: num("maxdec"), spot: of("turninplace").map(|v| v != "false" && v != "0"), crawl: num("turninplacespeedlimit"),
                            slope: num("maxslope"), deep: num("maxwaterdepth"), line: num("waterline"), levels: of("levelground").map(|v| v != "false" && v != "0"),
                            model: of("objectname").map(|v| v.trim_matches('"').to_lowercase()),
                            script: of("script").map(|v| v.trim_matches('"').to_lowercase()),
                            #[cfg(test)]
                            shut: num("deactivate_time").zip(num("damagemodifier")) };
                        m.insert(n.to_lowercase(), w);
                    }
                }
            }
            m
        });
        m.get(&name.to_lowercase()).cloned().unwrap_or_default()
    })
}

/// where the game's unit scripts are: BAR's `scripts/Units`, beside this code's folder
pub const UNIT_SCRIPTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../ref/bar_game/scripts/Units");

/// Offline only: whether the unit scripts are in `dir`. Asked before the world in memory starts (`Play::new`): a missing
/// folder answers for every unit as a Lua script does (`offline_cob`: None), so nothing told it from one
pub fn scripts_in(dir: &std::path::Path) -> bool {
    std::fs::read_dir(dir).into_iter().flatten().flatten().any(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("cob")))
}

/// Offline only: the compiled script (`.cob`) the game runs for this unit, read once; None when the game runs a Lua one
/// or the file is not there. BAR's `unit_script.lua` gadget runs a Lua script in place of the def's `script` when one of
/// the same base name, `.cob` read as `.lua`, lies anywhere under `scripts/Units`: `corlab.lua` for `Units/CORLAB.cob`,
/// while `Units/CORCOM.cob` stays compiled (there is only `corcom_lus.lua`) and `armcom` names `Units/ARMCOM_lus.lua`
pub fn offline_cob(name: &str) -> Option<std::sync::Arc<crate::cob::CobFile>> {
    thread_local! {
        static LUA: std::cell::OnceCell<std::collections::HashSet<String>> = const { std::cell::OnceCell::new() };
        static COBS: std::cell::RefCell<HashMap<String, Option<std::sync::Arc<crate::cob::CobFile>>>> = std::cell::RefCell::new(HashMap::default());
    }
    let key = name.to_lowercase();
    if let Some(c) = COBS.with(|c| c.borrow().get(&key).cloned()) {
        return c;
    }
    let script = written(name).script.unwrap_or_else(|| format!("{key}.cob"));
    let base = script.rsplit(['/', '\\']).next().unwrap_or(&script).to_string();
    let lua = LUA.with(|l| {
        let l = l.get_or_init(|| {
            let mut s = std::collections::HashSet::new();
            let mut dirs = vec![std::path::PathBuf::from(UNIT_SCRIPTS)];
            while let Some(d) = dirs.pop() {
                for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        dirs.push(p);
                    } else if let Some(n) = p.file_name().and_then(|n| n.to_str()).filter(|n| n.to_lowercase().ends_with(".lua")) {
                        s.insert(n.to_lowercase());
                    }
                }
            }
            s
        });
        base.ends_with(".lua") || l.contains(&base.replace(".cob", ".lua"))
    });
    let file = (!lua)
        .then(|| std::fs::read(std::path::Path::new(UNIT_SCRIPTS).join(&base)).ok())
        .flatten()
        .and_then(|b| crate::cob::CobFile::parse(&key, &b).ok())
        .map(std::sync::Arc::new);
    COBS.with(|c| c.borrow_mut().insert(key, file.clone()));
    file
}

/// Offline only: the yard map of a unit a tape holds no answer for; empty when the files are not there
pub fn offline_yard(name: &str, xs: i32, zs: i32) -> Vec<u8> {
    written(name).yard.map_or_else(Vec::new, |y| parse_yard(&y, xs, zs))
}

/// Offline only: the widest turn it drives through at full speed, radians (the engine's default without one is 0)
pub fn offline_turn(name: &str) -> f32 {
    written(name).angle.unwrap_or(0.0).to_radians()
}

/// Offline only, for a tape that never asked: how fast it brakes, whether it turns on the spot, and its slowest speed in a
/// turn if not (the engine's defaults where the file says nothing). A tape before v1a30 holds none of the three; read as 0,
/// BARb's commander crawled through every turn and took 100 elmos to stop (v1a08)
pub fn offline_drive(name: &str) -> (Option<f32>, bool, f32) {
    let w = written(name);
    (w.dec, w.spot.unwrap_or(true), w.crawl.unwrap_or(0.0))
}

/// Offline only, for a tape that never asked: the most the ground may differ under it, the deepest water it stands in, its
/// waterline, and whether the ground is levelled for it (Recoil `UnitDef`: 40 x the tangent of `maxslope`, none without
/// one; any depth; 0; yes)
pub fn offline_ground(name: &str) -> (f32, f32, f32, bool) {
    let w = written(name);
    let dif = 40.0 * w.slope.unwrap_or(0.0).clamp(0.0, 89.0).to_radians().tan();
    (dif, w.deep.unwrap_or(10e6), w.line.unwrap_or(0.0), w.levels.unwrap_or(true))
}

/// Offline only: its model's middle from its base, unturned (Recoil `CUnit::PreInit`: the model's `relMidPos`, nothing
/// added), as `tools/model_mids.py` read it from the model's header into `models.txt` beside the unit files; none without
pub fn offline_mid(name: &str) -> Option<[f32; 3]> {
    thread_local! {
        static MIDS: std::cell::OnceCell<HashMap<String, [f32; 3]>> = const { std::cell::OnceCell::new() };
    }
    let model = written(name).model?;
    MIDS.with(|m| {
        m.get_or_init(|| {
            let t = std::fs::read_to_string(std::path::Path::new(UNIT_FILES).join("../models.txt")).unwrap_or_default();
            t.lines()
                .filter_map(|l| {
                    let v: Vec<&str> = l.split_whitespace().collect();
                    let n = |i: usize| v.get(i)?.parse::<f32>().ok();
                    Some((v.first()?.to_string(), [n(1)?, n(2)?, n(3)?]))
                })
                .collect()
        })
        .get(&model)
        .copied()
    })
}

/// The ground's heights: one a corner of the squares, `w` x `h` squares
pub struct Ground<'a> {
    pub c: &'a [f32],
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone)]
struct Stand {
    def: i32,
    x: i32,
    z: i32,
    facing: i32,
    /// those it went up on top of (an extractor over a weaker one)
    over: Vec<i32>,
}

/// The ground taken, by square. Bounded by the map's squares and by what stands
#[derive(Default)]
pub struct Sites {
    pub kinds: HashMap<i32, Kind>,
    stand: HashMap<i32, Stand>,
    /// per square, the id of what stands there, 0 for nothing (`FEATURE`: a feature nobody can reclaim)
    at: Vec<i32>,
    w: i32,
    h: i32,
    /// the geothermal vents seen
    vents: Vec<(f32, f32)>,
    /// the offsets a search walks, nearest out, and the map's lowest and highest ground
    rings: Vec<(i32, i32)>,
    span: Option<(f32, f32)>,
    /// per square, how many blocking wrecks lie on it: they stop no building, but count as standing in the ground asked
    /// clear round one (Recoil `CFeature`: `immobile`). Empty until one is told
    junk: Vec<u16>,
    /// The engine's answer to the letter (the world in memory, `decide --sites`): the plants whose yard stands open now;
    /// the finished extractors and geothermals, open for good, are in `up`. None is ours: we keep clear of a way out, and
    /// two squares more of every extractor and geothermal, finished or not. The engine does not see a way out when it looks for clear ground (`AddGroundBlockingObject`
    /// leaves exit-only squares off its map): v1a50 f=2236, a Radar Tower at 1360,2512, right before our Bot Lab's
    pub open: Option<Vec<i32>>,
    /// Finished extractors and geothermals: the game's scripts open their yard for good, for a better one to go up on top
    /// (`unit_mex_upgrade_reclaimer.lua`, `unit_geo_upgrade_reclaimer.lua`, `UnitFinished`), so the engine keeps 2 squares
    /// more clear round them, as round an open plant. v1a50 f=391: our first Radar Tower 64 elmos from the extractor
    /// finished at f=376, not 48
    up: Vec<i32>,
    /// How many times ground was freed (a building gone, a blocking wreck gone), and where, elmos (x0, x1, z0, z1), each
    /// with its count: a site that did not fit away from all freed since does not fit now (`Brain::site_in` resumes its
    /// rings by it). Cut to the oldest count a resume still holds (`Game::freed_keep`)
    pub freed: u64,
    pub freed_at: std::collections::VecDeque<(u64, [f32; 4])>,
}

const FEATURE: i32 = i32::MIN;

impl Sites {
    pub fn size(&mut self, w: i32, h: i32) {
        (self.w, self.h) = (w, h);
        self.at = vec![0; (w * h).max(0) as usize];
    }
    /// whether a building of this def is one the rule knows, and how it is turned matters
    pub fn turns(&self, def: i32) -> Option<bool> {
        self.kinds.get(&def).map(Kind::turns)
    }
    /// whether this unit is already held as standing there, as this def
    pub fn holds(&self, u: i32, def: i32, pos: Vec3, facing: i32) -> bool {
        self.stand.get(&u).is_some_and(|s| s.def == def && s.facing == facing && (s.x, s.z) == self.corner(def, pos, facing))
    }
    /// the first square of the footprint of a building standing at `pos`
    fn corner(&self, def: i32, pos: Vec3, facing: i32) -> (i32, i32) {
        let (xs, zs) = self.kinds.get(&def).map_or((0, 0), |k| k.foot(facing));
        ((pos.x / SQ) as i32 - xs / 2, (pos.z / SQ) as i32 - zs / 2)
    }
    /// how far from a building's middle it can change another's site
    pub fn reach(&self, def: i32) -> f32 {
        self.kinds.get(&def).map_or(0.0, Kind::half) + self.kinds.values().map(Kind::half).fold(0.0, f32::max)
    }
    /// The middle a building ordered at `v` gets along one side of `size` squares (Recoil `Pos2BuildPos`)
    fn snap(v: f32, size: i32) -> f32 {
        if size & 2 != 0 { (v / (SQ * 2.0)).floor() * SQ * 2.0 + SQ } else { ((v + SQ) / (SQ * 2.0)).floor() * SQ * 2.0 }
    }
    fn stamp(&mut self, u: i32, s: &Stand) {
        let Some(k) = self.kinds.get(&s.def) else { return };
        let (xs, zs) = k.foot(s.facing);
        for z in s.z.max(0)..(s.z + zs).min(self.h) {
            for x in s.x.max(0)..(s.x + xs).min(self.w) {
                // an open square of the yard is no one's
                if k.yard_at(s.facing, x - s.x, z - s.z) != Some(0) {
                    self.at[(x + z * self.w) as usize] = u;
                }
            }
        }
    }
    /// A building landed, ours or seen: its ground is taken. The heights stay as they are: the engine's levelling under a
    /// building (`CBuilder::UpdateTerraform`) does not show in what it answers us (v1a42 and g8v8b replayed, 2026-12-13:
    /// levelled in the model, 37 and 38 sites refused that the engine gave; left alone, 2 and 3)
    pub fn lands(&mut self, u: i32, def: i32, pos: Vec3, facing: i32) {
        self.falls(u);
        let Some(k) = self.kinds.get(&def) else { return };
        let (xs, zs) = k.foot(facing);
        let (x, z) = self.corner(def, pos, facing);
        let mut over: Vec<i32> = Vec::new();
        for sz in z.max(0)..(z + zs).min(self.h) {
            for sx in x.max(0)..(x + xs).min(self.w) {
                let o = self.at[(sx + sz * self.w) as usize];
                if o != 0 && o != FEATURE && !over.contains(&o) {
                    over.push(o);
                }
            }
        }
        let s = Stand { def, x, z, facing, over };
        self.stamp(u, &s);
        self.stand.insert(u, s);
    }
    /// A building is gone: its squares are free, or again those of what it stood on
    pub fn falls(&mut self, u: i32) -> bool {
        let Some(s) = self.stand.remove(&u) else { return false };
        self.up.retain(|&o| o != u);
        let (xs, zs) = self.kinds.get(&s.def).map_or((0, 0), |k| k.foot(s.facing));
        self.freed += 1;
        let r = [s.x as f32 * SQ, (s.x + xs) as f32 * SQ, s.z as f32 * SQ, (s.z + zs) as f32 * SQ];
        self.freed_at.push_back((self.freed, r));
        for z in s.z.max(0)..(s.z + zs).min(self.h) {
            for x in s.x.max(0)..(s.x + xs).min(self.w) {
                let a = &mut self.at[(x + z * self.w) as usize];
                if *a == u {
                    *a = 0;
                }
            }
        }
        for o in s.over {
            if let Some(b) = self.stand.get(&o).cloned() {
                self.stamp(o, &b);
            }
        }
        true
    }
    /// A building is finished: one with a yard (an extractor, a geothermal) stands open from now on (`up`)
    pub fn finished(&mut self, u: i32) {
        let opens = self.stand.get(&u).and_then(|s| self.kinds.get(&s.def)).is_some_and(|k| k.opens());
        if opens && !self.up.contains(&u) {
            self.up.push(u);
            // its yard and the 2 squares round it stop crowding a building (`crowds`): ground freed (memory gate tape
            // f=6514: unlogged, a resumed site search passed the ground by an extractor just finished)
            if let Some(s) = self.stand.get(&u) {
                let (xs, zs) = self.kinds.get(&s.def).map_or((0, 0), |k| k.foot(s.facing));
                self.freed += 1;
                let r = [(s.x - 2) as f32 * SQ, (s.x + xs + 2) as f32 * SQ, (s.z - 2) as f32 * SQ, (s.z + zs + 2) as f32 * SQ];
                self.freed_at.push_back((self.freed, r));
            }
        }
    }
    pub fn place_of(&self, u: i32) -> Option<(i32, f32, f32)> {
        self.stand.get(&u).map(|s| {
            let (xs, zs) = self.kinds.get(&s.def).map_or((0, 0), |k| k.foot(s.facing));
            (s.def, (s.x as f32 + xs as f32 / 2.0) * SQ, (s.z as f32 + zs as f32 / 2.0) * SQ)
        })
    }
    /// A vent seen
    pub fn vent(&mut self, p: Vec3) {
        if !self.vents.contains(&(p.x, p.z)) {
            self.vents.push((p.x, p.z));
        }
    }
    /// A feature that blocks the ground and that nobody can reclaim (a wreck or a tree does not stop a build: the builder
    /// takes it away first)
    pub fn rock(&mut self, p: Vec3, xs: i32, zs: i32) {
        let (x0, z0) = ((p.x / SQ) as i32 - xs / 2, (p.z / SQ) as i32 - zs / 2);
        for z in z0.max(0)..(z0 + zs).min(self.h) {
            for x in x0.max(0)..(x0 + xs).min(self.w) {
                let a = &mut self.at[(x + z * self.w) as usize];
                if *a == 0 {
                    *a = FEATURE;
                }
            }
        }
    }
    /// A blocking wreck lies there, or (`there` false) no more
    pub fn wreck(&mut self, p: Vec3, xs: i32, zs: i32, there: bool) {
        self.junk.resize(self.at.len(), 0);
        let (x0, z0) = ((p.x / SQ) as i32 - xs / 2, (p.z / SQ) as i32 - zs / 2);
        if !there {
            self.freed += 1;
            let r = [x0 as f32 * SQ, (x0 + xs) as f32 * SQ, z0 as f32 * SQ, (z0 + zs) as f32 * SQ];
            self.freed_at.push_back((self.freed, r));
        }
        for z in z0.max(0)..(z0 + zs).min(self.h) {
            for x in x0.max(0)..(x0 + xs).min(self.w) {
                let n = &mut self.junk[(x + z * self.w) as usize];
                *n = if there { n.saturating_add(1) } else { n.saturating_sub(1) };
            }
        }
    }
    /// Whether a square stops a building from having clear ground round it: in the ground asked clear (`inner`) anything
    /// that stands there, in the 2 squares more only a plant whose yard is open
    fn crowds(&self, x: i32, z: i32, inner: bool) -> bool {
        let i = (x + z * self.w) as usize;
        let o = self.at[i];
        if inner && self.junk.get(i).is_some_and(|&n| n > 0) {
            return true;
        }
        if o == 0 || o == FEATURE {
            return o != 0 && inner;
        }
        let Some((s, b)) = self.stand.get(&o).and_then(|s| Some((s, self.kinds.get(&s.def)?))) else { return inner };
        match &self.open {
            None => inner || b.opens(),
            Some(open) => {
                let y = b.yard_at(s.facing, x - s.x, z - s.z).unwrap_or(BLOCKED);
                // a way out is on the engine's other map; an open yard's own squares are no one's
                let wide = open.contains(&o) || self.up.contains(&o);
                let seen = y & (EXIT_ONLY | UNBUILDABLE) == 0 && !(y == YARD && wide);
                seen && (inner || wide)
            }
        }
    }
    /// What stands on the ground a building would take there with `gap` squares round it, as (its id, its def, its middle):
    /// why a site is refused, for the check offline (`decide --sites`); id `i32::MIN` for a feature
    pub fn on(&self, def: i32, p: Vec3, facing: i32, gap: i32) -> Vec<(i32, i32, f32, f32)> {
        let Some(k) = self.kinds.get(&def) else { return Vec::new() };
        let (xs, zs) = k.foot(facing);
        let (x0, z0) = ((Self::snap(p.x, xs) / SQ) as i32 - xs / 2 - gap, (Self::snap(p.z, zs) / SQ) as i32 - zs / 2 - gap);
        let mut v: Vec<(i32, i32, f32, f32)> = Vec::new();
        for z in z0.max(0)..(z0 + zs + 2 * gap).min(self.h) {
            for x in x0.max(0)..(x0 + xs + 2 * gap).min(self.w) {
                let o = self.at[(x + z * self.w) as usize];
                if o != 0 && !v.iter().any(|q| q.0 == o) {
                    let (d, x, z) = self.place_of(o).unwrap_or((0, 0.0, 0.0));
                    v.push((o, d, x, z));
                }
            }
        }
        v
    }
    /// The height the building gets at (x, z) (Recoil `GetBuildHeight`): the mean of the square's corners held within its
    /// allowance of each, or the ground as it is for one the builder does not level for
    fn height(&self, k: &Kind, g: &Ground, x: f32, z: f32, span: (f32, f32)) -> f32 {
        let at = |i: i32, j: i32| g.c[(i.clamp(0, g.w) + j.clamp(0, g.h) * (g.w + 1)) as usize];
        if !k.levels {
            // the building's middle is a corner of the squares, or a square's middle: the triangle's long side there
            let (i, j) = ((x / SQ) as i32, (z / SQ) as i32);
            let odd = x % SQ != 0.0 || z % SQ != 0.0;
            let h = if odd { (at(i + 1, j) + at(i, j + 1)) / 2.0 } else { at(i, j) };
            return if k.floats { h.max(0.0) } else { h };
        }
        let (i, j) = (((x - SQ / 2.0) / SQ) as i32, ((z - SQ / 2.0) / SQ) as i32);
        let c = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
        let lo = c.iter().fold(span.0, |a, h| a.max(h - k.dif));
        let hi = c.iter().fold(span.1, |a, h| a.min(h + k.dif));
        let mut v = c.iter().sum::<f32>() / 4.0;
        // the engine's own hundredth inside the bounds
        if v < lo && lo < hi {
            v = lo + 0.01;
        }
        if v > hi && hi > lo {
            v = hi - 0.01;
        }
        if v < 0.0 && k.floats { -k.waterline } else { v }
    }
    fn span(&mut self, g: &Ground) -> (f32, f32) {
        *self.span.get_or_insert_with(|| {
            g.c.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, &h| (a.0.min(h), a.1.max(h)))
        })
    }
    /// The middle a building of `def` ordered at `p` gets, when the ground takes it there
    pub fn fits(&mut self, g: &Ground, def: i32, p: Vec3, facing: i32) -> Option<(f32, f32)> {
        self.fits_without(g, def, p, facing, &[])
    }
    /// The same once the buildings `gone` are reclaimed (`Brain::over_old`)
    pub fn fits_without(&mut self, g: &Ground, def: i32, p: Vec3, facing: i32, gone: &[i32]) -> Option<(f32, f32)> {
        let span = self.span(g);
        self.kinds.get(&def).and_then(|k| self.fits_in(k, g, p.x, p.z, facing, span, gone))
    }
    /// The ground a builder levels before it puts power into a building at (x, z) (Recoil `CBuilder::StartBuild`, the
    /// `terraformLeft` of `CalculateBuildTerraformCost`): each footprint corner's height off the building's own height,
    /// times the larger of 3 and half that height. None where the engine skips the levelling (a kind that does not level,
    /// or one floating on water). Memory keeps the map's heights as recorded, so a corner's current height is its first
    /// one here, and the levelled ground is not written back (docs/wiki/models.md, *The world model*)
    pub fn level_cost(&mut self, g: &Ground, def: i32, x: f32, z: f32, facing: i32) -> Option<f32> {
        let span = self.span(g);
        let k = self.kinds.get(&def)?;
        if !k.levels || g.c.is_empty() {
            return None;
        }
        let (xs, zs) = k.foot(facing);
        let (x, z) = (Self::snap(x, xs), Self::snap(z, zs));
        let y = self.height(k, g, x, z, span);
        if k.floats && y <= 0.0 {
            return None;
        }
        let x1 = ((x - xs as f32 * SQ / 2.0) / SQ).max(0.0) as i32;
        let z1 = ((z - zs as f32 * SQ / 2.0) / SQ).max(0.0) as i32;
        let (x2, z2) = ((x1 + xs).min(g.w), (z1 + zs).min(g.h));
        let cw = (g.w + 1) as usize;
        let mut cost = 0.0f32;
        for cz in z1..=z2 {
            for cx in x1..=x2 {
                let d = (y - g.c[cx as usize + cz as usize * cw]).abs();
                cost += d * (d * 0.5).max(3.0);
            }
        }
        Some(cost)
    }
    /// The gentlest slope a unit has to climb to leave the plant `def` put at `p` once the plant has levelled its ground:
    /// over each square column of its door the steepest slope square on the way out, the least of them taken. A plant sets
    /// every corner of its footprint to its own height (Recoil `CBuilder`), so on a hillside its door opens on a step as
    /// high as half the hill it covers. v1a200 T1's Vehicle Plant at (7600,2720) let out one amphibious Cetus and none of
    /// its cars and tanks from 1:42 to the end: the team earned 13,442 metal and used 3,213. Slopes as the engine makes
    /// them (`CReadMap::UpdateSlopemap`). None: the kind does not level, or its yard has no way out
    pub fn door_slope(&mut self, g: &Ground, def: i32, p: Vec3, facing: i32) -> Option<f32> {
        let span = self.span(g);
        let k = self.kinds.get(&def)?;
        if !k.levels || g.c.is_empty() {
            return None;
        }
        let f = facing.rem_euclid(4);
        let (xs, zs) = k.foot(f);
        let (x, z) = (Self::snap(p.x, xs), Self::snap(p.z, zs));
        let y = self.height(k, g, x, z, span);
        let (x1, z1) = ((x / SQ) as i32 - xs / 2, (z / SQ) as i32 - zs / 2);
        let cw = g.w + 1;
        let at = |i: i32, j: i32| {
            let (i, j) = (i.clamp(0, g.w), j.clamp(0, g.h));
            if i >= x1 && i <= x1 + xs && j >= z1 && j <= z1 + zs { y } else { g.c[(i + j * cw) as usize] }
        };
        // the upward part of each triangle's normal, over the slope square's four height squares
        let slope = |sx: i32, sz: i32| {
            let mut n = Vec::with_capacity(8);
            for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (i, j) = (sx * 2 + i, sz * 2 + j);
                let (tl, tr, bl, br) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                for (a, b) in [(tl - tr, tl - bl), (br - bl, br - tr)] {
                    n.push(SQ / (a * a + b * b + SQ * SQ).sqrt());
                }
            }
            let (avg, low) = (n.iter().sum::<f32>() / 8.0, n.iter().copied().fold(1.0, f32::min));
            1.0 - (low + (avg - low) * low / avg)
        };
        // the door: the squares of the footprint's outer row on the side it faces that a unit may cross, and the way on
        // from each, a slope square past the step
        let open = |c: i32| {
            let (i, j) = match f { 0 => (c, zs - 1), 1 => (xs - 1, c), 2 => (c, 0), _ => (0, c) };
            k.yard_at(f, i, j).is_some_and(|s| s != 0)
        };
        let out = |c: i32, d: i32| match f {
            0 => (x1 + c, z1 + zs + d),
            1 => (x1 + xs + d, z1 + c),
            2 => (x1 + c, z1 - 1 - d),
            _ => (x1 - 1 - d, z1 + c),
        };
        (0..if f % 2 == 0 { xs } else { zs })
            .filter(|&c| open(c))
            .map(|c| (-1..3).map(|d| out(c, d)).map(|(i, j)| slope(i.div_euclid(2), j.div_euclid(2))).fold(0.0, f32::max))
            .min_by(f32::total_cmp)
    }
    /// Why a building does not fit at `p`: the first square that refuses it and what refuses it (what stands there, a
    /// wreck, or the ground's height or water), for the world's refused-order log (`[ORD-REFUSED]` under ANV_ORDERS)
    pub fn refusal(&mut self, g: &Ground, def: i32, p: Vec3, facing: i32) -> String {
        let span = self.span(g);
        let Some(k) = self.kinds.get(&def) else { return "unknown kind".into() };
        let (xs, zs) = k.foot(facing);
        let (x, z) = (Self::snap(p.x, xs), Self::snap(p.z, zs));
        let (x0, z0) = ((x / SQ) as i32 - xs / 2, (z / SQ) as i32 - zs / 2);
        if x < 0.0 || z < 0.0 || x0 < 0 || z0 < 0 || x0 + xs > self.w || z0 + zs > self.h {
            return "off the map".into();
        }
        let want = if g.c.is_empty() { 0.0 } else { self.height(k, g, x, z, span) };
        let cw = (g.w + 1) as usize;
        for sz in z0..z0 + zs {
            for sx in x0..x0 + xs {
                let o = self.at[(sx + sz * self.w) as usize];
                if o != 0 && !self.shares(k, facing, sx, sz, x0, z0, o) {
                    let what = if o == FEATURE {
                        "a wreck".to_string()
                    } else {
                        self.stand.get(&o).map_or(format!("unit {o}"), |st| {
                            let there = self.kinds.get(&st.def).and_then(|ok| ok.yard_at(st.facing, sx - st.x, sz - st.z));
                            format!("unit {o} def {} its yard {there:?}, ours {:?}", st.def, k.yard_at(facing, sx - x0, sz - z0))
                        })
                    };
                    return format!("square ({sx},{sz}) taken by {what}");
                }
                if g.c.is_empty() {
                    continue;
                }
                let i = sx as usize + sz as usize * cw;
                let h = (g.c[i] + g.c[i + 1] + g.c[i + cw] + g.c[i + cw + 1]) / 4.0;
                if h < -k.max_water || h > -k.min_water || ((want - h).abs() > k.dif && !(k.floats && h <= 0.0)) {
                    return format!("square ({sx},{sz}) ground {h:.1} against {want:.1} (dif {:.1})", k.dif);
                }
            }
        }
        "fits".into()
    }
    #[allow(clippy::too_many_arguments)]
    fn fits_in(&self, k: &Kind, g: &Ground, px: f32, pz: f32, facing: i32, span: (f32, f32), gone: &[i32]) -> Option<(f32, f32)> {
        let (xs, zs) = k.foot(facing);
        let (x, z) = (Self::snap(px, xs), Self::snap(pz, zs));
        let (x0, z0) = ((x / SQ) as i32 - xs / 2, (z / SQ) as i32 - zs / 2);
        if x < 0.0 || z < 0.0 || x0 < 0 || z0 < 0 || x0 + xs > self.w || z0 + zs > self.h {
            return None;
        }
        // on a vent: one under its middle squares
        if k.geo && !self.vents.iter().any(|v| (v.0 - x).abs() < (xs * 4 - 4) as f32 && (v.1 - z).abs() < (zs * 4 - 4) as f32) {
            return None;
        }
        // no heightmap given: what stands there decides alone
        let want = if g.c.is_empty() { 0.0 } else { self.height(k, g, x, z, span) };
        let cw = (g.w + 1) as usize;
        for sz in z0..z0 + zs {
            for sx in x0..x0 + xs {
                // what stands on the square
                let o = self.at[(sx + sz * self.w) as usize];
                if o != 0 && !gone.contains(&o) && !self.shares(k, facing, sx, sz, x0, z0, o) {
                    return None;
                }
                if g.c.is_empty() {
                    continue;
                }
                let i = sx as usize + sz as usize * cw;
                let h = (g.c[i] + g.c[i + 1] + g.c[i + cw] + g.c[i + cw + 1]) / 4.0;
                if h < -k.max_water || h > -k.min_water || ((want - h).abs() > k.dif && !(k.floats && h <= 0.0)) {
                    return None;
                }
            }
        }
        Some((x, z))
    }
    /// Whether a square something stands on takes this building all the same: the building's own yard is stackable there
    /// (an extractor over a weaker one), or what stands there leaves the square open to building (Recoil `TestBlockSquare`)
    #[allow(clippy::too_many_arguments)]
    fn shares(&self, k: &Kind, facing: i32, x: i32, z: i32, x0: i32, z0: i32, o: i32) -> bool {
        if o == FEATURE {
            return false;
        }
        let Some((s, ok)) = self.stand.get(&o).and_then(|s| Some((s, self.kinds.get(&s.def)?))) else { return true };
        let there = ok.yard_at(s.facing, x - s.x, z - s.z).unwrap_or(BLOCKED);
        let mine = k.yard_at(facing, x - x0, z - z0).unwrap_or(BLOCKED);
        // an open yard's own squares are off the engine's map (`CGroundBlockingObjectMap::OpenBlockingYard`): a finished
        // extractor's corners take a Moho's corners. Counted as taken, every Moho over our extractors was refused, and an
        // Advanced Construction Vehicle ordered to one 4 times in 1,395 frames stopped the game on `unfinished` (sim ro4,
        // f=28053, the extractor at (2512,5328))
        if there == YARD && (self.up.contains(&o) || self.open.as_ref().is_some_and(|v| v.contains(&o))) {
            return true;
        }
        if there & (EXIT_ONLY | UNBUILDABLE) != 0 {
            mine <= STACKABLE
        } else {
            there & BLOCKED == 0 || there == BUILD_ONLY || mine <= GEO_STACKABLE
        }
    }
    /// The nearest place to `p` within `radius` that takes the building with `gap` squares clear round it, and 2 more
    /// beside a lab's yard (`open`), nearest out on the build grid (Recoil `ClosestBuildPos`)
    pub fn nearest(&mut self, g: &Ground, def: i32, p: Vec3, radius: f32, gap: i32, facing: i32) -> Option<(f32, f32)> {
        // the engine's own bounds: the build grid of 2 squares, 1 to 128 steps out
        let step = SQ * 2.0;
        let far = ((radius / step) as i32).clamp(1, 128);
        if self.rings.is_empty() {
            let mut v: Vec<(i32, i32)> = (-128..=128).flat_map(|z| (-128..=128).map(move |x| (x, z))).collect();
            v.sort_by_key(|&(x, z)| x * x + z * z);
            self.rings = v;
        }
        let span = self.span(g);
        let k = self.kinds.get(&def)?;
        // the ground clear round it, measured from the point looked at, before it is set on the grid (as the engine does)
        let free = |x: f32, z: f32| {
            let (xs, zs) = k.foot(facing);
            let (x0, z0) = ((x / SQ) as i32 - xs / 2 - gap, (z / SQ) as i32 - zs / 2 - gap);
            let (x1, z1) = (x0 + xs + 2 * gap, z0 + zs + 2 * gap);
            (z0 - 2..z1 + 2).filter(|z| (0..self.h).contains(z)).all(|z| {
                (x0 - 2..x1 + 2).filter(|x| (0..self.w).contains(x)).all(|x| {
                    !self.crowds(x, z, x >= x0 && x < x1 && z >= z0 && z < z1)
                })
            })
        };
        if k.geo {
            // a vent kind stands only where a vent is: the vents in reach, nearest first, instead of every place
            let mut near: Vec<(f32, f32)> = self
                .vents
                .iter()
                .filter(|v| (v.0 - p.x).hypot(v.1 - p.z) <= radius.max(step))
                .copied()
                .collect();
            near.sort_by(|a, b| (a.0 - p.x).hypot(a.1 - p.z).total_cmp(&(b.0 - p.x).hypot(b.1 - p.z)));
            return near.into_iter().find_map(|v| self.fits_in(k, g, v.0, v.1, facing, span, &[]).filter(|q| free(q.0, q.1)));
        }
        self.rings
            .iter()
            .take((4 * far * far) as usize)
            .find_map(|&(x, z)| {
                let (px, pz) = (p.x + x as f32 * step, p.z + z as f32 * step);
                self.fits_in(k, g, px, pz, facing, span, &[]).filter(|_| free(px, pz))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat() -> (Sites, Vec<f32>) {
        let mut s = Sites::default();
        s.size(64, 64);
        let solar = Kind { xs: 4, zs: 4, dif: 10.0, max_water: 0.0, min_water: -1e6, levels: true, yard: parse_yard("oooo", 4, 4), ..Default::default() };
        let mex = Kind { yard: parse_yard("h cbbc bssb bssb cbbc", 4, 4), ..solar.clone() };
        let moho = Kind { yard: parse_yard("h cssc sbbs sbbs cssc", 4, 4), ..solar.clone() };
        s.kinds.insert(1, solar);
        s.kinds.insert(2, mex);
        s.kinds.insert(3, moho);
        (s, vec![10.0; 65 * 65])
    }

    #[test]
    fn a_plant_on_a_hillside_opens_on_a_step() {
        let (mut s, flat) = flat();
        // 12 x 12 squares, its front third the way out
        let yard = parse_yard(&["oooooo"; 4].join(""), 12, 12).into_iter().chain(parse_yard("eeeeeeeeeeee", 12, 4)).collect();
        s.kinds.insert(6, Kind { xs: 12, zs: 12, dif: 60.0, yard, ..s.kinds[&1].clone() });
        // rising 0.2 an elmo to the south: a tank's 27 degrees (0.109) walks it anywhere
        let hill: Vec<f32> = (0..65 * 65).map(|i| 10.0 + (i / 65) as f32 * 8.0 * 0.2).collect();
        let p = Vec3::new(256.0, 60.0, 256.0);
        let g = Ground { c: &hill, w: 64, h: 64 };
        let mut at = |g: &Ground, f| s.door_slope(g, 6, p, f).unwrap();
        // up and down the hill the plant's level ground ends in a step; along it there is a way out
        assert!(at(&g, 0) > 0.109 && at(&g, 2) > 0.109, "{} {}", at(&g, 0), at(&g, 2));
        assert!(at(&g, 1) < 0.109 && at(&g, 3) < 0.109, "{} {}", at(&g, 1), at(&g, 3));
        // on the flat no door has a step
        let g = Ground { c: &flat, w: 64, h: 64 };
        assert!((0..4).all(|f| at(&g, f) < 1e-3));
        // a plant that does not level its ground leaves none
        s.kinds.get_mut(&6).unwrap().levels = false;
        assert_eq!(s.door_slope(&Ground { c: &hill, w: 64, h: 64 }, 6, p, 0), None);
    }

    #[test]
    fn a_building_takes_its_ground_until_it_falls() {
        let (mut s, c) = flat();
        let p = Vec3::new(256.0, 10.0, 256.0);
        s.lands(7, 1, p, 0);
        let g = Ground { c: &c, w: 64, h: 64 };
        assert_eq!(s.fits(&g, 1, p, 0), None);
        assert_eq!(s.fits(&g, 1, Vec3::new(288.0, 10.0, 256.0), 0), Some((288.0, 256.0)));
        // the nearest free one with a gap of 2 squares is 6 squares off
        let q = s.nearest(&g, 1, p, 200.0, 2, 0).unwrap();
        assert_eq!((q.0 - 256.0).abs().max((q.1 - 256.0).abs()), 48.0);
        assert!(s.falls(7));
        assert_eq!(s.fits(&g, 1, p, 0), Some((256.0, 256.0)));
    }

    /// v1a256: 89 Solar Collectors stood where an Advanced Fusion Reactor found no ground. Ground is free once what stands on it is
    /// reclaimed. The opposite: a second building there, not to be reclaimed, still blocks it
    #[test]
    fn ground_is_free_without_what_is_to_be_reclaimed() {
        let (mut s, c) = flat();
        let (g, p) = (Ground { c: &c, w: 64, h: 64 }, Vec3::new(256.0, 10.0, 256.0));
        s.lands(7, 1, Vec3::new(240.0, 10.0, 256.0), 0);
        assert_eq!((s.fits(&g, 1, p, 0), s.fits_without(&g, 1, p, 0, &[7])), (None, Some((256.0, 256.0))));
        s.lands(8, 1, Vec3::new(272.0, 10.0, 256.0), 0);
        assert_eq!(s.fits_without(&g, 1, p, 0, &[7]), None);
    }

    #[test]
    fn the_engine_does_not_see_a_labs_way_out() {
        let (mut s, c) = flat();
        let g = Ground { c: &c, w: 64, h: 64 };
        // a lab of 4 x 4 whose back half stands and whose front half is its way out
        let lab = Kind { yard: parse_yard("ooee", 4, 4), ..s.kinds[&1].clone() };
        s.kinds.insert(4, lab);
        s.lands(7, 4, Vec3::new(256.0, 10.0, 256.0), 0);
        let front = Vec3::new(256.0, 10.0, 288.0);
        assert_eq!(s.nearest(&g, 1, front, 0.0, 2, 0).filter(|q| *q == (256.0, 288.0)), None);
        s.open = Some(Vec::new());
        assert_eq!(s.nearest(&g, 1, front, 0.0, 2, 0), Some((256.0, 288.0)));
        // on the way out itself nothing is built
        assert_eq!(s.fits(&g, 1, Vec3::new(256.0, 10.0, 272.0), 0), None);
        // a wreck stops no building, but is no clear ground
        s.wreck(front, 4, 4, true);
        assert_eq!(s.fits(&g, 1, front, 0), Some((256.0, 288.0)));
        assert_ne!(s.nearest(&g, 1, front, 0.0, 2, 0), Some((256.0, 288.0)));
        s.wreck(front, 4, 4, false);
        assert_eq!(s.nearest(&g, 1, front, 0.0, 2, 0), Some((256.0, 288.0)));
    }

    #[test]
    fn a_finished_extractor_keeps_two_squares_more_clear() {
        let (mut s, c) = flat();
        let g = Ground { c: &c, w: 64, h: 64 };
        let mex = Kind { yard: parse_yard("h cbbc bssb bssb cbbc", 4, 4), ..s.kinds[&1].clone() };
        s.kinds.insert(5, mex);
        s.open = Some(Vec::new());
        let p = Vec3::new(256.0, 10.0, 256.0);
        s.lands(7, 5, p, 0);
        let far = |s: &mut Sites| s.nearest(&g, 1, p, 200.0, 0, 0).map(|q| (q.0 - 256.0).abs().max((q.1 - 256.0).abs()));
        let before = far(&mut s).expect("a site");
        s.finished(7);
        assert_eq!(far(&mut s), Some(before + 16.0));
        assert!(s.falls(7));
        assert_eq!(far(&mut s), Some(0.0));
    }

    /// A folder that is missing, or holds no compiled script, is told from one that has them
    #[test]
    fn a_missing_script_folder_is_seen() {
        let d = std::env::temp_dir().join(format!("anv_scripts_{}", std::process::id()));
        assert!(!scripts_in(&d));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("corlab.lua"), "").unwrap();
        assert!(!scripts_in(&d));
        std::fs::write(d.join("CORCK.COB"), "").unwrap();
        let there = scripts_in(&d);
        std::fs::remove_dir_all(&d).unwrap();
        assert!(there);
    }

    #[test]
    fn a_fallen_upgrade_gives_the_ground_back_to_what_it_stood_on() {
        let (mut s, c) = flat();
        let p = Vec3::new(256.0, 10.0, 256.0);
        s.lands(7, 1, p, 0);
        s.lands(8, 3, p, 0);
        s.falls(8);
        assert_eq!(s.fits(&Ground { c: &c, w: 64, h: 64 }, 1, p, 0), None);
    }
}
