//! The stance: what the army's members do, decided in one round for the whole army (docs/wiki/stance.md).
//!
//! Owner, 2026-12-17, after his 3v3 on Lavender Bender v2 (`runs/h3v3a`): "you cannot just put your army on top of your
//! center base and expect to win, you need to make more maneuvers... also the churn is insane" / "normally a player would
//! walk forward with like 5 thugs" / "you just wait until you are destroyed" / "you need to rework the stance bullshit" /
//! "completely" / "map size matters a lot in this. the smaller the map the faster you should move".
//!
//! The old stance (`army_loop`) moved one body with one mode, and weighed every attack against the estimated *unseen*
//! army placed at every target: in the 3v3, team 5 logged `att=-` on every round but one (`gs_min=11254 ... more=5126`)
//! and held its base centre all game while its builders died in the open. This one does what a player does: the members
//! standing together are a squad; each squad fights where the fight it can see is won, steps back where it is lost,
//! meets a raid seen at home, and otherwise walks forward toward their base as far as the fights seen on the way are won.
//! The unknown is found by walking into it with the option to step back. Every option is valued per second of the walk
//! along the ground (`walk_secs`), so a short map makes every walk short and the army moves sooner.
//!
//! One round, on the army's events (a member added or lost, a foe seen or lost: `army_tick`). Orders only on change: a
//! member at its squad's place patrols there and is left alone (the churn in the 3v3: one fighter given 13 orders in
//! 1,478 frames by `army_rest`'s "fights on to the body's place").
use super::army::Force;
use super::Brain;
use crate::game::{Game, Vec3};
use std::collections::BTreeMap;

/// The order last given to a member by the stance: where to, where it stood when told, and how
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub place: Vec3,
    /// the squad's place it was dealt from: while that stays, a member re-dealt a slot as the squad re-forms keeps its
    /// order (slots dealt anew each round sent one Pawn on the enemy start between a fight-walk and a patrol 450 apart every
    /// 4-8 s, sim seed_od70_2 #1441 f=11370-12847, 7 `churn` stops over 12 games)
    pub goal: Vec3,
    pub from: Vec3,
    pub how: How,
}

/// How a member was told to its place: a fight-walk there, or a patrol at it once there (or where it stands when its
/// last fight-walk to the same goal made no way). A plain walk for a fight-walk the real engine ended short (378-707
/// `[ANV-CHURN]` lines a game in v1a64-68, 0 in memory) walked members past what they met and was taken out (od78);
/// a real game's churn on early ends is to be watched
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Fight,
    Patrol,
}

/// What a squad does this round
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// destroy a building or builder of theirs (its id), where the fight there is won
    Strike(i32),
    /// meet their armed unit (its id) seen on our ground
    Defend(i32),
    /// the fight where it stands is lost: to the nearest cover
    Fall,
    /// the strongest squad, nothing worth a strike: forward toward their base, as far as the fights seen are won
    Advance,
    /// nothing worth a strike and a stronger squad of ours stands elsewhere: to it (the lead's id)
    Join(i32),
    /// the strongest squad, the fight one step forward lost: it holds where it is won
    Hold,
}

impl Act {
    /// The option's word in `[ANV-STANCE]`, read by `tools/live.py` and `tools/stances.py`
    fn name(&self) -> &'static str {
        match self {
            Act::Strike(_) => "strike",
            Act::Defend(_) => "defend",
            Act::Fall => "fall",
            Act::Advance => "advance",
            Act::Join(_) => "join",
            Act::Hold => "hold",
        }
    }
    /// the old stance's mode name, which micro (`army.mode` "retreat": no steps), `[ANV-CHECK]`, `[ANV-CARE]` and the
    /// tools (`stop_gates.py`, `decision_gate.py`) read
    fn mode(&self) -> &'static str {
        match self {
            Act::Strike(_) | Act::Advance => "attack",
            Act::Defend(_) => "intercept",
            Act::Fall => "retreat",
            Act::Join(_) | Act::Hold => "defend",
        }
    }
}

/// Members of ours standing together: each within the longer gun reach of the two of another, so their guns meet one foe
struct Squad {
    members: Vec<i32>,
    /// the kinds in it, with how many of each (the mix `force_of` weighs)
    kinds: Vec<(i32, f32)>,
    at: Vec3,
    /// its slowest member's kind and speed: the squad walks at it, along that kind's ground (`walk_secs`)
    walker: i32,
    speed: f32,
    /// its longest gun reach on the ground
    reach: f32,
    metal: f32,
}

/// One armed unit of theirs we know: seen, on radar, or remembered where it was last seen
struct Foe {
    id: i32,
    def: i32,
    pos: Vec3,
    /// how far it may be from `pos` by now (`Enemy::uncertainty`): 0 for one in sight
    unc: f32,
    speed: f32,
    range: f32,
    metal: f32,
    seen: bool,
}

/// The fight a squad would meet at a place
#[derive(Clone, Copy, Debug, Default)]
struct Fight {
    won: bool,
    ours: Force,
    theirs: Force,
    /// metal each side loses in it, by the square law
    lost: f32,
    killed: f32,
    /// how long it lasts: their health over our dps (0 with nobody there)
    secs: f32,
}

impl Brain {
    /// The army's round (`army_tick`): squads of the members home (`alive`), what each does, and each member's order on
    /// change. Replaces the old stance's one body (`army_loop`, 2026-12-17; see the module's comment)
    pub(crate) fn stance(&mut self, g: &mut Game, alive: Vec<i32>) {
        let f = g.frame;
        let squads = self.squads(&alive);
        let foes = self.foes(f);
        let their_bp = self.their_bp();
        let held = self.held_ground();
        // what a strike can take: their buildings, and their builders that carry no gun, each at what killing it takes
        // from them (`kill_worth`) and the health our guns must take off it
        let targets: Vec<(i32, Vec3, f32, f32)> = self
            .world
            .enemies
            .values()
            .filter_map(|e| {
                let d = self.def(e.def)?;
                (!d.mobile || (d.builder && !d.is_armed())).then(|| (e.id, e.pos, self.kill_worth(g, d, e.pos, their_bp), if e.hp > 0.0 { e.hp } else { d.health }))
            })
            .collect();
        // their armed units seen on our ground: a raid at home. Tried also on guns that outreach ours shooting from
        // outside it, with our units counted in what they destroy (od77): squads went at Catapults, but the units
        // counted made a cheap Gator worth a 59-unit walk (sim seed_od77_1: 53 defends on Gators, gain up to 310,541),
        // and the trade fell (0.583 against 0.695 on Comet Catcher, 4 seeds)
        let raiders: Vec<usize> = (0..foes.len()).filter(|&i| foes[i].seen && held(foes[i].pos)).collect();
        // Two answers to the Catapults that shell us from outside our ground (7 killed 80,498 of 170,829 metal lost in sim
        // gate od78) were tried and taken out, against od78 on 8 seeds each:
        // - their armed units known off our ground as strike targets, valued by the fight alone (od80): groups hunted
        //   Gators, Raids and Goliaths but never a Catapult, which stood where no fight was won; trade 0.652 against
        //   0.768 on Comet Catcher, 0.476 with 0 won against 0.480 with 2 on Canis River;
        // - the walk in under guns that outreach ours counted in `fight_at` (od81): falls rose from 341 to 512 but did
        //   not leave their reach, Catapult kills of ours rose from 102 to 146; trade 0.520 against 0.768 and 0.422
        //   against 0.480
        // our buildings, for what a raider takes before a squad meets it
        let ours_b: Vec<(Vec3, f32, i32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).filter(|d| !d.mobile).map(|d| (o.pos, self.building_worth(d, &o.pos), d.id)))
            .collect();
        // where cover stands: our armed buildings and commander, where a squad that lost its fight steps back to
        let cover: Vec<Vec3> = self
            .world
            .own
            .values()
            .filter(|o| o.done && self.def(o.def).is_some_and(|d| d.is_armed() && (!d.mobile || d.builder)))
            .map(|o| o.pos)
            .collect();
        let strength: Vec<f32> = squads.iter().map(|s| self.fight_at(s, s.at, &foes, 0.0, 0.0).ours.strength()).collect();
        // the strongest first: the others join it, never it them
        let mut order: Vec<usize> = (0..squads.len()).collect();
        order.sort_by(|&a, &b| strength[b].total_cmp(&strength[a]).then(squads[a].members[0].cmp(&squads[b].members[0])));
        // The pressure: the whole army weighed as one body, walked toward their nearest building known (their start while
        // none is) as far as the body's fight there is won on its arrival (`frontier`), with what it destroys there per
        // second of the walk and the fight. A squad whose own best strike is worth less than its share of that (its metal
        // over the body's) joins the strongest, which steps forward as far as its own fight is won; as squads join, that
        // fight grows and the step lengthens, so the pressure rises with the lead and is taken when the whole army
        // outweighs what they can bring. Without it every squad struck apart: 4-8 times their army from 15:00 on while the
        // biggest squad stood 15-45% of the way to their base, 64 members defending at home and 24, 17, 10 and 9 striking
        // four different targets, and the lead was gone by 24:00 (sim fresh_od98_0 f=27000-43200; owner, 2026-12-18:
        // "introduce a concept of stepping up the pressure" / "at the right time")
        let push = order.first().and_then(|&top| {
            let mut kinds: Vec<(i32, f32)> = Vec::new();
            for sq in &squads {
                for &(k, n) in &sq.kinds {
                    match kinds.iter_mut().find(|x| x.0 == k) {
                        Some(x) => x.1 += n,
                        None => kinds.push((k, n)),
                    }
                }
            }
            let slow = squads.iter().min_by(|a, b| a.speed.total_cmp(&b.speed).then(a.members[0].cmp(&b.members[0])))?;
            let body = Squad {
                members: Vec::new(),
                kinds,
                at: squads[top].at,
                walker: slow.walker,
                speed: slow.speed,
                reach: squads.iter().map(|q| q.reach).fold(0.0, f32::max),
                metal: squads.iter().map(|q| q.metal).sum(),
            };
            let goal = targets.iter().map(|t| t.1).min_by(|a, b| a.d2(&body.at).total_cmp(&b.d2(&body.at))).unwrap_or(self.enemy_home);
            let far = self.frontier(&body, goal, &foes);
            let (worth, hp) = targets.iter().filter(|t| t.1.d2(&far) <= body.reach).fold((0.0, 0.0), |a, t| (a.0 + t.2, a.1 + t.3));
            // the body fights when its last squad is there: the walk is the longest of every squad's own walk to the place,
            // and the fight is weighed then. Timed by the strongest squad's walk alone, a body of 5 near their base and lone
            // units 70 s away read as one army there in 75 s; it pressed from 5:06 and lost 6 of 20 games against od98's 2
            // (sim fresh_od99_1 f=9187-13387, `press body=285/75s`, joins of 42-71 s)
            let mut walk = 0.0f32;
            for q in &squads {
                let qd = self.def(q.walker)?;
                walk = walk.max(self.walk_secs(qd, q.at, far, q.reach, q.speed));
            }
            if !walk.is_finite() {
                return None;
            }
            let fi = self.fight_at(&body, far, &foes, hp, walk);
            let gain = worth + fi.killed - fi.lost;
            (fi.won && gain > 0.0).then(|| (gain / (walk + fi.secs).max(f32::EPSILON), gain, body.metal, walk, goal))
        });
        let mut acts: Vec<(usize, Act, Vec3, String)> = Vec::new();
        for &i in &order {
            let s = &squads[i];
            let Some(wd) = self.def(s.walker) else { continue };
            let here = self.fight_at(s, s.at, &foes, 0.0, 0.0);
            if !here.won {
                // lost where it stands: to the nearest cover, a stronger squad or our armed buildings, else home
                let to = order
                    .iter()
                    .filter(|&&j| j != i && strength[j] > strength[i])
                    .map(|&j| squads[j].at)
                    .chain(cover.iter().copied())
                    .min_by(|a, b| a.d2(&s.at).total_cmp(&b.d2(&s.at)))
                    .unwrap_or(self.home);
                let why = format!("ours={:.0} theirs={:.0}", here.ours.strength(), here.theirs.strength());
                acts.push((i, Act::Fall, to, why));
                continue;
            }
            // each strike and each raid met, valued per second of the walk there along the ground and of the fight:
            // what it takes from them and the foes killed there, less what we lose. Searched best bound first: a walk is
            // never shorter than the line, so the line's time bounds the rate, and the ground is asked only while a
            // bound still beats the best found ("search, don't sweep")
            // each candidate: (rate bound, act, place, gain, fight, health to take there, gain less the fight's own part)
            let mut cands: Vec<(f32, Act, Vec3, f32, Fight, f32, f32)> = Vec::new();
            for &(id, p, worth, hp) in &targets {
                // along: the line's time only bounds the rate for the best-first search below; the walk is then
                // asked along the ground (`walk_secs`). The fight is weighed at the line's arrival here, at the walk's below
                let line = (s.at.d2(&p) - s.reach).max(0.0) / s.speed.max(f32::EPSILON);
                let fi = self.fight_at(s, p, &foes, hp, line);
                if fi.won {
                    let gain = worth + fi.killed - fi.lost;
                    if gain > 0.0 {
                        cands.push((gain / (line + fi.secs).max(f32::EPSILON), Act::Strike(id), p, gain, fi, hp, worth));
                    }
                }
            }
            for &r in &raiders {
                let fo = &foes[r];
                // a raider no slower than the squad is never met: it walks off as the squad comes and raids on out of its
                // reach, so the walk saves nothing (sim fresh_od102_4, 31:43-32:55: 12-18 units sent 35-42 s after one
                // Instigator, `defend #2639 gain=64133`, our army 4.5 times theirs and the game lost). What answers it is
                // what can catch it or stands where it raids
                if fo.speed >= s.speed {
                    continue;
                }
                // along: the line's time only bounds the rate for the best-first search below; the walk is then
                // asked along the ground (`walk_secs`). The fight is weighed at the line's arrival here, at the walk's below
                let line = (s.at.d2(&fo.pos) - s.reach).max(0.0) / s.speed.max(f32::EPSILON);
                let fi = self.fight_at(s, fo.pos, &foes, 0.0, line);
                if fi.won {
                    // what meeting it saves: what it would destroy of ours over the horizon, less what it destroys before
                    // the squad gets there - each at its kill rate (its dps on our nearest building, at that one's metal per
                    // health) and no more than stands in its walk. Counted as all it could walk to before the squad came, a
                    // squad farther off valued the same raider higher (sim smoke_od70 f=24457: rate 660 from 47 s away, 138
                    // from 23 s)
                    let rate_m = ours_b
                        .iter()
                        .min_by(|a, b| a.0.d2(&fo.pos).total_cmp(&b.0.d2(&fo.pos)))
                        .and_then(|b| self.def(fo.def).zip(self.def(b.2)).map(|(a, t)| self.defs.dps_n(a, t, 1.0).max(0.0) * b.1 / t.health.max(f32::EPSILON)))
                        .unwrap_or(0.0);
                    let within = |secs: f32| -> f32 {
                        let w: f32 = ours_b.iter().filter(|b| b.0.d2(&fo.pos) <= fo.range + fo.speed * secs).map(|b| b.1).sum();
                        w.min(rate_m * secs)
                    };
                    let base = within(self.h) - within(line);
                    let gain = base + fi.killed - fi.lost;
                    if gain > 0.0 {
                        cands.push((gain / (line + fi.secs).max(f32::EPSILON), Act::Defend(fo.id), fo.pos, gain, fi, 0.0, base));
                    }
                }
            }
            cands.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mut best: Option<(f32, Act, Vec3, String)> = None;
            for (bound, act, p, _, _, hp, base) in cands {
                if best.as_ref().is_some_and(|b| b.0 >= bound) {
                    break;
                }
                let walk = self.walk_secs(wd, s.at, p, s.reach, s.speed);
                if !walk.is_finite() {
                    continue;
                }
                // the fight met on arrival along the ground: a longer walk gives more of theirs time to come. Only a
                // walk at least the line's, so it can only lose what the bound promised, never gain
                let fi = self.fight_at(s, p, &foes, hp, walk);
                let gain = base + fi.killed - fi.lost;
                if !fi.won || gain <= 0.0 {
                    continue;
                }
                let rate = gain / (walk + fi.secs).max(f32::EPSILON);
                if best.as_ref().is_none_or(|b| rate > b.0) {
                    let why = format!(
                        "rate={rate:.1} gain={gain:.0} walk={walk:.0}s fight={:.0}s ours={:.0} theirs={:.0} lost={:.0} killed={:.0}",
                        fi.secs,
                        fi.ours.strength(),
                        fi.theirs.strength(),
                        fi.lost,
                        fi.killed
                    );
                    best = Some((rate, act, p, why));
                }
            }
            // the push worth more to this squad than its own best strike: the strongest steps toward their base as far as
            // its own fight is won, the others join it (above)
            if let Some(&(rate, gain, metal, walk, goal)) = push.as_ref() {
                let share = rate * s.metal / metal.max(f32::EPSILON);
                if best.as_ref().is_none_or(|b| share > b.0) {
                    let why = format!("press rate={share:.1} body={gain:.0}/{walk:.0}s");
                    if Some(&i) == order.first() {
                        let far = self.frontier(s, goal, &foes);
                        if far.d2(&s.at) > s.reach {
                            acts.push((i, Act::Advance, far, why));
                        } else {
                            acts.push((i, Act::Hold, s.at, why));
                        }
                    } else {
                        let top = order[0];
                        acts.push((i, Act::Join(squads[top].members[0]), squads[top].at, why));
                    }
                    continue;
                }
            }
            if let Some((_, act, p, why)) = best {
                acts.push((i, act, p, why));
                continue;
            }
            // nothing worth a strike, and a stronger squad of ours stands: join it, as a player gathers the new units on
            // the body and walks forward with it, never one at a time. Each squad advancing alone fed single units at
            // their base, and a lone unit re-grouped each round took a new goal each round (sim canis_od72_1 #6586,
            // f=45547-47347: fall, join, advance, 13 orders in 1,590 frames)
            if let Some(&j) = order.iter().find(|&&j| j != i && strength[j] > strength[i]) {
                acts.push((i, Act::Join(squads[j].members[0]), squads[j].at, String::new()));
                continue;
            }
            // the strongest: forward toward their nearest building known, or their start while none is, as far as the
            // fights seen on the way are won - the farthest such point found by halving the way
            let goal = targets
                .iter()
                .map(|t| t.1)
                .min_by(|a, b| a.d2(&s.at).total_cmp(&b.d2(&s.at)))
                .unwrap_or(self.enemy_home);
            let far = self.frontier(s, goal, &foes);
            // a forward step shorter than its own reach is none: the fight ahead is lost, so it holds where it is won
            if far.d2(&s.at) > s.reach {
                acts.push((i, Act::Advance, far, format!("goal=({:.0},{:.0})", goal.x, goal.z)));
            } else {
                acts.push((i, Act::Hold, s.at, format!("ahead=({:.0},{:.0})", goal.x, goal.z)));
            }
        }
        // the members' orders, each on change only
        let spacing = self.defs.spacing.sqrt();
        let (w, h) = g.map_size();
        let mut sent = 0;
        let mut lines = Vec::new();
        for (i, act, place, why) in &acts {
            let s = &squads[*i];
            let dir = {
                let to = if place.d2(&s.at) > spacing { place.sub(&s.at) } else { self.enemy_home.sub(place) };
                let l = to.len2().max(f32::EPSILON);
                to.scale(1.0 / l)
            };
            let side = Vec3::new(-dir.z, 0.0, dir.x);
            // a block, as wide as deep, one spacing apart, so that one shell hits one of them (`group_spacing`)
            let cols = (s.members.len() as f32).sqrt().ceil().max(1.0) as usize;
            for (k, &u) in s.members.iter().enumerate() {
                let (row, col) = ((k / cols) as f32, (k % cols) as f32);
                let off = side.scale((col - (cols as f32 - 1.0) / 2.0) * spacing).sub(&dir.scale(row * spacing));
                let p = place.add(&off);
                let p = Vec3::new(p.x.clamp(0.0, w), p.y, p.z.clamp(0.0, h));
                sent += usize::from(self.stance_order(g, u, p, *place, dir.scale(spacing)));
            }
            let key = s.members[0];
            let changed = self.army.stance_last.get(&key) != Some(act);
            if changed {
                lines.push(format!(
                    "[ANV-STANCE] f={f} squad=#{key} n={} at=({:.0},{:.0}) {} to=({:.0},{:.0}){} {why}",
                    s.members.len(),
                    s.at.x,
                    s.at.z,
                    act.name(),
                    place.x,
                    place.z,
                    match act {
                        Act::Strike(t) | Act::Defend(t) | Act::Join(t) => format!(" #{t}"),
                        _ => String::new(),
                    }
                ));
                // a fight sent says who went, so its forecast is closed with what they lost (`tools/fight_close.py`)
                if matches!(act, Act::Strike(_) | Act::Defend(_)) {
                    let ids: Vec<String> = s.members.iter().map(|m| m.to_string()).collect();
                    lines.push(format!("[ANV-SENT] f={f} squad=#{key} members={}", ids.join(",")));
                }
            }
        }
        self.army.stance_last = acts.iter().map(|(i, a, _, _)| (squads[*i].members[0], *a)).collect();
        for l in lines {
            g.log(&l);
        }
        // the round's line, for the tools that read one decision of the army (`stop_gates.py` redecide, `decision_gate`):
        // the strongest squad's
        if let Some((i, act, place, _)) = acts.iter().find(|a| Some(&a.0) == order.first()) {
            let mode = act.mode();
            let kept = self.army.mode == mode && self.army.target.is_some_and(|t| t.d2(place) <= squads[*i].reach);
            self.army.mode = mode;
            self.army.target = Some(*place);
            let ours: f32 = strength.iter().map(|s| s * s).sum::<f32>().sqrt();
            g.log(&format!(
                "[ANV-ARMY] f={f} {mode}{} ({:.0},{:.0}) n={} spacing={spacing:.0} ours={ours:.0} enemy={:.0} squads={} sent={sent} {}",
                if kept { " kept" } else { "" },
                place.x,
                place.z,
                alive.len(),
                self.enemy_force().strength(),
                squads.len(),
                self.prior_note.borrow()
            ));
        } else {
            self.army.mode = "";
            self.army.target = None;
        }
        let members = &self.army.members;
        self.army.stance.retain(|u, _| members.contains(u));
    }

    /// One member's order to its place `p`, only on change (returns whether one was sent). One whose last order was dealt
    /// from the same squad place `goal` (within its gun reach) and still carries it is left alone; one there with no order patrols out by
    /// `out` and back, which never ends, so it stands and fights there with no new order; one whose walk ended short of
    /// the place fights on to it; one that ended where it was told from, with the place the same, finds no way and
    /// patrols where it stands. Asked again each round, the 3v3's fighters stood 52 from the body's place and were told
    /// to fight on to it every 4-15 frames (`army.rs` `army_rest`, 142 `[ANV-CHURN]` lines)
    pub(crate) fn stance_order(&mut self, g: &mut Game, u: i32, p: Vec3, goal: Vec3, out: Vec3) -> bool {
        if self.commander(u) != "army" {
            return false;
        }
        let Some((at, reach, step)) = self.world.own.get(&u).and_then(|o| {
            self.def(o.def).map(|d| (o.pos, d.range_ground.max(d.radius), d.speed * (2 * super::SLOW) as f32 / super::FPS))
        }) else {
            return false;
        };
        let busy = g.unit_order_count(u) > 0 || g.order_on_way(u);
        let last = self.army.stance.get(&u).copied();
        // the same order: the squad's place unchanged (within gun reach), whatever slot the member was dealt in it
        let same = last.is_some_and(|l| l.goal.d2(&goal) <= reach);
        if same && busy {
            return false;
        }
        let there = at.d2(&p) <= reach;
        let how = if there {
            How::Patrol
        } else if same && last.is_some_and(|l| l.from.d2(&at) <= step) {
            // told there before, and still where it was told from: no way there it can walk
            How::Patrol
        } else {
            // walking on, or walking to a new place: a fight order, which stops to shoot what it meets on the way. A
            // plain move to the same goal walked members past what they met, every repeat order took it once the
            // goal (not the slot) said the order was the same, and the trade fell (sim od76 against od78, which
            // fights: 0.559 against 0.768 on Comet Catcher, 0.404 against 0.480 on Canis River, 8 seeds each)
            How::Fight
        };
        if !self.chain(g, u, "army") {
            return false;
        }
        let (w, h) = g.map_size();
        match how {
            How::Patrol => {
                let q = at.add(&out);
                g.patrol_to(u, Vec3::new(q.x.clamp(0.0, w), q.y, q.z.clamp(0.0, h)), 0);
            }
            How::Fight => {
                g.fight_to(u, p, 0);
            }
        }
        self.army.stance.insert(u, Told { place: p, goal, from: at, how });
        true
    }

    /// The members home, grouped: one within the longer gun reach of the two of another is in its group
    fn squads(&self, alive: &[i32]) -> Vec<Squad> {
        let ev = self.defs.e_per_m;
        let units: Vec<(i32, Vec3, &crate::defs::Def)> = alive
            .iter()
            .filter_map(|&u| self.world.own.get(&u).and_then(|o| self.def(o.def).map(|d| (u, o.pos, d))))
            .collect();
        let mut group: Vec<usize> = (0..units.len()).collect();
        /// the group a unit is in: its root in the joined groups, the path halved on the way (union-find)
        fn root(g: &mut [usize], mut i: usize) -> usize {
            while g[i] != i {
                g[i] = g[g[i]];
                i = g[i];
            }
            i
        }
        for a in 0..units.len() {
            for b in a + 1..units.len() {
                let link = units[a].2.range_ground.max(units[b].2.range_ground);
                if units[a].1.d2(&units[b].1) <= link {
                    let (ra, rb) = (root(&mut group, a), root(&mut group, b));
                    if ra != rb {
                        group[ra.max(rb)] = ra.min(rb);
                    }
                }
            }
        }
        let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in 0..units.len() {
            let r = root(&mut group, i);
            by.entry(r).or_default().push(i);
        }
        by.into_values()
            .map(|ix| {
                let mut kinds: Vec<(i32, f32)> = Vec::new();
                for &i in &ix {
                    match kinds.iter_mut().find(|k| k.0 == units[i].2.id) {
                        Some(k) => k.1 += 1.0,
                        None => kinds.push((units[i].2.id, 1.0)),
                    }
                }
                let n = ix.len() as f32;
                let at = ix.iter().fold(Vec3::default(), |a, &i| a.add(&units[i].1)).scale(1.0 / n);
                let slow = ix
                    .iter()
                    .min_by(|&&a, &&b| units[a].2.speed.total_cmp(&units[b].2.speed).then(units[a].0.cmp(&units[b].0)))
                    .copied()
                    .unwrap_or(ix[0]);
                let mut members: Vec<i32> = ix.iter().map(|&i| units[i].0).collect();
                members.sort();
                Squad {
                    members,
                    kinds,
                    at,
                    walker: units[slow].2.id,
                    speed: units[slow].2.speed,
                    reach: ix.iter().map(|&i| units[i].2.range_ground).fold(0.0, f32::max),
                    metal: ix.iter().map(|&i| units[i].2.value(ev)).sum(),
                }
            })
            .collect()
    }

    /// Their armed units we know of: in sight, on radar, or remembered, each with how far it may be from where it was
    /// seen. Not the estimate of what we have not seen: a player finds that by walking into it, with the option to step
    /// back (the old stance placed it at every target and never attacked: 3v3 `att=-`)
    fn foes(&self, frame: i32) -> Vec<Foe> {
        let ev = self.defs.e_per_m;
        self.world
            .enemies
            .values()
            .filter_map(|e| {
                let d = self.def(e.def).filter(|d| d.is_armed())?;
                Some(Foe {
                    id: e.id,
                    def: d.id,
                    pos: e.pos,
                    unc: if e.los { 0.0 } else { e.uncertainty(&self.defs, frame, d.speed) },
                    speed: d.speed,
                    range: d.range_ground.max(d.weapons.iter().map(|w| w.range).fold(0.0, f32::max)),
                    metal: d.value(ev),
                    seen: e.los || e.radar,
                })
            })
            .collect()
    }

    /// The fight squad `s` meets at `p`, staying to take `hp` more health off a target there: their armed units that can
    /// bring fire on `p` while it lasts, each by the share of where it may be that reaches (`disc_within`), our kinds
    /// against theirs (`force_of`) by the square law. Weighed twice: first those in reach when the squad gets there, `t`
    /// seconds from now, for how long the fight lasts; then those that walk into reach by its end. A foe in sight walks
    /// toward the place while the squad does: weighed at the fight's start only, one Stumpy at a time was sent on 30-80 s
    /// walks to meet one Brute (`defend ... walk=79s ours=395 theirs=227`), seven squads of 13 members while their army
    /// stood at 2,663, and the Brutes near it killed them one by one (sim fresh_od97_4 f=16597-22680: 9 Stumpies, 4 Blitzes,
    /// a Pincer; over 20 seeds Stumpies, Blitzes and Pincers killed 0.33 of their metal lost to Brutes and Levelers by
    /// 20:00, the same gun and health as a Brute)
    fn fight_at(&self, s: &Squad, p: Vec3, foes: &[Foe], hp: f32, t: f32) -> Fight {
        let mut secs = 0.0f32;
        let mut fight = Fight::default();
        for _ in 0..2 {
            let mut theirs: Vec<(i32, f32)> = Vec::new();
            let mut metal = 0.0;
            for fo in foes {
                let w = super::army::disc_within(fo.pos.d2(&p), fo.unc, fo.range + fo.speed * (t + secs));
                if w > 0.0 {
                    metal += w * fo.metal;
                    match theirs.iter_mut().find(|k| k.0 == fo.def) {
                        Some(k) => k.1 += w,
                        None => theirs.push((fo.def, w)),
                    }
                }
            }
            let ours = self.force_of(&s.kinds, &theirs);
            let th = self.force_of(&theirs, &s.kinds);
            let (so, st) = (ours.strength(), th.strength());
            // nobody of theirs there: no fight, so nothing lost (counted lost, every squad fell back from empty ground,
            // sim smoke_od70 0:33-1:36 `fall ... ours=0 theirs=0`)
            let won = st <= 0.0 || so > st;
            // the square law: the winner loses 1 - sqrt(1 - (loser/winner)^2) of itself, the loser all
            let part = |a: f32, b: f32| if a <= 0.0 { 0.0 } else { 1.0 - (1.0 - (b / a).min(1.0).powi(2)).max(0.0).sqrt() };
            let (lost, killed) = if won { (part(so, st) * s.metal, metal) } else { (s.metal, part(st, so) * metal) };
            secs = (th.hp + hp) / ours.dps.max(f32::EPSILON);
            fight = Fight { won, ours, theirs: th, lost, killed, secs: if th.hp + hp > 0.0 { secs } else { 0.0 } };
            if theirs.is_empty() {
                break;
            }
        }
        fight
    }

    /// The farthest point on the way from squad `s` to `goal` where the fight it meets is won, found by halving the way
    /// down to the squad's own reach ("search, don't sweep"); each point's fight weighed on the squad's arrival there
    /// (`fight_at`, od98: foes walk in while the squad does): the ground's walk to the goal, once (`walk_secs`), and a
    /// point on the way its part of it. Each point walked on its own, a point of the line on a cliff or in water read as
    /// no way and the fight there as lost, the frontier stopped short of the first such spot however the way went round
    /// it, and each point made the ground's field anew: 0.519 metal killed for lost and 1-6 against 0.825 and 6-2 (sim
    /// fresh_od101 against fresh_od100, 20 seeds; `walk_way` 741 a minute over its rate). A goal it has no way to is
    /// no frontier: the squad stays
    fn frontier(&self, s: &Squad, goal: Vec3, foes: &[Foe]) -> Vec3 {
        let Some(wd) = self.def(s.walker) else {
            return s.at;
        };
        let whole = self.walk_secs(wd, s.at, goal, 0.0, s.speed);
        if !whole.is_finite() {
            return s.at;
        }
        let len = s.at.d2(&goal).max(f32::EPSILON);
        // along: the ground's walk to the goal (`whole`), a part of it to a point on its way, less the squad's reach
        let at = |p: Vec3| (whole * s.at.d2(&p) / len - s.reach / s.speed.max(f32::EPSILON)).max(0.0);
        if self.fight_at(s, goal, foes, 0.0, at(goal)).won {
            return goal;
        }
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        while (hi - lo) * len > s.reach.max(1.0) {
            let mid = (lo + hi) / 2.0;
            let p = s.at.lerp(&goal, mid);
            if self.fight_at(s, p, foes, 0.0, at(p)).won {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        s.at.lerp(&goal, lo)
    }
}
