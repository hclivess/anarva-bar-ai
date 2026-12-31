exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
E='core-rs/src/brain/econ.rs'
ed(E,[("        if let Some((t, s)) = out {\n            let owed: f32 = eco.gap_e.iter().take(t + 1).sum();\n","        if let Some((t, s)) = out {\n            self.e_short_at.set(Some(g.frame));\n            let owed: f32 = eco.gap_e.iter().take(t + 1).sum();\n"),
("    /// surplus its forecast saw only later. Returns it, its place, the value and the seconds busy\n","    /// surplus its forecast saw only later. Returns it, its place, the value and the seconds busy\n    /// None while something of ours waits for energy (`waited`)\n"),
("    fn outdated(&self, g: &Game, eco: &Eco, bid: i32, at: Vec3) -> Option<(i32, Vec3, f32, f32)> {\n","    fn outdated(&self, g: &Game, eco: &Eco, bid: i32, at: Vec3) -> Option<(i32, Vec3, f32, f32)> {\n        if waited(self.e_short_at.get(), g.frame) {\n            return None;\n        }\n"),
("/// Giving up `e` energy a second `busy` seconds from now,","""/// Whether the energy decision (`e_decide`) turned something of ours down within the last round of decisions (`at`: when it last did): then no
/// energy is spare, whatever the forecast says. 42 of the 50 generators given up in a practice game on the forecast alone (es_gv_1, no
/// Fusion Reactor by 20:00) went within 10 s of a building or a lab's unit that waited for energy
fn waited(at: Option<i32>, frame: i32) -> bool {
    at.is_some_and(|f| frame - f < super::army::REDECIDE_FRAMES)
}

/// Giving up `e` energy a second `busy` seconds from now,"""),
("    use super::{EDraw, e_short, outgrown};\n","""    use super::{EDraw, e_short, outgrown, waited};

    /// es_gv_1: while a unit waits for energy no generator goes. The opposite: once nothing did for a round, or nothing ever has
    #[test]
    fn no_generator_goes_while_something_waits_for_energy() {
        assert!(waited(Some(900), 900 + 299));
        assert!(!waited(Some(900), 900 + 300) && !waited(None, 900));
    }
"""),
])
import re
t=open('core-rs/src/brain/mod.rs',encoding='utf8',newline='').read()
m=re.search(r'    pub(?:\(crate\))? e_refused: [^\n]*\n',t) or re.search(r'    e_refused: [^\n]*\n',t)
print(m and m[0])
ed('core-rs/src/brain/mod.rs',[("    pub allies_lack_e: f32,","    pub allies_lack_e: f32,\n    /// when the side's energy decision last turned something down (`e_decide`)\n    pub(crate) e_short_at: std::cell::Cell<Option<i32>>,"),("            allies_lack_e: 0.0,","            allies_lack_e: 0.0,\n            e_short_at: Default::default(),")])
