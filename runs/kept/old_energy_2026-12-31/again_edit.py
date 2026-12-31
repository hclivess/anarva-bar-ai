p='core-rs/src/brain/jobs/energy.rs'
t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
def r(a,b):
    global t
    assert t.count(a)==1,(a[:70],t.count(a)); t=t.replace(a,b)
r("            let made = er;\n","")
r("            // what stands there is reclaimed first: its metal comes back, its energy is gone from then on (`given_up`)\n","            // what stands there is reclaimed first: its metal comes back, its energy has to be made again (`given_up`)\n")
r("            let (tb, er) = (tb + clear, made - lost);\n","            let (again, tb) = (lost / er, tb + clear);\n")
r("given_up(back * eco.p_m, lost * eco.p_e.max(floor), tb)","given_up(back * eco.p_m, again * eco.cost(d), lost * eco.p_e.max(floor), tb)")
r("given_up(back, lost * ratio.max(floor), tb)","given_up(back, again * d.value(ev), lost * ratio.max(floor), tb)")
r("            Pick {\n                def: opt,\n                pos,\n                value: v,","            (v / (tt + tb * (1.0 + again)).max(f32::EPSILON), Pick {\n                def: opt,\n                pos,\n                value: v,")
r("                pair: None, risk: 0.0, fight: None,\n            }\n            });\n            // the free ground or the old generators', whichever is worth more a second of the builder's time\n            out.extend(picks.max_by(|a, b| (a.value / a.busy.max(f32::EPSILON)).total_cmp(&(b.value / b.busy.max(f32::EPSILON)))));",
"""                pair: None, risk: 0.0, fight: None,
            })
            });
            // the free ground or the old generators', whichever is worth more a second of the builder's time, the time to make the old
            // ones' energy again counted: without it a Solar Collector took a Wind Turbine's ground at 1:59 to save a few steps
            // (v1a256 replayed, team 2)
            out.extend(picks.max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1));""")
i=t.index("/// What reclaiming old generators changes"); j=t.index("/// The second from now by which a producer")
t=t[:i]+"""/// What reclaiming old generators changes in a new one's price: the metal they give back (`back`, priced) less what their energy costs to
/// make `again` in the new kind, and the energy they no longer make (`lost` a second, priced) for the `secs` until the new one stands
fn given_up(back: f32, again: f32, lost: f32, secs: f32) -> f32 {
    back - again - lost * secs
}

#[cfg(test)]
mod old_tests {
    use super::given_up;

    /// A Solar Collector (155 metal, 20 energy) under an Advanced Fusion Reactor (9,700 for 3,000) costs little to make again and gives its
    /// metal back. The opposites: a Wind Turbine (40 for 8) under a Solar costs more to make again than it gives, and while energy is
    /// short the Solar is worth more standing
    #[test]
    fn old_energy_is_given_up_only_for_what_makes_it_cheaper() {
        assert!(given_up(155.0, 20.0 / 3000.0 * 9700.0, 20.0 * 0.004, 500.0) > 0.0);
        assert!(given_up(40.0, 8.0 / 20.0 * 155.0, 8.0 * 0.004, 20.0) < 0.0);
        assert!(given_up(155.0, 20.0 / 3000.0 * 9700.0, 20.0 * 0.286, 500.0) < 0.0);
        assert_eq!(given_up(0.0, 0.0, 0.0, 500.0), 0.0);
    }
}

"""+t[j:]
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
