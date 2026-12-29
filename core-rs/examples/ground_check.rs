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
        movers.entry(d.path_type).or_insert(Mover { slope_mod: 0.0, class: -1, depth_mod: Vec::new(), max_slope: d.max_slope, max_depth: d.max_depth, min_water: d.min_water, reach: Mover::reach_of(d.move_xsize) });
    }
    let t = std::time::Instant::now();
    // the heightmap's squares as the game's own ground reads them (`start::ground_of`), so water is water here too. Made
    // with none, every sea read as land: Shore to Shore's home side reached 56 of 60 spots by tank (v1a85, where 54
    // Decurions never left the shore)
    let (hw, hh) = (2 * b.slope_w, 2 * b.slope.len() / b.slope_w);
    let heights: Vec<f32> = (0..hw * hh).map(|i| g.elevation((i % hw) as f32 * 8.0 + 4.0, (i / hw) as f32 * 8.0 + 4.0)).collect();
    let ground = Ground::new(b.slope.clone(), b.slope_w, &heights, movers);
    eprintln!("ground {}x{} squares", ground.w, ground.h);
    // `--doors FILE`: plants (`def x z facing` a line), each with the slope its units have to climb at its door
    if let Some(file) = args.iter().position(|a| a == "--doors").and_then(|i| args.get(i + 1)) {
        for l in std::fs::read_to_string(file).unwrap().lines() {
            let v: Vec<&str> = l.split_whitespace().collect();
            let d = b.defs.all.iter().find(|d| d.name == v[0]).expect("def");
            let n = |i: usize| v[i].parse::<f32>().unwrap();
            println!("{l} {:.3}", g.door_slope(d.id, Vec3::new(n(1), 0.0, n(2)), n(3) as i32).unwrap_or(-1.0));
        }
        return;
    }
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
    // `--reach x,z [reach]`: for each move type, how many of the map's spots a unit starting at a point gets within `reach`
    // of (`Coarse::gets_at`, as `start::map_reach` counts them), bare of buildings: which kinds a start shuts in (v1a84's
    // plateau on AcidicQuarry, v1a85's shore)
    if let Some(i) = args.iter().position(|a| a == "--reach") {
        let v: Vec<f32> = args[i + 1].split(',').filter_map(|x| x.parse().ok()).collect();
        let at = Vec3::new(v[0], 0.0, v[1]);
        let near: f32 = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        let mut types: Vec<i32> = b.defs.all.iter().map(|d| d.path_type).filter(|&t| t >= 0).collect();
        types.sort_unstable();
        types.dedup();
        for pt in types {
            let Some(c) = ground.coarse(pt, 2 * SkirmishAI::brain::ground::BLOCK) else { continue };
            let n = b.spots.iter().filter(|s| c.gets_at(ground.w, ground.h, at, s.pos, near)).count();
            let who: Vec<&str> = b.defs.all.iter().filter(|d| d.path_type == pt).map(|d| d.name.as_str()).take(6).collect();
            println!("type {pt} spots {n}/{} {}", b.spots.len(), who.join(" "));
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
    // `--walls FILE`: a base's buildings laid one by one in the order they came (`def x z` a line), each asked of the
    // walled-in rule against those before it: which of them it would have refused. `--walkers a,b` the units that must get
    // out, `--more N` the squares of room asked beyond their own width
    if let Some(file) = args.iter().position(|a| a == "--walls").and_then(|i| args.get(i + 1)) {
        use SkirmishAI::brain::site::{block, walls_read, Block, Walker};
        let arg = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1));
        let more: i32 = arg("--more").map_or(0, |s| s.parse().unwrap());
        let def = |n: &str| b.defs.all.iter().find(|d| d.name == n);
        let walkers: Vec<Walker> = arg("--walkers")
            .expect("--walkers")
            .split(',')
            .filter_map(def)
            .map(|d| Walker { w: d.xsize.max(d.zsize).max(d.move_xsize) + more, pt: ground.canon(d.path_type) })
            .collect();
        let mut stood: Vec<Block> = Vec::new();
        let start = std::time::Instant::now();
        for (n, l) in std::fs::read_to_string(file).unwrap().lines().enumerate() {
            let p: Vec<&str> = l.split_whitespace().collect();
            let Some(d) = def(p[0]) else { continue };
            let new = block(&g, d, Vec3::new(p[1].parse().unwrap(), 0.0, p[2].parse().unwrap()), p.get(3).map_or(0, |f| f.parse().unwrap()));
            let (shut, read) = walls_read(&stood, new, &walkers, Some(&ground));
            if shut {
                println!("{n}: {l} shuts {} squares", read.map_or(0, |r| r.shut));
            }
            stood.push(new);
        }
        println!("{} buildings asked in {:.1} ms", stood.len(), start.elapsed().as_secs_f32() * 1000.0);
        return;
    }
    // `--pocket FILE`: the ground a unit walks to among the buildings that stood at one moment, flooded over the whole map
    // (no window): the first line `unit x z`, then a building a line, `def x z`. Told: how much it reaches and between
    // which bounds, and each building that taken away alone lets it reach at least twice as much (what shut it in)
    if let Some(file) = args.iter().position(|a| a == "--pocket").and_then(|i| args.get(i + 1)) {
        use SkirmishAI::brain::site::{block, Block};
        let text = std::fs::read_to_string(file).unwrap();
        let rows: Vec<Vec<&str>> = text.lines().map(|l| l.split_whitespace().collect()).collect();
        let at = |p: &[&str]| Vec3::new(p[1].parse().unwrap(), 0.0, p[2].parse().unwrap());
        let def = |n: &str| b.defs.all.iter().find(|d| d.name == n);
        let d = def(rows[0][0]).expect("the unit's kind");
        let from = at(&rows[0]);
        let all: Vec<(&str, Vec3, Block)> = rows[1..].iter().filter_map(|p| def(p[0]).map(|x| (p[0], at(p), block(&g, x, at(p), 0)))).collect();
        let (w, h) = (2 * ground.w as i32, 2 * ground.h as i32);
        println!("footprint {}x{}, its move type's {}", d.xsize, d.zsize, d.move_xsize);
        let size = args.iter().position(|a| a == "--wide").and_then(|i| args.get(i + 1)).map_or(d.xsize.max(d.zsize).max(d.move_xsize), |s| s.parse().unwrap());
        let stands = ground.stander(d.path_type).expect("its ground");
        let flood = |skip: usize| -> Vec<(i32, i32)> {
            let mut full = vec![false; (w * h) as usize];
            for (_, _, r) in all.iter().enumerate().filter(|(i, _)| *i != skip).map(|(_, r)| r) {
                let (x0, z0) = ((r.x0 / 8.0).round() as i32, (r.z0 / 8.0).round() as i32);
                for z in z0.max(0)..((r.z1 / 8.0).round() as i32).min(h) {
                    for x in x0.max(0)..((r.x1 / 8.0).round() as i32).min(w) {
                        full[(z * w + x) as usize] |= r.shape.blocks((x - x0) as usize, (z - z0) as usize);
                    }
                }
            }
            let fits = |x: i32, z: i32| {
                let (a, c) = (x - size / 2, z - size / 2);
                a >= 0 && c >= 0 && a + size <= w && c + size <= h && stands(x, z) && (c..c + size).all(|j| (a..a + size).all(|i| !full[(j * w + i) as usize]))
            };
            let (sx, sz) = ((from.x / 8.0) as i32, (from.z / 8.0) as i32);
            let Some(s) = (-12..=12).flat_map(|j| (-12..=12).map(move |i| (sx + i, sz + j))).filter(|&(x, z)| fits(x, z)).min_by_key(|&(x, z)| (x - sx).pow(2) + (z - sz).pow(2)) else { return vec![] };
            let mut met = vec![false; (w * h) as usize];
            let mut back = vec![0usize; (w * h) as usize];
            met[(s.1 * w + s.0) as usize] = true;
            let mut got = vec![s];
            let mut k = 0;
            while k < got.len() {
                let (x, z) = got[k];
                k += 1;
                for (u, v) in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                    if u >= 0 && v >= 0 && u < w && v < h && !met[(v * w + u) as usize] && fits(u, v) {
                        met[(v * w + u) as usize] = true;
                        back[(v * w + u) as usize] = k - 1;
                        got.push((u, v));
                    }
                }
            }
            // `--out x,z`: the way there, where a body one square wider would not fit
            if skip == usize::MAX {
                if let Some((ox, oz)) = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1)).and_then(|s| s.split_once(',')) {
                    let to = ((ox.parse::<f32>().unwrap() / 8.0) as i32, (oz.parse::<f32>().unwrap() / 8.0) as i32);
                    let mut i = got.iter().position(|&q| q == to).unwrap_or(0);
                    while i > 0 {
                        let (x, z) = got[i];
                        let (a, c) = (x - size / 2, z - size / 2);
                        let tight = |s: i32| (0..s).any(|j| (0..s).any(|i| full[((c - 1 + j).max(0) * w + (a - 1 + i).max(0)) as usize]));
                        if tight(size + 1) || tight(size + 2) {
                            print!("({},{}{}) ", x * 8 + 4, z * 8 + 4, if tight(size + 1) { "!" } else { "" });
                        }
                        i = back[(z * w + x) as usize];
                    }
                    println!();
                }
            }
            got
        };
        let got = flood(usize::MAX);
        let ends = |f: fn(&(i32, i32)) -> i32| (got.iter().map(f).min().unwrap_or(0) * 8, got.iter().map(f).max().unwrap_or(0) * 8);
        println!("{} ({size} wide) from ({:.0},{:.0}): {} squares, x {:?} z {:?}", d.name, from.x, from.z, got.len(), ends(|p| p.0), ends(|p| p.1));
        if got.len() < (w * h / 20) as usize {
            for (i, (n, p, _)) in all.iter().enumerate().filter(|(_, (_, p, _))| got.iter().any(|q| (q.0 as f32 * 8.0 - p.x).abs().max((q.1 as f32 * 8.0 - p.z).abs()) < 160.0)) {
                let m = flood(i).len();
                if m > 2 * got.len() {
                    println!("  let out by {n} at ({:.0},{:.0}): {m} squares", p.x, p.z);
                }
            }
        }
        return;
    }
    // `--walks FILE`: walks really made (kind, from x z, to x z, hull heading at the start), each with its length over the
    // pieces the Brain uses and over the fine field, printed for the tool that closes them (`tools/walk_close.py`)
    if let Some(file) = args.iter().position(|a| a == "--walks").and_then(|i| args.get(i + 1)) {
        let (w, h) = (ground.w, ground.h);
        let mut co: std::collections::BTreeMap<i32, Option<Coarse>> = Default::default();
        for (n, l) in std::fs::read_to_string(file).unwrap().lines().enumerate() {
            let p: Vec<&str> = l.split_whitespace().collect();
            let Some(d) = b.defs.all.iter().find(|d| d.name == p[0]) else { continue };
            let v = |i: usize| p[i].parse::<f32>().unwrap();
            let (from, to) = (Vec3::new(v(1), 0.0, v(2)), Vec3::new(v(3), 0.0, v(4)));
            let c = co.entry(d.path_type).or_insert_with(|| ground.coarse(d.path_type, 2 * SkirmishAI::brain::ground::BLOCK));
            let pieces = c.as_ref().and_then(|c| {
                // (as `start::walk_len_on` reads it: a site on a ledge walked to from beside it)
                let f = c.field(w, h, to)?;
                let Some(end) = c.foot(w, h, &f, from, to) else { return c.length(w, h, &f, from, to) };
                c.length(w, h, &c.field(w, h, end)?, from, end).map(|l| l + end.d2(&to))
            });
            let fine = ground.length(d.path_type, from, to, 0.0, n as i32);
            // (and whether it gets out of where it starts to within its reach, as a lab's site is judged: `leads_out`)
            let out = c.as_ref().map(|c| c.gets_at(w, h, from, to, d.range_ground));
            eprintln!("{} {} leads there={out:?} max_slope={:.3} path_type={}", n, d.name, d.max_slope, d.path_type);
            println!("{} {:.1} {:.1} {:.0} {:.1} {:.1}", n, pieces.unwrap_or(-1.0), fine.unwrap_or(-1.0), d.build_distance, d.speed, d.turn_rate);
        }
        return;
    }
    // `--near`: the walks a builder makes (up to 1500 elmos), over the pieces the Brain uses against the fine field on the
    // same ground, its reach of 145 taken off as `walk_secs` does. The engine's walks above are nearly all long ones, and
    // on the short ones its own answer is rough (181 for two points 11 apart, vfy279). The ends are a fixed lattice, each
    // to the same offsets
    if args.iter().any(|a| a == "--near") {
        let (w, h) = (ground.w, ground.h);
        let reach = 145.0f32;
        for d in b.defs.all.iter().filter(|d| ["armcom", "armck", "armcv"].contains(&d.name.as_str())) {
            let Some(c) = ground.coarse(d.path_type, 2 * SkirmishAI::brain::ground::BLOCK) else { continue };
            let len = |f: &(Vec<u32>, Vec<f32>), a: Vec3, b: Vec3| c.length(w, h, f, a, b);
            let (mut asked, mut spent) = (0u32, std::time::Duration::ZERO);
            let mut rows: Vec<(f32, f32, f32)> = vec![];
            let mut n = 0;
            for tz in (200..h * 16).step_by(610) {
                for tx in (200..w * 16).step_by(610) {
                    let to = Vec3::new(tx as f32, 0.0, tz as f32);
                    let Some(f) = c.field(w, h, to) else { continue };
                    n += 1;
                    for r in [160.0f32, 200.0, 260.0, 340.0, 440.0, 600.0, 800.0, 1100.0, 1500.0] {
                        for k in 0..8 {
                            let t = (k as f32 + 0.5) * std::f32::consts::FRAC_PI_4;
                            let from = Vec3::new(to.x + r * t.cos(), 0.0, to.z + r * t.sin());
                            if from.x < 0.0 || from.z < 0.0 || from.x >= (w * 16) as f32 || from.z >= (h * 16) as f32 { continue }
                            let t0 = std::time::Instant::now();
                            let o = len(&f, from, to);
                            spent += t0.elapsed();
                            asked += 1;
                            let (Some(o), Some(t)) = (o, ground.length(d.path_type, from, to, 0.0, n)) else { continue };
                            rows.push((r, o.max(r), t.max(r)));
                        }
                    }
                }
            }
            println!("{} move type {} speed {}: {} walks, {:.2} us a read", d.name, d.path_type, d.speed, rows.len(), spent.as_secs_f64() * 1e6 / asked.max(1) as f64);
            for r in [160.0f32, 200.0, 260.0, 340.0, 440.0, 600.0, 800.0, 1100.0, 1500.0] {
                let mut e: Vec<f32> = rows.iter().filter(|x| x.0 == r).map(|x| (x.1 - x.2) / d.speed).collect();
                let (so, st) = rows.iter().filter(|x| x.0 == r).fold((0.0, 0.0), |a, x| (a.0 + (x.1 - reach).max(0.0), a.1 + (x.2 - reach).max(0.0)));
                e.sort_by(|a, b| a.total_cmp(b));
                let q = |p: f64| e.get(((e.len().max(1) - 1) as f64 * p) as usize).copied().unwrap_or(0.0);
                println!("  {r:.0} apart: {} walks, pieces - fine in seconds p10 {:+.1} p50 {:+.1} p90 {:+.1}; walked after reach, pieces/fine {:.2}", e.len(), q(0.1), q(0.5), q(0.9), so / f32::max(st, 1.0));
            }
        }
        return;
    }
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
