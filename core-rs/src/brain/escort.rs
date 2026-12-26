//! Fighters ahead of a constructor on its way to a job.
//!
//! Owner, 2026-12-26: "you cannot send units in front of the constructors to protect?". In v1a135-140 128 constructors
//! died with an extractor order before 16:00, the army's body more than 1,500 from the job for 107 of them, and what
//! killed them was mostly one cheap raider (Pawn 20, Banshee 20, Blitz 14). In v1a141 all 16 that fell far out had an
//! armed unit of ours within 600, and 3 had one between them and the foe.
//!
//! Decided once a trip, when a constructor sets out (`Brain::sets_out`), by the army's round: the escort holds until the
//! constructor's next job or its death, and is then the body's again. Each round of the army takes it on ahead of its
//! constructor (`with`). Sent straight to the job, it was between its constructor and the nearest foe in 68 of 660 looks
//! of v1a142, and 8 of the 12 escorted constructors that died there died on the way.

use super::army::{share, REDECIDE_FRAMES};
use super::Brain;
use crate::game::{Game, Vec3};
use crate::world::Job;
use super::FPS;

/// An escort out: the frame its constructor set out, the constructor's course to the job, the course of the foe that comes
/// to the job, how far that foe shoots, and how many fighters were sent
pub struct Escort {
    pub from: i32,
    pub way: Vec<Vec3>,
    pub foe: Vec<Vec3>,
    pub reach: f32,
    pub sent: i32,
}

/// One kind of raider that may come: how likely it is this one, and the strength of the escort and of the raider when
/// they meet
pub struct Met {
    pub w: f32,
    pub ours: f32,
    pub theirs: f32,
}

/// The share of its own metal a force loses to one it meets: by the square law while it wins, all of it otherwise
pub fn lost_share(ours: f32, theirs: f32) -> f32 {
    if ours > theirs { 1.0 - (1.0 - (theirs / ours).powi(2)).sqrt() } else { 1.0 }
}

/// What an escort worth `m` brings on a trip that ends in the constructor's death with chance `danger`, `stake` lost
/// with it: the stake saved where the escort beats the raider, less what it loses itself, less `away`, what its members
/// are worth where they stand now
pub fn net(danger: f32, stake: f32, met: &[Met], m: f32, away: f32) -> f32 {
    let fight: f32 = met.iter().map(|k| k.w * (stake * share(k.ours, k.theirs) - m * lost_share(k.ours, k.theirs))).sum();
    danger * fight - away
}

/// The escort's size that nets the most, the sizes tried by doubling: one fighter against an equal raider brings little
/// and two bring much, so the first that doesn't pay doesn't end the search. None where no size nets anything
pub fn best_size(most: usize, mut worth: impl FnMut(usize) -> f32) -> Option<(usize, f32)> {
    let mut best: Option<(usize, f32)> = None;
    let mut n = 1;
    while n <= most {
        let v = worth(n);
        if v > best.map_or(0.0, |b| b.1) {
            best = Some((n, v));
        } else if best.is_some() {
            break;
        }
        n *= 2;
    }
    best
}

/// Where an escort stands: on the foe's way to `to` (`route`, its course ending there), as far out as the foe shoots
/// (`reach`), so it is met before the constructor is in its range. Owner, 2026-12-26: "direction of presence compared to
/// the enemy matters"; of 16 constructors that fell far out in v1a141 all had a fighter within 600, 3 one on the foe's
/// side. A foe already nearer than that is met where it is; with no way known the escort stands at the job
pub fn ahead(route: &[Vec3], to: Vec3, reach: f32) -> Vec3 {
    let mut near = to;
    for &p in route.iter().rev() {
        let (a, b) = (near.d2(&to), p.d2(&to));
        if b >= reach {
            let s = if b > a { ((reach - a) / (b - a)).clamp(0.0, 1.0) } else { 0.0 };
            return Vec3::new(near.x + (p.x - near.x) * s, near.y + (p.y - near.y) * s, near.z + (p.z - near.z) * s);
        }
        near = p;
    }
    near
}

/// The point of the course `way` nearest `at`, and the index of the course's next point after it
fn on_way(way: &[Vec3], at: Vec3) -> Option<(usize, Vec3)> {
    let first = (0, *way.first()?);
    let legs = way.windows(2).enumerate().map(|(i, w)| {
        let (dx, dz) = (w[1].x - w[0].x, w[1].z - w[0].z);
        let l = dx * dx + dz * dz;
        let s = if l > 0.0 { (((at.x - w[0].x) * dx + (at.z - w[0].z) * dz) / l).clamp(0.0, 1.0) } else { 0.0 };
        (i + 1, Vec3::new(w[0].x + dx * s, w[0].y + (w[1].y - w[0].y) * s, w[0].z + dz * s))
    });
    Some(std::iter::once(first).chain(legs).min_by(|x, y| x.1.d2(&at).total_cmp(&y.1.d2(&at))).unwrap_or(first))
}

/// Where the foe is met that turns off its course `foe` to a constructor at `at`: it leaves the course where that comes
/// nearest, and is met as far out as it shoots (`ahead`)
fn before(foe: &[Vec3], at: Vec3, reach: f32) -> Vec3 {
    let Some((i, turn)) = on_way(foe, at) else { return at };
    let mut course = foe[..i].to_vec();
    course.extend([turn, at]);
    ahead(&course, at, reach)
}

/// Where an escort goes now: before the constructor (`before`) at the first place on its course `way` that the fighter at
/// `u`, `vu` a second, reaches no later than the constructor at `at`, `v` a second, and no nearer than the constructor
/// comes in `lead` seconds, when it is asked next. At the walk's end that is the stand at the job. Sent to the job at
/// once, the escort stood between its constructor and the nearest foe in 68 of 660 looks, and 8 of the 12 escorted
/// constructors that died fell on the way (v1a142)
pub fn with(way: &[Vec3], foe: &[Vec3], at: Vec3, v: f32, u: Vec3, vu: f32, reach: f32, lead: f32) -> Vec3 {
    let Some((i, now)) = on_way(way, at) else { return before(foe, at, reach) };
    let mut rest = vec![now];
    rest.extend_from_slice(&way[i..]);
    let total: f32 = rest.windows(2).map(|w| w[0].d2(&w[1])).sum();
    // the constructor's place after `s` of its course, and the escort's before it
    let place = |s: f32| {
        let mut left = s;
        for w in rest.windows(2) {
            let l = w[0].d2(&w[1]);
            if left < l {
                let k = left / l;
                let p = Vec3::new(w[0].x + (w[1].x - w[0].x) * k, w[0].y + (w[1].y - w[0].y) * k, w[0].z + (w[1].z - w[0].z) * k);
                return before(foe, p, reach);
            }
            left -= l;
        }
        before(foe, *rest.last().unwrap_or(&now), reach)
    };
    // along: a straight line for the fighter's way, a few hundred to one or two thousand apart, corrected each round
    let late = |s: f32| u.d2(&place(s)) * v > s * vu;
    let (mut lo, mut hi) = ((v * lead).min(total), total);
    if !late(lo) {
        return place(lo);
    }
    // found by halving, to within what the foe shoots or the constructor walks in a second
    while hi - lo > reach.max(v).max(1.0) {
        let mid = (lo + hi) / 2.0;
        if late(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    place(hi)
}

/// The chance that a constructor dies on its trip: on the walk with chance `way`, or in the `work` seconds at the job, of
/// which builders there lived `life` each
pub fn trip_danger(way: f32, work: f32, life: f32) -> f32 {
    1.0 - (1.0 - way) * (-work.max(0.0) / life.max(f32::EPSILON)).exp()
}

impl Brain {
    /// The course to a job at `to` an escort stands on (`ahead`), and how far the foe shoots: the way of the nearest foe that comes, a fighter of
    /// theirs we know of or, nearer than any of those, one from their base, shooting as far as the `kinds` that can hit
    /// the constructor do, by their shares
    fn foe_course(&self, g: &Game, to: Vec3, kinds: &[(i32, f32)], all: f32) -> (Vec<Vec3>, f32) {
        let reach = |def: i32| self.def(def).map_or(0.0, |d| d.weapons.iter().map(|w| w.range).fold(0.0, f32::max));
        let kind = kinds.iter().max_by(|x, y| x.1.total_cmp(&y.1)).map_or(0, |k| k.0);
        let bases = self.their_homes().into_iter().map(|p| (kind, p));
        let seen = self.world.enemies.values().filter(|e| kinds.iter().any(|k| k.0 == e.def)).map(|e| (e.def, e.pos));
        // along: a straight line's length, only to say which of them is nearest; its way is asked below
        let Some((def, at)) = seen.chain(bases).min_by(|x, y| x.1.d2(&to).total_cmp(&y.1.d2(&to))) else { return (Vec::new(), 0.0) };
        let pt = self.def(def).map_or(-1, |d| if d.flies { -1 } else { d.path_type });
        let r = kinds.iter().map(|k| reach(k.0) * k.1).sum::<f32>() / all.max(f32::EPSILON);
        (self.walk_route(g, pt, at, to, 0.0), r)
    }

    /// Gives each constructor that set out since the last round its escort, and lets those go whose constructor has its
    /// next job or is dead. Runs after the hunts and the raiding party took theirs, so it draws on the body alone:
    /// nobody in a fight, on a post or on a hunt is taken
    pub(crate) fn escort(&mut self, g: &mut Game) {
        self.escorts_over(g);
        let mut trips: Vec<(i32, f32, f32, f32)> = std::mem::take(&mut self.army.escort_new)
            .into_iter()
            .filter_map(|b| self.escort_trip(g, b))
            .collect();
        // the trip with the most to lose picks first: two trips share one body
        trips.sort_by(|x, y| (y.1 * y.2).total_cmp(&(x.1 * x.2)));
        for (b, danger, stake, left) in trips {
            self.escort_for(g, b, danger, stake, left);
        }
        self.escorts_on(g);
    }

    /// Takes each escort on with its constructor (`with`): the constructor has walked since the last round, so the place
    /// ahead of it moved. One in contact is micro's; one whose order stands keeps it (10 s, the owner's pace); one at
    /// rest within its guns' reach of the place stays, a step there covers nothing new
    fn escorts_on(&mut self, g: &mut Game) {
        let on: Vec<(i32, i32, Vec3)> = self
            .army
            .escort
            .iter()
            .filter(|&(&u, _)| self.commander(u) == "escort" && !g.order_on_way(u) && !self.order_stands(g, u))
            .filter_map(|(&u, &b)| {
                let e = self.army.escorts.get(&b)?;
                let o = self.world.own.get(&u)?;
                let d = self.def(o.def)?;
                let to = self.escort_place(e, b, o.pos, d.speed)?;
                let reach = d.weapons.iter().map(|w| w.range).fold(0.0, f32::max);
                (o.pos.d2(&to) > reach).then_some((u, b, to))
            })
            .collect();
        for (u, b, to) in on {
            // told only where the order went out: `army_move` drops one to the same place, and v1a143's 1,260 lines read as
            // an order every 2 s where 254-395 can have been sent
            let before = g.last_sent_at(u);
            self.army_move(g, u, to, "escort");
            if g.last_sent_at(u) != before {
                g.log(&format!("[ANV-ESCORT] f={} on #{u} with=#{b} to=({:.0},{:.0})", g.frame, to.x, to.z));
            }
        }
    }

    /// Where a fighter at `at`, `speed` a second, goes to be ahead of the constructor `b` (`with`)
    fn escort_place(&self, e: &Escort, b: i32, at: Vec3, speed: f32) -> Option<Vec3> {
        let c = self.world.own.get(&b)?;
        let v = self.def(c.def)?.speed;
        Some(with(&e.way, &e.foe, c.pos, v, at, speed, e.reach, REDECIDE_FRAMES as f32 / FPS))
    }

    /// Ends the escorts whose trip is over, and closes what each was sent on: whether the constructor lived, and how many
    /// of the escort fell (`[ANV-ESCORT] end`)
    fn escorts_over(&mut self, g: &mut Game) {
        let own = &self.world.own;
        self.army.escort.retain(|u, _| own.contains_key(u));
        let over: Vec<i32> = self
            .army
            .escorts
            .iter()
            .filter(|(b, e)| self.walking.get(b).is_none_or(|w| w.0 != e.from))
            .map(|(&b, _)| b)
            .collect();
        for b in over {
            let Some(Escort { from, sent, .. }) = self.army.escorts.remove(&b) else { continue };
            let back: Vec<i32> = self.army.escort.iter().filter(|(_, x)| **x == b).map(|(&u, _)| u).collect();
            for u in &back {
                self.army.escort.remove(u);
                // its place is forgotten, so the body gives it one
                self.army.slot.remove(u);
            }
            let died = !self.world.own.contains_key(&b);
            g.log(&format!(
                "[ANV-ESCORT] f={} end #{b} from={from} died={} sent={sent} fell={}",
                g.frame,
                died as i32,
                sent - back.len() as i32
            ));
        }
    }

    /// Constructor `b`'s trip: the chance that it dies on it, what is lost with it, and the seconds it still lasts. The
    /// chance is over the whole job: the walk left by the way's own record (`WayDeaths`), the work by how long our
    /// builders lived that far out (`builder_life`): of 145 lost on extractor orders in v1a133-138, 44 died at the site.
    /// The walk read by `builder_life` too was no danger wherever nobody had died yet: 110 of 150 trips of v1a139 T1 and
    /// T3 to 14:00 were never weighed. One that flies is not walked with
    fn escort_trip(&self, g: &Game, b: i32) -> Option<(i32, f32, f32, f32)> {
        let &(from, secs, to, _, set_out) = self.walking.get(&b)?;
        let o = self.world.own.get(&b)?;
        let d = self.def(o.def).filter(|d| !d.flies)?;
        let work = match o.job {
            Job::Build { def, .. } if o.spend > 0.0 => self.def(def).map_or(0.0, |x| x.cost_m / o.spend),
            _ => 0.0,
        };
        let gone = (g.frame - from) as f32 / FPS;
        let left = secs.max(work) - gone;
        let (walk, out) = ((secs - gone).max(0.0), self.out_of(&to));
        let at = set_out + (out - set_out) * (gone / secs).min(1.0);
        let way = self.way_deaths[d.flies as usize].dies(at, out, walk);
        let danger = trip_danger(way, left - walk, self.builder_life(d, &to));
        (danger > 0.0).then_some((b, danger, d.value(self.defs.e_per_m) + o.worth.0.max(0.0), left))
    }

    /// Picks the escort of constructor `b` from the body's free fighters that reach the place before it does, the nearest
    /// first, and sends it there. Priced against one raider of the kinds of theirs that can hit the constructor, each as
    /// likely as they have many: a fighter that can't hit a Banshee saves nothing from one
    fn escort_for(&mut self, g: &mut Game, b: i32, danger: f32, stake: f32, left: f32) {
        let Some(&(from, secs, to, _, _)) = self.walking.get(&b) else { return };
        let Some(bd) = self.world.own.get(&b).and_then(|o| self.def(o.def)) else { return };
        let mix = self.enemy_mix();
        let kinds: Vec<(i32, f32)> = mix
            .iter()
            .copied()
            .filter(|k| self.def(k.0).is_some_and(|r| self.defs.can_hit(r, bd).next().is_some()))
            .collect();
        let all: f32 = kinds.iter().map(|k| k.1).sum();
        let walk = secs - (g.frame - from) as f32 / FPS;
        if all <= 0.0 || walk <= 0.0 {
            return;
        }
        let (foe, reach) = self.foe_course(g, to, &kinds, all);
        let stand = ahead(&foe, to, reach);
        // the body's free fighters: commanded by the army itself, on no post, their last order old enough for a new one
        let body: Vec<(i32, i32, Vec3)> = self
            .army
            .members
            .iter()
            .filter(|&&u| self.commander(u) == "army" && !self.army.post_rid.contains_key(&u))
            .filter_map(|&u| self.world.own.get(&u).map(|o| (u, o.def, o.pos)))
            .collect();
        // along: a straight line's seconds, only to sort and to leave out those surely too late; the walk is asked below
        let mut near: Vec<(f32, i32, i32, Vec3)> = body
            .iter()
            .filter_map(|&(u, def, pos)| self.def(def).filter(|d| d.speed > 0.0).map(|d| (pos.d2(&stand) / d.speed, u, def, pos)))
            .collect();
        // why nobody goes is told: no free body, all too late, or ordered a moment ago
        let (free, soon) = (near.len(), near.iter().filter(|n| n.0 <= walk).count());
        near.retain(|n| n.0 <= walk && !self.order_stands(g, n.1));
        near.sort_by(|x, y| x.0.total_cmp(&y.0));
        let (f_w, f_thr, f_sd, f_sh) = self.army.front.get();
        let h = self.h.max(1.0 / FPS);
        let holds = |units: &[(i32, f32)]| {
            let f = self.force_of(units, &mix);
            share(super::army::Force { dps: f_sd + f.dps, hp: f_sh + f.hp }.strength(), f_thr)
        };
        let whole: Vec<(i32, f32)> = body.iter().map(|x| (x.1, 1.0)).collect();
        // what the front holds with everybody, asked once
        let held = if f_thr > 0.0 { holds(&whole) } else { 0.0 };
        // the members taken so far: the walk is asked for each once, as a size first needs it
        let (mut picked, mut next): (Vec<(i32, i32, f32)>, usize) = (Vec::new(), 0);
        let best = best_size(near.len(), |n| {
            while picked.len() < n && next < near.len() {
                let (_, u, def, pos) = near[next];
                next += 1;
                let t = self.def(def).map_or(f32::INFINITY, |d| self.walk_own(d, pos, stand, 0.0));
                if t <= walk {
                    picked.push((u, def, t));
                }
            }
            if picked.len() < n {
                return f32::NEG_INFINITY;
            }
            let units: Vec<(i32, f32)> = picked.iter().map(|p| (p.1, 1.0)).collect();
            let met: Vec<Met> = kinds
                .iter()
                .map(|&(r, w)| Met {
                    w: w / all,
                    ours: self.force_of(&units, &[(r, 1.0)]).strength(),
                    theirs: self.force_of(&[(r, 1.0)], &units).strength(),
                })
                .collect();
            let m: f32 = units.iter().filter_map(|x| self.def(x.0)).map(|d| d.value(self.defs.e_per_m)).sum();
            // away: each member's worth in the body for the job and its walk back, and the front's hold without them for
            // the longest of those
            let own: f32 = picked.iter().filter_map(|p| self.def(p.1).map(|d| self.in_body(d) * (left + p.2))).sum();
            let long = picked.iter().map(|p| left + p.2).fold(0.0, f32::max);
            let front = if f_thr > 0.0 {
                let mut rest = whole.clone();
                for p in &picked {
                    if let Some(i) = rest.iter().position(|r| r.0 == p.1) {
                        rest.swap_remove(i);
                    }
                }
                f_w * (held - holds(&rest)).max(0.0) * (long / h).min(1.0)
            } else {
                0.0
            };
            net(danger, stake, &met, m, own + front)
        });
        let Some((n, v)) = best else {
            g.log(&format!(
                "[ANV-ESCORT] f={} none #{b} to=({:.0},{:.0}) danger={danger:.2} stake={stake:.0} walk={walk:.0} free={free} soon={soon} near={}",
                g.frame, to.x, to.z, near.len()
            ));
            return;
        };
        let who: Vec<i32> = picked.iter().take(n).map(|p| p.0).collect();
        g.log(&format!(
            "[ANV-ESCORT] f={} go #{b} to=({:.0},{:.0}) stand=({:.0},{:.0}) danger={danger:.2} stake={stake:.0} net={v:.0} left={left:.0} walk={walk:.0} free={free} soon={soon} n={n} near={} who={who:?}",
            g.frame, to.x, to.z, stand.x, stand.z, near.len()
        ));
        // the constructor's own course, from where it is to the job
        let at = self.world.own.get(&b).map_or(to, |o| o.pos);
        let mut way = vec![at];
        way.extend(self.walk_route(g, bd.path_type, at, to, 0.0));
        way.push(to);
        let e = Escort { from, way, foe, reach, sent: n as i32 };
        for u in who {
            let place = self.world.own.get(&u).and_then(|o| self.escort_place(&e, b, o.pos, self.def(o.def)?.speed));
            self.army.escort.insert(u, b);
            self.army_move(g, u, place.unwrap_or(stand), "escort");
        }
        self.army.escorts.insert(b, e);
    }
}

#[cfg(test)]
mod escort_tests {
    use super::*;

    /// One raider for certain, `ours` strong against its 100
    fn one(ours: f32) -> Vec<Met> {
        vec![Met { w: 1.0, ours, theirs: 100.0 }]
    }

    /// `n` fighters of strength 80 and 50 metal, each worth `idle` where it stands, on a trip of `danger`
    fn trip(danger: f32, idle: f32) -> impl FnMut(usize) -> f32 {
        move |n| net(danger, 600.0, &one(80.0 * n as f32), 50.0 * n as f32, idle * n as f32)
    }

    /// The escort stands on the foe's side of the job, and round a cliff where the foe comes round it
    #[test]
    fn it_stands_where_the_foe_comes_from() {
        let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let to = p(1000.0, 0.0);
        let s = ahead(&[p(5000.0, 0.0), to], to, 300.0);
        assert!((s.x - 1300.0).abs() < 1.0 && s.z.abs() < 1.0, "{} {}", s.x, s.z);
        // the foe is east, its way comes in from the south
        let s = ahead(&[p(5000.0, 0.0), p(1000.0, 2000.0), to], to, 300.0);
        assert!((s.x - 1000.0).abs() < 1.0 && (s.z - 300.0).abs() < 1.0, "{} {}", s.x, s.z);
    }

    /// The constructor walks east, the foe comes from the east: the escort goes a round's walk and the foe's reach ahead
    /// of it, not to the job 5,000 away (v1a142)
    #[test]
    fn it_walks_ahead_of_its_constructor() {
        let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (way, foe) = ([p(0.0, 0.0), p(5000.0, 0.0)], [p(9000.0, 0.0), p(5000.0, 0.0)]);
        let s = with(&way, &foe, p(0.0, 0.0), 50.0, p(0.0, 0.0), 80.0, 300.0, 10.0);
        assert!((s.x - 800.0).abs() < 1.0, "{}", s.x);
        // a foe that comes from the side is met on that side
        let foe = [p(2500.0, 4000.0), p(5000.0, 0.0)];
        let s = with(&way, &foe, p(0.0, 0.0), 50.0, p(0.0, 0.0), 80.0, 300.0, 10.0);
        assert!(s.z > 100.0 && s.x > 500.0 && s.x < 900.0, "{} {}", s.x, s.z);
    }

    /// One far behind goes where it is there first, not to where the constructor is long gone; at the job it stands
    /// where it always did
    #[test]
    fn it_meets_its_constructor_on_the_way_and_stands_at_the_job() {
        let p = |x: f32| Vec3::new(x, 0.0, 0.0);
        let (way, foe) = ([p(0.0), p(5000.0)], [p(9000.0), p(5000.0)]);
        // there first from 3,833 on: (2,300 + s) / 80 = s / 50
        let s = with(&way, &foe, p(0.0), 50.0, p(-2000.0), 80.0, 300.0, 10.0);
        assert!(s.x >= 4133.0 && s.x < 4434.0, "{}", s.x);
        let s = with(&way, &foe, p(4950.0), 50.0, p(4000.0), 80.0, 300.0, 10.0);
        assert!((s.x - ahead(&foe, p(5000.0), 300.0).x).abs() < 1.0, "{}", s.x);
    }

    /// No way known: at the job. A foe nearer than it shoots: where it is, never beyond it
    #[test]
    fn it_never_stands_past_the_foe() {
        let p = |x: f32| Vec3::new(x, 0.0, 0.0);
        assert_eq!(ahead(&[], p(1000.0), 300.0).x, 1000.0);
        assert_eq!(ahead(&[p(1100.0), p(1000.0)], p(1000.0), 300.0).x, 1100.0);
    }

    /// A walk told deadly is no safe trip because nobody has died at the job yet; a safe one stays safe
    #[test]
    fn the_way_counts_where_nobody_died_at_the_job() {
        assert!((trip_danger(0.3, 60.0, f32::INFINITY) - 0.3).abs() < 1e-4);
        assert_eq!(trip_danger(0.0, 60.0, f32::INFINITY), 0.0);
        assert!(trip_danger(0.3, 60.0, 100.0) > 0.6);
    }

    /// A deadly trip gets its escort, and more than one: 107 of 128 constructors died alone (v1a135-140)
    #[test]
    fn a_deadly_trip_is_escorted() {
        let (n, v) = best_size(8, trip(0.4, 10.0)).unwrap();
        assert!(n >= 2 && v > 0.0, "{n} {v}");
    }

    /// The opposite: a safe trip gets nobody, and neither does one whose fighters are worth more where they stand
    #[test]
    fn a_safe_trip_or_a_busy_army_sends_nobody() {
        assert!(best_size(8, trip(0.01, 10.0)).is_none());
        assert!(best_size(8, trip(0.4, 300.0)).is_none());
    }

    /// The opposite: an escort that can't touch what comes (a ground gun under a Banshee) is not sent to die
    #[test]
    fn an_escort_that_cannot_hit_stays() {
        assert!(best_size(8, |n| net(0.9, 600.0, &one(0.0), 50.0 * n as f32, 0.0)).is_none());
    }

    /// One fighter that alone doesn't pay doesn't end the search for two that do
    #[test]
    fn two_are_tried_where_one_does_not_pay() {
        let worth = |n: usize| [-5.0, 40.0, 20.0][n.ilog2() as usize];
        assert_eq!(best_size(4, worth), Some((2, 40.0)));
    }
}
