//! How long a walk takes and where it goes: the ground model's fields, the engine's paths kept until the ground
//! under them changes, and the half-diagonals that say how near a building a walk or a site answer runs.

use crate::brain::econ::{footprint_half, path_near, seg_d};
use crate::brain::{Brain, FIELD, WALK};

/// frames between two engine walks: a system setting of how work is spread (owner, 2026-12-10: "1 walk per 10 frames
/// max"), not a decision; a walk refused waits for the next slot
pub const WALK_FRAMES: i32 = 10;
use crate::defs::Def;
use crate::game::{Game, Vec3};

impl Brain {
    /// The seconds builder kind `b` needs from `from` until `to` is within its build reach: the walk's length
    /// (`path_len`; straight for a flyer or where the engine gives no path) less the reach, over its speed. INFINITY for
    /// one that can't move and stands out of reach, or for a site this move type was seen never to reach (`no_reach`)
    pub(crate) fn travel_secs(&self, g: &Game, b: &Def, from: Vec3, to: Vec3) -> f32 {
        if b.speed <= 0.0 {
            return if from.d2(&to) <= b.build_distance {
                0.0
            } else {
                f32::INFINITY
            };
        }
        // a site a builder of this move type walked at and never came closer to is not reached by walking there
        if self
            .no_reach
            .iter()
            .any(|(pt, p)| *pt == b.path_type && p.d2(&to) <= b.build_distance)
        {
            return f32::INFINITY;
        }
        // a flyer has no move type and goes straight; the engine's path query dereferences the move type unchecked
        // not timed per call: the engine's part is timed where it is asked (`path_len`: `path`, `q:path_length`), and
        // a clock read and a map entry on each of ~1.2 million cached answers a minute cost more than the answer
        // (vfy280 replayed, 0:00-1:00: `travel=803/1207474`); the caller's own timer (`order`, `lab`...) holds the rest
        let l = if b.path_type < 0 {
            from.d2(&to)
        } else {
            self.path_len(g, b.path_type, from, to, b.build_distance)
                .unwrap_or(from.d2(&to))
        };
        (l - b.build_distance).max(0.0) / b.speed
    }

    /// `travel_secs` for a part that walks from one place to many (a builder's reclaim pick, every tree in reach): the
    /// field rooted at `from`, the walk's start, and each end read off it (the ground's steps go both ways). Rooted at each
    /// end, as `travel_secs` roots it, every tree was a field: Canis River's reclaim pick 1,682 fields in one 224 ms frame
    /// (v1a29 replayed, f=8762, `walk_field@reclaim.weigh`; 445 ms in the real game at 19:40). Not kept per end: one read
    /// of the field (~0.24 us) each
    pub(crate) fn travel_secs_out(&self, g: &Game, b: &Def, from: Vec3, to: Vec3) -> f32 {
        if b.speed <= 0.0 || b.path_type < 0 || !crate::brain::start::ground_of(self, g).knows(b.path_type) {
            return self.travel_secs(g, b, from, to);
        }
        if self.no_reach.iter().any(|(pt, p)| *pt == b.path_type && p.d2(&to) <= b.build_distance) {
            return f32::INFINITY;
        }
        if !crate::brain::start::walk_kept(self, b.path_type, from) && !self.may_miss(crate::brain::FIELD) {
            return (from.d2(&to) - b.build_distance).max(0.0) / b.speed;
        }
        let l = crate::brain::start::walk_len_read(self, g, b.path_type, to, from, b.build_distance).unwrap_or(from.d2(&to));
        (l - b.build_distance).max(0.0) / b.speed
    }

    /// `travel_secs` along the straight line: never longer than the path, so never more than `travel_secs` (no engine
    /// query; a builder that doesn't move, a flyer and a site it walked at and never reached read as there)
    pub(crate) fn travel_line_secs(&self, b: &Def, from: Vec3, to: Vec3) -> f32 {
        if b.speed <= 0.0 {
            return if from.d2(&to) <= b.build_distance {
                0.0
            } else {
                f32::INFINITY
            };
        }
        (from.d2(&to) - b.build_distance).max(0.0) / b.speed
    }

    /// The engine pathfinder's length, asked once per query until the builder's pick ends or a building of either side
    /// goes up or comes down
    /// (`forget_ground`: only the ground changes a path) and timed (`[ANV-TIME] jobs: path=` the queries that reached
    /// the engine). A query that reaches the engine is a look a pick counts (`may_miss`): a builder's order asked for
    /// the walk between every two of its jobs, n^2 queries in one frame (rs273 Glitters 24:00: f=43164 `order` 1315 ms,
    /// 16710 path queries), so a pick past its share stops and goes on next frame with the paths it already has. Kept
    /// for one update only, the paths a cut pick had found were gone before it went on
    pub fn path_len(&self, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Option<f32> {
        // the walk from the ground read once (`start::walk_len`, the engine's path estimator's blocks), as a player reads
        // the map: no engine question. Asked of the engine, the walks were a fifth of the AI's time in an 8v8 and grew
        // with it - each answer ~1 ms at 10:00 and ~2 ms at 35:00 as the pathfinder filled, 16 AIs asking (rs279
        // `[ANV-TIME]` summed: `path` 84 s a game minute at 10:00, 140 s at 35:00; `path@cv.full` 42 -> 91 s on the same
        // ~45k walks). Against the engine's own 854,250 answers on rs275: median 4% under, 79% within 10%, over 4000
        // elmos 98% within -15%..+14% (`ground_check --coarse --block 16`). Its 48,399 walks the engine had no way for
        // are walks to a point no walker stands on (goal 0 into a base, ~1,190 each to 8 points), which the model walks to
        // the ground beside. A move type the ground doesn't know (a flyer has none) asks the engine as before
        if crate::brain::start::ground_of(self, g).knows(pt) {
            // a field not kept is work (~0.25 ms, rs275: 7,117 in 1,958 ms with the pieces), a look the pick counts as
            // it counted the engine's walk: past its share the pick stops and goes on next frame (`may_miss`)
            if !crate::brain::start::walk_kept(self, pt, to) && !self.may_miss(crate::brain::FIELD) {
                return None;
            }
            return crate::brain::start::walk_len(self, g, pt, from, to, goal);
        }
        let key = (
            pt,
            from.x as i32,
            from.z as i32,
            to.x as i32,
            to.z as i32,
            goal as i32,
        );
        // a walk is a fact of the ground, kept until a building can have turned it (`forget_ground`), as a player
        // remembers how far things are on the map. Emptied at every pick's end, 99% of the paths the builders asked were
        // the answer they had a moment before (vfy279 replayed, 1:00-2:00: `path length@travel` 14406 of 14548); kept
        // two updates, the start's walks (93k at f=0) were asked again as the commander went over them (35239 of 37235
        // in the first minute). Bounded by the walks in use: once it holds twice what it held after its last trim, what
        // the last update didn't ask is let go (anything that grows without limit is unacceptable: owner, 2026-12-02)
        if let Some(v) = self.kept(&self.path_cache, &key) {
            return v;
        }
        if !self.may_miss(WALK) {
            return None;
        }
        let t = std::time::Instant::now();
        let l = g.path_length(pt, from, to, goal);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        let mut m = self.job_ms.borrow_mut();
        let e = m.entry("path").or_insert((0.0, 0));
        e.0 += ms;
        e.1 += 1;
        drop(m);
        self.asked("path", ms);
        self.path_cache.put(key, l);
        l
    }

    /// A walk's course, its waypoints (`Game::path_points`): a fact of the ground like its length (`path_len`), kept and
    /// let go by the same rules. Asked anew at each look, the builders' risk on the way (`com_risk`, `route_fire`) asked
    /// the same courses again (rs275 replayed, 23:00: `path waypoint@jobs` 119,403 of 149,862 the answer they had)
    pub fn walk_route(&self, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Vec<Vec3> {
        let key = (pt, from.x as i32, from.z as i32, to.x as i32, to.z as i32, goal as i32);
        if let Some(v) = self.kept(&self.walk_routes, &key) {
            return v;
        }
        // the course over the ground read once, as its length (`start::walk_way`): no engine question; a field not kept is
        // the pick's work as for a length (`FIELD`)
        if crate::brain::start::ground_of(self, g).knows(pt) {
            // no field at its end but one at its start (a pick walking from where it stands to many places): read back
            // from that one, not a field made for each end
            let r = if !crate::brain::start::walk_kept(self, pt, to) && crate::brain::start::walk_kept(self, pt, from) {
                crate::brain::start::walk_way_back(self, g, pt, from, to, goal).unwrap_or_default()
            } else {
                if !crate::brain::start::walk_kept(self, pt, to) && !self.may_miss(crate::brain::FIELD) {
                    return Vec::new();
                }
                crate::brain::start::walk_way(self, g, pt, from, to, goal).unwrap_or_default()
            };
            self.walk_routes.put(key, r.clone());
            return r;
        }
        // an engine walk, counted as the pick's like a walk's length (`path_len`): uncounted, a frame of a builder's pick
        // took 24 ms of courses after its budget was spent (rs275 replayed, 22:00: `after=24/1`, 43 ms). Refused, the pick
        // is cut (`miss_over`) and its jobs thrown away; nothing is kept
        if !self.may_miss(WALK) {
            return Vec::new();
        }
        let Some(r) = self.engine_walk(g, pt, from, to, goal) else { return Vec::new() };
        self.walk_routes.put(key, r.clone());
        r
    }

    /// An engine walk (`path_points`), at most one per `WALK_FRAMES`; none when the slot is taken (the asker waits for the
    /// next, keeping nothing). Each searches the ground the mover reaches, all of it when it answers none (5 ms each, 4-10
    /// a frame: g8v8b t0 replayed 21:00-22:00); unbounded, an event's walks all fell in its frame, 26 at their base moving
    /// (151 ms). Owner, 2026-12-10: "1 walk per 10 frames max"
    pub fn engine_walk(&self, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32) -> Option<Vec<Vec3>> {
        if g.frame - self.walk_last.get() < WALK_FRAMES {
            return None;
        }
        self.walk_last.set(g.frame);
        Some(g.path_points(pt, from, to, goal))
    }

    /// The largest half-diagonal of a building any side can put up (`footprint_half`): how near another footprint a
    /// site's answer can be changed by it. Any side in this game: the defs read in full are the factions' trees
    /// (defs.rs), so a scavenger's or a raptor's building no player puts up no longer widens it
    pub fn site_half(&self) -> f32 {
        if let Some(h) = self.pt_halves.peek(&i32::MIN) {
            return h;
        }
        let h = self.defs.all.iter().filter(|d| !d.mobile).map(footprint_half).fold(0.0, f32::max);
        self.pt_halves.put(i32::MIN, h);
        h
    }

    /// The enemy buildings seen for the first time since the last read change the ground under them: the build answers
    /// and the walks about them are let go
    pub fn ground_seen(&mut self, g: &Game) {
        for (id, def, at) in std::mem::take(&mut self.world.first_seen) {
            if let Some(d) = self.def(def).filter(|d| !d.mobile).cloned() {
                self.their_built.insert(id, (at, d.cost_m, d.factory));
                g.forget_sites(at, footprint_half(&d) + self.site_half());
                self.forget_ground(at, &d, None, false);
            }
        }
    }

    /// The largest half-diagonal of a walker of move type `pt` (`footprint_half`): how near a building a path of that
    /// move type runs
    pub fn pt_half(&self, pt: i32) -> f32 {
        if let Some(h) = self.pt_halves.peek(&pt) {
            return h;
        }
        let h = self.defs.all.iter().filter(|d| d.mobile && d.path_type == pt).map(footprint_half).fold(0.0, f32::max);
        self.pt_halves.put(pt, h);
        h
    }

    /// The engine's path for a walker of move type `pt` (and half-diagonal `half`) from `from` to `to`, kept by its end
    /// until the ground under it changes (`forget_ground`). An army that has walked on along a kept path is on it at the
    /// path's own resolution (within one of its steps): the rest of the path from there is its route, so the engine is
    /// asked again only when the army stands off it. Asked fresh at every army tick for every target with a tower about,
    /// 530k waypoints a game minute (rs274 21:00, `q:path_waypoint@att.path`)
    ///
    /// A target keeps one route for each body that walks to it (#121): a tick's passes weigh it from the whole army and
    /// from what is left after each intercept, each body from its own middle. One route a target, each pass took the
    /// last pass's route away and asked the engine again (rs275 replayed 18:00: `q:path_init@att.path=4213/25595` ms/calls
    /// a game minute, ~9 routes an army pass). A route no pass of this tick or the last walked on is let go: they are
    /// bounded by the passes of a tick, not by the game
    ///
    /// `spread` is how far the body's members stand from its middle: they walk anywhere within it, so a route that far
    /// from the middle is still the body's walk. Held to the path's own step, a member joining from the lab moved the
    /// middle off and the engine was asked again (rs275 replayed 25:00: `q:path_init@army.route=8340/38615`)
    ///
    /// `goal` is how near the target the walk ends: no walker stands on the target's own ground. Asked to its middle, the
    /// square under a building is never reached and the engine searched the ground around it before giving up: routes
    /// cost 0.218 ms each over the game but 0.43 ms in the army's frame over budget (rs275, f=32451: 63 routes, 28 ms),
    /// and the lab-door walks asked the same way cost 5-6 ms against 1 ms for a builder's walk as long
    #[allow(clippy::too_many_arguments)]
    pub fn army_route(&self, g: &Game, pt: i32, half: f32, spread: f32, from: Vec3, to: Vec3, goal: f32) -> Vec<Vec3> {
        let key = (pt, to.x as i32, to.z as i32);
        let (prev, _) = self.army_ticks.get();
        let mut cache = self.route_cache.borrow_mut();
        let routes = cache.entry(key).or_default();
        routes.retain(|r| r.2 >= prev);
        for r in routes.iter_mut() {
            // a walk the engine found none for, from where the body stood: none again while the ground is as it was
            if r.1.len() < 2 {
                if r.1.first().is_some_and(|p| p.d2(&from) <= spread.max(half)) {
                    r.2 = g.frame;
                    return Vec::new();
                }
                continue;
            }
            let (near, step) = path_near(&r.1, from);
            if near <= step.max(spread) {
                r.2 = g.frame;
                let r = &r.1;
                let i = r
                    .windows(2)
                    .enumerate()
                    .min_by(|a, b| {
                        seg_d(from, a.1[0], a.1[1]).total_cmp(&seg_d(from, b.1[0], b.1[1]))
                    })
                    .map_or(0, |(i, _)| i);
                let mut out = vec![from];
                out.extend_from_slice(&r[i + 1..]);
                return out;
            }
        }
        drop(cache);
        // the walk over the ground model, as the builders' (`start::walk_way`): the field to the target is kept while in
        // use, so every body walking to it reads its course from that one field. Asked of the engine, each route was a
        // search of its own: 32 routes took 23 ms of one army frame (rs275 replayed 21:00, `army.route=23/32`)
        let known = crate::brain::start::ground_of(self, g).knows(pt);
        let made = !known || !crate::brain::start::walk_kept(self, pt, to);
        let t = std::time::Instant::now();
        // a move type the ground model doesn't know walks as the engine finds it
        let r = if known {
            crate::brain::start::walk_way(self, g, pt, from, to, goal).unwrap_or_default()
        } else {
            match self.engine_walk(g, pt, from, to, goal) {
                Some(r) => r,
                None => return Vec::new(),
            }
        };
        self.asked("route", t.elapsed().as_secs_f64() * 1000.0);
        // charged to the army's frame in passes (`army_share`): a field made at what a field costs (`LOOK_MS[FIELD]`), a
        // course read from a kept one as a pass. Folded into a pass's 0.188 ms, one army frame of 33 passes took 33 ms
        // (rs275 replayed, f=40042) and its routes went uncounted
        let cost = match (known, made) {
            (false, _) => crate::brain::LOOK_MS[WALK],
            (true, true) => crate::brain::LOOK_MS[FIELD],
            (true, false) => crate::brain::ARMY_MS,
        };
        self.army_looks.set(self.army_looks.get() + (cost / crate::brain::ARMY_MS).ceil() as i64);
        // a walk with none found is kept too, as where it was asked from: 232,478 of 350,000 routes asked were to ends with
        // no walk, never kept and asked again every pass (rs275 replayed to 24:15; 57 routes let go by the ground and 330
        // by the tick in all)
        let kept = if r.len() >= 2 { r.clone() } else { vec![from] };
        self.route_cache.borrow_mut().entry(key).or_default().push((half, kept, g.frame));
        r
    }
}
