//! A game's decisions, played again offline by the code the AI runs: the decision tape (src/tape.rs) gives the brain
//! every event and every engine answer it had live, so the brain decides again, and prints its log as it would have.
//! Unchanged code reproduces the game's log line for line (`--check`); changed code shows what it would have decided
//! in the same situation, in seconds, without playing a game (rs164-166: three games spent on one lab-site choice made
//! at 0:50).
//!
//!     cargo run --release --example decide -- ../runs/rs167/g00 [--team 0] [--to 3:00] [--grep ANV-ORDER,ANV-FAC] [--check]
//!
//! `--shared "KEY=a,b;..."` reads a shared fact (`tape::shared`) as given instead of from the tape.
//! `--to` stops at a game time (m:ss) or frame; `--grep` prints only lines holding one of the tags; `--check` sets the
//! replay's log against the game's infolog and reports the first line where they part (the timing lines excepted).
//! The tape is recorded when the game runs with `ANV_TAPE` (minutes) set, as tools/run_match.py does.
//! After the end of the replay the questions the tape had no answer for are listed: changed code that asks the engine
//! something the game never asked gets a neutral answer (tape.rs), and the decisions that rest on it are guesses.
use SkirmishAI::engine;
use SkirmishAI::tape;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).expect("game dir, e.g. ../runs/rs167/g00");
    let opt = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let team: i32 = opt("--team").and_then(|s| s.parse().ok()).unwrap_or(0);
    let to: i32 = opt("--to")
        .map(|s| match s.split_once(':') {
            // a game second is 30 frames (engine fact)
            Some((m, sec)) => {
                (m.parse::<f32>().unwrap_or(0.0) * 60.0 + sec.parse::<f32>().unwrap_or(0.0)) as i32
                    * 30
            }
            None => s.parse().unwrap_or(i32::MAX),
        })
        .unwrap_or(i32::MAX);
    let grep: Vec<String> = opt("--grep")
        .map(|s| s.split(',').map(String::from).collect())
        .unwrap_or_default();
    let check = args.iter().any(|a| a == "--check");
    let path = format!("{dir}/tape_{team}.txt");
    let id = 0;
    let t0 = std::time::Instant::now();
    let (cb, blocks) = tape::open_replay(id, &path).unwrap_or_else(|e| panic!("{path}: {e}"));
    eprintln!(
        "tape {path}: {blocks} updates, read in {:.1} s",
        t0.elapsed().as_secs_f32()
    );
    let mut out: Vec<String> = Vec::new();
    let emit = |lines: Vec<String>, out: &mut Vec<String>| {
        for l in lines {
            if grep.is_empty() || grep.iter().any(|t| l.contains(t.as_str())) {
                if !check {
                    println!("{l}");
                }
                out.push(l);
            }
        }
    };
    // `--shared "KEY=a,b,c;KEY2=..."`: a shared fact read as given instead of from the tape (`tape::shared`), e.g. the
    // allies' starts an AI saw (`Anv_allyStarts 0=5002,7635,3000,9000`)
    for kv in opt("--shared").unwrap_or_default().split(';').filter(|s| !s.is_empty()) {
        if let Some((k, v)) = kv.split_once('=') {
            let v: Vec<f64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            tape::give_shared(id, k.trim(), v);
        }
    }
    let (_, init_events) = tape::enter(id, 0);
    let (mut g, mut b) = engine::start(id, cb);
    for e in &init_events {
        engine::dispatch(&mut g, &mut b, e[0] as i32, &e[1..]);
    }
    emit(tape::take_log(), &mut out);
    // the units in use each game minute (ours and the enemy's we know), the mean over its updates: what the questions are
    // set against (`[ANV-ASK]` units=, the gate's questions per unit)
    let mut units: std::collections::BTreeMap<i32, (f64, f64)> = Default::default();
    for i in 1..blocks {
        let (f, events) = tape::enter(id, i);
        if f > to {
            break;
        }
        let u = units.entry(f / (30 * 60)).or_insert((0.0, 0.0));
        u.0 += (b.world.own.len() + b.world.enemies.len()) as f64;
        u.1 += 1.0;
        for e in &events {
            engine::dispatch(&mut g, &mut b, e[0] as i32, &e[1..]);
        }
        emit(tape::take_log(), &mut out);
    }
    eprintln!("replayed in {:.1} s", t0.elapsed().as_secs_f32());
    let (eng, has) = tape::engine_ms(id);
    if has {
        eprintln!("engine time charged as the game measured it: {eng:.0} ms");
    } else {
        eprintln!("ENGINE TIME NOT ON TAPE: answers were free, every frame reads without the engine's part");
    }
    // the engine questions each game minute, and how many were asked again for the answer they already had (waste)
    for (m, by) in tape::asks(id) {
        let (n, again) = by.values().fold((0, 0), |a, v| (a.0 + v.0, a.1 + v.1));
        let mut top: Vec<_> = by.into_iter().collect();
        top.sort_by(|a, b| b.1 .1.cmp(&a.1 .1).then(b.1 .0.cmp(&a.1 .0)));
        let show = |e: &((&str, &str), (u64, u64))| format!("{}@{}={}/{}", e.0 .1, e.0 .0, e.1 .1, e.1 .0);
        let first: Vec<String> = top.iter().take(8).map(show).collect();
        let u = units.get(&(m as i32)).map_or(0.0, |u| u.0 / u.1.max(1.0));
        eprintln!("[ANV-ASK] m={m} asked={n} again={again} units={u:.0} top(again/asked): {}", first.join(" "));
        // every question asked again for its answer, for the gate (tools/perf_check.py)
        let all: Vec<String> = top.iter().filter(|e| e.1 .1 > 0).map(show).collect();
        eprintln!("[ANV-ASK-AGAIN] m={m} {}", all.join(" "));
    }
    let modelled = tape::modelled(id);
    if !modelled.is_empty() {
        eprintln!("questions the game never asked, answered by a model of the engine from those it did: {modelled:?}");
    }
    let (miss, first) = tape::misses(id);
    if miss.is_empty() {
        eprintln!("every question was answered from the tape");
    } else {
        eprintln!("questions the tape had no answer for (neutral answer given): {miss:?}");
        for k in first {
            eprintln!("  {k}");
        }
    }
    if check {
        // the game's own lines of this AI, from the infolog: "[t=..][f=NNNNNNN] Skirmish AI <name>: msg"
        let log = std::fs::read_to_string(format!("{dir}/infolog.txt")).expect("infolog");
        let msg = |l: &str| -> Option<String> {
            let m = l.split_once("Skirmish AI <")?.1.split_once(">: ")?.1;
            Some(m.to_string())
        };
        // the lines that hold wall time (`[ANV-START] ms ...` too): they differ by the machine's speed, not the decision
        let skip = |m: &str| {
            m.contains("[ANV-TIME]") || m.contains("[ANV-PANIC]") || m.contains("[ANV-START] ms ")
        };
        // the engine cuts an infolog line at its buffer: a line as long as the log's longest was cut, and matches a
        // replay line it begins (vfy276 f=72 `[ANV-ORDER] ... sim`: 32798 chars in the log, 42375 replayed)
        let cap = log.lines().map(str::len).max().unwrap_or(0);
        let live: Vec<(String, bool)> = log
            .lines()
            .filter(|l| l.contains("[ANV"))
            .filter_map(|l| msg(l).map(|m| (m, l.len() == cap)))
            .filter(|(m, _)| !skip(m))
            .filter(|(m, _)| grep.is_empty() || grep.iter().any(|t| m.contains(t.as_str())))
            .collect();
        let ours: Vec<String> = out
            .iter()
            .filter_map(|l| l.split_once("] ").map(|x| x.1.to_string()))
            .filter(|m| !skip(m))
            .collect();
        let n = live.len().min(ours.len());
        let same = |i: usize| live[i].0 == ours[i] || (live[i].1 && ours[i].starts_with(live[i].0.as_str()));
        match (0..n).find(|&i| !same(i)) {
            None => eprintln!(
                "check: the replay matches the game, {n} lines (game {}, replay {})",
                live.len(),
                ours.len()
            ),
            Some(i) => {
                eprintln!("check: parted at line {i} of {n}");
                eprintln!("  game:   {}", live[i].0);
                eprintln!("  replay: {}", ours[i]);
            }
        }
    }
}
