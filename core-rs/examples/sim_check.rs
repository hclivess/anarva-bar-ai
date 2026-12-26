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
use SkirmishAI::brain::sim::{State, WHO_COM, WHO_CON, WHO_LAB, WHO_NANO};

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
    // `--energy`: the store's error split into its two flows over the same seconds - energy made and energy used, and the
    // metal used beside them, forecast / truth (the in-memory world's `truth.txt` rates). A producer ordered after the
    // state raises what was made in truth; a demand overstated raises only what the forecast used
    let flows_too = args.iter().position(|a| a == "--energy").map(|i| args.remove(i)).is_some();
    // `--carry`: a builder whose plan ends within the forecast goes on with its plan's own jobs again, instead of standing
    // idle to the end: how much of what the forecast's metal use misses is the jobs we have yet to give
    // `--nolow`: the builders on low priority share a shortage like the rest, as before 2026-12-26 (`Flow::low`)
    let nolow = args.iter().position(|a| a == "--nolow").map(|i| args.remove(i)).is_some();
    let carry = args.iter().position(|a| a == "--carry").map(|i| args.remove(i)).is_some();
    // `--span`: each state is judged over the seconds its jobs under way and each builder's next one take, as the energy
    // price counts them (`Brain::econ`), instead of the seconds given (which stay the longest)
    let by_span = args.iter().position(|a| a == "--span").map(|i| args.remove(i)).is_some();
    // `--team N`: one team's own states of a team game, whose log holds every team's (`@tN` at the line's end). Read
    // together, a 4v4's states were each held against team 0's store (v1a143)
    let team: Option<u32> = args.iter().position(|a| a == "--team").map(|i| {
        let t = args.get(i + 1).and_then(|t| t.parse().ok()).expect("--team <number>");
        args.drain(i..i + 2);
        t
    });
    let dir = args.get(1).expect("game dir, e.g. ../runs/rs122/g00");
    let secs: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30.0);
    // a converter level to try instead of the logged one (to test the model on games logged before it was read)
    let level: Option<f32> = args.get(3).and_then(|s| s.parse().ok());
    let bytes = std::fs::read(format!("{dir}/infolog.txt")).expect("infolog");
    let mut log = String::from_utf8_lossy(&bytes).into_owned();
    // a team game's four states can't be held against one store: unasked, the first team is read, and that is said
    let several = log.lines().any(|l| l.contains("[ANV-SIM]") && l.trim_end().ends_with("@t1"));
    let team = team.or_else(|| several.then(|| 0));
    if several {
        eprintln!("a team game: team {} is read (--team N for another)", team.unwrap_or(0));
    }
    let tag = team.map(|t| format!("@t{t}"));
    if let Some(tag) = &tag {
        log = log
            .lines()
            .filter(|l| !l.contains("[ANV-SIM]") || l.trim_end().ends_with(tag.as_str()))
            .collect::<Vec<_>>()
            .join("\n");
    }
    // the series names team 0 when no team is asked for
    let who = format!("team={}", team.unwrap_or(0));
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
        if !l.split_whitespace().any(|w| w == who) {
            continue;
        }
        if let (Some((m, _)), Some((e, _))) = (kv(l, "m="), kv(l, "e=")) {
            truth.insert(f, (m, e));
        }
        if let Some((wm, _)) = kv(l, "wasted=") {
            wasted.insert(f, wm);
        }
    }
    // a real game's series has no line for most teams: the store each later state of the same team starts from is the truth
    if team.is_some() && truth.is_empty() {
        for l in log.lines().filter_map(|l| l.split("[ANV-SIM] f=").nth(1)) {
            if let (Some(f), Some((m, _)), Some((e, _))) =
                (l.split(' ').next().and_then(|f| f.parse::<i32>().ok()), kv(l, "m="), kv(l, "e="))
            {
                truth.insert(f, (m, e));
            }
        }
    }
    // second -> (energy made, energy used, metal used) of team 0
    let mut rate: BTreeMap<i32, (f32, f32, f32)> = BTreeMap::new();
    // second -> the energy the converters took (a real game's series only)
    let mut turned: BTreeMap<i32, f32> = BTreeMap::new();
    let mut turned_last: Option<f32> = None;
    if flows_too {
        // a real game's series has the engine's running totals instead: what came in and went out between two samples,
        // put at the second of the later one
        let mut last: Option<(f32, f32, f32)> = None;
        for l in ser.lines().filter(|l| l.split_whitespace().any(|w| w == who)) {
            let at = |k: &str| l.split_whitespace().find_map(|w| w.strip_prefix(k)?.parse::<f32>().ok());
            if let (Some(f), Some(made), Some(used), Some(metal)) = (
                l.split(' ').next().and_then(|f| f.parse::<i32>().ok()),
                at("e_prod="),
                at("e_used="),
                at("m_used="),
            ) {
                if let Some(p) = last {
                    rate.insert(f / 30, (made - p.0, used - p.1, metal - p.2));
                }
                last = Some((made, used, metal));
                if let Some(c) = at("conv_e=") {
                    if let Some(p) = turned_last {
                        turned.insert(f / 30, c - p);
                    }
                    turned_last = Some(c);
                }
            }
        }
        let t = std::fs::read_to_string(format!("{dir}/truth.txt")).unwrap_or_default();
        assert!(!rate.is_empty() || !t.is_empty(), "neither running totals in the series nor truth.txt");
        for l in t.lines().filter(|l| l.starts_with("rate ")) {
            let w: Vec<f32> = l.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
            if w.len() == 8 && w[1] == 0.0 {
                rate.insert(w[0] as i32 / 30, (w[5], w[7], w[4]));
            }
        }
    }
    // whose a job is, which the log doesn't say: its rank is its builder's birth frame, and the truth names who was born then
    let mut whos: BTreeMap<i32, u8> = BTreeMap::new();
    if let Ok(t) = std::fs::read_to_string(format!("{dir}/truth.txt")) {
        whos.insert(0, WHO_COM);
        for w in t.lines().filter(|l| l.starts_with("born ")).map(|l| l.split_whitespace().collect::<Vec<_>>()) {
            if w.len() > 4 && w[2] == "0" {
                let who = match &w[4][3..] {
                    "nanotc" | "nanotct2" => WHO_NANO,
                    "ck" | "cv" | "ca" | "cs" | "ack" | "acv" | "aca" | "rectr" | "fark" | "beaver" | "consul" | "decom" => WHO_CON,
                    _ => WHO_LAB,
                };
                whos.entry(w[1].parse().unwrap_or(-1)).or_insert(who);
            }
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
        let Some(mut st) = State::parse(body) else { continue };
        for x in &mut st.flows {
            x.who = whos.get(&(x.rank as i32)).copied().unwrap_or(0);
        }
        let secs = if by_span { st.next_done(&st.run(secs), secs).unwrap_or(5.0).max(5.0) } else { secs };
        // (the log gives the stores every five seconds)
        let secs = if by_span { (secs / 5.0).ceil() * 5.0 } else { secs };
        let ahead = if by_span { (secs * 30.0) as i32 } else { ahead };
        let Some(&(tm, te)) = truth.get(&(f + ahead)) else { continue };
        if by_span { print!("span={secs} ") }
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
        if nolow {
            st.flows.iter_mut().for_each(|f| f.low = false);
        }
        if carry {
            st = st.carry_on(secs);
        }
        st.gaps = true;
        let o = st.run(secs);
        let mut blamed = String::new();
        if flows_too {
            let made = st.e_make * secs
                + st.flows.iter().zip(&o.done).map(|(x, d)| x.gives_e * (secs - d).max(0.0)).sum::<f32>();
            let used = st.e + made - o.e_waste - o.e;
            let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
            for (_, r) in rate.range(f / 30 + 1..=f / 30 + secs as i32) {
                (a, b, c) = (a + r.0, b + r.1, c + r.2);
            }
            blamed += &format!(" eMade={made:.0}/{a:.0} eUsed={used:.0}/{b:.0} mUsed={:.0}/{c:.0}", o.m_spent);
            // the converters' part of what was used: the rest is what was built with it
            let conv = turned.range(f / 30 + 1..=f / 30 + secs as i32).map(|x| *x.1).sum::<f32>();
            let told: f32 = o.e_conv.iter().sum::<f32>();
            blamed += &format!(" eConv={told:.0}/{conv:.0}");
            let short = |p: &[f32]| p.iter().filter(|x| **x > 0.0).count() as f32 / p.len().max(1) as f32;
            // the store's own word for it: the share of the same seconds each store stood under a twentieth
            let held: Vec<&(f32, f32)> = truth.range(f + 1..=f + ahead).map(|x| x.1).collect();
            let low = |p: &dyn Fn(&(f32, f32)) -> bool| held.iter().filter(|x| p(x)).count() as f32 / held.len().max(1) as f32;
            blamed += &format!(
                " mShort={:.2}/{:.2} eShort={:.2}/{:.2}",
                short(&o.m_gap),
                low(&|x| x.0 < st.m_sto * 0.05),
                short(&o.e_gap),
                low(&|x| x.1 < st.e_sto * 0.05)
            );
            // whose metal it is, at full pace (the flows' own seconds in the run), by `Flow::who`
            let mut by_who = [0.0f32; 6];
            for (i, x) in st.flows.iter().enumerate() {
                let begin = match st.after.get(i).copied().flatten() {
                    Some((j, walk)) => o.done[j] + walk,
                    None => x.start,
                };
                by_who[(x.who as usize).min(5)] += x.m * (o.done[i].min(secs) - begin).max(0.0);
            }
            blamed += &format!(" f={f} secs={secs} who={:.0},{:.0},{:.0},{:.0},{:.0}", by_who[0], by_who[1], by_who[2], by_who[3], by_who[4]);
            // the same quantity on both sides: the forecast's own store under a twentieth; and metal short with energy at
            // hand, the seconds in which metal alone held the spending back
            let ran = |p: &dyn Fn(f32, f32) -> bool| {
                o.m_path.iter().zip(&o.e_path).filter(|x| p(*x.0, *x.1)).count() as f32 / o.m_path.len().max(1) as f32
            };
            let (ms, es) = (st.m_sto * 0.05, st.e_sto * 0.05);
            blamed += &format!(
                " mLow={:.2}/{:.2} eLow={:.2}/{:.2} mOnly={:.2}/{:.2}",
                ran(&|m, _| m < ms),
                low(&|x| x.0 < ms),
                ran(&|_, e| e < es),
                low(&|x| x.1 < es),
                ran(&|m, e| m < ms && e >= es),
                low(&|x| x.0 < ms && x.1 >= es)
            );
        }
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
