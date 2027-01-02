//! Where a building goes so that what a lab makes can leave it.
//!
//! rs098: the Vehicle Plant at (1440,3216) faced east onto a mound (heights 286-321 against the plateau's 237, the
//! ground a vehicle cannot climb), and the commander's Solar at (1528,3112) filled the one gap north of the mound. The
//! plant's Whistler waited 3:00-5:55 with nothing building, Construction Vehicle #21 stood inside the plant from 2:38 and
//! #28 pushed against the Solar's corner at (1567,3165); all three moved within 8 s of the Solar dying at 5:51, with the
//! bank full (1249/1250) and our army at 0 at 6:00.

use super::ground::Ground;
use super::Brain;
use crate::defs::Def;
use crate::game::{Game, Vec3};

/// A ground rectangle: x from..to, z from..to.
#[derive(Clone, Copy, Debug)]
pub struct Rect2 {
    pub x0: f32,
    pub x1: f32,
    pub z0: f32,
    pub z1: f32,
}

impl Rect2 {
    /// the same ground
    pub fn same(&self, o: &Rect2) -> bool {
        self.x0 == o.x0 && self.x1 == o.x1 && self.z0 == o.z0 && self.z1 == o.z1
    }

    /// the smallest ground that holds both
    pub fn with(&self, o: &Rect2) -> Rect2 {
        Rect2 { x0: self.x0.min(o.x0), x1: self.x1.max(o.x1), z0: self.z0.min(o.z0), z1: self.z1.max(o.z1) }
    }

    /// Whether the two rectangles share ground (edges that only touch do not).
    pub fn overlaps(&self, o: &Rect2) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.z0 < o.z1 && o.z0 < self.z1
    }

    /// a plan for this same ground: its centre lies on it (three labs' sites held at one point, sim self136). A neighbour
    /// whose body only overlaps at the edge is a building beside it: our bodies are the def's footprint, and the engine
    /// sets two Solars 64 apart whose 80-elmo bodies overlap 16 at a corner (v1a07 f=1021, (1352,2552) and (1416,2616))
    pub fn holds_centre(&self, o: &Rect2) -> bool {
        let (x, z) = ((o.x0 + o.x1) * 0.5, (o.z0 + o.z1) * 0.5);
        self.x0 <= x && x <= self.x1 && self.z0 <= z && z <= self.z1
    }
}

/// A building as the wall tests take it: its footprint and which of its squares a walker can cross (`build::Shape`). Taken
/// as whole rectangles, buildings hid the pockets between Solars, whose corners the engine lets units over: a Construction
/// Vehicle standing over two Solars' corners at (674,2608) was shut in by the Solar at (680,2680), and the commander at
/// (613,2640) by the Advanced Solar at (560,2576), each site read as walling nothing (memory game n34_0, f=17033 and
/// f=17244)
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub rect: Rect2,
    pub shape: crate::build::Shape,
}

impl std::ops::Deref for Block {
    type Target = Rect2;
    /// its footprint, for the tests that ask only where it lies
    fn deref(&self) -> &Rect2 {
        &self.rect
    }
}

impl From<Rect2> for Block {
    /// a footprint blocked whole
    fn from(rect: Rect2) -> Block {
        Block { rect, shape: Default::default() }
    }
}

impl Block {
    /// what tells two blocks apart: the footprint's edges and the shape
    pub fn bits(&self) -> BlockBits {
        ([self.x0, self.x1, self.z0, self.z1].map(f32::to_bits), self.shape.id)
    }
}

/// `Block::bits`
pub type BlockBits = ([u32; 4], u32);

/// The walls our buildings make together, as a group number per building: two are joined when a walker `w` squares
/// wide can't pass between them (each grown by its width, they overlap). Asked once per site search, so each candidate
/// site needs only `may_wall`
pub fn wall_groups(blocks: &[Block], w: i32) -> Vec<usize> {
    let wf = w as f32 * 8.0;
    let mut up: Vec<usize> = (0..blocks.len()).collect();
    /// The group a building belongs to: follows the union-find links to the root, halving the path as it goes.
    fn top(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    // from west to east: each is asked only of those that begin before it and its reach end. Asked of every other, a late base
    // took 6.5 ms for each site looked for (v1a212 53:00: 4,084 a game minute)
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by(|&i, &j| blocks[i].x0.total_cmp(&blocks[j].x0).then(i.cmp(&j)));
    for (n, &i) in order.iter().enumerate() {
        let g = Rect2 { x0: blocks[i].x0 - wf, x1: blocks[i].x1 + wf, z0: blocks[i].z0 - wf, z1: blocks[i].z1 + wf };
        for &j in order[n + 1..].iter().take_while(|&&j| blocks[j].x0 <= g.x1) {
            if blocks[j].overlaps(&g) {
                let (a, b) = (top(&mut up, i), top(&mut up, j));
                up[a] = b;
            }
        }
    }
    (0..blocks.len()).map(|i| top(&mut up, i)).collect()
}

/// Whether a building at `new` can close a ring at all: it must join two buildings of one wall (`wall_groups`), or stand
/// beside one with either of them open somewhere in its footprint. One full rectangle beside another encloses nothing,
/// and walls apart are joined into one by it without a ring through it. Two bodies with cut corners do close a nook
/// alone: a Solar Collector set diagonally off another, two squares away both ways, left one place a 6-wide walker could
/// stand and no way out of it (v1a105, (1304,1800) f=3827 and four or five more in that game; taken for harmless until then).
/// The full test (`walls_in`) floods the ground; this one spared it at most sites (perf_check gate23 2:00: the energy
/// options' site searches 41 ms of a 51 ms frame, every side and ring candidate flooded)
pub fn may_wall(blocks: &[Block], groups: &[usize], new: Block, w: i32) -> bool {
    let wf = w as f32 * 8.0;
    let g = Rect2 { x0: new.x0 - wf, x1: new.x1 + wf, z0: new.z0 - wf, z1: new.z1 + wf };
    let mut seen: Vec<usize> = Vec::new();
    for (i, r) in blocks.iter().enumerate() {
        // a plan on the site's own ground can have joined two walls into one group: the full test leaves it out
        if r.overlaps(&new) {
            return true;
        }
        if r.overlaps(&g) {
            if r.shape.id != 0 || new.shape.id != 0 || seen.contains(&groups[i]) {
                return true;
            }
            seen.push(groups[i]);
        }
    }
    false
}

/// Whether a building at `new` joins two walls (`wall_groups`) that both run into ground a walker can't stand on
/// (`lands`, asked of a group): the land between their far ends closes the ring, however far off it is, where `by_cliff`
/// looks only beside the site. One wall alone at a cliff is not enough: the building is then its end, not its gate
pub fn joins_by_land(blocks: &[Block], groups: &[usize], new: Rect2, w: i32, mut lands: impl FnMut(usize) -> bool) -> bool {
    let wf = w as f32 * 8.0;
    let g = Rect2 { x0: new.x0 - wf, x1: new.x1 + wf, z0: new.z0 - wf, z1: new.z1 + wf };
    let mut met: Vec<usize> = blocks.iter().zip(groups).filter(|(r, _)| r.overlaps(&g)).map(|(_, &k)| k).collect();
    met.sort_unstable();
    met.dedup();
    met.len() > 1 && met.into_iter().filter(|&k| lands(k)).nth(1).is_some()
}

/// The bounds of the chain of buildings joined to `new` (each within `wf` elmos of the next), `new` included: the window
/// `walls_in` floods, before its margin. `blocks` holds none on `new`'s own ground
pub fn chain_window(blocks: &[Block], new: Rect2, wf: f32) -> Rect2 {
    // (each building of the chain looks once for its neighbours among those not yet in it: the work grows with the base
    // squared at most, never with the game's length)
    let mut win = new;
    let mut left: Vec<&Rect2> = blocks.iter().map(|b| &b.rect).collect();
    let mut todo = vec![new];
    while let Some(c) = todo.pop() {
        let g = Rect2 { x0: c.x0 - wf, x1: c.x1 + wf, z0: c.z0 - wf, z1: c.z1 + wf };
        let mut k = 0;
        while k < left.len() {
            if left[k].overlaps(&g) {
                let r = left.swap_remove(k);
                win = Rect2 { x0: win.x0.min(r.x0), x1: win.x1.max(r.x1), z0: win.z0.min(r.z0), z1: win.z1.max(r.z1) };
                todo.push(*r);
            } else {
                k += 1;
            }
        }
    }
    win
}

/// The chains of buildings that stand (`wall_groups`) and the box each takes, so a new building's window is read off those it
/// meets. Followed building by building for each site, it was most of the wall check left in a late base
#[derive(Default)]
pub struct Chains {
    w: i32,
    of: Vec<usize>,
    boxes: Vec<Rect2>,
}

impl Chains {
    /// The chains of `blocks` for walkers `w` squares wide
    pub fn new(blocks: &[Block], w: i32) -> Chains {
        let of = wall_groups(blocks, w);
        let mut boxes: Vec<Rect2> = blocks.iter().map(|b| b.rect).collect();
        for (r, &k) in blocks.iter().zip(&of) {
            boxes[k] = boxes[k].with(r);
        }
        Chains { w, of, boxes }
    }

    /// `chain_window` of `new` among `blocks`, those these chains were made of; the ones on its own ground are left out
    pub fn window(&self, blocks: &[Block], new: Rect2) -> Rect2 {
        let wf = self.w as f32 * 8.0;
        if blocks.iter().any(|r| new.holds_centre(r)) {
            // (one left out can have been the link)
            let rest: Vec<Block> = blocks.iter().copied().filter(|r| !new.holds_centre(r)).collect();
            return chain_window(&rest, new, wf);
        }
        let g = Rect2 { x0: new.x0 - wf, x1: new.x1 + wf, z0: new.z0 - wf, z1: new.z1 + wf };
        blocks.iter().zip(&self.of).filter(|(r, _)| r.overlaps(&g)).fold(new, |a, (_, &k)| a.with(&self.boxes[k]))
    }
}

/// A walker as the pocket test takes it: the squares its footprint is wide and its move type (`Ground::canon`), whose slope
/// and water limits say what ground is a wall to it
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Walker {
    pub w: i32,
    pub pt: i32,
}

impl Walker {
    /// A unit `w` squares wide as our building sites are asked about it: a way out has to be wider than the unit, a square
    /// more at least. In v1a198 the way left from T1's Advanced Vehicle Plant was 64 elmos, a Bull's own 8 squares, and
    /// read as open: none of the 43 Bulls and Mausers made after 23:20 got out (the last Bull that did was past it at
    /// 23:12), and 51 units worth 37,170 metal stood in that yard to the end
    pub fn with_room(w: i32, pt: i32) -> Self {
        Walker { w: w + 1, pt }
    }
}

/// How far beyond the chain's window the flood first follows the ground where a cliff, water or the map's edge is part of
/// the wall (heightmap squares), 512 elmos: a cliff bulges out past the buildings that meet it, so ground shut between
/// them can reach farther than they do. Only where the work begins, never the answer: `walls_read` doubles it while two
/// sides of a building both get that far without meeting. (`shut_in` still takes it as the bound of a pocket)
const LAND_SQUARES: i32 = 64;

/// How far about a new building its sides are looked for first (squares of 8 elmos), before the whole window is laid out: a
/// measure of the work alone, any other gives the same answers (`the_search_matches_the_plain_answer_among_cliffs`)
const CLOSE_SQUARES: i32 = 32;

/// Whether ground one of `walkers` can't stand on lies within a walker's width `w` (squares) of the footprint `new`: a cliff
/// there can be the other side of a ring, so the full test is asked though the building joins no two of ours (`may_wall`)
pub fn by_cliff(ground: &Ground, new: Rect2, walkers: &[Walker], w: i32) -> bool {
    let m = w as f32 * 8.0;
    let r = Rect2 { x0: new.x0 - m, x1: new.x1 + m, z0: new.z0 - m, z1: new.z1 + m };
    cliff_in(ground, &r, walkers)
}

/// Whether any of `walkers` can't stand somewhere in `r` for the ground itself (the slope map's squares, 16 elmos)
fn cliff_in(ground: &Ground, r: &Rect2, walkers: &[Walker]) -> bool {
    let at = |v: f32| (v / 8.0).floor() as i32;
    walkers.iter().filter_map(|k| ground.stander(k.pt)).any(|stands| {
        (at(r.z0)..=at(r.z1)).step_by(2).any(|z| (at(r.x0)..=at(r.x1)).step_by(2).any(|x| !stands(x, z)))
    })
}

/// `walls_in` for every walker width `ws`: shut to any of them is walled in. One window, grid and summed table serve every
/// width (the blocked squares are the same for each; only the footprint tested differs), the window taken at the widest:
/// its chain holds every narrower one's, and a wider window reads a pocket's edge as truly as a narrower one. Built per
/// width, they were most of a 0.5-1 ms test in a packed base (vs99 replayed 16:00: `walls=22/23` of a 43 ms frame)
pub fn walls_any(blocks: &[Block], new: Block, ws: &[i32]) -> bool {
    let walkers: Vec<Walker> = ws.iter().map(|&w| Walker { w, pt: -1 }).collect();
    walls_read(blocks, new, &walkers, None).0
}

/// What one `walls_any` answer read of the ground: the chain's window (before its margin) at the joining distance `wf`,
/// and the box of the squares whose blocking it tested. The flood is a fixed walk of the window over those squares, so a
/// building added outside the box that leaves the window as it was runs the same walk to the same answer (`walls_kept`)
#[derive(Clone, Copy, Debug)]
pub struct WallRead {
    pub win: Rect2,
    pub wf: f32,
    pub read: Rect2,
    /// the squares a walker's corner can stand on in the pockets it found, at the first width it shuts out
    pub shut: usize,
}

/// Whether an answer about `new` that read `rd` still stands with the grounds `added` laid among `blocks` (all of them,
/// those added too): none of them on a square it read, and the chain's window where it was. Then the flood's walk is the
/// same step for step, and its answer too (`kept_answers_hold`)
pub fn read_holds(rd: &WallRead, new: Rect2, blocks: &[Block], added: &[Block], chains: &Chains) -> bool {
    if added.iter().any(|c| c.overlaps(&rd.read)) {
        return false;
    }
    // the window moves only by a building joined to the chain: one within the joining distance of it
    let g = Rect2 { x0: rd.win.x0 - rd.wf, x1: rd.win.x1 + rd.wf, z0: rd.win.z0 - rd.wf, z1: rd.win.z1 + rd.wf };
    if !added.iter().any(|c| c.overlaps(&g)) {
        return true;
    }
    // (an answer for walkers of another width has chains of its own)
    let own = (chains.w as f32 * 8.0 != rd.wf).then(|| Chains::new(blocks, (rd.wf / 8.0) as i32));
    let w = own.as_ref().unwrap_or(chains).window(blocks, new);
    [w.x0, w.x1, w.z0, w.z1].map(f32::to_bits) == [rd.win.x0, rd.win.x1, rd.win.z0, rd.win.z1].map(f32::to_bits)
}

/// `walls_any`, and what it read (`WallRead`); none when no walker is wider than nothing (the answer is no wall, whatever
/// the ground). With `ground`, what a walker can't stand on (a cliff, water, off the map) is a wall as a building is. Read
/// among our buildings alone, five builders were shut between a cliff and our own Vehicle Plants from 11:14 to the end of
/// the owner's Pinewood Derby game (2026-12-24, about (5300,2480)): the ground alone was open there, and so were the
/// buildings alone
pub fn walls_read(blocks: &[Block], new: Block, walkers: &[Walker], ground: Option<&Ground>) -> (bool, Option<WallRead>) {
    walls_asked(blocks, new, walkers, ground, None)
}

/// `walls_read` with the chain's window known (`Chains::window`)
fn walls_asked(blocks: &[Block], new: Block, walkers: &[Walker], ground: Option<&Ground>, chain: Option<Rect2>) -> (bool, Option<WallRead>) {
    // the ground is followed as far as it takes to say: a side that got 512 elmos away read as open, and T1's start on
    // Angel Crossing is a pocket about 1,000 deep, so our Wind Turbine at (8008,2584) shut 3,828 squares with the Vehicle
    // Plant inside and was let (v1a195 6:35: 57 units worth 6,516 metal never left). Where the near look can't tell for a
    // kind, the whole map does, for that kind alone: asked for all 20 again it took 158 ms an ask (v1a203 to 14:40)
    let (walled, read, unsure) = walls_within(blocks, new, walkers, ground, chain, false, false);
    if walled || unsure.is_empty() {
        return (walled, read);
    }
    let (walled, far, _) = walls_within(blocks, new, &unsure, ground, chain, true, false);
    // both looks were read, so the answer stands only while neither's ground changed
    let read = read.zip(far).map(|(a, b)| WallRead {
        read: Rect2 { x0: a.read.x0.min(b.read.x0), x1: a.read.x1.max(b.read.x1), z0: a.read.z0.min(b.read.z0), z1: a.read.z1.max(b.read.z1) },
        shut: b.shut,
        ..a
    });
    (walled, read)
}

/// `walls_read` for a site that is one of many: where its two sides got as far as the near look goes and did not meet, it is
/// refused, the way round unseen. Such a site cuts its ground in two for `LAND_SQUARES` beyond the buildings at least, and the
/// search has others. Asked over the whole map, 883 of 996 were walled in all the same, at 38 ms each and up to 175: 38 s
/// of the 48 s the walls took in v1a210's T2 to 25:00, and by minute 47 the game ran at 0.2 of real speed. A place that can't
/// be moved (an extractor's, a plan's) is still asked in full
pub fn walls_near(blocks: &[Block], new: Block, walkers: &[Walker], ground: Option<&Ground>, chain: Option<Rect2>) -> (bool, Option<WallRead>) {
    let (walled, read, unsure) = walls_within(blocks, new, walkers, ground, chain, false, true);
    (walled || !unsure.is_empty(), read)
}

/// What `walls_within` works on, kept from one ask to the next: rows of squares, a bit each
#[derive(Default)]
struct Scratch {
    /// where a walker can't put its corner for the buildings, where it can before the new one, and with it
    shut: Vec<u64>,
    fit: Vec<u64>,
    after: Vec<u64>,
    /// the ground reached from each side of the new building
    sides: Vec<Vec<u64>>,
    /// the kind the last refusal was for (width, ground): asked first, for the next site is mostly refused for it too
    last: Option<(i32, Option<[u32; 3]>)>,
}
thread_local! {
    static SCRATCH: std::cell::Cell<Scratch> = std::cell::Cell::default();
}

/// Rows of squares, a bit each: `nw` words a row
#[derive(Clone, Copy)]
struct Rows {
    nw: usize,
}

impl Rows {
    /// Whether square (i, j) is set in `v`
    fn has(self, v: &[u64], i: usize, j: usize) -> bool {
        v[j * self.nw + i / 64] >> (i % 64) & 1 == 1
    }

    /// Sets every square whose footprint of `w` x `w` squares from it holds a set one: the reach is doubled each step
    fn widen(self, v: &mut [u64], w: usize) {
        let (nw, mut have) = (self.nw, 1);
        while have < w {
            let by = have.min(w - have);
            for row in v.chunks_exact_mut(nw) {
                for k in 0..nw {
                    row[k] |= row[k] >> by | row.get(k + 1).map_or(0, |n| n << (64 - by));
                }
            }
            for k in 0..v.len().saturating_sub(by * nw) {
                v[k] |= v[k + by * nw];
            }
            have += by;
        }
    }

    /// Row `j` of `on` filled along `fit`, both ways, within the columns `cols` lets through
    fn along(self, fit: &[u64], on: &mut [u64], cols: &[u64], j: usize) {
        let (fit, on) = (&fit[j * self.nw..][..self.nw], &mut on[j * self.nw..][..self.nw]);
        let mut carry = 0;
        for k in 0..self.nw {
            let mut p = fit[k] & cols[k];
            let mut g = on[k] | carry & p;
            for by in [1, 2, 4, 8, 16, 32] {
                g |= p & g << by;
                p &= p << by;
            }
            on[k] = g;
            carry = g >> 63;
        }
        carry = 0;
        for k in (0..self.nw).rev() {
            let mut p = fit[k] & cols[k];
            let mut g = on[k] | carry & p;
            for by in [1, 2, 4, 8, 16, 32] {
                g |= p & g >> by;
                p &= p >> by;
            }
            on[k] = g;
            carry = g << 63;
        }
    }

    /// `on` spread over all of `fit` it joins within rows `j0`..=`j1` and the columns `cols`, or until `enough` says so: down
    /// the rows and up again, each filled along, until a turn adds nothing
    fn spread(self, fit: &[u64], on: &mut [u64], cols: &[u64], (j0, j1): (usize, usize), enough: impl Fn(&[u64]) -> bool) {
        let nw = self.nw;
        loop {
            let mut more = false;
            for (j, from) in (j0 + 1..=j1).map(|j| (j, j - 1)).chain((j0..j1).rev().map(|j| (j, j + 1))) {
                let mut new = 0;
                for k in 0..nw {
                    let x = on[from * nw + k] & fit[j * nw + k] & cols[k] & !on[j * nw + k];
                    on[j * nw + k] |= x;
                    new |= x;
                }
                if new != 0 {
                    self.along(fit, on, cols, j);
                    more = true;
                }
            }
            if !more || enough(on) {
                return;
            }
        }
    }

    /// The box of the set squares, as [i0, i1] x [j0, j1]; none when nothing is set
    fn bounds(self, v: &[u64]) -> Option<(usize, usize, usize, usize)> {
        let set = |row: &[u64]| row.iter().any(|&x| x != 0);
        let j0 = v.chunks_exact(self.nw).position(set)?;
        let j1 = v.chunks_exact(self.nw).rposition(set)?;
        let any: Vec<u64> = (0..self.nw).map(|k| (j0..=j1).fold(0, |a, j| a | v[j * self.nw + k])).collect();
        let (a, b) = (any.iter().position(|&x| x != 0)?, any.iter().rposition(|&x| x != 0)?);
        Some((a * 64 + any[a].trailing_zeros() as usize, b * 64 + 63 - any[b].leading_zeros() as usize, j0, j1))
    }
}

/// `walls_read` with the ground followed `LAND_SQUARES` beyond the buildings, or over the `whole` map; the last answer names
/// the walkers the near look was too short to tell for: two sides of the new building got that far and did not meet on the
/// way. With `first` the search ends at the first of them, for a site refused by it (`walls_near`)
fn walls_within(blocks: &[Block], new: Block, walkers: &[Walker], ground: Option<&Ground>, chain: Option<Rect2>, whole: bool, first: bool) -> (bool, Option<WallRead>, Vec<Walker>) {
    let Some(wmax) = walkers.iter().map(|k| k.w).filter(|&w| w > 0).max() else {
        return (false, None, Vec::new());
    };
    // the window: the chain of buildings joined to the new one, each within a walker's width of the next, whole, and a
    // walker's width beyond. A pocket it closes is ringed by that chain alone (a gap a walker passes is no wall), so it
    // lies inside; cut at the window's edge it would read open. Only the near neighbours taken, the fourth Solar of a
    // ring (sim self126, 49 squares) and the Advanced Solar that shut the last way out of a ring about the whole base core
    // (self127 f=19892 at (1312,3632), 171 squares where the eaten Bot Lab stood) read open
    let wf = wmax as f32 * 8.0;
    // a body on the new one's own ground is a plan for that ground (nothing stands where a building may go): counted, it
    // is the wall that had already shut the pocket, and the site excuses itself (sim self136 f=24762: the Bot Lab's,
    // the Vehicle Plant's and the Hovercraft Platform's sites all held at (1600,3664), each passing beside the others,
    // and the Bot Lab shut 143 squares). Only one whose centre it covers: dropped for any overlap, the Solar beside it whose body met its corner left the
    // ring, and the commander was walled in by its own four Solars from 0:56 to 7:26 (v1a07: each site read open, the
    // pocket of 7 squares about (1356,2644) shut by the second)
    let blocks: Vec<Block> = blocks.iter().copied().filter(|r| !new.holds_centre(r)).collect();
    let blocks = &blocks[..];
    let chain = chain.unwrap_or_else(|| chain_window(blocks, new.rect, wf));
    let about = |m: f32| Rect2 { x0: chain.x0 - m, x1: chain.x1 + m, z0: chain.z0 - m, z1: chain.z1 + m };
    // the ground is part of the ring only where the chain meets a cliff: elsewhere the window is the buildings' alone
    let ground = ground.filter(|gr| whole || cliff_in(gr, &about(wf + 8.0), walkers));
    let win = match ground {
        // a margin beyond the map, where nothing stands: no side gets to this window's edge
        Some(gr) if whole => {
            let (m, (w, h)) = (wf + 8.0, gr.size());
            Rect2 { x0: -m, x1: w + m, z0: -m, z1: h + m }
        }
        Some(_) => about(wf + 8.0 + LAND_SQUARES as f32 * 8.0),
        None => about(wf + 8.0),
    };
    // most sites are seen open close by, for every walker: laid out for each of 18 kinds, the whole base's ground was most of
    // the check in a late one (v1a212's T0 to 56:00: 1.2 ms an ask). Only the kinds not seen through there are looked at further
    let m = CLOSE_SQUARES as f32 * 8.0;
    let near = Rect2 { x0: win.x0.max(new.x0 - m), x1: win.x1.min(new.x1 + m), z0: win.z0.max(new.z0 - m), z1: win.z1.min(new.z1 + m) };
    let look = |walkers: &[Walker], win: Rect2, far: Far| walls_in_window(blocks, new, walkers, ground, (chain, wf), win, far, first);
    let (_, close, left) = look(walkers, near, Far::Close);
    if left.is_empty() {
        return (false, close, left);
    }
    let (walled, read, unsure) = look(&left, win, if whole { Far::Whole } else { Far::Near });
    // (what is shut in rests on the last look alone)
    let read = read.zip(close).map(|(a, b)| if walled { a } else { WallRead { read: a.read.with(&b.read), ..a } });
    (walled, read, unsure)
}

/// How far a look at a new building's sides goes
#[derive(Clone, Copy, PartialEq)]
enum Far {
    /// `CLOSE_SQUARES` about it: the walkers whose sides don't meet there are named, and nothing is said of them
    Close,
    /// its chain of buildings and `LAND_SQUARES` of land beyond
    Near,
    /// the whole map
    Whole,
}

/// `walls_within` in one window `win`, for a building whose chain takes `chain` at the joining distance `wf`
#[allow(clippy::too_many_arguments)]
fn walls_in_window(blocks: &[Block], new: Block, walkers: &[Walker], ground: Option<&Ground>, (chain, wf): (Rect2, f32), win: Rect2, far: Far, first: bool) -> (bool, Option<WallRead>, Vec<Walker>) {
    let whole = far == Far::Whole;
    let (gx0, gz0) = ((win.x0 / 8.0).floor() as i32, (win.z0 / 8.0).floor() as i32);
    let (nx, nz) = (((win.x1 / 8.0).ceil() as i32 - gx0).max(1) as usize, ((win.z1 / 8.0).ceil() as i32 - gz0).max(1) as usize);
    let near: Vec<&Block> = blocks.iter().filter(|r| r.overlaps(&win)).collect();
    if near.is_empty() && ground.is_none() {
        // read: the whole window, a building anywhere in it is one more near
        return (false, Some(WallRead { win: chain, wf, read: win, shut: 0 }), Vec::new());
    }
    // the squares a rectangle covers (a square is covered when its centre lies inside), as [i0, i1) x [j0, j1)
    let span = |r: &Rect2| {
        (
            (((r.x0 / 8.0).round() as i32) - gx0).max(0) as usize,
            (((r.x1 / 8.0).round() as i32) - gx0).clamp(0, nx as i32) as usize,
            (((r.z0 / 8.0).round() as i32) - gz0).max(0) as usize,
            (((r.z1 / 8.0).round() as i32) - gz0).clamp(0, nz as i32) as usize,
        )
    };
    let rows = Rows { nw: nx.div_ceil(64) };
    let nw = rows.nw;
    // the squares a building blocks of those it covers: its yard's open ones are walked over (`Block`)
    let stamp = |grid: &mut [u64], b: &Block| {
        let (i0, i1, j0, j1) = span(b);
        let (bx, bz) = (((b.x0 / 8.0).round() as i32) - gx0, ((b.z0 / 8.0).round() as i32) - gz0);
        for j in j0..j1 {
            for i in i0..i1 {
                if b.shape.blocks((i as i32 - bx) as usize, (j as i32 - bz) as usize) {
                    grid[j * nw + i / 64] |= 1 << (i % 64);
                }
            }
        }
    };
    let mut scratch = SCRATCH.take();
    let Scratch { shut, fit, after, sides, last } = &mut scratch;
    let (si0, si1, sj0, sj1) = span(&new);
    let mut ws: Vec<Walker> = walkers.iter().copied().filter(|k| k.w > 0).collect();
    ws.sort_unstable();
    // walkers of one width that stand on the same ground are one (without the ground, all of one width): told apart by
    // speed too, 25 kinds were asked each on its own over the whole map (v1a203 to 14:40)
    let mut kinds: Vec<(i32, Option<[u32; 3]>)> = Vec::new();
    ws.retain(|k| {
        let kind = (k.w, ground.and_then(|gr| gr.stand_key(k.pt)));
        !kinds.contains(&kind) && {
            kinds.push(kind);
            true
        }
    });
    if let Some(at) = last.and_then(|l| kinds.iter().position(|&k| k == l)) {
        ws[..=at].rotate_right(1);
        kinds[..=at].rotate_right(1);
    }
    // the squares whose blocking the answer rests on ([i0, i1) x [j0, j1)), across every width tried, and the squares cut off
    let (mut seen, mut cut_off) = ((usize::MAX, 0usize, usize::MAX, 0usize), 0usize);
    // the searches done: their width, the ground they rested on ([j0, j1] and its rows), and whether the look was too short
    let mut done: Vec<(usize, usize, usize, Vec<u64>, bool)> = Vec::new();
    let mut unsure: Vec<Walker> = Vec::new();
    // the width `shut` was made for
    let mut made = 0;
    let found = ws.into_iter().zip(kinds).any(|(k, kind)| {
        let w = k.w as usize;
        if nx < w || nz < w {
            return false;
        }
        let (ie, je) = (nx - w, nz - w);
        // a walker's footprint (w x w squares from its corner) with no blocked square before the new building, and the ground
        // under its middle, as the engine tests a step (`Ground::open8`)
        if made != w {
            made = w;
            shut.clear();
            shut.resize(nw * nz, 0);
            for r in &near {
                stamp(shut, r);
            }
            rows.widen(shut, w);
        }
        let whole_cols: Vec<u64> = (0..nw).map(|c| if ie >= c * 64 + 63 { !0 } else if ie < c * 64 { 0 } else { (2u64 << (ie - c * 64)) - 1 }).collect();
        fit.clear();
        fit.resize(nw * nz, 0);
        let stands = ground.and_then(|gr| gr.stand_rows(k.pt));
        for j in 0..=je {
            let row = &mut fit[j * nw..][..nw];
            for c in 0..nw {
                row[c] = whole_cols[c] & !shut[j * nw + c];
            }
            if let Some(f) = &stands {
                f(gx0 + (w / 2) as i32, gz0 + (j + w / 2) as i32, row);
            }
        }
        // a search of this width that rested on the same ground was this one's too: a tank and a bot stand alike on most
        if let Some(d) = done.iter().find(|d| d.0 == w && fit[d.1 * nw..(d.2 + 1) * nw] == d.3[..]) {
            if d.4 {
                unsure.push(k);
            }
            return false;
        }
        // on the new building's own ground: any of its blocked squares under the footprint (its yard's open ones are walked over)
        let (bx, bz) = (((new.x0 / 8.0).round() as i32) - gx0, ((new.z0 / 8.0).round() as i32) - gz0);
        let hit = |i: usize, j: usize| {
            i < si1 && i + w > si0 && j < sj1 && j + w > sj0
                && (new.shape.id == 0
                    || (j.max(sj0)..(j + w).min(sj1)).any(|z| (i.max(si0)..(i + w).min(si1)).any(|x| new.shape.blocks((x as i32 - bx) as usize, (z as i32 - bz) as usize))))
        };
        let next = move |i: usize, j: usize| {
            [(i.wrapping_sub(1), j), (i, j.wrapping_sub(1)), (i + 1, j), (i, j + 1)].into_iter().filter(move |&(a, b)| a <= ie && b <= je)
        };
        let edge = |i: usize, j: usize| i == 0 || j == 0 || i == ie || j == je;
        // the corners the new building takes (`r`): every one of them fit before
        let (ri0, ri1) = (si0.saturating_sub(w - 1).min(ie), si1.saturating_sub(1).min(ie));
        let (rj0, rj1) = (sj0.saturating_sub(w - 1).min(je), sj1.saturating_sub(1).min(je));
        let r: Vec<(usize, usize)> = (rj0..=rj1).flat_map(|j| (ri0..=ri1).map(move |i| (i, j))).filter(|&(i, j)| rows.has(fit, i, j) && hit(i, j)).collect();
        type Span = (usize, usize, usize, usize);
        let around = |b: Span| (b.0.saturating_sub(1), b.1 + w + 1, b.2.saturating_sub(1), b.3 + w + 1);
        let join = |a: Span, b: Span| (a.0.min(b.0), a.1.max(b.1), a.2.min(b.2), a.3.max(b.3));
        seen = join(seen, around((ri0, ri1, rj0, rj1)));
        if r.is_empty() {
            return false;
        }
        after.clone_from(fit);
        for &(i, j) in &r {
            after[j * nw + i / 64] &= !(1 << (i % 64));
        }
        // the ground still fitting beside them: each piece of it is a side of the building
        let mut beside: Vec<(usize, usize)> = r.iter().flat_map(|&(i, j)| next(i, j)).filter(|&(a, b)| rows.has(after, a, b)).collect();
        beside.sort_unstable();
        beside.dedup();
        // the sides are looked for close by first, and twice as far each time they don't all meet: most meet round the building
        // itself, and an answer that rests on little ground stands while the base grows elsewhere
        let mut out = CLOSE_SQUARES as usize;
        let n = loop {
            let (bi0, bi1) = (ri0.saturating_sub(out), (ri1 + out).min(ie));
            let box_j = (rj0.saturating_sub(out), (rj1 + out).min(je));
            let all = bi0 == 0 && bi1 == ie && box_j == (0, je);
            let cols: Vec<u64> = (0..nw)
                .map(|c| {
                    let from = if bi0 <= c * 64 { !0 } else if bi0 > c * 64 + 63 { 0 } else { !0 << (bi0 - c * 64) };
                    let to = if bi1 >= c * 64 + 63 { !0 } else if bi1 < c * 64 { 0 } else { (2u64 << (bi1 - c * 64)) - 1 };
                    from & to
                })
                .collect();
            let mut n = 0;
            let mut left = beside.clone();
            while let Some(&(i, j)) = left.first() {
                if n > 0 && (!all || far == Far::Close) {
                    break;
                }
                if sides.len() == n {
                    sides.push(Vec::new());
                }
                let on = &mut sides[n];
                on.clear();
                on.resize(nw * nz, 0);
                on[j * nw + i / 64] |= 1 << (i % 64);
                rows.along(after, on, &cols, j);
                // (the first side alone may be all of them: then nothing is cut off, whatever lies further)
                rows.spread(after, on, &cols, box_j, |on| n == 0 && left.iter().all(|&(a, b)| rows.has(on, a, b)));
                left.retain(|&(a, b)| !rows.has(on, a, b));
                n += 1;
            }
            if left.is_empty() || all && far != Far::Close {
                break n;
            }
            if all {
                done.push((w, 0, je, fit[..(je + 1) * nw].to_vec(), true));
                unsure.push(k);
                return false;
            }
            out *= 2;
        };
        let sides = &sides[..n];
        let mut bounds = (ri0, ri1, rj0, rj1);
        for b in sides.iter().filter_map(|s| rows.bounds(s)) {
            bounds = (bounds.0.min(b.0), bounds.1.max(b.1), bounds.2.min(b.2), bounds.3.max(b.3));
        }
        seen = join(seen, around(bounds));
        let (dj0, dj1) = (bounds.2.saturating_sub(1), (bounds.3 + 1).min(je));
        let same = |short: bool| (w, dj0, dj1, fit[dj0 * nw..(dj1 + 1) * nw].to_vec(), short);
        if n < 2 {
            done.push(same(false));
            return false;
        }
        // which sides stay open: over the whole map the largest, the land outside; else those that get to the window's edge
        let size = |s: &[u64]| s.iter().map(|x| x.count_ones() as usize).sum::<usize>();
        let on_edge = |s: &Vec<u64>| {
            (0..nw).any(|c| (s[c] | s[je * nw + c]) != 0) || (0..=je).any(|j| rows.has(s, 0, j) || rows.has(s, ie, j))
        };
        let open: Vec<bool> = if whole && ground.is_some() {
            let most = (0..n).max_by_key(|&c| (size(&sides[c]), std::cmp::Reverse(c)));
            (0..n).map(|c| most == Some(c)).collect()
        } else {
            sides.iter().map(on_edge).collect()
        };
        // two that got to the edge without meeting, by ground not looked at beyond: they may meet there or not
        if !whole && ground.is_some() && open.iter().filter(|&&o| o).count() > 1 {
            unsure.push(k);
            done.push(same(true));
            if first {
                *last = Some(kind);
            }
            return first;
        }
        // before the building, its corners joined the regions beside them: a region that is shut now, joined through them
        // to open ground (or to the edge, where a corner lies on it), was reached then and is cut off now
        let mut up: Vec<usize> = (0..n + r.len()).collect();
        /// The region a node belongs to: follows the union-find links to the root, halving the path as it goes.
        fn top(up: &mut [usize], mut i: usize) -> usize {
            while up[i] != i {
                up[i] = up[up[i]];
                i = up[i];
            }
            i
        }
        let mut out = open.clone();
        for (c, &(i, j)) in r.iter().enumerate() {
            out.push(edge(i, j));
            for (a, b) in next(i, j) {
                let to = r.binary_search_by_key(&(b, a), |&(i, j)| (j, i)).ok().map(|o| n + o).or_else(|| sides.iter().position(|s| rows.has(s, a, b)));
                if let Some(o) = to {
                    let (x, y) = (top(&mut up, n + c), top(&mut up, o));
                    up[x] = y;
                }
            }
        }
        let mut set_open = vec![false; n + r.len()];
        for (c, &o) in out.iter().enumerate() {
            let t = top(&mut up, c);
            set_open[t] |= o;
        }
        let cut: Vec<&Vec<u64>> = (0..n).filter(|&c| !open[c] && set_open[top(&mut up, c)]).map(|c| &sides[c]).collect();
        cut_off = cut.iter().map(|s| size(s)).sum();
        if cut_off > 0 {
            *last = Some(kind);
            // over the whole map it stays shut in while its own ground does, whatever is built outside, for there is always
            // land outside (`the_open_land_is_not_flooded`); among buildings alone one more can close the outside too
            if whole && ground.is_some() {
                seen = cut.iter().filter_map(|s| rows.bounds(s)).fold(around((ri0, ri1, rj0, rj1)), |a, b| join(a, around(b)));
            }
        } else {
            done.push(same(false));
        }
        cut_off > 0
    });
    // (a search ended by one it could not tell for shut nothing in)
    let walled = found && cut_off > 0;
    SCRATCH.set(scratch);
    // the squares read, in elmos, a square beyond each side: a building is laid on the squares its edges round to
    let (i0, i1, j0, j1) = seen;
    let read = if i0 > i1 {
        Rect2 { x0: f32::MAX, x1: f32::MIN, z0: f32::MAX, z1: f32::MIN }
    } else {
        let at = |g: i32, k: usize| (g + k as i32) as f32 * 8.0;
        Rect2 { x0: at(gx0, i0) - 8.0, x1: at(gx0, i1) + 8.0, z0: at(gz0, j0) - 8.0, z1: at(gz0, j1) + 8.0 }
    };
    (walled, Some(WallRead { win: chain, wf, read, shut: cut_off }), unsure)
}

/// Ground a builder can't walk out of (`shut_in`)
#[derive(Clone, Debug, PartialEq)]
pub struct Pen {
    /// the move type shut in
    pub pt: i32,
    /// where its middle can stand in there (heightmap squares), sorted
    pub squares: Vec<(i32, i32)>,
    /// the buildings, by their place among those asked, each of which taken away alone lets it out
    pub doors: Vec<usize>,
}

impl Pen {
    /// Whether `p` lies in the pen. One square off counts: a builder is pushed about within its own square
    pub fn holds(&self, p: Vec3) -> bool {
        let (x, z) = ((p.x / 8.0).floor() as i32, (p.z / 8.0).floor() as i32);
        (-1..=1).any(|i| (-1..=1).any(|j| self.squares.binary_search(&(x + i, z + j)).is_ok()))
    }

    /// Whether a builder in there comes within `reach` of `to`
    pub fn reaches(&self, to: Vec3, reach: f32) -> bool {
        self.squares.iter().any(|&(x, z)| Vec3::new(x as f32 * 8.0 + 4.0, 0.0, z as f32 * 8.0 + 4.0).d2(&to) <= reach)
    }
}

/// Whether the walker `k` standing at `at` is shut in by the buildings `blocks` and the ground, and what lets it out. None
/// when it walks out: it gets `LAND_SQUARES` from where it stands, the bound of every pocket looked for here. Asked of a
/// late builder with no way to its site: the site may be open and the builder the one shut in. On Angel Crossing
/// (2026-12-24) our Commander stood behind its own Wind Turbine from 10:06 to 28:32, and each site it was sent to was
/// barred to every builder of its kind
pub fn shut_in(ground: &Ground, k: Walker, at: Vec3, blocks: &[Block]) -> Option<Pen> {
    let stands = ground.stander(k.pt)?;
    let w = k.w.max(1);
    let half = LAND_SQUARES + w;
    let n = 2 * half + 1;
    // the grid's first square, the builder's own in the middle
    let (gx, gz) = ((at.x / 8.0).floor() as i32 - half, (at.z / 8.0).floor() as i32 - half);
    let win = Rect2 { x0: gx as f32 * 8.0, x1: (gx + n) as f32 * 8.0, z0: gz as f32 * 8.0, z1: (gz + n) as f32 * 8.0 };
    let near: Vec<usize> = (0..blocks.len()).filter(|&i| blocks[i].overlaps(&win)).collect();
    // how many buildings block each square
    let mut full = vec![0u8; (n * n) as usize];
    let stamp = |full: &mut [u8], b: &Block, up: bool| {
        let (bx, bz) = ((b.x0 / 8.0).round() as i32, (b.z0 / 8.0).round() as i32);
        for z in bz.max(gz)..((b.z1 / 8.0).round() as i32).min(gz + n) {
            for x in bx.max(gx)..((b.x1 / 8.0).round() as i32).min(gx + n) {
                if b.shape.blocks((x - bx) as usize, (z - bz) as usize) {
                    let c = &mut full[((z - gz) * n + x - gx) as usize];
                    *c = if up { *c + 1 } else { *c - 1 };
                }
            }
        }
    };
    for &i in &near {
        stamp(&mut full, &blocks[i], true);
    }
    // its middle on square (x, z) of the grid: its footprint clear of buildings, and ground it stands on
    let fits = |full: &[u8], x: i32, z: i32| {
        let (x0, z0) = (x - w / 2, z - w / 2);
        x0 >= 0
            && z0 >= 0
            && x0 + w <= n
            && z0 + w <= n
            && stands(gx + x, gz + z)
            && (z0..z0 + w).all(|j| (x0..x0 + w).all(|i| full[(j * n + i) as usize] == 0))
    };
    // the ground it walks from `s`, none once it is out
    let flood = |full: &[u8], s: (i32, i32)| -> Option<Vec<(i32, i32)>> {
        let mut met = vec![false; (n * n) as usize];
        met[(s.1 * n + s.0) as usize] = true;
        let mut all = vec![s];
        let mut next = 0;
        while next < all.len() {
            let (x, z) = all[next];
            next += 1;
            if (x - half).abs() >= LAND_SQUARES || (z - half).abs() >= LAND_SQUARES {
                return None;
            }
            for (a, b) in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                if !met[(b * n + a) as usize] && fits(full, a, b) {
                    met[(b * n + a) as usize] = true;
                    all.push((a, b));
                }
            }
        }
        Some(all)
    };
    // where it stands, or the nearest square within its own width it fits on: one pressed against a building reads as
    // standing in its edge. One that fits nowhere there is not judged
    let s = (0..=w).find_map(|r| {
        let ring = (-r..=r).flat_map(|j| (-r..=r).map(move |i| (i, j))).filter(|(i, j)| i.abs().max(j.abs()) == r);
        ring.filter(|&(i, j)| fits(&full, half + i, half + j)).min_by_key(|&(i, j)| (i * i + j * j, i, j))
    })?;
    let s = (half + s.0, half + s.1);
    let pen = flood(&full, s)?;
    // a door is a building beside the pen: within the walker's width of a square of it
    let reach = w as f32 * 8.0;
    let (x0, x1) = pen.iter().fold((i32::MAX, i32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (z0, z1) = pen.iter().fold((i32::MAX, i32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    let e = |g: i32, v: i32| (g + v) as f32 * 8.0;
    let about = Rect2 { x0: e(gx, x0) - reach, x1: e(gx, x1 + 1) + reach, z0: e(gz, z0) - reach, z1: e(gz, z1 + 1) + reach };
    let mut doors = Vec::new();
    for &i in near.iter().filter(|&&i| blocks[i].overlaps(&about)) {
        stamp(&mut full, &blocks[i], false);
        if flood(&full, s).is_none() {
            doors.push(i);
        }
        stamp(&mut full, &blocks[i], true);
    }
    let mut squares: Vec<(i32, i32)> = pen.into_iter().map(|(x, z)| (gx + x, gz + z)).collect();
    squares.sort_unstable();
    Some(Pen { pt: k.pt, squares, doors })
}

/// Whether a building at `new` cuts off ground a walker `w` squares wide could stand on, among our buildings `blocks`:
/// in a window about it (its own half and two walker widths beyond), the squares a walker's footprint fits on that reach
/// the window's edge without it and no longer do with it. Ground already cut off before is not this building's doing.
/// The buildings alone, for the tests here: a site is asked with the ground too (`walls_read`)
pub fn walls_in(blocks: &[Block], new: Block, w: i32) -> bool {
    walls_any(blocks, new, &[w])
}

impl Brain {
    /// The grid point of `mex_place` before it is tested whether an extractor may stand there: the map, the
    /// footprint and `from` alone, so it is known before frame 0 for a builder whose place is (`pieces_ahead`)
    pub(crate) fn mex_stand(&self, g: &Game, s: &crate::brain::Spot, d: &crate::defs::Def, from: Vec3) -> Option<(f32, f32)> {
        let grid = |x: f32, z: f32| (snap(x, d.xsize), snap(z, d.zsize));
        s.patch.as_ref()?.near_edge((from.x, from.z), g.extractor_radius(), &grid)
    }

    /// Where an extractor stands on a spot, as a player stands it: the place nearest `from` that still takes the spot's
    /// whole patch (`metal::Patch::near_edge`), on the build grid and where the ground takes it (`can_build_at`); the patch's middle
    /// otherwise.
    /// One answer per grid point of a patch's edge, so `can_build_at` asks at most a patch's rim, kept by its cache.
    /// Off the ground a kept lab site holds (its body and door lane, `lab_sites`), as any building is (`site_ground`): the
    /// lab is searched off the patch's middle, and the edge nearest the commander lay under the Vehicle Plant's site at
    /// (1360,2720), so the order kept the lab and dropped the commander's nearest and most valued extractor (1328,2752),
    /// the commander walking 1,000 elmos to another (sim gateR, 0:12-1:12). A player stands it on the patch's free side:
    /// the same-map winner's at (1328,2752) beside the plant at (1344,2672) (2026-11-23_20-29-12-133, 1:17)
    pub(crate) fn mex_place(&self, g: &Game, s: &crate::brain::Spot, d: &crate::defs::Def, from: Vec3) -> Vec3 {
        match self.mex_stand(g, s, d, from) {
            Some((x, z)) if (x - s.pos.x).abs() + (z - s.pos.z).abs() > 0.0 => {
                let at = Vec3::new(x, g.elevation(x, z), z);
                let b = body(d, at, 0);
                let held = self.lab_sites.borrow().iter().any(|e| {
                    self.def(e.0).is_some_and(|ld| body(ld, e.2, e.3).overlaps(&b) || lane(ld, e.2, e.3).overlaps(&b))
                });
                if !held && g.can_build_at(d.id, at, 0) { at } else { s.pos }
            }
            _ => s.pos,
        }
    }
}

/// How much of a building's edge touches the buildings standing, elmos (`touching`)
fn edge_shared(blocks: &[Block], r: &Rect2) -> f32 {
    blocks
        .iter()
        .map(|b| {
            let along_x = r.x1.min(b.x1) - r.x0.max(b.x0);
            let along_z = r.z1.min(b.z1) - r.z0.max(b.z0);
            if (r.x0 == b.x1 || r.x1 == b.x0) && along_z > 0.0 {
                along_z
            } else if (r.z0 == b.z1 || r.z1 == b.z0) && along_x > 0.0 {
                along_x
            } else {
                0.0
            }
        })
        .sum()
}

/// The sites within `reach` of `at` that stand edge to edge with a building there, the one that touches most first and of
/// equals the nearest: beside each building, on each side, in line with either of its corners. A row or a block grows so,
/// as players' do (the human players of the owner's Pinewood Derby game, 2026-12-24: up to 97% of the buildings touching)
fn touching(blocks: &[Block], size: (i32, i32), at: Vec3, reach: f32) -> Vec<Vec3> {
    let (w, h) = (size.0 as f32 * 4.0, size.1 as f32 * 4.0);
    let mut v: Vec<(f32, f32, Vec3)> = blocks
        .iter()
        .flat_map(|b| {
            [
                (b.x0 - w, b.z0 + h),
                (b.x0 - w, b.z1 - h),
                (b.x1 + w, b.z0 + h),
                (b.x1 + w, b.z1 - h),
                (b.x0 + w, b.z0 - h),
                (b.x1 - w, b.z0 - h),
                (b.x0 + w, b.z1 + h),
                (b.x1 - w, b.z1 + h),
            ]
        })
        .map(|(x, z)| Vec3::new(snap(x, size.0), at.y, snap(z, size.1)))
        .filter(|p| p.d2(&at) <= reach)
        .filter_map(|p| {
            let r = Rect2 { x0: p.x - w, x1: p.x + w, z0: p.z - h, z1: p.z + h };
            let shared = edge_shared(blocks, &r);
            (shared > 0.0 && !blocks.iter().any(|b| b.overlaps(&r))).then(|| (shared, p.d2(&at), p))
        })
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)).then(a.2.x.total_cmp(&b.2.x)).then(a.2.z.total_cmp(&b.2.z)));
    v.dedup_by(|a, b| a.2.x == b.2.x && a.2.z == b.2.z);
    v.into_iter().map(|e| e.2).collect()
}

/// A centre on the engine's build grid for a footprint `size` squares across (Recoil `CGameHelper::Pos2BuildPos`): on a
/// square's middle when `size & 2`, else on a square's corner, two squares apart
pub(crate) fn snap(v: f32, size: i32) -> f32 {
    let sq = 8.0;
    if size & 2 != 0 {
        (v / (sq * 2.0)).floor() * sq * 2.0 + sq
    } else {
        ((v + sq) / (sq * 2.0)).floor() * sq * 2.0
    }
}

/// Where a building of ours stands, from the place the engine answers for it. An AI is told a unit's middle (Recoil
/// `CUnit::GetErrorPos`: `midPos`), and a model's middle need not be over its base: a Cortex Metal Extractor on
/// (1168,3472) answers (1168.01,3472.01), an Armada one its base to the bit (runs/mexmid, 38 extractors). The base was
/// put on the build grid when it was placed (`snap`), so the grid gives it back, as long as the middle lies within half
/// a grid step of it. The game's `cmd_mex_denier` takes an upgrade only on the old extractor's base, to the bit: in the
/// owner's game as Cortex 39 of 43 Advanced Metal Extractor orders over a standing extractor were never held
pub(crate) fn base_of(mid: Vec3, xsize: i32, zsize: i32) -> Vec3 {
    Vec3 { x: snap(mid.x, xsize), y: mid.y, z: snap(mid.z, zsize) }
}

/// The engine's facings: 0 south (+z), 1 east (+x), 2 north, 3 west.
fn dir(facing: i32) -> (f32, f32) {
    match facing.rem_euclid(4) {
        0 => (0.0, 1.0),
        1 => (1.0, 0.0),
        2 => (0.0, -1.0),
        _ => (-1.0, 0.0),
    }
}

/// Of the stands `pts`, the nearest to `from` that takes the building (`takes`) and shuts no ground in (`walls`). The
/// nearest free one alone was ordered, never asked about walls: three Tidal Generators of v1a109's T3, at (4312,1848),
/// (4664,2408) and (4616,2280), each shut water or shore in that the wall test saw at the order
pub fn nearest_clear(pts: &[Vec3], from: Vec3, takes: impl Fn(Vec3) -> bool, walls: impl Fn(Vec3) -> bool) -> Option<Vec3> {
    let mut near: Vec<Vec3> = pts.to_vec();
    near.sort_by(|a, b| a.d2(&from).total_cmp(&b.d2(&from)));
    near.into_iter().find(|&p| takes(p) && !walls(p))
}

/// Where a kind's last ring walk (`Brain::site_in`) found its site, and the ground it walked: what was freed, the claims,
/// the held lab sites and our builders then
pub struct RingFrom {
    pub freed: u64,
    pub at: Vec3,
    pub gap: f32,
    pub radius: f32,
    pub claims: Vec<(i32, Vec3)>,
    pub labs: Vec<(i32, Vec3)>,
    pub builders: Vec<(i32, i32, Vec3)>,
    pub walkers: Vec<Walker>,
    /// the sites the walk refused for walls alone: a pocket opens only by ground freed, anywhere in its ring
    pub walled: Vec<(f32, f32)>,
    pub ring: i32,
}

/// The ground a site is tested against (`Brain::site_ground`)
pub struct SiteGround {
    pub lanes: Vec<Rect2>,
    pub groups: Vec<usize>,
    pub grounds: Grounds,
    pub walkers: Vec<Walker>,
    pub walker: i32,
    /// whether each wall met so far runs into the land (`joins_by_land`), asked once a site search
    pub lands: std::cell::RefCell<std::collections::BTreeMap<usize, bool>>,
}

/// What `Brain::site_ground` reads that can change inside a frame: our base, the claims and the lab planned (`gens`), the lab sites kept
/// and how the labs face. Of the building asked for only two things count: which lab it is (its units walk there too), and whether it is
/// an extractor (it may stand on a metal spot)
pub fn ground_key(gens: (u64, u64, i32), sites: &[(i32, f32, Vec3, i32, String, i32)], faces: &[(Vec3, i32)], d: &Def) -> super::GroundKey {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (def, at, face) in sites.iter().map(|e| (e.0, e.2, e.3)).chain(faces.iter().map(|e| (-1, e.0, e.1))) {
        (def, at.x.to_bits(), at.z.to_bits(), face).hash(&mut h);
    }
    (gens, h.finish(), if d.factory { d.id } else { -1 }, d.is_mex())
}

/// The ground our buildings take (`Brain::own_bodies`): what stands first, ours and our allies', then what is only
/// planned (held lab sites and claims), each part with the key `walls_kept` keeps its answers under
pub struct Grounds {
    pub blocks: Vec<Block>,
    /// how many of `blocks` stand
    pub stand: usize,
    pub key: u64,
    pub stand_key: u64,
}

impl Grounds {
    /// `blocks`, of which the first `stand` stand and the rest are planned
    pub fn new(blocks: Vec<Block>, stand: usize) -> Grounds {
        let (key, stand_key) = (Brain::grounds_key(&blocks), Brain::grounds_key(&blocks[..stand]));
        Grounds { blocks, stand, key, stand_key }
    }

    /// Whether anything only planned lies in `reach`: with none there, what stands alone gives the same answer
    pub fn planned_in(&self, reach: &Rect2) -> bool {
        self.blocks[self.stand..].iter().any(|b| b.overlaps(reach))
    }
}

/// The building of def `d` at `pos` in `facing` as the wall tests take it (`Block`)
pub fn block(g: &Game, d: &Def, pos: Vec3, facing: i32) -> Block {
    Block { rect: body(d, pos, facing), shape: g.shape(d.id, facing) }
}

/// The ground a building of def `d` covers at `pos` in `facing`: its footprint (8 elmos a square), x and z
/// sizes traded in an odd facing.
pub fn body(d: &Def, pos: Vec3, facing: i32) -> Rect2 {
    let (w, h) = if facing.rem_euclid(2) == 1 {
        (d.zsize, d.xsize)
    } else {
        (d.xsize, d.zsize)
    };
    // a standing building answers its model's middle, up to 3 elmos off its base: the plant of runs/v1a93 read as blocked by
    // a Guard clear of its door, and no neighbour's edge would meet its own (`touching`). A site asked for is on the grid
    let pos = base_of(pos, w, h);
    let (w, h) = (w as f32 * 4.0, h as f32 * 4.0);
    Rect2 {
        x0: pos.x - w,
        x1: pos.x + w,
        z0: pos.z - h,
        z1: pos.z + h,
    }
}

/// The ground in front of a lab's door that its units roll out over: the lab's width across, and its own depth out -
/// the lab is larger than anything it makes, so one lab-depth clears the largest of them past the door before it turns.
pub fn lane(d: &Def, pos: Vec3, facing: i32) -> Rect2 {
    let b = body(d, pos, facing);
    let (dx, dz) = dir(facing);
    let depth = if dx != 0.0 { b.x1 - b.x0 } else { b.z1 - b.z0 };
    // from the body's own middle, which is on the build grid where `pos` may be the model's (`body`)
    let pos = Vec3::new((b.x0 + b.x1) / 2.0, pos.y, (b.z0 + b.z1) / 2.0);
    let (near, far) = (
        pos.add(&Vec3::new(dx, 0.0, dz).scale(depth / 2.0)),
        pos.add(&Vec3::new(dx, 0.0, dz).scale(depth * 1.5)),
    );
    if dx != 0.0 {
        Rect2 {
            x0: near.x.min(far.x),
            x1: near.x.max(far.x),
            z0: b.z0,
            z1: b.z1,
        }
    } else {
        Rect2 {
            x0: b.x0,
            x1: b.x1,
            z0: near.z.min(far.z),
            z1: near.z.max(far.z),
        }
    }
}

/// Every building that stands on our side, ours and our allies', as (def, place, facing): what a lab's door has to reckon
/// with. `face` gives the facing of a lab of ours; an ally's was read as it appeared (`World::ally_face`). A building that
/// is no lab faces 0. Our own alone were counted, so in the owner's Angel Crossing game (2026-12-24) an Advanced Vehicle
/// Plant was turned towards an ally's Solar Collector, and two allies' Guards then went up in its doorway (from 10:28)
pub fn standing<'a>(
    world: &crate::world::World,
    def: impl Fn(i32) -> Option<&'a Def>,
    face: impl Fn(i32) -> i32,
) -> Vec<(&'a Def, Vec3, i32)> {
    let ours = world
        .own
        .values()
        .filter_map(|o| def(o.def).filter(|d| !d.mobile).map(|d| (d, o.pos, if d.factory { face(o.id) } else { 0 })));
    let allies = world
        .ally_bld
        .iter()
        .filter_map(|(id, &(k, at))| def(k).map(|d| (d, at, world.ally_face.get(id).copied().unwrap_or(0))));
    ours.chain(allies).collect()
}

/// The door lanes of the labs among `stand` (`standing`): ground nothing is built on
pub fn door_lanes(stand: &[(&Def, Vec3, i32)]) -> Vec<Rect2> {
    stand.iter().filter(|(d, ..)| d.factory).map(|(d, at, f)| lane(d, *at, *f)).collect()
}

/// Whether what lab `d` makes leaves by its door: something it makes goes over the ground or the water. What an Aircraft
/// Plant makes flies off, so a building before it is in nobody's way (practice game arm_n68_0, f=18690: an Aircraft Plant
/// was told as blocked)
pub fn has_door<'a>(d: &Def, def: impl Fn(i32) -> Option<&'a Def>) -> bool {
    d.factory && d.options.iter().filter_map(|&o| def(o)).any(|u| u.mobile && !u.flies)
}

/// How many buildings of `stand` (`standing`) are in the way of a lab whose door opens on lane `l`
pub fn in_door(stand: &[(&Def, Vec3, i32)], l: &Rect2) -> usize {
    stand.iter().filter(|(d, at, f)| body(d, *at, *f).overlaps(l)).count()
}

/// Whether a lab's units get out to fight from its site: its ground leads to their base (`site`), or our own start's doesn't
/// either (an island), where no site is better. v1a228: T0's Vehicle Plant went up in the crater at (2880,960) at 38:45 and made 453
/// fighters, 39,307 metal, none of whom came farther than 514 from its middle, while calls and attacks counted on them
fn leads_out(site: bool, home: impl FnOnce() -> bool) -> bool {
    site || !home()
}

/// How good a lab's facing is, least first: a door its units can climb out of (`step` over `max`, what the least climbing of
/// them takes: `build::Sites::door_slope`), then the squares in the way before it, then the walk to their base. A step comes
/// before all else: past a building in the way units still squeeze or it is taken down, a step stays as long as the plant.
/// v1a200 T1's Vehicle Plant at (7600,2720) faced north onto a step of 0.161, which its cars and tanks (0.109) never took;
/// facing south it was 0.075 and west 0.016. A place steep on all four sides is still taken, so a side never goes without.
/// `shut`: a metal spot lies in the doorway (`metal_in_door`), which stays as long as the plant too - an extractor stands on
/// its metal or nowhere, and is never taken down - or the map ends there (`edge_shuts`)
fn door_key(step: Option<f32>, max: f32, shut: bool, blocked: usize, path: f32) -> (bool, usize, f32) {
    (shut || step.is_some_and(|s| s > max), blocked, path)
}

/// Whether the map's edge shuts a door that opens on lane `l` in `facing`: less of the lane lies on the map (`map`, its size) than
/// the widest unit the lab makes is wide (`wide`). v1a221 T3's Advanced Bot Lab at (728,136) faced north, 64 from the edge, and
/// the Telchine takes 72: eight of them (4,800 metal) stood in that strip from 16:00 on, and the army guarded them
fn edge_shuts(l: &Rect2, facing: i32, map: (f32, f32), wide: f32) -> bool {
    let on = if dir(facing).0 != 0.0 { l.x1.min(map.0) - l.x0.max(0.0) } else { l.z1.min(map.1) - l.z0.max(0.0) };
    on < wide
}

/// Whether an extractor on one of `spots` (`Brain::spot_grounds`), standing or still to come, is in the way of a door that
/// opens on lane `l`. Only what stood was counted, and the first lab goes up before the first extractors: v1a215 T3's Bot
/// Lab at (1888,3200) was faced east at 0:00, the extractor on (1984,3200) went up in its door at 0:41, and all 26 bots it
/// made, 12 of them constructors, stood in its yard until that extractor fell at 37:07
fn metal_in_door(spots: &[Rect2], l: &Rect2) -> bool {
    spots.iter().any(|s| s.overlaps(l))
}

impl Brain {
    /// The ground units a lab makes that climb the least: the slope they can take, and their move type.
    fn lab_ground(&self, lab: &Def) -> Option<(f32, i32)> {
        lab.options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|u| u.mobile && !u.flies && u.path_type >= 0)
            .map(|u| (u.max_slope, u.path_type))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The engine's slope squares (16 elmos, 1 - the ground normal's height, as a move type's max slope) in `r` steeper
    /// than `max`.
    fn steep(&self, r: &Rect2, max: f32) -> usize {
        const SQ: f32 = 16.0; // the slope map's square: two heightmap squares of 8 elmos
        if self.slope_w == 0 {
            return 0;
        }
        let rows = self.slope.len() / self.slope_w;
        let (i0, i1) = (
            (r.x0 / SQ).floor().max(0.0) as usize,
            ((r.x1 / SQ).ceil() as usize).min(self.slope_w),
        );
        let (j0, j1) = (
            (r.z0 / SQ).floor().max(0.0) as usize,
            ((r.z1 / SQ).ceil() as usize).min(rows),
        );
        (j0..j1)
            .flat_map(|j| (i0..i1).map(move |i| (i, j)))
            .filter(|&(i, j)| self.slope[j * self.slope_w + i] > max)
            .count()
    }

    /// The door lanes of our labs and our allies', at the facing each was built with: nothing of ours is built there.
    fn lanes(&self, g: &Game) -> Vec<Rect2> {
        door_lanes(&standing(&self.world, |k| self.def(k), |u| g.unit_facing(u)))
    }

    /// Lets go the kept lab sites a building on `on` takes the ground or the door lane of: they are no site any more
    pub fn drop_lab_sites(&self, on: &Rect2) {
        self.lab_sites.borrow_mut().retain(|e| {
            self.def(e.0).is_none_or(|ld| !body(ld, e.2, e.3).overlaps(on) && !lane(ld, e.2, e.3).overlaps(on))
        });
    }

    /// A site for a building that is not a lab: the nearest the ground takes, kept off every lab's door lane, every builder's
    /// own ground and every lab site's ground. One that falls in a lane is searched again from just outside each side of that lane, and the nearest to `at` that is clear is taken.
    /// The closest build site (`Game::find_build_site`, worked out by us), searched once a frame per query (see `site_cache`) and timed (`[ANV-TIME] jobs:
    /// site=`)
    pub fn build_site(
        &self,
        g: &Game,
        def: i32,
        at: Vec3,
        radius: f32,
        facing: i32,
    ) -> Option<Vec3> {
        // The engine walks its squares nearest out and takes the first that passes (Recoil `CGameHelper::ClosestBuildPos`:
        // offsets sorted by distance, up to the radius), so one search answers every radius: a site found at distance d is
        // the answer to any radius from d up and none below it, and none found within R is none for any radius up to R.
        // Keyed by the radius too, the energy picks searched again at each pick (their radius is the builder's walk in the
        // time the job leaves, which moves with the economy): rs275 replayed, 19:00: `Map_findClosestBuildSite@other`
        // 2,066 searches a game minute, 5 of them for an answer already had
        // no site lies past the map's farthest corner from here: a search that reached it answers every larger radius, and
        // its reach is kept as unbounded. Kept at its own radius, each pick's growing walk was a new radius and a map-wide
        // search again for the none it had (gate12 replayed: Geothermal from (1377,3694) at r=47,835, then 49,784, 14.5 ms
        // each). The engine is still asked at the radius given, as the game asks
        let (mw, mh) = g.map_size();
        let far = (at.x.max(mw - at.x).powi(2) + at.z.max(mh - at.z).powi(2)).sqrt();
        let reach = |r: f32| if r >= far { f32::INFINITY } else { r };
        let key = (def, at.x as i32, at.z as i32, facing);
        let within = |rr: f32, p: Option<Vec3>| -> Option<Option<Vec3>> {
            match p {
                Some(q) => Some(Some(q).filter(|q| q.d2(&at) <= radius)),
                None if radius <= rr => Some(None),
                None => None,
            }
        };
        if let Some(v) = self
            .kept(&self.site_cache, &key).and_then(|(rr, p)| within(rr, p)) {
                return v;
        }
        // none anywhere on the map, found from another point (`site_none`); for a kind that stands only on a vent, also a
        // none for a vent kind no larger: every vent site is a vent with its ground clear, and a body that covers the
        // smaller one's covers that ground too. vs105 f=29821: the first Advanced Constructor searched the map for the
        // Advanced Geothermal and the Geothermal-powered Metal Maker (radius 6,690 and 8,026) 135 frames after a
        // Constructor found no site for a Geothermal anywhere
        {
            let none = self.site_none.borrow();
            if none.contains(&(def, facing)) {
                return None;
            }
            if let Some(d) = self.def(def).filter(|d| d.need_geo) {
                let under = none.iter().any(|&(k, fc)| {
                    fc == facing
                        && self.def(k).is_some_and(|kd| kd.need_geo && kd.xsize <= d.xsize && kd.zsize <= d.zsize)
                });
                if under {
                    return None;
                }
            }
        }
        // a site kept from an earlier pass, nothing gone since: none stays none (an added blocker frees no square), a site
        // stands if the ground still takes it - the search at the site itself takes it first, being the nearest. One kept
        // beyond the radius is none without asking: taken since, the nearest that passes lies farther still
        let kept = self
            .site_keep
            .borrow()
            .get(&key)
            .and_then(|&(_, rr, p)| within(rr, p).map(|v| (rr, p, v)));
        // a site search, counted as the pick's (`may_miss`): refused, the pick goes on next frame and nothing is kept
        // the search it takes: none for a site kept as none or beyond the radius, the check at a kept site, else the
        // search
        // (the check at a kept site known to have failed leaves the search: counted too, it was 11 of a frame's 12 searches
        // uncounted, 37 ms, rs275 replayed f=23881)
        let sp = self.spacing(def);
        let asks = match kept {
            Some((_, _, None)) => false,
            Some((_, _, Some(q))) => {
                !g.site_known(def, q, 0.0, sp, facing)
                    || (g.find_build_site(def, q, 0.0, sp, facing).is_none() && !g.site_known(def, at, radius, sp, facing))
            }
            None => !g.site_known(def, at, radius, sp, facing),
        };
        if asks && !self.may_miss(super::BUILD) {
            return None;
        }
        let t = std::time::Instant::now();
        let search = || g.find_build_site(def, at, radius, sp, facing);
        let (rr, p, what) = match kept {
            // none kept stays none to its radius; one kept beyond this radius is known only to be none within it
            Some((rr, kp, None)) => if kp.is_some() { (radius, None, "site.keep") } else { (rr, None, "site.keep") },
            // the search's answer at the kept site is a site it passes there, snapped to the build grid a square or two off (808
            // asked, 792 given; rs275 replayed f=23881): kept as the site. Held to the exact place, every such check failed
            // and searched again
            Some((rr, _, Some(q))) => match g.find_build_site(def, q, 0.0, sp, facing) {
                Some(r) => {
                    if r.x != q.x || r.z != q.z {
                        self.site_keep.borrow_mut().insert(key, (self.epoch, rr, Some(r)));
                    }
                    (rr, Some(r), "site.keep")
                }
                None => (reach(radius), search(), "site"),
            },
            None => (reach(radius), search(), "site"),
        };
        // not read yet (`Game::wait_for`): no site is known, and none is kept
        if self.budget.cut() {
            return None;
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        let mut m = self.job_ms.borrow_mut();
        let e = m.entry(what).or_insert((0.0, 0));
        e.0 += ms;
        e.1 += 1;
        drop(m);
        self.asked(what, ms);
        if what == "site" {
            self.site_keep.borrow_mut().insert(key, (self.epoch, rr, p));
            if p.is_none() && rr.is_infinite() {
                self.site_none.borrow_mut().insert((def, facing));
            }
        }
        // a site the search gives is its own answer from there at any radius (the nearest square that passes, at distance
        // 0): kept so, the next job's search from the site of the one before tests the site only. Searched
        // there in full, 304 of gate07's 3,969 searches gave the site just checked (a radius-0 check that passed, then a
        // search from the same point, `prevSITE_rGrew_same`)
        if let Some(q) = p {
            self.site_keep.borrow_mut().entry((def, q.x as i32, q.z as i32, facing)).or_insert((self.epoch, 0.0, Some(q)));
        }
        self.site_cache.put(key, (rr, p));
        within(rr, p).flatten()
    }

    /// The ground our standing buildings and frames cover, a factory turned as it stands, and the ground each lab's site
    /// holds for it (`lab_sites`): the lab goes up there later, and a building set beside it meanwhile closes a pocket with
    /// it (sim self130: the Advanced Bot Lab's site (1512,3800) held from 3:19, a Radar at (1360,3920) at 11:47 passed
    /// against the buildings standing, and the lab at 13:09 shut 3 squares between them and the Solars). Our allies'
    /// buildings too: a walker of ours is shut in by them as by ours (the owner's Angel Crossing game, 2026-12-24: builders
    /// #18011 at 9:40 and #31657 at 12:54 had no way out past an ally's)
    pub fn own_bodies(&self, g: &Game) -> Grounds {
        let mut v: Vec<Block> = self
            .world
            .own
            .values()
            .filter_map(|o| {
                self.def(o.def)
                    .filter(|u| !u.mobile)
                    .map(|u| block(g, u, o.pos, if u.factory { g.unit_facing(o.id) } else { 0 }))
            })
            .collect();
        v.extend(self.ally_bodies(g));
        let stand = v.len();
        v.extend(self.lab_sites.borrow().iter().filter_map(|e| self.def(e.0).map(|ld| block(g, ld, e.2, e.3))));
        // and the buildings other builders are on their way to put up (`claims`): each site tested against what stood
        // alone, two closed a ring between them (vs98 21:00: a Construction Turret at (1656,3912) and its neighbours,
        // 8 pockets from 1)
        // A lab claimed is one body, at the facing its site was chosen with: the kept site above already holds it, and a
        // lab claimed elsewhere faces as `lab_facing` kept it. Added again at facing 0, the Advanced Bot Lab walked to by
        // its builder stood twice in the ground, and its own ghost with a Construction Turret beside it read as a wall: the
        // site was dropped and the lab ordered again elsewhere, read as a second lab (the gate's game in memory, gate_ch13:
        // `build armalab at (1928,2696)` f=25069, a turret at (1832,2696) f=25650, the site dropped, the lab at (2088,2472)
        // f=26893; the `duplab` stop at 14:56)
        v.extend(self.claims.iter().filter_map(|c| {
            let u = self.def(c.0).filter(|u| !u.mobile)?;
            if !u.factory {
                return Some(block(g, u, c.1, 0));
            }
            if self.lab_sites.borrow().iter().any(|e| e.0 == c.0 && e.2.d2(&c.1) < 1.0) {
                return None;
            }
            let face = self.lab_facing.borrow().iter().find(|e| e.0.d2(&c.1) < 1.0).map_or(0, |e| e.1);
            Some(block(g, u, c.1, face))
        }));
        Grounds::new(v, stand)
    }

    /// The ground builder `u` is shut in on, if it is (`shut_in`), and the building of ours to take away to let it out: of
    /// those that do alone, the one that costs least to put up again, if that is less than the builder is worth. The metal
    /// comes back with the reclaim (`unitEfficiency` 1), so its price is its energy and the work. A lab is never taken
    /// here, whatever it holds: whether one is eaten is the labs' own decision (`eat`). An ally's building is let be
    pub fn pen_of(&self, g: &Game, eco: &super::econ::Eco, u: i32) -> Option<(Pen, Option<i32>)> {
        let o = self.world.own.get(&u)?;
        let d = self.def(o.def)?;
        let ground = self.ground.get()?;
        // what stands, not what is planned (`own_bodies` holds both): a plan shuts nobody in
        let (mut ids, mut blocks): (Vec<i32>, Vec<Block>) = self
            .world
            .own
            .values()
            .filter_map(|x| {
                let b = self.def(x.def).filter(|b| !b.mobile)?;
                Some((x.id, block(g, b, x.pos, if b.factory { g.unit_facing(x.id) } else { 0 })))
            })
            .unzip();
        blocks.extend(self.ally_bodies(g));
        ids.resize(blocks.len(), -1);
        let k = Walker { w: d.xsize.max(d.zsize).max(d.move_xsize), pt: ground.canon(d.path_type) };
        let pen = shut_in(ground, k, o.pos, &blocks)?;
        let door = pen
            .doors
            .iter()
            .filter_map(|&i| {
                let x = self.world.own.get(&ids[i])?;
                let b = self.def(x.def).filter(|b| !b.factory)?;
                Some((b.cost_e * eco.p_e + self.work_price(b, d, eco), x.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .filter(|&(lost, _)| lost < self.priced(d, eco))
            .map(|(_, id)| id);
        Some((pen, door))
    }

    /// What builder `d`'s time to put `b` up again is worth: the builder's own price, over the work that made it
    fn work_price(&self, b: &crate::defs::Def, d: &crate::defs::Def, eco: &super::econ::Eco) -> f32 {
        if d.build_time > 0.0 { self.priced(d, eco) * b.build_time / d.build_time } else { 0.0 }
    }

    /// The ground the buildings claimed (`claims`) take, as a key: what each is and where, not who builds it (a builder
    /// swapped on a claim moves no ground). Bounded by the builders: one claim each
    pub fn claims_ground(&self) -> u64 {
        self.claims.iter().fold(0u64, |h, c| {
            h.wrapping_mul(1_000_003) ^ (c.0 as u32 as u64) << 32 ^ c.1.x.to_bits() as u64 ^ (c.1.z.to_bits() as u64).rotate_left(16)
        })
    }

    /// Our allies' buildings, as the wall tests take them (`own_bodies`)
    pub fn ally_bodies<'a>(&'a self, g: &'a Game) -> impl Iterator<Item = Block> + 'a {
        self.world.ally_bld.iter().filter_map(move |(id, &(def, at))| {
            self.def(def).filter(|d| !d.mobile).map(|d| block(g, d, at, self.world.ally_face.get(id).copied().unwrap_or(0)))
        })
    }

    /// Every kind of walker that has to get about our base, with those a lab `def` would make: the units our labs make and
    /// our own builders (`walker_widths`), each by its width and what ground it can stand on. A lab on its way counts as
    /// one that stands (held sites, claims, the kind planned next): its units will walk among what is built before it.
    /// v1a104's Wind Turbine at (776,328) was sited for 6-wide walkers alone (f=4997), the lab ordered at f=5222 makes
    /// ones 3 and 4 wide, and the turbine shut those in as it landed
    pub fn walkers(&self, def: Option<i32>) -> Vec<Walker> {
        let own = || self.world.own.values().filter_map(|o| self.def(o.def));
        let ground = self.ground.get();
        let coming: Vec<i32> = self
            .lab_sites
            .borrow()
            .iter()
            .map(|e| e.0)
            .chain(self.claims.iter().map(|c| c.0))
            .chain(self.lab_kind.get().map(|k| k.0))
            .chain(def)
            .collect();
        let mut v: Vec<Walker> = own()
            .filter(|d| d.factory)
            .chain(coming.iter().filter_map(|&d| self.def(d)).filter(|d| d.factory))
            .flat_map(|l| l.options.iter())
            .filter_map(|&o| self.def(o))
            .chain(own().filter(|d| d.builder))
            .filter(|d| d.mobile && !d.flies)
            .map(|d| (d.xsize.max(d.zsize).max(d.move_xsize), ground.map_or(-1, |gr| gr.canon(d.path_type))))
            .filter(|&(w, _)| w > 0)
            .map(|(w, pt)| Walker::with_room(w, pt))
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Whether the building `b` can shut ground in at all: it joins two buildings of one wall (`may_wall`), or stands by a
    /// cliff that can be the ring's other side (`by_cliff`), or joins two walls that both end at the land
    /// (`joins_by_land`). The full test is asked only then
    pub fn may_shut(&self, sg: &SiteGround, b: &Block) -> bool {
        let blocks = &sg.grounds.blocks;
        may_wall(blocks, &sg.groups, *b, sg.walker)
            || self.ground.get().is_some_and(|gr| {
                by_cliff(gr, b.rect, &sg.walkers, sg.walker)
                    || joins_by_land(blocks, &sg.groups, b.rect, sg.walker, |k| {
                        *sg.lands.borrow_mut().entry(k).or_insert_with(|| {
                            blocks.iter().zip(&sg.groups).any(|(r, &i)| i == k && by_cliff(gr, r.rect, &sg.walkers, sg.walker))
                        })
                    })
            })
    }

    /// Whether the quick test (`may_shut`) lets the full one be asked for `new` among `stand`, for the log of a building that
    /// walled ground in: false says the quick test missed it, true that the ground changed after its site was chosen
    pub fn quick_sees(&self, stand: &[Block], new: &Block, walkers: Vec<Walker>) -> bool {
        let walker = walkers.last().map_or(0, |k| k.w);
        let groups = wall_groups(stand, walker);
        let grounds = Grounds::new(stand.to_vec(), stand.len());
        self.may_shut(&SiteGround { lanes: Vec::new(), groups, grounds, walkers, walker, lands: Default::default() }, new)
    }

    /// Whether `new` shuts ground in among `gr`: among all of it, or among what stands alone. A pocket is laid to the
    /// building that closes it, so one a planned neighbour had already closed was nobody's: the Wind Turbine at (262,4936)
    /// passed beside a claim that was never built, and shut the ground in by itself (v1a105 f=46563, landed 47302; four of
    /// the 27 walled-in buildings of v1a97-v1a105 passed so). Asked twice only where a plan lies in the first answer's reach
    pub fn shuts(&self, gr: &Grounds, new: Block, walkers: &[Walker]) -> bool {
        self.shuts_as(gr, new, walkers, false)
    }

    /// `shuts` for a site a search tries, with others to take instead (`walls_near`)
    fn shuts_site(&self, gr: &Grounds, new: Block, walkers: &[Walker]) -> bool {
        self.shuts_as(gr, new, walkers, true)
    }

    /// The answer of `shuts` and `shuts_site`: among all grounds, then among what stands alone
    fn shuts_as(&self, gr: &Grounds, new: Block, walkers: &[Walker], one_of_many: bool) -> bool {
        let (walled, reach) = self.walls_kept(0, gr.key, &gr.blocks, new, walkers, one_of_many);
        walled || gr.planned_in(&reach) && self.walls_kept(1, gr.stand_key, &gr.blocks[..gr.stand], new, walkers, one_of_many).0
    }

    /// The key `walls_kept` keeps its answers under: our grounds as they stand (`own_bodies`)
    pub fn grounds_key(blocks: &[Block]) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for b in blocks {
            b.bits().hash(&mut h);
        }
        h.finish()
    }

    /// `walls_any` among `blocks` (keyed `key`, `grounds_key`), kept while no ground came or went where it could change
    /// the answer (`wall_seen`). A ground gone is let go by the reach: the chain's window and the joining distance beyond
    /// it (a claim gone across the base cleared every answer, and each pick searched cold: vs99 replayed 16:00, 41 floods
    /// in one pick, 22 ms of 43). A ground added is let go only where the flood's walk could differ (`WallRead`): on a
    /// square it read, or where it moves the chain's window. Let go for one anywhere in the reach, a packed base's every
    /// new building was in all of them: v1a77 to 42:00, 5,514 floods, 9,450 ms, 5,337 answers let go by ground added
    /// `book` 0 holds the answers among all our grounds, 1 those among what stands alone (`shuts`): in one, each ask of the
    /// other would let its answers go. The answer comes with its reach. A site `one_of_many` is asked by `walls_near`, its
    /// answers kept apart from the full ones
    fn walls_kept(&self, book: usize, key: u64, blocks: &[Block], new: Block, walkers: &[Walker], one_of_many: bool) -> (bool, Rect2) {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (walkers, one_of_many).hash(&mut h);
        let k = (h.finish(), new.bits());
        let w = walkers.iter().map(|k| k.w).max().unwrap_or(0);
        let chain = {
            let mut books = self.wall_seen.borrow_mut();
            let seen = &mut books[book];
            if seen.0 != key {
                let _tn = super::econ::TimeOnDrop::new(self, "walls.news");
                let old: crate::det::HashSet<BlockBits> = seen.1.iter().map(Block::bits).collect();
                let now: crate::det::HashSet<BlockBits> = blocks.iter().map(Block::bits).collect();
                seen.3 = Chains::new(blocks, w);
                let chains = &seen.3;
                let gone: Vec<Block> = seen.1.iter().filter(|r| !now.contains(&r.bits())).copied().collect();
                let added: Vec<Block> = blocks.iter().filter(|r| !old.contains(&r.bits())).copied().collect();
                seen.2.retain(|k, (_, reach, read)| {
                    if gone.iter().any(|c| c.overlaps(reach)) {
                        return false;
                    }
                    let [x0, x1, z0, z1] = k.1.0.map(f32::from_bits);
                    read.as_ref().is_none_or(|rd| read_holds(rd, Rect2 { x0, x1, z0, z1 }, blocks, &added, chains))
                });
                seen.0 = key;
                seen.1 = blocks.to_vec();
            }
            if let Some(&(w, reach, _)) = seen.2.get(&k) {
                return (w, reach);
            }
            // (a kind of walker wider than the last asked for)
            if seen.3.w != w {
                seen.3 = Chains::new(blocks, w);
            }
            (w > 0).then(|| seen.3.window(blocks, new.rect))
        };
        let _t = super::econ::TimeOnDrop::new(self, "walls");
        let ask = if one_of_many { walls_near } else { walls_asked };
        let (w, read) = ask(blocks, new, walkers, self.ground.get(), chain);
        // the reach for a ground gone: the chain, its window's margin and the joining distance beyond it
        let reach = read.map_or(new.rect, |rd| {
            // (and every square it read: by a cliff the flood goes on past the chain's window)
            let g = 2.0 * rd.wf + 8.0;
            Rect2 {
                x0: (rd.win.x0 - g).min(rd.read.x0),
                x1: (rd.win.x1 + g).max(rd.read.x1),
                z0: (rd.win.z0 - g).min(rd.read.z0),
                z1: (rd.win.z1 + g).max(rd.read.z1),
            }
        });
        self.wall_seen.borrow_mut()[book].2.insert(k, (w, reach, read));
        (w, reach)
    }

    /// Whether a planned place still passes every test a site search gives (`site_fits`): the ground, our lanes, the metal
    /// spots, the buildings other builders are on their way to put up and the walls. A plan places a building that stands
    /// anywhere at the stand of the job before it (`beside`), to be moved off once that job's building stands there; with
    /// that job skipped or refused the stand is bare ground, and asked of the ground alone it was ordered there: the radar
    /// on the metal spot another builder's extractor was claimed for (sim ia4 f=21318, armrad at (1840,5504) after
    /// `skips armmex@1840,5504`, refused at f=23340 on the extractor #3562), and a Solar onto the Advanced Solar's refused
    /// site (sim hz2 f=43308, the unfinished stop at 24:05)
    pub fn site_holds(&self, g: &Game, def: i32, p: Vec3) -> bool {
        self.def(def).is_some_and(|d| {
            let sg = self.site_ground(g, def, d);
            self.site_fits(g, def, d, &sg, p)
        })
    }

    /// Whether `def` set at `p` would close a pocket among our buildings (`walls_in`): a planned site made before its
    /// neighbours stood is asked again when its turn comes (sim self125: four Solars planned at once about the extractor
    /// at (1152,1712), each clear alone, ringed 49 squares shut from 2:55 on)
    pub fn walls_at(&self, g: &Game, def: i32, p: Vec3) -> bool {
        self.def(def).is_some_and(|d| {
            !d.mobile && self.shuts(&self.own_bodies(g), block(g, d, p, self.facing_for(def, p)), &self.walkers(Some(def)))
        })
    }

    /// The smaller generators of ours one of `def` at `p` would stand on (`old_on`)
    pub fn old_under(&self, g: &Game, def: i32, p: Vec3) -> Vec<i32> {
        let Some(d) = self.def(def) else { return Vec::new() };
        old_on(&self.old_energy(g).collect::<Vec<_>>(), &body(d, p, 0), super::econ::energy_rate(d, g)).0
    }

    /// The seconds from now to the first power put into a building of `def` at `p`, `walk` seconds off, by a builder of kind `b`: the old
    /// generators there are reclaimed first
    pub fn begins_in(&self, g: &Game, b: &Def, walk: f32, def: i32, p: Vec3) -> f32 {
        let old = self.old_under(g, def, p);
        begins(walk, old.iter().filter_map(|u| Some(self.def(self.world.own.get(u)?.def)?.build_time)), b.reclaim_speed)
    }

    /// Our finished buildings that only make energy: id, what they make, their ground
    pub(crate) fn old_energy<'a>(&'a self, g: &'a Game) -> impl Iterator<Item = (i32, f32, Rect2)> + 'a {
        self.world.own.values().filter(|o| o.done).filter_map(move |o| {
            let d = self.def(o.def).filter(|d| !d.mobile && !d.factory && !d.need_geo && d.weapons.is_empty())?;
            let e = super::econ::energy_rate(d, g);
            (e > 0.0).then(|| (o.id, e, body(d, o.pos, 0)))
        })
    }

    /// The ground a generator of `def` can have by reclaiming smaller ones of ours: where the least energy is given up for it, among
    /// the places centred on one of them. Owner, 2026-12-31: "why dont you reclaim old solars??? why do you not know how to scale????".
    /// v1a256 kept 89 Solar Collectors and 82 Wind Turbines to 45:00 and built no Advanced Fusion Reactor in 87 minutes. Whether it
    /// pays is its price's to say (`job_energy`). Worked out once for the ground as it stands
    pub fn over_old(&self, g: &Game, def: i32) -> Option<(Vec3, Vec<i32>)> {
        let d = self.def(def).filter(|d| !d.need_geo)?;
        let key = (self.base_gen, self.claims_ground());
        if let Some((_, x)) = self.site_old.borrow().get(&def).filter(|x| x.0 == key) {
            return x.clone();
        }
        let er = super::econ::energy_rate(d, g);
        let olds: Vec<_> = self.old_energy(g).collect();
        let mut at: Vec<(f32, Vec3, Vec<i32>)> = olds
            .iter()
            .filter_map(|o| {
                let p = Vec3::new(snap((o.2.x0 + o.2.x1) / 2.0, d.xsize), self.home.y, snap((o.2.z0 + o.2.z1) / 2.0, d.zsize));
                let (ids, e) = old_on(&olds, &body(d, p, 0), er);
                (!ids.is_empty() && e < er && g.can_build_without(def, p, 0, &ids)).then_some((e, p, ids))
            })
            .collect();
        at.sort_by(|a, b| a.0.total_cmp(&b.0));
        let half = super::econ::footprint_half(d);
        let sg = std::cell::OnceCell::new();
        let found = at.into_iter().find(|(_, p, _)| {
            let sg = sg.get_or_init(|| self.site_ground(g, def, d));
            let b = block(g, d, *p, 0);
            !sg.lanes.iter().any(|l| l.overlaps(&b)) && !self.killed_site(*p, half) && !(self.may_shut(sg, &b) && self.shuts(&sg.grounds, b, &sg.walkers))
        });
        let found = found.map(|x| (x.1, x.2));
        self.site_old.borrow_mut().insert(def, (key, found.clone()));
        found
    }

    /// The stand in the water a generator of `def` goes up on: of `pts`, the nearest to `from` that the engine takes and
    /// that shuts nothing in (`nearest_clear`). The walls are tested only from the first stand that is free
    pub fn water_stand(&self, g: &Game, def: i32, pts: &[Vec3], from: Vec3) -> Option<Vec3> {
        let d = self.def(def)?;
        let sg = std::cell::OnceCell::new();
        nearest_clear(pts, from, |p| g.can_build_at(def, p, 0), |p| {
            let sg = sg.get_or_init(|| self.site_ground(g, def, d));
            let b = block(g, d, p, 0);
            self.may_shut(sg, &b) && self.shuts_site(&sg.grounds, b, &sg.walkers)
        })
    }

    /// The site for a building of `def` within `radius` of `at`, or none. A search that found none is not asked again
    /// while no ground has opened there; a site found is kept while it still passes the search's tests; otherwise
    /// `site_in` searches afresh, and the result (found or none) is kept for the next ask.
    pub fn site(&self, g: &Game, def: i32, at: Vec3, radius: f32) -> Option<Vec3> {
        // a building priced where it goes up (`frame_up`): its ground is the site, nothing is searched. Asked about a place
        // it is out of reach of (a turret's other labs), it is no site there
        if let Some((_, p, _)) = self.frame_up.get().filter(|f| f.0 == def) {
            let foot = self.def(def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
            return (p.d2(&at) <= radius + foot).then_some(p);
        }
        // the player's place for the building decided now: its site about there, not about the builder (sim lab6: the
        // second Solar 357 and the lab 272 from where the player's stood, searched about the commander)
        // what can open ground where none was found: a building or builder of ours gone or begun (`base_gen`), a wreck
        // gone (`wrecks_gone`). A wreck come or an enemy seen only takes ground; keyed by every death and every enemy seen
        // (`wreck_gen`, `enemy_gen`), a search that had found no Advanced Solar site out to 8,051 was walked again ring by
        // ring at each pick, 20.6 ms of a 37 ms frame (v1a04 replayed, f=34201)
        let ground = (self.base_gen, self.wrecks_gone.get(), self.claims_ground());
        let failed = self
            .site_fail
            .borrow()
            .get(&def)
            .is_some_and(|(k, a, r)| *k == ground && a.d2(&at) <= *r - radius);
        if failed {
            self.site_miss.borrow_mut().insert(def);
            return None;
        }
        // a site found from here on this ground is found again at any radius that reaches it: what takes ground (a building
        // of ours begun, a wreck come, a lab's site held) is in the key. Worked out afresh at each pick, the lanes, the
        // wall floods and the side searches after the first answer were 28 ms of a 37 ms frame for two Energy
        // Converter picks from home (v1a04 replayed, 12:00)
        // and the buildings other builders are on their way to put up (`claims_ground`): they take ground as `own_bodies`
        // counts it. Left out of the key, the site kept for the first builder's Solar was given to the next three in the
        // frames after its claim, four builders and the commander walking ~1,000 to one Solar at (904,3080) while the metal
        // store filled (sim gateU f=20821-20836, 2,266 metal thrown 11:30-13:00)
        let taken = (self.base_gen, self.wreck_gen, self.lab_sites.borrow().len(), self.claims_ground());
        let kept = self
            .site_ok
            .borrow()
            .get(&def)
            .filter(|(_, a, p)| a.x == at.x && a.z == at.z && p.d2(&at) <= radius)
            // in the reach of what killed a frame of ours it is no place, whatever the ground: the job there is dropped
            .filter(|(_, _, p)| !self.killed_site(*p, self.def(def).map_or(0.0, super::econ::footprint_half)))
            .map(|e| (e.0 == taken, e.2));
        if let Some((same, p)) = kept {
            if same {
                return Some(p);
            }
            // the ground moved since (a wreck anywhere, a building begun or gone): the kept site is still the place while it
            // passes every test the search gave it, as a player keeps the place they chose while it stays free. Searched
            // afresh at each new wreck on the map, one Energy Converter pick from home walked the base's rings for 21 ms
            // of a 33 ms frame (v1a04 replayed, f=49531, 27:31: `convert=21/1 conv.site=21/1`). Ground opened nearer is
            // left for the next time the site is taken
            if let Some(d) = self.def(def) {
                let sg = self.site_ground(g, def, d);
                if self.site_fits(g, def, d, &sg, p) {
                    self.site_ok.borrow_mut().insert(def, (taken, at, p));
                    return Some(p);
                }
            }
        }
        let p = self.site_in(g, def, at, radius);
        // the search met ground not read yet: its answer is thrown away with the pick's cut, neither a site nor a none
        if self.budget.cut() {
            return None;
        }
        if let Some(q) = p {
            self.site_ok.borrow_mut().insert(def, (taken, at, q));
        }
        if p.is_none() {
            self.site_miss.borrow_mut().insert(def);
            self.site_fail.borrow_mut().insert(def, (ground, at, radius));
        } else {
            self.site_fail.borrow_mut().remove(&def);
        }
        p
    }

    /// The ground every building but an extractor stays off, for each metal spot: the largest extractor's footprint (the
    /// upgrade's too) about the spot's middle, and about where an extractor stands on it come from home (`mex_stand`, the
    /// patch's edge nearest home, where a player stands it and where our builders, coming from the base, put it). The
    /// middle alone let the commander's second job, a Solar at (856,2328), land on its fourth, the extractor at
    /// (864,2384) on the edge of the spot at (944,2368): the plan's extractor was dropped as `its next site can't be
    /// built`, and the first extractor stood at 1:05 where the same-map winners' stand by 0:16 (sim ln3)
    pub(crate) fn spot_grounds(&self, g: &Game) -> Vec<Rect2> {
        let Some(mx) = self.defs.all.iter().filter(|x| x.is_mex()).max_by_key(|x| x.xsize.max(x.zsize)) else {
            return Vec::new();
        };
        self.spots
            .iter()
            .flat_map(|s| {
                let stand = self
                    .mex_stand(g, s, mx, self.home)
                    .filter(|&(x, z)| x != s.pos.x || z != s.pos.z)
                    .map(|(x, z)| body(mx, Vec3::new(x, s.pos.y, z), 0));
                std::iter::once(body(mx, s.pos, 0)).chain(stand)
            })
            .collect()
    }

    /// The ground a site for `d` is tested against (`site_ground_now`), worked out once a frame for what it reads (`ground_key`): our
    /// builders walk, so never kept past it. Worked out anew for each site, one job search of a grown base did it 189 times in a frame,
    /// 518 ms of 1,411 (v1a274 T0 129:00; 22.6 s of the 60 s minute at 119:00, the game at 0.55x)
    fn site_ground(&self, g: &Game, def: i32, d: &Def) -> std::rc::Rc<SiteGround> {
        let gens = (self.base_gen, self.claims_ground(), self.lab_kind.get().map_or(-1, |k| k.0));
        let key = ground_key(gens, &self.lab_sites.borrow(), &self.lab_facing.borrow(), d);
        if let Some(sg) = self.kept(&self.site_grounds, &key) {
            return sg;
        }
        let sg = std::rc::Rc::new(self.site_ground_now(g, def, d));
        self.keep(&self.site_grounds, key, sg.clone());
        sg
    }

    /// The ground a site for `d` is tested against (`site_in` and the kept site's check, `site`): the lanes, builders,
    /// lab sites and metal spots it must stay off, and our buildings with their wall groups, its walkers' widths
    fn site_ground_now(&self, g: &Game, def: i32, d: &Def) -> SiteGround {
        let mut lanes = self.lanes(g);
        // and off our builders' own ground: the site search passes a square a mobile unit stands on, as the engine does (Recoil
        // `CGameHelper::ClosestBuildPos` tests the ground and the buildings), so a site searched from a builder lands under
        // it, and the engine has to move the builder off before the frame can go up (gate07: the commander's first Solar
        // at (1384,3688), the commander at (1377,3694), sent at f=1, its frame at f=226; gate06's Lab, clear of it, was
        // spending by f=150; the 1v1 winners' first extractor stands at f=270 after a walk). A player puts it beside them
        lanes.extend(self.world.own.values().filter_map(|o| {
            self.def(o.def).filter(|u| u.mobile && u.builder).map(|u| body(u, o.pos, 0))
        }));
        // and off the ground a lab's site holds for it (`lab_sites`): one site holds one building, so of a Solar placed on
        // the lab's ground and the lab the order kept only the one worth more (`live`), and the commander's plan went
        // without a lab (sim op_site f=1: the Solar moved off the commander to (1448,3704) on the lab's (1488,3664), every
        // plan `lab-`, 6.6 metal/s from 1:00 to 6:00)
        lanes.extend(self.lab_sites.borrow().iter().filter_map(|e| {
            self.def(e.0).map(|ld| [body(ld, e.2, e.3), lane(ld, e.2, e.3)])
        }).flatten());
        // and off the buildings other builders are on their way to put up (`claims`): the engine knows nothing there until
        // the frame goes up, so its search and `can_build_at` passed the claimed site to every builder that asked before
        // the first arrived. `own_bodies` held the claim for the wall test only; the site itself was never off it: 17
        // builders were sent to one Solar at (1416,2312) in 350 frames, from as far as (3277,3503), 14 of them standing
        // with nothing to draw at f=19800 while the energy forecast counted each one building it (the gate's game in
        // memory, 2026-12-11, f=19141-19488; the forecast's draw 1,226 e/s against 837 used, 9:00-15:00)
        // A lab claimed holds its door lane too, at the facing its site was chosen with (`lab_facing`), as a kept site does
        // above: held by its body alone, a Construction Turret placed for the Advanced Bot Lab its builder was walking to
        // stood in the lab's lane, and the lab was ordered again elsewhere (the gate's game in memory, gate_ch13: lab
        // `(1928,2696)` ordered f=25069, the turret `nano@1832,2696` f=25516, the lab at (2088,2472) f=26893)
        lanes.extend(
            self.claims
                .iter()
                .filter_map(|c| self.def(c.0).filter(|u| !u.mobile).map(|u| (u, c.1)))
                .flat_map(|(u, at)| {
                    let face = if u.factory {
                        self.lab_facing.borrow().iter().find(|e| e.0.d2(&at) < 1.0).map_or(0, |e| e.1)
                    } else {
                        0
                    };
                    let b = body(u, at, face);
                    if u.factory { vec![b, lane(u, at, face)] } else { vec![b] }
                }),
        );
        // and off the metal spots, unless it is the extractor: the site search passes a spot's ground to any building,
        // and a Solar or a lab put there holds the spot from every extractor (sim op_x f=271: the Bot Lab at (1296,3776)
        // on the spot at (1256,3704)). The ground is the largest extractor's footprint about the spot, the upgrade's too
        if !d.is_mex() {
            lanes.extend(self.spot_grounds(g));
        }
        // and never a site that walls ground in: one that leaves a square a unit of ours could stand on with no way out.
        // The engine's first search keeps half a walker's width between buildings (`sp`), but the side and ring searches
        // below asked only whether the ground takes the building (`can_build_at`, no spacing), so in a crowded base they
        // set buildings flush and closed rings. vs96: the commander stood at (1309,3765) from 11:08 to 15:12 with a
        // Vehicle Plant order at (1584,3568) in its queue and its speed 0, boxed by our converters, Solars and an
        // extractor ((1336,3720), (1384,3720), (1256,3704), (1336,3800), (1304,3832)); it walked off at 15:38, when
        // BARb's push had killed them. A walker-wide gap about every building instead left no site within the
        // commander's reach at the start (sim self122: the third Solar had none, the plan fell and the Bot Lab went up
        // at 2:07 against 0:33, no army till 10:00). A player packs buildings close and never closes a ring
        // (`tools/walled.py` counts the pockets a game's buildings made)
        // the ground is read before the first site is asked: a cliff is a wall from the first building on
        super::start::ground_of(self, g);
        let walkers = self.walkers(Some(def));
        let walker = walkers.last().map_or(0, |k| k.w);
        let grounds = self.own_bodies(g);
        // (joined at the widest width: a ring that shuts a narrower walker has gaps narrower than the widest too)
        let groups = wall_groups(&grounds.blocks, walker);
        SiteGround { lanes, groups, grounds, walkers, walker, lands: Default::default() }
    }

    /// whether `p` still passes every test the search gave the site for `d` (`site_in`'s `fits`): off the lanes and
    /// grounds, on ground that takes it (`can_build_at`), and walling nothing in
    fn site_fits(&self, g: &Game, def: i32, d: &Def, sg: &SiteGround, p: Vec3) -> bool {
        let b = block(g, d, p, 0);
        !sg.lanes.iter().any(|l| l.overlaps(&b))
            && g.can_build_at(def, p, 0)
            && !(self.may_shut(sg, &b) && self.shuts(&sg.grounds, b, &sg.walkers))
    }

    /// Searches a site for `def` about `at`: the nearest buildable spot if it is off the lanes and walls
    /// nothing in, else the spots just outside each side of the grounds it overlaps, each tested the same (`fits`);
    /// none for a vent-only building with no clear vent.
    fn site_in(&self, g: &Game, def: i32, at: Vec3, radius: f32) -> Option<Vec3> {
        let d = self.def(def)?;
        let gap = self.spacing(def) as f32 * 8.0;
        let t_g = super::econ::TimeOnDrop::new(self, "site.ground");
        let sg = self.site_ground(g, def, d);
        let lanes = &sg.lanes;
        drop(t_g);
        let walls = |p: Vec3| {
            let b = block(g, d, p, 0);
            self.may_shut(&sg, &b) && self.shuts_site(&sg.grounds, b, &sg.walkers)
        };
        // off the lanes, and off the ground a killer of a frame of ours still holds: `jobs_of` drops any job there
        let half = super::econ::footprint_half(d);
        let open = |p: Vec3| !lanes.iter().any(|l| l.overlaps(&body(d, p, 0))) && !self.killed_site(p, half);
        let clear = |p: Vec3| open(p) && !walls(p);
        // a square the ground refuses needs no flood: the ground's answer (worked out by us) is taken before
        // the walls (a flood of the base's chain, ~0.3 ms in a grown base). vs104 replayed 28:00: 115 floods in one
        // frame's option search, 35 ms of 59
        let fits = |p: Vec3| open(p) && g.can_build_at(def, p, 0) && !walls(p);
        let t_f = super::econ::TimeOnDrop::new(self, "site.first");
        let first = self.build_site(g, def, at, radius, 0);
        drop(t_f);
        // ground not read yet: the pick is cut, no other site stands in for the one not known
        if self.budget.cut() {
            return None;
        }
        // Edge to edge with what stands, wherever that costs no builder a longer walk: every builder of ours builds from
        // where it stands out to its build distance, so all sites within the least of those, or as near as the nearest
        // site, are the same walk. Of those the one that touches most of what stands takes the least new ground, and the
        // ground kept whole is what the later labs need (the owner's Salt Reef game, 2026-12-24: no room for an Advanced
        // Aircraft Plant, an Experimental Gantry and the Advanced Bot Lab, 18:33-30:30). Each is tested as any site is:
        // off the lanes and metal spots, and shutting nothing in. A lab keeps its walker's gap while there is such a
        // site, and stands edge to edge where there is none; a vent building stands on its vent
        let size = (d.xsize, d.zsize);
        let near = match first {
            _ if d.need_geo || d.is_mex() => None,
            None if d.factory => Some(radius),
            Some(p) if !d.factory => {
                let arm = self
                    .world
                    .own
                    .values()
                    .filter_map(|o| self.def(o.def))
                    .filter(|b| b.mobile && b.builder)
                    .map(|b| b.build_distance)
                    .reduce(f32::min)
                    .unwrap_or(0.0);
                Some(p.d2(&at).max(arm).min(radius))
            }
            _ => None,
        };
        if let Some(p) = near.and_then(|r| touching(&sg.grounds.blocks, size, at, r).into_iter().find(|&p| fits(p))) {
            return Some(p);
        }
        let first = first?;
        if clear(first) {
            return Some(first);
        }
        // a building that stands only on a vent (`need_geo`) has the search's answer or none: from any side the nearest site
        // is a vent again, never a square beside our grounds. Its side searches were 4 of a 47 ms frame's 48 (gate23
        // replayed f=10561, the Geothermal from home)
        if d.need_geo {
            return None;
        }
        let b = body(d, Vec3::default(), 0);
        let (hw, hh) = (b.x1 + gap, b.z1 + gap);
        // searched again from just outside each side of each ground the first site overlaps (one taken as their union
        // put the sides past all of it, and the Solars and the lab lost the near ground: sim op_z, 8.9 metal/s from 1:00
        // to 4:00 against 18.1 at 4:00 with each its own sides, op_old)
        let on = body(d, first, 0);
        // (and of each killer's reach the first site lies in: past it the ground is free again)
        let held = self.killed_grounds();
        let mut sides: Vec<Vec3> = lanes
            .iter()
            .chain(held.iter())
            .filter(|l| l.overlaps(&on))
            .flat_map(|l| {
                let (cx, cz) = ((l.x0 + l.x1) / 2.0, (l.z0 + l.z1) / 2.0);
                [
                    Vec3::new(l.x0 - hw, at.y, cz),
                    Vec3::new(l.x1 + hw, at.y, cz),
                    Vec3::new(cx, at.y, l.z0 - hh),
                    Vec3::new(cx, at.y, l.z1 + hh),
                ]
            })
            .map(|p| Vec3::new(snap(p.x, d.xsize), p.y, snap(p.z, d.zsize)))
            .filter(|p| p.d2(&at) <= radius)
            .collect();
        sides.sort_by(|a, b| a.d2(&at).total_cmp(&b.d2(&at)));
        let t_s = super::econ::TimeOnDrop::new(self, "site.sides");
        // each side's own square asked first (one test, `Map_isPossibleToBuildAt`): the nearest that the ground takes is
        // the site. The engine's search from each side cost ~1.8 ms (gate07 replayed 19:00, `site=93/52`, 190 ms in
        // one frame once builders and spots were ground too) and is left for when none passes
        if let Some(p) = sides.iter().copied().find(|&p| fits(p)) {
            return Some(p);
        }
        // searched only from a side clear of our grounds: from one on another of them the engine's nearest square is that
        // side again (it passes the engine, which knows none of our grounds), refused again at a search's cost - the
        // Advanced Solar from home searched from 4 sides, all refused (gate23 replayed f=10561)
        if let Some(p) = sides
            .iter()
            .filter(|&&p| clear(p))
            .filter_map(|&p| self.build_site(g, def, p, radius, 0))
            .filter(|&p| clear(p))
            .min_by(|a, b| a.d2(&at).total_cmp(&b.d2(&at)))
        {
            return Some(p);
        }
        // none of the sides: in a base the sides of one ground land on the next (every metal spot, builder and lab site is
        // ground), and the building went without a site. gate09: no site for the Wind Turbine and the Energy Converter in
        // 296 of 354 builder picks, the Solar in 228 (gate07, before builders and spots were ground: none), energy short
        // from 11:00 to 20:00 with the metal store full. A player looks further out: the squares about `at` on the
        // building's own grid (its width and the spacing apart), nearest first, each tested against our grounds in memory
        // and the clear ones against the engine's ground (`can_build_at`, one test each), out to the search's radius.
        // The grid is the map's, not one about `at`: about each builder's step it was new squares every time, and the
        // engine's answers kept per square never came back (gate08 replayed to 25:00: 1,685,717
        // `Map_isPossibleToBuildAt` in one minute)
        // Walked ring by ring outward from `at` (the squares `k` steps away on either axis), the nearest passing square
        // of the first ring that has one taken: a site is found next to the crowded ground, and only a building the ground
        // takes nowhere walks out to the search's radius, never past the map (callers that ask "anywhere it can walk to"
        // pass 64,000: gate08 replayed, 1.69M squares in one search)
        drop(t_s);
        let _t_r = super::econ::TimeOnDrop::new(self, "site.rings");
        let (sx, sz) = (2.0 * hw, 2.0 * hh);
        let (mw, mh) = g.map_size();
        let (ci, cj) = ((at.x / sx).round() as i32, (at.z / sz).round() as i32);
        let (imax, jmax) = ((mw / sx) as i32, (mh / sz) as i32);
        let far = ((radius.min(mw.hypot(mh)) / sx.min(sz)).ceil() as i32).max(1);
        // Resumed where the last search for the kind ended: the ring walk is the same order every time, so a site in the
        // rings before the last answer that did not fit then fits now only where the ground under it changed. Those are
        // re-tested and nothing else: the ground our builders stood on and left, the ground of a claim dropped, the ground
        // freed since (a building or a blocking wreck gone, `Game::freed_since`, widened by the clear ground and a
        // walker's way), the sites beyond the last reach when this one is wider, and the sites refused for walls alone.
        // The answer is the cold walk's, to the letter: v1a77 replayed to 50:00 with each resumed walk checked against
        // a walk from ring 0, none differed, and the orders were the same. Walked from home each time, every builder
        // after the one that took the last answer paid the whole base again: Energy Converters and Storage at 142-158 ms
        // a search at 42:00. A lab site held or gone, another point or gap, or other walkers walk from ring 0
        let claims_now: Vec<(i32, Vec3)> = self.claims.iter().map(|c| (c.0, c.1)).collect();
        let labs_now: Vec<(i32, Vec3)> = self.lab_sites.borrow().iter().map(|e| (e.0, e.2)).collect();
        let builders_now: Vec<(i32, i32, Vec3)> = self
            .world
            .own
            .values()
            .filter(|o| self.def(o.def).is_some_and(|u| u.mobile && u.builder))
            .map(|o| (o.id, o.def, o.pos))
            .collect();
        let walled_now: std::cell::RefCell<Vec<(f32, f32)>> = Default::default();
        let fits_r = |p: Vec3| {
            if !(open(p) && g.can_build_at(def, p, 0)) {
                return false;
            }
            if walls(p) {
                walled_now.borrow_mut().push((p.x, p.z));
                return false;
            }
            true
        };
        let has = |all: &[(i32, Vec3)], x: &(i32, Vec3)| all.iter().any(|c| c.0 == x.0 && c.1.x == x.1.x && c.1.z == x.1.z);
        let ring_at = |k: i32| -> Vec<Vec3> {
            let edge = (ci - k..=ci + k).flat_map(|i| [(i, cj - k), (i, cj + k)]);
            let sides_k = (cj - k + 1..cj + k).flat_map(|j| [(ci - k, j), (ci + k, j)]);
            let mut ring: Vec<Vec3> = edge
                .chain(sides_k)
                .filter(|&(i, j)| i > 0 && j > 0 && i < imax && j < jmax)
                .map(|(i, j)| Vec3::new(snap(i as f32 * sx, d.xsize), at.y, snap(j as f32 * sz, d.zsize)))
                .filter(|p| p.d2(&at) <= radius)
                .collect();
            ring.sort_by(|a, b| a.d2(&at).total_cmp(&b.d2(&at)));
            ring.dedup_by(|a, b| a.x == b.x && a.z == b.z);
            ring
        };
        // the ground our builders stood on then and have left: the only ground in the rings walked before that can be
        // free now
        let resumed = self
            .ring_from
            .borrow()
            .get(&def)
            .filter(|e| e.at.x == at.x && e.at.z == at.z && e.gap == gap && e.walkers == sg.walkers && e.labs.iter().all(|c| has(&labs_now, c)))
            .map(|e| {
                // a claim dropped frees only its own body (a lab's lane too): re-tested as a builder's ground left
                let dropped = e.claims.iter().filter(|c| !has(&claims_now, c)).filter_map(|c| {
                    let u = self.def(c.0)?;
                    let face = if u.factory {
                        self.lab_facing.borrow().iter().find(|f| f.0.d2(&c.1) < 1.0).map_or(0, |f| f.1)
                    } else {
                        0
                    };
                    Some(if u.factory { vec![body(u, c.1, face), lane(u, c.1, face)] } else { vec![body(u, c.1, face)] })
                });
                let left: Vec<Rect2> = e
                    .builders
                    .iter()
                    .filter(|b| !builders_now.iter().any(|n| n.0 == b.0 && n.2.x == b.2.x && n.2.z == b.2.z))
                    .filter_map(|b| self.def(b.1).map(|u| body(u, b.2, 0)))
                    .chain(dropped.flatten())
                    // ground freed since (a building or a blocking wreck gone), widened by the clear ground a site asks
                    // round it (2 squares) and the widest walker's way: a pocket it opened by its going lies about it
                    .chain(g.freed_since(e.freed).into_iter().map(|r| {
                        let m = 16.0 + sg.walker as f32 * 8.0;
                        Rect2 { x0: r[0] - m, x1: r[1] + m, z0: r[2] - m, z1: r[3] + m }
                    }))
                    .collect();
                // a walls answer turns with any block come or gone: a pocket opens by a loss, and a building put up can
                // shut a pocket outright so the site no longer is what closes it. Re-tested each resume; `walls_kept`
                // answers from its keep where no block near changed
                // a walls answer turns with any block come or gone: a pocket opens by a loss, and a building put up by a
                // way that asks no walls (a lab's own site, the first answer) can shut a pocket outright, so the site no
                // longer is what closes it (v1a77 replayed, f=71447: re-tested only after a loss, an Energy Converter
                // went to (520,3720) where the walk from home gives (1928,1288)). Re-tested each resume; `walls_kept`
                // answers from its keep where no block near changed
                (e.ring, left, e.radius, e.walled.clone(), e.walled.clone())
            });
        let keep = |k: i32| {
            let mut from = self.ring_from.borrow_mut();
            from.insert(
                def,
                RingFrom {
                    freed: g.ground_freed(),
                    at,
                    gap,
                    radius,
                    claims: claims_now.clone(),
                    labs: labs_now.clone(),
                    builders: builders_now.clone(),
                    walkers: sg.walkers.clone(),
                    walled: {
                        let mut w = walled_now.borrow().clone();
                        w.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
                        w.dedup();
                        w
                    },
                    ring: k,
                },
            );
            // the frees older than every resume held are let go: the log is bounded by the kinds searched
            let oldest = from.values().map(|e| e.freed).min().unwrap_or(u64::MAX);
            drop(from);
            g.freed_keep(oldest);
        };
        // the walls refusals carried on: a superset is safe, a site re-tested and still walled is told again
        if let Some(r) = resumed.as_ref() {
            walled_now.borrow_mut().extend(r.4.iter().copied());
        }
        let mut start = 0;
        if let Some((ring, left, was, retest, _)) = resumed {
            // each ring before the last answer's, in its order, only the sites re-tested: the first that fits is the
            // walk's first fit, as all else there still does not
            for k in 0..ring.min(far + 1) {
                if left.is_empty() && radius <= was && retest.is_empty() {
                    break;
                }
                // and the sites beyond the reach the last walk was given, when this one's is wider, and those refused for
                // walls alone when blocks were lost since
                let again = |p: &Vec3| {
                    p.d2(&at) > was || left.iter().any(|l| l.overlaps(&body(d, *p, 0))) || retest.iter().any(|w| w.0 == p.x && w.1 == p.z)
                };
                if let Some(p) = ring_at(k).into_iter().filter(again).find(|&p| fits_r(p)) {
                    keep(k);
                    return Some(p);
                }
            }
            start = ring;
        }
        for k in start..=far {
            let ring = ring_at(k);
            if ring.is_empty() && (ci - k <= 0 && cj - k <= 0 && ci + k >= imax && cj + k >= jmax) {
                break;
            }
            if let Some(p) = ring.into_iter().find(|&p| fits_r(p)) {
                keep(k);
                return Some(p);
            }
        }
        // nothing fits anywhere: kept as walked to its end, so the next search for the kind re-tests only ground freed
        // since (v1a77 at 42:00: 32 of the searches that missed the resume were walks that had found nothing before)
        keep(far + 1);
        None
    }

    /// A lab's site and facing: of the four facings, those whose door its units can climb out of once the ground under the
    /// lab is level (`door_key`), whose door lane they can climb and that none of our
    /// buildings stands in, the one whose door has the shortest path to their base (their units come from there, ours go
    /// there). With none clear, the one with the fewest squares in the way. The note says what each facing gave.
    pub fn lab_site(
        &self,
        g: &Game,
        def: i32,
        at: Vec3,
        radius: f32,
    ) -> Option<(Vec3, i32, String)> {
        // a player picks the lab's place once and keeps it while it is still about where they work: searched afresh
        // about each step of the builder, the site moved with it, and each new site walked to every extractor spot
        // again for the constructors it would make (rs275 replayed, 23:00: 5,743 walks a minute from sites never asked
        // before, `cv.full`; frames of 111-304 ms from 21:00). Kept while within the search's own radius of the place
        // asked about, until a building lands on it or its door lane (`forget_ground`); bounded by the sites in use
        let now = self.period();
        // asked about on a grid of the lab's own width: a builder that moved less than a lab's width asked again about
        // the same ground, and a disk with no site was searched afresh for each step of 2-13 (gate06 replayed, 24:00:
        // `none=13/520`, `3/580` beside each new search of def 29, 107, 225). The site is found about the builder;
        // where within a lab's width of it the search begins is no decision
        let at = match self.def(def).map(|d| 2.0 * crate::brain::econ::footprint_half(d)).filter(|w| *w > 0.0) {
            Some(w) => Vec3::new((at.x / w).round() * w, at.y, (at.z / w).round() * w),
            None => at,
        };
        {
            let mut k = self.lab_sites.borrow_mut();
            let half = self.def(def).map_or(0.0, crate::brain::econ::footprint_half);
            if let Some(e) = k
                .iter_mut()
                // any radius that reaches it: each builder type asks with its own (4 x its build distance), and keyed
                // by the radius too, the same site was searched again for each (gate06 replayed to 25:00: 3,126 of 11,759
                // searches with a site of that lab already kept)
                .find(|e| kept_serves((e.0, e.2), def, &at, radius, |p| self.killed_site(p, half)))
            {
                e.5 = now;
                return Some((e.2, e.3, e.4.clone()));
            }
            drop(k);
            // none found within R of c is none within r of a whenever |a - c| + r <= R: the engine walks every square
            // up to its radius. Not kept, the search found nothing again at every pick (gate06 replayed: 8,112 of
            // 11,759 searches found none, `Map_findClosestBuildSite@lab.site` 2,012 a minute at 24:00). Ground opens
            // only where a building goes (`forget_ground`, freed)
            let mut z = self.lab_none.borrow_mut();
            if let Some(e) = z.iter_mut().find(|e| e.0 == def && e.1.d2(&at) + radius <= e.2) {
                e.3 = now;
                let freed = e.4.clone();
                let (c, r) = (e.1, e.2);
                drop(z);
                // buildings gone since: a site they opened has its body or its door lane on their ground, so its centre
                // lies within the freed half, the lab's half and the lane's reach (1.5 depths, `lane`) of the spot.
                // Searched there alone, kept in the disk asked about. A walk out opened through a gap farther off is not
                // searched again: the full search comes back when a building lands near a kept site or the none is
                // narrower than the ask
                let d = self.def(def)?;
                let reach = crate::brain::econ::footprint_half(d) + 1.5 * 8.0 * d.xsize.max(d.zsize) as f32;
                // short of every freed spot's reach the disk still holds none: kept narrowed when one opened a site
                let short = freed.iter().map(|(q, hq)| c.d2(q) - hq - reach).fold(r, f32::min);
                for &(p, h) in &freed {
                    // still in the reach of what killed a frame of ours: searched when that one is gone
                    if self.killed_site(p, h) {
                        continue;
                    }
                    let found = self.lab_site_search(g, def, p, h + reach).0;
                    // ground not read yet: the freed spots stay to be searched when the pick goes on
                    if self.budget.cut() {
                        return None;
                    }
                    let Some(found) = found else { continue };
                    if found.0.d2(&c) > r || found.0.d2(&at) > radius {
                        continue;
                    }
                    g.log(&format!(
                        "[ANV-LABSITE] f={} opened {} at ({:.0},{:.0}) by a building gone at ({:.0},{:.0})",
                        g.frame, d.name, found.0.x, found.0.z, p.x, p.z
                    ));
                    {
                        let mut z = self.lab_none.borrow_mut();
                        z.retain(|e| !(e.0 == def && e.1 == c && e.2 == r));
                        if short > 0.0 {
                            z.push((def, c, short, now, Vec::new()));
                        }
                    }
                    let mut k = self.lab_sites.borrow_mut();
                    k.retain(|e| e.0 != def);
                    k.push((def, radius, found.0, found.1, found.2.clone(), now));
                    return Some(found);
                }
                // each freed spot searched and none opened: they are answered, but those a killer still holds
                if let Some(e) = self.lab_none.borrow_mut().iter_mut().find(|e| e.0 == def && e.1 == c && e.2 == r) {
                    e.4.retain(|&(p, h)| self.killed_site(p, h));
                }
                return None;
            }
            // and none for a lab kind no larger whose walkers climb no less, are no wider and walk the same ground: every
            // site of this one holds that one's body, its door lane and its walk out. Let go at each building of ours
            // destroyed near, the five lab kinds were each searched again in one pick, 14 ms of a 34 ms frame (v1a04
            // replayed, 40:00: `lab.site=14/5 site=17/10`)
            if let (Some(d), Some((slope, pt))) = (self.def(def), self.def(def).and_then(|d| self.lab_ground(d))) {
                let wide = self.walker_widths_for(def).last().copied().unwrap_or(0);
                let under = z.iter().any(|e| {
                    e.0 != def
                        && e.4.is_empty()
                        && e.1.d2(&at) + radius <= e.2
                        && self.def(e.0).is_some_and(|k| {
                            k.xsize.min(k.zsize) <= d.xsize.min(d.zsize)
                                && k.xsize.max(k.zsize) <= d.xsize.max(d.zsize)
                                && self.lab_ground(k).is_some_and(|(ks, kp)| kp == pt && ks >= slope)
                                && self.walker_widths_for(e.0).last().copied().unwrap_or(0) <= wide
                        })
                });
                if under {
                    return None;
                }
            }
        }
        let (found, clear, barred) = self.lab_site_search(g, def, at, radius);
        // ground not read yet: neither a site nor a none is kept, the pick goes on when it is read
        if self.budget.cut() {
            return None;
        }
        // each search logged with what it found and what was kept of that kind: a search repeated for ground nothing changed
        // shows here (`[ANV-LABSITE] search`)
        g.log(&format!(
            "[ANV-LABSITE] f={} search {} about ({:.0},{:.0}) r={radius:.0}: {} (kept {} sites, {} nones of it)",
            g.frame,
            self.def(def).map_or("?", |d| d.name.as_str()),
            at.x,
            at.z,
            found.as_ref().map_or("none".to_string(), |(p, f, _)| format!("({:.0},{:.0}) face={f}", p.x, p.z)),
            self.lab_sites.borrow().iter().filter(|e| e.0 == def).count(),
            self.lab_none.borrow().iter().filter(|e| e.0 == def).count()
        ));
        // kept for the kind, about the place asked: every lab is searched about home (`job_lab`, `at_home`), so what is kept
        // is one site per kind and one none per kind and radius, the wider none standing for the narrower. Kept only while
        // a builder of ours stood within its radius, every search dropped the other kinds' while the builders were out in
        // the field, and the five kinds searched each other out: 12 searches a minute from 38:00, 14 ms of a 34 ms frame
        // (v1a04 replayed, 40:00: `armap about (1558,2596) r=520: none (kept 0 sites, 0 nones of it)`)
        if let Some((p, f, note)) = &found {
            let mut k = self.lab_sites.borrow_mut();
            k.retain(|e| e.0 != def);
            k.push((def, radius, *p, *f, note.clone(), now));
            drop(k);
            // and the disk nearer than every facing's spot holds none: asked with a shorter radius (another builder
            // type's reach), each lab kind was searched again for a disk inside the one just searched (v1a04 replayed,
            // f=60946, 33:51: armlab and armvp at r=448 beside their sites kept from r=580, 18 ms of a 35 ms frame)
            // (no farther than the site found: the fallback `site` can find one where the engine's spots all walled)
            let clear = clear.min(p.d2(&at));
            if clear > 0.0 {
                let mut z = self.lab_none.borrow_mut();
                z.retain(|e| !(e.0 == def && e.1.d2(&at) + e.2 <= clear));
                z.push((def, at, clear, now, Vec::new()));
            }
        } else {
            let mut z = self.lab_none.borrow_mut();
            z.retain(|e| !(e.0 == def && e.1.d2(&at) + e.2 <= radius));
            z.push((def, at, radius, now, barred));
        }
        found
    }

    /// The squares about the ground killers of our frames hold (`killed_site`): their reach about where each is known to
    /// be, or could stand unseen. From outside their sides a site is searched on (`site_in`)
    fn killed_grounds(&self) -> Vec<Rect2> {
        let square = |c: &Vec3, r: f32| Rect2 { x0: c.x - r, z0: c.z - r, x1: c.x + r, z1: c.z + r };
        let known = self.frame_killed.iter().filter_map(|(_, k)| {
            let e = self.world.enemies.get(k)?;
            // (an aircraft holds none: `gun_holds`)
            self.def(e.def).filter(|d| !d.flies).map(|d| square(&e.pos, d.range_ground))
        });
        let unseen = self.frame_dark.iter().filter_map(|x| x.places.first().map(|p| square(p, x.reach)));
        known.chain(unseen).collect()
    }

    /// Searches a lab's site about `at` within `radius`: each facing's nearest buildable spot (one for a square lab or
    /// one whose units fly), weighed by its door lane and its units' walk out, with a facing that walls ground in left
    /// out. Returns the best (site, facing, note) and how far from `at` the disk holds no site (the nearest spot found,
    /// at most `radius`), which keeps a none for a narrower ask; and the places passed over only for a killer that still
    /// holds them (`killed_site`), each with the lab's half: a none found so is asked again there once that one is gone.
    fn lab_site_search(
        &self,
        g: &Game,
        def: i32,
        at: Vec3,
        radius: f32,
    ) -> (Option<(Vec3, i32, String)>, f32, Vec<(Vec3, f32)>) {
        let Some(d) = self.def(def) else { return (None, 0.0, Vec::new()) };
        // a lab whose units all fly has no ground for them to walk: its units lift off the pad, so no door lane and no
        // walk to their base weigh its facings (v1a52: the Air Plant's search found no ground at f=1, `none` all game,
        // and no eye of ours was ever made)
        let air = !d.options.is_empty() && d.options.iter().filter_map(|&o| self.def(o)).all(|u| u.flies);
        let ground = self.lab_ground(d);
        if ground.is_none() && !air {
            return (None, 0.0, Vec::new());
        }
        let (max, pt) = ground.unwrap_or((f32::MAX, -1));
        // what already stands in a door, our allies' buildings too (`standing`)
        let built = standing(&self.world, |k| self.def(k), |u| g.unit_facing(u));
        // the lab's units walk to their base only until their guns reach it: the walk ends within the shortest ground
        // range among the lab's fighters. Asked to the point itself, a point their buildings stand on is never reached and
        // the engine searched all the ground around it before giving up: 5-6 ms a walk against 1 ms for a builder's walk
        // as long (rs275, the over-budget frames f=19814/20546/28344: up to 9 door walks a frame, 33-38 ms)
        let reach = d
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|u| self.is_fighter(u) && u.range_ground > 0.0)
            .map(|u| u.range_ground)
            .reduce(f32::min)
            .unwrap_or(0.0);
        let walkers = self.walkers(Some(def));
        let mut note = String::new();
        let mut best: Option<((bool, usize, f32), Vec3, i32)> = None;
        // a facing turns the footprint a quarter (its x and z sizes trade places); a square one covers the same squares
        // in every facing, so the engine's nearest site is the same one: searched once. Searched per facing, every lab
        // search of gate23 gave the same site four times (replayed: f=1 armlab and armvp (1488,3664), f=10561 armalab
        // (1256,3592), f=14206 (1616,3680), ...), 4 of the 45 ms frame's searches. Only the door lane differs
        let square = d.xsize == d.zsize;
        let mut first: Option<Option<Vec3>> = None;
        let mut cands: Vec<(Vec3, i32)> = Vec::with_capacity(4);
        // a lab whose units fly has no door: every facing serves it alike, so one is searched (gate perf 2026-12-10, the
        // Air Plant's four facings at 1:00 of v1a42's tape: `lab.site=4/4` against 1/4 before it had a site)
        for facing in 0..if air { 1 } else { 4 } {
            let p = match first {
                Some(p) if square => p,
                _ => self.build_site(g, def, at, radius, facing),
            };
            first.get_or_insert(p);
            if let Some(p) = p {
                cands.push((p, facing));
            }
        }
        // a facing whose lab closes a pocket is no site: counted only as one blocked lane, a lab whose every facing walled
        // went up there anyway, the least blocked of four bad ones (sim self145: the Bot Lab at (1648,3776) dropped as
        // walling at f=23822, f=24088, f=24292, found again there each time and built at f=24424). None clear, the lab is
        // searched as any building is (`site`: the sides of our grounds, then their grid, each tested for walls), its
        // facings tried there
        // (against what stands, the other labs' held sites and the sites builders are on their way to: `own_bodies`)
        // the engine gives each facing's nearest buildable spot: none lies nearer than the nearest of them
        let clear = cands.iter().map(|(p, _)| p.d2(&at)).fold(radius, f32::min);
        let ours = self.own_bodies(g);
        // and a facing whose body covers a metal spot is no site, as for any building (`site_ground`): the engine's nearest
        // place passes a spot's ground, and the Vehicle Plant at (1360,2720) covered the spot at (1328,2752), the
        // commander's nearest and most valued extractor, so the commander walked to one 1,000 elmos off and the plant went
        // up at 2:04 (sim gateR; the same-map winner's plant stands at (1344,2672) beside its extractor at (1328,2752),
        // 2026-11-23_20-29-12-133, 1:17). The ground is the largest extractor's footprint about the spot, the upgrade's too
        let metal = self.spot_grounds(g);
        // and a facing whose body stands in the door lane of a lab of ours (`lanes`), as any other building is kept off
        // them (`site_ground`): the engine's nearest place knows no lanes, and the Bot Lab went up at (1056,2448) in the
        // door of the Vehicle Plant at (944,2448), facing east, which made nothing from 7:43 to 22:56, when a
        // Construction Turret reclaimed the Bot Lab (v1a69 f=13516 `search armvp ... (1056,2448) face=1`; the fifth game
        // with a lab shut so). Kept off, the lab is searched as any building is (`site`, below), whose ground holds the
        // lanes
        let spot_ground: Vec<Rect2> = metal.iter().copied().chain(self.lanes(g)).collect();
        // ground where a frame of ours died to a killer still there is no site (`killed_site`): kept there, the job on it
        // was dropped and the decided lab had none. Left out before the wider search below, which goes on past that
        // ground: tested after it, the lab whose nearest place was held had no site while the rest of the base was free
        let half = crate::brain::econ::footprint_half(d);
        let mut barred: Vec<(Vec3, f32)> = Vec::new();
        cands.retain(|&(p, _)| {
            let held = self.killed_site(p, half);
            if held && !barred.iter().any(|b| b.0 == p) {
                barred.push((p, half));
            }
            !held
        });
        // and ground our walkers can't leave is no site (`leads_out`): the walk to their base, asked below for the facing alone, is
        // measured from the nearest ground that leads there when the start is shut in
        let gets = |from: Vec3| super::start::gets_at(self, pt, from, self.enemy_home, reach);
        let open = |p: Vec3| air || leads_out(gets(p), || gets(self.home));
        cands.retain(|&(p, facing)| {
            let b = block(g, d, p, facing);
            open(p) && !spot_ground.iter().any(|s| s.overlaps(&b)) && !self.shuts_site(&ours, b, &walkers)
        });
        if cands.is_empty() {
            if let Some(p) = self.site(g, def, at, radius).filter(|&p| open(p)) {
                // (each facing off the spots too: `site` tested the body facing 0 alone)
                cands.extend(
                    (0..if air { 1 } else { 4 })
                        .filter(|&f| {
                            let b = block(g, d, p, f);
                            !spot_ground.iter().any(|s| s.overlaps(&b)) && !self.shuts_site(&ours, b, &walkers)
                        })
                        .map(|f| (p, f)),
                );
            }
        }
        for (p, facing) in cands {
            let l = lane(d, p, facing);
            // a facing whose lab closes a pocket among our buildings (`walls_in`) counts as a door lane blocked: the units
            // it walls in are as stuck as the lab's own behind a blocked door (sim self129: the Advanced Bot Lab at
            // (1512,3800), the Vehicle Plant at (6264,3288), set by this search alone, each shut ground beside it)
            if air {
                note.push_str(&format!(" f{facing}:air"));
                if best.is_none() {
                    best = Some(((false, 0, 0.0), p, facing));
                }
                continue;
            }
            let blocked = self.steep(&l, max) + in_door(&built, &l);
            // the step the plant's own levelled ground leaves at its door: not in the ground's slopes read above
            let step = g.door_slope(def, p, facing);
            let (dx, dz) = dir(facing);
            let door = Vec3::new(
                (l.x0 + l.x1) / 2.0 + dx * (l.x1 - l.x0) / 2.0,
                p.y,
                (l.z0 + l.z1) / 2.0 + dz * (l.z1 - l.z0) / 2.0,
            );
            let _t = crate::brain::econ::TimeOnDrop::new(self, "lab.door");
            let path = self
                .path_len(g, pt, door, self.enemy_home, reach)
                .unwrap_or(f32::MAX);
            note.push_str(&format!(
                " f{facing}:{blocked}/{}/{:.3}",
                if path < f32::MAX {
                    format!("{path:.0}")
                } else {
                    "-".into()
                },
                step.unwrap_or(0.0)
            ));
            let wide = d.options.iter().filter_map(|&o| self.def(o)).filter(|u| u.mobile && !u.flies);
            let wide = wide.map(|u| u.xsize.max(u.zsize).max(u.move_xsize)).max().unwrap_or(0) as f32 * 8.0;
            let shut = metal_in_door(&metal, &l) || edge_shuts(&l, facing, g.map_size(), wide);
            let key = door_key(step, max, shut, blocked, path);
            if best.as_ref().is_none_or(|b| key < b.0) {
                best = Some((key, p, facing));
            }
        }
        (best.map(|(_, p, f)| (p, f, format!("face={f}{note}"))), clear, barred)
    }

    /// Every builder's build order, sent from here alone so that where it will stand is decided once for all of them. A
    /// builder walks straight at its site and stops at its reach (build distance + the building's radius); where that
    /// point lies in the yard of a lab of ours, the lab begins nothing while it stands there (Recoil `CFactory`: the yard
    /// must open). sim gateT 7:10-8:15: Construction Vehicle #1126 put up an Advanced Solar at (1232,2800) from
    /// (1333,2678), inside Vehicle Plant #1084's yard, the plant's queued unit unbegun and its three guarding
    /// Construction Turrets idle with it, while the forecast counted all four drawing (63.7 m/s against 29.9 spent) and
    /// 341 metal ran over the store; v1a41 the same in the engine, 8:32-13:35. So the stand point is moved out first: of
    /// the points in reach of the site, the nearest to where it would have stopped that lies outside every yard, found
    /// by turning about the site one builder's width at a time; the build follows behind the move (shift)
    pub fn build_order(&self, g: &mut Game, u: i32, def: i32, pos: Vec3) -> i32 {
        self.build_order_by(g, u, def, pos, &[])
    }

    /// The same order, walked to by the points `by` first, one after another: for a builder the engine finds no way for
    /// (`Late::Caught`)
    pub fn build_order_by(&self, g: &mut Game, u: i32, def: i32, pos: Vec3, by: &[Vec3]) -> i32 {
        let facing = self.facing_for(def, pos);
        let mut opt = if by.is_empty() { self.stand_clear(g, u, def, pos) } else { 0 };
        // the economy's order: refused if the builder was handed to another part (`chain`)
        if !self.chain(g, u, "job") {
            return -1;
        }
        for p in by {
            g.move_to(u, *p, opt);
            opt = crate::game::OPT_SHIFT;
        }
        // written down for what the queue later shows (`first_sent`)
        let mut sends = self.order_sends.borrow_mut();
        let s = sends.entry(u).or_default();
        let landed = s.iter().rposition(|o| o.0 <= self.order_heard).unwrap_or(0);
        s.drain(..landed);
        s.push((g.frame, def, pos));
        drop(sends);
        g.build(u, def, pos, facing, opt)
    }

    /// The move that keeps a builder out of our labs' yards, and off the sites the plan gave other builders, on its way to
    /// `pos` (see `build_order`): sends it and answers shift, or answers 0 when the point it would stop at is clear (or
    /// nothing in reach is)
    fn stand_clear(&self, g: &mut Game, u: i32, def: i32, pos: Vec3) -> i16 {
        let (Some(bd), Some(sd)) = (self.world.own.get(&u).and_then(|o| self.def(o.def)), self.def(def)) else {
            return 0;
        };
        if !bd.mobile {
            return 0;
        }
        // the yards: a lab's facing is fixed at its birth, so each is read once and kept while the lab stands
        let labs: Vec<(i32, Vec3, f32, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).filter(|l| l.factory && !l.mobile).map(|l| (o.id, o.pos, l.xsize as f32 * 4.0, l.zsize as f32 * 4.0)))
            .collect();
        let mut yards: Vec<(Vec3, f32, f32)> = {
            let mut c = self.yards.borrow_mut();
            c.retain(|id, _| labs.iter().any(|l| l.0 == *id));
            labs.iter()
                .map(|&(id, lp, x, z)| {
                    *c.entry(id).or_insert_with(|| if g.unit_facing(id) % 2 == 0 { (lp, x, z) } else { (lp, z, x) })
                })
                .collect()
        };
        // and the sites the plan gave to others (`claims`): a builder works standing still where its reach begins, and
        // one that stopped on the site of the next building held it, as the engine moves no builder at work. The plan put
        // the commander's Solar at (1096,2416) where Construction Vehicle #1133 stood building its Advanced Solar from,
        // and the commander waited 12 s for it (sim stk1 f=14190-14205); #1196 waited at (1016,2600) on #1483 (stk3
        // f=20971). Its own site is not among them
        yards.extend(self.claims.iter().filter(|c| c.1.d2(&pos) >= 1.0).filter_map(|c| {
            self.def(c.0).filter(|cd| !cd.mobile).map(|cd| {
                let (x, z) = (cd.xsize as f32 * 4.0, cd.zsize as f32 * 4.0);
                // a lab's facing turns its footprint; the rest are taken at their larger side, as their facing is the order's
                if self.facing_for(c.0, c.1) % 2 == 0 && cd.factory { (c.1, x, z) } else if cd.factory { (c.1, z, x) } else { (c.1, x.max(z), x.max(z)) }
            })
        }));
        if yards.is_empty() {
            return 0;
        }
        let own = super::econ::footprint_half(bd);
        let inside = |p: (f32, f32)| yards.iter().any(|(c, hx, hz)| (p.0 - c.x).abs() <= hx + own && (p.1 - c.z).abs() <= hz + own);
        let at = self.world.own.get(&u).map_or_else(|| g.unit_pos(u), |o| o.pos);
        let (dx, dz) = (at.x - pos.x, at.z - pos.z);
        let d = (dx * dx + dz * dz).sqrt();
        // in reach with the builder's own size to spare, so the point moved to is still a place it builds from
        let r = (bd.build_distance + sd.radius - own).max(0.0);
        let stop = if d <= r { (at.x, at.z) } else { (pos.x + dx * r / d.max(f32::EPSILON), pos.z + dz * r / d.max(f32::EPSILON)) };
        if !inside(stop) || r <= 0.0 {
            return 0;
        }
        let (w, h) = g.map_size();
        let a0 = dz.atan2(dx);
        let step = (2.0 * own / r).max(f32::EPSILON);
        let n = (std::f32::consts::PI / step).ceil() as i32;
        for k in 1..=n {
            for s in [1.0, -1.0] {
                let a = a0 + s * k as f32 * step;
                let p = (pos.x + r * a.cos(), pos.z + r * a.sin());
                if p.0 < 0.0 || p.1 < 0.0 || p.0 > w || p.1 > h || inside(p) {
                    continue;
                }
                let mut to = at;
                to.x = p.0;
                to.z = p.1;
                to.y = g.elevation(p.0, p.1);
                self.chain(g, u, "yard");
                g.move_to(u, to, 0);
                g.log(&format!(
                    "[ANV-YARD] f={} u={u} {} stands at {:.0},{:.0} out of a lab's yard or another's site (would stop at {:.0},{:.0})",
                    g.frame, sd.name, p.0, p.1, stop.0, stop.1
                ));
                return crate::game::OPT_SHIFT;
            }
        }
        0
    }

    /// The facing a building's order is given with: a lab's as chosen for its site, else the engine's default.
    pub fn facing_for(&self, def: i32, pos: Vec3) -> i32 {
        if !self.def(def).is_some_and(|d| d.factory) {
            return 0;
        }
        self.lab_facing
            .borrow()
            .iter()
            .find(|(p, _)| p.d2(&pos) < 1.0)
            .map_or_else(|| self.facing_to(pos), |&(_, f)| f)
    }
}

/// A walk of `walk` seconds and then the reclaim of what takes `works` to build, at `speed`: when what goes up there can begin. Its energy was
/// kept from the end of the walk on, and an Advanced Solar Collector with 50 s of clearing before it was `64 short` when its turn came: the old
/// one reclaimed for nothing (sim el_old_1, 10:15)
fn begins(walk: f32, works: impl Iterator<Item = f32>, speed: f32) -> f32 {
    walk + works.sum::<f32>() / speed.max(f32::EPSILON)
}

/// Of our generators (`olds`: id, energy, ground) those that make less than `er` and stand on `on`, and what they make together. One that
/// makes as much is no old one: a builder sent to a building that had just been finished would have reclaimed it (v1a256 replayed: 12 of
/// 18 orders of team 2)
fn old_on(olds: &[(i32, f32, Rect2)], on: &Rect2, er: f32) -> (Vec<i32>, f32) {
    let under = || olds.iter().filter(|q| q.1 < er && q.2.overlaps(on));
    (under().map(|q| q.0).collect(), under().map(|q| q.1).sum())
}

#[cfg(test)]
mod old_tests {
    use super::{begins, old_on, Rect2};

    /// 7 s of walk and a Solar Collector of 2,600 work at 80 a second. The opposite: on free ground only the walk
    #[test]
    fn a_building_on_old_ground_begins_after_the_reclaim() {
        assert_eq!(begins(7.0, [2600.0].into_iter(), 80.0), 39.5);
        assert_eq!(begins(7.0, [].into_iter(), 80.0), 7.0);
    }

    /// Two Solar Collectors under an Advanced Solar Collector go. The opposites: one beside it stays, and an Advanced Solar finished
    /// there is not reclaimed for another
    #[test]
    fn only_smaller_generators_on_the_ground_are_old() {
        let at = |x: f32| Rect2 { x0: x, x1: x + 80.0, z0: 0.0, z1: 80.0 };
        let on = Rect2 { x0: 40.0, x1: 104.0, z0: 0.0, z1: 64.0 };
        let olds = [(1, 20.0, at(0.0)), (2, 20.0, at(80.0)), (3, 20.0, at(160.0)), (4, 80.0, at(40.0))];
        assert_eq!(old_on(&olds, &on, 80.0), (vec![1, 2], 40.0));
        assert_eq!(old_on(&olds[3..], &on, 80.0), (vec![], 0.0));
    }
}

/// Whether a lab's kept site (its kind, its place) answers a search for `def` within `radius` of `at`: not while a killer
/// of a frame of ours holds that ground (`held`, `Brain::killed_site`). The job there is dropped (`jobs_of`), so answered
/// all the same, no other place was searched and the team had no lab (v1a118 T3, 9:09 to the end, full stores)
fn kept_serves(kept: (i32, Vec3), def: i32, at: &Vec3, radius: f32, held: impl Fn(Vec3) -> bool) -> bool {
    kept.0 == def && kept.1.d2(at) <= radius && !held(kept.1)
}

#[cfg(test)]
mod kept_site_tests {
    use super::kept_serves;
    use super::Vec3;

    /// v1a118 T3: the Vehicle Plant's kept place (3536,2720) lay in the reach of what had killed a frame there, was
    /// answered at 47 picks and dropped at each, and the team had no lab from 9:09 to the end
    #[test]
    fn a_kept_place_a_killer_holds_is_not_answered() {
        let (kept, home) = ((7, Vec3::new(3536.0, 0.0, 2720.0)), Vec3::new(3394.0, 0.0, 2851.0));
        assert!(!kept_serves(kept, 7, &home, 2000.0, |_| true));
        // the killer gone, or holding other ground, it is the place again: a kept site is not searched afresh
        assert!(kept_serves(kept, 7, &home, 2000.0, |p| p.x > 4000.0));
        // another lab's place, or one out of the radius asked, never is
        assert!(!kept_serves(kept, 8, &home, 2000.0, |_| false));
        assert!(!kept_serves(kept, 7, &home, 100.0, |_| false));
    }
}

#[cfg(test)]
mod water_stand_tests {
    use super::*;

    /// Three stands in a row from the builder: a stand that would shut ground in, or that is taken, gives way to the next
    #[test]
    fn a_stand_that_shuts_ground_in_is_passed_over() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let pts = [at(300.0), at(100.0), at(200.0)];
        assert_eq!(nearest_clear(&pts, at(0.0), |_| true, |p| p.x == 100.0).map(|p| p.x), Some(200.0));
        assert_eq!(nearest_clear(&pts, at(0.0), |p| p.x != 200.0, |p| p.x == 100.0).map(|p| p.x), Some(300.0));
        assert_eq!(nearest_clear(&pts, at(0.0), |_| true, |_| true).map(|p| p.x), None);
    }

    /// The opposite: a stand that shuts nothing in is taken where it is nearest, also right beside the last one (the
    /// Hooked winner packed two, 1415ee)
    #[test]
    fn the_nearest_stand_that_walls_nothing_is_kept() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        assert_eq!(nearest_clear(&[at(148.0), at(100.0)], at(0.0), |_| true, |_| false).map(|p| p.x), Some(100.0));
    }
}

#[cfg(test)]
mod door_tests {
    use super::*;

    const LAB: i32 = 1;
    const SOLAR: i32 = 2;

    /// An Advanced Vehicle Plant (9 squares of 16 a side) and a Solar Collector (5)
    fn defs() -> [Def; 2] {
        [
            Def { id: LAB, factory: true, xsize: 18, zsize: 18, ..Default::default() },
            Def { id: SOLAR, xsize: 10, zsize: 10, ..Default::default() },
        ]
    }

    /// The buildings our allies have up: (unit id, def, x, z, facing)
    fn world(allies: &[(i32, i32, f32, f32, i32)]) -> crate::world::World {
        let mut w = crate::world::World::default();
        for &(id, def, x, z, face) in allies {
            w.ally_bld.insert(id, (def, Vec3::new(x, 0.0, z)));
            if def == LAB {
                w.ally_face.insert(id, face);
            }
        }
        w
    }

    /// The owner's Angel Crossing game: an ally's Solar Collector at (5928,6568) is in the way of an Advanced Vehicle
    /// Plant at (5960,6728) whose door faces north, and of no other door of it
    #[test]
    fn an_allys_building_is_in_the_way_of_a_door() {
        let ds = defs();
        let w = world(&[(7, SOLAR, 5928.0, 6568.0, 0)]);
        let stand = standing(&w, |k| ds.iter().find(|d| d.id == k), |_| 0);
        let at = Vec3::new(5960.0, 0.0, 6728.0);
        assert_eq!(in_door(&stand, &lane(&ds[0], at, 2)), 1);
        for other in [0, 1, 3] {
            assert_eq!(in_door(&stand, &lane(&ds[0], at, other)), 0);
        }
    }

    /// An Advanced Vehicle Plant on (696,2248) facing east answers (699,2248), its model's middle. A Guard on (928,2272)
    /// begins where the plant's lane ends, so its door is free (runs/v1a93, 13:48: told as blocked); one a build step
    /// nearer does stand in it
    #[test]
    fn a_plants_door_is_read_from_its_base() {
        let ds = defs();
        let guard = Def { id: 5, xsize: 4, zsize: 4, ..Default::default() };
        let door = lane(&ds[0], Vec3::new(699.0, 0.0, 2248.0), 1);
        assert_eq!(in_door(&[(&guard, Vec3::new(928.0, 0.0, 2272.0), 0)], &door), 0);
        assert_eq!(in_door(&[(&guard, Vec3::new(912.0, 0.0, 2272.0), 0)], &door), 1);
    }

    /// A plant's door onto a step its units can't climb is taken last, and only for units that can't
    #[test]
    fn a_door_onto_a_step_comes_after_every_door_they_can_take() {
        // v1a200's plant: north 0.161 with the shorter walk, south 0.075; its cars take 0.109, a Bot Lab's bots 0.412
        let north = |max| door_key(Some(0.161), max, false, 0, 3000.0);
        let south = |max| door_key(Some(0.075), max, false, 2, 5000.0);
        assert!(south(0.109) < north(0.109));
        // bots climb it: the clearer, shorter way stands
        assert!(north(0.412) < south(0.412));
        // no step known (the ground isn't levelled): judged as before
        assert!(door_key(None, 0.109, false, 0, 1.0) < door_key(None, 0.109, false, 1, 0.0));
    }

    /// v1a228's Vehicle Plant in a crater whose rim no tank climbs is no site; one on the open ground is, and on an island, where
    /// home leads nowhere either, any is
    #[test]
    fn a_lab_goes_where_its_units_get_out() {
        assert!(!leads_out(false, || true));
        assert!(leads_out(true, || true));
        assert!(leads_out(false, || false));
    }

    /// v1a221 T3's Advanced Bot Lab at (728,136): north the map ends 64 from its door and its Telchine is 72 wide, south it is
    /// free. The opposite: a lab that makes only units 40 wide may face that edge, and one further in may face it with any
    #[test]
    fn a_door_onto_the_maps_edge_is_shut_for_what_cannot_pass() {
        let lab = Def { id: LAB, factory: true, xsize: 18, zsize: 18, ..Default::default() };
        let shut = |z: f32, face: i32, wide: f32| edge_shuts(&lane(&lab, Vec3::new(728.0, 0.0, z), face), face, (10240.0, 8192.0), wide);
        assert!(shut(136.0, 2, 72.0));
        assert!(!shut(136.0, 0, 72.0));
        assert!(!shut(136.0, 2, 40.0));
        assert!(!shut(400.0, 2, 72.0));
        assert!(door_key(None, 0.4, shut(136.0, 0, 72.0), 2, 9000.0) < door_key(None, 0.4, shut(136.0, 2, 72.0), 0, 1.0));
    }

    /// v1a215 T3's Bot Lab at (1888,3200): east, towards their base, opens onto the metal spot at (1984,3200), so any other
    /// side comes first, also with more in the way and a longer walk. The opposites: a spot beside the doorway changes
    /// nothing, and with metal before every door one is still taken
    #[test]
    fn a_door_onto_metal_comes_after_every_door_that_is_free() {
        let lab = Def { id: LAB, factory: true, xsize: 12, zsize: 12, ..Default::default() };
        let mex = Def { id: 6, xsize: 8, zsize: 8, ..Default::default() };
        let at = Vec3::new(1888.0, 0.0, 3200.0);
        let key = |face: i32, x: f32, z: f32, blocked: usize, path: f32| {
            let spots = [body(&mex, Vec3::new(x, 0.0, z), 0)];
            door_key(None, 0.4, metal_in_door(&spots, &lane(&lab, at, face)), blocked, path)
        };
        assert!(key(0, 1984.0, 3200.0, 1, 7000.0) < key(1, 1984.0, 3200.0, 0, 6500.0));
        assert!(key(1, 1984.0, 3296.0, 0, 6500.0) < key(0, 1984.0, 3296.0, 0, 7000.0));
        assert!(key(1, 1984.0, 3200.0, 0, 6500.0) < key(1, 1984.0, 3200.0, 1, 6500.0));
    }

    /// A plant whose units all fly has no door to keep free; one with a unit that drives has
    #[test]
    fn only_a_lab_whose_units_leave_over_the_ground_has_a_door() {
        let units = [
            Def { id: 3, mobile: true, flies: true, ..Default::default() },
            Def { id: 4, mobile: true, ..Default::default() },
        ];
        let find = |k: i32| units.iter().find(|d| d.id == k);
        let makes = |options: Vec<i32>| Def { factory: true, options, ..Default::default() };
        assert!(!has_door(&makes(vec![3]), find));
        assert!(has_door(&makes(vec![3, 4]), find));
    }

    /// The same lab as an ally's: its Guards' ground (6016,6544) and (5968,6608) is in its doorway, and the ground beside
    /// and behind it stays free to build on
    #[test]
    fn an_allys_doorway_is_kept_free_and_the_ground_about_it_is_not() {
        let ds = defs();
        let w = world(&[(7, LAB, 5960.0, 6728.0, 2)]);
        let doors = door_lanes(&standing(&w, |k| ds.iter().find(|d| d.id == k), |_| 0));
        let taken = |x: f32, z: f32| {
            let b = body(&ds[1], Vec3::new(x, 0.0, z), 0);
            doors.iter().any(|l| l.overlaps(&b))
        };
        assert!(taken(6016.0, 6544.0) && taken(5968.0, 6608.0));
        assert!(!taken(6080.0, 6728.0) && !taken(5960.0, 6848.0));
    }
}

#[cfg(test)]
mod ground_key_tests {
    use super::*;

    // one ground for every building asked in a frame (v1a274 T0 129:00: worked out 189 times in one), and a new one as soon as a claim,
    // a lab site, its facing or the lab asked for changes it
    #[test]
    fn a_site_ground_is_shared_until_what_it_reads_changes() {
        let (solar, wind) = (Def { id: 1, ..Default::default() }, Def { id: 2, ..Default::default() });
        let lab = |id| Def { id, factory: true, ..Default::default() };
        let site = |face| (9, 0.0, Vec3::new(64.0, 0.0, 64.0), face, String::new(), 0);
        let gens = (4, 7, -1);
        let k = ground_key(gens, &[site(0)], &[], &solar);
        assert_eq!(k, ground_key(gens, &[site(0)], &[], &wind));
        for other in [
            ground_key((5, 7, -1), &[site(0)], &[], &solar),
            ground_key((4, 8, -1), &[site(0)], &[], &solar),
            ground_key((4, 7, 3), &[site(0)], &[], &solar),
            ground_key(gens, &[], &[], &solar),
            ground_key(gens, &[site(1)], &[], &solar),
            ground_key(gens, &[site(0)], &[(Vec3::default(), 2)], &solar),
            ground_key(gens, &[site(0)], &[], &lab(3)),
        ] {
            assert_ne!(k, other);
        }
        assert_ne!(ground_key(gens, &[], &[], &lab(3)), ground_key(gens, &[], &[], &lab(4)));
    }
}

#[cfg(test)]
mod walls_tests {
    use super::*;

    // the whole-window flood `walls_in` was before the search from the taken corners: kept as the reference it must match
    fn walls_flood(blocks: &[Block], new: Block, w: i32) -> bool {
        let wf = w as f32 * 8.0;
        let blocks: Vec<Block> = blocks.iter().copied().filter(|r| !new.holds_centre(r)).collect();
        let win = chain_window(&blocks, new.rect, wf);
        let m = wf + 8.0;
        let win = Rect2 { x0: win.x0 - m, x1: win.x1 + m, z0: win.z0 - m, z1: win.z1 + m };
        let (gx0, gz0) = ((win.x0 / 8.0).floor() as i32, (win.z0 / 8.0).floor() as i32);
        let (nx, nz) = (((win.x1 / 8.0).ceil() as i32 - gx0).max(1) as usize, ((win.z1 / 8.0).ceil() as i32 - gz0).max(1) as usize);
        let near: Vec<&Block> = blocks.iter().filter(|r| r.overlaps(&win)).collect();
        if near.is_empty() {
            return false;
        }
        let stamp = |grid: &mut Vec<u8>, r: &Block| {
            let (bx, bz) = (((r.x0 / 8.0).round() as i32) - gx0, ((r.z0 / 8.0).round() as i32) - gz0);
            let i0 = (((r.x0 / 8.0).round() as i32) - gx0).max(0) as usize;
            let i1 = (((r.x1 / 8.0).round() as i32) - gx0).clamp(0, nx as i32) as usize;
            let j0 = (((r.z0 / 8.0).round() as i32) - gz0).max(0) as usize;
            let j1 = (((r.z1 / 8.0).round() as i32) - gz0).clamp(0, nz as i32) as usize;
            for j in j0..j1 {
                for i in i0..i1 {
                    if r.shape.blocks((i as i32 - bx) as usize, (j as i32 - bz) as usize) {
                        grid[j * nx + i] = 1;
                    }
                }
            }
        };
        let mut before = vec![0u8; nx * nz];
        for r in &near {
            stamp(&mut before, r);
        }
        let mut after = before.clone();
        stamp(&mut after, &new);
        let w = w as usize;
        if nx < w || nz < w {
            return false;
        }
        let fits = |grid: &Vec<u8>| -> Vec<bool> {
            let mut ok = vec![false; nx * nz];
            for j in 0..=nz - w {
                for i in 0..=nx - w {
                    ok[j * nx + i] = (0..w).all(|b| (0..w).all(|a| grid[(j + b) * nx + i + a] == 0));
                }
            }
            ok
        };
        let (ie, je) = (nx - w, nz - w);
        let reach = |ok: &Vec<bool>| -> Vec<bool> {
            let mut seen = vec![false; nx * nz];
            let mut q: Vec<(usize, usize)> = Vec::new();
            for j in 0..=je {
                for i in 0..=ie {
                    if (i == 0 || j == 0 || i == ie || j == je) && ok[j * nx + i] {
                        seen[j * nx + i] = true;
                        q.push((i, j));
                    }
                }
            }
            while let Some((i, j)) = q.pop() {
                for (a, b) in [(i.wrapping_sub(1), j), (i, j.wrapping_sub(1)), (i + 1, j), (i, j + 1)] {
                    if a <= ie && b <= je && ok[b * nx + a] && !seen[b * nx + a] {
                        seen[b * nx + a] = true;
                        q.push((a, b));
                    }
                }
            }
            seen
        };
        let (ok_b, ok_a) = (fits(&before), fits(&after));
        let (r_b, r_a) = (reach(&ok_b), reach(&ok_a));
        (0..nx * nz).any(|k| ok_a[k] && !r_a[k] && r_b[k])
    }

    /// A Solar Collector about (x, z) as the unit files give its yard (test helper)
    fn solar(x: f32, z: f32) -> Block {
        yarded("yyoyy yoooy ooooo yoooy yyoyy", 10, x, z)
    }

    /// A square building of `n` squares with the yard `yard` about (x, z) (test helper)
    fn yarded(yard: &str, n: i32, x: f32, z: f32) -> Block {
        let k = crate::build::Kind { xs: n, zs: n, yard: crate::build::parse_yard(yard, n, n), ..Default::default() }.shaped();
        Block { rect: sq(x, z, n as f32 * 4.0).rect, shape: k.shapes[0] }
    }

    /// The buildings about the Construction Vehicle and the commander before the Solar at (680,2680) went up (memory game
    /// n34_0, f=17033; test helper)
    fn n34_yard() -> Vec<Block> {
        vec![
            sq(784.0, 2464.0, 32.0),
            solar(840.0, 2568.0),
            solar(856.0, 2504.0),
            solar(744.0, 2584.0),
            solar(776.0, 2696.0),
            solar(648.0, 2440.0),
            sq(680.0, 2504.0, 24.0),
            solar(648.0, 2568.0),
            solar(584.0, 2680.0),
        ]
    }

    // n34_0: the Construction Vehicle (5 squares) stood over the corners of two Solars, and the Solar at (680,2680) shut it
    // in for minutes; drawn as whole rectangles the same site walls nothing in
    #[test]
    fn solar_corners_are_walked_over() {
        let yard = n34_yard();
        let new = solar(680.0, 2680.0);
        assert!(walls_in(&yard, new, 5));
        assert!(walls_flood(&yard, new, 5));
        assert!(may_wall(&yard, &wall_groups(&yard, 5), new, 5));
        let whole: Vec<Block> = yard.iter().map(|b| b.rect.into()).collect();
        assert!(!walls_in(&whole, new.rect.into(), 5));
    }

    // the opposite: ground only reached over a Solar's corners is no pocket. Four Solars about a walker of 2 squares, each
    // meeting the next at its corner: whole rectangles shut it in, the corners let it out. And a Solar away from the
    // yard, or beside one other alone, walls nothing
    #[test]
    fn corners_let_a_walker_out() {
        let ring = [(0.0, -64.0), (-64.0, 0.0), (0.0, 64.0)].map(|(x, z)| solar(1000.0 + x, 1000.0 + z));
        let last = solar(1064.0, 1000.0);
        assert!(!walls_in(&ring, last, 2));
        assert!(walls_in(&ring.map(|b| b.rect.into()), last.rect.into(), 2));
        assert!(!walls_in(&n34_yard(), solar(400.0, 2300.0), 5));
        assert!(!walls_in(&[solar(1000.0, 1000.0)], solar(1080.0, 1000.0), 5));
    }

    // the search agrees with the flood on generated bases: buildings of 2-6 squares set on a 16-elmo lattice (a fixed
    // sequence, the same every run), each new building tested at walker widths 2-7
    #[test]
    fn search_matches_flood() {
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut step = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut walled = 0;
        for _ in 0..400 {
            let n = 4 + (step() % 24) as usize;
            let mut blocks: Vec<Block> = Vec::new();
            for _ in 0..n {
                let (cx, cz) = (1000.0 + (step() % 24) as f32 * 16.0, 1000.0 + (step() % 24) as f32 * 16.0);
                let (hx, hz) = ((1 + step() % 3) as f32 * 8.0, (1 + step() % 3) as f32 * 8.0);
                // (every third a Solar, its corners open)
                blocks.push(if step() % 3 == 0 { solar(cx, cz) } else { Rect2 { x0: cx - hx, x1: cx + hx, z0: cz - hz, z1: cz + hz }.into() });
            }
            let new = blocks.pop().unwrap();
            for w in 2..=7 {
                let (a, b) = (walls_in(&blocks, new, w), walls_flood(&blocks, new, w));
                assert_eq!(a, b, "w={w} new={new:?} blocks={blocks:?}");
                walled += usize::from(b);
            }
            // every width at once, in one window (the widest's), as any width alone
            let ws: Vec<i32> = (2..=7).collect();
            assert_eq!(walls_any(&blocks, new, &ws), ws.iter().any(|&w| walls_flood(&blocks, new, w)), "new={new:?} blocks={blocks:?}");
        }
        assert!(walled > 0);
    }

    // an answer kept through grounds added (`read_holds`) is the answer asked afresh: generated bases as above, each with
    // up to 4 buildings more laid at once; the kept ones of both answers counted, so the test reads some of each
    #[test]
    fn kept_answers_hold() {
        let mut x: u64 = 0x2545_f491_4f6c_dd1d;
        let mut step = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let rect = |step: &mut dyn FnMut() -> u64| {
            let (cx, cz) = (1000.0 + (step() % 32) as f32 * 16.0, 1000.0 + (step() % 32) as f32 * 16.0);
            let (hx, hz) = ((1 + step() % 3) as f32 * 8.0, (1 + step() % 3) as f32 * 8.0);
            if step() % 3 == 0 {
                return solar(cx, cz);
            }
            Block::from(Rect2 { x0: cx - hx, x1: cx + hx, z0: cz - hz, z1: cz + hz })
        };
        let ws: Vec<i32> = (2..=7).collect();
        let (mut kept, mut kept_walled) = (0, 0);
        for _ in 0..3000 {
            let n = 4 + (step() % 28) as usize;
            let mut blocks: Vec<Block> = (0..n).map(|_| rect(&mut step)).collect();
            let new = blocks.pop().unwrap();
            let (w, read) = walls_read(&blocks, new, &ws.iter().map(|&w| Walker { w, pt: -1 }).collect::<Vec<_>>(), None);
            let Some(rd) = read else { continue };
            let added: Vec<Block> = (0..1 + step() % 4).map(|_| rect(&mut step)).collect();
            let after: Vec<Block> = blocks.iter().chain(added.iter()).copied().collect();
            // the window read off the chains is the one followed building by building, for any width
            for w in [3, 7] {
                let rest: Vec<Block> = after.iter().copied().filter(|r| !new.holds_centre(r)).collect();
                assert_eq!(format!("{:?}", Chains::new(&after, w).window(&after, new.rect)), format!("{:?}", chain_window(&rest, new.rect, w as f32 * 8.0)));
            }
            if read_holds(&rd, new.rect, &after, &added, &Chains::new(&after, 7)) {
                assert_eq!(walls_any(&after, new, &ws), w, "new={new:?} blocks={blocks:?} added={added:?}");
                kept += 1;
                kept_walled += usize::from(w);
            }
        }
        assert!(kept > 100 && kept_walled > 0, "kept {kept}, walled {kept_walled}");
    }

    /// A rectangle from its edges (test helper).
    fn r(x0: f32, x1: f32, z0: f32, z1: f32) -> Block {
        Rect2 { x0, x1, z0, z1 }.into()
    }

    // v1a07: the commander at (1349,2619) ringed by its own Solars; the second, A, whose body meets E's at a corner, shut
    // 7 corners a commander (6 squares) could stand on
    #[test]
    fn v1a07_corner_neighbour_walls() {
        let lab = r(1440.0, 1536.0, 2672.0, 2768.0);
        let c = r(1360.0, 1424.0, 2688.0, 2752.0);
        let d = r(1248.0, 1328.0, 2608.0, 2688.0);
        let e = r(1312.0, 1392.0, 2512.0, 2592.0);
        let a = r(1376.0, 1456.0, 2576.0, 2656.0);
        assert!(!walls_in(&[c, d, lab], e, 6));
        assert!(walls_in(&[c, d, e, lab], a, 6));
        assert!(walls_flood(&[c, d, e, lab], a, 6));
    }

    /// A square of half side `half` about (x, z) (test helper).
    fn sq(x: f32, z: f32, half: f32) -> Block {
        Rect2 { x0: x - half, x1: x + half, z0: z - half, z1: z + half }.into()
    }

    // sim self125/126: Solars (10 squares) about the extractor at (1152,1712), the fourth closing 49 squares a commander
    // (6 squares) could stand on
    #[test]
    fn fourth_solar_of_a_ring_walls() {
        let ring = vec![sq(1152.0, 1712.0, 32.0), sq(1080.0, 1784.0, 40.0), sq(1000.0, 1864.0, 40.0), sq(1176.0, 1864.0, 40.0)];
        assert!(walls_in(&ring, sq(1080.0, 1960.0, 40.0), 6));
        assert!(may_wall(&ring, &wall_groups(&ring, 6), sq(1080.0, 1960.0, 40.0), 6));
        assert!(!may_wall(&ring, &wall_groups(&ring, 6), sq(1400.0, 2400.0, 40.0), 6));
        assert!(!walls_in(&ring[..2], sq(1000.0, 1864.0, 40.0), 6));
        assert!(!walls_in(&ring, sq(1400.0, 2400.0, 40.0), 6));
    }
}

#[cfg(test)]
mod land_walls_tests {
    use super::super::ground::{Ground, Mover};
    use super::*;

    /// The map's side in slope squares (16 elmos)
    const W: usize = 128;

    /// Flat land with a cliff on the slope squares `cliff` names, which move type 1 can't climb and move type 2 can
    fn land(cliff: &dyn Fn(usize, usize) -> bool) -> Ground {
        let slope = (0..W * W).map(|i| if cliff(i % W, i / W) { 0.6 } else { 0.0 }).collect();
        let m = |max_slope| Mover { max_slope, max_depth: 20.0, min_water: f32::NEG_INFINITY, ..Default::default() };
        Ground::new(slope, W, &[], [(1, m(0.5)), (2, m(0.9))].into_iter().collect())
    }

    /// A building's ground from its edges
    fn b(x0: f32, x1: f32, z0: f32, z1: f32) -> Block {
        Block::from(Rect2 { x0, x1, z0, z1 })
    }

    /// A vehicle 5 squares wide of move type 1
    const CAR: [Walker; 1] = [Walker { w: 5, pt: 1 }];

    /// The cliff west of Pinewood Derby's pocket, north to south at x 960-992
    fn strip(x: usize, _: usize) -> bool {
        (60..62).contains(&x)
    }

    /// The pocket's buildings: north and south of it, each up to the cliff; the one east of them closes it
    fn pocket() -> ([Block; 2], Block) {
        ([b(992.0, 1136.0, 896.0, 960.0), b(992.0, 1136.0, 1088.0, 1152.0)], b(1136.0, 1200.0, 896.0, 1152.0))
    }

    /// The owner's Pinewood Derby game (2026-12-24, 11:14): a cliff on one side and our buildings on the other three shut
    /// builders in to the end. Neither the cliff nor the buildings close it alone
    #[test]
    fn a_cliff_closes_a_ring() {
        let (two, last) = pocket();
        assert!(walls_read(&two, last, &CAR, Some(&land(&strip))).0);
        assert!(!walls_read(&two, last, &CAR, None).0, "the buildings alone are open: what the old test read");
        assert!(!walls_read(&two, last, &CAR, Some(&land(&|_, _| false))).0);
        // a kind that climbs the cliff walks out over it
        assert!(!walls_read(&two, last, &[Walker { w: 5, pt: 2 }], Some(&land(&strip))).0);
    }

    /// T1's start on Angel Crossing (v1a195, 6:35) in small: a pocket between cliffs, open to the north alone, that reaches
    /// 1,300 elmos south. Two buildings stand in its mouth and the third closes it; followed 512 elmos it read open.
    /// The opposite, `through`: the same valley open at its south end too, where the way round is just as long
    #[test]
    fn a_deep_pocket_is_followed_to_its_end() {
        let valley = |through: bool| move |x: usize, z: usize| z >= 32 && z < 116 && ([38, 39, 60, 61].contains(&x) || (!through && z >= 114 && (38..62).contains(&x)));
        let sides = [b(624.0, 736.0, 480.0, 560.0), b(864.0, 976.0, 480.0, 560.0)];
        let last = b(736.0, 864.0, 480.0, 560.0);
        let (shut, read) = walls_read(&sides, last, &CAR, Some(&land(&valley(false))));
        assert!(shut, "the pocket reads open");
        assert!(read.unwrap().shut > 4000, "all of it is shut");
        assert!(!walls_read(&sides, last, &CAR, Some(&land(&valley(true)))).0, "it is walked out of to the south");
        // half of the mouth left open is a way out
        assert!(!walls_read(&sides, b(800.0, 864.0, 480.0, 560.0), &CAR, Some(&land(&valley(false)))).0);
    }

    /// A site a search tries is refused where the way round is longer than the near look, and read no further than it (the
    /// whole map was: 38 s of T2's walls in v1a210 to 25:00). A place that can't be moved is still told apart, and a site
    /// that leaves half the mouth open is taken by both
    #[test]
    fn one_site_of_many_is_not_asked_over_the_whole_map() {
        let valley = |x: usize, z: usize| (32..116).contains(&z) && [38, 39, 60, 61].contains(&x);
        let sides = [b(624.0, 736.0, 480.0, 560.0), b(864.0, 976.0, 480.0, 560.0)];
        let g = land(&valley);
        let (whole, half) = (b(736.0, 864.0, 480.0, 560.0), b(800.0, 864.0, 480.0, 560.0));
        let (near, read) = walls_near(&sides, whole, &CAR, Some(&g), None);
        assert!(near && !walls_read(&sides, whole, &CAR, Some(&g)).0, "{read:?}");
        assert!(read.unwrap().read.z1 < 1800.0, "the valley was followed to its south end");
        assert!(!walls_near(&sides, half, &CAR, Some(&g), None).0);
    }

    /// Finding a deep pocket shut takes work of the pocket's size, not of the map's: the open land was flooded to its end,
    /// 243 ms an ask (v1a203 to 14:40). The opposite: the pocket itself is still followed whole
    #[test]
    fn the_open_land_is_not_flooded() {
        let valley = |x: usize, z: usize| (32..116).contains(&z) && ([38, 39, 60, 61].contains(&x) || (z >= 114 && (38..62).contains(&x)));
        let sides = [b(624.0, 736.0, 480.0, 560.0), b(864.0, 976.0, 480.0, 560.0)];
        let g = land(&valley);
        let (shut, read) = walls_read(&sides, b(736.0, 864.0, 480.0, 560.0), &CAR, Some(&g));
        let (read, (w, _)) = (read.unwrap(), g.size());
        assert!(shut && read.read.z1 >= 1800.0, "the pocket is followed to its south end: {read:?}");
        assert!(read.read.x1 - read.read.x0 < w, "the land outside is read from side to side: {read:?}");
    }

    /// T1's Advanced Vehicle Plant in v1a198 (23:20): a way out just as wide as the unit is none. The opposite: a square
    /// more is one
    #[test]
    fn a_way_out_is_wider_than_the_unit() {
        let cliffs = |x: usize, z: usize| (32..116).contains(&z) && ([38, 39, 60, 61].contains(&x) || (z >= 114 && (38..62).contains(&x)));
        let sides = [b(624.0, 736.0, 480.0, 560.0), b(864.0, 976.0, 480.0, 560.0)];
        // the third building leaves a gap of `gap` elmos to the one east of it, the pocket's only way out
        let shut = |gap: f32, k: Walker| walls_read(&sides, b(736.0, 864.0 - gap, 480.0, 560.0), &[k], Some(&land(&cliffs))).0;
        assert!(shut(40.0, Walker::with_room(5, 1)), "40 elmos for a unit of 40");
        assert!(!shut(48.0, Walker::with_room(5, 1)), "a square more");
        assert!(!shut(40.0, CAR[0]), "as it was read before");
    }

    /// The opposite: a way out as wide as the vehicle is left, or the building only stands along the cliff
    #[test]
    fn a_way_out_by_a_cliff_is_no_wall() {
        let ([north, _], last) = pocket();
        let g = land(&strip);
        let south = b(1032.0, 1136.0, 1088.0, 1152.0);
        assert!(!walls_read(&[north, south], last, &CAR, Some(&g)).0, "40 elmos between the cliff and the south building");
        // (the engine asks the slope under its middle only, so its side may hang over the cliff: 24 elmos are enough)
        let shut = b(1008.0, 1136.0, 1088.0, 1152.0);
        assert!(walls_read(&[north, shut], last, &CAR, Some(&g)).0, "16 elmos: no way for 5 squares");
        assert!(!walls_read(&[], b(992.0, 1056.0, 960.0, 1024.0), &CAR, Some(&g)).0, "a building at the cliff's foot");
        assert!(!walls_read(&[north], b(992.0, 1136.0, 832.0, 896.0), &CAR, Some(&g)).0, "a row along the cliff");
    }

    /// A building's ground from its middle and its sides in squares
    fn at(x: f32, z: f32, side: f32) -> Block {
        b(x - side * 4.0, x + side * 4.0, z - side * 4.0, z + side * 4.0)
    }

    /// Whether a building closes ground off among `blocks`, by the quick question and then the full one, as `site` asks
    fn shuts(blocks: &[Block], new: Block) -> bool {
        may_wall(blocks, &wall_groups(blocks, 5), new, 5) && walls_read(blocks, new, &CAR, None).0
    }

    /// The owner's Angel Crossing game (2026-12-24), the buildings as they stood. 10:06: our Wind Turbine at (6504,7064)
    /// shut our Commander in until 28:32, with an ally's Dragon's Maw at (6464,6960) and Wind Turbines in the ring. 10:30: an
    /// ally's Guard at (6016,6544) shut two Advanced Construction Vehicles in until 21:09, the far end of their corridor
    /// closed by a third one's Vehicle Plant. Read among one team's own
    /// buildings, as each of us did, both are open
    #[test]
    fn allies_buildings_close_a_ring() {
        let ours = [
            at(6408.0, 6840.0, 6.0), at(6344.0, 7016.0, 6.0), at(6568.0, 6904.0, 6.0), at(6344.0, 6920.0, 6.0),
            at(6464.0, 6864.0, 8.0), at(6440.0, 6920.0, 6.0), at(6440.0, 7016.0, 6.0), at(6632.0, 6824.0, 6.0),
            at(6536.0, 7016.0, 6.0), at(6568.0, 6840.0, 6.0), at(6392.0, 7064.0, 6.0), at(6616.0, 7064.0, 6.0),
        ];
        let allies = [
            at(6272.0, 7040.0, 4.0), at(6688.0, 6912.0, 12.0), at(6464.0, 6960.0, 4.0), at(6696.0, 7000.0, 6.0),
            at(6632.0, 7016.0, 6.0), at(6584.0, 6984.0, 6.0), at(6440.0, 7208.0, 6.0),
        ];
        let turbine = at(6504.0, 7064.0, 6.0);
        assert!(!shuts(&ours, turbine), "our own buildings leave a way out: what the old test read");
        let all = [&ours[..], &allies[..]].concat();
        assert!(shuts(&all, turbine));
        // the opposite: a build step further off, with the way out left, it may stand
        assert!(!shuts(&all, at(6504.0, 7160.0, 6.0)));

        let theirs = [at(5920.0, 6352.0, 8.0)];
        let others = [
            at(5960.0, 6728.0, 18.0), at(6152.0, 6696.0, 6.0), at(6248.0, 6584.0, 6.0), at(6088.0, 6616.0, 6.0),
            at(6240.0, 6784.0, 12.0), at(6248.0, 6504.0, 6.0), at(6168.0, 6584.0, 6.0), at(6136.0, 6776.0, 6.0),
            at(6168.0, 6632.0, 6.0), at(6168.0, 6504.0, 6.0), at(6000.0, 6336.0, 4.0), at(5960.0, 6440.0, 6.0),
            at(6000.0, 6400.0, 4.0), at(5920.0, 6320.0, 4.0), at(5808.0, 6416.0, 4.0), at(5816.0, 6568.0, 10.0),
            at(5928.0, 6568.0, 10.0), at(5768.0, 6488.0, 6.0), at(5864.0, 6440.0, 6.0), at(5832.0, 6680.0, 6.0),
            at(5864.0, 6728.0, 6.0), at(5728.0, 6672.0, 12.0),
        ];
        let guard = at(6016.0, 6544.0, 4.0);
        assert!(!shuts(&theirs, guard));
        assert!(shuts(&[&theirs[..], &others[..]].concat(), guard));
    }

    /// Angel Crossing 10:06 to 28:32 (2026-12-24): our Commander behind our own Wind Turbine. It is the builder that is
    /// shut in, and that turbine lets it out. The opposite: with the turbine not there it walks off, so a site it can't
    /// get to is the site's fault; and its own kind of ground alone, no building about, shuts nobody in
    #[test]
    fn a_builder_shut_in_is_told_from_a_site_shut() {
        let ring = [
            at(6408.0, 6840.0, 6.0), at(6344.0, 7016.0, 6.0), at(6568.0, 6904.0, 6.0), at(6344.0, 6920.0, 6.0),
            at(6464.0, 6864.0, 8.0), at(6440.0, 6920.0, 6.0), at(6440.0, 7016.0, 6.0), at(6632.0, 6824.0, 6.0),
            at(6536.0, 7016.0, 6.0), at(6568.0, 6840.0, 6.0), at(6392.0, 7064.0, 6.0), at(6616.0, 7064.0, 6.0),
            at(6272.0, 7040.0, 4.0), at(6688.0, 6912.0, 12.0), at(6464.0, 6960.0, 4.0), at(6696.0, 7000.0, 6.0),
            at(6632.0, 7016.0, 6.0), at(6584.0, 6984.0, 6.0), at(6440.0, 7208.0, 6.0), at(6504.0, 7064.0, 6.0),
        ];
        // the map's side of `W` squares is short of this place: the same buildings, moved onto it
        let (dx, dz) = (-5600.0, -6000.0);
        let on = |v: &[Block]| -> Vec<Block> {
            v.iter().map(|r| b(r.x0 + dx, r.x1 + dx, r.z0 + dz, r.z1 + dz)).collect()
        };
        let (g, com) = (land(&|_, _| false), Vec3::new(6495.0 + dx, 0.0, 6992.0 + dz));
        let pen = shut_in(&g, CAR[0], com, &on(&ring)).expect("the Commander can't get out");
        assert!(pen.doors.contains(&(ring.len() - 1)), "the turbine lets it out: {:?}", pen.doors);
        assert!(pen.holds(com));
        // jobs beside it are in its reach, one across the base is not
        assert!(pen.reaches(com, 100.0) && !pen.reaches(Vec3::new(com.x + 900.0, 0.0, com.z), 145.0));
        assert_eq!(shut_in(&g, CAR[0], com, &on(&ring[..ring.len() - 1])), None);
        assert_eq!(shut_in(&g, CAR[0], com, &[]), None);
    }

    /// A cliff is the pen's other side as it is a ring's (Pinewood Derby 11:14), and none of it is a door
    #[test]
    fn a_builder_between_a_cliff_and_buildings_is_shut_in() {
        let (two, last) = pocket();
        let (all, inside) = ([two[0], two[1], last], Vec3::new(1060.0, 0.0, 1024.0));
        let pen = shut_in(&land(&strip), CAR[0], inside, &all).expect("shut in");
        assert_eq!(pen.doors, vec![0, 1, 2]);
        // a kind that climbs the cliff is out
        assert_eq!(shut_in(&land(&strip), Walker { w: 5, pt: 2 }, inside, &all), None);
    }

    /// The map's edge is a wall as a cliff is
    #[test]
    fn the_maps_edge_closes_a_ring() {
        let two = [b(0.0, 144.0, 896.0, 960.0), b(0.0, 144.0, 1088.0, 1152.0)];
        let g = land(&|_, _| false);
        assert!(walls_read(&two, b(144.0, 208.0, 896.0, 1152.0), &CAR, Some(&g)).0);
        assert!(!walls_read(&two, b(144.0, 208.0, 896.0, 1024.0), &CAR, Some(&g)).0);
    }

    /// A site by a cliff is asked in full, one in the open is not (`Brain::may_shut`)
    #[test]
    fn a_site_by_a_cliff_is_asked() {
        let g = land(&strip);
        assert!(by_cliff(&g, b(1008.0, 1072.0, 960.0, 1024.0).rect, &CAR, 5));
        assert!(!by_cliff(&g, b(1200.0, 1264.0, 960.0, 1024.0).rect, &CAR, 5));
    }

    /// The plain answer over the whole map: some ground joined to the map's far corner before `new` is not after it
    fn plain(blocks: &[Block], new: Block, k: Walker, g: &Ground) -> bool {
        let n = 2 * W;
        let w = k.w as usize;
        let stands = g.stander(k.pt).expect("a known move type");
        let reached = |all: &[Block]| {
            let mut full = vec![false; n * n];
            for r in all {
                for j in (r.z0 / 8.0) as usize..(r.z1 / 8.0) as usize {
                    for i in (r.x0 / 8.0) as usize..(r.x1 / 8.0) as usize {
                        full[j * n + i] = true;
                    }
                }
            }
            let fits = |i: usize, j: usize| {
                stands((i + w / 2) as i32, (j + w / 2) as i32) && (j..j + w).all(|v| (i..i + w).all(|u| !full[v * n + u]))
            };
            let fit: Vec<bool> = (0..n * n).map(|c| c % n + w <= n && c / n + w <= n && fits(c % n, c / n)).collect();
            let mut met = vec![false; n * n];
            met[0] = true;
            let mut todo = vec![0usize];
            while let Some(c) = todo.pop() {
                let (i, j) = (c % n, c / n);
                for (u, v) in [(i.wrapping_sub(1), j), (i + 1, j), (i, j.wrapping_sub(1)), (i, j + 1)] {
                    if u < n && v < n && !met[v * n + u] && fit[v * n + u] {
                        met[v * n + u] = true;
                        todo.push(v * n + u);
                    }
                }
            }
            (fit, met)
        };
        let with: Vec<Block> = blocks.iter().copied().chain([new]).collect();
        let (_, before) = reached(blocks);
        let (fit, after) = reached(&with);
        (0..n * n).any(|c| before[c] && fit[c] && !after[c])
    }

    /// The search agrees with the plain answer on 400 bases drawn by a fixed sequence among cliffs
    #[test]
    fn the_search_matches_the_plain_answer_among_cliffs() {
        let mut s = 7u32;
        let mut step = || {
            s = s.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (s >> 16) as usize
        };
        let (mut shut, mut open) = (0, 0);
        for _ in 0..400 {
            let cliffs: Vec<(usize, usize, usize, usize)> =
                (0..5).map(|_| (56 + step() % 14, 56 + step() % 14, 1 + step() % 8, 1 + step() % 8)).collect();
            let g = land(&|x, z| cliffs.iter().any(|c| (c.0..c.0 + c.2).contains(&x) && (c.1..c.1 + c.3).contains(&z)));
            let mut all: Vec<Block> = Vec::new();
            for _ in 0..12 {
                let (x, z) = ((112 + step() % 32) as f32 * 8.0, (112 + step() % 32) as f32 * 8.0);
                let r = b(x, x + (2 + step() % 7) as f32 * 8.0, z, z + (2 + step() % 7) as f32 * 8.0);
                // buildings never stand on one another
                if all.iter().any(|o| o.overlaps(&r)) {
                    continue;
                }
                let k = Walker { w: 2 + (step() % 4) as i32, pt: 1 };
                let want = plain(&all, r, k, &g);
                assert_eq!(walls_read(&all, r, &[k], Some(&g)).0, want, "new={r:?} walker={k:?} all={all:?} cliffs={cliffs:?}");
                if want { shut += 1 } else { open += 1 }
                all.push(r);
            }
        }
        assert!(shut > 50 && open > 50, "shut {shut}, open {open}");
    }

    /// A Solar Collector's body as the engine has it at (x, z): 10 squares a side, its corners of 2 squares open
    fn solar(x: f32, z: f32) -> Block {
        let open = (0..100).map(|i| (i % 10 < 2 || i % 10 > 7) && (i / 10 < 2 || i / 10 > 7)).collect();
        Block { rect: Rect2 { x0: x - 40.0, x1: x + 40.0, z0: z - 40.0, z1: z + 40.0 }, shape: crate::build::Shape::of(10, open) }
    }

    /// v1a105 f=3827: a Solar Collector ordered at (1304,1800), two squares off another both ways, left one place a 6-wide
    /// walker could stand and no way out. The quick test took two buildings alone for harmless and never asked the flood.
    /// Two full bodies set the same way close nothing, and are still spared it
    #[test]
    fn two_cut_corners_close_a_nook() {
        let full = |x: f32, z: f32| b(x - 40.0, x + 40.0, z - 40.0, z + 40.0);
        let one = [solar(1320.0, 1992.0)];
        let near = solar(1416.0, 1896.0);
        assert!(walls_any(&one, near, &[6]));
        assert!(may_wall(&one, &wall_groups(&one, 6), near, 6));
        let one = [full(1320.0, 1992.0)];
        let near = full(1416.0, 1896.0);
        assert!(!walls_any(&one, near, &[6]));
        assert!(!may_wall(&one, &wall_groups(&one, 6), near, 6));
    }

    /// Two walls that each end at the land are closed by the building that joins them, far from any cliff itself (v1a98,
    /// the anti-air tower at (840,472): 260 squares shut in). One such wall made longer closes nothing
    #[test]
    fn a_building_joining_two_walls_that_end_at_the_land_is_asked() {
        let gr = land(&strip);
        let walls = [b(992.0, 1240.0, 896.0, 960.0), b(992.0, 1240.0, 1088.0, 1152.0)];
        let gate = b(1240.0, 1304.0, 896.0, 1152.0);
        let groups = wall_groups(&walls, 5);
        let lands = |k: usize| walls.iter().zip(&groups).any(|(r, &i)| i == k && by_cliff(&gr, r.rect, &CAR, 5));
        assert!(!may_wall(&walls, &groups, gate, 5) && !by_cliff(&gr, gate.rect, &CAR, 5));
        assert!(walls_read(&walls, gate, &CAR, Some(&gr)).0);
        assert!(joins_by_land(&walls, &groups, gate.rect, 5, &lands));
        assert!(!joins_by_land(&walls, &groups, b(1240.0, 1304.0, 896.0, 960.0).rect, 5, &lands));
    }

    /// What stands and what is only planned are kept apart, and a plan out of reach asks nothing twice (v1a105 f=46563: a
    /// claim never built had closed the pocket, so the Wind Turbine that really closed it passed)
    #[test]
    fn a_plan_does_not_answer_for_what_stands() {
        let gr = land(&strip);
        // two walls out from the cliff, a plan across the way between them, and the building across it just outside the plan
        let walls = [b(992.0, 1264.0, 896.0, 960.0), b(992.0, 1264.0, 1088.0, 1152.0)];
        let gr2 = Grounds::new(vec![walls[0], walls[1], b(1136.0, 1200.0, 960.0, 1088.0)], 2);
        let new = b(1200.0, 1264.0, 960.0, 1088.0);
        // the plan has shut the pocket already, so among all the building adds nothing
        assert!(!walls_read(&gr2.blocks, new, &CAR, Some(&gr)).0);
        assert!(walls_read(&gr2.blocks[..gr2.stand], new, &CAR, Some(&gr)).0);
        let reach = Rect2 { x0: new.x0 - 40.0, x1: new.x1 + 40.0, z0: new.z0 - 40.0, z1: new.z1 + 40.0 };
        assert!(gr2.planned_in(&reach));
        assert!(!gr2.planned_in(&Rect2 { x0: 0.0, x1: 64.0, z0: 0.0, z1: 64.0 }));
        assert_ne!(gr2.key, gr2.stand_key);
    }
}

#[cfg(test)]
mod touching_tests {
    use super::*;

    /// A Solar Collector's body (5 squares of 16 a side) at (x, z)
    fn solar(x: f32, z: f32) -> Block {
        Block { rect: Rect2 { x0: x - 40.0, x1: x + 40.0, z0: z - 40.0, z1: z + 40.0 }, shape: Default::default() }
    }

    /// Solars set one after another from one stand, each at the first site `ok` takes
    fn base(n: usize, at: Vec3, reach: f32, ok: impl Fn(Vec3) -> bool) -> Vec<Block> {
        let mut v = vec![solar(1000.0, 1000.0)];
        while v.len() < n {
            let Some(p) = touching(&v, (10, 10), at, reach).into_iter().find(|&p| ok(p)) else { break };
            v.push(solar(p.x, p.z));
        }
        v
    }

    /// Nine Solars from one stand make a full block of three by three, no ground lost between them: the owner's
    /// Pinewood Derby game had ours 32 elmos and more apart
    #[test]
    fn buildings_stand_edge_to_edge_in_a_block() {
        let v = base(9, Vec3::new(1000.0, 0.0, 1000.0), 200.0, |_| true);
        assert_eq!(v.len(), 9);
        let x0 = v.iter().map(|b| b.x0).fold(f32::MAX, f32::min);
        let x1 = v.iter().map(|b| b.x1).fold(f32::MIN, f32::max);
        let z0 = v.iter().map(|b| b.z0).fold(f32::MAX, f32::min);
        let z1 = v.iter().map(|b| b.z1).fold(f32::MIN, f32::max);
        assert_eq!((x1 - x0) * (z1 - z0), 9.0 * 80.0 * 80.0);
    }

    /// The opposite: ground that has to stay free (a door lane, a metal spot) is never built on for the sake of touching,
    /// and nothing is sought past the builder's reach
    #[test]
    fn a_lane_beside_a_building_stays_free() {
        let lane = Rect2 { x0: 1040.0, x1: 1200.0, z0: 900.0, z1: 1100.0 };
        let ok = |p: Vec3| !lane.overlaps(&solar(p.x, p.z).rect);
        let v = base(9, Vec3::new(1000.0, 0.0, 1000.0), 200.0, ok);
        assert_eq!(v.len(), 9);
        assert!(!v.iter().any(|b| b.overlaps(&lane)));
        assert!(touching(&v[..1], (10, 10), Vec3::new(1000.0, 0.0, 1000.0), 79.0).is_empty());
    }
}
