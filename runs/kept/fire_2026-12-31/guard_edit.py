exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
E={}
E['core-rs/src/brain/team.rs']=[
("""how long it plans ahead for itself (`grows`)
    static GROW: std::cell::RefCell<Vec<(i32, i32, i32, f32, bool, f32)>>""","""how long it plans ahead for itself, where its base is (`grows`)
    static GROW: std::cell::RefCell<Vec<(i32, i32, i32, f32, bool, f32, [f32; 2])>>"""),
("""through them first. `None` for a guard
pub fn grows(ally: i32, team: i32, frame: i32, secs: f32, h: f32) -> Option<f32> {""","""through them first. A guard gets where the base it guards is, and how many guard it. As numbers, for the tape: `[1, seconds]`,
/// `[0, x, z, guards]`, or nothing while nobody is named
pub fn grows(ally: i32, team: i32, frame: i32, secs: f32, h: f32, home: [f32; 2]) -> Vec<f64> {"""),
("""        r.push((ally, team, frame, secs, it, h));
        it.then_some(guards)
""","""        let count = others().count();
        let guarded = others().find(|a| a.4).map(|a| a.6);
        r.push((ally, team, frame, secs, it, h, home));
        match guarded {
            _ if it => vec![1.0, f64::from(guards)],
            Some(at) => vec![0.0, f64::from(at[0]), f64::from(at[1]), count as f64],
            None => Vec::new(),
        }
"""),
("grows(95, t, f, s, 600.0 + t as f32).is_some())","grows(95, t, f, s, 600.0 + t as f32, [t as f32; 2]).first() == Some(&1.0))"),
("        assert_eq!(grows(95, 2, 900 + 2430, 90.0, 340.0), Some(603.0),","        let guard = grows(95, 1, 900 + 2430, 60.0, 601.0, [1.0; 2]);\n        assert_eq!(guard, [0.0, 2.0, 2.0, 2.0], \"a guard: whose base, and that two guard it\");\n        assert_eq!(grows(95, 2, 900 + 2430, 90.0, 340.0, [2.0; 2]), [1.0, 603.0],"),
("assert!(grows(96, 1, 300, 60.0, 600.0).is_none() && grows(96, 1, 600, 60.0, 600.0).is_none());","assert!(grows(96, 1, 300, 60.0, 600.0, [0.0; 2]).is_empty() && grows(96, 1, 600, 60.0, 600.0, [0.0; 2]).is_empty());"),
("""&format!("Anv_grows {secs} {h}"), || grows(ally, team, frame, secs, h).map(f64::from).into_iter().collect());
        self.guard_h = told.first().map_or(0.0, |&x| x as f32);
        let it = !told.is_empty();
""","""&format!("Anv_grows {secs} {h} {} {}", self.home.x, self.home.z), || grows(ally, team, frame, secs, h, [self.home.x, self.home.z]));
        (self.guard_h, self.guarded) = match told[..] {
            [_, guards] => (guards as f32, None),
            [_, x, z, n] => (0.0, Some((Vec3 { x: x as f32, y: 0.0, z: z as f32 }, n as f32))),
            _ => (0.0, None),
        };
        let it = told.first() == Some(&1.0);
"""),
]
E['core-rs/src/brain/mod.rs']=[
("    pub guard_h: f32,","    pub guard_h: f32,\n    /// the base of the one of us who grows, and how many guard it, ours among them (`raid_ctx`); none for it\n    pub guarded: Option<(Vec3, f32)>,"),
("            guard_h: 0.0,","            guard_h: 0.0,\n            guarded: None,"),
]
E['core-rs/src/play.rs']=[
("""self.frame, told(1), told(2));
                got.map_or(n(0.0), |h| format!("{}\\t{}", n(1.0), n(f64::from(h))))
""","""self.frame, told(1), told(2), [told(3), told(4)]);
                std::iter::once(n(got.len() as f64)).chain(got.iter().map(|&x| n(x))).collect::<Vec<_>>().join("\\t")
"""),
]
E['core-rs/src/brain/army.rs']=[
("""        let worth: Vec<(Vec3, &Def, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|b| (o, b)))
            .filter(|(_, b)| !b.mobile)
            .map(|(o, b)| {
                let spot = if b.extracts > 0.0 {
                    self.spots
                        .iter()
                        .map(|s| (s.pos.d2(&o.pos), s.metal))
                        .min_by(|x, y| x.0.total_cmp(&y.0))
                        .map_or(0.0, |x| x.1)
                        * b.extracts
                } else {
                    0.0
                };
                let makes =
                    b.make_m + spot + ((b.make_e - b.upkeep_e) / ev.max(f32::EPSILON)).max(0.0);
                (o.pos, b, b.value(ev) + makes * self.h)
            })
            .chain(field)
            .collect();
""","""        let stands = |pos: Vec3, b: &Def| {
            let spot = if b.extracts > 0.0 {
                self.spots
                    .iter()
                    .map(|s| (s.pos.d2(&pos), s.metal))
                    .min_by(|x, y| x.0.total_cmp(&y.0))
                    .map_or(0.0, |x| x.1)
                    * b.extracts
            } else {
                0.0
            };
            let makes = b.make_m + spot + ((b.make_e - b.upkeep_e) / ev.max(f32::EPSILON)).max(0.0);
            b.value(ev) + makes * self.h
        };
        // and the base of the one of us who grows, each of its guards its share of it: it makes no army of its own (`team::grows`).
        // Practice games es_gx_1 to 3: nobody made what it left out, the side's army 14 to 18k against theirs of 22 to 24k at 16:00,
        // where it led in each without the role. Counted whole by each, every guard would arm against the same raid
        let guarded = self.guarded.into_iter().flat_map(|(base, n)| {
            let nearer = move |p: &Vec3| p.d2(&base) < p.d2(&home);
            let all = self.world.ally_bld.values().filter(move |b| nearer(&b.1));
            all.filter_map(move |&(k, at)| self.def(k).filter(|b| !b.mobile).map(|b| (at, b, n)))
        });
        let worth: Vec<(Vec3, &Def, f32)> = self
            .world
            .own
            .values()
            .filter(|o| o.done)
            .filter_map(|o| self.def(o.def).map(|b| (o, b)))
            .filter(|(_, b)| !b.mobile)
            .map(|(o, b)| (o.pos, b, stands(o.pos, b)))
            .chain(guarded.map(|(at, b, n)| (at, b, stands(at, b) / n.max(1.0))))
            .chain(field)
            .collect();
"""),
]
# all anchors are looked up before anything is written
bad=0
for p,es in E.items():
    s=open(p,encoding='utf8',newline='').read().replace('\r\n','\n')
    for a,_ in es:
        if s.count(a)!=1: bad+=1; print(p,s.count(a),repr(a[:110]))
if bad: raise SystemExit(f'{bad} anchors do not fit, nothing written')
for p,es in E.items(): ed(p,es)
print('written')
