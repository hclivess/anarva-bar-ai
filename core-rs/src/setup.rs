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
    /// Whether an ally chat line of ours is heard by our human allies, and by no enemy. The engine sends an AI's chat in the
    /// name of the player whose machine runs it, and "allies" are that player's (Recoil `CGame::SendNetChat`:
    /// `gu->myPlayerNum`; `HandleChatMsg`: `AllyTeam(player->team)`). So it is heard only when that player (`[aiN] host=`)
    /// plays on our side: hosted by a human we fight, a plan told to "allies" is told to the enemy's; hosted by a
    /// spectator, only spectators read it
    pub fn allies_hear(&self, team: i32, ally: i32) -> bool {
        let num = |s: &Section, k: &str| s.get(k).and_then(|v| v.trim().parse::<i32>().ok());
        self.game
            .sub
            .iter()
            .filter(|(n, s)| n.strip_prefix("ai").is_some_and(|n| n.parse::<i32>().is_ok()) && num(s, "team") == Some(team))
            .filter_map(|(_, s)| self.game.sub.get(&format!("player{}", num(s, "host")?)))
            .any(|p| {
                num(p, "spectator").unwrap_or(0) == 0
                    && num(p, "team").is_some_and(|t| self.team_ally.get(&t) == Some(&ally))
            })
    }
    /// Whether `player` plays on side `ally`: no spectator, and no player of another side
    pub fn plays_for(&self, player: i32, ally: i32) -> bool {
        let num = |s: &Section, k: &str| s.get(k).and_then(|v| v.trim().parse::<i32>().ok());
        self.game.sub.get(&format!("player{player}")).is_some_and(|p| {
            num(p, "spectator").unwrap_or(0) == 0 && num(p, "team").is_some_and(|t| self.team_ally.get(&t) == Some(&ally))
        })
    }
    /// Whether the AI of `team` speaks for all of its kind on side `ally`: the lowest team among the start script's `[aiN]`
    /// of the same `shortname` there. Each works it out alone from the same script, so exactly one of them speaks. An AI the
    /// script does not name speaks for itself
    pub fn greets(&self, team: i32, ally: i32) -> bool {
        self.of_our_kind(team, ally).first() == Some(&team)
    }
    /// The teams of side `ally` that the same AI as `team`'s plays, lowest first
    pub fn of_our_kind(&self, team: i32, ally: i32) -> Vec<i32> {
        let ais: Vec<(i32, Option<&str>)> = self
            .game
            .sub
            .iter()
            .filter(|(n, _)| n.strip_prefix("ai").is_some_and(|n| n.parse::<i32>().is_ok()))
            .filter_map(|(_, s)| Some((s.get("team")?.trim().parse().ok()?, s.get("shortname"))))
            .collect();
        let Some(&(_, kind)) = ais.iter().find(|a| a.0 == team) else { return vec![team] };
        let mut all: Vec<i32> = ais.iter().filter(|&&(t, k)| t == team || k == kind && self.team_ally.get(&t) == Some(&ally)).map(|a| a.0).collect();
        all.sort_unstable();
        all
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

    /// Three of us on a side and one against them: one greets for each side; another AI on our side greets for no one
    #[test]
    fn one_greets_for_the_side() {
        let s = "[game]{[team1]{allyteam=0;}[team2]{allyteam=0;}[team5]{allyteam=0;}[team0]{allyteam=1;}[team3]{allyteam=0;}\
                 [ai0]{team=5;shortname=Anarva;}[ai1]{team=2;shortname=Anarva;}[ai2]{team=0;shortname=Anarva;}\
                 [ai3]{team=1;shortname=BARb;}[ai4]{team=3;shortname=Anarva;}}";
        let st = Setup::read(s, 1.0, 1.0);
        assert_eq!([2, 3, 5].map(|t| st.greets(t, 0)), [true, false, false]);
        assert!(st.greets(0, 1), "the other side has its own");
        assert!(st.greets(9, 0), "not in the script");
    }

    /// Our plan goes to ally chat only when the player hosting us plays on our side: never to the human we fight
    #[test]
    fn allies_hear_only_from_our_own_side() {
        let game = |spec: i32, player_team: i32| {
            let s = format!(
                "[game]{{[team0]{{allyteam=0;}}[team1]{{allyteam=0;}}[team2]{{allyteam=1;}}\
                 [ai0]{{team=1;host=3;}}[player3]{{team={player_team};spectator={spec};}}}}"
            );
            Setup::read(&s, 1.0, 1.0).allies_hear(1, 0)
        };
        assert!(game(0, 0), "our human ally hosts us");
        assert!(!game(0, 2), "the human we fight hosts us");
        assert!(!game(1, 0), "a spectator hosts us");
    }
}
