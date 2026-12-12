//! The builder's nano jobs: kind `nano` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};

impl Brain {
    /// A builder building (nano turret): its build power where the work is
    pub(crate) fn job_nano(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, .. } = *cx;
        let out = &mut cx.out;
        if d.builder && !d.factory && d.build_speed > 0.0 {
            // a construction turret is build power for a lab of ours in its reach: the lab makes more of the same
            // units, as a second lab would, for the turret's cost and without a lab's frame - the share of the lab's
            // draw its build power adds (rs106: 8 tier-1 labs, 4000 metal of frames, against BARb's one lab and 4
            // turrets; the option was never offered, a static builder fell through every case)
            let labs: Vec<(i32, Vec3)> = self
                .world
                .own
                .values()
                .filter(|q| {
                    q.done
                        && self
                            .def(q.def)
                            .is_some_and(|qd| qd.factory && qd.build_speed > 0.0)
                })
                .map(|q| (q.def, q.pos))
                .collect();
            // each lab valued from where it stands (the turret goes up within its build range of it), and a site searched
            // only at the best lab, then the next while none is found: searched at every lab first, a pick with five labs
            // spent 10 ms on the turret alone (v1a04 replayed, 40:00: `nano=10/1`, `lab.site`, `walls`)
            let mut cands: Vec<(f32, f32, String, i32, Vec3)> = Vec::new();
            for &(ld, lp) in &labs {
                let Some(ldef) = self.def(ld) else { continue };
                let (ldm, _) = self.lab_draw(ldef);
                let dm = ldm * d.build_speed / ldef.build_speed;
                let tt = self.travel_secs(g, b, o.pos, lp);
                if !tt.is_finite() {
                    continue;
                }
                let tb = self.build_secs(eco, b.build_speed, d);
                let left = (h - tt - tb).max(0.0);
                if left <= 0.0 {
                    continue;
                }
                // the metal it takes, as a lab's: the free flow first, then what our spending uses now, which no
                // longer makes what our labs make of it
                let owed: f32 = self
                    .world
                    .own
                    .values()
                    .filter(|q| !q.done)
                    .filter_map(|q| {
                        self.def(q.def).filter(|qd| !qd.mobile).map(|qd| {
                            qd.cost_m
                                * (1.0 - q.hp / qd.health.max(f32::EPSILON)).clamp(0.0, 1.0)
                        })
                    })
                    .sum();
                let inc = eco
                    .m_inc
                    .max(self.def(self.our_com).map(|c| c.make_m).unwrap_or(0.0));
                let free = (inc + (eco.m_cur - owed) / left - eco.spend_m)
                    .max(0.0)
                    // - and never less than what the forecast throws away (`Eco::spill_m`, the store full while the
                    // builders walk to their jobs): counted from the jobs given alone, `spend=43.6` against the
                    // engine's measured 21.6, the metal store sat full at 10, 20 and 25 minutes (self41 f=18316,
                    // `room=0`) while every lab and turret read `free=0`
                    .max(eco.spill_m / h.max(f32::EPSILON))
                    // - or what it throws away while the builders' planned jobs run (`Eco::spill_m_plan`), spread over the
                    // turret's life: no plan of ours spends it. The turret read `free=0.0 v=-531` at 4:16 with 1153 metal
                    // banked and 13400 thrown away in the forecast, the builders' 45 planned jobs counted (sim self88
                    // f=7681), and came at 5:16 with 1749 banked (same-map winners 217 at 5:00). A turret only: a new lab
                    // on it, a Vehicle Plant at 3:55 and a second Bot Lab at `v=190058` (2:31) took the builders off the
                    // extractors (8 by 5:00 against 13; sim self89)
                    .max(eco.spill_m_plan / left.max(f32::EPSILON));
                let disp = (dm - free).max(0.0).min(eco.spend_m);
                let flow = dm.min(free + disp);
                let e_ratio = if eco.dem_m > 0.0 {
                    eco.dem_e / eco.dem_m
                } else {
                    0.0
                };
                let e_free = ((eco.e_inc + eco.e_cur / left - eco.dem_e).max(0.0) + disp * e_ratio)
                    // - and never less than the energy the forecast throws away while its jobs run (`Eco::spill_e`, a total,
                    // over the lab's time left): counted from what the jobs want (`dem_e`), the lab read `eFree=0.0 made=0`
                    // with energy thrown away at 27.8/s and priced at pE=0.017 (self44 f=9781); spread as a rate over the
                    // lab's whole life it read `eFree=30.0` at f=1 with no job given and put the lab 20th (gate23)
                    .max(eco.spill_e / left);
                // with the energy it needs bought where that leaves more (Brain::fed_output, as a lab's)
                let (made, e_free, e_bought) = self.fed_output(g, eco, ldef, lp, flow, e_free, tt + tb, left);
                // what it takes leaves our spending only once the turret works (tt + tb), with the same energy: valued
                // from now, the kept units met the enemy early (force) while the turret's met it late, so the turret
                // read as a loss whatever it added (rs206 f=1785: `nano:armnanotc v=-3686 made=7566 kept=10966`;
                // f=4965 `made=4808 kept=6584`) - no Construction Turret before 16:13, as the lab bug (#139)
                let kept = if disp > 0.0 {
                    self.lab_output_value(
                        g,
                        eco,
                        ldef,
                        lp,
                        disp * left,
                        e_free.min(disp * e_ratio) * left,
                        tt + tb,
                        left,
                    )
                } else {
                    0.0
                };
                let v = made - kept - eco.cost(d) - e_bought;
                cands.push((v, tb, format!("[lab={} bp={:.0}/{:.0} dm={dm:.1} free={free:.1} disp={disp:.1} eBought={e_bought:.0} made={made:.0} kept={kept:.0} left={left:.0}]", ldef.name, d.build_speed, ldef.build_speed), ld, lp));
            }
            cands.sort_by(|a, b| b.0.total_cmp(&a.0));
            let best = cands.into_iter().find_map(|(v, tb, note, ld, lp)| {
                let ldef = self.def(ld)?;
                // the site every other building takes (`site`): off the labs' door lanes and never closing a pocket.
                // Asked of the engine alone, a turret went up flush between the Cortex lab and its Solars and an extractor
                // and shut 35 squares a commander stands on (sim self128 team 1, 1:20, cornanotc at (6600,3272))
                let pos = self.site(g, opt, lp, d.build_distance)?;
                // in reach: its build range to the lab's footprint edge
                if pos.d2(&lp) > d.build_distance + (ldef.xsize.max(ldef.zsize) * 8) as f32 / 2.0 {
                    return None;
                }
                let tt = self.travel_secs(g, b, o.pos, pos);
                tt.is_finite().then_some((v, tt + tb, pos, note))
            });
            if let Some((v, busy, pos, note)) = best {
                // a site at one lab is the turret's site: `site` marks a miss at each lab it searched, and the pick line
                // read `nosite=armnanotc` beside the turret it took at another lab (v2a03 team 1, 20-30 min: 79 picks,
                // `nosite=...armnanotc | nano:armnanotc@1144,792 v=680`)
                self.site_miss.borrow_mut().remove(&opt);
                out.push(Pick {
                    def: opt,
                    pos,
                    value: v,
                    face: v,
                    busy,
                    what: "nano",
                    note,
                    from: 0.0,
                    pair: None,
                });
            }
            // a construction turret is weighed by this kind alone: at its best lab or at none, the option is done with
            return Then::NextOption;
        }
        Then::NextKind
    }

    /// A builder's build power at a lab of ours that is producing, over `window` seconds of its time: the units it adds,
    /// from the metal and energy nothing else spends (as `job_nano`'s turret, which is the same build power at a cost).
    /// The lab `(id, value, note)` worth most. A player puts spare constructors on the lab when the store fills; the
    /// builder was sent to a lab only when no job paid, and then to the nearest unfinished building first (self59-62:
    /// the metal store full from 6:00 to the end, the Bot Lab at its own 150 build power)
    pub(crate) fn assist_lab(&self, g: &Game, eco: &Eco, bid: i32, window: f32) -> Option<(i32, f32, String)> {
        let o = self.world.own.get(&bid)?;
        let b = self.def(o.def).filter(|b| b.builder && b.mobile && b.build_speed > 0.0)?;
        let owed: f32 = self
            .world
            .own
            .values()
            .filter(|q| !q.done)
            .filter_map(|q| {
                self.def(q.def)
                    .filter(|qd| !qd.mobile)
                    .map(|qd| qd.cost_m * (1.0 - q.hp / qd.health.max(f32::EPSILON)).clamp(0.0, 1.0))
            })
            .sum();
        let mut best: Option<(i32, f32, String)> = None;
        for q in self.world.own.values().filter(|q| q.done && q.id != bid) {
            let Some(ldef) = self.def(q.def).filter(|qd| qd.factory && qd.build_speed > 0.0) else {
                continue;
            };
            // a lab with nothing queued makes nothing faster
            if g.unit_order_count(q.id) <= 0 {
                continue;
            }
            let tt = self.travel_secs(g, b, o.pos, q.pos);
            let left = window - tt;
            if !tt.is_finite() || left <= 0.0 {
                continue;
            }
            let (ldm, lde) = self.lab_draw(ldef);
            let dm = ldm * b.build_speed / ldef.build_speed;
            let de = lde * b.build_speed / ldef.build_speed;
            // the metal this builder draws now moves to the lab with it: what it spends is free to the assist (read as
            // spent by others, the commander's own job left no metal for the lab, `flow<=0`, and it never assisted)
            // - and in a shortage the engine shares the income among all that draw, by their draw (Recoil
            // `AddBuildPower`, as `sim::State::run` steps it): the builder's power at the lab gets its share there as it
            // would at any job. Read as nothing left over, the commander's help at 1:36 was worth 0 against a Solar
            // `v=480` with metal at 0 (20.6 drawn on 8.9) and the first Construction Bot was done alone at 1:56 (sim
            // sp2, the boost stop gate; the same-map winners' commanders on the plant for their first, done 1:31-1:46)
            let share_m = eco.m_inc * dm / ((eco.spend_m - o.spend).max(0.0) + dm).max(f32::EPSILON);
            let free = (eco.m_inc + (eco.m_cur - owed) / left - (eco.spend_m - o.spend).max(0.0))
                .max(0.0)
                .max(eco.spill_m / left)
                .max(share_m.min(dm));
            let flow = dm.min(free);
            // - but not while the round answers an energy shortage with a producer (`answering_e`): the share the help
            // draws is then taken from that answer, the Solar under way, and the shortage it was decided on deepens. The
            // commander and a Construction Turret left the Vehicle Plant done at 7:12 for the Bot Lab's Warriors,
            // `lab #1028 v=12100 over the lead v=2450` (a Solar) on `eFree=86.1` with the decision `energy and metal
            // short (gap 1262 metal-eq ...)`, 368 energy a second more against 414 made: the store 2,450 -> 309 and the
            // stall stop at 7:20 (sim rd13b f=13006-13201)
            let share_e = if self.answering_e.get() {
                0.0
            } else {
                (eco.e_inc - eco.e_upkeep).max(0.0) * de / (eco.e_build + de).max(f32::EPSILON)
            };
            let e_free = (eco.e_inc + eco.e_cur / left - eco.dem_e)
                .max(0.0)
                .max(eco.spill_e / left)
                .max(share_e.min(de));
            // a constructor on the lab comes out sooner, and works sooner: its first job's gain over the horizon, a
            // second of it for each second saved. A player boosts the first constructor with the commander (the owner,
            // 2026-12-10: "not boosting the first constructor with the commander - GATE FAILURE"); valued as fighters
            // only, the lab's constructor was worth nothing to the assist (v1a42: the lab began the Construction
            // Vehicle at 0:23, the commander went to an extractor and three solars, the vehicle done at 1:26 alone)
            let mut saved = 0.0f32;
            let cv_v = self
                .world
                .own
                .values()
                .filter(|u| !u.done && u.pos.d2(&q.pos) <= ldef.radius.max(f32::EPSILON))
                .filter_map(|u| self.def(u.def).filter(|ud| ud.mobile && ud.builder).map(|ud| (u, ud)))
                .map(|(u, ud)| {
                    let work = ud.build_time * (1.0 - u.progress.clamp(0.0, 1.0));
                    let alone = work / ldef.build_speed;
                    let rest = work - ldef.build_speed * tt;
                    if rest <= 0.0 {
                        return 0.0;
                    }
                    // the share of the builder's power the store pays, in metal and in energy, at this unit's own draw:
                    // sized by metal alone, the commander boosted the Construction Vehicle at 2:40 with the energy store
                    // empty (`eFree=0.0`), and it stalled at 2:43 (sim gateR: `e=2/1250 inc=90 pull=233`)
                    let per = b.build_speed / ud.build_time.max(f32::EPSILON);
                    let (um, ue) = (ud.cost_m * per, ud.cost_e * per);
                    let share = (if um > 0.0 { free / um } else { 1.0 })
                        .min(if ue > 0.0 { e_free / ue } else { 1.0 })
                        .clamp(0.0, 1.0);
                    let with = rest / (ldef.build_speed + b.build_speed * share);
                    let s = ((alone - tt) - with).clamp(0.0, left);
                    let gain = self.constructor_gain_own(g, eco, ldef, q.id, q.pos, ud);
                    let h = self.horizon(g).max(f32::EPSILON);
                    saved = saved.max(s);
                    gain / h * s
                })
                .fold(0.0f32, f32::max);
            if flow <= 0.0 && cv_v <= 0.0 {
                continue;
            }
            // what the help adds: the lab fed its own draw and this builder's flow, less fed its own draw alone. The
            // lab's value holds its first constructors' jobs, bought once; valued alone on the helper's flow, 133 metal
            // read `v=86767` and the commander stood at the plants from 6:00 to 13:00 while income at 8:00 fell to 25
            // (sim bs1; sp2 43, the same-map winners' median 41) - the average where the next metal's worth is asked,
            // as `lab_rate` was (ee5739e)
            let v = if flow > 0.0 {
                let own = self.lab_output_value(g, eco, ldef, q.pos, ldm * left, lde * left, tt, left);
                (self.lab_output_value(g, eco, ldef, q.pos, (ldm + flow) * left, (lde + e_free) * left, tt, left) - own)
                    .max(0.0)
            } else {
                0.0
            }
            .max(cv_v);
            if best.as_ref().is_none_or(|x| v > x.1) {
                best = Some((
                    q.id,
                    v,
                    format!("[lab={}#{} bp={:.0}/{:.0} dm={dm:.1} free={free:.1} eFree={e_free:.1} t={tt:.0}+{left:.0} cv={cv_v:.0} saved={saved:.1}]", ldef.name, q.id, b.build_speed, ldef.build_speed),
                ));
            }
        }
        best
    }
}
