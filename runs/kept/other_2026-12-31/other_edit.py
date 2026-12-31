import re
p='core-rs/src/brain/econ.rs'; t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if t.count('\r\n')>t.count('\n')/2 else '\n'
t=t.replace('\r\n','\n')
def cut(a,b,new,incl=False):
    """replaces from the one `a` up to the next `b` (kept unless incl)"""
    global t
    assert t.count(a)==1,(t.count(a),a[:60]); i=t.index(a); j=t.index(b,i+len(a)); j+=len(b) if incl else 0
    t=t[:i]+new+t[j:]
cut("    /// When another of our builders can first be building at `at`: a constructor we have","    /// The guards our lab can have at `at` by `by` seconds",'''    /// When another of our builders has an extractor up at `at`: the one whose plan holds it (`plans`), when it is through with
    /// the building in hand and the jobs planned before it. With none, nobody has it, and the commander is worth all it brings.
    /// Until v1a259 any constructor had every open spot, and so did the first one a begun plant would make: over nine real games
    /// (85 prices to 6:00, `other_close.py`) the spot was told taken in 48 s at the median and stood after 114 s or never, 65 % later
    /// than twice the time told. The extractor 6 s from the commander fell from 5,803 to 181 the second the plant was begun,
    /// the constructor built a Solar first, and the first extractor stood at 2:59 (v1a251 the same; both lost)
    pub(crate) fn other_builder_at(&self, g: &Game, at: Vec3, me: i32) -> f32 {
        let is_mex = |def: i32| self.def(def).is_some_and(|d| d.is_mex());
        self.plans
            .iter()
            .filter(|(&id, _)| id != me)
            .filter_map(|(id, plan)| {
                let q = self.world.own.get(id)?;
                // its building's metal over what it spends a second, walk and all (`Own::spend`), less the time since
                let busy = match q.job {
                    crate::world::Job::Build { def, .. } if q.spend > 0.0 => {
                        self.def(def).map_or(0.0, |x| (x.cost_m / q.spend - seconds(g.frame - q.job_frame)).max(0.0))
                    }
                    _ => 0.0,
                };
                planned_by(plan.jobs.iter().map(|(p, _)| (p.busy, is_mex(p.def) && p.pos.d2(&at) <= g.extractor_radius())))
                    .map(|t| busy + t)
            })
            .fold(f32::INFINITY, f32::min)
    }

''')
a='''    /// The first unit of a kind (`want`) our lab can stand at `at`, as first_guard reads it: (its def, the seconds until it
'''
cut("        self.first_from_lab(g, at, None, |u| self.is_fighter(u) && !u.flies)\n    }\n","        let com = self.def(self.our_com)?;","")
t=t.replace("    fn first_guard(&self, g: &Game, at: Vec3) -> Option<(i32, f32, f32)> {\n","    /// (its def, the seconds until it is there, the seconds each one takes)\n    fn first_guard(&self, g: &Game, at: Vec3) -> Option<(i32, f32, f32)> {\n",1)
cut("                // what it has to make first: the rest of its own frame and of the unit in its yard","                l.options\n","")
cut("                    .filter(|u| want(u) && u.speed > 0.0)\n","            })\n            .collect();",'''                    .filter(|u| self.is_fighter(u) && !u.flies && u.speed > 0.0)
                    .map(move |u| {
                        let each = u.build_time / l.build_speed.max(f32::EPSILON);
                        (u, *p, t + each, each)
                    })
''')
cut("/// How many of `open` lie nearer to a builder","#[cfg(test)]\nmod stood_tests","")
t=t.replace("    use super::{first_nearer, mex_stands, spots_before, stood_per_loss, unheld_secs};","    use super::{mex_stands, stood_per_loss, unheld_secs};")
cut("/// When another builder can be at a spot: the soonest of","/// Whether a plan of ours sets when theirs can have a lab",'''/// When a planned job is done, from the jobs of its builder in order: (the seconds each takes, walk and all, whether it is the one asked for)
fn planned_by(jobs: impl Iterator<Item = (f32, bool)>) -> Option<f32> {
    let mut t = 0.0;
    for (busy, it) in jobs {
        t += busy;
        if it {
            return Some(t);
        }
    }
    None
}

#[cfg(test)]
mod planned_by_tests {
    use super::planned_by;

    /// v1a259 0:26: the plant's constructor had no plan yet, and later a Solar: the commander's extractor is nobody else's
    #[test]
    fn a_spot_in_nobodys_plan_is_nobodys() {
        assert_eq!(planned_by([].into_iter()), None);
        assert_eq!(planned_by([(92.0, false)].into_iter()), None);
    }

    /// The opposite case: the one whose plan holds it has it, after what it does first
    #[test]
    fn a_planned_spot_is_had_after_the_jobs_before_it() {
        assert_eq!(planned_by([(20.0, false), (30.0, true), (40.0, true)].into_iter()), Some(50.0));
    }
}

''')
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
p='core-rs/src/brain/jobs/mex.rs'; t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if t.count('\r\n')>t.count('\n')/2 else '\n'; t=t.replace('\r\n','\n')
cut("            // the open spots, which a constructor builds from the nearest","            let stands_for","            // how long one of ours stands\n")
cut("                    self.other_builder_at(g, eco, s.pos, bid, &free, d.build_time)\n","                } else {","                    self.other_builder_at(g, s.pos, bid)\n")
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
