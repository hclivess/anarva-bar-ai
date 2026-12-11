//! The builder's mex jobs: kind `mex` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick, TimeOnDrop, energy_rate, exposure};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::Game;

impl Brain {
    /// An extractor on each open spot: the metal it keeps over the horizon, held against the raids
    pub(crate) fn job_mex(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { bid, o, b, h, ev, held, raider, ready, .. } = *cx;
        let out = &mut cx.out;
        let mexes = &mut cx.mexes;
        if d.is_mex() {
            let ext = self.extractors();
            let open: Vec<bool> = self
                .spots
                .iter()
                .map(|s| self.spot_open_in(g, s, opt, &ext))
                .collect();
            // the income of the spots still open: what a constructor's time goes to, one after another
            let open_m: f32 = self
                .spots
                .iter()
                .zip(&open)
                .filter(|(_, o)| **o)
                .map(|(s, _)| s.metal * d.extracts)
                .sum();
            for (si, (s, &is_open)) in self.spots.iter().zip(&open).enumerate() {
                // an extractor of ours that makes less than this one is a spot too: built over, it makes the difference
                // (a player's advanced constructors go to their extractors first; rs077: BARb's advanced lab at 13:39,
                // Mohos from 17:00, 12 by 26:00 and income 162.6 against our 57.1 - we had no such job, so an advanced
                // constructor, and the lab that makes it, were worth nothing: `lab:armalab@1672,2776 v=-618`)
                // the order goes where the old extractor stands, to the bit: BAR's `cmd_mex_denier` gadget refuses an
                // extractor order near one of ours unless its x and z are that unit's own (`ux == cmdX and uz == cmdZ`,
                // "exclude upgrading mexes"); sent to the spot's centre, every Moho order was refused (vs100: 58 of 58
                // `[ANV-DROP] ... armmoho`, `never held`; vs101: 6 Moho frames all game). Players' Mohos stand on their
                // extractor: 1,108 of 1,351 at distance 0 (`built`, runs/replays.db, armmex/cormex then armmoho/cormoho)
                let mut site = if is_open { self.mex_place(g, s, d, o.pos) } else { s.pos };
                let old = if is_open {
                    None
                } else {
                    let r = (d.xsize.max(d.zsize) * 8) as f32;
                    let mine = ext.ours.iter().find(|q| {
                        q.2 && q.0.d2(&s.pos) < r.max(g.extractor_radius())
                            && self.def(q.1).is_some_and(|qd| qd.extracts < d.extracts)
                    });
                    match mine {
                        Some(q)
                            if !self
                                .claims
                                .iter()
                                .any(|c| c.1.d2(&s.pos) < r.max(g.extractor_radius())) =>
                        {
                            site = q.0;
                            self.def(q.1)
                        }
                        _ => continue,
                    }
                };
                let _m0 = TimeOnDrop::new(self, "mex.walk");
                let tt = self.travel_secs(g, b, o.pos, site);
                drop(_m0);
                if !tt.is_finite() {
                    continue;
                }
                let tb = self.build_secs(eco, b.build_speed, d);
                // overflowing metal is answered by a spender (a lab, valued by what it makes), not by fewer
                // extractors: the income counts in full, at what a metal is worth now
                // (over our own extractor: what it adds to it, and the old one's yield is lost while the new goes up)
                let (gm, ge) = match old {
                    Some(od) => (
                        s.metal * (d.extracts - od.extracts),
                        energy_rate(d, g) - energy_rate(od, g),
                    ),
                    None => (s.metal * d.extracts, energy_rate(d, g)),
                };
                let idle = old.map_or(0.0, |od| s.metal * od.extracts * eco.p_m * tb);
                let gain = gm * eco.p_m;
                let left = (h - tt - tb).max(0.0);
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
                let safe = if towered || f.guarded {
                    0.0
                } else {
                    (ready + s.pos.d2(&self.enemy_home) / raider.max(f32::EPSILON) - tt - tb)
                        .clamp(0.0, left)
                };
                let (raid_s, arrive) = (&f.raid, f.arrive);
                let or_whole = |v: f32| if v.is_nan() { whole } else { v };
                let held = or_whole(f.held);
                let (back, won) = if towered { (left, 0.0) } else { (f.back, or_whole(f.won)) };
                let again = (left - safe - back - tb).max(0.0);
                let (spot_kept, spot_met) = Self::spot_odds(f.life, tb, left);
                let kept =
                    (safe + (left - safe) * held + (1.0 - held) * won * again).min(spot_kept);
                // or with a tower of ours beside it (the pair: see `mex_facts_at`)
                let mut pair: Option<(f32, f32, f32, f32, &Def, f32)> = None;
                let kept_at = |first: f32, held_t: f32| {
                    (safe + first * held + (left - safe - first).max(0.0) * held_t + (1.0 - held_t) * won * again)
                        .min(spot_kept)
                };
                // the most each tower can add, whatever the share it holds at: what it keeps is linear in that share under
                // a ceiling, so its extremes are at none and all, and its cost is its value at the least. Weighed from the
                // most it can add down, and none once that can't beat the best pair found: each was a hold worked out at
                // every spot news, 5 of every 7 holds a spot's facts asked (v1a42 replayed to 21:00, `held.*` 6,179 calls
                // a game minute against 1,800)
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
                        Some((gain * (most - kept) - v_t.min(2.0 * v_t), i, t, tb_t, first))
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
                    let extra = gain * (kept_t - kept) - cost;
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
                    self.other_builder_at(g, s.pos, bid)
                } else {
                    f32::INFINITY
                };
                // And the constructor that doesn't build it here takes the next open spot sooner by its own build of
                // it: every spot after moves forward by that (the constructors take the open spots one after another;
                // counted for this spot alone, the middle extractor read `kept=24/1580` and left the commander's
                // jobs: one extractor by 3:00, rs172; the winner 1415ee6a's commander took it at 0:20)
                let (kept, paid) = if other.is_finite() {
                    let lead = (other - tt - tb).clamp(0.0, left);
                    let saved = self.con_build_secs(d);
                    let rest = (open_m - gm).max(0.0) / gm.max(f32::EPSILON);
                    (
                        (kept * lead / left.max(f32::EPSILON) + saved * rest * share).min(kept),
                        0.0,
                    )
                } else {
                    (kept, d.value(ev))
                };
                let rebuild = if again > 0.0 {
                    d.value(ev) * (1.0 - share).max(0.0) * won
                } else {
                    0.0
                };
                // the builder is at risk too (when a raider can first be there, and its own hold: `mex_facts_at`)
                let (reach, own) = (f.reach, or_whole(f.own));
                // and the commander is the one unit their whole army comes for: where its death ends the game, a raid
                // the spot's guard beats is not the fight it meets - the share it is held at is the whole army's
                // (rs075: armcom at (3636,2891), 2100 out, `held=1.00 ... risk=72` against the raid mix, killed by
                // 4 Lashers (cormist) and a Brute while our army was 3078 against 5210). Kept beside `com_risk_rel`
                // (econ.rs, after the picks), which prices the walk against where the commander stands: that one reads
                // the raid it could meet as one it wins alone before anything of theirs is seen, so without this hold
                // every spot on the map read safe at 0:12, the one beside their base (5088,432) too, the order search
                // filled its extractor-first plans with walks across the map and put a Hovercraft Platform up first at
                // 0:43 (v1a15 f=376: `order lab@1488,2720(v=14484)`, n=81 jobs against v1a14's 34; first extractor 2:00+;
                // the same-map winners: 3 extractors and 2 energy before the lab at 70-82 s)
                let _r3 = TimeOnDrop::new(self, "mex.r.com");
                let held_b = if b.commander {
                    let out = tt + tb + s.pos.d2(&self.home) / b.speed.max(f32::EPSILON);
                    let late = self.raid_by(g, s.pos, out, self.their_first());
                    let late_hp = late
                        .iter()
                        .filter_map(|&(i, k)| self.def(i).map(|d| k * d.health))
                        .sum();
                    // (asked once per spot, raid and news like the other builders' holds: worked out per pick it was
                    // 3,793 of the 13,386 holds a minute, v1a02 replayed, 19:00)
                    // and the commander fights for itself there: it stands at the site while it builds (the hold's
                    // `guard`, a unit by the spot). Left out, the hold counted only what else of ours comes, and the
                    // commander alone read `caught=1.00` and every extractor about -40,000 against one Incisor (65 dps,
                    // 820 hp) that it kills alone (305 dps, 3,700 hp): v1a48 f=4561, `armmex@1184,1856 risk=42791`,
                    // the commander's plan dropped for a radar; 3 extractors at 4:00, the same-map winners 7
                    self.spot_held_memo(s.pos, b, &late, late_hp, 1.0, Some(b))
                } else {
                    own
                };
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
                let risk = self.at_stake(g, eco, b) * ((1.0 - held_b) * exposure(reach, tt + tb)).max(spot_met);
                drop(_r4);
                // its energy over the time it stands: an upkeep is met by building the energy for it, which a player
                // does rather than skip the extractor - the shortage's price holds only until that producer stands
                // (rs179 0:36: `pE=15.078`, the first extractor `v=-5622` for its upkeep at that price over 132 s, a
                // Tidal built instead and the first extractor at 1:32; by 3:00 `v=-294653`, lost at 4:00)
                let ge = self.energy_flow(b, g, eco, ge, kept);
                drop(_m5);
                let _m6 = TimeOnDrop::new(self, "mex.note");
                let v = gain * kept + ge - paid - rebuild - risk - idle - guard_m;
                // (its metal kept, its energy, and what it costs in metal: the extractor, its rebuild, the builder at risk and the
                // yield stopped while it goes up - each priced below at the same price as its metal)
                mexes.push((
                    out.len(),
                    gm * kept,
                    ge,
                    // (the builder's risk is its priced value, metal at pM and energy at pE, as `idle` is: back to
                    // metal before the price below, or it counts pM twice - rs269 f=6285 a Construction Bot's walk
                    // to (1976,632) read `risk=2058` against its 1352 metal kept, every free middle spot below
                    // zero at pM=13.77, and Energy Converters went up with metal stalled at 4.0 from 3:00 to 9:00)
                    paid + rebuild + (risk + idle) / eco.p_m.max(f32::EPSILON) + guard_m,
                    left,
                ));
                // (its face is in metal: the builder's risk and its idle time back to metal, as above)
                let face = (gm + energy_rate(d, g) * eco.e_floor) * kept
                    - paid
                    - rebuild
                    - (risk + idle) / eco.p_m.max(f32::EPSILON)
                    - guard_m;
                let note = format!("[up={} gm={gm:.1} kept={kept:.0}/{left:.0} safe={safe:.0} held={held:.2} back={back:.0} won={won:.2} met={spot_met:.2} tw={} risk={risk:.0} arr={arrive:.0} raid={:.1}{guard_note}]", old.is_some() as u8, towered as u8, raid_s.iter().map(|r| r.1).sum::<f32>());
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
                });
            }
            // an extractor is weighed by this kind alone: its spots priced, the option is done with
            return Then::NextOption;
        }
        Then::NextKind
    }
}
