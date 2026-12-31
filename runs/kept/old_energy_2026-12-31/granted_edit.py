exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/econ.rs',[
("            match cleared(left, g.unit_order_count(bid) > 0 || self.in_flight(bid)) {\n","""            // (an order just given is not in its queue yet: read as called away, it got a Wind Turbine 14 frames later, sim el_old_1 23:12)
            let sent = self.world.own.get(&bid).is_some_and(|o| g.frame - o.job_frame <= self.order_delay);
            match cleared(left, sent || g.unit_order_count(bid) > 0) {
"""),
("""                Cleared::Builds => {
                    self.clearing.remove(&bid);
                    self.claims""","""                Cleared::Builds => {
                    self.claims"""),
("        if !self.take(g, bid, \"job\", j.value) {\n            return None;\n        }\n        let on_it","XX") if False else
("    fn issue_job_as(&mut self, g: &mut Game, bid: i32, j: Pick, held: bool) -> Option<bool> {\n","""    fn issue_job_as(&mut self, g: &mut Game, bid: i32, j: Pick, held: bool) -> Option<bool> {
        // on ground cleared for it (`clearing`) it is built: its energy was given when the clearing began. Asked again then, an Advanced
        // Fusion Reactor was refused for `13 short at 26 s`, two Fusions and an Advanced Solar likewise, their old generators gone
        // (sim el_old_1, 25:32-27:27)
        let cleared = self.clearing.remove(&bid).is_some_and(|c| (c.def, c.pos) == (j.def, j.pos));
"""),
("            match self.e_frame(g, bid, b, d, (walk, secs), true) {\n","            match if cleared { Ok((0.0, None)) } else { self.e_frame(g, bid, b, d, (walk, secs), true) } {\n"),
])
