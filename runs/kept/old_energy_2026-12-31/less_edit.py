p='core-rs/src/brain/site.rs'
t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
def r(a,b):
    global t
    assert t.count(a)==1,(a[:70],t.count(a)); t=t.replace(a,b)
r("""    /// The generators of ours a building of `def` at `p` would stand on: finished ones that make energy and nothing else
""","""    /// The smaller generators of ours one of `def` at `p` would stand on (`old_on`)
""")
r("""        let Some(on) = self.def(def).map(|d| body(d, p, 0)) else { return Vec::new() };
        self.old_energy(g).filter(|q| q.2.overlaps(&on)).map(|q| q.0).collect()
""","""        let Some(d) = self.def(def) else { return Vec::new() };
        old_on(&self.old_energy(g).collect::<Vec<_>>(), &body(d, p, 0), super::econ::energy_rate(d, g)).0
""")
r("""                let on = body(d, p, 0);
                let (e, ids) = olds.iter().filter(|q| q.2.overlaps(&on)).fold((0.0, Vec::new()), |(e, mut v), q| {
                    v.push(q.0);
                    (e + q.1, v)
                });
                (e < super::econ::energy_rate(d, g) && g.can_build_without(def, p, 0, &ids)).then_some((e, p, ids))
""","""                let (ids, e) = old_on(&olds, &body(d, p, 0), er);
                (!ids.is_empty() && e < er && g.can_build_without(def, p, 0, &ids)).then_some((e, p, ids))
""")
r("        let olds: Vec<_> = self.old_energy(g).collect();\n        let mut at:","        let er = super::econ::energy_rate(d, g);\n        let olds: Vec<_> = self.old_energy(g).collect();\n        let mut at:")
i=t.index("fn kept_serves("); k=t.rfind("\n\n",0,i)+2
t=t[:k]+"""/// Of our generators (`olds`: id, energy, ground) those that make less than `er` and stand on `on`, and what they make together. One that
/// makes as much is no old one: a builder sent to a building that had just been finished would have reclaimed it (v1a256 replayed: 12 of
/// 18 orders of team 2)
fn old_on(olds: &[(i32, f32, Rect2)], on: &Rect2, er: f32) -> (Vec<i32>, f32) {
    let under = || olds.iter().filter(|q| q.1 < er && q.2.overlaps(on));
    (under().map(|q| q.0).collect(), under().map(|q| q.1).sum())
}

#[cfg(test)]
mod old_tests {
    use super::{old_on, Rect2};

    /// Two Solar Collectors under an Advanced Solar Collector go. The opposites: one beside it stays, and an Advanced Solar finished
    /// there is not reclaimed for another
    #[test]
    fn only_smaller_generators_on_the_ground_are_old() {
        let at = |x: f32| Rect2 { x0: x, x1: x + 80.0, z0: 0.0, z1: 80.0 };
        let on = Rect2 { x0: 40.0, x1: 104.0, z0: 0.0, z1: 64.0 };
        let olds = [(1, 20.0, at(0.0)), (2, 20.0, at(80.0)), (3, 20.0, at(160.0)), (4, 80.0, at(40.0))];
        assert_eq!(old_on(&olds, &on, 80.0), (vec![1, 2], 40.0));
        assert_eq!(old_on(&olds[3..], &on, 80.0), (vec![], 0.0));
    }
}

"""+t[k:]
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
