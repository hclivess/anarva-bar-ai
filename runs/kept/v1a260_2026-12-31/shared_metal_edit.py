exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
E='core-rs/src/brain/econ.rs'; M='core-rs/src/brain/mod.rs'
ed(M,[("    /// per lab left idle, the best pick it was logged with","    /// what each metal in the fighter a lab of ours makes now gains past its cost (`lab_picks`), by lab: the use of metal the\n    /// other labs' fighters are set against (`metal_better`)\n    pub lab_earns: BTreeMap<i32, f32>,\n    /// per lab left idle, the best pick it was logged with"),
("            fac_idle: BTreeMap::new(),","            lab_earns: BTreeMap::new(),\n            fac_idle: BTreeMap::new(),")])
ed(E,[("        let paid = ((eco.m_inc + eco.m_cur / span) / eco.dem_m.max(f32::EPSILON)).min(1.0);","        let paid = paid_share(eco, span);"),
("            let (making, open) = super::team::behind(&self.ally_orders, given, yard_def);",'''            let (making, open) = super::team::behind(&self.ally_orders, given, yard_def);
            // a fighter only where its metal does no more in another lab of ours that is short of it (`metal_better`). Each lab
            // made whatever was worth its cost, and after 20:00 of v1a254-260 69-88 % of the metal in tier 1 fighters was
            // chosen while a tier 2 or 3 lab of the same player was paid under 90 % of its draw (`starved.py`; owner, 2026-12-31:
            // "why are you not priorizing t3 in lategame? you still need scouts and fodder, but that completely depends on the
            // army setups"). Scouts and constructors are weighed as before, and the cheap lines run on once the better lab
            // has all it can draw. A lab left with nothing is no idle lab: its best fighter or its eating, whichever loses less
            self.lab_earns.retain(|l, _| *l != lid && self.world.own.contains_key(l) && !self.eating.contains_key(l));
            let better = metal_better(&self.lab_earns, paid_share(&eco, self.horizon(g).max(f32::EPSILON)));
            let put_off = picks.iter().find(|p| p.2 == "fighter").copied().filter(|p| p.0 < better);
            picks.retain(|p| p.2 != "fighter" || p.0 >= better);
            if let Some(p) = put_off {
                scout_note += &format!(" put_off={}:{:.2}<{better:.2}", self.def(p.1).map_or("?", |d| d.name.as_str()), p.0);
            }'''),
("        type Least = Option<(f32, i32, &'static str)>;\n        let mut eat: Vec<(i32, Vec3, i32, Least)> = Vec::new();","        type Least = Option<(f32, i32, &'static str)>;\n        // (and what its metal is worth in a better lab of ours, 0 where none is short of it: `metal_better`)\n        let mut eat: Vec<(i32, Vec3, i32, Least, f32)> = Vec::new();"),
("                eat.push((lid, lpos, ldef, least));",'''                // put off for a better lab, it loses what its metal would gain there past what it gains here
                let least = match put_off {
                    Some(p) => self.def(p.1).map(|d| ((better - p.0) * d.value(ev), p.1, p.2)),
                    None => least,
                };
                eat.push((lid, lpos, ldef, least, if put_off.is_some() { 1.0 + better } else { 0.0 }));'''),
("        let idle_nanos: Vec<(i32, Vec3, i32, Least)> = self","        let idle_nanos: Vec<(i32, Vec3, i32, Least, f32)> = self"),
("            .map(|o| (o.id, o.pos, o.def, None))","            .map(|o| (o.id, o.pos, o.def, None, 0.0))"),
("        for (lid, lpos, ldef, least) in eat.into_iter().chain(idle_nanos) {","        for (lid, lpos, ldef, least, price) in eat.into_iter().chain(idle_nanos) {"),
("                lost = (d.cost_m - room).max(0.0) + (fed - bought - d.value(ev)).max(0.0);",'''                // (and the metal it would be fed, at what a better lab of ours makes of it: left out, a Vehicle Plant read
                // `eaten lost=62112` beside a unit at 124, v1a258 f=68896)
                lost = (d.cost_m - room).max(0.0) + (fed - bought - d.value(ev) - dm * h * price).max(0.0);'''),
("            if let Some(&(v, def, what)) = picks.first().filter(|p| p.0 > 0.0) {","            if let Some(&(v, def, what)) = picks.first().filter(|p| p.0 > 0.0) {\n                if what == \"fighter\" {\n                    self.lab_earns.insert(lid, v);\n                }")])
t=open(E,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'
a="/// "; i=t.index("#[cfg(test)]"+nl+"mod ")
t=t[:i]+'''/// The share of all that is drawn that the metal coming in and held over `span` seconds pays
fn paid_share(eco: &Eco, span: f32) -> f32 {
    ((eco.m_inc + eco.m_cur / span) / eco.dem_m.max(f32::EPSILON)).min(1.0)
}

/// What a metal gains past its cost in the best of our other labs (`earns`) while they are short of it: metal pays the share `paid`
/// of what is drawn. Nothing while it pays all: each lab has what it can use, and one more unit elsewhere takes from none
fn metal_better(earns: &std::collections::BTreeMap<i32, f32>, paid: f32) -> f32 {
    if paid < 1.0 { earns.values().copied().fold(0.0, f32::max) } else { 0.0 }
}

#[cfg(test)]
mod metal_tests {
    use super::*;

    /// A Thug at 1.9 a metal waits while a gantry at 4.7 is short of metal. The opposites: it is made once all that is drawn is
    /// paid, where it is the better use itself, and where no other lab makes a fighter
    #[test]
    fn metal_goes_to_the_lab_that_makes_most_of_it() {
        let earns = std::collections::BTreeMap::from([(1, 4.7), (2, 0.5)]);
        assert!(1.9 < metal_better(&earns, 0.7));
        assert!(1.9 >= metal_better(&earns, 1.0));
        assert!(5.0 >= metal_better(&earns, 0.7));
        assert!(1.9 >= metal_better(&Default::default(), 0.7));
    }
}

'''.replace('\n',nl)+t[i:]
open(E,'w',encoding='utf8',newline='').write(t)
