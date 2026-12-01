//! Where to start, chosen as a player chooses it in the lobby's box: the spot of the box from which the commander
//! reaches the most metal soonest, counting only the spots we reach before the enemy's commander can.
use super::Brain;
use crate::defs::Def;
use crate::game::{Game, Vec3};
use crate::setup::Rect;

impl Brain {
    pub fn choose_start(&self, g: &Game) -> Vec3 {
        let fallback = g.start_pos();
        // 2: chosen in game; any other start type is the engine's (fixed or random) and ours is already set
        if self.setup.start_type != 2 {
            return fallback;
        }
        let Some(rect) = self.setup.boxes.get(&g.ally).copied() else {
            return fallback;
        };
        let Some(com) = self.def(self.our_com) else {
            return fallback;
        };
        let their = self.def(self.their_com).unwrap_or(com);
        let enemy_rect = self
            .setup
            .boxes
            .iter()
            .find(|(&a, _)| a != g.ally)
            .map(|(_, r)| *r);
        // their side from where it was reasoned to start (Brain::new: its best reply to ours), not from every point of
        // their box at once: one commander can't stand at every start (rs131: the fastest box point per spot had them
        // on our back corner spot at 1:21)
        let from = enemy_rect
            .filter(|r| r.contains(&self.enemy_home))
            .map(|_| self.enemy_home);
        let (best, n, h) = self.best_start(g, rect, (enemy_rect, from), com, their, &[]);
        let v_fallback = best_value(self, g, (enemy_rect, from), com, their, h, &fallback);
        let best = (best.0, best.1, v_fallback);
        let cands = n;
        let p = Vec3::new(best.1.x, g.elevation(best.1.x, best.1.z), best.1.z);
        g.log(&format!(
            "[ANV-START] box=({:.0},{:.0})-({:.0},{:.0}) cands={} H={:.0} best=({:.0},{:.0}) v={:.0} default=({:.0},{:.0}) v={:.0}",
            rect.x0, rect.z0, rect.x1, rect.z1, cands, h, p.x, p.z, best.0, fallback.x, fallback.z, best.2
        ));
        // the path lengths the values rest on, against the straight line: a `-` is a query the engine did not answer
        let paths: Vec<String> = self
            .spots
            .iter()
            .map(|s| {
                let l = if com.path_type < 0 {
                    None
                } else {
                    self.path_len(g, com.path_type, p, s.pos, com.build_distance)
                };
                format!(
                    "({:.0},{:.0})={}/{:.0}",
                    s.pos.x,
                    s.pos.z,
                    l.map_or("-".to_string(), |l| format!("{l:.0}")),
                    s.pos.d2(&p)
                )
            })
            .collect();
        for (v, c) in self
            .start_values(g, rect, (enemy_rect, from), com, their)
            .iter()
        {
            g.log(&format!(
                "[ANV-START] cand ({:.0},{:.0}) v={v:.0} {}",
                c.x,
                c.z,
                value_why(self, g, (enemy_rect, from), com, their, h, c).1
            ));
        }
        g.log(&format!(
            "[ANV-START] path/straight from best: {} pathType={}",
            paths.join(" "),
            com.path_type
        ));
        p
    }

    /// The spot of `rect` from which a commander `com` reaches the most metal soonest, counting only the spots it
    /// reaches before the other box's commander `their` can: (value, spot), the candidates weighed and the horizon.
    /// Run on their box with the boxes swapped, it is where a player assumes they stand before anything is seen.
    pub fn best_start(
        &self,
        g: &Game,
        rect: Rect,
        them: Them,
        com: &Def,
        their: &Def,
        extra: &[Vec3],
    ) -> ((f32, Vec3), usize, f32) {
        // the horizon before the game: the commander is all we own, earning its own make
        let h = com.value(self.defs.e_per_m) / com.make_m.max(f32::EPSILON)
            + self.map.0.hypot(self.map.1) / their.speed.max(f32::EPSILON);
        // candidates: the box on a grid of the commander's build reach (a start within reach of a point builds what
        // that point would) and every spot inside the box
        let step = com.build_distance.max(f32::EPSILON);
        let mut cands: Vec<Vec3> = extra.to_vec();
        let mut x = rect.x0 + step / 2.0;
        while x < rect.x1 {
            let mut z = rect.z0 + step / 2.0;
            while z < rect.z1 {
                cands.push(Vec3::new(x, 0.0, z));
                z += step;
            }
            x += step;
        }
        cands.extend(
            self.spots
                .iter()
                .filter(|s| rect.contains(&s.pos))
                .map(|s| s.pos),
        );
        let mut best = (f32::MIN, rect.center());
        for c in &cands {
            let v = best_value(self, g, them, com, their, h, c);
            if v > best.0 {
                best = (v, *c);
            }
        }
        (best, cands.len(), h)
    }

    /// Every candidate start in `rect` with its value, best first (as `best_start` weighs them).
    pub fn start_values(
        &self,
        g: &Game,
        rect: Rect,
        them: Them,
        com: &Def,
        their: &Def,
    ) -> Vec<(f32, Vec3)> {
        let (_, _, h) = self.best_start(g, rect, them, com, their, &[]);
        let step = com.build_distance.max(f32::EPSILON);
        let mut cands: Vec<Vec3> = Vec::new();
        let mut x = rect.x0 + step / 2.0;
        while x < rect.x1 {
            let mut z = rect.z0 + step / 2.0;
            while z < rect.z1 {
                cands.push(Vec3::new(x, 0.0, z));
                z += step;
            }
            x += step;
        }
        cands.extend(
            self.spots
                .iter()
                .filter(|s| rect.contains(&s.pos))
                .map(|s| s.pos),
        );
        let mut v: Vec<(f32, Vec3)> = cands
            .into_iter()
            .map(|c| (best_value(self, g, them, com, their, h, &c), c))
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v
    }
}

/// The other side: its box, and its start once reasoned (None: anywhere in the box)
pub type Them = (Option<Rect>, Option<Vec3>);

/// The metal a commander starting at `c` and the constructors after it hold before the other side, less what the other
/// side holds, over the horizon `h`.
fn best_value(b: &Brain, g: &Game, them: Them, com: &Def, their: &Def, h: f32, c: &Vec3) -> f32 {
    value_why(b, g, them, com, their, h, c).0
}

/// `best_value` with its steps: each spot, who holds it and from when, and the growth rate
fn value_why(
    b: &Brain,
    g: &Game,
    them: Them,
    com: &Def,
    their: &Def,
    h: f32,
    c: &Vec3,
) -> (f32, String) {
    let (other, from) = them;
    let mex = com
        .options
        .iter()
        .filter_map(|&o| b.def(o))
        .find(|d| d.is_mex());
    let extract = mex.map(|d| d.extracts).unwrap_or(0.0);
    // (walk_s: along the engine's path)
    let walk = |u: &Def, from: &Vec3, to: &Vec3| walk_s(b, g, u, from, to);
    // their side holds a spot when their commander has walked there and built it, from wherever in their box it
    // starts: the box point nearest in a straight line can be behind a cliff (Hooked: for (1096,1272) it put them at
    // (614,1272), and the spot looked ours until 1:33 from our corner, while from their pocket's mouth they stand on it
    // by 0:30 - rs130 `[ANV-START] cand (2965,72) ... com(1096,1272)@93`); the fastest start of the box for each spot
    // what a commander builds on the way: the extractor spots, and the water a tidal generator stands in - each stand
    // one generator earning its energy as the converters' metal. The start weighed spots alone, the pond only as the
    // discount rate, so nothing drew the start to the middle: rs219/rs220 started at (2530,1378), 1000 from the pond, and
    // put one Tidal up at 1:53, while the winners who start on this side stand at the pocket's mouth and walk to the pond
    // (f2b2c4.. thompha (2458,1473): Tidal at (1560,1032) 0:27, lab beside it 0:38; 1415ee.. TM_SlickLikeVik
    // (2461,1357): Tidal 0:46, 1:12). (position, metal-equivalent per second, build time, value)
    let (items, rate) = places(b, com, mex, extract);
    let worth = |t: f32| -> f32 {
        if rate > 0.0 {
            ((-rate * t).exp() - (-rate * h).exp()) / rate
        } else {
            (h - t).max(0.0)
        }
    };
    // the commander is one unit: it walks from spot to spot, and every walk delays each build after it (owner, 2026-11-30:
    // "walking ... doesnt really produce anything"). Its route takes next the spot that earns the most per second of
    // walk and build, among those it reaches before their commander; the Comet Catcher 1v1 winners start beside two
    // spots, both built by 0:16 (runs/replays.db 57d1df6a, ea25036b)
    let c = &Vec3::new(c.x, g.elevation(c.x, c.z), c.z);
    // an item built at t: its yield from then to the horizon, less its cost paid then
    let net = |i: usize, t: f32| items[i].1 * worth(t) - items[i].3 * (-rate * t).exp();
    // their side holds a place when their commander's route reaches it, or their first constructor does: one commander
    // walks one route. Timed from their start straight to each place on its own, their commander stood at every place
    // at once (rs222: from (218,1088) `them(32,1952)@26 them(1096,632)@29 them(1096,1272)@26 them(1976,1272)@49
    // them(1544,1064)@39`), so every contested place read as theirs and our corner start won. Their route takes next the
    // place that earns the most per second of walk and build (how we read a player who has not yet shown their plan)
    let their_t: Vec<f32> = match (from, other) {
        (Some(q), _) => {
            let mut t = vec![f32::INFINITY; items.len()];
            for (i, ti) in com_route(b, g, &items, &net, their, q, h) {
                t[i] = ti;
            }
            if let Some((ct, u)) = first_con_of(b, their) {
                for (i, ti) in t.iter_mut().enumerate() {
                    *ti = ti.min(
                        ct + walk(u, &q, &items[i].0)
                            + items[i].2 / u.build_speed.max(f32::EPSILON),
                    );
                }
            }
            t
        }
        // their start not yet reasoned (reasoning it, from their box): the fastest box point for each place
        (None, Some(r)) => items
            .iter()
            .map(|it| {
                grid(r, their.build_distance)
                    .iter()
                    .map(|q| walk(their, &Vec3::new(q.x, g.elevation(q.x, q.z), q.z), &it.0))
                    .fold(f32::INFINITY, f32::min)
                    + it.2 / their.build_speed.max(f32::EPSILON)
            })
            .collect(),
        (None, None) => vec![f32::INFINITY; items.len()],
    };
    // the spots the commander leaves are not lost: the lab's first constructor takes those it reaches before their side
    // does (the Hooked winners' commanders took the middle and the lake, a Constructor Bot the corner spot behind them at
    // 2:31: 1415ee6a TM_SlickLikeVik, armck at (2992,112)); the first constructor stands when the commander has built
    // the lab and the lab the constructor, the fastest pair among its options
    let first_con = first_con_of(b, com);
    // and in a game of two, what they hold counts against us as much as what we hold counts for us: a place the
    // commander leaves is the first constructor's if it is there first, else their income from when they stand on it
    // (the winners took the contested middle first and the safe corner last)
    let n = items.len();
    let left_to: Vec<(f32, String)> = (0..n)
        .map(|i| {
            let theirs = their_t[i];
            let ours = first_con.map_or(f32::INFINITY, |(t, u)| {
                t + walk(u, c, &items[i].0) + items[i].2 / u.build_speed.max(f32::EPSILON)
            });
            let (x, z) = (items[i].0.x, items[i].0.z);
            if ours < theirs && ours < h && net(i, ours) > 0.0 {
                (net(i, ours), format!("con({x:.0},{z:.0})@{ours:.0}"))
            } else if theirs < h && net(i, theirs) > 0.0 {
                (-net(i, theirs), format!("them({x:.0},{z:.0})@{theirs:.0}"))
            } else {
                (0.0, String::new())
            }
        })
        .collect();
    // the commander's route, planned whole as a player plans the first minute, not one greedy step at a time: taken one
    // step at a time, the richest step from the pocket's mouth was the corner (rs221 `cand (2530,1378) ... com(2976,32)@45
    // ... them(1528,984)@74`), after which the pond and the middle were theirs, and the corner start won. Every order of
    // the places it reaches before their side can is weighed (each step is a walk and a build, so few fit before them)
    let step_t: Vec<Vec<f32>> = (0..=n)
        .map(|a| {
            let from = if a == n { *c } else { items[a].0 };
            (0..n)
                .map(|i| {
                    items[i].2 / com.build_speed.max(f32::EPSILON) + walk(com, &from, &items[i].0)
                })
                .collect()
        })
        .collect();
    struct Plan<'a> {
        step_t: &'a [Vec<f32>],
        lim: &'a [f32],
        gain: &'a dyn Fn(usize, f32) -> f32,
    }
    impl Plan<'_> {
        fn search(
            &self,
            at: usize,
            clock: f32,
            route: &mut Vec<(usize, f32)>,
            sum: f32,
            best: &mut (f32, Vec<(usize, f32)>),
        ) {
            if sum > best.0 {
                *best = (sum, route.clone());
            }
            for i in 0..self.lim.len() {
                if route.iter().any(|r| r.0 == i) {
                    continue;
                }
                let done = clock + self.step_t[at][i];
                if done >= self.lim[i] {
                    continue;
                }
                let g = (self.gain)(i, done);
                if g <= 0.0 {
                    continue;
                }
                route.push((i, done));
                self.search(i, done, route, sum + g, best);
                route.pop();
            }
        }
    }
    let lim: Vec<f32> = (0..n).map(|i| their_t[i].min(h)).collect();
    // what taking a place adds over leaving it (to the constructor or to them)
    let gain = |i: usize, t: f32| net(i, t) - left_to[i].0;
    let mut best = (0.0f32, Vec::new());
    Plan {
        step_t: &step_t,
        lim: &lim,
        gain: &gain,
    }
    .search(n, 0.0, &mut Vec::new(), 0.0, &mut best);
    let total = left_to.iter().map(|l| l.0).sum::<f32>() + best.0;
    let mut why: Vec<String> = best
        .1
        .iter()
        .map(|&(i, t)| format!("com({:.0},{:.0})@{t:.0}", items[i].0.x, items[i].0.z))
        .collect();
    why.extend(
        (0..n)
            .filter(|i| !best.1.iter().any(|r| r.0 == *i) && !left_to[*i].1.is_empty())
            .map(|i| left_to[i].1.clone()),
    );
    (
        total,
        format!(
            "rate={rate:.4} con={:.0} {}",
            first_con.map_or(f32::INFINITY, |x| x.0),
            why.join(" ")
        ),
    )
}

/// A place a commander builds at: (position, metal-equivalent per second, build time, value)
type Item = (Vec3, f32, f32, f32);

/// The seconds a commander walks to stand in build reach: along the engine's path, not the straight line. Hooked's
/// corner pocket is walled off by a cliff from the top edge down to z~1300 (x~2650-2800, the terrain in
/// runs/replays_deep.db f644ae6a): from the corner, where rs127 started, the middle spot (1976,1272) is 59 s away
/// (`[ANV-PICK] f=405 mex:armmex@1976,1272 t=59`) against 27 s in a straight line, and the winners who start at the
/// pocket's mouth walk straight to the middle in 25 s (f2b2c46a thompha (2458,1473) to (1628,1183) by 0:30)
fn walk_s(b: &Brain, g: &Game, u: &Def, from: &Vec3, to: &Vec3) -> f32 {
    let l = if u.path_type < 0 {
        from.d2(to)
    } else {
        b.path_len(g, u.path_type, *from, *to, u.build_distance)
            .unwrap_or(from.d2(to))
    };
    (l - u.build_distance).max(0.0) / u.speed.max(f32::EPSILON)
}

/// What a commander `com` builds on the way, and the rate metal grows at (the discount)
fn places(b: &Brain, com: &Def, mex: Option<&Def>, extract: f32) -> (Vec<Item>, f32) {
    let ev0 = b.defs.e_per_m.max(f32::EPSILON);
    let mut items: Vec<Item> = b
        .spots
        .iter()
        .map(|s| {
            (
                s.pos,
                s.metal * extract,
                mex.map_or(0.0, |d| d.build_time),
                mex.map_or(0.0, |d| d.value(ev0)),
            )
        })
        .collect();
    for (id, pts) in &b.tide_sites {
        let (Some(d), Some(&e)) = (b.def(*id), b.e_rates.get(id)) else {
            continue;
        };
        items.extend(
            pts.iter()
                .map(|p| (*p, e / ev0, d.build_time, d.value(ev0))),
        );
    }
    // metal early is worth more than metal late: it is put into what earns more, so the economy grows at the rate its
    // best investment pays itself back, and income from t to h is worth its discounted sum (e^-rt - e^-rh)/r. That
    // investment is one we can repeat: an extractor pays back fastest, but the spots run out (Hooked has six, three a
    // side), and at the extractor's rate (0.046/s, metal at 77 s worth 3% of metal now) every start but the corner, beside
    // its one spot, was worth nothing. What the commander can build again and again is energy, worth the metal the
    // converters make of it (`e_per_m`) - built on land, where the commander can put one anywhere: a Tidal Generator
    // stands only in the water there is, a place like a spot. Discounted at its own payback (Hooked 0.0148/s), a Tidal
    // was worth exactly nothing, so no start counted the pond (rs223: no Tidal stand in any candidate's route).
    // Undiscounted, a spot reached 30 s later lost 30/h of its value and the best start was the middle of all spots
    // (rs102: (1522,3118), 409-500 elmos from its first three extractors)
    let ev = b.defs.e_per_m.max(f32::EPSILON);
    let mean = b.spots.iter().map(|s| s.metal).sum::<f32>() / (b.spots.len() as f32).max(1.0);
    let rate = com
        .options
        .iter()
        .filter_map(|&o| b.def(o))
        .filter(|d| d.tidal_gen <= 0.0)
        .filter_map(|d| {
            b.e_rates
                .get(&d.id)
                .map(|&e| e / ev / d.value(ev).max(f32::EPSILON))
        })
        .fold(None, |a: Option<f32>, r| Some(a.map_or(r, |a| a.max(r))))
        .or_else(|| {
            mex.map(|d| {
                1.0 / (d.cost_m / (mean * extract).max(f32::EPSILON)
                    + d.build_time / com.build_speed.max(f32::EPSILON))
                .max(f32::EPSILON)
            })
        })
        .unwrap_or(0.0);
    (items, rate)
}

/// One commander's route from `q`: it takes next the place that earns the most per second of walk and build, while it
/// pays (how we read a player who has not yet shown their plan). (item, seconds when it is done)
fn com_route(
    b: &Brain,
    g: &Game,
    items: &[Item],
    net: &dyn Fn(usize, f32) -> f32,
    u: &Def,
    q: Vec3,
    h: f32,
) -> Vec<(usize, f32)> {
    let mut out = Vec::new();
    let (mut at, mut clock) = (q, 0.0f32);
    let mut left: Vec<usize> = (0..items.len()).collect();
    while clock < h && !left.is_empty() {
        let step = |i: usize| {
            items[i].2 / u.build_speed.max(f32::EPSILON) + walk_s(b, g, u, &at, &items[i].0)
        };
        let k = (0..left.len())
            .max_by(|&x, &y| {
                let (sx, sy) = (step(left[x]), step(left[y]));
                (net(left[x], clock + sx) / sx.max(f32::EPSILON))
                    .total_cmp(&(net(left[y], clock + sy) / sy.max(f32::EPSILON)))
            })
            .unwrap_or(0);
        let i = left.swap_remove(k);
        if net(i, clock + step(i)) <= 0.0 {
            continue;
        }
        clock += step(i);
        out.push((i, clock));
        at = items[i].0;
    }
    out
}

impl Brain {
    /// Their commander's route from `q` as the start reasoning reads it (`com_route`): where it builds, and when each
    /// place is done. Their commander, never seen, is there - not walking straight at every place we weigh at once
    pub fn their_com_route(&self, g: &Game, q: Vec3) -> Vec<(Vec3, f32)> {
        let Some(their) = self.def(self.their_com).or_else(|| self.def(self.our_com)) else {
            return vec![];
        };
        let mex = their
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .find(|d| d.is_mex());
        let (items, rate) = places(self, their, mex, mex.map_or(0.0, |d| d.extracts));
        // the horizon before the game, as best_start reads it
        let h = their.value(self.defs.e_per_m) / their.make_m.max(f32::EPSILON)
            + self.map.0.hypot(self.map.1) / their.speed.max(f32::EPSILON);
        let worth = |t: f32| -> f32 {
            if rate > 0.0 {
                ((-rate * t).exp() - (-rate * h).exp()) / rate
            } else {
                (h - t).max(0.0)
            }
        };
        let net = |i: usize, t: f32| items[i].1 * worth(t) - items[i].3 * (-rate * t).exp();
        com_route(self, g, &items, &net, their, q, h)
            .into_iter()
            .map(|(i, t)| (items[i].0, t))
            .collect()
    }
}

/// The box on a grid of `step` (a commander's build reach: a start within reach of a point builds what that point would)
fn grid(r: Rect, step: f32) -> Vec<Vec3> {
    let step = step.max(f32::EPSILON);
    let mut out = Vec::new();
    let mut x = r.x0 + step / 2.0;
    while x < r.x1 {
        let mut z = r.z0 + step / 2.0;
        while z < r.z1 {
            out.push(Vec3::new(x, 0.0, z));
            z += step;
        }
        x += step;
    }
    out
}

/// The first constructor a commander `com` stands up: (seconds until it stands, its def) - the commander builds the
/// lab and the lab the constructor, the fastest pair among its options
fn first_con_of<'a>(b: &'a Brain, com: &Def) -> Option<(f32, &'a Def)> {
    com.options
        .iter()
        .filter_map(|&o| b.def(o))
        .filter(|l| l.factory && l.build_speed > 0.0)
        .flat_map(|l| {
            l.options
                .iter()
                .filter_map(|&o| b.def(o))
                .filter(|u| {
                    u.builder
                        && u.mobile
                        && u.options
                            .iter()
                            .any(|&x| b.def(x).is_some_and(|x| x.is_mex()))
                })
                .map(move |u| {
                    (
                        l.build_time / com.build_speed.max(f32::EPSILON)
                            + u.build_time / l.build_speed,
                        u,
                    )
                })
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
}
