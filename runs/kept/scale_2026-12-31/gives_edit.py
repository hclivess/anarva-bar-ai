exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
C='core-rs/src/brain/command.rs'; E='core-rs/src/brain/econ.rs'; J='core-rs/src/brain/jobs/energy.rs'
t=open(C,encoding='utf8',newline='').read().replace('\r\n','\n')
a=t.index("        // one row a frame: its builders' draws together against what it still takes\n"); b=t.index("        let work: Vec<_> = work.into_values().collect();\n",a)
body=t[a:b]; end="        let work: Vec<_> = work.into_values().collect();\n"
new=body.replace("o.id != lab && !matches!(o.job, Job::Assist(t) if t == lab)","o.id != who && !matches!(o.job, Job::Assist(t) if t == who)"); assert new!=body
ed(C,[(body+end,"        let work = self.energy_work(lab);\n"),
("    /// The side's one energy decision (`e_decide`) for builder `u` of `b` putting up `d`,","""    /// The work of our builders and labs that has begun, but for `who`'s own and that of those helping it, for `gives_way`: of each frame its
    /// worth per metal, its draw on energy a second and the energy it still takes
    fn energy_work(&self, who: i32) -> Vec<(f32, f32, f32)> {
"""+new+"""        work.into_values().collect()
    }

    /// The side's one energy decision (`e_decide`) for builder `u` of `b` putting up `d`,"""),
("    /// (v1a255, v1a256 6:00-31:00): 26 Solars a player before the first Fusion Reactor, where players have 11\n","""    /// (v1a255, v1a256 6:00-31:00): 26 Solars a player before the first Fusion Reactor, where players have 11. And running work worth less per
    /// metal than its `worth` gives way to it, as to a lab's unit (`e_unit`): a Fusion Reactor worth 10,598 for 4,321 was refused for 34 energy
    /// at 58 s at 12:07 of v1a258 (T0 replayed), 213 times by 27:00, beside 115 Solars and Wind Turbines; the first stood at 33:48
"""),
("(from, secs): (f32, f32), book: bool) -> Result<(f32, Option<f32>), (usize, f32)> {\n        let ask = |s: f32, book: bool| self.e_decide(g, u, d.id, from, 0.0, s, d.cost_e, self.e_stands(g, d), book);\n        let (s, slower) = frame_pace(slowed(d.factory && self.labless(), self.is_e_answer(d, g)),",
 "(from, secs): (f32, f32), worth: f32, book: bool) -> Result<(f32, Option<f32>), (usize, f32)> {\n        let answer = self.is_e_answer(d, g);\n        let work = if answer && d.cost_e > 0.0 { self.energy_work(u) } else { Vec::new() };\n        let ask = |s: f32, book: bool| self.e_decide(g, u, d.id, from, gives_way(&work, worth, from, s), s, d.cost_e, self.e_stands(g, d), book);\n        let (s, slower) = frame_pace(slowed(d.factory && self.labless(), answer),"),
("self.e_frame(g, u, b, d, (walk, secs), false).is_ok()","self.e_frame(g, u, b, d, (walk, secs), self.per_metal(d, j.face), false).is_ok()"),
])
ed(E,[
("            self.e_frame(g, bid, b, d, (walk, secs), false).err()\n","            self.e_frame(g, bid, b, d, (walk, secs), self.per_metal(d, j.face), false).err()\n"),
("self.e_frame(g, bid, b, d, (0.0, d.build_time / b.build_speed.max(f32::EPSILON)), false)","self.e_frame(g, bid, b, d, (0.0, d.build_time / b.build_speed.max(f32::EPSILON)), 0.0, false)"),
("                let paid = self.e_frame(g, bid, b, d, (0.0, secs), false);","                let paid = self.e_frame(g, bid, b, d, (0.0, secs), 0.0, false);"),
("                self.e_frame(g, bid, b, d, (walk, secs), false).is_err()\n            };","                self.e_frame(g, bid, b, d, (walk, secs), self.per_metal(d, j.face), false).is_err()\n            };"),
("            if self.e_frame(g, bid, b, d, (walk, secs), false).is_err() {","            if self.e_frame(g, bid, b, d, (walk, secs), self.per_metal(d, n.face), false).is_err() {"),
("{ self.e_frame(g, bid, b, d, (walk, secs), true) }","{ self.e_frame(g, bid, b, d, (walk, secs), self.per_metal(d, j.face), true) }"),
("                paid.err().map(|w| (d, w))\n","                // (an energy producer is asked at its price, with what gives way to it: `job_energy`)\n                paid.err().filter(|_| !self.is_e_answer(d, g)).map(|w| (d, w))\n"),
("                    // - but an energy producer is kept so, as a lab is: what it makes is the answer to the shortage that\n                    // holds it, and a cheaper producer before it in the order pays its draw. Held out, the Advanced Solar\n","                    // - but an energy producer is kept so, as a lab is (`job_energy`): what it makes is the answer to the shortage that\n                    // holds it, and a cheaper producer before it in the order pays its draw. Held out, the Advanced Solar\n"),
("                    let keep = d.factory || (energy_rate(d, g) > 0.0 && d.weapons.is_empty() && !d.is_mex());\n                    if keep {","                    let keep = d.factory;\n                    if keep {"),
("            o.vpm = (j.face.max(0.0) + worth) / worth;","            o.vpm = vpm;"),
("        if let Some(o) = self.world.own.get_mut(&bid) {\n            o.job = Job::Build {\n                def: j.def,\n                pos: j.pos,\n            };\n            o.job_frame = g.frame;\n            o.spend = cost","        let vpm = self.def(j.def).map_or(1.0, |d| self.per_metal(d, j.face));\n        if let Some(o) = self.world.own.get_mut(&bid) {\n            o.job = Job::Build {\n                def: j.def,\n                pos: j.pos,\n            };\n            o.job_frame = g.frame;\n            o.spend = cost"),
("    /// Whether kind `def` is a lab or an energy producer the energy could not pay for when","""    /// What a job of `d` brings for each metal it costs, at its `face` value: its place among the work under way (`Own::vpm`, `gives_way`)
    pub(crate) fn per_metal(&self, d: &Def, face: f32) -> f32 {
        let worth = d.value(self.defs.e_per_m).max(f32::EPSILON);
        (face.max(0.0) + worth) / worth
    }

    /// Whether kind `def` is a lab or an energy producer the energy could not pay for when"""),
])
ed(J,[
("            // (as slow as the energy pays, where that is slower: `e_frame`)\n            let tb = self.e_frame(g, bid, b, d, (tt + clear, tb), false).map_or(tb, |x| x.0);\n",""),
("            let (again, tb) = (lost / er, tb + clear);\n","            let again = lost / er;\n            let price = |tb: f32| {\n"),
("            // when it has to stand: when the energy runs short\n","""            (v, face, short, left)
            };
            // as slow as the energy pays it, with the running work worth less giving way; not paid even so, it waits for a job before it
            // that pays for it, and leads no order (`e_late`)
            let paid = self.e_frame(g, bid, b, d, (tt + clear, tb), self.per_metal(d, price(tb + clear).1), false);
            let tb = paid.map_or(tb, |x| x.0) + clear;
            let (v, face, short, left) = price(tb);
            // when it has to stand: when the energy runs short
"""),
("            (v / (tt + tb * (1.0 + again)).max(f32::EPSILON), Pick {","            (v / (tt + tb * (1.0 + again)).max(f32::EPSILON), paid.err(), Pick {"),
("            out.extend(picks.max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1));\n","""            if let Some((_, late, pick)) = picks.max_by(|a, b| a.0.total_cmp(&b.0)) {
                if let Some((t, short)) = late {
                    self.e_late.borrow_mut().push((bid, opt));
                    self.kind_why.borrow_mut().insert(opt, format!("ewait[{t}s:{short:.0}]"));
                }
                out.push(pick);
            }
"""),
])
