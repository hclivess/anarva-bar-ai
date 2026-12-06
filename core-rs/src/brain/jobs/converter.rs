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
            // searched as far as the builder can walk and still finish it within the horizon: the value prices the
            // walk, so a far site is weighed, not hidden (rs116: from 7:46 `nosite=armfmkr,armmakr,armsolar,armtide,
            // armwin` with room=1470 energy and pM=7.15 - the old reach, the walk a build takes, held no free spot)
            let Some(pos) = self.site(
                g,
                opt,
                self.home,
                b.build_distance
                    .max(b.speed * (h - self.build_secs(eco, b.build_speed, d)).max(0.0)),
            ) else {
                return Then::NextOption;
            };
            let tt = self.travel_secs(g, b, o.pos, pos);
            let tb = self.build_secs(eco, b.build_speed, d);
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
            let room = (eco.e_sto - eco.e_cur).max(0.0) / left.max(f32::EPSILON);
            // what is drawn is what the engine spends now, the converters we have among it: the jobs' full demand
            // runs only as far as metal lets it (rs070: over=0.0 against dem_e while energy WASTE 109-119/s with
            // metal stalled 11-13 min)
            // and what the jobs ask for counts even where the engine could not give it: short of energy, what is drawn
            // falls below the income's worth of asks (rs071: over=87.9 at f=18780 with energy STALL at 10 min; 3 of 4
            // converters built in stall minutes)
            // and what the jobs will draw as far as metal lets them, the metal stock spread over the time left among
            // it: what is drawn this moment misses a builder between orders (rs079: over=6.9 at 52 s with the
            // commander between jobs, dem_e=84.8 against 1000 metal in store; energy stalled at 1:00)
            let m_run = if eco.dem_m > 0.0 {
                ((eco.m_inc + eco.m_cur / left.max(f32::EPSILON)) / eco.dem_m).min(1.0)
            } else {
                1.0
            };
            let asked = (eco.dem_e - eco.e_upkeep) * m_run + eco.e_upkeep;
            // and what the engine pulls is drawn only as far as metal lets the jobs run: in a metal stall each job
            // takes the measured share of its asks the metal covers (metal use over pull), and the energy with it
            // (rs193 f=4050: income 164, use 41.8, pull 192 with metal use 4.0 of pull 17.8 - `over=0.0` while the
            // store sat full 1350/1350 from 2:15 and the lab waited on metal to 3:02; the converter read v=-97)
            let m_share = if g.pull(g.res_m) > 0.0 {
                (g.usage(g.res_m) / g.pull(g.res_m)).min(1.0)
            } else {
                1.0
            };
            let pulled = eco.e_upkeep + (g.pull(g.res_e) - eco.e_upkeep).max(0.0) * m_share;
            let over = (eco.e_inc - g.usage(g.res_e).max(pulled).max(asked) - room).max(0.0);
            // and only the metal the store keeps is worth anything: what the forecast already throws away (`Eco::spill_m`,
            // the store full) a new converter only adds to. Valued at its whole make, 62 Energy Converters were built
            // 15:00-30:00 with the metal store full (self47 f=40000s `room=4 convert:armmakr v=59 have=980`)
            let spill = eco.spill_m / h.max(f32::EPSILON);
            let m = (over.min(cap) * eff - spill).max(0.0);
            let v = m * eco.p_m * left - eco.cost(d);
            let face = m * left - d.value(ev);
            out.push(Pick { def: opt, pos, value: v, face, busy: tt + tb, what: "convert", note: format!("[over={over:.1} spill={spill:.1} asked={asked:.1} pulled={pulled:.1} m_share={m_share:.2} m_run={m_run:.2} have={have:.0} cap={cap:.0} m={m:.2}]"), from: 0.0 });
            return Then::NextOption;
        }
        Then::NextKind
    }
}
