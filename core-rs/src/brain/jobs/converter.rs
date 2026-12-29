//! The builder's converter jobs: kind `conv` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::Game;

impl Brain {
    /// A converter: the metal it makes of energy that would be stored or lost
    pub(crate) fn job_conv(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, ev, .. } = *cx;
        let out = &mut cx.out;
        // a converter turns energy nothing spends into metal: the energy income beyond what our spending and
        // upkeep draw, the converters we have already take, and the store can still hold over the time left - at
        // its own rate (capacity energy/s buys capacity x efficiency metal/s), the metal worth what we spend it on
        // (rs069: energy WASTE 38-62/s at 6, 9-12 min while metal stalled 3:00-12:00; no converter was a job)
        if let (Some(cap), Some(eff)) = (
            d.param("energyconv_capacity")
                .and_then(|s| s.parse::<f32>().ok()),
            d.param("energyconv_efficiency")
                .and_then(|s| s.parse::<f32>().ok()),
        ) {
            // what it makes, read before any site (it does not hang on where it stands): worth nothing even with no
            // walk, it is no job (only `value > 0` is taken; after the loop only the risks come off it) and is not sought a site:
            // an Energy Converter at `over=0.0` was searched from home and priced `v=-21` (gate23 replayed f=10561)
            let over = super::super::econ::mean(&eco.e_thrown, 0.0, eco.run_now);
            let spill = eco.spill_m / h.max(f32::EPSILON);
            let m = (over.min(cap) * eff - spill).max(0.0);
            let (tb, _, waits) = self.crew_secs(g, eco, o.id, self.home, d, m);
            if m * eco.p_m * (h - tb).max(0.0) - eco.cost(d) - waits <= 0.0 {
                // the metal it makes of thrown-away energy over the horizon left after its build does not pay its cost
                return Then::NextOption;
            }
            // its own build draws energy (`cost_e` over `tb`): a converter turns only energy nothing else would use, so
            // its build must come out of that too. Played into the forecast beside our jobs: if energy runs short anywhere
            // it did not, the converter takes energy our builders and labs need, and it is no job. Priced at the energy
            // floor alone, its build read free: an Energy Converter at 1:07 on 90 e/s income (`over=2.0 m=0.03` at
            // `pM=35`), the store empty from 1:35 (sim gate); 1v1 players build their first at 8:00 median, at 525 e/s
            // income (91 player-games in runs/replays.db; the one on Comet Catcher at 2:57, 120 e/s)
            let with = eco.gap_e_with(
                crate::brain::sim::Flow {
                    start: 0.0,
                    m: d.cost_m / tb.max(f32::EPSILON),
                    e: d.cost_e / tb.max(f32::EPSILON),
                    left: tb,
                    rank: crate::brain::sim::NEW,
                    ..Default::default()
                },
                h,
            );
            let more: f32 = with.iter().sum::<f32>() - eco.gap_e.iter().sum::<f32>();
            if more > f32::EPSILON.sqrt() * d.cost_e.max(1.0) {
                // its own build opens or widens an energy gap in the forecast: it takes energy our spending needs
                return Then::NextOption;
            }
            // searched as far as the builder can walk and still finish it within the horizon: the value prices the
            // walk, so a far site is weighed, not hidden (rs116: from 7:46 `nosite=armfmkr,armmakr,armsolar,armtide,
            // armwin` with room=1470 energy and pM=7.15 - the old reach, the walk a build takes, held no free spot)
            let t_site = crate::brain::econ::TimeOnDrop::new(self, "conv.site");
            let Some(pos) = self.site(
                g,
                opt,
                self.home,
                b.build_distance
                    .max(b.speed * (h - tb).max(0.0)),
            ) else {
                // no buildable site within that walk: no job
                return Then::NextOption;
            };
            drop(t_site);
            let t_tt = crate::brain::econ::TimeOnDrop::new(self, "conv.tt");
            let tt = self.travel_secs(g, b, o.pos, pos);
            drop(t_tt);
            let left = (h - tt - tb).max(0.0);
            let have: f32 = self
                .world
                .own
                .values()
                .filter_map(|q| self.def(q.def))
                .filter_map(|qd| {
                    qd.param("energyconv_capacity")
                        .and_then(|s| s.parse::<f32>().ok())
                })
                .sum();
            // what it turns into metal is the energy the forecast throws away once it stands: the forecast plays the
            // labs between their orders, the builders' planned jobs, the upkeep, the store and the converters we have.
            // Read off this moment's flows (income less what is drawn, the store's room), a Bot Lab between two orders
            // left its 83 e/s out: `over=52.3 asked=40.8` with the lab at 83 of a 93.5 income, an Energy Converter at
            // 1:14 drained the store from 1009 to 4 in 33 s and the extractors lost their upkeep (sim self80 f=2221-4200:
            // metal income 5.4 at 3:00, same-map winners 13.5)
            // - over the time the jobs under way run (`Eco::run_now`): past them the forecast holds only the builders'
            // planned jobs, then none, and throws away all it makes. Averaged to the horizon the converter read
            // `over=30.0` at 1:14, and to the planned jobs' end `over=18.5`, with the forecast's store at 0 in 30 s
            // (sim self81/84 f=2221-2250: `in30 e=0 missE=31.5`); over the jobs under way, `over=0.0` (self82)
            // and only the metal the store keeps is worth anything: what the forecast already throws away (`Eco::spill_m`,
            // the store full) a new converter only adds to. Valued at its whole make, 62 Energy Converters were built
            // 15:00-30:00 with the metal store full (self47 f=40000s `room=4 convert:armmakr v=59 have=980`)
            let v = m * eco.p_m * left - eco.cost(d) - waits;
            let face = m * left - d.value(ev) - waits;
            out.push(Pick { def: opt, pos, value: v, face, busy: tt + tb, what: "convert", note: format!("[over={over:.1} spill={spill:.1} have={have:.0} cap={cap:.0} m={m:.2} cost={:.0}m/{:.0}e tb={tb:.0}]", d.cost_m, d.cost_e), from: 0.0, pair: None, risk: 0.0, fight: None });
            return Then::NextOption;
        }
        Then::NextKind
    }
}
