//! The map's metal as the engine extracts it, shared by the brain and the world model (`play.rs`).
//!
//! The layer is the engine's metal map (`Map_getResourceMapRaw`, read once: a fixed fact), one value per metal square of
//! 16 elmos (`METAL_MAP_SQUARE_SIZE`, two heightmap squares). An extractor takes every square whose centre lies strictly
//! inside its range (Recoil `CExtractorBuilding::SetExtractionRangeAndDepth`: `sqrCenterDistance < Square(range)`).
//!
//! Why: the engine's spot list (`Map_getResourceMapSpotsPositions`) puts each spot off its metal (Comet Catcher Remake
//! 1.8: all 80 at (-40,-72) from the middle of their patch), and a player stands an extractor anywhere it still takes the
//! whole patch, at the edge nearest where they come from: of the same-map players' 173 extractor places, 31 on the
//! middle, the rest ~93 out toward their base (`tools/map_metal.py`, runs/replays.db, 2026-12-07); the winner 18a2046b's
//! first extractors at (944,2448) and (800,2464), 114 and 170 from their start, where the engine's spots were 266 and 290.

/// a metal square, in elmos (engine fact)
pub const SQ: f32 = 16.0;

#[derive(Clone, Default, Debug)]
pub struct Layer {
    pub w: usize,
    pub h: usize,
    pub m: Vec<i16>,
}

/// One patch of metal: its squares (centre x, centre z, metal) and the middle of its box (where BAR's spot finder puts the
/// spot, `api_resource_spot_finder.lua` GetSpotsMetal: `(minX + maxX) / 2`)
#[derive(Clone, Default, Debug)]
pub struct Patch {
    pub squares: Vec<(f32, f32, f32)>,
    pub mid: (f32, f32),
}

impl Patch {
    pub fn worth(&self) -> f32 {
        self.squares.iter().map(|s| s.2).sum()
    }
    /// the patch's metal an extractor of range `r` at (x, z) takes
    pub fn taken(&self, x: f32, z: f32, r: f32) -> f32 {
        self.squares.iter().filter(|s| (s.0 - x).powi(2) + (s.1 - z).powi(2) < r * r).map(|s| s.2).sum()
    }
    /// does an extractor of range `r` at (x, z) take every square of the patch
    pub fn whole(&self, x: f32, z: f32, r: f32) -> bool {
        self.squares.iter().all(|s| (s.0 - x).powi(2) + (s.1 - z).powi(2) < r * r)
    }
    /// The place nearest `from` on the way from the patch's middle that still takes the whole patch, put on the build grid
    /// by `snap`: where a player stands an extractor (the way from where they come, no step further than the metal
    /// needs). The places that take the whole patch are the common part of discs around its squares, so convex: along
    /// the line from the middle they are one stretch, found by halving (a fixed count: 2^-12 of the way, under an elmo
    /// on any map). None when even the middle does not take it all.
    pub fn near_edge(&self, from: (f32, f32), r: f32, snap: &dyn Fn(f32, f32) -> (f32, f32)) -> Option<(f32, f32)> {
        let (cx, cz) = self.mid;
        let at = |t: f32| (cx + (from.0 - cx) * t, cz + (from.1 - cz) * t);
        if !self.whole(cx, cz, r) {
            return None;
        }
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        if self.whole(from.0, from.1, r) {
            lo = 1.0;
        } else {
            for _ in 0..12 {
                let t = (lo + hi) / 2.0;
                let p = at(t);
                if self.whole(p.0, p.1, r) {
                    lo = t;
                } else {
                    hi = t;
                }
            }
        }
        // the grid moves a place by up to half a build square each way: step back toward the middle until it holds
        let steps = 12;
        (0..=steps).map(|k| lo * (steps - k) as f32 / steps as f32).map(at).map(|p| snap(p.0, p.1)).find(|p| self.whole(p.0, p.1, r))
    }
}

impl Layer {
    pub fn is_empty(&self) -> bool {
        self.m.is_empty() || self.w == 0
    }
    fn at(&self, x: usize, z: usize) -> i16 {
        self.m.get(z * self.w + x).copied().unwrap_or(0)
    }
    /// The patch whose metal lies nearest (x, z) within `reach`: its squares joined in a row or across rows, diagonals
    /// included (BAR's spot finder joins a strip to the one above when they touch within one square). None when no
    /// metal lies within `reach`.
    pub fn patch(&self, x: f32, z: f32, reach: f32) -> Option<Patch> {
        if self.is_empty() {
            return None;
        }
        let sq = |v: f32, n: usize| ((v / SQ).floor().max(0.0) as usize).min(n.saturating_sub(1));
        let (x0, x1, z0, z1) = (sq(x - reach, self.w), sq(x + reach, self.w), sq(z - reach, self.h), sq(z + reach, self.h));
        let mid = |i: usize| (i as f32 + 0.5) * SQ;
        let seed = (z0..=z1)
            .flat_map(|j| (x0..=x1).map(move |i| (i, j)))
            .filter(|&(i, j)| self.at(i, j) > 0)
            .map(|(i, j)| ((mid(i) - x).powi(2) + (mid(j) - z).powi(2), i, j))
            .filter(|s| s.0 < reach * reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = vec![(seed.1, seed.2)];
        seen.insert((seed.1, seed.2));
        let mut squares = Vec::new();
        let (mut ax, mut bx, mut az, mut bz) = (usize::MAX, 0, usize::MAX, 0);
        while let Some((i, j)) = stack.pop() {
            squares.push((mid(i), mid(j), self.at(i, j) as f32));
            ax = ax.min(i);
            bx = bx.max(i);
            az = az.min(j);
            bz = bz.max(j);
            for dj in -1i32..=1 {
                for di in -1i32..=1 {
                    let (ii, jj) = (i as i32 + di, j as i32 + dj);
                    if ii < 0 || jj < 0 || ii as usize >= self.w || jj as usize >= self.h {
                        continue;
                    }
                    let k = (ii as usize, jj as usize);
                    if self.at(k.0, k.1) > 0 && seen.insert(k) {
                        stack.push(k);
                    }
                }
            }
        }
        Some(Patch { squares, mid: ((ax + bx + 1) as f32 * SQ / 2.0, (az + bz + 1) as f32 * SQ / 2.0) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Comet Catcher Remake 1.8's patch by the west start: 4x4 squares less the corners (12, 255 each)
    fn ring() -> Layer {
        let (w, h) = (80usize, 180usize);
        let mut m = vec![0i16; w * h];
        for j in 146..150 {
            for i in 57..61 {
                let corner = (i == 57 || i == 60) && (j == 146 || j == 149);
                if !corner {
                    m[j * w + i] = 255;
                }
            }
        }
        Layer { w, h, m }
    }

    #[test]
    fn the_patch_and_its_middle() {
        let p = ring().patch(904.0, 2296.0, 120.0).expect("the engine's spot reaches the patch");
        assert_eq!(p.squares.len(), 12);
        assert_eq!(p.mid, (944.0, 2368.0));
        assert_eq!(p.worth(), 3060.0);
    }

    #[test]
    fn a_player_stands_at_the_near_edge() {
        let p = ring().patch(944.0, 2368.0, 120.0).unwrap();
        // from the winner's start (936,2562): the place on the way that still takes all 12 squares
        let grid = |x: f32, z: f32| ((x / 16.0).floor() * 16.0 + 8.0, (z / 16.0).floor() * 16.0 + 8.0);
        let e = p.near_edge((936.0, 2562.0), 120.0, &grid).unwrap();
        assert!(p.whole(e.0, e.1, 120.0));
        let d = ((e.0 - 944.0).powi(2) + (e.1 - 2368.0).powi(2)).sqrt();
        assert!(d > 80.0 && d < 100.0, "{e:?} {d}");
        // a step further loses metal
        assert!(p.taken(e.0, e.1 + 16.0, 120.0) < 3060.0);
    }
}
