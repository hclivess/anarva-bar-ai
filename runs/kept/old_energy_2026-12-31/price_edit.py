exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
p='core-rs/src/brain/jobs/energy.rs'
t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
def r(a,b):
    global t
    assert t.count(a)==1,(a[:70],t.count(a)); t=t.replace(a,b)
i=t.index("                    // the help stands at home, so the search reaches only as far"); j=t.index("                    (self.home, b.build_distance +",i)
t=t[:i]+"""                    // as far as the builder walks in the time the build with that help leaves. Taken from the build by the builder alone,
                    // an Advanced Fusion Reactor (313,000 work, 1,740 s for one Advanced Construction Bot) had no time to walk and was
                    // sought only within the builder's reach of the start, long full: 442 times `nosite` in v1a256, none built in 87 minutes
"""+t[j:]
r("b.speed * alone)","b.speed * walk)")
r("            let Some(pos) = found else {\n","""            // - or the ground of smaller generators of ours, reclaimed for it (`over_old`)
            let old = if water.is_some() { None } else { self.over_old(g, opt).filter(|x| x.0.d2(&at) <= radius) };
            let sites: Vec<_> = found.map(|p| (p, Vec::new())).into_iter().chain(old).collect();
            if sites.is_empty() {
""")
r("""                return Then::NextOption;
            };
            let tt = self.travel_secs(g, b, o.pos, pos);
            let (tb, crew, waits) = self.crew_secs(g, eco, bid, pos, d, er * floor);
""","""                return Then::NextOption;
            }
            self.site_miss.borrow_mut().remove(&opt);
            let made = er;
            let picks = sites.into_iter().map(|(pos, olds)| {
            let tt = self.travel_secs(g, b, o.pos, pos);
            // what stands there is reclaimed first: its metal comes back, its energy is gone from then on (`given_up`)
            let (lost, back, work) = olds.iter().filter_map(|u| self.def(self.world.own.get(u)?.def)).fold((0.0, 0.0, 0.0), |s, q| {
                (s.0 + energy_rate(q, g), s.1 + q.cost_m, s.2 + q.build_time)
            });
            let (tb, crew, waits) = self.crew_secs(g, eco, bid, pos, d, er * floor);
            let clear = work / b.build_speed.max(f32::EPSILON);
            let (tb, er) = (tb + clear, made - lost);
""")
r("- eco.cost(d) - waits;\n            // at face","- eco.cost(d) - waits + given_up(back * eco.p_m, lost * eco.p_e.max(floor), tb);\n            // at face")
r("                - d.value(ev) - waits;\n","                - d.value(ev) - waits + given_up(back, lost * ratio.max(floor), tb);\n")
r("            out.push(Pick {\n                def: opt,\n                pos,\n                value: v,","            Pick {\n                def: opt,\n                pos,\n                value: v,")
r('cost={:.0}]", eco.p_e, eco.p_e_bind, eco.cost(d)),','cost={:.0} olds={} back={back:.0} lost={lost:.0}]", eco.p_e, eco.p_e_bind, eco.cost(d), olds.len()),')
r("""                pair: None, risk: 0.0, fight: None,
            });
            // an energy""","""                pair: None, risk: 0.0, fight: None,
            }
            });
            // the free ground or the old generators', whichever is worth more a second of the builder's time
            out.extend(picks.max_by(|a, b| (a.value / a.busy.max(f32::EPSILON)).total_cmp(&(b.value / b.busy.max(f32::EPSILON)))));
            // an energy""")
r("""/// The second from now by which a producer""","""/// What reclaiming old generators changes in a new one's price: the metal they give back (`back`, priced) less the energy they no longer
/// make (`lost` a second, priced) for the `secs` until the new one stands. After that the new one is priced at what it makes more than they did
fn given_up(back: f32, lost: f32, secs: f32) -> f32 {
    back - lost * secs
}

#[cfg(test)]
mod old_tests {
    use super::given_up;

    /// A Solar Collector (155 metal, 20 energy) under an Advanced Fusion Reactor 400 s from done: at a low price of energy its metal is
    /// worth more than its last energy, so it goes. The opposite: while energy is short it is worth more standing; and free ground gives up nothing
    #[test]
    fn an_old_solar_is_given_up_when_its_metal_is_worth_more() {
        assert!(given_up(155.0, 20.0 * 0.017, 400.0) > 0.0);
        assert!(given_up(155.0, 20.0 * 0.286, 400.0) < 0.0);
        assert_eq!(given_up(0.0, 0.0, 400.0), 0.0);
    }
}

/// The second from now by which a producer""")
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
ed('core-rs/src/brain/econ.rs',[
('if self.site_miss.borrow().contains(&k) { ":nosite".to_string() } else { self.kind_why.borrow().get(&k).map_or(":unpriced".to_string(), |w| format!(":{w}")) }',
 'match self.kind_why.borrow().get(&k) { Some(w) => format!(":{w}"), None if self.site_miss.borrow().contains(&k) => ":nosite".to_string(), None => ":unpriced".to_string() }')])
