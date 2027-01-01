def ed(p,E):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in E: assert s.count(a)==1,(p,s.count(a),a[:80])
    for a,b in E: s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
R='core-rs/src/brain/jobs/radar.rs'
s=open(R,encoding='utf8',newline='').read().replace('\r\n','\n')
def cut(a,b):
    i=s.index(a); j=s.index(b,i); return s[i:j]
best=cut("            let best = self\n                .world\n                .own","            // and what it tells: their army comes")
way=cut("            let way = self.home.d2(&self.enemy_home)","            let Some(pos) = asked.or_else(")
cov=cut("            // what this one adds: the stretch of the way","            let tt = self.travel_secs(g, b, o.pos, pos);")
tells=cut("            // and what it tells: their army comes","            // edge of that way sees it pass") + "            // edge of that way sees it pass"
ed(R,[
("use crate::brain::econ::{Eco, Pick, chord_span, energy_rate, span_union};","use crate::brain::econ::{Eco, Pick, energy_rate};\nuse crate::brain::eyes::sweep_points;"),
(best,""),
(tells,"""            // and what it tells: their army comes over the ground between, and a radar that lights some of it sees it pass"""),
("            // for the share of that way its reach covers. A player puts","            // for the share of the map it lights that no radar of our side does. It was the share of the one straight line between\n            // the bases until v1a268: four of its five raids on our grower came by the top edge, (3300,900), 53 units of them\n            // at 20:03 on no radar of ours until 60 s before (owner: \"LACK OF VISION\"). A player puts"),
(way,"""            let dark = dark_ground(&sweep_points(g.map_size(), d.radar / 2.0), &radars);
            // from the unseen hits it shows, or the spot by our outposts that lights the most dark ground (`post`)
            let hit = hits.iter().map(|x| x.0).max_by_key(|p| hits.iter().filter(|h| h.0.d2(p) <= d.radar).count());
            let outposts = || -> Vec<Vec3> {
                let stands = |a: &&crate::world::Own| a.done && self.def(a.def).is_some_and(|ad| ad.is_mex() || ad.radar > 0.0);
                self.world.own.values().filter(stands).map(|a| a.pos).chain([self.home]).collect()
            };
            let near = |p: Vec3| outposts().into_iter().min_by(|x, y| x.d2(&p).total_cmp(&y.d2(&p)));
            let Some(at) = hit.and_then(near).or_else(|| post(&dark, &outposts(), d.radar)) else {
                // every bit of ground is on a radar of our side: nothing to show
                return Then::NextOption;
            };
"""),
(cov,"""            // what this one adds: the share of the map's ground it lights that is dark
            let all = sweep_points(g.map_size(), d.radar / 2.0).len().max(1) as f32;
            let cover = dark.iter().filter(|p| p.d2(&pos) <= d.radar).count() as f32 / all;
"""),
("        .collect()\n    }\n\n    /// A radar where it shows what our sight misses","        // (and our allies': what theirs show, we see)\n        .chain(self.world.ally_bld.values().filter_map(|b| self.def(b.0).filter(|rd| rd.radar > 0.0).map(|rd| (b.1, rd.radar))))\n        .collect()\n    }\n\n    /// A radar where it shows what our sight misses"),
("#[cfg(test)]\nmod shows_from_tests {","""/// The points of the map's ground on none of `radars` (place, reach)
fn dark_ground(ground: &[Vec3], radars: &[(Vec3, f32)]) -> Vec<Vec3> {
    ground.iter().filter(|p| !radars.iter().any(|(q, r)| q.d2(p) <= *r)).copied().collect()
}

/// Where a radar of `reach` lights the most of `dark`: half its reach out from the nearest of our `outposts` towards a dark point, as
/// far as a builder puts one (`job_radar`'s site); of equals the least way out. None with nothing dark to light from there
fn post(dark: &[Vec3], outposts: &[Vec3], reach: f32) -> Option<Vec3> {
    dark.iter()
        .filter_map(|p| {
            let o = outposts.iter().min_by(|x, y| x.d2(p).total_cmp(&y.d2(p)))?;
            // along: straight out from the outpost, the builder's walk there is priced with the job
            let gap = o.d2(p);
            let out = gap.min(reach / 2.0);
            let k = out / gap.max(f32::EPSILON);
            let at = Vec3::new(o.x + (p.x - o.x) * k, 0.0, o.z + (p.z - o.z) * k);
            let lit = dark.iter().filter(|q| q.d2(&at) <= reach).count();
            (lit > 0).then_some((lit, out, at))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)))
        .map(|x| x.2)
}

#[cfg(test)]
mod ground_tests {
    use super::{dark_ground, post};
    use crate::brain::eyes::sweep_points;
    use crate::game::Vec3;

    /// Salt Reef, v1a268 20:03: with the way between the bases lit the next radar lights the top edge, 3,300 out, where the
    /// raids came. The opposite: with all of the ground lit there is none to put up
    #[test]
    fn a_radar_goes_where_the_ground_is_dark() {
        let v = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let ground = sweep_points((8192.0, 8192.0), 1050.0);
        // (the middle and the lower half are lit, as by our radars of the time)
        let mut lit = vec![(v(1460.0, 3600.0), 2100.0), (v(4000.0, 4200.0), 2100.0), (v(6500.0, 5000.0), 2500.0), (v(3000.0, 6800.0), 2500.0), (v(6500.0, 8000.0), 2100.0), (v(1000.0, 7500.0), 2100.0)];
        let at = post(&dark_ground(&ground, &lit), &[v(1460.0, 1513.0), v(2400.0, 1900.0)], 2100.0).unwrap();
        assert!(at.z < 1900.0 && at.x > 2400.0, "{at:?}");
        assert!(at.d2(&v(3300.0, 900.0)) < 2100.0, "{at:?}");
        lit.push((v(4096.0, 4096.0), 9000.0));
        assert!(post(&dark_ground(&ground, &lit), &[v(1460.0, 1513.0)], 2100.0).is_none());
    }
}

#[cfg(test)]
mod shows_from_tests {"""),
])
ed('core-rs/src/brain/eyes.rs',[("\nfn sweep_points(","\npub(crate) fn sweep_points(")])
