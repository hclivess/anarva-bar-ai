//! What Anarva says in chat: the words of each remark, and what was said already, so each event is told once.
//!
//! The decisions are the plan's (`army.rs`); here they are only put into words and heard by whom `Brain::chat` says.
//! They are a player's words, short and with no figures: what a fight was forecast to trade and what it did trade stand in
//! the log (`[ANV-RAIDB]`, `[ANV-BOMB]`, `[ANV-SENT]`). Owner, 2026-12-24, of "I expect to kill about 156 metal and lose
//! 191": "what are those comments? how much metal was traded? you are a fucking nerd, fix it".
//! Nothing here runs on a timer: a remark is made where its event happens, and what is kept is bounded (`Remarks`).
use crate::game::Vec3;
use std::collections::BTreeMap;

/// What was said already
#[derive(Debug, Default)]
pub struct Remarks {
    /// big kills told of so far: the next line of `big_kill`
    bigs: usize,
    /// the raiders of the raids we asked help against and the building each went for, while they are on our side (`raids`):
    /// bounded by the enemies known
    raids: BTreeMap<i32, Vec3>,
    /// the largest single kill told of, in metal: the next must beat it, so a game has few (`killed`)
    big: f32,
    /// the most an attack of ours told of left us, killed less lost: the next must beat it (`won`)
    trade: f32,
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
            false => {
                self.bigs += 1;
                big_kill(&k.name, self.bigs - 1)
            }
        })
    }

    /// A goal closed: `did` killed for `dead` lost, where `worth` for `loss` was expected. A word only on a dunk: more
    /// killed than forecast and than lost, by no less than our own commander's worth (`com_value`, what counts as big in
    /// `killed`), and more left to us than by any told of before. One that went as planned or badly is closed in the log
    /// alone. The words are of the kind 1v1 winners say mid-game (`tools/chat_study.py winners`, 110 demos: "c00ked",
    /// "worth", "gogo", "xd"; owner, 2026-12-21: "trash talk the opponent a bit when you dunk on him, study best players
    /// chats")
    pub fn won(&mut self, did: f32, dead: f32, worth: f32, loss: f32, com_value: f32) -> Option<String> {
        let left = did - dead;
        if self.over || did < worth || left < worth - loss || did < com_value || left <= self.trade {
            return None;
        }
        self.trade = left;
        Some(if dead > 0.0 { "c00ked xd" } else { "worth. didn't lose a single one xd" }.into())
    }

    /// Our own death ends the game for our side: said once
    pub fn lost(&mut self) -> Option<String> {
        (!std::mem::replace(&mut self.over, true)).then(|| "gg wp! You got me this time.".into())
    }
}

/// Units by kind as a player says them: "a Pawn", "2 Pawns and a Tick"; of more than two kinds, "a mixed group"
pub fn units<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    let mut by: Vec<(&str, usize)> = Vec::new();
    for n in names {
        match by.iter_mut().find(|x| x.0 == n) {
            Some(x) => x.1 += 1,
            None => by.push((n, 1)),
        }
    }
    let some = |&(name, n): &(&str, usize)| match n {
        1 if name.starts_with(['A', 'E', 'I', 'O', 'U']) => format!("an {name}"),
        1 => format!("a {name}"),
        _ => format!("{n} {name}s"),
    };
    match &by[..] {
        [] => "something".into(),
        [a] => some(a),
        [a, b] => format!("{} and {}", some(a), some(b)),
        _ => "a mixed group".into(),
    }
}

/// What a player calls a building or unit in chat: an extractor is a "mex", a commander a "com", the rest by its name
pub fn called(d: &crate::defs::Def) -> &str {
    if d.is_mex() {
        "mex"
    } else if d.commander {
        "com"
    } else {
        d.human.as_str()
    }
}

/// A place as a player says it: which ninth of the map ("top left", "middle", "right side")
pub fn place(p: Vec3, map: (f32, f32)) -> String {
    let third = |x: f32, size: f32| ((3.0 * x / size.max(1.0)) as i32).clamp(0, 2) as usize;
    match (["top", "middle", "bottom"][third(p.z, map.1)], ["left", "", "right"][third(p.x, map.0)]) {
        ("middle", "") => "middle".to_string(),
        ("middle", side) => format!("{side} side"),
        (row, "") => row.to_string(),
        (row, side) => format!("{row} {side}"),
    }
}

/// A colour as a player calls it; None for none told (0, 0, 0)
pub fn colour([r, g, b]: [i32; 3]) -> Option<String> {
    let (hi, lo) = (r.max(g).max(b) as f32, r.min(g).min(b) as f32);
    if hi <= 0.0 {
        return None;
    }
    let (r, g, b, d) = (r as f32, g as f32, b as f32, hi - lo);
    if d < 0.12 * hi {
        return Some(if hi > 200.0 { "white" } else if hi > 60.0 { "grey" } else { "black" }.to_string());
    }
    let hue = if hi == r { 60.0 * ((g - b) / d).rem_euclid(6.0) } else if hi == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
    let (dark, pale) = (hi < 150.0, d < 0.5 * hi);
    let name = match hue {
        h if !(15.0..340.0).contains(&h) => if pale && !dark { "pink" } else { "red" },
        h if h < 45.0 => if dark { "brown" } else { "orange" },
        h if h < 70.0 => "yellow",
        h if h < 160.0 => "green",
        h if h < 200.0 => "turquoise",
        h if h < 240.0 => "blue",
        h if h < 295.0 => "purple",
        _ => "pink",
    };
    Some(match (dark, pale) {
        _ if name == "brown" || name == "pink" => name.to_string(),
        (true, _) => format!("dark {name}"),
        (_, true) => format!("light {name}"),
        _ => name.to_string(),
    })
}

/// The greeting, with the colours we play, so everyone knows who is who before the game starts (owner, 2027-01-02: "can anarva please
/// announce which color it is playing as before the match starts?")
pub fn greeting(ours: &[String]) -> String {
    match ours {
        [] => "gl hf!".to_string(),
        [one] => format!("gl hf! I'm playing {one}"),
        [first @ .., last] => format!("gl hf! We're playing {} and {last}", first.join(", ")),
    }
}

/// What a chat line asks of us: the part it names (grow, make units, or as we see fit ourselves) and the words left, which say whom it is for.
/// Only a line that begins with our name is meant for us. Owner, 2027-01-02: "can anarva take input from players at least for switching
/// modes?"
pub fn to_us(said: &str) -> Option<(Option<bool>, String)> {
    let low = said.to_lowercase().replace('ā', "a");
    let mut words: Vec<&str> = low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if words.first() != Some(&"anarva") {
        return None;
    }
    let part = |w: &str| match w {
        "eco" | "grow" => Some(Some(true)),
        "army" | "arm" | "units" | "front" => Some(Some(false)),
        "auto" => Some(None),
        _ => None,
    };
    let (at, what) = words.iter().enumerate().skip(1).find_map(|(i, w)| Some((i, part(w)?)))?;
    words.remove(at);
    Some((what, words[1..].join(" ")))
}

/// Whether a line for `whom` is for the one of us with this `colour` and `number`: nobody named is all of us
pub fn is_for(whom: &str, colour: Option<&str>, number: usize) -> bool {
    whom.is_empty() || Some(whom) == colour || whom == number.to_string()
}

/// Our answer to a part asked of us: who takes it (none named: all of us)
pub fn takes(who: Option<&str>, part: Option<bool>) -> String {
    let what = match part {
        Some(true) => "on economy until you say auto",
        Some(false) => "making units until you say auto",
        None => "deciding on my own again",
    };
    format!("ok, {} {what}", who.map_or("all of us".to_string(), |w| w.to_string()))
}

#[cfg(test)]
mod asked_tests {
    use super::{is_for, to_us};

    /// A teammate's word is read with whom it is for; and the opposite: talk that only names a part, or names us without one, asks nothing
    #[test]
    fn a_line_to_us_names_a_part() {
        assert_eq!(to_us("Anarva eco"), Some((Some(true), String::new())));
        assert_eq!(to_us("anarvā, dark blue: army!"), Some((Some(false), "dark blue".into())));
        assert_eq!(to_us("anarva auto 2"), Some((None, "2".into())));
        assert_eq!(to_us("go eco"), None);
        assert_eq!(to_us("anarva is bad"), None);
        assert!(is_for("", Some("blue"), 1) && is_for("blue", Some("blue"), 1) && is_for("2", None, 2));
        assert!(!is_for("blue", Some("dark blue"), 1) && !is_for("red", Some("blue"), 1) && !is_for("2", Some("blue"), 1));
    }
}

/// A raid of ours as it goes: with whom and where to
pub fn raid(units: &str, place: &str) -> String {
    format!("raiding {place} with {units}")
}

/// Our bombers as they go: at what and where
pub fn bombers(target: &str, place: &str) -> String {
    format!("bombing their {target}, {place}")
}

/// A raid the plan has no answer to: who raids what of ours, and where
pub fn help(units: &str, ours: &str, place: &str) -> String {
    format!("help {place}! {units} on my {ours}")
}

/// What is said of the `n`th big kill told of: the lines in turn, none again before all were said. One line alone was said of
/// every one before (four times on Forge, 2026-12-30; owner: "you have one phrase for everything?")
fn big_kill(name: &str, n: usize) -> String {
    let lines = [
        "Your {} was lovely while it lasted xd",
        "That {} looked expensive. Was it?",
        "One {} less to worry about, phew",
        "RIP {}, you fought well",
        "Send another {}, that was fun!",
        "I was scared of that {}, ngl",
        "{} down! That took all my courage",
        "Nice {}! I mean, it was",
        "Your {} and I had a disagreement",
        "Bye bye {}, thanks for the metal",
    ];
    lines[n % lines.len()].replace("{}", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A raider at x, fighting to 100 round it, for the building nearest to its thousand
    fn at(id: i32, x: f32) -> Raider {
        Raider { id, pos: Vec3::new(x, 0.0, 0.0), reach: 100.0, to: Vec3::new((x / 1000.0).floor(), 0.0, 0.0) }
    }

    /// A dunk gets a word, each bigger than the last; a trade as forecast, a small one or a lost one gets none
    #[test]
    fn only_a_dunk_is_told() {
        let mut r = Remarks::default();
        // Pinewood Derby and v1a87's kind of attack: 59 killed for 26, and one that lost more than it killed
        assert!(r.won(59.0, 26.0, 40.0, 29.0, 3000.0).is_none(), "small");
        assert!(r.won(4000.0, 4500.0, 3500.0, 5000.0, 3000.0).is_none(), "lost more than it killed");
        assert!(r.won(4000.0, 500.0, 5000.0, 500.0, 3000.0).is_none(), "less than forecast");
        assert!(r.won(4000.0, 500.0, 3500.0, 500.0, 3000.0).is_some());
        assert!(r.won(4000.0, 500.0, 3500.0, 500.0, 3000.0).is_none(), "no bigger than the last");
        assert!(r.won(9000.0, 0.0, 3500.0, 500.0, 3000.0).is_some());
    }

    /// No line talks metal, coordinates or forecasts: no figure of two digits or more, no "metal", "expect" or "worth N"
    /// (the owner's games of 2026-12-24: "I expect to kill about 156 metal and lose 191", "(2007,45)")
    #[test]
    fn chat_has_no_figures() {
        let map = (9000.0, 9000.0);
        let at = place(Vec3::new(2007.0, 0.0, 45.0), map);
        let mut r = Remarks::default();
        let lines = [
            raid(&units(["Pawn", "Pawn", "Tick"]), &at),
            bombers("Radar Tower", &at),
            help(&units(["Grunt"; 4]), "mex", &at),
            r.won(4000.0, 500.0, 3500.0, 500.0, 3000.0).unwrap(),
            r.won(9000.0, 0.0, 3500.0, 500.0, 3000.0).unwrap(),
            r.killed(kill(5000.0)).unwrap(),
        ];
        for l in &lines {
            let b = l.replace("c00ked", "");
            assert!(!b.as_bytes().windows(2).any(|w| w.iter().all(u8::is_ascii_digit)), "{l}");
            assert!(!["metal", "expect", "forecast"].iter().any(|w| b.to_lowercase().contains(w)), "{l}");
            assert!(l.len() <= 60, "too long to read in a fight: {l}");
        }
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

    /// BAR's own team colours by their names, and the greeting with one, several and none of them
    #[test]
    fn the_greeting_says_our_colours() {
        use super::{colour, greeting};
        let name = |c: i32| colour([c >> 16, c >> 8 & 255, c & 255]).unwrap();
        let named = [(0x004DFF, "blue"), (0xFF1005, "red"), (0x0CE908, "green"), (0xFFD200, "yellow"), (0xF80889, "pink"), (0x09F5F5, "turquoise"),
            (0x097E1C, "dark green"), (0x773A01, "brown"), (0x6809A1, "purple"), (0xFF6B00, "orange"), (0xF190B3, "pink"), (0x7CA1FF, "blue"), (0x0B3EF3, "blue"), (0x6941F2, "purple")];
        for (c, n) in named {
            assert!(name(c).ends_with(n), "{c:06x}: {} for {n}", name(c));
        }
        assert_eq!(colour([0; 3]), None, "none told");
        let all: Vec<String> = ["blue", "green", "pink"].map(String::from).to_vec();
        assert_eq!(greeting(&all), "gl hf! We're playing blue, green and pink");
        assert_eq!(greeting(&all[..1]), "gl hf! I'm playing blue");
        assert_eq!(greeting(&[]), "gl hf!");
    }

    /// Only big kills of ours, each bigger than the last told of
    #[test]
    fn a_big_kill_is_told_once() {
        let mut r = Remarks::default();
        assert!(r.killed(kill(2999.0)).is_none(), "small");
        assert!(r.killed(Kill { ours: false, ..kill(5000.0) }).is_none(), "not ours");
        assert!(r.killed(kill(5000.0)).is_some_and(|l| l.contains("Fusion Reactor")));
        assert!(r.killed(kill(5000.0)).is_none(), "no bigger than the last");
        assert!(r.killed(kill(9000.0)).is_some());
    }

    /// Ten big kills in one game are told in ten different lines, each naming what fell
    #[test]
    fn no_line_is_said_twice_before_all_were() {
        let said: std::collections::BTreeSet<String> = (0..10).map(|n| super::big_kill("Thor", n)).collect();
        assert_eq!(said.len(), 10);
        assert!(said.iter().all(|l| l.contains("Thor")));
        assert_eq!(super::big_kill("Thor", 10), super::big_kill("Thor", 0));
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

    /// What and where stand in every remark, in a player's words
    #[test]
    fn remarks_name_what_and_where() {
        let map = (9000.0, 9000.0);
        let at = |x: f32, z: f32| place(Vec3::new(x, 0.0, z), map);
        assert_eq!(at(100.0, 100.0), "top left");
        assert_eq!(at(4500.0, 4500.0), "middle");
        assert_eq!(at(9000.0, 4500.0), "right side");
        assert_eq!(at(4500.0, 9100.0), "bottom");
        assert_eq!(units(["Pawn", "Tick", "Pawn"]), "2 Pawns and a Tick");
        assert_eq!(units(["Incisor"]), "an Incisor");
        assert_eq!(units(["Pawn", "Tick", "Mace"]), "a mixed group");
        assert_eq!(raid("2 Pawns", "bottom"), "raiding bottom with 2 Pawns");
        assert_eq!(bombers("Radar Tower", "right side"), "bombing their Radar Tower, right side");
        assert_eq!(help("3 Grunts", "mex", "top"), "help top! 3 Grunts on my mex");
    }
}
