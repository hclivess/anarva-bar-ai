//! The AI's clock: what its own work took, as `std::time::Instant` gives it, or, in an offline replay, the CPU time of
//! the replaying thread alone.
//!
//! A replay timed on the wall clock counts whatever else the machine runs at that moment: with the owner's BAR open the
//! same frames ran 7x slower (rs275 replayed to 25:00, 2026-12-03: `memo.back_miss` 1.1 ms a call in one run's
//! slowest frames, 0.15 ms a call over the same minute in the next, 41 frames over 33 ms at 16:00 against none). The
//! thread's cycles (`QueryThreadCycleTime`) count only while it runs; they are turned into time at the rate the
//! counter runs at, measured at start on this thread against the wall clock (`calibrate`). A system setting, not a
//! decision: nothing the AI decides reads it (the frame budget counts looks, `LOOK_MS`), only what it logs it took.
//!
//! The live game keeps the wall clock: there the engine waits for the AI however it is held up.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Cycles a second of the thread counter, as f64 bits; 0 = the wall clock
static RATE: AtomicU64 = AtomicU64::new(0);

#[cfg(windows)]
mod sys {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
    }
    pub fn cycles() -> Option<u64> {
        let mut c = 0u64;
        // SAFETY: the pseudo handle of the calling thread and a valid out pointer
        (unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) } != 0).then_some(c)
    }
}

#[cfg(not(windows))]
mod sys {
    pub fn cycles() -> Option<u64> {
        None
    }
}

/// Time this thread's work by its own cycles from now on (offline replays). The rate is measured over a short spin
/// against the wall clock, the most cycles a second of several tries: a try the system took the thread from counts
/// fewer cycles in its wall time, never more. Without the counter the wall clock stays.
pub fn thread_cpu() -> Option<f64> {
    sys::cycles()?;
    let mut best: f64 = 0.0;
    for _ in 0..5 {
        let (t, c) = (std::time::Instant::now(), sys::cycles()?);
        while t.elapsed() < Duration::from_millis(20) {
            std::hint::spin_loop();
        }
        let (dc, dt) = (sys::cycles()? - c, t.elapsed().as_secs_f64());
        best = best.max(dc as f64 / dt);
    }
    (best > 0.0).then(|| {
        RATE.store(best.to_bits(), Ordering::Relaxed);
        best
    })
}

thread_local! {
    static LAST: Cell<u64> = const { Cell::new(0) };
}

#[derive(Clone, Copy, Debug)]
pub enum Instant {
    Wall(std::time::Instant),
    /// thread cycles, and the rate they run at
    Cpu(u64, f64),
}

impl Instant {
    pub fn now() -> Self {
        let rate = f64::from_bits(RATE.load(Ordering::Relaxed));
        if rate > 0.0 {
            if let Some(c) = sys::cycles() {
                // never back: a thread's cycles only grow, kept so on a counter read across cores
                let c = LAST.with(|l| {
                    let c = c.max(l.get());
                    l.set(c);
                    c
                });
                return Instant::Cpu(c, rate);
            }
        }
        Instant::Wall(std::time::Instant::now())
    }

    pub fn elapsed(&self) -> Duration {
        Self::now() - *self
    }
}

impl std::ops::Sub for Instant {
    type Output = Duration;
    // the thread clock counts ticks at `r` a second: dividing turns them into seconds
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn sub(self, earlier: Instant) -> Duration {
        match (self, earlier) {
            (Instant::Wall(a), Instant::Wall(b)) => a.saturating_duration_since(b),
            (Instant::Cpu(a, r), Instant::Cpu(b, _)) => Duration::from_secs_f64(a.saturating_sub(b) as f64 / r),
            _ => Duration::ZERO,
        }
    }
}
