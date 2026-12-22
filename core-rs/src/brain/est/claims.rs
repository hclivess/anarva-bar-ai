//! How fast the other side takes metal spots, before we see it: our own pace, corrected by what our looks found.
//!
//! `Brain::pass` walks their builders from spot to spot (`com_chain`); this file answers its two money questions: when a
//! claim is paid for (`Pace::paid_when`), and how eagerly they expand next to us (`eager`). Read as today's share of our
//! metal over the whole walk from 0:00, their extractors read 28 at 6:00 against 9 true once ours grew faster (sims
//! lg_0-7, 2026-12-22: their income 2.5x the truth at 6:00-9:00, `runs/sim/inc_close.py`), and the army we feared with it.

/// Our own metal put into extractors over the game: at each change (seconds, metal put in by then, metal earned by
/// then, the start's store in it). A share of what was EARNED, not of what was spent: our first building done is an
/// extractor, and a share of the spent read 1.0 for the first minute.
#[derive(Clone, Debug, Default)]
pub struct Pace {
    steps: Vec<(f32, f32, f32)>,
}

impl Pace {
    /// Our metal in extractors is `spent` at second `t`, out of `earned`: a step is kept when `spent` changed. No more
    /// steps than `most` (the map's spots): past it every second one goes, the newest kept.
    pub fn told(&mut self, t: f32, spent: f32, earned: f32, most: usize) {
        if self.steps.last().map_or(spent > 0.0, |l| l.1 != spent) {
            self.steps.push((t, spent, earned));
        }
        if self.steps.len() > most.max(2) {
            let n = self.steps.len();
            let mut i = 0;
            self.steps.retain(|_| {
                i += 1;
                (n - i) % 2 == 0
            });
        }
    }

    /// How many changes of our share are kept: a new one is a reason to fit `eager` again (`their_eager`'s key).
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether none of our extractors has been paid for yet: nothing of ours to read theirs off.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The share of our metal in extractors now, `earned` by now.
    pub fn share(&self, earned: f32) -> f32 {
        self.steps.last().map_or(1.0, |l| (l.1 / earned.max(f32::EPSILON)).min(1.0))
    }

    /// The least of our shares over the game, at the steps and now.
    fn least(&self, earned: f32) -> f32 {
        self.steps.iter().map(|s| (s.1 / s.2.max(f32::EPSILON)).min(1.0)).fold(self.share(earned), f32::min)
    }

    /// The first second from `t` on when they have put `need` metal into extractors, earning `rate` a second on top of
    /// `has` earned by `t`: `eager` times the share we had put in at that same second. `now` and `earned` are ours.
    /// Infinite when that is not by `now` (what we will put in later is not known, and no claim past now is asked).
    ///
    /// The share is ours AT that second, never today's: our share falls as labs and fighters take the metal (theirs too,
    /// .20 at 4:00 to .07 at 12:00, sim sh_3), and today's applied from 0:00 took back claims they had long made.
    #[allow(clippy::too_many_arguments)]
    pub fn paid_when(&self, eager: f32, t: f32, has: f32, rate: f32, need: f32, now: f32, earned: f32) -> f32 {
        if self.steps.is_empty() {
            // none of ours stands yet: nothing of ours to read theirs off, all their metal can go into it
            let x = t + (need - has).max(0.0) / rate.max(f32::EPSILON);
            return if x <= now { x } else { f32::INFINITY };
        }
        // before our first extractor stood we were building it: that step's share holds from the start
        let first = self.steps.partition_point(|s| s.0 <= t).saturating_sub(1);
        for i in first..self.steps.len() {
            let (at, spent, e0) = self.steps[i];
            let (end, e1) = self.steps.get(i + 1).map_or((now.max(at), earned.max(e0)), |n| (n.0, n.2));
            let from = if i == first { t } else { at };
            if from > now {
                break;
            }
            // our earnings between two steps run straight
            let q = if end > at { (e1 - e0).max(0.0) / (end - at) } else { 0.0 };
            let ours = (e0 + q * (from - at).max(0.0)).max(f32::EPSILON);
            let theirs = has + rate * (from - t);
            // all they earn is the most they can put in
            let k = (eager * spent).min(ours);
            if k * theirs >= need * ours {
                return from;
            }
            // k * (theirs + rate x) = need * (ours + q x)
            let gain = k * rate - need * q;
            if gain > 0.0 {
                let x = from + (need * ours - k * theirs) / gain;
                if x <= end {
                    return x;
                }
            }
        }
        f32::INFINITY
    }

    /// The most `eager` that says anything: all their metal into extractors at every second of the game.
    pub fn most_eager(&self, earned: f32) -> f32 {
        1.0 / self.least(earned).max(f32::EPSILON)
    }
}

/// What we know of one spot, as a check on their walk: the frame it holds for and whether they had taken it by then.
/// `looked` is our last look at it (0: none), `standing` and `killed` when an extractor of theirs there was first known,
/// one that stands and one we killed. None when nothing was looked at or known.
///
/// One we killed was a claim they made: the empty spot is our doing and says nothing of a slow pace (sim lk_3: killed at
/// 2:29, looked at 2:32, read as never taken). An empty spot with none ever known there says they had not come.
pub fn look(looked: i32, standing: Option<i32>, killed: Option<i32>) -> Option<(i32, bool)> {
    let known = match (standing, killed) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    let t = if looked > 0 { looked } else { known? };
    Some((t, known.is_some()))
}

/// How eagerly they take spots next to us: the factor nearest 1 (they do as we did) at which the walk has as many of the
/// spots we looked at taken as we saw taken. `pred(k)` counts those, never falling as `k` grows; `most` bounds it.
///
/// A look at a spot the walk says is taken closes the forecast: at 6:00 it had 19 of 49 spots looked at taken, 4 were
/// (sims sh_0-6), and an empty spot only moved that one claim to later. With none looked at both are 0 and it stays 1.
pub fn eager(pred: impl Fn(f32) -> usize, seen: usize, most: f32) -> f32 {
    let p1 = pred(1.0);
    if p1 == seen {
        return 1.0;
    }
    let more = p1 < seen;
    // more seen than any pace could have reached by its walk: the least pace that gets as many as can be
    let goal = if more { seen.min(pred(most.max(1.0))) } else { seen };
    if more && goal <= p1 {
        return 1.0;
    }
    let (mut lo, mut hi) = if more { (1.0, most.max(1.0)) } else { (0.0, 1.0) };
    // halved until no number lies between the two
    loop {
        let mid = (lo + hi) / 2.0;
        if mid <= lo || mid >= hi {
            break;
        }
        if if more { pred(mid) >= goal } else { pred(mid) > goal } {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    if more { hi } else { lo }
}

#[cfg(test)]
mod claims_tests {
    use super::*;

    /// claims of 73 metal each paid by `now`, their income 2 + 2 a claim, no walk between them
    fn claims(p: &Pace, k: f32, now: f32, earned: f32) -> Vec<f32> {
        let (mut t, mut has, mut rate, mut out) = (0.0f32, 1000.0f32, 2.0f32, vec![]);
        loop {
            let at = p.paid_when(k, t, has, rate, 73.0 * (out.len() + 1) as f32, now, earned);
            if at > now || out.len() > 200 {
                return out;
            }
            has += rate * (at - t);
            t = at;
            rate += 2.0;
            out.push(t);
        }
    }

    /// our share of a won game's opening: up to .25 at 5:00, then down as labs and fighters take the metal
    fn ours() -> Pace {
        let mut p = Pace::default();
        for (t, spent, earned) in [(30.0, 73.0, 1050.0), (120.0, 219.0, 1400.0), (300.0, 700.0, 3000.0)] {
            p.told(t, spent, earned, 77);
        }
        p
    }

    /// A claim they made by 5:00 stays made when our share falls later (today's share from 0:00 took it back).
    #[test]
    fn a_claim_once_made_is_not_taken_back() {
        let p = ours();
        let at5 = claims(&p, 1.0, 300.0, 3000.0);
        let mut later = p.clone();
        later.told(700.0, 773.0, 15000.0, 77);
        let at12: Vec<f32> = claims(&later, 1.0, 720.0, 15600.0).into_iter().filter(|&t| t <= 300.0).collect();
        assert!(at5.len() >= 3, "{at5:?}");
        assert_eq!(at5.len(), at12.len(), "{at5:?} {at12:?}");
    }

    /// Spots said taken and seen empty slow the walk; the looks agree with it afterwards.
    #[test]
    fn empty_spots_slow_them() {
        let p = ours();
        let pred = |k: f32| claims(&p, k, 300.0, 3000.0).len();
        let one = pred(1.0);
        assert!(one > 2);
        let k = eager(pred, 2, p.most_eager(3000.0));
        assert!(k < 1.0 && pred(k) <= 2, "k={k} {}", pred(k));
        // and no slower than the looks ask
        assert!(pred(k * 1.01) > 2);
    }

    /// The opposite: more seen taken than our own pace says, and they are read as faster than us.
    #[test]
    fn a_faster_side_is_read_faster() {
        let p = ours();
        let pred = |k: f32| claims(&p, k, 300.0, 3000.0).len();
        let want = pred(1.0) + 2;
        let k = eager(pred, want, p.most_eager(3000.0));
        assert!(k > 1.0 && pred(k) >= want, "k={k}");
    }

    /// An extractor we killed was a claim of theirs, though the spot is empty at our look (sim lk_3, (6800,752)).
    #[test]
    fn a_killed_extractor_was_a_claim() {
        assert_eq!(look(4560, None, Some(3000)), Some((4560, true)));
        assert_eq!(look(0, None, Some(3000)), Some((3000, true)));
        // built again after the kill: one claim, from the first
        assert_eq!(look(0, Some(9000), Some(3000)), Some((3000, true)));
    }

    /// The opposite: an empty spot where none of theirs was ever known still says they had not come.
    #[test]
    fn an_empty_spot_is_no_claim() {
        assert_eq!(look(4560, None, None), Some((4560, false)));
        assert_eq!(look(4560, Some(3000), None), Some((4560, true)));
        assert_eq!(look(0, None, None), None);
    }

    /// Nothing looked at: they are read as doing what we do.
    #[test]
    fn no_look_no_change() {
        assert_eq!(eager(|_| 0, 0, 5.0), 1.0);
    }

    /// The steps stay within the map's spots and keep the newest.
    #[test]
    fn steps_are_bounded() {
        let mut p = Pace::default();
        for i in 1..500 {
            p.told(i as f32, i as f32, 1000.0, 20);
            assert!(p.len() <= 20);
        }
        assert_eq!(p.steps.last().unwrap().1, 499.0);
    }
}
