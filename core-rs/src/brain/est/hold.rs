//! What a spot or a lab holds against the raids that can come: an extractor's facts, the share of the game it
//! stands, and what a lost spot costs to take back.

use crate::brain::FrameMeet;
use crate::brain::army::Force;
use crate::brain::econ::{TimeOnDrop, seconds};
use crate::brain::Brain;
use crate::defs::Def;
use crate::game::{Game, Vec3};

impl Brain {
    /// `raid_first`, the same for every builder this frame (it reads the enemies seen, the clock and their base): asked
    /// once a site and frame, not by each builder's tower and extractor jobs again (rs265 decide 20:00:
    /// `tower.raid=4617/585933`)
    /// `spot_held` with no frame and no builder, kept for the frame: every builder weighs the same spots against the
    /// same raid (rs266 31:00: `mex.held=14036/11981` ms a game minute for 65 constructors)
    #[allow(clippy::too_many_arguments)]
    pub fn spot_held_memo(
        &self,
        at: Vec3,
        mex: &Def,
        raid: &[(i32, f32)],
        raid_hp: f32,
        whole: f32,
        guard: Option<&Def>,
    ) -> f32 {
        let by_kind = by_kind(raid);
        let raid = &by_kind[..];
        let key: crate::brain::HeldKey = (
            at.x.to_bits(),
            at.z.to_bits(),
            mex.id,
            raid.iter().map(|&(k, w)| (k, w.to_bits())).collect(),
            raid_hp.to_bits(),
        );
        // `whole` is the answer only where nothing of theirs comes or stands there, so it is no key: kept as NaN for
        // "no fight" and read as `whole` here. Keyed by it, every unit built or lost moved the share and every spot's
        // hold was worked out again (v1a01 replayed, 18:00: `held.def` 14,427 a game minute, `memo.held_miss` 7,324)
        // and the tower beside it is no key either: it adds its force to ours and nothing else, so each tower a builder
        // can put up is a sum on the one working-out of the spot's hold. Keyed by it, every tower was the hold worked out
        // again, 2,098 of 3,879 misses a game minute (v1a42 replayed, 13:00)
        let p = self.memo(&self.held_cache, key, "memo.held_miss", None, || {
            self.spot_held_parts(at, mex, raid, raid_hp, None, None).map(std::rc::Rc::new)
        });
        match p {
            Some(p) => p.with(self, guard),
            None => whole,
        }
    }

    /// `spot_held` for a frame with `frame` (its health as the raid comes, its gain a second) put up by an unarmed builder,
    /// kept until a hold news: a frame not begun when the raid is there has no health whoever comes to build it, so every
    /// builder of one kind has the same answer. Worked out per builder and pick, and for spots worth nothing anyway,
    /// `held.def` was 30,289 over v1a42 replayed to 21:00, 23,670 kept so
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn frame_held_memo(&self, at: Vec3, d: &Def, raid: &[(i32, f32)], raid_hp: f32, whole: f32, frame: FrameMeet) -> f32 {
        let raid = by_kind(raid);
        let key: crate::brain::HeldKey =
            (at.x.to_bits(), at.z.to_bits(), d.id, raid.iter().map(|&(k, w)| (k, w.to_bits())).collect(), raid_hp.to_bits());
        let key = (key, [frame.h0, frame.grow, frame.meet, frame.lead].map(f32::to_bits));
        let p = self.memo(&self.frame_cache, key, "memo.frame_miss", None, || {
            self.spot_held_parts(at, d, &raid, raid_hp, Some(frame), None).map(std::rc::Rc::new)
        });
        p.map_or(whole, |p| p.with(self, None))
    }

    /// What a spot holds for an extractor `d` put up by a builder of kind `b` this update, whoever the builder is: the
    /// towers over it, their defenders there, the raid that first comes, the share held, won back, its record, the
    /// builder's own hold, when the first raider can be there and the hold with each tower `b` can put beside it.
    /// `whole`: the share held without it (`spot_hold`); NaN to keep it unknown, so `held`, `won` and `own` are NaN where it
    /// is the answer (no fight there) and the reader puts the share in (`job_mex`, whose facts outlive the share)
    #[allow(clippy::too_many_arguments)]
    pub fn mex_facts_at(
        &self,
        g: &Game,
        at: Vec3,
        b: &Def,
        d: &Def,
        ready: f32,
        raider: f32,
        whole: f32,
    ) -> crate::brain::MexFacts {
        // a spot inside the reach of an enemy tower we have seen is theirs from the start: what goes up there,
        // and the builder putting it up, is under fire at once (rs068: armamex@4312,1832 by a Twin Guard, the
        // army sent to defend it lost 17 Pawns, 9 to the tower)
        // - the extractor's own cover, not its builder's: a gun that can't hit the builder still kills what it puts up.
        // Asked of the builder, a Construction Aircraft read every spot under a Punisher (corpun, reach 1245, ground
        // only) as open, `tw=0 held=0.98`, and put up 8 extractors there in 16 s steps, each killed (sim rc6b
        // f=26551-27878, Punisher #4109 at (5904,688); the churn stop at 15:29). The builder's own cover is `own` below
        let _m1 = TimeOnDrop::new(self, "mex.cover");
        let towered = self.tower_covers(at, d);
        let builder_towered = self.tower_covers(at, b);
        // and where their defenders already stand (their base, their commander, a tower over it), it is never
        // safe for a moment: the raid's trip from their base is not what we meet there (rs111: Construction
        // Bots sent to BARb's own corner, `mex:armmex@32,1952 v=8925 held=0.00 won=0.62`, as if it were
        // ours until a raid walked out)
        let guarded = !self.defenders(at, 0.0).is_empty();
        drop(_m1);
        let _m2 = TimeOnDrop::new(self, "mex.held");
        // the raid as it stands when it can first be there (raid_by)
        let (raid, raid_hp, arrive) =
            self.raid_aimed(g, at, ready, raider, || self.raid_first_memo(g, at, ready, raider));
        // held too by the army our plan's labs make by the time the raid comes (`plan_held`), as the constructor's stream
        // reads it: without it the commander's own extractor 95 s from their first raider read `held=0.00` against one
        // Tick, a Sentry paired with it at 0:37 and another at 1:31, the energy they cost not in the Solars, and the
        // plant at 2:19 (sim gateR; same-map winners: no tower, the plant at 1:09-1:21). NaN (no fight) stays unknown
        let held = if towered {
            0.0
        } else {
            let h = self.spot_held_memo(at, d, &raid, raid_hp, whole, None);
            if h.is_nan() { h } else { h.max(self.plan_held(g, &raid, arrive)) }
        };
        // a spot the raid takes is not lost for good: our army comes back to it, wins it at its share against
        // the raid and the extractor goes up again - the income runs again from then, for a second extractor's
        // cost (rs070: `mex:armmex@904,2296 v=8 [kept=8/555 held=0.00]` 1027 from our start, with nobody
        // there; extractors stopped at 11 from 8:19 while the army stood forward)
        // won back against the raid as it stands by the time we are there: it has grown meanwhile
        // (under a tower of theirs: the whole time left, read by the pick)
        let (back, won) = if towered {
            (0.0, 0.0)
        } else {
            let key = (at.x.to_bits(), at.z.to_bits(), ready.to_bits(), raider.to_bits(), held.to_bits());
            self.memo(&self.back_cache, key, "memo.back_miss", (0.0, 0.0), || {
                // when our last fighter is there: the last of the walks the hold's own fight was worked out from, not the
                // whole retake with its force and strength thrown away (v1a42 replayed, 14:00: each `rt.*` part 942)
                let back = match self.spot_fight(at, &raid, raid_hp) {
                    Some(f) if raid_hp > 0.0 => f.walk.last().map_or(0.0, |w| w.0),
                    _ => self.retake_memo(at, &raid, held).0,
                };
                let _rb = TimeOnDrop::new(self, "rt.raid_by");
                let later = self.raid_by(g, at, arrive + back, self.their_first());
                drop(_rb);
                (back, self.retake_memo(at, &later, held).1)
            })
        };
        drop(_m2);
        let _m3 = TimeOnDrop::new(self, "mex.life");
        let life = self.spot_life(g, at, d);
        drop(_m3);
        // or with a tower of ours beside it: a player who takes a spot the raid comes to puts a tower by it
        // within seconds (the Hooked winner 1415ee6a: extractor (1104,688) at 3:50, Sentries (944,592) and
        // (960,736) at 4:10 and 4:28; extractor (80,1952) at 7:27, Sentries (80,1840) and (144,1808) by 7:46;
        // f2b2c46a held the middle with towers at (1696-1760,1200-1408) from 2:47). Valued alone the spot read
        // lost and a tower guarded nothing until it stood, so neither went up: rs262 held one extractor for 20 of
        // 29 minutes, the best spot (1096,632) `held=0.00 won=0.11-0.18 raid=16-22` while 1415ee6a's spot was
        // the same. The pair is weighed: the extractor is held at the extractor's share until the tower
        // stands, at the share with the tower after, for the tower's metal and the part of it the raid kills
        let _m4 = TimeOnDrop::new(self, "mex.pair");
        let mut towers = Vec::new();
        if !towered && held < 1.0 && raid_hp > 0.0 {
            for t in b.options.iter().filter_map(|&i| self.def(i)).filter(|t| {
                !t.mobile && !t.factory && !t.builder && !t.is_mex() && t.is_armed() && t.range_ground > 0.0
            }) {
                towers.push(t.id);
            }
        }
        drop(_m4);
        // the builder's own hold: the extractor may be hidden from them (a Twilight, cloaked), the builder
        // putting it up is not (rs111: `mex:armamex@32,1952 v=18024 [held=1.00 won=0.64 risk=0]`, the plain
        // extractor at the same spot `held=0.00`)
        let own = if builder_towered { 0.0 } else { self.spot_held_memo(at, b, &raid, raid_hp, whole, None) };
        // the builder is at risk too: for the part of its trip and build a raider can already be there, it
        // is lost at the enemy's share (rs038: 5 of 9 Construction Bots died at far extractors by 5:00)
        // (here the one from their base; one we see comes when it is this spot's turn, which hangs on when the builder is
        // there, so each builder's pick asks it: `raid_turn`, `job_mex`)
        let reach = self.raid_home(at, ready, raider);
        crate::brain::MexFacts { towered, guarded, raid, raid_hp, arrive, held, back, won, life, own, reach, towers }
    }

    /// Whether `u` of def `ud` can hold a spot at `at` against `them`: a fighter is sent there and stays, but the commander
    /// works elsewhere and holds it only against raiders that cannot open its reach while it walks there (the rescue's
    /// `stays`, rs218): a faster one sees it coming, leaves and comes back once it has gone. Counted against every raid,
    /// the commander held and won back every far spot, `armck=14.9` over `armham=4.4` at 1:25 and three Construction
    /// Bots before a second fighter, while the rescue itself declined the Incisor at the middle (`armtide worth=0`) and
    /// it took the Tidal and our one extractor (rs263 f=2550, f=3795)
    pub(crate) fn holds_spot(&self, from: Vec3, ud: &Def, at: Vec3, them: &[(i32, f32)]) -> bool {
        if !ud.commander {
            return true;
        }
        let walk = self.walk_own(ud, from, at, ud.range_ground);
        them.iter()
            .filter_map(|&(id, _)| self.def(id))
            .filter(|rd| rd.mobile)
            .all(|rd| (rd.speed - ud.speed).max(0.0) * walk <= ud.range_ground)
    }

    /// The share of a spot our plan's army holds when their raid comes, `arrive` seconds from now: the fighters the plan's
    /// lab has made by then (`plan_army`: from when it turns to the army, at its pace), and the standing labs at theirs
    /// from when the plan was made, against the raid's metal, by the
    /// square law, as the plan's own `kept_of` keeps a building beyond the commander. Without it a spot read only what
    /// stands now: the Vehicle Plant done with the commander alone weighed every spot a constructor could take as lost
    /// to the first raid for good (`held=0 won=0 kept=0`, 65 spots, sim gateN f=2625), the constructor at -0.7 against a
    /// Rover's 38, and the plan's Solars, left for the constructor the plan counted on, had no builder: energy empty
    /// 2:01-2:40, the first Construction Vehicle at 2:43 (same-map winners: one at 1:31-1:46 after one or two Rovers).
    /// 0 with no plan, or no raid
    pub(crate) fn plan_held(&self, g: &Game, raid: &[(i32, f32)], arrive: f32) -> f32 {
        let Some((from, pace, stand, set)) = self.plan_army.get() else {
            return 0.0;
        };
        let theirs: f32 = raid.iter().filter_map(|&(k, n)| self.def(k).map(|d| d.cost_m * n)).sum();
        if theirs <= 0.0 {
            return 0.0;
        }
        let at = seconds(g.frame) + arrive;
        let ours = pace * (at - from).max(0.0) + stand * (at - set).max(0.0);
        crate::brain::army::share(ours, theirs)
    }

    /// `retake` kept until a hold news (`retake_cache`, `memo::Forget::HoldNews`): it reads what `spot_held` reads - our
    /// fighters, what of theirs stands there, the raid (its key, by kind) - and the share held (its key). Asked anew at
    /// each update by each builder's extractor facts (`back_cache`) and at each spot news by each lab's constructor value,
    /// it was worked out 1,300-3,200 times a game minute, the most counted part after the hold (`rt.*`, v1a42 replayed to
    /// 21:00)
    pub(crate) fn retake_memo(&self, at: Vec3, raid: &[(i32, f32)], whole: f32) -> (f32, f32) {
        let raid = by_kind(raid);
        let key: crate::brain::HeldKey =
            (at.x.to_bits(), at.z.to_bits(), 0, raid.iter().map(|&(k, w)| (k, w.to_bits())).collect(), whole.to_bits());
        if let Some(v) = self.kept(&self.retake_cache, &key) {
            return v;
        }
        let v = self.retake(at, &raid, whole);
        self.keep(&self.retake_cache, key, v);
        v
    }

    /// When a spot the raid has taken is ours again: the seconds until the last of our ground fighters (and the commander)
    /// is there, and the share the lot of them wins against the raid.
    pub(crate) fn retake(&self, at: Vec3, raid: &[(i32, f32)], whole: f32) -> (f32, f32) {
        // before any raider is known the spot is won back at the share the held part uses: what we have at home against
        // their force - not for certain (rs083: `won=1.00` with no fighter of ours, so every spot was kept in full and the
        // lab made Construction Bots, army 0 at 3:00 against BARb's 266; swing at 4:00)
        let _r1 = TimeOnDrop::new(self, "rt.hold");
        let mut t: f32 = 0.0;
        // the fighters that hold the spot, found once for both the time and the fight (each walk asked every unit again)
        let mut holding: Vec<&Def> = Vec::new();
        let lists = self.own_lists();
        for &(pos, ud) in &lists.fighters {
            let Some(ud) = self.def(ud) else { continue };
            if !self.holds_spot(pos, ud, at, raid) {
                continue;
            }
            holding.push(ud);
            t = t.max(self.walk_own(ud, pos, at, ud.range_ground));
        }
        // what we meet there: the raid, and what of theirs holds the place by the time we arrive
        drop(_r1);
        let _r2 = TimeOnDrop::new(self, "rt.def");
        let mut them = raid.to_vec();
        them.extend(self.defenders(at, t));
        drop(_r2);
        if them.is_empty() {
            return (0.0, whole);
        }
        let _r3 = TimeOnDrop::new(self, "rt.force");
        // the holders weighed as the one group they are, each kind once (`force_of`): summed a unit at a time, every
        // one read as a lone walker under the whole raid's fire (v1a49: 35 Pawns read 642 against 13 Grunts)
        let units: Vec<(i32, f32)> = holding.iter().map(|ud| (ud.id, 1.0)).collect();
        let have = self.force_of(&units, &them);
        drop(_r3);
        let _r4 = TimeOnDrop::new(self, "rt.str");
        let en = self.raid_strength(&them);
        (t, crate::brain::army::share(have.strength(), en))
    }

    /// The share of a raid on an extractor at `at` that we win: what reaches it before the raid has killed it (our
    /// fighters in time, the towers whose reach covers it) against the raid. A spot by the army or a tower is held; one
    /// where nothing of ours can be in time is the raid's once it comes - the army's share against their whole army is
    /// no help to an extractor it can't reach (rs066: every spot got the army's share alike, 24 Construction Bots died
    /// and 50 extractors were lost to Grunts at spots far from the army, `mex:armmex@2616,4600 v=11789`). `whole` is the
    /// share used before any raider is known.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn spot_held(
        &self,
        at: Vec3,
        mex: &Def,
        raid: &[(i32, f32)],
        raid_hp: f32,
        whole: f32,
        frame: Option<FrameMeet>,
        builder: Option<i32>,
        guard: Option<&Def>,
    ) -> f32 {
        match self.spot_held_parts(at, mex, raid, raid_hp, frame, builder) {
            Some(p) => p.with(self, guard),
            None => whole,
        }
    }

    /// `spot_held` without the tower we would put beside it: what of ours gets there in time, their raid's strength and
    /// the raid with what of theirs stands there; None where there is nothing to fight. A tower adds its own force to
    /// ours and nothing else (it stands at the spot from the start), so the holds with each tower a builder can put up
    /// are one working-out and a sum each (`HeldParts::with`)
    pub(crate) fn spot_held_parts(
        &self,
        at: Vec3,
        mex: &Def,
        raid: &[(i32, f32)],
        raid_hp: f32,
        frame: Option<FrameMeet>,
        builder: Option<i32>,
    ) -> Option<crate::brain::HeldParts> {
        let fight = self.spot_fight(at, raid, raid_hp)?;
        let them = &fight.them;
        let dps = self.force_of(them, &[(mex.id, 1.0)]).dps.max(f32::EPSILON);
        // a frame is not the building: its health rises with its build progress (engine rule), from what it has when the
        // raid comes, at `health / build time` a second while it is built; it dies once the raid's damage outruns that
        // (rs139 12:00: `lab:armlab ... won=0.92` read at the lab's full health with Gators 183 away; three Bot Lab frames at
        // (1696,1328) killed in 3 s, 11 of 12 lab frames and 12 of 14 Advanced Solars lost unfinished 10:00-16:00)
        let t_kill = match frame {
            Some(f) if dps > f.grow => f.h0 / (dps - f.grow),
            _ => mex.health / dps,
        };
        // and from the moment the raid shows: our fighters move once it comes into our sight or radar (`warning`); a
        // frame has no sight of its own until it stands
        // - never longer than the raid still needs: one that stands there already has been seen all the time it will be
        // (as the home's raid has it, econ.rs `warned`). Sim wh1 f=20388: a Gator 43 from the spot on our radar, our
        // nearest fighter 845 away, the radar's whole circle counted as its notice: `frame=0.81`, killed as it was begun
        let own = if frame.is_some() { 0.0 } else { mex.los };
        let seen = fight.notice(fight.cover.max(own));
        let t_kill = t_kill + frame.map_or(seen, |f| seen.min(f.meet));
        let _h2 = TimeOnDrop::new(self, "held.fit");
        // those of our fighters in time: the first of them by their walk, each such group's force worked out once
        let n = fight.walk.partition_point(|w| w.0 <= t_kill);
        let known = fight.group.borrow().iter().find(|x| x.0 == n).map(|x| x.1);
        let mut have = known.unwrap_or_else(|| {
            let units: Vec<(i32, f32)> = fight.walk[..n].iter().map(|w| (w.1, 1.0)).collect();
            let f = self.force_of(&units, them);
            fight.group.borrow_mut().push((n, f));
            f
        });
        drop(_h2);
        // the frame's own builder stands at it while it builds (an order to build walks it there), so an armed one is
        // there whatever its way now: counted from where it stood when weighing, the commander about to walk to the
        // pond read as 1043 away and every Tidal frame there `won=0.00` (rs258 f=1080 `energy:armtide@1576,1016
        // [frame_risk=227 won=0.00]`), while the Hooked winner on our start built two there with its commander at
        // 0:54 and 1:20 (1415ee.. TM_SlickLikeVik, d_unit armtide done_f)
        if let Some((_, ud)) = builder
            .and_then(|id| self.world.own.get(&id))
            .and_then(|u| self.def(u.def).map(|ud| (u, ud)))
            .filter(|(u, ud)| {
                ud.is_armed()
                    && !ud.flies
                    && self.walk_own(ud, u.pos, at, ud.range_ground)
                        > t_kill
            })
        {
            let f = self.force_of(&[(ud.id, 1.0)], &them);
            have = Force {
                dps: have.dps + f.dps,
                hp: have.hp + f.hp,
            };
        }
        have = Force { dps: have.dps + fight.towers.dps, hp: have.hp + fight.towers.hp };
        let race = frame.map(|f| (f, dps, fight.hp));
        Some(crate::brain::HeldParts { have, en: fight.en, them: them.clone(), race })
    }

    /// What a radar of reach `reach` at `pos`, standing in `up` seconds, keeps of ours by its warning: the raid from their
    /// base we don't see goes through our buildings one after another (`raid_route`), and at each our fighters have the
    /// seconds between its showing and the building's death to come (`spot_held_parts`). The metal it destroys on that way
    /// with the eyes we have and the radars `radars` (standing, or another builder's job), less the metal with this one too.
    /// One raid, so what is left of it after a stop goes on to the next: each building weighed for itself counted one
    /// raider once a building. Not counted, the radar was worth only the army it sees pass: 468 metal at 2:24 while the
    /// same Brain gave the warning of a standing radar to every building it weighed; it was planned next and an extractor
    /// put before it at every new constructor, and the first one stood at 4:52 (sim cal4_5 f=2837-7323, the noradar stop;
    /// 7 of the 16 games cal4_1-16; the same-map winners' first radar 2.6-3.8 min, runs/replays.db)
    pub(crate) fn warn_gain(&self, g: &Game, pos: Vec3, reach: f32, up: f32, h: f32, (ready, raider): (f32, f32), radars: &[(Vec3, f32)]) -> f32 {
        let raid = self.raid_kinds();
        let raid_hp: f32 = raid.iter().filter_map(|&(i, w)| self.def(i).map(|d| w * d.health)).sum();
        let ours: Vec<(Vec3, &Def)> =
            self.world.own.values().filter(|o| o.done).filter_map(|o| self.def(o.def).filter(|d| !d.mobile).map(|d| (o.pos, d))).collect();
        let route = self.raid_route(g, ready, raider);
        let Some((speed, kinds, legs)) = route.first() else { return 0.0 };
        // the share of the raid still alive, with the eyes there are and with this one
        let (mut without, mut with, mut gain) = (1.0f32, 1.0f32, 0.0f32);
        for w in legs.windows(2) {
            let (_, t, r, gap) = w[0];
            let at = w[1].0;
            // the second it has the building in reach; past the horizon nothing is weighed
            let _ = gap;
            let come = t + self.walk_kinds(kinds, w[0].0, at, r, *speed);
            if come >= h {
                break;
            }
            let Some(&(_, bd)) = ours.iter().find(|o| o.0.d2(&at) < f32::EPSILON) else { continue };
            let Some(fight) = self.spot_fight(at, &raid, raid_hp) else { continue };
            let dies = bd.health / self.force_of(&fight.them, &[(bd.id, 1.0)]).dps.max(f32::EPSILON);
            let seen = radars.iter().map(|&(p, r)| r - p.d2(&at)).fold(fight.cover.max(bd.los), f32::max);
            let held = |cover: f32| {
                let notice = fight.notice(cover);
                let n = fight.walk.partition_point(|w| w.0 <= dies + notice);
                let known = fight.group.borrow().iter().find(|x| x.0 == n).map(|x| x.1);
                let f = known.unwrap_or_else(|| {
                    let units: Vec<(i32, f32)> = fight.walk[..n].iter().map(|w| (w.1, 1.0)).collect();
                    let f = self.force_of(&units, &fight.them);
                    fight.group.borrow_mut().push((n, f));
                    f
                });
                let f = Force { dps: f.dps + fight.towers.dps, hp: f.hp + fight.towers.hp };
                crate::brain::army::share(f.strength(), fight.en)
            };
            let h0 = held(seen);
            // a radar not up yet when the raid comes warns of nothing
            let h1 = if come >= up { held(seen.max(reach - pos.d2(&at))) } else { h0 };
            // what stands there: its value and what it makes over the time left (as a tower's `worth`)
            let spot = if bd.is_mex() {
                self.spots.iter().map(|s| (s.pos.d2(&at), s.metal)).min_by(|x, y| x.0.total_cmp(&y.0)).map_or(0.0, |x| x.1)
            } else {
                0.0
            };
            let ev = self.defs.e_per_m;
            let makes = spot * bd.extracts + crate::brain::econ::energy_rate(bd, g).max(0.0) / ev.max(f32::EPSILON);
            let stake = bd.value(ev) + makes * (h - come);
            gain += (without * (1.0 - h0) - with * (1.0 - h1)) * stake;
            without *= 1.0 - h0;
            with *= 1.0 - h1;
        }
        gain.max(0.0)
    }

    /// The fight at `at` against `raid`, whatever of ours stands or goes up there and whoever builds it: the raid with what
    /// of theirs is there already, their strength, our towers that reach it, what we see of it coming and when each of our
    /// fighters can be there. None where there is nothing to fight. Kept until a hold news: an extractor, the builder
    /// putting it up, its frame and a Moho over it are the one fight, and only their health and the time they last differ.
    /// Worked out for each of them, and for each builder's walk to it since a frame is weighed by its race with the raid,
    /// it was the most counted part of a replay (v1a42 to 21:00: `held.*` 4,087 a minute each at 14:00)
    fn spot_fight(&self, at: Vec3, raid: &[(i32, f32)], raid_hp: f32) -> Option<std::rc::Rc<crate::brain::SpotFight>> {
        let raid = if raid_hp > 0.0 { by_kind(raid) } else { Vec::new() };
        let key: crate::brain::HeldKey =
            (at.x.to_bits(), at.z.to_bits(), 0, raid.iter().map(|&(k, w)| (k, w.to_bits())).collect(), 0);
        if let Some(v) = self.kept(&self.fight_cache, &key) {
            return v;
        }
        // wherever the raid stands, what of theirs is there already: an extractor under their tower or by their
        // commander dies to it however soon our fighters come
        // - and what of theirs gets there before our first fighter can: until then the place is theirs to take. Counted
        // only where it stood already, their army 400 from a site was no part of its fight: Construction Vehicle #1868
        // sent to a Radar Tower at (3696,2352) beside 3 Levelers, 4 Brutes and an Incisor at (4000,1900) read `b_risk=0
        // b_won=1.00` while the hunt found `no win with 7 of 7` against them, and was sent to 4 builds in 23 s under
        // their fire, none finished (sim gy2 f=19923-21334, the unfinished stop at 11:51)
        let _h1 = TimeOnDrop::new(self, "held.def");
        let lists = self.own_lists();
        let first = lists
            .fighters
            .iter()
            .filter_map(|&(pos, ud)| self.def(ud).map(|ud| self.walk_own(ud, pos, at, ud.range_ground)))
            .fold(f32::INFINITY, f32::min);
        // with no fighter of ours there is no answer to wait for: what stands there already, as before any was made
        let first = if first.is_finite() { first } else { 0.0 };
        let mut them = raid;
        them.extend(self.defenders(at, first));
        drop(_h1);
        if them.is_empty() {
            self.keep(&self.fight_cache, key, None);
            return None;
        }
        let _h3 = TimeOnDrop::new(self, "held.towers");
        let reach = self.raid_reach(&them);
        let stand = self.raider_stand(at, reach, None);
        let mut towers = Force { dps: 0.0, hp: 0.0 };
        for &(qpos, qd) in &lists.towers {
            let Some(qd) = self.def(qd) else { continue };
            // where the raider stands to fire on it, not the spot itself (raider_stand; rs237)
            if qpos.d2(&stand) <= qd.range_ground {
                towers = Force { dps: towers.dps + self.dps_vs(qd, &them), hp: towers.hp + qd.health };
            }
        }
        drop(_h3);
        let _h4 = TimeOnDrop::new(self, "held.en");
        let en = self.raid_strength(&them);
        drop(_h4);
        let _h5 = TimeOnDrop::new(self, "held.walk");
        let mut walk: Vec<(f32, i32)> = lists
            .fighters
            .iter()
            .filter_map(|&(pos, ud)| self.def(ud).map(|ud| (pos, ud)))
            .filter(|&(pos, ud)| self.holds_spot(pos, ud, at, &them))
            .map(|(pos, ud)| (self.walk_own(ud, pos, at, ud.range_ground), ud.id))
            .collect();
        walk.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let hp = them.iter().filter_map(|&(k, n)| self.def(k).map(|d| d.health * n)).sum();
        // each kind's own reach and speed: the raid is one of the kinds it can be (`raid_kinds`), each for its share
        let kinds: Vec<(f32, f32, f32)> = them
            .iter()
            .filter_map(|&(k, n)| self.def(k).map(|d| (d, n)))
            .filter(|(d, _)| d.range_ground > 0.0 && d.speed > 0.0)
            .map(|(d, n)| (d.range_ground, d.speed, n))
            .collect();
        let cover = lists.eyes.iter().map(|&(p, r)| r - p.d2(&at)).fold(0.0, f32::max);
        drop(_h5);
        let v = Some(std::rc::Rc::new(crate::brain::SpotFight {
            them: them.into(),
            hp,
            en,
            towers,
            cover,
            reach,
            kinds,
            walk,
            group: Default::default(),
        }));
        self.keep(&self.fight_cache, key, v.clone());
        v
    }

    /// The share of a raid on a standing lab at `at` that we win: what of ours is there before the raid has killed it -
    /// our fighters from where they stand, the commander from home (where it works once the lab is up), our first
    /// fighter from the lab while we have none (first_guard), and the towers that cover it - against the raid
    /// (spot_held, with the commander where it will be)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lab_held(
        &self,
        g: &Game,
        at: Vec3,
        lab: &Def,
        raid: &[(i32, f32)],
        raid_hp: f32,
        whole: f32,
        reach: f32,
    ) -> f32 {
        let there = self.defenders(at, 0.0);
        if (raid.is_empty() || raid_hp <= 0.0) && there.is_empty() {
            return whole;
        }
        let mut them = if raid_hp > 0.0 {
            raid.to_vec()
        } else {
            Vec::new()
        };
        them.extend(there);
        let t_kill = lab.health / self.force_of(&them, &[(lab.id, 1.0)]).dps.max(f32::EPSILON)
            + self.warning(at, lab.los, &them).min(reach);
        let mut fighter = false;
        // the fighters in time, weighed as one group (`force_of`)
        let mut units: Vec<(i32, f32)> = Vec::new();
        for &(pos, ud) in &self.own_lists().fighters {
            let Some(ud) = self.def(ud) else { continue };
            let from = if ud.commander { self.home } else { pos };
            if self.walk_own(ud, from, at, ud.range_ground) <= t_kill {
                units.push((ud.id, 1.0));
                fighter |= !ud.commander;
            }
        }
        let mut have = self.force_of(&units, &them);
        if !fighter {
            if let Some((gd, k)) = self.guards_by(g, at, reach + t_kill) {
                let f = self.force_of(&[(gd, k)], &them);
                have = Force {
                    dps: have.dps + f.dps,
                    hp: have.hp + f.hp,
                };
            }
        }
        let stand = self.raider_stand(at, self.raid_reach(&them), None);
        for &(qpos, qd) in &self.own_lists().towers {
            let Some(qd) = self.def(qd) else { continue };
            // where the raider stands to fire on it, not the spot itself (raider_stand; rs237)
            if qpos.d2(&stand) <= qd.range_ground {
                have = Force {
                    dps: have.dps + self.dps_vs(qd, &them),
                    hp: have.hp + qd.health,
                };
            }
        }
        let en = self.raid_strength(&them);
        crate::brain::army::share(have.strength(), en)
    }

    /// `spot_hold_now` read once per pick clock (`pick_clock`): (our share held at the spots, the speed their
    /// raid walks at, the seconds until their first fighter can be out). Kept for this frame and for the frame the pick
    /// under way began on, so a pick cut short and taken up again reads the same answer
    pub fn spot_hold(&self, g: &Game) -> (f32, f32, f32) {
        // read once a frame, and a pick cut short keeps the one it began with (`pick_clock`): read anew at each attempt,
        // the enemies seen between moved the share, every spot's held memo missed again and the pick never ended
        // (rs275 replayed, 15:00: no pick in the minute, a builder's pick dropped after 686 attempts over 762 frames,
        // each re-missing 36-247 `memo.held`)
        // kept for this frame and for the frame the pick under way began on, no other (the army asks it between attempts)
        let at = self.pick_clock(g.frame);
        if let Some(&v) = self.hold_seen.borrow().get(&at) {
            return v;
        }
        let v = self.spot_hold_now(g);
        let begun = self.pick_cut.map(|_| self.pick_frame.get());
        let mut c = self.hold_seen.borrow_mut();
        c.retain(|&f, _| f == g.frame || Some(f) == begun);
        c.insert(at, v);
        v
    }

    /// What the spots are worth to us against their raids, worked out now: our share of the fight between the army at home
    /// (the commander with it) and theirs (`army::share`), the speed their raid walks at (`raid_kinds`),
    /// and the seconds before their first fighter can be out (0 once an armed enemy mobile is seen; else their quickest
    /// lab and fighter (`their_first`) less the clock at the pick's start)
    pub(crate) fn spot_hold_now(&self, g: &Game) -> (f32, f32, f32) {
        // what the armies fight over is kept in our share once the enemy's raiders can be there: a spot is safe for as
        // long as their raid needs from their base (`raid_speed`), then holds our share of its income
        // (our commander stands at home and fights for it as a unit of the army does: a raid on the spots by the base meets
        // it too)
        let home = self.home_mix();
        let held = crate::brain::army::share(
            self.force_of(&home, &self.enemy_mix()).strength(),
            self.enemy_force().strength(),
        );
        let raider = self.raid_speed(&self.raid_kinds());
        // and they have no raider before their commander has put up a lab and the lab has made one (the clock tells a
        // player as much): the quickest lab a commander builds, plus their quickest ground fighter from it, from the
        // start - until an armed enemy is seen
        let armed_seen = self.world.enemies.values().any(|e| {
            self.def(e.def)
                .is_some_and(|d| d.is_armed() && !d.builder && d.mobile)
        });
        let ready = if armed_seen {
            0.0
        } else {
            // at the frame the pick began (`pick_clock`): a key of the raid memo, by the frame now it changed each frame
            // and a pick cut short found none of its raids again (rs273 replayed: no pick in the first 2 minutes,
            // `memo.raid_miss=38522` a minute)
            (self.their_first() - seconds(self.pick_clock(g.frame))).max(0.0)
        };
        (held, raider, ready)
    }
}

/// The raid as what it is, each kind once with its count, by kind: the hold and the retake read it as one force
/// (`force_of`, `raid_strength`, `raid_reach`), never by its order. As raid_by lists it, a unit at a time in the order
/// their ids fall, the same raid came as a new question whenever another unit's walk crossed the time asked: 20,300 of
/// 41,600 misses were a new list of kinds at the same spot (v1a42 replayed to 21:00)
fn by_kind(raid: &[(i32, f32)]) -> Vec<(i32, f32)> {
    let mut by_kind: Vec<(i32, f32)> = Vec::with_capacity(raid.len());
    for &(k, w) in raid {
        match by_kind.iter_mut().find(|x| x.0 == k) {
            Some(x) => x.1 += w,
            None => by_kind.push((k, w)),
        }
    }
    by_kind.sort_by_key(|x| x.0);
    by_kind
}
