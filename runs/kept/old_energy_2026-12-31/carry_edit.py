exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/mod.rs',[
("    /// builder -> the job its plan put after the one it was given (def, site)","    /// builder -> the generator it goes on to build where it now reclaims smaller ones (`clears`)\n    pub clearing: BTreeMap<i32, econ::Pick>,\n    /// builder -> the job its plan put after the one it was given (def, site)"),
("            plan_next: BTreeMap::new(),\n","            plan_next: BTreeMap::new(),\n            clearing: BTreeMap::new(),\n"),
("        self.claims.retain(|c| c.2 != u);\n        self.reclaim_queue.remove(&u);\n","        self.claims.retain(|c| c.2 != u);\n        self.clearing.remove(&u);\n        self.reclaim_queue.remove(&u);\n"),
])
ed('core-rs/src/brain/econ.rs',[
("        let next = &self.plan_next;\n","        let next = &self.clearing;\n"),
("                Job::Reclaim(at) => at == c.1 && next.get(&c.2) == Some(&(c.0, c.1)),\n","                Job::Reclaim(at) => at == c.1 && next.get(&c.2).is_some_and(|j| (j.def, j.pos) == (c.0, c.1)),\n"),
("""        self.plan_next.insert(bid, (j.def, j.pos));
        // and its site search finds that ground first, once it is free
        self.site_ok.borrow_mut().insert(j.def, (Default::default(), self.home, j.pos));
        true
""","""        self.clearing.insert(bid, j.clone());
        true
"""),
("bid` reclaims them first, and the building is its next job on that\n    /// ground, held for it.","bid` reclaims them first, and builds it on that ground, held for it, as\n    /// soon as they are gone (`clearing`)."),
("    fn weigh_builder(&mut self, g: &mut Game, bid: i32) {\n","""    fn weigh_builder(&mut self, g: &mut Game, bid: i32) {
        // one that reclaims old generators for a larger one goes on with it: the old one gone let its plan go as `a building lost`, and
        // in 11 of 12 clearings the builder then took another job, the old generator given up for nothing (sim el_old_1, Salt Reef)
        if let Some(j) = self.clearing.get(&bid).cloned() {
            let left = self.old_under(g, j.def, j.pos).len();
            match cleared(left, g.unit_order_count(bid) > 0 || self.in_flight(bid)) {
                Cleared::Waits => return,
                Cleared::Builds => {
                    self.clearing.remove(&bid);
                    self.claims.retain(|c| c.2 != bid);
                    if self.issue_job_as(g, bid, j, false) == Some(true) {
                        return;
                    }
                }
                Cleared::Off => {
                    self.clearing.remove(&bid);
                }
            }
        }
"""),
("    /// Builder `w` eats the lab at `at`:","    /// Builder `w` eats the lab at `at`:"),
])
p='core-rs/src/brain/econ.rs'; t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
t=t.rstrip('\n')+'''

/// What a builder that reclaims old generators for a larger one does now (`Brain::clearing`)
#[derive(Debug, PartialEq)]
enum Cleared {
    Waits,
    Builds,
    Off,
}

/// It builds as soon as none of the old ones is `left`, goes on while it is `busy` with them, and is free again when it was called away
fn cleared(left: usize, busy: bool) -> Cleared {
    match (left, busy) {
        (0, _) => Cleared::Builds,
        (_, true) => Cleared::Waits,
        _ => Cleared::Off,
    }
}

#[cfg(test)]
mod cleared_tests {
    use super::{cleared, Cleared};

    /// The generator an old one was reclaimed for is built once it is gone, whatever else could be done then. The opposites: not
    /// before, and a builder called away from it is not held to it
    #[test]
    fn ground_that_was_cleared_is_built_on() {
        assert_eq!(cleared(0, false), Cleared::Builds);
        assert_eq!(cleared(1, true), Cleared::Waits);
        assert_eq!(cleared(1, false), Cleared::Off);
    }
}
'''
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
