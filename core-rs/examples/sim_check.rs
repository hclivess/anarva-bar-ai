//! The economy model against what happened: every `[ANV-SIM]` state a game logged is played forward by
//! `brain::sim::State::run` (the code the AI runs, not a copy) and set against the truth the harness sampled
//! (`LuaUI/Config/live_series.txt`, team 0, every 5 game seconds) the same seconds later.
//!
//!     cargo run --release --example sim_check -- ../runs/rs122/g00 [secs=30] [converter level to try] [--paths out.csv]
//!
//! `--paths` also writes each state's forecast, second by second (`f,sec,m,e`), for `tools/make_sim_gif.py`.
//!
//! A change to the model is checked here on every logged game, without playing one. The forecast and the truth part
//! because of jobs begun after the state (the AI's next choices); the error on jobs already under way is the model's.
use std::collections::BTreeMap;
use SkirmishAI::brain::sim::State;

fn kv(line: &str, k: &str) -> Option<(f32, f32)> {
    let v = line.split_whitespace().find_map(|w| w.strip_prefix(k))?;
    let (a, b) = v.split_once('/')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

fn main() {
    let mut args: Vec<String> = std::env::args().collect();
    let paths_out = args.iter().position(|a| a == "--paths").map(|i| {
        let p = args.get(i + 1).cloned().expect("--paths <file>");
        args.drain(i..i + 2);
        p
    });
    let mut paths = String::from(
        "f,sec,m,e
",
    );
    let dir = args.get(1).expect("game dir, e.g. ../runs/rs122/g00");
    let secs: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30.0);
    // a converter level to try instead of the logged one (to test the model on games logged before it was read)
    let level: Option<f32> = args.get(3).and_then(|s| s.parse().ok());
    let log = std::fs::read_to_string(format!("{dir}/infolog.txt")).expect("infolog");
    let ser =
        std::fs::read_to_string(format!("{dir}/LuaUI/Config/live_series.txt")).unwrap_or_default();
    // the truth: frame -> (metal, energy) of team 0
    let mut truth: BTreeMap<i32, (f32, f32)> = BTreeMap::new();
    for l in ser.lines().chain(
        log.lines()
            .filter_map(|l| l.split("[HARNESS] stats f=").nth(1)),
    ) {
        let mut w = l.split_whitespace();
        let Some(f) = w.next().and_then(|f| f.parse::<i32>().ok()) else {
            continue;
        };
        if !l.contains("team=0") {
            continue;
        }
        if let (Some((m, _)), Some((e, _))) = (kv(l, "m="), kv(l, "e=")) {
            truth.insert(f, (m, e));
        }
    }
    let ahead = (secs * 30.0) as i32;
    let (mut n, mut em, mut ee, mut bm, mut be) = (0, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    println!(
        "{:>6} {:>6} {:>6} {:>7} {:>7} {:>7} {:>7}  flows",
        "t", "m_now", "e_now", "m_sim", "m_true", "e_sim", "e_true"
    );
    for l in log.lines() {
        let Some(rest) = l.split("[ANV-SIM] f=").nth(1) else {
            continue;
        };
        let Some((f, body)) = rest.split_once(' ') else {
            continue;
        };
        let Ok(f) = f.parse::<i32>() else { continue };
        let body = body.split(" | ").next().unwrap_or(body);
        let (Some(st), Some(&(tm, te))) = (State::parse(body), truth.get(&(f + ahead))) else {
            continue;
        };
        let st = State {
            conv_level: level.unwrap_or(st.conv_level),
            ..st
        };
        let o = st.run(secs);
        for (k, (m, e)) in o.m_path.iter().zip(&o.e_path).enumerate() {
            paths += &format!(
                "{f},{},{m:.1},{e:.1}
",
                k + 1
            );
        }
        n += 1;
        em += (o.m - tm).abs();
        ee += (o.e - te).abs();
        bm += o.m - tm;
        be += o.e - te;
        println!(
            "{:>3}:{:02} {:>6.0} {:>6.0} {:>7.0} {:>7.0} {:>7.0} {:>7.0}  {}",
            f / 1800,
            f / 30 % 60,
            st.m,
            st.e,
            o.m,
            tm,
            o.e,
            te,
            st.flows.len()
        );
    }
    if let Some(p) = paths_out {
        std::fs::write(&p, &paths).expect("write --paths");
    }
    if n > 0 {
        let k = n as f32;
        println!("{n} states, {secs} s ahead: metal |err| {:.0} (bias {:+.0}), energy |err| {:.0} (bias {:+.0})", em / k, bm / k, ee / k, be / k);
    } else {
        println!("no [ANV-SIM] state with a truth sample {secs} s later");
    }
}
