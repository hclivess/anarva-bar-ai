//! A real game's recorded orders played into the in-memory world, with no AI: the same orders in, so whatever is built at
//! another time or not at all is the world's own error. `tools/world_gate.py` writes the orders, runs this and compares.
//!
//!     world_check <tape_0.txt> <orders file> <out: truth file> <last frame> [out: every unit's place and health, every second]
//!
//! Orders file: `start <team> <commander def name> x z`, then `<frame> <team> <def> <nth> <what> ...` in frame order, a unit
//! named by its team, def and how many of them were begun before it (the two worlds number their units apart).
use std::collections::HashMap;
use SkirmishAI::play::{Facts, Order, Play};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Play::new(Facts::load(&a[0]).expect("tape"), 2, 1);
    let text = std::fs::read_to_string(&a[1]).expect("orders");
    let last: i32 = a[3].parse().expect("last frame");
    let mut coms = vec![0; 2];
    let mut orders: Vec<(i32, Vec<&str>)> = Vec::new();
    for l in text.lines() {
        let q: Vec<&str> = l.split_whitespace().collect();
        if q[0] == "start" {
            let t: usize = q[1].parse().expect("team");
            coms[t] = w.def_named(q[2]).expect("commander");
            w.start_at(t, [q[3].parse().expect("x"), 0.0, q[4].parse().expect("z")]);
        } else {
            orders.push((q[0].parse().expect("frame"), q[1..].to_vec()));
        }
    }
    w.spawn_commanders(&coms);
    // (team, def, nth) -> the world's unit, from its `born` lines
    let mut ids: HashMap<(String, String, usize), i32> = HashMap::new();
    let mut count: HashMap<(String, String), usize> = HashMap::new();
    let (mut read, mut i, mut lost) = (0, 0, 0);
    let mut stores = Vec::new();
    let mut tracks = String::new();
    let every: Vec<i32> = std::env::var("ANV_TRACK").unwrap_or_default().split(',').filter_map(|v| v.trim().parse().ok()).collect();
    for f in 0..=last {
        w.advance_to(f - 1);
        // once a second, as the deep capture samples them (`d_pos`, `d_res`): its widget's `GameFrame(f)` runs before the
        // engine moves its units in frame f (Recoil `CGame::SimFrame`: `eventHandler.GameFrame`, then `unitHandler.Update`),
        // so it holds what frame f - 1 left. Sampled after frame f, memory's commander read 1.4 elmos ahead of the real one
        // all along its first walk (v1a78 Cortex commander f=330-420: the real one unmoved at 330, memory moved once)
        if a.len() > 4 && f % 30 == 0 {
            for l in w.tracks() {
                tracks += &format!("{f} {l}\n");
            }
        }
        // `ANV_TRACK=id,id`: those units every frame on stderr, after frame f - 1 as above, beside `tools/trace_replay.py`'s
        // lines (which print what frame f left: memory's line f + 1 is the trace's f)
        if !every.is_empty() {
            for l in w.tracks() {
                if every.iter().any(|id| l.starts_with(&format!("{id} "))) {
                    eprintln!("[TRACK] {} {l}", f - 1);
                }
            }
        }
        if f % 30 == 0 {
            for t in 0..2 {
                let (c, fl) = (w.books(t), w.flows(t));
                stores.push(format!("res {f} {t} {:.1} {:.1} {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}", c[0], c[1], fl[0][0], fl[0][1],
                    fl[1][0], fl[1][1], fl[2][0], fl[2][1]));
            }
        }
        for l in &w.truth[read..] {
            let q: Vec<&str> = l.split_whitespace().collect();
            if q[0] == "born" {
                let k = (q[2].to_string(), q[4].to_string());
                let n = count.entry(k.clone()).or_insert(0);
                ids.insert((k.0, k.1, *n), q[3].parse().expect("id"));
                *n += 1;
            }
        }
        read = w.truth.len();
        while i < orders.len() && orders[i].0 <= f {
            let q = &orders[i].1;
            i += 1;
            let unit = |q: &[&str]| ids.get(&(q[0].to_string(), q[1].to_string(), q[2].parse().unwrap_or(0))).copied();
            let at = |q: &[&str]| [q[0].parse().unwrap_or(0.0f32), 0.0, q[1].parse().unwrap_or(0.0f32)];
            let Some(u) = unit(q) else {
                lost += 1;
                continue;
            };
            let mut opt: i16 = q[4].parse().unwrap_or(0);
            let mut r = &q[5..];
            // an order put into the queue at a place (`CMD_INSERT`): `insert <place> <what> ...`, as `examples/play.rs`
            let first = q[3] == "insert";
            let what = if first { r[0] } else { q[3] };
            let place: usize = if first { opt.max(0) as usize } else { 0 };
            if first {
                opt = 0;
                r = &r[1..];
            }
            let o = match what {
                "idlemode" => {
                    w.passes_on(u);
                    continue;
                }
                "repeat" => {
                    w.repeat_on(u, r.first() == Some(&"1"));
                    continue;
                }
                // a lab's order carries no place (`corcv  0 0`): the world builds it in the yard
                "build" => {
                    let pos = if r.len() >= 3 { at(&r[1..]) } else { [0.0; 3] };
                    let facing = r.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
                    w.def_named(r[0]).map(|d| Order::Build { def: d, pos, facing })
                }
                "move" => Some(Order::Move(at(r))),
                "fight" => Some(Order::Fight(at(r))),
                "patrol" => Some(Order::Patrol(at(r))),
                "wait" => Some(Order::Wait),
                "remove" => Some(Order::Remove(r.iter().filter_map(|v| v.parse().ok()).collect())),
                "guard" => unit(r).map(Order::Guard),
                "repair" => unit(r).map(Order::Repair),
                "attack" => unit(r).map(Order::Attack),
                "reclaim" => unit(r).map(Order::Reclaim),
                _ => None,
            };
            match o {
                Some(o) if first => w.insert_at(u, o, f, place),
                Some(o) => w.order_at(u, o, opt, f),
                None => lost += 1,
            }
        }
        w.advance_to(f);
        for e in w.events.iter_mut() {
            e.clear();
        }
    }
    let _ = std::fs::write(&a[2], w.truth.join("\n") + "\n" + &stores.join("\n") + "\n");
    if let Some(p) = a.get(4) {
        let _ = std::fs::write(p, tracks);
    }
    println!("{} orders, {lost} to or at a unit this world doesn't have", orders.len());
}
