//! The builder's energy jobs: kind `energy` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick, energy_rate};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::Game;

impl Brain {
    /// An energy building: the energy it brings against what our spending will draw
    pub(crate) fn job_energy(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { bid, o, b, h, ev, .. } = *cx;
        let out = &mut cx.out;
        let er = energy_rate(d, g);
        if er > 0.0 && d.weapons.is_empty() && !d.factory {
            // on land round our start; a tidal generator where it can stand, the nearest such water to the builder
            let water = self.tide_sites.iter().find(|t| t.0 == opt).map(|t| &t.1);
            let (at, radius) = match water {
                // the nearest stand still free: the nearest one is taken by our first generator, and searched round
                // it within one footprint the next found no site (rs219, rs220: one Tidal each all game, `nosite=armtide` in the picks after it)
                Some(pts) => match pts
                    .iter()
                    .filter(|p| g.can_build_at(opt, **p, 0))
                    .min_by(|a, b| a.d2(&o.pos).total_cmp(&b.d2(&o.pos)))
                {
                    Some(&p) => (p, (d.xsize.max(d.zsize) * 8) as f32),
                    None => {
                        // which step refused the pond, logged: the commander found no Tidal site at 0:00-0:17 while the
                        // Hooked winners' commanders built there at 0:27-1:12 (rs244 `nosite=armtide` at f=0 and f=510
                        // with `[ANV-TIDE] armtide can stand at 4 points`)
                        g.log(&format!(
                            "[ANV-TIDE] f={} u={bid} {} no stand of {} buildable now",
                            g.frame,
                            d.name,
                            pts.len()
                        ));
                        self.site_miss.borrow_mut().insert(opt);
                        return Then::NextOption;
                    }
                },
                None => (
                    self.home,
                    b.build_distance
                        .max(b.speed * (h - self.build_secs(eco, b.build_speed, d)).max(0.0)),
                ),
            };
            // a stand in the water is the site: the engine took the whole footprint there (`can_build_at` above). Its
            // search round it kept the gap our labs' units need to pass between buildings, and next to our first
            // Tidal it found none in the pond all game (rs259 f=2550, rs261: `stand (1544,1064) buildable, the
            // engine's site search r=48 found none`, one Tidal each). No lane of ours runs through the pond (lanes
            // are our labs' doors, on land), and the Hooked winner on our start packed two Tidals there with its
            // commander at 0:54 and 1:20 (1415ee, TM_SlickLikeVik)
            let found = if water.is_some() {
                Some(at)
            } else {
                self.site(g, opt, at, radius)
            };
            let Some(pos) = found else {
                if water.is_some() {
                    g.log(&format!(
                        "[ANV-TIDE] f={} u={bid} {} stand ({:.0},{:.0}) buildable, the engine's site search r={radius:.0} found none",
                        g.frame, d.name, at.x, at.z
                    ));
                }
                return Then::NextOption;
            };
            let tt = self.travel_secs(g, b, o.pos, pos);
            let tb = self.build_secs(eco, b.build_speed, d);
            // energy lets our spending run only for the part of the shortage still open (the demand less the income,
            // what is being built and the stock spread over the time left); beyond it, it is worth what a converter
            // makes of it
            let left = (h - tt - tb).max(0.0);
            let short = eco.e_short(tt + tb, left);
            let useful = er.min(short);
            // (the frame's risk where it stands and the commander's are priced below, for every job alike)
            let v = (useful * eco.p_e + (er - useful) * eco.e_floor) * left - d.value(ev);
            // at face: the metal it lets be spent, one for one
            let ratio = if eco.dem_e > 0.0 {
                eco.dem_m / eco.dem_e
            } else {
                0.0
            };
            let face = (useful * ratio.max(eco.e_floor) + (er - useful) * eco.e_floor) * left
                - d.value(ev);
            out.push(Pick {
                def: opt,
                pos,
                value: v,
                face,
                busy: tt + tb,
                what: "energy",
                note: format!("[er={er:.1} short={short:.1}]"),
                from: 0.0,
            });
            return Then::NextOption;
        }
        Then::NextKind
    }
}
