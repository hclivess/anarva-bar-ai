//! A game's decisions, played again offline by the code the AI runs: the decision tape (src/tape.rs) gives the brain
//! every event and every engine answer it had live, so the brain decides again, and prints its log as it would have.
//! Unchanged code reproduces the game's log line for line (`--check`); changed code shows what it would have decided
//! in the same situation, in seconds, without playing a game (rs164-166: three games spent on one lab-site choice made
//! at 0:50).
//!
//!     cargo run --release --example decide -- ../runs/rs167/g00 [--team 0] [--to 3:00] [--grep ANV-ORDER,ANV-FAC] [--check] [--orders FILE] [--asked FRAME]
//!
//! `--shared "KEY=a,b;KEY@frame=a,b;..."` (or `--shared @file`) reads a shared fact (`tape::shared`) as given instead of
//! from the tape, from that frame on.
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
    // `--asked F`: every engine question the replay asks at frame F, with its part, key and charged time (`tape::trace_frame`)
    if let Some(f) = opt("--asked").and_then(|s| s.parse().ok()) {
        tape::trace_frame(f);
    }
    // `--orders FILE`: every order given, with its content, frame by frame (`tape::note_order`): the replay's decisions
    // as the engine got them, for `tools/same.py` (a change of structure leaves them as they were)
    let mut orders = opt("--orders").map(|p| std::io::BufWriter::new(std::fs::File::create(&p).unwrap_or_else(|e| panic!("{p}: {e}"))));
    let put_orders = |orders: &mut Option<std::io::BufWriter<std::fs::File>>| if let Some(w) = orders {
            use std::io::Write;
            for l in tape::take_orders() {
                let _ = writeln!(w, "{l}");
            }
        };
    let path = format!("{dir}/tape_{team}.txt");
    // the AI's time is its own thread's, not what the machine gave to everything else meanwhile (`clock`): replays run
    // while the owner plays. `--wall` keeps the wall clock
    if !args.iter().any(|a| a == "--wall") {
        match anarva_clock() {
            Some(r) => eprintln!("timed by the thread's own cycles, {:.3} GHz", r / 1e9),
            None => eprintln!("timed by the wall clock (no thread counter)"),
        }
    }
    let id = 0;
    let t0 = std::time::Instant::now();
    let (cb, blocks) = tape::open_replay(id, &path).unwrap_or_else(|e| panic!("{path}: {e}"));
    eprintln!(
        "tape {path}: {blocks} updates, read in {:.1} s",
        t0.elapsed().as_secs_f32()
    );
    if let Some((a, b, map, most)) = tape::site_fit_of(id) {
        eprintln!(
            "site search time: {:.0} us + {b:.3} ns per elmo^2 up to {:.0} elmo^2 measured (map {map:.0}); past it the update's live time",
            a / 1e3,
            most
        );
    }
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
    // - `KEY@frame=...` holds from that frame on, and `--shared @file` reads the lot from a file: what our other teams tell
    // changes all game, and v1a114's holder of the shared lab was replayed on its allies' wishes of older code (66 where
    // today's code wishes 6,181, T0 at 8:00)
    let given = opt("--shared").unwrap_or_default();
    let given = match given.strip_prefix('@') {
        Some(p) => std::fs::read_to_string(p).expect("the file --shared names"),
        None => given.to_string(),
    };
    for kv in given.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        if let Some((k, v)) = kv.split_once('=') {
            let v: Vec<f64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            let (k, from) = k.trim().rsplit_once('@').map_or((k.trim(), 0), |(k, f)| (k, f.parse().expect("a frame after @")));
            tape::give_shared(id, k, from, v);
        }
    }
    let (_, init_events) = tape::enter(id, 0);
    let (mut g, mut b) = engine::start(id, cb);
    for e in &init_events {
        engine::dispatch(&mut g, &mut b, e[0] as i32, &e[1..]);
    }
    emit(tape::take_log(), &mut out);
    put_orders(&mut orders);
    // `--def a,b`: the unit facts as the AI read them from this tape (the game's defs, not a table), and the converter
    // `--duel a,b,c [--metal 8800]`: each two kinds at equal metal by the labs' own sum (`dps_n` on that many, `in_reach`, health, the square
    // law), for `runs/kept/duel_forecast.py` to close against the same duels fought in the engine (tools/duel.py)
    if let Some(names) = opt("--duel") {
        let metal: f32 = opt("--metal").and_then(|m| m.parse().ok()).unwrap_or(8800.0);
        let ds: Vec<&SkirmishAI::defs::Def> = names.split(',').filter_map(|n| b.defs.all.iter().find(|d| d.name == n)).collect();
        for (i, x) in ds.iter().enumerate() {
            for y in &ds[i + 1..] {
                let (n, m) = ((metal / x.cost_m).round(), (metal / y.cost_m).round());
                let (fx, fy) = (b.defs.dps_n(x, y, m), b.defs.dps_n(y, x, n));
                let (rx, ry) = (b.in_reach(x, y), b.in_reach(y, x));
                let (px, py) = (n * n * fx * rx * x.health, m * m * fy * ry * y.health);
                let left = |own: f32, other: f32| if own > other { (1.0 - other / own).sqrt() } else { 0.0 };
                println!("[DUEL-TOLD] {} {n} v {} {m} left={:.2}/{:.2} dps={fx:.0}/{fy:.0} reach={rx:.2}/{ry:.2}", x.name, y.name, left(px, py), left(py, px));
            }
        }
    }
    // rate everything's metal-equivalent rests on
    if let Some(names) = opt("--def") {
        println!("e_per_m={:.2}", b.defs.e_per_m);
        for n in names.split(',') {
            // and each weapon: what it does to a target (paralyzer, manual, its damage to the default armour)
            if let Some(d) = b.defs.all.iter().find(|d| d.name == n) {
                for w in &d.weapons {
                    println!(
                        "  weapon {} range={} reload={} salvo={} dmg0={} paralyzer={} manual={} only_target={} bogus={}",
                        w.name, w.range, w.reload, w.salvo, w.damages.first().copied().unwrap_or(0.0), w.paralyzer, w.manual, w.only_target, w.bogus
                    );
                }
            }
            match b.defs.all.iter().find(|d| d.name == n) {
                Some(d) => println!(
                    "{} tier={} category={} flies={} m={} e={} value={:.0} bt={} bp={} extracts={} make_m={} make_e={} upkeep_e={} upkeep_m={} hp={} speed={} turn={:.0} options={}",
                    d.name, d.param("techlevel").unwrap_or("-"), d.category, d.flies, d.cost_m, d.cost_e, d.value(b.defs.e_per_m), d.build_time, d.build_speed, d.extracts,
                    d.make_m, d.make_e, d.upkeep_e, d.upkeep_m, d.health, d.speed, d.turn_rate,
                    d.options.iter().filter_map(|&o| b.defs.all.iter().find(|x| x.id == o)).map(|x| x.name.as_str()).collect::<Vec<_>>().join(",")
                ),
                None => println!("{n}: no such def"),
            }
        }
        // and each pair among them: the dps the AI weighs one against the other (its armour's damage, the share it
        // lands), so a pairing read wrong shows here before a game (sim gate 2026-12-11: Shadows killed 131 of ours)
        // `--n K`: against K of the target standing together, the blast's reach over the spacing (v1a52: Goliaths dealt
        // 627 a shooting second to massed Hammers against 257 to one)
        let k: f32 = opt("--n").and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let ds: Vec<&SkirmishAI::defs::Def> = names.split(',').filter_map(|n| b.defs.all.iter().find(|d| d.name == n)).collect();
        for a in &ds {
            let row: Vec<String> = ds.iter().map(|t| format!("{}={:.1}", t.name, b.defs.dps_n(a, t, k))).collect();
            println!("dps {} vs {}", a.name, row.join(" "));
        }
        // and the share of its life each fires on the other (`in_reach`)
        for a in &ds {
            let row: Vec<String> = ds.iter().map(|t| format!("{}={:.2}", t.name, b.in_reach(a, t))).collect();
            println!("reach {} vs {}", a.name, row.join(" "));
        }
        return;
    }
    // the units in use each game minute (ours and the enemy's we know), the mean over its updates: what the questions are
    // set against (`[ANV-ASK]` units=, the gate's questions per unit)
    let mut units: std::collections::BTreeMap<i32, (f64, f64)> = Default::default();
    // `--sites`: each answer the engine gave the recorded game about where a building can stand against our own working out
    // (`build.rs`) at the same update, the disagreements printed and counted
    let sites = args.iter().any(|a| a == "--sites").then(|| tape::site_questions(id));
    if sites.is_some() {
        // the engine's rule to the letter, not ours that keeps every plant's way out clear (`build::Sites::open`)
        g.sites_as_engine();
    }
    let mut site_n: std::collections::BTreeMap<&str, u32> = Default::default();
    for i in 1..blocks {
        let (f, events) = tape::enter(id, i);
        if f > to {
            break;
        }
        let u = units.entry(f / (30 * 60)).or_insert((0.0, 0.0));
        u.0 += (b.world.own.len() + b.world.enemies.len()) as f64;
        u.1 += 1.0;
        // our answer before this update's events too: a building that went up in the update is there after them and was not
        // when the engine was asked
        let asked = sites.iter().flat_map(|s| tape::site_answers(id, s)).collect::<Vec<_>>();
        let place = |q: &[f64]| (q[0] as i32, SkirmishAI::game::Vec3::new(q[1] as f32, q[2] as f32, q[3] as f32));
        let before: Vec<bool> = asked
            .iter()
            .map(|(q, a)| {
                let (d, at) = place(q);
                if a.len() == 1 {
                    g.can_build_at(d, at, q[4] as i32) == (a[0] != 0.0)
                } else {
                    let o = g.find_build_site(d, at, q[4] as f32, q[5] as i32, q[6] as i32);
                    o.map_or(a[0] < 0.0, |p| (p.x as f64, p.z as f64) == (a[0], a[2]))
                }
            })
            .collect();
        for e in &events {
            engine::dispatch(&mut g, &mut b, e[0] as i32, &e[1..]);
        }
        for ((q, a), before) in asked.into_iter().zip(before) {
            let at = SkirmishAI::game::Vec3::new(q[1] as f32, q[2] as f32, q[3] as f32);
            if before {
                *site_n.entry("the same, as the update began").or_insert(0) += 1;
                continue;
            }
            let name = b.def(q[0] as i32).map_or("?", |d| d.name.as_str());
            let (what, line) = if a.len() == 1 {
                let ours = g.can_build_at(q[0] as i32, at, q[4] as i32);
                match (a[0] != 0.0, ours) {
                    (true, true) => ("test: both yes", None),
                    (false, false) => ("test: both no", None),
                    (true, false) => ("test: engine yes, ours no", Some(String::new())),
                    (false, true) => ("test: engine no, ours yes", Some(String::new())),
                }
            } else {
                let ours = g.find_build_site(q[0] as i32, at, q[4] as f32, q[5] as i32, q[6] as i32);
                match (a[0] >= 0.0, ours) {
                    (false, None) => ("search: both none", None),
                    (true, Some(p)) if (p.x as f64, p.z as f64) == (a[0], a[2]) => ("search: the same site", None),
                    (true, Some(p)) => {
                        let (de, dp) = ((a[0] - q[1]).hypot(a[2] - q[3]), p.d2(&at));
                        let s = if (de - dp as f64).abs() < 1.0 { "search: another site as near" } else if (dp as f64) < de { "search: ours nearer" } else { "search: ours farther" };
                        (s, Some(format!(" engine=({},{}) d={de:.0} ours=({},{}) d={dp:.0}", a[0], a[2], p.x, p.z)))
                    }
                    (true, None) => ("search: engine's only", Some(format!(" engine=({},{})", a[0], a[2]))),
                    (false, Some(p)) => ("search: ours only", Some(format!(" ours=({},{})", p.x, p.z))),
                }
            };
            *site_n.entry(what).or_insert(0) += 1;
            if let Some(mut l) = line {
                // what we hold as standing: at the place the engine gave, and at ours
                let gap = if a.len() == 1 { 0 } else { q[5] as i32 };
                let there = if a.len() == 3 && a[0] >= 0.0 { SkirmishAI::game::Vec3::new(a[0] as f32, 0.0, a[2] as f32) } else { at };
                for (id, d, x, z) in g.stands_on(q[0] as i32, there, *q.last().unwrap_or(&0.0) as i32, gap) {
                    let whose = if b.world.own.contains_key(&id) { "ours" } else if b.world.enemies.contains_key(&id) { "theirs" } else { "unheld" };
                    l += &format!(" on:{}#{id}({x},{z}){whose}", b.def(d).map_or("?", |d| d.name.as_str()));
                }
                println!("[SITES] f={f} {what}: {name} at ({},{}) q={:?}{l}", at.x, at.z, &q[4..]);
            }
        }
        emit(tape::take_log(), &mut out);
        put_orders(&mut orders);
    }
    for (k, n) in &site_n {
        println!("[SITES] {k}: {n}");
    }
    drop(orders);
    eprintln!("replayed in {:.1} s", t0.elapsed().as_secs_f32());
    // `--labs a,b --to F --metal M`: what the lab valuation sees at frame F: each lab's fighters, how many M metal makes,
    // their dps against the enemy mix it weighs, and `force_value` (the lab's `made` is the best fighter's, before its
    // constructors and the store). Answers "why this lab" from the tape, without a game
    if let Some(names) = opt("--labs") {
        let metal: f32 = opt("--metal").and_then(|s| s.parse().ok()).unwrap_or(1000.0);
        let secs: f32 = opt("--secs").and_then(|s| s.parse().ok()).unwrap_or(600.0);
        let ev = b.defs.e_per_m;
        let c = b.force_ctx();
        let name = |i: i32| b.defs.all.iter().find(|x| x.id == i).map_or("?".to_string(), |x| x.name.clone());
        println!("f={to} e_per_m={ev:.2} metal={metal} them=[{}]", c.them().iter().map(|&(i, w)| format!("{}x{w:.1}", name(i))).collect::<Vec<_>>().join(" "));
        for n in names.split(',') {
            let Some(lab) = b.defs.all.iter().find(|d| d.name == n) else {
                println!("{n}: no such def");
                continue;
            };
            // and the lab's worth as the plan and the lab job read it (`lab_output_value`, `--secs` of work on `--metal`),
            // with what each fighter's count rests on: how many the metal pays for and how many the lab builds in the time
            // (per minute), its turn to face a fight, its walk between fights and the share of spots it reaches
            let eco = b.eco(&g);
            let (dm, de) = b.lab_draw(lab);
            println!(
                "{} m={} e={} bt={} bp={} draw={dm:.1}m/s worth={:.0} ({:.2}/metal over {secs} s)",
                lab.name, lab.cost_m, lab.cost_e, lab.build_time, lab.build_speed,
                b.lab_output_value(&g, &eco, lab, b.home, metal, de / dm.max(f32::EPSILON) * metal, 0.0, secs),
                b.lab_output_value(&g, &eco, lab, b.home, metal, de / dm.max(f32::EPSILON) * metal, 0.0, secs) / metal.max(f32::EPSILON)
            );
            for d in lab.options.iter().filter_map(|&o| b.defs.all.iter().find(|x| x.id == o)).filter(|d| d.mobile && b.is_fighter(d)) {
                let k = metal / d.cost_m.max(f32::EPSILON);
                // and against each kind of theirs: its dps on one, theirs on one and on the group, the share it fires (`in_reach`)
                if opt("--each").is_some() {
                    let nn = k.min(secs * 60.0 * lab.build_speed / d.build_time.max(f32::EPSILON) / 60.0);
                    for &(t, w) in c.them().iter() {
                        if let Some(td) = b.def(t) {
                            println!("    {} vs {}x{w:.1}: dps1={:.1} them_on_one={:.1} them_on_k={:.1} in_reach={:.2}",
                                d.name, td.name, b.dps_vs(d, &[(t, w)]),
                                b.defs.dps(td, d), b.defs.dps_n(td, d, nn), b.in_reach(d, td));
                        }
                    }
                }
                let per_min = 60.0 * lab.build_speed / d.build_time.max(f32::EPSILON);
                let n = k.min(secs * per_min / 60.0);
                let (walk, reached) = SkirmishAI::brain::start::map_reach(&b, &g, d, false);
                let (force, lasts) = b.force_value_t(d, n, n * d.value(ev));
                let turn = if d.turn_rate > 0.0 { 90.0 / d.turn_rate } else { 0.0 };
                let stand = ((secs - walk - turn) / secs.max(f32::EPSILON)).max(0.0);
                let present = reached * stand * stand;
                println!(
                    "  {:<10} m={:<5} e={:<6} hp={:<6} speed={:<5.0} turn={:<4.0} per_min={per_min:<5.1} n_metal={k:<6.1} n={n:<6.1} walk={walk:<5.0} reached={reached:.2} lasts={lasts:<5.1} present={present:.3} dps_vs={:<7.2} force={force:.0} raid={:.0} worth={:.0}",
                    d.name, d.cost_m, d.cost_e, d.health, d.speed, d.turn_rate, b.dps_vs(d, c.them()), b.raid_value(d, n), force * present
                );
            }
        }
    }
    let (eng, has) = tape::engine_ms(id);
    if has {
        eprintln!("engine time charged as the game measured it: {eng:.0} ms");
    } else {
        eprintln!("ENGINE TIME NOT ON TAPE: answers were free, every frame reads without the engine's part");
    }
    // the engine questions each game minute, and how many were asked again for the answer they already had (waste)
    let units: std::collections::BTreeMap<i32, (f64, f64)> = units;
    for l in tape::ask_lines(id, &units) {
        eprintln!("{l}");
    }
    let modelled = tape::modelled(id);
    if !modelled.is_empty() {
        eprintln!("questions the game never asked, answered by a model of the engine from those it did: {modelled:?}");
    }
    let (miss, first) = tape::misses(id);
    // calls of each part by the part it was entered from and the ms it took itself, the parts inside it left out, the whole
    // replay (`ANV_PARENTS` set): `parent>part calls ms`
    if std::env::var_os("ANV_PARENTS").is_some() {
        for ((p, k), (n, ms)) in SkirmishAI::brain::econ::take_parents() {
            eprintln!("[PARENT] {p}>{k} {n} {ms:.0}");
        }
    }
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
        // read leniently: BAR colours its own warnings with raw bytes (rs278: "\255\255\170..." from its memory guard)
        let log = String::from_utf8_lossy(&std::fs::read(format!("{dir}/infolog.txt")).expect("infolog")).into_owned();
        let msg = |l: &str| -> Option<String> {
            let m = l.split_once("Skirmish AI <")?.1.split_once(">: ")?.1;
            Some(m.to_string())
        };
        // the lines that hold wall time (`[ANV-START] ms ...` too): they differ by the machine's speed, not the decision
        let skip = |m: &str| {
            // (the start searches' wall times, ours and theirs: `[ANV-THEIRSTART] ms: theirs=584 ...` parted e2e_4a6fdcd; and
            // a slow frame's line, the clock's and not a decision: the frame gate is perf_check's, e2e_4a6fdcd parted on
            // the replay's f=0 at 38 ms)
            // (`[ANV-SEAT]` is the engine's thread telling what it waited: a replay has none)
            m.contains("[ANV-TIME]")
                || m.contains("[ANV-SEAT]")
                || m.contains("[ANV-PANIC]")
                || m.contains("[ANV-SLOW]")
                || m.contains("[ANV-START] ms ")
                || m.contains("[ANV-THEIRSTART] ms:")
        };
        // a wall time inside a decision line ("ground pieces for 26 move types in 547 ms", e2e001) is masked, not the
        // line: "<number> ms" reads as "# ms" on both sides; and a number joined to its "ms" inside a word, as `[ANV-RATE]`'s
        // `by=update:1800/329ms/97ms` (e2e_4a6fdcd f=1800 parted on it) reads as "#ms": the counts beside it still compared
        let joined = |s: &str| -> String {
            let c: Vec<char> = s.chars().collect();
            let mut out = String::with_capacity(s.len());
            let mut i = 0;
            while i < c.len() {
                if c[i].is_ascii_digit() {
                    let mut k = i;
                    while k < c.len() && (c[k].is_ascii_digit() || c[k] == '.') {
                        k += 1;
                    }
                    let ms = c.get(k) == Some(&'m') && c.get(k + 1) == Some(&'s') && !c.get(k + 2).is_some_and(|x| x.is_alphanumeric());
                    if ms {
                        out.push('#');
                    } else {
                        out.extend(&c[i..k]);
                    }
                    i = k;
                } else {
                    out.push(c[i]);
                    i += 1;
                }
            }
            out
        };
        let mask = |m: String| -> String {
            let w: Vec<&str> = m.split(' ').collect();
            let mut out: Vec<String> = Vec::with_capacity(w.len());
            for (i, s) in w.iter().enumerate() {
                let timed = w.get(i + 1) == Some(&"ms") && !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.');
                out.push(if timed { "#".to_string() } else { joined(s) });
            }
            out.join(" ")
        };
        // the engine cuts an infolog line at its buffer: a line as long as the log's longest was cut, and matches a
        // replay line it begins (vfy276 f=72 `[ANV-ORDER] ... sim`: 32798 chars in the log, 42375 replayed)
        let cap = log.lines().map(str::len).max().unwrap_or(0);
        let frame = |l: &str| -> i32 { l.split_once("[f=").and_then(|x| x.1.split_once(']')).and_then(|x| x.0.parse().ok()).unwrap_or(i32::MIN) };
        let live: Vec<(String, bool, i32)> = log
            .lines()
            .filter(|l| l.contains("[ANV"))
            .filter_map(|l| msg(l).map(|m| (mask(m), l.len() == cap, frame(l))))
            .filter(|(m, _, _)| !skip(m))
            .filter(|(m, _, _)| grep.is_empty() || grep.iter().any(|t| m.contains(t.as_str())))
            .collect();
        let ours: Vec<(String, i32)> = out
            .iter()
            .filter_map(|l| l.split_once("] ").map(|x| (mask(x.1.to_string()), frame(l))))
            .filter(|(m, _)| !skip(m))
            .collect();
        // every Anarva of a game writes to the one infolog under the same name, with no team on the line (rs278: 16, their
        // lines mixed frame by frame). There ours are found in order among each frame's lines (the engine runs the AIs one
        // after another, so ours keep their order); alone, the log is ours line for line
        let anarvas = std::fs::read_to_string(format!("{dir}/script.txt"))
            .map_or(1, |s| s.matches("shortname=Anarva").count().max(1));
        if anarvas > 1 {
            let (mut j, mut found) = (0usize, 0usize);
            let mut parted = None;
            for (i, (m, f)) in ours.iter().enumerate() {
                while j < live.len() && live[j].2 < *f {
                    j += 1;
                }
                let k = (j..live.len())
                    .take_while(|&k| live[k].2 == *f)
                    .find(|&k| live[k].0 == *m || (live[k].1 && m.starts_with(live[k].0.as_str())));
                match k {
                    Some(k) => {
                        j = k + 1;
                        found += 1;
                    }
                    None if j >= live.len() => break,
                    None => {
                        parted = Some(i);
                        break;
                    }
                }
            }
            match parted {
                None => eprintln!(
                    "check: the replay matches the game, {found} lines found in order among the {anarvas} Anarvas' (game {}, replay {})",
                    live.len(),
                    ours.len()
                ),
                Some(i) => {
                    eprintln!("check: parted at replay line {i} of {} (f={}), not among the game's lines of its frame", ours.len(), ours[i].1);
                    eprintln!("  replay: {}", ours[i].0);
                }
            }
            return;
        }
        let ours: Vec<String> = ours.into_iter().map(|x| x.0).collect();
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

fn anarva_clock() -> Option<f64> {
    SkirmishAI::clock::thread_cpu()
}
