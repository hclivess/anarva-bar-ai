//! The ground, read once (Vritrasura108, #98: "analyze the heightmap and compare with unit maxslope value ... If the
//! heightmap is masked by the maxslope value you will get all possible traversable paths for specific unit").
//!
//! The engine's slope map (squares of 16 elmos) and heightmap are read at start. A move type's ground is the squares
//! it can stand on: slope within its max slope, and water within its depth (a ship: the water deep enough). The walk
//! to a place is a distance field from it over that ground (8 neighbours, the step's length), made once per place and
//! move type and kept: every builder's walk to that place is then a lookup, no question to the engine. Asked of the
//! engine one walk at a time, the builders' walks were 99% the answer they had a moment before (vfy279 replayed,
//! 1:00-2:00: `path length@travel` 14406 of 14548), and the start's 93k (vfy279 `walk_s`).
//!
//! A building of either side changes the ground under its footprint (`change`): fields made after it see it. Checked against the engine's own answers on
//! every tape (`examples/ground_check.rs`).
use crate::det::HashMap;
use crate::game::Vec3;
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// a slope-map square's side, in elmos (engine fact: the slope map is half the heightmap's resolution, 8 elmos a
/// heightmap square)
pub const SQ: f32 = 16.0;

/// What a move type can stand on: its max slope (the slope map's own scale) and the water depths it moves in
#[derive(Clone, Copy, Debug)]
pub struct Mover {
    pub max_slope: f32,
    /// the deepest water it walks (land units; ships and hovercraft: infinite)
    pub max_depth: f32,
    /// the least water it needs (ships: above 0)
    pub min_water: f32,
}

pub struct Ground {
    pub w: usize,
    pub h: usize,
    slope: Vec<f32>,
    /// water depth per square (0 on land), from the heightmap (the mean of its four heightmap squares)
    depth: Vec<f32>,
    /// squares a standing building covers (either side)
    blocked: RefCell<Vec<bool>>,
    movers: HashMap<i32, Mover>,
    /// per (move type, place's square): the walk to it from every square (elmos; infinite: no way) and the update it
    /// was last read in
    fields: RefCell<HashMap<(i32, u32), (std::rc::Rc<Vec<f32>>, i32)>>,
    /// fields made so far (each one counted as the frame's `GROUND` work)
    pub made: std::cell::Cell<i64>,
}

impl Ground {
    /// `heights`: the heightmap (squares of 8 elmos, `2*w` wide), empty when not known (land everywhere)
    pub fn new(slope: Vec<f32>, w: usize, heights: &[f32], movers: HashMap<i32, Mover>) -> Ground {
        let h = if w == 0 { 0 } else { slope.len() / w };
        let hw = 2 * w;
        let depth = (0..w * h)
            .map(|i| {
                let (x, z) = (i % w, i / w);
                let at = |dx: usize, dz: usize| heights.get((2 * z + dz) * hw + 2 * x + dx).copied().unwrap_or(1.0);
                let mean = (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4.0;
                (-mean).max(0.0)
            })
            .collect();
        Ground {
            w,
            h,
            slope,
            depth,
            blocked: RefCell::new(vec![false; w * h]),
            movers,
            fields: Default::default(),
            made: Default::default(),
        }
    }

    pub fn knows(&self, pt: i32) -> bool {
        self.w > 0 && self.movers.contains_key(&pt)
    }

    fn sq(&self, p: Vec3) -> usize {
        let x = ((p.x / SQ) as isize).clamp(0, self.w as isize - 1) as usize;
        let z = ((p.z / SQ) as isize).clamp(0, self.h as isize - 1) as usize;
        z * self.w + x
    }

    fn stands(&self, m: &Mover, i: usize, blocked: &[bool]) -> bool {
        let d = self.depth[i];
        !blocked[i] && self.slope[i] <= m.max_slope && d <= m.max_depth && d >= m.min_water
    }

    /// Is the walk to `to` for move type `pt` already known (a lookup, no work)?
    pub fn has(&self, pt: i32, to: Vec3) -> bool {
        self.fields.borrow().contains_key(&(pt, self.sq(to) as u32))
    }

    /// The walk from `from` to within `goal` of `to` for move type `pt` (elmos), as the engine's approximate path length
    /// gives it: at least the straight line; `None` when there is no way. `now`: this update, to keep the fields in use
    pub fn length(&self, pt: i32, from: Vec3, to: Vec3, goal: f32, now: i32) -> Option<f32> {
        let f = self.field(pt, to, now)?;
        let d = f[self.sq(from)];
        if !d.is_finite() {
            return None;
        }
        // the field runs square centre to square centre: the ends' offsets within their squares are in the straight
        // line, which the length is never under
        let straight = from.d2(&to);
        Some((d - goal).max(straight))
    }

    /// The field to `to` for move type `pt`: kept, or made now (counted in `made`)
    pub fn field(&self, pt: i32, to: Vec3, now: i32) -> Option<std::rc::Rc<Vec<f32>>> {
        let m = *self.movers.get(&pt)?;
        let key = (pt, self.sq(to) as u32);
        if let Some(v) = self.fields.borrow_mut().get_mut(&key) {
            v.1 = now;
            return Some(v.0.clone());
        }
        let f = std::rc::Rc::new(self.make(&m, key.1 as usize));
        self.made.set(self.made.get() + 1);
        let mut c = self.fields.borrow_mut();
        // kept while in use: what no update since the last asked for is let go (anything that grows without limit is
        // unacceptable: owner, 2026-12-02)
        c.retain(|_, v| v.1 >= now - 1);
        c.insert(key, (f.clone(), now));
        Some(f)
    }

    /// Dijkstra from the place's square over the move type's ground. A place on ground the mover can't stand on (an
    /// extractor on a ledge, a site inside a building's footprint) is reached from its neighbours: the search starts at
    /// it whatever it is
    fn make(&self, m: &Mover, start: usize) -> Vec<f32> {
        let (w, h) = (self.w as isize, self.h as isize);
        let blocked = self.blocked.borrow();
        let mut d = vec![f32::INFINITY; self.slope.len()];
        let mut q = BinaryHeap::new();
        d[start] = 0.0;
        q.push(Reverse((0u32, start as u32)));
        let diag = SQ * std::f32::consts::SQRT_2;
        while let Some(Reverse((k, i))) = q.pop() {
            let i = i as usize;
            let di = f32::from_bits(k);
            if di > d[i] {
                continue;
            }
            let (x, z) = ((i % self.w) as isize, (i / self.w) as isize);
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (nx, nz) = (x + dx, z + dz);
                if nx < 0 || nz < 0 || nx >= w || nz >= h {
                    continue;
                }
                let n = (nz * w + nx) as usize;
                if !self.stands(m, n, &blocked) {
                    continue;
                }
                // a diagonal step needs both squares beside it (the engine's walkers don't cut a corner)
                if dx != 0 && dz != 0 {
                    let (a, b) = ((z * w + nx) as usize, (nz * w + x) as usize);
                    if !self.stands(m, a, &blocked) || !self.stands(m, b, &blocked) {
                        continue;
                    }
                }
                let nd = di + if dx != 0 && dz != 0 { diag } else { SQ };
                if nd < d[n] {
                    d[n] = nd;
                    // non-negative floats order as their bits
                    q.push(Reverse((nd.to_bits(), n as u32)));
                }
            }
        }
        d
    }

    /// A building of half-size (`hx`, `hz`) elmos went up (`up`) or came down at `at`: its squares are blocked or freed
    /// for the fields made from now on. A kept field is not let go: a building turns a walk by at most its own
    /// perimeter (it is gone round), and a field is let go anyway once no update asks for it (`field`); let go at every
    /// building, a field is made again for every walk, as the engine was asked again (vfy279 `path length@travel`)
    pub fn change(&self, at: Vec3, hx: f32, hz: f32, up: bool) {
        if self.w == 0 {
            return;
        }
        let (x0, x1) = (((at.x - hx) / SQ).floor().max(0.0) as usize, (((at.x + hx) / SQ).ceil() as usize).min(self.w));
        let (z0, z1) = (((at.z - hz) / SQ).floor().max(0.0) as usize, (((at.z + hz) / SQ).ceil() as usize).min(self.h));
        let mut b = self.blocked.borrow_mut();
        for z in z0..z1 {
            for x in x0..x1 {
                b[z * self.w + x] = up;
            }
        }
    }
}
