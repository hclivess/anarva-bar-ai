//! What the game calls each unit ("Pawn" for `armpw`), read from its own language file.
//!
//! The engine's name for a unit kind (`UnitDef_getHumanName`) is empty in every game of BAR: the game keeps the names its
//! players see in `language/en/units.json`, under `units.names.<code>`. With none, chat said "Raiding with 1  toward
//! (6880,2384)." and "Sending 1 bombers at their : worth 60 metal" (v1a8x infologs). The file is read once, at the load of
//! the unit facts (`defs::Defs::load`), and only that one table of it is kept.
use crate::cb;
use crate::det::HashMap;
use crate::game::Game;
use std::ffi::{c_int, c_void, CString};

/// The game's English names, as the engine's file system names the file
pub const FILE: &str = "language/en/units.json";

/// A reader's place in a JSON text: just what taking one table of strings out of it needs
struct At<'a> {
    b: &'a [u8],
    i: usize,
}

impl At<'_> {
    /// The next character that is no blank, left where it is
    fn peek(&mut self) -> Option<u8> {
        while self.b.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
        self.b.get(self.i).copied()
    }

    /// Passes the character `c`, or tells the text is not as expected
    fn eat(&mut self, c: u8) -> Option<()> {
        (self.peek()? == c).then(|| self.i += 1)
    }

    /// Four hex digits of a `\u`
    fn hex(&mut self) -> Option<u32> {
        let h = std::str::from_utf8(self.b.get(self.i..self.i + 4)?).ok()?;
        self.i += 4;
        u32::from_str_radix(h, 16).ok()
    }

    /// A string, its escapes read
    fn string(&mut self) -> Option<String> {
        self.eat(b'"')?;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = *self.b.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return Some(String::from_utf8_lossy(&out).into_owned()),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    let ch = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let a = self.hex()?;
                            // a character past the first 65,536 is written as two halves (JSON's surrogate pair)
                            let a = if (0xd800..0xdc00).contains(&a) && self.b.get(self.i..self.i + 2) == Some(b"\\u") {
                                self.i += 2;
                                let b = self.hex()?;
                                0x10000 + ((a - 0xd800) << 10) + b.wrapping_sub(0xdc00).min(0x3ff)
                            } else {
                                a
                            };
                            char::from_u32(a).unwrap_or(char::REPLACEMENT_CHARACTER)
                        }
                        e => e as char,
                    };
                    out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                }
                c => out.push(c),
            }
        }
    }

    /// Passes a value of any kind without reading it
    fn skip(&mut self) -> Option<()> {
        let mut depth = 0;
        loop {
            match self.peek()? {
                b'"' => {
                    self.string()?;
                }
                b'{' | b'[' => {
                    depth += 1;
                    self.i += 1;
                    continue;
                }
                b'}' | b']' => {
                    depth -= 1;
                    self.i += 1;
                }
                b',' | b':' if depth > 0 => {
                    self.i += 1;
                    continue;
                }
                // a number, true, false or null
                _ => {
                    let from = self.i;
                    while self.b.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c)) {
                        self.i += 1;
                    }
                    if self.i == from {
                        return None;
                    }
                }
            }
            if depth <= 0 {
                return Some(());
            }
        }
    }

    /// Goes through a table's entries: `f` is given each key at its value, and passes the value
    fn table(&mut self, mut f: impl FnMut(&mut Self, String) -> Option<()>) -> Option<()> {
        self.eat(b'{')?;
        if self.peek()? == b'}' {
            return self.eat(b'}');
        }
        loop {
            let k = self.string()?;
            self.eat(b':')?;
            f(self, k)?;
            if self.eat(b',').is_none() {
                return self.eat(b'}');
            }
        }
    }
}

/// The table `units.names` of the text: unit code -> name. The same codes stand under other tables (`descriptions`), so
/// only that one is read. A text cut short or not as expected gives the names read up to there
pub fn parse(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::default();
    let mut at = At { b: text.trim_start_matches('\u{feff}').as_bytes(), i: 0 };
    let _ = at.table(|at, k| {
        if k != "units" {
            return at.skip();
        }
        at.table(|at, k| {
            if k != "names" {
                return at.skip();
            }
            at.table(|at, code| {
                if at.peek()? != b'"' {
                    return at.skip();
                }
                let name = at.string()?;
                out.insert(code, name);
                Some(())
            })
        })
    });
    out
}

/// The game's names, asked of the engine once: none when the file is not there or was not on the tape replayed (every
/// tape before 2026-12-23)
pub fn read(g: &Game) -> HashMap<String, String> {
    let file = CString::new(FILE).unwrap_or_default();
    let size = cb!(g, File_getSize, file.as_ptr());
    if size <= 0 {
        return HashMap::default();
    }
    let mut buf = vec![0u8; size as usize];
    if !cb!(g, File_getContent, file.as_ptr(), buf.as_mut_ptr() as *mut c_void, size as c_int) {
        return HashMap::default();
    }
    parse(&String::from_utf8_lossy(&buf))
}

/// What a kind is called in chat: the game's name for it, or for the kind it takes its name from (`like`: a commander's
/// stand-in names the commander's, BAR's `i18nfromunit`), else the engine's, else its code. Never empty
pub fn human(names: &HashMap<String, String>, code: &str, like: Option<&str>, engine: String) -> String {
    let named = |c: &str| names.get(c).filter(|n| !n.trim().is_empty()).cloned();
    named(code)
        .or_else(|| like.and_then(named))
        .or_else(|| Some(engine).filter(|n| !n.trim().is_empty()))
        .unwrap_or_else(|| code.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The file's shape: other tables before and after hold the same codes, and values of every kind
    const TEXT: &str = "{\n\t\"units\": {\n\t\t\"factions\": {\"arm\": \"Armada\", \"armpw\": \"no\"},\n\t\t\"dead\": \"%{name} Wreckage\",\n\
        \t\t\"odd\": [1, -2.5e3, {\"names\": {\"armpw\": \"no\"}}, true, null, \"]}\"],\n\
        \t\t\"names\": {\n\t\t\t\"armpw\": \"Pawn\",\n\t\t\t\"x\": {\"y\": 1},\n\t\t\t\"cor\": \"D\\u00e9j\\u00E0 \\\"vu\\\" \\ud83d\\ude00 é\"\n\t\t},\n\
        \t\t\"descriptions\": {\"armpw\": \"Fast infantry\", \"only\": \"no\"}\n\t}\n}\n";

    /// Only the names are read, whatever stands round them
    #[test]
    fn the_names_alone_are_read() {
        let n = parse(TEXT);
        assert_eq!(n.len(), 2, "{n:?}");
        assert_eq!(n["armpw"], "Pawn");
        assert_eq!(n["cor"], "Déjà \"vu\" 😀 é");
    }

    /// A text cut anywhere, or no JSON at all, gives what was read and never hangs or panics
    #[test]
    fn a_broken_text_is_no_harm() {
        for i in (0..TEXT.len()).filter(|&i| TEXT.is_char_boundary(i)) {
            assert!(parse(&TEXT[..i]).get("armpw").is_none_or(|n| n == "Pawn"));
        }
        for t in ["", "[]", "{}", "{\"units\":{}}", "{\"units\":{\"names\":{}}}", "nonsense", "{\"units\":]", "{\"a\":\\ud800"] {
            assert!(parse(t).is_empty(), "{t}");
        }
    }

    /// The game's name first, then the engine's, then the code: a remark never has a hole where the unit was
    #[test]
    fn a_kind_always_has_a_name() {
        let n = parse(TEXT);
        assert_eq!(human(&n, "armpw", None, "Engine".into()), "Pawn");
        assert_eq!(human(&n, "armpwcon", Some("armpw"), String::new()), "Pawn");
        assert_eq!(human(&n, "armfast", None, "Sprinter".into()), "Sprinter");
        assert_eq!(human(&n, "armfast", None, String::new()), "armfast");
        assert_eq!(human(&parse(""), "armfast", Some("x"), " ".into()), "armfast");
    }
}
