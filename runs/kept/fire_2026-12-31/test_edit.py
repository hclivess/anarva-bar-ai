# the guards' share and the unseen danger each in one function of its own, so a test can ask them. Anchors looked up before writing
E={'core-rs/src/brain/team.rs':[
("""#[cfg(test)]
mod grows_tests {
    use super::{""","""/// The part of an ally's building at `at` that one of the `n` guards of the base `grower` counts as its own to lose: an equal share of what stands
/// nearer that base than its own `home`, nothing of the rest, and nothing where nobody grows
pub fn guard_share(grower: Option<(Vec3, f32)>, home: Vec3, at: Vec3) -> f32 {
    grower.filter(|(base, _)| at.d2(base) < at.d2(&home)).map_or(0.0, |(_, n)| 1.0 / n.max(1.0))
}

/// How often a builder dies to foes nobody saw on its walk from `from` to `to` (seconds of walk past our own ground) over `secs`: as our side's builders
/// did this game. The same for the Commander as for any other, so it isn't asked which it is: excepted until 2027-01-01, it was sent to extractors
/// 5,000 and more out for nothing (v1a266), and two died on the way in the Fallendell 3v3
pub fn unseen(ways: &[WayDeaths; 2], b: &Def, from: f32, to: f32, secs: f32) -> f32 {
    ways[b.flies as usize].dies(from, to, secs)
}

#[cfg(test)]
mod grows_tests {
    use super::{guard_share, """),
("""    /// es_gr_1: 30 Construction Bots worth nothing, one by one.""","""    /// es_gx_1 to 3: nobody made the army the grower left out. Its base is its guards', shared among them. The opposites: an ally's building nearer our
    /// own base is no more ours than before, and with nobody growing none is
    #[test]
    fn the_growers_base_is_its_guards_to_lose() {
        let at = |x: f32| crate::game::Vec3 { x, y: 0.0, z: 0.0 };
        let grower = Some((at(0.0), 3.0));
        let all: f32 = (0..3).map(|i| guard_share(grower, at(5000.0 + 1000.0 * i as f32), at(300.0))).sum();
        assert!((all - 1.0).abs() < 1e-6, "once among the three, not three times over");
        assert_eq!(guard_share(grower, at(5000.0), at(4500.0)), 0.0);
        assert_eq!(guard_share(None, at(5000.0), at(300.0)), 0.0);
    }

    /// es_gr_1: 30 Construction Bots worth nothing, one by one."""),
],
'core-rs/src/brain/army.rs':[
("""        let guarded = self.guarded.into_iter().flat_map(|(base, n)| {
            let nearer = move |p: &Vec3| p.d2(&base) < p.d2(&home);
            let all = self.world.ally_bld.values().filter(move |b| nearer(&b.1));
            all.filter_map(move |&(k, at)| self.def(k).filter(|b| !b.mobile).map(|b| (at, b, n)))
        });
""","""        let guarded = self.world.ally_bld.values().filter_map(|&(k, at)| {
            let share = super::team::guard_share(self.guarded, home, at);
            self.def(k).filter(|b| share > 0.0 && !b.mobile).map(|b| (at, b, stands(at, b) * share))
        });
"""),
("            .chain(guarded.map(|(at, b, n)| (at, b, stands(at, b) / n.max(1.0))))\n","            .chain(guarded)\n"),
],
'core-rs/src/brain/econ.rs':[
("                    self.way_deaths[b.flies as usize].dies(set_out, self.out_of(&p.pos), tt)\n","                    super::team::unseen(&self.way_deaths, b, set_out, self.out_of(&p.pos), tt)\n"),
("let unseen = self.way_deaths[b.flies as usize].dies(set_out, self.out_of(&p), tt);","let unseen = super::team::unseen(&self.way_deaths, b, set_out, self.out_of(&p), tt);"),
]}
T={}; bad=0
for p,es in E.items():
    s=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in s else '\n'; s=s.replace('\r\n','\n')
    for a,b in es:
        if s.count(a)!=1: bad+=1; print(p,s.count(a),repr(a[:100]))
        s=s.replace(a,b)
    T[p]=s.replace('\n',nl)
if bad: raise SystemExit('nothing written')
for p,s in T.items(): open(p,'w',encoding='utf8',newline='').write(s)
print('written')
