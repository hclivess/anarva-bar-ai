//! What Anarva says in chat: the words of each remark, and what was said already, so each event is told once.
//!
//! The decisions are the plan's (`army.rs`); here they are only put into words and heard by whom `Brain::chat` says.
//! Nothing here runs on a timer: a remark is made where its event happens, and what is kept is bounded (`Remarks`).
use crate::game::Vec3;
use std::collections::BTreeMap;

/// What was said already
#[derive(Debug, Default)]
pub struct Remarks {
    /// the raiders of the raids we asked help against and the building each went for, while they are on our side (`raids`):
    /// bounded by the enemies known
    raids: BTreeMap<i32, Vec3>,
    /// the largest single kill told of, in metal: the next must beat it, so a game has few (`killed`)
    big: f32,
    /// their commanders dead so far
    coms: usize,
    /// the end of the game was said ("gg")
    over: bool,
}

/// A raider our plan leaves unanswered: which, where, how far it fights to by the next round, and the building of ours it
/// goes for
#[derive(Debug, Clone, Copy)]
pub struct Raider {
    pub id: i32,
    pub pos: Vec3,
    pub reach: f32,
    pub to: Vec3,
}

impl Raider {
    /// Two raiders are of one raid when one fights beside the other, as the hunt counts a pack (`Brain::hunt`), or both go
    /// for the same building: to an ally that is one place to come to (v1a87 replayed, f=5617 and 7717: two Incisors, one
    /// behind the other, for one Bot Lab, were two calls)
    fn beside(&self, o: &Raider) -> bool {
        self.pos.d2(&o.pos) <= self.reach.max(o.reach) || self.to == o.to
    }
}

/// An enemy killed, as the remark on it needs it
#[derive(Debug, Clone, Copy)]
pub struct Kill<'a> {
    pub name: &'a str,
    pub value: f32,
    /// most of its health was shot off by us
    pub ours: bool,
    pub commander: bool,
    /// their commanders whose death ends the game, where it does
    pub ends_at: Option<usize>,
    /// our own commander's worth: what counts as big
    pub com_value: f32,
}

impl Remarks {
    /// The raids to ask help against now, each its raiders' places in `left` (those the plan leaves with no count of ours
    /// that wins). One raid is told once: a raider beside one told of belongs to that raid, also when it comes later. Told
    /// by raider, a pack of nine was nine calls; told each round, one a second. `on_ours` gives the place and reach of a raider
    /// told of while it is still on our side, None once it is dead or gone home: its raid is over, and the next is a new one
    pub fn raids(&mut self, left: &[Raider], on_ours: impl Fn(i32) -> Option<(Vec3, f32)>) -> Vec<Vec<usize>> {
        let mut told: Vec<Raider> = self.raids.iter().filter_map(|(&id, &to)| on_ours(id).map(|(pos, reach)| Raider { id, pos, reach, to })).collect();
        self.raids = told.iter().map(|r| (r.id, r.to)).collect();
        let mut rest: Vec<usize> = (0..left.len()).filter(|&i| !self.raids.contains_key(&left[i].id)).collect();
        // all of `rest` that stand beside one of `pack`, and those beside them in turn
        let gather = |pack: &mut Vec<Raider>, rest: &mut Vec<usize>| -> Vec<usize> {
            let (mut got, mut k) = (Vec::new(), 0);
            while k < pack.len() {
                let p = pack[k];
                rest.retain(|&i| {
                    let beside = p.beside(&left[i]);
                    if beside {
                        got.push(i);
                        pack.push(left[i]);
                    }
                    !beside
                });
                k += 1;
            }
            got
        };
        // the raids told of already take theirs without a word
        gather(&mut told, &mut rest);
        let mut new = Vec::new();
        while !rest.is_empty() {
            let first = rest.remove(0);
            let mut pack = vec![left[first]];
            let mut raid = vec![first];
            raid.extend(gather(&mut pack, &mut rest));
            told.extend(pack);
            new.push(raid);
        }
        self.raids = told.iter().map(|r| (r.id, r.to)).collect();
        new
    }

    /// An enemy killed: what to say of it, if anything. Their last commander, where its death ends the game, is the "gg".
    /// Else only a kill of ours: a commander, or what is worth our own commander and more than any told of before
    pub fn killed(&mut self, k: Kill) -> Option<String> {
        self.coms += k.commander as usize;
        if self.over {
            return None;
        }
        if k.commander && k.ends_at.is_some_and(|n| self.coms >= n) {
            self.over = true;
            return Some("gg, well played! That was fun.".into());
        }
        if !k.ours || !(k.commander || k.value >= k.com_value && k.value > self.big) {
            return None;
        }
        self.big = self.big.max(k.value);
        Some(match k.commander {
            true => format!("One {} down. Nothing personal!", k.name),
            false => format!("Your {} was lovely while it lasted: {} metal, gone xd", k.name, metal(k.value)),
        })
    }

    /// Our own death ends the game for our side: said once
    pub fn lost(&mut self) -> Option<String> {
        (!std::mem::replace(&mut self.over, true)).then(|| "gg wp! You got me this time.".into())
    }
}

/// Metal in whole numbers. None is "0": an empty sum of floats is -0.0, and a remark said "-0 lost" (v1a87)
pub fn metal(x: f32) -> String {
    whole(x).to_string()
}

/// Metal as it is said: compared as whole numbers too, so no remark calls two equal numbers better or worse
fn whole(x: f32) -> i64 {
    x.round() as i64
}

/// A number of things: "1 bomber", "3 bombers"
fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// Units by kind, as the game calls them: "2 Pawn, 1 Tick"
pub fn units<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    let mut by: Vec<(&str, usize)> = Vec::new();
    for n in names {
        match by.iter_mut().find(|x| x.0 == n) {
            Some(x) => x.1 += 1,
            None => by.push((n, 1)),
        }
    }
    by.iter().map(|(h, n)| format!("{n} {h}")).collect::<Vec<_>>().join(", ")
}

/// A place as a player finds it on the minimap: which ninth of the map, then the map's own numbers
pub fn place(p: Vec3, map: (f32, f32)) -> String {
    let third = |x: f32, size: f32| ((3.0 * x / size.max(1.0)) as i32).clamp(0, 2) as usize;
    let at = match (["top", "middle", "bottom"][third(p.z, map.1)], ["left", "", "right"][third(p.x, map.0)]) {
        ("middle", "") => "the middle".to_string(),
        ("middle", side) => format!("the {side}"),
        (row, "") => format!("the {row}"),
        (row, side) => format!("the {row} {side}"),
    };
    format!("{at} ({:.0},{:.0})", p.x, p.z)
}

/// Our attack as it goes: what at, where, with how many, and its forecast. `target` None: nothing known by kind there
pub fn attack(n: usize, target: Option<&str>, place: &str, worth: f32, loss: f32) -> String {
    let what = target.map_or(String::new(), |t| format!("their {t} at "));
    format!(
        "Attacking {what}{place} with {}: I expect to kill about {} metal and lose {}.",
        count(n, "unit"),
        metal(worth.max(0.0)),
        metal(loss.max(0.0))
    )
}

/// A raid of ours as it goes: with whom and where to
pub fn raid(units: &str, place: &str) -> String {
    format!("Raiding with {units} toward {place}.")
}

/// Our bombers as they go: how many, at what and where, and the run's forecast
pub fn bombers(n: usize, target: &str, place: &str, worth: f32, loss: f32) -> String {
    format!("Sending {} at their {target} at {place}: worth {} metal, expecting to lose {}.", count(n, "bomber"), metal(worth), metal(loss))
}

/// A raid the plan has no answer to: who raids what of ours, and where
pub fn help(units: &str, ours: &str, place: &str) -> String {
    format!("Need help! {units} going for my {ours} at {place}, more than I can stop.")
}

/// An attack closed against its forecast: `did` killed for `dead` lost, where `worth` for `loss` was expected. Better or
/// worse is what it left us, killed less lost, against what the forecast left: read by the killed alone, one that killed
/// a little less for far less lost was called worse. A trade won by less than forecast is told as won: v1a87 11:36, 59
/// killed for 26 lost against 140 for 29, was said to have gone "worse than I expected" and read as a loss. A dunk, more killed than forecast
/// and than lost, gets a word of the kind 1v1 winners say mid-game (`tools/chat_study.py winners`, 110 demos: "c00ked",
/// "worth", "gogo", "xd"; the winners' talk is short and light); a forecast that missed is said as plainly as in the log
/// (owner, 2026-12-21: "trash talk the opponent a bit when you dunk on him, study best players chats")
pub fn closed(did: f32, dead: f32, worth: f32, loss: f32) -> String {
    let (did, dead, worth, loss) = (whole(did), whole(dead), whole(worth), whole(loss));
    let (left, meant) = (did - dead, worth - loss);
    if did >= worth && left >= meant && left > 0 {
        return match dead {
            0 => format!("worth. {did} metal of yours for none of mine xd"),
            _ => format!("c00ked. {did} metal of yours for {dead} of mine (I expected {worth} for {loss})."),
        };
    }
    let how = match left.cmp(&meant) {
        std::cmp::Ordering::Greater => "went better than",
        std::cmp::Ordering::Equal => "went as",
        std::cmp::Ordering::Less if left > 0 => "paid off, but less than",
        std::cmp::Ordering::Less => "went worse than",
    };
    format!("That attack {how} I expected: {did} killed for {dead} lost, against {worth} for {loss}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A raider at x, fighting to 100 round it, for the building nearest to its thousand
    fn at(id: i32, x: f32) -> Raider {
        Raider { id, pos: Vec3::new(x, 0.0, 0.0), reach: 100.0, to: Vec3::new((x / 1000.0).floor(), 0.0, 0.0) }
    }

    /// Nothing lost is "0", never "-0" (v1a87); an empty sum is -0.0
    #[test]
    fn nothing_lost_is_plain_zero() {
        let none: f32 = Vec::<f32>::new().into_iter().sum();
        for x in [none, -0.0, -0.3, 0.3] {
            assert_eq!(metal(x), "0");
        }
        assert_eq!(metal(-12.4), "-12");
        assert_eq!(metal(1234.6), "1235");
        for (did, worth, loss) in [(-0.0, 500.0, 100.0), (300.0, 500.0, 400.0), (600.0, 500.0, 100.0)] {
            assert!(!closed(did, none, worth, loss).contains("-0"));
        }
        assert!(!bombers(1, "Metal Extractor", "the left (1,2)", 60.0, none).contains("-0"));
        assert!(!attack(3, None, "the left (1,2)", none, none).contains("-0"));
    }

    /// Better and worse are what the attack left against what it was to leave 
    #[test]
    fn an_attack_is_called_what_it_was() {
        assert!(closed(700.0, 100.0, 800.0, 600.0).contains("better than I expected"));
        assert!(closed(300.0, 500.0, 800.0, 200.0).contains("worse than I expected"));
        // v1a87 11:36: a trade won, by less than forecast
        assert!(closed(59.0, 26.0, 140.0, 29.0).contains("paid off, but less than I expected"));
        // more killed than forecast, but far more lost: no dunk
        assert!(closed(900.0, 950.0, 800.0, 100.0).contains("worse than I expected"));
        assert!(!closed(900.0, 800.0, 800.0, 100.0).starts_with("c00ked"));
        assert!(closed(800.2, 599.9, 799.8, 600.1).starts_with("c00ked"));
        assert!(closed(100.0, 0.0, 200.0, 100.0).contains("went as I expected"));
        assert!(closed(900.0, 0.0, 800.0, 100.0).starts_with("worth."));
        assert!(closed(900.0, 100.0, 800.0, 100.0).starts_with("c00ked."));
    }

    /// One raid, one call: not again each round, nor for each of its raiders; another place or a later raid is a new one
    #[test]
    fn help_is_asked_once_a_raid() {
        let mut r = Remarks::default();
        let now = [at(1, 0.0), at(2, 90.0), at(3, 180.0), at(9, 5000.0)];
        let on = |all: Vec<Raider>| move |id: i32| all.iter().find(|x| x.id == id).map(|x| (x.pos, x.reach));
        assert_eq!(r.raids(&now, on(now.to_vec())), vec![vec![0, 1, 2], vec![3]]);
        assert!(r.raids(&now, on(now.to_vec())).is_empty(), "the same raid the next round");
        // one more comes to the first raid
        let more = [at(1, 0.0), at(4, 50.0)];
        assert!(r.raids(&more, on([&now[..], &more[..]].concat())).is_empty(), "a newcomer beside it");
        // one far behind, for the same building
        assert!(r.raids(&[at(5, 800.0)], on(now.to_vec())).is_empty(), "another for the same building");
        // answered for a round, still there: no second call
        assert!(r.raids(&[], on(now.to_vec())).is_empty());
        assert!(r.raids(&now, on(now.to_vec())).is_empty());
        // all dead or gone home: nothing is kept, and the next raid is told
        assert!(r.raids(&[], |_| None).is_empty());
        assert!(r.raids.is_empty());
        assert_eq!(r.raids(&now[..1], |_| None), vec![vec![0]]);
    }

    /// A kill of theirs: a building worth our commander, by us
    fn kill(value: f32) -> Kill<'static> {
        Kill { name: "Fusion Reactor", value, ours: true, commander: false, ends_at: Some(2), com_value: 3000.0 }
    }

    /// Only big kills of ours, each bigger than the last told of
    #[test]
    fn a_big_kill_is_told_once() {
        let mut r = Remarks::default();
        assert!(r.killed(kill(2999.0)).is_none(), "small");
        assert!(r.killed(Kill { ours: false, ..kill(5000.0) }).is_none(), "not ours");
        assert!(r.killed(kill(5000.0)).is_some_and(|l| l.contains("Fusion Reactor") && l.contains("5000")));
        assert!(r.killed(kill(5000.0)).is_none(), "no bigger than the last");
        assert!(r.killed(kill(9000.0)).is_some());
    }

    /// "gg" comes with their last commander, or with ours, and once; where a commander's death ends nothing, never so
    #[test]
    fn gg_is_said_once_at_the_end() {
        let com = Kill { name: "Armada Commander", commander: true, ..kill(3000.0) };
        let mut r = Remarks::default();
        assert!(r.killed(com).is_some_and(|l| !l.contains("gg")), "one of two is left");
        assert!(r.killed(Kill { ours: false, ..com }).is_some_and(|l| l.contains("gg")));
        assert!(r.killed(com).is_none() && r.lost().is_none());
        let mut r = Remarks::default();
        assert!(r.lost().is_some_and(|l| l.contains("gg")));
        assert!(r.lost().is_none() && r.killed(com).is_none());
        let mut r = Remarks::default();
        for _ in 0..3 {
            assert!(r.killed(Kill { ends_at: None, ..com }).is_none_or(|l| !l.contains("gg")));
        }
    }

    /// The names and the place stand in every remark, one unit is one
    #[test]
    fn remarks_name_what_and_where() {
        let map = (9000.0, 9000.0);
        assert_eq!(place(Vec3::new(100.0, 0.0, 100.0), map), "the top left (100,100)");
        assert_eq!(place(Vec3::new(4500.0, 0.0, 4500.0), map), "the middle (4500,4500)");
        assert_eq!(place(Vec3::new(9000.0, 0.0, 4500.0), map), "the right (9000,4500)");
        assert_eq!(place(Vec3::new(4500.0, 0.0, 9100.0), map), "the bottom (4500,9100)");
        assert_eq!(units(["Pawn", "Tick", "Pawn"]), "2 Pawn, 1 Tick");
        assert_eq!(
            attack(1, Some("Bot Lab"), "the left (1,2)", 500.0, 100.0),
            "Attacking their Bot Lab at the left (1,2) with 1 unit: I expect to kill about 500 metal and lose 100."
        );
        assert!(attack(4, None, "the left (1,2)", 1.0, 1.0).starts_with("Attacking the left (1,2) with 4 units:"));
        assert!(bombers(1, "Radar Tower", "the left (1,2)", 1.0, 1.0).starts_with("Sending 1 bomber at their Radar Tower at"));
        let h = help("3 Grunt", "Metal Extractor", "the top (1,2)");
        assert!(h.contains("3 Grunt") && h.contains("Metal Extractor") && h.contains("the top (1,2)"));
    }
}
