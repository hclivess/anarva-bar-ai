def ed(p,prs):
    t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in t else '\n'; t=t.replace('\r\n','\n')
    for a,b in prs:
        assert t.count(a)==1,(p,a[:80],t.count(a)); t=t.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
ed('core-rs/src/build.rs',[
("""    pub fn fits(&mut self, g: &Ground, def: i32, p: Vec3, facing: i32) -> Option<(f32, f32)> {
        let span = self.span(g);
        self.kinds.get(&def).and_then(|k| self.fits_in(k, g, p.x, p.z, facing, span))
    }
""","""    pub fn fits(&mut self, g: &Ground, def: i32, p: Vec3, facing: i32) -> Option<(f32, f32)> {
        self.fits_without(g, def, p, facing, &[])
    }
    /// The same once the buildings `gone` are reclaimed (`Brain::over_old`)
    pub fn fits_without(&mut self, g: &Ground, def: i32, p: Vec3, facing: i32, gone: &[i32]) -> Option<(f32, f32)> {
        let span = self.span(g);
        self.kinds.get(&def).and_then(|k| self.fits_in(k, g, p.x, p.z, facing, span, gone))
    }
"""),
("    fn fits_in(&self, k: &Kind, g: &Ground, px: f32, pz: f32, facing: i32, span: (f32, f32)) ->","    #[allow(clippy::too_many_arguments)]\n    fn fits_in(&self, k: &Kind, g: &Ground, px: f32, pz: f32, facing: i32, span: (f32, f32), gone: &[i32]) ->"),
("                // what stands on the square\n                let o = self.at[(sx + sz * self.w) as usize];\n                if o != 0 && !self.shares(","                // what stands on the square\n                let o = self.at[(sx + sz * self.w) as usize];\n                if o != 0 && !gone.contains(&o) && !self.shares("),
("self.fits_in(k, g, v.0, v.1, facing, span).filter","self.fits_in(k, g, v.0, v.1, facing, span, &[]).filter"),
("self.fits_in(k, g, px, pz, facing, span).filter","self.fits_in(k, g, px, pz, facing, span, &[]).filter"),
("""    #[test]
    fn the_engine_does_not_see_a_labs_way_out() {
""","""    /// v1a256: 89 Solar Collectors stood where an Advanced Fusion Reactor found no ground. Ground is free once what stands on it is
    /// reclaimed. The opposite: a second building there, not to be reclaimed, still blocks it
    #[test]
    fn ground_is_free_without_what_is_to_be_reclaimed() {
        let (mut s, c) = flat();
        let (g, p) = (Ground { c: &c, w: 64, h: 64 }, Vec3::new(256.0, 10.0, 256.0));
        s.lands(7, 1, Vec3::new(240.0, 10.0, 256.0), 0);
        assert_eq!((s.fits(&g, 1, p, 0), s.fits_without(&g, 1, p, 0, &[7])), (None, Some((256.0, 256.0))));
        s.lands(8, 1, Vec3::new(272.0, 10.0, 256.0), 0);
        assert_eq!(s.fits_without(&g, 1, p, 0, &[7]), None);
    }

    #[test]
    fn the_engine_does_not_see_a_labs_way_out() {
"""),
])
ed('core-rs/src/game.rs',[
("""    pub fn can_build_at(&self, def: c_int, p: Vec3, facing: i32) -> bool {
""","""    pub fn can_build_at(&self, def: c_int, p: Vec3, facing: i32) -> bool {
        self.can_build_without(def, p, facing, &[])
    }

    /// The same once our buildings `gone` are reclaimed
    pub fn can_build_without(&self, def: c_int, p: Vec3, facing: i32, gone: &[i32]) -> bool {
"""),
("self.sites.borrow_mut().fits(&g, def, p, facing).is_some()","self.sites.borrow_mut().fits_without(&g, def, p, facing, gone).is_some()"),
])
ed('core-rs/src/brain/mod.rs',[
("""    /// per def, where its last ring walk found a site""","""    /// def -> the ground old generators of ours stand on that takes it, and those generators (`Brain::over_old`), on what ground
    pub site_old: std::cell::RefCell<BTreeMap<i32, ((u64, u64), Option<(Vec3, Vec<i32>)>)>>,
    /// per def, where its last ring walk found a site"""),
("            site_ok: Default::default(),\n","            site_ok: Default::default(),\n            site_old: Default::default(),\n"),
])
ed('core-rs/src/brain/site.rs',[
("""    /// The stand in the water a generator of `def` goes up on:""","""    /// The generators of ours a building of `def` at `p` would stand on: finished ones that make energy and nothing else
    pub fn old_under(&self, g: &Game, def: i32, p: Vec3) -> Vec<i32> {
        let Some(on) = self.def(def).map(|d| body(d, p, 0)) else { return Vec::new() };
        self.old_energy(g).filter(|q| q.2.overlaps(&on)).map(|q| q.0).collect()
    }

    /// Our finished buildings that only make energy: id, what they make, their ground
    fn old_energy<'a>(&'a self, g: &'a Game) -> impl Iterator<Item = (i32, f32, Rect2)> + 'a {
        self.world.own.values().filter(|o| o.done).filter_map(move |o| {
            let d = self.def(o.def).filter(|d| !d.mobile && !d.factory && !d.need_geo && d.weapons.is_empty())?;
            let e = super::econ::energy_rate(d, g);
            (e > 0.0).then(|| (o.id, e, body(d, o.pos, 0)))
        })
    }

    /// The ground a generator of `def` can have by reclaiming smaller ones of ours: where the least energy is given up for it, among
    /// the places centred on one of them. Owner, 2026-12-31: "why dont you reclaim old solars??? why do you not know how to scale????".
    /// v1a256 kept 89 Solar Collectors and 82 Wind Turbines to 45:00 and built no Advanced Fusion Reactor in 87 minutes. Whether it
    /// pays is its price's to say (`job_energy`). Worked out once for the ground as it stands
    pub fn over_old(&self, g: &Game, def: i32) -> Option<(Vec3, Vec<i32>)> {
        let d = self.def(def).filter(|d| !d.need_geo)?;
        let key = (self.base_gen, self.claims_ground());
        if let Some((_, x)) = self.site_old.borrow().get(&def).filter(|x| x.0 == key) {
            return x.clone();
        }
        let olds: Vec<_> = self.old_energy(g).collect();
        let mut at: Vec<(f32, Vec3, Vec<i32>)> = olds
            .iter()
            .filter_map(|o| {
                let p = Vec3::new(snap((o.2.x0 + o.2.x1) / 2.0, d.xsize), self.home.y, snap((o.2.z0 + o.2.z1) / 2.0, d.zsize));
                let on = body(d, p, 0);
                let (e, ids) = olds.iter().filter(|q| q.2.overlaps(&on)).fold((0.0, Vec::new()), |(e, mut v), q| {
                    v.push(q.0);
                    (e + q.1, v)
                });
                (e < super::econ::energy_rate(d, g) && g.can_build_without(def, p, 0, &ids)).then_some((e, p, ids))
            })
            .collect();
        at.sort_by(|a, b| a.0.total_cmp(&b.0));
        let half = super::econ::footprint_half(d);
        let sg = std::cell::OnceCell::new();
        let found = at.into_iter().find(|(_, p, _)| {
            let sg = sg.get_or_init(|| self.site_ground(g, def, d));
            let b = block(g, d, *p, 0);
            !sg.lanes.iter().any(|l| l.overlaps(&b)) && !self.killed_site(*p, half) && !(self.may_shut(sg, &b) && self.shuts(&sg.grounds, b, &sg.walkers))
        });
        let found = found.map(|x| (x.1, x.2));
        self.site_old.borrow_mut().insert(def, (key, found.clone()));
        found
    }

    /// The stand in the water a generator of `def` goes up on:"""),
])
ed('core-rs/src/brain/econ.rs',[
("        self.claims.retain(|c| own.get(&c.2).is_some_and(|o| matches!(o.job, Job::Build { def, .. } if def == c.0)));\n",
"""        // (one that reclaims old generators for the building it puts there next keeps its ground: `clears`)
        let next = &self.plan_next;
        self.claims.retain(|c| {
            own.get(&c.2).is_some_and(|o| match o.job {
                Job::Build { def, .. } => def == c.0,
                Job::Reclaim(at) => at == c.1 && next.get(&c.2) == Some(&(c.0, c.1)),
                _ => false,
            })
        });
"""),
("        let ret = if held { 0 } else { self.build_order(g, bid, j.def, j.pos) };\n",
"""        if !held && self.clears(g, bid, &j) {
            return Some(true);
        }
        let ret = if held { 0 } else { self.build_order(g, bid, j.def, j.pos) };
"""),
("    /// Builder `w` eats the lab at `at`:","""    /// Whether old generators stand where `j` goes up (`over_old`): `bid` reclaims them first, and the building is its next job on that
    /// ground, held for it. The engine drops a build order on ground that is taken the moment it is given (Recoil
    /// `CBuilderCAI::GiveCommandReal`, `IsBuildPosBlocked`), so it can't be queued behind the reclaims
    fn clears(&mut self, g: &mut Game, bid: i32, j: &Pick) -> bool {
        let olds = if j.what == "energy" { self.old_under(g, j.def, j.pos) } else { Vec::new() };
        if olds.is_empty() || !self.chain(g, bid, "job") {
            return false;
        }
        for (i, &o) in olds.iter().enumerate() {
            g.reclaim_unit(bid, o, if i == 0 { 0 } else { crate::game::OPT_SHIFT });
        }
        g.log(&format!(
            "[ANV-CLEAR] f={} u={bid} {} old generators for {} at ({:.0},{:.0}) v={:.0}",
            g.frame,
            olds.len(),
            self.def(j.def).map_or("?", |d| d.name.as_str()),
            j.pos.x,
            j.pos.z,
            j.value
        ));
        self.eats_now(g.frame, bid, j.pos);
        self.claims.push((j.def, j.pos, bid));
        self.plan_next.insert(bid, (j.def, j.pos));
        // and its site search finds that ground first, once it is free
        self.site_ok.borrow_mut().insert(j.def, (Default::default(), self.home, j.pos));
        true
    }

    /// Builder `w` eats the lab at `at`:"""),
])
