//! Who can raid where, and when: their raiders' walks to our ground, the first of them to arrive, the defenders
//! that reach it in time, and the strength they meet.

use crate::brain::army::Force;
use crate::brain::econ::{RaidWay, TimeOnDrop, footprint_half, seconds};
use crate::brain::{Brain, FPS};
use crate::defs::Def;
use crate::game::{Game, Vec3};

impl Brain {
    /// A spot in their start box that their commander could have reached and put an extractor on by now, and that none
    /// of ours sees free this moment: a player takes it as theirs - the opponent's start metal is the first thing it
    /// builds (rs119: from 3:28 to 5:27 our builders' top pick was `armmex@32,1952`, BARb's start spot, `held=0.00`,
    /// 65 picks; three Construction Bots died on the way and constructors fell from 6 to 2)
    pub fn theirs_unseen(&self, g: &Game, at: Vec3) -> bool {
        let Some(r) = self
            .setup
            .boxes
            .iter()
            .find(|(&a, _)| a != g.ally)
            .map(|(_, r)| *r)
        else {
            return false;
        };
        if at.x < r.x0 || at.x > r.x1 || at.z < r.z0 || at.z > r.z1 {
            return false;
        }
        let Some(c) = self.def(self.their_com) else {
            return false;
        };
        // their extractor: the quickest one their commander builds
        let build = c
            .options
            .iter()
            .filter_map(|&i| self.def(i))
            .filter(|d| d.is_mex())
            .map(|d| d.build_time / c.build_speed.max(f32::EPSILON))
            .fold(f32::INFINITY, f32::min);
        let walk =
            (self.enemy_home.d2(&at) - c.build_distance).max(0.0) / c.speed.max(f32::EPSILON);
        if g.frame as f32 / FPS < walk + build {
            return false;
        }
        !self
            .world
            .own
            .values()
            .any(|o| self.def(o.def).is_some_and(|d| o.pos.d2(&at) <= d.los))
    }

    /// Where a raider of reach `r` stands to hit `target`: the first point of its way in (`path`, from their base) within
    /// its reach of the target, or with no way known, the target moved by its reach toward their base. A tower guards a
    /// building only if it reaches that point: the raider never has to come nearer (rs237: our Sentries at (2304,1312)
    /// and (2336,1472), 321 and 400 behind the middle extractor (1984,1280) on our side, read it covered at reach 430;
    /// Gators (reach 230) killed it from the west 6 times 2:01-11:58. The Hooked winner 1415ee6a put its Sentry at
    /// (1696,1104) at 0:39, on the raiders' side of its middle extractor (2048,1344), where they stand to fire)
    pub fn raider_stand(&self, target: Vec3, r: f32, path: Option<&[Vec3]>) -> Vec3 {
        if let Some(p) = path.and_then(|p| p.iter().find(|x| x.d2(&target) <= r)) {
            return *p;
        }
        let to = self.enemy_home.sub(&target);
        let n = to.len2();
        if n <= r {
            return self.enemy_home;
        }
        target.add(&to.scale(r / n))
    }

    /// The reach a raid fires from: its longest-reaching ground weapon (the raider stops at its own reach)
    pub fn raid_reach(&self, raid: &[(i32, f32)]) -> f32 {
        raid.iter()
            .filter_map(|&(i, _)| self.def(i))
            .map(|d| d.range_ground)
            .fold(0.0, f32::max)
    }

    /// Whether an enemy tower we have seen (still standing as far as we know) reaches `p` against `u`.
    pub fn tower_covers(&self, p: Vec3, u: &Def) -> bool {
        // to the building's edge, not its middle: the shot lands anywhere on its footprint (8 elmos a footprint square,
        // engine fact) (rs141 3:11-3:43: a Guard heard 442 from the Tidal sites, reach 435, `tw=0`; 11 Tidal frames killed
        // in 1-10 s each)
        let edge = if u.mobile {
            0.0
        } else {
            (u.xsize.max(u.zsize) * 4) as f32
        };
        self.world.enemies.values().any(|e| {
            self.def(e.def).is_some_and(|t| {
                !t.mobile
                    && t.is_armed()
                    && self.defs.dps(t, u) > 0.0
                    && e.pos.d2(&p)
                        <= t.range_ground
                            .max(self.world.hit_reach.get(&e.id).copied().unwrap_or(0.0))
                            + edge
            })
        })
    }

    /// What of theirs fights for `at` within `t` seconds besides the raid on our side: their towers whose reach covers it,
    /// their armed units on their side that get there in time (from where last seen), and their commander - from its last
    /// known place, or before it was seen from their start, where a player knows it stands (rs110 on Hooked: our commander
    /// sent for the extractor on BARb's own corner, `mex:armmex@32,1952 ... held=0.00 won=1.00`, their army 0 but their
    /// commander and a Guard there; it died to the Guard at 7:41 with our army 735 against 0)
    pub fn defenders(&self, at: Vec3, t: f32) -> Vec<(i32, f32)> {
        let mut out = Vec::new();
        let mut com_known = false;
        for e in self.world.enemies.values() {
            let Some(d) = self.def(e.def).filter(|d| d.is_armed() && !d.flies) else {
                continue;
            };
            // a mobile one out of our sight and radar is not where we saw it: it is in the army we place below
            if d.mobile && !(e.los || e.radar) {
                continue;
            }
            com_known |= d.commander;
            let ours = e.pos.d2(&self.home) < e.pos.d2(&self.enemy_home);
            let reach = if d.mobile {
                !ours && (e.pos.d2(&at) - d.range_ground).max(0.0) / d.speed.max(f32::EPSILON) <= t
            } else {
                e.pos.d2(&at) <= d.range_ground
            };
            if reach {
                out.push((e.def, 1.0));
            }
        }
        if !com_known {
            if let Some(c) = self.def(self.their_com) {
                if (self.enemy_home.d2(&at) - c.range_ground).max(0.0) / c.speed.max(f32::EPSILON)
                    <= t
                {
                    out.push((c.id, 1.0));
                }
            }
        }
        // and the part of their army we have not seen stands where it comes from, their base, as a player takes it: what
        // they made and we never saw is between their labs and us, not nowhere (rs112: BARb's own corner (32,1952) read
        // unguarded with only its commander and Grunts there, last seen elsewhere - `mex:armmex@32,1952 v=19322
        // held=0.00`, the commander's top pick five times, 10 Construction Bots lost in BARb's half)
        let ctx = self.enemy_ctx();
        let total: f32 = ctx
            .scaled
            .iter()
            .filter_map(|&(u, w)| self.def(u).map(|d| w * d.cost_m))
            .sum();
        if ctx.unknown_m > 0.0 && total > 0.0 {
            let share = (ctx.unknown_m / total).min(1.0);
            for &(u, w) in &ctx.scaled {
                let Some(d) = self.def(u).filter(|d| !d.flies) else {
                    continue;
                };
                if (self.enemy_home.d2(&at) - d.range_ground).max(0.0) / d.speed.max(f32::EPSILON)
                    <= t
                {
                    out.push((u, w * share));
                }
            }
        }
        out
    }

    /// When their first ground fighter can be out, in seconds of the game: the quickest lab a commander builds, then
    /// their quickest ground fighter from it (the clock tells a player as much; our commander's options and build power
    /// stand for theirs). A build runs only as fast as its energy comes: the lab draws its energy cost over its build,
    /// and past the energy the game starts us with, a commander's own make pays it - unless it puts up energy first, which
    /// is what a player does and takes as long: the lab done no sooner than its energy beyond the start is made. Charged
    /// build time alone it read 0:24, every spot raided from 1:00 on (rs168 raid_check: 119-221 metal at the middle at
    /// 1:00-1:30 against 0-26); BARb's lab stood at 1:04-1:20 after an extractor and three Solars, its first fighter at
    /// 1:20-1:28 (rs167-rs169 deep capture). That is the soonest the game allows, not when a player has it: the
    /// starting store pays for a lab at 0:25 and leaves the commander no income, and no player does it (rs170: `ready=25`,
    /// every spot raided from 0:25, four Sentries before the lab at 4:05; BARb's lab at 1:14). A player reads the
    /// opponent's opening by their own: they face the same choice, so their lab stands no sooner than our best order puts
    /// ours (`plan_lab`, the order search), and their first fighter one build after it.
    /// Before our first plan there is no such clock, and the physical floor stood in: `ready=25` at 0:00 made every spot
    /// read raided, the first plan put the lab first (0:31, no extractor before it) and that lab became their clock, a
    /// fixed point of its own making (gate11 raid_check: their first fighter forecast at the middle by 0:50, in truth
    /// 1:30; the winners on Comet Catcher put three extractors and two energy before the lab at 1:17). A player's first
    /// plan is drawn with nothing of theirs able to come yet, and the lab it puts is the clock from then on.
    pub fn their_first(&self) -> f32 {
        self.their_first_physical().max(
            self.plan_lab
                .get()
                .map_or(f32::INFINITY, |lab| lab + self.their_unit_secs()),
        )
    }

    /// The speed of the fighter `their_unit_secs` times: their first raid walks at its own pace. Walked at their fastest
    /// ground fighter's of any lab (a hovercraft's), the first Grunt crossed Comet Catcher in 28 s and the plan met
    /// it at 1:31 (vs110 replayed, sim op113 f=196: `army_from=91`, their first fighter at 63 s; in truth a Grunt at our
    /// extractor at 2:02)
    pub(crate) fn their_first_speed(&self) -> f32 {
        self.their_coms()
            .into_iter()
            .flat_map(|c| c.options.iter())
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                    .map(move |d| (d.build_time / l.build_speed.max(f32::EPSILON), d.speed))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(0.0, |x| x.1)
    }

    /// The fighter `their_unit_secs` times: their quickest ground fighter to build, their first raid.
    pub(crate) fn their_first_def(&self) -> Option<&Def> {
        self.their_coms()
            .into_iter()
            .flat_map(|c| c.options.iter())
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                    .map(move |d| (d.build_time / l.build_speed.max(f32::EPSILON), d))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }

    /// Every ground fighter the labs their commander builds can make: what their first raids are made of.
    pub(crate) fn their_first_labs(&self) -> Vec<&Def> {
        let mut v: Vec<&Def> = self
            .their_coms()
            .into_iter()
            .flat_map(|c| c.options.iter())
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
            })
            .collect();
        v.sort_by_key(|d| d.id);
        v.dedup_by_key(|d| d.id);
        v
    }

    /// Their quickest ground fighter's build time at their quickest lab.
    pub(crate) fn their_unit_secs(&self) -> f32 {
        let coms = self.their_coms();
        if coms.is_empty() {
            return 0.0;
        }
        coms.into_iter()
            .flat_map(|c| c.options.iter())
            .filter_map(|&l| self.def(l))
            .filter(|l| l.factory && l.build_speed > 0.0)
            .flat_map(|l| {
                self.their_t1
                    .iter()
                    .filter_map(|&i| self.def(i))
                    .filter(move |d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                    .map(move |d| d.build_time / l.build_speed.max(f32::EPSILON))
            })
            .fold(f32::MAX, f32::min)
    }

    /// The soonest their lab and first fighter can be, by build time and the energy beyond the start alone: the lab's
    /// and the fighter's both, the fighter being paid from the same commander's make once the start is spent (charged
    /// the lab's alone, a plant on the starting store read its first fighter at 0:25+; vs109, our own plant at 0:22 on
    /// that store, its first fighter at 2:00, the energy empty from 0:30)
    pub(crate) fn their_first_physical(&self) -> f32 {
        let unit = |l: &Def| {
            self.their_t1
                .iter()
                .filter_map(|&i| self.def(i))
                .filter(|d| self.is_fighter(d) && !d.flies && l.options.contains(&d.id))
                .map(|d| (d.build_time / l.build_speed.max(f32::EPSILON), d.cost_e))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap_or((f32::MAX, 0.0))
        };
        let coms = self.their_coms();
        if coms.is_empty() {
            return 0.0;
        }
        coms.into_iter()
            .flat_map(|c| {
                c.options
                    .iter()
                    .filter_map(|&l| self.def(l))
                    .filter(|l| l.factory && l.build_speed > 0.0)
                    .map(move |l| (c, l))
            })
            .map(|(c, l)| {
                let (secs, unit_e) = unit(l);
                let built = l.build_time / c.build_speed.max(f32::EPSILON) + secs;
                let paid = (l.cost_e + unit_e - self.start_e).max(0.0) / c.make_e.max(f32::EPSILON);
                built.max(paid)
            })
            .fold(f32::MAX, f32::min)
    }

    /// The commanders their first lab can come from: theirs once known (the setup, the engine's side, or seen), else
    /// every starting commander of the game, their raid as soon as any of them can make it (`Brain::new`)
    pub(crate) fn their_coms(&self) -> Vec<&Def> {
        match self.def(self.their_com) {
            Some(c) => vec![c],
            None => self.start_coms.iter().filter_map(|&c| self.def(c)).collect(),
        }
    }

    /// The raid that can stand at `at` within `t` seconds: every fighter of theirs that can be there by then, and what
    /// it is. Checked against the truth by tools/raid_check.py on the `[ANV-RAID]` line (owner, 2026-12-01: "nothing is
    /// to be left unmodelled, always have feedback"); rs167 set the parts:
    /// - each armed ground unit of theirs we know of, by its walk from where it was last seen less the ground it may
    ///   have covered since. Their commander too, from their start while never seen (building there until then): it is their
    ///   strongest unit early and it walks (rs167: their commander on our half from 3:00, `c` in raid_check, killed the second Bot Lab at 5:09;
    ///   counted only while in sight, the model read our commander alone as winning every spot back, `won=1.00`);
    /// - what their labs have made and we haven't seen, on the game clock: a lab up and its first fighter out `first`
    ///   seconds into the game (spot_hold's clock, a player's too), then fighter metal as fast as the lab's build power
    ///   and their metal (theirs taken as ours while unseen, the horizon's premise) let it, less the fighters we know of
    ///   and those we killed. Counted from now instead, every forecast began again at none (rs167 `[ANV-RAID]` 1:00-4:30:
    ///   `+0:0.0` each time with one or two of theirs on our half);
    /// - made as the kinds of fighter we have seen them make, the fastest while none is seen. As the fastest always, the
    ///   metal was right and the count three times too high, scouts our commander beats (rs167: forecast 15.6 by +120 s,
    ///   five 120-metal fighters in truth).
    pub fn raid_by(&self, g: &Game, at: Vec3, t: f32, first: f32) -> Vec<(i32, f32)> {
        let now = seconds(g.frame);
        let fastest = self
            .their_options()
            .into_iter()
            .filter_map(|i| self.def(i))
            .filter(|d| !d.flies)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        let walk_to = |d: &Def, from: Vec3, unsure: f32| {
            (from.d2(&at) - d.range_ground - unsure).max(0.0) / d.speed.max(f32::EPSILON)
        };
        let mut out: Vec<(i32, f32)> = Vec::new();
        // each known enemy's walk here doesn't depend on the time asked: worked out once a frame and place
        // (`raid_by_base`), only compared with `t` at each call
        let key = (at.x.to_bits(), at.z.to_bits());
        let base = match self.raid_by_base.get(g.frame as i64, &key) {
            Some(b) => b,
            None => {
                let mut walks: Vec<(i32, f32)> = Vec::new();
                let mut known_m = 0.0;
                let mut kinds: Vec<(i32, f32)> = Vec::new();
                let mut com_known = false;
                for e in self.world.enemies.values() {
                    let Some(d) = self
                        .def(e.def)
                        .filter(|d| d.mobile && d.is_armed() && (!d.builder || d.commander) && !d.flies)
                    else {
                        continue;
                    };
                    com_known |= d.commander;
                    if !d.commander {
                        known_m += d.cost_m;
                        match kinds.iter_mut().find(|k| k.0 == d.id) {
                            Some(k) => k.1 += 1.0,
                            None => kinds.push((d.id, 1.0)),
                        }
                    }
                    walks.push((e.def, walk_to(d, e.pos, e.uncertainty(&self.defs, g.frame, fastest))));
                }
                let b = std::rc::Rc::new((walks, known_m, kinds, com_known));
                self.raid_by_base.put(key, b.clone());
                b
            }
        };
        for &(def, w) in &base.0 {
            if w <= t {
                out.push((def, 1.0));
            }
        }
        let (known_m, mut kinds, com_known) = (base.1, base.2.clone(), base.3);
        if !com_known {
            if let Some(c) = self.def(self.their_com) {
                // never seen: at their start now, building there (a commander builds its base first) and walking from
                // there. Walking since the game began, it stood at every spot by the time a raid did and no spot was
                // held (rs169 decide: `armck=-0.192` at 1:16); raid_check had it forecast and not there 15-17 times in a
                // game against 4 times there (rs167, rs168)
                // - and building its base means walking its route, place to place (their_com_route, as the start reads
                // it): from home straight at every site we weigh, their commander stood at the pond by 0:30 and every
                // Tidal there read as lost (rs224 f=630: `energy:armtide@1576,1016 [frame_risk=270 won=0.00]`,
                // `[ANV-RAID] +30:1.0/26c` - the `c` their commander), so the commander built a Radar and the lab at home
                // while the start had been chosen for the pond; in truth BARb's commander built at its corner start
                // planned again only once their base is read past their commander's build reach from where it was
                // planned: a start within its reach builds what that one would (start.rs `grid`). Planned again at every
                // move of the base's estimate (a lab's centroid, buildings weighed by cost), it was ~9500 path queries
                // on one frame (rs273 replayed 9:22: `path=38/9488`, `path@walk_s=146528` in the 10:00 minute)
                let stale = self
                    .their_route
                    .borrow()
                    .as_ref()
                    .is_none_or(|r| r.0.d2(&self.enemy_home) > c.build_distance);
                if stale {
                    let r = self.their_com_route(g, self.enemy_home);
                    *self.their_route.borrow_mut() = Some((self.enemy_home, r));
                }
                let route = self.their_route.borrow();
                let route = route.as_ref().map_or(&[][..], |r| &r.1[..]);
                let when = now + t;
                let there = match route.iter().position(|r| r.1 > when) {
                    // still on its route: building at its last place, or walking to the next
                    Some(k) => {
                        let last = if k == 0 {
                            self.enemy_home
                        } else {
                            route[k - 1].0
                        };
                        walk_to(c, last, 0.0) <= 0.0 || walk_to(c, route[k].0, 0.0) <= 0.0
                    }
                    // done with it (or none): free to walk from its last place since
                    None => match route.last() {
                        Some(&(last, done)) => walk_to(c, last, 0.0) <= when - done,
                        None => walk_to(c, self.enemy_home, 0.0) <= t,
                    },
                };
                if there {
                    out.push((c.id, 1.0));
                }
            }
        }
        // the unseen: what they make, by the kinds seen (by count) - those we killed too: counted only while alive, the
        // forecast went back to Rascals once the Grunt that showed their Bot Lab died (rs171 spectator: `corfav` expected
        // from 1:42 to the end against Grunts) - else their fastest ground fighter
        for (&id, &n) in &self.world.killed_kinds {
            if self.def(id).is_some_and(|d| !d.flies) {
                match kinds.iter_mut().find(|k| k.0 == id) {
                    Some(k) => k.1 += n,
                    None => kinds.push((id, n)),
                }
            }
        }
        if kinds.is_empty() {
            if let Some(r) = self
                .their_options()
                .into_iter()
                .filter_map(|i| self.def(i))
                .filter(|d| self.is_fighter(d) && !d.flies)
                .max_by(|a, b| a.speed.total_cmp(&b.speed))
            {
                kinds.push((r.id, 1.0));
            }
        }
        let n_k: f32 = kinds.iter().map(|k| k.1).sum::<f32>().max(f32::EPSILON);
        let mix: Vec<(&Def, f32)> = kinds
            .iter()
            .filter_map(|&(i, n)| self.def(i).map(|d| (d, n / n_k)))
            .collect();
        let unit_m: f32 = mix.iter().map(|(d, w)| w * d.cost_m).sum();
        let unit_bt: f32 = mix.iter().map(|(d, w)| w * d.build_time).sum();
        let slowest = mix
            .iter()
            .map(|(d, _)| d.speed)
            .fold(f32::INFINITY, f32::min);
        if unit_m > 0.0 && slowest.is_finite() {
            // the lab that makes it soonest: the quickest a commander puts up (our commander's options, as spot_hold reads)
            let lab_bp = self
                .def(self.our_com)
                .map(|c| {
                    c.options
                        .iter()
                        .filter_map(|&l| self.def(l))
                        .filter(|l| l.factory)
                        .map(|l| l.build_speed)
                        .fold(0.0, f32::max)
                })
                .unwrap_or(0.0);
            // fighter metal a second: the rate they have shown, the fighter metal seen and killed over the time since their
            // first could be out. Before any is seen that is none beyond the first (the one that can be out, the raid a
            // player guards against blind). Priced at the most their lab and metal can make while none was seen, the
            // forecast put 119-221 metal of raiders at the middle at 1:00-1:30 against 0-26 in truth (rs168 raid_check),
            // every spot read raided and a Construction Bot from the lab was worth less than its cost (rs169 decide:
            // `armck=-0.438` at 1:16, a Pawn made instead); and a lab bound after one was seen read 12 fighters by 2:00
            // against 2 (their lab made constructors too, rs167)
            let shown = known_m + self.world.killed_army_m;
            let one = unit_bt / lab_bp.max(f32::EPSILON);
            let rate_m = shown / (now - first).max(one);
            // - but what we have not seen is not none: a lab, once its first fighter is out, makes one build of its own
            // choice (a constructor, as ours does) and then fighters as fast as its build power and their income (ours,
            // the horizon's premise) let it. With the rate shown alone, one Rascal stood for their whole raid until a
            // unit was seen, `+120:1.0/26` at 1:25 while the army read `enemy=389`; one Pawn beat that, every second
            // fighter read `raid=55-120`, and the lab made three Construction Bots before an Incisor took the middle at
            // 2:05 (rs263 f=2550). BARb's true army 43-146 at 2:00 and 120-386 at 3:00 (rs259-rs263 `[HARNESS] stats`);
            // the full rate from `first` read 119-221 by 1:30 against 0-26 (rs168), which the one build of its own sets.
            // The lab keeps taking turns: a build of its own choice, then a fighter, its time and metal shared between the
            // two; the whole of it read 243 by 2:00 and 446 by 3:00 against BARb's 120 and 240 (rs263 decide f=1800, the
            // truth 2 metal a second of fighters on 7.2 income)
            let turns = 2.0;
            let blind_rate = (unit_m / one.max(f32::EPSILON)).min(g.income(g.res_m)) / turns;
            let blind_from = one;
            // made by the time it must leave to be here: the first at `first`, the rest at rate_m (none before the first's
            // build began - the count through the arrivals, as in the order search)
            let walk = at.d2(&self.enemy_home) / slowest.max(f32::EPSILON);
            // none before the first is out: with no rate shown, `unit_m + 0` stood the first at every spot from 0:00 whatever
            // `first` said (rs170 spectator: `held=0.00 raid=1.0` at the corner extractor at 0:00, four Sentries before
            // the lab)
            let left = now + t - walk - first;
            // within a frame of none is the first itself: raid_first sets `t` to its walk after `first`, and `left` is then
            // 0 but for rounding, the side of 0 it fell on deciding whether the lab saw any raid (v1a06 in memory, f=2610 to
            // f=3750: `raid=0` on every lab pick, two Construction Bots before the first Pawn at 145 s)
            let made_m = if left < -1.0 / FPS {
                0.0
            } else {
                unit_m + (left * rate_m).max((left - blind_from).max(0.0) * blind_rate)
            };
            // a lab makes whole fighters: one not finished stands nowhere. Counted as the metal made so far, the raid grew
            // by a fraction of a fighter every frame and at every builder's arrival time, so every spot's hold was asked
            // as a new question: `held.*` 6,853 calls a game minute for 11 minutes, 41k of 65k misses on keys never seen
            // (v1a42 replayed; the gate game in memory, 20 minutes). Whole, the raid changes when one more is out
            let made_m = (made_m / unit_m).floor() * unit_m;
            let unseen = (made_m - known_m - self.world.killed_army_m).max(0.0) / unit_m;
            for (d, w) in &mix {
                if unseen * w > 0.0 {
                    out.push((d.id, unseen * w));
                }
            }
        }
        out
    }

    /// The first raid that can stand at `at`, as every reader of a spot's risk sees it (an extractor job, its builder, a
    /// tower, the lab's constructor): when it can first be there - their raider's walk from their base once a fighter of
    /// theirs can be out (`ready`, `raider` from spot_hold), or sooner where a unit of theirs already stands near - and
    /// the raid_by force standing there then, with its health. One picture for all: the lab valued constructors against
    /// the units seen on our side (`raid_mix`) while the builders it made picked spots against raid_by, so the lab and
    /// its builders read different raids at the same spot (rs168).
    pub fn raid_first(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
    ) -> (Vec<(i32, f32)>, f32, f32) {
        let arrive =
            (ready + at.d2(&self.enemy_home) / raider.max(f32::EPSILON)).min(self.foe_reach(g, at));
        self.raid_then(g, at, arrive)
    }

    /// The seconds before our first fighter can fire at `at`: an armed ground unit of ours, the commander too, from where
    /// it stands (its walk less its reach)
    pub(crate) fn ours_in(&self, at: Vec3) -> f32 {
        self.world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|d| (o, d)))
            .filter(|(_, d)| d.mobile && d.is_armed() && !d.flies && (!d.builder || d.commander))
            .map(|(o, d)| (o.pos.d2(&at) - d.range_ground).max(0.0) / d.speed.max(f32::EPSILON))
            .fold(f32::INFINITY, f32::min)
    }

    /// Their lead at `at`: the seconds their first raider has there before our first fighter can answer it
    pub(crate) fn lead_at(&self, g: &Game, at: Vec3, ready: f32, raider: f32) -> f32 {
        let arrive =
            (ready + at.d2(&self.enemy_home) / raider.max(f32::EPSILON)).min(self.foe_reach(g, at));
        self.ours_in(at) - arrive
    }

    /// Their largest lead at any building of ours, standing or a frame: where their army goes first. Once a frame
    pub(crate) fn front_lead(&self, g: &Game, ready: f32, raider: f32) -> f32 {
        let (f, v) = self.front_cache.get();
        if f == g.frame {
            return v;
        }
        let v = self
            .world
            .own
            .values()
            .filter(|o| self.def(o.def).is_some_and(|d| !d.mobile))
            .map(|o| self.lead_at(g, o.pos, ready, raider))
            .fold(f32::NEG_INFINITY, f32::max);
        self.front_cache.set((g.frame, v));
        v
    }

    /// The raid at a site we weigh (raid_first), aimed as a player aims one: their army is one force and goes first to
    /// the building of ours where it has the most time before our fighters answer. A site with less lead than that is
    /// behind our front: the raid meets the front first, and our fighters meet the raid there. Counted at every site at
    /// once, their whole army stood at each: the corner extractor (600,872) read `raid=17.4 held=0.00` at 5:40 with all 15
    /// Cortex units 5,000+ away, and 61 of 62 buildings priced under 0.25 stood through their horizon (sim self75,
    /// hold_check); the same in self74 (45 of 46). Vritrasura (#145 thread): a site past the front is the one the front
    /// can't back, whatever it is worth.
    /// Behind the front the raid is what has come there: their raiders that hit ours on our side and live
    /// (`Brain::raiders_hit`), for every reader at once (the extractor and its tower pair, the tower sites, the builder's
    /// risk). With none forecast there, v1a32's Grunt #19409 hit 9 of ours 6:30-8:29 while every site by our start read
    /// `bare=0 held=1.000` and the extractors `pair=` twice all game
    pub(crate) fn raid_aimed(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
        r: (Vec<(i32, f32)>, f32, f32),
    ) -> (Vec<(i32, f32)>, f32, f32) {
        if r.0.is_empty() || self.lead_at(g, at, ready, raider) >= self.front_lead(g, ready, raider) {
            r
        } else {
            let mut hit: Vec<(i32, f32)> = Vec::new();
            for (id, &k) in &self.raiders_hit {
                if self.world.enemies.contains_key(id) {
                    match hit.iter_mut().find(|x| x.0 == k) {
                        Some(x) => x.1 += 1.0,
                        None => hit.push((k, 1.0)),
                    }
                }
            }
            let hp = hit.iter().filter_map(|&(i, k)| self.def(i).map(|d| k * d.health)).sum();
            (hit, hp, r.2)
        }
    }

    /// `raid_first` kept by its inputs (the site, `ready`, `raider`) in `raid_first_cache`: the same site asked again for
    /// the same raid is answered from the memo (a miss counted in `memo.raid_miss`)
    pub fn raid_first_memo(
        &self,
        g: &Game,
        at: Vec3,
        ready: f32,
        raider: f32,
    ) -> (Vec<(i32, f32)>, f32, f32) {
        let key = (
            at.x.to_bits(),
            at.z.to_bits(),
            ready.to_bits(),
            raider.to_bits(),
        );
        self.memo(
            &self.raid_first_cache,
            key,
            "memo.raid_miss",
            (Vec::new(), 0.0, 0.0),
            || self.raid_first(g, at, ready, raider)
        )
    }

    /// How a raid reaching `r_raid` comes to each of our buildings, along its raid path (`raid_paths`) where it has one:
    /// the same for every tower site, worked out once per reach until a building goes up or comes down (rs265 decide
    /// 20:00: `tower.behind_miss=1054/25710` ms, every own building's stand worked out again at each site)
    pub fn raid_ways(
        &self,
        r_raid: f32,
        path_of: &crate::det::HashMap<i32, &Vec<Vec3>>,
    ) -> std::rc::Rc<Vec<RaidWay>> {
        if let Some(w) = self.raid_way_cache.peek(&r_raid.to_bits()) {
            return w;
        }
        let ways: Vec<RaidWay> = self
            .world
            .own
            .values()
            .filter_map(|q| self.def(q.def).filter(|qd| !qd.mobile).map(|qd| (q, qd)))
            .map(|(q, qd)| {
                let path = path_of.get(&q.id).map(|p| p.as_slice());
                let stand = self.raider_stand(q.pos, r_raid, path);
                let walk: Vec<Vec3> = path.map_or(Vec::new(), |p| {
                    p.iter()
                        .take_while(|x| x.d2(&q.pos) > r_raid)
                        .copied()
                        .collect()
                });
                let (mut lo, mut hi) = ((stand.x, stand.z), (stand.x, stand.z));
                for x in &walk {
                    lo = (lo.0.min(x.x), lo.1.min(x.z));
                    hi = (hi.0.max(x.x), hi.1.max(x.z));
                }
                let spot = if qd.is_mex() {
                    self.spots
                        .iter()
                        .map(|s| (s.pos.d2(&q.pos), s.metal))
                        .min_by(|x, y| x.0.total_cmp(&y.0))
                        .map_or(0.0, |x| x.1)
                } else {
                    0.0
                };
                RaidWay {
                    id: q.id,
                    spot,
                    stand,
                    walk,
                    lo,
                    hi,
                }
            })
            .collect();
        let ways = std::rc::Rc::new(ways);
        self.raid_way_cache
            .put(r_raid.to_bits(), ways.clone());
        ways
    }

    /// The raid_by force standing at `at` at `t` seconds from now, with its health
    pub fn raid_then(&self, g: &Game, at: Vec3, t: f32) -> (Vec<(i32, f32)>, f32, f32) {
        let raid = self.raid_by(g, at, t, self.their_first());
        let en = raid
            .iter()
            .filter_map(|&(i, k)| self.def(i).map(|d| k * d.health))
            .sum();
        (raid, en, t)
    }

    /// The way their raider walks from their base to each standing building of ours (the engine's path for its move
    /// type), by building id: the ground it must cross to reach it
    pub fn raid_paths(&self, g: &Game) -> Vec<(i32, Vec<Vec3>)> {
        // the ground kind whose walks the raid paths are: the one already walked while it is still in the raid (a branch kept
        // until what it rests on goes), else one whose paths are already found, else the one carrying the most of the
        // raid's metal (the towers are there to stop its force). Taken as the first in the list (their oldest live raider,
        // by id), the kind changed 21 times in vs100 and each of 10 kinds first met walked every building's path across
        // the map in one frame: 37 -> 30 -> 24 -> 6 in 27:15-28:12, 47 and 37 walks, 80 ms. The most metal alone changed 36
        // times; kept while in the raid, once (vs100 replayed: type 16, in the raid all game). The cost: the paths are one
        // ground kind's while the raid holds up to 12 (vs100 28:58), close on flat ground, apart where slopes part them
        let mut by_pt: Vec<(i32, f32, f32)> = Vec::new();
        for (d, k) in self.raid_by(g, self.home, self.horizon(g), self.their_first()) {
            let Some(d) = self.def(d).filter(|d| d.path_type >= 0) else { continue };
            match by_pt.iter_mut().find(|x| x.0 == d.path_type) {
                Some(x) => {
                    x.1 += k * d.cost_m;
                    x.2 = x.2.max(footprint_half(d));
                }
                None => by_pt.push((d.path_type, k * d.cost_m, footprint_half(d))),
            }
        }
        let raider = {
            let c = self.raid_path_cache.borrow();
            let walked: std::collections::BTreeSet<i32> = c.1.keys().map(|k| k.0).collect();
            let best = |v: &mut dyn Iterator<Item = &(i32, f32, f32)>| {
                v.max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|x| (x.0, x.2))
            };
            by_pt
                .iter()
                .find(|x| x.0 == c.0 .0 && c.0 != Default::default())
                .map(|x| (x.0, x.2))
                .or_else(|| best(&mut by_pt.iter().filter(|x| walked.contains(&x.0))))
                .or_else(|| best(&mut by_pt.iter()))
        };
        let Some((pt, half)) = raider else { return Vec::new() };
        self.raid_half.set(half);
        let mut c = self.raid_path_cache.borrow_mut();
        let key = (pt, self.enemy_home.x as i32, self.enemy_home.z as i32);
        // the walks this look and why (`[ANV-RPATH]`): (new, detour, of a kind or base let go)
        let mut why = (0usize, 0usize, 0usize);
        let (was, now) = (c.0, key);
        if c.0 != key {
            let _t = TimeOnDrop::new(self, "raid_paths.reset");
            // their base moved: every path is from elsewhere. Another raider kind: its own set is kept, and what was
            // drawn from the last kind's paths goes
            // their base moved (their labs' centroid, 1-3 times a game minute in gate17): a raider from there walks the
            // engine's way toward our base until it meets the way it walked before, and from that point on the rest of
            // that way: a shortest walk's every tail is the shortest from its start, and its every head the shortest to
            // its end. One walk asked instead of one per building: cleared whole, every path was walked again from
            // their base, 65-89 in one frame, 189 ms (gate17 replayed 19:00, `raid_paths.miss`). A path the trunk never
            // meets, or of another raider kind, is walked again
            // a raider leaves its base from where it can stand: their base read as their labs' centroid can be ground the
            // kind can't stand on, and the engine finds no path from there. Walked from it, 3,255 of 3,497 raid paths came
            // back empty and were asked again at every building gone (gate18 replayed to 23:00: from (6626,1667) path type
            // 16 found its paths and type 30 none, `trunk=0`; `path init@raid_paths.miss` 98% asked again). The way from
            // our base toward theirs, stopped within their biggest lab's footprint and the raider's own, ends where a raider
            // of the kind stands (QTPFS `badGoal`: a goal it can't reach is searched toward the nearest it can), taken
            // while that end is on their side: one walk per base and kind
            let lab_half = self
                .world
                .enemies
                .values()
                .filter_map(|e| self.def(e.def))
                .filter(|d| !d.mobile && d.factory)
                .map(footprint_half)
                .fold(0.0f32, f32::max);
            // two engine walks, one a slot (`engine_walk`): till both are in, the paths kept are read as they stand
            let kept = |c: &(_, crate::det::HashMap<(i32, i32), (Vec<Vec3>, Option<(usize, usize)>)>)| -> Vec<(i32, Vec<Vec3>)> {
                c.1.iter().filter(|(k, x)| k.0 == pt && !x.0.is_empty()).map(|(k, x)| (k.1, x.0.clone())).collect()
            };
            let from = match self.raid_from_next.get() {
                Some((k, f)) if k == key => f,
                _ => {
                    let Some(out) = self.engine_walk(g, pt, self.home, self.enemy_home, lab_half + half) else { return kept(&c) };
                    let from = out
                        .last()
                        .copied()
                        .filter(|p| out.len() >= 2 && p.d2(&self.enemy_home) < p.d2(&self.home))
                        .unwrap_or(self.enemy_home);
                    self.raid_from_next.set(Some((key, from)));
                    return kept(&c);
                }
            };
            let Some(trunk) = self.engine_walk(g, pt, from, self.home, 0.0) else { return kept(&c) };
            self.raid_from_next.set(None);
            self.raid_tail_none.set(None);
            self.raid_shut_steps.borrow_mut().clear();
            self.raid_from.set(from);
            // no way from there to our base: none to any building of ours either, as each stands on ground our builders
            // reached from it. Each asked anyway came back empty (the 3,255 above)
            self.raid_open.set(trunk.len() >= 2);
            *self.raid_trunk.borrow_mut() = trunk.clone();
            self.raid_step_blocked.borrow_mut().clear();
            // (a key let go by a building gone, `forget_ground`, is no move: the paths found stay)
            if (c.0 .1, c.0 .2) != (key.1, key.2) && c.0 != Default::default() {
                let reach = self.pt_half(pt);
                let old: Vec<((i32, i32), (Vec<Vec3>, Option<(usize, usize)>))> = c.1.drain().collect();
                for (k, (p, cut)) in old {
                    // no way from their base to ours now: no path is read while it is shut, and each kept is joined to the
                    // trunk when it opens, as at any move. Dropped here, every one was walked again whole when it opened:
                    // g8v8b t0 replayed, their base on ground apart from ours at f=25531 and back at f=26206, 26 walks in
                    // one frame, 151 ms (`raid_paths.miss`)
                    if trunk.len() < 2 {
                        c.1.insert(k, (p, cut));
                        continue;
                    }
                    // a building none was found to from a trunk that joined our base stands on ground that doesn't: wherever
                    // their base moves, none is found to it (only a building of ours gone opens it, `raid_freed`). Walked
                    // again, each empty walk searched all the ground the raider reaches before answering none: g8v8b t0
                    // replayed, their base moved at 14:33 and 19:18, 37 and 41 of 55-60 paths empty, frames of 194-216 ms
                    // (`raid_paths.miss`)
                    if k.0 == pt && p.is_empty() && cut.is_none() {
                        c.1.insert(k, (p, None));
                        continue;
                    }
                    // a building shut in its gap (no way round it, nor from the trunk to the gap's end) is one none was found
                    // to from the trunk too: kept as none, as above. Walked whole at the move, 25 of 55 in one frame, all of
                    // them empty again, 148 ms (g8v8b t0 replayed f=26206, `moved=25`)
                    if k.0 == pt && cut.is_some() && self.raid_shut.borrow().contains(&k) {
                        self.raid_shut.borrow_mut().remove(&k);
                        c.1.insert(k, (Vec::new(), None));
                        continue;
                    }
                    // (one with a detour still to walk is walked whole: its marks are for the old course's steps)
                    if k.0 != pt || p.len() < 2 || trunk.len() < 2 || cut.is_some() {
                        continue;
                    }
                    let meet = trunk.iter().enumerate().find_map(|(j, t)| {
                        let i = crate::brain::econ::path_first_near(&p, *t, reach)?;
                        // the step that passes nearest: within that step's length of the trunk's point
                        Some((j, i))
                    });
                    if let Some((j, i)) = meet {
                        let mut q: Vec<Vec3> = trunk[..=j].to_vec();
                        q.extend_from_slice(&p[i + 1..]);
                        c.1.insert(k, (q, None));
                    }
                }
            }
            c.0 = key;
            // (a shut path's course was dropped with the rest: walked again whole)
            self.raid_shut.borrow_mut().retain(|k| c.1.contains_key(k));
            self.behind_cache.clear();
            self.raid_way_cache.clear();
        }
        // a building gone opens a way to a building we found none to only when its ground joins their raider's: from the
        // trunk it is walked to once, and only if it is reached are the paths found empty walked again. Dropped at every
        // building gone, the same ~40 empty walks were asked again at each: vs104 replayed 18:00-30:00, 2,511 empty
        // walks for 162 buildings, 76 of them empty at one look and found at another as the base changed
        // the trunk's steps a building of ours now stands on (with the raider's half about it): a walk from one finds no way
        // out of it. Every tail began at the trunk's step nearest its building, and one put up on that step emptied every
        // walk from it (vs104 replayed f=27736: all 91 paths empty at one look; the tails from (1448,3724) and
        // (1544,3724), in our base, empty from 20386 on)
        let bodies: Vec<(i32, crate::brain::site::Rect2)> = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def).filter(|u| !u.mobile).map(|u| (o.id, crate::brain::site::body(u, o.pos, 0))))
            .collect();
        // under a building of ours other than `but` (the path's own target, whose last steps lie about it)
        let covered_but = |p: Vec3, but: i32| {
            let half = self.raid_half.get();
            bodies
                .iter()
                .any(|(id, r)| *id != but && p.x > r.x0 - half && p.x < r.x1 + half && p.z > r.z0 - half && p.z < r.z1 + half)
        };
        let trunk_free: Vec<bool> = self.raid_trunk.borrow().iter().map(|&p| !covered_but(p, -1)).collect();
        // the ground freed is walked to one place a look, the rest kept for the next slot (`engine_walk`): walked all at
        // once, 15 buildings lost together were 15 walks in one frame, each none, 72 ms (g8v8b t0 replayed f=31489,
        // `gone=15`). Only a path found none waits on it
        let gone: Vec<Vec3> = {
            let mut fr = self.raid_freed.borrow_mut();
            fr.dedup_by(|a, b| a.x == b.x && a.z == b.z);
            if self.raid_open.get() && (c.1.values().any(|x| x.0.is_empty()) || !self.raid_shut.borrow().is_empty()) {
                fr.pop().into_iter().collect()
            } else {
                fr.clear();
                Vec::new()
            }
        };
        let mut opened = 0usize;
        {
            for f in gone {
                let _t = TimeOnDrop::new(self, "raid_paths.miss");
                let Some(w) = self.trunk_walk(g, pt, f, &trunk_free) else {
                    self.raid_freed.borrow_mut().push(f);
                    break;
                };
                opened += 1;
                if w.len() >= 2 {
                    // a shut path walks again only its way round, one walk for every path through the gap
                    self.raid_shut.borrow_mut().clear();
                    // a path with no way round has no length to bound where freed ground can open it: any building gone
                    // on the ring that closed it can (vs105 replayed f=9376: a path kept as blocked in its gap was found
                    // again in the game, `new=1 empty=0`). Its cause is cut at the detour's ends instead (below)
                    // each found none is walked again, one a slot (`engine_walk`): all at once, most of an 8v8 base's paths
                    // were empty and every one was walked in the frame, 24 walks, 94 ms (g8v8b t0 replayed, 18:00)
                    c.1.retain(|_, x| !x.0.is_empty());
                    self.raid_shut_steps.borrow_mut().clear();
                    break;
                }
            }
        }
        let mut out = Vec::new();
        // the detours walked this look, by their ends: the paths through one gap share their steps there (spliced from
        // one trunk), and one walk round a building serves them all
        let mut ways: std::collections::BTreeMap<((i32, i32), (i32, i32)), (Vec<Vec3>, bool)> = Default::default();
        // the steps a way round came back empty from, this look: the engine answers none only when the start's own node
        // is shut (`trunk_walk`), so every other way from that step is none too, whatever its end. Asked for each end,
        // one step under a new building was walked from 7 times in one frame, each empty and each followed by the walk
        // from the trunk (v1a33 f=33961: (3328,2304) to seven buildings, `raid_paths.tail=21/21` of a 49 ms frame)
        // (kept across looks: `raid_shut_steps`)
        for o in self
            .world
            .own
            .values()
            .filter(|o| o.done && self.def(o.def).is_some_and(|d| !d.mobile && !d.is_armed()))
        {
            // a path not yet found is a walk the engine works out, charged as one (`WALK`): a raider kind seen for the
            // first time walked all 51 at once, 31 ms of one frame (rs275 replayed, 15:00, path type 30). Past the
            // frame's ceiling the pick goes on next frame (`miss_over`: the sites below are not weighed), the walks
            // found so far kept
            if self.raid_shut.borrow().contains(&(pt, o.id)) {
                continue;
            }
            let p = match c.1.get(&(pt, o.id)) {
                Some((p, None)) => p.clone(),
                kept => {
                    // (no way from their base to ours: none to this building either, but kept as none it would read as walked
                    // and found shut. Not kept, it is walked once the trunk opens: g8v8b t0 replayed, their base on ground
                    // apart from ours at 14:11, 55 paths put in as none and walked again at 14:33, 216 ms)
                    if !self.raid_open.get() {
                        continue;
                    }
                    // a course a building came near: the way round it from the last step before to the first past it
                    // (`forget_ground`), the rest kept
                    let kept = kept.filter(|x| x.0.len() >= 2).map(|x| (x.0.clone(), x.1.unwrap_or((0, x.0.len()))));
                    let key = |a: Vec3| (a.x as i32, a.z as i32);
                    let p = if let Some((old, (i, j))) = kept.as_ref().map(|(o2, c2)| (o2, *c2)).filter(|(o2, (i, _))| *i < o2.len()) {
                        // the detour's ends on steps none of our buildings covers: one put up on the trunk cut every
                        // path there, the way round it was walked from or to a step under it and came back empty, and
                        // all of them were emptied by one building (vs105 f=52066: 7 detours, 124 paths empty) and walked
                        // again whole at the next building lost (f=52081: 124 walks, 20-30 ms frames from 19:00)
                        let mut i = i;
                        while i > 0 && covered_but(old[i], o.id) {
                            i -= 1;
                        }
                        let mut j = j;
                        while j < old.len() && covered_but(old[j], o.id) {
                            j += 1;
                        }
                        let (from, to) = (old[i], if j < old.len() { old[j] } else { o.pos });
                        let k2 = (key(from), key(to));
                        let way = match ways.get(&k2) {
                            Some(w) => w.clone(),
                            None => {
                                if !self.may_miss(crate::brain::WALK) {
                                    continue;
                                }
                                why.1 += 1;
                                let _t = TimeOnDrop::new(self, "raid_paths.miss");
                                let _t2 = TimeOnDrop::new(self, "raid_paths.tail");
                                let w = if self.raid_shut_steps.borrow().contains(&k2.0) {
                                    Vec::new()
                                } else {
                                    match self.engine_walk(g, pt, from, to, 0.0) {
                                        Some(w) => w,
                                        None => continue,
                                    }
                                };
                                // a way round that comes back empty is no proof there is none: the step it starts from can
                                // stand on ground the engine blocks (a building's yard, a wreck) that our footprints don't
                                // cover. Read as none, it emptied every path through it, and the next building lost walked
                                // them all again whole and found them: vs107 replayed f=43591, the way (2176,3456) ->
                                // (1632,3762) empty for 84 paths, all 85 found by f=43861; 90-110 walks in one frame, 11
                                // times in 15:00-28:00, frames to 83 ms. The way from the trunk to the detour's end, the
                                // walk a whole path begins with, answers it once for every path through that gap
                                let r = if w.len() >= 2 {
                                    (w, false)
                                } else {
                                    self.raid_shut_steps.borrow_mut().insert(k2.0);
                                    let Some(t) = self.trunk_walk(g, pt, to, &trunk_free) else { continue };
                                    g.log(&format!(
                                        "[ANV-RPATH] f={} detour empty from ({:.0},{:.0}) to ({:.0},{:.0}): from the trunk {} steps",
                                        g.frame, from.x, from.z, to.x, to.z, t.len()
                                    ));
                                    (t, true)
                                };
                                ways.insert(k2, r.clone());
                                r
                            }
                        };
                        let (way, whole) = way;
                        if way.len() < 2 {
                            // no way round, nor from the trunk: none to the building from there either, as an unfound
                            // tail was. Its course and the gap are kept: emptied, all of them were walked again whole
                            // when a building gone opened the way (vs107 replayed f=43861: 85 walks in one frame for one
                            // gap), where one walk round the gap answers every path through it
                            c.1.insert((pt, o.id), (old.clone(), Some((i, j))));
                            self.raid_shut.borrow_mut().insert((pt, o.id));
                            continue;
                        } else if whole {
                            let mut q = way;
                            if j + 1 < old.len() {
                                q.extend_from_slice(&old[j + 1..]);
                            }
                            q
                        } else {
                            let mut q: Vec<Vec3> = old[..=i].to_vec();
                            q.extend(way.into_iter().skip(1));
                            if j + 1 < old.len() {
                                q.extend_from_slice(&old[j + 1..]);
                            }
                            q
                        }
                    } else {
                        if !self.may_miss(crate::brain::WALK) {
                            continue;
                        }
                        if was == now { why.0 += 1 } else { why.2 += 1 }
                        let _t = TimeOnDrop::new(self, "raid_paths.miss");
                        match self.trunk_walk(g, pt, o.pos, &trunk_free) {
                            Some(p) => p,
                            None => continue,
                        }
                    };
                    c.1.insert((pt, o.id), (p.clone(), None));
                    p
                }
            };
            if !p.is_empty() {
                out.push((o.id, p));
            }
        }
        if why != (0, 0, 0) || opened > 0 {
            g.log(&format!(
                "[ANV-RPATH] f={} pt={pt} walks new={} detour={} moved={} gone={opened} (was pt={} base {},{}; now base {},{}) kept={} empty={}",
                g.frame, why.0, why.1, why.2, was.0, was.1, was.2, now.1, now.2, c.1.len(),
                c.1.values().filter(|x| x.0.is_empty()).count() + self.raid_shut.borrow().len()
            ));
        }
        out
    }

    /// Their raider's way to `to`: the trunk (`raid_trunk`, their base to ours) to its step nearest `to`, then the walk
    /// from there. A shortest walk's every head is the shortest to its end, so where the way to `to` leaves the trunk it is
    /// the trunk up to there; the short walk finds the rest. Walked whole from their base, each new building was a walk
    /// across the map: 87 in one frame when the way opened, 41-42 when the tower job weighed new buildings (vs102
    /// replayed, f=29881, 27511, 52411; `raid_paths.miss` 38-49 ms a frame)
    /// None: the walk's slot is taken (`engine_walk`), asked again at the next
    fn trunk_walk(&self, g: &Game, pt: i32, to: Vec3, free: &[bool]) -> Option<Vec<Vec3>> {
        let trunk = self.raid_trunk.borrow();
        if trunk.len() < 2 {
            return self.engine_walk(g, pt, self.raid_from.get(), to, 0.0);
        }
        // (the steps up to it are the walk's head: one on our ground is passed through by a head that met it before it
        // stood, and the tail leaves from the nearest step still open)
        // A walk that comes back with no path left from a blocked step, not toward an unreachable building: the engine
        // answers none only when its search never leaves the start's node and that node is all impassable (Recoil
        // `QTPFS::PathSearch::ExecuteSearch`, `havePartPath`; a goal it can't reach still gets the way toward it,
        // `badGoal`). The trunk is where their raids walk in and where the fights were, so wrecks and an ally's buildings
        // stand on its steps, which our own footprints don't cover: read as the building unreachable, 15 of team 0's
        // paths came back empty at every building lost and were walked again at the next (v2a05 replayed 22:00-23:00,
        // `walks new=15 gone=1` 11 times, the slowest frame 49 ms). The step is marked and the walk leaves from the next
        // nearest open one: each walk with no path marks one step, so they are bounded by the trunk's steps
        //
        // Whether it is the step is asked once, from the trunk's own start: the trunk was walked from there, so that
        // node is open, and a walk from it is the whole path. Empty from there too, the fault is not the step (the
        // building has no way to it, or the world has no answer) and no step is marked: two questions. Marked step by
        // step, one building walked to from every step of the trunk, 154 questions in one frame, each empty, and 17
        // buildings asked after it (v1a42 replayed f=37231, a 34 ms frame, `raid_paths.miss=18/17`; the real games
        // marked 3 steps in a frame at most)
        let i = {
            let blocked = self.raid_step_blocked.borrow();
            (0..trunk.len())
                .filter(|&k| free.get(k).copied().unwrap_or(true) && !blocked.contains(&k))
                .min_by(|&a, &b| trunk[a].d2(&to).total_cmp(&trunk[b].d2(&to)))
        };
        // no open step left: none to it from their base either, as the trunk is their raider's own ground
        let Some(i) = i else { return Some(Vec::new()) };
        // the tail found none: the walk from the trunk's start is the next slot's, the tail not asked again
        let tkey = (to.x as i32, to.z as i32, i);
        if self.raid_tail_none.get() != Some(tkey) {
            let tail = self.engine_walk(g, pt, trunk[i], to, 0.0)?;
            if tail.len() >= 2 {
                let mut p = trunk[..=i].to_vec();
                p.extend(tail.into_iter().skip(1));
                return Some(p);
            }
            if i > 0 {
                self.raid_tail_none.set(Some(tkey));
                return None;
            }
        }
        let whole = if i > 0 { self.engine_walk(g, pt, trunk[0], to, 0.0)? } else { Vec::new() };
        self.raid_tail_none.set(None);
        if whole.len() < 2 {
            g.log(&format!(
                "[ANV-RPATH] f={} no way to ({:.0},{:.0}): none from step {i} ({:.0},{:.0}) nor from the trunk's start",
                g.frame, to.x, to.z, trunk[i].x, trunk[i].z
            ));
            return Some(Vec::new());
        }
        self.raid_step_blocked.borrow_mut().insert(i);
        g.log(&format!(
            "[ANV-RPATH] f={} step {i} ({:.0},{:.0}) blocked: no path from it to ({:.0},{:.0}); {} of {} steps blocked",
            g.frame, trunk[i].x, trunk[i].z, to.x, to.z, self.raid_step_blocked.borrow().len(), trunk.len()
        ));
        Some(whole)
    }

    /// Their `them` against our mix: the strength a spot's hold sets ours against, once a frame per raid (`en_cache`)
    pub(crate) fn raid_strength(&self, them: &[(i32, f32)]) -> f32 {
        let mix = self.our_mix();
        let bits = |v: &[(i32, f32)]| v.iter().map(|&(d, w)| (d, w.to_bits())).collect::<Vec<_>>();
        let key = (
            bits(them),
            bits(&mix),
            self.defs.e_inc.to_bits(),
            self.defs.e_sto_theirs.to_bits(),
            self.spacing_gen,
        );
        if let Some(v) = self.en_cache.get(self.stamp_of(crate::brain::memo::Forget::Frame), &key) {
            return v;
        }
        let v = self.force_of(them, &mix).strength();
        self.en_cache.put(key, v);
        v
    }

    /// Our ground fighters (the commander among them) that reach `at` within `t` seconds, as a force against `them`.
    /// The seconds between a raid on `at` coming into our sight or radar and its first shot: the radius around `at` that
    /// we surely see (each eye's radius less its distance; `own` the building's own sight once it stands), less the
    /// raid's reach, at its fastest raider's speed. A player answers a raid from the moment it shows; counted only from
    /// its first shot, every place away from the army read as lost (sim self70 4:00: the Construction Turret by our lab
    /// `place=0.00` with no raid within 950 of it until 8:00; self71: 13 extractors before 10:00 priced 0.04, 3
    /// buildings lost all game)
    pub fn warning(&self, at: Vec3, own: f32, them: &[(i32, f32)]) -> f32 {
        let cover = self
            .own_lists()
            .eyes
            .iter()
            .map(|&(p, r)| r - p.d2(&at))
            .fold(own, f32::max);
        let fast = them
            .iter()
            .filter_map(|&(i, _)| self.def(i))
            .filter(|d| d.range_ground > 0.0)
            .map(|d| d.speed)
            .fold(0.0, f32::max);
        if fast <= 0.0 {
            return 0.0;
        }
        (cover - self.raid_reach(them)).max(0.0) / fast
    }

    /// Our fighters that can be within their ground reach of `at` in `t` seconds (straight line less reach, at their
    /// speed) and hold it against `them` (`holds_spot`), weighed as one group against `them` (`force_of`)
    pub fn fighters_in_time(&self, at: Vec3, t: f32, them: &[(i32, f32)]) -> Force {
        let have: Force;
        // the fighters in time, weighed as the one group they are (`force_of`), each kind once
        let mut units: Vec<(i32, f32)> = Vec::new();
        let lists = self.own_lists();
        for &(pos, ud) in &lists.fighters {
            let Some(ud) = self.def(ud) else { continue };
            if (pos.d2(&at) - ud.range_ground).max(0.0) / ud.speed.max(f32::EPSILON) <= t
                && self.holds_spot(pos, ud, at, them)
            {
                units.push((ud.id, 1.0));
            }
        }
        have = self.force_of(&units, them);
        have
    }
}
