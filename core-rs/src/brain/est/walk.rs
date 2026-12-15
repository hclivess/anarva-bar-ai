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
    /// The one door for how long a unit of `d` takes from `from` until `to` is within `reach`, at `speed` (its own, or a
    /// group's slowest): along the ground its move type walks (`start::walk_len_now`, the ground read once, no engine
    /// question), INFINITY where that ground has no way. Only what flies goes straight. Timed along the straight line, a
    /// spot behind a cliff read as near as one in the open: the army and the builders planned trips the engine walked the
    /// long way round, or not at all (owner, 2026-12-15: "i remember you running into cliffs"). A ground unit whose move
    /// type the ground doesn't know is timed straight and counted (`line`, `[ANV-LINE]`): the game ends on it
    pub(crate) fn walk_secs(&self, d: &Def, from: Vec3, to: Vec3, reach: f32, speed: f32) -> f32 {
        let straight = from.d2(&to);
        if straight <= reach {
            return 0.0;
        }
        if speed <= 0.0 {
            return f32::INFINITY;
        }
        (self.walk_len(d, from, to) - reach).max(0.0) / speed
    }

    /// The one door for how far a unit of `d` walks from `from` to `to` (`walk_secs` is this over a speed): the ground's
    /// length for its move type (`start::walk_len_now`), never shorter than the line; INFINITY where the ground has no way;
    /// the line for what flies. A ground unit whose move type the ground doesn't know is measured straight and counted
    /// (`line`, `[ANV-LINE]`): the game ends on it
    pub(crate) fn walk_len(&self, d: &Def, from: Vec3, to: Vec3) -> f32 {
        let straight = from.d2(&to);
        if d.flies || d.path_type < 0 {
            return straight;
        }
        match crate::brain::start::walk_len_now(self, d.path_type, from, to) {
            Some(Some(l)) => l,
            Some(None) => f32::INFINITY,
            None => {
                self.line.set(self.line.get() + 1);
                let mut w = self.line_why.borrow_mut();
                if w.is_none() {
                    *w = Some(format!(
                        "{} move type {} from ({:.0},{:.0}) to ({:.0},{:.0}) for `{}`: measured straight, the ground {}",
                        d.name,
                        d.path_type,
                        from.x,
                        from.z,
                        to.x,
                        to.z,
                        crate::tape::scope(),
                        if self.ground.get().is_some() { "doesn't know its move type" } else { "not read yet" }
                    ));
                }
                straight
            }
        }
    }

    /// `walk_secs` for a group that moves together at `speed` (its slowest): the longest of its members' walks, as each
    /// move type finds its own way and the group is there when the last is
    pub(crate) fn walk_group<'a>(&self, members: impl IntoIterator<Item = &'a Def>, from: Vec3, to: Vec3, reach: f32, speed: f32) -> f32 {
        let mut seen: Vec<i32> = Vec::new();
        let mut t = 0.0f32;
        let mut any = false;
        for d in members {
            let k = if d.flies { -1 } else { d.path_type };
            if seen.contains(&k) {
                continue;
            }
            seen.push(k);
            any = true;
            t = t.max(self.walk_secs(d, from, to, reach, speed));
        }
        if any {
            t
        } else if from.d2(&to) <= reach {
            0.0
        } else {
            f32::INFINITY
        }
    }

    /// seconds until a raid from their base, ready in `ready` seconds and walking at `raider`, has `at` in reach: its walk
    /// from their home over the ground of the kinds it can be (`raid_kinds`). Timed as the line from their home, every
    /// raid read a cliff as open ground (owner, 2026-12-15: "i remember you running into cliffs")
    pub(crate) fn raid_home(&self, at: Vec3, ready: f32, raider: f32) -> f32 {
        let key = self.now.to_bits();
        let ids = {
            let kept = self.raid_ids.borrow();
            kept.as_ref().filter(|k| k.0 == key).map(|k| k.1.clone())
        };
        let ids = ids.unwrap_or_else(|| {
            let ids: Vec<i32> = self.raid_kinds().into_iter().map(|k| k.0).collect();
            *self.raid_ids.borrow_mut() = Some((key, ids.clone()));
            ids
        });
        ready + self.walk_kinds(&ids, self.enemy_home, at, 0.0, raider.max(f32::EPSILON))
    }

    /// `walk_secs` at the unit's own speed
    pub(crate) fn walk_own(&self, d: &Def, from: Vec3, to: Vec3, reach: f32) -> f32 {
        self.walk_secs(d, from, to, reach, d.speed)
    }

    /// The seconds builder kind `b` needs from `from` until `to` is within its build reach: its walk over the ground
    /// (`walk_secs`). INFINITY for one that can't move and stands out of reach, where the ground has no way, or for a
    /// site this move type was seen never to reach (`no_reach`). Until 2026-12-15 a flyer, a ground the engine gave no
    /// path on, and a pick past its share of looks were timed along the straight line (owner: "we are adding a new hard
    /// gate against walking in straight lines")
    pub(crate) fn travel_secs(&self, g: &Game, b: &Def, from: Vec3, to: Vec3) -> f32 {
        // the ground is read once, a fixed fact, before the first walk is weighed on it
        let _ = crate::brain::start::ground_of(self, g);
        // a site a builder of this move type walked at and never came closer to is not reached by walking there
        if b.speed > 0.0 && self.no_reach.iter().any(|(pt, p)| *pt == b.path_type && p.d2(&to) <= b.build_distance) {
            return f32::INFINITY;
        }
        self.walk_secs(b, from, to, b.build_distance, b.speed)
    }

    /// `travel_secs` for a part that walks from one place to many (a builder's reclaim pick, every tree in reach): the
    /// field rooted at `from`, the walk's start, and each end read off it (the ground's steps go both ways). Rooted at each
    /// end, as `travel_secs` roots it, every tree was a field: Canis River's reclaim pick 1,682 fields in one 224 ms frame
    /// (v1a29 replayed, f=8762, `walk_field@reclaim.weigh`; 445 ms in the real game at 19:40). Not kept per end: one read
    /// of the field (~0.24 us) each. A pick past its share of looks walked the line until 2026-12-15; the field at `from`
    /// is one, read once, whatever the share
    pub(crate) fn travel_secs_out(&self, g: &Game, b: &Def, from: Vec3, to: Vec3) -> f32 {
        if b.speed <= 0.0 || b.flies || b.path_type < 0 || !crate::brain::start::ground_of(self, g).knows(b.path_type) {
            return self.travel_secs(g, b, from, to);
        }
        if self.no_reach.iter().any(|(pt, p)| *pt == b.path_type && p.d2(&to) <= b.build_distance) {
            return f32::INFINITY;
        }
        if from.d2(&to) <= b.build_distance {
            return 0.0;
        }
        let Some(l) = crate::brain::start::walk_len_read(self, g, b.path_type, to, from, 0.0) else {
            return f32::INFINITY;
        };
        (l - b.build_distance).max(0.0) / b.speed
    }

    /// `travel_secs` with no look at the ground's fields taken past the door's own (`walk_secs`): the same walk
    pub(crate) fn travel_line_secs(&self, b: &Def, from: Vec3, to: Vec3) -> f32 {
        self.walk_secs(b, from, to, b.build_distance, b.speed)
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
        // the ground beside. A move type the ground doesn't know asks the engine as before (a flyer has none: its callers go straight)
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
        // what flies has no move type and goes straight, as `travel_secs` has it. Sent to the one-walk slot, the engine
        // has no course for it and each place weighed cost a wait of `WALK_FRAMES` for nothing: the Construction Aircraft
        // #2296 stood 40 frames through a pick of 37 attempts (sim idle25 f=13950-13991, the idle stop at 7:47)
        if pt < 0 {
            return vec![from, to];
        }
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
        let Some(r) = self.engine_walk(g, pt, from, to, goal, 0.0) else {
            // not walked yet: the pick goes on once the world read has (read as no way, it weighed the job as unreachable)
            if g.picking() {
                self.budget.miss_over.set(true);
            }
            return Vec::new();
        };
        self.walk_routes.put(key, r.clone());
        r
    }

    /// An engine walk (`path_points`), at most one per `WALK_FRAMES`; none when the slot is taken (the asker waits for the
    /// next, keeping nothing). Each searches the ground the mover reaches, all of it when it answers none (5 ms each, 4-10
    /// a frame: g8v8b t0 replayed 21:00-22:00); unbounded, an event's walks all fell in its frame, 26 at their base moving
    /// (151 ms). Owner, 2026-12-10: "1 walk per 10 frames max"
    ///
    /// A decision asks nothing of the engine ("one entity reading the world", the owner, 2026-12-12): the walk is written
    /// down (`walk_want`, one at a time), the world read takes it (`read_walk`) and the asker finds it at its next look.
    /// `near`: how far the asker may have moved on from where the walk starts and still use it (an army walks on
    /// meanwhile; 0 for a walk between fixed places)
    pub fn engine_walk(&self, g: &Game, pt: i32, from: Vec3, to: Vec3, goal: f32, near: f32) -> Option<Vec<Vec3>> {
        let mut got = self.walk_got.borrow_mut();
        if let Some(i) = got.iter().position(|((p, a, b, r), _)| *p == pt && *r == goal && b.d2(&to) == 0.0 && a.d2(&from) <= near) {
            return Some(got.swap_remove(i).1);
        }
        drop(got);
        let mut want = self.walk_want.borrow_mut();
        if want.is_none() {
            *want = Some((pt, from, to, goal));
        }
        drop(want);
        if crate::cause::reading() {
            self.read_walk(g);
        }
        None
    }

    /// The world read's walk: the one a decision waits for (`engine_walk`), when the slot is free (`WALK_FRAMES`). An
    /// older answer to the same end that nobody took is replaced, so those kept are bounded by the ends asked for; the
    /// ground changing under one lets it go (`forget_ground`)
    pub fn read_walk(&self, g: &Game) {
        if g.frame - self.walk_last.get() < WALK_FRAMES {
            return;
        }
        let Some((pt, from, to, goal)) = self.walk_want.borrow_mut().take() else { return };
        self.walk_last.set(g.frame);
        let r = g.path_points(pt, from, to, goal);
        let mut got = self.walk_got.borrow_mut();
        got.retain(|((p, _, b, _), _)| *p != pt || b.d2(&to) > 0.0);
        got.push(((pt, from, to, goal), r));
    }

    /// The enemy buildings seen for the first time since the last read change the ground under them: the build answers
    /// and the walks about them are let go
    pub fn ground_seen(&mut self, g: &Game) {
        for (id, def, at) in std::mem::take(&mut self.world.first_seen) {
            if let Some(d) = self.def(def).filter(|d| !d.mobile).cloned() {
                self.their_built.insert(id, (at, d.cost_m, d.factory));
                g.lands(id, def, at);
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
            match self.engine_walk(g, pt, from, to, goal, spread.max(half)) {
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
