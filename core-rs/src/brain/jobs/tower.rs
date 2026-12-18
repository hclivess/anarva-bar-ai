//! The builder's tower jobs: kind `tower` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::{Brain, SITE};
use crate::brain::army::Force;
use crate::brain::econ::{Eco, Pick, TimeOnDrop, energy_rate, exposure, merge_kinds};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};

impl Brain {
    /// A tower where it holds ground: at an extractor of ours or on the ground their raiders cross
    pub(crate) fn job_tower(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, ev, raider, ready, .. } = *cx;
        let out = &mut cx.out;
        let towers = &mut cx.towers;
        if d.is_armed() && !d.factory && d.range_ground > 0.0 {
            // a tower holds what stands in its reach: the buildings there and what our extractors there yield over
            // the time left. It holds the share of them that it and the towers already there win against the army
            // that can come for them - the whole enemy army, the unseen part with it (rs037: BARb put 4660 metal into
            // towers and held; we had none, and lost our extractors to every raid)
            // what comes for an extractor while our army is elsewhere is the raid, not their whole army: the armed
            // units of theirs seen on our side (remembered where last seen), or before any came, one of their fastest
            // ground fighters - their army in full is met by ours (rs060: valued against en=5435, the whole army, no
            // Sentry ever ranked and none was built; 16 extractors lost to single Grunts 8:05-10:15)
            // (each site's defenders are measured against the raid that comes there, below)
            // a pick cut short weighs at the frame and from the place it began (`pick_clock`, `pick_at`), so the sites
            // it walked are walked once: redone at every retry, the walk of 81 sites charged 33 ms alone and the pick
            // was cut at the same place each frame (rs266 replayed 17:00: `looks=[2, 0, 10, 81]` at every retry, no
            // pick in 8 minutes the live game picked in)
            let mix = self.enemy_mix();
            // a site's raid and what stands behind it are kept apart from who reaches it in time, which reads our fighters
            // too: thrown away with a fighter lost, each of 36 lost a minute forecast every kind's ~112 raids again
            // (v1a16 replayed 21:00: `tower.raid` 19,729 a minute). Behind the front the raid is their raiders that hit
            // ours (`raid_aimed`): only one more of them, or one of them dead, changes it, for every site behind at once.
            // A site at the front reads the forecast, not them (`raid_aimed_lead`), and is kept: let go with the rest, each
            // raider's first hit and death priced every site again, 20 of them in minute 12 (sim who4, 12:00: `tower.raid`
            // 3,004 a game minute, 67 tower picks of about 45 sites; id0 3,488, id4 5,472 at 14:00)
            if self.tower_site_raid.get() != self.raid_gen {
                self.tower_site.borrow_mut().retain(|_, s| s.lead.1);
                self.tower_site_raid.set(self.raid_gen);
            }
            let inputs = (self.tower_gen, self.tower_fgen, mix);
            if self.tower_inputs.borrow().as_ref() != Some(&inputs) {
                // a building of ours came or went, or other fighters of theirs are seen: the sites behind a building are
                // let go where it stands (`forget_behind`). Here the front's: its raid is the forecast, of their kinds
                // seen and growing with the clock, and a site whose lead the front's has fallen to is at the front now
                let front = self.front_lead(g, ready, raider);
                self.tower_site.borrow_mut().retain(|_, s| !s.lead.1 && s.lead.0 < front);
                self.tower_seen.borrow_mut().clear();
                *self.tower_inputs.borrow_mut() = Some(inputs);
            }
            // a tower already going up, or walked to, asked whether it still pays under a new foe (`builds_on`,
            // `weigh_free`): its own place alone is weighed, whatever it comes to, and the answer is kept for no one else.
            // Asked as a kind, the answer was the best place on the map, nearly always another one: 39 of 43 tower frames
            // read `worth=-` and were left half built in the sims wp1-wp8, among them the Construction Vehicle #2064's
            // Dragon's Claw, which stood, for a Sentry 64 beside it (wp3 f=39544, the unfinished stop at 22:16)
            let asked = self.frame_up.get().filter(|f| f.0 == opt).map(|f| f.1);
            let here = |p: Vec3| asked.is_none_or(|a| a.d2(&p) < f32::EPSILON);
            let seen = self.tower_seen.borrow().get(&opt).filter(|_| asked.is_none()).cloned();
            let (best, frames) = match seen {
                Some(x) => x,
                None => {
            let them = self.enemy_mix();
            let mut best: Option<(f32, Vec3, String, f32, f32)> = None;
            // where it stands: at an extractor of ours, or on the ground their raiders cross to reach ours - a tower
            // in reach of that ground fights every raid on what lies behind it, as a player closes a gap with a line
            // of Sentries (owner, 2026-11-30: "an impenetrable line of combined llts and units ... catch the fish in
            // a net"; Hooked winners: 1415ee6a a Sentry at (1696,1104) at 0:31, between the middle extractor and the
            // pond, standing all game; f2b2c46a three at their base's mouth (2208-2272,1344-1488) by 3:11, a Guard and a
            // Twin Guard at the middle (1744-1760,1200-1344) by 3:02. rs135/rs136: Incisors and their commander walked
            // that ground into our base unopposed, 5 extractors and the lab lost)
            let _ts = TimeOnDrop::new(self, "tower.setup");
            let paths = {
                let _t = TimeOnDrop::new(self, "raid_paths");
                self.raid_paths(g)
            };
            // each building's raid path by its id: found by a scan of every path for every building at every site, the
            // tower job took 129 s of compute per game minute late in rs228 (`tower=128813/10692` at f=48600), the game
            // ran at a third of its speed
            let path_of: crate::det::HashMap<i32, &Vec<Vec3>> =
                paths.iter().map(|(id, p)| (*id, p)).collect();
            // a frame of this tower we already started is a site too, and the job there is only what is left of it; it
            // stands for every other site in its reach, as the lab's frame does (rs087). Each new site priced a whole
            // tower afresh and the frames already up counted for nothing: a builder flipped between sites 50-200 apart
            // every 15 frames, and 20 of 21 Sentry frames were left to decay (rs140 17:31-17:48: 8 frames at
            // (2112-2432,1808-1936), each `have=0`, none finished)
            let frames: Vec<(Vec3, f32)> = self
                .world
                .own
                .values()
                .filter(|q| !q.done && q.def == opt)
                .map(|q| (q.pos, q.progress.clamp(0.0, 1.0)))
                .collect();
            let mut cands: Vec<Vec3> = frames.iter().map(|f| f.0).collect();
            // (the place asked about, where no frame stands yet)
            if let Some(a) = asked.filter(|_| !cands.iter().any(|&c| here(c))) {
                cands.push(a);
            }
            // every building a raid walks to is a site, the same ones `raid_paths` leads to, spaced a tower's half-reach
            // apart: with the extractors alone, the base's Solars were never one (rs214 2:07-6:41: Incisors and a
            // Leveler killed 9 of them and then the commander, energy 0-2 stored; the only tower offered was at the
            // middle extractor (1984,1184), `tower:armllt` never at the Solar field (2536-2664,1368-1496))
            for a in self.world.own.values().filter(|a| {
                a.done
                    && self
                        .def(a.def)
                        .is_some_and(|ad| !ad.mobile && !ad.is_armed())
            }) {
                if cands.iter().all(|c| c.d2(&a.pos) >= d.range_ground / 2.0) {
                    cands.push(a.pos);
                }
            }
            for (_, p) in &paths {
                // the path's points on our side, a tower's half-reach from every site already in, as the buildings
                // are (the site is then sought within that half-reach, `site` below). Spaced along each path alone,
                // the paths to 150 buildings that share most of their ground gave 731 sites a job, of which 86 stood
                // half a reach apart, each priced for every builder (rs265 decide 20:00: `tower=12926` ms a game
                // minute, 585933 sites)
                for q in p
                    .iter()
                    .filter(|q| q.d2(&self.home) < q.d2(&self.enemy_home))
                {
                    if cands.iter().all(|c| c.d2(q) >= d.range_ground / 2.0) {
                        cands.push(*q);
                    }
                }
            }
            // a fighter stands in one place: it holds the site it reaches first, and the raid takes the others (rs137:
            // the commander counted at every site, `have=1197` against `en=214` everywhere, no Sentry ranked above
            // -104; Incisors and a Rascal killed three Solars at the start 2:13-2:23 while it fought at (2133,1332))
            let fighters: Vec<(Vec3, &Def)> = self
                .world
                .own
                .values()
                .filter(|u| u.done)
                .filter_map(|u| {
                    self.def(u.def)
                        .filter(|ud| (self.is_fighter(ud) || ud.commander) && !ud.flies)
                        .map(|ud| (u.pos, ud))
                })
                .collect();
            let reach = |(p, ud): &(Vec3, &Def), at: Vec3| {
                self.walk_own(ud, *p, at, ud.range_ground)
            };
            let holds: Vec<usize> = fighters
                .iter()
                .map(|f| {
                    (0..cands.len())
                        .min_by(|&i, &j| reach(f, cands[i]).total_cmp(&reach(f, cands[j])))
                        .unwrap_or(0)
                })
                .collect();
            // what the tower's metal makes instead: the fighters our lab turns it into (its best fighter by the share it
            // moves, as the extractor job prices metal), which hold the site too if they get there in time, and every
            // other site and the attack besides. A player puts a tower only where the army it would have been can't be
            // in time: valued against no alternative, every tower worth its metal went up while the lab stood short of
            // metal (rs185: 37 Light Laser Towers, 3145 metal against BARb's 935, our metal stalled from 3:00 to the end
            // and our army 204 against 573 at 4:00, 703 against 1665 at 10:00; the Hooked winners 1415ee6a and
            // f2b2c46a one to three Sentries by 4:00, armies 540-650 and 364 by 2:00-3:00, runs/replays.db stats)
            let alt_lab: Option<(Vec3, f32, &Def)> = self
                .world
                .own
                .values()
                .filter(|q| q.done)
                .filter_map(|q| {
                    self.def(q.def)
                        .filter(|ld| ld.factory && !ld.flies)
                        .map(|ld| (q.pos, ld))
                })
                .filter_map(|(lp, ld)| {
                    ld.options
                        .iter()
                        .filter_map(|&x| self.def(x))
                        .filter(|fd| self.is_fighter(fd) && !fd.flies)
                        .map(|fd| (fd, fd.value(ev).max(f32::EPSILON)))
                        .max_by(|a, b| {
                            (self.fighter_value(a.0) / a.1)
                                .total_cmp(&(self.fighter_value(b.0) / b.1))
                        })
                        .map(|(fd, _)| (lp, ld.build_speed, fd))
                })
                .next();
            // and the lab's next fighters stand in one place as the living ones do (`holds`): the site they reach first.
            // Counted at every site, each read guarded by all the lab would make until the raid had won there, and no
            // Sentry went up (sim tw1 f=8506-17296: `lab=34.9` to `40.3`, `have=6411 with=6727`, the best site below
            // nothing; one Sentry at 8:00 in vz1, vz6 and vz7 against 8, 15 and 6 of the same-map winners 57d1df6a,
            // 18a2046b and ea25036b, most within a minute of the extractor they stand at)
            let lab_holds: Option<usize> = alt_lab.and_then(|(lp, _, fd)| {
                (0..cands.len()).min_by(|&i, &j| reach(&(lp, fd), cands[i]).total_cmp(&reach(&(lp, fd), cands[j])))
            });
            // only metal the store can't pay comes out of the lab's fighters: stored metal waits for a spender
            let displaced =
                ((d.cost_m - eco.m_cur) / d.cost_m.max(f32::EPSILON)).clamp(0.0, 1.0);
            // a tower of another kind going up in reach guards here as well, framed or ordered by another builder:
            // counted by its own kind's frames only, a Dragon's Claw read `have=0` beside the Light Laser Tower
            // just ordered at the same extractor (rs156 0:50: `armdl@2976,112 have=0` 16 px from `armllt@2976,128`;
            // three towers before the lab, which stood at 3:53). The same at every site: taken once, not walked over
            // every unit of ours at each site
            let armed_up: Vec<(&Def, Vec3)> = self
                .world
                .own
                .values()
                .filter(|q| q.done && q.id != o.id)
                .filter_map(|q| match q.job {
                    crate::world::Job::Build { def, pos } => Some((def, pos)),
                    _ => None,
                })
                .chain(
                    self.world
                        .own
                        .values()
                        .filter(|q| !q.done && q.def != opt)
                        .map(|q| (q.def, q.pos)),
                )
                .filter_map(|(k, p)| {
                    self.def(k)
                        .filter(|kd| !kd.mobile && kd.is_armed())
                        .map(|kd| (kd, p))
                })
                .collect();
            // how often a raider comes for any one building of ours on our side: the visits so far over the time played and
            // the buildings standing there (`raid_visits`)
            let visit_rate = {
                let n = self
                    .world
                    .own
                    .values()
                    .filter(|q| q.done && q.pos.d2(&self.home) < q.pos.d2(&self.enemy_home))
                    .filter(|q| self.def(q.def).is_some_and(|qd| !qd.mobile && !qd.is_armed()))
                    .count() as f32;
                self.raid_visits.1 / (g.frame as f32 / crate::brain::FPS).max(f32::EPSILON) / n.max(1.0)
            };
            drop(_ts);
            let _tl = TimeOnDrop::new(self, "tower.loop");
            // the sites are counted against the frame's ceiling (`may_take`): 8 builders' sites took 22 ms of one
            // frame (rs266 replayed, 30:00: `tower.loop=22/8`, `tower.raid=14/211`); past it the pick goes on next frame
            let n_sites = if self.may_take(SITE, cands.iter().filter(|c| here(**c)).count() as i64) { cands.len() } else { 0 };
            // what stands behind a site is read out to the longest reach of any tower this builder can put up, once
            // for every kind: read out to the first kind's own, every longer kind found it short and read it again
            // (od96's 20 sims: `tower.behind_miss` 1,777 calls a game minute against od94's 1,430, `tower.raid` 1,969)
            let reach_all = b
                .options
                .iter()
                .filter_map(|&k| self.def(k))
                .filter(|t| t.is_armed() && !t.factory && !t.mobile && t.range_ground > 0.0)
                .map(|t| t.range_ground)
                .fold(d.range_ground, f32::max);
            for (ci, &at) in cands.iter().enumerate().take(n_sites).filter(|c| here(*c.1)) {
                let tb = self.build_secs(eco, b.build_speed, d);
                let tt = self.walk_own(b, at, o.pos, 0.0);
                // the raid it fights: the first to stand at its site, or the one standing there once it is up, if
                // that is later (raid_first, the extractors' raid; it was the units seen on our side, the same at
                // every site and none from the unseen)
                // when their first raider can stand here (`raid_first`'s clock: their lab and raider from the start, or
                // the nearest seen); the raid is asked once, at the later of that and the tower's standing. Asked first
                // at the raid's own time and thrown away when the tower stood later, it was worked out for nothing at
                // every site (gate06 replayed, 15:00: the later time at all 38,556 sites, 16,302 first raids worked out
                // and dropped, `tower.raid=226` ms)
                let raid_at = self.raid_home(at, ready, raider)
                    .min(self.foe_reach(g, at));
                // one site's raid and what stands behind it is the same for every kind of tower: the kind changes only
                // how far it reaches (what of it the tower holds, below) and, when the tower stands after their first
                // raider could, the later raid it meets (`raid_then`). Kept by kind, the same raid and the same buildings
                // were worked out once for every kind at every site: od94's 20 sims, `tower.raid` 2,406 calls a game
                // minute, over the limit of 2,160, 30,710 of them in seed 0's first 20 minutes with only 1,627 forecasts
                // among them; the rest read the lead and their raiders behind our front, which no kind changes
                let then = tt + tb > raid_at;
                let kept = |k: i32| {
                    self.tower_site
                        .borrow()
                        .get(&(k, at.x.to_bits(), at.z.to_bits()))
                        .cloned()
                        .filter(|s| s.raid.is_empty() || s.ids.0 >= d.range_ground)
                };
                let memo = kept(-1).filter(|s| !(s.first && then)).or_else(|| if then { kept(opt) } else { None });
                let site = match memo {
                    Some(x) => x,
                    None => {
                    // which forecast was worked out: none (behind the front), the first raid, or the kind's later one
                    let ran = std::cell::Cell::new(0u8);
                    let (lead, (raid, _, _)) = {
                        let _t = TimeOnDrop::new(self, "tower.raid");
                        // aimed: a tower behind our front meets the raid only once the front is past (Brain::raid_aimed)
                        self.raid_aimed_lead(g, at, ready, raider, || {
                            if then {
                                ran.set(2);
                                self.raid_then(g, at, tt + tb)
                            } else {
                                ran.set(1);
                                self.raid_first_memo(g, at, ready, raider)
                            }
                        })
                    };
                    // one entry per kind: force_of weighs each pair of kinds, so a raid of 40 Grunts listed one by one
                    // against 100 buildings one by one was 4000 pairs for what 2 kinds against 10 tell (rs228 f=48600)
                    // behind the front with no raider of theirs there now, the raid is the next one: one more like the last
                    // that came (`raid_last`), weighed below at its chance to come here. Read as none, a site at home was
                    // worth a Sentry only while a raider lived: worth ~5,000 with Gator #1183 alive, passed over once it was
                    // dead, and the next came to bare extractors (sim cal19_5 f=8059-8944, f=11683; 82 extractors lost
                    // before 8:00 in cal18_1-16, each seen a median of 26 s ahead. The same-map winners 57d1df6a,
                    // 18a2046b and ea25036b have 4 towers at 5:00 in the median, we 2)
                    let next = !lead.1 && raid.is_empty() && self.raid_last.is_some();
                    let raid = if next { self.raid_last.iter().map(|&k| (k, 1.0)).collect() } else { merge_kinds(&raid) };
                    // who holds it (the towers, the fighters, the guard) is measured against the raid it meets, as the raid is measured against them (`bare`):
                    // measured against every unit their faction has (`enemy_mix` before any is seen), the lab's first Pawn
                    // read `have=16` against one Rover's `bare=54`, and a Sentry went up at 0:59, three more before the lab
                    // at 4:05 (rs170: `tower:armllt@3008,256 v=6401 ... en=0 bare=54 guard=31` over `lab v=3171`)
                    let vs_raid = if raid.is_empty() {
                        them.clone()
                    } else {
                        raid.clone()
                    };
                    // each kind's dps against the raid once a site, for the towers and the fighters alike: it was worked out
                    // for every building and fighter of ours, kind by kind again (rs266 31:00 replayed: `tower=4455/1886` ms)
                    let mut kind_dps: crate::det::HashMap<i32, f32> = Default::default();
                    // behind it: what their raid can reach only through its reach - the ground it walks up to where it stands
                    // to fire (raider_stand). A building merely in reach is not guarded when the raider fires on it from
                    // outside (rs237: middle extractor 321 from our Sentry, killed 6 times by Gators firing from the west)
                    let r_raid = self.raid_reach(&raid);
                    let mut behind: Vec<crate::brain::Behind> = Vec::new();
                    let _tb = TimeOnDrop::new(self, "tower.behind");
                    // one answer a site for every tower kind: each way's distance, kept out to the longest reach asked
                    // there, and a kind reaching no farther reads it. Kept by the kind's reach too, every kind weighed at a
                    // site scanned every building's way again: 243 scans in one frame once a building finished and the
                    // answers were let go, 17 ms of a 34 ms frame (v1a33 f=26431, `tower.behind_miss=17/243`)
                    let key = (at.x.to_bits(), at.z.to_bits(), r_raid.to_bits());
                    // where no raid comes nothing is looked for behind it: the site is passed over below
                    let none: std::rc::Rc<(f32, Vec<(i32, f32, f32)>)>;
                    let cached = if raid.is_empty() {
                        none = std::rc::Rc::new((reach_all, Vec::new()));
                        Some(none)
                    } else {
                        self.behind_cache.peek(&key).filter(|c| c.0 >= reach_all)
                    };
                    // with each one the metal of the spot it stands on (an extractor's; none for the rest): the same spot
                    // every time, found once instead of at every site for every builder
                    let ids = cached.unwrap_or_else(|| {
                        let _tm = TimeOnDrop::new(self, "tower.behind_miss");
                        let ways = self.raid_ways(r_raid, &path_of);
                        let ids: std::rc::Rc<(f32, Vec<(i32, f32, f32)>)> = std::rc::Rc::new((
                            reach_all,
                            ways.iter()
                                .filter_map(|w| w.near(at, reach_all).map(|near| (w.id, w.spot, near)))
                                .collect(),
                        ));
                        if !self.budget.cut() {
                            self.behind_cache.put(key, ids.clone());
                        }
                        ids
                    });
                    // everything behind out to the reach the answer was kept for (`ids.0`), each with the reach a tower
                    // needs to hold it: a building, the reach to its way; a tower of ours, that and the reach to it too
                    for (q, spot, near) in ids
                        .1
                        .iter()
                        .filter_map(|(i, m, n)| self.world.own.get(i).map(|q| (q, *m, *n)))
                        .filter(|(q, _, _)| q.done)
                    {
                        let Some(qd) = self.def(q.def).filter(|qd| !qd.mobile) else {
                            continue;
                        };
                        if qd.is_armed() {
                            kind_dps.entry(qd.id).or_insert_with(|| self.dps_vs(qd, &vs_raid));
                            behind.push(crate::brain::Behind {
                                reach: near.max(q.pos.d2(&at)),
                                armed: true,
                                def: qd.id,
                                value: 0.0,
                                rate: 0.0,
                                hp: qd.health,
                            });
                        } else {
                            let metal = if qd.is_mex() { spot * qd.extracts } else { 0.0 };
                            // and an energy building what it makes over the time left, at the converter's rate as its cost
                            // is: priced at its build cost alone, the base's 8 Solars read `worth=671` against an Incisor
                            // raid, the tower lost to it (v=-6081), and the energy it cost left the commander without its
                            // D-gun (rs214 3:01 decide `tower:armllt@2536,1496 worth=671 have=1207 en=1642`; dead at 8:38)
                            let energy = energy_rate(qd, g).max(0.0) / ev.max(f32::EPSILON);
                            behind.push(crate::brain::Behind {
                                reach: near,
                                armed: false,
                                def: qd.id,
                                value: qd.value(ev),
                                rate: metal + energy,
                                hp: if q.hp > 0.0 { q.hp } else { qd.health },
                            });
                        }
                    }
                    // our fighters that reach it before the raid has killed what stands there hold it as a tower does:
                    // a tower pays where the army can't be in time (rs062: both Dragon's Claws at the start, 250 out,
                    // where the army stood; all 21 extractors lost stood 400-1700 from them)
                    drop(_tb);
                    let x = std::rc::Rc::new(crate::brain::TowerSite {
                        lead,
                        next,
                        first: ran.get() == 1,
                        r_raid,
                        ids,
                        raid,
                        en: Default::default(),
                        vs_raid,
                        behind,
                        kind_dps,
                    });
                        if !self.budget.cut() {
                            // the kind's own only where its later raid was worked out; every kind's otherwise
                            let k = if ran.get() == 2 { opt } else { -1 };
                            self.tower_site.borrow_mut().insert((k, at.x.to_bits(), at.z.to_bits()), x.clone());
                        }
                        x
                    }
                };
                // no raid is forecast here and none of theirs that hit ours lives: what stands here stands with or without
                // a tower, so one guards nothing. Weighed on, nothing of ours against nothing of theirs read as half
                // held (`share(0, 0)`), and the tower was credited with the other half: 350 of 1,198 towers weighed
                // in the sims wo1-wo8, a Sentry at v=15826 with `have=0 en=0 bare=0` (f=16218)
                if site.raid.is_empty() {
                    continue;
                }
                let (raid, vs_raid) = (&site.raid, &site.vs_raid);
                // the raid against this kind alone, once a site
                let en = *site.en.borrow_mut().entry(opt).or_insert_with(|| self.force_of(raid, &[(opt, 1.0)]).strength());
                // what of it this kind holds: what stands within its reach, the buildings over the time left once it stands
                let left = (h - tt - tb).max(0.0);
                let (mut site_worth, mut site_have, mut hp, mut covered) = (0.0f32, Force::default(), 0.0f32, 0);
                let mut stands_v: Vec<(i32, f32)> = Vec::new();
                for e in site.behind.iter().filter(|e| e.reach <= d.range_ground) {
                    if e.armed {
                        site_have = Force {
                            dps: site_have.dps + site.kind_dps.get(&e.def).copied().unwrap_or(0.0),
                            hp: site_have.hp + e.hp,
                        };
                    } else {
                        covered += 1;
                        stands_v.push((e.def, 1.0));
                        site_worth += e.value + e.rate * left;
                        hp += e.hp;
                    }
                }
                let stands = &stands_v;
                // the next raider may go elsewhere: what stands here is at stake at the chance that one of the visits to
                // come, at the rate they came so far, is to a building behind this site, over the time the tower stands
                let chance = if site.next { 1.0 - (-visit_rate * covered as f32 * (h - tt - tb).max(0.0)).exp() } else { 1.0 };
                let worth = site_worth * chance;
                let mut have = site_have;
                // what stands armed there whether or not a unit of ours comes: the towers, built and begun
                let mut fixed = site_have;
                let kind_dps = std::cell::RefCell::new(site.kind_dps.clone());
                let tower = |t: &Def| Force {
                    dps: *kind_dps
                        .borrow_mut()
                        .entry(t.id)
                        .or_insert_with(|| self.dps_vs(t, vs_raid)),
                    hp: t.health,
                };
                let raid_dps = self.force_of(&raid, &[(d.id, 1.0)]).dps;
                // within the horizon every job is valued over: a raid that can't hurt what stands there (no dps) read
                // `t_kill` ~3e10 and every fighter "in time" (rs186: `by=32212254720` in the tower notes)
                let t_kill = (hp / raid_dps.max(f32::EPSILON)).min(h);
                for (_, fd) in fighters
                    .iter()
                    .enumerate()
                    .filter(|(k, fd)| holds[*k] == ci && reach(fd, at) <= t_kill)
                {
                    let f = tower(fd.1);
                    have = Force {
                        dps: have.dps + f.dps,
                        hp: have.hp + f.hp,
                    };
                }
                // before we have a fighter, the lab's first one holds the site if it stands there before their first
                // raider can (one clock for both: their lab and raider from the start, ours from now). A player puts the
                // lab up first because its units get to every extractor before the raid does, and a tower guards only
                // where they can't (rs158 0:59-2:34: four Light Laser Towers before the lab, each `have=0 en=0`, the lab
                // done at 4:27 and outplayed at 6:00; the Hooked winner 1415ee6a one Sentry, lab at 0:54). In time is
                // before the raid has killed what stands there, as for the fighters above: a weak early raider still
                // needs `t_kill` (rs161 0:49: `from=22 en=0 guard=-1`, a Light Laser Tower at v=7000 over the lab's 3171,
                // four towers before the lab, the lab done at 3:06)
                let guard = if fighters.iter().any(|f| !f.1.commander) {
                    None
                } else {
                    self.guards_by(g, at, raid_at + t_kill)
                };
                if let Some((gd, k)) = guard {
                    let f = self.force_of(&[(gd, k)], &vs_raid);
                    have = Force {
                        dps: have.dps + f.dps,
                        hp: have.hp + f.hp,
                    };
                }
                // and the fighters our lab makes until then: out at its build power or our metal income, whichever is less,
                // then the walk. A player builds a tower only where the army it will have can't be in time; counting the
                // fighters standing alone, a raid too weak to kill quickly (`by=795`: all of the horizon) read every site
                // held by nothing, and the first constructor's first job was a Light Laser Tower 430 from home ahead of 20
                // open extractors (sim cvseq21 f=2266: `tower:armllt@1184,3280 v=6745 [worth=4496 have=0 ... alt=0/n0.00]`
                // against `mex v=2291`; 3 extractors at 3:00, the Comet Catcher winners 5.8)
                let mut lab_n = 0.0f32;
                if let Some((lp, lbp, fd)) = alt_lab.filter(|_| lab_holds == Some(ci)) {
                    let rate = (lbp / fd.build_time.max(f32::EPSILON))
                        .min(eco.m_inc / fd.cost_m.max(f32::EPSILON));
                    lab_n = ((raid_at + t_kill - reach(&(lp, fd), at)).max(0.0) * rate).max(0.0);
                    if lab_n > 0.0 {
                        let f = self.force_of(&[(fd.id, lab_n)], &vs_raid);
                        have = Force {
                            dps: have.dps + f.dps,
                            hp: have.hp + f.hp,
                        };
                    }
                }
                let f = tower(d);
                // the frames in its reach go up as the job at their own site; here they stand as towers
                let own_frame = frames.get(ci).map(|fr| fr.1);
                for _ in frames.iter().enumerate().filter(|(k, fr)| {
                    Some(*k) != (ci < frames.len()).then_some(ci)
                        && fr.0.d2(&at) <= d.range_ground
                }) {
                    have = Force {
                        dps: have.dps + f.dps,
                        hp: have.hp + f.hp,
                    };
                    fixed = Force {
                        dps: fixed.dps + f.dps,
                        hp: fixed.hp + f.hp,
                    };
                }
                for &(qd, qp) in &armed_up {
                    if qp.d2(&at) <= d.range_ground {
                        let t = tower(qd);
                        have = Force {
                            dps: have.dps + t.dps,
                            hp: have.hp + t.hp,
                        };
                        fixed = Force {
                            dps: fixed.dps + t.dps,
                            hp: fixed.hp + t.hp,
                        };
                    }
                }
                let with = Force {
                    dps: have.dps + f.dps,
                    hp: have.hp + f.hp,
                };
                // without the tower the raid fights what stands there - our fighters in time and the buildings, which
                // don't shoot back - not a tower (rs138: Grunts read `en=0` against a Sentry that outranges them, and
                // with nothing of ours there `share(0, 0)` held half; the Grunts killed 4 extractors and the lab 2:28-5:03)
                let mut vs = stands.clone();
                vs.extend(
                    fighters
                        .iter()
                        .enumerate()
                        .filter(|(k, fd)| holds[*k] == ci && reach(fd, at) <= t_kill)
                        .map(|(_, fd)| (fd.1.id, 1.0)),
                );
                vs.extend(guard);
                if let Some((_, _, fd)) = alt_lab.filter(|_| lab_n > 0.0) {
                    vs.push((fd.id, lab_n));
                }
                let vs = merge_kinds(&vs);
                let en_bare = if vs.is_empty() {
                    en
                } else {
                    self.force_of(&raid, &vs).strength()
                };
                // our fighters, the commander and the lab's next units are there as often as they have been: of their
                // raiders that hit ours on our side, the share we killed (`hit_book`), this forecast counted as one more
                // that is answered (with none yet, the forecast as it is). The rest of the time the site has its towers
                // alone: an expectation over the two cases. v1a32: 5 raiders had hit ours by 8:00, none killed, and
                // every site read our 239 of army as `have=3076-11765`
                let q = (self.hit_book.1 + 1.0) / (self.hit_book.0 + 1.0);
                let share = crate::brain::army::share;
                let en_fixed = if stands.is_empty() { en } else { self.force_of(&raid, stands).strength() };
                let held_fixed = share(fixed.strength(), en_fixed);
                let mut vs_fixed = stands.clone();
                vs_fixed.push((opt, 1.0));
                let en_with_fixed = self.force_of(&raid, &merge_kinds(&vs_fixed)).strength();
                let won_fixed = share(Force { dps: fixed.dps + f.dps, hp: fixed.hp + f.hp }.strength(), en_with_fixed);
                let held = q * share(have.strength(), en_bare) + (1.0 - q) * held_fixed;
                // with the tower the raid fights the tower and all that stood there before, as `held` reads it without:
                // measured against the tower alone, the gain was mostly the change of yardstick (rs185 decide:
                // `have=2683 with=3033` - the tower's +13% - against `bare=4210 en=2588`, v=10986, and 37 Light Laser
                // Towers went up)
                let mut vs_with = vs.clone();
                vs_with.push((opt, 1.0));
                let en_with = self.force_of(&raid, &vs_with).strength();
                let gain = (q * share(with.strength(), en_with) + (1.0 - q) * won_fixed - held).max(0.0);
                // at the price the forecast gives its metal and energy (`Eco::cost`), as every other job's: at its fixed
                // value a tower paid in full from a store throwing metal away, and a side whose army and lab were gone
                // built nothing at all (sim self93 team 1 14:00-30:00, `banked=2000/2000`, no tower offered)
                let cost = eco.cost(d) * (1.0 - own_frame.unwrap_or(0.0));
                // the same metal as the lab's fighters: out after their build at the lab's power, then the walk; they
                // hold the site when there before the raid has killed what stands there (as the fighters above). Their
                // net worth here (worth they hold less their metal, never below none) is what the tower must beat
                let mut alt_in = (0.0f32, -1.0f32);
                let alt = alt_lab.map_or(0.0, |(lp, lbp, fd)| {
                    let n = cost * displaced / fd.value(ev).max(f32::EPSILON);
                    let out = n * fd.build_time / lbp.max(f32::EPSILON) + reach(&(lp, fd), at);
                    alt_in = (n, out);
                    // on the tower's clock: it holds nothing before it stands either (rs185 decide: `out20/by18`
                    // against a tower up in 70-125 s, every fighter alternative read too late)
                    if n <= 0.0 || out > (raid_at + t_kill).max(tt + tb) {
                        return 0.0;
                    }
                    let f = self.force_of(&[(fd.id, n)], &vs_raid);
                    let mut vs_alt = vs.clone();
                    vs_alt.push((fd.id, n));
                    let s_alt = crate::brain::army::share(
                        Force {
                            dps: have.dps + f.dps,
                            hp: have.hp + f.hp,
                        }
                        .strength(),
                        self.force_of(&raid, &vs_alt).strength(),
                    );
                    // the lab's fighters in the tower's place are there as often as the rest of ours (`q`)
                    (worth * (q * s_alt + (1.0 - q) * held_fixed - held).max(0.0) - cost * displaced).max(0.0)
                });
                let v = worth * gain - cost - alt;
                if best.as_ref().is_none_or(|x| v > x.0) {
                    best = Some((v, at, format!("[worth={worth:.0} come={chance:.2} have={:.0} with={:.0} en={en:.0} bare={en_bare:.0} q={q:.2} fixed={held_fixed:.2}/{won_fixed:.2} guard={:.0} lab={lab_n:.1} covers={covered} frame={:.2} enw={en_with:.0} alt={alt:.0}/n{:.2}/out{:.0}/by{:.0} at={:.0},{:.0}", have.strength(), with.strength(), guard.map_or(-1.0, |x| x.1), own_frame.unwrap_or(-1.0), alt_in.0, alt_in.1, (raid_at + t_kill).max(tt + tb), at.x, at.z), worth * gain, held));
                }
            }
            drop(_tl);
            if !self.budget.cut() && asked.is_none() {
                self.tower_seen.borrow_mut().insert(opt, (best.clone(), frames.clone()));
            }
            (best, frames)
                }
            };
            let _tsite = TimeOnDrop::new(self, "tower.site");
            let Some((v, at, note, guards, held)) = best else {
                // no candidate place came through to a value (above): no raid comes to any, or nowhere to put it, no job
                self.kind_why.borrow_mut().insert(opt, "no raid comes to any place".into());
                return Then::NextOption;
            };
            // worth nothing before its site, it is worth less after: the site only takes off what it guards while it goes
            // up and what of it is lost (below), the price it is scaled by after the loop keeps its sign, and only a job
            // worth more than nothing is taken. Sought a site anyway, the Heavy Laser Tower at `v=-26082` and four other
            // towers were 5 engine searches of a 47 ms frame (gate23 replayed f=10561)
            // (the one asked about is answered with its value: `foe_undoes` reads what the foe took off it)
            if v <= 0.0 && asked.is_none() {
                // said with the place and the terms that lost (`[ANV-BELOW] ... no job of`): the log read `armllt:unpriced`
                // alone while no Sentry stood at 8:00 (sims vz1, vz6, vz7: 1, 1 and 1) and the three same-map winners had
                // 8, 15 and 6, most beside an extractor raised within the minute (57d1df6a, 18a2046b, ea25036b)
                self.kind_why.borrow_mut().insert(opt, format!("below[v={v:.0}@{:.0},{:.0} {note}]]", at.x, at.z));
                return Then::NextOption;
            }
            // on a frame, the order builds the frame on
            let Some(pos) = (if frames.iter().any(|f| f.0.d2(&at) < f32::EPSILON) {
                Some(at)
            } else {
                self.site(g, opt, at, d.range_ground / 2.0)
            }) else {
                // no buildable site within half its reach of the chosen place: no job
                return Then::NextOption;
            };
            let tt = self.travel_secs(g, b, o.pos, pos);
            let tb = self.build_secs(eco, b.build_speed, d);
            // a tower guards from when it stands: for the part of its build a raider can already be there it guards
            // nothing, and the frame is lost at the share the guard already there loses (rs092: a Dragon's Claw,
            // `t=130`, chosen by three constructors at 3:14 against an Incisor in our base, stood at 6:33 - the
            // commander had killed the Incisor at 3:50 - while no extractor went up 2:53-4:35. The 1v1 Armada players
            // build Sentries, up in seconds, in 70 of 86 games before 6:00 and no Dragon's Claw: runs/replays.db built)
            let exp = exposure(self.foe_reach(g, pos), tt + tb);
            let lost = d.value(ev) * (1.0 - held) * exp;
            let v = v - guards * exp - lost;
            // and it guards from when a raid can first stand there: before, what it covers is not under threat, and
            // a tower standing then holds no more than one put up just in time (rs151/rs153 0:49: a Light Laser Tower
            // at the corner extractor (2976,128), 2900 from their base, `v=7000 ... en=0` against the lab's 3171, no
            // enemy unit out; three went up before the lab and none was ever shot at. The Hooked winner 1415ee6a put
            // its first Sentry at the middle, on the raid's way, and its lab at 0:54)
            let from = self.raid_home(pos, ready, raider)
                .min(self.foe_reach(g, pos));
            let note = format!("{note} exp={exp:.2} lost={lost:.0} from={from:.0}]");
            towers.push(out.len());
            out.push(Pick {
                def: opt,
                pos,
                value: v,
                face: v,
                busy: tt + tb,
                what: "tower",
                note,
                from,
                // what their raid takes off it while it goes up, as every other job's risk: none was told, so a foe seen
                // later was never read as adding any (`Brain::foe_undoes`)
                pair: None, risk: guards * exp + lost,
            });
            // an armed option with ground reach is weighed by this kind alone: its best place priced, the option is done with
            return Then::NextOption;
        }
        Then::NextKind
    }
}
