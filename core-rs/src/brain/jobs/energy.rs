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
            // (a frame of ours priced where it stands needs no free stand: `site` answers with its ground)
            // energy past what is spent is metal only where a converter takes it, and those to come take first what is thrown
            // away already (`over`, as `job_conv` reads it). Priced at the converters' rate whatever overflowed, a Fusion
            // Reactor was worth 2,455-4,728 with every store full: 70 of them, 234,500 metal, 40:00-55:00 of v1a210, beside
            // 67,500 for Titans, some 6 million energy thrown away by then (owner: "1200 metal per second and you cant even
            // manage to spam titans")
            let over = crate::brain::econ::mean(&eco.e_thrown, 0.0, eco.run_now);
            let floor = spare_price(er, over, eco.e_floor);
            let framed = self.frame_up.get().is_some_and(|f| f.0 == opt);
            let water = self.tide_sites.iter().find(|t| t.0 == opt && !framed).map(|t| &t.1);
            let (at, radius) = match water {
                // the nearest stand still free: the nearest one is taken by our first generator, and searched round
                // it within one footprint the next found no site (rs219, rs220: one Tidal each all game, `nosite=armtide` in the picks after it)
                // - and one that shuts no ground in (`water_stand`): our hovercraft and amphibious units go through the water
                Some(pts) => match self.water_stand(g, opt, pts, o.pos) {
                    Some(p) => (p, (d.xsize.max(d.zsize) * 8) as f32),
                    // stands not read yet: no answer, the pick goes on when they are
                    None if self.budget.cut() => return Then::NextOption,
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
                        // no stand in the water can take it now: marked a site miss, no job
                        return Then::NextOption;
                    }
                },
                None => {
                    // as far as a site can still pay: its value (`v` below) earns at most `er` at the dearer of energy's
                    // two prices for the time left after the walk and the build, and so does its value at face; a site
                    // past the walk where neither covers its cost is dropped at the pick whatever it is (`jobs_of`), and
                    // was searched for nothing. The horizon's whole walk (8,051) walked the void between Comet Catcher's
                    // asteroids ring by ring for an Advanced Solar that paid nowhere at pE 0.017: 3,690 squares asked of the
                    // engine, 20.6 ms of a 37 ms frame (v1a04 replayed, f=34201)
                    // built with every spare builder's help and the turrets' at home, as `job_lab` weighs a lab: at the
                    // builder's own pace a Fusion took longer than the horizon and was never weighed (sim fixA 17:00-40:00:
                    // `energy and metal short: armfus,...` with 23 Advanced Constructors, 27 turrets, 0 Fusions, 67 Solars)
                    let tb = self.build_secs(eco, b.build_speed + self.spare_bp(bid, self.home, d), d);
                    let ratio = if eco.dem_e > 0.0 { eco.dem_m / eco.dem_e } else { 0.0 };
                    let need = |cost: f32, price: f32| if er * price > 0.0 { cost / (er * price) } else { f32::INFINITY };
                    let left = need(eco.cost(d), eco.p_e.max(floor)).min(need(d.value(ev), ratio.max(floor)));
                    let walk = h - tb - left;
                    if !(walk >= 0.0) {
                        // no time left to walk: even built here it would not pay its cost within the horizon, so no
                        // site is searched. Said in the builder's `no job of` line: a Solar read `unpriced` there while
                        // every other option waited on energy, and the builder stood idle (sim gi2 f=10231, the idle stop
                        // at 2:52)
                        self.kind_why.borrow_mut().insert(opt, format!("pays_late[build={tb:.0} pay={left:.0} h={h:.0}]"));
                        return Then::NextOption;
                    }
                    // the help stands at home, so the search reaches only as far as the builder pays walking alone: at the
                    // helpers' pace the radius grew and the engine's site search with its square (v1a04 replayed, 13:00:
                    // one search 36 ms, 27 of them the energy kind's). A build that pays only with help is sought at home,
                    // within the builder's reach and its own footprint
                    let alone = (h - self.build_secs(eco, b.build_speed, d) - left).max(0.0);
                    (self.home, b.build_distance + (d.xsize.max(d.zsize) * 8) as f32 + b.speed * alone)
                }
            };
            // a stand in the water is the site: the engine took the whole footprint there and it walls nothing in (`water_stand`). Its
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
                // no buildable site near the stand: no job, said in `no job of` with the search's centre and reach (sim gi2
                // f=10231: `armsolar:unpriced` after its site at (824,2200) was called out of reach)
                self.kind_why.borrow_mut().insert(opt, format!("nosite[at={:.0},{:.0} r={radius:.0}]", at.x, at.z));
                return Then::NextOption;
            };
            let tt = self.travel_secs(g, b, o.pos, pos);
            let tb = self.build_secs(eco, b.build_speed + self.spare_bp(bid, pos, d), d);
            // energy lets our spending run only for the part of the shortage still open (the demand less the income,
            // what is being built and the stock spread over the time left); beyond it, it is worth what a converter
            // makes of it
            let left = (h - tt - tb).max(0.0);
            // - and the energy the metal the forecast's jobs leave unspent (`Eco::unspent_m`) would draw to be spent, at
            // the side's own draw of energy to metal: a job that would empty the energy store waits (`[ANV-EWAIT]`) and is
            // then in no forecast, so its draw read as no shortage and the Solar that would let it begin as worth nothing.
            // The Construction Turret waited on energy from 1:39 (`armnanotc@25s:5`) while every Solar read `short=2.0`
            // `v=54`; no producer was built 4:00-6:00, the store reached 1,900 and 733 metal was thrown away at 6:00 on 34
            // metal a second against the same-map winners' 23 (sim ln10 f=8343; the 3 winners 129-251 in store at 5:00)
            // Only the share of that metal that waits for energy (`Eco::held`, 0 where the forecast's spare energy and the
            // producers under way carry it): read whole, the unspent metal of the forecast's tail read as energy owed at the
            // side's mix with the store full and spilling, `short=512.4 spend_e=512.4` on an Advanced Solar at
            // `m=4/9675 e=13824/18750`, and 220 Solars and Advanced Solars were built 16:40-36:00 with metal at 0 and the
            // energy store 25,100 of 25,400 at 31:00 (gate sim, 2026-12-16, f=50060; shot24 the same, 72k thrown away)
            let spend_e = if eco.dem_m > 0.0 {
                eco.unspent_m.max(0.0) * eco.held * eco.dem_e / eco.dem_m
            } else {
                0.0
            };
            let short = eco.e_gap_mean(tt + tb, left).max(spend_e);
            // each second the lesser of its rate and the gap then (`Eco::e_gap_covered`; the mean gap capped once read a
            // Solar whole-life useful over 300 s of spilling, sim seed_od29_2 f=4939), or the energy the unspent metal owes
            let useful = eco.e_gap_covered(tt + tb, left, er).max(er.min(spend_e));
            // the energy that fills the gap at the price of a second energy binds (`Eco::p_e_bind`): `short` holds its
            // share of the time already (sim shot5 f=32601: a Solar `v=-216` at `pE=0.017`, `short=79.8`, the stall at 18:28)
            // (the frame's risk where it stands and the commander's are priced below, for every job alike)
            let v = (useful * eco.p_e_bind + (er - useful) * floor) * left - eco.cost(d);
            // at face: the metal it lets be spent, one for one
            let ratio = if eco.dem_e > 0.0 {
                eco.dem_m / eco.dem_e
            } else {
                0.0
            };
            let face = (useful * ratio.max(floor) + (er - useful) * floor) * left
                - d.value(ev);
            out.push(Pick {
                def: opt,
                pos,
                value: v,
                face,
                busy: tt + tb,
                what: "energy",
                note: format!("[er={er:.1} short={short:.1} spend_e={spend_e:.1} pE={:.3} bind={:.3} floor={floor:.3} over={over:.0} left={left:.0} tt={tt:.0} tb={tb:.0} cost={:.0}]", eco.p_e, eco.p_e_bind, eco.cost(d)),
                from: 0.0,
                pair: None, risk: 0.0, fight: None,
            });
            // an energy building is weighed by this kind alone: priced (whatever its sign), the option is done with
            return Then::NextOption;
        }
        Then::NextKind
    }
}

/// What each energy a second of a producer of `er` is worth past what is spent, where `over` a second is thrown away already
/// and converted energy is worth `floor`: the converters to come take the overflow first, so only what it makes beyond that
fn spare_price(er: f32, over: f32, floor: f32) -> f32 {
    floor * ((er - over.max(0.0)).max(0.0) / er.max(f32::EPSILON))
}

#[cfg(test)]
mod spare_tests {
    use super::spare_price;

    /// A Fusion Reactor among 1,627 energy a second thrown away makes nothing (v1a210 T3 at 43:00). With nothing thrown away
    /// it is still worth what converters make of it, and what overflows a little takes a little off
    #[test]
    fn energy_beside_an_overflow_is_worth_nothing() {
        assert_eq!(spare_price(750.0, 1627.0, 0.017), 0.0);
        assert_eq!(spare_price(750.0, 0.0, 0.017), 0.017);
        assert!((spare_price(20.0, 2.0, 0.017) - 0.0153).abs() < 1e-6);
    }
}
