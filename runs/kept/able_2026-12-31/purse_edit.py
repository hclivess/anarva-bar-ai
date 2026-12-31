p='core-rs/src/brain/econ.rs'; t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if t.count('\r\n')>t.count('\n')/2 else '\n'; t=t.replace('\r\n','\n')
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:90]); t=t.replace(a,b)
r("    pub spend_m: f32,\n    /// what surplus energy","""    pub spend_m: f32,
    /// what our standing labs spend a second in the forecast, metal and energy (metal-eq): the rest is our builders'
    pub lab_draw: f32,
    /// what surplus energy""")
r("        let out = base.run(self.horizon(g));\n","""        let out = base.run(self.horizon(g));
        eco.lab_draw = base
            .flows
            .iter()
            .zip(&out.made)
            .filter(|(f, _)| f.who == super::sim::WHO_LAB && f.m > 0.0)
            .map(|(f, made)| made * (1.0 + f.e / f.m / self.defs.e_per_m))
            .sum::<f32>()
            / self.horizon(g);
""")
r("        let purse = (eco.m_cur + eco.e_cur / ev, eco.m_inc + eco.e_inc / ev);","        let purse = builders_purse((eco.m_cur + eco.e_cur / ev, eco.m_inc + eco.e_inc / ev), eco.lab_draw);")
r("/// What pays a crew's jobs one after another:","""/// What our builders have for new work: what is stored, and of what comes in a second what our labs leave (`Eco::lab_draw`).
/// Counted whole, the purse told 29-69 metal-eq a second where 10-28 went into buildings (a player, 10:00-20:00 of v1a254, 256 and
/// 258): an upgrade paid for every 17 s, so each advanced constructor more read as many upgrades more
fn builders_purse(all: (f32, f32), labs: f32) -> (f32, f32) {
    (all.0, (all.1 - labs).max(0.0))
}

/// What pays a crew's jobs one after another:""")
r("    /// v1a256, 8:54-21:14: an advanced constructor of ours at work","""    /// v1a256 9:00-20:00: 42 a second come in and the plant spends 28 of them: a second advanced constructor (its price 700) isn't
    /// repaid by upgrades nothing pays for. The opposite: with the plant idle there is work for both
    #[test]
    fn a_plants_draw_leaves_less_for_the_crew() {
        let job = |v: f32| CrewJob { v, brings: 6.0, secs: 90.0, opt: Some(7), spot: true, price: 780.0 };
        let ups = [job(1500.0); 20];
        let brings = |labs: f32| {
            let of = |n: usize| -> f32 {
                crew_takes(&ups, &[(0.0, false, 2)], |_, _| true, (n, 40.0, 700.0), super::builders_purse((100.0, 42.0), labs), 700.0).iter().map(|t| t.2).sum()
            };
            of(1) - of(0)
        };
        assert!(brings(28.0) * 2.0 < brings(0.0), "{} {}", brings(28.0), brings(0.0));
    }

    /// v1a256, 8:54-21:14: an advanced constructor of ours at work""")
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
