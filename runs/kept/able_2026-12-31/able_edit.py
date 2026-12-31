p='core-rs/src/brain/econ.rs'; t=open(p,encoding='utf8',newline='').read(); nl='\r\n' if t.count('\r\n')>t.count('\n')/2 else '\n'; t=t.replace('\r\n','\n')
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:90]); t=t.replace(a,b)
r("/// A job a crew of builders can take: its gain, what it brings a second once done, the seconds it takes, whether our builders can\n/// do it or only the new constructors, whether it is a metal spot, and its price (metal-eq)",
"/// A job a crew of builders can take: its gain, what it brings a second once done, the seconds it takes, what is built (none: a\n/// reclaim), whether it is a metal spot, and its price (metal-eq)")
r("    secs: f32,\n    ours: bool,\n    spot: bool,","    secs: f32,\n    opt: Option<i32>,\n    spot: bool,")
r("Our builders are free at `frees` (the\n/// first `not_spot` of them take no spot), `new` constructors","Our builders are free at `frees` (with\n/// whether it takes no spot and its kind) and take what their kind can do (`able`), `new` constructors")
r("/// had upgraded 6 by 12:00. No side of 31 in our 4v4 replays began one with fewer than 4 of its own and 13 of the side's\n",
"""/// had upgraded 6 by 12:00. No side of 31 in our 4v4 replays began one with fewer than 4 of its own and 13 of the side's
/// What ours can do was read off the idle ones alone: an upgrade was the new constructor's own while each of the 3-5 advanced ones a
/// team had was at work (88 of 148 jobs, v1a256 and v1a258), so we made 12-22 by 20:00 for 18-20 upgraded extractors, the
/// winners of ten recorded team games 5 for 17 (`runs/kept/space_2026-12-31/adv_con.py`)
""")
r("fn crew_takes(jobs: &[CrewJob], frees: &[f32], not_spot: usize, new: (usize, f32, f32), purse: (f32, f32), h: f32) -> Vec<(usize, usize, f32, f32)> {\n    let mut free = frees.to_vec();",
"""fn crew_takes(
    jobs: &[CrewJob],
    frees: &[(f32, bool, i32)],
    able: impl Fn(i32, Option<i32>) -> bool,
    new: (usize, f32, f32),
    purse: (f32, f32),
    h: f32,
) -> Vec<(usize, usize, f32, f32)> {
    let mut free: Vec<f32> = frees.iter().map(|x| x.0).collect();""")
r("""        let from = if !x.ours { frees.len() } else if x.spot { not_spot } else { 0 };
        let Some(i) = (from..free.len()).min_by(""","""        let can = |i: usize| frees.get(i).is_none_or(|&(_, no_spot, kind)| !(x.spot && no_spot) && able(kind, x.opt));
        let Some(i) = (0..free.len()).filter(|&i| can(i)).min_by(""")
# tests
r("CrewJob { v, brings, secs, ours: false, spot: true, price }","CrewJob { v, brings, secs, opt: Some(7), spot: true, price }")
r("&[], 0, (4, 40.0","&[], |_, _| true, (4, 40.0",2); r("&mex, &[], 0, (1,","&mex, &[], |_, _| true, (1,")
r("[0, 60, 120]);\n    }\n","""[0, 60, 120]);
    }

    /// v1a256, 8:54-21:14: an advanced constructor of ours at work does the next upgrades, and a new one brings little. The
    /// opposite: with a plain one alone (kind 1), which upgrades nothing, both upgrades are the new one's
    #[test]
    fn an_upgrade_waits_for_the_advanced_constructor_we_have() {
        let job = |v: f32| CrewJob { v, brings: 6.0, secs: 90.0, opt: Some(7), spot: true, price: 780.0 };
        let worth = |frees: &[(f32, bool, i32)], new: usize| -> f32 {
            crew_takes(&[job(1000.0), job(900.0)], frees, |kind, _| kind == 2, (new, 40.0, 700.0), (100.0, 20.0), 700.0).iter().map(|t| t.2).sum()
        };
        let brings = |frees: &[(f32, bool, i32)]| worth(frees, 1) - worth(frees, 0);
        assert!(brings(&[(20.0, false, 2)]) * 4.0 < brings(&[(20.0, false, 1)]), "{} {}", brings(&[(20.0, false, 2)]), brings(&[(20.0, false, 1)]));
        assert_eq!(worth(&[(20.0, true, 2)], 0), 0.0);
    }
""")
r("            ask.kinds.push(kind);\n        }\n","            ask.kinds.push(kind);\n        }\n") 
# spare count and shared
i=t.index("        let spare = self\n            .world\n"); j=t.index("        // what the spare builders can build: a job none of them can",i); t=t[:i]+t[j:]
i=t.index("        // what the spare builders can build: a job none of them can"); j=t.index("        let spare_defs: Vec<i32> = self",i)
t=t[:i]+"        // the kinds of the spare builders: they take the best jobs their kind can build before the new one (the skip below)\n"+t[j:]
i=t.index("        let shared = |job: i32| {\n"); j=t.index("        // every job it could take: (value begun on arrival",i)
t=t[:i]+"""        // whether a builder of a kind does a job: builds it, or reclaims (none)
        let able = |kind: i32, job: Option<i32>| {
            self.def(kind).is_some_and(|x| job.map_or(x.can_reclaim && x.reclaim_speed > 0.0, |o| x.options.contains(&o)))
        };
"""+t[j:]
r("        // shared with our builders). A constructor builds","        // what is built). A constructor builds")
r("its seconds, whether our builders can do it too, its price\n        let mut jobs: Vec<(f32, f32, f32, bool, f32)>","its seconds, what is built (none: a reclaim), its price\n        let mut jobs: Vec<(f32, f32, f32, Option<i32>, f32)>")
r("        let mut frees: Vec<(bool, f32)> = self","        let frees: Vec<(f32, bool, i32)> = self")
r("            .map(|o| (no_spot.contains(&o.id), match o.job {","            .map(|o| (match o.job {")
r("                |p| p.jobs.iter().map(|(j, _)| j.busy).sum::<f32>(),\n            )))","                |p| p.jobs.iter().map(|(j, _)| j.busy).sum::<f32>(),\n            ), no_spot.contains(&o.id), o.def))")
r("                    .map(|_| (false, build)),","                    .map(|(_, &(_, u, _))| (build, false, u)),")
r("        frees.sort_by_key(|x| !x.0);\n        let not_spot = frees.iter().filter(|x| x.0).count();\n        let frees: Vec<f32> = frees.into_iter().map(|x| x.1).collect();\n","")
r("        // (those whose own job list holds no extractor first: the open spots are not theirs, `no_spot`)","        // (with whether its own job list holds no extractor: the open spots are not its, `no_spot`; and its kind)")
r("tt - build + tb, shared(opt), d.value(ev)","tt - build + tb, Some(opt), d.value(ev)")
r("lives(build + used) * v, 0.0, used, true, 0.0","lives(build + used) * v, 0.0, used, None, 0.0")
i=t.index("        let shared_jobs: usize = cv\n"); j=t.index("        // each spot's outcome, kept for the pick's update",i); t=t[:i]+t[j:]
r("opt, shared(opt), &ext) else {","opt, &ext) else {")
r("            if shared(opt) && jobs.iter().filter(|j| j.3).count() + shared_jobs <= spare {","            if jobs.len() + kind.open.len() <= spare_defs.iter().filter(|&&k| able(k, Some(opt))).count() {")
r("while they outnumber every shared\n            // job there is (those valued so far and every open spot of each extractor they share), none","while those who build this\n            // kind outnumber every job there is (those valued so far and every open spot of the kind), none")
r("ours: j.3, spot: i","opt: j.3, spot: i")
r("crew_takes(&jobs, &frees, not_spot, (k,","crew_takes(&jobs, &frees, able, (k,")
r('if jobs[j].ours { "s" } else { "" }','if frees.iter().any(|x| able(x.2, jobs[j].opt)) { "s" } else { "" }')
r('spare={spare} want','spare={} want'); r("frees.iter().map(|v| format!(\"{v:.0}\")).collect::<Vec<_>>().join(\"/\"),\n                ask.want","frees.iter().map(|v| format!(\"{:.0}\", v.0)).collect::<Vec<_>>().join(\"/\"),\n                spare_defs.len(),\n                ask.want")
# SpotKind
r("    pub over: f32,\n    pub shared: bool,\n","    pub over: f32,\n")
r("opt: i32, shared: bool, ext: &Extractors) -> Option<SpotKind>","opt: i32, ext: &Extractors) -> Option<SpotKind>")
r("full, d), shared, open:","full, d), open:")
r("SpotKind { opt, paces, over, shared, ref open }","SpotKind { opt, paces, over, ref open }")
r("best = Some((v, rate, dur, shared, d.value(ev)));","best = Some((v, rate, dur, Some(opt), d.value(ev)));")
r("best = Some((job.0, job.1, job.2, shared, d.value(ev)));","best = Some((job.0, job.1, job.2, Some(opt), d.value(ev)));")
r("seconds it holds a builder, shared with our builders); none when","seconds it holds a builder, what is built); none when")
r("    ) -> Option<(f32, f32, f32, bool, f32)> {","    ) -> Option<(f32, f32, f32, Option<i32>, f32)> {")
open(p,'w',encoding='utf8',newline='').write(t.replace('\n',nl))
