//! When the first of a side can be at a place: one search outward from all its units, read at every place asked.
//!
//! Asked as a walk of each unit to each place it was their product: the front alone, 121 buildings of ours by 70 fighters
//! and every foe seen, was a third of the 13 million walks of a 31-minute game (v1a80 replayed, 2026-12-22; owner: "1000 is
//! too many not fucking 13.1 million").

use crate::brain::Brain;
use crate::brain::ground::Coarse;
use crate::defs::Def;
use crate::game::{Game, Vec3};
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

/// The walkers of one move type and one speed. The speeds are searched apart: a slower unit that starts nearer is overtaken
/// further on, and one search keeping only who came first forgets the faster one
struct Walkers {
    path: i32,
    speed: f32,
    /// the longest reach among them: the others start behind by what theirs lacks, so that one search serves all
    most: f32,
    /// (where, its reach, its kind)
    units: Vec<(Vec3, f32, i32)>,
    /// the ground they walk, as it was at the first question, and the search over each part of it asked about
    ground: OnceCell<Option<Rc<Coarse>>>,
    found: RefCell<crate::det::HashMap<u32, Rc<Vec<(f32, u32)>>>>,
}

/// One side's armed units (or builders) as they stood when last looked at, to be asked when the first is in reach of a place
pub struct Arrivals {
    /// what doesn't move, or was seen to stand: (where, its reach)
    still: Vec<(Vec3, f32)>,
    /// what flies: (where, its reach, its speed)
    air: Vec<(Vec3, f32, f32)>,
    walkers: Vec<Walkers>,
}

impl Arrivals {
    /// From each unit's place, reach, speed (0: it stays) and kind
    pub fn new<'a>(units: impl IntoIterator<Item = (Vec3, f32, f32, &'a Def)>) -> Self {
        let mut a = Arrivals { still: Vec::new(), air: Vec::new(), walkers: Vec::new() };
        for (at, reach, speed, d) in units {
            if speed <= 0.0 {
                a.still.push((at, reach));
            } else if d.flies || d.path_type < 0 {
                a.air.push((at, reach, speed));
            } else if let Some(w) = a.walkers.iter_mut().find(|w| w.path == d.path_type && w.speed == speed) {
                w.most = w.most.max(reach);
                w.units.push((at, reach, d.id));
            } else {
                a.walkers.push(Walkers {
                    path: d.path_type,
                    speed,
                    most: reach,
                    units: vec![(at, reach, d.id)],
                    ground: OnceCell::new(),
                    found: RefCell::default(),
                });
            }
        }
        a
    }
}

/// The seconds until the first of `units` is in reach of `p` over the ground `co` (`w` by `h` squares): read from the search
/// at the pieces `p` stands in, and straight for the unit nearest by the line and the one the search names, where nothing
/// stands between (`Coarse::open`; the middles of the pieces alone are up to a piece off). INFINITY when none gets there
fn first_of(k: &Walkers, co: &Coarse, w: usize, h: usize, p: Vec3) -> f32 {
    let gap = |u: &(Vec3, f32, i32)| u.0.d2(&p) - u.1;
    let Some(near) = k.units.iter().min_by(|a, b| gap(a).total_cmp(&gap(b))) else { return f32::INFINITY };
    if gap(near) <= 0.0 {
        return 0.0;
    }
    let mut len = f32::INFINITY;
    let mut named = None;
    for (piece, part, off) in co.standing_at(w, h, p) {
        let found = k
            .found
            .borrow_mut()
            .entry(part)
            .or_insert_with(|| {
                let from: Vec<(Vec3, f32)> = k.units.iter().map(|u| (u.0, k.most - u.1)).collect();
                Rc::new(co.reached_from(w, h, &from, part))
            })
            .clone();
        let (l, i) = found[piece as usize];
        if l + off - k.most < len {
            len = l + off - k.most;
            named = k.units.get(i as usize);
        }
    }
    for u in std::iter::once(near).chain(named) {
        // never nearer than the line, whatever the pieces' middles say
        if gap(u) < len {
            if let Some(l) = co.open(w, h, u.0, p) {
                len = len.min(l - u.1);
            }
        }
    }
    // along: the search over the ground's pieces, or the open ground between; the line is only its lower bound
    len.max(gap(near)) / k.speed
}

/// Who is first at a field of wrecks, kept by the piece of ground it lies in for the time a decision stands
/// (`REDECIDE_FRAMES`). The arrival search tells the pieces apart and nothing finer, so every kind of constructor weighed
/// reads one answer: each asked for itself at its own middle of the same fields, 12 kinds came to 331,334 questions in
/// 42 minutes and 17,285 in the worst one (v1a94, Pinewood Derby, minute 35); by the piece, 11,327 and 371, and 4% of the
/// answers another than asked anew. For what a lab's constructor is worth alone: the builder that walks to a wreck asks
/// at its own place and time (`Brain::reclaim_best`)
#[derive(Default)]
pub struct Firsts {
    /// the piece: (the frame asked, their first's seconds, our first guard's where it was asked)
    kept: std::collections::BTreeMap<(i32, i32), (i32, f32, Option<f32>)>,
}

impl Firsts {
    /// Whether a foe is at `p` within `by` seconds and before our guards: `foe` asked once a piece, `ours` only where a
    /// foe could be in time. Answers past their time are let go, so what is kept is the fields weighed lately
    fn theirs(&mut self, now: i32, p: Vec3, by: f32, foe: impl FnOnce() -> f32, ours: impl FnOnce() -> f32) -> bool {
        let at = crate::brain::ground::area_of(&p);
        let stands = |f: i32| now - f < crate::brain::army::REDECIDE_FRAMES;
        if !self.kept.get(&at).is_some_and(|k| stands(k.0)) {
            self.kept.retain(|_, k| stands(k.0));
            self.kept.insert(at, (now, foe(), None));
        }
        let Some(k) = self.kept.get_mut(&at) else { return false };
        k.1 <= by && *k.2.get_or_insert_with(ours) >= k.1
    }
}

/// The lesser of two answers, each with the least it can be: the one that can be less is asked first, the other only where it
/// could still be under it (`Brain::come_first`)
fn first_of_two(a: (f32, impl FnOnce() -> f32), b: (f32, impl FnOnce() -> f32)) -> f32 {
    if a.0 <= b.0 {
        let x = a.1();
        if b.0 < x { x.min(b.1()) } else { x }
    } else {
        let x = b.1();
        if a.0 < x { x.min(a.1()) } else { x }
    }
}

impl Brain {
    /// The seconds until the first of `a` is in reach of `p`; `walkers`: only those that walk are asked
    fn first_there(&self, a: &Arrivals, p: Vec3, walkers: bool) -> f32 {
        let mut best = f32::INFINITY;
        if !walkers {
            if a.still.iter().any(|s| s.0.d2(&p) <= s.1) {
                return 0.0;
            }
            for (at, reach, speed) in &a.air {
                // along: it flies
                best = best.min((at.d2(&p) - reach).max(0.0) / speed);
            }
        }
        for k in &a.walkers {
            let gap = k.units.iter().map(|u| u.0.d2(&p) - u.1).fold(f32::INFINITY, f32::min);
            // along: a bound under every walk, it only leaves out a kind that can't be first
            if gap.max(0.0) / k.speed >= best {
                continue;
            }
            let co = k.ground.get_or_init(|| crate::brain::start::pieces_now(self, k.path));
            let t = match (co, self.ground.get()) {
                (Some(co), Some(g)) => first_of(k, co, g.w, g.h, p),
                // the ground not read yet, or the move type unknown to it: each walked, which tells the straight line it took
                _ => k
                    .units
                    .iter()
                    .filter_map(|u| self.def(u.2).map(|d| self.walk_secs(d, u.0, p, u.1, k.speed)))
                    .fold(f32::INFINITY, f32::min),
            };
            best = best.min(t);
        }
        best
    }

    /// The least `first_there` can answer, asking no ground: the line's seconds of each unit (0: in reach now)
    fn line_there(a: &Arrivals, p: Vec3) -> f32 {
        if a.still.iter().any(|s| s.0.d2(&p) <= s.1) {
            return 0.0;
        }
        // along: a bound below every walk, never an answer
        let air = a.air.iter().map(|&(at, reach, speed)| (at.d2(&p) - reach).max(0.0) / speed);
        let on_foot = a.walkers.iter().map(|k| k.units.iter().map(|u| u.0.d2(&p) - u.1).fold(f32::INFINITY, f32::min).max(0.0) / k.speed);
        air.chain(on_foot).fold(f32::INFINITY, f32::min)
    }

    /// `make`'s units kept over one slow pass (`memo_period`): they move a few steps in it
    fn arrivals(&self, slot: usize, make: impl FnOnce() -> Arrivals) -> Rc<Arrivals> {
        let now = self.memo_period();
        if let Some((t, a)) = &self.arrivals.borrow()[slot] {
            // kept without the ground they were asked before it was read: asked again once it is
            if *t == now && a.walkers.iter().all(|w| !matches!(w.ground.get(), Some(None))) {
                return a.clone();
            }
        }
        let _t = crate::brain::econ::TimeOnDrop::new(self, "arrivals");
        let a = Rc::new(make());
        self.arrivals.borrow_mut()[slot] = Some((now, a.clone()));
        a
    }

    /// Seconds until the first armed enemy we know is in reach of `p` (0: it is now; INFINITY: none comes): what stands, or
    /// was seen to stay, only where it reaches from there
    #[track_caller]
    pub(crate) fn foe_reach(&self, g: &Game, p: Vec3) -> f32 {
        self.tally("ask.reach");
        self.first_there(&self.foes_now(g), p, false)
    }

    /// The armed enemies we know as one arrival map (`foe_reach`)
    fn foes_now(&self, g: &Game) -> Rc<Arrivals> {
        self.arrivals(0, || Arrivals::new(self.foes_reaching(g).into_iter().filter_map(|f| self.def(f.3).map(|d| (f.0, f.1, f.2, d)))))
    }

    /// Whether a foe takes the field at `p` from a worker done there in `by` seconds, our guards not there before it
    /// (`Firsts`)
    pub(crate) fn field_lost(&self, g: &Game, p: Vec3, by: f32) -> bool {
        self.field_firsts.borrow_mut().theirs(g.frame, p, by, || self.foe_reach(g, p), || self.our_guard_reach(p))
    }

    /// The least `foe_reach` can be at `p`, by the line: says where it need not be asked, as its answer would change nothing
    pub(crate) fn foe_line(&self, g: &Game, p: Vec3) -> f32 {
        Self::line_there(&self.foes_now(g), p)
    }

    /// The least `come_first` can be at `p`, by the line
    pub(crate) fn come_line(&self, g: &Game, p: Vec3, ready: f32, raider: f32) -> f32 {
        // along: a bound below every walk, never an answer
        self.foe_line(g, p).min(ready + p.d2(&self.enemy_home) / raider.max(f32::EPSILON))
    }

    /// Seconds until the first of theirs is at `p`: one we know (`foe_reach`), or the raid from their base (`raid_home`).
    /// The one nearer by the line is asked first, and the other only where its line could still beat it
    pub(crate) fn come_first(&self, g: &Game, p: Vec3, ready: f32, raider: f32) -> f32 {
        // along: bounds below every walk, never an answer
        let home = ready + p.d2(&self.enemy_home) / raider.max(f32::EPSILON);
        first_of_two((home, || self.raid_home(p, ready, raider)), (self.foe_line(g, p), || self.foe_reach(g, p)))
    }

    /// Our guards as one arrival map: when the first of them can be anywhere, searched once and read by every asker
    fn guards_now(&self) -> Rc<Arrivals> {
        self.arrivals(1, || Arrivals::new(self.our_guards().into_iter().filter_map(|f| self.def(f.3).map(|d| (f.0, f.1, f.2, d)))))
    }

    /// Seconds until the first of our armed units or towers has `p` in range
    #[track_caller]
    pub(crate) fn our_guard_reach(&self, p: Vec3) -> f32 {
        self.tally("ask.ours");
        self.first_there(&self.guards_now(), p, false)
    }

    /// Seconds until the first of our fighters on the ground, or the commander, has `at` in range: what answers a raid there
    #[track_caller]
    pub(crate) fn ours_in(&self, at: Vec3) -> f32 {
        self.tally("ask.ours");
        self.first_there(&self.guards_now(), at, true)
    }

    /// Seconds until the first of their builders is in build range of `p`: those seen from where they are, and the fastest
    /// kind known from their base
    #[track_caller]
    pub(crate) fn their_builder_reach(&self, p: Vec3) -> f32 {
        self.tally("ask.reach");
        self.first_there(&self.builders_now(), p, false)
    }

    /// The least `their_builder_reach` can be at `p`, by the line
    pub(crate) fn their_builder_line(&self, p: Vec3) -> f32 {
        Self::line_there(&self.builders_now(), p)
    }

    /// Their builders as one arrival map (`their_builder_reach`)
    fn builders_now(&self) -> Rc<Arrivals> {
        self.arrivals(2, || {
            let known = || self.world.enemies.values().filter_map(|e| self.def(e.def).filter(|d| d.mobile && d.builder).map(|d| (e, d)));
            let fastest = known().map(|x| x.1).max_by(|a, b| a.speed.total_cmp(&b.speed).then(b.id.cmp(&a.id)));
            let base = self.their_starts.first().zip(fastest).map(|(s, d)| (s.1, d));
            Arrivals::new(
                known().filter(|(e, _)| e.los || e.radar).map(|(e, d)| (e.pos, d)).chain(base).map(|(at, d)| (at, d.build_distance, d.speed, d)),
            )
        })
    }

    /// Seconds until a resurrector of theirs is in build range of `p`: those seen walk from where they are, the fastest of
    /// the kinds seen from their base (`their_starts`, best first); none ever seen, never
    #[track_caller]
    pub(crate) fn their_rez_reach(&self, p: Vec3) -> f32 {
        self.tally("ask.reach");
        self.first_there(&self.raisers_now(), p, false)
    }

    /// The least `their_rez_reach` can be at `p`, by the line
    pub(crate) fn their_rez_line(&self, p: Vec3) -> f32 {
        Self::line_there(&self.raisers_now(), p)
    }

    /// Their resurrectors as one arrival map (`their_rez_reach`): each walked to each wreck weighed until 2026-12-24
    fn raisers_now(&self) -> Rc<Arrivals> {
        self.arrivals(3, || {
            let known = || self.world.enemies.values().filter_map(|e| self.def(e.def).filter(|d| d.can_resurrect && d.mobile).map(|d| (e, d)));
            let fastest = known().map(|x| x.1).max_by(|a, b| a.speed.total_cmp(&b.speed).then(b.id.cmp(&a.id)));
            let base = self.their_starts.first().zip(fastest).map(|(s, d)| (s.1, d));
            Arrivals::new(
                known().filter(|(e, _)| e.los || e.radar).map(|(e, d)| (e.pos, d)).chain(base).map(|(at, d)| (at, d.build_distance, d.speed, d)),
            )
        })
    }
}

#[cfg(test)]
mod arrive_tests {
    use super::*;
    use crate::brain::ground::{BLOCK, Ground, Mover};

    const W: usize = 192;

    /// Flat land with a cliff on the squares `cliff` names, and one bot's pieces on it
    fn land(cliff: &dyn Fn(usize, usize) -> bool) -> (Ground, Rc<Coarse>) {
        let slope = (0..W * W).map(|i| if cliff(i % W, i / W) { 1.0 } else { 0.0 }).collect();
        let m = Mover { max_slope: 0.5, max_depth: 20.0, min_water: f32::NEG_INFINITY, slope_mod: 4.0, class: 1, ..Default::default() };
        let g = Ground::new(slope, W, &[], [(1, m)].into_iter().collect());
        let c = Rc::new(g.coarse(1, 2 * BLOCK).expect("the bot's pieces"));
        (g, c)
    }

    /// Twelve kinds weighing 40 fields of one piece each ask 40 times, not 480, and a field no foe reaches in time asks
    /// nothing of our guards
    #[test]
    fn a_field_is_asked_once_for_every_kind() {
        let (mut foe, mut ours) = (0, 0);
        let mut f = Firsts::default();
        for kind in 0..12 {
            for i in 0..40 {
                let p = at(512.0 * i as f32 + kind as f32, 100.0);
                let far = i % 2 == 0;
                let lost = f.theirs(kind, p, 60.0, || { foe += 1; if far { 500.0 } else { 20.0 } }, || { ours += 1; 90.0 });
                assert_eq!(lost, !far);
            }
        }
        assert_eq!((foe, ours), (40, 20));
    }

    /// The opposite case: a foe that comes is seen once the answer's time is over, a field our guards reach first stays
    /// ours, a slower worker is told of the foe a quicker one is done before, and what is past is let go
    #[test]
    fn a_kept_answer_ends_and_judges_each_worker() {
        let life = crate::brain::army::REDECIDE_FRAMES;
        let mut f = Firsts::default();
        assert!(!f.theirs(0, at(10.0, 10.0), 60.0, || f32::INFINITY, || 0.0));
        assert!(f.theirs(life, at(10.0, 10.0), 60.0, || 5.0, || 30.0), "a foe is there now");
        assert!(!f.theirs(2 * life, at(10.0, 10.0), 60.0, || 5.0, || 2.0), "our guards are first");
        assert!(!f.theirs(3 * life, at(10.0, 10.0), 30.0, || 45.0, || 90.0), "done before it comes");
        assert!(f.theirs(3 * life, at(20.0, 10.0), 60.0, || 0.0, || 90.0), "the slower one is caught");
        f.theirs(9 * life, at(5000.0, 10.0), 60.0, || 0.0, || 0.0);
        assert_eq!(f.kept.len(), 1);
    }

    // A place on the test ground
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3::new(x, 0.0, z)
    }

    // Walkers of one speed, each at its place with its reach
    fn band(speed: f32, units: &[(Vec3, f32)]) -> Walkers {
        Walkers {
            path: 1,
            speed,
            most: units.iter().map(|u| u.1).fold(0.0, f32::max),
            units: units.iter().map(|u| (u.0, u.1, 0)).collect(),
            ground: OnceCell::new(),
            found: RefCell::default(),
        }
    }

    /// Each unit walked on its own: the answer the one search stands for
    fn walked(g: &Ground, c: &Coarse, k: &Walkers, p: Vec3) -> f32 {
        let f = c.field(g.w, g.h, p).expect("a field");
        // along: the field's own length over the ground
        let one = |u: &(Vec3, f32, i32)| if u.0.d2(&p) <= u.1 { 0.0 } else { c.length(g.w, g.h, &f, u.0, p).map_or(f32::INFINITY, |l| (l - u.1).max(0.0) / k.speed) };
        k.units.iter().map(one).fold(f32::INFINITY, f32::min)
    }

    // A foe behind a cliff is as far as its way round, one in the open as near as the line, and 60 of them read at 100
    // places cost one search, not 6,000 walks (13 million walks in 31 minutes, v1a80 replayed, 2026-12-22)
    #[test]
    fn one_search_answers_every_place() {
        let (g, c) = land(&|x, z| (96..100).contains(&x) && z < 160);
        let units: Vec<(Vec3, f32)> = (0..60).map(|i| (at(300.0 + 13.0 * i as f32, 300.0 + 170.0 * (i % 9) as f32), 100.0 + 10.0 * (i % 7) as f32)).collect();
        let k = band(50.0, &units);
        for i in 0..100 {
            let p = at(200.0 + 290.0 * (i % 10) as f32, 200.0 + 290.0 * (i / 10) as f32);
            if c.field(g.w, g.h, p).is_none() {
                continue;
            }
            let (one, all) = (first_of(&k, &c, g.w, g.h, p), walked(&g, &c, &k, p));
            // within a piece's width of the walks themselves
            assert!((one - all).abs() * k.speed <= 256.0, "{},{}: {one} s read, {all} s walked", p.x, p.z);
        }
        assert_eq!(k.found.borrow().len(), 1, "searches");
        let behind = first_of(&band(50.0, &[(at(1450.0, 300.0), 0.0)]), &c, g.w, g.h, at(1700.0, 300.0));
        assert!(behind > 60.0, "{behind} s through a cliff");
    }

    // The opposite case: with nothing in the way the arrival is the straight walk less the reach, and 0 within reach
    #[test]
    fn open_ground_is_the_line() {
        let (g, c) = land(&|_, _| false);
        let t = first_of(&band(50.0, &[(at(500.0, 500.0), 100.0), (at(2500.0, 2500.0), 400.0)]), &c, g.w, g.h, at(1500.0, 500.0));
        assert!((t - 18.0).abs() < 0.1, "{t} s for 900 elmos at 50");
        assert_eq!(first_of(&band(50.0, &[(at(500.0, 500.0), 100.0)]), &c, g.w, g.h, at(550.0, 500.0)), 0.0);
    }

    // The failure it holds off (v1a80 replayed): both answers asked at every place, where the line says one can't be first.
    // The opposite: one whose line is under the other's answer is asked, and wins when it is less
    #[test]
    fn the_later_of_two_is_not_asked() {
        let asked = std::cell::Cell::new(0);
        let q = |x: f32| {
            let asked = &asked;
            move || {
                asked.set(asked.get() + 1);
                x
            }
        };
        assert_eq!((first_of_two((5.0, q(8.0)), (20.0, q(30.0))), asked.replace(0)), (8.0, 1));
        assert_eq!((first_of_two((20.0, q(30.0)), (5.0, q(8.0))), asked.replace(0)), (8.0, 1));
        assert_eq!((first_of_two((5.0, q(50.0)), (20.0, q(30.0))), asked.replace(0)), (30.0, 2));
        assert_eq!((first_of_two((20.0, q(21.0)), (5.0, q(90.0))), asked.replace(0)), (21.0, 2));
    }

    // Units of two speeds are two searches: the fast one behind is first at the far place
    #[test]
    fn a_faster_unit_behind_is_first() {
        let d = |speed: f32| Def { path_type: 1, speed, mobile: true, ..Default::default() };
        let (slow, fast) = (d(30.0), d(90.0));
        let a = Arrivals::new([(at(900.0, 500.0), 0.0, 30.0, &slow), (at(500.0, 500.0), 0.0, 90.0, &fast), (at(700.0, 500.0), 300.0, 0.0, &slow)]);
        assert_eq!((a.walkers.len(), a.still.len(), a.air.len()), (2, 1, 0));
        let (g, c) = land(&|_, _| false);
        let first = a.walkers.iter().map(|k| first_of(k, &c, g.w, g.h, at(2300.0, 500.0))).fold(f32::INFINITY, f32::min);
        assert!((first - 20.0).abs() < 0.1, "{first} s, the fast one needs 20");
    }

    // A unit read in a pocket of the cliff still comes out of it, as a single walk has it (`Coarse::length`)
    #[test]
    fn a_unit_in_a_pocket_still_comes() {
        let (g, c) = land(&|x, z| (40..60).contains(&x) && (40..60).contains(&z) && !((48..52).contains(&x) && (48..52).contains(&z)));
        let k = band(50.0, &[(at(800.0, 800.0), 0.0)]);
        let p = at(2000.0, 800.0);
        let (one, all) = (first_of(&k, &c, g.w, g.h, p), walked(&g, &c, &k, p));
        assert!(one.is_finite() && (one - all).abs() * k.speed <= 256.0, "{one} s read, {all} s walked");
    }
}
