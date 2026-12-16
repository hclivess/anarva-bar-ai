//! The economy model against what happened: every `[ANV-SIM]` state a game logged is played forward by
//! `brain::sim::State::run` (the code the AI runs, not a copy) and set against the truth the harness sampled
//! (`LuaUI/Config/live_series.txt`, team 0, every 5 game seconds) the same seconds later.
//!
//!     cargo run --release --example sim_check -- ../runs/rs122/g00 [secs=30] [converter level to try] [--paths out.csv]
//!
//! `--now` plays the jobs under way alone (every planned job left out): the forecast's spending that is the plans'.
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
    // `--now`: the jobs under way alone, every planned job (a flow after another) left out - how much of the forecast's
    // spending is the plans'
    let now_only = args.iter().position(|a| a == "--now").map(|i| args.remove(i)).is_some();
    // `--blame`: for each state, every flow played without its draw and its gift in turn - the energy and metal the
    // forecast ends with more, the three largest - to name what a wrong forecast spends
    let blame = args.iter().position(|a| a == "--blame").map(|i| args.remove(i)).is_some();
    let dir = args.get(1).expect("game dir, e.g. ../runs/rs122/g00");
    let secs: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30.0);
    // a converter level to try instead of the logged one (to test the model on games logged before it was read)
    let level: Option<f32> = args.get(3).and_then(|s| s.parse().ok());
    let log = std::fs::read_to_string(format!("{dir}/infolog.txt")).expect("infolog");
    let ser =
        std::fs::read_to_string(format!("{dir}/LuaUI/Config/live_series.txt")).unwrap_or_default();
    // the truth: frame -> (metal, energy) of team 0, and the metal its store threw away so far where the series has it
    // (the in-memory world's series: `examples/play.rs`)
    let mut truth: BTreeMap<i32, (f32, f32)> = BTreeMap::new();
    let mut wasted: BTreeMap<i32, f32> = BTreeMap::new();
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
        if let Some((wm, _)) = kv(l, "wasted=") {
            wasted.insert(f, wm);
        }
    }
    let ahead = (secs * 30.0) as i32;
    let (mut n, mut em, mut ee, mut bm, mut be) = (0, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    // the metal thrown away over the same seconds, the forecast's against the truth's (summed over the states)
    let (mut wn, mut ws, mut wt) = (0, 0.0f32, 0.0f32);
    println!(
        "{:>6} {:>6} {:>6} {:>7} {:>7} {:>7} {:>7} {:>6} {:>6}  flows",
        "t", "m_now", "e_now", "m_sim", "m_true", "e_sim", "e_true", "wM_sim", "wM_tru"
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
        let mut st = State {
            conv_level: level.unwrap_or(st.conv_level),
            ..st
        };
        if now_only && !st.after.is_empty() {
            let keep: Vec<bool> = st.after.iter().map(|a| a.is_none()).collect();
            let mut i = 0;
            st.flows.retain(|_| {
                i += 1;
                keep[i - 1]
            });
            st.after.clear();
        }
        let o = st.run(secs);
        let mut blamed = String::new();
        if blame {
            let mut by: Vec<(f32, f32, usize)> = (0..st.flows.len())
                .map(|i| {
                    let mut s = st.clone();
                    let fl = &mut s.flows[i];
                    (fl.m, fl.e, fl.then_m, fl.then_e, fl.gives_m, fl.gives_e) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                    let r = s.run(secs);
                    (r.e - o.e, r.m - o.m, i)
                })
                .collect();
            by.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
            for &(de, dm, i) in by.iter().take(3) {
                let fl = &st.flows[i];
                blamed += &format!(
                    " #{i}{}[e{de:+.0} m{dm:+.0} start={:.0} m={:.2} e={:.1} left={:.0} then_e={:.1} gives_e={:.1}]",
                    st.after.get(i).copied().flatten().map_or(String::new(), |(p, _)| format!(">{p}")),
                    fl.start, fl.m, fl.e, fl.left, fl.then_e, fl.gives_e
                );
            }
        }
        for (k, (m, e)) in o.m_path.iter().zip(&o.e_path).enumerate() {
            paths += &format!(
                "{f},{},{m:.1},{e:.1}
",
                k + 1
            );
        }
        let w_true = wasted.get(&(f + ahead)).zip(wasted.get(&f)).map(|(b, a)| b - a);
        if let Some(wt_) = w_true {
            wn += 1;
            ws += o.m_waste;
            wt += wt_;
        }
        n += 1;
        em += (o.m - tm).abs();
        ee += (o.e - te).abs();
        bm += o.m - tm;
        be += o.e - te;
        println!(
            "{:>3}:{:02} {:>6.0} {:>6.0} {:>7.0} {:>7.0} {:>7.0} {:>7.0} {:>6.0} {:>6}  {}{blamed}",
            f / 1800,
            f / 30 % 60,
            st.m,
            st.e,
            o.m,
            tm,
            o.e,
            te,
            o.m_waste,
            w_true.map_or("-".to_string(), |w| format!("{w:.0}")),
            st.flows.len()
        );
    }
    if let Some(p) = paths_out {
        std::fs::write(&p, &paths).expect("write --paths");
    }
    if n > 0 {
        let k = n as f32;
        println!("{n} states, {secs} s ahead: metal |err| {:.0} (bias {:+.0}), energy |err| {:.0} (bias {:+.0})", em / k, bm / k, ee / k, be / k);
        if wn > 0 {
            println!("metal thrown away over {wn} states: forecast {ws:.0}, truth {wt:.0}");
        }
    } else {
        println!("no [ANV-SIM] state with a truth sample {secs} s later");
    }
}
