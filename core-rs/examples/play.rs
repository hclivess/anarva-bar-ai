//! A game played in memory (`SkirmishAI::play`): the real brain, one per team, against the world model, with no engine.
//!
//!     cargo run --release --target-dir target/tools3 --example play -- ../runs/e2e003/g00/tape_0.txt \
//!         ../runs/sim/self01 [--teams 2] [--minutes 8] [--seed 1] [--order-delay N] \
//!         [--barb <its install>] [--barb-seed N] [--recorded <orders file>]
//!
//! The tape gives the fixed facts (defs, map, spots, setup). The game is written as the engine writes it: team 0's AI
//! log in `<out>/g00/infolog.txt` (`[t=..][f=NNNNNNN] Skirmish AI <Anarva>: msg`), so `check_game`, `vs_winners`, `swing`
//! and `overview` read it unchanged; team 1's in `infolog_t1.txt`. A summary per minute (both teams' income, units and
//! kills) goes to stdout and `<out>/g00/play.txt`.
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

use SkirmishAI::{engine, play, tape};

type Logs = Vec<std::io::BufWriter<std::fs::File>>;

fn main() {
    // below normal: an in-memory game gives the CPU up to the owner's own BAR (owner, 2026-12-16: "last time i played a
    // real game performance was total shit"); the game it plays is the same, only its wall time can grow
    #[cfg(windows)]
    {
        extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn SetPriorityClass(p: *mut std::ffi::c_void, class: u32) -> i32;
        }
        // BELOW_NORMAL_PRIORITY_CLASS (winbase.h)
        // SAFETY: the current process's pseudo-handle, a documented class
        unsafe { SetPriorityClass(GetCurrentProcess(), 0x4000) };
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let tape_path = args.first().expect("tape path").clone();
    let out = args.get(1).expect("out dir").clone();
    let teams: usize = opt("--teams").and_then(|s| s.parse().ok()).unwrap_or(2);
    let minutes: f32 = opt("--minutes").and_then(|s| s.parse().ok()).unwrap_or(8.0);
    let seed: u64 = opt("--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
    let trace: Option<i32> = opt("--trace").and_then(|s| s.parse().ok());
    // `--barb <dir>`: the last team, and each other the tape's script gives to BARb, is BARb from its own library (`<dir>/SkirmishAI.dll`, e.g. BAR's
    // `data/engine/<version>/AI/Skirmish/BARb/stable`), played behind the same world (`host.rs`): the opponent the real
    // games face, in memory (owner, 2026-12-09: "why do you not play against barb too in memory?")
    let barb_dir: Option<String> = opt("--barb");
    // the teams it plays: the tape's two in a game of one against two
    let barb_teams = match &barb_dir {
        Some(_) => play::barb_teams(&std::fs::read_to_string(std::path::Path::new(&tape_path).with_file_name("script.txt")).unwrap_or_default(), teams),
        None => vec![],
    };
    // `--recorded <orders>`: the last team is a real player's recorded game, their orders frame by frame and no AI
    // (`tools/recorded_foe.py` writes them; owner, 2026-12-20, issue #152: "replay the game against Liduric ... in your
    // memory until you defeat him"). A unit is named by team, kind and how many of that kind were begun before it, as
    // `examples/world_check.rs` names them: a unit the world never built takes no orders
    let recorded: Option<(String, Vec<(i32, Vec<String>)>)> = opt("--recorded").map(|p| {
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
        let mut start = String::new();
        let mut v = Vec::new();
        for l in text.lines() {
            if l.starts_with("start ") {
                start = l.to_string();
            } else if let Some((f, rest)) = l.split_once(' ') {
                v.push((f.parse().unwrap_or(0), rest.split_whitespace().map(str::to_string).collect()));
            }
        }
        (start, v)
    });
    let g00 = format!("{out}/g00");
    std::fs::create_dir_all(&g00).expect("out dir");

    let t_load = std::time::Instant::now();
    let facts = play::Facts::load(&tape_path).unwrap_or_else(|e| panic!("{tape_path}: {e}"));
    let w = Rc::new(RefCell::new(play::Play::new(facts, teams, seed)));
    // the net's delay of an order: fixed when given (`--order-delay`), else drawn order by order (`Play::landing`)
    let order_delay: Option<i32> = opt("--order-delay").and_then(|s| s.parse().ok());
    w.borrow_mut().order_delay = order_delay;
    // a recorded game's own landing frames, one a line: is a split between it and memory the net's doing?
    // the game copy falling behind the server: `frame:behind,frame:behind` (`Play::order_lag`)
    if let Some(s) = opt("--order-lag") {
        w.borrow_mut().order_lag =
            s.split(',').filter_map(|x| x.split_once(':')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect();
    }
    if let Some(p) = opt("--landings") {
        let s = std::fs::read_to_string(&p).expect("the landings file");
        w.borrow_mut().landings = s.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    }
    let shared: Rc<RefCell<dyn tape::World>> = Rc::new(RefCell::new(play::Shared(w.clone())));

    // the start script of the tape's game beside the logs, as a real game leaves it: the map's name for the tools that
    // compare with the same-map winners (`vs_winners`, `check_game`); without it every memory run was set against all
    // 110 1v1 winners (sim m1v1h: lab 81 s read 1.13 spreads late against all, inside the 3 Comet Catcher winners' 70-82 s)
    // Every team that plays here is our Brain, so each `[aiN]` block of a playing team is named ours: the copy named the
    // tape's opponent, and the page labelled the memory opponent "BARb" (sim page1)
    if let Ok(sc) = std::fs::read_to_string(std::path::Path::new(&tape_path).with_file_name("script.txt")) {
        let mut out: Vec<String> = Vec::new();
        let mut block: Vec<String> = Vec::new();
        let flush = |block: &mut Vec<String>, out: &mut Vec<String>| {
            let ai = block.first().is_some_and(|l| l.trim().to_ascii_lowercase().starts_with("[ai"));
            let team = block.iter().find_map(|l| l.trim().strip_prefix("team=").and_then(|v| v.trim_end_matches(';').parse::<usize>().ok()));
            for l in block.drain(..) {
                let k = l.trim().to_ascii_lowercase();
                let hosted = team.is_some_and(|t| barb_teams.contains(&t));
                if ai && !hosted && team.is_some_and(|t| t < teams) && (k.starts_with("shortname=") || k.starts_with("name=")) {
                    let ind = &l[..l.len() - l.trim_start().len()];
                    let key = l.trim().split('=').next().unwrap_or("shortname");
                    // the AI's name, and each player its own name (`Anarva0`, `Anarva1`, as the real script has them)
                    let who = if k.starts_with("name=") { format!("Anarva{}", team.unwrap_or(0)) } else { String::from("Anarva") };
                    out.push(format!("{ind}{key}={who};"));
                } else {
                    out.push(l);
                }
            }
        };
        // a block is a section at the game's own level (`[game] { [ai1] { [options] {...} shortname=...; } }`)
        let mut depth = 0i32;
        for l in sc.lines() {
            if l.trim().starts_with('[') && depth <= 1 {
                flush(&mut block, &mut out);
            }
            depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            block.push(l.to_string());
        }
        flush(&mut block, &mut out);
        let _ = std::fs::write(format!("{g00}/script.txt"), out.join("
") + "
");
    }
    let mut logs: Logs = (0..teams)
        .map(|t| {
            let p = if t == 0 { format!("{g00}/infolog.txt") } else { format!("{g00}/infolog_t{t}.txt") };
            std::io::BufWriter::new(std::fs::File::create(p).expect("log"))
        })
        .collect();
    let wall = std::time::Instant::now();
    eprintln!("tape read: {:.2} s", t_load.elapsed().as_secs_f64());
    // every order given, with the part that gave it (`tape::note_order`), one file a team: what the decision gate's
    // `rate` counts, read order by order (owner, 2026-12-10: "Brain gave 999 orders but did achieve nothing")
    let mut ords: Vec<std::io::BufWriter<std::fs::File>> = (0..teams)
        .map(|t| std::io::BufWriter::new(std::fs::File::create(format!("{g00}/orders_t{t}.txt")).expect("orders")))
        .collect();
    let mut emit = |t: usize, lines: Vec<String>, logs: &mut Logs| {
        let s = wall.elapsed().as_secs_f64();
        for o in tape::take_orders() {
            let _ = writeln!(ords[t], "{o}");
        }
        for l in lines {
            // "[f=0000123] msg" as the engine writes it
            let (f, msg) = l.split_once("] ").unwrap_or(("[f=-000001", l.as_str()));
            let _ = writeln!(logs[t], "[t={:02}:{:02}:{:09.6}]{f}] Skirmish AI <Anarva>: {msg}", (s / 3600.0) as u32,
                ((s / 60.0) as u32) % 60, s % 60.0);
        }
    };

    // the start: every brain built and its start sent before frame 0, then the commanders put down
    let mut ais = Vec::new();
    let mut barb: Vec<SkirmishAI::host::Hosted> = vec![];
    for t in 0..teams {
        let id = t as i32;
        if let (Some(dir), true) = (&barb_dir, barb_teams.contains(&t)) {
            // its options as the real games' start script gives them (`tools/run_match.py`: profile=hard), from the
            // tape's script; the game's data dirs for the files it reads by the game's names
            let sc = std::fs::read_to_string(std::path::Path::new(&tape_path).with_file_name("script.txt")).unwrap_or_default();
            let mut opts: Vec<(String, String)> = sc
                .split(&format!("[ai{t}]"))
                .nth(1)
                .and_then(|b| b.split("[options]").nth(1))
                .and_then(|b| b.split('}').next())
                .map(|b| {
                    b.split(';')
                        .filter_map(|kv| kv.trim().trim_start_matches('{').trim().split_once('='))
                        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
                        .collect()
                })
                .unwrap_or_default();
            // its dice: BARb seeds them from the clock in whole seconds (`CircuitAI::InitOptions`, `time(nullptr)`), so
            // sims begun together all met one opening, and two versions of ours never met the same one (sims by183-by999:
            // four runs a version, one BARb opening each). `--barb-seed N` gives it its own `random_seed` option
            if let Some(s) = opt("--barb-seed") {
                // a second one its own number, or the two would open alike
                let k = teams - 1 - t;
                let s = if k == 0 { s } else { s.parse::<usize>().map_or(s, |n| (n + 1000 * k).to_string()) };
                opts.push(("random_seed".to_string(), s));
            }
            // its profile in place of the tape's (`--barb-profile hard_aggressive`): the owner's game of 2026-12-21 19:11 was
            // lost to BARb `hard_aggressive` (34:00: 100,208 metal lost, 28,882 killed, extractors 22 -> 4), while the memory
            // games all met `hard`, which raids later and less
            if let Some(p) = opt("--barb-profile") {
                opts.retain(|o| o.0 != "profile");
                opts.push(("profile".to_string(), p));
            }
            // the lobby's bonus in percent: for hard_aggressive the step we stand at (`tools/bonus.txt`), as `tools/run_match.py`
            // gives it (owner, 2026-12-30: "make it +0 and after you reliably beat barb +0 in all scenarios then you start adding by +1")
            let given = opts.iter().any(|o| o.0 == "profile" && o.1 == "hard_aggressive");
            let bonus: f32 = opt("--bonus").and_then(|s| s.parse().ok()).unwrap_or_else(|| {
                let step = || std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../tools/bonus.txt")).ok()?.trim().parse().ok();
                if given { step().expect("tools/bonus.txt holds the bonus") } else { 0.0 }
            });
            w.borrow_mut().teams[t].bonus = bonus / 100.0;
            println!("BARb team {t}: bonus +{bonus:.0}%");
            let dir = std::path::PathBuf::from(dir);
            // the game archive's files it reads (`LuaRules/Configs/BARb/...` under `game_config=1`), extracted by
            // `tools/game_files.py` into `runs/game_files`
            let data: Vec<std::path::PathBuf> = opt("--game-files").map(std::path::PathBuf::from).into_iter()
                .chain(std::path::Path::new(&tape_path).ancestors().find(|a| a.ends_with("runs")).map(|r| r.join("game_files")))
                .collect();
            let cb = tape::open_world_all(id, shared.clone());
            // BARb's worker threads read defs where no tape is open (`UnitDef_getHeight`, barb5 3:00)
            tape::share_defs(id, w.borrow().def_facts());
            tape::world_frame(id, -1);
            let h = SkirmishAI::host::Hosted::load(id, &dir, std::path::Path::new(&if t + 1 == teams { format!("{g00}/barb") } else { format!("{g00}/barb{t}") }), data, opts.clone(), cb)
                .unwrap_or_else(|e| panic!("{e}"));
            let r = h.start();
            eprintln!("BARb hosted as team {t}: init {r}, options {opts:?}");
            // what its start asked that the world could not answer, and the files it read: why a start failed
            let (m, first) = tape::misses(id);
            eprintln!("BARb start: {} questions unanswered {:?}; first {:?}", m.values().sum::<u32>(), m, first);
            for l in h.files() {
                eprintln!("BARb file: {l}");
            }
            // its log before the verdict: a failed start says why in it
            emit(t, tape::take_log(), &mut logs);
            if r != 0 {
                for l in logs.iter_mut() {
                    let _ = std::io::Write::flush(l);
                }
                panic!("BARb's start failed ({r})");
            }
            barb.push(h);
            continue;
        }
        // the recorded player has no brain: their orders come from the record (below)
        if recorded.is_some() && t == teams - 1 {
            continue;
        }
        let cb = tape::open_world(id, shared.clone());
        tape::world_frame(id, -1);
        let (g, b) = engine::start(id, cb);
        emit(t, tape::take_log(), &mut logs);
        ais.push((g, b));
    }
    eprintln!("start: {:.2} s (the tape read and every brain started)", t_load.elapsed().as_secs_f64());
    if std::env::var_os("ANV_STARTASKS").is_some() {
        for t in 0..teams as i32 {
            let mut v: Vec<_> = tape::asks(t).get(&0).map(|m| m.iter().map(|(k, x)| (x.0, *k)).collect()).unwrap_or_default();
            v.sort_by(|a, b| b.0.cmp(&a.0));
            eprintln!("  t{t} start questions: {}", v.iter().map(|x| x.0 as u64).sum::<u64>());
            for (n, k) in v.iter().take(12) {
                eprintln!("  t{t} {n:6} {} {}", k.0, k.1);
            }
        }
    }
    let mut coms: Vec<i32> = ais.iter().map(|(_, b)| b.our_com).collect();
    for h in &barb {
        // its side's commander, as the start script gives the team's side (`side=Cortex` in the real games)
        let sc = std::fs::read_to_string(std::path::Path::new(&tape_path).with_file_name("script.txt")).unwrap_or_default();
        let side = sc.split(&format!("[team{}]", h.id)).nth(1).and_then(|b| b.split("side=").nth(1)).and_then(|v| v.split(';').next()).unwrap_or("Cortex").to_string();
        let name = if side.eq_ignore_ascii_case("armada") { "armcom" } else if side.eq_ignore_ascii_case("legion") { "legcom" } else { "corcom" };
        coms.push(w.borrow_mut().def_named(name).unwrap_or(0));
    }
    if let Some((start, _)) = &recorded {
        // their commander, where the record put it
        let q: Vec<&str> = start.split_whitespace().collect();
        let d = w.borrow_mut().def_named(q[2]).unwrap_or_else(|| panic!("no def {}", q[2]));
        coms.push(d);
        w.borrow_mut().start_at(teams - 1, [q[3].parse().unwrap_or(0.0), 0.0, q[4].parse().unwrap_or(0.0)]);
    }
    // `--start0 <x>,<z>`: the first team's commander stands there, whatever its AI chose, so two starts are played by one
    // version over the same seeds. Pinewood Derby: ours chose (326,2302), beside two extractor spots, while the players of
    // both 1v1s on that map stand by the three in the north-west (runs/replays.db 54bc046b (506,813), c425ee6a (619,507))
    if let Some(p) = opt("--start0") {
        let v: Vec<f32> = p.split(',').map(|s| s.trim().parse().expect("--start0 <x>,<z>")).collect();
        assert!(v.len() == 2, "--start0 <x>,<z>");
        w.borrow_mut().start_at(0, [v[0], 0.0, v[1]]);
    }
    w.borrow_mut().spawn_commanders(&coms);
    // the recorded player's units in the world: (team, kind, nth) -> unit, from the world's `born` lines
    let mut rec_ids: std::collections::BTreeMap<(String, String, usize), i32> = Default::default();
    let mut rec_n: std::collections::BTreeMap<(String, String), usize> = Default::default();
    let (mut rec_read, mut rec_i, mut rec_lost, mut rec_given) = (0usize, 0usize, 0u64, 0u64);
    let deliver = |ais: &mut Vec<(SkirmishAI::game::Game, SkirmishAI::brain::Brain)>,
                   logs: &mut Logs,
                   emit: &mut dyn FnMut(usize, Vec<String>, &mut Logs),
                   frame: Option<i32>,
                   update: bool,
                   barb: &[SkirmishAI::host::Hosted]| {
        // the engine's order in a frame (the tape: `F f`, `E 3 f`, then the frame's events): the AI's update reads the
        // world as the last sim left it, then the sim runs and tells what happened. Run the other way round, the update
        // read the frame's sim before its events: a unit killed in it answered as gone, at (0,0) (sim cvseq20)
        for (t, (g, b)) in ais.iter_mut().enumerate() {
            let id = t as i32;
            tape::world_frame(id, frame.unwrap_or(-1));
            if update {
                if let Some(f) = frame {
                    engine::dispatch(g, b, 3, &[f as f64]);
                }
            } else {
                let evs = std::mem::take(&mut w.borrow_mut().events[t]);
                for e in evs {
                    engine::dispatch(g, b, e[0] as i32, &e[1..]);
                }
            }
            emit(t, tape::take_log(), logs);
        }
        for h in barb {
            let t = h.id as usize;
            tape::world_frame(h.id, frame.unwrap_or(-1));
            if update {
                if let Some(f) = frame {
                    h.update(f);
                }
            } else {
                let evs = std::mem::take(&mut w.borrow_mut().events[t]);
                for e in evs {
                    h.event(&e);
                }
            }
            emit(t, tape::take_log(), logs);
        }
    };
    deliver(&mut ais, &mut logs, &mut emit, None, false, &barb);

    let mut summary = std::io::BufWriter::new(std::fs::File::create(format!("{g00}/play.txt")).expect("summary"));
    // the truth tape, written as the game goes (each minute, `truth_out` lines so far)
    let mut truth_file = std::io::BufWriter::new(std::fs::File::create(format!("{g00}/truth.txt")).expect("truth"));
    let mut truth_out = 0usize;
    // the truth every 5 game seconds, as the harness widget's `LuaUI/Config/live_series.txt`: stores and what the store
    // threw away so far, for `sim_check` to set each `[ANV-SIM]` forecast (its stores and `wasteM`) against
    std::fs::create_dir_all(format!("{g00}/LuaUI/Config")).expect("series dir");
    let mut series =
        std::io::BufWriter::new(std::fs::File::create(format!("{g00}/LuaUI/Config/live_series.txt")).expect("series"));
    // every unit every 5 game seconds, as the harness widget's `liveUnits` writes them (team, name, human name, x, z,
    // health %, build %, 1 moves + 2 armed + 4 lab + 8 builder): the live page draws the map and plays its replay from
    // `live_units_hist.txt` and shows the last block from `live_units.txt`; without them a memory game showed nothing
    // there (owner, 2026-12-09: "in memory replay does nothing")
    let mut uhist =
        std::io::BufWriter::new(std::fs::File::create(format!("{g00}/LuaUI/Config/live_units_hist.txt")).expect("units"));
    let mut dhist =
        std::io::BufWriter::new(std::fs::File::create(format!("{g00}/LuaUI/Config/live_dmg_hist.txt")).expect("dmg"));
    let mut track = std::io::BufWriter::new(std::fs::File::create(format!("{g00}/LuaUI/Config/live_track.txt")).expect("track"));
    let mut track_read = 0usize;
    let mut started = false;
    let mut last_units = String::new();
    let _ = writeln!(summary, "tape: {tape_path}");
    let _ = writeln!(summary, "teams: {teams} seed: {seed} minutes: {minutes} order delay: {order_delay:?}");
    let last = (minutes * 60.0 * 30.0) as i32;
    // each team's units in use each game minute (its own and the enemy's it knows), the mean over its frames: what its
    // questions are set against (`[ANV-ASK]` units=), as `decide --check` counts them on a replay
    let mut units: Vec<std::collections::BTreeMap<i32, (f64, f64)>> = vec![Default::default(); teams];
    // where the wall time goes: the brains' updates, the world's step, the events delivered (owner, 2026-12-07: "i can
    // accept 0.6s for 60 minutes"; a 12-minute game took 12.7 s while the brains' own timers summed to ~2.6 s)
    let (mut t_upd, mut t_step, mut t_ev) = (0.0f64, 0.0f64, 0.0f64);
    // from event to event: the next frame anything happens is the earliest of the world's next event (the update of
    // that frame, as the world steps to a frame right after its update and tells its events), a brain's next update that does something (`Brain::due`), and the
    // driver's own second (the game's end, the series, the minute's lines). The frames between are no frames: the world
    // jumps them in one step (`Play::advance_to`) and no brain is called
    let mut f = 0;
    let mut dead: Vec<i32> = Vec::new();
    // the frame each team's energy stall began (`[HARNESS] stall`)
    let mut stalled: Vec<Option<i32>> = vec![None; teams];
    // our units with nothing to do, and the frame that was first seen (the idle gate)
    let mut idle: std::collections::BTreeMap<i32, i32> = Default::default();
    // the gates told so far, by team and kind: each is told once and the game plays on (owner, 2026-12-17)
    let mut fired: std::collections::BTreeSet<(usize, String)> = Default::default();
    let mut stops = 0u64;
    let every = std::env::var_os("ANV_EVERY").is_some();
    let mut why = [0u64; 4];
    let mut wwhy: std::collections::BTreeMap<&'static str, u64> = Default::default();
    let mut bwhy: std::collections::BTreeMap<&'static str, u64> = Default::default();
    while f <= last {
        let from = f;
        let wd = w.borrow_mut().due();
        let sec = from + (-from).rem_euclid(30);
        let f_next = ais.iter().map(|(_, b)| b.due(from)).min().unwrap_or(i32::MAX).min(wd).min(sec).min(last).max(from);
        // `ANV_EVERY`: every frame an update, for checking that the jumps skip only updates that do nothing
        // BARb runs on every frame's update, as the engine calls it
        let f_next = if every || !barb.is_empty() || recorded.is_some() { from } else { f_next };
        f = f_next;
        stops += 1;
        {
            let bd: Vec<i32> = ais.iter().map(|(_, b)| b.due(from)).collect();
            let k = if bd[0] == f { 0 } else if bd.get(1) == Some(&f) { 1 } else if wd == f { 2 } else { 3 };
            why[k] += 1;
            if k == 2 { let r = w.borrow_mut().due_why(); *wwhy.entry(r).or_insert(0) += 1; }
            if k < 2 { let r = ais[k].1.due_why(from); *bwhy.entry(r).or_insert(0) += 1; }
        }
        let t0 = std::time::Instant::now();
        w.borrow_mut().advance_to(f - 1);
        if let Some((_, orders)) = &recorded {
            let mut p = w.borrow_mut();
            for l in &p.truth[rec_read..] {
                let q: Vec<&str> = l.split_whitespace().collect();
                if q.first() == Some(&"born") && q.len() > 4 {
                    let k = (q[2].to_string(), q[4].to_string());
                    let n = rec_n.entry(k.clone()).or_insert(0);
                    rec_ids.insert((k.0, k.1, *n), q[3].parse().unwrap_or(-1));
                    *n += 1;
                }
            }
            rec_read = p.truth.len();
            while rec_i < orders.len() && orders[rec_i].0 <= f {
                let q: Vec<&str> = orders[rec_i].1.iter().map(String::as_str).collect();
                rec_i += 1;
                let unit = |q: &[&str]| rec_ids.get(&(q[0].to_string(), q[1].to_string(), q[2].parse().unwrap_or(0))).copied();
                let at = |q: &[&str]| [q[0].parse().unwrap_or(0.0f32), 0.0, q[1].parse().unwrap_or(0.0f32)];
                let Some(u) = unit(&q) else {
                    rec_lost += 1;
                    continue;
                };
                let mut opt: i16 = q[4].parse().unwrap_or(0);
                let mut r = &q[5..];
                // an order put into the queue at a place (`CMD_INSERT`): `insert <place> <what> ...`
                let first = q[3] == "insert";
                let what = if first { r[0] } else { q[3] };
                let place: usize = if first { opt.max(0) as usize } else { 0 };
                if first {
                    opt = 0;
                    r = &r[1..];
                }
                let o = match what {
                    "idlemode" => {
                        p.passes_on(u);
                        continue;
                    }
                    "repeat" => {
                        p.repeat_on(u, r.first() == Some(&"1"));
                        continue;
                    }
                    // a lab's order carries no place (`corcv  0 0`): the world builds it in the yard
                    "build" => {
                        let pos = if r.len() >= 3 { at(&r[1..]) } else { [0.0; 3] };
                        let facing = r.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
                        p.def_named(r[0]).map(|d| play::Order::Build { def: d, pos, facing })
                    }
                    "move" => Some(play::Order::Move(at(r))),
                    "fight" => Some(play::Order::Fight(at(r))),
                    "patrol" => Some(play::Order::Patrol(at(r))),
                    "wait" => Some(play::Order::Wait),
                    "remove" => Some(play::Order::Remove(r.iter().filter_map(|v| v.parse().ok()).collect())),
                    "guard" => unit(r).map(play::Order::Guard),
                    "repair" => unit(r).map(play::Order::Repair),
                    "attack" => unit(r).map(play::Order::Attack),
                    "reclaim" => unit(r).map(play::Order::Reclaim),
                    _ => None,
                };
                match o {
                    Some(o) if first => {
                        p.insert_at(u, o, f, place);
                        rec_given += 1;
                    }
                    Some(o) => {
                        p.order_at(u, o, opt, f);
                        rec_given += 1;
                    }
                    None => rec_lost += 1,
                }
            }
        }
        let t1 = std::time::Instant::now();
        deliver(&mut ais, &mut logs, &mut emit, Some(f), true, &barb);
        let t2 = std::time::Instant::now();
        w.borrow_mut().advance_to(f);
        let t3 = std::time::Instant::now();
        deliver(&mut ais, &mut logs, &mut emit, Some(f), false, &barb);
        t_step += (t1 - t0).as_secs_f64() + (t3 - t2).as_secs_f64();
        t_upd += (t2 - t1).as_secs_f64();
        t_ev += t3.elapsed().as_secs_f64();
        // the units in use over the frames jumped
        let span = (f + 1 - from) as f64;
        for (t, (_, b)) in ais.iter().enumerate() {
            let u = units[t].entry(f / (30 * 60)).or_insert((0.0, 0.0));
            u.0 += (b.world.own.len() + b.world.enemies.len()) as f64 * span;
            u.1 += span;
        }
        // a question the world gave no answer to: the AI that asked decides on a 0 the engine never gives, so the game says
        // nothing and ends at once. BARb's `Game_getCategoriesFlag` went unanswered, logged and unread, in every game against
        // it up to vt4 (2026-12-13): it rated all guns as unable to hit anything, and our sim wins were against that
        let gap = w.borrow().misses.iter().next().map(|(k, c)| format!("{k} x{c}"));
        if let Some(what) = gap {
            let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] STOP unanswered f={f} {what}");
            let end = format!("stopped at {}:{:02} (f={f}): unanswered, the world has no answer to {what}", f / 1800, f / 30 % 60);
            println!("{end}");
            let _ = writeln!(summary, "{end}");
            break;
        }
        // every gate below is told once per team and kind, and the game plays on to its end (owner, 2026-12-17: "make
        // all the gates non game ending"); the `[HARNESS] STOP <gate>` line is kept as the tools read it (`stop_gates.py`,
        // `gate.py`), and the counts the gates keep go on counting
        // any order refused ends the game at once (owner, 2026-12-11: "ANY 1 INSUBORDINANCE INSTANTLY ENDS A RUNNING GAME
        // OR A SIMULATION"; `Brain::chain` logs it as `[ANV-INSUB]`, `tools/stop_gates.py` insub)
        // the owner's hard gates on churn (2026-12-11): more than 10 orders to one unit in a game minute (`Game::order`,
        // `[ANV-CHURN]`), or a unit turned back before it got where it was sent (`[ANV-DITHER]`; owner, 2026-12-21, in
        // place of the gate on the 10 s hold)
        if let Some((t, why)) = ais.iter().enumerate().find_map(|(t, (g, b))| {
            if g.churn.get() > 0 {
                Some((t, "churn"))
            } else if g.unfinished.get() > 0 {
                // a builder sent from build to build and finishing none (owner, 2026-12-13: "instant game ender")
                Some((t, "unfinished"))
            } else if g.outside.get() > 0 {
                // a unit sent to a place off the map (`Game::inside`)
                Some((t, "outside"))
            } else if g.repeat.get() > 0 {
                // the same order sent to one unit a third time running, from any part (`[ANV-REPEAT]`)
                Some((t, "repeat"))
            } else if b.dither.get() > 0 {
                // a unit turned back toward a place it was sent away from before it got there (`[ANV-DITHER]`)
                Some((t, "dither"))
            } else {
                None
            }
        }) {
            let kind = why;
            if fired.insert((t, kind.to_string())) {
            let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] STOP {why} f={f} team={t}");
            let end = format!("gate failed (played on) at {}:{:02} (f={f}): {why}, team {t}", f / 1800, f / 30 % 60);
            println!("{end}");
            let _ = writeln!(summary, "{end}");
            }
        }
        // the owner's hard rules (2026-12-12, `cause`): work for no event, an engine question outside the one world read,
        // an order outside the one decision round ("there is one commander, one chain of command, one entity making
        // decisions, one entity reading the world. breaking this must trigger a hard game stopping gate")
        if let Some((t, why)) = ais.iter().enumerate().find_map(|(t, (_, b))| {
            let c = b.breaches.get();
            ["unbound", "reader", "decider"].iter().zip(c).find(|(_, n)| *n > 0).map(|(w, _)| (t, *w))
        }) {
            let kind = why;
            if fired.insert((t, kind.to_string())) {
            let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] STOP {why} f={f} team={t}");
            let end = format!("gate failed (played on) at {}:{:02} (f={f}): {why}, team {t}", f / 1800, f / 30 % 60);
            println!("{end}");
            let _ = writeln!(summary, "{end}");
            }
        }
        // a unit ordered outside the side's one plan ends the game at once (owner, 2026-12-14: "add a hard gate that
        // triggers game end when units decide separately"; `brain/command.rs`, `[ANV-APART]`)
        if let Some(t) = ais.iter().position(|(_, b)| b.apart.get() > 0) {
            let kind = "apart";
            if fired.insert((t, kind.to_string())) {
            let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] STOP apart f={f} team={t}");
            let end = format!("gate failed (played on) at {}:{:02} (f={f}): a unit decided apart from the side's plan, team {t}", f / 1800, f / 30 % 60);
            println!("{end}");
            let _ = writeln!(summary, "{end}");
            }
        }
        // a walk timed along the straight line (a ground unit whose ground the walk doors don't know, `[ANV-LINE]`) ends
        // the game at once (owner, 2026-12-15: "we are adding a new hard gate against walking in straight lines. a gate
        // that terminates the game")
        if let Some(t) = ais.iter().position(|(_, b)| b.line.get() > 0) {
            let kind = "line";
            if fired.insert((t, kind.to_string())) {
            let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] STOP line f={f} team={t}");
            let end = format!("gate failed (played on) at {}:{:02} (f={f}): a walk timed along the straight line, team {t}", f / 1800, f / 30 % 60);
            println!("{end}");
            let _ = writeln!(summary, "{end}");
            }
        }
        if let Some(t) = ais.iter().position(|(_, b)| b.insub.get() > 0) {
            let kind = "insub";
            if fired.insert((t, kind.to_string())) {
            let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] STOP insub f={f} team={t}");
            let end = format!("gate failed (played on) at {}:{:02} (f={f}): insubordination, team {t}", f / 1800, f / 30 % 60);
            println!("{end}");
            let _ = writeln!(summary, "{end}");
            }
        }
        // the game's end under `deathmode=com` (every real game's setup, `tools/run_match.py`), checked once a second:
        // the harness's lines as its widget writes them (`decided ... dead=true`, `RESULT winners=`), which `swing`
        // and `batch` read for the result (self114: the copy's commander died at 25:23 and the game ran on to 30:00)
        if teams > 1 && f % 30 == 0 {
            // by allyteam: a team whose commander died is out, its side plays on while an ally stands (2v1)
            let alive = w.borrow_mut().alive_teams();
            let sides = w.borrow_mut().alive_sides();
            let n_sides = { let mut v = w.borrow().ally.clone(); v.sort(); v.dedup(); v.len() };
            let fell: Vec<i32> = (0..teams as i32).filter(|t| !alive.contains(t) && !dead.contains(t)).collect();
            for t in fell {
                dead.push(t);
                let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] decided f={f} dead=true team={t}");
            }
            if sides.len() < n_sides {
                // the winners are the standing side's teams, a fallen ally's among them (the engine's allyteam result)
                let ally = w.borrow().ally.clone();
                let ws: Vec<String> =
                    (0..teams as i32).filter(|&t| sides.contains(&ally[t as usize])).map(|t| t.to_string()).collect();
                let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] final f={f}");
                let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] RESULT winners={}", ws.join(","));
                let end = format!("game over at {}:{:02} (f={f}): winners={}", f / 1800, f / 30 % 60, ws.join(","));
                println!("{end}");
                let _ = writeln!(summary, "{end}");
                break;
            }
        }
        if trace.is_some_and(|k| f % k == 0) {
            eprintln!("f={f}
{}", w.borrow().describe());
        }
        if !started {
            // the start of each team, as the harness logs it at frame 0: the page marks the start boxes from it
            let p = w.borrow();
            for t in 0..teams {
                if let Some(st) = p.teams[t].start {
                    let com = p.units.values().find(|u| u.team == t as i32).map(|u| u.def);
                    let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] start team={t} x={:.0} z={:.0} com={}", st[0], st[2], com.map_or(String::from("?"), |d| d.to_string()));
                }
            }
            started = true;
        }
        if f % 30 == 0 {
            let p = w.borrow_mut();
            let at: Vec<String> = p
                .units
                .values()
                .filter(|u| p.ally[u.team as usize] != p.ally[0] && u.built)
                .filter_map(|u| p.def_loaded(u.def).filter(|d| d.mobile && !d.weapons.is_empty()).map(|d| (u, d)))
                .map(|(u, d)| format!("{}:{}:{:.0}:{:.0}:{:.0}", u.id, d.name, u.pos[0], u.pos[2], d.weapons.iter().map(|w| w.range).fold(0.0, f32::max)))
                .collect();
            let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [TRUTHPOS] f={f} {}", at.join(" "));
        }
        if f % 60 == 0 {
            let p = w.borrow();
            let _ = track.write_all(p.track(f, track_read).as_bytes());
            track_read = p.truth.len();
        }
        if f % 150 == 0 {
            let mut block = format!("{f}
");
            {
                let mut p = w.borrow_mut();
                let us: Vec<(i32, i32, [f32; 3], f32, f32, bool)> =
                    p.units.values().map(|u| (u.team, u.def, u.pos, u.hp, u.progress, u.built)).collect();
                for (t, d, pos, hp, prog, built) in us {
                    let (mobile, armed, builder, health, opts) = {
                        let df = p.def(d);
                        (df.mobile, !df.weapons.is_empty(), df.builder, df.health, df.options.clone())
                    };
                    let lab = builder && !mobile && opts.iter().any(|&o| p.def(o).mobile);
                    let kind = mobile as i32 + 2 * armed as i32 + 4 * lab as i32 + 8 * builder as i32;
                    let hpc = (100.0 * hp / health.max(1.0)).floor() as i32;
                    let bpc = if built { 100 } else { (100.0 * prog).floor() as i32 };
                    let df = p.def(d);
                    let human = if df.human.is_empty() { &df.name } else { &df.human };
                    block += &format!("{t}	{}	{human}	{:.0}	{:.0}	{hpc}	{bpc}	{kind}
", df.name, pos[0], pos[2]);
                }
            }
            let _ = uhist.write_all(block.as_bytes());
            last_units = block;
        }
        if f % 150 == 0 {
            let mut p = w.borrow_mut();
            // damage dealt by each unit type so far, as the harness widget writes `live_dmg_hist.txt` (team, name, human
            // name, hp, metal): the live page's `dmg` bar chart
            {
                let mut block = format!("{f}
");
                let dealt: Vec<_> = p.dealt.iter().map(|(&k, &v)| (k, v)).collect();
                for ((t, d), (hp, m)) in dealt {
                    let df = p.def(d);
                    let human = if df.human.is_empty() { &df.name } else { &df.human };
                    block += &format!("{t}	{}	{human}	{hp:.0}	{m:.1}
", df.name);
                }
                let _ = dhist.write_all(block.as_bytes());
            }
            for t in 0..teams {
                let sto = p.storage(t as i32);
                let tm = &p.teams[t];
                let _ = writeln!(
                    series,
                    "{f} team={t} m={:.1}/{:.0} e={:.1}/{:.0} wasted={:.1}/{:.1}",
                    tm.cur[0], sto[0], tm.cur[1], sto[1], tm.waste[0], tm.waste[1]
                );
            }
        }
        if f % 150 == 0 {
            // what each builder and lab of ours draws in truth, at the cadence of the forecast's own state (`[ANV-SIM]`,
            // every 5 s): its id, kind, the frame it puts up and the metal and energy a second at its build power. Without
            // it the forecast's flows could be set against the world's only in sum: sim gateT 8:00, `now flows=63.7/796`
            // against `use=29.9/300` and no line to say which flow drew what the world did not
            let p = w.borrow();
            for t in 0..teams as i32 {
                let mut parts: Vec<String> = p
                    .units
                    .values()
                    .filter(|u| u.team == t && u.built)
                    .filter_map(|u| {
                        // a lab or builder holding orders that draws nothing: its first order, `!` before it
                        let Some(fr) = u.build_on.or(u.making).and_then(|b| p.units.get(&b)).filter(|y| !y.built) else {
                            let bd = p.def_loaded(u.def)?;
                            // ... and for a lab, what of ours stands in its yard (Recoil `CFactory::StartBuild` waits for it)
                            let h = bd.xs.max(bd.zs) as f32 * 4.0;
                            let yard: Vec<String> = if bd.mobile {
                                vec![]
                            } else {
                                p.units
                                    .values()
                                    .filter(|y| y.id != u.id && y.team == t && y.built)
                                    .filter(|y| (y.pos[0] - u.pos[0]).abs() <= h && (y.pos[2] - u.pos[2]).abs() <= h)
                                    .filter_map(|y| p.def_loaded(y.def).filter(|yd| yd.mobile).map(|yd| format!("{}#{}@{:.0},{:.0}", yd.name, y.id, y.pos[0], y.pos[2])))
                                    .collect()
                            };
                            return (bd.build_speed > 0.0)
                                .then(|| u.queue.front().map(|o| format!("{}:{}!{}{}", u.id, bd.name, format!("{o:?}").split_whitespace().collect::<String>(), if yard.is_empty() { String::new() } else { format!("[yard={}]", yard.join(",")) })))
                                .flatten();
                        };
                        let (bd, fd) = (p.def_loaded(u.def)?, p.def_loaded(fr.def)?);
                        let r = bd.build_speed / fd.build_time.max(f32::EPSILON);
                        Some(format!("{}:{}@{:.0},{:.0}>{}:{:.2}:{:.1}", u.id, bd.name, u.pos[0], u.pos[2], fd.name, r * fd.cost[0], r * fd.cost[1]))
                    })
                    .collect();
                parts.sort();
                let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] draws f={f} team={t} {}", parts.join(" "));
            }
        }
        // the owner's hard gate on idleness (2026-12-13, "STOPS THE GAME WHEN ANYTHING IS IDLE"), as the harness's widget
        // writes it: once a second, every unit of ours with nothing to do; one so for `IDLE_FRAMES` ends the game. An
        // order between two looks starts its count again
        if f % 30 == 0 && f > 0 {
            let mut now: std::collections::BTreeMap<i32, i32> = Default::default();
            let mut over = None;
            let mut p = w.borrow_mut();
            for t in 0..ais.len() {
                for (u, ordered) in p.idle(t as i32) {
                    let since = idle.get(&u).copied().filter(|&s| s > ordered).unwrap_or(f);
                    now.insert(u, since);
                    // told at its first look past the gate in each idle spell: played on, it was told again every second
                    if f - since >= play::IDLE_FRAMES && f - since < play::IDLE_FRAMES + 30 {
                        let (def, pos) = (p.units[&u].def, p.units[&u].pos);
                        let name = p.def(def).name.clone();
                        let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] idle f={f} team={t} u={u} {name}@{:.0},{:.0} since={since}", pos[0], pos[2]);
                        over.get_or_insert((t, format!("{name} #{u} since f={since}")));
                    }
                }
            }
            drop(p);
            idle = now;
            if let Some((t, what)) = over.filter(|(t, _)| fired.insert((*t, "idle".to_string()))) {
                let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] STOP idle f={f} team={t}");
                let end = format!("gate failed (played on) at {}:{:02} (f={f}): idle, team {t}: {what}", f / 1800, f / 30 % 60);
                println!("{end}");
                let _ = writeln!(summary, "{end}");
            }
        }
        // the energy stall, as the harness's widget writes it for the stop gate: paid short of the pull with a store that
        // does not cover it. The figures are the last game second's (`Team::usage`), so once a second misses none
        if f % 30 == 0 && f > 1 {
            for t in 0..teams {
                let (cur, sto, inc, pull, paid) = {
                    let mut p = w.borrow_mut();
                    let sto = p.storage(t as i32)[1];
                    let tm = &p.teams[t];
                    (tm.cur[1], sto, tm.income[1], tm.pull[1], tm.usage[1])
                };
                let short = paid + f32::EPSILON.sqrt() * pull.max(1.0) < pull && cur < pull * 15.0 / 30.0;
                if short != stalled[t].is_some() {
                    let what = match stalled[t].take() {
                        Some(f0) => format!("ends secs={:.1}", (f - f0) as f32 / 30.0),
                        None => {
                            stalled[t] = Some(f);
                            format!("begins e={cur:.0}/{sto:.0} inc={inc:.1} pull={pull:.1} paid={paid:.1}")
                        }
                    };
                    let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] stall f={f} team={t} {what}");
                }
            }
        }
        if f % 1800 == 0 {
            // the harness's truth line, as the engine's widget writes it into the infolog once a minute for both
            // teams: `sim_check` sets the economy forecast against it and `check_game` reads the army and income
            let stats: Vec<String> = (0..teams as i32)
                .map(|t| {
                    let mut p = w.borrow_mut();
                    let sto = p.storage(t);
                    let own: Vec<(i32, bool)> =
                        p.units.values().filter(|u| u.team == t && u.built).map(|u| (u.def, u.built)).collect();
                    let (mut army, mut fixed) = (0.0f32, 0.0f32);
                    for &(d, _) in &own {
                        let df = p.def(d);
                        if df.mobile && !df.weapons.is_empty() && !df.builder {
                            army += df.cost[0];
                        } else if !df.mobile {
                            fixed += df.cost[0];
                        }
                    }
                    let tm = &p.teams[t as usize];
                    format!(
                        "[t=00:00:00.000000][f={f:07}] [HARNESS] stats f={f} dead=false team={t} units={} army_m={army:.0} static_m={fixed:.0} m_inc={:.1} e_inc={:.0} m={:.0}/{:.0} e={:.0}/{:.0} killed_m={:.0} lost_m={:.0} m_excess={:.0} e_excess={:.0}",
                        own.len(), tm.income[0], tm.income[1], tm.cur[0], sto[0], tm.cur[1], sto[1], tm.killed_m, tm.lost_m, tm.waste[0], tm.waste[1]
                    )
                })
                .collect();
            for l in stats {
                let _ = writeln!(logs[0], "{l}");
            }
            // the harness's tech line beside it, the extractors (T1/T2) and builders as the engine's widget counts them: the
            // stop gates' comparison with the players read our extractors as `-` without it (sim gate, 2026-12-10)
            for t in 0..teams as i32 {
                let mut p = w.borrow_mut();
                let (mut m1, mut m2, mut con) = (0, 0, 0);
                let own: Vec<i32> = p.units.values().filter(|u| u.team == t && u.built).map(|u| u.def).collect();
                for d in own {
                    let df = p.def(d);
                    if df.extracts > 0.0 {
                        if df.name.contains("moho") { m2 += 1 } else { m1 += 1 }
                    } else if df.mobile && df.build_speed > 0.0 {
                        con += 1;
                    }
                }
                let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] tech f={f} team={t} mex={m1}/{m2} con={con}");
            }
            let p = w.borrow();
            let mut line = format!("{:>2}:00", f / 1800);
            for t in 0..teams {
                let tm = &p.teams[t];
                let n = p.units.values().filter(|u| u.team == t as i32 && u.built).count();
                line += &format!(
                    " | t{t} m {:.1}/s e {:.0}/s store {:.0}/{:.0} units {n} waste {:.0}/{:.0} orders {}/{}/{}/{}",
                    tm.income[0], tm.income[1], tm.cur[0], tm.cur[1], tm.waste[0], tm.waste[1],
                    tm.orders[0], tm.orders[1], tm.orders[2], tm.orders[3]
                );
            }
            line += &format!(" | kills {} | {:.1}s", p.kills.len(), wall.elapsed().as_secs_f64());
            // the truth so far, each minute: a fault in the hosted AI ends the process mid-game, and the truth written
            // only at the end was lost with it (sim hd0, `FAULT 0xc0000005 at hosted AI +0x2ec596` at 26:00: no truth.txt,
            // so neither the stop gates nor any tool could read the game)
            for l in &p.truth[truth_out..] {
                let _ = writeln!(truth_file, "{l}");
            }
            truth_out = p.truth.len();
            let _ = truth_file.flush();
            println!("{line}");
            let _ = writeln!(summary, "{line}");
        }
        f += 1;
    }
    eprintln!("stops: {stops} of {} frames; brain0/brain1/world/sec {why:?}; world {wwhy:?}; brain {bwhy:?}", last + 1);
    let _ = uhist.flush();
    // the order tape is flushed here: the process ends by `TerminateProcess`, which drops no writer, and every order
    // tape came out empty (sim ch1, ch2: the churn gate's stop with no record of the orders it judged)
    drop(emit);
    for o in &mut ords {
        let _ = o.flush();
    }
    let _ = std::fs::write(format!("{g00}/LuaUI/Config/live_units.txt"), &last_units);
    for l in &mut logs {
        let _ = l.flush();
    }
    {
        // the rest of the truth since the last minute's lines
        for l in &w.borrow().truth[truth_out..] {
            let _ = writeln!(truth_file, "{l}");
        }
        let _ = truth_file.flush();
    }
    let p = w.borrow();
    let mut built: std::collections::BTreeMap<(i32, String), u32> = Default::default();
    let names: Vec<(i32, i32)> = p.units.values().map(|u| (u.team, u.def)).collect();
    drop(p);
    for (t, d) in names {
        let nm = w.borrow_mut().def(d).name.clone();
        *built.entry((t, nm)).or_insert(0) += 1;
    }
    let p = w.borrow();
    // every team's engine questions per game minute, into its infolog as a replay's (`perf_check` reads them there)
    for t in 0..teams {
        // a recorded team has no brain and so no question tape (the scenario runs of tools/scenarios.py ended in a panic here)
        if recorded.is_some() && t == teams - 1 {
            continue;
        }
        for l in tape::ask_lines(t as i32, &units[t]) {
            let _ = writeln!(logs[t], "[t=00:00:00.000000][f=-000001] Skirmish AI <Anarva>: {l}");
            if t == 0 && l.starts_with("[ANV-ASK] ") {
                eprintln!("{}", l.split(" top(").next().unwrap_or(&l));
            }
        }
    }
    let _ = writeln!(summary, "units at the end: {built:?}");
    // what each kind of each team landed on foes, hp and that hp in metal: the pick's forecast `dps` checked against what
    // the shots did (sim seed_od8_2: Recluses read `dps=635` in the pick, 35,200 metal built for 9,000 killed)
    for (&(t, d), &(hp, m)) in &p.dealt {
        let nm = p.def_loaded(d).map_or_else(|| d.to_string(), |x| x.name.clone());
        let _ = writeln!(summary, "dealt {t} {nm} {hp:.0} {m:.0}");
    }
    // the energy each team's shots took (Recoil `CWeapon::UpdateFire`: a weapon with an energy cost fires only on it)
    let shots: Vec<f32> = p.teams.iter().map(|t| t.shot_e).collect();
    let _ = writeln!(summary, "energy shots took, by team: {shots:.0?}");
    eprintln!("energy shots took, by team: {shots:.0?}");
    let _ = writeln!(summary, "unanswered questions: {:?}", p.misses);
    if recorded.is_some() {
        let l = format!("recorded orders: {rec_given} given, {rec_lost} to or at a unit this world doesn't have");
        println!("{l}");
        let _ = writeln!(summary, "{l}");
    }
    for t in 0..teams {
        if recorded.is_some() && t == teams - 1 {
            continue;
        }
        let (m, first) = tape::misses(t as i32);
        let _ = writeln!(summary, "wall: updates {t_upd:.2} s, world steps {t_step:.2} s, events {t_ev:.2} s");
    eprintln!("wall: updates {t_upd:.2} s, world steps {t_step:.2} s, events {t_ev:.2} s");
    eprintln!("topics: {:?}", SkirmishAI::engine::TOPICS.iter().enumerate().map(|(i,x)| (i, x.load(std::sync::atomic::Ordering::Relaxed))).filter(|x| x.1 > 0).collect::<Vec<_>>());
    eprintln!("parts run (economy, fight): {:?}", SkirmishAI::brain::PARTS.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect::<Vec<_>>());
    let _ = writeln!(summary, "team {t} misses: {m:?} first {first:?}");
    }
    eprintln!("units at the end: {built:?}");
    for h in &barb {
        for l in h.files() {
            let _ = writeln!(summary, "BARb file: {l}");
        }
        let (m, _) = tape::misses(h.id);
        let mut v: Vec<_> = m.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        eprintln!("BARb unanswered (top): {:?}", v.iter().take(40).collect::<Vec<_>>());
    }
    eprintln!("unanswered: {:?}", p.misses);
    eprintln!("PROF ms: other frames, slow frames, order watch, army own frame, picks, army run, follow_plan, jobs, weigh_builder, -, -, -: {:?}", SkirmishAI::brain::PROF.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)/1000).collect::<Vec<_>>());
    eprintln!("{last} frames in {:.1}s", wall.elapsed().as_secs_f64());
    // with BARb hosted, the process ends here, every record written, without unloading its library: BARb's own teardown
    // reads freed memory at times (gate run 2026-12-11: `FAULT 0xc0000005 at hosted AI +0xfb561` after the summary's last
    // line, the game won at 22:00; a rerun of the same game ended clean), and the gate read that as a failed game
    if !barb.is_empty() {
        let _ = summary.flush();
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().flush();
        #[cfg(windows)]
        unsafe {
            unsafe extern "system" {
                fn GetCurrentProcess() -> *mut std::ffi::c_void;
                fn TerminateProcess(h: *mut std::ffi::c_void, code: u32) -> i32;
            }
            TerminateProcess(GetCurrentProcess(), 0);
        }
    }
}
