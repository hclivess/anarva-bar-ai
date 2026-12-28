//! The builder's mex jobs: kind `mex` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick, TimeOnDrop, energy_rate, frame_deal, raid_comes, unheld_secs};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};

impl Brain {
    /// An extractor on each open spot: the metal it keeps over the horizon, held against the raids
    pub(crate) fn job_mex(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { bid, o, b, h, ev, held, raider, ready, .. } = *cx;
        let out = &mut cx.out;
        let mexes = &mut cx.mexes;
        if d.is_mex() {
            let ext = self.extractors(g);
            // a frame of ours priced where it stands (`builds_on`): its spot alone is weighed, closed to all but it
            let framed = self.frame_up.get().filter(|f| f.0 == opt && f.2).map(|f| f.1);
            // and the spot a builder walks to, asked whether it still pays (`weigh_free`): that spot alone is weighed, open
            // as any other. Asked as a kind, the answer was the kept least bad spot or one nearer on the way, so the one
            // walked to read `no job of it now` and the builder turned round: 23 of 101 such looks at extractors in sims
            // vx1-vx4, among them the Construction Bot #2113's (5504,3888), `v=450` when ordered (the unfinished stop at 11:21)
            let walked = self.frame_up.get().filter(|f| f.0 == opt && !f.2).map(|f| f.1);
            let on_spot = (d.xsize.max(d.zsize) * 8) as f32;
            let open: Vec<bool> = self
                .spots
                .iter()
                .map(|s| framed.map_or_else(|| self.spot_open_in(g, s, opt, &ext), |p| p.d2(&s.pos) < on_spot.max(g.extractor_radius())))
                .collect();
            // the income of the spots still open: what a constructor's time goes to, one after another. Those on an ally's side
            // with them, which ours take after ours, as the humans of our team games did (n1219_g6: bookofmormon 12 of 23
            // by 7:00). Left out, the open spots of a corner start in a 16-team game were 9.2 metal/s, the constructor's
            // time read as worth nothing, and the commander's first extractor read `v=369 kept=100/1689` against a Solar's
            // 4793 (sim t16_ids_0 team 2: Solar, Vehicle Plant, first extractor at 2:08)
            let open_m: f32 = self
                .spots
                .iter()
                .zip(&open)
                .filter(|(_, o)| **o)
                .map(|(s, _)| s.metal * d.extracts)
                .sum();
            // a builder that found every spot a loss has the same answer until the spots' news (`spots_lost`): its least bad
            // one stands for them while it is open, as a player does not look over the map again after each repair. The
            // commander under fire at its base weighed all 50 after each, 32 times in a minute (v1a42 replayed, 20:00)
            if framed.is_none() && walked.is_none() {
                if let Some((si, p, r)) = self.kept(&self.spots_lost, &(bid, opt)) {
                    // (an ally's extractor made better answers no metal shortage of ours, below)
                    self.mex_brings.borrow_mut().push((opt, p.pos, if r.3.is_finite() { r.0 } else { 0.0 }));
                    if open[si] {
                        mexes.push((out.len(), r.0, r.1, r.2, r.3));
                        out.push(p);
                        // the kept loss stands for every spot of this kind: the option is done with
                        return Then::NextOption;
                    }
                }
            }
            // the spot of each pick below, for `spots_lost`
            let mut spot_of: Vec<(usize, usize)> = Vec::new();
            // the spots are weighed from the nearest out, and one behind a spot worth taking is left for later: where that
            // one is nearer to the builder, nearer to this spot than the builder is, and brings as much, it is taken on the
            // way and this spot weighed from there, as a player takes the extractors in the order they come. At most about
            // six stay for a builder, those that lie in different directions (two that stay stand at least 60 degrees
            // apart). Every open spot of the map was weighed for every builder at every pick: 2,415 a game minute, each
            // with its walk, hold, raid and retake (v1a42 replayed, 21:00)
            let mut near: Vec<(usize, f32)> = self.spots.iter().enumerate().map(|(i, s)| (i, o.pos.d2(&s.pos))).collect();
            near.sort_by(|x, y| x.1.total_cmp(&y.1).then(x.0.cmp(&y.0)));
            // - but until our first lab is begun the spot next in line behind each one worth taking is weighed too (`Ahead`): the
            // builder lays out the whole opening then, and an order can only hold two extractors before the lab when both are
            // on its list. Left out, the 1v2 lost at 17:37 (v1a88) planned at 0:00 with the spots 27 and 22 s off and without
            // (2192,544), 7 s from the first: lab at 0:48, that second extractor at 3:27. On the list alone it still waited for
            // the lab (2:37, sims op_n44_0-3); with the lab's metal counted once (`moved`, lab.rs) two stood by 1:51
            // (op_n46_0-3). The same-map winners had three by 1:00
            let opening = framed.is_none() && walked.is_none() && self.labs_since().is_none();
            let mut worth: Vec<Ahead> = Vec::new();
            // and one behind a spot that is a loss is a worse one, left out: the walk there is longer, it brings no more, it
            // lies nearer their base and no fighter of ours is nearer to it. What makes the near one a loss (the raid that
            // comes, the frame shot, the builder at risk) only grows on the way there, and a player who can't hold the next
            // extractor does not weigh the ones past it. With every spot a loss nothing was behind a spot worth taking and
            // each builder weighed the whole map: 2,092-2,442 spots a game minute (v1a42 replayed, 13:00-15:00)
            // (place, distance from the builder, what it brings, distance to their base, to our nearest fighter, open,
            // when an ally would take it: one lost to an ally says nothing of the ones past it that no ally is near)
            let mut lost: Vec<(Vec3, f32, f32, f32, f32, bool, f32)> = Vec::new();
            let lists = self.own_lists();
            // the open spots, which a constructor builds from the nearest (`other_builder_at`), and how long one of ours stands
            let free: Vec<Vec3> = self.spots.iter().zip(&open).filter(|(_, o)| **o).map(|(s, _)| s.pos).collect();
            let stands_for = self.mex_life(g);
            let guard_at = |p: Vec3| lists.fighters.iter().map(|f| f.0.d2(&p)).fold(f32::INFINITY, f32::min);
            // the upgrades of our side's extractors met here: standing, no way there, weighed, worth taking (`[ANV-UPS]`)
            let (mut ups, mut no_way, mut asked, mut pay) = (0, 0, 0, 0);
            for (si, away) in near {
                let (s, is_open) = (&self.spots[si], open[si]);
                if framed.is_some() && !is_open {
                    continue;
                }
                if walked.is_some_and(|p| p.d2(&s.pos) >= on_spot.max(g.extractor_radius())) {
                    continue;
                }
                // whether it is the one next in line behind a spot worth taking (`opening`, above)
                let mut next = false;
                if framed.is_none() && walked.is_none() {
                    match in_line(&mut worth, &s.pos, away, s.metal, opening, is_open) {
                        Line::Behind => continue,
                        Line::Next => next = true,
                        Line::Free => {}
                    }
                }
                // an extractor of ours or an ally's that makes less than this one is a spot too: built over, it makes the difference
                // (a player's advanced constructors go to their extractors first; rs077: BARb's advanced lab at 13:39,
                // Mohos from 17:00, 12 by 26:00 and income 162.6 against our 57.1 - we had no such job, so an advanced
                // constructor, and the lab that makes it, were worth nothing: `lab:armalab@1672,2776 v=-618`)
                // the order goes where the old extractor stands, to the bit (`upgrade_site`): BAR's `cmd_mex_denier` gadget refuses an
                // extractor order near one of ours unless its x and z are that unit's own (`ux == cmdX and uz == cmdZ`,
                // "exclude upgrading mexes"); sent to the spot's centre, every Moho order was refused (vs100: 58 of 58
                // `[ANV-DROP] ... armmoho`, `never held`; vs101: 6 Moho frames all game). Players' Mohos stand on their
                // extractor: 1,108 of 1,351 at distance 0 (`built`, runs/replays.db, armmex/cormex then armmoho/cormoho)
                let mut site = if let Some(p) = framed { p } else if is_open { walked.unwrap_or_else(|| self.mex_place(g, s, d, o.pos)) } else { s.pos };
                // which one, and that an ally's is one too: `Extractors::to_upgrade`. None where a builder of ours or an
                // ally's is on its way there already
                // (its frame up, it is the ally's where an ally's extractor stands under it)
                let (old, for_ally) = if is_open {
                    (None, framed.is_some_and(|p| self.allys_extractor(&p)))
                } else {
                    let r = ((d.xsize.max(d.zsize) * 8) as f32).max(g.extractor_radius());
                    let Some((p, kind, ally)) =
                        ext.to_upgrade(&s.pos, r, d.extracts, |k| self.def(k).map_or(0.0, |x| x.extracts))
                    else {
                        continue;
                    };
                    ups += 1;
                    if self.claims.iter().any(|c| c.1.d2(&s.pos) < r) || self.ally_going(g, &s.pos) {
                        continue;
                    }
                    let od = self.def(kind);
                    site = od.map_or(p, |od| upgrade_site(p, od.xsize, od.zsize));
                    (od, ally)
                };
                // what it brings, over our own extractor the difference (below)
                let gm = s.metal * (d.extracts - old.map_or(0.0, |od| od.extracts));
                let (foe_at, guard) = (s.pos.d2(&self.enemy_home), guard_at(s.pos));
                // the seconds until an ally would take it itself, for a spot on an ally's side
                let takes = ext.ally_takes(si, g.frame);
                if framed.is_none()
                    && walked.is_none()
                    && lost.iter().any(|w| {
                        w.5 == is_open && w.1 < away && w.0.d2(&s.pos) < away && w.2 >= gm && foe_at <= w.3 && guard >= w.4 && takes <= w.6
                    })
                {
                    continue;
                }
                let _m0 = TimeOnDrop::new(self, "mex.walk");
                let tt = self.travel_secs(g, b, o.pos, site);
                drop(_m0);
                if !tt.is_finite() {
                    no_way += i32::from(!is_open);
                    continue;
                }
                // overflowing metal is answered by a spender (a lab, valued by what it makes), not by fewer
                // extractors: the income counts in full, at what a metal is worth now
                // (over our own extractor: what it adds to it, and the old one's yield is lost while the new goes up)
                let ge = energy_rate(d, g) - old.map_or(0.0, |od| energy_rate(od, g));
                let gain = gm * eco.p_m;
                // a spot inside the reach of an enemy tower we have seen is theirs from the start: what goes up there,
                // and the builder putting it up, is under fire at once (rs068: armamex@4312,1832 by a Twin Guard, the
                // army sent to defend it lost 17 Pawns, 9 to the tower)
                // the spot's facts for this builder's kind (`mex_facts_at`), worked out again at a spot news or when the
                // share held, the raider's speed or the time it can come has moved (its inputs), not at each update: read
                // afresh each update, `held.def` ran 14,818 times a game minute (v1a01 replayed, 18:00), 7,468 of them
                // the same spots' holds missed again for the next update
                // - but not when the whole army's share moved: that share is the answer only where nothing of theirs comes
                // or stands (`spot_held`, `retake`), so the facts are worked out with it unknown (NaN) and it is read in
                // below. Keyed by it, every unit built or lost on either side worked every spot out again: 11,900 of
                // 12,100 misses were the share alone (v1a42 replayed to 21:00), `held.*` 7,328 calls a game minute
                let whole = held;
                let f = {
                    let key = (si, b.id, d.id, raider.to_bits(), ready.to_bits());
                    match self.kept(&self.mex_facts, &key) {
                        Some(f) => f,
                        None => {
                            let f = std::rc::Rc::new(self.mex_facts_at(g, s.pos, b, d, ready, raider, f32::NAN));
                            self.keep(&self.mex_facts, key, f.clone());
                            f
                        }
                    }
                };
                let towered = f.towered;
                let or_whole = |v: f32| if v.is_nan() { whole } else { v };
                let held = or_whole(f.held);
                let won = if towered { 0.0 } else { or_whole(f.won) };
                let home = if towered || f.guarded { 0.0 } else { self.raid_home(s.pos, ready, raider) };
                // built in `tb` s: the seconds left after it, those before a raider can be there, those it is kept, what of
                // them comes after it is won back and rebuilt, and the odds it is met there
                let times = |tb: f32| {
                    let left = (h - tt - tb).max(0.0);
                    let safe = if towered || f.guarded { 0.0 } else { (home - tt - tb).clamp(0.0, left) };
                    let back = if towered { left } else { f.back };
                    let again = (left - safe - back - tb).max(0.0);
                    let (spot_kept, spot_met) = Self::spot_odds(f.life, tb, left);
                    // on an ally's side each second counts by the odds the ally hasn't built there by then (`ally_leaves`)
                    let spot_kept = spot_kept.min(super::super::econ::ally_leaves(takes, tt + tb, h));
                    // where we don't hold it, it still stands until they come for it, as ours have stood this game
                    let unheld = unheld_secs(stands_for, left - safe, won * again, towered || f.guarded);
                    let kept = (safe + (left - safe) * held + (1.0 - held) * unheld).min(spot_kept);
                    (left, safe, kept, again, back, spot_kept, spot_met, unheld)
                };
                // (by the switch we set: it runs first where the budget pays it beside those worth more per metal; its own
                // worth is the metal it is kept for over its cost, its risk left out)
                let tb = self.first_secs(eco, o.id, b.build_speed, d, |t| gm * times(t).2 / d.value(ev).max(f32::EPSILON));
                let idle = old.map_or(0.0, |od| s.metal * od.extracts * eco.p_m * tb);
                let (left, safe, kept, again, back, spot_kept, spot_met, unheld) = times(tb);
                let (raid_s, arrive) = (&f.raid, f.arrive);
                // or with a tower of ours beside it (the pair: see `mex_facts_at`)
                let mut pair: Option<(f32, f32, f32, f32, &Def, f32)> = None;
                let kept_at = |first: f32, held_t: f32| {
                    (safe + first * held + (left - safe - first).max(0.0) * held_t + (1.0 - held_t) * unheld)
                        .min(spot_kept)
                };
                // the most each tower can add, whatever the share it holds at: what it keeps is linear in that share under
                // a ceiling, so its extremes are at none and all, and its cost is its value at the least. Weighed from the
                // most it can add down, and none once that can't beat the best pair found: each was a hold worked out at
                // every spot news, 5 of every 7 holds a spot's facts asked (v1a42 replayed to 21:00, `held.*` 6,179 calls
                // a game minute against 1,800)
                // - its metal at the price of the extractor's metal, as the pick's value prices both after this kind
                // (econ.rs, over `mexes`). Counted at 1 against a gain at pM, the dearest tower read nearly free just when
                // metal was scarcest, was attached, and its price then sank the extractor: sim vu1 f=9676, pM=64.8,
                // `armmex@1968,3296 v=-120597 pair=armguard`, about 30,000 alone; no extractor from 4:40 to 10:12, 11.2
                // metal/s, three builders helping an unfed lab, lost at 13:32
                let mut can: Vec<(f32, usize, &Def, f32, f32)> = f
                    .towers
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &tid)| {
                        let t = self.def(tid)?;
                        let tb_t = self.build_secs(eco, b.build_speed, t);
                        let first = (tb_t - safe).clamp(0.0, (left - safe).max(0.0));
                        let (k0, k1) = (kept_at(first, 0.0), kept_at(first, 1.0));
                        let most = if gain >= 0.0 { k0.max(k1) } else { k0.min(k1) };
                        let v_t = t.value(ev);
                        Some((gain * (most - kept) - v_t.min(2.0 * v_t) * eco.p_m, i, t, tb_t, first))
                    })
                    .collect();
                can.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
                let mut best_i = usize::MAX;
                for (most, i, t, tb_t, first) in can {
                    if most <= pair.as_ref().map_or(0.0, |p| p.0) {
                        break;
                    }
                    let held_t = self.spot_held_memo(s.pos, d, &f.raid, f.raid_hp, held, Some(t));
                    let kept_t = kept_at(first, held_t);
                    let cost = t.value(ev) * (1.0 + (1.0 - held_t));
                    let extra = gain * (kept_t - kept) - cost * eco.p_m;
                    // the first in the builder's options among equals, as when they were weighed in that order
                    if extra > 0.0 && pair.as_ref().is_none_or(|p| extra > p.0 || (extra == p.0 && i < best_i)) {
                        pair = Some((extra, kept_t, cost, tb_t, t, held_t));
                        best_i = i;
                    }
                }
                let (kept, guard_m, guard_s, guard_note) = match &pair {
                    Some((_, k, c, tb_t, t, ht)) => {
                        (*k, *c, *tb_t, format!(" pair={} held_t={ht:.2}", t.name))
                    }
                    None => (kept, 0.0, 0.0, String::new()),
                };
                // the share of the horizon this spot's income is kept, as chosen (with its tower when paired): what
                // follows reads it, not the bare spot's `held` - the pair `armllt held_t=0.99` read `kept=3/1835` for the
                // commander, its lead and the spots moved forward counted at the bare `held=0.00` (rs268 f=630, the near
                // spot (1976,1272); the commander built no extractor all game)
                let share = kept / left.max(f32::EPSILON);
                // the commander's build power is the only build power until the lab's constructors come: a spot one of
                // them can take is worth to the commander only the income it brings forward of that. Counted over the
                // whole horizon, the corner extractor (5.2 metal/s) read 16067 against the lab's 3967 at 0:00, the
                // commander walked 40 s to it and the lab went up in the corner, 1154 from home (rs171; the winner on
                // this map, 1415ee6a 54.6 skill, took the middle extractor at 0:20 and the corner by constructor at 2:54)
                // Its cost is paid whoever builds it, so against that it cancels (charged in full, the middle
                // extractor 480 from home read below its cost and left the opening too, rs171 decide f=0).
                let _m5 = TimeOnDrop::new(self, "mex.risk");
                let other = if b.commander {
                    self.other_builder_at(g, eco, s.pos, bid, &free, d.build_time)
                } else {
                    f32::INFINITY
                };
                // And the constructor that doesn't build it here takes the next open spot sooner by its own build of
                // it: every spot after moves forward by that (the constructors take the open spots one after another;
                // counted for this spot alone, the middle extractor read `kept=24/1580` and left the commander's
                // jobs: one extractor by 3:00, rs172; the winner 1415ee6a's commander took it at 0:20)
                // The tower paired with it is paid whoever builds it too (`led`)
                let (kept, paid, guard_m) = if other.is_finite() {
                    let lead = (other - tt - tb).clamp(0.0, left);
                    let rest = (open_m - gm).max(0.0) / gm.max(f32::EPSILON);
                    led(kept, lead / left.max(f32::EPSILON), self.con_build_secs(d) * rest * share)
                } else {
                    (kept, d.value(ev), guard_m)
                };
                let rebuild = if again > 0.0 {
                    d.value(ev) * (1.0 - share).max(0.0) * won
                } else {
                    0.0
                };
                // the builder is at risk too (when a raider can first be there, and its own hold: `mex_facts_at`)
                // - one we see comes when it is this spot's turn, from where it is once the builder stands here: the ground is
                // empty until then (`raid_turn`)
                let (reach, own) = (self.raid_come(g, s.pos, (ready, raider), tt, Some(o.pos)), or_whole(f.own));
                // The commander's part of it is `com_risk_rel`'s alone (econ.rs, after the picks), which weighs the same raid
                // at the same site against where it would stand instead. It was charged here a second time, against
                // nothing: 140 from where it stood, `cormex@1040,656 v=-80812 risk=62968` beside `com_risk=16578
                // stay=54694`, and it built nothing for eight minutes (v1a170 f=7306). The charge dated from when that
                // price read a raid not seen yet as one won alone (v1a15 f=376, first extractor past 2:00)
                let _r3 = TimeOnDrop::new(self, "mex.r.com");
                let held_b = if b.commander { 1.0 } else { own };
                drop(_r3);
                // the spot's own record (`met`: the share of builds there a raid met within a build's time) is what
                // happened with whatever guard we had, so the modelled hold does not discount it again: multiplied by
                // (1 - held) it vanished where held read 1 (rs182: `1096,632 held=0.99 met=0.15 risk=1`; the spot at
                // (1984,640) was begun 7 times and lost 7)
                let _r4 = TimeOnDrop::new(self, "mex.r.stake");
                // The commander's risk at the site and on the way is `com_risk_rel`'s, as at every other job (econ.rs,
                // after the picks): priced here at the site alone and not against where it stands, an extractor 2000 out
                // read safer than a Solar at home, whose walk back was charged. v1a14 (Comet Catcher, 1v1): the commander
                // built 14 extractors outward 1:18-9:05 and refused the home Solar at `com_risk=2231-6649 way=0.06-0.08`
                // (f=7021-7876) with energy short and metal full (6:00: m=1611/1650 e=15/1600); the same-map winners'
                // commander built Solars at home from 3:40 (57d1df6a, Hellontoast, 3:41-6:05, 5 Solars). Here its spot's
                // record and its hold against their whole raid (above); the walk and where it stands are `com_risk_rel`'s
                // (the chance a raid comes while it walks and builds, not the time one could: `raid_comes`)
                let comes = raid_comes(reach, tt + tb, stands_for, towered || f.guarded);
                let risk = self.at_stake(g, eco, b) * ((1.0 - held_b) * comes).max(spot_met);
                drop(_r4);
                // a foe there before it is done meets the frame, not the extractor: its few hit points, and what of ours is in
                // time for those (`spot_held` with the frame's health by then), as every other building's frame is weighed
                // (econ.rs, `frame_risk`). One that dies yields nothing and its metal is lost: what the spot brings once it is
                // ours again is a later trip's, not this one's. Weighed by the standing extractor's hold alone, a Construction
                // Aircraft was sent to (3856,960), `held=1.00 met=0.00 v=907`, with the Grunt #3913 on radar 740 from it, 9 s
                // away against 43 s of flight and building: the Grunt stood on the spot and shot 4 frames as each appeared, and
                // the aircraft went on to the next spot under fire (sim vq1 f=24768-25035, the unfinished stop at 14:04; over
                // vo1-12 and vq1-6, 254 extractor frames killed against 1,330 finished, up to 10 at one spot)
                // (asked only of a spot whose metal is worth its cost with the frame standing: at any price of metal the
                // others are a loss already)
                let pays = gm * kept > paid + rebuild + (risk + idle) / eco.p_m.max(f32::EPSILON) + guard_m;
                let (kept, paid, won_f) = frame_deal(kept, paid, d.value(ev), (reach, tt, tb), comes, !towered && pays, || {
                    let frame = crate::brain::FrameMeet::new(d.health, tt, tb, reach);
                    // an armed builder (the commander) fights for its own frame
                    if b.is_armed() {
                        self.spot_held(s.pos, d, &f.raid, f.raid_hp, whole, Some(frame), Some(bid), None)
                    } else {
                        self.frame_held_memo(s.pos, d, &f.raid, f.raid_hp, whole, frame)
                    }
                });
                // its energy over the time it stands: an upkeep is met by building the energy for it, which a player
                // does rather than skip the extractor - the shortage's price holds only until that producer stands
                // (rs179 0:36: `pE=15.078`, the first extractor `v=-5622` for its upkeep at that price over 132 s, a
                // Tidal built instead and the first extractor at 1:32; by 3:00 `v=-294653`, lost at 4:00)
                let ge = self.energy_flow(b, g, eco, ge, kept);
                drop(_m5);
                let _m6 = TimeOnDrop::new(self, "mex.note");
                // (its metal costs at the metal's price, as the pick's value has them: at 1, a spot that is a loss read worth
                // taking and hid the ones behind it, `worth`)
                let v = gain * kept + ge - (paid + rebuild + guard_m) * eco.p_m - risk - idle;
                if !is_open && framed.is_none() {
                    asked += 1;
                    pay += i32::from(v > 0.0);
                }
                // (an extractor built over ours hides no open spot: it brings only the difference)
                if v > 0.0 && is_open {
                    worth.push(Ahead { pos: s.pos, away, metal: s.metal, followed: next });
                } else if v <= 0.0 {
                    lost.push((s.pos, away, gm, foe_at, guard, is_open, takes));
                }
                // (its metal kept, its energy, and what it costs in metal: the extractor, its rebuild, the builder at risk and the
                // yield stopped while it goes up - each priced below at the same price as its metal)
                spot_of.push((out.len(), si));
                mexes.push((
                    out.len(),
                    gm * kept,
                    ge,
                    // (the builder's risk is its priced value, metal at pM and energy at pE, as `idle` is: back to
                    // metal before the price below, or it counts pM twice - rs269 f=6285 a Construction Bot's walk
                    // to (1976,632) read `risk=2058` against its 1352 metal kept, every free middle spot below
                    // zero at pM=13.77, and Energy Converters went up with metal stalled at 4.0 from 3:00 to 9:00)
                    paid + rebuild + (risk + idle) / eco.p_m.max(f32::EPSILON) + guard_m,
                    // (infinite for an ally's: `JobCtx::mexes`)
                    if for_ally { f32::INFINITY } else { left },
                ));
                // (its face is in metal: the builder's risk and its idle time back to metal, as above)
                let face = (gm + energy_rate(d, g) * eco.e_floor) * kept
                    - paid
                    - rebuild
                    - (risk + idle) / eco.p_m.max(f32::EPSILON)
                    - guard_m;
                let note = format!("[up={} gm={gm:.1} kept={kept:.0}/{left:.0} safe={safe:.0} held={held:.2} frame={won_f:.2} back={back:.0} won={won:.2} met={spot_met:.2} tw={} risk={risk:.0} arr={arrive:.0} raid={:.1}{guard_note} rh={:.0} rt={:.0} rw={} nf={} tt={tt:.0} tb={tb:.0} other={other:.0} open_m={open_m:.1} ally={takes:.0}]", old.is_some() as u8 + for_ally as u8, towered as u8, raid_s.iter().map(|r| r.1).sum::<f32>(), reach, self.raid_turn(g, s.pos, tt, Some(o.pos)), self.turn_hit.borrow().clone(), self.raid_near_note(s.pos));
                // (none of it ours where it is built over an ally's: it answers no metal shortage of ours, `gap_answered`)
                self.mex_brings.borrow_mut().push((opt, site, if for_ally { 0.0 } else { gm * kept }));
                out.push(Pick {
                    def: opt,
                    pos: site,
                    value: v,
                    face,
                    busy: tt + tb + guard_s,
                    what: "mex",
                    note,
                    from: 0.0,
                    pair: pair.as_ref().map(|p| (p.4.id, p.3, p.0, p.5)),
                    risk: risk + gain * (left - kept).max(0.0),
                    fight: None,
                });
            }
            // all a loss: the least bad, by the metal it keeps less its cost, stands for them until the spots' news (above)
            // why no upgrade was offered was told nowhere: 87 orders of seven lost games went to a bare spot with foes near, and
            // in 69 of them the pick named no upgrade though our side's extractors stood (v1a194-201)
            if ups > 0 && framed.is_none() && walked.is_none() {
                g.log(&format!("[ANV-UPS] f={} u={bid} stand={ups} noway={no_way} weighed={asked} pay={pay} open={}", g.frame, worth.len()));
            }
            if framed.is_none() && walked.is_none() && worth.is_empty() && !out.iter().any(|p| p.def == opt && p.value > 0.0) {
                let rows = &mexes[mexes.len() - spot_of.len()..];
                let least = rows.iter().zip(&spot_of).filter(|(_, s)| open[s.1]).max_by(|a, b| (a.0.1 - a.0.3).total_cmp(&(b.0.1 - b.0.3)));
                if let Some((r, &(i, si))) = least {
                    self.keep(&self.spots_lost, (bid, opt), (si, out[i].clone(), (r.1, r.2, r.3, r.4)));
                }
            }
            // an extractor is weighed by this kind alone: its spots priced, the option is done with
            return Then::NextOption;
        }
        Then::NextKind
    }
}

/// A spot worth taking, as the spots further out are held against it (`in_line`)
struct Ahead {
    /// where it lies
    pos: Vec3,
    /// how far it is from the builder
    away: f32,
    /// the metal it gives
    metal: f32,
    /// the spot next in line behind it is on the list already, or it is one itself: no further one is
    followed: bool,
}

/// How a spot stands to the spots worth taking nearer to the builder
#[derive(Debug, PartialEq)]
enum Line {
    /// on the way of none of them: weighed on its own
    Free,
    /// the first one behind them, in the opening: weighed, for the order that takes both
    Next,
    /// behind one of them: left for the pick made there
    Behind,
}

/// What a spot another builder would take later brings the one that takes it now, and what it is charged for the extractor
/// and for the tower paired with it: the lead's part of what it `kept`, and the constructor's time `saved` for the next
/// spots, never more than the spot itself; and nothing paid, for both are paid whoever builds them. The tower charged in
/// full against a 47 s lead made the near spot a loss at every look to 0:48 (v1a179 f=751 `v=-61` for its Guard's 347,
/// Hooked, lost at 12:32: no extractor there all game)
fn led(kept: f32, lead: f32, saved: f32) -> (f32, f32, f32) {
    ((kept * lead + saved).min(kept), 0.0, 0.0)
}

#[cfg(test)]
mod led_tests {
    use super::led;

    /// The near spot at v1a179 f=751: 47 s ahead of the constructor in 1,873 s, no other spot helped. It is worth its lead,
    /// where the Guard's 347 charged against it read a loss
    #[test]
    fn a_spot_taken_sooner_is_not_charged_its_tower() {
        let (kept, paid, guard) = led(11_400.0, 47.0 / 1873.0, 0.0);
        assert!(kept - paid - guard > 0.0, "{kept} {paid} {guard}");
    }

    /// The opposite: a spot the other builder reaches as soon is worth nothing more to this one, tower or none, and no lead
    /// makes it worth more than the spot
    #[test]
    fn no_lead_brings_nothing_and_none_more_than_the_spot() {
        assert_eq!(led(11_400.0, 0.0, 0.0).0, 0.0);
        assert_eq!(led(100.0, 0.5, 900.0).0, 100.0);
    }
}

/// Where a spot `away` from the builder lies among those worth taking (`worth`): behind one that is nearer to the builder,
/// nearer to this spot than the builder is, and brings as much. In the `opening` the first one behind is told apart, one
/// for each spot ahead and none behind that one, so the list at most doubles and never follows a line across the map.
/// Only an `open` spot lies behind another: building over an extractor of ours is another job, with its own danger and
/// worth. Told apart by the spot's metal alone, one bare spot among foes, barely worth taking, hid every upgrade past it:
/// in v1a200 no paying upgrade was offered in 133 of 389 picks with extractors to raise, a paying bare spot in 130 of them
fn in_line(worth: &mut [Ahead], pos: &Vec3, away: f32, metal: f32, opening: bool, open: bool) -> Line {
    if !open {
        return Line::Free;
    }
    let ahead = |w: &Ahead| w.away < away && w.pos.d2(pos) < away && w.metal >= metal;
    if !worth.iter().any(ahead) {
        return Line::Free;
    }
    if !opening || worth.iter().any(|w| ahead(w) && w.followed) {
        return Line::Behind;
    }
    worth.iter_mut().filter(|w| ahead(w)).for_each(|w| w.followed = true);
    Line::Next
}

#[cfg(test)]
mod line_tests {
    use super::{Ahead, Line, in_line};
    use crate::game::Vec3;

    /// A place on flat ground
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3 { x, y: 100.0, z }
    }

    /// The first extractor of v1a88 at 0:00, beside the commander
    fn first() -> Vec<Ahead> {
        vec![Ahead { pos: at(1904.0, 784.0), away: 60.0, metal: 2.3, followed: false }]
    }

    // the second extractor of v1a88, 7 s past the first: left off the list, it was built at 3:27
    #[test]
    fn the_opening_sees_the_spot_next_to_the_first() {
        assert_eq!(in_line(&mut first(), &at(2192.0, 544.0), 420.0, 2.3, true, true), Line::Next);
    }

    // the opposites: one for each spot ahead, and none once a lab is begun
    #[test]
    fn one_spot_behind_each_and_only_in_the_opening() {
        let mut w = first();
        assert_eq!(in_line(&mut w, &at(2192.0, 544.0), 420.0, 2.3, true, true), Line::Next);
        assert_eq!(in_line(&mut w, &at(2500.0, 400.0), 760.0, 2.3, true, true), Line::Behind);
        assert_eq!(in_line(&mut first(), &at(2192.0, 544.0), 420.0, 2.3, false, true), Line::Behind);
    }

    // and a richer spot, or one the other way, is weighed on its own as before
    #[test]
    fn a_richer_spot_or_one_the_other_way_is_free() {
        assert_eq!(in_line(&mut first(), &at(2192.0, 544.0), 420.0, 4.6, true, true), Line::Free);
        assert_eq!(in_line(&mut first(), &at(1500.0, 784.0), 380.0, 2.3, true, true), Line::Free);
    }

    /// v1a200: in 130 picks a bare spot worth taking was offered and no paying upgrade, though extractors of our side stood.
    /// An upgrade past such a spot is weighed; the opposite, another bare spot there, still waits its turn
    #[test]
    fn a_bare_spot_hides_no_upgrade() {
        assert_eq!(in_line(&mut first(), &at(2192.0, 544.0), 420.0, 2.3, false, false), Line::Free);
        assert_eq!(in_line(&mut first(), &at(2192.0, 544.0), 420.0, 2.3, false, true), Line::Behind);
    }
}

/// Where an upgrade is ordered over an extractor of ours that the engine answers at `mid`: on that one's base, which is
/// the only place BAR takes it (`base_of`). Its footprint is the old one's, not the new one's: the old one's place is compared
pub(crate) fn upgrade_site(mid: Vec3, xsize: i32, zsize: i32) -> Vec3 {
    super::super::site::base_of(mid, xsize, zsize)
}

#[cfg(test)]
mod base_tests {
    use super::upgrade_site;
    use crate::game::Vec3;

    /// A place on flat ground
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3 { x, y: 100.0, z }
    }

    // runs/mexmid: Cortex Metal Extractors as the engine answered them, and their bases
    #[test]
    fn an_upgrade_goes_on_the_old_extractors_base_to_the_bit() {
        for (mid, base) in [((1168.01, 3472.01), (1168.0, 3472.0)), ((624.01, 4528.009765625), (624.0, 4528.0)), ((736.01, 2496.01), (736.0, 2496.0))] {
            let p = upgrade_site(at(mid.0, mid.1), 4, 4);
            assert!(p.x == base.0 && p.z == base.1, "{p:?} for {base:?}");
        }
    }

    // the opposite: one answered at its base stays there, on a corner of the grid or, for an odd footprint, on a middle
    #[test]
    fn an_extractor_answered_at_its_base_is_not_moved() {
        for (x, z) in [(6800.0, 752.0), (7104.0, 544.0), (7536.0, 784.0)] {
            let p = upgrade_site(at(x, z), 4, 4);
            assert!(p.x == x && p.z == z, "{p:?}");
        }
        let p = upgrade_site(at(6808.0, 760.0), 6, 6);
        assert!(p.x == 6808.0 && p.z == 760.0, "{p:?}");
    }
}
