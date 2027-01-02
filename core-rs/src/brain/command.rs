//! Command: one plan for the whole side, and the check that nothing is ordered outside it.
//!
//! Owner, 2026-12-14: "Builders and plants currently pick their own jobs and units separately, with no shared plan above
//! them. make this a hard rule, add a hard gate that triggers game end when units decide separately". A plan gives every
//! unit that takes orders its task, all of them in one decision (`close_plan`). An order goes out only if the plan that
//! stands gave that unit that task (`planned`, `planned_build`, asked by `carry_out` for each order before it is sent).
//! No part sends an order itself: the order methods of `Game` hand it up (`Game::hand_up`) and command alone sends
//! (`carry_out`), after the plan is closed.
//! Anything else is a unit deciding apart: refused, logged as `[ANV-APART]`, and the end of the game (the sim at once,
//! `[HARNESS] STOP apart`; a real game and the install by `tools/stop_gates.py` apart).

use super::econ::Pick;
use super::est::walk::nearest_of;
use super::{Brain, FPS};
use crate::game::{Game, Handed, Vec3};
use crate::world::Job;
use std::collections::{BTreeMap, BTreeSet};

/// What one free builder was priced this round (`Brain::jobs`), handed up for the split, with what the pricing answered
#[derive(Clone, Debug)]
pub struct Offer {
    pub jobs: Vec<Pick>,
    pub decided: bool,
    pub carried: bool,
    pub answering: bool,
}

/// A job as the split counts it: its site, where the place is what it is worth; else its role, where it answers a need of
/// the whole side that the first one answers
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Work {
    Site(i32, i32),
    Role(&'static str),
}

/// What a job is worth for each second of the builder's time it takes: the joint split orders builders and swaps their
/// jobs by it, so a builder goes where its time buys the most for the side (e224, one decision over all builders)
fn rate(j: &Pick) -> f32 {
    j.value / j.busy.max(1.0 / FPS)
}

/// Whether the plan of busy builder `u` lets go of work `w` that the split gave to `owner`: a site another one gets, never a need (a lab,
/// energy). The free ones' prices count what the busy ones plan, so theirs is one more. Let go of too, the commander lost the
/// Vehicle Plant beside it and four power plants to a new constructor 132 s of walking away, which dropped the plant at 2:01: no
/// lab until 9:15 (v1a232 T1 1:11, `freed=5`; v1a231 T3 at 1:32, its first lab at 5:50)
fn lets_go(w: Work, owner: Option<i32>, u: i32) -> bool {
    matches!(w, Work::Site(..)) && owner.is_some_and(|o| o != u)
}

#[cfg(test)]
mod lets_go_tests {
    use super::{lets_go, Work};

    /// A lab stays in the plan it is in whoever else is given one. The opposite: an extractor's spot goes to who gets it, and stays
    /// where the same builder or nobody does
    #[test]
    fn a_plan_keeps_its_lab_and_lets_go_of_a_site() {
        assert!(!lets_go(Work::Role("lab"), Some(2), 1));
        assert!(lets_go(Work::Site(624, 384), Some(2), 1));
        assert!(!lets_go(Work::Site(624, 384), Some(1), 1));
        assert!(!lets_go(Work::Site(624, 384), None, 1));
    }
}

/// The job worth most a second to a builder where it stands, and the seconds it takes: of equals the last, none that no
/// way leads to. `pay`: what each is worth, its seconds to build, and the least its walk can take (the line); `walk(i)`
/// the seconds of the walk itself. Worth over the least seconds is the most a job can come to, so they are walked to from
/// the most down and the rest are left once none can beat the best one walked to: the same job as walking to them all,
/// which `Brain::split` did for every builder of the crew each time one was free again (v1a80 replayed: 7,216 walks in
/// its worst minute, 58,211 to 31:11)
fn best_paid(pay: &[(f32, f32, f32)], walk: impl Fn(usize) -> f32) -> Option<(usize, f32)> {
    let last = pay.len().checked_sub(1)?;
    // (the least of what is lost a second, for `nearest_of`; no way is past every one that has one)
    let owed = |i: usize, busy: f32| if busy.is_finite() { -(pay[i].0 / busy.max(1.0 / FPS)) } else { f32::INFINITY };
    let took = vec![std::cell::Cell::new(f32::INFINITY); pay.len()];
    let (owes, n) = nearest_of(
        pay.len(),
        |n| owed(last - n, pay[last - n].2 + pay[last - n].1),
        |n| {
            let i = last - n;
            took[i].set(walk(i) + pay[i].1);
            owed(i, took[i].get())
        },
    )?;
    (owes < f32::INFINITY).then(|| (last - n, took[last - n].get()))
}

/// What command gave one unit to do
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    /// the part that carries it out, the unit's commander (`Brain::commander`)
    pub by: &'static str,
    /// what it builds or makes and where, for a build or a plant's unit; none: another kind of task
    pub build: Option<(i32, Vec3)>,
}

/// The plan of the side that stands: one task for every unit that takes orders, made in one decision
#[derive(Clone, Debug, Default)]
pub struct SidePlan {
    /// how many plans command has made, 0 before the first
    pub round: u32,
    /// the frame it was made
    pub frame: i32,
    pub tasks: BTreeMap<i32, Task>,
}

/// What a job begun is ranked by when metal or energy is short: its worth per metal over the share still to be put in, for what is
/// left of it brings all of its worth. A lab's unit (`unit`) counts at its worth per metal: the lab begins the next as it ends, and
/// what the lab is given goes on bringing that. Ranked by what was left of each, small units were always nearly done and stood
/// before every large frame: v1a247's Advanced Metal Extractors (3.6 a metal, a Janus beside them at 9.6) were low for 824 of 1,363
/// seconds and took 3 to 4 minutes each where one builder needs 51 s, 8 advanced constructors with 1 of them standing at 14:00
pub(super) fn rank(vpm: f32, left: f32, unit: bool) -> f32 {
    if unit { vpm } else { vpm / left }
}

/// The seconds a building begun now, drawing `draw` a second and ranked `key`, stands waiting for metal: the works `begun` (`work_begun`:
/// rank, draw, still to go in, whether a lab's) ranked before it are paid first (`priorities`), out of `held` and `inc` a second. A
/// lab goes on drawing, a building is over once paid. None while what comes in pays them all
pub(super) fn metal_wait(begun: &[(f32, f32, f32, bool)], key: f32, draw: f32, held: f32, inc: f32) -> f32 {
    let before = |w: &&(f32, f32, f32, bool)| w.0 > key;
    let labs: f32 = begun.iter().filter(before).filter(|w| w.3).map(|w| w.1).sum();
    let inc = (inc - labs).max(0.0);
    let (on, left) = begun.iter().filter(before).filter(|w| !w.3).fold((0.0, 0.0), |a, w| (a.0 + w.1, a.1 + w.2));
    let over = (inc - on).clamp(0.0, draw);
    if draw <= 0.0 || over >= draw || held >= left + draw && inc > 0.0 {
        return 0.0;
    }
    (left - held).max(0.0) / on.min(inc).max(f32::EPSILON) * (1.0 - over / draw)
}

#[cfg(test)]
mod metal_wait_tests {
    use super::metal_wait;

    /// `qh` start 7, 10:00: 28 metal a second and an empty store; an upgrade (640 metal) takes 9 a second from one builder. Beside three that
    /// stand before it the fourth waits; the opposites: beside one it doesn't, nor with a store that pays for all, nor for the best of them
    #[test]
    fn a_fourth_upgrade_only_waits() {
        let up = |key: f32| (key, 9.0, 600.0, false);
        let three = [up(3.0), up(4.0), up(5.0)];
        assert!(metal_wait(&three, 2.0, 9.0, 0.0, 28.0) > 50.0);
        assert_eq!(metal_wait(&three[..1], 2.0, 9.0, 0.0, 28.0), 0.0);
        assert_eq!(metal_wait(&three, 2.0, 9.0, 3000.0, 28.0), 0.0);
        assert_eq!(metal_wait(&three, 6.0, 9.0, 0.0, 28.0), 0.0);
    }

    /// One building many work on takes the income as three do
    #[test]
    fn one_building_with_a_crew_takes_it_all() {
        assert!(metal_wait(&[(3.0, 28.0, 600.0, false)], 2.0, 9.0, 0.0, 28.0) > 20.0);
    }
}

#[cfg(test)]
mod rank_tests {
    use super::rank;

    /// v1a247: a lab's units one after the other, each worth less a metal than the upgrade, never pass it however far along
    #[test]
    fn a_labs_unit_nearly_done_does_not_pass_an_upgrade() {
        assert!(rank(3.0, 0.1, true) < rank(3.6, 1.0, false));
    }

    /// The opposite: a unit worth more goes first, and of two frames the one nearly done does
    #[test]
    fn what_is_worth_more_still_goes_first() {
        assert!(rank(9.0, 1.0, true) > rank(3.6, 1.0, false));
        assert!(rank(3.0, 0.2, false) > rank(3.6, 1.0, false));
    }
}

impl Brain {
    /// Command's plan is made: it takes the place of the last one whole, never a task at a time. A plan that leaves out a
    /// finished unit that takes orders is no plan of the side, that unit is left to decide for itself: a breach too. So a
    /// search for one builder can't pass as the plan
    pub fn close_plan(&mut self, g: &Game, tasks: BTreeMap<i32, Task>) {
        let out: Vec<i32> = self
            .world
            .own
            .values()
            .filter(|o| o.done && !tasks.contains_key(&o.id) && !self.commander(o.id).is_empty())
            .map(|o| o.id)
            .collect();
        for u in out {
            self.apart_breach(g, u, "command", "command's plan leaves it out");
        }
        self.side = SidePlan { round: self.side.round + 1, frame: g.frame, tasks };
        g.log(&format!("[ANV-COMMAND] f={} round={} units={}", g.frame, self.side.round, self.side.tasks.len()));
    }

    /// Whether the round of the economy and the plants is still being decided: no second round begins before it ends
    pub fn econ_open(&self) -> bool {
        !self.pick_queue.is_empty()
    }

    /// Whether the round's work is still undivided: its builders are being priced and command has split nothing yet, so its
    /// orders wait (`carry_out`) and no builder leaves before the others' work is known. Once it is split a share changes
    /// no more: those priced again after it (`alone`) are priced around it. Held to the round's end, orders already
    /// decided waited on those still to be priced, four frames each: the Construction Vehicle #2190, idle from f=23340,
    /// behind nine others of round 630 and two of its own (sim xm7, the idle stop at 13:01), and #3555's help decided at
    /// f=22834 and sent at 22852 (sim cal28_16, the idle stop at 12:42)
    pub fn undivided(&self) -> bool {
        self.econ_open() && self.gathering && !self.alone
    }

    /// The jobs of one half done, the next half begins: after the pricing, command splits the work (`split`) and the builders
    /// given a share are queued, the dearest first; after those, the ones whose first choice another took are priced again,
    /// that one's work now in the economy: one at a time, those with no work first and then the dearest, each given its work before the next is priced,
    /// so a builder is priced at most twice for a split. All of them priced again for each one given work, eleven builders
    /// wanting the same turret took 90 frames, and one stood idle to the stop (sim cal21_10 10:47, round 270). One priced
    /// alone clashes with nobody, so each turn gives one its work and the round ends. False when
    /// nobody is left and the round is whole
    pub fn next_phase(&mut self, g: &mut Game) -> bool {
        let frame = |b: &Brain, u: i32| b.world.own.get(&u).map(|o| (u, o.job_frame));
        if self.plants_due {
            // the plants' next units, in the same round. Before the split, for an idle lab takes the builders that eat it
            self.plants_due = false;
            self.factories(g);
            // and command gives each plant the unit it proposed, with the builders' shares: the order is checked against
            // this when it is sent (`planned_build`). Ordered by the plants' part itself, its task was filled from its own
            // order and the gate passed whatever it made (sims cal22_1-16: 0 `apart` from plants, for nothing was compared)
            for (lab, at, def) in std::mem::take(&mut self.proposed) {
                // its energy given by the side's one energy decision, booked so every later draw of the round counts it
                // (`e_decide`); a unit it can't pay is not given
                // (a lab its pick did not read, at its own power from now: never given unweighed)
                let own = self.world.own.get(&lab).and_then(|o| self.def(o.def)).map_or(0.0, |l| l.build_speed);
                let draw = self.lab_when.borrow().get(&lab).copied().unwrap_or((0.0, 0.0, own));
                if let Some((from, freed, power, d)) = self.def(def).map(|d| (draw.0, draw.1, draw.2, d)) {
                    // with the turrets on their fight order in the lab's reach, which help its unit unasked (`fight_bp`)
                    let fight = self.world.own.get(&lab).and_then(|o| self.def(o.def).map(|l| self.fight_bp(at, l))).unwrap_or(0.0);
                    let secs = d.build_time / (power + fight).max(f32::EPSILON);
                    let rate = super::econ::energy_rate(d, g);
                    // (what this unit was picked at, as `priorities` will rank it: the work it goes before gives its energy)
                    let slots = [self.fac_next.get(&lab), self.fac_order.get(&lab)];
                    let worth = slots.into_iter().flatten().find(|s| (s.0, s.1) == (g.frame, def)).map_or(0.0, |s| s.2);
                    let paid = self.e_unit(g, lab, d, (from, freed, secs), worth, rate, true);
                    if let Err((t, short)) = paid {
                        g.log(&format!("[ANV-EWAIT] f={} lab #{lab} {} held by the energy decision: {short:.0} short at {t} s [from={from:.0} power={power:.0} fight={fight:.0} secs={secs:.1} e={:.0}]", g.frame, d.name, d.cost_e));
                        continue;
                    }
                    if let Ok((_, slower)) = paid {
                        // (below its own power it builds on low, at what the others leave: `priorities`, `sim_state`)
                        match slower {
                            Some(power) => {
                                g.log(&format!(
                                    "[ANV-PACED] f={} lab #{lab} {} at {power:.0} of {:.0} power on low: {:.0} s, the energy pays no faster @t{}",
                                    g.frame, d.name, draw.2, d.build_time / power.max(f32::EPSILON), g.team
                                ));
                                self.paced.insert(lab, power)
                            }
                            None => self.paced.remove(&lab),
                        };
                    }
                }
                self.shares.insert(lab, BTreeSet::from([def]));
                if self.chain(g, lab, "lab") {
                    g.produce(lab, at, def, 0);
                    // a constructor given: its help is weighed by the builders whose plan stepped earlier in the round
                    // (`help_given`), before it is begun
                    if let Some(d) = self.def(def).filter(|d| d.mobile && d.builder) {
                        // and the lab makes no fighter while it makes this one: the plan's army comes that much later
                        // (`plan_held`), for every builder's spot and the labs' next pick
                        let power = self.paced.get(&lab).map_or(draw.2, |p| p.min(draw.2));
                        let secs = d.build_time / power.max(f32::EPSILON);
                        let now = g.frame as f32 / super::FPS;
                        self.con_booked(now + draw.0, secs);
                        g.log(&format!(
                            "[ANV-PLANCON] f={} lab #{lab} {} begun={:.0} secs={secs:.1} share={:.2}",
                            g.frame,
                            d.name,
                            now + draw.0,
                            self.lab_share()
                        ));
                        self.lab_given.insert(lab, def);
                    }
                }
            }
            if !self.lab_given.is_empty() {
                for b in std::mem::take(&mut self.plan_stepped) {
                    self.help_given(g, b);
                }
            }
        }
        if self.gathering {
            self.gathering = false;
            // a plant's new unit draws what the offers were priced without: their energy is asked again (`take_share`)
            self.booked = self.fac_order.values().chain(self.fac_next.values()).any(|f| f.0 == g.frame);
            // (one priced alone was priced after all of it)
            self.booked &= !self.alone;
            let order = self.split(g);
            self.pick_queue = order.into_iter().filter_map(|u| frame(self, u)).collect();
        }
        if self.pick_queue.is_empty() && !self.again.is_empty() {
            self.gathering = true;
            while self.pick_queue.is_empty() && !self.again.is_empty() {
                let u = self.again.remove(0);
                self.pick_queue.extend(frame(self, u));
            }
            self.alone = true;
        }
        if self.pick_queue.is_empty() {
            self.gathering = false;
            // the round is whole: who builds first out of what we have is decided over all of it
            self.priorities(g);
        }
        !self.pick_queue.is_empty()
    }

    /// What builder or lab `o` works on, for `priorities` and `e_unit`: the kind, how far it is built (none where nothing
    /// stands yet) and its worth per metal
    pub(super) fn work_target(&self, o: &crate::world::Own) -> Option<(i32, Option<f32>, f32)> {
        // what one builder works on: the unfinished building at its job's site, the frame or builder it helps, or a lab's unit
        let frame_at = |def: i32, pos: Vec3| {
            let foot = self.def(def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
            self.world.own.values().find(|q| !q.done && q.def == def && q.pos.d2(&pos) <= foot).map(|q| q.progress)
        };
        // a lab's unit: as far as it is built on the pad, none before it is begun
        let on_pad = |lab: i32| -> Option<(i32, Option<f32>, f32)> {
            let f = self.fac_order.get(&lab)?;
            let l = self.world.own.get(&lab)?;
            let foot = self.def(l.def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
            let on = self.world.own.values().find(|q| !q.done && q.def == f.1 && q.pos.d2(&l.pos) <= foot).map(|q| q.progress);
            Some((f.1, on, f.2))
        };
        match o.job {
            // (a frame's worth per metal is the best of the builders on it: a helper's own is only the seconds it saves)
            Job::Build { def, pos } => {
                let foot = self.def(def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
                let vpm = self
                    .world
                    .own
                    .values()
                    .filter(|w| matches!(w.job, Job::Build { def: e, pos: p } if e == def && p.d2(&pos) <= foot))
                    .map(|w| w.vpm)
                    .fold(o.vpm, f32::max);
                Some((def, frame_at(def, pos), vpm))
            }
            Job::Assist(t) => {
                let q = self.world.own.get(&t)?;
                if !q.done {
                    // its value per metal is the one its builder was given it for
                    let by = self.world.own.values().find(|w| matches!(w.job, Job::Build { def, pos } if def == q.def && pos.d2(&q.pos) <= (self.def(def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32))));
                    return Some((q.def, Some(q.progress), by.map_or(1.0, |w| w.vpm)));
                }
                match q.job {
                    Job::Build { def, pos } => Some((def, frame_at(def, pos), q.vpm)),
                    _ => on_pad(t),
                }
            }
            // (a lab's: the unit on its pad, as far as it is built)
            _ => on_pad(o.id),
        }
    }

    /// THE ENERGY DECISION FOR A LAB'S UNIT (`e_decide`), its draw `at` = from when, what it frees a second and over how many
    /// seconds, at `worth` per metal: short on the forecast, it is asked again with the energy of the running work worth
    /// less, which `priorities` puts on low for it. v1a106: the team's one Advanced Vehicle Plant had an Advanced
    /// Construction Vehicle refused 211 times in 4 minutes, 67-400 energy short, beside a Janus and a jammer worth less, with
    /// up to 3,316 metal in store, and died without one. A unit worth less than what runs waits as before.
    /// Short with every helper on it, it is asked at the pace its energy pays (`paid_secs`), down to the power the switch
    /// can't hold back (`slowest`): `priorities` puts the helpers whose draw doesn't fit on low, and the lab too where the
    /// pace is below its own power. Returned: its seconds, and that power if the lab has to be on low for it. With the
    /// lab's own power as the floor an Advanced Bot Lab (600) had no slower pace at all: v1a117's #3649 had every
    /// Advanced Construction Bot refused from 13:53 to its fall at 23:51, 339 times, 317 of them with no helper on it,
    /// 1,000-1,200 energy in store and 90-160 made a second, and built nothing. Asked
    /// only at full help, the side's one Advanced Bot Lab with the commander and a constructor on it (600 power, 360
    /// energy a second for an Advanced Construction Bot on 140-290 made) held every unit for ten minutes but two
    /// Ballistas, 1,000-1,500 energy in store (sim lab5 #2368, 10:37-20:00)
    pub(crate) fn e_unit(&self, g: &Game, lab: i32, d: &crate::defs::Def, at: (f32, f32, f32), worth: f32, rate: f32, book: bool) -> Result<(f32, Option<f32>), (usize, f32)> {
        let (from, freed, secs) = at;
        if self.e_decide(g, lab, d.id, from, freed, secs, d.cost_e, rate, book).is_none() {
            return Ok((secs, None));
        }
        let work = self.energy_work(lab);
        // the unit over `secs`, with what the work worth less gives up in that time
        let ask = |secs: f32, book: bool| {
            let given = gives_way(&work, worth, from, secs);
            self.e_decide(g, lab, d.id, from, freed + given, secs, d.cost_e, rate, book)
        };
        let own = self.world.own.get(&lab).and_then(|o| self.def(o.def)).map_or(0.0, |l| l.build_speed);
        let power = d.build_time / secs.max(f32::EPSILON);
        let helped = self.yields(lab);
        let slow = slowest(d.build_time, power, helped, own, self.h);
        let s = paid_secs(secs, slow, book, |s| ask(s, false))?;
        // (booked at the pace it was found payable at, so every later draw of the round counts that one)
        if let Some(short) = book.then(|| ask(s, true)).flatten() {
            return Err(short);
        }
        let pace = d.build_time / s.max(f32::EPSILON);
        Ok((s, (pace < (power - helped).max(own).min(power)).then_some(pace)))
    }

    /// The work of our builders and labs that has begun, but for `who`'s own and that of those helping it, for `gives_way`: of each frame its
    /// worth per metal, its draw on energy a second and the energy it still takes
    fn energy_work(&self, who: i32) -> Vec<(f32, f32, f32)> {
        self.work_begun(who, |d| d.cost_e).into_iter().map(|w| (w.0, w.1, w.2)).collect()
    }

    /// The same of either resource (`cost`), with whether it is a lab's unit: the lab goes on with the next
    pub(super) fn work_begun(&self, who: i32, cost: impl Fn(&crate::defs::Def) -> f32) -> Vec<(f32, f32, f32, bool)> {
        // one row a frame: its builders' draws together against what it still takes
        let mut work: BTreeMap<(i32, u32), (f32, f32, f32, bool)> = BTreeMap::new();
        for o in self.world.own.values().filter(|o| o.done && o.id != who && !matches!(o.job, Job::Assist(t) if t == who)) {
            if !matches!(self.commander(o.id), "job" | "lab") {
                continue;
            }
            let Some(b) = self.def(o.def).filter(|b| b.build_speed > 0.0) else { continue };
            let Some((def, Some(done), vpm)) = self.work_target(o) else { continue };
            let Some(w) = self.def(def) else { continue };
            let left = (1.0 - done.clamp(0.0, 1.0)).max(f32::EPSILON);
            let key = rank(vpm, left, w.mobile);
            let row = work.entry((def, key.to_bits())).or_insert((key, 0.0, cost(w) * left, w.mobile));
            row.1 += cost(w) * b.build_speed / w.build_time.max(f32::EPSILON);
        }
        work.into_values().collect()
    }

    /// The side's one energy decision (`e_decide`) for builder `u` of `b` putting up `d`, `from` seconds from now and in
    /// `secs` at full pace: its seconds, and the builder's power if it has to be on low for it (`frame_pace`), or what it is
    /// short of. Asked at full pace only, a team without a lab was refused every one for a few energy, for minutes: v1a119
    /// T3 had none from 16:43 to the end at 41:49, 78 of its 97 looks held by energy alone, a Vehicle Plant typically 23
    /// short, with 547 of 550 metal in store; v1a118 T3 38 of 78 looks, v1a120 T1 10 of 12.
    /// Only while it has no lab (`labless`): asked so for every lab, v1a118's T3 put an Advanced Vehicle Plant up at 5:14
    /// beside the ally's of 3:31 (replayed). And an energy producer always (`slowed`): it answers the shortage it waits for. Put behind a
    /// small one that was to pay for it, the Advanced Solar was its builder's next order in 12 of 115 cases, and in 78 it never came
    /// (v1a255, v1a256 6:00-31:00): 26 Solars a player before the first Fusion Reactor, where players have 11. And running work worth less per
    /// metal than its `worth` gives way to it, as to a lab's unit (`e_unit`): a Fusion Reactor worth 10,598 for 4,321 was refused for 34 energy
    /// at 58 s at 12:07 of v1a258 (T0 replayed), 213 times by 27:00, beside 115 Solars and Wind Turbines; the first stood at 33:48
    pub(crate) fn e_frame(&self, g: &Game, u: i32, b: &crate::defs::Def, d: &crate::defs::Def, (from, secs): (f32, f32), worth: f32, book: bool) -> Result<(f32, Option<f32>), (usize, f32)> {
        let answer = self.is_e_answer(d, g);
        let work = if answer && d.cost_e > 0.0 { self.energy_work(u) } else { Vec::new() };
        let ask = |s: f32, book: bool| self.e_decide(g, u, d.id, from, gives_way(&work, worth, from, s), s, d.cost_e, self.e_stands(g, d), book);
        let (s, slower) = frame_pace(slowed(d.factory && self.labless(), answer), d.build_time, secs, b.build_speed, self.h, book, |s| ask(s, false))?;
        // (booked at the pace it was found payable at, so every later draw of the round counts that one)
        match book.then(|| ask(s, true)).flatten() {
            Some(short) => Err(short),
            None => Ok((s, slower)),
        }
    }

    /// Whether the team has no lab, not even one begun
    pub(crate) fn labless(&self) -> bool {
        !self.world.own.values().any(|o| self.def(o.def).is_some_and(|d| d.factory && !d.mobile))
    }

    /// The build power on lab `lab` that the high/low switch can hold back: the builders helping it on a job of command's
    /// (`priorities`). A Construction Turret is never switched, so its draw stays counted in full: four of them beside a
    /// Bot Lab at 110 energy a second made it 700, and the store ran out at 12:46 (sim es10 f=22500)
    fn yields(&self, lab: i32) -> f32 {
        self.world
            .own
            .values()
            .filter(|o| o.done && matches!(o.job, Job::Assist(t) if t == lab) && self.commander(o.id) == "job")
            .filter_map(|o| self.def(o.def))
            .map(|b| b.build_speed)
            .sum()
    }

    /// Which builders and labs build first when we are short: BAR's high/low switch (`unit_builder_priority.lua`). A low
    /// one builds only from what the high ones leave; with every one high, a shortage slows every job alike. Liduric
    /// finished a nano in 10-13 s, a Solar in 13-15 s and an Advanced Solar in 14-15 s. Ours took 79-87 s, 33-42 s and
    /// 106-128 s, with 5-8 frames open at once (12 at most) on half his income (liduric1 and its puppet, to 15:00;
    /// 13-18 open at 12:00-14:00 in memory, cc_base1). Owner, 2026-12-20: "unfinished at once and stalling is a death
    /// sentence ... this plus ignoring priorities", "by priorities i mean the priority high/low switch".
    /// - What runs first: the job that brings the most for the metal it still needs, its builder's value per metal
    ///   (`Own::vpm`) over the share still to be put in, a lab's unit by its `fac_order` alone (`rank`). Finishing in that order brings each
    ///   building's yield in soonest: a frame near done costs little more, and one barely begun waits behind it.
    /// - How many run high: those whose full draw the income and the store pay, spread over the horizon (`Brain::h`), as a
    ///   job's own pace reads it (`build_secs`). A job too dear for what is left is passed over for a cheaper one after
    ///   it, and the best one is always high, so something is always built.
    /// - The rest are low: the gadget lets them build whenever the high ones leave enough, so no spare is lost.
    /// - Only work begun is ranked: a builder on its way draws nothing. Counted from its order, walkers and works not begun
    ///   held 31 and 40% of the metal put high, and a begun one worth less kept its place before one worth more: v1a105 T2
    ///   14:25, an Advanced Metal Extractor worth 3.33 per metal and drawing 11.5 stayed low 145 s, forecast done in 78,
    ///   behind eight extractors, winds and a Solar worth 1.00 to 1.09; T0 17:32 the same for 218 s. The forecast
    ///   (`first_secs`) had always read the rank as it is now
    /// Only a unit whose switch changes gets an order, from its own commander (`chain`). Asked once a round: two engine
    /// questions a resource
    pub fn priorities(&mut self, g: &mut Game) {
        self.prio_due = None;
        self.low.retain(|u| self.world.own.contains_key(u));
        // (a builder's pace is its lab frame's: with other work it is at its full power again, `e_frame`)
        let mut paced = std::mem::take(&mut self.paced);
        let lab = |def: i32| self.def(def).is_some_and(|d| d.factory);
        let slow = |def: i32| self.def(def).is_some_and(|d| slowed(d.factory, self.is_e_answer(d, g)));
        paced.retain(|u, _| self.world.own.get(u).is_some_and(|o| lab(o.def) || matches!(o.job, Job::Build { def, .. } if slow(def))));
        self.paced = paced;
        let h = self.h.max(1.0 / FPS);
        let budget = [
            g.income(g.res_m) + g.current(g.res_m) / h,
            g.income(g.res_e) + g.current(g.res_e) / h,
        ];
        // (key, draw, unit, its commander)
        let mut on: Vec<(f32, [f32; 2], i32, &'static str)> = Vec::new();
        let mut work: Vec<(i32, i32, i64)> = Vec::new();
        // what is given and not begun draws nothing yet, and is ahead of a new job worth less when it comes (`over_first`)
        let mut coming: Vec<(i32, [f32; 2], f32)> = Vec::new();
        for o in self.world.own.values().filter(|o| o.done) {
            let cmd = self.commander(o.id);
            if !matches!(cmd, "job" | "lab") {
                continue;
            }
            let Some(b) = self.def(o.def).filter(|b| b.build_speed > 0.0) else { continue };
            let Some((def, done, vpm)) = self.work_target(o) else { continue };
            let Some(d) = self.def(def) else { continue };
            // (a lab whose unit was given at the pace the energy pays draws that much: its place among the high ones is kept at
            // it, and what is worth less makes room for it)
            let power = self.paced.get(&o.id).map_or(b.build_speed, |p| p.min(b.build_speed));
            let rate = power / d.build_time.max(f32::EPSILON);
            let draw = [d.cost_m * rate, d.cost_e * rate];
            let Some(done) = done else {
                coming.push((o.id, draw, vpm));
                continue;
            };
            let left = (1.0 - done.clamp(0.0, 1.0)).max(f32::EPSILON);
            on.push((rank(vpm, left, d.mobile), draw, o.id, cmd));
            let at = match o.job {
                Job::Build { pos, .. } => ((pos.x as i64) << 32) | pos.z as i64,
                Job::Assist(t) => t as i64,
                _ => o.id as i64,
            };
            work.push((o.id, def, at));
        }
        self.coming = coming;
        // - what we owe an ally's lab for the constructor it builds us is a job like ours, ranked by the same worth (`debt`):
        //   paid from what our own work left, it never was (v1a112, `pay_on`). No unit works on it (-1)
        let debt = self.debt_now(g.frame);
        //   A lab still being built is paid with all that the work ranked above leaves (`paid_sooner`)
        if let Some((key, draw, to, coming)) = debt {
            let draw = coming.map_or(draw, |left| {
                let above = on.iter().filter(|o| o.0 > key).fold([0.0f32; 2], |a, o| [a[0] + o.1[0], a[1] + o.1[1]]);
                super::team::paid_sooner(draw, left, above, budget)
            });
            on.push((key, draw, -1, "pay"));
            work.push((-1, self.bought.map_or(0, |o| o.def), i64::from(to)));
        }
        // decided when the work under way changes: a frame or a lab's unit begun or finished, a builder given other work. A
        // unit on the work it had keeps high until its end or until work worth more needs its place, and one on low is
        // raised once its draw fits (`high_low`). The store moving alone switches nobody back and forth:
        // decided on the store, the plant at the budget's edge was switched 13 times in 1,587 frames (the gate's game, 2026-12-20, #1105
        // f=8868-10455, the churn gate), and the commander, weighed afresh at every job against a moving budget, 35-52
        // times in 15 minutes (memory cc_prio3_1-4). A player sets it with the job and leaves it; owner, 2026-12-13: "we
        // need only a few actions"
        let was: BTreeSet<(i32, i32, i64)> = self.prio_key.take().map(|k| k.into_iter().collect()).unwrap_or_default();
        let kept: BTreeSet<i32> = work.iter().filter(|w| was.contains(w)).map(|w| w.0).collect();
        // (nobody's work changed: nothing to decide)
        let same = work.len() == was.len() && kept.len() == work.len();
        self.prio_key = Some(work);
        if same {
            return;
        }
        on.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
        let asked: Vec<([f32; 2], bool, f32)> =
            on.iter()
                .map(|(k, d, u, _)| {
                    let was = match *u {
                        u if u < 0 => self.paying.is_some(),
                        // (its switch is low whatever its rank: `paced`)
                        u if self.paced.contains_key(&u) => self.high.iter().any(|h| h.0 == u),
                        u => !self.low.contains(&u),
                    };
                    // (a debt to a coming lab draws what is over now, so it is fitted afresh: what ranks below it gives way)
                    let afresh = *u < 0 && debt.is_some_and(|x| x.3.is_some());
                    (*d, kept.contains(u) && was && !afresh, *k)
                })
                .collect();
        let (lows, used) = high_low(&asked, budget);
        self.high = on.iter().zip(&lows).filter(|(_, low)| !**low).map(|(o, _)| (o.2, o.1, o.0)).collect();
        let mut changed: Vec<String> = Vec::new();
        if debt.is_none() {
            self.paying = None;
        }
        for ((k, d, u, cmd), low) in on.iter().zip(lows) {
            if *u < 0 {
                if low == self.paying.is_some() {
                    changed.push(format!("pay{}{k:.2}", if low { "-" } else { "+" }));
                }
                self.paying = (!low).then_some(*d);
                continue;
            }
            // a lab at the energy's pace is on low, where the gadget gives it what is left and no more: on high it draws its
            // full power, 360 energy a second for an Advanced Construction Bot on 150 made, and empties the store for all
            let low = low || self.paced.contains_key(u);
            if low == self.low.contains(u) {
                continue;
            }
            if self.chain(g, *u, cmd) {
                g.build_priority(*u, !low);
                if low {
                    self.low.insert(*u);
                } else {
                    self.low.remove(u);
                }
                changed.push(format!("#{u}{}{k:.2}", if low { "-" } else { "+" }));
            }
        }
        if debt.is_some() {
            // the lab we order of weighs our order by what we pay
            self.tell_debt(g);
        }
        if !changed.is_empty() {
            // every unit's work, its key and its draw, the best first: a job left low is seen beside what was before it
            let all: Vec<String> = on
                .iter()
                .map(|(k, d, u, _)| {
                    let def = self.prio_key.iter().flatten().find(|w| w.0 == *u).and_then(|w| self.def(w.1)).map_or("?", |d| d.name.as_str());
                    format!("{def}#{u}={k:.2}:{:.1}/{:.0}{}", d[0], d[1], if self.low.contains(u) { "-" } else { "" })
                })
                .collect();
            g.log(&format!(
                "[ANV-PRIO] f={} budget={:.1}/{:.0} high={:.1}/{:.0} low={} of {}: {} | {}",
                g.frame,
                budget[0],
                budget[1],
                used[0],
                used[1],
                self.low.len(),
                on.len(),
                changed.join(" "),
                all.join(" ")
            ));
        }
    }

    /// What kind of work a job is for the split. An extractor and a tower are worth their place, and two of them at two
    /// places are two jobs. Every other building answers a need of the side (energy, a lab, sight, build power): two
    /// builders were each priced as if the other built nothing, so only one of a kind is given out at a time
    pub(crate) fn work(&self, j: &Pick) -> Work {
        let d = self.def(j.def);
        // an extractor's work is its metal spot, wherever on it the pick placed it: keyed by the place, two builders were
        // given one spot at two placements 32 apart in one round (sim shot1 f=15962: #1147 armamex@3952,1744 and #1861
        // armamex@3920,1744), and the one walking there found it built and went on to a third site, none finished
        // (the unfinished stop at 9:20)
        if let Some(s) = d.filter(|d| d.is_mex()).and_then(|_| {
            self.spots.iter().min_by(|a, b| a.pos.d2(&j.pos).total_cmp(&b.pos.d2(&j.pos)))
        }) {
            Work::Site(s.pos.x as i32, s.pos.z as i32)
        } else if d.is_some_and(|d| d.is_mex() || !d.mobile && d.is_armed()) {
            Work::Site(j.pos.x as i32, j.pos.z as i32)
        } else {
            Work::Role(j.what)
        }
    }

    /// Who does what: one decision over every job the free builders were priced and every job the busy ones still hold in
    /// their plans, for the whole crew together (owner, 2026-12-14: "you will never win if every units decides for itself
    /// without any plan or overall awareness").
    /// - First jobs: of all pairs of a free builder and a job, the one worth most a second first, then the next, each work
    ///   to one builder. A builder whose best work is a need another now answers is priced again once that is booked
    ///   (`again`): its other prices were made without it. Two builders trade first jobs when both together come to more.
    /// - The rest: whoever is free first takes what is worth most a second to it from where it then stands, the busy ones
    ///   from when their job ends, as `side_loss` runs it. A site a free builder gets leaves the busy one's plan.
    /// Each free builder then searches the order of its own share only. Returns them, the one worth most a second first.
    /// Those to be priced again (`again`) stand with the ones that have no work first (sim cal23_6: #1686 stood idle to the stop)
    /// Read from the offers, the plans and the positions the world holds: no engine question
    fn split(&mut self, g: &Game) -> Vec<i32> {
        let h = self.horizon(g).max(f32::EPSILON);
        let mut offers = std::mem::take(&mut self.offers);
        // (nor one sent to eat an idle lab by the plants' part of this round)
        offers.retain(|u, _| self.world.own.contains_key(u) && !self.eaters.contains(u));
        // a site another builder was given since it was priced is no job any more (a kept plan followed in between)
        for (u, of) in offers.iter_mut() {
            of.jobs.retain(|j| {
                !self.claims.iter().any(|c| {
                    c.2 != *u && self.def(c.0).zip(self.def(j.def)).is_some_and(|(a, b)| {
                        c.1.d2(&j.pos) < ((a.xsize.max(a.zsize) + b.xsize.max(b.zsize)) * 4) as f32
                    })
                })
            });
        }
        // the first jobs
        let mut pairs: Vec<(f32, i32, usize)> = offers
            .iter()
            .flat_map(|(u, of)| of.jobs.iter().enumerate().filter(|(_, j)| j.value > 0.0).map(move |(i, j)| (rate(j), *u, i)))
            .collect();
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let mut best: BTreeMap<i32, f32> = BTreeMap::new();
        for (r, u, _) in &pairs {
            best.entry(*u).or_insert(*r);
        }
        let mut owner: BTreeMap<Work, i32> = BTreeMap::new();
        let mut first: BTreeMap<i32, usize> = BTreeMap::new();
        let mut again: BTreeSet<i32> = BTreeSet::new();
        for (_, u, i) in pairs {
            if first.contains_key(&u) || again.contains(&u) {
                continue;
            }
            let w = self.work(&offers[&u].jobs[i]);
            match owner.get(&w) {
                None => {
                    owner.insert(w, u);
                    first.insert(u, i);
                }
                Some(_) if matches!(w, Work::Role(_)) => {
                    again.insert(u);
                }
                Some(_) => {}
            }
        }
        // one with nothing that pays: a shortage it was sent to answer is answered once, and the rest help (`weigh_free`)
        for (u, of) in &offers {
            if first.contains_key(u) || again.contains(u) || !of.decided {
                continue;
            }
            if let Some(j) = of.jobs.first() {
                let w = self.work(j);
                if owner.contains_key(&w) {
                    again.insert(*u);
                } else {
                    owner.insert(w, *u);
                }
            }
        }
        // two trade first jobs while both together come to more a second (each swap raises the sum, so it ends)
        let free: Vec<i32> = first.keys().copied().collect();
        let mut moved = true;
        while moved {
            moved = false;
            for (n, &a) in free.iter().enumerate() {
                for &b in &free[n + 1..] {
                    let (ja, jb) = (&offers[&a].jobs[first[&a]], &offers[&b].jobs[first[&b]]);
                    let (wa, wb) = (self.work(ja), self.work(jb));
                    let of = |u: i32, w: Work| {
                        offers[&u]
                            .jobs
                            .iter()
                            .enumerate()
                            .filter(|(_, j)| j.value > 0.0 && self.work(j) == w)
                            .max_by(|x, y| rate(x.1).total_cmp(&rate(y.1)))
                            .map(|(i, j)| (i, rate(j)))
                    };
                    let (Some((ia, ra)), Some((ib, rb))) = (of(a, wb), of(b, wa)) else { continue };
                    let was = rate(ja) + rate(jb);
                    if ra + rb > was * (1.0 + f32::EPSILON.sqrt()) {
                        first.insert(a, ia);
                        first.insert(b, ib);
                        owner.insert(wa, b);
                        owner.insert(wb, a);
                        moved = true;
                    }
                }
            }
        }
        // the rest of the list, over the whole crew: (builder, when it is free, where it then stands)
        let mut crew: Vec<(i32, f32, Vec3)> = Vec::new();
        for o in self.world.own.values().filter(|o| o.done && !self.army.has(o.id) && !again.contains(&o.id)) {
            let Some(d) = self.def(o.def).filter(|d| d.builder && d.mobile && d.build_speed > 0.0) else { continue };
            if let Some(i) = first.get(&o.id) {
                let j = &offers[&o.id].jobs[*i];
                crew.push((o.id, j.busy, j.pos));
            } else if let (Job::Build { def, pos }, false) = (&o.job, offers.contains_key(&o.id)) {
                let left = self.def(*def).map_or(0.0, |b| {
                    if o.spend > 0.0 {
                        (b.cost_m / o.spend - (g.frame - o.job_frame) as f32 / FPS).max(0.0)
                    } else {
                        self.travel_line_secs(d, o.pos, *pos) + b.build_time / d.build_speed
                    }
                });
                crew.push((o.id, left, *pos));
            }
        }
        let empty: Vec<Pick> = Vec::new();
        let held: BTreeMap<i32, Vec<Pick>> = crew
            .iter()
            .filter(|c| !offers.contains_key(&c.0))
            .filter_map(|c| self.plans.get(&c.0).map(|p| (c.0, p.jobs.iter().map(|j| j.0.clone()).collect())))
            .collect();
        while let Some(w) = (0..crew.len()).min_by(|&a, &b| crew[a].1.total_cmp(&crew[b].1)) {
            let (u, t, at) = crew[w];
            let Some(d) = self.world.own.get(&u).and_then(|o| self.def(o.def)).filter(|_| t < h) else {
                crew.swap_remove(w);
                continue;
            };
            let list = offers.get(&u).map(|o| &o.jobs).or(held.get(&u)).unwrap_or(&empty);
            let mut open: Vec<(Vec3, Work)> = Vec::new();
            let mut pay: Vec<(f32, f32, f32)> = Vec::new();
            for j in list.iter().filter(|j| j.value > 0.0) {
                let (k, Some(jd)) = (self.work(j), self.def(j.def)) else { continue };
                // a need a busy builder's plan answers was in the prices of the free ones: it takes it from nobody
                if !owner.contains_key(&k) && (offers.contains_key(&u) || matches!(k, Work::Site(..))) {
                    open.push((j.pos, k));
                    pay.push((j.value, jd.build_time / d.build_speed, self.line_own(d, at, j.pos, d.build_distance)));
                }
            }
            // the one worth most a second, walked to from the one that could be worth most by its line (`best_paid`)
            match best_paid(&pay, |i| self.travel_line_secs(d, at, open[i].0)).map(|(i, busy)| (open.swap_remove(i), busy)) {
                Some(((pos, k), busy)) => {
                    owner.insert(k, u);
                    crew[w] = (u, t + busy.max(1.0 / FPS), pos);
                }
                None => {
                    crew.swap_remove(w);
                }
            }
        }
        // the shares: what nobody else was given. And a busy builder's plan lets go of a site a free one gets
        let mut order: Vec<(f32, i32)> = Vec::new();
        let mut line: Vec<String> = Vec::new();
        for (u, mut of) in offers {
            if again.contains(&u) {
                line.push(format!("#{u}=again"));
                continue;
            }
            let n = of.jobs.len();
            let lead = first.get(&u).map(|i| of.jobs[*i].clone());
            of.jobs.retain(|j| owner.get(&self.work(j)).is_none_or(|w| *w == u));
            let kinds: BTreeSet<i32> = of.jobs.iter().flat_map(|j| [Some(j.def), j.pair.map(|p| p.0)]).flatten().collect();
            line.push(format!(
                "#{u}={}/{n}{}",
                of.jobs.len(),
                lead.as_ref().map_or(String::new(), |j| format!(
                    ":{}@{:.0},{:.0}",
                    self.def(j.def).map_or("?", |d| d.name.as_str()),
                    j.pos.x,
                    j.pos.z
                ))
            ));
            self.shares.insert(u, kinds);
            order.push((lead.as_ref().map_or(0.0, rate), u));
            self.offers.insert(u, of);
        }
        let mut freed = 0;
        // each held job's work as the split keyed it (an extractor by its spot), read before the plans are changed
        let keys: BTreeMap<i32, Vec<Work>> = held.iter().map(|(u, js)| (*u, js.iter().map(|j| self.work(j)).collect())).collect();
        for (u, p) in self.plans.iter_mut().filter(|(u, _)| held.contains_key(u)) {
            let n = p.jobs.len();
            let mut k = keys[u].iter();
            p.jobs.retain(|_| !k.next().is_some_and(|w| lets_go(*w, owner.get(w).copied(), *u)));
            freed += n - p.jobs.len();
        }
        let own = &self.world.own;
        self.shares.retain(|u, _| own.contains_key(u));
        // the dearest first: by what its best work was worth a second
        let mut left: Vec<(f32, i32)> = again.into_iter().map(|u| (best.get(&u).copied().unwrap_or(0.0), u)).collect();
        left.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        // what each read when it was priced is let go: the work another was just given is the change it is priced again for.
        // Kept, its second pricing read "nothing changed" (`weighed_on`) and ended with no offer, so it went on as it was:
        // about a third of them (245 of 788, sims cal24_1-16), and the Construction Vehicle #1112, the Solar it led with
        // given to #1189, stayed on the Vehicle Plant with the store's path at 0 from 1 s on: 872 -> 1 in 11 s (sims
        // cal25_1, 2, 9, 14, 15 f=4772-5100, the stall stop at 2:50)
        for (_, u) in &left {
            self.weighed_on.remove(u);
        }
        self.again.extend(left.into_iter().map(|x| x.1));
        // and whoever has nothing to do before those still at a job, who lose nothing by waiting: the round prices them one
        // at a time, and the Construction Vehicle #1686, its job over at f=23310, stood behind twenty that were working
        // until its Energy Converter at f=23393 (sim cal23_6, the idle stop at 13:00)
        let idle = |u: &i32| own.get(u).is_some_and(|o| matches!(o.job, Job::None));
        self.again.sort_by_key(|u| !idle(u));
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        g.log(&format!(
            "[ANV-COMMAND] f={} round={} split jobs={} freed={freed} {}",
            g.frame,
            self.side.round + 1,
            owner.len(),
            line.join(" ")
        ));
        order.into_iter().map(|x| x.1).collect()
    }

    /// Builder `u` begins on its share: its jobs and what their pricing answered are what its search reads (`weigh_free`).
    /// Once another builder of the round has its work, each job's energy is asked again with that draw in the forecast, as a
    /// kept plan's next job is (`follow_plan`). False when nothing of it is left that pays and there was something: it is
    /// priced again
    pub fn take_share(&mut self, g: &mut Game, u: i32, mut of: Offer) -> bool {
        let eco = self.eco(g);
        // asked again where the round admitted a draw since they were priced: a plant's unit (`booked`), or another
        // builder's job (`e_round`); with neither, the price's own answer from the same decision stands
        let drawn = self.e_round.borrow().0 == g.frame && !self.e_round.borrow().1.is_empty();
        if (self.booked || drawn) && of.jobs.iter().any(|j| j.value > 0.0) {
            if let Some((at, b)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|b| (o.pos, b))) {
                of.jobs.retain(|j| {
                    self.def(j.def).is_some_and(|d| {
                        let walk = self.walk_own(b, at, j.pos, b.build_distance);
                        let secs = self.frame_secs(b, d, j.pos);
                        self.e_frame(g, u, b, d, (walk, secs), self.per_metal(d, j.face), false).is_ok()
                    })
                });
            }
            if !of.jobs.iter().any(|j| j.value > 0.0) {
                return false;
            }
        }
        self.decided_now.set(of.decided);
        self.carried_now.set(of.carried);
        self.answering_e.set(of.answering);
        self.pick_jobs = Some((u, eco, of.jobs));
        true
    }

    /// Command sends what the round decided: the plan of the side is closed, every unit in it, then each order handed up
    /// goes to its unit if the plan gave it (`planned`, `planned_build`). Run at the end of every decision scope
    /// (`on_frame_in`); the economy's and the plants' orders stay until their round's work is split (`undivided`)
    pub fn carry_out(&mut self, g: &Game) {
        // the orders of a round go out together: the engine's thread stays until the last (`seat`)
        let _out = crate::seat::Think::new(false);
        let mut acts: Vec<Handed> = std::mem::take(&mut *g.acts.borrow_mut());
        g.told.borrow_mut().clear();
        if self.undivided() {
            let (keep, go): (Vec<_>, Vec<_>) = acts.into_iter().partition(|h| matches!(h.from, Some("job" | "yard" | "lab")));
            *g.acts.borrow_mut() = keep;
            acts = go;
        }
        // an order for a unit that died or changed hands while the round was decided is not sent: its new commander's holds.
        // The army's parts are one branch: the order that makes a member the scout is told by "army" and the member is the
        // scout by the time it is sent (sims cmd1-4 f=2797, the first Rover's scouting dropped, the idle stop at 1:37)
        let army = |p: &str| matches!(p, "army" | "micro" | "hunt" | "raid" | "escort" | "scout" | "bomb" | "mend" | "aim");
        acts.retain(|h| {
            // never told by any branch: kept, to be refused as a unit deciding apart
            let Some(from) = h.from else { return true };
            let cmd = self.commander(h.u);
            let sent = self.world.own.contains_key(&h.u) && (self.commands(h.u, from) || army(from) && army(cmd));
            if !sent {
                g.log(&format!("[ANV-COMMAND] f={} not sent: #{} {:?} told by {from}, now under {cmd}", g.frame, h.u, h.act));
            }
            sent
        });
        if acts.is_empty() {
            return;
        }
        // an order not queued behind the others takes their place in the unit's queue: those it replaces are never sent
        let mut last: BTreeMap<i32, usize> = BTreeMap::new();
        for (i, h) in acts.iter().enumerate() {
            if h.replaces() {
                last.insert(h.u, i);
            }
        }
        let mut i = 0;
        acts.retain(|h| {
            i += 1;
            !h.queues() || last.get(&h.u).map_or(true, |l| i > *l)
        });
        // every unit that takes orders has its task: the one it stands on, or what this round gave it
        let mut tasks: BTreeMap<i32, Task> = BTreeMap::new();
        for o in self.world.own.values().filter(|o| o.done) {
            let by = self.commander(o.id);
            if by.is_empty() {
                continue;
            }
            let build = self.side.tasks.get(&o.id).filter(|t| t.by == by).and_then(|t| t.build);
            tasks.insert(o.id, Task { by, build });
        }
        for h in &acts {
            if let (Some(b), Some(t)) = (h.builds(), tasks.get_mut(&h.u)) {
                t.build = Some(b);
            }
        }
        self.close_plan(g, tasks);
        for h in &acts {
            let Some(from) = h.from else {
                self.apart_breach(g, h.u, "no branch", "an order that never passed the chain of command");
                continue;
            };
            let cmd = self.commander(h.u);
            if !self.planned(g, h.u, from, cmd) {
                continue;
            }
            if let Some((def, p)) = h.builds() {
                if !self.planned_build(g, h.u, from, def, p) {
                    continue;
                }
            }
            g.send(h);
            // a build is on its way from the frame it is sent, not the frame it was decided: held for the round's split,
            // the Construction Vehicle #1301's extractor decided at f=7698 left at f=7725, and the watch, timing it from
            // the pick, read it as slower than the slowest and sent it again in the same frame (sim ln2o). Each resend
            // is one more build order on the unfinished gate: the Construction Vehicle #2470's resend was the fourth of
            // its orders in 1,360 frames (sim ln2, the unfinished stop at 12:34)
            if let Some((def, p)) = h.builds() {
                for w in self.order_watch.iter_mut().filter(|w| w.0 == h.u && w.2 == def && w.3 == p && !w.4 && w.5 == 0) {
                    w.1 = g.frame;
                }
            }
            // a plant's share is one unit: the next one it makes is given by the next round
            if from == "lab" {
                self.shares.remove(&h.u);
            }
        }
    }

    /// Whether the plan that stands gave unit `u` to the part that commands it now; if not, the order is refused
    pub fn planned(&self, g: &Game, u: i32, from: &'static str, cmd: &'static str) -> bool {
        match self.side.tasks.get(&u) {
            Some(t) if t.by == cmd => true,
            Some(t) => {
                self.apart_breach(g, u, from, &format!("command's plan {} gave it to {}", self.side.round, t.by));
                false
            }
            None => {
                self.apart_breach(g, u, from, "command's plan has no task for it");
                false
            }
        }
    }

    /// Whether the plan that stands gave unit `u` this very thing to build there, or this unit to make; if not, the order is
    /// refused. A site moved inside the building's own footprint is the same job
    pub fn planned_build(&self, g: &Game, u: i32, from: &'static str, def: i32, pos: Vec3) -> bool {
        let foot = self.def(def).map_or(0.0, |d| (d.xsize.max(d.zsize) * 8) as f32);
        let same = self
            .side
            .tasks
            .get(&u)
            .and_then(|t| t.build)
            .is_some_and(|(d, p)| d == def && (from == "lab" || p.d2(&pos) <= foot));
        // and an economy order is of a kind the split gave this builder (`split`), a plant's is the unit command gave it
        // (`next_phase`): the task above is filled from the orders, the share was decided before any of them went out
        let same = same && (!matches!(from, "job" | "lab") || self.shares.get(&u).is_some_and(|s| s.contains(&def)));
        if !same {
            let what = self.def(def).map_or("?", |d| d.name.as_str());
            self.apart_breach(g, u, from, &format!("{what} at ({:.0},{:.0}) is not its task in command's plan", pos.x, pos.z));
        }
        same
    }

    /// A unit decided apart from the side's plan: counted (the game ends on any) and logged
    fn apart_breach(&self, g: &Game, u: i32, from: &'static str, why: &str) {
        self.apart.set(self.apart.get() + 1);
        g.log(&format!(
            "[ANV-APART] f={} #{u} {} ordered by {from}: {why}",
            g.frame,
            self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or("?", |d| d.name.as_str()),
        ));
    }
}

/// Whether a job drawing `d` a second runs first beside those that do already (`used`): the budget pays both in full.
/// Asked by the switch itself (`high_low`) and by the forecast of a job not begun (`Brain::first_secs`), so the two agree.
/// What a job doesn't draw can't hold it back: beside an upgrade that takes more energy than we make, a Solar Collector,
/// built of metal alone, is the work wanted most
pub(crate) fn fits(used: [f32; 2], d: [f32; 2], budget: [f32; 2]) -> bool {
    (0..2).all(|r| d[r] <= 0.0 || used[r] + d[r] <= budget[r])
}

/// The slowest a lab's unit of `build` build time can be made (`Brain::e_unit`), of the `power` on it `helped` by builders
/// and the lab's `own`: both are held back by the switch, so only the rest, its turrets', sets the pace. Never past the
/// horizon `h`, after which nothing it does is counted
fn slowest(build: f32, power: f32, helped: f32, own: f32, h: f32) -> f32 {
    let fixed = (power - helped - own).max(0.0);
    (build / fixed.max(f32::EPSILON)).min(h).max(build / power.max(f32::EPSILON))
}

/// The seconds a lab's unit is built in that the energy pays (`Brain::e_unit`), from `fast` with all its help to `slow`
/// with all that can be held back left out; `short(secs)` is what it lacks at a pace. `fast` where that is paid, else the
/// first pace paid of those twice as slow each time, `slow` the last, or what is lacking even then. Not `slow` alone: over
/// minutes it meets every later shortage of the forecast. With `best` the fastest pace paid, found by halving to the
/// second: only the order itself needs it, a pick only whether there is one
fn paid_secs(fast: f32, slow: f32, best: bool, mut short: impl FnMut(f32) -> Option<(usize, f32)>) -> Result<f32, (usize, f32)> {
    let Some(lack) = short(fast) else { return Ok(fast) };
    if slow <= fast {
        return Err(lack);
    }
    let (mut no, mut yes) = (fast, (fast * 2.0).min(slow));
    while let Some(lack) = short(yes) {
        if yes >= slow {
            return Err(lack);
        }
        (no, yes) = (yes, (yes * 2.0).min(slow));
    }
    while best && yes - no > 1.0 {
        let mid = (no + yes) / 2.0;
        if short(mid).is_some() {
            no = mid;
        } else {
            yes = mid;
        }
    }
    Ok(yes)
}

/// What is built slower rather than not at all where the energy is short: the lab of a team without one, which makes nothing at all (waiting
/// for the last few energy cost v1a119's T3 25 minutes), and an energy producer, which ends the shortage (`Brain::e_frame`)
fn slowed(first_lab: bool, makes_energy: bool) -> bool {
    first_lab || makes_energy
}

/// The seconds a builder's frame of `build` build time takes that the energy pays (`Brain::e_frame`), and the builder's power
/// where that is less than its `own`, for which it goes on low (`Brain::paced`). `fast` is its full pace, the turrets that
/// join it unasked in it: they are never switched, so they set the slowest pace (`slowest`).
/// Only what `slowed` names (`lab`) is built slower. Anything else short of energy waits, for a producer first
fn frame_pace(lab: bool, build: f32, fast: f32, own: f32, h: f32, best: bool, mut short: impl FnMut(f32) -> Option<(usize, f32)>) -> Result<(f32, Option<f32>), (usize, f32)> {
    if !lab {
        return short(fast).map_or(Ok((fast, None)), Err);
    }
    let power = build / fast.max(f32::EPSILON);
    let s = paid_secs(fast, slowest(build, power, 0.0, own, h), best, short)?;
    // (what the turrets on it give is not the builder's to slow)
    let pace = (build / s.max(f32::EPSILON) - (power - own).max(0.0)).max(0.0);
    Ok((s, (s > fast).then_some(pace)))
}

/// The energy a second that running work gives up over the `secs` from `from` on to a unit worth `worth` per metal: of each
/// (its worth, its draw a second, the energy it still takes), that of the ones worth less, and no more than each has left
/// by then (`Brain::e_unit`)
fn gives_way(work: &[(f32, f32, f32)], worth: f32, from: f32, secs: f32) -> f32 {
    let secs = secs.max(f32::EPSILON);
    work.iter().filter(|w| w.0 < worth).map(|w| (w.2 - w.1 * from).max(0.0).min(w.1 * secs) / secs).sum()
}

/// Who builds on low, of the builders and labs in the order of their worth (`Brain::priorities`): (its full draw, whether
/// it is high on the work it had, its worth per metal). Also what the high ones draw together.
/// - One on high keeps it while nothing worth more needs its place, and its draw is taken first.
/// - Every other, new to its work or left on low, is high if its full draw fits after them, the best first. With none
///   high the best is, so something is always built.
/// - Where it doesn't fit, those on high worth less per metal give way, the least first, if that makes the room; one
///   that gave way is high again if it still fits after. Where even that is not enough nobody moves
/// - One the budget can't pay in full even alone still goes first when it is worth more than every one on high: it is built
///   at the pace the whole income pays. An Advanced Metal Extractor at an advanced constructor's pace draws 112 energy a
///   second, more than one player's income on Pinewood at 5:32 (v1a114), so it stayed low behind whatever worse fitted
///
/// One on low was once left there to the end of its work, whatever had ended before it: two extractors ordered while the
/// commander's Solar held the budget stayed low after it was up and took 74 and 95 s, the others 20 (sim ev_2 f=4383 and
/// f=4957, the Solar done at f=4980; 11 of that game's 17 extractors by constructors to 10:00, median 74 s)
fn high_low(on: &[([f32; 2], bool, f32)], budget: [f32; 2]) -> (Vec<bool>, [f32; 2]) {
    let mut high: Vec<bool> = on.iter().map(|o| o.1).collect();
    let drawn = |high: &[bool]| {
        on.iter().zip(high).filter(|(_, h)| **h).fold([0.0f32; 2], |a, (o, _)| [a[0] + o.0[0], a[1] + o.0[1]])
    };
    for i in 0..on.len() {
        if high[i] {
            continue;
        }
        let mut with = high.clone();
        let has_room = |with: &[bool]| !with.contains(&true) || fits(drawn(with), on[i].0, budget);
        let mut room = has_room(&with);
        for j in (i + 1..on.len()).rev() {
            if room {
                break;
            }
            if with[j] && on[j].2 < on[i].2 {
                with[j] = false;
                room = has_room(&with);
            }
        }
        if room {
            with[i] = true;
            high = with;
        }
    }
    let used = drawn(&high);
    (high.iter().map(|h| !h).collect(), used)
}

#[cfg(test)]
mod best_paid_tests {
    use super::*;
    use std::cell::Cell;

    /// The way `Brain::split` picked before: every job walked to, the last of the equal best
    fn by_all(pay: &[(f32, f32, f32)], walk: impl Fn(usize) -> f32) -> Option<(usize, f32)> {
        (0..pay.len())
            .filter_map(|i| {
                let busy = walk(i) + pay[i].1;
                busy.is_finite().then_some((pay[i].0 / busy.max(1.0 / FPS), i, busy))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| (x.1, x.2))
    }

    // The failure it holds off: every open job walked to for every builder of the crew at each of its turns, 58,211 walks
    // to 31:11 of v1a80. 40 sites a walk apart, of two worths, some behind a cliff, some with no way: the same job, for
    // a quarter of the walks
    #[test]
    fn the_split_walks_only_to_what_can_pay_most() {
        let asked = Cell::new(0usize);
        for c in 0..50usize {
            let line = |i: usize| (i as f32 * 120.0 - c as f32 * 90.0).abs() / 40.0;
            let walk = |i: usize| match i % 9 {
                4 => f32::INFINITY,
                7 => line(i) * 3.0,
                _ => line(i) * 1.1,
            };
            let pay: Vec<(f32, f32, f32)> = (0..40).map(|i| (if i % 5 == 0 { 900.0 } else { 600.0 }, 20.0, line(i))).collect();
            let got = best_paid(&pay, |i| {
                asked.set(asked.get() + 1);
                walk(i)
            });
            assert_eq!(got, by_all(&pay, walk), "builder {c}");
        }
        assert!(asked.get() < 2000 / 4, "{} walks of 2000", asked.get());
    }

    // The opposite: what the line favours is not taken where its walk pays less, a far job worth more is, the last of
    // equals is, and none where no way leads to any
    #[test]
    fn the_nearest_by_the_line_is_not_what_pays_most() {
        assert_eq!(best_paid(&[(100.0, 10.0, 0.0), (100.0, 10.0, 5.0)], |i| [50.0, 5.0][i]), Some((1, 15.0)));
        assert_eq!(best_paid(&[(100.0, 10.0, 0.0), (1000.0, 10.0, 40.0)], |i| [0.0, 40.0][i]), Some((1, 50.0)));
        assert_eq!(best_paid(&[(100.0, 10.0, 0.0), (100.0, 10.0, 0.0)], |_| 5.0), Some((1, 15.0)));
        assert_eq!(best_paid(&[(100.0, 10.0, 0.0), (100.0, 10.0, 0.0)], |_| f32::INFINITY), None);
        assert_eq!(best_paid(&[], |_| 0.0), None);
    }
}

#[cfg(test)]
mod high_low_tests {
    use super::*;

    const MEX: [f32; 2] = [2.5, 25.0];
    const SOLAR: [f32; 2] = [17.9, 0.0];
    const LAB: [f32; 2] = [10.0, 144.0];

    /// sim ev_2: two extractors and a lab on low beside the commander's Solar, worth more for being all but built, which is
    /// then finished. The extractors are raised with what it drew, and the lab, worth less and too dear for the rest, waits
    #[test]
    fn what_waited_is_raised_when_the_one_before_it_ends() {
        let during = [(SOLAR, true, 9.0), (MEX, false, 4.0), (MEX, false, 4.0), (LAB, false, 1.0)];
        assert_eq!(high_low(&during, [11.3, 121.0]).0, [false, true, true, true]);
        let after = [(MEX, false, 4.0), (MEX, false, 4.0), (LAB, false, 1.0)];
        assert_eq!(high_low(&after, [11.3, 121.0]).0, [false, false, true]);
    }

    /// the opposite: one on high is not put low on the work it had as the store runs down (the plant switched 13 times in
    /// 1,587 frames, the gate's game of 2026-12-20, #1105), and one that doesn't fit is not raised
    #[test]
    fn the_store_moving_puts_nobody_low() {
        let on = [(LAB, true, 4.0), (MEX, false, 1.0)];
        assert_eq!(high_low(&on, [14.0, 200.0]).0, [false, false]);
        assert_eq!(high_low(&on, [4.0, 60.0]).0, [false, true]);
        let both = [(LAB, true, 4.0), (MEX, true, 1.0)];
        assert_eq!(high_low(&both, [4.0, 60.0]).0, [false, false]);
    }

    const MOHO: [f32; 2] = [11.5, 162.0];

    /// v1a105 T2 f=25954 (14:25): an Advanced Metal Extractor worth 3.33 per metal waited 145 s behind extractors, winds and
    /// a Solar worth 1.00 to 1.09. They give way, the least first, and what still fits beside it keeps its place
    #[test]
    fn work_worth_more_takes_the_place_of_what_is_worth_less() {
        let on = [
            ([4.1, 75.0], true, 86.5),
            ([4.0, 40.0], true, 4.8),
            (MOHO, false, 3.33),
            ([13.3, 106.0], false, 2.7),
            ([4.0, 0.0], true, 1.09),
            ([8.0, 50.0], true, 1.0),
        ];
        assert_eq!(high_low(&on, [24.0, 634.0]).0, [false, false, false, true, false, true]);
    }

    /// the opposite: work worth less moves nobody, equals move nobody, and one too dear even with all of the lesser ones
    /// gone leaves them as they were
    #[test]
    fn nobody_gives_way_for_nothing() {
        let less = [(MOHO, true, 3.0), (SOLAR, false, 2.0)];
        assert_eq!(high_low(&less, [20.0, 634.0]).0, [false, true]);
        let equal = [(SOLAR, false, 2.0), (MOHO, true, 2.0)];
        assert_eq!(high_low(&equal, [20.0, 634.0]).0, [true, false]);
        let dear = [(MEX, true, 9.0), (SOLAR, false, 3.0), (MEX, true, 1.0)];
        assert_eq!(high_low(&dear, [19.0, 634.0]).0, [false, true, false]);
    }

    /// v1a114 5:32: an upgrade drawing 162 energy a second on an income of 100, worth more than the two jobs on high, was
    /// left low behind them. It goes first; worth less than one of them, it moves nobody
    #[test]
    fn the_best_goes_first_even_where_the_income_cannot_pay_it_whole() {
        let best = [(MOHO, false, 4.0), (MEX, true, 2.0), (SOLAR, true, 1.0)];
        assert_eq!(high_low(&best, [12.0, 100.0]).0, [false, true, true]);
        let second = [(MEX, true, 5.0), (MOHO, false, 4.0), (SOLAR, true, 1.0)];
        assert_eq!(high_low(&second, [12.0, 100.0]).0, [false, true, false]);
        // and what is built of metal alone runs beside it while the metal pays both
        let both = [(MOHO, false, 4.0), ([5.0, 0.0], false, 1.0), (MEX, false, 0.5)];
        assert_eq!(high_low(&both, [20.0, 100.0]).0, [false, false, true]);
    }
}

#[cfg(test)]
mod frame_pace_tests {
    use super::{frame_pace, gives_way, slowed};

    /// v1a258 12:07: a Fusion Reactor (3.4 per metal) is paid at full pace with the Wind Turbines and units under way giving way. The opposite:
    /// for work worth more nothing does, and it is refused as it was, 34 energy short
    #[test]
    fn a_fusion_reactor_takes_the_energy_of_what_is_worth_less() {
        let fast = 175.0;
        let lacks = |worth: f32| move |s: f32| {
            let short = 34.0 - gives_way(&[(1.1, 20.0, 900.0), (4.0, 50.0, 9000.0)], worth, 11.0, s) * s;
            (short > 0.0).then_some((58, short))
        };
        assert_eq!(frame_pace(slowed(false, true), 54000.0, fast, 80.0, 480.0, true, lacks(3.4)), Ok((fast, None)));
        assert!(frame_pace(slowed(false, true), 54000.0, fast, 80.0, 480.0, true, lacks(1.0)).is_err());
    }

    /// v1a256: an Advanced Solar (7,950 build time, 5,000 energy) of a constructor (80 power) 124 energy short is put up slower, not left for
    /// a Solar. The opposites: on nothing to spare it waits, and a building that makes no energy is never slowed
    #[test]
    fn a_generator_a_little_short_is_built_slower() {
        let fast = 7950.0 / 80.0;
        let lacks = |secs: f32, inc: f32| (5000.0 - inc * secs > 0.0).then_some((13, 5000.0 - inc * secs));
        let inc = (5000.0 - 124.0) / fast;
        let (s, pace) = frame_pace(slowed(false, true), 7950.0, fast, 80.0, 480.0, true, |s| lacks(s, inc)).unwrap();
        assert!(s > fast && s < fast + 5.0, "{s}");
        assert!(pace.is_some_and(|p| p < 80.0), "{pace:?}");
        assert!(frame_pace(slowed(false, true), 7950.0, fast, 80.0, 480.0, true, |s| lacks(s, 0.0)).is_err());
        assert!(frame_pace(slowed(false, false), 7950.0, fast, 80.0, 480.0, true, |s| lacks(s, inc)).is_err());
    }

    /// What a Vehicle Plant (1,550 energy) lacks built over `secs` on `inc` spare a second and `sto` in store
    fn lacks(secs: f32, inc: f32, sto: f32) -> Option<(usize, f32)> {
        let short = 1550.0 - inc * secs - sto;
        (short > 0.0).then_some((secs as usize, short))
    }

    /// A Construction Vehicle (90 power) puts up a Vehicle Plant (5,700 build time) in 63 s; 23 energy short at that pace it
    /// builds slower, on low, and is not refused for 25 minutes (v1a119 T3)
    #[test]
    fn a_lab_a_little_short_is_built_slower() {
        let fast = 5700.0 / 90.0;
        let (s, pace) = frame_pace(true, 5700.0, fast, 90.0, 480.0, true, |s| lacks(s, 20.0, 260.0)).unwrap();
        assert!(s > fast && s < fast + 3.0, "the fastest pace paid: {s}");
        assert!(pace.is_some_and(|p| p < 90.0 && p > 85.0), "{pace:?}");
    }

    /// One the energy pays is not slowed; on an empty store with nothing to spare a lab is still refused, so the Solars come
    /// first (sim dbgw f=1036, the stalls of ym3 and zj1); and what is no lab waits as before
    #[test]
    fn a_real_shortage_and_other_buildings_wait() {
        let fast = 5700.0 / 90.0;
        assert_eq!(frame_pace(true, 5700.0, fast, 90.0, 480.0, true, |s| lacks(s, 30.0, 0.0)), Ok((fast, None)));
        assert!(frame_pace(true, 5700.0, fast, 90.0, 480.0, true, |s| lacks(s, -5.0, 0.0)).is_err());
        assert!(frame_pace(false, 5700.0, fast, 90.0, 480.0, true, |s| lacks(s, 20.0, 260.0)).is_err());
    }
}

#[cfg(test)]
mod paid_secs_tests {
    use super::{paid_secs, slowest};

    /// What a unit of 6,900 energy lacks built over `secs` on `inc` spare a second and `sto` in store
    fn lacks(secs: f32, inc: f32, sto: f32) -> Option<(usize, f32)> {
        let short = 6900.0 - inc * secs - sto;
        (short > 0.0).then_some((secs as usize, short))
    }

    /// An Advanced Construction Bot at 600 power takes 19 s, at the lab's own 200 58 s: on 110 spare a second and 1,200 in
    /// store it is made at the slower pace, never held (sim lab5 #2368 f=24961)
    #[test]
    fn a_unit_short_at_full_help_is_built_slower() {
        let s = paid_secs(19.2, 57.5, true, |s| lacks(s, 110.0, 1200.0)).unwrap();
        assert!((51.8..=52.9).contains(&s), "the fastest pace paid: {s}");
        assert_eq!(paid_secs(19.2, 57.5, false, |s| lacks(s, 110.0, 1200.0)), Ok(57.5), "a pick asks only if there is one");
    }

    /// An Advanced Bot Lab alone (600 power, all its own) on 100 spare a second and 1,100 in store: an Advanced Construction
    /// Bot of 11,500 build time is made in 58 s, not refused for ten minutes (v1a117 #3649)
    #[test]
    fn a_lab_alone_builds_at_the_pace_the_energy_pays() {
        let fast = 11500.0 / 600.0;
        let slow = slowest(11500.0, 600.0, 0.0, 600.0, 480.0);
        let s = paid_secs(fast, slow, true, |s| lacks(s, 100.0, 1100.0)).unwrap();
        assert!((58.0..=59.1).contains(&s), "the fastest pace paid: {s}");
    }

    /// Four turrets beside a Bot Lab are never switched: their power is the slowest pace, and the store that ran out at
    /// 12:46 is still refused (sim es10 f=22500). And a later shortage of the forecast doesn't refuse a pace before it
    #[test]
    fn what_the_switch_cannot_hold_back_sets_the_slowest_pace() {
        let slow = slowest(6000.0, 950.0, 0.0, 150.0, 480.0);
        assert_eq!(slow, 6000.0 / 800.0);
        assert!(paid_secs(6000.0 / 950.0, slow, true, |s| lacks(s, 110.0, 1200.0)).is_err());
        let gap = |s: f32| if s > 200.0 { Some((200, 1.0)) } else { lacks(s, 100.0, 1100.0) };
        assert!(paid_secs(19.2, 480.0, true, gap).is_ok());
    }

    /// One the energy pays at full help is not slowed, and one it can't pay at the lab's own pace is still refused, as is
    /// one whose help can't be held back (the stalls of sims bs2 and es10)
    #[test]
    fn a_real_shortage_is_still_refused() {
        assert_eq!(paid_secs(19.2, 57.5, true, |s| lacks(s, 400.0, 1200.0)), Ok(19.2));
        assert!(paid_secs(19.2, 57.5, true, |s| lacks(s, 20.0, 1200.0)).is_err());
        assert!(paid_secs(19.2, 19.2, true, |s| lacks(s, 110.0, 1200.0)).is_err());
    }
}

#[cfg(test)]
mod gives_way_tests {
    use super::gives_way;

    /// A Janus at 110 energy a second worth 3 gives way to a constructor worth 12, not to one worth 2; one nearly done
    /// gives only what it would still have taken, and one done before the unit begins gives nothing (v1a106 f=36555)
    #[test]
    fn only_work_worth_less_gives_its_energy() {
        let janus = (3.0, 110.0, 5000.0);
        assert_eq!(gives_way(&[janus], 12.0, 0.0, 20.0), 110.0);
        assert_eq!(gives_way(&[janus], 2.0, 0.0, 20.0), 0.0, "what runs is worth more");
        assert_eq!(gives_way(&[(3.0, 110.0, 200.0)], 12.0, 0.0, 20.0), 10.0, "nearly done");
        assert_eq!(gives_way(&[(3.0, 110.0, 200.0)], 12.0, 6.0, 20.0), 0.0, "done by then");
        assert_eq!(gives_way(&[janus, (20.0, 300.0, 9000.0)], 12.0, 0.0, 20.0), 110.0);
    }
}
