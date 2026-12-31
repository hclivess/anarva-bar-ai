def ed(p,prs):
    t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
    for a,b in prs: assert t.count(a)==1,(p,a[:70],t.count(a)); t=t.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
A='core-rs/src/brain/army.rs'
t=open(A,encoding='utf8',newline='').read().replace('\r\n','\n')
i=t.index("/// Whether a group razes something of ours before our fighters are there"); j=t.index("/// The share of its metal a side of strength `a` loses"); hb=t[i:j]
i=t.index("    /// v1a222: 132 of 347 calls went to places with no building"); j=t.index("    }\n",i)+6; ht=t[i:j]; ht=ht+("\n" if t[j]=="\n" else "")
i=t.index("            if !hit_before(by.first()"); j=t.index("            }\n",i)+14; use=t[i:j]
ed(A,[
(hb,""),(ht,""),(use,""),
("    came_on_us: std::cell::RefCell<(BTreeSet<i32>, f32)>,\n","""    came_on_us: std::cell::RefCell<(BTreeSet<i32>, f32)>,
    /// Those of theirs on the ground that hit a building of ours (`hit_ours`)
    pub hitters: Hitters,
"""),
("        if foes.is_empty() {\n            return Err(None);\n        }\n        let idle: Vec<(i32, Vec3, i32)> =","""        // only those who hit a building within the last decision: in 467 of the 699 calls of v1a247 to v1a254 none had been hit in the 10 s
        // before; they were 61 % of all the calls' cost and held 25 % of what fell there in the next 60 s (`hurt_now.py`)
        foes.retain(|x| self.army.hitters.last.get(&x.0).is_some_and(|l| f - l <= REDECIDE_FRAMES));
        if foes.is_empty() {
            return Err(None);
        }
        let idle: Vec<(i32, Vec3, i32)> ="""),
("        to_take: f32,\n        them: impl Fn(Vec3, &[(Vec3, Vec3)]) -> Vec<(i32, f32)>,\n        allies: impl Fn() -> (Vec<(i32, Vec3, Vec3)>, Vec<(i32, Vec3, i32)>),\n    ) -> Result<HomeCall, Option<(&'static str, String)>> {\n        let foes =","        to_take: f32,\n        them: impl Fn(Vec3, &[(Vec3, Vec3)]) -> Vec<(i32, f32)>,\n        allies: impl Fn() -> (Vec<(i32, Vec3, Vec3)>, Vec<(i32, Vec3, i32)>),\n    ) -> Result<HomeCall, Option<(&'static str, String)>> {\n        let mut foes ="),
("        let rate = self.raze_rate();\n        let ev","        let rate = self.army.hitters.takes();\n        let ev"),
("home_first(&falls, now, after, rate * theirs, theirs - costs - to_take)","home_first(&falls, now, after, rate * theirs, costs + to_take)"),
('format!("{said} after={after:.0}s saved','format!("{said} after={after:.0}s rate={rate:.2} saved'),
("""between the two, never above `most`, what such a group really takes (`raze_rate`); and with `rest`, the group's own worth less
/// what the call costs and what the goal still has to take, it is a gain. What falls before it can be there is lost either way.
/// Held against the goal alone, 3 foes called 66 fighters over a 99 s walk (v1a226, 28:05)
""","""between the two, never above `most`, what those who hit us really take (`Hitters::takes`), is more than the call and the goal
/// left `cost`. What falls before it can be there is lost either way. The group itself is no gain: counted as dead with each call, 621
/// calls of v1a247 to v1a254 were told to kill 2,106,000 worth for 1,138,000 and killed 287,000 for 535,000
"""),
("after: f32, most: f32, rest: f32) -> Option<f32> {","after: f32, most: f32, cost: f32) -> Option<f32> {"),
("    (saved + rest > 0.0).then_some(saved)\n}\n","""    (saved > cost).then_some(saved)
}

/// Those of theirs on the ground that hit a building of ours: when each did last, what they are worth together, and the worth they
/// shot off our buildings so far (a building's worth times the share of its health)
#[derive(Default)]
pub struct Hitters {
    last: BTreeMap<i32, i32>,
    worth: f32,
    took: f32,
}

impl Hitters {
    /// The one with id `e`, worth `worth`, shot `took` off a building of ours in frame `f`; `lives` says who is still known, so the list
    /// holds nobody longer than their list does
    pub fn hit(&mut self, e: i32, worth: f32, took: f32, f: i32, lives: impl Fn(i32) -> bool) {
        if self.last.insert(e, f).is_none() {
            self.worth += worth;
            self.last.retain(|&k, _| lives(k));
        }
        self.took += took;
    }

    /// What a worth of those who hit us takes of ours, over this game. By all who ever came (`raze_rate`) it is an average no attack is
    /// like: most take nothing, and a tenth of the calls held 72 to 86 % of what fell; held against it alone nobody was called, and
    /// attackers worth 1,000 to 1,700 metal took 5,900 with 8,800 of ours near (v1a255, 19:10). Nothing before the first hit
    pub fn takes(&self) -> f32 {
        if self.worth > 0.0 { self.took / self.worth } else { 0.0 }
    }
}
"""),
("""foes took so far bounds it (half their worth), and a call that costs more than that and their own worth isn't made. A few
    /// near ones still go, and a group that razes in earnest still calls many, also before anything of ours has fallen
""","""foes took so far bounds it (half their worth), and a call that costs more than that isn't made, their own worth is no gain. A few
    /// near ones still go, and a group that razes in earnest still calls many
"""),
("0.5 * foes, foes - 3000.0), None);","0.5 * foes, 3000.0), None);\n        assert_eq!(home_first(&base, 40.0, f32::INFINITY, 0.5 * foes, 300.0), None);"),
("0.5 * foes, foes - 100.0), Some(200.0));","0.5 * foes, 100.0), Some(200.0));"),
("4.0 * 8000.0, 8000.0 - 20_000.0), Some(32_000.0));\n        assert!(home_first(&base, 40.0, f32::INFINITY, f32::INFINITY, foes - 3000.0).is_some());\n","""4.0 * 8000.0, 20_000.0), Some(32_000.0));
    }

    /// v1a255 19:10: attackers worth 1,500 raze a base while others that hit nothing walk about: what a call saves is told by those who
    /// hit. Nobody has hit us: nothing to save. One hitting twice is counted once, and one dead leaves the list, its record stays
    #[test]
    fn those_who_hit_tell_what_a_call_saves() {
        let mut h = Hitters::default();
        assert_eq!(h.takes(), 0.0);
        h.hit(7, 1000.0, 1500.0, 30, |_| true);
        h.hit(7, 1000.0, 1500.0, 60, |_| true);
        assert_eq!((h.takes(), h.last[&7]), (3.0, 60));
        h.hit(8, 500.0, 0.0, 90, |e| e != 7);
        assert_eq!((h.takes(), h.last.len()), (2.0, 1));
"""),
("200.0, f32::INFINITY, -600.0), Some(1700.0));","200.0, f32::INFINITY, 600.0), Some(1700.0));"),
("90.0, f32::INFINITY, -600.0), None);","90.0, f32::INFINITY, 600.0), None);"),
("40.0, 200.0, f32::INFINITY, -600.0), None);","40.0, 200.0, f32::INFINITY, 600.0), None);"),
])
ed('core-rs/src/brain/mod.rs',[("        self.landed_hit(g, u, vd, attacker, dmg, weapon);\n","""        self.landed_hit(g, u, vd, attacker, dmg, weapon);
        // a building hit by their ground units: who hits us and what they take, which calls fighters to a base (`home_calls`)
        let ev = self.defs.e_per_m;
        let took = self.world.own.get(&u).filter(|o| o.done).and_then(|o| self.def(o.def)).filter(|d| !d.mobile).map(|d| d.value(ev) * (dmg / d.health).min(1.0));
        let by = self.world.enemies.get(&attacker).and_then(|e| self.def(e.def)).filter(|k| k.mobile && !k.flies).map(|k| k.value(ev));
        if let (Some(took), Some(by)) = (took, by) {
            let theirs = &self.world.enemies;
            self.army.hitters.hit(attacker, by, took, g.frame, |e| theirs.contains_key(&e));
        }
""")])
