//! The builder's tower jobs: kind `tower` of `JOB_KINDS`, weighed for each option in `Brain::jobs`.

use crate::brain::{Brain, SITE};
use crate::brain::army::Force;
use crate::brain::econ::{Eco, Pick, TimeOnDrop, energy_rate, exposure, merge_kinds};
use crate::brain::jobs::{JobCtx, Then};
use crate::defs::Def;
use crate::game::{Game, Vec3};

/// Which of our fighters hold a site in time, each holding only the site it reaches first (`job_tower`). A fighter's site
/// is sought when a site it could reach in time first asks, once for each clump
struct InTime {
    /// the first fighter of each one's clump
    first: Vec<usize>,
    /// the site a clump holds, by its first fighter
    site: Vec<std::cell::OnceCell<usize>>,
}

impl InTime {
    /// The fighters by the clumps they stand in
    fn new(clumps: impl Iterator<Item = (i32, i32, i32)>) -> Self {
        let mut seen: crate::det::HashMap<(i32, i32, i32), usize> = Default::default();
        let first: Vec<usize> = clumps.enumerate().map(|(k, c)| *seen.entry(c).or_insert(k)).collect();
        let site = first.iter().map(|_| std::cell::OnceCell::new()).collect();
        InTime { first, site }
    }

    /// Those that hold site `ci` within `t` seconds. `line`: the least seconds a fighter needs there, `nearest`: the site
    /// it reaches first, `walk`: its seconds here over the ground
    fn at<'a>(
        &'a self,
        ci: usize,
        t: f32,
        line: impl Fn(usize) -> f32 + 'a,
        nearest: impl Fn(usize) -> usize + 'a,
        walk: impl Fn(usize) -> f32 + 'a,
    ) -> impl Iterator<Item = usize> + 'a {
        (0..self.first.len()).filter(move |&k| {
            let f = self.first[k];
            line(k) <= t && *self.site[f].get_or_init(|| nearest(f)) == ci && walk(k) <= t
        })
    }
}

/// The order `n` sites are weighed in, each with the most it can come to (`most`; none: not priced yet, so anything): the
/// priced ones first, the most promising ahead, so the best is known before those that can't be it are asked anything
fn by_most(sites: impl Iterator<Item = usize>, most: impl Fn(usize) -> Option<f32>) -> Vec<(f32, usize)> {
    let (mut priced, mut rest) = (Vec::new(), Vec::new());
    for i in sites {
        match most(i) {
            Some(m) => priced.push((m, i)),
            None => rest.push((f32::INFINITY, i)),
        }
    }
    priced.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    priced.extend(rest);
    priced
}

/// Whether site `i`, that can come to `most` at most, can still be the one built on (`best`: its value and its place in the
/// list; of equals the first in the list)
fn can_win(best: Option<(f32, usize)>, most: f32, i: usize) -> bool {
    best.is_none_or(|(v, b)| most > v || (most == v && i < b))
}

#[cfg(test)]
mod by_most_tests {
    use super::{by_most, can_win};

    /// The site chosen is the one weighing every site chooses, equals too, and only those that could still be it are
    /// weighed; the opposite: one not priced yet is always weighed, and so is one that promises more than the best is worth
    #[test]
    fn a_site_that_cannot_win_is_not_weighed() {
        // what each can come to at most and what it does come to; the fifth is not priced yet
        let sites = [(900.0f32, 100.0f32), (500.0, 400.0), (300.0, 250.0), (400.0, 400.0), (700.0, 650.0), (90.0, 80.0), (650.0, 300.0)];
        let pick = |known: &dyn Fn(usize) -> bool, skip: bool| {
            let (mut best, mut asked) = (None::<(f32, usize)>, Vec::new());
            for (most, i) in by_most(0..sites.len(), |i| known(i).then_some(sites[i].0)) {
                if skip && !can_win(best, most, i) {
                    continue;
                }
                asked.push(i);
                if can_win(best, sites[i].1, i) {
                    best = Some((sites[i].1, i));
                }
            }
            (best.map(|b| b.1), asked)
        };
        assert_eq!(pick(&|_| true, false).0, Some(4));
        assert_eq!(pick(&|_| true, true), (Some(4), vec![0, 4]));
        assert_eq!(pick(&|i| i != 4, true), (Some(4), vec![0, 6, 1, 4]));
        // of two that come to the same the first in the list is it, whichever was weighed first
        assert!(can_win(Some((400.0, 3)), 400.0, 1) && !can_win(Some((400.0, 1)), 400.0, 3));
    }
}

#[cfg(test)]
mod in_time_tests {
    use super::InTime;
    use std::cell::Cell;

    /// A fighter too far on the line for every site weighed is never asked which it holds, and a clump is asked once; the
    /// opposite: one in time is counted at the site it reaches first and at no other
    #[test]
    fn a_fighter_too_far_for_every_site_is_not_asked() {
        // fighters by where they stand on a line, two of them in one clump; sites at 0 and 100
        let at = [10.0f32, 11.0, 90.0, 900.0];
        let sites = [0.0f32, 100.0];
        let t = InTime::new([(1, 0, 0), (1, 0, 0), (1, 1, 0), (1, 9, 0)].into_iter());
        let (near, walks) = (Cell::new(0), Cell::new(0));
        let here = |ci: usize, secs: f32| -> Vec<usize> {
            let gap = |k: usize| (at[k] - sites[ci]).abs();
            let nearest = |k: usize| {
                near.set(near.get() + 1);
                usize::from((at[k] - sites[1]).abs() < (at[k] - sites[0]).abs())
            };
            let walk = |k: usize| {
                walks.set(walks.get() + 1);
                gap(k)
            };
            t.at(ci, secs, gap, nearest, walk).collect()
        };
        assert_eq!(here(0, 95.0), vec![0, 1]);
        assert_eq!(here(1, 95.0), vec![2]);
        assert_eq!((near.get(), walks.get()), (2, 3));
        assert_eq!(here(1, 5.0), Vec::<usize>::new());
        assert_eq!(here(1, 1000.0), vec![2, 3]);
    }
}

impl Brain {
    /// A tower where it holds ground: at an extractor of ours or on the ground their raiders cross
    pub(crate) fn job_tower(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, ev, raider, ready, .. } = *cx;
        let out = &mut cx.out;
        let towers = &mut cx.towers;
        // a tower that hits aircraft only (a Defender): the ground raid below never reaches it, and with no ground reach it
        // was weighed by no kind at all. Our Construction Aircraft were shot down by their Fighters over our base from 12:00
        // on, 29 constructors dead by 15:40, and no Defender was ever weighed (owner's game 2026-12-19, `[ANV-HITB] armfig
        // ... hit armca`; owner: "build exactly 0 anti air units or buildings")
        if d.is_armed() && !d.factory && d.range_ground <= 0.0 && d.range_air > 0.0 {
            return self.job_tower_air(g, eco, cx, opt, d);
        }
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
            // What a raid behind the front reaches and which ways it walks is read from its kinds; how strong it is and what
            // our towers do against it, from its numbers too, and those are the same at every site behind (`behind`,
            // below). So the sites behind go when a kind comes or goes, not with each raider's hit or death: let go at each,
            // 190-340 sites were weighed again 5-7 times a game minute (sim dbg_1 minute 12: 1,821 of 4,156 `tower.raid`)
            let behind = self.behind_raid();
            let kinds: Vec<i32> = merge_kinds(&behind).iter().map(|k| k.0).collect();
            if self.tower_site_raid.get() != self.raid_gen {
                if *self.tower_site_kinds.borrow() != kinds {
                    // the sites behind go aside with their kinds, and those of the kinds now, put aside before, come back
                    let mut kept = self.tower_site.borrow_mut();
                    let behind_sites: crate::det::HashMap<_, _> = kept.iter().filter(|(_, s)| !s.lead.1).map(|(k, s)| (*k, s.clone())).collect();
                    kept.retain(|_, s| s.lead.1);
                    let mut was = self.tower_site_was.borrow_mut();
                    let old = std::mem::replace(&mut *self.tower_site_kinds.borrow_mut(), kinds.clone());
                    let back = std::mem::replace(&mut *was, (old, behind_sites));
                    if back.0 == kinds {
                        for (k, s) in back.1 {
                            kept.entry(k).or_insert(s);
                        }
                    }
                }
                self.tower_site_raid.set(self.raid_gen);
            }
            let behind = merge_kinds(&behind);
            let behind_en: crate::det::HashMap<i32, f32> = Default::default();
            let behind_en = std::cell::RefCell::new(behind_en);
            let changed = self
                .tower_inputs
                .borrow()
                .as_ref()
                .is_none_or(|i| (i.0, i.1, &i.2) != (self.tower_gen, self.tower_fgen, &mix));
            if changed {
                // a building of ours came or went, or other fighters of theirs are seen: the lists behind the sites are
                // patched with its way (`patch_behind`). Here the front's: a site whose lead the front's has fallen to
                // is at the front now, and the front's sites, whose raid is the forecast of their kinds seen, go when that
                // forecast's inputs do: their kinds; a site crossing the front's lead goes too (below). Let go at every building of ours done or lost,
                // a Solar finished at home among them, some 40 front sites were priced again 20-30 times a game minute
                // (sim dbg_1 minutes 10-11: `inputs g drop=38 of 309` at f=19726, 19761, 19775, 19786; `tower.raid` 2,913
                // and 3,123 a game minute, the lean stop at 10:00 in gp_0-3 and the gate's game)
                // A front site's forecast reads their kinds, not the front's lead: the lead only says which side of the
                // front a site stands. So a new lead lets go only the sites that cross it, either way; let go whole at
                // each, the front's 6-12 new leads a game minute priced every front site again for every tower kind
                // (sim dbg_1, seed 1, 11:00-13:00: `tower.raid` 1,718-3,009 a game minute over 54-92 tower picks, of
                // 13-24 drops a minute 6-12 the front's)
                let front = self.front_lead(g, ready, raider);
                let same = self.tower_inputs.borrow().as_ref().is_some_and(|i| i.2 == mix);
                // a site at a stretch of the line meets the forecast whatever its lead (`line_behind`), and goes when their
                // kinds change. What lies behind the stretch changes with every building of ours and isn't read by the
                // forecast: it is put in its place. Let go for it, the sites' raids were asked 2,759 times against 1,336
                // to 20:00 (v1a189's T3 replayed)
                let keep = |k: &(i32, u32, u32), s: &mut std::rc::Rc<crate::brain::TowerSite>| {
                    let at = Vec3 { x: f32::from_bits(k.1), y: 0.0, z: f32::from_bits(k.2) };
                    let line = self.def(k.0).map_or(0.0, |d| self.line_behind(at, d.range_ground));
                    if (s.line > 0.0) != (line > 0.0) {
                        return false;
                    }
                    if s.line != line {
                        let s = std::rc::Rc::make_mut(s);
                        (s.line, s.line_worth) = (line, (line - s.worth).max(0.0));
                    }
                    if line > 0.0 { same } else if s.lead.1 { same && s.lead.0 >= front } else { s.lead.0 < front }
                };
                self.tower_site.borrow_mut().retain(keep);
                self.tower_site_was.borrow_mut().1.retain(keep);
                self.tower_seen.borrow_mut().clear();
                *self.tower_inputs.borrow_mut() = Some((self.tower_gen, self.tower_fgen, mix, front));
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
            let mut best: Option<(f32, Vec3, String, f32, f32, f32)> = None;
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
            // the front line's stretches: where their ways to all our side's buildings close, the ways round it among them
            // (`line_up`). Without them a tower stood only at our own buildings or on the ways from one of their starts,
            // and 118 of our 131 ground towers of v1a189 stood within 1,500 of our starts, 17 in one square of T3's base
            // (owner, 2026-12-27: "you build like 15 inside of your base that were there for nothing"); the 4v4 winners'
            // stand 2,843 from theirs in the median (327 towers, 9 replays, runs/replays.db built)
            for s in &self.army.line {
                if cands.iter().all(|c| c.d2(&s.at) >= d.range_ground / 2.0) {
                    cands.push(s.at);
                }
            }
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
            // each fighter's nearest site, walked to in the order of the least each walk can be (`nearest_of`): every fighter
            // walked to every site made a setup 300-490 ms late in the owner's DSD game, 2.9 s of one frame for six of them
            // (2026-12-22, f=54000-65790)
            let nearest = |f: &(Vec3, &Def)| -> Option<usize> {
                let (p, ud) = f;
                let least = |i: usize| {
                    let gap = (p.d2(&cands[i]) - ud.range_ground).max(0.0);
                    // along: a bound below every walk (`walk_len` is never under the line), it only orders the walks
                    if gap > 0.0 { gap / ud.speed.max(0.0) } else { 0.0 }
                };
                crate::brain::est::walk::nearest_of(cands.len(), least, |i| reach(f, cands[i])).map(|x| x.1)
            };
            // (fighters of a kind on one piece of ground go to the same site: asked once a clump, of its first)
            // asked only of those a site could count: where the raid it meets leaves the line no time, whose site the
            // fighter holds changes nothing (`InTime`). Asked of all before any site was weighed, it was 118,000 walks over
            // v1a94 replayed, 8,000 in the worst minute
            let in_time = InTime::new(fighters.iter().map(|f| crate::brain::clump(f.1.id, f.0)));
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
            // and the lab's next fighters stand in one place as the living ones do (`InTime`): the site they reach first.
            // Counted at every site, each read guarded by all the lab would make until the raid had won there, and no
            // Sentry went up (sim tw1 f=8506-17296: `lab=34.9` to `40.3`, `have=6411 with=6727`, the best site below
            // nothing; one Sentry at 8:00 in vz1, vz6 and vz7 against 8, 15 and 6 of the same-map winners 57d1df6a,
            // 18a2046b and ea25036b, most within a minute of the extractor they stand at)
            // (asked at the first site its line leaves it the time for)
            let lab_holds: std::cell::OnceCell<Option<usize>> = std::cell::OnceCell::new();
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
            // the tower's price at a site, less what its frame there has
            let price = |ci: usize| eco.cost(d) * (1.0 - frames.get(ci).map_or(0.0, |fr| fr.1));
            // whether no raid comes to a priced site: none of theirs that hit ours lives, behind the front, and none is
            // forecast, at it
            let quiet = |s: &crate::brain::TowerSite| if !s.lead.1 && !s.next { behind.is_empty() } else { s.raid.is_empty() };
            // a site comes to no more than all that stands behind it, held for sure, less the tower's price: known without a
            // question where the site is priced (`TowerSite`). Those with the most behind them are weighed first, and one that
            // can't come to the best's value is asked nothing: neither the builder's way there, nor when their raid is at it,
            // nor who of ours is there in time. Asked at every site, that was 102,352 ways, as many raids' times twice over
            // and 155,264 walks of our fighters in v1a80 replayed to 31:11
            let sites = by_most((0..n_sites).filter(|&c| here(cands[c])), |c| {
                let kept = self.tower_site.borrow().get(&(opt, cands[c].x.to_bits(), cands[c].z.to_bits())).cloned()?;
                Some(if quiet(&kept) { f32::NEG_INFINITY } else { kept.worth + kept.line_worth - price(c) })
            });
            let mut best_at = None::<(f32, usize)>;
            for (most, ci) in sites {
                if most == f32::NEG_INFINITY || !can_win(best_at, most, ci) {
                    continue;
                }
                let at = cands[ci];
                self.tally("tower.weighed");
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
                let skey = (opt, at.x.to_bits(), at.z.to_bits());
                let line = self.line_behind(at, d.range_ground);
                let memo = self.tower_site.borrow().get(&skey).cloned();
                let site = match memo {
                    Some(x) => x,
                    None => {
                    let (lead, (raid, _, _)) = {
                        let _t = TimeOnDrop::new(self, "tower.raid");
                        // aimed: a tower behind our front meets the raid only once the front is past (Brain::raid_aimed)
                        let first = || {
                            if tt + tb > raid_at {
                                self.raid_then(g, at, tt + tb)
                            } else {
                                self.raid_first_memo(g, at, ready, raider)
                            }
                        };
                        // at a stretch of the line their force comes by, whichever building of ours has the greatest lead
                        if line > 0.0 { ((0.0, true), first()) } else { self.raid_aimed_lead(g, at, ready, raider, first) }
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
                    let en = self.force_of(&raid, &[(opt, 1.0)]).strength();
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
                    let kind_dps: std::cell::RefCell<crate::det::HashMap<i32, f32>> =
                        Default::default();
                    let tower = |t: &Def| Force {
                        dps: *kind_dps
                            .borrow_mut()
                            .entry(t.id)
                            .or_insert_with(|| self.dps_vs(t, &vs_raid)),
                        hp: t.health,
                    };
                    let left = (h - tt - tb).max(0.0);
                    let (mut worth, mut have, mut hp) = (0.0, Force::default(), 0.0f32);
                    // behind it: what their raid can reach only through its reach - the ground it walks up to where it stands
                    // to fire (raider_stand). A building merely in reach is not guarded when the raider fires on it from
                    // outside (rs237: middle extractor 321 from our Sentry, killed 6 times by Gators firing from the west)
                    let r_raid = self.raid_reach(&raid);
                    let mut covered = 0;
                    let mut stands: Vec<(i32, f32)> = Vec::new();
                    let mut armed: Vec<i32> = Vec::new();
                    let _tb = TimeOnDrop::new(self, "tower.behind");
                    // one answer a site for every tower kind: each way's distance, kept out to the longest reach asked
                    // there, and a kind reaching no farther reads it. Kept by the kind's reach too, every kind weighed at a
                    // site scanned every building's way again: 243 scans in one frame once a building finished and the
                    // answers were let go, 17 ms of a 34 ms frame (v1a33 f=26431, `tower.behind_miss=17/243`)
                    let key = (at.x.to_bits(), at.z.to_bits(), r_raid.to_bits());
                    // where no raid comes nothing is looked for behind it: the site is passed over below
                    let none: std::rc::Rc<(f32, Vec<(i32, f32, f32)>)>;
                    let cached = if raid.is_empty() {
                        none = std::rc::Rc::new((d.range_ground, Vec::new()));
                        Some(none)
                    } else {
                        self.behind_cache.peek(&key).filter(|c| c.0 >= d.range_ground)
                    };
                    // with each one the metal of the spot it stands on (an extractor's; none for the rest): the same spot
                    // every time, found once instead of at every site for every builder
                    let ids = cached.unwrap_or_else(|| {
                        let _tm = TimeOnDrop::new(self, "tower.behind_miss");
                        let ways = self.raid_ways(r_raid, &path_of);
                        let ids: std::rc::Rc<(f32, Vec<(i32, f32, f32)>)> = std::rc::Rc::new((
                            d.range_ground,
                            ways.iter()
                                .filter_map(|w| w.near(at, d.range_ground).map(|near| (w.id, w.spot, near)))
                                .collect(),
                        ));
                        if !self.budget.cut() {
                            self.behind_cache.put(key, ids.clone());
                        }
                        ids
                    });
                    for (q, spot) in ids
                        .1
                        .iter()
                        .filter(|x| x.2 <= d.range_ground)
                        .filter_map(|(i, m, _)| self.world.own.get(i).map(|q| (q, *m)))
                        .filter(|(q, _)| q.done)
                    {
                        let Some(qd) = self.def(q.def).filter(|qd| !qd.mobile) else {
                            continue;
                        };
                        if qd.is_armed() {
                            if q.pos.d2(&at) <= d.range_ground {
                                armed.push(qd.id);
                                let f = tower(qd);
                                have = Force {
                                    dps: have.dps + f.dps,
                                    hp: have.hp + f.hp,
                                };
                            }
                        } else {
                            covered += 1;
                            stands.push((q.def, 1.0));
                            let metal = if qd.is_mex() { spot * qd.extracts } else { 0.0 };
                            // and an energy building what it makes over the time left, at the converter's rate as its cost
                            // is: priced at its build cost alone, the base's 8 Solars read `worth=671` against an Incisor
                            // raid, the tower lost to it (v=-6081), and the energy it cost left the commander without its
                            // D-gun (rs214 3:01 decide `tower:armllt@2536,1496 worth=671 have=1207 en=1642`; dead at 8:38)
                            let energy = energy_rate(qd, g).max(0.0) / ev.max(f32::EPSILON);
                            worth += qd.value(ev) + (metal + energy) * left;
                            hp += if q.hp > 0.0 { q.hp } else { qd.health };
                        }
                    }
                    // our fighters that reach it before the raid has killed what stands there hold it as a tower does:
                    // a tower pays where the army can't be in time (rs062: both Dragon's Claws at the start, 250 out,
                    // where the army stood; all 21 extractors lost stood 400-1700 from them)
                    drop(_tb);
                    // what lies behind the stretch and isn't counted above already
                    let line_worth = (line - worth).max(0.0);
                    let x = std::rc::Rc::new(crate::brain::TowerSite {
                        line,
                        line_worth,
                        lead,
                        next,
                        r_raid,
                        ids,
                        raid,
                        en,
                        vs_raid,
                        worth,
                        have,
                        armed,
                        hp,
                        covered,
                        stands,
                        kind_dps: kind_dps.into_inner(),
                    });
                        if !self.budget.cut() {
                            self.tower_site.borrow_mut().insert(skey, x.clone());
                        }
                        x
                    }
                };
                // no raid is forecast here and none of theirs that hit ours lives: what stands here stands with or without
                // a tower, so one guards nothing. Weighed on, nothing of ours against nothing of theirs read as half
                // held (`share(0, 0)`), and the tower was credited with the other half: 350 of 1,198 towers weighed
                // in the sims wo1-wo8, a Sentry at v=15826 with `have=0 en=0 bare=0` (f=16218)
                // behind the front the raid is the one there now, its numbers read here: the same raid at every site
                // behind, its strength against this kind of tower worked out once a pick (`behind_en`)
                let now = !site.lead.1 && !site.next;
                if quiet(&site) {
                    continue;
                }
                // what lies behind the stretch, as far as such a group takes it (`razable`)
                let comes: f32 = site.raid.iter().filter_map(|&(k, n)| self.def(k).map(|r| r.value(ev) * n)).sum();
                let line_worth = crate::brain::army::razable(site.line_worth, self.raze_rate(), comes);
                // (priced just now: what stands behind it is known from here on)
                if !can_win(best_at, site.worth + line_worth - price(ci), ci) {
                    continue;
                }
                let (raid, vs_raid, stands) = if now { (&behind, &behind, &site.stands) } else { (&site.raid, &site.vs_raid, &site.stands) };
                let en = if now {
                    *behind_en.borrow_mut().entry(opt).or_insert_with(|| self.force_of(&behind, &[(opt, 1.0)]).strength())
                } else {
                    site.en
                };
                let (hp, covered) = (site.hp, site.covered);
                // the next raider may go elsewhere: what stands here is at stake at the chance that one of the visits to
                // come, at the rate they came so far, is to a building behind this site, over the time the tower stands
                let chance = if site.next { 1.0 - (-visit_rate * covered as f32 * (h - tt - tb).max(0.0)).exp() } else { 1.0 };
                // raiders already past the front raze the part of what they could that raiders have razed this game
                // (`Razes::share`, as a hunt counts it): taken whole, a few of them put all 25 buildings of T0's base at
                // stake at every look, 5,551 a site against 1,285 at the front (v1a192 to 14:00)
                let razed = if now { self.army.razes.share(g.frame, site.worth, behind.iter().map(|x| x.1).sum()) } else { 1.0 };
                let worth = site.worth * chance * razed;
                let kind_dps = std::cell::RefCell::new(if now { Default::default() } else { site.kind_dps.clone() });
                let tower = |t: &Def| Force {
                    dps: *kind_dps
                        .borrow_mut()
                        .entry(t.id)
                        .or_insert_with(|| self.dps_vs(t, vs_raid)),
                    hp: t.health,
                };
                // what stands armed there whether or not a unit of ours comes: the towers, built and begun (behind the front
                // read against the raid there now)
                let have0 = if now {
                    site.armed.iter().filter_map(|&k| self.def(k)).map(&tower).fold(Force::default(), |a, f| Force { dps: a.dps + f.dps, hp: a.hp + f.hp })
                } else {
                    site.have
                };
                let mut have = have0;
                let mut fixed = have0;
                let raid_dps = self.force_of(&raid, &[(d.id, 1.0)]).dps;
                // within the horizon every job is valued over: a raid that can't hurt what stands there (no dps) read
                // `t_kill` ~3e10 and every fighter "in time" (rs186: `by=32212254720` in the tower notes)
                let t_kill = (hp / raid_dps.max(f32::EPSILON)).min(h);
                // our fighters in time here: found once for what they add and for what the raid meets (`vs` below)
                let ours_here: Vec<&Def> = in_time
                    .at(
                        ci,
                        t_kill,
                        |k| self.line_own(fighters[k].1, fighters[k].0, at, fighters[k].1.range_ground),
                        |k| nearest(&fighters[k]).unwrap_or(0),
                        |k| reach(&fighters[k], at),
                    )
                    .map(|k| fighters[k].1)
                    .collect();
                for fd in &ours_here {
                    let f = tower(fd);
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
                if let Some((lp, lbp, fd)) = alt_lab.filter(|(lp, _, fd)| {
                    raid_at + t_kill > self.line_own(fd, *lp, at, fd.range_ground)
                        && *lab_holds.get_or_init(|| nearest(&(*lp, *fd))) == Some(ci)
                }) {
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
                // our allies at the stretch hold it with us: their fighters in reach of it now, and their towers
                if site.line > 0.0 {
                    let mates = self.force_of(&self.allies_by(at, 0.0), vs_raid);
                    have = Force { dps: have.dps + mates.dps, hp: have.hp + mates.hp };
                    for t in self.ally_towers.iter().filter(|t| t.0.d2(&at) <= d.range_ground).filter_map(|t| self.def(t.1)) {
                        let t = tower(t);
                        have = Force { dps: have.dps + t.dps, hp: have.hp + t.hp };
                        fixed = Force { dps: fixed.dps + t.dps, hp: fixed.hp + t.hp };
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
                // without the tower the raid fights what stands there - our fighters in time and the buildings, which
                // don't shoot back - not a tower (rs138: Grunts read `en=0` against a Sentry that outranges them, and
                // with nothing of ours there `share(0, 0)` held half; the Grunts killed 4 extractors and the lab 2:28-5:03)
                let mut vs = stands.clone();
                vs.extend(ours_here.iter().map(|fd| (fd.id, 1.0)));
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
                // raiders that hit ours on our side, the share we killed before they razed anything (`RaidersHit::stopped`), this forecast counted as one more
                // that is answered (with none yet, the forecast as it is). The rest of the time the site has its towers
                // alone: an expectation over the two cases. v1a32: 5 raiders had hit ours by 8:00, none killed, and
                // every site read our 239 of army as `have=3076-11765`
                let q = (self.raiders_hit.stopped + 1.0) / (self.raiders_hit.came + 1.0);
                let share = crate::brain::army::share;
                let en_fixed = if stands.is_empty() { en } else { self.force_of(&raid, stands).strength() };
                let held_fixed = share(fixed.strength(), en_fixed);
                let held = q * share(have.strength(), en_bare) + (1.0 - q) * held_fixed;
                // at the price the forecast gives its metal and energy (`Eco::cost`), as every other job's: at its fixed
                // value a tower paid in full from a store throwing metal away, and a side whose army and lab were gone
                // built nothing at all (sim self93 team 1 14:00-30:00, `banked=2000/2000`, no tower offered)
                let cost = price(ci);
                // As many towers are weighed together as pay best each (`tower_group`), and this is the next one of them: alone
                // against all that can come, one adds next to nothing (v1a192 10:00-15:00, a Legion tower guarding 13,856:
                // `fixed=0.01/0.03`, v=-757; 721 of 768 prices of 5:00-25:00 were below nothing, and a player of ours finished
                // 1.0 ground towers in those five minutes where the 4v4 winners finished 7.9)
                let more = |x: Force, n: f32| Force { dps: x.dps + n * f.dps, hp: x.hp + n * f.hp }.strength();
                // with the tower the raid fights the tower and all that stood there before, as `held` reads it without:
                // measured against the tower alone, the gain was mostly the change of yardstick (rs185 decide:
                // `have=2683 with=3033` - the tower's +13% - against `bare=4210 en=2588`, v=10986, and 37 Light Laser
                // Towers went up)
                let en_vs = |x: &[(i32, f32)], n: f32| {
                    let mut x = x.to_vec();
                    x.push((opt, n));
                    self.force_of(&raid, &merge_kinds(&x)).strength()
                };
                // a raid on its way to what lies behind a stretch may walk past the guns (`stopped`): how long it is in
                // their reach, by the health of each kind, and all its health
                let (secs, raid_hp) = vs_raid.iter().filter_map(|&(k, c)| self.def(k).map(|rd| (rd, c * rd.health))).fold((0.0, 0.0), |a, (rd, hp)| {
                    // along: through the reach of a gun beside its way, on the ground it walks
                    (a.0 + hp * 2.0 * d.range_ground / rd.speed.max(1.0), a.1 + hp)
                });
                let secs = secs / f32::max(raid_hp, f32::EPSILON);
                let army = have.hp > fixed.hp;
                let line_held = |a: f32, b: f32, n: f32| {
                    let there = if army { a } else { stopped(a, have.dps + n * f.dps, secs, raid_hp) };
                    q * there + (1.0 - q) * stopped(b, fixed.dps + n * f.dps, secs, raid_hp)
                };
                let line_was = line_held(share(have.strength(), en_bare), held_fixed, 0.0);
                // what `n` of them hold there more than is held without, in value
                let holds = |n: f32| {
                    let fixed_n = share(more(fixed, n), en_vs(stands, n));
                    let have_n = share(more(have, n), en_vs(&vs, n));
                    worth * (q * have_n + (1.0 - q) * fixed_n - held).max(0.0)
                        + line_worth * (line_held(have_n, fixed_n, n) - line_was).max(0.0)
                };
                // the same metal as the lab's fighters: out after their build at the lab's power, then the walk; they
                // hold the site when there before the raid has killed what stands there (as the fighters above). Their
                // net worth here (worth they hold less their metal, never below none) is what the tower must beat
                let alt = |cost: f32| alt_lab.map_or((0.0, 0.0f32, -1.0f32), |(lp, lbp, fd)| {
                    let n = cost * displaced / fd.value(ev).max(f32::EPSILON);
                    let out = n * fd.build_time / lbp.max(f32::EPSILON) + reach(&(lp, fd), at);
                    // on the tower's clock: it holds nothing before it stands either (rs185 decide: `out20/by18`
                    // against a tower up in 70-125 s, every fighter alternative read too late)
                    if n <= 0.0 || out > (raid_at + t_kill).max(tt + tb) {
                        return (0.0, n, out);
                    }
                    let f = self.force_of(&[(fd.id, n)], &vs_raid);
                    let mut vs_alt = vs.clone();
                    vs_alt.push((fd.id, n));
                    let s_alt = share(
                        Force { dps: have.dps + f.dps, hp: have.hp + f.hp }.strength(),
                        self.force_of(&raid, &vs_alt).strength(),
                    );
                    // the lab's fighters in the tower's place are there as often as the rest of ours (`q`)
                    ((worth * (q * s_alt + (1.0 - q) * held_fixed - held).max(0.0) - cost * displaced).max(0.0), n, out)
                });
                // the group stands once this builder has put up each, no sooner than our income pays them, and holds for
                // what is left of the horizon then: a wall that is up too late holds nothing
                let step = tb.max(d.cost_m / eco.m_inc.max(f32::EPSILON));
                let left = (h - tt - tb).max(f32::EPSILON);
                let saves = |n: f32| holds(n) * (1.0 - (n - 1.0) * step / left).max(0.0);
                let paid = |n: f32| cost + (n - 1.0) * eco.cost(d);
                // two of them come to half the worth each at the most: where that can't win, only the one is weighed
                let most_n = if can_win(best_at, (worth + line_worth) / 2.0 - paid(2.0) / 2.0, ci) && worth + line_worth > paid(2.0) {
                    (worth + line_worth) / eco.cost(d).max(f32::EPSILON)
                } else {
                    1.0
                };
                let (n, v) = tower_group(most_n, |n| saves(n) - paid(n) - alt(paid(n)).0);
                let alt_in = alt(paid(n));
                let saved = saves(n) / n;
                if can_win(best_at, v, ci) {
                    best_at = Some((v, ci));
                    let held_n = share(more(fixed, n), en_vs(stands, n));
                    best = Some((v, at, format!("[group={n:.0} worth={worth:.0} line={line_worth:.0} come={chance:.2} have={:.0} with={:.0} en={en:.0} bare={en_bare:.0} q={q:.2} fixed={held_fixed:.2}/{held_n:.2} guard={:.0} lab={lab_n:.1} covers={covered} frame={:.2} enw={:.0} alt={:.0}/n{:.2}/out{:.0}/by{:.0} at={:.0},{:.0}", have.strength(), more(have, n), guard.map_or(-1.0, |x| x.1), own_frame.unwrap_or(-1.0), en_vs(&vs, n), alt_in.0, alt_in.1, alt_in.2, (raid_at + t_kill).max(tt + tb), at.x, at.z), saved, held, t_kill));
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
            let Some((v, at, note, guards, held, t_kill)) = best else {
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
            // a tower guards from when it stands: what the raid razes before that it doesn't guard, and that is no more than
            // it can raze in those seconds (`razed_before`). Taken for the part of the build a raider can be there, with
            // raiders at hand (`exp=0.95`) a tower lost 95% of what it guards for ten minutes over 45 s of building: v1a213
            // f=13112, a Sentry over 4,553 lifting the hold from 0.08 to 0.21 read `v=-458`, four bases had 4 Sentries at
            // 13:00 against 31 armed buildings of theirs, and 13,150 metal died on our half with no tower in reach to 18:00.
            // And the frame is lost at the share the guard already there loses (rs092: a Dragon's Claw,
            // `t=130`, chosen by three constructors at 3:14 against an Incisor in our base, stood at 6:33 - the
            // commander had killed the Incisor at 3:50 - while no extractor went up 2:53-4:35. The 1v1 Armada players
            // build Sentries, up in seconds, in 70 of 86 games before 6:00 and no Dragon's Claw: runs/replays.db built)
            let foe = self.foe_reach(g, pos);
            // - as often as a raid comes in those seconds (`falls_while`): one at the site is there, one that could be there in
            // time comes as often as such did this game, one we don't see at the rate we lose buildings. That one could be
            // there was read as its being there, as for every other job until `stands_if_met`: the towers over something
            // refused before 10:00 in v1a214 and v1a215 were told, in the median, that all they guard is razed before they stand,
            // while 9.6 of our extractors without a tower died for every 100 minutes stood
            let secs = tt + tb;
            let came = if foe <= 0.0 { 1.0 } else if foe < secs { self.threat_came(foe) } else { 0.0 };
            let falls = |part: f32| falls_while(part, came, self.raids.stands(g.frame, 1.0 - part, secs));
            let exp = falls(exposure(foe, secs));
            let early = falls(razed_before(secs - foe, t_kill));
            let lost = d.value(ev) * (1.0 - held) * exp;
            let v = v - guards * early - lost;
            // and it guards from when a raid can first stand there: before, what it covers is not under threat, and
            // a tower standing then holds no more than one put up just in time (rs151/rs153 0:49: a Light Laser Tower
            // at the corner extractor (2976,128), 2900 from their base, `v=7000 ... en=0` against the lab's 3171, no
            // enemy unit out; three went up before the lab and none was ever shot at. The Hooked winner 1415ee6a put
            // its first Sentry at the middle, on the raid's way, and its lab at 0:54)
            let from = self.raid_home(pos, ready, raider)
                .min(self.foe_reach(g, pos));
            let note = format!("{note} exp={exp:.2} early={early:.2} lost={lost:.0} from={from:.0}]");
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
                pair: None, risk: guards * early + lost,
                fight: None,
            });
            // an armed option with ground reach is weighed by this kind alone: its best place priced, the option is done with
            return Then::NextOption;
        }
        Then::NextKind
    }

    /// An anti-air tower where their aircraft take ours: what they have killed there, and what those we have seen can
    /// take there (`air_raze`), whichever is more, over the time it stands. The towers are weighed as the group that pays
    /// best (`air_group`), and this is the next one of it: a Dragon beats any one tower, and one at a time each was
    /// refused for losing alone (the owner's Pinewood Derby game, 2026-12-24, lost at 29:43: a Dragon seen at 20:34, a Hailstorm
    /// weighed `alone=0.08`, below its cost, and 66 of ours, 17,220 metal, dead to it from 26:44; "you didnt build a
    /// single antiair"). Aircraft that can't hurt what we have (a scout plane, a Fighter over buildings) take nothing by
    /// sight, and count by what they killed (owner's game 2026-12-19: three Fighters over our base from 12:00, our
    /// Construction Aircraft lost one after another). Each of us guards its own buildings and Commander; an ally's
    /// anti-air there counts as standing, so what one built the next does not build again
    fn job_tower_air(&self, g: &Game, eco: &Eco, cx: &mut JobCtx, opt: i32, d: &Def) -> Then {
        let JobCtx { o, b, h, ev, .. } = *cx;
        let now = g.frame;
        let fps = crate::brain::FPS;
        // each loss of ours to a kind this tower can shoot, as metal a second: its value over the seconds that kind has
        // been known (a kind first known at its kill counts from the kill: a second at least)
        let hits: Vec<(Vec3, f32, i32, i32)> = self
            .world
            .deaths
            .iter()
            .filter(|x| x.3 >= 0)
            .filter_map(|x| {
                let k = self.def(x.3).filter(|k| self.defs.dps(d, k) > 0.0)?;
                let since = self.world.kind_first.get(&k.id).copied().unwrap_or(x.2).min(x.2);
                let secs = ((now - since) as f32 / fps).max(1.0);
                Some((x.1, self.def(x.0)?.value(ev) / secs, k.id, x.2))
            })
            .collect();
        // the aircraft of theirs we have seen, as many of each as we know; a kind guessed from a blip's speed is not one
        let mut kinds: Vec<(i32, f32)> = merge_kinds(
            &self
                .world
                .enemies
                .values()
                .filter(|e| !e.by_speed && self.def(e.def).is_some_and(|k| k.flies && self.defs.dps(d, k) > 0.0))
                .map(|e| (e.def, 1.0))
                .collect::<Vec<_>>(),
        );
        // what they can take: our buildings and Commander and our allies' buildings, each kind of them with its number, and
        // the seconds all they have takes to raze it (`team_stands`)
        let stand: Vec<(&Def, Vec3)> = self
            .world
            .own
            .values()
            .filter_map(|q| self.def(q.def).filter(|k| !k.mobile || k.commander).map(|k| (k, q.pos)))
            .collect();
        let mut takes: Vec<(i32, f32, f32)> = Vec::new();
        for (k, n) in team_stands(stand.iter().map(|x| x.0.id), self.world.ally_bld.values().map(|x| x.0)) {
            let Some(k) = self.def(k) else { continue };
            let fire: f32 = kinds.iter().filter_map(|&(e, m)| Some(m * self.defs.dps(self.def(e)?, k))).sum();
            if fire > 0.0 {
                takes.push((k.id, n * k.value(ev), n * k.health / fire));
            }
        }
        // what they took of the whole side so far over what they were told to take since they came, by the mean time we know them
        // (`taken_share`): the rest of the game is told at it. By each player's own losses, T3 of v1a240 was told little while the
        // same four Wasps razed T1's base beside it
        let ages: Vec<f32> = self
            .world
            .enemies
            .values()
            .filter(|e| kinds.iter().any(|k| k.0 == e.def))
            .map(|e| ((now - e.since) as f32 / fps).max(0.0))
            .collect();
        let known = ages.iter().sum::<f32>() / ages.len().max(1) as f32;
        let (all, secs) = takes.iter().fold((0.0f32, 0.0f32), |a, t| (a.0 + t.1, a.1 + t.2));
        let took: f32 = self.world.deaths.iter().filter(|x| self.def(x.3).is_some_and(|k| k.flies)).filter_map(|x| Some(self.def(x.0)?.value(ev))).sum();
        let told = if secs > 0.0 { all * (known / secs).min(1.0) } else { 0.0 };
        let real = taken_share(took.max(self.world.air_took), told, all / (stand.len() + self.world.ally_bld.len()).max(1) as f32);
        // each building of the side by its place, how far the nearest aircraft that hurts it is, the seconds they need for it,
        // and what it is worth to us: an ally's takes their time and is not ours to guard
        let from: Vec<(&Def, Vec3)> = self
            .world
            .enemies
            .values()
            .filter(|e| kinds.iter().any(|k| k.0 == e.def))
            .filter_map(|e| self.def(e.def).map(|k| (k, e.pos)))
            .filter(|(e, _)| takes.iter().any(|t| self.def(t.0).is_some_and(|q| self.defs.dps(e, q) > 0.0)))
            .collect();
        let field: Vec<(Vec3, f32, f32, f32)> = stand
            .iter()
            .map(|x| (x.0.id, x.1, x.0.value(ev)))
            .chain(self.world.ally_bld.values().map(|x| (x.0, x.1, 0.0)))
            .filter_map(|(k, p, v)| {
                let one = takes.iter().find(|t| t.0 == k).and_then(|t| Some(t.2 * self.def(k)?.value(ev) / t.1))?;
                Some((p, from.iter().map(|e| e.1.d2(&p)).fold(f32::INFINITY, f32::min), one, v))
            })
            .collect();
        // only what hurts what stands, or has killed, is fought: v1a188 9:18, 14 Shurikens (they stun, and kill nothing)
        // and 5 Construction Aircraft were read as strength to beat beside 3 Whirlwinds, so a group of 12 was asked for
        let hurts = |k: i32| {
            let e = self.def(k);
            e.is_some_and(|e| takes.iter().any(|t| self.def(t.0).is_some_and(|q| self.defs.dps(e, q) > 0.0)))
        };
        kinds.retain(|k| fought(k.0, hits.iter().map(|x| x.2), hurts));
        // a kind that killed and is not in sight now is one: the one that did it
        for x in &hits {
            if !kinds.iter().any(|k| k.0 == x.2) {
                kinds.push((x.2, 1.0));
            }
        }
        if kinds.is_empty() {
            self.kind_why.borrow_mut().insert(opt, "nothing of theirs it can hit has killed ours, or could".into());
            // nothing it shoots has hurt us or can: it guards nothing, no job
            return Then::NextOption;
        }
        let reach = d.range_air;
        // the places, half a reach apart (as the ground towers' sites are): where they killed, then what they can take,
        // the dearest first
        let at_risk = |k: &Def| takes.iter().any(|t| t.0 == k.id);
        let mut dear: Vec<(f32, Vec3)> = stand.iter().filter(|x| at_risk(x.0)).map(|x| (x.0.value(ev), x.1)).collect();
        dear.sort_by(|x, y| y.0.total_cmp(&x.0));
        let mut cands: Vec<Vec3> = Vec::new();
        for p in hits.iter().map(|x| x.0).chain(dear.iter().map(|x| x.1)) {
            if cands.iter().all(|c| c.d2(&p) >= reach / 2.0) {
                cands.push(p);
            }
        }
        // the anti-air standing or going up, ours and our allies': what holds a place already, each as far as its own air
        // reach (mir_1h seed 1 f=20000-40000: 16-24 Sentinels, Beamers and a Heavy Laser Tower within a Defender's 765 of
        // where Fighters killed ours at 10.6 metal/s were read as holding it, `held=0.97`, and no Defender was ever built;
        // a Sentinel reaches 430). When an ally's was begun is not known: it never counts as having failed
        let shoots_up = |k: i32| self.def(k).filter(|k| !k.mobile && k.range_air > 0.0);
        let aa: Vec<(i32, Vec3, f32, i32)> = self
            .world
            .own
            .values()
            .filter_map(|q| shoots_up(q.def).map(|k| (q.def, q.pos, k.range_air, q.born)))
            .chain(self.world.ally_bld.values().filter_map(|&(k, p)| shoots_up(k).map(|q| (k, p, q.range_air, i32::MAX))))
            .collect();
        let me = [(opt, 1.0)];
        let one = self.force_of(&me, &kinds);
        let cost = eco.cost(d);
        let tb = self.build_secs(eco, b.build_speed, d);
        let n_sites = if self.may_take(SITE, cands.len() as i64) { cands.len() } else { 0 };
        // each place with the builder already there, the most it can be worth; then its walk is asked from the best down
        // until none left can beat the one found: one or two walks and not one a place
        let mut worth: Vec<(f32, usize)> = Vec::new();
        let weigh = |at: Vec3, left: f32| {
            // the losses in its reach, split by the record: those with anti-air of ours already begun within its own
            // reach of the loss were not held by it, whatever the forecast says of it (mir_1h seed 1 f=20000-40000:
            // Fighters and Banshees killed ours at 8.8-10.6 metal/s inside 21 Sentinels' reach, `held=0.99`, and the
            // Sentinels shot down 1 Fighter in the game; the aircraft that fell, fell to Fighters, Mausers and a
            // Ferret). Those are weighed at what the new towers do alone; the rest at what they add to what stands.
            // Begun, not finished: a loss while one went up counts as one it did not hold
            let (mut open, mut failed) = (0.0f32, 0.0f32);
            for x in hits.iter().filter(|x| x.0.d2(&at) <= reach) {
                if aa.iter().any(|q| q.3 <= x.3 && q.1.d2(&x.0) <= q.2) {
                    failed += x.1 * left;
                } else {
                    open += x.1 * left;
                }
            }
            // what those seen can take by then, of it the part that stands here; what they already took here is in it
            let sight = air_raze(&field, at, reach, left) * real;
            open += (sight - open - failed).max(0.0);
            let have: Vec<(i32, f32)> =
                merge_kinds(&aa.iter().filter(|x| x.1.d2(&at) <= x.2).map(|x| (x.0, 1.0)).collect::<Vec<_>>());
            let mut with = have.clone();
            with.push((opt, 1.0));
            let them = self.force_of(&kinds, &merge_kinds(&with)).strength();
            let (n, v) = air_group(self.force_of(&have, &kinds), one, them, open, failed, cost);
            (v / n, n, open, failed, sight, have)
        };
        for (i, &at) in cands.iter().take(n_sites).enumerate() {
            worth.push((weigh(at, (h - tb).max(0.0)).0, i));
        }
        worth.sort_by(|x, y| y.0.total_cmp(&x.0));
        let mut best: Option<(f32, Vec3, String)> = None;
        for &(most, i) in &worth {
            if best.as_ref().is_some_and(|x| x.0 >= most) || (most <= 0.0 && best.is_some()) {
                break;
            }
            let at = cands[i];
            let left = if most > 0.0 { (h - self.walk_own(b, at, o.pos, 0.0) - tb).max(0.0) } else { (h - tb).max(0.0) };
            let (v, n, open, failed, sight, have) = weigh(at, left);
            if best.as_ref().is_none_or(|x| v > x.0) {
                best = Some((v, at, format!("[air group={n:.0} open={open:.0} failed={failed:.0} sight={sight:.0} left={left:.0} cost={cost:.0} kinds={kinds:?} have={have:?}")));
            }
        }
        let Some((v, at, note)) = best.clone().filter(|x| x.0 > 0.0) else {
            self.kind_why.borrow_mut().insert(opt, best.map_or("no place".into(), |x| format!("below[v={:.0} {}]", x.0, x.2)));
            // no place where what it saves is worth its price: no job
            return Then::NextOption;
        };
        let Some(pos) = self.site(g, opt, at, reach / 2.0) else {
            // nowhere to stand within half its reach of the place: no job
            return Then::NextOption;
        };
        let busy = self.travel_secs(g, b, o.pos, pos) + self.build_secs(eco, b.build_speed, d);
        cx.towers.push(cx.out.len());
        cx.out.push(Pick {
            def: opt,
            pos,
            value: v,
            face: v,
            busy,
            what: "tower",
            note: format!("{note}]"),
            from: 0.0,
            pair: None,
            risk: 0.0, fight: None,
        });
        Then::NextOption
    }
}

/// Whether an aircraft of kind `k` is one the towers are weighed against: it has killed ours, or can hurt what stands
fn fought(k: i32, mut killed: impl Iterator<Item = i32>, hurts: impl Fn(i32) -> bool) -> bool {
    killed.any(|x| x == k) || hurts(k)
}

/// All that stands for their aircraft to take, by kind with its number: ours and our allies' alike, for the same aircraft are
/// over one base of the team at a time. Counted over our own alone, each of four players awaited all of them the whole
/// time. It halves what is told to 3:00 (v1a211 replayed); later there are enough of them to raze it all by their fire
/// alone, and `taken_share` tells
fn team_stands(own: impl Iterator<Item = i32>, allies: impl Iterator<Item = i32>) -> Vec<(i32, f32)> {
    merge_kinds(&own.chain(allies).map(|k| (k, 1.0)).collect::<Vec<_>>())
}

/// How much of what their aircraft can take by their fire they do take: what they `took` over what was `told` for the time
/// we know them, with `one` building beside each, so little is said while little was told. They fly in, turn and are shot
/// at. v1a211 at 5:00: 18,300 told by four players and 2,400 taken, and 5,430 metal of anti-air towers by 10:00 beside an
/// army of 5,882; v1a208: 5,361 told to one player and 4,822 taken
fn taken_share(took: f32, told: f32, one: f32) -> f32 {
    if told + one > 0.0 { ((took + one) / (told + one)).min(1.0) } else { 1.0 }
}

/// What aircraft seen take of ours within `reach` of `at` in `left` seconds. `field`: each building of the side with its place,
/// how far off the nearest of them is, the seconds their fire takes to raze it, and its worth to us. They are at one place at a
/// time and stay until it is gone, the nearest first: a place has what time is left once all nearer to them has fallen. Spread
/// over all that stands instead, four Wasps over T1's base in v1a240 were told to take 494 of T3's next to it, a Nettle was
/// refused, and they razed both, 39,314 metal
fn air_raze(field: &[(Vec3, f32, f32, f32)], at: Vec3, reach: f32, left: f32) -> f32 {
    let here = |f: &(Vec3, f32, f32, f32)| f.0.d2(&at) <= reach;
    let (near, secs, worth) = field.iter().filter(|f| here(f)).fold((f32::INFINITY, 0.0f32, 0.0f32), |a, f| (a.0.min(f.1), a.1 + f.2, a.2 + f.3));
    if secs <= 0.0 {
        return 0.0;
    }
    let first: f32 = field.iter().filter(|f| !here(f) && f.1 < near).map(|f| f.2).sum();
    worth * ((left - first) / secs).clamp(0.0, 1.0)
}

/// How many of a tower to put up against aircraft of strength `them`, and what that many save less their price: `open`
/// is the loss where nothing of ours failed, held by the share the group adds to `have`; `failed` the loss under
/// anti-air of ours, held by what the new ones do alone. One Dragon's fight with one Hailstorm is lost, with six it is
/// won, so the worth is not read off the first: the number doubles while the whole loss could still pay for it, then the
/// steps about the best are halved
fn air_group(have: Force, one: Force, them: f32, open: f32, failed: f32, cost: f32) -> (f32, f32) {
    let share = crate::brain::army::share;
    let held = if have.hp <= 0.0 { 0.0 } else { share(have.strength(), them) };
    let net = |n: f32| {
        let with = Force { dps: have.dps + n * one.dps, hp: have.hp + n * one.hp };
        let alone = Force { dps: n * one.dps, hp: n * one.hp };
        open * (share(with.strength(), them) - held).max(0.0) + failed * share(alone.strength(), them) - n * cost
    };
    best_count(if cost > 0.0 { (open + failed) / cost } else { 1.0 }, net)
}

/// The part of a raid on its way past a stretch of the front line that is held there: what a fight with it holds (`fought`),
/// or, where it walks on without a fight, no more than the health `dps` takes off its `raid_hp` in the `secs` it is in
/// reach. The raid takes whichever is better for it, so the lesser counts. Credited with the whole of a fight, a lone
/// Light Laser Tower in the middle of the map held an extractor 2,900 behind it, and the lab went unbuilt (v1a57 f=318)
fn stopped(fought: f32, dps: f32, secs: f32, raid_hp: f32) -> f32 {
    fought.min(dps * secs / raid_hp.max(f32::EPSILON))
}

/// How many of a tower to put up together against a raid, and what each of them comes to: the count under `most` whose
/// value `net` is best per tower. Per tower and not in all, as one tower is what a builder takes: a lone one that pays is
/// never worth less for the group it could be part of
fn tower_group(most: f32, net: impl Fn(f32) -> f32) -> (f32, f32) {
    best_count(most, |n| net(n) / n)
}

/// The count from one up to `most` at which `net` is best, and that best: strength counts squared, so the first tower of
/// a group adds little and the worth is not read off it. The number doubles while it is under `most`, then the steps
/// about the best are halved
fn best_count(most: f32, net: impl Fn(f32) -> f32) -> (f32, f32) {
    let (mut best, mut n) = ((1.0f32, net(1.0)), 2.0f32);
    while n < most {
        let v = net(n);
        if v > best.1 {
            best = (n, v);
        }
        n *= 2.0;
    }
    let mut step = (best.0 / 2.0).floor();
    while step >= 1.0 {
        for m in [best.0 - step, best.0 + step] {
            if m >= 1.0 {
                let v = net(m);
                if v > best.1 {
                    best = (m, v);
                }
            }
        }
        step = (step / 2.0).floor();
    }
    best
}

/// The part of what a tower guards that is razed before it stands: their raid has `open` seconds there until then and
/// razes all of it in `t_kill`. None where it can't be there first; all of it where nothing is behind the tower to raze
/// (`t_kill` 0: a stretch of the line, which the raid is past by then)
fn razed_before(open: f32, t_kill: f32) -> f32 {
    if open <= 0.0 { 0.0 } else { (open / t_kill.max(f32::EPSILON)).min(1.0) }
}

/// What falls of a site while we build there, when a raid that stands there takes `part` of it: it comes with chance `came`,
/// and where it does not the site stands as often as raids not seen leave it (`else_stands`, `Raids::stands`)
fn falls_while(part: f32, came: f32, else_stands: f32) -> f32 {
    1.0 - crate::brain::econ::stands_if_met(1.0 - part, came, else_stands)
}

#[cfg(test)]
mod group_tests {
    use super::{falls_while, razed_before, stopped, tower_group};
    use crate::brain::est::hold::Raids;

    // v1a214 and v1a215 to 10:00: a raider 1 s off could raze an extractor long before a tower of 40 s stands. Few such came,
    // and our extractors fell 9.6 times in 100 minutes: most of what it guards is still there when it stands
    #[test]
    fn a_raid_that_could_come_is_not_one_that_is_there() {
        let mut r = Raids::default();
        for u in 0..10 {
            r.ordered(100, 7, Some(0.0));
            r.stood_up(u, 100, 7, 0);
        }
        // one of ten lost in ten minutes: one for every 100 minutes stood
        r.gone(0, 18_000, true);
        r.side = r.sums().to_vec();
        let part = razed_before(40.0 - 1.0, 5.0);
        assert_eq!(part, 1.0);
        let falls = |came: f32| falls_while(part, came, r.stands(18_000, 1.0 - part, 40.0));
        assert!(falls(0.1) < 0.15, "{}", falls(0.1));
        // the opposites: one that stands at the site takes it all, and where none can be there in time nothing falls
        assert_eq!(falls(1.0), 1.0);
        assert_eq!(falls_while(0.0, 0.0, r.stands(18_000, 1.0, 40.0)), 0.0);
    }
    use crate::brain::army::share;

    /// What `n` towers of strength 325 each save of `worth` against a raid of 5,690, less 300 each (v1a192 at 10:00-15:00:
    /// `worth=13856 en=5690`, one tower `fixed=0.01/0.03`); each takes `step` of the time left to hold
    fn net(worth: f32, raid: f32, stand: f32, step: f32) -> impl Fn(f32) -> f32 {
        move |n| {
            let held = share(stand * 325.0, raid);
            let gain = (share((stand + n) * 325.0, raid) - held).max(0.0);
            worth * gain * (1.0 - (n - 1.0) * step).max(0.0) - n * 300.0
        }
    }

    /// v1a213 f=13112: raiders 3 s away, a Sentry up in 59 s, and a base they need 400 s to raze: most of it is still there to
    /// guard. The opposite: a raid that razes all of it before the tower stands leaves it nothing, and one that can't be
    /// there first takes nothing
    #[test]
    fn a_tower_still_guards_what_a_raid_cannot_raze_meanwhile() {
        assert!(razed_before(59.0 - 3.0, 400.0) < 0.2);
        assert_eq!(razed_before(130.0 - 3.0, 60.0), 1.0);
        assert_eq!(razed_before(20.0 - 60.0, 60.0), 0.0);
        assert_eq!(razed_before(10.0, 0.0), 1.0);
    }

    /// One tower against all that can come is worth less than its price, the group that holds is worth more
    #[test]
    fn a_place_one_tower_cannot_hold_is_held_by_a_group() {
        let f = net(13856.0, 5690.0, 0.0, 0.01);
        assert!(f(1.0) < 0.0);
        let (n, v) = tower_group(13856.0 / 300.0, f);
        assert!(n > 1.0 && v > 0.0, "{n} {v}");
    }

    /// A lone tower at mid-map stops of a raid walking past only what its fire kills on the way, not what it would win in
    /// a fight to the end (v1a57 f=318: a tower 2,900 from the extractor it was priced on took a lab's place)
    #[test]
    fn a_raid_walking_past_is_not_stopped_by_the_fight_it_would_lose() {
        // 60 dps for the 5 s a Pawn is in reach, against ten of 370 health
        assert!((stopped(0.9, 60.0, 5.0, 3700.0) - 300.0 / 3700.0).abs() < 0.001);
        // a line of twelve kills them all in that time: it holds what the fight says, and never more
        assert_eq!(stopped(0.9, 720.0, 6.0, 3700.0), 0.9);
        assert_eq!(stopped(0.9, 60.0, 5.0, 0.0), 0.9);
    }

    /// No group where nothing is guarded, where it would stand too late, or where the place is held already; and a lone
    /// tower that pays is worth no less for the group
    #[test]
    fn no_wall_where_it_holds_nothing_more() {
        assert!(tower_group(1.0, net(0.0, 5690.0, 0.0, 0.01)).1 < 0.0);
        assert!(tower_group(46.0, net(13856.0, 5690.0, 0.0, 0.5)).1 < 0.0);
        assert!(tower_group(46.0, net(13856.0, 5690.0, 60.0, 0.01)).1 < 0.0);
        let easy = net(13856.0, 325.0, 0.0, 0.01);
        assert!(tower_group(46.0, &easy).1 >= easy(1.0));
    }
}

#[cfg(test)]
mod air_tests {
    use super::*;

    /// The Dragon of the owner's Pinewood Derby game against Hailstorms, as weighed at 20:49: one alone holds 0.08
    const ONE: Force = Force { dps: 100.0, hp: 100.0 };
    const DRAGON: f32 = 339.0;

    /// Aircraft that took little of what they were told to are told little on; those that took it, all; those just seen, all
    #[test]
    fn aircraft_are_told_by_what_they_took() {
        assert!(taken_share(100.0, 5000.0, 150.0) < 0.1);
        assert!(taken_share(4822.0, 5361.0, 150.0) > 0.85);
        assert_eq!(taken_share(0.0, 0.0, 150.0), 1.0);
        assert_eq!(taken_share(9000.0, 5000.0, 150.0), 1.0);
    }

    /// A base of ten buildings of 100 about `x`, `off` from the aircraft, 50 s of their fire each; an ally's is worth 0 to us
    fn base(x: f32, off: f32, worth: f32) -> Vec<(Vec3, f32, f32, f32)> {
        (0..10).map(|i| (Vec3::new(x + 10.0 * i as f32, 0.0, 0.0), off + 10.0 * i as f32, 50.0, worth)).collect()
    }

    /// v1a240 15:33: over the ally's base next door they raze it in 500 s and ours in the 500 after, all of it. In 400 s they
    /// are not done with the first, and the far base is told nothing
    #[test]
    fn aircraft_raze_one_base_and_then_the_next() {
        let both = |ours: f32, ally: f32| [base(0.0, ours, 100.0), base(5000.0, ally, 0.0)].concat();
        let at = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(air_raze(&both(5000.0, 0.0), at, 800.0, 1000.0), 1000.0);
        assert_eq!(air_raze(&both(5000.0, 0.0), at, 800.0, 750.0), 500.0);
        assert_eq!(air_raze(&both(5000.0, 0.0), at, 800.0, 400.0), 0.0);
        assert_eq!(air_raze(&both(0.0, 5000.0), at, 800.0, 400.0), 800.0);
    }

    /// A Dragon that can take 9,000 metal is met by the group that beats it, though one tower alone is not worth its price
    #[test]
    fn a_dragon_is_met_by_a_group() {
        let share = crate::brain::army::share(ONE.strength(), DRAGON);
        assert!((share - 0.08).abs() < 0.001);
        assert!(727.0 * share < 468.0, "alone it was refused");
        let (n, v) = air_group(Force::default(), ONE, DRAGON, 9000.0, 0.0, 468.0);
        assert!((4.0..=8.0).contains(&n) && v > 0.0, "{n} {v}");
    }

    /// The opposite: a small loss buys no wall. One weak aircraft gets one tower, a scout plane that takes nothing none,
    /// and a group that stands is not built again
    #[test]
    fn a_small_threat_buys_no_wall() {
        let (n, v) = air_group(Force::default(), ONE, 30.0, 600.0, 0.0, 80.0);
        assert!(n == 1.0 && v > 0.0, "{n} {v}");
        assert!(air_group(Force::default(), ONE, 30.0, 0.0, 0.0, 80.0).1 < 0.0);
        let six = Force { dps: 600.0, hp: 600.0 };
        assert!(air_group(six, ONE, DRAGON, 2000.0, 0.0, 468.0).1 < 0.0);
    }

    /// v1a188 9:18: beside the Whirlwinds (3) flew Shurikens (1), which only stun, and a scout plane (2). Those are not
    /// fought; a Fighter (4), harmless to buildings, is once it has killed one of ours
    #[test]
    fn only_aircraft_that_hurt_are_fought() {
        let hurts = |k: i32| k == 3;
        let kept = |killed: &[i32]| [1, 2, 3, 4].into_iter().filter(|&k| fought(k, killed.iter().copied(), hurts)).collect::<Vec<_>>();
        assert_eq!(kept(&[]), [3]);
        assert_eq!(kept(&[4]), [3, 4]);
    }

    /// What they can take is never more than stands, and is nothing where they hurt nothing
    #[test]
    fn aircraft_take_no_more_than_stands() {
        let at = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(air_raze(&base(0.0, 0.0, 100.0), at, 800.0, 9000.0), 1000.0);
        assert_eq!(air_raze(&base(0.0, 0.0, 100.0), at, 800.0, 0.0), 0.0);
        assert_eq!(air_raze(&[], at, 800.0, 50.0), 0.0);
    }

    /// `Vec3::d2` is the distance, not its square: held against a reach squared, every tower reached the whole map, any
    /// Guard anywhere stood for anti-air and one place was ever weighed (to 2026-12-24). No line of the Brain may do it
    #[test]
    fn no_distance_is_held_against_a_reach_squared() {
        let squared = |l: &str| {
            let l = l.split("//").next().unwrap_or("");
            l.match_indices(".d2(").any(|(i, _)| {
                let rest = &l[i..];
                let Some(op) = rest.find(['<', '>']) else { return false };
                let w: Vec<&str> = rest[op + 1..].trim_start_matches('=').split_whitespace().collect();
                w.len() >= 3 && w[1] == "*" && w[0] == w[2].trim_end_matches([')', ';', ','])
            })
        };
        assert!(squared("if c.d2(&p) >= reach * reach / 4.0 {") && squared("x.0.d2(&at) <= q.2 * q.2)"));
        assert!(!squared("if o.pos.d2(&to) <= d.speed * dt {"));
        let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/brain")];
        let mut found = Vec::new();
        while let Some(dir) = dirs.pop() {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    dirs.push(p);
                } else {
                    let text = std::fs::read_to_string(&p).unwrap_or_default();
                    let real = |l: &&str| !l.contains("assert!");
                    found.extend(text.lines().filter(real).filter(|l| squared(l)).map(|l| format!("{}: {}", p.display(), l.trim())));
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }
}
