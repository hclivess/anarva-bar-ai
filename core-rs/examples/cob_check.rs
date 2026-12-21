//! The build stances BAR's own unit scripts give, run by `cob::Cob` (Recoil's COB VM, frame by frame), set against
//! the hand tables of `play.rs` (`pose`, `opening`, `piece`).
//!
//!     cargo run --release --example cob_check -- [scripts dir, default ../ref/bar_game/scripts/Units]
//!
//! Builders: from rest (`Create` run until nothing moves), `StartBuilding(heading, 0)` is called and the frames are
//! counted until the engine sees `INBUILDSTANCE` (a builder reads it in its next update: 0 when the call-in set it
//! itself). Two ways: the script alone (`once`, the call made one time), and as Recoil's builder AI makes it, again
//! every slow update until the stance is there (`retry`, `CBuilderCAI::SlowUpdate` -> `ExecuteBuildCmd` ->
//! `CBuilder::StartBuild` -> `ScriptStartBuilding`, every `UNIT_SLOWUPDATE_RATE` frames; each call signals the last
//! one's thread off). Then `StopBuilding` and the frames after it during which a new `StartBuilding` still finds the
//! stance (`hold`), and until the script rests again (`rest`).
//!
//! Plants: from rest the engine opens the yard (`CFactory::Update`: `OpenBlockingYard`, then `Activate`), and its first
//! unit starts in the first update that finds `INBUILDSTANCE` (`CFactory::StartBuild`, which asks `QueryBuildInfo` for
//! the piece to build on).
use std::sync::Arc;
use SkirmishAI::cob::{self, val, Cob, CobFile, GAME_SPEED};

/// `GlobalConstants.h` `UNIT_SLOWUPDATE_RATE`: frames between a unit's slow updates, where the builder AI retries
const UNIT_SLOWUPDATE_RATE: i32 = 15;
/// How long the check waits for any one thing before calling it never (a bound of this tool, not of the game): a
/// minute of game time
const PATIENCE: i32 = 60 * GAME_SPEED;

const BUILDERS: &[&str] = &[
    "armcv", "corcv", "armck", "corck", "cornecro", "armrectr", "armch", "corch", "armbeaver", "cormuskrat", "armack",
    "corack", "armacv", "coracv", "armconsul",
];
const FACTORIES: &[&str] = &["armlab", "corlab", "armvp", "corvp", "armhp", "corhp", "armavp", "coravp", "coralab", "armalab"];

/// `play.rs` `pose`: (frames to open from rest, turret turn deg/s), hold 180 frames (armack 105), lag 1 frame
fn play_pose(name: &str) -> Option<(f32, f32, i32)> {
    let (open, turn) = match name {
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
    Some((open, turn, if name == "armack" { 105 } else { 180 }))
}

/// `play.rs` `Pose::ready` for a builder at rest, facing its site `deg` away: `lag + ceil(open + turn frames)`
fn play_ready(name: &str, deg: f32) -> Option<i32> {
    let (open, turn, _) = play_pose(name)?;
    let frames = if turn > 0.0 { deg.abs() / (turn / GAME_SPEED as f32) } else { 0.0 };
    Some(1 + (open + frames).ceil() as i32)
}

/// `play.rs` `opening`: frames from a plant's first order to its first unit's frame
fn play_opening(name: &str) -> i32 {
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

/// `play.rs` `piece`: (right, front) of the build piece from the plant's middle
fn play_piece(name: &str) -> (f32, f32) {
    match name {
        "armlab" => (0.0, 16.5),
        "armvp" => (0.0, 26.5),
        "armalab" => (0.0, 23.5),
        "armavp" => (0.0, 33.5),
        "corlab" => (-2.5, 1.5),
        "corvp" => (0.0, 17.5),
        "coralab" => (0.0, 13.5),
        "coravp" => (0.0, 31.5),
        _ => (0.0, 0.0),
    }
}

fn load(dir: &str, name: &str) -> Result<Arc<CobFile>, String> {
    let path = format!("{dir}/{name}.cob");
    let bytes = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
    CobFile::parse(name, &bytes).map(Arc::new)
}

/// A finished unit at rest: `Create` run until it settles (no thread due, nothing moving but steady spins; sleepers
/// may loop forever). The
/// unit is whole (`BUILD_PERCENT_LEFT` 0, which `Create` scripts wait on). Returns the frame it rests at
fn rested(file: &Arc<CobFile>) -> (Cob, i32) {
    let mut c = Cob::new(file.clone());
    c.set_value(val::BUILD_PERCENT_LEFT, 0);
    c.create(0, 0);
    let mut f = 0;
    while !c.settled() && f < PATIENCE {
        c.tick(f);
        f += 1;
    }
    (c, f)
}

/// Frames from a call-in at `f0` until the engine's next update finds the stance: 0 when the call set it, else one past
/// the tick that set it. None: never within the check's patience
fn until_stance(c: &mut Cob, f0: i32) -> Option<i32> {
    if c.value(val::INBUILDSTANCE) != 0 {
        return Some(0);
    }
    for f in f0..f0 + PATIENCE {
        c.tick(f);
        if c.value(val::INBUILDSTANCE) != 0 {
            return Some(f + 1 - f0);
        }
    }
    None
}

/// The builder's stance from `f0` as Recoil's builder AI asks for it: `StartBuilding` now and again every slow update
/// until the call returns with the stance (`StartBuild` reads `inBuildStance` right after `ScriptStartBuilding`)
fn retry_stance(c: &mut Cob, f0: i32, h: f32) -> Option<i32> {
    for f in f0..f0 + PATIENCE {
        if (f - f0) % UNIT_SLOWUPDATE_RATE == 0 {
            c.start_building(f, h, 0.0);
            if c.value(val::INBUILDSTANCE) != 0 {
                return Some(f - f0);
            }
        }
        c.tick(f);
    }
    None
}

struct Blinds {
    gets: Vec<(String, i32, u32)>,
    lua: Vec<(String, String, u32)>,
    sets: Vec<(String, i32, u32)>,
    rand: Vec<(String, (), u32)>,
    errors: Vec<(String, u32, String)>,
}

/// Keep the largest count per unit and key: each run is a clone carrying its base's counts
fn keep<K: PartialEq>(list: &mut Vec<(String, K, u32)>, name: &str, k: K, n: u32) {
    match list.iter_mut().find(|x| x.0 == name && x.1 == k) {
        Some(x) => x.2 = x.2.max(n),
        None => list.push((name.into(), k, n)),
    }
}

fn note(b: &mut Blinds, name: &str, c: &Cob) {
    for &(code, n) in &c.blind.gets {
        keep(&mut b.gets, name, code, n);
    }
    for &(code, n) in &c.blind.sets {
        keep(&mut b.sets, name, code, n);
    }
    for &(f, n) in &c.blind.lua {
        keep(&mut b.lua, name, c.file.scripts.get(f).cloned().unwrap_or_default(), n);
    }
    if c.blind.rand > 0 {
        keep(&mut b.rand, name, (), c.blind.rand);
    }
    if c.errors > 0 {
        b.errors.retain(|x| x.0 != name);
        b.errors.push((name.into(), c.errors, c.last_error.clone()));
    }
}

fn show(v: Option<i32>) -> String {
    v.map_or("never".into(), |v| v.to_string())
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "../ref/bar_game/scripts/Units".into());
    let mut b = Blinds { gets: vec![], lua: vec![], sets: vec![], rand: vec![], errors: vec![] };
    let degs = [0.0f32, 90.0, 180.0];
    let mut agree = vec![];
    let mut differ = vec![];

    println!("BUILDERS: frames from StartBuilding at rest until the engine sees INBUILDSTANCE (heading 0/90/180 deg)");
    println!(
        "{:<11} {:>4} | {:>12} | {:>12} | {:>12} | {:>12} | {:>5} {:>5} | {:>6} {:>6}",
        "unit", "made", "new", "new+retry", "after stop", "play.rs", "hold", "rest", "p.hold", "p.turn"
    );
    for &name in BUILDERS {
        let file = match load(&dir, name) {
            Ok(f) => f,
            Err(e) => {
                println!("{name:<11} {e}");
                continue;
            }
        };
        if file.script("StartBuilding").is_none() {
            println!("{name:<11} no StartBuilding: always in stance");
            continue;
        }
        let (base, r) = rested(&file);
        let mut once = vec![];
        let mut retry = vec![];
        let mut last = base.clone();
        for &d in &degs {
            let h = d.to_radians();
            let mut c = base.clone();
            c.start_building(r, h, 0.0);
            once.push(until_stance(&mut c, r));
            note(&mut b, name, &c);
            let mut c2 = base.clone();
            retry.push(retry_stance(&mut c2, r, h));
            if d == 0.0 {
                last = c;
            }
        }
        // hold and rest: from the stance at heading 0, StopBuilding, then a StartBuilding (same heading) d frames later
        // finds the stance in the call while d < hold
        let s0 = r + once[0].unwrap_or(0) + 1;
        let mut stopped = last.clone();
        // the frames between the stance and s0 played out
        for f in r + once[0].unwrap_or(0)..s0 {
            stopped.tick(f);
        }
        stopped.call(s0, "StopBuilding", &[]);
        let finds = |d: i32| -> bool {
            let mut c = stopped.clone();
            for f in s0..s0 + d {
                c.tick(f);
            }
            c.start_building(s0 + d, 0.0, 0.0);
            c.value(val::INBUILDSTANCE) != 0
        };
        // `rest`: the stance dropped and the pieces still
        let mut c = stopped.clone();
        let mut drop = None;
        let mut rest = None;
        for f in s0..s0 + PATIENCE {
            c.tick(f);
            if drop.is_none() && c.value(val::INBUILDSTANCE) == 0 {
                drop = Some(f + 1 - s0);
            }
            if drop.is_some() && c.settled() {
                rest = Some(f + 1 - s0);
                break;
            }
        }
        note(&mut b, name, &c);
        // `closed`: from the rest after a StopBuilding (what a builder idle past its hold meets), StartBuilding again
        let closed: Vec<Option<i32>> = match rest {
            Some(rs) => degs
                .iter()
                .map(|&d| {
                    let mut k = c.clone();
                    k.start_building(s0 + rs, d.to_radians(), 0.0);
                    until_stance(&mut k, s0 + rs)
                })
                .collect(),
            None => vec![None; degs.len()],
        };
        // `hold`: the first d at which a new StartBuilding no longer finds the stance, by halving (it finds it until
        // the stance drops)
        let hold = drop.map(|top| {
            let (mut lo, mut hi) = (0, top + 1);
            if !finds(lo) {
                return 0;
            }
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if finds(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            hi
        });
        let p: Vec<Option<i32>> = degs.iter().map(|&d| play_ready(name, d)).collect();
        let fmt3 = |v: &[Option<i32>]| v.iter().map(|x| show(*x)).collect::<Vec<_>>().join("/");
        let pp = play_pose(name);
        println!(
            "{:<11} {:>4} | {:>12} | {:>12} | {:>12} | {:>12} | {:>5} {:>5} | {:>6} {:>6}",
            name,
            r,
            fmt3(&once),
            fmt3(&retry),
            fmt3(&closed),
            fmt3(&p),
            show(hold),
            show(rest),
            pp.map_or("-".into(), |x| x.2.to_string()),
            pp.map_or("-".into(), |x| format!("{}", x.1)),
        );
        if p.iter().all(|x| x.is_some()) {
            let same = once.iter().zip(&p).all(|(a, b)| a == b);
            let line = format!("{name}: script once {} vs play.rs {}", fmt3(&once), fmt3(&p));
            if same {
                agree.push(line);
            } else {
                differ.push(line);
            }
            let line = format!("{name}: script after a stop {} vs play.rs {}", fmt3(&closed), fmt3(&p));
            if closed.iter().zip(&p).all(|(a, b)| a == b) {
                agree.push(line);
            } else {
                differ.push(line);
            }
            if let (Some(h), Some(x)) = (hold, pp) {
                let line = format!("{name}: hold script {h} vs play.rs {}", x.2);
                if h == x.2 {
                    agree.push(line);
                } else {
                    differ.push(line);
                }
            }
        } else {
            differ.push(format!(
                "{name}: play.rs has no pose (ready at once); script once {}, after a stop {}",
                fmt3(&once),
                fmt3(&closed)
            ));
        }
    }

    println!();
    println!("PLANTS: frames from the yard's opening (OpenBlockingYard + Activate) until the first unit can start");
    println!("{:<9} {:>5} | {:>6} {:>8} | {:>8} | {:<14} {:>14}", "plant", "rest", "stance", "yardset", "play.rs", "build piece", "play.rs piece");
    for &name in FACTORIES {
        let file = match load(&dir, name) {
            Ok(f) => f,
            Err(e) => {
                println!("{name:<9} {e}");
                continue;
            }
        };
        let (mut c, r) = rested(&file);
        // `CFactory::Update`: `OpenBlockingYard` (yardOpen true), then `script->Activate()`
        c.set_value(val::YARD_OPEN, 1);
        c.sets.clear();
        c.call(r, "Activate", &[]);
        let stance = until_stance(&mut c, r);
        // the frame the script itself first set YARD_OPEN, as the next update sees it
        let yard = c.sets.iter().find(|s| s.code == val::YARD_OPEN).map(|s| if s.frame == r { 0 } else { s.frame + 1 - r });
        let at = r + stance.unwrap_or(0);
        let piece = c.query_build_info(at);
        let pname = c.file.pieces.get(piece.max(0) as usize).cloned().unwrap_or_else(|| "-".into());
        // `CFactory::StartBuild` then calls the plant's `StartBuilding()`
        c.call(at, "StartBuilding", &[]);
        note(&mut b, name, &c);
        let po = play_opening(name);
        let pp = play_piece(name);
        println!(
            "{:<9} {:>5} | {:>6} {:>8} | {:>8} | {:<14} {:>14}",
            name,
            r,
            show(stance),
            show(yard),
            po,
            format!("{piece} {pname}"),
            format!("{:.1},{:.1}", pp.0, pp.1),
        );
        // a Lua unit script of the same name (`scripts/Units/<name>.lua`) is what the game runs for some plants (the
        // unit def's `script`): then this .cob's timing is not the game's
        let lus = std::path::Path::new(&format!("{dir}/{name}.lua")).exists();
        if lus {
            println!("{:<9} ^ has {name}.lua: the game may run that instead of this .cob", "");
        }
        let line = format!(
            "{name}: script stance {} vs play.rs opening {po}{}",
            show(stance),
            if lus { " (a .lua script exists)" } else { "" }
        );
        if stance == Some(po) {
            agree.push(line);
        } else {
            differ.push(line);
        }
    }

    println!();
    println!("AGREE ({}):", agree.len());
    for l in &agree {
        println!("  {l}");
    }
    println!("DIFFER ({}):", differ.len());
    for l in &differ {
        println!("  {l}");
    }
    println!();
    println!("BLIND (asked of the unit, not supplied; read 0):");
    let mut codes: Vec<i32> = b.gets.iter().map(|x| x.1).collect();
    codes.sort();
    codes.dedup();
    for code in codes {
        let units: Vec<String> = b.gets.iter().filter(|x| x.1 == code).map(|x| format!("{}x{}", x.0, x.2)).collect();
        println!("  get {} ({code}): {}", val::name(code), units.join(" "));
    }
    for (u, code, n) in &b.sets {
        println!("  set {code} unknown to the engine: {u} x{n}");
    }
    let mut luas: Vec<&String> = b.lua.iter().map(|x| &x.1).collect();
    luas.sort();
    luas.dedup();
    for l in luas {
        let units: Vec<String> = b.lua.iter().filter(|x| &x.1 == l).map(|x| format!("{}x{}", x.0, x.2)).collect();
        println!("  lua {l}: {}", units.join(" "));
    }
    for (u, _, n) in &b.rand {
        println!("  rand: {u} x{n} (low bound taken)");
    }
    for (u, n, e) in &b.errors {
        println!("  script errors: {u} x{n}, last: {e}");
    }
    let _ = cob::TICK_MS;
}
