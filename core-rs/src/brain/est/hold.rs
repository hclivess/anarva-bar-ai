//! What a spot or a lab holds against the raids that can come: an extractor's facts, the share of the game it
//! stands, and what a lost spot costs to take back.

use crate::brain::FrameMeet;
use crate::brain::army::Force;
use crate::brain::econ::{TimeOnDrop, seconds};
use crate::brain::Brain;
use crate::defs::Def;
use crate::game::{Game, Vec3};

/// One kind of our ground fighters on one piece of ground (`clump`), as a spot reads it (`Brain::muster`): the seconds
/// until the spot is in its reach, its def and how many stand there
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mustered {
    pub secs: f32,
    pub def: i32,
    pub n: u32,
}

/// Whether the walks of our fighters to the spots are worked out again (`Brain::muster`): at a hold news, as what reads
/// them is, and once they are 10 s old, as the fighters have walked on (owner, 2026-12-11: "you are allowed to redecide
/// every 10 seconds max")
fn muster_due(began: Option<(i32, i64)>, hold: i64, now: i32) -> bool {
    began.is_none_or(|(at, was)| was != hold || now - at >= crate::brain::army::REDECIDE_FRAMES)
}

/// `units` as `at` reads them. `len` gives a walk's length, asked once for each move type and piece of ground: kinds of one
/// move type on one piece walk one way, to within the piece's width, and only their speed and reach differ. One that has
/// `at` in reach walks nothing
fn mustered(units: &[(Vec3, &Def, u32)], at: Vec3, mut len: impl FnMut(&Def, Vec3) -> f32) -> Vec<Mustered> {
    let mut walked: crate::det::HashMap<(i32, i32, i32), f32> = Default::default();
    units
        .iter()
        .map(|&(p, d, n)| {
            let secs = if p.d2(&at) <= d.range_ground {
                0.0
            } else if d.speed <= 0.0 {
                f32::INFINITY
            } else {
                let l = *walked.entry(crate::brain::clump(d.path_type, p)).or_insert_with(|| len(d, p));
                // along: `l` is the ground walk's own length, asked by `len` (`Brain::muster` gives `walk_len`)
                (l - d.range_ground).max(0.0) / d.speed
            };
            Mustered { secs, def: d.id, n }
        })
        .collect()
}

/// Whether the armed builder of a frame, `walk` seconds from it, is missing from the fighters counted there within `t_kill`
/// seconds: it is not there in time by its way now, or it is of a kind that holds no spot against this raid (`holds`)
fn left_out(walk: f32, t_kill: f32, holds: bool) -> bool {
    walk > t_kill || !holds
}

#[cfg(test)]
mod left_out_tests {
    use super::left_out;

    /// v1a232 T1, 3:11: the commander beside its Vehicle Plant, a Tick there it can't catch: in no list, so it is added. The
    /// opposites: one that holds the spot and is there in time is counted already, never twice; one still on its way is added
    #[test]
    fn a_commander_at_its_own_frame_is_in_the_fight_for_it() {
        assert!(left_out(0.0, 5.0, false));
        assert!(!left_out(0.0, 5.0, true));
        assert!(left_out(9.0, 5.0, true));
    }
}

#[cfg(test)]
mod muster_tests {
    use super::*;

    /// a fighter of one move type, with its own speed and reach
    fn kind(id: i32, path_type: i32, speed: f32, range_ground: f32) -> Def {
        Def { id, path_type, speed, range_ground, ..Default::default() }
    }

    /// a place on flat ground
    fn at(x: f32, z: f32) -> Vec3 {
        Vec3 { x, y: 0.0, z }
    }

    /// Two kinds of one move type on one piece of ground are one walk, each at its own speed and reach
    #[test]
    fn one_piece_of_ground_walks_once() {
        let (a, b) = (kind(1, 3, 50.0, 200.0), kind(2, 3, 100.0, 400.0));
        let mut asked = 0;
        let m = mustered(&[(at(10.0, 10.0), &a, 4), (at(20.0, 10.0), &b, 1)], at(1000.0, 10.0), |_, _| {
            asked += 1;
            1200.0
        });
        assert_eq!(asked, 1);
        assert_eq!(m, [Mustered { secs: 20.0, def: 1, n: 4 }, Mustered { secs: 8.0, def: 2, n: 1 }]);
    }

    /// The opposite: another move type or another piece finds its own way, and one with the spot in reach walks nothing
    #[test]
    fn other_ways_are_walked_for_themselves() {
        let (a, b) = (kind(1, 3, 50.0, 200.0), kind(2, 4, 50.0, 200.0));
        let mut asked = 0;
        let far = at(5000.0, 10.0);
        let m = mustered(&[(at(10.0, 10.0), &a, 1), (at(10.0, 10.0), &b, 1), (at(2000.0, 10.0), &a, 1), (at(4900.0, 10.0), &a, 1)], far, |d, p| {
            asked += 1;
            p.d2(&far) + d.path_type as f32
        });
        assert_eq!(asked, 3);
        assert_eq!(m[3].secs, 0.0);
        assert!(m[0].secs != m[1].secs && m[2].secs < m[0].secs);
    }

    /// Walked again at a hold news or 10 s on, and at nothing else
    #[test]
    fn a_muster_is_walked_again_as_the_fighters_move() {
        assert!(muster_due(None, 1, 0));
        assert!(!muster_due(Some((900, 1)), 1, 1199));
        assert!(muster_due(Some((900, 1)), 1, 1200));
        assert!(muster_due(Some((900, 1)), 2, 901));
    }
}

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
            if h.is_nan() { h } else { h.max(self.plan_held(g, &raid, arrive, 0.0)) }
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

    /// How long each piece of our ground fighters (and the commander) walks until `at` is in its reach: worked out once a
    /// place for the muster round, whatever raid is weighed there (`spot_fight`, `retake`), one walk for each move type and
    /// piece of ground (`mustered`). Those two keep their answers by the raid too, and each new raid at a spot walked all
    /// our fighters there again: 846,136 walks of `retake` and 362,681 of `spot_fight` in 31 minutes, of 5.6 million in
    /// all, though `retake` asked for about 10,100 places in 10 s windows (v1a80 replayed, n38). Read once by each asker
    /// (`ask.muster`)
    #[track_caller]
    fn muster(&self, at: Vec3) -> std::rc::Rc<[Mustered]> {
        self.tally("ask.muster");
        let (hold, now) = (self.hold_news.get().0, (self.now * crate::brain::FPS) as i32);
        let (r, began) = self.muster_round.get();
        if muster_due(began, hold, now) {
            self.muster_round.set((r + 1, Some((now, hold))));
        }
        let (stamp, key) = (self.muster_round.get().0, (at.x.to_bits(), at.z.to_bits()));
        if let Some(m) = self.musters.get(stamp, &key) {
            return m;
        }
        let lists = self.own_lists();
        let units: Vec<(Vec3, &Def, u32)> =
            lists.clumps.iter().filter_map(|&(p, d, n)| self.def(d).map(|d| (p, d, n))).collect();
        let m: std::rc::Rc<[Mustered]> = mustered(&units, at, |d, from| self.walk_len(d, from, at)).into();
        self.keep(&self.musters, key, m.clone());
        m
    }

    /// Whether a unit of def `ud`, `walk` seconds from a spot, can hold it against `them`: a fighter is sent there and stays, but the commander
    /// works elsewhere and holds it only against raiders that cannot open its reach while it walks there (the rescue's
    /// `stays`, rs218): a faster one sees it coming, leaves and comes back once it has gone. Counted against every raid,
    /// the commander held and won back every far spot, `armck=14.9` over `armham=4.4` at 1:25 and three Construction
    /// Bots before a second fighter, while the rescue itself declined the Incisor at the middle (`armtide worth=0`) and
    /// it took the Tidal and our one extractor (rs263 f=2550, f=3795)
    pub(crate) fn holds_spot(&self, walk: f32, ud: &Def, them: &[(i32, f32)]) -> bool {
        if !ud.commander {
            return true;
        }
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
    /// 0 with no plan, or no raid. `con`: the seconds a constructor being weighed takes its lab, 0 for a builder's own spot;
    /// those already given are booked (`con_booked`)
    pub(crate) fn plan_held(&self, g: &Game, raid: &[(i32, f32)], arrive: f32, con: f32) -> f32 {
        let Some(army) = self.plan_army.get() else {
            return 0.0;
        };
        let theirs: f32 = raid.iter().filter_map(|&(k, n)| self.def(k).map(|d| d.cost_m * n)).sum();
        if theirs <= 0.0 {
            return 0.0;
        }
        let now = seconds(g.frame);
        let mut cons = self.plan_cons.borrow().clone();
        if con > 0.0 {
            cons.push((now, con, self.lab_share()));
        }
        crate::brain::army::share(army_by(army, &cons, now + arrive), theirs)
    }

    /// One lab's part of what our standing labs make, each taken as making as much as another
    pub(crate) fn lab_share(&self) -> f32 {
        let labs = self.world.own.values().filter(|o| o.done && self.def(o.def).is_some_and(|d| d.factory && !d.mobile)).count();
        1.0 / labs.max(1) as f32
    }

    /// A constructor given to a lab, begun at the game second `from` and `secs` long: booked against the plan's army
    /// (`plan_cons`), and the ones done before the forecast in force was made let go
    pub(crate) fn con_booked(&self, from: f32, secs: f32) {
        let share = self.lab_share();
        let since = self.plan_army.get().map_or(0.0, |(turn, _, _, set)| turn.min(set));
        let mut cons = self.plan_cons.borrow_mut();
        cons.retain(|c| c.0 + c.1 > since);
        cons.push((from, secs, share));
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
        let mut holding: Vec<(i32, f32)> = Vec::new();
        for m in self.muster(at).iter() {
            let Some(ud) = self.def(m.def) else { continue };
            if !self.holds_spot(m.secs, ud, raid) {
                continue;
            }
            holding.push((ud.id, m.n as f32));
            t = t.max(m.secs);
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
        let have = self.force_of(&holding, &them);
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
            // (a finished Solar closes under the fire: `Def::kill_secs`)
            None => mex.kill_secs(mex.health, dps),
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
        // - and one close by that `spot_fight` left out: a commander holds no spot against a raider faster than it
        // (`holds_spot`), for it works elsewhere, but here the spot is its work. Taken as counted already, the commander beside its own
        // Vehicle Plant was in no fight for it: one Tick made the plant `won=0.00 frame_risk=8755` (v1a232 T1 3:11), the
        // player had no lab until 9:20 and 2,400-4,200 metal lay unspent
        if let Some((_, ud)) = builder
            .and_then(|id| self.world.own.get(&id))
            .and_then(|u| self.def(u.def).map(|ud| (u, ud)))
            .filter(|(u, ud)| {
                ud.is_armed()
                    && !ud.flies
                    && {
                        let walk = self.walk_own(ud, u.pos, at, ud.range_ground);
                        left_out(walk, t_kill, self.holds_spot(walk, ud, them))
                    }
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
            let dies = bd.kill_secs(bd.health, self.force_of(&fight.them, &[(bd.id, 1.0)]).dps.max(f32::EPSILON));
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
        let muster = self.muster(at);
        let first = muster.iter().map(|m| m.secs).fold(f32::INFINITY, f32::min);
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
        let mut walk: Vec<(f32, i32)> = muster
            .iter()
            .filter(|m| self.def(m.def).is_some_and(|ud| self.holds_spot(m.secs, ud, &them)))
            .flat_map(|m| std::iter::repeat_n((m.secs, m.def), m.n as usize))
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
        // our allies' fighters and towers in reach of it too (`read_guards`): a raid on ground an ally holds meets them.
        // An ally's commander is counted where it stands: only ours is known to be home once the lab is up
        let own = self.own_lists();
        let mine = own.clumps.iter().map(|&(p, k, n)| (p, k, n, true));
        for (pos, ud, n, ours) in mine.chain(self.ally_clumps.iter().map(|&(p, k, n)| (p, k, n, false))) {
            let Some(ud) = self.def(ud) else { continue };
            let from = if ud.commander && ours { self.home } else { pos };
            if self.walks_by(ud, from, at, ud.range_ground, t_kill) {
                units.push((ud.id, n as f32));
                fighter |= ours && !ud.commander;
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
        for &(qpos, qd) in own.towers.iter().chain(&self.ally_towers) {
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

/// The fighter metal our labs will have made by the game second `at`, by the plan's forecast `army` (`plan_army`: its turn to
/// the army, its pace from there, the standing labs' pace, when it was made), less what they would have made in the seconds
/// they make the constructors `cons` (`plan_cons`). Closed with the fighters made by `tools/army_close.py`: with the
/// constructors left out, 120 s ahead in the first two minutes it told 11x what came as Cortex and 5x as Armada, in 20 of 24
/// cases more than twice; from 4:00 on .74-1.02x (sims pa_0-3, cpa_0-3)
pub(crate) fn army_by(army: (f32, f32, f32, f32), cons: &[(f32, f32, f32)], at: f32) -> f32 {
    let (turn, pace, stand, set) = army;
    let made = |from: f32, pace: f32| {
        let lost: f32 = cons.iter().map(|&(s, secs, share)| share * (at.min(s + secs) - from.max(s)).max(0.0)).sum();
        // (a turn that never comes is infinite: nothing made)
        pace * ((at - from).max(0.0) - lost).max(0.0)
    };
    made(turn, pace) + made(set, stand)
}

#[cfg(test)]
mod army_by_tests {
    use super::army_by;

    /// A lab makes no fighters in the seconds it makes a constructor
    #[test]
    fn a_constructor_takes_its_seconds_from_the_army() {
        let army = (100.0, 5.0, 0.0, 100.0);
        assert_eq!(army_by(army, &[], 160.0), 300.0);
        assert_eq!(army_by(army, &[(100.0, 40.0, 1.0)], 160.0), 100.0);
        // and none at all when the raid is there before it is done
        assert_eq!(army_by(army, &[(100.0, 90.0, 1.0)], 160.0), 0.0);
        // the standing labs' pace as the plan's
        assert_eq!(army_by((f32::INFINITY, 0.0, 5.0, 100.0), &[(100.0, 40.0, 1.0)], 160.0), 100.0);
    }

    /// and only those: not another lab's, not the seconds before the plan's turn to the army or after the raid
    #[test]
    fn a_constructor_takes_no_more_than_its_own_seconds() {
        let army = (100.0, 5.0, 0.0, 100.0);
        assert_eq!(army_by(army, &[(100.0, 40.0, 0.5)], 160.0), 200.0);
        assert_eq!(army_by(army, &[(60.0, 40.0, 1.0)], 160.0), 300.0);
        assert_eq!(army_by(army, &[(160.0, 40.0, 1.0)], 160.0), 300.0);
    }
}

/// How often raids take our buildings, learned from this game. Each building was told, when it was ordered, the share of a
/// raid there that we win (`Brain::lab_held`); a raid that comes takes it at the rest. So the seconds ours have stood, each
/// at its own rest, are the losses there would have been with one raid a second, and the losses there were over them are
/// the raids a second. Kept as sums, changed only when a building is finished or lost, and read over the whole side: a
/// team loses 2 to 15 buildings by 16:00 (v1a114), too few to learn from alone
#[derive(Default)]
pub struct Raids {
    /// each builder's last building ordered: its def and what a raid takes of it. Replaced by the builder's next one
    told: std::collections::BTreeMap<i32, (i32, f64)>,
    /// each building that stands: the frame it was finished and what a raid takes of it
    stand: std::collections::BTreeMap<i32, (i32, f64)>,
    /// over those that stand: the sum of what a raid takes, and of that times the frame each was finished
    open: (f64, f64),
    /// over those that are gone: their seconds at what a raid took
    past: f64,
    /// how many a raid took
    lost: f64,
    /// what the front was told to lose with its body there until its last telling, what it is told a second since, and from which second
    front: std::cell::Cell<(f64, f64, f64)>,
    /// the worth of our buildings raids took
    fell: f64,
    /// the sums of our whole side, as last read (`Brain::read_walks`)
    pub side: Vec<f64>,
}

impl Raids {
    /// Builder `bid` is sent to put up `def`, where we win `fight` of a raid (None: it was told none, and is left out)
    pub fn ordered(&mut self, bid: i32, def: i32, fight: Option<f32>) {
        match fight {
            Some(f) => self.told.insert(bid, (def, (1.0 - f.clamp(0.0, 1.0)) as f64)),
            None => self.told.remove(&bid),
        };
    }

    /// Building `u`, a `def` begun by builder `by`, is finished. One we were told nothing of is left out of both sums
    pub fn stood_up(&mut self, u: i32, by: i32, def: i32, frame: i32) {
        if let Some(&(_, takes)) = self.told.get(&by).filter(|x| x.0 == def) {
            if self.stand.insert(u, (frame, takes)).is_none() {
                self.open = (self.open.0 + takes, self.open.1 + takes * frame as f64);
            }
        }
    }

    /// Building or builder `u` is gone, `raided` when it was destroyed. Answers whether the sums changed
    pub fn gone(&mut self, u: i32, frame: i32, raided: bool) -> bool {
        self.told.remove(&u);
        let Some((from, takes)) = self.stand.remove(&u) else { return false };
        self.open = (self.open.0 - takes, self.open.1 - takes * from as f64);
        self.past += takes * seconds(frame - from) as f64;
        self.lost += raided as i32 as f64;
        true
    }

    /// This team's sums, as the whole side adds them up (`team::raids_are`)
    pub fn sums(&self) -> [f64; SUMS] {
        let (told, rate, from) = self.front.get();
        [self.open.0, self.open.1, self.past, self.lost, told, rate, rate * from, self.fell]
    }

    /// The front is told to lose `rate` a second from `now` on, with the body that holds it there. Answers whether that is news
    pub fn front_told(&self, now: f32, rate: f32) -> bool {
        let (told, was, from) = self.front.get();
        if was == rate as f64 {
            return false;
        }
        self.front.set((told + was * (now as f64 - from), rate as f64, now as f64));
        true
    }

    /// A raid took a building of ours worth `worth`
    pub fn front_fell(&mut self, worth: f32) {
        self.fell += worth as f64;
    }

    /// The part of what fronts are told to lose that raids take: the worth of our side's buildings they took over what its fronts were
    /// told to lose all game, beside one telling (`one`: what is told for the seconds weighed) taken as it was told, so a
    /// game's first counts whole. Every fighter off the line was charged what was told: v1a241's players, ahead 66,900 to 37,773
    /// in army, were told 400,696 lost with all their fighters there, 3,054 fell in the next 300 s, and a won fight was refused at
    /// `worth=5966 loss=1367 held=24527`; seven games .004 to .059 (`tools/front_close.py`)
    pub fn front_share(&self, now: f32, one: f32) -> f32 {
        let &[_, _, _, _, told, rate, from, fell] = self.side.as_slice() else { return 1.0 };
        let (told, one) = (told + rate * now as f64 - from, one.max(1.0) as f64);
        ((fell + one) / (told.max(0.0) + one)).min(1.0) as f32
    }

    /// The chance that a building still stands after `secs`, where we win `fight` of a raid. While none of ours was lost
    /// the game has not shown how often raids come, and the first one is taken as coming: a Bot Lab 1,150 from home fell to
    /// two Incisors at 2:32, a minute after it was done (rs163)
    pub fn stands(&self, frame: i32, fight: f32, secs: f32) -> f32 {
        let &[takes_up, from, past, lost, ..] = self.side.as_slice() else { return fight };
        let open = past + (takes_up * frame as f64 - from) / crate::brain::FPS as f64;
        if lost <= 0.0 || open <= 0.0 {
            return fight;
        }
        let takes = (1.0 - fight.clamp(0.0, 1.0)) as f64;
        (-(lost / open) * takes * secs.max(0.0) as f64).exp() as f32
    }
}

/// How many sums a team tells of the raids on it (`Raids::sums`)
pub const SUMS: usize = 8;

#[cfg(test)]
mod raids_tests {
    use super::Raids;

    /// v1a241: told 100 lost a second for 20 minutes and 3,000 fell: leaving the front for 280 s costs little of what is told. The
    /// opposites: with nothing told yet it costs all of it, and where as much fell as was told it goes on costing that
    #[test]
    fn a_front_that_loses_little_holds_no_army_back() {
        let after = |fell: f32| {
            let mut r = Raids::default();
            assert!(r.front_told(0.0, 100.0));
            assert!(!r.front_told(600.0, 100.0));
            r.front_fell(fell);
            r.side = r.sums().to_vec();
            r.front_share(1_200.0, 100.0 * 280.0)
        };
        assert!(after(3_000.0) < 0.25, "{}", after(3_000.0));
        assert!(after(120_000.0) > 0.95);
        let mut r = Raids::default();
        r.side = r.sums().to_vec();
        assert_eq!(r.front_share(60.0, 28_000.0), 1.0);
    }

    /// Ten buildings up at the start, each told that a raid there is lost, one of them shot after 600 s
    fn one_of_ten() -> Raids {
        let mut r = Raids::default();
        for u in 0..10 {
            r.ordered(100, 7, Some(0.0));
            r.stood_up(u, 100, 7, 0);
        }
        r.gone(0, 18_000, true);
        r.side = r.sums().to_vec();
        r
    }

    /// v1a110 to v1a114 from 20:00 on: a building was told .33 to stand for the next 600 s, and .77 did. One lost in 6,000 s
    /// stood is one lost in ten over 600 s, however large the army that could come
    #[test]
    fn a_raid_that_rarely_comes_is_not_a_building_lost() {
        assert!((one_of_ten().stands(18_000, 0.0, 600.0) - (-0.1f32).exp()).abs() < 1e-3);
    }

    /// The opposite: before any loss the fight counts in full (rs163's lab far out), a place where we win the raid is safer than
    /// one where we don't, and a side that loses its buildings fast reads them as lost
    #[test]
    fn a_place_we_do_not_hold_stays_dangerous() {
        assert_eq!(Raids::default().stands(3_000, 0.1, 600.0), 0.1);
        let r = one_of_ten();
        assert!(r.stands(18_000, 0.9, 600.0) > r.stands(18_000, 0.0, 600.0));
        let mut r = one_of_ten();
        for u in 1..10 {
            r.gone(u, 18_000, true);
        }
        r.side = r.sums().to_vec();
        assert!(r.stands(18_000, 0.0, 600.0) < 0.4);
        // one we took down ourselves is no raid's loss
        let mut r = one_of_ten();
        let before = r.stands(18_000, 0.0, 600.0);
        r.gone(1, 18_000, false);
        r.side = r.sums().to_vec();
        assert!((r.stands(18_000, 0.0, 600.0) - before).abs() < 1e-6);
    }
}
