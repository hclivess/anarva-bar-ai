//! The ground model (src/brain/ground.rs) against the engine's own path lengths on a game's tape: every walk the game
//! asked the engine (`cmd 17`, the approximate path length), answered again by the ground model, and the two set side
//! by side. Feedback before the model replaces the engine's answer (CLAUDE.md: nothing is left unmodelled).
//!
//!     cargo run --release --example ground_check -- ../runs/vfy279/g00 [--team 0]
use SkirmishAI::brain::ground::{Coarse, Ground, Mover};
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
    // `--to N`: only the walks to the first N distinct destinations (a field is made per destination: on a big map with
    // thousands of them the whole tape takes hours, rs277)
    let n_to: usize = args.iter().position(|a| a == "--to").and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
    let mut dests: Vec<(i32, i32, i32)> = vec![];
    rows.retain(|(v, _)| {
        let k = (v[3] as i32, v[5] as i32, v[6] as i32);
        if dests.contains(&k) { return true; }
        if dests.len() < n_to { dests.push(k); true } else { false }
    });
    // `--coarse`: the walks over the pieces (`Coarse`), a field per (move type, target piece), all kept for the check
    if args.iter().any(|a| a == "--coarse") {
        let t = std::time::Instant::now();
        let mut co: SkirmishAI::det::HashMap<i32, Coarse> = Default::default();
        let mut fields: SkirmishAI::det::HashMap<(i32, u32), (Vec<u32>, Vec<f32>)> = Default::default();
        let (mut err, mut both_none, mut we_none, mut they_none) = (vec![], 0, 0, 0);
        let mut worst: Vec<(f32, Vec3, Vec3, i32, f32, f32, f32)> = vec![];
        let (w, h) = (ground.w, ground.h);
        let bs: usize = args.iter().position(|a| a == "--block").and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(SkirmishAI::brain::ground::BLOCK);
        for (v, ans) in &rows {
            let (a, e, pt, goal) = (Vec3::new(v[0], v[1], v[2]), Vec3::new(v[3], v[4], v[5]), v[6] as i32, v[7]);
            if !co.contains_key(&pt) {
                let Some(c) = ground.coarse(pt, bs) else { continue };
                eprintln!("move type {pt}: {} pieces", c.pieces());
                co.insert(pt, c);
            }
            let c = &co[&pt];
            let key = (pt, ((e.z / 16.0) as u32) << 16 | (e.x / 16.0) as u32);
            if !fields.contains_key(&key) {
                if let Some(f) = c.field(w, h, e) {
                    fields.insert(key, f);
                }
            }
            let ours = fields.get(&key).and_then(|f| c.length(w, h, f, a, e)).map(|l| (l - goal).max(a.d2(&e)));
            let theirs = if *ans > 0.0 { Some(ans.max(a.d2(&e))) } else { None };
            match (ours, theirs) {
                (Some(o), Some(t)) => {
                    err.push(((o - t) / t.max(1.0), o, t));
                    worst.push(((o - t) / t.max(1.0), a, e, pt, goal, o, t));
                }
                (None, None) => both_none += 1,
                (None, Some(_)) => we_none += 1,
                (Some(_), None) => they_none += 1,
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        // the walks the pieces overrate most, with the fine field's answer beside them
        worst.sort_by(|a, b| b.0.total_cmp(&a.0));
        worst.dedup_by(|a, b| (a.1.x - b.1.x).abs() < 1.0 && (a.2.x - b.2.x).abs() < 1.0);
        for x in worst.iter().take(12) {
            let fine = ground.length(x.3, x.1, x.2, x.4, 0);
            println!("  worst {:+.2}: ({:.0},{:.0})->({:.0},{:.0}) pt={} goal={:.0} ours={:.0} engine={:.0} fine={:?} straight={:.0}", x.0, x.1.x, x.1.z, x.2.x, x.2.z, x.3, x.4, x.5, x.6, fine.map(|f| f as i32), x.1.d2(&x.2));
        }
        err.sort_by(|a, b| a.0.total_cmp(&b.0));
        let q = |p: f64| err.get(((err.len() as f64 - 1.0) * p) as usize).map_or(0.0, |e| e.0);
        let within = |x: f32| err.iter().filter(|e| e.0.abs() <= x).count() as f64 / err.len().max(1) as f64 * 100.0;
        println!(
            "coarse: {} engine walks: ours/engine - 1 at p01 {:+.3} p10 {:+.3} p50 {:+.3} p90 {:+.3} p99 {:+.3}; within 5% {:.0}%, 10% {:.0}%; no way: both {both_none}, only ours {we_none}, only engine's {they_none}; {} fields, {ms:.0} ms (pieces made and walked)",
            rows.len(), q(0.01), q(0.10), q(0.50), q(0.90), q(0.99), within(0.05), within(0.10), fields.len()
        );
        // by the engine's length: where the pieces' middles (up to a block's diagonal from the ends) weigh most
        for (lo, hi) in [(0.0, 500.0), (500.0, 1500.0), (1500.0, 4000.0), (4000.0, f32::INFINITY)] {
            let mut e: Vec<f32> = err.iter().filter(|x| x.2 >= lo && x.2 < hi).map(|x| x.0).collect();
            e.sort_by(|a, b| a.total_cmp(b));
            let q = |p: f64| e.get(((e.len() as f64 - 1.0) * p) as usize).copied().unwrap_or(0.0);
            println!("  engine {lo:.0}-{hi:.0}: {} walks p01 {:+.3} p50 {:+.3} p99 {:+.3}", e.len(), q(0.01), q(0.5), q(0.99));
        }
        return;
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
    // how far the walk's start is from ground the mover stands on (squares), for the walks the engine answered and
    // those it found no way for: where the engine's own snap to standing ground stops
    let mut snap: [std::collections::BTreeMap<i32, u32>; 2] = Default::default();
    for (i, (v, ans)) in rows.iter().enumerate() {
        let (a, e, pt) = (Vec3::new(v[0], v[1], v[2]), Vec3::new(v[3], v[4], v[5]), v[6] as i32);
        if let Some(f) = ground.field(pt, e, i as i32 / 64) {
            let (fx, fz) = ((a.x / 16.0) as i32, (a.z / 16.0) as i32);
            let at = |x: i32, z: i32| if x < 0 || z < 0 || x >= ground.w as i32 || z >= ground.h as i32 { f32::INFINITY } else { f[z as usize * ground.w + x as usize] };
            let r = (0..64).find(|&r| (-r..=r).any(|k| [(fx + k, fz - r), (fx + k, fz + r), (fx - r, fz + k), (fx + r, fz + k)].iter().any(|&(x, z)| at(x, z).is_finite()))).unwrap_or(64);
            *snap[(*ans > 0.0) as usize].entry(r).or_default() += 1;
        }
    }
    println!("start's ring to standing ground (squares: walks), engine no way: {:?}", snap[0]);
    println!("start's ring to standing ground (squares: walks), engine answered: {:?}", snap[1]);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    err.sort_by(|a, b| a.0.total_cmp(&b.0));
    let p = |q: f64| err.get(((err.len() as f64 - 1.0) * q) as usize).map(|e| e.0).unwrap_or(0.0);
    let within = |x: f32| err.iter().filter(|e| e.0.abs() <= x).count() as f32 / err.len().max(1) as f32;
    println!(
        "{} engine walks ({} distinct asked): ours/engine - 1 at p01 {:+.3} p10 {:+.3} p50 {:+.3} p90 {:+.3} p99 {:+.3}; within 5% {:.0}%, 10% {:.0}%; no way: both {both_none}, only ours {we_none}, only engine's {they_none}; {made} fields made, {ms:.0} ms ({:.2} ms a field)",
        err.len() + both_none + we_none + they_none, rows.len(), p(0.01), p(0.10), p(0.5), p(0.9), p(0.99), 100.0 * within(0.05), 100.0 * within(0.10), ms / made.max(1) as f64
    );
}
