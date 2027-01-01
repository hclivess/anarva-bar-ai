//! The bombers: runs weighed, sent and closed, and what a run cost read back into the next one and into the lab.
//!
//! Owner, 2026-12-25: "you should have some feedback mechanism about bombing - and adjust unit composition and size as
//! needed if you choose to continue.. you cannot keep sending 3 bombers against aa the whole game". In v1a96 seven runs
//! were sent, six of one bomber, each forecast to lose 0.00-0.17 of a bomber on its way out, and 7 of the 8 sent died:
//! nothing a run cost was ever read again.
use super::*;

/// A gun of theirs a bomber kind flies past: where it stands, its reach on the kind and its damage a second on it
type Flak = (Vec3, f32, f32);

/// A run sent, with what it was forecast at, kept until it is closed (`Brain::bomb_close`)
#[derive(Clone, Debug)]
pub struct BombRun {
    /// the building it bombs and where it stands
    pub target: i32,
    pub at: Vec3,
    /// where the bombers left from, their kind and how many went
    pub from: Vec3,
    pub def: i32,
    pub n: usize,
    /// the frame it was sent and the seconds of its flight one way
    pub sent: i32,
    pub t: f32,
    /// the forecast: what the target's death takes from them, the bombers' loss in metal, those lost before the drop,
    /// the target's health and one bomber's pass
    pub worth: f32,
    pub loss: f32,
    pub lost_out: f32,
    pub hp: f32,
    pub pass: f32,
}

/// A building of theirs a run could go for: its id, where it stands, its kind, its health and what its death takes
type Mark<'a> = (i32, Vec3, &'a Def, f32, f32);

/// A run a wing of one bomber kind could fly: its target, the bombers it takes, and what it gains and costs
#[derive(Clone, Debug)]
pub struct BombPlan {
    pub target: i32,
    pub at: Vec3,
    pub need: f32,
    pub worth: f32,
    pub loss: f32,
    pub lost_out: f32,
    pub hp: f32,
    pub pass: f32,
    pub t: f32,
}

/// What the runs flown took beyond the guns known: that damage and the seconds they flew. Two sums, so it never grows
#[derive(Clone, Copy, Debug, Default)]
pub struct BombBook {
    pub unseen: f32,
    pub secs: f32,
}

impl BombBook {
    /// The damage a second of flight takes that no gun known accounts for: 0 until a run has met any, lower again with
    /// each run that comes through
    pub fn rate(&self) -> f32 {
        if self.secs > 0.0 { self.unseen / self.secs } else { 0.0 }
    }

    /// Close a run: `lost` bombers of `health` in `secs`, where the guns known now (those the run itself found among
    /// them) account for `known`. Returns what they leave unaccounted
    pub fn close(&mut self, lost: f32, health: f32, known: f32, secs: f32) -> f32 {
        let unseen = (lost * health - known).max(0.0);
        self.unseen += unseen;
        self.secs += secs;
        unseen
    }
}

/// The damage the guns do to one flight along the straight line from `c` to `at` at `speed`: each gun's for the time the
/// line is in its reach (air flies straight)
fn line_fire(guns: &[Flak], c: Vec3, at: Vec3, speed: f32) -> f32 {
    let (dx, dz) = (at.x - c.x, at.z - c.z);
    let len = (dx * dx + dz * dz).sqrt().max(f32::EPSILON);
    guns.iter()
        .map(|&(p, r, dps)| {
            let along = ((p.x - c.x) * dx + (p.z - c.z) * dz) / len;
            let off2 = (p.x - c.x).powi(2) + (p.z - c.z).powi(2) - along * along;
            if off2 >= r * r {
                return 0.0;
            }
            let half = (r * r - off2).sqrt();
            let chord = ((along + half).min(len) - (along - half).max(0.0)).max(0.0);
            // along: a bomber flies, the line is its way
            dps * chord / speed.max(f32::EPSILON)
        })
        .sum()
}

/// The bombers a run takes, those of them lost before the drop and those lost there and back, under `fire` on the way out.
/// The guns fire at one bomber at a time, so the fire is the run's and not each bomber's: counted for each, a second
/// bomber only ever added its own loss, and runs were sent with one (v1a95 6 of 7, v1a96 6 of 7). The fewest whose drop,
/// after the way out, takes the building's health
fn run_need(fire: f32, health: f32, pass: f32, hp: f32) -> (f32, f32, f32) {
    let out = fire / health.max(f32::EPSILON);
    let need = (out + hp / pass.max(f32::EPSILON)).ceil().max(1.0);
    (need, out, (2.0 * out).min(need))
}

/// What a wing of `m` bombers takes over the horizon `h`, of the runs `(need, net, seconds there and back)`: the runs it
/// has the bombers for, the best a second first, one after another until the time is out. A wing short of a dearer run is
/// worth its share of the wing that flies it, so the first bomber of five is worth a fifth and not nothing. A run that
/// costs more than it takes is worth nothing, and once they all do, so is a bomber: the lab buys none and its metal goes
/// to what its price says next
fn wing_worth(runs: &[(f32, f32, f32)], m: f32, h: f32) -> f32 {
    let mut pays: Vec<&(f32, f32, f32)> = runs.iter().filter(|r| r.1 > 0.0).collect();
    pays.sort_by(|a, b| (b.1 / b.2).total_cmp(&(a.1 / a.2)));
    let flown = |size: f32| -> f32 {
        let (mut left, mut sum) = (h, 0.0);
        for r in pays.iter().filter(|r| r.0 <= size) {
            if left <= 0.0 {
                break;
            }
            sum += r.1 * (left / r.2).min(1.0);
            left -= r.2;
        }
        sum
    };
    let mut sizes: Vec<f32> = pays.iter().map(|r| r.0).filter(|&s| s > m).collect();
    sizes.sort_by(f32::total_cmp);
    sizes.dedup();
    sizes.into_iter().map(|s| flown(s) * m / s).fold(flown(m), f32::max)
}

impl Brain {
    /// Whether a unit is a bomber: it flies and every gun it fires is a bomb, released over what it hits
    pub fn is_bomber(&self, d: &Def) -> bool {
        let mut guns = d.weapons.iter().filter(|w| !w.shield && !w.manual && !w.bogus).peekable();
        d.flies && guns.peek().is_some() && guns.all(|w| w.kind == "AircraftBomb")
    }

    /// What `n` more bombers of a kind are worth to the wing we have: what it takes with them less what it takes without
    /// (`wing_worth`, over the runs last weighed, `bomb_plans`). The lab's price of a bomber (`force_value_t`): it was
    /// priced as a fighter of the army, which it never joins, so no run's loss could stop the next one being made
    pub(crate) fn bomb_value(&self, d: &Def, n: f32) -> f32 {
        let Some(runs) = self.army.bomb_runs.get(&d.id) else { return 0.0 };
        let have = self.army.wing.iter().filter(|u| self.world.own.get(u).is_some_and(|o| o.def == d.id)).count() as f32;
        wing_worth(runs, have + n, self.h) - wing_worth(runs, have, self.h)
    }

    /// The guns of theirs known that can hit a bomber of kind `b`
    fn flak_on(&self, b: &Def) -> Vec<Flak> {
        self.world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def).filter(|d| d.is_armed()).map(|d| (e.pos, self.defs.range_vs(d, b), self.defs.dps(d, b))))
            .filter(|f| f.1 > 0.0 && f.2 > 0.0)
            .collect()
    }

    /// The bomber kinds we have or could have: those in the wing, and those a lab of ours, or one our builders can put
    /// up, makes. The lab weighs a bomber, and an Aircraft Plant, before the first one flies
    fn bomber_kinds(&self) -> BTreeSet<i32> {
        let have: BTreeSet<i32> = self.world.own.values().map(|o| o.def).collect();
        let next: BTreeSet<i32> = have.iter().filter_map(|&i| self.def(i)).flat_map(|d| d.options.iter().copied()).collect();
        let made = next.iter().filter_map(|&i| self.def(i)).flat_map(|d| d.options.iter().copied());
        have.iter().copied().chain(next.iter().copied()).chain(made).filter(|&i| self.def(i).is_some_and(|d| self.is_bomber(d))).collect()
    }

    /// Every run a wing of kind `b` standing at `c` could fly, each of the `marks` weighed:
    /// - the bombers' pass: each one's bombs on it (a salvo's damage at its armour);
    /// - the fire on the way: the guns known, for the time the flight is in their reach, and what past runs met beyond the
    ///   guns known for each second of it (`BombBook`); the same again on the way back;
    /// - the bombers it takes and loses (`run_need`), against what the building's death takes from them.
    fn bomb_plans(&self, b: &Def, c: Vec3, marks: &[Mark]) -> Vec<BombPlan> {
        let guns = self.flak_on(b);
        let unseen = self.army.bomb_book.rate();
        let cost = b.value(self.defs.e_per_m);
        marks
            .iter()
            .filter_map(|&(target, at, d, hp, worth)| {
                let pass: f32 = b
                    .weapons
                    .iter()
                    .filter(|w| w.kind == "AircraftBomb" && (w.only_target & d.category) != 0)
                    .map(|w| w.damages.get(d.armor).copied().unwrap_or(0.0) * w.salvo.max(1.0))
                    .sum();
                if pass <= 0.0 {
                    return None;
                }
                // along: a bomber flies, the line is its way
                let t = (c.d2(&at) / b.speed.max(f32::EPSILON)).max(1.0 / FPS);
                let fire = line_fire(&guns, c, at, b.speed) + unseen * t;
                let (need, lost_out, lost) = run_need(fire, b.health, pass, hp);
                Some(BombPlan { target, at, need, worth, loss: lost * cost, lost_out, hp, pass, t })
            })
            .collect()
    }

    /// Close the run out against what happened: what its bombers took beyond the guns known by now goes in the book the
    /// next run is weighed with. A run that lost every bomber with its target standing lost them on the way out, so it is
    /// booked at that flight's time and not at the round's that found it over
    fn bomb_close(&mut self, g: &mut Game, r: &BombRun, gone: bool) {
        let left = self.army.bomb.len();
        let secs = (g.frame - r.sent) as f32 / FPS;
        let flown = if left == 0 && !gone { secs.min(r.t) } else { secs };
        let (known, health) = self.def(r.def).map_or((0.0, 0.0), |b| {
            // a bomber goes round again over its target until it is dead: the known guns had it that much longer
            (line_fire(&self.flak_on(b), r.from, r.at, b.speed) * (flown / r.t).max(1.0), b.health)
        });
        // one bomber's metal, for the gate and the tool that set the runs' losses against what they took
        let value = self.def(r.def).map_or(0.0, |b| b.value(self.defs.e_per_m));
        let unseen = self.army.bomb_book.close(r.n.saturating_sub(left) as f32, health, known, flown);
        g.log(&format!(
            "[ANV-BOMB] f={} end #{} gone={gone} left={left}/{} s={secs:.0} worth={:.0} loss={:.0} lost_out={:.2} hp={:.0} pass={:.0} value={:.0} known={known:.0} unseen={unseen:.0} rate={:.1}",
            g.frame, r.target, r.n, r.worth, r.loss, r.lost_out, r.hp, r.pass, value, self.army.bomb_book.rate()
        ));
    }

    /// The bombers go out as one run, sized to kill what they go for in one pass, never one at a time (owner, 2026-12-21:
    /// "bombing runs that include several bombers instead of going out with one"). Before it, a bomber was the body's like
    /// a Pawn, and the hunt and micro's joins took them one by one: sim ka_3 built 23 Thunders, all 23 died and they
    /// killed nothing, the Thunder #11164 sent alone at f=53070 to a Sumo 2,600 off and shot down by a coraak at
    /// (3507,2040) 14 s on. A player gathers the bombers and sends them together at a building worth the loss.
    /// The runs of each bomber kind are weighed (`bomb_plans`) and kept for the lab (`bomb_value`). The one that takes
    /// most over its loss for a second of flight goes, if the wing has the bombers for it; none: the wing waits, and is
    /// weighed again when a bomber joins or comes back, or a building or gun of theirs is new or gone (`bomb_key`).
    /// The run ends when its target is gone or no bomber of it has an order left, and what it cost is booked
    /// (`bomb_close`). `[ANV-BOMB]` logs both, closed by `tools/bomb_close.py`
    pub(crate) fn bomb_run(&mut self, g: &mut Game) {
        let f = g.frame;
        let wing: BTreeSet<i32> = self
            .army
            .members
            .iter()
            .copied()
            .filter(|u| self.world.own.get(u).filter(|o| o.done).and_then(|o| self.def(o.def)).is_some_and(|d| self.is_bomber(d)))
            .collect();
        self.army.wing = wing;
        let wing = self.army.wing.clone();
        self.army.bomb.retain(|u, _| wing.contains(u));
        if let Some(r) = self.army.bomb_sent.clone() {
            let gone = !self.world.enemies.contains_key(&r.target);
            let busy = self.army.bomb.keys().any(|&u| g.unit_order_count(u) > 0 || g.order_on_way(u));
            if !gone && busy {
                return;
            }
            self.bomb_close(g, &r, gone);
            // back where the wing waits: over their base a bomber with no order circles under their guns
            let home = self.home;
            for u in std::mem::take(&mut self.army.bomb).into_keys() {
                if self.chain(g, u, "bomb") {
                    g.move_to(u, home, 0);
                }
            }
            self.army.bomb_sent = None;
            self.army.bomb_key = None;
        }
        // the wing at home: every bomber of it with nothing to do
        let free: Vec<(i32, Vec3, i32)> = wing
            .iter()
            .filter(|&&u| g.unit_order_count(u) == 0 && !g.order_on_way(u))
            .filter_map(|u| self.world.own.get(u).map(|o| (o.id, o.pos, o.def)))
            .collect();
        let known = |armed: bool| {
            self.world.enemies.values().filter(|e| self.def(e.def).is_some_and(|d| if armed { d.is_armed() } else { !d.mobile && (e.los || e.radar) })).count()
        };
        let key = (free.iter().map(|m| m.0).collect::<Vec<_>>(), known(false), known(true));
        if self.army.bomb_key.as_ref() == Some(&key) {
            return;
        }
        let their_bp = self.their_bp();
        // each building of theirs we know the kind of and see or hold on radar (a unit walks off before a run gets there),
        // its worth worked out once for every bomber kind
        let marks: Vec<Mark> = self
            .world
            .enemies
            .values()
            .filter(|e| e.los || e.radar)
            .filter_map(|e| self.def(e.def).filter(|d| !d.mobile).map(|d| (e, d)))
            .map(|(e, d)| (e.id, e.pos, d, self.world.enemy_hp(e, d), self.kill_worth(g, d, e.pos, their_bp)))
            .collect();
        let mut runs: BTreeMap<i32, Vec<(f32, f32, f32)>> = BTreeMap::new();
        // the best run the wing has the bombers for, and the best it is short of, for the log
        // (by our doctrine first, then by what it pays a second: `Def::doctrine`)
        let class = |p: &BombPlan| self.world.enemies.get(&p.target).and_then(|e| self.def(e.def)).map_or(u8::MAX, |d| d.doctrine());
        let before = |p: &BombPlan, rate: f32, q: &BombPlan, was: f32| class(p).cmp(&class(q)).then(was.total_cmp(&rate)).is_lt();
        let mut best: Option<(f32, i32, Vec3, BombPlan)> = None;
        let mut short: Option<(f32, BombPlan)> = None;
        for k in self.bomber_kinds() {
            let Some(b) = self.def(k) else { continue };
            let at: Vec<Vec3> = free.iter().filter(|m| m.2 == k).map(|m| m.1).collect();
            // the kind's bombers at rest, or where its first would stand
            let c = if at.is_empty() {
                self.home
            } else {
                at.iter().fold(Vec3::new(0.0, 0.0, 0.0), |s, p| s.add(p)).scale(1.0 / at.len() as f32)
            };
            let plans = self.bomb_plans(b, c, &marks);
            for p in &plans {
                let rate = (p.worth - p.loss) / p.t;
                if at.is_empty() || rate <= 0.0 {
                    continue;
                }
                if p.need > at.len() as f32 {
                    if short.as_ref().is_none_or(|s| before(p, rate, &s.1, s.0)) {
                        short = Some((rate, p.clone()));
                    }
                } else if best.as_ref().is_none_or(|s| before(p, rate, &s.3, s.0)) {
                    best = Some((rate, k, c, p.clone()));
                }
            }
            runs.insert(k, plans.iter().map(|p| (p.need, p.worth - p.loss, 2.0 * p.t)).collect());
        }
        self.army.bomb_runs = runs;
        let Some((rate, def, from, p)) = best else {
            if !free.is_empty() {
                g.log(&format!(
                    "[ANV-BOMB] f={f} wait wing={} targets={} guns={} unseen={:.1} short={}: no run pays",
                    key.0.len(),
                    key.1,
                    key.2,
                    self.army.bomb_book.rate(),
                    short.map_or("none".into(), |(_, s)| format!("#{} need={:.0} worth={:.0} loss={:.0}", s.target, s.need, s.worth, s.loss)),
                ));
            }
            self.army.bomb_key = Some(key);
            return;
        };
        let mut near: Vec<(f32, i32)> = free.iter().filter(|m| m.2 == def).map(|m| (m.1.d2(&p.at), m.0)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let went: Vec<i32> = near.into_iter().take(p.need as usize).map(|m| m.1).collect();
        let target = self.world.enemies.get(&p.target).and_then(|e| self.def(e.def));
        let name = target.map_or("?", |d| d.name.as_str());
        let human = target.map_or("unit", super::remarks::called);
        g.log(&format!(
            "[ANV-BOMB] f={f} send {name}#{} at ({:.0},{:.0}) n={} members={} worth={:.0} loss={:.0} lost_out={:.2} hp={:.0} pass={:.0} rate={rate:.1}",
            p.target,
            p.at.x,
            p.at.z,
            went.len(),
            went.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(","),
            p.worth,
            p.loss,
            p.lost_out,
            p.hp,
            p.pass
        ));
        // the run in chat: what it goes for (`Brain::chat`); what it expects to take is in the line above
        let line = super::remarks::bombers(human, &super::remarks::place(p.at, g.map_size()));
        self.chat(g, f, crate::game::Hear::Allies, &line);
        let n = went.len();
        for u in went {
            if self.chain(g, u, "bomb") {
                g.attack(u, p.target, 0);
                self.army.bomb.insert(u, p.target);
            }
        }
        self.army.bomb_sent = Some(BombRun {
            target: p.target,
            at: p.at,
            from,
            def,
            n,
            sent: f,
            t: p.t,
            worth: p.worth,
            loss: p.loss,
            lost_out: p.lost_out,
            hp: p.hp,
            pass: p.pass,
        });
        self.army.bomb_key = None;
    }
}

#[cfg(test)]
/// The bombers' feedback on v1a96's own numbers: a Whirlwind of 670 health dropping 560, worth 226
mod bomb_tests {
    use super::*;

    const HEALTH: f32 = 670.0;
    const PASS: f32 = 560.0;
    const COST: f32 = 226.0;

    /// A run at a target 20 s off with nothing known on the way: the bombers it takes and what it loses in metal
    fn run(b: &BombBook, hp: f32) -> (f32, f32) {
        let (need, _, lost) = run_need(b.rate() * 20.0, HEALTH, PASS, hp);
        (need, lost * COST)
    }

    #[test]
    /// v1a96 f=33877: two sent at a Guard worth 102, forecast to lose 80, both shot down by guns never known. The next at
    /// it must cost more than it is worth, and a Fusion Reactor's must take more bombers than before
    fn a_run_shot_down_unseen_makes_the_next_dearer() {
        let mut b = BombBook::default();
        assert_eq!(run(&b, 270.0), (1.0, 0.0));
        let before = run(&b, 4500.0).0;
        b.close(2.0, HEALTH, 114.0, 20.0);
        let (need, loss) = run(&b, 270.0);
        assert!(need > 1.0 && loss > 102.0, "need={need} loss={loss}");
        assert!(run(&b, 4500.0).0 > before);
    }

    #[test]
    /// The other way: runs that come back whole cost the next nothing, and wash an old loss out; and a loss the known
    /// guns account for is not booked again as unseen
    fn runs_that_come_through_are_not_feared() {
        let mut b = BombBook::default();
        b.close(0.0, HEALTH, 0.0, 40.0);
        assert_eq!(run(&b, 270.0), (1.0, 0.0));
        assert_eq!(b.close(1.0, HEALTH, 900.0, 20.0), 0.0);
        b.close(1.0, HEALTH, 0.0, 20.0);
        let hurt = b.rate();
        b.close(0.0, HEALTH, 0.0, 200.0);
        assert!(b.rate() < hurt / 2.0);
    }

    #[test]
    /// The guns' fire is the run's, not each bomber's: ten bombers under fire that downs one lose one on the way out
    fn a_bigger_wing_does_not_draw_more_fire() {
        let (need, out, lost) = run_need(HEALTH, HEALTH, PASS, 9.0 * PASS);
        assert_eq!((need, out, lost), (10.0, 1.0, 2.0));
    }

    #[test]
    /// The lab's price: nothing once no run pays, a share of the wing a dear target takes, and nothing for a bomber past
    /// what the runs take
    fn a_bomber_is_worth_the_runs_it_makes_possible() {
        let worth = |runs: &[(f32, f32, f32)], have: f32| wing_worth(runs, have + 1.0, 600.0) - wing_worth(runs, have, 600.0);
        assert_eq!(worth(&[(2.0, -300.0, 40.0), (3.0, -50.0, 40.0)], 0.0), 0.0);
        let dear = [(1.0, 60.0, 40.0), (5.0, 3000.0, 40.0)];
        assert!(worth(&dear, 0.0) >= 600.0 && worth(&dear, 3.0) >= 600.0);
        assert_eq!(worth(&dear, 5.0), 0.0);
    }

    #[test]
    /// A flight past a gun is hit for the time in its reach, and one wide of it is not
    fn fire_is_for_the_time_in_reach() {
        let p = |x: f32, z: f32| Vec3 { x, y: 0.0, z };
        let gun = [(p(500.0, 0.0), 100.0, 10.0)];
        assert!((line_fire(&gun, p(0.0, 0.0), p(1000.0, 0.0), 100.0) - 20.0).abs() < 0.01);
        assert_eq!(line_fire(&gun, p(0.0, 200.0), p(1000.0, 200.0), 100.0), 0.0);
    }
}
