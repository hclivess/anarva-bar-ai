//! The builder's radar jobs: kind `radar` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::{Brain, FPS};
use crate::brain::econ::{Eco, Pick, chord_span, energy_rate, span_union};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};
use crate::world::Job;

/// Seconds from now (`now`, the clock) before which a radar shows nothing: until their first fighter can be out (`first`), unless
/// some of theirs is unseen already (`unseen_m`)
fn shows_from(unseen_m: f32, first: f32, now: f32) -> f32 {
    if unseen_m > 0.0 || !first.is_finite() { 0.0 } else { (first - now).max(0.0) }
}

#[cfg(test)]
mod shows_from_tests {
    use super::shows_from;

    /// v1a245 0:14, their first fighter at 1:26: needed 72 s on; at once when one is out, or known and unseen
    #[test]
    fn a_radar_is_needed_from_their_first_fighter() {
        assert_eq!(shows_from(0.0, 86.0, 14.0), 72.0);
        assert_eq!((shows_from(0.0, 86.0, 100.0), shows_from(300.0, 86.0, 14.0)), (0.0, 0.0));
    }
}

impl Brain {
    /// The radars we have or are putting up, each with its reach, but for the one of kind `opt` being asked about and the
    /// job of builder `id`
    // the radars we have: standing, still a frame, or another builder's job. Counted only once standing, a
    // second builder saw the way uncovered while the first one's radar went up and put another beside it
    // (owner's game, Comet Catcher Remake, 2026-12-02: "you also built 2 radars next to one another")
    // - but not the one being asked about (a frame weighed again under a new foe, `builds_on`, or the place
    // walked to): its own frame read as the radar that already covers the way, and its place was sought again by
    // the front edge of today, so 4 of 6 radar frames read `worth=-` and were left (sims wp1-wp8)
    pub(crate) fn radars_up(&self, opt: i32, id: i32) -> Vec<(Vec3, f32)> {
        let asked = self.frame_up.get().filter(|f| f.0 == opt).map(|f| f.1);
        self.world
        .own
        .values()
        .filter(|r| r.done || asked.is_none_or(|p| p.d2(&r.pos) >= f32::EPSILON))
        .filter_map(|r| {
            self.def(r.def)
                .filter(|rd| !rd.mobile && rd.radar > 0.0)
                .map(|rd| (r.pos, rd.radar))
        })
        .chain(
            self.world.own.values().filter(|w| w.id != id).filter_map(
                |w| match w.job {
                    Job::Build { def, pos } => self
                        .def(def)
                        .filter(|rd| !rd.mobile && rd.radar > 0.0)
                        .map(|rd| (pos, rd.radar)),
                    _ => None,
                },
            ),
        )
        .collect()
    }

    /// A radar where it shows what our sight misses
    pub(crate) fn job_radar(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, raider, ready, .. } = *cx;
        let out = &mut cx.out;
        if d.radar > 0.0
            && d.weapons.is_empty()
            && !d.factory
            && !d.builder
            && !d.is_mex()
            && energy_rate(d, g) <= 0.0
        {
            // a radar shows what hits us unseen: where shooters we could neither see nor had on radar cost us metal
            // (measured this game, the rate so far), seen they are answered - the army takes its square-law share
            // of that loss back. Hits already in a radar's reach are not counted again (rs055/rs056: no radar all
            // game; Wolverines and Levelers never seen killed 95 Pawns in 13:xx and the commander)
            let secs = (g.frame as f32 / FPS).max(1.0 / FPS);
            let asked = self.frame_up.get().filter(|f| f.0 == opt).map(|f| f.1);
            let radars = self.radars_up(opt, o.id);
            let hits: Vec<(Vec3, f32)> = self
                .world
                .unseen_hits
                .iter()
                .filter(|h| !radars.iter().any(|r| h.0.d2(&r.0) <= r.1))
                .map(|h| (h.0, h.2))
                .collect();
            let answered =
                crate::brain::army::share(self.our_force().strength(), self.enemy_force().strength());
            let best = self
                .world
                .own
                .values()
                .filter(|a| a.done && self.def(a.def).is_some_and(|ad| !ad.mobile))
                .map(|a| {
                    (
                        hits.iter()
                            .filter(|h| h.0.d2(&a.pos) <= d.radar)
                            .map(|h| h.1)
                            .sum::<f32>(),
                        a.pos,
                    )
                })
                .max_by(|x, y| x.0.total_cmp(&y.0));
            // and what it tells: their army comes to ours along the way between the bases, and a radar on our front
            // edge of that way sees it pass - the metal of their army we only estimate is then counted, not assumed,
            // for the share of that way its reach covers. A player puts one up by 3:20 (99 of 107 1v1 winners,
            // runs/replays.db `built`, quartiles 2.6-3.8 min, 4 by 10:00) and needs no unseen hit to do it (rs100: no
            // radar all game, `radar ... v=-71 [lost=33]`, while the army stood on defend against `budget=7115`, BARb's
            // real army 2890; #133)
            // - the army whose place we don't know now: their army (the estimate, or the fighters seen if more) less
            // what is in our sight or on our radar this moment. A unit seen once and gone is not known: where it
            // stood is stale (rs114 3:00-6:00: `unseen=0` with BARb's army last seen, the radar valued at its cost
            // and never built - owner, 2026-11-30: "WHY NO RADAR")
            // - the army we reckon, not every metal we can't place (`unseen_m`)
            let unseen_m = self.unseen_m();
            let way = self.home.d2(&self.enemy_home).max(f32::EPSILON);
            let front = self
                .world
                .own
                .values()
                .filter(|a| a.done && self.def(a.def).is_some_and(|ad| !ad.mobile))
                .map(|a| a.pos)
                .min_by(|x, y| x.d2(&self.enemy_home).total_cmp(&y.d2(&self.enemy_home)));
            // the share of the way between the bases a radar reaches, less what our standing radars reach of it
            // already: one that died leaves its part uncovered again
            let spans: Vec<(f32, f32)> = radars
                .iter()
                .filter_map(|r| chord_span(self.home, self.enemy_home, r.0, r.1))
                .collect();
            let covered = span_union(spans.clone());
            let (_, at) = match best.filter(|b| b.0 > 0.0) {
                Some(b) => b,
                // no building with an unseen hit in reach: the building of ours nearest their base, the front edge of
                // the way between the bases; with no building of ours standing, nothing to put it by
                None => match front {
                    Some(f) => (0.0, f),
                    None => return Then::NextOption,
                },
            };
            let Some(pos) = asked.or_else(|| self.site(g, opt, at, d.radar / 2.0)) else {
                // no buildable site within half its reach of that building: no job
                return Then::NextOption;
            };
            // the unseen hits it shows are those in its reach from where it will stand, not from the building it was
            // looked for by: counted from that building, a radar 129 out from a standing one was paid for hits only
            // the standing one reached (rs259 f=15450: `radar:armrad@2800,1344 v=4 [lost=52 ... cover=0.11]`, the
            // first at 2784,1472 up since f=13367)
            let lost: f32 = hits
                .iter()
                .filter(|h| h.0.d2(&pos) <= d.radar)
                .map(|h| h.1)
                .sum::<f32>();
            // what this one adds: the stretch of the way it reaches that no other radar reaches. Taken as its chord
            // less the total covered, one beside a standing radar still added its whole chord
            let cover =
                chord_span(self.home, self.enemy_home, pos, d.radar).map_or(0.0, |sp| {
                    let mut with = spans.clone();
                    with.push(sp);
                    ((span_union(with) - covered).max(0.0) / way).min(1.0)
                });
            let tt = self.travel_secs(g, b, o.pos, pos);
            let tb = self.build_secs(eco, b.build_speed, d);
            let left = (h - tt - tb).max(0.0);
            // what the radar sees is their army over its life, not the army they have now: from our clock of their
            // first fighter (`their_first`, the lab our own plan puts) one more fighter every `their_unit_secs`, its
            // average over the seconds the radar stands. Read now, at 1:20 their army was nothing and the radar priced
            // `v=238` against a solar's 31,113: the owner's Comet Catcher game of 2026-12-10, the first radar at 2:57
            // ("RADAR NOT BUILT AFTER 2 MINUTES: FAILURE AND INSTANT END TO THE GAME")
            let (a, z) = (secs + tt + tb, secs + h);
            let first = self.their_first();
            let unit = self.their_unit_secs();
            let each = self.their_first_def().map_or(0.0, |f| f.cost_m);
            let grown = if z > a && first.is_finite() && unit > 0.0 && z > first {
                let lo = a.max(first);
                // the fighters out at t: 1 + (t - first) / unit, integrated over [lo, z], averaged over the radar's life
                let n = |t: f32| (t - first) + (t - first) * (t - first) / (2.0 * unit);
                each * (n(z) - n(lo)) / (z - a)
            } else {
                0.0
            };
            // - and until then it shows nothing: needed from their first fighter on, as a tower from the raid (`Pick::from`). As
            //   needed at once, a radar, a floating radar and a Tidal stood before the first plant, up at 1:47, and all three were
            //   shot within the minute (v1a245 f=422, `radar v=2023` before `lab v=1197`)
            let from = shows_from(unseen_m, first, secs);
            let info = unseen_m.max(grown) * cover * left / h.max(f32::EPSILON);
            // what it saves is metal of ours (the army not thrown at what it could not place, the buildings answered
            // in time), so it is priced as our metal is, like its cost: in plain metal against a cost at `p_m`, a
            // radar was worth less than its 60 metal whenever metal was short (v1a35 f=9180: `v=1456` beside an
            // extractor's 68885 at pM 22.7)
            // - and the warning it gives of a raid: what our fighters keep by coming sooner (`warn_gain`)
            let warns = self.warn_gain(g, pos, d.radar, tt + tb, h, (ready, raider), &radars);
            // - and the sites of the commander's own trips it shows (`eye_trips`), in the prices the trips were weighed in
            // (the commander's own list adds it once this round's risks are in, `Brain::jobs`)
            let trips = if b.commander { 0.0 } else { self.eye_trips(g, eco, pos, d.radar, left, &radars) };
            let (v, face) = eco.valued(|e| (lost / secs * left * answered + info + warns) * e.p_m - e.cost(d));
            out.push(Pick { def: opt, pos, value: v + trips, face: face + trips, busy: tt + tb, what: "radar", note: format!("[warns={warns:.0} trips={trips:.0} lost={lost:.0} secs={secs:.0} answered={answered:.2} unknown_m={unseen_m:.0} covered={covered:.0}/{way:.0} cover={cover:.2} info={info:.0} grown={grown:.0}]"), from, pair: None, risk: 0.0, fight: None });
            return Then::NextOption;
        }
        Then::NextKind
    }
}
