//! The builder's nano jobs: kind `nano` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::Brain;
use crate::brain::command::Work;
use crate::brain::econ::{Eco, Pick};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};

/// A builder's help at a lab of ours (`Brain::assist_lab`)
pub(crate) struct LabHelp {
    pub lab: i32,
    /// the constructor in the yard it finishes, or the lab itself while it is a frame, the help over with it; none: the
    /// lab is helped for as long as it stays
    pub unit: Option<i32>,
    /// a help that ends by itself, so the job it goes before is put off and not given up: a constructor in the yard, one
    /// given the lab and not begun (`Brain::lab_given`: the lab is guarded, its frame having no id yet), or a lab's own
    /// frame (`sooner`)
    pub ends: bool,
    /// what it is worth, and how far that is over what it costs the job done instead
    pub v: f32,
    pub over: f32,
    /// the energy its draw would leave the store short; not given while above 0
    pub short: f32,
    /// the walk and the help: how long the job after it waits
    pub secs: f32,
    /// the other builder the side counts on to take the job put off meanwhile (`side_loss`'s taker), booked for it when
    /// the help is given (`Brain::counted_on`)
    pub taker: Option<i32>,
    pub note: String,
}

/// A job as `side_loss` hands it out over the crew: its kind, its site, its value begun now, and the builder whose share
/// or plan holds it
#[derive(Clone, Copy, Debug)]
struct Due {
    def: i32,
    pos: Vec3,
    v: f32,
    by: i32,
}

/// The jobs waiting on the crew: `lead` first, then the rest of the helper's own share (`mine`), then what the others hold
/// (`held`), each with its work as the split keys it (`Brain::work`).
/// - the helper's whole share, not its lead alone: every job behind the lead waits for the help too. With the lead alone,
///   Construction Vehicle #1210, 14 jobs in its share of the round and the first an extractor `v=1934 t=46`, was sent to
///   the Vehicle Plant's Rover for `v=1037` over the same 46 s at `side=194`, one job 46 s later of a 462 s horizon. It
///   stood there from 2:36 to 3:12 and went to a Solar. In four games to 6:00 a help put off 27 extractors, and 9 were
///   begun within a minute of when `side_loss` had them begun (sims nR_0-3, runs/sim/help_close.py; the energy put off
///   10 of 10). We had 8-10 extractors at 6:00, the same-map winners 13-15 (57d1df6a, 18a2046b, ea25036b)
/// - a place is one job whoever holds it; a need (energy, a lab, sight) is one job to each holder, its best a second:
///   a Solar and an Advanced Solar in one share answer the same shortage, and only one of them is built for it
fn waiting(lead: (Work, Due), mine: Vec<(Work, Due)>, held: Vec<(Work, Due)>) -> Vec<Due> {
    let mut seen: std::collections::BTreeSet<(Work, i32)> = std::collections::BTreeSet::new();
    std::iter::once(lead)
        .chain(mine)
        .chain(held)
        .filter(|(w, j)| j.v > 0.0 && seen.insert((*w, if matches!(w, Work::Site(..)) { 0 } else { j.by })))
        .map(|x| x.1)
        .collect()
}

/// What the crew gets done of a list of jobs over the horizon `h`: whoever is free first takes the job worth most a second
/// to it, and a job begun later is worth that much less. `crew`: (id, when it is free, where it stands then); `free`: the
/// builders that may be given any job, the rest take only their own; `busy`: a builder's seconds from a place to a job and
/// at it, none where it can't build it - with the last argument false the least they can be, by the line, without a walk.
/// Each choice walks only to the jobs that can still be the best a second (`nearest_of`): every builder walked to every
/// job, twice an ask, was 2.09 million of the 11.3 million walks of v1a80 replayed to 31:11 (owner, 2026-12-22: "1000 is
/// too many"). A job no way leads to is nobody's. With the sum, who takes the first job (`jobs[0]`, the lead) and when
fn crew_total(
    mut jobs: Vec<Due>,
    mut crew: Vec<(i32, f32, Vec3)>,
    free: &std::collections::BTreeSet<i32>,
    h: f32,
    busy: &dyn Fn(i32, Vec3, &Due, bool) -> Option<f32>,
) -> (f32, Option<(i32, f32)>) {
    let mut sum = 0.0;
    let lead_at = jobs.first().map(|j| (j.def, j.pos.x as i32, j.pos.z as i32));
    let mut taker = None;
    while !jobs.is_empty() {
        let Some(w) = (0..crew.len()).min_by(|&a, &b| crew[a].1.total_cmp(&crew[b].1)) else { break };
        let (id, t, at) = crew[w];
        if t >= h {
            break;
        }
        let any = free.contains(&id);
        // the seconds each job costs per metal it is worth, the least first: the most a second, asked as a shortest walk
        let per = |i: usize, walked: bool| {
            busy(id, at, &jobs[i], walked).map_or(f32::INFINITY, |s| s.max(1.0 / crate::brain::FPS) / jobs[i].v)
        };
        let open: Vec<usize> = (0..jobs.len()).filter(|&i| any || jobs[i].by == id).collect();
        let best = crate::brain::est::walk::nearest_of(open.len(), |n| per(open[n], false), |n| per(open[n], true))
            .filter(|b| b.0.is_finite())
            .map(|(p, n)| (open[n], p * jobs[open[n]].v));
        match best {
            Some((i, secs)) => {
                sum += jobs[i].v * (1.0 - t / h);
                if lead_at == Some((jobs[i].def, jobs[i].pos.x as i32, jobs[i].pos.z as i32)) {
                    taker = Some((id, t));
                }
                crew[w].1 = t + secs;
                crew[w].2 = jobs[i].pos;
                jobs.swap_remove(i);
            }
            None => {
                crew.swap_remove(w);
            }
        }
    }
    (sum, taker)
}

/// The side's jobs and builders as one weighing of builder `bid`'s helps finds them (`Brain::crew_with`), and what the
/// crew gets done with it there. The helps of one weighing differ only in how long they keep it away (`CrewWith::away`).
/// Worked out anew for each help, 397 different weighings were 1,574 in v1a80 replayed to 31:11, 521 in the worst
/// minute: one builder asked the same of every lab and of every constructor in a yard
struct CrewWith {
    jobs: Vec<Due>,
    crew: Vec<(i32, f32, Vec3)>,
    /// the builders that may be given any job
    free: std::collections::BTreeSet<i32>,
    h: f32,
    bid: i32,
    with: f32,
}

/// The ground's length between two places for each move type, as one weighing asked them (`Brain::crew_busy`)
type Walks = std::cell::RefCell<crate::det::HashMap<(i32, [u32; 4]), f32>>;

/// A builder's seconds from a place to a job and at it (`crew_total`)
type Busy<'a> = &'a dyn Fn(i32, Vec3, &Due, bool) -> Option<f32>;

impl CrewWith {
    /// What the crew gets done with `bid` free now, once for all its helps
    fn new(jobs: Vec<Due>, crew: Vec<(i32, f32, Vec3)>, free: std::collections::BTreeSet<i32>, h: f32, bid: i32, busy: Busy) -> Self {
        let (with, _) = crew_total(jobs.clone(), crew.clone(), &free, h, busy);
        CrewWith { jobs, crew, free, h, bid, with }
    }

    /// What the crew loses with `bid` away `secs` seconds from now: what it gets done with it, less without it; and who
    /// takes the lead then, and when
    fn away(&self, secs: f32, busy: Busy) -> (f32, Option<(i32, f32)>) {
        let mut crew = self.crew.clone();
        if let Some(me) = crew.iter_mut().find(|w| w.0 == self.bid) {
            me.1 += secs;
        }
        let (without, taker) = crew_total(self.jobs.clone(), crew, &self.free, self.h, busy);
        ((self.with - without).max(0.0), taker)
    }
}

/// Whether a help worth `v` can't be the one given beside the best so far (`best`: its energy short, what it is over): that
/// one is paid by the store, and is over by as much as this could be if it put nothing off. What it puts off is never below
/// 0, so it is not asked for. A best the store does not pay stands behind any help it does, whatever that is worth
fn beaten(best: Option<(f32, f32)>, v: f32) -> bool {
    best.is_some_and(|(short, over)| short <= 0.0 && over >= v)
}

/// The metal a second a build drawing `draw` is paid beside `others`, on `inc` a second: all of it while the income covers
/// both, else its share by draw, as the engine deals a shortage out (Recoil `AddBuildPower`)
fn paid(draw: f32, others: f32, inc: f32) -> f32 {
    draw * (inc / (draw + others).max(f32::EPSILON)).min(1.0)
}

/// A building of ours a builder is on or on its way to: its kind and place, the metal still to go in, the metal a second its
/// builder and the turrets there put in, when that begins, and what a second of it sooner is worth
pub(crate) struct YardWork {
    def: i32,
    at: crate::game::Vec3,
    left: f32,
    on: f32,
    from: f32,
    rate: f32,
}

/// What `mine` metal a second of build power, there from `start` on, is worth to the works `w` in its reach, each (metal left, power
/// on it, when it begins, worth of a second sooner). It helps one at a time, as the turrets do: the time it gives one it can't give
/// the next, so the works are taken in turn as they begin and `start` moves on with each
fn sooner_all(mine: f32, start: f32, others: f32, inc: f32, mut w: Vec<(f32, f32, f32, f32)>) -> f32 {
    w.sort_by(|a, b| a.2.total_cmp(&b.2).then(b.3.total_cmp(&a.3)));
    let (mut free, mut worth) = (start, 0.0);
    for (left, on, from, rate) in w {
        if let Some((saved, with)) = sooner(left, on, mine, others, on, inc, (free - from).max(0.0)) {
            worth += saved * rate;
            free = free.max(from) + with;
        }
    }
    worth
}

/// The metal a second a turret of `power` draws on the works in its `reach` of `at`, the mean over their metal
fn near_draw(work: &[YardWork], at: crate::game::Vec3, reach: f32, power: f32, per: impl Fn(&YardWork) -> f32) -> f32 {
    let near: Vec<(f32, f32)> = work.iter().filter(|w| w.at.d2(&at) <= reach).map(|w| (w.left, power * per(w))).collect();
    near.iter().map(|x| x.0 * x.1).sum::<f32>() / near.iter().map(|x| x.0).sum::<f32>().max(f32::EPSILON)
}

/// The builders worth calling to a build of `left` metal that pays `rate` a second from the day it stands, on which `power` metal a
/// second is spent without them: (the metal a second they add, what the jobs they leave lose by it). Each of `free` is (the
/// metal a second it adds, what its own job is worth a second, its walk), and comes when the build done sooner pays more than
/// its job waiting: the rule by which it comes once the frame stands (`assist_lab`)
fn crew(left: f32, rate: f32, power: f32, others: f32, inc: f32, mut free: Vec<(f32, f32, f32)>) -> (f32, f32) {
    free.sort_by(|a, b| (a.1 / a.0).total_cmp(&(b.1 / b.0)).then(a.2.total_cmp(&b.2)));
    let (mut on, mut lost) = (0.0, 0.0);
    for (mine, own, tt) in free {
        let Some((saved, with)) = sooner(left, power + on, mine, others, 0.0, inc, tt) else { continue };
        let puts_off = own * (tt + with);
        if rate * saved > puts_off {
            on += mine;
            lost += puts_off;
        }
    }
    (on, lost)
}

impl Brain {
    /// The mobile builders that would help `bid` build `d` at `pos`, a building that pays `rate` a second once it stands (`crew`):
    /// (their build power, what their own jobs lose by it, for the price to carry).
    /// One crew has one project: none is counted while another builder of ours is on a longer build, or on one as long. Every pick
    /// of a round once counted the same free builders at no cost, and each frame was built by one (`spare_bp`, sims kn_0-3)
    pub(crate) fn crew_for(&self, g: &Game, eco: &Eco, bid: i32, pos: crate::game::Vec3, d: &Def, rate: f32) -> (f32, f32) {
        let Some(b) = self.world.own.get(&bid).and_then(|o| self.def(o.def)) else { return (0.0, 0.0) };
        let longer = |u: &crate::world::Own| matches!(u.job, crate::world::Job::Build { def, .. } if self.def(def).is_some_and(|x| x.build_time >= d.build_time));
        if d.build_time <= 0.0 || self.world.own.values().any(|u| u.id != bid && longer(u)) {
            return (0.0, 0.0);
        }
        let h = self.horizon(g).max(f32::EPSILON);
        let per = d.cost_m / d.build_time;
        let of = |u: &crate::world::Own| {
            let ud = self.def(u.def).filter(|x| x.mobile && x.builder && x.build_speed > 0.0 && x.speed > 0.0)?;
            // along: the straight way, a builder's walk is asked when it is called
            Some((ud.build_speed * per, u.worth.0.max(0.0) / h, u.pos.d2(&pos) / ud.speed))
        };
        let free: Vec<_> = self.world.own.values().filter(|u| u.done && u.id != bid).filter_map(of).collect();
        let power = (b.build_speed + self.spare_bp(bid, pos, d)) * per;
        let (on, lost) = crew(d.cost_m, rate, power, eco.spend_m, eco.m_inc, free);
        (on / per.max(f32::EPSILON), lost)
    }

    /// The buildings our builders are on or will be on by their plans, within `h` seconds (`YardWork`). A second sooner is worth what the
    /// building brings a second, and what all the builder's later jobs bring, which come sooner by as much
    fn yard_work(&self, eco: &Eco, h: f32) -> Vec<YardWork> {
        let h = h.max(f32::EPSILON);
        let mut out = Vec::new();
        for u in self.world.own.values().filter(|u| u.done) {
            let crate::world::Job::Build { def, pos } = u.job else { continue };
            let Some(b) = self.def(u.def).filter(|b| b.mobile && b.build_speed > 0.0) else { continue };
            let part = self.def(def).and_then(|d| {
                let f = |q: &&crate::world::Own| !q.done && q.def == def && q.pos.d2(&pos) <= d.radius.max(16.0);
                self.world.own.values().find(f).map(|q| q.progress.clamp(0.0, 1.0))
            });
            let later: Vec<(i32, crate::game::Vec3, f32, f32)> = self.plans.get(&u.id).map_or(Vec::new(), |p| {
                p.jobs.iter().map(|(j, _)| (j.def, j.pos, j.value.max(0.0), j.busy)).collect()
            });
            let mut rest: f32 = later.iter().map(|j| j.2).sum();
            let mut t = 0.0;
            let now = (def, pos, u.worth.0.max(0.0), f32::NAN);
            for (k, (kind, at, worth, busy)) in std::iter::once(now).chain(later).enumerate() {
                let Some(d) = self.def(kind).filter(|d| d.build_time > 0.0) else { continue };
                let left = d.cost_m * if k == 0 { 1.0 - part.unwrap_or(0.0) } else { 1.0 };
                let on = (b.build_speed + self.spare_bp(u.id, at, d)) * d.cost_m / d.build_time;
                // along: the straight way to the first, a planned one's walk is in its time
                let walk = if k == 0 { if part.is_some() { 0.0 } else { u.pos.d2(&at) / b.speed.max(f32::EPSILON) } } else { (busy - self.build_secs(eco, b.build_speed, d)).max(0.0) };
                if t + walk > h {
                    break;
                }
                if k > 0 {
                    rest -= worth;
                }
                out.push(YardWork { def: kind, at, left, on, from: t + walk, rate: (worth + rest) / h });
                t += walk + left / on.max(f32::EPSILON);
            }
        }
        out
    }

    /// What a turret of kind `d` at `at`, up `start` seconds from now, is worth to the buildings in its reach (`sooner_all`)
    fn yard_worth(&self, eco: &Eco, d: &Def, at: crate::game::Vec3, start: f32, work: &[YardWork]) -> f32 {
        let near = work.iter().filter(|w| w.at.d2(&at) <= d.build_distance);
        // (its metal a second by the work's own price: the same power puts more metal a second into a dear, quick build)
        let per = |w: &YardWork| self.def(w.def).map_or(0.0, |x| x.cost_m / x.build_time.max(f32::EPSILON));
        let w: Vec<(f32, f32, f32, f32)> = near
            .map(|w| {
                let k = d.build_speed * per(w);
                (w.left / k.max(f32::EPSILON), w.on / k.max(f32::EPSILON), w.from, w.rate)
            })
            .collect();
        // metal binds as it does on the whole: what we spend beside it, and what comes in, by the turret's own draw
        let mean = near_draw(work, at, d.build_distance, d.build_speed, per);
        if mean <= 0.0 { 0.0 } else { sooner_all(1.0, start, eco.spend_m / mean, eco.m_inc / mean, w) }
    }

    /// The seconds `bid` takes to stand `d` at `pos` with all that build with it: the turrets in reach and the builders it pays to
    /// call (`crew_for`, by the `rate` a second it brings once it stands). With them the crew's power, and what their own jobs lose,
    /// for the price to carry. Priced as one builder's work a Starfall took 5,200 s and was refused 781 times in v1a230, and an
    /// anti-nuke, a converter and a Basilica were as slow (owner, 2026-12-29: "do you build everything with one builder?")
    pub(crate) fn crew_secs(&self, g: &Game, eco: &Eco, bid: i32, pos: crate::game::Vec3, d: &Def, rate: f32) -> (f32, f32, f32) {
        let own = self.world.own.get(&bid).and_then(|o| self.def(o.def)).map_or(0.0, |b| b.build_speed);
        let (crew, waits) = self.crew_for(g, eco, bid, pos, d, rate);
        (self.build_secs(eco, own + self.spare_bp(bid, pos, d) + crew, d), crew, waits)
    }

    /// Whom a frame `f` of ours just begun is worth calling: every builder on its way to a job not begun yet, near enough to be
    /// there before those on it are done, weighs it against that job (`help_given`). Asked only when it was free, a builder with a
    /// job never came: v1a230's Fusion Reactor at 30:00 stood 240 s with nobody beside the one builder
    pub(crate) fn call_crew(&mut self, g: &mut Game, f: i32) {
        let Some((at, begun_by, d)) = self.world.own.get(&f).filter(|o| !o.done).and_then(|o| Some((o.pos, o.begun_by, self.def(o.def)?))) else { return };
        let power = self.world.own.get(&begun_by).and_then(|o| self.def(o.def)).map_or(0.0, |b| b.build_speed) + self.spare_bp(begun_by, at, d);
        let alone = d.build_time / power.max(f32::EPSILON);
        let near = |o: &crate::world::Own| {
            // along: the straight way, the shortest: who is late by it is late by any
            self.def(o.def).is_some_and(|b| b.mobile && b.builder && b.speed > 0.0 && o.pos.d2(&at) / b.speed < alone)
        };
        let begun = |o: &crate::world::Own| match o.job {
            crate::world::Job::Build { def, pos } => self.world.own.values().any(|q| !q.done && q.def == def && q.pos.d2(&pos) <= d.radius.max(16.0)),
            _ => true,
        };
        let who: Vec<i32> = self.world.own.values().filter(|o| o.done && o.id != begun_by && near(o) && !begun(o)).map(|o| o.id).collect();
        for b in who {
            self.help_given(g, b);
        }
    }
}

#[cfg(test)]
mod crew_tests {
    use super::{crew, sooner_all};

    /// A turret (power 1) beside a long build on which one builder of its power works is worth the time it saves, 50 of 100 s.
    /// Four turrets there already leave the fifth little; one work after another is helped in turn, not both at once; and one done
    /// before it stands, or with no metal to spare, gives nothing
    #[test]
    fn a_turret_is_worth_the_buildings_it_brings_sooner() {
        let one = sooner_all(1.0, 0.0, 0.0, 100.0, vec![(100.0, 1.0, 0.0, 2.0)]);
        assert!((one - 100.0).abs() < 1e-3, "{one}");
        let fifth = sooner_all(1.0, 0.0, 0.0, 100.0, vec![(100.0, 5.0, 0.0, 2.0)]);
        assert!(fifth < 10.0, "{fifth}");
        let both = sooner_all(1.0, 0.0, 0.0, 100.0, vec![(100.0, 1.0, 0.0, 2.0), (100.0, 1.0, 0.0, 2.0)]);
        assert!(both > one && both < 2.0 * one, "{both}");
        assert_eq!(sooner_all(1.0, 150.0, 0.0, 100.0, vec![(100.0, 1.0, 0.0, 2.0)]), 0.0);
        assert_eq!(sooner_all(1.0, 0.0, 0.0, 0.0, vec![(100.0, 1.0, 0.0, 2.0)]), 0.0);
    }

    /// v1a229 at 27:00: a Fusion Reactor (3,600 metal, 59,000 build time, 14.6 metal a second by converters) and a Construction Bot
    /// (85). Four more with little to do come, and the price carries their jobs. The opposites: those with better jobs stay, a Wind
    /// Turbine stands before anybody comes, and with no metal to spare nobody is called
    #[test]
    fn a_reactor_calls_the_builders_it_pays_for() {
        let per = 3600.0 / 59000.0;
        let bots = |own: f32| vec![(85.0 * per, own, 30.0); 4];
        let (on, lost) = crew(3600.0, 14.6, 85.0 * per, 10.0, 60.0, bots(1.0));
        assert!((on - 4.0 * 85.0 * per).abs() < 1e-2 && lost > 0.0, "{on} {lost}");
        assert_eq!(crew(3600.0, 14.6, 85.0 * per, 10.0, 60.0, bots(20.0)), (0.0, 0.0));
        assert_eq!(crew(43.0, 0.19, 85.0 * 43.0 / 1680.0, 10.0, 60.0, vec![(2.2, 0.1, 30.0)]), (0.0, 0.0));
        assert_eq!(crew(3600.0, 14.6, 85.0 * per, 60.0, 0.0, bots(1.0)), (0.0, 0.0));
    }
}

/// What a builder brings a frame others are building, `left` metal still to go in: (the seconds it is done sooner, the
/// seconds the builder is on it), none when the frame is done before it gets there. `crew` and `mine` are the metal a second
/// drawn by those on it and by this builder, `others` what else we spend with this builder's own job left out, `own` that
/// job's draw, `inc` what comes in, `tt` the walk.
/// The metal limits it: a frame that takes all we earn already is paid no more by one builder more, and nothing is saved
fn sooner(left: f32, crew: f32, mine: f32, others: f32, own: f32, inc: f32, tt: f32) -> Option<(f32, f32)> {
    let before = paid(crew, others + own, inc);
    let rest = left - before * tt;
    if before <= 0.0 || rest <= 0.0 {
        return None;
    }
    let with = rest / paid(crew + mine, others, inc).max(f32::EPSILON);
    Some(((rest / before - with).max(0.0), with))
}

#[cfg(test)]
mod sooner_tests {
    use super::sooner;

    /// the metal an Advanced Bot Lab takes a second from one Construction Bot: 2,600 metal, build time 25,000, power 80
    const BOT: f32 = 2600.0 * 80.0 / 25000.0;

    /// v1a102 at 10:00, Salt Reef 4v4: the frame at 0.16, one Construction Bot on it, 23 metal a second in, the energy
    /// full; it was done 4:13 later. A second bot 15 s away saves more than a minute of that
    #[test]
    fn a_second_builder_brings_the_first_advanced_lab_sooner() {
        let (saved, with) = sooner(2600.0 * 0.84, BOT, BOT, 7.0, 7.0, 23.0, 15.0).unwrap();
        assert!(saved > 60.0, "{saved}");
        assert!(with < 200.0, "{with}");
    }

    /// the opposite: the lab takes all we earn already, one more builder adds nothing
    #[test]
    fn a_lab_that_takes_all_the_metal_gains_nothing() {
        let (saved, _) = sooner(2000.0, 30.0, BOT, 0.0, 0.0, 23.0, 0.0).unwrap();
        assert!(saved < 0.01, "{saved}");
    }

    /// nor does one that gets there after it is done
    #[test]
    fn a_builder_too_far_away_brings_nothing() {
        assert!(sooner(200.0, BOT, BOT, 0.0, 0.0, 23.0, 60.0).is_none());
    }
}

impl Brain {
    /// A builder building (nano turret): its build power where the work is
    pub(crate) fn job_nano(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, .. } = *cx;
        let out = &mut cx.out;
        if d.builder && !d.factory && d.build_speed > 0.0 {
            // a construction turret is build power for a lab of ours in its reach: the lab makes more of the same
            // units, as a second lab would, for the turret's cost and without a lab's frame - the share of the lab's
            // draw its build power adds (rs106: 8 tier-1 labs, 4000 metal of frames, against BARb's one lab and 4
            // turrets; the option was never offered, a static builder fell through every case)
            let labs: Vec<(i32, Vec3)> = self
                .world
                .own
                .values()
                .filter(|q| {
                    q.done
                        && self
                            .def(q.def)
                            .is_some_and(|qd| qd.factory && qd.build_speed > 0.0)
                })
                .map(|q| (q.def, q.pos))
                .collect();
            // each lab valued from where it stands (the turret goes up within its build range of it), and a site searched
            // only at the best lab, then the next while none is found: searched at every lab first, a pick with five labs
            // spent 10 ms on the turret alone (v1a04 replayed, 40:00: `nano=10/1`, `lab.site`, `walls`)
            // the metal it takes, as a lab's: the free flow first, then what our spending uses now, which no longer makes
            // what our labs make of it
            let owed: f32 = self
                .world
                .own
                .values()
                .filter(|q| !q.done)
                .filter_map(|q| {
                    self.def(q.def).filter(|qd| !qd.mobile).map(|qd| {
                        qd.cost_m * (1.0 - q.hp / qd.health.max(f32::EPSILON)).clamp(0.0, 1.0)
                    })
                })
                .sum();
            // what a turret at lab `ldef` (at `lp`) working from `start` seconds on makes over the horizon: (made, kept,
            // energy bought, note); none when it starts too late to work
            let worth = |eco: &Eco, ldef: &Def, lp: Vec3, start: f32| -> Option<(f32, f32, f32, String)> {
                let (ldm, _) = self.lab_draw(ldef);
                let dm = ldm * d.build_speed / ldef.build_speed;
                let left = (h - start).max(0.0);
                if left <= 0.0 {
                    return None;
                }
                // - the free flow is what the forecast's jobs leave unspent (`Eco::unspent_m`), and the store over the
                // turret's life. Read as income less every job's full draw, walking builders' too (`spend_m`), the turret
                // was `free=0.0 disp=9.3 v=-321` at 3:13 and `free=1.0` at 3:17 while the store rose 12 a second, 504 to
                // 1,750 by 4:50 (sim tw52 f=5792, f=5912; the forecast had it: 1,178 foreseen at 4:15, 1,226 there). At
                // 5:04, the metal full, the energy for it was gone, and 193 metal was thrown away by 5:00
                let free = (eco.unspent_m + (eco.m_cur - owed) / left)
                    .max(0.0)
                    // - and never less than what the forecast throws away (`Eco::spill_m`, the store full while the
                    // builders walk to their jobs): counted from the jobs given alone, `spend=43.6` against the
                    // engine's measured 21.6, the metal store sat full at 10, 20 and 25 minutes (self41 f=18316,
                    // `room=0`) while every lab and turret read `free=0`
                    .max(eco.spill_m / h.max(f32::EPSILON))
                    // - or what it throws away while the builders' planned jobs run (`Eco::spill_m_plan`), spread over the
                    // turret's life: no plan of ours spends it. The turret read `free=0.0 v=-531` at 4:16 with 1153 metal
                    // banked and 13400 thrown away in the forecast, the builders' 45 planned jobs counted (sim self88
                    // f=7681), and came at 5:16 with 1749 banked (same-map winners 217 at 5:00). A turret only: a new lab
                    // on it, a Vehicle Plant at 3:55 and a second Bot Lab at `v=190058` (2:31) took the builders off the
                    // extractors (8 by 5:00 against 13; sim self89)
                    .max(eco.spill_m_plan / left.max(f32::EPSILON));
                let disp = (dm - free).max(0.0).min(eco.spend_m);
                let flow = dm.min(free + disp);
                let e_ratio = if eco.dem_m > 0.0 {
                    eco.dem_e / eco.dem_m
                } else {
                    0.0
                };
                let e_free = ((eco.e_inc + eco.e_cur / left - eco.dem_e).max(0.0) + disp * e_ratio)
                    // - and never less than the energy the forecast throws away while its jobs run (`Eco::spill_e`, a total,
                    // over the lab's time left): counted from what the jobs want (`dem_e`), the lab read `eFree=0.0 made=0`
                    // with energy thrown away at 27.8/s and priced at pE=0.017 (self44 f=9781); spread as a rate over the
                    // lab's whole life it read `eFree=30.0` at f=1 with no job given and put the lab 20th (gate23)
                    .max(eco.spill_e / left);
                // with the energy it needs bought where that leaves more (Brain::fed_output, as a lab's)
                let (made, e_free, e_bought) = self.fed_output(g, eco, ldef, lp, flow, e_free, start, left);
                // what it takes leaves our spending only once the turret works (`start`), with the same energy: valued
                // from now, the kept units met the enemy early (force) while the turret's met it late, so the turret
                // read as a loss whatever it added (rs206 f=1785: `nano:armnanotc v=-3686 made=7566 kept=10966`;
                // f=4965 `made=4808 kept=6584`) - no Construction Turret before 16:13, as the lab bug (#139)
                let kept = if disp > 0.0 {
                    self.lab_output_value(g, eco, ldef, lp, disp * left, e_free.min(disp * e_ratio) * left, start, left)
                } else {
                    0.0
                };
                let note = format!(
                    "lab={} bp={:.0}/{:.0} dm={dm:.1} free={free:.1} disp={disp:.1} eBought={e_bought:.0} made={made:.0} kept={kept:.0} left={left:.0}",
                    ldef.name, d.build_speed, ldef.build_speed
                );
                Some((made, kept, e_bought, note))
            };
            // a turret of this kind already going up, its frame standing or its builder on the way (`Job::Build` of it),
            // is joined before another is begun: the same work split over two sites puts both off, and put on one the
            // first stands sooner and helps with the next. Each builder priced its own new site, so six sites of the
            // Construction Turret were picked between 20:30 and 21:00 and four came within 76 s of each other (owner's game
            // 2026-12-19 on Comet Catcher, `nano:cornanotc` at 1230 s; owner: "if you build one by one in the earlier
            // stages the rest gets build faster.. especially if you have no other around until then"). Four builders of
            // 85 build power on its 5,312 of work: 62 s for all four begun apart, against 16, 25, 33 and 38 s one by one
            // with the done ones helping
            let foot = (d.xsize.max(d.zsize) * 8) as f32;
            let mut open: Vec<(Vec3, f32, Option<i32>)> = self
                .world
                .own
                .values()
                .filter(|q| !q.done && q.def == opt)
                .map(|q| (q.pos, q.progress.clamp(0.0, 1.0), Some(q.id)))
                .collect();
            for q in self.world.own.values().filter(|q| q.id != o.id) {
                if let crate::world::Job::Build { def, pos } = q.job {
                    if def == opt && !open.iter().any(|f| f.0.d2(&pos) <= foot) {
                        open.push((pos, 0.0, None));
                    }
                }
            }
            // - joined where this builder comes before the frame is done without it: the build power on it now (the
            // builders given it, the turrets helping it), this builder's own left out, each frame at the lab it serves
            let mut join: Option<((f32, f32), f32, Vec3, String)> = None;
            let mut joinable = false;
            for &(fp, part, fid) in &open {
                let on: f32 = self
                    .world
                    .own
                    .values()
                    .filter(|q| q.id != o.id && q.done)
                    .filter(|q| match q.job {
                        crate::world::Job::Build { def, pos } => def == opt && pos.d2(&fp) <= foot,
                        crate::world::Job::Assist(t) => Some(t) == fid,
                        _ => false,
                    })
                    .filter_map(|q| self.def(q.def).map(|qd| qd.build_speed))
                    .sum();
                let Some(&(ld, lp)) = labs
                    .iter()
                    .filter(|l| self.def(l.0).is_some_and(|ld| fp.d2(&l.1) <= d.build_distance + (ld.xsize.max(ld.zsize) * 8) as f32 / 2.0))
                    .min_by(|a, b| a.1.d2(&fp).total_cmp(&b.1.d2(&fp)))
                else {
                    continue;
                };
                let Some(ldef) = self.def(ld) else { continue };
                let tt = self.travel_secs(g, b, o.pos, fp);
                if !tt.is_finite() {
                    continue;
                }
                let rest = 1.0 - part;
                let alone = if on > 0.0 { self.build_secs(eco, on, d) * rest } else { f32::INFINITY };
                if tt >= alone {
                    continue;
                }
                joinable = true;
                // the work left when it comes, done at the joint power
                let with = tt + self.build_secs(eco, on + b.build_speed, d) * rest * (1.0 - tt / alone).clamp(0.0, 1.0);
                let Some((_, _, _, note)) = worth(eco, ldef, lp, with) else { continue };
                // what it adds is the turret sooner: the same turret done by the others alone, at their finish, is the
                // side's without it, and its metal is paid either way. A frame nobody works on is all its own, the
                // metal left in it included
                let v = eco.valued(|e| {
                    let net = |start: f32| worth(e, ldef, lp, start).map_or(0.0, |(made, kept, bought, _)| made - kept - bought);
                    if alone.is_finite() { net(with) - net(alone) } else { net(with) - e.cost(d) * rest }
                });
                if join.as_ref().is_none_or(|j| v.0 > j.0 .0) {
                    join = Some((v, with, fp, format!("[join {} on={on:.0} part={part:.2} alone={alone:.0} with={with:.0} {note}]", fid.map_or("planned".into(), |f| format!("#{f}")))));
                }
            }
            if joinable {
                // no second site while one going up takes this builder sooner: the turret after it is begun once it stands
                if let Some(((v, face), busy, pos, note)) = join {
                    out.push(Pick { def: opt, pos, value: v, face, busy, what: "nano", note, from: 0.0, pair: None, risk: 0.0, fight: None });
                } else {
                    self.kind_why.borrow_mut().insert(opt, "joined".into());
                }
                // one turret at a time while one is going up (owner, 2026-12-19: "just saw you build 5 construction turrets
                // at once.. if you build one by one in the earlier stages the rest gets build faster"): no new site here
                return Then::NextOption;
            }
            // - or by the buildings in its reach, which it helps to put up unasked: the larger of the two, for it does one at a time.
            //   A turret was worth only what a lab made with it: v1a230 had 9 at 20:00-30:00 and 12 at 30:00-40:00 where they had
            //   27 and 50, ours with work in reach at 95 % of the looks and more (owner, 2026-12-29: "punish yourself for wasting
            //   their build power or not having them")
            let work = self.yard_work(eco, h);
            let mut cands: Vec<((f32, f32), f32, String, i32, Vec3)> = Vec::new();
            for &(ld, lp) in &labs {
                let Some(ldef) = self.def(ld) else { continue };
                let tt = self.travel_secs(g, b, o.pos, lp);
                if !tt.is_finite() {
                    continue;
                }
                let tb = self.build_secs(eco, b.build_speed, d);
                let Some((_, _, _, note)) = worth(eco, ldef, lp, tt + tb) else { continue };
                let yard = self.yard_worth(eco, d, lp, tt + tb, &work);
                let v = eco.valued(|e| {
                    worth(e, ldef, lp, tt + tb).map_or(0.0, |(made, kept, bought, _)| (made - kept - bought).max(yard) - e.cost(d))
                });
                cands.push((v, tb, format!("[{note} yard={yard:.0}]"), ld, lp));
            }
            // and beside a building going up away from every lab
            for w in work.iter().filter(|w| labs.iter().all(|l| l.1.d2(&w.at) > d.build_distance)) {
                // along: the straight way, the walk is asked once its site is found
                let start = o.pos.d2(&w.at) / b.speed.max(f32::EPSILON) + self.build_secs(eco, b.build_speed, d);
                let yard = self.yard_worth(eco, d, w.at, start, &work);
                if yard > 0.0 {
                    cands.push((eco.valued(|e| yard - e.cost(d)), self.build_secs(eco, b.build_speed, d), format!("[yard={yard:.0}]"), w.def, w.at));
                }
            }
            cands.sort_by(|a, b| b.0 .0.total_cmp(&a.0 .0));
            // why no lab gave the turret a pick, said in `[ANV-BELOW] no job of` in place of `unpriced` (sim gate,
            // 4326248: every builder read `armnanotc:unpriced` from 7:00 with the metal store full and the plant making
            // Rovers on the metal no job spent, and the log could not say which step dropped the turret)
            let mut why: Vec<String> = Vec::new();
            if cands.is_empty() {
                why.push(format!("nolab[labs={}]", labs.len()));
            }
            let best = cands.into_iter().find_map(|(v, tb, note, ld, lp)| {
                let ldef = self.def(ld)?;
                // the site every other building takes (`site`): off the labs' door lanes and never closing a pocket.
                // Asked of the engine alone, a turret went up flush between the Cortex lab and its Solars and an extractor
                // and shut 35 squares a commander stands on (sim self128 team 1, 1:20, cornanotc at (6600,3272))
                let Some(pos) = self.site(g, opt, lp, d.build_distance) else {
                    why.push(format!("nosite@{}", ldef.name));
                    return None;
                };
                // in reach: its build range to the lab's footprint edge
                let reach = d.build_distance + (ldef.xsize.max(ldef.zsize) * 8) as f32 / 2.0;
                if pos.d2(&lp) > reach {
                    why.push(format!("far@{}[{:.0}>{reach:.0}]", ldef.name, pos.d2(&lp)));
                    return None;
                }
                let tt = self.travel_secs(g, b, o.pos, pos);
                if !tt.is_finite() {
                    why.push(format!("noway@{}", ldef.name));
                }
                tt.is_finite().then_some((v, tt + tb, pos, note))
            });
            if best.is_none() && !why.is_empty() {
                self.kind_why.borrow_mut().insert(opt, why.join("/"));
            }
            if let Some(((v, face), busy, pos, note)) = best {
                // a site at one lab is the turret's site: `site` marks a miss at each lab it searched, and the pick line
                // read `nosite=armnanotc` beside the turret it took at another lab (v2a03 team 1, 20-30 min: 79 picks,
                // `nosite=...armnanotc | nano:armnanotc@1144,792 v=680`)
                self.site_miss.borrow_mut().remove(&opt);
                out.push(Pick {
                    def: opt,
                    pos,
                    value: v,
                    face,
                    busy,
                    what: "nano",
                    note,
                    from: 0.0,
                    pair: None, risk: 0.0, fight: None,
                });
            }
            // a construction turret is weighed by this kind alone: at its best lab or at none, the option is done with
            return Then::NextOption;
        }
        Then::NextKind
    }

    /// The energy our store is short of while builder `o` (kind `b`) helps `to`, `tt` seconds away, drawing `de` a second: it
    /// draws until it is weighed again (`REDECIDE_FRAMES`). One already there has its draw in the forecast, whose store stops
    /// at 0: what it can't pay is in the forecast's gaps (`Eco::gap_e`), less what the producer this builder would put up
    /// instead answers by then. Asked with a draw of nothing, a help once begun was never refused: the commander went to the
    /// Vehicle Plant at 4:19 on a store that paid its first 10 s, stayed past 4:30 with the path at 0 from 10 s on, and the
    /// store went 1,091 -> 1 by 4:49 at 347 a second drawn on 238 (sim cal3_2 f=7772-8685, the stall stop gate)
    pub(crate) fn help_short(&self, g: &Game, _eco: &Eco, o: &crate::world::Own, _b: &Def, to: i32, tt: f32, de: f32) -> f32 {
        let secs = crate::brain::army::REDECIDE_FRAMES as f32 / crate::brain::FPS;
        // asked of the side's one energy decision (`e_decide`): one on its way draws `de` from when it gets there; one
        // already there draws in the forecast, and what it can't pay shows in the forecast's gaps, which the decision
        // sets against the producer our builders would stand by then
        let on = matches!(o.job, crate::world::Job::Assist(l) if l == to);
        if on && de <= 0.0 {
            return 0.0;
        }
        let (from, total) = if on { (0.0, 0.0) } else { (tt, de * secs) };
        self.e_decide(g, o.id, g.unit_def(to), from, 0.0, secs, total, 0.0, false).map_or(0.0, |x| x.1)
    }

    /// `help_short` for a frame of kind `def` going up: the builder draws its energy at its own build power, as the one
    /// that placed it does. The two helps given to a frame when no job pays asked nothing: the commander, refused a Radar
    /// Tower for 153 energy short at 3 s, was on its way to an Advanced Solar at 189 energy a second, sent 11 s before on
    /// its yield for the metal alone, and the store went 563 -> 1 by 4:26 (sim cal9_10 f=7397-7980, the stall stop gate)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn frame_short(&self, g: &Game, eco: &Eco, o: &crate::world::Own, b: &Def, to: i32, tt: f32, def: i32) -> f32 {
        let e = self.def(def).map_or(0.0, |d| d.cost_e / d.build_time.max(f32::EPSILON));
        self.help_short(g, eco, o, b, to, tt, e * b.build_speed)
    }

    /// What our whole side loses when builder `bid` gives `secs` seconds to a lab instead of beginning `lead` now: every
    /// job our builders' kept plans and shares of this round hold, `lead` and the rest of `bid`'s own share (`mine`) among
    /// them (`waiting`), handed out over all our builders twice - with `bid` free now,
    /// and with it free only after the help - and the value of the first less that of the second. Whoever is free first
    /// takes the job worth most a second to it, and a job begun later in the horizon is worth that much less. A builder
    /// guarding a lab is the lab's and takes none, unless this round prices it.
    /// Weighed against its own best job as if nobody else could do it, the help lost nearly every time: seven builders each
    /// kept its own job and the plant worked alone, 4.5-6 metal a second of units from 3:00 to 5:00 with ~1,000 metal lying
    /// in store, army 273 at 5:00 (sims cal14_1-16; the 3 same-map winners' plants 7-11, army 468-815, 120-250 in store).
    /// Owner, 2026-12-14: "you will never win if every units decides for itself without any plan or overall awareness".
    /// - a job is taken only by the builder whose kept plan holds it (`lead` by `bid`), or by one that holds no plan, which
    ///   the round prices next (`Brain::split`): a busy builder follows its own plan when its job ends. Taken by whoever was
    ///   free first, each of our 13-15 builders that put a Construction Turret first was sent to a plant instead for 59-70
    ///   s at `side=0-443` against the turret's `v=6795-8030` ("someone else builds it"), re-sent at every re-weigh, and
    ///   nobody did: builder #2050 6 times 8:13-10:31, the turret first in 44 picks 5:00-11:00 and the first one begun at
    ///   10:36, our real draw 33.8 metal a second against 57.1 made and the store at 1,300-2,450 from 8:00 (the gate's
    ///   game 2026-12-15, the `spill` stop at 11:00; the 3 same-map winners' first turrets 5:33-6:48, runs/replays.db)
    /// - nor by one the round has already given a share (`Brain::offers`), which is weighed after `bid`: it takes its own
    ///   jobs. Read as holding no plan, the commander was counted on for Construction Vehicle #1161's extractor at once
    ///   (`v=3124 ... v=455 over the lead, side=0 taker=#1000@0`) in the round whose split had given it another one,
    ///   where it went one frame later (sim nR_0 f=5747-5751)
    /// Read from the kept plans, the shares and the positions the world holds: no engine question. With the loss, the builder the
    /// lead goes to and when, with `bid` away (logged in the help's `side=` note, to see whom the help counts on)
    /// - `crew_with` is the part that is the same for every help of one weighing, `side_loss` the seconds of one of them
    fn side_loss(&self, c: &CrewWith, walks: &Walks, secs: f32) -> (f32, Option<(i32, f32)>) {
        self.tally("side_loss");
        c.away(secs, &|u, at, j, walked| self.crew_busy(walks, u, at, j, walked))
    }

    /// The seconds builder `u` takes from `at` to job `j` and at it; none where it can't build it. `walked` false: the
    /// least they can be, by the line. The ground is asked once for each move type (`walks`): the builders of one move
    /// type walk one way, each at its own speed and reach
    fn crew_busy(&self, walks: &Walks, u: i32, at: Vec3, j: &Due, walked: bool) -> Option<f32> {
        let d = self.world.own.get(&u).and_then(|o| self.def(o.def)).filter(|d| d.options.contains(&j.def))?;
        let walk = if walked {
            self.work_secs_by(d, at, j.pos, || {
                let path = if d.flies { -1 } else { d.path_type };
                let key = (path, [at.x.to_bits(), at.z.to_bits(), j.pos.x.to_bits(), j.pos.z.to_bits()]);
                *walks.borrow_mut().entry(key).or_insert_with(|| self.walk_len(d, at, j.pos))
            })
        } else {
            self.line_own(d, at, j.pos, d.build_distance)
        };
        Some(walk + self.def(j.def)?.build_time / d.build_speed)
    }

    /// The jobs waiting and the builders there are for them, as every help of `bid` over `lead` and `mine` in one weighing
    /// finds them, and what they get done with `bid` free (`side_loss` reads it for each help)
    fn crew_with(&self, g: &Game, bid: i32, lead: &Pick, mine: &[Pick], walks: &Walks) -> CrewWith {
        let h = self.horizon(g).max(f32::EPSILON);
        let due = |j: &Pick, by: i32| (self.work(j), Due { def: j.def, pos: j.pos, v: j.value, by });
        // its own share, the best a second first: the first of each need is the one it is counted by (`waiting`)
        let rate = |j: &Pick| j.value / j.busy.max(1.0 / crate::brain::FPS);
        let mut own: Vec<&Pick> = mine.iter().filter(|j| j.value > 0.0).collect();
        own.sort_by(|a, b| rate(b).total_cmp(&rate(a)));
        let mut jobs = waiting(
            due(lead, bid),
            own.into_iter().map(|j| due(j, bid)).collect(),
            self.plans
                .iter()
                .flat_map(|(&u, p)| p.jobs.iter().map(move |(j, _)| (j, u)))
                .chain(self.offers.iter().filter(|(u, _)| **u != bid).flat_map(|(&u, of)| of.jobs.iter().map(move |j| (j, u))))
                .map(|(j, u)| due(j, u))
                .collect(),
        );
        // the builders that hold no plan and no share of this round: any job is theirs to be given
        let planless: std::collections::BTreeSet<i32> = self
            .world
            .own
            .keys()
            .copied()
            .filter(|u| *u != bid && !self.offers.contains_key(u) && self.plans.get(u).is_none_or(|p| p.jobs.is_empty()))
            .collect();
        // our builders: when each is free, and where it stands then
        let mut crew: Vec<(i32, f32, Vec3)> = Vec::new();
        for o in self.world.own.values().filter(|o| o.done && !self.army.has(o.id)) {
            let Some(d) = self.def(o.def).filter(|d| d.builder && d.mobile && d.build_speed > 0.0) else { continue };
            if o.id == bid {
                crew.push((o.id, 0.0, o.pos));
                continue;
            }
            match &o.job {
                crate::world::Job::Assist(t)
                    if !self.offers.contains_key(&o.id) && self.world.own.get(t).is_some_and(|q| q.done && self.def(q.def).is_some_and(|x| x.factory)) => {}
                // its time left from the frame it raises: what the frame lacks at the builder's draw. Timed from the
                // job's order (`job_frame`), the walk to the site was counted as building: Construction Vehicle #1154,
                // sent at f=8853 to a Solar 24 s away, read free at f=10008 with its Solar half up, and every helper
                // weighed then counted on it to take the lead job (`side=0 taker=#1154@0`, 6 times by f=10370): three
                // Construction Vehicles guarded the plants, nobody took the Advanced Solar, and metal stood at 1,100-1,900
                // 5:00-9:00 against the same-map winners' 217-366 (sim jq1; jq0 by vs_winners)
                crate::world::Job::Build { def, pos } => {
                    let left = self.def(*def).map_or(0.0, |b| {
                        let foot = (b.xsize.max(b.zsize) * 8) as f32;
                        let frame = self.world.own.values().find(|q| !q.done && q.def == *def && q.pos.d2(pos) <= foot);
                        match frame {
                            Some(q) if o.spend > 0.0 => (1.0 - q.progress.clamp(0.0, 1.0)) * b.cost_m / o.spend,
                            _ => self.travel_line_secs(d, o.pos, *pos) + b.build_time / d.build_speed,
                        }
                    });
                    crew.push((o.id, left, *pos));
                }
                // any other work holds it too: till its kept plan resumes (`Plan::frame`, put off while wrecks or a lab's
                // help come first), and at least the walk to where it goes. Read as free now, Construction Vehicle #1105
                // sent to reclaim a wreck 9 s off was counted on to take the Advanced Solar at once (`side=0
                // taker=#1105@0`), four Construction Vehicles guarded the Vehicle Plant from 7:40, the Solar was not
                // begun and metal stood full at 2,050 from 7:00 to 10:00 against the same-map winners' 62-366 (sim jf3
                // f=14288-14313)
                job => {
                    let wait = self
                        .plans
                        .get(&o.id)
                        .filter(|p| !p.jobs.is_empty())
                        .map_or(0.0, |p| (p.frame - g.frame).max(0) as f32 / crate::brain::FPS);
                    let (walk, at) = match job {
                        crate::world::Job::Reclaim(p) | crate::world::Job::Move(p) => (self.travel_line_secs(d, o.pos, *p), *p),
                        _ => (0.0, o.pos),
                    };
                    crew.push((o.id, wait.max(walk), at));
                }
            }
        }
        // with nobody who may take another's job, each builder does its own list whatever `bid` does: only its own counts
        if !crew.iter().any(|c| planless.contains(&c.0)) {
            crew.retain(|c| c.0 == bid);
            jobs.retain(|j| j.by == bid);
        }
        // (a walk asked for the crew with `bid` is the same walk for the crew without it: `walks` holds one weighing's)
        CrewWith::new(jobs, crew, planless, h, bid, &|u, at, j, walked| self.crew_busy(walks, u, at, j, walked))
    }

    /// A builder's build power at a lab of ours that is producing, over `window` seconds of its time: the units it adds,
    /// from the metal and energy nothing else spends (as `job_nano`'s turret, which is the same build power at a cost).
    /// The lab `(id, value, note)` worth most. A player puts spare constructors on the lab when the store fills; the
    /// builder was sent to a lab only when no job paid, and then to the nearest unfinished building first (self59-62:
    /// the metal store full from 6:00 to the end, the Bot Lab at its own 150 build power).
    /// `lead` is the job it would do instead and `mine` the rest of its share, at what the whole side loses when it does not (`side_loss`). Two helps are weighed at each lab, and the one furthest over
    /// what it costs the lead is given:
    /// - the constructor in its yard finished sooner: over with that unit, so the lead is only put off by those seconds;
    ///   (our first lab of a tier above, while still a frame, is finished sooner in the same way);
    /// - more of what the lab makes, as long as it stays: it is done in place of the lead.
    /// Neither is given where its draw would empty the energy store (`e_decide`, the side's one energy decision, as every build is asked).
    /// `finish_only`: only the first kind is weighed, for a builder following a plan, which waits for a unit finished but
    /// does not give its job up for the lab's output. Weighed with both and handed the best, the plan was handed the
    /// lab's output (`over=234`), refused it, and never saw the Construction Vehicle in the yard 14 s sooner worth 44: the
    /// commander walked 59 s to an extractor and the vehicle was done alone (sim ln5 f=2326, the boost stop gate at 1:38)
    pub(crate) fn assist_lab(&self, g: &Game, eco: &Eco, bid: i32, window: f32, lead: Option<&Pick>, mine: &[Pick], finish_only: bool) -> Option<LabHelp> {
        let o = self.world.own.get(&bid)?;
        let b = self.def(o.def).filter(|b| b.builder && b.mobile && b.build_speed > 0.0)?;
        // a builder another's help counted on to take the job it put off (`counted_on`) is given no help of its own while
        // that holds: weighed apart, each helper read the next as the taker, and nobody took the job. Construction Bot
        // #1189 guarded the Bot Lab over the extractor the round gave it, `off=0 taker=#1000@0`, and the commander,
        // given that extractor in the next round, boosted the next Construction Bot instead (`v=26 over the lead v=933`):
        // five Construction Bots and the commander at the lab 1:59-3:23, the third extractor at 3:04 and two by 3:00
        // against the same-map winners' three by 0:52 (sim seed_od15_3 f=3559-6110; replays 18a204, 57d1df)
        if self.counted_on.get(&bid).is_some_and(|&end| end > g.frame) {
            return None;
        }
        // a help given over a job (`help_end`) runs to the end it was given for, then the job is begun: weighed again on
        // the way (a wreck, a building of ours), it is worth only the seconds it has left. Each weighing gave it a whole
        // window anew, so the help never ended: Construction Bot #2897, its Solar and Advanced Solar picked on 150 energy
        // a second short, was sent to the Vehicle Plant's Stout 11 times in 7 s (`over the lead v=903 t=21 ... t=6+15`,
        // each `weighed again: wrecks+base`), drew the Stout's energy beside it, and no producer was begun before the
        // stall at 11:08 (the gate's game, f=19608-19818)
        let window = match self.help_end.get(&bid) {
            Some(&end) if lead.is_some() && matches!(o.job, crate::world::Job::Assist(_)) => {
                window.min((end - g.frame).max(0) as f32 / crate::brain::FPS)
            }
            _ => window,
        };
        let owed: f32 = self
            .world
            .own
            .values()
            .filter(|q| !q.done)
            .filter_map(|q| {
                self.def(q.def)
                    .filter(|qd| !qd.mobile)
                    .map(|qd| qd.cost_m * (1.0 - q.hp / qd.health.max(f32::EPSILON)).clamp(0.0, 1.0))
            })
            .sum();
        let mut best: Option<LabHelp> = None;
        // what the side loses by a help of `secs`: its jobs and builders are worked out for the first help that asks, and
        // are the same for the rest of this weighing (`crew_with`)
        let walks = Walks::default();
        let with = std::cell::OnceCell::new();
        // Begun now, the lead only waits for the metal the works before it take (`metal_wait`): a help over by then puts nothing off. Read as
        // paid from its first second, every builder began an upgrade of its own beside a metal store at 0: 2-4 under way at most looks, up to
        // 8, 70-128 s each, where Liduric has one at a time in 32 (ten practice games; owner: "upgrading more mexes at once?")
        let begun = self.work_begun(bid, |d| d.cost_m);
        let idle = lead.map_or(0.0, |l| {
            self.def(l.def).filter(|d| d.cost_m > 0.0 && d.build_time > 0.0).map_or(0.0, |d| {
                let key = crate::brain::command::rank(self.per_metal(d, l.face), 1.0, false);
                crate::brain::command::metal_wait(&begun, key, d.cost_m * b.build_speed / d.build_time, eco.m_cur, eco.m_inc)
            })
        });
        let puts_off_by = |secs: f32| {
            let secs = (secs - idle).max(0.0);
            lead.filter(|_| secs > 0.0).map_or((0.0, None), |l| {
                self.side_loss(with.get_or_init(|| self.crew_with(g, bid, l, mine, &walks)), &walks, secs)
            })
        };
        let h = self.horizon(g).max(f32::EPSILON);
        // a frame of ours, done sooner. The split gives a building to one builder, and another
        // went to a lab's frame only when none of its own jobs paid, while the lab was priced with every builder of ours on
        // it (`job_lab`): in v1a102 (Salt Reef, 4v4) at `bp=630`, 254 s, and one Construction Bot did most of it in 347,
        // 8:26-14:13; five of the six 4v4s before it had a first one over twice its forecast (the gate `slowlab`)
        // - worth, a second, what the builder on it was given it for, over the horizon: the measure the job put off is
        //   held to below. A frame nobody holds is a job of its own (`job_lab` resumes it)
        // - any building's, not the first lab of a tier's alone: a power plant is priced with the crew that comes by this same
        //   measure (`crew_for`). v1a229 built no Fusion Reactor in 58 minutes, each priced at one builder's 410 to 940 s
        for q in self.world.own.values().filter(|q| !q.done && q.id != bid) {
            let Some(ldef) = self.def(q.def).filter(|d| !d.mobile && d.build_time > 0.0) else {
                continue;
            };
            let holds = |u: &crate::world::Own| matches!(u.job, crate::world::Job::Build { def, pos } if def == q.def && pos.d2(&q.pos) <= ldef.radius);
            if holds(o) {
                continue;
            }
            let Some(worth) = self.world.own.values().filter(|u| holds(u)).map(|u| u.worth.0).max_by(f32::total_cmp) else {
                continue;
            };
            // those on it or on their way there, this one left out: it is weighed again while it helps
            let crew: f32 = self
                .world
                .own
                .values()
                .filter(|u| u.id != bid && (holds(u) || matches!(u.job, crate::world::Job::Assist(l) if l == q.id)))
                .filter_map(|u| self.def(u.def))
                .map(|d| d.build_speed)
                .sum();
            let per = ldef.cost_m / ldef.build_time;
            let left = ldef.cost_m * (1.0 - q.progress.clamp(0.0, 1.0));
            // (the works ranked behind it give way to it: our priority switch pays the best first, `priorities`. Shared out evenly, a helper
            // on the best building was told to save little, the more so the more stood begun beside it)
            let vpm = self.world.own.values().filter(|u| holds(u)).map(|u| u.vpm).fold(0.0, f32::max);
            let key = crate::brain::command::rank(vpm, (1.0 - q.progress.clamp(0.0, 1.0)).max(f32::EPSILON), false);
            let behind: f32 = begun.iter().filter(|w| w.0 < key).map(|w| w.1).sum();
            let others = (eco.spend_m - crew * per - o.spend - behind).max(0.0);
            // the store is spent over the seconds the frame still takes its crew
            let inc = eco.m_inc + eco.m_cur * crew * per / left.max(f32::EPSILON);
            let at = |tt: f32| sooner(left, crew * per, b.build_speed * per, others, o.spend, inc, tt);
            // along: the straight way is the shortest there is, so a frame that gains too little by it needs no walk asked
            let straight = o.pos.d2(&q.pos) / b.speed.max(f32::EPSILON);
            if at(straight).is_none_or(|(saved, _)| {
                let v = worth / h * saved;
                v <= 0.0 || beaten(best.as_ref().map(|x| (x.short, x.over)), v)
            }) {
                continue;
            }
            let tt = self.travel_secs(g, b, o.pos, q.pos);
            let Some((saved, with)) = Some(tt).filter(|t| t.is_finite()).and_then(at) else { continue };
            let v = worth / h * saved - self.help_risk(g, eco, bid, q.pos, with);
            if v <= 0.0 || beaten(best.as_ref().map(|x| (x.short, x.over)), v) {
                continue;
            }
            // paid by the energy store like any build, and set against the seconds the lead waits, as for a constructor below
            let ue = ldef.cost_e / ldef.build_time * b.build_speed;
            let short = self.e_decide(g, bid, q.def, tt, 0.0, with, ue * with, 0.0, false).map_or(0.0, |x| x.1);
            let (side, taker) = puts_off_by(tt + with);
            let puts_off = lead.map_or(0.0, |l| (l.value.max(0.0) / h * (tt + with - idle).max(0.0)).min(side));
            let help = LabHelp {
                lab: q.id,
                unit: Some(q.id),
                ends: true,
                v,
                over: v - puts_off,
                short,
                secs: tt + with,
                taker: taker.map(|(u, _)| u).filter(|u| *u != bid),
                note: format!(
                    "[frame={}#{} at={:.2} worth={worth:.0} bp={:.0}+{crew:.0} t={tt:.0}+{with:.0} saved={saved:.1} off={puts_off:.0} idle={idle:.0} short={short:.0}]",
                    ldef.name, q.id, q.progress, b.build_speed
                ),
            };
            if best.as_ref().is_none_or(|x| (help.short <= 0.0, help.over) > (x.short <= 0.0, x.over)) {
                best = Some(help);
            }
        }
        for q in self.world.own.values().filter(|q| q.done && q.id != bid) {
            let Some(ldef) = self.def(q.def).filter(|qd| qd.factory && qd.build_speed > 0.0) else {
                continue;
            };
            // the constructor command gave the lab this round, its order held to the split: no frame in its yard yet
            let given = self.lab_given.get(&q.id).and_then(|d| self.def(*d)).filter(|d| d.mobile && d.builder);
            // a lab with nothing queued makes nothing faster
            if g.unit_order_count(q.id) <= 0 && given.is_none() {
                continue;
            }
            let tt = self.travel_secs(g, b, o.pos, q.pos);
            if !tt.is_finite() {
                continue;
            }
            let left = window - tt;
            let (ldm, lde) = self.lab_draw(ldef);
            let dm = ldm * b.build_speed / ldef.build_speed;
            let de = lde * b.build_speed / ldef.build_speed;
            // the metal this builder draws now moves to the lab with it: what it spends is free to the assist (read as
            // spent by others, the commander's own job left no metal for the lab, `flow<=0`, and it never assisted)
            // - and in a shortage the engine shares the income among all that draw, by their draw (Recoil
            // `AddBuildPower`, as `sim::State::run` steps it): the builder's power at the lab gets its share there as it
            // would at any job. Read as nothing left over, the commander's help at 1:36 was worth 0 against a Solar
            // `v=480` with metal at 0 (20.6 drawn on 8.9) and the first Construction Bot was done alone at 1:56 (sim
            // sp2, the boost stop gate; the same-map winners' commanders on the plant for their first, done 1:31-1:46)
            let share_m = eco.m_inc * dm / ((eco.spend_m - o.spend).max(0.0) + dm).max(f32::EPSILON);
            // (what the forecast's jobs leave unspent, and this builder's own draw that moves with it: `job_nano`'s free
            // flow. As income less every full draw, the plant's help read `dm=4.2 free=4.2` only once the store was full)
            let unspent = |secs: f32| {
                (eco.unspent_m + o.spend + (eco.m_cur - owed) / secs)
                    .max(0.0)
                    .max(eco.spill_m / secs)
            };
            // - but that share is taken from what else of ours draws, the lab first: the same metal makes the same
            // fighters, later or sooner, so only metal nothing else spends makes more of them (the turret's `kept`).
            // The share only brings a unit out sooner, worth that for a constructor (`cv_v`). Counted as fighters more,
            // three builders guarded a Bot Lab with the store empty, `v=38955 ... dm=3.9 free=0.8` on 48.7 drawn of
            // 12.2 made, from 5:22 on, and no extractor the Gators killed was raised again (sim vu1, lost at 13:32)
            let flow = if left > 0.0 { dm.min(unspent(left)) } else { 0.0 };
            // - but not while the round answers an energy shortage with a producer (`answering_e`): the share the help
            // draws is then taken from that answer, the Solar under way, and the shortage it was decided on deepens. The
            // commander and a Construction Turret left the Vehicle Plant done at 7:12 for the Bot Lab's Warriors,
            // `lab #1028 v=12100 over the lead v=2450` (a Solar) on `eFree=86.1` with the decision `energy and metal
            // short (gap 1262 metal-eq ...)`, 368 energy a second more against 414 made: the store 2,450 -> 309 and the
            // stall stop at 7:20 (sim rd13b f=13006-13201)
            let share_e = if self.answering_e.get() {
                0.0
            } else {
                (eco.e_inc - eco.e_upkeep).max(0.0) * de / (eco.e_build + de).max(f32::EPSILON)
            };
            let e_free = if left > 0.0 {
                (eco.e_inc + eco.e_cur / left - eco.dem_e).max(0.0).max(eco.spill_e / left).max(share_e.min(de))
            } else {
                0.0
            };
            // - and on top of what the lab makes with the help it already has: every builder and turret of ours on it
            // (`Job::Assist`), as the engine adds their power to its own. Weighed against the lab alone, each next helper
            // was valued as the first: the fifth Construction Vehicle guarding the Vehicle Plant read `bp=90/150 dm=4.2`
            // and `v=2006` against a Sentry's 3,735, four stood guard, the Construction Turret (`v=4307` at 6:18) and
            // the Sentry were never given, the plant made Construction Vehicles at 8:20 and our draw fell to 0 with the
            // store full at 9:00 (sim ln9 f=11360-15000; the 3 same-map winners put 2-3 turrets up 5:33-7:28). The same for
            // a unit brought out sooner: timed at the lab's own power, five Construction Vehicles and the commander
            // guarded the Vehicle Plant from 7:48 (`bp=90/150+360 ... v=1032 over the lead v=325`), the Advanced Vehicle
            // Plant worth 1,381 was not begun and both stores stood full 8:00-12:00 (sim ln11 f=14028-16234)
            let with_bp = ldef.build_speed
                + self
                    .world
                    .own
                    .values()
                    .filter(|x| x.done && x.id != bid && matches!(x.job, crate::world::Job::Assist(t) if t == q.id))
                    .filter_map(|x| self.def(x.def))
                    .map(|xd| xd.build_speed)
                    .sum::<f32>();
            let (hdm, hde) = (ldm * with_bp / ldef.build_speed, lde * with_bp / ldef.build_speed);
            // a constructor on the lab comes out sooner, and works sooner: its first job's gain over the horizon, a
            // second of it for each second saved. A player boosts the first constructor with the commander (the owner,
            // 2026-12-10: "not boosting the first constructor with the commander - GATE FAILURE"); valued as fighters
            // only, the lab's constructor was worth nothing to the assist (v1a42: the lab began the Construction
            // Vehicle at 0:23, the commander went to an extractor and three solars, the vehicle done at 1:26 alone)
            let yard: Vec<(Option<i32>, f32, &Def)> = self
                .world
                .own
                .values()
                .filter(|u| !u.done && u.pos.d2(&q.pos) <= ldef.radius.max(f32::EPSILON))
                .filter_map(|u| self.def(u.def).filter(|ud| ud.mobile && ud.builder).map(|ud| (Some(u.id), u.progress, ud)))
                .collect();
            // - and the one given and not begun, as one begun at nothing done: weighed only once it was begun, the
            // commander's plan stepped to an extractor in the round the Vehicle Plant was given its first Construction
            // Vehicle, the help was asked at the next step 24 s on and the vehicle came out alone (sim yj1 f=2641-3361; the
            // boost stop at 1:55 in all ten games yi0-4, yj0-4)
            let yard = if yard.is_empty() { given.map(|gd| vec![(None, 0.0, gd)]).unwrap_or_default() } else { yard };
            let unit = yard
                .into_iter()
                .filter_map(|(uid, progress, ud)| {
                    let work = ud.build_time * (1.0 - progress.clamp(0.0, 1.0));
                    let alone = work / with_bp;
                    let rest = work - with_bp * tt;
                    if rest <= 0.0 {
                        return None;
                    }
                    // the share of the builder's power the metal pays, at this unit's own draw
                    let per = b.build_speed / ud.build_time.max(f32::EPSILON);
                    let (um, ue) = (ud.cost_m * per, ud.cost_e * per);
                    let free = unspent(alone).max(share_m.min(dm));
                    let share = if um > 0.0 { (free / um).min(1.0) } else { 1.0 };
                    let with = rest / (with_bp + b.build_speed * share);
                    let saved = ((alone - tt) - with).max(0.0);
                    let v = self.constructor_gain_own(g, eco, ldef, q.id, q.pos, ud) / h * saved
                        - self.help_risk(g, eco, bid, q.pos, with);
                    if v <= 0.0 || beaten(best.as_ref().map(|x| (x.short, x.over)), v) {
                        return None;
                    }
                    // the store pays all of it or the help waits: shared out as the shortage would share it, the commander
                    // boosted the Construction Vehicle on 693 in store with the path at 0 a minute on, and the store was
                    // empty at 1:42 in every sim (wr1-8 f=2837: `eFree=105.4` was the store over the 6 s beside a Solar;
                    // it drew 144 a second on top of the plant's 72. The same-map winners have 160-783 in store at 2:00)
                    let short = self.e_decide(g, bid, ud.id, tt, 0.0, with, ue * share * with, 0.0, false).map_or(0.0, |x| x.1);
                    // what it puts off: the lead, by the walk and the help. Set against the whole of it as if it were given
                    // up, a constructor out 6 s sooner was worth 18 against an extractor's 1,212 and the commander never
                    // boosted one while an extractor was open
                    // - and who the side counts on to take the lead meanwhile (`taker=`, as the lab help's note has it)
                    let (side, taker) = puts_off_by(tt + with);
                    let puts_off = lead.map_or(0.0, |l| (l.value.max(0.0) / h * (tt + with - idle).max(0.0)).min(side));
                    let counts_on = taker.map(|(u, _)| u).filter(|u| *u != bid);
                    let taker = taker.map_or("none".to_string(), |(u, t)| format!("#{u}@{t:.0}"));
                    Some(LabHelp {
                        lab: q.id,
                        unit: uid,
                        ends: true,
                        v,
                        over: v - puts_off,
                        short,
                        secs: tt + with,
                        taker: counts_on,
                        note: format!(
                            "[lab={}#{} bp={:.0}/{:.0} {}#{} free={free:.1} t={tt:.0}+{with:.0} cv={v:.0} saved={saved:.1} off={puts_off:.0} short={short:.0} taker={taker}]",
                            ldef.name, q.id, b.build_speed, ldef.build_speed, ud.name, uid.map_or("given".to_string(), |u| u.to_string())
                        ),
                    })
                })
                .max_by(|a, b| a.over.total_cmp(&b.over));
            // what the help adds: the lab fed its own draw and this builder's flow, less fed its own draw alone. The
            // lab's value holds its first constructors' jobs, bought once; valued alone on the helper's flow, 133 metal
            // read `v=86767` and the commander stood at the plants from 6:00 to 13:00 while income at 8:00 fell to 25
            // (sim bs1; sp2 43, the same-map winners' median 41) - the average where the next metal's worth is asked,
            // as `lab_rate` was (ee5739e)
            // - over the horizon, as every job it is weighed against: the units the help adds live on after it ends. Over the
            // help's own seconds, they had to walk to the fights within them (`lab_output_value`'s `stand`) and no fighter
            // was ever worth anything to a helper with a short job beside it: the commander left the Vehicle Plant alone for
            // a Solar worth 36 (`lab #1091 v=18 under the lead v=36 t=9 ... free=53.9`), four Construction Vehicles took it
            // 1:24-3:16 at its own build power, the store rose to 621 and no fighter stood at 3:00 (sims tw31-34; the 3
            // same-map winners 10-11 Rovers by then, 109-262 in store). What the lab makes alone is its draw as far as the
            // income and the store pay it
            // - and where the lab is ordered to make a fighter, that fighter at the price the lab chose it by
            // (`fighters_gain`): as many more as this builder's power, the free metal and the free energy make in those
            // seconds, over what the lab makes alone in them. The last order counts, the one queued behind the unit in
            // the yard before that unit
            let makes = self
                .fac_next
                .get(&q.id)
                .or_else(|| self.fac_order.get(&q.id))
                .and_then(|x| self.def(x.1))
                .filter(|d| d.mobile && d.build_time > 0.0 && d.cost_m > 0.0 && self.is_fighter(d));
            let more = (flow > 0.0 && !finish_only).then(|| {
                if let Some(d) = makes {
                    let fed = ((eco.m_inc * left + eco.m_cur) / (hdm * left).max(f32::EPSILON)).clamp(0.0, 1.0);
                    let alone = fed * with_bp * (tt + left) / d.build_time;
                    let by_e = if d.cost_e > 0.0 { e_free * left / d.cost_e } else { f32::INFINITY };
                    let k = (b.build_speed * left / d.build_time).min(flow * left / d.cost_m).min(by_e);
                    return if k > 0.0 { self.fighters_gain(d, alone, k, eco.left_m.clamp(0.0, k * d.cost_m)).max(0.0) } else { 0.0 };
                }
                let h = h.max(left);
                let fed = ((eco.m_inc * h + eco.m_cur) / (hdm * h).max(f32::EPSILON)).clamp(0.0, 1.0);
                let (om, oe) = (hdm * fed * h, hde * fed * h);
                let own = self.lab_output_value(g, eco, ldef, q.pos, om, oe, tt, h);
                (self.lab_output_value(g, eco, ldef, q.pos, om + flow * left, oe + e_free.min(de) * left, tt, h) - own)
                    .max(0.0)
            });
            // the commander's stand at the lab is charged as its builds are (`help_risk`; sim vw2: the lab it was sent to
            // guard stood under siege, and its help carried no risk)
            // (one that can't be the best whatever it puts off is asked nothing further: `beaten`)
            let more = more.map(|v| v - self.help_risk(g, eco, bid, q.pos, left)).filter(|v| *v >= 0.0);
            let more = more.filter(|&v| !beaten(best.as_ref().map(|x| (x.short, x.over)), v)).map(|v| {
                // its energy drawn as the engine draws it: at the builder's whole power while the metal store and income
                // pay its metal, not at the share of it no other job spends (`flow`, which prices what the help adds).
                // Asked at that share, the commander's help to the Vehicle Plant's Pincer read `short=0` on `eFree=90.1`
                // with 442 metal in store; it drew 230 energy a second against 240 made and the store went 1,227 -> 0
                // in 12 s (sim ye2 f=8613-8955, the stall stop at 4:58)
                let secs = crate::brain::army::REDECIDE_FRAMES as f32 / crate::brain::FPS;
                let paid = (eco.m_cur - owed).max(0.0) / secs + (eco.m_inc - (eco.spend_m - o.spend)).max(0.0);
                let short = self.help_short(g, eco, o, b, q.id, tt, de * (paid / dm.max(f32::EPSILON)).min(1.0));
                let (side, taker) = puts_off_by(tt + left);
                let counts_on = taker.map(|(u, _)| u).filter(|u| *u != bid);
                let taker = taker.map_or("none".to_string(), |(u, t)| format!("#{u}@{t:.0}"));
                LabHelp {
                    lab: q.id,
                    unit: None,
                    ends: false,
                    v,
                    over: v - side,
                    short,
                    secs: tt + left,
                    taker: counts_on,
                    note: format!(
                        "[lab={}#{} bp={:.0}/{:.0}+{:.0} dm={dm:.1} free={flow:.1} eFree={e_free:.1} t={tt:.0}+{left:.0} short={short:.0} side={side:.0} taker={taker}]",
                        ldef.name, q.id, b.build_speed, ldef.build_speed, with_bp - ldef.build_speed
                    ),
                }
            });
            // one the store pays before one it does not, then the furthest over what it costs
            for x in unit.into_iter().chain(more) {
                if best.as_ref().is_none_or(|y| (x.short <= 0.0, x.over) > (y.short <= 0.0, y.over)) {
                    best = Some(x);
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::{beaten, crew_total, waiting, CrewWith, Due};
    use crate::brain::command::Work;
    use crate::game::Vec3;
    use std::collections::BTreeSet;

    const ME: i32 = 1210;
    const COM: i32 = 1000;
    const H: f32 = 460.0;

    /// a job waiting: site `n`, worth `v`, held by builder `by`
    fn job(n: i32, v: f32, by: i32) -> (Work, Due) {
        (Work::Site(n, 0), Due { def: n, pos: Vec3::new(n as f32, 0.0, 0.0), v, by })
    }

    /// every job 46 s, walk and build
    fn cost(lead: (Work, Due), mine: Vec<(Work, Due)>, held: Vec<(Work, Due)>, free: &[i32]) -> (f32, Option<(i32, f32)>) {
        let crew = vec![(ME, 0.0, Vec3::default()), (COM, 0.0, Vec3::default())];
        let busy = |_: i32, _: Vec3, _: &Due, _: bool| Some(46.0);
        CrewWith::new(waiting(lead, mine, held), crew, free.iter().copied().collect::<BTreeSet<_>>(), H, ME, &busy).away(46.0, &busy)
    }

    /// What the crew does with the builder there is worked out once for all the helps of a weighing: five helps at five
    /// labs asked it five times (v1a80 replayed, f=48015, builder #5886)
    #[test]
    fn the_helps_of_one_weighing_share_the_crew() {
        let asked = std::cell::Cell::new(0usize);
        let busy = |_: i32, at: Vec3, j: &Due, walked: bool| {
            asked.set(asked.get() + usize::from(walked));
            Some(at.d2(&j.pos) / 50.0 + 20.0)
        };
        let jobs = || (0..10).map(|n| job(n, 1000.0, ME).1).collect::<Vec<_>>();
        let crew = vec![(ME, 0.0, Vec3::default()), (COM, 0.0, Vec3::default())];
        // the run the crew makes with it gone for good, by itself
        let without = vec![(ME, H, Vec3::default()), (COM, 0.0, Vec3::default())];
        crew_total(jobs(), without, &BTreeSet::from([COM]), H, &busy);
        let gone = asked.replace(0);
        let c = CrewWith::new(jobs(), crew, BTreeSet::from([COM]), H, ME, &busy);
        let once = asked.replace(0);
        assert!(gone > 0 && once > 0);
        let five: Vec<f32> = (0..5).map(|_| c.away(H, &busy).0).collect();
        assert_eq!(asked.get(), 5 * gone, "the crew with the builder there ({once} walks) is worked out again");
        assert!(five.iter().all(|x| *x > 0.0));
        // the opposite: a longer help is not read as the shorter one, it puts off more
        assert!(c.away(10.0, &busy).0 < c.away(200.0, &busy).0);
    }

    /// A help that can't be over the best so far is asked nothing further; the opposite: one worth more is, and so is any
    /// while the store does not pay the best
    #[test]
    fn only_a_help_that_can_win_is_asked_what_it_puts_off() {
        assert!(beaten(Some((0.0, 100.0)), 100.0));
        assert!(beaten(Some((0.0, 100.0)), 40.0));
        assert!(!beaten(Some((0.0, 100.0)), 101.0));
        assert!(!beaten(Some((5.0, 100.0)), 40.0));
        assert!(!beaten(None, 0.0));
    }

    /// 60 jobs along a line and 12 builders: the walks asked, and the sum, with `past` the walk to a job as a share of the line
    fn crew_walks(past: impl Fn(i32) -> f32) -> (usize, f32, Option<(i32, f32)>) {
        let asked = std::cell::Cell::new(0usize);
        let jobs: Vec<Due> =
            (0..60).map(|n| Due { def: n, pos: Vec3::new(n as f32 * 100.0, 0.0, 0.0), v: 1000.0, by: ME }).collect();
        let crew: Vec<(i32, f32, Vec3)> = (0..12).map(|c| (c, 0.0, Vec3::new(c as f32 * 500.0, 0.0, 0.0))).collect();
        let (sum, taker) = super::crew_total(jobs, crew, &(0..12).collect(), H, &|_, at, j, walked| {
            let line = at.d2(&j.pos) / 50.0;
            Some(if walked { asked.set(asked.get() + 1); line * past(j.def) } else { line } + 20.0)
        });
        (asked.get(), sum, taker)
    }

    /// A choice walks to the jobs that can be its best, not to all of them: 60 jobs took 1,830 walks
    #[test]
    fn a_choice_walks_only_to_what_can_win() {
        let (asked, sum, _) = crew_walks(|_| 1.0);
        assert!(sum > 0.0);
        assert!(asked <= 4 * 60, "{asked} walks for 60 jobs");
    }

    /// The opposite: a job near by the line and far by the ground is not taken for its line, and one no way leads to is
    /// never taken
    #[test]
    fn a_job_behind_a_cliff_is_no_near_job() {
        let two = |past: f32| {
            let jobs = vec![
                Due { def: 1, pos: Vec3::new(100.0, 0.0, 0.0), v: 1000.0, by: ME },
                Due { def: 2, pos: Vec3::new(-300.0, 0.0, 0.0), v: 1000.0, by: ME },
            ];
            super::crew_total(jobs, vec![(ME, 0.0, Vec3::default())], &BTreeSet::new(), 30.0, &|_, at, j, walked| {
                Some(at.d2(&j.pos) / 50.0 * if walked && j.def == 1 { past } else { 1.0 } + 20.0)
            })
        };
        // walked straight, job 1 is first; ten times round, job 2 is
        assert_eq!(two(1.0).1, Some((ME, 0.0)));
        assert_ne!(two(10.0).1, Some((ME, 0.0)));
        assert_eq!(two(f32::INFINITY).1, None);
    }

    /// Ten jobs of 1,000 waiting, 46 s of ten times 46: the help costs a job, not the tenth of one the lead alone read
    /// (sim nR_0 f=4698, `side=194` with 14 jobs in its share)
    #[test]
    fn a_help_puts_off_every_job_of_the_share() {
        let mine = (1..10).map(|n| job(n, 1000.0, ME)).collect();
        let (side, _) = cost(job(0, 1000.0, ME), mine, vec![], &[]);
        assert!((side - 1000.0).abs() < 1.0, "{side}");
    }

    /// The opposite: a builder with one job left costs that job's delay only, and goes on helping
    #[test]
    fn a_help_with_one_job_left_puts_off_that_job() {
        let (side, _) = cost(job(0, 1000.0, ME), vec![], vec![], &[]);
        assert!((side - 100.0).abs() < 1.0, "{side}");
    }

    /// A builder with a share of its own takes that, not the helper's lead; one with nothing takes the lead
    #[test]
    fn only_a_builder_with_nothing_of_its_own_takes_the_lead() {
        let (side, taker) = cost(job(0, 3124.0, ME), vec![], vec![job(1, 1621.0, COM)], &[]);
        assert!(side > 300.0 && taker.is_some_and(|t| t.0 == ME), "{side} {taker:?}");
        let (side, taker) = cost(job(0, 3124.0, ME), vec![], vec![], &[COM]);
        assert!(side < 1.0 && taker.is_some_and(|t| t.0 == COM), "{side} {taker:?}");
    }

    /// Two answers to one need are one job: a Solar and an Advanced Solar in one share
    #[test]
    fn one_need_is_one_job() {
        let e = |n: i32| (Work::Role("energy"), Due { def: n, pos: Vec3::new(n as f32, 0.0, 0.0), v: 500.0, by: ME });
        assert_eq!(waiting(e(1), vec![e(1), e(2), job(3, 9.0, ME)], vec![]).len(), 2);
    }
}
