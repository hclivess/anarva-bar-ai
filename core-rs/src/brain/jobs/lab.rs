//! The builder's lab jobs: kind `lab` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::Brain;
use crate::brain::econ::{Eco, Pick, TimeOnDrop};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};
use crate::world::Job;

/// The labs that can spend the metal a new lab of kind `opt` would take, one of each kind: (kind, place, the second it
/// works from). A finished lab works from `from`, the second the new one would stand; a lab another builder is ordered to
/// build (`coming`, with the second it is done) only from its own finish, and not at all when that is after `end`.
/// Counted from the finished labs alone, the Advanced Bot Lab was valued 188,083 on 20.1 metal a second 6.5 s after the
/// Advanced Vehicle Plant had been ordered on the same metal, and both went up at once (owner's game, Comet Catcher
/// Remake 1.8, 2026-12-23, f=17822 and f=18017; the vehicle plant done at 12:15, the bot lab at 8% then). In the 28
/// captured 1v1 replays five sides finished one advanced lab and began a second, 10 to 27 minutes later (2195046b, 56acec6a,
/// f29a046b; `runs/sim/t2_pairs.py`).
pub(crate) fn labs_sharing(done: &[(i32, Vec3)], coming: &[(i32, Vec3, f32)], opt: i32, from: f32, end: f32) -> Vec<(i32, Vec3, f32)> {
    let mut all: Vec<(i32, Vec3, f32)> = done.iter().map(|&(k, p)| (k, p, from)).collect();
    // (the new lab's own kind under way is this very job: the builder resumes that frame)
    all.extend(coming.iter().filter(|c| c.0 != opt).map(|&(k, p, t)| (k, p, t.max(from))).filter(|c| c.2 < end));
    all.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.total_cmp(&b.2)));
    all.dedup_by_key(|l| l.0);
    all
}

/// The labs that builders other than `bid` have as their job, on the way to it or at its frame: (kind, place, builder).
/// Read from the claims, which end as the frame is placed, a lab was coming only while its builder walked: v1a117 (4v4,
/// Pinewood Derby) T1's frame stood from 5:00, T3 weighed an advanced lab of its own at 5:43 as if none came
/// (`asked=12453`) and T0 at 6:45, and the side paid for four. A frame that is nobody's job is not coming
fn labs_ordered<'a>(jobs: impl Iterator<Item = (i32, &'a Job)>, is_lab: impl Fn(i32) -> bool, bid: i32) -> Vec<(i32, Vec3, i32)> {
    jobs.filter(|j| j.0 != bid)
        .filter_map(|(u, job)| match job {
            Job::Build { def, pos } if is_lab(*def) => Some((*def, *pos, u)),
            _ => None,
        })
        .collect()
}

/// Whether what our allies would order of a new lab, done in `done_at` seconds, is its own to serve: not where another lab
/// of ours of that tier is done before it (`others`, the seconds until each is). In v1a153 (4v4, Pinewood Derby) T1's
/// Advanced Bot Lab was due in 243 s when its Advanced Vehicle Plant, due in 704, was credited with the same orders: 261,625
/// of its 254,260. It was begun at 6:49, the frame left at 37%, and the side's first advanced lab stood at 14:52. The one done
/// first keeps them, so of two labs weighed again on the way one always has them: v1a115 dropped its only one for
/// having lost its own
fn serves(others: impl IntoIterator<Item = f32>, done_at: f32) -> bool {
    others.into_iter().all(|t| t >= done_at)
}

impl Brain {
    /// The labs other builders are ordered to build (`labs_ordered`), one of each kind: (kind, place, seconds until it is
    /// done). Its builders' work together with the turrets that reach it, from the soonest of them to arrive, less what
    /// its frame has. That is the time at full pace: a frame short of metal or energy takes longer
    pub(crate) fn labs_coming(&self, bid: i32) -> Vec<(i32, Vec3, f32)> {
        let mut by: std::collections::BTreeMap<i32, (Vec3, i32, f32, f32)> = Default::default();
        let jobs = self.world.own.values().map(|o| (o.id, &o.job));
        for (kind, at, u) in labs_ordered(jobs, |k| self.def(k).is_some_and(|d| d.factory), bid) {
            let Some((o, b)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|b| (o, b))) else { continue };
            let walk = self.walk_own(b, at, o.pos, 0.0);
            let e = by.entry(kind).or_insert((at, u, f32::INFINITY, 0.0));
            e.2 = e.2.min(walk);
            e.3 += b.build_speed;
        }
        by.into_iter()
            .filter_map(|(kind, (at, u, walk, speed))| {
                let d = self.def(kind)?;
                let up = self
                    .world
                    .own
                    .values()
                    .filter(|q| !q.done && q.def == kind)
                    .map(|q| (q.hp / d.health.max(f32::EPSILON)).clamp(0.0, 1.0))
                    .fold(0.0, f32::max);
                let power = speed + self.spare_bp(u, at, d);
                Some((kind, at, walk + (1.0 - up) * d.build_time / power.max(f32::EPSILON)))
            })
            .collect()
    }

    /// What the best of the labs `labs` (`labs_sharing`) makes of `metal` and `energy` a second from `from` to `end`. A lab
    /// not done yet makes nothing before it is, so until then the metal is the best finished lab's.
    pub(crate) fn shared_output(&self, g: &Game, eco: &Eco, labs: &[(i32, Vec3, f32)], metal: f32, energy: f32, from: f32, end: f32) -> f32 {
        let one = |l: &(i32, Vec3, f32)| {
            let span = end - l.2;
            self.def(l.0).map_or(0.0, |d| self.lab_output_value(g, eco, d, l.1, metal * span, energy * span, l.2, span))
        };
        let now = labs.iter().filter(|l| l.2 <= from).map(one).fold(0.0, f32::max);
        labs.iter()
            .filter(|l| l.2 > from)
            .map(|l| one(l) + now * (l.2 - from) / (end - from).max(f32::EPSILON))
            .fold(now, f32::max)
    }

    /// The lab kind the plan holds builder `b` to: until one stands (a second lab of another kind is a decision of its own),
    /// while their kinds are the ones it was decided against, and until no job of it pays (`plan_kind_fails`)
    pub(crate) fn bound_kind(&self, b: &Def) -> Option<i32> {
        let (kd, ks) = self.lab_kind.get()?;
        (b.options.contains(&kd) && !self.world.own.values().any(|q| q.def == kd && q.done) && ks == self.their_kinds_sig()).then_some(kd)
    }

    /// A lab: the units it turns metal into, and what it plans to draw once it stands
    pub(crate) fn job_lab(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { bid, o, b, h, ev, .. } = *cx;
        let out = &mut cx.out;
        let (mut planned, mut planned_e, mut lab_rate) = (cx.planned, cx.planned_e, cx.lab_rate);
        // the lab kind the plan decided (`lab_kind`), while their kinds are the ones it was decided against, is the one
        // this builder's tier of lab is: another kind it could build instead is not weighed again here on another scale
        // (owner, 2026-12-11: "I GAVE YOU CLEAR RULES ON HOW TO PICK THE MOTHERFUCKING LAB"; the plan and this job chose
        // the lab apart, the plan's choice undone at the next pick)
        if d.factory {
            if let Some(kd) = self.bound_kind(b) {
                if kd != opt {
                    // not this kind: the plan's kind is the lab, its value says where and when (said in the builder's
                    // `no job of` line, with the kind the plan holds)
                    self.kind_why.borrow_mut().insert(opt, format!("plankind[{}]", self.def(kd).map_or("?", |x| x.name.as_str())));
                    return Then::NextOption;
                }
            }
        }
        if d.factory {
            // a lab is worth what it makes: the net value per metal of its best product, times the metal it turns
            // into products while it works - its draw, up to the income nobody else spends plus the stock it drains
            let (dm, de) = self.lab_draw(d);
            // a frame of this lab we already started is the job: the builder resumes it (a build order on the frame
            // builds it on) and only what is left of it is still to pay. Every new site priced the whole lab afresh
            // and the frames already up counted for nothing, so 53 Bot Lab, 8 Vehicle Plant and 17 Hovercraft
            // Platform frames were left at 0-7% to decay, 35 of them in 9-12 min with metal at 0 (rs087)
            let frame = self
                .world
                .own
                .values()
                .filter(|q| !q.done && q.def == opt)
                .map(|q| (q.pos, (q.hp / d.health.max(f32::EPSILON)).clamp(0.0, 1.0)))
                // and a frame another builder is on its way to place: it is the lab already, at nothing done. Seen
                // only once placed, the builder walking to it 266 s off left the lab unbegun, and the next builder
                // began a second Advanced Vehicle Plant 90 frames later (rs259 f=30960 #21447 at (2152,1416), f=31050
                // #25767 at (968,728)); four were begun on 14-24 income, two never finished. The Hooked winners
                // built one advanced lab each (f644ae, 1415ee)
                .chain(
                    self.claims
                        .iter()
                        .filter(|c| c.0 == opt && c.2 != bid)
                        .map(|c| (c.1, 0.0)),
                )
                // the frame that stands soonest with this builder on it: its walk and what is left to build. The
                // nearest, a claim at nothing done 220 from the builder was taken over our Hovercraft Platform at 0.46
                // 160 further, and the frame stood unbuilt from 10:00 to the end with the metal store full (self60:
                // `lab:armhp@1488,3552 ... frame=0.00` every pick, `[ANV-FRAMES] armhp@1664,3664:0.46:360:0`)
                .min_by(|x, y| {
                    let soon = |f: &(Vec3, f32)| {
                        self.walk_own(b, f.0, o.pos, 0.0)
                            + (1.0 - f.1) * d.build_time / b.build_speed.max(f32::EPSILON)
                    };
                    soon(x).total_cmp(&soon(y))
                });
            // the sites: about the builder, and about home - where the commander works and the first fighters stand.
            // Searched about the builder alone, the commander's walk chose the place: it built the corner extractor
            // first and the Bot Lab went up there, 1150 from home, and died to the first two Instigators at 2:32
            // while the commander built at home (rs163; at 0:00 the site by home `lab:armlab@2384,1408 v=3966`, at
            // 0:49 only the corner `@2864,272 v=3171` was in the list)
            let sites: Vec<(Vec3, f32, String)> = match frame {
                Some(f) => vec![(f.0, f.1, String::new())],
                None => {
                    let mut v: Vec<(Vec3, f32, String)> = Vec::new();
                    // - about home alone: every builder shares that place, so one search serves them all (kept,
                    // `lab_site`). About each builder too, a new Construction Bot 900 from home searched five lab kinds
                    // beside itself, 2-4 ms each, in a 66 ms frame (gate23 replayed, f=10561: `lab.site=22/10`); a lab
                    // there is the corner lab of rs163, dead to the first raid
                    // - within the lab kind's own radius, not the asking builder's: the place is home's, so every builder asks
                    // the same disk and the site or none kept for one answers all. Asked at four build distances of each
                    // builder, the Construction Bot's 448 beside the commander's 580 searched each lab kind again for the
                    // disk inside the one already searched (v1a04 replayed, f=60946, 33:51: armlab, armvp at r=448, 18 ms
                    // of a 35 ms frame). The four build distances are the reach the search had for the commander
                    let reach = *self.lab_reach.borrow_mut().entry(opt).or_insert_with(|| {
                        self.defs
                            .all
                            .iter()
                            .filter(|x| x.builder && x.options.contains(&opt))
                            .map(|x| x.build_distance)
                            .fold(b.build_distance, f32::max)
                            * 4.0
                    });
                    // - and with none there, twice as far, and again, out to the ground we hold (our farthest building
                    // from home and one reach past it), as a player whose base is full puts the next lab at its edge.
                    // Held to the four build distances, the gate's game in memory found no tier-2 lab site from 14:40
                    // (`armalab site (1736,2312) walls ground in now: dropped`, then `none` at r=544-600; 11 Construction
                    // Turrets and 20 Energy Converters round home), 4,200 metal thrown away from 14:00, and the one lab
                    // that still fitted, a second Bot Lab, stood at 17:34 (gate_ch12, sim rd7a). Each radius's site or
                    // none is kept (`lab_site`), so a wider ask repeats nothing until the ground changes
                    // (the ground held is read only once the home disk has none: not walked for a lab that fits)
                    // - and about our allies' homes once our labs have fallen (`lab_homes`), as far as `reach`: what lies
                    // beyond is measured from our own buildings
                    for (at, home) in self.lab_homes().into_iter().enumerate() {
                        let at_home =
                            home.lerp(&self.enemy_home, b.build_distance / home.d2(&self.enemy_home).max(1.0));
                        let mut r = reach;
                        let mut held: Option<f32> = None;
                        let found = loop {
                            let t_site = TimeOnDrop::new(self, "lab.site");
                            let found = self.lab_site(g, opt, at_home, r);
                            drop(t_site);
                            let edge = *held.get_or_insert_with(|| {
                                if found.is_some() || at > 0 {
                                    return r;
                                }
                                self.world
                                    .own
                                    .values()
                                    .filter(|q| self.def(q.def).is_some_and(|qd| !qd.mobile))
                                    .map(|q| q.pos.d2(&self.home))
                                    .fold(0.0, f32::max)
                                    + reach
                            });
                            if found.is_some() || r >= edge {
                                break found;
                            }
                            r = (2.0 * r).min(edge);
                        };
                        let Some((p, facing, note)) = found else {
                            // ground not read yet is no refusal: the pick goes on when it is
                            if !v.is_empty() {
                                continue;
                            }
                            if self.budget.cut() {
                                self.kind_why.borrow_mut().insert(opt, "ground[being read]".to_string());
                                continue;
                            }
                            // no lab site on the ground we hold: said in the builder's `no job of` line
                            self.kind_why.borrow_mut().insert(opt, format!("nolabsite[r={r:.0}]"));
                            continue;
                        };
                        self.kind_why.borrow_mut().remove(&opt);
                        if v.iter().any(|x| x.0.d2(&p) < 1.0) {
                            continue;
                        }
                        let mut faced = self.lab_facing.borrow_mut();
                        if let Some(e) = faced.iter_mut().find(|e| e.0.d2(&p) < 1.0) {
                            e.1 = facing;
                        } else {
                            faced.push((p, facing));
                        }
                        v.push((p, 0.0, note));
                    }
                    v
                }
            };
            for (pos, done_part, lab_note) in sites {
                let tt = self.travel_secs(g, b, o.pos, pos);
                // built with the help of the construction turrets in reach (`spare_bp`: the free mobile builders are
                // each given their own work by the same round, so they are not counted here)
                let spare = self.spare_bp(bid, pos, d);
                // - and a lab of the tier above ours at the build power the tier decision stood it at (`decided`: every
                // mobile builder of ours, `stands`), as a player puts the commander and the constructors on the advanced
                // lab: the side's one decision, weighed again here at this builder's own power alone. The decision read
                // `paid in 45 s, one builder stands it in 90 s` while each Construction Vehicle asked read the
                // Advanced Vehicle Plant `late[walk=17 build=337 h=325 bp=90]`, and the towers the threat added to the
                // decision were built in its place, 6 Light Laser Towers and 3 Beamers 7:13-8:53 with both stores full
                // and 5,301 metal thrown by 13:00 (sim gn3 f=13051-16366; the plant begun only at 10:07)
                let spare = if self.tier_above(d) { spare.max(self.team_bp() - b.build_speed) } else { spare };
                let tb = self.build_secs(eco, b.build_speed + spare, d) * (1.0 - done_part);
                let left = (h - tt - tb).max(0.0);
                // one balance: the stock spread over the time left joins what the forecast's jobs leave unspent (below),
                // so a lab that already drains the stock leaves none of it to another: the forecast's store falls
                // (the labs we have draw what their own picks cost - already in the forecast: a lab making Pawns
                // does not spend what its costliest unit would; rs028 banked 1100-3000 metal with two labs at 48 m/s)
                // (a lab done past the horizon makes nothing within it: no stock is spread over no time)
                if left <= 0.0 {
                    // done past the horizon: the walk and the build, against it, said in the `no job of` line
                    self.kind_why.borrow_mut().insert(opt, format!("late[walk={tt:.0} build={tb:.0} h={h:.0} bp={:.0}]", b.build_speed + spare));
                    continue;
                }
                // the metal still owed to our unfinished buildings is spoken for: a frame waits for its builder to come
                // back, and a builder that left (a raid) cuts the spend without freeing what the frame still needs
                // (rs082: builders fleeing two raiders cut spend 15.0 -> 4.8, `free=7.9 disp=0.0`, and 11 lab frames
                // went up 3:12-4:05 - 8 Aircraft Plants - one of them finished)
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
                // the free flow is what the forecast's jobs leave unspent (`Eco::unspent_m`), as the turret reads it, and
                // the store over the lab's time left. Read as income less every job's full draw, builders still walking
                // to their jobs too (`spend_m`), the Advanced Vehicle Plant read `free=0.0` at 6:32 with `spend=49.6`
                // while the store rose ~7.5 a second on 34 of income and the forecast had it full in a minute
                // (`far m60=1900 waste90=866`); that zero also set `lab_rate` and every tower was priced up by it (a
                // Sentry `worth=6145 v=11952`), the builders left for Sentries and radars and 954 metal was thrown
                // away by 8:00 (sim ln8 f=11778; the same-map winners banked 16-62-595 at 8:00). The commander's own
                // make is in the forecast (`[ANV-SIM] make=`)
                let free = (eco.unspent_m + (eco.m_cur - owed) / left)
                    .max(0.0)
                    // - and never less than what the forecast throws away (`Eco::spill_m`, the store full while the
                    // builders walk to their jobs): counted from the jobs given alone, `spend=43.6` against the
                    // engine's measured 21.6, the metal store sat full at 10, 20 and 25 minutes (self41 f=18316,
                    // `room=0`) while every lab and turret read `free=0`
                    .max(eco.spill_m / h.max(f32::EPSILON));
                // beyond the free metal it can take what our spending uses now, as a player moves the metal from the
                // tier-1 lab to the advanced one: that metal then no longer makes what it makes now (pM a metal); it
                // pays where the lab makes more of it (rs080: armalab `free=0.0 made=-0` in every pick 10-15 min with
                // all income spent, v=-2859; no advanced lab, no Moho all game)
                // a lab like one we have (built or under way) makes the same units of the same metal: moving our metal to it
                // gains nothing, so it pays only from what our labs leave unspent. Valued on the moved metal, the gap
                // between the two was its place and the constructor counted on one side, and a second Bot Lab
                // (rs242 f=8955 `free=2.9 disp=4.4`) and a second Advanced Vehicle Plant (f=106905 `free=0.0 disp=19.7
                // made=127938 kept=101688`) went up with income stuck at 41.9 and 4-5 of 6-7 labs idle; no Hooked
                // winner built two of one lab before 8:49 (1415ee: Bot Lab, Aircraft Plant, Bot Lab)
                // a finished one: a frame makes nothing and no turret helps it make anything. Counted, our only
                // Hovercraft Platform, a frame at 0.46, was its own twin, priced as the turrets beside a platform we
                // did not have (`alt=37`), and stood unbuilt from 8:00 to the end (self61 `lab:armhp@1664,3664
                // v=-12808 frame=0.46 alt=37`)
                let twin = self.world.own.values().any(|q| {
                    q.done
                        && self.def(q.def)
                        .is_some_and(|qd| qd.factory && qd.name == d.name)
                });
                // - and no more than our income and store can pay over that time: the spending of the moment is the
                // store going into the first lab, gone with it (rs249 f=1080: `spend=30.0 mInc=2.0`, a Hovercraft
                // Platform at 0:37 credited with `disp=9.1` a second, `v=1229`; begun, 74% paid, left to decay)
                let disp = if twin {
                    0.0
                } else {
                    moved(dm, free, eco.spend_m, eco.m_inc + eco.m_cur / left.max(f32::EPSILON))
                };
                let flow = dm.min(free + disp);
                // and the units need their energy too: what our income and store leave over after what is drawn now,
                // plus what the moved spending drew (no converter turns the free metal into energy)
                let e_ratio = if eco.dem_m > 0.0 {
                    eco.dem_e / eco.dem_m
                } else {
                    0.0
                };
                // (the builders still walking to their sites draw theirs once there: `Eco::e_walk`)
                let e_free = ((eco.e_inc + eco.e_cur / left - eco.dem_e - eco.e_walk).max(0.0) + disp * e_ratio)
                    // - and never less than the energy the forecast throws away while its jobs run (`Eco::spill_e`, a total,
                    // over the lab's time left): counted from what the jobs want (`dem_e`), the lab read `eFree=0.0 made=0`
                    // with energy thrown away at 27.8/s and priced at pE=0.017 (self44 f=9781); spread as a rate over the
                    // lab's whole life it read `eFree=30.0` at f=1 with no job given and put the lab 20th (gate23)
                    .max(eco.spill_e / left);
                // - or with the energy it needs, bought (Brain::fed_output)
                let (made, e_free, e_bought) = self.fed_output(g, eco, d, pos, flow, e_free, tt + tb, left);
                // this lab's own split, read before our other labs are valued below (`kept`, `alt`) and write theirs
                let split_own = self.split_note.borrow().clone();
                // what the next metal makes: what the lab makes more fed its full draw than the flow it has, over the metal
                // between the two. Read as the flow's average (`made / flow`), the first constructors' jobs - bought
                // once, out of the first metal - counted again for every metal an extractor brought: at f=1 the Bot
                // Lab's 6 Construction Bots made 96,962 of 2.6 metal/s and every extractor's metal read 24, against
                // the 2.6 the plan's lab got for its own (sim sp1 on the v1a35 tape), so the plan was the extractors'
                // values and nothing else
                if free < dm && left > 0.0 {
                    let (full, _, _) = self.fed_output(g, eco, d, pos, dm, e_free, tt + tb, left);
                    let more = (dm - flow) * left;
                    if more > 0.0 {
                        lab_rate = lab_rate.max(1.0 + (full - made).max(0.0) / more);
                    }
                }
                // the moved metal no longer makes what our labs make of it now: the best of them, with that metal and
                // its energy over the same time (rs081: the moved metal valued at pM=1.00, as if our Bot Lab made
                // nothing of it - a second and third Bot Lab at 4:02 and 4:44 took the first one's 7.3 metal/s, made
                // 3490-5873 'over' it, and the army stood at 0 against 1174-1348)
                // - and the labs other builders are ordered to build, each from its finish (`labs_sharing`)
                let (from, end) = (tt + tb, tt + tb + left);
                let coming = self.labs_coming(bid);
                let sharing = {
                    let done: Vec<(i32, Vec3)> = self
                        .world
                        .own
                        .values()
                        .filter(|q| q.done && self.def(q.def).is_some_and(|qd| qd.factory))
                        .map(|q| (q.def, q.pos))
                        .collect();
                    labs_sharing(&done, &coming, opt, from, end)
                };
                let kept = if disp > 0.0 {
                    // one of each kind: a lab of the same kind fed the same metal makes the same units (the twin's rule,
                    // `alt` below). Each lab valued for each lab kind and site a builder weighed, the labs were valued 28
                    // times a pick, `lab.out` 2,437 calls and 2,314 ms of one game minute, `lab.split` 4,870 (sim gr_1
                    // minute 18)
                    self.shared_output(g, eco, &sharing, disp, e_free, from, end)
                } else {
                    0.0
                };
                // - and the lab's own metal is moved from the same labs, as much of it as the flow is (`disp / flow`): it costs
                // what they make of a metal where that is more than the metal's price. Priced at pM alone while the units
                // were worth 1.7 of it a metal, an Advanced Bot Lab whose fighters are 2.5 a metal read v=12128 at 10:24 on
                // 46 metal a second, its 2,600 metal at 1 (sim wm1 f=18738 `made=109792 kept=75341 pM=6.91`): it made no
                // Advanced Construction Bot and our extractors stood at 11-12 from 6:00 to 15:00 against their 34
                let kept_m = |kept: f32| if disp > 0.0 && left > 0.0 { kept / (disp * left) } else { 0.0 };
                let moved_part = (disp / flow.max(f32::EPSILON)).min(1.0);
                let cost_left = lab_cost(eco, d, done_part, kept_m(kept), moved_part);
                // the moved metal leaves our lab only once the new one is done (tt + tb): until then our lab spends it,
                // so both are valued over that same window, and with the same energy: the free energy is the
                // economy's, which our lab draws as well as a new one (given to the new lab alone, it made more units
                // of the same metal). Valued from now, the metal our lab spends before the armies
                // meet was force while the new lab's later share was metal at pM, and the delay itself read as a gain
                // (rs206 f=3660: a second Bot Lab at pM=14.04, `free=0.0 disp=7.3 made=70854 kept=62389`, while the
                // first one's metal at 4/s already went to Construction Bots; the winners add build power there)
                // - and what its eyes show, if no lab of ours makes one yet (`eye_info`: v1a52 never saw their base, 26
                // minutes of `bases=0/1`)
                let (eyes_v, eyes_note) = self.eye_info(d, left, h, eco.p_m);
                // - and what our allies would order of it, in the lab time our own metal leaves (`asked_of`): at the price
                // our own output is at, each with the time left once this lab stands (`wish_later`)
                // (what our own output there gains over our other labs is what an ally's constructor takes the place of)
                let ours = ((made - kept) / eco.p_m.max(1.0), flow * left);
                // - none of it where another kind of that tier we are building is done first (`serves`; this kind's own frame
                // is this very job, as in `labs_sharing`)
                let others = coming.iter().filter(|c| c.0 != opt && self.def(c.0).is_some_and(|q| self.tier_above(q)));
                let asked = if serves(others.map(|c| c.2), from) {
                    self.asked_of(d, (dm - flow).max(0.0) * left, ours, left / h.max(f32::EPSILON))
                } else {
                    0.0
                };
                let made = made + asked * eco.p_m.max(1.0);
                let v = made + eyes_v - kept - cost_left - e_bought;
                // - and a lab like one we have is one way to put that metal into the same units: build power at the one we
                // have is the other, a construction turret any builder of ours can put beside it (the same draw a unit of
                // build power, `lab_draw` scaled as `job_nano`). Of two ways to the same output the cheaper is the one
                // taken, so a twin lab is worth only what it saves over the turrets that draw the same flow. Weighed
                // alone, the commander, which can't build a turret (armcom's options on Comet Catcher, `decide --def`),
                // put up a second Bot Lab at 7:57 on `free=3.0 made=2428 kept=0` (self39 f=14041); the 1v1 winners
                // have 3 Construction Turrets by 10:00 on Comet Catcher and a median 4 by 10:00, 7 by 20:00 on every
                // map, with 3 labs by 15:00 (runs/replays.db, 110 games), while we built 5-17 labs and 0-1 turret
                // - the turret by any builder of ours, done or under way, or one our finished labs make: the lab's first
                // constructor is how a player gets the turret. Counted from finished builders alone, the commander (no
                // turret among its options) and a Construction Vehicle still in the lab read `alt=inf tur=inf`, and a
                // second Bot Lab went up at 3:10 on 11.2 metal/s and a Hovercraft Platform at 4:41 on one extractor
                // (v2a03 f=5086 team 1, f=6181 team 0: `armcv done=false`); the Comet Catcher winners' first turret
                // at a median 6.2 min, ours at 20.7 and 22.0
                let made_by_labs = self
                    .world
                    .own
                    .values()
                    .filter(|q| q.done)
                    .filter_map(|q| self.def(q.def).filter(|qd| qd.factory))
                    .flat_map(|qd| qd.options.iter().copied());
                let (turret, turret_def) = self
                    .world
                    .own
                    .values()
                    .map(|q| q.def)
                    .chain(made_by_labs)
                    .filter_map(|id| self.def(id).filter(|qd| qd.builder && qd.mobile))
                    .flat_map(|qd| qd.options.iter())
                    .filter_map(|&t| self.def(t))
                    .filter(|t| t.builder && !t.mobile && !t.factory && t.build_speed > 0.0)
                    .map(|t| (eco.cost(t) / t.build_speed, Some(t)))
                    .fold((f32::INFINITY, None), |a, x| if x.0 < a.0 { x } else { a });
                // - and any new lab, not a twin alone: the same metal through a finished lab of ours with the turrets
                // that draw it is the other way to spend it, worth what that lab makes of it less those turrets. A
                // twin makes the same, so it is worth the turrets it saves (as before); a Hovercraft Platform beside our
                // Bot Lab is worth only what its units add over the Bot Lab's. Weighed against nothing, a platform read
                // `made=6511 v=5807` with the metal's other use left out (owner's game on Otago, 2026-12-06,
                // `lab:armhp@8416,1216`), and Hovercraft Platforms went up on land maps (owner, 2026-12-06: "a lab where
                // you produce nothing is completely worthless unlike a build turret"; sim self68: 1 Bot Lab, 12 turrets)
                // - a lab of a tier we have none of, where an ally has one or builds one: its constructors can be bought
                // there, and our own labs make units of the metal left. In v1a96 (4v4, Salt Reef) five advanced labs went
                // up in our four teams, each weighed as if no ally had any
                let (ally_v, ally_m, ally_e) = self.from_allies(g, eco, d, flow * left, e_free * left);
                let alt = if turret.is_finite() && flow > 0.0 {
                    self.world
                        .own
                        .values()
                        .filter(|q| q.done)
                        .filter_map(|q| self.def(q.def).filter(|qd| qd.factory && qd.build_speed > 0.0).map(|qd| (qd, q.pos)))
                        // - a lab of ours is the other way only where a turret can stand in its reach (`site`, kept per
                        // ground: asked again only when ground opens). Priced as if one could, a second Gantry read
                        // `made=62650 alt=497 v=-7405` against turrets that had no site at any lab (`armnanotc:nosite`
                        // 163 times from 26:00, the labs ringed by 63 Solars and 47 towers), and 30,000 metal sat in
                        // the store to 36:00 while one Gantry made one Titan at a time (sim dc_3 f=60445)
                        .filter(|&(_, lp)| {
                            turret_def.is_some_and(|t| self.site(g, t.id, lp, t.build_distance).is_some())
                        })
                        // one of each kind, as above: the same units of the same metal
                        .scan(std::collections::BTreeSet::new(), |seen, x| Some(seen.insert(x.0.id).then_some(x)))
                        .flatten()
                        .filter_map(|(ld, lp)| {
                            let (ldm, _) = self.lab_draw(ld);
                            (ldm > 0.0).then(|| {
                                // - a lab of the same kind fed the same metal and energy makes the same units: its own
                                // output is the twin's. Valued again at its own place, our Vehicle Plant read `ours=11207`
                                // against the twin's `made=16370` (the constructors' streams read from each place), the
                                // twin was worth `alt=5377` over the turrets, and a second Vehicle Plant went up at 3:29 on
                                // 13.5 metal/s with the store at 5 (the gate's game in memory, 2026-12-16, f=6273 `#1154
                                // lab:armvp@1072,2448 v=1996`, the duplab stop at 5:11; also sim shot21 f=7443, a Bot Lab
                                // on 22 metal/s); the same-map winners stand one lab of a kind then
                                let out = if ld.id == d.id {
                                    made
                                } else {
                                    let (m, e) = (flow * left - ally_m, (e_free * left - ally_e).max(0.0));
                                    self.lab_output_value(g, eco, ld, lp, m, e, tt + tb, left) + ally_v
                                };
                                (made - out + flow / ldm * ld.build_speed * turret, out)
                            })
                        })
                        .fold((f32::INFINITY, 0.0), |a, x| if x.0 < a.0 { x } else { a })
                } else {
                    (f32::INFINITY, 0.0)
                };
                // (what the lab we have makes of the same metal, logged as `ours=`, to see what the twin is set against)
                let (alt, ours_out) = alt;
                let v = v.min(alt + eyes_v - cost_left - e_bought);
                // at face, metal at 1: the job's record prices pM (`worth / drawn` of the jobs under way), so a lab valued
                // at pM fed pM itself (rs085: `pM=10.56` at 23:00 with metal stalled and 183 energy/s wasted, extractors
                // at v=36404 and a converter at 154)
                // - all of it at that price, what it costs and the turrets' way (`alt`) too, as `priorities` ranks the frame
                // by it. With only what it makes at 1 and its cost still at pM, a lab was worth less at face the dearer metal
                // was: the shared Advanced Vehicle Plant of v1a110's T0 (8:26, pM=6.69) read `v=59739 made=108051
                // cost=17673`, its face nothing, and stood 1.01 a metal in the ranking, behind each fresh Pounder at 3.40, and
                // took ten minutes for a forecast of 147 s
                let fe = Eco {
                    p_m: 1.0,
                    ..eco.clone()
                };
                let face = if eco.p_m > 1.0 {
                    let made_f = self.lab_output_value(
                        g,
                        &fe,
                        d,
                        pos,
                        flow * left,
                        e_free * left,
                        tt + tb,
                        left,
                    );
                    let kept_f = if disp > 0.0 {
                        self.shared_output(g, &fe, &sharing, disp, e_free, from, end)
                    } else {
                        0.0
                    };
                    let cost_f = lab_cost(&fe, d, done_part, kept_m(kept_f), moved_part);
                    lab_face(made_f + asked, kept_f, alt / eco.p_m, cost_f, eyes_v / eco.p_m)
                } else {
                    v
                };
                // the lab is planned once it would pay fed in full: the extractors that feed it are worth its draw
                // (an extractor and the lab that spends it are one decision - neither pays without the other)
                if v > 0.0
                    || (flow < dm
                        && self.lab_output_value(
                            g,
                            eco,
                            d,
                            pos,
                            dm * left,
                            e_free * left,
                            tt + tb,
                            left,
                        ) > d.value(ev))
                {
                    planned = planned.max(dm);
                    if de > planned_e.1 {
                        planned_e = (dm, de);
                    }
                }
                // what each constructor kind we have none of would do, told with the lab: its upgrades are the reason for an
                // advanced lab, which was worth over nothing in only 4 of v1a114's 153 prices, and nothing said why
                let con_note: String = d
                    .options
                    .iter()
                    .filter(|&&o| !self.world.own.values().any(|q| q.def == o))
                    .filter_map(|&o| self.def(o).zip(self.cv_note.borrow().get(&(o, true)).cloned()))
                    .map(|(c, n)| format!(" con={}{n}", c.name))
                    .collect();
                let note = format!("[{lab_note} asked={asked:.0} frame={done_part:.2} alt={alt:.0} ours={ours_out:.0} ally={ally_v:.0}:{} tur={turret:.2} cost={cost_left:.0} bp={:.0} free={free:.1} owed={owed:.0} disp={disp:.1} kept={kept:.0} dm={dm:.1} left={left:.0} eFree={e_free:.1} eBought={e_bought:.0} made={made:.0} split={} stakes={:.0} us={:.0} en={:.0}{eyes_note}{con_note}]", self.ally_labs.iter().map(|l| format!("T{}/{}/{}/{:.0}s", l.team, l.lab, self.def(l.def).map_or("?", |q| q.name.as_str()), l.wait)).collect::<Vec<_>>().join("+"), b.build_speed + spare, split_own, crate::brain::army::stakes_of(self), self.our_force().strength(), self.enemy_force().strength());
                out.push(Pick {
                    def: opt,
                    pos,
                    value: v,
                    face,
                    busy: tt + tb,
                    what: "lab",
                    note,
                    from: 0.0,
                    pair: None, risk: 0.0, fight: None,
                });
            }
        }
        (cx.planned, cx.planned_e, cx.lab_rate) = (planned, planned_e, lab_rate);
        Then::NextKind
    }
}

/// The metal a second a lab drawing `dm` takes over from our other spending (`spend`), beyond the `free` metal it has: the
/// two together never more than `pays`, what our income and store pay a second. The free metal is part of that income:
/// held to `pays` alone, it was counted twice. At 0:13 of v1a88's opening 4.9 a second were all there was, all of it
/// free, and 2.7 more were moved: the Bot Lab read as fed its whole 7.6, more metal as worth 1 to it, and the second
/// extractor went behind the lab
fn moved(dm: f32, free: f32, spend: f32, pays: f32) -> f32 {
    (dm - free).max(0.0).min(spend).min((pays - free).max(0.0))
}

/// What a lab still costs at the metal price of `eco`: its price less what its frame has (`done`), and for the part of its
/// metal taken from our labs (`moved`), what they make of a metal (`kept_m`) where that is more than the price
fn lab_cost(eco: &Eco, d: &Def, done: f32, kept_m: f32, moved: f32) -> f32 {
    (eco.cost(d) + (kept_m - eco.p_m).max(0.0) * (d.cost_m - eco.spill_m).max(0.0) * moved) * (1.0 - done)
}

/// A lab's worth with metal at 1, every term at that price: what it makes over what our labs would (`kept`), or over the
/// turrets that draw the same (`alt`) where that is less, with what its eyes show, less its cost
fn lab_face(made: f32, kept: f32, alt: f32, cost: f32, eyes: f32) -> f32 {
    (made - kept).min(alt) + eyes - cost
}

#[cfg(test)]
mod lab_face_tests {
    use super::*;

    /// An Advanced Vehicle Plant: 2,600 metal, 16,000 energy
    fn plant() -> Def {
        Def { cost_m: 2600.0, cost_e: 16000.0, ..Default::default() }
    }

    /// The economy at a price of metal
    fn at(p_m: f32) -> Eco {
        Eco { p_m, p_e: 0.017, e_make: 0.017, ..Default::default() }
    }

    // v1a110 T0 8:26: made 108,051, kept 26,849 and alt 84,701 at pM 6.69. A fresh Pounder stood at 3.40 a metal
    #[test]
    fn a_shared_lab_stands_before_a_pounder_while_metal_is_dear() {
        let cost = lab_cost(&at(1.0), &plant(), 0.0, 0.0, 1.0);
        let face = lab_face(108051.0 / 6.69, 26849.0 / 6.69, 84701.0 / 6.69, cost, 0.0);
        assert!((face + cost) / cost > 3.40, "{face}");
        // its cost at the dear price, as it was: worth nothing
        let dear = lab_cost(&at(6.69), &plant(), 0.0, 0.0, 1.0);
        assert!(lab_face(108051.0 / 6.69, 26849.0 / 6.69, 84701.0 / 6.69, dear, 0.0) < 0.0);
    }

    // the opposite: a twin the turrets do the work of is worth nothing, however much it makes
    #[test]
    fn a_twin_the_turrets_replace_is_worth_nothing() {
        let cost = lab_cost(&at(1.0), &plant(), 0.0, 0.0, 1.0);
        assert!(lab_face(50000.0, 0.0, 800.0, cost, 0.0) < 0.0);
    }

    // and metal our labs make more of than its price is charged at what they make of it, a frame half built at half
    #[test]
    fn metal_taken_from_our_labs_costs_what_they_make_of_it() {
        let (eco, d) = (at(1.0), plant());
        let plain = lab_cost(&eco, &d, 0.0, 0.0, 1.0);
        assert!((lab_cost(&eco, &d, 0.0, 2.5, 1.0) - plain - 1.5 * 2600.0).abs() < 1.0);
        assert!((lab_cost(&eco, &d, 0.5, 0.0, 1.0) - plain / 2.0).abs() < 1.0);
    }
}

#[cfg(test)]
mod moved_tests {
    use super::moved;

    // v1a88 at 0:13: all of the 4.9 a second is free already, nothing is left to move
    #[test]
    fn free_metal_is_not_moved_a_second_time() {
        assert_eq!(moved(7.6, 4.9, 6.1, 4.9), 0.0);
        assert!((moved(7.6, 3.0, 6.1, 4.9) - 1.9).abs() < 0.01);
    }

    // the opposite: all income spent and none free, a lab still takes that metal over, up to its draw (rs080's advanced
    // Bot Lab, never built while all income was spent)
    #[test]
    fn spent_metal_still_moves_to_the_lab() {
        assert_eq!(moved(7.6, 0.0, 20.0, 20.0), 7.6);
        assert_eq!(moved(30.0, 0.0, 20.0, 25.0), 20.0);
    }
}

impl Brain {
    /// What a lab `d` at `pos` makes of `flow` metal a second over `left` seconds from `start`, with the energy left free
    /// (`e_free` a second) or with the energy it needs bought from the cheapest energy producer our builders can put up,
    /// whichever leaves more: (made, the energy a second it runs on, the producers' price). Valued on the free energy
    /// alone, nothing spending read as energy to spare (pE=0.017) and a new lab or turret as unfed: a second Bot Lab at
    /// `free=32.0 eFree=14.1 made=3461 v=-257` with metal at 1643/1750 and 34 metal/s coming in (sim self77 f=8100-8926;
    /// the same-map winners bank 217 at 5:00). A player builds the lab, or the turret, with its energy
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fed_output(
        &self,
        g: &Game,
        eco: &Eco,
        d: &Def,
        pos: Vec3,
        flow: f32,
        e_free: f32,
        start: f32,
        left: f32,
    ) -> (f32, f32, f32) {
        let made_free = self.lab_output_value(g, eco, d, pos, flow * left, e_free * left, start, left);
        let (ldm, lde) = self.lab_draw(d);
        let e_need = if ldm > 0.0 { flow * lde / ldm } else { 0.0 };
        if e_need <= e_free {
            return (made_free, e_free, 0.0);
        }
        let per_e = self
            .world
            .own
            .values()
            .filter(|q| q.done)
            .filter_map(|q| self.def(q.def).filter(|qd| qd.builder && qd.mobile))
            .flat_map(|qd| qd.options.iter())
            .filter_map(|&t| self.def(t))
            // what it makes, its negative upkeep with it (`energy_rate`): a Solar Collector's 20 energy a second is an
            // upkeep of -20, its `make_e` 0. Read from `make_e` alone, no producer the commander can build counted, energy
            // could never be bought, and a lab whose energy the next jobs had taken read `eFree=0.0 eBought=0 made=0
            // v=-624`: the Vehicle Plant fell out of the commander's plan at f=318 and was never built, metal spilled at
            // 2:00 (v1a57; its twin in memory the same; the same-map winners' plant up at 1:09-1:21)
            .filter_map(|t| {
                let e = crate::brain::econ::energy_rate(t, g);
                (!t.mobile && e > 0.0 && t.cost_m > 0.0).then(|| eco.cost(t) / e)
            })
            .fold(f32::INFINITY, f32::min);
        if !per_e.is_finite() {
            return (made_free, e_free, 0.0);
        }
        let fed = self.lab_output_value(g, eco, d, pos, flow * left, e_need * left, start, left);
        let paid = (e_need - e_free) * per_e;
        if fed - paid > made_free {
            (fed, e_need, paid)
        } else {
            (made_free, e_free, 0.0)
        }
    }
}

impl Brain {
    /// Whether `d` is a lab of a tier above every lab of ours that stands (the game's `techlevel`, whole tiers as
    /// `decided` reads them): the tier decision's lab, its frame too, which the builders after the first finish
    pub(crate) fn tier_above(&self, d: &Def) -> bool {
        let tier = |d: &Def| d.param("techlevel").and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(1.0).floor();
        d.factory
            && !d.mobile
            && tier(d)
                > self
                    .world
                    .own
                    .values()
                    .filter(|o| o.done)
                    .filter_map(|o| self.def(o.def))
                    .filter(|q| q.factory && !q.mobile)
                    .map(tier)
                    .fold(0.0, f32::max)
    }

    /// The build power of every mobile builder of ours that stands: the power `decided` stands the next tier's lab at
    pub(crate) fn team_bp(&self) -> f32 {
        self.world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def))
            .filter(|d| d.build_speed > 0.0 && d.speed > 0.0)
            .map(|d| d.build_speed)
            .sum()
    }

    /// The build power that helps a build of `d` at `pos` besides the builder `bid`'s own: every construction turret whose
    /// reach covers the site, which helps what is framed beside it unasked (left out, the Advanced Bot Lab was weighed at one
    /// Construction Bot's 80, `bp=80 t=421 left=143`, beside 22 turrets and never built: self40).
    /// Mobile builders are not counted: the same round gives each free one its own work (command.rs `split`), so every pick
    /// of the round counted the same crew and each frame was then built by one builder. Counted, 21-24 of 69-77 jobs
    /// finished more than twice as late as their pick said and 1 early, an Advanced Solar `t=36 tb=32` done in 150 s with
    /// 4,677 metal banked, and 22 frames open at once (sims kn_0-3 against hard_aggressive, `tools/pick_close.py`); the
    /// owner's game read the Experimental Gantry at `bp=1970 t=71` and had it 16% done 11 minutes on with one builder
    /// (own1911 f=41148-52200; owner, 2026-12-21: "you stall ... and build 5 buildings at once")
    pub(crate) fn spare_bp(&self, bid: i32, pos: crate::game::Vec3, d: &Def) -> f32 {
        let _t = TimeOnDrop::new(self, "spare_bp");
        self.world
            .own
            .values()
            .filter(|q| q.done && q.id != bid)
            .filter_map(|q| self.def(q.def).filter(|qd| qd.builder && !qd.factory && !qd.mobile).map(|qd| (q, qd)))
            .filter(|(q, qd)| q.pos.d2(&pos) <= qd.build_distance + (d.xsize.max(d.zsize) * 8) as f32 / 2.0)
            .map(|(_, qd)| qd.build_speed)
            .sum()
    }
}

#[cfg(test)]
mod sharing_tests {
    use super::{labs_ordered, labs_sharing, serves};
    use crate::game::Vec3;
    use crate::world::Job;

    const BOT_LAB: i32 = 1;
    const ADV_VEHICLE: i32 = 2;
    const ADV_BOT: i32 = 3;

    /// A lab's place along one line
    fn at(x: f32) -> Vec3 {
        Vec3 { x, y: 0.0, z: 0.0 }
    }

    /// The owner's game, 2026-12-23: the Advanced Vehicle Plant ordered 6.5 s before spends the metal the Advanced Bot Lab
    /// is weighed on. Without the labs under way only the Bot Lab was in the list.
    #[test]
    fn a_lab_just_ordered_spends_the_metal_of_the_next_one() {
        let labs = labs_sharing(&[(BOT_LAB, at(0.0))], &[(ADV_VEHICLE, at(5.0), 90.0)], ADV_BOT, 63.0, 400.0);
        assert_eq!(labs.iter().map(|l| (l.0, l.2)).collect::<Vec<_>>(), vec![(BOT_LAB, 63.0), (ADV_VEHICLE, 90.0)]);
    }

    /// v1a117 T1, f=9000: the lab's frame stands and its claim is gone, but it is still the builder's job, so it is coming.
    /// The opposite: the asker's own job, a building that is no lab, and a frame nobody works on are not
    #[test]
    fn a_lab_is_coming_while_it_is_a_builders_job() {
        let build = |def| Job::Build { def, pos: at(5.0) };
        let jobs = [(10, build(ADV_BOT)), (11, build(99)), (12, Job::Reclaim(at(5.0))), (13, build(BOT_LAB))];
        let of = |bid| labs_ordered(jobs.iter().map(|(u, j)| (*u, j)), |k| k <= ADV_BOT, bid);
        assert_eq!(of(13), vec![(ADV_BOT, at(5.0), 10)]);
        assert_eq!(of(10), vec![(BOT_LAB, at(5.0), 13)]);
    }

    /// The opposite: nothing on order leaves the finished labs alone, and one done only after the new lab's time is over,
    /// or of the new lab's own kind (the same job), takes nothing from it.
    #[test]
    fn a_lab_that_comes_too_late_takes_nothing() {
        let done = [(BOT_LAB, at(0.0))];
        assert_eq!(labs_sharing(&done, &[], ADV_BOT, 63.0, 400.0).len(), 1);
        assert_eq!(labs_sharing(&done, &[(ADV_VEHICLE, at(5.0), 500.0)], ADV_BOT, 63.0, 400.0).len(), 1);
        assert_eq!(labs_sharing(&done, &[(ADV_BOT, at(5.0), 90.0)], ADV_BOT, 63.0, 400.0).len(), 1);
    }

    /// v1a153 T1 f=12287: the Vehicle Plant, due after the Bot Lab, has none of the allies' orders; the Bot Lab, weighed
    /// again beside it, keeps them, and so does a lab with no other coming
    #[test]
    fn the_allies_orders_count_for_the_lab_done_first() {
        assert!(!serves([243.0], 704.0));
        assert!(serves([704.0], 243.0));
        assert!(serves([], 704.0));
    }
}
