//! Each of our AIs thinks on a thread of its own, its seat, so the game goes on while it decides (owner, 2026-12-28: "it is
//! not acceptable for a game to slow down below 1x real time speed in 4v4"). Until then the engine stood still for every
//! decision of every AI in turn: of the 524 s that v1a212's minute 60 took, 412 s were our four's.
//!
//! The engine answers only its own thread, and only while it is in one of our calls. So a seat's questions and orders are run
//! by the engine's thread (`ask`), which stays with the seat while it reads the world or hands out orders, and goes on with
//! the game while it decides (`think`). It never runs ahead of real time while a seat still decides: a decision that takes
//! a tenth of a second comes three frames later, as it would from a player, however fast the game is played.
//!
//! Offline (the replay of a tape, the games in memory) there are no seats and everything here runs in place.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::os::raw::c_int;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Frames the game plays in a second of real time (engine fact)
const FPS: f64 = 30.0;
/// How often a waiting thread looks before it sleeps: a sleep and its waking cost tens of microseconds, an engine answer one
/// or two. It spreads work and decides nothing
const LOOKS: u32 = 4000;

/// How long the engine's thread stays with deciding seats in one frame, all of them together. Without it the thread left at once at normal
/// game speed, and the seat's next question or order waited for the frame after, at every turn from deciding to asking:
/// orders 14 frames late (one in twenty) to 34 (the worst) in the owner's 4v4 of 2026-12-30 at 1x, against 1-2 and 8 in our own games at 4-8x, where
/// the thread stays anyway. It spreads work and decides nothing; how long the seats' stretches are is told in `[ANV-SEAT] spells=`
const STAY: Duration = Duration::from_millis(4);
/// The lengths, ms, by which `spells=` counts a seat's stretches of deciding
pub const SPELLS: [u128; 7] = [1, 2, 4, 8, 16, 33, 100];

/// An event as the brain takes it: its topic and numbers (`engine::numbers`)
pub type Event = (c_int, Vec<f64>);

/// What a seat waits to have run by the engine's thread. The seat stands still until it has been, so what it borrows lives
struct Ask(*mut (dyn FnMut() + 'static));
// SAFETY: run by the engine's thread while the seat that lent it waits (`ask`)
unsafe impl Send for Ask {}

#[derive(Default)]
struct State {
    todo: VecDeque<Event>,
    /// it has events in hand or to take
    busy: bool,
    /// it decides: the game may go on
    thinking: bool,
    ask: Option<Ask>,
    /// when it asked for what it now waits for, and when it began to decide
    wants: Option<Instant>,
    began: Option<Instant>,
    /// its stretches of deciding by length (`SPELLS`, the last the longer ones)
    spells: [u32; 8],
    lines: Vec<String>,
    quit: bool,
}

/// What a seat cost the game since last told (`Seat::told`)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    /// the engine's thread with this seat, seconds
    pub waited: f64,
    /// the most frames the game was on when a decision ended
    pub behind: i32,
    /// questions asked and orders given, and those of them that came while it decided: each waits for the next frame
    pub asks: u32,
    pub late: u32,
    /// the longest it stood in one update, ms, and the wakings lost (`Shared::lost`)
    pub most: u32,
    pub lost: u32,
    /// the seat stood waiting for the engine's thread to come: ms in all, the longest, and how often over a millisecond
    pub held: f64,
    pub longest: f64,
    pub waits: u32,
    /// its stretches of deciding by length (`SPELLS`)
    pub spells: [u32; 8],
}

struct Shared {
    state: Mutex<State>,
    turn: Condvar,
    /// moved with every change of `state`: what a waiting thread looks at before it sleeps
    rev: AtomicU32,
    /// sleeps that ran out although the other side had moved: wakings lost
    lost: AtomicU32,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The state changed: the other side looks again
    fn changed(&self) {
        // under the lock: between a sleeper's last look and its sleep the waking would be lost
        let s = self.lock();
        self.rev.fetch_add(1, Ordering::Release);
        drop(s);
        self.turn.notify_all();
    }

    /// Waits for a change since `rev`, no longer than `most`
    fn wait(&self, rev: u32, most: Duration) {
        for _ in 0..LOOKS {
            if self.rev.load(Ordering::Acquire) != rev {
                return;
            }
            std::hint::spin_loop();
        }
        let s = self.lock();
        if self.rev.load(Ordering::Acquire) == rev {
            let (s, end) = self.turn.wait_timeout(s, most).unwrap_or_else(|e| e.into_inner());
            if end.timed_out() && self.rev.load(Ordering::Acquire) != rev {
                self.lost.fetch_add(1, Ordering::Relaxed);
            }
            drop(s);
        }
    }
}

/// The engine's end of a seat
pub struct Seat {
    shared: Arc<Shared>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// the frame and time its work in hand began
    since: Option<(i32, Instant)>,
    cost: Cost,
}

thread_local! {
    /// this thread's seat, none on the engine's and offline
    static MINE: RefCell<Option<Arc<Shared>>> = const { RefCell::new(None) };
    /// the engine's own callback table, while this seat's tape does not stand before it (`call`)
    static ENGINE: Cell<usize> = const { Cell::new(0) };
    /// how deep this thread is in the side's books (`Book::with`)
    static IN_BOOKS: Cell<u32> = const { Cell::new(0) };
    /// the engine's thread: the frame, and how long it has stayed with deciding seats in it (`STAY`)
    static STAYED: Cell<(i32, Duration)> = const { Cell::new((-1, Duration::ZERO)) };
}

/// Whether this thread is a seat
pub fn seated() -> bool {
    MINE.with(|m| m.borrow().is_some())
}

/// The engine's own table is `cb`: a call through it is the engine's to run
pub fn engine_table(cb: *const crate::ffi::callback::SSkirmishAICallback) {
    ENGINE.with(|e| e.set(cb as usize));
}

/// One call through the table `cb`: the engine's own is asked of its thread, a tape's wrapper runs here and asks itself
pub fn call<R>(cb: *const crate::ffi::callback::SSkirmishAICallback, f: impl FnOnce() -> R) -> R {
    if ENGINE.with(|e| e.get()) == cb as usize {
        ask(f)
    } else {
        f()
    }
}

/// Has the engine's thread run `f` and waits for it; in place when this thread is no seat
pub fn ask<R>(f: impl FnOnce() -> R) -> R {
    let Some(s) = MINE.with(|m| m.borrow().clone()) else { return f() };
    // held through a question, the books would stop a seat the engine's thread waits for, and with it this one
    assert!(IN_BOOKS.with(|b| b.get()) == 0, "an engine question from inside the side's books");
    let (mut f, mut out) = (Some(f), None);
    let mut run = || out = f.take().map(|f| f());
    let run: &mut dyn FnMut() = &mut run;
    // SAFETY: only the lifetime is dropped; this thread waits below until it has been run and let go
    let run: *mut (dyn FnMut() + 'static) = unsafe { std::mem::transmute(run) };
    {
        let mut st = s.lock();
        st.ask = Some(Ask(run));
        st.wants = Some(Instant::now());
    }
    s.changed();
    loop {
        let rev = s.rev.load(Ordering::Acquire);
        if s.lock().ask.is_none() {
            break;
        }
        s.wait(rev, Duration::from_secs(1));
    }
    out.expect("the engine's thread did not run it")
}

/// A line for the game's log, written when the engine's thread is next with this seat; false when this thread is no seat
pub fn say(line: &str) -> bool {
    MINE.with(|m| {
        let m = m.borrow();
        let Some(s) = m.as_ref() else { return false };
        s.lock().lines.push(line.to_string());
        true
    })
}

/// This seat decides (`on`), or reads the world or hands out orders, until dropped (`cause::Decider`, `cause::Reader`,
/// `Brain::carry_out`)
pub struct Think(bool);

impl Think {
    pub fn new(on: bool) -> Think {
        Think(think(on))
    }
}

impl Drop for Think {
    fn drop(&mut self) {
        think(self.0);
    }
}

fn think(on: bool) -> bool {
    MINE.with(|m| {
        let m = m.borrow();
        let Some(s) = m.as_ref() else { return false };
        let mut st = s.lock();
        let was = std::mem::replace(&mut st.thinking, on);
        if was != on {
            if on {
                st.began = Some(Instant::now());
            } else if let Some(b) = st.began.take() {
                let ms = b.elapsed().as_millis();
                st.spells[SPELLS.iter().position(|&m| ms < m).unwrap_or(SPELLS.len())] += 1;
            }
        }
        drop(st);
        if was != on {
            s.changed();
        }
        was
    })
}

impl Seat {
    /// A seat whose thread runs `start` and then hands each event to what it gives, until released
    pub fn new<H: FnMut(Event) + 'static>(name: String, start: impl FnOnce() -> H + Send + 'static) -> std::io::Result<Seat> {
        let shared = Arc::new(Shared { state: Mutex::new(State { busy: true, ..State::default() }), turn: Condvar::new(), rev: AtomicU32::new(0), lost: AtomicU32::new(0) });
        let mine = shared.clone();
        // (the engine's own main thread has 8 MB on Linux; only what is used is taken)
        let thread = std::thread::Builder::new().name(name).stack_size(64 << 20).spawn(move || {
            MINE.with(|m| *m.borrow_mut() = Some(mine.clone()));
            let safe = |f: &mut dyn FnMut()| {
                // a panic is told by the hook (`panic_log`) and the AI goes on, as at the engine's boundary
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
                think(false);
            };
            let (mut start, mut handle) = (Some(start), None);
            safe(&mut || handle = start.take().map(|s| s()));
            loop {
                let rev = mine.rev.load(Ordering::Acquire);
                let mut s = mine.lock();
                if let Some(e) = s.todo.pop_front() {
                    drop(s);
                    let mut e = Some(e);
                    safe(&mut || {
                        if let (Some(h), Some(e)) = (handle.as_mut(), e.take()) {
                            h(e);
                        }
                    });
                    continue;
                }
                let quit = s.quit;
                let was = std::mem::replace(&mut s.busy, false);
                drop(s);
                if was {
                    mine.changed();
                    continue;
                }
                if quit {
                    break;
                }
                mine.wait(rev, Duration::from_secs(1));
            }
            // what it owns is let go while the engine's thread still answers
            safe(&mut || drop(handle.take()));
            MINE.with(|m| *m.borrow_mut() = None);
        })?;
        Ok(Seat { shared, thread: Some(thread), since: None, cost: Cost::default() })
    }

    /// The update of `frame`, `events` those since the last one with it at the end: they are the seat's, and the engine's
    /// thread stays while it must (`with`)
    pub fn update(&mut self, frame: i32, events: Vec<Event>, log: &mut dyn FnMut(&str)) {
        {
            let mut s = self.shared.lock();
            s.todo.extend(events);
            s.busy = true;
        }
        self.shared.changed();
        self.since.get_or_insert((frame, Instant::now()));
        self.with(Some(frame), log);
    }

    /// Stays with the seat until it has nothing left to do
    pub fn finish(&mut self, log: &mut dyn FnMut(&str)) {
        self.with(None, log);
    }

    /// Runs what the seat asks until it is done, or, at `frame`, until it decides and the game is not ahead of real time
    fn with(&mut self, frame: Option<i32>, log: &mut dyn FnMut(&str)) {
        let came = Instant::now();
        loop {
            let rev = self.shared.rev.load(Ordering::Acquire);
            let mut s = self.shared.lock();
            let lines = std::mem::take(&mut s.lines);
            let (ask, busy, thinking) = (s.ask.as_ref().map(|a| a.0), s.busy, s.thinking);
            let held = s.wants.take().map_or(0.0, |w| w.elapsed().as_secs_f64() * 1e3);
            drop(s);
            if held > 1.0 {
                self.cost.held += held;
                self.cost.longest = self.cost.longest.max(held);
                self.cost.waits += 1;
            }
            lines.iter().for_each(|l| log(l));
            if let Some(run) = ask {
                self.cost.asks += 1;
                self.cost.late += u32::from(thinking);
                // SAFETY: the seat waits until `ask` is taken away below. A panic is told by the hook; the seat finds no answer
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { (*run)() }));
                self.shared.lock().ask = None;
                self.shared.changed();
                continue;
            }
            if !busy {
                if let (Some((f0, _)), Some(f)) = (self.since.take(), frame) {
                    self.cost.behind = self.cost.behind.max(f - f0);
                }
                break;
            }
            let mut most = Duration::from_secs(1);
            if let (Some(f), Some((f0, t0)), true) = (frame, self.since, thinking) {
                let ahead = (f - f0) as f64 / FPS - t0.elapsed().as_secs_f64();
                if ahead > 0.0 {
                    most = Duration::from_secs_f64(ahead);
                } else {
                    // the game is not ahead: what is left of this frame's stay, the seats' together
                    let (at, spent) = STAYED.with(|s| s.get());
                    let spent = if at == f { spent } else { Duration::ZERO };
                    if spent >= STAY {
                        break;
                    }
                    let from = Instant::now();
                    self.shared.wait(rev, STAY - spent);
                    STAYED.with(|s| s.set((f, spent + from.elapsed())));
                    continue;
                }
            }
            self.shared.wait(rev, most);
        }
        let stood = came.elapsed();
        self.cost.waited += stood.as_secs_f64();
        self.cost.most = self.cost.most.max(stood.as_millis() as u32);
    }

    /// What it cost the game since last asked
    pub fn told(&mut self) -> Cost {
        self.cost.lost = self.shared.lost.swap(0, Ordering::Relaxed);
        self.cost.spells = std::mem::take(&mut self.shared.lock().spells);
        std::mem::take(&mut self.cost)
    }

    /// The seat ends: its events in hand are handled, what it owns is let go, its thread is gone
    pub fn leave(mut self, log: &mut dyn FnMut(&str)) {
        self.finish(log);
        self.shared.lock().quit = true;
        self.shared.changed();
        let Some(t) = self.thread.take() else { return };
        while !t.is_finished() {
            // its letting go may still ask
            let rev = self.shared.rev.load(Ordering::Acquire);
            let ask = self.shared.lock().ask.as_ref().map(|a| a.0);
            if let Some(run) = ask {
                // SAFETY: as in `with`
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { (*run)() }));
                self.shared.lock().ask = None;
                self.shared.changed();
                continue;
            }
            self.shared.wait(rev, Duration::from_millis(1));
        }
        let _ = t.join();
        self.finish_lines(log);
    }

    /// The lines it left
    fn finish_lines(&self, log: &mut dyn FnMut(&str)) {
        let lines = std::mem::take(&mut self.shared.lock().lines);
        lines.iter().for_each(|l| log(l));
    }
}

/// The one lock of the side's books
static BOOKS: Mutex<()> = Mutex::new(());

/// What a book holds for all seats: read and written only under `BOOKS`
pub struct Room<T>(pub RefCell<T>);
// SAFETY: reached through `Book::with` alone, which holds `BOOKS`
unsafe impl<T: Send> Sync for Room<T> {}

/// A book the AIs of one side share in the process: one for all seats, and one a thread without them (the tests and games in
/// memory run side by side, each with its own)
pub struct Book<T: 'static> {
    pub here: &'static std::thread::LocalKey<RefCell<T>>,
    pub all: &'static Room<T>,
}

impl<T> Book<T> {
    pub fn with<R>(&self, f: impl FnOnce(&RefCell<T>) -> R) -> R {
        if !seated() {
            return self.here.with(f);
        }
        // a book opened inside another: the lock is this thread's already
        let _all = (IN_BOOKS.with(|b| b.get()) == 0).then(|| BOOKS.lock().unwrap_or_else(|e| e.into_inner()));
        struct Out;
        impl Drop for Out {
            fn drop(&mut self) {
                IN_BOOKS.with(|b| b.set(b.get() - 1));
            }
        }
        IN_BOOKS.with(|b| b.set(b.get() + 1));
        let _out = Out;
        f(&self.all.0)
    }
}

/// Books written as `thread_local!` writes its statics
#[macro_export]
macro_rules! books {
    ($($(#[$a:meta])* static $n:ident: std::cell::RefCell<$t:ty> = const { $v:expr };)*) => {
        $($(#[$a])* static $n: $crate::seat::Book<$t> = {
            thread_local! { static HERE: std::cell::RefCell<$t> = const { $v }; }
            static ALL: $crate::seat::Room<$t> = $crate::seat::Room($v);
            $crate::seat::Book { here: &HERE, all: &ALL }
        };)*
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A seat that runs `f` for each event, and the lines it has the engine's thread log
    fn seat(f: impl FnMut(Event) + Send + 'static) -> Seat {
        Seat::new("test".into(), move || f).unwrap()
    }

    /// The game goes on while a seat decides, and its orders all go out in one later frame, run by the engine's thread.
    /// The opposite: while it reads the world the engine's thread stays, however long it takes
    #[test]
    fn the_game_goes_on_while_a_seat_decides_and_waits_while_it_reads() {
        let engine = std::thread::current().id();
        let given = Arc::new(Mutex::new(Vec::new()));
        let to = given.clone();
        let mut s = seat(move |_| {
            {
                let _r = Think::new(false);
                std::thread::sleep(Duration::from_millis(60));
                assert_eq!(ask(|| std::thread::current().id()), engine);
            }
            let _d = Think::new(true);
            std::thread::sleep(Duration::from_millis(200));
            let _o = Think::new(false);
            for i in 0..50 {
                ask(|| to.lock().unwrap().push(i));
            }
            say("done");
        });
        let mut lines = Vec::new();
        let t = Instant::now();
        s.update(1, vec![(0, vec![1.0])], &mut |l| lines.push(l.to_string()));
        let first = t.elapsed();
        assert!(first >= Duration::from_millis(60), "it read for 60 ms: {first:?}");
        assert!(first < Duration::from_millis(200), "the game stood while it decided: {first:?}");
        assert!(given.lock().unwrap().is_empty());
        let mut f = 1;
        while given.lock().unwrap().is_empty() {
            f += 1;
            s.update(f, vec![(0, Vec::new())], &mut |l| lines.push(l.to_string()));
            assert!(f < 100);
            if f == 2 {
                // the frame of its orders carries them all; the event of frame 2 is a second round
                break;
            }
        }
        s.finish(&mut |l| lines.push(l.to_string()));
        assert_eq!(given.lock().unwrap().len(), 100);
        assert_eq!(lines, ["done", "done"]);
        s.leave(&mut |_| {});
    }

    /// While a seat decides the game does not run ahead of real time: twelve frames take the 0.4 s they last, though each is
    /// played at once. The opposite: with nothing to decide they take none
    #[test]
    fn the_game_is_never_ahead_of_real_time_while_a_seat_decides() {
        let mut s = seat(|e| {
            if e.0 == 1 {
                let _d = Think::new(true);
                std::thread::sleep(Duration::from_millis(600));
            }
        });
        let t = Instant::now();
        s.update(0, vec![(1, Vec::new())], &mut |_| {});
        (1..=12).for_each(|f| s.update(f, vec![(0, Vec::new())], &mut |_| {}));
        let took = t.elapsed().as_secs_f64();
        assert!((0.39..0.6).contains(&took), "{took}");
        s.finish(&mut |_| {});
        let t = Instant::now();
        (13..=25).for_each(|f| s.update(f, vec![(0, Vec::new())], &mut |_| {}));
        assert!(t.elapsed().as_secs_f64() < 0.2, "{:?}", t.elapsed());
        s.leave(&mut |_| {});
    }

    /// Owner, 2026-12-30: "resolve the brain freeze you get in matches against real players": at normal game speed ten short decisions, each
    /// with an order at its end, all go out within the frame, not one a frame. The opposite: a long decision does not hold the
    /// game past its stay
    #[test]
    fn short_decisions_do_not_wait_a_frame_each() {
        let gave = Arc::new(AtomicU32::new(0));
        let to = gave.clone();
        let mut s = seat(move |e| {
            for _ in 0..10 {
                let _d = Think::new(true);
                // (spun, not slept: a sleep on Windows lasts up to 16 ms)
                let t = Instant::now();
                while t.elapsed() < Duration::from_micros(if e.0 == 1 { 100 } else { 30_000 }) {}
                let _o = Think::new(false);
                ask(|| to.fetch_add(1, Ordering::Relaxed));
            }
        });
        s.update(5, vec![(1, Vec::new())], &mut |_| {});
        assert_eq!(gave.load(Ordering::Relaxed), 10);
        let t = Instant::now();
        s.update(6, vec![(2, Vec::new())], &mut |_| {});
        assert!(t.elapsed() < Duration::from_millis(25), "the game stood: {:?}", t.elapsed());
        assert_eq!(gave.load(Ordering::Relaxed), 10);
        s.leave(&mut |_| {});
        assert_eq!(gave.load(Ordering::Relaxed), 20);
    }

    /// No waking is lost, whenever the other side changes the state: each lost one is a second of standing still (e2e_v1a213b
    /// 2:00: 41.6 s for 413 questions). The seat's work ends at every moment of the engine's thread falling asleep
    #[test]
    fn no_waking_is_lost() {
        let mut s = seat(|e| {
            let t = Instant::now();
            while t.elapsed() < Duration::from_nanos(e.0 as u64 * 100) {
                std::hint::spin_loop();
            }
            ask(|| ());
        });
        let t = Instant::now();
        for i in 0..20_000 {
            s.update(i, vec![(i % 2_000, Vec::new())], &mut |_| {});
        }
        assert!(t.elapsed() < Duration::from_secs(8), "{:?}", t.elapsed());
        s.leave(&mut |_| {});
    }

    /// A panic in a decision ends that event alone: the next is handled, and the engine's thread is not left waiting
    #[test]
    fn a_seat_outlives_a_panic() {
        let n = Arc::new(AtomicU32::new(0));
        let to = n.clone();
        let mut s = seat(move |e| {
            let _d = Think::new(true);
            assert!(e.0 == 0, "a test's panic");
            to.fetch_add(1, Ordering::Relaxed);
        });
        s.update(1, vec![(1, Vec::new())], &mut |_| {});
        s.update(2, vec![(0, Vec::new())], &mut |_| {});
        s.finish(&mut |_| {});
        assert_eq!(n.load(Ordering::Relaxed), 1);
        s.leave(&mut |_| {});
    }

    crate::books! {
        static TOLD: std::cell::RefCell<Vec<i32>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// Seats read what each other wrote in a book, opened inside itself too; a thread that is no seat has its own
    #[test]
    fn seats_share_a_book() {
        TOLD.with(|t| t.borrow_mut().push(-1));
        let seats: Vec<Seat> = (0..4)
            .map(|i| {
                let mut s = seat(move |_| {
                    for k in 0..500 {
                        TOLD.with(|t| t.borrow_mut().push(i * 500 + k));
                    }
                });
                s.update(0, vec![(0, Vec::new())], &mut |_| {});
                s
            })
            .collect();
        for s in seats {
            s.leave(&mut |_| {});
        }
        let read = Arc::new(Mutex::new(0));
        let to = read.clone();
        let mut s = seat(move |_| *to.lock().unwrap() = TOLD.with(|a| TOLD.with(|b| a.borrow().len() + b.borrow().len())));
        s.update(0, vec![(0, Vec::new())], &mut |_| {});
        s.leave(&mut |_| {});
        assert_eq!(*read.lock().unwrap(), 4000);
        assert_eq!(TOLD.with(|t| t.borrow().clone()), [-1]);
    }
}
