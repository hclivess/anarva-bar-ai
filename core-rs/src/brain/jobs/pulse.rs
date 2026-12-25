//! The builder's pulse jobs: kind `pulse` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.
//!
//! A building whose weapon is fired by hand from a stockpile and blasts what the game marks killable by it (the Juno:
//! `eyes::pulse_weapon`). No other kind weighs it: its gun is fired by hand, so it is not armed (`Def::is_armed`) and
//! no tower, and it carries a weapon, so it is no radar (v1a52: BARb stood up to 14 Radar Towers from 3:45 and 4
//! jammers from 19:40; no Juno was ever weighed).

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick};
use crate::brain::eyes::pulse_weapon;
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::Game;

impl Brain {
    /// A pulse is worth the blasts it fires over what is left of the horizon once it stands and its first stock is
    /// ready: the best blasts at what we know of theirs, one per stock time, each worth more than its shot
    /// (`pulse_aims`), less its cost and their shots' metal and energy. One we have, or one another builder is on its way to,
    /// takes those blasts first: this one is worth only the blasts beyond them.
    pub(crate) fn job_pulse(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { bid, o, b, h, .. } = *cx;
        let Some(w) = pulse_weapon(d) else { return Then::NextKind };
        if d.mobile || w.reload <= 0.0 {
            // not a standing pulse that fires on a stock time: another kind weighs this option
            return Then::NextKind;
        }
        let have = self.world.own.values().filter(|q| q.def == opt).count()
            + self.claims.iter().filter(|c| c.0 == opt && c.2 != bid).count();
        // a shot's price, its metal with its energy (the Juno's 200 metal was left out, more than its energy is worth)
        let e_shot = w.cost_m * eco.p_m + w.cost_e * eco.p_e.min(eco.e_make);
        let floor = w.cost_m + w.cost_e / self.defs.e_per_m.max(f32::EPSILON);
        // the most it could be worth (every stock the horizon holds, none of it spent walking or building) before a site
        // is searched: with nothing of theirs worth a blast it is weighed at its cost, and no site is looked for (gate
        // perf 2026-12-10: the site searched for every Juno weighed, 137 plan evaluations at 1:00, the 34 ms frame)
        let most = (h / w.reload).floor() as usize + 1;
        let top: f32 = self.pulse_aims(g, w.aoe, most * (have + 1), floor, h).iter().skip(most * have).map(|a| a.1).sum::<f32>()
            * eco.p_m;
        if top <= eco.cost(d) {
            // the best blast there is, under the floor or not, and what of theirs it holds: what the value rests on, logged
            let best = self.pulse_aims(g, w.aoe, 1, f32::NEG_INFINITY, h).first().copied();
            cx.out.push(Pick {
                def: opt,
                pos: o.pos,
                value: top - eco.cost(d),
                face: top - eco.cost(d),
                busy: 0.0,
                what: "pulse",
                note: format!(
                    "[no aim worth its cost: most={top:.0} have={have} r={:.0} stock={:.0} floor={floor:.0} best={}]",
                    w.aoe,
                    w.reload,
                    best.map_or("-".into(), |(p, v)| format!("{v:.0}@{:.0},{:.0}", p.x, p.z))
                ),
                from: 0.0,
                pair: None, risk: 0.0, fight: None,
            });
            // even at its most it does not pay its cost: logged at that value where the builder stands, no site sought
            return Then::NextOption;
        }
        let Some(pos) = self.site(g, opt, o.pos, b.build_distance) else {
            // no buildable site within the builder's build distance: no job
            return Then::NextOption;
        };
        let tt = self.travel_secs(g, b, o.pos, pos);
        let tb = self.build_secs(eco, b.build_speed, d);
        let left = (h - tt - tb - w.reload).max(0.0);
        let shots = if left > 0.0 { (left / w.reload).floor() as usize + 1 } else { 0 };
        let aims = self.pulse_aims(g, w.aoe, shots * (have + 1), floor, h);
        let mine: Vec<f32> = aims.iter().skip(shots * have).map(|a| a.1).collect();
        let worth: f32 = mine.iter().sum::<f32>() * eco.p_m;
        let (v, face) = eco.valued(|e| mine.iter().sum::<f32>() * e.p_m - mine.len() as f32 * e_shot - e.cost(d));
        cx.out.push(Pick {
            def: opt,
            pos,
            value: v,
            face,
            busy: tt + tb,
            what: "pulse",
            note: format!(
                "[shots={}/{shots} have={have} worth={worth:.0} eShot={e_shot:.0} r={:.0} stock={:.0} left={left:.0}]",
                mine.len(),
                w.aoe,
                w.reload
            ),
            from: 0.0,
            pair: None, risk: 0.0, fight: None,
        });
        Then::NextOption
    }
}
