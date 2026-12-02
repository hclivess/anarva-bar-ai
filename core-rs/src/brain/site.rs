//! Where a building goes so that what a lab makes can leave it.
//!
//! rs098: the Vehicle Plant at (1440,3216) faced east onto a mound (heights 286-321 against the plateau's 237, the
//! ground a vehicle cannot climb), and the commander's Solar at (1528,3112) filled the one gap north of the mound. The
//! plant's Whistler waited 3:00-5:55 with nothing building, Construction Vehicle #21 stood inside the plant from 2:38 and
//! #28 pushed against the Solar's corner at (1567,3165); all three moved within 8 s of the Solar dying at 5:51, with the
//! bank full (1249/1250) and our army at 0 at 6:00.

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
    fn overlaps(&self, o: &Rect2) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.z0 < o.z1 && o.z0 < self.z1
    }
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

/// The ground a building covers (an engine square is 8 elmos; turned east or west, its sides swap).
pub fn body(d: &Def, pos: Vec3, facing: i32) -> Rect2 {
    let (w, h) = if facing.rem_euclid(2) == 1 {
        (d.zsize, d.xsize)
    } else {
        (d.xsize, d.zsize)
    };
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

    /// Our labs' door lanes, at the facing each was built with.
    fn lanes(&self, g: &Game) -> Vec<Rect2> {
        self.world
            .own
            .values()
            .filter_map(|o| {
                self.def(o.def)
                    .filter(|d| d.factory && !d.mobile)
                    .map(|d| lane(d, o.pos, g.unit_facing(o.id)))
            })
            .collect()
    }

    /// A site for a building that is not a lab: the engine's nearest, kept off every lab's door lane. One that falls in a
    /// lane is searched again from just outside each side of that lane, and the nearest to `at` that is clear is taken.
    /// The engine's closest build site, asked once a frame per query (see `site_cache`) and timed (`[ANV-TIME] jobs:
    /// site=`)
    pub fn build_site(
        &self,
        g: &Game,
        def: i32,
        at: Vec3,
        radius: f32,
        facing: i32,
    ) -> Option<Vec3> {
        let key = (def, at.x as i32, at.z as i32, radius as i32, facing);
        {
            let mut c = self.site_cache.borrow_mut();
            if c.0 != self.epoch {
                *c = (self.epoch, Default::default());
            }
            if let Some(&p) = c.1.get(&key) {
                return p;
            }
        }
        let t = std::time::Instant::now();
        // a site kept from an earlier pass, nothing gone since: none stays none (an added blocker frees no square), a
        // site stands if the engine still passes it - its search at the site itself takes it first, being the nearest
        let kept = self
            .site_keep
            .borrow()
            .get(&key)
            .filter(|k| k.0 >= self.static_gone)
            .map(|k| k.1);
        let search = || g.find_build_site(def, at, radius, self.spacing(), facing);
        let (p, what) = match kept {
            Some(None) => (None, "site.keep"),
            Some(Some(q)) => match g.find_build_site(def, q, 0.0, self.spacing(), facing) {
                Some(r) if (r.x - q.x).abs() < 1.0 && (r.z - q.z).abs() < 1.0 => {
                    (Some(q), "site.keep")
                }
                _ => (search(), "site"),
            },
            None => (search(), "site"),
        };
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        let mut m = self.job_ms.borrow_mut();
        let e = m.entry(what).or_insert((0.0, 0));
        e.0 += ms;
        e.1 += 1;
        drop(m);
        self.asked(what, ms);
        if what == "site" {
            self.site_keep.borrow_mut().insert(key, (self.epoch, p));
        }
        self.site_cache.borrow_mut().1.insert(key, p);
        p
    }

    pub fn site(&self, g: &Game, def: i32, at: Vec3, radius: f32) -> Option<Vec3> {
        let p = self.site_in(g, def, at, radius);
        if p.is_none() {
            self.site_miss.borrow_mut().insert(def);
        }
        p
    }

    fn site_in(&self, g: &Game, def: i32, at: Vec3, radius: f32) -> Option<Vec3> {
        let d = self.def(def)?;
        let gap = self.spacing() as f32 * 8.0;
        let lanes = self.lanes(g);
        let clear = |p: Vec3| !lanes.iter().any(|l| l.overlaps(&body(d, p, 0)));
        let first = self.build_site(g, def, at, radius, 0)?;
        if clear(first) {
            return Some(first);
        }
        let b = body(d, Vec3::default(), 0);
        let (hw, hh) = (b.x1 + gap, b.z1 + gap);
        lanes
            .iter()
            .filter(|l| l.overlaps(&body(d, first, 0)))
            .flat_map(|l| {
                let (cx, cz) = ((l.x0 + l.x1) / 2.0, (l.z0 + l.z1) / 2.0);
                [
                    Vec3::new(l.x0 - hw, at.y, cz),
                    Vec3::new(l.x1 + hw, at.y, cz),
                    Vec3::new(cx, at.y, l.z0 - hh),
                    Vec3::new(cx, at.y, l.z1 + hh),
                ]
            })
            .filter_map(|p| self.build_site(g, def, p, radius, 0))
            .filter(|&p| clear(p))
            .min_by(|a, b| a.d2(&at).total_cmp(&b.d2(&at)))
    }

    /// A lab's site and facing: of the four facings, those whose door lane its units can climb and that none of our
    /// buildings stands in, the one whose door has the shortest path to their base (their units come from there, ours go
    /// there). With none clear, the one with the fewest squares in the way. The note says what each facing gave.
    pub fn lab_site(
        &self,
        g: &Game,
        def: i32,
        at: Vec3,
        radius: f32,
    ) -> Option<(Vec3, i32, String)> {
        let d = self.def(def)?;
        let (max, pt) = self.lab_ground(d)?;
        let built: Vec<Rect2> = self
            .world
            .own
            .values()
            .filter_map(|o| {
                self.def(o.def)
                    .filter(|q| !q.mobile)
                    .map(|q| body(q, o.pos, if q.factory { g.unit_facing(o.id) } else { 0 }))
            })
            .collect();
        let mut note = String::new();
        let mut best: Option<((usize, f32), Vec3, i32)> = None;
        for facing in 0..4 {
            let Some(p) = self.build_site(g, def, at, radius, facing) else {
                continue;
            };
            let l = lane(d, p, facing);
            let blocked = self.steep(&l, max) + built.iter().filter(|r| r.overlaps(&l)).count();
            let (dx, dz) = dir(facing);
            let door = Vec3::new(
                (l.x0 + l.x1) / 2.0 + dx * (l.x1 - l.x0) / 2.0,
                p.y,
                (l.z0 + l.z1) / 2.0 + dz * (l.z1 - l.z0) / 2.0,
            );
            let _t = crate::brain::econ::TimeOnDrop::new(self, "lab.door");
            let path = self
                .path_len(g, pt, door, self.enemy_home, 0.0)
                .unwrap_or(f32::MAX);
            note.push_str(&format!(
                " f{facing}:{blocked}/{}",
                if path < f32::MAX {
                    format!("{path:.0}")
                } else {
                    "-".into()
                }
            ));
            let key = (blocked, path);
            if best
                .as_ref()
                .is_none_or(|b| key.0 < b.0 .0 || key.0 == b.0 .0 && key.1 < b.0 .1)
            {
                best = Some((key, p, facing));
            }
        }
        best.map(|(_, p, f)| (p, f, format!("face={f}{note}")))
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
