//! The builder's storage jobs: kind `store` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::Game;

impl Brain {
    /// A storage: the metal and energy the forecast throws away with the store full, kept instead, up to what it holds.
    /// No kind weighed one, so a full store could only be answered by spending: 525 metal thrown at 21:00 (sim yn0),
    /// 235 at 12:00 (yn1), 164 at 11:00 (yn4), the `spill` stop in four games of five (owner, 2026-12-16: "you could
    /// have built storage too")
    pub(crate) fn job_store(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, ev, .. } = *cx;
        // a building whose one use is its store: not a producer, extractor, lab, builder, converter or weapon (each of
        // those is weighed by its own kind)
        let only_store = (d.storage_m > 0.0 || d.storage_e > 0.0)
            && !d.mobile
            && !d.builder
            && !d.factory
            && !d.is_armed()
            && !d.is_mex()
            && d.param("energyconv_capacity").is_none()
            && crate::brain::econ::energy_rate(d, g) <= 0.0;
        if !only_store {
            // another kind weighs it
            return Then::NextKind;
        }
        // what it keeps is thrown away only while the builders' plans run (`spill_m_plan` over `run_plan`): past them the
        // forecast holds every builder idle and throws away all it makes, the blind tail no storage answers. Read before
        // any site, so a store that keeps nothing is not sought one
        let tb = self.build_secs(eco, b.build_speed, d);
        let run = eco.run_plan.max(f32::EPSILON);
        if eco.spill_m_plan <= 0.0 && eco.e_thrown.iter().take(run.ceil() as usize).sum::<f32>() <= 0.0 {
            return Then::NextOption;
        }
        let Some(pos) = self.site(g, opt, self.home, b.build_distance.max(b.speed * (h - tb).max(0.0))) else {
            // no ground for it within the walk the horizon leaves after its build
            return Then::NextOption;
        };
        let tt = self.travel_secs(g, b, o.pos, pos);
        let ready = tt + tb;
        // the metal thrown after it stands: the forecast gives the plans' run its total, spread evenly over it (no path of
        // it per second is kept), so the share of the run left once it stands
        let thrown_m = eco.spill_m_plan * ((run - ready) / run).max(0.0);
        // the energy thrown after it stands, second by second to the plans' run end (`e_thrown`)
        let thrown_e: f32 = eco.e_thrown.iter().enumerate().filter(|(t, _)| *t as f32 >= ready && (*t as f32) < run).map(|x| *x.1).sum();
        let kept_m = thrown_m.min(d.storage_m);
        let kept_e = thrown_e.min(d.storage_e);
        // each kept metal is one our labs and builders spend later, at the metal's price; energy at its worth in metal
        let v = (kept_m + kept_e / ev.max(f32::EPSILON)) * eco.p_m - eco.cost(d);
        if v <= 0.0 {
            // what it keeps is worth less than it costs
            return Then::NextOption;
        }
        let face = kept_m + kept_e / ev.max(f32::EPSILON) - d.value(ev);
        cx.out.push(Pick {
            def: opt,
            pos,
            value: v,
            face,
            busy: ready,
            what: "store",
            note: format!("[thrown={thrown_m:.0}m/{thrown_e:.0}e kept={kept_m:.0}m/{kept_e:.0}e run={run:.0} ready={ready:.0}]"),
            from: 0.0,
            pair: None,
            risk: 0.0, fight: None,
        });
        Then::NextOption
    }
}
