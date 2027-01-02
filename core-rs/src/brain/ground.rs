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

/// What a move type can stand on: its max slope (the slope map's own scale) and the water depths it moves in; and how
/// the ground slows it (`speed_mod`)
#[derive(Clone, Debug, Default)]
pub struct Mover {
    pub max_slope: f32,
    /// the deepest water it walks (land units; ships and hovercraft: infinite)
    pub max_depth: f32,
    /// the least water it needs (ships: above 0)
    pub min_water: f32,
    /// `Def::slope_mod`, `Def::speed_class`, `Def::depth_mod`
    pub slope_mod: f32,
    pub class: i32,
    pub depth_mod: Vec<f32>,
    /// how many heightmap squares (8 elmos) beside a building it can't stand in: QTPFS closes a heightmap square for a
    /// move type while a structure's square lies within `xsize >> 1` of it (Recoil `QTPFS::NodeLayer::Update`,
    /// `rangeIsBlocked` over the mover's footprint; `xsize` is `MoveData_getXSize`, the footprint x2 made odd by
    /// `MoveDefHandler`): Construction Vehicle (TANK3, xsize 5): 2. Shown by v1a76's truck: memory drove it through the
    /// 24-elmo gap between a Solar Collector and an extractor that the engine closed, and it went round by z 2240
    pub reach: usize,
}

impl Mover {
    /// `reach` from the move type's `MoveData_getXSize` (0 or none: no footprint known, the building's own squares only)
    pub fn reach_of(xsize: i32) -> usize {
        xsize.max(0) as usize >> 1
    }
}

/// The engine's speed factor for a mover on one square, walking along `dir` (a unit xz vector): Recoil
/// `CMoveMath::GetPosSpeedMod` with the move direction (what `GroundMoveType` moves by). dirSlopeMod = -dir . the
/// square's normal in xz normalised (`centerNormals2D`, `Normalize2D`): the cosine to the uphill, the steepness is `slope`.
/// - tank, bot (`GroundSpeedMod`): 1/(1 + max(0, slope x dirSlopeMod) x slopeMod), under water x the water's cost x
///   `GetDepthMod`;
/// - hover (`HoverSpeedMod`): on water 1, or 0 when the water's damage reaches `MAX_ALLOWED_WATER_DAMAGE_HMM` (1e4,
///   `noHoverWaterMove`), on land the same slope term;
/// - ship (`ShipSpeedMod`): 1 where it stands (too shallow is `stands`' wall);
/// each x the terrain type's speed for its class. `water_dmg` is the map's (`Map_getWaterDamage`): the water's cost is
/// Recoil `MoveDefHandler`'s `waterDamageCost` = 1/(1 + damage x 0.1), 0 from `MAX_ALLOWED_WATER_DAMAGE_GMM` (1e3). A fact the engine didn't give (an old tape: no depth modifiers, no
/// typemap) leaves its factor out
pub fn speed_mod(m: &Mover, slope: f32, grad: (f32, f32), depth: f32, dir: (f32, f32), terrain: f32, water_dmg: f32) -> f32 {
    let water_cost = if water_dmg >= 1e3 { 0.0 } else { 1.0 / (1.0 + water_dmg * 0.1) };
    let gl = (grad.0 * grad.0 + grad.1 * grad.1).sqrt();
    let dsm = if gl > 0.0 { (grad.0 * dir.0 + grad.1 * dir.1) / gl } else { 0.0 };
    let climb = 1.0 / (1.0 + (slope * dsm).max(0.0) * m.slope_mod);
    let s = match m.class {
        0 | 1 => {
            let mut s = climb;
            if depth > 0.0 {
                s *= water_cost;
                // (a depth modifier of 0 in shallow water is a fact not given, not a wall: the engine's is 1/c, c >= 0)
                if m.depth_mod.first().is_some_and(|f| *f > 0.0) {
                    let k = (depth.floor() as usize).min(m.depth_mod.len() - 1);
                    let k1 = (k + 1).min(m.depth_mod.len() - 1);
                    let t = (depth - k as f32).clamp(0.0, 1.0);
                    s *= m.depth_mod[k] * (1.0 - t) + m.depth_mod[k1] * t;
                }
            }
            s
        }
        2 => if depth > 0.0 { if water_dmg >= 1e4 { 0.0 } else { 1.0 } } else { climb },
        3 => 1.0,
        _ => return 1.0,
    };
    s * terrain
}

pub struct Ground {
    pub w: usize,
    pub h: usize,
    slope: Vec<f32>,
    /// water depth per square (0 on land), from the heightmap (the mean of its four heightmap squares)
    depth: Vec<f32>,
    /// the ground's rise per elmo (x, z) per square, from the heightmap (`speed_mod`'s normal)
    grad: Vec<(f32, f32)>,
    /// the terrain types' speed per square, by move class (`Game::speed_mod_map`; none: 1)
    terrain: HashMap<i32, Vec<f32>>,
    /// `Game::water_damage`
    water_dmg: f32,
    /// squares a standing building covers (either side)
    blocked: RefCell<Vec<bool>>,
    /// heightmap squares (8 elmos, `2w` wide) a building stands on, either side (`cover8`)
    fine: RefCell<Vec<bool>>,
    /// per reach (`Mover::reach`, 0 first): how many covered heightmap squares lie within that reach of each heightmap
    /// square (closed to such a mover while above 0), and per ground square how many of its four heightmap squares are
    /// closed (it stands while one is open: a mover's middle can be there). Kept up to date square by square in
    /// `cover8`: a building costs its own squares x the reach's area, once
    near: RefCell<Vec<(usize, Vec<u16>, Vec<u8>)>>,
    movers: HashMap<i32, Mover>,
    /// each move type's twin: the first (lowest id) with the same move data. Its ground is the same fact, so every cache
    /// keyed by move type (pieces, fields) is kept once under the twin (BAR's 25 move types in a 1v1's trees; each read
    /// apart, 0.9 s of pieces before frame 0, per team)
    canon: HashMap<i32, i32>,
    /// per (move type, place's square): the walk to it from every square (elmos; infinite: no way) and the update it
    /// was last read in
    fields: RefCell<HashMap<(i32, u32), (std::rc::Rc<Vec<f32>>, i32)>>,
    /// each move type's parts of the map by slope and water alone, and the least its pace can be (`way`): made once
    parts: RefCell<HashMap<i32, std::rc::Rc<(Vec<u32>, f32)>>>,
    /// fields made so far (each one counted as the frame's `GROUND` work)
    pub made: std::cell::Cell<i64>,
    /// the ground's own facts folded to one number (slope, depth, rise, water damage): what a move type's pieces rest on
    /// beside where it stands, so another AI of the process on the same map takes them as made (`SHARED`)
    print: std::cell::Cell<Option<u64>>,
    /// every kind of ground the move types ask for (`stand_key`), and for each the squares it can stand on, a bit for
    /// every 8 elmos of a row, a row for every 16
    stand_bits: std::cell::OnceCell<(Vec<[u32; 3]>, Vec<Vec<u64>>)>,
}

/// One fold step of a fingerprint (FNV-1a over 64-bit words)
fn fold(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x0000_0100_0000_01b3)
}

thread_local! {
    /// Every move type's pieces made in this process, by what they rest on (`Ground::coarse`): the pieces are a fact of
    /// the map, the same for every AI on it. Each AI made its own, the owner's 7v7 on All That Glitters (2026-12-10):
    /// 14 Anarvas x 0.94 s on frame 1 (`walk_pieces=941/6`), and 14 copies of every move type's squares held. Weak: an
    /// entry lasts while an AI holds it
    static SHARED: RefCell<crate::det::HashMap<u64, std::rc::Weak<CoarseCore>>> = RefCell::new(Default::default());
}

impl Ground {
    /// `heights`: the heightmap (squares of 8 elmos, `2*w` wide), empty when not known (land everywhere)
    pub fn new(slope: Vec<f32>, w: usize, heights: &[f32], movers: HashMap<i32, Mover>) -> Ground {
        let h = slope.len().checked_div(w).unwrap_or(0);
        let hw = 2 * w;
        let depth = (0..w * h)
            .map(|i| {
                let (x, z) = (i % w, i / w);
                let at = |dx: usize, dz: usize| heights.get((2 * z + dz) * hw + 2 * x + dx).copied().unwrap_or(1.0);
                let mean = (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4.0;
                (-mean).max(0.0)
            })
            .collect();
        // the rise across each square, from the heightmap 16 elmos apart (8-elmo heightmap squares)
        let grad = (0..w * h)
            .map(|i| {
                let (x, z) = (i % w, i / w);
                let hh = heights.len() / hw.max(1);
                if hh < 2 || hw < 2 {
                    return (0.0, 0.0);
                }
                // (the far edge of the last square reads its own row: the map's edge)
                let at = |dx: usize, dz: usize| heights[(2 * z + dz).min(hh - 1) * hw + (2 * x + dx).min(hw - 1)];
                let (a, b, c, d) = (at(0, 0), at(2, 0), at(0, 2), at(2, 2));
                (((b + d) - (a + c)) / 32.0, ((c + d) - (a + b)) / 32.0)
            })
            .collect();
        let mut ids: Vec<i32> = movers.keys().copied().collect();
        ids.sort_unstable();
        let same = |a: &Mover, b: &Mover| {
            let bits = |m: &Mover| {
                let mut v = vec![m.max_slope.to_bits(), m.max_depth.to_bits(), m.min_water.to_bits(), m.slope_mod.to_bits(), m.class as u32];
                v.extend(m.depth_mod.iter().map(|x| x.to_bits()));
                v.push(m.reach as u32);
                v
            };
            bits(a) == bits(b)
        };
        let mut canon: HashMap<i32, i32> = Default::default();
        for (k, &pt) in ids.iter().enumerate() {
            let twin = ids[..k].iter().copied().find(|q| canon.get(q) == Some(q) && same(&movers[q], &movers[&pt]));
            canon.insert(pt, twin.unwrap_or(pt));
        }
        let mut reaches: Vec<usize> = movers.values().map(|m| m.reach).collect();
        reaches.push(0);
        reaches.sort_unstable();
        reaches.dedup();
        let near = reaches.into_iter().map(|r| (r, vec![0u16; 4 * w * h], vec![0u8; w * h])).collect();
        Ground {
            near: RefCell::new(near),
            fine: RefCell::new(vec![false; 4 * w * h]),
            w,
            h,
            slope,
            depth,
            grad,
            terrain: Default::default(),
            water_dmg: 0.0,
            blocked: RefCell::new(vec![false; w * h]),
            movers,
            canon,
            fields: Default::default(),
            parts: Default::default(),
            made: Default::default(),
            print: Default::default(),
            stand_bits: std::cell::OnceCell::new(),
        }
    }

    /// The move type whose ground `pt`'s is (`canon`): itself when none before it moves the same
    pub fn canon(&self, pt: i32) -> i32 {
        self.canon.get(&pt).copied().unwrap_or(pt)
    }

    /// The ground's speeds, read once with it: the terrain types' per move class and the water's damage
    pub fn set_terrain(&mut self, terrain: HashMap<i32, Vec<f32>>, water_dmg: f32) {
        self.terrain = terrain;
        self.water_dmg = water_dmg;
    }

    /// The time a step on square `i` along `dir` costs, as elmos at full speed: 1/`speed_mod` (infinite: it can't move)
    fn pace(&self, m: &Mover, i: usize, dir: (f32, f32)) -> f32 {
        let t = self.terrain.get(&m.class).and_then(|v| v.get(i)).copied().unwrap_or(1.0);
        let s = speed_mod(m, self.slope[i], self.grad[i], self.depth[i], dir, t, self.water_dmg);
        if s > 0.0 { 1.0 / s } else { f32::INFINITY }
    }

    /// Whether the ground is loaded and has the move type `pt`'s mover, so walks of that type can be answered.
    pub fn knows(&self, pt: i32) -> bool {
        self.w > 0 && self.movers.contains_key(&pt)
    }

    /// The index of the fine square holding `p`, clamped to the map's edge.
    fn sq(&self, p: Vec3) -> usize {
        let x = ((p.x / SQ) as isize).clamp(0, self.w as isize - 1) as usize;
        let z = ((p.z / SQ) as isize).clamp(0, self.h as isize - 1) as usize;
        z * self.w + x
    }

    /// Whether mover `m` can stand on square `i`: not blocked by a building, no steeper than its slope limit, and
    /// water depth within what it can go in.
    fn stands(&self, m: &Mover, i: usize, blocked: &[u8]) -> bool {
        let d = self.depth[i];
        blocked[i] < 4 && self.slope[i] <= m.max_slope && d <= m.max_depth && d >= m.min_water
    }

    /// Where the bare ground lets move type `pt` stand, by heightmap square (8 elmos): its slope and water, no building
    /// read, off the map never. None when the type is not known. For the pocket test, which lays the buildings itself
    /// (`site::walls_read`)
    pub fn stander(&self, pt: i32) -> Option<impl Fn(i32, i32) -> bool + '_> {
        let m = self.movers.get(&self.canon(pt))?;
        let (w, h) = (2 * self.w as i32, 2 * self.h as i32);
        Some(move |x: i32, z: i32| {
            if x < 0 || z < 0 || x >= w || z >= h {
                return false;
            }
            let i = (z as usize / 2) * self.w + x as usize / 2;
            self.slope[i] <= m.max_slope && self.depth[i] <= m.max_depth && self.depth[i] >= m.min_water
        })
    }

    /// The slope of the square holding `p` (the slope map's scale; a tool's look at the ground)
    pub fn slope_at(&self, p: Vec3) -> f32 {
        self.slope[self.sq(p)]
    }

    /// The water depth of the square holding `p` (0 on land)
    pub fn depth_at(&self, p: Vec3) -> f32 {
        self.depth[self.sq(p)]
    }

    /// What `stander` asks of a square for move type `pt`: two of one answer stand on the same ground, however fast each
    /// drives over it (`canon` tells those apart). None when the type is not known
    pub fn stand_key(&self, pt: i32) -> Option<[u32; 3]> {
        let m = self.movers.get(&self.canon(pt))?;
        Some([m.max_slope, m.max_depth, m.min_water].map(f32::to_bits))
    }

    /// Where move type `pt` can stand, 64 squares of 8 elmos at a time: the function takes the bits of row `z` from square `x`
    /// on out of `row` where it can't (as `stander` says; off the map nothing stands). None for a type not known
    pub fn stand_rows(&self, pt: i32) -> Option<impl Fn(i32, i32, &mut [u64]) + '_> {
        let key = self.stand_key(pt)?;
        let (w, h) = (2 * self.w as i32, 2 * self.h as i32);
        let nw = (w as usize).div_ceil(64);
        let (keys, bits) = self.stand_bits.get_or_init(|| {
            let mut keys: Vec<[u32; 3]> = self.movers.keys().filter_map(|&p| self.stand_key(p)).collect();
            keys.sort_unstable();
            keys.dedup();
            let bits = keys.iter().map(|k| {
                let [s, deep, shallow] = k.map(f32::from_bits);
                let mut v = vec![0u64; nw * self.h];
                for i in 0..self.w * self.h {
                    if self.slope[i] <= s && self.depth[i] <= deep && self.depth[i] >= shallow {
                        let (x, z) = (2 * (i % self.w), i / self.w);
                        v[z * nw + x / 64] |= 3 << (x % 64);
                    }
                }
                v
            });
            let bits = bits.collect();
            (keys, bits)
        });
        let map = &bits[keys.binary_search(&key).ok()?];
        Some(move |x: i32, z: i32, row: &mut [u64]| {
            if z < 0 || z >= h {
                row.fill(0);
                return;
            }
            let line = &map[(z as usize / 2) * nw..][..nw];
            let word = |k: i32| usize::try_from(k).ok().and_then(|k| line.get(k)).copied().unwrap_or(0);
            let (k0, by) = (x.div_euclid(64), x.rem_euclid(64) as u32);
            for (k, v) in row.iter_mut().enumerate() {
                let k = k0 + k as i32;
                *v &= if by == 0 { word(k) } else { word(k) >> by | word(k + 1) << (64 - by) };
            }
        })
    }

    /// The map's width and height in elmos
    pub fn size(&self) -> (f32, f32) {
        (self.w as f32 * SQ, self.h as f32 * SQ)
    }

    /// Whether `p` lies on the map. Every other look here reads a place off it as the edge's square
    pub fn on_map(&self, p: Vec3) -> bool {
        (0.0..=self.w as f32 * SQ).contains(&p.x) && (0.0..=self.h as f32 * SQ).contains(&p.z)
    }

    /// Can move type `pt` stand at `p` (its square's slope and water); None when the type is not known
    pub fn stands_at(&self, pt: i32, p: Vec3) -> Option<bool> {
        let m = self.movers.get(&pt)?;
        Some(self.stands(m, self.sq(p), &self.closed(m)))
    }

    /// Is the walk to `to` for move type `pt` already known (a lookup, no work)?
    pub fn has(&self, pt: i32, to: Vec3) -> bool {
        self.fields.borrow().contains_key(&(pt, self.sq(to) as u32))
    }

    /// The walk from `from` to within `goal` of `to` for move type `pt` (elmos), as the engine's approximate path length
    /// gives it: at least the straight line; `None` when there is no way. `now`: this update, to keep the fields in use
    pub fn length(&self, pt: i32, from: Vec3, to: Vec3, goal: f32, now: i32) -> Option<f32> {
        let f = self.field(pt, to, now)?;
        // a walk from ground the mover can't stand on (a slope, a footprint) starts as the engine starts it: from the
        // nearest square that leads to the goal, the step there counted, searched ring by ring out to the first ring that
        // holds one (the field's own values; no new search). Measured on the rs277 tape (`ground_check --to 40`, 18,059
        // walks) against the engine's answers:
        //   - no snap: no way for 2,018 the engine walked;
        //   - the nearest square it stands on, whether it leads anywhere: no way for 1,757 the engine walked, a way for 30
        //     it had none for;
        //   - the nearest square that leads to the goal (this): a way for 231 (1.3%) the engine had none for, none
        //     missed. The engine's ground is looser than this model's 16-elmo squares (why is not
        //     known: it runs QTPFS, whose nodes go down to 8 elmos); erring to "a way" credits 1.3% of walks with a place they can't reach, erring to
        //     "no way" rules out 11% of starts
        let (fx, fz) = ((from.x / SQ) as isize, (from.z / SQ) as isize);
        let at = |x: isize, z: isize| -> f32 {
            if x < 0 || z < 0 || x >= self.w as isize || z >= self.h as isize {
                return f32::INFINITY;
            }
            f[z as usize * self.w + x as usize]
        };
        let mut d = at(fx, fz);
        let mut r = 1isize;
        // the engine refuses a start with no square the mover can stand on near it (measured on the tapes' answers, as
        // `block_stands` says; the code that does it isn't found yet). With one, even in a pocket closed off from the goal, it answers with the way to the nearest it
        // gets. Without this a ship asked to walk from a hill was put in the nearest sea, 1,024 elmos off, and given a
        // way (v1a50, the 5 ship and submarine types between the start boxes)
        if !d.is_finite() && !self.block_stands(pt, fx, fz) {
            return None;
        }
        while !d.is_finite() && r < self.w.max(self.h) as isize {
            for k in -r..=r {
                for (x, z) in [(fx + k, fz - r), (fx + k, fz + r), (fx - r, fz + k), (fx + r, fz + k)] {
                    let v = at(x, z);
                    if v.is_finite() {
                        let step = (((x - fx) * (x - fx) + (z - fz) * (z - fz)) as f32).sqrt() * SQ;
                        d = d.min(v + step);
                    }
                }
            }
            r += 1;
        }
        if !d.is_finite() {
            return None;
        }
        // the field runs square centre to square centre: the ends' offsets within their squares are in the straight
        // line, which the length is never under
        let straight = from.d2(&to);
        Some((d - goal).max(straight))
    }

    /// Square (`x`, `z`) of the slope map covered by a building or free again, one by one (the world holds each building's
    /// own squares, a lab's open yard among them; `change` takes a whole footprint)
    pub fn cover(&self, x: i32, z: i32, up: bool) {
        if x >= 0 && z >= 0 && (x as usize) < self.w && (z as usize) < self.h {
            self.blocked.borrow_mut()[z as usize * self.w + x as usize] = up;
        }
    }

    /// Heightmap square (`x`, `z`, 8 elmos) under a building or free again: told to every reach's counts when it changed
    pub fn cover8(&self, x: i32, z: i32, up: bool) {
        let (fw, fh) = (2 * self.w, 2 * self.h);
        if x < 0 || z < 0 || x as usize >= fw || z as usize >= fh {
            return;
        }
        let (x, z) = (x as usize, z as usize);
        {
            let mut b = self.fine.borrow_mut();
            if b[z * fw + x] == up {
                return;
            }
            b[z * fw + x] = up;
        }
        for (r, n, c) in self.near.borrow_mut().iter_mut() {
            let r = *r;
            for zz in z.saturating_sub(r)..(z + r + 1).min(fh) {
                for xx in x.saturating_sub(r)..(x + r + 1).min(fw) {
                    let k = &mut n[zz * fw + xx];
                    let was = *k > 0;
                    *k = if up { *k + 1 } else { k.saturating_sub(1) };
                    if was != (*k > 0) {
                        let q = &mut c[(zz / 2) * self.w + xx / 2];
                        *q = if up { *q + 1 } else { q.saturating_sub(1) };
                    }
                }
            }
        }
    }

    /// Per ground square, how many of its heightmap squares mover `m` can't stand in for buildings (4: none open)
    fn closed(&self, m: &Mover) -> std::cell::Ref<'_, [u8]> {
        std::cell::Ref::map(self.near.borrow(), |v| {
            v.iter().find(|e| e.0 == m.reach).map_or(v[0].2.as_slice(), |e| e.2.as_slice())
        })
    }

    /// The parts of the map move type `pt` can't leave (0: ground it can't stand on), by slope and water, buildings not
    /// read; and the least its pace can be, from the terrain types' speeds
    fn parts_for(&self, pt: i32, m: &Mover) -> std::rc::Rc<(Vec<u32>, f32)> {
        if let Some(p) = self.parts.borrow().get(&pt) {
            return p.clone();
        }
        let open = vec![0u8; self.slope.len()];
        let mut part = vec![0u32; self.slope.len()];
        let (mut n, mut q) = (0u32, Vec::new());
        for s in 0..part.len() {
            if part[s] != 0 || !self.stands(m, s, &open) {
                continue;
            }
            n += 1;
            part[s] = n;
            q.push(s);
            while let Some(i) = q.pop() {
                let (x, z) = (i % self.w, i / self.w);
                // (a diagonal step needs both squares beside it, so the four sides join all that it joins)
                let sides = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < self.w).then(|| i + 1),
                    (z > 0).then(|| i - self.w),
                    (z + 1 < self.h).then(|| i + self.w),
                ];
                for k in sides.into_iter().flatten() {
                    if part[k] == 0 && self.stands(m, k, &open) {
                        part[k] = n;
                        q.push(k);
                    }
                }
            }
        }
        let best = self.terrain.get(&m.class).map_or(1.0, |v| v.iter().copied().fold(1.0f32, f32::max));
        let r = std::rc::Rc::new((part, 1.0 / best));
        self.parts.borrow_mut().insert(pt, r.clone());
        r
    }

    /// Can `m` walk the straight line from `a` to within `stop` of `b`: every square on it stands
    fn clear(&self, m: &Mover, a: Vec3, b: Vec3, stop: f32, blocked: &[u8]) -> bool {
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let l = (dx * dx + dz * dz).sqrt();
        // looked at twice a square
        let n = (((l - stop).max(0.0)) / (SQ / 2.0)).ceil() as i32;
        let w = self.w;
        let mut last: Option<usize> = None;
        (0..=n).all(|k| {
            let t = (k as f32 * SQ / 2.0).min((l - stop).max(0.0)) / l.max(1e-6);
            let i = self.sq(Vec3::new(a.x + dx * t, 0.0, a.z + dz * t));
            // ...and from one square to the next corner to corner only where both squares beside the step stand, as the
            // search walks (`way`): a turn cut between two Solars' corners into a square that stands but has no way
            // out, at (1240,2696) beside the Vehicle Plant, and the builder in it stood there with every build refused
            // (sim ro7 u=2113 f=14913; rp3 u=1406, the `unfinished` stop at 15:12)
            let corner = last.is_some_and(|p| {
                let (px, pz, x, z) = (p % w, p / w, i % w, i / w);
                px != x && pz != z && (!self.stands(m, pz * w + x, blocked) || !self.stands(m, z * w + px, blocked))
            });
            last = Some(i);
            !corner && self.stands(m, i, blocked)
        })
    }

    /// Whether a unit of move type `pt` may stand with its middle on the heightmap square (8 elmos) holding `p`, as the
    /// engine tests a step (Recoil `CGroundMoveType::UpdatePos`, `isSquareOpen`): the ground of the square itself, and no
    /// building under the footprint it would take there (`TestMoveSquare`, objects over the whole footprint). Off the map: no
    pub fn open8(&self, pt: i32, p: Vec3) -> bool {
        let Some(m) = self.movers.get(&self.canon(pt)) else { return true };
        let (fw, fh) = (2 * self.w, 2 * self.h);
        if p.x < 0.0 || p.z < 0.0 || (p.x / 8.0) as usize >= fw || (p.z / 8.0) as usize >= fh {
            return false;
        }
        let i = self.sq(p);
        let d = self.depth[i];
        if self.slope[i] > m.max_slope || d > m.max_depth || d < m.min_water {
            return false;
        }
        let near = self.near.borrow();
        let n = near.iter().find(|e| e.0 == m.reach).unwrap_or(&near[0]);
        n.1[(p.z / 8.0) as usize * fw + (p.x / 8.0) as usize] == 0
    }

    /// Whether a building stands on the square of `p` (its own footprint, not the room a mover needs round it)
    pub fn built(&self, p: Vec3) -> bool {
        self.blocked.borrow().get(self.sq(p)).copied().unwrap_or(false)
    }

    /// Whether a unit of move type `pt` walks the straight line from `a` to `b` without standing on ground it can't, or a
    /// building, anywhere along it
    pub fn line_open(&self, pt: i32, a: Vec3, b: Vec3) -> bool {
        let Some(m) = self.movers.get(&self.canon(pt)) else { return true };
        self.clear(m, a, b, 0.0, &self.closed(m))
    }

    /// The point a unit's walk from `from` to within `reach` of `to` is steered at when the straight way is open, as the
    /// engine finds it (Recoil `MoveDef::DoRawSearch`, taken by QTPFS's `PathSearch::ExecuteRawSearch`): the squares of
    /// 8 elmos along the line are tried from both ends in turn, up to the first from the start that is nearer the goal than
    /// `reach`, or until the two meet; a blocked end is passed over while the next square is still within `reach`. The
    /// unit is sent to the middle of the square found, or to `to` itself when that is the same square. `None`: the
    /// straight way is closed. On the recorded games BARb's commander held -42.3 degrees to its second extractor from
    /// (6925, 685) in v1a25, the line to (6980, 636), this search's square; the site's own middle lies at -38.
    /// The ground is this model's, in squares of 16 elmos. Only a unit's own walk is found so: the engine's answer to an
    /// AI's question about a path never is
    pub fn raw(&self, pt: i32, from: Vec3, to: Vec3, reach: f32) -> Option<Vec3> {
        const B: f32 = SQ / 2.0;
        let m = self.movers.get(&self.canon(pt))?;
        let blocked = self.closed(m);
        let (w, h) = (2 * self.w as i32, 2 * self.h as i32);
        // a goal on the edge between squares is the square on the start's side
        let side = |a: f32, b: f32| if a == b { 0.0 } else if a < b { -1.0 } else { 1.0 };
        let at = |x: f32, z: f32| [((x / B) as i32).clamp(0, w - 1), ((z / B) as i32).clamp(0, h - 1)];
        let s = at(from.x, from.z);
        let e = at(to.x + side(from.x, to.x), to.z + side(from.z, to.z));
        let open = |b: [i32; 2]| {
            let (x, z) = (b[0], b[1]);
            x < 0 || z < 0 || x >= w || z >= h || self.stands(m, (z / 2) as usize * self.w + (x / 2) as usize, &blocked)
        };
        let near = |b: [i32; 2]| (((e[0] - b[0]).pow(2) + (e[1] - b[1]).pow(2)) as f32) * B * B < reach * reach;
        let d = [(e[0] - s[0]).abs(), (e[1] - s[1]).abs()];
        let dir = |a: i32, b: i32| if b > a { 1 } else { -1 };
        let (fd, rd) = ([dir(s[0], e[0]), dir(s[1], e[1])], [dir(e[0], s[0]), dir(e[1], s[1])]);
        // one step along the line: `er` is how far it is off to either side, before and after this step
        let step = |dir: [i32; 2], b: &mut [i32; 2], er: &mut [i32; 2]| {
            let (x, z) = (er[1] >= 0, er[1] <= 0);
            b[0] += dir[0] * x as i32;
            b[1] += dir[1] * z as i32;
            er[0] += 2 * d[0] * z as i32 - 2 * d[1] * x as i32;
        };
        let mut left = [d[0] + d[1] + 1; 2];
        let (mut fe, mut re) = ([d[0] - d[1]; 2], [d[0] - d[1]; 2]);
        let (mut f, mut r) = (s, e);
        let mut found: Option<[i32; 2]> = None;
        while left[0] > 0 && left[1] > 0 {
            if !open(f) {
                return None;
            }
            if near(f) {
                found = Some(f);
                break;
            }
            let last = r;
            step(rd, &mut r, &mut re);
            if open(last) {
                found = found.or(Some(last));
            } else {
                found = None;
                if !near(r) {
                    return None;
                }
            }
            if (f[0] - r[0]).abs() <= 1 && (f[1] - r[1]).abs() <= 1 {
                break;
            }
            step(fd, &mut f, &mut fe);
            // a step over a corner is two
            left[0] -= 1 + (fe[1] == 0) as i32;
            left[1] -= 1 + (re[1] == 0) as i32;
            fe[1] = fe[0];
            re[1] = re[0];
        }
        let b = found?;
        let q = Vec3::new(b[0] as f32 * B + B / 2.0, to.y, b[1] as f32 * B + B / 2.0);
        Some(if q.d2(&to) > B * 0.75 { q } else { to })
    }

    /// The course of a walk as the engine gives it a unit: the points to walk to one after another, and whether the last is
    /// `to` (walked to within `reach`). A place the mover can't get to is walked toward as far as it goes (the
    /// path to the nearest point reached is still given, out of range), so the last point is
    /// then that one. `None`: no way at all (no ground of its kind where it starts, as `length`).
    ///
    /// One walk is asked once, so it is searched toward its goal only (`make` costs every square of the map); the search
    /// runs over the same steps at the same pace, then straight lines are drawn over its squares where the ground allows
    pub fn way(&self, pt: i32, from: Vec3, to: Vec3, reach: f32) -> Option<(Vec<Vec3>, bool)> {
        let pt = self.canon(pt);
        let m = self.movers.get(&pt)?;
        let (w, h) = (self.w as isize, self.h as isize);
        let sf = self.sq(from);
        let (fx, fz) = (sf as isize % w, sf as isize / w);
        let blocked = self.closed(m);
        let on = self.stands(m, sf, &blocked);
        if !on && !self.block_stands(pt, fx, fz) {
            return None;
        }
        if on && self.clear(m, from, to, reach, &blocked) {
            return Some((vec![to], true));
        }
        let known = self.parts_for(pt, m);
        let (part, least) = (&known.0, known.1);
        let mid = |i: usize| Vec3::new((i % self.w) as f32 * SQ + SQ / 2.0, 0.0, (i / self.w) as f32 * SQ + SQ / 2.0);
        // the nearest square round (x, z) that `ok` holds for, ring by ring
        let nearest = |x0: isize, z0: isize, ok: &dyn Fn(usize) -> bool| -> Option<usize> {
            for r in 0..w.max(h) {
                let mut best: Option<(isize, usize)> = None;
                for k in -r..=r {
                    for (x, z) in [(x0 + k, z0 - r), (x0 + k, z0 + r), (x0 - r, z0 + k), (x0 + r, z0 + k)] {
                        if x < 0 || z < 0 || x >= w || z >= h {
                            continue;
                        }
                        let (i, d) = ((z * w + x) as usize, (x - x0).pow(2) + (z - z0).pow(2));
                        if ok(i) && best.is_none_or(|b| (d, i) < b) {
                            best = Some((d, i));
                        }
                    }
                }
                if let Some(b) = best {
                    return Some(b.1);
                }
            }
            None
        };
        // off ground it can stand on, the search opens from its own square all the same and goes on to any neighbour it
        // stands on (Recoil's search takes the start node whatever blocks it); the nearest square only when no neighbour
        // stands. From the nearest alone, a Construction Vehicle one square past its walk's end at (1688,2383) was sent to
        // (1704,2376), a square with no way on, and stood there for good (sim rs2 u=2211 f=21573)
        // Its part is the one of the neighbour it opens to, the one nearest the goal (the square it stands in has none:
        // read from there, no square was home and no way was found, a Blitz #2288 at (2404,2462) given an empty way 13
        // times, sim ru2, the churn stop at f=19785)
        let opens = if on {
            None
        } else {
            [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)]
                .iter()
                .map(|&(dx, dz)| (fx + dx, fz + dz))
                .filter(|&(x, z)| x >= 0 && z >= 0 && x < w && z < h)
                .map(|(x, z)| (z * w + x) as usize)
                .filter(|&i| self.stands(m, i, &blocked))
                .min_by(|&a, &b| mid(a).d2(&to).total_cmp(&mid(b).d2(&to)).then(a.cmp(&b)))
        };
        let s = if on || opens.is_some() { sf } else { nearest(fx, fz, &|i| self.stands(m, i, &blocked))? };
        let ps = part[opens.unwrap_or(s)];
        let home = |i: usize| part[i] == ps && self.stands(m, i, &blocked);
        let st = self.sq(to);
        let (tx, tz) = (st as isize % w, st as isize / w);
        let near = |i: usize| i == st || mid(i).d2(&to) <= reach;
        let k = (reach / SQ).ceil() as isize + 1;
        let can = (-k..=k).any(|z| {
            (-k..=k).any(|x| {
                let (x, z) = (tx + x, tz + z);
                x >= 0 && z >= 0 && x < w && z < h && near((z * w + x) as usize) && home((z * w + x) as usize)
            })
        });
        // out of reach: the goal is the nearest square it can stand on in its own part
        let end = if can { None } else { Some(nearest(tx, tz, &home)?) };
        let aim = end.map_or(to, mid);
        let slack = if can { reach.max(SQ) } else { 0.0 };
        let guess = |i: usize| (mid(i).d2(&aim) - slack).max(0.0) * least;
        let mut d = vec![f32::INFINITY; self.slope.len()];
        let mut back = vec![u32::MAX; self.slope.len()];
        let mut q = BinaryHeap::new();
        d[s] = 0.0;
        q.push(Reverse((guess(s).to_bits(), s as u32, 0u32)));
        let diag = SQ * std::f32::consts::SQRT_2;
        let (mut best, mut got) = ((f32::INFINITY, s), None);
        while let Some(Reverse((_, i, g))) = q.pop() {
            let (i, g) = (i as usize, f32::from_bits(g));
            if g > d[i] {
                continue;
            }
            if end.map_or_else(|| near(i), |e| e == i) {
                got = Some(i);
                break;
            }
            let off = mid(i).d2(&aim);
            if off < best.0 {
                best = (off, i);
            }
            let (x, z) = (i as isize % w, i as isize / w);
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (nx, nz) = (x + dx, z + dz);
                if nx < 0 || nz < 0 || nx >= w || nz >= h {
                    continue;
                }
                let n = (nz * w + nx) as usize;
                if !self.stands(m, n, &blocked) {
                    continue;
                }
                if dx != 0 && dz != 0 {
                    let (a, b) = ((z * w + nx) as usize, (nz * w + x) as usize);
                    if !self.stands(m, a, &blocked) || !self.stands(m, b, &blocked) {
                        continue;
                    }
                }
                let len = if dx != 0 && dz != 0 { diag } else { SQ };
                let nd = g + len * self.pace(m, i, (dx as f32 * SQ / len, dz as f32 * SQ / len));
                if nd < d[n] {
                    d[n] = nd;
                    back[n] = i as u32;
                    q.push(Reverse(((nd + guess(n)).to_bits(), n as u32, nd.to_bits())));
                }
            }
        }
        // off ground it stands on, and what it opened to is a pocket the buildings close (the goal, or the nearest square
        // of its own part, never reached): the engine pushes it out of the buildings it overlaps (`HandleStaticObjectCollision`)
        // to open ground, so the way starts again from the nearest square it stands on outside the pocket. Kept in, the
        // commander #1000, drifted at (1221,2713) between the Solars at (1208,2680) and (1256,2728), had every walk end
        // where it stood and four builds refused (sim rv1 f=47239-47824, the `unfinished` stop)
        if !on && got.is_none() {
            // (of its own part: pushed out of a building, never over a cliff)
            if let Some(s2) = nearest(fx, fz, &|i| d[i].is_infinite() && part[i] == ps && self.stands(m, i, &blocked)) {
                drop(blocked);
                let start = mid(s2);
                return self.way(pt, start, to, reach).map(|(mut v, ok)| {
                    v.insert(0, start);
                    (v, ok)
                });
            }
        }
        // (buildings close the way on ground that is one part: as near as it got)
        let there = got.is_some() && can;
        let mut sq = vec![got.unwrap_or(best.1)];
        while let Some(&b) = sq.last().map(|&i| &back[i]).filter(|b| **b != u32::MAX) {
            sq.push(b as usize);
        }
        sq.reverse();
        let mut out = Vec::new();
        let mut cur = from;
        let mut i = 0;
        if !on {
            cur = mid(s);
            out.push(cur);
        }
        while i + 1 < sq.len() {
            if there && self.clear(m, cur, to, reach, &blocked) {
                break;
            }
            // the furthest square seen from here, its distance doubled while it is
            let (mut j, mut k) = (i + 1, 2);
            while i + k < sq.len() && self.clear(m, cur, mid(sq[i + k]), 0.0, &blocked) {
                j = i + k;
                k *= 2;
            }
            i = j;
            cur = mid(sq[i]);
            out.push(cur);
        }
        if there {
            out.push(to);
        } else if out.is_empty() {
            out.push(mid(sq[0]));
        }
        // each turn drawn tight round what it turns past, once, from the target back to the source (Recoil
        // `QTPFS::PathSearch::SmoothPath`, `QTPFS_MAX_SMOOTHING_ITERATIONS` 1, corners reachable with
        // `QTPFS_CORNER_CONNECTED_NODES`): the engine slides a point along the node edge it lies on, which ends at the corner
        // it turns past; ours lie on squares' middles, so the corner is found as where both legs graze it: slid toward the
        // next point as far as the leg from the one before stays clear, then back along that leg as far as the leg on stays
        // clear, each by halving. Left on its square's middle, the v1a46 commander's way to its Bot Lab turned at
        // (1192,2504), 146 degrees off its hull, past its 140-degree limit: it braked to 0.04 and came into reach 15
        // frames late, and the lab missed its finish before the next order. The real one turned at the corner (1216,2496)
        // of the ground the Solar at (1160,2440) closes, 132 degrees off, and kept 1.25 through the turn (`trace_replay`
        // v1a46 f=1050-1084)
        for i in (0..out.len() - 1).rev() {
            let a = if i == 0 { if on { from } else { continue } } else { out[i - 1] };
            let (p, b) = (out[i], out[i + 1]);
            let on_line = |u: Vec3, v: Vec3, s: f32| Vec3::new(u.x + (v.x - u.x) * s, 0.0, u.z + (v.z - u.z) * s);
            // the furthest s in [0, 1] that `ok` holds for (`ok(0)` true), to a twentieth of an elmo over `len`, the
            // engine's own least move of a point
            let most = |len: f32, ok: &dyn Fn(f32) -> bool| {
                let (mut lo, mut hi) = (0.0f32, 1.0f32);
                if ok(hi) {
                    return hi;
                }
                while (hi - lo) * len > 0.05 {
                    let s = (lo + hi) / 2.0;
                    if ok(s) { lo = s } else { hi = s }
                }
                lo
            };
            let s = most(p.d2(&b), &|s| self.clear(m, a, on_line(p, b, s), 0.0, &blocked));
            if s >= 1.0 {
                // seen straight from the point before: no turn here
                out.remove(i);
                continue;
            }
            let x = on_line(p, b, s);
            let u = most(a.d2(&x), &|u| self.clear(m, on_line(x, a, u), b, 0.0, &blocked));
            out[i] = on_line(x, a, u);
        }
        Some((out, there))
    }

    /// Whether the 32x32 heightmap squares (two of `BLOCK`) holding square (`fx`, `fz`) have any ground move type `pt`
    /// can stand on, by slope and water alone, buildings not read. Measured, not read from the engine: the size that
    /// matches its refusals on the tapes (v1a50: none refused wrongly). The games run QTPFS, whose nodes are of no one size
    fn block_stands(&self, pt: i32, fx: isize, fz: isize) -> bool {
        let Some(m) = self.movers.get(&pt) else { return false };
        let lb = 2 * BLOCK as isize;
        let (x0, z0) = (fx.div_euclid(lb) * lb, fz.div_euclid(lb) * lb);
        (z0.max(0)..(z0 + lb).min(self.h as isize)).any(|z| {
            (x0.max(0)..(x0 + lb).min(self.w as isize)).any(|x| {
                let i = z as usize * self.w + x as usize;
                let d = self.depth[i];
                self.slope[i] <= m.max_slope && d <= m.max_depth && d >= m.min_water
            })
        })
    }

    /// The field to `to` for move type `pt`: kept, or made now (counted in `made`)
    pub fn field(&self, pt: i32, to: Vec3, now: i32) -> Option<std::rc::Rc<Vec<f32>>> {
        let pt = self.canon(pt);
        let m = self.movers.get(&pt)?.clone();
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

    /// Dijkstra from the place's square over the move type's ground, each step costed by the time the engine's mover
    /// takes on it (`pace`, as elmos at full speed: a walk's value over the def speed is its time). A place on ground the mover can't stand on (an
    /// extractor on a ledge, a site inside a building's footprint) is reached from its neighbours: the search starts at
    /// it whatever it is
    fn make(&self, m: &Mover, start: usize) -> Vec<f32> {
        let (w, h) = (self.w as isize, self.h as isize);
        let blocked = self.closed(m);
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
                // the walker steps from n to i: the engine slows it by n's ground in that direction
                let len = if dx != 0 && dz != 0 { diag } else { SQ };
                let nd = di + len * self.pace(m, n, (-dx as f32 * SQ / len, -dz as f32 * SQ / len));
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
        drop(b);
        let f = |a: f32| (a / (SQ / 2.0)).floor() as i32;
        for z in f(at.z - hz)..f(at.z + hz - 0.01) + 1 {
            for x in f(at.x - hx)..f(at.x + hx - 0.01) + 1 {
                self.cover8(x, z, up);
            }
        }
    }
}

/// The side of a block of the coarse walk below, in slope-map squares (16 heightmap squares). Ours, to spread the work: the
/// games' own pathfinder (QTPFS) has nodes of no one size
pub const BLOCK: usize = 8;

/// The piece of the map a place lies in, as wide as the pieces walks are timed over (`Coarse`): what is asked of an area
/// and not of a place (who holds it, who takes it back) is asked once for all of it
pub fn area_of(p: &Vec3) -> (i32, i32) {
    let w = (2 * BLOCK) as f32 * SQ;
    ((p.x / w).floor() as i32, (p.z / w).floor() as i32)
}

/// One move type's ground in coarse blocks: each block's standing squares split into the pieces
/// that join inside the block (a ridge through a block makes two), a piece joined to a piece of a neighbouring block
/// where their squares touch. A walk is a shortest way over the pieces, each step from a piece's middle to the next's.
/// The fine field costs a search over every square of the map per place (35 ms on Supreme Isthmus' 768x768); the start
/// walked from 5,869 places to 12,996 (rs277 tape, 922,814 walks), minutes of fields. Over the pieces a field is a
/// 64th of the squares
/// A course cut where it first comes within `goal` of `to`, on the edge of that reach, as the engine's path stops
pub fn cut_at(mut r: Vec<Vec3>, to: Vec3, goal: f32) -> Vec<Vec3> {
    if let Some(i) = r.iter().position(|p| p.d2(&to) <= goal) {
        if i > 0 {
            let (a, c) = (r[i - 1], r[i]);
            let (la, lc) = (a.d2(&to), c.d2(&to));
            // (along the step, the share of its approach to `to` at which the reach begins)
            let k = if la > lc { ((la - goal) / (la - lc)).clamp(0.0, 1.0) } else { 1.0 };
            r.truncate(i);
            r.push(Vec3::new(a.x + (c.x - a.x) * k, a.y, a.z + (c.z - a.z) * k));
        } else {
            r.truncate(1);
        }
    }
    r
}

/// A field of least tower fire (`Coarse::clear_field`): the seeds and the length to the target from each piece, the fire
/// taken on that walk, and each piece's own fire
pub struct Clear {
    pub base: (Vec<u32>, Vec<f32>),
    pub hit: Vec<f32>,
    pub fire: Vec<f32>,
}

/// A move type's pieces: what every AI on the map shares (`SHARED`)
pub struct CoarseCore {
    /// the piece each square is in (`u32::MAX`: the mover can't stand on it)
    piece: Vec<u32>,
    /// each square's ring to the nearest one the mover can stand on (0: it stands there, `u16::MAX`: nowhere on the map):
    /// where every ring search starts (`rings`). Searched from ring 0, a metal spot far out at sea was rung outward again
    /// at every read of a land mover's walk to it: the start search froze the game for 57 s on Mariposa Island (v1a83)
    ring: Vec<u16>,
    /// each piece's middle: its square nearest the mean of its squares (x, z in elmos)
    mid: Vec<(f32, f32)>,
    /// each square's time to cross as elmos at full speed over the elmos crossed, the mean of the eight ways (`pace`; a
    /// way back down pays what the way up cost): what a straight walk over it takes (`open`)
    slow: Vec<f32>,
    /// each piece's neighbours and the step's time each way (elmos at full speed: out to it, back from it; `pace`)
    next: Vec<Vec<(u32, f32, f32)>>,
    /// the part of the ground each piece is in: pieces joined by steps, the same part both ways (a field reaches every
    /// piece of its seeds' parts and no other)
    part: Vec<u32>,
    /// each part's squares (by the part's id) and their bounds (x0, z0, x1, z1 in squares)
    part_sq: crate::det::HashMap<u32, (Vec<u32>, (isize, isize, isize, isize))>,
    /// the fields to the map's spots, by the spot's exact place: a field reads the pieces alone (`field`), so every AI of
    /// the process on this ground walks to a spot by the same field. Each AI made its own, the start's places from the
    /// same box in a team game: 8 Anarvas, `walk_s` 33,887 and `walk_len` 21,100 each at 1:00 (g8v8a, the 8v8 on All
    /// That Glitters). Bounded by the spots (only those are put here)
    spot_fields: std::cell::RefCell<crate::det::HashMap<(u32, u32), Option<std::rc::Rc<(Vec<u32>, Vec<f32>)>>>>,
}

/// One search outward from many points at once (`Coarse::flood_from`)
pub struct Flood {
    /// each piece's least walk from any of the points to its middle, and which point walks it
    least: Vec<(f32, u32)>,
    /// the pieces the points enter the ground at
    entered: Vec<bool>,
}

/// The walk from everywhere to the nearest of many places, from one search (`Coarse::nearest_field`)
pub struct Nearest {
    /// the places
    ends: Vec<Vec3>,
    /// each piece's least walk from its middle to any of them, and which (`u32::MAX`: none is reached)
    least: Vec<(f32, u32)>,
    /// the parts of the ground the places stand in
    parts: Vec<u32>,
}

/// A move type's pieces, shared (`core`), and this AI's own record of the squares it walked from
pub struct Coarse {
    core: std::rc::Rc<CoarseCore>,
    /// each square a walk was asked from, by part: the nearest piece of that part, the step there and its ring. Kept:
    /// the start asks every candidate and box point once for each place, and a point whose nearest piece is in another
    /// part (across water, a cliff band) rang outward for every place (rs277 replayed: 749,327 of 1,853,883 walks,
    /// `start_len` 179 s). Bounded by the squares walked from and the parts walked to
    near: std::cell::RefCell<crate::det::HashMap<((isize, isize), u32), Option<(u32, f32, isize)>>>,
    /// each walk's end on ground cut off from the walker's, by the walker's part: the place `foot` found. Kept and
    /// bounded as `near`
    feet: std::cell::RefCell<crate::det::HashMap<((isize, isize), u32), Option<Vec3>>>,
}

impl std::ops::Deref for Coarse {
    type Target = CoarseCore;
    /// A `Coarse` reads as its shared core (pieces, parts, steps).
    fn deref(&self) -> &CoarseCore {
        &self.core
    }
}

impl Ground {
    /// The move type's pieces (made from the fine ground as it stands now: buildings' footprints included)
    pub fn coarse(&self, pt: i32, bs: usize) -> Option<Coarse> {
        let m = self.movers.get(&pt)?.clone();
        let (w, h) = (self.w, self.h);
        let blocked = self.closed(&m);
        let ok: Vec<bool> = (0..w * h).map(|i| self.stands(&m, i, &blocked)).collect();
        drop(blocked);
        // what the pieces rest on: where the mover stands, the ground's facts, its pace (class, slope and depth answers)
        let print = match self.print.get() {
            Some(p) => p,
            None => {
                let mut p = fold(0xcbf2_9ce4_8422_2325, (w as u64) << 32 | h as u64);
                for i in 0..w * h {
                    p = fold(p, (self.slope[i].to_bits() as u64) << 32 | self.depth[i].to_bits() as u64);
                    p = fold(p, (self.grad[i].0.to_bits() as u64) << 32 | self.grad[i].1.to_bits() as u64);
                }
                p = fold(p, self.water_dmg.to_bits() as u64);
                self.print.set(Some(p));
                p
            }
        };
        let mut key = fold(print, bs as u64);
        for x in [m.max_slope, m.max_depth, m.min_water, m.slope_mod].into_iter().chain(m.depth_mod.iter().copied()) {
            key = fold(key, x.to_bits() as u64);
        }
        key = fold(key, m.class as u32 as u64);
        if let Some(t) = self.terrain.get(&m.class) {
            for x in t {
                key = fold(key, x.to_bits() as u64);
            }
        }
        for c in ok.chunks(64) {
            key = fold(key, c.iter().enumerate().fold(0u64, |a, (j, &b)| a | (b as u64) << j));
        }
        if let Some(core) = SHARED.with(|s| s.borrow().get(&key).and_then(|w| w.upgrade())) {
            return Some(Coarse { core, near: Default::default(), feet: Default::default() });
        }
        // a step between two squares the mover stands on, diagonals only past two standing corners (as `make`)
        let step = |x: isize, z: isize, dx: isize, dz: isize| -> Option<usize> {
            let (nx, nz) = (x + dx, z + dz);
            if nx < 0 || nz < 0 || nx >= w as isize || nz >= h as isize {
                return None;
            }
            let n = nz as usize * w + nx as usize;
            if !ok[n] {
                return None;
            }
            if dx != 0 && dz != 0 && !(ok[z as usize * w + nx as usize] && ok[nz as usize * w + x as usize]) {
                return None;
            }
            Some(n)
        };
        const DIRS: [(isize, isize); 8] = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];
        let mut piece = vec![u32::MAX; w * h];
        let mut mid: Vec<(f32, f32)> = Vec::new();
        let block = |i: usize| ((i % w) / bs, (i / w) / bs);
        let mut stack = Vec::new();
        let mut members = Vec::new();
        for i0 in 0..w * h {
            if !ok[i0] || piece[i0] != u32::MAX {
                continue;
            }
            let id = mid.len() as u32;
            let b0 = block(i0);
            piece[i0] = id;
            stack.push(i0);
            members.clear();
            while let Some(i) = stack.pop() {
                members.push(i);
                let (x, z) = ((i % w) as isize, (i / w) as isize);
                for (dx, dz) in DIRS {
                    if let Some(n) = step(x, z, dx, dz) {
                        if piece[n] == u32::MAX && block(n) == b0 {
                            piece[n] = id;
                            stack.push(n);
                        }
                    }
                }
            }
            let c = |i: usize| (((i % w) as f32 + 0.5) * SQ, ((i / w) as f32 + 0.5) * SQ);
            let n = members.len() as f32;
            let (mx, mz) = members.iter().fold((0.0, 0.0), |a, &i| (a.0 + c(i).0 / n, a.1 + c(i).1 / n));
            let best = members
                .iter()
                .map(|&i| c(i))
                .min_by(|a, b| ((a.0 - mx).powi(2) + (a.1 - mz).powi(2)).total_cmp(&((b.0 - mx).powi(2) + (b.1 - mz).powi(2))))
                .unwrap();
            mid.push(best);
        }
        // a step's time each way between two middles: its length x the mean pace of the standing squares under the line
        // (sampled at half squares, as `clear` reads it), each way's direction its own (uphill one way is downhill back)
        let cost = |a: (f32, f32), b: (f32, f32)| -> (f32, f32) {
            let len = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
            if len <= 0.0 {
                return (0.0, 0.0);
            }
            let dir = ((b.0 - a.0) / len, (b.1 - a.1) / len);
            let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) / SQ * 2.0).ceil().max(1.0) as usize;
            let (mut fw, mut bw, mut k) = (0.0, 0.0, 0.0);
            for j in 0..=n {
                let t = j as f32 / n as f32;
                let (x, z) = (((a.0 + (b.0 - a.0) * t) / SQ) as usize, ((a.1 + (b.1 - a.1) * t) / SQ) as usize);
                let i = z.min(h - 1) * w + x.min(w - 1);
                if ok[i] {
                    fw += self.pace(&m, i, dir);
                    bw += self.pace(&m, i, (-dir.0, -dir.1));
                    k += 1.0;
                }
            }
            if k > 0.0 { (len * fw / k, len * bw / k) } else { (len, len) }
        };
        let mut next: Vec<Vec<(u32, f32, f32)>> = vec![Vec::new(); mid.len()];
        for i in 0..w * h {
            let p = piece[i];
            if p == u32::MAX {
                continue;
            }
            let (x, z) = ((i % w) as isize, (i / w) as isize);
            for (dx, dz) in DIRS {
                if let Some(n) = step(x, z, dx, dz) {
                    let q = piece[n];
                    if q != p && !next[p as usize].iter().any(|e| e.0 == q) {
                        let (a, b) = (mid[p as usize], mid[q as usize]);
                        let (fw, bw) = cost(a, b);
                        next[p as usize].push((q, fw, bw));
                    }
                }
            }
        }
        // and a straight step to each piece of the blocks two round whose middle the mover sees over standing ground
        // (every square under the line stands): steps between touching pieces alone go in the 8 directions, up to 8%
        // over the straight line between them (1/cos 22.5deg); with the blocks two round, 16 directions
        let bw = w.div_ceil(bs);
        let mut in_block: HashMap<(usize, usize), Vec<u32>> = HashMap::default();
        for (id, m) in mid.iter().enumerate() {
            in_block.entry(((m.0 / SQ) as usize / bs, (m.1 / SQ) as usize / bs)).or_default().push(id as u32);
        }
        let clear = |a: (f32, f32), b: (f32, f32)| -> bool {
            let n = (((b.0 - a.0).abs().max((b.1 - a.1).abs())) / SQ * 2.0).ceil().max(1.0) as usize;
            (0..=n).all(|k| {
                let t = k as f32 / n as f32;
                let (x, z) = (((a.0 + (b.0 - a.0) * t) / SQ) as usize, ((a.1 + (b.1 - a.1) * t) / SQ) as usize);
                x < w && z < h && ok[z * w + x]
            })
        };
        for p in 0..mid.len() {
            let a = mid[p];
            let (bx, bz) = ((a.0 / SQ) as usize / bs, (a.1 / SQ) as usize / bs);
            for zz in bz.saturating_sub(2)..=(bz + 2) {
                for xx in bx.saturating_sub(2)..=(bx + 2).min(bw) {
                    if (xx as isize - bx as isize).abs() < 2 && (zz as isize - bz as isize).abs() < 2 {
                        continue;
                    }
                    for &q in in_block.get(&(xx, zz)).map_or(&[][..], |v| &v[..]) {
                        let b = mid[q as usize];
                        if !next[p].iter().any(|e| e.0 == q) && clear(a, b) {
                            let (fw, bw) = cost(a, b);
                            next[p].push((q, fw, bw));
                        }
                    }
                }
            }
        }
                // the parts: pieces joined by any step
        let mut up: Vec<u32> = (0..mid.len() as u32).collect();
        /// The part a piece belongs to: follows the union-find links to the root, halving the path as it goes.
        fn root(up: &mut [u32], mut i: u32) -> u32 {
            while up[i as usize] != i {
                up[i as usize] = up[up[i as usize] as usize];
                i = up[i as usize];
            }
            i
        }
        for (p, nx) in next.iter().enumerate() {
            for &(q, _, _) in nx {
                let (a, b) = (root(&mut up, p as u32), root(&mut up, q));
                if a != b {
                    up[a.max(b) as usize] = a.min(b);
                }
            }
        }
        let part: Vec<u32> = (0..mid.len() as u32).map(|i| root(&mut up, i)).collect();
        let mut part_sq: HashMap<u32, (Vec<u32>, (isize, isize, isize, isize))> = HashMap::default();
        for (i, &q) in piece.iter().enumerate() {
            if q == u32::MAX {
                continue;
            }
            let (x, z) = ((i % w) as isize, (i / w) as isize);
            let e = part_sq.entry(part[q as usize]).or_insert((Vec::new(), (x, z, x, z)));
            e.0.push(i as u32);
            e.1 = (e.1 .0.min(x), e.1 .1.min(z), e.1 .2.max(x), e.1 .3.max(z));
        }
        let slow: Vec<f32> = (0..w * h)
            .map(|i| {
                if !ok[i] {
                    return 1.0;
                }
                let r = std::f32::consts::FRAC_1_SQRT_2;
                let at: f32 = DIRS.iter().map(|&(x, z)| if x != 0 && z != 0 { (x as f32 * r, z as f32 * r) } else { (x as f32, z as f32) }).map(|d| self.pace(&m, i, d)).sum();
                at / DIRS.len() as f32
            })
            .collect();
        let ring = rings(&piece, w, h);
        let core = std::rc::Rc::new(CoarseCore { piece, ring, mid, slow, next, part, part_sq, spot_fields: Default::default() });
        SHARED.with(|s| {
            let mut s = s.borrow_mut();
            s.retain(|_, w| w.strong_count() > 0);
            s.insert(key, std::rc::Rc::downgrade(&core));
        });
        Some(Coarse { core, near: Default::default(), feet: Default::default() })
    }
}

/// Each square's ring (the larger of its steps along x and z) to the nearest square with a piece, on a `w` by `h` grid:
/// two sweeps, each square one more than its least neighbour already swept. `u16::MAX` where the grid has no piece
fn rings(piece: &[u32], w: usize, h: usize) -> Vec<u16> {
    let mut d: Vec<u16> = piece.iter().map(|&q| if q == u32::MAX { u16::MAX } else { 0 }).collect();
    // the least of the square and one more than its neighbour `dx`, `dz` away, where that is on the grid
    let least = |d: &[u16], x: usize, z: usize, dx: isize, dz: isize| -> u16 {
        let (nx, nz) = (x as isize + dx, z as isize + dz);
        if nx < 0 || nz < 0 || nx >= w as isize || nz >= h as isize {
            return u16::MAX;
        }
        d[nz as usize * w + nx as usize].saturating_add(1)
    };
    for z in 0..h {
        for x in 0..w {
            for (dx, dz) in [(-1, 0), (-1, -1), (0, -1), (1, -1)] {
                d[z * w + x] = d[z * w + x].min(least(&d, x, z, dx, dz));
            }
        }
    }
    for z in (0..h).rev() {
        for x in (0..w).rev() {
            for (dx, dz) in [(1, 0), (1, 1), (0, 1), (-1, 1)] {
                d[z * w + x] = d[z * w + x].min(least(&d, x, z, dx, dz));
            }
        }
    }
    d
}

impl Coarse {
    /// The rings a search outward from square (`fx`, `fz`) looks at: from the first that holds any piece (`ring`), none
    /// where no square of the map does
    fn rings_from(&self, w: usize, h: usize, fx: isize, fz: isize) -> std::ops::Range<isize> {
        let first = self.ring[fz as usize * w + fx as usize];
        let end = w.max(h) as isize;
        (if first == u16::MAX { end } else { first as isize })..end
    }

    /// How many parts the ground has for this move type: groups of pieces joined by any step (none can walk between
    /// two parts).
    pub fn parts(&self) -> usize {
        let mut p = self.part.clone();
        p.sort_unstable();
        p.dedup();
        p.len()
    }

    /// How many pieces the coarse ground has.
    pub fn pieces(&self) -> usize {
        self.mid.len()
    }

    /// The (x, z) square holding `p` on a `w` by `h` grid, clamped to the map's edge.
    fn sq(&self, w: usize, h: usize, p: Vec3) -> (isize, isize) {
        (((p.x / SQ) as isize).clamp(0, w as isize - 1), ((p.z / SQ) as isize).clamp(0, h as isize - 1))
    }

    /// The piece a point stands in, or the nearest standing square's (ring by ring) and the step there; `want`: only a
    /// piece it holds true for
    fn snap(&self, w: usize, h: usize, p: Vec3, want: &dyn Fn(u32) -> bool) -> Option<(u32, f32)> {
        self.snap_ring(w, h, p, want).map(|x| (x.0, x.1))
    }

    /// `snap_ring` to a piece of part `c`: by its squares when they are fewer than the rings to reach its bounds would
    /// look at, the nearest by ring then by step as the ring search takes it (a pocket the slopes cut off: 1,908 parts of
    /// 3,645 pieces on Supreme Isthmus, a mean 166 rings out to one, rs277 replayed)
    fn snap_part(&self, w: usize, h: usize, p: Vec3, c: u32) -> Option<(u32, f32, isize)> {
        let (sq, (x0, z0, x1, z1)) = self.part_sq.get(&c)?;
        let (fx, fz) = self.sq(w, h, p);
        let r0 = (x0 - fx).max(fx - x1).max(z0 - fz).max(fz - z1).max(0);
        if ((2 * r0 + 1) * (2 * r0 + 1)) as usize <= sq.len() {
            return self.snap_ring(w, h, p, &|q| self.part[q as usize] == c);
        }
        sq.iter()
            .map(|&i| {
                let (x, z) = ((i as usize % w) as isize, (i as usize / w) as isize);
                let r = (x - fx).abs().max((z - fz).abs());
                let s = (((x - fx) * (x - fx) + (z - fz) * (z - fz)) as f32).sqrt() * SQ;
                (self.piece[i as usize], s, r)
            })
            .min_by(|a, b| a.2.cmp(&b.2).then(a.1.total_cmp(&b.1)))
    }

    /// `snap` with the ring the piece was found in
    fn snap_ring(&self, w: usize, h: usize, p: Vec3, want: &dyn Fn(u32) -> bool) -> Option<(u32, f32, isize)> {
        let (fx, fz) = self.sq(w, h, p);
        for r in self.rings_from(w, h, fx, fz) {
            let mut best: Option<(f32, u32)> = None;
            for k in -r..=r {
                let ring: [(isize, isize); 4] = [(fx + k, fz - r), (fx + k, fz + r), (fx - r, fz + k), (fx + r, fz + k)];
                for (x, z) in ring {
                    if x < 0 || z < 0 || x >= w as isize || z >= h as isize {
                        continue;
                    }
                    let q = self.piece[z as usize * w + x as usize];
                    if q != u32::MAX && want(q) {
                        let s = (((x - fx) * (x - fx) + (z - fz) * (z - fz)) as f32).sqrt() * SQ;
                        if best.is_none_or(|b| s < b.0) {
                            best = Some((s, q));
                        }
                    }
                }
            }
            if let Some((s, q)) = best {
                return Some((q, s, r));
            }
        }
        None
    }

    /// The field over the pieces to `to`: the walk from every piece's middle to `to`. It ends in the pieces of the
    /// nearest standing squares round `to` (all of that ring: a place on a ledge or in a footprint is reached from any
    /// side, as the fine field reaches it from its neighbours), each at its middle's distance to `to`. With `seeds`, the
    /// pieces it ends in
    /// The pieces a field to `to` starts at: those of the nearest ring of squares round it that has any
    fn field_seeds(&self, w: usize, h: usize, to: Vec3) -> Option<Vec<u32>> {
        let (fx, fz) = self.sq(w, h, to);
        let mut seeds: Vec<u32> = Vec::new();
        for r in self.rings_from(w, h, fx, fz) {
            for k in -r..=r {
                let ring: [(isize, isize); 4] = [(fx + k, fz - r), (fx + k, fz + r), (fx - r, fz + k), (fx + r, fz + k)];
                for (x, z) in ring {
                    if x < 0 || z < 0 || x >= w as isize || z >= h as isize {
                        continue;
                    }
                    let q = self.piece[z as usize * w + x as usize];
                    if q != u32::MAX && !seeds.contains(&q) {
                        seeds.push(q);
                    }
                }
            }
            if !seeds.is_empty() {
                break;
            }
        }
        (!seeds.is_empty()).then_some(seeds)
    }

    /// The field to the spot at `to`, made by any AI of the process on this ground (`spot_fields`); made here and kept
    /// for the others when none has
    pub fn spot_field(&self, w: usize, h: usize, to: Vec3) -> Option<std::rc::Rc<(Vec<u32>, Vec<f32>)>> {
        let key = (to.x.to_bits(), to.z.to_bits());
        if let Some(f) = self.spot_fields.borrow().get(&key) {
            return f.clone();
        }
        let f = self.field(w, h, to).map(std::rc::Rc::new);
        self.spot_fields.borrow_mut().insert(key, f.clone());
        f
    }

    /// The one piece a field to `to` ends in, when it ends in one: its field is then the same for every walk end in that
    /// piece, all but the last leg from the piece's middle to the end (`field`, `length`), and is kept by the piece
    pub fn field_piece(&self, w: usize, h: usize, to: Vec3) -> Option<u32> {
        self.field_seeds(w, h, to).filter(|s| s.len() == 1).map(|s| s[0])
    }

    /// The last leg of a walk over `f` to `to`: from the middle of the one piece the field ends in to `to`, which that
    /// field leaves out (`field`); none where it ends in several, each already at its distance to `to`
    fn last_leg(&self, f: &(Vec<u32>, Vec<f32>), to: Vec3) -> f32 {
        match f.0.as_slice() {
            [t] => {
                let m = self.mid[*t as usize];
                ((to.x - m.0).powi(2) + (to.z - m.1).powi(2)).sqrt()
            }
            _ => 0.0,
        }
    }

    /// The field to `to`: each piece's walk there (see above). Ended in one piece, it is the walk to that piece's middle
    /// (`last_leg` adds the rest): a single search shifts by its start's distance, so one field serves every end in the
    /// piece. Keyed by the end's square, a walk to a moving unit made a field at each look: `walk_field` 6,878 a game
    /// minute against the limit of 2,160 (sim who4, 13:00), and 47,019 before (sim ia4)
    pub fn field(&self, w: usize, h: usize, to: Vec3) -> Option<(Vec<u32>, Vec<f32>)> {
        let seeds = self.field_seeds(w, h, to)?;
        let mut d = vec![f32::INFINITY; self.mid.len()];
        let mut q = BinaryHeap::new();
        let one = seeds.len() == 1;
        for &t in &seeds {
            let m = self.mid[t as usize];
            let v = if one { 0.0 } else { ((to.x - m.0).powi(2) + (to.z - m.1).powi(2)).sqrt() };
            d[t as usize] = v;
            q.push(Reverse((v.to_bits(), t)));
        }
        while let Some(Reverse((k, i))) = q.pop() {
            let di = f32::from_bits(k);
            if di > d[i as usize] {
                continue;
            }
            // the walker comes from n to i: the step's time back from n
            for &(n, _, c) in &self.next[i as usize] {
                let nd = di + c;
                if nd < d[n as usize] {
                    d[n as usize] = nd;
                    q.push(Reverse((nd.to_bits(), n)));
                }
            }
        }
        Some((seeds, d))
    }

    /// The least walk from any of `from` to every piece's middle, and which of them walks it (`u32::MAX`: none does): one
    /// search outward from all the points at once, each entering the ground as `length` has it enter (`entry`: the nearest
    /// piece of the part, the way to its middle), in each of `parts`. Read with `least_to`
    pub fn flood_from(&self, w: usize, h: usize, from: &[Vec3], parts: &[u32]) -> Flood {
        let mut d = vec![(f32::INFINITY, u32::MAX); self.mid.len()];
        let mut entered = vec![false; self.mid.len()];
        let mut q = BinaryHeap::new();
        for (k, p) in from.iter().enumerate() {
            let at = self.sq(w, h, *p);
            for &c in parts {
                if let Some((i, s, _)) = *self.near.borrow_mut().entry((at, c)).or_insert_with(|| self.snap_part(w, h, *p, c)) {
                    entered[i as usize] = true;
                    let m = self.mid[i as usize];
                    let v = ((p.x - m.0).powi(2) + (p.z - m.1).powi(2)).sqrt().max(s);
                    if v < d[i as usize].0 {
                        d[i as usize] = (v, k as u32);
                        q.push(Reverse((v.to_bits(), i)));
                    }
                }
            }
        }
        while let Some(Reverse((v, i))) = q.pop() {
            let (di, k) = d[i as usize];
            if f32::from_bits(v) > di {
                continue;
            }
            // the walker goes from i to n: the step's time out
            for &(n, c, _) in &self.next[i as usize] {
                if di + c < d[n as usize].0 {
                    d[n as usize] = (di + c, k);
                    q.push(Reverse(((di + c).to_bits(), n)));
                }
            }
        }
        Flood { least: d, entered }
    }

    /// The pieces a walk to `p` ends in: each with the part it is of and the way from its middle to `p`
    pub fn standing_at(&self, w: usize, h: usize, p: Vec3) -> Vec<(u32, u32, f32)> {
        self.field_seeds(w, h, p)
            .unwrap_or_default()
            .into_iter()
            .map(|t| {
                let m = self.mid[t as usize];
                (t, self.part[t as usize], ((p.x - m.0).powi(2) + (p.z - m.1).powi(2)).sqrt())
            })
            .collect()
    }

    /// The least walk to every piece's middle from any of `from`, each with what it starts behind by (never under 0: the
    /// queue orders the numbers by their bits), and which walks it (`u32::MAX`: none does): one search outward over the
    /// part `part`, each point entering it at its nearest piece of it, as `length` has it enter
    pub fn reached_from(&self, w: usize, h: usize, from: &[(Vec3, f32)], part: u32) -> Vec<(f32, u32)> {
        let mut d = vec![(f32::INFINITY, u32::MAX); self.mid.len()];
        let mut q = BinaryHeap::new();
        for (k, (p, behind)) in from.iter().enumerate() {
            let at = self.sq(w, h, *p);
            let Some((i, s, _)) = *self.near.borrow_mut().entry((at, part)).or_insert_with(|| self.snap_part(w, h, *p, part)) else { continue };
            let m = self.mid[i as usize];
            let v = behind + ((p.x - m.0).powi(2) + (p.z - m.1).powi(2)).sqrt().max(s);
            if v < d[i as usize].0 {
                d[i as usize] = (v, k as u32);
                q.push(Reverse((v.to_bits(), i)));
            }
        }
        while let Some(Reverse((v, i))) = q.pop() {
            let (di, k) = d[i as usize];
            if f32::from_bits(v) > di {
                continue;
            }
            // the walker goes from i to n: the step's time out
            for &(n, c, _) in &self.next[i as usize] {
                if di + c < d[n as usize].0 {
                    d[n as usize] = (di + c, k);
                    q.push(Reverse(((di + c).to_bits(), n)));
                }
            }
        }
        d
    }

    /// The walk from every piece to the nearest of `ends`: one search inward from all of them at once, each ended in as
    /// `field` ends in it. Read with `to_nearest`. A walk asked for each place and each end is their product: the
    /// commander's way back to cover alone was 6.6 million walks of a 31-minute game (v1a80 replayed)
    pub fn nearest_field(&self, w: usize, h: usize, ends: Vec<Vec3>) -> Nearest {
        let mut d = vec![(f32::INFINITY, u32::MAX); self.mid.len()];
        let mut parts: Vec<u32> = Vec::new();
        let mut q = BinaryHeap::new();
        for (k, p) in ends.iter().enumerate() {
            for t in self.field_seeds(w, h, *p).unwrap_or_default() {
                parts.push(self.part[t as usize]);
                let m = self.mid[t as usize];
                let v = ((p.x - m.0).powi(2) + (p.z - m.1).powi(2)).sqrt();
                if v < d[t as usize].0 {
                    d[t as usize] = (v, k as u32);
                    q.push(Reverse((v.to_bits(), t)));
                }
            }
        }
        parts.sort_unstable();
        parts.dedup();
        while let Some(Reverse((v, i))) = q.pop() {
            let (di, k) = d[i as usize];
            if f32::from_bits(v) > di {
                continue;
            }
            // the walker comes from n to i, as in `field`
            for &(n, _, c) in &self.next[i as usize] {
                if di + c < d[n as usize].0 {
                    d[n as usize] = (di + c, k);
                    q.push(Reverse(((di + c).to_bits(), n)));
                }
            }
        }
        Nearest { ends, least: d, parts }
    }

    /// The walk from `from` to the nearest place of `n`, `None` when none is reached: the line to the place nearest by
    /// line or to the one its piece's middle names, where nothing stands between (`open`), else over the middles as
    /// `length` goes. The middles alone name a place 865 elmos off on open ground with one 565 off (pieces are 256 wide).
    /// Where the nearest by line is behind a cliff the walk read can be up to a piece too long, never too short
    pub fn to_nearest(&self, w: usize, h: usize, n: &Nearest, from: Vec3) -> Option<f32> {
        let (p, s) = self.entry_in(w, h, &n.parts, &|q| n.least[q as usize].0.is_finite(), from)?;
        let (d, k) = n.least[p as usize];
        let by_line = n.ends.iter().min_by(|a, b| a.d2(&from).total_cmp(&b.d2(&from))).copied();
        let straight = by_line.into_iter().chain([n.ends[k as usize]]).filter_map(|to| self.open(w, h, from, to));
        if let Some(l) = straight.min_by(f32::total_cmp) {
            return Some(l.max(s));
        }
        let m = self.mid[p as usize];
        let into = ((from.x - m.0).powi(2) + (from.z - m.1).powi(2)).sqrt().max(s);
        Some(into + d)
    }

    /// The parts of the ground a field `f` leads from: those of the pieces it ends in
    pub fn parts_of(&self, f: &(Vec<u32>, Vec<f32>)) -> Vec<u32> {
        f.0.iter().map(|&q| self.part[q as usize]).collect()
    }

    /// The least walk to `to` of any point `flood_from` started at, and which: to the pieces the field `f` to `to` ends
    /// in, then on to `to`. `None` when a point stands in one of them, as it may then walk straight there (`length`), so
    /// the flood over the middles bounds nothing, or when no point gets there. It bounds only the points that have
    /// something standing in their way: one whose line is `open` may walk less, and its caller asks for that
    pub fn least_to(&self, flood: &Flood, f: &(Vec<u32>, Vec<f32>), to: Vec3) -> Option<(f32, u32)> {
        if f.0.iter().any(|&t| flood.entered[t as usize]) {
            return None;
        }
        f.0.iter()
            .map(|&t| {
                let m = self.mid[t as usize];
                let (v, k) = flood.least[t as usize];
                (v + ((to.x - m.0).powi(2) + (to.z - m.1).powi(2)).sqrt(), k)
            })
            .filter(|x| x.0.is_finite())
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The straight walk from `from` to `to`, when every square under the line between them is one the mover stands on, at
    /// the squares' pace (`slow`); `None` when anything stands in the way. An end the mover can't stand on (a place in a
    /// building's footprint) is reached from the standing ground nearest it, as `field` ends beside it: the squares from
    /// that end to there are not in the way
    pub fn open(&self, w: usize, h: usize, from: Vec3, to: Vec3) -> Option<f32> {
        let at = |p: Vec3| {
            let (x, z) = self.sq(w, h, p);
            z as usize * w + x as usize
        };
        // how far from each end the standing ground may begin: 0 for one that stands on it, else its nearest square's far corner
        let off = |p: Vec3| -> Option<f32> {
            if self.piece[at(p)] != u32::MAX {
                return Some(0.0);
            }
            self.snap(w, h, p, &|_| true).map(|(_, s)| (s + SQ) * std::f32::consts::SQRT_2)
        };
        let len = from.d2(&to);
        let (a, z) = (off(from)?, off(to)?);
        // half squares, as the pieces' own steps look (`clear`): no square the line crosses by more than its corner is
        // missed. Stepped in squares by adding, both ends held on the map once: every walk of the game looks here first
        let hold = |p: Vec3| ((p.x / SQ).clamp(0.0, w as f32 - 1.0), (p.z / SQ).clamp(0.0, h as f32 - 1.0));
        let ((mut x, mut y), (tx, ty)) = (hold(from), hold(to));
        let n = ((tx - x).abs().max((ty - y).abs()) * 2.0).ceil().max(1.0);
        let (dx, dy, dl) = ((tx - x) / n, (ty - y) / n, len / n);
        let (mut slow, mut k, mut gone) = (0.0, 0.0, 0.0);
        for _ in 0..=n as usize {
            let i = (y as usize).min(h - 1) * w + (x as usize).min(w - 1);
            if self.piece[i] != u32::MAX {
                slow += self.slow[i];
                k += 1.0;
            } else if gone > a && len - gone > z {
                return None;
            }
            x += dx;
            y += dy;
            gone += dl;
        }
        Some(if k > 0.0 { len * (slow / k).max(1.0) } else { len })
    }

    /// The walk from `from` to `to` over a field made by `field(to)`: from the point to the nearest piece that leads
    /// there, its middle, and the field on to `to`; in a piece the walk ends in, the straight line. Never under the
    /// straight line. Where nothing stands between the ends the walk is the line (`open`), as the engine walks it: over
    /// the middles of blocks 256 elmos wide every walk paid the way to a middle at each end, 3-5 s of a constructor's
    /// (342 Construction Bot walks of sims nBp_0-3 closed against the truth: 0 of 35 under 5 s within a fifth of it, 44%
    /// of those of 10-20 s; the lab site 274 elmos from the commander read 508)
    pub fn length(&self, w: usize, h: usize, f: &(Vec<u32>, Vec<f32>), from: Vec3, to: Vec3) -> Option<f32> {
        let d = &f.1;
        let (p, s) = self.entry(w, h, f, from)?;
        let straight = from.d2(&to);
        if let Some(l) = self.open(w, h, from, to) {
            return Some(l.max(s));
        }
        if f.0.contains(&p) {
            return Some(straight.max(s));
        }
        let a = self.mid[p as usize];
        let into = ((from.x - a.0).powi(2) + (from.z - a.1).powi(2)).sqrt().max(s);
        Some((into + d[p as usize] + self.last_leg(f, to)).max(straight))
    }

    /// The walk's course over a field made by `field(to)`: `from`, the middles of the pieces the field leads through
    /// (each step the one on the shortest way: `d[next] + step = d[here]`), and `to`, as the engine's path gives its
    /// waypoints. Its length is `length`'s. No new search: the field already holds the way. Bounded by the pieces
    pub fn route(&self, w: usize, h: usize, f: &(Vec<u32>, Vec<f32>), from: Vec3, to: Vec3) -> Option<Vec<Vec3>> {
        let d = &f.1;
        let (mut p, _) = self.entry(w, h, f, from)?;
        // the line itself where nothing stands between the ends, as `length` measures it
        if self.open(w, h, from, to).is_some() {
            return Some(vec![from, to]);
        }
        let mut out = vec![from];
        // each step lowers the field: at most every piece once
        for _ in 0..self.mid.len() {
            if f.0.contains(&p) {
                break;
            }
            let m = self.mid[p as usize];
            out.push(Vec3::new(m.0, from.y, m.1));
            let Some(&(n, _, _)) = self.next[p as usize]
                .iter()
                // (the least of them is the field's own step here; a lower field makes every step progress)
                .filter(|&&(n, _, _)| d[n as usize] < d[p as usize])
                .min_by(|a, b| (d[a.0 as usize] + a.1).total_cmp(&(d[b.0 as usize] + b.1)))
            else {
                break;
            };
            p = n;
        }
        out.push(to);
        Some(out)
    }

    /// Each piece's fire: the dps of the towers (place, reach, dps) whose reach covers its middle. A walk goes from
    /// middle to middle, a step no longer than a piece's diagonal: a reach r cuts a step between two middles both
    /// outside it only when they stand nearer than sqrt(r^2 + (diagonal/2)^2), so a middle counts as covered to there
    pub fn fire(&self, towers: &[(Vec3, f32, f32)]) -> Vec<f32> {
        let half = (2 * BLOCK) as f32 * SQ * std::f32::consts::SQRT_2 / 2.0;
        self.mid
            .iter()
            .map(|m| {
                towers
                    .iter()
                    .filter(|t| (t.0.x - m.0).powi(2) + (t.0.z - m.1).powi(2) <= t.1 * t.1 + half * half)
                    .map(|t| t.2)
                    .sum()
            })
            .collect()
    }

    /// The field to `to` that takes the least tower fire, and of the walks that take as little, the shortest: Dijkstra
    /// from the target over the pieces on the pair (fire, length), compared in that order. A step's fire is the mean of
    /// its two pieces' (`fire`) over the step's time. Returns the seeds, the length field and the fire field
    pub fn clear_field(&self, w: usize, h: usize, to: Vec3, fire: &[f32]) -> Option<Clear> {
        let seeds = self.field_seeds(w, h, to)?;
        let mut len = vec![f32::INFINITY; self.mid.len()];
        let mut hit = vec![f32::INFINITY; self.mid.len()];
        let mut q = BinaryHeap::new();
        for &t in &seeds {
            let m = self.mid[t as usize];
            let v = ((to.x - m.0).powi(2) + (to.z - m.1).powi(2)).sqrt();
            len[t as usize] = v;
            hit[t as usize] = 0.0;
            // non-negative floats order as their bits
            q.push(Reverse((0u32, v.to_bits(), t)));
        }
        while let Some(Reverse((kh, kl, i))) = q.pop() {
            let (dh, dl) = (f32::from_bits(kh), f32::from_bits(kl));
            let iu = i as usize;
            if dh > hit[iu] || (dh == hit[iu] && dl > len[iu]) {
                continue;
            }
            // the walker comes from n to i: the step's time back from n
            for &(n, _, c) in &self.next[iu] {
                let nu = n as usize;
                let (nh, nl) = (dh + (fire[iu] + fire[nu]) / 2.0 * c, dl + c);
                if nh < hit[nu] || (nh == hit[nu] && nl < len[nu]) {
                    hit[nu] = nh;
                    len[nu] = nl;
                    q.push(Reverse((nh.to_bits(), nl.to_bits(), n)));
                }
            }
        }
        Some(Clear { base: (seeds, len), hit, fire: fire.to_vec() })
    }

    /// The walk from `from` to `to` over a clear field (`clear_field(to)`): as `route`, each step to the neighbour the
    /// least fire and then the least length lead on from
    pub fn clear_route(&self, w: usize, h: usize, f: &Clear, from: Vec3, to: Vec3) -> Option<Vec<Vec3>> {
        let (len, hit) = (&f.base.1, &f.hit);
        let (mut p, _) = self.entry(w, h, &f.base, from)?;
        let mut out = vec![from];
        // each step lowers the pair: at most every piece once
        for _ in 0..self.mid.len() {
            if f.base.0.contains(&p) {
                break;
            }
            let m = self.mid[p as usize];
            out.push(Vec3::new(m.0, from.y, m.1));
            let pu = p as usize;
            let Some(&(n, _, _)) = self.next[pu]
                .iter()
                .filter(|&&(n, _, _)| {
                    let nu = n as usize;
                    hit[nu] < hit[pu] || (hit[nu] == hit[pu] && len[nu] < len[pu])
                })
                .min_by(|a, b| {
                    let k = |x: &(u32, f32, f32)| {
                        let nu = x.0 as usize;
                        (hit[nu] + (f.fire[nu] + f.fire[pu]) / 2.0 * x.1, len[nu] + x.1)
                    };
                    let (ka, kb) = (k(a), k(b));
                    ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
                })
            else {
                break;
            };
            p = n;
        }
        out.push(to);
        Some(out)
    }

    /// The walk to `from` from where the clear field ends (`clear_field(home)`), turned round to begin at `home`, if it takes
    /// no fire at all: with the held places as the fire, a way round every one of them. `None`: each way there is crosses one
    pub fn way_round(&self, w: usize, h: usize, f: &Clear, home: Vec3, from: Vec3) -> Option<Vec<Vec3>> {
        // both ends on ground that hangs together, else there is no way at all: `entry` takes a `home` in a pocket of ground as
        // reached over the cliff round it, and such a line nothing on the ground shuts (v1a191 7:43, their base at
        // (2560,6496): the front line closed those lines without end and the game froze)
        let part = |q: &u32| self.part[*q as usize];
        let ends = self.field_seeds(w, h, from)?;
        if !ends.iter().any(|q| f.base.0.iter().any(|b| part(b) == part(q))) {
            return None;
        }
        let (p, _) = self.entry(w, h, &f.base, from)?;
        if f.hit[p as usize] > 0.0 {
            return None;
        }
        let mut r = self.clear_route(w, h, f, from, home)?;
        r.reverse();
        Some(r)
    }

    /// The parts of the ground with a square within `reach` of `p`: where a unit that works from `reach` away can stand
    /// to work there. The square is measured to its nearest point, as a unit stands anywhere in it
    fn parts_by(&self, w: usize, h: usize, p: Vec3, reach: f32) -> Vec<u32> {
        let (fx, fz) = self.sq(w, h, p);
        let r = (reach / SQ).ceil() as isize;
        let mut out: Vec<u32> = Vec::new();
        for z in (fz - r).max(0)..=(fz + r).min(h as isize - 1) {
            for x in (fx - r).max(0)..=(fx + r).min(w as isize - 1) {
                let q = self.piece[z as usize * w + x as usize];
                if q == u32::MAX || out.contains(&self.part[q as usize]) {
                    continue;
                }
                let near = |a: f32, i: isize| a - a.clamp(i as f32 * SQ, (i + 1) as f32 * SQ);
                let (dx, dz) = (near(p.x, x), near(p.z, z));
                if dx * dx + dz * dz <= reach * reach {
                    out.push(self.part[q as usize]);
                }
            }
        }
        out
    }

    /// Whether a unit that works from `reach` away has a way from `from` to work at `to`: one part of the ground comes
    /// within its reach of both ends (at `from` too: it stands beside the job it comes from, not on it). A walk's length
    /// (`length`) ends at the nearest ground the unit can stand on, however far from `to` that is: a ship's walk to a tree
    /// inland ended at the shore and read as a way there. Four ships of ours were sent for trees they could not get to,
    /// and extractors inland were priced as a Construction Ship's (owner, 2026-12-22, DSD 8 Way 1.1: "you have 4 ships
    /// sending to colelct trees that are out of reach")
    pub fn works_at(&self, w: usize, h: usize, from: Vec3, to: Vec3, reach: f32) -> bool {
        let part = |p: Vec3| {
            let (x, z) = self.sq(w, h, p);
            let q = self.piece[z as usize * w + x as usize];
            (q != u32::MAX).then(|| self.part[q as usize])
        };
        // both ends on one part: nearly every trip, answered with two reads
        if part(from).is_some_and(|c| part(to) == Some(c)) {
            return true;
        }
        let ends = self.parts_by(w, h, to, reach);
        !ends.is_empty() && self.parts_by(w, h, from, reach).iter().any(|c| ends.contains(c))
    }

    /// Whether a unit that starts at `from` gets to where it works on `to` from `reach` away (a fighter: its weapon's
    /// range): a part of the ground within `reach` of `to` is the part it starts on - the one under `from`, or the nearest
    /// where nothing under it can be stood on (a ship's start on land, a lab on the spot). Unlike `works_at` the start is
    /// never widened by the reach: a long gun on a plateau would start from the foot of the cliff. Unlike `length` a start
    /// that is shut in stays shut in: `entry` walks on from the nearest ground that leads there, over the cliff, and on
    /// AcidicQuarry every bot and vehicle read as reaching 24 of 24 spots from a plateau joined to 3 (v1a84: 19,488 metal
    /// of ground army never left the start)
    pub fn gets_at(&self, w: usize, h: usize, from: Vec3, to: Vec3, reach: f32) -> bool {
        self.start_part(w, h, from).is_some_and(|c| self.part_off(w, h, c, to) <= reach * reach)
    }

    /// The part of the ground a unit that starts at `from` is on: under it, or the nearest where nothing under it can be stood on
    pub fn start_part(&self, w: usize, h: usize, from: Vec3) -> Option<u32> {
        self.snap(w, h, from, &|_| true).map(|(q, _)| self.part[q as usize])
    }

    /// How near part `c` of the ground comes to `to`, squared (INFINITY: no such part): every reach is then one comparison (`gets_at`).
    /// Looked for ring by ring round `to`, or over the part's own squares where those are fewer
    pub fn part_off(&self, w: usize, h: usize, c: u32, to: Vec3) -> f32 {
        let Some((sq, _)) = self.part_sq.get(&c) else { return f32::INFINITY };
        let near = |a: f32, i: isize| a - a.clamp(i as f32 * SQ, (i + 1) as f32 * SQ);
        let off = |x: isize, z: isize| near(to.x, x).powi(2) + near(to.z, z).powi(2);
        let (fx, fz) = self.sq(w, h, to);
        let mut best = f32::INFINITY;
        // (what lies `r` squares away is at least `r - 1` whole squares off)
        for r in 0..w.max(h) as isize {
            if best <= (((r - 1).max(0)) as f32 * SQ).powi(2) {
                return best;
            }
            if (2 * r + 1).pow(2) as usize > sq.len() {
                break;
            }
            for z in (fz - r).max(0)..=(fz + r).min(h as isize - 1) {
                let step = if (z - fz).abs() == r { 1 } else { (2 * r).max(1) };
                let mut x = fx - r;
                while x <= fx + r {
                    if (0..w as isize).contains(&x) {
                        let q = self.piece[z as usize * w + x as usize];
                        if q != u32::MAX && self.part[q as usize] == c {
                            best = best.min(off(x, z));
                        }
                    }
                    x += step;
                }
            }
        }
        sq.iter().map(|&i| off((i as usize % w) as isize, (i as usize / w) as isize)).fold(best, f32::min)
    }

    /// Where a walk between `other` and the field's end `root` ends instead, when no ground joins the two: the nearest
    /// place to `root` on the ground `other` is on, if that is the larger of the two grounds; `None` where `root` holds.
    /// The walk is on the larger one: the smaller is a ledge the slopes cut off, worked at from beside it. `entry` puts
    /// the walker on ground that leads to the end, so a walk to a ledge began on the ledge, over the cliff: v1a197, 0:13,
    /// T2's Commander chose a Tidal Generator at (5304,2088) for a walk told as 10 s, and it took about 64
    pub fn foot(&self, w: usize, h: usize, f: &(Vec<u32>, Vec<f32>), other: Vec3, root: Vec3) -> Option<Vec3> {
        let (x, z) = self.sq(w, h, other);
        let q = self.piece[z as usize * w + x as usize];
        let q = if q != u32::MAX { q } else { self.snap(w, h, other, &|_| true)?.0 };
        let c = self.part[q as usize];
        let size = |c: u32| self.part_sq.get(&c).map_or(0, |s| s.0.len());
        let own = size(c);
        if f.0.iter().any(|&r| self.part[r as usize] == c || size(self.part[r as usize]) >= own) {
            return None;
        }
        let at = self.sq(w, h, root);
        *self.feet.borrow_mut().entry((at, c)).or_insert_with(|| {
            let (_, _, r) = self.snap_part(w, h, root, c)?;
            // the nearest square of that ring, as `snap_part` found it
            let mut best: Option<(isize, isize, isize)> = None;
            for k in -r..=r {
                for (x, z) in [(at.0 + k, at.1 - r), (at.0 + k, at.1 + r), (at.0 - r, at.1 + k), (at.0 + r, at.1 + k)] {
                    if x < 0 || z < 0 || x >= w as isize || z >= h as isize {
                        continue;
                    }
                    let q = self.piece[z as usize * w + x as usize];
                    let s = (x - at.0).pow(2) + (z - at.1).pow(2);
                    if q != u32::MAX && self.part[q as usize] == c && best.is_none_or(|b| s < b.0) {
                        best = Some((s, x, z));
                    }
                }
            }
            best.map(|(_, x, z)| Vec3::new((x as f32 + 0.5) * SQ, root.y, (z as f32 + 0.5) * SQ))
        })
    }

    /// Where a walk from `from` joins the field: the nearest piece that leads there and the step to it
    fn entry(&self, w: usize, h: usize, f: &(Vec<u32>, Vec<f32>), from: Vec3) -> Option<(u32, f32)> {
        let mut parts: Vec<u32> = f.0.iter().map(|&q| self.part[q as usize]).collect();
        parts.sort_unstable();
        parts.dedup();
        self.entry_in(w, h, &parts, &|q| f.1[q as usize].is_finite(), from)
    }

    /// `entry` for any field ending in the parts `parts` (each once), `leads` telling the pieces it reached
    fn entry_in(&self, w: usize, h: usize, parts: &[u32], leads: &dyn Fn(u32) -> bool, from: Vec3) -> Option<(u32, f32)> {
        // the pieces that lead there are those of the seeds' parts: the ring search over them is the nearest of each
        // part (kept), the one found in the first ring, the nearest within it (as the search itself takes it)
        let at = self.sq(w, h, from);
        let mut pick: Option<(u32, f32, isize)> = None;
        for &c in parts {
            let n = *self
                .near
                .borrow_mut()
                .entry((at, c))
                .or_insert_with(|| self.snap_part(w, h, from, c));
            if let Some(n) = n {
                if pick.is_none_or(|b| (n.2, n.1) < (b.2, b.1)) {
                    pick = Some(n);
                }
            }
        }
        let (p, s) = match pick {
            Some((q, s, _)) if leads(q) => (q, s),
            // (a step one way only: the parts read joined, the field did not reach it)
            _ => self.snap(w, h, from, leads)?,
        };
        Some((p, s))
    }
}

#[cfg(test)]
mod ring_tests {
    use super::*;

    /// The ring of the nearest piece found by looking at every square: what `rings` must read
    fn looked(piece: &[u32], w: usize, h: usize, x: usize, z: usize) -> u16 {
        (0..w * h)
            .filter(|&i| piece[i] != u32::MAX)
            .map(|i| (i % w).abs_diff(x).max((i / w).abs_diff(z)) as u16)
            .min()
            .unwrap_or(u16::MAX)
    }

    /// Two islands in a sea: every square's ring is the one a look at the whole map finds, 0 on land and more at sea
    #[test]
    fn ring_is_the_nearest_land() {
        let (w, h) = (40, 25);
        let mut piece = vec![u32::MAX; w * h];
        for i in [3 * w + 4, 3 * w + 5, 4 * w + 4, 20 * w + 33] {
            piece[i] = 1;
        }
        let d = rings(&piece, w, h);
        for z in 0..h {
            for x in 0..w {
                assert_eq!(d[z * w + x], looked(&piece, w, h, x, z), "({x},{z})");
            }
        }
        assert_eq!((d[3 * w + 4], d[w * h - 1]), (0, 6));
    }

    /// The searches start where the land starts, not at ring 0 (v1a83's 57 s start on Mariposa Island), and still find
    /// the nearest land; on land they start on the spot
    #[test]
    fn a_search_from_the_sea_starts_at_the_land() {
        let (w, h) = (40, 25);
        let mut piece = vec![u32::MAX; w * h];
        piece[3 * w + 4] = 0;
        piece[20 * w + 33] = 1;
        let ring = rings(&piece, w, h);
        let core = CoarseCore {
            piece,
            ring,
            mid: vec![(0.0, 0.0); 2],
            slow: Vec::new(),
            next: vec![Vec::new(); 2],
            part: vec![0, 1],
            part_sq: Default::default(),
            spot_fields: Default::default(),
        };
        let co = Coarse { core: std::rc::Rc::new(core), near: Default::default(), feet: Default::default() };
        let at = |x: usize, z: usize| Vec3::new((x as f32 + 0.5) * SQ, 0.0, (z as f32 + 0.5) * SQ);
        assert_eq!(co.rings_from(w, h, 39, 0).start, 20);
        assert_eq!(co.rings_from(w, h, 4, 3).start, 0);
        assert_eq!(co.field_seeds(w, h, at(39, 0)), Some(vec![1]));
        assert_eq!(co.snap(w, h, at(0, 0), &|_| true).map(|x| x.0), Some(0));
    }

    /// A mover that can stand nowhere has no ring to start at, and one that can everywhere starts on the spot
    #[test]
    fn no_land_and_all_land() {
        assert!(rings(&[u32::MAX; 12], 4, 3).iter().all(|&r| r == u16::MAX));
        assert!(rings(&[7; 12], 4, 3).iter().all(|&r| r == 0));
    }
}

#[cfg(test)]
mod speed_tests {
    use super::*;

    // spots side by side are one area and asked about once; a spot across the map is its own, and so is one off the edge
    #[test]
    fn neighbours_share_an_area_and_far_places_do_not() {
        let at = |x: f32, z: f32| area_of(&Vec3 { x, y: 0.0, z });
        assert_eq!(at(1000.0, 800.0), at(900.0, 900.0));
        assert_ne!(at(1000.0, 800.0), at(1100.0, 800.0));
        assert_ne!(at(1000.0, 800.0), at(1000.0, 5000.0));
        assert_ne!(at(-10.0, 10.0), at(10.0, 10.0));
    }

    // Recoil CMoveMath::GetPosSpeedMod by hand: a bot (class 1, slopeMod 4) on a 0.1 slope rising along +x
    #[test]
    fn uphill_slows_downhill_not() {
        let m = Mover { slope_mod: 4.0, class: 1, ..Default::default() };
        let (g, slope) = ((0.5f32, 0.0f32), 0.1f32);
        let up = speed_mod(&m, slope, g, 0.0, (1.0, 0.0), 1.0, 1.0);
        assert!((up - 1.0 / (1.0 + slope * 4.0)).abs() < 1e-6);
        // across the slope: the cosine is 0, no slowing; downhill none
        assert_eq!(speed_mod(&m, slope, g, 0.0, (0.0, 1.0), 1.0, 1.0), 1.0);
        assert_eq!(speed_mod(&m, slope, g, 0.0, (-1.0, 0.0), 1.0, 1.0), 1.0);
        // the terrain type and the water multiply in
        assert!((speed_mod(&m, 0.0, (0.0, 0.0), 2.0, (1.0, 0.0), 0.5, 2.5) - 0.4).abs() < 1e-6);
        // a hovercraft: free on water, the slope on land; a ship: only its terrain speed
        let hv = Mover { class: 2, ..m.clone() };
        assert_eq!(speed_mod(&hv, slope, g, 3.0, (1.0, 0.0), 1.0, 2.5), 1.0);
        assert_eq!(speed_mod(&hv, slope, g, 3.0, (1.0, 0.0), 1.0, 1e4), 0.0);
        assert!((speed_mod(&hv, slope, g, 0.0, (1.0, 0.0), 1.0, 1.0) - up).abs() < 1e-6);
        assert_eq!(speed_mod(&Mover { class: 3, ..m.clone() }, slope, g, 9.0, (1.0, 0.0), 0.7, 2.5), 0.7);
    }
}

#[cfg(test)]
mod walk_tests {
    use super::*;

    const W: usize = 192;

    /// Flat land of `W` squares a side with a cliff on the squares `cliff` names, and one bot's pieces on it at the size
    /// the Brain's walks use (`start::walk_field_on`)
    fn land(cliff: &dyn Fn(usize, usize) -> bool) -> (Ground, std::rc::Rc<Coarse>) {
        let slope = (0..W * W).map(|i| if cliff(i % W, i / W) { 1.0 } else { 0.0 }).collect();
        let m = Mover { max_slope: 0.5, max_depth: 20.0, min_water: f32::NEG_INFINITY, slope_mod: 4.0, class: 1, ..Default::default() };
        let g = Ground::new(slope, W, &[], [(1, m)].into_iter().collect());
        let c = std::rc::Rc::new(g.coarse(1, 2 * BLOCK).expect("the bot's pieces"));
        (g, c)
    }

    /// The course's length, leg by leg
    fn legs(r: &[Vec3]) -> f32 {
        r.windows(2).map(|x| x[0].d2(&x[1])).sum()
    }

    // On open ground a walk is the line between its ends, at every length a builder walks and wherever in a block its
    // ends lie. The failure it holds off (sims nBp_0-3, 2026-12-22): every walk went over the middles of 256-elmo blocks,
    // the lab site 274 elmos from the commander read 508, a constructor's walks 3-5 s too long
    #[test]
    fn open_ground_is_walked_straight() {
        let (g, c) = land(&|_, _| false);
        for k in 0..64 {
            let to = Vec3::new(1300.0 + 37.0 * (k % 8) as f32, 0.0, 1300.0 + 37.0 * (k / 8) as f32);
            let f = c.field(g.w, g.h, to).expect("a field");
            for r in [40.0f32, 160.0, 274.0, 440.0, 800.0, 1200.0] {
                let t = k as f32;
                let from = Vec3::new(to.x + r * t.cos(), 0.0, to.z + r * t.sin());
                let l = c.length(g.w, g.h, &f, from, to).expect("a way");
                assert!((l - r).abs() < 0.5, "{r} elmos of open ground read as {l}, to {},{}", to.x, to.z);
                let way = legs(&c.route(g.w, g.h, &f, from, to).expect("a course"));
                assert!((way - l).abs() < 0.5, "the course is {way} long, the walk {l}");
            }
        }
    }

    /// The walk's length from `from` to `to` as the Brain measures it (`start::walk_field_to`): its end moved to `foot`
    /// where no ground joins the two
    fn walked(g: &Ground, c: &Coarse, from: Vec3, to: Vec3) -> f32 {
        let f = c.field(g.w, g.h, to).expect("a field");
        match c.foot(g.w, g.h, &f, from, to) {
            Some(e) => c.length(g.w, g.h, &c.field(g.w, g.h, e).expect("a field"), from, e).expect("a way") + e.d2(&to),
            None => c.length(g.w, g.h, &f, from, to).expect("a way"),
        }
    }

    /// A long cliff (z 80..=100, x up to 160) with a ledge 5 squares wide in it, 3 squares from its far edge
    fn ledge(x: usize, z: usize) -> bool {
        x <= 160 && (80..=100).contains(&z) && !((50..=54).contains(&x) && (93..=97).contains(&z))
    }

    // A place on a ledge in a cliff is walked to round the cliff. The failure it holds off (v1a197, 0:13): the walker was
    // put on the ledge, over the cliff, and the way round read as the straight line
    #[test]
    fn a_ledge_in_a_cliff_is_walked_to_round_the_cliff() {
        let (g, c) = land(&ledge);
        let to = Vec3::new(52.5 * SQ, 0.0, 95.5 * SQ);
        let from = Vec3::new(52.5 * SQ, 0.0, 60.5 * SQ);
        let l = walked(&g, &c, from, to);
        assert!(l > 5.0 * from.d2(&to), "{l} elmos, {} straight", from.d2(&to));
    }

    // The opposite cases: from the ledge's own side it is a short walk, and a walk that starts on the ledge goes on from
    // the ground beside it
    #[test]
    fn a_ledge_beside_our_ground_is_a_short_walk() {
        let (g, c) = land(&ledge);
        let on = Vec3::new(52.5 * SQ, 0.0, 95.5 * SQ);
        let beside = Vec3::new(52.5 * SQ, 0.0, 125.5 * SQ);
        for (a, b) in [(beside, on), (on, beside)] {
            let l = walked(&g, &c, a, b);
            assert!(l < 1.5 * a.d2(&b), "{l} elmos, {} straight", a.d2(&b));
        }
    }

    // A base on ground walled in all round has no way to us, so none round the front line either. The failure it holds off
    // (v1a191, 7:43): the way read as a straight line over the cliff, no stretch shut it and the game froze
    #[test]
    fn a_walled_in_base_has_no_way_round() {
        let ring = |x: usize, z: usize| (90..=110).contains(&x) && (90..=110).contains(&z) && !((94..=106).contains(&x) && (94..=106).contains(&z));
        let (g, c) = land(&ring);
        let home = Vec3::new(100.0 * SQ, 0.0, 100.0 * SQ);
        let f = c.clear_field(g.w, g.h, home, &vec![0.0; c.mid.len()]).expect("a field");
        assert!(c.way_round(g.w, g.h, &f, home, Vec3::new(20.0 * SQ, 0.0, 100.0 * SQ)).is_none());
    }

    // The opposite case: a base behind a cliff that can be walked round keeps its way, and it goes round the cliff
    #[test]
    fn a_base_behind_a_cliff_keeps_its_way_round() {
        let (g, c) = land(&|x, z| (58..=62).contains(&x) && z > 40);
        let home = Vec3::new(100.0 * SQ, 0.0, 100.0 * SQ);
        let from = Vec3::new(20.0 * SQ, 0.0, 100.0 * SQ);
        let f = c.clear_field(g.w, g.h, home, &vec![0.0; c.mid.len()]).expect("a field");
        let r = c.way_round(g.w, g.h, &f, home, from).expect("a way round the cliff");
        assert!(legs(&r) > 1.3 * home.d2(&from), "{} elmos, {} straight", legs(&r), home.d2(&from));
    }

    /// Land with a sea on its left 64 squares and a pond on (150..156, 150..156), and one ship's pieces on it
    fn shore() -> (Ground, std::rc::Rc<Coarse>) {
        let wet = |x: usize, z: usize| x < 64 || ((150..156).contains(&x) && (150..156).contains(&z));
        let mut g = {
            let m = Mover { max_slope: 0.5, max_depth: f32::INFINITY, min_water: 10.0, slope_mod: 4.0, class: 3, ..Default::default() };
            Ground::new(vec![0.0; W * W], W, &[], [(1, m)].into_iter().collect())
        };
        g.depth = (0..W * W).map(|i| if wet(i % W, i / W) { 50.0 } else { 0.0 }).collect();
        let c = std::rc::Rc::new(g.coarse(1, 2 * BLOCK).expect("the ship's pieces"));
        (g, c)
    }

    // A ship has no work inland, though a walk's length ends at the shore and reads as a way. The failure it holds off:
    // DSD 8 Way 1.1, 2026-12-22, four ships sent for trees on land
    #[test]
    fn a_ship_has_no_work_inland() {
        let (g, c) = shore();
        let ship = Vec3::new(500.0, 0.0, 1500.0);
        let tree = Vec3::new(2000.0, 0.0, 1500.0);
        let f = c.field(g.w, g.h, tree).expect("a field");
        assert!(c.length(g.w, g.h, &f, ship, tree).is_some(), "the walk's length alone reads as a way");
        assert!(!c.works_at(g.w, g.h, ship, tree, 150.0), "a tree 976 elmos inland");
        // beside a pond the ship can't get to
        let pond = Vec3::new(153.0 * SQ, 0.0, 149.0 * SQ);
        assert!(!c.works_at(g.w, g.h, ship, pond, 150.0), "a tree beside another water");
    }

    // A raid of ours is priced on what its guns get to. The failure it holds off: v1a210, 40:06-54:57, three Dreadnoughts and
    // an Epoch of 29,900 metal from a yard in a closed lake, bought for buildings no ship gets near. The opposite: what stands
    // by its water is its target, and a longer gun has more of them
    #[test]
    fn a_ship_raids_only_what_its_guns_get_to() {
        let (g, c) = shore();
        let ship = Vec3::new(500.0, 0.0, 1500.0);
        let at = [1100.0, 2000.0, 3000.0].map(|x| (Vec3::new(x, 0.0, 1500.0), 1, 50.0, 100.0)).to_vec();
        let prey = super::super::army::Prey { at, guards: Vec::new(), open: Default::default() };
        let n = |reach: f32| prey.there(0, reach, |p| c.gets_at(g.w, g.h, ship, p, reach)).len();
        assert_eq!((n(50.0), n(300.0), n(1000.0), n(2450.0)), (0, 1, 2, 3));
    }

    // What a raid's guns get to is looked up once for all the kinds and counts of one move type and reach: asked for each, it was two
    // thirds of the thoughts of 200-260 ms (owner, 2026-12-30: "resolve the brain freeze ..."). The opposite: another reach or
    // another move type is looked up anew, with its own answer
    #[test]
    fn what_a_raid_gets_to_is_looked_up_once() {
        let at = [1.0, 2.0, 3.0].map(|x| (Vec3::new(x, 0.0, 0.0), 1, 50.0, 100.0)).to_vec();
        let prey = super::super::army::Prey { at, guards: Vec::new(), open: Default::default() };
        let asked = std::cell::Cell::new(0);
        let n = |pt: i32, reach: f32| {
            prey.there(pt, reach, |p| {
                asked.set(asked.get() + 1);
                p.x <= reach
            })
            .len()
        };
        assert_eq!((n(0, 2.0), n(0, 2.0), n(0, 2.0), asked.get()), (2, 2, 2, 3));
        assert_eq!((n(0, 1.0), n(1, 2.0), asked.get()), (1, 2, 9));
    }

    // The opposite case: what stands on the shore within its reach is the ship's work, also from a job on the shore; and a
    // bot still works at a place it can't stand on (a ledge) from the ground beside it
    #[test]
    fn a_ship_works_the_shore() {
        let (g, c) = shore();
        let ship = Vec3::new(500.0, 0.0, 1500.0);
        let by = |d: f32| Vec3::new(64.0 * SQ + d, 0.0, 1500.0);
        assert!(c.works_at(g.w, g.h, ship, by(140.0), 150.0));
        assert!(!c.works_at(g.w, g.h, ship, by(160.0), 150.0));
        assert!(c.works_at(g.w, g.h, by(100.0), Vec3::new(300.0, 0.0, 300.0), 150.0), "from a job on the shore");
        let (g, c) = land(&|x, z| (100..106).contains(&x) && (100..106).contains(&z));
        let ledge = Vec3::new(103.0 * SQ, 0.0, 103.0 * SQ);
        assert!(c.works_at(g.w, g.h, Vec3::new(300.0, 0.0, 300.0), ledge, 130.0));
    }

    // A start walled in by cliffs gets to what stands on its plateau and to nothing beyond, whatever a walk's length
    // reads. The failure it holds off: v1a84 on AcidicQuarry, 3 of 24 spots joined to the start and all 24 read as reached
    #[test]
    fn a_plateau_shuts_its_units_in() {
        // a ring of cliff, 4 squares wide, round the squares 60-100
        let ring = |x: usize, z: usize| {
            let out = |a: usize, b: usize| (a..b).contains(&x) && (a..b).contains(&z);
            out(56, 104) && !out(60, 100)
        };
        let (g, c) = land(&ring);
        let at = |x: f32, z: f32| Vec3::new(x * SQ, 0.0, z * SQ);
        let (home, far) = (at(80.0, 80.0), at(150.0, 80.0));
        let f = c.field(g.w, g.h, far).expect("a field");
        assert!(c.length(g.w, g.h, &f, home, far).is_some(), "the walk's length alone reads as a way");
        assert!(!c.gets_at(g.w, g.h, home, far, 100.0), "a spot past the cliff");
        assert!(c.gets_at(g.w, g.h, home, at(65.0, 90.0), 100.0), "a spot on the plateau");
        assert!(!c.gets_at(g.w, g.h, at(98.0, 80.0), far, 600.0), "a long gun does not start from the cliff's foot");
    }

    // The share of the map a kind is valued by (`start::map_reach`) counts the spots it gets to, not those a walk's length
    // finds a way to over the cliff. The failure it holds off: v1a84's 19,488 metal of ground army that never left the
    // start. The opposite: with no cliff every spot counts, each at its walk
    #[test]
    fn spots_past_a_cliff_are_not_counted_as_reached() {
        let at = |x: f32, z: f32| Vec3::new(x * SQ, 0.0, z * SQ);
        let (home, spots) = (at(80.0, 80.0), [at(65.0, 90.0), at(150.0, 80.0), at(20.0, 20.0)]);
        let count = |cliff: &dyn Fn(usize, usize) -> bool| {
            let (g, c) = land(cliff);
            let f = c.field(g.w, g.h, home).expect("a field");
            super::super::start::reached(spots.into_iter(), |p| c.gets_at(g.w, g.h, home, p, 100.0), |p| c.length(g.w, g.h, &f, p, home)).len()
        };
        let ring = |x: usize, z: usize| {
            let out = |a: usize, b: usize| (a..b).contains(&x) && (a..b).contains(&z);
            out(56, 104) && !out(60, 100)
        };
        assert_eq!(count(&ring), 1, "only the spot on the plateau");
        assert_eq!(count(&|_, _| false), 3, "open ground shuts nothing out");
    }

    // The opposite case: a start or a spot just off the ground that can be stood on is no wall. A start on a ledge goes
    // from the ground beside it, a spot on a ledge is shot at from there, and a ship's start on land is the nearest water
    #[test]
    fn a_step_off_the_ground_shuts_nothing_in() {
        let (g, c) = land(&|x, z| (100..106).contains(&x) && (100..106).contains(&z));
        let (ledge, far) = (Vec3::new(103.0 * SQ, 0.0, 103.0 * SQ), Vec3::new(300.0, 0.0, 300.0));
        assert!(c.gets_at(g.w, g.h, ledge, far, 100.0), "from the ledge");
        assert!(c.gets_at(g.w, g.h, far, ledge, 130.0), "to the ledge");
        let (g, c) = shore();
        let inland = Vec3::new(80.0 * SQ, 0.0, 1500.0);
        assert!(c.gets_at(g.w, g.h, inland, Vec3::new(300.0, 0.0, 300.0), 100.0), "a ship from the shore's water");
        assert!(!c.gets_at(g.w, g.h, inland, Vec3::new(2000.0, 0.0, 1500.0), 150.0), "and not to a spot inland");
        // one part asked alone answers as all the parts within reach do, near and far, short guns and long
        for (x, reach) in [(300.0, 100.0), (1500.0, 150.0), (1500.0, 900.0), (2000.0, 150.0), (2000.0, 2450.0)] {
            let to = Vec3::new(x, 0.0, 1500.0);
            for &p in c.part_sq.keys() {
                assert_eq!(c.part_off(g.w, g.h, p, to) <= reach * reach, c.parts_by(g.w, g.h, to, reach).contains(&p), "{x} {reach}");
            }
        }
    }

    // The nearest ground is not the first ring's that holds any: round a closed square of 21 squares with one corner open at 20, the corner
    // is 28 squares off and the edge at 22 nearer. The reach kept for every gun (`part_off`) must be the edge's
    #[test]
    fn the_nearest_ground_is_not_the_first_found() {
        let (g, c) = land(&|x, z| {
            let (dx, dz) = (x as i32 - 100, z as i32 - 100);
            dx.abs().max(dz.abs()) <= 21 && !(dx >= 20 && dz >= 20)
        });
        let to = Vec3::new(100.5 * SQ, 0.0, 100.5 * SQ);
        let part = c.start_part(g.w, g.h, Vec3::new(300.0, 0.0, 300.0)).unwrap();
        let off = c.part_off(g.w, g.h, part, to).sqrt() / SQ;
        assert!((21.0..23.0).contains(&off), "{off}");
        for reach in [20.0 * SQ, 21.0 * SQ, 22.0 * SQ, 24.0 * SQ, 29.0 * SQ] {
            assert_eq!(off * SQ <= reach, c.parts_by(g.w, g.h, to, reach).contains(&part), "{reach}");
        }
    }

    // One search answers the way to the nearest of many places as a walk to each of them does: never shorter than the
    // least of those walks, and longer by less than a block. The failure it holds off: the commander's way back to cover
    // asked of every cover from every step of its road, 6.6 million walks of a 31-minute game (v1a80 replayed)
    #[test]
    fn one_search_finds_the_nearest_of_many() {
        let (g, c) = land(&|x, z| (95..97).contains(&x) && z < 120);
        let at = |k: usize, a: usize, b: usize| Vec3::new(((k * a) % 2900 + 80) as f32, 0.0, ((k * b) % 2900 + 80) as f32);
        let ends: Vec<Vec3> = (1..40).map(|k| at(k, 811, 1277)).filter(|p| c.piece[g.sq(*p)] != u32::MAX).collect();
        let n = c.nearest_field(g.w, g.h, ends.clone());
        let fields: Vec<_> = ends.iter().map(|e| c.field(g.w, g.h, *e).expect("a field")).collect();
        for k in 1..300 {
            let from = at(k, 397, 1601);
            // on the cliff itself either side is a step away: no unit stands there
            if c.piece[g.sq(from)] == u32::MAX {
                continue;
            }
            let least = fields.iter().zip(&ends).filter_map(|(f, e)| c.length(g.w, g.h, f, from, *e)).fold(f32::INFINITY, f32::min);
            let one = c.to_nearest(g.w, g.h, &n, from).expect("a way");
            assert!(one >= least - 1.0 && one <= least + (2 * BLOCK) as f32 * SQ, "{one} elmos from {from:?}, the least walk is {least}");
        }
    }

    // The opposite case: a place just over a cliff is not near, and one on ground closed off is not reached at all
    #[test]
    fn the_nearest_behind_a_cliff_is_far() {
        let (g, c) = land(&|x, z| (95..97).contains(&x) && z < 120);
        let (from, to) = (Vec3::new(1480.0, 0.0, 800.0), Vec3::new(1600.0, 0.0, 800.0));
        let n = c.nearest_field(g.w, g.h, vec![to]);
        let l = c.to_nearest(g.w, g.h, &n, from).expect("a way round");
        assert!(l > 1500.0, "120 elmos off over the cliff, read {l}");
        let ring = |x: usize, z: usize| (x == 100 || x == 120 || z == 100 || z == 120) && (100..=120).contains(&x) && (100..=120).contains(&z);
        let (g, c) = land(&ring);
        let n = c.nearest_field(g.w, g.h, vec![Vec3::new(110.0 * SQ, 0.0, 110.0 * SQ)]);
        assert!(c.to_nearest(g.w, g.h, &n, from).is_none_or(|l| l > 300.0));
        assert!(c.to_nearest(g.w, g.h, &c.nearest_field(g.w, g.h, vec![]), from).is_none());
    }

    // The opposite case: a cliff between the ends is walked round, never through. A fix that reads every walk as the
    // line passes the test above and fails here
    #[test]
    fn a_cliff_is_walked_round() {
        // a wall two squares thick from the map's top edge down to row 120
        let (g, c) = land(&|x, z| (95..97).contains(&x) && z < 120);
        let (from, to) = (Vec3::new(1300.0, 0.0, 800.0), Vec3::new(1750.0, 0.0, 800.0));
        assert!(c.open(g.w, g.h, from, to).is_none(), "the line crosses the cliff");
        let f = c.field(g.w, g.h, to).expect("a field");
        let l = c.length(g.w, g.h, &f, from, to).expect("a way round");
        // round the wall's foot, the shortest way there is
        let foot = Vec3::new(96.0 * SQ, 0.0, 120.0 * SQ);
        let least = from.d2(&foot) + foot.d2(&to);
        assert!(l >= least - 2.0 * SQ, "{l} elmos, but the way round is {least}");
    }
}
