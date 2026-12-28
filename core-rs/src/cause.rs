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
    /// the frames questions were asked in since the last take (`Asking`)
    static ASKING: RefCell<Asking> = const { RefCell::new(Asking::new()) };
}

/// Questions are asked in at most one frame of any this many (owner, 2026-12-24: "did you already make it illegal to send
/// questions every frame??? do that now,1 per 30 max gate")
pub const ASK_FRAMES: i32 = 30;

/// Which frames questions were asked in: our own look-ups (`Brain::tally`) and the engine's (`check_ask`) alike. The first
/// frame that asks opens `ASK_FRAMES` frames in which no other may: any number of questions in that one frame is one
/// asking frame, and a question in a later frame of the span is early, counted with who asked it. An early frame opens no
/// span of its own, so asking every frame reads as 29 early frames of 30 and not as one long span
#[derive(Debug, Default, PartialEq)]
pub struct Asking {
    /// the frame the event being handled came in
    now: i32,
    /// the frame that opened the span now running, none before the first question
    open: Option<i32>,
    /// the last early frame counted, so a frame counts once
    last: Option<i32>,
    /// since the last take: the frames that asked, the early ones of them, and the early questions by (question, part)
    pub frames: u32,
    pub early: u32,
    pub by: BTreeMap<(&'static str, &'static str), u32>,
}

impl Asking {
    pub const fn new() -> Self {
        Asking { now: 0, open: None, last: None, frames: 0, early: 0, by: BTreeMap::new() }
    }

    /// A question `name` asked by `part` in the frame `now`
    fn ask(&mut self, name: &'static str, part: &'static str) {
        if self.open == Some(self.now) {
            return;
        }
        if self.open.is_none_or(|o| self.now - o >= ASK_FRAMES) {
            self.open = Some(self.now);
            self.frames += 1;
            return;
        }
        if self.last != Some(self.now) {
            self.last = Some(self.now);
            self.frames += 1;
            self.early += 1;
        }
        *self.by.entry((name, part)).or_insert(0) += 1;
    }

    /// The counts since the last take; the span now running goes on over it
    fn take(&mut self) -> Asking {
        let next = Asking { now: self.now, open: self.open, last: self.last, ..Asking::new() };
        std::mem::replace(self, next)
    }
}

/// The frame of the event now handled (`engine::dispatch`)
pub fn at(frame: i32) {
    ASKING.with(|a| a.borrow_mut().now = frame);
}

/// A question is asked inside `part`: held against `ASK_FRAMES`, unless another AI's own code asks it (`Other`)
pub fn asked(name: &'static str, part: &'static str) {
    if !OTHER.with(|o| o.get()) {
        ASKING.with(|a| a.borrow_mut().ask(name, part));
    }
}

thread_local! {
    /// the name of each line that asked outside every timed part: one a line of code, so bounded by the code
    static LINES: RefCell<std::collections::HashMap<(&'static str, u32), &'static str>> = RefCell::default();
}

/// The name an asker is counted under: the timed part it asked in, else its file and line (`brain/army.rs#8983`)
pub fn asker(part: Option<&'static str>, at: &'static std::panic::Location<'static>) -> &'static str {
    part.unwrap_or_else(|| line_of(at))
}

/// A line of code as an asker's name
fn line_of(at: &'static std::panic::Location<'static>) -> &'static str {
    LINES.with(|l| {
        *l.borrow_mut().entry((at.file(), at.line())).or_insert_with(|| {
            let file = at.file().replace('\\', "/");
            let file = file.rsplit_once("src/").map_or(file.as_str(), |(_, f)| f);
            Box::leak(format!("{file}#{}", at.line()).into_boxed_str())
        })
    })
}

#[cfg(test)]
mod line_tests {
    use super::asker;

    /// v1a164: a third of the questions were asked by nobody (`ask.walk@-`): each line has its own name, the same each time
    #[test]
    fn an_asker_outside_every_part_is_its_line() {
        #[track_caller]
        fn who() -> &'static str {
            asker(None, std::panic::Location::caller())
        }
        let two = [0, 1].map(|_| who());
        assert!(std::ptr::eq(two[0], two[1]));
        let there = who();
        assert_ne!(two[0], there);
        assert!(there.starts_with("cause.rs#"), "{there}");
        // inside a part the part is the asker, as before
        assert_eq!(asker(Some("tower"), std::panic::Location::caller()), "tower");
    }
}

/// The frames asked in since the last take (`[ANV-ASKING]`, once a game minute)
pub fn take_asking() -> Asking {
    ASKING.with(|a| a.borrow_mut().take())
}

#[cfg(test)]
mod asking_tests {
    use super::*;

    /// what is early of one question asked in each of `frames`
    fn early(frames: impl IntoIterator<Item = i32>) -> (u32, u32) {
        let mut a = Asking::new();
        for f in frames {
            a.now = f;
            a.ask("sum.line", "tower");
        }
        (a.frames, a.early)
    }

    #[test]
    fn a_question_every_frame_is_early_in_all_but_one_of_thirty() {
        assert_eq!(early(0..90), (90, 87));
        // the world read as it stood on 2026-12-24, every 15 frames
        assert_eq!(early((0..90).step_by(15)), (6, 3));
    }

    /// the opposite case: thirty frames apart, and any number of questions in the one frame, are allowed
    #[test]
    fn thirty_frames_apart_is_allowed() {
        assert_eq!(early((0..90).step_by(30)), (3, 0));
        assert_eq!(early([7, 7, 7, 37, 37]), (2, 0));
    }

    /// the span runs on over the minute's log line, and the early question is named with who asked
    #[test]
    fn the_span_outlives_the_take() {
        let mut a = Asking::new();
        a.now = 1799;
        a.ask("engine", "w.own");
        assert_eq!(a.take().early, 0);
        a.now = 1801;
        a.ask("sum.line", "tower");
        assert_eq!(a.take().by, BTreeMap::from([(("sum.line", "tower"), 1)]));
    }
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

/// An engine question is asked inside `part` (`tape::scope`): a breach when nothing caused it, and when it is asked
/// outside the one world read
pub fn check_ask(part: &'static str) {
    asked("engine", part);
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
pub struct Reader(bool, #[allow(dead_code)] crate::seat::Think);

impl Reader {
    pub fn new() -> Self {
        Reader(READING.with(|r| r.replace(true)), crate::seat::Think::new(false))
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        READING.with(|r| r.set(self.0));
    }
}

/// The one decision round, until dropped: orders are given here only
pub struct Decider(bool, #[allow(dead_code)] crate::seat::Think);

impl Decider {
    pub fn new() -> Self {
        Decider(DECIDING.with(|r| r.replace(true)), crate::seat::Think::new(true))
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
