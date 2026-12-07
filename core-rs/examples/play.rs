//! A game played in memory (`SkirmishAI::play`): the real brain, one per team, against the world model, with no engine.
//!
//!     cargo run --release --target-dir target/tools3 --example play -- ../runs/e2e003/g00/tape_0.txt \
//!         ../runs/sim/self01 [--teams 2] [--minutes 8] [--seed 1]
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let tape_path = args.first().expect("tape path").clone();
    let out = args.get(1).expect("out dir").clone();
    let teams: usize = opt("--teams").and_then(|s| s.parse().ok()).unwrap_or(2);
    let minutes: f32 = opt("--minutes").and_then(|s| s.parse().ok()).unwrap_or(8.0);
    let seed: u64 = opt("--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
    let trace: Option<i32> = opt("--trace").and_then(|s| s.parse().ok());
    let g00 = format!("{out}/g00");
    std::fs::create_dir_all(&g00).expect("out dir");

    let t_load = std::time::Instant::now();
    let facts = play::Facts::load(&tape_path).unwrap_or_else(|e| panic!("{tape_path}: {e}"));
    let w = Rc::new(RefCell::new(play::Play::new(facts, teams, seed)));
    let shared: Rc<RefCell<dyn tape::World>> = Rc::new(RefCell::new(play::Shared(w.clone())));

    let mut logs: Logs = (0..teams)
        .map(|t| {
            let p = if t == 0 { format!("{g00}/infolog.txt") } else { format!("{g00}/infolog_t{t}.txt") };
            std::io::BufWriter::new(std::fs::File::create(p).expect("log"))
        })
        .collect();
    let wall = std::time::Instant::now();
    eprintln!("tape read: {:.2} s", t_load.elapsed().as_secs_f64());
    let mut emit = |t: usize, lines: Vec<String>, logs: &mut Logs| {
        let s = wall.elapsed().as_secs_f64();
        for l in lines {
            // "[f=0000123] msg" as the engine writes it
            let (f, msg) = l.split_once("] ").unwrap_or(("[f=-000001", l.as_str()));
            let _ = writeln!(logs[t], "[t={:02}:{:02}:{:09.6}]{f}] Skirmish AI <Anarva>: {msg}", (s / 3600.0) as u32,
                ((s / 60.0) as u32) % 60, s % 60.0);
        }
    };

    // the start: every brain built and its start sent before frame 0, then the commanders put down
    let mut ais = Vec::new();
    for t in 0..teams {
        let id = t as i32;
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
            for (n, k) in v.iter().take(12) {
                eprintln!("  t{t} {n:6} {} {}", k.0, k.1);
            }
        }
    }
    let coms: Vec<i32> = ais.iter().map(|(_, b)| b.our_com).collect();
    w.borrow_mut().spawn_commanders(&coms);
    let deliver = |ais: &mut Vec<(SkirmishAI::game::Game, SkirmishAI::brain::Brain)>,
                   logs: &mut Logs,
                   emit: &mut dyn FnMut(usize, Vec<String>, &mut Logs),
                   frame: Option<i32>,
                   update: bool| {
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
    };
    deliver(&mut ais, &mut logs, &mut emit, None, false);

    let mut summary = std::io::BufWriter::new(std::fs::File::create(format!("{g00}/play.txt")).expect("summary"));
    // the truth every 5 game seconds, as the harness widget's `LuaUI/Config/live_series.txt`: stores and what the store
    // threw away so far, for `sim_check` to set each `[ANV-SIM]` forecast (its stores and `wasteM`) against
    std::fs::create_dir_all(format!("{g00}/LuaUI/Config")).expect("series dir");
    let mut series =
        std::io::BufWriter::new(std::fs::File::create(format!("{g00}/LuaUI/Config/live_series.txt")).expect("series"));
    let _ = writeln!(summary, "tape: {tape_path}");
    let _ = writeln!(summary, "teams: {teams} seed: {seed} minutes: {minutes}");
    let last = (minutes * 60.0 * 30.0) as i32;
    // each team's units in use each game minute (its own and the enemy's it knows), the mean over its frames: what its
    // questions are set against (`[ANV-ASK]` units=), as `decide --check` counts them on a replay
    let mut units: Vec<std::collections::BTreeMap<i32, (f64, f64)>> = vec![Default::default(); teams];
    // where the wall time goes: the brains' updates, the world's step, the events delivered (owner, 2026-12-07: "i can
    // accept 0.6s for 60 minutes"; a 12-minute game took 12.7 s while the brains' own timers summed to ~2.6 s)
    let (mut t_upd, mut t_step, mut t_ev) = (0.0f64, 0.0f64, 0.0f64);
    for f in 0..=last {
        let t0 = std::time::Instant::now();
        deliver(&mut ais, &mut logs, &mut emit, Some(f), true);
        let t1 = std::time::Instant::now();
        w.borrow_mut().step();
        let t2 = std::time::Instant::now();
        deliver(&mut ais, &mut logs, &mut emit, Some(f), false);
        t_upd += (t1 - t0).as_secs_f64();
        t_step += (t2 - t1).as_secs_f64();
        t_ev += t2.elapsed().as_secs_f64();
        for (t, (_, b)) in ais.iter().enumerate() {
            let u = units[t].entry(f / (30 * 60)).or_insert((0.0, 0.0));
            u.0 += (b.world.own.len() + b.world.enemies.len()) as f64;
            u.1 += 1.0;
        }
        // the game's end under `deathmode=com` (every real game's setup, `tools/run_match.py`), checked once a second:
        // the harness's lines as its widget writes them (`decided ... dead=true`, `RESULT winners=`), which `swing`
        // and `batch` read for the result (self114: the copy's commander died at 25:23 and the game ran on to 30:00)
        if teams > 1 && f % 30 == 0 {
            let alive = w.borrow_mut().alive_teams();
            if alive.len() < teams {
                for t in (0..teams as i32).filter(|t| !alive.contains(t)) {
                    let _ = writeln!(logs[0], "[t=00:00:00.000000][f={f:07}] [HARNESS] decided f={f} dead=true team={t}");
                }
                let ws: Vec<String> = alive.iter().map(|t| t.to_string()).collect();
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
        if f % 150 == 0 {
            let mut p = w.borrow_mut();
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
                        "[t=00:00:00.000000][f={f:07}] [HARNESS] stats f={f} dead=false team={t} units={} army_m={army:.0}                          static_m={fixed:.0} m_inc={:.1} e_inc={:.0} m={:.0}/{:.0} e={:.0}/{:.0}",
                        own.len(), tm.income[0], tm.income[1], tm.cur[0], sto[0], tm.cur[1], sto[1]
                    )
                })
                .collect();
            for l in stats {
                let _ = writeln!(logs[0], "{l}");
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
            println!("{line}");
            let _ = writeln!(summary, "{line}");
        }
    }
    for l in &mut logs {
        let _ = l.flush();
    }
    {
        let mut tr = std::io::BufWriter::new(std::fs::File::create(format!("{g00}/truth.txt")).expect("truth"));
        for l in &w.borrow().truth {
            let _ = writeln!(tr, "{l}");
        }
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
        for l in tape::ask_lines(t as i32, &units[t]) {
            let _ = writeln!(logs[t], "[t=00:00:00.000000][f=-000001] Skirmish AI <Anarva>: {l}");
            if t == 0 && l.starts_with("[ANV-ASK] ") {
                eprintln!("{}", l.split(" top(").next().unwrap_or(&l));
            }
        }
    }
    let _ = writeln!(summary, "units at the end: {built:?}");
    let _ = writeln!(summary, "unanswered questions: {:?}", p.misses);
    for t in 0..teams {
        let (m, first) = tape::misses(t as i32);
        let _ = writeln!(summary, "wall: updates {t_upd:.2} s, world steps {t_step:.2} s, events {t_ev:.2} s");
    eprintln!("wall: updates {t_upd:.2} s, world steps {t_step:.2} s, events {t_ev:.2} s");
    eprintln!("topics: {:?}", SkirmishAI::engine::TOPICS.iter().enumerate().map(|(i,x)| (i, x.load(std::sync::atomic::Ordering::Relaxed))).filter(|x| x.1 > 0).collect::<Vec<_>>());
    eprintln!("parts run (economy, fight): {:?}", SkirmishAI::brain::PARTS.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect::<Vec<_>>());
    eprintln!("passes by why (event, log, order, store, watching): {:?}", SkirmishAI::brain::WHY.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect::<Vec<_>>());
    let _ = writeln!(summary, "team {t} misses: {m:?} first {first:?}");
    }
    eprintln!("units at the end: {built:?}");
    eprintln!("unanswered: {:?}", p.misses);
    eprintln!("PROF ms: other frames, slow frames, order watch, army own frame, picks, army run, follow_plan, jobs, weigh_builder, -, -, -: {:?}", SkirmishAI::brain::PROF.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)/1000).collect::<Vec<_>>());
    eprintln!("{last} frames in {:.1}s", wall.elapsed().as_secs_f64());
}
