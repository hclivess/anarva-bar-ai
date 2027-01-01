# a row of generators is done when it is built AND paid for
p='core-rs/src/brain/econ.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[
("    value: f32,\n    walk: f32,\n    build: f32,\n}\n","    value: f32,\n    walk: f32,\n    build: f32,\n    /// metal and energy it costs\n    cost: [f32; 2],\n}\n"),
("""/// kind as the shortage takes (one at least), in a row from one walk
fn best_generator(all: &[Generator], short: f32) -> usize {
""","""/// kind as the shortage takes (one at least), in a row from one walk. The row is done when it is built and paid for: `purse` is
/// what one builder has of our metal and energy, now and a second. By the build alone the Solar won, quicker up for its energy at
/// twice the metal: of 55 picks of a Solar or an Advanced Solar 54 had no wind generator on the list, and 30 fell with under 100
/// metal held (practice pf_1, wind 10.6)
fn best_generator(all: &[Generator], short: f32, purse: [(f32, f32); 2]) -> usize {
"""),
("""        n * x.value / (x.walk + n * x.build).max(f32::EPSILON)
""","""        let paid = |k: usize| (n * x.cost[k] - purse[k].0).max(0.0) / purse[k].1.max(f32::EPSILON);
        n * x.value / (x.walk + n * x.build).max(paid(0)).max(paid(1)).max(f32::EPSILON)
"""),
("                Some((i, Generator { er: energy_rate(self.def(p.def)?, g), value: p.value, walk, build: p.busy - walk }))\n","                let d = self.def(p.def)?;\n                Some((i, Generator { er: energy_rate(d, g), value: p.value, walk, build: p.busy - walk, cost: [d.cost_m, d.cost_e] }))\n"),
("            let best = best_generator(&gens.iter().map(|x| x.1).collect::<Vec<_>>(), short);\n","""            // (this builder's part of what we hold and of what comes in beside the labs' draw, `builders_share`)
            let crew = self.world.own.values().filter(|x| x.done && self.def(x.def).is_some_and(|d| d.speed > 0.0 && !d.options.is_empty())).count().max(1) as f32;
            let part = builders_share(eco.m_inc + eco.e_inc * eco.p_e, eco.lab_draw) / crew;
            let purse = [(eco.m_cur / crew, eco.m_inc * part), (eco.e_cur / crew, eco.e_inc * part)];
            let best = best_generator(&gens.iter().map(|x| x.1).collect::<Vec<_>>(), short, purse);
"""),
("walk: 12.0, build: 27.0 };","walk: 12.0, build: 27.0, cost: [155.0, 0.0] };"),
("walk: 13.0, build: 21.0 };","walk: 13.0, build: 21.0, cost: [40.0, 175.0] };"),
("walk: 12.0, build: 300.0 };\n","walk: 12.0, build: 300.0, cost: [3350.0, 18000.0] };\n        let rich = [(1.0e6, 1.0e3); 2];\n"),
("&[solar, wind], 60.0), 1);\n","&[solar, wind], 60.0, rich), 1);\n"),
("..wind }], 5.0), 0);","..wind }], 5.0, rich), 0);"),("..wind }], 60.0), 0);","..wind }], 60.0, rich), 0);"),
("fusion], 700.0), 2);\n    }\n","""fusion], 700.0, rich), 2);
    }

    /// Hardly any shortage and the metal for it: the Solar, quicker up. The same with 2 metal a second and none held: the wind
    /// generator, a quarter of the price (pf_1: 30 of 55 Solars picked with under 100 metal held)
    #[test]
    fn a_generator_is_done_when_it_is_paid() {
        let solar = Generator { er: 20.0, value: 211.0, walk: 12.0, build: 27.0, cost: [155.0, 0.0] };
        let wind = Generator { er: 10.6, value: 130.0, walk: 13.0, build: 21.0, cost: [40.0, 175.0] };
        assert_eq!(best_generator(&[solar, wind], 5.0, [(1000.0, 30.0), (1000.0, 100.0)]), 0);
        assert_eq!(best_generator(&[solar, wind], 5.0, [(0.0, 2.0), (1000.0, 100.0)]), 1);
        // and with metal held but no energy the Solar, which takes none
        assert_eq!(best_generator(&[solar, wind], 5.0, [(1000.0, 30.0), (0.0, 2.0)]), 0);
    }
"""),
]
i=s.index("/// A generator a builder could raise"); 
for a,b in R: assert s.count(a)==1,(s.count(a),a[:90])
for a,b in R: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
