def ed(p,prs,cuts=()):
    t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
    for a,b,keep in cuts:
        assert t.count(a)==1,(p,'cut',a[:60],t.count(a)); i=t.index(a); j=t.index(b,i)+(0 if keep else len(b)); t=t[:i]+t[j:]
    for a,b in prs: assert t.count(a)==1,(p,a[:70],t.count(a)); t=t.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
A='core-rs/src/brain/army.rs'
ed(A,[
("        let (coming, mates) = allies();\n        let mates: Vec<(i32, Vec3, i32)> = mates\n","        let mates: Vec<(i32, Vec3, i32)> = allies()\n"),
("        allies: impl Fn() -> (Vec<(i32, Vec3, Vec3)>, Vec<(i32, Vec3, i32)>),\n    ) -> Result<HomeCall","        allies: impl Fn() -> Vec<(i32, Vec3, i32)>,\n    ) -> Result<HomeCall"),
("        let record = self.fought_record(f);\n        self.count_comers();\n        let rate","""        // the allies in the party: gone from the base with it, so none of them is counted at hand
        let lent: Vec<(i32, Vec3)> = party.iter().filter(|m| !self.world.own.contains_key(&m.0)).map(|m| (m.2, m.1)).collect();
        let record = self.fought_record(f);
        self.count_comers();
        let rate"""),
("            let walk = |d: &Def, a: Vec3, b: Vec3, t: f32| {","""            // at hand: a gun that reaches them now, and who is called there already. One whose order would end there is not: in v1a255 at 19:23
            // 20 counted as there within 81 s, so nobody was called; the base was gone in 40, with 6 to 12 of ours near it and
            // 10,000 metal within 2,500. It can be called itself
            let reaches = |p: Vec3, k: i32| self.def(k).is_some_and(|d| d.is_armed() && !d.commander && p.d2(&at) <= d.range_ground);
            let is_called = |u: i32| self.army.home.iter().any(|h| h.at.d2(&at) <= d.range_ground && h.us.contains(&u));
            let mine = self.army.members.iter().filter(|u| !party.iter().any(|m| m.0 == **u)).filter_map(|u| self.world.own.get(u));
            let near: Vec<(i32, f32)> = mine
                .filter(|o| reaches(o.pos, o.def) || is_called(o.id))
                .map(|o| (o.def, 1.0))
                .chain(beyond(&self.allies_by(at, 0.0), lent.iter().filter(|x| reaches(x.1, x.0)).map(|x| x.0)))
                .chain(self.world.ally_mob.iter().filter(|(u, m)| is_called(**u) && !reaches(m.1, m.0)).map(|(_, m)| (m.0, 1.0)))
                .chain(ours.iter().filter(|(p, d)| reaches(*p, d.id)).map(|(_, d)| (d.id, 1.0)))
                .collect();
            let walk = |d: &Def, a: Vec3, b: Vec3, t: f32| {"""),
("near.iter().map(|x| x.1).sum::<f32>().abs(), sent.len()","near.iter().map(|x| x.1).sum::<f32>().abs(), may.len()"),
("""    /// At hand: the guns that reach it, and by the time the party would come our free fighters, and ours and the allies' whose own
    /// orders bring them there (`comes_by`); our free""","""    /// At hand: the guns that reach it now, and those called there already; our free"""),
],[
("        // the allies in the party: gone from the base with it","        let record = self.fought_record(f);\n",True),
("            // (those in reach now: counting all who could be there","            let foe = them(at, &[]);\n",True),
("            // (an ally's fighter in reach is in both lists when it has an order","                .collect();\n",False),
("/// Whether a fighter at `from` has its guns (`reach`) on `at` within","    from.d2(&at) <= reach || to.is_some_and(|to| to.d2(&at) <= reach) && walk(from, at, t) <= t\n}\n\n",False),
("    /// An army beside the falling base but bound across the map is no help","    /// An ally's five Pawns in reach",True),
("    /// The opposite case: one ordered there comes, and one whose guns reach it","    /// A base falling while the goal is far away",True),
("    /// The allies a goal would take don't hold the base they leave","    /// The Commander a goal is for isn't",True),
("/// Our allies' fighters under orders (kind, place, aim) without those","/// The goal a search found best",True),
])
ed('core-rs/src/brain/team.rs',[
("/// Our allies' part in a base's call (`Brain::home_calls`): their fighters with an order (kind, place, aim), and their free ones\n/// (unit, place, kind)\npub fn side_of_base(g: &Game) -> (Vec<(i32, Vec3, Vec3)>, Vec<(i32, Vec3, i32)>) {\n    let coming = aims_of_allies(g);\n","/// Our allies' part in a base's call (`Brain::home_calls`): their free fighters (unit, place, kind)\npub fn side_of_base(g: &Game) -> Vec<(i32, Vec3, i32)> {\n"),
("    coming_and_free(coming, &free, &calls)\n","    free_of_calls(&free, &calls)\n"),
],[("/// `side_of_base` from what our allies told","#[cfg(test)]\nmod side_of_base_tests {",True),
("        let aims = vec![(7, p(10.0), p(500.0))","    }\n",True)])
ed('core-rs/src/brain/team.rs',[
("#[cfg(test)]\nmod side_of_base_tests {","""/// `side_of_base` from what our allies told (rows of `FREE_ROW` and `CALL_ROW`). One that a goal or a base of theirs has called is
/// free for no other: told free, a second player would send a second force to the same group
fn free_of_calls(free: &[f64], calls: &[f64]) -> Vec<(i32, Vec3, i32)> {
    let called = goal_calls(calls);
    let free = free.as_chunks::<FREE_ROW>().0.iter().filter(|r| comes_free(r[4] as i32) && !called.contains(&(r[0] as i32)));
    free.map(|r| (r[0] as i32, Vec3 { x: r[2] as f32, y: 0.0, z: r[3] as f32 }, r[1] as i32)).collect()
}

#[cfg(test)]
mod side_of_base_tests {"""),
("        let p = |x: f32| Vec3 { x, y: 0.0, z: x };\n        let base = army::goal_mark(900) as f64;\n","        let base = army::goal_mark(900) as f64;\n"),
("[4.0, 7.0, 40.0, 40.0, -9.0]].concat();\n","""[4.0, 7.0, 40.0, 40.0, -9.0]].concat();
        let ids = |calls: &[f64]| free_of_calls(&free, calls).iter().map(|m| m.0).collect::<Vec<_>>();
        assert_eq!(ids(&[2.0, base, 800.0, 800.0, 0.0, -1.0]), [1]);
        assert_eq!(ids(&[]), [1, 2]);
"""),
])
