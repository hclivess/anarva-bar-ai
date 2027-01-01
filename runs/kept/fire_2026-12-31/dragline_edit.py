# an attack party stands in a line across the way at its last stop, allies' units in the same one
import re
p='core-rs/src/brain/army.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[
("    pub raid_wait: BTreeSet<i32>,\n","    pub raid_wait: BTreeSet<i32>,\n    /// each member's place beside the party's last stop before the building, an ally's too (`drag_line`), from the stop\n    pub raid_line: BTreeMap<i32, Vec3>,\n"),
("            let to = (p.raid_leg.unwrap_or(at), p.raid_until.max(0));\n            p.raid_allies.keys().map(move |&u| (u, goal_mark(e), Some(to), p.raid_pace))\n",
 "            let (to, until) = (p.raid_leg.unwrap_or(at), p.raid_until.max(0));\n            // (each to its own place in the party's line)\n            p.raid_allies.keys().map(move |&u| (u, goal_mark(e), Some((p.raid_line.get(&u).map_or(to, |x| to.add(x)), until)), p.raid_pace))\n"),
("        self.army.moved_at.get(&u).is_some_and(|m| m.1.d2(&p) <= reach)\n","        let p = self.raid_place(u, p);\n        self.army.moved_at.get(&u).is_some_and(|m| m.1.d2(&p) <= reach)\n"),
("    /// The party's next leg (`None`: the building itself), and the frame by which","""    /// Where member `u` stands for the party's stop at `p`: its own place in the line there (`drag_line`), the stop where it has none
    fn raid_place(&self, u: i32, p: Vec3) -> Vec3 {
        let here = self.army.raid_leg.is_some_and(|l| l.d2(&p) <= f32::EPSILON);
        self.army.raid_line.get(&u).filter(|_| here).map_or(p, |x| p.add(x))
    }

    /// The places of the party's line at its last stop `leg`, each drawn in by halves until its unit can walk there from the stop
    fn raid_lines_up(&self, leg: Vec3) -> BTreeMap<i32, Vec3> {
        let ours = self.army.raid.keys().filter_map(|u| self.world.own.get(u)).map(|o| (o.id, o.def, o.pos));
        let all = ours.chain(self.army.raid_allies.iter().map(|(&u, a)| (u, a.0, a.1)));
        let us: Vec<(i32, Vec3, f32, f32)> = all
            .filter_map(|(u, k, at)| self.def(k).filter(|d| d.is_armed() && !d.flies).map(|d| (u, at, d.range_ground, d.radius)))
            .collect();
        let kind = |u: i32| self.world.own.get(&u).map(|o| o.def).or_else(|| self.army.raid_allies.get(&u).map(|a| a.0));
        drag_line(&us, leg, self.army.raid_at, self.their_blast())
            .into_iter()
            .filter_map(|(u, mut x)| {
                let d = self.def(kind(u)?)?;
                // (a way twice the line is round something)
                while x.d2(&Vec3::default()) > d.radius {
                    if self.walk_own(d, leg, leg.add(&x), 0.0) * d.speed <= 2.0 * x.d2(&Vec3::default()) {
                        return Some((u, x));
                    }
                    x = x.scale(0.5);
                }
                None
            })
            .collect()
    }

    /// The party's next leg (`None`: the building itself), and the frame by which"""),
("        self.army.raid_leg = leg;\n        self.army.raid_until = f.saturating_add","        self.army.raid_leg = leg;\n        // side by side at the last stop before the building, not on the way: a line doesn't pass a narrow\n        self.army.raid_line = leg.filter(|_| self.army.raid_legs.is_empty()).map_or_else(Default::default, |l| self.raid_lines_up(l));\n        self.army.raid_until = f.saturating_add"),
("            let own = self.world.own.get(&u).and_then(|o| Some((o.pos, self.def(o.def)?.range_ground)));\n            return self.army_move(g, u, own.map_or(p, |(at, reach)| stands_off(at, p, reach)), \"raid\");",
 "            let own = self.world.own.get(&u).and_then(|o| Some((o.pos, self.def(o.def)?.range_ground)));\n            let lined = self.army.raid_line.contains_key(&u);\n            let p = self.raid_place(u, p);\n            return self.army_move(g, u, own.filter(|_| !lined).map_or(p, |(at, reach)| stands_off(at, p, reach)), \"raid\");"),
("        self.army.raid_allies.values().all(|&(def, at)| {\n            self.def(def).is_none_or(|d| at.d2(&leg) <=","        self.army.raid_allies.iter().all(|(&u, &(def, at))| {\n            self.def(def).is_none_or(|d| at.d2(&self.raid_place(u, leg)) <="),
("self.def(o.def).is_some_and(|d| o.pos.d2(&leg) <= d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS)\n            })\n        };\n        let (late, there)","self.def(o.def).is_some_and(|d| o.pos.d2(&self.raid_place(u, leg)) <= d.range_ground.max(d.radius) + d.speed * super::SLOW as f32 / FPS)\n            })\n        };\n        let (late, there)"),
("/// Where a unit at `at` with a gun of `reach` stands for the party's stop at `stop`:","""/// A party's line at its stop `leg` before what it goes for at `next`, as a player drags one: side by side across the way, the left ones
/// on the left so no path crosses another, a body apart or as far as their `blast` reaches. A row holds as many as have `next` in
/// their reach from a half circle round it, the short guns in the first; the next row stands behind. `us`: unit, place, reach, radius.
/// Gives each one's place from the stop. All sent to one point they came as a clump with a tail, 34-42 % of them with a foe in range
/// for the 46-64 % of theirs (v1a268, v1a266; owner: "just a tail behind other units, useless" / "do you know drag formations?")
fn drag_line(us: &[(i32, Vec3, f32, f32)], leg: Vec3, next: Vec3, blast: f32) -> Vec<(i32, Vec3)> {
    let far = leg.d2(&next);
    if us.len() < 2 || far <= f32::EPSILON {
        return Vec::new();
    }
    let on = next.sub(&leg).scale(1.0 / far);
    let side = Vec3::new(-on.z, 0.0, on.x);
    let across = |p: &Vec3| (p.x - leg.x) * side.x + (p.z - leg.z) * side.z;
    let wide = us.iter().map(|x| x.3).fold(0.0, f32::max);
    let gap = (2.0 * wide).max(blast + wide);
    let mut left: Vec<&(i32, Vec3, f32, f32)> = us.iter().collect();
    left.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
    let (mut out, mut back) = (Vec::new(), 0.0);
    while let Some(first) = left.first() {
        let holds = ((std::f32::consts::PI * first.2 / gap) as usize + 1).min(left.len());
        let mut row: Vec<_> = left.drain(..holds).collect();
        row.sort_by(|a, b| across(&a.1).total_cmp(&across(&b.1)).then(a.0.cmp(&b.0)));
        let mid = (row.len() - 1) as f32 / 2.0;
        out.extend(row.iter().enumerate().map(|(i, x)| (x.0, side.scale((i as f32 - mid) * gap).sub(&on.scale(back)))));
        back += gap;
    }
    out
}

/// Where a unit at `at` with a gun of `reach` stands for the party's stop at `stop`:"""),
("""mod order_tests {
    use super::{line_up, stands_off};
    use crate::game::Vec3;
""","""mod order_tests {
    use super::{drag_line, line_up, stands_off};
    use crate::game::Vec3;

    /// Eight short guns and two long in a clump before a building 600 off: the short ones abreast across the way, nobody's way
    /// over another's, the long ones in the row behind; the opposite: one alone has no line
    #[test]
    fn a_party_stands_abreast() {
        let (leg, next) = (Vec3::new(1000.0, 0.0, 1000.0), Vec3::new(1600.0, 0.0, 1000.0));
        let us: Vec<(i32, Vec3, f32, f32)> =
            (0..10).map(|i| (i, Vec3::new(700.0 - 20.0 * i as f32, 0.0, 1000.0 + (i * 7 % 10) as f32), if i < 8 { 100.0 } else { 700.0 }, 20.0)).collect();
        let out: std::collections::BTreeMap<i32, Vec3> = drag_line(&us, leg, next, 0.0).into_iter().collect();
        assert_eq!(out.len(), 10);
        let front: Vec<i32> = (0..8).filter(|i| out[i].x.abs() < 1.0).collect();
        assert_eq!(front.len(), 8);
        for a in 0..8 {
            for b in 0..8 {
                assert!(us[a as usize].1.z >= us[b as usize].1.z || out[&a].z < out[&b].z, "{a} {b}");
            }
        }
        assert!(out[&8].x < -30.0 && out[&9].x < -30.0);
        assert!(drag_line(&us[..1], leg, next, 0.0).is_empty());
    }
"""),
]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:110])
for a,b in R: s=s.replace(a,b)
# left over from following
m=re.search(r"        let left = \|u: i32\| \{\n.*?\n        \};\n",s[s.index("    pub fn raid_gather(&mut self"):],re.S); assert m; s=s.replace(m[0],"",1)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
