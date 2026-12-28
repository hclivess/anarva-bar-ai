//! One front line for the whole team: the stretches of ground the enemy must come through to reach what we own.
//!
//! Owner, 2026-12-26: "this constructor protection can be generalized as a continuous line on the front line consisting of
//! either units or units and turrets" / "that way you only protect the frontline and that includes every unit and building
//! behind it". On Pinewood Derby (v1a141) 100 of 151 enemy ground fighters first crossed x=2200 through one gap 200 wide,
//! and 63 met no fighter of ours within 600: each army stood at its own extractors or its own start.
//!
//! The line is worked out from the ways the enemy walks to every group of buildings the team owns, the same way by each
//! of our teams, so that they choose the same ground without asking each other. Each stretch is worth all that lies behind
//! it, and the army's front choice (`army.rs`, `[held …]`) weighs it beside our own extractors and start.

use super::army::REDECIDE_FRAMES;
use super::{Brain, Def, FPS};
use crate::game::{Game, Vec3};
use std::collections::{BTreeMap, BTreeSet};

/// A square of the grid the line is worked out on
type Cell = (i32, i32);

/// One way of theirs to one group of ours: which group, what it cost (the same number on every team, it says where the line
/// goes), what it is worth to this team (what the stretch is held for), and the course, their end first
pub struct Way {
    pub group: usize,
    pub cost: f32,
    pub worth: f32,
    pub pts: Vec<Vec3>,
}

/// A stretch of the line: where its fighters stand, where the foe comes from there, what lies behind it (each group once),
/// and how many ways come through
#[derive(Clone, Debug)]
pub struct Stretch {
    pub at: Vec3,
    pub from: Vec3,
    pub worth: f32,
    pub ways: usize,
}

/// The square `p` lies in, `side` wide
fn cell_of(p: Vec3, side: f32) -> Cell {
    ((p.x / side).floor() as i32, (p.z / side).floor() as i32)
}

/// A course as points no farther than `step` apart, its own points among them
fn steps(pts: &[Vec3], step: f32) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = pts.first().copied().into_iter().collect();
    for w in pts.windows(2) {
        let n = (w[0].d2(&w[1]) / step).ceil().max(1.0) as i32;
        let leg = w[1].sub(&w[0]);
        out.extend((1..=n).map(|k| w[0].add(&leg.scale(k as f32 / n as f32))));
    }
    out
}

/// The line: the fewest squares of ground, each held by one body whose fighters cover `cover` around them, that every way
/// goes through once it is among what we own (`owned`) and on our side (`ours`: nearer a start of ours than of theirs).
///
/// A way counts from where it first comes beside a square of ours, on to its end: the line stands in front of the outermost
/// thing, not on the open map ahead. A way that never comes to our side is no stretch: what stands on their half isn't
/// covered by a line. The square holding the ways to the most cost goes first, the most forward of equals, then the most
/// of what is left, until none is. A group with several ways through one square counts there once, and in full at every
/// stretch that shuts a way to it: it is lost by any one left open. Shared between its ways, the ground beside each building,
/// where all of them meet, weighed more than the passage in front. So one gap gives one stretch and an open map several; nothing says which map has passages.
pub fn stretches(ways: &[Way], owned: &[Vec3], cover: f32, ours: &dyn Fn(Vec3) -> bool) -> Vec<Stretch> {
    // two squares side by side are as wide as the body in their middle covers, corner to corner
    let side = cover / std::f32::consts::SQRT_2;
    let step = side / 2.0;
    let near: BTreeSet<Cell> = owned
        .iter()
        .map(|&p| cell_of(p, side))
        .flat_map(|(x, z)| (-1..=1).flat_map(move |i| (-1..=1).map(move |j| (x + i, z + j))))
        .collect();
    // whose side a square is on is asked once a square, not once a point: the ways share their first legs
    let mut on_ours: BTreeMap<Cell, bool> = BTreeMap::new();
    // each block of two by two squares: the ways through it, each with its first point there and how far along that is
    let mut blocks: BTreeMap<Cell, BTreeMap<usize, usize>> = BTreeMap::new();
    let courses: Vec<Vec<Vec3>> = ways.iter().map(|w| steps(&w.pts, step)).collect();
    for (i, c) in courses.iter().enumerate() {
        let Some(first) = c.iter().position(|&p| near.contains(&cell_of(p, side))) else {
            continue;
        };
        for (k, &p) in c.iter().enumerate().skip(first) {
            let q = cell_of(p, side);
            if !*on_ours.entry(q).or_insert_with(|| ours(p)) {
                continue;
            }
            for b in [(q.0 - 1, q.1 - 1), (q.0 - 1, q.1), (q.0, q.1 - 1), q] {
                blocks.entry(b).or_default().entry(i).or_insert(k);
            }
        }
    }
    let mut left: BTreeSet<usize> = blocks.values().flat_map(|b| b.keys().copied()).collect();
    let mut out = Vec::new();
    while !left.is_empty() {
        // (cost of the ways through it, minus how far along they are): the greatest, the first block of equals
        let mut best: Option<(f32, f32, &BTreeMap<usize, usize>)> = None;
        for b in blocks.values() {
            let (mut cost, mut along, mut n) = (0.0f32, 0.0f32, 0.0f32);
            let mut seen: BTreeSet<usize> = BTreeSet::new();
            for (i, k) in b.iter().filter(|(i, _)| left.contains(i)) {
                if seen.insert(ways[*i].group) {
                    cost += ways[*i].cost;
                }
                along += *k as f32;
                n += 1.0;
            }
            if n <= 0.0 {
                continue;
            }
            let along = along / n;
            if best.as_ref().map_or(true, |x| cost > x.0 || (cost == x.0 && along < x.1)) {
                best = Some((cost, along, b));
            }
        }
        let Some((_, _, b)) = best else { break };
        let through: Vec<(usize, usize)> = b.iter().filter(|(i, _)| left.contains(i)).map(|(i, k)| (*i, *k)).collect();
        // on a way, so that it can be walked to: the point of theirs nearest the middle of them all
        let mid = through
            .iter()
            .fold(Vec3::default(), |a, &(i, k)| a.add(&courses[i][k]))
            .scale(1.0 / through.len() as f32);
        let Some(&(i, k)) = through
            .iter()
            .min_by(|a, b| courses[a.0][a.1].d2(&mid).total_cmp(&courses[b.0][b.1].d2(&mid)))
        else {
            break;
        };
        let behind: BTreeMap<usize, f32> = through.iter().map(|x| (ways[x.0].group, ways[x.0].worth)).collect();
        // the foe comes from the point of that way a body's width before it
        let back = (cover / step).ceil() as usize;
        out.push(Stretch {
            at: courses[i][k],
            from: courses[i][k.saturating_sub(back)],
            worth: behind.values().sum(),
            ways: through.len(),
        });
        for (i, _) in through {
            left.remove(&i);
        }
    }
    out
}

/// What one army adds to a stretch: its part, by strength, of what it and the allies who can come (`coming`) add
/// together to what stands there already (`there`), against `threat`. `share` is the part of a fight a force wins.
///
/// Weighed as the last to come, every team took the others for there already and its own part for nothing: on Pinewood
/// g=0.01-0.04 for each of four, and all stayed home (v1a141 replayed, f=5467-18667).
pub fn part(there: f32, all: f32, ours: f32, coming: f32, threat: f32, share: &dyn Fn(f32, f32) -> f32) -> f32 {
    if threat <= 0.0 || ours <= 0.0 {
        return 0.0;
    }
    (share(all, threat) - share(there, threat)).max(0.0) * ours / (ours + coming)
}

/// A foe on the ground as we remember it: where it was last seen, how far it may have walked since, how far it shoots and
/// its speed
pub struct Foe {
    pub pos: Vec3,
    pub gone: f32,
    pub range: f32,
    pub speed: f32,
}

/// Whether each of `foes` is one the stretch at `at` meets within `t` seconds. It is when
/// - it can walk to where it shoots at the stretch in that time;
/// - no other of the `places` we may stand at is nearer to it: it walks to one place, not to all of them;
/// - it hasn't been out of sight for longer than its walk here takes: had it been coming, it would be here.
///
/// Every foe that could get there was counted at every stretch until 2026-12-26. Of 748 stretches weighed in v1a144 and
/// v1a145, 511 were refused though what came within 60 s was weaker than we and the allies near (told 5,292 and 15,688 on
/// the mean, came 3,034 and 2,387). By this rule 10 are, told 2,027 and 1,645; held though what came was stronger: 70, 12
/// before
pub fn meets(at: Vec3, places: &[Vec3], foes: &[Foe], t: f32) -> Vec<bool> {
    foes.iter().map(|e| gets_to(at, e, t) && headed(at, places, e)).collect()
}

/// Whether `e` can walk to where it shoots at `at` within `t` seconds, and wouldn't be there already had it been coming
pub fn gets_to(at: Vec3, e: &Foe, t: f32) -> bool {
    // along: straight, to say who is near; a walk each would be asked for every foe at every stretch
    let d = e.pos.d2(&at);
    d <= e.range + e.speed * t && e.gone <= d + e.range
}

/// Whether none of the `places` we may stand at is nearer to `e` than `at`: it walks to one of them, not to all. Apart
/// from the time, so that a wave weighed at each arrival asks it once a foe (`form_up`'s `need`)
pub fn headed(at: Vec3, places: &[Vec3], e: &Foe) -> bool {
    let d = e.pos.d2(&at);
    places.iter().all(|q| q.d2(&e.pos) >= d)
}

/// Whether a foe at `q` is past the stretch: on our side of it, along the way it comes. It is then the buildings' front
/// that meets it, not the line
pub fn past(s: &Stretch, q: Vec3) -> bool {
    (q.x - s.at.x) * (s.at.x - s.from.x) + (q.z - s.at.z) * (s.at.z - s.from.z) > 0.0
}

/// What the line was worked out from: worked out again only when one of these changed
#[derive(Clone, PartialEq, Default)]
pub struct LineKey {
    path: i32,
    cover: u32,
    theirs: Vec<(i32, i32)>,
    groups: Vec<(Cell, i32)>,
}

/// The line with no way left round it: the stretches on the shortest ways (`first`, as (group, course)), then those on the
/// ways that go round all of these (`round`), until none does that comes to our side. What stands already isn't moved by a
/// way round: worked out anew with it, the front fell back to where both ways meet, in the base (1128,1904) (v1a189 replayed,
/// 5:37). `groups` are each one's cost and
/// worth. Returns the line and how many ways it was worked out from.
///
/// The shortest ways alone left the way round open: on Angel Crossing (v1a189) 338 of their fighters came round by the left
/// corner (820,3324) and killed 65,960 metal, most of it in the base behind, while that stretch held 1-8 of 132-208 ways
/// and 1-2% of the line's worth. 279 went round when 6,179 metal of our fighters stood on the straight way, and 155
/// straight when 2,127 did: a way held is a reason to take the next one.
fn closed(
    groups: &[(f32, f32)],
    first: Vec<(usize, Vec<Vec3>)>,
    owned: &[Vec3],
    cover: f32,
    ours: &dyn Fn(Vec3) -> bool,
    round: &dyn Fn(&[Stretch]) -> Vec<(usize, Vec<Vec3>)>,
) -> (Vec<Stretch>, usize) {
    let on = |ways: Vec<(usize, Vec<Vec3>)>| -> Vec<Stretch> {
        let ways: Vec<Way> =
            ways.into_iter().map(|(i, pts)| Way { group: i, cost: groups[i].0, worth: groups[i].1, pts }).collect();
        stretches(&ways, owned, cover, ours)
    };
    let mut n = first.len();
    let mut line = on(first);
    loop {
        let more = round(&line);
        n += more.len();
        // Only a place out of reach of every stretch before it closes anything more, and only so many of those fit on a map:
        // this is what ends the loop, whatever ways come. One way that came back however it was held was closed again at the
        // same place without end: v1a191 froze at 7:43 in team 2's redraw (f=13897), and so did its replay (the ways were
        // lines over a cliff: `Coarse::way_round`)
        let mut add = on(more);
        add.retain(|s| line.iter().all(|l| l.at.d2(&s.at) > cover));
        if add.is_empty() {
            return (line, n);
        }
        line.extend(add);
    }
}

impl Brain {
    /// The team's front line as it stands now (`stretches`), kept in `army.line` until what it is worked out from changes:
    /// a building of ours or an ally's in a square that had none (or a square's first one gone), a start of theirs found,
    /// the ground kind they field most of, or our commonest fighter. At most once in `REDECIDE_FRAMES`, and only when every
    /// way is known: a line of half the ways would leave the rest open and move the army twice.
    ///
    /// Our constructors' sites aren't in it, though our own could be: an ally's aren't told before their frame stands, and
    /// teams that see different things would each hold their own line.
    pub fn line_up(&mut self, g: &mut Game) {
        if self.army.line_at.is_some_and(|f| g.frame - f < REDECIDE_FRAMES) {
            return;
        }
        // their walkers' move type: that of the ground kind they field most of
        let Some(path) = self
            .enemy_mix()
            .iter()
            .filter_map(|&(d, n)| self.def(d).filter(|d| !d.flies && d.path_type >= 0).map(|d| (n, d.path_type)))
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|x| x.1)
        else {
            return;
        };
        // how far to its side a fighter stops a foe: to the end of its gun, and what it walks while a foe as fast as it
        // walks through its sight. The commonest fighter's, ours and the allies', and kept for as long as one of that kind
        // is fielded: read afresh, the whole line jumped between (1672,1672) and (3192,1656) as the commonest kind changed
        // (v1a141 replayed, f=3067-13867), and an army on it would have walked after it each time
        let mut kinds: BTreeMap<i32, i64> = BTreeMap::new();
        for (_, d, n) in self.own_lists().clumps.iter().map(|&(p, d, n)| (p, d, n as i64)).chain(self.ally_clumps.iter().map(|&(p, d, n)| (p, d, n as i64))) {
            if self.def(d).is_some_and(|d| !d.commander && !d.flies && d.range_ground > 0.0) {
                *kinds.entry(d).or_default() += n;
            }
        }
        let drawn_for = self.army.line_kind.filter(|k| kinds.contains_key(k));
        let commonest = || kinds.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|x| *x.0);
        let Some((kind, cover)) = drawn_for
            .or_else(commonest)
            .and_then(|k| self.def(k))
            .map(|d| (d.id, d.range_ground + d.los))
        else {
            return;
        };
        self.army.line_kind = Some(kind);
        self.army.line_at = Some(g.frame);
        // every building of the team, by square: the lowest id of a square is where its ways end, on every team the same
        let mut groups: BTreeMap<Cell, (i32, Vec3, f32, f32)> = BTreeMap::new();
        let mut put = |id: i32, d: &Def, p: Vec3, worth: f32| {
            let e = groups.entry(cell_of(p, cover)).or_insert((id, p, 0.0, 0.0));
            if id < e.0 {
                (e.0, e.1) = (id, p);
            }
            e.2 += d.cost_m;
            e.3 += worth;
        };
        for (&id, o) in &self.world.own {
            if let Some(d) = self.def(o.def).filter(|d| !d.mobile) {
                put(id, d, o.pos, self.building_worth(d, &o.pos));
            }
        }
        for (&id, &(d, p)) in &self.world.ally_bld {
            if let Some(d) = self.def(d).filter(|d| !d.mobile) {
                put(id, d, p, self.building_worth(d, &p));
            }
        }
        let theirs = self.their_homes();
        let key = LineKey {
            path,
            cover: cover.to_bits(),
            theirs: theirs.iter().map(|p| (p.x as i32, p.z as i32)).collect(),
            groups: groups.iter().map(|(c, x)| (*c, x.0)).collect(),
        };
        if key == self.army.line_key {
            return;
        }
        let mut first: Vec<(usize, Vec<Vec3>)> = Vec::new();
        for (i, &(_, p, _, _)) in groups.values().enumerate() {
            let routes: Vec<Vec<Vec3>> = theirs.iter().map(|&h| self.walk_route(g, path, h, p, 0.0)).collect();
            // no way known is either one not walked yet (nothing is kept then) or no way at all (kept as such)
            let asked = |h: &Vec3| self.kept(&self.walk_routes, &(path, h.x as i32, h.z as i32, p.x as i32, p.z as i32, 0)).is_some();
            if routes.iter().zip(&theirs).any(|(r, h)| r.is_empty() && !asked(h)) {
                return;
            }
            first.extend(routes.into_iter().filter(|r| r.len() > 1).map(|r| (i, r)));
        }
        let owned: Vec<Vec3> = groups.values().map(|x| x.1).collect();
        let homes: Vec<Vec3> = std::iter::once(self.home).chain(self.world.ally_home.values().copied()).collect();
        let nearest = |to: &[Vec3], p: Vec3| to.iter().map(|q| q.d2(&p)).fold(f32::INFINITY, f32::min);
        let round = |line: &[Stretch]| {
            let held: Vec<Vec3> = line.iter().map(|s| s.at).collect();
            theirs.iter().flat_map(|&h| super::start::ways_round(self, g, path, h, &owned, &held, cover)).collect()
        };
        let worths: Vec<(f32, f32)> = groups.values().map(|x| (x.2, x.3)).collect();
        let short = first.len();
        let (line, ways) = closed(&worths, first, &owned, cover, &|p| nearest(&homes, p) < nearest(&theirs, p), &round);
        g.log(&format!(
            "[ANV-LINE] f={} t={:.0}s cover={cover:.0} groups={} ways={} round={} | {}",
            g.frame,
            g.frame as f32 / FPS,
            groups.len(),
            ways,
            ways - short,
            line.iter()
                .map(|s| format!("{:.0},{:.0}:w={:.0}/n={}", s.at.x, s.at.z, s.worth, s.ways))
                .collect::<Vec<_>>()
                .join(" ")
        ));
        self.army.line = line;
        self.army.line_key = key;
        // the tower sites at its stretches are weighed again (`TowerSite::line`)
        self.tower_gen += 1;
    }

    /// The worth behind the front line's stretch a gun of this `range` at `at` reaches, the most where it reaches several:
    /// what a tower there helps hold (`job_tower`). None where no stretch is in its reach
    pub(crate) fn line_behind(&self, at: Vec3, range: f32) -> f32 {
        self.army.line.iter().filter(|s| s.at.d2(&at) <= range).map(|s| s.worth).fold(0.0, f32::max)
    }

    /// The allies' fighters whose guns reach `at` within `t` seconds from where they stand, as (kind, count). Commanders
    /// aren't: they build, and come to no line. Who of them would come is not said here (`come_by`)
    pub(crate) fn allies_by(&self, at: Vec3, t: f32) -> Vec<(i32, f32)> {
        self.ally_clumps
            .iter()
            .filter_map(|&(p, d, n)| self.def(d).map(|d| (p, d, n)))
            .filter(|(p, d, _)| !d.commander && d.speed > 0.0 && self.walks_by(d, *p, at, d.range_ground, t))
            .map(|(_, d, n)| (d.id, n as f32))
            .collect()
    }

    /// Of these clumps of our allies' free fighters, those whose guns reach `at` within `t` seconds and don't yet, as (kind,
    /// count): the ones that reach it now are counted where they stand (`allies_by` at 0)
    pub(crate) fn come_by(&self, mates: &[(Vec3, i32, u32)], at: Vec3, t: f32) -> Vec<(i32, f32)> {
        mates
            .iter()
            .filter_map(|&(p, d, n)| self.def(d).map(|d| (p, d, n)))
            .filter(|(p, d, _)| !d.commander && d.speed > 0.0 && p.d2(&at) > d.range_ground)
            .filter(|(p, d, _)| self.walks_by(d, *p, at, d.range_ground, t))
            .map(|(_, d, n)| (d.id, n as f32))
            .collect()
    }
}

#[cfg(test)]
mod line_tests {
    use super::*;

    /// A point on flat ground
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3 { x, y: 0.0, z }
    }

    /// The way to group `group`, worth `w`, over these points
    fn way(group: usize, w: f32, pts: &[(f32, f32)]) -> Way {
        Way { group, cost: w, worth: w, pts: pts.iter().map(|p| at(p.0, p.1)).collect() }
    }

    /// Our side is x under 3000
    fn west(p: Vec3) -> bool {
        p.x < 3000.0
    }

    /// A foe last seen at `x` that may have walked `gone` since: a Grunt's reach and speed, about
    fn foe(x: f32, gone: f32) -> Foe {
        Foe { pos: at(x, 0.0), gone, range: 300.0, speed: 60.0 }
    }

    /// One foe between three stretches is met at the nearest alone, not in full at each (v1a145: 0.07 of what was told came)
    #[test]
    fn a_foe_comes_to_one_stretch() {
        let places = [at(0.0, 0.0), at(2000.0, 0.0), at(4000.0, 0.0)];
        let n: usize = places.iter().map(|&p| meets(p, &places, &[foe(2600.0, 0.0)], 60.0)[0] as usize).sum();
        assert_eq!(n, 1);
        assert!(meets(places[1], &places, &[foe(2600.0, 0.0)], 60.0)[0]);
    }

    /// One not seen for longer than its walk here isn't coming; one that may be on its way is
    #[test]
    fn a_foe_long_unseen_is_not_on_its_way() {
        let p = at(0.0, 0.0);
        assert_eq!(meets(p, &[p], &[foe(1500.0, 5000.0), foe(1500.0, 900.0)], 60.0), [false, true]);
    }

    /// The opposite case: a push seen just now is met whole, by the stretch it comes to and by one it stands at
    #[test]
    fn a_push_in_sight_is_met_whole() {
        let p = at(0.0, 0.0);
        let push: Vec<Foe> = (0..20).map(|i| foe(i as f32 * 100.0, 0.0)).collect();
        assert!(meets(p, &[p, at(9000.0, 0.0)], &push, 60.0).iter().all(|&m| m));
        assert!(!meets(p, &[p], &[foe(6000.0, 0.0)], 60.0)[0], "too far to be here in the time");
    }

    /// Pinewood (v1a141): every way comes through one gap, so one stretch covers all, is worth all, and stands in front
    /// of the outermost building
    #[test]
    fn one_gap_is_one_stretch_worth_all_behind_it() {
        let ends = [(400.0, 400.0), (400.0, 2600.0), (1800.0, 1100.0)];
        let ways: Vec<Way> = ends.iter().enumerate().map(|(i, &e)| way(i, 100.0, &[(6000.0, 1100.0), (2200.0, 1100.0), e])).collect();
        let owned: Vec<Vec3> = ends.iter().map(|e| at(e.0, e.1)).collect();
        let l = stretches(&ways, &owned, 400.0, &west);
        assert_eq!(l.len(), 1, "{l:?}");
        assert_eq!((l[0].worth, l[0].ways), (300.0, 3));
        assert!(l[0].at.x > 1800.0 && l[0].at.x < 1800.0 + 2.0 * 400.0, "{l:?}");
        assert!(l[0].from.x > l[0].at.x, "the foe comes from the east: {l:?}");
    }

    /// Salt Reef and Comet: ways far apart are met on several stretches, every way on one of them and none counted twice
    #[test]
    fn open_ground_is_several_stretches() {
        let ways: Vec<Way> = (0..5).map(|k| (k, k as f32 * 1500.0)).map(|(k, z)| way(k, 100.0, &[(6000.0, z), (400.0, z)])).collect();
        let owned: Vec<Vec3> = ways.iter().map(|w| w.pts[1]).collect();
        let l = stretches(&ways, &owned, 400.0, &west);
        assert_eq!(l.len(), 5, "{l:?}");
        assert_eq!(l.iter().map(|s| s.worth).sum::<f32>(), 500.0);
        assert!(l.iter().all(|s| s.ways == 1));
    }

    /// Ways that meet only on the enemy's half are no reason to stand there, and a building there is covered by nothing
    #[test]
    fn no_stretch_on_their_half() {
        let ways = [way(0, 100.0, &[(6000.0, 1000.0), (5000.0, 1000.0), (400.0, 0.0)]), way(1, 900.0, &[(6000.0, 1000.0), (5000.0, 1000.0)])];
        let l = stretches(&ways, &[at(400.0, 0.0), at(5000.0, 1000.0)], 400.0, &west);
        assert_eq!(l.len(), 1, "{l:?}");
        assert_eq!(l[0].worth, 100.0);
        assert!(l[0].at.x < 3000.0);
    }

    /// Angel Crossing (v1a189): with the straight way on the line, the way round by the corner is a stretch too, and carries
    /// all that lies behind; the straight way stays on it, in front of the building both ways end at
    #[test]
    fn a_way_round_the_line_is_closed_too() {
        let owned = [at(400.0, 1000.0)];
        let straight = vec![at(6000.0, 1000.0), at(400.0, 1000.0)];
        let corner = vec![at(6000.0, 1000.0), at(3500.0, 4000.0), at(400.0, 2800.0), at(400.0, 1000.0)];
        // the way round is open until something stands within reach of it
        let round = |l: &[Stretch]| {
            let met = l.iter().any(|s| steps(&corner, 100.0).iter().any(|p| p.d2(&s.at) <= 400.0));
            if met { Vec::new() } else { vec![(0, corner.clone())] }
        };
        let (l, n) = closed(&[(100.0, 100.0)], vec![(0, straight)], &owned, 400.0, &west, &round);
        assert_eq!((l.len(), n), (2, 2), "{l:?}");
        assert_eq!(l.iter().map(|s| s.worth).collect::<Vec<_>>(), vec![100.0, 100.0], "{l:?}");
        assert!(l.iter().any(|s| s.at.z > 1200.0) && l.iter().any(|s| s.at.z < 1100.0), "{l:?}");
    }

    /// A way that comes back however it is held is closed once and the search ends: v1a191 froze at 7:43 (f=13897), its loop
    /// closing the same place over and over. Without the check this fails at the hundredth round
    #[test]
    fn a_way_that_comes_back_ends_the_search() {
        let asked = std::cell::Cell::new(0);
        let corner = vec![at(6000.0, 1000.0), at(3500.0, 4000.0), at(400.0, 2800.0), at(400.0, 1000.0)];
        let round = |_: &[Stretch]| {
            asked.set(asked.get() + 1);
            assert!(asked.get() < 100, "the same way is closed without end");
            vec![(0, corner.clone())]
        };
        let straight = vec![at(6000.0, 1000.0), at(400.0, 1000.0)];
        let (l, _) = closed(&[(100.0, 100.0)], vec![(0, straight)], &[at(400.0, 1000.0)], 400.0, &west, &round);
        assert!(l.iter().any(|s| s.at.z > 1200.0), "the way round is closed all the same: {l:?}");
        for (i, a) in l.iter().enumerate() {
            assert!(l[..i].iter().all(|b| b.at.d2(&a.at) > 400.0), "no place twice: {l:?}");
        }
    }

    /// The opposite case, Pinewood's one gap: nothing leads round it, so it stays one stretch worth all; and ways round that
    /// never come to our side add no stretch and end the search
    #[test]
    fn a_closed_gap_stays_one_stretch() {
        let first = vec![(0, vec![at(6000.0, 1100.0), at(2200.0, 1100.0), at(400.0, 400.0)])];
        let (l, _) = closed(&[(100.0, 100.0)], first.clone(), &[at(400.0, 400.0)], 400.0, &west, &|_| Vec::new());
        assert_eq!((l.len(), l[0].worth), (1, 100.0), "{l:?}");
        let theirs = |_: &[Stretch]| vec![(0, vec![at(6000.0, 1100.0), at(5000.0, 1100.0)])];
        let (l, _) = closed(&[(100.0, 100.0)], first, &[at(400.0, 400.0)], 400.0, &west, &theirs);
        assert_eq!((l.len(), l[0].worth), (1, 100.0), "{l:?}");
    }

    /// Two of their starts send a way each through the same gap to one group: it is worth the group once
    #[test]
    fn a_group_counts_once_at_a_stretch() {
        let ways = [way(0, 100.0, &[(6000.0, 1100.0), (400.0, 1100.0)]), way(0, 100.0, &[(6000.0, 1000.0), (400.0, 1100.0)])];
        let l = stretches(&ways, &[at(400.0, 1100.0)], 400.0, &west);
        assert_eq!((l.len(), l[0].worth, l[0].ways), (1, 100.0, 2), "{l:?}");
    }

    /// A building behind the stretch adds to it, one beside it (its own way in) doesn't
    #[test]
    fn worth_is_what_lies_behind() {
        let one = way(0, 100.0, &[(6000.0, 1000.0), (1500.0, 1000.0)]);
        let behind = way(1, 50.0, &[(6000.0, 1000.0), (1500.0, 1000.0), (300.0, 1000.0)]);
        let beside = way(2, 50.0, &[(6000.0, 4000.0), (1500.0, 4000.0)]);
        let l = stretches(&[one, behind, beside], &[at(1500.0, 1000.0), at(300.0, 1000.0), at(1500.0, 4000.0)], 400.0, &west);
        assert_eq!(l.iter().map(|s| s.worth).collect::<Vec<_>>(), vec![150.0, 50.0], "{l:?}");
        assert!(l[0].at.x > 1500.0, "in front of the outermost: {l:?}");
    }

    /// Four armies that win only together each have a quarter of it, not nothing; one that is there already leaves the
    /// next nothing to add; with no foe there is nothing to win
    #[test]
    fn each_has_its_part_of_what_they_win_together() {
        let share = |a: f32, b: f32| (a / b).min(1.0);
        // weighed as the last to come each would add (100 - 100) / 100 = 0 here: the other three count as 150 already
        assert_eq!(part(0.0, 200.0, 50.0, 150.0, 100.0, &share), 0.25);
        assert_eq!(part(150.0, 200.0, 50.0, 0.0, 100.0, &share), 0.0);
        assert_eq!(part(0.0, 50.0, 50.0, 0.0, 100.0, &share), 0.5);
        assert_eq!(part(0.0, 50.0, 50.0, 0.0, 0.0, &share), 0.0);
    }

    /// A foe short of the stretch is the line's, one through it is not
    #[test]
    fn past_is_our_side_of_it() {
        let s = Stretch { at: at(2000.0, 1000.0), from: at(2400.0, 1000.0), worth: 1.0, ways: 1 };
        assert!(!past(&s, at(2300.0, 1400.0)));
        assert!(past(&s, at(1500.0, 1000.0)));
    }
}
