# a pack razes as a pack: its guns together, told once, closed beside packs of its size, paid at the share such hunts meet
p='core-rs/src/brain/army.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[
("""            // the buildings it may kill while we close: its time to kill each, the value, where, its dark metal
            let near_all = std::cell::OnceCell::new();
""","""            // the armed ones that stand with it, itself among them, by kind: they raze together
            let mates = std::cell::OnceCell::new();
            let mates = || -> &Vec<(i32, f32)> {
                mates.get_or_init(|| {
                    super::econ::merge_kinds(
                        &armed.iter().filter(|a| a.5 == rid || a.1.d2(&rpos) + a.4 <= a.2).map(|a| (a.0, 1.0)).collect::<Vec<_>>(),
                    )
                })
            };
            let many = || mates().iter().map(|x| x.1).sum::<f32>().max(1.0);
            let pack_dps = |od: &Def, own: f32| mates().iter().filter_map(|&(k, n)| self.def(k).map(|d| n * self.defs.dps(d, od))).sum::<f32>().max(own);
            // the buildings it may kill while we close: its time to kill each, the value, where, its dark metal
            let near_all = std::cell::OnceCell::new();
"""),
("                    let kill = if o.done { od.kill_secs(hp, dps) } else { hp / dps };\n                    (dps > 0.0)","                    let all = pack_dps(od, dps);\n                    let kill = if o.done { od.kill_secs(hp, all) } else { hp / all };\n                    (dps > 0.0)"),
("(dps > 0.0).then(|| (od.kill_secs(od.health, dps), od.value(ev), at, dark))\n                }))\n                .collect())\n            };\n            // which of them it gets to","(dps > 0.0).then(|| (od.kill_secs(od.health, pack_dps(od, dps)), od.value(ev), at, dark))\n                }))\n                .collect())\n            };\n            // which of them it gets to"),
("""                let pack: Vec<(i32, f32)> = super::econ::merge_kinds(
                    &armed
                        .iter()
                        .filter(|a| a.5 == rid || a.1.d2(&rpos) + a.4 <= a.2)
                        .map(|a| (a.0, 1.0))
                        .collect::<Vec<_>>(),
                );
                raid_stops(
""","""                let pack = mates();
                raid_stops(
"""),
("self.force_of(&kinds, &pack).strength() >= self.force_of(&pack, &kinds).strength();\n                        match beaten","self.force_of(&kinds, pack).strength() >= self.force_of(pack, &kinds).strength();\n                        match beaten"),
("let tours: std::cell::RefCell<BTreeMap<i32, f32>> = Default::default();","let tours: std::cell::RefCell<BTreeMap<i32, (f32, f32)>> = Default::default();"),
("                tours.borrow_mut().insert(rid, whole);\n","                tours.borrow_mut().insert(rid, (whole, many()));\n"),
("* self.army.razes.share(f, whole);\n                saved += kept;\n","* self.army.razes.share(f, whole, many());\n"),
("let (saved, loss) = at_share(saved - pt[2], pt[2], rd.value(ev), lp[0] + lp[2], lp[1], shares);","let (saved, loss) = at_share(saved - pt[2], pt[2], kept, rd.value(ev), lp[0] + lp[2], lp[1], shares);"),
("            for (rid, whole) in tours.into_inner() {\n                self.army.razes.tell(rid, f, whole, h);\n","            for (rid, (whole, many)) in tours.into_inner() {\n                self.army.razes.tell(rid, f, whole, h, many);\n"),
# the record
("""#[derive(Default)]
pub struct Razes {
    /// raiders whose tour was told: from which frame, how much a frame, until which frame (the horizon it was told to)
    open: BTreeMap<i32, (i32, f32, i32)>,
    /// told by the ended ones, for the time they had, and what they all razed
    told: f32,
    pub came: f32,
""","""///
/// A pack razes its buildings once, all its guns together: each of `many` is told its part of the one tour. And each is closed
/// beside packs of its size (`size`, as `pack_share`): one share over all raiders, the lone scouts with them, put forty that stood
/// in a base at 0.03 of its worth, and three guards with more metal left them be: 1,201-4,268 told, 13,404 metal and 125,790 energy
/// of buildings gone in two minutes (v1a268, 19:50-21:00)
#[derive(Default)]
pub struct Razes {
    /// raiders whose tour was told: from which frame, how much a frame, until which frame (the horizon it was told to), its
    /// pack's size
    open: BTreeMap<i32, (i32, f32, i32, usize)>,
    /// by the pack's size, told by the ended ones for the time they had, and what they razed
    done: [(f32, f32); 8],
    /// what they all razed
    pub came: f32,
"""),
("""    pub fn tell(&mut self, id: i32, f: i32, whole: f32, h: f32) {
        if h > 0.0 && !self.open.contains_key(&id) {
            let frames = (h * FPS).max(1.0);
            self.open.insert(id, (f, whole / frames, f + frames as i32));
            self.tours = (self.tours.0 + whole, self.tours.1 + 1.0);
""","""    /// `many`: how many raze it together, each told its part
    pub fn tell(&mut self, id: i32, f: i32, whole: f32, h: f32, many: f32) {
        if h > 0.0 && !self.open.contains_key(&id) {
            let frames = (h * FPS).max(1.0);
            let part = whole / many.max(1.0);
            self.open.insert(id, (f, part / frames, f + frames as i32, Self::size(many)));
            self.tours = (self.tours.0 + part, self.tours.1 + 1.0);
"""),
("""        if self.open.contains_key(&id) {
            self.came += v;
        }
    }
""","""        if let Some(x) = self.open.get(&id) {
            self.came += v;
            self.done[x.3].1 += v;
        }
    }

    /// A pack's size as its place in `done`: each holds twice the one before
    fn size(many: f32) -> usize {
        (many.max(1.0).log2() as usize).min(7)
    }
"""),
("self.told + self.open.values().map(|&(from, rate, until)| rate * (f.min(until) - from) as f32).sum::<f32>()","self.done.iter().map(|x| x.0).sum::<f32>() + self.open.values().map(|&(from, rate, until, _)| rate * (f.min(until) - from) as f32).sum::<f32>()"),
("""        let told = &mut self.told;
        self.open.retain(|&id, &mut (from, rate, until)| {""","""        let done = &mut self.done;
        self.open.retain(|&id, &mut (from, rate, until, size)| {"""),
("                *told += rate * (f.min(until) - from) as f32;","                done[size].0 += rate * (f.min(until) - from) as f32;"),
("""    /// `whole` among them) taken as carried out, so the first raider of a game counts in full
    pub fn share(&self, f: i32, whole: f32) -> f32 {
        let one = (self.tours.0 + whole) / (self.tours.1 + 1.0);
        ((self.came + one) / (self.told_by(f) + one).max(f32::EPSILON)).min(1.0)
    }
""","""    /// `whole` among them) taken as carried out, so the first raider of a game counts in full. Packs of half or twice the size
    /// count half, and so on
    pub fn share(&self, f: i32, whole: f32, many: f32) -> f32 {
        let one = (self.tours.0 + whole / many.max(1.0)) / (self.tours.1 + 1.0);
        let like = |size: usize| 0.5f32.powi(size.abs_diff(Self::size(many)) as i32);
        let told = self.done.iter().enumerate().map(|(i, x)| like(i) * x.0).sum::<f32>()
            + self.open.values().map(|&(from, rate, until, size)| like(size) * rate * (f.min(until) - from) as f32).sum::<f32>();
        let came: f32 = self.done.iter().enumerate().map(|(i, x)| like(i) * x.1).sum();
        ((came + one) / (told + one).max(f32::EPSILON)).min(1.0)
    }
"""),
("first + (all - first).max(0.0) * self.share(f, all)","first + (all - first).max(0.0) * self.share(f, all, 1.0)"),
("""/// isn't met costs nothing and kills nothing. The absence is paid whole
fn at_share(own: f32, pack: f32, raider: f32, fight: f32, away: f32, (catch, met): (f32, f32)) -> (f32, f32) {
    let lone = raider / (raider + pack).max(f32::EPSILON);
    (own * catch + pack * met, fight * (lone * catch + (1.0 - lone) * met) + away)
}""","""/// isn't met costs nothing and kills nothing. What they would raze (`raze`) is theirs together, as the fight is: paid at the chance
/// to catch the one alone, a base under forty was worth 0.03 of itself (v1a268, 20:41). The absence is paid whole
fn at_share(own: f32, pack: f32, raze: f32, raider: f32, fight: f32, away: f32, (catch, met): (f32, f32)) -> (f32, f32) {
    let lone = raider / (raider + pack).max(f32::EPSILON);
    let both = lone * catch + (1.0 - lone) * met;
    (own * catch + pack * met + raze * both, fight * both + away)
}"""),
("at_share(saved, 0.0, 500.0, fight, away, (0.14, 0.14))","at_share(saved, 0.0, 0.0, 500.0, fight, away, (0.14, 0.14))"),
("""    /// A post is told the first building whole and the rest at what raiders have razed; the opposite: raiders that raze all
""","""    /// v1a268: lone scouts razed nothing of what they were told, packs of forty all of it. The next forty are told the base whole,
    /// and hunted for it at the chance to meet the pack; the opposite: the next scout is told next to nothing
    #[test]
    fn a_pack_in_the_base_is_no_scout() {
        let mut r = super::Razes::default();
        for id in 0..100 {
            r.tell(id, 0, 10_000.0, 100.0, 1.0);
        }
        for id in 100..140 {
            r.tell(id, 0, 13_000.0, 100.0, 40.0);
            r.razed(id, 13_000.0 / 40.0);
        }
        r.close(3000, |_| false);
        let (pack, scout) = (r.share(3000, 13_000.0, 40.0), r.share(3000, 10_000.0, 1.0));
        assert!(pack > 0.25 && scout < 0.05, "{pack} {scout}");
        let raze = |x: f32| at_share(0.0, 9_500.0, x, 500.0, 0.0, 0.0, (0.03, 0.3)).0 - at_share(0.0, 9_500.0, 0.0, 500.0, 0.0, 0.0, (0.03, 0.3)).0;
        assert!((raze(13_000.0) - 13_000.0 * 0.2865).abs() < 1.0);
    }

    /// A post is told the first building whole and the rest at what raiders have razed; the opposite: raiders that raze all
"""),
]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:110])
for a,b in R: s=s.replace(a,b)
import re
# the older tests tell lone raiders
i=s.index("fn a_post_saves_what_raiders_do_raze"); t=s[i-4000:]; t2=re.sub(r'(\w+\.tell\([^;]*?), (\d+\.0)\);',lambda m: m[0] if m[0].count(',')>=5-0 and m[0].count(',')!=3 else f'{m[1]}, {m[2]}, 1.0);',t); s=s[:i-4000]+t2
t=s[i:]; t=re.sub(r'\.share\(([^(),]+), ([^(),]+)\)',r'.share(\1, \2, 1.0)',t); s=s[:i]+t
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
