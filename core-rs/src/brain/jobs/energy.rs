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
                    let tb = self.crew_secs(g, eco, bid, self.home, d, er * floor).0;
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
                    // as far as the builder walks in the time the build with that help leaves. Taken from the build by the builder alone,
                    // an Advanced Fusion Reactor (313,000 work, 1,740 s for one Advanced Construction Bot) had no time to walk and was
                    // sought only within the builder's reach of the start, long full: 442 times `nosite` in v1a256, none built in 87 minutes
                    (self.home, b.build_distance + (d.xsize.max(d.zsize) * 8) as f32 + b.speed * walk)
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
            // - or the ground of smaller generators of ours, reclaimed for it (`over_old`)
            let old = if water.is_some() { None } else { self.over_old(g, opt).filter(|x| x.0.d2(&at) <= radius) };
            let sites: Vec<_> = found.map(|p| (p, Vec::new())).into_iter().chain(old).collect();
            if sites.is_empty() {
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
            }
            self.site_miss.borrow_mut().remove(&opt);
            let picks = sites.into_iter().map(|(pos, olds)| {
            let tt = self.travel_secs(g, b, o.pos, pos);
            // what stands there is reclaimed first: its metal comes back, its energy has to be made again (`given_up`)
            let (lost, back, work) = olds.iter().filter_map(|u| self.def(self.world.own.get(u)?.def)).fold((0.0, 0.0, 0.0), |s, q| {
                (s.0 + energy_rate(q, g), s.1 + q.cost_m, s.2 + q.build_time)
            });
            let (tb, crew, waits) = self.crew_secs(g, eco, bid, pos, d, er * floor);
            let clear = work / b.reclaim_speed.max(f32::EPSILON);
            let again = lost / er;
            let price = |tb: f32| {
            // energy lets our spending run only for the part of the shortage still open (the demand less the income,
            // what is being built and the stock spread over the time left); beyond it, it is worth what a converter
            // makes of it
            let left = (h - tt - tb).max(0.0);
            // What is missing is what the forecast says will be, second by second (`Eco::gap_e`), and nothing beside it. The
            // metal left waiting on energy and the jobs turned away for it were each counted on top: one is turned away
            // nearly always, so every one of 105 Solars weighed in v1a215 and v1a216 replayed read as needed at once
            let short = eco.e_gap_mean(tt + tb, left);
            // each second the lesser of its rate and the gap then: the mean gap capped once read a Solar useful for its
            // whole life over 300 s of spilling (sim seed_od29_2 f=4939)
            let useful = eco.e_gap_covered(tt + tb, left, er);
            // the energy that fills the gap at the price of a second energy binds (`Eco::p_e_bind`): `short` holds its
            // share of the time already (sim shot5 f=32601: a Solar `v=-216` at `pE=0.017`, `short=79.8`, the stall at 18:28)
            // (the frame's risk where it stands and the commander's are priced below, for every job alike)
            let v = (useful * eco.p_e_bind + (er - useful) * floor) * left - eco.cost(d) - waits + given_up(back * eco.p_m, again * eco.cost(d), lost * eco.p_e.max(floor), tb);
            // at face: the metal it lets be spent, one for one
            let ratio = if eco.dem_e > 0.0 {
                eco.dem_m / eco.dem_e
            } else {
                0.0
            };
            let face = (useful * ratio.max(floor) + (er - useful) * floor) * left
                - d.value(ev) - waits + given_up(back, again * d.value(ev), lost * ratio.max(floor), tb);
            (v, face, short, left)
            };
            // as slow as the energy pays it, with the running work worth less giving way; not paid even so, it waits for a job before it
            // that pays for it, and leads no order (`e_late`)
            let paid = self.e_frame(g, bid, b, d, (tt + clear, tb), self.per_metal(d, price(tb + clear).1), false);
            let tb = paid.map_or(tb, |x| x.0) + clear;
            let (v, face, short, left) = price(tb);
            // when it has to stand: when the energy runs short
            let from = due(&eco.gap_e, er, tt + tb, self.plans.len());
            (v / (tt + tb * (1.0 + again)).max(f32::EPSILON), paid.err(), Pick {
                def: opt,
                pos,
                value: v,
                face,
                busy: tt + tb,
                what: "energy",
                note: format!("[er={er:.1} short={short:.1} pE={:.3} bind={:.3} floor={floor:.3} over={over:.0} due={from:.0} left={left:.0} tt={tt:.0} tb={tb:.0} crew={crew:.0}/{waits:.0} cost={:.0} olds={} back={back:.0} lost={lost:.0}]", eco.p_e, eco.p_e_bind, eco.cost(d), olds.len()),
                from,
                pair: None, risk: 0.0, fight: None,
            })
            });
            // the free ground or the old generators', whichever is worth more a second of the builder's time, the time to make the old
            // ones' energy again counted: without it a Solar Collector took a Wind Turbine's ground at 1:59 to save a few steps
            // (v1a256 replayed, team 2)
            if let Some((_, late, pick)) = picks.max_by(|a, b| a.0.total_cmp(&b.0)) {
                if let Some((t, short)) = late {
                    self.e_late.borrow_mut().push((bid, opt));
                    self.kind_why.borrow_mut().insert(opt, format!("ewait[{t}s:{short:.0}]"));
                }
                out.push(pick);
            }
            // an energy building is weighed by this kind alone: priced (whatever its sign), the option is done with
            return Then::NextOption;
        }
        Then::NextKind
    }
}

/// What reclaiming old generators changes in a new one's price: the metal they give back (`back`, priced) less what their energy costs to
/// make `again` in the new kind, and the energy they no longer make (`lost` a second, priced) for the `secs` until the new one stands
pub(crate) fn given_up(back: f32, again: f32, lost: f32, secs: f32) -> f32 {
    back - again - lost * secs
}

#[cfg(test)]
mod old_tests {
    use super::given_up;

    /// A Solar Collector (155 metal, 20 energy) under an Advanced Fusion Reactor (9,700 for 3,000) costs little to make again and gives its
    /// metal back. The opposites: a Wind Turbine (40 for 8) under a Solar costs more to make again than it gives, and while energy is
    /// short the Solar is worth more standing
    #[test]
    fn old_energy_is_given_up_only_for_what_makes_it_cheaper() {
        assert!(given_up(155.0, 20.0 / 3000.0 * 9700.0, 20.0 * 0.004, 500.0) > 0.0);
        assert!(given_up(40.0, 8.0 / 20.0 * 155.0, 8.0 * 0.004, 20.0) < 0.0);
        assert!(given_up(155.0, 20.0 / 3000.0 * 9700.0, 20.0 * 0.286, 500.0) < 0.0);
        assert_eq!(given_up(0.0, 0.0, 0.0, 500.0), 0.0);
    }
}

/// The second from now by which a producer of `er` energy, `busy` seconds from standing, has to stand: when the forecast's
/// `gap` begins, sooner by the time our `builders` take for the others that gap needs beside it. Standing earlier it
/// brings nothing (as a tower before a raid can come, `Pick::from`). Taken as needed at once whenever the gap began, v1a216
/// T2 at 3:31, 1,368 of 1,400 energy in store and three extractors, put a Solar before its next extractor, and one more at
/// 4:31; our four held full energy stores and 12 to 75 metal at 5:00
fn due(gap: &[f32], er: f32, busy: f32, builders: usize) -> f32 {
    let Some(s) = gap.iter().position(|&x| x > 0.0) else { return 0.0 };
    let missing = gap[s..].iter().sum::<f32>() / (gap.len() - s) as f32;
    let others = (missing / er.max(f32::EPSILON) - 1.0).max(0.0) / builders.max(1) as f32;
    (s as f32 - others * busy).max(0.0)
}

#[cfg(test)]
mod due_tests {
    use super::due;

    /// A gap of one Solar's 20 energy from 200 s on: it has to stand by then, not now. The opposites: a gap that has begun is due
    /// at once, and one that takes ten Solars of 30 s is begun well before by one builder, later by five
    #[test]
    fn a_producer_is_due_when_the_energy_runs_short() {
        let from = |s: usize, x: f32| -> Vec<f32> { (0..600).map(|i| if i < s { 0.0 } else { x }).collect() };
        assert_eq!(due(&from(200, 20.0), 20.0, 30.0, 1), 200.0);
        assert_eq!(due(&from(0, 20.0), 20.0, 30.0, 1), 0.0);
        assert_eq!(due(&from(200, 200.0), 20.0, 30.0, 1), 0.0);
        assert!((due(&from(200, 200.0), 20.0, 30.0, 5) - 146.0).abs() < 0.1);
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
