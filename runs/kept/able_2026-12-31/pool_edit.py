p='core-rs/src/brain/econ.rs'; t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if t.count('\r\n')>t.count('\n')/2 else '\n'; t=t.replace('\r\n','\n')
def r(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:80]); t=t.replace(a,b)
r("""                |p| p.jobs.iter().map(|(j, _)| j.busy).sum::<f32>(),
            ), no_spot""","""                |p| booked(p.jobs.iter().map(|(j, _)| (j.busy, pooled(j.def)))),
            ), no_spot""")
r("        // when each builder of ours is free for the next of them:","""        // whether a planned job is one of those weighed here: an extractor or a generator this constructor builds too
        let pooled = |def: i32| {
            cv.options.contains(&def)
                && self.def(def).is_some_and(|d| d.is_mex() || energy_rate(d, g) > 0.0 && d.weapons.is_empty() && !d.factory)
        };
        // when each builder of ours is free for the next of them:""")
r("            // and then the jobs its kept plan holds it for, each its walk and build (`Pick::busy`):","            // and then the jobs its kept plan holds it for that aren't weighed here (`booked`), each its walk and build (`Pick::busy`):")
r("/// The share of what comes in that is our builders',","""/// The seconds a builder's plan holds it for, of its jobs (seconds, whether it is among the jobs a new constructor is weighed for):
/// those that are, any builder can still take. Booked for them too, each advanced constructor of ours read as taken for
/// 1,600-5,300 s by the very upgrades that then all stood open for a new one: a fourth was worth as much as the first
/// (v1a256 T2 f=18360-23267)
fn booked(plan: impl Iterator<Item = (f32, bool)>) -> f32 {
    plan.filter(|x| !x.1).map(|x| x.0).sum()
}

/// The share of what comes in that is our builders',""")
r("    /// v1a256, 8:54-21:14: an advanced constructor of ours at work","""    /// v1a256 T2 f=19247: a plan of upgrades alone leaves its builder free for them. The opposite: a plant or a tower holds it
    #[test]
    fn a_job_any_builder_can_take_books_nobody() {
        assert_eq!(super::booked([(1200.0, true), (900.0, true)].into_iter()), 0.0);
        assert_eq!(super::booked([(1200.0, true), (300.0, false)].into_iter()), 300.0);
    }

    /// v1a256, 8:54-21:14: an advanced constructor of ours at work""")
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
