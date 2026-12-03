//! The ground model (src/brain/ground.rs) against the engine's own path lengths on a game's tape: every walk the game
//! asked the engine (`cmd 17`, the approximate path length), answered again by the ground model, and the two set side
//! by side. Feedback before the model replaces the engine's answer (CLAUDE.md: nothing is left unmodelled).
//!
//!     cargo run --release --example ground_check -- ../runs/vfy279/g00 [--team 0]
use SkirmishAI::brain::ground::{Ground, Mover};
use SkirmishAI::engine;
use SkirmishAI::game::Vec3;
use SkirmishAI::tape;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).expect("game dir");
    let team: i32 = args.iter().position(|a| a == "--team").and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(0);
    let path = format!("{dir}/tape_{team}.txt");
    let (cb, _) = tape::open_replay(0, &path).unwrap();
    let (_, init) = tape::enter(0, 0);
    let (mut g, mut b) = engine::start(0, cb);
    for e in &init {
        engine::dispatch(&mut g, &mut b, e[0] as i32, &e[1..]);
    }
    let mut movers = SkirmishAI::det::HashMap::default();
    for d in b.defs.all.iter().filter(|d| d.path_type >= 0) {
        movers.entry(d.path_type).or_insert(Mover { max_slope: d.max_slope, max_depth: f32::INFINITY, min_water: d.min_water });
    }
    let t = std::time::Instant::now();
    let ground = Ground::new(b.slope.clone(), b.slope_w, &[], movers);
    eprintln!("ground {}x{} squares", ground.w, ground.h);
    // the questions and their first answers
    let text = std::fs::read_to_string(&path).unwrap();
    let mut q: SkirmishAI::det::HashMap<u64, Vec<f32>> = Default::default();
    let mut rows = vec![];
    for l in text.lines() {
        if let Some(r) = l.strip_prefix("D ") {
            let (id, rest) = r.split_once(' ').unwrap_or(("", ""));
            if let Some(c) = rest.strip_prefix("cmd 17 ") {
                let v: Vec<f32> = c.split(' ').filter_map(|x| x.parse().ok()).collect();
                if v.len() >= 8 {
                    q.insert(id.parse().unwrap(), v);
                }
            }
        } else if let Some(r) = l.strip_prefix("K ") {
            let mut it = r.splitn(3, ' ');
            let id: u64 = it.next().unwrap_or("").parse().unwrap_or(u64::MAX);
            if let Some(v) = q.remove(&id) {
                let ans: f32 = it.nth(1).and_then(|a| a.split('\t').next()).and_then(|a| a.strip_prefix('n')).and_then(|a| a.parse().ok()).unwrap_or(0.0);
                rows.push((v, ans));
            }
        }
    }
    let (mut err, mut both_none, mut we_none, mut they_none, mut made) = (vec![], 0, 0, 0, 0);
    for (i, (v, ans)) in rows.iter().enumerate() {
        let (a, e, pt, goal) = (Vec3::new(v[0], v[1], v[2]), Vec3::new(v[3], v[4], v[5]), v[6] as i32, v[7]);
        let ours = ground.length(pt, a, e, goal, i as i32 / 64);
        let theirs = if *ans > 0.0 { Some(ans.max(a.d2(&e))) } else { None };
        match (ours, theirs) {
            (Some(o), Some(t)) => err.push(((o - t) / t.max(1.0), o, t)),
            (None, None) => both_none += 1,
            (None, Some(_)) => we_none += 1,
            (Some(_), None) => they_none += 1,
        }
        made = ground.made.get();
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    err.sort_by(|a, b| a.0.total_cmp(&b.0));
    let p = |q: f64| err.get(((err.len() as f64 - 1.0) * q) as usize).map(|e| e.0).unwrap_or(0.0);
    let within = |x: f32| err.iter().filter(|e| e.0.abs() <= x).count() as f32 / err.len().max(1) as f32;
    println!(
        "{} engine walks ({} distinct asked): ours/engine - 1 at p01 {:+.3} p10 {:+.3} p50 {:+.3} p90 {:+.3} p99 {:+.3}; within 5% {:.0}%, 10% {:.0}%; no way: both {both_none}, only ours {we_none}, only engine's {they_none}; {made} fields made, {ms:.0} ms ({:.2} ms a field)",
        err.len() + both_none + we_none + they_none, rows.len(), p(0.01), p(0.10), p(0.5), p(0.9), p(0.99), 100.0 * within(0.05), 100.0 * within(0.10), ms / made.max(1) as f64
    );
}
