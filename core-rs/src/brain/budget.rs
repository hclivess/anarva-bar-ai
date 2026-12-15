//! Layer 4 of the brain (docs/wiki/architecture.md): what runs this frame. The frame's share of looks, by kind, and the
//! charge of the pick being weighed, in one place: a memo's miss charges its look here (`Brain::memo`), an estimator
//! never asks. A guard, to be removed once every decision is bounded by change (CLAUDE.md §3; docs/wiki/frame-budget.md).

use std::cell::Cell;

/// the kinds of look a pick's share is counted in (`may_miss`): a cache miss in the job search, a plan played in the
/// economy simulator
pub const LOOK: usize = 0;
pub const PLAN: usize = 1;
/// a spot a new constructor's value weighs (`constructor_value_now`), and a site a tower job weighs (`options`)
pub const SPOT: usize = 2;
pub const SITE: usize = 3;
/// a walk's length asked of the engine (`path_len`): its own kind, as it costs 40 times a cache miss
pub const WALK: usize = 4;
/// a build site searched by the engine (`build_site`): uncounted, a builder's order took 137-193 in one frame
pub const BUILD: usize = 5;
/// a walk field the ground model works out (`start::walk_len`): a search over the ground's pieces, ours, no engine question
pub const FIELD: usize = 6;
pub const KINDS: usize = 7;
/// the walks a pick cut short takes again when it goes on: a tower site walk's results are not kept (a spot walk's are,
/// spot by spot: `cv_spot_cache`)
pub const REDONE: [usize; 1] = [SITE];
/// A frame's time in all, an engine fact: 30 frames a second
pub const FRAME_MS: f64 = 1000.0 / 30.0;
/// What one look of each kind costs, measured, never picked: on the frames where that kind is most of the work, the
/// frame's milliseconds over its count, the 99th percentile over the gate games replayed (`tools/perf_check.py --cost`,
/// 2026-12-02: rs273 Glitters to 30:00 and rs266 to 40:00). A look (a cache miss) 0.018 ms at the median, 0.102 at the
/// 99th; a job of a plan played in the economy 0.037 at the 99th (a plan is charged by its jobs: charged as one at 0.41,
/// a late plan of many jobs ran over, rs273 24:00); a spot a new constructor's value weighs 0.012-0.013 and 0.071;
/// a site a tower job weighs 0.047-0.094 and 0.249 (0.402 at the 99th of looks, rs273, once the hunt was
/// merged by kind: the largest measured). A frame takes looks while their cost fits in `FRAME_MS`
/// (`frame_left`), counted, so the same game decides the same on any machine; `perf_check --cost` measures them again
/// and fails when a replay's 99th percentile is above these
/// A walk's length the engine works out (`path_len`) 3.991 ms at the 99th percentile of each frame's mean, 0.092 at
/// the median (rs275, the first tape with the engine's own time, `T cmd 17`, 31,884 frames to the end): charged as a
/// cache miss (0.102), a lab's decision took 25-89 of them in one frame, 111-368 ms (rs275 replayed, 21:00-25:00).
/// Charged at the 99.9th (6.092), picks starved: 80 replayed, none in minutes 15, 18, 19 (97 at the 99th; rs275 to 25:00)
/// A build site the engine searches (`Map_findClosestBuildSite`) 3.178 ms at the 99th percentile of each frame's mean,
/// 0.422 at the median (rs275, `T Map_findClosestBuildSite`, 16,479 frames): one frame of a builder's order asked 137
/// (35.7 ms live, f=41180); replayed with the walks and searches budgeted (`perf_check --cost`, rs275 to 25:00) a
/// search measured 3.186-3.225 at the 99th and a site 0.397-0.447 over two runs (the larger kept), the rest under their
/// constants (look 0.065, plan 0.031, spot 0.055)
/// Walks and searches charged at the 99.9th percentile (6.092, 5.229): at the 99th, the frames where several of the tail's
/// walks or searches came together ran 34-47 ms (16 frames to 25:00, rs275 replayed with the questions bound by change:
/// 8 walks at 5.2 ms against 3.991 charged, f=42117), and picks no longer starve at it (the site and queue caches)
/// A walk field of the ground model, not the engine's walk: charged as the engine's walk (6.092), a pick at 33:00 took
/// 2-5 of them a frame and was cut every frame for the rest of the minute, each attempt redoing its cheap part
/// (rs275 replayed 32:00-33:00, `ANV-ATTEMPT`: 1,599 attempts of 8 builders, the commander 401); a field measured
/// 0.25 ms at the mean (rs275, `walk_field` 7,117 in 1,958 ms) and 2.5 at the most of a minute's mean
pub const LOOK_MS: [f64; KINDS] = [0.102, 0.037, 0.071, 0.447, 6.092, 5.229, 2.5];
/// the same for one army pass or one attack target it weighs (`army_share`): 0.022-0.030 ms at the median, 0.073 at
/// the 99th on rs266; 0.188 at the 99th on rs275 to 25:00 (`perf_check --cost`), the walks of army routes now counted
/// with the pass
pub const ARMY_MS: f64 = 0.188;

pub struct Budget {
    /// looks of each kind (`LOOK`, `PLAN`) a pick may still take this frame (`may_miss`; unlimited outside a pick),
    /// whether it ran out, the looks taken this update and in the last, and the update they are counted in
    pub miss_left: [Cell<i64>; KINDS],
    /// (shared with `Game::asking`: a fact the world read has not read yet cuts the pick the same way)
    pub miss_over: std::rc::Rc<Cell<bool>>,
    pub miss_now: [Cell<i64>; KINDS],
    pub miss_last: [Cell<i64>; KINDS],
    pub miss_period: Cell<i32>,
    /// the counted cost this frame may still take, in milliseconds of measured look cost (`LOOK_MS`, `ARMY_MS`): the
    /// ceiling every share is under (owner, 2026-12-02: "anything that grows without limit is unacceptable")
    pub frame_left: Cell<f64>,
    /// what the pick being weighed has charged (ms, at `LOOK_MS`) and what it may charge before it can be cut: when it
    /// goes again after a cut, what that attempt must take again (the walks nothing keeps, `REDONE`) and the take it was
    /// cut at, so each attempt gets past the one before and every pick ends. The looks and plans it found are kept for
    /// the retry (the caches, `plan_seen`) and cost it nothing; counted in, the retry spent their whole charge on new
    /// plans uncut (rs273 replayed, 24:00: 234 plans, 81 ms on one frame). Cut where the frame filled, a pick went again
    /// from its start and redid the walks nothing keeps (a spot or site walk), and was cut at the same place every frame:
    /// the commander stood idle 2 minutes (vfy274, Glitters, 2026-12-02: no `[ANV-PICK]`, `lab=596` calls a minute)
    pub pick_spent: Cell<f64>,
    pub pick_floor: Cell<f64>,
    /// this attempt's charge for walks a retry takes again, and the take it was cut at (ms)
    pub pick_redone: Cell<f64>,
    pub pick_cut_ms: Cell<f64>,
    /// every look ever taken, by kind (`may_miss`), and every army pass and weighed target (`army_share`); with
    /// `ANV_FRAMES` set, each frame's milliseconds and its looks go to stderr (`[ANV-FRAME]`): what one look costs,
    /// measured by `tools/perf_check.py --cost`, sets how many a frame may take (`LOOK_MS`)
    pub looks_ever: [Cell<i64>; KINDS],
    pub army_ever: Cell<i64>,
}

impl Default for Budget {
    /// A budget with nothing taken yet: every kind's looks unbounded (`i64::MAX`), no frame ceiling (`f64::INFINITY`),
    /// no period begun (`miss_period` -1) and every count at zero
    fn default() -> Self {
        Budget {
            miss_left: std::array::from_fn(|_| Cell::new(i64::MAX)),
            miss_over: Default::default(),
            miss_now: Default::default(),
            miss_last: Default::default(),
            miss_period: Cell::new(-1),
            frame_left: Cell::new(f64::INFINITY),
            pick_spent: Cell::new(0.0),
            pick_floor: Cell::new(0.0),
            pick_redone: Cell::new(0.0),
            pick_cut_ms: Cell::new(0.0),
            looks_ever: Default::default(),
            army_ever: Cell::new(0),
        }
    }
}

impl Budget {
    /// Whether `n` looks of kind `k` that can't be split (one walk over `n` spots) may be taken now, in update `period`:
    /// within the kind's share and the frame's ceiling, or at once whatever they cost until the pick has charged more
    /// than its last attempt (`pick_floor`; none for a new pick, so its first take always goes) - a walk longer than a
    /// frame's ceiling would otherwise never be taken, and it is bounded by the map's spots or sites. Once not,
    /// `miss_over` holds until the pick ends
    pub fn take(&self, k: usize, n: i64, period: i32) -> bool {
        self.turn(period);
        if self.miss_over.get() {
            return false;
        }
        // no cap (owner, 2026-12-04: "remove the frame cap"): every look is taken and counted. Cut at the frame's share,
        // a constructor's job draw ran out on every attempt and began again: 1,558 searches begun in game minute 18, 18
        // finished, 1,446 of them cut in the draw (sim q18, `[ANV-SEARCH]` cut.jobs)
        let (l, room, cost) = (self.miss_left[k].get(), self.frame_left.get(), LOOK_MS[k] * n as f64);
        self.miss_left[k].set(l.saturating_sub(n));
        self.frame_left.set(room - cost);
        self.pick_spent.set(self.pick_spent.get() + cost);
        if REDONE.contains(&k) {
            self.pick_redone.set(self.pick_redone.get() + cost);
        }
        self.miss_now[k].set(self.miss_now[k].get() + n);
        self.looks_ever[k].set(self.looks_ever[k].get() + n);
        true
    }

    /// a new update: its looks start from none, the last update's kept (`miss_last`)
    pub fn turn(&self, period: i32) {
        if self.miss_period.get() != period {
            for k in 0..KINDS {
                self.miss_last[k].set(self.miss_now[k].replace(0));
            }
            self.miss_period.set(period);
        }
    }

    /// whether the pick under way was cut this frame: what it worked out after the cut is not kept (`Brain::keep`)
    pub fn cut(&self) -> bool {
        self.miss_over.get()
    }
}
