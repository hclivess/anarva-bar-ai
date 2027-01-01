def ed(p,E):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in E: assert s.count(a)==1,(p,s.count(a),a[:80])
    for a,b in E: s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
ed('core-rs/src/brain/jobs/radar.rs',[
("""/// The points of the map's ground on none of `radars` (place, reach)
pub(crate) fn dark_ground(ground: &[Vec3], radars: &[(Vec3, f32)]) -> Vec<Vec3> {
    ground.iter().filter(|p| !radars.iter().any(|(q, r)| q.d2(p) <= *r)).copied().collect()
}
""","""/// The ground with the share of the ways into our `places` that goes over each bit of it, every side they may come from alike: a way
/// crosses each ring round the place once, and a ring is as long as it is far, so a bit of ground counts as one over how far it is
/// from the nearest place (`cell`, how far apart the bits are, at the least). All of it comes to 1
pub(crate) fn ways_in(ground: &[Vec3], places: &[Vec3], cell: f32) -> Vec<(Vec3, f32)> {
    let far = |p: &Vec3| places.iter().map(|q| q.d2(p)).fold(f32::INFINITY, f32::min).max(cell);
    let w: Vec<(Vec3, f32)> = ground.iter().map(|p| (*p, 1.0 / far(p))).collect();
    let all = w.iter().map(|x| x.1).sum::<f32>().max(f32::EPSILON);
    w.into_iter().map(|(p, x)| (p, x / all)).collect()
}

/// What of the `ground` is on none of `radars` (place, reach)
pub(crate) fn dark_ground(ground: &[(Vec3, f32)], radars: &[(Vec3, f32)]) -> Vec<(Vec3, f32)> {
    ground.iter().filter(|p| !radars.iter().any(|(q, r)| q.d2(&p.0) <= *r)).copied().collect()
}

/// How much of the `dark` ways a radar of `reach` at `at` lights
fn lights(dark: &[(Vec3, f32)], at: Vec3, reach: f32) -> f32 {
    dark.iter().filter(|q| q.0.d2(&at) <= reach).map(|q| q.1).sum()
}
"""),
("fn post(dark: &[Vec3], outposts","fn post(dark: &[(Vec3, f32)], outposts"),
("        .filter_map(|p| {\n            let o = outposts","        .filter_map(|(p, _)| {\n            let o = outposts"),
("            let lit = dark.iter().filter(|q| q.d2(&at) <= reach).count();\n            (lit > 0).then_some((lit, out, at))","            let lit = lights(dark, at, reach);\n            (lit > 0.0).then_some((lit, out, at))"),
(".max_by(|a, b| a.0.cmp(&b.0).then",".max_by(|a, b| a.0.total_cmp(&b.0).then"),
("    use super::{dark_ground, post};","    use super::{dark_ground, lights, post, ways_in};"),
("        let ground = sweep_points((8192.0, 8192.0), 1050.0);","        let ours = [v(1460.0, 1513.0), v(2400.0, 1900.0)];\n        let ground = ways_in(&sweep_points((8192.0, 8192.0), 525.0), &ours, 525.0);"),
("        let at = post(&dark_ground(&ground, &lit), &[v(1460.0, 1513.0), v(2400.0, 1900.0)], 2100.0).unwrap();","        let at = post(&dark_ground(&ground, &lit), &ours, 2100.0).unwrap();"),
("        assert!(post(&dark_ground(&ground, &lit), &[v(1460.0, 1513.0)], 2100.0).is_none());\n    }","""        assert!(post(&dark_ground(&ground, &lit), &ours, 2100.0).is_none());
    }

    /// A radar by our buildings shows more of the ways in than one of the same reach far off: counted by the map's ground alone the first
    /// radars were worth too little, 2 up at 6:00 for 6 (practice mb_1 beside ha_1). The opposite: all of the ground is all of the ways
    #[test]
    fn ground_by_our_buildings_is_most_of_the_ways_in() {
        let v = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let ground = ways_in(&sweep_points((8192.0, 8192.0), 525.0), &[v(2400.0, 2400.0)], 525.0);
        let (near, far) = (lights(&ground, v(2400.0, 2400.0), 2100.0), lights(&ground, v(5800.0, 5800.0), 2100.0));
        // (a fifth of the map's ground each)
        assert!(near > 2.0 * far && near > 0.3, "{near} {far}");
        assert!((lights(&ground, v(4096.0, 4096.0), 9000.0) - 1.0).abs() < 0.001);
    }"""),
("            let dark = dark_ground(&sweep_points(g.map_size(), d.radar / 2.0), &radars);\n","            let dark = dark_ground(&self.ways_ground(g, d.radar / 4.0), &radars);\n"),
("""            // what this one adds: the share of the map's ground it lights that is dark
            let all = sweep_points(g.map_size(), d.radar / 2.0).len().max(1) as f32;
            let unlit = dark.len();
            let cover = dark.iter().filter(|p| p.d2(&pos) <= d.radar).count() as f32 / all;
""","""            // what this one adds: the share of the ways in that it lights and that are dark
            let unlit: f32 = dark.iter().map(|x| x.1).sum();
            let cover = lights(&dark, pos, d.radar);
"""),
("dark={unlit}/{all:.0}","dark={unlit:.2}"),
("            // for the share of the map it lights that no radar of our side does. It was","            // for the share of the ways into our side's ground it lights that no radar of our side does (`ways_in`). It was"),
("    /// A radar where it shows what our sight misses","""    /// The map's ground in bits of `cell`, each with its share of the ways in to our side's extractors and our own start (`ways_in`)
    pub(crate) fn ways_ground(&self, g: &Game, cell: f32) -> Vec<(Vec3, f32)> {
        let mexes = self.world.own.values().filter(|o| o.done).map(|o| (o.def, o.pos)).chain(self.world.ally_bld.values().copied());
        let places: Vec<Vec3> = mexes.filter(|x| self.def(x.0).is_some_and(|d| d.is_mex())).map(|x| x.1).chain([self.home]).collect();
        ways_in(&sweep_points(g.map_size(), cell), &places, cell)
    }

    /// A radar where it shows what our sight misses"""),
])
ed('core-rs/src/brain/army.rs',[
("            // and how much of the map's ground our side's radars light:","            // and how much of the ways in to our ground our side's radars light:"),
("            let ground = crate::brain::eyes::sweep_points(g.map_size(), self.defs.radar_cell.max(1.0) * 8.0);\n","            let reach = radars.iter().map(|r| r.1).fold(0.0, f32::max).max(self.defs.radar_cell);\n            let ground = self.ways_ground(g, reach / 4.0);\n"),
("1.0 - crate::brain::jobs::radar::dark_ground(&ground, &seen).len() as f32 / ground.len().max(1) as f32","1.0 - crate::brain::jobs::radar::dark_ground(&ground, &seen).iter().map(|x| x.1).sum::<f32>()"),
])
