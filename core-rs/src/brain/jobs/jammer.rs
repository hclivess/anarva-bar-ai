//! The builder's jammer jobs: kind `jammer` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.
//!
//! Owner, 2026-12-10: "you never build or place jammers ... including units". A jammer hides what stands in its circle
//! from their radar, so what their radar alone aimed at (`World::aimed_hits`: the shooter beyond its own sight of ours,
//! no unit of theirs seeing ours) they can no longer hit there. v1a52 (the deep capture): 73 of our losses, 13,349
//! metal, to Diplomats, Goliaths and Banishers firing past their sight from 23:34, and no job weighed a jammer: no line
//! of the game priced one.

use crate::brain::{Brain, FPS};
use crate::brain::econ::{Eco, Pick};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};
use crate::world::Job;

impl Brain {
    /// A jammer building where their radar aimed at ours: the metal their radar-aimed shots took within its circle, at
    /// the rate measured this game, over what is left of the horizon once it stands. Hits already inside a jammer of ours
    /// (standing, a frame, or another builder's job) are not counted again.
    pub(crate) fn job_jammer(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, .. } = *cx;
        // a jammer: jams more than one radar cell (under it, nothing: `unit_jammed_fix.lua`), stands, has no gun
        if d.mobile || d.jammer < self.defs.radar_cell || d.is_armed() || d.factory || d.builder {
            return Then::NextKind;
        }
        // the hits are read over the horizon: older ones go as new ones come (`World::aimed_keep`)
        self.world.aimed_keep.set(self.world.aimed_keep.get().max((h * FPS) as i32));
        // (the one asked about, a frame under a new foe or the place walked to, is not one that already covers, and is
        // weighed where it is: as the radar's, jobs/radar.rs)
        let asked = self.frame_up.get().filter(|f| f.0 == opt).map(|f| f.1);
        let jams: Vec<(Vec3, f32)> = self
            .world
            .own
            .values()
            .filter(|r| r.done || asked.is_none_or(|p| p.d2(&r.pos) >= f32::EPSILON))
            .filter_map(|r| self.def(r.def).filter(|rd| !rd.mobile && rd.jammer >= self.defs.radar_cell).map(|rd| (r.pos, rd.jammer)))
            .chain(self.world.own.values().filter(|w| w.id != o.id).filter_map(|w| match w.job {
                Job::Build { def, pos } => self.def(def).filter(|rd| rd.jammer >= self.defs.radar_cell).map(|rd| (pos, rd.jammer)),
                _ => None,
            }))
            .collect();
        let hits: Vec<(Vec3, f32)> = self
            .world
            .aimed_hits
            .iter()
            .filter(|h| !jams.iter().any(|j| h.0.d2(&j.0) <= j.1))
            .map(|h| (h.0, h.2))
            .collect();
        if hits.is_empty() {
            // no radar-aimed hit outside a jammer of ours: nothing for one to hide, no job
            return Then::NextOption;
        }
        // where: by the building of ours with the most of those hits in its circle
        let Some((_, at)) = self
            .world
            .own
            .values()
            .filter(|a| a.done && self.def(a.def).is_some_and(|ad| !ad.mobile))
            .map(|a| (hits.iter().filter(|h| h.0.d2(&a.pos) <= d.jammer).map(|h| h.1).sum::<f32>(), a.pos))
            .filter(|x| x.0 > 0.0)
            .max_by(|x, y| x.0.total_cmp(&y.0).then(x.1.x.total_cmp(&y.1.x)))
        else {
            // no building of ours has any of those hits within the jammer's circle: nothing it would cover
            return Then::NextOption;
        };
        let Some(pos) = asked.or_else(|| self.site(g, opt, at, d.jammer / 2.0)) else {
            // no buildable site within half its circle of that building: no job
            return Then::NextOption;
        };
        // counted from where it will stand
        let lost: f32 = hits.iter().filter(|x| x.0.d2(&pos) <= d.jammer).map(|x| x.1).sum();
        // over the time they were gathered in: the game so far, or the window kept
        let secs = (g.frame.min(self.world.aimed_keep.get()).max(1) as f32 / FPS).max(1.0 / FPS);
        let tt = self.travel_secs(g, b, o.pos, pos);
        let tb = self.build_secs(eco, b.build_speed, d);
        let left = (h - tt - tb).max(0.0);
        // what it saves is metal of ours, priced as our metal is, like its cost (as the radar's), less the energy it draws
        // as long as it stands (`Eco::upkeep`)
        let (v, face) = eco.valued(|e| lost / secs * left * e.p_m - e.cost(d) - e.upkeep(d, left));
        cx.out.push(Pick {
            def: opt,
            pos,
            value: v,
            face,
            busy: tt + tb,
            what: "jammer",
            note: format!("[aimed={lost:.0} secs={secs:.0} left={left:.0} jams={}]", jams.len()),
            from: 0.0,
            pair: None, risk: 0.0, fight: None,
        });
        Then::NextOption
    }
}
