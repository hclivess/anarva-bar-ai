exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/army.rs',[
("""        // their armed units: def, place, reach, speed, how far an unseen one may be from its place
        let mut armed: Vec<(i32, Vec3, f32, f32, f32)> = self""",
"""        // their armed units: def, place, reach, speed. One out of sight is counted in full where it was last seen, and nowhere
        // else. Counted for the share of all the ground it could have run to since, one out of sight for a minute was next to
        // nothing: of 121 parties of v1a258, 260 and 262, told 2.3 to 1 for them, 63 were beaten, and what stood at the goal
        // was told at 0.34 of strength a metal against 0.94 for ours. Their fighters are 0.18 of that run away after four
        // minutes, and by the last place alone what stood at the goals was missed by 11-35% less (`where_model.py`)
        let mut armed: Vec<(i32, Vec3, f32, f32)> = self"""),
("""            .map(|(e, d)| {
                let u = if e.los || e.radar { 0.0 } else { e.uncertainty(&self.defs, f, d.speed) };
                (d.id, e.pos, d.range_ground, d.speed, u)
            })
            .collect();
        // by kind (stable""","""            .map(|(e, d)| (d.id, e.pos, d.range_ground, d.speed))
            .collect();
        // by kind (stable"""),
("""every armed enemy whose reach plus its run covers it, an unseen one for the
        // share of the disc it may have crossed that does (as the hunt reads it)
        // (each enemy once, at the most of it any of the places `at` sees)
""","""every armed enemy whose reach plus its run from its last place covers it
        // (each enemy once)
"""),
("""            for (id, w) in armed.iter().filter_map(|&(id, pos, reach, speed, u)| {
                    let w = |near: f32| if u > near { (near / u).powi(2) } else { 1.0 };
                    let on_legs = {
                        let near = reach + speed * tick;
                        let r = near + u;
                        let in_box = pos.x >= bx.0 - r && pos.x <= bx.2 + r && pos.z >= bx.1 - r && pos.z <= bx.3 + r;
                        (in_box && legs.iter().any(|&(a, b)| seg_dist(pos, a, b) <= r)).then(|| w(near))
                    };
                    at.iter()
                        .filter_map(|&(p, t)| {
                            let near = reach + speed * t;
                            (pos.d2(&p) <= near + u).then(|| w(near))
                        })
                        .chain(on_legs)
                        .reduce(f32::max)
                        .map(|w| (id, w))
            }) {
                match out.last_mut() {
                    Some(l) if l.0 == id => l.1 += w,
                    _ => out.push((id, w)),
                }
            }""","""            for &(id, ..) in armed.iter().filter(|&&(_, pos, reach, speed)| {
                let r = reach + speed * tick;
                let in_box = pos.x >= bx.0 - r && pos.x <= bx.2 + r && pos.z >= bx.1 - r && pos.z <= bx.3 + r;
                at.iter().any(|&(p, t)| pos.d2(&p) <= reach + speed * t) || in_box && legs.iter().any(|&(a, b)| seg_dist(pos, a, b) <= r)
            }) {
                match out.last_mut() {
                    Some(l) if l.0 == id => l.1 += 1.0,
                    _ => out.push((id, 1.0)),
                }
            }"""),
])
