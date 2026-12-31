//! Eyes and the pulse: what we see of them, by looking, and what they see of us, taken away.
//!
//! Owner, 2026-12-10: "stop fucking estimating and start scouting ... you havent built a single juno yet". v1a52 ended
//! with `bases=0/1` all game and `guessed=46459 seen=9713` at 26:00: every scout was an army member walking the road,
//! dead on the way, and the unarmed flying scout an Air Plant makes could not exist. The Air Plant had no site (its
//! units fly, so it has no ground to walk: `lab_ground` None, `[ANV-LABSITE] search armap ... none` at f=1, kept), and
//! a unit with no gun and no build power joined nothing that gives orders. BARb stood up to 14 Radar Towers from 3:45
//! and 4 jammers from 19:40 (v1a52's unit history), each a unit the Juno's pulse kills, and no job kind weighed the
//! Juno: its weapon is fired by hand (`commandfire`), read as unarmed, so it was neither a tower nor a radar.
//!
//! - An eye is a unit made to see: it moves, it sees, it carries no gun and builds nothing (its def's facts). It is
//!   sent, as it is made and each time it stops, to the point of their side we have looked at least lately per second
//!   of its flight; the ground it passes is looked at (`Army::looked`), as the walking scout's is.
//! - The pulse is a weapon fired by hand from a stockpile whose blast kills what the game marks killable by it
//!   (`customparams.juno_kill` or `mine`; `luarules/gadgets/unit_juno_damage.lua`, which knows the weapon by its name
//!   `<unit>_juno_pulse`). A shot is worth the units of theirs it kills less ours in the blast: their metal, and for a
//!   radar the sight of our army it gave them until they build it again.

use crate::brain::jobs::cannon::{Standing, goes_up};
use crate::brain::{Brain, FPS};
use crate::defs::{Def, Weapon};
use crate::game::{Game, Vec3, CMD_STOCKPILE};

/// The hand-fired, stockpiled blast the game's Juno gadget recognises by its weapon name.
pub(crate) fn pulse_weapon(d: &Def) -> Option<&Weapon> {
    d.weapons.iter().find(|w| w.manual && w.stockpile && w.name.ends_with("juno_pulse"))
}

/// A unit the pulse kills (the gadget's own test: `customparams.juno_kill` or `customparams.mine`).
pub(crate) fn pulse_kills(d: &Def) -> bool {
    d.param("juno_kill").is_some() || d.param("mine").is_some()
}

/// A gun that stands and shoots further than it sees: it is told where to shoot (`cannon_fire`), and is worth what it
/// razes of theirs (`job_cannon`)
pub(crate) fn is_cannon(d: &Def) -> bool {
    !d.mobile && d.is_armed() && d.range_ground > d.los
}

/// One shot of a pulse at a place, and the next one stocked: an attack order at the ground, as players fire it (replays
/// 2195046b f=46098, f29a046b f=67439: `ATTACK` at a place, `STOCKPILE` after it, radars dead). It went as the D-gun's
/// order until 2026-12-24, which the engine refuses from a Juno (`Game::attack_ground`): 85 shots told in 9 games as
/// Armada (v1a62-v1a78) and none ever fired (`juno_n=0`; owner: "youve never used juno").
pub(crate) fn fire_pulse(g: &Game, u: i32, at: Vec3) {
    g.attack_ground(u, at, 0);
    g.custom(u, CMD_STOCKPILE, &[], 0);
}

/// Whether a shot of ours has landed on what stood at `at` and it was not seen since: dead, as far as we know. We are
/// not told of a death out of our sight, so a radar shot at stayed known and drew every next shot (v1a74 f=69967 and
/// f=72367: both at (4432,3872)). Seen again after the shot landed, it stands and counts. `shots`: place, radius, the
/// frame it lands
pub(crate) fn pulsed(shots: &[(Vec3, f32, i32)], at: Vec3, seen: i32) -> bool {
    shots.iter().any(|s| seen <= s.2 && s.0.d2(&at) <= s.1)
}

/// The share of a map of `area` left unseen for `secs` by `eyes` (sight, speed): each passes over a lane two sights wide at its speed
fn unswept(eyes: &[(f32, f32)], secs: f32, area: f32) -> f32 {
    let swept: f32 = eyes.iter().map(|(los, speed)| 2.0 * los * speed * secs).sum();
    (1.0 - swept / area.max(f32::EPSILON)).max(0.0)
}

/// The points an eye of sight `los` flies over to see a whole map of `size`: the middles of squares that fit in its circle, so
/// that no corner between four looks stays dark
fn sweep_points((w, h): (f32, f32), los: f32) -> Vec<Vec3> {
    let side = (los * std::f32::consts::SQRT_2).max(f32::EPSILON);
    let (nx, nz) = ((w / side).ceil().max(1.0), (h / side).ceil().max(1.0));
    (0..nx as i32 * nz as i32)
        .map(|i| Vec3::new(((i % nx as i32) as f32 + 0.5) * w / nx, 0.0, ((i / nx as i32) as f32 + 0.5) * h / nz))
        .collect()
}

/// A unit made to see: it moves and sees, with no gun and no build power. No step of the army or the builders orders it.
pub(crate) fn is_eye(d: &Def) -> bool {
    d.mobile && !d.builder && !d.commander && !d.is_armed() && d.los > 0.0 && d.speed > 0.0 && d.jammer <= 0.0
}

/// A jammer that walks: it moves and jams more than one radar cell (`cell`, `Defs::radar_cell`), with no gun and no
/// build power. It goes with the army (`Brain::jam_follow`), not to look.
pub(crate) fn is_jam(d: &Def, cell: f32) -> bool {
    d.mobile && !d.builder && !d.commander && !d.is_armed() && d.speed > 0.0 && d.jammer >= cell
}

impl Brain {
    /// The metal of their army we can't place now: the army we reckon they have (`EnemyCtx::unknown_m`), less what stands
    /// in our sight or radar this moment. Not all they earned that nothing seen accounts for (`bound_m`, the commander's
    /// risk): most of that is buildings, and no radar on the way sees a building. Read as that, it was 7,595 at 6:25
    /// against 1,122 of BARb's army at 6:00 and 1,811 at 7:00, and eight radars stood by 7:00 (sim tw51). The bound was
    /// taken when the reckoning was paced by what we saw and shrank the less we looked (v1a14: 8 at 3:15 against 172); it
    /// is our own share of what they earned now, whatever we see
    pub(crate) fn unseen_m(&self) -> f32 {
        self.enemy_ctx().unknown_m
    }

    /// The share of the map the eyes out, ours and our allies', do not pass over before the armies could meet (`meet_secs`): what
    /// one more is made for. One eye out was all a side had before, whatever the map: on Forge (v1a249) 3 Finches and no radar
    /// plane in 46 minutes, 140 Rovers after 30:00 (owner, 2026-12-30: "my friend has a recommendation to cover the map with
    /// scout planes to have full vision on the map (replace those that die), grid")
    pub(crate) fn eyes_leave(&self) -> f32 {
        let own = self.army.eyes.iter().filter_map(|u| self.world.own.get(u)).map(|o| o.def);
        let eyes: Vec<(f32, f32)> =
            own.chain(self.world.ally_mob.values().copied()).filter_map(|k| self.def(k)).filter(|d| is_eye(d)).map(|d| (d.los, d.speed)).collect();
        let Some(gr) = self.ground.get().filter(|_| !eyes.is_empty()) else { return 1.0 };
        let (w, h) = gr.size();
        unswept(&eyes, self.meet_secs(), w * h)
    }

    /// What lab `lab` is worth for the eyes it makes, in metal priced as ours, over the `left` of horizon `h` it stands:
    /// none if a lab of ours (standing, a frame, or claimed) makes an eye already, if a scout or an eye of ours is out
    /// (the done lab's own `look`), or if one makes a walker our scouting sends (`Army::scout`) and no road of it is held
    /// (`scout_dead` empty: every scout got where it was sent); else the look the done lab makes it on (`look_value`;
    /// an eye flies over their base, where a radar never reaches and a held road stops a walker), less its cheapest
    /// eye. The note says why.
    pub(crate) fn eye_info(&self, lab: &Def, left: f32, h: f32, p_m: f32) -> (f32, String) {
        let makes_eye = |l: &Def| l.options.iter().filter_map(|&o| self.def(o)).any(is_eye);
        let Some(eye) = lab
            .options
            .iter()
            .filter_map(|&o| self.def(o))
            .filter(|u| is_eye(u))
            .min_by(|a, b| a.value(self.defs.e_per_m).total_cmp(&b.value(self.defs.e_per_m)))
        else {
            return (0.0, String::new());
        };
        let have = self.world.own.values().any(|q| self.def(q.def).is_some_and(|qd| qd.factory && makes_eye(qd)))
            || self.claims.iter().any(|c| self.def(c.0).is_some_and(makes_eye));
        if have {
            return (0.0, " eyes=have".into());
        }
        // a scout or an eye of ours already out: the lab, done, makes no look then (`lab_picks`, `look` 0), so neither is
        // it bought on one. Priced here alone, a plant was bought on an eye it then left unmade, read idle and eaten
        // seconds after it was done, an eye of an eaten plant flying all the while (sims split2_7 f=49879 `lab:armap
        // v=8580 ... fight=-FLT_MAX eyes=armpeep:unseen=18447`, done f=50362, f=50476 `scout=armpeep ... look=0` and
        // `[ANV-EAT] armap`; split2_6 an Advanced Aircraft Plant on `eyes=armawac`, eaten 26 s after it was done)
        // (eyes that are out leave the rest of the map to one more: `eyes_leave`, in `look_value`)
        if self.army.scout.is_some() {
            return (0.0, " eyes=out".into());
        }
        // a walker of ours already looks over their side while its roads are open: the flying eye adds only where a
        // scout of ours died on the way (v1a52: every scout dead on the road, `bases=0/1` for 26 minutes). Counted
        // without it, the whole unseen army was the Aircraft Plant's while our Rovers reached every spot they were sent
        // to: an Aircraft Plant at 4:29 on `eyes=armpeep:unseen=1207:1027` (`v=178`, 1,027 of it eyes), done at 8:15,
        // its first unit a Banshee, the army 9% tier-1 air at 6:00-10:00 (sim gate, the `comp` stop); the 3 Comet
        // Catcher winners scout with 18-54 Rovers from 1.1-1.9 min and build no air before 10:00 (runs/replays.db)
        let walks = |l: &Def| {
            l.options
                .iter()
                .filter_map(|&o| self.def(o))
                .any(|u| u.mobile && !u.flies && !u.builder && !u.commander && u.los > 0.0 && u.speed > 0.0)
        };
        let walker = self.world.own.values().any(|q| self.def(q.def).is_some_and(|qd| qd.factory && walks(qd)))
            || self.claims.iter().any(|c| self.def(c.0).is_some_and(walks));
        if walker && self.army.scout_dead.is_empty() {
            return (0.0, " eyes=walk".into());
        }
        // the look the done lab makes the eye on (`lab_picks`: `look` over the eye's cost), not all of their army we can't
        // place: priced on that, a plant was bought on `unseen=74467`, read `look=0` once done 8 s later, made nothing and
        // was eaten 6 s after (sim eyes_0 f=73263 `lab:armap v=66155 ... eyes=armpeep:unseen=74467:73353`, f=73831
        // `scout=armpeep:2640/1508138 look=0`; 5 of the 11 labs eaten within a minute of done in eyes_0..7)
        let look = self.look_value();
        let v = (look * left / h.max(f32::EPSILON) - eye.value(self.defs.e_per_m)) * p_m;
        (v.max(0.0), format!(" eyes={}:look={look:.0}:{v:.0}", eye.name))
    }

    /// How long until they have a unit of kind `d` standing at `pos` again: its build time at their commander's build
    /// power after its walk from their base (the builder they surely have); `h` when that is unknown.
    pub(crate) fn again_s(&self, d: &Def, pos: Vec3, h: f32) -> f32 {
        match self.def(self.their_com).filter(|c| c.build_speed > 0.0 && c.speed > 0.0) {
            Some(c) => d.build_time / c.build_speed + self.walk_own(c, self.enemy_home, pos, c.build_distance),
            None => h,
        }
    }

    /// What a jammer of theirs costs us while it stands, measured in this game: the metal of ours that died to shooters
    /// we could not see in its circle (`World::jam_hid`, charged at each such death) a second since we first knew it,
    /// over the time they take to stand one there again (`again_s`, within the horizon) and never past the time it was
    /// measured over: what was seen to happen in that time, projected no further than that. Nothing for one that hid
    /// nothing yet: the evidence of this game, never a forecast of what a jammer may hide.
    pub(crate) fn hid_worth(&self, e: &crate::world::Enemy, d: &Def, frame: i32) -> f32 {
        let Some(&(hid, from)) = self.world.jam_hid.get(&e.id) else {
            return 0.0;
        };
        let known = ((frame - from).max(0) as f32 / FPS).max(1.0 / FPS);
        hid * (self.again_s(d, e.pos, self.h).min(self.h) / known).min(1.0)
    }

    /// What killing enemy unit `e` (its def, where it stands) is worth to us, in metal over horizon `h`: its cost, for a
    /// jammer the sight of their army it gives back to our radar, and for a radar or a scout the metal of our army in its reach, which it places for them until they build it again (its build
    /// time at their commander's build power after its walk from their base; the radar job prices our own radar's sight the same way).
    pub(crate) fn pulse_worth(&self, d: &Def, pos: Vec3, h: f32, unseen: f32, side: f32, hid: f32) -> f32 {
        let mut v = d.value(self.defs.e_per_m);
        // (owner, 2026-12-10: "JUNO + RADAR HELPS YOU SEE ... SEEING HELPS YOU EVAL AND PLAN") a jammer hides their army
        // from our radar: killed, what we can't place of their army comes back on radar in the ground it covered (its
        // share of their side), priced as our radar's sight is (`unseen_m`), until they build it again
        let again = |d: &Def| self.again_s(d, pos, h);
        if d.jammer > 0.0 && h > 0.0 && side > 0.0 {
            let cover = (std::f32::consts::PI * d.jammer * d.jammer / side).min(1.0);
            // or, once it has hidden shooters that killed ours in this game, what it was measured to cost us (`hid_worth`)
            v += (unseen * cover * (again(d) / h).min(1.0)).max(hid);
        }
        // the sight it gave them of our army: a radar's reach, a scout's eyes (the Juno is "Anti Radar / Jammer /
        // Minefield / ScoutSpam Weapon", its description in `language/en/units.json`)
        let sees = d.radar.max(d.los);
        if sees > 0.0 && h > 0.0 {
            // again once a builder of theirs walks there from their base and builds it (their commander's speed and
            // build power: the builder they surely have)
            let again = again(d);
            let army: f32 = self
                .army
                .members
                .iter()
                .filter_map(|u| self.world.own.get(u))
                .filter(|o| o.pos.d2(&pos) <= sees)
                .filter_map(|o| self.def(o.def))
                .map(|q| q.value(self.defs.e_per_m))
                .sum();
            v += army * (again / h).min(1.0);
        }
        v
    }

    /// The best `n` blasts of radius `r` at what we know of theirs, taken one after another (each kills what it covers,
    /// the next aims at what is left), each worth more than `floor`: where, and what it is worth (`pulse_worth` of
    /// theirs less the same of ours inside it). A unit of theirs only on radar or remembered where it stood counts if it
    /// stands still; a mobile one only while it is in sight or on radar. One a shot of ours has hit counts no more until
    /// it is seen again (`pulsed`).
    pub(crate) fn pulse_aims(&self, g: &Game, r: f32, n: usize, floor: f32, h: f32) -> Vec<(Vec3, f32)> {
        let unseen = self.unseen_m();
        // their side: their start box, else the map shared among the teams
        let side = self
            .setup
            .boxes
            .iter()
            .find(|(&a, _)| a != g.ally)
            .map(|(_, b)| (b.x1 - b.x0) * (b.z1 - b.z0))
            .unwrap_or(self.map.0 * self.map.1 / 2.0);
        let mut theirs: Vec<(Vec3, f32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| self.def(e.def).map(|d| (e, d)))
            .filter(|(e, d)| pulse_kills(d) && (!d.mobile || e.los || e.radar) && !pulsed(&self.army.pulsed, e.pos, e.seen))
            .map(|(e, d)| (e.pos, self.pulse_worth(d, e.pos, h, unseen, side, self.hid_worth(e, d, g.frame))))
            .collect();
        let ours: Vec<(Vec3, f32)> = self
            .world
            .own
            .values()
            .filter_map(|o| self.def(o.def).filter(|d| pulse_kills(d)).map(|d| (o.pos, d.value(self.defs.e_per_m))))
            .collect();
        let mut out = Vec::new();
        while out.len() < n && !theirs.is_empty() {
            let best = theirs
                .iter()
                .map(|&(c, _)| {
                    let got: f32 = theirs.iter().filter(|t| t.0.d2(&c) <= r).map(|t| t.1).sum();
                    let lost: f32 = ours.iter().filter(|t| t.0.d2(&c) <= r).map(|t| t.1).sum();
                    (got - lost, c)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((v, c)) = best.filter(|b| b.0 > floor) else { break };
            out.push((c, v));
            theirs.retain(|t| t.0.d2(&c) > r);
        }
        out
    }

    /// A unit just finished: an eye is sent to look, a pulse starts its first stock.
    pub(crate) fn eyes_done(&mut self, g: &mut Game, u: i32, d: &Def) {
        if is_jam(d, self.defs.radar_cell) {
            self.army.jams.insert(u);
            self.jam_follow(g, u);
        } else if is_eye(d) {
            self.army.eyes.insert(u);
            self.eye_send(g, u);
        } else if let Some(w) = pulse_weapon(d) {
            let stock = (w.reload * FPS) as i32;
            if self.chain(g, u, "eyes") {
                g.custom(u, CMD_STOCKPILE, &[], 0);
            }
            self.army.pulses.insert(u, g.frame + stock);
            g.log(&format!("[ANV-PULSE] f={} #{u} up: first stock ready f={}", g.frame, g.frame + stock));
        }
    }

    /// Send eye `u` to the point of theirs we have looked at least lately per second of its flight: their labs seen,
    /// their starts, where fighters of theirs were last seen, and their box on a grid of its sight. Not within the air
    /// reach of a gun of theirs we know of, nor within its sight of where an eye died after the last look there.
    pub(crate) fn eye_send(&mut self, g: &mut Game, u: i32) {
        let f = g.frame;
        let Some(o) = self.world.own.get(&u) else { return };
        let Some(d) = self.def(o.def) else { return };
        let (from, los, speed, name) = (o.pos, d.los, d.speed, d.name.clone());
        let mut cands: Vec<Vec3> = Vec::new();
        cands.push(self.enemy_home);
        cands.extend(self.their_starts.iter().map(|s| s.1));
        for e in self.world.enemies.values() {
            if let Some(ed) = self.def(e.def) {
                if (!ed.mobile && ed.factory) || (ed.mobile && ed.is_armed() && !e.los) {
                    cands.push(e.pos);
                }
            }
        }
        // the whole map on a grid of its sight, but what our side sees anyway and where another eye is bound. Only their box was
        // looked over before: a raid on its way, or a plant set up outside it, was nobody's to find
        cands.extend(sweep_points(g.map_size(), los));
        let ours: Vec<(Vec3, f32)> = {
            let own = self.world.own.values().filter(|o| o.done && !self.army.eyes.contains(&o.id)).map(|o| (o.pos, o.def));
            let ally = self.world.ally_bld.values().map(|b| (b.1, b.0));
            let bound = self.army.eye_to.iter().filter(|e| *e.0 != u && self.army.eyes.contains(e.0)).map(|e| (e.1 .0, los));
            own.chain(ally).filter_map(|(p, k)| self.def(k).map(|k| (p, k.los))).chain(bound).collect()
        };
        cands.retain(|p| !ours.iter().any(|(q, r)| q.d2(p) <= *r));
        // every known gun that can hurt this eye (its target categories and its damage against the eye's armour: a
        // Grunt's beam hits a Blink for 7 a shot, `can_hit`), where it stands, its reach against the eye and its dps.
        // Only the guns made for air were weighed (`range_air`): gate sim 2026-12-10, four Blinks in a row flew straight
        // from home to their start over 47 Grunts and Aggravators and died mid-map, the first at (3626,1769)
        let hp = d.health;
        let guns: Vec<(Vec3, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| {
                let ed = self.def(e.def)?;
                let dps = self.defs.dps(ed, d);
                (dps > 0.0).then(|| (e.pos, self.defs.range_vs(ed, d), dps))
            })
            .collect();
        // where an eye died and nothing has looked since stands as a gun it could not live through, out to its sight
        // (what killed it stood where it saw): the next one flies round it, as a player's second scout takes the edge
        let mut guns = guns;
        for (q, df) in &self.army.eye_dead {
            let looked = self.army.looked.iter().filter(|(l, r, _)| l.d2(q) < *r).map(|l| l.2).max().unwrap_or(i32::MIN);
            if *df > looked {
                guns.push((*q, los, hp * speed / los.max(f32::EPSILON)));
            }
        }
        // the damage taken flying the leg a..b: each gun's chord through its reach, flown at the eye's speed
        let leg = |a: &Vec3, b: &Vec3| -> f32 {
            let (dx, dz) = (b.x - a.x, b.z - a.z);
            let l2 = dx * dx + dz * dz;
            guns.iter()
                .map(|(q, r, dps)| {
                    let t = if l2 > 0.0 { (((q.x - a.x) * dx + (q.z - a.z) * dz) / l2).clamp(0.0, 1.0) } else { 0.0 };
                    let (cx, cz) = (a.x + t * dx - q.x, a.z + t * dz - q.z);
                    let h2 = r * r - (cx * cx + cz * cz);
                    if h2 <= 0.0 {
                        return 0.0;
                    }
                    // the chord's length, cut to the leg's own
                    let l = l2.sqrt();
                    let along = (t * l - h2.sqrt()).max(0.0);
                    let till = (t * l + h2.sqrt()).min(l);
                    // along: the chord of the leg through the gun's reach at the eye's pace, the leg as it is flown
                    (till - along).max(0.0) / speed.max(f32::EPSILON) * dps
                })
                .sum()
        };
        // the ways there: straight, or by a turn at one of the map's corners or the two corners of the box the trip spans
        // (a player flies a scout round an army, along the edge); the way taken is the quickest it lives through
        let (mw, mh) = g.map_size();
        let turns = |p: &Vec3| -> Vec<Vec3> {
            let mut v = vec![Vec3::new(p.x, 0.0, from.z), Vec3::new(from.x, 0.0, p.z)];
            for (x, z) in [(los, los), (mw - los, los), (los, mh - los), (mw - los, mh - los)] {
                v.push(Vec3::new(x, 0.0, z));
            }
            v
        };
        let way = |p: &Vec3| -> Option<(f32, Option<Vec3>, f32)> {
            let mut best: Option<(f32, Option<Vec3>, f32)> = None;
            let straight = leg(&from, p);
            if straight < hp {
                best = Some((from.d2(p), None, straight));
            }
            for w in turns(p) {
                let dmg = leg(&from, &w) + leg(&w, p);
                let dist = from.d2(&w) + w.d2(p);
                if dmg < hp && best.as_ref().is_none_or(|b| dist < b.0) {
                    best = Some((dist, Some(w), dmg));
                }
            }
            best
        };
        let last_look = |p: &Vec3| {
            self.army
                .looked
                .iter()
                .filter(|(l, r, _)| l.d2(p) < *r)
                .map(|l| l.2)
                .max()
        };
        // a look is one order, and a unit takes at most `CHURN_N` a game minute (the owner's hard gate): a leg flown in
        // less than its share of that minute is no look worth an order, the eye passes such points on its way. Picked
        // by age per second of flight alone, a Blink took the nearest point of their box each time, 870 away, a new
        // order every 3 s, and the game ended on churn (gate sim 2026-12-11 f=18078-18859, #2442 armpeep)
        let spacing = crate::game::CHURN_FRAMES as f32 / crate::game::CHURN_N as f32 / FPS;
        let alive = |p: &Vec3| {
            !guns.iter().any(|(q, r, _)| q.d2(p) <= *r) && {
                let lf = last_look(p).unwrap_or(i32::MIN);
                !self.army.eye_dead.iter().any(|(q, df)| *df > lf && q.d2(p) <= los)
            }
        };
        // the seconds of a way: a flyer's is its length at its speed; an eye that walks goes over the ground leg by leg
        // (`walk_own`), its turn included: a ground eye timed by the straight line was sent past cliffs as if there were none
        // (owner, 2026-12-15: "i remember you running into cliffs")
        let secs = |dist: f32, a: Vec3, via: Option<Vec3>, b: Vec3| -> f32 {
            if d.flies {
                // along: a flyer's way is its straight legs
                dist / speed.max(f32::EPSILON)
            } else {
                via.map_or_else(|| self.walk_own(d, a, b, 0.0), |v| self.walk_own(d, a, v, 0.0) + self.walk_own(d, v, b, 0.0))
            }
        };
        let scored: Vec<(f32, Vec3, Option<Vec3>, f32, f32)> = cands
            .iter()
            .filter(|p| alive(p))
            .filter_map(|p| {
                let (dist, via, dmg) = way(p)?;
                let age = (f - last_look(p).unwrap_or(0)) as f32 / FPS;
                let fly = secs(dist, from, via, *p).max(1.0 / FPS);
                Some((age / fly, *p, via, dmg, fly))
            })
            .collect();
        let orders = |via: &Option<Vec3>| if via.is_some() { 2.0 } else { 1.0 };
        // every point near: the best of them still (an eye standing still sees nothing new), but not the ground it is
        // over: a Blink #2071 in their corner, every other point past guns it could not live through, was sent to the
        // point 19 under it at each arrival, 45 frames apart (sim vf5 f=17625-17805, the churn stop at 9:53)
        let home = way(&self.home).map(|w| (w.0, w.1));
        let best = scored
            .iter()
            .filter(|c| c.4 >= spacing * orders(&c.2))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .or_else(|| scored.iter().filter(|c| from.d2(&c.1) > los).max_by(|a, b| a.0.total_cmp(&b.0)))
            .cloned();
        let Some((score, at, via, dmg, fly)) = best else {
            g.log(&format!(
                "[ANV-EYE] f={f} #{u} nowhere to look: every point of theirs within a gun's reach, where an eye died, or past guns it can't live through (guns={})",
                guns.len()
            ));
            // it flies home where the way is safe, as a player takes a scout out, and looks for a way again from there;
            // without one, or there already, it waits (`eye_wait`)
            match home.filter(|(dist, via)| secs(*dist, from, *via, self.home) >= spacing * orders(via)) {
                Some((_, via)) => {
                    let mut opt = 0;
                    for p in via.into_iter().chain([self.home]) {
                        if self.chain(g, u, "eyes") {
                            g.move_to(u, Vec3::new(p.x, g.elevation(p.x, p.z), p.z), opt);
                        }
                        opt = crate::game::OPT_SHIFT;
                    }
                    self.army.eye_to.insert(u, (self.home, f));
                }
                None => self.eye_wait(g, u, from, los),
            }
            return;
        };
        // and the eye's decision stands its minute's even share of orders (`ORDER_PACE`, the churn budget): a look flown sooner is
        // followed by the next ones in the same decision, queued as a player shift-clicks a scout's route, each the
        // oldest per second from the last and a leg of its share of the minute, while the route's damage stays under
        // its health
        let mut tour: Vec<Vec3> = Vec::new();
        let (mut t, mut hit, mut last) = (fly, dmg, at);
        let redecide = crate::game::ORDER_PACE as f32 / FPS;
        while t < redecide {
            let next = cands
                .iter()
                .filter(|p| alive(p))
                .filter(|p| p.d2(&at) > los && tour.iter().all(|q| q.d2(p) > los))
                .filter_map(|p| {
                    let fl = secs(last.d2(p), last, None, *p);
                    let dm = leg(&last, p);
                    // the whole route's flight against its orders, not each leg alone: a short first look (no point a
                    // share away) and two legs of 6 s each made three orders in 14.6 s, the next route at its end, 11
                    // orders in 1,697 frames (sim ch16h f=37374-39071, Blink #3926, the churn stop at 21:42)
                    let n = orders(&via) + tour.len() as f32 + 1.0;
                    (fl >= spacing && t + fl >= spacing * n && hit + dm < hp).then(|| {
                        let age = (f - last_look(p).unwrap_or(0)) as f32 / FPS;
                        (age / fl, *p, fl, dm)
                    })
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, p, fl, dm)) = next else { break };
            tour.push(p);
            t += fl;
            hit += dm;
            last = p;
        }
        // a near look the next ones do not fill out to its orders' share of the minute is not flown: it waits where it is,
        // patrolling, till a foe's death opens a way. A Scout #2246 was given a look 3.1 s off by a turn, two orders, and the
        // next 135 frames on (sim vj11 f=19125-19260, the churn stop at 10:55)
        if t < spacing * (orders(&via) + tour.len() as f32) {
            g.log(&format!("[ANV-EYE] f={f} #{u} waits: the best look ({:.0},{:.0}) is {t:.1} s of flight for {} orders", at.x, at.z,
                orders(&via) + tour.len() as f32));
            self.eye_wait(g, u, from, los);
            return;
        }
        let at = Vec3::new(at.x, g.elevation(at.x, at.z), at.z);
        match via {
            Some(w) => {
                if self.chain(g, u, "eyes") {
                    g.move_to(u, Vec3::new(w.x, g.elevation(w.x, w.z), w.z), 0);
                }
                if self.chain(g, u, "eyes") {
                    g.move_to(u, at, crate::game::OPT_SHIFT);
                }
            }
            None => {
                if self.chain(g, u, "eyes") {
                    g.move_to(u, at, 0);
                }
            }
        }
        for p in &tour {
            if self.chain(g, u, "eyes") {
                g.move_to(u, Vec3::new(p.x, g.elevation(p.x, p.z), p.z), crate::game::OPT_SHIFT);
            }
        }
        self.army.eye_to.insert(u, (at, f));
        g.log(&format!(
            "[ANV-EYE] f={f} #{u} {} to ({:.0},{:.0}) via={} d={:.0} age/s={score:.2} dmg={hit:.0}/{hp:.0} then={} s={t:.1} guns={} looked={}",
            name,
            at.x,
            at.z,
            via.map_or("-".to_string(), |w| format!("({:.0},{:.0})", w.x, w.z)),
            from.d2(&at),
            tour.len(),
            guns.len(),
            self.army.looked.len()
        ));
    }

    /// Eye `u` at `at` has no look worth an order and no safe way home: it patrols its own sight's ground there, so what
    /// passes is seen, until a foe's death may open a way (`on_enemy_destroyed`)
    fn eye_wait(&mut self, g: &mut Game, u: i32, at: Vec3, los: f32) {
        if self.chain(g, u, "eyes") {
            // towards the map's middle, so the place is on the map, its sight's reach away at most
            let (w, h) = g.map_size();
            let mid = Vec3::new(w / 2.0, 0.0, h / 2.0);
            let k = (los / at.d2(&mid).max(f32::EPSILON)).min(1.0) / 2.0;
            let (x, z) = (at.x + (mid.x - at.x) * k, at.z + (mid.z - at.z) * k);
            g.patrol_to(u, Vec3::new(x, g.elevation(x, z), z), 0);
        }
        self.army.eye_to.insert(u, (at, g.frame));
        self.army.eye_waits.insert(u);
    }

    /// An eye that stopped (there, or its order ended) looks where it stands and goes on.
    pub(crate) fn eye_idle(&mut self, g: &mut Game, u: i32) {
        // a jammer that stopped: the member it walked with is gone, or it had none
        if self.army.jams.contains(&u) && self.army.jam_to.get(&u).map_or(true, |t| t.1 != g.frame) {
            self.jam_follow(g, u);
            return;
        }
        // (its decision stands while its minute has no room for another order, `Game::order_room`: a waiting one woken sooner
        // waits for the next death)
        // (a route still on its way to it counts: its queue reads empty until it arrives, sim vk1 f=24330)
        if (g.order_on_way(u) || g.unit_order_count(u) > 0) && self.army.eye_to.contains_key(&u) && !g.order_room(u, crate::game::ORDER_PACE) {
            if self.army.eyes.contains(&u) {
                self.army.eye_waits.insert(u);
            }
            return;
        }
        // (sent this frame already: the idle that follows a finished unit's first order is no new stop)
        if !self.army.eyes.contains(&u) || self.army.eye_to.get(&u).is_some_and(|t| t.1 == g.frame) {
            return;
        }
        if let Some((o, los)) = self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (o.pos, d.los))) {
            Self::look_at(&mut self.army.looked, o, los, g.frame);
        }
        self.eye_send(g, u);
    }

    /// An eye died: where it died holds the points within its sight until a look there is newer.
    pub(crate) fn eye_dead(&mut self, g: &Game, u: i32) {
        if self.army.eyes.remove(&u) {
            if let Some(o) = self.world.own.get(&u) {
                self.army.eye_dead.push((o.pos, g.frame));
                g.log(&format!("[ANV-EYE] f={} #{u} dead at ({:.0},{:.0})", g.frame, o.pos.x, o.pos.z));
            }
            self.army.eye_to.remove(&u);
            self.army.eye_waits.remove(&u);
        }
        self.army.pulses.remove(&u);
        self.army.jams.remove(&u);
        self.army.jam_to.remove(&u);
    }

    /// Where one more jammer of circle `r` would walk, and the share of the army only it would hide (`jam_place`): the ones that
    /// stand hide where they are, the ones that walk (`u` left out) round the member each goes with. To buy one (`u` none) every
    /// walking one we have, and the `coming` in our labs, counts at the best places still open, wherever it walks now
    pub(crate) fn jam_spot(&self, r: f32, u: Option<i32>, coming: usize) -> Option<(i32, f32)> {
        let body: Vec<(i32, Vec3, f32)> = self
            .army
            .members
            .iter()
            // the body alone: a member away on a raid, a hunt or a look takes the jammer with it, off on its own across
            // the map (owner, 2026-12-19: "your mobile jammers seem to wander radomly")
            .filter(|m| !self.army.away(m))
            .filter_map(|m| self.world.own.get(m).and_then(|o| self.def(o.def).map(|d| (*m, o.pos, d.cost_m))))
            .collect();
        let (mut hid, mut walk) = (Vec::new(), 0);
        for (id, o) in self.world.own.iter().filter(|(id, o)| o.done && Some(**id) != u) {
            let Some(d) = self.def(o.def).filter(|d| d.jammer >= self.defs.radar_cell) else { continue };
            if !d.mobile {
                hid.push((o.pos, d.jammer));
            } else if u.is_none() {
                walk += 1;
            } else if let Some(m) = self.army.jam_to.get(id).filter(|t| !self.army.away(&t.0)).and_then(|t| self.world.own.get(&t.0)) {
                hid.push((m.pos, d.jammer));
            }
        }
        jam_place(&body, &hid, walk + coming, r)
    }

    /// Jammer `u` walks with the army: it guards the member round whom it hides the most (`jam_spot`), so it goes where
    /// the army goes. Given again only when it stops (the member died) or an army forms where there was none
    /// (`jams_join`). Whether there was anything left to hide: with nothing it gets no order
    pub(crate) fn jam_follow(&mut self, g: &mut Game, u: i32) -> bool {
        let r = self.world.own.get(&u).and_then(|o| self.def(o.def)).map_or(0.0, |d| d.jammer);
        let Some((m, hides)) = self.jam_spot(r, Some(u), 0).filter(|s| s.1 > 0.0) else {
            self.army.jam_to.remove(&u);
            return false;
        };
        if self.chain(g, u, "eyes") {
            g.guard(u, m, 0);
        }
        self.army.jam_to.insert(u, (m, g.frame));
        g.log(&format!("[ANV-JAMMER] f={} #{u} walks with #{m} of {}, hides {hides:.2} of the army", g.frame, self.army.members.len()));
        true
    }

    /// An army member joined, or members left the body (a raid party, a hunt, a look): a jammer of ours that walks with
    /// no one, or with a member now away, goes with the body. One whose member stayed keeps it. With nothing left to hide for
    /// one, there is nothing for the rest
    pub(crate) fn jams_join(&mut self, g: &mut Game) {
        let idle: Vec<i32> = self
            .army
            .jams
            .iter()
            .filter(|j| self.army.jam_to.get(j).is_none_or(|t| self.army.away(&t.0)))
            .copied()
            .collect();
        for j in idle {
            if !self.jam_follow(g, j) {
                break;
            }
        }
    }

    /// Each cannon of ours (`is_cannon`) whose target is down by its fire's reckoning, or seen gone, is given its next: the
    /// building or ground unit in sight of theirs (`may_aim`) worth the most a second of its fire that no other of ours is at. A building
    /// it was at counts as razed until seen again (`pulsed`): a death out of our sight is told to nobody. One that walks is let go once
    /// it is out of sight. With nothing in reach it waits for the count of those it may aim at to change
    fn cannon_fire(&mut self, g: &mut Game) {
        let f = g.frame;
        let aimable = |e: &crate::world::Enemy| {
            e.building || self.def(e.def).is_some_and(|t| super::jobs::cannon::may_aim(t.mobile, t.flies, e.los || e.radar, true))
        };
        let known = self.world.enemies.values().filter(|e| aimable(e)).count() as i32;
        let held: Vec<i32> = self.army.cannons.values().map(|c| c.0).filter(|t| self.world.enemies.get(t).is_some_and(aimable)).collect();
        let guns: Vec<(i32, Vec3, i32)> =
            self.world.own.values().filter(|o| o.done && self.def(o.def).is_some_and(is_cannon)).map(|o| (o.id, o.pos, o.def)).collect();
        self.army.cannons.retain(|u, _| guns.iter().any(|x| x.0 == *u));
        for (u, pos, def) in guns {
            let was = self.army.cannons.get(&u).copied();
            match was {
                Some((-1, n)) if n == known => continue,
                Some((t, until)) if t >= 0 && f < until && held.contains(&t) => continue,
                Some((t, until)) if t >= 0 && f >= until => {
                    if let Some(at) = self.world.enemies.get(&t).filter(|e| e.building).map(|e| e.pos) {
                        self.army.pulsed.push((at, 0.0, f));
                        let enemies = &self.world.enemies;
                        self.army.pulsed.retain(|s| enemies.values().any(|e| pulsed(std::slice::from_ref(s), e.pos, e.seen)));
                    }
                }
                _ => {}
            }
            let Some(d) = self.def(def) else { continue };
            let targets = self.cannon_targets(g, d, pos, true);
            // with what goes up beside each when it falls: a reactor in the middle of a base before one alone
            let near: Vec<Standing> = targets
                .iter()
                .map(|t| {
                    let k = self.world.enemies.get(&t.0).and_then(|e| self.def(e.def));
                    k.map_or((t.1, t.2, f32::INFINITY, 0.0, 0.0), |k| (t.1, t.2, k.health, k.death_aoe, k.death_damage))
                })
                .collect();
            let next = (0..targets.len())
                .map(|i| (targets[i].0, targets[i].1, goes_up(&near, i), targets[i].3))
                .filter(|t| !self.army.cannons.iter().any(|c| *c.0 != u && c.1.0 == t.0))
                .max_by(|a, b| (a.2 / a.3.max(f32::EPSILON)).total_cmp(&(b.2 / b.3.max(f32::EPSILON))));
            let Some((id, at, worth, secs)) = next.filter(|t| t.3.is_finite()) else {
                self.army.cannons.insert(u, (-1, known));
                continue;
            };
            if !self.chain(g, u, "eyes") {
                continue;
            }
            // one that walks is followed by the engine's own aim, a building out of sight only takes fire at its place
            if self.world.enemies.get(&id).is_some_and(|e| e.building) {
                g.attack_ground(u, at, 0);
            } else {
                g.attack(u, id, 0);
            }
            self.army.cannons.insert(u, (id, f + (secs * FPS) as i32));
            g.log(&format!("[ANV-CANNON] f={f} #{u} fires at #{id} ({:.0},{:.0}) worth={worth:.0} secs={secs:.0} known={known}", at.x, at.z));
        }
    }

    /// Each look: the eyes mark the ground they pass (each time one has moved a sight past its last mark), and a pulse
    /// whose stock is ready fires at the best blast worth its shot, then stocks the next. A ready pulse with nothing
    /// worth its shot waits for what it can kill to change (the count of killable units of theirs we know).
    pub(crate) fn eyes_step(&mut self, g: &mut Game) {
        let f = g.frame;
        let eyes: Vec<(Vec3, f32)> = self
            .army
            .eyes
            .iter()
            .filter_map(|u| self.world.own.get(u))
            .filter_map(|o| self.def(o.def).map(|d| (o.pos, d.los)))
            .collect();
        for (pos, los) in eyes {
            if !self.army.looked.iter().any(|(l, r, _)| l.d2(&pos) < r.min(los) / 2.0) {
                Self::look_at(&mut self.army.looked, pos, los, f);
            }
        }
        self.cannon_fire(g);
        let ready: Vec<i32> = self.army.pulses.iter().filter(|(_, &t)| f >= t).map(|(&u, _)| u).collect();
        if ready.is_empty() {
            return;
        }
        let known = self
            .world
            .enemies
            .values()
            .filter(|e| self.def(e.def).is_some_and(pulse_kills))
            .count();
        if self.army.pulse_key == Some(known) {
            return;
        }
        let h = self.horizon(g);
        for u in ready {
            let Some(w) = self.world.own.get(&u).and_then(|o| self.def(o.def)).and_then(pulse_weapon).cloned() else {
                self.army.pulses.remove(&u);
                continue;
            };
            // the whole price of a shot: 200 metal and 12,000 energy for the Juno's (its metal was left out)
            let shot = w.cost_m + w.cost_e / self.defs.e_per_m.max(f32::EPSILON);
            let Some(&(at, v)) = self.pulse_aims(g, w.aoe, 1, shot, h).first() else {
                g.log(&format!("[ANV-PULSE] f={f} #{u} holds: nothing of theirs worth a shot ({shot:.0}) in a blast of {:.0}, {known} killable known", w.aoe));
                self.army.pulse_key = Some(known);
                continue;
            };
            // the shot and the next stock are both the scouting branch's orders. The shot told before the branch was asked
            // reached command from nobody, and the side's one plan refused it (sims xm3 21:57 and xm6 21:35, the `apart` stop
            // with 135 metal a second against 80 and 201 against 45)
            if !self.chain(g, u, "eyes") {
                continue;
            }
            fire_pulse(g, u, at);
            // what it hits is taken as dead once it lands, until seen again; a shot whose blast holds nothing we still know
            // of is forgotten
            let fly = self.world.own.get(&u).map_or(0.0, |o| o.pos.d2(&at)) / w.speed.max(f32::EPSILON);
            let lands = f + (fly * FPS) as i32;
            self.army.pulsed.push((at, w.aoe, lands));
            let enemies = &self.world.enemies;
            self.army.pulsed.retain(|s| enemies.values().any(|e| pulsed(std::slice::from_ref(s), e.pos, e.seen)));
            self.army.pulses.insert(u, f + (w.reload * FPS) as i32);
            self.army.pulse_key = None;
            g.log(&format!("[ANV-PULSE] f={f} #{u} fires at ({:.0},{:.0}) worth={v:.0} shot={shot:.0} r={:.0} known={known} lands={lands}", at.x, at.z, w.aoe));
        }
    }
}

#[cfg(test)]
mod pulse_tests {
    use super::*;

    /// v1a74 f=69967 and f=72367: two shots at one place. What a shot hit is not aimed at again unseen; the opposite: one
    /// seen after the shot landed, and one outside its blast, are
    #[test]
    fn what_a_shot_hit_is_aimed_at_again_only_once_seen() {
        let at = |x: f32| Vec3::new(x, 0.0, 3872.0);
        let shots = [(at(4432.0), 700.0, 70300)];
        assert!(pulsed(&shots, at(4500.0), 69000));
        assert!(!pulsed(&shots, at(4500.0), 70400));
        assert!(!pulsed(&shots, at(5200.0), 69000));
    }
}

/// The member of `body` (id, place, metal) round whom one more jammer of circle `r` hides the most, and that share of the body's
/// metal, once those `hid` already (place, circle) are taken out and `before` more jammers have each taken the best place left. Counted
/// where each walks instead, those whose member had left all went to one member and hid it 28 times over, the body read as
/// unhidden and one more was bought: 83 in the game on Forge, 9 of 10 of their orders hiding nothing (owner, 2026-12-30: "52
/// obscurers clumped and riding through your own base............")
fn jam_place(body: &[(i32, Vec3, f32)], hid: &[(Vec3, f32)], before: usize, r: f32) -> Option<(i32, f32)> {
    let all: f32 = body.iter().map(|m| m.2).sum();
    let mut open: Vec<_> = body.iter().filter(|m| !hid.iter().any(|h| m.1.d2(&h.0) <= h.1)).collect();
    let mut left = before;
    loop {
        let hides = |p: &Vec3| open.iter().filter(|m| m.1.d2(p) <= r).map(|m| m.2).sum::<f32>();
        let (m, p, v) = body.iter().map(|m| (m.0, m.1, hides(&m.1))).max_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(&a.0)))?;
        if left == 0 || v <= 0.0 {
            return Some((m, v / all.max(f32::EPSILON)));
        }
        open.retain(|m| m.1.d2(&p) > r);
        left -= 1;
    }
}

#[cfg(test)]
mod jam_tests {
    use super::{jam_place, Vec3};

    /// Two groups 2,000 apart: the first jammer hides one, the second the other, and a third has nothing to hide. The opposite:
    /// with none before it the larger group is worth one, and an army that grew a third group is worth a third
    #[test]
    fn a_jammer_is_worth_only_what_the_others_cannot_hide() {
        let at = |x: f32| Vec3 { x, y: 0.0, z: 0.0 };
        let mut body = vec![(1, at(0.0), 300.0), (2, at(100.0), 300.0), (3, at(2000.0), 400.0)];
        assert_eq!(jam_place(&body, &[], 0, 450.0), Some((1, 0.6)));
        assert_eq!(jam_place(&body, &[], 1, 450.0), Some((3, 0.4)));
        assert_eq!(jam_place(&body, &[], 2, 450.0).map(|x| x.1), Some(0.0));
        assert_eq!(jam_place(&body, &[(at(50.0), 450.0)], 0, 450.0), Some((3, 0.4)));
        body.push((4, at(5000.0), 1000.0));
        assert_eq!(jam_place(&body, &[], 2, 450.0), Some((3, 0.2)));
    }
}

#[cfg(test)]
mod sweep_tests {
    use super::{sweep_points, unswept};

    /// Forge (9,216 a side), 60 s until the armies meet: a Finch (sight 835, speed 360) leaves more than half the map, so a second is
    /// worth making. The opposites: with four out nothing is left for a fifth, and one is enough on a map a quarter the side
    #[test]
    fn one_more_eye_is_worth_what_the_others_leave() {
        let finch = (835.0, 360.0);
        let area = 9216.0f32 * 9216.0;
        assert_eq!(unswept(&[], 60.0, area), 1.0);
        let one = unswept(&[finch], 60.0, area);
        assert!(one > 0.5 && one < 0.6, "{one}");
        assert_eq!(unswept(&[finch; 4], 60.0, area), 0.0);
        assert_eq!(unswept(&[finch], 60.0, area / 16.0), 0.0);
    }

    /// Every place of the map, its corners too, lies within a sight of a point flown over, and none of them off the map
    #[test]
    fn the_points_flown_over_show_the_whole_map() {
        let (w, h, los) = (10240.0f32, 8192.0f32, 835.0f32);
        let at = sweep_points((w, h), los);
        assert!(at.iter().all(|p| p.x > 0.0 && p.x < w && p.z > 0.0 && p.z < h));
        for i in 0..=40 {
            for k in 0..=40 {
                let q = super::Vec3::new(w * i as f32 / 40.0, 0.0, h * k as f32 / 40.0);
                assert!(at.iter().any(|p| p.d2(&q) <= los), "{},{}", q.x, q.z);
            }
        }
        assert!(at.len() <= 72, "{}", at.len());
    }
}
