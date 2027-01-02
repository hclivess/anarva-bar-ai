//! The engine side: one AI per skirmish AI id, and the dispatch of the engine's events to the brain.
use crate::det::HashMap;
use std::cell::RefCell;
use std::os::raw::{c_int, c_void};

use crate::brain::{Brain, NEWS_ARMY, NEWS_ECON, NEWS_FIGHT, NEWS_WORLD};
use crate::ffi::callback::SSkirmishAICallback;
use crate::ffi::events::*;
use crate::game::Game;

/// One of our AIs as the engine's thread knows it: its seat, where its game and brain live and think (`seat`)
struct Ai {
    seat: crate::seat::Seat,
    team: c_int,
    cb: &'static SSkirmishAICallback,
}

thread_local! {
    /// The engine calls an AI from its simulation thread only, so per-thread state is the whole state.
    static AIS: RefCell<HashMap<c_int, Ai>> = RefCell::new(HashMap::default());
    /// The events told since each AI's last update, handled with its next one: between updates the engine is in the middle of
    /// a frame. Apart from `AIS`: an order given in an update can bring its events while that AI is being served
    static HELD: RefCell<HashMap<c_int, Vec<crate::seat::Event>>> = RefCell::new(HashMap::default());
}

crate::books! {
    /// The starts our AIs have sent this game: (ally team, x, z). The engine inits the AIs of a game one after another
    /// in this process, and each sees its allies' starts as a player sees their markers in the start box; emptied when
    /// the game's last AI is released (the library outlives one game in the owner's BAR)
    static SENT: std::cell::RefCell<Vec<(c_int, f32, f32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub unsafe fn init(id: c_int, cb: *const SSkirmishAICallback) -> c_int {
    let Some(cb) = cb.as_ref() else { return -1 };
    let team = cb.Game_getMyTeam.map_or(0, |f| f(id));
    let seat = crate::seat::Seat::new(format!("anarva {team}"), move || {
        crate::seat::engine_table(cb);
        // the decision tape (tape.rs), when the harness asks for it: the AI is given the recording table
        let cb = crate::tape::start_record(id, team, cb).unwrap_or(cb);
        let (mut g, mut b) = start(id, cb);
        log_breaches(&g, &b, "init");
        move |(topic, n)| handle(id, &mut g, &mut b, topic, &n)
    });
    let Ok(mut seat) = seat else { return -1 };
    seat.finish(&mut |l| write(id, cb, l));
    AIS.with(|m| m.borrow_mut().insert(id, Ai { seat, team, cb }));
    0
}

/// A line of AI `id` to the engine's log, on the engine's thread
fn write(id: c_int, cb: &SSkirmishAICallback, line: &str) {
    if let (Some(f), Ok(s)) = (cb.Log_log, std::ffi::CString::new(line.replace('\0', " "))) {
        // SAFETY: the engine's own function, on its own thread, with a string that lives through the call
        unsafe { f(id, s.as_ptr()) };
    }
}

/// The AI's start: the brain, the start position chosen and sent (live and in the offline replay alike)
pub fn start(id: c_int, cb: &'static SSkirmishAICallback) -> (Game, Brain) {
    // the start is the game's first event (`cause`): its setup is the world read, its choice of a start a decision
    let _cause = crate::cause::Bound::new(Some(crate::cause::Cause { topic: EVENT_INIT, unit: -1, frame: -1 }));
    let t0 = std::time::Instant::now();
    let reader = crate::cause::Reader::new();
    let mut g = Game::new(id, cb);
    let t1 = std::time::Instant::now();
    let mut b = Brain::new(&mut g);
    g.start_close();
    g.log_team = b.setup.team_ally.iter().any(|(&t, &a)| t != g.team && Some(&a) == b.setup.team_ally.get(&g.team));
    let t2 = std::time::Instant::now();
    // the starts our allies sent before us (x, z pairs), taped so the replay sees them as the game did
    let ally = g.ally;
    let seen = crate::tape::shared(id, &format!("Anv_allyStarts {ally}"), || {
        SENT.with(|s| {
            s.borrow()
                .iter()
                .filter(|e| e.0 == ally)
                .flat_map(|e| [e.1 as f64, e.2 as f64])
                .collect()
        })
    });
    b.ally_starts = seen
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| crate::game::Vec3::new(c[0] as f32, g.elevation(c[0] as f32, c[1] as f32), c[1] as f32))
        .collect();
    drop(reader);
    let _decider = crate::cause::Decider::new();
    let p = b.choose_start(&mut g);
    let r = g.send_start(p);
    SENT.with(|s| s.borrow_mut().push((ally, p.x, p.z)));
    b.start_sent = Some(p);
    g.log(&format!("[ANV-START] sent ({:.0},{:.0}) r={r}", p.x, p.z));
    // the start's own cost: the game's facts read, the brain built, the start chosen (the in-memory game's 8 s before
    // frame 0, 2026-12-07)
    g.log(&format!(
        "[ANV-TIME] start ms: game={:.0} brain={:.0} start={:.0}",
        (t1 - t0).as_secs_f64() * 1e3,
        (t2 - t1).as_secs_f64() * 1e3,
        t2.elapsed().as_secs_f64() * 1e3
    ));
    (g, b)
}

pub unsafe fn release(id: c_int) -> c_int {
    HELD.with(|h| h.borrow_mut().remove(&id));
    let Some(Ai { mut seat, cb, .. }) = AIS.with(|m| m.borrow_mut().remove(&id)) else { return 0 };
    let last = AIS.with(|m| m.borrow().is_empty());
    // on its seat: its tape is there, and the side's books are the seats'
    seat.update(0, vec![(RELEASED, vec![last as u8 as f64])], &mut |l| write(id, cb, l));
    seat.leave(&mut |l| write(id, cb, l));
    0
}

/// The engine's event as numbers (what the brain reads of it): the tape keeps it so, and the replay gives it back so
pub unsafe fn numbers(topic: c_int, data: *const c_void) -> Option<Vec<f64>> {
    Some(match topic {
        EVENT_UPDATE => vec![(*(data as *const SUpdateEvent)).frame as f64],
        EVENT_UNIT_CREATED => {
            let e = &*(data as *const SUnitCreatedEvent);
            vec![e.unit as f64, e.builder as f64]
        }
        EVENT_UNIT_FINISHED => vec![(*(data as *const SUnitFinishedEvent)).unit as f64],
        EVENT_UNIT_IDLE => vec![(*(data as *const SUnitIdleEvent)).unit as f64],
        EVENT_UNIT_DAMAGED => {
            let e = &*(data as *const SUnitDamagedEvent);
            let mut v = vec![
                e.unit as f64,
                e.attacker as f64,
                e.damage as f64,
                e.weaponDefId as f64,
            ];
            // the direction it was fired from, sent seen or not (`CEngineOutHandler::UnitDamaged`, `attackeeDir`): a player
            // sees the shot's trail. Dropped, a commander shot from out of sight read no foe and stood until dead
            if !e.dir_posF3.is_null() {
                v.extend((0..3).map(|k| *e.dir_posF3.add(k) as f64));
            }
            v
        }
        EVENT_UNIT_DESTROYED => {
            // and what killed it: a plane shot down dies of its crash, named by this alone (`world::killer_of`)
            let e = &*(data as *const SUnitDestroyedEvent);
            vec![e.unit as f64, e.attacker as f64, e.weaponDefID as f64]
        }
        // both carry (unit, old team, new team)
        EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED => {
            let e = &*(data as *const SUnitGivenEvent);
            vec![e.unitId as f64, e.newTeamId as f64]
        }
        EVENT_ENEMY_DESTROYED => vec![(*(data as *const SEnemyDestroyedEvent)).enemy as f64],
        EVENT_ENEMY_DAMAGED => {
            let e = &*(data as *const SEnemyDamagedEvent);
            vec![
                e.enemy as f64,
                e.attacker as f64,
                e.damage as f64,
                e.weaponDefId as f64,
            ]
        }
        // the unit that fired (a salvo under an attack order: `Game::weapon_fired`); taped before 2026-12-05 with no
        // number, a line the replay passes over
        // the enemy that came into or left our sight or radar, or was made where we see: the engine's enemy lists change
        // only at these, a death and a deletion; taped from 2026-12-05 so a replay can judge keeping the lists between them
        // (gate16 17:00: `getEnemyUnits@w.refresh` 59 of 120, `getEnemyUnitsInRadarAndLos` 60 of 120 the answer they had)
        EVENT_ENEMY_ENTER_LOS => vec![(*(data as *const SEnemyEnterLOSEvent)).enemy as f64],
        EVENT_ENEMY_LEAVE_LOS => vec![(*(data as *const SEnemyLeaveLOSEvent)).enemy as f64],
        EVENT_ENEMY_ENTER_RADAR => vec![(*(data as *const SEnemyEnterRadarEvent)).enemy as f64],
        EVENT_ENEMY_LEAVE_RADAR => vec![(*(data as *const SEnemyLeaveRadarEvent)).enemy as f64],
        EVENT_ENEMY_CREATED => vec![(*(data as *const SEnemyCreatedEvent)).enemy as f64],
        EVENT_ENEMY_FINISHED => vec![(*(data as *const SEnemyFinishedEvent)).enemy as f64],
        EVENT_WEAPON_FIRED => vec![(*(data as *const SWeaponFiredEvent)).unitId as f64],
        // a unit's order done: its queue changed (`Game::forget_orders`), and which kind of order it was
        // (`Game::own_order_done`); taped before 2026-12-13 with the unit alone
        // a chat line said to us (`remarks::to_us`): who said it, then its bytes. Any other line is none of our business, and isn't kept on
        // the tape either
        EVENT_MESSAGE => {
            let e = &*(data as *const SMessageEvent);
            let said = if e.message.is_null() { String::new() } else { std::ffi::CStr::from_ptr(e.message).to_string_lossy().into_owned() };
            crate::brain::remarks::to_us(&said)?;
            std::iter::once(e.player as f64).chain(said.bytes().map(f64::from)).collect()
        }
        EVENT_COMMAND_FINISHED => {
            let e = &*(data as *const SCommandFinishedEvent);
            vec![e.unitId as f64, e.commandId as f64, e.commandTopicId as f64]
        }
        _ => return None,
    })
}

/// The topic of our own that tells a seat its AI is released, its number 1 for the game's last of ours: no event of the
/// engine's, whose topics are positive
const RELEASED: c_int = -1;

/// An event from the engine. An update is the seat's to handle, with what was told since the last one; the engine's thread
/// serves it and goes on once it decides (`seat::Seat::update`)
pub unsafe fn event(id: c_int, topic: c_int, data: *const c_void) -> c_int {
    let Some(n) = numbers(topic, data) else {
        return 0;
    };
    let frame = n.first().map_or(0, |f| *f as i32);
    HELD.with(|h| h.borrow_mut().entry(id).or_default().push((topic, n)));
    if topic != EVENT_UPDATE {
        return 0;
    }
    // (taken out while it is served: an order of its can bring an event of another AI)
    let Some(mut ai) = AIS.with(|m| m.borrow_mut().remove(&id)) else {
        return 0;
    };
    let events = HELD.with(|h| h.borrow_mut().remove(&id)).unwrap_or_default();
    ai.seat.update(frame, events, &mut |l| write(id, ai.cb, l));
    // once a game minute, what the seat cost the game
    if frame % (60 * 30) == 0 {
        let c = ai.seat.told();
        let line = format!(
            "[ANV-SEAT] f={frame} waited={:.0} most={} behind={} asks={} late={} lost={} held={:.0} longest={:.0} waits={} spells={} @t{}",
            c.waited * 1e3, c.most, c.behind, c.asks, c.late, c.lost, c.held, c.longest, c.waits,
            c.spells.map(|n| n.to_string()).join("/"), ai.team
        );
        write(id, ai.cb, &line);
    }
    AIS.with(|m| m.borrow_mut().insert(id, ai));
    0
}

/// One event on the AI's seat: taped and handled
fn handle(id: c_int, g: &mut Game, b: &mut Brain, topic: c_int, n: &[f64]) {
    if topic == RELEASED {
        crate::tape::finish(id);
        if n.first() == Some(&1.0) {
            SENT.with(|s| s.borrow_mut().clear());
            crate::brain::team::forget();
        }
        return;
    }
    if topic == EVENT_UPDATE && crate::tape::frame(id, n[0] as i32) {
        // the recording reached its end: the engine's own table from here on
        g.cb = crate::tape::real();
    }
    crate::tape::event(id, topic, n);
    dispatch(g, b, topic, n);
}

/// An event's short name: the part its handling's questions are counted under (`[ANV-ASK-ALL]`) and its cause's name
pub fn topic_name(topic: c_int) -> &'static str {
    match topic {
        EVENT_UPDATE => "update",
        EVENT_UNIT_CREATED => "ev.created",
        EVENT_UNIT_FINISHED => "ev.finished",
        EVENT_UNIT_IDLE => "ev.idle",
        EVENT_UNIT_MOVE_FAILED => "ev.move_failed",
        EVENT_UNIT_DAMAGED => "ev.damaged",
        EVENT_UNIT_DESTROYED => "ev.destroyed",
        EVENT_ENEMY_ENTER_LOS | EVENT_ENEMY_LEAVE_LOS | EVENT_ENEMY_ENTER_RADAR | EVENT_ENEMY_LEAVE_RADAR => "ev.enemy_seen",
        EVENT_ENEMY_DAMAGED | EVENT_ENEMY_DESTROYED | EVENT_ENEMY_CREATED | EVENT_ENEMY_FINISHED => "ev.enemy",
        EVENT_COMMAND_FINISHED => "ev.cmd_done",
        EVENT_MESSAGE => "ev.message",
        EVENT_INIT => "init",
        _ => "ev.other",
    }
}

/// The owner's hard rules broken since the last take (`cause`), one line a gate, counted in `Brain::breaches` (the sim
/// ends on any, `examples/play.rs`; a real game by `tools/stop_gates.py`)
pub fn log_breaches(g: &Game, b: &Brain, within: &str) {
    let all = crate::cause::take_breaches();
    for (gate, tag, k) in [("unbound", "ANV-UNBOUND", 0), ("reader", "ANV-READER", 1), ("decider", "ANV-DECIDER", 2)] {
        let parts: Vec<String> =
            all.iter().filter(|((gt, _, _), _)| *gt == gate).map(|((_, kind, p), n)| format!("{kind}.{p}:{n}")).collect();
        if parts.is_empty() {
            continue;
        }
        let n: u32 = all.iter().filter(|((gt, _, _), _)| *gt == gate).map(|(_, n)| n).sum();
        let mut c = b.breaches.get();
        c[k] += n;
        b.breaches.set(c);
        g.log(&format!("[{tag}] f={} in={within} calls={n} parts={}", g.frame, parts.join(",")));
    }
}

/// One event to the brain (live, and from the tape offline)
pub static TOPICS: [std::sync::atomic::AtomicU64; 32] = [const { std::sync::atomic::AtomicU64::new(0) }; 32];
pub fn dispatch(g: &mut Game, b: &mut Brain, topic: c_int, n: &[f64]) {
    // the questions an event's handling asks are counted under its kind (`[ANV-ASK-ALL]`), an update's untimed rest under
    // "update": counted as "-", 4,764 waypoints a game minute at 19:00 had no source (rs275 replayed)
    let prev = crate::tape::scope_enter(topic_name(topic));
    // which frame its questions are asked in (`cause::Asking`): an update brings its own, `g.frame` is still the last one
    crate::cause::at(if topic == EVENT_UPDATE { n.first().map_or(g.frame, |f| *f as c_int) } else { g.frame });
    // the work this event's handling does is done for it (`cause`): an update's is bound only where the pass answers news
    let _cause = crate::cause::Bound::new(
        (topic != EVENT_UPDATE).then(|| crate::cause::Cause { topic, unit: n.first().copied().unwrap_or(-1.0) as c_int, frame: g.frame }),
    );
    let (q0, ns0) = crate::tape::engine_so_far();
    let t0 = std::time::Instant::now();
    dispatch_in(g, b, topic, n);
    let took = t0.elapsed().as_nanos() as u64;
    if (topic as usize) < b.ev_ns.len() {
        b.ev_ns[topic as usize] += took;
        b.ev_max[topic as usize] = b.ev_max[topic as usize].max(took);
    }
    // one call over a frame's time (33 ms) is named at once with its frame: a freeze is found where it happened
    if took > 33_000_000 {
        g.log(&format!("[ANV-SLOW] f={} topic={topic} ms={:.0} unit={}", g.frame, took as f64 / 1e6, n.first().copied().unwrap_or(-1.0)));
    }
    // the owner's hard rules (`cause`): work done for no event (`[ANV-UNBOUND]`), an engine question outside the one world
    // read (`[ANV-READER]`), an order outside the one decision round (`[ANV-DECIDER]`); each is logged and counted, and
    // the game ends on it
    log_breaches(g, b, topic_name(topic));
    let (q1, ns1) = crate::tape::engine_so_far();
    b.q_n += q1 - q0;
    b.q_ns += ns1 - ns0;
    if (topic as usize) < b.ev_n.len() {
        b.ev_n[topic as usize] += 1;
    }
    crate::tape::scope_leave(prev);
}

fn dispatch_in(g: &mut Game, b: &mut Brain, topic: c_int, n: &[f64]) {
    let i = |k: usize| n.get(k).copied().unwrap_or(-1.0) as c_int;
    if topic == EVENT_UPDATE {
        g.forget_econ();
    }
    // the metal our units make is read again when the units change; a hit, a shot or an idle unit leaves it (the memo's
    // key holds the frame and the units' count): let go at every event, it was asked 57k times a game minute, 99.8% the
    // same (rs266 replayed, 30:00, `Unit_getResourceMake`)
    if matches!(topic, EVENT_UNIT_CREATED | EVENT_UNIT_FINISHED | EVENT_UNIT_DESTROYED | EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED) {
        b.flow_seen.set(b.flow_seen.get().map(|(k, v)| ((i32::MIN, k.1, k.2), v)));
        g.forget_storage();
    }
    // an extractor finished or lost changes what the extractors near it make (they share the spot's metal); a lost unit
    // leaves the kept makes
    if matches!(topic, EVENT_UNIT_FINISHED | EVENT_UNIT_DESTROYED | EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED) {
        let u = i(0);
        let mex = b.world.own.get(&u).and_then(|o| b.def(o.def)).is_none_or(|d| d.is_mex());
        if mex {
            b.make_seen.borrow_mut().clear();
        } else {
            b.make_seen.borrow_mut().remove(&u);
        }
    }
    // what a builder's pick reads of our base (`Brain::base_gen`): a building or builder begun, finished or lost, any loss.
    // A created unit is read by `on_created` (below), lost ones before the handler lets them go
    if matches!(topic, EVENT_UNIT_FINISHED | EVENT_UNIT_DESTROYED | EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED) {
        base_changed(b, i(0), topic == EVENT_UNIT_DESTROYED, false);
    }
    // created: an id read before as no one's (`unit_team`'s -1) is ours now
    if matches!(topic, EVENT_UNIT_CREATED | EVENT_UNIT_DESTROYED | EVENT_ENEMY_DESTROYED | EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED) {
        g.forget_unit(i(0));
    }
    // a hit: the unit hit has less health, the one that hit may have more most health (experience)
    if matches!(topic, EVENT_UNIT_DAMAGED | EVENT_ENEMY_DAMAGED) {
        g.forget_hp(i(0), false);
        if i(1) >= 0 {
            g.forget_hp(i(1), true);
        }
    }
    // a unit's queue changes when we order it (`Game::command`), when an order of it is done or it falls idle: the engine
    // tells both, and only that unit's kept queue goes
    if matches!(topic, EVENT_COMMAND_FINISHED | EVENT_UNIT_IDLE | EVENT_UNIT_DESTROYED | EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED) {
        g.forget_orders(i(0), topic == EVENT_COMMAND_FINISHED);
        if topic == EVENT_COMMAND_FINISHED {
            g.order_done(i(0), i(2));
        }
    }
    // (one given or taken away from us is no longer ours to read)
    if !matches!(topic, EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED) || i(1) == g.team {
        intake(g, b, topic, i(0));
    }
    // every engine event wakes the brain's next pass (`Brain::dirty`): the loop runs on what happened
    if topic != EVENT_UPDATE {
        // the news it is for each branch of the next pass (`Brain::event_news`)
        let cause = crate::cause::now();
        if (topic as usize) < 32 { TOPICS[topic as usize].fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
        b.dirty = true;
        b.event_news[NEWS_WORLD] = cause;
        // what the event can have changed: a builder or lab done or idle moves the economy, a fighter the fight; a unit
        // begun, finished, lost or given moves both; damage and sight the fight
        let maker = b.world.own.get(&i(0)).and_then(|o| b.def(o.def)).is_some_and(|d| d.builder);
        match topic {
            EVENT_UNIT_IDLE | EVENT_COMMAND_FINISHED => {
                if maker {
                    b.econ_dirty = true;
                    b.event_news[NEWS_ECON] = cause;
                } else {
                    b.combat_dirty = true;
                    b.event_news[NEWS_FIGHT] = cause;
                    b.army_dirty = true;
                    b.army_why = topic as i32;
                    b.event_news[NEWS_ARMY] = cause;
                }
            }
            // the army reads our fighters and what is lost: a frame begun is no member and nothing to hold, a building or
            // builder finished joins no army (a raider going for it moves, and is weighed by `army_moved`)
            EVENT_UNIT_CREATED | EVENT_UNIT_FINISHED | EVENT_UNIT_DESTROYED | EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED => {
                b.econ_dirty = true;
                b.event_news[NEWS_ECON] = cause;
                b.combat_dirty = true;
                b.event_news[NEWS_FIGHT] = cause;
                // a lost unit is known by what we knew it as: the engine no longer has it to ask
                let def = b.world.own.get(&i(0)).map_or_else(|| g.unit_def(i(0)), |o| o.def);
                let fighter = b.def(def).is_some_and(|d| d.mobile && !d.builder && d.is_armed());
                if topic != EVENT_UNIT_CREATED && (topic != EVENT_UNIT_FINISHED || fighter) {
                    b.army_dirty = true;
                    b.army_why = topic as i32;
                    b.event_news[NEWS_ARMY] = cause;
                }
            }
            // our own shot and its hit move no army decision: what they change comes as a kill, a hit on ours or a sight
            EVENT_WEAPON_FIRED | EVENT_ENEMY_DAMAGED => {
                b.combat_dirty = true;
                b.event_news[NEWS_FIGHT] = cause;
            }
            _ => {
                // an enemy come into sight or radar is one the hunt may answer between two rounds (`Brain::raid_seen`)
                if matches!(topic, EVENT_ENEMY_ENTER_LOS | EVENT_ENEMY_ENTER_RADAR) {
                    b.army.sighted.insert(i(0));
                }
                b.combat_dirty = true;
                b.event_news[NEWS_FIGHT] = cause;
                b.army_dirty = true;
                b.army_why = topic as i32;
                b.event_news[NEWS_ARMY] = cause;
            }
        }
    }
    match topic {
        EVENT_WEAPON_FIRED if !n.is_empty() => g.weapon_fired(i(0)),
        EVENT_UPDATE => {
            g.frame = i(0);
            b.on_frame(g);
        }
        EVENT_UNIT_CREATED => {
            b.on_created(g, i(0), i(1));
            base_changed(b, i(0), false, true);
        }
        EVENT_UNIT_FINISHED => {
            g.yard_opens(i(0));
            b.on_finished(g, i(0))
        }
        EVENT_UNIT_IDLE => b.on_idle(g, i(0)),
        EVENT_MESSAGE => b.on_message(g, i(0), &String::from_utf8_lossy(&n[1..].iter().map(|&c| c as u8).collect::<Vec<_>>())),
        EVENT_UNIT_DAMAGED => {
            let dir = (n.len() >= 7).then(|| crate::game::Vec3::new(n[4] as f32, n[5] as f32, n[6] as f32));
            b.on_damaged(g, i(0), i(1), n.get(2).copied().unwrap_or(0.0) as f32, i(3), dir)
        }
        EVENT_UNIT_DESTROYED => {
            // a plane that crashed was killed by whoever shot it down. A tape from before the cause was kept names none
            let last = b.world.own.get(&i(0)).map(|o| o.hit_by);
            let by = crate::world::killer_of(i(1), n.get(2).map_or(0, |&c| c as i32), last);
            b.on_destroyed(g, i(0), by)
        }
        EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED => {
            // a unit that came to us is ours, finished; or still going up: an ally's advanced constructor began an
            // extractor over one of ours, and the engine hands us its frame. Taken for finished, it stood in our books as
            // an advanced extractor that makes metal from its first second
            if i(1) == g.team && g.unit_being_built(i(0)) {
                b.on_created(g, i(0), -1);
            } else if i(1) == g.team {
                b.received(g, i(0));
                b.on_finished(g, i(0));
            } else if b.world.own.contains_key(&i(0)) {
                // one of ours that went to another team is lost to us (rs194: the Cortex commander captured our Bot Lab)
                g.log(&format!(
                    "[ANV-CAPTURED] f={} #{} to team {}",
                    g.frame,
                    i(0),
                    i(1)
                ));
                b.on_destroyed(g, i(0), -1);
            }
        }
        EVENT_ENEMY_DESTROYED => b.on_enemy_destroyed(g, i(0)),
        EVENT_ENEMY_DAMAGED => {
            b.on_enemy_damaged(g, i(0), i(1), n.get(2).copied().unwrap_or(0.0) as f32, i(3))
        }
        // sent for manual-fire weapons only (AISEvents.h); a unit's fire is read from its reload (Brain::micro)
        _ => {}
    }
}

/// The world reader's look at what an event names, once, before anything decides on it: a unit come to us (its kind,
/// place, progress, a lab's facing, and for a finished one its queue), or the queue of one fallen idle. The handlers
/// (`Brain::on_created`, `on_finished`, `on_idle`) use what it kept and ask nothing (owner, 2026-12-12: "one entity reading
/// the world"; v1a42 replayed to 10:00: 361 questions asked by the handlers themselves)
fn intake(g: &Game, b: &mut Brain, topic: c_int, u: c_int) {
    let finished = topic == EVENT_UNIT_FINISHED || matches!(topic, EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED);
    if topic != EVENT_UNIT_CREATED && topic != EVENT_UNIT_IDLE && !finished {
        return;
    }
    let _reader = crate::cause::Reader::new();
    if topic == EVENT_UNIT_IDLE {
        g.unit_order_count(u);
        // and where it stands, when its last order was a walk not known to have arrived: that is what tells whether the
        // walk is over (`Brain::on_idle`). Judged by the last read's place, two reads old, the Banshee #4717 at its walk's
        // end read as 148 short of it (sim wj7 f=30082, the idle stop at 16:45)
        if g.order_on_way(u) && g.walk_sent_last(u) {
            let p = g.unit_pos_now(u);
            if let Some(o) = b.world.own.get_mut(&u) {
                o.pos = p;
            }
        }
        return;
    }
    // (one given to us may be a frame still going up)
    let finished = finished && !(matches!(topic, EVENT_UNIT_GIVEN | EVENT_UNIT_CAPTURED) && g.unit_being_built(u));
    let def = g.unit_def(u);
    g.unit_pos(u);
    if b.def(def).is_some_and(|d| d.factory) || g.build_turns(def) {
        g.unit_facing(u);
    }
    if finished {
        g.unit_order_count(u);
    } else {
        g.unit_progress(u);
    }
}

/// A unit of ours begun, finished, given or lost: the base a builder's pick reads changed, unless it is a fighter come in
fn base_changed(b: &mut Brain, u: c_int, lost: bool, begun: bool) {
    let d = b.world.own.get(&u).and_then(|o| b.def(o.def)).map(|d| (d.mobile, d.builder, d.is_armed(), d.commander));
    let fighter = d.is_some_and(|(mobile, builder, _, _)| mobile && !builder);
    if lost || !fighter {
        b.base_gen += 1;
    }
    // what the tower sites stand on (`Brain::tower_gen`): a building done or lost, an armed one begun (it guards as a
    // frame). A fighter or the commander lost moves only who reaches the sites in time (`tower_fgen`; they hold the site
    // they reach first): the sites' raids stand. A Solar's frame begun or a constructor done moves none of it
    if d.is_none_or(|(mobile, _, armed, _)| !mobile && (!begun || armed)) {
        b.tower_gen += 1;
    } else if lost && d.is_some_and(|(_, _, _, commander)| fighter || commander) {
        b.tower_fgen += 1;
    }
}
