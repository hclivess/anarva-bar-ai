//! How long a walk takes and where it goes: the ground model's fields, the engine's paths kept until the ground
//! under them changes, and the half-diagonals that say how near a building a walk or a site answer runs.

use crate::brain::econ::{footprint_half, path_near, seg_d};
use crate::brain::{Brain, FIELD, WALK};

/// frames between two engine walks: a system setting of how work is spread (owner, 2026-12-10: "1 walk per 10 frames
/// max"), not a decision; a walk refused waits for the next slot
pub const WALK_FRAMES: i32 = 10;
use crate::defs::Def;
use crate::game::{Game, Vec3};

/// Many places, and the one search that says from anywhere how far the nearest of them is (`Brain::nearest_to`)
pub struct Places {
    at: Vec<Vec3>,
    /// `None`: the walker flies, or the ground doesn't know its move type
    field: Option<crate::brain::ground::Nearest>,
}

/// The ground's length of one walk (one start, one end) for each move type asked, so that many kinds making it ask the
/// ground once a move type: `defenders` asked it for each of their unseen kinds, 265,072 walks of which 53,509 differed
/// (v1a80 replayed to 31:11)
#[derive(Default)]
pub(crate) struct OneWalk(Vec<(i32, f32)>);

impl OneWalk {
    /// The length for move type `path`, `walk` asked when the type is new
    pub(crate) fn len(&mut self, path: i32, walk: impl FnOnce() -> f32) -> f32 {
        if let Some(k) = self.0.iter().find(|k| k.0 == path) {
            return k.1;
        }
        let l = walk();
        self.0.push((path, l));
        l
    }
}

/// The seconds a walk of `len` over the ground takes until its end, `straight` away on the line, is within `reach`, at
/// `speed` (`Brain::walk_secs`, for a length already read)
pub(crate) fn secs_over(len: f32, straight: f32, reach: f32, speed: f32) -> f32 {
    if straight <= reach {
        0.0
    } else if speed <= 0.0 {
        f32::INFINITY
    } else {
        (len - reach).max(0.0) / speed
    }
}

/// Whether what sets out at `t` could have a place `straight` away within `reach` before `first`, by the line it can't
/// beat: where it can't, its walk need not be asked, as its answer would change nothing (`Brain::turn_in`)
pub(crate) fn may_be_first(first: f32, t: f32, straight: f32, reach: f32, speed: f32) -> bool {
    // along: a bound below every walk, never an answer
    t + secs_over(straight, straight, reach, speed) < first
}

#[cfg(test)]
mod one_walk_tests {
    use super::{may_be_first, secs_over, OneWalk};

    // The failure it holds off (v1a80 replayed): the same walk asked of the ground for each kind that makes it
    #[test]
    fn kinds_of_one_move_type_ask_once() {
        let mut w = OneWalk::default();
        let mut asked = 0;
        for i in 0..12 {
            let l = w.len(i % 2, || {
                asked += 1;
                1000.0 + (i % 2) as f32
            });
            assert_eq!(l, 1000.0 + (i % 2) as f32, "another move type has its own way");
        }
        assert_eq!(asked, 2);
    }

    // A foe later than one already found is not walked; one that could still come first is, as is any while none is found
    #[test]
    fn only_what_may_come_first_is_walked() {
        assert!(!may_be_first(20.0, 10.0, 1000.0, 200.0, 50.0));
        assert!(may_be_first(30.0, 10.0, 1000.0, 200.0, 50.0));
        assert!(may_be_first(f32::INFINITY, 10.0, 9000.0, 200.0, 50.0));
        assert!(may_be_first(20.0, 10.0, 150.0, 200.0, 50.0));
    }

    // Each kind keeps its own reach and speed over the length they share
    #[test]
    fn a_shared_length_is_timed_for_each_kind() {
        assert_eq!(secs_over(1200.0, 1000.0, 200.0, 50.0), 20.0);
        assert_eq!(secs_over(1200.0, 1000.0, 400.0, 100.0), 8.0);
        assert_eq!(secs_over(1200.0, 1000.0, 1000.0, 50.0), 0.0);
        assert_eq!(secs_over(f32::INFINITY, 1000.0, 200.0, 50.0), f32::INFINITY);
        assert_eq!(secs_over(1200.0, 1000.0, 200.0, 0.0), f32::INFINITY);
    }
}

/// How far the raid from their home walks to each place asked (`Brain::raid_home`): the longest of its move types' ways,
/// as they come together. A fact of the ground for as long as their home is taken to stand where it does and their raid
/// is of the same move types; either one changing starts a new generation, and no answer of the last is read again.
/// Kept while in use (`Forget::Unused`): the sites weighed are many
pub struct HomeWalks {
    /// the clock `kinds` was read at (`Brain::now`, its bits)
    clock: Option<u32>,
    /// their raid's move types, each with a kind that walks it
    kinds: Vec<(i32, i32)>,
    /// their home the kept answers are to (its bits)
    home: (u32, u32),
    gen: u32,
    lens: crate::brain::memo::Memo<(u32, u32, u32), f32>,
}

impl Default for HomeWalks {
    /// Nothing read, nothing kept
    fn default() -> Self {
        HomeWalks {
            clock: None,
            kinds: Vec::new(),
            home: (0, 0),
            gen: 0,
            lens: crate::brain::memo::Memo::new("home_walks", crate::brain::memo::Forget::Unused),
        }
    }
}

impl HomeWalks {
    /// The move types of their raid as read at `clock`: a new generation only when they differ from the last read, as a
    /// further unit of a kind already counted walks no other way
    fn kinds_now(&mut self, clock: u32, kinds: Vec<(i32, i32)>) {
        self.clock = Some(clock);
        if !self.kinds.iter().map(|k| k.0).eq(kinds.iter().map(|k| k.0)) {
            self.gen += 1;
        }
        self.kinds = kinds;
    }

    /// The walk between `at` and `home`, `walk` asked for one kind of each move type when the place is new; INFINITY when
    /// they have no kind that walks (as `walk_group` answers)
    fn len(&mut self, period: i64, home: Vec3, at: Vec3, walk: impl Fn(i32) -> f32) -> f32 {
        let h = (home.x.to_bits(), home.z.to_bits());
        if self.home != h {
            self.home = h;
            self.gen += 1;
        }
        let k = (self.gen, at.x.to_bits(), at.z.to_bits());
        if let Some(l) = self.lens.get(period, &k) {
            return l;
        }
        let l = if at.d2(&home) <= 0.0 {
            0.0
        } else if self.kinds.is_empty() {
            f32::INFINITY
        } else {
            self.kinds.iter().map(|x| walk(x.1)).fold(0.0, f32::max)
        };
        self.lens.put(k, l);
        l
    }
}

#[cfg(test)]
mod home_walk_tests {
    use super::HomeWalks;
    use crate::game::Vec3;
    use std::cell::Cell;

    /// A place on the ground at height 0
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3::new(x, 0.0, z)
    }

    // The failure it holds off (v1a80 replayed): every building's walk measured anew each time the front was worked out
    #[test]
    fn a_building_is_walked_to_once() {
        let mut h = HomeWalks::default();
        h.kinds_now(1, vec![(0, 10), (3, 11)]);
        let walks = Cell::new(0);
        for t in 0..390 {
            // the clock moves on, their kinds stay
            h.kinds_now(t, vec![(0, 10), (3, 12)]);
            for i in 0..291 {
                let p = at(i as f32 * 16.0, 400.0);
                let l = h.len(t as i64 / 15, at(9000.0, 400.0), p, |k| {
                    walks.set(walks.get() + 1);
                    p.d2(&at(9000.0, 400.0)) + k as f32
                });
                assert_eq!(l, p.d2(&at(9000.0, 400.0)) + 12.0, "the longest way, as first walked");
            }
        }
        assert_eq!(walks.get(), 291 * 2);
    }

    // The opposite: their home found elsewhere, or a move type more in their raid, is walked at once, and going back to
    // the first home reads no answer kept for another
    #[test]
    fn a_new_home_or_move_type_is_walked_anew() {
        let mut h = HomeWalks::default();
        h.kinds_now(1, vec![(0, 10)]);
        let p = at(100.0, 100.0);
        let to = |home: Vec3| move |k: i32| p.d2(&home) * if k == 11 { 2.0 } else { 1.0 };
        let (a, b) = (at(1100.0, 100.0), at(600.0, 100.0));
        assert_eq!(h.len(0, a, p, to(a)), 1000.0);
        assert_eq!(h.len(0, b, p, to(b)), 500.0);
        assert_eq!(h.len(0, a, p, to(a)), 1000.0);
        h.kinds_now(2, vec![(0, 10), (3, 11)]);
        assert_eq!(h.len(0, a, p, to(a)), 2000.0);
        h.kinds_now(3, vec![]);
        assert_eq!(h.len(0, a, p, to(a)), f32::INFINITY);
        assert_eq!(h.len(0, p, p, to(p)), 0.0);
    }
}

/// A site a builder walked at and never came closer to
#[derive(Clone, Copy, Debug)]
pub struct NoWay {
    /// the builder's move type
    pub pt: i32,
    /// where its site is
    pub site: Vec3,
    /// where it stood, when the ground has a way to the site and only that builder did not get on (`Late::Wedged`): the
    /// site is barred from there alone. `None`: no way for its move type, from anywhere
    pub from: Option<Vec3>,
}

impl NoWay {
    /// Whether it bars a builder of move type `pt` and build reach `reach`, standing at `at`, from `to`. A wedged one's
    /// place is the ground's square it stood on: moved off it, it has got on, and nothing says it can't come there
    fn bars(&self, pt: i32, reach: f32, at: Vec3, to: Vec3) -> bool {
        let sq = |p: Vec3| ((p.x / crate::brain::ground::SQ) as i32, (p.z / crate::brain::ground::SQ) as i32);
        self.pt == pt && self.site.d2(&to) <= reach && self.from.is_none_or(|f| sq(f) == sq(at))
    }
}

#[cfg(test)]
mod no_way_tests {
    use super::{NoWay, Vec3};

    /// v1a94 11:39-12:47: #18970 wedged at (842,2112) on its way to (576,2272). The Advanced Bot Lab's frame 104 off stays
    /// open to the builder 200 from it, and shut to the wedged one where it stands
    #[test]
    fn a_wedged_builder_bars_its_site_from_its_own_place_only() {
        let (at, site, lab) = (Vec3::new(842.0, 0.0, 2112.0), Vec3::new(576.0, 0.0, 2272.0), Vec3::new(664.0, 0.0, 2216.0));
        let n = NoWay { pt: 3, site, from: Some(at) };
        assert!(!n.bars(3, 146.0, Vec3::new(700.0, 0.0, 2400.0), lab));
        assert!(n.bars(3, 146.0, at, site));
    }

    /// The opposite, Pinewood's closed pocket (2026-12-24): no way there bars it to its move type from anywhere, and to no
    /// other move type
    #[test]
    fn a_site_with_no_way_is_barred_from_anywhere() {
        let n = NoWay { pt: 3, site: Vec3::new(5240.0, 0.0, 2120.0), from: None };
        assert!(n.bars(3, 134.0, Vec3::new(100.0, 0.0, 100.0), n.site));
        assert!(!n.bars(4, 134.0, Vec3::new(100.0, 0.0, 100.0), n.site));
    }
}

impl Brain {
    /// The one door for how long a unit of `d` takes from `from` until `to` is within `reach`, at `speed` (its own, or a
    /// group's slowest): along the ground its move type walks (`start::walk_len_now`, the ground read once, no engine
    /// question), INFINITY where that ground has no way. Only what flies goes straight. Timed along the straight line, a
    /// spot behind a cliff read as near as one in the open: the army and the builders planned trips the engine walked the
    /// long way round, or not at all (owner, 2026-12-15: "i remember you running into cliffs"). A ground unit whose move
    /// type the ground doesn't know is timed straight and counted (`line`, `[ANV-LINE]`): the game ends on it
    #[track_caller]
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

    /// Counts one question asked at a door the timed parts share (`ask.walk`, `ask.home`, `ask.reach`), in all and by the
    /// part asking, on the `[ANV-TIME] jobs` line: no time is taken, the count alone is what the gates hold (`PART_MAX`).
    /// Uncounted, 892,130 walks from their home in 11 minutes stood behind a `raid.front` told as 390 calls a minute
    /// (v1a80 replayed; owner, 2026-12-22: "completely unacceptable and your gates should tell you taht").
    /// Asked outside every timed part, the asker is the line that asked (`#[track_caller]` through the helpers here): in
    /// v1a164's last minute 265,813 of 861,748 questions were walks of nobody (owner, 2026-12-26: "most requests and we
    /// dont know who??????")
    #[track_caller]
    pub(crate) fn tally(&self, name: &'static str) {
        self.job_ms.borrow_mut().entry(name).or_insert((0.0, 0)).1 += 1;
        let by = crate::cause::asker(self.scope.borrow().last().copied(), std::panic::Location::caller());
        self.asked_by.borrow_mut().entry((name, by)).or_insert((0.0, 0)).1 += 1;
        crate::cause::asked(name, by);
    }

    /// The one door for how far a unit of `d` walks from `from` to `to` (`walk_secs` is this over a speed): the ground's
    /// length for its move type (`start::walk_len_now`), never shorter than the line; INFINITY where the ground has no way;
    /// the line for what flies. A ground unit whose move type the ground doesn't know is measured straight and counted
    /// (`line`, `[ANV-LINE]`): the game ends on it
    #[track_caller]
    pub(crate) fn walk_len(&self, d: &Def, from: Vec3, to: Vec3) -> f32 {
        self.walk_len_by(d, from, to, crate::brain::start::walk_len_now)
    }

    /// `walk_len` with the ground's length read by `len`: either end's field (`walk_len_now`), or always the one at `to`
    /// (`walk_len_to`, for an answer that is kept)
    #[track_caller]
    fn walk_len_by(&self, d: &Def, from: Vec3, to: Vec3, len: fn(&Brain, i32, Vec3, Vec3) -> Option<Option<f32>>) -> f32 {
        self.tally("ask.walk");
        let straight = from.d2(&to);
        if d.flies || d.path_type < 0 {
            return straight;
        }
        match len(self, d.path_type, from, to) {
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

    /// One search over the ground of `d` from all of `at` at once (counted: `ask.flood`), to be read by `nearest_secs` from
    /// as many places as are asked. For a question of many against many: a walk each is their product
    #[track_caller]
    pub(crate) fn nearest_to(&self, d: &Def, at: Vec<Vec3>) -> Places {
        self.tally("ask.flood");
        let field = if d.flies || d.path_type < 0 { None } else { crate::brain::start::nearest_now(self, d.path_type, &at) };
        Places { at, field }
    }

    /// The seconds a unit of `d` walks from `from` to the nearest of `p`, a search made for its move type; INFINITY for
    /// none reached. A read of the search, counted as one question (`ask.near`)
    #[track_caller]
    pub(crate) fn nearest_secs(&self, d: &Def, p: &Places, from: Vec3) -> f32 {
        self.tally("ask.near");
        let len = match &p.field {
            Some(f) => crate::brain::start::to_nearest(self, d.path_type, f, from).unwrap_or(f32::INFINITY),
            // what flies goes to the nearest on the line; the same walk's door counts a ground unit measured so (`line`)
            None => match p.at.iter().min_by(|a, b| a.d2(&from).total_cmp(&b.d2(&from))) {
                Some(to) => self.walk_len(d, from, *to),
                None => f32::INFINITY,
            },
        };
        if len <= 0.0 { 0.0 } else { len / d.speed.max(f32::EPSILON) }
    }

    /// `walk_secs` for a group that moves together at `speed` (its slowest): the longest of its members' walks, as each
    /// move type finds its own way and the group is there when the last is
    #[track_caller]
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
    /// The walk's length is kept for each place (`HomeWalks`): the front asks it of every building of ours each time it is
    /// worked out, 892,130 times in 11 minutes, 9.3 of the 12.7 s the front took (v1a80 replayed, 20:00-31:11)
    #[track_caller]
    pub(crate) fn raid_home(&self, at: Vec3, ready: f32, raider: f32) -> f32 {
        ready + self.raid_len(at) / raider.max(f32::EPSILON)
    }

    /// How far the raid of theirs walks from their home to `at` (`HomeWalks`; counted: `ask.home`): one length for when it
    /// comes (`raid_home`) and for who has come by a time (`raid_by`, `unseen_from`). The last two walked it apart, once for
    /// each time asked: 96,000 of the 505,100 walks of one game minute (v1a80 replayed, 30:00-31:00)
    #[track_caller]
    pub(crate) fn raid_len(&self, at: Vec3) -> f32 {
        self.tally("ask.home");
        let key = self.now.to_bits();
        let mut kept = self.home_walks.borrow_mut();
        if kept.clock != Some(key) {
            // their kinds as the clock reads them now, one for each move type: those of one type walk one way
            let mut kinds: Vec<(i32, i32)> = Vec::new();
            for d in self.raid_kinds().into_iter().filter_map(|k| self.def(k.0)) {
                let pt = if d.flies { -1 } else { d.path_type };
                if !kinds.iter().any(|k| k.0 == pt) {
                    kinds.push((pt, d.id));
                }
            }
            kinds.sort_unstable();
            kept.kinds_now(key, kinds);
        }
        // asked from `at` to their home, the same steps the other way: `walk_len_now` makes the field at the end walked to
        // unless only the other's is kept, and their home's, the one end every place shares, was never made. Each place the
        // commander might pass made its own for every move type: 1,681 of the 2,704 fields of one frame, 1.3-2.2 s (g8v8b
        // replayed, f=11103, the call stack of each field)
        let home = self.enemy_home;
        kept.len(self.stamp_of(crate::brain::memo::Forget::Unused), home, at, |i| {
            self.def(i).map_or(0.0, |d| self.walk_len_by(d, at, home, crate::brain::start::walk_len_to))
        })
    }

    /// The least `walk_own` can be, asking no ground: the line's seconds (`walk_len` is never under the line)
    pub(crate) fn line_own(&self, d: &Def, from: Vec3, to: Vec3, reach: f32) -> f32 {
        let straight = from.d2(&to);
        if straight <= reach {
            0.0
        } else if d.speed <= 0.0 {
            f32::INFINITY
        } else {
            // along: a bound below every walk, never an answer: it says which walks need no asking
            (straight - reach).max(0.0) / d.speed
        }
    }

    /// Whether `walk_own` takes at most `t` seconds: not walked where even the line takes longer
    #[track_caller]
    pub(crate) fn walks_by(&self, d: &Def, from: Vec3, to: Vec3, reach: f32, t: f32) -> bool {
        self.line_own(d, from, to, reach) <= t && self.walk_own(d, from, to, reach) <= t
    }

    /// `walks_by` for one of many kinds making the same walk, its length read once a move type (`OneWalk`)
    pub(crate) fn walks_by_once(&self, one: &mut OneWalk, d: &Def, from: Vec3, to: Vec3, reach: f32, t: f32) -> bool {
        if self.line_own(d, from, to, reach) > t {
            return false;
        }
        let path = if d.flies { -1 } else { d.path_type };
        let len = one.len(path, || self.walk_len(d, from, to));
        secs_over(len, from.d2(&to), reach, d.speed) <= t
    }

    /// `walk_secs` at the unit's own speed
    #[track_caller]
    pub(crate) fn walk_own(&self, d: &Def, from: Vec3, to: Vec3, reach: f32) -> f32 {
        self.walk_secs(d, from, to, reach, d.speed)
    }

    /// The seconds builder kind `b` needs from `from` until `to` is within its build reach: its walk over the ground
    /// (`walk_secs`). INFINITY for one that can't move and stands out of reach, where the ground has no way, or for a
    /// site this move type was seen never to reach (`no_reach`). Until 2026-12-15 a flyer, a ground the engine gave no
    /// path on, and a pick past its share of looks were timed along the straight line (owner: "we are adding a new hard
    /// gate against walking in straight lines")
    #[track_caller]
    pub(crate) fn travel_secs(&self, g: &Game, b: &Def, from: Vec3, to: Vec3) -> f32 {
        // the ground is read once, a fixed fact, before the first walk is weighed on it
        let _ = crate::brain::start::ground_of(self, g);
        // no ground it moves on comes within its build reach of the site: no trip
        if !self.can_work(b, from, to) {
            return f32::INFINITY;
        }
        // a site a builder of this move type walked at and never came closer to is not reached by walking there
        if b.speed > 0.0 && self.no_way(b, from, to) {
            return f32::INFINITY;
        }
        self.walk_secs(b, from, to, b.build_distance, b.speed)
    }

    /// Whether a builder of kind `b` at `from` is barred from `to` by a walk that failed before (`NoWay`)
    pub(crate) fn no_way(&self, b: &Def, from: Vec3, to: Vec3) -> bool {
        self.no_reach.iter().any(|n| n.bars(b.path_type, b.build_distance, from, to))
    }

    /// Whether builder kind `b` can work at `to` coming from `from`: in its build reach already, or some ground it moves on
    /// comes within that reach of `to` (`start::works_at`). Without it a trip ended at the ground nearest `to` however far
    /// off, and every tree and spot inland was a ship's (owner, 2026-12-22: "you are sending sea constructors to land").
    /// One shut in by our buildings works only at what it reaches from in there (`pens`): sent off to site after site it
    /// stood 18 minutes (Angel Crossing, 2026-12-24)
    fn can_work(&self, b: &Def, from: Vec3, to: Vec3) -> bool {
        // (no pen on nearly every call: nothing is looked up then)
        if !b.flies && !self.pens.is_empty() {
            let pt = self.ground.get().map_or(b.path_type, |gr| gr.canon(b.path_type));
            if let Some(p) = self.pens.iter().find(|p| p.pt == pt && p.holds(from)) {
                return p.reaches(to, b.build_distance);
            }
        }
        b.flies
            || b.path_type < 0
            || from.d2(&to) <= b.build_distance
            || crate::brain::start::works_at(self, b.path_type, from, to, b.build_distance)
    }

    /// `travel_secs` for a part that walks from one place to many (a builder's reclaim pick, every tree in reach): the
    /// field rooted at `from`, the walk's start, and each end read off it (the ground's steps go both ways). Rooted at each
    /// end, as `travel_secs` roots it, every tree was a field: Canis River's reclaim pick 1,682 fields in one 224 ms frame
    /// (v1a29 replayed, f=8762, `walk_field@reclaim.weigh`; 445 ms in the real game at 19:40). Not kept per end: one read
    /// of the field (~0.24 us) each. A pick past its share of looks walked the line until 2026-12-15; the field at `from`
    /// is one, read once, whatever the share
    #[track_caller]
    pub(crate) fn travel_secs_out(&self, g: &Game, b: &Def, from: Vec3, to: Vec3) -> f32 {
        if b.speed <= 0.0 || b.flies || b.path_type < 0 || !crate::brain::start::ground_of(self, g).knows(b.path_type) {
            return self.travel_secs(g, b, from, to);
        }
        if self.no_way(b, from, to) {
            return f32::INFINITY;
        }
        if from.d2(&to) <= b.build_distance {
            return 0.0;
        }
        // (the same ground as `travel_secs` asks for)
        if !self.can_work(b, from, to) {
            return f32::INFINITY;
        }
        let Some(l) = crate::brain::start::walk_len_read(self, g, b.path_type, to, from, 0.0) else {
            return f32::INFINITY;
        };
        (l - b.build_distance).max(0.0) / b.speed
    }

    /// `travel_secs` with no look at the ground's fields taken past the door's own (`walk_secs`): the same walk
    #[track_caller]
    pub(crate) fn travel_line_secs(&self, b: &Def, from: Vec3, to: Vec3) -> f32 {
        if !self.can_work(b, from, to) {
            return f32::INFINITY;
        }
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
            // from the end the ground says (`rooted_at_start`), as its length: a start in one piece is read back from,
            // not a field made for each end on a ledge
            let back = crate::brain::start::rooted_at_start(self, pt, from, to);
            if !crate::brain::start::walk_kept(self, pt, if back { from } else { to }) && !self.may_miss(crate::brain::FIELD) {
                return Vec::new();
            }
            let r = if back {
                crate::brain::start::walk_way_back(self, g, pt, from, to, goal).unwrap_or_default()
            } else {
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
    ///
    /// An ally's building that came up lets go only the lab sites kept on its ground or with their door on it: kept, a lab
    /// was built facing what an ally had put up since the site was chosen
    ///
    /// An ally's building gone may open what was shut, a site or a builder: both are asked again, as when one of ours goes
    pub fn ground_seen(&mut self, g: &Game) {
        if std::mem::take(&mut self.world.ally_gone) {
            self.no_reach.clear();
            self.pens.clear();
        }
        for (def, at, face) in std::mem::take(&mut self.world.ally_new) {
            if let Some(d) = self.def(def) {
                self.drop_lab_sites(&crate::brain::site::body(d, at, face));
            }
        }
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

/// When one of their claims stands on a spot: `t` seconds in, or a build after our look at `empty` saw none there
pub(crate) fn claim_up(empty: f32, t: f32, build: f32) -> f32 {
    if empty >= t { empty + build } else { t }
}

/// The least `claim_up` can be with a walk that ends no sooner than `t`: a later walk may end past our look
pub(crate) fn claim_least(empty: f32, t: f32) -> f32 {
    t.max(empty)
}

/// The place of `n` with the shortest walk, the first of equals: the same one as walking to all of them. `least(i)` is never
/// over `walk(i)`, so the places are walked to from the least up, and once the next one's least is over the best walk found
/// none after it can be nearer. Its walk, and which it is
pub(crate) fn nearest_of(n: usize, least: impl Fn(usize) -> f32, walk: impl Fn(usize) -> f32) -> Option<(f32, usize)> {
    let mut order: Vec<(f32, usize)> = (0..n).map(|i| (least(i), i)).collect();
    order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut best: Option<(f32, usize)> = None;
    for (l, i) in order {
        if best.is_some_and(|b| l > b.0) {
            break;
        }
        let w = walk(i);
        if best.is_none_or(|b| w.total_cmp(&b.0).then(i.cmp(&b.1)).is_lt()) {
            best = Some((w, i));
        }
    }
    best
}

/// Goes through `n` places by their exact key, the least first, and asks a key only once its `least` is the least left:
/// the same order as asking all of them, for the few that are looked at before one is taken
pub(crate) struct Soonest {
    open: Vec<(f32, usize, bool)>,
}

impl Soonest {
    /// `least(i)` is never over the exact key of `i`
    pub(crate) fn new(n: usize, least: impl Fn(usize) -> f32) -> Self {
        Soonest { open: (0..n).map(|i| (least(i), i, false)).collect() }
    }

    /// The next one and its key, asked by `key(i)` once each; an infinite key is no place and is left out
    pub(crate) fn next(&mut self, mut key: impl FnMut(usize) -> f32) -> Option<(f32, usize)> {
        loop {
            // (of equals the first, and one not asked yet before one that is: its key may be the same)
            let at = (0..self.open.len()).min_by(|&a, &b| {
                let (a, b) = (self.open[a], self.open[b]);
                a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)).then(a.1.cmp(&b.1))
            })?;
            let (k, i, asked) = self.open.swap_remove(at);
            if asked {
                return Some((k, i));
            }
            let k = key(i);
            if k < f32::INFINITY {
                self.open.push((k, i, true));
            }
        }
    }
}

#[cfg(test)]
mod soonest_tests {
    use super::*;

    /// 150 places, walks 1 to 1.5 times the line: the order is the one of asking all, and the first asks only a few
    #[test]
    fn the_order_is_the_same_and_few_are_asked() {
        let line = |i: usize| ((i * 37) % 150) as f32 * 40.0 + 500.0;
        let walk = |i: usize| line(i) * (1.0 + ((i * 13) % 6) as f32 / 10.0);
        let mut all: Vec<(f32, usize)> = (0..150).map(|i| (walk(i), i)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut asked = 0;
        let mut s = Soonest::new(150, line);
        let first = s.next(|i| { asked += 1; walk(i) });
        assert_eq!(first, Some(all[0]));
        assert!(asked < 15, "asked {asked} of 150");
        let mut got = vec![first.unwrap()];
        while let Some(x) = s.next(walk) {
            got.push(x);
        }
        assert_eq!(got, all);
    }

    /// One with no way there is never handed out
    #[test]
    fn no_way_is_left_out() {
        let mut s = Soonest::new(2, |_| 0.0);
        let key = |i: usize| if i == 0 { f32::INFINITY } else { 3.0 };
        assert_eq!(s.next(key), Some((3.0, 1)));
        assert_eq!(s.next(key), None);
    }
}

/// How many times its walk at full `speed` a unit takes to a place `to` away from it, at the pace its velocity `v` (elmos/s)
/// is closing on it now: 1 for one that heads straight there, never (infinite) for one that stands or goes elsewhere. The
/// velocity is read against the straight way there, so one going round a cliff is read as late as its detour looks
pub(crate) fn later_by(to: (f32, f32), v: (f32, f32), speed: f32) -> f32 {
    let off = to.0.hypot(to.1);
    if off <= f32::EPSILON {
        return 1.0;
    }
    let closing = (to.0 * v.0 + to.1 * v.1) / off;
    if closing <= f32::EPSILON {
        return f32::INFINITY;
    }
    (speed / closing).max(1.0)
}

/// The seconds one that fires `ours` far walks at `speed` until one of theirs `off` away is in its reach: none for one in it already
pub(crate) fn up_to(off: f32, ours: f32, speed: f32) -> f32 {
    (off - ours).max(0.0) / speed.max(f32::EPSILON)
}

#[cfg(test)]
mod up_to_tests {
    use super::up_to;

    /// v1a264 98:00: a Vanguard 1,400 off is half a minute's walk for a Commander; a Brute at the building is fought at once
    #[test]
    fn a_foe_that_outranges_us_is_walked_up_to() {
        assert!((up_to(1400.0, 300.0, 37.5) - 29.3).abs() < 0.1);
        assert_eq!(up_to(235.0, 300.0, 37.5), 0.0);
    }
}

/// When one that walks `walk` seconds to where it can fire at a place is there, `later` times that by the pace it is closing at
/// (`later_by`): at once with the place in its reach already, however it moves. Multiplied out, no walk times never was no number, and who
/// stood with the place in reach was left out of the fight: at 98:20 of v1a264 36,810 metal of theirs could fire where our
/// Commanders were sent, one or two were counted, and three Commanders died within a minute
pub(crate) fn fires_from(walk: f32, later: f32) -> f32 {
    if walk <= 0.0 { 0.0 } else { walk * later }
}

#[cfg(test)]
mod fires_from_tests {
    use super::{fires_from, later_by, who_joins};

    /// One that stands with the place in its reach is in the fight from the start; one that stands out of reach never comes, one
    /// closing in does when it gets there
    #[test]
    fn one_that_stands_in_reach_is_in_the_fight() {
        let still = later_by((1000.0, 0.0), (0.0, 0.0), 50.0);
        let closing = later_by((1000.0, 0.0), (50.0, 0.0), 50.0);
        let come = |walk: f32, later: f32| who_joins(1, 5.0, 10.0, |_| fires_from(walk, later), |_| fires_from(walk, later), |_| 1.0);
        assert_eq!(come(0.0, still), vec![(0, 0.0)]);
        assert!(come(3.0, still).is_empty());
        assert_eq!(come(3.0, closing), vec![(0, 3.0)]);
    }
}

/// Who of `n` comes to a fight before it is over, and when: it starts at `go`, lasts `fight` seconds with who is there, and
/// each that comes makes it longer by its own `kill`, which may let the next in. `least(i)` is never over `walk(i)`: one it
/// keeps out is not walked, and one walked and too late is not walked again as the fight grows. A fight that never ends
/// (`kill` infinite) takes nobody more
pub(crate) fn who_joins(
    n: usize,
    go: f32,
    mut fight: f32,
    least: impl Fn(usize) -> f32,
    walk: impl Fn(usize) -> f32,
    kill: impl Fn(usize) -> f32,
) -> Vec<(usize, f32)> {
    // still out: each with the least its walk can be, and the walk itself once made
    let mut out: Vec<(usize, f32, Option<f32>)> = (0..n).map(|i| (i, least(i), None)).collect();
    let mut come: Vec<(usize, f32)> = Vec::new();
    while fight.is_finite() {
        let (end, had) = (go + fight, come.len());
        out.retain_mut(|(i, l, w)| {
            if *l >= end {
                return true;
            }
            let at = *w.get_or_insert_with(|| walk(*i));
            if at < end {
                come.push((*i, at));
            }
            at >= end
        });
        if come.len() == had {
            break;
        }
        for c in &come[had..] {
            fight += kill(c.0);
        }
    }
    come
}

#[cfg(test)]
mod join_tests {
    use super::{later_by, who_joins};
    use std::cell::Cell;

    // v1a187 13:21: a Rover alone at the extractor, their Commander standing 1,360 away counted into the fight, and the
    // rescue refused. One that stands or drives off joins no fight; and rs245 23:14, the opposite: Levelers that drive at the
    // building are in it as soon as they can be, one coming aslant later
    #[test]
    fn only_who_is_coming_joins_the_fight() {
        let foes = [((0.0, 900.0), (0.0, 0.0)), ((0.0, 300.0), (0.0, -50.0)), ((0.0, 300.0), (0.0, 50.0)), ((0.0, 300.0), (40.0, 30.0))];
        let walk = |i: usize| {
            let (to, v): ((f32, f32), (f32, f32)) = foes[i];
            to.0.hypot(to.1) / 50.0 * later_by(to, v, 50.0)
        };
        assert_eq!(who_joins(4, 0.0, 8.0, |_| 0.0, walk, |_| 0.1), vec![(2, 6.0)]);
        assert_eq!(who_joins(4, 0.0, 11.0, |_| 0.0, walk, |_| 0.1).len(), 2);
    }

    // The failure it holds off: every enemy known walked to the building again each time one more joined the fight, 23,800
    // walks in one game minute (v1a94 replayed, 41:00-41:55). 100 foes 1 s apart on the line, each 0.5 s to kill, all past a
    // way twice the line: walked is only who the line lets in, and each once
    #[test]
    fn a_foe_is_walked_to_the_fight_once() {
        let asked = Cell::new(0usize);
        let come = who_joins(100, 2.0, 3.0, |i| i as f32, |i| {
            asked.set(asked.get() + 1);
            2.0 * i as f32
        }, |_| 0.5);
        // 0, 1, 2 at 0, 2, 4 s before 5.0; 3 at 6.0 before 6.5; 7.0 lets in nobody more
        assert_eq!(come, vec![(0, 0.0), (1, 2.0), (2, 4.0), (3, 6.0)]);
        assert_eq!(asked.get(), 7, "0-6 are let in by the line, each walked once");
    }

    // The opposite: one kept out at first is let in once those before it have made the fight longer, and one the ground
    // keeps out (no way there) never is
    #[test]
    fn who_comes_late_joins_a_fight_grown_longer() {
        let walk = |i: usize| [1.0, 5.0, 9.0, f32::INFINITY][i];
        assert_eq!(who_joins(4, 0.0, 2.0, |_| 0.0, walk, |_| 4.0).len(), 3);
        assert_eq!(who_joins(4, 0.0, 2.0, |_| 0.0, walk, |_| 1.0).len(), 1);
        // a foe we can't kill ends the count: the fight is refused anyway
        assert_eq!(who_joins(4, 0.0, 2.0, |_| 0.0, walk, |_| f32::INFINITY).len(), 1);
        assert_eq!(who_joins(4, 0.0, f32::INFINITY, |_| 0.0, walk, |_| 1.0).len(), 0);
    }
}

#[cfg(test)]
mod nearest_tests {
    use super::*;
    use std::cell::Cell;

    /// 60 sites on a line and a fighter at each of 150 places: the walk is the line, or three times it past a cliff
    fn walks(cliff: impl Fn(usize, usize) -> bool) -> usize {
        let asked = Cell::new(0usize);
        for f in 0..150usize {
            let line = |i: usize| (i as f32 * 100.0 - f as f32 * 40.0).abs();
            let walk = |i: usize| line(i) * if cliff(f, i) { 3.0 } else { 1.0 };
            let all = (0..60).map(walk).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
            let got = nearest_of(60, line, |i| {
                asked.set(asked.get() + 1);
                walk(i)
            }).map(|x| x.1);
            assert_eq!(got, all, "fighter {f}");
        }
        asked.get()
    }

    // The failure it holds off: every fighter walked to every site at every tower setup, 9,000 walks here, frames of 4-5 s
    // in the owner's game of 2026-12-22
    #[test]
    fn a_fighter_is_not_walked_to_every_site() {
        let n = walks(|_, _| false);
        assert!(n < 9000 / 10, "{n} walks of 9000");
    }

    // The opposite: the site nearest on the map but behind a cliff is not the nearest one, nor is one no ground leads to
    #[test]
    fn the_nearest_by_the_line_is_not_taken_behind_a_cliff() {
        walks(|f, i| (f * 40 + 50) / 100 == i);
        assert_eq!(nearest_of(3, |i| i as f32, |i| if i == 0 { f32::INFINITY } else { i as f32 + 1.0 }), Some((2.0, 1)));
        assert_eq!(nearest_of(2, |_| 0.0, |_| f32::INFINITY), Some((f32::INFINITY, 0)));
        assert_eq!(nearest_of(0, |_| 0.0, |_| 0.0), None);
    }

    // The failure it holds off: every spot left walked to at every claim of theirs, 8.5 million walks in a 31-minute game
    // (v1a80 replayed). With a look that saw the spot empty the claim is not in the order of the walks: the same pick still
    #[test]
    fn a_claim_is_not_walked_to_every_spot() {
        let asked = Cell::new(0usize);
        for c in 0..100usize {
            let line = |i: usize| (i as f32 * 100.0 - c as f32 * 80.0).abs() / 50.0;
            let walk = |i: usize| line(i) * if i % 7 == 3 { 2.5 } else { 1.0 };
            let empty = |i: usize| if i % 5 == 0 { (c % 40) as f32 } else { f32::NEG_INFINITY };
            let up = |i: usize| claim_up(empty(i), walk(i) + 20.0, 20.0);
            let all = (0..80).map(|i| (up(i), i)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let got = nearest_of(80, |i| claim_least(empty(i), line(i) + 20.0), |i| {
                asked.set(asked.get() + 1);
                up(i)
            });
            assert_eq!(got, Some(all), "claim {c}");
        }
        assert!(asked.get() < 8000 / 10, "{} walks of 8000", asked.get());
    }
}

impl Brain {
    /// `travel_line_secs` with the ground's length given by `len`, asked only where the trip has one: for a caller that
    /// weighs builders of several kinds over one way, asked once for each move type (`Brain::crew_busy`)
    pub(crate) fn work_secs_by(&self, b: &Def, from: Vec3, to: Vec3, len: impl FnOnce() -> f32) -> f32 {
        let straight = from.d2(&to);
        if !self.can_work(b, from, to) {
            return f32::INFINITY;
        }
        if straight <= b.build_distance {
            return 0.0;
        }
        if b.speed <= 0.0 {
            return f32::INFINITY;
        }
        secs_over(len(), straight, b.build_distance, b.speed)
    }
}
