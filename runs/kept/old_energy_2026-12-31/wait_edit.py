exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/site.rs',[
("    /// Our finished buildings that only make energy:","""    /// The seconds from now to the first power put into a building of `def` at `p`, `walk` seconds off, by a builder of kind `b`: the old
    /// generators there are reclaimed first
    pub fn begins_in(&self, g: &Game, b: &Def, walk: f32, def: i32, p: Vec3) -> f32 {
        let old = self.old_under(g, def, p);
        begins(walk, old.iter().filter_map(|u| Some(self.def(self.world.own.get(u)?.def)?.build_time)), b.reclaim_speed)
    }

    /// Our finished buildings that only make energy:"""),
("/// Of our generators (`olds`: id, energy, ground)","""/// A walk of `walk` seconds and then the reclaim of what takes `works` to build, at `speed`: when what goes up there can begin. Its energy was
/// kept from the end of the walk on, and an Advanced Solar Collector with 50 s of clearing before it was `64 short` when its turn came: the old
/// one reclaimed for nothing (sim el_old_1, 10:15)
fn begins(walk: f32, works: impl Iterator<Item = f32>, speed: f32) -> f32 {
    walk + works.sum::<f32>() / speed.max(f32::EPSILON)
}

/// Of our generators (`olds`: id, energy, ground)"""),
("    use super::{old_on, Rect2};\n","""    use super::{begins, old_on, Rect2};

    /// 7 s of walk and a Solar Collector of 2,600 work at 80 a second. The opposite: on free ground only the walk
    #[test]
    fn a_building_on_old_ground_begins_after_the_reclaim() {
        assert_eq!(begins(7.0, [2600.0].into_iter(), 80.0), 39.5);
        assert_eq!(begins(7.0, [].into_iter(), 80.0), 7.0);
    }
"""),
])
ed('core-rs/src/brain/econ.rs',[
("            let walk = self.walk_own(b, at, j.pos, b.build_distance);\n            let secs = self.frame_secs(b, d, j.pos);\n            match self.e_frame(","            let walk = self.begins_in(g, b, self.walk_own(b, at, j.pos, b.build_distance), j.def, j.pos);\n            let secs = self.frame_secs(b, d, j.pos);\n            match self.e_frame("),
('        let olds = if j.what == "energy" { self.old_under(g, j.def, j.pos) } else { Vec::new() };\n','        let olds = self.old_under(g, j.def, j.pos);\n'),
("                let walk = self.walk_own(b, at, j.pos, b.build_distance);\n                let secs = self.frame_secs(b, d, j.pos);\n                self.e_frame(","                let walk = self.begins_in(g, b, self.walk_own(b, at, j.pos, b.build_distance), j.def, j.pos);\n                let secs = self.frame_secs(b, d, j.pos);\n                self.e_frame("),
])
ed('core-rs/src/brain/jobs/energy.rs',[("let clear = work / b.build_speed.max(","let clear = work / b.reclaim_speed.max(")])
