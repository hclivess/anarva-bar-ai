//! The game's setup script (the lobby's start script): start boxes, teams, sides, mod options. A player reads all of
//! this in the lobby before the game starts.
use crate::det::HashMap;

use crate::game::Vec3;

/// One section: its key=value pairs and its subsections, all keys lower-case.
#[derive(Debug, Default, Clone)]
pub struct Section {
    pub kv: HashMap<String, String>,
    pub sub: HashMap<String, Section>,
}

impl Section {
    pub fn get(&self, k: &str) -> Option<&str> {
        self.kv.get(k).map(|s| s.as_str())
    }
    pub fn f(&self, k: &str) -> Option<f32> {
        self.get(k)?.trim().parse().ok()
    }
}

/// Parse the engine's TDF-like format: `[name] { key=value; [sub] { ... } }`.
pub fn parse(src: &str) -> Section {
    fn sect(it: &mut std::iter::Peekable<std::str::Chars>) -> Section {
        let mut s = Section::default();
        let mut tok = String::new();
        let mut pending: Option<String> = None;
        while let Some(c) = it.next() {
            match c {
                '[' => {
                    let name: String = it.by_ref().take_while(|&c| c != ']').collect();
                    pending = Some(name.trim().to_lowercase());
                    tok.clear();
                }
                '{' => {
                    let sub = sect(it);
                    if let Some(n) = pending.take() {
                        s.sub.insert(n, sub);
                    }
                    tok.clear();
                }
                '}' => return s,
                ';' => {
                    if let Some((k, v)) = tok.split_once('=') {
                        s.kv.insert(k.trim().to_lowercase(), v.trim().to_string());
                    }
                    tok.clear();
                }
                _ => tok.push(c),
            }
        }
        s
    }
    let mut it = src.chars().peekable();
    let root = sect(&mut it);
    root.sub.get("game").cloned().unwrap_or(root)
}

/// A start box in elmos (x0, z0)-(x1, z1).
#[derive(Debug, Clone, Copy, Default)]
pub struct Rect {
    pub x0: f32,
    pub z0: f32,
    pub x1: f32,
    pub z1: f32,
}

impl Rect {
    pub fn center(&self) -> Vec3 {
        Vec3::new((self.x0 + self.x1) / 2.0, 0.0, (self.z0 + self.z1) / 2.0)
    }
    pub fn contains(&self, p: &Vec3) -> bool {
        p.x >= self.x0 && p.x <= self.x1 && p.z >= self.z0 && p.z <= self.z1
    }
}

pub struct Setup {
    pub game: Section,
    /// start box per ally team
    pub boxes: HashMap<i32, Rect>,
    /// 0 fixed, 1 random, 2 chosen in game, 3 chosen before the game
    pub start_type: i32,
    pub sides: HashMap<i32, String>,
    pub team_ally: HashMap<i32, i32>,
    /// each team's start where the script places it (`startposx`/`startposz`, a start chosen before the game): every
    /// player sees it, as each placed commander's marker in the pregame
    pub starts: HashMap<i32, (f32, f32)>,
}

impl Setup {
    pub fn read(script: &str, map_w: f32, map_h: f32) -> Setup {
        let game = parse(script);
        let mut boxes = HashMap::default();
        let mut sides = HashMap::default();
        let mut team_ally = HashMap::default();
        let mut starts = HashMap::default();
        for (name, s) in &game.sub {
            if let Some(n) = name
                .strip_prefix("allyteam")
                .and_then(|n| n.parse::<i32>().ok())
            {
                if let (Some(l), Some(t), Some(r), Some(b)) = (
                    s.f("startrectleft"),
                    s.f("startrecttop"),
                    s.f("startrectright"),
                    s.f("startrectbottom"),
                ) {
                    boxes.insert(
                        n,
                        Rect {
                            x0: l * map_w,
                            z0: t * map_h,
                            x1: r * map_w,
                            z1: b * map_h,
                        },
                    );
                }
            } else if let Some(n) = name
                .strip_prefix("team")
                .and_then(|n| n.parse::<i32>().ok())
            {
                if let Some(side) = s.get("side") {
                    sides.insert(n, side.to_string());
                }
                if let Some(a) = s.get("allyteam").and_then(|a| a.parse().ok()) {
                    team_ally.insert(n, a);
                }
                if let (Some(x), Some(z)) = (s.f("startposx"), s.f("startposz")) {
                    starts.insert(n, (x, z));
                }
            }
        }
        let start_type = game
            .get("startpostype")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        Setup {
            game,
            boxes,
            start_type,
            sides,
            team_ally,
            starts,
        }
    }
    pub fn modoption(&self, k: &str) -> Option<&str> {
        self.game.sub.get("modoptions")?.get(k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boxes_and_sides() {
        let s = "[game]\n{\n[allyteam1]\n{\nstartrectleft=0.8;\nstartrectright=1;\nstartrectbottom=1;\nstartrecttop=0;\n}\n\
                 [team1]\n{\nallyteam=1;\nside=Cortex;\n}\n[modoptions]\n{\ndeathmode=com;\n}\nstartpostype=2;\n}";
        let st = Setup::read(s, 10000.0, 8000.0);
        let b = st.boxes[&1];
        assert_eq!((b.x0, b.x1, b.z0, b.z1), (8000.0, 10000.0, 0.0, 8000.0));
        assert_eq!(st.sides[&1], "Cortex");
        assert_eq!(st.team_ally[&1], 1);
        assert_eq!(st.start_type, 2);
        assert_eq!(st.modoption("deathmode"), Some("com"));
    }
}
