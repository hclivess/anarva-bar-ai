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
    // the seconds a commander walks to stand in build reach: along the engine's path, not the straight line. Hooked's
    // corner pocket is walled off by a cliff from the top edge down to z~1300 (x~2650-2800, the terrain in
    // runs/replays_deep.db f644ae6a): from the corner, where rs127 started, the middle spot (1976,1272) is 59 s away
    // (`[ANV-PICK] f=405 mex:armmex@1976,1272 t=59`) against 27 s in a straight line, and the winners who start at the
    // pocket's mouth walk straight to the middle in 25 s (f2b2c46a thompha (2458,1473) to (1628,1183) by 0:30)
    let walk = |u: &Def, from: &Vec3, to: &Vec3| -> f32 {
        let l = if u.path_type < 0 {
            from.d2(to)
        } else {
            b.path_len(g, u.path_type, *from, *to, u.build_distance)
                .unwrap_or(from.d2(to))
        };
        (l - u.build_distance).max(0.0) / u.speed.max(f32::EPSILON)
    };
    // their side holds a spot when their commander has walked there and built it, from wherever in their box it
    // starts: the box point nearest in a straight line can be behind a cliff (Hooked: for (1096,1272) it put them at
    // (614,1272), and the spot looked ours until 1:33 from our corner, while from their pocket's mouth they stand on it
    // by 0:30 - rs130 `[ANV-START] cand (2965,72) ... com(1096,1272)@93`); the fastest start of the box for each spot
    let their_t: Vec<f32> = b
        .spots
        .iter()
        .map(|s| match (from, other) {
            (Some(q), _) => {
                walk(their, &q, &s.pos)
                    + mex.map_or(0.0, |d| d.build_time / their.build_speed.max(f32::EPSILON))
            }
            (None, Some(r)) => {
                grid(r, their.build_distance)
                    .iter()
                    .map(|q| walk(their, &Vec3::new(q.x, g.elevation(q.x, q.z), q.z), &s.pos))
                    .fold(f32::INFINITY, f32::min)
                    + mex.map_or(0.0, |d| d.build_time / their.build_speed.max(f32::EPSILON))
            }
            (None, None) => f32::INFINITY,
        })
        .collect();
    let their_time = |p: &Vec3| -> f32 {
        b.spots
            .iter()
            .position(|s| s.pos.d2(p) <= 0.0)
            .map_or(f32::INFINITY, |i| their_t[i])
    };
    // metal early is worth more than metal late: it is put into what earns more, so the economy grows at the rate its
    // best investment pays itself back, and income from t to h is worth its discounted sum (e^-rt - e^-rh)/r. That
    // investment is one we can repeat: an extractor pays back fastest, but the spots run out (Hooked has six, three a
    // side), and at the extractor's rate (0.046/s, metal at 77 s worth 3% of metal now) every start but the corner, beside
    // its one spot, was worth nothing. What the commander can build again and again is energy, worth the metal the
    // converters make of it (`e_per_m`); on Hooked a Tidal Generator (80 energy/s for 90 metal) pays back at 0.0148/s.
    // Undiscounted, a spot reached 30 s later lost 30/h of its value and the best start was the middle of all spots
    // (rs102: (1522,3118), 409-500 elmos from its first three extractors)
    let ev = b.defs.e_per_m.max(f32::EPSILON);
    let tidal_stands =
        |d: &Def| d.tidal_gen <= 0.0 || b.tide_sites.iter().any(|t| t.0 == d.id && !t.1.is_empty());
    let mean = b.spots.iter().map(|s| s.metal).sum::<f32>() / (b.spots.len() as f32).max(1.0);
    let rate = com
        .options
        .iter()
        .filter_map(|&o| b.def(o))
        .filter(|d| tidal_stands(d))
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
    let build = mex.map_or(0.0, |d| d.build_time / com.build_speed.max(f32::EPSILON));
    let c = &Vec3::new(c.x, g.elevation(c.x, c.z), c.z);
    let mut left: Vec<&super::Spot> = b.spots.iter().collect();
    let mut rest: Vec<&super::Spot> = Vec::new();
    let (mut at, mut clock, mut total) = (*c, 0.0f32, 0.0f32);
    let mut why: Vec<String> = Vec::new();
    while clock < h && !left.is_empty() {
        let step = |s: &super::Spot| build + walk(com, &at, &s.pos);
        let k = (0..left.len())
            .max_by(|&x, &y| {
                let (sx, sy) = (step(left[x]), step(left[y]));
                (left[x].metal * worth(clock + sx) / sx.max(f32::EPSILON))
                    .total_cmp(&(left[y].metal * worth(clock + sy) / sy.max(f32::EPSILON)))
            })
            .unwrap_or(0);
        let s = left.swap_remove(k);
        let done = clock + step(s);
        // theirs by then: not walked to, the time stays the commander's
        if done >= h || done >= their_time(&s.pos) {
            rest.push(s);
            continue;
        }
        clock = done;
        total += s.metal * extract * worth(clock);
        at = s.pos;
        why.push(format!("com({:.0},{:.0})@{clock:.0}", s.pos.x, s.pos.z));
    }
    // the spots the commander leaves are not lost: the lab's first constructor takes those it reaches before their side
    // does (the Hooked winners' commanders took the middle and the lake, a Constructor Bot the corner spot behind them at
    // 2:31: 1415ee6a TM_SlickLikeVik, armck at (2992,112)); the first constructor stands when the commander has built
    // the lab and the lab the constructor, the fastest pair among its options
    let first_con = com
        .options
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
        .min_by(|x, y| x.0.total_cmp(&y.0));
    // and in a game of two, what they hold counts against us as much as what we hold counts for us: a spot left to them
    // is their income from when they stand on it (the winners took the contested middle first and the safe corner last)
    for s in rest {
        let theirs = their_time(&s.pos);
        let ours = first_con.map_or(f32::INFINITY, |(t, u)| {
            t + walk(u, c, &s.pos)
                + mex.map_or(0.0, |d| d.build_time / u.build_speed.max(f32::EPSILON))
        });
        if ours < theirs && ours < h {
            total += s.metal * extract * worth(ours);
            why.push(format!("con({:.0},{:.0})@{ours:.0}", s.pos.x, s.pos.z));
        } else if theirs < h {
            total -= s.metal * extract * worth(theirs);
            why.push(format!("them({:.0},{:.0})@{theirs:.0}", s.pos.x, s.pos.z));
        }
    }
    (
        total,
        format!(
            "rate={rate:.4} con={:.0} {}",
            first_con.map_or(f32::INFINITY, |x| x.0),
            why.join(" ")
        ),
    )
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
