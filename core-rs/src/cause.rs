//! What every piece of the brain's work answers: the engine event (news) it was done for.
//!
//! Owner, 2026-12-12: "implement the work done only on events. add a hard, game ending rule on any action not bound to
//! this". Work is a timed part of the brain (`TimeOnDrop`, `Brain::time_part`, `Brain::job_done`) or a question to the
//! engine (`tape::timed`, and offline the tape's answer). Each runs under a cause: the event being handled
//! (`engine::dispatch`), or in the brain's pass the news that pass answers (`Brain::on_frame_in`, by branch: the world
//! read, the economy, the fight, the army). A part done with no cause is unbound: counted here, logged by the dispatch as
//! `[ANV-UNBOUND]`, and it ends the game (the sim at once, `[HARNESS] STOP unbound`; a real game by
//! `tools/stop_gates.py` unbound; the install by `tools/gate.py`).
//!
//! One entity reads the world and one decides (owner, 2026-12-12: "there is one commander, one chain of command, one
//! entity making decisions, one entity reading the world. breaking this must trigger a hard game stopping gate"): an
//! engine question is asked only inside the world read (`Reader`: the pass's `w.*` parts, the start's setup), an order
//! is given only inside the decision round (`Decider`: the pass's economy, fight and army branches, the start's choice).
//! A question asked elsewhere is `[ANV-READER]`, an order given elsewhere `[ANV-DECIDER]`; each ends the game as
//! `[ANV-UNBOUND]` does.
//!
//! Work spread over slots (an event's work done in later frames) carries the cause of the event that started it: the
//! slot sets it back with `Bound::new` before it works.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

/// The engine event a piece of work answers: its topic (`EVENT_*`), the unit it names (-1 for none) and the frame it came
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cause {
    pub topic: i32,
    pub unit: i32,
    pub frame: i32,
}

impl Cause {
    /// The event's short name, for the log lines
    pub fn name(&self) -> &'static str {
        crate::engine::topic_name(self.topic)
    }
}

thread_local! {
    /// the cause of the work being done now (`Bound`), none between events and outside the pass's branches
    static NOW: Cell<Option<Cause>> = const { Cell::new(None) };
    /// inside the one world read (`Reader`)
    static READING: Cell<bool> = const { Cell::new(false) };
    /// inside the one decision round (`Decider`)
    static DECIDING: Cell<bool> = const { Cell::new(false) };
    /// inside another AI's own code, played behind the same world (`Other`)
    static OTHER: Cell<bool> = const { Cell::new(false) };
    /// the breaches since the last take: their count, by gate (`unbound`, `reader`, `decider`), kind (`part`: a timed
    /// part, `ask`: an engine question, `order`: an order) and the part it was done in
    static BREACH: RefCell<BTreeMap<(&'static str, &'static str, &'static str), u32>> = const { RefCell::new(BTreeMap::new()) };
}

/// The cause of the work being done now
pub fn now() -> Option<Cause> {
    NOW.with(|c| c.get())
}

/// Inside the one world read: the only place `Game`'s kept answers are read anew (`Game::current`, `moving`, ...)
pub fn reading() -> bool {
    READING.with(|r| r.get())
}

/// A piece of work is done in `part`: counted as unbound when nothing caused it (one map entry a part, bounded by the
/// parts there are)
pub fn check(part: &'static str) {
    if NOW.with(|c| c.get()).is_none() {
        breach("unbound", "part", part);
    }
}

/// An engine question asked now would be a `reader` breach: outside the one world read, for our side (`tape` names it)
pub fn reader_breach() -> bool {
    !READING.with(|r| r.get()) && !OTHER.with(|o| o.get())
}

/// An engine question is asked inside `part` (`tape::scope`): a breach when nothing caused it, and when it is asked
/// outside the one world read
pub fn check_ask(part: &'static str) {
    if NOW.with(|c| c.get()).is_none() {
        breach("unbound", "ask", part);
    }
    if !READING.with(|r| r.get()) {
        breach("reader", "ask", part);
    }
}

/// An order is given inside `part` (`Game::order`): a breach when nothing caused it, and when it is given outside the
/// one decision round
pub fn check_order(part: &'static str) {
    if NOW.with(|c| c.get()).is_none() {
        breach("unbound", "order", part);
    }
    if !DECIDING.with(|r| r.get()) {
        breach("decider", "order", part);
    }
}

fn breach(gate: &'static str, kind: &'static str, part: &'static str) {
    if OTHER.with(|o| o.get()) {
        return;
    }
    BREACH.with(|u| *u.borrow_mut().entry((gate, kind, part)).or_insert(0) += 1);
}

/// The breaches since the last take, with their counts
pub fn take_breaches() -> BTreeMap<(&'static str, &'static str, &'static str), u32> {
    BREACH.with(|u| std::mem::take(&mut *u.borrow_mut()))
}

/// Another AI's own code runs until dropped (a hosted BARb, `host.rs` only): what it asks and does is not ours and not
/// counted (owner, 2026-12-13: "only count your actions"). Its start alone asked 72,172 questions on our thread and ended
/// the sim against it at frame 0. Never put around work of ours
pub struct Other(bool);

impl Other {
    pub fn new() -> Self {
        Other(OTHER.with(|o| o.replace(true)))
    }
}

impl Drop for Other {
    fn drop(&mut self) {
        OTHER.with(|o| o.set(self.0));
    }
}

/// The one world read, until dropped: engine questions are asked here only
pub struct Reader(bool);

impl Reader {
    pub fn new() -> Self {
        Reader(READING.with(|r| r.replace(true)))
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        READING.with(|r| r.set(self.0));
    }
}

/// The one decision round, until dropped: orders are given here only
pub struct Decider(bool);

impl Decider {
    pub fn new() -> Self {
        Decider(DECIDING.with(|r| r.replace(true)))
    }
}

impl Drop for Decider {
    fn drop(&mut self) {
        DECIDING.with(|r| r.set(self.0));
    }
}

/// The work under a cause until dropped; the cause before is set back on the drop (a pass's branch inside an event, a
/// slot inside the pass)
pub struct Bound(Option<Cause>);

impl Bound {
    pub fn new(c: Option<Cause>) -> Self {
        Bound(NOW.with(|n| n.replace(c)))
    }
}

impl Drop for Bound {
    fn drop(&mut self) {
        NOW.with(|n| n.set(self.0));
    }
}
