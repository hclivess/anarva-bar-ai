//! Layer 1 of the brain (docs/wiki/architecture.md): what the AI has worked out or been told, kept with the one reason it
//! is let go.
//!
//! A fact is asked again only for a named reason (CLAUDE.md §3). Each kept answer is a `Memo` declared with its
//! `Forget`: never (the ground, a spot, a def's walk), at each engine update (what a decision weighs: an order given on
//! any frame of an update acts no sooner than its end), at each frame, or once it is no longer in use. The memo applies
//! that reason itself, so a use can't forget to: before, each of the brain's ~40 caches wrote its own check of its stamp,
//! and three wrote their own copy of the "in use" trim.
//!
//! A memo is a lookup: no decision walks one in order, so it hashes by `det::FxMap` (fixed, cheap on small keys).

use std::cell::RefCell;
use std::hash::Hash;

use crate::det::FxMap;

/// Why a kept answer is let go
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forget {
    /// never by time: a fact of the map, a def, the ground (let go only by name: `retain`, when a building lands near it)
    Never,
    /// at each engine update (`Brain::memo_period`, held while a pick is cut so the pick weighs one game): what a
    /// decision weighs, since an order given on any frame of an update acts no sooner than its end
    Update,
    /// at each frame the world is read (`Brain::epoch`)
    Frame,
    /// at each new stamp of the inputs the owner gives (an income, the units landed)
    Stamp,
    /// at each piece of news a builder's pick reads (`Brain::news`, `spot_news_key`: our extractors, towers and labs, the
    /// claims on them, the enemies known, the economy's class - changed since the last fresh pick): what every pick weighs alike, such
    /// as a lab's constructor over every spot, is the same answer until then. Forgotten at each update, it was worked
    /// out again for each builder's pick: 1,598 constructor values over 105,437 spot holds for 186 picks (sim d12,
    /// vs113 tape, 12:00). No sooner than 10 s after the last, unless our constructors changed (`econ::news_due`)
    News,
    /// once a 10 s round (`Brain::plant_round`): what a plant is worth to a builder choosing one
    Round,
    /// at each piece of that news but the claims (`Brain::spot_news`): what one spot is worth to a new constructor, its
    /// hold and its value at a lab's walk. A claim takes its spot out of the open spots each call reads before its cache,
    /// and changes no other spot's worth; forgotten at every claim, each builder's pick wiped every spot's value for the
    /// next (v1a02 replayed 19:00: 81 of 85 news were claims, `cv.hold=38778` and `cv.line=38778` calls a game minute)
    SpotNews,
    /// at each piece of news a spot's hold reads (`Brain::hold_news`, `hold_news_key`): their armed units known and our
    /// armed buildings. The hold is keyed by the raid that comes, so a new raid is a new key, not news; the extractors,
    /// labs, the metal's class, the raiders' hits on us, our plan's clock and army reach the spot only through that raid
    /// or outside the hold (`plan_held`). Forgotten at every spot news, 6 of 10 were none of its inputs and every spot's
    /// hold was worked out again: 357 spot news in 21 minutes (foes 107, hit 88, extractors 58, metal class 30, our
    /// armed 30, plan's army 19, clock 11, labs 4), 100-170 holds each (v1a42 replayed to 21:00)
    HoldNews,
    /// once the constructors' spot values are worked out again whole after a spot news (`Brain::con_news`,
    /// `Brain::spot_refresh`): what a new constructor is worth at a spot, and the hold it reads there. Until then the last
    /// whole set stands
    ConNews,
    /// kept while in use, across updates (`Brain::period`): once the store holds twice what it held after its last trim,
    /// what was not asked at the update just before the new one is let go (anything that grows without limit is
    /// unacceptable: owner, 2026-12-02). `turn_keeping` says which entries stay whatever their use (a field to a spot:
    /// the spots are a fact of the map)
    Unused,
}

struct Inner<K, V> {
    stamp: i64,
    /// what the store held after its last trim (`Forget::Unused`); 0 until the first new stamp
    base: usize,
    map: FxMap<K, (V, i64)>,
}

pub struct Memo<K, V> {
    pub name: &'static str,
    pub forget: Forget,
    m: RefCell<Inner<K, V>>,
}

impl<K: Hash + Eq, V> Memo<K, V> {
    /// An empty memo named `name` (for the logs and checks that count it), letting its answers go by `forget`
    pub fn new(name: &'static str, forget: Forget) -> Self {
        Memo {
            name,
            forget,
            m: RefCell::new(Inner {
                // as the stamps start (frame 0, update 0): a first use at 0 finds the memo as it was made
                stamp: 0,
                base: 0,
                map: FxMap::default(),
            }),
        }
    }

    /// Bring the memo to `stamp` (ignored by `Never`): an `Update`, `Frame` or `Stamp` memo starts again, an `Unused` one
    /// trims when it has doubled, keeping what `keep` (made only then) holds
    pub fn turn_keeping<F: Fn(&K) -> bool>(&self, stamp: i64, keep: impl FnOnce() -> F) {
        let mut i = self.m.borrow_mut();
        if self.forget == Forget::Never || i.stamp == stamp {
            return;
        }
        match self.forget {
            Forget::Update | Forget::Frame | Forget::Stamp | Forget::News | Forget::Round | Forget::SpotNews | Forget::ConNews | Forget::HoldNews => i.map.clear(),
            Forget::Unused => {
                if i.base == 0 {
                    i.base = i.map.len();
                } else if i.map.len() > 2 * i.base {
                    let keep = keep();
                    i.map.retain(|k, v| v.1 >= stamp - 1 || keep(k));
                    i.base = i.map.len().max(1);
                }
            }
            Forget::Never => {}
        }
        i.stamp = stamp;
    }

    /// Bring the memo to `stamp` as `turn_keeping` does, with nothing held back from an `Unused` trim
    pub fn turn(&self, stamp: i64) {
        self.turn_keeping(stamp, || |_: &K| false);
    }

    /// The answer kept for `k` at `stamp`, its use marked
    pub fn get(&self, stamp: i64, k: &K) -> Option<V>
    where
        V: Clone,
    {
        self.turn(stamp);
        self.peek(k)
    }

    /// The answer kept for `k` at the stamp the memo holds, its use marked (after a `turn`)
    pub fn peek(&self, k: &K) -> Option<V>
    where
        V: Clone,
    {
        let mut i = self.m.borrow_mut();
        let s = i.stamp;
        i.map.get_mut(k).map(|v| {
            v.1 = s;
            v.0.clone()
        })
    }

    /// The answer kept for `k`, no use marked (as `has`: a question about the memo, not a use of it)
    pub fn peek_quiet(&self, k: &K) -> Option<V>
    where
        V: Clone,
    {
        self.m.borrow().map.get(k).map(|v| v.0.clone())
    }

    /// Whether an answer is kept for `k` (no stamp turned, no use marked: a question about the memo, not a use of it)
    pub fn has(&self, k: &K) -> bool {
        self.m.borrow().map.contains_key(k)
    }

    /// Keep `v` for `k`, at the stamp the last `get` brought the memo to
    pub fn put(&self, k: K, v: V) {
        let mut i = self.m.borrow_mut();
        let s = i.stamp;
        i.map.insert(k, (v, s));
    }

    /// Let go of what `f` says can have changed (a building landed near it: `Brain::forget_ground`)
    pub fn retain(&self, mut f: impl FnMut(&K, &V) -> bool) {
        self.m.borrow_mut().map.retain(|k, v| f(k, &v.0));
    }

    /// Let go of every kept answer at once, whatever the memo's `Forget` (its stamp and trim base stay)
    pub fn clear(&self) {
        self.m.borrow_mut().map.clear();
    }

    /// Change places with `o`, stamps and all: a set worked out beside the one in use takes its place whole
    pub fn swap(&self, o: &Self) {
        self.m.swap(&o.m);
    }

    /// How many answers are kept (no stamp turned, no use marked)
    pub fn len(&self) -> usize {
        self.m.borrow().map.len()
    }

    /// Whether no answer is kept
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// the stamp the memo holds now
    pub fn stamp(&self) -> i64 {
        self.m.borrow().stamp
    }

    /// every key kept (for a question over the whole memo, e.g. the move types it holds); its order is the hash's
    pub fn keys(&self) -> Vec<K>
    where
        K: Clone,
    {
        self.m.borrow().map.keys().cloned().collect()
    }
}

/// A stamp of any shape (a tuple of incomes, counts) turned into the count of its changes, the `i64` a `Forget::Stamp`
/// memo turns by
pub struct Gen<S> {
    last: std::cell::Cell<(S, i64)>,
}

impl<S: Copy + PartialEq + Default> Default for Gen<S> {
    /// Generation 0 at the stamp's default value: a first `of` with that value is 0, any other is 1
    fn default() -> Self {
        Gen {
            last: std::cell::Cell::new((S::default(), 0)),
        }
    }
}

impl<S: Copy + PartialEq> Gen<S> {
    /// the generation of `s`: the last one while `s` is the stamp last seen, the next one when it moved
    pub fn of(&self, s: S) -> i64 {
        let (l, g) = self.last.get();
        if l == s {
            return g;
        }
        self.last.set((s, g + 1));
        g + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An `Update` memo keeps an answer within its stamp and holds nothing once the stamp moves
    #[test]
    fn stamp_forgets_at_a_new_stamp() {
        let m: Memo<i32, i32> = Memo::new("t", Forget::Update);
        assert_eq!(m.get(1, &5), None);
        m.put(5, 50);
        assert_eq!(m.get(1, &5), Some(50));
        assert_eq!(m.get(2, &5), None);
        assert!(m.is_empty());
    }

    /// `Gen::of` moves on only when the stamp differs from the last one seen, including a move back to an earlier value
    #[test]
    fn gen_counts_changes() {
        let g: Gen<(u32, u32)> = Gen::default();
        assert_eq!(g.of((0, 0)), 0);
        assert_eq!(g.of((1, 0)), 1);
        assert_eq!(g.of((1, 0)), 1);
        assert_eq!(g.of((0, 0)), 2);
    }

    /// A `Never` memo keeps its answer whatever stamp it is asked at
    #[test]
    fn never_keeps_across_stamps() {
        let m: Memo<i32, i32> = Memo::new("t", Forget::Never);
        m.put(1, 10);
        assert_eq!(m.get(7, &1), Some(10));
        assert_eq!(m.get(9, &1), Some(10));
    }

    /// An `Unused` memo trims only once it holds more than twice its base, and then keeps what the stamp before was asked
    /// or given
    #[test]
    fn unused_trims_when_doubled() {
        let m: Memo<i32, i32> = Memo::new("t", Forget::Unused);
        m.get(1, &0);
        for k in 0..4 {
            m.put(k, k);
        }
        // the first new stamp sets the base (4)
        m.get(2, &0);
        for k in 4..9 {
            m.put(k, k);
        }
        // 9 > 2*4: what stamp 2 didn't ask goes, but 0 was asked at 2 and 4..9 put at 2
        assert_eq!(m.get(3, &100), None);
        assert_eq!(m.len(), 6);
        assert_eq!(m.get(3, &0), Some(0));
        assert_eq!(m.get(3, &1), None);
    }

    /// An `Unused` trim keeps an entry `keep` holds even when no stamp used it
    #[test]
    fn unused_keeps_what_keep_holds() {
        let m: Memo<i32, i32> = Memo::new("t", Forget::Unused);
        m.get(1, &0);
        m.put(0, 0);
        m.get(2, &0);
        for k in 1..4 {
            m.put(k, k);
        }
        m.put(-1, -1);
        let keep = |k: &i32| *k < 0;
        // a stamp with no use of 1..4: they go, -1 stays by `keep`
        m.turn_keeping(3, || keep);
        m.turn_keeping(4, || keep);
        assert!(m.has(&-1));
    }
}
