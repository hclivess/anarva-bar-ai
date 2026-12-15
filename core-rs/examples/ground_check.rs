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
        movers.entry(d.path_type).or_insert(Mover { slope_mod: 0.0, class: -1, depth_mod: Vec::new(), max_slope: d.max_slope, max_depth: f32::INFINITY, min_water: d.min_water });
    }
    let t = std::time::Instant::now();
    let ground = Ground::new(b.slope.clone(), b.slope_w, &[], movers);
    eprintln!("ground {}x{} squares", ground.w, ground.h);
    // `--at x,z`: the ground at a point as the start gadget tests it (a stand there and a step each way): each square's
    // slope and whether the commander's move type stands on it (why a start was refused)
    if let Some(at) = args.iter().position(|a| a == "--at").and_then(|i| args.get(i + 1)) {
        let v: Vec<f32> = at.split(',').filter_map(|x| x.parse().ok()).collect();
        let c = Vec3::new(v[0], 0.0, v[1]);
        for d in b.defs.all.iter().filter(|d| d.path_type >= 0 && d.name.ends_with("com")) {
            println!("{} path_type={} max_slope={:.3}", d.name, d.path_type, d.max_slope);
            for dz in [-32.0f32, -16.0, 0.0, 16.0, 32.0] {
                let row: Vec<String> = [-32.0f32, -16.0, 0.0, 16.0, 32.0]
                    .iter()
                    .map(|&dx| {
                        let p = Vec3::new(c.x + dx, 0.0, c.z + dz);
                        let ok = ground.stands_at(d.path_type, p) == Some(true);
                        format!("{:.3}{}", ground.slope_at(p), if ok { " " } else { "x" })
                    })
                    .collect();
                println!("  {}", row.join(" "));
            }
        }
        return;
    }
    // `--way <unit> x,z x,z [reach]`: one walk on the bare ground (no buildings) as the world model plans it
    // (`Ground::raw`, then `Ground::way`): its points and whether it gets there. A walk that stops short in a game is
    // asked here first, to tell the ground from what stood on it
    if let Some(i) = args.iter().position(|a| a == "--way") {
        let name = args.get(i + 1).expect("unit");
        let pt = |s: &String| { let v: Vec<f32> = s.split(',').filter_map(|x| x.parse().ok()).collect(); Vec3::new(v[0], 0.0, v[1]) };
        let (a, z) = (pt(args.get(i + 2).expect("from")), pt(args.get(i + 3).expect("to")));
        let reach: f32 = args.get(i + 4).and_then(|s| s.parse().ok()).unwrap_or(8.0);
        let d = b.defs.all.iter().find(|d| &d.name == name).expect("unit name");
        // `--truth <truth.txt> --when F`: every building standing at frame F (its `born`, no `dead` yet) put on the ground,
        // its footprint by its size and taken unturned (a building turned a quarter is seen 8 elmos off at most)
        if let (Some(tp), Some(at)) = (
            args.iter().position(|a| a == "--truth").and_then(|i| args.get(i + 1)),
            args.iter().position(|a| a == "--when").and_then(|i| args.get(i + 1)).and_then(|s| s.parse::<i32>().ok()),
        ) {
            let mut up: std::collections::BTreeMap<i64, (String, f32, f32)> = Default::default();
            for l in std::fs::read_to_string(tp).unwrap().lines() {
                let w: Vec<&str> = l.split(' ').collect();
                if w.len() < 7 || w[1].parse::<i32>().unwrap_or(i32::MAX) > at { continue; }
                let id: i64 = w[3].parse().unwrap_or(-1);
                match w[0] {
                    "born" => { up.insert(id, (w[4].to_string(), w[5].parse().unwrap_or(0.0), w[6].parse().unwrap_or(0.0))); }
                    "dead" => { up.remove(&id); }
                    _ => {}
                }
            }
            let mut n = 0;
            for (k, x, z) in up.values() {
                if let Some(bd) = b.defs.all.iter().find(|q| &q.name == k && !q.mobile) {
                    ground.change(Vec3::new(*x, 0.0, *z), bd.xsize as f32 * 4.0, bd.zsize as f32 * 4.0, true);
                    n += 1;
                }
            }
            println!("{n} buildings standing at f={at}");
        }
        println!("{} path_type={} raw={:?}", d.name, d.path_type, ground.raw(d.path_type, a, z, reach).map(|q| (q.x as i32, q.z as i32)));
        match ground.way(d.path_type, a, z, reach) {
            Some((pts, there)) => {
                println!("there={there} pts={}", pts.iter().map(|q| format!("{:.0},{:.0}", q.x, q.z)).collect::<Vec<_>>().join(" "));
                // each leg of the way: open (`line_open`) or not, as the world model's walk checks it after its arc
                let mut c = a;
                for q in &pts {
                    println!("  {:.0},{:.0} -> {:.0},{:.0} open={} built_end={}", c.x, c.z, q.x, q.z, ground.line_open(d.path_type, c, *q), ground.built(*q));
                    c = *q;
                }
            }
            None => println!("no way"),
        }
        return;
    }
    // the questions and their first answers
    let text = std::fs::read_to_string(&path).unwrap();
    // `--route [N]`: the engine's waypoints (`cmd 18 n 16 <walk>`, the n-th of the walk asked by `cmd 16`) against the
    // course over the pieces (`Coarse::route`, cut at the goal as `start::walk_way` cuts it): the length of each and
    // the farthest our course strays from theirs (each of our points to their nearest segment)
    if let Some(i) = args.iter().position(|a| a == "--route") {
        let n_max: usize = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
        let mut wq: SkirmishAI::det::HashMap<u64, (String, usize)> = Default::default();
        let mut ways: std::collections::BTreeMap<String, Vec<(usize, Vec3)>> = Default::default();
        for l in text.lines() {
            if let Some(r) = l.strip_prefix("D ") {
                let (id, rest) = r.split_once(' ').unwrap_or(("", ""));
                if let Some(c) = rest.strip_prefix("cmd 18 ") {
                    let mut it = c.splitn(3, ' ');
                    let (Some(nth), Some("16"), Some(walk)) = (it.next(), it.next(), it.next()) else { continue };
                    if let (Ok(id), Ok(nth)) = (id.parse(), nth.parse()) {
                        wq.insert(id, (walk.to_string(), nth));
                    }
                }
            } else if let Some(r) = l.strip_prefix("K ") {
                let mut it = r.splitn(3, ' ');
                let id: u64 = it.next().unwrap_or("").parse().unwrap_or(u64::MAX);
                if let Some((walk, nth)) = wq.remove(&id) {
                    let a = it.nth(1).and_then(|a| a.split('\t').next()).and_then(|a| a.strip_prefix('a')).unwrap_or("");
                    let v: Vec<f32> = a.split(' ').filter_map(|x| x.parse().ok()).collect();
                    if v.len() == 3 && v[0] >= 0.0 && v[2] >= 0.0 {
                        let w = ways.entry(walk).or_default();
                        if !w.iter().any(|x| x.0 == nth) {
                            w.push((nth, Vec3::new(v[0], v[1], v[2])));
                        }
                    }
                }
            }
        }
        let (w, h) = (ground.w, ground.h);
        let mut co: SkirmishAI::det::HashMap<i32, Coarse> = Default::default();
        let mut fields: SkirmishAI::det::HashMap<(i32, u32), (Vec<u32>, Vec<f32>)> = Default::default();
        let len = |r: &[Vec3]| r.windows(2).map(|x| x[0].d2(&x[1])).sum::<f32>();
        let seg = |p: Vec3, a: Vec3, b: Vec3| {
            let (dx, dz) = (b.x - a.x, b.z - a.z);
            let l2 = dx * dx + dz * dz;
            let t = if l2 > 0.0 { (((p.x - a.x) * dx + (p.z - a.z) * dz) / l2).clamp(0.0, 1.0) } else { 0.0 };
            ((p.x - a.x - t * dx).powi(2) + (p.z - a.z - t * dz).powi(2)).sqrt()
        };
        let (mut ratio, mut stray, mut none) = (vec![], vec![], 0usize);
        let t = std::time::Instant::now();
        for (walk, mut pts) in ways.into_iter().take(n_max) {
            let v: Vec<f32> = walk.split(' ').filter_map(|x| x.parse().ok()).collect();
            if v.len() < 8 {
                continue;
            }
            let (a, e, pt, goal) = (Vec3::new(v[0], v[1], v[2]), Vec3::new(v[3], v[4], v[5]), v[6] as i32, v[7]);
            pts.sort_by_key(|x| x.0);
            let mut theirs = vec![a];
            for (_, p) in pts {
                if theirs.last().is_some_and(|q| q.d2(&p) < 1.0) {
                    break;
                }
                theirs.push(p);
            }
            if theirs.len() < 2 {
                continue;
            }
            if !co.contains_key(&pt) {
                let Some(c) = ground.coarse(pt, 2 * SkirmishAI::brain::ground::BLOCK) else { continue };
                co.insert(pt, c);
            }
            let c = &co[&pt];
            let key = (pt, ((e.z / 16.0) as u32) << 16 | (e.x / 16.0) as u32);
            if !fields.contains_key(&key) {
                if let Some(f) = c.field(w, h, e) {
                    fields.insert(key, f);
                }
            }
            let Some(ours) = fields.get(&key).and_then(|f| c.route(w, h, f, a, e)).map(|r| SkirmishAI::brain::ground::cut_at(r, e, goal)) else {
                none += 1;
                continue;
            };
            // the engine's waypoints are the start of its walk only (its long search not finished in the call: ~4 points,
            // ~40 elmos, then the last repeated), so ours is set against them where they go - their points' distance
            // from our course - and its length against the walk's length the AI reads (`Coarse::length`)
            let lw = fields.get(&key).and_then(|f| c.length(w, h, f, a, e)).map(|l| (l - goal).max(a.d2(&e))).unwrap_or(0.0);
            ratio.push(len(&ours) / lw.max(1.0));
            let far = theirs.iter().map(|&p| ours.windows(2).map(|s| seg(p, s[0], s[1])).fold(f32::INFINITY, f32::min)).fold(0.0, f32::max);
            stray.push(far);
            if std::env::var("ROUTE_SHOW").is_ok() && ratio.len() <= 6 {
                let f = |r: &[Vec3]| r.iter().map(|p| format!("{:.0},{:.0}", p.x, p.z)).collect::<Vec<_>>().join(" ");
                println!("pt={pt} goal={goal:.0} engine[{:.0}]: {}
  ours[{:.0}]: {}", len(&theirs), f(&theirs), len(&ours), f(&ours));
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        let q = |v: &mut Vec<f32>, p: f64| {
            v.sort_by(|a, b| a.total_cmp(b));
            v.get(((v.len().max(1) - 1) as f64 * p) as usize).copied().unwrap_or(0.0)
        };
        println!(
            "routes {} (no course of ours: {none}) in {ms:.0} ms: course length / walk length p10 {:.2} median {:.2} p90 {:.2}; the engine's waypoints off our course (elmos) median {:.0} p90 {:.0} p99 {:.0}",
            ratio.len(), q(&mut ratio, 0.1), q(&mut ratio, 0.5), q(&mut ratio, 0.9), q(&mut stray, 0.5), q(&mut stray, 0.9), q(&mut stray, 0.99)
        );
        return;
    }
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
        let (mut they_kind, mut they_ex) = ([0usize; 2], Vec::<String>::new());
        let mut they_dest: std::collections::BTreeMap<(i32, i32, i32, i32), usize> = Default::default();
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
                (Some(o), None) => {
                    they_none += 1;
                    // the engine's answer when it had none: 0 (the walker already within the goal) or below (no way)
                    let k = if *ans == 0.0 { 0 } else { 1 };
                    they_kind[k] += 1;
                    if k == 1 {
                        *they_dest.entry((pt, e.x as i32, e.z as i32, goal as i32)).or_insert(0usize) += 1;
                    }
                    if they_ex.len() < 6 && k == 1 {
                        they_ex.push(format!("{:.0},{:.0}->{:.0},{:.0} pt={pt} goal={goal:.0} ours={o:.0} engine={ans}", a.x, a.z, e.x, e.z));
                    }
                }
            }
        }
        eprintln!("engine had no walk where ours had one: answered 0 (already there) {}, no way {}", they_kind[0], they_kind[1]);
        for x in &they_ex { eprintln!("  no way by the engine: {x}"); }
        let mut td: Vec<_> = they_dest.iter().collect();
        td.sort_by(|a, b| b.1.cmp(a.1));
        eprintln!("  ... at {} destinations; most: {:?}", td.len(), &td[..td.len().min(8)]);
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
