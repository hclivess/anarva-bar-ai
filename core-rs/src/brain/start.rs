//! Where to start, chosen as a player chooses it in the lobby's box: the spot of the box from which the commander
//! reaches the most metal soonest, counting only the spots we reach before the enemy's commander can.
use super::Brain;
use crate::defs::Def;
use crate::game::{Game, Vec3};
use crate::setup::Rect;

impl Brain {
    /// Our start, chosen in the box as a player chooses it: when the start type lets us choose (2), every candidate of
    /// our box weighed against their side (`start_values_why`), and the best one the game does not refuse (`refused`:
    /// too close to an ally, out of the box...) taken. Otherwise, or with no box or no commander def, the engine's start.
    /// Logs the candidates, the chosen value against the engine's default, the path lengths from it and the search's time
    pub fn choose_start(&self, g: &mut Game) -> Vec3 {
        let fallback = self.home;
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
        if !self.ally_starts.is_empty() {
            let seen: Vec<String> = self.ally_starts.iter().map(|p| format!("({:.0},{:.0})", p.x, p.z)).collect();
            g.log(&format!("[ANV-START] allies seen {}", seen.join(" ")));
        }
        let (vals, h) = self.start_values_why(g, rect, (enemy_rect, from), com, their, &[], &self.ally_starts, 0.0);
        let n = vals.len();
        // the best the game allows, as a player sees a refused spot and takes the next (best first, so the checks stop at
        // the first allowed: a handful of questions, not one per candidate)
        let close = g.start_close();
        let mut best = (f32::MIN, rect.center());
        for (v, c, _) in &vals {
            // what stands on the spot is read for the spots weighed best only, so this look at the world comes after the
            // weighing; the choice is made on what it found
            let why = {
                let _reader = crate::cause::Reader::new();
                refused(self, g, rect, com, &self.ally_starts, close, *c)
            };
            match why {
                None => {
                    best = (*v, *c);
                    break;
                }
                Some(why) => g.log(&format!("[ANV-START] refused ({:.0},{:.0}) v={v:.0} {why}", c.x, c.z)),
            }
        }
        let v_fallback = best_value(self, g, (enemy_rect, from), com, their, &self.ally_starts, h, &fallback);
        let best = (best.0, best.1, v_fallback);
        let cands = n;
        let p = Vec3::new(best.1.x, g.elevation(best.1.x, best.1.z), best.1.z);
        g.log(&format!(
            "[ANV-START] box=({:.0},{:.0})-({:.0},{:.0}) cands={} H={:.0} best=({:.0},{:.0}) v={:.0} default=({:.0},{:.0}) v={:.0}",
            rect.x0, rect.z0, rect.x1, rect.z1, cands, h, p.x, p.z, best.0, fallback.x, fallback.z, best.2
        ));
        pieces_ahead(self, g, p);
        // the path lengths the values rest on, against the straight line: a `-` is a query the engine did not answer
        let paths: Vec<String> = self
            .spots
            .iter()
            .map(|s| {
                let l = if com.path_type < 0 {
                    None
                } else {
                    { let _t = super::econ::TimeOnDrop::new(self, "start.walk"); walk_len(self, g, com.path_type, p, s.pos, com.build_distance) }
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
        for (v, c, why) in &vals {
            g.log(&format!(
                "[ANV-START] cand ({:.0},{:.0}) v={v:.0} {why}",
                c.x, c.z
            ));
        }
        g.log(&format!(
            "[ANV-START] path/straight from best: {} pathType={}",
            paths.join(" "),
            com.path_type
        ));
        // where the start reasoning's time went (rs264: a minute before frame 0)
        let ms: Vec<String> = self
            .job_ms
            .borrow()
            .iter()
            .filter(|(k, _)| k.starts_with("start_") || **k == "path")
            .map(|(k, (t, c))| format!("{k}={t:.0}/{c}"))
            .collect();
        g.log(&format!("[ANV-START] ms {} searched={}/{}", ms.join(" "), self.start_searched.get(), n));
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
        let (v, h) = self.start_values_why(g, rect, them, com, their, extra, &[], 0.0);
        let best = v.first().map_or((f32::MIN, rect.center()), |x| (x.0, x.1));
        (best, v.len(), h)
    }

    /// Where each of the `n` players of the side in `rect` starts, as each chooses: the best start the game allows,
    /// seeing the starts its allies placed before it (`ally_times`: a place an ally takes first adds nothing), as our own
    /// start is chosen (`choose_start`). `first` is the first player's candidates, already weighed. A player in a team game
    /// knows the box holds n commanders kept apart by the game; one start stretched over n players put every candidate
    /// in the corner nearest us: rs278, all 88 of ally 0's scout sends went within ~500 of (7345,5148) while their other
    /// seven started at (8360,5002) ... (10390,3698), (7200,1958), none of them looked at.
    /// After the first, the box is weighed on a grid of `look` (and at every spot): a guess finer than what one scout's
    /// look rules out tells the scout nothing more, and the build-reach grid searched ~900 routes a player, ~6 s each
    /// (rs278 team 0 replayed: `start_theirs=41714/7`).
    #[allow(clippy::too_many_arguments)]
    pub fn their_players_starts(
        &self,
        g: &mut Game,
        rect: Rect,
        them: Them,
        com: &Def,
        their: &Def,
        first: &[(f32, Vec3)],
        n: usize,
        look: f32,
    ) -> Vec<(f32, Vec3)> {
        let close = g.start_close();
        let mut placed: Vec<(f32, Vec3)> = Vec::new();
        for k in 0..n {
            let allies: Vec<Vec3> = placed.iter().map(|p| p.1).collect();
            let vals: Vec<(f32, Vec3)> = if k == 0 {
                first.to_vec()
            } else {
                let _t = super::econ::TimeOnDrop::new(self, "start_theirs");
                self.start_values_why(g, rect, them, com, their, &[], &allies, look)
                    .0
                    .into_iter()
                    .map(|(v, c, _)| (v, c))
                    .collect()
            };
            let Some(&(v, c)) = vals
                .iter()
                .find(|(_, c)| refused(self, g, rect, com, &allies, close, *c).is_none())
            else {
                break;
            };
            placed.push((v, Vec3::new(c.x, g.elevation(c.x, c.z), c.z)));
        }
        placed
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
        self.start_values_why(g, rect, them, com, their, &[], &[], 0.0)
            .0
            .into_iter()
            .map(|(v, c, _)| (v, c))
            .collect()
    }

    /// Every candidate start with its value and its steps, best first (ties in the order weighed), and the horizon.
    /// The box is weighed on a grid of `grid`, or of the commander's build reach if that is finer.
    /// Each candidate is valued once: the pick, the list and the log lines each valued all 476 again on Comet Catcher
    /// Remake (rs264 decide: `start_all=72286/4285`, a minute before frame 0)
    #[allow(clippy::too_many_arguments)]
    pub fn start_values_why(
        &self,
        g: &Game,
        rect: Rect,
        them: Them,
        com: &Def,
        their: &Def,
        extra: &[Vec3],
        allies: &[Vec3],
        grid: f32,
    ) -> (Vec<(f32, Vec3, String)>, f32) {
        // the horizon before the game: the commander is all we own, earning its own make
        // a start's value is the map's and the two commanders': searched once for its inputs and kept for the process (each
        // team's search of the other's box is that team's own; the start chosen repeats the search made at init)
        let key = format!(
            "{:?} {:?} {:?} {} {} {:?} {:?} {} {} {}",
            (rect.x0, rect.z0, rect.x1, rect.z1),
            them.0.map(|r| (r.x0, r.z0, r.x1, r.z1)),
            them.1.map(|p| (p.x, p.z)),
            com.id,
            their.id,
            extra.iter().map(|p| (p.x, p.z)).collect::<Vec<_>>(),
            allies.iter().map(|p| (p.x, p.z)).collect::<Vec<_>>(),
            grid,
            self.defs.e_per_m,
            self.spots.len()
        );
        if let Some((v, h, n)) = START_SEEN.with(|c| c.borrow().get(&key).cloned()) {
            self.start_searched.set(n);
            return (v, h);
        }
        let out = self.start_values_search(g, rect, them, com, their, extra, allies, grid);
        START_SEEN.with(|c| c.borrow_mut().insert(key, (out.0.clone(), out.1, self.start_searched.get())));
        out
    }

    /// The search behind `start_values_why`, made once per set of inputs: every candidate (the box on a grid of the
    /// commander's build reach, every spot inside it and `extra`) valued against their side over the horizon `h` (the
    /// commander's value over its make, plus the map's diagonal at their commander's speed). Returns the candidates with
    /// value and their steps, best first, and `h`
    #[allow(clippy::too_many_arguments)]
    fn start_values_search(
        &self,
        g: &Game,
        rect: Rect,
        them: Them,
        com: &Def,
        their: &Def,
        extra: &[Vec3],
        allies: &[Vec3],
        grid: f32,
    ) -> (Vec<(f32, Vec3, String)>, f32) {
        let h = com.value(self.defs.e_per_m) / com.make_m.max(f32::EPSILON)
            // along: a span of time, the map's diagonal at their pace, no trip to a place
            + self.map.0.hypot(self.map.1) / their.speed.max(f32::EPSILON);
        // candidates: the box on a grid of the commander's build reach (a start within reach of a point builds what
        // that point would) and every spot inside the box
        let step = com.build_distance.max(grid).max(f32::EPSILON);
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
        let (their_t, their_f) = their_times(self, g, them, com, their, h);
        let ally_t = ally_times(self, g, allies, com, h);
        // each candidate's bound first (`value_why` with `bound`: no route searched), then the routes from the highest
        // bound down, until the best value found is at least the next bound: no candidate left can beat it. Every
        // candidate's route searched was ~50 s of an 8v8 AI's start (rs277 replayed: `start_route=50326/5287`, 1,322
        // candidates). The pick is the same; a candidate not searched keeps its bound, marked `bound` in its steps
        let mut v: Vec<(f32, Vec3, String, usize)> = cands
            .into_iter()
            .enumerate()
            .map(|(k, c)| (value_why(self, g, com, h, &their_t, &their_f, &ally_t, &c, true).0, c, String::new(), k))
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.3.cmp(&b.3)));
        let mut best = f32::MIN;
        let mut searched = 0;
        for e in v.iter_mut() {
            if e.0 <= best {
                e.2 = "bound".to_string();
                continue;
            }
            let (val, why) = value_why(self, g, com, h, &their_t, &their_f, &ally_t, &e.1, false);
            (e.0, e.2) = (val, why);
            best = best.max(val);
            searched += 1;
        }
        // the best candidate refined by halving: its eight neighbours at half the grid's step, the best of them taken
        // while it gains, the step halved down to the engine's build square (16, two 8-unit squares). The grid at the
        // build reach and the spots alone never stood between two spots: comp3 started at (1232,2682), 212 from
        // (1408,2800) against a reach of 169, and threw 9 metal by 1:00 (the `spill` stop), while the Comet Catcher
        // winners stand where two extractors are both in reach, (936,2562) and (957,2517), and throw none in their first
        // minute (runs/replay_deep 18a2046b: metalExcess 0 at 0:15-1:00, metal drawn from the first seconds)
        if let Some(top) = v.iter().filter(|e| e.2 != "bound").max_by(|a, b| a.0.total_cmp(&b.0)).map(|e| (e.0, e.1)) {
            let (mut bv, mut at) = top;
            let mut s = step / 2.0;
            while s >= 16.0 {
                let mut moved = false;
                for (dx, dz) in [(-1.0, -1.0), (-1.0, 0.0), (-1.0, 1.0), (0.0, -1.0), (0.0, 1.0), (1.0, -1.0), (1.0, 0.0), (1.0, 1.0)] {
                    let c = Vec3::new(at.x + dx * s, 0.0, at.z + dz * s);
                    if !rect.contains(&c) || value_why(self, g, com, h, &their_t, &their_f, &ally_t, &c, true).0 <= bv {
                        continue;
                    }
                    let (val, why) = value_why(self, g, com, h, &their_t, &their_f, &ally_t, &c, false);
                    searched += 1;
                    let k = v.len();
                    v.push((val, c, why, k));
                    if val > bv {
                        (bv, at, moved) = (val, c, true);
                    }
                }
                // a move searches the same step again around the new best; none, and the step is halved
                if !moved {
                    s /= 2.0;
                }
            }
        }
        self.start_searched.set(searched);
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.3.cmp(&b.3)));
        (v.into_iter().map(|(a, c, w, _)| (a, c, w)).collect(), h)
    }
}

/// The other side: its box, and its start once reasoned (None: anywhere in the box)
pub type Them = (Option<Rect>, Option<Vec3>);

type StartSeen = crate::det::HashMap<String, (Vec<(f32, Vec3, String)>, f32, usize)>;
thread_local! {
    /// the start searches made in this process, by their inputs (`start_values_why`)
    static START_SEEN: std::cell::RefCell<StartSeen> = Default::default();
    /// a side's times worked out in this process, by their inputs (`their_times`)
    static THEIR_SEEN: std::cell::RefCell<crate::det::HashMap<String, (Vec<f32>, Vec<f32>)>> = Default::default();
    /// a builder kind's walk between two places (`place_walk`), by its kind and the two places
    static PLACE_WALKS: std::cell::RefCell<crate::det::HashMap<(i32, u32, u32, u32, u32), f32>> = Default::default();
}

/// The metal a commander starting at `c` and the constructors after it hold before the other side, less what the other
/// side holds, over the horizon `h`.
#[allow(clippy::too_many_arguments)]
fn best_value(b: &Brain, g: &Game, them: Them, com: &Def, their: &Def, allies: &[Vec3], h: f32, c: &Vec3) -> f32 {
    let ally_t = ally_times(b, g, allies, com, h);
    let (their_t, their_f) = their_times(b, g, them, com, their, h);
    value_why(b, g, com, h, &their_t, &their_f, &ally_t, c, false).0
}

/// When our side's other commanders hold each place (`places` of `com`): of the allies whose starts we have seen (their
/// markers in the box), the first there by its commander's route or its first constructor, as `their_times` reckons a
/// side from its start. A place an ally takes first is our side's whatever we do: taking it adds nothing, and it is not
/// lost to them. In an 8v8 every AI weighed the whole box as its own, all eight chose (5002,7635) and each reasoned ~64 s
/// over 171 places (rs277 replayed); in 206 human 8v8s on Supreme Isthmus (local BAR demos) the nearest ally starts a
/// median 1,531 elmos away (p10 1,128, p90 2,286) and 1% within 300
fn ally_times(b: &Brain, g: &Game, allies: &[Vec3], com: &Def, h: f32) -> Vec<f32> {
    let mut t: Vec<f32> = Vec::new();
    for &q in allies {
        let a = their_times(b, g, (None, Some(q)), com, com, h).0;
        if t.is_empty() {
            t = a;
        } else {
            for (x, y) in t.iter_mut().zip(a) {
                *x = x.min(y);
            }
        }
    }
    t
}

/// When a place is first taken without us, by their side or by an ally, or not within the horizon `h`: what our start adds
/// at a place is counted from being there until then. Counted until their side alone, a place an ally took a second after us was
/// worth to our start all it earns, and starting beside an ally paid: on Angel Crossing our second team chose 54 from the
/// first's start at v=9552 against the first's own 11507 (v1a160), and stood 391 from it with half the box left empty, where
/// their four stood 1,534 and more apart (owner, 2026-12-26: "the spawn positions barb choeses are well distributed unlike yours")
fn first_else(theirs: f32, ally: f32, h: f32) -> f32 {
    theirs.min(ally).min(h)
}

/// `best_value` with its steps: each spot, who holds it and from when, and the growth rate
/// With `bound`, no route is searched: the value is bounded from above by each place it can take done at its direct
/// step from the start (`st(n, i)`), the soonest any route reaches it (the same reading `can` rests on), each adding
/// at most its gain then (a place worth taking earns less the later it is done, `com_route`)
#[allow(clippy::too_many_arguments)]
fn value_why(
    b: &Brain,
    g: &Game,
    com: &Def,
    h: f32,
    their_t: &[f32],
    their_f: &[f32],
    ally_t: &[f32],
    c: &Vec3,
    bound: bool,
) -> (f32, String) {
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
    let t_all = std::time::Instant::now();
    let kept = places(b, com, mex, extract);
    let (all, rate) = (&kept.0, kept.1);
    // the water this start can use: water earns the same per stand wherever it is, so of two water places the nearer is
    // taken first, and the commander finishes no more of them than their build times alone fit in the horizon. Every spot
    // is weighed; of the water, the nearest (by the least walk) while their builds sum within `h`. Every place weighed from
    // every candidate was 5-6 s a candidate on Supreme Isthmus (6,485 places, 1,321 candidates, `h` 2,038 s: ~2 h for one
    // start; rs276 replayed with a probe)
    let n_spots = b.spots.len().min(all.len());
    let mut water: Vec<(f32, usize)> = (n_spots..all.len()).map(|i| (least_s(com, c, &all[i].0), i)).collect();
    water.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut busy = 0.0f32;
    let gi: Vec<usize> = (0..n_spots)
        .chain(water.into_iter().map(|w| w.1).take_while(|&i| {
            let fits = busy < h;
            busy += all[i].2 / com.build_speed.max(f32::EPSILON);
            fits
        }))
        .collect();
    let items: Vec<Item> = gi.iter().map(|&i| all[i]).collect();
    let their_t: Vec<f32> = gi.iter().map(|&i| their_t[i]).collect();
    // (none seen: every place is ours or theirs)
    let ally_t: Vec<f32> = gi.iter().map(|&i| ally_t.get(i).copied().unwrap_or(f32::INFINITY)).collect();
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
    // the spots the commander leaves are not lost: the lab's first constructor takes those it reaches before their side
    // does (the Hooked winners' commanders took the middle and the lake, a Constructor Bot the corner spot behind them at
    // 2:31: 1415ee6a TM_SlickLikeVik, armck at (2992,112)); the first constructor stands when the commander has built
    // the lab and the lab the constructor, the fastest pair among its options
    let t_left = std::time::Instant::now();
    let n = items.len();
    let lim: Vec<f32> = (0..n).map(|i| their_t[i].min(ally_t[i]).min(h)).collect();
    // the commander first builds the places in its reach and the lab (`opening`): the first constructor stands after
    // both, and the route walks from the start after the lab
    // (the energy we start with: the same store for their commander, the start rules being one for all)
    let e0 = g.current(g.res_e);
    let (near, lab) = opening(b, com, c, &items, &net, &|i| lim[i], e0);
    let first_con = first_con_of(b, com).map(|(_, s, u)| (lab + s, u, s));
    // and in a game of two, what they hold counts against us as much as what we hold counts for us: a place the
    // commander leaves is the first constructor's if it is there first, else their income from when they stand on it
    // (the winners took the contested middle first and the safe corner last)
    // our constructors stand from when the commander has built its first places and the lab, and the lab keeps making
    // them, as theirs (`their_times`): a place is the constructors' by the first one's straight walk to it from the start
    // (`walks_from`, made once per candidate). Walked as one route per candidate, the start search made 279,713 walk
    // calls in its minute (perf_check on v1a04, 2026-12-09), and every place off the route read as theirs
    let con_t = match first_con {
        Some((t, u, every)) => {
            let w0 = walks_from(b, g, u, c, &items);
            let skip: Vec<bool> = (0..n).map(|i| near.iter().any(|x| x.0 == i)).collect();
            fleet_times(b, u, &items, &w0, t, every, &skip, h)
        }
        None => vec![f32::INFINITY; n],
    };
    let left_to: Vec<(f32, String)> = (0..n)
        .map(|i| {
            let theirs = their_t[i];
            let ally = ally_t[i];
            let ours = con_t[i];
            let (x, z) = (items[i].0.x, items[i].0.z);
            if ours < theirs && ours < ally && ours < h && net(i, ours) > 0.0 {
                (net(i, ours) - net(i, first_else(theirs, ally, h)), format!("con({x:.0},{z:.0})@{ours:.0}"))
            } else if ally < theirs && ally < h {
                // our side's either way: the same for every start of ours
                (0.0, format!("ally({x:.0},{z:.0})@{ally:.0}"))
            } else if theirs < h && net(i, theirs) > 0.0 {
                (-(net(i, theirs) - net(i, ours.min(h))), format!("them({x:.0},{z:.0})@{theirs:.0}"))
            } else {
                (0.0, String::new())
            }
        })
        .collect();
    // the commander's route ends where our constructors would be first: a place taken at or after `con_t` adds nothing
    // (`gain` is then net(t) - net(con_t), a later build), so it is the constructors' job, not the commander's walk. With
    // their constructors coming out one at a time (`fleet_times`), their side reaches most far places past the horizon,
    // and a deadline of their side or the horizon alone let the route search weigh walks over the whole map: v1a24
    // `start_route=25343/1340` ms before frame 0, against 841/1031 in v1a23
    // and a commander stands at a far place only while no fighter of theirs can be there: in a game of two it is the
    // game. The Comet Catcher 1v1 winners' commanders stay within 268-300 of their start for the first minute and never
    // go past 406-1,066 in 14 minutes (runs/replays.db comm `from_start`: 57d1df6a, 18a2046b, ea25036b); ours, sent on a
    // route to the far side, died out there (v1a22 3,400 south of home)
    let lim: Vec<f32> = (0..n).map(|i| lim[i].min(con_t[i]).min(their_f[i])).collect();
    // the commander's route, planned whole as a player plans the first minute, not one greedy step at a time: taken one
    // step at a time, the richest step from the pocket's mouth was the corner (rs221 `cand (2530,1378) ... com(2976,32)@45
    // ... them(1528,984)@74`), after which the pond and the middle were theirs, and the corner start won. Every order of
    // the places it reaches before their side can is weighed (each step is a walk and a build, so few fit before them)
    spent(b, "start_left", t_left);
    let t_step = std::time::Instant::now();
    // each step's time (walk and build) from place a (n: the start) to place i, walked when the search first needs it:
    // the route only ever stands on places it can take (`can`), so most of the (n+1) x n walks are never needed
    let step_memo: std::cell::RefCell<Vec<Option<f32>>> = std::cell::RefCell::new(vec![None; (n + 1) * n]);
    let st = |a: usize, i: usize| -> f32 {
        if let Some(v) = step_memo.borrow()[a * n + i] {
            return v;
        }
        // a walk between two places is the same from every candidate start: kept for the game in `route_walks` (the key
        // `com_route` keeps its legs under, the places being `places`' for the same commander), so the 829 candidates
        // walk each leg once (vfy278: 93k path queries before the start, nearly all legs asked again per candidate)
        let w = if a == n {
            walks_from(b, g, com, c, &items)[i]
        } else {
            // (keyed by the places' index among all of `places`, as `com_route` keys them)
            let key = (com.id, gi[a] as u32, gi[i] as u32);
            let kept = b.route_walks.peek(&key);
            kept.unwrap_or_else(|| {
                let w = { let _t = super::econ::TimeOnDrop::new(b, "start.leg"); walk(com, &items[a].0, &items[i].0) };
                // (a walk whose path the look's share refused is the straight line: not kept)
                if !b.budget.cut() {
                    b.route_walks.put(key, w);
                }
                w
            })
        };
        let v = items[i].2 / com.build_speed.max(f32::EPSILON) + w;
        step_memo.borrow_mut()[a * n + i] = Some(v);
        v
    };
    // the least that step can take: the build and the straight line less the reach (over the ground model no walk is
    // shorter than the straight line, `walk_len_in`; the engine's own path stops a reach short of the place too). A place
    // whose deadline falls before even that is refused with no walk read: each leg was walked to find it late, 7,292 legs
    // between places at the start of g8v8b t0
    let known = com.path_type < 0 || ground_of(b, g).knows(com.path_type);
    let st_least = |a: usize, i: usize| -> f32 {
        let from = if a == n { c } else { &items[a].0 };
        let walk = if known {
            b.walk_secs(com, *from, items[i].0, com.build_distance, com.speed)
        } else {
            least_s(com, from, &items[i].0)
        };
        items[i].2 / com.build_speed.max(f32::EPSILON) + walk
    };
    // what taking a place adds over leaving it (to the constructor or to them): a place both sides reach is worth to the
    // start what the first side's lead earns, from when the first side builds it to when the other side could stand on
    // it. Past that it is fought over by the armies whichever start was taken, so no start buys it. Counted as held to the
    // horizon by whoever is there first, the race of the first constructors to the middle was decided by seconds and
    // worth more than the start's own spots. v1a23: `cand (942,2538) v=-7621 near=3006 left-=-35285` against `(1378,4132)
    // v=3830 near=-0 left-=-29437`. The places that flipped were the middle's, by 1-47 s (`them(3824,4272)@151` against
    // `con(3824,4272)@127`). The commander was sent where no extractor was in its build reach: first extractor 1:20,
    // metal income 2.0 at 1:00. The Comet Catcher 1v1 winners start at (936,2562) and (957,2517), extractors at 0:09 and
    // 0:16, income 8.9 at 1:00 (runs/replays.db 18a2046b, 57d1df6a)
    // against an ally it is the seconds we are sooner by, the rest being our side's either way (`first_else`)
    let gain = |i: usize, t: f32| net(i, t) - net(i, first_else(their_t[i], ally_t[i], h)) - left_to[i].0;
    // the places in reach, taken before the lab
    // less the metal the commander's own make throws away before its first build starts: the store starts full (1000 of
    // 1000, the start rules), so every second it walks to its first place is income over the cap. Not counted, a start one
    // second's walk short of its first extractor read the same as one beside it, and gateR started at (1232,2682), 212 from
    // (1408,2800) against a reach of 169, and threw 2 metal by 1:00 (the `spill` stop)
    // (before frame 0 the engine reads the store's cap below what it holds, 500 against 1,000 in the in-memory game: the
    // cap is at least what the store holds)
    let m0 = g.current(g.res_m);
    let m_cap = g.storage(g.res_m).max(m0);
    let wait = near.first().map_or(0.0, |&(i, t)| (t - items[i].2 / com.build_speed.max(f32::EPSILON)).max(0.0));
    let thrown = (m0 + com.make_m * wait - m_cap).max(0.0);
    let near_sum: f32 = near.iter().map(|&(i, t)| gain(i, t)).sum::<f32>() - thrown;
    // a route's worth from a point reached (the place it stands at, the clock, the worth so far), each place after it
    // done before their side and the horizon and adding something; None if one is not
    let go = |(mut at, mut clock, mut sum): (usize, f32, f32),
              rest: &mut dyn Iterator<Item = usize>|
     -> Option<f32> {
        for i in rest {
            if clock + st_least(at, i) >= lim[i] {
                return None;
            }
            clock += st(at, i);
            let g = gain(i, clock);
            if clock >= lim[i] || g <= 0.0 {
                return None;
            }
            sum += g;
            at = i;
        }
        Some(sum)
    };
    // every order of the places reached in time was weighed, and on Comet Catcher Remake, where the horizon reaches most
    // of the map's places, that held the start screen a minute (rs264: `[ANV-INIT]` at 0:34, `[ANV-START] sent` at 1:34,
    // the engine's hang detection twice in `Plan::search`). The route is searched by moves instead: a place put in at
    // any step, taken out, moved to another step, or put in another's stead - the best move each round while one adds,
    // so the corner taken first one step at a time (rs221) is moved behind the middle when that adds. Each move must
    // add, so it ends
    // and from every first place in turn, the best kept: from an empty route alone the moves stopped at the middle and
    // the pond in the wrong order (rs259 cand (2530,1378): 4278 against the full search's 4379, each single move from
    // there adding nothing)
    spent(b, "start_steps", t_step);
    let t_route = std::time::Instant::now();
    // the moves are weighed from the point each leaves the route unchanged up to, without building the route: a
    // route copied for each move made the search 6 ms a candidate (rs264 decide: `start_route=11322/1905`)
    enum Move {
        In(usize, usize),
        Stead(usize, usize),
        Out(usize),
        To(usize, usize),
    }
    let mut best_route: (f32, Vec<usize>) = (near_sum, Vec::new());
    // only the places it can stand on before their side and the horizon: walked to first it is there soonest, and a
    // place it can't take first it can't take after another step (on Comet Catcher Remake most of the map's places)
    // (one whose least step from the start is past that already is not walked)
    let can: Vec<usize> = (0..n)
        .filter(|&i| {
            !near.iter().any(|x| x.0 == i)
                && lab + items[i].2 / com.build_speed.max(f32::EPSILON) + least_s(com, c, &items[i].0) < lim[i]
                && lab + st(n, i) < lim[i]
        })
        .collect();
    if bound {
        let left: f32 = left_to.iter().map(|l| l.0).sum();
        // the commander builds one place at a time: whatever route it takes, the places on it are built one after
        // another before the last of them must be done, so their build seconds sum within the latest deadline. The most
        // any route adds is then the most gain whose build seconds fit there, a place's gain taken at its best moment in
        // its window (a cost paid later is worth less, so a dear place can gain more late) and the last place cut to
        // the time left. Every place's gain summed at once searched 450 of 476 candidates' routes (vs113 tape, 12:00)
        let latest = can.iter().map(|&i| lim[i]).fold(lab, f32::max) - lab;
        let mut by: Vec<(f32, f32)> = can
            .iter()
            .map(|&i| {
                let g = gain(i, lab + st(n, i)).max(gain(i, lim[i])).max(0.0);
                (g, items[i].2 / com.build_speed.max(f32::EPSILON))
            })
            .filter(|x| x.0 > 0.0)
            .collect();
        by.sort_by(|a, b| (b.0 * a.1).total_cmp(&(a.0 * b.1)));
        let (mut most, mut room) = (0.0f32, latest);
        for (g, w) in by {
            if room <= 0.0 {
                break;
            }
            most += if w <= room { g } else { g * room / w.max(f32::EPSILON) };
            room -= w;
        }
        // and the clock: the k-th place of a route is done no sooner than the k shortest steps (each a build and the
        // least walk into it from another place) after the start, so a place whose deadline falls before that step
        // can't fill it. The lower of the two bounds is kept; the pick is the same (vs113 tape: 414 of 476 routes
        // searched against 450, the same start)
        let step_least: Vec<f32> = can
            .iter()
            .map(|&i| {
                let walk_in = can
                    .iter()
                    .filter(|&&j| j != i)
                    .map(|&j| least_s(com, &items[j].0, &items[i].0))
                    .fold(f32::INFINITY, f32::min);
                items[i].2 / com.build_speed.max(f32::EPSILON) + if walk_in.is_finite() { walk_in } else { 0.0 }
            })
            .collect();
        let mut sorted = step_least.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        // the clock at each step k: the k shortest steps after the first
        let mut slot_t = vec![0.0f32; sorted.len()];
        let mut clock = lab;
        for (k, s) in sorted.iter().enumerate() {
            if k > 0 {
                clock += s;
            }
            slot_t[k] = clock;
        }
        // each place fills at most one step and each step holds one place; a place can fill step k only while it is done
        // there before their side has it (its last step by its deadline), and is worth at most its best gain in its window.
        // The most such an assignment adds is found exactly greedily (steps with deadlines form a matroid): the richest
        // place first, into the latest step still free by its deadline
        let mut weighed: Vec<(f32, usize)> = can
            .iter()
            .filter_map(|&i| {
                let last = slot_t.iter().rposition(|&t| (lab + st(n, i)).max(t) < lim[i])?;
                let g = gain(i, lab + st(n, i)).max(gain(i, lim[i]));
                (g > 0.0).then_some((g, last))
            })
            .collect();
        weighed.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut taken = vec![false; slot_t.len()];
        let mut slots = 0.0f32;
        for (g, last) in weighed {
            if let Some(k) = (0..=last).rev().find(|&k| !taken[k]) {
                taken[k] = true;
                slots += g;
            }
        }
        let most = most.min(slots);
        spent(b, "start_bound", t_route);
        return (left + near_sum + most, String::new());
    }
    // the moves taken from a route depend on that route alone, so two first places whose climbs meet at one route end
    // where the first ended: each route met is kept with the end its climb reached, and a climb that meets one stops
    // there with that end (the same result, the same order; the many first places mostly meet within a move or two).
    // Bounded by the routes met for this candidate.
    let mut met: crate::det::HashMap<Vec<usize>, usize> = Default::default();
    let mut ends: Vec<(f32, Vec<usize>)> = Vec::new();
    for start in std::iter::once(None).chain(can.iter().copied().map(Some)) {
        let mut route: Vec<usize> = start.into_iter().collect();
        let Some(mut here) = go((n, lab, near_sum), &mut route.iter().copied()) else {
            continue;
        };
        let mut climbed: Vec<Vec<usize>> = Vec::new();
        let mut known: Option<usize> = None;
        loop {
            if let Some(&e) = met.get(&route) {
                known = Some(e);
                break;
            }
            climbed.push(route.clone());
            let len = route.len();
            // the point after each first k steps
            let mut pre = vec![(n, lab, near_sum)];
            for &i in &route {
                let (at, clock, sum) = pre[pre.len() - 1];
                let c = clock + st(at, i);
                pre.push((i, c, sum + gain(i, c)));
            }
            let r = &route;
            let mut next: Option<(f32, Move)> = None;
            let mut weigh = |v: Option<f32>, m: Move| {
                if let Some(v) = v {
                    if v > next.as_ref().map_or(here, |x| x.0) {
                        next = Some((v, m));
                    }
                }
            };
            for k in 0..len {
                let m = r[k];
                weigh(go(pre[k], &mut r[k + 1..].iter().copied()), Move::Out(k));
                for to in (0..len).filter(|&to| to != k) {
                    let v = if to < k {
                        go(
                            pre[to],
                            &mut std::iter::once(m)
                                .chain(r[to..k].iter().copied())
                                .chain(r[k + 1..].iter().copied()),
                        )
                    } else {
                        go(
                            pre[k],
                            &mut r[k + 1..=to]
                                .iter()
                                .copied()
                                .chain(std::iter::once(m))
                                .chain(r[to + 1..].iter().copied()),
                        )
                    };
                    weigh(v, Move::To(k, to));
                }
            }
            for &i in can.iter().filter(|i| !r.contains(i)) {
                for at in 0..=len {
                    let v = go(
                        pre[at],
                        &mut std::iter::once(i).chain(r[at..].iter().copied()),
                    );
                    weigh(v, Move::In(at, i));
                }
                for k in 0..len {
                    let v = go(
                        pre[k],
                        &mut std::iter::once(i).chain(r[k + 1..].iter().copied()),
                    );
                    weigh(v, Move::Stead(k, i));
                }
            }
            let Some((v, m)) = next else { break };
            match m {
                Move::In(at, i) => route.insert(at, i),
                Move::Stead(k, i) => route[k] = i,
                Move::Out(k) => {
                    route.remove(k);
                }
                Move::To(k, to) => {
                    let x = route.remove(k);
                    route.insert(to, x);
                }
            }
            here = v;
        }
        let e = known.unwrap_or_else(|| {
            ends.push((here, route));
            ends.len() - 1
        });
        for r in climbed {
            met.insert(r, e);
        }
        if ends[e].0 > best_route.0 {
            best_route = ends[e].clone();
        }
    }
    // the route that won, each place with when it is done
    let mut best = (best_route.0, near.clone());
    let (mut at, mut clock) = (n, lab);
    for &i in &best_route.1 {
        clock += st(at, i);
        best.1.push((i, clock));
        at = i;
    }
    spent(b, "start_route", t_route);
    spent(b, "start_all", t_all);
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
            "rate={rate:.4} con={:.0} places={n}/{} near={near_sum:.0} left+={:.0} left-={:.0} route={:.0} {}",
            first_con.map_or(f32::INFINITY, |x| x.0),
            can.len(),
            left_to.iter().map(|l| l.0.max(0.0)).sum::<f32>(),
            left_to.iter().map(|l| l.0.min(0.0)).sum::<f32>(),
            best.0 - near_sum,
            why.join(" ")
        ),
    )
}

/// When their side holds each place (`places` of our commander `com`): their commander's route from their start, or
/// their first constructor, whichever is first. It does not depend on our start, so it is reckoned once for all our
/// candidates: reckoned for each, it was half the start reasoning (rs264 decide: `start_their=14175/1905` of 27090 ms)
/// When their side holds each place, and when a fighter of theirs could first stand at it (INFINITY while their start
/// is not reasoned)
fn their_times(b: &Brain, g: &Game, them: Them, com: &Def, their: &Def, h: f32) -> (Vec<f32>, Vec<f32>) {
    // a side's times are the map's and its start's: worked out once for their inputs and kept for the process, as the
    // start searches are (`START_SEEN`). Each ally's marker set down began the search again, and every ally's times were
    // worked out anew in it: an 8v8 AI walked 16,606 constructor walks from their starts and 33,887 in all before its
    // first minute (g8v8b t0 replayed)
    let key = format!(
        "{:?} {:?} {} {} {} {} {}",
        them.0.map(|r| (r.x0, r.z0, r.x1, r.z1)),
        them.1.map(|p| (p.x, p.z)),
        com.id,
        their.id,
        h,
        b.defs.e_per_m,
        b.spots.len()
    );
    if let Some(v) = THEIR_SEEN.with(|c| c.borrow().get(&key).cloned()) {
        return v;
    }
    let v = their_times_search(b, g, them, com, their, h);
    THEIR_SEEN.with(|c| c.borrow_mut().insert(key, v.clone()));
    v
}

/// The search behind `their_times`, made once per set of inputs: for each place (`places`), when their commander's
/// route or their first constructor first holds it, and when a fighter of theirs can first stand at it, each by the
/// discounted worth of the places on the way
fn their_times_search(b: &Brain, g: &Game, them: Them, com: &Def, their: &Def, h: f32) -> (Vec<f32>, Vec<f32>) {
    let t_their = std::time::Instant::now();
    let (other, from) = them;
    let mex = com
        .options
        .iter()
        .filter_map(|&o| b.def(o))
        .find(|d| d.is_mex());
    let extract = mex.map(|d| d.extracts).unwrap_or(0.0);
    // (each walk read off the field and not kept: the times themselves are kept, `THEIR_SEEN`, so none is asked twice)
    let walk = |u: &Def, from: &Vec3, to: &Vec3| walk_s_read(b, g, u, from, to);
    let kept = places(b, com, mex, extract);
    let (items, rate) = (&kept.0, kept.1);
    let worth = |t: f32| -> f32 {
        if rate > 0.0 {
            ((-rate * t).exp() - (-rate * h).exp()) / rate
        } else {
            (h - t).max(0.0)
        }
    };
    let net = |i: usize, t: f32| items[i].1 * worth(t) - items[i].3 * (-rate * t).exp();
    let mut fight = vec![f32::INFINITY; items.len()];
    let t = // their side holds a place when their commander's route reaches it, or their first constructor does: one commander
    // walks one route. Timed from their start straight to each place on its own, their commander stood at every place
    // at once (rs222: from (218,1088) `them(32,1952)@26 them(1096,632)@29 them(1096,1272)@26 them(1976,1272)@49
    // them(1544,1064)@39`), so every contested place read as theirs and our corner start won. Their route takes next the
    // place that earns the most per second of walk and build (how we read a player who has not yet shown their plan)
    match (from, other) {
        (Some(q), _) => {
            let mut t = vec![f32::INFINITY; items.len()];
            let (route, lab) = com_route(b, g, items, &net, their, q, h);
            // their commander holds what it builds before its lab; after it, it stays at home as the winners' do (see
            // `value_why`'s `lim`) and their constructors take the rest
            for &(i, ti) in &route {
                if ti <= lab {
                    t[i] = ti;
                }
            }
            // their first fighter at each place: out of the lab at its build time, then its walk over the ground
            let ways = fighter_ways(b, their, |_| lab);
            for (k, it) in items.iter().enumerate() {
                fight[k] = first_fighter(&ways, |d| b.walk_len(d, q, it.0));
            }
            // their constructors stand from when their commander has built the lab after its first places; their lab
            // keeps making them (BARb's and the winners' labs make 2-3 before the army), so a place is theirs by the
            // first constructor's straight walk to it from the start, as if one went to each. Walked as one route, every
            // place off it read as never theirs: each deadline went to the horizon and the route search grew to all 72
            // places of the map, ~1 s a candidate (sim, v1a22 tape, 2026-12-09)
            // (their constructors as ours: `fleet_times`, from their start after their commander's opening)
            if let Some((ct, every, u)) = first_con_of(b, their).map(|(_, c, u)| (lab + c, c, u)) {
                let w0: Vec<f32> = items
                    .iter()
                    .map(|it| { let _t = super::econ::TimeOnDrop::new(b, "start.their_con"); walk(u, &q, &it.0) })
                    .collect();
                // (the places their commander builds before the lab are its; the rest of its route is no claim: it walked to
                // 77 of the map's 80 places by the horizon, and those skipped left their constructors three)
                let skip: Vec<bool> = t.iter().map(|x| x.is_finite()).collect();
                let f = fleet_times(b, u, items, &w0, ct, every, &skip, h);
                for (ti, fi) in t.iter_mut().zip(f) {
                    *ti = ti.min(fi);
                }
            }
            t
        }
        // their start not yet reasoned (reasoning it, from their box): the fastest box point for each place (`box_walks`),
        // and their fighters and constructors as from a known start (`Some(q)` above), each from the box's nearest point
        // to the place, out of a lab the commander builds alone at once: the soonest any start of the box has them
        // there, as the commander's walk is read. With the commander alone, every place their commander did not walk to
        // first read as ours for the horizon: the owner's 7v7 on All That Glitters weighed ~190 places a route and 35 s
        // before frame 0 (g7v7a replayed: `start_route=33460/690`), where from a known start it weighs under 40
        (None, Some(r)) => {
            let nearest = |p: &Vec3| Vec3::new(p.x.clamp(r.x0, r.x1), 0.0, p.z.clamp(r.z0, r.z1));
            if let Some((lab, every, u)) = first_con_of(b, their) {
                let ways = fighter_ways(b, their, |l| l.build_time / their.build_speed.max(f32::EPSILON));
                for (k, it) in items.iter().enumerate() {
                    fight[k] = first_fighter(&ways, |d| b.walk_len(d, nearest(&it.0), it.0));
                }
                let w0: Vec<f32> = items.iter().map(|it| place_walk(b, u, &nearest(&it.0), &it.0)).collect();
                let cons = fleet_times(b, u, items, &w0, lab + every, every, &vec![false; items.len()], h);
                let pts: Vec<Vec3> = grid(r, their.build_distance)
                    .iter()
                    .map(|q| Vec3::new(q.x, g.elevation(q.x, q.z), q.z))
                    .collect();
                let walked = box_walks(b, g, their, &pts, items, h, &walk);
                walked.into_iter().zip(cons).map(|(a, c)| a.min(c)).collect()
            } else {
                let pts: Vec<Vec3> = grid(r, their.build_distance)
                    .iter()
                    .map(|q| Vec3::new(q.x, g.elevation(q.x, q.z), q.z))
                    .collect();
                box_walks(b, g, their, &pts, items, h, &walk)
            }
        }
        (None, None) => vec![f32::INFINITY; items.len()],
    };
    spent(b, "start_their", t_their);
    (t, fight)
}

/// Each place's soonest by their commander from the box points `pts`: the fastest box point for each place. A place
/// their side can't build before the horizon even at its least walk (`least_s`) counts as never (as `lim` and `left_to`
/// read it: past `h` is the same as never)
/// One search outward from the whole box (`flood_from`) says which box point walks to each place soonest, and only that
/// point and the nearest along the straight line are walked (`soonest_of`). Every other point was still read, by its
/// line over the ground, to prove none a little nearer: without those reads the start's guess on Mariposa Island went
/// from 47.6 s to 37.1 s (597 candidates, runs/attacks/tacnuke_b replayed), so they were not most of it
fn box_walks(b: &Brain, g: &Game, their: &Def, pts: &[Vec3], items: &[Item], h: f32, walk: &dyn Fn(&Def, &Vec3, &Vec3) -> f32) -> Vec<f32> {
    {
        {
            let build_s = |it: &Item| it.2 / their.build_speed.max(f32::EPSILON);
            // (the field to each place their commander can build at before the horizon: the same its walks are read off)
            let in_time = |it: &Item| pts.iter().any(|q| least_s(their, q, &it.0) + build_s(it) < h);
            let fields: Vec<_> = items
                .iter()
                .map(|it| {
                    let ground = their.path_type >= 0 && ground_of(b, g).knows(their.path_type) && in_time(it);
                    ground.then(|| walk_field(b, g, their.path_type, it.0)).flatten()
                })
                .collect();
            let (w, hh) = (ground_of(b, g).w, ground_of(b, g).h);
            let flood = fields.iter().flatten().next().map(|(co, _)| {
                let _t = super::econ::TimeOnDrop::new(b, "start.flood");
                let parts: std::collections::BTreeSet<u32> = fields.iter().flatten().flat_map(|(_, f)| co.parts_of(f)).collect();
                (co.clone(), co.flood_from(w, hh, pts, &parts.into_iter().collect::<Vec<_>>()))
            });
            items
                .iter()
                .zip(&fields)
                .map(|(it, f)| {
                    let mut near: Vec<(f32, usize)> =
                        pts.iter().enumerate().map(|(k, q)| (least_s(their, q, &it.0), k)).collect();
                    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                    if near.first().is_none_or(|n| n.0 + build_s(it) >= h) {
                        return f32::INFINITY;
                    }
                    // the box point the search outward walks there from
                    let least = flood.as_ref().zip(f.as_ref()).and_then(|((co, fl), (_, f))| co.least_to(fl, f, it.0)).map(|(_, k)| k as usize);
                    let read = |k: usize| {
                        let _t = super::econ::TimeOnDrop::new(b, "start.box");
                        walk(their, &pts[k], &it.0)
                    };
                    let best = soonest_of(&near, least, read);
                    best + build_s(it)
                })
                .collect()
        }
    }
}

/// The soonest walk to a place from the box points: `near` is each point's least possible walk and its number, nearest
/// first; `least` the point the search outward from the box says walks there soonest; `walk` one point's walk. With the
/// search's word, its point and the nearest along the straight line are walked, no other. With no search (a commander
/// whose ground isn't known), the points are walked nearest first till the next one's least can't beat the best found
fn soonest_of(near: &[(f32, usize)], least: Option<usize>, walk: impl Fn(usize) -> f32) -> f32 {
    if let Some(k) = least {
        let by_line = near.first().filter(|n| n.1 != k).map_or(f32::INFINITY, |n| walk(n.1));
        return walk(k).min(by_line);
    }
    let mut best = f32::INFINITY;
    for &(lb, k) in near {
        if lb >= best {
            break;
        }
        best = best.min(walk(k));
    }
    best
}

/// Their fighters gathered by how they move: one kind to measure the way with, and when each kind is out of its lab
/// (`up`: when that lab stands) and how fast it goes
type Ways<'a> = Vec<(&'a Def, Vec<(f32, f32)>)>;

/// Every fighter their labs can build, gathered into `Ways`, so that the start's guess walks a way of moving once and not
/// once for each kind that shares it
fn fighter_ways<'a>(b: &'a Brain, their: &Def, up: impl Fn(&Def) -> f32) -> Ways<'a> {
    let mut kinds = Vec::new();
    for l in their.options.iter().filter_map(|&o| b.def(o)).filter(|l| l.factory && l.build_speed > 0.0) {
        for d in l.options.iter().filter_map(|&o| b.def(o)).filter(|d| b.is_fighter(d) && d.speed > 0.0) {
            // a flyer and a kind with no move type both go straight (`walk_len`)
            let way = if d.flies { -1 } else { d.path_type.max(-1) };
            kinds.push((way, d, up(l) + d.build_time / l.build_speed, d.speed));
        }
    }
    by_way(kinds)
}

/// Kinds of one way of moving put together, the first of each standing for the way
fn by_way<D>(kinds: Vec<(i32, D, f32, f32)>) -> Vec<(D, Vec<(f32, f32)>)> {
    let mut ways: std::collections::BTreeMap<i32, (D, Vec<(f32, f32)>)> = Default::default();
    for (way, d, out, speed) in kinds {
        ways.entry(way).or_insert_with(|| (d, Vec::new())).1.push((out, speed));
    }
    ways.into_values().collect()
}

/// When a fighter of theirs could first stand at a place: how far it is, is the way of moving's and not the kind's, so
/// each way is walked once and each kind's time read off it. Walked for every kind of every lab, a start on Mariposa
/// Island asked 296,757 walks, 15 of the 34 s the guess took (runs/attacks/tacnuke_b replayed, 597 candidate starts)
fn first_fighter<D: Copy>(ways: &[(D, Vec<(f32, f32)>)], len: impl Fn(D) -> f32) -> f32 {
    ways.iter().fold(f32::INFINITY, |best, (d, kinds)| {
        let l = len(*d);
        // along: `len`, the walk over the ground its callers pass (`Brain::walk_len`)
        kinds.iter().fold(best, |t, &(out, speed)| t.min(out + l / speed))
    })
}

#[cfg(test)]
mod first_fighter_tests {
    use super::*;

    // forty kinds that move alike are one walk to a place
    #[test]
    fn kinds_that_move_alike_are_walked_once() {
        let walked = std::cell::Cell::new(0);
        let ways = by_way((0..40).map(|k| (3, k, k as f32, 50.0)).collect());
        let t = first_fighter(&ways, |_| {
            walked.set(walked.get() + 1);
            1000.0
        });
        assert_eq!((t, walked.get()), (20.0, 1));
    }

    // the opposite case: each way of moving has its own walk, and a fast kind out later is still first where it is far
    #[test]
    fn each_way_and_each_kind_still_counts() {
        let ways = by_way(vec![(1, 'a', 10.0, 50.0), (1, 'b', 15.0, 100.0), (2, 'c', 0.0, 50.0)]);
        assert_eq!(first_fighter(&ways, |d| if d == 'c' { f32::INFINITY } else { 1000.0 }), 25.0);
        assert_eq!(first_fighter(&ways, |d| if d == 'c' { 100.0 } else { 1000.0 }), 2.0);
    }
}

#[cfg(test)]
mod beside_ally_tests {
    use super::first_else;

    /// v1a160: a place an ally reaches five seconds after us adds five seconds of its income; one only their side would
    /// take, or nobody, adds as much as it did before, also when an ally comes after them
    #[test]
    fn a_place_an_ally_takes_anyway_adds_only_the_seconds_sooner() {
        let inf = f32::INFINITY;
        let adds = |ours: f32, theirs: f32, ally: f32| first_else(theirs, ally, 1700.0) - ours;
        assert_eq!(adds(60.0, 1000.0, 65.0), 5.0);
        assert_eq!(adds(60.0, 1000.0, inf), 940.0);
        assert_eq!(adds(60.0, 1000.0, 1200.0), 940.0);
        assert_eq!(adds(60.0, inf, inf), 1640.0);
    }
}

#[cfg(test)]
mod soonest_tests {
    use super::*;

    // A start box of `n` points, each with a lower bound on its walk, nearest first
    fn box_of(n: usize) -> Vec<(f32, usize)> {
        (0..n).map(|k| (k as f32 * 0.01, k)).collect()
    }

    // The soonest walk out of a box of 597 points is found without walking from every one of them
    #[test]
    fn a_large_box_is_walked_from_two_points() {
        let walked = std::cell::Cell::new(0);
        let t = soonest_of(&box_of(597), Some(300), |k| {
            walked.set(walked.get() + 1);
            if k == 300 { 40.0 } else { 90.0 }
        });
        assert_eq!(t, 40.0);
        assert!(walked.get() <= 2, "{} walks for one place", walked.get());
    }

    // the opposite case: nothing said which point is soonest, so the one behind the nearest is still found
    #[test]
    fn with_no_search_the_soonest_is_still_found() {
        assert_eq!(soonest_of(&box_of(20), None, |k| if k == 13 { 5.0 } else { 90.0 }), 5.0);
    }
}

/// `prefix` + `scope` as a name that lives for the game: made once per pair (bounded by the parts' names)
pub(super) fn by_scope(prefix: &'static str, scope: &'static str) -> &'static str {
    thread_local! {
        static NAMES: std::cell::RefCell<crate::det::HashMap<(&'static str, &'static str), &'static str>> = Default::default();
    }
    NAMES.with(|n| *n.borrow_mut().entry((prefix, scope)).or_insert_with(|| Box::leak(format!("{prefix}{scope}").into_boxed_str())))
}

/// Adds the time from `t` to the start reasoning's part `part` (logged at the start as `[ANV-START] ms`)
fn spent(b: &Brain, part: &'static str, t: std::time::Instant) {
    let mut m = b.job_ms.borrow_mut();
    let e = m.entry(part).or_insert((0.0, 0));
    e.0 += t.elapsed().as_secs_f64() * 1000.0;
    e.1 += 1;
}

/// A place a commander builds at: (position, metal-equivalent per second, build time, value)
pub type Item = (Vec3, f32, f32, f32);

/// The seconds a commander walks to stand in build reach: along the engine's path, not the straight line. Hooked's
/// corner pocket is walled off by a cliff from the top edge down to z~1300 (x~2650-2800, the terrain in
/// runs/replays_deep.db f644ae6a): from the corner, where rs127 started, the middle spot (1976,1272) is 59 s away
/// (`[ANV-PICK] f=405 mex:armmex@1976,1272 t=59`) against 27 s in a straight line, and the winners who start at the
/// pocket's mouth walk straight to the middle in 25 s (f2b2c46a thompha (2458,1473) to (1628,1183) by 0:30)
/// `walk_s` read off the field and not kept (`walk_len_read`), for a part whose results are kept whole
fn walk_s_read(b: &Brain, g: &Game, u: &Def, from: &Vec3, to: &Vec3) -> f32 {
    let l = if u.path_type < 0 { from.d2(to) } else { walk_len_read(b, g, u.path_type, *from, *to, u.build_distance).unwrap_or(f32::INFINITY) };
    // along: `l` is the ground's walk (none: no way), or the line for what flies
    (l - u.build_distance).max(0.0) / u.speed.max(f32::EPSILON)
}

/// The seconds `u` walks from `from` until `to` is within its build reach: the engine's walk (`walk_len`, timed as
/// `walk_s`; straight for a flyer or where no path is given) less the reach, over its speed
fn walk_s(b: &Brain, g: &Game, u: &Def, from: &Vec3, to: &Vec3) -> f32 {
    let l = if u.path_type < 0 {
        from.d2(to)
    } else {
        { let _t = super::econ::TimeOnDrop::new(b, "walk_s"); walk_len(b, g, u.path_type, *from, *to, u.build_distance) }
            .unwrap_or(f32::INFINITY)
    };
    // along: `l` is the ground's walk (none: no way), or the line for what flies
    (l - u.build_distance).max(0.0) / u.speed.max(f32::EPSILON)
}

/// The seconds `u` walks from the candidate start `c` to each of `items` (`walk_s`), worked out once per builder kind
/// and candidate and kept for the game: the start's searches (ours, then theirs as their best reply, then ours again
/// against it) read the same candidate's walks, and its bound and its route read each place's. Asked pair by pair, the
/// start walked 287,877 times on v1a02 (Comet Catcher, 476 candidates, ~80 places each: `start.leg0` 167,881, `start.con`
/// 110,271), the same pairs two and three times over; the places a candidate weighs are a fact of the candidate (the map's
/// spots and the water nearest it), so the walks are made at once from the fields to the places (`walk_len_in`)
fn walks_from(b: &Brain, g: &Game, u: &Def, c: &Vec3, items: &[Item]) -> std::rc::Rc<Vec<f32>> {
    let key = (u.id, c.x as i32, c.z as i32, items.len() as i32);
    if let Some(v) = b.start_walks.peek(&key) {
        return v;
    }
    let _t = super::econ::TimeOnDrop::new(b, "start.walks");
    let v: Vec<f32> = items
        .iter()
        .map(|it| {
            if u.path_type < 0 || !ground_of(b, g).knows(u.path_type) {
                return b.walk_secs(u, *c, it.0, u.build_distance, u.speed);
            }
            let l = walk_len_in(b, g, u.path_type, *c, it.0, u.build_distance).unwrap_or(f32::INFINITY);
            // along: `l` is the ground's walk from the field (none: no way)
            (l - u.build_distance).max(0.0) / u.speed.max(f32::EPSILON)
        })
        .collect();
    let v = std::rc::Rc::new(v);
    b.start_walks.put(key, v.clone());
    v
}

/// The ground model, made once from the slope map and the heightmap read once
pub(super) fn ground_of<'a>(b: &'a Brain, g: &Game) -> &'a super::ground::Ground {
    use super::ground::{Ground, Mover};
    b.ground.get_or_init(|| {
        // the water depth per heightmap square (8 elmos) at its middle, from the heightmap read once (`elevation`)
        let (w, h) = (2 * b.slope_w,
            (2 * b.slope.len()).checked_div(b.slope_w).unwrap_or(0)
        );
        let heights: Vec<f32> =
            (0..w * h).map(|i| g.elevation((i % w) as f32 * 8.0 + 4.0, (i / w) as f32 * 8.0 + 4.0)).collect();
        // the deepest water on the map: no mover meets a depth past it
        let deepest = heights.iter().fold(0.0f32, |a, h| a.max(-h));
        let mut movers: crate::det::HashMap<i32, Mover> = Default::default();
        for d in b.defs.all.iter().filter(|d| d.path_type >= 0) {
            movers.entry(d.path_type).or_insert_with(|| Mover {
                max_slope: d.max_slope,
                max_depth: d.max_depth,
                min_water: d.min_water,
                slope_mod: d.slope_mod,
                class: d.speed_class,
                // the engine's depth modifier (`MoveDef::GetDepthMod`, a height: water k deep is -k) at each whole elmo
                // down to the shallower of its depth and the map's deepest, once per move type (a floater: none)
                depth_mod: if d.max_depth.is_finite() {
                    (0..=d.max_depth.min(deepest).max(0.0).ceil() as i32)
                        .map(|k| g.depth_mod(d.id, 0.0 - k as f32))
                        .collect()
                } else {
                    Vec::new()
                },
                reach: Mover::reach_of(d.move_xsize),
            });
        }
        // the terrain types' speed for each move class in use, and the water's damage: read once, with the ground
        let mut terrain: crate::det::HashMap<i32, Vec<f32>> = Default::default();
        for m in movers.values() {
            if m.class >= 0 && !terrain.contains_key(&m.class) {
                terrain.insert(m.class, g.speed_mod_map(m.class));
            }
        }
        let mut gr = Ground::new(b.slope.clone(), b.slope_w, &heights, movers);
        gr.set_terrain(terrain, g.water_damage());
        gr
    })
}

/// Why the game would refuse a start at `c`, as BAR's start gadget decides (`game_initial_spawn.lua`
/// `AllowStartPosition`): within a square of the box edge, within `tooCloseToSpawn` of a start already placed (the game
/// rules param), ground the commander can't stand on, or a blocking feature under its footprint. A refused start is
/// placed by the game's guesser instead: rs278, team 0 sent (5148,7345) and was put at (2308,11647), the back corner
/// behind its seven allies; teams 1 and 6 sent starts 145 and 290 from an ally's and went to (4795,10868), (2400,8014).
/// None: allowed
fn refused(b: &Brain, g: &mut Game, rect: Rect, com: &Def, allies: &[Vec3], close: f32, c: Vec3) -> Option<String> {
    if c.x <= rect.x0 + 1.0 || c.x >= rect.x1 - 1.0 || c.z <= rect.z0 + 1.0 || c.z >= rect.z1 - 1.0 {
        return Some("edge".into());
    }
    if let Some(a) = allies.iter().find(|a| a.d2(&c) <= close) {
        return Some(format!("ally({:.0},{:.0})", a.x, a.z));
    }
    // the gadget asks a move to the point and a step each way from it (`isFootingUntraversable`: `TestMoveOrder`, not
    // centre-only), and the engine tests every heightmap square of the move type's footprint, `xsize/2` each side of the
    // point's square (`MoveDef::TestMoveSquareRange`): the commander's is footprint 3, ±24-31 elmos, wider than the unit's
    // own ±16. The square under the point alone passed starts the game refused: rs279's fifth AI sent (1667.5,9519.5), a
    // 0.261 square beside a 0.852 one (`ground_check --at 1668,9520`; the commander climbs 0.412), and the game put it at
    // (2688,7957). A tape without the footprint answers 0: the unit's own is taken
    let half = com.xsize.max(1) as f32 * 4.0;
    if com.path_type >= 0 {
        let ground = ground_of(b, g);
        let hs = 8.0; // a heightmap square, elmos (engine fact, SQUARE_SIZE)
        let xh = if com.move_xsize > 0 { com.move_xsize / 2 } else { (half / hs) as i32 };
        let (xm, zm) = ((c.x / hs) as i32, (c.z / hs) as i32);
        for i in xm - xh..=xm + xh {
            for j in zm - xh..=zm + xh {
                let p = Vec3::new((i as f32 + 0.5) * hs, 0.0, (j as f32 + 0.5) * hs);
                if ground.stands_at(com.path_type, p) == Some(false) {
                    return Some(format!("ground({:.0},{:.0})", p.x, p.z));
                }
            }
        }
    }
    for f in g.features_in(c, half * std::f32::consts::SQRT_2, |_| true) {
        let Some(x) = g.feature_facts(f) else { continue };
        if (x.pos.x - c.x).abs() <= half && (x.pos.z - c.z).abs() <= half && g.feature_def_blocking(x.def) {
            return Some(format!("feature#{f}"));
        }
    }
    None
}

/// The walk from `from` to within `goal` of `to` for move type `pt` (elmos), over the ground read once (`ground::Coarse`):
/// the start's reasoning weighs every place from every candidate, 922,814 walks for one AI on Supreme Isthmus 8v8, each
/// an engine question of ~0.5 ms: ~8 min before frame 0 (rs277). Over the pieces all of them took 4.6 s, the median 2.4%
/// under the engine's own estimate, 76% within 10% of it (`ground_check --coarse --block 16`, rs277 tape; its worst walks
/// cross a ledge the engine's estimator walks over and the 16-elmo ground too). `None`: no way
pub(super) fn walk_len(b: &Brain, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Option<f32> {
    if !ground_of(b, g).knows(pt) {
        return b.path_len(g, pt, from, to, goal);
    }
    // a walk over the ground read once is a fact of the map (the model has no buildings): kept while in use, as a player
    // remembers how far things are. Read afresh at each look, the lab's constructor pick walked from the same lab sites to
    // the same spots on every spot news (v1a02 replayed, 18:00-19:00: `walk_len=37317`, `walk_len@cv.full=15041`)
    let key = (ground_of(b, g).canon(pt), from.x as i32, from.z as i32, to.x as i32, to.z as i32, goal as i32);
    if let Some(l) = b.kept(&b.ground_walks, &key) {
        return l;
    }
    let t_len = std::time::Instant::now();
    let l = walk_len_in(b, g, pt, from, to, goal);
    spent(b, "walk_len", t_len);
    // and under the part that asked (`walk_len@cv.full`): a walk count names the decision walking, once per part name
    spent(b, by_scope("walk_len@", crate::tape::scope()), t_len);
    b.ground_walks.put(key, l);
    l
}

/// The walks to those of `spots` a kind gets to (`map_reach`): both whether its start is joined to the spot (`gets`) and how
/// long the way is (`walk`) are asked, as the walk alone finds a way from the nearest ground that leads there, over the
/// cliff or the sea between (v1a84: 24 of 24 spots read as reached from a plateau joined to 3)
pub(super) fn reached(spots: impl Iterator<Item = Vec3>, gets: impl Fn(Vec3) -> bool, walk: impl Fn(Vec3) -> Option<f32>) -> Vec<f32> {
    spots.filter(|&p| gets(p)).filter_map(walk).collect()
}

/// The share of the map's metal spots a kind gets its guns to from its side's start (`gets_at`): 1 for what
/// flies. Of the ground read once and kept, so its price asks nothing (`Brain::force_value_t`)
pub(super) fn map_share(b: &Brain, d: &Def, theirs: bool) -> f32 {
    if d.flies || d.path_type < 0 || b.spots.is_empty() || b.ground.get().is_none() {
        return 1.0;
    }
    let home = if theirs { b.enemy_home } else { b.home };
    let key = (d.id, theirs, home.x as i32, home.z as i32);
    b.map_share.peek(&key).unwrap_or_else(|| {
        let n = b.spots.iter().filter(|s| gets_at(b, d.path_type, home, s.pos, d.range_ground)).count();
        let v = n as f32 / b.spots.len() as f32;
        b.map_share.put(key, v);
        v
    })
}

/// How far this map is for a unit kind of ours, or of `theirs`: the mean seconds `d` takes from its side's start to the
/// map's metal spots over the ground read once (its climb limit and its terrain's pace, `ground::speed_mod`), and the
/// share of the spots it gets within its weapon's range of at all (`Coarse::gets_at`: a start shut in by cliffs reaches
/// what stands on its plateau; the walk's length alone read 24 of 24 spots on AcidicQuarry where bots and vehicles had 3,
/// and v1a84 made ground fighters that never left the start). Theirs start from their home: our plateau shuts them out
/// of our spots, not into them.
/// The fights of a 1v1 are for the spots (raids on extractors, holding them): a kind that takes long to cross the map is
/// at fewer of them for its metal, one that can't climb to some is at none of those. A fact of the map and the kind, worked
/// out once for each start of theirs we come to know: one field to the start per move type, every spot read from it
pub fn map_reach(b: &Brain, g: &Game, d: &Def, theirs: bool) -> (f32, f32) {
    let home = if theirs { b.enemy_home } else { b.home };
    let key = (d.id, theirs, home.x as i32, home.z as i32);
    if let Some(v) = b.map_reach.peek(&key) {
        return v;
    }
    let n = b.spots.len();
    let v = if n == 0 || d.speed <= 0.0 {
        (0.0, 1.0)
    } else {
        let walk = |p: Vec3| -> Option<f32> {
            if d.path_type < 0 || !ground_of(b, g).knows(d.path_type) {
                Some(p.d2(&home))
            } else {
                walk_len_in(b, g, d.path_type, p, home, 0.0)
            }
        };
        let lens = reached(b.spots.iter().map(|s| s.pos), |p| gets_at(b, d.path_type, home, p, d.range_ground), walk);
        // along: `lens` are the ground's walks from the field
        let secs = lens.iter().sum::<f32>() / lens.len().max(1) as f32 / d.speed;
        (secs, map_share(b, d, theirs))
    };
    // against the straight line at full speed: what the ground (climb, terrain) adds for this kind
    // along: the line only to log what the ground adds over it, timing nothing
    let line = b.spots.iter().map(|s| s.pos.d2(&home)).sum::<f32>() / n.max(1) as f32 / d.speed.max(f32::EPSILON);
    g.log(&format!(
        "[ANV-MAPREACH] {} theirs={theirs} speed={:.0} climb={:.3} spots={n} reached={:.2} secs={:.1} line={line:.1} ground={}",
        d.name,
        d.speed,
        d.max_slope,
        v.1,
        v.0,
        d.path_type >= 0 && ground_of(b, g).knows(d.path_type)
    ));
    b.map_reach.put(key, v);
    v
}

/// `walk_len` read off the field to `to` and not kept: for a part that walks many places to one (a lab's reclaim, every
/// rock to its site), each a read of the field (~0.24 us) that a kept walk a rock would only grow the cache by. Where the
/// ground doesn't know the move type, the engine's walk (`walk_len`)
pub(super) fn walk_len_read(b: &Brain, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Option<f32> {
    if !ground_of(b, g).knows(pt) {
        return walk_len(b, g, pt, from, to, goal);
    }
    walk_len_in(b, g, pt, from, to, goal)
}

/// The walk's length for move type `pt` from `from` to within `goal` of `to`, read off the ground model's field to
/// `to` (`walk_field`), never shorter than the straight line; `None` when the field has no way
fn walk_len_in(b: &Brain, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Option<f32> {
    let l = walk_len_on(b, ground_of(b, g), pt, from, to)?;
    Some((l - goal).max(from.d2(&to)))
}

/// The walk's course from `from` to within `goal` of `to` for move type `pt`, over the same pieces and field as its
/// length (`walk_len`): the engine's waypoints were asked for each builder's trip to weigh the way (`com_risk`,
/// `route_fire`), 2-5 a frame for 15-20 frames of each late pick, each an engine walk (rs275 replayed, 27:47, `walk`
/// looks at f=50011-50029). Cut where the walk comes within `goal` of `to`, as the engine's path stops. `None`: no way,
/// or a move type the ground doesn't know
pub(super) fn walk_way(b: &Brain, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Option<Vec<Vec3>> {
    if !ground_of(b, g).knows(pt) {
        return None;
    }
    let (co, f, end) = walk_field_to(b, ground_of(b, g), pt, from, to)?;
    let (w, h) = (ground_of(b, g).w, ground_of(b, g).h);
    let t_way = std::time::Instant::now();
    let mut r = co.route(w, h, &f, from, end)?;
    if end.d2(&to) > 0.0 {
        r.push(to);
    }
    let r = super::ground::cut_at(r, to, goal);
    spent(b, "walk_way", t_way);
    Some(r)
}

/// `walk_way` read off the field kept at its start `from` when none is kept at its end: the course from `to` back, turned
/// round (the ground's steps go both ways), then cut where it comes within `goal` of `to`. A part walking from one place
/// to many (the commander's reclaim pick pricing its walk to every tree) made a field at every end: 1,732 courses in one
/// 222 ms frame (v1a29 replayed, f=8762, `walk_way`/`walk_field` under `reclaim.weigh`)
pub(super) fn walk_way_back(b: &Brain, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Option<Vec<Vec3>> {
    if !ground_of(b, g).knows(pt) {
        return None;
    }
    let (co, f, end) = walk_field_to(b, ground_of(b, g), pt, to, from)?;
    let (w, h) = (ground_of(b, g).w, ground_of(b, g).h);
    let t_way = std::time::Instant::now();
    let mut r = co.route(w, h, &f, to, end)?;
    r.reverse();
    // it begins where the walker stands, as the course from `from` does
    if let Some(p) = r.first_mut() {
        *p = from;
    }
    if r.last().is_none_or(|l| l.d2(&to) > f32::EPSILON) {
        r.push(to);
    }
    let r = super::ground::cut_at(r, to, goal);
    spent(b, "walk_way", t_way);
    Some(r)
}

/// Every move type's pieces, before frame 0: the ground is a fact of the map, and built at the first walk of a mover in
/// the game, each took a frame past 33 ms (rs275 replayed: `walk_pieces` 36, 37 and 31 ms at the first scout walks of
/// 3:00, 4:00 and 10:00, `perf_check`)
fn pieces_ahead(b: &Brain, g: &Game, start: Vec3) {
    let t = std::time::Instant::now();
    // only what can walk in this game: the units our commander's tree and theirs can make. Every def's move type was
    // read, 26 of them, and a field from each of 15 builder move types to each of 152 spots, 1520 fields before frame 0
    // (self06 `[ANV-START] fields to 152 spots for 15 builder move types: 1520 in 1811 ms`): the other faction's,
    // ships' and hovers' ground on a map where nobody makes them, read as a player never would (querytardation, CLAUDE.md)
    // (every faction we may be given, where ours is not drawn yet: `commanders_to_weigh`)
    let ours: Vec<i32> = b.our_coms.iter().flat_map(|&c| tree(b, c)).collect();
    let theirs = tree(b, b.their_com);
    let mut pts: Vec<i32> = ours.iter().chain(&theirs).filter_map(|&i| b.def(i)).map(|d| d.path_type).filter(|&p| p >= 0).map(|p| ground_of(b, g).canon(p)).collect();
    pts.sort_unstable();
    pts.dedup();
    let mut made = 0;
    for pt in pts {
        if b.coarse.has(&pt) || !ground_of(b, g).knows(pt) {
            continue;
        }
        let c = ground_of(b, g).coarse(pt, 2 * super::ground::BLOCK).map(std::rc::Rc::new);
        b.coarse.put(pt, c);
        made += 1;
    }
    g.log(&format!("[ANV-START] ground pieces for {made} move types in {:.0} ms", t.elapsed().as_secs_f64() * 1e3));
    // and every builder's field to every spot: the spots are a fact of the map, and a lab weighing a new constructor walks
    // to each of them; made at its first look, 8 fields came on one frame of 30 ms (rs275 replayed 21:48, f=39251:
    // `walk_field=30/8` within `cv.full`, 3.75 ms a field against 0.25 at the mean)
    let t = std::time::Instant::now();
    // our builders only: the fields are a lab of ours weighing a constructor of its own to each spot
    let mut pts: Vec<i32> = ours.iter().filter_map(|&i| b.def(i)).filter(|d| d.builder && d.speed > 0.0).map(|d| d.path_type).filter(|&p| p >= 0).map(|p| ground_of(b, g).canon(p)).collect();
    pts.sort_unstable();
    pts.dedup();
    let spots: Vec<Vec3> = b.spots.iter().map(|s| s.pos).collect();
    let mut fields = 0;
    for &pt in &pts {
        for &to in &spots {
            if walk_field(b, g, pt, to).is_some() {
                fields += 1;
            }
        }
    }
    // and the commander's to where its extractor stands on each spot from the start: the patch's edge nearest it
    // (`mex_stand`), 80-93 elmos off the middle on Comet Catcher, a fact of the map, the footprint and the start chosen
    // above. Left to the first look, 80 fields were made on frame 1 (v1a42, live and replayed: `walk_field=7/91`
    // ms/fields under `mex.walk`, a frame of 31-41 ms). Read off the fields to the middles instead, the near walks
    // came out a piece of ground apart and the opening moved (in memory: the first extractor at 800,2432 for the
    // one at 1024,2416, the lab 12 s later)
    let mut stands = 0;
    if let Some(com) = b.def(b.our_com).filter(|d| d.path_type >= 0) {
        for d in com.options.iter().filter_map(|&o| b.def(o)).filter(|d| d.is_mex()) {
            for s in &b.spots {
                if let Some((x, z)) = b.mex_stand(g, s, d, start) {
                    if walk_field(b, g, com.path_type, Vec3::new(x, s.pos.y, z)).is_some() {
                        stands += 1;
                    }
                }
            }
        }
    }
    g.log(&format!(
        "[ANV-START] fields to {} spots for {} builder move types: {fields}, to the commander's stands: {stands}, in {:.0} ms",
        spots.len(),
        pts.len(),
        t.elapsed().as_secs_f64() * 1e3
    ));
}

/// Every def `root` can make, itself and through what it makes (unit facts: each def's build options), once each
fn tree(b: &Brain, root: i32) -> Vec<i32> {
    let mut seen = vec![root];
    let mut i = 0;
    while i < seen.len() {
        if let Some(d) = b.def(seen[i]) {
            for &o in &d.options {
                if !seen.contains(&o) {
                    seen.push(o);
                }
            }
        }
        i += 1;
    }
    seen
}

/// The walks from `home` to each of `ends` that come within `cover` of none of the places `held` (`Coarse::way_round`), as
/// (which end, the course): what a line of those places leaves open. One search from `home` serves every end
pub fn ways_round(b: &Brain, g: &Game, pt: i32, home: Vec3, ends: &[Vec3], held: &[Vec3], cover: f32) -> Vec<(usize, Vec<Vec3>)> {
    let Some((co, _)) = walk_field(b, g, pt, home) else {
        return Vec::new();
    };
    let (w, h) = (ground_of(b, g).w, ground_of(b, g).h);
    let t = std::time::Instant::now();
    // only whether a place is crossed is read, so each counts the same
    let shut: Vec<(Vec3, f32, f32)> = held.iter().map(|&p| (p, cover, 1.0)).collect();
    let f = co.clear_field(w, h, home, &co.fire(&shut));
    spent(b, "ways_round", t);
    b.asked("ways_round", t.elapsed().as_secs_f64() * 1000.0);
    let Some(f) = f else {
        return Vec::new();
    };
    ends.iter().enumerate().filter_map(|(i, &e)| co.way_round(w, h, &f, home, e).map(|r| (i, r))).collect()
}

/// The walk from `from` to `to` that takes the least fire of their towers (place, reach, dps; `key` names the set), and
/// of those the shortest (`Coarse::clear_field`): the way round a defence, where the shortest walk goes through it. The
/// fire by piece is made once a set of towers, the field once a target and set; both are read again until a tower is
/// seen or dies. `made` is set when a field was searched for this call
pub fn clear_way(
    b: &Brain,
    g: &Game,
    pt: i32,
    from: Vec3,
    to: Vec3,
    goal: f32,
    towers: &[(Vec3, f32, f32)],
    key: u64,
    made: &mut bool,
) -> Option<Vec<Vec3>> {
    let (co, _) = walk_field(b, g, pt, to)?;
    let ground = ground_of(b, g);
    let pt = ground.canon(pt);
    let (w, h) = (ground.w, ground.h);
    let (prev, _) = b.army_ticks.get();
    // one field a piece of ground the target stands on: a unit of theirs walking made a field a step (v1a04 replayed,
    // 40:00: `clear_field` 2,259 a game minute)
    let side = (2 * super::ground::BLOCK) as f32 * super::ground::SQ;
    let k = (pt, (to.x / side) as i32, (to.z / side) as i32, key);
    let kept = {
        let mut c = b.clear_fields.borrow_mut();
        c.retain(|_, v| v.1 >= prev);
        c.get_mut(&k).map(|v| {
            v.1 = g.frame;
            v.0.clone()
        })
    };
    let f = match kept {
        Some(f) => f,
        None => {
            let fire = {
                let have = b.clear_fire.borrow().as_ref().filter(|x| x.0 == pt && x.1 == key).map(|x| x.2.clone());
                have.unwrap_or_else(|| {
                    let v = std::rc::Rc::new(co.fire(towers));
                    *b.clear_fire.borrow_mut() = Some((pt, key, v.clone()));
                    v
                })
            };
            let t = std::time::Instant::now();
            let f = co.clear_field(w, h, to, &fire).map(std::rc::Rc::new);
            spent(b, "clear_field", t);
            *made = true;
            b.clear_fields.borrow_mut().insert(k, (f.clone(), g.frame));
            f
        }
    }?;
    co.clear_route(w, h, &f, from, to).map(|r| super::ground::cut_at(r, to, goal))
}

/// The pieces of move type `pt` and the field over them to `to`: read once and kept (`walk_len`)
fn walk_field(
    b: &Brain,
    g: &Game,
    pt: i32,
    to: Vec3,
) -> Option<(std::rc::Rc<super::ground::Coarse>, std::rc::Rc<(Vec<u32>, Vec<f32>)>)> {
    walk_field_on(b, ground_of(b, g), pt, to)
}

/// `walk_field` on the ground already read (no game at hand)
fn walk_field_on(
    b: &Brain,
    ground: &super::ground::Ground,
    pt: i32,
    to: Vec3,
) -> Option<(std::rc::Rc<super::ground::Coarse>, std::rc::Rc<(Vec<u32>, Vec<f32>)>)> {
    let pt = ground.canon(pt);
    let co = pieces_of(b, ground, pt)?;
    let (w, h) = (ground.w, ground.h);
    // the field to the walk's end (the pieces' steps go both ways: the walk to `to` is the walk from it), kept for the
    // update. The start's walks end at its places (the map's spots and Tidal stands, 171 on Supreme Isthmus) from every
    // candidate and box point: rooted at the walk's start, a field was made for each of the 1,322 candidates and each box
    // point (rs277 replayed: `start_bound=22841`, `start_their=36888` ms). Bounded by the update's walk ends
    // Kept across updates while in use (`Forget::Unused`): the builders walk to the same spots and sites update after
    // update (a field a walk end, ~0.25 ms each: rs275's 854,250 engine walks ended at 7,117, `ground_check --coarse
    // --block 16`).
    let key = (pt, field_key(&co, w, h, to));
    // a field to a spot is kept for good: the spots are a fact of the map (bounded by it: 171 places on Supreme Isthmus,
    // ~2.5 MB of fields) and the lab's constructor pick walks to every one of them at each look; let go between its
    // looks, 1,298 fields a minute were made again (rs275 replayed, 12:00: `walk_field@cv.full=734/1298` ms/fields)
    b.coarse_fields
        .turn_keeping(b.stamp_of(b.coarse_fields.forget), || {
            let spot_sq: crate::det::HashSet<u32> = b.spots.iter().map(|s| field_key(&co, w, h, s.pos)).collect();
            move |k: &(i32, u32)| for_good(k.1) || spot_sq.contains(&k.1)
        });
    let f = match b.coarse_fields.peek(&key) {
            Some(f) => f,
        None => {
                // a walk end no piece stands near is kept as none as well: its search went over the whole map
                let t_field = std::time::Instant::now();
                // a spot's field is the process's, made once for every AI on this ground (`CoarseCore::spot_field`)
                let at_spot = b.spots.iter().any(|s| s.pos.x == to.x && s.pos.z == to.z);
                let f = if at_spot { co.spot_field(w, h, to) } else { co.field(w, h, to).map(std::rc::Rc::new) };
                spent(b, "walk_field", t_field);
                b.asked("walk_field", t_field.elapsed().as_secs_f64() * 1000.0);
            b.coarse_fields.put(key, f.clone());
                f
        }
    }?;
    Some((co, f))
}

/// The pieces of the ground for move type `pt` (its canonical type): made once and kept
fn pieces_of(b: &Brain, ground: &super::ground::Ground, pt: i32) -> Option<std::rc::Rc<super::ground::Coarse>> {
    {
        let kept = b.coarse.peek(&pt);
        match kept {
            Some(c) => c,
            None => {
                // blocks of 32 heightmap squares, 16 of the slope map's: measured against the engine's answers no finer block came closer (8: 78% within 10% in 13.5 s, 4: 75%).
                // A move type with no pieces is kept as none too: a fact of the ground, read once
                let t_co = std::time::Instant::now();
                let c = ground.coarse(pt, 2 * super::ground::BLOCK).map(std::rc::Rc::new);
                spent(b, "walk_pieces", t_co);
                b.coarse.put(pt, c.clone());
                c
            }
        }
    }
}

/// Whether a unit of move type `pt` working from `reach` away has a way from `from` to work at `to`
/// (`Coarse::works_at`). A move type the ground doesn't know is left to the walk's own answer
pub(super) fn works_at(b: &Brain, pt: i32, from: Vec3, to: Vec3, reach: f32) -> bool {
    let Some(ground) = b.ground.get().filter(|g| g.knows(pt)) else { return true };
    pieces_of(b, ground, ground.canon(pt)).is_some_and(|c| c.works_at(ground.w, ground.h, from, to, reach))
}

/// Whether a unit of move type `pt` starting at `from` gets within `reach` of `to` (`Coarse::gets_at`). A move type the
/// ground doesn't know is left to the walk's own answer. How near its ground comes to a place is a fact of the map, kept once
/// for every reach: searched again for each weapon's reach whenever a side's forces changed, it was 95 of the 97 s the raids'
/// tours took, a fifth of all our thinking (v1a273 T0 replayed to 45:00)
pub(super) fn gets_at(b: &Brain, pt: i32, from: Vec3, to: Vec3, reach: f32) -> bool {
    let Some(ground) = b.ground.get().filter(|g| g.knows(pt)) else { return true };
    let pt = ground.canon(pt);
    let Some(co) = pieces_of(b, ground, pt) else { return false };
    let Some(part) = co.start_part(ground.w, ground.h, from) else { return false };
    let key = (pt, part, to.x.to_bits(), to.z.to_bits());
    let off = b.kept(&b.ground_off, &key).unwrap_or_else(|| {
        let v = co.part_off(ground.w, ground.h, part, to);
        b.ground_off.put(key, v);
        v
    });
    off <= reach * reach
}

/// The walk's length for move type `pt` between `from` and `to` along the ground read once (no game at hand, no engine
/// question), never shorter than the straight line: `None` where the ground is not read yet or doesn't know the move
/// type, `Some(None)` where it has no way. Its field is rooted by the ground alone (`rooted_at_start`)
pub(super) fn walk_len_now(b: &Brain, pt: i32, from: Vec3, to: Vec3) -> Option<Option<f32>> {
    let ground = b.ground.get()?;
    if !ground.knows(pt) {
        return None;
    }
    let (root, other) = if rooted_at_start(b, pt, from, to) { (from, to) } else { (to, from) };
    walk_len_to(b, pt, other, root)
}

/// Which end a walk's field is made at, for its length and its course alike: the start where only the start lies in one
/// piece (that field is known for good, one by the end's square is let go: `for_good`), else the end. By the ground alone,
/// never by which field happens to be kept: the two ends don't measure a walk quite alike, so rooted at the kept one a walk
/// was 39 s or 42 s by what had been asked before it, and a change that only dropped questions played another game from 38:48
/// (raider #2058 at f=22147, practice game on Pinewood Derby, seed 2)
pub(super) fn rooted_at_start(b: &Brain, pt: i32, from: Vec3, to: Vec3) -> bool {
    let Some(co) = pieces_now(b, pt) else { return false };
    let Some(gr) = b.ground.get() else { return false };
    start_is_root(&co, gr.w, gr.h, from, to)
}

/// `rooted_at_start` on the pieces `co`
fn start_is_root(co: &super::ground::Coarse, w: usize, h: usize, from: Vec3, to: Vec3) -> bool {
    co.field_piece(w, h, to).is_none() && co.field_piece(w, h, from).is_some()
}

/// `walk_len_now` with the field always made at `to`: the two ends' fields don't measure a walk quite alike
/// (`Coarse::length` enters at the nearest piece at one end and ends in a piece at the other), so an answer that is kept
/// (`HomeWalks`) is always the one from `to`
pub(super) fn walk_len_to(b: &Brain, pt: i32, from: Vec3, to: Vec3) -> Option<Option<f32>> {
    let ground = b.ground.get()?;
    if !ground.knows(pt) {
        return None;
    }
    Some(walk_len_on(b, ground, pt, from, to))
}

/// The walk's length over the field to `to`, never shorter than the straight line; the last of it, where `to` is on
/// ground cut off from the walker's, straight from the nearest ground it gets to (`walk_field_to`). `None`: no way
fn walk_len_on(b: &Brain, ground: &super::ground::Ground, pt: i32, from: Vec3, to: Vec3) -> Option<f32> {
    let (co, f, end) = walk_field_to(b, ground, pt, from, to)?;
    co.length(ground.w, ground.h, &f, from, end).map(|l| (l + end.d2(&to)).max(from.d2(&to)))
}

/// The field a walk between `other` and `root` is read off, and the end it is made at: `root`, or where the ground
/// joining the two stops short of it (`Coarse::foot`: a building site on a ledge in a cliff)
fn walk_field_to(
    b: &Brain,
    ground: &super::ground::Ground,
    pt: i32,
    other: Vec3,
    root: Vec3,
) -> Option<(std::rc::Rc<super::ground::Coarse>, std::rc::Rc<(Vec<u32>, Vec<f32>)>, Vec3)> {
    let (co, f) = walk_field_on(b, ground, pt, root)?;
    match co.foot(ground.w, ground.h, &f, other, root) {
        Some(end) => walk_field_on(b, ground, pt, end).map(|(co, f)| (co, f, end)),
        None => Some((co, f, root)),
    }
}

/// The ground in pieces for move type `pt`; `None` where the ground is not read yet or doesn't know the move type
pub(super) fn pieces_now(b: &Brain, pt: i32) -> Option<std::rc::Rc<super::ground::Coarse>> {
    let gr = b.ground.get().filter(|g| g.knows(pt))?;
    pieces_of(b, gr, gr.canon(pt))
}

/// The search from many places at once for move type `pt` (`Coarse::nearest_field`); `None` where the ground is not read
/// yet or doesn't know the move type
pub(super) fn nearest_now(b: &Brain, pt: i32, ends: &[Vec3]) -> Option<super::ground::Nearest> {
    let gr = b.ground.get().filter(|g| g.knows(pt))?;
    Some(pieces_of(b, gr, gr.canon(pt))?.nearest_field(gr.w, gr.h, ends.to_vec()))
}

/// The walk from `from` to the nearest place of `n`, a search `nearest_now` made for the same move type
pub(super) fn to_nearest(b: &Brain, pt: i32, n: &super::ground::Nearest, from: Vec3) -> Option<f32> {
    let gr = b.ground.get()?;
    pieces_of(b, gr, gr.canon(pt))?.to_nearest(gr.w, gr.h, n, from)
}

/// Is the walk to `to` for move type `pt` a lookup (its pieces and its field kept), no work?
pub(super) fn walk_kept(b: &Brain, pt: i32, to: Vec3) -> bool {
    let Some(gr) = b.ground.get() else { return false };
    let pt = gr.canon(pt);
    let Some(Some(co)) = b.coarse.peek_quiet(&pt) else { return false };
    b.coarse_fields.has(&(pt, field_key(&co, gr.w, gr.h, to)))
}

/// Whether a field's key (`field_key`) is a piece's: the ground under a piece doesn't change, so its field is known for the
/// rest of the game, as a player knows the map, and there are no more of them than pieces. Trimmed with the rest, the same
/// ground was searched 18,258 times in v1a80 replayed to 31:11 (owner, 2026-12-22: "you know what the map is"). A key by
/// the square, for an end between pieces, is one of far more and still goes when unused
fn for_good(key: u32) -> bool {
    key & 1 << 31 != 0
}

#[cfg(test)]
mod root_tests {
    use super::super::ground::{Ground, Mover, BLOCK, SQ};
    use super::*;

    /// A walk between a place in one piece and one on a cliff, ended in the pieces round it, is measured from the same end
    /// whichever way it is asked; between two places in pieces it is measured from its end
    #[test]
    fn the_ground_alone_says_which_end_a_walk_is_measured_from() {
        const W: usize = 192;
        let slope = (0..W * W).map(|i| if (90..102).contains(&(i % W)) && i / W < 150 { 1.0 } else { 0.0 }).collect();
        let m = Mover { max_slope: 0.5, max_depth: 20.0, min_water: f32::NEG_INFINITY, slope_mod: 4.0, class: 1, ..Default::default() };
        let g = Ground::new(slope, W, &[], [(1, m)].into_iter().collect());
        let co = g.coarse(1, 2 * BLOCK).expect("the bot's pieces");
        let at = |x: usize, z: usize| Vec3 { x: (x as f32 + 0.5) * SQ, y: 0.0, z: (z as f32 + 0.5) * SQ };
        let (land, far) = (at(20, 20), at(170, 60));
        let cliff = (0..W * W)
            .map(|i| at(i % W, i / W))
            .find(|&p| co.field_piece(g.w, g.h, p).is_none())
            .expect("a square between pieces");
        assert!(co.field_piece(g.w, g.h, land).is_some() && co.field_piece(g.w, g.h, far).is_some());
        assert!(start_is_root(&co, g.w, g.h, land, cliff), "to the cliff: from the land");
        assert!(!start_is_root(&co, g.w, g.h, cliff, land), "from the cliff: from the land too");
        assert!(!start_is_root(&co, g.w, g.h, land, far) && !start_is_root(&co, g.w, g.h, far, land));
    }

    /// The length and the course ask the rule and never which field is kept (what let an earlier question change an answer)
    #[test]
    fn no_kept_field_chooses_the_end() {
        // from the function's name to the brace that closes it, `end` as deep as it stands in its file
        let body = |src: &str, name: &str, end: &str| {
            let src = src.replace('\r', "");
            let s = src.find(name).expect("the function");
            src[s..].split(end).next().unwrap_or("").to_string()
        };
        let len = body(include_str!("start.rs"), "pub(super) fn walk_len_now(", "\n}\n");
        assert!(len.contains("rooted_at_start") && !len.contains("walk_kept"));
        let way = body(include_str!("est/walk.rs"), "pub fn walk_route(", "\n    }\n");
        assert!(way.contains("rooted_at_start") && !way.contains("walk_kept(self, pt, from)"));
    }
}

#[cfg(test)]
mod for_good_tests {
    use super::for_good;
    use crate::brain::memo::{Forget, Memo};

    /// 40 pieces' fields asked once and then left for many passes are all still known; as many squares' fields are not
    #[test]
    fn a_piece_is_learned_once_and_a_square_is_let_go() {
        let m: Memo<(i32, u32), u32> = Memo::new("fields", Forget::Unused);
        for pass in 0..60i64 {
            m.turn_keeping(pass, || |k: &(i32, u32)| for_good(k.1));
            for i in 0..40u32 {
                if pass == 0 {
                    m.put((1, i | 1 << 31), i);
                }
                m.put((1, pass as u32 * 40 + i), i);
            }
        }
        assert!((0..40u32).all(|i| m.has(&(1, i | 1 << 31))), "a piece's field was forgotten");
        assert!(!m.has(&(1, 0)), "a square's field is kept for good");
    }
}

/// What a walk end's field is kept by: the one piece it ends in, where it ends in one (`Coarse::field_piece`: the same
/// field for every end in the piece, the high bit apart from a square), else the end's own square (a ledge or a
/// footprint, ended in the pieces round it each at its own distance)
fn field_key(co: &super::ground::Coarse, w: usize, h: usize, to: Vec3) -> u32 {
    co.field_piece(w, h, to)
        .map_or(((to.z / super::ground::SQ) as u32) << 16 | (to.x / super::ground::SQ) as u32, |q| q | 1 << 31)
}

/// Which of `n` constructors is at a place first, and when: walked in the order they could be there at best, until none
/// left could still be first. With the fighters walked by their way of moving (`first_fighter`), it took the start's
/// guess on Mariposa Island from 37.1 s to 10.8 s; the share of each of the two was not measured
fn first_free(n: usize, least: impl Fn(usize) -> f32, at: impl Fn(usize) -> f32) -> Option<(f32, usize)> {
    let mut near: Vec<(f32, usize)> = (0..n).map(|k| (least(k), k)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut best: Option<(f32, usize)> = None;
    for (lb, k) in near {
        if best.is_some_and(|b| lb > b.0) {
            break;
        }
        let t = at(k);
        if best.is_none_or(|b| t < b.0 || (t == b.0 && k < b.1)) {
            best = Some((t, k));
        }
    }
    best
}

#[cfg(test)]
mod first_free_tests {
    use super::*;

    // a hundred constructors about, one beside the place: the far ones are not walked
    #[test]
    fn those_too_far_to_be_first_are_not_walked() {
        let walked = std::cell::Cell::new(0);
        let b = first_free(100, |k| k as f32 * 10.0, |k| {
            walked.set(walked.get() + 1);
            k as f32 * 10.0 + 15.0
        });
        assert_eq!(b, Some((15.0, 0)));
        assert!(walked.get() <= 2, "{} walked", walked.get());
    }

    // the opposite case: the nearest by the line has the long way round, and the next is there first
    #[test]
    fn the_nearest_by_the_line_need_not_be_first() {
        assert_eq!(first_free(3, |k| [1.0, 2.0, 50.0][k], |k| [90.0, 5.0, 50.0][k]), Some((5.0, 1)));
        assert_eq!(first_free(0, |_| 0.0, |_| 0.0), None);
    }
}

/// When a side's constructors stand on each place: the lab turns them out one after another (the first at `first`, then
/// one each `every` seconds), and each takes one place at a time, the nearest first, as the winners' first constructors
/// claim the spots nearest their base before the far ones. A constructor sets out from the start (`w0`, the walk along
/// the engine's path) and from a place it built walks over the ground to the next (`place_walk`: a read of the place's
/// field, no engine question).
/// One constructor standing at every place at once (a straight walk to each from the start) made the start's value a
/// race of two constructors to dozens of places, decided by seconds: v1a23 `cand (942,2538)` lost 13,000 of value
/// against `(1378,4132)` on fifteen middle places reached 1-47 s apart. `skip`: places another builder takes first.
/// Bounded by the places: a constructor is added only while one is needed and out before the horizon
#[allow(clippy::too_many_arguments)]
fn fleet_times(b: &Brain, u: &Def, items: &[Item], w0: &[f32], first: f32, every: f32, skip: &[bool], h: f32) -> Vec<f32> {
    let n = items.len();
    let build = |i: usize| items[i].2 / u.build_speed.max(f32::EPSILON);
    let mut order: Vec<usize> = (0..n).filter(|&i| !skip[i] && w0[i].is_finite()).collect();
    order.sort_by(|&a, &c| w0[a].total_cmp(&w0[c]).then(a.cmp(&c)));
    // (free at, where: None for the start)
    let mut cons: Vec<(f32, Option<usize>)> = Vec::new();
    let mut t = vec![f32::INFINITY; n];
    for i in order {
        let at = |c: &(f32, Option<usize>)| c.0 + c.1.map_or(w0[i], |j| place_walk(b, u, &items[j].0, &items[i].0)) + build(i);
        // no walk is shorter than the line (`least_s`)
        let least = |c: &(f32, Option<usize>)| c.0 + c.1.map_or(w0[i], |j| least_s(u, &items[j].0, &items[i].0)) + build(i);
        let mut best = first_free(cons.len(), |k| least(&cons[k]), |k| at(&cons[k]));
        let next = first + cons.len() as f32 * every.max(1.0 / super::FPS);
        if next < h && best.is_none_or(|b| at(&(next, None)) < b.0) {
            cons.push((next, None));
            best = Some((at(&(next, None)), cons.len() - 1));
        }
        let Some((ti, k)) = best else { continue };
        if ti < h {
            t[i] = ti;
            cons[k] = (ti, Some(i));
        }
    }
    t
}

/// A lower bound only, never a trip's time: the least seconds `walk_s` can give, the straight line less the reach at each
/// end (the engine's path stops within the goal radius, the walk within the build reach); no walk is shorter. A search
/// prunes by it (what can't be in time even so is not walked) and times what is left on the ground (`place_walk`,
/// `walk_s`). Used as the walk itself between places, the opening's constructors crossed cliffs (owner, 2026-12-15: "i
/// remember you running into cliffs")
fn least_s(u: &Def, from: &Vec3, to: &Vec3) -> f32 {
    // along: a bound below every walk, no trip
    (from.d2(to) - 2.0 * u.build_distance).max(0.0) / u.speed.max(f32::EPSILON)
}

/// The seconds a builder of `u` walks from standing at one place to standing at the next: over the ground its move type
/// walks (`walk_secs`), less the reach at each end as `least_s` counts it. The places are the map's spots and water,
/// whose fields are kept for the game, so a leg is a read
/// Each pair is a fact of the map, kept for the process (`PLACE_WALKS`): the opening's fleet (`fleet_times`) is weighed
/// for every candidate start, and read afresh each pair cost 12.7 s of g8v8b's start (`fleet_times` 3,263 times, 3.9 ms
/// each, the same place pairs each time; perf_check 1:00 over 35,000 calls). Bounded by the places squared
fn place_walk(b: &Brain, u: &Def, from: &Vec3, to: &Vec3) -> f32 {
    let key = (u.id, from.x.to_bits(), from.z.to_bits(), to.x.to_bits(), to.z.to_bits());
    if let Some(v) = PLACE_WALKS.with(|c| c.borrow().get(&key).copied()) {
        return v;
    }
    let v = b.walk_secs(u, *from, *to, 2.0 * u.build_distance, u.speed);
    PLACE_WALKS.with(|c| c.borrow_mut().insert(key, v));
    v
}

/// What a commander `com` builds on the way, and the rate metal grows at (the discount): read from fixed facts (the
/// spots, the Tidal stands, the energy rates and the defs, all set when the AI starts), so made once for each commander
/// kind and kept (`Brain::places_kept`, one entry a kind). Made again for each candidate start it was half the start's
/// time on Supreme Isthmus (26,079 stands put into squares 5,287 times: ~16 of 31 s, rs276 replayed)
fn places(b: &Brain, com: &Def, mex: Option<&Def>, extract: f32) -> std::rc::Rc<(Vec<Item>, f32)> {
    if let Some(p) = b.places_kept.peek(&com.id) {
        return p.clone();
    }
    let p = std::rc::Rc::new(places_of(b, com, mex, extract));
    b.places_kept.put(com.id, p.clone());
    p
}

/// What `places` keeps, worked out: every spot as a place (its metal a second with `mex`, the extractor's build time
/// and value), the water's Tidal stands merged into one place per square the commander builds from one stand, and
/// the rate the metal is discounted at (the payback rate of the energy the commander can build again and again)
fn places_of(b: &Brain, com: &Def, mex: Option<&Def>, extract: f32) -> (Vec<Item>, f32) {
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
    // the water as a player reads it: stands the commander builds from where it stands are one place, not one each. Any two
    // stands in a square of side reach/sqrt(2) are within its build reach of each other, so the commander that walks to
    // one builds every stand of the square without another step: one job of their sum. One place per stand made the
    // start reasoning grow with the sea: Supreme Isthmus has 26,079 Tidal stands (rs276 `[ANV-TIDE]`), and their box
    // was walked from 1,296 points to each, ~34 M path questions before frame 0 (rs276 tape_0, 1.0 M at 9 minutes)
    let reach = com.build_distance.max(f32::EPSILON) / std::f32::consts::SQRT_2;
    for (id, pts) in &b.tide_sites {
        let (Some(d), Some(&e)) = (b.def(*id), b.e_rates.get(id)) else {
            continue;
        };
        let mut sq: std::collections::BTreeMap<(i32, i32), Vec<Vec3>> = Default::default();
        for p in pts {
            sq.entry(((p.x / reach).floor() as i32, (p.z / reach).floor() as i32))
                .or_default()
                .push(*p);
        }
        items.extend(sq.into_values().map(|ps| {
            let k = ps.len() as f32;
            let (mx, mz) = (
                ps.iter().map(|p| p.x).sum::<f32>() / k,
                ps.iter().map(|p| p.z).sum::<f32>() / k,
            );
            // (the stand nearest the square's middle: a place the commander can stand on)
            let at = ps
                .iter()
                .copied()
                .min_by(|a, b| {
                    ((a.x - mx).powi(2) + (a.z - mz).powi(2))
                        .total_cmp(&((b.x - mx).powi(2) + (b.z - mz).powi(2)))
                })
                .unwrap_or(ps[0]);
            (at, k * e / ev0, k * d.build_time, k * d.value(ev0))
        }));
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
) -> (Vec<(usize, f32)>, f32) {
    // the places in reach of the start and the lab first (`opening`), then the walk
    let (out, lab) = opening(b, u, &q, items, net, &|_| h, g.current(g.res_e));
    (walk_route(b, g, items, net, u, q, h, lab, out), lab)
}

/// One builder `u`'s walk from `q`, setting out at `t0` with the places `out` already its (item, when done): it takes
/// next the place that earns the most per second of walk and build, while it pays. The commander's after its opening
/// (`com_route`), and the first constructor's from the lab: one constructor walks one route. Timed from the start
/// straight to each place on its own, the first constructor stood at every place at once (v1a22 `[ANV-START] cand
/// (798,2392) ... con(2992,208)@159 con(1200,288)@131 con(880,608)@111 con(2256,496)@142 ...`), and the start's value
/// was a race of that one constructor against theirs at dozens of places, decided by seconds
#[allow(clippy::too_many_arguments)]
fn walk_route(
    b: &Brain,
    g: &Game,
    items: &[Item],
    net: &dyn Fn(usize, f32) -> f32,
    u: &Def,
    q: Vec3,
    h: f32,
    t0: f32,
    mut out: Vec<(usize, f32)>,
) -> Vec<(usize, f32)> {
    let (mut at, mut clock) = (q, t0);
    let mut from: Option<usize> = None;
    let mut left: Vec<usize> = (0..items.len()).filter(|i| !out.iter().any(|o| o.0 == *i)).collect();
    // the walk between two places: they are the map's spots and Tidal sites, a set the map bounds, so each walk is kept
    // for the game (`route_walks`); the first leg, from the start, is asked afresh. Asked again at each step for every
    // place (twice a comparison), their commander's route was ~9500 path queries on one frame each time their base was
    // read elsewhere (rs273 replayed 9:22: `walk_s=42/23190 path=37/9488`)
    let walk = |from: Option<usize>, at: &Vec3, i: usize| -> f32 {
        let Some(f) = from else {
            return walk_s(b, g, u, at, &items[i].0);
        };
        let key = (u.id, f as u32, i as u32);
        if let Some(w) = b.route_walks.peek(&key) {
            return w;
        }
        let w = walk_s(b, g, u, at, &items[i].0);
        // (a walk whose path the look's share refused is the straight line: not kept)
        if !b.budget.cut() {
            b.route_walks.put(key, w);
        }
        w
    };
    // the walk is no shorter than the straight line less the reach at each end (the engine's path stops within the goal
    // radius, the walk within the build reach): the least step a place can take
    let least = |at: &Vec3, i: usize| -> f32 {
        items[i].2 / u.build_speed.max(f32::EPSILON) + least_s(u, at, &items[i].0)
    };
    while clock < h && !left.is_empty() {
        // the place that earns the most per second of walk and build. A place worth anything at all is worth less the
        // later it is done (`net` falls with time when the metal it brings beats the discount on its cost, and is below
        // nothing for all time otherwise), so its least step bounds its rate from above: the engine's path is asked only
        // for the places whose bound can still beat the best rate found, the best bound first. Asked for every place,
        // their commander's first leg was ~715 path queries on one frame each time their start was read (vfy278 2:59,
        // `walk_s=67/715`), and our start ~146k (vfy277 `[ANV-START] ms path=13719/146528`)
        let c = clock;
        let r = |i: usize, s: f32| net(i, c + s) / s.max(f32::EPSILON);
        let mut order: Vec<(f32, usize)> = (0..left.len()).map(|k| (r(left[k], least(&at, left[k])), k)).collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
        if order.first().is_none_or(|o| o.0 <= 0.0) {
            // nothing earns: no place is ever taken from here (each one's rate only falls), so the route ends
            break;
        }
        // (rate, position in `left`, step): the highest rate, the later position on a tie (as `max_by` takes)
        let mut best: Option<(f32, usize, f32)> = None;
        for (bound, k) in order {
            if best.is_some_and(|b| bound < b.0) {
                break;
            }
            let s = items[left[k]].2 / u.build_speed.max(f32::EPSILON) + { let _t = super::econ::TimeOnDrop::new(b, "start.route"); walk(from, &at, left[k]) };
            let v = r(left[k], s);
            if best.is_none_or(|b| v > b.0 || (v == b.0 && k > b.1)) {
                best = Some((v, k, s));
            }
        }
        let Some((_, k, step)) = best else { break };
        let i = left.swap_remove(k);
        if net(i, clock + step) <= 0.0 {
            continue;
        }
        clock += step;
        out.push((i, clock));
        at = items[i].0;
        from = Some(i);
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
        let kept = places(self, their, mex, mex.map_or(0.0, |d| d.extracts));
        let (items, rate) = (&kept.0, kept.1);
        // the horizon before the game, as best_start reads it
        let h = their.value(self.defs.e_per_m) / their.make_m.max(f32::EPSILON)
            // along: a span of time, the map's diagonal at their pace, no trip to a place
            + self.map.0.hypot(self.map.1) / their.speed.max(f32::EPSILON);
        let worth = |t: f32| -> f32 {
            if rate > 0.0 {
                ((-rate * t).exp() - (-rate * h).exp()) / rate
            } else {
                (h - t).max(0.0)
            }
        };
        let net = |i: usize, t: f32| items[i].1 * worth(t) - items[i].3 * (-rate * t).exp();
        com_route(self, g, items, &net, their, q, h)
            .0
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

/// The first constructor a commander `com` stands up: (the commander's seconds on the lab, the lab's on the
/// constructor, its def) - the commander builds the lab and the lab the constructor, the fastest pair among its options
fn first_con_of<'a>(b: &'a Brain, com: &Def) -> Option<(f32, f32, &'a Def)> {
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
                .map(move |u| (l.build_time / com.build_speed.max(f32::EPSILON), u.build_time / l.build_speed, u))
        })
        .min_by(|x, y| (x.0 + x.1).total_cmp(&(y.0 + y.1)))
}

/// The place of `left` (indices, rising) with the least step, its walk and its build, among those `takes(i, walk)` lets in,
/// the first of equals: (which, its walk). The same one as walking to all of them: `line(i)` is never over `walk(i)`, and
/// what `takes` refuses at the line it refuses at any longer walk (a place reached later is later than its limit and earns
/// less), so a place refused at the line is never walked to, and the rest are walked to from the least step up until none
/// can be nearer. Walked to all, the opening asked 146,975 of the first minute's distance questions, every spot of the map
/// at every step of every start weighed (runs/v1a80 replayed, 2026-12-22)
fn next_place(
    left: &[usize],
    line: impl Fn(usize) -> f32,
    walk: impl Fn(usize) -> f32,
    build: impl Fn(usize) -> f32,
    takes: impl Fn(usize, f32) -> bool,
) -> Option<(usize, f32)> {
    let may: Vec<(usize, f32)> = left.iter().map(|&i| (i, line(i))).filter(|&(i, l)| takes(i, l)).collect();
    let walked = std::cell::RefCell::new(vec![f32::INFINITY; may.len()]);
    let step = |k: usize| {
        let i = may[k].0;
        let w = walk(i);
        walked.borrow_mut()[k] = w;
        if takes(i, w) { w + build(i) } else { f32::INFINITY }
    };
    let (s, k) = super::est::walk::nearest_of(may.len(), |k| may[k].1 + build(may[k].0), step)?;
    let w = walked.borrow()[k];
    s.is_finite().then_some((may[k].0, w))
}

/// A commander's first seconds from `q`: the places in its build reach (no walk), each while it is done before `lim`
/// and earns, the quickest built first, then the lab. One commander can't build the lab at the start and walk to the
/// middle at once: weighed so, every start read its first constructor at 0:40 whatever its route, and the start with a
/// free walk to the middle won over the one beside two spots (v1a22 `[ANV-START] best=(1378,2682)` with
/// `com(2608,2176)@39`, while (798,2392) beside (720,2416) and (944,2368) scored -1685 and left (944,2368) to the
/// constructor at 1:02). The Comet Catcher 1v1 winners start beside two spots, build both by 0:16, and the lab by
/// 1:09-1:21 (runs/replays.db 57d1df6a, ea25036b). Returns the places taken with when each is done, and the clock when
/// the lab is done (the commander walks on from `q` then); with no lab among its options, the clock after the places.
/// Before the lab the commander also walks to the extractor spots nearest by step (walk and build) while the energy
/// it starts with (`e_store`) pays for them: an extractor costs 500 energy and the lab 950 against a store of 1,000, so
/// the store buys two extractors or the lab, and our own order search takes the extractors (sim gateB f=1, from
/// (1232,2538) with no spot in reach: `mex@1024,2416:got=2405197` first against `lab@1360,2448:got=1738177`; the
/// players' commanders build two or three extractors and a Solar before the lab, at 0:37-0:52, runs/replays.db
/// 18a2046b, ea25036b). Read with the lab at 0:00 wherever the commander stood, a start with nothing in reach looked as
/// quick as one beside two spots, and gateB started 241 from its first extractor, walked to it with the store full and
/// threw metal away by 1:00 (the `spill` stop), where every same-map player threw none. The walk is from where the
/// commander stands, which is the start until it walks, then the edge of the last place's reach: the build distance
/// and the extractor's half footprint (the engine builds from there, `least_s`'s two reaches are a walk between stands)
#[allow(clippy::too_many_arguments)]
fn opening(
    b: &Brain,
    u: &Def,
    q: &Vec3,
    items: &[Item],
    net: &dyn Fn(usize, f32) -> f32,
    lim: &dyn Fn(usize) -> f32,
    e_store: f32,
) -> (Vec<(usize, f32)>, f32) {
    let build = |i: usize| items[i].2 / u.build_speed.max(f32::EPSILON);
    let mex = u.options.iter().filter_map(|&o| b.def(o)).find(|d| d.is_mex());
    let e_mex = mex.map_or(f32::INFINITY, |d| d.cost_e);
    let reach = u.build_distance + mex.map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32 / 2.0);
    // (the places are the spots first, then the water: only a spot's energy is known here, so water is taken in reach)
    let n_spots = b.spots.len().min(items.len());
    let (mut out, mut clock, mut e_left, mut at) = (Vec::new(), 0.0f32, e_store, *q);
    let mut left: Vec<usize> = (0..items.len()).collect();
    loop {
        let walk = |at: &Vec3, i: usize| b.walk_secs(u, *at, items[i].0, reach, u.speed);
        // the next place: the least step from where it stands, among those it reaches without a walk and the spots the
        // store still pays for, each done before `lim` and earning
        let next = next_place(
            &left,
            |i| b.line_own(u, at, items[i].0, reach),
            |i| walk(&at, i),
            build,
            |i, w| {
                (w <= 0.0 || (i < n_spots && e_mex <= e_left))
                    && clock + w + build(i) < lim(i)
                    && net(i, clock + w + build(i)) > 0.0
            },
        );
        let Some((i, w)) = next else { break };
        left.retain(|&j| j != i);
        if i < n_spots {
            e_left -= e_mex;
        }
        let p = items[i].0;
        let d = at.d2(&p);
        if d > reach {
            let k = reach / d;
            at = Vec3::new(p.x + (at.x - p.x) * k, at.y, p.z + (at.z - p.z) * k);
        }
        clock += w + build(i);
        out.push((i, clock));
    }
    (out, clock + first_con_of(b, u).map_or(0.0, |x| x.0))
}

#[cfg(test)]
mod next_place_tests {
    use super::next_place;
    use std::cell::Cell;

    /// `next_place` against walking to every place, and how many it walked to
    fn both(line: &[f32], walk: &[f32], build: &[f32], lim: f32) -> (Option<(usize, f32)>, usize) {
        let left: Vec<usize> = (0..line.len()).collect();
        let asked = Cell::new(0);
        let takes = |i: usize, w: f32| w + build[i] < lim;
        let got = next_place(
            &left,
            |i| line[i],
            |i| {
                asked.set(asked.get() + 1);
                walk[i]
            },
            |i| build[i],
            takes,
        );
        let all = left
            .iter()
            .map(|&i| (i, walk[i]))
            .filter(|&(i, w)| takes(i, w))
            .min_by(|a, c| (a.1 + build[a.0]).total_cmp(&(c.1 + build[c.0])).then(a.0.cmp(&c.0)));
        assert_eq!(got, all);
        (got, asked.get())
    }

    /// A map of 200 spots in the open: the nearest is found by walking to it, not to all 200
    #[test]
    fn far_places_are_not_walked_to() {
        let line: Vec<f32> = (0..200).map(|i| 5.0 + i as f32).collect();
        let (got, asked) = both(&line, &line, &[10.0; 200], 150.0);
        assert_eq!(got, Some((0, 5.0)));
        assert!(asked <= 2, "{asked} walks asked");
    }

    /// The opposite: a place near by the line and far round a cliff loses to one farther off in the open, and a place
    /// whose walk is over the limit is not taken though its line is under it
    #[test]
    fn a_place_behind_a_cliff_is_still_walked_round() {
        assert_eq!(both(&[2.0, 6.0], &[40.0, 6.0], &[10.0, 10.0], 100.0).0, Some((1, 6.0)));
        assert_eq!(both(&[2.0], &[200.0], &[10.0], 100.0).0, None);
        assert_eq!(both(&[2.0], &[f32::INFINITY], &[10.0], f32::INFINITY).0, None);
    }
}
